//! Universal FP IR active-card projection for `constant` abilities and `instruction` (`spawn_at`) hooks.
//!
//! Eliminates card-code hardcoding in `ir/runtime.rs` and `host/mod.rs` by evaluating compiled
//! `ability_kind == "constant"` and `ability_kind == "instruction"` abilities directly from
//! [`IrCorpus`] against live [`Snapshot`] + [`DefinitionTable`].

use std::collections::BTreeMap;

use serde_json::Value;

use super::eval::{card_zone_of, eval_expr, zone_matches, IrEnv, IrVal};
use super::schema::{IrCorpus, IrStmt};
use crate::characteristic::DefinitionTable;
use crate::world::{CardType, Snapshot};

/// Resolve the investigator hosting `card_id` when it sits in a `threat_area` or `play_area`,
/// falling back to `card.controller_id`.
pub fn card_bearer_host(snap: &Snapshot, card_id: &str) -> String {
    for reg in snap.data.board.regions.values() {
        if matches!(reg.place.as_str(), "threat_area" | "play_area" | "play")
            && !reg.host_card_id.is_empty()
            && reg.card_ids.iter().any(|cid| cid == card_id)
        {
            return reg.host_card_id.clone();
        }
    }
    snap.data
        .board
        .cards
        .get(card_id)
        .map(|c| c.controller_id.clone())
        .unwrap_or_default()
}

/// True if `card_id` is currently active in play (including active Act/Agenda, Investigator,
/// Scenario Reference cards marked via `PrintedProfile::is_scenario_ref`, or cards in an
/// `in_play` region such as `play`, `play_area`, `on`, `threat_area`).
pub fn is_card_active_in_play(snap: &Snapshot, defs: &DefinitionTable, card_id: &str) -> bool {
    let Some(card) = snap.data.board.cards.get(card_id) else {
        return false;
    };
    let zone = card_zone_of(snap, card_id).unwrap_or("");
    zone_matches(zone, "play")
        || snap.data.framework.current_act_id == card_id
        || snap.data.framework.current_agenda_id == card_id
        || card.card_type == CardType::Investigator
        || defs
            .get(&card.definition_id)
            .is_some_and(|p| p.is_scenario_ref)
}

fn build_constant_env(
    snap: &Snapshot,
    source_cid: &str,
    step_env: &BTreeMap<String, IrVal>,
) -> IrEnv {
    let host = card_bearer_host(snap, source_cid);
    let ctrl = snap
        .data
        .board
        .cards
        .get(source_cid)
        .map(|c| c.controller_id.clone())
        .filter(|s| !s.is_empty())
        .or_else(|| if !host.is_empty() { Some(host.clone()) } else { None })
        .unwrap_or_else(|| snap.data.framework.lead_investigator_id.clone());
    let triggerer = if !host.is_empty() {
        host
    } else {
        ctrl.clone()
    };
    IrEnv {
        source_card_id: source_cid.to_string(),
        controller_id: ctrl,
        triggerer_id: triggerer,
        performing_id: snap.data.framework.active_investigator_id.clone(),
        step_env: step_env.clone(),
        ..IrEnv::default()
    }
}

fn register_matches_bearer(
    snap: &Snapshot,
    defs: &DefinitionTable,
    env: &IrEnv,
    reg: &Value,
    target_bearer: &str,
) -> bool {
    let Some(bearer_raw) = reg.get("bearer") else {
        return false;
    };
    let bearers = env.resolve_arg(snap, defs, bearer_raw).as_id_list();
    bearers.iter().any(|b| b == target_bearer)
}

/// Fold all active in-play `constant` stat modifiers (`op: "add" | "sub"`) targeting
/// `bearer_id` for `stat_name` (e.g. `"skill_intellect"`, `"skill_combat"`, `"shroud"`,
/// `"enemy_fight"`, `"enemy_evade"`). Also folds `"all_skills"` for any `"skill_*"` stat.
pub fn eval_constant_stat_delta(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    bearer_id: &str,
    stat_name: &str,
    step_env: &BTreeMap<String, IrVal>,
) -> i32 {
    let mut delta: i32 = 0;
    for (cid, card) in &snap.data.board.cards {
        if !is_card_active_in_play(snap, defs, cid) {
            continue;
        }
        for ab in corpus.for_card(&card.definition_id) {
            if ab.ability_kind != "constant" {
                continue;
            }
            let env = build_constant_env(snap, cid, step_env);
            if !eval_expr(snap, defs, &env, &ab.condition).as_bool() {
                continue;
            }
            for stmt in &ab.effects {
                let IrStmt::Register(reg) = stmt else {
                    continue;
                };
                if reg
                    .get("lifetime")
                    .and_then(Value::as_str)
                    .is_some_and(|l| l == "while_in_hand")
                {
                    continue;
                }
                let Some(stat) = reg.get("stat").and_then(Value::as_str) else {
                    continue;
                };
                let stat_match = stat == stat_name
                    || (stat == "all_skills" && stat_name.starts_with("skill_"));
                if !stat_match {
                    continue;
                }
                if !register_matches_bearer(snap, defs, &env, reg, bearer_id) {
                    continue;
                }
                let val = reg
                    .get("value")
                    .map(|v| eval_expr(snap, defs, &env, v).as_i64() as i32)
                    .unwrap_or(0);
                let op = reg.get("op").and_then(Value::as_str).unwrap_or("add");
                match op {
                    "sub" => delta -= val,
                    _ => delta += val,
                }
            }
        }
    }
    delta
}

/// True if any active in-play `constant` ability registers `restriction == restriction_name`
/// on `bearer_id` (e.g. `"forbid_play_asset_or_event"`, `"forbid_move_into"`, `"forbid_investigate"`).
pub fn has_constant_restriction(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    bearer_id: &str,
    restriction_name: &str,
) -> bool {
    let empty_env = BTreeMap::new();
    for (cid, card) in &snap.data.board.cards {
        if !is_card_active_in_play(snap, defs, cid) {
            continue;
        }
        for ab in corpus.for_card(&card.definition_id) {
            if ab.ability_kind != "constant" {
                continue;
            }
            let env = build_constant_env(snap, cid, &empty_env);
            if !eval_expr(snap, defs, &env, &ab.condition).as_bool() {
                continue;
            }
            for stmt in &ab.effects {
                let IrStmt::Register(reg) = stmt else {
                    continue;
                };
                if reg.get("restriction").and_then(Value::as_str) != Some(restriction_name) {
                    continue;
                }
                if register_matches_bearer(snap, defs, &env, reg, bearer_id) {
                    return true;
                }
            }
        }
    }
    false
}

/// Check active in-play `constant` abilities registering `rule: "first_action_extra_cost"`
/// (e.g. *Frozen in Fear*) for `investigator_id` and `action_kind` (`"move"`, `"fight"`, `"evade"`).
/// Returns `(total_extra_actions, unspent_limit_keys)` for cards that haven't taxed this turn yet.
pub fn constant_first_action_extra_cost(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    investigator_id: &str,
    action_kind: &str,
) -> (u32, Vec<String>) {
    let empty_env = BTreeMap::new();
    let mut total_extra: u32 = 0;
    let mut keys: Vec<String> = Vec::new();
    for (cid, card) in &snap.data.board.cards {
        if !is_card_active_in_play(snap, defs, cid) {
            continue;
        }
        for ab in corpus.for_card(&card.definition_id) {
            if ab.ability_kind != "constant" {
                continue;
            }
            let env = build_constant_env(snap, cid, &empty_env);
            if !eval_expr(snap, defs, &env, &ab.condition).as_bool() {
                continue;
            }
            for stmt in &ab.effects {
                let IrStmt::Register(reg) = stmt else {
                    continue;
                };
                if reg.get("rule").and_then(Value::as_str) != Some("first_action_extra_cost") {
                    continue;
                }
                if !register_matches_bearer(snap, defs, &env, reg, investigator_id) {
                    continue;
                }
                let matches_action = reg
                    .get("actions")
                    .and_then(Value::as_array)
                    .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(action_kind)));
                if !matches_action {
                    continue;
                }
                let limit_key = format!("first_action_extra_cost:{cid}:{investigator_id}");
                if snap.data.limits.counters.contains_key(&limit_key) {
                    continue;
                }
                let extra = reg
                    .get("extra_actions")
                    .and_then(Value::as_u64)
                    .unwrap_or(1) as u32;
                total_extra = total_extra.saturating_add(extra);
                keys.push(limit_key);
            }
        }
    }
    (total_extra, keys)
}

/// Evaluate any `ability_kind == "instruction"` (`hook.flow_id == "seq.encounter.spawn"`,
/// `register.divert == "spawn_at"`) on `enemy_id` from `corpus`.
///
/// Returns:
/// - `None` if the enemy has no `Spawn` instruction (spawns normally at drawing investigator's location).
/// - `Some(locs)` if the enemy has a `Spawn` instruction: non-empty = legal spawn location(s);
///   empty = no matching location is in play/revealed (per AHC rules, enemy is discarded!).
pub fn eval_spawn_diversion(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    enemy_id: &str,
) -> Option<Vec<String>> {
    let card = snap.data.board.cards.get(enemy_id)?;
    for ab in corpus.for_card(&card.definition_id) {
        if ab.ability_kind != "instruction" {
            continue;
        }
        let is_spawn_hook = ab
            .hook
            .as_ref()
            .and_then(|h| h.flow_id.as_deref())
            == Some("seq.encounter.spawn");
        if !is_spawn_hook {
            continue;
        }
        let mut env = IrEnv {
            source_card_id: enemy_id.to_string(),
            controller_id: card.controller_id.clone(),
            triggerer_id: snap.data.framework.lead_investigator_id.clone(),
            performing_id: snap.data.framework.active_investigator_id.clone(),
            ..IrEnv::default()
        };
        env.step_env
            .insert("subject".into(), IrVal::Str(enemy_id.to_string()));
        if !eval_expr(snap, defs, &env, &ab.condition).as_bool() {
            continue;
        }
        for stmt in &ab.effects {
            match stmt {
                IrStmt::Query(q) => {
                    let val = eval_expr(snap, defs, &env, &q.val);
                    env.memory.insert(q.bind_key.clone(), val);
                }
                IrStmt::Register(reg) => {
                    if reg.get("divert").and_then(Value::as_str) == Some("spawn_at") {
                        let legal = reg
                            .get("spawn_legal")
                            .map(|expr| eval_expr(snap, defs, &env, expr).as_id_list())
                            .unwrap_or_default();
                        return Some(legal);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

/// Effective Shroud of `loc_id` = printed `PrintedProfile::shroud` + active `constant` `"shroud"` delta
/// + active runtime `FoldStat` `"shroud"` policies (e.g. Flashlight `01587` `-2 shroud` during this skill test).
pub fn effective_location_shroud(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    loc_id: &str,
) -> i32 {
    let printed = snap
        .data
        .board
        .cards
        .get(loc_id)
        .and_then(|c| defs.get(&c.definition_id))
        .map(|p| p.shroud)
        .unwrap_or(2);
    let delta = eval_constant_stat_delta(snap, defs, corpus, loc_id, "shroud", &BTreeMap::new());
    let folded = crate::query::query_stat_for_subject(&snap.data, printed + delta, "shroud", loc_id);
    folded.max(0)
}

/// Effective Enemy Fight value = printed `PrintedProfile::enemy_fight` + active `constant` & runtime `"enemy_fight"` modifiers.
pub fn effective_enemy_fight(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    enemy_id: &str,
) -> i32 {
    let printed = snap
        .data
        .board
        .cards
        .get(enemy_id)
        .and_then(|c| defs.get(&c.definition_id))
        .map(|p| if p.enemy_fight > 0 { p.enemy_fight } else { 3 })
        .unwrap_or(3);
    let delta =
        eval_constant_stat_delta(snap, defs, corpus, enemy_id, "enemy_fight", &BTreeMap::new());
    let folded =
        crate::query::query_stat_for_subject(&snap.data, printed + delta, "enemy_fight", enemy_id);
    folded.max(0)
}

/// Effective Enemy Evade value = printed `PrintedProfile::enemy_evade` + active `constant` & runtime `"enemy_evade"` modifiers.
pub fn effective_enemy_evade(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    enemy_id: &str,
) -> i32 {
    let printed = snap
        .data
        .board
        .cards
        .get(enemy_id)
        .and_then(|c| defs.get(&c.definition_id))
        .map(|p| if p.enemy_evade > 0 { p.enemy_evade } else { 3 })
        .unwrap_or(3);
    let delta =
        eval_constant_stat_delta(snap, defs, corpus, enemy_id, "enemy_evade", &BTreeMap::new());
    let folded =
        crate::query::query_stat_for_subject(&snap.data, printed + delta, "enemy_evade", enemy_id);
    folded.max(0)
}

// ============================================================================
// Unified `constant` `rule: play_path` Projection (Branch / Override / Zone)
// ============================================================================

fn card_matches_play_path_filter(
    defs: &DefinitionTable,
    card: &crate::world::Card,
    reg: &Value,
) -> bool {
    if let Some(ct_str) = reg.get("card_type").and_then(Value::as_str) {
        let matches_ct = match ct_str {
            "asset" => card.card_type == CardType::Asset,
            "event" => card.card_type == CardType::Event,
            "skill" => card.card_type == CardType::Skill,
            "treachery" => card.card_type == CardType::Treachery,
            "enemy" => card.card_type == CardType::Enemy,
            _ => true,
        };
        if !matches_ct {
            return false;
        }
    }
    if let Some(tr_str) = reg.get("trait").and_then(Value::as_str) {
        let has_trait = defs.get(&card.definition_id).is_some_and(|p| {
            p.traits
                .iter()
                .any(|t| t.eq_ignore_ascii_case(tr_str))
        });
        if !has_trait {
            return false;
        }
    }
    true
}

fn parse_play_form_opt(s: &str) -> Option<crate::initiation::PlayForm> {
    match s {
        "play_action" => Some(crate::initiation::PlayForm::PlayAction),
        "fast_window" => Some(crate::initiation::PlayForm::FastWindow),
        "fast_timing" => Some(crate::initiation::PlayForm::FastTiming),
        "immediate" => Some(crate::initiation::PlayForm::Immediate),
        _ => None,
    }
}

/// Collect all active in-play `constant` `rule: play_path` transforms (both `Branch` and `Override`)
/// targeting `investigator_id` and matching `card_id` (excluding zone-opener `discard_top` grants,
/// which are gathered by [`discard_top_playable_cards`]).
pub fn collect_play_path_transforms(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    investigator_id: &str,
    card_id: &str,
) -> Vec<crate::initiation::PlayPathTransform> {
    use crate::initiation::{
        AdditionalCost, GrantMode, PlayPathTransform, SkillModKind, SkillModScope, SkillModifier,
        WindowConstraint,
    };

    let Some(target_card) = snap.data.board.cards.get(card_id) else {
        return Vec::new();
    };
    let empty_env = BTreeMap::new();
    let mut out = Vec::new();

    for (src_cid, src_card) in &snap.data.board.cards {
        if !is_card_active_in_play(snap, defs, src_cid) {
            continue;
        }
        for ab in corpus.for_card(&src_card.definition_id) {
            if ab.ability_kind != "constant" {
                continue;
            }
            let env = build_constant_env(snap, src_cid, &empty_env);
            if !eval_expr(snap, defs, &env, &ab.condition).as_bool() {
                continue;
            }
            for stmt in &ab.effects {
                let IrStmt::Register(reg) = stmt else {
                    continue;
                };
                let rule_name = reg.get("rule").and_then(Value::as_str).unwrap_or("");
                if rule_name != "play_path" && rule_name != "play_cost_delta" {
                    continue;
                }
                if reg.get("source_zone").and_then(Value::as_str) == Some("discard_top") {
                    continue;
                }
                if !register_matches_bearer(snap, defs, &env, reg, investigator_id) {
                    continue;
                }
                if !card_matches_play_path_filter(defs, target_card, reg) {
                    continue;
                }
                let mode = if rule_name == "play_cost_delta"
                    || reg.get("mode").and_then(Value::as_str) == Some("override")
                {
                    GrantMode::Override
                } else {
                    GrantMode::Branch
                };
                let path_key = reg
                    .get("path_key")
                    .and_then(Value::as_str)
                    .map(ToString::to_string)
                    .unwrap_or_else(|| format!("grant_{}", src_card.definition_id));
                let play_form = reg
                    .get("play_form")
                    .and_then(Value::as_str)
                    .and_then(parse_play_form_opt);
                let window = reg.get("window").and_then(Value::as_str).map(|w| match w {
                    "during_controller_turn" => WindowConstraint::DuringControllerTurn,
                    _ => WindowConstraint::None,
                });
                let cost_delta = reg
                    .get("cost_delta")
                    .or_else(|| reg.get("delta"))
                    .map(|v| eval_expr(snap, defs, &env, v).as_i64() as i32)
                    .unwrap_or(0);
                let mut additional_costs = Vec::new();
                match reg.get("extra_cost").and_then(Value::as_str) {
                    Some("exhaust_source") => {
                        additional_costs.push(AdditionalCost::Exhaust {
                            card_id: src_cid.clone(),
                        });
                    }
                    Some("spend_use") => {
                        let tok = reg
                            .get("extra_cost_token")
                            .and_then(Value::as_str)
                            .unwrap_or("charge")
                            .to_string();
                        let amt = reg
                            .get("extra_cost_amount")
                            .and_then(Value::as_i64)
                            .unwrap_or(1) as i32;
                        additional_costs.push(AdditionalCost::Uses {
                            card_id: src_cid.clone(),
                            token_type: tok,
                            amount: amt,
                        });
                    }
                    _ => {}
                }
                let mut skill_modifiers = Vec::new();
                let sk_delta = reg
                    .get("skill_value_delta")
                    .map(|v| eval_expr(snap, defs, &env, v).as_i64() as i32)
                    .unwrap_or(0);
                if sk_delta != 0 {
                    skill_modifiers.push(SkillModifier {
                        kind: SkillModKind::UntypedTestValue,
                        delta: sk_delta,
                        scope: SkillModScope::DuringSubjectResolutionTests,
                    });
                }
                out.push(PlayPathTransform {
                    mode,
                    source_id: src_cid.clone(),
                    path_key,
                    play_form,
                    window,
                    resource_cost_delta: cost_delta,
                    additional_costs,
                    skill_modifiers,
                });
            }
        }
    }
    out
}

/// Compose `base_path` with all active in-play `constant` `rule: play_path` transforms
/// (`Branch` optional routes + `Override` mandatory rewrites).
pub fn compose_card_play_paths(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    investigator_id: &str,
    card_id: &str,
    base_path: crate::initiation::InitiationPath,
) -> Vec<crate::initiation::InitiationPath> {
    let transforms = collect_play_path_transforms(snap, defs, corpus, investigator_id, card_id);
    crate::initiation::compose_play_paths(vec![base_path], &transforms).paths
}

/// Collect topmost discard cards unlocked for play by active `constant` `rule: play_path`
/// abilities with `source_zone: "discard_top"` (e.g. `01514` Wendy's Amulet).
pub fn discard_top_playable_cards(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    investigator_id: &str,
) -> Vec<(String, String)> {
    let Some(disc) = snap.region_for_place(investigator_id, "investigator_discard") else {
        return Vec::new();
    };
    let Some(top_cid) = disc.card_ids.last() else {
        return Vec::new();
    };
    let Some(top_card) = snap.data.board.cards.get(top_cid) else {
        return Vec::new();
    };
    let empty_env = BTreeMap::new();
    let mut out = Vec::new();
    for (src_cid, src_card) in &snap.data.board.cards {
        if !is_card_active_in_play(snap, defs, src_cid) {
            continue;
        }
        for ab in corpus.for_card(&src_card.definition_id) {
            if ab.ability_kind != "constant" {
                continue;
            }
            let env = build_constant_env(snap, src_cid, &empty_env);
            if !eval_expr(snap, defs, &env, &ab.condition).as_bool() {
                continue;
            }
            for stmt in &ab.effects {
                let IrStmt::Register(reg) = stmt else {
                    continue;
                };
                let rule_name = reg.get("rule").and_then(Value::as_str).unwrap_or("");
                let is_disc_top = (rule_name == "play_path"
                    && reg.get("source_zone").and_then(Value::as_str) == Some("discard_top"))
                    || rule_name == "grant_play_from_top_discard";
                if !is_disc_top {
                    continue;
                }
                if !register_matches_bearer(snap, defs, &env, reg, investigator_id) {
                    continue;
                }
                if card_matches_play_path_filter(defs, top_card, reg) {
                    out.push((top_cid.clone(), src_cid.clone()));
                    return out;
                }
            }
        }
    }
    out
}

/// Evaluate all composed play paths for `(investigator_id, card_id)` and return currently
/// payable paths as `(path, effective_resource_cost, action_cost)`, plus the best disabled
/// reason when none are payable.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_card_play_paths(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: &IrCorpus,
    investigator_id: &str,
    card_id: &str,
    base_path: crate::initiation::InitiationPath,
    cur_resources: i32,
    actions_left: i32,
    is_controller_turn: bool,
) -> (Vec<(crate::initiation::InitiationPath, i32, u32)>, i32, u32, String) {
    use crate::initiation::{fold_effective_resource_cost, AdditionalCost, WindowConstraint};

    let printed_cost = snap
        .data
        .board
        .cards
        .get(card_id)
        .and_then(|c| defs.get(&c.definition_id))
        .and_then(|p| p.cost)
        .unwrap_or(0);
    let paths = compose_card_play_paths(snap, defs, corpus, investigator_id, card_id, base_path);
    let mut legal = Vec::new();
    let mut min_res = i32::MAX;
    let mut min_act = u32::MAX;
    let mut first_fail_reason = String::new();

    for p in paths {
        let eff_res = fold_effective_resource_cost(&snap.data, printed_cost, p.resource_cost_delta);
        let act_cost: u32 = if p.play_form.waives_play_action() { 0 } else { 1 };
        min_res = min_res.min(eff_res);
        min_act = min_act.min(act_cost);

        if p.window == WindowConstraint::DuringControllerTurn && !is_controller_turn {
            if first_fail_reason.is_empty() {
                first_fail_reason = "window_not_open".into();
            }
            continue;
        }
        let mut extra_ok = true;
        for cost in &p.additional_costs {
            match cost {
                AdditionalCost::Exhaust { card_id: cid } => {
                    if snap
                        .data
                        .board
                        .cards
                        .get(cid)
                        .is_none_or(|c| c.exhausted)
                    {
                        extra_ok = false;
                        if first_fail_reason.is_empty() {
                            first_fail_reason = "source_exhausted".into();
                        }
                    }
                }
                AdditionalCost::Uses {
                    card_id: cid,
                    token_type,
                    amount,
                } => {
                    if snap.token_on_card(cid, token_type) < *amount {
                        extra_ok = false;
                        if first_fail_reason.is_empty() {
                            first_fail_reason = "insufficient_uses".into();
                        }
                    }
                }
            }
        }
        if !extra_ok {
            continue;
        }
        if actions_left < act_cost as i32 {
            if first_fail_reason.is_empty() {
                first_fail_reason = "no_actions_remaining".into();
            }
            continue;
        }
        if cur_resources < eff_res {
            if first_fail_reason.is_empty() {
                first_fail_reason = "not_enough_resources".into();
            }
            continue;
        }
        legal.push((p, eff_res, act_cost));
    }

    let display_res = if !legal.is_empty() {
        legal.iter().map(|(_, r, _)| *r).min().unwrap_or(0)
    } else if min_res < i32::MAX {
        min_res
    } else {
        printed_cost
    };
    let display_act = if !legal.is_empty() {
        legal.iter().map(|(_, _, a)| *a).min().unwrap_or(1)
    } else if min_act < u32::MAX {
        min_act
    } else {
        1
    };
    (legal, display_res, display_act, first_fail_reason)
}
