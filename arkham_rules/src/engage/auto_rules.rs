//! Base-rules auto-engage: hole invariant after CREATED settlements.
//!
//! Effects (move / ready / …) do **not** nest engage. CREATED writeback
//! observes hole inputs and opens `seq.engage` mode=Auto. No fake
//! `colocation` timing.

use std::cell::{Cell, RefCell};

use crate::characteristic::{BlankTable, DefinitionTable};
use crate::intent::Intent;
use crate::prey::{pick_who, prey_of, WhoPick};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{CardType, DirectivePayload, PolicyBody, RelationBody, Snapshot};

use super::{
    blocks_auto_engage, engage_by_places, is_massive, EngageError, EngageMode, EngagePlacement,
    EngageReport,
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
    _defs: &DefinitionTable,
    _blanks: Option<&BlankTable>,
    enemy_id: &str,
) -> bool {
    let Some(enemy) = snap.data.board.cards.get(enemy_id) else {
        return false;
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return false;
    }
    if is_massive(snap, enemy_id) {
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
        crate::world::RelationBody::HiddenAsIfBearer { .. } => false,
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
///
/// After-only view: [`Intent::CompanionRemove`] cannot recover a removed
/// policy/relation subject. Writeback uses [`scopes_from_writeback`].
pub fn scopes_from_intents(snap_after: &Snapshot, intents: &[Intent]) -> Vec<String> {
    scopes_from_writeback(snap_after, snap_after, intents)
}

/// Classify hole-input locations from the pre-write and post-write snapshots.
pub fn scopes_from_writeback(
    snap_before: &Snapshot,
    snap_after: &Snapshot,
    intents: &[Intent],
) -> Vec<String> {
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
                push_loc_of_region(snap_before, from_region, &mut locs);
                push_loc_of_region(snap_after, from_region, &mut locs);
                if let Some(loc) = snap_after.location_of(card_id) {
                    locs.push(loc.clone());
                }
                if let Some(loc) = snap_before.location_of(card_id) {
                    locs.push(loc.clone());
                }
            }
            Intent::SwapPlaces { a_id, b_id } => {
                for id in [a_id, b_id] {
                    if let Some(loc) = snap_after.location_of(id) {
                        locs.push(loc.clone());
                    }
                    if let Some(loc) = snap_before.location_of(id) {
                        locs.push(loc.clone());
                    }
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
                if let Some(policy) = snap_before.data.constraints.policies.get(id) {
                    if let PolicyBody::DivertFlow {
                        divert:
                            DirectivePayload::SuppressAutoEngage { subject_id }
                            | DirectivePayload::Aloof { subject_id },
                    } = &policy.body
                    {
                        push_subject_locs(snap_before, snap_after, subject_id, &mut locs);
                    }
                }
                if let Some(rel) = snap_before.data.facts.relations.get(id) {
                    if let RelationBody::Engagement { enemy_id, .. } = &rel.body {
                        push_subject_locs(snap_before, snap_after, enemy_id, &mut locs);
                    }
                }
            }
            Intent::ConstraintInsert { policy } => {
                if let PolicyBody::DivertFlow {
                    divert:
                        DirectivePayload::SuppressAutoEngage { subject_id }
                        | DirectivePayload::Aloof { subject_id },
                } = &policy.body
                {
                    // Adding a block closes holes — scan is harmless.
                    push_subject_locs(snap_before, snap_after, subject_id, &mut locs);
                }
            }
            Intent::FactInsert { .. } | Intent::GainInsert { .. } | Intent::GainRemove { .. }
            | Intent::ChronicleLog { .. } | Intent::ChronicleRemember { .. }
            | Intent::TransferToken { .. } | Intent::SetFace { .. }
            | Intent::SetController { .. } | Intent::SetSeatActions { .. }
            | Intent::SetAudience { .. } | Intent::SetExhausted { exhausted: true, .. }
            | Intent::CreateRegion { .. } | Intent::DestroyRegion { .. } => {}
        }
    }
    locs.sort();
    locs.dedup();
    locs
}

fn push_subject_locs(
    snap_before: &Snapshot,
    snap_after: &Snapshot,
    subject_id: &str,
    locs: &mut Vec<String>,
) {
    if let Some(loc) = snap_after.location_of(subject_id) {
        locs.push(loc.clone());
    }
    if let Some(loc) = snap_before.location_of(subject_id) {
        locs.push(loc.clone());
    }
}

fn push_loc_of_region(snap: &Snapshot, region_id: &str, locs: &mut Vec<String>) {
    if let Some(r) = snap.data.board.regions.get(region_id) {
        if r.place == "on" && !r.host_card_id.is_empty() {
            locs.push(r.host_card_id.clone());
        }
    }
}

/// Fill holes at one location: nest `seq.engage` mode=Auto per hole.
///
/// WHO = Prey filter (①) then interaction pick ([`WhoPick`] / Ask callback).
/// Not World — choice mode stays interaction-layer.
pub fn fill_holes_at(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    location_id: &str,
    who: &WhoPick,
    ask: Option<&dyn Fn(&[String]) -> String>,
) -> Result<AutoEngageReport, AutoEngageError> {
    let mut report = AutoEngageReport {
        locations_scoped: vec![location_id.into()],
        ..AutoEngageReport::default()
    };
    let holes = holes_at_location(snap, defs, blanks, location_id);
    report.holes_considered = holes.clone();
    let candidates: Vec<String> = investigators_at(snap, location_id).collect();
    if candidates.is_empty() {
        return Ok(report);
    }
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
        let prey = prey_of(defs, snap, &enemy_id);
        let Some(inv) = pick_who(snap, defs, prey.as_ref(), &candidates, who, ask) else {
            continue;
        };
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
    who: &WhoPick,
    ask: Option<&dyn Fn(&[String]) -> String>,
) -> Result<AutoEngageReport, AutoEngageError> {
    let locs = scopes_from_intents(snap, intents);
    after_created_at(snap, rt, defs, blanks, &locs, who, ask)
}

/// Fill holes at explicit locations (e.g. after CompanionRemove of a block).
pub fn after_created_at(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    locations: &[String],
    who: &WhoPick,
    ask: Option<&dyn Fn(&[String]) -> String>,
) -> Result<AutoEngageReport, AutoEngageError> {
    let mut merged = AutoEngageReport::default();
    let mut seen = std::collections::BTreeSet::new();
    for loc in locations {
        if !seen.insert(loc.clone()) {
            continue;
        }
        let sub = fill_holes_at(snap, rt, defs, blanks, loc, who, ask)?;
        merged.locations_scoped.extend(sub.locations_scoped);
        merged.holes_considered.extend(sub.holes_considered);
        merged.engaged.extend(sub.engaged);
    }
    merged.holes_considered.sort();
    merged.holes_considered.dedup();
    Ok(merged)
}

struct WritebackSession {
    defs: DefinitionTable,
    blanks: Option<BlankTable>,
    pending_locs: Vec<String>,
    filling: bool,
}

thread_local! {
    static SESSION: RefCell<Option<WritebackSession>> = const { RefCell::new(None) };
    static RUN_DEPTH: Cell<u32> = const { Cell::new(0) };
    static DRY_RUN_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// RAII writeback session: CREATED `commit` records hole scopes and fills
/// when not inside a nested [`SeqRuntime::run`] resolve.
pub struct WritebackGuard {
    owned: bool,
}

impl Drop for WritebackGuard {
    fn drop(&mut self) {
        if self.owned {
            SESSION.with(|s| {
                *s.borrow_mut() = None;
            });
        }
    }
}

/// Enter a writeback session if none is active. Nested enters are no-ops.
pub fn enter_writeback_session(
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> WritebackGuard {
    let already = SESSION.with(|s| s.borrow().is_some());
    if already {
        return WritebackGuard { owned: false };
    }
    SESSION.with(|s| {
        *s.borrow_mut() = Some(WritebackSession {
            defs: defs.clone(),
            blanks: blanks.cloned(),
            pending_locs: Vec::new(),
            filling: false,
        });
    });
    WritebackGuard { owned: true }
}

pub fn writeback_session_active() -> bool {
    SESSION.with(|s| s.borrow().is_some())
}

pub fn enter_writeback_run() {
    RUN_DEPTH.with(|d| d.set(d.get().saturating_add(1)));
}

pub fn leave_writeback_run() {
    RUN_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
}

pub fn enter_dry_run() {
    DRY_RUN_DEPTH.with(|d| d.set(d.get().saturating_add(1)));
}

pub fn leave_dry_run() {
    DRY_RUN_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
}

/// After a CREATED commit: record hole scopes. Fill happens at the writeback
/// flush boundary (`commit` idle exit, or seq RESOLVE end).
pub fn after_commit_writeback(
    snap_before: &Snapshot,
    snap_after: &Snapshot,
    intents: &[Intent],
) {
    if DRY_RUN_DEPTH.with(|d| d.get()) > 0 {
        return;
    }
    if !writeback_session_active() {
        return;
    }
    let filling = SESSION.with(|s| s.borrow().as_ref().map(|x| x.filling).unwrap_or(false));
    if filling {
        return;
    }
    let locs = scopes_from_writeback(snap_before, snap_after, intents);
    if locs.is_empty() {
        return;
    }
    SESSION.with(|s| {
        if let Some(session) = s.borrow_mut().as_mut() {
            session.pending_locs.extend(locs);
        }
    });
}

/// Fill pending hole scopes using the live runtime.
pub fn flush_auto_engage_writeback(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
) -> Result<AutoEngageReport, AutoEngageError> {
    if DRY_RUN_DEPTH.with(|d| d.get()) > 0 {
        return Ok(AutoEngageReport::default());
    }
    let filling = SESSION.with(|s| s.borrow().as_ref().map(|x| x.filling).unwrap_or(true));
    if filling {
        return Ok(AutoEngageReport::default());
    }
    let (locs, defs, blanks) = SESSION.with(|s| {
        let mut borrow = s.borrow_mut();
        let Some(session) = borrow.as_mut() else {
            return (Vec::new(), DefinitionTable::default(), None);
        };
        if session.pending_locs.is_empty() {
            return (Vec::new(), session.defs.clone(), session.blanks.clone());
        }
        session.filling = true;
        let mut locs = std::mem::take(&mut session.pending_locs);
        locs.sort();
        locs.dedup();
        (locs, session.defs.clone(), session.blanks.clone())
    });
    if locs.is_empty() {
        return Ok(AutoEngageReport::default());
    }
    let who = WhoPick::default();
    let result = after_created_at(snap, rt, &defs, blanks.as_ref(), &locs, &who, None);
    SESSION.with(|s| {
        if let Some(session) = s.borrow_mut().as_mut() {
            session.filling = false;
        }
    });
    if let Ok(rep) = &result {
        if !rep.engaged.is_empty() {
            rt.fire_log.push("rules.auto_engage".into());
        }
    }
    result
}
