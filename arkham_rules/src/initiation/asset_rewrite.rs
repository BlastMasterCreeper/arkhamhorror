//! Asset play effect rewrite — 08116-shaped control place (43 §3.2).
//!
//! Default PLAY_CARD asset effect = place into **owner's** play area.
//! Card text may rewrite that package. Anchor **08116** Talisman of Protection:
//! "Play … under the control of any investigator at your location."
//!
//! Flow: PI choose investigator at location (interaction only) → build rewrite
//! intents ([`Intent::MoveCard`] + [`Intent::SetController`]) → feed
//! [`PlayResolveSpec::asset_effect_rewrite`]. Not nest; not Would.

use crate::intent::Intent;
use crate::world::{CardType, Snapshot};

/// One legal controller for a control-place rewrite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetControlPlaceCandidate {
    pub investigator_id: String,
    /// That investigator's in-play asset region (play area).
    pub play_area: String,
}

/// PI request: pick who gains control / whose play area receives the asset.
#[derive(Clone, Debug)]
pub struct AssetControlPlaceRequest {
    pub card_id: String,
    pub from_hand: String,
    pub candidates: Vec<AssetControlPlaceCandidate>,
    /// Prefer the acting investigator when present; else 0.
    pub default_index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetControlPlaceError {
    ActorNotAtLocation,
    NoCandidates,
    IndexOutOfRange { index: usize, len: usize },
}

/// Investigators in `roster` who share the actor's location (`Board::location_of`).
///
/// `roster`: `(investigator_id, play_area_region_id)` — caller supplies play-area map.
pub fn candidates_at_actor_location(
    snap: &Snapshot,
    actor_investigator_id: &str,
    roster: &[(&str, &str)],
) -> Result<Vec<AssetControlPlaceCandidate>, AssetControlPlaceError> {
    let Some(actor_loc) = snap.location_of(actor_investigator_id).cloned() else {
        return Err(AssetControlPlaceError::ActorNotAtLocation);
    };
    let mut out = Vec::new();
    for (inv, play) in roster {
        if snap.location_of(inv) == Some(&actor_loc) {
            out.push(AssetControlPlaceCandidate {
                investigator_id: (*inv).to_string(),
                play_area: (*play).to_string(),
            });
        }
    }
    if out.is_empty() {
        return Err(AssetControlPlaceError::NoCandidates);
    }
    Ok(out)
}

/// Offer control-place PI for 08116-shaped rewrite (interaction only — no Data write).
pub fn offer_asset_control_place(
    snap: &Snapshot,
    card_id: impl Into<String>,
    from_hand: impl Into<String>,
    actor_investigator_id: &str,
    roster: &[(&str, &str)],
) -> Result<AssetControlPlaceRequest, AssetControlPlaceError> {
    let candidates = candidates_at_actor_location(snap, actor_investigator_id, roster)?;
    let default_index = candidates
        .iter()
        .position(|c| c.investigator_id == actor_investigator_id)
        .unwrap_or(0);
    Ok(AssetControlPlaceRequest {
        card_id: card_id.into(),
        from_hand: from_hand.into(),
        candidates,
        default_index,
    })
}

/// Build the Resolve rewrite package: place into chosen play area + set controller.
///
/// Design 43 §3.2: effect is described as **region place**; `SetController` keeps
/// `Card.controller_id` aligned with "under the control of …".
pub fn build_control_place_rewrite(
    card_id: impl Into<String>,
    from_hand: impl Into<String>,
    chosen: &AssetControlPlaceCandidate,
) -> Vec<Intent> {
    let card_id = card_id.into();
    vec![
        Intent::MoveCard {
            card_id: card_id.clone(),
            from_region: from_hand.into(),
            to_region: chosen.play_area.clone(),
        },
        Intent::SetController {
            card_id,
            controller_id: chosen.investigator_id.clone(),
        },
    ]
}

/// Confirm PI index → rewrite intents for [`PlayResolveSpec::asset_effect_rewrite`].
pub fn resolve_asset_control_place(
    request: &AssetControlPlaceRequest,
    index: usize,
) -> Result<Vec<Intent>, AssetControlPlaceError> {
    let chosen = request.candidates.get(index).ok_or(
        AssetControlPlaceError::IndexOutOfRange {
            index,
            len: request.candidates.len(),
        },
    )?;
    Ok(build_control_place_rewrite(
        request.card_id.clone(),
        request.from_hand.clone(),
        chosen,
    ))
}

/// Headless: use [`AssetControlPlaceRequest::default_index`].
pub fn default_asset_control_place(
    request: &AssetControlPlaceRequest,
) -> Result<Vec<Intent>, AssetControlPlaceError> {
    resolve_asset_control_place(request, request.default_index)
}

/// Destination play-area region of a place package (first MoveCard), else `fallback`.
pub fn place_destination_region<'a>(place: &'a [Intent], fallback: &'a str) -> &'a str {
    for intent in place {
        if let Intent::MoveCard { to_region, .. } = intent {
            return to_region.as_str();
        }
    }
    fallback
}

/// Whether this card type uses control-place rewrite helpers (asset only).
pub fn supports_control_place_rewrite(card_type: CardType) -> bool {
    card_type == CardType::Asset
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::initiation::{
        check_initiation_validity, default_play_path, run_initiation, PathEvalContext,
        PlayResolveSpec,
    };
    use crate::world::{Card, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn eval_ctx() -> PathEvalContext {
        PathEvalContext {
            during_controller_turn: true,
            printed_resource_cost: 2,
            payer_player_id: "P1".into(),
            resource_copayers: Vec::new(),
            resource_contrib: None,
            defs: crate::characteristic::DefinitionTable::default(),
        }
    }

    /// Two investigators at L; 08116 in inv1 hand.
    fn talisman_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        for (id, owner, ctrl) in [
            ("inv1", "P1", "inv1"),
            ("inv2", "P2", "inv2"),
            ("L", "", ""),
            ("08116", "P1", "inv1"),
        ] {
            cards.insert(
                id.into(),
                Card {
                    id: id.into(),
                    definition_id: id.into(),
                    card_type: if id == "08116" {
                        CardType::Asset
                    } else if id == "L" {
                        CardType::Location
                    } else {
                        CardType::Investigator
                    },
                    owner_id: owner.into(),
                    controller_id: ctrl.into(),
                    face: Face::A,
                    exhausted: false,
                    connections: Vec::new(),
                },
            );
        }
        let mut regions = BTreeMap::new();
        regions.insert(
            "on_L".into(),
            Region {
                id: "on_L".into(),
                place: "on".into(),
                host_card_id: "L".into(),
                card_ids: vec!["inv1".into(), "inv2".into()],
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
                card_ids: vec!["08116".into()],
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
                token_stacks: BTreeMap::from([("resource".into(), 5)]),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        seats.insert("inv2".into(), Seat::fresh(3));
        Snapshot {
            data: crate::world::Data {
                board: crate::world::Board { cards, regions },
                seats,
                ..crate::world::Data::default()
            },
            ..Snapshot::default()
        }
    }

    fn resolve_with_rewrite(rewrite: Vec<Intent>) -> PlayResolveSpec {
        PlayResolveSpec {
            card_type: CardType::Asset,
            investigator_id: "inv1".into(),
            hand_region: "hand_inv1".into(),
            owner_play_area: "play_P1".into(),
            limbo_region: "limbo_P1".into(),
            discard_region: "discard_P1".into(),
            asset_effect_rewrite: Some(rewrite),
        }
    }

    #[test]
    fn anchor_08116_offer_lists_investigators_at_location() {
        let mut snap = talisman_snap();
        let roster = [("inv1", "play_P1"), ("inv2", "play_P2")];
        let req = offer_asset_control_place(&snap, "08116", "hand_inv1", "inv1", &roster).unwrap();
        assert_eq!(req.candidates.len(), 2);
        assert_eq!(req.default_index, 0);
        assert_eq!(req.candidates[0].investigator_id, "inv1");
        assert_eq!(req.candidates[1].investigator_id, "inv2");
    }

    #[test]
    fn anchor_08116_rewrite_places_under_other_controller() {
        let mut snap = talisman_snap();
        let roster = [("inv1", "play_P1"), ("inv2", "play_P2")];
        let req = offer_asset_control_place(&snap, "08116", "hand_inv1", "inv1", &roster).unwrap();
        // Choose inv2 (index 1) — "any investigator at your location".
        let rewrite = resolve_asset_control_place(&req, 1).unwrap();
        let resolve = resolve_with_rewrite(rewrite);
        let path = default_play_path("08116", true); // Fast
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(), &resolve, None).unwrap();
        assert!(report.resolve_created);
        assert!(out.data.board.regions["play_P2"]
            .card_ids
            .contains(&"08116".into()));
        assert!(!out.data.board.regions["play_P1"]
            .card_ids
            .contains(&"08116".into()));
        assert_eq!(out.data.board.cards["08116"].controller_id, "inv2");
        // Owner unchanged (physical ownership).
        assert_eq!(out.data.board.cards["08116"].owner_id, "P1");
    }

    #[test]
    fn anchor_08116_default_keeps_self_control() {
        let mut snap = talisman_snap();
        let roster = [("inv1", "play_P1"), ("inv2", "play_P2")];
        let req = offer_asset_control_place(&snap, "08116", "hand_inv1", "inv1", &roster).unwrap();
        let rewrite = default_asset_control_place(&req).unwrap();
        let resolve = resolve_with_rewrite(rewrite);
        let path = default_play_path("08116", true);
        let (out, _) = run_initiation(snap, &path, &eval_ctx(), &resolve, None).unwrap();
        assert!(out.data.board.regions["play_P1"]
            .card_ids
            .contains(&"08116".into()));
        assert_eq!(out.data.board.cards["08116"].controller_id, "inv1");
    }

    #[test]
    fn rewrite_still_created_for_validity() {
        let mut snap = talisman_snap();
        let roster = [("inv1", "play_P1"), ("inv2", "play_P2")];
        let req = offer_asset_control_place(&snap, "08116", "hand_inv1", "inv1", &roster).unwrap();
        let rewrite = resolve_asset_control_place(&req, 1).unwrap();
        let resolve = resolve_with_rewrite(rewrite);
        let path = default_play_path("08116", true);
        check_initiation_validity(&mut snap, &path, &eval_ctx(), &resolve).unwrap();
    }

    #[test]
    fn place_destination_reads_move_target() {
        let intents = build_control_place_rewrite(
            "c",
            "hand",
            &AssetControlPlaceCandidate {
                investigator_id: "inv2".into(),
                play_area: "play_P2".into(),
            },
        );
        assert_eq!(place_destination_region(&intents, "play_P1"), "play_P2");
        assert_eq!(place_destination_region(&[], "play_P1"), "play_P1");
    }
}
