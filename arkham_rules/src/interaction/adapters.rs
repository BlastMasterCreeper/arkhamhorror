//! Domain adapters bridging existing rules-kernel PI structures to the unified
//! 5-kind [`InteractionRequest`] / [`InteractionAnswer`] contract.
//!
//! Covers:
//! - [`InitiationCandidate`] / [`InitiationPool`] -> `PlayerWindow`
//! - [`ResponseSpec`] / [`ResponsePool`] -> `ResponseWindow`
//! - [`AmountPlan`] (with optional damage/horror remaining caps) -> `AssignAmounts`
//! - [`PayContribChoiceRequest`] -> `AssignAmounts`
//! - [`PathChoiceRequest`] -> `PickOption`
//! - [`AssetControlPlaceRequest`] -> `PickEntities`
//! - [`SlotDiscardChoiceRequest`] -> `PickEntities` + core [`validate_discard_selection`] re-check
//! - General entity-id sets (`prey_who`, `tie_break`, FP IR `select`) -> `PickEntities`

use std::collections::BTreeSet;

use crate::amount::AmountPlan;
use crate::characteristic::DefinitionTable;
use crate::damage::{card_assign_remaining, Affliction};
use crate::initiation::{AssetControlPlaceRequest, PathChoiceRequest, PayContribChoiceRequest};
use crate::initiation_pool::{InitiationCandidate, InitiationOfferKind, InitiationPool};
use crate::interaction::{
    AssignTargetDto, EntityCandidateDto, InteractionAnswer, InteractionAnswerPayload,
    InteractionError, InteractionPayload, InteractionRequest, OptionChoiceDto, QuantitySpec,
    WindowEntryDto,
};
use crate::response::{ResponseAbilityKind, ResponsePool, ResponseSpec};
use crate::slot::{
    validate_discard_selection, AssignCtx, SlotBoard, SlotDiscardChoiceRequest, SlotSelectionError,
};
use crate::world::{CardType, Snapshot};

fn entity_dto_from_snapshot(snap: &Snapshot, entity_id: &str) -> EntityCandidateDto {
    let definition_id = snap
        .data
        .board
        .cards
        .get(entity_id)
        .map(|c| c.definition_id.clone())
        .unwrap_or_default();
    let zone = snap
        .data
        .board
        .regions
        .values()
        .find(|r| r.card_ids.iter().any(|cid| cid == entity_id))
        .map(|r| r.place.clone())
        .unwrap_or_default();
    let label = if definition_id.is_empty() {
        entity_id.to_string()
    } else {
        format!("{definition_id} ({entity_id})")
    };
    EntityCandidateDto {
        entity_id: entity_id.to_string(),
        definition_id,
        label,
        zone,
    }
}

/// Build a generic `PickEntities` request from entity ids, enriching metadata from `Snapshot`.
///
/// Used by `prey_who`, `tie_break`, `target_entity`, `discard_select`, `commit_cards`, and FP IR `select`.
#[allow(clippy::too_many_arguments)]
pub fn from_entity_ids(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    prompt: impl Into<String>,
    bind_key: impl Into<String>,
    snap: &Snapshot,
    entity_ids: &[String],
    quantity: QuantitySpec,
    optional: bool,
    ordered: bool,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let candidates = entity_ids
        .iter()
        .map(|id| entity_dto_from_snapshot(snap, id))
        .collect();
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: prompt.into(),
        bind_key: bind_key.into(),
        deadline_ms,
        always_prompt: false,
        payload: InteractionPayload::PickEntities {
            candidates,
            quantity,
            optional,
            ordered,
            default_entity_ids: Vec::new(),
            pin_default_on_auto: false,
        },
    }
}

// ============================================================================
// 1. PlayerWindow (InitiationCandidate / InitiationPool)
// ============================================================================

/// Convert collected PlayerWindow [`InitiationCandidate`]s into a `PlayerWindow` request.
#[allow(clippy::too_many_arguments)]
pub fn from_initiation_candidates(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    window_id: impl Into<String>,
    window_kind: impl Into<String>,
    candidates: &[InitiationCandidate],
    can_pass: bool,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let entries = candidates
        .iter()
        .map(|c| {
            let kind = match c.kind {
                InitiationOfferKind::FastPlay => "play",
                InitiationOfferKind::FreeTriggered => "free",
            };
            let enabled = c.enabled && c.limit_remaining != 0;
            let disabled_reason = if !c.enabled {
                "disabled".into()
            } else if c.limit_remaining == 0 {
                "limit_reached".into()
            } else {
                String::new()
            };
            WindowEntryDto {
                entry_id: c.id.clone(),
                card_id: if c.subject_id.is_empty() {
                    c.source_id.clone()
                } else {
                    c.subject_id.clone()
                },
                ability_id: c.path_or_ability_id.clone(),
                kind: kind.into(),
                label: c.path_or_ability_id.clone(),
                action_cost: 0,
                resource_cost: 0,
                enabled,
                disabled_reason,
            }
        })
        .collect();
    let window_id = window_id.into();
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: format!("player_window:{window_id}"),
        bind_key: String::new(),
        deadline_ms,
        always_prompt: false,
        payload: InteractionPayload::PlayerWindow {
            window_id,
            window_kind: window_kind.into(),
            entries,
            can_pass,
        },
    }
}

/// Convert sticky [`InitiationPool`] members into a Lead contention / release `PlayerWindow` request.
pub fn from_initiation_pool(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    window_id: impl Into<String>,
    pool: &InitiationPool,
    can_pass: bool,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let entries = pool
        .entries()
        .iter()
        .map(|e| WindowEntryDto {
            entry_id: e.id.clone(),
            card_id: String::new(),
            ability_id: e.id.clone(),
            kind: "free".into(),
            label: if e.repeat_count > 1 {
                format!("{} (x{})", e.id, e.repeat_count)
            } else {
                e.id.clone()
            },
            action_cost: 0,
            resource_cost: 0,
            enabled: true,
            disabled_reason: String::new(),
        })
        .collect();
    let window_id = window_id.into();
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: format!("initiation_pool:{window_id}"),
        bind_key: String::new(),
        deadline_ms,
        always_prompt: false,
        payload: InteractionPayload::PlayerWindow {
            window_id,
            window_kind: "initiation_pool".into(),
            entries,
            can_pass,
        },
    }
}

pub fn decode_player_window_choice(
    answer: &InteractionAnswer,
) -> Result<Option<String>, InteractionError> {
    match &answer.payload {
        InteractionAnswerPayload::PlayerWindowChoice { entry_id } => Ok(entry_id.clone()),
        other => Err(InteractionError::KindMismatch {
            expected: "player_window_choice".into(),
            got: format!("{other:?}"),
        }),
    }
}

// ============================================================================
// 2. ResponseWindow (ResponseSpec / ResponsePool)
// ============================================================================

/// Convert collected timing-window [`ResponseSpec`]s into a `ResponseWindow` request.
#[allow(clippy::too_many_arguments)]
pub fn from_response_candidates(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    window_id: impl Into<String>,
    timing_label: impl Into<String>,
    specs: &[ResponseSpec],
    can_pass: bool,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let entries = specs
        .iter()
        .map(|s| {
            let kind = match s.kind {
                ResponseAbilityKind::Forced => "forced",
                ResponseAbilityKind::Reaction => "reaction",
                ResponseAbilityKind::FreeTriggered => "free",
            };
            let enabled = s.enabled && s.limit_remaining != 0;
            let disabled_reason = if !s.enabled {
                "disabled".into()
            } else if s.limit_remaining == 0 {
                "limit_reached".into()
            } else {
                String::new()
            };
            WindowEntryDto {
                entry_id: s.id.clone(),
                card_id: s.source_id.clone(),
                ability_id: s.ability_id.clone(),
                kind: kind.into(),
                label: s.ability_id.clone(),
                action_cost: 0,
                resource_cost: 0,
                enabled,
                disabled_reason,
            }
        })
        .collect();
    let timing_label = timing_label.into();
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: format!("response_window:{timing_label}"),
        bind_key: String::new(),
        deadline_ms,
        always_prompt: false,
        payload: InteractionPayload::ResponseWindow {
            window_id: window_id.into(),
            timing_label,
            entries,
            can_pass,
        },
    }
}

/// Convert sticky [`ResponsePool`] members into a Lead release `ResponseWindow` request.
pub fn from_response_pool(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    window_id: impl Into<String>,
    timing_label: impl Into<String>,
    pool: &ResponsePool,
    can_pass: bool,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let entries = pool
        .members()
        .iter()
        .map(|id| WindowEntryDto {
            entry_id: id.clone(),
            card_id: String::new(),
            ability_id: id.clone(),
            kind: "reaction".into(),
            label: id.clone(),
            action_cost: 0,
            resource_cost: 0,
            enabled: true,
            disabled_reason: String::new(),
        })
        .collect();
    let timing_label = timing_label.into();
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: format!("response_pool:{timing_label}"),
        bind_key: String::new(),
        deadline_ms,
        always_prompt: false,
        payload: InteractionPayload::ResponseWindow {
            window_id: window_id.into(),
            timing_label,
            entries,
            can_pass,
        },
    }
}

pub fn decode_response_window_choice(
    answer: &InteractionAnswer,
) -> Result<Option<String>, InteractionError> {
    match &answer.payload {
        InteractionAnswerPayload::ResponseWindowChoice { entry_id } => Ok(entry_id.clone()),
        other => Err(InteractionError::KindMismatch {
            expected: "response_window_choice".into(),
            got: format!("{other:?}"),
        }),
    }
}

// ============================================================================
// 3. AssignAmounts (AmountPlan & PayContribChoiceRequest)
// ============================================================================

/// Convert an [`AmountPlan`] (attack damage / discover / damage-or-horror deal) into `AssignAmounts`.
///
/// - When `plan.direct == true`, pins targets strictly to `plan.primary_subject_id`.
/// - Always places `plan.primary_subject_id` first so timeout/auto defaults put full amount on primary.
/// - When `defs` + `affliction` are supplied, populates per-asset remaining soak `max_amount`
///   via [`card_assign_remaining`] while keeping investigators uncapped.
#[allow(clippy::too_many_arguments)]
pub fn from_amount_plan(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    prompt: impl Into<String>,
    bind_key: impl Into<String>,
    plan: &AmountPlan,
    snap: &Snapshot,
    defs: Option<&DefinitionTable>,
    affliction: Option<Affliction>,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let mut ordered_ids: Vec<String> = Vec::new();
    if plan.direct {
        if !plan.primary_subject_id.is_empty() {
            ordered_ids.push(plan.primary_subject_id.clone());
        }
    } else {
        if !plan.primary_subject_id.is_empty()
            && (plan.candidate_ids.is_empty()
                || plan
                    .candidate_ids
                    .iter()
                    .any(|id| id == &plan.primary_subject_id))
        {
            ordered_ids.push(plan.primary_subject_id.clone());
        }
        for cid in &plan.candidate_ids {
            if !ordered_ids.iter().any(|x| x == cid) {
                ordered_ids.push(cid.clone());
            }
        }
    }

    let targets = ordered_ids
        .into_iter()
        .map(|tid| {
            let max_amount = match (defs, affliction) {
                (Some(d), Some(aff)) => {
                    let is_inv = snap
                        .data
                        .board
                        .cards
                        .get(&tid)
                        .map_or(false, |c| c.card_type == CardType::Investigator);
                    if is_inv {
                        None
                    } else {
                        Some(card_assign_remaining(snap, d, &tid, aff).max(0) as u32)
                    }
                }
                _ => None,
            };
            let label = snap
                .data
                .board
                .cards
                .get(&tid)
                .map(|c| {
                    if c.definition_id.is_empty() {
                        tid.clone()
                    } else {
                        format!("{} ({tid})", c.definition_id)
                    }
                })
                .unwrap_or_else(|| tid.clone());
            AssignTargetDto {
                target_id: tid,
                label,
                min_amount: 0,
                max_amount,
            }
        })
        .collect();

    let resource_kind = match affliction {
        Some(Affliction::Damage) => "damage".into(),
        Some(Affliction::Horror) => "horror".into(),
        None => plan.kind.token_type().into(),
    };
    let amount_u32 = plan.amount.max(0) as u32;
    let quantity = if amount_u32 == 0 {
        QuantitySpec::range(0, Some(0))
    } else {
        QuantitySpec::exact(amount_u32)
    };

    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: prompt.into(),
        bind_key: bind_key.into(),
        deadline_ms,
        always_prompt: false,
        payload: InteractionPayload::AssignAmounts {
            resource_kind,
            targets,
            quantity,
            optional: false,
            group_totals: std::collections::BTreeMap::new(),
        },
    }
}

/// Decode `AssignedAmounts` answer into `Vec<(String, i32)>` ready for `amount::assign` or `confirm_pay_contrib_choice`.
pub fn decode_amount_allocations(
    answer: &InteractionAnswer,
) -> Result<Vec<(String, i32)>, InteractionError> {
    match &answer.payload {
        InteractionAnswerPayload::AssignedAmounts { allocations } => Ok(allocations
            .iter()
            .filter(|(_, &v)| v > 0)
            .map(|(k, &v)| (k.clone(), v as i32))
            .collect()),
        other => Err(InteractionError::KindMismatch {
            expected: "assigned_amounts".into(),
            got: format!("{other:?}"),
        }),
    }
}

/// Convert a shared-resource [`PayContribChoiceRequest`] (08016 Bob Jenkins class) into `AssignAmounts`.
///
/// Target order preserves `req.roster` (primary payer first), so `auto_answer` automatically
/// produces the exact greedy default of `default_resource_contrib` under every `AutoChoiceMode`.
pub fn from_pay_contrib_request(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    req: &PayContribChoiceRequest,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let targets = req
        .pool_have
        .iter()
        .map(|(pid, have)| AssignTargetDto {
            target_id: pid.clone(),
            label: pid.clone(),
            min_amount: 0,
            max_amount: Some((*have).max(0) as u32),
        })
        .collect();
    let need_u32 = req.need.max(0) as u32;
    let quantity = if need_u32 == 0 {
        QuantitySpec::range(0, Some(0))
    } else {
        QuantitySpec::exact(need_u32)
    };
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: "pay_contrib".into(),
        bind_key: "pay_contrib".into(),
        deadline_ms,
        always_prompt: false,
        payload: InteractionPayload::AssignAmounts {
            resource_kind: "resource".into(),
            targets,
            quantity,
            optional: false,
            group_totals: std::collections::BTreeMap::new(),
        },
    }
}

pub fn decode_pay_contrib_allocations(
    answer: &InteractionAnswer,
) -> Result<Vec<(String, i32)>, InteractionError> {
    decode_amount_allocations(answer)
}

// ============================================================================
// 4. PickOption (PathChoiceRequest)
// ============================================================================

/// Convert an initiation [`PathChoiceRequest`] (Chuck 09072 / alternate play paths) into `PickOption`.
///
/// Preserves `requires_prompt` via `always_prompt: req.requires_prompt` so sole ability-backed paths still prompt under `Ask`.
pub fn from_path_choice_request(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    req: &PathChoiceRequest,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let options = req
        .items
        .iter()
        .map(|item| OptionChoiceDto {
            option_id: item.path.id.clone(),
            label: item.prompt_key.clone(),
            enabled: true,
        })
        .collect();
    let default_option_id = req
        .items
        .get(req.default_index)
        .map(|i| i.path.id.clone())
        .unwrap_or_default();
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: format!("path_choice:{}", req.subject_id),
        bind_key: "path_choice".into(),
        deadline_ms,
        always_prompt: req.requires_prompt,
        payload: InteractionPayload::PickOption {
            options,
            optional: false,
            default_option_id,
        },
    }
}

/// Map a `PickedOption` answer back to its index in [`PathChoiceRequest::items`].
pub fn decode_path_choice_index(
    req: &PathChoiceRequest,
    answer: &InteractionAnswer,
) -> Result<usize, InteractionError> {
    match &answer.payload {
        InteractionAnswerPayload::PickedOption { option_id: Some(id) } => req
            .items
            .iter()
            .position(|item| item.path.id == *id)
            .ok_or_else(|| InteractionError::UnknownCandidate(id.clone())),
        InteractionAnswerPayload::PickedOption { option_id: None } => {
            Err(InteractionError::OptionalNotAllowed)
        }
        other => Err(InteractionError::KindMismatch {
            expected: "picked_option".into(),
            got: format!("{other:?}"),
        }),
    }
}

// ============================================================================
// 5. PickEntities (AssetControlPlaceRequest & SlotDiscardChoiceRequest)
// ============================================================================

/// Convert a control-place rewrite [`AssetControlPlaceRequest`] (08116) into `PickEntities`.
pub fn from_asset_control_place_request(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    req: &AssetControlPlaceRequest,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let candidates = req
        .candidates
        .iter()
        .map(|c| EntityCandidateDto {
            entity_id: c.investigator_id.clone(),
            definition_id: String::new(),
            label: c.investigator_id.clone(),
            zone: c.play_area.clone(),
        })
        .collect();
    let default_entity_ids = req
        .candidates
        .get(req.default_index)
        .map(|c| vec![c.investigator_id.clone()])
        .unwrap_or_default();
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: format!("control_place:{}", req.card_id),
        bind_key: "control_place".into(),
        deadline_ms,
        always_prompt: false,
        payload: InteractionPayload::PickEntities {
            candidates,
            quantity: QuantitySpec::exact(1),
            optional: false,
            ordered: false,
            default_entity_ids,
            pin_default_on_auto: false,
        },
    }
}

pub fn decode_asset_control_place_index(
    req: &AssetControlPlaceRequest,
    answer: &InteractionAnswer,
) -> Result<usize, InteractionError> {
    match &answer.payload {
        InteractionAnswerPayload::PickedEntities { entity_ids } => {
            let Some(first) = entity_ids.first() else {
                return Err(InteractionError::CountOutOfBounds {
                    min: 1,
                    max: Some(1),
                    got: 0,
                });
            };
            if entity_ids.len() != 1 {
                return Err(InteractionError::CountOutOfBounds {
                    min: 1,
                    max: Some(1),
                    got: entity_ids.len() as u32,
                });
            }
            req.candidates
                .iter()
                .position(|c| c.investigator_id == *first)
                .ok_or_else(|| InteractionError::UnknownCandidate(first.clone()))
        }
        other => Err(InteractionError::KindMismatch {
            expected: "picked_entities".into(),
            got: format!("{other:?}"),
        }),
    }
}

/// Convert a slot-overflow [`SlotDiscardChoiceRequest`] into `PickEntities`.
///
/// Sets `always_prompt: req.requires_prompt` and `pin_default_on_auto: true` with
/// `default_entity_ids = req.default_selection` (`first_exact_cover`) so automated
/// resolution ALWAYS yields a legal exact cover. Player submissions MUST still pass
/// [`validate_slot_discard_answer`] (core predicate re-check).
pub fn from_slot_discard_request(
    interaction_id: impl Into<String>,
    decider_id: impl Into<String>,
    snap: &Snapshot,
    req: &SlotDiscardChoiceRequest,
    deadline_ms: Option<u32>,
) -> InteractionRequest {
    let candidates: Vec<EntityCandidateDto> = req
        .pool
        .iter()
        .map(|id| entity_dto_from_snapshot(snap, id))
        .collect();
    let default_entity_ids: Vec<String> = req.default_selection.iter().cloned().collect();
    let quantity = if req.min_cover_size == req.max_cover_size {
        QuantitySpec::exact(req.min_cover_size.max(1) as u32)
    } else {
        QuantitySpec::range(
            req.min_cover_size.max(1) as u32,
            Some(req.max_cover_size.max(1) as u32),
        )
    };
    InteractionRequest {
        interaction_id: interaction_id.into(),
        decider_id: decider_id.into(),
        prompt: "slot_exact_cover".into(),
        bind_key: "slot_discard".into(),
        deadline_ms,
        always_prompt: req.requires_prompt,
        payload: InteractionPayload::PickEntities {
            candidates,
            quantity,
            optional: false,
            ordered: false,
            default_entity_ids,
            pin_default_on_auto: true,
        },
    }
}

/// Re-validate a `PickedEntities` answer against the core slot exact-cover predicate
/// (`docs/design/pi-catalog.md`: gate confirmation never bypasses kernel exact_cover).
pub fn validate_slot_discard_answer(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
    answer: &InteractionAnswer,
) -> Result<BTreeSet<String>, SlotSelectionError> {
    let InteractionAnswerPayload::PickedEntities { entity_ids } = &answer.payload else {
        return Err(SlotSelectionError::NotExactCover);
    };
    let set: BTreeSet<String> = entity_ids.iter().cloned().collect();
    validate_discard_selection(board, ctx, &set)?;
    Ok(set)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amount::{assign, build_plan, AmountEffectShape, AmountPlanKind};
    use crate::characteristic::{DefinitionTable, PrintedProfile};
    use crate::choice::AutoChoiceMode;
    use crate::damage::assign_candidates;
    use crate::host::{InteractionStepDto, RulesSession};
    use crate::initiation::{
        chuck_grants, confirm_path_choice, confirm_pay_contrib_choice, offer_asset_control_place,
        offer_path_choice, offer_pay_contrib_choice, offer_play_paths, resolve_asset_control_place,
        PathEvalContext, PlayResolveSpec,
    };
    use crate::interaction::{auto_answer, preflight_request, validate_answer, PreflightOutcome};
    use crate::seq::TimingSlot;
    use crate::slot::{offer_slot_discard_choice, with_entering, SlotKind, SlotOccupier};
    use crate::world::{Board, Card, Data, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn damage_snap() -> (Snapshot, DefinitionTable) {
        let mut cards = BTreeMap::new();
        cards.insert(
            "I1".into(),
            Card {
                id: "I1".into(),
                definition_id: "01501".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "I1".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "dog".into(),
            Card {
                id: "dog".into(),
                definition_id: "01521".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "I1".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "play_I1".into(),
            Region {
                id: "play_I1".into(),
                host_card_id: "I1".into(),
                place: "play_area".into(),
                card_ids: vec!["dog".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "tok_I1".into(),
            Region {
                id: "tok_I1".into(),
                host_card_id: "I1".into(),
                place: "tokens".into(),
                ..Region::default()
            },
        );
        let mut dog_toks = BTreeMap::new();
        dog_toks.insert("damage".into(), 1);
        regions.insert(
            "tok_dog".into(),
            Region {
                id: "tok_dog".into(),
                host_card_id: "dog".into(),
                place: "tokens".into(),
                token_stacks: dog_toks,
                ..Region::default()
            },
        );
        let mut defs = DefinitionTable::default();
        defs.insert(
            "01521",
            PrintedProfile {
                health: 3,
                sanity: 1,
                ..PrintedProfile::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("I1".into(), Seat::fresh(3));
        let snap = Snapshot {
            data: Data {
                board: Board { cards, regions },
                seats,
                ..Data::default()
            },
            gen: 1,
            ..Snapshot::default()
        };
        (snap, defs)
    }

    #[test]
    fn adapter_amount_plan_damage_respects_remaining_soak_and_direct_pin() {
        let (snap, defs) = damage_snap();
        // Guard Dog has 3 health - 1 damage = 2 remaining soak; I1 is uncapped.
        let cands = assign_candidates(&snap, &defs, "I1", Affliction::Damage);
        let mut plan = build_plan(
            AmountPlanKind::AttackDamage,
            AmountEffectShape::Assign,
            3,
            "I1",
            cands,
        );
        let req = from_amount_plan(
            "pi_dmg_1",
            "I1",
            "assign_damage",
            "dmg",
            &plan,
            &snap,
            Some(&defs),
            Some(Affliction::Damage),
            None,
        );
        assert!(matches!(
            preflight_request(&req).unwrap(),
            PreflightOutcome::NeedPlayer { .. }
        ));

        // Submitting 3 onto dog fails because remaining soak is 2
        let mut over = BTreeMap::new();
        over.insert("dog".into(), 3);
        let bad_ans = InteractionAnswer {
            interaction_id: "pi_dmg_1".into(),
            payload: InteractionAnswerPayload::AssignedAmounts { allocations: over },
        };
        assert!(validate_answer(&req, &bad_ans).is_err());

        // Submitting 2 onto dog + 1 onto I1 passes AND cleanly feeds amount::assign
        let mut ok_alloc = BTreeMap::new();
        ok_alloc.insert("dog".into(), 2);
        ok_alloc.insert("I1".into(), 1);
        let ok_ans = InteractionAnswer {
            interaction_id: "pi_dmg_1".into(),
            payload: InteractionAnswerPayload::AssignedAmounts {
                allocations: ok_alloc,
            },
        };
        assert!(validate_answer(&req, &ok_ans).is_ok());
        let parts = decode_amount_allocations(&ok_ans).unwrap();
        assign(&mut plan, &parts).unwrap();
        assert_eq!(plan.legs.len(), 2);

        // Auto-answer defaults to full damage onto primary I1 even under Random
        let auto = auto_answer(&req, AutoChoiceMode::Random, 123).unwrap();
        assert_eq!(decode_amount_allocations(&auto).unwrap(), vec![("I1".into(), 3)]);

        // Direct damage pins to I1 alone and auto-confirms without prompting
        plan.direct = true;
        let direct_req = from_amount_plan(
            "pi_dmg_direct",
            "I1",
            "direct_damage",
            "dmg",
            &plan,
            &snap,
            Some(&defs),
            Some(Affliction::Damage),
            None,
        );
        match preflight_request(&direct_req).unwrap() {
            PreflightOutcome::AutoConfirmed { answer } => {
                assert_eq!(
                    decode_amount_allocations(&answer).unwrap(),
                    vec![("I1".into(), 3)]
                );
            }
            other => panic!("expected AutoConfirmed for direct single target, got {other:?}"),
        }
    }

    #[test]
    fn adapter_pay_contrib_bridges_shared_resources_and_greedy_default() {
        let mut regions = BTreeMap::new();
        let mut p1_toks = BTreeMap::new();
        p1_toks.insert("resource".into(), 2);
        regions.insert(
            "res_P1".into(),
            Region {
                id: "res_P1".into(),
                host_player_id: "P1".into(),
                place: "resource_pool".into(),
                token_stacks: p1_toks,
                ..Region::default()
            },
        );
        let mut p2_toks = BTreeMap::new();
        p2_toks.insert("resource".into(), 3);
        regions.insert(
            "res_P2".into(),
            Region {
                id: "res_P2".into(),
                host_player_id: "P2".into(),
                place: "resource_pool".into(),
                token_stacks: p2_toks,
                ..Region::default()
            },
        );
        let data = Data {
            board: Board {
                regions,
                ..Board::default()
            },
            ..Data::default()
        };
        let pc_req = offer_pay_contrib_choice(&data, "P1", &["P2".into()], 4).unwrap();
        let req = from_pay_contrib_request("pi_pay", "P1", &pc_req, None);
        assert!(matches!(
            preflight_request(&req).unwrap(),
            PreflightOutcome::NeedPlayer { .. }
        ));

        // Greedy default under auto_answer matches default_resource_contrib: P1=2, P2=2
        let auto = auto_answer(&req, AutoChoiceMode::Random, 9).unwrap();
        let legs = decode_pay_contrib_allocations(&auto).unwrap();
        let confirmed = confirm_pay_contrib_choice(&data, &pc_req, &legs).unwrap();
        assert_eq!(confirmed, vec![("P1".into(), 2), ("P2".into(), 2)]);
    }

    #[test]
    fn adapter_slot_discard_preserves_always_prompt_and_exact_cover_validation() {
        let snap = Snapshot::default();
        let defs = DefinitionTable::default();
        let ctx = AssignCtx {
            data: &snap.data,
            defs: &defs,
            blanks: None,
        };
        // 2 base hand seats already filled by A (1h) + B (1h), PLUS unrelated Ally D!
        // Entering C (2h) requires discarding BOTH A and B — D MUST be excluded from pool!
        let mut board = SlotBoard::with_base_seats();
        board.occupiers.push(SlotOccupier {
            card_id: "A".into(),
            need: vec![SlotKind::Hand],
            can_leave: true,
            grants: vec![],
        });
        board.occupiers.push(SlotOccupier {
            card_id: "B".into(),
            need: vec![SlotKind::Hand],
            can_leave: true,
            grants: vec![],
        });
        board.occupiers.push(SlotOccupier {
            card_id: "D".into(),
            need: vec![SlotKind::Ally],
            can_leave: true,
            grants: vec![],
        });
        let overflow_board = with_entering(
            &board,
            SlotOccupier {
                card_id: "C".into(),
                need: vec![SlotKind::Hand, SlotKind::Hand],
                can_leave: true,
                grants: vec![],
            },
        );
        let slot_req = offer_slot_discard_choice(&overflow_board, &ctx)
            .unwrap()
            .unwrap();
        assert_eq!(slot_req.pool, BTreeSet::from(["A".into(), "B".into()]));
        assert_eq!(slot_req.min_cover_size, 2);
        assert_eq!(slot_req.max_cover_size, 2);
        let req = from_slot_discard_request("pi_slot", "I1", &snap, &slot_req, None);

        // Even though {A, B} is the sole exact cover, always_prompt keeps NeedPlayer under Ask
        assert!(matches!(
            preflight_request(&req).unwrap(),
            PreflightOutcome::NeedPlayer { .. }
        ));

        // Picking only {A} fails BOTH exact QuantitySpec(2) AND core exact_cover!
        let partial = InteractionAnswer {
            interaction_id: "pi_slot".into(),
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["A".into()],
            },
        };
        assert!(validate_answer(&req, &partial).is_err());
        assert_eq!(
            validate_slot_discard_answer(&overflow_board, &ctx, &partial),
            Err(SlotSelectionError::NotExactCover)
        );

        // auto_answer (even under Random!) honors pin_default_on_auto and passes core exact_cover!
        let auto = auto_answer(&req, AutoChoiceMode::Random, 77).unwrap();
        let cover = validate_slot_discard_answer(&overflow_board, &ctx, &auto).unwrap();
        assert_eq!(cover, BTreeSet::from(["A".into(), "B".into()]));
    }

    #[test]
    fn adapter_path_choice_and_control_place_and_windows_roundtrip_via_session() {
        // 1. PathChoiceRequest -> PickOption -> confirm_path_choice
        let mut cards = BTreeMap::new();
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                ..Card::default()
            },
        );
        cards.insert(
            "chuck".into(),
            Card {
                id: "chuck".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                ..Card::default()
            },
        );
        cards.insert(
            "loc1".into(),
            Card {
                id: "loc1".into(),
                card_type: CardType::Location,
                ..Card::default()
            },
        );
        cards.insert(
            "ev".into(),
            Card {
                id: "ev".into(),
                card_type: CardType::Event,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "hand_inv1".into(),
            Region {
                id: "hand_inv1".into(),
                host_card_id: "inv1".into(),
                place: "hand".into(),
                card_ids: vec!["ev".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "play_P1".into(),
            Region {
                id: "play_P1".into(),
                host_card_id: "inv1".into(),
                place: "play_area".into(),
                card_ids: vec!["chuck".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "limbo_P1".into(),
            Region {
                id: "limbo_P1".into(),
                host_player_id: "P1".into(),
                place: "limbo".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "discard_P1".into(),
            Region {
                id: "discard_P1".into(),
                host_player_id: "P1".into(),
                place: "discard".into(),
                ..Region::default()
            },
        );
        let mut res_toks = BTreeMap::new();
        res_toks.insert("resource".into(), 5);
        regions.insert(
            "res_P1".into(),
            Region {
                id: "res_P1".into(),
                host_player_id: "P1".into(),
                place: "resource_pool".into(),
                token_stacks: res_toks,
                ..Region::default()
            },
        );
        regions.insert(
            "on_loc1".into(),
            Region {
                id: "on_loc1".into(),
                host_card_id: "loc1".into(),
                place: "on".into(),
                card_ids: vec!["inv1".into()],
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let snap = Snapshot {
            data: Data {
                board: Board { cards, regions },
                seats,
                ..Data::default()
            },
            gen: 1,
            ..Snapshot::default()
        };

        let offer = offer_play_paths("ev", false, &chuck_grants("chuck"));
        let eval_ctx = PathEvalContext {
            during_controller_turn: true,
            printed_resource_cost: 2,
            payer_player_id: "P1".into(),
            resource_copayers: vec![],
            resource_contrib: None,
            defs: DefinitionTable::default(),
        };
        let resolve = PlayResolveSpec {
            card_type: CardType::Event,
            investigator_id: "inv1".into(),
            hand_region: "hand_inv1".into(),
            owner_play_area: "play_P1".into(),
            limbo_region: "limbo_P1".into(),
            discard_region: "discard_P1".into(),
            asset_effect_rewrite: None,
        };
        let path_req = offer_path_choice(&snap, &offer, &eval_ctx, &resolve).unwrap();
        let req = from_path_choice_request("pi_path", "inv1", &path_req, None);
        let mut session = RulesSession::with_snapshot(snap.clone());
        assert!(matches!(
            session.open_interaction(req.clone(), 0).unwrap(),
            InteractionStepDto::NeedInteraction { .. }
        ));
        let chosen_id = path_req.items[1].path.id.clone();
        let ans = InteractionAnswer {
            interaction_id: "pi_path".into(),
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some(chosen_id.clone()),
            },
        };
        assert!(matches!(
            session.submit_interaction(ans.clone()).unwrap(),
            InteractionStepDto::Resolved { .. }
        ));
        let idx = decode_path_choice_index(&path_req, &ans).unwrap();
        let path = confirm_path_choice(&path_req, idx).unwrap();
        assert_eq!(path.id, chosen_id);

        // 2. AssetControlPlaceRequest -> PickEntities -> resolve_asset_control_place
        let acp_req =
            offer_asset_control_place(&snap, "talisman", "hand_inv1", "inv1", &[("inv1", "play_P1")])
                .unwrap();
        let acp_pi = from_asset_control_place_request("pi_acp", "inv1", &acp_req, None);
        match preflight_request(&acp_pi).unwrap() {
            PreflightOutcome::AutoConfirmed { answer } => {
                let idx = decode_asset_control_place_index(&acp_req, &answer).unwrap();
                let intents = resolve_asset_control_place(&acp_req, idx).unwrap();
                assert_eq!(intents.len(), 2);
            }
            other => panic!("expected AutoConfirmed for sole investigator at location, got {other:?}"),
        }

        // 3. InitiationPool + ResponsePool -> PlayerWindow / ResponseWindow
        let mut ipool = InitiationPool::new();
        ipool.begin_window();
        ipool.join("free_a", "inv1", 1).unwrap();
        ipool.join("free_b", "inv2", 2).unwrap();
        let pw_req = from_initiation_pool("pi_pw", "inv1", "PW_1", &ipool, true, Some(10_000));
        assert!(matches!(
            preflight_request(&pw_req).unwrap(),
            PreflightOutcome::NeedPlayer { .. }
        ));
        let pw_ans = InteractionAnswer {
            interaction_id: "pi_pw".into(),
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("free_b".into()),
            },
        };
        assert_eq!(
            decode_player_window_choice(&pw_ans).unwrap(),
            Some("free_b".into())
        );

        let rspec = ResponseSpec::reaction("r1", "seq.investigate", TimingSlot::After, "inv1", "c1");
        let rw_req = from_response_candidates(
            "pi_rw",
            "inv1",
            "RW_1",
            "after_investigate",
            &[rspec],
            true,
            None,
        );
        let rw_ans = auto_answer(&rw_req, AutoChoiceMode::Ask, 0).unwrap();
        assert_eq!(decode_response_window_choice(&rw_ans).unwrap(), None);
    }
}
