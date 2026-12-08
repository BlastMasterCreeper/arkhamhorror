//! Eligibility candidate filters (prefs 2026-12-08).
//!
//! Hand discard:
//! - **Hidden leave-hand**: cards with [`crate::restriction::forbids_leave_hand`]
//!   (LeaveHand **GuardIntent**) are never discard candidates — consequence of the
//!   guard, not a discard-only rule.
//! - **Weakness choose-discard**: when the player **chooses** which hand cards to
//!   discard, weaknesses are excluded from candidates. Forced **all** / **random**
//!   discards may still include weaknesses.
//!
//! Attack (enemy perform-attack; prefs Fight≠Attack):
//! - Base pool = enemies at the investigator's location (including threat area).
//! - **Aloof ∧ not engaged** → out of Attack candidate set via
//!   [`crate::restriction::forbids_unengaged_attack`] (not Fight-action validity).
//!
//! Base rules read Guard / Divert elements / printed `is_weakness` — never keyword
//! strings for Hidden / Aloof.

use crate::characteristic::{is_weakness, DefinitionTable};
use crate::restriction::{forbids_leave_hand, forbids_unengaged_attack};
use crate::world::{CardType, Snapshot};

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

/// Enemies that may **Attack** `investigator_id` (enemy perform-attack semantics).
///
/// Pool: enemies in the investigator's location `on` region and in their
/// `threat_area`. Aloof ∧ not engaged with this investigator are filtered out
/// ([`forbids_unengaged_attack`]). Not a Fight-action candidate API.
pub fn attack_candidates(snap: &Snapshot, investigator_id: &str) -> Vec<String> {
    let mut ids = Vec::new();
    if let Some(loc) = snap.location_of(investigator_id) {
        if let Some(rid) = snap.region_id_for_place(loc, "on") {
            push_enemies_from_region(snap, rid, &mut ids);
        }
    }
    if let Some(rid) = snap.region_id_for_place(investigator_id, "threat_area") {
        push_enemies_from_region(snap, rid, &mut ids);
    }
    ids.sort();
    ids.dedup();
    ids.into_iter()
        .filter(|eid| is_attack_candidate(snap, investigator_id, eid))
        .collect()
}

/// Whether `enemy_id` may appear in the Attack candidate set vs `investigator_id`.
pub fn is_attack_candidate(snap: &Snapshot, investigator_id: &str, enemy_id: &str) -> bool {
    let Some(card) = snap.data.board.cards.get(enemy_id) else {
        return false;
    };
    if card.card_type != CardType::Enemy {
        return false;
    }
    if !enemy_in_attack_pool(snap, investigator_id, enemy_id) {
        return false;
    }
    !forbids_unengaged_attack(snap, enemy_id, investigator_id)
}

fn enemy_in_attack_pool(snap: &Snapshot, investigator_id: &str, enemy_id: &str) -> bool {
    if let Some(loc) = snap.location_of(investigator_id) {
        if let Some(rid) = snap.region_id_for_place(loc, "on") {
            if region_has_card(snap, rid, enemy_id) {
                return true;
            }
        }
    }
    if let Some(rid) = snap.region_id_for_place(investigator_id, "threat_area") {
        if region_has_card(snap, rid, enemy_id) {
            return true;
        }
    }
    false
}

fn push_enemies_from_region(snap: &Snapshot, region_id: &str, out: &mut Vec<String>) {
    let Some(region) = snap.data.board.regions.get(region_id) else {
        return;
    };
    for id in &region.card_ids {
        if snap
            .data
            .board
            .cards
            .get(id)
            .map(|c| c.card_type == CardType::Enemy)
            .unwrap_or(false)
        {
            out.push(id.clone());
        }
    }
}

fn region_has_card(snap: &Snapshot, region_id: &str, card_id: &str) -> bool {
    snap.data
        .board
        .regions
        .get(region_id)
        .map(|r| r.card_ids.iter().any(|id| id == card_id))
        .unwrap_or(false)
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

    fn attack_board() -> Snapshot {
        use crate::intent::{commit, Intent};
        use crate::restriction::register_aloof;
        use crate::world::{Board, Region, Seat};

        let mut cards = BTreeMap::new();
        cards.insert(
            "L1".into(),
            Card {
                id: "L1".into(),
                definition_id: "L1".into(),
                card_type: CardType::Location,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                definition_id: "inv1".into(),
                card_type: CardType::Investigator,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "E_plain".into(),
            Card {
                id: "E_plain".into(),
                definition_id: "E_plain".into(),
                card_type: CardType::Enemy,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "E_aloof".into(),
            Card {
                id: "E_aloof".into(),
                definition_id: "E_aloof".into(),
                card_type: CardType::Enemy,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "E_aloof_eng".into(),
            Card {
                id: "E_aloof_eng".into(),
                definition_id: "E_aloof_eng".into(),
                card_type: CardType::Enemy,
                face: Face::A,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec![
                    "inv1".into(),
                    "E_plain".into(),
                    "E_aloof".into(),
                    "E_aloof_eng".into(),
                ],
                ..Region::default()
            },
        );
        regions.insert(
            "threat_inv1".into(),
            Region {
                id: "threat_inv1".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats.insert("inv1".into(), Seat::fresh(3));
        snap = register_aloof(snap, "E_aloof", "aloof:E_aloof", "E_aloof").unwrap();
        snap = register_aloof(snap, "E_aloof_eng", "aloof:E_aloof_eng", "E_aloof_eng").unwrap();
        let (snap, _) = commit(
            snap,
            &[Intent::FactInsert {
                relation: crate::intent::engagement_relation(
                    "eng1",
                    "E_aloof_eng",
                    "E_aloof_eng",
                    "inv1",
                ),
            }],
        )
        .unwrap();
        snap
    }

    #[test]
    fn attack_candidates_drop_aloof_unengaged_keep_engaged() {
        let snap = attack_board();
        let cands = attack_candidates(&snap, "inv1");
        assert_eq!(
            cands,
            vec!["E_aloof_eng".to_string(), "E_plain".to_string()]
        );
        assert!(is_attack_candidate(&snap, "inv1", "E_plain"));
        assert!(!is_attack_candidate(&snap, "inv1", "E_aloof"));
        assert!(is_attack_candidate(&snap, "inv1", "E_aloof_eng"));
    }
}
