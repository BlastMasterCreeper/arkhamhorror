//! Eligibility candidate filters (prefs 2026-12-08).
//!
//! **禁止 Eligibility 直读 forbid payload**（prefs）：候选排除 = 以该目标
//! 走结算序列时**有效性失败**的后果。硬门/`legal`/`forbids_*` 只在 settle
//! 核（[`crate::zone::zone_move`]、[`crate::attack::perform_attack`]）内消费。
//!
//! Hand discard:
//! - **Choose**：dry-run `zone_move(hand→discard)`；失败（含 LeaveHand Guard）→ 不出候选。
//!   弱点另按印刷 `is_weakness` 筛（非 forbid）。
//! - **All / Random**：不因 LeaveHand 剔候选；无选择弃在 settle 硬挡。
//!
//! Attack（enemy perform-attack；prefs Fight≠Attack）:
//! - 地点池 dry-run [`crate::attack::perform_attack`]；失败（含 Aloof∧未交战）→ 不出候选。

use crate::attack::{perform_attack, AttackKind, AttackSpec};
use crate::characteristic::{is_weakness, DefinitionTable};
use crate::world::{CardType, Snapshot};
use crate::zone::zone_move;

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

    /// Choose mode excludes cards whose discard settle would fail validity.
    pub fn uses_settle_validity(self) -> bool {
        matches!(self, Self::Choose)
    }
}

/// Hand cards eligible for discard under `mode`.
///
/// `discard_region` is the settle destination used for Choose-mode dry-run
/// ([`zone_move`]). All/Random ignore leave-hand validity at candidate time.
pub fn hand_discard_candidates(
    snap: &Snapshot,
    defs: &DefinitionTable,
    hand_region: &str,
    discard_region: &str,
    mode: HandDiscardMode,
) -> Vec<String> {
    let Some(hand) = snap.data.board.regions.get(hand_region) else {
        return Vec::new();
    };
    hand.card_ids
        .iter()
        .filter(|cid| {
            is_hand_discard_candidate(snap, defs, cid, hand_region, discard_region, mode)
        })
        .cloned()
        .collect()
}

/// Whether `card_id` may appear as a discard-from-hand candidate under `mode`.
pub fn is_hand_discard_candidate(
    snap: &Snapshot,
    defs: &DefinitionTable,
    card_id: &str,
    hand_region: &str,
    discard_region: &str,
    mode: HandDiscardMode,
) -> bool {
    if mode.filters_weakness() && is_weakness(snap, defs, card_id) {
        return false;
    }
    if mode.uses_settle_validity()
        && !can_settle_hand_discard(snap, card_id, hand_region, discard_region)
    {
        return false;
    }
    true
}

/// Dry-run leave-hand settle: clone + [`zone_move`]. Does not read `forbids_*`.
fn can_settle_hand_discard(
    snap: &Snapshot,
    card_id: &str,
    hand_region: &str,
    discard_region: &str,
) -> bool {
    zone_move(
        snap.clone(),
        card_id,
        hand_region,
        discard_region,
        None,
    )
    .is_ok()
}

/// Enemies that may **Attack** `investigator_id` (enemy perform-attack semantics).
///
/// Pool: enemies in the investigator's location `on` region and threat area.
/// Filtered by dry-run [`perform_attack`] (validity), not by reading forbid helpers.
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
    can_settle_attack(snap, enemy_id, investigator_id)
}

/// Dry-run Attack settle: clone + [`perform_attack`] (damage 0). No `forbids_*` read.
fn can_settle_attack(snap: &Snapshot, enemy_id: &str, investigator_id: &str) -> bool {
    perform_attack(
        snap.clone(),
        &AttackSpec {
            enemy_id: enemy_id.into(),
            investigator_id: investigator_id.into(),
            kind: AttackKind::EnemyPhase,
            damage: 0,
        },
    )
    .is_ok()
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
    use crate::zone::ZoneError;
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
        regions.insert(
            "discard".into(),
            Region {
                id: "discard".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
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
    fn choose_excludes_weakness_and_hidden_via_settle_validity() {
        let (snap, defs) = board();
        let cands =
            hand_discard_candidates(&snap, &defs, "hand", "discard", HandDiscardMode::Choose);
        assert_eq!(cands, vec!["n1".to_string(), "n2".to_string()]);
        assert!(!is_hand_discard_candidate(
            &snap,
            &defs,
            "w1",
            "hand",
            "discard",
            HandDiscardMode::Choose
        ));
        assert!(!is_hand_discard_candidate(
            &snap,
            &defs,
            "h1",
            "hand",
            "discard",
            HandDiscardMode::Choose
        ));
    }

    #[test]
    fn random_and_all_keep_weakness_and_hidden_in_candidates() {
        let (snap, defs) = board();
        for mode in [HandDiscardMode::Random, HandDiscardMode::All] {
            let cands = hand_discard_candidates(&snap, &defs, "hand", "discard", mode);
            assert_eq!(
                cands,
                vec![
                    "n1".to_string(),
                    "w1".to_string(),
                    "h1".to_string(),
                    "n2".to_string()
                ],
                "{mode:?}"
            );
            assert!(is_hand_discard_candidate(
                &snap, &defs, "w1", "hand", "discard", mode
            ));
            assert!(is_hand_discard_candidate(
                &snap, &defs, "h1", "hand", "discard", mode
            ));
        }
    }

    #[test]
    fn all_mode_hidden_still_hard_blocked_at_zone_move() {
        let (snap, _defs) = board();
        let err = zone_move(snap, "h1", "hand", "discard", None).unwrap_err();
        assert!(matches!(err, ZoneError::ForbiddenLeaveHand(_)));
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
    fn attack_candidates_drop_aloof_unengaged_via_settle_validity() {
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
