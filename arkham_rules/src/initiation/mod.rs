//! Initiation paths — Constant **additional-cost → alternate PLAY_CARD path**.
//!
//! Generic: [`AlternatePlayGrant`] opens optional paths (Fast / resource delta / skill mods).
//! Chuck 09072 is a thin grant set on top — not Would / timing rewrite.
//! Prefs: feasibility always-on; windows only filter which path may initiate;
//! cheap = any allowed PLAY_CARD; Fast binds Fast/player-window (+ Taboo turn).
//! Personal SoT: `docs/reference/personal-card-text.md` · 09072.
//!
//! Mutate pipeline (43): [`run::check_initiation_validity`] / [`run::run_initiation`].
//! Path PI (43 §2.4): [`path_pi::offer_path_choice`] — interaction only, no Data write.

mod asset_rewrite;
mod other_hand;
mod path_pi;
mod pay_contrib;
mod run;
mod slot_play;
pub use asset_rewrite::{
    build_control_place_rewrite, candidates_at_actor_location, default_asset_control_place,
    offer_asset_control_place, place_destination_region, resolve_asset_control_place,
    supports_control_place_rewrite, AssetControlPlaceCandidate, AssetControlPlaceError,
    AssetControlPlaceRequest,
};
pub use other_hand::{
    dual_draw_intents, offer_other_hand_pay_contrib, other_hand_path_and_ctx,
    other_hand_place_rewrite, other_hand_resolve_spec, run_other_hand_play, run_owe_me_inner_play,
    top_of_deck, OtherHandControl, OtherHandError, OtherHandPlaySpec,
};
pub use pay_contrib::{
    assign_resource_contrib, can_pay_among, confirm_pay_contrib_choice, default_resource_contrib,
    offer_pay_contrib_choice, payer_roster, resolve_pay_contrib_choice, resource_pay_intents,
    settle_resource_contrib, PayContribChoiceRequest, PayContribError,
};
pub use path_pi::{
    confirm_path_choice, default_path_choice, filter_valid_play_paths, offer_path_choice,
    resolve_path_choice, PathChoiceError, PathChoiceRequest, PathMenuItem,
};
pub use run::{
    check_initiation_validity, play_effect_intents, play_event_body_eff,
    play_framework_finalize_intents, play_resolve_intents, restriction_allows_play,
    resolve_would_create, run_initiation, InitiationReport, PlayResolveSpec, ValidityError,
};
pub use slot_play::{
    asset_slot_resolve_intents, asset_slot_resolve_intents_defaulting, offer_asset_slot_discard,
    pack_enter_with_discards, preview_enter_board, AssetSlotResolve,
};

use crate::intent::Intent;
use crate::query::fold_stat_policy;
use crate::world::{Data, ModifierPayload, Policy, Snapshot, TOKEN_SUPPLY};

/// Untyped test-result axis key (ST.5 skill value). **Not** an investigator typed skill.
pub const STAT_SKILL_VALUE: &str = "skill_value";

/// Resource cost query-station key (06 §16.3 MOD-Q-COST · domain A).
/// Lasting FoldStat policies with this `stat` stack at Initiation pay-time.
pub const STAT_RESOURCE_COST: &str = "resource_cost";

/// Printed / path play form — kinds remain `PLAY_CARD` (06 §4.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayForm {
    /// Default non-Fast: costs 1 Play action (≈ activate trigger symmetry).
    PlayAction,
    /// Fast, no timing point — Player Window; Taboo: during your turn.
    FastWindow,
    /// Fast with when/after timing.
    FastTiming,
    /// Effect-initiated immediate play (e.g. 01686 Old Book of Lore Lv.3): waives Play action.
    Immediate,
}

impl PlayForm {
    pub fn waives_play_action(self) -> bool {
        matches!(self, Self::FastWindow | Self::FastTiming | Self::Immediate)
    }
}

/// Composition mode of a `constant` `rule: play_path` transform over the legal path set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GrantMode {
    /// Optional alternate route (Chuck 09072, Wendy's Amulet): appends transformed path(s) alongside existing ones.
    #[default]
    Branch,
    /// Mandatory rewrite (01132 Easttown): transforms every matching existing path in-place (stacks cleanly, no bogus choice).
    Override,
}

/// Investigator typed skills — folds change **investigator skill**, not bare test-result axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedSkill {
    Willpower,
    Intellect,
    Combat,
    Agility,
}

impl TypedSkill {
    pub fn as_stat_key(self) -> &'static str {
        match self {
            Self::Willpower => "willpower",
            Self::Intellect => "intellect",
            Self::Combat => "combat",
            Self::Agility => "agility",
        }
    }
}

/// Skill-value correction kind (prefs 2026-11-30) — do **not** mix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SkillModKind {
    /// 无类型：只叠**检定结果**轴（`skill_value` / ST.5），不改调查员印刷技能。
    UntypedTestValue,
    /// 带类型：改调查员对应技能场面值。
    TypedInvestigator { skill: TypedSkill },
}

impl SkillModKind {
    pub fn fold_stat_key(&self) -> &'static str {
        match self {
            Self::UntypedTestValue => STAT_SKILL_VALUE,
            Self::TypedInvestigator { skill } => skill.as_stat_key(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SkillModScope {
    /// While performing a skill test during resolution of the played subject.
    DuringSubjectResolutionTests,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillModifier {
    pub kind: SkillModKind,
    pub delta: i32,
    pub scope: SkillModScope,
}

/// Personal additional cost on an alternate initiation path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdditionalCost {
    Exhaust { card_id: String },
    /// Spend Uses of `token_type` on the card (P5 · cost helpers).
    Uses {
        card_id: String,
        token_type: String,
        amount: i32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowConstraint {
    /// Any allowed `PLAY_CARD` for the subject (not Fast/player-window-only).
    None,
    /// Taboo / Fast: *Play only during your turn.*
    DuringControllerTurn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitiationKind {
    PlayCard,
}

/// Reusable grant that opens one alternate PLAY_CARD path (Constant additional-cost model).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlternatePlayGrant {
    pub source_id: String,
    /// Path id suffix, e.g. `fast` / `cheap` / `boost`.
    pub path_key: String,
    pub play_form: PlayForm,
    pub window: WindowConstraint,
    pub resource_cost_delta: i32,
    pub additional_costs: Vec<AdditionalCost>,
    pub skill_modifiers: Vec<SkillModifier>,
}

/// One legal way to initiate playing a card (default or grant-opened).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitiationPath {
    pub id: String,
    pub kind: InitiationKind,
    pub subject_id: String,
    pub play_form: PlayForm,
    pub additional_costs: Vec<AdditionalCost>,
    pub window: WindowConstraint,
    pub resource_cost_delta: i32,
    pub skill_modifiers: Vec<SkillModifier>,
    pub opened_by: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathOffer {
    pub paths: Vec<InitiationPath>,
}

#[derive(Clone, Debug)]
pub struct PathEvalContext {
    pub during_controller_turn: bool,
    pub printed_resource_cost: i32,
    /// Primary / initiator player (sole payer when `resource_copayers` empty).
    pub payer_player_id: String,
    /// Extra players allowed to contribute resources (08016). Empty = sole payer.
    pub resource_copayers: Vec<String>,
    /// PI materialization `(player_id, amount)`; `None` → greedy default (primary first).
    pub resource_contrib: Option<Vec<(String, i32)>>,
    /// Printed profiles for Unique (etc.) PLAY_CARD gates.
    pub defs: crate::characteristic::DefinitionTable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathError {
    MissingCard(String),
    SourceExhausted(String),
    WindowNotOpen,
    MissingResourcePool(String),
    InsufficientResources { have: i32, need: i32 },
    InsufficientUses { have: i32, need: i32 },
    /// Shared-pay assign / pool check failed (08016).
    PayContrib(PayContribError),
}

#[derive(Clone, Debug)]
pub struct PathEvaluation {
    pub play_action_cost: i32,
    pub effective_resource_cost: i32,
    /// Exhaust + resource pay.
    pub cost_intents: Vec<Intent>,
    /// Path-armed effects (e.g. FoldStat for skill mods) — commit with costs.
    pub effect_intents: Vec<Intent>,
}

impl PathEvaluation {
    pub fn commit_intents(&self) -> Vec<Intent> {
        let mut out = self.cost_intents.clone();
        out.extend(self.effect_intents.iter().cloned());
        out
    }
}

pub fn effective_resource_cost(printed: i32, delta: i32) -> i32 {
    printed.saturating_add(delta).max(0)
}

/// Fold lasting resource-cost modifiers onto printed cost (multi-source FoldStat).
/// Path-local `resource_cost_delta` is applied separately via [`effective_resource_cost`].
pub fn query_resource_cost(data: &Data, printed: i32) -> i32 {
    crate::query::query_stat(data, printed, STAT_RESOURCE_COST).max(0)
}

/// Printed → lasting FoldCost stack → path delta → floor 0.
pub fn fold_effective_resource_cost(
    data: &Data,
    printed: i32,
    path_resource_cost_delta: i32,
) -> i32 {
    effective_resource_cost(query_resource_cost(data, printed), path_resource_cost_delta)
}

/// Fold untyped test-result axis (`skill_value`). Does **not** touch typed investigator skills.
pub fn query_skill_test_value(data: &Data, base: i32) -> i32 {
    crate::query::query_stat(data, base, STAT_SKILL_VALUE)
}

/// Fold typed investigator skill (willpower / intellect / combat / agility).
pub fn query_typed_skill(data: &Data, base: i32, skill: TypedSkill) -> i32 {
    crate::query::query_stat(data, base, skill.as_stat_key())
}

pub fn default_play_path(event_id: impl Into<String>, printed_fast: bool) -> InitiationPath {
    let subject_id = event_id.into();
    let play_form = if printed_fast {
        PlayForm::FastWindow
    } else {
        PlayForm::PlayAction
    };
    InitiationPath {
        id: format!("path.play.default:{subject_id}"),
        kind: InitiationKind::PlayCard,
        subject_id,
        play_form,
        additional_costs: Vec::new(),
        window: WindowConstraint::None,
        resource_cost_delta: 0,
        skill_modifiers: Vec::new(),
        opened_by: None,
    }
}

/// Materialize one grant into a path for `subject_id`.
pub fn path_from_grant(grant: &AlternatePlayGrant, subject_id: impl Into<String>) -> InitiationPath {
    let subject_id = subject_id.into();
    InitiationPath {
        id: format!(
            "path.play.{}:{}:{}",
            grant.path_key, grant.source_id, subject_id
        ),
        kind: InitiationKind::PlayCard,
        subject_id,
        play_form: grant.play_form,
        additional_costs: grant.additional_costs.clone(),
        window: grant.window.clone(),
        resource_cost_delta: grant.resource_cost_delta,
        skill_modifiers: grant.skill_modifiers.clone(),
        opened_by: Some(grant.source_id.clone()),
    }
}

/// Unified `constant` `rule: play_path` transform (either `Branch` or `Override`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayPathTransform {
    pub mode: GrantMode,
    pub source_id: String,
    pub path_key: String,
    pub play_form: Option<PlayForm>,
    pub window: Option<WindowConstraint>,
    pub resource_cost_delta: i32,
    pub additional_costs: Vec<AdditionalCost>,
    pub skill_modifiers: Vec<SkillModifier>,
}

impl From<&AlternatePlayGrant> for PlayPathTransform {
    fn from(g: &AlternatePlayGrant) -> Self {
        Self {
            mode: GrantMode::Branch,
            source_id: g.source_id.clone(),
            path_key: g.path_key.clone(),
            play_form: Some(g.play_form),
            window: Some(g.window.clone()),
            resource_cost_delta: g.resource_cost_delta,
            additional_costs: g.additional_costs.clone(),
            skill_modifiers: g.skill_modifiers.clone(),
        }
    }
}

/// Immediate effect-initiated play path (e.g. 01686 Old Book of Lore Lv.3).
pub fn immediate_play_path(
    card_id: impl Into<String>,
    cost_delta: i32,
    opened_by: Option<String>,
) -> InitiationPath {
    let subject_id = card_id.into();
    InitiationPath {
        id: format!("path.play.immediate:{subject_id}"),
        kind: InitiationKind::PlayCard,
        subject_id,
        play_form: PlayForm::Immediate,
        additional_costs: Vec::new(),
        window: WindowConstraint::None,
        resource_cost_delta: cost_delta,
        skill_modifiers: Vec::new(),
        opened_by,
    }
}

/// Compose base initiation path(s) with `Branch` (optional) and `Override` (mandatory) transforms.
///
/// 1. `Branch` transforms expand the path set alongside existing routes (skipping self-recombination
///    of the same `source_id`, so Chuck's 3 mutually-exclusive exhaust branches don't cross-multiply,
///    while distinct sources can compose).
/// 2. `Override` transforms rewrite EVERY path in the set in-place, guaranteeing mandatory discounts
///    (like 01132 Easttown) stack cleanly onto default, `Immediate` (01686), and `Branch` (Chuck) paths.
pub fn compose_play_paths(
    base_paths: Vec<InitiationPath>,
    transforms: &[PlayPathTransform],
) -> PathOffer {
    let mut paths = base_paths;

    // 1. Apply Branch transforms (optional alternate routes)
    for tr in transforms.iter().filter(|t| t.mode == GrantMode::Branch) {
        let existing_len = paths.len();
        for i in 0..existing_len {
            let base = &paths[i];
            let same_source_used = base.opened_by.as_deref() == Some(tr.source_id.as_str())
                || base.additional_costs.iter().any(|c| match c {
                    AdditionalCost::Exhaust { card_id }
                    | AdditionalCost::Uses { card_id, .. } => card_id == &tr.source_id,
                });
            if same_source_used {
                continue;
            }
            let mut branched = base.clone();
            let key = if tr.path_key.is_empty() {
                "branch"
            } else {
                tr.path_key.as_str()
            };
            branched.id = if base.opened_by.is_none() {
                format!("path.play.{key}:{}:{}", tr.source_id, base.subject_id)
            } else {
                format!("{}+{key}:{}", base.id, tr.source_id)
            };
            if let Some(pf) = tr.play_form {
                branched.play_form = pf;
            }
            if let Some(w) = &tr.window {
                branched.window = w.clone();
            }
            branched.resource_cost_delta = branched
                .resource_cost_delta
                .saturating_add(tr.resource_cost_delta);
            branched
                .additional_costs
                .extend(tr.additional_costs.iter().cloned());
            branched
                .skill_modifiers
                .extend(tr.skill_modifiers.iter().cloned());
            if !tr.source_id.is_empty() {
                branched.opened_by = Some(tr.source_id.clone());
            }
            paths.push(branched);
        }
    }

    // 2. Apply Override transforms (mandatory in-place rewrites over every candidate path)
    for tr in transforms.iter().filter(|t| t.mode == GrantMode::Override) {
        for p in &mut paths {
            if let Some(pf) = tr.play_form {
                p.play_form = pf;
            }
            if let Some(w) = &tr.window {
                p.window = w.clone();
            }
            p.resource_cost_delta = p
                .resource_cost_delta
                .saturating_add(tr.resource_cost_delta);
            p.additional_costs
                .extend(tr.additional_costs.iter().cloned());
            p.skill_modifiers
                .extend(tr.skill_modifiers.iter().cloned());
        }
    }

    PathOffer { paths }
}

/// Default + each grant (generic — not Chuck-specific).
pub fn offer_play_paths(
    event_id: impl Into<String>,
    printed_fast: bool,
    grants: &[AlternatePlayGrant],
) -> PathOffer {
    let event = event_id.into();
    let mut paths = vec![default_play_path(event.clone(), printed_fast)];
    for g in grants {
        paths.push(path_from_grant(g, &event));
    }
    PathOffer { paths }
}

/// Chuck 09072 Constant grant set: Fast / −2 resources / +2 untyped skill value.
pub fn chuck_grants(chuck_id: impl Into<String>) -> Vec<AlternatePlayGrant> {
    let chuck = chuck_id.into();
    let exhaust = vec![AdditionalCost::Exhaust {
        card_id: chuck.clone(),
    }];
    vec![
        AlternatePlayGrant {
            source_id: chuck.clone(),
            path_key: "chuck_fast".into(),
            play_form: PlayForm::FastWindow,
            window: WindowConstraint::DuringControllerTurn,
            resource_cost_delta: 0,
            additional_costs: exhaust.clone(),
            skill_modifiers: Vec::new(),
        },
        AlternatePlayGrant {
            source_id: chuck.clone(),
            path_key: "chuck_cheap".into(),
            play_form: PlayForm::PlayAction,
            window: WindowConstraint::None,
            resource_cost_delta: -2,
            additional_costs: exhaust.clone(),
            skill_modifiers: Vec::new(),
        },
        AlternatePlayGrant {
            source_id: chuck,
            path_key: "chuck_boost".into(),
            play_form: PlayForm::PlayAction,
            window: WindowConstraint::None,
            resource_cost_delta: 0,
            additional_costs: exhaust,
            skill_modifiers: vec![SkillModifier {
                kind: SkillModKind::UntypedTestValue,
                delta: 2,
                scope: SkillModScope::DuringSubjectResolutionTests,
            }],
        },
    ]
}

pub fn chuck_fast_path(chuck_id: impl Into<String>, event_id: impl Into<String>) -> InitiationPath {
    path_from_grant(&chuck_grants(chuck_id)[0], event_id)
}

pub fn chuck_cheap_path(chuck_id: impl Into<String>, event_id: impl Into<String>) -> InitiationPath {
    path_from_grant(&chuck_grants(chuck_id)[1], event_id)
}

pub fn chuck_boost_path(chuck_id: impl Into<String>, event_id: impl Into<String>) -> InitiationPath {
    path_from_grant(&chuck_grants(chuck_id)[2], event_id)
}

/// Convenience: default ± Chuck's three grants when ready.
pub fn offer_chuck_play_paths(
    event_id: impl Into<String>,
    printed_fast: bool,
    chuck_ready_id: Option<&str>,
) -> PathOffer {
    match chuck_ready_id {
        Some(id) => offer_play_paths(event_id, printed_fast, &chuck_grants(id)),
        None => offer_play_paths(event_id, printed_fast, &[]),
    }
}

/// Build FoldStat policies for path skill modifiers (armed when path is chosen).
pub fn skill_mod_policies(path: &InitiationPath) -> Vec<Policy> {
    let mut out = Vec::new();
    for (i, m) in path.skill_modifiers.iter().enumerate() {
        let lifetime = match m.scope {
            SkillModScope::DuringSubjectResolutionTests => "during_subject_resolution_tests",
        };
        let id = format!("fold.{}:{}:{}", path.id, m.kind.fold_stat_key(), i);
        let source = path
            .opened_by
            .clone()
            .unwrap_or_else(|| path.subject_id.clone());
        let mut policy = fold_stat_policy(
            id,
            source,
            ModifierPayload {
                stat: m.kind.fold_stat_key().into(),
                op: "add".into(),
                value: m.delta,
                condition: format!("subject:{}", path.subject_id),
                ..ModifierPayload::default()
            },
        );
        policy.shell.lifetime = lifetime.into();
        out.push(policy);
    }
    out
}

pub fn evaluate_path(
    data: &Data,
    path: &InitiationPath,
    ctx: &PathEvalContext,
) -> Result<PathEvaluation, PathError> {
    if path.window == WindowConstraint::DuringControllerTurn && !ctx.during_controller_turn {
        return Err(PathError::WindowNotOpen);
    }

    let mut cost_intents = Vec::new();
    for cost in &path.additional_costs {
        match cost {
            AdditionalCost::Exhaust { card_id } => {
                let card = data
                    .board
                    .cards
                    .get(card_id)
                    .ok_or_else(|| PathError::MissingCard(card_id.clone()))?;
                if card.exhausted {
                    return Err(PathError::SourceExhausted(card_id.clone()));
                }
                cost_intents.push(Intent::SetExhausted {
                    card_id: card_id.clone(),
                    exhausted: true,
                });
            }
            AdditionalCost::Uses {
                card_id,
                token_type,
                amount,
            } => {
                // Build a throwaway Snapshot view for cost helpers (Data is authoritative).
                let snap = Snapshot {
                    data: data.clone(),
                    ..Snapshot::default()
                };
                match crate::cost::uses_pay_intent(&snap, card_id, token_type, *amount) {
                    Ok(Some(intent)) => cost_intents.push(intent),
                    Ok(None) => {} // amount <= 0: skip Pay, no TransferToken(0)
                    Err(crate::cost::CostError::MissingCard(id)) => {
                        return Err(PathError::MissingCard(id));
                    }
                    Err(crate::cost::CostError::MissingTokensRegion(id)) => {
                        return Err(PathError::MissingCard(id));
                    }
                    Err(crate::cost::CostError::InsufficientUses { have, need }) => {
                        return Err(PathError::InsufficientUses { have, need });
                    }
                    Err(crate::cost::CostError::AlreadyExhausted(_)) => unreachable!(),
                }
            }
        }
    }

    // MOD-Q-COST: lasting multi-source FoldStat, then path-local delta (Chuck cheap, etc.).
    // Who pays that amount: sole payer, or 08016-shaped contribution (≠ FoldCost).
    let effective =
        fold_effective_resource_cost(data, ctx.printed_resource_cost, path.resource_cost_delta);
    if effective > 0 {
        if ctx.resource_copayers.is_empty() && ctx.resource_contrib.is_none() {
            let pool_id = player_region_id(data, &ctx.payer_player_id, "resource_pool")
                .ok_or_else(|| PathError::MissingResourcePool(ctx.payer_player_id.clone()))?;
            let have = resources_of(data, &ctx.payer_player_id);
            if have < effective {
                return Err(PathError::InsufficientResources {
                    have,
                    need: effective,
                });
            }
            cost_intents.push(Intent::TransferToken {
                token_type: "resource".into(),
                amount: effective,
                from_region: pool_id,
                to_region: TOKEN_SUPPLY.into(),
            });
        } else {
            let parts = ctx.resource_contrib.clone().unwrap_or_default();
            let pay = resource_pay_intents(
                data,
                &ctx.payer_player_id,
                &ctx.resource_copayers,
                effective,
                &parts,
            )
            .map_err(PathError::PayContrib)?;
            cost_intents.extend(pay);
        }
    }

    let effect_intents: Vec<Intent> = skill_mod_policies(path)
        .into_iter()
        .map(|policy| Intent::ConstraintInsert { policy })
        .collect();

    let play_action_cost = if path.play_form.waives_play_action() {
        0
    } else {
        1
    };
    Ok(PathEvaluation {
        play_action_cost,
        effective_resource_cost: effective,
        cost_intents,
        effect_intents,
    })
}

pub fn is_would_rewrite(_path: &InitiationPath) -> bool {
    false
}

fn player_region_id(data: &Data, player_id: &str, place: &str) -> Option<String> {
    data.board.regions.iter().find_map(|(id, r)| {
        if r.host_player_id == player_id && r.place == place {
            Some(id.clone())
        } else {
            None
        }
    })
}

fn resources_of(data: &Data, player_id: &str) -> i32 {
    data.board
        .regions
        .values()
        .find(|r| r.host_player_id == player_id && r.place == "resource_pool")
        .and_then(|r| r.token_stacks.get("resource").copied())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::commit;
    use crate::world::{Card, CardType, Face, Region, Snapshot};
    use std::collections::BTreeMap;

    fn ctx(printed: i32, during_turn: bool) -> PathEvalContext {
        PathEvalContext {
            during_controller_turn: during_turn,
            printed_resource_cost: printed,
            payer_player_id: "P1".into(),
            resource_copayers: Vec::new(),
            resource_contrib: None,
            defs: crate::characteristic::DefinitionTable::default(),
        }
    }

    fn snap_with_chuck(exhausted: bool, resources: i32) -> Snapshot {
        let mut snap = Snapshot::default();
        snap.data.board.cards.insert(
            "chuck".into(),
            Card {
                id: "chuck".into(),
                definition_id: "09072".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted,
                connections: Vec::new(),
            },
        );
        snap.data.board.cards.insert(
            "event".into(),
            Card {
                id: "event".into(),
                definition_id: "01023".into(),
                card_type: CardType::Event,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "pool_P1".into(),
            Region {
                id: "pool_P1".into(),
                place: "resource_pool".into(),
                host_player_id: "P1".into(),
                token_stacks: BTreeMap::from([("resource".into(), resources)]),
                ..Region::default()
            },
        );
        snap
    }

    #[test]
    fn default_path_costs_play_action_and_full_resources() {
        let snap = snap_with_chuck(false, 5);
        let path = default_play_path("event", false);
        let eval = evaluate_path(&snap.data, &path, &ctx(3, true)).unwrap();
        assert_eq!(eval.play_action_cost, 1);
        assert_eq!(eval.effective_resource_cost, 3);
        assert_eq!(eval.cost_intents.len(), 1);
        assert!(eval.effect_intents.is_empty());
    }

    #[test]
    fn chuck_fast_path_waives_action_whole_initiation() {
        let snap = snap_with_chuck(false, 5);
        let path = chuck_fast_path("chuck", "event");
        assert!(path.play_form.waives_play_action());
        let eval = evaluate_path(&snap.data, &path, &ctx(3, true)).unwrap();
        assert_eq!(eval.play_action_cost, 0);
        assert_eq!(eval.effective_resource_cost, 3);
        assert_eq!(eval.cost_intents.len(), 2);
    }

    #[test]
    fn chuck_cheap_path_folds_minus_two_at_feasibility() {
        let snap = snap_with_chuck(false, 2);
        let path = chuck_cheap_path("chuck", "event");
        assert_eq!(path.window, WindowConstraint::None);
        let eval = evaluate_path(&snap.data, &path, &ctx(3, false)).unwrap();
        assert_eq!(eval.effective_resource_cost, 1);
        let err = evaluate_path(&snap.data, &default_play_path("event", false), &ctx(3, false))
            .unwrap_err();
        assert_eq!(err, PathError::InsufficientResources { have: 2, need: 3 });
    }

    #[test]
    fn anchor_08016_copayers_enable_combined_resource_pay() {
        let mut snap = snap_with_chuck(false, 2);
        snap.data.board.regions.insert(
            "pool_P2".into(),
            Region {
                id: "pool_P2".into(),
                place: "resource_pool".into(),
                host_player_id: "P2".into(),
                token_stacks: BTreeMap::from([("resource".into(), 2)]),
                ..Region::default()
            },
        );
        let path = default_play_path("event", false);
        // Sole payer cannot cover 3.
        assert!(matches!(
            evaluate_path(&snap.data, &path, &ctx(3, true)),
            Err(PathError::InsufficientResources { .. })
        ));
        let mut dual = ctx(3, true);
        dual.resource_copayers = vec!["P2".into()];
        dual.resource_contrib = Some(vec![("P1".into(), 2), ("P2".into(), 1)]);
        let eval = evaluate_path(&snap.data, &path, &dual).unwrap();
        assert_eq!(eval.effective_resource_cost, 3);
        assert_eq!(eval.cost_intents.len(), 2);
    }

    #[test]
    fn lasting_fold_cost_multi_source_stacks_at_evaluate_path() {
        let mut snap = snap_with_chuck(false, 5);
        for (id, src, delta) in [
            ("fold.cost.a", "A", -1),
            ("fold.cost.b", "B", -1),
        ] {
            let p = fold_stat_policy(
                id,
                src,
                ModifierPayload {
                    stat: STAT_RESOURCE_COST.into(),
                    op: "add".into(),
                    value: delta,
                    ..ModifierPayload::default()
                },
            );
            snap.data
                .constraints
                .policies
                .insert(p.shell.id.clone(), p);
        }
        // printed 3 → lasting −1 −1 = 1
        assert_eq!(query_resource_cost(&snap.data, 3), 1);
        let eval = evaluate_path(
            &snap.data,
            &default_play_path("event", false),
            &ctx(3, true),
        )
        .unwrap();
        assert_eq!(eval.effective_resource_cost, 1);

        // lasting 1 + Chuck path −2 → floor 0
        let cheap = evaluate_path(
            &snap.data,
            &chuck_cheap_path("chuck", "event"),
            &ctx(3, false),
        )
        .unwrap();
        assert_eq!(cheap.effective_resource_cost, 0);
        assert!(!cheap.cost_intents.iter().any(|i| matches!(
            i,
            Intent::TransferToken {
                token_type,
                ..
            } if token_type == "resource"
        )));
    }

    #[test]
    fn fold_cost_floors_at_zero() {
        let mut data = Data::default();
        let p = fold_stat_policy(
            "fold.cost.big",
            "X",
            ModifierPayload {
                stat: STAT_RESOURCE_COST.into(),
                op: "add".into(),
                value: -9,
                ..ModifierPayload::default()
            },
        );
        data.constraints.policies.insert(p.shell.id.clone(), p);
        assert_eq!(query_resource_cost(&data, 3), 0);
        assert_eq!(fold_effective_resource_cost(&data, 3, -2), 0);
    }

    #[test]
    fn cheap_path_ok_outside_controller_turn_unlike_fast() {
        let snap = snap_with_chuck(false, 5);
        evaluate_path(&snap.data, &chuck_cheap_path("chuck", "event"), &ctx(2, false)).unwrap();
        assert_eq!(
            evaluate_path(&snap.data, &chuck_fast_path("chuck", "event"), &ctx(2, false))
                .unwrap_err(),
            PathError::WindowNotOpen
        );
    }

    #[test]
    fn chuck_boost_arms_untyped_skill_value_not_typed_combat() {
        let snap = snap_with_chuck(false, 5);
        let path = chuck_boost_path("chuck", "event");
        assert_eq!(path.skill_modifiers.len(), 1);
        assert_eq!(
            path.skill_modifiers[0].kind,
            SkillModKind::UntypedTestValue
        );
        assert_eq!(path.skill_modifiers[0].delta, 2);
        assert_eq!(path.window, WindowConstraint::None);

        let eval = evaluate_path(&snap.data, &path, &ctx(0, false)).unwrap();
        assert_eq!(eval.play_action_cost, 1);
        assert_eq!(eval.effect_intents.len(), 1);
        let (after, report) = commit(snap, &eval.commit_intents()).unwrap();
        assert!(report.created);
        assert!(after.data.board.cards["chuck"].exhausted);
        // Untyped test axis +2; typed combat unchanged.
        assert_eq!(query_skill_test_value(&after.data, 3), 5);
        assert_eq!(query_typed_skill(&after.data, 4, TypedSkill::Combat), 4);
    }

    #[test]
    fn typed_skill_fold_does_not_touch_skill_value_axis() {
        let mut data = Data::default();
        let p = fold_stat_policy(
            "t_combat",
            "A",
            ModifierPayload {
                stat: TypedSkill::Combat.as_stat_key().into(),
                op: "add".into(),
                value: 2,
                ..ModifierPayload::default()
            },
        );
        data.constraints.policies.insert(p.shell.id.clone(), p);
        assert_eq!(query_typed_skill(&data, 4, TypedSkill::Combat), 6);
        assert_eq!(query_skill_test_value(&data, 4), 4);
    }

    #[test]
    fn offer_chuck_lists_four_paths_when_ready() {
        let offer = offer_chuck_play_paths("event", false, Some("chuck"));
        assert_eq!(offer.paths.len(), 4);
        assert!(offer.paths[1].id.contains("chuck_fast"));
        assert!(offer.paths[2].id.contains("chuck_cheap"));
        assert!(offer.paths[3].id.contains("chuck_boost"));
        assert_eq!(offer.paths[3].skill_modifiers[0].delta, 2);
    }

    #[test]
    fn offer_generic_grants_api() {
        let grants = chuck_grants("X");
        let offer = offer_play_paths("E", false, &grants);
        assert_eq!(offer.paths.len(), 4);
    }

    #[test]
    fn offer_only_default_without_chuck() {
        let offer = offer_chuck_play_paths("event", false, None);
        assert_eq!(offer.paths.len(), 1);
    }

    #[test]
    fn exhausted_chuck_blocks_fast_path() {
        let snap = snap_with_chuck(true, 5);
        let err = evaluate_path(&snap.data, &chuck_fast_path("chuck", "event"), &ctx(0, true))
            .unwrap_err();
        assert_eq!(err, PathError::SourceExhausted("chuck".into()));
    }

    #[test]
    fn taboo_window_requires_controller_turn() {
        let snap = snap_with_chuck(false, 5);
        let err = evaluate_path(
            &snap.data,
            &chuck_fast_path("chuck", "event"),
            &ctx(0, false),
        )
        .unwrap_err();
        assert_eq!(err, PathError::WindowNotOpen);
    }

    #[test]
    fn paying_additional_cost_exhausts_chuck_created() {
        let snap = snap_with_chuck(false, 5);
        let path = chuck_fast_path("chuck", "event");
        let eval = evaluate_path(&snap.data, &path, &ctx(0, true)).unwrap();
        let (after, report) = commit(snap, &eval.commit_intents()).unwrap();
        assert!(report.created);
        assert!(after.data.board.cards["chuck"].exhausted);
    }

    #[test]
    fn not_would_by_construction() {
        for p in [
            chuck_fast_path("chuck", "event"),
            chuck_cheap_path("chuck", "event"),
            chuck_boost_path("chuck", "event"),
        ] {
            assert!(!is_would_rewrite(&p));
        }
    }
}
