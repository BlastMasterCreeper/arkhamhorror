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
    defs: DefinitionTable,
    ir_corpus: IrCorpus,
    ir_exec: Option<IrExecState>,
    active_action_window_inv: Option<String>,
    pending: Option<PendingAsk>,
    pending_interaction: Option<InteractionRequest>,
    auto_choice_mode: AutoChoiceMode,
    interaction_log: Vec<InteractionAuditEntry>,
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
        }
    }
}

impl RulesSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_snapshot(snap: Snapshot) -> Self {
        Self {
            snap,
            catalog: Catalog::new(),
            defs: DefinitionTable::default(),
            ir_corpus: IrCorpus::new(),
            ir_exec: None,
            active_action_window_inv: None,
            pending: None,
            pending_interaction: None,
            auto_choice_mode: AutoChoiceMode::Ask,
            interaction_log: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        self.snap = Snapshot::default();
        self.catalog = Catalog::new();
        self.defs = DefinitionTable::default();
        self.ir_corpus = IrCorpus::new();
        self.ir_exec = None;
        self.active_action_window_inv = None;
        self.pending = None;
        self.pending_interaction = None;
        self.interaction_log.clear();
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

    pub fn load_ir_json(&mut self, json: &str, source_label: &str) -> Result<usize, HostError> {
        self.ir_corpus
            .load_json_str(json, source_label)
            .map_err(|e| HostError::Ir(e.to_string()))
    }

    pub fn load_ir_canonical_dir(&mut self, docs_dir: &Path) -> Result<usize, HostError> {
        self.ir_corpus
            .load_canonical_dir(docs_dir)
            .map_err(|e| HostError::Ir(e.to_string()))
    }

    /// Initialize an authoritative preset scenario (preserving loaded `ir_corpus`),
    /// returning the initial read-only [`ViewStateDto`].
    pub fn init_preset_scenario(&mut self, scenario_id: &str) -> Result<ViewStateDto, HostError> {
        let (snap, defs) = match scenario_id {
            "the_gathering" => preset::build_notz_the_gathering(),
            other => {
                return Err(HostError::Ir(format!(
                    "unknown preset scenario_id: {other}"
                )))
            }
        };
        self.snap = snap;
        self.defs = defs;
        self.pending = None;
        self.pending_interaction = None;
        self.ir_exec = None;
        self.active_action_window_inv = None;
        self.interaction_log.clear();
        Ok(self.view_state())
    }

    pub fn init_preset_scenario_json(&mut self, scenario_id: &str) -> Result<String, HostError> {
        let vs = self.init_preset_scenario(scenario_id)?;
        serde_json::to_string(&vs).map_err(|e| HostError::Json(e.to_string()))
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
        let exec = IrExecState::for_flow(flow_id, step_env, source_card_id, controller_id, seed);
        self.drive_ir_exec(exec)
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
        self.pending = None;
        self.pending_interaction = None;
        self.ir_exec = None;
        self.active_action_window_inv = None;
        Ok(())
    }

    // —— Read-only ViewState & Unified Player Interaction ——

    pub fn view_state(&self) -> ViewStateDto {
        project_view_state(&self.snap, self.pending_interaction.as_ref())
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
            PreflightOutcome::FailedEmpty { reason } => Ok(InteractionStepDto::FailedEmpty {
                gen: self.snap.gen,
                reason,
            }),
            PreflightOutcome::AutoConfirmed { answer } => {
                let audit = self.record_interaction_resolution(&req, &answer, false, true);
                Ok(InteractionStepDto::Resolved {
                    gen: self.snap.gen,
                    audit,
                })
            }
            PreflightOutcome::NeedPlayer { request } => {
                if self.auto_choice_mode != AutoChoiceMode::Ask {
                    let answer = auto_answer(&request, self.auto_choice_mode, seed)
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
        let req = self.pending_interaction.take().unwrap();
        self.snap.run.focus.open_must_ask_id.clear();
        let audit = self.record_interaction_resolution(&req, &ans, false, false);
        self.resume_after_interaction(&req, &ans, audit, 0)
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
        let req = self
            .pending_interaction
            .take()
            .ok_or(HostError::NoPendingInteraction)?;
        self.snap.run.focus.open_must_ask_id.clear();
        let ans = auto_answer(&req, self.auto_choice_mode, seed).map_err(HostError::Interaction)?;
        let audit = self.record_interaction_resolution(&req, &ans, true, false);
        self.resume_after_interaction(&req, &ans, audit, seed)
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

        // 2. Investigation Action PlayerWindow dispatch
        if let Some(inv_id) = self.active_action_window_inv.take() {
            if let InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some(entry_id),
            } = &ans.payload
            {
                if let InteractionPayload::PlayerWindow { entries, .. } = &req.payload {
                    if let Some(entry) = entries.iter().find(|e| e.entry_id == *entry_id) {
                        if entry.action_cost > 0 {
                            if let Some(seat) = self.snap.data.seats.get_mut(&inv_id) {
                                seat.actions_remaining =
                                    (seat.actions_remaining - entry.action_cost as i32).max(0);
                            }
                        }
                        let outcome =
                            self.dispatch_action_window_entry(&inv_id, entry_id, &entry.card_id, &entry.ability_id, seed)?;
                        if let IrRunOutcome::NeedInteraction { interaction, .. } = outcome {
                            return Ok(InteractionStepDto::NeedInteraction {
                                gen: self.snap.gen,
                                interaction,
                            });
                        }
                    }
                }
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

    fn dispatch_action_window_entry(
        &mut self,
        inv_id: &str,
        entry_id: &str,
        card_id: &str,
        ability_id: &str,
        seed: u64,
    ) -> Result<IrRunOutcome, HostError> {
        if let Some(loc_id) = entry_id.strip_prefix("basic:investigate:") {
            // Basic Investigate: intellect skill test with ST.7 discover_clue(1)
            let mut env = BTreeMap::new();
            env.insert("skill".into(), Value::String("intellect".into()));
            env.insert("test_kind".into(), Value::String("investigation".into()));
            env.insert("investigator".into(), Value::String(inv_id.into()));
            env.insert("location".into(), Value::String(loc_id.into()));
            env.insert("difficulty".into(), Value::Number(2.into()));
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
            let synthetic = crate::ir::IrAbility {
                ability_id: "action:investigate".into(),
                ability_kind: "action".into(),
                card_code: None,
                campaign_id: None,
                scenario_id: None,
                play_form: None,
                action_type: Some("investigate".into()),
                active_zone: None,
                hook: None,
                condition: serde_json::json!({ "always": null }),
                limit: crate::ir::IrLimit::default(),
                costs: Vec::new(),
                effects: vec![st_stmt],
            };
            let exec = IrExecState::for_ability(&synthetic, loc_id, inv_id, BTreeMap::new(), seed);
            return self.drive_ir_exec(exec);
        }
        if let Some(dest_id) = entry_id.strip_prefix("basic:move:") {
            let mut env = BTreeMap::new();
            env.insert("move_kind".into(), IrVal::Str("move_to".into()));
            env.insert("subject_kind".into(), IrVal::Str("investigator".into()));
            env.insert("subject".into(), IrVal::Str(inv_id.into()));
            env.insert("destination".into(), IrVal::Str(dest_id.into()));
            return self.trigger_flow("seq.effect.move", env, inv_id, inv_id, seed);
        }
        if entry_id == "basic:draw" {
            let mut env = BTreeMap::new();
            env.insert("amount".into(), IrVal::Int(1));
            env.insert("investigator".into(), IrVal::Str(inv_id.into()));
            return self.trigger_flow("seq.draw", env, inv_id, inv_id, seed);
        }
        if entry_id == "basic:resource" {
            let mut env = BTreeMap::new();
            env.insert("amount".into(), IrVal::Int(1));
            env.insert("investigator".into(), IrVal::Str(inv_id.into()));
            return self.trigger_flow("seq.effect.gain_resource", env, inv_id, inv_id, seed);
        }
        if let Some(enemy_id) = entry_id.strip_prefix("basic:fight:") {
            let mut env = BTreeMap::new();
            env.insert("skill".into(), Value::String("combat".into()));
            env.insert("test_kind".into(), Value::String("attack".into()));
            env.insert("investigator".into(), Value::String(inv_id.into()));
            env.insert("enemy".into(), Value::String(enemy_id.into()));
            env.insert("difficulty".into(), Value::Number(4.into()));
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
            let synthetic = crate::ir::IrAbility {
                ability_id: "action:fight".into(),
                ability_kind: "action".into(),
                card_code: None,
                campaign_id: None,
                scenario_id: None,
                play_form: None,
                action_type: Some("fight".into()),
                active_zone: None,
                hook: None,
                condition: serde_json::json!({ "always": null }),
                limit: crate::ir::IrLimit::default(),
                costs: Vec::new(),
                effects: vec![st_stmt],
            };
            let exec = IrExecState::for_ability(&synthetic, inv_id, inv_id, BTreeMap::new(), seed);
            return self.drive_ir_exec(exec);
        }
        if let Some(act_id) = entry_id.strip_prefix("advance:") {
            if act_id == "c_act1" {
                // Spend 2 clues from investigator's tokens region to $supply
                if let Some(tok_rid) = self.snap.region_id_for_place(inv_id, "tokens").cloned() {
                    let avail = self.snap.token_on_card(inv_id, "clue").min(2);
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
        if entry_id.starts_with("play:") {
            // Move played Event from hand -> investigator_discard (or Asset -> play_area)
            if let Some(from_rid) = self
                .snap
                .data
                .board
                .regions
                .iter()
                .find(|(_, r)| r.card_ids.iter().any(|c| c == card_id))
                .map(|(id, _)| id.clone())
            {
                let ctype = self.snap.data.board.cards.get(card_id).map(|c| c.card_type);
                let dest_place = if ctype == Some(crate::world::CardType::Asset) {
                    "play_area"
                } else {
                    "investigator_discard"
                };
                let to_rid = self
                    .snap
                    .region_id_for_place(inv_id, dest_place)
                    .cloned()
                    .unwrap_or_else(|| {
                        let rid = format!("{dest_place}_{inv_id}");
                        self.snap.data.board.regions.entry(rid.clone()).or_insert_with(|| {
                            crate::world::Region {
                                id: rid.clone(),
                                host_card_id: inv_id.into(),
                                place: dest_place.into(),
                                ..crate::world::Region::default()
                            }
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
        }
        self.trigger_ability(ability_id, card_id, inv_id, BTreeMap::new(), seed)
    }

    /// Perform Upkeep + Next Round transition (ready cards, +1 resource, refill 3 actions,
    /// round += 1, reset per-round limits, place +1 doom on current Agenda and auto-advance if threshold met).
    pub fn advance_round(&mut self, seed: u64) -> Result<IrRunOutcome, HostError> {
        // 1. Ready all exhausted cards
        for card in self.snap.data.board.cards.values_mut() {
            card.exhausted = false;
        }
        // 2. Upkeep: refill 3 actions + +1 resource + draw 1 if deck non-empty
        let inv_ids: Vec<String> = self
            .snap
            .data
            .seats
            .iter()
            .filter(|(_, s)| !s.eliminated && !s.resigned)
            .map(|(id, _)| id.clone())
            .collect();
        for inv_id in &inv_ids {
            if let Some(seat) = self.snap.data.seats.get_mut(inv_id) {
                seat.actions_remaining = 3;
            }
            if let Some(res_rid) = self
                .snap
                .data
                .board
                .regions
                .iter()
                .find(|(_, r)| r.place == "resource_pool" && r.host_card_id == *inv_id)
                .map(|(id, _)| id.clone())
            {
                let _ = self.commit_intents(&[Intent::TransferToken {
                    token_type: "resource".into(),
                    amount: 1,
                    from_region: crate::world::TOKEN_SUPPLY.into(),
                    to_region: res_rid,
                }]);
            }
        }
        // 3. Reset per-round/per-turn ability limits & advance round counter
        self.snap
            .data
            .limits
            .counters
            .retain(|_, c| c.period != "round" && c.period != "turn");
        self.snap.data.framework.round += 1;
        self.snap.gen += 1;

        // 4. Mythos 1.2: place +1 doom on current Agenda; auto-advance Agenda 1a at doom >= 3
        let agenda_id = self.snap.data.framework.current_agenda_id.clone();
        if !agenda_id.is_empty() {
            let tok_rid = self
                .snap
                .region_id_for_place(&agenda_id, "tokens")
                .cloned()
                .unwrap_or_else(|| {
                    let rid = format!("tokens_{agenda_id}");
                    self.snap.data.board.regions.entry(rid.clone()).or_insert_with(|| {
                        crate::world::Region {
                            id: rid.clone(),
                            host_card_id: agenda_id.clone(),
                            place: "tokens".into(),
                            ..crate::world::Region::default()
                        }
                    });
                    rid
                });
            let _ = self.commit_intents(&[Intent::TransferToken {
                token_type: "doom".into(),
                amount: 1,
                from_region: crate::world::TOKEN_SUPPLY.into(),
                to_region: tok_rid,
            }]);
            if agenda_id == "c_agenda1" && self.snap.token_on_card(&agenda_id, "doom") >= 3 {
                let lead = self.snap.data.framework.lead_investigator_id.clone();
                let mut env = BTreeMap::new();
                env.insert("subject".into(), IrVal::Str(agenda_id.clone()));
                return self.trigger_flow("seq.advance", env, &agenda_id, &lead, seed);
            }
        }

        Ok(IrRunOutcome::Done {
            gen: self.snap.gen,
            created: true,
            trace: vec![format!("advance_round:{}", self.snap.data.framework.round)],
        })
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
