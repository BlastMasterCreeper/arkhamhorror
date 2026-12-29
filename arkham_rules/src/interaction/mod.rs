//! Unified Player Interaction (PI) contract and read-only ViewState projection.
//!
//! Aligns `docs/design/16-player-interaction.md`, `docs/design/pi-catalog.md`,
//! and the FP IR `select` + `PlayerWindow` + `ResponseWindow` semantics into
//! 5 closed interaction payloads (`PickEntities`, `PickOption`, `AssignAmounts`,
//! `PlayerWindow`, `ResponseWindow`).
//!
//! **Hard invariants:**
//! - Interaction sessions live in the host/control layer, never inside `World_FP` Data.
//! - Mandatory exact `N` with 0 candidates fails (`FailedEmpty`) without prompting UI;
//!   exact match auto-confirms (`AutoConfirmed`).
//! - Optional (`optional: true` or `min == 0`) with 0 candidates auto-skips; with ≥1
//!   candidate it **never** auto-confirms non-empty.
//! - Every `InteractionRequest` has a valid deterministic timeout/auto fallback via
//!   [`auto_answer`], guaranteeing flows never deadlock.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::choice::AutoChoiceMode;
use crate::world::{Audience, CardType, Face, LogEntry, RelationBody, Snapshot};

pub mod adapters;
pub use adapters::{
    decode_amount_allocations, decode_asset_control_place_index, decode_path_choice_index,
    decode_pay_contrib_allocations, decode_player_window_choice, decode_response_window_choice,
    from_amount_plan, from_asset_control_place_request, from_entity_ids, from_initiation_candidates,
    from_initiation_pool, from_path_choice_request, from_pay_contrib_request,
    from_response_candidates, from_response_pool, from_slot_discard_request,
    validate_slot_discard_answer,
};

// ============================================================================
// 1. Interaction Request / Answer Contract (5 Closed Kinds)
// ============================================================================

/// Quantity specification mirroring FP IR `select.quantity`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum QuantitySpec {
    /// Must choose/assign an exact count (or `min(N, available)` when bounded).
    Exact(u32),
    /// Range `min..=max` (`max: None` = unbounded `any` / `0..*`).
    Range { min: u32, max: Option<u32> },
}

impl Default for QuantitySpec {
    fn default() -> Self {
        Self::Exact(1)
    }
}

impl QuantitySpec {
    pub fn exact(n: u32) -> Self {
        Self::Exact(n)
    }

    pub fn up_to(max: u32) -> Self {
        Self::Range {
            min: 0,
            max: Some(max),
        }
    }

    pub fn any() -> Self {
        Self::Range { min: 0, max: None }
    }

    pub fn range(min: u32, max: Option<u32>) -> Self {
        Self::Range { min, max }
    }

    pub fn min_bound(self) -> u32 {
        match self {
            Self::Exact(n) => n,
            Self::Range { min, .. } => min,
        }
    }

    pub fn max_bound(self) -> Option<u32> {
        match self {
            Self::Exact(n) => Some(n),
            Self::Range { max, .. } => max,
        }
    }

    pub fn is_valid_spec(self) -> bool {
        match self {
            Self::Exact(n) => n >= 1,
            Self::Range { min, max } => max.map_or(true, |m| min <= m),
        }
    }
}

/// Candidate entity presented to the player (card, location, investigator, amount leg).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityCandidateDto {
    pub entity_id: String,
    #[serde(default)]
    pub definition_id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub zone: String,
}

/// Mutually exclusive branch/label choice (`select from options(...)`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionChoiceDto {
    pub option_id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// One receiver target in an `AssignAmounts` allocation (`select assign`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssignTargetDto {
    pub target_id: String,
    #[serde(default)]
    pub label: String,
    /// Mandatory floor on this target (e.g. direct damage pin).
    #[serde(default)]
    pub min_amount: u32,
    /// Optional remaining capacity cap (`None` = uncapped).
    #[serde(default)]
    pub max_amount: Option<u32>,
}

/// One selectable action/ability/commit offer inside a `PlayerWindow` or `ResponseWindow`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowEntryDto {
    pub entry_id: String,
    #[serde(default)]
    pub card_id: String,
    #[serde(default)]
    pub ability_id: String,
    /// `"basic_action" | "action" | "play" | "free" | "reaction" | "forced" | "commit"`
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub action_cost: u32,
    #[serde(default)]
    pub resource_cost: i32,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub disabled_reason: String,
}

fn default_true() -> bool {
    true
}

/// Closed 5-variant interaction payload covering 100% of game PI.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InteractionPayload {
    /// 1. Pick entity/card/location/seat subset (`select [optional] [qty] from <Set>`).
    PickEntities {
        candidates: Vec<EntityCandidateDto>,
        #[serde(default)]
        quantity: QuantitySpec,
        #[serde(default)]
        optional: bool,
        /// When true, selection order is semantically significant (`order_*` / pick-next).
        #[serde(default)]
        ordered: bool,
        /// Optional preferred/kernel-computed default selection (e.g. control_place owner or slot exact_cover).
        #[serde(default)]
        default_entity_ids: Vec<String>,
        /// When true, even `AutoChoiceMode::Random` honors `default_entity_ids` (core constraints like `slot_exact_cover`).
        #[serde(default)]
        pin_default_on_auto: bool,
    },
    /// 2. Pick a mutually exclusive branch/label (`select from options(...)`).
    PickOption {
        options: Vec<OptionChoiceDto>,
        #[serde(default)]
        optional: bool,
        #[serde(default)]
        default_option_id: String,
    },
    /// 3. Allocate a total/bounded amount across targets (`select assign <qty> from <Set>`).
    AssignAmounts {
        resource_kind: String,
        targets: Vec<AssignTargetDto>,
        quantity: QuantitySpec,
        #[serde(default)]
        optional: bool,
        /// Optional independent per-prefix sub-pool exact totals (e.g. `{"damage": 2, "horror": 2}`
        /// for simultaneous damage+horror assignment with `"damage:<id>"` / `"horror:<id>"` target ids).
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        group_totals: BTreeMap<String, u32>,
    },
    /// 4. Investigation action / fast player / skill-test commit window.
    PlayerWindow {
        window_id: String,
        window_kind: String,
        entries: Vec<WindowEntryDto>,
        #[serde(default = "default_true")]
        can_pass: bool,
    },
    /// 5. Timing reaction / timed-Fast / simultaneous tie-break window.
    ResponseWindow {
        window_id: String,
        timing_label: String,
        entries: Vec<WindowEntryDto>,
        #[serde(default = "default_true")]
        can_pass: bool,
    },
}

/// Authoritative pending interaction emitted by the kernel for UI or headless resolver.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InteractionRequest {
    pub interaction_id: String,
    pub decider_id: String,
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub bind_key: String,
    #[serde(default)]
    pub deadline_ms: Option<u32>,
    /// When true, even a unique mandatory choice prompts the player under `AutoChoiceMode::Ask`
    /// (matches `PathChoiceRequest::requires_prompt` and `SlotDiscardChoiceRequest::requires_prompt`).
    #[serde(default)]
    pub always_prompt: bool,
    pub payload: InteractionPayload,
}

/// Submitted player decision matching a pending [`InteractionRequest`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InteractionAnswer {
    pub interaction_id: String,
    pub payload: InteractionAnswerPayload,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InteractionAnswerPayload {
    PickedEntities { entity_ids: Vec<String> },
    PickedOption { option_id: Option<String> },
    AssignedAmounts { allocations: BTreeMap<String, u32> },
    PlayerWindowChoice { entry_id: Option<String> },
    ResponseWindowChoice { entry_id: Option<String> },
}

/// Audit record emitted whenever an interaction resolves (player confirm, auto-confirm, or timeout).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionAuditEntry {
    pub interaction_id: String,
    pub decider_id: String,
    pub prompt: String,
    pub bind_key: String,
    pub answer: InteractionAnswerPayload,
    pub used_default: bool,
    pub auto_confirmed: bool,
    pub gen: u64,
}

/// Outcome of preflighting a newly created [`InteractionRequest`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PreflightOutcome {
    /// Zero eligible candidates for a mandatory selection — dry-run/effect fails with no prompt.
    FailedEmpty { reason: String },
    /// Unique mandatory outcome or empty optional — resolved automatically with no UI prompt.
    AutoConfirmed { answer: InteractionAnswer },
    /// Genuine player decision required — suspend and surface request to UI / resolver.
    NeedPlayer { request: InteractionRequest },
}

/// Validation / resolution error on interaction specs or submitted answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InteractionError {
    InvalidSpec(String),
    StaleInteractionId { expected: String, got: String },
    KindMismatch { expected: String, got: String },
    DuplicateSelection(String),
    UnknownCandidate(String),
    DisabledOption(String),
    CountOutOfBounds { min: u32, max: Option<u32>, got: u32 },
    OptionalNotAllowed,
    TargetAmountOutOfBounds {
        target_id: String,
        min: u32,
        max: Option<u32>,
        got: u32,
    },
    TotalAmountOutOfBounds { min: u32, max: Option<u32>, got: u32 },
    CannotPass,
    NoEligibleCandidate(String),
}

impl std::fmt::Display for InteractionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

// ============================================================================
// 2. Preflight, Strict Validation, and Deterministic Auto-Answer
// ============================================================================

/// Evaluate whether `request` fails empty, auto-confirms, or genuinely needs player input.
///
/// Enforces the FP IR `select` invariants (`fp-ability-ir-text.md §5.2`):
/// - Mandatory `Exact(N)` with 0 candidates → `FailedEmpty`; with `<= N` (and unordered) → `AutoConfirmed`.
/// - `optional == true` or `min == 0`: 0 candidates → `AutoConfirmed` empty; `>= 1` candidate → **always** `NeedPlayer`.
/// - Empty passable windows (`PlayerWindow` / `ResponseWindow`) auto-pass without prompting.
pub fn preflight_request(req: &InteractionRequest) -> Result<PreflightOutcome, InteractionError> {
    if req.interaction_id.is_empty() {
        return Err(InteractionError::InvalidSpec("empty interaction_id".into()));
    }
    match &req.payload {
        InteractionPayload::PickEntities {
            candidates,
            quantity,
            optional,
            ordered,
            ..
        } => {
            if !quantity.is_valid_spec() {
                return Err(InteractionError::InvalidSpec(format!(
                    "invalid quantity {quantity:?}"
                )));
            }
            let is_optional = *optional || quantity.min_bound() == 0;
            if candidates.is_empty() {
                if is_optional {
                    return Ok(PreflightOutcome::AutoConfirmed {
                        answer: InteractionAnswer {
                            interaction_id: req.interaction_id.clone(),
                            payload: InteractionAnswerPayload::PickedEntities {
                                entity_ids: Vec::new(),
                            },
                        },
                    });
                }
                return Ok(PreflightOutcome::FailedEmpty {
                    reason: format!("no eligible entity candidates for {}", req.prompt),
                });
            }
            if !req.always_prompt && !is_optional && !ordered {
                let avail = candidates.len() as u32;
                let need_min = quantity.min_bound().min(avail);
                let need_max = quantity.max_bound().map(|m| m.min(avail));
                if need_max == Some(need_min) && avail == need_min {
                    return Ok(PreflightOutcome::AutoConfirmed {
                        answer: InteractionAnswer {
                            interaction_id: req.interaction_id.clone(),
                            payload: InteractionAnswerPayload::PickedEntities {
                                entity_ids: candidates.iter().map(|c| c.entity_id.clone()).collect(),
                            },
                        },
                    });
                }
            }
            Ok(PreflightOutcome::NeedPlayer {
                request: req.clone(),
            })
        }

        InteractionPayload::PickOption {
            options, optional, ..
        } => {
            let enabled: Vec<&OptionChoiceDto> = options.iter().filter(|o| o.enabled).collect();
            if enabled.is_empty() {
                if *optional {
                    return Ok(PreflightOutcome::AutoConfirmed {
                        answer: InteractionAnswer {
                            interaction_id: req.interaction_id.clone(),
                            payload: InteractionAnswerPayload::PickedOption { option_id: None },
                        },
                    });
                }
                return Ok(PreflightOutcome::FailedEmpty {
                    reason: format!("no enabled options for {}", req.prompt),
                });
            }
            if !req.always_prompt && enabled.len() == 1 && !*optional {
                return Ok(PreflightOutcome::AutoConfirmed {
                    answer: InteractionAnswer {
                        interaction_id: req.interaction_id.clone(),
                        payload: InteractionAnswerPayload::PickedOption {
                            option_id: Some(enabled[0].option_id.clone()),
                        },
                    },
                });
            }
            Ok(PreflightOutcome::NeedPlayer {
                request: req.clone(),
            })
        }

        InteractionPayload::AssignAmounts {
            targets,
            quantity,
            optional,
            ..
        } => {
            if !quantity.is_valid_spec() {
                return Err(InteractionError::InvalidSpec(format!(
                    "invalid assign quantity {quantity:?}"
                )));
            }
            if quantity.max_bound().is_none() {
                return Err(InteractionError::InvalidSpec(
                    "AssignAmounts requires a bounded quantity (exact or min..=max)".into(),
                ));
            }
            for t in targets {
                if let Some(mx) = t.max_amount {
                    if t.min_amount > mx {
                        return Err(InteractionError::InvalidSpec(format!(
                            "target {} min_amount {} > max_amount {}",
                            t.target_id, t.min_amount, mx
                        )));
                    }
                }
            }
            let is_optional = *optional || quantity.min_bound() == 0;
            let total_cap = bounded_total_capacity(targets);
            let total_min: u32 = targets.iter().map(|t| t.min_amount).sum();
            if targets.is_empty() || total_cap == Some(0) || quantity.max_bound() == Some(0) {
                if is_optional || quantity.max_bound() == Some(0) {
                    return Ok(PreflightOutcome::AutoConfirmed {
                        answer: InteractionAnswer {
                            interaction_id: req.interaction_id.clone(),
                            payload: InteractionAnswerPayload::AssignedAmounts {
                                allocations: BTreeMap::new(),
                            },
                        },
                    });
                }
                return Ok(PreflightOutcome::FailedEmpty {
                    reason: format!("no assignable capacity for {}", req.prompt),
                });
            }
            if !req.always_prompt && !is_optional && targets.len() == 1 {
                if let QuantitySpec::Exact(req_total) = *quantity {
                    let eff = total_cap.map_or(req_total, |c| req_total.min(c));
                    if eff >= total_min {
                        let mut allocations = BTreeMap::new();
                        if eff > 0 {
                            allocations.insert(targets[0].target_id.clone(), eff);
                        }
                        return Ok(PreflightOutcome::AutoConfirmed {
                            answer: InteractionAnswer {
                                interaction_id: req.interaction_id.clone(),
                                payload: InteractionAnswerPayload::AssignedAmounts { allocations },
                            },
                        });
                    }
                }
            }
            Ok(PreflightOutcome::NeedPlayer {
                request: req.clone(),
            })
        }

        InteractionPayload::PlayerWindow {
            entries, can_pass, ..
        } => {
            let enabled: Vec<&WindowEntryDto> = entries.iter().filter(|e| e.enabled).collect();
            if enabled.is_empty() {
                if *can_pass {
                    return Ok(PreflightOutcome::AutoConfirmed {
                        answer: InteractionAnswer {
                            interaction_id: req.interaction_id.clone(),
                            payload: InteractionAnswerPayload::PlayerWindowChoice {
                                entry_id: None,
                            },
                        },
                    });
                }
                return Ok(PreflightOutcome::FailedEmpty {
                    reason: format!("mandatory player window {} has no legal entries", req.prompt),
                });
            }
            if !req.always_prompt && enabled.len() == 1 && !*can_pass {
                return Ok(PreflightOutcome::AutoConfirmed {
                    answer: InteractionAnswer {
                        interaction_id: req.interaction_id.clone(),
                        payload: InteractionAnswerPayload::PlayerWindowChoice {
                            entry_id: Some(enabled[0].entry_id.clone()),
                        },
                    },
                });
            }
            Ok(PreflightOutcome::NeedPlayer {
                request: req.clone(),
            })
        }

        InteractionPayload::ResponseWindow {
            entries, can_pass, ..
        } => {
            let enabled: Vec<&WindowEntryDto> = entries.iter().filter(|e| e.enabled).collect();
            if enabled.is_empty() {
                if *can_pass {
                    return Ok(PreflightOutcome::AutoConfirmed {
                        answer: InteractionAnswer {
                            interaction_id: req.interaction_id.clone(),
                            payload: InteractionAnswerPayload::ResponseWindowChoice {
                                entry_id: None,
                            },
                        },
                    });
                }
                return Ok(PreflightOutcome::FailedEmpty {
                    reason: format!(
                        "mandatory response window {} has no legal entries",
                        req.prompt
                    ),
                });
            }
            if !req.always_prompt && enabled.len() == 1 && !*can_pass {
                return Ok(PreflightOutcome::AutoConfirmed {
                    answer: InteractionAnswer {
                        interaction_id: req.interaction_id.clone(),
                        payload: InteractionAnswerPayload::ResponseWindowChoice {
                            entry_id: Some(enabled[0].entry_id.clone()),
                        },
                    },
                });
            }
            Ok(PreflightOutcome::NeedPlayer {
                request: req.clone(),
            })
        }
    }
}

/// Strictly validate an incoming [`InteractionAnswer`] against its [`InteractionRequest`].
pub fn validate_answer(
    req: &InteractionRequest,
    ans: &InteractionAnswer,
) -> Result<(), InteractionError> {
    if ans.interaction_id != req.interaction_id {
        return Err(InteractionError::StaleInteractionId {
            expected: req.interaction_id.clone(),
            got: ans.interaction_id.clone(),
        });
    }
    match (&req.payload, &ans.payload) {
        (
            InteractionPayload::PickEntities {
                candidates,
                quantity,
                optional,
                ..
            },
            InteractionAnswerPayload::PickedEntities { entity_ids },
        ) => {
            let allowed: BTreeSet<&str> = candidates.iter().map(|c| c.entity_id.as_str()).collect();
            let mut seen = BTreeSet::new();
            for id in entity_ids {
                if !allowed.contains(id.as_str()) {
                    return Err(InteractionError::UnknownCandidate(id.clone()));
                }
                if !seen.insert(id.as_str()) {
                    return Err(InteractionError::DuplicateSelection(id.clone()));
                }
            }
            let got = entity_ids.len() as u32;
            if got == 0 && (*optional || quantity.min_bound() == 0) {
                return Ok(());
            }
            let avail = candidates.len() as u32;
            let eff_min = quantity.min_bound().min(avail);
            let eff_max = quantity.max_bound().map(|m| m.min(avail));
            if got < eff_min || eff_max.map_or(false, |mx| got > mx) {
                return Err(InteractionError::CountOutOfBounds {
                    min: eff_min,
                    max: eff_max,
                    got,
                });
            }
            Ok(())
        }

        (
            InteractionPayload::PickOption {
                options, optional, ..
            },
            InteractionAnswerPayload::PickedOption { option_id },
        ) => match option_id {
            None => {
                if *optional {
                    Ok(())
                } else {
                    Err(InteractionError::OptionalNotAllowed)
                }
            }
            Some(id) => {
                let opt = options
                    .iter()
                    .find(|o| &o.option_id == id)
                    .ok_or_else(|| InteractionError::UnknownCandidate(id.clone()))?;
                if !opt.enabled {
                    return Err(InteractionError::DisabledOption(id.clone()));
                }
                Ok(())
            }
        },

        (
            InteractionPayload::AssignAmounts {
                targets,
                quantity,
                optional,
                group_totals,
                ..
            },
            InteractionAnswerPayload::AssignedAmounts { allocations },
        ) => {
            let by_id: BTreeMap<&str, &AssignTargetDto> =
                targets.iter().map(|t| (t.target_id.as_str(), t)).collect();
            for (tid, &amt) in allocations {
                let target = by_id
                    .get(tid.as_str())
                    .ok_or_else(|| InteractionError::UnknownCandidate(tid.clone()))?;
                if let Some(mx) = target.max_amount {
                    if amt > mx {
                        return Err(InteractionError::TargetAmountOutOfBounds {
                            target_id: tid.clone(),
                            min: target.min_amount,
                            max: target.max_amount,
                            got: amt,
                        });
                    }
                }
            }
            let total: u32 = allocations.values().copied().sum();
            if total == 0 && (*optional || quantity.min_bound() == 0) {
                // Only valid to skip if no target has mandatory min_amount > 0, or if explicitly optional skip
                if *optional || targets.iter().all(|t| t.min_amount == 0) {
                    return Ok(());
                }
            }
            for target in targets {
                let got = allocations.get(&target.target_id).copied().unwrap_or(0);
                if got < target.min_amount {
                    return Err(InteractionError::TargetAmountOutOfBounds {
                        target_id: target.target_id.clone(),
                        min: target.min_amount,
                        max: target.max_amount,
                        got,
                    });
                }
            }
            if !group_totals.is_empty() {
                for (prefix, &req_group_total) in group_totals {
                    let pref = format!("{prefix}:");
                    let group_targets: Vec<AssignTargetDto> = targets
                        .iter()
                        .filter(|t| t.target_id.starts_with(&pref))
                        .cloned()
                        .collect();
                    let g_cap = bounded_total_capacity(&group_targets);
                    let eff_req = g_cap.map_or(req_group_total, |c| req_group_total.min(c));
                    let g_sum: u32 = allocations
                        .iter()
                        .filter(|(k, _)| k.starts_with(&pref))
                        .map(|(_, &v)| v)
                        .sum();
                    if g_sum != eff_req {
                        return Err(InteractionError::TotalAmountOutOfBounds {
                            min: eff_req,
                            max: Some(eff_req),
                            got: g_sum,
                        });
                    }
                }
            }
            let cap = bounded_total_capacity(targets);
            let eff_min = cap.map_or(quantity.min_bound(), |c| quantity.min_bound().min(c));
            let eff_max = quantity
                .max_bound()
                .map(|m| cap.map_or(m, |c| m.min(c)));
            if total < eff_min || eff_max.map_or(false, |mx| total > mx) {
                return Err(InteractionError::TotalAmountOutOfBounds {
                    min: eff_min,
                    max: eff_max,
                    got: total,
                });
            }
            Ok(())
        }

        (
            InteractionPayload::PlayerWindow {
                entries, can_pass, ..
            },
            InteractionAnswerPayload::PlayerWindowChoice { entry_id },
        ) => validate_window_choice(entries, *can_pass, entry_id),

        (
            InteractionPayload::ResponseWindow {
                entries, can_pass, ..
            },
            InteractionAnswerPayload::ResponseWindowChoice { entry_id },
        ) => validate_window_choice(entries, *can_pass, entry_id),

        (req_p, ans_p) => Err(InteractionError::KindMismatch {
            expected: payload_kind_name(req_p).into(),
            got: answer_kind_name(ans_p).into(),
        }),
    }
}

/// Produce a guaranteed-valid default/timeout answer under [`AutoChoiceMode`].
///
/// Mirrors `docs/design/pi-catalog.md`:
/// - Optional prompts and passable windows default to skip/pass.
/// - Mandatory non-numeric picks use deterministic `seed` under `Random`, and stable first/default under `Ask`/`RegistrationOrder`.
/// - Mandatory `AssignAmounts` fills `min_amount` first, then greedily fills target capacity up to required total.
pub fn auto_answer(
    req: &InteractionRequest,
    mode: AutoChoiceMode,
    seed: u64,
) -> Result<InteractionAnswer, InteractionError> {
    let payload = match &req.payload {
        InteractionPayload::PickEntities {
            candidates,
            quantity,
            optional,
            default_entity_ids,
            pin_default_on_auto,
            ..
        } => {
            let is_optional = *optional || quantity.min_bound() == 0;
            if is_optional {
                InteractionAnswerPayload::PickedEntities {
                    entity_ids: Vec::new(),
                }
            } else {
                if candidates.is_empty() {
                    return Err(InteractionError::NoEligibleCandidate(req.prompt.clone()));
                }
                let use_default = !default_entity_ids.is_empty()
                    && (mode != AutoChoiceMode::Random || *pin_default_on_auto);
                if use_default {
                    let allowed: BTreeSet<&str> =
                        candidates.iter().map(|c| c.entity_id.as_str()).collect();
                    let all_valid = default_entity_ids
                        .iter()
                        .all(|id| allowed.contains(id.as_str()));
                    if all_valid {
                        InteractionAnswerPayload::PickedEntities {
                            entity_ids: default_entity_ids.clone(),
                        }
                    } else {
                        let need = quantity.min_bound().min(candidates.len() as u32) as usize;
                        let mut pool: Vec<String> =
                            candidates.iter().map(|c| c.entity_id.clone()).collect();
                        pool.sort();
                        pool.truncate(need);
                        InteractionAnswerPayload::PickedEntities { entity_ids: pool }
                    }
                } else {
                    let need = quantity.min_bound().min(candidates.len() as u32) as usize;
                    let mut pool: Vec<String> =
                        candidates.iter().map(|c| c.entity_id.clone()).collect();
                    if mode == AutoChoiceMode::Random {
                        deterministic_shuffle(&mut pool, seed);
                    } else {
                        pool.sort();
                    }
                    pool.truncate(need);
                    InteractionAnswerPayload::PickedEntities { entity_ids: pool }
                }
            }
        }

        InteractionPayload::PickOption {
            options,
            optional,
            default_option_id,
        } => {
            if *optional {
                InteractionAnswerPayload::PickedOption { option_id: None }
            } else {
                let enabled: Vec<&OptionChoiceDto> =
                    options.iter().filter(|o| o.enabled).collect();
                if enabled.is_empty() {
                    return Err(InteractionError::NoEligibleCandidate(req.prompt.clone()));
                }
                let picked = if mode == AutoChoiceMode::Random {
                    let idx = deterministic_index(seed, enabled.len());
                    enabled[idx].option_id.clone()
                } else if !default_option_id.is_empty()
                    && enabled.iter().any(|o| &o.option_id == default_option_id)
                {
                    default_option_id.clone()
                } else {
                    enabled[0].option_id.clone()
                };
                InteractionAnswerPayload::PickedOption {
                    option_id: Some(picked),
                }
            }
        }

        InteractionPayload::AssignAmounts {
            targets,
            quantity,
            optional,
            group_totals,
            ..
        } => {
            let is_optional = *optional || quantity.min_bound() == 0;
            if is_optional && (*optional || targets.iter().all(|t| t.min_amount == 0)) {
                InteractionAnswerPayload::AssignedAmounts {
                    allocations: BTreeMap::new(),
                }
            } else if !group_totals.is_empty() {
                let mut allocations = BTreeMap::new();
                for (prefix, &req_group_total) in group_totals {
                    let pref = format!("{prefix}:");
                    let group_targets: Vec<&AssignTargetDto> = targets
                        .iter()
                        .filter(|t| t.target_id.starts_with(&pref))
                        .collect();
                    let g_cap = bounded_total_capacity(
                        &group_targets.iter().map(|t| (*t).clone()).collect::<Vec<_>>(),
                    );
                    let g_total = g_cap.map_or(req_group_total, |c| req_group_total.min(c));
                    let mut g_assigned: u32 = 0;
                    for t in &group_targets {
                        if t.min_amount > 0 {
                            allocations.insert(t.target_id.clone(), t.min_amount);
                            g_assigned += t.min_amount;
                        }
                    }
                    for t in &group_targets {
                        if g_assigned >= g_total {
                            break;
                        }
                        let cur = allocations.get(&t.target_id).copied().unwrap_or(0);
                        let rem_cap = t
                            .max_amount
                            .map_or(g_total - g_assigned, |mx| mx.saturating_sub(cur));
                        let take = (g_total - g_assigned).min(rem_cap);
                        if take > 0 {
                            allocations.insert(t.target_id.clone(), cur + take);
                            g_assigned += take;
                        }
                    }
                    if g_assigned < g_total {
                        return Err(InteractionError::NoEligibleCandidate(req.prompt.clone()));
                    }
                }
                InteractionAnswerPayload::AssignedAmounts { allocations }
            } else {
                let cap = bounded_total_capacity(targets);
                let target_total = cap.map_or(quantity.min_bound(), |c| quantity.min_bound().min(c));
                let mut allocations = BTreeMap::new();
                let mut assigned: u32 = 0;
                // 1. Honor mandatory floors first
                for t in targets {
                    if t.min_amount > 0 {
                        allocations.insert(t.target_id.clone(), t.min_amount);
                        assigned += t.min_amount;
                    }
                }
                // 2. Greedy fill remaining up to target_total
                for t in targets {
                    if assigned >= target_total {
                        break;
                    }
                    let cur = allocations.get(&t.target_id).copied().unwrap_or(0);
                    let rem_cap = t
                        .max_amount
                        .map_or(target_total - assigned, |mx| mx.saturating_sub(cur));
                    let take = (target_total - assigned).min(rem_cap);
                    if take > 0 {
                        allocations.insert(t.target_id.clone(), cur + take);
                        assigned += take;
                    }
                }
                if assigned < target_total {
                    return Err(InteractionError::NoEligibleCandidate(req.prompt.clone()));
                }
                InteractionAnswerPayload::AssignedAmounts { allocations }
            }
        }

        InteractionPayload::PlayerWindow {
            entries, can_pass, ..
        } => {
            if *can_pass {
                InteractionAnswerPayload::PlayerWindowChoice { entry_id: None }
            } else {
                let picked = pick_enabled_entry(entries, mode, seed, &req.prompt)?;
                InteractionAnswerPayload::PlayerWindowChoice {
                    entry_id: Some(picked),
                }
            }
        }

        InteractionPayload::ResponseWindow {
            entries, can_pass, ..
        } => {
            if *can_pass {
                InteractionAnswerPayload::ResponseWindowChoice { entry_id: None }
            } else {
                let picked = pick_enabled_entry(entries, mode, seed, &req.prompt)?;
                InteractionAnswerPayload::ResponseWindowChoice {
                    entry_id: Some(picked),
                }
            }
        }
    };

    let ans = InteractionAnswer {
        interaction_id: req.interaction_id.clone(),
        payload,
    };
    validate_answer(req, &ans)?;
    Ok(ans)
}

/// Encode an [`InteractionAnswerPayload`] into a compact string value for `Run.memory` binding.
pub fn encode_answer_for_memory(payload: &InteractionAnswerPayload) -> String {
    match payload {
        InteractionAnswerPayload::PickedEntities { entity_ids } => entity_ids.join(","),
        InteractionAnswerPayload::PickedOption { option_id } => {
            option_id.clone().unwrap_or_default()
        }
        InteractionAnswerPayload::AssignedAmounts { allocations } => {
            serde_json::to_string(allocations).unwrap_or_else(|_| "{}".into())
        }
        InteractionAnswerPayload::PlayerWindowChoice { entry_id }
        | InteractionAnswerPayload::ResponseWindowChoice { entry_id } => {
            entry_id.clone().unwrap_or_else(|| "pass".into())
        }
    }
}

fn validate_window_choice(
    entries: &[WindowEntryDto],
    can_pass: bool,
    entry_id: &Option<String>,
) -> Result<(), InteractionError> {
    match entry_id {
        None => {
            if can_pass {
                Ok(())
            } else {
                Err(InteractionError::CannotPass)
            }
        }
        Some(id) => {
            let entry = entries
                .iter()
                .find(|e| &e.entry_id == id)
                .ok_or_else(|| InteractionError::UnknownCandidate(id.clone()))?;
            if !entry.enabled {
                return Err(InteractionError::DisabledOption(id.clone()));
            }
            Ok(())
        }
    }
}

fn pick_enabled_entry(
    entries: &[WindowEntryDto],
    mode: AutoChoiceMode,
    seed: u64,
    prompt: &str,
) -> Result<String, InteractionError> {
    let enabled: Vec<&WindowEntryDto> = entries.iter().filter(|e| e.enabled).collect();
    if enabled.is_empty() {
        return Err(InteractionError::NoEligibleCandidate(prompt.into()));
    }
    if mode == AutoChoiceMode::Random {
        let idx = deterministic_index(seed, enabled.len());
        Ok(enabled[idx].entry_id.clone())
    } else {
        Ok(enabled[0].entry_id.clone())
    }
}

fn bounded_total_capacity(targets: &[AssignTargetDto]) -> Option<u32> {
    let mut sum: u32 = 0;
    for t in targets {
        match t.max_amount {
            Some(mx) => sum = sum.saturating_add(mx),
            None => return None,
        }
    }
    Some(sum)
}

fn payload_kind_name(p: &InteractionPayload) -> &'static str {
    match p {
        InteractionPayload::PickEntities { .. } => "pick_entities",
        InteractionPayload::PickOption { .. } => "pick_option",
        InteractionPayload::AssignAmounts { .. } => "assign_amounts",
        InteractionPayload::PlayerWindow { .. } => "player_window",
        InteractionPayload::ResponseWindow { .. } => "response_window",
    }
}

fn answer_kind_name(p: &InteractionAnswerPayload) -> &'static str {
    match p {
        InteractionAnswerPayload::PickedEntities { .. } => "picked_entities",
        InteractionAnswerPayload::PickedOption { .. } => "picked_option",
        InteractionAnswerPayload::AssignedAmounts { .. } => "assigned_amounts",
        InteractionAnswerPayload::PlayerWindowChoice { .. } => "player_window_choice",
        InteractionAnswerPayload::ResponseWindowChoice { .. } => "response_window_choice",
    }
}

fn deterministic_index(seed: u64, len: usize) -> usize {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z as usize) % len
}

fn deterministic_shuffle(items: &mut [String], seed: u64) {
    items.sort();
    for i in (1..items.len()).rev() {
        let j = deterministic_index(seed.wrapping_add(i as u64), i + 1);
        items.swap(i, j);
    }
}

// ============================================================================
// 3. Read-Only Tabletop ViewState Projection (Snapshot -> ViewStateDto)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewStateDto {
    pub gen: u64,
    pub round: i32,
    pub phase_step: String,
    pub lead_investigator_id: String,
    pub active_investigator_id: String,
    pub current_act_id: String,
    pub current_agenda_id: String,
    pub locations: Vec<LocationViewDto>,
    pub investigators: Vec<InvestigatorViewDto>,
    pub cards: BTreeMap<String, CardViewDto>,
    pub engagements: Vec<EngagementViewDto>,
    pub active_skill_test: Option<SkillTestViewDto>,
    pub chaos_bag: ChaosBagViewDto,
    pub chronicle_log: Vec<LogEntry>,
    pub remembered: BTreeMap<String, String>,
    pub pending_interaction: Option<InteractionRequest>,
    /// Active RNG mode (`fixed_per_save` | `full_random`).
    #[serde(default)]
    pub rng_mode: crate::rng::RngMode,
    /// Save-level root seed (persisted in `Snapshot.run.rng`).
    #[serde(default)]
    pub rng_seed: u64,
    /// Number of deterministic random draws consumed along the current save timeline.
    #[serde(default)]
    pub rng_cursor: u64,
    /// Number of player-decision Undo checkpoints currently available in the session.
    #[serde(default)]
    pub undo_depth: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocationViewDto {
    pub card_id: String,
    pub definition_id: String,
    pub revealed: bool,
    pub clues: i32,
    pub doom: i32,
    pub connections: Vec<String>,
    pub card_ids_here: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvestigatorViewDto {
    pub card_id: String,
    pub definition_id: String,
    pub actions_remaining: i32,
    pub eliminated: bool,
    pub resigned: bool,
    pub location_id: String,
    pub resources: i32,
    pub clues: i32,
    pub damage: i32,
    pub horror: i32,
    pub hand_card_ids: Vec<String>,
    pub play_card_ids: Vec<String>,
    pub threat_card_ids: Vec<String>,
    pub deck_count: usize,
    pub discard_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardViewDto {
    pub card_id: String,
    pub definition_id: String,
    pub card_type: CardType,
    pub owner_id: String,
    pub controller_id: String,
    pub face: Face,
    pub exhausted: bool,
    pub region_id: String,
    pub place: String,
    pub tokens: BTreeMap<String, i32>,
    pub audience: Audience,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngagementViewDto {
    pub enemy_id: String,
    pub investigator_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillTestViewDto {
    pub test_id: String,
    pub investigator_id: String,
    #[serde(default)]
    pub source_card_id: String,
    #[serde(default)]
    pub test_kind: String,
    pub skill: String,
    pub difficulty: i32,
    #[serde(default)]
    pub base_difficulty: i32,
    #[serde(default)]
    pub difficulty_target_card_id: String,
    #[serde(default)]
    pub difficulty_modifiers: Vec<crate::world::SkillTestModifierEntry>,
    #[serde(default)]
    pub printed_base_skill: i32,
    pub base_skill: i32,
    #[serde(default)]
    pub skill_modifiers: Vec<crate::world::SkillTestModifierEntry>,
    #[serde(default)]
    pub skill_modifier_total: i32,
    pub modified_skill: i32,
    pub chaos_modifier: i32,
    pub st_step: String,
    pub committed_ids: Vec<String>,
    #[serde(default)]
    pub committed_icons: Vec<crate::world::CommittedCardIconsEntry>,
    pub revealed_tokens: Vec<String>,
    pub success: Option<bool>,
    pub fail_by: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChaosBagViewDto {
    pub pool_count: usize,
    #[serde(default)]
    pub pool_tokens: Vec<String>,
    pub revealed_tokens: Vec<String>,
}

/// Project an authoritative [`Snapshot`] + optional pending interaction into a read-only
/// [`ViewStateDto`] for UI rendering. Never mutates `Snapshot`.
pub fn project_view_state(
    snap: &Snapshot,
    pending_interaction: Option<&InteractionRequest>,
) -> ViewStateDto {
    // Map each card_id -> (region_id, place, host_card_id)
    let mut card_region_map: BTreeMap<&str, (&str, &str, &str)> = BTreeMap::new();
    for (rid, reg) in &snap.data.board.regions {
        for cid in &reg.card_ids {
            card_region_map.insert(
                cid.as_str(),
                (rid.as_str(), reg.place.as_str(), reg.host_card_id.as_str()),
            );
        }
    }

    // Cards projection
    let mut cards: BTreeMap<String, CardViewDto> = BTreeMap::new();
    for (cid, card) in &snap.data.board.cards {
        let (region_id, place, _) = card_region_map
            .get(cid.as_str())
            .copied()
            .unwrap_or(("", "", ""));
        let tokens = snap
            .region_for_place(cid, "tokens")
            .map(|r| r.token_stacks.clone())
            .unwrap_or_default();
        let audience = snap
            .data
            .audience
            .get(cid)
            .copied()
            .unwrap_or(Audience::All);
        cards.insert(
            cid.clone(),
            CardViewDto {
                card_id: cid.clone(),
                definition_id: card.definition_id.clone(),
                card_type: card.card_type,
                owner_id: card.owner_id.clone(),
                controller_id: card.controller_id.clone(),
                face: card.face,
                exhausted: card.exhausted,
                region_id: region_id.into(),
                place: place.into(),
                tokens,
                audience,
            },
        );
    }

    // Locations projection
    let mut locations = Vec::new();
    for (cid, card) in &snap.data.board.cards {
        if card.card_type != CardType::Location {
            continue;
        }
        let card_ids_here: Vec<String> = snap
            .data
            .board
            .regions
            .values()
            .filter(|r| {
                r.host_card_id == *cid
                    && (r.place == "on" || r.place == "at" || r.place == "location")
            })
            .flat_map(|r| r.card_ids.iter().cloned())
            .collect();
        locations.push(LocationViewDto {
            card_id: cid.clone(),
            definition_id: card.definition_id.clone(),
            revealed: card.face == Face::A,
            clues: snap.token_on_card(cid, "clue"),
            doom: snap.token_on_card(cid, "doom"),
            connections: card.connections.clone(),
            card_ids_here,
        });
    }

    // Investigators projection
    let mut investigators = Vec::new();
    for (inv_id, seat) in &snap.data.seats {
        let def_id = snap
            .data
            .board
            .cards
            .get(inv_id)
            .map(|c| c.definition_id.clone())
            .unwrap_or_default();
        let location_id = snap
            .location_of(inv_id)
            .cloned()
            .or_else(|| {
                card_region_map
                    .get(inv_id.as_str())
                    .map(|(_, _, host)| (*host).to_string())
            })
            .unwrap_or_default();
        let hand_card_ids = snap
            .region_for_place(inv_id, "hand")
            .map(|r| r.card_ids.clone())
            .unwrap_or_default();
        let play_card_ids = snap
            .region_for_place(inv_id, "play_area")
            .or_else(|| snap.region_for_place(inv_id, "play"))
            .map(|r| r.card_ids.clone())
            .unwrap_or_default();
        let threat_card_ids = snap
            .region_for_place(inv_id, "threat_area")
            .map(|r| r.card_ids.clone())
            .unwrap_or_default();
        let deck_count = snap
            .region_for_place(inv_id, "investigator_deck")
            .or_else(|| snap.region_for_place(inv_id, "deck"))
            .map(|r| r.card_ids.len())
            .unwrap_or(0);
        let discard_count = snap
            .region_for_place(inv_id, "investigator_discard")
            .or_else(|| snap.region_for_place(inv_id, "discard"))
            .map(|r| r.card_ids.len())
            .unwrap_or(0);
        let owner_id = snap
            .data
            .board
            .cards
            .get(inv_id)
            .map(|c| c.owner_id.as_str())
            .unwrap_or("");
        let resources = snap
            .region_for_place(inv_id, "resource_pool")
            .or_else(|| {
                snap.data.board.regions.values().find(|r| {
                    r.place == "resource_pool"
                        && (r.host_player_id == *inv_id
                            || (!owner_id.is_empty() && r.host_player_id == owner_id))
                })
            })
            .and_then(|r| r.token_stacks.get("resource").copied())
            .unwrap_or_else(|| snap.token_on_card(inv_id, "resource"));
        investigators.push(InvestigatorViewDto {
            card_id: inv_id.clone(),
            definition_id: def_id,
            actions_remaining: seat.actions_remaining,
            eliminated: seat.eliminated,
            resigned: seat.resigned,
            location_id,
            resources,
            clues: snap.token_on_card(inv_id, "clue"),
            damage: snap.token_on_card(inv_id, "damage"),
            horror: snap.token_on_card(inv_id, "horror"),
            hand_card_ids,
            play_card_ids,
            threat_card_ids,
            deck_count,
            discard_count,
        });
    }

    // Engagements projection
    let engagements: Vec<EngagementViewDto> = snap
        .data
        .facts
        .relations
        .values()
        .filter_map(|rel| match &rel.body {
            RelationBody::Engagement {
                enemy_id,
                investigator_id,
            } => Some(EngagementViewDto {
                enemy_id: enemy_id.clone(),
                investigator_id: investigator_id.clone(),
            }),
            _ => None,
        })
        .collect();

    // Active skill test projection (top of stack)
    let active_skill_test = snap.run.skill_tests.last().map(|st| {
        let revealed_tokens = snap
            .data
            .chaos_bag
            .revealed
            .iter()
            .skip(st.reveal_batch_start)
            .map(|t| {
                if t.kind == "numeric" {
                    t.modifier.to_string()
                } else {
                    t.kind.clone()
                }
            })
            .collect();
        let printed_base_skill =
            if st.printed_base_skill == 0 && st.base_skill > 0 && st.skill_modifiers.is_empty() {
                st.base_skill
            } else {
                st.printed_base_skill
            };
        let base_difficulty =
            if st.base_difficulty == 0 && st.difficulty > 0 && st.difficulty_modifiers.is_empty() {
                st.difficulty
            } else {
                st.base_difficulty
            };
        SkillTestViewDto {
            test_id: st.test_id.clone(),
            investigator_id: st.investigator_id.clone(),
            source_card_id: st.source_card_id.clone(),
            test_kind: st.test_kind.clone(),
            skill: st.skill.clone(),
            difficulty: st.difficulty,
            base_difficulty,
            difficulty_target_card_id: st.difficulty_target_card_id.clone(),
            difficulty_modifiers: st.difficulty_modifiers.clone(),
            printed_base_skill,
            base_skill: st.base_skill,
            skill_modifiers: st.skill_modifiers.clone(),
            skill_modifier_total: st.skill_modifier_total,
            modified_skill: st.modified_skill,
            chaos_modifier: st.chaos_modifier,
            st_step: st.st_step.clone(),
            committed_ids: st.committed_ids.clone(),
            committed_icons: st.committed_icons.clone(),
            revealed_tokens,
            success: st.success,
            fail_by: st.fail_by,
        }
    });

    let chaos_bag = ChaosBagViewDto {
        pool_count: snap.data.chaos_bag.tokens.len(),
        pool_tokens: snap
            .data
            .chaos_bag
            .tokens
            .iter()
            .map(|t| {
                if t.kind == "numeric" {
                    t.modifier.to_string()
                } else {
                    t.kind.clone()
                }
            })
            .collect(),
        revealed_tokens: snap
            .data
            .chaos_bag
            .revealed
            .iter()
            .map(|t| {
                if t.kind == "numeric" {
                    t.modifier.to_string()
                } else {
                    t.kind.clone()
                }
            })
            .collect(),
    };

    ViewStateDto {
        gen: snap.gen,
        round: snap.data.framework.round,
        phase_step: snap.run.framework.step.clone(),
        lead_investigator_id: snap.data.framework.lead_investigator_id.clone(),
        active_investigator_id: snap.data.framework.active_investigator_id.clone(),
        current_act_id: snap.data.framework.current_act_id.clone(),
        current_agenda_id: snap.data.framework.current_agenda_id.clone(),
        locations,
        investigators,
        cards,
        engagements,
        active_skill_test,
        chaos_bag,
        chronicle_log: snap.data.facts.chronicle.log.clone(),
        remembered: snap.data.facts.chronicle.remembered.clone(),
        pending_interaction: pending_interaction.cloned(),
        rng_mode: snap.run.rng.mode,
        rng_seed: snap.run.rng.root_seed,
        rng_cursor: snap.run.rng.cursor,
        undo_depth: 0,
    }
}

// ============================================================================
// 4. Unit Tests (All 5 Interaction Kinds, Invariants, Edge Cases, Projection)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Board, Card, Data, Region, RegionShape, Seat};

    fn cand(id: &str) -> EntityCandidateDto {
        EntityCandidateDto {
            entity_id: id.into(),
            definition_id: format!("def_{id}"),
            label: id.into(),
            zone: "play".into(),
        }
    }

    #[test]
    fn pick_entities_preflight_rules() {
        // 0 candidates + mandatory => FailedEmpty
        let req_empty = InteractionRequest {
            interaction_id: "pi_1".into(),
            decider_id: "I1".into(),
            prompt: "pick_enemy".into(),
            bind_key: "picked_enemy".into(),
            deadline_ms: None,
            always_prompt: false,
            payload: InteractionPayload::PickEntities {
                candidates: vec![],
                quantity: QuantitySpec::exact(1),
                optional: false,
                ordered: false,
                default_entity_ids: vec![],
                pin_default_on_auto: false,
            },
        };
        assert!(matches!(
            preflight_request(&req_empty).unwrap(),
            PreflightOutcome::FailedEmpty { .. }
        ));

        // 1 candidate + mandatory exact(1) => AutoConfirmed
        let req_one = InteractionRequest {
            payload: InteractionPayload::PickEntities {
                candidates: vec![cand("E1")],
                quantity: QuantitySpec::exact(1),
                optional: false,
                ordered: false,
                default_entity_ids: vec![],
                pin_default_on_auto: false,
            },
            ..req_empty.clone()
        };
        assert_eq!(
            preflight_request(&req_one).unwrap(),
            PreflightOutcome::AutoConfirmed {
                answer: InteractionAnswer {
                    interaction_id: "pi_1".into(),
                    payload: InteractionAnswerPayload::PickedEntities {
                        entity_ids: vec!["E1".into()],
                    },
                }
            }
        );

        // 1 candidate + optional => NEVER auto-confirms non-empty!
        let req_opt = InteractionRequest {
            payload: InteractionPayload::PickEntities {
                candidates: vec![cand("E1")],
                quantity: QuantitySpec::exact(1),
                optional: true,
                ordered: false,
                default_entity_ids: vec![],
                pin_default_on_auto: false,
            },
            ..req_empty.clone()
        };
        assert!(matches!(
            preflight_request(&req_opt).unwrap(),
            PreflightOutcome::NeedPlayer { .. }
        ));

        // 0 candidates + optional => AutoConfirmed empty
        let req_opt_empty = InteractionRequest {
            payload: InteractionPayload::PickEntities {
                candidates: vec![],
                quantity: QuantitySpec::any(),
                optional: true,
                ordered: false,
                default_entity_ids: vec![],
                pin_default_on_auto: false,
            },
            ..req_empty
        };
        assert_eq!(
            preflight_request(&req_opt_empty).unwrap(),
            PreflightOutcome::AutoConfirmed {
                answer: InteractionAnswer {
                    interaction_id: "pi_1".into(),
                    payload: InteractionAnswerPayload::PickedEntities { entity_ids: vec![] },
                }
            }
        );
    }

    #[test]
    fn pick_entities_validation_catches_duplicates_unknowns_and_bounds() {
        let req = InteractionRequest {
            interaction_id: "pi_2".into(),
            decider_id: "I1".into(),
            prompt: "discard_2".into(),
            bind_key: "discarded".into(),
            deadline_ms: Some(15_000),
            always_prompt: false,
            payload: InteractionPayload::PickEntities {
                candidates: vec![cand("C1"), cand("C2"), cand("C3")],
                quantity: QuantitySpec::exact(2),
                optional: false,
                ordered: false,
                default_entity_ids: vec![],
                pin_default_on_auto: false,
            },
        };
        // Valid 2
        let ok_ans = InteractionAnswer {
            interaction_id: "pi_2".into(),
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["C1".into(), "C3".into()],
            },
        };
        assert!(validate_answer(&req, &ok_ans).is_ok());

        // Stale id
        let stale = InteractionAnswer {
            interaction_id: "pi_old".into(),
            ..ok_ans.clone()
        };
        assert!(matches!(
            validate_answer(&req, &stale),
            Err(InteractionError::StaleInteractionId { .. })
        ));

        // Duplicate
        let dup = InteractionAnswer {
            interaction_id: "pi_2".into(),
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["C1".into(), "C1".into()],
            },
        };
        assert!(matches!(
            validate_answer(&req, &dup),
            Err(InteractionError::DuplicateSelection(_))
        ));

        // Wrong count
        let short = InteractionAnswer {
            interaction_id: "pi_2".into(),
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["C1".into()],
            },
        };
        assert!(matches!(
            validate_answer(&req, &short),
            Err(InteractionError::CountOutOfBounds { min: 2, max: Some(2), got: 1 })
        ));
    }

    #[test]
    fn assign_amounts_validates_caps_floors_and_optional_up_to() {
        // Mandatory assign 3 damage across Guard Dog (cap 2) + Investigator (uncapped, direct min 1)
        let req = InteractionRequest {
            interaction_id: "pi_dmg".into(),
            decider_id: "I1".into(),
            prompt: "assign_damage".into(),
            bind_key: "deal_shares".into(),
            deadline_ms: None,
            always_prompt: false,
            payload: InteractionPayload::AssignAmounts {
                resource_kind: "damage".into(),
                targets: vec![
                    AssignTargetDto {
                        target_id: "dog".into(),
                        label: "Guard Dog".into(),
                        min_amount: 0,
                        max_amount: Some(2),
                    },
                    AssignTargetDto {
                        target_id: "I1".into(),
                        label: "Roland".into(),
                        min_amount: 1,
                        max_amount: None,
                    },
                ],
                quantity: QuantitySpec::exact(3),
                optional: false,
                group_totals: BTreeMap::new(),
            },
        };
        assert!(matches!(
            preflight_request(&req).unwrap(),
            PreflightOutcome::NeedPlayer { .. }
        ));

        // Valid: 2 on dog, 1 on Roland
        let mut alloc = BTreeMap::new();
        alloc.insert("dog".into(), 2);
        alloc.insert("I1".into(), 1);
        assert!(validate_answer(
            &req,
            &InteractionAnswer {
                interaction_id: "pi_dmg".into(),
                payload: InteractionAnswerPayload::AssignedAmounts {
                    allocations: alloc.clone()
                },
            }
        )
        .is_ok());

        // Exceeds dog cap (3 on dog)
        let mut bad_cap = BTreeMap::new();
        bad_cap.insert("dog".into(), 3);
        assert!(matches!(
            validate_answer(
                &req,
                &InteractionAnswer {
                    interaction_id: "pi_dmg".into(),
                    payload: InteractionAnswerPayload::AssignedAmounts {
                        allocations: bad_cap
                    },
                }
            ),
            Err(InteractionError::TargetAmountOutOfBounds { .. })
        ));

        // Violates Roland direct floor (0 on Roland, 2 on dog -> sum 2 != 3 and floor violated)
        let mut bad_floor = BTreeMap::new();
        bad_floor.insert("dog".into(), 2);
        assert!(validate_answer(
            &req,
            &InteractionAnswer {
                interaction_id: "pi_dmg".into(),
                payload: InteractionAnswerPayload::AssignedAmounts {
                    allocations: bad_floor
                },
            }
        )
        .is_err());

        // Auto-answer produces a valid answer under every AutoChoiceMode!
        for mode in [
            AutoChoiceMode::Ask,
            AutoChoiceMode::RegistrationOrder,
            AutoChoiceMode::Random,
        ] {
            let a = auto_answer(&req, mode, 99).unwrap();
            assert!(validate_answer(&req, &a).is_ok());
        }

        // Optional up_to 5 (01684 I've had worse...) never auto-confirms non-empty, allows 0 or <= 5
        let req_01684 = InteractionRequest {
            interaction_id: "pi_01684".into(),
            decider_id: "I1".into(),
            prompt: "cancel_damage_horror".into(),
            bind_key: "cancel_shares".into(),
            deadline_ms: None,
            always_prompt: false,
            payload: InteractionPayload::AssignAmounts {
                resource_kind: "cancel_damage_horror".into(),
                targets: vec![AssignTargetDto {
                    target_id: "leg_1".into(),
                    label: "2 damage on Roland".into(),
                    min_amount: 0,
                    max_amount: Some(2),
                }],
                quantity: QuantitySpec::up_to(5),
                optional: true,
                group_totals: BTreeMap::new(),
            },
        };
        assert!(matches!(
            preflight_request(&req_01684).unwrap(),
            PreflightOutcome::NeedPlayer { .. }
        ));
        let auto_01684 = auto_answer(&req_01684, AutoChoiceMode::Random, 7).unwrap();
        assert_eq!(
            auto_01684.payload,
            InteractionAnswerPayload::AssignedAmounts {
                allocations: BTreeMap::new()
            }
        );
    }

    #[test]
    fn windows_auto_close_when_empty_and_validate_enabled_entries() {
        let empty_win = InteractionRequest {
            interaction_id: "pi_win0".into(),
            decider_id: "I1".into(),
            prompt: "response_window".into(),
            bind_key: String::new(),
            deadline_ms: Some(10_000),
            always_prompt: false,
            payload: InteractionPayload::ResponseWindow {
                window_id: "rw_1".into(),
                timing_label: "after_investigate".into(),
                entries: vec![WindowEntryDto {
                    entry_id: "e_dis".into(),
                    card_id: "c1".into(),
                    ability_id: "01533:reaction:0".into(),
                    kind: "reaction".into(),
                    label: "Milan".into(),
                    action_cost: 0,
                    resource_cost: 0,
                    enabled: false,
                    disabled_reason: "limit_reached".into(),
                }],
                can_pass: true,
            },
        };
        assert_eq!(
            preflight_request(&empty_win).unwrap(),
            PreflightOutcome::AutoConfirmed {
                answer: InteractionAnswer {
                    interaction_id: "pi_win0".into(),
                    payload: InteractionAnswerPayload::ResponseWindowChoice { entry_id: None },
                }
            }
        );

        let open_win = InteractionRequest {
            interaction_id: "pi_win1".into(),
            decider_id: "I1".into(),
            prompt: "action_window".into(),
            bind_key: String::new(),
            deadline_ms: None,
            always_prompt: false,
            payload: InteractionPayload::PlayerWindow {
                window_id: "pw_1".into(),
                window_kind: "investigation_action".into(),
                entries: vec![
                    WindowEntryDto {
                        entry_id: "act_inv".into(),
                        card_id: String::new(),
                        ability_id: "action:investigate".into(),
                        kind: "basic_action".into(),
                        label: "Investigate".into(),
                        action_cost: 1,
                        resource_cost: 0,
                        enabled: true,
                        disabled_reason: String::new(),
                    },
                    WindowEntryDto {
                        entry_id: "play_45".into(),
                        card_id: "c45".into(),
                        ability_id: "01516:play:0".into(),
                        kind: "play".into(),
                        label: ".45 Automatic".into(),
                        action_cost: 1,
                        resource_cost: 4,
                        enabled: false,
                        disabled_reason: "not_enough_resources".into(),
                    },
                ],
                can_pass: true,
            },
        };
        assert!(matches!(
            preflight_request(&open_win).unwrap(),
            PreflightOutcome::NeedPlayer { .. }
        ));
        // Picking disabled entry rejected
        assert!(matches!(
            validate_answer(
                &open_win,
                &InteractionAnswer {
                    interaction_id: "pi_win1".into(),
                    payload: InteractionAnswerPayload::PlayerWindowChoice {
                        entry_id: Some("play_45".into()),
                    },
                }
            ),
            Err(InteractionError::DisabledOption(_))
        ));
        // Picking enabled entry accepted
        assert!(validate_answer(
            &open_win,
            &InteractionAnswer {
                interaction_id: "pi_win1".into(),
                payload: InteractionAnswerPayload::PlayerWindowChoice {
                    entry_id: Some("act_inv".into()),
                },
            }
        )
        .is_ok());
    }

    #[test]
    fn project_view_state_summarizes_board_locations_investigators_and_pending() {
        let mut cards = BTreeMap::new();
        cards.insert(
            "loc_study".into(),
            Card {
                id: "loc_study".into(),
                definition_id: "01111".into(),
                card_type: CardType::Location,
                face: Face::A,
                connections: vec!["loc_hall".into()],
                ..Card::default()
            },
        );
        cards.insert(
            "I1".into(),
            Card {
                id: "I1".into(),
                definition_id: "01501".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "I1".into(),
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "at_study".into(),
            Region {
                id: "at_study".into(),
                shape: RegionShape::Flat,
                host_card_id: "loc_study".into(),
                place: "at".into(),
                card_ids: vec!["I1".into()],
                ..Region::default()
            },
        );
        let mut study_tokens = BTreeMap::new();
        study_tokens.insert("clue".into(), 2);
        regions.insert(
            "tok_study".into(),
            Region {
                id: "tok_study".into(),
                host_card_id: "loc_study".into(),
                place: "tokens".into(),
                token_stacks: study_tokens,
                ..Region::default()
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
            gen: 5,
            ..Snapshot::default()
        };
        let view = project_view_state(&snap, None);
        assert_eq!(view.gen, 5);
        assert_eq!(view.locations.len(), 1);
        assert_eq!(view.locations[0].clues, 2);
        assert_eq!(view.locations[0].card_ids_here, vec!["I1"]);
        assert_eq!(view.investigators.len(), 1);
        assert_eq!(view.investigators[0].location_id, "loc_study");
        assert_eq!(view.investigators[0].actions_remaining, 3);
    }
}
