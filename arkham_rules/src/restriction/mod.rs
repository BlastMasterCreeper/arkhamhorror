//! RESTRICTION keyword elements (06 §3.2.5 C1).
//!
//! Keywords expand into lasting elements; runtime gates read elements — not
//! keyword strings. Peril already registers in encounter G2; Massive/Aloof
//! auto-engage live under [`crate::engage`]. This module covers:
//! - Aloof Divert（禁自动交战）+ **GuardIntent Attack**（禁作 Attack 目标；读 `legal`）
//! - Unique **硬拦 Divert**：仅打出/触发能力的**入场直接效果**（支援打出默认＝进玩家区域）
//! - Permanent LeavePlay **GuardIntent** only (no empty Divert flag)
//! - Hidden：E2/G4 **Divert** + LeaveHand Guard + as-if Proposition
//!
//! Unique 分轨（prefs）:
//! 1. **硬拦 Divert** — 打出 / 触发能力的入场直接效果同名冲突 → 不执行该入场效果后续、
//!    留 limbo → limbo_cleanup. 非 validity Forbid.
//! 2. **入场碰撞 LISTENER** — Forced / 剧本 / 遭遇等非硬拦入场：[`OnTiming`] LISTENER
//!    （[`TIMING_ENTER_PLAY`]）→ [`zone_move_with_unique_listeners`] 与入场 **同时组**弃旧
//!    （锚 90052）。**豁免 permanent 同名**（不与 LeavePlay 撞车）。
//! 3. **永久独特 setup 溢出**（03308 / 戎银币）— [`resolve_unique_permanent_setup`]：
//!    只留一张进场，其余 [`PLACE_UNIQUE_OVERFLOW`]（不进场/不洗库/不 limbo）。
//!
//! Set-aside is not one flat bin (01 OQ-01-04): Bonded keeps `WHILE_SET_ASIDE` +
//! host bond on its own place; unique-permanent overflow uses
//! [`PLACE_UNIQUE_OVERFLOW`] — no bonded relation.

use std::collections::BTreeMap;

use crate::characteristic::{
    has_effective_keyword, BlankTable, DefinitionTable,
};
use crate::choice::{pick_one, AutoChoiceMode};
use crate::intent::{commit, Intent};
use crate::legal::{legal, GuardedAct, LegalVerdict};
use crate::world::{
    Card, CardType, DirectivePayload, GatePayload, GuardPolarity, InfoShell, ListenerPayload,
    Policy, PolicyBody, Relation, RelationBody, Snapshot, Subject,
};
use crate::zone::leave_play_cleanup_intents;

/// LISTENER timing: generalized move filtered to enter-play (场外→场上).
pub const TIMING_ENTER_PLAY: &str = "enter_play";

/// LISTENER composition id: simultaneous discard of other unique same title.
pub const COMPOSITION_UNIQUE_TITLE_COLLISION: &str = "unique_title_collision_discard";

/// Generic set-aside place label (Bonded / scenario piles — **not** unique overflow).
pub const PLACE_SET_ASIDE: &str = "set_aside";

/// Owner set-aside **subtype**: unique permanent that lost setup enter-play race
/// (FAQ 03308). Out of play; still deck membership; **no** Bonded host link.
pub const PLACE_UNIQUE_OVERFLOW: &str = "set_aside_unique_overflow";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestrictionError {
    Commit(crate::intent::CommitError),
    MissingRegion(String),
    MissingCard(String),
}

fn place_counts_in_play(place: &str) -> bool {
    // Mirror [`crate::zone::place_is_in_play`] — avoid zone↔restriction cycle.
    matches!(
        place,
        "play" | "play_area" | "threat_area" | "attached" | "on" | "current_agenda" | "current_act"
    )
}

/// Keyword Aloof Divert present (禁自动交战 presence; not the Attack Guard).
pub fn is_aloof(snap: &Snapshot, enemy_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::Aloof { subject_id },
        } => subject_id == enemy_id,
        _ => false,
    })
}

fn has_attack_target_guard(snap: &Snapshot, enemy_id: &str) -> bool {
    legal(
        &snap.data,
        &GuardedAct::Attack {
            actor_id: enemy_id.into(),
        },
    ) == LegalVerdict::Forbid
}

/// Enemy engaged with **any** investigator (Grimoire Aloof attack clause).
fn enemy_engaged_with_anyone(snap: &Snapshot, enemy_id: &str) -> bool {
    snap.data.facts.relations.values().any(|r| match &r.body {
        RelationBody::Engagement {
            enemy_id: e,
            ..
        } => e == enemy_id,
        RelationBody::HiddenAsIfBearer { .. } => false,
    })
}

/// Register Aloof: Divert（禁自动交战）+ GuardIntent Restrict Attack（禁作 Attack 目标）.
///
/// Fight 行动无目标轴；目标禁令只在 Attack settle / `legal`（prefs 2026-12-08）.
pub fn register_aloof(
    snap: Snapshot,
    enemy_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, RestrictionError> {
    let enemy_id = enemy_id.into();
    let policy_id = policy_id.into();
    let source_card_id = source_card_id.into();
    let mut intents: Vec<Intent> = Vec::new();
    if !is_aloof(&snap, &enemy_id) {
        intents.push(Intent::ConstraintInsert {
            policy: Policy {
                shell: InfoShell {
                    id: policy_id,
                    source_card_id: source_card_id.clone(),
                    subject: Subject::Bound {
                        card_id: enemy_id.clone(),
                    },
                    lifetime: "while_in_play".into(),
                    bound_id: String::new(),
                },
                body: PolicyBody::DivertFlow {
                    divert: DirectivePayload::Aloof {
                        subject_id: enemy_id.clone(),
                    },
                },
            },
        });
    }
    if !has_attack_target_guard(&snap, &enemy_id) {
        intents.push(Intent::ConstraintInsert {
            policy: Policy {
                shell: InfoShell {
                    id: format!("aloof_attack:{enemy_id}"),
                    source_card_id,
                    subject: Subject::Bound {
                        card_id: enemy_id.clone(),
                    },
                    lifetime: "while_in_play".into(),
                    bound_id: String::new(),
                },
                body: PolicyBody::GuardIntent {
                    polarity: GuardPolarity::Restrict,
                    gate: GatePayload::Attack {
                        subject_id: enemy_id,
                    },
                },
            },
        });
    }
    if intents.is_empty() {
        return Ok(snap);
    }
    let (next, _) = commit(snap, &intents).map_err(RestrictionError::Commit)?;
    Ok(next)
}

/// Unengaged enemy cannot be an **Attack target** — reads Attack **GuardIntent**
/// via [`legal`], not Divert `is_aloof`.
///
/// Matching set: Attack whose target is this enemy **while** not engaged with
/// any investigator (Grimoire). Engagement short-circuit is set membership;
/// forbid payload is Guard. Not Fight-action validity (Fight 无目标轴).
pub fn forbids_attack_target(snap: &Snapshot, enemy_id: &str) -> bool {
    if enemy_engaged_with_anyone(snap, enemy_id) {
        return false;
    }
    legal(
        &snap.data,
        &GuardedAct::Attack {
            actor_id: enemy_id.into(),
        },
    ) == LegalVerdict::Forbid
}

/// Mount-layer: keyword `permanent` → LeavePlay **GuardIntent** only.
/// No Divert — Permanent has no flow-divert semantics (prefs: payload must mean something).
pub fn mount_permanent_keyword(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> Result<Snapshot, RestrictionError> {
    if !has_effective_keyword(&snap.data, defs, blanks, card_id, "permanent") {
        return Ok(snap);
    }
    register_permanent(snap, card_id, format!("permanent:{card_id}"), card_id)
}

/// Register Permanent LeavePlay **GuardIntent** (cannot leave play). No Divert flag.
pub fn register_permanent(
    snap: Snapshot,
    card_id: impl Into<String>,
    _policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, RestrictionError> {
    let card_id = card_id.into();
    let source_card_id = source_card_id.into();
    if forbids_leave_play(&snap, &card_id) {
        return Ok(snap);
    }
    let policy = Policy {
        shell: InfoShell {
            id: format!("permanent_leave_play:{card_id}"),
            source_card_id,
            subject: Subject::Bound {
                card_id: card_id.clone(),
            },
            lifetime: "while_in_play".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::GuardIntent {
            polarity: GuardPolarity::Restrict,
            gate: GatePayload::LeavePlay {
                subject_id: card_id,
            },
        },
    };
    let (next, _) =
        commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(RestrictionError::Commit)?;
    Ok(next)
}

/// Cannot leave play — LeavePlay **GuardIntent**.
pub fn forbids_leave_play(snap: &Snapshot, card_id: &str) -> bool {
    legal(
        &snap.data,
        &GuardedAct::LeavePlay {
            actor_id: card_id.into(),
        },
    ) == LegalVerdict::Forbid
}

/// Hidden E2/G4 **DivertFlow** mounted — skip public reveal / G4 spawn divert.
///
/// Not a keyword-presence flag. Leave-hand uses [`forbids_leave_hand`]; as-if uses Proposition.
pub fn diverts_hidden_encounter(snap: &Snapshot, card_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::Hidden { subject_id },
        } => subject_id == card_id,
        _ => false,
    })
}

/// Register Hidden keyword elements (packed; each payload has real semantics):
/// - [`DirectivePayload::Hidden`] Divert — E2 skip public reveal / G4 skip spawn
/// - GuardIntent Restrict + LeaveHand — cannot leave hand
/// - (caller) as-if Proposition via [`commit_hidden_enter_hand`]
///
/// Lifetime `while_hidden_in_hand`. Base rules never read the keyword string.
pub fn register_hidden(
    snap: Snapshot,
    card_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, RestrictionError> {
    let card_id = card_id.into();
    let policy_id = policy_id.into();
    let source_card_id = source_card_id.into();
    let mut intents: Vec<Intent> = Vec::new();
    if !diverts_hidden_encounter(&snap, &card_id) {
        intents.push(Intent::ConstraintInsert {
            policy: Policy {
                shell: InfoShell {
                    id: policy_id.clone(),
                    source_card_id: source_card_id.clone(),
                    subject: Subject::Bound {
                        card_id: card_id.clone(),
                    },
                    lifetime: "while_hidden_in_hand".into(),
                    bound_id: String::new(),
                },
                body: PolicyBody::DivertFlow {
                    divert: DirectivePayload::Hidden {
                        subject_id: card_id.clone(),
                    },
                },
            },
        });
    }
    if !forbids_leave_hand(&snap, &card_id) {
        intents.push(Intent::ConstraintInsert {
            policy: Policy {
                shell: InfoShell {
                    id: format!("hidden_leave_hand:{card_id}"),
                    source_card_id: source_card_id.clone(),
                    subject: Subject::Bound {
                        card_id: card_id.clone(),
                    },
                    lifetime: "while_hidden_in_hand".into(),
                    bound_id: String::new(),
                },
                body: PolicyBody::GuardIntent {
                    polarity: GuardPolarity::Restrict,
                    gate: GatePayload::LeaveHand {
                        subject_id: card_id.clone(),
                    },
                },
            },
        });
    }
    if intents.is_empty() {
        return Ok(snap);
    }
    let (next, _) = commit(snap, &intents).map_err(RestrictionError::Commit)?;
    Ok(next)
}

/// Mount-layer: keyword `hidden` → [`register_hidden`] (Divert + LeaveHand Guard).
/// Idempotent per element.
pub fn mount_hidden_keyword(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> Result<Snapshot, RestrictionError> {
    if !has_effective_keyword(&snap.data, defs, blanks, card_id, "hidden") {
        return Ok(snap);
    }
    register_hidden(snap, card_id, format!("hidden:{card_id}"), card_id)
}

/// Cannot leave hand — reads LeaveHand **GuardIntent** (not Hidden Divert).
///
/// Card-text / elimination paths must [`unregister_hidden`] before `zone_move`.
pub fn forbids_leave_hand(snap: &Snapshot, card_id: &str) -> bool {
    legal(
        &snap.data,
        &GuardedAct::LeaveHand {
            actor_id: card_id.into(),
        },
    ) == LegalVerdict::Forbid
}

/// Clear Hidden Divert + LeaveHand Guard + bearer as-if Proposition
/// (card-text expose / legal leave / elimination special case).
pub fn unregister_hidden(
    snap: Snapshot,
    card_id: &str,
) -> Result<Snapshot, RestrictionError> {
    let mut ids: Vec<String> = Vec::new();
    for (id, pol) in &snap.data.constraints.policies {
        match &pol.body {
            PolicyBody::DivertFlow {
                divert: DirectivePayload::Hidden { subject_id },
            } if subject_id == card_id => {
                ids.push(id.clone());
            }
            PolicyBody::GuardIntent {
                polarity: GuardPolarity::Restrict,
                gate: GatePayload::LeaveHand { subject_id },
            } if subject_id == card_id => {
                ids.push(id.clone());
            }
            _ => {}
        }
    }
    for (id, rel) in &snap.data.facts.relations {
        if matches!(
            &rel.body,
            RelationBody::HiddenAsIfBearer { card_id: c, .. } if c == card_id
        ) {
            ids.push(id.clone());
        }
    }
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return Ok(snap);
    }
    let intents: Vec<Intent> = ids
        .into_iter()
        .map(|id| Intent::CompanionRemove { id })
        .collect();
    commit(snap, &intents)
        .map(|(s, _)| s)
        .map_err(RestrictionError::Commit)
}

/// Bearer-scoped ability eligibility on a Hidden card (constant + trigger).
///
/// **Read source** for whether abilities **on** `card_id` may affect / be legal
/// for `bearer_id`. Proposition overlay — not threat_area Placement.
pub fn hidden_ability_legal_for_bearer(
    snap: &Snapshot,
    card_id: &str,
    bearer_id: &str,
) -> bool {
    snap.hidden_ability_legal_for_bearer(card_id, bearer_id)
}

/// E4 secret enter-hand: limbo → hand, controller=drawer, Audience=Controller,
/// Hidden Divert + LeaveHand Guard, [`RelationBody::HiddenAsIfBearer`] Proposition
/// for ability eligibility (constant active + trigger feasibility).
///
/// Audience write is Permission (not CREATED). Placement stays HAND — as-if does
/// **not** overwrite threat_area Placement.
pub fn commit_hidden_enter_hand(
    mut snap: Snapshot,
    card_id: &str,
    drawer_id: &str,
    limbo_region: &str,
    hand_region: &str,
) -> Result<Snapshot, RestrictionError> {
    if !snap.data.board.cards.contains_key(card_id) {
        return Err(RestrictionError::MissingCard(card_id.into()));
    }
    if snap.data.board.regions.get(limbo_region).is_none() {
        return Err(RestrictionError::MissingRegion(limbo_region.into()));
    }
    if snap.data.board.regions.get(hand_region).is_none() {
        return Err(RestrictionError::MissingRegion(hand_region.into()));
    }
    snap = register_hidden(snap, card_id, format!("hidden:{card_id}"), card_id)?;

    let mut intents = vec![
        Intent::MoveCard {
            card_id: card_id.into(),
            from_region: limbo_region.into(),
            to_region: hand_region.into(),
        },
        Intent::SetController {
            card_id: card_id.into(),
            controller_id: drawer_id.into(),
        },
        Intent::SetAudience {
            card_id: card_id.into(),
            audience: crate::world::Audience::Controller,
        },
    ];

    let already = snap.hidden_ability_legal_for_bearer(card_id, drawer_id);
    if !already {
        intents.push(Intent::FactInsert {
            relation: Relation {
                shell: InfoShell {
                    id: format!("hidden_as_if_bearer:{card_id}"),
                    source_card_id: card_id.into(),
                    subject: Subject::Bound {
                        card_id: card_id.into(),
                    },
                    lifetime: "while_hidden_in_hand".into(),
                    bound_id: String::new(),
                },
                body: RelationBody::HiddenAsIfBearer {
                    card_id: card_id.into(),
                    bearer_id: drawer_id.into(),
                },
            },
        });
    }

    commit(snap, &intents)
        .map(|(s, _)| s)
        .map_err(RestrictionError::Commit)
}

fn card_title(snap: &Snapshot, defs: &DefinitionTable, card_id: &str) -> String {
    let Some(card) = snap.data.board.cards.get(card_id) else {
        return String::new();
    };
    if let Some(profile) = defs.get(&card.definition_id) {
        if !profile.title.is_empty() {
            return profile.title.clone();
        }
    }
    card.definition_id.clone()
}

fn card_region_place<'a>(snap: &'a Snapshot, card_id: &str) -> Option<&'a str> {
    for region in snap.data.board.regions.values() {
        if region.card_ids.iter().any(|id| id == card_id) {
            return Some(region.place.as_str());
        }
    }
    None
}

/// Unique **hard-block Divert** mounted on subject (play / trigger enter-effect).
///
/// Only mounted when resolving the **direct enter-play effect** of PLAY_CARD or
/// a player-triggered put-into-play. Conflict → skip that enter package, stay in
/// limbo → limbo cleanup. Not for Forced/scenario enter (those → LISTENER rail).
pub fn diverts_unique_title_conflict(snap: &Snapshot, card_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::Unique { subject_id },
        } => subject_id == card_id,
        _ => false,
    })
}

/// Mount Unique hard-block Divert when keyword `unique` (mount may read keyword).
/// Call **only** from play / trigger **enter-effect** paths — not expand /
/// Forced attach / scenario put / encounter displace.
pub fn mount_unique_keyword(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> Result<Snapshot, RestrictionError> {
    if !has_effective_keyword(&snap.data, defs, blanks, card_id, "unique") {
        return Ok(snap);
    }
    if diverts_unique_title_conflict(&snap, card_id) {
        return Ok(snap);
    }
    register_unique(snap, card_id, format!("unique:{card_id}"), card_id)
}

/// Register Unique hard-block Divert for play/trigger enter-effect conflict.
pub fn register_unique(
    snap: Snapshot,
    card_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, RestrictionError> {
    let card_id = card_id.into();
    if diverts_unique_title_conflict(&snap, &card_id) {
        return Ok(snap);
    }
    let policy = Policy {
        shell: InfoShell {
            id: policy_id.into(),
            source_card_id: source_card_id.into(),
            subject: Subject::Bound {
                card_id: card_id.clone(),
            },
            lifetime: "while_card".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::DivertFlow {
            divert: DirectivePayload::Unique {
                subject_id: card_id,
            },
        },
    };
    let (next, _) =
        commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(RestrictionError::Commit)?;
    Ok(next)
}

/// Printed / effective `unique` on a card (characteristic scan for title occupancy).
///
/// Used to find in-play unique titles for player-bring conflict and encounter
/// displace — **not** the limbo Divert gate. Forced-entered uniques have no
/// Unique Divert but still occupy the title.
fn card_is_unique(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> bool {
    has_effective_keyword(&snap.data, defs, blanks, card_id, "unique")
}

/// Other in-play unique card with the same title (if any).
pub fn unique_copy_in_play(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    title: &str,
    except_card_id: Option<&str>,
) -> Option<String> {
    if title.is_empty() {
        return None;
    }
    let mut ids: Vec<String> = snap.data.board.cards.keys().cloned().collect();
    ids.sort();
    for id in ids {
        if except_card_id == Some(id.as_str()) {
            continue;
        }
        let Some(place) = card_region_place(snap, &id) else {
            continue;
        };
        if !place_counts_in_play(place) {
            continue;
        }
        if !card_is_unique(snap, defs, blanks, &id) {
            continue;
        }
        if card_title(snap, defs, &id) == title {
            return Some(id);
        }
    }
    None
}

/// Whether Unique **hard-block Divert** should fire for the enter-effect subject
/// (Divert mounted on this play/trigger path ∧ same unique title already in play).
///
/// Only call from PLAY_CARD / player-triggered put-into-play Resolve of the
/// **direct enter-play effect** — never Forced attach / scenario put. Not a
/// validity Forbid. Call [`mount_unique_keyword`] first on the subject.
pub fn blocks_unique_enter_play(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    entering_card_id: &str,
) -> bool {
    if !diverts_unique_title_conflict(snap, entering_card_id) {
        return false;
    }
    let title = card_title(snap, defs, entering_card_id);
    unique_copy_in_play(snap, defs, blanks, &title, Some(entering_card_id)).is_some()
}

/// Player-side card for Unique conflict (Asset/Event/Skill; not encounter-owned).
pub fn is_unique_player_side(card: &Card) -> bool {
    matches!(
        card.card_type,
        CardType::Asset | CardType::Event | CardType::Skill
    ) && !matches!(card.owner_id.as_str(), "encounter" | "scenario")
}

/// Encounter-side card for Unique displace (Enemy/Treachery/Location, or
/// scenario-owned story Asset/Event/Skill).
pub fn is_unique_encounter_side(card: &Card) -> bool {
    match card.card_type {
        CardType::Enemy | CardType::Treachery | CardType::Location => true,
        CardType::Asset | CardType::Event | CardType::Skill => {
            matches!(card.owner_id.as_str(), "encounter" | "scenario")
        }
        _ => false,
    }
}

fn card_region_id<'a>(snap: &'a Snapshot, card_id: &str) -> Option<&'a str> {
    for (rid, region) in &snap.data.board.regions {
        if region.card_ids.iter().any(|id| id == card_id) {
            return Some(rid.as_str());
        }
    }
    None
}

/// In-play unique **player** copy with the same title (for encounter displace).
pub fn unique_player_copy_in_play(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    title: &str,
    except_card_id: Option<&str>,
) -> Option<String> {
    if title.is_empty() {
        return None;
    }
    let mut ids: Vec<String> = snap.data.board.cards.keys().cloned().collect();
    ids.sort();
    for id in ids {
        if except_card_id == Some(id.as_str()) {
            continue;
        }
        let Some(card) = snap.data.board.cards.get(&id) else {
            continue;
        };
        if !is_unique_player_side(card) {
            continue;
        }
        let Some(place) = card_region_place(snap, &id) else {
            continue;
        };
        if !place_counts_in_play(place) {
            continue;
        }
        if !card_is_unique(snap, defs, blanks, &id) {
            continue;
        }
        if card_title(snap, defs, &id) == title {
            return Some(id);
        }
    }
    None
}

/// Owner's player discard region (place=`discard`) — not limbo, not unique overflow.
pub fn player_discard_region_id(snap: &Snapshot, card: &Card) -> Option<String> {
    if !card.owner_id.is_empty() {
        if let Some(r) = snap.region_for_player_place(&card.owner_id, "discard") {
            return Some(r.id.clone());
        }
    }
    if !card.controller_id.is_empty() {
        if let Some(id) = snap.region_id_for_place(&card.controller_id, "discard") {
            return Some(id.clone());
        }
    }
    snap.data
        .board
        .regions
        .values()
        .find(|r| {
            r.place == "discard"
                && ((!card.owner_id.is_empty() && r.host_player_id == card.owner_id)
                    || (!card.controller_id.is_empty() && r.host_card_id == card.controller_id))
        })
        .map(|r| r.id.clone())
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UniqueDisplaceReport {
    pub entered: bool,
    /// Player unique discarded simultaneously (if any).
    pub discarded_player_id: Option<String>,
    pub discard_region: Option<String>,
}

/// Zone move into play with Unique title-collision LISTENER (Grimoire RR / 90052).
///
/// Mounts enter-collision LISTENER on `entering`, then
/// [`crate::zone::zone_move_with_unique_listeners`]: enter ∥ discard other unique
/// same title (+ leave-play cleanup). Never limbo Divert; never
/// [`PLACE_UNIQUE_OVERFLOW`]. **Skips** when the in-play copy is permanent
/// ([`forbids_leave_play`]) — permanent unique conflicts use setup overflow.
pub fn enter_play_with_unique_displace(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    entering_card_id: &str,
    from_region: &str,
    to_region: &str,
) -> Result<(Snapshot, UniqueDisplaceReport), RestrictionError> {
    let snap = mount_unique_collision_listener(snap, defs, blanks, entering_card_id)?;
    let (next, zone_rep) = crate::zone::zone_move_with_unique_listeners(
        snap,
        entering_card_id,
        from_region,
        to_region,
        None,
        defs,
        blanks,
    )
    .map_err(|e| match e {
        crate::zone::ZoneError::MissingCard(id) => RestrictionError::MissingCard(id),
        crate::zone::ZoneError::MissingRegion(id) => RestrictionError::MissingRegion(id),
        crate::zone::ZoneError::Commit(c) => RestrictionError::Commit(c),
        other => RestrictionError::MissingRegion(format!("zone_move:{other:?}")),
    })?;
    Ok((
        next,
        UniqueDisplaceReport {
            entered: zone_rep.moved && zone_rep.enter_play,
            discarded_player_id: zone_rep.unique_collision_discarded,
            discard_region: zone_rep.unique_collision_discard_region,
        },
    ))
}

/// Expand RESTRICTION keywords on enter-play / setup (not Peril — that is G2).
///
/// - enemy `aloof` → [`register_aloof`] (Divert + Attack Guard)
/// - any `permanent` → [`mount_permanent_keyword`] (LeavePlay Guard only)
/// - `hidden` → [`mount_hidden_keyword`] (E2/G4 Divert + LeaveHand Guard)
/// - `unique` → [`mount_unique_collision_listener`] (enter-collision LISTENER;
///   **not** hard-block Divert — that mounts only on play/trigger enter-effect)
///
/// **Whitelist**: expand/mount may read keyword strings; runtime gates read
/// meaningful Divert/Guard/Proposition only — never empty presence flags.
pub fn expand_restriction_keywords(
    mut snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> Result<Snapshot, RestrictionError> {
    if has_effective_keyword(&snap.data, defs, blanks, card_id, "aloof") && !is_aloof(&snap, card_id)
    {
        snap = register_aloof(snap, card_id, format!("aloof:{card_id}"), card_id)?;
    }
    snap = mount_permanent_keyword(snap, defs, blanks, card_id)?;
    snap = mount_hidden_keyword(snap, defs, blanks, card_id)?;
    snap = mount_unique_collision_listener(snap, defs, blanks, card_id)?;
    Ok(snap)
}

/// Whether Unique enter-collision **LISTENER** is mounted on `card_id`.
pub fn listens_unique_enter_collision(snap: &Snapshot, card_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| {
        let subject_ok = match &p.shell.subject {
            Subject::Bound { card_id: sid } => sid == card_id,
            _ => false,
        };
        if !subject_ok {
            return false;
        }
        matches!(
            &p.body,
            PolicyBody::OnTiming {
                on_timing: ListenerPayload { timing, composition }
            } if timing == TIMING_ENTER_PLAY
                && composition == COMPOSITION_UNIQUE_TITLE_COLLISION
        )
    })
}

/// Mount Unique title-collision LISTENER (Registration `OnTiming`). Idempotent.
/// Mount-layer may read keyword `unique`. **Not** the hard-block Divert.
pub fn mount_unique_collision_listener(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> Result<Snapshot, RestrictionError> {
    if !has_effective_keyword(&snap.data, defs, blanks, card_id, "unique") {
        return Ok(snap);
    }
    if listens_unique_enter_collision(&snap, card_id) {
        return Ok(snap);
    }
    let policy = Policy {
        shell: InfoShell {
            id: format!("unique_collision:{card_id}"),
            source_card_id: card_id.into(),
            subject: Subject::Bound {
                card_id: card_id.into(),
            },
            lifetime: "while_card".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::OnTiming {
            on_timing: ListenerPayload {
                timing: TIMING_ENTER_PLAY.into(),
                composition: COMPOSITION_UNIQUE_TITLE_COLLISION.into(),
            },
        },
    };
    let (next, _) =
        commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(RestrictionError::Commit)?;
    Ok(next)
}

/// Discard-region for Unique collision leave (player discard, else any discard).
fn unique_collision_discard_region(snap: &Snapshot, card: &Card) -> Option<String> {
    if let Some(id) = player_discard_region_id(snap, card) {
        return Some(id);
    }
    snap.data
        .board
        .regions
        .values()
        .find(|r| r.place == "discard")
        .map(|r| r.id.clone())
}

/// Simultaneous intents: discard other in-play unique same title (+ leave cleanup).
///
/// **Permanent exemption** (prefs): if the other copy [`forbids_leave_play`], or
/// the entering card is permanent, return empty — permanent unique conflicts are
/// resolved by [`resolve_unique_permanent_setup`] overflow before enter, not by
/// LISTENER discard (avoids LeavePlay clash). Empty also when LISTENER absent
/// or no conflicting copy.
pub fn unique_title_collision_discard_intents(
    snap: &Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    entering_card_id: &str,
) -> Result<(Vec<Intent>, Option<String>, Option<String>), RestrictionError> {
    if !listens_unique_enter_collision(snap, entering_card_id) {
        return Ok((Vec::new(), None, None));
    }
    // Permanent ↔ LeavePlay: do not LISTENER-discard permanent same title.
    if forbids_leave_play(snap, entering_card_id) {
        return Ok((Vec::new(), None, None));
    }
    let title = card_title(snap, defs, entering_card_id);
    let Some(other_id) =
        unique_copy_in_play(snap, defs, blanks, &title, Some(entering_card_id))
    else {
        return Ok((Vec::new(), None, None));
    };
    if forbids_leave_play(snap, &other_id) {
        return Ok((Vec::new(), None, None));
    }
    let other = snap
        .data
        .board
        .cards
        .get(&other_id)
        .cloned()
        .ok_or_else(|| RestrictionError::MissingCard(other_id.clone()))?;
    let from_play = card_region_id(snap, &other_id)
        .ok_or_else(|| RestrictionError::MissingRegion(format!("region_of:{other_id}")))?
        .to_string();
    let discard = unique_collision_discard_region(snap, &other).ok_or_else(|| {
        RestrictionError::MissingRegion(format!("unique_collision_discard:{other_id}"))
    })?;
    let mut intents = vec![Intent::MoveCard {
        card_id: other_id.clone(),
        from_region: from_play,
        to_region: discard.clone(),
    }];
    let (cleanup, _) = leave_play_cleanup_intents(snap, &other_id, Some(&discard));
    intents.extend(cleanup);
    Ok((intents, Some(other_id), Some(discard)))
}

/// Legacy seam name — prefer [`crate::zone::zone_move_with_unique_listeners`] so
/// discard shares the enter Simultaneous package (prefs). No sequential discard.
pub fn after_unique_enter_collision_listener_hook(
    snap: Snapshot,
    _defs: &DefinitionTable,
    _blanks: Option<&BlankTable>,
    _entered_card_id: &str,
) -> Snapshot {
    snap
}

/// One unique-permanent candidate at setup (not yet in play).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniquePermanentOffer {
    pub card_id: String,
    pub from_region: String,
    /// Owner play area region id.
    pub play_region: String,
    /// Owner region whose `place` is [`PLACE_UNIQUE_OVERFLOW`] (not Bonded set-aside).
    pub overflow_region: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UniquePermanentSetupReport {
    pub entered_play: Vec<String>,
    /// Card ids moved to [`PLACE_UNIQUE_OVERFLOW`].
    pub overflow_set_aside: Vec<String>,
    pub titles_resolved: Vec<String>,
}

/// Setup: resolve unique permanents that would enter play together (FAQ 03308).
///
/// Per title: if a copy is already in play → all offers for that title go to
/// [`PLACE_UNIQUE_OVERFLOW`]. Else pick one ([`AutoChoiceMode`]; lead/ask
/// breaks ties) into play + Permanent Register; remaining → owner unique-overflow
/// set-aside (not deck, not limbo, **not** Bonded `set_aside`).
pub fn resolve_unique_permanent_setup(
    mut snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    offers: &[UniquePermanentOffer],
    mode: AutoChoiceMode,
    seed: u64,
    ask: Option<&dyn Fn(&[String]) -> String>,
) -> Result<(Snapshot, UniquePermanentSetupReport), RestrictionError> {
    let mut report = UniquePermanentSetupReport::default();
    // title → offers that are unique∧permanent
    let mut by_title: BTreeMap<String, Vec<&UniquePermanentOffer>> = BTreeMap::new();
    for offer in offers {
        if !snap.data.board.cards.contains_key(&offer.card_id) {
            return Err(RestrictionError::MissingCard(offer.card_id.clone()));
        }
        // Setup overflow FAQ — not player-bring limbo Divert. Characteristic unique
        // + Permanent LeavePlay Guard (mount may read keywords).
        snap = mount_permanent_keyword(snap, defs, blanks, &offer.card_id)?;
        if !card_is_unique(&snap, defs, blanks, &offer.card_id)
            || !forbids_leave_play(&snap, &offer.card_id)
        {
            continue;
        }
        let title = card_title(&snap, defs, &offer.card_id);
        by_title.entry(title).or_default().push(offer);
    }

    for (title, group) in by_title {
        report.titles_resolved.push(title.clone());
        let already = unique_copy_in_play(&snap, defs, blanks, &title, None);
        if already.is_some() {
            for offer in &group {
                snap = move_to_unique_overflow(snap, offer)?;
                report.overflow_set_aside.push(offer.card_id.clone());
            }
            continue;
        }
        let ids: Vec<String> = group.iter().map(|o| o.card_id.clone()).collect();
        let chosen = if ids.len() == 1 {
            ids[0].clone()
        } else {
            pick_one(&ids, mode, seed, ask)
        };
        for offer in &group {
            if offer.card_id == chosen {
                snap = move_to_region(snap, &offer.card_id, &offer.from_region, &offer.play_region)?;
                snap = register_permanent(
                    snap,
                    &offer.card_id,
                    format!("permanent:{}", offer.card_id),
                    &offer.card_id,
                )?;
                report.entered_play.push(offer.card_id.clone());
            } else {
                snap = move_to_unique_overflow(snap, offer)?;
                report.overflow_set_aside.push(offer.card_id.clone());
            }
        }
    }
    Ok((snap, report))
}

fn move_to_unique_overflow(
    snap: Snapshot,
    offer: &UniquePermanentOffer,
) -> Result<Snapshot, RestrictionError> {
    let region = snap
        .data
        .board
        .regions
        .get(&offer.overflow_region)
        .ok_or_else(|| RestrictionError::MissingRegion(offer.overflow_region.clone()))?;
    if region.place != PLACE_UNIQUE_OVERFLOW {
        return Err(RestrictionError::MissingRegion(format!(
            "{}: expected place={PLACE_UNIQUE_OVERFLOW}, got {}",
            offer.overflow_region, region.place
        )));
    }
    move_to_region(
        snap,
        &offer.card_id,
        &offer.from_region,
        &offer.overflow_region,
    )
}

fn move_to_region(
    snap: Snapshot,
    card_id: &str,
    from_region: &str,
    to_region: &str,
) -> Result<Snapshot, RestrictionError> {
    if snap.data.board.regions.get(from_region).is_none() {
        return Err(RestrictionError::MissingRegion(from_region.into()));
    }
    if snap.data.board.regions.get(to_region).is_none() {
        return Err(RestrictionError::MissingRegion(to_region.into()));
    }
    let (next, _) = commit(
        snap,
        &[Intent::MoveCard {
            card_id: card_id.into(),
            from_region: from_region.into(),
            to_region: to_region.into(),
        }],
    )
    .map_err(RestrictionError::Commit)?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::engage::blocks_auto_engage;
    use crate::intent::{engagement_relation, Intent};
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use crate::zone::{zone_move, ZoneError};
    use std::collections::{BTreeMap, BTreeSet};

    fn base_snap() -> Snapshot {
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
            "E1".into(),
            Card {
                id: "E1".into(),
                definition_id: "E1".into(),
                card_type: CardType::Enemy,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "gun".into(),
            Card {
                id: "gun".into(),
                definition_id: "gun_def".into(),
                card_type: CardType::Asset,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "gun2".into(),
            Card {
                id: "gun2".into(),
                definition_id: "gun_def".into(),
                card_type: CardType::Asset,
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
                card_ids: vec!["inv1".into(), "E1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "play".into(),
            Region {
                id: "play".into(),
                place: "play_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["gun".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["gun2".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "discard".into(),
            Region {
                id: "discard".into(),
                place: "discard".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "threat".into(),
            Region {
                id: "threat".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap
    }

    #[test]
    fn hidden_mount_and_bearer_ability_as_if() {
        let mut cards = BTreeMap::new();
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
            "T1".into(),
            Card {
                id: "T1".into(),
                definition_id: "T1".into(),
                card_type: CardType::Treachery,
                face: Face::A,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "limbo".into(),
            Region {
                id: "limbo".into(),
                place: "limbo".into(),
                card_ids: vec!["T1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "threat".into(),
            Region {
                id: "threat".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        let mut defs = DefinitionTable::default();
        defs.insert(
            "T1",
            PrintedProfile {
                keywords: BTreeSet::from(["hidden".into()]),
                ..PrintedProfile::default()
            },
        );
        snap = mount_hidden_keyword(snap, &defs, None, "T1").unwrap();
        assert!(diverts_hidden_encounter(&snap, "T1"));
        snap = commit_hidden_enter_hand(snap, "T1", "inv1", "limbo", "hand").unwrap();
        assert!(hidden_ability_legal_for_bearer(&snap, "T1", "inv1"));
        assert!(!hidden_ability_legal_for_bearer(&snap, "T1", "inv2"));
        // Not Placement into threat.
        assert!(!snap
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"T1".into()));
        assert!(forbids_leave_hand(&snap, "T1"));
        snap = unregister_hidden(snap, "T1").unwrap();
        assert!(!diverts_hidden_encounter(&snap, "T1"));
        assert!(!forbids_leave_hand(&snap, "T1"));
        assert!(!hidden_ability_legal_for_bearer(&snap, "T1", "inv1"));
    }

    #[test]
    fn bare_move_card_leave_hand_blocked_at_commit() {
        use crate::intent::CommitError;
        let mut snap = base_snap();
        snap.data.board.regions.insert(
            "hand".into(),
            crate::world::Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["T1".into()],
                ..crate::world::Region::default()
            },
        );
        snap.data.board.regions.insert(
            "discard".into(),
            crate::world::Region {
                id: "discard".into(),
                place: "discard".into(),
                host_card_id: "inv1".into(),
                ..crate::world::Region::default()
            },
        );
        snap.data.board.cards.insert(
            "T1".into(),
            Card {
                id: "T1".into(),
                definition_id: "T1".into(),
                card_type: CardType::Treachery,
                face: crate::world::Face::A,
                ..Card::default()
            },
        );
        snap = register_hidden(snap, "T1", "hidden:T1", "T1").unwrap();
        let err = commit(
            snap,
            &[Intent::MoveCard {
                card_id: "T1".into(),
                from_region: "hand".into(),
                to_region: "discard".into(),
            }],
        )
        .unwrap_err();
        assert!(matches!(err, CommitError::ForbiddenLeaveHand(id) if id == "T1"));
    }

    #[test]
    fn leave_hand_guard_without_divert_blocks_zone_move() {
        use crate::zone::{zone_move, ZoneError};
        use crate::world::{Board, Card, CardType, Face, Region};

        let mut cards = BTreeMap::new();
        cards.insert(
            "C1".into(),
            Card {
                id: "C1".into(),
                definition_id: "C1".into(),
                card_type: CardType::Event,
                face: Face::A,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["C1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "discard".into(),
            Region {
                id: "discard".into(),
                place: "discard".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        // Guard only — no Hidden Divert.
        let (snap, _) = commit(
            snap,
            &[Intent::ConstraintInsert {
                policy: Policy {
                    shell: InfoShell {
                        id: "leave_only".into(),
                        source_card_id: "C1".into(),
                        subject: Subject::Bound {
                            card_id: "C1".into(),
                        },
                        lifetime: "while_hidden_in_hand".into(),
                        bound_id: String::new(),
                    },
                    body: PolicyBody::GuardIntent {
                        polarity: GuardPolarity::Restrict,
                        gate: GatePayload::LeaveHand {
                            subject_id: "C1".into(),
                        },
                    },
                },
            }],
        )
        .unwrap();
        assert!(!diverts_hidden_encounter(&snap, "C1"));
        assert!(forbids_leave_hand(&snap, "C1"));
        let err = zone_move(snap, "C1", "hand", "discard", None).unwrap_err();
        assert!(matches!(err, ZoneError::ForbiddenLeaveHand(_)));
    }

    #[test]
    fn aloof_blocks_auto_and_unengaged_attack_target() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["aloof".into()]),
                ..PrintedProfile::default()
            },
        );
        let snap = expand_restriction_keywords(base_snap(), &defs, None, "E1").unwrap();
        assert!(is_aloof(&snap, "E1"));
        assert!(blocks_auto_engage(&snap, "E1"));
        assert!(forbids_attack_target(&snap, "E1"));
        assert!(has_attack_target_guard(&snap, "E1"));
        let (engaged, _) = commit(
            snap,
            &[Intent::FactInsert {
                relation: engagement_relation("eng1", "E1", "E1", "inv1"),
            }],
        )
        .unwrap();
        // Guard still mounted; engagement lifts matching-set forbid.
        assert!(has_attack_target_guard(&engaged, "E1"));
        assert!(!forbids_attack_target(&engaged, "E1"));
    }

    #[test]
    fn unique_blocks_second_copy_enter() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        let mut snap = base_snap();
        // In-play copy occupies title by printed unique (no hard-block Divert).
        // Divert mounts only on the play/trigger enter-effect subject (gun2).
        snap = mount_unique_keyword(snap, &defs, None, "gun2").unwrap();
        assert!(diverts_unique_title_conflict(&snap, "gun2"));
        assert!(!diverts_unique_title_conflict(&snap, "gun"));
        assert!(blocks_unique_enter_play(&snap, &defs, None, "gun2"));
        assert!(!blocks_unique_enter_play(&snap, &defs, None, "gun"));
    }

    #[test]
    fn expand_mounts_unique_collision_listener_not_hard_block_divert() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into(), "permanent".into()]),
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        let snap = expand_restriction_keywords(base_snap(), &defs, None, "gun").unwrap();
        assert!(!diverts_unique_title_conflict(&snap, "gun"));
        assert!(listens_unique_enter_collision(&snap, "gun"));
        assert!(forbids_leave_play(&snap, "gun"));
    }

    #[test]
    fn non_play_enter_unique_collision_listener_new_in_old_out() {
        // Forced / framework put: LISTENER rail — new enters, old discarded simultaneous.
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        let mut snap = base_snap();
        snap.data.board.regions.get_mut("hand").unwrap().card_ids.clear();
        snap.data.board.regions.insert(
            "limbo".into(),
            Region {
                id: "limbo".into(),
                place: "limbo".into(),
                card_ids: vec!["gun2".into()],
                limbo_kind: crate::world::LimboKind::Resolving,
                ..Region::default()
            },
        );
        snap = mount_unique_collision_listener(snap, &defs, None, "gun2").unwrap();
        assert!(!blocks_unique_enter_play(&snap, &defs, None, "gun2"));
        assert!(!diverts_unique_title_conflict(&snap, "gun2"));
        let (out, rep) = crate::zone::zone_move_with_unique_listeners(
            snap, "gun2", "limbo", "play", None, &defs, None,
        )
        .unwrap();
        assert!(rep.enter_play);
        assert_eq!(rep.unique_collision_discarded.as_deref(), Some("gun"));
        assert!(out
            .data
            .board
            .regions
            .get("play")
            .unwrap()
            .card_ids
            .contains(&"gun2".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("play")
            .unwrap()
            .card_ids
            .contains(&"gun".into()));
        assert!(out
            .data
            .board
            .regions
            .get("discard")
            .unwrap()
            .card_ids
            .contains(&"gun".into()));
    }

    #[test]
    fn unique_listener_exempts_permanent_same_title_in_play() {
        // Permanent already in play: LISTENER must not discard it (LeavePlay).
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_perm",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into(), "permanent".into()]),
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "gun_copy",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        let mut snap = base_snap();
        snap.data.board.cards.get_mut("gun").unwrap().definition_id = "gun_perm".into();
        snap.data.board.cards.get_mut("gun2").unwrap().definition_id = "gun_copy".into();
        snap = mount_permanent_keyword(snap, &defs, None, "gun").unwrap();
        assert!(forbids_leave_play(&snap, "gun"));
        snap.data.board.regions.get_mut("hand").unwrap().card_ids.clear();
        snap.data.board.regions.insert(
            "limbo".into(),
            Region {
                id: "limbo".into(),
                place: "limbo".into(),
                card_ids: vec!["gun2".into()],
                limbo_kind: crate::world::LimboKind::Resolving,
                ..Region::default()
            },
        );
        snap = mount_unique_collision_listener(snap, &defs, None, "gun2").unwrap();
        let (out, rep) = crate::zone::zone_move_with_unique_listeners(
            snap, "gun2", "limbo", "play", None, &defs, None,
        )
        .unwrap();
        assert!(rep.enter_play);
        assert!(rep.unique_collision_discarded.is_none());
        assert!(out
            .data
            .board
            .regions
            .get("play")
            .unwrap()
            .card_ids
            .contains(&"gun".into()));
        assert!(out
            .data
            .board
            .regions
            .get("play")
            .unwrap()
            .card_ids
            .contains(&"gun2".into()));
    }

    #[test]
    fn unique_allows_when_not_keyword() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        let snap = mount_unique_keyword(base_snap(), &defs, None, "gun2").unwrap();
        assert!(!diverts_unique_title_conflict(&snap, "gun2"));
        assert!(!blocks_unique_enter_play(&snap, &defs, None, "gun2"));
    }

    #[test]
    fn permanent_forbids_leave_play_zone_move() {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                keywords: BTreeSet::from(["permanent".into()]),
                ..PrintedProfile::default()
            },
        );
        let snap = expand_restriction_keywords(base_snap(), &defs, None, "gun").unwrap();
        assert!(forbids_leave_play(&snap, "gun"));
        let err = zone_move(snap, "gun", "play", "discard", None).unwrap_err();
        assert!(matches!(err, ZoneError::ForbiddenLeavePlay(_)));
    }

    fn snap_two_unique_permanents() -> (Snapshot, DefinitionTable) {
        let mut cards = BTreeMap::new();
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
            "inv2".into(),
            Card {
                id: "inv2".into(),
                definition_id: "inv2".into(),
                card_type: CardType::Investigator,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "obol1".into(),
            Card {
                id: "obol1".into(),
                definition_id: "03308".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "obol2".into(),
            Card {
                id: "obol2".into(),
                definition_id: "03308".into(),
                card_type: CardType::Asset,
                owner_id: "P2".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "stage1".into(),
            Region {
                id: "stage1".into(),
                place: "setup_stage".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["obol1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "stage2".into(),
            Region {
                id: "stage2".into(),
                place: "setup_stage".into(),
                host_card_id: "inv2".into(),
                card_ids: vec!["obol2".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "play1".into(),
            Region {
                id: "play1".into(),
                place: "play_area".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "play2".into(),
            Region {
                id: "play2".into(),
                place: "play_area".into(),
                host_card_id: "inv2".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "aside1".into(),
            Region {
                id: "aside1".into(),
                place: PLACE_UNIQUE_OVERFLOW.into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "aside2".into(),
            Region {
                id: "aside2".into(),
                place: PLACE_UNIQUE_OVERFLOW.into(),
                host_card_id: "inv2".into(),
                ..Region::default()
            },
        );
        // Bonded set-aside is a different place — must not be used for overflow.
        regions.insert(
            "bonded1".into(),
            Region {
                id: "bonded1".into(),
                place: PLACE_SET_ASIDE.into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        seats.insert("inv2".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        let mut defs = DefinitionTable::default();
        defs.insert(
            "03308",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into(), "permanent".into()]),
                title: "Charon's Obol".into(),
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    fn obol_offers() -> Vec<UniquePermanentOffer> {
        vec![
            UniquePermanentOffer {
                card_id: "obol1".into(),
                from_region: "stage1".into(),
                play_region: "play1".into(),
                overflow_region: "aside1".into(),
            },
            UniquePermanentOffer {
                card_id: "obol2".into(),
                from_region: "stage2".into(),
                play_region: "play2".into(),
                overflow_region: "aside2".into(),
            },
        ]
    }

    #[test]
    fn unique_permanent_setup_one_play_rest_overflow() {
        let (snap, defs) = snap_two_unique_permanents();
        let (out, rep) = resolve_unique_permanent_setup(
            snap,
            &defs,
            None,
            &obol_offers(),
            AutoChoiceMode::RegistrationOrder,
            0,
            None,
        )
        .unwrap();
        // sorted ids: obol1, obol2 → RegistrationOrder picks obol1
        assert_eq!(rep.entered_play, vec!["obol1".to_string()]);
        assert_eq!(rep.overflow_set_aside, vec!["obol2".to_string()]);
        // LeavePlay Guard is the Permanent payload (mounted for filter; inert out of play).
        assert!(forbids_leave_play(&out, "obol1"));
        assert!(forbids_leave_play(&out, "obol2"));
        assert!(out
            .data
            .board
            .regions
            .get("play1")
            .unwrap()
            .card_ids
            .contains(&"obol1".into()));
        assert!(out
            .data
            .board
            .regions
            .get("aside2")
            .unwrap()
            .card_ids
            .contains(&"obol2".into()));
        assert_eq!(
            out.data.board.regions.get("aside2").unwrap().place,
            PLACE_UNIQUE_OVERFLOW
        );
        // Bonded pile untouched.
        assert!(out
            .data
            .board
            .regions
            .get("bonded1")
            .unwrap()
            .card_ids
            .is_empty());
    }

    #[test]
    fn unique_permanent_setup_rejects_bonded_set_aside_region() {
        let (snap, defs) = snap_two_unique_permanents();
        let bad = vec![UniquePermanentOffer {
            card_id: "obol1".into(),
            from_region: "stage1".into(),
            play_region: "play1".into(),
            overflow_region: "bonded1".into(), // place=set_aside, not unique_overflow
        }];
        // Need a second unique permanent already forcing overflow path: put obol0 in play.
        // Simpler: two offers, ask picks obol2 so obol1 goes overflow into wrong region.
        let offers = vec![
            UniquePermanentOffer {
                card_id: "obol1".into(),
                from_region: "stage1".into(),
                play_region: "play1".into(),
                overflow_region: "bonded1".into(),
            },
            UniquePermanentOffer {
                card_id: "obol2".into(),
                from_region: "stage2".into(),
                play_region: "play2".into(),
                overflow_region: "aside2".into(),
            },
        ];
        let ask = |_c: &[String]| "obol2".to_string();
        let err = resolve_unique_permanent_setup(
            snap,
            &defs,
            None,
            &offers,
            AutoChoiceMode::Ask,
            0,
            Some(&ask),
        )
        .unwrap_err();
        assert!(matches!(err, RestrictionError::MissingRegion(_)));
        let _ = bad;
    }

    #[test]
    fn unique_permanent_setup_ask_picks_second() {
        let (snap, defs) = snap_two_unique_permanents();
        let ask = |_c: &[String]| "obol2".to_string();
        let (out, rep) = resolve_unique_permanent_setup(
            snap,
            &defs,
            None,
            &obol_offers(),
            AutoChoiceMode::Ask,
            0,
            Some(&ask),
        )
        .unwrap();
        assert_eq!(rep.entered_play, vec!["obol2".to_string()]);
        assert_eq!(rep.overflow_set_aside, vec!["obol1".to_string()]);
        assert!(out
            .data
            .board
            .regions
            .get("aside1")
            .unwrap()
            .card_ids
            .contains(&"obol1".into()));
    }

    #[test]
    fn unique_permanent_setup_already_in_play_overflows_all() {
        let (mut snap, defs) = snap_two_unique_permanents();
        // Put a third copy already in play under inv1.
        snap.data.board.cards.insert(
            "obol0".into(),
            Card {
                id: "obol0".into(),
                definition_id: "03308".into(),
                card_type: CardType::Asset,
                face: Face::A,
                ..Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("play1")
            .unwrap()
            .card_ids
            .push("obol0".into());
        // Setup overflow reads printed unique — not hard-block Divert.
        let (out, rep) = resolve_unique_permanent_setup(
            snap,
            &defs,
            None,
            &obol_offers(),
            AutoChoiceMode::RegistrationOrder,
            0,
            None,
        )
        .unwrap();
        assert!(rep.entered_play.is_empty());
        assert_eq!(rep.overflow_set_aside.len(), 2);
        assert!(out
            .data
            .board
            .regions
            .get("aside1")
            .unwrap()
            .card_ids
            .contains(&"obol1".into()));
        assert!(out
            .data
            .board
            .regions
            .get("aside2")
            .unwrap()
            .card_ids
            .contains(&"obol2".into()));
    }

    fn naomi_displace_snap() -> (Snapshot, DefinitionTable) {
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
            "naomi_p".into(),
            Card {
                id: "naomi_p".into(),
                definition_id: "naomi_player".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "naomi_e".into(),
            Card {
                id: "naomi_e".into(),
                definition_id: "naomi_enc".into(),
                card_type: CardType::Enemy,
                owner_id: "encounter".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "play".into(),
            Region {
                id: "play".into(),
                place: "play_area".into(),
                host_player_id: "P1".into(),
                card_ids: vec!["naomi_p".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "discard_P1".into(),
            Region {
                id: "discard_P1".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "limbo".into(),
            Region {
                id: "limbo".into(),
                place: "limbo".into(),
                card_ids: vec!["naomi_e".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "aside_overflow".into(),
            Region {
                id: "aside_overflow".into(),
                place: PLACE_UNIQUE_OVERFLOW.into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        let mut defs = DefinitionTable::default();
        defs.insert(
            "naomi_player",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Naomi O'Bannion".into(),
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "naomi_enc",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Naomi O'Bannion".into(),
                ..PrintedProfile::default()
            },
        );
        // Displace reads printed unique on in-play player copy — not limbo Divert.
        (snap, defs)
    }

    #[test]
    fn unique_encounter_displaces_player_to_discard_not_overflow() {
        let (snap, defs) = naomi_displace_snap();
        let (out, rep) =
            enter_play_with_unique_displace(snap, &defs, None, "naomi_e", "limbo", "on1").unwrap();
        assert!(rep.entered);
        assert_eq!(rep.discarded_player_id.as_deref(), Some("naomi_p"));
        assert_eq!(rep.discard_region.as_deref(), Some("discard_P1"));
        assert!(out
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"naomi_e".into()));
        assert!(out
            .data
            .board
            .regions
            .get("discard_P1")
            .unwrap()
            .card_ids
            .contains(&"naomi_p".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("play")
            .unwrap()
            .card_ids
            .contains(&"naomi_p".into()));
        assert!(out
            .data
            .board
            .regions
            .get("aside_overflow")
            .unwrap()
            .card_ids
            .is_empty());
        assert!(!out
            .data
            .board
            .regions
            .values()
            .any(|r| r.place == "limbo" && r.card_ids.contains(&"naomi_p".into())));
    }

    #[test]
    fn unique_encounter_no_player_copy_just_enters() {
        let (mut snap, defs) = naomi_displace_snap();
        // Move player Naomi out of play first.
        snap.data.board.regions.get_mut("play").unwrap().card_ids.clear();
        snap.data
            .board
            .regions
            .get_mut("discard_P1")
            .unwrap()
            .card_ids
            .push("naomi_p".into());
        let (out, rep) =
            enter_play_with_unique_displace(snap, &defs, None, "naomi_e", "limbo", "on1").unwrap();
        assert!(rep.entered);
        assert!(rep.discarded_player_id.is_none());
        assert!(out
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"naomi_e".into()));
    }
}
