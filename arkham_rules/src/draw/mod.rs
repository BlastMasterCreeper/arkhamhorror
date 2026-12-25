//! Draw kernel (`seq.draw`; default source = investigator deck).
//!
//! `seq.draw` only extracts from the source into transit. Empty-pile rules
//! follow the source and stay inside draw. Enter-hand / revelation is
//! [`complete_enter_hand`] (`seq.enter_hand`), not bound to the deck.

use crate::intent::{commit, Intent};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{Audience, Seat, Snapshot, TOKEN_SUPPLY};

#[derive(Clone, Debug)]
pub struct DrawInvestigatorSpec {
    pub investigator_id: String,
    pub deck_region: String,
    pub discard_region: String,
    pub hand_region: String,
    /// Investigator `tokens` place (horror lands here). Empty → skip horror write.
    pub tokens_region: String,
    pub amount: i32,
    /// When true, [`Intent::SetAudience`] Controller after each enter-hand.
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

const TRANSIT_REGION: &str = "transit";

fn ensure_transit(mut snap: Snapshot) -> Snapshot {
    snap.data
        .board
        .regions
        .entry(TRANSIT_REGION.into())
        .or_insert_with(|| crate::world::Region {
            id: TRANSIT_REGION.into(),
            place: "transit".into(),
            ..crate::world::Region::default()
        });
    snap
}

/// Move one card from transit into hand. Shared enter-hand physical step.
pub fn complete_enter_hand(
    snap: Snapshot,
    card_id: &str,
    hand_region: &str,
) -> Result<Snapshot, DrawError> {
    let snap = ensure_transit(snap);
    let from = if region_cards(&snap, TRANSIT_REGION)?
        .iter()
        .any(|id| id == card_id)
    {
        TRANSIT_REGION
    } else {
        return Err(DrawError::MissingRegion(format!("transit:{card_id}")));
    };
    let (next, _) = commit(
        snap,
        &[Intent::MoveCard {
            card_id: card_id.into(),
            from_region: from.into(),
            to_region: hand_region.into(),
        }],
    )
    .map_err(DrawError::Commit)?;
    Ok(next)
}

/// Draw up to `amount` cards for one investigator (empty-deck shuffle+horror).
///
/// Cards stop in transit. Call [`complete_enter_hand`] for `seq.enter_hand`.
pub fn draw_investigator(
    mut snap: Snapshot,
    spec: &DrawInvestigatorSpec,
) -> Result<(Snapshot, DrawReport), DrawError> {
    if spec.amount <= 0 {
        return Err(DrawError::NonPositiveAmount(spec.amount));
    }
    snap = ensure_transit(snap);
    // Validate regions exist up front.
    let _ = region_cards(&snap, &spec.deck_region)?;
    let _ = region_cards(&snap, &spec.discard_region)?;
    let _ = region_cards(&snap, &spec.hand_region)?;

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
        let mut pack = vec![Intent::MoveCard {
            card_id: top.clone(),
            from_region: spec.deck_region.clone(),
            to_region: TRANSIT_REGION.into(),
        }];
        if spec.reveal_to_controller {
            pack.push(Intent::SetAudience {
                card_id: top.clone(),
                audience: Audience::Controller,
            });
        }
        let (next, _) = commit(snap, &pack).map_err(DrawError::Commit)?;
        snap = next;
        report.drawn.push(top);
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
        Trigger::new("seq.effect.defeat"),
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

/// Draw then nest empty-piles defeat when both piles were empty mid-draw.
pub fn draw_investigator_resolving_empty(
    snap: Snapshot,
    rt: &mut SeqRuntime,
    spec: &DrawInvestigatorSpec,
    investigator_from_region: &str,
    investigator_out_region: &str,
) -> Result<(Snapshot, DrawReport), DrawError> {
    let (mut snap, mut report) = draw_investigator(snap, spec)?;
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
    draw_investigator(
        snap,
        &DrawInvestigatorSpec {
            investigator_id: inv,
            deck_region: deck,
            discard_region: discard,
            hand_region: hand,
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
    fn draw_two_from_deck() {
        let snap = snap_with_deck(&["a", "b", "c"], &[]);
        let (out, rep) = draw_investigator_by_places(snap, "inv1", 2, true).unwrap();
        assert_eq!(rep.drawn, vec!["a", "b"]);
        assert!(!rep.shortfall);
        assert_eq!(rep.shuffles, 0);
        assert!(out.data.board.regions["transit"]
            .card_ids
            .contains(&"a".into()));
        assert!(out.data.board.regions["hand_inv1"].card_ids.is_empty());
        assert_eq!(out.data.audience.get("a"), Some(&Audience::Controller));
        let entered = complete_enter_hand(out, "a", "hand_inv1").unwrap();
        assert!(entered.data.board.regions["hand_inv1"]
            .card_ids
            .contains(&"a".into()));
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
}
