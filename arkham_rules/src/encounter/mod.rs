//! Encounter draw + priority settle (23 #7/#11/#12 · 15 §4.0.5.2).
//!
//! Collect → transit → peril settle, then 抽出时 (`seq.enter_hand` simultaneous
//! when) while the card is in transit, then revelation(90) on `seq.enter_hand`
//! resolve → g4 spawn / unredirected hand(80) → after settle emit.
//! `as_drawn=false` reverse skips the 抽出时 window.
//! After settle ([`TIMING_AFTER_CARD_SETTLE`]): hold-zone cleanup nest @80, then
//! After/Surge-class @75. Framework discard is not effect CREATED.
//! Limbo stays for non-draw procedure settlement (`as_drawn=false` reverse).

use crate::characteristic::{BlankTable, DefinitionTable};
use crate::engage::{after_created_at, blocks_auto_engage, expand_enemy_keywords, is_massive};
use crate::intent::{commit, engagement_relation, guard_policy, Intent};
use crate::mount::{
    fire_after_card_settle, FireReport, MountError, MountTable, TIMING_AFTER_CARD_SETTLE,
};
use crate::priority::{encounter as pri, PriorityQueue};
use crate::restriction::{
    commit_hidden_enter_hand, diverts_hidden_encounter, mount_hidden_keyword, RestrictionError,
};
use crate::seq::{RunOpts, SeqError, SeqRuntime, TimingSlot, Trigger};
use crate::world::{
    Audience, CardType, GatePayload, GateScope, GuardPolarity, Snapshot,
};

pub const TIMING_ENCOUNTER_CARD_DRAWN: &str = "ENCOUNTER_CARD_DRAWN";
/// Alias of shared after-card-settle emit (limbo cleanup + After/Surge).
pub const TIMING_AFTER_ENCOUNTER_CARD: &str = TIMING_AFTER_CARD_SETTLE;

#[derive(Clone, Debug)]
pub struct EncounterDrawSpec {
    pub drawer_id: String,
    pub deck_region: String,
    pub discard_region: String,
    /// Draw / enter-hand collection zone. Not limbo.
    pub transit_region: String,
    pub amount: i32,
}

/// Already-held instance → same priority settle as a drawn encounter card.
///
/// `as_drawn=false` (Act/Agenda / story encounter-type reverse): enter limbo +
/// revelation/spawn/G4 same as draw rules, but **no** `ENCOUNTER_CARD_DRAWN` /
/// when-drawn window and **no** after-drawn Surge consume (FAQ · Ward).
/// `as_drawn=true`: enter transit (same collection zone as draw).
#[derive(Clone, Debug)]
pub struct ResolveCardSpec {
    pub drawer_id: String,
    pub card_id: String,
    /// Non-draw reverse settlement hold zone.
    pub limbo_region: String,
    /// Drawn / as-drawn collection zone. Required when `as_drawn`.
    pub transit_region: String,
    pub discard_region: String,
    pub as_drawn: bool,
}

#[derive(Clone, Debug, Default)]
pub struct EncounterCardFlags {
    pub has_revelation: bool,
    pub has_peril: bool,
    /// `Some(loc)` = Spawn– instruction; `None` = framework default at drawer.
    pub spawn_location_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EncounterCardReport {
    pub card_id: String,
    pub peril_registered: bool,
    pub when_draw_opened: bool,
    pub revelation_nested: bool,
    /// Hidden（隐秘）E4 secret enter-hand committed.
    pub secret_hand: bool,
    /// E2 wrote Audience::All (false when Hidden skipped public reveal).
    pub revealed_to_all: bool,
    pub spawned: bool,
    pub discarded: bool,
    pub spawn_failed: bool,
    pub steps: Vec<&'static str>,
    pub after_mounts: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EncounterDrawReport {
    pub drawn: Vec<String>,
    pub shuffles: i32,
    pub shortfall: bool,
    pub cards: Vec<EncounterCardReport>,
    pub surge_reports: Vec<FireReport>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EncounterError {
    NonPositiveAmount(i32),
    MissingRegion(String),
    MissingCard(String),
    MissingDrawerLocation,
    MissingHandRegion(String),
    Commit(crate::intent::CommitError),
    Restriction(RestrictionError),
    Seq(SeqError),
    Engage(crate::engage::EngageError),
    Mount(MountError),
}

fn region_cards<'a>(snap: &'a Snapshot, id: &str) -> Result<&'a Vec<String>, EncounterError> {
    snap.data
        .board
        .regions
        .get(id)
        .map(|r| &r.card_ids)
        .ok_or_else(|| EncounterError::MissingRegion(id.into()))
}

fn shuffle_discard_into_deck(
    snap: &Snapshot,
    deck: &str,
    discard: &str,
) -> Result<Vec<Intent>, EncounterError> {
    let cards = region_cards(snap, discard)?.clone();
    Ok(cards
        .into_iter()
        .rev()
        .map(|card_id| Intent::MoveCard {
            card_id,
            from_region: discard.into(),
            to_region: deck.into(),
        })
        .collect())
}

/// E1: deck → transit. Collection stays hidden until the draw amount is met.
fn draw_one_to_transit(
    snap: Snapshot,
    deck: &str,
    transit: &str,
) -> Result<(Snapshot, String), EncounterError> {
    let top = region_cards(&snap, deck)?
        .first()
        .cloned()
        .ok_or_else(|| EncounterError::MissingRegion(format!("empty:{deck}")))?;
    let (snap, _) = commit(
        snap,
        &[Intent::MoveCard {
            card_id: top.clone(),
            from_region: deck.into(),
            to_region: transit.into(),
        }],
    )
    .map_err(EncounterError::Commit)?;
    Ok((snap, top))
}

/// E2: mount Hidden if keyword, then public reveal **or** Divert skip (stay HiddenAll).
///
/// Reads Hidden **Divert** ([`diverts_hidden_encounter`]) — not a presence flag.
fn reveal_encounter_drawn(
    mut snap: Snapshot,
    card_id: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<(Snapshot, bool), EncounterError> {
    snap = mount_hidden_keyword(snap, defs, blanks, card_id).map_err(EncounterError::Restriction)?;
    if diverts_hidden_encounter(&snap, card_id) {
        let (snap, _) = commit(
            snap,
            &[Intent::SetAudience {
                card_id: card_id.into(),
                audience: Audience::HiddenAll,
            }],
        )
        .map_err(EncounterError::Commit)?;
        Ok((snap, false))
    } else {
        let (snap, _) = commit(
            snap,
            &[Intent::SetAudience {
                card_id: card_id.into(),
                audience: Audience::All,
            }],
        )
        .map_err(EncounterError::Commit)?;
        Ok((snap, true))
    }
}

fn card_in_hand(snap: &Snapshot, card_id: &str) -> bool {
    snap.data.board.regions.values().any(|r| {
        r.place == "hand" && r.card_ids.iter().any(|id| id == card_id)
    })
}

fn card_in_region(snap: &Snapshot, card_id: &str, region_id: &str) -> bool {
    snap.data
        .board
        .regions
        .get(region_id)
        .is_some_and(|r| r.card_ids.iter().any(|id| id == card_id))
}

fn commit_drawn_enter_hand(
    snap: Snapshot,
    card_id: &str,
    drawer_id: &str,
    hold_region: &str,
) -> Result<Snapshot, EncounterError> {
    if !card_in_region(&snap, card_id, hold_region) {
        return Ok(snap);
    }
    let hand = snap
        .region_id_for_place(drawer_id, "hand")
        .cloned()
        .ok_or_else(|| EncounterError::MissingHandRegion(drawer_id.into()))?;
    let (next, _) = commit(
        snap,
        &[
            Intent::MoveCard {
                card_id: card_id.into(),
                from_region: hold_region.into(),
                to_region: hand,
            },
            Intent::SetController {
                card_id: card_id.into(),
                controller_id: drawer_id.into(),
            },
        ],
    )
    .map_err(EncounterError::Commit)?;
    Ok(next)
}

fn register_peril(
    snap: Snapshot,
    drawer_id: &str,
    card_id: &str,
) -> Result<Snapshot, EncounterError> {
    let scope = GateScope::Peril {
        drawer_id: drawer_id.into(),
        drawn_card_id: card_id.into(),
        encounter_frame_id: format!("enc:{card_id}"),
    };
    // Grimoire peril: cannot play / trigger / commit (except drawer).
    let intents = [
        Intent::ConstraintInsert {
            policy: guard_policy(
                format!("peril_play:{card_id}"),
                card_id,
                GuardPolarity::Restrict,
                GatePayload::Play {
                    scope: scope.clone(),
                },
            ),
        },
        Intent::ConstraintInsert {
            policy: guard_policy(
                format!("peril_trigger:{card_id}"),
                card_id,
                GuardPolarity::Restrict,
                GatePayload::Trigger {
                    scope: scope.clone(),
                },
            ),
        },
        Intent::ConstraintInsert {
            policy: guard_policy(
                format!("peril_commit:{card_id}"),
                card_id,
                GuardPolarity::Restrict,
                GatePayload::CommitToTest { scope },
            ),
        },
    ];
    let (snap, _) = commit(snap, &intents).map_err(EncounterError::Commit)?;
    Ok(snap)
}

fn unregister_peril(snap: Snapshot, card_id: &str) -> Result<Snapshot, EncounterError> {
    let ids = [
        format!("peril_play:{card_id}"),
        format!("peril_trigger:{card_id}"),
        format!("peril_commit:{card_id}"),
        // Legacy single-id from older mounts.
        format!("peril:{card_id}"),
    ];
    let intents: Vec<Intent> = ids
        .into_iter()
        .filter(|id| snap.data.constraints.policies.contains_key(id))
        .map(|id| Intent::CompanionRemove { id })
        .collect();
    if intents.is_empty() {
        return Ok(snap);
    }
    commit(snap, &intents)
        .map(|(s, _)| s)
        .map_err(EncounterError::Commit)
}

fn enter_hand_trigger(card_id: &str, actor_id: &str, as_drawn: bool) -> Trigger {
    let mut trigger = Trigger::new("seq.enter_hand");
    trigger
        .payload
        .insert("subject".into(), card_id.into());
    trigger.payload.insert("actor".into(), actor_id.into());
    trigger.payload.insert(
        "as_drawn".into(),
        if as_drawn { "1" } else { "0" }.into(),
    );
    if as_drawn {
        trigger.tags.push("draw_out".into());
    }
    trigger
}

fn nest_enter_hand(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    card_id: &str,
    actor_id: &str,
    as_drawn: bool,
) -> Result<bool, EncounterError> {
    let cid = card_id.to_string();
    match rt.nest(
        snap,
        enter_hand_trigger(card_id, actor_id, as_drawn),
        RunOpts {
            // Reverse / held settle has no 抽出时 window.
            no_envelope_slot: !as_drawn,
            ..RunOpts::default()
        },
        |_snap, _rt| {
            let _ = &cid;
            Ok(true)
        },
    ) {
        Ok(v) => Ok(v),
        Err(SeqError::Cancelled) => Ok(false),
        Err(e) => Err(EncounterError::Seq(e)),
    }
}

/// Nest `seq.encounter.spawn`: default spawn-engaged enters the drawer's threat
/// area from the hold zone. Aloof / massive / Spawn stay on location.
pub fn spawn_from_encounter_draw(
    mut snap: Snapshot,
    rt: &mut SeqRuntime,
    card_id: &str,
    drawer_id: &str,
    from_region: &str,
    flags: &EncounterCardFlags,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<(Snapshot, bool, bool), EncounterError> {
    let card = snap
        .data
        .board
        .cards
        .get(card_id)
        .ok_or_else(|| EncounterError::MissingCard(card_id.into()))?
        .clone();
    if card.card_type != CardType::Enemy {
        return Ok((snap, false, false));
    }
    let loc = flags
        .spawn_location_id
        .clone()
        .or_else(|| snap.location_of(drawer_id).cloned())
        .ok_or(EncounterError::MissingDrawerLocation)?;
    let Some(to_on) = snap.region_id_for_place(&loc, "on").cloned() else {
        return Ok((snap, false, true));
    };
    let instruction = flags.spawn_location_id.is_some();
    let cid = card_id.to_string();
    let from = from_region.to_string();
    let drawer = drawer_id.to_string();
    let to_on2 = to_on;

    match rt.nest(
        &mut snap,
        Trigger::new("seq.encounter.spawn"),
        RunOpts::default(),
        |snap, _rt| {
            // Unpack keywords while still in the hold zone so destination is known
            // before the first enter-play move.
            let mut next = expand_enemy_keywords(snap.clone(), defs, blanks, &cid)
                .map_err(|e| SeqError::Halt(format!("expand_kw:{e:?}")))?;

            // Massive: stay on location (virtual engage); never spawn_engaged / threat.
            let blocked = blocks_auto_engage(&next, &cid) || is_massive(&next, &cid);
            let dest = if !blocked && !instruction {
                next.region_id_for_place(&drawer, "threat_area")
                    .cloned()
                    .ok_or_else(|| SeqError::Halt("missing threat".into()))?
            } else {
                to_on2.clone()
            };

            // Unique encounter enter may Simultaneous-discard player unique (Grimoire).
            // Default spawn-engaged: hold → drawer threat. Not via location `on`.
            let (entered, _) = crate::restriction::enter_play_with_unique_displace(
                next,
                defs,
                blanks,
                &cid,
                &from,
                &dest,
            )
            .map_err(|e| SeqError::Halt(format!("spawn_move:{e:?}")))?;
            next = entered;

            if !blocked && !instruction {
                // Engagement fact only. Not engage() and not nest seq.engage.
                let (placed, _) = commit(
                    next,
                    &[Intent::FactInsert {
                        relation: engagement_relation(
                            format!("eng:{cid}"),
                            cid.clone(),
                            cid.clone(),
                            drawer.clone(),
                        ),
                    }],
                )
                .map_err(|e| SeqError::Halt(format!("spawn_threat:{e:?}")))?;
                next = placed;
            }
            // Instruction spawn / blocked (aloof): leave on location; hole-fill below.
            next.run
                .memory
                .entry("seq.encounter.spawn".into())
                .or_default()
                .insert(format!("{cid}:enter_region"), dest);
            *snap = next;
            Ok(true)
        },
    ) {
        Ok(true) => {
            // Rules layer when still on location (instruction or aloof-block).
            if instruction || blocks_auto_engage(&snap, card_id) {
                let _ = after_created_at(
                    &mut snap,
                    rt,
                    defs,
                    blanks,
                    &[loc],
                    &crate::prey::WhoPick::default(),
                    None,
                );
            }
            Ok((snap, true, false))
        }
        Ok(false) | Err(SeqError::Cancelled) => Ok((snap, false, false)),
        Err(e) => Err(EncounterError::Seq(e)),
    }
}

#[derive(Clone, Copy)]
enum Step {
    Peril,
    Revelation,
    G4,
    After,
}

/// Move an already-held card into `hold_region` (no-op if already there).
fn enter_hold(
    snap: Snapshot,
    card_id: &str,
    hold_region: &str,
) -> Result<Snapshot, EncounterError> {
    let from = snap
        .data
        .board
        .regions
        .iter()
        .find(|(_, r)| r.card_ids.iter().any(|c| c == card_id))
        .map(|(id, _)| id.clone())
        .ok_or_else(|| EncounterError::MissingCard(card_id.into()))?;
    if from == hold_region {
        return Ok(snap);
    }
    let (snap, _) = commit(
        snap,
        &[Intent::MoveCard {
            card_id: card_id.into(),
            from_region: from,
            to_region: hold_region.into(),
        }],
    )
    .map_err(EncounterError::Commit)?;
    Ok(snap)
}

/// Settle one already-held encounter card via [`ENCOUNTER_BACK_FLOW`]-class entry
/// (`seq.encounter.resolve_card`): hold zone → priority drain (revelation / spawn).
///
/// Same kernel as post-draw settle. `as_drawn=false` skips when-drawn emit/window
/// and does **not** re-reveal (Face B / encounter reverse stays as flipped).
/// Drawn / as-drawn cards sit in transit; reverse settlement still uses limbo.
pub fn resolve_card(
    mut snap: Snapshot,
    rt: &mut SeqRuntime,
    spec: &ResolveCardSpec,
    flags: &EncounterCardFlags,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    mounts: Option<&MountTable>,
) -> Result<(Snapshot, EncounterCardReport), EncounterError> {
    let hold_region = if spec.as_drawn {
        if spec.transit_region.is_empty() {
            return Err(EncounterError::MissingRegion("transit".into()));
        }
        spec.transit_region.as_str()
    } else {
        spec.limbo_region.as_str()
    };
    let _ = region_cards(&snap, hold_region)?;
    let _ = region_cards(&snap, &spec.discard_region)?;
    snap = enter_hold(snap, &spec.card_id, hold_region)?;
    let revealed_to_all = if spec.as_drawn {
        let (next, revealed) = reveal_encounter_drawn(snap, &spec.card_id, defs, blanks)?;
        snap = next;
        revealed
    } else {
        // Flip / held reverse: do not reveal_to_all (would fight Face B).
        !diverts_hidden_encounter(&snap, &spec.card_id)
    };
    let (snap, mut report) = resolve_drawn_encounter_card_inner(
        snap,
        rt,
        &spec.drawer_id,
        &spec.card_id,
        hold_region,
        &spec.discard_region,
        flags,
        defs,
        blanks,
        mounts,
        spec.as_drawn,
    )?;
    report.revealed_to_all = revealed_to_all && report.revealed_to_all;
    Ok((snap, report))
}

/// Settle one transit encounter card through FrameworkPriority drain.
///
/// Caller must already have run E1 (transit). E2 reveal is caller's job when
/// `as_drawn`; flip reverses skip public reveal.
pub fn resolve_drawn_encounter_card(
    snap: Snapshot,
    rt: &mut SeqRuntime,
    drawer_id: &str,
    card_id: &str,
    transit_region: &str,
    discard_region: &str,
    flags: &EncounterCardFlags,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    mounts: Option<&MountTable>,
) -> Result<(Snapshot, EncounterCardReport), EncounterError> {
    resolve_drawn_encounter_card_inner(
        snap,
        rt,
        drawer_id,
        card_id,
        transit_region,
        discard_region,
        flags,
        defs,
        blanks,
        mounts,
        true,
    )
}

fn resolve_drawn_encounter_card_inner(
    mut snap: Snapshot,
    rt: &mut SeqRuntime,
    drawer_id: &str,
    card_id: &str,
    hold_region: &str,
    discard_region: &str,
    flags: &EncounterCardFlags,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    mounts: Option<&MountTable>,
    as_drawn: bool,
) -> Result<(Snapshot, EncounterCardReport), EncounterError> {
    if as_drawn {
        let depth = rt.stack.depth().max(1);
        rt.bus.emit(TIMING_ENCOUNTER_CARD_DRAWN, TimingSlot::When, depth);
    }

    let hidden = diverts_hidden_encounter(&snap, card_id);
    let mut report = EncounterCardReport {
        card_id: card_id.into(),
        revealed_to_all: !hidden,
        ..EncounterCardReport::default()
    };

    // Settlement queue: peril / revelation / g4 / after. When-draw is a listen beat,
    // not a rank comparable with revelation 90.
    let mut q = PriorityQueue::new();
    if flags.has_peril {
        q.enqueue(pri::PERIL_REGISTER, format!("peril:{card_id}"), Step::Peril);
    }
    // as_drawn always nests seq.enter_hand so 抽出时 opens while the card is in transit.
    // Hidden always nests (secret enter-hand); reverse others need has_revelation.
    if as_drawn || flags.has_revelation || hidden {
        q.enqueue(pri::REVELATION, format!("rev:{card_id}"), Step::Revelation);
    }
    q.enqueue(pri::G4_TYPE_RESOLVE, format!("g4:{card_id}"), Step::G4);
    q.enqueue(pri::AFTER_CARD, format!("after:{card_id}"), Step::After);

    let mut when_opened = false;
    let mut revelation_cancelled = false;
    let open_when = |report: &mut EncounterCardReport, when_opened: &mut bool| {
        // FAQ · as_drawn=false: no when-drawn window (Ward etc. cannot Cancel).
        if as_drawn && !*when_opened {
            report.when_draw_opened = true;
            report.steps.push("when_draw");
            *when_opened = true;
        }
    };

    for step in q.drain_sorted() {
        match step {
            Step::Peril => {
                snap = register_peril(snap, drawer_id, card_id)?;
                report.peril_registered = true;
                report.steps.push("peril");
            }
            Step::Revelation => {
                open_when(&mut report, &mut when_opened);
                if diverts_hidden_encounter(&snap, card_id) {
                    let hand = snap
                        .region_id_for_place(drawer_id, "hand")
                        .cloned()
                        .ok_or_else(|| {
                            EncounterError::MissingHandRegion(drawer_id.into())
                        })?;
                    let hold = hold_region.to_string();
                    let drawer = drawer_id.to_string();
                    let cid = card_id.to_string();
                    match rt.nest(
                        &mut snap,
                        enter_hand_trigger(card_id, drawer_id, as_drawn),
                        RunOpts {
                            no_envelope_slot: !as_drawn,
                            ..RunOpts::default()
                        },
                        |snap, _rt| {
                            let next = commit_hidden_enter_hand(
                                snap.clone(),
                                &cid,
                                &drawer,
                                &hold,
                                &hand,
                            )
                            .map_err(|e| SeqError::Halt(format!("hidden_hand:{e:?}")))?;
                            *snap = next;
                            Ok(true)
                        },
                    ) {
                        Ok(true) => {
                            report.revelation_nested = true;
                            report.secret_hand = true;
                            report.steps.push("revelation_hidden");
                        }
                        Ok(false) | Err(SeqError::Cancelled) => {
                            revelation_cancelled = true;
                        }
                        Err(e) => return Err(EncounterError::Seq(e)),
                    }
                } else if nest_enter_hand(&mut snap, rt, card_id, drawer_id, as_drawn)? {
                    if flags.has_revelation {
                        report.revelation_nested = true;
                        report.steps.push("revelation");
                    } else {
                        report.steps.push("enter_hand");
                    }
                } else if flags.has_revelation {
                    revelation_cancelled = true;
                }
            }
            Step::G4 => {
                open_when(&mut report, &mut when_opened);
                snap = unregister_peril(snap, card_id)?;
                // Hidden already in hand: left transit — skip spawn; discard via settle skips too.
                if diverts_hidden_encounter(&snap, card_id) && card_in_hand(&snap, card_id) {
                    report.steps.push("g4_skip_hidden");
                    continue;
                }
                let ctype = snap
                    .data
                    .board
                    .cards
                    .get(card_id)
                    .map(|c| c.card_type)
                    .ok_or_else(|| EncounterError::MissingCard(card_id.into()))?;
                match ctype {
                    CardType::Enemy => {
                        let (next, spawned, failed) = spawn_from_encounter_draw(
                            snap,
                            rt,
                            card_id,
                            drawer_id,
                            hold_region,
                            flags,
                            defs,
                            blanks,
                        )?;
                        snap = next;
                        report.spawned = spawned;
                        report.spawn_failed = failed;
                        // Spawn failed → still in hold zone; after-settle cleanup discards.
                        report.steps.push("g4_enemy");
                    }
                    _ => {
                        // Draw defaults to hand. Unredirected treachery commits to hand.
                        // Cancel revelation or non-draw settle leaves the hold zone for cleanup.
                        if as_drawn && !revelation_cancelled {
                            snap = commit_drawn_enter_hand(
                                snap,
                                card_id,
                                drawer_id,
                                hold_region,
                            )?;
                        }
                        report.steps.push("g4_type");
                    }
                }
            }
            Step::After => {
                report.steps.push("after_card");
                let loc = snap.location_of(drawer_id).cloned();
                let fire = fire_after_card_settle(
                    &mut snap,
                    rt,
                    mounts,
                    card_id,
                    Some(discard_region),
                    loc,
                    defs,
                    blanks,
                )
                .map_err(EncounterError::Mount)?;
                report.after_mounts = fire.fired.clone();
                if !fire.limbo_discarded.is_empty() {
                    report.discarded = true;
                }
            }
        }
    }
    Ok((snap, report))
}

/// Draw + resolve encounter cards (empty deck → shuffle discard, no horror).
pub fn draw_encounter(
    mut snap: Snapshot,
    rt: &mut SeqRuntime,
    spec: &EncounterDrawSpec,
    flags_of: &dyn Fn(&str) -> EncounterCardFlags,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    mounts: Option<&MountTable>,
) -> Result<(Snapshot, EncounterDrawReport), EncounterError> {
    if spec.amount <= 0 {
        return Err(EncounterError::NonPositiveAmount(spec.amount));
    }
    let _ = region_cards(&snap, &spec.deck_region)?;
    let _ = region_cards(&snap, &spec.discard_region)?;
    let _ = region_cards(&snap, &spec.transit_region)?;

    let mut report = EncounterDrawReport::default();
    // Collect the full draw into transit first. Mid-deck shuffle must not
    // pull already-collected transit cards back into the deck.
    while (report.drawn.len() as i32) < spec.amount {
        if region_cards(&snap, &spec.deck_region)?.is_empty() {
            if region_cards(&snap, &spec.discard_region)?.is_empty() {
                report.shortfall = true;
                break;
            }
            let pack =
                shuffle_discard_into_deck(&snap, &spec.deck_region, &spec.discard_region)?;
            let (next, _) = commit(snap, &pack).map_err(EncounterError::Commit)?;
            snap = next;
            report.shuffles += 1;
            continue;
        }
        let (next, card_id) =
            draw_one_to_transit(snap, &spec.deck_region, &spec.transit_region)?;
        snap = next;
        report.drawn.push(card_id);
    }

    for card_id in report.drawn.clone() {
        // E2 after collection: mount Hidden Divert; skip public All reveal when Hidden.
        let (next, _revealed_all) =
            reveal_encounter_drawn(snap, &card_id, defs, blanks)?;
        snap = next;
        let flags = flags_of(&card_id);
        let (next, card_rep) = resolve_drawn_encounter_card(
            snap,
            rt,
            &spec.drawer_id,
            &card_id,
            &spec.transit_region,
            &spec.discard_region,
            &flags,
            defs,
            blanks,
            mounts,
        )?;
        snap = next;
        if !card_rep.after_mounts.is_empty() {
            report.surge_reports.push(FireReport {
                timing: TIMING_AFTER_ENCOUNTER_CARD.into(),
                fired: card_rep.after_mounts.clone(),
                ..FireReport::default()
            });
        }
        report.cards.push(card_rep);
    }
    Ok((snap, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::world::{Board, Card, Face, Region, Seat};
    use std::collections::{BTreeMap, BTreeSet};

    fn base_snap(deck: &[&str]) -> Snapshot {
        let mut cards = BTreeMap::new();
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
            "inv1".into(),
            Card {
                id: "inv1".into(),
                definition_id: "inv1".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        cards.insert(
            "inv2".into(),
            Card {
                id: "inv2".into(),
                definition_id: "inv2".into(),
                card_type: CardType::Investigator,
                owner_id: "P2".into(),
                controller_id: "inv2".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        for id in deck {
            let ctype = if id.starts_with('E') {
                CardType::Enemy
            } else {
                CardType::Treachery
            };
            cards.insert(
                (*id).into(),
                Card {
                    id: (*id).into(),
                    definition_id: (*id).into(),
                    card_type: ctype,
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
                card_ids: deck.iter().map(|s| (*s).into()).collect(),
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
            "transit".into(),
            Region {
                id: "transit".into(),
                place: "transit".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into(), "inv2".into()],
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
        regions.insert(
            "hand1".into(),
            Region {
                id: "hand1".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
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
    fn resolve_card_as_drawn_false_skips_when_drawn_still_spawns() {
        let mut snap = base_snap(&[]);
        snap.data.board.cards.insert(
            "held_e".into(),
            Card {
                id: "held_e".into(),
                definition_id: "held_e".into(),
                card_type: CardType::Enemy,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::B,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "held".into(),
            Region {
                id: "held".into(),
                place: "play_area".into(),
                card_ids: vec!["held_e".into()],
                ..Region::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let (out, rep) = resolve_card(
            snap,
            &mut rt,
            &ResolveCardSpec {
                drawer_id: "inv1".into(),
                card_id: "held_e".into(),
                limbo_region: "limbo".into(),
                transit_region: "transit".into(),
                discard_region: "enc_discard".into(),
                as_drawn: false,
            },
            &EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(!rep.when_draw_opened);
        assert!(!rep.steps.iter().any(|s| *s == "when_draw"));
        assert!(rep.spawned);
        assert!(out.is_engaged_with("held_e", "inv1"));
        assert!(out
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"held_e".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"held_e".into()));
        assert_eq!(
            out.run
                .memory
                .get("seq.encounter.spawn")
                .and_then(|m| m.get("held_e:enter_region")),
            Some(&"threat".into())
        );
        assert!(!rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == "seq.engage"));
    }

    #[test]
    fn treachery_priority_order_then_hand() {
        let snap = base_snap(&["T1"]);
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags {
                has_revelation: true,
                has_peril: true,
                ..EncounterCardFlags::default()
            },
            &defs,
            None,
            None,
        )
        .unwrap();
        assert_eq!(rep.drawn, vec!["T1"]);
        let card = &rep.cards[0];
        assert_eq!(
            card.steps,
            vec!["peril", "when_draw", "revelation", "g4_type", "after_card"]
        );
        assert!(card.revelation_nested);
        assert!(!card.discarded);
        assert!(out
            .data
            .board
            .regions
            .get("hand1")
            .unwrap()
            .card_ids
            .contains(&"T1".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("enc_discard")
            .unwrap()
            .card_ids
            .contains(&"T1".into()));
        assert!(!out.data.constraints.policies.contains_key("peril:T1"));
        assert!(!out.data.constraints.policies.contains_key("peril_play:T1"));
        assert!(!out
            .data
            .constraints
            .policies
            .contains_key("peril_trigger:T1"));
        assert!(!out
            .data
            .constraints
            .policies
            .contains_key("peril_commit:T1"));
    }

    #[test]
    fn peril_registers_play_trigger_commit_guards() {
        use crate::legal::{legal, GuardedAct, LegalVerdict};

        let snap = base_snap(&["T1"]);
        let snap = register_peril(snap, "inv1", "T1").unwrap();
        for id in ["peril_play:T1", "peril_trigger:T1", "peril_commit:T1"] {
            assert!(
                snap.data.constraints.policies.contains_key(id),
                "missing {id}"
            );
        }
        // Drawer exempt; other investigators restricted for Play/Trigger/Commit.
        assert_eq!(
            legal(
                &snap.data,
                &GuardedAct::Play {
                    actor_id: "inv1".into()
                }
            ),
            LegalVerdict::Ok
        );
        assert_eq!(
            legal(
                &snap.data,
                &GuardedAct::Play {
                    actor_id: "inv2".into()
                }
            ),
            LegalVerdict::Forbid
        );
        assert_eq!(
            legal(
                &snap.data,
                &GuardedAct::Trigger {
                    actor_id: "inv2".into()
                }
            ),
            LegalVerdict::Forbid
        );
        assert_eq!(
            legal(
                &snap.data,
                &GuardedAct::CommitToTest {
                    actor_id: "inv2".into()
                }
            ),
            LegalVerdict::Forbid
        );
        let cleared = unregister_peril(snap, "T1").unwrap();
        assert!(!cleared
            .data
            .constraints
            .policies
            .keys()
            .any(|k| k.starts_with("peril")));
    }

    #[test]
    fn enemy_spawns_engaged_with_drawer() {
        let snap = base_snap(&["E1"]);
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].spawned);
        assert!(out.is_engaged_with("E1", "inv1"));
        assert!(out
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert_eq!(
            out.run
                .memory
                .get("seq.encounter.spawn")
                .and_then(|m| m.get("E1:enter_region")),
            Some(&"threat".into()),
            "default spawn-engaged must enter threat from hold, not via location on"
        );
        assert!(
            !rt.bus
                .events
                .iter()
                .any(|e| e.sequence_id == "seq.engage"),
            "default spawn-engaged must not open seq.engage"
        );
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == "seq.encounter.spawn"));
    }

    #[test]
    fn spawn_instruction_empty_location_stays_unengaged() {
        let mut snap = base_snap(&["E1"]);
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
        snap.data.board.regions.insert(
            "on2".into(),
            Region {
                id: "on2".into(),
                place: "on".into(),
                host_card_id: "L2".into(),
                ..Region::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags {
                spawn_location_id: Some("L2".into()),
                ..EncounterCardFlags::default()
            },
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].spawned);
        assert!(!out.is_engaged_with("E1", "inv1"));
        assert!(out
            .data
            .board
            .regions
            .get("on2")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert_eq!(
            out.run
                .memory
                .get("seq.encounter.spawn")
                .and_then(|m| m.get("E1:enter_region")),
            Some(&"on2".into())
        );
        assert!(!rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == "seq.engage"));
    }

    #[test]
    fn spawn_instruction_at_drawer_location_hole_fills_via_seq_engage() {
        let snap = base_snap(&["E1"]);
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags {
                spawn_location_id: Some("L1".into()),
                ..EncounterCardFlags::default()
            },
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].spawned);
        assert!(out.is_engaged_with("E1", "inv1"));
        assert!(out
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(
            rt.bus
                .events
                .iter()
                .any(|e| e.sequence_id == "seq.engage"),
            "Spawn instruction stays on location then original hole-fill seq.engage"
        );
    }

    #[test]
    fn massive_spawns_on_location_no_threat_virtual() {
        let snap = base_snap(&["E1"]);
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["massive".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].spawned);
        assert!(crate::engage::is_massive(&out, "E1"));
        assert!(!out.is_engaged_with("E1", "inv1"));
        assert!(crate::engage::is_massive_virtually_engaged(
            &out, "E1", "inv1"
        ));
        assert!(out
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert_eq!(
            out.run
                .memory
                .get("seq.encounter.spawn")
                .and_then(|m| m.get("E1:enter_region")),
            Some(&"on1".into())
        );
        assert!(!rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == "seq.engage"));
    }

    #[test]
    fn aloof_spawns_unengaged_at_location() {
        let snap = base_snap(&["E1"]);
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["aloof".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].spawned);
        assert!(!out.is_engaged_with("E1", "inv1"));
        assert!(crate::engage::blocks_auto_engage(&out, "E1"));
        assert!(out
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert_eq!(
            out.run
                .memory
                .get("seq.encounter.spawn")
                .and_then(|m| m.get("E1:enter_region")),
            Some(&"on1".into())
        );
        assert!(!rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == "seq.engage"));
    }

    #[test]
    fn empty_deck_shuffles_discard_no_horror() {
        let mut snap = base_snap(&[]);
        snap.data.board.regions.get_mut("enc_discard").unwrap().card_ids = vec!["T9".into()];
        snap.data.board.cards.insert(
            "T9".into(),
            Card {
                id: "T9".into(),
                definition_id: "T9".into(),
                card_type: CardType::Treachery,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let (_out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert_eq!(rep.shuffles, 1);
        assert_eq!(rep.drawn, vec!["T9"]);
    }

    #[test]
    fn hidden_treachery_e2_not_all_secret_hand_g4_no_discard() {
        use crate::restriction::{
            diverts_hidden_encounter, forbids_leave_hand, hidden_ability_legal_for_bearer,
        };
        use crate::world::Audience;
        use crate::zone::{zone_move, ZoneError};

        let snap = base_snap(&["T_hid"]);
        let mut defs = DefinitionTable::default();
        defs.insert(
            "T_hid",
            PrintedProfile {
                keywords: BTreeSet::from(["hidden".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        let card = &rep.cards[0];
        assert!(!card.revealed_to_all);
        assert!(card.secret_hand);
        assert!(!card.discarded);
        assert!(!card.spawned);
        assert!(card.steps.contains(&"g4_skip_hidden"));
        assert!(diverts_hidden_encounter(&out, "T_hid"));
        // Owner (controller) sees; other investigator does not.
        assert!(out.face_known_to("T_hid", "inv1"));
        assert!(!out.face_known_to("T_hid", "inv2"));
        assert_eq!(out.data.audience.get("T_hid"), Some(&Audience::Controller));
        assert_eq!(
            out.data.board.cards.get("T_hid").unwrap().controller_id,
            "inv1"
        );
        assert!(out
            .data
            .board
            .regions
            .get("hand1")
            .unwrap()
            .card_ids
            .contains(&"T_hid".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("enc_discard")
            .unwrap()
            .card_ids
            .contains(&"T_hid".into()));
        // Placement is HAND — not threat_area.
        assert!(!out
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"T_hid".into()));
        // As-if Proposition: abilities on Hidden card legal for bearer only.
        assert!(hidden_ability_legal_for_bearer(&out, "T_hid", "inv1"));
        assert!(!hidden_ability_legal_for_bearer(&out, "T_hid", "inv2"));
        assert!(forbids_leave_hand(&out, "T_hid"));
        let err = zone_move(out, "T_hid", "hand1", "enc_discard", None).unwrap_err();
        assert!(matches!(err, ZoneError::ForbiddenLeaveHand(_)));
    }

    #[test]
    fn non_hidden_treachery_still_reveals_all_and_stays_in_hand() {
        use crate::world::Audience;

        let snap = base_snap(&["T1"]);
        let defs = DefinitionTable::default();
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags {
                has_revelation: true,
                ..EncounterCardFlags::default()
            },
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].revealed_to_all);
        assert!(!rep.cards[0].discarded);
        assert!(out
            .data
            .board
            .regions
            .get("hand1")
            .unwrap()
            .card_ids
            .contains(&"T1".into()));
        assert_eq!(out.data.audience.get("T1"), Some(&Audience::All));
        assert!(out.face_known_to("T1", "inv2"));
    }

    #[test]
    fn hidden_enemy_stays_in_hand_no_g4_spawn() {
        use crate::restriction::{diverts_hidden_encounter, hidden_ability_legal_for_bearer};

        let snap = base_snap(&["E_hid"]);
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E_hid",
            PrintedProfile {
                keywords: BTreeSet::from(["hidden".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(!rep.cards[0].revealed_to_all);
        assert!(rep.cards[0].secret_hand);
        assert!(!rep.cards[0].spawned);
        assert!(!rep.cards[0].discarded);
        assert!(diverts_hidden_encounter(&out, "E_hid"));
        assert!(out.face_known_to("E_hid", "inv1"));
        assert!(!out.face_known_to("E_hid", "inv2"));
        assert!(!out.is_engaged_with("E_hid", "inv1"));
        assert!(hidden_ability_legal_for_bearer(&out, "E_hid", "inv1"));
        assert!(out
            .data
            .board
            .regions
            .get("hand1")
            .unwrap()
            .card_ids
            .contains(&"E_hid".into()));
    }

    #[test]
    fn unique_enemy_spawn_discards_player_unique_same_title() {
        let mut snap = base_snap(&["E_naomi"]);
        snap.data.board.cards.insert(
            "naomi_p".into(),
            Card {
                id: "naomi_p".into(),
                definition_id: "naomi_player".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "play_P1".into(),
            Region {
                id: "play_P1".into(),
                place: "play_area".into(),
                host_player_id: "P1".into(),
                card_ids: vec!["naomi_p".into()],
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "discard_P1".into(),
            Region {
                id: "discard_P1".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        // Rename encounter def title match via PrintedProfile on both defs.
        snap.data.board.cards.get_mut("E_naomi").unwrap().definition_id = "naomi_enc".into();
        let mut defs = DefinitionTable::default();
        defs.insert(
            "naomi_player",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Naomi O'Bannion".into(),
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "naomi_enc",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Naomi O'Bannion".into(),
                ..PrintedProfile::default()
            },
        );
        // Encounter displace reads printed unique — no hard-block Divert mount.
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].spawned);
        assert!(out
            .data
            .board
            .regions
            .get("discard_P1")
            .unwrap()
            .card_ids
            .contains(&"naomi_p".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("play_P1")
            .unwrap()
            .card_ids
            .contains(&"naomi_p".into()));
        // Encounter enemy entered (threat or on).
        let enc_in_play = out
            .data
            .board
            .regions
            .values()
            .any(|r| matches!(r.place.as_str(), "threat_area" | "on") && r.card_ids.iter().any(|id| id == "E_naomi"));
        assert!(enc_in_play);
    }

    #[test]
    fn revelation_triggers_while_card_is_in_transit() {
        use crate::choice::AutoChoiceMode;
        use crate::response::{
            AbilityResponseMode, ResponseEntry, ResponseFireBody, ResponseSpec, ResponseWindowOpts,
        };

        let snap = base_snap(&["T1"]);
        let mut rt = SeqRuntime::new();
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::reaction("see_enter", "seq.enter_hand", TimingSlot::When, "inv1", "T1"),
            ResponseFireBody::Trace,
        ));
        let defs = DefinitionTable::default();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags {
                has_revelation: true,
                ..EncounterCardFlags::default()
            },
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].revelation_nested);
        assert!(
            rt.fire_log.iter().any(|id| id == "see_enter"),
            "enter_hand responder must see T1 in a triggerable zone"
        );
        assert!(out.data.board.regions["hand1"]
            .card_ids
            .contains(&"T1".into()));
        assert!(out.data.board.regions["transit"].card_ids.is_empty());
        assert!(out.data.board.regions["limbo"].card_ids.is_empty());
    }

    #[test]
    fn shuffle_does_not_pull_transit_cards_back_to_deck() {
        let mut snap = base_snap(&[]);
        snap.data.board.cards.insert(
            "T0".into(),
            Card {
                id: "T0".into(),
                definition_id: "T0".into(),
                card_type: CardType::Treachery,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.cards.insert(
            "T9".into(),
            Card {
                id: "T9".into(),
                definition_id: "T9".into(),
                card_type: CardType::Treachery,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data
            .board
            .regions
            .get_mut("transit")
            .unwrap()
            .card_ids
            .push("T0".into());
        snap.data.board.regions.get_mut("enc_discard").unwrap().card_ids = vec!["T9".into()];
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert_eq!(rep.shuffles, 1);
        assert_eq!(rep.drawn, vec!["T9"]);
        assert!(out.data.board.regions["hand1"]
            .card_ids
            .contains(&"T9".into()));
        assert!(out.data.board.regions["transit"]
            .card_ids
            .contains(&"T0".into()));
        assert!(!out.data.board.regions["enc_deck"]
            .card_ids
            .contains(&"T0".into()));
    }

    #[test]
    fn reverse_settle_still_uses_limbo_not_transit() {
        let mut snap = base_snap(&[]);
        snap.data.board.cards.insert(
            "held_e".into(),
            Card {
                id: "held_e".into(),
                definition_id: "held_e".into(),
                card_type: CardType::Enemy,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::B,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "held".into(),
            Region {
                id: "held".into(),
                place: "play_area".into(),
                card_ids: vec!["held_e".into()],
                ..Region::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let (out, rep) = resolve_card(
            snap,
            &mut rt,
            &ResolveCardSpec {
                drawer_id: "inv1".into(),
                card_id: "held_e".into(),
                limbo_region: "limbo".into(),
                transit_region: "transit".into(),
                discard_region: "enc_discard".into(),
                as_drawn: false,
            },
            &EncounterCardFlags::default(),
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.spawned);
        assert!(out.data.board.regions["transit"].card_ids.is_empty());
        assert!(out.data.board.regions["limbo"].card_ids.is_empty());
    }

    fn snap_with_ward(deck: &[&str]) -> Snapshot {
        let mut snap = base_snap(deck);
        snap.data.board.cards.insert(
            "01565".into(),
            Card {
                id: "01565".into(),
                definition_id: "01565".into(),
                card_type: CardType::Event,
                owner_id: "inv1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data
            .board
            .regions
            .get_mut("hand1")
            .unwrap()
            .card_ids
            .push("01565".into());
        snap
    }

    fn mount_ward_01565(rt: &mut SeqRuntime, drawn_id: &str) {
        use crate::ability_ir::{load_ability_json, WARD_OF_PROTECTION_01565_PLAY_JSON};
        use crate::choice::AutoChoiceMode;
        use crate::response::{
            AbilityResponseMode, ResponseEntry, ResponseFireBody, ResponseSpec, ResponseWindowOpts,
        };

        let ward = load_ability_json(WARD_OF_PROTECTION_01565_PLAY_JSON).expect("01565");
        assert_eq!(ward.hook.flow_id, "seq.enter_hand");
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::reaction(
                "01565",
                ward.hook.flow_id,
                TimingSlot::When,
                "inv1",
                "01565",
            ),
            ResponseFireBody::RecordCardPlace {
                card_id: drawn_id.into(),
                key: "ward_draw_out_place".into(),
            },
        ));
    }

    #[test]
    fn ward_01565_plays_when_drawn_treachery_is_in_transit() {
        let snap = snap_with_ward(&["T1"]);
        let mut rt = SeqRuntime::new();
        mount_ward_01565(&mut rt, "T1");
        let defs = DefinitionTable::default();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags {
                has_revelation: true,
                ..EncounterCardFlags::default()
            },
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(rep.cards[0].when_draw_opened);
        assert!(rt.fire_log.iter().any(|id| id == "01565"));
        assert_eq!(
            out.data
                .facts
                .chronicle
                .remembered
                .get("ward_draw_out_place")
                .map(String::as_str),
            Some("transit")
        );
        assert!(!rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == "seq.draw.encounter.g1_draw"));
    }

    #[test]
    fn ward_01565_does_not_play_on_reverse_settle() {
        let mut snap = snap_with_ward(&[]);
        snap.data.board.cards.insert(
            "held_t".into(),
            Card {
                id: "held_t".into(),
                definition_id: "held_t".into(),
                card_type: CardType::Treachery,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::B,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "held".into(),
            Region {
                id: "held".into(),
                place: "play_area".into(),
                card_ids: vec!["held_t".into()],
                ..Region::default()
            },
        );
        let mut rt = SeqRuntime::new();
        mount_ward_01565(&mut rt, "held_t");
        let defs = DefinitionTable::default();
        let (_out, rep) = resolve_card(
            snap,
            &mut rt,
            &ResolveCardSpec {
                drawer_id: "inv1".into(),
                card_id: "held_t".into(),
                limbo_region: "limbo".into(),
                transit_region: "transit".into(),
                discard_region: "enc_discard".into(),
                as_drawn: false,
            },
            &EncounterCardFlags {
                has_revelation: true,
                ..EncounterCardFlags::default()
            },
            &defs,
            None,
            None,
        )
        .unwrap();
        assert!(!rep.when_draw_opened);
        assert!(!rt.fire_log.iter().any(|id| id == "01565"));
    }
}
