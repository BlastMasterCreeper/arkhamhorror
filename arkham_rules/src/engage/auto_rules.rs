//! Base-rules auto-engage: hole invariant after CREATED settlements.
//!
//! Effects (move / ready / …) do **not** nest engage. Call [`after_created`]
//! from the rules writeback boundary; it finds holes and opens `seq.engage`
//! mode=Auto. No fake `colocation` timing.

use crate::characteristic::{has_effective_keyword, BlankTable, DefinitionTable};
use crate::intent::Intent;
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{CardType, Snapshot};

use super::{
    blocks_auto_engage, engage_by_places, EngageError, EngageMode, EngagePlacement, EngageReport,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AutoEngageReport {
    pub holes_considered: Vec<String>,
    pub engaged: Vec<EngageReport>,
    pub locations_scoped: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AutoEngageError {
    Engage(EngageError),
    Seq(SeqError),
}

/// Whether enemy `id` is an auto-engage hole at its current location.
pub fn is_hole(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    enemy_id: &str,
) -> bool {
    let Some(enemy) = snap.data.board.cards.get(enemy_id) else {
        return false;
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return false;
    }
    if has_effective_keyword(&snap.data, defs, blanks, enemy_id, "massive") {
        return false;
    }
    if blocks_auto_engage(snap, enemy_id) {
        return false;
    }
    if !prior_engagement_empty(snap, enemy_id) {
        return false;
    }
    let Some(loc) = snap.location_of(enemy_id) else {
        return false;
    };
    investigators_at(snap, loc).next().is_some()
}

fn prior_engagement_empty(snap: &Snapshot, enemy_id: &str) -> bool {
    !snap.data.facts.relations.values().any(|r| match &r.body {
        crate::world::RelationBody::Engagement {
            enemy_id: e,
            ..
        } => e == enemy_id,
    })
}

fn investigators_at<'a>(
    snap: &'a Snapshot,
    location_id: &str,
) -> impl Iterator<Item = String> + 'a {
    let on = snap
        .region_id_for_place(location_id, "on")
        .and_then(|rid| snap.data.board.regions.get(rid))
        .map(|r| r.card_ids.clone())
        .unwrap_or_default();
    on.into_iter().filter(move |id| {
        snap.data
            .board
            .cards
            .get(id)
            .map(|c| c.card_type == CardType::Investigator)
            .unwrap_or(false)
            && snap
                .data
                .seats
                .get(id)
                .map(|s| !s.eliminated)
                .unwrap_or(true)
    })
}

fn enemies_at(snap: &Snapshot, location_id: &str) -> Vec<String> {
    let Some(rid) = snap.region_id_for_place(location_id, "on") else {
        return Vec::new();
    };
    let Some(region) = snap.data.board.regions.get(rid) else {
        return Vec::new();
    };
    region
        .card_ids
        .iter()
        .filter(|id| {
            snap.data
                .board
                .cards
                .get(*id)
                .map(|c| c.card_type == CardType::Enemy)
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

/// Thin Lead: lowest investigator id at location.
fn pick_lead(snap: &Snapshot, location_id: &str) -> Option<String> {
    let mut invs: Vec<String> = investigators_at(snap, location_id).collect();
    invs.sort();
    invs.into_iter().next()
}

/// Holes among enemies currently at `location_id`.
pub fn holes_at_location(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    location_id: &str,
) -> Vec<String> {
    let mut out: Vec<String> = enemies_at(snap, location_id)
        .into_iter()
        .filter(|e| is_hole(snap, defs, blanks, e))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Classify location scopes touched by a CREATED intent package.
pub fn scopes_from_intents(snap_after: &Snapshot, intents: &[Intent]) -> Vec<String> {
    let mut locs = Vec::new();
    for intent in intents {
        match intent {
            Intent::MoveCard {
                card_id,
                to_region,
                from_region,
                ..
            } => {
                push_loc_of_region(snap_after, to_region, &mut locs);
                // from may already be empty after move — also try card's current loc
                push_loc_of_region(snap_after, from_region, &mut locs);
                if let Some(loc) = snap_after.location_of(card_id) {
                    locs.push(loc.clone());
                }
            }
            Intent::SwapPlaces { a_id, b_id } => {
                if let Some(loc) = snap_after.location_of(a_id) {
                    locs.push(loc.clone());
                }
                if let Some(loc) = snap_after.location_of(b_id) {
                    locs.push(loc.clone());
                }
            }
            Intent::SetExhausted {
                card_id,
                exhausted: false,
            } => {
                if let Some(loc) = snap_after.location_of(card_id) {
                    locs.push(loc.clone());
                }
            }
            Intent::CompanionRemove { id } => {
                // After remove, look at before… we only have after. Subject may be
                // recoverable from nothing — callers should pass enemy scope.
                // If policy still listed in before only; thin: scan all enemies' locs
                // when any companion removed is over-broad. Prefer explicit location
                // via [`after_created_at`].
                let _ = id;
            }
            Intent::ConstraintInsert { policy } => {
                if let crate::world::PolicyBody::DivertFlow {
                    divert: crate::world::DirectivePayload::SuppressAutoEngage { subject_id },
                } = &policy.body
                {
                    // Adding a block closes holes — no fill needed; still ok to scan.
                    if let Some(loc) = snap_after.location_of(subject_id) {
                        locs.push(loc.clone());
                    }
                }
            }
            Intent::FactInsert { .. } | Intent::GainInsert { .. } | Intent::GainRemove { .. }
            | Intent::ChronicleLog { .. } | Intent::ChronicleRemember { .. }
            | Intent::TransferToken { .. } | Intent::SetFace { .. }
            | Intent::SetController { .. } | Intent::SetSeatActions { .. }
            | Intent::SetAudience { .. } | Intent::SetExhausted { exhausted: true, .. } => {}
        }
    }
    locs.sort();
    locs.dedup();
    locs
}

fn push_loc_of_region(snap: &Snapshot, region_id: &str, locs: &mut Vec<String>) {
    if let Some(r) = snap.data.board.regions.get(region_id) {
        if r.place == "on" && !r.host_card_id.is_empty() {
            locs.push(r.host_card_id.clone());
        }
    }
}

/// Fill holes at one location: nest `seq.engage` mode=Auto per hole (Lead WHO).
pub fn fill_holes_at(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    location_id: &str,
) -> Result<AutoEngageReport, AutoEngageError> {
    let mut report = AutoEngageReport {
        locations_scoped: vec![location_id.into()],
        ..AutoEngageReport::default()
    };
    let holes = holes_at_location(snap, defs, blanks, location_id);
    report.holes_considered = holes.clone();
    let Some(lead) = pick_lead(snap, location_id) else {
        return Ok(report);
    };
    for (i, enemy_id) in holes.into_iter().enumerate() {
        // Re-check — prior fill may have changed board.
        if !is_hole(snap, defs, blanks, &enemy_id) {
            continue;
        }
        let Some(from) = snap.region_id_for_place(location_id, "on").cloned() else {
            continue;
        };
        // Enemy still on location `on`?
        let on_here = snap
            .data
            .board
            .regions
            .get(&from)
            .map(|r| r.card_ids.iter().any(|id| id == &enemy_id))
            .unwrap_or(false);
        if !on_here {
            continue;
        }
        let inv = lead.clone();
        let eid = enemy_id.clone();
        let relation_id = format!("eng_auto_{eid}_{i}");
        let from_region = from.clone();
        let open = |snap: &mut Snapshot, _rt: &mut SeqRuntime| {
            match engage_by_places(
                snap.clone(),
                eid.clone(),
                inv.clone(),
                EngageMode::Auto,
                EngagePlacement::EnterThreat,
                relation_id.clone(),
                from_region.clone(),
                defs,
                blanks,
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep)
                }
                Err(e) => Err(SeqError::Halt(format!("auto_engage:{e:?}"))),
            }
        };
        let nested = if rt.stack.is_empty() {
            rt.run(snap, Trigger::new("seq.engage"), RunOpts::default(), open)
        } else {
            rt.nest(snap, Trigger::new("seq.engage"), RunOpts::default(), open)
        };
        match nested {
            Ok(rep) => {
                if rep.engaged {
                    report.engaged.push(rep);
                }
            }
            Err(SeqError::Cancelled) => {}
            Err(e) => return Err(AutoEngageError::Seq(e)),
        }
    }
    Ok(report)
}

/// Rules-layer entry: after a CREATED package, fill new holes in scoped locations.
pub fn after_created(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    intents: &[Intent],
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<AutoEngageReport, AutoEngageError> {
    let locs = scopes_from_intents(snap, intents);
    after_created_at(snap, rt, defs, blanks, &locs)
}

/// Fill holes at explicit locations (e.g. after CompanionRemove of a block).
pub fn after_created_at(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    locations: &[String],
) -> Result<AutoEngageReport, AutoEngageError> {
    let mut merged = AutoEngageReport::default();
    let mut seen = std::collections::BTreeSet::new();
    for loc in locations {
        if !seen.insert(loc.clone()) {
            continue;
        }
        let sub = fill_holes_at(snap, rt, defs, blanks, loc)?;
        merged.locations_scoped.extend(sub.locations_scoped);
        merged.holes_considered.extend(sub.holes_considered);
        merged.engaged.extend(sub.engaged);
    }
    merged.holes_considered.sort();
    merged.holes_considered.dedup();
    Ok(merged)
}
