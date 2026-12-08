//! Evade effect kernel + automatic-evade package (AHLP-62).
//!
//! Named flow: [`FLOW`] = `seq.effect.evade`.
//! Effect body = **simultaneous** exhaust ∥ break engagement (if engaged).
//! Group writes inline — do **not** nest `seq.effect.exhaust` (would open After
//! between exhaust and disengage).
//!
//! Entry modes (tags only — same settle body):
//! - [`EvadeMode::Attempt`] — successful evasion attempt (ST.7)
//! - [`EvadeMode::Automatic`] — **自动躲避** package: no skill test, ≠ auto-succeed attempt
//!
//! Terminology: 自动躲避 ≠ 躲避行动 (`seq.action.evade`) ≠ 躲避尝试 (skill test).

use crate::intent::{commit, Intent};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{CardType, RelationBody, Snapshot};

/// Catalog / nest id for the evade-effect kernel.
pub const FLOW: &str = "seq.effect.evade";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvadeMode {
    /// Successful evasion attempt → ST.7 consequence.
    Attempt,
    /// 自动躲避：卡面执行包装；无检定。
    Automatic,
}

impl EvadeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Attempt => "attempt",
            Self::Automatic => "automatic",
        }
    }

    /// Normalize aliases (`effect` / empty / unknown → Automatic).
    pub fn normalize(raw: &str) -> Self {
        match raw {
            "attempt" | "attempt_success" => Self::Attempt,
            _ => Self::Automatic,
        }
    }
}

#[derive(Clone, Debug)]
pub struct EvadeSpec {
    pub enemy_id: String,
    /// Optional investigator referent (reporting / attempt provenance).
    pub investigator_id: String,
    pub mode: EvadeMode,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EvadeReport {
    pub ok: bool,
    pub mode: Option<EvadeMode>,
    pub exhaust_changed: bool,
    pub disengaged: bool,
    /// Engagement relation ids cleared.
    pub cleared_engagements: Vec<String>,
    /// Moved enemy threat_area → location `on`.
    pub left_threat: bool,
    /// Physical or engagement write occurred (CREATED-shaped).
    pub created: bool,
    pub automatic: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvadeError {
    MissingEnemy(String),
    NotEnemy(String),
    NotInPlay(String),
    MissingRegion(String),
    Commit(crate::intent::CommitError),
    Seq(SeqError),
}

/// Current play locus of an enemy: (location_id, current_region_id).
fn enemy_play_region(snap: &Snapshot, enemy_id: &str) -> Option<(String, String)> {
    if let Some(loc) = snap.location_of(enemy_id) {
        let rid = snap.region_id_for_place(loc, "on")?.clone();
        return Some((loc.clone(), rid));
    }
    for region in snap.data.board.regions.values() {
        if region.place != "threat_area" {
            continue;
        }
        if !region.card_ids.iter().any(|id| id == enemy_id) {
            continue;
        }
        let inv = &region.host_card_id;
        let loc = snap.location_of(inv)?.clone();
        return Some((loc, region.id.clone()));
    }
    None
}

fn engagement_ids(snap: &Snapshot, enemy_id: &str) -> Vec<String> {
    snap.data
        .facts
        .relations
        .iter()
        .filter_map(|(id, r)| match &r.body {
            RelationBody::Engagement {
                enemy_id: e, ..
            } if e == enemy_id => Some(id.clone()),
            _ => None,
        })
        .collect()
}

/// Kernel body: simultaneous exhaust + disengage (no nest; no skill test).
pub fn evade_effect(
    snap: Snapshot,
    spec: &EvadeSpec,
) -> Result<(Snapshot, EvadeReport), EvadeError> {
    let enemy = snap
        .data
        .board
        .cards
        .get(&spec.enemy_id)
        .ok_or_else(|| EvadeError::MissingEnemy(spec.enemy_id.clone()))?;
    if enemy.card_type != CardType::Enemy {
        return Err(EvadeError::NotEnemy(spec.enemy_id.clone()));
    }
    let Some((location_id, from_region)) = enemy_play_region(&snap, &spec.enemy_id) else {
        return Err(EvadeError::NotInPlay(spec.enemy_id.clone()));
    };

    let mut intents: Vec<Intent> = Vec::new();
    let mut report = EvadeReport {
        mode: Some(spec.mode),
        automatic: spec.mode == EvadeMode::Automatic,
        ..EvadeReport::default()
    };

    // Exhaust (inline — never nest seq.effect.exhaust inside the group).
    if !enemy.exhausted {
        intents.push(Intent::SetExhausted {
            card_id: spec.enemy_id.clone(),
            exhausted: true,
        });
        report.exhaust_changed = true;
    }

    // Break engagement + leave threat area (same simultaneous package).
    let cleared = engagement_ids(&snap, &spec.enemy_id);
    let was_engaged = !cleared.is_empty();
    for id in &cleared {
        intents.push(Intent::CompanionRemove { id: id.clone() });
    }
    report.cleared_engagements = cleared;

    let on_region = snap
        .region_id_for_place(&location_id, "on")
        .ok_or_else(|| EvadeError::MissingRegion(format!("on@{location_id}")))?
        .clone();
    if was_engaged && from_region != on_region {
        intents.push(Intent::MoveCard {
            card_id: spec.enemy_id.clone(),
            from_region: from_region.clone(),
            to_region: on_region,
        });
        report.left_threat = true;
    }
    report.disengaged = was_engaged;

    if intents.is_empty() {
        // Already exhausted and unengaged — empty settle (ok, not CREATED).
        report.ok = true;
        report.created = false;
        return Ok((snap, report));
    }

    let (snap, _) = commit(snap, &intents).map_err(EvadeError::Commit)?;
    report.ok = true;
    report.created = report.exhaust_changed || report.disengaged;
    Ok((snap, report))
}

fn nest_or_run(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    spec: EvadeSpec,
) -> Result<EvadeReport, EvadeError> {
    let mut trigger = Trigger::new(FLOW);
    trigger
        .payload
        .insert("mode".into(), spec.mode.as_str().into());
    trigger
        .payload
        .insert("enemy_id".into(), spec.enemy_id.clone());
    if !spec.investigator_id.is_empty() {
        trigger
            .payload
            .insert("investigator_id".into(), spec.investigator_id.clone());
    }
    let nested = if rt.stack.is_empty() {
        rt.run(snap, trigger, RunOpts::default(), |snap, _rt| {
            match evade_effect(snap.clone(), &spec) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep)
                }
                Err(e) => Err(SeqError::Halt(format!("evade:{e:?}"))),
            }
        })
    } else {
        rt.nest(snap, trigger, RunOpts::default(), |snap, _rt| {
            match evade_effect(snap.clone(), &spec) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep)
                }
                Err(e) => Err(SeqError::Halt(format!("evade:{e:?}"))),
            }
        })
    };
    match nested {
        Ok(rep) => Ok(rep),
        Err(SeqError::Cancelled) => Ok(EvadeReport {
            ok: false,
            mode: Some(spec.mode),
            automatic: spec.mode == EvadeMode::Automatic,
            ..EvadeReport::default()
        }),
        Err(e) => Err(EvadeError::Seq(e)),
    }
}

/// Packaged **自动躲避**: nest/run [`FLOW`] with [`EvadeMode::Automatic`].
/// No skill test — ≠ auto-succeed evasion attempt; ≠ evade action shell.
pub fn automatically_evade(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    enemy_id: impl Into<String>,
    investigator_id: impl Into<String>,
) -> Result<EvadeReport, EvadeError> {
    nest_or_run(
        snap,
        rt,
        EvadeSpec {
            enemy_id: enemy_id.into(),
            investigator_id: investigator_id.into(),
            mode: EvadeMode::Automatic,
        },
    )
}

/// Successful evasion attempt → nest/run [`FLOW`] with [`EvadeMode::Attempt`].
pub fn after_attempt_success(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    enemy_id: impl Into<String>,
    investigator_id: impl Into<String>,
) -> Result<EvadeReport, EvadeError> {
    nest_or_run(
        snap,
        rt,
        EvadeSpec {
            enemy_id: enemy_id.into(),
            investigator_id: investigator_id.into(),
            mode: EvadeMode::Attempt,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::{engagement_relation, Intent};
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn snap_engaged() -> Snapshot {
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
                connections: Vec::new(),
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
        cards.insert(
            "E1".into(),
            Card {
                id: "E1".into(),
                definition_id: "E1".into(),
                card_type: CardType::Enemy,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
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
            "threat".into(),
            Region {
                id: "threat".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["E1".into()],
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        let (snap, _) = commit(
            snap,
            &[Intent::FactInsert {
                relation: engagement_relation("eng1", "E1", "E1", "inv1"),
            }],
        )
        .unwrap();
        snap
    }

    #[test]
    fn automatically_evade_exhausts_and_disengages_no_skill_test() {
        let mut snap = snap_engaged();
        let mut rt = SeqRuntime::new();
        assert!(snap.is_engaged_with("E1", "inv1"));
        assert!(!snap.data.board.cards["E1"].exhausted);
        assert!(snap.run.skill_tests.is_empty());

        let rep = automatically_evade(&mut snap, &mut rt, "E1", "inv1").unwrap();
        assert!(rep.ok);
        assert_eq!(rep.mode, Some(EvadeMode::Automatic));
        assert!(rep.automatic);
        assert!(rep.exhaust_changed);
        assert!(rep.disengaged);
        assert!(rep.left_threat);
        assert!(rep.created);
        assert!(snap.data.board.cards["E1"].exhausted);
        assert!(!snap.is_engaged_with("E1", "inv1"));
        assert!(snap
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        // 自动躲避：无躲避尝试 / 无 ST 栈。
        assert!(snap.run.skill_tests.is_empty());
        assert_eq!(
            rt.bus
                .events
                .iter()
                .filter(|e| e.sequence_id == FLOW)
                .count(),
            3
        ); // WHEN + RESOLVE + AFTER
    }

    #[test]
    fn automatically_evade_unengaged_only_exhausts() {
        let mut snap = snap_engaged();
        // Clear engagement and put enemy on location already.
        let (snap2, _) = commit(
            snap,
            &[
                Intent::CompanionRemove {
                    id: "eng1".into(),
                },
                Intent::MoveCard {
                    card_id: "E1".into(),
                    from_region: "threat".into(),
                    to_region: "on1".into(),
                },
            ],
        )
        .unwrap();
        snap = snap2;
        let mut rt = SeqRuntime::new();
        let rep = automatically_evade(&mut snap, &mut rt, "E1", "inv1").unwrap();
        assert!(rep.ok);
        assert!(rep.exhaust_changed);
        assert!(!rep.disengaged);
        assert!(!rep.left_threat);
        assert!(snap.data.board.cards["E1"].exhausted);
        assert!(snap.run.skill_tests.is_empty());
    }

    #[test]
    fn after_attempt_success_uses_attempt_mode() {
        let mut snap = snap_engaged();
        let mut rt = SeqRuntime::new();
        let rep = after_attempt_success(&mut snap, &mut rt, "E1", "inv1").unwrap();
        assert!(rep.ok);
        assert_eq!(rep.mode, Some(EvadeMode::Attempt));
        assert!(!rep.automatic);
        assert!(snap.data.board.cards["E1"].exhausted);
        assert!(!snap.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn action_evade_still_only_nests_skill_test() {
        // Contrasts 自动躲避 package: action shell remains attempt ST only.
        let snap = snap_engaged();
        let (out, rep, st) = crate::action::action_evade(
            snap,
            &crate::action::ActionSkillSpec {
                investigator_id: "inv1".into(),
                seat_id: "inv1".into(),
                skill: String::new(),
                difficulty: 0,
                base_skill: 2,
                test_id: "evade_try".into(),
                spend_action: true,
                target_enemy_id: String::new(),
            },
        )
        .unwrap();
        assert!(rep.spent_action);
        assert_eq!(st.success, Some(true));
        // Action path alone does not apply evade effect.
        assert!(!out.data.board.cards["E1"].exhausted);
        assert!(out.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn normalize_aliases_to_automatic() {
        assert_eq!(EvadeMode::normalize("automatic"), EvadeMode::Automatic);
        assert_eq!(EvadeMode::normalize("effect"), EvadeMode::Automatic);
        assert_eq!(EvadeMode::normalize(""), EvadeMode::Automatic);
        assert_eq!(EvadeMode::normalize("attempt"), EvadeMode::Attempt);
    }

    #[test]
    fn kernel_empty_when_already_exhausted_unengaged() {
        let snap = snap_engaged();
        let (snap, _) = commit(
            snap,
            &[
                Intent::CompanionRemove {
                    id: "eng1".into(),
                },
                Intent::MoveCard {
                    card_id: "E1".into(),
                    from_region: "threat".into(),
                    to_region: "on1".into(),
                },
                Intent::SetExhausted {
                    card_id: "E1".into(),
                    exhausted: true,
                },
            ],
        )
        .unwrap();
        let (out, rep) = evade_effect(
            snap,
            &EvadeSpec {
                enemy_id: "E1".into(),
                investigator_id: "inv1".into(),
                mode: EvadeMode::Automatic,
            },
        )
        .unwrap();
        assert!(rep.ok);
        assert!(!rep.created);
        assert!(!rep.exhaust_changed);
        assert!(!rep.disengaged);
        assert!(out.data.board.cards["E1"].exhausted);
    }
}
