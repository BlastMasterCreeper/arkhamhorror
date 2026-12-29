//! Static Corpus-to-Runtime Exhaustiveness Gate.
//!
//! Scans all 5 canonical compiled FP IR corpora (`docs/fp-*-ir.json`, 426+ abilities)
//! and asserts that **every single** `flow_id`, `inserts.at`, `register.*` (`rule`, `stat`,
//! `op`, `restriction`, `proposition`, `divert`, `duration`, `lifetime`, `plan_kind`,
//! `keyword`, `gate`), `unregister.*`, `hook.primitive:slot`, `each_in.*`, `proj.field`,
//! `char.name`, `step.*`, `move_card.index`, `repeat.order`, `action_type`, and expression
//! operator appearing in any compiled card/campaign/framework/keyword/instruction JSON
//! belongs to the runtime's explicitly implemented whitelist.
//!
//! Whenever a new card pack or rule is compiled into `docs/fp-*-ir.json` using an
//! unimplemented primitive, rule, stat, op, duration, or filter, **this test fails
//! immediately** instead of silently no-oping at runtime!

use std::collections::BTreeSet;
use std::path::Path;

use arkham_rules::ir::{IrCorpus, CANONICAL_IR_FILES};
use serde_json::Value;

fn walk_json<'a>(v: &'a Value, f: &mut impl FnMut(&'a serde_json::Map<String, Value>)) {
    match v {
        Value::Object(map) => {
            f(map);
            for child in map.values() {
                walk_json(child, f);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                walk_json(child, f);
            }
        }
        _ => {}
    }
}

fn assert_subset(category: &str, observed: &BTreeSet<String>, supported: &[&str]) {
    let sup: BTreeSet<&str> = supported.iter().copied().collect();
    let missing: Vec<&String> = observed.iter().filter(|x| !sup.contains(x.as_str())).collect();
    assert!(
        missing.is_empty(),
        "CORPUS EXHAUSTIVENESS GATE FAILED [{category}]: compiled IR uses unimplemented symbol(s): {missing:?}\n\
         Implement them in `arkham_rules/src/ir/` (and add regression tests) BEFORE adding them to this whitelist!"
    );
}

#[test]
fn corpus_exhaustiveness_gate_every_ir_symbol_is_implemented_in_runtime() {
    let docs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("docs");

    // 1. Verify typed AST deserialization succeeds losslessly across all 5 files
    let mut corpus = IrCorpus::new();
    let total = corpus
        .load_canonical_dir(&docs_dir)
        .expect("all 5 canonical IR files must deserialize into IrAbility");
    assert!(total >= 420, "expected >= 420 compiled abilities, got {total}");

    // 2. Walk raw JSON AST across all 5 files to collect EVERY runtime-dispatched symbol
    let mut flow_ids = BTreeSet::new();
    let mut insert_ats = BTreeSet::new();
    let mut reg_rules = BTreeSet::new();
    let mut reg_stats = BTreeSet::new();
    let mut reg_ops = BTreeSet::new();
    let mut reg_restrictions = BTreeSet::new();
    let mut reg_propositions = BTreeSet::new();
    let mut reg_diverts = BTreeSet::new();
    let mut reg_durations = BTreeSet::new();
    let mut reg_lifetimes = BTreeSet::new();
    let mut reg_plan_kinds = BTreeSet::new();
    let mut reg_keywords = BTreeSet::new();
    let mut reg_gates = BTreeSet::new();
    let mut unreg_stats = BTreeSet::new();
    let mut unreg_lifetimes = BTreeSet::new();
    let mut unreg_scopes = BTreeSet::new();
    let mut prim_hooks = BTreeSet::new();
    let mut each_in_keys = BTreeSet::new();
    let mut proj_fields = BTreeSet::new();
    let mut char_names = BTreeSet::new();
    let mut step_keys = BTreeSet::new();
    let mut move_indexes = BTreeSet::new();
    let mut repeat_orders = BTreeSet::new();
    let mut action_types = BTreeSet::new();
    let mut select_modes = BTreeSet::new();
    let mut expr_ops = BTreeSet::new();

    for name in CANONICAL_IR_FILES {
        let raw = std::fs::read_to_string(docs_dir.join(name))
            .unwrap_or_else(|e| panic!("failed reading {name}: {e}"));
        let abilities: Vec<Value> = serde_json::from_str(&raw)
            .unwrap_or_else(|e| panic!("failed parsing {name}: {e}"));
        for ab in &abilities {
            if let Some(at) = ab.get("action_type").and_then(Value::as_str) {
                action_types.insert(at.to_string());
            }
            if let Some(h) = ab.get("hook").and_then(Value::as_object) {
                if let Some(fid) = h.get("flow_id").and_then(Value::as_str) {
                    flow_ids.insert(fid.to_string());
                }
                if let Some(arr) = h.get("flow_ids").and_then(Value::as_array) {
                    for v in arr {
                        if let Some(fid) = v.as_str() {
                            flow_ids.insert(fid.to_string());
                        }
                    }
                }
                if let Some(prim) = h.get("primitive").and_then(Value::as_str) {
                    let slot = h.get("slot").and_then(Value::as_str).unwrap_or("");
                    prim_hooks.insert(format!("{prim}:{slot}"));
                }
            }
            // Collect expression ops from `condition`
            if let Some(cond) = ab.get("condition") {
                collect_expr_ops(cond, &mut expr_ops, &mut step_keys);
            }

            walk_json(ab, &mut |map| {
                if let Some(fl) = map.get("flow").and_then(Value::as_object) {
                    if let Some(fid) = fl.get("flow_id").and_then(Value::as_str) {
                        flow_ids.insert(fid.to_string());
                    }
                    if let Some(env_obj) = fl.get("env").and_then(Value::as_object) {
                        for ev in env_obj.values() {
                            collect_expr_ops(ev, &mut expr_ops, &mut step_keys);
                        }
                    }
                    if let Some(ins_arr) = fl.get("inserts").and_then(Value::as_array) {
                        for ins in ins_arr {
                            if let Some(at) = ins.get("at").and_then(Value::as_str) {
                                insert_ats.insert(at.to_string());
                            }
                        }
                    }
                }
                if let Some(r) = map.get("register").and_then(Value::as_object) {
                    let push = |k: &str, dst: &mut BTreeSet<String>| {
                        if let Some(s) = r.get(k).and_then(Value::as_str) {
                            dst.insert(s.to_string());
                        }
                    };
                    push("rule", &mut reg_rules);
                    push("stat", &mut reg_stats);
                    push("op", &mut reg_ops);
                    push("restriction", &mut reg_restrictions);
                    push("proposition", &mut reg_propositions);
                    push("divert", &mut reg_diverts);
                    push("duration", &mut reg_durations);
                    push("lifetime", &mut reg_lifetimes);
                    push("plan_kind", &mut reg_plan_kinds);
                    push("keyword", &mut reg_keywords);
                    push("gate", &mut reg_gates);
                    for (rk, rv) in r {
                        if !matches!(rk.as_str(), "listener_fire" | "body") {
                            collect_expr_ops(rv, &mut expr_ops, &mut step_keys);
                        }
                    }
                }
                if let Some(u) = map.get("unregister").and_then(Value::as_object) {
                    if let Some(s) = u.get("stat").and_then(Value::as_str) {
                        unreg_stats.insert(s.to_string());
                    }
                    if let Some(s) = u.get("lifetime").and_then(Value::as_str) {
                        unreg_lifetimes.insert(s.to_string());
                    }
                    if let Some(s) = u.get("scope").and_then(Value::as_str) {
                        unreg_scopes.insert(s.to_string());
                    }
                    for uv in u.values() {
                        collect_expr_ops(uv, &mut expr_ops, &mut step_keys);
                    }
                }
                if let Some(ei) = map.get("each_in").and_then(Value::as_object) {
                    for k in ei.keys() {
                        each_in_keys.insert(k.clone());
                    }
                }
                if let Some(p) = map.get("proj").and_then(Value::as_object) {
                    if let Some(f) = p.get("field").and_then(Value::as_str) {
                        proj_fields.insert(f.to_string());
                    }
                }
                if let Some(c) = map.get("char").and_then(Value::as_object) {
                    if let Some(n) = c.get("name").and_then(Value::as_str) {
                        char_names.insert(n.to_string());
                    }
                }
                if let Some(mc) = map.get("move_card").and_then(Value::as_object) {
                    if let Some(idx) = mc.get("index").and_then(Value::as_str) {
                        move_indexes.insert(idx.to_string());
                    }
                    for mv in mc.values() {
                        collect_expr_ops(mv, &mut expr_ops, &mut step_keys);
                    }
                }
                if let Some(tm) = map.get("transfer_marker").and_then(Value::as_object) {
                    for tv in tm.values() {
                        collect_expr_ops(tv, &mut expr_ops, &mut step_keys);
                    }
                }
                if let Some(rp) = map.get("repeat").and_then(Value::as_object) {
                    if let Some(ord) = rp.get("order").and_then(Value::as_str) {
                        repeat_orders.insert(ord.to_string());
                    }
                    for k in ["over", "times", "until"] {
                        if let Some(rv) = rp.get(k) {
                            collect_expr_ops(rv, &mut expr_ops, &mut step_keys);
                        }
                    }
                }
                if let Some(sel) = map.get("select").and_then(Value::as_object) {
                    if let Some(m) = sel.get("mode").and_then(Value::as_str) {
                        select_modes.insert(m.to_string());
                    }
                    if let Some(fr) = sel.get("from") {
                        collect_expr_ops(fr, &mut expr_ops, &mut step_keys);
                    }
                    if let Some(q) = sel.get("quantity") {
                        collect_expr_ops(q, &mut expr_ops, &mut step_keys);
                    }
                }
                if let Some(pred) = map.get("pred") {
                    collect_expr_ops(pred, &mut expr_ops, &mut step_keys);
                }
                if let Some(val) = map.get("val") {
                    collect_expr_ops(val, &mut expr_ops, &mut step_keys);
                }
            });
        }
    }

    // =========================================================================
    // Explicit Runtime-Implemented Whitelists
    // (Every symbol below corresponds to concrete code in `arkham_rules/src/ir/`)
    // =========================================================================

    assert_subset(
        "flow_id",
        &flow_ids,
        &[
            "seq.advance",
            "seq.campaign",
            "seq.chaos.return",
            "seq.chaos.reveal",
            "seq.draw",
            "seq.effect.attach",
            "seq.effect.deal",
            "seq.effect.defeat",
            "seq.effect.discard_card",
            "seq.effect.discover_clue",
            "seq.effect.evade",
            "seq.effect.exhaust",
            "seq.effect.gain_resource",
            "seq.effect.heal",
            "seq.effect.lose_resources",
            "seq.effect.move",
            "seq.effect.ready",
            "seq.effect.revelation",
            "seq.effect.search",
            "seq.effect.shuffle",
            "seq.encounter.spawn",
            "seq.enemy",
            "seq.enemy.attack",
            "seq.engage",
            "seq.enter_hand",
            "seq.initiation",
            "seq.interrupt.cancel",
            "seq.investigation",
            "seq.investigator.eliminate",
            "seq.mulligan",
            "seq.mythos",
            "seq.mythos.check_doom_threshold",
            "seq.perform",
            "seq.replace.instead",
            "seq.round",
            "seq.scenario.resolution",
            "seq.setup",
            "seq.skill_test",
            "seq.upkeep",
        ],
    );

    assert_subset(
        "inserts.at",
        &insert_ats,
        &[
            "after_st_1_frame",
            "after_st_6_after_window",
            "in_st_7_batch",
            "before_st_8",
        ],
    );

    assert_subset(
        "register.rule",
        &reg_rules,
        &[
            "auto_succeed",
            "blank_text_box",
            "commit_only_own_test",
            "connect_locations",
            "discard_if_zero_token",
            "double_negative_chaos_modifiers",
            "dual_act_agenda",
            "first_action_extra_cost",
            "max_committed_per_test",
            "override_investigation_skill",
            "play_path",
            "substitute_skill",
            "treat_chaos_token",
        ],
    );

    assert_subset(
        "register.stat",
        &reg_stats,
        &[
            "additional_action",
            "all_skills",
            "campaign_difficulty",
            "campaign_outcome",
            "chaos_bag_tokens",
            "controller",
            "enemy_evade",
            "enemy_fight",
            "engagement",
            "insane",
            "killed",
            "lead",
            "mental_trauma",
            "physical_trauma",
            "sanity",
            "shroud",
            "skill_agility",
            "skill_combat",
            "skill_intellect",
            "skill_value",
            "skill_willpower",
            "token_modifier",
            "token_types",
            "xp",
        ],
    );

    assert_subset("register.op", &reg_ops, &["add", "sub", "set", "negate"]);

    assert_subset(
        "register.restriction",
        &reg_restrictions,
        &[
            "abilities_bearer_only",
            "forbid_attack_unengaged",
            "forbid_commit_to_test",
            "forbid_enemy_attack",
            "forbid_enemy_move_into",
            "forbid_engaged_clues",
            "forbid_investigate",
            "forbid_leave_hand",
            "forbid_leave_play",
            "forbid_move_into",
            "forbid_play",
            "forbid_play_asset_or_event",
            "forbid_reveal_chaos_token",
            "forbid_threat_area",
            "forbid_trigger",
            "skip_aoo",
            "suppress_auto_engage",
        ],
    );

    assert_subset(
        "register.proposition",
        &reg_propositions,
        &[
            "as_if_threat_area",
            "massive_virtual_engage",
            "prey_only_target",
        ],
    );

    assert_subset(
        "register.divert",
        &reg_diverts,
        &[
            "skip_public_reveal",
            "spawn_at",
            "spawn_engaged_with_prey",
            "spawn_override",
            "spawn_unengaged",
        ],
    );

    assert_subset(
        "register.duration",
        &reg_durations,
        &[
            "end_of_phase",
            "end_of_round",
            "end_of_turn",
            "this_action",
            "this_attack",
            "this_revelation",
            "this_skill_test",
        ],
    );

    assert_subset(
        "register.lifetime",
        &reg_lifetimes,
        &[
            "duration",
            "until_fired",
            "while_drawn_card_resolving",
            "while_engaged",
            "while_hidden_in_hand",
            "while_in_campaign",
            "while_in_game",
            "while_in_hand",
            "while_in_play",
            "while_setup",
        ],
    );

    assert_subset(
        "register.plan_kind",
        &reg_plan_kinds,
        &["attack_damage", "attack_horror", "discover_clue_amount"],
    );

    assert_subset("register.keyword", &reg_keywords, &["surge"]);

    assert_subset(
        "register.gate",
        &reg_gates,
        &["forbid_reaction", "forbid_revelation", "prey_tie_narrow"],
    );

    assert_subset("unregister.stat", &unreg_stats, &["engagement", "lead"]);

    assert_subset(
        "unregister.lifetime",
        &unreg_lifetimes,
        &[
            "end_of_phase",
            "until_end_of_round",
            "while_drawn_card_resolving",
            "while_engaged",
            "while_in_campaign",
            "while_setup",
        ],
    );

    assert_subset(
        "unregister.scope",
        &unreg_scopes,
        &["all_engaged", "each_other_engaged"],
    );

    assert_subset(
        "hook.primitive:slot",
        &prim_hooks,
        &[
            "move_card:after",
            "move_card:simultaneous",
            "transfer_marker:after",
        ],
    );

    assert_subset(
        "each_in.key",
        &each_in_keys,
        &[
            "at",
            "attached_to",
            "card_code",
            "card_types",
            "controlled_by",
            "controls",
            "designated_patrol_target",
            "engaged",
            "engaged_with",
            "entity",
            "exhausted",
            "host",
            "in",
            "nearest_by_path_from",
            "owns",
            "prey_redirect",
            "printed_prey",
            "revealed",
            "shortest_distance_eq",
            "traits",
            "zones",
        ],
    );

    assert_subset(
        "proj.field",
        &proj_fields,
        &[
            "card_code",
            "card_type",
            "engaged",
            "exhausted",
            "face",
            "has_objective",
            "has_prey_instruction",
            "has_revelation",
            "hidden",
            "host",
            "insane",
            "is_weakness",
            "keywords",
            "killed",
            "prey_designated_only",
            "prey_only_mounted",
            "revealed",
            "skip_public_reveal",
            "spawn_divert",
            "spawn_legal",
            "spawn_override",
            "spawn_prey",
            "spawn_unengaged",
            "traits",
            "victory",
        ],
    );

    assert_subset(
        "char.name",
        &char_names,
        &[
            "actions_remaining",
            "agility",
            "ammo",
            "charge",
            "clue_value",
            "clues",
            "combat",
            "cost",
            "damage",
            "doom",
            "doom_threshold",
            "enemy_damage",
            "enemy_horror",
            "health",
            "horror",
            "intellect",
            "mental_trauma",
            "physical_trauma",
            "remaining_sanity",
            "resources",
            "sanity",
            "secret",
            "supply",
            "unspent_xp",
            "willpower",
        ],
    );

    assert_subset(
        "step.key",
        &step_keys,
        &[
            "ability_kind",
            "action_type",
            "amount",
            "attack_damage",
            "campaign_id",
            "card",
            "cause_source",
            "causing_flow",
            "damage",
            "destination",
            "difficulty",
            "enemy",
            "fail_by",
            "horror",
            "interlude_id",
            "investigator",
            "kind",
            "legs",
            "limit_remaining",
            "location",
            "mode",
            "modified_skill_value",
            "origin",
            "placement",
            "reason",
            "resolution",
            "revealed_symbols",
            "round",
            "scenario_id",
            "skill",
            "source",
            "spawn_at",
            "subject",
            "subject_kind",
            "subjects",
            "succeed_by",
            "target",
            "token",
            "token_kind",
            "token_modifier",
            "turn_ends",
        ],
    );

    assert_subset("move_card.index", &move_indexes, &["bottom", "top"]);
    assert_subset("repeat.order", &repeat_orders, &["player_order"]);
    assert_subset("select.mode", &select_modes, &["assign"]);
    assert_subset(
        "action_type",
        &action_types,
        &[
            "draw",
            "engage",
            "evade",
            "fight",
            "gain_resource",
            "investigate",
            "move",
            "parley",
            "resign",
        ],
    );

    assert_subset(
        "expr.op",
        &expr_ops,
        &[
            "add",
            "all",
            "always",
            "any",
            "causing",
            "char",
            "chronicle_count",
            "chronicle_entries",
            "chronicle_has",
            "cmp",
            "collected_reactions",
            "connected_to",
            "count",
            "div",
            "each_in",
            "eq",
            "extrema",
            "filter_where",
            "gate_mounted",
            "includes",
            "lit",
            "max_val",
            "memory",
            "min",
            "mul",
            "neg",
            "not",
            "performing_is",
            "prey_designated_target",
            "printed_prey",
            "proj",
            "ref",
            "set",
            "set_diff",
            "set_inter",
            "set_union",
            "shortest_distance",
            "step",
            "sub",
            "success",
            "sum",
            "test_kind",
            "top_card",
            "var",
            "zone_class",
        ],
    );
}

fn collect_expr_ops(
    v: &Value,
    out: &mut BTreeSet<String>,
    step_keys: &mut BTreeSet<String>,
) {
    match v {
        Value::Object(map) => {
            if map.len() == 1 {
                let (k, arg) = map.iter().next().unwrap();
                // Skip quantity wrapper keys (`exact`/`min`/`max`) and target wrapper (`of`)
                if matches!(k.as_str(), "exact" | "min" | "max" | "of") && arg.is_object() {
                    collect_expr_ops(arg, out, step_keys);
                    return;
                }
                out.insert(k.clone());
                if k == "step" {
                    if let Some(s) = arg.as_str() {
                        step_keys.insert(s.to_string());
                    }
                    return;
                }
                // Recurse into sub-expressions (skipping literal payloads & `each_in` non-expr metadata)
                if k != "lit" && k != "each_in" && k != "memory" && k != "ref" && k != "var" {
                    collect_expr_ops(arg, out, step_keys);
                } else if k == "each_in" {
                    if let Some(obj) = arg.as_object() {
                        for (fk, fv) in obj {
                            if !matches!(
                                fk.as_str(),
                                "entity"
                                    | "zones"
                                    | "card_types"
                                    | "traits"
                                    | "revealed"
                                    | "exhausted"
                                    | "engaged"
                            ) {
                                collect_expr_ops(fv, out, step_keys);
                            }
                        }
                    }
                }
            } else {
                for (k, val) in map {
                    if !matches!(k.as_str(), "land" | "bind" | "field" | "name" | "op" | "mode" | "order") {
                        collect_expr_ops(val, out, step_keys);
                    }
                }
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_expr_ops(item, out, step_keys);
            }
        }
        _ => {}
    }
}
