//! Round framework phase cursor (AHLP-26 P3 · design/00 · 02).
//!
//! Thin zipper: Mythos → Investigation → Enemy → Upkeep with empty step shells
//! (no doom / encounter draw / ready / hand-size side effects). Player Window is
//! a focus flag only — no InitiationPool / UI. Round 1 skips Mythos.
//!
//! Investigation turn loop (`INV_2_2_*`) is out of this cut: after `INV_2_1`
//! the cursor advances to `INV_2_3`.

use crate::world::{FrameworkCursor, Snapshot};

/// Grimoire round FrameworkStep ids (not Setup / ST).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FwStep {
    Mythos11PhaseBegins,
    Mythos12PlaceDoom,
    Mythos13CheckDoomThreshold,
    Mythos14DrawEncounterEach,
    Mythos15PhaseEnds,
    Inv21PhaseBegins,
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
}

impl FwStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mythos11PhaseBegins => "MYTHOS_1_1_PHASE_BEGINS",
            Self::Mythos12PlaceDoom => "MYTHOS_1_2_PLACE_DOOM",
            Self::Mythos13CheckDoomThreshold => "MYTHOS_1_3_CHECK_DOOM_THRESHOLD",
            Self::Mythos14DrawEncounterEach => "MYTHOS_1_4_DRAW_ENCOUNTER_EACH",
            Self::Mythos15PhaseEnds => "MYTHOS_1_5_PHASE_ENDS",
            Self::Inv21PhaseBegins => "INV_2_1_PHASE_BEGINS",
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
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "MYTHOS_1_1_PHASE_BEGINS" => Self::Mythos11PhaseBegins,
            "MYTHOS_1_2_PLACE_DOOM" => Self::Mythos12PlaceDoom,
            "MYTHOS_1_3_CHECK_DOOM_THRESHOLD" => Self::Mythos13CheckDoomThreshold,
            "MYTHOS_1_4_DRAW_ENCOUNTER_EACH" => Self::Mythos14DrawEncounterEach,
            "MYTHOS_1_5_PHASE_ENDS" => Self::Mythos15PhaseEnds,
            "INV_2_1_PHASE_BEGINS" => Self::Inv21PhaseBegins,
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
            _ => return None,
        })
    }

    fn next(self) -> Self {
        match self {
            Self::Mythos11PhaseBegins => Self::Mythos12PlaceDoom,
            Self::Mythos12PlaceDoom => Self::Mythos13CheckDoomThreshold,
            Self::Mythos13CheckDoomThreshold => Self::Mythos14DrawEncounterEach,
            Self::Mythos14DrawEncounterEach => Self::Mythos15PhaseEnds,
            Self::Mythos15PhaseEnds => Self::Inv21PhaseBegins,
            // Thin: skip INV_2_2 turn loop.
            Self::Inv21PhaseBegins => Self::Inv23PhaseEnds,
            Self::Inv23PhaseEnds => Self::Enemy31PhaseBegins,
            Self::Enemy31PhaseBegins => Self::Enemy32HunterPatrolMove,
            Self::Enemy32HunterPatrolMove => Self::Enemy33EngagedAttacks,
            Self::Enemy33EngagedAttacks => Self::Enemy34PhaseEnds,
            Self::Enemy34PhaseEnds => Self::Upkeep41PhaseBegins,
            Self::Upkeep41PhaseBegins => Self::Upkeep42FlipMiniCards,
            Self::Upkeep42FlipMiniCards => Self::Upkeep43ReadyExhausted,
            Self::Upkeep43ReadyExhausted => Self::Upkeep44DrawAndResource,
            Self::Upkeep44DrawAndResource => Self::Upkeep45CheckHandSize,
            Self::Upkeep45CheckHandSize => Self::Upkeep46PhaseEnds,
            // Upkeep end → caller `begin_round` for next round (not auto).
            Self::Upkeep46PhaseEnds => Self::Upkeep46PhaseEnds,
        }
    }

    fn window_after_enter(self) -> Option<&'static str> {
        match self {
            Self::Mythos11PhaseBegins => Some("PW_MYTHOS_AFTER_BEGIN"),
            Self::Mythos15PhaseEnds => Some("PW_MYTHOS_BEFORE_END"),
            Self::Inv21PhaseBegins => Some("PW_INV_AFTER_PHASE_BEGIN"),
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
}

fn cursor(snap: &Snapshot) -> &FrameworkCursor {
    &snap.run.framework
}

fn cursor_mut(snap: &mut Snapshot) -> &mut FrameworkCursor {
    &mut snap.run.framework
}

fn enter_step(snap: &mut Snapshot, step: FwStep) {
    let step_s = step.as_str();
    let window = step.window_after_enter();
    snap.run.timing_phase = step_s.into();
    let c = cursor_mut(snap);
    c.step = step_s.into();
    if let Some(w) = window {
        c.waiting_player_window = true;
        c.pending_player_window = w.into();
    } else {
        c.waiting_player_window = false;
        c.pending_player_window.clear();
    }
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
    }
    let start = if skip {
        FwStep::Inv21PhaseBegins
    } else {
        FwStep::Mythos11PhaseBegins
    };
    enter_step(snap, start);
}

/// Advance one framework step. No-op side effects this cut (Mythos empty shell).
pub fn advance(snap: &mut Snapshot) -> Result<FwStep, FrameworkError> {
    let c = cursor(snap);
    if c.step.is_empty() {
        return Err(FrameworkError::RoundNotStarted);
    }
    if c.waiting_player_window {
        return Err(FrameworkError::WaitingPlayerWindow);
    }
    let step = FwStep::parse(&c.step).ok_or_else(|| FrameworkError::UnknownStep(c.step.clone()))?;
    if step == FwStep::Upkeep46PhaseEnds {
        return Err(FrameworkError::RoundAlreadyEnded);
    }
    let next = step.next();
    enter_step(snap, next);
    Ok(next)
}

/// Close the open Player Window focus and clear the waiting flag.
pub fn close_player_window(snap: &mut Snapshot) {
    let c = cursor_mut(snap);
    c.waiting_player_window = false;
    c.pending_player_window.clear();
}

/// Close window (if any) then advance. Convenient for headless drive.
pub fn close_and_advance(snap: &mut Snapshot) -> Result<FwStep, FrameworkError> {
    close_player_window(snap);
    advance(snap)
}

/// Drive until `UPKEEP_4_6` (auto-closes windows). Leaves cursor on round end.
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
        }
        if step == FwStep::Upkeep46PhaseEnds {
            return Ok(());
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
        // To enemy 3.2
        while snap.run.framework.step != "ENEMY_3_2_HUNTER_PATROL_MOVE" {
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
