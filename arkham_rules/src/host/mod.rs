//! Host / bridge facade — stable surface for gdext (M3) and other hosts.
//!
//! Maps World_FP ops (38): query · legal · commit/dry_run · step/answer.
//! Godot must not write Board/Facts directly; only these entry points.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub mod preset;

use crate::catalog::Catalog;
use crate::characteristic::DefinitionTable;
use crate::choice::AutoChoiceMode;
use crate::eff::{
    answer as eff_answer, draw_one_eff, run_to_ask_or_done, AskRequest, Eff, StepResult,
};
use crate::intent::{commit, dry_run, CommitError, Intent};
use crate::interaction::{
    auto_answer, encode_answer_for_memory, preflight_request, project_view_state, validate_answer,
    InteractionAnswer, InteractionAnswerPayload, InteractionAuditEntry, InteractionError,
    InteractionPayload, InteractionRequest, OptionChoiceDto, PreflightOutcome, ViewStateDto,
};
use crate::ir::{
    build_action_window, FlowInsert, FlowStmt, IrCorpus, IrExecState, IrRunOutcome, IrStmt, IrVal,
};
use crate::legal::{legal, GuardedAct, LegalVerdict};
use crate::query::query_stat;
use crate::world::Snapshot;

const MAX_EFF_STEPS: usize = 64;

/// Host-owned rules session (holds Snapshot + Catalog + IR Corpus/Runtime + pending Interaction).
#[derive(Clone, Debug, Default)]
pub struct RulesSession {
    snap: Snapshot,
    catalog: Catalog,
    base_defs: DefinitionTable,
    defs: DefinitionTable,
    ir_corpus: IrCorpus,
    ir_exec: Option<IrExecState>,
    active_action_window_inv: Option<String>,
    pending_play_path_choice: Option<PendingPlayPathChoice>,
    interactive_skill_tests: bool,
    interactive_reveal_prompts: bool,
    pending: Option<PendingAsk>,
    pending_interaction: Option<InteractionRequest>,
    auto_choice_mode: AutoChoiceMode,
    interaction_log: Vec<InteractionAuditEntry>,
    rng_mode: crate::rng::RngMode,
    undo_stack: Vec<UndoCheckpoint>,
    in_internal_dispatch: bool,
}

fn is_non_decision_prompt(prompt: &str) -> bool {
    prompt == "chaos_token_reveal"
        || prompt.starts_with("encounter_reveal:")
        || prompt.starts_with("phase_banner:")
}

const MAX_UNDO_DEPTH: usize = 64;

#[derive(Clone, Debug)]
struct PendingPlayPathChoice {
    interaction_id: String,
    inv_id: String,
    card_id: String,
    ability_id: Option<String>,
    paths: Vec<(crate::initiation::InitiationPath, i32, u32)>,
}

#[derive(Clone, Debug)]
struct UndoCheckpoint {
    snap: Snapshot,
    ir_exec: Option<IrExecState>,
    active_action_window_inv: Option<String>,
    pending_play_path_choice: Option<PendingPlayPathChoice>,
    pending: Option<PendingAsk>,
    pending_interaction: Option<InteractionRequest>,
    interaction_log_len: usize,
}

#[derive(Clone, Debug)]
struct PendingAsk {
    request: AskRequest,
    cont: Eff,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommitReportDto {
    pub created: bool,
    pub gen: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AskDto {
    pub ask_id: String,
    pub kind: String,
    pub candidates: Vec<String>,
    pub default_value: String,
    pub bind_key: String,
    pub controller_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepOutcomeDto {
    Done { gen: u64 },
    NeedAsk { gen: u64, ask: AskDto },
    Halt { reason: String, gen: u64 },
}

/// Unified outcome of opening, answering, or timing out a [`InteractionRequest`].
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum InteractionStepDto {
    Resolved {
        gen: u64,
        audit: InteractionAuditEntry,
    },
    NeedInteraction {
        gen: u64,
        interaction: InteractionRequest,
    },
    FailedEmpty {
        gen: u64,
        reason: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum IntentDto {
    MoveCard {
        card_id: String,
        from_region: String,
        to_region: String,
    },
    TransferToken {
        token_type: String,
        amount: i32,
        from_region: String,
        to_region: String,
    },
    SetExhausted {
        card_id: String,
        exhausted: bool,
    },
    SetSeatActions {
        investigator_id: String,
        actions_remaining: i32,
    },
}

impl IntentDto {
    pub fn into_intent(self) -> Intent {
        match self {
            Self::MoveCard {
                card_id,
                from_region,
                to_region,
            } => Intent::MoveCard {
                card_id,
                from_region,
                to_region,
            },
            Self::TransferToken {
                token_type,
                amount,
                from_region,
                to_region,
            } => Intent::TransferToken {
                token_type,
                amount,
                from_region,
                to_region,
            },
            Self::SetExhausted {
                card_id,
                exhausted,
            } => Intent::SetExhausted {
                card_id,
                exhausted,
            },
            Self::SetSeatActions {
                investigator_id,
                actions_remaining,
            } => Intent::SetSeatActions {
                investigator_id,
                actions_remaining,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostError {
    Json(String),
    Commit(CommitError),
    Eff(String),
    Interaction(InteractionError),
    Ir(String),
    NoPendingAsk,
    NoPendingInteraction,
    InvalidAutoChoiceMode(String),
    InvalidRngMode(String),
}

impl std::fmt::Display for HostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(s) => write!(f, "json: {s}"),
            Self::Commit(e) => write!(f, "commit: {e:?}"),
            Self::Eff(s) => write!(f, "eff: {s}"),
            Self::Interaction(e) => write!(f, "interaction: {e}"),
            Self::Ir(s) => write!(f, "ir: {s}"),
            Self::NoPendingAsk => write!(f, "no pending ask"),
            Self::NoPendingInteraction => write!(f, "no pending interaction"),
            Self::InvalidAutoChoiceMode(m) => write!(f, "invalid auto_choice_mode: {m}"),
            Self::InvalidRngMode(m) => write!(f, "invalid rng_mode: {m}"),
        }
    }
}

impl RulesSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_snapshot(snap: Snapshot) -> Self {
        let rng_mode = snap.run.rng.mode;
        Self {
            snap,
            catalog: Catalog::new(),
            base_defs: DefinitionTable::default(),
            defs: DefinitionTable::default(),
            ir_corpus: IrCorpus::new(),
            ir_exec: None,
            active_action_window_inv: None,
            pending_play_path_choice: None,
            interactive_skill_tests: false,
            interactive_reveal_prompts: false,
            pending: None,
            pending_interaction: None,
            auto_choice_mode: AutoChoiceMode::Ask,
            interaction_log: Vec::new(),
            rng_mode,
            undo_stack: Vec::new(),
            in_internal_dispatch: false,
        }
    }

    pub fn reset(&mut self) {
        self.snap = Snapshot::default();
        self.snap.run.rng.mode = self.rng_mode;
        self.catalog = Catalog::new();
        self.defs = DefinitionTable::default();
        self.ir_corpus = IrCorpus::new();
        self.ir_exec = None;
        self.active_action_window_inv = None;
        self.pending_play_path_choice = None;
        self.pending = None;
        self.pending_interaction = None;
        self.interaction_log.clear();
        self.undo_stack.clear();
        self.in_internal_dispatch = false;
    }

    pub fn definitions(&self) -> &DefinitionTable {
        &self.defs
    }

    pub fn definitions_mut(&mut self) -> &mut DefinitionTable {
        &mut self.defs
    }

    pub fn ir_corpus(&self) -> &IrCorpus {
        &self.ir_corpus
    }

    pub fn ir_corpus_mut(&mut self) -> &mut IrCorpus {
        &mut self.ir_corpus
    }

    pub fn ir_ability_count(&self) -> usize {
        self.ir_corpus.len()
    }

    /// Validate all investigators' decks in the current snapshot against loaded ArkhamDB definitions.
    pub fn validate_decks(
        &self,
    ) -> Result<Vec<crate::deck::DeckValidationReport>, Vec<crate::deck::DeckValidationError>> {
        crate::deck::validate_snapshot_decks(&self.snap, &self.defs)
    }

    pub fn load_ir_json(&mut self, json: &str, source_label: &str) -> Result<usize, HostError> {
        self.ir_corpus
            .load_json_str(json, source_label)
            .map_err(|e| HostError::Ir(e.to_string()))
    }

    pub fn load_definitions_json(&mut self, json: &str) -> Result<usize, HostError> {
        let n = self
            .base_defs
            .load_arkhamdb_json_str(json)
            .map_err(HostError::Ir)?;
        self.defs.merge_from(self.base_defs.clone());
        Ok(n)
    }

    pub fn load_definitions_dir(&mut self, dir: &Path) -> Result<usize, HostError> {
        let n = self
            .base_defs
            .load_arkhamdb_dir(dir)
            .map_err(HostError::Ir)?;
        self.defs.merge_from(self.base_defs.clone());
        Ok(n)
    }

    pub fn load_ir_canonical_dir(&mut self, docs_dir: &Path) -> Result<usize, HostError> {
        // Auto-load sibling `data/arkhamdb/pack/core/` printed profiles when present!
        if let Some(repo_root) = docs_dir.parent() {
            let core_packs = repo_root.join("data").join("arkhamdb").join("pack").join("core");
            if core_packs.is_dir() {
                let _ = self.load_definitions_dir(&core_packs);
            }
        }
        self.ir_corpus
            .load_canonical_dir(docs_dir)
            .map_err(|e| HostError::Ir(e.to_string()))
    }

    /// Initialize an authoritative preset scenario (preserving loaded `ir_corpus` and
    /// ArkhamDB `base_defs`), returning the initial read-only [`ViewStateDto`].
    pub fn init_preset_scenario(&mut self, scenario_id: &str) -> Result<ViewStateDto, HostError> {
        let (mut snap, fallback_defs) = match scenario_id {
            "the_gathering" => preset::build_notz_the_gathering(),
            "the_gathering_full" => preset::build_notz_the_gathering_full(),
            "the_midnight_masks" => preset::build_notz_the_midnight_masks(),
            "the_devourer_below" => preset::build_notz_the_devourer_below(),
            other => {
                return Err(HostError::Ir(format!(
                    "unknown preset scenario_id: {other}"
                )))
            }
        };
        let canonical_sid = match scenario_id {
            "the_gathering" | "the_gathering_full" => "the_gathering",
            other => other,
        };
        snap.data
            .facts
            .chronicle
            .remembered
            .entry("campaign_id".into())
            .or_insert_with(|| "night_of_the_zealot".into());
        snap.data
            .facts
            .chronicle
            .remembered
            .entry("scenario_id".into())
            .or_insert_with(|| canonical_sid.into());
        self.snap = snap;
        self.snap.run.rng = crate::rng::RngState::with_seed(self.rng_mode, crate::rng::DEFAULT_ROOT_SEED);
        let mut merged = fallback_defs;
        merged.merge_from(self.base_defs.clone());
        self.defs = merged;
        self.pending = None;
        self.pending_interaction = None;
        self.ir_exec = None;
        self.active_action_window_inv = None;
        self.pending_play_path_choice = None;
        self.interaction_log.clear();
        self.undo_stack.clear();
        Ok(self.view_state())
    }

    pub fn init_preset_scenario_json(&mut self, scenario_id: &str) -> Result<String, HostError> {
        let vs = self.init_preset_scenario(scenario_id)?;
        serde_json::to_string(&vs).map_err(|e| HostError::Json(e.to_string()))
    }

    /// Transition cleanly to the next Night of the Zealot scenario (`"the_midnight_masks"` or
    /// `"the_devourer_below"`), carrying forward the full campaign chronicle (log entries,
    /// physical/mental trauma, unspent XP, difficulty, and campaign state).
    pub fn transition_to_next_scenario(
        &mut self,
        next_scenario_id: &str,
    ) -> Result<ViewStateDto, HostError> {
        let prev_chronicle = self.snap.data.facts.chronicle.clone();
        let prev_bag = self.snap.data.chaos_bag.clone();
        let _ = self.init_preset_scenario(next_scenario_id)?;
        self.snap.data.facts.chronicle.log = prev_chronicle.log;
        for (k, v) in prev_chronicle.remembered {
            if k != "scenario_id" && k != "scenario_resolution" && k != "last_chaos_reveal" && k != "last_skill_test" {
                self.snap.data.facts.chronicle.remembered.insert(k, v);
            }
        }
        if !prev_bag.tokens.is_empty() {
            self.snap.data.chaos_bag = prev_bag;
        }
        Ok(self.view_state())
    }

    /// Execute full post-difficulty scenario Setup strictly through
    /// canonical `fp-framework-rules-ir.json` + `fp-campaign-notz-ir.json` flows:
    /// `seq.setup(scenario_setup)` -> `seq.setup(starting_resources)` ->
    /// `seq.setup(shuffle_investigator_decks)` -> `seq.mulligan(amount: 5)`.
    pub fn run_opening_setup(&mut self, seed: u64) -> Result<InteractionStepDto, HostError> {
        let lead = self.snap.data.framework.lead_investigator_id.clone();
        let scenario_id = self
            .snap
            .data
            .facts
            .chronicle
            .remembered
            .get("scenario_id")
            .cloned()
            .unwrap_or_else(|| "the_gathering".into());
        let chain = vec![
            IrStmt::Flow(FlowStmt {
                flow_id: "seq.setup".into(),
                env: BTreeMap::from([
                    ("step".into(), Value::String("scenario_setup".into())),
                    ("scenario_id".into(), Value::String(scenario_id)),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }),
            IrStmt::Flow(FlowStmt {
                flow_id: "seq.setup".into(),
                env: BTreeMap::from([("step".into(), Value::String("starting_resources".into()))]),
                inserts: Vec::new(),
                body: Vec::new(),
            }),
            IrStmt::Flow(FlowStmt {
                flow_id: "seq.setup".into(),
                env: BTreeMap::from([(
                    "step".into(),
                    Value::String("shuffle_investigator_decks".into()),
                )]),
                inserts: Vec::new(),
                body: Vec::new(),
            }),
            IrStmt::Flow(FlowStmt {
                flow_id: "seq.mulligan".into(),
                env: BTreeMap::from([
                    ("investigator".into(), Value::String(lead.clone())),
                    ("amount".into(), Value::Number(5.into())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }),
        ];
        let exec = IrExecState::for_statements(chain, "", &lead, seed);
        match self.drive_ir_exec(exec)? {
            IrRunOutcome::NeedInteraction { gen, interaction } => {
                Ok(InteractionStepDto::NeedInteraction { gen, interaction })
            }
            IrRunOutcome::Done { gen, .. } => Ok(InteractionStepDto::Resolved {
                gen,
                audit: InteractionAuditEntry {
                    interaction_id: "setup_mulligan".into(),
                    decider_id: lead,
                    prompt: "mulligan_cards".into(),
                    bind_key: "mulligan_cards".into(),
                    answer: InteractionAnswerPayload::PickedEntities {
                        entity_ids: Vec::new(),
                    },
                    used_default: false,
                    auto_confirmed: true,
                    gen,
                },
            }),
            IrRunOutcome::Halt { reason, .. } => Err(HostError::Ir(reason)),
        }
    }

    pub fn run_opening_setup_json(&mut self, seed: u64) -> Result<String, HostError> {
        let step = self.run_opening_setup(seed)?;
        serde_json::to_string(&step).map_err(|e| HostError::Json(e.to_string()))
    }

    /// Execute an FP IR flow (`seq.*`), suspending into `pending_interaction` if player input is required.
    pub fn trigger_flow(
        &mut self,
        flow_id: &str,
        step_env: BTreeMap<String, IrVal>,
        source_card_id: &str,
        controller_id: &str,
        seed: u64,
    ) -> Result<IrRunOutcome, HostError> {
        let standalone = !self.in_internal_dispatch && flow_id != "seq.campaign" && self.snap.gen > 0;
        if standalone {
            self.push_undo_checkpoint();
        }
        let exec = IrExecState::for_flow(flow_id, step_env, source_card_id, controller_id, seed);
        let outcome = self.drive_ir_exec(exec)?;
        if standalone && !matches!(outcome, IrRunOutcome::NeedInteraction { .. }) {
            // Standalone flow completed without suspending; clear any pre-existing stale action window
            // so host/UI cleanly re-opens an up-to-date window against the mutated board.
            self.pending_interaction = None;
            self.active_action_window_inv = None;
        }
        Ok(outcome)
    }

    pub fn trigger_flow_json(
        &mut self,
        flow_id: &str,
        env_json: &str,
        source_card_id: &str,
        controller_id: &str,
        seed: u64,
    ) -> Result<IrRunOutcome, HostError> {
        let step_env = parse_ir_env_json(env_json)?;
        self.trigger_flow(flow_id, step_env, source_card_id, controller_id, seed)
    }

    /// Execute a specific compiled ability from `ir_corpus` by `ability_id`.
    pub fn trigger_ability(
        &mut self,
        ability_id: &str,
        source_card_id: &str,
        controller_id: &str,
        step_env: BTreeMap<String, IrVal>,
        seed: u64,
    ) -> Result<IrRunOutcome, HostError> {
        let ab = self
            .ir_corpus
            .get(ability_id)
            .cloned()
            .ok_or_else(|| HostError::Ir(format!("unknown ability_id: {ability_id}")))?;
        let exec = IrExecState::for_ability(&ab, source_card_id, controller_id, step_env, seed);
        self.drive_ir_exec(exec)
    }

    pub fn trigger_ability_json(
        &mut self,
        ability_id: &str,
        source_card_id: &str,
        controller_id: &str,
        env_json: &str,
        seed: u64,
    ) -> Result<IrRunOutcome, HostError> {
        let step_env = parse_ir_env_json(env_json)?;
        self.trigger_ability(ability_id, source_card_id, controller_id, step_env, seed)
    }

    /// Open an Investigation-phase `PlayerWindow` populated from live board state + `ir_corpus`.
    pub fn open_action_window(
        &mut self,
        investigator_id: &str,
        seed: u64,
    ) -> Result<InteractionStepDto, HostError> {
        self.snap.run.framework.step = "INVESTIGATION".into();
        self.ir_exec = None;
        self.pending_play_path_choice = None;
        let pi_id = format!("pw_action_{}_{}", investigator_id, self.snap.gen + 1);
        let req = build_action_window(
            &self.snap,
            &self.defs,
            &self.ir_corpus,
            investigator_id,
            pi_id,
        );
        self.active_action_window_inv = Some(investigator_id.to_string());
        let step = self.open_interaction(req, seed)?;
        if !matches!(step, InteractionStepDto::NeedInteraction { .. }) {
            self.active_action_window_inv = None;
        }
        Ok(step)
    }

    fn drive_ir_exec(&mut self, mut exec: IrExecState) -> Result<IrRunOutcome, HostError> {
        exec.interactive_skill_tests = self.interactive_skill_tests;
        exec.interactive_reveal_prompts = self.interactive_reveal_prompts;
        let outcome = exec.drive(
            &mut self.snap,
            &self.defs,
            &self.ir_corpus,
            self.auto_choice_mode,
        );
        match &outcome {
            IrRunOutcome::NeedInteraction { interaction, .. } => {
                self.snap.run.focus.open_must_ask_id = interaction.interaction_id.clone();
                self.pending_interaction = Some(interaction.clone());
                self.ir_exec = Some(exec);
                self.active_action_window_inv = None;
                self.pending_play_path_choice = None;
            }
            IrRunOutcome::Done { .. } | IrRunOutcome::Halt { .. } => {
                self.ir_exec = None;
            }
        }
        Ok(outcome)
    }

    pub fn gen(&self) -> u64 {
        self.snap.gen
    }

    pub fn snapshot(&self) -> &Snapshot {
        &self.snap
    }

    pub fn snapshot_mut(&mut self) -> &mut Snapshot {
        &mut self.snap
    }

    /// Serialize authoritative Snapshot (Data + control + derived + gen).
    pub fn snapshot_json(&self) -> Result<String, HostError> {
        serde_json::to_string(&self.snap).map_err(|e| HostError::Json(e.to_string()))
    }

    pub fn load_snapshot_json(&mut self, json: &str) -> Result<(), HostError> {
        self.snap = serde_json::from_str(json).map_err(|e| HostError::Json(e.to_string()))?;
        self.rng_mode = self.snap.run.rng.mode;
        self.pending = None;
        self.pending_interaction = None;
        self.ir_exec = None;
        self.active_action_window_inv = None;
        self.pending_play_path_choice = None;
        self.undo_stack.clear();
        Ok(())
    }

    // —— Dual-Mode RNG & Undo Checkpoints ——

    pub fn rng_mode(&self) -> crate::rng::RngMode {
        self.rng_mode
    }

    pub fn set_rng_mode(&mut self, mode: crate::rng::RngMode) {
        self.rng_mode = mode;
        self.snap.run.rng.mode = mode;
    }

    pub fn set_rng_mode_str(&mut self, mode: &str) -> Result<(), HostError> {
        let parsed = crate::rng::RngMode::parse(mode)
            .ok_or_else(|| HostError::InvalidRngMode(mode.to_string()))?;
        self.set_rng_mode(parsed);
        Ok(())
    }

    /// Set a deterministic root seed for this save (resets RNG cursor to 0).
    pub fn set_rng_seed(&mut self, seed: u64) {
        self.snap.run.rng = crate::rng::RngState::with_seed(self.rng_mode, seed);
    }

    /// Generate and install a fresh OS-entropy root seed for a new game/save (resets cursor to 0).
    pub fn randomize_rng_seed(&mut self) -> u64 {
        let seed = crate::rng::fresh_entropy_seed();
        self.set_rng_seed(seed);
        seed
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    fn push_undo_checkpoint(&mut self) {
        let cur_pi_id = self
            .pending_interaction
            .as_ref()
            .map(|r| r.interaction_id.as_str());
        if self.undo_stack.last().is_some_and(|cp| {
            cp.snap.gen == self.snap.gen
                && cp
                    .pending_interaction
                    .as_ref()
                    .map(|r| r.interaction_id.as_str())
                    == cur_pi_id
        }) {
            return;
        }
        if self.undo_stack.len() >= MAX_UNDO_DEPTH {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(UndoCheckpoint {
            snap: self.snap.clone(),
            ir_exec: self.ir_exec.clone(),
            active_action_window_inv: self.active_action_window_inv.clone(),
            pending_play_path_choice: self.pending_play_path_choice.clone(),
            pending: self.pending.clone(),
            pending_interaction: self.pending_interaction.clone(),
            interaction_log_len: self.interaction_log.len(),
        });
    }

    /// Restore the immediately preceding player-decision checkpoint.
    ///
    /// - In `FixedPerSave` mode, `snap.run.rng` (`root_seed`, `cursor`) rolls back with the snapshot,
    ///   so re-running random resolutions yields the exact same result even if non-random actions differ.
    /// - In `FullRandom` mode, the external entropy stream is NOT rolled back, so re-running rolls fresh outcomes.
    /// - Preserves the player's currently selected `rng_mode` toggle across undo.
    pub fn undo(&mut self) -> bool {
        let Some(cp) = self.undo_stack.pop() else {
            return false;
        };
        self.snap = cp.snap;
        self.snap.run.rng.mode = self.rng_mode;
        self.ir_exec = cp.ir_exec;
        self.active_action_window_inv = cp.active_action_window_inv;
        self.pending_play_path_choice = cp.pending_play_path_choice;
        self.pending = cp.pending;
        self.pending_interaction = cp.pending_interaction;
        self.interaction_log.truncate(cp.interaction_log_len);
        true
    }

    // —— Read-only ViewState & Unified Player Interaction ——

    pub fn view_state(&self) -> ViewStateDto {
        let mut dto = project_view_state(&self.snap, self.pending_interaction.as_ref());
        dto.rng_mode = self.rng_mode;
        dto.undo_depth = self.undo_stack.len();
        dto
    }

    pub fn view_state_json(&self) -> Result<String, HostError> {
        serde_json::to_string(&self.view_state()).map_err(|e| HostError::Json(e.to_string()))
    }

    pub fn pending_interaction(&self) -> Option<&InteractionRequest> {
        self.pending_interaction.as_ref()
    }

    pub fn pending_interaction_json(&self) -> Result<String, HostError> {
        match &self.pending_interaction {
            Some(req) => serde_json::to_string(req).map_err(|e| HostError::Json(e.to_string())),
            None => Ok(String::new()),
        }
    }

    pub fn has_pending_interaction(&self) -> bool {
        self.pending_interaction.is_some()
    }

    pub fn auto_choice_mode(&self) -> AutoChoiceMode {
        self.auto_choice_mode
    }

    pub fn set_auto_choice_mode(&mut self, mode: AutoChoiceMode) {
        self.auto_choice_mode = mode;
    }

    pub fn set_interactive_skill_tests(&mut self, enabled: bool) {
        self.interactive_skill_tests = enabled;
    }

    pub fn set_interactive_reveal_prompts(&mut self, enabled: bool) {
        self.interactive_reveal_prompts = enabled;
    }

    pub fn set_auto_choice_mode_str(&mut self, mode: &str) -> Result<(), HostError> {
        self.auto_choice_mode = match mode {
            "ask" => AutoChoiceMode::Ask,
            "registration_order" => AutoChoiceMode::RegistrationOrder,
            "random" => AutoChoiceMode::Random,
            other => return Err(HostError::InvalidAutoChoiceMode(other.into())),
        };
        Ok(())
    }

    pub fn interaction_log(&self) -> &[InteractionAuditEntry] {
        &self.interaction_log
    }

    pub fn interaction_log_json(&self) -> Result<String, HostError> {
        serde_json::to_string(&self.interaction_log).map_err(|e| HostError::Json(e.to_string()))
    }

    /// Preflight and open a player interaction request.
    ///
    /// - Empty mandatory selection returns `FailedEmpty` without suspending.
    /// - Trivial unique / empty-optional selection auto-confirms immediately.
    /// - Non-`Ask` [`AutoChoiceMode`] resolves immediately via deterministic fallback.
    /// - Under `AutoChoiceMode::Ask`, suspends and exposes the request to UI.
    pub fn open_interaction(
        &mut self,
        req: InteractionRequest,
        seed: u64,
    ) -> Result<InteractionStepDto, HostError> {
        match preflight_request(&req).map_err(HostError::Interaction)? {
            PreflightOutcome::FailedEmpty { reason } => {
                self.pending_interaction = None;
                Ok(InteractionStepDto::FailedEmpty {
                    gen: self.snap.gen,
                    reason,
                })
            }
            PreflightOutcome::AutoConfirmed { answer } => {
                self.pending_interaction = None;
                let audit = self.record_interaction_resolution(&req, &answer, false, true);
                Ok(InteractionStepDto::Resolved {
                    gen: self.snap.gen,
                    audit,
                })
            }
            PreflightOutcome::NeedPlayer { request } => {
                if self.auto_choice_mode != AutoChoiceMode::Ask {
                    let eff_seed = if self.auto_choice_mode == AutoChoiceMode::Random {
                        crate::rng::next_u64_for_snap(&mut self.snap, seed)
                    } else {
                        seed
                    };
                    let answer = auto_answer(&request, self.auto_choice_mode, eff_seed)
                        .map_err(HostError::Interaction)?;
                    let audit = self.record_interaction_resolution(&request, &answer, true, false);
                    Ok(InteractionStepDto::Resolved {
                        gen: self.snap.gen,
                        audit,
                    })
                } else {
                    self.snap.run.focus.open_must_ask_id = request.interaction_id.clone();
                    self.pending_interaction = Some(request.clone());
                    Ok(InteractionStepDto::NeedInteraction {
                        gen: self.snap.gen,
                        interaction: request,
                    })
                }
            }
        }
    }

    pub fn open_interaction_json(
        &mut self,
        req_json: &str,
        seed: u64,
    ) -> Result<InteractionStepDto, HostError> {
        let req: InteractionRequest =
            serde_json::from_str(req_json).map_err(|e| HostError::Json(e.to_string()))?;
        self.open_interaction(req, seed)
    }

    /// Validate and apply a player answer to the current pending interaction.
    ///
    /// If validation fails, the pending interaction remains open so the UI can recover.
    /// When the interaction belongs to an active FP IR runtime or Investigation action window,
    /// execution automatically resumes until finished or hitting the next interaction.
    pub fn submit_interaction(
        &mut self,
        ans: InteractionAnswer,
    ) -> Result<InteractionStepDto, HostError> {
        let req = self
            .pending_interaction
            .as_ref()
            .ok_or(HostError::NoPendingInteraction)?;
        validate_answer(req, &ans).map_err(HostError::Interaction)?;
        let should_checkpoint = !is_non_decision_prompt(&req.prompt);
        if should_checkpoint {
            self.push_undo_checkpoint();
        }
        let req = self.pending_interaction.take().unwrap();
        if req.prompt == "picked_difficulty" {
            if let InteractionAnswerPayload::PickedOption { option_id: Some(opt) } = &ans.payload {
                let diff_zh = match opt.as_str() {
                    "easy" => "简单",
                    "standard" => "普通",
                    "hard" => "困难",
                    "expert" => "专家",
                    other => other,
                };
                self.snap.data.facts.chronicle.log.push(crate::world::LogEntry {
                    text: format!("选择战役难度：{diff_zh}"),
                    round: self.snap.data.framework.round,
                });
            }
        }
        self.snap.run.focus.open_must_ask_id.clear();
        let audit = self.record_interaction_resolution(&req, &ans, false, false);
        let fallback_seed = self.snap.run.rng.root_seed;
        self.in_internal_dispatch = true;
        let res = self.resume_after_interaction(&req, &ans, audit, fallback_seed);
        self.in_internal_dispatch = false;
        match res {
            Ok(step) => Ok(step),
            Err(err) => {
                // Roll back the undo checkpoint atomically so invalid kernel sub-validations
                // (e.g. non-exact-cover slot discard) keep the pending interaction open cleanly!
                if should_checkpoint {
                    let _ = self.undo();
                } else {
                    self.pending_interaction = Some(req);
                }
                Err(err)
            }
        }
    }

    pub fn submit_interaction_json(&mut self, ans_json: &str) -> Result<InteractionStepDto, HostError> {
        let ans: InteractionAnswer =
            serde_json::from_str(ans_json).map_err(|e| HostError::Json(e.to_string()))?;
        self.submit_interaction(ans)
    }

    /// Resolve the active pending interaction via its deadline/default fallback (never hangs).
    pub fn resolve_interaction_timeout(
        &mut self,
        seed: u64,
    ) -> Result<InteractionStepDto, HostError> {
        let Some(req_ref) = self.pending_interaction.as_ref() else {
            return Err(HostError::NoPendingInteraction);
        };
        let should_checkpoint = !is_non_decision_prompt(&req_ref.prompt);
        if should_checkpoint {
            self.push_undo_checkpoint();
        }
        let req = self.pending_interaction.take().unwrap();
        self.snap.run.focus.open_must_ask_id.clear();
        let eff_seed = if self.auto_choice_mode == AutoChoiceMode::Random {
            crate::rng::next_u64_for_snap(&mut self.snap, seed)
        } else {
            seed
        };
        let ans =
            auto_answer(&req, self.auto_choice_mode, eff_seed).map_err(HostError::Interaction)?;
        if req.prompt == "picked_difficulty" {
            if let InteractionAnswerPayload::PickedOption { option_id: Some(opt) } = &ans.payload {
                let diff_zh = match opt.as_str() {
                    "easy" => "简单",
                    "standard" => "普通",
                    "hard" => "困难",
                    "expert" => "专家",
                    other => other,
                };
                self.snap.data.facts.chronicle.log.push(crate::world::LogEntry {
                    text: format!("选择战役难度：{diff_zh}"),
                    round: self.snap.data.framework.round,
                });
            }
        }
        let audit = self.record_interaction_resolution(&req, &ans, true, false);
        self.in_internal_dispatch = true;
        let res = self.resume_after_interaction(&req, &ans, audit, eff_seed);
        self.in_internal_dispatch = false;
        res
    }

    fn resume_after_interaction(
        &mut self,
        req: &InteractionRequest,
        ans: &InteractionAnswer,
        audit: InteractionAuditEntry,
        seed: u64,
    ) -> Result<InteractionStepDto, HostError> {
        // 1. Active FP IR runtime resumption
        if self.ir_exec.as_ref().is_some_and(|ex| {
            ex.pending_interaction()
                .is_some_and(|r| r.interaction_id == req.interaction_id)
        }) {
            let mut exec = self.ir_exec.take().unwrap();
            let outcome = exec
                .submit_answer(
                    &mut self.snap,
                    &self.defs,
                    &self.ir_corpus,
                    self.auto_choice_mode,
                    ans,
                )
                .map_err(HostError::Interaction)?;
            return match outcome {
                IrRunOutcome::NeedInteraction { interaction, .. } => {
                    self.snap.run.focus.open_must_ask_id = interaction.interaction_id.clone();
                    self.pending_interaction = Some(interaction.clone());
                    self.ir_exec = Some(exec);
                    Ok(InteractionStepDto::NeedInteraction {
                        gen: self.snap.gen,
                        interaction,
                    })
                }
                IrRunOutcome::Done { .. } => Ok(InteractionStepDto::Resolved {
                    gen: self.snap.gen,
                    audit,
                }),
                IrRunOutcome::Halt { reason, .. } => Err(HostError::Ir(reason)),
            };
        }

        // 1b. Pre-initiation play-path `select` (`prompt == "path_choice:{card_id}"`)
        if self
            .pending_play_path_choice
            .as_ref()
            .is_some_and(|p| p.interaction_id == req.interaction_id)
        {
            let ppc = self.pending_play_path_choice.take().unwrap();
            if let InteractionAnswerPayload::PickedOption { option_id: Some(pid) } = &ans.payload {
                if let Some((path, eff_res, act_cost)) =
                    ppc.paths.into_iter().find(|(p, _, _)| p.id == *pid)
                {
                    let outcome = self.execute_chosen_play_path(
                        &ppc.inv_id,
                        &ppc.card_id,
                        ppc.ability_id.as_deref(),
                        &path,
                        eff_res,
                        act_cost,
                        seed,
                    )?;
                    if let IrRunOutcome::NeedInteraction { interaction, .. } = outcome {
                        return Ok(InteractionStepDto::NeedInteraction {
                            gen: self.snap.gen,
                            interaction,
                        });
                    }
                }
            }
            return Ok(InteractionStepDto::Resolved {
                gen: self.snap.gen,
                audit,
            });
        }

        // 2. Investigation Action PlayerWindow dispatch
        if let Some(inv_id) = self.active_action_window_inv.take() {
            match &ans.payload {
                InteractionAnswerPayload::PlayerWindowChoice { entry_id: None } => {
                    self.forfeit_investigator_actions_and_log(&inv_id);
                }
                InteractionAnswerPayload::PlayerWindowChoice {
                    entry_id: Some(entry_id),
                } if entry_id == "basic:end_turn" => {
                    self.forfeit_investigator_actions_and_log(&inv_id);
                }
                InteractionAnswerPayload::PlayerWindowChoice {
                    entry_id: Some(entry_id),
                } => {
                    if let InteractionPayload::PlayerWindow { entries, .. } = &req.payload {
                        if let Some(entry) = entries.iter().find(|e| e.entry_id == *entry_id) {
                            // Play entries defer action/resource/extra cost payment to the chosen `InitiationPath`!
                            if entry_id.starts_with("play_asset:") || entry_id.starts_with("play:") {
                                let ability_opt = if entry_id.starts_with("play:") {
                                    Some(entry.ability_id.as_str())
                                } else {
                                    None
                                };
                                return self.initiate_card_play_with_paths(
                                    &inv_id,
                                    &entry.card_id,
                                    ability_opt,
                                    audit,
                                    seed,
                                );
                            }
                            if entry.action_cost > 0 {
                                if let Some(seat) = self.snap.data.seats.get_mut(&inv_id) {
                                    seat.actions_remaining =
                                        (seat.actions_remaining - entry.action_cost as i32).max(0);
                                }
                                let action_kind = if entry_id.starts_with("basic:move:") {
                                    Some("move")
                                } else if entry_id.starts_with("basic:fight:") {
                                    Some("fight")
                                } else if entry_id.starts_with("basic:evade:") {
                                    Some("evade")
                                } else if entry_id.starts_with("activate:") {
                                    self.ir_corpus
                                        .get(&entry.ability_id)
                                        .and_then(|ab| ab.action_type.as_deref())
                                } else {
                                    None
                                };
                                if let Some(ak) = action_kind {
                                    let (_, limit_keys) =
                                        crate::ir::constant_first_action_extra_cost(
                                            &self.snap,
                                            &self.defs,
                                            &self.ir_corpus,
                                            &inv_id,
                                            ak,
                                        );
                                    for lk in limit_keys {
                                        self.snap.data.limits.counters.insert(
                                            lk.clone(),
                                            crate::world::LimitCounter {
                                                limit_key: lk,
                                                used: 1,
                                                period: "turn".into(),
                                                ..crate::world::LimitCounter::default()
                                            },
                                        );
                                    }
                                }
                            }
                            let outcome = self.dispatch_action_window_entry(
                                &inv_id,
                                entry_id,
                                &entry.card_id,
                                &entry.ability_id,
                                seed,
                            )?;
                            if let IrRunOutcome::NeedInteraction { interaction, .. } = outcome {
                                return Ok(InteractionStepDto::NeedInteraction {
                                    gen: self.snap.gen,
                                    interaction,
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
            return Ok(InteractionStepDto::Resolved {
                gen: self.snap.gen,
                audit,
            });
        }

        // 3. Legacy Eff Ask resumption
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.request.ask_id == req.interaction_id)
        {
            let encoded = encode_answer_for_memory(&ans.payload);
            let _ = self.answer_ask(&encoded)?;
        }

        Ok(InteractionStepDto::Resolved {
            gen: self.snap.gen,
            audit,
        })
    }

    fn forfeit_investigator_actions_and_log(&mut self, inv_id: &str) -> i32 {
        let forfeited = self
            .snap
            .data
            .seats
            .get(inv_id)
            .map(|s| s.actions_remaining)
            .unwrap_or(0);
        if forfeited > 0 {
            let _ = self.commit_intents(&[Intent::SetSeatActions {
                investigator_id: inv_id.to_string(),
                actions_remaining: 0,
            }]);
            self.snap.data.facts.chronicle.log.push(crate::world::LogEntry {
                text: format!("调查阶段：主动放弃剩余 {forfeited} 点行动，结束本回合"),
                round: self.snap.data.framework.round,
            });
        }
        forfeited
    }

    fn initiate_card_play_with_paths(
        &mut self,
        inv_id: &str,
        card_id: &str,
        ability_id: Option<&str>,
        audit: InteractionAuditEntry,
        seed: u64,
    ) -> Result<InteractionStepDto, HostError> {
        let card_code = self
            .snap
            .data
            .board
            .cards
            .get(card_id)
            .map(|c| c.definition_id.clone())
            .unwrap_or_default();
        let printed_fast = if let Some(ab_id) = ability_id {
            self.ir_corpus
                .get(ab_id)
                .is_some_and(|ab| ab.play_form.as_deref() == Some("fast_window"))
        } else {
            self.defs
                .get(&card_code)
                .is_some_and(|p| p.keywords.iter().any(|k| k.eq_ignore_ascii_case("fast")))
        };
        let base_path = crate::initiation::default_play_path(card_id, printed_fast);
        let cur_resources = self
            .snap
            .region_for_place(inv_id, "resource_pool")
            .or_else(|| {
                self.snap
                    .data
                    .board
                    .regions
                    .values()
                    .find(|r| r.place == "resource_pool" && r.host_card_id == inv_id)
            })
            .and_then(|r| r.token_stacks.get("resource").copied())
            .unwrap_or(0);
        let actions_left = self
            .snap
            .data
            .seats
            .get(inv_id)
            .map(|s| s.actions_remaining)
            .unwrap_or(0);
        let is_controller_turn = self.snap.data.framework.active_investigator_id.is_empty()
            || self.snap.data.framework.active_investigator_id == inv_id;
        let (legal, _, _, _) = crate::ir::evaluate_card_play_paths(
            &self.snap,
            &self.defs,
            &self.ir_corpus,
            inv_id,
            card_id,
            base_path,
            cur_resources,
            actions_left,
            is_controller_turn,
        );
        if legal.is_empty() {
            return Ok(InteractionStepDto::Resolved {
                gen: self.snap.gen,
                audit,
            });
        }
        let needs_path_select = legal.len() >= 2
            || legal[0].0.opened_by.is_some() && !legal[0].0.additional_costs.is_empty();
        if needs_path_select {
            let options: Vec<OptionChoiceDto> = legal
                .iter()
                .map(|(p, eff_res, act_cost)| {
                    let mut parts: Vec<String> = Vec::new();
                    if p.opened_by.is_none() {
                        parts.push("常规打出".into());
                    } else {
                        parts.push(format!("替代路径 ({})", p.id));
                    }
                    if *act_cost == 0 {
                        parts.push("快速 · 0 行动".into());
                    } else {
                        parts.push(format!("{act_cost} 行动"));
                    }
                    parts.push(format!("{eff_res} 资源"));
                    for c in &p.additional_costs {
                        match c {
                            crate::initiation::AdditionalCost::Exhaust { card_id: src } => {
                                parts.push(format!("额外费用：横置 {src}"));
                            }
                            crate::initiation::AdditionalCost::Uses {
                                card_id: src,
                                token_type,
                                amount,
                            } => {
                                parts.push(format!("额外费用：消耗 {src} {amount} {token_type}"));
                            }
                        }
                    }
                    for sm in &p.skill_modifiers {
                        parts.push(format!("检定技能值 {:+}", sm.delta));
                    }
                    OptionChoiceDto {
                        option_id: p.id.clone(),
                        label: parts.join(" · "),
                        enabled: true,
                    }
                })
                .collect();
            let default_option_id = legal
                .iter()
                .find(|(p, _, _)| p.opened_by.is_none())
                .map(|(p, _, _)| p.id.clone())
                .unwrap_or_else(|| legal[0].0.id.clone());
            let pi_id = format!("pi_path_{}_{}", card_id, self.snap.gen + 1);
            let req = InteractionRequest {
                interaction_id: pi_id.clone(),
                decider_id: inv_id.to_string(),
                prompt: format!("path_choice:{card_id}"),
                bind_key: "path_choice".into(),
                deadline_ms: None,
                always_prompt: true,
                payload: InteractionPayload::PickOption {
                    options,
                    optional: false,
                    default_option_id,
                },
            };
            self.pending_play_path_choice = Some(PendingPlayPathChoice {
                interaction_id: pi_id,
                inv_id: inv_id.to_string(),
                card_id: card_id.to_string(),
                ability_id: ability_id.map(ToString::to_string),
                paths: legal,
            });
            return self.open_interaction(req, seed);
        }

        let (path, eff_res, act_cost) = legal.into_iter().next().unwrap();
        let outcome = self.execute_chosen_play_path(
            inv_id,
            card_id,
            ability_id,
            &path,
            eff_res,
            act_cost,
            seed,
        )?;
        if let IrRunOutcome::NeedInteraction { interaction, .. } = outcome {
            return Ok(InteractionStepDto::NeedInteraction {
                gen: self.snap.gen,
                interaction,
            });
        }
        Ok(InteractionStepDto::Resolved {
            gen: self.snap.gen,
            audit,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_chosen_play_path(
        &mut self,
        inv_id: &str,
        card_id: &str,
        ability_id: Option<&str>,
        path: &crate::initiation::InitiationPath,
        eff_res: i32,
        act_cost: u32,
        seed: u64,
    ) -> Result<IrRunOutcome, HostError> {
        // 1. Deduct action cost & commit additional costs + armed skill modifiers
        let mut intents: Vec<Intent> = Vec::new();
        if act_cost > 0 {
            if let Some(seat) = self.snap.data.seats.get(inv_id) {
                intents.push(Intent::SetSeatActions {
                    investigator_id: inv_id.to_string(),
                    actions_remaining: (seat.actions_remaining - act_cost as i32).max(0),
                });
            }
        }
        for cost in &path.additional_costs {
            match cost {
                crate::initiation::AdditionalCost::Exhaust { card_id: src } => {
                    intents.push(Intent::SetExhausted {
                        card_id: src.clone(),
                        exhausted: true,
                    });
                }
                crate::initiation::AdditionalCost::Uses {
                    card_id: src,
                    token_type,
                    amount,
                } => {
                    if let Ok(Some(intent)) =
                        crate::cost::uses_pay_intent(&self.snap, src, token_type, *amount)
                    {
                        intents.push(intent);
                    }
                }
            }
        }
        for policy in crate::initiation::skill_mod_policies(path) {
            intents.push(Intent::ConstraintInsert { policy });
        }
        if !intents.is_empty() {
            let _ = self.commit_intents(&intents);
        }

        // 2. Spend effective resources (with Override + Branch deltas applied!)
        self.spend_resources(inv_id, eff_res);

        // 3. AOO only applies to non-Fast / non-Immediate plays (`act_cost > 0`)
        let aoo_stmts = if act_cost > 0 {
            self.build_aoo_statements(inv_id)
        } else {
            Vec::new()
        };

        let code = self
            .snap
            .data
            .board
            .cards
            .get(card_id)
            .map(|c| c.definition_id.clone())
            .unwrap_or_default();
        let ctype = self.snap.data.board.cards.get(card_id).map(|c| c.card_type);
        let dest_place = if ctype == Some(crate::world::CardType::Asset) {
            "play_area"
        } else {
            "investigator_discard"
        };
        self.move_card_between_places(inv_id, card_id, dest_place);

        if ctype == Some(crate::world::CardType::Asset) {
            // Always ensure a `tokens` region exists for EVERY Asset entering play so soakable
            // Allies (Guard Dog 01521, Beat Cop 01518, Dr. Milan 01533, etc.) without `uses`
            // are recognized by `damage::assign_candidates_direct` for damage/horror assignment!
            let tok_rid = self.ensure_card_tokens_region(card_id);
            if let Some((tok_kind, amt)) = self.defs.get(&code).and_then(|p| p.uses.clone()) {
                let _ = self.commit_intents(&[Intent::TransferToken {
                    token_type: tok_kind,
                    amount: amt,
                    from_region: crate::world::TOKEN_SUPPLY.into(),
                    to_region: tok_rid,
                }]);
            }
            self.snap.data.facts.chronicle.log.push(crate::world::LogEntry {
                text: format!("打出支援《{code}》（花费 {eff_res} 资源）"),
                round: self.snap.data.framework.round,
            });
            // Run `seq.initiation` after-hooks (e.g. `01512` Heirloom of Hyperborea on Spell play),
            // `crate::slot` overflow exact-cover reconciliation, and any AOO on Asset enter play!
            let mut chain = aoo_stmts;
            chain.push(IrStmt::Flow(FlowStmt {
                flow_id: "seq.initiation".into(),
                env: BTreeMap::from([
                    ("_after_only".into(), Value::Bool(true)),
                    ("ability_kind".into(), Value::String("play".into())),
                    ("card".into(), Value::String(card_id.into())),
                    ("subject".into(), Value::String(card_id.into())),
                    ("investigator".into(), Value::String(inv_id.into())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }));
            let mut exec = IrExecState::for_statements(chain, inv_id, inv_id, seed);
            exec.push_slot_reconcile(inv_id, card_id);
            return self.drive_ir_exec(exec);
        }

        let play_tag = if act_cost == 0 {
            "快速打出事件"
        } else {
            "打出事件"
        };
        self.snap.data.facts.chronicle.log.push(crate::world::LogEntry {
            text: format!("{play_tag}《{code}》（花费 {eff_res} 资源）"),
            round: self.snap.data.framework.round,
        });

        let init_after_stmt = IrStmt::Flow(FlowStmt {
            flow_id: "seq.initiation".into(),
            env: BTreeMap::from([
                ("_after_only".into(), Value::Bool(true)),
                ("ability_kind".into(), Value::String("play".into())),
                ("card".into(), Value::String(card_id.into())),
                ("subject".into(), Value::String(card_id.into())),
                ("investigator".into(), Value::String(inv_id.into())),
            ]),
            inserts: Vec::new(),
            body: Vec::new(),
        });
        if let Some(ab_id) = ability_id {
            if let Some(ab) = self.ir_corpus.get(ab_id).cloned() {
                let mut chain = aoo_stmts;
                chain.extend(ab.costs);
                chain.extend(ab.effects);
                chain.push(init_after_stmt);
                let exec = IrExecState::for_statements(chain, card_id, inv_id, seed);
                return self.drive_ir_exec(exec);
            }
            return self.trigger_ability(ab_id, card_id, inv_id, BTreeMap::new(), seed);
        }
        let exec = IrExecState::for_statements(vec![init_after_stmt], card_id, inv_id, seed);
        self.drive_ir_exec(exec)
    }

    fn dispatch_action_window_entry(
        &mut self,
        inv_id: &str,
        entry_id: &str,
        card_id: &str,
        ability_id: &str,
        seed: u64,
    ) -> Result<IrRunOutcome, HostError> {
        if let Some(loc_id) = entry_id.strip_prefix("basic:investigate:") {
            // Basic Investigate: AOO if engaged with ready enemy, then intellect skill test vs effective shroud
            let mut chain = self.build_aoo_statements(inv_id);
            let shroud =
                crate::ir::effective_location_shroud(&self.snap, &self.defs, &self.ir_corpus, loc_id);
            let mut env = BTreeMap::new();
            env.insert("skill".into(), Value::String("intellect".into()));
            env.insert("test_kind".into(), Value::String("investigation".into()));
            env.insert("investigator".into(), Value::String(inv_id.into()));
            env.insert("location".into(), Value::String(loc_id.into()));
            env.insert("difficulty".into(), Value::Number(shroud.into()));
            let discover_stmt = IrStmt::Flow(FlowStmt {
                flow_id: "seq.effect.discover_clue".into(),
                env: BTreeMap::from([
                    ("amount".into(), Value::Number(1.into())),
                    ("investigator".into(), Value::String(inv_id.into())),
                    ("location".into(), Value::String(loc_id.into())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            });
            let st_stmt = IrStmt::Flow(FlowStmt {
                flow_id: "seq.skill_test".into(),
                env,
                inserts: vec![FlowInsert {
                    at: "in_st_7_batch".into(),
                    body: vec![IrStmt::If(crate::ir::IfStmt {
                        pred: serde_json::json!({ "success": true }),
                        then: Box::new(discover_stmt),
                        else_branch: None,
                    })],
                }],
                body: Vec::new(),
            });
            chain.push(st_stmt);
            let exec = IrExecState::for_statements(chain, loc_id, inv_id, seed);
            return self.drive_ir_exec(exec);
        }
        if let Some(dest_id) = entry_id.strip_prefix("basic:move:") {
            let mut chain = self.build_aoo_statements(inv_id);
            chain.push(IrStmt::Flow(FlowStmt {
                flow_id: "seq.effect.move".into(),
                env: BTreeMap::from([
                    ("move_kind".into(), Value::String("move_to".into())),
                    ("subject_kind".into(), Value::String("investigator".into())),
                    ("subject".into(), Value::String(inv_id.into())),
                    ("destination".into(), Value::String(dest_id.into())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }));
            let exec = IrExecState::for_statements(chain, inv_id, inv_id, seed);
            return self.drive_ir_exec(exec);
        }
        if entry_id == "basic:draw" {
            let mut chain = self.build_aoo_statements(inv_id);
            chain.push(IrStmt::Flow(FlowStmt {
                flow_id: "seq.draw".into(),
                env: BTreeMap::from([
                    ("amount".into(), Value::Number(1.into())),
                    ("investigator".into(), Value::String(inv_id.into())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }));
            let exec = IrExecState::for_statements(chain, inv_id, inv_id, seed);
            return self.drive_ir_exec(exec);
        }
        if entry_id == "basic:resource" {
            let mut chain = self.build_aoo_statements(inv_id);
            chain.push(IrStmt::Flow(FlowStmt {
                flow_id: "seq.effect.gain_resource".into(),
                env: BTreeMap::from([
                    ("amount".into(), Value::Number(1.into())),
                    ("investigator".into(), Value::String(inv_id.into())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }));
            let exec = IrExecState::for_statements(chain, inv_id, inv_id, seed);
            return self.drive_ir_exec(exec);
        }
        if let Some(enemy_id) = entry_id.strip_prefix("basic:fight:") {
            let fight_val = crate::ir::effective_enemy_fight(
                &self.snap,
                &self.defs,
                &self.ir_corpus,
                enemy_id,
            );
            let mut env = BTreeMap::new();
            env.insert("skill".into(), Value::String("combat".into()));
            env.insert("test_kind".into(), Value::String("attack".into()));
            env.insert("investigator".into(), Value::String(inv_id.into()));
            env.insert("enemy".into(), Value::String(enemy_id.into()));
            env.insert("difficulty".into(), Value::Number(fight_val.into()));
            let deal_stmt = IrStmt::Flow(FlowStmt {
                flow_id: "seq.effect.deal".into(),
                env: BTreeMap::from([
                    ("kind".into(), Value::String("damage".into())),
                    ("amount".into(), Value::Number(1.into())),
                    ("target".into(), Value::String(enemy_id.into())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            });
            let st_stmt = IrStmt::Flow(FlowStmt {
                flow_id: "seq.skill_test".into(),
                env,
                inserts: vec![FlowInsert {
                    at: "in_st_7_batch".into(),
                    body: vec![IrStmt::If(crate::ir::IfStmt {
                        pred: serde_json::json!({ "success": true }),
                        then: Box::new(deal_stmt),
                        else_branch: None,
                    })],
                }],
                body: Vec::new(),
            });
            let exec = IrExecState::for_statements(vec![st_stmt], inv_id, inv_id, seed);
            return self.drive_ir_exec(exec);
        }
        if let Some(enemy_id) = entry_id.strip_prefix("basic:evade:") {
            let evade_val = crate::ir::effective_enemy_evade(
                &self.snap,
                &self.defs,
                &self.ir_corpus,
                enemy_id,
            );
            let mut env = BTreeMap::new();
            env.insert("skill".into(), Value::String("agility".into()));
            env.insert("test_kind".into(), Value::String("evasion_attempt".into()));
            env.insert("investigator".into(), Value::String(inv_id.into()));
            env.insert("enemy".into(), Value::String(enemy_id.into()));
            env.insert("difficulty".into(), Value::Number(evade_val.into()));
            let evade_stmt = IrStmt::Flow(FlowStmt {
                flow_id: "seq.effect.evade".into(),
                env: BTreeMap::from([("enemy".into(), Value::String(enemy_id.into()))]),
                inserts: Vec::new(),
                body: Vec::new(),
            });
            let st_stmt = IrStmt::Flow(FlowStmt {
                flow_id: "seq.skill_test".into(),
                env,
                inserts: vec![FlowInsert {
                    at: "in_st_7_batch".into(),
                    body: vec![IrStmt::If(crate::ir::IfStmt {
                        pred: serde_json::json!({ "success": true }),
                        then: Box::new(evade_stmt),
                        else_branch: None,
                    })],
                }],
                body: Vec::new(),
            });
            let exec = IrExecState::for_statements(vec![st_stmt], inv_id, inv_id, seed);
            return self.drive_ir_exec(exec);
        }
        if let Some(enemy_id) = entry_id.strip_prefix("basic:engage:") {
            let mut env = BTreeMap::new();
            env.insert("mode".into(), IrVal::Str("effect".into()));
            env.insert("placement".into(), IrVal::Str("enter_threat".into()));
            env.insert("enemy".into(), IrVal::Str(enemy_id.into()));
            env.insert("investigator".into(), IrVal::Str(inv_id.into()));
            return self.trigger_flow("seq.engage", env, enemy_id, inv_id, seed);
        }
        if let Some(act_id) = entry_id.strip_prefix("advance:") {
            let act_code = self
                .snap
                .data
                .board
                .cards
                .get(act_id)
                .map(|c| c.definition_id.as_str())
                .unwrap_or("");
            if let Some(need) = self.defs.get(act_code).and_then(|p| p.clue_threshold) {
                if let Some(tok_rid) = self.snap.region_id_for_place(inv_id, "tokens").cloned() {
                    let avail = self.snap.token_on_card(inv_id, "clue").min(need);
                    if avail > 0 {
                        let _ = self.commit_intents(&[Intent::TransferToken {
                            token_type: "clue".into(),
                            amount: avail,
                            from_region: tok_rid,
                            to_region: crate::world::TOKEN_SUPPLY.into(),
                        }]);
                    }
                }
            }
            let mut env = BTreeMap::new();
            env.insert("subject".into(), IrVal::Str(act_id.into()));
            return self.trigger_flow("seq.advance", env, act_id, inv_id, seed);
        }
        if let Some(code) = self
            .snap
            .data
            .board
            .cards
            .get(card_id)
            .map(|c| c.definition_id.clone())
        {
            self.snap.data.facts.chronicle.log.push(crate::world::LogEntry {
                text: format!("发动能力《{code}》"),
                round: self.snap.data.framework.round,
            });
        }
        if let Some(ab) = self.ir_corpus.get(ability_id).cloned() {
            // Record `limit` usage (`once_per`, `group_once_per`, `n/per`) for action-window activations!
            crate::ir::record_limit_use_in_snap(&mut self.snap, &ab, card_id);
            // If this `[action]` used a restricted trait bonus action (e.g. Daisy `01502` Tome action),
            // consume 1 use of that turn-scoped trait bonus counter!
            if ab.ability_kind == "action" {
                let (_, bonus_traits) = crate::ir::eval_constant_additional_actions(
                    &self.snap,
                    &self.defs,
                    &self.ir_corpus,
                    inv_id,
                );
                let blanks =
                    crate::ir::build_blank_table(&self.snap, &self.defs, &self.ir_corpus);
                let card_traits = crate::characteristic::effective_traits(
                    &self.snap.data,
                    &self.defs,
                    Some(&blanks),
                    card_id,
                );
                for tr in &bonus_traits {
                    if card_traits.iter().any(|ct| ct.eq_ignore_ascii_case(tr)) {
                        let cap = bonus_traits
                            .iter()
                            .filter(|x| x.eq_ignore_ascii_case(tr))
                            .count() as i32;
                        let key =
                            format!("bonus_trait_action:{inv_id}:{}", tr.to_ascii_lowercase());
                        let entry = self
                            .snap
                            .data
                            .limits
                            .counters
                            .entry(key.clone())
                            .or_insert_with(|| crate::world::LimitCounter {
                                limit_key: key,
                                spec_id: "additional_action".into(),
                                period: "turn".into(),
                                cap,
                                ..crate::world::LimitCounter::default()
                            });
                        if entry.used < cap {
                            entry.used += 1;
                            break;
                        }
                    }
                }
            }
            let skips_aoo = ab.ability_kind != "action"
                || matches!(
                    ab.action_type.as_deref(),
                    Some("fight" | "evade" | "parley" | "resign")
                )
                || ab.effects.iter().any(|s| {
                    matches!(
                        s,
                        IrStmt::Register(v)
                            if v.get("restriction").and_then(Value::as_str) == Some("skip_aoo")
                    )
                });
            let mut chain: Vec<IrStmt> = Vec::new();
            chain.extend(ab.costs);
            if !skips_aoo {
                chain.extend(self.build_aoo_statements(inv_id));
            }
            chain.extend(ab.effects);
            chain.push(IrStmt::Unregister(serde_json::json!({
                "lifetime": "this_action"
            })));
            let exec = IrExecState::for_statements(chain, card_id, inv_id, seed);
            return self.drive_ir_exec(exec);
        }
        self.trigger_ability(ability_id, card_id, inv_id, BTreeMap::new(), seed)
    }

    fn spend_resources(&mut self, inv_id: &str, amount: i32) {
        if amount <= 0 {
            return;
        }
        if let Some(res_rid) = self
            .snap
            .data
            .board
            .regions
            .iter()
            .find(|(_, r)| r.place == "resource_pool" && r.host_card_id == inv_id)
            .map(|(id, _)| id.clone())
        {
            let _ = self.commit_intents(&[Intent::TransferToken {
                token_type: "resource".into(),
                amount,
                from_region: res_rid,
                to_region: crate::world::TOKEN_SUPPLY.into(),
            }]);
        }
    }

    fn move_card_between_places(&mut self, inv_id: &str, card_id: &str, dest_place: &str) {
        let Some(from_rid) = self
            .snap
            .data
            .board
            .regions
            .iter()
            .find(|(_, r)| r.card_ids.iter().any(|c| c == card_id))
            .map(|(id, _)| id.clone())
        else {
            return;
        };
        let to_rid = self
            .snap
            .region_id_for_place(inv_id, dest_place)
            .cloned()
            .unwrap_or_else(|| {
                let rid = format!("{dest_place}_{inv_id}");
                self.snap
                    .data
                    .board
                    .regions
                    .entry(rid.clone())
                    .or_insert_with(|| crate::world::Region {
                        id: rid.clone(),
                        host_card_id: inv_id.into(),
                        place: dest_place.into(),
                        ..crate::world::Region::default()
                    });
                rid
            });
        if from_rid != to_rid {
            let _ = self.commit_intents(&[Intent::MoveCard {
                card_id: card_id.into(),
                from_region: from_rid,
                to_region: to_rid,
            }]);
        }
    }

    fn ensure_card_tokens_region(&mut self, card_id: &str) -> String {
        self.snap
            .region_id_for_place(card_id, "tokens")
            .cloned()
            .unwrap_or_else(|| {
                let rid = format!("tokens_{card_id}");
                self.snap
                    .data
                    .board
                    .regions
                    .entry(rid.clone())
                    .or_insert_with(|| crate::world::Region {
                        id: rid.clone(),
                        host_card_id: card_id.into(),
                        place: "tokens".into(),
                        ..crate::world::Region::default()
                    });
                rid
            })
    }

    fn build_aoo_statements(&self, inv_id: &str) -> Vec<IrStmt> {
        if crate::ir::has_active_restriction(
            &self.snap,
            &self.defs,
            &self.ir_corpus,
            inv_id,
            "skip_aoo",
            None,
        ) {
            return Vec::new();
        }
        let mut stmts = Vec::new();
        let ready_engaged: Vec<String> = self
            .snap
            .data
            .facts
            .relations
            .values()
            .filter_map(|r| match &r.body {
                crate::world::RelationBody::Engagement {
                    enemy_id,
                    investigator_id,
                } if investigator_id == inv_id => {
                    let ready = self
                        .snap
                        .data
                        .board
                        .cards
                        .get(enemy_id)
                        .is_some_and(|c| !c.exhausted);
                    let forbidden = crate::ir::has_active_restriction(
                        &self.snap,
                        &self.defs,
                        &self.ir_corpus,
                        inv_id,
                        "forbid_enemy_attack",
                        Some(enemy_id),
                    );
                    if ready && !forbidden {
                        Some(enemy_id.clone())
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .collect();
        for eid in ready_engaged {
            stmts.push(IrStmt::Flow(FlowStmt {
                flow_id: "seq.enemy.attack".into(),
                env: BTreeMap::from([
                    ("attack_kind".into(), Value::String("opportunity".into())),
                    ("enemy".into(), Value::String(eid)),
                    ("investigator".into(), Value::String(inv_id.into())),
                    ("exhaust_after".into(), Value::Bool(false)),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }));
        }
        stmts
    }

    /// Execute complete **Enemy Phase → Upkeep Phase → Mythos Phase** transition strictly
    /// through canonical `docs/fp-framework-rules-ir.json` + `docs/fp-keyword-ir.json` flows,
    /// returning back to Round N+1 Investigation Phase (suspending cleanly at the exact phase
    /// on any Hunter/Attack `AssignAmounts`, Hand-Size discard, Agenda Advance `PickOption`,
    /// or Encounter Treachery Revelation!).
    pub fn advance_round(&mut self, seed: u64) -> Result<IrRunOutcome, HostError> {
        let lead = self.snap.data.framework.lead_investigator_id.clone();
        let inv_ids: Vec<String> = self
            .snap
            .data
            .seats
            .iter()
            .filter(|(_, s)| !s.eliminated && !s.resigned)
            .map(|(id, _)| id.clone())
            .collect();
        let mut chain: Vec<IrStmt> = Vec::new();

        // ==================== End of Investigation Phase ====================
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.investigation".into(),
            env: BTreeMap::from([("step".into(), Value::String("turn_ends".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.investigation".into(),
            env: BTreeMap::from([("step".into(), Value::String("phase_ends".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));

        // ==================== Phase 3: Enemy Phase (3.1 -> 3.2 Hunter -> 3.3 Attacks -> 3.4 Ends) ====================
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.enemy".into(),
            env: BTreeMap::from([("step".into(), Value::String("phase_begins".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.enemy".into(),
            env: BTreeMap::from([("step".into(), Value::String("hunter_move".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        for inv_id in &inv_ids {
            chain.push(IrStmt::Flow(FlowStmt {
                flow_id: "seq.enemy".into(),
                env: BTreeMap::from([
                    ("step".into(), Value::String("engaged_attacks".into())),
                    ("investigator".into(), Value::String(inv_id.clone())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }));
        }
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.enemy".into(),
            env: BTreeMap::from([("step".into(), Value::String("phase_ends".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));

        // ==================== Phase 4: Upkeep Phase (4.1 -> 4.2 -> 4.3 Ready -> 4.4 Draw/Res -> 4.5 Hand Limit -> 4.6 Ends) ====================
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.upkeep".into(),
            env: BTreeMap::from([("step".into(), Value::String("phase_begins".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.upkeep".into(),
            env: BTreeMap::from([("step".into(), Value::String("flip_mini_cards".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.upkeep".into(),
            env: BTreeMap::from([("step".into(), Value::String("ready_exhausted".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.upkeep".into(),
            env: BTreeMap::from([("step".into(), Value::String("draw_and_resource".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        for inv_id in &inv_ids {
            chain.push(IrStmt::Flow(FlowStmt {
                flow_id: "seq.upkeep".into(),
                env: BTreeMap::from([
                    ("step".into(), Value::String("check_hand_size".into())),
                    ("investigator".into(), Value::String(inv_id.clone())),
                ]),
                inserts: Vec::new(),
                body: Vec::new(),
            }));
        }
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.upkeep".into(),
            env: BTreeMap::from([("step".into(), Value::String("phase_ends".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));

        // ==================== End of Round ====================
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.round".into(),
            env: BTreeMap::from([("step".into(), Value::String("round_ends".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));

        // ==================== Phase 1: Mythos Phase (Round N+1: 1.1 -> 1.2 Doom -> 1.3 Check -> 1.4 Encounter -> 1.5 Ends) ====================
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.mythos".into(),
            env: BTreeMap::from([("step".into(), Value::String("phase_begins".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.mythos".into(),
            env: BTreeMap::from([("step".into(), Value::String("place_doom".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.mythos.check_doom_threshold".into(),
            env: BTreeMap::new(),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.mythos".into(),
            env: BTreeMap::from([("step".into(), Value::String("draw_encounter".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.mythos".into(),
            env: BTreeMap::from([("step".into(), Value::String("phase_ends".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));

        // ==================== Phase 2: Round N+1 Investigation Begins ====================
        // `framework:inv_2_2` (`seq.investigation(turn_begins)`) refills the base 3 actions and
        // opens the turn-start trigger window (`01510` On the Lam). Add any constant `additional_action`
        // (`01548`/`01554` Leo De Luca) on top, BEFORE `phase_begins` so the Investigation banner
        // visibly displays the full action budget!
        for inv_id in &inv_ids {
            let (extra_actions, _) = crate::ir::eval_constant_additional_actions(
                &self.snap,
                &self.defs,
                &self.ir_corpus,
                inv_id,
            );
            if extra_actions > 0 {
                chain.push(IrStmt::TransferMarker(crate::ir::TransferMarkerStmt {
                    kind: Value::String("action".into()),
                    amount: Value::Number(extra_actions.into()),
                    from: Value::String(crate::world::TOKEN_SUPPLY.into()),
                    to: Value::String(inv_id.clone()),
                }));
            }
        }
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.investigation".into(),
            env: BTreeMap::from([
                ("step".into(), Value::String("turn_begins".into())),
                ("investigator".into(), Value::String(lead.clone())),
            ]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));
        chain.push(IrStmt::Flow(FlowStmt {
            flow_id: "seq.investigation".into(),
            env: BTreeMap::from([("step".into(), Value::String("phase_begins".into()))]),
            inserts: Vec::new(),
            body: Vec::new(),
        }));

        let exec = IrExecState::for_statements(chain, &lead, &lead, seed);
        self.drive_ir_exec(exec)
    }

    pub fn advance_round_json(&mut self, seed: u64) -> Result<String, HostError> {
        let out = self.advance_round(seed)?;
        serde_json::to_string(&out).map_err(|e| HostError::Json(e.to_string()))
    }

    fn record_interaction_resolution(
        &mut self,
        req: &InteractionRequest,
        ans: &InteractionAnswer,
        used_default: bool,
        auto_confirmed: bool,
    ) -> InteractionAuditEntry {
        if !req.bind_key.is_empty() {
            let slot = self.snap.run.memory.entry("interaction".into()).or_default();
            slot.insert(req.bind_key.clone(), encode_answer_for_memory(&ans.payload));
        }
        let audit = InteractionAuditEntry {
            interaction_id: req.interaction_id.clone(),
            decider_id: req.decider_id.clone(),
            prompt: req.prompt.clone(),
            bind_key: req.bind_key.clone(),
            answer: ans.payload.clone(),
            used_default,
            auto_confirmed,
            gen: self.snap.gen,
        };
        self.interaction_log.push(audit.clone());
        audit
    }

    // —— query ——

    pub fn query_stat(&self, base: i32, stat_key: &str) -> i32 {
        query_stat(&self.snap.data, base, stat_key)
    }

    // —— legal ——

    pub fn legal_play(&self, actor_id: &str) -> bool {
        legal(
            &self.snap.data,
            &GuardedAct::Play {
                actor_id: actor_id.into(),
            },
        ) == LegalVerdict::Ok
    }

    pub fn legal_draw(&self, actor_id: &str) -> bool {
        legal(
            &self.snap.data,
            &GuardedAct::Draw {
                actor_id: actor_id.into(),
            },
        ) == LegalVerdict::Ok
    }

    // —— commit / dry_run ——

    pub fn commit_intents(&mut self, intents: &[Intent]) -> Result<CommitReportDto, HostError> {
        let (snap, report) = commit(self.snap.clone(), intents).map_err(HostError::Commit)?;
        self.snap = snap;
        Ok(CommitReportDto {
            created: report.created,
            gen: self.snap.gen,
        })
    }

    pub fn dry_run_intents(&self, intents: &[Intent]) -> Result<CommitReportDto, HostError> {
        let report = dry_run(&self.snap, intents).map_err(HostError::Commit)?;
        Ok(CommitReportDto {
            created: report.created,
            gen: self.snap.gen,
        })
    }

    pub fn commit_json(&mut self, intents_json: &str) -> Result<CommitReportDto, HostError> {
        let dtos: Vec<IntentDto> =
            serde_json::from_str(intents_json).map_err(|e| HostError::Json(e.to_string()))?;
        let intents: Vec<Intent> = dtos.into_iter().map(IntentDto::into_intent).collect();
        self.commit_intents(&intents)
    }

    pub fn dry_run_json(&self, intents_json: &str) -> Result<CommitReportDto, HostError> {
        let dtos: Vec<IntentDto> =
            serde_json::from_str(intents_json).map_err(|e| HostError::Json(e.to_string()))?;
        let intents: Vec<Intent> = dtos.into_iter().map(IntentDto::into_intent).collect();
        self.dry_run_intents(&intents)
    }

    // —— Eff step / ask / answer ——

    pub fn run_draw_one(&mut self, investigator_id: &str) -> Result<StepOutcomeDto, HostError> {
        let eff = draw_one_eff(investigator_id, &self.snap).map_err(HostError::Eff)?;
        self.apply_step_result(run_to_ask_or_done(
            self.snap.clone(),
            &self.catalog,
            eff,
            MAX_EFF_STEPS,
        ))
    }

    pub fn answer_ask(&mut self, choice: &str) -> Result<StepOutcomeDto, HostError> {
        let pending = self.pending.take().ok_or(HostError::NoPendingAsk)?;
        let result = eff_answer(
            self.snap.clone(),
            &self.catalog,
            &pending.request,
            choice,
            pending.cont,
        );
        let result = match result {
            StepResult::Next { snap, cont } => {
                run_to_ask_or_done(snap, &self.catalog, cont, MAX_EFF_STEPS)
            }
            other => other,
        };
        self.apply_step_result(result)
    }

    pub fn has_pending_ask(&self) -> bool {
        self.pending.is_some()
    }

    fn apply_step_result(&mut self, result: StepResult) -> Result<StepOutcomeDto, HostError> {
        match result {
            StepResult::Done { snap } => {
                self.snap = snap;
                self.pending = None;
                self.pending_interaction = None;
                Ok(StepOutcomeDto::Done { gen: self.snap.gen })
            }
            StepResult::NeedAsk {
                snap,
                request,
                cont,
            } => {
                self.snap = snap;
                let ask = AskDto {
                    ask_id: request.ask_id.clone(),
                    kind: request.kind.clone(),
                    candidates: request.candidates.clone(),
                    default_value: request.default_value.clone(),
                    bind_key: request.bind_key.clone(),
                    controller_id: request.controller_id.clone(),
                };
                self.pending_interaction = Some(InteractionRequest {
                    interaction_id: request.ask_id.clone(),
                    decider_id: request.controller_id.clone(),
                    prompt: request.kind.clone(),
                    bind_key: request.bind_key.clone(),
                    deadline_ms: None,
                    always_prompt: false,
                    payload: InteractionPayload::PickOption {
                        options: request
                            .candidates
                            .iter()
                            .map(|c| OptionChoiceDto {
                                option_id: c.clone(),
                                label: c.clone(),
                                enabled: true,
                            })
                            .collect(),
                        optional: false,
                        default_option_id: request.default_value.clone(),
                    },
                });
                self.pending = Some(PendingAsk { request, cont });
                Ok(StepOutcomeDto::NeedAsk {
                    gen: self.snap.gen,
                    ask,
                })
            }
            StepResult::Halt { reason, .. } => {
                self.pending = None;
                self.pending_interaction = None;
                Ok(StepOutcomeDto::Halt {
                    reason,
                    gen: self.snap.gen,
                })
            }
            StepResult::Next { .. } => Err(HostError::Eff(
                "internal: Next leaked past run_to_ask_or_done".into(),
            )),
        }
    }
}

fn parse_ir_env_json(env_json: &str) -> Result<BTreeMap<String, IrVal>, HostError> {
    if env_json.trim().is_empty() {
        return Ok(BTreeMap::new());
    }
    let val: Value = serde_json::from_str(env_json).map_err(|e| HostError::Json(e.to_string()))?;
    let Some(obj) = val.as_object() else {
        return Err(HostError::Json("env_json must be a JSON object".into()));
    };
    Ok(obj
        .iter()
        .map(|(k, v)| (k.clone(), IrVal::from_json(v)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Board, Card, CardType, Data, Face, Region, RegionShape, Seat};
    use std::collections::BTreeMap;

    fn mini_draw_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "I".into(),
            Card {
                id: "I".into(),
                definition_id: "inv".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "I".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        cards.insert(
            "C1".into(),
            Card {
                id: "C1".into(),
                definition_id: "e1".into(),
                card_type: CardType::Event,
                owner_id: "P1".into(),
                controller_id: "I".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "deck_I".into(),
            Region {
                id: "deck_I".into(),
                shape: RegionShape::Deck,
                host_card_id: "I".into(),
                place: "deck".into(),
                card_ids: vec!["C1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "hand_I".into(),
            Region {
                id: "hand_I".into(),
                place: "hand".into(),
                host_card_id: "I".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("I".into(), Seat::fresh(3));
        Snapshot {
            data: Data {
                board: Board {
                    cards,
                    regions,
                    ..Board::default()
                },
                seats,
                ..Data::default()
            },
            gen: 1,
            ..Snapshot::default()
        }
    }

    #[test]
    fn session_commit_and_dry_run_json() {
        let mut s = RulesSession::with_snapshot(mini_draw_snap());
        let json = r#"[{"op":"move_card","card_id":"C1","from_region":"deck_I","to_region":"hand_I"}]"#;
        let dry = s.dry_run_json(json).unwrap();
        assert!(dry.created);
        assert!(s.snap.data.board.regions["deck_I"].card_ids.contains(&"C1".into()));
        let report = s.commit_json(json).unwrap();
        assert!(report.created);
        assert!(s.snap.data.board.regions["hand_I"].card_ids.contains(&"C1".into()));
        assert!(s.legal_play("I"));
    }

    #[test]
    fn session_draw_one_smoke() {
        let mut s = RulesSession::with_snapshot(mini_draw_snap());
        let out = s.run_draw_one("I").unwrap();
        assert!(matches!(out, StepOutcomeDto::Done { .. }));
        assert!(s.snap.data.board.regions["hand_I"].card_ids.contains(&"C1".into()));
        assert!(s.snap.data.board.regions["deck_I"].card_ids.is_empty());
    }

    #[test]
    fn snapshot_roundtrip_json() {
        let s = RulesSession::with_snapshot(mini_draw_snap());
        let j = s.snapshot_json().unwrap();
        let mut s2 = RulesSession::new();
        s2.load_snapshot_json(&j).unwrap();
        assert_eq!(s2.gen(), s.gen());
        assert!(s2.snap.data.board.cards.contains_key("I"));
    }

    #[test]
    fn session_interaction_lifecycle_open_invalid_submit_timeout_and_view_state() {
        let mut s = RulesSession::with_snapshot(mini_draw_snap());
        // 1. Open PickOption with 2 choices -> suspends
        let req_json = r#"{
            "interaction_id": "pi_opt_1",
            "decider_id": "I",
            "prompt": "choose_skill",
            "bind_key": "ritual_skill",
            "payload": {
                "kind": "pick_option",
                "options": [
                    {"option_id": "willpower", "label": "意志", "enabled": true},
                    {"option_id": "agility", "label": "敏捷", "enabled": true}
                ],
                "default_option_id": "willpower"
            }
        }"#;
        let step = s.open_interaction_json(req_json, 1).unwrap();
        assert!(matches!(step, InteractionStepDto::NeedInteraction { .. }));
        assert!(s.has_pending_interaction());

        // ViewState exposes pending_interaction read-only
        let vs: ViewStateDto = serde_json::from_str(&s.view_state_json().unwrap()).unwrap();
        assert_eq!(
            vs.pending_interaction.as_ref().unwrap().interaction_id,
            "pi_opt_1"
        );

        // 2. Submitting an invalid answer fails AND preserves pending_interaction!
        let bad = r#"{"interaction_id":"pi_opt_1","payload":{"kind":"picked_option","option_id":"combat"}}"#;
        assert!(s.submit_interaction_json(bad).is_err());
        assert!(s.has_pending_interaction());

        // 3. Valid submit resolves, writes Run.memory["interaction"]["ritual_skill"], logs audit
        let ok = r#"{"interaction_id":"pi_opt_1","payload":{"kind":"picked_option","option_id":"agility"}}"#;
        let res = s.submit_interaction_json(ok).unwrap();
        assert!(matches!(res, InteractionStepDto::Resolved { .. }));
        assert!(!s.has_pending_interaction());
        assert_eq!(s.snap.run.memory["interaction"]["ritual_skill"], "agility");
        assert_eq!(s.interaction_log().len(), 1);

        // 4. Timeout fallback resolves cleanly without hanging
        let req2 = r#"{
            "interaction_id": "pi_win_2",
            "decider_id": "I",
            "prompt": "response_window",
            "payload": {
                "kind": "response_window",
                "window_id": "rw_1",
                "timing_label": "after_investigate",
                "entries": [
                    {"entry_id": "e1", "card_id": "C1", "ability_id": "01533:reaction:0", "kind": "reaction", "label": "Milan", "enabled": true}
                ],
                "can_pass": true
            }
        }"#;
        assert!(matches!(
            s.open_interaction_json(req2, 0).unwrap(),
            InteractionStepDto::NeedInteraction { .. }
        ));
        let timed = s.resolve_interaction_timeout(7).unwrap();
        match timed {
            InteractionStepDto::Resolved { audit, .. } => {
                assert!(audit.used_default);
                assert_eq!(
                    audit.answer,
                    InteractionAnswerPayload::ResponseWindowChoice { entry_id: None }
                );
            }
            other => panic!("expected Resolved, got {other:?}"),
        }

        // 5. AutoChoiceMode::Random resolves non-Ask immediately
        s.set_auto_choice_mode_str("random").unwrap();
        let auto_step = s.open_interaction_json(req_json, 42).unwrap();
        assert!(matches!(auto_step, InteractionStepDto::Resolved { .. }));
        assert!(!s.has_pending_interaction());
    }
}
