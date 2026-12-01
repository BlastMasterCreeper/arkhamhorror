//! Asset enter-play + slot reconcile (43 §3.3).
//!
//! Overflow → PI exact_cover discard choice (interaction only) → one Simultaneous
//! settle: place entering card **and** discard S. Never nest reconcile after enter.

use crate::intent::Intent;
use crate::slot::{
    offer_slot_discard_choice, resolve_slot_discard_choice, validate_discard_selection,
    with_entering, AssignCtx, SlotBoard, SlotDiscardChoiceRequest, SlotOccupier,
    SlotSelectionError,
};
use std::collections::BTreeSet;

/// Owned inputs for asset Resolve with slot reconcile (no live `AssignCtx` borrow).
#[derive(Clone, Debug)]
pub struct AssetSlotResolve {
    /// Occupiers already in play (no entering card yet).
    pub board_before: SlotBoard,
    pub entering: SlotOccupier,
    /// Confirmed discard ids from PI (empty when no overflow).
    pub discard_selection: BTreeSet<String>,
}

/// Place package ⊕ discard MoveCards — single commit = Simultaneous settle.
pub fn pack_enter_with_discards(
    place_intents: Vec<Intent>,
    discard_ids: &BTreeSet<String>,
    from_play: impl Into<String>,
    to_discard: impl Into<String>,
) -> Vec<Intent> {
    let from_play = from_play.into();
    let to_discard = to_discard.into();
    let mut out = place_intents;
    for id in discard_ids {
        out.push(Intent::MoveCard {
            card_id: id.clone(),
            from_region: from_play.clone(),
            to_region: to_discard.clone(),
        });
    }
    out
}

/// Preview board after scheduling entering card (deferred).
pub fn preview_enter_board(slot: &AssetSlotResolve) -> SlotBoard {
    with_entering(&slot.board_before, slot.entering.clone())
}

/// Offer discard PI for an entering asset, or `None` if already assignable.
pub fn offer_asset_slot_discard(
    board_before: &SlotBoard,
    entering: SlotOccupier,
    ctx: &AssignCtx<'_>,
) -> Result<(SlotBoard, Option<SlotDiscardChoiceRequest>), SlotSelectionError> {
    let board = with_entering(board_before, entering);
    let req = offer_slot_discard_choice(&board, ctx)?;
    Ok((board, req))
}

/// Core-validate selection and pack Simultaneous resolve intents.
pub fn asset_slot_resolve_intents(
    place_intents: Vec<Intent>,
    slot: &AssetSlotResolve,
    ctx: &AssignCtx<'_>,
    play_region: &str,
    discard_region: &str,
) -> Result<Vec<Intent>, SlotSelectionError> {
    let board = preview_enter_board(slot);
    validate_discard_selection(&board, ctx, &slot.discard_selection)?;
    Ok(pack_enter_with_discards(
        place_intents,
        &slot.discard_selection,
        play_region,
        discard_region,
    ))
}

/// Headless path: offer → default cover → resolve intents.
pub fn asset_slot_resolve_intents_defaulting(
    place_intents: Vec<Intent>,
    board_before: &SlotBoard,
    entering: SlotOccupier,
    ctx: &AssignCtx<'_>,
    play_region: &str,
    discard_region: &str,
) -> Result<(Vec<Intent>, BTreeSet<String>), SlotSelectionError> {
    let (board, req) = offer_asset_slot_discard(board_before, entering.clone(), ctx)?;
    let selection = match &req {
        None => BTreeSet::new(),
        Some(r) => resolve_slot_discard_choice(&board, ctx, r, None)?,
    };
    let slot = AssetSlotResolve {
        board_before: board_before.clone(),
        entering,
        discard_selection: selection.clone(),
    };
    let intents =
        asset_slot_resolve_intents(place_intents, &slot, ctx, play_region, discard_region)?;
    Ok((intents, selection))
}
