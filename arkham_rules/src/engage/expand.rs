//! Expand enemy keywords into lasting elements (**mount / deriver only**).
//!
//! Keywords are always mounts: base rules must not read keyword strings.
//! Runtime gates read the elements ([`blocks_auto_engage`], [`is_massive`]).
//! This module (with `mount_keyword_*`) is the allowed place to unpack the
//! compressed keyword set.
//!
//! Massive virtual engage is a **derived query** (37 §交战): ready ∧ colocated —
//! never a materialized Engagement Relation, never threat-area.

use crate::characteristic::{has_effective_keyword, BlankTable, DefinitionTable};
use crate::intent::{commit, Intent};
use crate::restriction::{is_aloof, register_aloof};
use crate::world::{
    CardType, DirectivePayload, InfoShell, Policy, PolicyBody, Snapshot, Subject,
};

use super::EngageError;

/// Whether Massive element is registered (expanded Divert).
pub fn is_massive(snap: &Snapshot, enemy_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::Massive { subject_id },
        } => subject_id == enemy_id,
        _ => false,
    })
}

/// Derived: Massive ∧ ready ∧ same location as investigator (no Relation).
pub fn is_massive_virtually_engaged(
    snap: &Snapshot,
    enemy_id: &str,
    investigator_id: &str,
) -> bool {
    let Some(enemy) = snap.data.board.cards.get(enemy_id) else {
        return false;
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return false;
    }
    if !is_massive(snap, enemy_id) {
        return false;
    }
    if snap
        .data
        .seats
        .get(investigator_id)
        .map(|s| s.eliminated)
        .unwrap_or(false)
    {
        return false;
    }
    let Some(enemy_loc) = snap.location_of(enemy_id) else {
        return false;
    };
    snap.location_of(investigator_id) == Some(enemy_loc)
}

/// Investigators virtually engaged with a ready Massive enemy at its location.
pub fn massive_virtually_engaged_investigators(
    snap: &Snapshot,
    enemy_id: &str,
) -> Vec<String> {
    let Some(enemy) = snap.data.board.cards.get(enemy_id) else {
        return Vec::new();
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted || !is_massive(snap, enemy_id) {
        return Vec::new();
    }
    let Some(loc) = snap.location_of(enemy_id) else {
        return Vec::new();
    };
    let Some(rid) = snap.region_id_for_place(loc, "on") else {
        return Vec::new();
    };
    let Some(region) = snap.data.board.regions.get(rid) else {
        return Vec::new();
    };
    let mut out: Vec<String> = region
        .card_ids
        .iter()
        .filter(|id| {
            snap.data
                .board
                .cards
                .get(*id)
                .map(|c| c.card_type == CardType::Investigator)
                .unwrap_or(false)
                && snap
                    .data
                    .seats
                    .get(*id)
                    .map(|s| !s.eliminated)
                    .unwrap_or(true)
        })
        .cloned()
        .collect();
    out.sort();
    out
}

/// Register Massive element (never-threat / skip auto-engage hole).
pub fn register_massive(
    snap: Snapshot,
    enemy_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, EngageError> {
    let enemy_id = enemy_id.into();
    if is_massive(&snap, &enemy_id) {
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
            divert: DirectivePayload::Massive {
                subject_id: enemy_id,
            },
        },
    };
    let (next, _) = commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(EngageError::Commit)?;
    Ok(next)
}

/// Unpack enemy keywords → Register elements. Call at spawn / enter-play.
///
/// - aloof → [`register_aloof`] (skip auto-engage; Attack candidate via helper)
/// - massive → [`register_massive`]
pub fn expand_enemy_keywords(
    mut snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    enemy_id: &str,
) -> Result<Snapshot, EngageError> {
    if has_effective_keyword(&snap.data, defs, blanks, enemy_id, "aloof") && !is_aloof(&snap, enemy_id)
    {
        snap = register_aloof(snap, enemy_id, format!("aloof:{enemy_id}"), enemy_id).map_err(
            |e| match e {
                crate::restriction::RestrictionError::Commit(c) => EngageError::Commit(c),
                crate::restriction::RestrictionError::MissingRegion(r)
                | crate::restriction::RestrictionError::MissingCard(r) => {
                    EngageError::MissingRegion(r)
                }
            },
        )?;
    }
    if has_effective_keyword(&snap.data, defs, blanks, enemy_id, "massive")
        && !is_massive(&snap, enemy_id)
    {
        snap = register_massive(snap, enemy_id, format!("massive:{enemy_id}"), enemy_id)?;
    }
    Ok(snap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::world::{Board, Card, CardType, Region, Seat};
    use std::collections::{BTreeMap, BTreeSet};

    fn snap_with_massive_at_loc() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "L1".into(),
            Card {
                id: "L1".into(),
                card_type: CardType::Location,
                ..Card::default()
            },
        );
        cards.insert(
            "E1".into(),
            Card {
                id: "E1".into(),
                card_type: CardType::Enemy,
                definition_id: "E1".into(),
                ..Card::default()
            },
        );
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                card_type: CardType::Investigator,
                ..Card::default()
            },
        );
        cards.insert(
            "inv2".into(),
            Card {
                id: "inv2".into(),
                card_type: CardType::Investigator,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["E1".into(), "inv1".into(), "inv2".into()],
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        seats.insert("inv2".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap
    }

    #[test]
    fn massive_virtual_engage_ready_colocated() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["massive".into()]),
                ..PrintedProfile::default()
            },
        );
        let snap = expand_enemy_keywords(snap_with_massive_at_loc(), &defs, None, "E1").unwrap();
        assert!(is_massive(&snap, "E1"));
        assert!(is_massive_virtually_engaged(&snap, "E1", "inv1"));
        assert!(is_massive_virtually_engaged(&snap, "E1", "inv2"));
        assert_eq!(
            massive_virtually_engaged_investigators(&snap, "E1"),
            vec!["inv1".to_string(), "inv2".to_string()]
        );
        assert!(!snap.is_engaged_with("E1", "inv1"));
    }

    #[test]
    fn massive_exhausted_not_virtually_engaged() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["massive".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut snap = expand_enemy_keywords(snap_with_massive_at_loc(), &defs, None, "E1").unwrap();
        snap.data.board.cards.get_mut("E1").unwrap().exhausted = true;
        assert!(!is_massive_virtually_engaged(&snap, "E1", "inv1"));
        assert!(massive_virtually_engaged_investigators(&snap, "E1").is_empty());
    }
}
