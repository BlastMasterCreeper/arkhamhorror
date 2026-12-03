//! Black Market (08055) — mid-game set-aside cohort.
//!
//! Model (`internal/black-market-set-aside-world.md` + preferences):
//! 1. [`CreateRegion`] `place=set_aside_black_market` (one active cohort / region).
//! 2. Move top cards from investigator decks into that region.
//! 3. Lasting Guard **Permit** `Play` + [`GateScope::RegionSource`] (bind `region_id`).
//! 4. Next investigation-phase start: shuffle still-set-aside into owners' decks
//!    (FAQ 1.13: single card → empty deck stays in region).
//! 5. Empty cohort → drop grant + [`DestroyRegion`].

use std::collections::BTreeMap;

use crate::intent::{commit, guard_policy, CommitError, Intent};
use crate::legal::play_source_region_ids;
use crate::world::{
    CardType, GatePayload, GateScope, GuardPolarity, Region, RegionShape, Snapshot,
};

/// Board place subtype for 08055 cohorts (≠ Bonded `set_aside` / unique overflow).
pub const PLACE_BLACK_MARKET: &str = "set_aside_black_market";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlackMarketError {
    Commit(CommitError),
    MissingRegion(String),
    MissingCard(String),
    WrongPlace {
        region_id: String,
        place: String,
    },
    EmptyDeckList,
    NotEnoughCards {
        need: usize,
        have: usize,
    },
}

impl From<CommitError> for BlackMarketError {
    fn from(e: CommitError) -> Self {
        Self::Commit(e)
    }
}

#[derive(Clone, Debug)]
pub struct OpenSpec {
    /// Black Market event instance — region host + policy source.
    pub event_card_id: String,
    pub region_id: String,
    pub policy_id: String,
    /// Deck region ids to reveal from (front = top), in call order.
    pub deck_region_ids: Vec<String>,
    /// Cards to reveal (printed: 5).
    pub count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenReport {
    pub region_id: String,
    pub policy_id: String,
    pub revealed: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShuffleReport {
    pub shuffled: Vec<String>,
    /// FAQ 1.13 leftovers (single card into empty owner deck).
    pub remained: Vec<String>,
    pub region_destroyed: bool,
    pub grant_removed: bool,
}

/// Build Permit Play + RegionSource lasting grant (not a separate as-if body).
pub fn play_source_grant(
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
    region_id: impl Into<String>,
) -> crate::world::Policy {
    let region_id = region_id.into();
    let mut p = guard_policy(
        policy_id,
        source_card_id,
        GuardPolarity::Permit,
        GatePayload::Play {
            scope: GateScope::RegionSource {
                region_id: region_id.clone(),
            },
        },
    );
    p.shell.lifetime = "while_bm_set_aside".into();
    p.shell.bound_id = region_id;
    p
}

/// Asset/Event only — skills/weakness encounter types are not "played" via BM.
pub fn may_play_via_black_market(card_type: CardType) -> bool {
    matches!(card_type, CardType::Asset | CardType::Event)
}

/// Cards currently offered by lasting RegionSource grants (playable types only).
pub fn playable_card_ids(snap: &Snapshot) -> Vec<String> {
    let mut out = Vec::new();
    for rid in play_source_region_ids(&snap.data) {
        let Some(region) = snap.data.board.regions.get(&rid) else {
            continue;
        };
        for cid in &region.card_ids {
            let Some(card) = snap.data.board.cards.get(cid) else {
                continue;
            };
            if may_play_via_black_market(card.card_type) {
                out.push(cid.clone());
            }
        }
    }
    out
}

/// Open one BM cohort: CreateRegion → MoveCard×N → ConstraintInsert grant.
pub fn open_black_market(
    snap: Snapshot,
    spec: OpenSpec,
) -> Result<(Snapshot, OpenReport), BlackMarketError> {
    if spec.deck_region_ids.is_empty() {
        return Err(BlackMarketError::EmptyDeckList);
    }
    let need = spec.count;
    let mut available = 0usize;
    for deck in &spec.deck_region_ids {
        let region = snap
            .data
            .board
            .regions
            .get(deck)
            .ok_or_else(|| BlackMarketError::MissingRegion(deck.clone()))?;
        available += region.card_ids.len();
    }
    if available < need {
        return Err(BlackMarketError::NotEnoughCards {
            need,
            have: available,
        });
    }

    let region = Region {
        id: spec.region_id.clone(),
        place: PLACE_BLACK_MARKET.into(),
        host_card_id: spec.event_card_id.clone(),
        shape: RegionShape::Flat,
        ..Region::default()
    };

    let mut intents = vec![Intent::CreateRegion { region }];
    let mut revealed = Vec::with_capacity(need);

    // Reveal one-at-a-time across listed decks (top = index 0 of live deck).
    let mut taken_per_deck: BTreeMap<String, usize> = BTreeMap::new();
    'outer: for _ in 0..need {
        for deck in &spec.deck_region_ids {
            let region = snap
                .data
                .board
                .regions
                .get(deck)
                .ok_or_else(|| BlackMarketError::MissingRegion(deck.clone()))?;
            let already = *taken_per_deck.get(deck).unwrap_or(&0);
            if already >= region.card_ids.len() {
                continue;
            }
            let card_id = region.card_ids[already].clone();
            intents.push(Intent::MoveCard {
                card_id: card_id.clone(),
                from_region: deck.clone(),
                to_region: spec.region_id.clone(),
            });
            revealed.push(card_id);
            taken_per_deck
                .entry(deck.clone())
                .and_modify(|n| *n += 1)
                .or_insert(1);
            continue 'outer;
        }
        return Err(BlackMarketError::NotEnoughCards {
            need,
            have: revealed.len(),
        });
    }

    intents.push(Intent::ConstraintInsert {
        policy: play_source_grant(
            spec.policy_id.clone(),
            spec.event_card_id.clone(),
            spec.region_id.clone(),
        ),
    });

    let (snap, _) = commit(snap, &intents)?;
    Ok((
        snap,
        OpenReport {
            region_id: spec.region_id,
            policy_id: spec.policy_id,
            revealed,
        },
    ))
}

/// Owner deck lookup: `owner_id` → deck region id.
pub type OwnerDeckMap = BTreeMap<String, String>;

/// Shuffle cards still in the BM region into owners' decks (FAQ 1.13 batching).
///
/// Groups by owner: if that group has **exactly one** card and the target deck
/// is empty → leave in region; else move the whole group into the deck.
/// When the region ends empty, remove the grant and [`DestroyRegion`].
pub fn shuffle_still_set_aside(
    snap: Snapshot,
    region_id: impl Into<String>,
    policy_id: impl Into<String>,
    owner_decks: &OwnerDeckMap,
) -> Result<(Snapshot, ShuffleReport), BlackMarketError> {
    let region_id = region_id.into();
    let policy_id = policy_id.into();
    let region = snap
        .data
        .board
        .regions
        .get(&region_id)
        .ok_or_else(|| BlackMarketError::MissingRegion(region_id.clone()))?;
    if region.place != PLACE_BLACK_MARKET {
        return Err(BlackMarketError::WrongPlace {
            region_id: region_id.clone(),
            place: region.place.clone(),
        });
    }

    let members: Vec<String> = region.card_ids.clone();
    let mut by_owner: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for cid in &members {
        let card = snap
            .data
            .board
            .cards
            .get(cid)
            .ok_or_else(|| BlackMarketError::MissingCard(cid.clone()))?;
        by_owner
            .entry(card.owner_id.clone())
            .or_default()
            .push(cid.clone());
    }

    let mut intents = Vec::new();
    let mut shuffled = Vec::new();
    let mut remained = Vec::new();

    for (owner, cards) in by_owner {
        let deck_id = owner_decks
            .get(&owner)
            .ok_or_else(|| BlackMarketError::MissingRegion(format!("deck@{owner}")))?;
        let deck = snap
            .data
            .board
            .regions
            .get(deck_id)
            .ok_or_else(|| BlackMarketError::MissingRegion(deck_id.clone()))?;
        let deck_empty = deck.card_ids.is_empty();
        // FAQ 1.13: a *single* card cannot be shuffled into an empty deck.
        if cards.len() == 1 && deck_empty {
            remained.extend(cards);
            continue;
        }
        for cid in cards {
            intents.push(Intent::MoveCard {
                card_id: cid.clone(),
                from_region: region_id.clone(),
                to_region: deck_id.clone(),
            });
            shuffled.push(cid);
        }
    }

    let mut snap = if intents.is_empty() {
        snap
    } else {
        commit(snap, &intents)?.0
    };

    let mut report = ShuffleReport {
        shuffled,
        remained: remained.clone(),
        region_destroyed: false,
        grant_removed: false,
    };

    let empty = snap
        .data
        .board
        .regions
        .get(&region_id)
        .map(|r| r.card_ids.is_empty())
        .unwrap_or(true);
    if empty {
        let (s2, gc) = finalize_empty_cohort(snap, &region_id, &policy_id)?;
        snap = s2;
        report.region_destroyed = gc.region_destroyed;
        report.grant_removed = gc.grant_removed;
    }

    Ok((snap, report))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GcReport {
    pub region_destroyed: bool,
    pub grant_removed: bool,
}

/// Drop lasting grant + DestroyRegion when cohort is empty.
pub fn finalize_empty_cohort(
    snap: Snapshot,
    region_id: &str,
    policy_id: &str,
) -> Result<(Snapshot, GcReport), BlackMarketError> {
    let region = snap
        .data
        .board
        .regions
        .get(region_id)
        .ok_or_else(|| BlackMarketError::MissingRegion(region_id.into()))?;
    if !region.card_ids.is_empty() || !region.token_stacks.is_empty() {
        return Ok((
            snap,
            GcReport {
                region_destroyed: false,
                grant_removed: false,
            },
        ));
    }

    let mut intents = Vec::new();
    if snap.data.constraints.policies.contains_key(policy_id) {
        intents.push(Intent::CompanionRemove {
            id: policy_id.into(),
        });
    }
    intents.push(Intent::DestroyRegion {
        region_id: region_id.into(),
    });
    let (snap, _) = commit(snap, &intents)?;
    Ok((
        snap,
        GcReport {
            region_destroyed: true,
            grant_removed: true,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Board, Card, CardType, Data, Face, Seat};
    use std::collections::BTreeMap;

    fn card(id: &str, def: &str, ty: CardType, owner: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: def.into(),
            card_type: ty,
            owner_id: owner.into(),
            controller_id: owner.into(),
            face: Face::A,
            ..Card::default()
        }
    }

    fn region(id: &str, place: &str, host: &str, cards: Vec<&str>) -> Region {
        Region {
            id: id.into(),
            place: place.into(),
            host_card_id: host.into(),
            card_ids: cards.into_iter().map(str::to_string).collect(),
            shape: if place.contains("deck") {
                RegionShape::Deck
            } else {
                RegionShape::Flat
            },
            ..Region::default()
        }
    }

    fn base_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("I".into(), card("I", "01001", CardType::Investigator, "P1"));
        cards.insert("bm".into(), card("bm", "08055", CardType::Event, "P1"));
        for (id, def, ty) in [
            ("c1", "e1", CardType::Event),
            ("c2", "e2", CardType::Event),
            ("c3", "a1", CardType::Asset),
            ("c4", "a2", CardType::Asset),
            ("c5", "e3", CardType::Event),
            ("w1", "weak", CardType::Treachery),
        ] {
            cards.insert(id.into(), card(id, def, ty, "P1"));
        }

        let mut regions = BTreeMap::new();
        regions.insert(
            "deck_I".into(),
            region(
                "deck_I",
                "deck",
                "I",
                vec!["c1", "c2", "c3", "c4", "c5", "w1"],
            ),
        );
        regions.insert(
            "hand_I".into(),
            region("hand_I", "hand", "I", vec![]),
        );

        let mut seats = BTreeMap::new();
        seats.insert("I".into(), Seat::fresh(3));

        Snapshot {
            data: Data {
                board: Board { cards, regions },
                seats,
                ..Data::default()
            },
            ..Snapshot::default()
        }
    }

    #[test]
    fn open_reveals_five_registers_region_source_grant() {
        let (snap, rep) = open_black_market(
            base_snap(),
            OpenSpec {
                event_card_id: "bm".into(),
                region_id: "bm_1".into(),
                policy_id: "pol_bm_1".into(),
                deck_region_ids: vec!["deck_I".into()],
                count: 5,
            },
        )
        .unwrap();
        assert_eq!(rep.revealed, vec!["c1", "c2", "c3", "c4", "c5"]);
        let r = &snap.data.board.regions["bm_1"];
        assert_eq!(r.place, PLACE_BLACK_MARKET);
        assert_eq!(r.card_ids, rep.revealed);
        assert_eq!(snap.data.board.regions["deck_I"].card_ids, vec!["w1"]);
        match &snap.data.constraints.policies["pol_bm_1"].body {
            crate::world::PolicyBody::GuardIntent {
                polarity: GuardPolarity::Permit,
                gate: GatePayload::Play {
                    scope: GateScope::RegionSource { region_id },
                },
            } => assert_eq!(region_id, "bm_1"),
            other => panic!("expected RegionSource grant, got {other:?}"),
        }
        let playable = playable_card_ids(&snap);
        assert!(playable.contains(&"c1".into()));
        assert!(!playable.contains(&"w1".into())); // still in deck
    }

    #[test]
    fn shuffle_all_then_gc_destroys_region() {
        let (snap, _) = open_black_market(
            base_snap(),
            OpenSpec {
                event_card_id: "bm".into(),
                region_id: "bm_1".into(),
                policy_id: "pol_bm_1".into(),
                deck_region_ids: vec!["deck_I".into()],
                count: 5,
            },
        )
        .unwrap();
        // Leave one card in deck so batch shuffle is not 1.13
        assert!(!snap.data.board.regions["deck_I"].card_ids.is_empty());
        let mut decks = OwnerDeckMap::new();
        decks.insert("P1".into(), "deck_I".into());
        let (snap, rep) = shuffle_still_set_aside(snap, "bm_1", "pol_bm_1", &decks).unwrap();
        assert_eq!(rep.shuffled.len(), 5);
        assert!(rep.remained.is_empty());
        assert!(rep.region_destroyed);
        assert!(rep.grant_removed);
        assert!(!snap.data.board.regions.contains_key("bm_1"));
        assert!(!snap.data.constraints.policies.contains_key("pol_bm_1"));
    }

    #[test]
    fn faq_1_13_single_into_empty_deck_remains() {
        let mut snap = base_snap();
        // Empty deck except we open with 1 card only into BM, then empty deck.
        snap.data.board.regions.get_mut("deck_I").unwrap().card_ids =
            vec!["c1".into()];
        let (snap, _) = open_black_market(
            snap,
            OpenSpec {
                event_card_id: "bm".into(),
                region_id: "bm_1".into(),
                policy_id: "pol_bm_1".into(),
                deck_region_ids: vec!["deck_I".into()],
                count: 1,
            },
        )
        .unwrap();
        assert!(snap.data.board.regions["deck_I"].card_ids.is_empty());
        let mut decks = OwnerDeckMap::new();
        decks.insert("P1".into(), "deck_I".into());
        let (snap, rep) = shuffle_still_set_aside(snap, "bm_1", "pol_bm_1", &decks).unwrap();
        assert!(rep.shuffled.is_empty());
        assert_eq!(rep.remained, vec!["c1".to_string()]);
        assert!(!rep.region_destroyed);
        assert_eq!(snap.data.board.regions["bm_1"].card_ids, vec!["c1"]);
        assert!(snap.data.constraints.policies.contains_key("pol_bm_1"));
    }

    #[test]
    fn treachery_in_bm_not_listed_playable() {
        let mut snap = base_snap();
        snap.data.board.regions.get_mut("deck_I").unwrap().card_ids =
            vec!["w1".into(), "c1".into()];
        let (snap, _) = open_black_market(
            snap,
            OpenSpec {
                event_card_id: "bm".into(),
                region_id: "bm_1".into(),
                policy_id: "pol_bm_1".into(),
                deck_region_ids: vec!["deck_I".into()],
                count: 2,
            },
        )
        .unwrap();
        let playable = playable_card_ids(&snap);
        assert!(playable.contains(&"c1".into()));
        assert!(!playable.contains(&"w1".into()));
    }
}
