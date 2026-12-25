//! World Clock cursors (fp-cursor). Default order lives in Catalog / zippers;
//! live progress is named-step or phase-envelope identity on [`crate::world::Framework`].
//!
//! Moving a cursor is an effect landing only when the next item changes.
//! Procedure self-advance does not count as CREATED.

use crate::named::skill_test_step;
use crate::world::Snapshot;

pub const ROUND_MYTHOS: &str = "seq.mythos";
pub const ROUND_INVESTIGATION: &str = "seq.investigation";
pub const ROUND_ENEMY: &str = "seq.enemy";
pub const ROUND_UPKEEP: &str = "seq.upkeep";

pub const SKILL_TEST_ORDER: &[&str] = &[
    skill_test_step::BEGIN,
    skill_test_step::COMMIT,
    skill_test_step::REVEAL,
    skill_test_step::APPLY_SYMBOLS,
    skill_test_step::DETERMINE_SKILL,
    skill_test_step::DETERMINE_SUCCESS,
    skill_test_step::APPLY_RESULTS,
    skill_test_step::END,
];

pub const ROUND_ORDER: &[&str] = &[
    ROUND_MYTHOS,
    ROUND_INVESTIGATION,
    ROUND_ENEMY,
    ROUND_UPKEEP,
];

/// Next skill-test named step after `current`, skipping completed / skipped items.
pub fn skill_test_next(snap: &Snapshot) -> Option<&'static str> {
    let cur = snap.data.framework.skill_test_cursor.as_str();
    let idx = SKILL_TEST_ORDER.iter().position(|s| *s == cur)?;
    SKILL_TEST_ORDER.get(idx + 1).copied()
}

/// Move the skill-test cursor to a named step. Returns true when the next item
/// changes (effect landing). Step numbers are rejected.
pub fn move_skill_test_cursor(snap: &mut Snapshot, target: &str) -> bool {
    if target.starts_with("ST_") || target.starts_with("st_") {
        return false;
    }
    if !SKILL_TEST_ORDER.contains(&target) {
        return false;
    }
    let before = skill_test_next(snap);
    if snap.data.framework.skill_test_cursor == target {
        return false;
    }
    snap.data.framework.skill_test_cursor = target.into();
    if let Some(st) = snap.run.skill_tests.last_mut() {
        st.st_step = target.into();
    }
    skill_test_next(snap) != before || snap.data.framework.skill_test_cursor != before.unwrap_or("")
}

/// Skip the current phase: round cursor moves to the next phase envelope.
/// The skipped phase never begins or ends.
pub fn skip_current_phase(snap: &mut Snapshot) -> bool {
    let cur = snap.data.framework.round_cursor.as_str();
    let Some(idx) = ROUND_ORDER.iter().position(|p| *p == cur) else {
        return false;
    };
    let next = ROUND_ORDER.get(idx + 1).copied().unwrap_or("");
    if next.is_empty() || next == cur {
        return false;
    }
    snap.data.framework.round_cursor = next.into();
    snap.data.framework.phase_cursor.clear();
    true
}

/// After a phase ends, move the round cursor back to that phase envelope begin.
pub fn repeat_phase(snap: &mut Snapshot, phase: &str) -> bool {
    if !ROUND_ORDER.contains(&phase) {
        return false;
    }
    if snap.data.framework.round_cursor == phase {
        return false;
    }
    snap.data.framework.round_cursor = phase.into();
    snap.data.framework.phase_cursor = "phase_begins".into();
    true
}

pub fn write_skill_test_cursor(snap: &mut Snapshot, step: &str) {
    snap.data.framework.skill_test_cursor = step.into();
}

pub fn write_round_cursors(snap: &mut Snapshot, round_cursor: &str, phase_cursor: &str) {
    snap.data.framework.round_cursor = round_cursor.into();
    snap.data.framework.phase_cursor = phase_cursor.into();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Snapshot;

    #[test]
    fn first_round_points_at_investigation() {
        let mut snap = Snapshot::default();
        crate::framework::begin_round(&mut snap);
        assert_eq!(snap.data.framework.round_cursor, ROUND_INVESTIGATION);
        assert_eq!(snap.data.framework.phase_cursor, "phase_begins");
    }

    #[test]
    fn skip_phase_moves_cursor_without_entering() {
        let mut snap = Snapshot::default();
        crate::framework::begin_round(&mut snap);
        // Round 2 starts at mythos.
        crate::framework::close_player_window(&mut snap);
        crate::framework::run_round_to_end(&mut snap).unwrap();
        crate::framework::begin_round(&mut snap);
        assert_eq!(snap.data.framework.round_cursor, ROUND_MYTHOS);
        crate::framework::skip_current_phase(&mut snap).unwrap();
        assert_eq!(snap.data.framework.round_cursor, ROUND_INVESTIGATION);
        assert_eq!(snap.run.framework.step, "INV_2_1_PHASE_BEGINS");
        assert_ne!(snap.run.framework.step, "MYTHOS_1_5_PHASE_ENDS");
    }

    #[test]
    fn skill_test_rejects_step_numbers() {
        let mut snap = Snapshot::default();
        crate::skill_test::begin(
            &mut snap,
            crate::skill_test::SkillTestRequest {
                test_id: "t".into(),
                investigator_id: "inv".into(),
                skill: "willpower".into(),
                difficulty: 2,
                base_skill: 3,
            },
        );
        assert_eq!(snap.data.framework.skill_test_cursor, skill_test_step::BEGIN);
        assert!(!move_skill_test_cursor(&mut snap, "ST_3_REVEAL"));
        assert!(move_skill_test_cursor(&mut snap, skill_test_step::REVEAL));
        assert_eq!(snap.data.framework.skill_test_cursor, skill_test_step::REVEAL);
    }
}
