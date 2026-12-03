//! Pay-pack helpers beyond sole resources (AHLP-26 P5).
//!
//! Exhaust + Uses (token on card) join the Initiation Pay brick shape.
//! Resource FoldCost / contribution stay in `initiation`.

use crate::intent::Intent;
use crate::world::{Snapshot, TOKEN_SUPPLY};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostError {
    MissingCard(String),
    AlreadyExhausted(String),
    MissingTokensRegion(String),
    InsufficientUses { have: i32, need: i32 },
}

/// Pay exhaust: SetExhausted if ready.
pub fn exhaust_pay_intent(snap: &Snapshot, card_id: &str) -> Result<Intent, CostError> {
    let card = snap
        .data
        .board
        .cards
        .get(card_id)
        .ok_or_else(|| CostError::MissingCard(card_id.into()))?;
    if card.exhausted {
        return Err(CostError::AlreadyExhausted(card_id.into()));
    }
    Ok(Intent::SetExhausted {
        card_id: card_id.into(),
        exhausted: true,
    })
}

/// Pay Uses X of `token_type` from the card's `tokens` place → `$supply`.
///
/// **Zero ban:** `amount <= 0` → `Ok(None)`（跳过 Pay，不是 TransferToken(0)）。
pub fn uses_pay_intent(
    snap: &Snapshot,
    card_id: &str,
    token_type: &str,
    amount: i32,
) -> Result<Option<Intent>, CostError> {
    if amount <= 0 {
        return Ok(None);
    }
    let region_id = snap
        .region_id_for_place(card_id, "tokens")
        .ok_or_else(|| CostError::MissingTokensRegion(card_id.into()))?
        .clone();
    let have = snap.token_on_card(card_id, token_type);
    if have < amount {
        return Err(CostError::InsufficientUses {
            have,
            need: amount,
        });
    }
    Ok(Some(Intent::TransferToken {
        token_type: token_type.into(),
        amount,
        from_region: region_id,
        to_region: TOKEN_SUPPLY.into(),
    }))
}

/// Pack exhaust ⊕ uses into one Pay list (order: exhaust then uses).
pub fn pack_exhaust_and_uses(
    snap: &Snapshot,
    card_id: &str,
    token_type: &str,
    uses: i32,
) -> Result<Vec<Intent>, CostError> {
    let mut out = vec![exhaust_pay_intent(snap, card_id)?];
    if let Some(pay) = uses_pay_intent(snap, card_id, token_type, uses)? {
        out.push(pay);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::commit;
    use crate::world::{Board, Card, CardType, Face, Region, Snapshot};
    use std::collections::BTreeMap;

    fn snap_asset(ammo: i32) -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "gun".into(),
            Card {
                id: "gun".into(),
                definition_id: "gun".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "tok_gun".into(),
            Region {
                id: "tok_gun".into(),
                place: "tokens".into(),
                host_card_id: "gun".into(),
                token_stacks: BTreeMap::from([("ammo".into(), ammo)]),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap
    }

    #[test]
    fn exhaust_and_uses_commit() {
        let snap = snap_asset(2);
        let pack = pack_exhaust_and_uses(&snap, "gun", "ammo", 1).unwrap();
        let (out, report) = commit(snap, &pack).unwrap();
        assert!(report.created);
        assert!(out.data.board.cards["gun"].exhausted);
        assert_eq!(out.token_on_card("gun", "ammo"), 1);
    }

    #[test]
    fn uses_insufficient() {
        let snap = snap_asset(0);
        assert!(matches!(
            uses_pay_intent(&snap, "gun", "ammo", 1),
            Err(CostError::InsufficientUses { .. })
        ));
    }

    #[test]
    fn uses_zero_skips_pay() {
        let snap = snap_asset(2);
        assert!(uses_pay_intent(&snap, "gun", "ammo", 0).unwrap().is_none());
        let pack = pack_exhaust_and_uses(&snap, "gun", "ammo", 0).unwrap();
        assert_eq!(pack.len(), 1); // exhaust only
    }
}
