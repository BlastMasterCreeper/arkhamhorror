//! Suspendable FP IR continuation-stack interpreter integrated with the 5-kind PI contract.
//!
//! Executes compiled `IrAbility` / `IrStmt` trees against `Snapshot` + `IrCorpus` + `DefinitionTable`.
//! Whenever execution hits a player decision (`select`, multi-target `AssignAmounts`,
//! `ResponseWindow` reactions, or `PlayerWindow`), it freezes the exact continuation stack
//! inside [`IrExecState`], emits an [`InteractionRequest`], and resumes deterministically
//! upon receiving the validated [`InteractionAnswer`].

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::chaos::ChaosToken;
use crate::characteristic::{routes_to_victory_display, DefinitionTable};
use crate::choice::AutoChoiceMode;
use crate::damage::{assign_candidates_direct, card_assign_remaining, Affliction};
use crate::intent::{commit, Intent};
use crate::interaction::{
    auto_answer, from_entity_ids, preflight_request, validate_answer, AssignTargetDto,
    InteractionAnswer, InteractionAnswerPayload, InteractionError, InteractionPayload,
    InteractionRequest, OptionChoiceDto, PreflightOutcome, QuantitySpec, WindowEntryDto,
};
use crate::ir::constants::{
    build_blank_table, card_bearer_host, constant_first_action_extra_cost,
    discard_if_zero_token_kind, effective_health_with_constants, effective_location_connections,
    effective_sanity_with_constants, effective_substituted_skill, eval_constant_additional_actions,
    eval_constant_stat_breakdown, has_active_restriction, has_active_rule,
    has_constant_restriction, has_double_negative_chaos_modifiers, is_card_active_in_play,
    is_commit_only_own_test, max_committed_per_test, override_investigation_skill,
    treat_chaos_token_as,
};
use crate::ir::eval::{
    card_zone_of, eval_expr, eval_expr_with_corpus, resolve_location_of, zone_class_of,
    zone_matches, IrEnv, IrVal,
};
use crate::ir::schema::{FlowInsert, FlowStmt, IrAbility, IrCorpus, IrStmt, SelectStmt};
use crate::world::{
    CardType, CommittedCardIconsEntry, Face, GainedCharacteristic, InfoShell, LogEntry,
    ModifierPayload, Policy, PolicyBody, Region, RegionShape, Relation, RelationBody, SkillTest,
    SkillTestModifierEntry, Snapshot, Subject, TOKEN_SUPPLY,
};

const MAX_IR_STEPS: usize = 4096;

/// Outcome of stepping or resuming an [`IrExecState`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum IrRunOutcome {
    Done {
        gen: u64,
        created: bool,
        trace: Vec<String>,
    },
    NeedInteraction {
        gen: u64,
        interaction: InteractionRequest,
    },
    Halt {
        gen: u64,
        reason: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct InlineListenerRecord {
    pid: String,
    flow_id: String,
    step: Option<String>,
    slot: String,
    bearer_id: String,
    source_card_id: String,
    controller_id: String,
    lifetime: String,
    body: Vec<IrStmt>,
}

#[derive(Clone, Debug)]
struct HookInvocation {
    ability_id: String,
    source_card_id: String,
    controller_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FlowPhase {
    When,
    Resolve,
    After,
}

#[derive(Clone, Debug)]
enum IrFrame {
    Seq(VecDeque<IrStmt>),
    ThenContinue {
        after: Box<IrStmt>,
    },
    RepeatOver {
        bind_key: String,
        remaining: VecDeque<IrVal>,
        body: Vec<IrStmt>,
    },
    RepeatTimes {
        remaining: u32,
        body: Vec<IrStmt>,
    },
    RepeatUntil {
        until: Value,
        body: Vec<IrStmt>,
        iters_left: u32,
    },
    RestoreEnv(IrEnv),
    RestoreFlowId(String),
    RestoreHookContext {
        source_card_id: String,
        controller_id: String,
        triggerer_id: String,
    },
    SetLastCreated(bool),
    EnterHook(HookInvocation),
    /// Delayed inline listener registered via `register { listener_fire, body }`
    /// (e.g. `01104:cultist:std/hard`, `01104:skull:hard`, `01120:tablet`, `01502/01503:elder_sign`).
    EnterInlineListener(InlineListenerRecord),
    /// Active pulled chaos token awaiting post-pull `when` responses (`01505`, `01692`) before ST.4 symbol hooks.
    ChaosTokenResolve {
        token_id: String,
        token_kind: String,
        numeric_mod: i32,
        cancelled: bool,
        treat_as: Option<String>,
    },
    /// Repeatable ST.2 `[free]` / test-relevant `fast_window` trigger loop (`01517` Physical Training, etc.).
    SkillTestFreeWindow {
        passed: bool,
    },
    /// Deferred enemy move completion after `primitive: "move_card", slot: "simultaneous"` (`01541` Disc of Itzamna).
    CompleteDeferredMove {
        card_id: String,
        dest_str: String,
        index: Option<String>,
    },
    FlowEnvelope {
        flow_id: String,
        step: Option<String>,
        phase: FlowPhase,
        env_backup: IrEnv,
        inserts: Vec<FlowInsert>,
        body: Vec<IrStmt>,
        /// Reactions already fired during this phase so we do not re-offer the same entry.
        fired_reactions: BTreeSet<String>,
        /// Set true by `seq.interrupt.cancel` or `seq.replace.instead` in `When` phase to skip `Resolve`.
        cancelled: bool,
    },
    SkillTestStep {
        phase: SkillTestRuntimePhase,
        inserts: Vec<FlowInsert>,
        env_backup: IrEnv,
    },
    /// Authoritative `crate::slot` overflow exact-cover reconciliation after an Asset enters `play_area`.
    SlotReconcile {
        inv_id: String,
        entering_card_id: String,
    },
    /// Post-Assign simultaneous damage/horror token write & defeat threshold check
    /// (runs AFTER ONE combined post-Assign `WHEN` window).
    ApplyDealLegs {
        damage_legs: Vec<(String, i32)>,
        horror_legs: Vec<(String, i32)>,
        cause_source: String,
        primary: String,
    },
    /// Unified timing-window return loop (RR Nested Sequences / ResponseWindow):
    /// dispatches non-objective Forced/Keyword hooks first, then repeatedly offers
    /// remaining eligible optional Reactions/Fast-Timing cards after each resolved
    /// response until the player passes or no valid responses remain, and finally
    /// runs any deferred `:objective:` hooks at that timing point.
    ResponseLoop {
        flow_id: String,
        step: Option<String>,
        slot: String,
        fired: BTreeSet<String>,
        forced_dispatched: bool,
        passed: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SkillTestRuntimePhase {
    AfterSt1Inserts,
    St2CommitWindow,
    St2FreeWindow,
    RevealChaos,
    DetermineSuccessWould,
    DetermineSuccessRecomputeAndPrompt,
    DetermineSuccessAfterWindow,
    St7Inserts,
    St7AfterWindow,
    BeforeSt8Inserts,
    St8EndAfterWindow,
    Cleanup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DealAssignMode {
    Single(Affliction),
    Bundled,
}

#[derive(Clone, Debug)]
enum PendingSuspension {
    Select {
        bind_key: String,
        mode_assign: bool,
        request: InteractionRequest,
    },
    ResponseWindow {
        request: InteractionRequest,
        /// `entry_id` -> `(ability_id, source_card_id, controller_id)`
        entries: BTreeMap<String, HookInvocation>,
    },
    SkillTestFreeWindow {
        request: InteractionRequest,
        entries: BTreeMap<String, HookInvocation>,
    },
    DealAssign {
        mode: DealAssignMode,
        fixed_damage: Vec<(String, i32)>,
        fixed_horror: Vec<(String, i32)>,
        cause_source: String,
        primary_target: String,
        request: InteractionRequest,
    },
    SkillTestCommit {
        request: InteractionRequest,
    },
    /// Player confirmation pause (Encounter/Weakness Reveal buffer & Chaos Token Reveal banner).
    ConfirmAck {
        request: InteractionRequest,
    },
    SlotDiscard {
        inv_id: String,
        board: crate::slot::SlotBoard,
        request: InteractionRequest,
    },
    SearchPick {
        inv_id: String,
        outcome: String,
        bind_picked: String,
        shuffle_region: Option<String>,
        request: InteractionRequest,
    },
    SearchReorder {
        deck_rid: String,
        remaining: Vec<String>,
        placed: Vec<String>,
        request: InteractionRequest,
    },
    ChaosPickResolve {
        drawn: Vec<ChaosToken>,
        ignore_rest: bool,
        request: InteractionRequest,
    },
}

/// Suspendable execution state of an active FP IR flow or ability.
#[derive(Clone, Debug)]
pub struct IrExecState {
    frames: Vec<IrFrame>,
    pub env: IrEnv,
    seed: u64,
    next_pi_seq: u64,
    last_created: bool,
    trace: Vec<String>,
    pending: Option<PendingSuspension>,
    /// Per-execution ability usage count (backed also by `Snapshot.data.limits`).
    used_limits: BTreeMap<String, u32>,
    /// Active flow_id on top of the dynamic flow call stack (for `causing_flow` propagation).
    current_flow_id: String,
    /// When true, EVERY `seq.skill_test` (including Treachery Revelations & .45 Automatic)
    /// pauses at ST.2 to let the player commit hand cards.
    pub interactive_skill_tests: bool,
    /// When true, pauses with a confirmation prompt right when an Encounter/Weakness card is drawn
    /// (before Revelation/Spawn settles) and right after a Chaos Token is revealed (before ST.7/ST.8).
    pub interactive_reveal_prompts: bool,
    /// Dry-run flags used by `check_ability_validity` (L6 cost payable & L7 effect potential).
    dry_run_mode: bool,
    dry_run_checking_costs: bool,
    dry_run_aborted: bool,
    dry_run_changed: bool,
}

impl IrExecState {
    pub fn for_flow(
        flow_id: impl Into<String>,
        step_env: BTreeMap<String, IrVal>,
        source_card_id: impl Into<String>,
        controller_id: impl Into<String>,
        seed: u64,
    ) -> Self {
        let flow_id = flow_id.into();
        let step = step_env
            .get("step")
            .and_then(IrVal::as_str)
            .map(ToString::to_string);
        let source_card_id = source_card_id.into();
        let controller_id = controller_id.into();
        let mut env = IrEnv {
            source_card_id: source_card_id.clone(),
            controller_id: controller_id.clone(),
            triggerer_id: controller_id.clone(),
            performing_id: controller_id,
            causing_flow: String::new(),
            active_ability_id: String::new(),
            step_env,
            flow_envs: Vec::new(),
            memory: BTreeMap::new(),
            locals: BTreeMap::new(),
        };
        if let Some(subj) = env.step_env.get("card").cloned() {
            env.step_env.entry("subject".into()).or_insert(subj);
        }
        if let Some(en) = env.step_env.get("enemy").cloned() {
            env.step_env.entry("subject".into()).or_insert(en);
        }
        let backup = env.clone();
        Self {
            current_flow_id: flow_id.clone(),
            frames: vec![IrFrame::FlowEnvelope {
                flow_id,
                step,
                phase: FlowPhase::When,
                env_backup: backup,
                inserts: Vec::new(),
                body: Vec::new(),
                fired_reactions: BTreeSet::new(),
                cancelled: false,
            }],
            env,
            seed,
            next_pi_seq: 1,
            last_created: false,
            trace: Vec::new(),
            pending: None,
            used_limits: BTreeMap::new(),
            interactive_skill_tests: false,
            interactive_reveal_prompts: false,
            dry_run_mode: false,
            dry_run_checking_costs: false,
            dry_run_aborted: false,
            dry_run_changed: false,
        }
    }

    pub fn for_ability(
        ability: &IrAbility,
        source_card_id: impl Into<String>,
        controller_id: impl Into<String>,
        step_env: BTreeMap<String, IrVal>,
        seed: u64,
    ) -> Self {
        let controller_id = controller_id.into();
        let env = IrEnv {
            source_card_id: source_card_id.into(),
            controller_id: controller_id.clone(),
            triggerer_id: controller_id.clone(),
            performing_id: controller_id,
            causing_flow: String::new(),
            active_ability_id: ability.ability_id.clone(),
            step_env,
            flow_envs: Vec::new(),
            memory: BTreeMap::new(),
            locals: BTreeMap::new(),
        };
        let mut stmts = VecDeque::new();
        for c in &ability.costs {
            stmts.push_back(c.clone());
        }
        for e in &ability.effects {
            stmts.push_back(e.clone());
        }
        Self {
            frames: vec![IrFrame::Seq(stmts)],
            env,
            seed,
            next_pi_seq: 1,
            last_created: false,
            trace: vec![format!("ability:{}", ability.ability_id)],
            pending: None,
            used_limits: BTreeMap::new(),
            current_flow_id: String::new(),
            interactive_skill_tests: false,
            interactive_reveal_prompts: false,
            dry_run_mode: false,
            dry_run_checking_costs: false,
            dry_run_aborted: false,
            dry_run_changed: false,
        }
    }

    /// Build a multi-statement sequential execution state (used for Enemy + Mythos phase chains).
    pub fn for_statements(
        stmts: Vec<IrStmt>,
        source_card_id: impl Into<String>,
        controller_id: impl Into<String>,
        seed: u64,
    ) -> Self {
        let controller_id = controller_id.into();
        let env = IrEnv {
            source_card_id: source_card_id.into(),
            controller_id: controller_id.clone(),
            triggerer_id: controller_id.clone(),
            performing_id: controller_id,
            causing_flow: String::new(),
            active_ability_id: String::new(),
            step_env: BTreeMap::new(),
            flow_envs: Vec::new(),
            memory: BTreeMap::new(),
            locals: BTreeMap::new(),
        };
        Self {
            frames: vec![IrFrame::Seq(stmts.into())],
            env,
            seed,
            next_pi_seq: 1,
            last_created: false,
            trace: vec!["stmts".into()],
            pending: None,
            used_limits: BTreeMap::new(),
            current_flow_id: String::new(),
            interactive_skill_tests: false,
            interactive_reveal_prompts: false,
            dry_run_mode: false,
            dry_run_checking_costs: false,
            dry_run_aborted: false,
            dry_run_changed: false,
        }
    }

    /// Build a dry-run execution state from an explicit [`IrEnv`] + statement list (L6 / L7 validity).
    fn for_dry_run(stmts: Vec<IrStmt>, env: IrEnv, checking_costs: bool) -> Self {
        Self {
            frames: vec![IrFrame::Seq(stmts.into())],
            env,
            seed: 1,
            next_pi_seq: 1,
            last_created: false,
            trace: Vec::new(),
            pending: None,
            used_limits: BTreeMap::new(),
            current_flow_id: String::new(),
            interactive_skill_tests: false,
            interactive_reveal_prompts: false,
            dry_run_mode: true,
            dry_run_checking_costs: checking_costs,
            dry_run_aborted: false,
            dry_run_changed: false,
        }
    }

    /// Cancel the nearest enclosing `FlowEnvelope` still in `When`/`Resolve` phase
    /// (used by `seq.interrupt.cancel` and `seq.replace.instead` in `When` windows).
    fn cancel_enclosing_flow(&mut self) {
        for frame in self.frames.iter_mut().rev() {
            if let IrFrame::FlowEnvelope {
                phase, cancelled, ..
            } = frame
            {
                if matches!(phase, FlowPhase::When | FlowPhase::Resolve) && !*cancelled {
                    *cancelled = true;
                    break;
                }
            }
        }
    }

    /// Append a `crate::slot` overflow exact-cover reconciliation frame onto the top of the stack.
    pub fn push_slot_reconcile(
        &mut self,
        inv_id: impl Into<String>,
        entering_card_id: impl Into<String>,
    ) {
        self.frames.push(IrFrame::SlotReconcile {
            inv_id: inv_id.into(),
            entering_card_id: entering_card_id.into(),
        });
    }

    pub fn pending_interaction(&self) -> Option<&InteractionRequest> {
        self.pending.as_ref().map(|p| match p {
            PendingSuspension::Select { request, .. }
            | PendingSuspension::ResponseWindow { request, .. }
            | PendingSuspension::SkillTestFreeWindow { request, .. }
            | PendingSuspension::DealAssign { request, .. }
            | PendingSuspension::SkillTestCommit { request }
            | PendingSuspension::ConfirmAck { request }
            | PendingSuspension::SlotDiscard { request, .. }
            | PendingSuspension::SearchPick { request, .. }
            | PendingSuspension::SearchReorder { request, .. }
            | PendingSuspension::ChaosPickResolve { request, .. } => request,
        })
    }

    pub fn is_finished(&self) -> bool {
        self.pending.is_none() && self.frames.is_empty()
    }

    fn alloc_pi_id(&mut self, tag: &str) -> String {
        let id = format!("ir_{tag}_{}", self.next_pi_seq);
        self.next_pi_seq += 1;
        id
    }

    fn next_auto_seed(&self, snap: &mut Snapshot, mode: AutoChoiceMode) -> u64 {
        if mode == AutoChoiceMode::Random {
            crate::rng::next_u64_for_snap(snap, self.seed)
        } else {
            self.seed
        }
    }

    /// Resume a suspended execution with a player/timeout [`InteractionAnswer`].
    pub fn submit_answer(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        answer: &InteractionAnswer,
    ) -> Result<IrRunOutcome, InteractionError> {
        let Some(pending) = self.pending.as_ref() else {
            return Ok(IrRunOutcome::Done {
                gen: snap.gen,
                created: self.last_created,
                trace: self.trace.clone(),
            });
        };
        let req = match pending {
            PendingSuspension::Select { request, .. }
            | PendingSuspension::ResponseWindow { request, .. }
            | PendingSuspension::SkillTestFreeWindow { request, .. }
            | PendingSuspension::DealAssign { request, .. }
            | PendingSuspension::SkillTestCommit { request }
            | PendingSuspension::ConfirmAck { request }
            | PendingSuspension::SlotDiscard { request, .. }
            | PendingSuspension::SearchPick { request, .. }
            | PendingSuspension::SearchReorder { request, .. }
            | PendingSuspension::ChaosPickResolve { request, .. } => request,
        };
        validate_answer(req, answer)?;
        // Enforce `max_committed_per_test` (e.g. `01589` Guts / `01590` Perception / `01591` Overpower / `01593` Unexpected Courage)
        if matches!(pending, PendingSuspension::SkillTestCommit { .. }) {
            if let InteractionAnswerPayload::PickedEntities { entity_ids } = &answer.payload {
                let mut per_code_counts: BTreeMap<String, usize> = BTreeMap::new();
                for cid in entity_ids {
                    if let Some(card) = snap.data.board.cards.get(cid) {
                        let count = per_code_counts
                            .entry(card.definition_id.clone())
                            .or_insert(0);
                        *count += 1;
                        if let Some(max_allowed) = max_committed_per_test(snap, defs, corpus, cid) {
                            if *count > max_allowed {
                                return Err(InteractionError::InvalidSpec(format!(
                                    "max_committed_per_test exceeded for {} (max {max_allowed})",
                                    card.definition_id
                                )));
                            }
                        }
                    }
                }
            }
        }
        // Authoritative kernel re-validation for `SlotDiscard` exact-cover (43 §3.3.5)
        if let PendingSuspension::SlotDiscard { board, .. } = pending {
            if let InteractionAnswerPayload::PickedEntities { entity_ids } = &answer.payload {
                let chosen: BTreeSet<String> = entity_ids.iter().cloned().collect();
                let blanks = super::constants::build_blank_table(snap, defs, corpus);
                let ctx = crate::slot::AssignCtx {
                    data: &snap.data,
                    defs,
                    blanks: Some(&blanks),
                };
                crate::slot::validate_discard_selection(board, &ctx, &chosen).map_err(|e| {
                    InteractionError::InvalidSpec(format!("invalid slot exact cover: {e:?}"))
                })?;
            }
        }
        let pending = self.pending.take().unwrap();
        self.apply_pending_answer(snap, defs, corpus, pending, answer);
        Ok(self.drive(snap, defs, corpus, mode))
    }

    fn apply_pending_answer(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        pending: PendingSuspension,
        answer: &InteractionAnswer,
    ) {
        match pending {
            PendingSuspension::Select {
                bind_key,
                mode_assign,
                ..
            } => {
                let bound = match &answer.payload {
                    InteractionAnswerPayload::PickedEntities { entity_ids } => {
                        if entity_ids.len() == 1 && !mode_assign {
                            IrVal::Str(entity_ids[0].clone())
                        } else {
                            IrVal::List(entity_ids.iter().cloned().map(IrVal::Str).collect())
                        }
                    }
                    InteractionAnswerPayload::PickedOption { option_id } => option_id
                        .as_ref()
                        .map(|s| IrVal::Str(s.clone()))
                        .unwrap_or(IrVal::Null),
                    InteractionAnswerPayload::AssignedAmounts { allocations } => IrVal::Map(
                        allocations
                            .iter()
                            .map(|(k, &v)| (k.clone(), i64::from(v)))
                            .collect(),
                    ),
                    _ => IrVal::Null,
                };
                self.trace.push(format!("select:{bind_key}={}", bound.to_memory_string()));
                self.bind_memory(snap, &bind_key, bound);
                self.last_created = true;
            }
            PendingSuspension::ResponseWindow { entries, .. } => {
                match &answer.payload {
                    InteractionAnswerPayload::ResponseWindowChoice {
                        entry_id: Some(eid),
                    } => {
                        if let Some(inv) = entries.get(eid).cloned() {
                            // Mark ONLY the chosen reaction as fired in the waiting `ResponseLoop`
                            // so all OTHER un-triggered reactions remain available upon timing return!
                            if let Some(IrFrame::ResponseLoop { fired, .. }) = self.frames.last_mut()
                            {
                                fired.insert(format!("{}:{}", inv.ability_id, inv.source_card_id));
                            }
                            if let Some(ab) = corpus.get(&inv.ability_id) {
                                self.record_limit_use(snap, ab, &inv.source_card_id);
                                self.trace.push(format!("reaction:{}", ab.ability_id));
                                // Fast-timing events played from hand (e.g. `01522` Evidence!, `01523` Dodge)
                                // must pay their effective resource cost and move from hand to discard!
                                if ab.play_form.as_deref() == Some("fast_timing")
                                    && !inv.source_card_id.is_empty()
                                {
                                    if let Some(card) =
                                        snap.data.board.cards.get(&inv.source_card_id).cloned()
                                    {
                                        let base = crate::initiation::default_play_path(
                                            &inv.source_card_id,
                                            true,
                                        );
                                        let composed = super::constants::compose_card_play_paths(
                                            snap,
                                            defs,
                                            corpus,
                                            &inv.controller_id,
                                            &inv.source_card_id,
                                            base,
                                        );
                                        let delta = composed
                                            .first()
                                            .map(|p| p.resource_cost_delta)
                                            .unwrap_or(0);
                                        let printed = defs
                                            .get(&card.definition_id)
                                            .and_then(|p| p.cost)
                                            .unwrap_or(0);
                                        let eff_cost =
                                            crate::initiation::fold_effective_resource_cost(
                                                &snap.data, printed, delta,
                                            );
                                        if eff_cost > 0 {
                                            let _ = transfer_marker_world(
                                                snap,
                                                "resource",
                                                eff_cost,
                                                &inv.controller_id,
                                                TOKEN_SUPPLY,
                                            );
                                        }
                                        if card.card_type == CardType::Event {
                                            let _ = move_card_to_target(
                                                snap,
                                                &inv.source_card_id,
                                                "investigator_discard",
                                            );
                                        }
                                        self.push_log(
                                            snap,
                                            format!(
                                                "快速打出《{}》（花费 {eff_cost} 资源）",
                                                card.definition_id
                                            ),
                                        );
                                    }
                                } else if !inv.source_card_id.is_empty() {
                                    let tag = card_code_tag(snap, &inv.source_card_id);
                                    self.push_log(snap, format!("触发反应：{tag}"));
                                }
                                self.frames.push(IrFrame::RestoreHookContext {
                                    source_card_id: self.env.source_card_id.clone(),
                                    controller_id: self.env.controller_id.clone(),
                                    triggerer_id: self.env.triggerer_id.clone(),
                                });
                                let host = card_bearer_host(snap, &inv.source_card_id);
                                self.env.source_card_id = inv.source_card_id;
                                self.env.controller_id = inv.controller_id;
                                if !host.is_empty() {
                                    self.env.triggerer_id = host;
                                }
                                let mut stmts = VecDeque::new();
                                for c in &ab.costs {
                                    stmts.push_back(c.clone());
                                }
                                for e in &ab.effects {
                                    stmts.push_back(e.clone());
                                }
                                self.frames.push(IrFrame::Seq(stmts));
                            }
                        }
                    }
                    InteractionAnswerPayload::ResponseWindowChoice { entry_id: None } => {
                        // Player explicitly passed this response window -> mark `passed = true`
                        // so `ResponseLoop` skips remaining optional responses and runs any deferred objectives!
                        if let Some(IrFrame::ResponseLoop { passed, .. }) = self.frames.last_mut() {
                            *passed = true;
                        }
                    }
                    _ => {}
                }
            }
            PendingSuspension::DealAssign {
                mode,
                fixed_damage,
                fixed_horror,
                cause_source,
                primary_target,
                ..
            } => {
                if let InteractionAnswerPayload::AssignedAmounts { allocations } = &answer.payload {
                    let (dmg_legs, hor_legs) = match mode {
                        DealAssignMode::Single(Affliction::Damage) => {
                            let legs: Vec<(String, i32)> = allocations
                                .iter()
                                .filter(|(_, &v)| v > 0)
                                .map(|(k, &v)| (k.clone(), v as i32))
                                .collect();
                            (legs, fixed_horror)
                        }
                        DealAssignMode::Single(Affliction::Horror) => {
                            let legs: Vec<(String, i32)> = allocations
                                .iter()
                                .filter(|(_, &v)| v > 0)
                                .map(|(k, &v)| (k.clone(), v as i32))
                                .collect();
                            (fixed_damage, legs)
                        }
                        DealAssignMode::Bundled => {
                            let mut d = Vec::new();
                            let mut h = Vec::new();
                            for (k, &v) in allocations {
                                if v == 0 {
                                    continue;
                                }
                                if let Some(cid) = k.strip_prefix("damage:") {
                                    d.push((cid.to_string(), v as i32));
                                } else if let Some(cid) = k.strip_prefix("horror:") {
                                    h.push((cid.to_string(), v as i32));
                                }
                            }
                            (d, h)
                        }
                    };
                    self.queue_deal_bundle(dmg_legs, hor_legs, cause_source, primary_target);
                }
            }
            PendingSuspension::SkillTestCommit { .. } => {
                if let InteractionAnswerPayload::PickedEntities { entity_ids } = &answer.payload {
                    if let Some(st) = snap.run.skill_tests.last_mut() {
                        st.committed_ids = entity_ids.clone();
                    }
                    self.sync_skill_test_breakdown(snap, defs, corpus);
                    if !entity_ids.is_empty() {
                        let tags: Vec<String> = entity_ids
                            .iter()
                            .map(|cid| card_code_tag(snap, cid))
                            .collect();
                        self.push_log(snap, format!("检定投入手牌：{}", tags.join("、")));
                    }
                    self.trace
                        .push(format!("st2_commit:{}", entity_ids.join(",")));
                }
            }
            PendingSuspension::ConfirmAck { request } => {
                self.trace.push(format!("confirm_ack:{}", request.prompt));
            }
            PendingSuspension::SlotDiscard { inv_id, .. } => {
                if let InteractionAnswerPayload::PickedEntities { entity_ids } = &answer.payload {
                    let mut tags = Vec::new();
                    for cid in entity_ids {
                        tags.push(card_code_tag(snap, cid));
                        let _ = move_card_to_target(snap, cid, "investigator_discard");
                    }
                    if !tags.is_empty() {
                        self.push_log(snap, format!("槽位已满：弃置 {}", tags.join("、")));
                    }
                    self.trace
                        .push(format!("slot_discard:{inv_id}:{}", entity_ids.join(",")));
                    self.last_created = true;
                }
            }
            PendingSuspension::SkillTestFreeWindow { entries, .. } => match &answer.payload {
                InteractionAnswerPayload::ResponseWindowChoice {
                    entry_id: Some(eid),
                } => {
                    if let Some(inv) = entries.get(eid).cloned() {
                        if let Some(ab) = corpus.get(&inv.ability_id) {
                            self.record_limit_use(snap, ab, &inv.source_card_id);
                            self.trace.push(format!("st_free:{}", ab.ability_id));
                            if ab.play_form.as_deref() == Some("fast_window")
                                && !inv.source_card_id.is_empty()
                            {
                                if let Some(card) =
                                    snap.data.board.cards.get(&inv.source_card_id).cloned()
                                {
                                    let base = crate::initiation::default_play_path(
                                        &inv.source_card_id,
                                        true,
                                    );
                                    let composed = super::constants::compose_card_play_paths(
                                        snap,
                                        defs,
                                        corpus,
                                        &inv.controller_id,
                                        &inv.source_card_id,
                                        base,
                                    );
                                    let delta = composed
                                        .first()
                                        .map(|p| p.resource_cost_delta)
                                        .unwrap_or(0);
                                    let printed = defs
                                        .get(&card.definition_id)
                                        .and_then(|p| p.cost)
                                        .unwrap_or(0);
                                    let eff_cost =
                                        crate::initiation::fold_effective_resource_cost(
                                            &snap.data, printed, delta,
                                        );
                                    if eff_cost > 0 {
                                        let _ = transfer_marker_world(
                                            snap,
                                            "resource",
                                            eff_cost,
                                            &inv.controller_id,
                                            TOKEN_SUPPLY,
                                        );
                                    }
                                    if card.card_type == CardType::Event {
                                        let _ = move_card_to_target(
                                            snap,
                                            &inv.source_card_id,
                                            "investigator_discard",
                                        );
                                    }
                                    self.push_log(
                                        snap,
                                        format!(
                                            "检定快速打出《{}》（花费 {eff_cost} 资源）",
                                            card.definition_id
                                        ),
                                    );
                                }
                            } else if !inv.source_card_id.is_empty() {
                                let tag = card_code_tag(snap, &inv.source_card_id);
                                self.push_log(snap, format!("检定免费触发：{tag}"));
                            }
                            self.frames.push(IrFrame::RestoreHookContext {
                                source_card_id: self.env.source_card_id.clone(),
                                controller_id: self.env.controller_id.clone(),
                                triggerer_id: self.env.triggerer_id.clone(),
                            });
                            let host = card_bearer_host(snap, &inv.source_card_id);
                            self.env.source_card_id = inv.source_card_id;
                            self.env.controller_id = inv.controller_id;
                            if !host.is_empty() {
                                self.env.triggerer_id = host;
                            }
                            let mut stmts = VecDeque::new();
                            for c in &ab.costs {
                                stmts.push_back(c.clone());
                            }
                            for e in &ab.effects {
                                stmts.push_back(e.clone());
                            }
                            self.frames.push(IrFrame::Seq(stmts));
                        }
                    }
                }
                InteractionAnswerPayload::ResponseWindowChoice { entry_id: None } => {
                    if let Some(IrFrame::SkillTestFreeWindow { passed }) = self.frames.last_mut() {
                        *passed = true;
                    }
                }
                _ => {}
            },
            PendingSuspension::SearchPick {
                inv_id,
                outcome,
                bind_picked,
                shuffle_region,
                ..
            } => {
                let picked_ids = match &answer.payload {
                    InteractionAnswerPayload::PickedEntities { entity_ids } => entity_ids.clone(),
                    _ => Vec::new(),
                };
                self.finish_search_outcome(
                    snap,
                    defs,
                    corpus,
                    &inv_id,
                    &outcome,
                    &bind_picked,
                    shuffle_region.as_deref(),
                    picked_ids,
                );
            }
            PendingSuspension::SearchReorder {
                deck_rid,
                mut remaining,
                mut placed,
                ..
            } => {
                if let InteractionAnswerPayload::PickedOption {
                    option_id: Some(cid),
                } = &answer.payload
                {
                    if let Some(pos) = remaining.iter().position(|x| x == cid) {
                        placed.push(remaining.remove(pos));
                    }
                }
                if remaining.len() <= 1 {
                    placed.extend(remaining);
                    if let Some(reg) = snap.data.board.regions.get_mut(&deck_rid) {
                        let n = placed.len().min(reg.card_ids.len());
                        reg.card_ids.splice(0..n, placed);
                        snap.gen += 1;
                    }
                    self.last_created = true;
                    self.trace.push(format!("search_reorder:{deck_rid}"));
                } else {
                    let options: Vec<OptionChoiceDto> = remaining
                        .iter()
                        .map(|cid| OptionChoiceDto {
                            option_id: cid.clone(),
                            label: card_code_tag(snap, cid),
                            enabled: true,
                        })
                        .collect();
                    let default_option_id = options
                        .first()
                        .map(|o| o.option_id.clone())
                        .unwrap_or_default();
                    let pi_id = self.alloc_pi_id("search_reorder");
                    let decider = self
                        .env
                        .resolve_ref(snap, "controller")
                        .as_str()
                        .unwrap_or("")
                        .to_string();
                    let req = InteractionRequest {
                        interaction_id: pi_id,
                        decider_id: decider,
                        prompt: format!("reorder_deck:pos_{}", placed.len() + 1),
                        bind_key: "reorder_next".into(),
                        deadline_ms: None,
                        always_prompt: false,
                        payload: InteractionPayload::PickOption {
                            options,
                            optional: false,
                            default_option_id,
                        },
                    };
                    self.pending = Some(PendingSuspension::SearchReorder {
                        deck_rid,
                        remaining,
                        placed,
                        request: req,
                    });
                }
            }
            PendingSuspension::ChaosPickResolve {
                drawn, ignore_rest, ..
            } => {
                let picked_id = match &answer.payload {
                    InteractionAnswerPayload::PickedOption { option_id } => {
                        option_id.clone().unwrap_or_default()
                    }
                    _ => String::new(),
                };
                let chosen_idx = drawn
                    .iter()
                    .position(|t| t.id == picked_id)
                    .unwrap_or(0);
                let mut chosen_tok = None;
                for (i, tok) in drawn.into_iter().enumerate() {
                    if i == chosen_idx {
                        chosen_tok = Some(tok);
                    } else if ignore_rest {
                        // Return ignored token back to bag (remove from revealed)
                        if let Some(rpos) = snap
                            .data
                            .chaos_bag
                            .revealed
                            .iter()
                            .position(|r| r.id == tok.id)
                        {
                            let ret = snap.data.chaos_bag.revealed.remove(rpos);
                            snap.data.chaos_bag.tokens.push(ret);
                        }
                    }
                }
                if let Some(tok) = chosen_tok {
                    self.queue_chaos_token_after_pull(snap, defs, corpus, tok);
                }
            }
        }
    }

    fn push_log(&self, snap: &mut Snapshot, text: impl Into<String>) {
        if !self.dry_run_mode {
            snap.data.facts.chronicle.log.push(LogEntry {
                text: text.into(),
                round: snap.data.framework.round,
            });
        }
    }

    fn bind_memory(&mut self, snap: &mut Snapshot, key: &str, val: IrVal) {
        let text = val.to_memory_string();
        self.env.memory.insert(key.to_string(), val);
        snap.run
            .memory
            .entry("ir".into())
            .or_default()
            .insert(key.to_string(), text);
    }

    /// Step the continuation stack forward until finished, suspended on player interaction, or halted.
    pub fn drive(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
    ) -> IrRunOutcome {
        let mut steps = 0usize;
        while steps < MAX_IR_STEPS {
            steps += 1;

            if let Some(req) = self.pending_interaction().cloned() {
                if mode != AutoChoiceMode::Ask {
                    let seed = self.next_auto_seed(snap, mode);
                    match auto_answer(&req, mode, seed) {
                        Ok(ans) => {
                            let pending = self.pending.take().unwrap();
                            self.apply_pending_answer(snap, defs, corpus, pending, &ans);
                            continue;
                        }
                        Err(e) => {
                            return IrRunOutcome::Halt {
                                gen: snap.gen,
                                reason: format!("auto_answer failed: {e}"),
                            };
                        }
                    }
                }
                return IrRunOutcome::NeedInteraction {
                    gen: snap.gen,
                    interaction: req,
                };
            }

            let Some(frame) = self.frames.pop() else {
                return IrRunOutcome::Done {
                    gen: snap.gen,
                    created: self.last_created,
                    trace: self.trace.clone(),
                };
            };

            match frame {
                IrFrame::RestoreEnv(old) => {
                    self.env = old;
                }
                IrFrame::RestoreFlowId(old_fid) => {
                    self.current_flow_id = old_fid;
                }
                IrFrame::RestoreHookContext {
                    source_card_id,
                    controller_id,
                    triggerer_id,
                } => {
                    self.env.source_card_id = source_card_id;
                    self.env.controller_id = controller_id;
                    self.env.triggerer_id = triggerer_id;
                }
                IrFrame::SetLastCreated(val) => {
                    self.last_created = val;
                }
                IrFrame::EnterHook(inv) => {
                    let Some(ab) = corpus.get(&inv.ability_id) else {
                        continue;
                    };
                    self.record_limit_use(snap, ab, &inv.source_card_id);
                    self.trace.push(format!("hook:{}", ab.ability_id));
                    let bind_keyword_subject = ab.ability_kind == "keyword"
                        && !inv.source_card_id.is_empty()
                        && !self.env.step_env.contains_key("subject");
                    if bind_keyword_subject {
                        self.frames.push(IrFrame::RestoreEnv(self.env.clone()));
                        self.env
                            .step_env
                            .insert("subject".into(), IrVal::Str(inv.source_card_id.clone()));
                        self.env
                            .step_env
                            .entry("card".into())
                            .or_insert_with(|| IrVal::Str(inv.source_card_id.clone()));
                    } else {
                        self.frames.push(IrFrame::RestoreHookContext {
                            source_card_id: self.env.source_card_id.clone(),
                            controller_id: self.env.controller_id.clone(),
                            triggerer_id: self.env.triggerer_id.clone(),
                        });
                    }
                    let host = card_bearer_host(snap, &inv.source_card_id);
                    self.env.source_card_id = inv.source_card_id;
                    self.env.controller_id = inv.controller_id;
                    if !host.is_empty() {
                        self.env.triggerer_id = host;
                    }
                    let mut stmts = VecDeque::new();
                    for c in &ab.costs {
                        stmts.push_back(c.clone());
                    }
                    for e in &ab.effects {
                        stmts.push_back(e.clone());
                    }
                    self.frames.push(IrFrame::Seq(stmts));
                }
                IrFrame::EnterInlineListener(rec) => {
                    // Only fire if its paired policy is still live (not expired/unregistered)
                    if !snap.data.constraints.policies.contains_key(&rec.pid) {
                        continue;
                    }
                    if rec.lifetime == "until_fired" {
                        snap.data.constraints.policies.remove(&rec.pid);
                        if let Some(m) = snap.run.memory.get_mut("ir_listeners") {
                            m.remove(&rec.pid);
                        }
                    }
                    self.trace.push(format!("inline_listener:{}", rec.pid));
                    self.frames.push(IrFrame::RestoreHookContext {
                        source_card_id: self.env.source_card_id.clone(),
                        controller_id: self.env.controller_id.clone(),
                        triggerer_id: self.env.triggerer_id.clone(),
                    });
                    self.env.source_card_id = rec.source_card_id;
                    self.env.controller_id = rec.controller_id;
                    if !rec.bearer_id.is_empty() {
                        self.env.triggerer_id = rec.bearer_id;
                    }
                    self.frames.push(IrFrame::Seq(rec.body.into()));
                }
                IrFrame::ChaosTokenResolve {
                    token_id,
                    token_kind,
                    numeric_mod,
                    cancelled,
                    treat_as,
                } => {
                    if cancelled {
                        self.trace.push(format!("chaos_cancelled:{token_id}"));
                        continue;
                    }
                    let eff_kind = treat_as.unwrap_or(token_kind);
                    let eff_mod = if eff_kind == "number" { numeric_mod } else { 0 };
                    self.env
                        .step_env
                        .insert("subject".into(), IrVal::Str(token_id.clone()));
                    self.env
                        .step_env
                        .insert("token_kind".into(), IrVal::Str(eff_kind.clone()));
                    self.env
                        .step_env
                        .insert("token_modifier".into(), IrVal::Int(i64::from(eff_mod)));
                    if let Some(st) = snap.run.skill_tests.last_mut() {
                        st.st_step = "ST.4".into();
                        if eff_kind == "number" {
                            st.chaos_modifier += eff_mod;
                        }
                        if eff_kind == "auto_fail" {
                            st.auto_fail = true;
                        }
                    }
                    if eff_kind != "number" {
                        let slot = snap.run.memory.entry("st_symbols".into()).or_default();
                        let cur = slot.entry("list".into()).or_default();
                        if !cur.is_empty() {
                            cur.push(',');
                        }
                        cur.push_str(&eff_kind);
                    }
                    // Also remember the active revealed token id for `token_modifier` policy folds (e.g. `01556` Sure Gamble)
                    snap.run
                        .memory
                        .entry("st_tokens".into())
                        .or_default()
                        .insert(token_id.clone(), eff_mod.to_string());
                    self.trace.push(format!("chaos_reveal:{eff_kind}"));
                    // Fire matching `seq.skill_test(step: apply_symbols, slot: resolve)` hooks
                    let (sym_hooks, _) = self.collect_hooks(
                        snap,
                        defs,
                        corpus,
                        "seq.skill_test",
                        Some("apply_symbols"),
                        "resolve",
                        &BTreeSet::new(),
                    );
                    self.push_forced_hooks(snap, corpus, sym_hooks);
                }
                IrFrame::SkillTestFreeWindow { passed } => {
                    if !passed {
                        self.step_skill_test_free_window(snap, defs, corpus, mode);
                    }
                }
                IrFrame::CompleteDeferredMove {
                    card_id,
                    dest_str,
                    index,
                } => {
                    // Only complete the move if a `simultaneous` hook (`01541` Disc of Itzamna)
                    // did NOT already discard/remove the enemy!
                    let zone_now = card_zone_of(snap, &card_id).unwrap_or("");
                    if !matches!(zone_now, "encounter_discard" | "investigator_discard" | "removed_from_game")
                    {
                        let origin_rid = card_region_id_of(snap, &card_id).unwrap_or_default();
                        if let Some(dest_rid) = move_card_to_target_resolved_indexed(
                            snap,
                            &card_id,
                            &dest_str,
                            index.as_deref(),
                        ) {
                            self.last_created = true;
                            self.trace.push(format!("move_card:{card_id}->{dest_rid}"));
                            self.fire_move_card_after_hooks(
                                snap, defs, corpus, &card_id, &origin_rid, &dest_rid,
                            );
                        }
                    }
                }
                IrFrame::Seq(mut queue) => {
                    let Some(stmt) = queue.pop_front() else {
                        continue;
                    };
                    if !queue.is_empty() {
                        self.frames.push(IrFrame::Seq(queue));
                    }
                    self.exec_stmt(snap, defs, corpus, mode, stmt);
                }
                IrFrame::ThenContinue { after } => {
                    if self.last_created {
                        self.exec_stmt(snap, defs, corpus, mode, *after);
                    }
                }
                IrFrame::RepeatOver {
                    bind_key,
                    mut remaining,
                    body,
                } => {
                    let Some(item) = remaining.pop_front() else {
                        continue;
                    };
                    self.bind_memory(snap, &bind_key, item);
                    if !remaining.is_empty() {
                        self.frames.push(IrFrame::RepeatOver {
                            bind_key,
                            remaining,
                            body: body.clone(),
                        });
                    }
                    self.frames.push(IrFrame::Seq(body.into()));
                }
                IrFrame::RepeatTimes { remaining, body } => {
                    if remaining == 0 {
                        continue;
                    }
                    if remaining > 1 {
                        self.frames.push(IrFrame::RepeatTimes {
                            remaining: remaining - 1,
                            body: body.clone(),
                        });
                    }
                    self.frames.push(IrFrame::Seq(body.into()));
                }
                IrFrame::RepeatUntil {
                    until,
                    body,
                    iters_left,
                } => {
                    if iters_left == 0
                        || eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, &until)
                            .as_bool()
                    {
                        self.last_created = true;
                        continue;
                    }
                    self.frames.push(IrFrame::RepeatUntil {
                        until,
                        body: body.clone(),
                        iters_left: iters_left - 1,
                    });
                    self.frames.push(IrFrame::Seq(body.into()));
                }
                IrFrame::FlowEnvelope {
                    flow_id,
                    step,
                    phase,
                    env_backup,
                    inserts,
                    body,
                    mut fired_reactions,
                    cancelled,
                } => {
                    self.step_flow_envelope(
                        snap,
                        defs,
                        corpus,
                        mode,
                        flow_id,
                        step,
                        phase,
                        env_backup,
                        inserts,
                        body,
                        &mut fired_reactions,
                        cancelled,
                    );
                }
                IrFrame::SkillTestStep {
                    phase,
                    inserts,
                    env_backup,
                } => {
                    self.step_skill_test(snap, defs, corpus, mode, phase, inserts, env_backup);
                }
                IrFrame::SlotReconcile {
                    inv_id,
                    entering_card_id,
                } => {
                    self.exec_slot_reconcile(
                        snap,
                        defs,
                        corpus,
                        mode,
                        &inv_id,
                        &entering_card_id,
                    );
                }
                IrFrame::ApplyDealLegs {
                    damage_legs,
                    horror_legs,
                    cause_source,
                    primary,
                } => {
                    self.settle_deal_bundle(
                        snap,
                        defs,
                        corpus,
                        &damage_legs,
                        &horror_legs,
                        &cause_source,
                        &primary,
                    );
                }
                IrFrame::ResponseLoop {
                    flow_id,
                    step,
                    slot,
                    mut fired,
                    forced_dispatched,
                    passed,
                } => {
                    self.step_response_loop(
                        snap,
                        defs,
                        corpus,
                        mode,
                        flow_id,
                        step,
                        slot,
                        &mut fired,
                        forced_dispatched,
                        passed,
                    );
                }
            }
        }

        IrRunOutcome::Halt {
            gen: snap.gen,
            reason: format!(
                "exceeded MAX_IR_STEPS ({MAX_IR_STEPS}); tail={:?}",
                &self.trace[self.trace.len().saturating_sub(12)..]
            ),
        }
    }

    fn exec_stmt(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        stmt: IrStmt,
    ) {
        match stmt {
            IrStmt::Pass(_) => {
                // `pass` is an explicit successful no-op so enclosing `then` chains continue.
                self.last_created = true;
            }
            IrStmt::Empty(_) => {
                // `empty` is an aborted / vacuous step so enclosing `then` chains stop.
                self.last_created = false;
            }
            IrStmt::ConsumeLimit(_) => {
                if let Some(ab) = self.resolve_initiated_ability(snap, corpus) {
                    let cid = self
                        .env
                        .step_env
                        .get("card")
                        .or_else(|| self.env.step_env.get("subject"))
                        .and_then(IrVal::as_str)
                        .unwrap_or(&self.env.source_card_id)
                        .to_string();
                    self.record_limit_use(snap, &ab, &cid);
                }
                self.last_created = true;
            }
            IrStmt::PayCosts(_) => {
                if let Some(ab) = self.resolve_initiated_ability(snap, corpus) {
                    if !ab.costs.is_empty() {
                        let cid = self
                            .env
                            .step_env
                            .get("card")
                            .or_else(|| self.env.step_env.get("subject"))
                            .and_then(IrVal::as_str)
                            .unwrap_or(&self.env.source_card_id)
                            .to_string();
                        let inv = self
                            .env
                            .step_env
                            .get("investigator")
                            .and_then(IrVal::as_str)
                            .map(ToString::to_string)
                            .unwrap_or_else(|| self.env.controller_id.clone());
                        self.frames.push(IrFrame::SetLastCreated(true));
                        self.frames.push(IrFrame::RestoreHookContext {
                            source_card_id: self.env.source_card_id.clone(),
                            controller_id: self.env.controller_id.clone(),
                            triggerer_id: self.env.triggerer_id.clone(),
                        });
                        self.env.source_card_id = cid;
                        self.env.controller_id = inv.clone();
                        self.env.triggerer_id = inv;
                        self.frames.push(IrFrame::Seq(ab.costs.into()));
                    } else {
                        self.last_created = true;
                    }
                } else {
                    self.last_created = true;
                }
            }
            IrStmt::ResolveEffects(_) => {
                if let Some(ab) = self.resolve_initiated_ability(snap, corpus) {
                    let cid = self
                        .env
                        .step_env
                        .get("card")
                        .or_else(|| self.env.step_env.get("subject"))
                        .and_then(IrVal::as_str)
                        .unwrap_or(&self.env.source_card_id)
                        .to_string();
                    let inv = self
                        .env
                        .step_env
                        .get("investigator")
                        .and_then(IrVal::as_str)
                        .map(ToString::to_string)
                        .unwrap_or_else(|| self.env.controller_id.clone());
                    self.trace.push(format!("perform_effects:{}({cid})", ab.ability_id));
                    self.frames.push(IrFrame::SetLastCreated(true));
                    self.frames.push(IrFrame::RestoreHookContext {
                        source_card_id: self.env.source_card_id.clone(),
                        controller_id: self.env.controller_id.clone(),
                        triggerer_id: self.env.triggerer_id.clone(),
                    });
                    self.env.source_card_id = cid;
                    self.env.controller_id = inv.clone();
                    self.env.triggerer_id = inv;
                    self.frames.push(IrFrame::Seq(ab.effects.into()));
                } else {
                    self.last_created = true;
                }
            }
            IrStmt::Seq(list) | IrStmt::Group(list) => {
                if !list.is_empty() {
                    self.frames.push(IrFrame::Seq(list.into()));
                }
            }
            IrStmt::And(a) => {
                // Canonical Arkham RR "Dealing Damage/Horror":
                // Simultaneous `And(seq.effect.deal(damage), seq.effect.deal(horror))` to the
                // same target (e.g. `framework:enemy_attack`, `01150`, `01158`, `01173`, Hard Tablet)
                // MUST be assigned ONCE together BEFORE any post-Assign `WHEN` reaction (such as
                // `01521` Guard Dog) and BEFORE either damage or horror tokens are placed!
                if let (IrStmt::Flow(fl), IrStmt::Flow(fr)) = (&*a.left, &*a.right) {
                    if fl.flow_id == "seq.effect.deal" && fr.flow_id == "seq.effect.deal" {
                        let kl = fl.env.get("kind").and_then(Value::as_str).unwrap_or("");
                        let kr = fr.env.get("kind").and_then(Value::as_str).unwrap_or("");
                        if (kl == "damage" && kr == "horror")
                            || (kl == "horror" && kr == "damage")
                        {
                            let (dmg_f, hor_f) = if kl == "damage" { (fl, fr) } else { (fr, fl) };
                            let dmg_t = self
                                .env
                                .resolve_arg_with_corpus(
                                    snap,
                                    defs,
                                    Some(corpus),
                                    dmg_f.env.get("target").unwrap_or(&Value::Null),
                                )
                                .as_id_list();
                            let hor_t = self
                                .env
                                .resolve_arg_with_corpus(
                                    snap,
                                    defs,
                                    Some(corpus),
                                    hor_f.env.get("target").unwrap_or(&Value::Null),
                                )
                                .as_id_list();
                            if dmg_t.len() == 1 && dmg_t == hor_t {
                                let mut env = BTreeMap::new();
                                env.insert("_bundled".into(), Value::Bool(true));
                                env.insert(
                                    "damage_amount".into(),
                                    dmg_f
                                        .env
                                        .get("amount")
                                        .cloned()
                                        .unwrap_or(Value::Number(0.into())),
                                );
                                env.insert(
                                    "horror_amount".into(),
                                    hor_f
                                        .env
                                        .get("amount")
                                        .cloned()
                                        .unwrap_or(Value::Number(0.into())),
                                );
                                env.insert(
                                    "direct_damage".into(),
                                    dmg_f
                                        .env
                                        .get("direct")
                                        .cloned()
                                        .unwrap_or(Value::Bool(false)),
                                );
                                env.insert(
                                    "direct_horror".into(),
                                    hor_f
                                        .env
                                        .get("direct")
                                        .cloned()
                                        .unwrap_or(Value::Bool(false)),
                                );
                                if let Some(t) = dmg_f.env.get("target").cloned() {
                                    env.insert("target".into(), t);
                                }
                                if let Some(e) = dmg_f
                                    .env
                                    .get("enemy")
                                    .or_else(|| hor_f.env.get("enemy"))
                                    .cloned()
                                {
                                    env.insert("enemy".into(), e);
                                }
                                if let Some(inv) = dmg_f
                                    .env
                                    .get("investigator")
                                    .or_else(|| hor_f.env.get("investigator"))
                                    .cloned()
                                {
                                    env.insert("investigator".into(), inv);
                                }
                                self.push_flow(
                                    snap,
                                    defs,
                                    corpus,
                                    FlowStmt {
                                        flow_id: "seq.effect.deal".into(),
                                        env,
                                        inserts: Vec::new(),
                                        body: Vec::new(),
                                    },
                                );
                                return;
                            }
                        }
                    }
                }
                let mut q = VecDeque::new();
                q.push_back(*a.left);
                q.push_back(*a.right);
                self.frames.push(IrFrame::Seq(q));
            }
            IrStmt::Then(t) => {
                self.frames.push(IrFrame::ThenContinue { after: t.then });
                self.last_created = false;
                self.exec_stmt(snap, defs, corpus, mode, *t.before);
            }
            IrStmt::If(i) => {
                let cond =
                    eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, &i.pred).as_bool();
                if cond {
                    self.exec_stmt(snap, defs, corpus, mode, *i.then);
                } else if let Some(el) = i.else_branch {
                    self.exec_stmt(snap, defs, corpus, mode, *el);
                }
            }
            IrStmt::Query(q) => {
                let val = eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, &q.val);
                self.bind_memory(snap, &q.bind_key, val);
            }
            IrStmt::Repeat(r) => {
                if let Some(over_expr) = r.over {
                    let mut raw_ids =
                        eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, &over_expr)
                            .as_id_list();
                    if r.order.as_deref() == Some("player_order") && raw_ids.len() > 1 {
                        let order: Vec<String> = if !snap.run.framework.player_order.is_empty() {
                            snap.run.framework.player_order.clone()
                        } else {
                            let lead = &snap.data.framework.lead_investigator_id;
                            let mut seats: Vec<String> = snap.data.seats.keys().cloned().collect();
                            if let Some(pos) = seats.iter().position(|s| s == lead) {
                                seats.rotate_left(pos);
                            }
                            seats
                        };
                        raw_ids.sort_by_key(|id| {
                            order
                                .iter()
                                .position(|p| p == id)
                                .unwrap_or(usize::MAX)
                        });
                    }
                    let items: VecDeque<IrVal> = raw_ids.into_iter().map(IrVal::Str).collect();
                    let bind_key = r.bind_key.unwrap_or_else(|| "it".into());
                    if !items.is_empty() {
                        self.frames.push(IrFrame::RepeatOver {
                            bind_key,
                            remaining: items,
                            body: r.body,
                        });
                    } else {
                        // Vacuous repeat over empty set (e.g. 0 AoO enemies) succeeds cleanly
                        self.last_created = true;
                    }
                } else if let Some(times_expr) = r.times {
                    let n =
                        eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, &times_expr)
                            .as_i64()
                            .max(0) as u32;
                    if n > 0 {
                        self.frames.push(IrFrame::RepeatTimes {
                            remaining: n,
                            body: r.body,
                        });
                    } else {
                        self.last_created = true;
                    }
                } else if let Some(until_expr) = r.until {
                    self.frames.push(IrFrame::RepeatUntil {
                        until: until_expr,
                        body: r.body,
                        iters_left: 32,
                    });
                }
            }
            IrStmt::Select(sel) => {
                self.exec_select(snap, defs, corpus, mode, sel);
            }
            IrStmt::ChronicleLog(cl) => {
                let text = eval_expr(snap, defs, &self.env, &cl.text).to_memory_string();
                let formatted = match &cl.section {
                    Some(sec) => format!("[{sec}] {text}"),
                    None => text,
                };
                if cl.action.as_deref() == Some("cross_out") {
                    if !self.dry_run_mode {
                        snap.data
                            .facts
                            .chronicle
                            .log
                            .retain(|e| e.text != formatted);
                    }
                } else if !formatted.is_empty() {
                    self.push_log(snap, formatted.clone());
                    self.trace.push(format!("chronicle_log:{formatted}"));
                }
                snap.gen += 1;
                self.last_created = true;
            }
            IrStmt::ChronicleRemember(cr) => {
                let val = eval_expr(snap, defs, &self.env, &cr.value).to_memory_string();
                snap.data
                    .facts
                    .chronicle
                    .remembered
                    .insert(cr.key.clone(), val.clone());
                self.trace
                    .push(format!("chronicle_remember:{}={val}", cr.key));
                snap.gen += 1;
                self.last_created = true;
            }
            IrStmt::SetFace(sf) => {
                let card_ids = self.env.resolve_arg(snap, defs, &sf.card).as_id_list();
                let face_str = eval_expr(snap, defs, &self.env, &sf.face).to_memory_string();
                let face = match face_str.as_str() {
                    "b" | "B" | "facedown" | "unrevealed" => Face::B,
                    _ => Face::A,
                };
                for cid in card_ids {
                    if let Some(c) = snap.data.board.cards.get_mut(&cid) {
                        c.face = face;
                        self.last_created = true;
                    }
                }
                if self.last_created {
                    snap.gen += 1;
                }
            }
            IrStmt::MoveCard(mc) => {
                let card_ids = self
                    .env
                    .resolve_arg_with_corpus(snap, defs, Some(corpus), &mc.card)
                    .as_id_list();
                let to_val = self
                    .env
                    .resolve_arg_with_corpus(snap, defs, Some(corpus), &mc.to);
                let to_str = to_val.as_str().unwrap_or("");
                let index_str = mc
                    .index
                    .as_ref()
                    .map(|idx| eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, idx).to_memory_string());
                let dest_is_loc = snap
                    .data
                    .board
                    .cards
                    .get(to_str)
                    .is_some_and(|c| c.card_type == CardType::Location)
                    || snap
                        .data
                        .board
                        .regions
                        .get(to_str)
                        .is_some_and(|r| r.place == "on" && !r.host_card_id.is_empty());
                let mut moved_events: Vec<(String, String, String)> = Vec::new();
                for cid in card_ids {
                    let origin_place = card_zone_of(snap, &cid).unwrap_or("");
                    let dest_class = zone_class_of(
                        snap.data
                            .board
                            .regions
                            .get(to_str)
                            .map(|r| r.place.as_str())
                            .unwrap_or(to_str),
                    );
                    if zone_class_of(origin_place) == "in_play"
                        && dest_class == "out_of_play"
                        && has_active_restriction(snap, defs, corpus, &cid, "forbid_leave_play", None)
                    {
                        continue;
                    }
                    if origin_place == "hand"
                        && to_str != "encounter_discard"
                        && has_active_restriction(snap, defs, corpus, &cid, "forbid_leave_hand", None)
                    {
                        continue;
                    }
                    // Check `primitive: "move_card", slot: "simultaneous"` (`01541` Disc of Itzamna)
                    // when an enemy is about to enter a location!
                    let is_enemy = snap
                        .data
                        .board
                        .cards
                        .get(&cid)
                        .is_some_and(|c| c.card_type == CardType::Enemy);
                    if is_enemy && dest_is_loc && !self.dry_run_mode {
                        let dest_loc = if snap
                            .data
                            .board
                            .cards
                            .get(to_str)
                            .is_some_and(|c| c.card_type == CardType::Location)
                        {
                            to_str.to_string()
                        } else {
                            snap.data
                                .board
                                .regions
                                .get(to_str)
                                .map(|r| r.host_card_id.clone())
                                .unwrap_or_default()
                        };
                        if !dest_loc.is_empty()
                            && self.try_queue_move_card_simultaneous(
                                snap,
                                defs,
                                corpus,
                                mode,
                                &cid,
                                &dest_loc,
                                to_str,
                                index_str.clone(),
                            )
                        {
                            continue;
                        }
                    }
                    let origin_rid = card_region_id_of(snap, &cid).unwrap_or_default();
                    if let Some(dest_rid) = move_card_to_target_resolved_indexed(
                        snap,
                        &cid,
                        to_str,
                        index_str.as_deref(),
                    ) {
                        self.trace.push(format!("move_card:{cid}->{dest_rid}"));
                        moved_events.push((cid, origin_rid, dest_rid));
                    }
                }
                if !moved_events.is_empty() {
                    self.last_created = true;
                    // Dispatch `primitive: "move_card", slot: "after"` hooks (e.g. `framework:transit_revelation`,
                    // `framework:auto_engage`, `hunter:arm`, `retaliate:arm`, `alert:arm`, `massive:*`, `aloof:*`)
                    // AND check `crate::slot` overflow whenever an Asset enters an investigator's `play_area`!
                    for (cid, origin_rid, dest_rid) in moved_events.into_iter().rev() {
                        if let Some(dest_reg) = snap.data.board.regions.get(&dest_rid) {
                            if matches!(dest_reg.place.as_str(), "play_area" | "play")
                                && !dest_reg.host_card_id.is_empty()
                                && snap
                                    .data
                                    .board
                                    .cards
                                    .get(&cid)
                                    .is_some_and(|c| c.card_type == CardType::Asset)
                            {
                                self.frames.push(IrFrame::SlotReconcile {
                                    inv_id: dest_reg.host_card_id.clone(),
                                    entering_card_id: cid.clone(),
                                });
                            }
                        }
                        self.fire_move_card_after_hooks(snap, defs, corpus, &cid, &origin_rid, &dest_rid);
                    }
                }
            }
            IrStmt::TransferMarker(tm) => {
                let kind = eval_expr(snap, defs, &self.env, &tm.kind).to_memory_string();
                let amount = eval_expr(snap, defs, &self.env, &tm.amount).as_i64() as i32;
                let from_ids = self.env.resolve_arg(snap, defs, &tm.from).as_id_list();
                let to_ids = self.env.resolve_arg(snap, defs, &tm.to).as_id_list();
                let mut any_transferred = false;
                let mut zero_token_discards: Vec<String> = Vec::new();
                let mut transfer_events: Vec<(String, String)> = Vec::new();
                if amount > 0 {
                    let from_str = from_ids.first().map(String::as_str).unwrap_or(TOKEN_SUPPLY);
                    for to_str in &to_ids {
                        // Official RR "Do as much as you can": non-cost effects discarding card tokens
                        // to `$supply` (e.g. Cover Up discarding `step.amount` clues when fewer remain)
                        // discard up to available tokens instead of failing `debit_stack`.
                        let eff_amount = if !self.dry_run_checking_costs
                            && to_str == TOKEN_SUPPLY
                            && from_str != TOKEN_SUPPLY
                            && kind != "action"
                            && kind != "resource"
                            && snap.data.board.cards.contains_key(from_str)
                        {
                            amount.min(snap.token_on_card(from_str, &kind))
                        } else {
                            amount
                        };
                        if eff_amount > 0 && transfer_marker_world(snap, &kind, eff_amount, from_str, to_str) {
                            self.last_created = true;
                            any_transferred = true;
                            transfer_events.push((from_str.to_string(), to_str.clone()));
                            self.trace
                                .push(format!("transfer_marker:{kind}x{eff_amount}:{from_str}->{to_str}"));
                            if from_str != TOKEN_SUPPLY
                                && snap.data.board.cards.contains_key(from_str)
                                && !zero_token_discards.iter().any(|x| x == from_str)
                                && discard_if_zero_token_kind(snap, defs, corpus, from_str)
                                    .as_deref()
                                    == Some(kind.as_str())
                                && snap.token_on_card(from_str, &kind) == 0
                            {
                                zero_token_discards.push(from_str.to_string());
                            }
                            if kind == "clue"
                                && to_str == TOKEN_SUPPLY
                                && from_str != TOKEN_SUPPLY
                                && snap.data.board.cards.contains_key(from_str)
                            {
                                let src_tag = card_code_tag(snap, from_str);
                                let rem = snap.token_on_card(from_str, "clue");
                                self.push_log(
                                    snap,
                                    format!("替代效果：从 {src_tag} 弃置 {eff_amount} 条线索（剩余 {rem}）"),
                                );
                            }
                            if kind == "doom"
                                && from_str == TOKEN_SUPPLY
                                && !self.env.source_card_id.is_empty()
                                && self.env.source_card_id
                                    != snap.data.framework.lead_investigator_id
                            {
                                let src_tag = card_code_tag(snap, &self.env.source_card_id);
                                let to_tag = card_code_tag(snap, to_str);
                                let doom_now = snap.token_on_card(to_str, "doom");
                                let thresh = snap
                                    .data
                                    .board
                                    .cards
                                    .get(to_str)
                                    .and_then(|c| defs.get(&c.definition_id))
                                    .map(|p| p.doom_threshold)
                                    .unwrap_or(0);
                                if thresh > 0 {
                                    self.push_log(
                                        snap,
                                        format!(
                                            "卡牌效果：{src_tag} 在 {to_tag} 放置 {amount} 枚毁灭（当前 {doom_now}/{thresh}）"
                                        ),
                                    );
                                } else {
                                    self.push_log(
                                        snap,
                                        format!(
                                            "卡牌效果：{src_tag} 在 {to_tag} 放置 {amount} 枚毁灭（当前 {doom_now}）"
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
                if !any_transferred && amount > 0 && self.dry_run_checking_costs {
                    self.dry_run_aborted = true;
                    self.frames.clear();
                }
                if !self.dry_run_mode {
                    // Auto-discard assets with `rule: discard_if_zero_token` (`01519`, `01683`, `01558`, `01571`, `01687`)
                    for cid in zero_token_discards {
                        self.push_flow(
                            snap,
                            defs,
                            corpus,
                            FlowStmt {
                                flow_id: "seq.effect.discard_card".into(),
                                env: BTreeMap::from([
                                    ("card".into(), Value::String(cid)),
                                    ("destination".into(), Value::String("investigator_discard".into())),
                                ]),
                                inserts: Vec::new(),
                                body: Vec::new(),
                            },
                        );
                    }
                    // Dispatch `primitive: "transfer_marker", slot: "after"` (`01148:objective:0`)
                    for (from_s, to_s) in transfer_events.into_iter().rev() {
                        self.fire_transfer_marker_after_hooks(
                            snap, defs, corpus, &kind, amount, &from_s, &to_s,
                        );
                    }
                }
            }
            IrStmt::Register(payload) => {
                self.exec_register(snap, defs, &payload);
            }
            IrStmt::Unregister(payload) => {
                self.exec_unregister(snap, defs, &payload);
            }
            IrStmt::Flow(flow) => {
                self.push_flow(snap, defs, corpus, flow);
            }
        }
    }

    fn exec_select(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        sel: SelectStmt,
    ) {
        let decider = self
            .env
            .resolve_ref(snap, "controller")
            .as_str()
            .unwrap_or("")
            .to_string();
        let pi_id = self.alloc_pi_id(&sel.bind_key);
        let mode_assign = sel.mode.as_deref() == Some("assign");

        let req = if let Some(opts) = sel.options {
            let options: Vec<OptionChoiceDto> = opts
                .into_iter()
                .map(|o| OptionChoiceDto {
                    label: o.clone(),
                    option_id: o,
                    enabled: true,
                })
                .collect();
            let default_option_id = options
                .first()
                .map(|o| o.option_id.clone())
                .unwrap_or_default();
            InteractionRequest {
                interaction_id: pi_id,
                decider_id: decider,
                prompt: sel.bind_key.clone(),
                bind_key: sel.bind_key.clone(),
                deadline_ms: None,
                always_prompt: false,
                payload: InteractionPayload::PickOption {
                    options,
                    optional: sel.optional,
                    default_option_id,
                },
            }
        } else {
            let cand_ids = sel
                .from
                .as_ref()
                .map(|f| eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, f).as_id_list())
                .unwrap_or_default();
            let qty = match sel.quantity {
                Some(q) => {
                    if let Some(ex) = q.exact {
                        let n = eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, &ex)
                            .as_i64()
                            .max(0) as u32;
                        if n == 0 {
                            QuantitySpec::range(0, Some(0))
                        } else {
                            QuantitySpec::exact(n)
                        }
                    } else {
                        let min = q
                            .min
                            .map(|v| {
                                eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, &v)
                                    .as_i64()
                                    .max(0) as u32
                            })
                            .unwrap_or(0);
                        let max = q.max.map(|v| {
                            eval_expr_with_corpus(snap, defs, Some(corpus), &self.env, &v)
                                .as_i64()
                                .max(0) as u32
                        });
                        QuantitySpec::range(min, max)
                    }
                }
                None => QuantitySpec::exact(1),
            };

            if mode_assign {
                // If assigning cancel shares against a pending `ApplyDealLegs`, cap each target by its leg amount
                // and preserve exact `damage` vs `horror` resource_kind for UI icons & colors!
                let pending_deal_info: Option<(bool, bool, BTreeMap<String, u32>)> = self
                    .frames
                    .iter()
                    .rev()
                    .find_map(|f| match f {
                        IrFrame::ApplyDealLegs {
                            damage_legs,
                            horror_legs,
                            ..
                        } => {
                            let mut caps: BTreeMap<String, u32> = BTreeMap::new();
                            let has_d = damage_legs.iter().any(|(_, a)| *a > 0);
                            let has_h = horror_legs.iter().any(|(_, a)| *a > 0);
                            for (tid, a) in damage_legs.iter().chain(horror_legs.iter()) {
                                if *a > 0 {
                                    *caps.entry(tid.clone()).or_insert(0) += *a as u32;
                                }
                            }
                            Some((has_d, has_h, caps))
                        }
                        _ => None,
                    });
                let pending_leg_caps: BTreeMap<String, u32> = pending_deal_info
                    .as_ref()
                    .map(|(_, _, m)| m.clone())
                    .unwrap_or_default();
                let resource_kind = match sel.bind_key.as_str() {
                    "cancel_shares" => match pending_deal_info.as_ref().map(|(d, h, _)| (*d, *h)) {
                        Some((false, true)) => "cancel_horror".to_string(),
                        Some((true, false)) => "cancel_damage".to_string(),
                        _ => "cancel_shares".to_string(),
                    },
                    "deal_shares" => self
                        .env
                        .step_env
                        .get("kind")
                        .and_then(IrVal::as_str)
                        .unwrap_or("deal_shares")
                        .to_string(),
                    "clue_shares" => "clue".to_string(),
                    other => other.to_string(),
                };
                let targets: Vec<AssignTargetDto> = cand_ids
                    .into_iter()
                    .map(|tid| {
                        let max_amount = if sel.bind_key == "cancel_shares" {
                            pending_leg_caps.get(&tid).copied()
                        } else {
                            None
                        };
                        AssignTargetDto {
                            label: tid.clone(),
                            target_id: tid,
                            min_amount: 0,
                            max_amount,
                        }
                    })
                    .collect();
                InteractionRequest {
                    interaction_id: pi_id,
                    decider_id: decider,
                    prompt: sel.bind_key.clone(),
                    bind_key: sel.bind_key.clone(),
                    deadline_ms: None,
                    always_prompt: false,
                    payload: InteractionPayload::AssignAmounts {
                        resource_kind,
                        targets,
                        quantity: qty,
                        optional: sel.optional,
                        group_totals: BTreeMap::new(),
                    },
                }
            } else {
                from_entity_ids(
                    pi_id,
                    decider,
                    sel.bind_key.clone(),
                    sel.bind_key.clone(),
                    snap,
                    &cand_ids,
                    qty,
                    sel.optional,
                    false,
                    None,
                )
            }
        };

        match preflight_request(&req) {
            Ok(PreflightOutcome::FailedEmpty { reason }) => {
                self.trace
                    .push(format!("select_empty:{}:{reason}", sel.bind_key));
                self.bind_memory(snap, &sel.bind_key, IrVal::Null);
                self.last_created = false;
                // A failed mandatory selection in dry-run aborts subsequent statements
                // (e.g. `select(picked_enemy)` empty must NOT fall through to `seq.skill_test`!)
                if self.dry_run_mode && !sel.optional {
                    self.dry_run_aborted = true;
                    self.frames.clear();
                }
            }
            Ok(PreflightOutcome::AutoConfirmed { answer }) => {
                let pend = PendingSuspension::Select {
                    bind_key: sel.bind_key,
                    mode_assign,
                    request: req,
                };
                self.apply_pending_answer(snap, defs, &IrCorpus::new(), pend, &answer);
            }
            Ok(PreflightOutcome::NeedPlayer { request }) => {
                if mode != AutoChoiceMode::Ask {
                    let seed = self.next_auto_seed(snap, mode);
                    if let Ok(answer) = auto_answer(&request, mode, seed) {
                        let pend = PendingSuspension::Select {
                            bind_key: sel.bind_key,
                            mode_assign,
                            request,
                        };
                        self.apply_pending_answer(snap, defs, &IrCorpus::new(), pend, &answer);
                        return;
                    }
                }
                self.pending = Some(PendingSuspension::Select {
                    bind_key: sel.bind_key,
                    mode_assign,
                    request,
                });
            }
            Err(_) => {
                self.last_created = false;
            }
        }
    }

    fn exec_register(&mut self, snap: &mut Snapshot, defs: &DefinitionTable, payload: &Value) {
        let Some(obj) = payload.as_object() else {
            return;
        };
        let stat = obj.get("stat").and_then(Value::as_str).unwrap_or("");
        let lifetime = obj.get("lifetime").and_then(Value::as_str).unwrap_or("");
        let duration = obj.get("duration").and_then(Value::as_str).unwrap_or("");

        // 1. Chaos bag assembly (`stat: "chaos_bag_tokens"`)
        if stat == "chaos_bag_tokens" {
            if let Some(arr) = obj.get("value").and_then(Value::as_array) {
                snap.data.chaos_bag.tokens.clear();
                for (idx, tok_val) in arr.iter().enumerate() {
                    if let Some(s) = tok_val.as_str() {
                        if let Some(tok) = parse_chaos_token(s, idx) {
                            snap.data.chaos_bag.tokens.push(tok);
                        }
                    }
                }
                snap.gen += 1;
                self.last_created = true;
                self.trace.push(format!(
                    "chaos_bag_assembled:{}",
                    snap.data.chaos_bag.tokens.len()
                ));
            }
            return;
        }

        // 2. Campaign difficulty (`stat: "campaign_difficulty"`)
        if stat == "campaign_difficulty" {
            if let Some(val_expr) = obj.get("value") {
                let diff = eval_expr(snap, defs, &self.env, val_expr).to_memory_string();
                snap.data
                    .facts
                    .chronicle
                    .remembered
                    .insert("campaign_difficulty".into(), diff.clone());
                self.env
                    .step_env
                    .insert("difficulty".into(), IrVal::Str(diff.clone()));
                snap.gen += 1;
                self.last_created = true;
                self.trace.push(format!("campaign_difficulty:{diff}"));
            }
            return;
        }

        // 3. Lead investigator (`stat: "lead"`)
        if stat == "lead" {
            if let Some(bearer_expr) = obj.get("bearer") {
                if let Some(id) = self
                    .env
                    .resolve_arg(snap, defs, bearer_expr)
                    .as_id_list()
                    .into_iter()
                    .next()
                {
                    snap.data.framework.lead_investigator_id = id.clone();
                    if snap.data.framework.active_investigator_id.is_empty() {
                        snap.data.framework.active_investigator_id = id.clone();
                    }
                    snap.gen += 1;
                    self.last_created = true;
                    self.trace.push(format!("lead:{id}"));
                }
            }
            return;
        }

        // 4. Controller transfer (`stat: "controller"`, `op: "set"`)
        if stat == "controller" {
            let bearers = obj
                .get("bearer")
                .map(|b| self.env.resolve_arg(snap, defs, b).as_id_list())
                .unwrap_or_default();
            let new_ctrl = obj
                .get("value")
                .map(|v| self.env.resolve_arg(snap, defs, v).to_memory_string())
                .unwrap_or_default();
            for cid in bearers {
                if let Some(c) = snap.data.board.cards.get_mut(&cid) {
                    c.controller_id = new_ctrl.clone();
                    self.last_created = true;
                }
                if !new_ctrl.is_empty() {
                    let dest = ensure_host_region(snap, &new_ctrl, "play_area");
                    let _ = move_card_to_region_id(snap, &cid, &dest);
                }
            }
            if self.last_created {
                snap.gen += 1;
            }
            return;
        }

        // 4b. Engagement relation (`stat: "engagement"`, e.g. `framework:engage_core`)
        if stat == "engagement" {
            let enemy_id = obj
                .get("enemy")
                .and_then(|v| {
                    self.env
                        .resolve_arg(snap, defs, v)
                        .as_id_list()
                        .into_iter()
                        .next()
                })
                .unwrap_or_default();
            let inv_id = obj
                .get("investigator")
                .and_then(|v| {
                    self.env
                        .resolve_arg(snap, defs, v)
                        .as_id_list()
                        .into_iter()
                        .next()
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| self.env.resolve_ref(snap, "controller").to_memory_string());
            if !enemy_id.is_empty() && !inv_id.is_empty() {
                engage_enemy_world(snap, &enemy_id, &inv_id);
                self.last_created = true;
                self.trace.push(format!("engage:{enemy_id}<->{inv_id}"));
            }
            return;
        }

        // 4c. Investigator killed / insane campaign flags (`framework:eliminate`)
        if matches!(stat, "killed" | "insane") {
            let bearers = obj
                .get("bearer")
                .map(|b| self.env.resolve_arg(snap, defs, b).as_id_list())
                .unwrap_or_default();
            let val = obj
                .get("value")
                .map(|v| eval_expr(snap, defs, &self.env, v).as_bool())
                .unwrap_or(true);
            for bid in bearers {
                snap.data
                    .facts
                    .chronicle
                    .remembered
                    .insert(format!("{stat}:{bid}"), val.to_string());
                if val {
                    if let Some(seat) = snap.data.seats.get_mut(&bid) {
                        seat.eliminated = true;
                    }
                }
                self.last_created = true;
            }
            if self.last_created {
                snap.gen += 1;
            }
            return;
        }

        // 4d. Spawn diversions (`divert: "spawn_at" | "spawn_unengaged" | "spawn_engaged_with_prey"`,
        //     e.g. `01118:spawn:0`, `01119:spawn:0`, `aloof:spawn_unengaged`, `massive:spawn_at_location`)
        if let Some(divert_kind) = obj.get("divert").and_then(Value::as_str) {
            let bearers = obj
                .get("bearer")
                .map(|b| self.env.resolve_arg(snap, defs, b).as_id_list())
                .unwrap_or_else(|| vec![self.env.source_card_id.clone()]);
            let legal_list = obj
                .get("spawn_legal")
                .map(|v| eval_expr(snap, defs, &self.env, v).as_id_list())
                .unwrap_or_default();
            let prey_list = obj
                .get("spawn_prey")
                .map(|v| eval_expr(snap, defs, &self.env, v).as_id_list())
                .unwrap_or_default();
            let slot = snap.run.memory.entry("spawn_divert".into()).or_default();
            for bid in bearers {
                if bid.is_empty() {
                    continue;
                }
                slot.insert(format!("{bid}:kind"), divert_kind.to_string());
                if divert_kind == "spawn_override" {
                    slot.insert(format!("{bid}:override"), "true".into());
                }
                if obj.contains_key("spawn_legal") {
                    slot.insert(format!("{bid}:legal"), legal_list.join(","));
                }
                if obj.contains_key("spawn_prey") {
                    slot.insert(format!("{bid}:prey"), prey_list.join(","));
                }
            }
            self.last_created = true;
            self.trace.push(format!("register_divert:{divert_kind}"));
            return;
        }

        // 4e. Dynamic gained keyword registration (`register { keyword: "surge", duration: "this_revelation" }`, e.g. `01136` False Lead)
        if let Some(kw) = obj.get("keyword").and_then(Value::as_str) {
            let bearers = obj
                .get("bearer")
                .map(|b| self.env.resolve_arg(snap, defs, b).as_id_list())
                .unwrap_or_else(|| vec![self.env.source_card_id.clone()]);
            let eff_life = if duration.is_empty() {
                lifetime
            } else {
                duration
            };
            for bid in bearers {
                if bid.is_empty() {
                    continue;
                }
                let gid = format!(
                    "ir_kw:{}:{}:{}:{}",
                    eff_life,
                    bid,
                    kw,
                    snap.data.facts.gains.len() + 1
                );
                snap.data.facts.gains.insert(
                    gid.clone(),
                    GainedCharacteristic {
                        id: gid,
                        card_id: bid,
                        kind: "keyword".into(),
                        characteristic_id: kw.to_ascii_lowercase(),
                        source_kind: "ir_register".into(),
                        lifetime: eff_life.into(),
                    },
                );
                self.last_created = true;
            }
            if self.last_created {
                snap.gen += 1;
                self.trace.push(format!("register_keyword:{kw}"));
            }
            return;
        }

        // 4f. Restriction / Proposition / Rule / Listener-Fire policies (Peril, Hidden, Aloof, Massive, Surge, Mind over Matter, Cultist/Elder Sign inline listeners)
        if obj.contains_key("restriction")
            || obj.contains_key("proposition")
            || obj.contains_key("rule")
            || obj.contains_key("listener_fire")
        {
            let bearer_id = obj
                .get("bearer")
                .and_then(|b| self.env.resolve_arg(snap, defs, b).as_id_list().into_iter().next())
                .unwrap_or_else(|| self.env.source_card_id.clone());
            let eff_life = if duration.is_empty() {
                lifetime
            } else {
                duration
            };
            let tag = if let Some(r) = obj.get("restriction").and_then(Value::as_str) {
                format!("restriction:{r}")
            } else if let Some(p) = obj.get("proposition").and_then(Value::as_str) {
                p.to_string()
            } else if let Some(ru) = obj.get("rule").and_then(Value::as_str) {
                format!("rule:{ru}")
            } else if let Some(f) = obj.get("fires").and_then(Value::as_str) {
                format!("listener_fire:{f}")
            } else if obj.contains_key("listener_fire") {
                "listener_inline".to_string()
            } else {
                "policy".to_string()
            };
            let except_id = obj
                .get("except")
                .and_then(|v| self.env.resolve_arg(snap, defs, v).as_id_list().into_iter().next())
                .unwrap_or_default();
            let pid = format!(
                "ir_pol:{}:{}:{}",
                eff_life,
                tag,
                snap.data.constraints.policies.len() + 1
            );
            snap.data.constraints.policies.insert(
                pid.clone(),
                Policy {
                    shell: InfoShell {
                        id: pid.clone(),
                        source_card_id: self.env.source_card_id.clone(),
                        subject: if bearer_id.is_empty() {
                            Subject::Matching {
                                filter_id: "all".into(),
                                filter_args: BTreeMap::new(),
                            }
                        } else {
                            Subject::Bound {
                                card_id: bearer_id.clone(),
                            }
                        },
                        lifetime: eff_life.into(),
                        bound_id: bearer_id.clone(),
                    },
                    body: PolicyBody::FoldStat {
                        fold: ModifierPayload {
                            stat: tag.clone(),
                            op: "flag".into(),
                            value: 1,
                            plan_kind: except_id,
                            ..ModifierPayload::default()
                        },
                    },
                },
            );
            // Persist full JSON payload so rich rule/restriction fields (`exclude_trait`, `skill`, `for_skills`, `token`, etc.)
            // can be queried cleanly by `constants.rs`!
            if let Ok(raw_json) = serde_json::to_string(payload) {
                snap.run
                    .memory
                    .entry("ir_policies".into())
                    .or_default()
                    .insert(pid.clone(), raw_json);
            }
            // If `listener_fire` + inline `body` is present (e.g. `01104:cultist:std/hard`, `01104:skull:hard`,
            // `01120:tablet`, `01502/01503:elder_sign`), persist a structured `InlineListenerRecord`!
            if let (Some(lf), Some(body_val)) = (obj.get("listener_fire"), obj.get("body")) {
                if let Ok(body_stmts) = serde_json::from_value::<Vec<IrStmt>>(body_val.clone()) {
                    if !body_stmts.is_empty() {
                        let lf_flow = lf
                            .get("flow_id")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let lf_step = lf
                            .get("step")
                            .and_then(Value::as_str)
                            .map(ToString::to_string);
                        let lf_slot = lf
                            .get("slot")
                            .and_then(Value::as_str)
                            .unwrap_or("resolve")
                            .to_string();
                        let rec = InlineListenerRecord {
                            pid: pid.clone(),
                            flow_id: lf_flow,
                            step: lf_step,
                            slot: lf_slot,
                            bearer_id,
                            source_card_id: self.env.source_card_id.clone(),
                            controller_id: self.env.controller_id.clone(),
                            lifetime: eff_life.into(),
                            body: body_stmts,
                        };
                        if let Ok(s) = serde_json::to_string(&rec) {
                            snap.run
                                .memory
                                .entry("ir_listeners".into())
                                .or_default()
                                .insert(pid, s);
                        }
                    }
                }
            }
            snap.gen += 1;
            self.last_created = true;
            self.trace.push(format!("register_policy:{tag}"));
            return;
        }

        // 5. Trauma / XP campaign record updates
        if matches!(stat, "physical_trauma" | "mental_trauma" | "unspent_xp") {
            let bearers = obj
                .get("bearer")
                .map(|b| self.env.resolve_arg(snap, defs, b).as_id_list())
                .unwrap_or_default();
            let delta = obj
                .get("value")
                .map(|v| eval_expr(snap, defs, &self.env, v).as_i64())
                .unwrap_or(0);
            let op_name = obj.get("op").and_then(Value::as_str).unwrap_or("add");
            for bid in bearers {
                let key = format!("{stat}:{bid}");
                let cur = snap
                    .data
                    .facts
                    .chronicle
                    .remembered
                    .get(&key)
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(0);
                let next = if op_name == "set" { delta } else { cur + delta };
                snap.data
                    .facts
                    .chronicle
                    .remembered
                    .insert(key, next.to_string());
                self.last_created = true;
            }
            if self.last_created {
                snap.gen += 1;
            }
            return;
        }

        // 6. Stat / Skill / Attack-Damage modifier (`FoldStat` policy in `snap.data.constraints.policies`)
        let plan_kind = obj.get("plan_kind").and_then(Value::as_str).unwrap_or("");
        if !stat.is_empty() || !plan_kind.is_empty() {
            // Skill-test-scoped modifiers (e.g. `01517` Physical Training, `01534` Hyperawareness)
            // have no valid target outside an active skill test!
            if (duration == "this_skill_test" || lifetime == "this_skill_test")
                && snap.run.skill_tests.is_empty()
            {
                return;
            }
            let op_str = obj.get("op").and_then(Value::as_str).unwrap_or("add");
            let delta = obj
                .get("value")
                .map(|v| eval_expr(snap, defs, &self.env, v).as_i64() as i32)
                .unwrap_or(0);
            let bearer_id = obj
                .get("bearer")
                .and_then(|b| self.env.resolve_arg(snap, defs, b).as_id_list().into_iter().next())
                .unwrap_or_default();
            let effective_stat = if stat.is_empty() { plan_kind } else { stat };
            let pid = format!(
                "ir_mod:{}:{}:{}",
                if duration.is_empty() { lifetime } else { duration },
                effective_stat,
                snap.data.constraints.policies.len() + 1
            );
            let subject = if bearer_id.is_empty() {
                Subject::Matching {
                    filter_id: "all".into(),
                    filter_args: BTreeMap::new(),
                }
            } else {
                Subject::Bound {
                    card_id: bearer_id.clone(),
                }
            };
            snap.data.constraints.policies.insert(
                pid.clone(),
                Policy {
                    shell: InfoShell {
                        id: pid,
                        source_card_id: self.env.source_card_id.clone(),
                        subject,
                        lifetime: if duration.is_empty() {
                            lifetime.into()
                        } else {
                            duration.into()
                        },
                        bound_id: bearer_id,
                    },
                    body: PolicyBody::FoldStat {
                        fold: ModifierPayload {
                            stat: effective_stat.into(),
                            op: op_str.into(),
                            value: delta,
                            plan_kind: plan_kind.into(),
                            ..ModifierPayload::default()
                        },
                    },
                },
            );
            snap.gen += 1;
            self.last_created = true;
            self.trace
                .push(format!("register_stat:{effective_stat}:{op_str}:{delta}"));
        }
    }

    fn exec_unregister(&mut self, snap: &mut Snapshot, defs: &DefinitionTable, payload: &Value) {
        let Some(obj) = payload.as_object() else {
            return;
        };
        let stat = obj.get("stat").and_then(Value::as_str).unwrap_or("");
        let lifetime = obj.get("lifetime").and_then(Value::as_str).unwrap_or("");

        if stat == "engagement" {
            let inv_id = obj
                .get("investigator")
                .map(|v| self.env.resolve_arg(snap, defs, v).to_memory_string())
                .unwrap_or_default();
            let scope = obj.get("scope").and_then(Value::as_str).unwrap_or("");
            let keep_enemy = if scope == "each_other_engaged" {
                self.env
                    .step_env
                    .get("enemy")
                    .and_then(IrVal::as_str)
                    .map(ToString::to_string)
            } else {
                None
            };
            let before = snap.data.facts.relations.len();
            snap.data.facts.relations.retain(|_, rel| match &rel.body {
                RelationBody::Engagement {
                    enemy_id,
                    investigator_id,
                } => {
                    if investigator_id != &inv_id {
                        true
                    } else if let Some(ref keep) = keep_enemy {
                        enemy_id == keep
                    } else {
                        false
                    }
                }
                _ => true,
            });
            if snap.data.facts.relations.len() != before {
                snap.gen += 1;
                self.last_created = true;
            }
            return;
        }

        if !lifetime.is_empty() {
            let expired = if matches!(lifetime, "until_end_of_round" | "end_of_round") {
                expire_policies_by_lifetime(snap, &["until_end_of_round", "end_of_round"])
            } else {
                expire_policies_by_lifetime(snap, &[lifetime])
            };
            if expired {
                snap.gen += 1;
                self.last_created = true;
            }
        }
    }

    fn push_flow(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        flow: FlowStmt,
    ) {
        let env_backup = self.env.clone();
        let prev_flow_id = self.current_flow_id.clone();
        let mut next_step_env = BTreeMap::new();
        for (k, raw_v) in &flow.env {
            let evaluated = self
                .env
                .resolve_arg_with_corpus(snap, defs, Some(corpus), raw_v);
            next_step_env.insert(k.clone(), evaluated);
        }
        // `seq.replace.instead` wraps & replaces the enclosing event; inherit any enclosing
        // `step_env` fields not explicitly overridden (e.g. `step.amount` for Cover Up `01507`,
        // `step.attack_damage` for Aquinnah `01582`) so replacement bodies read them directly.
        if flow.flow_id == "seq.replace.instead" {
            for (k, v) in &self.env.step_env {
                next_step_env.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        if let Some(c) = next_step_env.get("card").cloned() {
            next_step_env.entry("subject".into()).or_insert(c);
        }
        if let Some(en) = next_step_env.get("enemy").cloned() {
            next_step_env.entry("subject".into()).or_insert(en);
        }
        if let Some(s) = next_step_env.get("subject").cloned() {
            next_step_env.entry("card".into()).or_insert(s);
        }
        // `framework:enemy_attack` reads `step.target`, whereas callers pass `investigator`.
        // Also populate `attack_damage` & `attack_horror` for `when seq.enemy.attack` reactions (`01582`/`01691` Aquinnah)!
        if flow.flow_id == "seq.enemy.attack" {
            if let Some(inv) = next_step_env.get("investigator").cloned() {
                next_step_env.entry("target".into()).or_insert(inv);
            }
            if let Some(eid) = next_step_env
                .get("enemy")
                .or_else(|| next_step_env.get("subject"))
                .and_then(IrVal::as_str)
            {
                let (ed, eh) = snap
                    .data
                    .board
                    .cards
                    .get(eid)
                    .and_then(|c| defs.get(&c.definition_id))
                    .map(|p| (p.enemy_damage, p.enemy_horror))
                    .unwrap_or((1, 1));
                next_step_env
                    .entry("attack_damage".into())
                    .or_insert(IrVal::Int(i64::from(ed)));
                next_step_env
                    .entry("attack_horror".into())
                    .or_insert(IrVal::Int(i64::from(eh)));
            }
        }
        // `framework:auto_engage` omits `investigator` on `seq.engage`; default from active controller
        if flow.flow_id == "seq.engage" && !next_step_env.contains_key("investigator") {
            let ctrl = self.env.resolve_ref(snap, "controller");
            if ctrl.as_str().is_some_and(|s| !s.is_empty()) {
                next_step_env.insert("investigator".into(), ctrl);
            }
        }
        // Default `amount = 1` for `seq.draw` when omitted by caller
        if flow.flow_id == "seq.draw"
            && !next_step_env.contains_key("step")
            && !next_step_env.contains_key("amount")
        {
            next_step_env.insert("amount".into(), IrVal::Int(1));
        }
        let step = next_step_env
            .get("step")
            .and_then(IrVal::as_str)
            .map(ToString::to_string);

        // Remember campaign/scenario context across nested flows
        if flow.flow_id == "seq.campaign" || flow.flow_id == "seq.setup" {
            if let Some(cid) = next_step_env.get("campaign_id").and_then(IrVal::as_str) {
                snap.data
                    .facts
                    .chronicle
                    .remembered
                    .insert("campaign_id".into(), cid.into());
            }
            if let Some(sid) = next_step_env.get("scenario_id").and_then(IrVal::as_str) {
                snap.data
                    .facts
                    .chronicle
                    .remembered
                    .insert("scenario_id".into(), sid.into());
            }
        }
        if flow.flow_id == "seq.scenario.resolution" {
            if !next_step_env.contains_key("campaign_id") {
                if let Some(cid) = snap.data.facts.chronicle.remembered.get("campaign_id") {
                    next_step_env.insert("campaign_id".into(), IrVal::Str(cid.clone()));
                }
            }
            if !next_step_env.contains_key("scenario_id") {
                if let Some(sid) = snap.data.facts.chronicle.remembered.get("scenario_id") {
                    next_step_env.insert("scenario_id".into(), IrVal::Str(sid.clone()));
                }
            }
        }

        // Propagate `causing_flow`: inherit across sub-steps of the SAME `flow_id`
        // (so `seq.mulligan` -> `seq.draw` -> `seq.draw(draw_card)` preserves `causing_flow = "seq.mulligan"`),
        // and update when entering a DIFFERENT `flow_id` (so `seq.draw` -> `seq.enter_hand` sees `causing_flow = "seq.draw"`).
        if !prev_flow_id.is_empty() && prev_flow_id != flow.flow_id {
            self.env.causing_flow = prev_flow_id.clone();
        }
        if !prev_flow_id.is_empty() {
            self.env
                .flow_envs
                .push((prev_flow_id.clone(), env_backup.step_env.clone()));
        }
        self.current_flow_id = flow.flow_id.clone();

        // Update performing/controller if investigator passed explicitly
        if let Some(inv_id) = next_step_env.get("investigator").and_then(IrVal::as_str) {
            if !inv_id.is_empty() {
                self.env.performing_id = inv_id.to_string();
                if matches!(
                    flow.flow_id.as_str(),
                    "seq.draw"
                        | "seq.enter_hand"
                        | "seq.encounter.spawn"
                        | "seq.engage"
                        | "seq.enemy"
                        | "seq.enemy.attack"
                        | "seq.upkeep"
                        | "seq.initiation"
                        | "seq.perform"
                        | "seq.mulligan"
                ) {
                    self.env.controller_id = inv_id.to_string();
                }
            }
        }
        self.env.step_env = next_step_env;

        self.frames.push(IrFrame::RestoreFlowId(prev_flow_id));
        self.frames.push(IrFrame::FlowEnvelope {
            flow_id: flow.flow_id,
            step,
            phase: FlowPhase::When,
            env_backup,
            inserts: flow.inserts,
            body: flow.body,
            fired_reactions: BTreeSet::new(),
            cancelled: false,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn step_flow_envelope(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        flow_id: String,
        step: Option<String>,
        phase: FlowPhase,
        env_backup: IrEnv,
        inserts: Vec<FlowInsert>,
        body: Vec<IrStmt>,
        fired_reactions: &mut BTreeSet<String>,
        cancelled: bool,
    ) {
        match phase {
            FlowPhase::When => {
                if cancelled {
                    self.env = env_backup;
                    return;
                }
                // Pre-fold `discover_clue_amount` (Deduction `01539`, Rite of Seeking `01689`) and
                // cap by physical clues available at the location BEFORE `When` (`would`) hooks run!
                // Ensures Cover Up (`01507`) triggers ONCE for the full batch (e.g. 2 clues), never
                // triggers at a 0-clue location, and caps at available clues on the location.
                if flow_id == "seq.effect.discover_clue"
                    && !self.env.step_env.contains_key("amount_plan")
                    && !self
                        .env
                        .step_env
                        .get("_clue_amount_resolved")
                        .is_some_and(IrVal::as_bool)
                {
                    let inv = self
                        .env
                        .step_env
                        .get("investigator")
                        .and_then(IrVal::as_str)
                        .map(ToString::to_string)
                        .unwrap_or_else(|| {
                            self.env.resolve_ref(snap, "controller").to_memory_string()
                        });
                    if !inv.is_empty() {
                        self.env
                            .step_env
                            .entry("investigator".into())
                            .or_insert_with(|| IrVal::Str(inv.clone()));
                    }
                    let loc = self
                        .env
                        .step_env
                        .get("location")
                        .and_then(|v| v.as_id_list().into_iter().next())
                        .or_else(|| resolve_location_of(snap, &inv))
                        .unwrap_or_default();
                    if !loc.is_empty() {
                        self.env
                            .step_env
                            .insert("location".into(), IrVal::Str(loc.clone()));
                    }
                    let mut raw_amount = self
                        .env
                        .step_env
                        .get("amount")
                        .map(IrVal::as_i64)
                        .unwrap_or(1) as i32;
                    if !snap.run.skill_tests.is_empty() {
                        let bonus =
                            crate::query::query_stat(&snap.data, 0, "discover_clue_amount");
                        raw_amount = (raw_amount + bonus).max(0);
                    }
                    let blocked_by_engaged = !inv.is_empty()
                        && snap.data.facts.relations.values().any(|r| match &r.body {
                            RelationBody::Engagement {
                                enemy_id,
                                investigator_id,
                            } if investigator_id == &inv => has_active_restriction(
                                snap,
                                defs,
                                corpus,
                                enemy_id,
                                "forbid_engaged_clues",
                                Some(&inv),
                            ),
                            _ => false,
                        });
                    let avail = if loc.is_empty() {
                        0
                    } else {
                        snap.token_on_card(&loc, "clue")
                    };
                    let effective_amount = if blocked_by_engaged {
                        0
                    } else {
                        raw_amount.min(avail).max(0)
                    };
                    self.env
                        .step_env
                        .insert("amount".into(), IrVal::Int(i64::from(effective_amount)));
                    self.env
                        .step_env
                        .insert("_clue_amount_resolved".into(), IrVal::Bool(true));
                }
                self.frames.push(IrFrame::FlowEnvelope {
                    flow_id: flow_id.clone(),
                    step: step.clone(),
                    phase: FlowPhase::Resolve,
                    env_backup,
                    inserts,
                    body,
                    fired_reactions: BTreeSet::new(),
                    cancelled: false,
                });
                // For `seq.effect.deal`, canonical Arkham RR places the `WHEN` ("将承") window
                // strictly POST-ASSIGN / PRE-APPLY inside `queue_deal_settle` (once `step.subjects`,
                // `step.legs`, and `ApplyDealLegs` are finalized), so skip pre-Assign `WHEN` here!
                if flow_id != "seq.effect.deal" {
                    self.frames.push(IrFrame::ResponseLoop {
                        flow_id,
                        step,
                        slot: "simultaneous".into(),
                        fired: fired_reactions.clone(),
                        forced_dispatched: false,
                        passed: false,
                    });
                }
            }
            FlowPhase::Resolve => {
                if cancelled {
                    self.env = env_backup;
                    return;
                }
                self.trace.push(match &step {
                    Some(s) => format!("flow:{flow_id}({s})"),
                    None => format!("flow:{flow_id}"),
                });
                // Always proceed to After phase once Resolve body finishes
                self.frames.push(IrFrame::FlowEnvelope {
                    flow_id: flow_id.clone(),
                    step: step.clone(),
                    phase: FlowPhase::After,
                    env_backup: env_backup.clone(),
                    inserts: inserts.clone(),
                    body: body.clone(),
                    fired_reactions: BTreeSet::new(),
                    cancelled: false,
                });
                self.resolve_flow(snap, defs, corpus, mode, &flow_id, step.as_deref(), inserts, body, env_backup);
            }
            FlowPhase::After => {
                if cancelled {
                    self.env = env_backup;
                    return;
                }
                // Ensure `seq.mulligan` always shuffles back any set-aside opening weaknesses
                // even when the player keeps all 5 cards (bypassing `framework:mulligan`'s `then` branch),
                // and transitions cleanly into INVESTIGATION phase!
                if flow_id == "seq.investigation" && step.as_deref() == Some("turn_ends") {
                    expire_policies_by_lifetime(snap, &["end_of_turn"]);
                } else if flow_id == "seq.enemy.attack" {
                    expire_policies_by_lifetime(snap, &["this_attack"]);
                } else if flow_id == "seq.perform" {
                    expire_policies_by_lifetime(snap, &["this_action"]);
                } else if (flow_id == "seq.draw" && step.as_deref() == Some("resolve_drawn"))
                    || flow_id == "seq.effect.revelation"
                {
                    expire_policies_by_lifetime(snap, &["this_revelation"]);
                }
                if flow_id == "seq.mulligan" {
                    let inv_id = self
                        .env
                        .step_env
                        .get("investigator")
                        .and_then(IrVal::as_str)
                        .map(ToString::to_string)
                        .unwrap_or_else(|| self.env.controller_id.clone());
                    if !inv_id.is_empty() {
                        let mut leftover: Vec<String> = Vec::new();
                        for aside_place in ["opening_weakness", "mulligan_aside"] {
                            if let Some(reg) = snap.region_for_place(&inv_id, aside_place) {
                                leftover.extend(reg.card_ids.clone());
                            }
                        }
                        if !leftover.is_empty() {
                            if let Some(deck_rid) =
                                snap.region_id_for_place(&inv_id, "investigator_deck").cloned()
                            {
                                for cid in leftover {
                                    let _ = move_card_to_region_id(snap, &cid, &deck_rid);
                                }
                                let mut ids = snap
                                    .data
                                    .board
                                    .regions
                                    .get(&deck_rid)
                                    .map(|r| r.card_ids.clone())
                                    .unwrap_or_default();
                                crate::rng::shuffle_slice_for_snap(snap, self.seed, &mut ids);
                                if let Some(reg) = snap.data.board.regions.get_mut(&deck_rid) {
                                    reg.card_ids = ids;
                                    snap.gen += 1;
                                }
                            }
                        }
                    }
                    let kept_all = self
                        .env
                        .memory
                        .get("mulligan_cards")
                        .map(|v| v.as_id_list().is_empty())
                        .unwrap_or(true);
                    let msg = if kept_all {
                        "起始调度：保留全部 5 张起手牌".to_string()
                    } else {
                        let n = self
                            .env
                            .memory
                            .get("mulligan_cards")
                            .map(|v| v.as_id_list().len())
                            .unwrap_or(0);
                        format!("起始调度：重抽 {n} 张手牌并洗牌")
                    };
                    self.push_log(snap, msg);
                    let r = snap.data.framework.round;
                    self.push_log(snap, format!("━━ 第 {r} 回合 · 调查阶段 ━━"));
                    snap.run.framework.step = "INVESTIGATION".into();
                } else if flow_id == "seq.mythos" && step.as_deref() == Some("place_doom") {
                    let ag_id = snap.data.framework.current_agenda_id.clone();
                    if !ag_id.is_empty() {
                        let doom = snap.token_on_card(&ag_id, "doom");
                        let thresh = snap
                            .data
                            .board
                            .cards
                            .get(&ag_id)
                            .and_then(|c| defs.get(&c.definition_id))
                            .map(|p| p.doom_threshold)
                            .unwrap_or(0);
                        let ag_tag = card_code_tag(snap, &ag_id);
                        if thresh > 0 {
                            self.push_log(
                                snap,
                                format!("神话阶段：在 {ag_tag} 放置 1 枚毁灭（当前 {doom}/{thresh}）"),
                            );
                        } else {
                            self.push_log(
                                snap,
                                format!("神话阶段：在 {ag_tag} 放置 1 枚毁灭（当前 {doom}）"),
                            );
                        }
                    }
                } else if flow_id == "seq.engage" {
                    let enemy = self
                        .env
                        .step_env
                        .get("enemy")
                        .and_then(IrVal::as_str)
                        .unwrap_or("");
                    let inv = self
                        .env
                        .step_env
                        .get("investigator")
                        .and_then(IrVal::as_str)
                        .unwrap_or("");
                    if !enemy.is_empty() && !inv.is_empty() {
                        let e_tag = card_code_tag(snap, enemy);
                        let i_tag = card_code_tag(snap, inv);
                        self.push_log(snap, format!("交战：{e_tag} 与 {i_tag} 交战"));
                    }
                } else if flow_id == "seq.encounter.spawn" {
                    let subj = self
                        .env
                        .step_env
                        .get("subject")
                        .or_else(|| self.env.step_env.get("card"))
                        .and_then(IrVal::as_str)
                        .unwrap_or("");
                    if !subj.is_empty() {
                        let e_tag = card_code_tag(snap, subj);
                        if let Some(loc_id) = resolve_location_of(snap, subj) {
                            let l_tag = card_code_tag(snap, &loc_id);
                            self.push_log(snap, format!("敌人现身：{e_tag} 出现在 {l_tag}"));
                        } else {
                            self.push_log(snap, format!("敌人现身：{e_tag}"));
                        }
                    }
                } else if flow_id == "seq.enter_hand" {
                    let causing = self
                        .env
                        .step_env
                        .get("causing_flow")
                        .and_then(IrVal::as_str)
                        .unwrap_or("");
                    let subj = self
                        .env
                        .step_env
                        .get("subject")
                        .or_else(|| self.env.step_env.get("card"))
                        .and_then(IrVal::as_str)
                        .unwrap_or("");
                    if !subj.is_empty()
                        && causing != "seq.mulligan"
                        && snap.run.framework.step != "SETUP_MULLIGAN"
                        && card_zone_of(snap, subj) == Some("hand")
                    {
                        let c_tag = card_code_tag(snap, subj);
                        self.push_log(snap, format!("抽取手牌：{c_tag}"));
                    }
                }
                self.frames.push(IrFrame::RestoreEnv(env_backup));
                self.frames.push(IrFrame::ResponseLoop {
                    flow_id,
                    step,
                    slot: "after".into(),
                    fired: fired_reactions.clone(),
                    forced_dispatched: false,
                    passed: false,
                });
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn step_response_loop(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        flow_id: String,
        step: Option<String>,
        slot: String,
        fired: &mut BTreeSet<String>,
        forced_dispatched: bool,
        passed: bool,
    ) {
        // If this `simultaneous` (`when`/`would`) loop's immediately enclosing flow was already
        // cancelled (e.g. Dodge or Cover Up replacement), exit immediately without reading past
        // unrelated outer FlowEnvelopes or SkillTestSteps.
        if slot == "simultaneous" {
            let enclosing_cancelled = self.frames.iter().rev().find_map(|f| match f {
                IrFrame::FlowEnvelope {
                    flow_id: fid,
                    step: fst,
                    phase: FlowPhase::Resolve,
                    cancelled,
                    ..
                } if *fid == flow_id && *fst == step => Some(*cancelled),
                IrFrame::FlowEnvelope { .. } | IrFrame::SkillTestStep { .. } => Some(false),
                _ => None,
            });
            if enclosing_cancelled == Some(true) {
                return;
            }
        }

        let (forced, optional) = self.collect_hooks(
            snap,
            defs,
            corpus,
            &flow_id,
            step.as_deref(),
            &slot,
            fired,
        );
        let inline_listeners = if !forced_dispatched {
            self.collect_inline_listeners(snap, &flow_id, step.as_deref(), &slot, fired)
        } else {
            Vec::new()
        };

        // Partition forced hooks into immediate forced/keyword hooks (run BEFORE optional reactions per RR)
        // vs scenario `:objective:` advancement hooks (deferred until after optional reactions finish at this window).
        let (objectives, non_objectives): (Vec<HookInvocation>, Vec<HookInvocation>) = forced
            .into_iter()
            .partition(|h| h.ability_id.contains(":objective:"));

        if !forced_dispatched && (!non_objectives.is_empty() || !inline_listeners.is_empty()) {
            for h in &non_objectives {
                fired.insert(format!("{}:{}", h.ability_id, h.source_card_id));
            }
            for rec in &inline_listeners {
                fired.insert(format!("inline:{}", rec.pid));
            }
            self.frames.push(IrFrame::ResponseLoop {
                flow_id,
                step,
                slot,
                fired: fired.clone(),
                forced_dispatched: true,
                passed,
            });
            for rec in inline_listeners.into_iter().rev() {
                self.frames.push(IrFrame::EnterInlineListener(rec));
            }
            self.push_forced_hooks(snap, corpus, non_objectives);
            return;
        }

        if !passed && !optional.is_empty() && mode == AutoChoiceMode::Ask {
            // Re-push THIS `ResponseLoop` WITHOUT pre-marking all `optional` entries as fired!
            // After the player picks ONE reaction and it finishes resolving, execution returns here
            // and re-collects all remaining valid reactions against the updated world state!
            let timing_slot_label = if slot == "simultaneous" { "when" } else { "after" };
            self.frames.push(IrFrame::ResponseLoop {
                flow_id: flow_id.clone(),
                step: step.clone(),
                slot,
                fired: fired.clone(),
                forced_dispatched: true,
                passed: false,
            });
            self.open_response_window(
                snap,
                mode,
                &flow_id,
                step.as_deref(),
                timing_slot_label,
                optional,
            );
            return;
        }

        // Finally dispatch any deferred `:objective:` hooks (e.g. Act 3a defeat Ghoul Priest objective)
        if !objectives.is_empty() {
            for h in &objectives {
                fired.insert(format!("{}:{}", h.ability_id, h.source_card_id));
            }
            self.push_forced_hooks(snap, corpus, objectives);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_flow(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        flow_id: &str,
        step: Option<&str>,
        inserts: Vec<FlowInsert>,
        body: Vec<IrStmt>,
        env_backup: IrEnv,
    ) {
        match flow_id {
            "seq.effect.gain_resource" => {
                let amount = self
                    .env
                    .step_env
                    .get("amount")
                    .or_else(|| self.env.step_env.get("amount_plan"))
                    .map(IrVal::as_i64)
                    .unwrap_or(1) as i32;
                let invs = self
                    .env
                    .step_env
                    .get("investigator")
                    .map(IrVal::as_id_list)
                    .unwrap_or_else(|| {
                        vec![self
                            .env
                            .resolve_ref(snap, "controller")
                            .to_memory_string()]
                    });
                for inv in invs {
                    if transfer_marker_world(snap, "resource", amount, TOKEN_SUPPLY, &inv) {
                        self.last_created = true;
                        let inv_tag = card_code_tag(snap, &inv);
                        self.push_log(snap, format!("{inv_tag} 获得 {amount} 点资源"));
                    }
                }
            }
            "seq.effect.lose_resources" => {
                let lose_all = self
                    .env
                    .step_env
                    .get("all")
                    .is_some_and(IrVal::as_bool);
                let requested = self
                    .env
                    .step_env
                    .get("amount")
                    .map(IrVal::as_i64)
                    .unwrap_or(0) as i32;
                let invs = self
                    .env
                    .step_env
                    .get("investigator")
                    .map(IrVal::as_id_list)
                    .unwrap_or_else(|| {
                        vec![self
                            .env
                            .resolve_ref(snap, "controller")
                            .to_memory_string()]
                    });
                let mut satisfied_cost = true;
                for inv in invs {
                    if inv.is_empty() {
                        continue;
                    }
                    let cur_res = snap
                        .region_for_place(&inv, "resource_pool")
                        .or_else(|| {
                            let owner = snap
                                .data
                                .board
                                .cards
                                .get(&inv)
                                .map(|c| c.owner_id.as_str())
                                .unwrap_or("");
                            snap.data.board.regions.values().find(|r| {
                                r.place == "resource_pool"
                                    && (r.host_card_id == inv
                                        || r.host_player_id == inv
                                        || (!owner.is_empty() && r.host_player_id == owner))
                            })
                        })
                        .and_then(|r| r.token_stacks.get("resource").copied())
                        .unwrap_or(0);
                    let take = if lose_all {
                        cur_res
                    } else {
                        requested.min(cur_res).max(0)
                    };
                    if !lose_all && requested > 0 && cur_res < requested {
                        satisfied_cost = false;
                    }
                    if take > 0 && transfer_marker_world(snap, "resource", take, &inv, TOKEN_SUPPLY)
                    {
                        self.last_created = true;
                        self.trace.push(format!("lose_resources:{inv}-{take}"));
                        let inv_tag = card_code_tag(snap, &inv);
                        if lose_all {
                            self.push_log(snap, format!("{inv_tag} 失去全部 {take} 点资源"));
                        } else {
                            self.push_log(snap, format!("{inv_tag} 失去 {take} 点资源"));
                        }
                    }
                }
                if !satisfied_cost && self.dry_run_checking_costs {
                    self.dry_run_aborted = true;
                    self.frames.clear();
                }
            }
            "seq.effect.discover_clue" => {
                let inv = self
                    .env
                    .step_env
                    .get("investigator")
                    .and_then(IrVal::as_str)
                    .map(ToString::to_string)
                    .unwrap_or_else(|| self.env.resolve_ref(snap, "controller").to_memory_string());
                // Check `restriction: forbid_engaged_clues` (e.g. `01121b` The Masked Hunter)
                let blocked_by_engaged = !inv.is_empty()
                    && snap.data.facts.relations.values().any(|r| match &r.body {
                        RelationBody::Engagement {
                            enemy_id,
                            investigator_id,
                        } if investigator_id == &inv => has_active_restriction(
                            snap,
                            defs,
                            corpus,
                            enemy_id,
                            "forbid_engaged_clues",
                            Some(&inv),
                        ),
                        _ => false,
                    });
                if blocked_by_engaged {
                    self.trace.push("discover_clue_blocked:forbid_engaged_clues".into());
                    return;
                }
                // Support `amount_plan` map (`loc_id -> count`, e.g. `01685` Seeking Answers)
                if let Some(IrVal::Map(plan_map)) = self.env.step_env.get("amount_plan").cloned() {
                    for (loc_id, req_amt) in plan_map {
                        let req = req_amt as i32;
                        if req <= 0 || inv.is_empty() {
                            continue;
                        }
                        let avail = snap.token_on_card(&loc_id, "clue");
                        let take = req.min(avail).max(0);
                        if take > 0 && transfer_marker_world(snap, "clue", take, &loc_id, &inv) {
                            self.last_created = true;
                            self.trace.push(format!("discover_clue:{inv}+{take}@{loc_id}"));
                            let loc_tag = card_code_tag(snap, &loc_id);
                            self.push_log(snap, format!("发现 {take} 条线索（{loc_tag}）"));
                        }
                    }
                    return;
                }
                let mut amount = self
                    .env
                    .step_env
                    .get("amount")
                    .map(IrVal::as_i64)
                    .unwrap_or(1) as i32;
                // Fold `plan_kind: "discover_clue_amount"` (Deduction `01539`, Rite of Seeking `01689`)
                // if not already pre-folded before `FlowPhase::When` in `push_flow`.
                if !snap.run.skill_tests.is_empty()
                    && !self
                        .env
                        .step_env
                        .get("_clue_amount_resolved")
                        .is_some_and(IrVal::as_bool)
                {
                    let bonus = crate::query::query_stat(&snap.data, 0, "discover_clue_amount");
                    amount = (amount + bonus).max(0);
                }
                let loc = self
                    .env
                    .step_env
                    .get("location")
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .or_else(|| resolve_location_of(snap, &inv))
                    .unwrap_or_default();
                if !loc.is_empty() && !inv.is_empty() {
                    let avail = snap.token_on_card(&loc, "clue");
                    let take = amount.min(avail).max(0);
                    if take > 0 && transfer_marker_world(snap, "clue", take, &loc, &inv) {
                        self.last_created = true;
                        self.trace.push(format!("discover_clue:{inv}+{take}@{loc}"));
                        let loc_tag = card_code_tag(snap, &loc);
                        self.push_log(snap, format!("发现 {take} 条线索（{loc_tag}）"));
                    }
                }
            }
            "seq.effect.move" => {
                let subjects = self
                    .env
                    .step_env
                    .get("subject")
                    .map(IrVal::as_id_list)
                    .unwrap_or_default();
                let dest = self
                    .env
                    .step_env
                    .get("destination")
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_default();
                let disengage_all = self
                    .env
                    .step_env
                    .get("disengage_all")
                    .is_some_and(IrVal::as_bool);
                if !dest.is_empty() {
                    let mut moved_any = false;
                    let mut enemy_move_events: Vec<(String, String, String)> = Vec::new();
                    let mut inv_auto_engages: Vec<(String, String)> = Vec::new();
                    for subj in &subjects {
                        let subj_is_enemy = snap
                            .data
                            .board
                            .cards
                            .get(subj)
                            .is_some_and(|c| c.card_type == CardType::Enemy);
                        // Check `restriction: forbid_enemy_move_into` (`01538` Barricade, excludes Elite)
                        if subj_is_enemy
                            && has_active_restriction(
                                snap,
                                defs,
                                corpus,
                                &dest,
                                "forbid_enemy_move_into",
                                Some(subj),
                            )
                        {
                            self.trace
                                .push(format!("move_blocked:forbid_enemy_move_into:{subj}->{dest}"));
                            continue;
                        }
                        // Check `primitive: "move_card", slot: "simultaneous"` (`01541` Disc of Itzamna)
                        if subj_is_enemy
                            && !self.dry_run_mode
                            && self.try_queue_move_card_simultaneous(
                                snap,
                                defs,
                                corpus,
                                mode,
                                subj,
                                &dest,
                                &dest,
                                None,
                            )
                        {
                            continue;
                        }
                        if disengage_all {
                            snap.data.facts.relations.retain(|_, rel| match &rel.body {
                                RelationBody::Engagement {
                                    enemy_id,
                                    investigator_id,
                                } => enemy_id != subj && investigator_id != subj,
                                _ => true,
                            });
                        }
                        let origin_rid = card_region_id_of(snap, subj).unwrap_or_default();
                        let dest_rid = ensure_host_region(snap, &dest, "on");
                        if move_card_to_region_id(snap, subj, &dest_rid) {
                            moved_any = true;
                            self.trace.push(format!("move:{subj}->{dest}"));
                            let ctype = snap.data.board.cards.get(subj).map(|c| c.card_type);
                            if ctype == Some(CardType::Investigator) {
                                let dest_tag = card_code_tag(snap, &dest);
                                self.push_log(snap, format!("移动至 {dest_tag}"));
                                // Enemies in `threat_area_{subj}` follow their host automatically via
                                // `resolve_location_of`; only relocate engaged enemies sitting on a location.
                                let engaged_on_loc: Vec<String> = snap
                                    .data
                                    .facts
                                    .relations
                                    .values()
                                    .filter_map(|r| match &r.body {
                                        RelationBody::Engagement {
                                            enemy_id,
                                            investigator_id,
                                        } if investigator_id == subj
                                            && card_zone_of(snap, enemy_id) != Some("threat_area") =>
                                        {
                                            Some(enemy_id.clone())
                                        }
                                        _ => None,
                                    })
                                    .collect();
                                for eid in engaged_on_loc {
                                    let _ = move_card_to_location(snap, &eid, &dest);
                                }
                                // Queue auto-engage for ready unengaged non-Aloof non-Massive enemies at `dest`
                                let ready_here: Vec<String> = snap
                                    .data
                                    .board
                                    .cards
                                    .iter()
                                    .filter(|(cid, c)| {
                                        if c.card_type != CardType::Enemy || c.exhausted {
                                            return false;
                                        }
                                        let at_dest = resolve_location_of(snap, cid).as_deref()
                                            == Some(dest.as_str());
                                        let already_eng =
                                            snap.data.facts.relations.values().any(|r| {
                                                matches!(
                                                    &r.body,
                                                    RelationBody::Engagement { enemy_id, .. }
                                                        if enemy_id == *cid
                                                )
                                            });
                                        let kws = crate::characteristic::effective_keywords(
                                            &snap.data, defs, None, cid,
                                        );
                                        at_dest
                                            && !already_eng
                                            && !kws.contains("aloof")
                                            && !kws.contains("massive")
                                    })
                                    .map(|(cid, _)| cid.clone())
                                    .collect();
                                for eid in ready_here {
                                    inv_auto_engages.push((eid, subj.clone()));
                                }
                            } else if ctype == Some(CardType::Enemy) {
                                let enemy_tag = card_code_tag(snap, subj);
                                let dest_tag = card_code_tag(snap, &dest);
                                self.push_log(snap, format!("敌人移动：{enemy_tag} → {dest_tag}"));
                                enemy_move_events.push((subj.clone(), origin_rid, dest_rid));
                            }
                        }
                    }
                    // Auto-reveal unrevealed location when investigator enters
                    if moved_any {
                        let any_inv_moved = subjects.iter().any(|s| {
                            snap.data
                                .board
                                .cards
                                .get(s)
                                .is_some_and(|c| c.card_type == CardType::Investigator)
                        });
                        if any_inv_moved {
                            let mut revealed_loc = false;
                            if let Some(loc_card) = snap.data.board.cards.get_mut(&dest) {
                                if loc_card.card_type == CardType::Location
                                    && loc_card.face == Face::B
                                {
                                    loc_card.face = Face::A;
                                    revealed_loc = true;
                                    self.trace.push(format!("reveal_location:{dest}"));
                                }
                            }
                            if revealed_loc {
                                let dest_tag = card_code_tag(snap, &dest);
                                self.push_log(snap, format!("揭示地点：{dest_tag}"));
                            }
                        }
                        self.last_created = true;
                        // Fire `primitive: move_card, after` hooks for moved enemies (e.g. Hunter walking
                        // into an investigator's location triggers `framework:auto_engage`!)
                        for (eid, origin_rid, dest_rid) in enemy_move_events.into_iter().rev() {
                            self.fire_move_card_after_hooks(
                                snap,
                                defs,
                                corpus,
                                &eid,
                                &origin_rid,
                                &dest_rid,
                            );
                        }
                        // Engage ready enemies at investigator's new location via `seq.engage`
                        for (eid, inv_id) in inv_auto_engages.into_iter().rev() {
                            self.push_flow(
                                snap,
                                defs,
                                corpus,
                                FlowStmt {
                                    flow_id: "seq.engage".into(),
                                    env: BTreeMap::from([
                                        ("mode".into(), Value::String("auto".into())),
                                        ("placement".into(), Value::String("enter_threat".into())),
                                        ("enemy".into(), Value::String(eid)),
                                        ("investigator".into(), Value::String(inv_id)),
                                    ]),
                                    inserts: Vec::new(),
                                    body: Vec::new(),
                                },
                            );
                        }
                    }
                }
            }
            "seq.effect.deal" => {
                let is_bundled = self
                    .env
                    .step_env
                    .get("_bundled")
                    .map(IrVal::as_bool)
                    .unwrap_or(false);
                if is_bundled {
                    self.exec_bundled_deal(snap, defs, corpus, mode);
                    return;
                }
                let kind_str = self
                    .env
                    .step_env
                    .get("kind")
                    .and_then(IrVal::as_str)
                    .unwrap_or("damage")
                    .to_string();
                let affliction = if kind_str == "horror" {
                    Affliction::Horror
                } else {
                    Affliction::Damage
                };
                let mut amount = self
                    .env
                    .step_env
                    .get("amount")
                    .map(IrVal::as_i64)
                    .unwrap_or(0) as i32;
                // Honor `min` / `max` clamp (e.g. `01529` Shotgun: min 1, max 5 damage)
                if let Some(min_v) = self.env.step_env.get("min").map(|v| v.as_i64() as i32) {
                    amount = amount.max(min_v);
                }
                if let Some(max_v) = self.env.step_env.get("max").map(|v| v.as_i64() as i32) {
                    amount = amount.min(max_v);
                }
                let direct = self
                    .env
                    .step_env
                    .get("direct")
                    .map(IrVal::as_bool)
                    .unwrap_or(false);
                let targets = self
                    .env
                    .step_env
                    .get("target")
                    .map(IrVal::as_id_list)
                    .unwrap_or_default();
                let cause_source = self.env.source_card_id.clone();

                if targets.is_empty() {
                    return;
                }
                let primary = targets[0].clone();
                // Fold enemy-attack modifiers (`01177` Yithian Observer: `attack_damage` / `attack_horror` with `this_attack`)
                if let Some(atk_enemy) = self.env.step_env.get("enemy").and_then(IrVal::as_str) {
                    let stat_key = if affliction == Affliction::Horror {
                        "attack_horror"
                    } else {
                        "attack_damage"
                    };
                    let bonus =
                        crate::query::query_stat_for_subject(&snap.data, 0, stat_key, atk_enemy);
                    amount = (amount + bonus).max(0);
                }
                if amount <= 0 {
                    return;
                }
                // Fold `attack_damage` bonus (e.g. .45 Automatic +1 damage, Lita Chantler +1 vs Monster)
                if affliction == Affliction::Damage
                    && snap
                        .data
                        .board
                        .cards
                        .get(&primary)
                        .is_some_and(|c| c.card_type == CardType::Enemy)
                    && !snap.run.skill_tests.is_empty()
                {
                    let bonus = crate::query::query_stat(&snap.data, 0, "attack_damage");
                    amount = (amount + bonus).max(0);
                }
                let is_inv = snap
                    .data
                    .board
                    .cards
                    .get(&primary)
                    .is_some_and(|c| c.card_type == CardType::Investigator);

                if is_inv && !direct {
                    // Ensure every controlled soakable Asset in `play_area` (e.g. Allies without `uses`
                    // or cards put into play by scenario/card effects) has a `tokens` region so
                    // `assign_candidates_direct` never silently filters it out!
                    let soak_asset_ids: Vec<String> = snap
                        .data
                        .board
                        .regions
                        .values()
                        .filter(|r| r.place == "play_area")
                        .flat_map(|r| r.card_ids.iter())
                        .filter(|cid| {
                            snap.data.board.cards.get(*cid).is_some_and(|c| {
                                c.controller_id == primary
                                    && c.card_type != CardType::Investigator
                                    && card_assign_remaining(snap, defs, cid, affliction) > 0
                            })
                        })
                        .cloned()
                        .collect();
                    for aid in soak_asset_ids {
                        let _ = ensure_host_region(snap, &aid, "tokens");
                    }

                    let cands = assign_candidates_direct(snap, defs, &primary, affliction, false);
                    if cands.len() > 1 {
                        // Multi-target soak available -> suspend via AssignAmounts PI!
                        let dto_targets: Vec<AssignTargetDto> = cands
                            .iter()
                            .map(|cid| {
                                let is_i = snap
                                    .data
                                    .board
                                    .cards
                                    .get(cid)
                                    .is_some_and(|c| c.card_type == CardType::Investigator);
                                AssignTargetDto {
                                    target_id: cid.clone(),
                                    label: cid.clone(),
                                    min_amount: 0,
                                    max_amount: if is_i {
                                        None
                                    } else {
                                        Some(card_assign_remaining(snap, defs, cid, affliction).max(0) as u32)
                                    },
                                }
                            })
                            .collect();
                        let pi_id = self.alloc_pi_id("deal_assign");
                        let req = InteractionRequest {
                            interaction_id: pi_id,
                            decider_id: primary.clone(),
                            prompt: format!("assign_{kind_str}"),
                            bind_key: "deal_shares".into(),
                            deadline_ms: None,
                            always_prompt: false,
                            payload: InteractionPayload::AssignAmounts {
                                resource_kind: kind_str,
                                targets: dto_targets,
                                quantity: QuantitySpec::exact(amount as u32),
                                optional: false,
                                group_totals: BTreeMap::new(),
                            },
                        };
                        if mode != AutoChoiceMode::Ask {
                            let seed = self.next_auto_seed(snap, mode);
                            if let Ok(ans) = auto_answer(&req, mode, seed) {
                                let pend = PendingSuspension::DealAssign {
                                    mode: DealAssignMode::Single(affliction),
                                    fixed_damage: Vec::new(),
                                    fixed_horror: Vec::new(),
                                    cause_source,
                                    primary_target: primary,
                                    request: req,
                                };
                                self.apply_pending_answer(snap, defs, corpus, pend, &ans);
                                return;
                            }
                        }
                        self.pending = Some(PendingSuspension::DealAssign {
                            mode: DealAssignMode::Single(affliction),
                            fixed_damage: Vec::new(),
                            fixed_horror: Vec::new(),
                            cause_source,
                            primary_target: primary,
                            request: req,
                        });
                        return;
                    }
                }
                let legs: Vec<(String, i32)> = targets.into_iter().map(|t| (t, amount)).collect();
                match affliction {
                    Affliction::Damage => {
                        self.queue_deal_bundle(legs, Vec::new(), cause_source, primary);
                    }
                    Affliction::Horror => {
                        self.queue_deal_bundle(Vec::new(), legs, cause_source, primary);
                    }
                }
            }
            "seq.effect.heal" => {
                let kind_str = self
                    .env
                    .step_env
                    .get("kind")
                    .and_then(IrVal::as_str)
                    .unwrap_or("damage");
                let amount = self
                    .env
                    .step_env
                    .get("amount")
                    .map(IrVal::as_i64)
                    .unwrap_or(1) as i32;
                let targets = self
                    .env
                    .step_env
                    .get("target")
                    .map(IrVal::as_id_list)
                    .unwrap_or_default();
                for t in targets {
                    let cur = snap.token_on_card(&t, kind_str);
                    let take = amount.min(cur).max(0);
                    if take > 0 && transfer_marker_world(snap, kind_str, take, &t, TOKEN_SUPPLY) {
                        self.last_created = true;
                        let kind_zh = if kind_str == "horror" { "恐惧" } else { "伤害" };
                        let t_tag = card_code_tag(snap, &t);
                        self.push_log(snap, format!("治疗 {t_tag} {take} 点{kind_zh}"));
                    }
                }
            }
            "seq.effect.defeat" => {
                let subj = self
                    .env
                    .step_env
                    .get("subject")
                    .and_then(IrVal::as_str)
                    .map(ToString::to_string)
                    .unwrap_or_default();
                if subj.is_empty() {
                    return;
                }
                let def_id = snap
                    .data
                    .board
                    .cards
                    .get(&subj)
                    .map(|c| c.definition_id.clone())
                    .unwrap_or_default();
                let ctype = snap.data.board.cards.get(&subj).map(|c| c.card_type);
                // Clear engagements involving defeated card
                snap.data.facts.relations.retain(|_, rel| match &rel.body {
                    RelationBody::Engagement {
                        enemy_id,
                        investigator_id,
                    } => enemy_id != &subj && investigator_id != &subj,
                    _ => true,
                });
                let dest = if routes_to_victory_display(defs, &def_id) {
                    "victory_display"
                } else if matches!(ctype, Some(CardType::Enemy | CardType::Treachery)) {
                    "encounter_discard"
                } else {
                    "investigator_discard"
                };
                if move_card_to_target(snap, &subj, dest) {
                    self.last_created = true;
                    self.trace.push(format!("defeat:{subj}->{dest}"));
                    let s_tag = card_code_tag(snap, &subj);
                    if ctype == Some(CardType::Enemy) {
                        if dest == "victory_display" {
                            self.push_log(snap, format!("击败敌人：{s_tag}（移入胜利展示区）"));
                        } else {
                            self.push_log(snap, format!("击败敌人：{s_tag}"));
                        }
                    } else {
                        self.push_log(snap, format!("卡牌被击败：{s_tag}"));
                    }
                }
            }
            "seq.effect.discard_card" => {
                let raw_dest = self
                    .env
                    .step_env
                    .get("destination")
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_default();
                let dest = if raw_dest.is_empty() {
                    "investigator_discard".to_string()
                } else {
                    raw_dest
                };
                let mut cards = self
                    .env
                    .step_env
                    .get("card")
                    .or_else(|| self.env.step_env.get("cards"))
                    .map(IrVal::as_id_list)
                    .unwrap_or_default();
                if cards.is_empty() {
                    if let Some(inv) = self.env.step_env.get("investigator").and_then(IrVal::as_str)
                    {
                        let amount = self
                            .env
                            .step_env
                            .get("amount")
                            .map(IrVal::as_i64)
                            .unwrap_or(1)
                            .max(0) as usize;
                        let is_random = self
                            .env
                            .step_env
                            .get("random")
                            .is_some_and(IrVal::as_bool);
                        if let Some(hand) = snap.region_for_place(inv, "hand") {
                            let mut pool = hand.card_ids.clone();
                            if is_random {
                                let take_n = amount.min(pool.len());
                                for _ in 0..take_n {
                                    let idx =
                                        crate::rng::next_bounded_for_snap(snap, self.seed, pool.len());
                                    cards.push(pool.remove(idx));
                                }
                            } else {
                                cards = pool.into_iter().take(amount).collect();
                            }
                        }
                    }
                }
                for cid in cards {
                    let origin_place = card_zone_of(snap, &cid).unwrap_or("");
                    if zone_class_of(origin_place) == "in_play"
                        && has_active_restriction(snap, defs, corpus, &cid, "forbid_leave_play", None)
                    {
                        continue;
                    }
                    if origin_place == "hand"
                        && dest != "encounter_discard"
                        && has_active_restriction(snap, defs, corpus, &cid, "forbid_leave_hand", None)
                    {
                        continue;
                    }
                    if move_card_to_target(snap, &cid, &dest) {
                        self.last_created = true;
                        let c_tag = card_code_tag(snap, &cid);
                        self.push_log(snap, format!("弃置卡牌：{c_tag}"));
                    }
                }
            }
            "seq.effect.shuffle" => {
                let region_targets = self
                    .env
                    .step_env
                    .get("region")
                    .map(IrVal::as_id_list)
                    .unwrap_or_default();
                let from_targets = self
                    .env
                    .step_env
                    .get("from")
                    .map(IrVal::as_id_list)
                    .unwrap_or_default();
                for rt in region_targets {
                    let rid = snap
                        .data
                        .board
                        .regions
                        .iter()
                        .find(|(id, r)| *id == &rt || r.place == rt)
                        .map(|(id, _)| id.clone());
                    if let Some(rid) = rid {
                        // Optional `from`: move all cards from source region(s) or card list into `rid` first
                        // (used by `framework:draw_card` empty-deck reshuffle & `framework:mulligan`!).
                        if !from_targets.is_empty() {
                            let mut to_move: Vec<String> = Vec::new();
                            for ft in &from_targets {
                                if let Some(src_reg) = snap.data.board.regions.get(ft).or_else(|| {
                                    snap.data.board.regions.values().find(|r| r.place == *ft)
                                }) {
                                    to_move.extend(src_reg.card_ids.clone());
                                } else if snap.data.board.cards.contains_key(ft) {
                                    to_move.push(ft.clone());
                                }
                            }
                            for cid in to_move {
                                let _ = move_card_to_region_id(snap, &cid, &rid);
                            }
                        }
                        let mut ids = snap
                            .data
                            .board
                            .regions
                            .get(&rid)
                            .map(|r| r.card_ids.clone())
                            .unwrap_or_default();
                        crate::rng::shuffle_slice_for_snap(snap, self.seed, &mut ids);
                        if let Some(reg) = snap.data.board.regions.get_mut(&rid) {
                            reg.card_ids = ids;
                            snap.gen += 1;
                            self.last_created = true;
                        }
                    }
                }
            }
            "seq.effect.ready" => {
                let cards = self
                    .env
                    .step_env
                    .get("card")
                    .or_else(|| self.env.step_env.get("subject"))
                    .map(IrVal::as_id_list)
                    .unwrap_or_default();
                let mut readied = 0usize;
                for cid in cards {
                    if let Some(c) = snap.data.board.cards.get_mut(&cid) {
                        if c.exhausted {
                            c.exhausted = false;
                            self.last_created = true;
                            readied += 1;
                            self.trace.push(format!("ready:{cid}"));
                        }
                    }
                }
                if readied > 0 {
                    snap.gen += 1;
                    self.push_log(snap, format!("重置 {readied} 张横置卡牌"));
                }
            }
            "seq.effect.exhaust" => {
                let cards = self
                    .env
                    .step_env
                    .get("card")
                    .or_else(|| self.env.step_env.get("subject"))
                    .map(IrVal::as_id_list)
                    .unwrap_or_default();
                for cid in cards {
                    if let Some(c) = snap.data.board.cards.get_mut(&cid) {
                        if !c.exhausted {
                            c.exhausted = true;
                            self.last_created = true;
                            self.trace.push(format!("exhaust:{cid}"));
                        }
                    }
                }
                if self.last_created {
                    snap.gen += 1;
                }
            }
            "seq.chaos.return" => {
                if !snap.data.chaos_bag.revealed.is_empty() {
                    let drained: Vec<ChaosToken> =
                        snap.data.chaos_bag.revealed.drain(..).collect();
                    snap.data.chaos_bag.tokens.extend(drained);
                    snap.gen += 1;
                    self.last_created = true;
                }
            }
            "seq.effect.evade" => {
                let enemy = self
                    .env
                    .step_env
                    .get("enemy")
                    .or_else(|| self.env.step_env.get("subject"))
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_default();
                if !enemy.is_empty() {
                    snap.data.facts.relations.retain(|_, rel| match &rel.body {
                        RelationBody::Engagement { enemy_id, .. } => enemy_id != &enemy,
                        _ => true,
                    });
                    if let Some(c) = snap.data.board.cards.get_mut(&enemy) {
                        c.exhausted = true;
                    }
                    snap.gen += 1;
                    self.last_created = true;
                    self.trace.push(format!("evade:{enemy}"));
                    let e_tag = card_code_tag(snap, &enemy);
                    self.push_log(snap, format!("成功躲避 {e_tag}（横置并解除交战）"));
                }
            }
            "seq.effect.attach" => {
                let card_id = self
                    .env
                    .step_env
                    .get("card")
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_else(|| self.env.source_card_id.clone());
                let target_id = self
                    .env
                    .step_env
                    .get("target")
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_default();
                let limit_per_loc = self
                    .env
                    .step_env
                    .get("limit_per_location")
                    .map(IrVal::as_i64)
                    .unwrap_or(0);
                if !card_id.is_empty() && !target_id.is_empty() {
                    let card_def = snap
                        .data
                        .board
                        .cards
                        .get(&card_id)
                        .map(|c| c.definition_id.clone())
                        .unwrap_or_default();
                    let loc_rid = ensure_host_region(snap, &target_id, "on");
                    let already_attached = limit_per_loc > 0
                        && snap
                            .data
                            .board
                            .regions
                            .get(&loc_rid)
                            .is_some_and(|r| {
                                r.card_ids.iter().filter(|cid| {
                                    snap.data
                                        .board
                                        .cards
                                        .get(*cid)
                                        .is_some_and(|c| c.definition_id == card_def)
                                }).count() as i64
                                    >= limit_per_loc
                            });
                    if already_attached {
                        move_card_to_target(snap, &card_id, "encounter_discard");
                    } else if move_card_to_target(snap, &card_id, &loc_rid) {
                        self.last_created = true;
                        self.trace.push(format!("attach:{card_id}@{target_id}"));
                    }
                }
            }
            "seq.skill_test" => {
                if self.dry_run_mode {
                    // Initiating a skill test inherently has the potential to change game state
                    // (chaos bag reveal / ST.2 commits), provided no prior mandatory `select` failed!
                    self.dry_run_changed = true;
                    self.last_created = true;
                    return;
                }
                self.begin_skill_test(snap, defs, corpus, inserts, env_backup);
            }
            "seq.chaos.reveal" => {
                if self.dry_run_mode {
                    self.dry_run_changed = true;
                    self.last_created = true;
                    return;
                }
                self.exec_chaos_reveal(snap, defs, corpus, mode);
            }
            "seq.investigator.eliminate" => {
                let inv_id = self
                    .env
                    .step_env
                    .get("investigator")
                    .or_else(|| self.env.step_env.get("subject"))
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_default();
                let reason = self
                    .env
                    .step_env
                    .get("reason")
                    .and_then(IrVal::as_str)
                    .unwrap_or("defeated")
                    .to_string();
                if !inv_id.is_empty() {
                    self.env
                        .step_env
                        .entry("subject".into())
                        .or_insert_with(|| IrVal::Str(inv_id.clone()));
                    if !self.dry_run_mode {
                        if let Some(seat) = snap.data.seats.get_mut(&inv_id) {
                            if reason == "resign" {
                                seat.resigned = true;
                            } else {
                                seat.eliminated = true;
                            }
                            seat.actions_remaining = 0;
                        }
                        snap.gen += 1;
                        let tag = card_code_tag(snap, &inv_id);
                        if reason == "resign" {
                            self.push_log(snap, format!("{tag} 成功撤退（Resign）"));
                        } else {
                            self.push_log(snap, format!("{tag} 被淘汰"));
                        }
                    }
                    self.last_created = true;
                    self.dry_run_changed = true;
                }
                let (forced, _) = self.collect_hooks(
                    snap,
                    defs,
                    corpus,
                    "seq.investigator.eliminate",
                    None,
                    "resolve",
                    &BTreeSet::new(),
                );
                if !forced.is_empty() {
                    self.push_forced_hooks(snap, corpus, forced);
                }
            }
            "seq.scenario.resolution" => {
                let res_code = self
                    .env
                    .step_env
                    .get("resolution")
                    .and_then(IrVal::as_str)
                    .unwrap_or("NO_RESOLUTION")
                    .to_string();
                if !self.dry_run_mode {
                    snap.data
                        .facts
                        .chronicle
                        .remembered
                        .insert("scenario_resolution".into(), res_code.clone());
                    snap.gen += 1;
                    self.push_log(snap, format!("剧本结算：{res_code}"));
                }
                self.last_created = true;
                self.dry_run_changed = true;
                let (forced, _) = self.collect_hooks(
                    snap,
                    defs,
                    corpus,
                    "seq.scenario.resolution",
                    None,
                    "resolve",
                    &BTreeSet::new(),
                );
                if !forced.is_empty() {
                    self.push_forced_hooks(snap, corpus, forced);
                }
            }
            "seq.interrupt.cancel" => {
                self.last_created = true;
                self.dry_run_changed = true;
                self.trace.push("interrupt_cancel".into());
                if !self.dry_run_mode {
                    let tkind = self
                        .env
                        .step_env
                        .get("target_kind")
                        .and_then(IrVal::as_str)
                        .unwrap_or("");
                    if tkind == "chaos_token" {
                        let treat_as = self
                            .env
                            .step_env
                            .get("treat_as")
                            .and_then(IrVal::as_str)
                            .map(ToString::to_string);
                        for frame in self.frames.iter_mut().rev() {
                            if let IrFrame::ChaosTokenResolve {
                                token_id,
                                cancelled,
                                treat_as: slot_treat,
                                ..
                            } = frame
                            {
                                if let Some(ta) = treat_as {
                                    // Also rewrite the revealed token in `chaos_bag.revealed` so
                                    // ST.5/ST.6 does not re-read the original `autofail` token!
                                    if let Some(rev_tok) = snap
                                        .data
                                        .chaos_bag
                                        .revealed
                                        .iter_mut()
                                        .rev()
                                        .find(|t| t.id == *token_id)
                                    {
                                        if let Some(mut rep) = parse_chaos_token(&ta, 0) {
                                            rep.id = rev_tok.id.clone();
                                            *rev_tok = rep;
                                        }
                                    }
                                    *slot_treat = Some(ta);
                                } else {
                                    *cancelled = true;
                                }
                                break;
                            }
                        }
                    } else if tkind == "damage_horror" {
                        // Partial cancellation of pending `ApplyDealLegs` (`01684` "I've had worse...")
                        let plan_map = match self.env.step_env.get("amount_plan") {
                            Some(IrVal::Map(m)) => m.clone(),
                            _ => BTreeMap::new(),
                        };
                        let mut total_cancelled = 0i64;
                        for frame in self.frames.iter_mut().rev() {
                            if let IrFrame::ApplyDealLegs {
                                damage_legs,
                                horror_legs,
                                ..
                            } = frame
                            {
                                for (k, &want) in &plan_map {
                                    let mut rem = want as i32;
                                    if rem <= 0 {
                                        continue;
                                    }
                                    if let Some(cid) = k.strip_prefix("damage:") {
                                        for (tid, amt) in damage_legs.iter_mut() {
                                            if tid == cid && rem > 0 {
                                                let cut = rem.min(*amt).max(0);
                                                *amt -= cut;
                                                rem -= cut;
                                                total_cancelled += i64::from(cut);
                                            }
                                        }
                                    } else if let Some(cid) = k.strip_prefix("horror:") {
                                        for (tid, amt) in horror_legs.iter_mut() {
                                            if tid == cid && rem > 0 {
                                                let cut = rem.min(*amt).max(0);
                                                *amt -= cut;
                                                rem -= cut;
                                                total_cancelled += i64::from(cut);
                                            }
                                        }
                                    } else {
                                        for (tid, amt) in damage_legs.iter_mut() {
                                            if tid == k && rem > 0 {
                                                let cut = rem.min(*amt).max(0);
                                                *amt -= cut;
                                                rem -= cut;
                                                total_cancelled += i64::from(cut);
                                            }
                                        }
                                        for (tid, amt) in horror_legs.iter_mut() {
                                            if tid == k && rem > 0 {
                                                let cut = rem.min(*amt).max(0);
                                                *amt -= cut;
                                                rem -= cut;
                                                total_cancelled += i64::from(cut);
                                            }
                                        }
                                    }
                                }
                                break;
                            }
                        }
                        if let Some(bk) = self
                            .env
                            .step_env
                            .get("bind_cancelled")
                            .and_then(IrVal::as_str)
                            .map(ToString::to_string)
                        {
                            self.bind_memory(snap, &bk, IrVal::Int(total_cancelled));
                        }
                        self.last_created = total_cancelled > 0;
                    } else {
                        self.cancel_enclosing_flow();
                    }
                }
            }
            "seq.replace.instead" => {
                let seq_mode = self
                    .env
                    .step_env
                    .get("sequence")
                    .and_then(IrVal::as_str);
                let tkind = self
                    .env
                    .step_env
                    .get("target_kind")
                    .and_then(IrVal::as_str)
                    .unwrap_or("");
                let should_cancel = seq_mode == Some("current")
                    || !matches!(tkind, "default_discover_clue" | "skill_discard");
                if !self.dry_run_mode && should_cancel {
                    self.cancel_enclosing_flow();
                }
                if !body.is_empty() {
                    self.frames.push(IrFrame::Seq(body.into()));
                }
            }
            "seq.effect.search" => {
                self.exec_search_flow(snap, defs, corpus, mode);
            }
            "seq.initiation"
                if self
                    .env
                    .step_env
                    .get("_after_only")
                    .is_some_and(IrVal::as_bool) =>
            {
                self.last_created = true;
            }
            // Effect-initiated immediate card play (e.g. `01686` Old Book of Lore Lv.3: `ability_kind: play, play_form: immediate, cost_delta: -2`)
            "seq.initiation"
                if self
                    .env
                    .step_env
                    .get("ability_kind")
                    .and_then(IrVal::as_str)
                    == Some("play")
                    && self
                        .env
                        .step_env
                        .get("play_form")
                        .and_then(IrVal::as_str)
                        == Some("immediate") =>
            {
                let card_id = self
                    .env
                    .step_env
                    .get("card")
                    .or_else(|| self.env.step_env.get("subject"))
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_default();
                let inv = self
                    .env
                    .step_env
                    .get("investigator")
                    .and_then(IrVal::as_str)
                    .map(ToString::to_string)
                    .unwrap_or_else(|| self.env.resolve_ref(snap, "controller").to_memory_string());
                if let Some(card) = snap.data.board.cards.get(&card_id).cloned() {
                    let cost_delta = self
                        .env
                        .step_env
                        .get("cost_delta")
                        .map(IrVal::as_i64)
                        .unwrap_or(0) as i32;
                    let play_form_str = self
                        .env
                        .step_env
                        .get("play_form")
                        .and_then(IrVal::as_str)
                        .unwrap_or("immediate");
                    let base = if play_form_str == "immediate" {
                        crate::initiation::immediate_play_path(
                            &card_id,
                            cost_delta,
                            Some(self.env.source_card_id.clone()),
                        )
                    } else {
                        let mut p = crate::initiation::default_play_path(
                            &card_id,
                            play_form_str == "fast_window",
                        );
                        p.resource_cost_delta = cost_delta;
                        p
                    };
                    // Apply all active in-play `Override` transforms (e.g. 01132 Easttown stacks onto 01686!)
                    let composed = super::constants::compose_card_play_paths(
                        snap, defs, corpus, &inv, &card_id, base,
                    );
                    let chosen = composed.into_iter().next();
                    if let Some(path) = chosen {
                        let printed = defs
                            .get(&card.definition_id)
                            .and_then(|p| p.cost)
                            .unwrap_or(0);
                        let eff_cost = crate::initiation::fold_effective_resource_cost(
                            &snap.data,
                            printed,
                            path.resource_cost_delta,
                        );
                        let cur_res = snap
                            .region_for_place(&inv, "resource_pool")
                            .or_else(|| {
                                snap.data.board.regions.values().find(|r| {
                                    r.place == "resource_pool" && r.host_card_id == inv
                                })
                            })
                            .and_then(|r| r.token_stacks.get("resource").copied())
                            .unwrap_or(0);
                        if cur_res >= eff_cost {
                            if eff_cost > 0 {
                                let _ = transfer_marker_world(
                                    snap,
                                    "resource",
                                    eff_cost,
                                    &inv,
                                    TOKEN_SUPPLY,
                                );
                            }
                            if card.card_type == CardType::Asset {
                                let _ = move_card_to_target(snap, &card_id, "play_area");
                                if let Some((tok_kind, amt)) =
                                    defs.get(&card.definition_id).and_then(|p| p.uses.clone())
                                {
                                    let _ = transfer_marker_world(
                                        snap,
                                        &tok_kind,
                                        amt,
                                        TOKEN_SUPPLY,
                                        &card_id,
                                    );
                                }
                                self.frames.push(IrFrame::SlotReconcile {
                                    inv_id: inv.clone(),
                                    entering_card_id: card_id.clone(),
                                });
                            } else {
                                let _ = move_card_to_target(snap, &card_id, "investigator_discard");
                                if let Some(ab) = corpus
                                    .for_card(&card.definition_id)
                                    .iter()
                                    .find(|a| a.ability_kind == "play")
                                {
                                    self.frames.push(IrFrame::RestoreHookContext {
                                        source_card_id: self.env.source_card_id.clone(),
                                        controller_id: self.env.controller_id.clone(),
                                        triggerer_id: self.env.triggerer_id.clone(),
                                    });
                                    self.env.source_card_id = card_id.clone();
                                    self.env.controller_id = inv.clone();
                                    self.env.triggerer_id = inv.clone();
                                    let mut stmts = VecDeque::new();
                                    for c in &ab.costs {
                                        stmts.push_back(c.clone());
                                    }
                                    for e in &ab.effects {
                                        stmts.push_back(e.clone());
                                    }
                                    self.frames.push(IrFrame::Seq(stmts));
                                }
                            }
                            self.trace
                                .push(format!("play_path_immediate:{card_id}:cost={eff_cost}"));
                            self.last_created = true;
                        }
                    }
                }
            }
            // Campaign / Setup / Advance / Resolution / generic flows dispatch `resolve`-slot IR hooks!
            _ => {
                // Chronological framework phase / round / limit bookkeeping + interactive phase banners
                let mut pending_phase_banner: Option<(&'static str, String)> = None;
                match (flow_id, step) {
                    ("seq.mulligan", None) => {
                        snap.run.framework.step = "SETUP_MULLIGAN".into();
                    }
                    ("seq.enemy", Some("phase_begins")) => {
                        snap.run.framework.step = "ENEMY".into();
                        self.push_log(snap, "━━ 敌军阶段 ━━");
                        if self.interactive_reveal_prompts
                            && !self.dry_run_mode
                            && mode == AutoChoiceMode::Ask
                        {
                            pending_phase_banner =
                                Some(("ENEMY", snap.data.framework.lead_investigator_id.clone()));
                        }
                    }
                    ("seq.upkeep", Some("phase_begins")) => {
                        snap.run.framework.step = "UPKEEP".into();
                        self.push_log(snap, "━━ 补给阶段 ━━");
                    }
                    ("seq.upkeep", Some("phase_ends")) => {
                        if self.interactive_reveal_prompts
                            && !self.dry_run_mode
                            && mode == AutoChoiceMode::Ask
                        {
                            pending_phase_banner =
                                Some(("UPKEEP", snap.data.framework.lead_investigator_id.clone()));
                        }
                    }
                    ("seq.round", Some("round_ends")) => {
                        snap.data
                            .limits
                            .counters
                            .retain(|_, c| c.period != "round" && c.period != "turn");
                    }
                    ("seq.mythos", Some("phase_begins")) => {
                        snap.data.framework.round += 1;
                        snap.run.framework.step = "MYTHOS".into();
                        snap.gen += 1;
                        let r = snap.data.framework.round;
                        self.push_log(snap, format!("━━ 第 {r} 回合 · 神话阶段 ━━"));
                    }
                    ("seq.mythos.check_doom_threshold", None) => {
                        if self.interactive_reveal_prompts
                            && !self.dry_run_mode
                            && mode == AutoChoiceMode::Ask
                        {
                            pending_phase_banner =
                                Some(("MYTHOS", snap.data.framework.lead_investigator_id.clone()));
                        }
                    }
                    ("seq.investigation", Some("phase_begins")) => {
                        snap.run.framework.step = "INVESTIGATION".into();
                        let r = snap.data.framework.round;
                        self.push_log(snap, format!("━━ 第 {r} 回合 · 调查阶段 ━━"));
                        if self.interactive_reveal_prompts
                            && !self.dry_run_mode
                            && mode == AutoChoiceMode::Ask
                        {
                            pending_phase_banner = Some((
                                "INVESTIGATION",
                                snap.data.framework.lead_investigator_id.clone(),
                            ));
                        }
                    }
                    ("seq.draw", None) => {
                        // Ensure enclosing `then` chains (e.g. `framework:upkeep_4_4`) still run
                        // even if a draw was vacuous.
                        self.frames.push(IrFrame::SetLastCreated(true));
                    }
                    ("seq.enemy.attack", None) => {
                        let eid = self
                            .env
                            .step_env
                            .get("subject")
                            .and_then(IrVal::as_str)
                            .unwrap_or("");
                        let target_inv = self
                            .env
                            .step_env
                            .get("target")
                            .or_else(|| self.env.step_env.get("investigator"))
                            .and_then(IrVal::as_str)
                            .unwrap_or("");
                        // Check `restriction: forbid_enemy_attack` (`01510` On the Lam, excludes Elite)
                        if !eid.is_empty()
                            && !target_inv.is_empty()
                            && has_active_restriction(
                                snap,
                                defs,
                                corpus,
                                target_inv,
                                "forbid_enemy_attack",
                                Some(eid),
                            )
                        {
                            self.trace.push(format!("enemy_attack_blocked:forbid_enemy_attack:{eid}"));
                            self.frames.push(IrFrame::SetLastCreated(true));
                            return;
                        }
                        let atk_kind = self
                            .env
                            .step_env
                            .get("attack_kind")
                            .and_then(IrVal::as_str)
                            .unwrap_or("attack");
                        if let Some(card) = snap.data.board.cards.get(eid) {
                            let (dmg, hor) = defs
                                .get(&card.definition_id)
                                .map(|p| (p.enemy_damage, p.enemy_horror))
                                .unwrap_or((1, 1));
                            let tag = match atk_kind {
                                "opportunity" => "借机攻击",
                                "retaliate" => "反击",
                                "alert" => "警戒攻击",
                                _ => "敌军攻击",
                            };
                            let def_id = card.definition_id.clone();
                            self.push_log(snap, format!("{tag}：《{def_id}》（{dmg} 伤 / {hor} 恐）"));
                        }
                        // Ensure `framework:enemy_3_3`'s `Then` always exhausts the enemy after attacking,
                        // preventing `RepeatUntil` loops when damage & horror are both 0 or canceled!
                        self.frames.push(IrFrame::SetLastCreated(true));
                    }
                    _ => {}
                }
                if flow_id == "seq.advance" {
                    let mut subj = self
                        .env
                        .step_env
                        .get("subject")
                        .or_else(|| self.env.step_env.get("card"))
                        .and_then(|v| v.as_id_list().into_iter().next())
                        .unwrap_or_default();
                    if !subj.is_empty() && !self.env.step_env.contains_key("subject") {
                        self.env
                            .step_env
                            .insert("subject".into(), IrVal::Str(subj.clone()));
                    }
                    // Empty `seq.advance(env: {})` (e.g. from Ancient Evils): only advance if Agenda doom >= threshold!
                    if subj.is_empty() {
                        let ag_id = snap.data.framework.current_agenda_id.clone();
                        let thresh = snap
                            .data
                            .board
                            .cards
                            .get(&ag_id)
                            .and_then(|c| defs.get(&c.definition_id))
                            .map(|p| p.doom_threshold)
                            .filter(|&d| d > 0)
                            .unwrap_or(6);
                        if !ag_id.is_empty() && snap.token_on_card(&ag_id, "doom") >= thresh {
                            subj = ag_id;
                            self.env
                                .step_env
                                .insert("subject".into(), IrVal::Str(subj.clone()));
                        } else {
                            return;
                        }
                    }
                    // Promote Act / Agenda deck pointer cleanly
                    let adv_ctype = snap.data.board.cards.get(&subj).map(|c| c.card_type);
                    let adv_tag = card_code_tag(snap, &subj);
                    if adv_ctype == Some(CardType::Act) {
                        self.push_log(snap, format!("推进场景：{adv_tag}"));
                    } else if adv_ctype == Some(CardType::Agenda) && subj != "c_agenda3" {
                        self.push_log(snap, format!("推进密谋：{adv_tag}"));
                    }
                    if subj == "c_act1" && snap.data.framework.current_act_id == "c_act1" {
                        if snap.data.board.cards.contains_key("c_act2") {
                            snap.data.framework.current_act_id = "c_act2".into();
                        } else if snap.data.board.cards.contains_key("c_act3") {
                            snap.data.framework.current_act_id = "c_act3".into();
                        }
                    } else if subj == "c_act2"
                        && snap.data.framework.current_act_id == "c_act2"
                        && snap.data.board.cards.contains_key("c_act3")
                    {
                        snap.data.framework.current_act_id = "c_act3".into();
                    } else if subj == "c_agenda1" && snap.data.framework.current_agenda_id == "c_agenda1" {
                        clear_all_doom_tokens(snap);
                        if snap.data.board.cards.contains_key("c_agenda2") {
                            snap.data.framework.current_agenda_id = "c_agenda2".into();
                        }
                    } else if subj == "c_agenda2" && snap.data.framework.current_agenda_id == "c_agenda2" {
                        clear_all_doom_tokens(snap);
                        if snap.data.board.cards.contains_key("c_agenda3") {
                            snap.data.framework.current_agenda_id = "c_agenda3".into();
                        }
                    } else if subj == "c_agenda3" && snap.data.framework.current_agenda_id == "c_agenda3" {
                        clear_all_doom_tokens(snap);
                        snap.data.facts.chronicle.log.push(LogEntry {
                            text: "密谋 3a 推进：食尸鬼淹没了房屋，调查员失败（R3）".into(),
                            round: snap.data.framework.round,
                        });
                        // Dispatch canonical `seq.scenario.resolution` so `01507:forced:0` (Cover Up trauma),
                        // `01511:forced:0` (Hospital Debts), and `the_gathering:resolution:0` all fire!
                        if !self.dry_run_mode {
                            self.push_flow(
                                snap,
                                defs,
                                corpus,
                                FlowStmt {
                                    flow_id: "seq.scenario.resolution".into(),
                                    env: BTreeMap::from([(
                                        "resolution".into(),
                                        Value::String("R3".into()),
                                    )]),
                                    inserts: Vec::new(),
                                    body: Vec::new(),
                                },
                            );
                        }
                    }
                }
                let (mut forced, _) = self.collect_hooks(
                    snap,
                    defs,
                    corpus,
                    flow_id,
                    step,
                    "resolve",
                    &BTreeSet::new(),
                );
                // When scenario-specific `seq.advance` hooks handle the card (e.g. 01105/01108/01109/01110),
                // do not double-run the generic `framework:agenda_advance` template.
                if flow_id == "seq.advance" && forced.iter().any(|h| h.ability_id != "framework:agenda_advance") {
                    forced.retain(|h| h.ability_id != "framework:agenda_advance");
                }
                // Log encounter draw & optionally pause for player reveal confirmation BEFORE Revelation/Spawn settles!
                let mut pending_encounter_reveal: Option<(String, String)> = None;
                if flow_id == "seq.draw" && step == Some("resolve_drawn") {
                    if let Some(cid) = self.env.step_env.get("subject").and_then(IrVal::as_str) {
                        if let Some(c) = snap.data.board.cards.get(cid) {
                            let is_enc_or_rev = matches!(c.card_type, CardType::Enemy | CardType::Treachery)
                                || crate::characteristic::is_weakness(snap, defs, cid)
                                || corpus
                                    .for_card(&c.definition_id)
                                    .into_iter()
                                    .any(|a| a.ability_kind == "revelation");
                            if is_enc_or_rev {
                                let def_id = c.definition_id.clone();
                                self.push_log(snap, format!("抽取遭遇牌：《{def_id}》"));
                                if self.interactive_reveal_prompts
                                    && !self.dry_run_mode
                                    && mode == AutoChoiceMode::Ask
                                {
                                    let inv_id = self
                                        .env
                                        .step_env
                                        .get("investigator")
                                        .and_then(IrVal::as_str)
                                        .map(ToString::to_string)
                                        .unwrap_or_else(|| {
                                            snap.data.framework.lead_investigator_id.clone()
                                        });
                                    pending_encounter_reveal = Some((cid.to_string(), inv_id));
                                }
                            }
                        }
                    }
                    // Guarantee enclosing `then` (e.g. Drawn to the Flame) observes `created = true`
                    // after `resolve_drawn` completes, regardless of nested Revelation pass/fail.
                    self.frames.push(IrFrame::SetLastCreated(true));
                }
                // Support explicit `location` / `spawn_at` card_id override on `seq.encounter.spawn`
                if flow_id == "seq.encounter.spawn" {
                    if let Some(loc_id) = self
                        .env
                        .step_env
                        .get("location")
                        .and_then(|v| v.as_id_list().into_iter().next())
                    {
                        if let Some(loc_card) = snap.data.board.cards.get(&loc_id) {
                            if loc_card.card_type == CardType::Location {
                                self.env.step_env.insert(
                                    "spawn_at".into(),
                                    IrVal::Str(loc_card.definition_id.clone()),
                                );
                            }
                        }
                    }
                }
                if !forced.is_empty() {
                    self.push_forced_hooks(snap, corpus, forced);
                } else if !body.is_empty() {
                    self.frames.push(IrFrame::Seq(body.into()));
                }
                if let Some((cid, inv_id)) = pending_encounter_reveal {
                    let pi_id = self.alloc_pi_id("encounter_reveal");
                    let req = InteractionRequest {
                        interaction_id: pi_id,
                        decider_id: inv_id,
                        prompt: format!("encounter_reveal:{cid}"),
                        bind_key: String::new(),
                        deadline_ms: None,
                        always_prompt: true,
                        payload: InteractionPayload::PickOption {
                            options: vec![OptionChoiceDto {
                                option_id: "resolve".into(),
                                label: "确认并结算".into(),
                                enabled: true,
                            }],
                            optional: false,
                            default_option_id: "resolve".into(),
                        },
                    };
                    self.pending = Some(PendingSuspension::ConfirmAck { request: req });
                } else if let Some((phase_key, inv_id)) = pending_phase_banner {
                    let pi_id = self.alloc_pi_id("phase_banner");
                    let r = snap.data.framework.round;
                    let req = InteractionRequest {
                        interaction_id: pi_id,
                        decider_id: inv_id,
                        prompt: format!("phase_banner:{phase_key}:{r}"),
                        bind_key: String::new(),
                        deadline_ms: None,
                        always_prompt: true,
                        payload: InteractionPayload::PickOption {
                            options: vec![OptionChoiceDto {
                                option_id: "continue".into(),
                                label: "继续".into(),
                                enabled: true,
                            }],
                            optional: false,
                            default_option_id: "continue".into(),
                        },
                    };
                    self.pending = Some(PendingSuspension::ConfirmAck { request: req });
                }
            }
        }
    }

    fn merge_modifier_entries(
        entries: Vec<SkillTestModifierEntry>,
    ) -> Vec<SkillTestModifierEntry> {
        let mut merged: Vec<SkillTestModifierEntry> = Vec::new();
        for entry in entries {
            if entry.delta == 0 {
                continue;
            }
            if let Some(existing) = merged.iter_mut().find(|e| {
                e.source_card_id == entry.source_card_id
                    && e.definition_id == entry.definition_id
                    && e.kind == entry.kind
            }) {
                existing.delta += entry.delta;
            } else {
                merged.push(entry);
            }
        }
        merged.retain(|e| e.delta != 0);
        merged
    }

    fn fold_entries_to_modifier_list(
        snap: &Snapshot,
        raw: Vec<(String, i32)>,
    ) -> Vec<SkillTestModifierEntry> {
        raw.into_iter()
            .filter(|(_, delta)| *delta != 0)
            .map(|(source_card_id, delta)| {
                let definition_id = snap
                    .data
                    .board
                    .cards
                    .get(&source_card_id)
                    .map(|c| c.definition_id.clone())
                    .unwrap_or_default();
                SkillTestModifierEntry {
                    source_card_id,
                    definition_id,
                    kind: "effect".into(),
                    delta,
                }
            })
            .collect()
    }

    fn compute_skill_test_difficulty_breakdown(
        &self,
        snap: &Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        inv: &str,
    ) -> (i32, i32, String, Vec<SkillTestModifierEntry>) {
        let mut mods: Vec<SkillTestModifierEntry> = Vec::new();
        let (base_diff, target_id, sub_total) = if let Some(d) = self.env.step_env.get("difficulty")
        {
            let v = d.as_i64() as i32;
            (v, self.env.source_card_id.clone(), v)
        } else {
            let tk = self
                .env
                .step_env
                .get("test_kind")
                .and_then(IrVal::as_str)
                .unwrap_or("");
            if tk == "attack" {
                let eid = self
                    .env
                    .step_env
                    .get("enemy")
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_default();
                let printed = snap
                    .data
                    .board
                    .cards
                    .get(&eid)
                    .and_then(|c| defs.get(&c.definition_id))
                    .map(|p| if p.enemy_fight > 0 { p.enemy_fight } else { 3 })
                    .unwrap_or(3);
                let const_mods = eval_constant_stat_breakdown(
                    snap,
                    defs,
                    corpus,
                    &eid,
                    "enemy_fight",
                    &BTreeMap::new(),
                );
                let const_delta: i32 = const_mods.iter().map(|e| e.delta).sum();
                mods.extend(const_mods);
                let (folded, fold_raw) = crate::query::query_stat_breakdown(
                    &snap.data,
                    printed + const_delta,
                    "enemy_fight",
                    Some(&eid),
                );
                mods.extend(Self::fold_entries_to_modifier_list(snap, fold_raw));
                (printed, eid, folded.max(0))
            } else if tk == "evasion_attempt" {
                let eid = self
                    .env
                    .step_env
                    .get("enemy")
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .unwrap_or_default();
                let printed = snap
                    .data
                    .board
                    .cards
                    .get(&eid)
                    .and_then(|c| defs.get(&c.definition_id))
                    .map(|p| if p.enemy_evade > 0 { p.enemy_evade } else { 3 })
                    .unwrap_or(3);
                let const_mods = eval_constant_stat_breakdown(
                    snap,
                    defs,
                    corpus,
                    &eid,
                    "enemy_evade",
                    &BTreeMap::new(),
                );
                let const_delta: i32 = const_mods.iter().map(|e| e.delta).sum();
                mods.extend(const_mods);
                let (folded, fold_raw) = crate::query::query_stat_breakdown(
                    &snap.data,
                    printed + const_delta,
                    "enemy_evade",
                    Some(&eid),
                );
                mods.extend(Self::fold_entries_to_modifier_list(snap, fold_raw));
                (printed, eid, folded.max(0))
            } else if tk == "investigation" {
                let lid = self
                    .env
                    .step_env
                    .get("location")
                    .and_then(|v| v.as_id_list().into_iter().next())
                    .or_else(|| resolve_location_of(snap, inv))
                    .unwrap_or_default();
                let printed = snap
                    .data
                    .board
                    .cards
                    .get(&lid)
                    .and_then(|c| defs.get(&c.definition_id))
                    .map(|p| p.shroud)
                    .unwrap_or(2);
                let const_mods = eval_constant_stat_breakdown(
                    snap,
                    defs,
                    corpus,
                    &lid,
                    "shroud",
                    &BTreeMap::new(),
                );
                let const_delta: i32 = const_mods.iter().map(|e| e.delta).sum();
                mods.extend(const_mods);
                let (folded, fold_raw) = crate::query::query_stat_breakdown(
                    &snap.data,
                    printed + const_delta,
                    "shroud",
                    Some(&lid),
                );
                mods.extend(Self::fold_entries_to_modifier_list(snap, fold_raw));
                (printed, lid, folded.max(0))
            } else {
                (2, String::new(), 2)
            }
        };

        let (final_diff_raw, diff_folds) =
            crate::query::query_stat_breakdown(&snap.data, sub_total, "difficulty", None);
        mods.extend(Self::fold_entries_to_modifier_list(snap, diff_folds));
        let merged = Self::merge_modifier_entries(mods);
        (final_diff_raw.max(0), base_diff, target_id, merged)
    }

    /// Recompute and sync the active [`SkillTest`]'s full itemized breakdown
    /// (printed base skill, constant + effect skill modifiers, base & modified difficulty,
    /// and committed card icon counts) onto `snap.run.skill_tests.last_mut()`.
    /// Returns `(printed_base_skill, constant_delta, extra_skill, commit_bonus)`.
    fn sync_skill_test_breakdown(
        &self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
    ) -> (i32, i32, i32, i32) {
        let Some((inv_id, skill_key, committed_ids, st_step)) = snap.run.skill_tests.last().map(|st| {
            (
                st.investigator_id.clone(),
                st.skill.clone(),
                st.committed_ids.clone(),
                st.st_step.clone(),
            )
        }) else {
            return (0, 0, 0, 0);
        };

        let printed_base_skill = snap
            .data
            .board
            .cards
            .get(&inv_id)
            .and_then(|c| defs.get(&c.definition_id))
            .and_then(|p| p.skills.get(&skill_key).copied())
            .unwrap_or(3);

        let typed_key = format!("skill_{skill_key}");
        let const_mods = eval_constant_stat_breakdown(
            snap,
            defs,
            corpus,
            &inv_id,
            &typed_key,
            &self.env.step_env,
        );
        let const_delta: i32 = const_mods.iter().map(|e| e.delta).sum();

        let (typed_extra, typed_folds) =
            crate::query::query_stat_breakdown(&snap.data, 0, &typed_key, Some(&inv_id));
        let (untyped_extra, untyped_folds) =
            crate::query::query_stat_breakdown(&snap.data, 0, "skill_value", Some(&inv_id));
        let (all_extra, all_folds) =
            crate::query::query_stat_breakdown(&snap.data, 0, "all_skills", Some(&inv_id));
        let extra_skill = typed_extra + untyped_extra + all_extra;

        let mut all_skill_mods = const_mods;
        all_skill_mods.extend(Self::fold_entries_to_modifier_list(snap, typed_folds));
        all_skill_mods.extend(Self::fold_entries_to_modifier_list(snap, untyped_folds));
        all_skill_mods.extend(Self::fold_entries_to_modifier_list(snap, all_folds));
        let skill_modifiers = Self::merge_modifier_entries(all_skill_mods);
        let skill_modifier_total: i32 = skill_modifiers.iter().map(|e| e.delta).sum();

        let (eff_diff, base_diff, diff_target, diff_mods) =
            self.compute_skill_test_difficulty_breakdown(snap, defs, corpus, &inv_id);

        let mut committed_icons = Vec::with_capacity(committed_ids.len());
        let mut commit_bonus = 0i32;
        for cid in &committed_ids {
            let def_id = snap
                .data
                .board
                .cards
                .get(cid)
                .map(|c| c.definition_id.clone())
                .unwrap_or_default();
            let (matching_icons, wild_icons) = defs
                .get(&def_id)
                .map(|p| p.skill_icon_breakdown(&skill_key))
                .unwrap_or((0, 0));
            let total_icons = matching_icons + wild_icons;
            commit_bonus += total_icons;
            committed_icons.push(CommittedCardIconsEntry {
                card_id: cid.clone(),
                definition_id: def_id,
                matching_icons,
                wild_icons,
                total_icons,
            });
        }

        let base_skill = (printed_base_skill + const_delta).max(0);
        if let Some(st) = snap.run.skill_tests.last_mut() {
            st.printed_base_skill = printed_base_skill;
            st.base_skill = base_skill;
            st.skill_modifiers = skill_modifiers;
            st.skill_modifier_total = skill_modifier_total;
            st.difficulty = eff_diff;
            st.base_difficulty = base_diff;
            st.difficulty_target_card_id = diff_target;
            st.difficulty_modifiers = diff_mods;
            st.committed_icons = committed_icons;
            if st_step == "ST.1" || st_step == "ST.2" {
                st.modified_skill =
                    (printed_base_skill + skill_modifier_total + commit_bonus).max(0);
            }
        }

        (printed_base_skill, const_delta, extra_skill, commit_bonus)
    }

    fn begin_skill_test(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        inserts: Vec<FlowInsert>,
        env_backup: IrEnv,
    ) {
        let inv = self
            .env
            .step_env
            .get("investigator")
            .and_then(IrVal::as_str)
            .map(ToString::to_string)
            .unwrap_or_else(|| self.env.resolve_ref(snap, "performing").to_memory_string());
        let mut skill = self
            .env
            .step_env
            .get("skill")
            .and_then(IrVal::as_str)
            .unwrap_or("intellect")
            .to_string();
        let test_kind = self
            .env
            .step_env
            .get("test_kind")
            .and_then(IrVal::as_str)
            .unwrap_or("")
            .to_string();
        // Check `rule: override_investigation_skill` (`01152`/`01153`/`01154` Arkham Woods)
        if test_kind == "investigation" {
            let loc_id = self
                .env
                .step_env
                .get("location")
                .and_then(|v| v.as_id_list().into_iter().next())
                .or_else(|| resolve_location_of(snap, &inv))
                .unwrap_or_default();
            if !loc_id.is_empty() {
                if let Some(ov) = override_investigation_skill(snap, defs, corpus, &loc_id) {
                    skill = ov;
                }
            }
        }
        // Check `rule: substitute_skill` (`01536` Mind over Matter: use Intellect for Combat/Agility)
        skill = effective_substituted_skill(snap, defs, corpus, &inv, &skill);
        self.env
            .step_env
            .insert("skill".into(), IrVal::Str(skill.clone()));

        // Clear per-test symbol / token memory buffers
        snap.run.memory.remove("st_symbols");
        snap.run.memory.remove("st_tokens");

        let st = SkillTest {
            test_id: format!("st_{}", snap.gen + 1),
            investigator_id: inv.clone(),
            source_card_id: self.env.source_card_id.clone(),
            test_kind,
            skill,
            st_step: "ST.1".into(),
            reveal_batch_start: snap.data.chaos_bag.revealed.len(),
            ..SkillTest::default()
        };
        snap.run.skill_tests.push(st);
        let _ = self.sync_skill_test_breakdown(snap, defs, corpus);
        snap.gen += 1;
        self.env.performing_id = inv;

        self.frames.push(IrFrame::SkillTestStep {
            phase: SkillTestRuntimePhase::AfterSt1Inserts,
            inserts,
            env_backup,
        });
    }

    fn recompute_skill_test_outcome(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
    ) -> (String, String, String, i32, i32, i32, i32, i32, i32, bool, bool, i32, i32, String) {
        let (_printed_base, _const_delta, extra_skill, commit_bonus) =
            self.sync_skill_test_breakdown(snap, defs, corpus);
        let (
            inv_id,
            source_card_id,
            skill_key,
            base_skill,
            difficulty,
            raw_chaos_mod,
            raw_auto_fail,
            tok_label,
        ) = {
            let st = snap.run.skill_tests.last().unwrap();
            let tok_ref = snap.data.chaos_bag.revealed.last();
            let tok_auto_fail =
                tok_ref.is_some_and(|t| chaos_token_kind_str(t) == "auto_fail");
            let tok_label = if snap.data.chaos_bag.revealed.len() <= st.reveal_batch_start {
                "skip".into()
            } else {
                tok_ref
                    .map(|t| {
                        if t.kind == "numeric" {
                            if t.modifier > 0 {
                                format!("+{}", t.modifier)
                            } else {
                                t.modifier.to_string()
                            }
                        } else {
                            chaos_token_kind_str(t).to_string()
                        }
                    })
                    .unwrap_or_else(|| "0".into())
            };
            (
                st.investigator_id.clone(),
                st.source_card_id.clone(),
                st.skill.clone(),
                st.base_skill,
                st.difficulty,
                st.chaos_modifier,
                st.auto_fail || tok_auto_fail,
                tok_label,
            )
        };

        // Re-fold per-token `token_modifier` policies (e.g. `01556` Sure Gamble `op: "negate"`)
        let mut eff_chaos_mod = raw_chaos_mod;
        if let Some(st_toks) = snap.run.memory.get("st_tokens") {
            let mut token_delta = 0i32;
            for (tid, raw_m_str) in st_toks {
                let raw_m = raw_m_str.parse::<i32>().unwrap_or(0);
                let folded_m = crate::query::query_stat_for_subject(
                    &snap.data,
                    raw_m,
                    "token_modifier",
                    tid,
                );
                token_delta += folded_m - raw_m;
            }
            eff_chaos_mod += token_delta;
        }
        // Apply `rule: double_negative_chaos_modifiers` (`01172` Hunting Nightgaunt)
        if eff_chaos_mod < 0
            && has_double_negative_chaos_modifiers(snap, defs, corpus, &self.env.step_env)
        {
            eff_chaos_mod *= 2;
        }

        let auto_succeed = has_active_rule(
            snap,
            defs,
            corpus,
            &inv_id,
            "auto_succeed",
            &self.env.step_env,
        );
        let auto_fail = raw_auto_fail && !auto_succeed;
        let modified = if auto_fail {
            0
        } else {
            (base_skill + commit_bonus + extra_skill + eff_chaos_mod).max(0)
        };
        let success = auto_succeed || (!auto_fail && modified >= difficulty);
        let fail_by = if success {
            0
        } else {
            (difficulty - modified).max(0)
        };
        let succeed_by = if success {
            (modified - difficulty).max(0)
        } else {
            0
        };

        let symbols: Vec<IrVal> = snap
            .run
            .memory
            .get("st_symbols")
            .and_then(|m| m.get("list"))
            .map(|s| {
                s.split(',')
                    .filter(|x| !x.is_empty())
                    .map(|x| IrVal::Str(x.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        if let Some(st) = snap.run.skill_tests.last_mut() {
            st.modified_skill = modified;
            st.success = Some(success);
            st.fail_by = fail_by;
            st.st_step = "ST.6".into();
        }
        self.env
            .step_env
            .insert("success".into(), IrVal::Bool(success));
        self.env
            .step_env
            .insert("fail_by".into(), IrVal::Int(i64::from(fail_by)));
        self.env
            .step_env
            .insert("succeed_by".into(), IrVal::Int(i64::from(succeed_by)));
        self.env
            .step_env
            .insert("revealed_symbols".into(), IrVal::List(symbols));

        (
            inv_id,
            source_card_id,
            skill_key,
            base_skill,
            commit_bonus,
            extra_skill,
            eff_chaos_mod,
            modified,
            difficulty,
            success,
            auto_fail,
            fail_by,
            succeed_by,
            tok_label,
        )
    }

    fn step_skill_test_free_window(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
    ) {
        if self.dry_run_mode || mode != AutoChoiceMode::Ask {
            return;
        }
        let interactive = self.interactive_skill_tests
            || self
                .env
                .step_env
                .get("interactive_free_window")
                .map(IrVal::as_bool)
                .unwrap_or(false);
        if !interactive {
            return;
        }
        let Some(st) = snap.run.skill_tests.last() else {
            return;
        };
        let inv_id = st.investigator_id.clone();
        let test_skill = st.skill.clone();
        let blanks = build_blank_table(snap, defs, corpus);
        let cur_res = snap
            .region_for_place(&inv_id, "resource_pool")
            .or_else(|| {
                snap.data
                    .board
                    .regions
                    .values()
                    .find(|r| r.place == "resource_pool" && r.host_card_id == inv_id)
            })
            .and_then(|r| r.token_stacks.get("resource").copied())
            .unwrap_or(0);
        let is_ctrl_turn = snap.data.framework.active_investigator_id.is_empty()
            || snap.data.framework.active_investigator_id == inv_id;
        let forbid_play = has_active_restriction(
            snap,
            defs,
            corpus,
            &inv_id,
            "forbid_play_asset_or_event",
            None,
        );

        let is_test_relevant = |ab: &IrAbility| -> bool {
            let typed_stat = format!("skill_{test_skill}");
            ab.effects.iter().any(|s| match s {
                IrStmt::Register(reg) => {
                    let dur = reg.get("duration").and_then(Value::as_str).unwrap_or("");
                    let st_name = reg.get("stat").and_then(Value::as_str).unwrap_or("");
                    let rule_name = reg.get("rule").and_then(Value::as_str).unwrap_or("");
                    let restr = reg.get("restriction").and_then(Value::as_str).unwrap_or("");
                    (dur == "this_skill_test"
                        && (st_name == typed_stat
                            || st_name == "skill_value"
                            || st_name == "all_skills"
                            || st_name == "difficulty"
                            || st_name == "shroud"))
                        || rule_name == "substitute_skill"
                        || restr == "forbid_reveal_chaos_token"
                }
                _ => false,
            })
        };

        let mut hooks: Vec<HookInvocation> = Vec::new();
        let mut any_test_relevant = false;
        let cur_loc = resolve_location_of(snap, &inv_id);
        for (cid, card) in &snap.data.board.cards {
            if blanks.by_card.get(cid).is_some_and(|m| m.abilities) {
                continue;
            }
            let zone = card_zone_of(snap, cid).unwrap_or("");
            let in_play_ctrl = card.controller_id == inv_id && zone_matches(zone, "play");
            let is_cur_loc = cur_loc.as_deref() == Some(cid.as_str());
            let in_hand = zone == "hand" && card.controller_id == inv_id;
            for ab in corpus.for_card(&card.definition_id) {
                let is_free = ab.ability_kind == "free" && (in_play_ctrl || is_cur_loc);
                let is_fast_win = ab.ability_kind == "play"
                    && ab.play_form.as_deref() == Some("fast_window")
                    && in_hand
                    && !forbid_play;
                if !is_free && !is_fast_win {
                    continue;
                }
                if !is_test_relevant(ab) {
                    continue;
                }
                if self.limit_exhausted(snap, ab, cid) {
                    continue;
                }
                let env = IrEnv {
                    source_card_id: cid.clone(),
                    controller_id: inv_id.clone(),
                    triggerer_id: inv_id.clone(),
                    performing_id: inv_id.clone(),
                    step_env: self.env.step_env.clone(),
                    ..IrEnv::default()
                };
                if !eval_expr_with_corpus(snap, defs, Some(corpus), &env, &ab.condition).as_bool() {
                    continue;
                }
                if is_fast_win {
                    let base = crate::initiation::default_play_path(cid, true);
                    let (legal, _, _, _) = super::constants::evaluate_card_play_paths(
                        snap, defs, corpus, &inv_id, cid, base, cur_res, 0, is_ctrl_turn,
                    );
                    if legal.is_empty() {
                        continue;
                    }
                }
                if check_ability_validity(snap, defs, corpus, ab, &env).is_err() {
                    continue;
                }
                any_test_relevant = true;
                hooks.push(HookInvocation {
                    ability_id: ab.ability_id.clone(),
                    source_card_id: cid.clone(),
                    controller_id: inv_id.clone(),
                });
            }
        }
        if !any_test_relevant || hooks.is_empty() {
            return;
        }
        // Keep SkillTest breakdown freshly synced before every ST.2 Free Window prompt
        // (e.g. after spending resources on Physical Training +1)!
        let _ = self.sync_skill_test_breakdown(snap, defs, corpus);
        // Re-push `SkillTestFreeWindow { passed: false }` so the player can trigger repeatedly
        // (e.g. spend 2 resources on Physical Training for +2 Combat) until clicking Pass!
        self.frames
            .push(IrFrame::SkillTestFreeWindow { passed: false });
        let mut map = BTreeMap::new();
        let mut entries = Vec::new();
        for (i, h) in hooks.into_iter().enumerate() {
            let eid = format!("stfree_{i}_{}", h.ability_id);
            entries.push(WindowEntryDto {
                entry_id: eid.clone(),
                card_id: h.source_card_id.clone(),
                ability_id: h.ability_id.clone(),
                kind: "free".into(),
                label: h.ability_id.clone(),
                action_cost: 0,
                resource_cost: 0,
                enabled: true,
                disabled_reason: String::new(),
            });
            map.insert(eid, h);
        }
        let pi_id = self.alloc_pi_id("st_free_window");
        let req = InteractionRequest {
            interaction_id: pi_id,
            decider_id: inv_id,
            prompt: "response_window:st2_free_window".into(),
            bind_key: String::new(),
            deadline_ms: Some(15_000),
            always_prompt: false,
            payload: InteractionPayload::ResponseWindow {
                window_id: "rw:st2_free_window".into(),
                timing_label: "st2_free_window".into(),
                entries,
                can_pass: true,
            },
        };
        self.pending = Some(PendingSuspension::SkillTestFreeWindow {
            request: req,
            entries: map,
        });
    }

    fn exec_chaos_reveal(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
    ) {
        let amount = self
            .env
            .step_env
            .get("amount")
            .map(IrVal::as_i64)
            .unwrap_or(1)
            .max(1) as usize;
        let pick_resolve = self
            .env
            .step_env
            .get("pick_resolve")
            .map(IrVal::as_i64)
            .unwrap_or(0) as usize;
        let ignore_rest = self
            .env
            .step_env
            .get("ignore_rest")
            .is_some_and(IrVal::as_bool);
        let inv_id = self
            .env
            .step_env
            .get("investigator")
            .and_then(IrVal::as_str)
            .map(ToString::to_string)
            .or_else(|| snap.run.skill_tests.last().map(|st| st.investigator_id.clone()))
            .unwrap_or_else(|| self.env.resolve_ref(snap, "performing").to_memory_string());

        let is_first_reveal_in_test = snap
            .run
            .skill_tests
            .last()
            .is_none_or(|st| snap.data.chaos_bag.revealed.len() == st.reveal_batch_start);
        let forced_str = if is_first_reveal_in_test {
            self.env
                .step_env
                .get("forced_chaos_token")
                .and_then(IrVal::as_str)
                .or_else(|| {
                    self.env
                        .flow_envs
                        .iter()
                        .rev()
                        .find_map(|(_, m)| m.get("forced_chaos_token").and_then(IrVal::as_str))
                })
                .map(ToString::to_string)
        } else {
            None
        };

        let mut drawn: Vec<ChaosToken> = Vec::new();
        for i in 0..amount {
            let tok = if i == 0 {
                if let Some(ref fs) = forced_str {
                    if let Some(ft) = parse_chaos_token(fs, snap.data.chaos_bag.revealed.len()) {
                        snap.data.chaos_bag.revealed.push(ft.clone());
                        ft
                    } else if !snap.data.chaos_bag.tokens.is_empty() {
                        let idx = crate::rng::next_bounded_for_snap(
                            snap,
                            self.seed,
                            snap.data.chaos_bag.tokens.len(),
                        );
                        let t = snap.data.chaos_bag.tokens.remove(idx);
                        snap.data.chaos_bag.revealed.push(t.clone());
                        t
                    } else {
                        ChaosToken::numeric("tok_zero", 0)
                    }
                } else if !snap.data.chaos_bag.tokens.is_empty() {
                    let idx = crate::rng::next_bounded_for_snap(
                        snap,
                        self.seed,
                        snap.data.chaos_bag.tokens.len(),
                    );
                    let t = snap.data.chaos_bag.tokens.remove(idx);
                    snap.data.chaos_bag.revealed.push(t.clone());
                    t
                } else {
                    ChaosToken::numeric("tok_zero", 0)
                }
            } else if !snap.data.chaos_bag.tokens.is_empty() {
                let idx = crate::rng::next_bounded_for_snap(
                    snap,
                    self.seed,
                    snap.data.chaos_bag.tokens.len(),
                );
                let t = snap.data.chaos_bag.tokens.remove(idx);
                snap.data.chaos_bag.revealed.push(t.clone());
                t
            } else {
                ChaosToken::numeric(format!("tok_zero_{i}"), 0)
            };
            drawn.push(tok);
        }

        // Grotesque Statue (`01571`): `amount: 2, pick_resolve: 1, ignore_rest: true`
        if pick_resolve == 1 && drawn.len() >= 2 {
            let options: Vec<OptionChoiceDto> = drawn
                .iter()
                .map(|t| {
                    let lbl = if t.kind == "numeric" {
                        format!("{:+}", t.modifier)
                    } else {
                        chaos_token_kind_str(t).to_string()
                    };
                    OptionChoiceDto {
                        option_id: t.id.clone(),
                        label: lbl,
                        enabled: true,
                    }
                })
                .collect();
            let default_option_id = options
                .first()
                .map(|o| o.option_id.clone())
                .unwrap_or_default();
            let pi_id = self.alloc_pi_id("chaos_pick_resolve");
            let req = InteractionRequest {
                interaction_id: pi_id,
                decider_id: inv_id,
                prompt: "chaos_pick_resolve".into(),
                bind_key: "picked_chaos_token".into(),
                deadline_ms: None,
                always_prompt: false,
                payload: InteractionPayload::PickOption {
                    options,
                    optional: false,
                    default_option_id,
                },
            };
            if mode != AutoChoiceMode::Ask {
                let seed = self.next_auto_seed(snap, mode);
                if let Ok(ans) = auto_answer(&req, mode, seed) {
                    let pend = PendingSuspension::ChaosPickResolve {
                        drawn,
                        ignore_rest,
                        request: req,
                    };
                    self.apply_pending_answer(snap, defs, corpus, pend, &ans);
                    return;
                }
            }
            self.pending = Some(PendingSuspension::ChaosPickResolve {
                drawn,
                ignore_rest,
                request: req,
            });
            return;
        }

        for tok in drawn.into_iter().rev() {
            self.queue_chaos_token_after_pull(snap, defs, corpus, tok);
        }
    }

    fn queue_chaos_token_after_pull(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        tok: ChaosToken,
    ) {
        let inv_id = snap
            .run
            .skill_tests
            .last()
            .map(|st| st.investigator_id.clone())
            .unwrap_or_else(|| self.env.resolve_ref(snap, "performing").to_memory_string());
        let raw_kind = chaos_token_kind_str(&tok);
        let eff_kind = treat_chaos_token_as(snap, defs, corpus, &inv_id, raw_kind);
        let numeric_mod = if eff_kind == "number" { tok.modifier } else { 0 };

        // Compute preview `modified_skill_value` for post-pull `when seq.chaos.reveal` cards (`01692` Eucatastrophe)
        let preview_mod = if eff_kind == "auto_fail" {
            0
        } else if let Some(st) = snap.run.skill_tests.last() {
            let commit_sum: i32 = st
                .committed_ids
                .iter()
                .map(|cid| {
                    snap.data
                        .board
                        .cards
                        .get(cid)
                        .and_then(|c| defs.get(&c.definition_id))
                        .map(|p| p.skill_icon_bonus(&st.skill))
                        .unwrap_or(0)
                })
                .sum();
            let typed_key = format!("skill_{}", st.skill);
            let extra = crate::query::query_stat_for_subject(&snap.data, 0, &typed_key, &inv_id)
                + crate::query::query_stat_for_subject(&snap.data, 0, "skill_value", &inv_id)
                + crate::query::query_stat_for_subject(&snap.data, 0, "all_skills", &inv_id);
            (st.base_skill + commit_sum + extra + st.chaos_modifier + numeric_mod).max(0)
        } else {
            0
        };

        self.env
            .step_env
            .insert("subject".into(), IrVal::Str(tok.id.clone()));
        self.env
            .step_env
            .insert("token_kind".into(), IrVal::Str(eff_kind.clone()));
        self.env
            .step_env
            .insert("token_modifier".into(), IrVal::Int(i64::from(numeric_mod)));
        self.env.step_env.insert(
            "modified_skill_value".into(),
            IrVal::Int(i64::from(preview_mod)),
        );
        self.env
            .step_env
            .insert("_chaos_pulled".into(), IrVal::Bool(true));

        self.frames.push(IrFrame::ChaosTokenResolve {
            token_id: tok.id,
            token_kind: eff_kind,
            numeric_mod,
            cancelled: false,
            treat_as: None,
        });
        // Post-pull `when` window for `seq.chaos.reveal` (`01505` Wendy, `01692` Eucatastrophe)
        self.frames.push(IrFrame::ResponseLoop {
            flow_id: "seq.chaos.reveal".into(),
            step: None,
            slot: "simultaneous".into(),
            fired: BTreeSet::new(),
            forced_dispatched: false,
            passed: false,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn step_skill_test(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        phase: SkillTestRuntimePhase,
        inserts: Vec<FlowInsert>,
        env_backup: IrEnv,
    ) {
        match phase {
            SkillTestRuntimePhase::AfterSt1Inserts => {
                let st1_stmts: Vec<IrStmt> = inserts
                    .iter()
                    .filter(|ins| ins.at == "after_st_1_frame")
                    .flat_map(|ins| ins.body.iter().cloned())
                    .collect();
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::St2CommitWindow,
                    inserts,
                    env_backup,
                });
                if !st1_stmts.is_empty() {
                    self.frames.push(IrFrame::Seq(st1_stmts.into()));
                }
            }
            SkillTestRuntimePhase::St2CommitWindow => {
                // Recompute full breakdown AFTER `after_st_1_frame` inserts run
                // (e.g. Flashlight `01587` -2 shroud, .45 Automatic `01516` +1 combat, Machete `01520` +1 combat)!
                if let Some(st) = snap.run.skill_tests.last_mut() {
                    st.st_step = "ST.2".into();
                }
                let _ = self.sync_skill_test_breakdown(snap, defs, corpus);
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::St2FreeWindow,
                    inserts,
                    env_backup,
                });
                let interactive = self.interactive_skill_tests
                    || self
                        .env
                        .step_env
                        .get("interactive_commit")
                        .map(IrVal::as_bool)
                        .unwrap_or(false);
                if interactive && mode == AutoChoiceMode::Ask {
                    let (inv_id, test_skill) = snap
                        .run
                        .skill_tests
                        .last()
                        .map(|st| (st.investigator_id.clone(), st.skill.clone()))
                        .unwrap_or_default();
                    let commit_blocked = has_active_restriction(
                        snap,
                        defs,
                        corpus,
                        &inv_id,
                        "forbid_commit_to_test",
                        Some(&inv_id),
                    );
                    let eligible_hand_ids: Vec<String> = if commit_blocked {
                        Vec::new()
                    } else {
                        snap.region_for_place(&inv_id, "hand")
                            .map(|r| {
                                r.card_ids
                                    .iter()
                                    .filter(|cid| {
                                        let card_ctrl = snap
                                            .data
                                            .board
                                            .cards
                                            .get(*cid)
                                            .map(|c| c.controller_id.as_str())
                                            .unwrap_or("");
                                        if is_commit_only_own_test(snap, defs, corpus, cid)
                                            && card_ctrl != inv_id
                                        {
                                            return false;
                                        }
                                        snap.data
                                            .board
                                            .cards
                                            .get(*cid)
                                            .and_then(|c| defs.get(&c.definition_id))
                                            .is_some_and(|p| p.skill_icon_bonus(&test_skill) > 0)
                                    })
                                    .cloned()
                                    .collect()
                            })
                            .unwrap_or_default()
                    };
                    if !eligible_hand_ids.is_empty() {
                        let pi_id = self.alloc_pi_id("commit_cards");
                        let req = from_entity_ids(
                            pi_id,
                            inv_id,
                            "commit_cards",
                            "committed_cards",
                            snap,
                            &eligible_hand_ids,
                            QuantitySpec::any(),
                            true,
                            false,
                            None,
                        );
                        self.pending = Some(PendingSuspension::SkillTestCommit { request: req });
                    }
                }
            }
            SkillTestRuntimePhase::St2FreeWindow => {
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::RevealChaos,
                    inserts,
                    env_backup,
                });
                self.frames
                    .push(IrFrame::SkillTestFreeWindow { passed: false });
            }
            SkillTestRuntimePhase::RevealChaos => {
                let inv_id = snap
                    .run
                    .skill_tests
                    .last()
                    .map(|st| st.investigator_id.clone())
                    .unwrap_or_default();
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::DetermineSuccessWould,
                    inserts,
                    env_backup,
                });
                // Honor `restriction: forbid_reveal_chaos_token` (`01585` Will to Survive)!
                if has_active_restriction(
                    snap,
                    defs,
                    corpus,
                    &inv_id,
                    "forbid_reveal_chaos_token",
                    None,
                ) {
                    self.trace.push("chaos_reveal_skipped:will_to_survive".into());
                    self.push_log(snap, "求生意志：跳过本次混乱标记抽取");
                    return;
                }
                let mut rev_env = BTreeMap::new();
                rev_env.insert("amount".into(), Value::Number(1.into()));
                rev_env.insert("investigator".into(), Value::String(inv_id));
                if let Some(ft) = self
                    .env
                    .step_env
                    .get("forced_chaos_token")
                    .and_then(IrVal::as_str)
                {
                    rev_env.insert("forced_chaos_token".into(), Value::String(ft.into()));
                }
                self.push_flow(
                    snap,
                    defs,
                    corpus,
                    FlowStmt {
                        flow_id: "seq.chaos.reveal".into(),
                        env: rev_env,
                        inserts: Vec::new(),
                        body: Vec::new(),
                    },
                );
            }
            SkillTestRuntimePhase::DetermineSuccessWould => {
                // Initial ST.5/ST.6 determination BEFORE `would` reactions (`01580`/`01584` Lucky!, `01117` Lita)
                let _ = self.recompute_skill_test_outcome(snap, defs, corpus);
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::DetermineSuccessRecomputeAndPrompt,
                    inserts,
                    env_backup,
                });
                self.frames.push(IrFrame::ResponseLoop {
                    flow_id: "seq.skill_test".into(),
                    step: Some("determine_success".into()),
                    slot: "simultaneous".into(),
                    fired: BTreeSet::new(),
                    forced_dispatched: false,
                    passed: false,
                });
            }
            SkillTestRuntimePhase::DetermineSuccessRecomputeAndPrompt => {
                // Recompute AFTER `would` reactions so `Lucky!` (`01580`/`01584`) +2 skill_value flips fail -> success!
                let (
                    inv_id,
                    source_card_id,
                    skill_key,
                    base_skill,
                    commit_bonus,
                    extra_skill,
                    chaos_mod,
                    modified,
                    difficulty,
                    success,
                    auto_fail,
                    fail_by,
                    succeed_by,
                    tok_label,
                ) = self.recompute_skill_test_outcome(snap, defs, corpus);
                let test_kind_label = self
                    .env
                    .step_env
                    .get("test_kind")
                    .and_then(IrVal::as_str)
                    .unwrap_or("skill_test");
                let verdict = if success {
                    format!("成功(超出 {succeed_by})")
                } else if auto_fail {
                    "大失败(自动失败)".to_string()
                } else {
                    format!("失败(差 {fail_by})")
                };
                let (
                    printed_base_skill,
                    skill_modifiers,
                    skill_modifier_total,
                    base_difficulty,
                    difficulty_target_card_id,
                    difficulty_modifiers,
                    committed_icons,
                ) = snap
                    .run
                    .skill_tests
                    .last()
                    .map(|st| {
                        (
                            st.printed_base_skill,
                            st.skill_modifiers.clone(),
                            st.skill_modifier_total,
                            st.base_difficulty,
                            st.difficulty_target_card_id.clone(),
                            st.difficulty_modifiers.clone(),
                            st.committed_icons.clone(),
                        )
                    })
                    .unwrap_or_else(|| {
                        (base_skill, Vec::new(), extra_skill, difficulty, String::new(), Vec::new(), Vec::new())
                    });
                let summary = format!(
                    "{test_kind_label} · {skill_key} 基础{printed_base_skill} 修正{skill_modifier_total:+} 投入+{commit_bonus} 混乱[{tok_label}] → 总计 {modified} vs 难度 {difficulty} · {verdict}"
                );
                let reveal_payload = serde_json::json!({
                    "investigator_id": inv_id,
                    "token": tok_label,
                    "chaos_modifier": chaos_mod,
                    "extra_skill": extra_skill,
                    "skill": skill_key,
                    "test_kind": test_kind_label,
                    "source_card_id": source_card_id,
                    "printed_base_skill": printed_base_skill,
                    "base_skill": base_skill,
                    "skill_modifiers": skill_modifiers,
                    "skill_modifier_total": skill_modifier_total,
                    "commit_bonus": commit_bonus,
                    "committed_icons": committed_icons,
                    "modified": modified,
                    "base_difficulty": base_difficulty,
                    "difficulty_target_card_id": difficulty_target_card_id,
                    "difficulty_modifiers": difficulty_modifiers,
                    "difficulty": difficulty,
                    "success": success,
                    "auto_fail": auto_fail,
                    "fail_by": fail_by,
                    "succeed_by": succeed_by,
                });
                snap.data
                    .facts
                    .chronicle
                    .remembered
                    .insert("last_chaos_reveal".into(), reveal_payload.to_string());
                snap.data
                    .facts
                    .chronicle
                    .remembered
                    .insert("last_skill_test".into(), summary.clone());
                self.push_log(snap, summary);
                self.trace.push(format!(
                    "st_result:success={success},mod={modified},diff={difficulty}"
                ));

                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::DetermineSuccessAfterWindow,
                    inserts,
                    env_backup,
                });

                if self.interactive_reveal_prompts
                    && !self.dry_run_mode
                    && mode == AutoChoiceMode::Ask
                {
                    let pi_id = self.alloc_pi_id("chaos_reveal");
                    let req = InteractionRequest {
                        interaction_id: pi_id,
                        decider_id: inv_id,
                        prompt: "chaos_token_reveal".into(),
                        bind_key: String::new(),
                        deadline_ms: None,
                        always_prompt: true,
                        payload: InteractionPayload::PickOption {
                            options: vec![OptionChoiceDto {
                                option_id: "continue".into(),
                                label: "确认结果并继续".into(),
                                enabled: true,
                            }],
                            optional: false,
                            default_option_id: "continue".into(),
                        },
                    };
                    self.pending = Some(PendingSuspension::ConfirmAck { request: req });
                }
            }
            SkillTestRuntimePhase::DetermineSuccessAfterWindow => {
                let after_st6_stmts: Vec<IrStmt> = inserts
                    .iter()
                    .filter(|ins| ins.at == "after_st_6_after_window")
                    .flat_map(|ins| ins.body.iter().cloned())
                    .collect();
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::St7Inserts,
                    inserts,
                    env_backup,
                });
                // Execute `after_st_6_after_window` inserts (`01687` Lockpicks) right AFTER the ST.6 `after` window!
                if !after_st6_stmts.is_empty() {
                    self.frames.push(IrFrame::Seq(after_st6_stmts.into()));
                }
                self.frames.push(IrFrame::ResponseLoop {
                    flow_id: "seq.skill_test".into(),
                    step: Some("determine_success".into()),
                    slot: "after".into(),
                    fired: BTreeSet::new(),
                    forced_dispatched: false,
                    passed: false,
                });
            }
            SkillTestRuntimePhase::St7Inserts => {
                if let Some(st) = snap.run.skill_tests.last_mut() {
                    st.st_step = "ST.7".into();
                }
                let st7_stmts: Vec<IrStmt> = inserts
                    .iter()
                    .filter(|ins| ins.at == "in_st_7_batch")
                    .flat_map(|ins| ins.body.iter().cloned())
                    .collect();

                // Collect matching `skill` abilities (`seq.skill_test` step=`apply_results`, slot=`resolve`)
                // on cards committed during ST.2 (e.g., Deduction `01539:skill:0`, Vicious Blow `01525:skill:0`!).
                let committed_ids: Vec<String> = snap
                    .run
                    .skill_tests
                    .last()
                    .map(|st| st.committed_ids.clone())
                    .unwrap_or_default();
                let mut skill_hooks: Vec<HookInvocation> = Vec::new();
                for cid in &committed_ids {
                    let Some(card) = snap.data.board.cards.get(cid) else {
                        continue;
                    };
                    for ab in corpus.for_card(&card.definition_id) {
                        if ab.ability_kind != "skill" {
                            continue;
                        }
                        let Some(hook) = &ab.hook else {
                            continue;
                        };
                        if hook.flow_id.as_deref() != Some("seq.skill_test")
                            || hook.step.as_deref() != Some("apply_results")
                            || hook.slot != "resolve"
                        {
                            continue;
                        }
                        let mut check_env = self.env.clone();
                        check_env.source_card_id = cid.clone();
                        check_env.controller_id = if card.controller_id.is_empty() {
                            self.env.performing_id.clone()
                        } else {
                            card.controller_id.clone()
                        };
                        if eval_expr_with_corpus(snap, defs, Some(corpus), &check_env, &ab.condition)
                            .as_bool()
                        {
                            skill_hooks.push(HookInvocation {
                                ability_id: ab.ability_id.clone(),
                                source_card_id: cid.clone(),
                                controller_id: check_env.controller_id,
                            });
                        }
                    }
                }
                // Collect inline delayed listeners (`01104:cultist:std/hard`, `01120:tablet`, `01502/01503:elder_sign`)
                let inline_st7 = self.collect_inline_listeners(
                    snap,
                    "seq.skill_test",
                    Some("apply_results"),
                    "resolve",
                    &BTreeSet::new(),
                );

                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::St7AfterWindow,
                    inserts,
                    env_backup,
                });
                // Push inline ST.7 listeners underneath committed hooks so symbol penalties/bonuses settle in ST.7!
                for rec in inline_st7.into_iter().rev() {
                    self.frames.push(IrFrame::EnterInlineListener(rec));
                }
                if !st7_stmts.is_empty() {
                    self.frames.push(IrFrame::Seq(st7_stmts.into()));
                }
                // Push committed skill hooks ON TOP of `st7_stmts` so Vicious Blow's `attack_damage +1`
                // registers BEFORE `seq.effect.deal` and Deduction's `discover_clue` runs in ST.7!
                self.push_forced_hooks(snap, corpus, skill_hooks);
            }
            SkillTestRuntimePhase::St7AfterWindow => {
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::BeforeSt8Inserts,
                    inserts,
                    env_backup,
                });
                self.frames.push(IrFrame::ResponseLoop {
                    flow_id: "seq.skill_test".into(),
                    step: Some("apply_results".into()),
                    slot: "after".into(),
                    fired: BTreeSet::new(),
                    forced_dispatched: false,
                    passed: false,
                });
            }
            SkillTestRuntimePhase::BeforeSt8Inserts => {
                // Execute `before_st_8` inserts (`01560` Shrivelling, `01566`/`01569` Blinding Light, `01574` Baseball Bat)
                let before_st8_stmts: Vec<IrStmt> = inserts
                    .iter()
                    .filter(|ins| ins.at == "before_st_8")
                    .flat_map(|ins| ins.body.iter().cloned())
                    .collect();
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::St8EndAfterWindow,
                    inserts: Vec::new(),
                    env_backup,
                });
                if !before_st8_stmts.is_empty() {
                    self.frames.push(IrFrame::Seq(before_st8_stmts.into()));
                }
            }
            SkillTestRuntimePhase::St8EndAfterWindow => {
                // 1. Committed `skill` abilities hooking `(seq.skill_test, step: end, slot: after)` (e.g. `01553` Opportunist!)
                let committed_ids: Vec<String> = snap
                    .run
                    .skill_tests
                    .last()
                    .map(|st| st.committed_ids.clone())
                    .unwrap_or_default();
                let mut end_skill_hooks: Vec<HookInvocation> = Vec::new();
                for cid in &committed_ids {
                    let Some(card) = snap.data.board.cards.get(cid) else {
                        continue;
                    };
                    for ab in corpus.for_card(&card.definition_id) {
                        if ab.ability_kind != "skill" {
                            continue;
                        }
                        let Some(hook) = &ab.hook else {
                            continue;
                        };
                        if hook.flow_id.as_deref() == Some("seq.skill_test")
                            && hook.step.as_deref() == Some("end")
                            && hook.slot == "after"
                        {
                            let mut check_env = self.env.clone();
                            check_env.source_card_id = cid.clone();
                            check_env.controller_id = if card.controller_id.is_empty() {
                                self.env.performing_id.clone()
                            } else {
                                card.controller_id.clone()
                            };
                            if eval_expr_with_corpus(
                                snap,
                                defs,
                                Some(corpus),
                                &check_env,
                                &ab.condition,
                            )
                            .as_bool()
                            {
                                end_skill_hooks.push(HookInvocation {
                                    ability_id: ab.ability_id.clone(),
                                    source_card_id: cid.clone(),
                                    controller_id: check_env.controller_id,
                                });
                            }
                        }
                    }
                }
                // 2. Inline listeners hooking `after seq.skill_test` (`01104:skull:hard`, `01142:skull:hard`)
                // while `step_env["success"]` is still set!
                let inline_after_test = self.collect_inline_listeners(
                    snap,
                    "seq.skill_test",
                    None,
                    "after",
                    &BTreeSet::new(),
                );
                self.frames.push(IrFrame::SkillTestStep {
                    phase: SkillTestRuntimePhase::Cleanup,
                    inserts: Vec::new(),
                    env_backup,
                });
                for rec in inline_after_test.into_iter().rev() {
                    self.frames.push(IrFrame::EnterInlineListener(rec));
                }
                // Remember which committed cards ran `end/after` (e.g. `01553` Opportunist returning to hand)
                if !end_skill_hooks.is_empty() {
                    let slot = snap.run.memory.entry("st_returned_commits".into()).or_default();
                    for h in &end_skill_hooks {
                        slot.insert(h.source_card_id.clone(), "true".into());
                    }
                    self.push_forced_hooks(snap, corpus, end_skill_hooks);
                }
            }
            SkillTestRuntimePhase::Cleanup => {
                // Return revealed tokens from this test back to chaos bag tokens & discard committed cards
                // (skipping cards returned to hand by `01553` Opportunist!)
                let returned_set: BTreeSet<String> = snap
                    .run
                    .memory
                    .remove("st_returned_commits")
                    .map(|m| m.into_keys().collect())
                    .unwrap_or_default();
                if let Some(st) = snap.run.skill_tests.pop() {
                    let drained: Vec<ChaosToken> =
                        snap.data.chaos_bag.revealed.drain(st.reveal_batch_start..).collect();
                    snap.data.chaos_bag.tokens.extend(drained);
                    for cid in &st.committed_ids {
                        if !returned_set.contains(cid) {
                            let _ = move_card_to_target(snap, cid, "investigator_discard");
                        }
                    }
                }
                // Expire `this_skill_test` & path-scoped skill modifiers + inline listeners
                expire_policies_by_lifetime(
                    snap,
                    &["this_skill_test", "during_subject_resolution_tests"],
                );
                snap.run.memory.remove("st_symbols");
                snap.run.memory.remove("st_tokens");
                snap.gen += 1;
                self.env = env_backup;
                self.last_created = true;
            }
        }
    }

    fn exec_search_flow(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
    ) {
        let inv_id = self
            .env
            .step_env
            .get("investigator")
            .and_then(IrVal::as_str)
            .map(ToString::to_string)
            .unwrap_or_else(|| self.env.resolve_ref(snap, "controller").to_memory_string());
        let search_mode = self
            .env
            .step_env
            .get("mode")
            .and_then(IrVal::as_str)
            .unwrap_or("search")
            .to_string();
        let top_n = self
            .env
            .step_env
            .get("top")
            .map(IrVal::as_i64)
            .filter(|&n| n > 0)
            .map(|n| n as usize);
        let pick_n = self
            .env
            .step_env
            .get("pick")
            .map(IrVal::as_i64)
            .unwrap_or(1)
            .max(1) as usize;
        let outcome = self
            .env
            .step_env
            .get("outcome")
            .and_then(IrVal::as_str)
            .unwrap_or("")
            .to_string();
        let bind_picked = self
            .env
            .step_env
            .get("bind_picked")
            .or_else(|| self.env.step_env.get("bind_key"))
            .and_then(IrVal::as_str)
            .unwrap_or("")
            .to_string();
        let reorder = self
            .env
            .step_env
            .get("reorder")
            .is_some_and(IrVal::as_bool);
        let filter_card_type = self
            .env
            .step_env
            .get("card_type")
            .and_then(IrVal::as_str)
            .map(ToString::to_string);
        let filter_trait = self
            .env
            .step_env
            .get("trait")
            .and_then(IrVal::as_str)
            .map(ToString::to_string);
        let filter_trait_any: Vec<String> = self
            .env
            .step_env
            .get("trait_any")
            .and_then(IrVal::as_str)
            .map(|s| s.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect())
            .unwrap_or_default();
        let filter_weakness = self
            .env
            .step_env
            .get("weakness")
            .and_then(|v| match v {
                IrVal::Bool(b) => Some(*b),
                _ => None,
            });
        let campaign_log_key = self
            .env
            .step_env
            .get("campaign_log_key")
            .and_then(IrVal::as_str)
            .map(ToString::to_string);

        // Resolve deck/pool cards & shuffleable primary deck region
        let deck_args = self
            .env
            .step_env
            .get("deck")
            .map(IrVal::as_id_list)
            .unwrap_or_default();
        let mut pool: Vec<String> = Vec::new();
        let mut primary_deck_rid: Option<String> = None;
        for arg in &deck_args {
            if let Some(reg) = snap.data.board.regions.get(arg) {
                if primary_deck_rid.is_none()
                    && matches!(reg.place.as_str(), "investigator_deck" | "deck" | "encounter_deck")
                {
                    primary_deck_rid = Some(reg.id.clone());
                }
                pool.extend(reg.card_ids.clone());
            } else if let Some((rid, reg)) = snap
                .data
                .board
                .regions
                .iter()
                .find(|(_, r)| zone_matches(&r.place, arg))
            {
                if primary_deck_rid.is_none()
                    && matches!(reg.place.as_str(), "investigator_deck" | "deck" | "encounter_deck")
                {
                    primary_deck_rid = Some(rid.clone());
                }
                pool.extend(reg.card_ids.clone());
            } else if snap.data.board.cards.contains_key(arg) {
                if primary_deck_rid.is_none() {
                    if let Some(rid) = card_region_id_of(snap, arg) {
                        if snap.data.board.regions.get(&rid).is_some_and(|r| {
                            matches!(r.place.as_str(), "investigator_deck" | "deck" | "encounter_deck")
                        }) {
                            primary_deck_rid = Some(rid);
                        }
                    }
                }
                pool.push(arg.clone());
            }
        }
        if let Some(n) = top_n {
            pool.truncate(n);
        }

        if self.dry_run_mode {
            if !pool.is_empty() {
                self.dry_run_changed = true;
                self.last_created = true;
            }
            return;
        }

        // Mode 1: `look_at` (+ optional `reorder: true`, e.g. `01561`/`01690` Scrying)
        if search_mode == "look_at" {
            if !bind_picked.is_empty() {
                self.bind_memory(
                    snap,
                    &bind_picked,
                    IrVal::List(pool.iter().cloned().map(IrVal::Str).collect()),
                );
            }
            self.last_created = !pool.is_empty();
            if reorder && pool.len() >= 2 {
                if let Some(deck_rid) = primary_deck_rid {
                    if mode == AutoChoiceMode::Ask {
                        let options: Vec<OptionChoiceDto> = pool
                            .iter()
                            .map(|cid| OptionChoiceDto {
                                option_id: cid.clone(),
                                label: card_code_tag(snap, cid),
                                enabled: true,
                            })
                            .collect();
                        let default_option_id = options
                            .first()
                            .map(|o| o.option_id.clone())
                            .unwrap_or_default();
                        let pi_id = self.alloc_pi_id("search_reorder");
                        let req = InteractionRequest {
                            interaction_id: pi_id,
                            decider_id: inv_id,
                            prompt: "reorder_deck:pos_1".into(),
                            bind_key: "reorder_next".into(),
                            deadline_ms: None,
                            always_prompt: false,
                            payload: InteractionPayload::PickOption {
                                options,
                                optional: false,
                                default_option_id,
                            },
                        };
                        self.pending = Some(PendingSuspension::SearchReorder {
                            deck_rid,
                            remaining: pool,
                            placed: Vec::new(),
                            request: req,
                        });
                        return;
                    }
                }
            }
            return;
        }

        // Mode 2: Standard filtered search
        let log_entries: Vec<String> = if let Some(ref sec) = campaign_log_key {
            let prefix = format!("[{sec}] ");
            snap.data
                .facts
                .chronicle
                .log
                .iter()
                .filter_map(|e| e.text.strip_prefix(&prefix).map(ToString::to_string))
                .collect()
        } else {
            Vec::new()
        };

        let blanks = build_blank_table(snap, defs, corpus);
        let matches: Vec<String> = pool
            .into_iter()
            .filter(|cid| {
                let Some(card) = snap.data.board.cards.get(cid) else {
                    return false;
                };
                if let Some(ref ct) = filter_card_type {
                    let actual_ct = match card.card_type {
                        CardType::Investigator => "investigator",
                        CardType::Asset => "asset",
                        CardType::Event => "event",
                        CardType::Skill => "skill",
                        CardType::Enemy => "enemy",
                        CardType::Treachery => "treachery",
                        CardType::Location => "location",
                        CardType::Act => "act",
                        CardType::Agenda => "agenda",
                    };
                    if !actual_ct.eq_ignore_ascii_case(ct) {
                        return false;
                    }
                }
                if let Some(ref tr) = filter_trait {
                    let ts = crate::characteristic::effective_traits(
                        &snap.data,
                        defs,
                        Some(&blanks),
                        cid,
                    );
                    if !ts.iter().any(|t| t.eq_ignore_ascii_case(tr)) {
                        return false;
                    }
                }
                if !filter_trait_any.is_empty() {
                    let ts = crate::characteristic::effective_traits(
                        &snap.data,
                        defs,
                        Some(&blanks),
                        cid,
                    );
                    if !filter_trait_any
                        .iter()
                        .any(|want| ts.iter().any(|t| t.eq_ignore_ascii_case(want)))
                    {
                        return false;
                    }
                }
                if let Some(want_w) = filter_weakness {
                    if crate::characteristic::is_weakness(snap, defs, cid) != want_w {
                        return false;
                    }
                }
                if campaign_log_key.is_some() {
                    let title = defs
                        .get(&card.definition_id)
                        .map(|p| p.title.as_str())
                        .unwrap_or("");
                    if !log_entries.iter().any(|e| {
                        e == &card.definition_id
                            || (!title.is_empty() && e.eq_ignore_ascii_case(title))
                    }) {
                        return false;
                    }
                }
                true
            })
            .collect();

        // Bind-only multi-result search (e.g. `01146` escaped cultists)
        if outcome.is_empty() && !bind_picked.is_empty() {
            self.bind_memory(
                snap,
                &bind_picked,
                IrVal::List(matches.iter().cloned().map(IrVal::Str).collect()),
            );
            self.last_created = !matches.is_empty();
            return;
        }

        if matches.is_empty() {
            if let Some(ref rid) = primary_deck_rid {
                shuffle_region_cards(snap, self.seed, rid);
            }
            if !bind_picked.is_empty() {
                self.bind_memory(snap, &bind_picked, IrVal::Null);
            }
            self.last_created = false;
            return;
        }

        let need_pick = pick_n.min(matches.len());
        if matches.len() > need_pick && mode == AutoChoiceMode::Ask {
            let pi_id = self.alloc_pi_id("search_pick");
            let req = from_entity_ids(
                pi_id,
                inv_id.clone(),
                "search_pick",
                if bind_picked.is_empty() {
                    "searched_card".into()
                } else {
                    bind_picked.clone()
                },
                snap,
                &matches,
                QuantitySpec::exact(need_pick as u32),
                false,
                false,
                None,
            );
            self.pending = Some(PendingSuspension::SearchPick {
                inv_id,
                outcome,
                bind_picked,
                shuffle_region: primary_deck_rid,
                request: req,
            });
            return;
        }

        let chosen: Vec<String> = matches.into_iter().take(need_pick).collect();
        self.finish_search_outcome(
            snap,
            defs,
            corpus,
            &inv_id,
            &outcome,
            &bind_picked,
            primary_deck_rid.as_deref(),
            chosen,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_search_outcome(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        inv_id: &str,
        outcome: &str,
        bind_picked: &str,
        shuffle_region: Option<&str>,
        picked_ids: Vec<String>,
    ) {
        if !bind_picked.is_empty() {
            let bound = if picked_ids.len() == 1 {
                IrVal::Str(picked_ids[0].clone())
            } else {
                IrVal::List(picked_ids.iter().cloned().map(IrVal::Str).collect())
            };
            self.bind_memory(snap, bind_picked, bound);
        }
        // Shuffle the searched deck first (before drawing/revelation settles)
        if let Some(rid) = shuffle_region {
            shuffle_region_cards(snap, self.seed, rid);
        }
        for cid in &picked_ids {
            match outcome {
                "add_to_hand" => {
                    let dest = ensure_host_region(snap, inv_id, "hand");
                    if move_card_to_region_id(snap, cid, &dest) {
                        self.last_created = true;
                        let tag = card_code_tag(snap, cid);
                        self.push_log(snap, format!("检索并将 {tag} 加入手牌"));
                    }
                }
                "draw" => {
                    let is_enc_or_weak = snap.data.board.cards.get(cid).is_some_and(|c| {
                        matches!(c.card_type, CardType::Enemy | CardType::Treachery)
                            || crate::characteristic::is_weakness(snap, defs, cid)
                            || corpus
                                .for_card(&c.definition_id)
                                .into_iter()
                                .any(|a| a.ability_kind == "revelation")
                    });
                    if is_enc_or_weak {
                        let transit = ensure_host_region(snap, inv_id, "transit");
                        let _ = move_card_to_region_id(snap, cid, &transit);
                        self.push_flow(
                            snap,
                            defs,
                            corpus,
                            FlowStmt {
                                flow_id: "seq.draw".into(),
                                env: BTreeMap::from([
                                    ("step".into(), Value::String("resolve_drawn".into())),
                                    ("subject".into(), Value::String(cid.clone())),
                                    ("card".into(), Value::String(cid.clone())),
                                    ("investigator".into(), Value::String(inv_id.to_string())),
                                ]),
                                inserts: Vec::new(),
                                body: Vec::new(),
                            },
                        );
                    } else {
                        self.push_flow(
                            snap,
                            defs,
                            corpus,
                            FlowStmt {
                                flow_id: "seq.enter_hand".into(),
                                env: BTreeMap::from([
                                    ("subject".into(), Value::String(cid.clone())),
                                    ("card".into(), Value::String(cid.clone())),
                                    ("investigator".into(), Value::String(inv_id.to_string())),
                                ]),
                                inserts: Vec::new(),
                                body: Vec::new(),
                            },
                        );
                    }
                    self.last_created = true;
                    let tag = card_code_tag(snap, cid);
                    self.push_log(snap, format!("检索并抽取 {tag}"));
                }
                _ => {
                    self.last_created = true;
                }
            }
        }
        self.trace
            .push(format!("search_done:{outcome}:{}", picked_ids.join(",")));
    }

    fn collect_inline_listeners(
        &self,
        snap: &Snapshot,
        flow_id: &str,
        step: Option<&str>,
        slot: &str,
        already_fired: &BTreeSet<String>,
    ) -> Vec<InlineListenerRecord> {
        let Some(map) = snap.run.memory.get("ir_listeners") else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (pid, raw) in map {
            if !snap.data.constraints.policies.contains_key(pid) {
                continue;
            }
            if already_fired.contains(&format!("inline:{pid}")) {
                continue;
            }
            let Ok(rec) = serde_json::from_str::<InlineListenerRecord>(raw) else {
                continue;
            };
            if rec.flow_id == flow_id && rec.step.as_deref() == step && rec.slot == slot {
                out.push(rec);
            }
        }
        out
    }

    /// Atomic simultaneous Damage + Horror bundle (RR "Dealing Damage/Horror"):
    /// assigns BOTH damage and horror in ONE step BEFORE any post-Assign `WHEN` reaction
    /// (`01521` Guard Dog, `01684` I've Had Worse) and BEFORE any damage/horror tokens are placed.
    fn exec_bundled_deal(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
    ) {
        let mut dmg_amt = self
            .env
            .step_env
            .get("damage_amount")
            .map(IrVal::as_i64)
            .unwrap_or(0) as i32;
        let mut hor_amt = self
            .env
            .step_env
            .get("horror_amount")
            .map(IrVal::as_i64)
            .unwrap_or(0) as i32;
        let direct_dmg = self
            .env
            .step_env
            .get("direct_damage")
            .map(IrVal::as_bool)
            .unwrap_or(false);
        let direct_hor = self
            .env
            .step_env
            .get("direct_horror")
            .map(IrVal::as_bool)
            .unwrap_or(false);
        let targets = self
            .env
            .step_env
            .get("target")
            .map(IrVal::as_id_list)
            .unwrap_or_default();
        let cause_source = self.env.source_card_id.clone();

        if targets.is_empty() {
            return;
        }
        let primary = targets[0].clone();
        if let Some(atk_enemy) = self.env.step_env.get("enemy").and_then(IrVal::as_str) {
            if dmg_amt > 0 {
                let b = crate::query::query_stat_for_subject(&snap.data, 0, "attack_damage", atk_enemy);
                dmg_amt = (dmg_amt + b).max(0);
            }
            if hor_amt > 0 {
                let b = crate::query::query_stat_for_subject(&snap.data, 0, "attack_horror", atk_enemy);
                hor_amt = (hor_amt + b).max(0);
            }
        }
        dmg_amt = dmg_amt.max(0);
        hor_amt = hor_amt.max(0);
        if dmg_amt == 0 && hor_amt == 0 {
            return;
        }

        let is_inv = snap
            .data
            .board
            .cards
            .get(&primary)
            .is_some_and(|c| c.card_type == CardType::Investigator);
        if is_inv {
            let soak_asset_ids: Vec<String> = snap
                .data
                .board
                .regions
                .values()
                .filter(|r| r.place == "play_area")
                .flat_map(|r| r.card_ids.iter())
                .filter(|cid| {
                    snap.data.board.cards.get(*cid).is_some_and(|c| {
                        c.controller_id == primary
                            && c.card_type != CardType::Investigator
                            && (card_assign_remaining(snap, defs, cid, Affliction::Damage) > 0
                                || card_assign_remaining(snap, defs, cid, Affliction::Horror) > 0)
                    })
                })
                .cloned()
                .collect();
            for aid in soak_asset_ids {
                let _ = ensure_host_region(snap, &aid, "tokens");
            }
        }

        let dmg_cands = if dmg_amt > 0 && is_inv && !direct_dmg {
            assign_candidates_direct(snap, defs, &primary, Affliction::Damage, false)
        } else if dmg_amt > 0 {
            vec![primary.clone()]
        } else {
            Vec::new()
        };
        let hor_cands = if hor_amt > 0 && is_inv && !direct_hor {
            assign_candidates_direct(snap, defs, &primary, Affliction::Horror, false)
        } else if hor_amt > 0 {
            vec![primary.clone()]
        } else {
            Vec::new()
        };

        let need_dmg_pi = dmg_amt > 0 && dmg_cands.len() > 1;
        let need_hor_pi = hor_amt > 0 && hor_cands.len() > 1;

        if need_dmg_pi && need_hor_pi {
            // ONE combined simultaneous Damage + Horror AssignAmounts PI!
            let mut dto_targets = Vec::new();
            for cid in &dmg_cands {
                let is_i = snap
                    .data
                    .board
                    .cards
                    .get(cid)
                    .is_some_and(|c| c.card_type == CardType::Investigator);
                dto_targets.push(AssignTargetDto {
                    target_id: format!("damage:{cid}"),
                    label: cid.clone(),
                    min_amount: 0,
                    max_amount: if is_i {
                        None
                    } else {
                        Some(card_assign_remaining(snap, defs, cid, Affliction::Damage).max(0) as u32)
                    },
                });
            }
            for cid in &hor_cands {
                let is_i = snap
                    .data
                    .board
                    .cards
                    .get(cid)
                    .is_some_and(|c| c.card_type == CardType::Investigator);
                dto_targets.push(AssignTargetDto {
                    target_id: format!("horror:{cid}"),
                    label: cid.clone(),
                    min_amount: 0,
                    max_amount: if is_i {
                        None
                    } else {
                        Some(card_assign_remaining(snap, defs, cid, Affliction::Horror).max(0) as u32)
                    },
                });
            }
            let group_totals = BTreeMap::from([
                ("damage".to_string(), dmg_amt as u32),
                ("horror".to_string(), hor_amt as u32),
            ]);
            let pi_id = self.alloc_pi_id("deal_assign");
            let req = InteractionRequest {
                interaction_id: pi_id,
                decider_id: primary.clone(),
                prompt: "assign_damage_and_horror".into(),
                bind_key: "deal_shares".into(),
                deadline_ms: None,
                always_prompt: false,
                payload: InteractionPayload::AssignAmounts {
                    resource_kind: "damage_and_horror".into(),
                    targets: dto_targets,
                    quantity: QuantitySpec::exact((dmg_amt + hor_amt) as u32),
                    optional: false,
                    group_totals,
                },
            };
            if mode != AutoChoiceMode::Ask {
                let seed = self.next_auto_seed(snap, mode);
                if let Ok(ans) = auto_answer(&req, mode, seed) {
                    let pend = PendingSuspension::DealAssign {
                        mode: DealAssignMode::Bundled,
                        fixed_damage: Vec::new(),
                        fixed_horror: Vec::new(),
                        cause_source,
                        primary_target: primary,
                        request: req,
                    };
                    self.apply_pending_answer(snap, defs, corpus, pend, &ans);
                    return;
                }
            }
            self.pending = Some(PendingSuspension::DealAssign {
                mode: DealAssignMode::Bundled,
                fixed_damage: Vec::new(),
                fixed_horror: Vec::new(),
                cause_source,
                primary_target: primary,
                request: req,
            });
            return;
        }

        if need_dmg_pi {
            let dto_targets: Vec<AssignTargetDto> = dmg_cands
                .iter()
                .map(|cid| {
                    let is_i = snap
                        .data
                        .board
                        .cards
                        .get(cid)
                        .is_some_and(|c| c.card_type == CardType::Investigator);
                    AssignTargetDto {
                        target_id: cid.clone(),
                        label: cid.clone(),
                        min_amount: 0,
                        max_amount: if is_i {
                            None
                        } else {
                            Some(card_assign_remaining(snap, defs, cid, Affliction::Damage).max(0) as u32)
                        },
                    }
                })
                .collect();
            let fixed_horror = if hor_amt > 0 {
                vec![(primary.clone(), hor_amt)]
            } else {
                Vec::new()
            };
            let pi_id = self.alloc_pi_id("deal_assign");
            let req = InteractionRequest {
                interaction_id: pi_id,
                decider_id: primary.clone(),
                prompt: "assign_damage".into(),
                bind_key: "deal_shares".into(),
                deadline_ms: None,
                always_prompt: false,
                payload: InteractionPayload::AssignAmounts {
                    resource_kind: "damage".into(),
                    targets: dto_targets,
                    quantity: QuantitySpec::exact(dmg_amt as u32),
                    optional: false,
                    group_totals: BTreeMap::new(),
                },
            };
            if mode != AutoChoiceMode::Ask {
                let seed = self.next_auto_seed(snap, mode);
                if let Ok(ans) = auto_answer(&req, mode, seed) {
                    let pend = PendingSuspension::DealAssign {
                        mode: DealAssignMode::Single(Affliction::Damage),
                        fixed_damage: Vec::new(),
                        fixed_horror,
                        cause_source,
                        primary_target: primary,
                        request: req,
                    };
                    self.apply_pending_answer(snap, defs, corpus, pend, &ans);
                    return;
                }
            }
            self.pending = Some(PendingSuspension::DealAssign {
                mode: DealAssignMode::Single(Affliction::Damage),
                fixed_damage: Vec::new(),
                fixed_horror,
                cause_source,
                primary_target: primary,
                request: req,
            });
            return;
        }

        if need_hor_pi {
            let dto_targets: Vec<AssignTargetDto> = hor_cands
                .iter()
                .map(|cid| {
                    let is_i = snap
                        .data
                        .board
                        .cards
                        .get(cid)
                        .is_some_and(|c| c.card_type == CardType::Investigator);
                    AssignTargetDto {
                        target_id: cid.clone(),
                        label: cid.clone(),
                        min_amount: 0,
                        max_amount: if is_i {
                            None
                        } else {
                            Some(card_assign_remaining(snap, defs, cid, Affliction::Horror).max(0) as u32)
                        },
                    }
                })
                .collect();
            let fixed_damage = if dmg_amt > 0 {
                vec![(primary.clone(), dmg_amt)]
            } else {
                Vec::new()
            };
            let pi_id = self.alloc_pi_id("deal_assign");
            let req = InteractionRequest {
                interaction_id: pi_id,
                decider_id: primary.clone(),
                prompt: "assign_horror".into(),
                bind_key: "deal_shares".into(),
                deadline_ms: None,
                always_prompt: false,
                payload: InteractionPayload::AssignAmounts {
                    resource_kind: "horror".into(),
                    targets: dto_targets,
                    quantity: QuantitySpec::exact(hor_amt as u32),
                    optional: false,
                    group_totals: BTreeMap::new(),
                },
            };
            if mode != AutoChoiceMode::Ask {
                let seed = self.next_auto_seed(snap, mode);
                if let Ok(ans) = auto_answer(&req, mode, seed) {
                    let pend = PendingSuspension::DealAssign {
                        mode: DealAssignMode::Single(Affliction::Horror),
                        fixed_damage,
                        fixed_horror: Vec::new(),
                        cause_source,
                        primary_target: primary,
                        request: req,
                    };
                    self.apply_pending_answer(snap, defs, corpus, pend, &ans);
                    return;
                }
            }
            self.pending = Some(PendingSuspension::DealAssign {
                mode: DealAssignMode::Single(Affliction::Horror),
                fixed_damage,
                fixed_horror: Vec::new(),
                cause_source,
                primary_target: primary,
                request: req,
            });
            return;
        }

        let dmg_legs = if dmg_amt > 0 {
            vec![(primary.clone(), dmg_amt)]
        } else {
            Vec::new()
        };
        let hor_legs = if hor_amt > 0 {
            vec![(primary.clone(), hor_amt)]
        } else {
            Vec::new()
        };
        self.queue_deal_bundle(dmg_legs, hor_legs, cause_source, primary);
    }

    /// Populate post-Assign `step_env` (`subjects`, `damage_subjects`, `horror_subjects`, `legs`,
    /// `damage`, `horror`) and schedule ONE combined post-Assign `WHEN` (`simultaneous`) window
    /// followed by simultaneous damage/horror token placement (`ApplyDealLegs`).
    fn queue_deal_bundle(
        &mut self,
        damage_legs: Vec<(String, i32)>,
        horror_legs: Vec<(String, i32)>,
        cause_source: String,
        primary: String,
    ) {
        let dmg_subjects: Vec<IrVal> = damage_legs
            .iter()
            .filter(|(_, amt)| *amt > 0)
            .map(|(tid, _)| IrVal::Str(tid.clone()))
            .collect();
        let hor_subjects: Vec<IrVal> = horror_legs
            .iter()
            .filter(|(_, amt)| *amt > 0)
            .map(|(tid, _)| IrVal::Str(tid.clone()))
            .collect();
        let mut union_seen = BTreeSet::new();
        let mut union_subjects = Vec::new();
        for (tid, amt) in damage_legs.iter().chain(horror_legs.iter()) {
            if *amt > 0 && union_seen.insert(tid.clone()) {
                union_subjects.push(IrVal::Str(tid.clone()));
            }
        }
        let dmg_total: i64 = damage_legs
            .iter()
            .filter(|(_, amt)| *amt > 0)
            .map(|(_, a)| i64::from(*a))
            .sum();
        let hor_total: i64 = horror_legs
            .iter()
            .filter(|(_, amt)| *amt > 0)
            .map(|(_, a)| i64::from(*a))
            .sum();

        self.env
            .step_env
            .insert("damage_subjects".into(), IrVal::List(dmg_subjects));
        self.env
            .step_env
            .insert("horror_subjects".into(), IrVal::List(hor_subjects));
        self.env
            .step_env
            .insert("subjects".into(), IrVal::List(union_subjects.clone()));
        self.env
            .step_env
            .insert("legs".into(), IrVal::List(union_subjects));
        self.env
            .step_env
            .insert("damage".into(), IrVal::Int(dmg_total));
        self.env
            .step_env
            .insert("horror".into(), IrVal::Int(hor_total));
        self.frames.push(IrFrame::ApplyDealLegs {
            damage_legs,
            horror_legs,
            cause_source,
            primary,
        });
        if (dmg_total + hor_total) > 0 && !self.dry_run_mode {
            self.frames.push(IrFrame::ResponseLoop {
                flow_id: "seq.effect.deal".into(),
                step: None,
                slot: "simultaneous".into(),
                fired: BTreeSet::new(),
                forced_dispatched: false,
                passed: false,
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn settle_deal_bundle(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        damage_legs: &[(String, i32)],
        horror_legs: &[(String, i32)],
        cause_source: &str,
        _primary: &str,
    ) {
        let mut touched_order: Vec<String> = Vec::new();
        let mut touched_set: BTreeSet<String> = BTreeSet::new();
        let mut applied_dmg_subjs: Vec<IrVal> = Vec::new();
        let mut applied_hor_subjs: Vec<IrVal> = Vec::new();
        let mut applied_dmg_total = 0i64;
        let mut applied_hor_total = 0i64;

        // 1. Place ALL non-cancelled damage AND horror tokens simultaneously BEFORE defeat checks!
        for (target_id, amount) in damage_legs {
            if *amount <= 0 {
                continue;
            }
            if transfer_marker_world(snap, "damage", *amount, TOKEN_SUPPLY, target_id) {
                self.last_created = true;
                applied_dmg_total += i64::from(*amount);
                applied_dmg_subjs.push(IrVal::Str(target_id.clone()));
                self.trace.push(format!("deal:damagex{amount}->{target_id}"));
                let t_tag = card_code_tag(snap, target_id);
                self.push_log(snap, format!("对 {t_tag} 造成 {amount} 点伤害"));
                if touched_set.insert(target_id.clone()) {
                    touched_order.push(target_id.clone());
                }
            }
        }
        for (target_id, amount) in horror_legs {
            if *amount <= 0 {
                continue;
            }
            if transfer_marker_world(snap, "horror", *amount, TOKEN_SUPPLY, target_id) {
                self.last_created = true;
                applied_hor_total += i64::from(*amount);
                applied_hor_subjs.push(IrVal::Str(target_id.clone()));
                self.trace.push(format!("deal:horrorx{amount}->{target_id}"));
                let t_tag = card_code_tag(snap, target_id);
                self.push_log(snap, format!("对 {t_tag} 造成 {amount} 点恐惧"));
                if touched_set.insert(target_id.clone()) {
                    touched_order.push(target_id.clone());
                }
            }
        }

        // Refresh `step_env` with actually applied (post-cancel) totals/subjects for `AFTER` reactions!
        let applied_union: Vec<IrVal> = touched_order.iter().cloned().map(IrVal::Str).collect();
        self.env
            .step_env
            .insert("damage_subjects".into(), IrVal::List(applied_dmg_subjs));
        self.env
            .step_env
            .insert("horror_subjects".into(), IrVal::List(applied_hor_subjs));
        self.env
            .step_env
            .insert("subjects".into(), IrVal::List(applied_union));
        self.env
            .step_env
            .insert("damage".into(), IrVal::Int(applied_dmg_total));
        self.env
            .step_env
            .insert("horror".into(), IrVal::Int(applied_hor_total));

        // 2. Check defeat thresholds ONCE per affected card after BOTH damage & horror are placed.
        let mut defeated_cards = Vec::new();
        for target_id in &touched_order {
            if let Some(card) = snap.data.board.cards.get(target_id) {
                if let Some(profile) = defs.get(&card.definition_id) {
                    let dmg = snap.token_on_card(target_id, "damage");
                    let hor = snap.token_on_card(target_id, "horror");
                    let hit_h = profile.health > 0
                        && dmg
                            >= effective_health_with_constants(
                                snap,
                                defs,
                                corpus,
                                target_id,
                                profile.health,
                            );
                    let hit_s = profile.sanity > 0
                        && hor
                            >= effective_sanity_with_constants(
                                snap,
                                defs,
                                corpus,
                                target_id,
                                profile.sanity,
                            );
                    if hit_h || hit_s {
                        if card.card_type == CardType::Investigator {
                            snap.data.facts.chronicle.log.push(LogEntry {
                                text: format!(
                                    "{} 被击败（伤害 {dmg} / 恐惧 {hor}）！",
                                    profile.title
                                ),
                                round: snap.data.framework.round,
                            });
                            self.push_flow(
                                snap,
                                defs,
                                corpus,
                                FlowStmt {
                                    flow_id: "seq.investigator.eliminate".into(),
                                    env: BTreeMap::from([
                                        ("investigator".into(), Value::String(target_id.clone())),
                                        ("subject".into(), Value::String(target_id.clone())),
                                        ("reason".into(), Value::String("defeated".into())),
                                    ]),
                                    inserts: Vec::new(),
                                    body: Vec::new(),
                                },
                            );
                        } else {
                            defeated_cards.push(target_id.clone());
                        }
                    }
                }
            }
        }
        // Nest `seq.effect.defeat` for each defeated card
        for cid in defeated_cards {
            let mut env = BTreeMap::new();
            env.insert("subject".into(), Value::String(cid));
            env.insert("cause_source".into(), Value::String(cause_source.into()));
            self.push_flow(
                snap,
                defs,
                corpus,
                FlowStmt {
                    flow_id: "seq.effect.defeat".into(),
                    env,
                    inserts: Vec::new(),
                    body: Vec::new(),
                },
            );
        }
    }

    fn exec_slot_reconcile(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        inv_id: &str,
        entering_card_id: &str,
    ) {
        let blanks = super::constants::build_blank_table(snap, defs, corpus);
        let mut board = crate::slot::build_board_from_snapshot_with_blanks(
            snap,
            defs,
            Some(&blanks),
            inv_id,
            if entering_card_id.is_empty() {
                None
            } else {
                Some(entering_card_id)
            },
        );
        // Honor constant-ability `forbid_leave_play` restrictions (e.g. `01509` Necronomicon with horror >= 1).
        for occ in &mut board.occupiers {
            if occ.can_leave
                && has_active_restriction(snap, defs, corpus, &occ.card_id, "forbid_leave_play", None)
            {
                occ.can_leave = false;
            }
        }
        let ctx = crate::slot::AssignCtx {
            data: &snap.data,
            defs,
            blanks: Some(&blanks),
        };
        let Ok(Some(slot_req)) = crate::slot::offer_slot_discard_choice(&board, &ctx) else {
            return;
        };
        let pool_ids: Vec<String> = slot_req.pool.iter().cloned().collect();
        let default_ids: Vec<String> = slot_req.default_selection.iter().cloned().collect();
        let quantity = if slot_req.min_cover_size == slot_req.max_cover_size {
            QuantitySpec::exact(slot_req.min_cover_size.max(1) as u32)
        } else {
            QuantitySpec::range(
                slot_req.min_cover_size.max(1) as u32,
                Some(slot_req.max_cover_size.max(1) as u32),
            )
        };
        let pi_id = self.alloc_pi_id("slot_exact_cover");
        let mut req = from_entity_ids(
            pi_id,
            inv_id.to_string(),
            "slot_exact_cover",
            "slot_discard",
            snap,
            &pool_ids,
            quantity,
            false,
            false,
            None,
        );
        req.always_prompt = slot_req.requires_prompt;
        if let InteractionPayload::PickEntities {
            default_entity_ids,
            pin_default_on_auto,
            ..
        } = &mut req.payload
        {
            *default_entity_ids = default_ids;
            *pin_default_on_auto = true;
        }
        if mode != AutoChoiceMode::Ask {
            let seed = self.next_auto_seed(snap, mode);
            if let Ok(ans) = auto_answer(&req, mode, seed) {
                let pend = PendingSuspension::SlotDiscard {
                    inv_id: inv_id.to_string(),
                    board,
                    request: req,
                };
                self.apply_pending_answer(snap, defs, corpus, pend, &ans);
                return;
            }
        }
        self.pending = Some(PendingSuspension::SlotDiscard {
            inv_id: inv_id.to_string(),
            board,
            request: req,
        });
    }

    /// Resolve the concrete card ability targeted by `framework:initiation` / `framework:perform`.
    fn resolve_initiated_ability(&self, snap: &Snapshot, corpus: &IrCorpus) -> Option<IrAbility> {
        if let Some(ab_id) = self
            .env
            .step_env
            .get("ability_id")
            .and_then(IrVal::as_str)
            .filter(|s| !s.is_empty())
        {
            if let Some(ab) = corpus.get(ab_id) {
                return Some(ab.clone());
            }
        }
        let cid = self
            .env
            .step_env
            .get("card")
            .or_else(|| self.env.step_env.get("subject"))
            .and_then(IrVal::as_str)
            .unwrap_or(&self.env.source_card_id);
        let kind = self
            .env
            .step_env
            .get("ability_kind")
            .and_then(IrVal::as_str)
            .unwrap_or("");
        if let Some(card) = snap.data.board.cards.get(cid) {
            if let Some(ab) = corpus
                .for_card(&card.definition_id)
                .into_iter()
                .find(|a| kind.is_empty() || a.ability_kind == kind)
            {
                return Some(ab.clone());
            }
            // Hidden keyword grants synthetic `hidden:secret_enter_hand` revelation!
            if kind == "revelation" {
                if let Some(ab) = corpus.get("hidden:secret_enter_hand") {
                    return Some(ab.clone());
                }
            }
        }
        None
    }

    /// Dispatch `primitive: "move_card", slot: "simultaneous"` (`01541` Disc of Itzamna) BEFORE
    /// completing an enemy's entry into `dest_loc`. Returns `true` if a reaction window was opened
    /// and the move was deferred onto `IrFrame::CompleteDeferredMove`.
    #[allow(clippy::too_many_arguments)]
    fn try_queue_move_card_simultaneous(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        mode: AutoChoiceMode,
        card_id: &str,
        dest_loc: &str,
        dest_str: &str,
        index: Option<String>,
    ) -> bool {
        if mode != AutoChoiceMode::Ask {
            return false;
        }
        let candidates = corpus.matching_primitive_hooks("move_card", "simultaneous");
        if candidates.is_empty() {
            return false;
        }
        let blanks = build_blank_table(snap, defs, corpus);
        let mut hook_env = self.env.clone();
        hook_env.step_env.clear();
        hook_env
            .step_env
            .insert("subject".into(), IrVal::Str(card_id.into()));
        hook_env
            .step_env
            .insert("card".into(), IrVal::Str(card_id.into()));
        hook_env
            .step_env
            .insert("destination".into(), IrVal::Str(dest_loc.into()));

        let mut optional: Vec<HookInvocation> = Vec::new();
        for ab in candidates {
            let instances = self.active_instances_for_ability(snap, defs, corpus, ab, "move_card");
            for (src_cid, ctrl_id) in instances {
                if !src_cid.is_empty() && blanks.by_card.get(&src_cid).is_some_and(|m| m.abilities) {
                    continue;
                }
                if self.limit_exhausted(snap, ab, &src_cid) {
                    continue;
                }
                let mut test_env = hook_env.clone();
                test_env.source_card_id = src_cid.clone();
                test_env.controller_id = ctrl_id.clone();
                if eval_expr_with_corpus(snap, defs, Some(corpus), &test_env, &ab.condition).as_bool()
                    && check_ability_validity(snap, defs, corpus, ab, &test_env).is_ok()
                {
                    optional.push(HookInvocation {
                        ability_id: ab.ability_id.clone(),
                        source_card_id: src_cid,
                        controller_id: ctrl_id,
                    });
                }
            }
        }
        if optional.is_empty() {
            return false;
        }
        let env_backup = self.env.clone();
        self.frames.push(IrFrame::RestoreEnv(env_backup));
        self.frames.push(IrFrame::CompleteDeferredMove {
            card_id: card_id.to_string(),
            dest_str: dest_str.to_string(),
            index,
        });
        self.env = hook_env;
        self.open_response_window(snap, mode, "move_card", None, "when", optional);
        true
    }

    /// Dispatch `primitive: "transfer_marker", slot: "after"` hooks (`01148:objective:0`).
    #[allow(clippy::too_many_arguments)]
    fn fire_transfer_marker_after_hooks(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        kind: &str,
        amount: i32,
        from_s: &str,
        to_s: &str,
    ) {
        let candidates = corpus.matching_primitive_hooks("transfer_marker", "after");
        if candidates.is_empty() {
            return;
        }
        let blanks = build_blank_table(snap, defs, corpus);
        let mut hook_env = self.env.clone();
        hook_env.step_env.clear();
        hook_env
            .step_env
            .insert("kind".into(), IrVal::Str(kind.into()));
        hook_env
            .step_env
            .insert("amount".into(), IrVal::Int(i64::from(amount)));
        hook_env
            .step_env
            .insert("from".into(), IrVal::Str(from_s.into()));
        hook_env
            .step_env
            .insert("to".into(), IrVal::Str(to_s.into()));

        let mut to_fire = Vec::new();
        for ab in candidates {
            let instances =
                self.active_instances_for_ability(snap, defs, corpus, ab, "transfer_marker");
            for (src_cid, ctrl_id) in instances {
                if !src_cid.is_empty() && blanks.by_card.get(&src_cid).is_some_and(|m| m.abilities) {
                    continue;
                }
                let mut test_env = hook_env.clone();
                test_env.source_card_id = src_cid.clone();
                test_env.controller_id = ctrl_id.clone();
                if eval_expr_with_corpus(snap, defs, Some(corpus), &test_env, &ab.condition).as_bool() {
                    to_fire.push(HookInvocation {
                        ability_id: ab.ability_id.clone(),
                        source_card_id: src_cid,
                        controller_id: ctrl_id,
                    });
                }
            }
        }
        if to_fire.is_empty() {
            return;
        }
        let env_backup = self.env.clone();
        self.frames.push(IrFrame::RestoreEnv(env_backup));
        self.env = hook_env;
        self.push_forced_hooks(snap, corpus, to_fire);
    }

    /// Dispatch `primitive: "move_card", slot: "after"` hooks (`framework:transit_revelation`,
    /// `framework:auto_engage`, `hunter:arm`, `retaliate:arm`, `alert:arm`, `massive:*`, `aloof:*`).
    fn fire_move_card_after_hooks(
        &mut self,
        snap: &mut Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        card_id: &str,
        origin_rid: &str,
        dest_rid: &str,
    ) {
        let blanks = build_blank_table(snap, defs, corpus);
        let dest_place = snap
            .data
            .board
            .regions
            .get(dest_rid)
            .map(|r| r.place.as_str())
            .unwrap_or("");
        let dest_host = snap
            .data
            .board
            .regions
            .get(dest_rid)
            .map(|r| r.host_card_id.as_str())
            .unwrap_or("");
        let candidates = corpus.matching_primitive_hooks("move_card", "after");
        if candidates.is_empty() {
            return;
        }

        let mut hook_env = self.env.clone();
        hook_env.step_env.clear();
        hook_env
            .step_env
            .insert("subject".into(), IrVal::Str(card_id.into()));
        hook_env
            .step_env
            .insert("card".into(), IrVal::Str(card_id.into()));
        hook_env
            .step_env
            .insert("origin".into(), IrVal::Str(origin_rid.into()));
        hook_env
            .step_env
            .insert("destination".into(), IrVal::Str(dest_rid.into()));

        // Resolve investigator at location when an enemy enters a location (for `framework:auto_engage`)
        let inv_at_dest: Option<String> = if matches!(dest_place, "on" | "location" | "at")
            && !dest_host.is_empty()
        {
            snap.data
                .seats
                .iter()
                .filter(|(_, s)| !s.eliminated && !s.resigned)
                .map(|(id, _)| id.clone())
                .find(|id| resolve_location_of(snap, id).as_deref() == Some(dest_host))
        } else {
            None
        };

        let mut to_fire: Vec<HookInvocation> = Vec::new();
        for ab in candidates {
            // Keyword primitive hooks (`hunter:arm`, `retaliate:arm`, `massive:*`, `aloof:*`, etc.)
            // only bind if `card_id` actually has that effective keyword (respecting `BlankTable`)!
            if ab.ability_kind == "keyword" && ab.card_code.is_none() {
                let kw = ab.ability_id.split(':').next().unwrap_or("");
                let kws = crate::characteristic::effective_keywords(
                    &snap.data,
                    defs,
                    Some(&blanks),
                    card_id,
                );
                if !kws.iter().any(|k| k.eq_ignore_ascii_case(kw)) {
                    continue;
                }
            }
            // Guard `framework:auto_engage`: only fires when an unengaged ready enemy enters a LOCATION
            // containing a living investigator and is NOT suppressed by Aloof or Massive!
            if ab.ability_id == "framework:auto_engage" {
                let is_ready_enemy = snap
                    .data
                    .board
                    .cards
                    .get(card_id)
                    .is_some_and(|c| c.card_type == CardType::Enemy && !c.exhausted);
                let already_eng = snap.data.facts.relations.values().any(|r| {
                    matches!(&r.body, RelationBody::Engagement { enemy_id, .. } if enemy_id == card_id)
                });
                let kws = crate::characteristic::effective_keywords(
                    &snap.data,
                    defs,
                    Some(&blanks),
                    card_id,
                );
                let suppressed = kws.contains("aloof") || kws.contains("massive");
                if !is_ready_enemy || already_eng || suppressed || inv_at_dest.is_none() {
                    continue;
                }
            }
            // Card-specific primitive hooks only match their card_code
            if let Some(code) = &ab.card_code {
                let matches_code = snap
                    .data
                    .board
                    .cards
                    .get(card_id)
                    .is_some_and(|c| &c.definition_id == code);
                if !matches_code {
                    continue;
                }
            }

            let ctrl = if ab.ability_id == "framework:auto_engage" {
                inv_at_dest
                    .clone()
                    .unwrap_or_else(|| snap.data.framework.lead_investigator_id.clone())
            } else if !dest_host.is_empty() && snap.data.seats.contains_key(dest_host) {
                dest_host.to_string()
            } else if !self.env.controller_id.is_empty() {
                self.env.controller_id.clone()
            } else {
                snap.data.framework.lead_investigator_id.clone()
            };

            let mut test_env = hook_env.clone();
            test_env.source_card_id = card_id.into();
            test_env.controller_id = ctrl.clone();
            if eval_expr_with_corpus(snap, defs, Some(corpus), &test_env, &ab.condition).as_bool() {
                to_fire.push(HookInvocation {
                    ability_id: ab.ability_id.clone(),
                    source_card_id: card_id.into(),
                    controller_id: ctrl,
                });
            }
        }

        if to_fire.is_empty() {
            return;
        }
        let env_backup = self.env.clone();
        self.frames.push(IrFrame::RestoreEnv(env_backup));
        self.env = hook_env;
        if let Some(inv_id) = inv_at_dest {
            self.env
                .step_env
                .insert("investigator".into(), IrVal::Str(inv_id));
        }
        self.push_forced_hooks(snap, corpus, to_fire);
    }

    #[allow(clippy::too_many_arguments)]
    fn collect_hooks(
        &self,
        snap: &Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        flow_id: &str,
        step: Option<&str>,
        slot: &str,
        already_fired: &BTreeSet<String>,
    ) -> (Vec<HookInvocation>, Vec<HookInvocation>) {
        let mut forced = Vec::new();
        let mut optional = Vec::new();
        let candidates = corpus.matching_flow_hooks(flow_id, step, slot);

        let blanks = build_blank_table(snap, defs, corpus);
        let chaos_pulled = self
            .env
            .step_env
            .get("_chaos_pulled")
            .is_some_and(IrVal::as_bool);
        let chaos_has_pick_resolve = self
            .env
            .step_env
            .get("pick_resolve")
            .map(IrVal::as_i64)
            .unwrap_or(0)
            > 0;

        for ab in candidates {
            // Split `seq.chaos.reveal` `simultaneous` into pre-pull (`would`, e.g. `01571` Grotesque Statue)
            // vs post-pull (`when`, e.g. `01505` Wendy, `01692` Eucatastrophe)!
            if flow_id == "seq.chaos.reveal" && slot == "simultaneous" {
                let is_would = ab
                    .hook
                    .as_ref()
                    .and_then(|h| h.timing_word.as_deref())
                    == Some("would");
                if chaos_pulled && is_would {
                    continue;
                }
                if !chaos_pulled && (!is_would || chaos_has_pick_resolve) {
                    continue;
                }
            }
            // Player-initiated abilities (`action`, normal `play`, `revelation`, `skill`)
            // are never auto-fired by generic hook collection — they execute only when
            // explicitly initiated (except `play_form == fast_timing`, which enters ResponseWindow).
            let is_optional = matches!(ab.ability_kind.as_str(), "reaction" | "free")
                || ab.play_form.as_deref() == Some("fast_timing");
            let is_forced_hook =
                matches!(ab.ability_kind.as_str(), "forced" | "keyword" | "instruction");
            if !is_optional && !is_forced_hook {
                continue;
            }
            // In dry-run mode (L6/L7 validity checking), optional hooks (reactions/fast_timing)
            // are skipped: prevents infinite recursion and enforces RR (replacement effects like
            // Cover Up cannot make an otherwise invalid base ability legal!).
            if self.dry_run_mode && is_optional {
                continue;
            }
            let instances = self.active_instances_for_ability(snap, defs, corpus, ab, flow_id);
            for (source_card_id, controller_id) in instances {
                // Blanked cards cannot trigger printed abilities (`01568` Mind Wipe, `01603` Stubborn Detective)
                if !source_card_id.is_empty()
                    && ab.card_code.is_some()
                    && blanks.by_card.get(&source_card_id).is_some_and(|m| m.abilities)
                {
                    continue;
                }
                // Hidden cards (`abilities_bearer_only`) restrict abilities strictly to bearer
                if !source_card_id.is_empty()
                    && has_active_restriction(
                        snap,
                        defs,
                        corpus,
                        &source_card_id,
                        "abilities_bearer_only",
                        None,
                    )
                    && card_bearer_host(snap, &source_card_id) != controller_id
                {
                    continue;
                }
                let key = format!("{}:{source_card_id}", ab.ability_id);
                if already_fired.contains(&key) {
                    continue;
                }
                if self.limit_exhausted(snap, ab, &source_card_id) {
                    continue;
                }
                let mut test_env = self.env.clone();
                test_env.source_card_id = source_card_id.clone();
                test_env.controller_id = controller_id.clone();
                // For keyword phase hooks (`hunter:move`, `massive:phase_attacks`), bind `step.subject`
                // to the keyword-bearing card when `step_env` has no explicit subject!
                if ab.ability_kind == "keyword"
                    && !source_card_id.is_empty()
                    && !test_env.step_env.contains_key("subject")
                {
                    test_env
                        .step_env
                        .insert("subject".into(), IrVal::Str(source_card_id.clone()));
                }
                let host = card_bearer_host(snap, &source_card_id);
                if !host.is_empty() {
                    test_env.triggerer_id = host;
                }
                // In simultaneous Damage+Horror bundles (`seq.effect.deal`), disambiguate `step.subjects`
                // per affliction when a hook checks strictly `step.damage` (e.g. `01521` Guard Dog)
                // or strictly `step.horror` (e.g. `01504` Agnes Baker, `01599`) so taking only horror
                // on Guard Dog never false-triggers a damage-only reaction!
                if flow_id == "seq.effect.deal" {
                    let checks_dmg = expr_mentions_step_key(&ab.condition, "damage");
                    let checks_hor = expr_mentions_step_key(&ab.condition, "horror");
                    if checks_dmg && !checks_hor {
                        if let Some(ds) = test_env.step_env.get("damage_subjects").cloned() {
                            test_env.step_env.insert("subjects".into(), ds);
                        }
                    } else if checks_hor && !checks_dmg {
                        if let Some(hs) = test_env.step_env.get("horror_subjects").cloned() {
                            test_env.step_env.insert("subjects".into(), hs);
                        }
                    }
                }
                if eval_expr_with_corpus(snap, defs, Some(corpus), &test_env, &ab.condition)
                    .as_bool()
                {
                    // Universal L6 (costs payable) + L7 (effect potential to change game state) validity gate
                    // for ALL optional player-initiated reactions / free triggers / fast_timing events!
                    if is_optional
                        && check_ability_validity(snap, defs, corpus, ab, &test_env).is_err()
                    {
                        continue;
                    }
                    let inv = HookInvocation {
                        ability_id: ab.ability_id.clone(),
                        source_card_id,
                        controller_id,
                    };
                    if is_optional {
                        optional.push(inv);
                    } else {
                        forced.push(inv);
                    }
                }
            }
        }
        (forced, optional)
    }

    fn active_instances_for_ability(
        &self,
        snap: &Snapshot,
        defs: &DefinitionTable,
        corpus: &IrCorpus,
        ab: &IrAbility,
        flow_id: &str,
    ) -> Vec<(String, String)> {
        let blanks = build_blank_table(snap, defs, corpus);
        // Keyword templates in `fp-keyword-ir.json` (`card_code: None`, `ability_kind: "keyword"`)
        // only bind to cards that ACTUALLY possess that effective keyword (respecting `BlankTable`) AND are in scope!
        if ab.card_code.is_none() && ab.ability_kind == "keyword" {
            let kw_name = ab.ability_id.split(':').next().unwrap_or("");
            let mut out = Vec::new();
            // Draw/Spawn/Defeat/SkillTest-Attack keyword hooks bind strictly to the subject/enemy card
            if matches!(
                flow_id,
                "seq.draw" | "seq.encounter.spawn" | "seq.effect.defeat" | "seq.skill_test" | "seq.enemy.attack"
            ) {
                let target_cid = self
                    .env
                    .step_env
                    .get("enemy")
                    .or_else(|| self.env.step_env.get("subject"))
                    .or_else(|| self.env.step_env.get("card"))
                    .and_then(IrVal::as_str)
                    .unwrap_or("");
                if !target_cid.is_empty() {
                    // For in-play combat keyword hooks (`retaliate:attack`, `alert:attack`, `elusive:flee`),
                    // defeated/discarded enemies cannot trigger!
                    let in_play_required =
                        matches!(flow_id, "seq.skill_test" | "seq.enemy.attack");
                    if !in_play_required || is_card_active_in_play(snap, defs, target_cid) {
                        let kws = crate::characteristic::effective_keywords(
                            &snap.data,
                            defs,
                            Some(&blanks),
                            target_cid,
                        );
                        if kws.iter().any(|k| k.eq_ignore_ascii_case(kw_name)) {
                            let ctrl = snap
                                .data
                                .board
                                .cards
                                .get(target_cid)
                                .map(|c| c.controller_id.clone())
                                .filter(|s| !s.is_empty())
                                .unwrap_or_else(|| {
                                    snap.data.framework.lead_investigator_id.clone()
                                });
                            out.push((target_cid.to_string(), ctrl));
                        }
                    }
                }
                return out;
            }
            // Phase keyword hooks (`hunter:move`, `massive:phase_attacks`) bind only to IN-PLAY cards!
            for (cid, card) in &snap.data.board.cards {
                if !is_card_active_in_play(snap, defs, cid) {
                    continue;
                }
                let kws = crate::characteristic::effective_keywords(
                    &snap.data,
                    defs,
                    Some(&blanks),
                    cid,
                );
                if kws.iter().any(|k| k.eq_ignore_ascii_case(kw_name)) {
                    let ctrl = if !card.controller_id.is_empty() {
                        card.controller_id.clone()
                    } else {
                        snap.data.framework.lead_investigator_id.clone()
                    };
                    out.push((cid.clone(), ctrl));
                }
            }
            return out;
        }

        let Some(code) = &ab.card_code else {
            // Framework / campaign / scenario rule: always active with synthetic source
            let ctrl = if !self.env.controller_id.is_empty() {
                self.env.controller_id.clone()
            } else {
                snap.data.framework.lead_investigator_id.clone()
            };
            return vec![(String::new(), ctrl)];
        };

        let mut out = Vec::new();
        for (cid, card) in &snap.data.board.cards {
            if &card.definition_id != code {
                continue;
            }
            let zone = card_zone_of(snap, cid).unwrap_or("");
            let active = if ab.play_form.as_deref() == Some("fast_timing") {
                zone == "hand"
            } else if let Some(az) = &ab.active_zone {
                zone_matches(zone, az)
            } else {
                is_card_active_in_play(snap, defs, cid)
                    || self
                        .env
                        .step_env
                        .get("subject")
                        .and_then(IrVal::as_str)
                        == Some(cid.as_str())
            };
            if active {
                let ctrl = if !card.controller_id.is_empty() {
                    card.controller_id.clone()
                } else {
                    snap.data.framework.lead_investigator_id.clone()
                };
                out.push((cid.clone(), ctrl));
            }
        }
        out
    }

    fn limit_exhausted(&self, snap: &Snapshot, ab: &IrAbility, source_card_id: &str) -> bool {
        let Some((max_uses, period, is_group)) = ab.limit.max_uses_and_period() else {
            return false;
        };
        let key = if is_group {
            format!("limit:{}:{period}", ab.ability_id)
        } else {
            format!("limit:{}:{source_card_id}:{period}", ab.ability_id)
        };
        let used_mem = self.used_limits.get(&key).copied().unwrap_or(0);
        let used_snap = snap
            .data
            .limits
            .counters
            .get(&key)
            .map(|c| c.used)
            .unwrap_or(0)
            .max(0) as u32;
        used_mem.max(used_snap) >= max_uses
    }

    fn record_limit_use(&mut self, snap: &mut Snapshot, ab: &IrAbility, source_card_id: &str) {
        let Some((cap, period, is_group)) = ab.limit.max_uses_and_period() else {
            return;
        };
        let key = if is_group {
            format!("limit:{}:{period}", ab.ability_id)
        } else {
            format!("limit:{}:{source_card_id}:{period}", ab.ability_id)
        };
        *self.used_limits.entry(key.clone()).or_insert(0) += 1;
        let entry = snap
            .data
            .limits
            .counters
            .entry(key.clone())
            .or_insert_with(|| crate::world::LimitCounter {
                limit_key: key,
                spec_id: ab.ability_id.clone(),
                period: period.into(),
                cap: cap as i32,
                ..crate::world::LimitCounter::default()
            });
        entry.used += 1;
    }

    fn push_forced_hooks(
        &mut self,
        _snap: &mut Snapshot,
        _corpus: &IrCorpus,
        hooks: Vec<HookInvocation>,
    ) {
        // Push in reverse order so first hook executes first with clean hook-scoped context
        for inv in hooks.into_iter().rev() {
            self.frames.push(IrFrame::EnterHook(inv));
        }
    }

    fn open_response_window(
        &mut self,
        snap: &mut Snapshot,
        mode: AutoChoiceMode,
        flow_id: &str,
        step: Option<&str>,
        slot: &str,
        hooks: Vec<HookInvocation>,
    ) {
        let timing_label = match step {
            Some(s) => format!("{slot}_{flow_id}_{s}"),
            None => format!("{slot}_{flow_id}"),
        };
        let decider = hooks
            .first()
            .map(|h| h.controller_id.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| snap.data.framework.lead_investigator_id.clone());
        let mut map = BTreeMap::new();
        let mut entries = Vec::new();
        for (i, h) in hooks.into_iter().enumerate() {
            let eid = format!("resp_{i}_{}", h.ability_id);
            entries.push(WindowEntryDto {
                entry_id: eid.clone(),
                card_id: h.source_card_id.clone(),
                ability_id: h.ability_id.clone(),
                kind: "reaction".into(),
                label: h.ability_id.clone(),
                action_cost: 0,
                resource_cost: 0,
                enabled: true,
                disabled_reason: String::new(),
            });
            map.insert(eid, h);
        }
        let pi_id = self.alloc_pi_id("response_window");
        let req = InteractionRequest {
            interaction_id: pi_id,
            decider_id: decider,
            prompt: format!("response_window:{timing_label}"),
            bind_key: String::new(),
            deadline_ms: Some(15_000),
            always_prompt: false,
            payload: InteractionPayload::ResponseWindow {
                window_id: format!("rw:{timing_label}"),
                timing_label,
                entries,
                can_pass: true,
            },
        };
        if mode != AutoChoiceMode::Ask {
            // Auto-pass in non-Ask mode (matches `pi-catalog.md` conservative default)
            return;
        }
        self.pending = Some(PendingSuspension::ResponseWindow {
            request: req,
            entries: map,
        });
    }
}

/// Build an authoritative Investigation-phase [`InteractionPayload::PlayerWindow`] from
/// live world state + `IrCorpus` (basic actions + playable hand cards + in-play `[action]`/`[free]`).
pub fn build_action_window(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    investigator_id: &str,
    interaction_id: impl Into<String>,
) -> InteractionRequest {
    let actions_left = snap
        .data
        .seats
        .get(investigator_id)
        .map(|s| s.actions_remaining)
        .unwrap_or(0);
    let has_action = actions_left > 0;
    let move_cost: u32 =
        1 + constant_first_action_extra_cost(snap, defs, corpus, investigator_id, "move").0;
    let fight_cost: u32 =
        1 + constant_first_action_extra_cost(snap, defs, corpus, investigator_id, "fight").0;
    let evade_cost: u32 =
        1 + constant_first_action_extra_cost(snap, defs, corpus, investigator_id, "evade").0;
    let can_move_action = actions_left >= move_cost as i32;
    let can_fight_action = actions_left >= fight_cost as i32;
    let can_evade_action = actions_left >= evade_cost as i32;
    let forbid_play = has_constant_restriction(
        snap,
        defs,
        corpus,
        investigator_id,
        "forbid_play_asset_or_event",
    );
    let cur_loc = resolve_location_of(snap, investigator_id);
    let mut entries = Vec::new();

    // 1. Basic actions
    if let Some(loc_id) = &cur_loc {
        let inv_blocked =
            has_constant_restriction(snap, defs, corpus, loc_id, "forbid_investigate");
        entries.push(WindowEntryDto {
            entry_id: format!("basic:investigate:{loc_id}"),
            card_id: loc_id.clone(),
            ability_id: "action:investigate".into(),
            kind: "basic_action".into(),
            label: format!("Investigate ({loc_id})"),
            action_cost: 1,
            resource_cost: 0,
            enabled: has_action && !inv_blocked,
            disabled_reason: if inv_blocked {
                "forbid_investigate".into()
            } else if has_action {
                String::new()
            } else {
                "no_actions_remaining".into()
            },
        });
        let eff_conns = effective_location_connections(snap, defs, corpus, loc_id);
        if eff_conns.is_empty() {
            entries.push(WindowEntryDto {
                entry_id: "basic:move:none".into(),
                card_id: loc_id.clone(),
                ability_id: "action:move_blocked".into(),
                kind: "basic_action".into(),
                label: "Move (no connected locations)".into(),
                action_cost: move_cost,
                resource_cost: 0,
                enabled: false,
                disabled_reason: "no_connected_locations".into(),
            });
        } else {
            for dest in &eff_conns {
                let move_blocked =
                    has_constant_restriction(snap, defs, corpus, dest, "forbid_move_into");
                entries.push(WindowEntryDto {
                    entry_id: format!("basic:move:{dest}"),
                    card_id: dest.clone(),
                    ability_id: "action:move".into(),
                    kind: "basic_action".into(),
                    label: format!("Move to {dest}"),
                    action_cost: move_cost,
                    resource_cost: 0,
                    enabled: can_move_action && !move_blocked,
                    disabled_reason: if move_blocked {
                        "forbid_move_into".into()
                    } else if can_move_action {
                        String::new()
                    } else {
                        "no_actions_remaining".into()
                    },
                });
            }
        }
        // Basic Fight / Evade / Engage for enemies at current location
        for (cid, card) in &snap.data.board.cards {
            if card.card_type != CardType::Enemy
                || resolve_location_of(snap, cid).as_deref() != Some(loc_id.as_str())
            {
                continue;
            }
            let engaged = snap.is_engaged_with(cid, investigator_id);
            let kws = crate::characteristic::effective_keywords(&snap.data, defs, None, cid);
            let aloof_blocked = kws.contains("aloof") && !engaged;
            let is_massive = kws.contains("massive");
            entries.push(WindowEntryDto {
                entry_id: format!("basic:fight:{cid}"),
                card_id: cid.clone(),
                ability_id: "action:fight".into(),
                kind: "basic_action".into(),
                label: format!("Fight ({cid})"),
                action_cost: fight_cost,
                resource_cost: 0,
                enabled: can_fight_action && !aloof_blocked,
                disabled_reason: if aloof_blocked {
                    "forbid_attack_unengaged".into()
                } else if can_fight_action {
                    String::new()
                } else {
                    "no_actions_remaining".into()
                },
            });
            if (engaged || is_massive) && !card.exhausted {
                entries.push(WindowEntryDto {
                    entry_id: format!("basic:evade:{cid}"),
                    card_id: cid.clone(),
                    ability_id: "action:evade".into(),
                    kind: "basic_action".into(),
                    label: format!("Evade ({cid})"),
                    action_cost: evade_cost,
                    resource_cost: 0,
                    enabled: can_evade_action,
                    disabled_reason: if can_evade_action {
                        String::new()
                    } else {
                        "no_actions_remaining".into()
                    },
                });
            } else if !engaged && !is_massive {
                entries.push(WindowEntryDto {
                    entry_id: format!("basic:engage:{cid}"),
                    card_id: cid.clone(),
                    ability_id: "action:engage".into(),
                    kind: "basic_action".into(),
                    label: format!("Engage ({cid})"),
                    action_cost: 1,
                    resource_cost: 0,
                    enabled: has_action,
                    disabled_reason: if has_action {
                        String::new()
                    } else {
                        "no_actions_remaining".into()
                    },
                });
            }
        }
    }
    // Free Act advancement when living investigators hold enough clues (from PrintedProfile::clue_threshold)
    let cur_act_id = snap.data.framework.current_act_id.clone();
    let cur_act_code = snap
        .data
        .board
        .cards
        .get(&cur_act_id)
        .map(|c| c.definition_id.as_str())
        .unwrap_or("");
    if let Some(need_clues) = defs.get(cur_act_code).and_then(|p| p.clue_threshold) {
        let total_clues: i32 = snap
            .data
            .seats
            .iter()
            .filter(|(_, s)| !s.eliminated && !s.resigned)
            .map(|(id, _)| snap.token_on_card(id, "clue"))
            .sum();
        if total_clues >= need_clues {
            entries.push(WindowEntryDto {
                entry_id: format!("advance:{cur_act_id}"),
                card_id: cur_act_id,
                ability_id: format!("action:advance_{cur_act_code}"),
                kind: "free".into(),
                label: format!("Advance Act (spend {need_clues} clues)"),
                action_cost: 0,
                resource_cost: 0,
                enabled: true,
                disabled_reason: String::new(),
            });
        }
    }
    entries.push(WindowEntryDto {
        entry_id: "basic:draw".into(),
        card_id: String::new(),
        ability_id: "action:draw".into(),
        kind: "basic_action".into(),
        label: "Draw 1 card".into(),
        action_cost: 1,
        resource_cost: 0,
        enabled: has_action,
        disabled_reason: if has_action {
            String::new()
        } else {
            "no_actions_remaining".into()
        },
    });
    entries.push(WindowEntryDto {
        entry_id: "basic:resource".into(),
        card_id: String::new(),
        ability_id: "action:gain_resource".into(),
        kind: "basic_action".into(),
        label: "Gain 1 resource".into(),
        action_cost: 1,
        resource_cost: 0,
        enabled: has_action,
        disabled_reason: if has_action {
            String::new()
        } else {
            "no_actions_remaining".into()
        },
    });
    // Voluntary forfeit of remaining actions to end turn (AHC LCG Investigation 2.2.1 -> 2.2.2).
    // Only emitted while `actions_left > 0` so an empty 0-action window still auto-passes cleanly.
    if has_action {
        entries.push(WindowEntryDto {
            entry_id: "basic:end_turn".into(),
            card_id: String::new(),
            ability_id: "action:end_turn".into(),
            kind: "basic_action".into(),
            label: format!("Forfeit {actions_left} action(s) & End Turn"),
            action_cost: actions_left as u32,
            resource_cost: 0,
            enabled: true,
            disabled_reason: String::new(),
        });
    }

    // 2. Playable hand cards + discard-top cards unlocked by `constant` `rule: play_path`
    //    (evaluates unified Branch + Override path composition via `crate::initiation`!)
    let cur_resources: i32 = snap
        .region_for_place(investigator_id, "resource_pool")
        .or_else(|| {
            snap.data
                .board
                .regions
                .values()
                .find(|r| r.place == "resource_pool" && r.host_card_id == investigator_id)
        })
        .and_then(|r| r.token_stacks.get("resource").copied())
        .unwrap_or(0);
    let is_controller_turn = snap.data.framework.active_investigator_id.is_empty()
        || snap.data.framework.active_investigator_id == investigator_id;
    let mut play_candidates: Vec<(String, bool)> = snap
        .region_for_place(investigator_id, "hand")
        .map(|h| h.card_ids.iter().map(|id| (id.clone(), false)).collect())
        .unwrap_or_default();
    for (disc_cid, _) in
        super::constants::discard_top_playable_cards(snap, defs, corpus, investigator_id)
    {
        if !play_candidates.iter().any(|(id, _)| id == &disc_cid) {
            play_candidates.push((disc_cid, true));
        }
    }
    for (cid, from_discard) in play_candidates {
        let Some(card) = snap.data.board.cards.get(&cid) else {
            continue;
        };
        let zone_tag = if from_discard { " [弃牌顶]" } else { "" };
        if card.card_type == CardType::Asset {
            let printed_fast = defs.get(&card.definition_id).is_some_and(|p| {
                p.keywords.iter().any(|k| k.eq_ignore_ascii_case("fast"))
            });
            let base_path = crate::initiation::default_play_path(&cid, printed_fast);
            let (legal, disp_res, disp_act, fail_reason) =
                super::constants::evaluate_card_play_paths(
                    snap,
                    defs,
                    corpus,
                    investigator_id,
                    &cid,
                    base_path,
                    cur_resources,
                    actions_left,
                    is_controller_turn,
                );
            let can_play = !forbid_play && !legal.is_empty();
            entries.push(WindowEntryDto {
                entry_id: format!("play_asset:{cid}"),
                card_id: cid.clone(),
                ability_id: format!("play_asset:{}", card.definition_id),
                kind: "play".into(),
                label: format!("Play Asset {} ({cid}){zone_tag}", card.definition_id),
                action_cost: disp_act,
                resource_cost: disp_res,
                enabled: can_play,
                disabled_reason: if forbid_play {
                    "forbid_play_asset_or_event".into()
                } else if !can_play {
                    fail_reason
                } else {
                    String::new()
                },
            });
            continue;
        }
        for ab in corpus.for_card(&card.definition_id) {
            if ab.ability_kind != "play" || ab.play_form.as_deref() == Some("fast_timing") {
                continue;
            }
            let is_fast = ab.play_form.as_deref() == Some("fast_window");
            let env = IrEnv {
                source_card_id: cid.clone(),
                controller_id: investigator_id.into(),
                triggerer_id: investigator_id.into(),
                performing_id: investigator_id.into(),
                ..IrEnv::default()
            };
            let cond_ok = eval_expr_with_corpus(snap, defs, Some(corpus), &env, &ab.condition).as_bool();
            let base_path = crate::initiation::default_play_path(&cid, is_fast);
            let (legal, disp_res, disp_act, fail_reason) =
                super::constants::evaluate_card_play_paths(
                    snap,
                    defs,
                    corpus,
                    investigator_id,
                    &cid,
                    base_path,
                    cur_resources,
                    actions_left,
                    is_controller_turn,
                );
            let validity = if !forbid_play && cond_ok && !legal.is_empty() {
                check_ability_validity(snap, defs, corpus, ab, &env)
            } else {
                Ok(())
            };
            let can_play = !forbid_play && cond_ok && !legal.is_empty() && validity.is_ok();
            entries.push(WindowEntryDto {
                entry_id: format!("play:{cid}:{}", ab.ability_id),
                card_id: cid.clone(),
                ability_id: ab.ability_id.clone(),
                kind: "play".into(),
                label: format!("Play {} ({cid}){zone_tag}", card.definition_id),
                action_cost: disp_act,
                resource_cost: disp_res,
                enabled: can_play,
                disabled_reason: if forbid_play {
                    "forbid_play_asset_or_event".into()
                } else if !cond_ok {
                    "condition_not_met".into()
                } else if legal.is_empty() {
                    fail_reason
                } else if let Err(reason) = validity {
                    reason.into()
                } else {
                    String::new()
                },
            });
        }
    }

    // 3. In-play controlled cards & current location `[action]` / `[free]` abilities
    let blanks = build_blank_table(snap, defs, corpus);
    let (_, restricted_bonus_traits) =
        eval_constant_additional_actions(snap, defs, corpus, investigator_id);
    for (cid, card) in &snap.data.board.cards {
        if blanks.by_card.get(cid).is_some_and(|m| m.abilities) {
            continue;
        }
        let in_play_controlled = card.controller_id == investigator_id
            && card_zone_of(snap, cid).is_some_and(|z| zone_matches(z, "play"));
        let is_cur_loc = cur_loc.as_deref() == Some(cid.as_str());
        if !in_play_controlled && !is_cur_loc {
            continue;
        }
        if has_active_restriction(snap, defs, corpus, cid, "abilities_bearer_only", None)
            && card_bearer_host(snap, cid) != investigator_id
        {
            continue;
        }
        let card_traits =
            crate::characteristic::effective_traits(&snap.data, defs, Some(&blanks), cid);
        let has_unused_trait_bonus = restricted_bonus_traits.iter().any(|tr| {
            let cap = restricted_bonus_traits
                .iter()
                .filter(|x| x.eq_ignore_ascii_case(tr))
                .count() as i32;
            let key = format!("bonus_trait_action:{investigator_id}:{}", tr.to_ascii_lowercase());
            let used = snap
                .data
                .limits
                .counters
                .get(&key)
                .map(|c| c.used)
                .unwrap_or(0);
            used < cap && card_traits.iter().any(|ct| ct.eq_ignore_ascii_case(tr))
        });
        for ab in corpus.for_card(&card.definition_id) {
            if !matches!(ab.ability_kind.as_str(), "action" | "free") {
                continue;
            }
            let is_free = ab.ability_kind == "free";
            let extra_cost = if is_free {
                0
            } else if let Some(at) = ab.action_type.as_deref() {
                constant_first_action_extra_cost(snap, defs, corpus, investigator_id, at).0
            } else {
                0
            };
            let act_cost = if is_free || (has_unused_trait_bonus && extra_cost == 0) {
                0
            } else {
                1 + extra_cost
            };
            let limit_hit = limit_exhausted_in_snap(snap, ab, cid);
            let env = IrEnv {
                source_card_id: cid.clone(),
                controller_id: investigator_id.into(),
                triggerer_id: investigator_id.into(),
                performing_id: investigator_id.into(),
                ..IrEnv::default()
            };
            let cond_ok = eval_expr_with_corpus(snap, defs, Some(corpus), &env, &ab.condition).as_bool();
            let act_ok = is_free || actions_left >= act_cost as i32;
            // Universal L6 (costs payable) + L7 (effect potential to change game state) validity gate!
            let validity = if cond_ok && !limit_hit {
                check_ability_validity(snap, defs, corpus, ab, &env)
            } else {
                Ok(())
            };
            let enabled = !limit_hit && cond_ok && act_ok && validity.is_ok();
            entries.push(WindowEntryDto {
                entry_id: format!("activate:{cid}:{}", ab.ability_id),
                card_id: cid.clone(),
                ability_id: ab.ability_id.clone(),
                kind: ab.ability_kind.clone(),
                label: format!("{} ({cid})", ab.ability_id),
                action_cost: act_cost,
                resource_cost: 0,
                enabled,
                disabled_reason: if limit_hit {
                    "limit_reached".into()
                } else if !act_ok {
                    "no_actions_remaining".into()
                } else if !cond_ok {
                    "condition_not_met".into()
                } else if let Err(reason) = validity {
                    reason.into()
                } else {
                    String::new()
                },
            });
        }
    }

    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: investigator_id.into(),
        prompt: "investigation_action_window".into(),
        bind_key: "chosen_action".into(),
        deadline_ms: None,
        always_prompt: false,
        payload: InteractionPayload::PlayerWindow {
            window_id: format!("pw_action:{investigator_id}"),
            window_kind: "investigation_action".into(),
            entries,
            can_pass: true,
        },
    }
}

/// Universal Arkham Horror LCG ability initiation validity checker (RR "Initiating Abilities"):
/// - **L6 (Costs Payable)**: verifies fast-timing resource/play-restriction affordability and dry-runs
///   `ab.costs` on a cloned snapshot to confirm every cost (ammo, supply, resource, exhaust, discard) is payable.
/// - **L7 (Effect Potential to Change Game State)**: ignoring costs, dry-runs `ab.effects` existentially
///   across legal choices (`PickOption` / `PickEntities`) on a cloned snapshot; returns `Err("effect_no_change")`
///   if no legal resolution path can mutate game state (e.g. Roland `01501:reaction:0`, `Evidence!`,
///   `Working a Hunch` at a 0-clue location, `First Aid` with 0 damage/horror, `Beat Cop` with 0 enemies,
///   `Cover Up` with 0 clues, `Physical Training` outside a skill test).
pub fn check_ability_validity(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    ab: &IrAbility,
    env: &IrEnv,
) -> Result<(), &'static str> {
    // ---- L6a: Fast-timing event play restrictions & resource affordability ----
    if ab.play_form.as_deref() == Some("fast_timing") && !env.source_card_id.is_empty() {
        let inv_id = &env.controller_id;
        if has_constant_restriction(snap, defs, corpus, inv_id, "forbid_play_asset_or_event") {
            return Err("forbid_play_asset_or_event");
        }
        let cur_resources = snap
            .region_for_place(inv_id, "resource_pool")
            .or_else(|| {
                snap.data
                    .board
                    .regions
                    .values()
                    .find(|r| r.place == "resource_pool" && r.host_card_id == *inv_id)
            })
            .and_then(|r| r.token_stacks.get("resource").copied())
            .unwrap_or(0);
        let actions_left = snap
            .data
            .seats
            .get(inv_id)
            .map(|s| s.actions_remaining)
            .unwrap_or(0);
        let is_controller_turn = snap.data.framework.active_investigator_id.is_empty()
            || snap.data.framework.active_investigator_id == *inv_id;
        let base = crate::initiation::default_play_path(&env.source_card_id, true);
        let (legal, _, _, _) = super::constants::evaluate_card_play_paths(
            snap,
            defs,
            corpus,
            inv_id,
            &env.source_card_id,
            base,
            cur_resources,
            actions_left,
            is_controller_turn,
        );
        if legal.is_empty() {
            return Err("not_enough_resources");
        }
    }

    // ---- L6b: Explicit ability costs dry-run (ammo, supplies, exhaust, discard, resources) ----
    if !ab.costs.is_empty() {
        let mut cost_snap = snap.clone();
        let gen_before = cost_snap.gen;
        let mut cost_exec = IrExecState::for_dry_run(ab.costs.clone(), env.clone(), true);
        let _ = cost_exec.drive(&mut cost_snap, defs, corpus, AutoChoiceMode::RegistrationOrder);
        if cost_exec.dry_run_aborted || (cost_snap.gen == gen_before && !cost_exec.last_created) {
            return Err("cannot_pay_cost");
        }
    }

    // ---- L7: Effect potential-to-change-game-state existential dry-run (ignoring costs!) ----
    if ab.effects.is_empty() {
        return Err("effect_no_change");
    }
    const MAX_BRANCHES: usize = 8;
    let base_gen = snap.gen;
    let mut queue: VecDeque<(Snapshot, IrExecState)> = VecDeque::new();
    queue.push_back((
        snap.clone(),
        IrExecState::for_dry_run(ab.effects.clone(), env.clone(), false),
    ));
    let mut explored = 0usize;

    while let Some((mut sim_snap, mut exec)) = queue.pop_front() {
        if explored >= MAX_BRANCHES {
            break;
        }
        explored += 1;
        match exec.drive(&mut sim_snap, defs, corpus, AutoChoiceMode::Ask) {
            IrRunOutcome::Done { .. } => {
                if !exec.dry_run_aborted && (exec.dry_run_changed || sim_snap.gen != base_gen) {
                    return Ok(());
                }
            }
            IrRunOutcome::NeedInteraction { interaction, .. } => {
                let mut candidate_answers: Vec<InteractionAnswer> = Vec::new();
                match &interaction.payload {
                    InteractionPayload::PickOption { options, .. } => {
                        for opt in options.iter().filter(|o| o.enabled).take(4) {
                            candidate_answers.push(InteractionAnswer {
                                interaction_id: interaction.interaction_id.clone(),
                                payload: InteractionAnswerPayload::PickedOption {
                                    option_id: Some(opt.option_id.clone()),
                                },
                            });
                        }
                    }
                    InteractionPayload::PickEntities {
                        candidates,
                        quantity,
                        ..
                    } => {
                        if quantity.min_bound() <= 1
                            && quantity.max_bound().map_or(true, |m| m >= 1)
                        {
                            for c in candidates.iter().take(4) {
                                candidate_answers.push(InteractionAnswer {
                                    interaction_id: interaction.interaction_id.clone(),
                                    payload: InteractionAnswerPayload::PickedEntities {
                                        entity_ids: vec![c.entity_id.clone()],
                                    },
                                });
                            }
                        } else if let Ok(ans) =
                            auto_answer(&interaction, AutoChoiceMode::RegistrationOrder, 1)
                        {
                            candidate_answers.push(ans);
                        }
                    }
                    _ => {
                        if let Ok(ans) =
                            auto_answer(&interaction, AutoChoiceMode::RegistrationOrder, 1)
                        {
                            candidate_answers.push(ans);
                        }
                    }
                }
                for ans in candidate_answers {
                    let mut b_snap = sim_snap.clone();
                    let mut b_exec = exec.clone();
                    if let Ok(out) = b_exec.submit_answer(
                        &mut b_snap,
                        defs,
                        corpus,
                        AutoChoiceMode::Ask,
                        &ans,
                    ) {
                        match out {
                            IrRunOutcome::Done { .. } => {
                                if !b_exec.dry_run_aborted
                                    && (b_exec.dry_run_changed || b_snap.gen != base_gen)
                                {
                                    return Ok(());
                                }
                            }
                            IrRunOutcome::NeedInteraction { .. } => {
                                if queue.len() < MAX_BRANCHES {
                                    queue.push_back((b_snap, b_exec));
                                }
                            }
                            IrRunOutcome::Halt { .. } => {}
                        }
                    }
                }
            }
            IrRunOutcome::Halt { .. } => {}
        }
    }

    Err("effect_no_change")
}

// ============================================================================
// World Mutation Helpers (All mutations route through `commit` or clean Board helpers)
// ============================================================================

fn card_region_id_of(snap: &Snapshot, card_id: &str) -> Option<String> {
    snap.data
        .board
        .regions
        .iter()
        .find(|(_, r)| r.card_ids.iter().any(|c| c == card_id))
        .map(|(rid, _)| rid.clone())
}

fn ensure_global_region(snap: &mut Snapshot, place: &str) -> String {
    if let Some((rid, _)) = snap
        .data
        .board
        .regions
        .iter()
        .find(|(_, r)| r.place == place && r.host_card_id.is_empty() && r.host_player_id.is_empty())
    {
        return rid.clone();
    }
    let rid = format!("region_{place}");
    snap.data.board.regions.entry(rid.clone()).or_insert_with(|| Region {
        id: rid.clone(),
        shape: RegionShape::Flat,
        place: place.into(),
        ..Region::default()
    });
    rid
}

fn ensure_host_region(snap: &mut Snapshot, host_card_id: &str, place: &str) -> String {
    if let Some((rid, _)) = snap
        .data
        .board
        .regions
        .iter()
        .find(|(_, r)| r.host_card_id == host_card_id && r.place == place)
    {
        return rid.clone();
    }
    let rid = format!("{place}_{host_card_id}");
    snap.data.board.regions.entry(rid.clone()).or_insert_with(|| Region {
        id: rid.clone(),
        shape: RegionShape::Flat,
        host_card_id: host_card_id.into(),
        place: place.into(),
        ..Region::default()
    });
    rid
}

fn ensure_token_region(snap: &mut Snapshot, entity_id: &str, token_kind: &str) -> String {
    if entity_id == TOKEN_SUPPLY {
        return TOKEN_SUPPLY.into();
    }
    if token_kind == "resource" {
        let owner = snap
            .data
            .board
            .cards
            .get(entity_id)
            .map(|c| c.owner_id.clone())
            .unwrap_or_default();
        if let Some((rid, _)) = snap.data.board.regions.iter().find(|(_, r)| {
            r.place == "resource_pool"
                && (r.host_card_id == entity_id
                    || r.host_player_id == entity_id
                    || (!owner.is_empty() && r.host_player_id == owner))
        }) {
            return rid.clone();
        }
        return ensure_host_region(snap, entity_id, "resource_pool");
    }
    ensure_host_region(snap, entity_id, "tokens")
}

fn move_card_to_location(snap: &mut Snapshot, card_id: &str, loc_id: &str) -> bool {
    let to_region = ensure_host_region(snap, loc_id, "on");
    move_card_to_region_id(snap, card_id, &to_region)
}

fn move_card_to_target(snap: &mut Snapshot, card_id: &str, to_target: &str) -> bool {
    move_card_to_target_resolved(snap, card_id, to_target).is_some()
}

fn move_card_to_target_resolved(
    snap: &mut Snapshot,
    card_id: &str,
    to_target: &str,
) -> Option<String> {
    move_card_to_target_resolved_indexed(snap, card_id, to_target, None)
}

fn move_card_to_target_resolved_indexed(
    snap: &mut Snapshot,
    card_id: &str,
    to_target: &str,
    index: Option<&str>,
) -> Option<String> {
    if to_target.is_empty() || !snap.data.board.cards.contains_key(card_id) {
        return None;
    }
    let to_region = if snap.data.board.regions.contains_key(to_target) {
        to_target.to_string()
    } else if snap
        .data
        .board
        .cards
        .get(to_target)
        .is_some_and(|c| c.card_type == CardType::Location)
    {
        ensure_host_region(snap, to_target, "on")
    } else if let Some((place, host)) = split_dynamic_host_region_id(to_target) {
        ensure_host_region(snap, host, place)
    } else if matches!(
        to_target,
        "hand"
            | "play_area"
            | "threat_area"
            | "transit"
            | "opening_weakness"
            | "mulligan_aside"
            | "investigator_discard"
            | "discard"
    ) {
        let ctrl = snap
            .data
            .board
            .cards
            .get(card_id)
            .map(|c| c.controller_id.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| snap.data.framework.lead_investigator_id.clone());
        if ctrl.is_empty() {
            ensure_global_region(snap, to_target)
        } else {
            ensure_host_region(snap, &ctrl, to_target)
        }
    } else {
        ensure_global_region(snap, to_target)
    };
    if move_card_to_region_id_indexed(snap, card_id, &to_region, index) {
        Some(to_region)
    } else {
        None
    }
}

fn split_dynamic_host_region_id(raw: &str) -> Option<(&'static str, &str)> {
    for (pref, place) in [
        ("transit_", "transit"),
        ("opening_weakness_", "opening_weakness"),
        ("mulligan_aside_", "mulligan_aside"),
        ("threat_area_", "threat_area"),
        ("play_area_", "play_area"),
        ("hand_", "hand"),
        ("investigator_deck_", "investigator_deck"),
        ("investigator_discard_", "investigator_discard"),
    ] {
        if let Some(host) = raw.strip_prefix(pref) {
            if !host.is_empty() {
                return Some((place, host));
            }
        }
    }
    None
}

/// Atomic leave-play cleanup mirroring `crate::zone`: whenever a card transitions from an
/// `in_play` zone to an `out_of_play` zone, clear its tokens (except Investigator final
/// damage/horror), detach attachments, remove engagements, expire `while_in_play` policies,
/// and drop spawn-divert flags.
fn cleanup_on_leave_play(snap: &mut Snapshot, card_id: &str) {
    let is_inv = snap
        .data
        .board
        .cards
        .get(card_id)
        .is_some_and(|c| c.card_type == CardType::Investigator);
    // 1. Clear tokens hosted on `card_id` (keep Investigator final damage/horror readable for defeat summary)
    if !is_inv {
        let tok_rids: Vec<String> = snap
            .data
            .board
            .regions
            .iter()
            .filter(|(_, r)| r.host_card_id == card_id && r.place == "tokens")
            .map(|(rid, _)| rid.clone())
            .collect();
        for rid in tok_rids {
            if let Some(reg) = snap.data.board.regions.get_mut(&rid) {
                reg.token_stacks.clear();
            }
        }
    }
    // 2. Remove engagements involving `card_id`
    snap.data.facts.relations.retain(|_, rel| match &rel.body {
        RelationBody::Engagement {
            enemy_id,
            investigator_id,
        } => enemy_id != card_id && investigator_id != card_id,
        _ => true,
    });
    // 3. Expire `while_in_play` policies sourced by or bound to `card_id`
    snap.data.constraints.policies.retain(|_, p| {
        !(p.shell.lifetime == "while_in_play"
            && (p.shell.source_card_id == card_id || p.shell.bound_id == card_id))
    });
    // 4. Clear spawn_divert memory for `card_id`
    if let Some(sd) = snap.run.memory.get_mut("spawn_divert") {
        let prefix = format!("{card_id}:");
        sd.retain(|k, _| !k.starts_with(&prefix));
    }
    // 5. Reset exhausted state when leaving play
    if let Some(c) = snap.data.board.cards.get_mut(card_id) {
        c.exhausted = false;
    }
    // 6. Detach any cards attached directly to `card_id` (`on_{card_id}` when `card_id` is not a Location)
    let is_loc = snap
        .data
        .board
        .cards
        .get(card_id)
        .is_some_and(|c| c.card_type == CardType::Location);
    if !is_loc {
        let attached: Vec<String> = snap
            .data
            .board
            .regions
            .values()
            .filter(|r| r.host_card_id == card_id && r.place == "on")
            .flat_map(|r| r.card_ids.clone())
            .collect();
        for att_id in attached {
            let dest = if snap
                .data
                .board
                .cards
                .get(&att_id)
                .is_some_and(|c| !c.owner_id.is_empty())
            {
                "investigator_discard"
            } else {
                "encounter_discard"
            };
            let _ = move_card_to_target(snap, &att_id, dest);
        }
    }
}

fn move_card_to_region_id(snap: &mut Snapshot, card_id: &str, to_region: &str) -> bool {
    move_card_to_region_id_indexed(snap, card_id, to_region, None)
}

fn move_card_to_region_id_indexed(
    snap: &mut Snapshot,
    card_id: &str,
    to_region: &str,
    index: Option<&str>,
) -> bool {
    let from_region = snap
        .data
        .board
        .regions
        .iter()
        .find(|(_, r)| r.card_ids.iter().any(|c| c == card_id))
        .map(|(rid, _)| rid.clone());

    if from_region.as_deref() == Some(to_region) {
        return false;
    }

    let origin_place = from_region
        .as_deref()
        .and_then(|rid| snap.data.board.regions.get(rid))
        .map(|r| r.place.clone())
        .unwrap_or_default();
    let (dest_place, dest_host) = snap
        .data
        .board
        .regions
        .get(to_region)
        .map(|r| (r.place.clone(), r.host_card_id.clone()))
        .unwrap_or_default();

    let moved = if let Some(from_rid) = from_region {
        let intent = Intent::MoveCard {
            card_id: card_id.into(),
            from_region: from_rid,
            to_region: to_region.into(),
        };
        if let Ok((next, rep)) = commit(snap.clone(), &[intent]) {
            *snap = next;
            rep.created
        } else {
            false
        }
    } else if let Some(reg) = snap.data.board.regions.get_mut(to_region) {
        reg.card_ids.push(card_id.into());
        snap.gen += 1;
        true
    } else {
        false
    };

    if moved {
        // Apply explicit deck placement index (`"top"`, `"bottom"`, or numeric index)
        if let Some(idx_spec) = index {
            if let Some(reg) = snap.data.board.regions.get_mut(to_region) {
                if let Some(pos) = reg.card_ids.iter().position(|c| c == card_id) {
                    let cid = reg.card_ids.remove(pos);
                    match idx_spec {
                        "top" => reg.card_ids.insert(0, cid),
                        "bottom" => reg.card_ids.push(cid),
                        other => {
                            if let Ok(n) = other.parse::<usize>() {
                                let clamped = n.min(reg.card_ids.len());
                                reg.card_ids.insert(clamped, cid);
                            } else {
                                reg.card_ids.push(cid);
                            }
                        }
                    }
                }
            }
        }
        // Ensure any card entering `play_area` (e.g. Allies without `uses`, Lita Chantler 01117)
        // has a `tokens` region so damage/horror assignment recognizes it immediately!
        if dest_place == "play_area" {
            let _ = ensure_host_region(snap, card_id, "tokens");
        }
        // Atomic leave-play cleanup (`in_play` -> `out_of_play`)
        if zone_class_of(&origin_place) == "in_play" && zone_class_of(&dest_place) == "out_of_play"
        {
            cleanup_on_leave_play(snap, card_id);
        }
        // Keep Enemy Engagement relations strictly synchronized with `threat_area`!
        let is_enemy = snap
            .data
            .board
            .cards
            .get(card_id)
            .is_some_and(|c| c.card_type == CardType::Enemy);
        if is_enemy {
            if dest_place == "threat_area" && !dest_host.is_empty() {
                engage_enemy_world(snap, card_id, &dest_host);
            } else if origin_place == "threat_area" && dest_place != "threat_area" {
                snap.data.facts.relations.retain(|_, rel| match &rel.body {
                    RelationBody::Engagement { enemy_id, .. } => enemy_id != card_id,
                    _ => true,
                });
            }
        }
    }
    moved
}

fn transfer_marker_world(
    snap: &mut Snapshot,
    kind: &str,
    amount: i32,
    from: &str,
    to: &str,
) -> bool {
    if amount <= 0 {
        return false;
    }
    // Special case: investigator action budget (`kind == "action"`, e.g. framework:inv_2_2 / inv_2_2_2)
    if kind == "action" {
        let mut changed = false;
        if let Some(seat) = snap.data.seats.get(from) {
            let next_actions = (seat.actions_remaining - amount).max(0);
            if next_actions != seat.actions_remaining {
                if let Ok((next, rep)) = commit(
                    snap.clone(),
                    &[Intent::SetSeatActions {
                        investigator_id: from.to_string(),
                        actions_remaining: next_actions,
                    }],
                ) {
                    *snap = next;
                    changed |= rep.created;
                }
            }
        }
        if let Some(seat) = snap.data.seats.get(to) {
            if !seat.eliminated && !seat.resigned {
                let next_actions = seat.actions_remaining.saturating_add(amount);
                if next_actions != seat.actions_remaining {
                    if let Ok((next, rep)) = commit(
                        snap.clone(),
                        &[Intent::SetSeatActions {
                            investigator_id: to.to_string(),
                            actions_remaining: next_actions,
                        }],
                    ) {
                        *snap = next;
                        changed |= rep.created;
                    }
                }
            }
        }
        return changed;
    }
    // Special case: chaos bag token add/remove
    if to == "chaos_bag" {
        if let Some(tok) = parse_chaos_token(kind, snap.data.chaos_bag.tokens.len()) {
            for i in 0..amount {
                let mut t = tok.clone();
                t.id = format!("{}_{}", t.id, i);
                snap.data.chaos_bag.tokens.push(t);
            }
            snap.gen += 1;
            return true;
        }
        return false;
    }
    if from == "chaos_bag" {
        if let Some(tok) = parse_chaos_token(kind, 0) {
            let mut removed = 0;
            for _ in 0..amount {
                if let Some(pos) = snap
                    .data
                    .chaos_bag
                    .tokens
                    .iter()
                    .position(|t| t.kind == tok.kind && t.modifier == tok.modifier)
                {
                    snap.data.chaos_bag.tokens.remove(pos);
                    removed += 1;
                }
            }
            if removed > 0 {
                snap.gen += 1;
                return true;
            }
        }
        return false;
    }

    let from_region = if snap.data.board.regions.contains_key(from) {
        from.to_string()
    } else {
        ensure_token_region(snap, from, kind)
    };
    let to_region = if snap.data.board.regions.contains_key(to) {
        to.to_string()
    } else {
        ensure_token_region(snap, to, kind)
    };

    let intent = Intent::TransferToken {
        token_type: kind.into(),
        amount,
        from_region,
        to_region,
    };
    if let Ok((next, rep)) = commit(snap.clone(), &[intent]) {
        *snap = next;
        rep.created
    } else {
        false
    }
}

pub fn parse_chaos_token(s: &str, idx: usize) -> Option<ChaosToken> {
    let id = format!("tok_{s}_{idx}");
    match s {
        "skull" => Some(ChaosToken::symbol(id, "skull")),
        "cultist" => Some(ChaosToken::symbol(id, "cultist")),
        "tablet" => Some(ChaosToken::symbol(id, "tablet")),
        "elder_thing" => Some(ChaosToken::symbol(id, "elder_thing")),
        "auto_fail" | "autofail" => Some(ChaosToken::symbol(id, "autofail")),
        "elder_sign" | "eldersign" => Some(ChaosToken::symbol(id, "eldersign")),
        "bless" => Some(ChaosToken::symbol(id, "bless")),
        "curse" => Some(ChaosToken::symbol(id, "curse")),
        other => other
            .trim_start_matches('+')
            .parse::<i32>()
            .ok()
            .map(|n| ChaosToken::numeric(id, n)),
    }
}

pub fn chaos_token_kind_str(tok: &ChaosToken) -> &'static str {
    match tok.kind.as_str() {
        "skull" => "skull",
        "cultist" => "cultist",
        "tablet" => "tablet",
        "elder_thing" => "elder_thing",
        "autofail" | "auto_fail" => "auto_fail",
        "eldersign" | "elder_sign" => "elder_sign",
        "bless" => "bless",
        "curse" => "curse",
        _ => "number",
    }
}

fn clear_all_doom_tokens(snap: &mut Snapshot) {
    for reg in snap.data.board.regions.values_mut() {
        if reg.place == "tokens" {
            reg.token_stacks.remove("doom");
        }
    }
    snap.gen += 1;
}

fn card_code_tag(snap: &Snapshot, card_id: &str) -> String {
    if let Some(c) = snap.data.board.cards.get(card_id) {
        if !c.definition_id.is_empty() {
            return format!("《{}》", c.definition_id);
        }
    }
    card_id.to_string()
}

/// Add a `RelationBody::Engagement` cleanly (helper for integration tests / combat).
pub fn engage_enemy_world(snap: &mut Snapshot, enemy_id: &str, investigator_id: &str) {
    let rid = format!("eng:{enemy_id}:{investigator_id}");
    snap.data.facts.relations.insert(
        rid.clone(),
        Relation::engagement(rid, enemy_id, enemy_id, investigator_id),
    );
    snap.gen += 1;
}

/// Remove all policies, persisted JSON payloads, inline listeners, and gained characteristics
/// whose `lifetime` matches any entry in `lifetimes`.
pub fn expire_policies_by_lifetime(snap: &mut Snapshot, lifetimes: &[&str]) -> bool {
    let before_pol = snap.data.constraints.policies.len();
    snap.data
        .constraints
        .policies
        .retain(|_, p| !lifetimes.iter().any(|l| p.shell.lifetime == *l));
    let live_ids: BTreeSet<String> = snap.data.constraints.policies.keys().cloned().collect();
    if let Some(m) = snap.run.memory.get_mut("ir_policies") {
        m.retain(|k, _| live_ids.contains(k));
    }
    if let Some(m) = snap.run.memory.get_mut("ir_listeners") {
        m.retain(|k, _| live_ids.contains(k));
    }
    let before_gains = snap.data.facts.gains.len();
    snap.data
        .facts
        .gains
        .retain(|_, g| !lifetimes.iter().any(|l| g.lifetime == *l));
    snap.data.constraints.policies.len() != before_pol
        || snap.data.facts.gains.len() != before_gains
}

fn shuffle_region_cards(snap: &mut Snapshot, seed: u64, rid: &str) {
    let mut ids = snap
        .data
        .board
        .regions
        .get(rid)
        .map(|r| r.card_ids.clone())
        .unwrap_or_default();
    if ids.len() <= 1 {
        return;
    }
    crate::rng::shuffle_slice_for_snap(snap, seed, &mut ids);
    if let Some(reg) = snap.data.board.regions.get_mut(rid) {
        reg.card_ids = ids;
        snap.gen += 1;
    }
}

/// Check whether `ab`'s `limit` (`once_per`, `group_once_per`, `n/per`) is exhausted in `snap`.
pub fn limit_exhausted_in_snap(snap: &Snapshot, ab: &IrAbility, source_card_id: &str) -> bool {
    let Some((max_uses, period, is_group)) = ab.limit.max_uses_and_period() else {
        return false;
    };
    let key = if is_group {
        format!("limit:{}:{period}", ab.ability_id)
    } else {
        format!("limit:{}:{source_card_id}:{period}", ab.ability_id)
    };
    let used = snap
        .data
        .limits
        .counters
        .get(&key)
        .map(|c| c.used)
        .unwrap_or(0)
        .max(0) as u32;
    used >= max_uses
}

/// Record one use of `ab`'s `limit` in `snap.data.limits.counters`.
pub fn record_limit_use_in_snap(snap: &mut Snapshot, ab: &IrAbility, source_card_id: &str) {
    let Some((cap, period, is_group)) = ab.limit.max_uses_and_period() else {
        return;
    };
    let key = if is_group {
        format!("limit:{}:{period}", ab.ability_id)
    } else {
        format!("limit:{}:{source_card_id}:{period}", ab.ability_id)
    };
    let entry = snap
        .data
        .limits
        .counters
        .entry(key.clone())
        .or_insert_with(|| crate::world::LimitCounter {
            limit_key: key,
            spec_id: ab.ability_id.clone(),
            period: period.into(),
            cap: cap as i32,
            ..crate::world::LimitCounter::default()
        });
    entry.used += 1;
}

/// True iff an IR condition JSON expression references `{"step": "<key>"}`.
fn expr_mentions_step_key(v: &Value, key: &str) -> bool {
    match v {
        Value::Object(map) => {
            if map.get("step").and_then(Value::as_str) == Some(key) {
                return true;
            }
            map.values().any(|child| expr_mentions_step_key(child, key))
        }
        Value::Array(arr) => arr.iter().any(|child| expr_mentions_step_key(child, key)),
        _ => false,
    }
}
