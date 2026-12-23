//! Shared Act/Agenda advance + flip-face settle (design/02 §7 · 10 §3–5).
//!
//! Flip / b-side settle / RFG / promote = **one** named flow:
//! [`ADVANCE_FLOW`] = `seq.act_agenda.advance` → nest [`RESOLVE_BACK_FLOW`].
//!
//! **Entries are trigger-style — not foldable condition queries:**
//! - Agenda built-in: Mythos 1.3 doom ≥ printed threshold (no `Objective –`)
//! - Act default: `[free]` spend-clues ability → nest this core
//! - `Objective –` / Forced / card text that says advance → ability/effect fires,
//!   then nest this same core (Grimoire: Objective overrides *when/how*, as
//!   ability text — not FoldStat/Guard over a universal predicate)
//!
//! **Flip-face settle** ([`RESOLVE_BACK_FLOW`]) is shared with story cards that
//! settle an effect body on flip ([`flip_and_settle`]) — same body runner, no
//! separate story mechanism. PI/Gate UI deferred; silent defaults only.
//!
//! **OQ-02-02 (flip unregister):** on a→b, expire a-face `while_in_play`
//! mounts (Restrict / lasting) in the same Intent package as [`Intent::SetFace`].
//! Effect-created Delayed (`until_fired` / `duration`) **keep**. Advance RFG
//! uses raw [`Intent::MoveCard`] (not [`crate::zone::zone_move`]), so flip must
//! unregister here — leave-play cleanup does not run on the RFG brick.
//!
//! Encounter-type reverse nests existing [`ENCOUNTER_BACK_FLOW`] =
//! `seq.encounter.resolve_card` (`as_drawn=false`) → same spawn/revelation kernel.

use crate::characteristic::DefinitionTable;
use crate::encounter::{
    resolve_card, EncounterCardFlags, EncounterCardReport, EncounterError, ResolveCardSpec,
};
use crate::intent::{commit, Intent};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{CardType, Face, Snapshot, TOKEN_SUPPLY};
use crate::zone::while_in_play_expire_intents;

/// Shared flip + promote named flow (Act and Agenda).
pub const ADVANCE_FLOW: &str = "seq.act_agenda.advance";
/// Flip-face settle nested from advance (and story flip). Instruction / nest /
/// `(→R#)` / encounter-type reverse.
pub const RESOLVE_BACK_FLOW: &str = "seq.act_agenda.resolve_back";
/// Encounter-type reverse: nest `seq.encounter.resolve_card` (`as_drawn=false`).
pub const ENCOUNTER_BACK_FLOW: &str = "seq.encounter.resolve_card";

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

/// Thin Composition / named-flow stand-in for flip-face effect bodies.
///
/// Act/Agenda instruction backs and story-card flip text share this enum.
/// Full Composition interpreter / catalog compile remain later; leaves here
/// are Intents, nest of existing `seq.*`, or `(→R#)`.
#[derive(Clone, Debug, Default)]
pub enum FlipBody {
    /// Empty settle (framework-complete; no world write).
    #[default]
    Empty,
    /// Physical / information leaf intents (instruction-face atom).
    Intents(Vec<Intent>),
    /// `(→R#)` → nest [`crate::scenario::ENTER_RESOLUTION_FLOW`].
    Resolution(i32),
    /// Encounter-type reverse: nest [`ENCOUNTER_BACK_FLOW`] (`as_drawn=false`).
    /// Runs full spawn/revelation via the shared encounter kernel — **not** a
    /// parallel path. Advance must **not** RFG the card (spawn/discard/place owns it).
    EncounterBack {
        /// Silent default drawer ("you") — usually lead.
        drawer_id: String,
        /// Limbo region for the shared resolve_card entry.
        limbo_region: String,
        /// Encounter discard (treachery G4 / spawn-failed cleanup).
        discard_region: String,
        /// Printed reverse cardtype (enemy / treachery / location) for G4 routing.
        back_card_type: CardType,
        /// Revelation / peril / spawn-instruction flags (no back_effects catalog).
        flags: EncounterCardFlags,
    },
    /// Nest an existing named flow (timing anchor); empty RESOLVE body.
    NestFlow {
        flow_id: String,
    },
    /// Then / Seq of flip-face steps.
    Then(Vec<FlipBody>),
}

impl FlipBody {
    pub fn resolution(n: i32) -> Self {
        Self::Resolution(n)
    }

    pub fn intents(intents: Vec<Intent>) -> Self {
        Self::Intents(intents)
    }

    pub fn is_encounter_back(&self) -> bool {
        match self {
            Self::EncounterBack { .. } => true,
            Self::Then(steps) => steps.iter().any(|s| s.is_encounter_back()),
            _ => false,
        }
    }
}

/// Caller-owned regions + b-side body for the shared flip core.
#[derive(Clone, Debug, Default)]
pub struct ActAgendaPlaces {
    /// Region holding the current act/agenda card (`place` = `current_act` / `current_agenda`).
    pub current_region: String,
    /// Sequential deck (`act_deck` / `agenda_deck`).
    pub deck_region: String,
    /// Removed-from-game region for the advancing card (instruction backs).
    pub removed_region: String,
    /// Convenience `(→R#)` when body is otherwise empty (catalog / call-site).
    pub back_resolution: Option<i32>,
    /// Full flip-face body (Composition stand-in). Wins over [`Self::back_resolution`]
    /// unless [`FlipBody::Empty`].
    pub back_body: FlipBody,
}

impl ActAgendaPlaces {
    pub fn is_ready(&self) -> bool {
        !self.current_region.is_empty()
            && !self.deck_region.is_empty()
            && !self.removed_region.is_empty()
    }

    /// Effective b-side body: non-empty [`Self::back_body`], else `back_resolution`.
    pub fn effective_back_body(&self) -> FlipBody {
        match &self.back_body {
            FlipBody::Empty => match self.back_resolution {
                Some(n) if n >= 1 => FlipBody::Resolution(n),
                _ => FlipBody::Empty,
            },
            other => other.clone(),
        }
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
    /// Encounter-type reverse: card not moved to removed.
    pub encounter_back: bool,
    /// a-face `while_in_play` lasting ids removed on flip (OQ-02-02).
    pub face_a_unregistered: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlipSettleReport {
    pub settled: bool,
    pub resolution: Option<i32>,
    pub encounter_back: bool,
    pub flipped_card_id: String,
    pub definition_id: String,
    pub source: String,
    pub steps: Vec<String>,
    /// Filled when [`FlipBody::EncounterBack`] ran the shared resolve_card kernel.
    pub encounter_report: Option<EncounterCardReport>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActAgendaError {
    MissingRegion(String),
    MissingCard(String),
    CardNotInCurrent(String),
    Commit(crate::intent::CommitError),
    Seq(SeqError),
    Encounter(EncounterError),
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

/// Sum of all `doom` token stacks on the board (doom in play).
pub fn doom_in_play(snap: &Snapshot) -> i32 {
    snap.data
        .board
        .regions
        .values()
        .map(|r| r.token_stacks.get("doom").copied().unwrap_or(0))
        .sum()
}

/// Mythos 1.3 built-in gate: printed doom threshold, no Objective on the agenda.
///
/// Grimoire: if the agenda has `Objective –` requirements, 1.3 does **not**
/// auto-advance — the Objective ability fires instead (trigger), then nests
/// [`advance`]. Explicit card text that advances the agenda is likewise a
/// trigger/effect entry, not a folded rewrite of this predicate.
pub fn mythos_doom_threshold_met(
    snap: &Snapshot,
    printed_threshold: i32,
    agenda_has_objective: bool,
) -> bool {
    if agenda_has_objective || printed_threshold <= 0 {
        return false;
    }
    doom_in_play(snap) >= printed_threshold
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
/// Agenda-entry consequence (Grimoire advance step 1) — **not** part of the
/// shared flip body for acts.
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

fn write_flip_memory(
    snap: &mut Snapshot,
    source: &str,
    card_id: &str,
    definition_id: &str,
    kind: &str,
) {
    let slot = snap.run.memory.entry("act_agenda".into()).or_default();
    slot.insert("back_settled".into(), "1".into());
    slot.insert("back_card".into(), card_id.into());
    slot.insert("back_definition".into(), definition_id.into());
    slot.insert("kind".into(), kind.into());
    slot.insert("source".into(), source.into());
}

fn apply_flip_body_inner(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    body: &FlipBody,
    card_id: &str,
    definition_id: &str,
    source: &str,
    report: &mut FlipSettleReport,
) -> Result<(), ActAgendaError> {
    match body {
        FlipBody::Empty => {
            report.steps.push("empty".into());
            Ok(())
        }
        FlipBody::Intents(intents) => {
            if !intents.is_empty() {
                let (next, _) =
                    commit(snap.clone(), intents).map_err(ActAgendaError::Commit)?;
                *snap = next;
            }
            report.steps.push("intents".into());
            Ok(())
        }
        FlipBody::Resolution(n) => {
            match crate::scenario::enter_numbered_resolution(
                snap,
                rt,
                *n,
                &format!("{source}:{definition_id}"),
            ) {
                Ok(_) => {
                    report.resolution = Some(*n);
                    report.steps.push("resolution".into());
                    Ok(())
                }
                Err(crate::scenario::ScenarioError::Seq(e)) => Err(ActAgendaError::Seq(e)),
                Err(e) => Err(ActAgendaError::Seq(SeqError::Halt(format!(
                    "resolve_back.resolution:{e:?}"
                )))),
            }
        }
        FlipBody::EncounterBack {
            drawer_id,
            limbo_region,
            discard_region,
            back_card_type,
            flags,
        } => {
            // Route G4 by printed reverse cardtype (Face already B from caller).
            if let Some(card) = snap.data.board.cards.get_mut(card_id) {
                card.card_type = *back_card_type;
            }
            let drawer = drawer_id.clone();
            let cid = card_id.to_string();
            let def = definition_id.to_string();
            let limbo = limbo_region.clone();
            let discard = discard_region.clone();
            let flags = flags.clone();
            let nested = rt.nest(
                snap,
                Trigger::new(ENCOUNTER_BACK_FLOW),
                RunOpts::default(),
                |snap, rt| {
                    let slot = snap.run.memory.entry("encounter_back".into()).or_default();
                    slot.insert("card_id".into(), cid.clone());
                    slot.insert("definition_id".into(), def.clone());
                    slot.insert("drawer_id".into(), drawer.clone());
                    slot.insert("as_drawn".into(), "0".into());
                    let defs = DefinitionTable::default();
                    let (next, card_rep) = resolve_card(
                        snap.clone(),
                        rt,
                        &ResolveCardSpec {
                            drawer_id: drawer.clone(),
                            card_id: cid.clone(),
                            limbo_region: limbo.clone(),
                            transit_region: String::new(),
                            discard_region: discard.clone(),
                            as_drawn: false,
                        },
                        &flags,
                        &defs,
                        None,
                        None,
                    )
                    .map_err(|e| SeqError::Halt(format!("encounter_back.resolve_card:{e:?}")))?;
                    *snap = next;
                    Ok(card_rep)
                },
            );
            match nested {
                Ok(card_rep) => {
                    report.encounter_back = true;
                    report.steps.push("encounter_back".into());
                    if card_rep.revelation_nested {
                        report.steps.push("encounter_revelation".into());
                    }
                    if card_rep.spawned {
                        report.steps.push("encounter_spawn".into());
                    }
                    if card_rep.discarded {
                        report.steps.push("encounter_discard".into());
                    }
                    if !card_rep.when_draw_opened {
                        report.steps.push("no_when_drawn".into());
                    }
                    report.encounter_report = Some(card_rep);
                    Ok(())
                }
                Err(SeqError::Cancelled) => {
                    report.encounter_back = true;
                    report.steps.push("encounter_back_cancelled".into());
                    Ok(())
                }
                Err(e) => Err(ActAgendaError::Seq(e)),
            }
        }
        FlipBody::NestFlow { flow_id } => {
            let fid = flow_id.clone();
            let nested = rt.nest(
                snap,
                Trigger::new(&fid),
                RunOpts::default(),
                |snap, _rt| {
                    snap.run
                        .memory
                        .entry("act_agenda".into())
                        .or_default()
                        .insert("nested_flow".into(), fid.clone());
                    Ok(())
                },
            );
            match nested {
                Ok(()) => {
                    report.steps.push(format!("nest:{flow_id}"));
                    Ok(())
                }
                Err(SeqError::Cancelled) => {
                    report.steps.push(format!("nest_cancelled:{flow_id}"));
                    Ok(())
                }
                Err(e) => Err(ActAgendaError::Seq(e)),
            }
        }
        FlipBody::Then(steps) => {
            report.steps.push("then".into());
            for step in steps {
                apply_flip_body_inner(snap, rt, step, card_id, definition_id, source, report)?;
            }
            Ok(())
        }
    }
}

/// Shared flip-face settle under [`RESOLVE_BACK_FLOW`] (Act/Agenda b · story).
///
/// Does **not** SetFace — caller flips first (advance or [`flip_and_settle`]).
pub fn settle_flip_body(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    card_id: &str,
    definition_id: &str,
    body: &FlipBody,
    source: &str,
) -> Result<FlipSettleReport, ActAgendaError> {
    let mut report = FlipSettleReport {
        flipped_card_id: card_id.into(),
        definition_id: definition_id.into(),
        source: source.into(),
        ..FlipSettleReport::default()
    };
    let kind = source.to_string();
    let cid = card_id.to_string();
    let def = definition_id.to_string();
    let body = body.clone();
    let src = source.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new(RESOLVE_BACK_FLOW),
        RunOpts::default(),
        |snap, rt| {
            write_flip_memory(snap, &src, &cid, &def, &kind);
            match apply_flip_body_inner(snap, rt, &body, &cid, &def, &src, &mut report) {
                Ok(()) => {
                    report.settled = true;
                    Ok(report.clone())
                }
                Err(ActAgendaError::Seq(e)) => Err(e),
                Err(e) => Err(SeqError::Halt(format!("resolve_back:{e:?}"))),
            }
        },
    );
    match nested {
        Ok(rep) => Ok(rep),
        Err(SeqError::Cancelled) => Ok(FlipSettleReport {
            settled: false,
            flipped_card_id: card_id.into(),
            definition_id: definition_id.into(),
            source: source.into(),
            ..FlipSettleReport::default()
        }),
        Err(e) => Err(ActAgendaError::Seq(e)),
    }
}

/// Story / non-advance flip: [`Intent::SetFace`] then nest the same settle as
/// Act/Agenda b ([`settle_flip_body`] / [`RESOLVE_BACK_FLOW`]).
///
/// No RFG / promote — those stay on [`advance`] only.
pub fn flip_and_settle(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    card_id: &str,
    to_face: Face,
    body: &FlipBody,
    source: &str,
) -> Result<FlipSettleReport, ActAgendaError> {
    if !snap.data.board.cards.contains_key(card_id) {
        return Err(ActAgendaError::MissingCard(card_id.into()));
    }
    let definition_id = snap
        .data
        .board
        .cards
        .get(card_id)
        .map(|c| c.definition_id.clone())
        .unwrap_or_default();
    let (next, _) = commit(
        snap.clone(),
        &[Intent::SetFace {
            card_id: card_id.into(),
            face: to_face,
        }],
    )
    .map_err(ActAgendaError::Commit)?;
    *snap = next;
    settle_flip_body(snap, rt, card_id, &definition_id, body, source)
}

fn settle_back(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    kind: ActAgendaKind,
    card_id: &str,
    definition_id: &str,
    body: &FlipBody,
) -> Result<FlipSettleReport, ActAgendaError> {
    settle_flip_body(
        snap,
        rt,
        card_id,
        definition_id,
        body,
        kind.as_str(),
    )
}

/// Shared Act/Agenda flip core — **no entry conditions**.
///
/// 1. Clear tokens on the advancing card  
/// 2. Flip a→b **and** unregister a-face `while_in_play` (OQ-02-02; Delayed keep)  
/// 3. Nest [`RESOLVE_BACK_FLOW`] (instruction / nest / `(→R#)` / encounter)  
/// 4. Move advancing card → removed (**skip** on encounter-type reverse)  
/// 5. Promote sequential next (if any)  
///
/// Call after the entry trigger decided to advance (1.3 / Objective ability /
/// spend-clues / explicit effect). Agenda prelude [`clear_all_doom`] stays
/// with the agenda entry.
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

    let mut intents = clear_tokens_on_card(snap, &card_id);
    intents.push(Intent::SetFace {
        card_id: card_id.clone(),
        face: Face::B,
    });
    // OQ-02-02: a face leaves play on flip — drop WHILE_IN_PLAY; keep Delayed.
    let (expire, face_a_gone) = while_in_play_expire_intents(snap, &card_id);
    intents.extend(expire);
    let (next, _) = commit(snap.clone(), &intents).map_err(ActAgendaError::Commit)?;
    *snap = next;
    report.face_a_unregistered = face_a_gone;

    let body = places.effective_back_body();
    let settle = settle_back(snap, rt, kind, &card_id, &definition_id, &body)?;
    report.back_settled = settle.settled;
    report.resolution = settle.resolution;
    report.encounter_back = settle.encounter_back;
    report.flipped = true;
    report.flipped_card_id = card_id.clone();

    // Instruction backs → RFG. Encounter-type reverse stays for spawn/discard/place.
    if !settle.encounter_back {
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
    }
    set_current_card_id(snap, kind, String::new());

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
    use crate::world::{Board, Card, CardType, Face, Region};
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
            "lead".into(),
            Card {
                id: "lead".into(),
                definition_id: "lead".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "lead".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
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
        regions.insert("cur".into(), region("cur", "current_agenda", vec!["ag1"]));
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
        regions.insert("rfg".into(), region("rfg", "removed", vec![]));
        regions.insert("supply".into(), region("supply", "supply", vec![]));
        regions.insert(
            "limbo".into(),
            Region {
                id: "limbo".into(),
                place: "limbo".into(),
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
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["lead".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "threat".into(),
            Region {
                id: "threat".into(),
                place: "threat_area".into(),
                host_card_id: "lead".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.framework.current_agenda_id = "ag1".into();
        snap
    }

    fn encounter_back_enemy() -> FlipBody {
        FlipBody::EncounterBack {
            drawer_id: "lead".into(),
            limbo_region: "limbo".into(),
            discard_region: "enc_discard".into(),
            back_card_type: CardType::Enemy,
            flags: EncounterCardFlags::default(),
        }
    }

    fn encounter_back_treachery(has_revelation: bool) -> FlipBody {
        FlipBody::EncounterBack {
            drawer_id: "lead".into(),
            limbo_region: "limbo".into(),
            discard_region: "enc_discard".into(),
            back_card_type: CardType::Treachery,
            flags: EncounterCardFlags {
                has_revelation,
                ..EncounterCardFlags::default()
            },
        }
    }

    fn places() -> ActAgendaPlaces {
        ActAgendaPlaces {
            current_region: "cur".into(),
            deck_region: "deck".into(),
            removed_region: "rfg".into(),
            back_resolution: Some(2),
            ..ActAgendaPlaces::default()
        }
    }

    #[test]
    fn mythos_1_3_gate_is_plain_threshold_not_fold() {
        let mut snap = base_snap();
        snap.data.board.regions.get_mut("ag1_tok").unwrap().token_stacks =
            BTreeMap::from([("doom".into(), 2)]);
        assert!(!mythos_doom_threshold_met(&snap, 3, false));
        assert!(mythos_doom_threshold_met(&snap, 2, false));
        // Objective on the agenda → 1.3 does not auto-fire; Objective ability does.
        assert!(!mythos_doom_threshold_met(&snap, 2, true));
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
        assert!(!rep.encounter_back);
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
        assert_eq!(
            snap.run.framework.step,
            crate::scenario::SCENARIO_RESOLUTION_STEP
        );
        assert_eq!(snap.token_on_card("ag1", "doom"), 0);
        assert_eq!(snap.token_on_card("ag1", "clue"), 0);
    }

    #[test]
    fn act_and_agenda_share_advance_flow_id() {
        assert_eq!(ADVANCE_FLOW, "seq.act_agenda.advance");
        assert_eq!(RESOLVE_BACK_FLOW, "seq.act_agenda.resolve_back");
        let mut snap = base_snap();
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

    #[test]
    fn advance_runs_instruction_body_intents() {
        let mut snap = base_snap();
        // Put a marker token on supply → move to agenda tokens via body.
        snap.data.board.regions.get_mut("supply").unwrap().token_stacks =
            BTreeMap::from([("clue".into(), 3)]);
        let places = ActAgendaPlaces {
            current_region: "cur".into(),
            deck_region: "deck".into(),
            removed_region: "rfg".into(),
            back_body: FlipBody::Then(vec![
                FlipBody::Intents(vec![Intent::TransferToken {
                    token_type: "clue".into(),
                    amount: 2,
                    from_region: "supply".into(),
                    to_region: "ag1_tok".into(),
                }]),
                FlipBody::Resolution(1),
            ]),
            ..ActAgendaPlaces::default()
        };
        let mut rt = SeqRuntime::new();
        let rep = advance(&mut snap, &mut rt, ActAgendaKind::Agenda, &places).unwrap();
        assert!(rep.back_settled);
        assert_eq!(rep.resolution, Some(1));
        // Tokens cleared from advancing card before settle; body wrote clues onto
        // ag1_tok then card RFG'd — clue stack remains on the tokens region.
        assert_eq!(
            snap.data.board.regions["ag1_tok"]
                .token_stacks
                .get("clue")
                .copied()
                .unwrap_or(0),
            2
        );
        assert_eq!(
            snap.data
                .facts
                .chronicle
                .remembered
                .get("scenario_resolution"),
            Some(&"1".into())
        );
    }

    #[test]
    fn encounter_back_enemy_spawns_skips_rfg_and_promotes() {
        let mut snap = base_snap();
        let places = ActAgendaPlaces {
            current_region: "cur".into(),
            deck_region: "deck".into(),
            removed_region: "rfg".into(),
            back_body: encounter_back_enemy(),
            ..ActAgendaPlaces::default()
        };
        let mut rt = SeqRuntime::new();
        let rep = advance(&mut snap, &mut rt, ActAgendaKind::Agenda, &places).unwrap();
        assert!(rep.encounter_back);
        assert!(rep.back_settled);
        assert!(rep.flipped);
        // Not RFG'd — spawn owns placement (threat of lead).
        assert!(!snap.data.board.regions["rfg"]
            .card_ids
            .contains(&"ag1".to_string()));
        assert!(snap.is_engaged_with("ag1", "lead"));
        assert!(snap
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"ag1".into()));
        assert_eq!(snap.data.board.cards["ag1"].card_type, CardType::Enemy);
        assert_eq!(snap.data.board.cards["ag1"].face, Face::B);
        // Promoted next still enters current.
        assert!(snap.data.board.regions["cur"]
            .card_ids
            .contains(&"ag2".to_string()));
        assert_eq!(snap.data.framework.current_agenda_id, "ag2");
        assert_eq!(
            snap.run.memory.get("encounter_back").and_then(|m| m.get("as_drawn")),
            Some(&"0".into())
        );
    }

    #[test]
    fn encounter_back_treachery_revelation_discard_no_when_drawn() {
        let mut snap = base_snap();
        // Advance: promote + no RFG + discard via shared resolve_card.
        let places = ActAgendaPlaces {
            current_region: "cur".into(),
            deck_region: "deck".into(),
            removed_region: "rfg".into(),
            back_body: encounter_back_treachery(true),
            ..ActAgendaPlaces::default()
        };
        let mut rt = SeqRuntime::new();
        let adv = advance(&mut snap, &mut rt, ActAgendaKind::Agenda, &places).unwrap();
        assert!(adv.encounter_back);
        assert!(adv.back_settled);
        assert!(!snap.data.board.regions["rfg"]
            .card_ids
            .contains(&"ag1".to_string()));
        assert!(snap
            .data
            .board
            .regions
            .get("enc_discard")
            .unwrap()
            .card_ids
            .contains(&"ag1".into()));
        assert_eq!(snap.data.board.cards["ag1"].card_type, CardType::Treachery);
        assert_eq!(snap.data.framework.current_agenda_id, "ag2");

        // Fresh settle path asserts revelation nest + no when-drawn window.
        let mut snap2 = base_snap();
        let (next, _) = commit(
            snap2.clone(),
            &[Intent::SetFace {
                card_id: "ag1".into(),
                face: Face::B,
            }],
        )
        .unwrap();
        snap2 = next;
        let mut rt2 = SeqRuntime::new();
        let settle = settle_flip_body(
            &mut snap2,
            &mut rt2,
            "ag1",
            "agenda_1",
            &encounter_back_treachery(true),
            "agenda",
        )
        .unwrap();
        assert!(settle.steps.contains(&"encounter_revelation".into()));
        assert!(settle.steps.contains(&"encounter_discard".into()));
        assert!(settle.steps.contains(&"no_when_drawn".into()));
        let card_rep = settle.encounter_report.as_ref().unwrap();
        assert!(card_rep.revelation_nested);
        assert!(card_rep.discarded);
        assert!(!card_rep.when_draw_opened);
        assert!(!card_rep.steps.iter().any(|s| *s == "when_draw"));
        assert_eq!(
            snap2
                .run
                .memory
                .get("encounter_back")
                .and_then(|m| m.get("as_drawn")),
            Some(&"0".into())
        );
    }

    #[test]
    fn story_flip_encounter_back_nests_same_resolve_card() {
        let mut snap = base_snap();
        snap.data.board.cards.insert(
            "story1".into(),
            Card {
                id: "story1".into(),
                definition_id: "story_enemy_back".into(),
                card_type: CardType::Asset,
                face: Face::A,
                owner_id: "scenario".into(),
                controller_id: "scenario".into(),
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "play".into(),
            region("play", "play_area", vec!["story1"]),
        );
        let body = FlipBody::EncounterBack {
            drawer_id: "lead".into(),
            limbo_region: "limbo".into(),
            discard_region: "enc_discard".into(),
            back_card_type: CardType::Enemy,
            flags: EncounterCardFlags::default(),
        };
        let mut rt = SeqRuntime::new();
        let rep = flip_and_settle(&mut snap, &mut rt, "story1", Face::B, &body, "story")
            .unwrap();
        assert!(rep.encounter_back);
        assert!(rep.steps.contains(&"encounter_spawn".into()));
        assert!(rep.steps.contains(&"no_when_drawn".into()));
        assert!(!rep.steps.contains(&"when_draw".into()));
        let card_rep = rep.encounter_report.as_ref().unwrap();
        assert!(card_rep.spawned);
        assert!(!card_rep.when_draw_opened);
        assert!(snap.is_engaged_with("story1", "lead"));
        assert_eq!(snap.data.board.cards["story1"].face, Face::B);
        assert_eq!(snap.data.board.cards["story1"].card_type, CardType::Enemy);
    }

    #[test]
    fn story_flip_settles_same_resolve_back_flow() {
        let mut snap = base_snap();
        snap.data.board.cards.insert(
            "story1".into(),
            Card {
                id: "story1".into(),
                definition_id: "story_asset_1".into(),
                card_type: CardType::Asset,
                face: Face::A,
                ..Card::default()
            },
        );
        snap.data.board.regions.insert(
            "play".into(),
            region("play", "play_area", vec!["story1"]),
        );
        snap.data.board.regions.get_mut("supply").unwrap().token_stacks =
            BTreeMap::from([("resource".into(), 1)]);
        let body = FlipBody::Then(vec![
            FlipBody::Intents(vec![Intent::TransferToken {
                token_type: "resource".into(),
                amount: 1,
                from_region: "supply".into(),
                to_region: "ag1_tok".into(),
            }]),
            FlipBody::NestFlow {
                flow_id: "seq.effect.story_flip_hook".into(),
            },
        ]);
        let mut rt = SeqRuntime::new();
        let rep = flip_and_settle(
            &mut snap,
            &mut rt,
            "story1",
            Face::B,
            &body,
            "story",
        )
        .unwrap();
        assert!(rep.settled);
        assert_eq!(snap.data.board.cards["story1"].face, Face::B);
        assert_eq!(
            snap.data.board.regions["ag1_tok"]
                .token_stacks
                .get("resource")
                .copied()
                .unwrap_or(0),
            1
        );
        assert_eq!(
            snap.run
                .memory
                .get("act_agenda")
                .and_then(|m| m.get("nested_flow")),
            Some(&"seq.effect.story_flip_hook".into())
        );
        assert_eq!(
            snap.run
                .memory
                .get("act_agenda")
                .and_then(|m| m.get("source")),
            Some(&"story".into())
        );
        // Story flip does not RFG / promote agenda.
        assert_eq!(snap.data.framework.current_agenda_id, "ag1");
        assert!(snap.data.board.regions["play"]
            .card_ids
            .contains(&"story1".to_string()));
    }

    #[test]
    fn nest_flow_body_inside_advance() {
        let mut snap = base_snap();
        let places = ActAgendaPlaces {
            current_region: "cur".into(),
            deck_region: "deck".into(),
            removed_region: "rfg".into(),
            back_body: FlipBody::NestFlow {
                flow_id: "seq.effect.discard_all_enemies".into(),
            },
            ..ActAgendaPlaces::default()
        };
        let mut rt = SeqRuntime::new();
        let rep = advance(&mut snap, &mut rt, ActAgendaKind::Agenda, &places).unwrap();
        assert!(rep.back_settled);
        assert_eq!(
            snap.run
                .memory
                .get("act_agenda")
                .and_then(|m| m.get("nested_flow")),
            Some(&"seq.effect.discard_all_enemies".into())
        );
        assert!(snap.data.board.regions["rfg"]
            .card_ids
            .contains(&"ag1".to_string()));
    }

    /// OQ-02-02: face-A Restrict drops on flip; Delayed (`until_fired`) keeps.
    #[test]
    fn face_a_restrict_unregisters_on_flip_delayed_kept() {
        use crate::intent::guard_policy;
        use crate::legal::{legal, GuardedAct, LegalVerdict};
        use crate::world::{
            GatePayload, GateScope, GuardPolarity, InfoShell, ListenerPayload, Policy, PolicyBody,
            Subject,
        };

        let mut snap = base_snap();
        let (next, _) = commit(
            snap.clone(),
            &[
                Intent::ConstraintInsert {
                    policy: guard_policy(
                        "ag1_restrict_play",
                        "ag1",
                        GuardPolarity::Restrict,
                        GatePayload::Play {
                            scope: GateScope::Subject {
                                subject_id: "lead".into(),
                            },
                        },
                    ),
                },
                Intent::ConstraintInsert {
                    policy: Policy {
                        shell: InfoShell {
                            id: "ag1_delayed".into(),
                            source_card_id: "ag1".into(),
                            subject: Subject::Bound {
                                card_id: "ag1".into(),
                            },
                            lifetime: "until_fired".into(),
                            bound_id: String::new(),
                        },
                        body: PolicyBody::OnTiming {
                            on_timing: ListenerPayload {
                                timing: "seq.mythos.begin".into(),
                                composition: "draw_1".into(),
                            },
                        },
                    },
                },
                Intent::ConstraintInsert {
                    policy: Policy {
                        shell: InfoShell {
                            id: "ag1_duration".into(),
                            source_card_id: "ag1".into(),
                            subject: Subject::Bound {
                                card_id: "lead".into(),
                            },
                            lifetime: "duration".into(),
                            bound_id: String::new(),
                        },
                        body: PolicyBody::OnTiming {
                            on_timing: ListenerPayload {
                                timing: "end_of_round".into(),
                                composition: "expire_marker".into(),
                            },
                        },
                    },
                },
            ],
        )
        .unwrap();
        snap = next;

        assert_eq!(
            legal(
                &snap.data,
                &GuardedAct::Play {
                    actor_id: "lead".into()
                }
            ),
            LegalVerdict::Forbid
        );
        assert!(snap
            .data
            .constraints
            .policies
            .contains_key("ag1_restrict_play"));

        let places = ActAgendaPlaces {
            current_region: "cur".into(),
            deck_region: "deck".into(),
            removed_region: "rfg".into(),
            back_body: FlipBody::Empty,
            ..ActAgendaPlaces::default()
        };
        let mut rt = SeqRuntime::new();
        let rep = advance(&mut snap, &mut rt, ActAgendaKind::Agenda, &places).unwrap();
        assert!(rep.flipped);
        assert!(rep
            .face_a_unregistered
            .iter()
            .any(|id| id == "ag1_restrict_play"));
        // Face A Restrict gone — does not follow to b / next agenda.
        assert!(!snap
            .data
            .constraints
            .policies
            .contains_key("ag1_restrict_play"));
        assert_eq!(
            legal(
                &snap.data,
                &GuardedAct::Play {
                    actor_id: "lead".into()
                }
            ),
            LegalVerdict::Ok
        );
        // Delayed / duration lasting created from a face keep (OQ-02-02).
        assert!(snap.data.constraints.policies.contains_key("ag1_delayed"));
        assert!(snap.data.constraints.policies.contains_key("ag1_duration"));
        assert_eq!(
            snap.data.constraints.policies["ag1_delayed"]
                .shell
                .lifetime,
            "until_fired"
        );
    }

    #[test]
    fn act_face_a_restrict_unregisters_same_as_agenda() {
        use crate::intent::guard_policy;
        use crate::legal::{legal, GuardedAct, LegalVerdict};
        use crate::world::{GatePayload, GuardPolarity};

        let mut snap = base_snap();
        snap.data.board.cards.get_mut("ag1").unwrap().card_type = CardType::Act;
        snap.data.board.cards.get_mut("ag2").unwrap().card_type = CardType::Act;
        snap.data.framework.current_act_id = "ag1".into();
        snap.data.framework.current_agenda_id.clear();
        snap.data.board.regions.get_mut("cur").unwrap().place = "current_act".into();
        snap.data.board.regions.get_mut("deck").unwrap().place = "act_deck".into();
        let (next, _) = commit(
            snap.clone(),
            &[Intent::ConstraintInsert {
                policy: guard_policy(
                    "act1_restrict_move",
                    "ag1",
                    GuardPolarity::Restrict,
                    GatePayload::Move {
                        subject_id: "lead".into(),
                    },
                ),
            }],
        )
        .unwrap();
        snap = next;
        assert_eq!(
            legal(
                &snap.data,
                &GuardedAct::Move {
                    actor_id: "lead".into()
                }
            ),
            LegalVerdict::Forbid
        );

        let places = ActAgendaPlaces {
            current_region: "cur".into(),
            deck_region: "deck".into(),
            removed_region: "rfg".into(),
            back_body: FlipBody::Empty,
            ..ActAgendaPlaces::default()
        };
        let mut rt = SeqRuntime::new();
        let rep = advance(&mut snap, &mut rt, ActAgendaKind::Act, &places).unwrap();
        assert!(rep.flipped);
        assert_eq!(rep.kind, "act");
        assert!(!snap
            .data
            .constraints
            .policies
            .contains_key("act1_restrict_move"));
        assert_eq!(
            legal(
                &snap.data,
                &GuardedAct::Move {
                    actor_id: "lead".into()
                }
            ),
            LegalVerdict::Ok
        );
    }
}
