//! Basic action kernels (AHLP-26 P5).
//!
//! Thin cut: spend action → (AOO stub) → nest skill-test / move.
//! Fight / Investigate / Evade nest [`crate::skill_test`]; Move uses
//! `seq.effect.move` shape (`move` respects connections; `move_to` ignores).

use crate::intent::{commit, Intent};
use crate::skill_test::{self, SkillTestError, SkillTestRequest};
use crate::world::{CardType, DirectivePayload, PolicyBody, SkillTest, Snapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    /// Narrow move — must be connected.
    Move,
    /// Move to a location — ignore connections.
    MoveTo,
}

#[derive(Clone, Debug)]
pub struct MoveSpec {
    pub subject_id: String,
    pub from_region: String,
    pub to_region: String,
    pub destination_location_id: String,
    pub kind: MoveKind,
}

#[derive(Clone, Debug)]
pub struct ActionSkillSpec {
    pub investigator_id: String,
    /// Seat key (usually investigator card id).
    pub seat_id: String,
    pub skill: String,
    pub difficulty: i32,
    pub base_skill: i32,
    pub test_id: String,
    /// Spend 1 action (basic action shell). False = free / nested effect entry.
    pub spend_action: bool,
    /// Fight target enemy. Empty = skip eligibility (nested / legacy callers).
    /// When set, must be in [`crate::eligibility::fight_target_candidates`].
    pub target_enemy_id: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActionReport {
    pub spent_action: bool,
    pub aoo_stubbed: bool,
    pub aoo_skipped: bool,
    pub moved: bool,
    pub test_success: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionError {
    MissingSeat(String),
    NoActionsRemaining,
    MissingCard(String),
    MissingRegion(String),
    NotConnected {
        from: String,
        to: String,
    },
    SubjectNotAtFrom,
    /// Fight target not in Eligibility candidate set (e.g. Aloof unengaged).
    IneligibleFightTarget(String),
    Commit(crate::intent::CommitError),
    SkillTest(SkillTestError),
    Attack(crate::attack::AttackError),
}

fn spend_action_intent(snap: &Snapshot, seat_id: &str) -> Result<Intent, ActionError> {
    let seat = snap
        .data
        .seats
        .get(seat_id)
        .ok_or_else(|| ActionError::MissingSeat(seat_id.into()))?;
    if seat.actions_remaining < 1 {
        return Err(ActionError::NoActionsRemaining);
    }
    Ok(Intent::SetSeatActions {
        investigator_id: seat_id.into(),
        actions_remaining: seat.actions_remaining - 1,
    })
}

/// Divert `SkipAoo` for subject (thin: any matching policy).
pub fn read_skip_aoo(snap: &Snapshot, subject_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::SkipAoo {
                subject_id: sid, ..
            },
        } => sid.is_empty() || sid == subject_id,
        _ => false,
    })
}

fn pay_shell(
    mut snap: Snapshot,
    seat_id: &str,
    subject_id: &str,
    spend: bool,
) -> Result<(Snapshot, ActionReport), ActionError> {
    let mut report = ActionReport::default();
    if spend {
        let pay = spend_action_intent(&snap, seat_id)?;
        let (next, _) = commit(snap, &[pay]).map_err(ActionError::Commit)?;
        snap = next;
        report.spent_action = true;
        // INIT_2B-shaped: SkipAoo Divert, else caller may nest via resolve_aoo.
        if read_skip_aoo(&snap, subject_id) {
            report.aoo_skipped = true;
        } else {
            report.aoo_stubbed = true; // flag: brick reached; nest when using action_*_with_aoo
        }
    }
    Ok((snap, report))
}

/// Spend action → nest AOO → continue with prebuilt effect snap transformer.
pub fn pay_and_aoo(
    snap: Snapshot,
    rt: &mut crate::seq::SeqRuntime,
    seat_id: &str,
    subject_id: &str,
    damage_of: &dyn Fn(&str) -> i32,
) -> Result<(Snapshot, ActionReport, crate::attack::AooReport), ActionError> {
    let (mut snap, mut report) = pay_shell(snap, seat_id, subject_id, true)?;
    let aoo = if report.aoo_skipped {
        crate::attack::AooReport {
            checked: true,
            skipped_divert: true,
            ..crate::attack::AooReport::default()
        }
    } else if report.aoo_stubbed {
        crate::attack::resolve_aoo(&mut snap, rt, subject_id, damage_of)
            .map_err(ActionError::Attack)?
    } else {
        crate::attack::AooReport::default()
    };
    if !aoo.attacks.is_empty() {
        report.aoo_stubbed = false;
    }
    Ok((snap, report, aoo))
}

fn locations_connected(snap: &Snapshot, from_loc: &str, to_loc: &str) -> Result<bool, ActionError> {
    let from = snap
        .data
        .board
        .cards
        .get(from_loc)
        .ok_or_else(|| ActionError::MissingCard(from_loc.into()))?;
    let to = snap
        .data
        .board
        .cards
        .get(to_loc)
        .ok_or_else(|| ActionError::MissingCard(to_loc.into()))?;
    Ok(from.connections.iter().any(|c| c == to_loc)
        || to.connections.iter().any(|c| c == from_loc))
}

/// `seq.effect.move` / `move_to` kernel (no action spend).
pub fn effect_move(snap: Snapshot, spec: &MoveSpec) -> Result<(Snapshot, ActionReport), ActionError> {
    if snap.data.board.regions.get(&spec.from_region).is_none() {
        return Err(ActionError::MissingRegion(spec.from_region.clone()));
    }
    if snap.data.board.regions.get(&spec.to_region).is_none() {
        return Err(ActionError::MissingRegion(spec.to_region.clone()));
    }
    let from_reg = &snap.data.board.regions[&spec.from_region];
    if !from_reg.card_ids.iter().any(|id| id == &spec.subject_id) {
        return Err(ActionError::SubjectNotAtFrom);
    }
    if spec.kind == MoveKind::Move {
        let from_loc = snap
            .location_of(&spec.subject_id)
            .cloned()
            .unwrap_or_else(|| from_reg.host_card_id.clone());
        if !locations_connected(&snap, &from_loc, &spec.destination_location_id)? {
            return Err(ActionError::NotConnected {
                from: from_loc,
                to: spec.destination_location_id.clone(),
            });
        }
    }
    let (snap, _) = commit(
        snap,
        &[Intent::MoveCard {
            card_id: spec.subject_id.clone(),
            from_region: spec.from_region.clone(),
            to_region: spec.to_region.clone(),
        }],
    )
    .map_err(ActionError::Commit)?;
    Ok((
        snap,
        ActionReport {
            moved: true,
            ..ActionReport::default()
        },
    ))
}

/// Basic Move action: spend action → AOO stub → effect move.
pub fn action_move(
    snap: Snapshot,
    seat_id: &str,
    spec: &MoveSpec,
) -> Result<(Snapshot, ActionReport), ActionError> {
    let (snap, mut report) = pay_shell(snap, seat_id, &spec.subject_id, true)?;
    let (snap, move_rep) = effect_move(snap, spec)?;
    report.moved = move_rep.moved;
    Ok((snap, report))
}

fn nest_skill_action(
    snap: Snapshot,
    spec: &ActionSkillSpec,
) -> Result<(Snapshot, ActionReport, SkillTest), ActionError> {
    let (mut snap, mut report) =
        pay_shell(snap, &spec.seat_id, &spec.investigator_id, spec.spend_action)?;
    let st = skill_test::run_linear(
        &mut snap,
        SkillTestRequest {
            test_id: spec.test_id.clone(),
            investigator_id: spec.investigator_id.clone(),
            skill: spec.skill.clone(),
            difficulty: spec.difficulty,
            base_skill: spec.base_skill,
        },
    )
    .map_err(ActionError::SkillTest)?
    .clone();
    report.test_success = st.success;
    let _ = skill_test::pop_ended(&mut snap);
    Ok((snap, report, st))
}

/// `seq.action.fight` → nest combat skill test.
///
/// When [`ActionSkillSpec::target_enemy_id`] is set, Eligibility must admit it
/// ([`crate::eligibility::is_fight_target_candidate`]) before the shell pays.
pub fn action_fight(
    snap: Snapshot,
    spec: &ActionSkillSpec,
) -> Result<(Snapshot, ActionReport, SkillTest), ActionError> {
    let mut spec = spec.clone();
    if spec.skill.is_empty() {
        spec.skill = "combat".into();
    }
    if !spec.target_enemy_id.is_empty()
        && !crate::eligibility::is_fight_target_candidate(
            &snap,
            &spec.investigator_id,
            &spec.target_enemy_id,
        )
    {
        return Err(ActionError::IneligibleFightTarget(
            spec.target_enemy_id.clone(),
        ));
    }
    nest_skill_action(snap, &spec)
}

/// `seq.action.investigate` → nest intellect skill test.
pub fn action_investigate(
    snap: Snapshot,
    spec: &ActionSkillSpec,
) -> Result<(Snapshot, ActionReport, SkillTest), ActionError> {
    let mut spec = spec.clone();
    if spec.skill.is_empty() {
        spec.skill = "intellect".into();
    }
    nest_skill_action(snap, &spec)
}

/// `seq.action.evade` → nest agility skill test（躲避尝试）.
/// 成功后果另 nest `seq.effect.evade` mode=attempt；卡面执行体用 [`crate::evade::automatically_evade`]。
pub fn action_evade(
    snap: Snapshot,
    spec: &ActionSkillSpec,
) -> Result<(Snapshot, ActionReport, SkillTest), ActionError> {
    let mut spec = spec.clone();
    if spec.skill.is_empty() {
        spec.skill = "agility".into();
    }
    nest_skill_action(snap, &spec)
}

/// Ensure destination card is a location (thin guard for callers).
pub fn is_location(snap: &Snapshot, location_id: &str) -> bool {
    snap.data
        .board
        .cards
        .get(location_id)
        .map(|c| c.card_type == CardType::Location)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{
        Board, Card, CardType, DirectivePayload, Face, InfoShell, Policy, PolicyBody, Region, Seat,
        Subject,
    };
    use std::collections::BTreeMap;

    fn two_loc_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "L1".into(),
            Card {
                id: "L1".into(),
                definition_id: "L1".into(),
                card_type: CardType::Location,
                owner_id: "scenario".into(),
                controller_id: "scenario".into(),
                face: Face::A,
                exhausted: false,
                connections: vec!["L2".into()],
            },
        );
        cards.insert(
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
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                definition_id: "inv1".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "on2".into(),
            Region {
                id: "on2".into(),
                place: "on".into(),
                host_card_id: "L2".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap
    }

    #[test]
    fn move_action_spends_and_relocates() {
        let snap = two_loc_snap();
        let (out, rep) = action_move(
            snap,
            "inv1",
            &MoveSpec {
                subject_id: "inv1".into(),
                from_region: "on1".into(),
                to_region: "on2".into(),
                destination_location_id: "L2".into(),
                kind: MoveKind::Move,
            },
        )
        .unwrap();
        assert!(rep.spent_action);
        assert!(rep.aoo_stubbed);
        assert!(rep.moved);
        assert_eq!(out.data.seats["inv1"].actions_remaining, 2);
        assert!(out
            .data
            .board
            .regions
            .get("on2")
            .unwrap()
            .card_ids
            .contains(&"inv1".into()));
    }

    #[test]
    fn move_rejects_unconnected() {
        let mut snap = two_loc_snap();
        snap.data.board.cards.get_mut("L1").unwrap().connections.clear();
        snap.data.board.cards.get_mut("L2").unwrap().connections.clear();
        let err = action_move(
            snap,
            "inv1",
            &MoveSpec {
                subject_id: "inv1".into(),
                from_region: "on1".into(),
                to_region: "on2".into(),
                destination_location_id: "L2".into(),
                kind: MoveKind::Move,
            },
        )
        .unwrap_err();
        assert!(matches!(err, ActionError::NotConnected { .. }));
    }

    #[test]
    fn move_to_ignores_connections() {
        let mut snap = two_loc_snap();
        snap.data.board.cards.get_mut("L1").unwrap().connections.clear();
        snap.data.board.cards.get_mut("L2").unwrap().connections.clear();
        let (_, rep) = effect_move(
            snap,
            &MoveSpec {
                subject_id: "inv1".into(),
                from_region: "on1".into(),
                to_region: "on2".into(),
                destination_location_id: "L2".into(),
                kind: MoveKind::MoveTo,
            },
        )
        .unwrap();
        assert!(rep.moved);
    }

    #[test]
    fn fight_nests_skill_test() {
        let snap = two_loc_snap();
        let (out, rep, st) = action_fight(
            snap,
            &ActionSkillSpec {
                investigator_id: "inv1".into(),
                seat_id: "inv1".into(),
                skill: String::new(),
                difficulty: 0,
                base_skill: 2,
                test_id: "fight1".into(),
                spend_action: true,
                target_enemy_id: String::new(),
            },
        )
        .unwrap();
        assert!(rep.spent_action);
        assert_eq!(st.success, Some(true));
        assert_eq!(rep.test_success, Some(true));
        assert_eq!(out.data.seats["inv1"].actions_remaining, 2);
        assert!(out.run.skill_tests.is_empty());
    }

    #[test]
    fn fight_rejects_aloof_unengaged_target() {
        use crate::restriction::register_aloof;
        use crate::world::{Card, Face};

        let mut snap = two_loc_snap();
        snap.data.board.cards.insert(
            "E1".into(),
            Card {
                id: "E1".into(),
                definition_id: "E1".into(),
                card_type: CardType::Enemy,
                face: Face::A,
                ..Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("on1")
            .unwrap()
            .card_ids
            .push("E1".into());
        let snap = register_aloof(snap, "E1", "aloof:E1", "E1").unwrap();
        let err = action_fight(
            snap,
            &ActionSkillSpec {
                investigator_id: "inv1".into(),
                seat_id: "inv1".into(),
                skill: String::new(),
                difficulty: 0,
                base_skill: 2,
                test_id: "fight_aloof".into(),
                spend_action: true,
                target_enemy_id: "E1".into(),
            },
        )
        .unwrap_err();
        assert!(matches!(err, ActionError::IneligibleFightTarget(id) if id == "E1"));
    }

    #[test]
    fn skip_aoo_divert_marks_skipped() {
        let mut snap = two_loc_snap();
        let policy = Policy {
            shell: InfoShell {
                id: "skip".into(),
                source_card_id: "card".into(),
                subject: Subject::Bound {
                    card_id: "inv1".into(),
                },
                lifetime: "while_in_play".into(),
                bound_id: String::new(),
            },
            body: PolicyBody::DivertFlow {
                divert: DirectivePayload::SkipAoo {
                    drawer_id: String::new(),
                    drawn_card_id: String::new(),
                    subject_id: "inv1".into(),
                },
            },
        };
        snap.data.constraints.policies.insert("skip".into(), policy);
        let (_, rep) = action_move(
            snap,
            "inv1",
            &MoveSpec {
                subject_id: "inv1".into(),
                from_region: "on1".into(),
                to_region: "on2".into(),
                destination_location_id: "L2".into(),
                kind: MoveKind::Move,
            },
        )
        .unwrap();
        assert!(rep.aoo_skipped);
        assert!(!rep.aoo_stubbed);
    }
}
