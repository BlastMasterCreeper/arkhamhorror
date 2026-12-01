//! Reveal location nest (23 #5 · `seq.effect.reveal_location`).
//!
//! When an investigator enters an unrevealed location: flip face + place clues.
//! Thin: unrevealed = [`Face::B`]; revealed = [`Face::A`].

use crate::intent::{commit, Intent};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{CardType, Face, Snapshot, TOKEN_SUPPLY};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RevealReport {
    pub revealed: bool,
    pub clues_placed: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocationError {
    MissingCard(String),
    NotLocation(String),
    MissingTokensRegion(String),
    Commit(crate::intent::CommitError),
    Seq(SeqError),
}

pub fn is_unrevealed(snap: &Snapshot, location_id: &str) -> bool {
    snap.data
        .board
        .cards
        .get(location_id)
        .map(|c| c.card_type == CardType::Location && c.face == Face::B)
        .unwrap_or(false)
}

/// Nest reveal: SetFace A + place `clue_count` clues on location tokens.
pub fn reveal_location(
    snap: Snapshot,
    location_id: &str,
    clue_count: i32,
) -> Result<(Snapshot, RevealReport), LocationError> {
    let card = snap
        .data
        .board
        .cards
        .get(location_id)
        .ok_or_else(|| LocationError::MissingCard(location_id.into()))?;
    if card.card_type != CardType::Location {
        return Err(LocationError::NotLocation(location_id.into()));
    }
    if card.face == Face::A {
        return Ok((snap, RevealReport::default()));
    }
    let tok = snap
        .region_id_for_place(location_id, "tokens")
        .ok_or_else(|| LocationError::MissingTokensRegion(location_id.into()))?
        .clone();
    let mut intents = vec![Intent::SetFace {
        card_id: location_id.into(),
        face: Face::A,
    }];
    let clues = clue_count.max(0);
    if clues > 0 {
        intents.push(Intent::TransferToken {
            token_type: "clue".into(),
            amount: clues,
            from_region: TOKEN_SUPPLY.into(),
            to_region: tok,
        });
    }
    let (snap, _) = commit(snap, &intents).map_err(LocationError::Commit)?;
    Ok((
        snap,
        RevealReport {
            revealed: true,
            clues_placed: clues,
        },
    ))
}

/// After investigator enters a location: if unrevealed, nest reveal_location.
pub fn maybe_reveal_on_enter(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    location_id: &str,
    mover_id: &str,
    clue_count: i32,
) -> Result<RevealReport, LocationError> {
    let is_inv = snap
        .data
        .board
        .cards
        .get(mover_id)
        .map(|c| c.card_type == CardType::Investigator)
        .unwrap_or(false);
    if !is_inv || !is_unrevealed(snap, location_id) {
        return Ok(RevealReport::default());
    }
    let loc = location_id.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new("seq.effect.reveal_location"),
        RunOpts::default(),
        |snap, _rt| match reveal_location(snap.clone(), &loc, clue_count) {
            Ok((next, rep)) => {
                *snap = next;
                Ok(rep)
            }
            Err(e) => Err(SeqError::Halt(format!("reveal:{e:?}"))),
        },
    );
    match nested {
        Ok(rep) => Ok(rep),
        Err(SeqError::Cancelled) => Ok(RevealReport::default()),
        Err(e) => Err(LocationError::Seq(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Board, Card, CardType, Face, Region};
    use std::collections::BTreeMap;

    fn snap_unrevealed() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "L1".into(),
            Card {
                id: "L1".into(),
                definition_id: "L1".into(),
                card_type: CardType::Location,
                owner_id: "scenario".into(),
                controller_id: "scenario".into(),
                face: Face::B,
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
            "tok".into(),
            Region {
                id: "tok".into(),
                place: "tokens".into(),
                host_card_id: "L1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap
    }

    #[test]
    fn enter_unrevealed_nests_reveal_and_clues() {
        let mut snap = snap_unrevealed();
        let mut rt = SeqRuntime::new();
        let rep = maybe_reveal_on_enter(&mut snap, &mut rt, "L1", "inv1", 2).unwrap();
        assert!(rep.revealed);
        assert_eq!(rep.clues_placed, 2);
        assert_eq!(snap.data.board.cards["L1"].face, Face::A);
        assert_eq!(snap.token_on_card("L1", "clue"), 2);
    }
}
