//! Thin Lead Investigator (队长) selection — 23 #14.
//!
//! World authority: [`crate::world::Framework::lead_investigator_id`].
//! This wave: **random** among non-eliminated seats (setup + post-eliminate
//! reselect). Full PI / SETUP_CHOICE catalog deferred.
//!
//! Setup framework drives step 3 via [`crate::framework::resolve_current_step`]
//! → [`setup_choose_lead_random`] (`SETUP_03_CHOOSE_LEAD_INVESTIGATOR`).
//!
//! Player-order queries rotate from Lead (Grimoire "in player order").

use crate::choice::{pick_one, AutoChoiceMode};
use crate::scenario::remaining_investigators;
use crate::world::Snapshot;

/// Named setup step id (design/00) — framework cursor / resolve hook.
pub const SETUP_CHOOSE_LEAD_STEP: &str = "SETUP_03_CHOOSE_LEAD_INVESTIGATOR";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeadReport {
    pub previous: String,
    pub lead_id: String,
    /// True when Lead changed (or was first assigned from empty).
    pub changed: bool,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeadError {
    /// No non-eliminated seat to pick from.
    NoCandidates,
    /// `set_lead` / assign rejected: seat missing or already eliminated.
    InvalidLead(String),
}

/// Current Lead seat id (may be empty before setup).
pub fn current_lead(snap: &Snapshot) -> &str {
    &snap.data.framework.lead_investigator_id
}

/// True when `id` is a non-eliminated seat.
pub fn is_living_lead_candidate(snap: &Snapshot, id: &str) -> bool {
    snap.data
        .seats
        .get(id)
        .map(|s| !s.eliminated)
        .unwrap_or(false)
}

/// Write Lead into Framework clock. Does not touch player_order.
pub fn set_lead(snap: &mut Snapshot, inv_id: &str) -> Result<LeadReport, LeadError> {
    if !is_living_lead_candidate(snap, inv_id) {
        return Err(LeadError::InvalidLead(inv_id.into()));
    }
    let previous = snap.data.framework.lead_investigator_id.clone();
    let changed = previous != inv_id;
    snap.data.framework.lead_investigator_id = inv_id.into();
    Ok(LeadReport {
        previous,
        lead_id: inv_id.into(),
        changed,
        source: "set".into(),
    })
}

fn pick_among(candidates: &[String], seed: u64) -> Result<String, LeadError> {
    if candidates.is_empty() {
        return Err(LeadError::NoCandidates);
    }
    Ok(pick_one(candidates, AutoChoiceMode::Random, seed, None))
}

/// Rotate `roster` so Lead (if present) is first; others keep relative clockwise order.
///
/// If Lead is missing / empty / not in roster, returns roster unchanged (minus
/// eliminated seats when `filter_eliminated`).
pub fn player_order_from_lead(
    snap: &Snapshot,
    roster: &[String],
    filter_eliminated: bool,
) -> Vec<String> {
    let mut order: Vec<String> = if filter_eliminated {
        roster
            .iter()
            .filter(|id| is_living_lead_candidate(snap, id))
            .cloned()
            .collect()
    } else {
        roster.to_vec()
    };
    let lead = current_lead(snap);
    if lead.is_empty() {
        return order;
    }
    if let Some(i) = order.iter().position(|id| id == lead) {
        order.rotate_left(i);
    }
    order
}

/// Sync [`FrameworkCursor::player_order`] from Lead + roster (living only).
pub fn sync_player_order_from_lead(snap: &mut Snapshot, roster: &[String]) {
    let order = player_order_from_lead(snap, roster, true);
    crate::framework::sync_player_order(snap, &order);
}

/// After Lead write: if cursor already has a player_order, rotate living seats
/// so the new Lead is first.
fn rotate_cursor_order_to_lead(snap: &mut Snapshot) {
    let roster = snap.run.framework.player_order.clone();
    if roster.is_empty() {
        // Fall back to seat-key order (BTree) when no cursor order yet.
        let roster: Vec<String> = remaining_investigators(snap);
        if roster.is_empty() {
            return;
        }
        sync_player_order_from_lead(snap, &roster);
        return;
    }
    sync_player_order_from_lead(snap, &roster);
}

fn assign_random(
    snap: &mut Snapshot,
    candidates: &[String],
    seed: u64,
    source: &str,
) -> Result<LeadReport, LeadError> {
    let picked = pick_among(candidates, seed)?;
    let previous = snap.data.framework.lead_investigator_id.clone();
    let changed = previous != picked;
    snap.data.framework.lead_investigator_id = picked.clone();
    rotate_cursor_order_to_lead(snap);
    Ok(LeadReport {
        previous,
        lead_id: picked,
        changed,
        source: source.into(),
    })
}

/// Setup / default: random Lead among all non-eliminated seats.
///
/// Corresponds to Grimoire setup step 3 when players cannot agree — this wave
/// always uses random (no PI ask).
pub fn setup_choose_lead_random(
    snap: &mut Snapshot,
    seed: u64,
) -> Result<LeadReport, LeadError> {
    let candidates = remaining_investigators(snap);
    assign_random(snap, &candidates, seed, "setup:random")
}

/// Re-pick Lead at random among living seats (explicit call).
pub fn select_lead_random(snap: &mut Snapshot, seed: u64) -> Result<LeadReport, LeadError> {
    let candidates = remaining_investigators(snap);
    assign_random(snap, &candidates, seed, "select:random")
}

/// After an investigator is eliminated: if current Lead is out and ≥1 remain,
/// randomly choose a new Lead. No-op when Lead still living or table empty
/// (empty → scenario default end owns the path).
pub fn maybe_reselect_lead_after_elimination(
    snap: &mut Snapshot,
    seed: u64,
) -> Result<Option<LeadReport>, LeadError> {
    let lead = current_lead(snap).to_string();
    let living = remaining_investigators(snap);
    if living.is_empty() {
        return Ok(None);
    }
    let lead_out = lead.is_empty() || !is_living_lead_candidate(snap, &lead);
    if !lead_out {
        // Still living Lead — drop eliminated seats from player_order only.
        if !snap.run.framework.player_order.is_empty() {
            let roster = snap.run.framework.player_order.clone();
            sync_player_order_from_lead(snap, &roster);
        }
        return Ok(None);
    }
    Ok(Some(assign_random(
        snap,
        &living,
        seed,
        "eliminate:reselect_random",
    )?))
}

/// Deterministic seed from snapshot gen + eliminated id (thin; no world RNG).
pub fn seed_for_elimination(snap: &Snapshot, eliminated_id: &str) -> u64 {
    let mut h = snap.gen.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for b in eliminated_id.as_bytes() {
        h = h.wrapping_add(u64::from(*b));
        h = h.wrapping_mul(0x100_0000_01B3);
    }
    h ^= snap.data.framework.round as u64;
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eliminate::{eliminate, EliminateSpec};
    use crate::characteristic::DefinitionTable;
    use crate::seq::SeqRuntime;
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn card(id: &str, ty: CardType, owner: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: ty,
            owner_id: owner.into(),
            controller_id: owner.into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn three_inv_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        let mut regions = BTreeMap::new();
        let mut seats = BTreeMap::new();
        for (inv, owner) in [("inv1", "P1"), ("inv2", "P2"), ("inv3", "P3")] {
            cards.insert(inv.into(), card(inv, CardType::Investigator, owner));
            seats.insert(inv.into(), Seat::fresh(3));
            for place in ["threat_area", "hand"] {
                let rid = format!("{inv}_{place}");
                regions.insert(
                    rid.clone(),
                    Region {
                        id: rid,
                        place: place.into(),
                        host_card_id: inv.into(),
                        ..Region::default()
                    },
                );
            }
        }
        regions.insert(
            "edisc".into(),
            Region {
                id: "edisc".into(),
                place: "discard".into(),
                host_card_id: "encounter".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap.run.framework.player_order =
            vec!["inv1".into(), "inv2".into(), "inv3".into()];
        snap
    }

    #[test]
    fn setup_random_assigns_lead_and_rotates_order() {
        let mut snap = three_inv_snap();
        let rep = setup_choose_lead_random(&mut snap, 7).unwrap();
        assert!(rep.changed);
        assert!(!rep.lead_id.is_empty());
        assert_eq!(current_lead(&snap), rep.lead_id);
        assert!(is_living_lead_candidate(&snap, &rep.lead_id));
        assert_eq!(snap.run.framework.player_order[0], rep.lead_id);
        // Same seed → same pick.
        let mut again = three_inv_snap();
        let rep2 = setup_choose_lead_random(&mut again, 7).unwrap();
        assert_eq!(rep.lead_id, rep2.lead_id);
    }

    #[test]
    fn player_order_from_lead_rotates_clockwise() {
        let mut snap = three_inv_snap();
        snap.data.framework.lead_investigator_id = "inv2".into();
        let order = player_order_from_lead(
            &snap,
            &["inv1".into(), "inv2".into(), "inv3".into()],
            true,
        );
        assert_eq!(order, vec!["inv2", "inv3", "inv1"]);
    }

    #[test]
    fn eliminate_lead_reseeds_when_survivors_remain() {
        let mut snap = three_inv_snap();
        snap.data.framework.lead_investigator_id = "inv1".into();
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let rep = eliminate(
            &mut snap,
            &mut rt,
            &EliminateSpec {
                investigator_id: "inv1".into(),
                encounter_discard_region: "edisc".into(),
                investigator_from_region: None,
                investigator_out_region: None,
            },
            &defs,
            None,
        )
        .unwrap();
        assert!(rep.eliminated);
        assert!(rep.default_resolution.is_none());
        let lead_rep = rep.lead_reselect.expect("lead should reselect");
        assert_ne!(lead_rep.lead_id, "inv1");
        assert!(lead_rep.lead_id == "inv2" || lead_rep.lead_id == "inv3");
        assert_eq!(current_lead(&snap), lead_rep.lead_id);
        assert!(snap.data.seats["inv1"].eliminated);
        assert!(!snap.data.seats[&lead_rep.lead_id].eliminated);
        assert_eq!(snap.run.framework.player_order[0], lead_rep.lead_id);
        assert!(!snap.run.framework.player_order.contains(&"inv1".to_string()));
    }

    #[test]
    fn eliminate_non_lead_keeps_lead() {
        let mut snap = three_inv_snap();
        snap.data.framework.lead_investigator_id = "inv1".into();
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let rep = eliminate(
            &mut snap,
            &mut rt,
            &EliminateSpec {
                investigator_id: "inv2".into(),
                encounter_discard_region: "edisc".into(),
                investigator_from_region: None,
                investigator_out_region: None,
            },
            &defs,
            None,
        )
        .unwrap();
        assert!(rep.lead_reselect.is_none());
        assert_eq!(current_lead(&snap), "inv1");
        assert!(!snap.run.framework.player_order.contains(&"inv2".to_string()));
        assert_eq!(snap.run.framework.player_order[0], "inv1");
    }

    #[test]
    fn no_candidates_errors() {
        let mut snap = Snapshot::default();
        let err = setup_choose_lead_random(&mut snap, 1).unwrap_err();
        assert!(matches!(err, LeadError::NoCandidates));
    }
}
