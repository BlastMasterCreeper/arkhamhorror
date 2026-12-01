//! Unified trigger mounts (prefs 2026-12-01 · design/23 + keyword LISTENER).
//!
//! Rules-builtin triggers and keyword mounts share one path:
//! **mount → timing emit → condition → nest**. No hardcoded base-rule bypass.
//! Divert / aloof remain entry reads inside the nested kernel.

use std::collections::BTreeMap;

use crate::action::{self, ActionError, MoveKind, MoveSpec};
use crate::characteristic::{
    has_effective_keyword, BlankTable, DefinitionTable,
};
use crate::engage::{
    engage_by_places, EngageError, EngageMode, EngagePlacement, EngageReport,
};
use crate::priority::{mount_band, PriorityQueue};
use crate::seq::{RunOpts, SeqError, SeqRuntime, TimingSlot, Trigger};
use crate::world::{CardType, Snapshot};

/// Timing keys shared by rules builtins and keyword mounts.
pub const TIMING_COLOCATION: &str = "colocation_established";
pub const TIMING_ENEMY_3_2: &str = "ENEMY_3_2";
/// After one encounter card's priority settle (Surge delayed redraw).
pub const TIMING_AFTER_ENCOUNTER_CARD: &str = "after_encounter_card_resolved";

pub const MOUNT_AUTO_ENGAGE: &str = "rules.auto_engage";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MountSource {
    /// Game-start / scenario rules table (23).
    RulesBuiltin,
    /// Keyword while-in-play (Hunter / Patrol …).
    Keyword {
        card_id: String,
        keyword: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MountBody {
    /// 23 #1 — nest `seq.engage` mode=auto at location.
    AutoEngage,
    /// Keyword Hunter — one step toward nearest investigator, then colocation fires.
    HunterStep,
    /// Keyword Patrol — one step toward designated location (① target in mount).
    PatrolStep {
        target_location_id: String,
    },
    /// Keyword Surge — after card resolved, nest one more encounter draw.
    SurgeRedraw {
        deck_region: String,
        discard_region: String,
        limbo_region: String,
        drawer_id: String,
    },
    /// No-op body — used to assert FrameworkPriority drain order.
    Trace,
}

#[derive(Clone, Debug)]
pub struct Mount {
    pub id: String,
    pub timing: String,
    /// FrameworkPriority — same timing emit drains higher first.
    pub priority: i32,
    pub source: MountSource,
    pub body: MountBody,
    /// Optional subject filter (keyword mounts usually bind a card).
    pub subject_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct MountTable {
    mounts: BTreeMap<String, Mount>,
}

impl MountTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, mount: Mount) {
        self.mounts.insert(mount.id.clone(), mount);
    }

    pub fn remove(&mut self, id: &str) -> Option<Mount> {
        self.mounts.remove(id)
    }

    pub fn get(&self, id: &str) -> Option<&Mount> {
        self.mounts.get(id)
    }

    pub fn for_timing<'a>(&'a self, timing: &str) -> Vec<&'a Mount> {
        self.mounts
            .values()
            .filter(|m| m.timing == timing)
            .collect()
    }
}

/// Mount rules-builtin auto-engage (game start).
pub fn mount_rules_builtins(table: &mut MountTable) {
    table.insert(Mount {
        id: MOUNT_AUTO_ENGAGE.into(),
        timing: TIMING_COLOCATION.into(),
        priority: mount_band::RULES_BUILTIN,
        source: MountSource::RulesBuiltin,
        body: MountBody::AutoEngage,
        subject_id: None,
    });
}

/// Mount Hunter keyword for one enemy (enter-play / setup).
pub fn mount_keyword_hunter(table: &mut MountTable, enemy_id: impl Into<String>) {
    let enemy_id = enemy_id.into();
    let id = format!("keyword.hunter.{enemy_id}");
    table.insert(Mount {
        id,
        timing: TIMING_ENEMY_3_2.into(),
        priority: mount_band::KEYWORD,
        source: MountSource::Keyword {
            card_id: enemy_id.clone(),
            keyword: "hunter".into(),
        },
        body: MountBody::HunterStep,
        subject_id: Some(enemy_id),
    });
}

#[derive(Clone, Debug, Default)]
pub struct FireContext {
    pub timing: String,
    pub location_id: Option<String>,
    /// Card that just moved / entered (optional).
    pub mover_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FireReport {
    pub timing: String,
    pub considered: Vec<String>,
    pub fired: Vec<String>,
    pub skipped: Vec<String>,
    pub engage_reports: Vec<EngageReport>,
    pub hunter_moved: Vec<String>,
    pub patrol_moved: Vec<String>,
    pub surge_drawn: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MountError {
    Seq(SeqError),
    Engage(EngageError),
    Action(ActionError),
    MissingLocation,
}

/// Emit timing on the bus and fire matching mounts by [`PriorityQueue`] order.
pub fn fire(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    ctx: &FireContext,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    let depth = rt.stack.depth();
    // Record emit; priority on the event is the window's max when mounts exist.
    let mounts = table.for_timing(&ctx.timing);
    let max_pri = mounts.iter().map(|m| m.priority).max();
    rt.bus.emit_priority(
        &ctx.timing,
        TimingSlot::After,
        depth.max(1),
        max_pri,
    );

    let mut report = FireReport {
        timing: ctx.timing.clone(),
        ..FireReport::default()
    };

    let mut queue = PriorityQueue::new();
    for mount in mounts {
        queue.enqueue(mount.priority, mount.id.clone(), mount);
    }
    for mount in queue.drain_sorted() {
        report.considered.push(mount.id.clone());
        match fire_one(snap, rt, mount, ctx, defs, blanks)? {
            FireOne::Fired {
                engage,
                hunter,
                patrol,
                surge,
            } => {
                report.fired.push(mount.id.clone());
                if let Some(e) = engage {
                    report.engage_reports.push(e);
                }
                if let Some(id) = hunter {
                    report.hunter_moved.push(id);
                }
                if let Some(id) = patrol {
                    report.patrol_moved.push(id);
                }
                if let Some(ids) = surge {
                    report.surge_drawn.extend(ids);
                }
            }
            FireOne::Skipped => report.skipped.push(mount.id.clone()),
        }
    }
    Ok(report)
}

enum FireOne {
    Fired {
        engage: Option<EngageReport>,
        hunter: Option<String>,
        patrol: Option<String>,
        surge: Option<Vec<String>>,
    },
    Skipped,
}

fn fire_one(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    mount: &Mount,
    ctx: &FireContext,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    match &mount.body {
        MountBody::AutoEngage => fire_auto_engage(snap, rt, ctx, defs, blanks),
        MountBody::HunterStep => {
            let subject = mount
                .subject_id
                .clone()
                .or_else(|| match &mount.source {
                    MountSource::Keyword { card_id, .. } => Some(card_id.clone()),
                    MountSource::RulesBuiltin => None,
                })
                .unwrap_or_default();
            fire_hunter(snap, rt, subject, defs, blanks)
        }
        MountBody::PatrolStep {
            target_location_id,
        } => {
            let subject = mount
                .subject_id
                .clone()
                .or_else(|| match &mount.source {
                    MountSource::Keyword { card_id, .. } => Some(card_id.clone()),
                    MountSource::RulesBuiltin => None,
                })
                .unwrap_or_default();
            fire_patrol(snap, rt, subject, target_location_id.clone(), defs, blanks)
        }
        MountBody::SurgeRedraw {
            deck_region,
            discard_region,
            limbo_region,
            drawer_id,
        } => {
            let subject = mount.subject_id.clone().unwrap_or_default();
            fire_surge(
                snap,
                rt,
                &subject,
                drawer_id,
                deck_region,
                discard_region,
                limbo_region,
                defs,
                blanks,
            )
        }
        MountBody::Trace => Ok(FireOne::Fired {
            engage: None,
            hunter: None,
            patrol: None,
            surge: None,
        }),
    }
}

fn fire_auto_engage(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    ctx: &FireContext,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    let location_id = ctx
        .location_id
        .as_deref()
        .ok_or(MountError::MissingLocation)?;
    let Some(on_region) = snap.region_id_for_place(location_id, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };
    let occupants: Vec<String> = snap
        .data
        .board
        .regions
        .get(&on_region)
        .map(|r| r.card_ids.clone())
        .unwrap_or_default();

    let investigators: Vec<String> = occupants
        .iter()
        .filter(|id| {
            snap.data
                .board
                .cards
                .get(*id)
                .map(|c| c.card_type == CardType::Investigator)
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    let enemies: Vec<String> = occupants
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
        .collect();

    if investigators.is_empty() || enemies.is_empty() {
        return Ok(FireOne::Skipped);
    }

    // Thin Lead: lowest investigator id.
    let mut invs = investigators;
    invs.sort();
    let lead = invs[0].clone();

    let mut any = false;
    let mut last_engage = None;
    for (i, enemy_id) in enemies.into_iter().enumerate() {
        let from_region = on_region.clone();
        let inv = lead.clone();
        let eid = enemy_id.clone();
        let relation_id = format!("eng_auto_{eid}_{i}");
        let defs = defs;
        let result = rt.nest(
            snap,
            Trigger::new("seq.engage"),
            RunOpts::default(),
            |snap, _rt| {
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
                    Err(e) => Err(SeqError::Halt(format!("engage:{e:?}"))),
                }
            },
        );
        match result {
            Ok(rep) => {
                if rep.engaged {
                    any = true;
                    last_engage = Some(rep);
                }
            }
            Err(SeqError::Cancelled) => {}
            Err(e) => return Err(MountError::Seq(e)),
        }
    }
    if any {
        Ok(FireOne::Fired {
            engage: last_engage,
            hunter: None,
            patrol: None,
            surge: None,
        })
    } else {
        Ok(FireOne::Skipped)
    }
}

fn fire_hunter(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    enemy_id: String,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    if enemy_id.is_empty() {
        return Ok(FireOne::Skipped);
    }
    let Some(enemy) = snap.data.board.cards.get(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return Ok(FireOne::Skipped);
    }
    if !has_effective_keyword(&snap.data, defs, blanks, &enemy_id, "hunter") {
        return Ok(FireOne::Skipped);
    }
    // Engaged → hunter skips (GD HunterKeywordFlow).
    let engaged = snap.data.facts.relations.values().any(|r| {
        matches!(
            &r.body,
            crate::world::RelationBody::Engagement { enemy_id: e, .. } if e == &enemy_id
        )
    });
    if engaged {
        return Ok(FireOne::Skipped);
    }

    let Some(from_loc) = snap.location_of(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    let Some(target_inv) = nearest_investigator(snap, &from_loc) else {
        return Ok(FireOne::Skipped);
    };
    let Some(to_loc) = snap.location_of(&target_inv).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if to_loc == from_loc {
        return Ok(FireOne::Skipped);
    }
    // Thin: one step along a direct connection if any; else skip (full pathfinding later).
    let step = first_step_toward(snap, &from_loc, &to_loc).unwrap_or(to_loc.clone());
    if step == from_loc {
        return Ok(FireOne::Skipped);
    }
    let Some(from_region) = snap.region_id_for_place(&from_loc, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };
    let Some(to_region) = snap.region_id_for_place(&step, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };

    let moved = rt.nest(
        snap,
        Trigger::new("seq.keyword.hunter"),
        RunOpts::default(),
        |snap, _rt| {
            match action::effect_move(
                snap.clone(),
                &MoveSpec {
                    subject_id: enemy_id.clone(),
                    from_region: from_region.clone(),
                    to_region: to_region.clone(),
                    destination_location_id: step.clone(),
                    kind: MoveKind::Move,
                },
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep.moved)
                }
                Err(e) => Err(SeqError::Halt(format!("hunter_move:{e:?}"))),
            }
        },
    );
    match moved {
        Ok(true) => Ok(FireOne::Fired {
            engage: None,
            hunter: Some(enemy_id),
            patrol: None,
            surge: None,
        }),
        Ok(false) => Ok(FireOne::Skipped),
        Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

fn fire_patrol(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    enemy_id: String,
    target_location_id: String,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    if enemy_id.is_empty() || target_location_id.is_empty() {
        return Ok(FireOne::Skipped);
    }
    let Some(enemy) = snap.data.board.cards.get(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return Ok(FireOne::Skipped);
    }
    if !has_effective_keyword(&snap.data, defs, blanks, &enemy_id, "patrol") {
        return Ok(FireOne::Skipped);
    }
    let engaged = snap.data.facts.relations.values().any(|r| {
        matches!(
            &r.body,
            crate::world::RelationBody::Engagement { enemy_id: e, .. } if e == &enemy_id
        )
    });
    if engaged {
        return Ok(FireOne::Skipped);
    }
    let Some(from_loc) = snap.location_of(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if from_loc == target_location_id {
        return Ok(FireOne::Skipped);
    }
    let step =
        first_step_toward(snap, &from_loc, &target_location_id).unwrap_or(target_location_id.clone());
    if step == from_loc {
        return Ok(FireOne::Skipped);
    }
    let Some(from_region) = snap.region_id_for_place(&from_loc, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };
    let Some(to_region) = snap.region_id_for_place(&step, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };
    let moved = rt.nest(
        snap,
        Trigger::new("seq.keyword.patrol"),
        RunOpts::default(),
        |snap, _rt| {
            match action::effect_move(
                snap.clone(),
                &MoveSpec {
                    subject_id: enemy_id.clone(),
                    from_region: from_region.clone(),
                    to_region: to_region.clone(),
                    destination_location_id: step.clone(),
                    kind: MoveKind::Move,
                },
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep.moved)
                }
                Err(e) => Err(SeqError::Halt(format!("patrol_move:{e:?}"))),
            }
        },
    );
    match moved {
        Ok(true) => Ok(FireOne::Fired {
            engage: None,
            hunter: None,
            patrol: Some(enemy_id),
            surge: None,
        }),
        Ok(false) | Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

fn fire_surge(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    card_id: &str,
    drawer_id: &str,
    deck_region: &str,
    discard_region: &str,
    limbo_region: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    if card_id.is_empty() {
        return Ok(FireOne::Skipped);
    }
    if !has_effective_keyword(&snap.data, defs, blanks, card_id, "surge") {
        return Ok(FireOne::Skipped);
    }
    let drawer = drawer_id.to_string();
    let deck = deck_region.to_string();
    let discard = discard_region.to_string();
    let limbo = limbo_region.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new("seq.keyword.surge"),
        RunOpts::default(),
        |snap, rt| {
            // Nested new draw instruction (amount=1); no recursive surge mounts this cut.
            match crate::encounter::draw_encounter(
                snap.clone(),
                rt,
                &crate::encounter::EncounterDrawSpec {
                    drawer_id: drawer.clone(),
                    deck_region: deck.clone(),
                    discard_region: discard.clone(),
                    limbo_region: limbo.clone(),
                    amount: 1,
                },
                &|_| crate::encounter::EncounterCardFlags::default(),
                defs,
                blanks,
                None,
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep.drawn)
                }
                Err(e) => Err(SeqError::Halt(format!("surge:{e:?}"))),
            }
        },
    );
    match nested {
        Ok(drawn) if !drawn.is_empty() => Ok(FireOne::Fired {
            engage: None,
            hunter: None,
            patrol: None,
            surge: Some(drawn),
        }),
        Ok(_) | Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

/// Mount Patrol keyword (target location from Spawn-like ① instruction).
pub fn mount_keyword_patrol(
    table: &mut MountTable,
    enemy_id: impl Into<String>,
    target_location_id: impl Into<String>,
) {
    let enemy_id = enemy_id.into();
    let id = format!("keyword.patrol.{enemy_id}");
    table.insert(Mount {
        id,
        timing: TIMING_ENEMY_3_2.into(),
        priority: mount_band::KEYWORD,
        source: MountSource::Keyword {
            card_id: enemy_id.clone(),
            keyword: "patrol".into(),
        },
        body: MountBody::PatrolStep {
            target_location_id: target_location_id.into(),
        },
        subject_id: Some(enemy_id),
    });
}

/// Mount Surge on after-encounter-card timing (delayed redraw).
pub fn mount_keyword_surge(
    table: &mut MountTable,
    card_id: impl Into<String>,
    drawer_id: impl Into<String>,
    deck_region: impl Into<String>,
    discard_region: impl Into<String>,
    limbo_region: impl Into<String>,
) {
    let card_id = card_id.into();
    let id = format!("keyword.surge.{card_id}");
    table.insert(Mount {
        id,
        timing: TIMING_AFTER_ENCOUNTER_CARD.into(),
        priority: mount_band::KEYWORD,
        source: MountSource::Keyword {
            card_id: card_id.clone(),
            keyword: "surge".into(),
        },
        body: MountBody::SurgeRedraw {
            deck_region: deck_region.into(),
            discard_region: discard_region.into(),
            limbo_region: limbo_region.into(),
            drawer_id: drawer_id.into(),
        },
        subject_id: Some(card_id),
    });
}

fn nearest_investigator(snap: &Snapshot, from_loc: &str) -> Option<String> {
    let mut best: Option<(i32, String)> = None;
    for (id, card) in &snap.data.board.cards {
        if card.card_type != CardType::Investigator {
            continue;
        }
        let Some(loc) = snap.location_of(id) else {
            continue;
        };
        let dist = if loc == from_loc {
            0
        } else if locations_adjacent(snap, from_loc, loc) {
            1
        } else {
            2 // thin: farther unknown
        };
        match &best {
            None => best = Some((dist, id.clone())),
            Some((d, other)) if dist < *d || (dist == *d && id < other) => {
                best = Some((dist, id.clone()));
            }
            _ => {}
        }
    }
    best.map(|(_, id)| id)
}

fn locations_adjacent(snap: &Snapshot, a: &str, b: &str) -> bool {
    let Some(ca) = snap.data.board.cards.get(a) else {
        return false;
    };
    let Some(cb) = snap.data.board.cards.get(b) else {
        return false;
    };
    ca.connections.iter().any(|c| c == b) || cb.connections.iter().any(|c| c == a)
}

fn first_step_toward(snap: &Snapshot, from: &str, to: &str) -> Option<String> {
    if locations_adjacent(snap, from, to) {
        return Some(to.to_string());
    }
    let card = snap.data.board.cards.get(from)?;
    // Thin: pick any connection (deterministic: sorted) that exists.
    let mut cons = card.connections.clone();
    cons.sort();
    cons.into_iter().next()
}

/// After a successful location move: emit colocation and fire mounts (incl. auto-engage).
pub fn after_location_move(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    destination_location_id: &str,
    mover_id: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    after_location_move_with_clues(
        snap,
        rt,
        table,
        destination_location_id,
        mover_id,
        defs,
        blanks,
        0,
    )
}

/// Like [`after_location_move`], then nest reveal_location if investigator enters unrevealed (23 #5).
pub fn after_location_move_with_clues(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    destination_location_id: &str,
    mover_id: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    unrevealed_clue_count: i32,
) -> Result<FireReport, MountError> {
    let mut report = fire(
        snap,
        rt,
        table,
        &FireContext {
            timing: TIMING_COLOCATION.into(),
            location_id: Some(destination_location_id.into()),
            mover_id: Some(mover_id.into()),
        },
        defs,
        blanks,
    )?;
    let reveal = crate::location::maybe_reveal_on_enter(
        snap,
        rt,
        destination_location_id,
        mover_id,
        unrevealed_clue_count,
    )
    .map_err(|e| MountError::Seq(crate::seq::SeqError::Halt(format!("reveal:{e:?}"))))?;
    if reveal.revealed {
        report.fired.push("rules.reveal_location".into());
    }
    Ok(report)
}

/// Enemy phase 3.2: emit ENEMY_3_2 and fire Hunter (etc.) mounts; then colocation if moved.
pub fn fire_enemy_3_2(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    let mut report = fire(
        snap,
        rt,
        table,
        &FireContext {
            timing: TIMING_ENEMY_3_2.into(),
            location_id: None,
            mover_id: None,
        },
        defs,
        blanks,
    )?;
    // Hunter moves establish colocation — fire auto-engage via same mount table.
    let moved = report.hunter_moved.clone();
    for enemy_id in moved {
        if let Some(loc) = snap.location_of(&enemy_id).cloned() {
            let sub = after_location_move(snap, rt, table, &loc, &enemy_id, defs, blanks)?;
            report.engage_reports.extend(sub.engage_reports);
            report.fired.extend(sub.fired);
            report.considered.extend(sub.considered);
        }
    }
    Ok(report)
}

/// Move then unified colocation fire (action / effect entry).
pub fn effect_move_then_mounts(
    snap: Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    spec: &MoveSpec,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<(Snapshot, action::ActionReport, FireReport), MountError> {
    let (snap, move_rep) = action::effect_move(snap, spec).map_err(MountError::Action)?;
    if !move_rep.moved {
        return Ok((snap, move_rep, FireReport::default()));
    }
    let mut snap = snap;
    let fire_rep = after_location_move(
        &mut snap,
        rt,
        table,
        &spec.destination_location_id,
        &spec.subject_id,
        defs,
        blanks,
    )?;
    Ok((snap, move_rep, fire_rep))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::{BTreeMap, BTreeSet};

    fn loc(id: &str, links: &[&str]) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Location,
            owner_id: "scenario".into(),
            controller_id: "scenario".into(),
            face: Face::A,
            exhausted: false,
            connections: links.iter().map(|s| (*s).into()).collect(),
        }
    }

    fn inv(id: &str) -> Card {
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

    fn enemy(id: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Enemy,
            owner_id: "encounter".into(),
            controller_id: "encounter".into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn colocation_snap() -> (Snapshot, DefinitionTable) {
        let mut cards = BTreeMap::new();
        cards.insert("L1".into(), loc("L1", &["L2"]));
        cards.insert("L2".into(), loc("L2", &["L1"]));
        cards.insert("inv1".into(), inv("inv1"));
        cards.insert("E1".into(), enemy("E1"));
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
                card_ids: vec!["E1".into()],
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
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["hunter".into()]),
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    #[test]
    fn rules_builtin_and_keyword_share_table() {
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        mount_keyword_hunter(&mut table, "E1");
        assert_eq!(table.for_timing(TIMING_COLOCATION).len(), 1);
        assert_eq!(table.for_timing(TIMING_ENEMY_3_2).len(), 1);
        assert!(matches!(
            table.get(MOUNT_AUTO_ENGAGE).unwrap().source,
            MountSource::RulesBuiltin
        ));
    }

    #[test]
    fn move_into_enemy_fires_auto_engage_via_mount() {
        let (snap, defs) = colocation_snap();
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        let mut rt = SeqRuntime::new();
        let (out, move_rep, fire_rep) = effect_move_then_mounts(
            snap,
            &mut rt,
            &table,
            &MoveSpec {
                subject_id: "inv1".into(),
                from_region: "on1".into(),
                to_region: "on2".into(),
                destination_location_id: "L2".into(),
                kind: MoveKind::Move,
            },
            &defs,
            None,
        )
        .unwrap();
        assert!(move_rep.moved);
        assert!(fire_rep.fired.iter().any(|id| id == MOUNT_AUTO_ENGAGE));
        assert!(out.is_engaged_with("E1", "inv1"));
        // Nested seq.engage left stack clean.
        assert!(rt.stack.is_empty());
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == TIMING_COLOCATION));
    }

    #[test]
    fn hunter_mount_fires_on_enemy_3_2_then_auto_engage() {
        let (mut snap, defs) = colocation_snap();
        // Put enemy and leave inv on L1; hunter should step L2→L1 then auto-engage.
        // Actually E1 is on L2, inv on L1 — hunter steps toward inv to L1.
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        mount_keyword_hunter(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let report = fire_enemy_3_2(&mut snap, &mut rt, &table, &defs, None).unwrap();
        assert!(report.hunter_moved.iter().any(|id| id == "E1"));
        // Auto-engage after hunter step may move enemy into threat_area.
        assert!(snap.is_engaged_with("E1", "inv1"));
        assert!(report.fired.iter().any(|id| id == MOUNT_AUTO_ENGAGE));
        assert!(snap
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn aloof_skips_auto_engage_inside_mounted_fire() {
        let (snap, mut defs) = colocation_snap();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["aloof".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        let mut rt = SeqRuntime::new();
        let (out, _, fire_rep) = effect_move_then_mounts(
            snap,
            &mut rt,
            &table,
            &MoveSpec {
                subject_id: "inv1".into(),
                from_region: "on1".into(),
                to_region: "on2".into(),
                destination_location_id: "L2".into(),
                kind: MoveKind::Move,
            },
            &defs,
            None,
        )
        .unwrap();
        // Mount considered but engage kernel skipped → mount reports Skipped if no engage.
        assert!(!out.is_engaged_with("E1", "inv1"));
        assert!(fire_rep.skipped.iter().any(|id| id == MOUNT_AUTO_ENGAGE)
            || !fire_rep.engage_reports.iter().any(|r| r.engaged));
    }

    #[test]
    fn patrol_mount_steps_toward_target_on_enemy_3_2() {
        let (mut snap, mut defs) = colocation_snap();
        // E1 on L2; patrol toward L1.
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["patrol".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        mount_keyword_patrol(&mut table, "E1", "L1");
        let mut rt = SeqRuntime::new();
        let report = fire_enemy_3_2(&mut snap, &mut rt, &table, &defs, None).unwrap();
        assert!(report.patrol_moved.iter().any(|id| id == "E1"));
        assert!(snap
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn surge_mount_redraws_after_encounter_card() {
        use crate::encounter::{draw_encounter, EncounterCardFlags, EncounterDrawSpec};
        let mut cards = BTreeMap::new();
        cards.insert("L1".into(), loc("L1", &[]));
        cards.insert("inv1".into(), inv("inv1"));
        for id in ["T1", "T2"] {
            cards.insert(
                id.into(),
                Card {
                    id: id.into(),
                    definition_id: id.into(),
                    card_type: CardType::Treachery,
                    owner_id: "encounter".into(),
                    controller_id: "encounter".into(),
                    face: Face::A,
                    exhausted: false,
                    connections: Vec::new(),
                },
            );
        }
        let mut regions = BTreeMap::new();
        regions.insert(
            "enc_deck".into(),
            Region {
                id: "enc_deck".into(),
                place: "encounter_deck".into(),
                card_ids: vec!["T1".into(), "T2".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "enc_discard".into(),
            Region {
                id: "enc_discard".into(),
                place: "encounter_discard".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "limbo".into(),
            Region {
                id: "limbo".into(),
                place: "limbo".into(),
                ..Region::default()
            },
        );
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
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        let mut defs = DefinitionTable::default();
        defs.insert(
            "T1",
            PrintedProfile {
                keywords: BTreeSet::from(["surge".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut table = MountTable::new();
        mount_keyword_surge(
            &mut table,
            "T1",
            "inv1",
            "enc_deck",
            "enc_discard",
            "limbo",
        );
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                limbo_region: "limbo".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            Some(&table),
        )
        .unwrap();
        assert!(rep.cards[0]
            .after_mounts
            .iter()
            .any(|id| id == "keyword.surge.T1"));
        // Surge nested a second draw → T2 also discarded.
        assert!(out
            .data
            .board
            .regions
            .get("enc_discard")
            .unwrap()
            .card_ids
            .contains(&"T2".into()));
    }

    #[test]
    fn fire_drains_mounts_by_framework_priority() {
        let mut table = MountTable::new();
        table.insert(Mount {
            id: "low".into(),
            timing: "t".into(),
            priority: 40,
            source: MountSource::RulesBuiltin,
            body: MountBody::Trace,
            subject_id: None,
        });
        table.insert(Mount {
            id: "high".into(),
            timing: "t".into(),
            priority: 90,
            source: MountSource::RulesBuiltin,
            body: MountBody::Trace,
            subject_id: None,
        });
        table.insert(Mount {
            id: "mid".into(),
            timing: "t".into(),
            priority: 80,
            source: MountSource::RulesBuiltin,
            body: MountBody::Trace,
            subject_id: None,
        });
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let rep = fire(
            &mut snap,
            &mut rt,
            &table,
            &FireContext {
                timing: "t".into(),
                ..FireContext::default()
            },
            &defs,
            None,
        )
        .unwrap();
        assert_eq!(rep.fired, vec!["high", "mid", "low"]);
        assert_eq!(rep.considered, vec!["high", "mid", "low"]);
        assert_eq!(rt.bus.events[0].priority, Some(90));
    }
}
