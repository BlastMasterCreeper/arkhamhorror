//! Engage kernel (AHLP-26 P2 · `seq.engage` shape).
//!
//! Thin cut: Engagement proposition ([`Intent::FactInsert`]) ± threat-area
//! [`Intent::MoveCard`]. Auto mode reads Divert `SuppressAutoEngage` and skips
//! aloof / exhausted. No Prey/Lead PI, Massive virtual engage, or sequence nest.

use crate::characteristic::{
    has_effective_keyword, BlankTable, DefinitionTable,
};
use crate::intent::{commit, engagement_relation, Intent};
use crate::world::{
    DirectivePayload, PolicyBody, RelationBody, Snapshot,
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
    Aloof,
    Exhausted,
    SuppressAutoEngage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngageError {
    MissingRegion(String),
    Commit(crate::intent::CommitError),
}

/// Whether DivertFlow `SuppressAutoEngage` applies to this enemy (auto entry).
pub fn read_suppress_auto_engage(snap: &Snapshot, enemy_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::SuppressAutoEngage { subject_id },
        } => subject_id == enemy_id,
        _ => false,
    })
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

fn is_aloof(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    enemy_id: &str,
) -> bool {
    has_effective_keyword(&snap.data, defs, blanks, enemy_id, "aloof")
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
        if is_aloof(&snap, defs, blanks, &spec.enemy_id) {
            return Ok((
                snap,
                EngageReport {
                    skipped: true,
                    skip_reason: Some(EngageSkip::Aloof),
                    ..EngageReport::default()
                },
            ));
        }
        if read_suppress_auto_engage(&snap, &spec.enemy_id) {
            return Ok((
                snap,
                EngageReport {
                    skipped: true,
                    skip_reason: Some(EngageSkip::SuppressAutoEngage),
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
    use crate::characteristic::PrintedProfile;
    use crate::intent::{commit, Intent};
    use crate::world::{
        Board, Card, CardType, DirectivePayload, Face, InfoShell, Policy, PolicyBody, Region,
        Seat, Subject,
    };
    use std::collections::{BTreeMap, BTreeSet};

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

    fn defs_aloof() -> DefinitionTable {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["aloof".into()]),
                card_type: Some(CardType::Enemy),
                ..PrintedProfile::default()
            },
        );
        defs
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
    fn auto_skips_aloof() {
        let snap = base_snap(false);
        let defs = defs_aloof();
        let mut spec = effect_enter("r_aloof");
        spec.mode = EngageMode::Auto;
        let (out, report) = engage(snap, &spec, &defs, None).unwrap();
        assert!(report.skipped);
        assert_eq!(report.skip_reason, Some(EngageSkip::Aloof));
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
        assert_eq!(report.skip_reason, Some(EngageSkip::SuppressAutoEngage));

        let (out, report) = engage(snap, &effect_enter("r_fx"), &defs, None).unwrap();
        assert!(report.engaged);
        assert!(out.is_engaged_with("E1", "inv1"));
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
}
