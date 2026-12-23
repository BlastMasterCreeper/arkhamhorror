//! Investigator draw kernel (AHLP-26 P1 · `seq.draw.investigator` shape).
//!
//! Collect deck → transit, then nest `seq.enter_hand` (抽出时 simultaneous
//! when while the card is in transit) and unredirected enter hand. Empty deck
//! → shuffle discard into deck + 1 horror (inline then · 23 #6); both piles
//! empty → nest `seq.draw.empty_piles_defeated` (23 #8). Collected transit
//! cards stay out of the shuffle.
//!
//! Detachable draw-step envelopes ([`DRAW_ENCOUNTER_STEP_FLOWS`] /
//! [`DRAW_INVESTIGATOR_STEP_FLOWS`]) remain as unpack helpers. Live draw
//! hooks 抽出时 on `seq.enter_hand` simultaneous when, not `g1_draw`.

use crate::intent::{commit, Intent};
use crate::seq::{RunOpts, SeqError, SeqRuntime, TimingSlot, Trigger};
use crate::world::{Audience, Seat, Snapshot, TOKEN_SUPPLY};

/// Outer encounter-draw envelope (Mythos 1.4 / draw encounter).
pub const DRAW_ENCOUNTER_FLOW: &str = "seq.draw.encounter";
/// Detachable G1 Draw step (collect + reveal PreImpact window).
pub const DRAW_ENCOUNTER_G1_DRAW: &str = "seq.draw.encounter.g1_draw";
/// Detachable G2 Peril register step.
pub const DRAW_ENCOUNTER_G2_PERIL: &str = "seq.draw.encounter.g2_peril";
/// Detachable G4 resolve / finalize step.
pub const DRAW_ENCOUNTER_G4_RESOLVE: &str = "seq.draw.encounter.g4_resolve";

/// Encounter draw detachable step envelopes (stable order).
pub const DRAW_ENCOUNTER_STEP_FLOWS: &[&str] = &[
    DRAW_ENCOUNTER_G1_DRAW,
    DRAW_ENCOUNTER_G2_PERIL,
    DRAW_ENCOUNTER_G4_RESOLVE,
];

/// Outer investigator-draw envelope.
pub const DRAW_INVESTIGATOR_FLOW: &str = "seq.draw.investigator";
/// Detachable D1 collect step.
pub const DRAW_INVESTIGATOR_D1_COLLECT: &str = "seq.draw.investigator.d1_collect";
/// Detachable D2 reveal step.
pub const DRAW_INVESTIGATOR_D2_REVEAL: &str = "seq.draw.investigator.d2_reveal";
/// Detachable D3 enter-hand step.
pub const DRAW_INVESTIGATOR_D3_ENTER_HAND: &str = "seq.draw.investigator.d3_enter_hand";

/// Investigator draw detachable step envelopes (stable order).
pub const DRAW_INVESTIGATOR_STEP_FLOWS: &[&str] = &[
    DRAW_INVESTIGATOR_D1_COLLECT,
    DRAW_INVESTIGATOR_D2_REVEAL,
    DRAW_INVESTIGATOR_D3_ENTER_HAND,
];

#[derive(Clone, Debug)]
pub struct DrawInvestigatorSpec {
    pub investigator_id: String,
    pub deck_region: String,
    pub discard_region: String,
    pub hand_region: String,
    /// Draw / enter-hand collection zone (`place=transit`).
    pub transit_region: String,
    /// Investigator `tokens` place (horror lands here). Empty → skip horror write.
    pub tokens_region: String,
    pub amount: i32,
    /// When true, [`Intent::SetAudience`] Controller while the card is in transit.
    pub reveal_to_controller: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawReport {
    pub drawn: Vec<String>,
    pub shuffles: i32,
    pub horror_taken: i32,
    /// Requested amount not fully met (deck+discard exhausted).
    pub shortfall: bool,
    /// 23 #8: both piles empty while still needing a card.
    pub empty_piles: bool,
    pub empty_piles_defeated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawError {
    NonPositiveAmount(i32),
    MissingRegion(String),
    MissingSeat(String),
    Commit(crate::intent::CommitError),
    Seq(SeqError),
    Zone(crate::zone::ZoneError),
}

fn region_cards<'a>(snap: &'a Snapshot, id: &str) -> Result<&'a Vec<String>, DrawError> {
    snap.data
        .board
        .regions
        .get(id)
        .map(|r| &r.card_ids)
        .ok_or_else(|| DrawError::MissingRegion(id.into()))
}

fn deck_empty(snap: &Snapshot, deck: &str) -> Result<bool, DrawError> {
    Ok(region_cards(snap, deck)?.is_empty())
}

fn discard_empty(snap: &Snapshot, discard: &str) -> Result<bool, DrawError> {
    Ok(region_cards(snap, discard)?.is_empty())
}

/// Deterministic refill: move discard → deck in reverse discard order (thin; not RNG).
fn shuffle_discard_into_deck_intents(
    snap: &Snapshot,
    deck: &str,
    discard: &str,
) -> Result<Vec<Intent>, DrawError> {
    let cards = region_cards(snap, discard)?.clone();
    let mut intents = Vec::with_capacity(cards.len());
    for card_id in cards.into_iter().rev() {
        intents.push(Intent::MoveCard {
            card_id,
            from_region: discard.into(),
            to_region: deck.into(),
        });
    }
    Ok(intents)
}

fn horror_intent(tokens_region: &str) -> Option<Intent> {
    if tokens_region.is_empty() {
        return None;
    }
    Some(Intent::TransferToken {
        token_type: "horror".into(),
        amount: 1,
        from_region: TOKEN_SUPPLY.into(),
        to_region: tokens_region.into(),
    })
}

fn card_in_region(snap: &Snapshot, card_id: &str, region_id: &str) -> bool {
    snap.data
        .board
        .regions
        .get(region_id)
        .is_some_and(|r| r.card_ids.iter().any(|id| id == card_id))
}

fn nest_enter_hand(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    card_id: &str,
    investigator_id: &str,
) -> Result<bool, DrawError> {
    let cid = card_id.to_string();
    let mut trigger = Trigger::new("seq.enter_hand");
    trigger.payload.insert("subject".into(), card_id.into());
    trigger
        .payload
        .insert("actor".into(), investigator_id.into());
    trigger.payload.insert("as_drawn".into(), "1".into());
    trigger.tags.push("draw_out".into());
    match rt.nest(
        snap,
        trigger,
        RunOpts::default(),
        |_snap, _rt| {
            let _ = &cid;
            Ok(true)
        },
    ) {
        Ok(v) => Ok(v),
        Err(SeqError::Cancelled) => Ok(false),
        Err(e) => Err(DrawError::Seq(e)),
    }
}

fn commit_unredirected_enter_hand(
    snap: Snapshot,
    card_id: &str,
    transit_region: &str,
    hand_region: &str,
) -> Result<Snapshot, DrawError> {
    if !card_in_region(&snap, card_id, transit_region) {
        return Ok(snap);
    }
    let (next, _) = commit(
        snap,
        &[Intent::MoveCard {
            card_id: card_id.into(),
            from_region: transit_region.into(),
            to_region: hand_region.into(),
        }],
    )
    .map_err(DrawError::Commit)?;
    Ok(next)
}

/// Draw up to `amount` cards for one investigator (empty-deck shuffle+horror).
///
/// Collects into transit first, then nests `seq.enter_hand` while each card
/// is still in transit. Unredirected cards then enter hand.
pub fn draw_investigator(
    mut snap: Snapshot,
    rt: &mut SeqRuntime,
    spec: &DrawInvestigatorSpec,
) -> Result<(Snapshot, DrawReport), DrawError> {
    if spec.amount <= 0 {
        return Err(DrawError::NonPositiveAmount(spec.amount));
    }
    // Validate regions exist up front.
    let _ = region_cards(&snap, &spec.deck_region)?;
    let _ = region_cards(&snap, &spec.discard_region)?;
    let _ = region_cards(&snap, &spec.hand_region)?;
    let _ = region_cards(&snap, &spec.transit_region)?;

    let mut report = DrawReport::default();
    while (report.drawn.len() as i32) < spec.amount {
        if deck_empty(&snap, &spec.deck_region)? {
            if discard_empty(&snap, &spec.discard_region)? {
                report.shortfall = true;
                report.empty_piles = true;
                break;
            }
            let mut pack = shuffle_discard_into_deck_intents(
                &snap,
                &spec.deck_region,
                &spec.discard_region,
            )?;
            if let Some(h) = horror_intent(&spec.tokens_region) {
                pack.push(h);
                report.horror_taken += 1;
            }
            report.shuffles += 1;
            let (next, _) = commit(snap, &pack).map_err(DrawError::Commit)?;
            snap = next;
            continue;
        }
        let top = region_cards(&snap, &spec.deck_region)?
            .first()
            .cloned()
            .expect("deck non-empty");
        let (next, _) = commit(
            snap,
            &[Intent::MoveCard {
                card_id: top.clone(),
                from_region: spec.deck_region.clone(),
                to_region: spec.transit_region.clone(),
            }],
        )
        .map_err(DrawError::Commit)?;
        snap = next;
        report.drawn.push(top);
    }

    for card_id in report.drawn.clone() {
        if spec.reveal_to_controller {
            let (next, _) = commit(
                snap,
                &[Intent::SetAudience {
                    card_id: card_id.clone(),
                    audience: Audience::Controller,
                }],
            )
            .map_err(DrawError::Commit)?;
            snap = next;
        }
        let entered = nest_enter_hand(&mut snap, rt, &card_id, &spec.investigator_id)?;
        if entered {
            snap = commit_unredirected_enter_hand(
                snap,
                &card_id,
                &spec.transit_region,
                &spec.hand_region,
            )?;
        }
    }
    Ok((snap, report))
}

/// 23 #8 — nest investigator defeat when draw fails with both piles empty.
pub fn empty_piles_defeated(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    investigator_id: &str,
    from_region: &str,
    out_region: &str,
) -> Result<bool, DrawError> {
    let inv = investigator_id.to_string();
    let from = from_region.to_string();
    let out = out_region.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new("seq.draw.empty_piles_defeated"),
        RunOpts::default(),
        |snap, _rt| {
            // Mark eliminated then leave-play via zone_move.
            if let Some(seat) = snap.data.seats.get_mut(&inv) {
                *seat = Seat {
                    actions_remaining: 0,
                    eliminated: true,
                    resigned: seat.resigned,
                };
            } else {
                return Err(SeqError::Halt("missing seat".into()));
            }
            match crate::zone::zone_move(snap.clone(), &inv, &from, &out, Some(&out)) {
                Ok((next, _)) => {
                    *snap = next;
                    Ok(true)
                }
                Err(e) => Err(SeqError::Halt(format!("empty_defeat:{e:?}"))),
            }
        },
    );
    match nested {
        Ok(v) => Ok(v),
        Err(SeqError::Cancelled) => Ok(false),
        Err(e) => Err(DrawError::Seq(e)),
    }
}

/// Nest outer [`DRAW_ENCOUNTER_FLOW`] and detachable step envelopes
/// ([`DRAW_ENCOUNTER_STEP_FLOWS`]), parallel to skill-test unpack.
///
/// G1 uses `no_envelope_slot` + brick-boundary when-beat. Live 01565 Ward
/// mounts on `seq.enter_hand` simultaneous when, while the card is in transit.
pub fn run_encounter_steps_in_seq(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
) -> Result<(), DrawError> {
    let nested = rt.nest(
        snap,
        Trigger::new(DRAW_ENCOUNTER_FLOW),
        RunOpts::default(),
        |snap, rt| {
            // G1 Draw — detachable envelope; WOULD/WHEN at brick boundary.
            rt.nest(
                snap,
                Trigger::new(DRAW_ENCOUNTER_G1_DRAW),
                RunOpts {
                    no_envelope_slot: true,
                    ..RunOpts::default()
                },
                |snap, rt| {
                    rt.offer_slot(snap, TimingSlot::When)?;
                    Ok(())
                },
            )?;
            // G2 Peril register — empty envelope (WHEN/AFTER available).
            rt.nest(
                snap,
                Trigger::new(DRAW_ENCOUNTER_G2_PERIL),
                RunOpts::default(),
                |_snap, _rt| Ok(()),
            )?;
            // G4 resolve / finalize.
            rt.nest(
                snap,
                Trigger::new(DRAW_ENCOUNTER_G4_RESOLVE),
                RunOpts::default(),
                |_snap, _rt| Ok(()),
            )?;
            Ok(())
        },
    );
    match nested {
        Ok(()) => Ok(()),
        Err(SeqError::Cancelled) => Ok(()),
        Err(e) => Err(DrawError::Seq(e)),
    }
}

/// Nest outer [`DRAW_INVESTIGATOR_FLOW`] and detachable D1–D3 step envelopes.
pub fn run_investigator_steps_in_seq(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
) -> Result<(), DrawError> {
    let nested = rt.nest(
        snap,
        Trigger::new(DRAW_INVESTIGATOR_FLOW),
        RunOpts::default(),
        |snap, rt| {
            for flow in DRAW_INVESTIGATOR_STEP_FLOWS {
                let opts = if *flow == DRAW_INVESTIGATOR_D1_COLLECT {
                    RunOpts {
                        no_envelope_slot: true,
                        ..RunOpts::default()
                    }
                } else {
                    RunOpts::default()
                };
                rt.nest(snap, Trigger::new(*flow), opts, |snap, rt| {
                    if *flow == DRAW_INVESTIGATOR_D1_COLLECT {
                        rt.offer_slot(snap, TimingSlot::When)?;
                    }
                    Ok(())
                })?;
            }
            Ok(())
        },
    );
    match nested {
        Ok(()) => Ok(()),
        Err(SeqError::Cancelled) => Ok(()),
        Err(e) => Err(DrawError::Seq(e)),
    }
}

/// Draw then nest empty-piles defeat when both piles were empty mid-draw.
pub fn draw_investigator_resolving_empty(
    snap: Snapshot,
    rt: &mut SeqRuntime,
    spec: &DrawInvestigatorSpec,
    investigator_from_region: &str,
    investigator_out_region: &str,
) -> Result<(Snapshot, DrawReport), DrawError> {
    let (mut snap, mut report) = draw_investigator(snap, rt, spec)?;
    if report.empty_piles {
        let defeated = empty_piles_defeated(
            &mut snap,
            rt,
            &spec.investigator_id,
            investigator_from_region,
            investigator_out_region,
        )?;
        report.empty_piles_defeated = defeated;
    }
    Ok((snap, report))
}

/// Resolve regions from investigator places (`deck` / `hand` / `discard` / `tokens`).
pub fn draw_investigator_by_places(
    snap: Snapshot,
    investigator_id: impl Into<String>,
    amount: i32,
    reveal_to_controller: bool,
) -> Result<(Snapshot, DrawReport), DrawError> {
    let inv = investigator_id.into();
    let deck = snap
        .region_id_for_place(&inv, "deck")
        .ok_or_else(|| DrawError::MissingRegion(format!("deck@{inv}")))?
        .clone();
    let hand = snap
        .region_id_for_place(&inv, "hand")
        .ok_or_else(|| DrawError::MissingRegion(format!("hand@{inv}")))?
        .clone();
    let discard = snap
        .region_id_for_place(&inv, "discard")
        .ok_or_else(|| DrawError::MissingRegion(format!("discard@{inv}")))?
        .clone();
    let tokens = snap
        .region_id_for_place(&inv, "tokens")
        .cloned()
        .unwrap_or_default();
    let transit = snap
        .data
        .board
        .regions
        .iter()
        .find(|(_, r)| r.place == crate::zone::PLACE_TRANSIT)
        .map(|(id, _)| id.clone())
        .ok_or_else(|| DrawError::MissingRegion("transit".into()))?;
    let mut rt = SeqRuntime::new();
    draw_investigator(
        snap,
        &mut rt,
        &DrawInvestigatorSpec {
            investigator_id: inv,
            deck_region: deck,
            discard_region: discard,
            hand_region: hand,
            transit_region: transit,
            tokens_region: tokens,
            amount,
            reveal_to_controller,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Board, Card, CardType, Face, Region};
    use std::collections::BTreeMap;

    fn snap_with_deck(deck: &[&str], discard: &[&str]) -> Snapshot {
        let mut cards = BTreeMap::new();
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
        for id in deck.iter().chain(discard.iter()) {
            cards.insert(
                (*id).into(),
                Card {
                    id: (*id).into(),
                    definition_id: (*id).into(),
                    card_type: CardType::Event,
                    owner_id: "P1".into(),
                    controller_id: "inv1".into(),
                    face: Face::A,
                    exhausted: false,
                    connections: Vec::new(),
                },
            );
        }
        let mut regions = BTreeMap::new();
        regions.insert(
            "deck_inv1".into(),
            Region {
                id: "deck_inv1".into(),
                place: "deck".into(),
                host_card_id: "inv1".into(),
                card_ids: deck.iter().map(|s| (*s).into()).collect(),
                ..Region::default()
            },
        );
        regions.insert(
            "discard_inv1".into(),
            Region {
                id: "discard_inv1".into(),
                place: "discard".into(),
                host_card_id: "inv1".into(),
                card_ids: discard.iter().map(|s| (*s).into()).collect(),
                ..Region::default()
            },
        );
        regions.insert(
            "hand_inv1".into(),
            Region {
                id: "hand_inv1".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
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
            "tokens_inv1".into(),
            Region {
                id: "tokens_inv1".into(),
                place: "tokens".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        Snapshot {
            data: crate::world::Data {
                board: Board { cards, regions },
                ..crate::world::Data::default()
            },
            ..Snapshot::default()
        }
    }

    #[test]
    fn detachable_encounter_step_flows_emit_would_on_g1() {
        use crate::choice::AutoChoiceMode;
        use crate::response::{
            AbilityResponseMode, ResponseEntry, ResponseFireBody, ResponseSpec, ResponseWindowOpts,
        };

        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        // 01565-shaped mount: WOULD on detachable G1, not outer seq.draw.encounter.
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::reaction(
                "ward",
                DRAW_ENCOUNTER_G1_DRAW,
                TimingSlot::Would,
                "inv1",
                "",
            ),
            ResponseFireBody::Trace,
        ));

        run_encounter_steps_in_seq(&mut snap, &mut rt).unwrap();
        assert!(rt.fire_log.iter().any(|id| id == "ward"));
        assert!(rt.bus.events.iter().any(|e| {
            e.sequence_id == DRAW_ENCOUNTER_G1_DRAW && e.slot == TimingSlot::When
        }));
        for flow in DRAW_ENCOUNTER_STEP_FLOWS {
            assert!(
                rt.bus
                    .events
                    .iter()
                    .any(|e| e.sequence_id == *flow && e.slot == TimingSlot::After),
                "missing AFTER for {flow}"
            );
        }
    }

    #[test]
    fn draw_step_envelope_flow_ids_match_constants() {
        assert_eq!(DRAW_ENCOUNTER_STEP_FLOWS.len(), 3);
        assert_eq!(DRAW_ENCOUNTER_STEP_FLOWS[0], DRAW_ENCOUNTER_G1_DRAW);
        assert_eq!(DRAW_INVESTIGATOR_STEP_FLOWS.len(), 3);
        assert_eq!(DRAW_INVESTIGATOR_STEP_FLOWS[0], DRAW_INVESTIGATOR_D1_COLLECT);
    }

    #[test]
    fn draw_two_from_deck() {
        let snap = snap_with_deck(&["a", "b", "c"], &[]);
        let (out, rep) = draw_investigator_by_places(snap, "inv1", 2, true).unwrap();
        assert!(out.data.board.regions["transit"].card_ids.is_empty());
        assert_eq!(rep.drawn, vec!["a", "b"]);
        assert!(!rep.shortfall);
        assert_eq!(rep.shuffles, 0);
        assert!(out.data.board.regions["hand_inv1"]
            .card_ids
            .contains(&"a".into()));
        assert_eq!(out.data.audience.get("a"), Some(&Audience::Controller));
    }

    #[test]
    fn empty_deck_shuffles_discard_and_takes_horror() {
        let snap = snap_with_deck(&[], &["x", "y"]);
        let (out, rep) = draw_investigator_by_places(snap, "inv1", 1, false).unwrap();
        assert_eq!(rep.shuffles, 1);
        assert_eq!(rep.horror_taken, 1);
        assert_eq!(rep.drawn.len(), 1);
        assert_eq!(
            out.data.board.regions["tokens_inv1"]
                .token_stacks
                .get("horror")
                .copied()
                .unwrap_or(0),
            1
        );
        assert!(out.data.board.regions["discard_inv1"].card_ids.is_empty());
    }

    #[test]
    fn shortfall_when_deck_and_discard_empty() {
        let snap = snap_with_deck(&[], &[]);
        let (_out, rep) = draw_investigator_by_places(snap, "inv1", 2, false).unwrap();
        assert!(rep.shortfall);
        assert!(rep.empty_piles);
        assert!(rep.drawn.is_empty());
    }

    #[test]
    fn empty_piles_nests_investigator_defeat() {
        use crate::world::Seat;
        let mut snap = snap_with_deck(&[], &[]);
        snap.data.seats.insert("inv1".into(), Seat::fresh(3));
        snap.data.board.regions.insert(
            "on_loc".into(),
            Region {
                id: "on_loc".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into()],
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "out".into(),
            Region {
                id: "out".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_investigator_resolving_empty(
            snap,
            &mut rt,
            &DrawInvestigatorSpec {
                investigator_id: "inv1".into(),
                deck_region: "deck_inv1".into(),
                discard_region: "discard_inv1".into(),
                hand_region: "hand_inv1".into(),
                transit_region: "transit".into(),
                tokens_region: "tokens_inv1".into(),
                amount: 1,
                reveal_to_controller: false,
            },
            "on_loc",
            "out",
        )
        .unwrap();
        assert!(rep.empty_piles_defeated);
        assert!(out.data.seats["inv1"].eliminated);
        assert!(out
            .data
            .board
            .regions
            .get("out")
            .unwrap()
            .card_ids
            .contains(&"inv1".into()));
    }

    #[test]
    fn investigator_draw_nests_enter_hand_from_transit() {
        use crate::choice::AutoChoiceMode;
        use crate::response::{
            AbilityResponseMode, ResponseEntry, ResponseFireBody, ResponseSpec, ResponseWindowOpts,
        };

        let snap = snap_with_deck(&["weak1"], &[]);
        let mut rt = SeqRuntime::new();
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::reaction(
                "see_enter",
                "seq.enter_hand",
                TimingSlot::When,
                "inv1",
                "weak1",
            ),
            ResponseFireBody::Trace,
        ));
        let (out, rep) = draw_investigator(
            snap,
            &mut rt,
            &DrawInvestigatorSpec {
                investigator_id: "inv1".into(),
                deck_region: "deck_inv1".into(),
                discard_region: "discard_inv1".into(),
                hand_region: "hand_inv1".into(),
                transit_region: "transit".into(),
                tokens_region: "tokens_inv1".into(),
                amount: 1,
                reveal_to_controller: true,
            },
        )
        .unwrap();
        assert_eq!(rep.drawn, vec!["weak1"]);
        assert!(rt.fire_log.iter().any(|id| id == "see_enter"));
        assert!(out.data.board.regions["hand_inv1"]
            .card_ids
            .contains(&"weak1".into()));
        assert!(out.data.board.regions["transit"].card_ids.is_empty());
        assert_eq!(out.data.audience.get("weak1"), Some(&Audience::Controller));
    }

    #[test]
    fn investigator_shuffle_leaves_transit_cards() {
        let mut snap = snap_with_deck(&[], &["b"]);
        snap.data.board.cards.insert(
            "held".into(),
            Card {
                id: "held".into(),
                definition_id: "held".into(),
                card_type: CardType::Event,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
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
            .push("held".into());
        let (out, rep) = draw_investigator_by_places(snap, "inv1", 1, false).unwrap();
        assert_eq!(rep.shuffles, 1);
        assert_eq!(rep.drawn, vec!["b"]);
        assert!(out.data.board.regions["hand_inv1"]
            .card_ids
            .contains(&"b".into()));
        assert!(out.data.board.regions["transit"]
            .card_ids
            .contains(&"held".into()));
        assert!(!out.data.board.regions["deck_inv1"]
            .card_ids
            .contains(&"held".into()));
    }
}
