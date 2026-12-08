//! Hand-discard Eligibility filters (prefs 2026-12-08).
//!
//! Two orthogonal rules:
//! - **Hidden leave-hand**: cards with [`crate::restriction::forbids_leave_hand`]
//!   (LeaveHand **GuardIntent**) are never discard candidates — consequence of the
//!   guard, not a discard-only rule.
//! - **Weakness choose-discard**: when the player **chooses** which hand cards to
//!   discard, weaknesses are excluded from candidates. Forced **all** / **random**
//!   discards may still include weaknesses.
//!
//! Base rules read Guard / Divert elements / printed `is_weakness` — never the
//! Hidden keyword string.

use crate::characteristic::{is_weakness, DefinitionTable};
use crate::restriction::forbids_leave_hand;
use crate::world::Snapshot;

/// How hand cards are selected for discard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandDiscardMode {
    /// Player chooses among candidates (Upkeep 4.5, "discard a card from hand", …).
    Choose,
    /// No choice — discard the whole set / every matching card.
    All,
    /// No choice among individuals — random pick from the pool.
    Random,
}

impl HandDiscardMode {
    pub fn filters_weakness(self) -> bool {
        matches!(self, Self::Choose)
    }
}

/// Hand cards eligible for discard under `mode`.
///
/// Order preserved from the hand region. Hidden Divert always filtered;
/// weakness filtered only for [`HandDiscardMode::Choose`].
pub fn hand_discard_candidates(
    snap: &Snapshot,
    defs: &DefinitionTable,
    hand_region: &str,
    mode: HandDiscardMode,
) -> Vec<String> {
    let Some(hand) = snap.data.board.regions.get(hand_region) else {
        return Vec::new();
    };
    hand.card_ids
        .iter()
        .filter(|cid| !forbids_leave_hand(snap, cid))
        .filter(|cid| !(mode.filters_weakness() && is_weakness(snap, defs, cid)))
        .cloned()
        .collect()
}

/// Whether `card_id` may appear as a discard-from-hand candidate under `mode`.
pub fn is_hand_discard_candidate(
    snap: &Snapshot,
    defs: &DefinitionTable,
    card_id: &str,
    mode: HandDiscardMode,
) -> bool {
    if forbids_leave_hand(snap, card_id) {
        return false;
    }
    if mode.filters_weakness() && is_weakness(snap, defs, card_id) {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::restriction::mount_hidden_keyword;
    use crate::world::{Board, Card, CardType, Face, Region};
    use std::collections::{BTreeMap, BTreeSet};

    fn card(id: &str, def: &str, ty: CardType) -> Card {
        Card {
            id: id.into(),
            definition_id: def.into(),
            card_type: ty,
            owner_id: "P1".into(),
            controller_id: "inv1".into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn board() -> (Snapshot, DefinitionTable) {
        let mut cards = BTreeMap::new();
        cards.insert("n1".into(), card("n1", "n1", CardType::Event));
        cards.insert("w1".into(), card("w1", "w1", CardType::Event));
        cards.insert("h1".into(), card("h1", "h1", CardType::Treachery));
        cards.insert("n2".into(), card("n2", "n2", CardType::Asset));
        let mut regions = BTreeMap::new();
        regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["n1".into(), "w1".into(), "h1".into(), "n2".into()],
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        let mut defs = DefinitionTable::default();
        defs.insert("n1", PrintedProfile::default());
        defs.insert(
            "w1",
            PrintedProfile {
                is_weakness: true,
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "h1",
            PrintedProfile {
                keywords: BTreeSet::from(["hidden".into()]),
                ..PrintedProfile::default()
            },
        );
        defs.insert("n2", PrintedProfile::default());
        snap = mount_hidden_keyword(snap, &defs, None, "h1").unwrap();
        (snap, defs)
    }

    #[test]
    fn choose_excludes_weakness_and_hidden() {
        let (snap, defs) = board();
        let cands = hand_discard_candidates(&snap, &defs, "hand", HandDiscardMode::Choose);
        assert_eq!(cands, vec!["n1".to_string(), "n2".to_string()]);
        assert!(!is_hand_discard_candidate(
            &snap,
            &defs,
            "w1",
            HandDiscardMode::Choose
        ));
        assert!(!is_hand_discard_candidate(
            &snap,
            &defs,
            "h1",
            HandDiscardMode::Choose
        ));
    }

    #[test]
    fn random_and_all_keep_weakness_still_drop_hidden() {
        let (snap, defs) = board();
        for mode in [HandDiscardMode::Random, HandDiscardMode::All] {
            let cands = hand_discard_candidates(&snap, &defs, "hand", mode);
            assert_eq!(
                cands,
                vec!["n1".to_string(), "w1".to_string(), "n2".to_string()],
                "{mode:?}"
            );
            assert!(is_hand_discard_candidate(&snap, &defs, "w1", mode));
            assert!(!is_hand_discard_candidate(&snap, &defs, "h1", mode));
        }
    }
}
