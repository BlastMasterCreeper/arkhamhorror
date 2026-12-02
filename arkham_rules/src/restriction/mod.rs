//! RESTRICTION keyword elements (06 §3.2.5 C1).
//!
//! Keywords expand into lasting elements; runtime gates read elements — not
//! keyword strings. Peril already registers in encounter G2; Massive/Aloof
//! auto-engage live under [`crate::engage`]. This module covers:
//! - Aloof unengaged Fight forbid
//! - Unique enter-play query (by title)
//! - Permanent leave-play forbid

use crate::characteristic::{
    has_effective_keyword, BlankTable, DefinitionTable,
};
use crate::intent::{commit, Intent};
use crate::world::{
    DirectivePayload, InfoShell, Policy, PolicyBody, Snapshot, Subject,
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestrictionError {
    Commit(crate::intent::CommitError),
}

fn place_counts_in_play(place: &str) -> bool {
    // Mirror [`crate::zone::place_is_in_play`] — avoid zone↔restriction cycle.
    matches!(
        place,
        "play_area" | "threat_area" | "attached" | "on"
    )
}

/// Keyword Aloof element present (not generic SuppressAutoEngage).
pub fn is_aloof(snap: &Snapshot, enemy_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::Aloof { subject_id },
        } => subject_id == enemy_id,
        _ => false,
    })
}

/// Register Aloof RESTRICTION (skip auto-engage + unengaged Fight forbid).
pub fn register_aloof(
    snap: Snapshot,
    enemy_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, RestrictionError> {
    let enemy_id = enemy_id.into();
    if is_aloof(&snap, &enemy_id) {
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
            divert: DirectivePayload::Aloof {
                subject_id: enemy_id,
            },
        },
    };
    let (next, _) =
        commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(RestrictionError::Commit)?;
    Ok(next)
}

/// Aloof ∧ not engaged with investigator → cannot Fight that enemy.
pub fn forbids_unengaged_fight(
    snap: &Snapshot,
    enemy_id: &str,
    investigator_id: &str,
) -> bool {
    if !is_aloof(snap, enemy_id) {
        return false;
    }
    !snap.is_engaged_with(enemy_id, investigator_id)
}

/// Keyword Permanent element.
pub fn is_permanent(snap: &Snapshot, card_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::Permanent { subject_id },
        } => subject_id == card_id,
        _ => false,
    })
}

/// Register Permanent RESTRICTION (cannot leave play).
pub fn register_permanent(
    snap: Snapshot,
    card_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, RestrictionError> {
    let card_id = card_id.into();
    if is_permanent(&snap, &card_id) {
        return Ok(snap);
    }
    let policy = Policy {
        shell: InfoShell {
            id: policy_id.into(),
            source_card_id: source_card_id.into(),
            subject: Subject::Bound {
                card_id: card_id.clone(),
            },
            lifetime: "while_in_play".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::DivertFlow {
            divert: DirectivePayload::Permanent {
                subject_id: card_id,
            },
        },
    };
    let (next, _) =
        commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(RestrictionError::Commit)?;
    Ok(next)
}

/// Permanent cannot leave play (elimination path out of thin cut).
pub fn forbids_leave_play(snap: &Snapshot, card_id: &str) -> bool {
    is_permanent(snap, card_id)
}

fn card_title(snap: &Snapshot, defs: &DefinitionTable, card_id: &str) -> String {
    let Some(card) = snap.data.board.cards.get(card_id) else {
        return String::new();
    };
    if let Some(profile) = defs.get(&card.definition_id) {
        if !profile.title.is_empty() {
            return profile.title.clone();
        }
    }
    card.definition_id.clone()
}

fn card_region_place<'a>(snap: &'a Snapshot, card_id: &str) -> Option<&'a str> {
    for region in snap.data.board.regions.values() {
        if region.card_ids.iter().any(|id| id == card_id) {
            return Some(region.place.as_str());
        }
    }
    None
}

/// Other in-play unique card with the same title (if any).
pub fn unique_copy_in_play(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    title: &str,
    except_card_id: Option<&str>,
) -> Option<String> {
    if title.is_empty() {
        return None;
    }
    let mut ids: Vec<String> = snap.data.board.cards.keys().cloned().collect();
    ids.sort();
    for id in ids {
        if except_card_id == Some(id.as_str()) {
            continue;
        }
        let Some(place) = card_region_place(snap, &id) else {
            continue;
        };
        if !place_counts_in_play(place) {
            continue;
        }
        if !has_effective_keyword(&snap.data, defs, blanks, &id, "unique") {
            continue;
        }
        if card_title(snap, defs, &id) == title {
            return Some(id);
        }
    }
    None
}

/// Unique enter-play gate: printed/gained unique ∧ same title already in play.
pub fn blocks_unique_enter_play(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    entering_card_id: &str,
) -> bool {
    if !has_effective_keyword(&snap.data, defs, blanks, entering_card_id, "unique") {
        return false;
    }
    let title = card_title(snap, defs, entering_card_id);
    unique_copy_in_play(snap, defs, blanks, &title, Some(entering_card_id)).is_some()
}

/// Expand RESTRICTION keywords on enter-play / setup (not Peril — that is G2).
///
/// - enemy `aloof` → [`register_aloof`]
/// - any `permanent` → [`register_permanent`]
/// - `unique` is query-only ([`blocks_unique_enter_play`]); no lasting Divert
pub fn expand_restriction_keywords(
    mut snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> Result<Snapshot, RestrictionError> {
    if has_effective_keyword(&snap.data, defs, blanks, card_id, "aloof") && !is_aloof(&snap, card_id)
    {
        snap = register_aloof(snap, card_id, format!("aloof:{card_id}"), card_id)?;
    }
    if has_effective_keyword(&snap.data, defs, blanks, card_id, "permanent")
        && !is_permanent(&snap, card_id)
    {
        snap = register_permanent(snap, card_id, format!("permanent:{card_id}"), card_id)?;
    }
    Ok(snap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::engage::blocks_auto_engage;
    use crate::intent::{engagement_relation, Intent};
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use crate::zone::{zone_move, ZoneError};
    use std::collections::{BTreeMap, BTreeSet};

    fn base_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "L1".into(),
            Card {
                id: "L1".into(),
                definition_id: "L1".into(),
                card_type: CardType::Location,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                definition_id: "inv1".into(),
                card_type: CardType::Investigator,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "E1".into(),
            Card {
                id: "E1".into(),
                definition_id: "E1".into(),
                card_type: CardType::Enemy,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "gun".into(),
            Card {
                id: "gun".into(),
                definition_id: "gun_def".into(),
                card_type: CardType::Asset,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "gun2".into(),
            Card {
                id: "gun2".into(),
                definition_id: "gun_def".into(),
                card_type: CardType::Asset,
                face: Face::A,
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
                card_ids: vec!["inv1".into(), "E1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "play".into(),
            Region {
                id: "play".into(),
                place: "play_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["gun".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["gun2".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "discard".into(),
            Region {
                id: "discard".into(),
                place: "discard".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "threat".into(),
            Region {
                id: "threat".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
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
    fn aloof_blocks_auto_and_unengaged_fight() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["aloof".into()]),
                ..PrintedProfile::default()
            },
        );
        let snap = expand_restriction_keywords(base_snap(), &defs, None, "E1").unwrap();
        assert!(is_aloof(&snap, "E1"));
        assert!(blocks_auto_engage(&snap, "E1"));
        assert!(forbids_unengaged_fight(&snap, "E1", "inv1"));
        let (engaged, _) = commit(
            snap,
            &[Intent::FactInsert {
                relation: engagement_relation("eng1", "E1", "E1", "inv1"),
            }],
        )
        .unwrap();
        assert!(!forbids_unengaged_fight(&engaged, "E1", "inv1"));
    }

    #[test]
    fn unique_blocks_second_copy_enter() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        let snap = base_snap();
        // gun already in play_area with same title/def; gun2 in hand.
        assert!(blocks_unique_enter_play(&snap, &defs, None, "gun2"));
        assert!(!blocks_unique_enter_play(&snap, &defs, None, "gun"));
    }

    #[test]
    fn unique_allows_when_not_keyword() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        assert!(!blocks_unique_enter_play(&base_snap(), &defs, None, "gun2"));
    }

    #[test]
    fn permanent_forbids_leave_play_zone_move() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                keywords: BTreeSet::from(["permanent".into()]),
                ..PrintedProfile::default()
            },
        );
        let snap = expand_restriction_keywords(base_snap(), &defs, None, "gun").unwrap();
        assert!(is_permanent(&snap, "gun"));
        assert!(forbids_leave_play(&snap, "gun"));
        let err = zone_move(snap, "gun", "play", "discard", None).unwrap_err();
        assert!(matches!(err, ZoneError::ForbiddenLeavePlay(_)));
    }
}
