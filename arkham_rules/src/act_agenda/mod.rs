//! Shared Act/Agenda advance core (design/02 §7 · 10 §3–4 · prefs 2026-12-03).
//!
//! - Flip / b-side settle / RFG / promote = **one** named flow:
//!   [`ADVANCE_FLOW`] = `seq.act_agenda.advance` → nest [`RESOLVE_BACK_FLOW`].
//! - **Advance conditions stay outside this core** — foldable/queryable
//!   (default doom threshold / clue-spend eligibility; cards may rewrite via
//!   FoldStat · Guard · Proposition). See [`agenda_may_advance`].

use crate::intent::{commit, Intent};
use crate::query::{query_stat, query_stat_for_subject};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{Face, RelationBody, Snapshot, TOKEN_SUPPLY};

/// Shared flip + promote named flow (Act and Agenda).
pub const ADVANCE_FLOW: &str = "seq.act_agenda.advance";
/// B-side settle nested from advance (instruction / encounter-back later).
pub const RESOLVE_BACK_FLOW: &str = "seq.act_agenda.resolve_back";
/// FoldStat key for printed agenda doom threshold (card-bound or global).
pub const STAT_AGENDA_DOOM_THRESHOLD: &str = "agenda_doom_threshold";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActAgendaKind {
    Act,
    Agenda,
}

impl ActAgendaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Act => "act",
            Self::Agenda => "agenda",
        }
    }
}

/// Caller-owned regions for the shared flip core.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActAgendaPlaces {
    /// Region holding the current act/agenda card (`place` = `current_act` / `current_agenda`).
    pub current_region: String,
    /// Sequential deck (`act_deck` / `agenda_deck`).
    pub deck_region: String,
    /// Removed-from-game region for the advancing card (instruction backs).
    pub removed_region: String,
    /// Thin `(→R#)` when the b-side is known at the call site (catalog later).
    pub back_resolution: Option<i32>,
}

impl ActAgendaPlaces {
    pub fn is_ready(&self) -> bool {
        !self.current_region.is_empty()
            && !self.deck_region.is_empty()
            && !self.removed_region.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AdvanceReport {
    pub kind: String,
    pub advanced: bool,
    pub flipped: bool,
    pub flipped_card_id: String,
    pub promoted_card_id: String,
    pub back_settled: bool,
    pub resolution: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActAgendaError {
    MissingRegion(String),
    MissingCard(String),
    CardNotInCurrent(String),
    Commit(crate::intent::CommitError),
    Seq(SeqError),
}

fn current_card_id(snap: &Snapshot, kind: ActAgendaKind) -> String {
    match kind {
        ActAgendaKind::Act => snap.data.framework.current_act_id.clone(),
        ActAgendaKind::Agenda => snap.data.framework.current_agenda_id.clone(),
    }
}

fn set_current_card_id(snap: &mut Snapshot, kind: ActAgendaKind, id: String) {
    match kind {
        ActAgendaKind::Act => snap.data.framework.current_act_id = id,
        ActAgendaKind::Agenda => snap.data.framework.current_agenda_id = id,
    }
}

/// Proposition override of the default advance predicate (card rewrote condition).
///
/// When a matching [`RelationBody::AdvanceCondition`] row exists for this card,
/// its `met` flag **replaces** the default doom/clue base — then Guards still fold.
pub fn proposition_advance_met(
    snap: &Snapshot,
    kind: ActAgendaKind,
    card_id: &str,
) -> Option<bool> {
    if card_id.is_empty() {
        return None;
    }
    let want = kind.as_str();
    let mut found: Option<bool> = None;
    for rel in snap.data.facts.relations.values() {
        match &rel.body {
            RelationBody::AdvanceCondition {
                track,
                card_id: c,
                met,
            } if track == want && c == card_id => {
                found = Some(*met);
            }
            _ => {}
        }
    }
    found
}

/// Effective printed doom threshold after FoldStat (`agenda_doom_threshold`).
pub fn effective_agenda_doom_threshold(snap: &Snapshot, printed: i32) -> i32 {
    let agenda_id = snap.data.framework.current_agenda_id.as_str();
    if agenda_id.is_empty() {
        query_stat(&snap.data, printed, STAT_AGENDA_DOOM_THRESHOLD)
    } else {
        // Card-bound folds first; then any unbound/global same-stat folds.
        let bound = query_stat_for_subject(
            &snap.data,
            printed,
            STAT_AGENDA_DOOM_THRESHOLD,
            agenda_id,
        );
        // If no subject-bound policies matched, bound == printed; still allow
        // global folds via query_stat when they aren't subject-filtered.
        // Avoid double-applying: only use global when no bound delta.
        let global = query_stat(&snap.data, printed, STAT_AGENDA_DOOM_THRESHOLD);
        if bound != printed {
            bound
        } else {
            global
        }
    }
}

/// Sum of all `doom` token stacks on the board (doom in play).
pub fn doom_in_play(snap: &Snapshot) -> i32 {
    snap.data
        .board
        .regions
        .values()
        .map(|r| r.token_stacks.get("doom").copied().unwrap_or(0))
        .sum()
}

fn fold_advance_guards(snap: &Snapshot, kind: ActAgendaKind, card_id: &str, base: bool) -> bool {
    // Seed from default/proposition base, then GuardIntent Advance in policy-id order
    // (Restrict→false, Permit→true). Same door shape as `legal`, but seeded.
    let mut ok = base;
    for policy in snap.data.constraints.policies.values() {
        let crate::world::PolicyBody::GuardIntent { polarity, gate } = &policy.body else {
            continue;
        };
        let crate::world::GatePayload::Advance {
            track,
            card_id: gc,
        } = gate
        else {
            continue;
        };
        if track != kind.as_str() || gc != card_id {
            continue;
        }
        match polarity {
            crate::world::GuardPolarity::Restrict => ok = false,
            crate::world::GuardPolarity::Permit => ok = true,
        }
    }
    ok
}

/// Default **agenda** advance condition (Mythos 1.3 / explicit advance gates).
///
/// 1. Proposition [`RelationBody::AdvanceCondition`] override if present  
/// 2. Else doom-in-play ≥ folded threshold (`STAT_AGENDA_DOOM_THRESHOLD`)  
/// 3. Fold GuardIntent `Advance` Restrict/Permit  
///
/// **Not** consulted inside [`advance`] — callers decide, then nest the shared core.
pub fn agenda_may_advance(snap: &Snapshot, printed_threshold: i32) -> bool {
    let card_id = snap.data.framework.current_agenda_id.clone();
    let base = if let Some(forced) =
        proposition_advance_met(snap, ActAgendaKind::Agenda, &card_id)
    {
        forced
    } else {
        let thr = effective_agenda_doom_threshold(snap, printed_threshold);
        thr > 0 && doom_in_play(snap) >= thr
    };
    fold_advance_guards(snap, ActAgendaKind::Agenda, &card_id, base)
}

/// Default **act** advance condition stub.
///
/// Clue-spend eligibility lives on the player-window ability (cost + Guard);
/// once paid, callers pass `clues_spent_ready=true`. Proposition/Guard still fold.
/// **Not** inside [`advance`].
pub fn act_may_advance(snap: &Snapshot, clues_spent_ready: bool) -> bool {
    let card_id = snap.data.framework.current_act_id.clone();
    let base = if let Some(forced) = proposition_advance_met(snap, ActAgendaKind::Act, &card_id)
    {
        forced
    } else {
        clues_spent_ready
    };
    fold_advance_guards(snap, ActAgendaKind::Act, &card_id, base)
}

fn clear_tokens_on_card(snap: &Snapshot, card_id: &str) -> Vec<Intent> {
    let Some(tok) = snap.region_id_for_place(card_id, "tokens").cloned() else {
        return Vec::new();
    };
    let Some(region) = snap.data.board.regions.get(&tok) else {
        return Vec::new();
    };
    let mut stacks: Vec<(String, i32)> = region
        .token_stacks
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(k, n)| (k.clone(), *n))
        .collect();
    stacks.sort_by(|a, b| a.0.cmp(&b.0));
    stacks
        .into_iter()
        .map(|(token_type, amount)| Intent::TransferToken {
            token_type,
            amount,
            from_region: tok.clone(),
            to_region: TOKEN_SUPPLY.into(),
        })
        .collect()
}

/// Clear every `doom` stack on the board → `$supply` (agenda-advance prelude).
///
/// Agenda-entry consequence after the condition query — **not** part of the
/// shared flip body (act advance does not do this).
pub fn clear_all_doom(snap: Snapshot) -> Result<(Snapshot, i32), crate::intent::CommitError> {
    let mut intents = Vec::new();
    let mut cleared = 0;
    let mut regions: Vec<(String, i32)> = snap
        .data
        .board
        .regions
        .iter()
        .filter_map(|(id, r)| {
            let n = r.token_stacks.get("doom").copied().unwrap_or(0);
            if n > 0 {
                Some((id.clone(), n))
            } else {
                None
            }
        })
        .collect();
    regions.sort_by(|a, b| a.0.cmp(&b.0));
    for (rid, amount) in regions {
        cleared += amount;
        intents.push(Intent::TransferToken {
            token_type: "doom".into(),
            amount,
            from_region: rid,
            to_region: TOKEN_SUPPLY.into(),
        });
    }
    if intents.is_empty() {
        return Ok((snap, 0));
    }
    let (next, _) = commit(snap, &intents)?;
    Ok((next, cleared))
}

fn settle_back(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    kind: ActAgendaKind,
    card_id: &str,
    definition_id: &str,
    resolution: Option<i32>,
) -> Result<(bool, Option<i32>), ActAgendaError> {
    let kind_s = kind.as_str().to_string();
    let cid = card_id.to_string();
    let def = definition_id.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new(RESOLVE_BACK_FLOW),
        RunOpts::default(),
        |snap, _rt| {
            snap.run
                .memory
                .entry("act_agenda".into())
                .or_default()
                .insert("back_settled".into(), "1".into());
            snap.run
                .memory
                .entry("act_agenda".into())
                .or_default()
                .insert("back_card".into(), cid.clone());
            snap.run
                .memory
                .entry("act_agenda".into())
                .or_default()
                .insert("back_definition".into(), def.clone());
            snap.run
                .memory
                .entry("act_agenda".into())
                .or_default()
                .insert("kind".into(), kind_s.clone());
            let mut intents = Vec::new();
            if let Some(r) = resolution {
                intents.push(Intent::ChronicleRemember {
                    key: "scenario_resolution".into(),
                    value: r.to_string(),
                });
            }
            if intents.is_empty() {
                return Ok((true, resolution));
            }
            match commit(snap.clone(), &intents) {
                Ok((next, _)) => {
                    *snap = next;
                    Ok((true, resolution))
                }
                Err(e) => Err(SeqError::Halt(format!("resolve_back:{e:?}"))),
            }
        },
    );
    match nested {
        Ok(v) => Ok(v),
        Err(SeqError::Cancelled) => Ok((false, None)),
        Err(e) => Err(ActAgendaError::Seq(e)),
    }
}

/// Shared Act/Agenda flip core — **no condition checks**.
///
/// 1. Clear tokens on the advancing card  
/// 2. Flip a→b  
/// 3. Nest [`RESOLVE_BACK_FLOW`]  
/// 4. Move advancing card → removed  
/// 5. Promote sequential next (if any)  
///
/// Callers must already have evaluated [`agenda_may_advance`] / [`act_may_advance`]
/// (and agenda prelude [`clear_all_doom`] when appropriate).
pub fn advance(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    kind: ActAgendaKind,
    places: &ActAgendaPlaces,
) -> Result<AdvanceReport, ActAgendaError> {
    let nested = if rt.stack.depth() > 0 {
        rt.nest(
            snap,
            Trigger::new(ADVANCE_FLOW),
            RunOpts::default(),
            |snap, rt| advance_body(snap, rt, kind, places),
        )
    } else {
        rt.run(
            snap,
            Trigger::new(ADVANCE_FLOW),
            RunOpts::default(),
            |snap, rt| advance_body(snap, rt, kind, places),
        )
    };
    match nested {
        Ok(rep) => Ok(rep),
        Err(SeqError::Cancelled) => Ok(AdvanceReport {
            kind: kind.as_str().into(),
            advanced: false,
            ..AdvanceReport::default()
        }),
        Err(e) => Err(ActAgendaError::Seq(e)),
    }
}

fn advance_body(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    kind: ActAgendaKind,
    places: &ActAgendaPlaces,
) -> Result<AdvanceReport, SeqError> {
    match advance_body_inner(snap, rt, kind, places) {
        Ok(rep) => Ok(rep),
        Err(ActAgendaError::Seq(e)) => Err(e),
        Err(e) => Err(SeqError::Halt(format!("act_agenda.advance:{e:?}"))),
    }
}

fn advance_body_inner(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    kind: ActAgendaKind,
    places: &ActAgendaPlaces,
) -> Result<AdvanceReport, ActAgendaError> {
    let mut report = AdvanceReport {
        kind: kind.as_str().into(),
        advanced: true,
        ..AdvanceReport::default()
    };
    snap.run
        .memory
        .entry("act_agenda".into())
        .or_default()
        .insert("advanced".into(), "1".into());
    snap.run
        .memory
        .entry("act_agenda".into())
        .or_default()
        .insert("kind".into(), kind.as_str().into());
    // Legacy agenda memory key (existing 1.3 tests).
    if kind == ActAgendaKind::Agenda {
        snap.run
            .memory
            .entry("agenda".into())
            .or_default()
            .insert("advanced".into(), "1".into());
    }

    let card_id = current_card_id(snap, kind);
    if card_id.is_empty() || !places.is_ready() {
        return Ok(report);
    }
    for rid in [
        &places.current_region,
        &places.deck_region,
        &places.removed_region,
    ] {
        if !snap.data.board.regions.contains_key(rid) {
            return Err(ActAgendaError::MissingRegion(rid.clone()));
        }
    }
    let current = snap
        .data
        .board
        .regions
        .get(&places.current_region)
        .ok_or_else(|| ActAgendaError::MissingRegion(places.current_region.clone()))?;
    if !current.card_ids.iter().any(|c| c == &card_id) {
        return Err(ActAgendaError::CardNotInCurrent(card_id));
    }
    let definition_id = snap
        .data
        .board
        .cards
        .get(&card_id)
        .map(|c| c.definition_id.clone())
        .ok_or_else(|| ActAgendaError::MissingCard(card_id.clone()))?;

    // 1–2. Clear tokens on advancing card + flip a→b.
    let mut intents = clear_tokens_on_card(snap, &card_id);
    intents.push(Intent::SetFace {
        card_id: card_id.clone(),
        face: Face::B,
    });
    let (next, _) = commit(snap.clone(), &intents).map_err(ActAgendaError::Commit)?;
    *snap = next;

    // 3. Nest b-side settle.
    let (settled, resolution) = settle_back(
        snap,
        rt,
        kind,
        &card_id,
        &definition_id,
        places.back_resolution,
    )?;
    report.back_settled = settled;
    report.resolution = resolution;
    report.flipped = true;
    report.flipped_card_id = card_id.clone();

    // 4. Advancing card → removed from game.
    let (next, _) = commit(
        snap.clone(),
        &[Intent::MoveCard {
            card_id: card_id.clone(),
            from_region: places.current_region.clone(),
            to_region: places.removed_region.clone(),
        }],
    )
    .map_err(ActAgendaError::Commit)?;
    *snap = next;
    set_current_card_id(snap, kind, String::new());

    // 5. Promote sequential next.
    let next_id = snap
        .data
        .board
        .regions
        .get(&places.deck_region)
        .and_then(|r| r.card_ids.first().cloned());
    if let Some(promoted) = next_id {
        let (next, _) = commit(
            snap.clone(),
            &[
                Intent::MoveCard {
                    card_id: promoted.clone(),
                    from_region: places.deck_region.clone(),
                    to_region: places.current_region.clone(),
                },
                Intent::SetFace {
                    card_id: promoted.clone(),
                    face: Face::A,
                },
            ],
        )
        .map_err(ActAgendaError::Commit)?;
        *snap = next;
        set_current_card_id(snap, kind, promoted.clone());
        report.promoted_card_id = promoted;
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::guard_policy;
    use crate::query::fold_stat_policy;
    use crate::world::{
        Board, Card, CardType, Face, GatePayload, GuardPolarity, InfoShell, ModifierPayload,
        Region, Relation, Subject,
    };
    use std::collections::BTreeMap;

    fn card(id: &str, def: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: def.into(),
            card_type: CardType::Agenda,
            face: Face::A,
            ..Card::default()
        }
    }

    fn region(id: &str, place: &str, cards: Vec<&str>) -> Region {
        Region {
            id: id.into(),
            place: place.into(),
            card_ids: cards.into_iter().map(String::from).collect(),
            ..Region::default()
        }
    }

    fn base_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("ag1".into(), card("ag1", "agenda_1"));
        cards.insert("ag2".into(), card("ag2", "agenda_2"));
        let mut regions = BTreeMap::new();
        regions.insert(
            "ag1_tok".into(),
            Region {
                id: "ag1_tok".into(),
                place: "tokens".into(),
                host_card_id: "ag1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "cur".into(),
            region("cur", "current_agenda", vec!["ag1"]),
        );
        regions.insert(
            "deck".into(),
            Region {
                id: "deck".into(),
                place: "agenda_deck".into(),
                card_ids: vec!["ag2".into()],
                shape: crate::world::RegionShape::Deck,
                ..Region::default()
            },
        );
        regions.insert(
            "rfg".into(),
            region("rfg", "removed", vec![]),
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.framework.current_agenda_id = "ag1".into();
        snap
    }

    fn places() -> ActAgendaPlaces {
        ActAgendaPlaces {
            current_region: "cur".into(),
            deck_region: "deck".into(),
            removed_region: "rfg".into(),
            back_resolution: Some(2),
        }
    }

    #[test]
    fn condition_doom_threshold_foldable() {
        let mut snap = base_snap();
        snap.data.board.regions.get_mut("ag1_tok").unwrap().token_stacks =
            BTreeMap::from([("doom".into(), 2)]);
        assert!(!agenda_may_advance(&snap, 3));
        assert!(agenda_may_advance(&snap, 2));

        // FoldStat +1 threshold on this agenda → printed 2 becomes effective 3.
        let p = fold_stat_policy(
            "thr+",
            "ag1",
            ModifierPayload {
                stat: STAT_AGENDA_DOOM_THRESHOLD.into(),
                op: "add".into(),
                value: 1,
                ..ModifierPayload::default()
            },
        );
        snap.data.constraints.policies.insert(p.shell.id.clone(), p);
        assert_eq!(effective_agenda_doom_threshold(&snap, 2), 3);
        assert!(!agenda_may_advance(&snap, 2));
        snap.data.board.regions.get_mut("ag1_tok").unwrap().token_stacks =
            BTreeMap::from([("doom".into(), 3)]);
        assert!(agenda_may_advance(&snap, 2));
    }

    #[test]
    fn condition_guard_permit_and_proposition() {
        let mut snap = base_snap();
        // Below threshold, but Permit Guard allows advance.
        assert!(!agenda_may_advance(&snap, 2));
        let g = guard_policy(
            "permit_adv",
            "ag1",
            GuardPolarity::Permit,
            GatePayload::Advance {
                track: "agenda".into(),
                card_id: "ag1".into(),
            },
        );
        snap.data.constraints.policies.insert(g.shell.id.clone(), g);
        assert!(agenda_may_advance(&snap, 2));

        // Proposition override forces unmet despite Permit… then Restrict wins last?
        // Clear guards; proposition met=false.
        snap.data.constraints.policies.clear();
        snap.data.facts.relations.insert(
            "ovr".into(),
            Relation {
                shell: InfoShell {
                    id: "ovr".into(),
                    source_card_id: "ag1".into(),
                    subject: Subject::Bound {
                        card_id: "ag1".into(),
                    },
                    lifetime: "while_in_play".into(),
                    bound_id: String::new(),
                },
                body: RelationBody::AdvanceCondition {
                    track: "agenda".into(),
                    card_id: "ag1".into(),
                    met: false,
                },
            },
        );
        snap.data.board.regions.get_mut("ag1_tok").unwrap().token_stacks =
            BTreeMap::from([("doom".into(), 99)]);
        assert!(!agenda_may_advance(&snap, 1));
    }

    #[test]
    fn shared_advance_flips_settles_promotes() {
        let mut snap = base_snap();
        snap.data.board.regions.get_mut("ag1_tok").unwrap().token_stacks =
            BTreeMap::from([("doom".into(), 1), ("clue".into(), 1)]);
        let mut rt = SeqRuntime::new();
        let rep = advance(&mut snap, &mut rt, ActAgendaKind::Agenda, &places()).unwrap();
        assert!(rep.advanced);
        assert!(rep.flipped);
        assert_eq!(rep.flipped_card_id, "ag1");
        assert_eq!(rep.promoted_card_id, "ag2");
        assert!(rep.back_settled);
        assert_eq!(rep.resolution, Some(2));
        assert_eq!(snap.data.board.cards["ag1"].face, Face::B);
        assert!(snap.data.board.regions["rfg"]
            .card_ids
            .contains(&"ag1".to_string()));
        assert!(snap.data.board.regions["cur"]
            .card_ids
            .contains(&"ag2".to_string()));
        assert_eq!(snap.data.framework.current_agenda_id, "ag2");
        assert_eq!(
            snap.data
                .facts
                .chronicle
                .remembered
                .get("scenario_resolution"),
            Some(&"2".into())
        );
        // Advancing-card tokens cleared (doom on card + clue).
        assert_eq!(snap.token_on_card("ag1", "doom"), 0);
        assert_eq!(snap.token_on_card("ag1", "clue"), 0);
    }

    #[test]
    fn act_and_agenda_share_advance_flow_id() {
        assert_eq!(ADVANCE_FLOW, "seq.act_agenda.advance");
        assert_eq!(RESOLVE_BACK_FLOW, "seq.act_agenda.resolve_back");
        let mut snap = base_snap();
        // Rebadge as act deck for kind=Act path.
        snap.data.board.cards.get_mut("ag1").unwrap().card_type = CardType::Act;
        snap.data.board.cards.get_mut("ag2").unwrap().card_type = CardType::Act;
        snap.data.framework.current_act_id = "ag1".into();
        snap.data.framework.current_agenda_id.clear();
        snap.data.board.regions.get_mut("cur").unwrap().place = "current_act".into();
        snap.data.board.regions.get_mut("deck").unwrap().place = "act_deck".into();
        let mut rt = SeqRuntime::new();
        let rep = advance(&mut snap, &mut rt, ActAgendaKind::Act, &places()).unwrap();
        assert!(rep.flipped);
        assert_eq!(rep.kind, "act");
        assert_eq!(snap.data.framework.current_act_id, "ag2");
    }
}
