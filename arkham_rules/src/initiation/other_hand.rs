//! Play a card from another investigator's hand (43 §3.2.0).
//!
//! Shared shell for **05319** (under your control + dual draw) and **08016**
//! (under their control + PayContribution). Interaction-only PI for pay split
//! lives in [`super::pay_contrib`]; this module wires Resolve place/control and
//! post-play aftermath. Not nest; not Would.

use super::asset_rewrite::build_control_place_rewrite;
use super::pay_contrib::{
    offer_pay_contrib_choice, resolve_pay_contrib_choice, PayContribChoiceRequest, PayContribError,
};
use super::run::{
    run_initiation, InitiationReport, PlayResolveSpec, ValidityError,
};
use super::{default_play_path, InitiationPath, PathEvalContext};
use crate::intent::{commit, Intent};
use crate::world::{CardType, Snapshot};

/// Who controls the card after the other-hand play resolves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtherHandControl {
    /// 08016: under **their** control — owner default; place into owner play area.
    KeepOwner,
    /// 05319: under **your** (initiator) control — place into initiator play area + SetController.
    TakeInitiator,
}

/// Regions / identities for playing a subject from another hand.
#[derive(Clone, Debug)]
pub struct OtherHandPlaySpec {
    pub card_type: CardType,
    pub subject_id: String,
    /// Investigator who initiates (Bob / "You owe me one!" player).
    pub initiator_investigator_id: String,
    pub initiator_player_id: String,
    pub initiator_play_area: String,
    /// Hand owner (card's owner).
    pub hand_owner_investigator_id: String,
    pub hand_owner_player_id: String,
    pub hand_region: String,
    pub hand_owner_play_area: String,
    /// Event limbo / discard for initiator (framework; unused for asset KeepOwner/Take).
    pub initiator_limbo: String,
    pub initiator_discard: String,
    pub control: OtherHandControl,
    /// Printed resource cost of the played card.
    pub printed_resource_cost: i32,
    /// 08016: allow hand-owner to co-pay resources.
    pub share_resource_cost: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OtherHandError {
    Validity(ValidityError),
    PayContrib(PayContribError),
    MissingDeckCard { deck_region: String },
    Commit(crate::intent::CommitError),
}

impl From<ValidityError> for OtherHandError {
    fn from(e: ValidityError) -> Self {
        Self::Validity(e)
    }
}

impl From<PayContribError> for OtherHandError {
    fn from(e: PayContribError) -> Self {
        Self::PayContrib(e)
    }
}

/// Build place rewrite (if any) for the control mode.
pub fn other_hand_place_rewrite(spec: &OtherHandPlaySpec) -> Option<Vec<Intent>> {
    match spec.control {
        OtherHandControl::KeepOwner => None,
        OtherHandControl::TakeInitiator => Some(build_control_place_rewrite(
            spec.subject_id.clone(),
            spec.hand_region.clone(),
            &super::AssetControlPlaceCandidate {
                investigator_id: spec.initiator_investigator_id.clone(),
                play_area: spec.initiator_play_area.clone(),
            },
        )),
    }
}

/// [`PlayResolveSpec`] for other-hand play (hand_region = owner's hand).
pub fn other_hand_resolve_spec(spec: &OtherHandPlaySpec) -> PlayResolveSpec {
    PlayResolveSpec {
        card_type: spec.card_type,
        investigator_id: spec.initiator_investigator_id.clone(),
        hand_region: spec.hand_region.clone(),
        // Default place target = owner play area (KeepOwner). TakeInitiator uses rewrite.
        owner_play_area: spec.hand_owner_play_area.clone(),
        limbo_region: spec.initiator_limbo.clone(),
        discard_region: spec.initiator_discard.clone(),
        asset_effect_rewrite: other_hand_place_rewrite(spec),
    }
}

/// Path + eval context. Copayers when `share_resource_cost`.
pub fn other_hand_path_and_ctx(
    spec: &OtherHandPlaySpec,
    printed_fast: bool,
    resource_contrib: Option<Vec<(String, i32)>>,
) -> (InitiationPath, PathEvalContext) {
    let path = default_play_path(spec.subject_id.clone(), printed_fast);
    let mut ctx = PathEvalContext {
        during_controller_turn: true,
        printed_resource_cost: spec.printed_resource_cost,
        payer_player_id: spec.initiator_player_id.clone(),
        resource_copayers: Vec::new(),
        resource_contrib,
        defs: crate::characteristic::DefinitionTable::default(),
    };
    if spec.share_resource_cost {
        ctx.resource_copayers = vec![spec.hand_owner_player_id.clone()];
    }
    (path, ctx)
}

/// Offer PayContribution PI when shared cost and need > 0 (08016).
pub fn offer_other_hand_pay_contrib(
    snap: &Snapshot,
    spec: &OtherHandPlaySpec,
    path: &InitiationPath,
) -> Result<Option<PayContribChoiceRequest>, OtherHandError> {
    if !spec.share_resource_cost {
        return Ok(None);
    }
    let need = super::fold_effective_resource_cost(
        &snap.data,
        spec.printed_resource_cost,
        path.resource_cost_delta,
    );
    if need <= 0 {
        return Ok(None);
    }
    Ok(Some(offer_pay_contrib_choice(
        &snap.data,
        &spec.initiator_player_id,
        &[spec.hand_owner_player_id.clone()],
        need,
    )?))
}

/// Run other-hand PLAY_CARD: optional pay-contrib confirm → initiation.
///
/// `pay_parts`: `None` = use PI default / sole payer path; `Some` = confirmed legs.
pub fn run_other_hand_play(
    snap: Snapshot,
    spec: &OtherHandPlaySpec,
    printed_fast: bool,
    pay_parts: Option<Vec<(String, i32)>>,
) -> Result<(Snapshot, InitiationReport), OtherHandError> {
    let (path, mut ctx) = other_hand_path_and_ctx(spec, printed_fast, None);
    if spec.share_resource_cost {
        if let Some(req) = offer_other_hand_pay_contrib(&snap, spec, &path)? {
            let legs = resolve_pay_contrib_choice(&snap.data, &req, pay_parts.as_deref())?;
            ctx.resource_contrib = Some(legs);
        }
    } else if let Some(parts) = pay_parts {
        ctx.resource_contrib = Some(parts);
    }
    let resolve = other_hand_resolve_spec(spec);
    Ok(run_initiation(snap, &path, &ctx, &resolve, None)?)
}

/// 05319 aftermath: you and that investigator each draw 1 (top of deck → hand).
/// Thin: caller supplies the two drawn card ids already atop each deck.
pub fn dual_draw_intents(
    initiator_deck: impl Into<String>,
    initiator_hand: impl Into<String>,
    initiator_draw_id: impl Into<String>,
    other_deck: impl Into<String>,
    other_hand: impl Into<String>,
    other_draw_id: impl Into<String>,
) -> Vec<Intent> {
    vec![
        Intent::MoveCard {
            card_id: initiator_draw_id.into(),
            from_region: initiator_deck.into(),
            to_region: initiator_hand.into(),
        },
        Intent::MoveCard {
            card_id: other_draw_id.into(),
            from_region: other_deck.into(),
            to_region: other_hand.into(),
        },
    ]
}

/// Peek top card id of a deck region (first in `card_ids`).
pub fn top_of_deck(snap: &Snapshot, deck_region: &str) -> Result<String, OtherHandError> {
    let region = snap
        .data
        .board
        .regions
        .get(deck_region)
        .ok_or_else(|| OtherHandError::MissingDeckCard {
            deck_region: deck_region.into(),
        })?;
    region
        .card_ids
        .first()
        .cloned()
        .ok_or_else(|| OtherHandError::MissingDeckCard {
            deck_region: deck_region.into(),
        })
}

/// 05319-shaped: other-hand play under initiator control, then both draw 1.
pub fn run_owe_me_inner_play(
    snap: Snapshot,
    spec: &OtherHandPlaySpec,
    printed_fast: bool,
    initiator_deck: &str,
    initiator_hand: &str,
    other_deck: &str,
    other_hand: &str,
) -> Result<(Snapshot, InitiationReport), OtherHandError> {
    debug_assert_eq!(spec.control, OtherHandControl::TakeInitiator);
    let (snap, report) = run_other_hand_play(snap, spec, printed_fast, None)?;
    let a = top_of_deck(&snap, initiator_deck)?;
    let b = top_of_deck(&snap, other_deck)?;
    let draws = dual_draw_intents(
        initiator_deck,
        initiator_hand,
        a,
        other_deck,
        other_hand,
        b,
    );
    let (snap, _) = commit(snap, &draws).map_err(OtherHandError::Commit)?;
    Ok((snap, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Card, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn base_cards() -> BTreeMap<String, Card> {
        let mut cards = BTreeMap::new();
        for (id, owner, ctrl, ty) in [
            ("inv1", "P1", "inv1", CardType::Investigator),
            ("inv2", "P2", "inv2", CardType::Investigator),
            ("item", "P2", "inv2", CardType::Asset),
            ("d1", "P1", "inv1", CardType::Event),
            ("d2", "P2", "inv2", CardType::Event),
        ] {
            cards.insert(
                id.into(),
                Card {
                    id: id.into(),
                    definition_id: id.into(),
                    card_type: ty,
                    owner_id: owner.into(),
                    controller_id: ctrl.into(),
                    face: Face::A,
                    exhausted: false,
                    connections: Vec::new(),
                },
            );
        }
        cards
    }

    fn dual_snap(p1_res: i32, p2_res: i32) -> Snapshot {
        let mut regions = BTreeMap::new();
        regions.insert(
            "hand_inv2".into(),
            Region {
                id: "hand_inv2".into(),
                place: "hand".into(),
                host_card_id: "inv2".into(),
                host_player_id: "P2".into(),
                card_ids: vec!["item".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "hand_inv1".into(),
            Region {
                id: "hand_inv1".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "play_P1".into(),
            Region {
                id: "play_P1".into(),
                place: "play_area".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "play_P2".into(),
            Region {
                id: "play_P2".into(),
                place: "play_area".into(),
                host_player_id: "P2".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "pool_P1".into(),
            Region {
                id: "pool_P1".into(),
                place: "resource_pool".into(),
                host_player_id: "P1".into(),
                token_stacks: BTreeMap::from([("resource".into(), p1_res)]),
                ..Region::default()
            },
        );
        regions.insert(
            "pool_P2".into(),
            Region {
                id: "pool_P2".into(),
                place: "resource_pool".into(),
                host_player_id: "P2".into(),
                token_stacks: BTreeMap::from([("resource".into(), p2_res)]),
                ..Region::default()
            },
        );
        regions.insert(
            "deck_P1".into(),
            Region {
                id: "deck_P1".into(),
                place: "deck".into(),
                host_player_id: "P1".into(),
                card_ids: vec!["d1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "deck_P2".into(),
            Region {
                id: "deck_P2".into(),
                place: "deck".into(),
                host_player_id: "P2".into(),
                card_ids: vec!["d2".into()],
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        seats.insert("inv2".into(), Seat::fresh(3));
        Snapshot {
            data: crate::world::Data {
                board: crate::world::Board {
                    cards: base_cards(),
                    regions,
                },
                seats,
                ..crate::world::Data::default()
            },
            ..Snapshot::default()
        }
    }

    fn bob_item_spec(share: bool, control: OtherHandControl) -> OtherHandPlaySpec {
        OtherHandPlaySpec {
            card_type: CardType::Asset,
            subject_id: "item".into(),
            initiator_investigator_id: "inv1".into(),
            initiator_player_id: "P1".into(),
            initiator_play_area: "play_P1".into(),
            hand_owner_investigator_id: "inv2".into(),
            hand_owner_player_id: "P2".into(),
            hand_region: "hand_inv2".into(),
            hand_owner_play_area: "play_P2".into(),
            initiator_limbo: "limbo_P1".into(),
            initiator_discard: "discard_P1".into(),
            control,
            printed_resource_cost: 3,
            share_resource_cost: share,
        }
    }

    #[test]
    fn anchor_08016_keep_owner_shared_pay_pi() {
        let snap = dual_snap(2, 2);
        let spec = bob_item_spec(true, OtherHandControl::KeepOwner);
        let (path, _) = other_hand_path_and_ctx(&spec, false, None);
        let req = offer_other_hand_pay_contrib(&snap, &spec, &path)
            .unwrap()
            .expect("pay PI");
        assert!(req.requires_prompt);
        // Explicit split.
        let (out, report) = run_other_hand_play(
            snap,
            &spec,
            false,
            Some(vec![("P1".into(), 2), ("P2".into(), 1)]),
        )
        .unwrap();
        assert!(report.resolve_created);
        assert!(out.data.board.regions["play_P2"]
            .card_ids
            .contains(&"item".into()));
        assert_eq!(out.data.board.cards["item"].controller_id, "inv2");
        assert_eq!(
            out.data.board.regions["pool_P1"]
                .token_stacks
                .get("resource")
                .copied()
                .unwrap_or(0),
            0
        );
        assert_eq!(
            out.data.board.regions["pool_P2"]
                .token_stacks
                .get("resource")
                .copied()
                .unwrap_or(0),
            1
        );
        // Action paid by initiator.
        assert_eq!(out.data.seats["inv1"].actions_remaining, 2);
    }

    #[test]
    fn anchor_05319_take_control_and_dual_draw() {
        let snap = dual_snap(5, 0);
        let spec = bob_item_spec(false, OtherHandControl::TakeInitiator);
        let (out, report) = run_owe_me_inner_play(
            snap,
            &spec,
            false,
            "deck_P1",
            "hand_inv1",
            "deck_P2",
            "hand_inv2",
        )
        .unwrap();
        assert!(report.resolve_created);
        assert!(out.data.board.regions["play_P1"]
            .card_ids
            .contains(&"item".into()));
        assert_eq!(out.data.board.cards["item"].controller_id, "inv1");
        assert_eq!(out.data.board.cards["item"].owner_id, "P2");
        assert!(out.data.board.regions["hand_inv1"]
            .card_ids
            .contains(&"d1".into()));
        assert!(out.data.board.regions["hand_inv2"]
            .card_ids
            .contains(&"d2".into()));
    }
}
