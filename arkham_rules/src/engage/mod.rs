//! Engage kernel (AHLP-26 P2 · `seq.engage` shape).
//!
//! Thin cut: Engagement proposition ([`Intent::FactInsert`]) ± threat-area
//! [`Intent::MoveCard`]. Auto mode reads **禁自动交战** Divert
//! ([`blocks_auto_engage`] — 冷漠与 Suppress 同门闩) and skips exhausted.
//! Base-rules hole fill: [`auto_rules`]. Keyword expand: [`expand`].
//! Massive: Divert skips hole + derived virtual engage; never threat Relation.

mod auto_rules;
mod expand;

pub use auto_rules::{
    after_commit_writeback, after_created, after_created_at, enter_dry_run as auto_rules_enter_dry_run,
    enter_writeback_run, enter_writeback_session, fill_holes_at, flush_auto_engage_writeback,
    holes_at_location, is_hole, leave_dry_run as auto_rules_leave_dry_run,
    leave_writeback_run, scopes_from_intents, scopes_from_writeback, writeback_session_active,
    AutoEngageError, AutoEngageReport, WritebackGuard,
};
pub use expand::{
    expand_enemy_keywords, is_massive, is_massive_virtually_engaged,
    massive_virtually_engaged_investigators, register_massive,
};

use crate::characteristic::{BlankTable, DefinitionTable};
use crate::intent::{commit, engagement_relation, Intent};
use crate::world::{
    DirectivePayload, InfoShell, Policy, PolicyBody, RelationBody, Snapshot, Subject,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngageMode {
    /// Framework auto-engage — aloof / exhausted / Divert suppress → skip.
    Auto,
    /// Effect / Engage action — may engage aloof or exhausted.
    Effect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngagePlacement {
    /// Register engagement + move enemy into investigator threat area.
    EnterThreat,
    /// Register engagement only (视为交战); zone unchanged.
    Grant,
}

#[derive(Clone, Debug)]
pub struct EngageSpec {
    pub enemy_id: String,
    pub investigator_id: String,
    pub mode: EngageMode,
    pub placement: EngagePlacement,
    /// New engagement relation id.
    pub relation_id: String,
    /// Enemy's current region (required for [`EngagePlacement::EnterThreat`]).
    pub from_region: String,
    /// Investigator `threat_area` region (required for EnterThreat).
    pub threat_region: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EngageReport {
    pub engaged: bool,
    pub skipped: bool,
    pub skip_reason: Option<EngageSkip>,
    pub moved_into_threat: bool,
    /// Prior engagement relation ids cleared before insert.
    pub cleared_prior: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngageSkip {
    MissingEnemy,
    MissingInvestigator,
    AlreadyEngaged,
    Exhausted,
    /// 禁自动交战限制（冷漠 Register / SuppressAutoEngage Divert 同门闩）。
    BlocksAutoEngage,
    /// 庞大：虚拟交战派生，不物化 Engagement / 不进威胁区。
    Massive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngageError {
    MissingRegion(String),
    Commit(crate::intent::CommitError),
}

/// Whether 禁自动交战 Divert applies (冷漠 Aloof 与卡面 Suppress 同读口).
pub fn blocks_auto_engage(snap: &Snapshot, enemy_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert:
                DirectivePayload::SuppressAutoEngage { subject_id }
                | DirectivePayload::Aloof { subject_id },
        } => subject_id == enemy_id,
        _ => false,
    })
}

/// Alias — same door as [`blocks_auto_engage`].
pub fn read_suppress_auto_engage(snap: &Snapshot, enemy_id: &str) -> bool {
    blocks_auto_engage(snap, enemy_id)
}

/// Register 禁自动交战限制（冷漠进场 / 卡面 Suppress 共用 Divert 载荷）.
pub fn register_block_auto_engage(
    snap: Snapshot,
    enemy_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, EngageError> {
    let enemy_id = enemy_id.into();
    if blocks_auto_engage(&snap, &enemy_id) {
        return Ok(snap);
    }
    let policy = Policy {
        shell: InfoShell {
            id: policy_id.into(),
            source_card_id: source_card_id.into(),
            subject: Subject::Bound {
                card_id: enemy_id.clone(),
            },
            lifetime: "while_in_play".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::DivertFlow {
            divert: DirectivePayload::SuppressAutoEngage {
                subject_id: enemy_id,
            },
        },
    };
    let (next, _) = commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(EngageError::Commit)?;
    Ok(next)
}

/// Clear 禁自动交战限制 on `enemy_id` (all matching Divert policies).
pub fn clear_block_auto_engage(
    snap: Snapshot,
    enemy_id: &str,
) -> Result<(Snapshot, Vec<String>), EngageError> {
    let ids: Vec<String> = snap
        .data
        .constraints
        .policies
        .iter()
        .filter_map(|(id, p)| match &p.body {
            PolicyBody::DivertFlow {
                divert: DirectivePayload::SuppressAutoEngage { subject_id },
            } if subject_id == enemy_id => Some(id.clone()),
            _ => None,
        })
        .collect();
    if ids.is_empty() {
        return Ok((snap, ids));
    }
    let intents: Vec<Intent> = ids
        .iter()
        .map(|id| Intent::CompanionRemove { id: id.clone() })
        .collect();
    let (next, _) = commit(snap, &intents).map_err(EngageError::Commit)?;
    Ok((next, ids))
}

fn prior_engagement_ids(snap: &Snapshot, enemy_id: &str) -> Vec<String> {
    snap.data
        .facts
        .relations
        .iter()
        .filter_map(|(id, r)| match &r.body {
            RelationBody::Engagement {
                enemy_id: e,
                ..
            } if e == enemy_id => Some(id.clone()),
            _ => None,
        })
        .collect()
}

/// Engage one enemy with one investigator (`seq.engage` kernel, no nest).
pub fn engage(
    snap: Snapshot,
    spec: &EngageSpec,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<(Snapshot, EngageReport), EngageError> {
    let Some(enemy) = snap.data.board.cards.get(&spec.enemy_id) else {
        return Ok((
            snap,
            EngageReport {
                skipped: true,
                skip_reason: Some(EngageSkip::MissingEnemy),
                ..EngageReport::default()
            },
        ));
    };
    if !snap.data.seats.contains_key(&spec.investigator_id)
        && !snap.data.board.cards.contains_key(&spec.investigator_id)
    {
        return Ok((
            snap,
            EngageReport {
                skipped: true,
                skip_reason: Some(EngageSkip::MissingInvestigator),
                ..EngageReport::default()
            },
        ));
    }

    if snap.is_engaged_with(&spec.enemy_id, &spec.investigator_id) {
        return Ok((
            snap,
            EngageReport {
                skipped: true,
                skip_reason: Some(EngageSkip::AlreadyEngaged),
                ..EngageReport::default()
            },
        ));
    }

    // Massive: engagement is derived virtual — never write Relation / threat.
    if is_massive(&snap, &spec.enemy_id) {
        return Ok((
            snap,
            EngageReport {
                skipped: true,
                skip_reason: Some(EngageSkip::Massive),
                ..EngageReport::default()
            },
        ));
    }

    if spec.mode == EngageMode::Auto {
        if enemy.exhausted {
            return Ok((
                snap,
                EngageReport {
                    skipped: true,
                    skip_reason: Some(EngageSkip::Exhausted),
                    ..EngageReport::default()
                },
            ));
        }
        if blocks_auto_engage(&snap, &spec.enemy_id) {
            return Ok((
                snap,
                EngageReport {
                    skipped: true,
                    skip_reason: Some(EngageSkip::BlocksAutoEngage),
                    ..EngageReport::default()
                },
            ));
        }
        // Already engaged with someone else → auto skips (effect re-targets).
        if !prior_engagement_ids(&snap, &spec.enemy_id).is_empty() {
            return Ok((
                snap,
                EngageReport {
                    skipped: true,
                    skip_reason: Some(EngageSkip::AlreadyEngaged),
                    ..EngageReport::default()
                },
            ));
        }
    }
    let _ = (defs, blanks);

    let move_into_threat = spec.placement == EngagePlacement::EnterThreat;
    if move_into_threat {
        if snap.data.board.regions.get(&spec.from_region).is_none() {
            return Err(EngageError::MissingRegion(spec.from_region.clone()));
        }
        if snap.data.board.regions.get(&spec.threat_region).is_none() {
            return Err(EngageError::MissingRegion(spec.threat_region.clone()));
        }
    }

    let mut cleared_prior = Vec::new();
    let mut intents: Vec<Intent> = Vec::new();
    for id in prior_engagement_ids(&snap, &spec.enemy_id) {
        intents.push(Intent::CompanionRemove { id: id.clone() });
        cleared_prior.push(id);
    }
    if move_into_threat && spec.from_region != spec.threat_region {
        intents.push(Intent::MoveCard {
            card_id: spec.enemy_id.clone(),
            from_region: spec.from_region.clone(),
            to_region: spec.threat_region.clone(),
        });
    }
    intents.push(Intent::FactInsert {
        relation: engagement_relation(
            spec.relation_id.clone(),
            spec.enemy_id.clone(),
            spec.enemy_id.clone(),
            spec.investigator_id.clone(),
        ),
    });

    let (next, _) = commit(snap, &intents).map_err(EngageError::Commit)?;
    Ok((
        next,
        EngageReport {
            engaged: true,
            skipped: false,
            skip_reason: None,
            moved_into_threat: move_into_threat && spec.from_region != spec.threat_region,
            cleared_prior,
        },
    ))
}

/// Resolve threat_area place on the investigator host, then engage.
pub fn engage_by_places(
    snap: Snapshot,
    enemy_id: impl Into<String>,
    investigator_id: impl Into<String>,
    mode: EngageMode,
    placement: EngagePlacement,
    relation_id: impl Into<String>,
    from_region: impl Into<String>,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<(Snapshot, EngageReport), EngageError> {
    let inv = investigator_id.into();
    let threat = match placement {
        EngagePlacement::EnterThreat => snap
            .region_id_for_place(&inv, "threat_area")
            .ok_or_else(|| EngageError::MissingRegion(format!("threat_area@{inv}")))?
            .clone(),
        EngagePlacement::Grant => String::new(),
    };
    engage(
        snap,
        &EngageSpec {
            enemy_id: enemy_id.into(),
            investigator_id: inv,
            mode,
            placement,
            relation_id: relation_id.into(),
            from_region: from_region.into(),
            threat_region: threat,
        },
        defs,
        blanks,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::{commit, Intent};
    use crate::world::{
        Board, Card, CardType, DirectivePayload, Face, InfoShell, Policy, PolicyBody, Region,
        Seat, Subject,
    };
    use std::collections::BTreeMap;

    fn enemy_card(id: &str, exhausted: bool) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Enemy,
            owner_id: "encounter".into(),
            controller_id: "encounter".into(),
            face: Face::A,
            exhausted,
            connections: Vec::new(),
        }
    }

    fn inv_card(id: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Investigator,
            owner_id: "P1".into(),
            controller_id: id.into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn base_snap(enemy_exhausted: bool) -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("E1".into(), enemy_card("E1", enemy_exhausted));
        cards.insert("inv1".into(), inv_card("inv1"));
        let mut regions = BTreeMap::new();
        regions.insert(
            "loc_on".into(),
            Region {
                id: "loc_on".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["E1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "threat_inv1".into(),
            Region {
                id: "threat_inv1".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats.insert("inv1".into(), Seat::fresh(3));
        snap
    }

    fn suppress_policy(enemy_id: &str) -> Policy {
        Policy {
            shell: InfoShell {
                id: "div_sup".into(),
                source_card_id: "card".into(),
                subject: Subject::Bound {
                    card_id: enemy_id.into(),
                },
                lifetime: "while_in_play".into(),
                bound_id: String::new(),
            },
            body: PolicyBody::DivertFlow {
                divert: DirectivePayload::SuppressAutoEngage {
                    subject_id: enemy_id.into(),
                },
            },
        }
    }

    fn effect_enter(relation_id: &str) -> EngageSpec {
        EngageSpec {
            enemy_id: "E1".into(),
            investigator_id: "inv1".into(),
            mode: EngageMode::Effect,
            placement: EngagePlacement::EnterThreat,
            relation_id: relation_id.into(),
            from_region: "loc_on".into(),
            threat_region: "threat_inv1".into(),
        }
    }

    #[test]
    fn effect_enter_threat_moves_and_engages() {
        let snap = base_snap(false);
        let defs = DefinitionTable::default();
        let (out, report) = engage(snap, &effect_enter("r1"), &defs, None).unwrap();
        assert!(report.engaged);
        assert!(report.moved_into_threat);
        assert!(out.is_engaged_with("E1", "inv1"));
        assert!(out
            .data
            .board
            .regions
            .get("threat_inv1")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("loc_on")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn effect_grant_does_not_move() {
        let snap = base_snap(false);
        let defs = DefinitionTable::default();
        let spec = EngageSpec {
            placement: EngagePlacement::Grant,
            from_region: String::new(),
            threat_region: String::new(),
            ..effect_enter("r_grant")
        };
        let (out, report) = engage(snap, &spec, &defs, None).unwrap();
        assert!(report.engaged);
        assert!(!report.moved_into_threat);
        assert!(out.is_engaged_with("E1", "inv1"));
        assert!(out
            .data
            .board
            .regions
            .get("loc_on")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn auto_skips_aloof_as_block_register() {
        let snap = base_snap(false);
        let snap = register_block_auto_engage(snap, "E1", "aloof_E1", "E1").unwrap();
        let defs = DefinitionTable::default();
        let mut spec = effect_enter("r_aloof");
        spec.mode = EngageMode::Auto;
        let (out, report) = engage(snap, &spec, &defs, None).unwrap();
        assert!(report.skipped);
        assert_eq!(report.skip_reason, Some(EngageSkip::BlocksAutoEngage));
        assert!(!out.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn auto_skips_exhausted() {
        let snap = base_snap(true);
        let defs = DefinitionTable::default();
        let mut spec = effect_enter("r_ex");
        spec.mode = EngageMode::Auto;
        let (_, report) = engage(snap, &spec, &defs, None).unwrap();
        assert_eq!(report.skip_reason, Some(EngageSkip::Exhausted));
    }

    #[test]
    fn auto_skips_suppress_divert_effect_still_engages() {
        let snap = base_snap(false);
        let (snap, _) = commit(
            snap,
            &[Intent::ConstraintInsert {
                policy: suppress_policy("E1"),
            }],
        )
        .unwrap();
        assert!(read_suppress_auto_engage(&snap, "E1"));
        let defs = DefinitionTable::default();

        let mut auto = effect_enter("r_auto");
        auto.mode = EngageMode::Auto;
        let (snap, report) = engage(snap, &auto, &defs, None).unwrap();
        assert_eq!(report.skip_reason, Some(EngageSkip::BlocksAutoEngage));

        let (out, report) = engage(snap, &effect_enter("r_fx"), &defs, None).unwrap();
        assert!(report.engaged);
        assert!(out.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn after_created_fills_hole_on_colocation() {
        use crate::seq::SeqRuntime;
        // Enemy and inv share L1 `on`.
        let mut snap = base_snap(false);
        snap.data.board.regions.get_mut("loc_on").unwrap().card_ids = vec!["E1".into(), "inv1".into()];
        snap.data.board.cards.insert(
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
        let defs = DefinitionTable::default();
        let mut rt = SeqRuntime::new();
        let intents = [Intent::MoveCard {
            card_id: "inv1".into(),
            from_region: "elsewhere".into(),
            to_region: "loc_on".into(),
        }];
        let rep = after_created(
            &mut snap,
            &mut rt,
            &intents,
            &defs,
            None,
            &crate::prey::WhoPick::default(),
            None,
        )
        .unwrap();
        assert_eq!(rep.engaged.len(), 1);
        assert!(snap.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn after_created_prey_lowest_agility_picks_who() {
        use crate::characteristic::PrintedProfile;
        use crate::prey::{PreyInstruction, WhoPick};
        use crate::seq::SeqRuntime;
        use std::collections::BTreeMap as Map;

        let mut snap = base_snap(false);
        snap.data.board.cards.insert("inv2".into(), inv_card("inv2"));
        snap.data.seats.insert("inv2".into(), Seat::fresh(3));
        snap.data.board.regions.get_mut("loc_on").unwrap().card_ids =
            vec!["E1".into(), "inv1".into(), "inv2".into()];
        snap.data.board.regions.insert(
            "threat_inv2".into(),
            Region {
                id: "threat_inv2".into(),
                place: "threat_area".into(),
                host_card_id: "inv2".into(),
                ..Region::default()
            },
        );
        snap.data.board.cards.insert(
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
        let mut defs = DefinitionTable::default();
        defs.insert(
            "inv1",
            PrintedProfile {
                skills: Map::from([("agility".into(), 5)]),
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "inv2",
            PrintedProfile {
                skills: Map::from([("agility".into(), 2)]),
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "E1",
            PrintedProfile {
                prey: Some(PreyInstruction::LowestSkill {
                    skill: "agility".into(),
                }),
                ..PrintedProfile::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let intents = [Intent::MoveCard {
            card_id: "inv2".into(),
            from_region: "elsewhere".into(),
            to_region: "loc_on".into(),
        }];
        let rep = after_created(
            &mut snap,
            &mut rt,
            &intents,
            &defs,
            None,
            &WhoPick::default(),
            None,
        )
        .unwrap();
        assert_eq!(rep.engaged.len(), 1);
        assert!(snap.is_engaged_with("E1", "inv2"));
        assert!(!snap.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn clear_block_then_after_created_engages() {
        use crate::seq::SeqRuntime;
        let mut snap = base_snap(false);
        snap.data.board.regions.get_mut("loc_on").unwrap().card_ids =
            vec!["E1".into(), "inv1".into()];
        snap.data.board.cards.insert(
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
        snap = register_block_auto_engage(snap, "E1", "sup_E1", "card").unwrap();
        let defs = DefinitionTable::default();
        let mut rt = SeqRuntime::new();
        // Blocked: no engage.
        let who = crate::prey::WhoPick::default();
        let rep =
            after_created_at(&mut snap, &mut rt, &defs, None, &["L1".into()], &who, None)
                .unwrap();
        assert!(rep.engaged.is_empty());
        let (mut snap, cleared) = clear_block_auto_engage(snap, "E1").unwrap();
        assert_eq!(cleared.len(), 1);
        let rep =
            after_created_at(&mut snap, &mut rt, &defs, None, &["L1".into()], &who, None)
                .unwrap();
        assert_eq!(rep.engaged.len(), 1);
        assert!(snap.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn effect_clears_prior_engagement() {
        let snap = base_snap(false);
        let defs = DefinitionTable::default();
        let (snap, _) = engage(snap, &effect_enter("r_old"), &defs, None).unwrap();
        assert!(snap.is_engaged_with("E1", "inv1"));

        // Second investigator host for re-target.
        let mut snap = snap;
        snap.data.board.cards.insert("inv2".into(), inv_card("inv2"));
        snap.data.seats.insert("inv2".into(), Seat::fresh(3));
        snap.data.board.regions.insert(
            "threat_inv2".into(),
            Region {
                id: "threat_inv2".into(),
                place: "threat_area".into(),
                host_card_id: "inv2".into(),
                ..Region::default()
            },
        );

        let spec = EngageSpec {
            enemy_id: "E1".into(),
            investigator_id: "inv2".into(),
            mode: EngageMode::Effect,
            placement: EngagePlacement::EnterThreat,
            relation_id: "r_new".into(),
            from_region: "threat_inv1".into(),
            threat_region: "threat_inv2".into(),
        };
        let (out, report) = engage(snap, &spec, &defs, None).unwrap();
        assert!(report.engaged);
        assert_eq!(report.cleared_prior, vec!["r_old".to_string()]);
        assert!(!out.is_engaged_with("E1", "inv1"));
        assert!(out.is_engaged_with("E1", "inv2"));
    }

    #[test]
    fn engage_by_places_resolves_threat_area() {
        let snap = base_snap(false);
        let defs = DefinitionTable::default();
        let (out, report) = engage_by_places(
            snap,
            "E1",
            "inv1",
            EngageMode::Effect,
            EngagePlacement::EnterThreat,
            "r_place",
            "loc_on",
            &defs,
            None,
        )
        .unwrap();
        assert!(report.engaged);
        assert!(out.is_engaged_with("E1", "inv1"));
    }

    fn writeback_colocation_snap() -> Snapshot {
        let mut snap = base_snap(false);
        snap.data.board.cards.insert(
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
        snap.data.board.regions.insert(
            "away".into(),
            Region {
                id: "away".into(),
                place: "on".into(),
                host_card_id: "L2".into(),
                card_ids: vec!["inv1".into()],
                ..Region::default()
            },
        );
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
                connections: Vec::new(),
            },
        );
        snap
    }

    #[test]
    fn commit_writeback_fills_after_investigator_move() {
        use crate::seq::SeqRuntime;
        let snap = writeback_colocation_snap();
        let defs = DefinitionTable::default();
        let mut rt = SeqRuntime::new();
        let _wb = enter_writeback_session(&defs, None);
        let (mut snap, report) = commit(
            snap,
            &[Intent::MoveCard {
                card_id: "inv1".into(),
                from_region: "away".into(),
                to_region: "loc_on".into(),
            }],
        )
        .unwrap();
        assert!(report.created);
        flush_auto_engage_writeback(&mut snap, &mut rt).unwrap();
        assert!(snap.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn commit_writeback_fills_after_ready() {
        use crate::seq::SeqRuntime;
        let mut snap = writeback_colocation_snap();
        snap.data.board.regions.get_mut("away").unwrap().card_ids.clear();
        snap.data
            .board
            .regions
            .get_mut("loc_on")
            .unwrap()
            .card_ids
            .push("inv1".into());
        snap.data.board.cards.get_mut("E1").unwrap().exhausted = true;
        let defs = DefinitionTable::default();
        let mut rt = SeqRuntime::new();
        let _wb = enter_writeback_session(&defs, None);
        let (mut snap, _) = commit(
            snap,
            &[Intent::SetExhausted {
                card_id: "E1".into(),
                exhausted: false,
            }],
        )
        .unwrap();
        flush_auto_engage_writeback(&mut snap, &mut rt).unwrap();
        assert!(snap.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn commit_writeback_fills_after_clear_suppress() {
        use crate::seq::SeqRuntime;
        let mut snap = writeback_colocation_snap();
        snap.data.board.regions.get_mut("away").unwrap().card_ids.clear();
        snap.data
            .board
            .regions
            .get_mut("loc_on")
            .unwrap()
            .card_ids
            .push("inv1".into());
        snap = register_block_auto_engage(snap, "E1", "sup_E1", "card").unwrap();
        let defs = DefinitionTable::default();
        let mut rt = SeqRuntime::new();
        let _wb = enter_writeback_session(&defs, None);
        let (mut snap, cleared) = clear_block_auto_engage(snap, "E1").unwrap();
        assert_eq!(cleared.len(), 1);
        flush_auto_engage_writeback(&mut snap, &mut rt).unwrap();
        assert!(snap.is_engaged_with("E1", "inv1"));
    }
}
