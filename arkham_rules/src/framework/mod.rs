//! Framework phase cursor (AHLP-26 P3 · design/00 · 02).
//!
//! Thin zippers:
//! - **Setup** 1–14 ([`begin_setup`] / [`advance`]); SETUP_03 body → Lead
//!   ([`crate::lead::setup_choose_lead_random`]).
//! - **Round** Mythos → Investigation → Enemy → Upkeep.
//!
//! Cursor [`advance`] / [`begin_round`] / [`begin_setup`] stay side-effect free
//! for shell steps; step bodies live in [`steps`] — call
//! [`resolve_current_step`] / [`advance_resolving`] for Setup 02 (trauma),
//! Setup 03 (Lead), Mythos 1.2–1.4, Investigation 2.2 refill, Enemy 3.2–3.3,
//! Upkeep 4.3–4.5.
//!
//! Investigation thicken (prefs): **actions + player windows (Initiation)**;
//! turn rotation = player [`confirm_end_turn`] + [`auto_detect_turn_end`]
//! (0 actions) — no thick action-loop step body. Actions refill at 2.2.

mod steps;

pub use steps::{
    advance_resolving, check_doom_threshold, check_hand_size, draw_encounter_each,
    place_mythos_doom, ready_all_in_play, refill_turn_actions, resolve_current_step,
    resolve_enemy_phase_attacks, start_investigator_turn, upkeep_draw_and_resource, BASE_ACTIONS,
    EncounterStepPlaces, InvestigatorStepPlaces, StepBodyError, StepBodyReport, StepCtx,
};
pub use crate::act_agenda::{
    doom_in_play, mythos_doom_threshold_met, ActAgendaKind, ActAgendaPlaces, ADVANCE_FLOW,
    RESOLVE_BACK_FLOW,
};

use crate::world::{FrameworkCursor, Snapshot};

/// Grimoire FrameworkStep ids (Setup + Round; not ST).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FwStep {
    // --- Setup (Grimoire VI) ---
    Setup01ChooseInvestigators,
    Setup02ApplyTrauma,
    Setup03ChooseLeadInvestigator,
    Setup04ShuffleInvestigatorDecks,
    Setup05AssembleTokenPool,
    Setup06AssembleChaosBag,
    Setup07StartingResources,
    Setup08OpeningHandsMulligan,
    Setup09ReadScenarioIntro,
    Setup10ScenarioSetup,
    Setup11SetAgendaDeck,
    Setup12SetActDeck,
    Setup13PlaceScenarioReference,
    Setup14GameBeginsAbout,
    // --- Round ---
    Mythos11PhaseBegins,
    Mythos12PlaceDoom,
    Mythos13CheckDoomThreshold,
    Mythos14DrawEncounterEach,
    Mythos15PhaseEnds,
    Inv21PhaseBegins,
    Inv22TurnBegins,
    Inv221TakeAction,
    Inv222TurnEnds,
    Inv23PhaseEnds,
    Enemy31PhaseBegins,
    Enemy32HunterPatrolMove,
    Enemy33EngagedAttacks,
    Enemy34PhaseEnds,
    Upkeep41PhaseBegins,
    Upkeep42FlipMiniCards,
    Upkeep43ReadyExhausted,
    Upkeep44DrawAndResource,
    Upkeep45CheckHandSize,
    Upkeep46PhaseEnds,
    /// Terminal — `(→R#)` or default NO_RESOLUTION (design/02 §8).
    ScenarioResolution,
}

impl FwStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Setup01ChooseInvestigators => "SETUP_01_CHOOSE_INVESTIGATORS",
            Self::Setup02ApplyTrauma => "SETUP_02_APPLY_TRAUMA",
            Self::Setup03ChooseLeadInvestigator => "SETUP_03_CHOOSE_LEAD_INVESTIGATOR",
            Self::Setup04ShuffleInvestigatorDecks => "SETUP_04_SHUFFLE_INVESTIGATOR_DECKS",
            Self::Setup05AssembleTokenPool => "SETUP_05_ASSEMBLE_TOKEN_POOL",
            Self::Setup06AssembleChaosBag => "SETUP_06_ASSEMBLE_CHAOS_BAG",
            Self::Setup07StartingResources => "SETUP_07_STARTING_RESOURCES",
            Self::Setup08OpeningHandsMulligan => "SETUP_08_OPENING_HANDS_MULLIGAN",
            Self::Setup09ReadScenarioIntro => "SETUP_09_READ_SCENARIO_INTRO",
            Self::Setup10ScenarioSetup => "SETUP_10_SCENARIO_SETUP",
            Self::Setup11SetAgendaDeck => "SETUP_11_SET_AGENDA_DECK",
            Self::Setup12SetActDeck => "SETUP_12_SET_ACT_DECK",
            Self::Setup13PlaceScenarioReference => "SETUP_13_PLACE_SCENARIO_REFERENCE",
            Self::Setup14GameBeginsAbout => "SETUP_14_GAME_BEGINS_ABOUT",
            Self::Mythos11PhaseBegins => "MYTHOS_1_1_PHASE_BEGINS",
            Self::Mythos12PlaceDoom => "MYTHOS_1_2_PLACE_DOOM",
            Self::Mythos13CheckDoomThreshold => "MYTHOS_1_3_CHECK_DOOM_THRESHOLD",
            Self::Mythos14DrawEncounterEach => "MYTHOS_1_4_DRAW_ENCOUNTER_EACH",
            Self::Mythos15PhaseEnds => "MYTHOS_1_5_PHASE_ENDS",
            Self::Inv21PhaseBegins => "INV_2_1_PHASE_BEGINS",
            Self::Inv22TurnBegins => "INV_2_2_TURN_BEGINS",
            Self::Inv221TakeAction => "INV_2_2_1_TAKE_ACTION",
            Self::Inv222TurnEnds => "INV_2_2_2_TURN_ENDS",
            Self::Inv23PhaseEnds => "INV_2_3_PHASE_ENDS",
            Self::Enemy31PhaseBegins => "ENEMY_3_1_PHASE_BEGINS",
            Self::Enemy32HunterPatrolMove => "ENEMY_3_2_HUNTER_PATROL_MOVE",
            Self::Enemy33EngagedAttacks => "ENEMY_3_3_ENGAGED_ATTACKS",
            Self::Enemy34PhaseEnds => "ENEMY_3_4_PHASE_ENDS",
            Self::Upkeep41PhaseBegins => "UPKEEP_4_1_PHASE_BEGINS",
            Self::Upkeep42FlipMiniCards => "UPKEEP_4_2_FLIP_MINI_CARDS",
            Self::Upkeep43ReadyExhausted => "UPKEEP_4_3_READY_EXHAUSTED",
            Self::Upkeep44DrawAndResource => "UPKEEP_4_4_DRAW_AND_RESOURCE",
            Self::Upkeep45CheckHandSize => "UPKEEP_4_5_CHECK_HAND_SIZE",
            Self::Upkeep46PhaseEnds => "UPKEEP_4_6_PHASE_ENDS",
            Self::ScenarioResolution => "SCENARIO_RESOLUTION",
        }
    }

    /// Phase envelope the round cursor points at.
    pub fn round_envelope(self) -> &'static str {
        match self {
            Self::Mythos11PhaseBegins
            | Self::Mythos12PlaceDoom
            | Self::Mythos13CheckDoomThreshold
            | Self::Mythos14DrawEncounterEach
            | Self::Mythos15PhaseEnds => crate::cursor::ROUND_MYTHOS,
            Self::Inv21PhaseBegins
            | Self::Inv22TurnBegins
            | Self::Inv221TakeAction
            | Self::Inv222TurnEnds
            | Self::Inv23PhaseEnds => crate::cursor::ROUND_INVESTIGATION,
            Self::Enemy31PhaseBegins
            | Self::Enemy32HunterPatrolMove
            | Self::Enemy33EngagedAttacks
            | Self::Enemy34PhaseEnds => crate::cursor::ROUND_ENEMY,
            Self::Upkeep41PhaseBegins
            | Self::Upkeep42FlipMiniCards
            | Self::Upkeep43ReadyExhausted
            | Self::Upkeep44DrawAndResource
            | Self::Upkeep45CheckHandSize
            | Self::Upkeep46PhaseEnds => crate::cursor::ROUND_UPKEEP,
            Self::ScenarioResolution => "",
            _ => "seq.setup",
        }
    }

    /// Named step (paper phrase), not a step number.
    pub fn named_step(self) -> &'static str {
        match self {
            Self::Setup01ChooseInvestigators => "choose_investigators",
            Self::Setup02ApplyTrauma => "apply_trauma",
            Self::Setup03ChooseLeadInvestigator => "choose_lead",
            Self::Setup04ShuffleInvestigatorDecks => "shuffle_decks",
            Self::Setup05AssembleTokenPool => "assemble_token_pool",
            Self::Setup06AssembleChaosBag => "assemble_chaos_bag",
            Self::Setup07StartingResources => "starting_resources",
            Self::Setup08OpeningHandsMulligan => "opening_hands",
            Self::Setup09ReadScenarioIntro => "read_intro",
            Self::Setup10ScenarioSetup => "scenario_setup",
            Self::Setup11SetAgendaDeck => "set_agenda_deck",
            Self::Setup12SetActDeck => "set_act_deck",
            Self::Setup13PlaceScenarioReference => "place_reference",
            Self::Setup14GameBeginsAbout => "game_begins",
            Self::Mythos11PhaseBegins
            | Self::Inv21PhaseBegins
            | Self::Enemy31PhaseBegins
            | Self::Upkeep41PhaseBegins => "phase_begins",
            Self::Mythos12PlaceDoom => "place_doom",
            Self::Mythos13CheckDoomThreshold => "check_doom_threshold",
            Self::Mythos14DrawEncounterEach => "draw_encounter",
            Self::Inv22TurnBegins => "turn_begins",
            Self::Inv221TakeAction => "take_action",
            Self::Inv222TurnEnds => "turn_ends",
            Self::Enemy32HunterPatrolMove => "hunter_patrol_move",
            Self::Enemy33EngagedAttacks => "engaged_attacks",
            Self::Upkeep42FlipMiniCards => "flip_mini_cards",
            Self::Upkeep43ReadyExhausted => "ready_exhausted",
            Self::Upkeep44DrawAndResource => "draw_and_resource",
            Self::Upkeep45CheckHandSize => "check_hand_size",
            Self::Mythos15PhaseEnds
            | Self::Inv23PhaseEnds
            | Self::Enemy34PhaseEnds
            | Self::Upkeep46PhaseEnds => "phase_ends",
            Self::ScenarioResolution => "scenario_resolution",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "SETUP_01_CHOOSE_INVESTIGATORS" => Self::Setup01ChooseInvestigators,
            "SETUP_02_APPLY_TRAUMA" => Self::Setup02ApplyTrauma,
            "SETUP_03_CHOOSE_LEAD_INVESTIGATOR" => Self::Setup03ChooseLeadInvestigator,
            "SETUP_04_SHUFFLE_INVESTIGATOR_DECKS" => Self::Setup04ShuffleInvestigatorDecks,
            "SETUP_05_ASSEMBLE_TOKEN_POOL" => Self::Setup05AssembleTokenPool,
            "SETUP_06_ASSEMBLE_CHAOS_BAG" => Self::Setup06AssembleChaosBag,
            "SETUP_07_STARTING_RESOURCES" => Self::Setup07StartingResources,
            "SETUP_08_OPENING_HANDS_MULLIGAN" => Self::Setup08OpeningHandsMulligan,
            "SETUP_09_READ_SCENARIO_INTRO" => Self::Setup09ReadScenarioIntro,
            "SETUP_10_SCENARIO_SETUP" => Self::Setup10ScenarioSetup,
            "SETUP_11_SET_AGENDA_DECK" => Self::Setup11SetAgendaDeck,
            "SETUP_12_SET_ACT_DECK" => Self::Setup12SetActDeck,
            "SETUP_13_PLACE_SCENARIO_REFERENCE" => Self::Setup13PlaceScenarioReference,
            "SETUP_14_GAME_BEGINS_ABOUT" => Self::Setup14GameBeginsAbout,
            "MYTHOS_1_1_PHASE_BEGINS" => Self::Mythos11PhaseBegins,
            "MYTHOS_1_2_PLACE_DOOM" => Self::Mythos12PlaceDoom,
            "MYTHOS_1_3_CHECK_DOOM_THRESHOLD" => Self::Mythos13CheckDoomThreshold,
            "MYTHOS_1_4_DRAW_ENCOUNTER_EACH" => Self::Mythos14DrawEncounterEach,
            "MYTHOS_1_5_PHASE_ENDS" => Self::Mythos15PhaseEnds,
            "INV_2_1_PHASE_BEGINS" => Self::Inv21PhaseBegins,
            "INV_2_2_TURN_BEGINS" => Self::Inv22TurnBegins,
            "INV_2_2_1_TAKE_ACTION" => Self::Inv221TakeAction,
            "INV_2_2_2_TURN_ENDS" => Self::Inv222TurnEnds,
            "INV_2_3_PHASE_ENDS" => Self::Inv23PhaseEnds,
            "ENEMY_3_1_PHASE_BEGINS" => Self::Enemy31PhaseBegins,
            "ENEMY_3_2_HUNTER_PATROL_MOVE" => Self::Enemy32HunterPatrolMove,
            "ENEMY_3_3_ENGAGED_ATTACKS" => Self::Enemy33EngagedAttacks,
            "ENEMY_3_4_PHASE_ENDS" => Self::Enemy34PhaseEnds,
            "UPKEEP_4_1_PHASE_BEGINS" => Self::Upkeep41PhaseBegins,
            "UPKEEP_4_2_FLIP_MINI_CARDS" => Self::Upkeep42FlipMiniCards,
            "UPKEEP_4_3_READY_EXHAUSTED" => Self::Upkeep43ReadyExhausted,
            "UPKEEP_4_4_DRAW_AND_RESOURCE" => Self::Upkeep44DrawAndResource,
            "UPKEEP_4_5_CHECK_HAND_SIZE" => Self::Upkeep45CheckHandSize,
            "UPKEEP_4_6_PHASE_ENDS" => Self::Upkeep46PhaseEnds,
            "SCENARIO_RESOLUTION" => Self::ScenarioResolution,
            _ => return None,
        })
    }

    /// True for Grimoire VI Setup steps (not Round / ST).
    pub fn is_setup(self) -> bool {
        matches!(
            self,
            Self::Setup01ChooseInvestigators
                | Self::Setup02ApplyTrauma
                | Self::Setup03ChooseLeadInvestigator
                | Self::Setup04ShuffleInvestigatorDecks
                | Self::Setup05AssembleTokenPool
                | Self::Setup06AssembleChaosBag
                | Self::Setup07StartingResources
                | Self::Setup08OpeningHandsMulligan
                | Self::Setup09ReadScenarioIntro
                | Self::Setup10ScenarioSetup
                | Self::Setup11SetAgendaDeck
                | Self::Setup12SetActDeck
                | Self::Setup13PlaceScenarioReference
                | Self::Setup14GameBeginsAbout
        )
    }

    fn window_after_enter(self) -> Option<&'static str> {
        match self {
            Self::Mythos11PhaseBegins => Some("PW_MYTHOS_AFTER_BEGIN"),
            Self::Mythos15PhaseEnds => Some("PW_MYTHOS_BEFORE_END"),
            Self::Inv21PhaseBegins => Some("PW_INV_AFTER_PHASE_BEGIN"),
            Self::Inv221TakeAction => Some("PW_INV_BEFORE_ACTION"),
            Self::Inv222TurnEnds => Some("PW_INV_BEFORE_TURN_END"),
            Self::Enemy32HunterPatrolMove => Some("PW_ENEMY_AFTER_MOVE"),
            Self::Upkeep43ReadyExhausted => Some("PW_UPKEEP_AFTER_READY"),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameworkError {
    WaitingPlayerWindow,
    RoundNotStarted,
    RoundAlreadyEnded,
    UnknownStep(String),
    /// Plain `advance` cannot leave the action window — use confirm / auto-detect.
    ActionPhaseNeedsDecision,
    NotInActionPhase,
    NoInvestigatorsRemaining,
    /// Cursor already at [`FwStep::ScenarioResolution`] — round zipper stops.
    ScenarioEnded,
}

fn cursor(snap: &Snapshot) -> &FrameworkCursor {
    &snap.run.framework
}

fn cursor_mut(snap: &mut Snapshot) -> &mut FrameworkCursor {
    &mut snap.run.framework
}

/// Open a Framework Player Window (InitiationPool focus). Host / 
/// [`crate::initiation_pool::drive_player_window`] drains then closes.
pub fn open_player_window(snap: &mut Snapshot, window: &str) {
    let c = cursor_mut(snap);
    c.waiting_player_window = true;
    c.pending_player_window = window.into();
}

fn open_window(snap: &mut Snapshot, window: &str) {
    open_player_window(snap, window);
}

fn enter_step(snap: &mut Snapshot, step: FwStep) {
    let step_s = step.as_str();
    let window = step.window_after_enter();
    snap.run.timing_phase = step_s.into();
    let c = cursor_mut(snap);
    c.step = step_s.into();
    c.pending_action_loop = false;
    if step == FwStep::Inv21PhaseBegins {
        c.investigators_remaining = c.player_order.clone();
    }
    // Mythos 1.4 / Enemy 3.3: full player-order queue on enter. Resolve drains
    // one per call; mid-step advance stays while the queue was partially drained
    // (see [`advance`]). Shell advance with an untouched queue clears and leaves.
    if matches!(
        step,
        FwStep::Mythos14DrawEncounterEach | FwStep::Enemy33EngagedAttacks
    ) {
        c.investigators_remaining = c.player_order.clone();
    }
    if let Some(w) = window {
        c.waiting_player_window = true;
        c.pending_player_window = w.into();
    } else {
        c.waiting_player_window = false;
        c.pending_player_window.clear();
    }
    crate::cursor::write_round_cursors(snap, step.round_envelope(), step.named_step());
}

fn next_setup_step(step: FwStep) -> Option<FwStep> {
    Some(match step {
        FwStep::Setup01ChooseInvestigators => FwStep::Setup02ApplyTrauma,
        FwStep::Setup02ApplyTrauma => FwStep::Setup03ChooseLeadInvestigator,
        FwStep::Setup03ChooseLeadInvestigator => FwStep::Setup04ShuffleInvestigatorDecks,
        FwStep::Setup04ShuffleInvestigatorDecks => FwStep::Setup05AssembleTokenPool,
        FwStep::Setup05AssembleTokenPool => FwStep::Setup06AssembleChaosBag,
        FwStep::Setup06AssembleChaosBag => FwStep::Setup07StartingResources,
        FwStep::Setup07StartingResources => FwStep::Setup08OpeningHandsMulligan,
        FwStep::Setup08OpeningHandsMulligan => FwStep::Setup09ReadScenarioIntro,
        FwStep::Setup09ReadScenarioIntro => FwStep::Setup10ScenarioSetup,
        FwStep::Setup10ScenarioSetup => FwStep::Setup11SetAgendaDeck,
        FwStep::Setup11SetAgendaDeck => FwStep::Setup12SetActDeck,
        FwStep::Setup12SetActDeck => FwStep::Setup13PlaceScenarioReference,
        FwStep::Setup13PlaceScenarioReference => FwStep::Setup14GameBeginsAbout,
        // SETUP_14 → begin_round (handled in [`advance`]).
        FwStep::Setup14GameBeginsAbout => return None,
        _ => return None,
    })
}

fn next_step(snap: &Snapshot, step: FwStep) -> Result<FwStep, FrameworkError> {
    if let Some(next) = next_setup_step(step) {
        return Ok(next);
    }
    Ok(match step {
        FwStep::Mythos11PhaseBegins => FwStep::Mythos12PlaceDoom,
        FwStep::Mythos12PlaceDoom => FwStep::Mythos13CheckDoomThreshold,
        FwStep::Mythos13CheckDoomThreshold => FwStep::Mythos14DrawEncounterEach,
        FwStep::Mythos14DrawEncounterEach => FwStep::Mythos15PhaseEnds,
        FwStep::Mythos15PhaseEnds => FwStep::Inv21PhaseBegins,
        FwStep::Inv21PhaseBegins => {
            if cursor(snap).investigators_remaining.is_empty() {
                FwStep::Inv23PhaseEnds
            } else {
                FwStep::Inv22TurnBegins
            }
        }
        FwStep::Inv22TurnBegins => FwStep::Inv221TakeAction,
        FwStep::Inv221TakeAction => {
            return Err(FrameworkError::ActionPhaseNeedsDecision);
        }
        FwStep::Inv222TurnEnds => {
            if cursor(snap).investigators_remaining.is_empty() {
                FwStep::Inv23PhaseEnds
            } else {
                FwStep::Inv22TurnBegins
            }
        }
        FwStep::Inv23PhaseEnds => FwStep::Enemy31PhaseBegins,
        FwStep::Enemy31PhaseBegins => FwStep::Enemy32HunterPatrolMove,
        FwStep::Enemy32HunterPatrolMove => FwStep::Enemy33EngagedAttacks,
        FwStep::Enemy33EngagedAttacks => FwStep::Enemy34PhaseEnds,
        FwStep::Enemy34PhaseEnds => FwStep::Upkeep41PhaseBegins,
        FwStep::Upkeep41PhaseBegins => FwStep::Upkeep42FlipMiniCards,
        FwStep::Upkeep42FlipMiniCards => FwStep::Upkeep43ReadyExhausted,
        FwStep::Upkeep43ReadyExhausted => FwStep::Upkeep44DrawAndResource,
        FwStep::Upkeep44DrawAndResource => FwStep::Upkeep45CheckHandSize,
        FwStep::Upkeep45CheckHandSize => FwStep::Upkeep46PhaseEnds,
        FwStep::Upkeep46PhaseEnds => FwStep::Upkeep46PhaseEnds,
        FwStep::ScenarioResolution => {
            return Err(FrameworkError::ScenarioEnded);
        }
        // SETUP_14 (and any stray setup) → [`advance`] hands off via begin_round.
        other => {
            return Err(FrameworkError::UnknownStep(other.as_str().into()));
        }
    })
}

/// Sync round player order from step bindings (Investigation seed + 1.4/3.3/4.x).
///
/// Prefer callers that already rotate from Lead via
/// [`crate::lead::player_order_from_lead`] / `sync_player_order_from_lead`.
pub fn sync_player_order(snap: &mut Snapshot, order: &[String]) {
    let c = cursor_mut(snap);
    c.player_order = order.to_vec();
}

/// Start Grimoire Setup at `SETUP_01` (shell; bodies via [`resolve_current_step`]).
///
/// SETUP_03 resolves Lead via [`crate::lead::setup_choose_lead_random`]. Other
/// Setup step bodies are still thin no-ops this wave.
pub fn begin_setup(snap: &mut Snapshot) {
    {
        let c = cursor_mut(snap);
        c.round_number = 0;
        c.skip_mythos = false;
        c.waiting_player_window = false;
        c.pending_player_window.clear();
        c.pending_action_loop = false;
        c.investigators_remaining.clear();
    }
    snap.data.framework.round = 0;
    enter_step(snap, FwStep::Setup01ChooseInvestigators);
}

/// Start a round: bump `data.framework.round`; round 1 skips Mythos.
pub fn begin_round(snap: &mut Snapshot) {
    snap.data.framework.round = snap.data.framework.round.saturating_add(1);
    let round = snap.data.framework.round;
    let skip = round == 1;
    {
        let c = cursor_mut(snap);
        c.round_number = round;
        c.skip_mythos = skip;
        c.waiting_player_window = false;
        c.pending_player_window.clear();
        c.pending_action_loop = false;
        c.investigators_remaining.clear();
    }
    let start = if skip {
        FwStep::Inv21PhaseBegins
    } else {
        FwStep::Mythos11PhaseBegins
    };
    enter_step(snap, start);
}

/// Advance one framework step (cursor only; bodies via [`resolve_current_step`]).
///
/// On `SETUP_14`, hands off to [`begin_round`] (round 1 → INV_2_1, skip Mythos).
///
/// Mythos 1.4 / Enemy 3.3: while `investigators_remaining` is non-empty, stay on
/// the same step so the next [`resolve_current_step`] / [`advance_resolving`]
/// processes the next investigator (after `PW_*` close).
pub fn advance(snap: &mut Snapshot) -> Result<FwStep, FrameworkError> {
    let c = cursor(snap);
    if c.step.is_empty() {
        return Err(FrameworkError::RoundNotStarted);
    }
    if c.waiting_player_window {
        return Err(FrameworkError::WaitingPlayerWindow);
    }
    let step = FwStep::parse(&c.step).ok_or_else(|| FrameworkError::UnknownStep(c.step.clone()))?;
    if step == FwStep::ScenarioResolution {
        return Err(FrameworkError::ScenarioEnded);
    }
    if step == FwStep::Upkeep46PhaseEnds {
        return Err(FrameworkError::RoundAlreadyEnded);
    }
    if step == FwStep::Setup14GameBeginsAbout {
        begin_round(snap);
        return Ok(FwStep::parse(&cursor(snap).step).unwrap_or(FwStep::Inv21PhaseBegins));
    }
    // Mythos 1.4 / Enemy 3.3 iteration:
    // - Queue partially drained → stay for the next resolve after PW close.
    // - Queue still equals full player_order (shell / never resolved) → clear
    //   and leave so cursor-only drives do not spin.
    // - Queue empty → leave to the next framework step.
    if matches!(
        step,
        FwStep::Mythos14DrawEncounterEach | FwStep::Enemy33EngagedAttacks
    ) {
        let rem = &cursor(snap).investigators_remaining;
        let order = &cursor(snap).player_order;
        if !rem.is_empty() && rem.as_slice() != order.as_slice() {
            return Ok(step);
        }
        if !rem.is_empty() {
            cursor_mut(snap).investigators_remaining.clear();
        }
    }
    let next = next_step(snap, step)?;
    enter_step(snap, next);
    Ok(next)
}

/// Skip the current phase: round cursor moves to the next phase envelope.
/// The skipped phase never begins or ends.
pub fn skip_current_phase(snap: &mut Snapshot) -> Result<FwStep, FrameworkError> {
    let step = FwStep::parse(&cursor(snap).step)
        .ok_or_else(|| FrameworkError::UnknownStep(cursor(snap).step.clone()))?;
    let next = match step.round_envelope() {
        crate::cursor::ROUND_MYTHOS => FwStep::Inv21PhaseBegins,
        crate::cursor::ROUND_INVESTIGATION => FwStep::Enemy31PhaseBegins,
        crate::cursor::ROUND_ENEMY => FwStep::Upkeep41PhaseBegins,
        crate::cursor::ROUND_UPKEEP => {
            return Err(FrameworkError::RoundAlreadyEnded);
        }
        _ => return Err(FrameworkError::UnknownStep(cursor(snap).step.clone())),
    };
    enter_step(snap, next);
    Ok(next)
}

/// After a phase ends, move the round cursor back to that phase's begin.
pub fn repeat_phase(snap: &mut Snapshot, phase: &str) -> Result<FwStep, FrameworkError> {
    let start = match phase {
        crate::cursor::ROUND_MYTHOS => FwStep::Mythos11PhaseBegins,
        crate::cursor::ROUND_INVESTIGATION => FwStep::Inv21PhaseBegins,
        crate::cursor::ROUND_ENEMY => FwStep::Enemy31PhaseBegins,
        crate::cursor::ROUND_UPKEEP => FwStep::Upkeep41PhaseBegins,
        _ => return Err(FrameworkError::UnknownStep(phase.into())),
    };
    enter_step(snap, start);
    Ok(start)
}

/// Close the open Player Window focus and clear the waiting flag.
///
/// Investigation after-action: if more actions remain, reopen before-action
/// (Initiation window); if not, enter 2.2.2.
pub fn close_player_window(snap: &mut Snapshot) {
    let pending = cursor(snap).pending_player_window.clone();
    let pending_loop = cursor(snap).pending_action_loop;
    let step = FwStep::parse(&cursor(snap).step);
    {
        let c = cursor_mut(snap);
        c.waiting_player_window = false;
        c.pending_player_window.clear();
    }
    if pending == "PW_INV_AFTER_ACTION" && step == Some(FwStep::Inv221TakeAction) {
        if pending_loop {
            open_window(snap, "PW_INV_BEFORE_ACTION");
            cursor_mut(snap).pending_action_loop = false;
        } else {
            enter_step(snap, FwStep::Inv222TurnEnds);
        }
    }
}

/// Close window (if any) then advance. Convenient for headless drive.
pub fn close_and_advance(snap: &mut Snapshot) -> Result<FwStep, FrameworkError> {
    close_player_window(snap);
    // After-action may have already entered 2.2.2.
    if cursor(snap).waiting_player_window {
        return Err(FrameworkError::WaitingPlayerWindow);
    }
    let step = FwStep::parse(&cursor(snap).step)
        .ok_or_else(|| FrameworkError::UnknownStep(cursor(snap).step.clone()))?;
    if step == FwStep::Inv221TakeAction {
        return Err(FrameworkError::ActionPhaseNeedsDecision);
    }
    advance(snap)
}

/// True while the active investigator may initiate actions / free triggers.
pub fn is_action_phase(snap: &Snapshot) -> bool {
    FwStep::parse(&cursor(snap).step) == Some(FwStep::Inv221TakeAction)
}

/// After a paid action resolves during 2.2.1: open after-action window;
/// auto-loop flag from remaining Seat actions.
pub fn on_action_completed(snap: &mut Snapshot) -> Result<(), FrameworkError> {
    if !is_action_phase(snap) {
        return Err(FrameworkError::NotInActionPhase);
    }
    let active = snap.data.framework.active_investigator_id.clone();
    let remaining = snap
        .data
        .seats
        .get(&active)
        .map(|s| s.actions_remaining)
        .unwrap_or(0);
    let c = cursor_mut(snap);
    c.pending_action_loop = remaining > 0;
    c.waiting_player_window = true;
    c.pending_player_window = "PW_INV_AFTER_ACTION".into();
    Ok(())
}

/// Player confirms ending the turn early (or with actions left) → 2.2.2.
pub fn confirm_end_turn(snap: &mut Snapshot) -> Result<FwStep, FrameworkError> {
    if !is_action_phase(snap) {
        return Err(FrameworkError::NotInActionPhase);
    }
    {
        let c = cursor_mut(snap);
        c.waiting_player_window = false;
        c.pending_player_window.clear();
        c.pending_action_loop = false;
    }
    enter_step(snap, FwStep::Inv222TurnEnds);
    Ok(FwStep::Inv222TurnEnds)
}

/// System auto-detect: 0 actions remaining on the active seat → 2.2.2.
///
/// No-op (Ok(None)) when actions remain or not in action phase.
pub fn auto_detect_turn_end(snap: &mut Snapshot) -> Result<Option<FwStep>, FrameworkError> {
    if !is_action_phase(snap) {
        return Ok(None);
    }
    let active = snap.data.framework.active_investigator_id.clone();
    let remaining = snap
        .data
        .seats
        .get(&active)
        .map(|s| s.actions_remaining)
        .unwrap_or(0);
    if remaining > 0 {
        return Ok(None);
    }
    Ok(Some(confirm_end_turn(snap)?))
}

/// Drive until `UPKEEP_4_6` (auto-closes windows; ends turns via confirm).
pub fn run_round_to_end(snap: &mut Snapshot) -> Result<(), FrameworkError> {
    if cursor(snap).step.is_empty() {
        begin_round(snap);
    }
    loop {
        let step = FwStep::parse(&cursor(snap).step)
            .ok_or_else(|| FrameworkError::UnknownStep(cursor(snap).step.clone()))?;
        if step == FwStep::Upkeep46PhaseEnds && !cursor(snap).waiting_player_window {
            return Ok(());
        }
        if cursor(snap).waiting_player_window {
            close_player_window(snap);
            continue;
        }
        if step == FwStep::Upkeep46PhaseEnds {
            return Ok(());
        }
        if step == FwStep::Inv221TakeAction {
            confirm_end_turn(snap)?;
            continue;
        }
        advance(snap)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Snapshot;

    #[test]
    fn round_one_skips_mythos() {
        let mut snap = Snapshot::default();
        begin_round(&mut snap);
        assert_eq!(snap.data.framework.round, 1);
        assert!(snap.run.framework.skip_mythos);
        assert_eq!(snap.run.framework.step, "INV_2_1_PHASE_BEGINS");
        assert!(snap.run.framework.waiting_player_window);
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_INV_AFTER_PHASE_BEGIN"
        );
    }

    #[test]
    fn round_two_starts_at_mythos() {
        let mut snap = Snapshot::default();
        begin_round(&mut snap);
        close_player_window(&mut snap);
        // Finish round 1 quickly.
        run_round_to_end(&mut snap).unwrap();
        begin_round(&mut snap);
        assert_eq!(snap.data.framework.round, 2);
        assert!(!snap.run.framework.skip_mythos);
        assert_eq!(snap.run.framework.step, "MYTHOS_1_1_PHASE_BEGINS");
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_MYTHOS_AFTER_BEGIN"
        );
    }

    #[test]
    fn advance_blocked_while_window_open() {
        let mut snap = Snapshot::default();
        begin_round(&mut snap);
        assert_eq!(
            advance(&mut snap),
            Err(FrameworkError::WaitingPlayerWindow)
        );
        close_player_window(&mut snap);
        // No investigators seeded → skip turn loop to phase end.
        let next = advance(&mut snap).unwrap();
        assert_eq!(next, FwStep::Inv23PhaseEnds);
    }

    #[test]
    fn phase_order_round_two_includes_mythos_shell() {
        let mut snap = Snapshot::default();
        snap.data.framework.round = 1; // so next begin is round 2
        begin_round(&mut snap);
        let mut seen = vec![snap.run.framework.step.clone()];
        while snap.run.framework.step != "UPKEEP_4_6_PHASE_ENDS"
            || snap.run.framework.waiting_player_window
        {
            if snap.run.framework.waiting_player_window {
                close_player_window(&mut snap);
            }
            if snap.run.framework.step == "UPKEEP_4_6_PHASE_ENDS" {
                break;
            }
            if is_action_phase(&snap) {
                confirm_end_turn(&mut snap).unwrap();
                seen.push(snap.run.framework.step.clone());
                continue;
            }
            let s = advance(&mut snap).unwrap();
            seen.push(s.as_str().into());
        }
        assert_eq!(
            seen,
            [
                "MYTHOS_1_1_PHASE_BEGINS",
                "MYTHOS_1_2_PLACE_DOOM",
                "MYTHOS_1_3_CHECK_DOOM_THRESHOLD",
                "MYTHOS_1_4_DRAW_ENCOUNTER_EACH",
                "MYTHOS_1_5_PHASE_ENDS",
                "INV_2_1_PHASE_BEGINS",
                "INV_2_3_PHASE_ENDS",
                "ENEMY_3_1_PHASE_BEGINS",
                "ENEMY_3_2_HUNTER_PATROL_MOVE",
                "ENEMY_3_3_ENGAGED_ATTACKS",
                "ENEMY_3_4_PHASE_ENDS",
                "UPKEEP_4_1_PHASE_BEGINS",
                "UPKEEP_4_2_FLIP_MINI_CARDS",
                "UPKEEP_4_3_READY_EXHAUSTED",
                "UPKEEP_4_4_DRAW_AND_RESOURCE",
                "UPKEEP_4_5_CHECK_HAND_SIZE",
                "UPKEEP_4_6_PHASE_ENDS",
            ]
        );
    }

    #[test]
    fn begin_setup_starts_at_setup_01() {
        let mut snap = Snapshot::default();
        begin_setup(&mut snap);
        assert_eq!(snap.run.framework.step, "SETUP_01_CHOOSE_INVESTIGATORS");
        assert_eq!(snap.data.framework.round, 0);
        assert!(!snap.run.framework.waiting_player_window);
        let next = advance(&mut snap).unwrap();
        assert_eq!(next, FwStep::Setup02ApplyTrauma);
        let next = advance(&mut snap).unwrap();
        assert_eq!(next, FwStep::Setup03ChooseLeadInvestigator);
        assert_eq!(
            next.as_str(),
            crate::lead::SETUP_CHOOSE_LEAD_STEP
        );
    }

    #[test]
    fn setup_14_hands_off_to_round_one() {
        let mut snap = Snapshot::default();
        begin_setup(&mut snap);
        while snap.run.framework.step != "SETUP_14_GAME_BEGINS_ABOUT" {
            advance(&mut snap).unwrap();
        }
        let next = advance(&mut snap).unwrap();
        assert_eq!(next, FwStep::Inv21PhaseBegins);
        assert_eq!(snap.data.framework.round, 1);
        assert!(snap.run.framework.skip_mythos);
        assert_eq!(snap.run.framework.step, "INV_2_1_PHASE_BEGINS");
    }

    #[test]
    fn windows_open_at_mapped_steps() {
        let mut snap = Snapshot::default();
        snap.data.framework.round = 1;
        begin_round(&mut snap); // round 2 → mythos
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_MYTHOS_AFTER_BEGIN"
        );
        // Drive to 1.5
        while snap.run.framework.step != "MYTHOS_1_5_PHASE_ENDS" {
            close_and_advance(&mut snap).unwrap();
        }
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_MYTHOS_BEFORE_END"
        );
        close_and_advance(&mut snap).unwrap(); // → INV_2_1
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_INV_AFTER_PHASE_BEGIN"
        );
        // To enemy 3.2 (empty investigation turns)
        while snap.run.framework.step != "ENEMY_3_2_HUNTER_PATROL_MOVE" {
            if is_action_phase(&snap) {
                confirm_end_turn(&mut snap).unwrap();
                continue;
            }
            close_and_advance(&mut snap).unwrap();
        }
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_ENEMY_AFTER_MOVE"
        );
        while snap.run.framework.step != "UPKEEP_4_3_READY_EXHAUSTED" {
            close_and_advance(&mut snap).unwrap();
        }
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_UPKEEP_AFTER_READY"
        );
    }
}

#[cfg(test)]
mod step_body_tests {
    use super::*;
    use crate::characteristic::{DefinitionTable, PrintedProfile};
    use crate::encounter::EncounterCardFlags;
    use crate::intent::{commit, engagement_relation, Intent};
    use crate::seq::SeqRuntime;
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn card(id: &str, ty: CardType, owner: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: ty,
            owner_id: owner.into(),
            controller_id: id.into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn region(id: &str, place: &str, host_card: &str, host_player: &str, cards: Vec<&str>) -> Region {
        Region {
            id: id.into(),
            place: place.into(),
            host_card_id: host_card.into(),
            host_player_id: host_player.into(),
            card_ids: cards.into_iter().map(String::from).collect(),
            ..Region::default()
        }
    }

    fn board_for_bodies() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("inv1".into(), card("inv1", CardType::Investigator, "P1"));
        cards.insert("inv2".into(), card("inv2", CardType::Investigator, "P2"));
        cards.insert("agenda".into(), card("agenda", CardType::Agenda, "encounter"));
        cards.insert("agenda2".into(), card("agenda2", CardType::Agenda, "encounter"));
        cards.insert("L1".into(), card("L1", CardType::Location, "scenario"));
        cards.insert("E1".into(), {
            let mut e = card("E1", CardType::Enemy, "encounter");
            e.exhausted = true;
            e
        });
        cards.insert("T1".into(), card("T1", CardType::Treachery, "encounter"));
        cards.insert("T2".into(), card("T2", CardType::Treachery, "encounter"));
        cards.insert("asset1".into(), {
            let mut a = card("asset1", CardType::Asset, "P1");
            a.exhausted = true;
            a
        });
        cards.insert("c1".into(), card("c1", CardType::Event, "P1"));
        cards.insert("c2".into(), card("c2", CardType::Event, "P1"));
        cards.insert("c3".into(), card("c3", CardType::Event, "P1"));
        cards.insert("c4".into(), card("c4", CardType::Event, "P1"));
        cards.insert("c5".into(), card("c5", CardType::Event, "P1"));
        cards.insert("c6".into(), card("c6", CardType::Event, "P1"));
        cards.insert("c7".into(), card("c7", CardType::Event, "P1"));
        cards.insert("c8".into(), card("c8", CardType::Event, "P1"));
        cards.insert("c9".into(), card("c9", CardType::Event, "P1"));
        cards.insert("c10".into(), card("c10", CardType::Event, "P1"));

        let mut regions = BTreeMap::new();
        regions.insert(
            "agenda_tok".into(),
            region("agenda_tok", "tokens", "agenda", "", vec![]),
        );
        regions.insert(
            "agenda_cur".into(),
            region("agenda_cur", "current_agenda", "", "", vec!["agenda"]),
        );
        regions.insert(
            "agenda_deck".into(),
            Region {
                id: "agenda_deck".into(),
                place: "agenda_deck".into(),
                card_ids: vec!["agenda2".into()],
                shape: crate::world::RegionShape::Deck,
                ..Region::default()
            },
        );
        regions.insert(
            "agenda_rfg".into(),
            region("agenda_rfg", "removed", "", "", vec![]),
        );
        regions.insert(
            "threat".into(),
            region("threat", "threat_area", "inv1", "", vec!["E1"]),
        );
        regions.insert(
            "play".into(),
            region("play", "play_area", "", "P1", vec!["asset1"]),
        );
        regions.insert(
            "inv_tok".into(),
            region("inv_tok", "tokens", "inv1", "", vec![]),
        );
        regions.insert(
            "deck".into(),
            Region {
                id: "deck".into(),
                place: "deck".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["c10".into()],
                shape: crate::world::RegionShape::Deck,
                ..Region::default()
            },
        );
        regions.insert(
            "discard".into(),
            region("discard", "discard", "inv1", "", vec![]),
        );
        regions.insert(
            "hand".into(),
            region(
                "hand",
                "hand",
                "inv1",
                "",
                vec!["c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9"],
            ),
        );
        regions.insert(
            "hand2".into(),
            region("hand2", "hand", "inv2", "", vec![]),
        );
        regions.insert(
            "pool".into(),
            Region {
                id: "pool".into(),
                place: "resource_pool".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "enc_deck".into(),
            Region {
                id: "enc_deck".into(),
                place: "encounter_deck".into(),
                card_ids: vec!["T1".into(), "T2".into()],
                shape: crate::world::RegionShape::Deck,
                ..Region::default()
            },
        );
        regions.insert(
            "enc_discard".into(),
            region("enc_discard", "encounter_discard", "", "", vec![]),
        );
        regions.insert(
            "transit".into(),
            region("transit", "transit", "", "", vec![]),
        );
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into(), "inv2".into()],
                ..Region::default()
            },
        );

        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(0));
        seats.insert("inv2".into(), Seat::fresh(0));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap.data.framework.current_agenda_id = "agenda".into();
        let rel = engagement_relation("eng1", "E1", "E1", "inv1");
        commit(snap, &[Intent::FactInsert { relation: rel }])
            .unwrap()
            .0
    }

    fn inv_places() -> InvestigatorStepPlaces {
        InvestigatorStepPlaces::with_defaults(
            "inv1", "P1", "deck", "discard", "hand", "inv_tok", "pool",
        )
    }

    fn enc_places() -> EncounterStepPlaces {
        let mut flags = BTreeMap::new();
        flags.insert("T1".into(), EncounterCardFlags::default());
        flags.insert("T2".into(), EncounterCardFlags::default());
        let mut defs = DefinitionTable::default();
        defs.insert("T1", PrintedProfile::default());
        defs.insert("T2", PrintedProfile::default());
        EncounterStepPlaces {
            deck_region: "enc_deck".into(),
            discard_region: "enc_discard".into(),
            limbo_region: "transit".into(),
            flags,
            defs,
            ..EncounterStepPlaces::default()
        }
    }

    fn agenda_places() -> ActAgendaPlaces {
        ActAgendaPlaces {
            current_region: "agenda_cur".into(),
            deck_region: "agenda_deck".into(),
            removed_region: "agenda_rfg".into(),
            ..ActAgendaPlaces::default()
        }
    }

    fn step_ctx() -> StepCtx {
        StepCtx {
            agenda_tokens_region: "agenda_tok".into(),
            agenda_threshold: 99,
            agenda_has_objective: false,
            act_agenda: agenda_places(),
            investigators: vec![
                inv_places(),
                InvestigatorStepPlaces::with_defaults(
                    "inv2", "P2", "deck", "discard", "hand2", "inv_tok", "pool",
                ),
            ],
            enemy_damage: BTreeMap::new(),
            encounter: enc_places(),
            ..StepCtx::default()
        }
    }

    #[test]
    fn mythos_place_doom_and_threshold_advance() {
        let mut snap = board_for_bodies();
        let mut rt = SeqRuntime::new();
        let places = agenda_places();
        assert!(place_mythos_doom(&mut snap, &mut rt, "agenda_tok").unwrap());
        assert_eq!(doom_in_play(&snap), 1);
        let (adv, _, _) = check_doom_threshold(&mut snap, &mut rt, 2, false, &places).unwrap();
        assert!(!adv);
        place_mythos_doom(&mut snap, &mut rt, "agenda_tok").unwrap();
        assert_eq!(doom_in_play(&snap), 2);
        let (adv, cleared, rep) =
            check_doom_threshold(&mut snap, &mut rt, 2, false, &places).unwrap();
        assert!(adv);
        assert_eq!(cleared, 2);
        assert_eq!(doom_in_play(&snap), 0);
        assert!(rep.flipped);
        assert_eq!(rep.flipped_card_id, "agenda");
        assert_eq!(rep.promoted_card_id, "agenda2");
        assert!(rep.back_settled);
        assert_eq!(snap.data.board.cards["agenda"].face, Face::B);
        assert_eq!(snap.data.framework.current_agenda_id, "agenda2");
        assert!(snap.data.board.regions["agenda_rfg"]
            .card_ids
            .contains(&"agenda".to_string()));
        assert_eq!(
            snap.run.memory.get("agenda").and_then(|m| m.get("advanced")),
            Some(&"1".into())
        );
        assert_eq!(
            snap.run
                .memory
                .get("act_agenda")
                .and_then(|m| m.get("back_settled")),
            Some(&"1".into())
        );
    }

    #[test]
    fn mythos_1_4_draws_one_per_investigator_player_order() {
        let mut snap = board_for_bodies();
        let mut rt = SeqRuntime::new();
        let places = enc_places();
        let order = vec!["inv1".into(), "inv2".into()];
        let reps = draw_encounter_each(&mut snap, &mut rt, &order, &places).unwrap();
        assert_eq!(reps.len(), 2);
        assert_eq!(reps[0].0, "inv1");
        assert_eq!(reps[1].0, "inv2");
        assert_eq!(reps[0].1.drawn, vec!["T1".to_string()]);
        assert_eq!(reps[1].1.drawn, vec!["T2".to_string()]);
        // Treacheries finalize to encounter discard.
        assert!(snap.data.board.regions["enc_discard"]
            .card_ids
            .contains(&"T1".to_string()));
        assert!(snap.data.board.regions["enc_discard"]
            .card_ids
            .contains(&"T2".to_string()));
        assert!(snap.data.board.regions["enc_deck"].card_ids.is_empty());
    }

    #[test]
    fn ready_draw_resource_hand_size_and_enemy_3_3() {
        let mut snap = board_for_bodies();
        let readied = ready_all_in_play(&mut snap).unwrap();
        assert!(readied.contains(&"E1".into()));
        assert!(readied.contains(&"asset1".into()));
        assert!(!snap.data.board.cards["E1"].exhausted);
        assert!(!snap.data.board.cards["asset1"].exhausted);

        let places = vec![inv_places()];
        let (draws, resources) = upkeep_draw_and_resource(&mut snap, &places).unwrap();
        assert_eq!(draws, vec![("inv1".into(), 1)]);
        assert_eq!(resources, vec![("inv1".into(), 1)]);
        assert_eq!(snap.resources_of("P1"), 1);
        assert_eq!(snap.data.board.regions["hand"].card_ids.len(), 10);

        let discards = check_hand_size(&mut snap, &places, &DefinitionTable::default()).unwrap();
        assert_eq!(discards[0].1.len(), 2);
        assert_eq!(snap.data.board.regions["hand"].card_ids.len(), 8);
        assert_eq!(snap.data.board.regions["discard"].card_ids.len(), 2);

        let mut rt = SeqRuntime::new();
        let attacks = resolve_enemy_phase_attacks(
            &mut snap,
            &mut rt,
            &DefinitionTable::default(),
            &["inv1".into()],
            &|_| 2,
            &|_| 0,
        )
        .unwrap();
        assert_eq!(attacks.len(), 1);
        assert_eq!(attacks[0].damage_dealt, 2);
        assert_eq!(snap.token_on_card("inv1", "damage"), 2);
    }

    #[test]
    fn hand_size_skips_hidden_and_weakness_choose() {
        use crate::restriction::mount_hidden_keyword;
        use std::collections::BTreeSet;

        let mut snap = board_for_bodies();
        // Hand: 9 cards already; replace two with weakness + Hidden so excess=1 after no draw.
        // Force 10 cards with wkn + hidden near the end (old headless would pick those).
        snap.data.board.regions.get_mut("hand").unwrap().card_ids =
            vec![
                "c1".into(),
                "c2".into(),
                "c3".into(),
                "c4".into(),
                "c5".into(),
                "c6".into(),
                "c7".into(),
                "c8".into(),
                "c9".into(),
                "c10".into(),
            ];
        snap.data.board.regions.get_mut("deck").unwrap().card_ids.clear();
        // Repurpose c9 as weakness, c10 as Hidden encounter.
        snap.data.board.cards.get_mut("c9").unwrap().definition_id = "wkn".into();
        snap.data.board.cards.get_mut("c10").unwrap().definition_id = "hid".into();
        snap.data.board.cards.get_mut("c10").unwrap().owner_id = "encounter".into();
        snap.data.board.cards.get_mut("c10").unwrap().card_type = CardType::Treachery;

        let mut defs = DefinitionTable::default();
        defs.insert(
            "wkn",
            PrintedProfile {
                is_weakness: true,
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "hid",
            PrintedProfile {
                keywords: BTreeSet::from(["hidden".into()]),
                ..PrintedProfile::default()
            },
        );
        for id in ["c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8"] {
            defs.insert(id, PrintedProfile::default());
        }
        snap = mount_hidden_keyword(snap, &defs, None, "c10").unwrap();

        let places = vec![inv_places()];
        let discards = check_hand_size(&mut snap, &places, &defs).unwrap();
        // Excess 2; headless takes from end of *legal* pool → c8, c7 (not c10/c9).
        assert_eq!(discards[0].1, vec!["c8".to_string(), "c7".to_string()]);
        let hand = &snap.data.board.regions["hand"].card_ids;
        assert!(hand.contains(&"c9".into()), "weakness stays (choose)");
        assert!(hand.contains(&"c10".into()), "Hidden stays");
        assert_eq!(hand.len(), 8);
    }

    #[test]
    fn advance_resolving_runs_1_2_then_1_4_body() {
        let mut snap = board_for_bodies();
        snap.data.framework.round = 1;
        begin_round(&mut snap); // round 2 → mythos 1.1
        let mut rt = SeqRuntime::new();
        let ctx = step_ctx();
        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Mythos12PlaceDoom);
        assert!(rep.doom_placed);
        assert_eq!(doom_in_play(&snap), 1);

        // 1.2 → 1.3 (no advance)
        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Mythos13CheckDoomThreshold);
        assert!(!rep.agenda_advanced);

        // 1.3 → 1.4 first investigator; PW between drawers
        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Mythos14DrawEncounterEach);
        assert_eq!(rep.encounter_draws, vec![("inv1".into(), vec!["T1".into()])]);
        assert!(snap.run.framework.waiting_player_window);
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_MYTHOS_AFTER_ENCOUNTER_DRAW"
        );
        assert_eq!(
            snap.run.framework.investigators_remaining,
            vec!["inv2".to_string()]
        );

        // Close → second drawer; no PW after last
        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Mythos14DrawEncounterEach);
        assert_eq!(rep.encounter_draws, vec![("inv2".into(), vec!["T2".into()])]);
        assert!(!snap.run.framework.waiting_player_window);
        assert!(snap.run.framework.investigators_remaining.is_empty());
    }

    #[test]
    fn mythos_1_4_opens_pw_between_investigators() {
        let mut snap = board_for_bodies();
        snap.data.framework.round = 1;
        begin_round(&mut snap);
        sync_player_order(&mut snap, &["inv1".into(), "inv2".into()]);
        let mut rt = SeqRuntime::new();
        let ctx = step_ctx();
        // Land on 1.4
        while snap.run.framework.step != "MYTHOS_1_4_DRAW_ENCOUNTER_EACH" {
            let _ = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        }
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_MYTHOS_AFTER_ENCOUNTER_DRAW"
        );
        close_player_window(&mut snap);
        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Mythos14DrawEncounterEach);
        assert_eq!(rep.encounter_draws[0].0, "inv2");
        // Leave 1.4 → 1.5 before-end window
        let (step, _) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Mythos15PhaseEnds);
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_MYTHOS_BEFORE_END"
        );
    }

    #[test]
    fn enemy_3_3_opens_pw_between_investigator_attacks() {
        let mut snap = board_for_bodies();
        // Ready E1 (engaged with inv1) and add E2 engaged with inv2.
        snap.data.board.cards.insert("E2".into(), card("E2", CardType::Enemy, "encounter"));
        snap.data.board.regions.insert(
            "inv2_tok".into(),
            region("inv2_tok", "tokens", "inv2", "", vec![]),
        );
        let (next, _) = commit(
            snap.clone(),
            &[
                Intent::SetExhausted {
                    card_id: "E1".into(),
                    exhausted: false,
                },
                Intent::FactInsert {
                    relation: engagement_relation("eng2", "E2", "E2", "inv2"),
                },
            ],
        )
        .unwrap();
        snap = next;

        sync_player_order(&mut snap, &["inv1".into(), "inv2".into()]);
        enter_step(&mut snap, FwStep::Enemy33EngagedAttacks);
        assert_eq!(
            snap.run.framework.investigators_remaining,
            vec!["inv1".to_string(), "inv2".to_string()]
        );
        let mut rt = SeqRuntime::new();
        let mut ctx = step_ctx();
        ctx.enemy_damage.insert("E1".into(), 1);
        ctx.enemy_damage.insert("E2".into(), 1);
        let rep = resolve_current_step(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(rep.attacks.len(), 1);
        assert_eq!(rep.attacks[0].damage_dealt, 1);
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
        assert!(snap.run.framework.waiting_player_window);
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_ENEMY_BETWEEN_ATTACKS"
        );
        close_player_window(&mut snap);
        let step = advance(&mut snap).unwrap();
        assert_eq!(step, FwStep::Enemy33EngagedAttacks);
        let rep = resolve_current_step(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(rep.attacks.len(), 1);
        assert_eq!(rep.attacks[0].damage_dealt, 1);
        assert_eq!(snap.token_on_card("inv2", "damage"), 1);
        assert!(!snap.run.framework.waiting_player_window);
        let step = advance(&mut snap).unwrap();
        assert_eq!(step, FwStep::Enemy34PhaseEnds);
    }

    #[test]
    fn enemy_3_2_resolve_fires_hunter_mount_and_moves() {
        use crate::mount::{mount_keyword_hunter, mount_rules_builtins};
        use crate::world::Face;
        use std::collections::BTreeSet;

        let mut snap = board_for_bodies();
        // L1 ←→ L2; inv1 on L1; unengaged hunter E1 on L2 (not in threat).
        snap.data.board.cards.insert(
            "L2".into(),
            Card {
                id: "L2".into(),
                definition_id: "L2".into(),
                card_type: CardType::Location,
                owner_id: "scenario".into(),
                controller_id: "scenario".into(),
                face: Face::A,
                exhausted: false,
                connections: vec!["L1".into()],
            },
        );
        snap.data.board.cards.get_mut("L1").unwrap().connections = vec!["L2".into()];
        snap.data.board.cards.get_mut("E1").unwrap().exhausted = false;
        // Peel E1 off threat (board_for_bodies starts engaged-in-threat).
        snap.data.board.regions.get_mut("threat").unwrap().card_ids.clear();
        snap.data.board.regions.insert(
            "on2".into(),
            Region {
                id: "on2".into(),
                place: "on".into(),
                host_card_id: "L2".into(),
                card_ids: vec!["E1".into()],
                ..Region::default()
            },
        );
        // Drop engagement fact if any (board starts with eng1).
        snap.data.facts.relations.clear();

        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["hunter".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut mounts = crate::mount::MountTable::new();
        mount_rules_builtins(&mut mounts);
        mount_keyword_hunter(&mut mounts, "E1");

        let mut ctx = step_ctx();
        ctx.mounts = mounts;
        ctx.defs = defs;

        enter_step(&mut snap, FwStep::Enemy32HunterPatrolMove);
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_ENEMY_AFTER_MOVE"
        );
        let mut rt = SeqRuntime::new();
        let rep = resolve_current_step(&mut snap, &mut rt, &ctx).unwrap();
        let fire = rep.enemy_3_2.expect("3.2 fire report");
        assert!(
            fire.hunter_moved.iter().any(|id| id == "E1"),
            "hunter should move via mount fire: {fire:?}"
        );
        // Left L2; after colocation auto-engage, E1 sits in threat (not on `on`).
        assert!(!snap
            .data
            .board
            .regions
            .get("on2")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(snap.is_engaged_with("E1", "inv1"));
        assert!(fire.fired.iter().any(|id| id == "rules.auto_engage"));
        assert!(snap
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn investigation_2_2_refills_actions_and_opens_before_action_window() {
        let mut snap = board_for_bodies();
        let mut rt = SeqRuntime::new();
        let ctx = step_ctx();
        sync_player_order(
            &mut snap,
            &["inv1".into(), "inv2".into()],
        );
        begin_round(&mut snap); // round 1 → INV_2_1
        assert_eq!(
            snap.run.framework.investigators_remaining,
            vec!["inv1".to_string(), "inv2".to_string()]
        );
        close_player_window(&mut snap);

        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Inv22TurnBegins);
        assert_eq!(rep.turn_started, Some("inv1".into()));
        assert_eq!(snap.data.framework.active_investigator_id, "inv1");
        assert_eq!(snap.data.seats["inv1"].actions_remaining, BASE_ACTIONS);
        assert_eq!(snap.run.framework.investigators_remaining, vec!["inv2".to_string()]);

        let (step, _) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Inv221TakeAction);
        assert!(snap.run.framework.waiting_player_window);
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_INV_BEFORE_ACTION"
        );
    }

    #[test]
    fn turn_rotation_player_confirm_then_auto_detect() {
        let mut snap = board_for_bodies();
        let mut rt = SeqRuntime::new();
        let ctx = step_ctx();
        sync_player_order(&mut snap, &["inv1".into(), "inv2".into()]);
        begin_round(&mut snap);
        close_player_window(&mut snap);
        // 2.1 → 2.2 (inv1 refill)
        advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        // 2.2 → 2.2.1
        advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert!(is_action_phase(&snap));

        // Player confirms end with actions still left.
        assert_eq!(snap.data.seats["inv1"].actions_remaining, 3);
        confirm_end_turn(&mut snap).unwrap();
        assert_eq!(snap.run.framework.step, "INV_2_2_2_TURN_ENDS");
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_INV_BEFORE_TURN_END"
        );
        // Resolve forfeit
        let rep = resolve_current_step(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(rep.actions_forfeited, Some(("inv1".into(), 3)));
        assert_eq!(snap.data.seats["inv1"].actions_remaining, 0);

        close_player_window(&mut snap);
        // → inv2 turn begins
        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Inv22TurnBegins);
        assert_eq!(rep.turn_started, Some("inv2".into()));
        assert_eq!(snap.data.seats["inv2"].actions_remaining, 3);

        advance_resolving(&mut snap, &mut rt, &ctx).unwrap(); // → 2.2.1
        // Spend all actions then auto-detect.
        snap.data.seats.get_mut("inv2").unwrap().actions_remaining = 0;
        let ended = auto_detect_turn_end(&mut snap).unwrap();
        assert_eq!(ended, Some(FwStep::Inv222TurnEnds));

        close_player_window(&mut snap);
        resolve_current_step(&mut snap, &mut rt, &ctx).unwrap();
        close_player_window(&mut snap);
        let (step, _) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Inv23PhaseEnds);
    }

    #[test]
    fn after_action_window_loops_or_ends() {
        let mut snap = board_for_bodies();
        let mut rt = SeqRuntime::new();
        let ctx = step_ctx();
        sync_player_order(&mut snap, &["inv1".into()]);
        begin_round(&mut snap);
        close_player_window(&mut snap);
        advance_resolving(&mut snap, &mut rt, &ctx).unwrap(); // 2.2
        advance_resolving(&mut snap, &mut rt, &ctx).unwrap(); // 2.2.1
        close_player_window(&mut snap);

        // Spend 1 → after-action with loop.
        snap.data.seats.get_mut("inv1").unwrap().actions_remaining = 2;
        on_action_completed(&mut snap).unwrap();
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_INV_AFTER_ACTION"
        );
        assert!(snap.run.framework.pending_action_loop);
        close_player_window(&mut snap);
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_INV_BEFORE_ACTION"
        );
        assert_eq!(snap.run.framework.step, "INV_2_2_1_TAKE_ACTION");

        // Last action → after-action without loop → 2.2.2
        close_player_window(&mut snap);
        snap.data.seats.get_mut("inv1").unwrap().actions_remaining = 0;
        on_action_completed(&mut snap).unwrap();
        assert!(!snap.run.framework.pending_action_loop);
        close_player_window(&mut snap);
        assert_eq!(snap.run.framework.step, "INV_2_2_2_TURN_ENDS");
    }

    #[test]
    fn setup_03_resolves_lead_random_and_rotates_order() {
        let mut snap = board_for_bodies();
        // Pre-seed cursor order so Lead rotate is observable.
        sync_player_order(
            &mut snap,
            &["inv1".into(), "inv2".into()],
        );
        let mut rt = SeqRuntime::new();
        let mut ctx = step_ctx();
        ctx.lead_seed = 7;
        begin_setup(&mut snap);
        assert_eq!(snap.run.framework.step, "SETUP_01_CHOOSE_INVESTIGATORS");

        // Shell advance to SETUP_02, then resolve into SETUP_03.
        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Setup02ApplyTrauma);
        assert!(rep.lead.is_none());

        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Setup03ChooseLeadInvestigator);
        let lead = rep.lead.expect("SETUP_03 assigns Lead");
        assert!(lead.changed);
        assert!(!lead.lead_id.is_empty());
        assert_eq!(lead.source, "setup:random");
        assert_eq!(crate::lead::current_lead(&snap), lead.lead_id);
        assert_eq!(snap.run.framework.player_order[0], lead.lead_id);
        assert_eq!(
            snap.run.framework.step,
            crate::lead::SETUP_CHOOSE_LEAD_STEP
        );

        // Same seed → same Lead (direct resolve on a fresh setup cursor).
        let mut again = board_for_bodies();
        sync_player_order(
            &mut again,
            &["inv1".into(), "inv2".into()],
        );
        begin_setup(&mut again);
        while again.run.framework.step != "SETUP_03_CHOOSE_LEAD_INVESTIGATOR" {
            advance(&mut again).unwrap();
        }
        let rep2 = resolve_current_step(&mut again, &mut rt, &ctx).unwrap();
        assert_eq!(
            rep2.lead.as_ref().map(|l| l.lead_id.as_str()),
            Some(lead.lead_id.as_str())
        );
    }

    #[test]
    fn setup_03_no_candidates_errors() {
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let mut ctx = StepCtx::default();
        ctx.lead_seed = 1;
        begin_setup(&mut snap);
        while snap.run.framework.step != "SETUP_03_CHOOSE_LEAD_INVESTIGATOR" {
            advance(&mut snap).unwrap();
        }
        let err = resolve_current_step(&mut snap, &mut rt, &ctx).unwrap_err();
        assert!(matches!(
            err,
            StepBodyError::Lead(crate::lead::LeadError::NoCandidates)
        ));
    }

    #[test]
    fn advance_resolving_drives_framework_player_window() {
        use crate::initiation_pool::{InitiationCandidate, InitiationEntry};
        use crate::response::AbilityResponseMode;

        let mut snap = board_for_bodies();
        sync_player_order(&mut snap, &["inv1".into(), "inv2".into()]);
        begin_round(&mut snap); // INV_2_1 + PW_INV_AFTER_PHASE_BEGIN
        assert!(snap.run.framework.waiting_player_window);
        assert_eq!(
            snap.run.framework.pending_player_window,
            "PW_INV_AFTER_PHASE_BEGIN"
        );

        let mut rt = SeqRuntime::new();
        rt.player_window_opts.default_join = AbilityResponseMode::AutoJoin;
        rt.initiation_registry.insert(InitiationEntry::trace(
            InitiationCandidate::free_triggered("fw_free", "inv1", ""),
        ));
        let ctx = step_ctx();

        // Drive fires InitiationPool then advances past 2.1.
        let (step, _) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Inv22TurnBegins);
        assert_eq!(rt.fire_log, vec!["fw_free".to_string()]);
        assert!(!snap.run.framework.waiting_player_window);
    }
}
