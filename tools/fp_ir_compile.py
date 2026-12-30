#!/usr/bin/env python3
"""Compile FP AbilitySpec text IR into loadable JSON, then validate."""

from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any

STORE = Path(__file__).resolve().parents[1]
DOCS = STORE / "docs"

KINDS = {
    "reaction",
    "forced",
    "free",
    "action",
    "play",
    "constant",
    "skill",
    "keyword",
    "revelation",
    "instruction",
}
REFS = {
    "controller",
    "source",
    "performing",
    "triggerer",
    "active_investigator",
    "lead_investigator",
    "current_agenda",
    "current_act",
}
ACTIVE_ZONES = {"hand", "committed", "discard", "play"}
LIMIT_PERIODS = {"round", "phase", "game", "turn", "test_or_ability"}
TEST_KINDS = {"attack", "evasion_attempt", "investigation"}
ACTION_TYPES = {
    "draw",
    "gain_resource",
    "activate",
    "play",
    "move",
    "investigate",
    "engage",
    "evade",
    "fight",
    "parley",
    "resign",
    "end_turn",
}
TOKEN_KINDS = {
    "action",
    "ammo",
    "charge",
    "clue",
    "damage",
    "doom",
    "horror",
    "resource",
    "secret",
    "supply",
}
CARD_TYPES = {
    "asset",
    "event",
    "skill",
    "treachery",
    "enemy",
    "location",
    "investigator",
    "agenda",
    "act",
    "scenario_reference",
}
SUBJECT_KINDS = {"investigator", "enemy", "attachment", "marker"}
ZONE_CLASSES = {"in_play", "out_of_play"}
SKILLS = {"willpower", "intellect", "combat", "agility", "wild", "choice"}
CHAOS_SYMBOLS = {"skull", "cultist", "tablet", "elder_thing", "auto_fail", "elder_sign"}
DIVERT_NAMES = {
    "spawn_at",
    "spawn_engaged_with_prey",
    "spawn_override",
    "spawn_unengaged",
    "skip_public_reveal",
}
PLACEMENT_MODES = {"enter_threat", "virtual"}
DEAL_KINDS = {"damage", "horror"}
LIFETIMES = {
    "duration",
    "end_of_phase",
    "until_end_of_round",
    "until_fired",
    "while_drawn_card_resolving",
    "while_engaged",
    "while_hidden_in_hand",
    "while_in_campaign",
    "while_in_game",
    "while_in_hand",
    "while_in_play",
    "while_setup",
}
DURATIONS = {
    "end_of_phase",
    "end_of_round",
    "end_of_turn",
    "this_action",
    "this_attack",
    "this_revelation",
    "this_skill_test",
}
KEYWORDS = {
    "hunter",
    "patrol",
    "surge",
    "peril",
    "hidden",
    "aloof",
    "massive",
    "retaliate",
    "alert",
    "elusive",
    "seal",
    "doomed",
}
STATS = {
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
}
FLOW_NAMED_STEPS: dict[str, set[str]] = {
    "seq.campaign": {
        "campaign_setup",
        "scenario_transition",
        "interlude",
        "resolve_outcome",
        "purchase_window",
    },
    "seq.setup": {
        "choose_investigators",
        "apply_trauma",
        "choose_lead",
        "shuffle_investigator_decks",
        "assemble_token_pool",
        "assemble_chaos_bag",
        "starting_resources",
        "opening_hands",
        "read_intro",
        "scenario_setup",
        "set_agenda_deck",
        "set_act_deck",
        "place_reference",
        "game_begins",
    },
    "seq.round": {"round_begins", "round_ends"},
    "seq.mythos": {"phase_begins", "place_doom", "draw_encounter", "phase_ends"},
    "seq.investigation": {"phase_begins", "turn_begins", "take_action", "turn_ends", "phase_ends"},
    "seq.enemy": {"phase_begins", "hunter_move", "engaged_attacks", "phase_ends"},
    "seq.upkeep": {
        "phase_begins",
        "flip_mini_cards",
        "ready_exhausted",
        "draw_and_resource",
        "check_hand_size",
        "phase_ends",
    },
    "seq.draw": {"draw_card", "resolve_drawn"},
    "seq.skill_test": {
        "begin",
        "commit",
        "apply_symbols",
        "determine_skill",
        "determine_success",
        "apply_results",
        "end",
    },
}
ALL_NAMED_STEPS: set[str] = set().union(*FLOW_NAMED_STEPS.values())
BIND_OUTPUT_KEYS = {"bind_key", "bind_picked", "bind_cancelled"}
ENTITY_ONLY_ENV_KEYS = {
    "target",
    "enemy",
    "investigator",
    "card",
    "cards",
    "bearer",
    "owner",
    "subject",
    "location",
    "amount_plan",
    "a",
    "b",
}
ENTITIES = {"investigator", "enemy", "location", "card", "region", "amount_leg"}
CARD_TYPE_ENTITIES = {
    "asset",
    "event",
    "skill",
    "treachery",
    "agenda",
    "act",
    "scenario_reference",
}
REL_DOT_FIELDS = {
    "location": ("location", "at"),
    "owner": ("investigator", "owns"),
    "controller": ("investigator", "controls"),
}
REGION_DOT_FIELDS = {
    "hand": "hand",
    "deck": "investigator_deck",
    "discard": "investigator_discard",
    "threat_area": "threat_area",
    "transit": "transit",
    "opening_weakness": "opening_weakness",
    "mulligan_aside": "mulligan_aside",
    "campaign_deck": "campaign_deck",
}
CHAR_FIELDS = {
    "clues",
    "clue_value",
    "doom",
    "doom_threshold",
    "resources",
    "actions_remaining",
    "damage",
    "horror",
    "health",
    "sanity",
    "remaining_sanity",
    "remaining_health",
    "shroud",
    "enemy_fight",
    "enemy_evade",
    "enemy_damage",
    "enemy_horror",
    "physical_trauma",
    "mental_trauma",
    "unspent_xp",
    "cost",
    "willpower",
    "intellect",
    "combat",
    "agility",
}
PROJ_FIELDS = {
    "card_type",
    "card_code",
    "face",
    "traits",
    "keywords",
    "host",
    "is_weakness",
    "hidden",
    "has_revelation",
    "has_objective",
    "revealed",
    "exhausted",
    "engaged",
    "killed",
    "insane",
    "victory",
    "skip_public_reveal",
    "has_prey_instruction",
    "prey_designated_only",
    "prey_only_mounted",
    "spawn_unengaged",
    "spawn_override",
    "spawn_divert",
    "spawn_legal",
    "spawn_prey",
}
BOOL_PROJ_FIELDS = {
    "is_weakness",
    "hidden",
    "has_revelation",
    "has_objective",
    "revealed",
    "exhausted",
    "engaged",
    "killed",
    "insane",
    "skip_public_reveal",
    "has_prey_instruction",
    "prey_designated_only",
    "prey_only_mounted",
    "spawn_unengaged",
    "spawn_override",
}
SET_ALGEBRA_KEYS = {"set_union", "set_intersect", "set_diff", "filter_where", "extrema"}
SET_CONT_OPS = {"|", "&", "\\", "except", "where", "max_by", "min_by"}
NAMED_SETS = {
    "campaign_investigator_cards",
    "scenario_special_types",
    "collected_reactions",
    "encounter_deck",
    "encounter_discard",
    "set_aside",
    "transit",
    "opening_weakness",
    "mulligan_aside",
    "doom_in_play",
    "clear_all_in_play",
    "investigators_in_game",
    "investigators",
    "cards_in_hand_of",
    "collection",
    "cultist_deck",
}
ZONES = {
    "hand",
    "investigator_deck",
    "investigator_discard",
    "encounter_deck",
    "encounter_discard",
    "play",
    "play_area",
    "committed",
    "transit",
    "opening_weakness",
    "mulligan_aside",
    "limbo",
    "threat_area",
    "set_aside",
    "victory_display",
    "removed_from_game",
    "campaign_deck",
    "agenda_deck",
    "act_deck",
    "scenario_reference",
    "chaos_bag",
    "current_agenda",
    "current_act",
}
STEP_FIELDS = {
    "subject",
    "subject_kind",
    "exhausted",
    "engaged",
    "origin",
    "destination",
    "location",
    "target",
    "enemy",
    "damage",
    "horror",
    "fail_by",
    "succeed_by",
    "subjects",
    "legs",
    "causing_flow",
    "cause_source",
    "phase",
    "boundary",
    "token_modifier",
    "attack_kind",
    "attack_damage",
    "spawn_at",
    "investigator",
    "amount",
    "initiation_kind",
    "limit_remaining",
    "ability_kind",
    "card",
    "source",
    "skill",
    "round",
    "action_type",
    "kind",
    "token",
    "resolution",
    "placement",
    "modified_skill_value",
    "token_kind",
    "revealed_symbols",
    "campaign_id",
    "scenario_id",
    "interlude_id",
    "difficulty",
    "reason",
}
FLOW_FRAME_FIELDS: dict[str, set[str]] = {
    "seq.campaign": {
        "campaign_id",
        "scenario_id",
        "interlude_id",
        "resolution",
        "investigator",
        "difficulty",
    },
    "seq.initiation": {
        "subject",
        "card",
        "investigator",
        "ability_kind",
        "action_type",
        "initiation_kind",
        "play_form",
        "cost_delta",
        "limit_remaining",
    },
    "seq.perform": {
        "subject",
        "card",
        "investigator",
        "ability_kind",
        "action_type",
        "limit_remaining",
        "token",
    },
    "seq.draw": {"investigator", "amount", "source", "causing_flow", "cause_source"},
    "seq.mulligan": {"investigator", "amount"},
    "seq.enter_hand": {"subject", "card", "investigator", "causing_flow", "cause_source"},
    "seq.effect.revelation": {"investigator"},
    "seq.encounter.spawn": {"subject", "spawn_at", "location", "investigator"},
    "seq.skill_test": {"skill", "investigator", "enemy", "location"},
    "seq.chaos.reveal": {"subject", "token", "token_kind", "token_modifier", "modified_skill_value"},
    "seq.chaos.return": {"subject", "token"},
    "seq.effect.move": {"subject", "subject_kind", "origin", "destination", "causing_flow", "cause_source"},
    "seq.engage": {"subject", "target", "enemy", "investigator", "placement"},
    "seq.enemy.attack": {"subject", "target", "enemy", "investigator", "attack_kind", "attack_damage"},
    "seq.effect.evade": {"subject", "enemy", "investigator"},
    "seq.effect.deal": {
        "target",
        "kind",
        "amount",
        "damage",
        "horror",
        "subjects",
        "legs",
        "causing_flow",
        "cause_source",
    },
    "seq.effect.apply": {
        "target",
        "kind",
        "amount",
        "damage",
        "horror",
        "subjects",
        "legs",
        "causing_flow",
        "cause_source",
    },
    "seq.effect.heal": {"target", "kind", "amount"},
    "seq.effect.gain_resource": {"investigator", "amount"},
    "seq.effect.lose_resources": {"investigator", "amount"},
    "seq.effect.discover_clue": {"investigator", "location", "amount"},
    "seq.effect.exhaust": {"subject", "card"},
    "seq.effect.ready": {"subject", "card"},
    "seq.effect.discard_card": {"subject", "card", "investigator", "destination", "causing_flow", "cause_source"},
    "seq.effect.search": {"investigator", "subject"},
    "seq.effect.shuffle": {"investigator"},
    "seq.effect.attach": {"subject", "card", "target"},
    "seq.effect.defeat": {"subject", "cause_source", "causing_flow"},
    "seq.investigator.eliminate": {"subject", "investigator", "reason"},
    "seq.effect.seal": {"subject", "token", "card"},
    "seq.effect.release_seal": {"subject", "token", "card"},
    "seq.interrupt.cancel": {"subject"},
    "seq.interrupt.ignore": {"subject"},
    "seq.replace.instead": {"subject"},
    "seq.setup": {"subject", "investigator", "campaign_id", "scenario_id", "difficulty"},
    "seq.round": {"round", "phase", "boundary"},
    "seq.mythos": {"phase", "boundary", "investigator"},
    "seq.mythos.check_doom_threshold": {"subject"},
    "seq.advance": {"subject"},
    "seq.investigation": {"phase", "boundary", "investigator"},
    "seq.enemy": {"phase", "boundary", "subject", "investigator"},
    "seq.upkeep": {"phase", "boundary", "investigator"},
    "seq.scenario.resolution": {"resolution", "campaign_id", "scenario_id"},
}
STEP_FRAME_FIELDS: dict[tuple[str, str], set[str]] = {
    ("seq.draw", "draw_card"): {"investigator", "source", "card", "subject", "causing_flow", "cause_source"},
    ("seq.draw", "resolve_drawn"): {"subject", "card", "investigator", "causing_flow", "cause_source"},
    ("seq.skill_test", "begin"): {"skill", "investigator", "enemy", "location"},
    ("seq.skill_test", "commit"): {"skill", "investigator", "enemy", "location"},
    ("seq.skill_test", "apply_symbols"): {
        "skill",
        "token",
        "token_kind",
        "token_modifier",
        "revealed_symbols",
        "investigator",
        "enemy",
        "location",
    },
    ("seq.skill_test", "determine_skill"): {
        "skill",
        "modified_skill_value",
        "revealed_symbols",
        "investigator",
        "enemy",
        "location",
    },
    ("seq.skill_test", "determine_success"): {
        "skill",
        "modified_skill_value",
        "fail_by",
        "succeed_by",
        "revealed_symbols",
        "investigator",
        "enemy",
        "location",
    },
    ("seq.skill_test", "apply_results"): {
        "skill",
        "fail_by",
        "succeed_by",
        "revealed_symbols",
        "investigator",
        "enemy",
        "location",
    },
    ("seq.skill_test", "end"): {
        "skill",
        "fail_by",
        "succeed_by",
        "revealed_symbols",
        "investigator",
        "enemy",
        "location",
    },
    ("seq.enemy", "hunter_move"): {"subject"},
    ("seq.enemy", "engaged_attacks"): {"subject", "investigator"},
    ("seq.round", "round_begins"): {"round", "phase", "boundary"},
    ("seq.round", "round_ends"): {"round", "phase", "boundary"},
}
INSERT_FRAME_FIELDS: dict[str, set[str]] = {
    "after_st_1_frame": {"skill", "investigator", "enemy", "location"},
    "after_st_6_after_window": {
        "skill",
        "modified_skill_value",
        "fail_by",
        "succeed_by",
        "revealed_symbols",
        "investigator",
        "enemy",
        "location",
    },
    "in_st_7_batch": {
        "skill",
        "modified_skill_value",
        "fail_by",
        "succeed_by",
        "revealed_symbols",
        "investigator",
        "enemy",
        "location",
    },
    "before_st_8": {
        "skill",
        "fail_by",
        "succeed_by",
        "revealed_symbols",
        "investigator",
        "enemy",
        "location",
    },
}
PRIMITIVE_FRAME_FIELDS: dict[str, set[str]] = {
    "move_card": {"subject", "origin", "destination"},
    "transfer_marker": {"subject", "kind", "amount", "origin", "destination"},
    "set_face": {"subject"},
    "set_exhausted": {"subject"},
    "shuffle": {"subject"},
    "swap_places": {"subject"},
    "register": {"subject"},
    "unregister": {"subject"},
    "chronicle_log": set(),
    "chronicle_remember": set(),
}


def frame_ctx_from_hook(hook: dict[str, Any] | None, ability_kind: str | None = None) -> tuple[Any, ...]:
    if hook is None:
        if ability_kind == "constant":
            return ("constant", None)
        return ("flow", "seq.perform", None)
    if "flow_id" in hook:
        return ("flow", hook["flow_id"], hook.get("step"))
    if "flow_ids" in hook:
        return ("flows", tuple(hook["flow_ids"]), hook.get("step"))
    if "primitive" in hook:
        return ("primitive", hook["primitive"])
    if "window" in hook:
        return ("window", hook["window"])
    return ("flow", "seq.perform", None)


def allowed_step_fields(frame_ctx: tuple[Any, ...]) -> set[str]:
    kind = frame_ctx[0]
    if kind == "flow":
        fid, step = frame_ctx[1], frame_ctx[2]
        if step is not None and (fid, step) in STEP_FRAME_FIELDS:
            return STEP_FRAME_FIELDS[(fid, step)]
        return FLOW_FRAME_FIELDS.get(fid, set())
    if kind == "flows":
        fids, step = frame_ctx[1], frame_ctx[2]
        sets = [allowed_step_fields(("flow", f, step)) for f in fids]
        return set.intersection(*sets) if sets else set()
    if kind == "primitive":
        return PRIMITIVE_FRAME_FIELDS.get(frame_ctx[1], set())
    if kind == "insert":
        return INSERT_FRAME_FIELDS.get(frame_ctx[1], set())
    if kind in {"window", "constant"}:
        return set()
    return set()


def format_frame_ctx(frame_ctx: tuple[Any, ...]) -> str:
    kind = frame_ctx[0]
    if kind == "flow":
        return f"{frame_ctx[1]} step {frame_ctx[2]}" if frame_ctx[2] else frame_ctx[1]
    if kind == "flows":
        f = "[" + ", ".join(frame_ctx[1]) + "]"
        return f"{f} step {frame_ctx[2]}" if frame_ctx[2] else f
    if kind == "primitive":
        return f"primitive {frame_ctx[1]}"
    if kind == "insert":
        return f"seq.skill_test insert {frame_ctx[1]}"
    if kind == "window":
        return f"{frame_ctx[1]}_window"
    if kind == "constant":
        return "static constant（无事件帧）"
    return str(frame_ctx)


DIRECT_PERFORM_KINDS = {"action", "free", "revelation", "play"}


def _is_basic_action(ability_id: str, kind: str, action_type: str | None) -> bool:
    return kind == "action" and bool(action_type) and ability_id == f"action:{action_type}"


def _validate_static_constant_effects(nodes: list[Any], active_zone: str | None, path: str) -> None:
    expected_hand = active_zone == "hand"

    def check(node: Any) -> None:
        if not isinstance(node, dict) or len(node) != 1:
            return
        k = next(iter(node))
        v = node[k]
        if k in {"pass", "empty"}:
            return
        if k == "register":
            lt = v.get("lifetime")
            if expected_hand and lt not in {"while_in_hand", "while_hidden_in_hand"}:
                raise LoadError(
                    f"{path}: zone hand 的静态 constant 须配 lifetime while_in_hand，收到 {lt!r}"
                )
            if not expected_hand and lt in {"while_in_hand", "while_hidden_in_hand"}:
                raise LoadError(
                    f"{path}: lifetime {lt!r} 的静态 constant 须声明 zone hand"
                )
            return
        if k in {"seq", "group"}:
            for item in v:
                check(item)
            return
        if k == "and":
            for side in (v["left"], v["right"]):
                if isinstance(side, dict) and set(side) == {"group"}:
                    for item in side["group"]:
                        check(item)
                else:
                    check(side)
            return
        if k == "if":
            check(v["then"])
            check(v["else"])
            return
        raise LoadError(
            f"{path}: 无 on 挂钩的静态 constant 只能包含声明式 register（收到 {k!r}；若是带时点的持续触发/替代能力请写 on <时点>）"
        )

    for item in nodes:
        check(item)
FILTER_KEYS = {
    "at",
    "in",
    "exhausted",
    "engaged",
    "engaged_with",
    "attached_to",
    "traits",
    "without_traits",
    "any_traits",
    "keywords",
    "keyword_exclude",
    "card_types",
    "owned_by",
    "owns",
    "controlled_by",
    "controls",
    "host",
    "other_than",
    "revealed",
    "card_code",
    "has_revelation",
    "no_enemies",
    "no_investigators",
    "max_remaining_sanity",
    "matching_skill",
    "nearest",
    "farthest",
    "distance_to",
    "prey_redirect",
    "printed_prey",
    "designated_patrol_target",
}
PRIMITIVES = {
    "move_card",
    "shuffle",
    "transfer_marker",
    "set_face",
    "set_exhausted",
    "swap_places",
    "register",
    "unregister",
    "chronicle_log",
    "chronicle_remember",
}
INSERT_AT = {
    "after_st_1": "after_st_1_frame",
    "after_st_6": "after_st_6_after_window",
    "in_st_7": "in_st_7_batch",
    "before_st_8": "before_st_8",
}
TIMING_SLOT = {
    "would": "simultaneous",
    "when": "simultaneous",
    "if": "simultaneous",
    "at": "simultaneous",
    "the first time": "simultaneous",
    "after": "after",
}
RESERVED = {
    "ability",
    "on",
    "when",
    "limit",
    "costs",
    "effects",
    "always",
    "success",
    "test_kind",
    "performing",
    "created",
    "exists",
    "let",
    "if",
    "else",
    "then",
    "and",
    "repeat",
    "until",
    "empty",
    "pass",
    "select",
    "from",
    "where",
    "except",
    "max_by",
    "min_by",
    "once",
    "per",
    "unlimited",
    "group",
    "at",
    "in",
    "true",
    "false",
    "null",
}
FORBIDDEN_SRC = {"eq", "cmp", "all", "any", "not", "includes", "lit", "ref", "matching", "ask", "candidates"}
RETIRED_READS = {
    "location_of",
    "controller_of",
    "zone_of",
    "threat_area_of",
    "connecting_to",
}
CALLS = {
    "zone_class",
    "char",
    "count",
    "sum",
    "max",
    "chronicle_has",
    "chronicle_count",
    "chronicle_entries",
    "connected_to",
    "shortest_distance",
    "causing",
    "proj",
    "prey_designated_target",
    "printed_prey",
    "prey_redirect",
    "gate_mounted",
    "each",
    "union",
    "options",
    "top_card",
}
FLOW_IDS = {
    "seq.campaign",
    "seq.draw",
    "seq.mulligan",
    "seq.enter_hand",
    "seq.effect.revelation",
    "seq.encounter.spawn",
    "seq.initiation",
    "seq.perform",
    "seq.effect.gain_resource",
    "seq.skill_test",
    "seq.chaos.reveal",
    "seq.chaos.return",
    "seq.effect.discard_card",
    "seq.advance",
    "seq.effect.lose_resources",
    "seq.effect.deal",
    "seq.effect.apply",
    "seq.effect.heal",
    "seq.effect.move",
    "seq.engage",
    "seq.effect.discover_clue",
    "seq.enemy.attack",
    "seq.effect.exhaust",
    "seq.effect.ready",
    "seq.effect.search",
    "seq.effect.shuffle",
    "seq.effect.evade",
    "seq.effect.defeat",
    "seq.investigator.eliminate",
    "seq.effect.seal",
    "seq.effect.release_seal",
    "seq.round",
    "seq.mythos",
    "seq.investigation",
    "seq.enemy",
    "seq.upkeep",
    "seq.setup",
    "seq.mythos.check_doom_threshold",
    "seq.interrupt.cancel",
    "seq.interrupt.ignore",
    "seq.replace.instead",
    "seq.effect.attach",
    "seq.scenario.resolution",
}
FACES = {"a", "b", "faceup", "facedown"}
DIFFICULTIES = {"easy", "standard", "hard", "expert"}
REASONS = {"defeat", "resign"}
CHRONICLE_ACTIONS = {"record", "cross_out"}
EXPR_ENUMS: set[str] = (
    ZONES
    | ZONE_CLASSES
    | CARD_TYPES
    | SUBJECT_KINDS
    | ACTION_TYPES
    | KINDS
    | SKILLS
    | CHAOS_SYMBOLS
    | DIVERT_NAMES
    | PLACEMENT_MODES
    | DEAL_KINDS
    | TOKEN_KINDS
    | FACES
    | DIFFICULTIES
    | REASONS
)
ENV_KEY_ENUMS: dict[str, set[str]] = {
    "ability_kind": KINDS,
    "action": CHRONICLE_ACTIONS,
    "action_type": ACTION_TYPES,
    "apply_mode": {"consume_choose_one_leg"},
    "as_token": CHAOS_SYMBOLS,
    "attack_kind": {"alert", "opportunity", "phase", "retaliate"},
    "card_type": CARD_TYPES,
    "destination": ZONES,
    "difficulty": DIFFICULTIES,
    "difficulty_bind": {"enemy_evade", "enemy_fight", "shroud"},
    "divert": DIVERT_NAMES,
    "duration": DURATIONS,
    "extra_cost": {"exhaust_source", "spend_use"},
    "extra_cost_token": TOKEN_KINDS,
    "face": FACES,
    "from_token": CHAOS_SYMBOLS,
    "gate": {"forbid_reaction", "forbid_revelation", "prey_tie_narrow"},
    "index": {"top", "bottom"},
    "keyword": KEYWORDS,
    "kind": TOKEN_KINDS | CHAOS_SYMBOLS,
    "lifetime": LIFETIMES,
    "mode": {"attempt", "auto", "branch", "effect", "look_at", "override"},
    "move_kind": {"move", "move_to"},
    "op": {"add", "sub", "mul", "set", "negate"},
    "order": {"player_order"},
    "outcome": {"add_to_hand", "draw"},
    "placement": PLACEMENT_MODES,
    "plan_kind": {"attack_damage", "attack_horror", "discover_clue_amount"},
    "play_form": {"play_action", "fast_window", "fast_timing", "immediate"},
    "proposition": {"as_if_threat_area", "massive_virtual_engage", "prey_only_target"},
    "reason": REASONS,
    "restriction": {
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
    },
    "rule": {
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
    },
    "scope": {"all_engaged", "each_other_engaged"},
    "sequence": {"current"},
    "skill": {"willpower", "intellect", "combat", "agility"},
    "source": ZONES | {"scenario_reference_or_elder_sign"},
    "source_zone": {"hand", "discard_top"},
    "stat": STATS,
    "step": ALL_NAMED_STEPS,
    "subject_kind": SUBJECT_KINDS,
    "target_kind": {
        "attack_damage",
        "chaos_token",
        "damage_horror",
        "default_discover_clue",
        "discard_card",
        "discover_clue",
        "reveal_chaos_token",
        "revelation",
        "sequence",
        "skill_discard",
    },
    "test_kind": TEST_KINDS,
    "timing": {"when_the_game_ends"},
    "to": ZONES,
    "token": TOKEN_KINDS,
    "treat_as": CHAOS_SYMBOLS,
    "window": {"any", "during_controller_turn"},
}
REGISTER_DISCRIMINATORS = (
    "stat",
    "plan_kind",
    "divert",
    "gate",
    "restriction",
    "proposition",
    "listener_fire",
    "keyword",
    "rule",
)
REGISTER_FAMILY_SCHEMAS: dict[str, tuple[set[str], set[str]]] = {
    "stat": (
        {"stat"},
        {"stat", "bearer", "op", "value", "restrict_trait", "enemy", "investigator", "scenario_special_types"},
    ),
    "plan_kind": (
        {"bearer", "plan_kind", "op", "value"},
        {"bearer", "plan_kind", "op", "value", "apply_mode"},
    ),
    "divert": (
        {"bearer", "divert"},
        {"bearer", "divert", "spawn_legal", "spawn_prey"},
    ),
    "gate": (
        {"gate"},
        {"gate", "bearer", "criterion"},
    ),
    "restriction": (
        {"bearer", "restriction"},
        {"bearer", "restriction", "except", "exclude_trait"},
    ),
    "proposition": (
        {"bearer", "proposition"},
        {"bearer", "proposition", "designated"},
    ),
    "listener_fire": (
        {"bearer", "listener_fire"},
        {"bearer", "listener_fire", "fires", "body"},
    ),
    "keyword": (
        {"bearer", "keyword"},
        {"bearer", "keyword"},
    ),
    "rule": (
        {"bearer", "rule"},
        {"bearer", "rule"},
    ),
}
REGISTER_RULE_SCHEMAS: dict[str, tuple[set[str], set[str]]] = {
    "auto_succeed": (set(), set()),
    "blank_text_box": (set(), set()),
    "commit_only_own_test": (set(), set()),
    "connect_locations": ({"target"}, {"target"}),
    "double_negative_chaos_modifiers": (set(), set()),
    "dual_act_agenda": (set(), set()),
    "discard_if_zero_token": ({"token"}, {"token"}),
    "max_committed_per_test": ({"max"}, {"max"}),
    "treat_chaos_token": ({"from_token", "as_token"}, {"from_token", "as_token"}),
    "override_investigation_skill": ({"skill"}, {"skill"}),
    "substitute_skill": ({"skill", "for_skills"}, {"skill", "for_skills"}),
    "play_path": (
        {"mode"},
        {
            "mode",
            "path_key",
            "card_type",
            "trait",
            "source_zone",
            "play_form",
            "window",
            "cost_delta",
            "extra_cost",
            "extra_cost_token",
            "extra_cost_amount",
            "skill_value_delta",
        },
    ),
    "first_action_extra_cost": ({"actions", "extra_actions"}, {"actions", "extra_actions"}),
}
UNREGISTER_ALLOWED = {"lifetime", "bearer", "stat", "divert", "gate", "restriction", "investigator", "scope"}
OBJECT_BARE_ENUMS: set[str] = (
    FLOW_IDS
    | ALL_NAMED_STEPS
    | {"simultaneous", "resolve", "after", "would", "when", "if", "at"}
    | EXPR_ENUMS
)
TOP_KEYS = {
    "card_code",
    "campaign_id",
    "scenario_id",
    "ability_id",
    "ability_kind",
    "active_zone",
    "action_type",
    "play_form",
    "hook",
    "condition",
    "limit",
    "costs",
    "effects",
}
CANDIDATE_KEYS = {
    "entity",
    "at",
    "in",
    "zones",
    "exhausted",
    "engaged",
    "engaged_with",
    "attached_to",
    "traits",
    "keywords",
    "keyword_exclude",
    "card_types",
    "card_code",
    "owned_by",
    "owns",
    "controlled_by",
    "controls",
    "host",
    "has_revelation",
    "other_than",
    "revealed",
    "no_enemies",
    "no_investigators",
    "max_remaining_sanity",
    "matching_skill",
    "nearest_by_path_from",
    "farthest_by_path_from",
    "printed_prey",
    "shortest_distance_eq",
    "prey_only_legal",
    "prey_redirect",
    "designated_patrol_target",
    "matching",
}


class CompileError(Exception):
    def __init__(self, message: str, line: int = 0, col: int = 0):
        super().__init__(f"{line}:{col}: {message}" if line else message)
        self.line = line
        self.col = col


@dataclass
class Tok:
    kind: str
    value: str
    line: int
    col: int


def tokenize(src: str) -> list[Tok]:
    tokens: list[Tok] = []
    i = 0
    line = 1
    col = 1
    n = len(src)

    def adv(k: int = 1) -> None:
        nonlocal i, line, col
        for _ in range(k):
            if i < n and src[i] == "\n":
                line += 1
                col = 1
            else:
                col += 1
            i += 1

    while i < n:
        ch = src[i]
        if ch in " \t\r\n":
            adv()
            continue
        if src.startswith("//", i) or src.startswith("--", i):
            while i < n and src[i] != "\n":
                adv()
            continue
        start_line, start_col = line, col
        if ch == '"':
            adv()
            buf = []
            while i < n and src[i] != '"':
                if src[i] == "\\" and i + 1 < n:
                    buf.append(src[i + 1])
                    adv(2)
                else:
                    buf.append(src[i])
                    adv()
            if i >= n:
                raise CompileError("未闭合字符串", start_line, start_col)
            adv()
            tokens.append(Tok("string", "".join(buf), start_line, start_col))
            continue
        if ch.isdigit() or (ch == "-" and i + 1 < n and src[i + 1].isdigit() and (not tokens or tokens[-1].value in {":", "(", ",", "[", "==", "!=", "<", "<=", ">", ">="})):
            j = i + 1 if ch == "-" else i
            while j < n and src[j].isdigit():
                j += 1
            tokens.append(Tok("int", src[i:j], start_line, start_col))
            adv(j - i)
            continue
        if src.startswith("seq.", i):
            j = i + 4
            while j < n and (src[j].isalnum() or src[j] in "._"):
                j += 1
            tokens.append(Tok("flow", src[i:j], start_line, start_col))
            adv(j - i)
            continue
        if ch.isalpha() or ch == "_":
            j = i + 1
            while j < n and (src[j].isalnum() or src[j] == "_"):
                j += 1
            word = src[i:j]
            kind = "kw" if word in RESERVED or word in FILTER_KEYS or word in ENTITIES else "ident"
            if word in {"true", "false"}:
                kind = "bool"
            if word == "null":
                kind = "null"
            tokens.append(Tok(kind, word, start_line, start_col))
            adv(j - i)
            continue
        two = src[i : i + 2]
        if two in {"&&", "||", "==", "!=", "<=", ">=", "..", "=>"}:
            tokens.append(Tok("op", two, start_line, start_col))
            adv(2)
            continue
        if ch in "+-*<>=!:,.(){}[]|&\\":
            tokens.append(Tok("op", ch, start_line, start_col))
            adv()
            continue
        raise CompileError(f"未知记号 {ch!r}", start_line, start_col)
    tokens.append(Tok("eof", "", line, col))
    return tokens


class Parser:
    def __init__(self, src: str, filename: str = ""):
        self.src = src
        self.filename = filename
        self.toks = tokenize(src)
        self.i = 0
        self.binds: set[str] = set()
        self.block_binds: set[str] = set()
        self.partial_binds: set[str] = set()
        self.option_binds: dict[str, set[str]] = {}
        self.lambda_vars: list[str] = []
        self.frame_stack: list[tuple[Any, ...]] = [("flow", "seq.perform", None)]
        self._last_atom_bare: bool = False

    def current_frame(self) -> tuple[Any, ...]:
        return self.frame_stack[-1]

    def check_step_field(self, field: str) -> None:
        if field not in STEP_FIELDS:
            raise self.err(f"未知帧字段 step.{field}")
        frame = self.current_frame()
        allowed = allowed_step_fields(frame)
        if field not in allowed:
            raise self.err(
                f"帧 {format_frame_ctx(frame)} 无字段 step.{field}（允许：{sorted(allowed)}）"
            )

    def register_bind(self, name: str) -> None:
        forbidden = (
            RESERVED
            | REFS
            | ZONES
            | NAMED_SETS
            | ENTITIES
            | CARD_TYPE_ENTITIES
            | {"subject", "step", "gate_mounted", "it"}
        )
        if name in forbidden:
            raise self.err(f"绑定名 {name!r} 与保留字/座位/区名/集合名冲突")
        if name in self.block_binds or name in self.binds:
            raise self.err(f"重复绑定 {name!r}")
        self.binds.add(name)
        self.block_binds.add(name)
        self.partial_binds.discard(name)

    def cur(self) -> Tok:
        return self.toks[self.i]

    def peek(self, k: int = 1) -> Tok:
        j = min(self.i + k, len(self.toks) - 1)
        return self.toks[j]

    def err(self, msg: str) -> CompileError:
        t = self.cur()
        where = f"{self.filename}:" if self.filename else ""
        return CompileError(f"{where}{msg}，看到 {t.kind} {t.value!r}", t.line, t.col)

    def eat(self, value: str | None = None, kind: str | None = None) -> Tok:
        t = self.cur()
        if kind and t.kind != kind:
            raise self.err(f"期望 {kind}")
        if value and t.value != value:
            raise self.err(f"期望 {value}")
        self.i += 1
        return t

    def accept(self, value: str) -> bool:
        if self.cur().value == value:
            self.i += 1
            return True
        return False

    def _reset_ability_state(self) -> None:
        self.binds = set()
        self.block_binds = set()
        self.partial_binds = set()
        self.option_binds = {}
        self.lambda_vars = []
        self.frame_stack = [("flow", "seq.perform", None)]
        self._last_atom_bare = False

    def parse_program(self) -> list[dict[str, Any]]:
        out: list[dict[str, Any]] = []
        while self.cur().kind != "eof":
            if self.cur().value == "card" and self.peek().kind == "string":
                out.extend(self.parse_scoped_block("card", "card_code"))
            elif self.cur().value == "campaign" and self.peek().kind == "string":
                out.extend(self.parse_scoped_block("campaign", "campaign_id"))
            elif self.cur().value == "scenario" and self.peek().kind == "string":
                out.extend(self.parse_scoped_block("scenario", "scenario_id"))
            elif self.cur().value == "ability":
                self._reset_ability_state()
                out.append(self.parse_program_ability())
            else:
                raise self.err("顶层只允许 card / campaign / scenario \"<id>\" { ... } 或 ability ...")
        if not out:
            raise self.err("程序块不能为空")
        return out

    def parse_scoped_block(self, kw: str, field: str) -> list[dict[str, Any]]:
        self.eat(kw)
        code = self.eat(kind="string").value
        if not re.fullmatch(r"[0-9A-Za-z_:-]+", code):
            raise self.err(f"非法 {field} {code!r}")
        self.eat("{")
        abilities: list[dict[str, Any]] = []
        seen_local: set[str] = set()
        while self.cur().value != "}":
            self._reset_ability_state()
            ab = self.parse_program_ability()
            raw_id = ab["ability_id"]
            if raw_id in seen_local:
                raise self.err(f"{kw} {code!r} 内重复 ability_id {raw_id!r}")
            seen_local.add(raw_id)
            full_id = raw_id if raw_id.startswith(f"{code}:") else f"{code}:{raw_id}"
            ordered: dict[str, Any] = {field: code, "ability_id": full_id}
            for k, v in ab.items():
                if k not in {field, "ability_id"}:
                    ordered[k] = v
            abilities.append(ordered)
        self.eat("}")
        if not abilities:
            raise self.err(f"{kw} {code!r} 块内至少须有 1 条 ability")
        return abilities

    def parse_program_ability(self) -> dict[str, Any]:
        self.eat("ability")
        ability_id = self.parse_ability_id()
        self.eat(":")
        kind = self.eat(kind="ident").value if self.cur().kind in {"ident", "kw"} else self.eat().value
        if kind not in KINDS:
            raise self.err(f"未知 ability_kind {kind}")
        if kind == "constant":
            self.frame_stack = [("constant", None)]
        self.eat("{")
        active_zone = None
        action_type = None
        play_form = None
        hook = None
        condition: Any = {"always": None}
        limit: Any = "unlimited"
        costs: list[Any] = []
        effects = None
        while self.cur().value != "}":
            v = self.cur().value
            if v == "zone":
                self.eat("zone")
                active_zone = self.eat().value
                if active_zone not in ACTIVE_ZONES:
                    raise self.err(f"未知 active_zone {active_zone!r}")
            elif v == "action":
                self.eat("action")
                action_type = self.eat().value
                if action_type not in ACTION_TYPES:
                    raise self.err(f"未知 action_type {action_type!r}")
            elif v == "play":
                self.eat("play")
                self.eat("fast")
                play_form = "fast_timing" if self.accept("timed") else "fast_window"
            elif v == "on":
                hook = self.parse_hook()
                self.frame_stack = [frame_ctx_from_hook(hook, kind)]
            elif v == "when":
                self.eat("when")
                if self.accept("always"):
                    condition = {"always": None}
                else:
                    condition = self.parse_cond()
            elif v == "limit":
                limit = self.parse_limit()
            elif v == "costs":
                self.eat("costs")
                costs = self.parse_block_body()
            elif v == "effects":
                self.eat("effects")
                effects = self.parse_block_body()
            else:
                raise self.err("能力块内未知头")
        self.eat("}")
        if effects is None:
            raise CompileError("缺 effects")
        if not effects:
            raise CompileError("效果不能空")
        if play_form and kind != "play":
            raise CompileError("非 play 不能写 play fast")
        if kind == "constant":
            if hook is not None:
                if hook.get("slot") == "resolve":
                    raise CompileError(
                        f"{self.filename}: constant 禁止挂 resolve（含假的 on seq.perform resolve）；静态持续请省略 on，带时点持续请写具体时点钩子（would/when/after）"
                    )
            else:
                if costs:
                    raise CompileError(f"{self.filename}: 静态 constant 不能写 costs")
                if limit != "unlimited":
                    raise CompileError(f"{self.filename}: 静态 constant 不能写 limit")
        elif hook is None:
            if _is_basic_action(ability_id, kind, action_type):
                pass
            elif kind in DIRECT_PERFORM_KINDS and play_form != "fast_timing":
                hook = {"flow_id": "seq.perform", "slot": "resolve"}
            else:
                raise CompileError(f"{self.filename}: {kind}（或 play fast timed）缺 on")
        elif kind == "play" and play_form == "fast_timing" and hook.get("slot") == "resolve":
            raise CompileError(f"{self.filename}: play fast timed 须挂具体时点，不能挂 resolve")
        out: dict[str, Any] = {
            "ability_id": ability_id,
            "ability_kind": kind,
        }
        if active_zone:
            out["active_zone"] = active_zone
        if action_type:
            out["action_type"] = action_type
        if play_form:
            out["play_form"] = play_form
        if hook:
            out["hook"] = hook
        out["condition"] = condition
        out["limit"] = limit
        out["costs"] = costs
        out["effects"] = effects
        return out

    def parse_ability_id(self) -> str:
        first = self.eat().value
        if self.accept(":"):
            second = self.eat().value
            return f"{first}:{second}"
        return first

    def parse_hook(self) -> dict[str, Any]:
        self.eat("on")
        if self.accept("response_window"):
            return {"window": "response", "slot": "resolve"}
        if self.accept("["):
            flows = [self.eat(kind="flow").value]
            while self.accept(","):
                flows.append(self.eat(kind="flow").value)
            self.eat("]")
            for f in flows:
                if f not in FLOW_IDS:
                    raise self.err(f"未列 hook.flow_id {f!r}")
            hook: dict[str, Any] = {"flow_ids": flows}
        elif self.cur().kind == "flow":
            flow_id = self.eat(kind="flow").value
            if flow_id not in FLOW_IDS:
                raise self.err(f"未列 hook.flow_id {flow_id!r}")
            hook = {"flow_id": flow_id}
        else:
            prim = self.eat().value
            if prim not in PRIMITIVES:
                raise self.err(f"未知挂钩 {prim}")
            hook = {"primitive": prim}
        if self.accept("step"):
            step_name = self.eat().value
            if "flow_id" in hook:
                valid_steps = FLOW_NAMED_STEPS.get(hook["flow_id"], set())
                if step_name not in valid_steps:
                    raise self.err(
                        f"{hook['flow_id']} 无具名步 {step_name!r}（允许：{sorted(valid_steps)}）"
                    )
            elif "flow_ids" in hook:
                for f in hook["flow_ids"]:
                    valid_steps = FLOW_NAMED_STEPS.get(f, set())
                    if step_name not in valid_steps:
                        raise self.err(
                            f"{f} 无具名步 {step_name!r}（允许：{sorted(valid_steps)}）"
                        )
            else:
                raise self.err("primitive 挂钩不能写 step")
            hook["step"] = step_name
        if self.accept("resolve"):
            hook["slot"] = "resolve"
            return hook
        timing = self.parse_timing()
        hook["slot"] = TIMING_SLOT[timing]
        hook["timing_word"] = timing
        return hook

    def parse_timing(self) -> str:
        if self.cur().value == "the":
            self.eat("the")
            self.eat("first")
            self.eat("time")
            return "the first time"
        word = self.eat().value
        if word not in TIMING_SLOT:
            raise self.err("缺时点用语或 resolve")
        return word

    def parse_limit(self) -> Any:
        self.eat("limit")
        if self.accept("unlimited"):
            return "unlimited"
        if self.accept("group"):
            self.eat("once")
            self.eat("per")
            period = self.eat().value
            if period not in LIMIT_PERIODS:
                raise self.err(f"未知 limit 周期 {period!r}")
            return {"group_once_per": period}
        if self.accept("once"):
            self.eat("per")
            period = self.eat().value
            if period not in LIMIT_PERIODS:
                raise self.err(f"未知 limit 周期 {period!r}")
            return {"once_per": period}
        n = int(self.eat(kind="int").value)
        self.eat("per")
        period = self.eat().value
        if period not in LIMIT_PERIODS:
            raise self.err(f"未知 limit 周期 {period!r}")
        return {"per": period, "n": n}

    def parse_block_body(self) -> list[Any]:
        self.eat("{")
        stmts = []
        while self.cur().value != "}":
            st = self.parse_stmt()
            if isinstance(st, list):
                st = st[0] if len(st) == 1 else {"seq": st}
            _check_untruncated_connector(st, self)
            stmts.append(st)
        self.eat("}")
        return stmts

    def parse_stmt(self) -> Any:
        left = self.parse_and_stmt()
        if self.accept("then"):
            right = self.parse_stmt()
            return {"then": {"before": group_of(left), "then": group_of(right)}}
        return left

    def parse_and_stmt(self) -> Any:
        left = self.parse_primary_stmt()
        if self.accept("and"):
            right = self.parse_and_stmt()
            return {"and": {"left": group_of(left), "right": group_of(right)}}
        return left

    def parse_primary_stmt(self) -> Any:
        v = self.cur().value
        if v == "{":
            stmts = self.parse_block_body()
            if not stmts:
                raise self.err("序列组块不能空")
            return stmts
        if v == "let":
            return self.parse_let()
        if v == "if":
            return self.parse_if()
        if v == "repeat":
            return self.parse_repeat()
        if v == "select":
            return self.parse_select()
        if v == "candidates":
            raise self.err("candidates 已改名 select，请写 select [optional] [assign] [<数量>] <名> from ...")
        if v == "pay_costs":
            self.eat("pay_costs")
            return {"pay_costs": None}
        if v == "resolve_effects":
            self.eat("resolve_effects")
            return {"resolve_effects": None}
        if v == "consume_limit":
            self.eat("consume_limit")
            self.eat("(")
            self.eat(")")
            return {"consume_limit": None}
        if v == "empty":
            self.eat("empty")
            return {"empty": None}
        if v == "pass":
            self.eat("pass")
            return {"pass": None}
        if self.cur().kind == "flow":
            return self.parse_flow()
        if v in PRIMITIVES:
            return self.parse_primitive()
        if v in FORBIDDEN_SRC:
            raise self.err(f"源程序禁止 {v}")
        raise self.err("未知语句")

    def parse_let(self) -> Any:
        self.eat("let")
        name = self.eat().value
        self.eat("=")
        val = self.parse_value(prefer_set=True)
        self.register_bind(name)
        return {"query": {"bind_key": name, "val": as_val(val)}}

    def parse_if(self) -> Any:
        self.eat("if")
        pred = self.parse_cond()
        outer_binds = set(self.binds)
        outer_block = set(self.block_binds)
        outer_partial = set(self.partial_binds)
        outer_opts = dict(self.option_binds)

        self.binds = set(outer_binds)
        self.block_binds = set()
        self.option_binds = dict(outer_opts)
        then_body = self.parse_block_body()
        then_new = self.binds - outer_binds
        then_opts = dict(self.option_binds)

        else_body: Any
        if self.accept("else"):
            self.binds = set(outer_binds)
            self.block_binds = set()
            self.option_binds = dict(outer_opts)
            if self.cur().value == "if":
                else_body = self.parse_if()
                else_new = self.binds - outer_binds
            else:
                else_stmts = self.parse_block_body()
                else_new = self.binds - outer_binds
                else_body = body_as_eff(else_stmts)
            else_opts = dict(self.option_binds)
        else:
            else_new = set()
            else_opts = dict(outer_opts)
            else_body = {"pass": None}

        both_new = then_new & else_new
        only_one = (then_new ^ else_new)
        self.binds = outer_binds | both_new
        self.block_binds = outer_block | both_new
        self.partial_binds = (outer_partial | only_one) - self.binds
        self.option_binds = dict(outer_opts)
        for k in both_new:
            if k in then_opts and k in else_opts:
                self.option_binds[k] = then_opts[k] | else_opts[k]
        return {"if": {"pred": pred, "then": body_as_eff(then_body), "else": else_body}}

    def parse_repeat(self) -> Any:
        self.eat("repeat")
        if self.accept("until"):
            pred = self.parse_cond()
            outer_binds = set(self.binds)
            outer_block = set(self.block_binds)
            self.block_binds = set()
            body = self.parse_block_body()
            self.binds = outer_binds
            self.block_binds = outer_block
            if not body:
                raise self.err("repeat 体不能空")
            return {"repeat": {"until": pred, "body": body}}
        if self.peek().value == "in" or (
            self.cur().kind in {"ident", "kw"} and self.cur().value not in RESERVED and self._looks_repeat_bind()
        ):
            name = self.eat().value
            self.eat("in")
            over = self.parse_set()
            order = None
            if self.accept("order"):
                self.eat("player_order")
                order = "player_order"
            outer_binds = set(self.binds)
            outer_block = set(self.block_binds)
            self.block_binds = set()
            self.register_bind(name)
            body = self.parse_block_body()
            self.binds = outer_binds
            self.block_binds = outer_block
            if not body:
                raise self.err("repeat 体不能空")
            node = {"over": as_set_val(over), "bind_key": name, "body": body}
            if order:
                node["order"] = order
            return {"repeat": node}
        times = self.parse_expr()
        outer_binds = set(self.binds)
        outer_block = set(self.block_binds)
        self.block_binds = set()
        body = self.parse_block_body()
        self.binds = outer_binds
        self.block_binds = outer_block
        if not body:
            raise self.err("repeat 体不能空")
        return {"repeat": {"times": as_val(times), "body": body}}

    def _looks_repeat_bind(self) -> bool:
        # repeat NAME in SET
        return self.peek().value == "in"

    def parse_select(self) -> Any:
        self.eat("select")
        optional = self.accept("optional")
        mode = "assign" if self.accept("assign") else "pick"
        if mode == "assign" and self.cur().value == "optional":
            raise self.err("optional 请写在 assign 之前：select optional assign ...")
        quantity: dict[str, Any] | None = None
        if self.accept("any"):
            if mode == "assign":
                raise self.err("select assign 须指定分摊额度或上限，不能写 any")
            quantity = {"min": {"lit": 0}}
            optional = True
        elif self.accept("up_to"):
            hi = as_val(self.parse_expr())
            if isinstance(hi, dict) and set(hi) == {"lit"} and isinstance(hi["lit"], int) and hi["lit"] < 1:
                raise self.err(f"up_to 上限须 >= 1，收到 {hi['lit']}")
            quantity = {"min": {"lit": 0}, "max": hi}
            optional = True
        elif not (self.cur().kind in {"ident", "kw"} and self.peek().value == "from"):
            lo = as_val(self.parse_expr())
            if self.accept(".."):
                if self.accept("*"):
                    if mode == "assign":
                        raise self.err("select assign 须指定分摊上限，不能写 *")
                    if isinstance(lo, dict) and set(lo) == {"lit"} and isinstance(lo["lit"], int) and lo["lit"] < 0:
                        raise self.err(f"选取下限不能小于 0，收到 {lo['lit']}")
                    quantity = {"min": lo}
                else:
                    hi = as_val(self.parse_expr())
                    if (
                        isinstance(lo, dict)
                        and set(lo) == {"lit"}
                        and isinstance(lo["lit"], int)
                        and isinstance(hi, dict)
                        and set(hi) == {"lit"}
                        and isinstance(hi["lit"], int)
                    ):
                        if lo["lit"] < 0 or hi["lit"] < lo["lit"]:
                            raise self.err(f"非法区间 {lo['lit']}..{hi['lit']}")
                    quantity = {"min": lo, "max": hi}
                if lo == {"lit": 0}:
                    optional = True
            else:
                if isinstance(lo, dict) and set(lo) == {"lit"} and isinstance(lo["lit"], int) and lo["lit"] < 1:
                    raise self.err(f"精确选取基数须 >= 1，收到 {lo['lit']}")
                if not (mode == "pick" and lo == {"lit": 1}):
                    quantity = {"exact": lo}
        else:
            if mode == "assign":
                raise self.err("select assign 须指定分摊总额或上限（如 assign 2 / assign up_to 5 / assign step.amount）")

        name = self.eat().value
        self.eat("from")
        spec = self.parse_candidate_spec()
        if mode == "assign" and "options" in spec:
            raise self.err("select assign 不能作用于 options(...)")
        self.register_bind(name)
        if "options" in spec:
            self.option_binds[name] = set(spec["options"])
        node: dict[str, Any] = {"bind_key": name}
        if mode != "pick":
            node["mode"] = mode
        if quantity is not None:
            node["quantity"] = quantity
        if optional:
            node["optional"] = True
        node.update(spec)
        return {"select": node}

    def parse_candidate_spec(self) -> dict[str, Any]:
        if self.accept("options"):
            self.eat("(")
            opts = [self.eat(kind="string").value]
            while self.accept(","):
                opts.append(self.eat(kind="string").value)
            self.eat(")")
            return {"options": opts}
        parsed = self.parse_set()
        return {"from": as_set_val(parsed)}

    def parse_flow(self) -> Any:
        flow_id = self.eat(kind="flow").value
        self.eat("(")
        env = self.parse_named_map()
        close = self.eat(")")
        node: dict[str, Any] = {"flow_id": flow_id, "env": env}
        if self.cur().value == "{":
            if flow_id == "seq.skill_test":
                node["inserts"] = self.parse_inserts()
            elif flow_id == "seq.replace.instead":
                body = self.parse_block_body()
                if not body:
                    raise self.err("seq.replace.instead 替换体不能空")
                node["body"] = body
            elif self.cur().line == close.line:
                raise self.err("花括号块只许 seq.skill_test（拼装点）或 seq.replace.instead（替换效果体）")
        return {"flow": node}

    def parse_inserts(self) -> list[dict[str, Any]]:
        self.eat("{")
        inserts = []
        seen = set()
        while self.cur().value != "}":
            at = self.eat().value
            if at not in INSERT_AT:
                raise self.err(f"未知拼装点 {at}")
            if at in seen:
                raise self.err(f"拼装点重复 {at}")
            seen.add(at)
            self.frame_stack.append(("insert", INSERT_AT[at]))
            try:
                body = self.parse_block_body()
            finally:
                self.frame_stack.pop()
            inserts.append({"at": INSERT_AT[at], "body": body})
        self.eat("}")
        return inserts

    def parse_primitive(self) -> Any:
        name = self.eat().value
        self.eat("(")
        env = self.parse_named_map()
        close = self.eat(")")
        if self.cur().value == "{":
            if name == "register" and "listener_fire" in env and "fires" not in env:
                if not isinstance(env["listener_fire"], dict):
                    raise self.err("listener_fire 须为挂钩对象")
                self.frame_stack.append(frame_ctx_from_hook(env["listener_fire"]))
                try:
                    body = self.parse_block_body()
                finally:
                    self.frame_stack.pop()
                if not body:
                    raise self.err("register 内联延时效果体不能空")
                env["body"] = body
            elif self.cur().line == close.line:
                raise self.err("原语后的花括号块只许 register(listener_fire: ...) { ... } 内联延时效果")
        return {name: env}

    def parse_named_map(self) -> dict[str, Any]:
        env: dict[str, Any] = {}
        if self.cur().value == ")":
            return env
        while True:
            key = self.eat().value
            self.eat(":")
            env[key] = self.parse_named_value(key)
            if not self.accept(","):
                break
        return env

    def parse_named_value(self, key: str) -> Any:
        if key in BIND_OUTPUT_KEYS:
            if self.cur().kind not in {"ident", "kw"}:
                raise self.err(f"{key} 须写新绑定变量名")
            name = self.eat().value
            self.register_bind(name)
            return name
        if self.cur().value == "[":
            return self.parse_kind_list(key)
        if self.cur().value == "{":
            return self.parse_object_lit()
        if self.cur().kind == "flow":
            fid = self.eat(kind="flow").value
            if fid not in FLOW_IDS:
                raise self.err(f"未列 flow_id {fid!r}")
            return fid
        if (
            key in ENV_KEY_ENUMS
            and self.cur().kind in {"ident", "kw"}
            and self.peek().value in {",", ")"}
        ):
            word = self.cur().value
            if word in self.binds:
                self.eat()
                return {"memory": {"key": word}}
            if word in self.partial_binds:
                raise self.err(f"{word!r} 只在 if 单个分支绑定，不能在分支外读取")
            if word in REFS:
                self.eat()
                return word
            if word == "subject":
                self.eat()
                self.check_step_field("subject")
                return {"step": "subject"}
            if word in NAMED_SETS:
                self.eat()
                return encode_set_for_env({"named": word}, key)
            if word in ENV_KEY_ENUMS[key]:
                self.eat()
                return word
            raise self.err(
                f"参数 {key} 未知枚举值 {word!r}（允许：{sorted(ENV_KEY_ENUMS[key])}，或已绑定变量）"
            )
        if self.looks_like_set():
            parsed = self.parse_set()
            return encode_set_for_env(parsed, key)
        val = self.parse_expr()
        if self.cur().value in SET_CONT_OPS:
            return encode_set_for_env(self._finish_set_from_base({"expr": val}), key)
        if (
            key in ENTITY_ONLY_ENV_KEYS
            and self._last_atom_bare
            and isinstance(val, dict)
            and set(val) == {"lit"}
        ):
            raise self.err(f"实体参数 {key} 不能传裸枚举 {val['lit']!r}（请传变量、座位或加引号）")
        return encode_expr_for_env(val, key)

    def parse_kind_list(self, key: str = "") -> list[str]:
        self.eat("[")
        items: list[str] = []
        if key == "for_skills":
            allowed = {"willpower", "intellect", "combat", "agility"}
        elif key == "actions":
            allowed = ACTION_TYPES
        else:
            allowed = TOKEN_KINDS | CHAOS_SYMBOLS
        if self.cur().value != "]":
            while True:
                t = self.cur()
                if t.kind == "string":
                    items.append(self.eat(kind="string").value)
                elif t.kind in {"ident", "kw"} and t.value in allowed:
                    items.append(self.eat().value)
                else:
                    raise self.err(f"列表参数 {key or 'list'} 含非法项 {t.value!r}（允许：{sorted(allowed)}）")
                if not self.accept(","):
                    break
        self.eat("]")
        return items

    def parse_object_lit(self) -> Any:
        self.eat("{")
        obj: dict[str, Any] = {}
        if self.cur().value != "}":
            while True:
                if self.cur().kind == "string":
                    key = self.eat(kind="string").value
                else:
                    key = self.eat().value
                self.eat(":")
                obj[key] = self.parse_object_value()
                if not self.accept(","):
                    break
        self.eat("}")
        return obj

    def parse_object_value(self) -> Any:
        if self.cur().value == "{":
            return self.parse_object_lit()
        if self.cur().value == "[":
            self.eat("[")
            items = []
            if self.cur().value != "]":
                items.append(self.parse_object_value())
                while self.accept(","):
                    items.append(self.parse_object_value())
            self.eat("]")
            return items
        if self.cur().kind == "string":
            return self.eat(kind="string").value
        if self.cur().kind == "int":
            return int(self.eat(kind="int").value)
        if self.cur().kind == "bool":
            return self.cur().value == "true" and bool(self.eat().value)
        if self.cur().kind == "flow":
            fid = self.eat(kind="flow").value
            if fid not in FLOW_IDS:
                raise self.err(f"未列 flow_id {fid!r}")
            return fid
        if self.looks_like_call() or self.cur().value in REFS or self.cur().value == "subject" or self.cur().value == "step":
            return as_val(self.parse_expr())
        t = self.cur()
        if t.kind in {"ident", "kw"} and t.value in OBJECT_BARE_ENUMS:
            return self.eat().value
        raise self.err(f"对象字面量含未知裸标识符 {t.value!r}（字符串请加引号）")

    def looks_like_call(self) -> bool:
        return self.cur().kind in {"ident", "kw"} and self.peek().value == "("

    def _is_set_head(self, word: str, nxt: Tok) -> bool:
        if word in ENTITIES or word in CARD_TYPE_ENTITIES:
            return nxt.kind == "string" or nxt.value in FILTER_KEYS or nxt.value in SET_CONT_OPS
        if word in self.binds and nxt.value not in {".", "("}:
            return nxt.value in FILTER_KEYS or nxt.value in SET_CONT_OPS
        return False

    def _has_Immediate_postfix_dot(self) -> bool:
        if self.cur().value == "(":
            open_tok, close_tok = "(", ")"
            j = self.i
        elif self.cur().kind in {"ident", "kw"} and self.peek().value == "(":
            open_tok, close_tok = "(", ")"
            j = self.i + 1
        else:
            return False
        depth = 0
        while j < len(self.toks):
            v = self.toks[j].value
            if v == open_tok:
                depth += 1
            elif v == close_tok:
                depth -= 1
                if depth == 0:
                    return j + 1 < len(self.toks) and self.toks[j + 1].value == "."
            j += 1
        return False

    def looks_like_set(self) -> bool:
        t = self.cur()
        if t.value == "(":
            if self._has_Immediate_postfix_dot():
                return False
            nxt = self.peek()
            nxt2 = self.peek(2)
            if nxt.value in NAMED_SETS or nxt.value in {"each", "union"}:
                return True
            if nxt.value in ENTITIES or nxt.value in CARD_TYPE_ENTITIES:
                return nxt2.value == ")" or self._is_set_head(nxt.value, nxt2)
            return self._is_set_head(nxt.value, nxt2)
        if t.value in {"each", "union"}:
            return not self._has_Immediate_postfix_dot()
        if t.value in NAMED_SETS:
            return self.peek().value != "."
        return self._is_set_head(t.value, self.peek())

    def parse_value(self, prefer_set: bool = False) -> Any:
        if prefer_set:
            return self.parse_set_or_expr()
        return self.parse_expr()

    def parse_cond(self) -> Any:
        return self.parse_or()

    def parse_or(self) -> Any:
        parts = [self.parse_and()]
        while self.accept("||"):
            parts.append(self.parse_and())
        if len(parts) == 1:
            return parts[0]
        return {"any": parts}

    def parse_and(self) -> Any:
        parts = [self.parse_not()]
        while self.accept("&&"):
            parts.append(self.parse_not())
        if len(parts) == 1:
            return parts[0]
        return {"all": parts}

    def parse_not(self) -> Any:
        if self.accept("!"):
            inner = self.parse_not()
            if inner == {"success": True}:
                return {"success": False}
            if (
                isinstance(inner, dict)
                and "cmp" in inner
                and inner["cmp"].get("op") == "ge"
                and inner["cmp"].get("right") == {"lit": 1}
                and isinstance(inner["cmp"].get("left"), dict)
                and "count" in inner["cmp"]["left"]
            ):
                return {"eq": [inner["cmp"]["left"], {"lit": 0}]}
            if isinstance(inner, dict) and "eq" in inner:
                return {"not": inner}
            return {"not": inner}
        return self.parse_rel()

    def parse_rel(self) -> Any:
        if self.accept("always"):
            return {"always": None}
        if self.accept("success"):
            return {"success": True}
        if self.cur().value == "exists" and self.peek().value == "(":
            self.eat("exists")
            self.eat("(")
            target_set = self.parse_set()
            self.eat(")")
            return {
                "cmp": {
                    "left": {"count": {"set": as_set_val(target_set)}},
                    "op": "ge",
                    "right": {"lit": 1},
                }
            }
        if self.cur().value == "chronicle_has" and self.peek().value == "(":
            self.eat("chronicle_has")
            self.eat("(")
            first = self.eat(kind="string").value
            if self.accept(","):
                second = self.eat(kind="string").value
                self.eat(")")
                return {"chronicle_has": {"section": first, "text": second}}
            self.eat(")")
            return {"chronicle_has": first}
        if self.cur().value == "test_kind" and self.peek().value == "==":
            self.eat("test_kind")
            self.eat("==")
            tk = self.eat().value
            if tk not in TEST_KINDS:
                raise self.err(f"未知 test_kind {tk!r}（允许：{sorted(TEST_KINDS)}）")
            return {"test_kind": tk}
        if self.cur().value == "performing" and self.peek().value == "==":
            self.eat("performing")
            self.eat("==")
            who = self.eat().value
            if who not in REFS and who not in self.binds:
                raise self.err(f"performing 比较目标 {who!r} 须为已知座位或已绑定变量")
            return {"performing_is": who}
        if self.cur().value == "created":
            self.eat("created")
            self.eat("(")
            step = self.eat().value
            if step not in {"prev", "self"}:
                raise self.err(f"created(...) 只允许 prev 或 self，收到 {step!r}")
            self.eat(")")
            self.eat("==")
            n = int(self.eat(kind="int").value)
            key = "self_step" if step == "self" else step
            return {"created_eq": {"step": key, "n": n}}
        if self.cur().value == "(":
            save = self.i
            self.eat("(")
            try:
                cond = self.parse_cond()
                self.eat(")")
                if self.cur().value not in {"==", "!=", "<", "<=", ">", ">=", "in", ".", "+", "-", "*"}:
                    return cond
            except CompileError:
                pass
            self.i = save
            left = self.parse_expr()
            left_bare = self._last_atom_bare
            return self.finish_rel(left, left_bare)
        left = self.parse_set_or_expr()
        left_bare = self._last_atom_bare
        return self.finish_rel(left, left_bare)

    def finish_rel(self, left: Any, left_bare: bool = False) -> Any:
        op = self.cur().value
        if op in {"==", "!=", "<", "<=", ">", ">=", "in"}:
            self.eat()
            if op == "in":
                right = self.parse_set_or_expr()
                return {"includes": [as_set_val(right), as_val(left)]}
            right = self.parse_set_or_expr()
            right_bare = self._last_atom_bare
            lv, rv = as_val(left), as_val(right)
            if op in {"==", "!="}:
                self._check_option_cmp(lv, rv, right_bare)
                self._check_option_cmp(rv, lv, left_bare)
            if op == "==":
                return {"eq": [lv, rv]}
            if op == "!=":
                return {"not": {"eq": [lv, rv]}}
            cmp_op = {"<": "lt", "<=": "le", ">": "gt", ">=": "ge"}[op]
            return {"cmp": {"left": lv, "op": cmp_op, "right": rv}}
        if left == {"success": True} or (isinstance(left, dict) and ("success" in left or "all" in left or "any" in left or "eq" in left or "cmp" in left)):
            return left
        if (
            isinstance(left, dict)
            and set(left) == {"proj"}
            and isinstance(left["proj"], dict)
            and left["proj"].get("field") in BOOL_PROJ_FIELDS
        ):
            return {"eq": [left, {"lit": True}]}
        raise self.err("条件缺比较")

    def _check_option_cmp(self, maybe_bind: Any, maybe_lit: Any, lit_is_bare: bool) -> None:
        if (
            isinstance(maybe_bind, dict)
            and set(maybe_bind) == {"memory"}
            and isinstance(maybe_bind["memory"], dict)
            and maybe_bind["memory"].get("key") in self.option_binds
            and isinstance(maybe_lit, dict)
            and set(maybe_lit) == {"lit"}
            and isinstance(maybe_lit["lit"], str)
        ):
            bkey = maybe_bind["memory"]["key"]
            opts = self.option_binds[bkey]
            val = maybe_lit["lit"]
            if lit_is_bare:
                raise self.err(f"选项变量 {bkey} 比较请加引号，如 == {val!r}")
            if val not in opts:
                raise self.err(f"选项变量 {bkey} 只允许 {sorted(opts)}，不能比较 {val!r}")

    def parse_set_or_expr(self) -> Any:
        if self.looks_like_set():
            return self.parse_set()
        expr = self.parse_expr()
        if self.cur().value in SET_CONT_OPS:
            return self._finish_set_from_base({"expr": expr})
        return expr

    def parse_filter_arg(self) -> Any:
        """Parse an argument to a filter relation (at/in/engaged_with/etc.) without consuming outer set ops."""
        if self.looks_like_set():
            res = self._parse_set_atom()
            if self.cur().value == ".":
                node: Any = as_set_val(res)
                while self.accept("."):
                    field = self.eat().value
                    node = self.apply_field(node, field)
                return {"expr": node}
            return res
        return self.parse_expr()

    def parse_expr(self) -> Any:
        return self.parse_sum()

    def parse_sum(self) -> Any:
        left = self.parse_prod()
        while self.cur().value in {"+", "-"}:
            op = self.eat().value
            right = self.parse_prod()
            if op == "+":
                left = {"add": [as_val(left), as_val(right)]}
            else:
                left = {"sub": [as_val(left), as_val(right)]}
        return left

    def parse_prod(self) -> Any:
        left = self.parse_atom()
        while self.accept("*"):
            right = self.parse_atom()
            left = {"mul": [as_val(left), as_val(right)]}
        return left

    def parse_atom(self) -> Any:
        self._last_atom_bare = False
        t = self.cur()
        if t.value == "-":
            self.eat("-")
            inner = self.parse_atom()
            if isinstance(inner, dict) and set(inner) == {"lit"} and isinstance(inner["lit"], int):
                return {"lit": -inner["lit"]}
            return {"sub": [{"lit": 0}, as_val(inner)]}
        if t.kind == "int":
            self.eat()
            node: Any = {"lit": int(t.value)}
        elif t.kind == "bool":
            self.eat()
            node = {"lit": t.value == "true"}
        elif t.kind == "null":
            self.eat()
            node = None
        elif t.kind == "string":
            self.eat()
            node = {"lit": t.value}
        elif t.kind == "flow":
            self.eat()
            if t.value not in FLOW_IDS:
                raise self.err(f"未列 flow_id {t.value!r}")
            node = {"lit": t.value}
        elif t.value == "(":
            self.eat("(")
            if self.looks_like_set():
                node = self.parse_set()
            else:
                node = self.parse_expr()
                if self.cur().value in SET_CONT_OPS:
                    node = self._finish_set_from_base({"expr": node})
            self.eat(")")
        elif t.kind in {"ident", "kw"} and self.peek().value == "(":
            node = self.parse_call()
        elif t.kind in {"ident", "kw"}:
            node = self.parse_name()
        else:
            raise self.err("期望表达式")
        while self.accept("."):
            self._last_atom_bare = False
            field = self.eat().value
            node = self.apply_field(node, field)
        if isinstance(node, dict) and node.get("_pending_step"):
            raise self.err("step 须写字段")
        return node

    def parse_name(self) -> Any:
        name = self.eat().value
        if name in FORBIDDEN_SRC:
            raise self.err(f"源程序禁止 {name}")
        if name == "gate_mounted":
            return {"gate_mounted": None}
        if name == "subject":
            self.check_step_field("subject")
            return {"step": "subject"}
        if name == "step":
            return {"_pending_step": True}
        if name in self.lambda_vars:
            return {"var": name}
        if name in REFS:
            return {"ref": name}
        if name in self.binds:
            return {"memory": {"key": name}}
        if name in self.partial_binds:
            raise self.err(f"{name!r} 只在 if 单个分支绑定，不能在分支外读取")
        if name in EXPR_ENUMS:
            self._last_atom_bare = True
            return {"lit": name}
        raise self.err(f"未绑定标识符 {name!r}（变量须先绑定，枚举须在闭集内，字符串请加引号）")

    def apply_field(self, node: Any, field: str) -> Any:
        if isinstance(node, dict) and node.get("_pending_step"):
            self.check_step_field(field)
            return {"step": field}
        if field in REL_DOT_FIELDS:
            ent, rel_key = REL_DOT_FIELDS[field]
            return {"each_in": {"entity": ent, rel_key: encode_filter_val(node)}}
        if field in REGION_DOT_FIELDS:
            zone = REGION_DOT_FIELDS[field]
            return {"each_in": {"entity": "region", "zones": [zone], "host": encode_filter_val(node)}}
        if field in CHAR_FIELDS:
            return {"char": {"of": as_val(node), "name": field}}
        if field in PROJ_FIELDS:
            return {"proj": {"of": as_val(node), "field": field}}
        if field == "zone":
            raise self.err("所在区请写成员判断 E in <区名>，不写 .zone")
        raise self.err(f"未知实体属性 .{field}")

    def parse_call(self) -> Any:
        name = self.eat().value
        if name in FORBIDDEN_SRC or name in {"hunter_one_step", "unique", "blocked_move", "enemies_at"}:
            raise self.err(f"禁算子 {name}")
        if name in RETIRED_READS:
            raise self.err(f"反查写集合查询，不写 {name}")
        self.eat("(")
        if name == "causing":
            flow = self.eat(kind="flow").value
            if flow not in FLOW_IDS:
                raise self.err(f"causing 未知 flow_id {flow!r}")
            self.eat(",")
            step_field = self.eat().value
            allowed = FLOW_FRAME_FIELDS.get(flow, set())
            if step_field not in allowed:
                raise self.err(
                    f"causing({flow}, {step_field}) 帧无字段 {step_field!r}（允许：{sorted(allowed)}）"
                )
            self.eat(")")
            return {"causing": {"land": {"flow_id": flow}, "step": step_field}}
        if name in {"char", "proj"}:
            of = self.parse_set_or_expr()
            self.eat(",")
            fld = self.eat().value
            allowed = CHAR_FIELDS if name == "char" else PROJ_FIELDS
            if fld not in allowed:
                raise self.err(f"{name} 未知字段 {fld!r}")
            self.eat(")")
            return {"char": {"of": as_val(of), "name": fld}} if name == "char" else {"proj": {"of": as_val(of), "field": fld}}
        if name in {"sum", "max"}:
            over = self.parse_set()
            self.eat(",")
            bind = "it"
            if self.cur().kind in {"ident", "kw"} and self.peek().value == "=>":
                bind = self.eat().value
                self.eat("=>")
            self.lambda_vars.append(bind)
            try:
                expr = self.parse_expr()
            finally:
                self.lambda_vars.pop()
            self.eat(")")
            key = "sum" if name == "sum" else "max_val"
            return {key: {"over": as_set_val(over), "bind": bind, "of": as_val(expr)}}
        if name in {"chronicle_count", "chronicle_entries"}:
            sec = self.eat(kind="string").value
            self.eat(")")
            return {name: sec}
        if name == "chronicle_has":
            first = self.eat(kind="string").value
            if self.accept(","):
                second = self.eat(kind="string").value
                self.eat(")")
                return {"chronicle_has": {"section": first, "text": second}}
            self.eat(")")
            return {"chronicle_has": first}
        args = []
        kwargs = {}
        if self.cur().value != ")":
            while True:
                if self.cur().kind in {"ident", "kw"} and self.peek().value == ":":
                    k = self.eat().value
                    self.eat(":")
                    kwargs[k] = self.parse_set_or_expr()
                elif name in {"each", "count", "union"}:
                    args.append(self.parse_set())
                else:
                    args.append(self.parse_set_or_expr())
                if not self.accept(","):
                    break
        self.eat(")")
        return self.compile_call(name, args, kwargs)

    def compile_call(self, name: str, args: list[Any], kwargs: dict[str, Any]) -> Any:
        if name == "zone_class":
            return {"zone_class": as_val(args[0])}
        if name == "char":
            of = args[0]
            field = args[1]["lit"] if isinstance(args[1], dict) and "lit" in args[1] else args[1]
            return {"char": {"of": as_val(of), "name": field}}
        if name == "count":
            return {"count": {"set": as_set_val(args[0])}}
        if name == "connected_to":
            return {"connected_to": coerce_setish(args[0])}
        if name == "shortest_distance":
            return {"shortest_distance": {"from": as_val(args[0]), "to": as_val(args[1])}}
        if name == "causing":
            flow = args[0]["lit"] if isinstance(args[0], dict) else args[0]
            step = args[1]["lit"] if isinstance(args[1], dict) and "lit" in args[1] else (
                args[1]["step"] if isinstance(args[1], dict) and "step" in args[1] else args[1]
            )
            return {"causing": {"land": {"flow_id": flow}, "step": step}}
        if name == "proj":
            field = args[1]["lit"] if isinstance(args[1], dict) and "lit" in args[1] else args[1]
            return {"proj": {"of": as_val(args[0]), "field": field}}
        if name == "prey_designated_target":
            return {"prey_designated_target": {"of": as_val(args[0])}}
        if name == "gate_mounted":
            return {"gate_mounted": None}
        if name == "each":
            return {"each_in": as_set_spec(args[0])}
        if name == "union":
            return {"set_union": [as_set_val(a) for a in args]}
        if name == "top_card":
            if len(args) != 1 or kwargs:
                raise self.err("top_card 须单参数")
            return {"top_card": as_val(args[0])}
        if name == "printed_prey":
            return {"printed_prey": {"of": as_val(args[0])}}
        if name == "prey_redirect":
            return {"prey_redirect": {"of": as_val(args[0]), "among": "nearest_by_path"}}
        raise self.err(f"未知调用 {name}")

    def parse_set(self) -> dict[str, Any]:
        return self._parse_set_union()

    def _finish_set_from_base(self, base: dict[str, Any]) -> dict[str, Any]:
        node = self._parse_set_postfix_tail(base)
        node = self._finish_set_inter(node)
        node = self._finish_set_diff(node)
        return self._finish_set_union(node)

    def _parse_set_union(self) -> dict[str, Any]:
        left = self._parse_set_diff()
        return self._finish_set_union(left)

    def _finish_set_union(self, left: dict[str, Any]) -> dict[str, Any]:
        if self.cur().value != "|":
            return left
        items = [as_set_val(left)]
        while self.accept("|"):
            rhs = as_set_val(self._parse_set_diff())
            if isinstance(rhs, dict) and set(rhs) == {"set_union"}:
                items.extend(rhs["set_union"])
            else:
                items.append(rhs)
        return {"set_union": items}

    def _parse_set_diff(self) -> dict[str, Any]:
        left = self._parse_set_inter()
        return self._finish_set_diff(left)

    def _finish_set_diff(self, left: dict[str, Any]) -> dict[str, Any]:
        cur = left
        while self.cur().value in {"\\", "except"}:
            self.eat()
            rhs = self._parse_set_inter()
            cur = {"set_diff": {"from": as_set_val(cur), "exclude": as_set_val(rhs)}}
        return cur

    def _parse_set_inter(self) -> dict[str, Any]:
        left = self._parse_set_postfix()
        return self._finish_set_inter(left)

    def _finish_set_inter(self, left: dict[str, Any]) -> dict[str, Any]:
        if self.cur().value != "&":
            return left
        items = [as_set_val(left)]
        while self.accept("&"):
            rhs = as_set_val(self._parse_set_postfix())
            if isinstance(rhs, dict) and set(rhs) == {"set_intersect"}:
                items.extend(rhs["set_intersect"])
            else:
                items.append(rhs)
        return {"set_intersect": items}

    def _parse_set_postfix(self) -> dict[str, Any]:
        base = self._parse_set_atom()
        return self._parse_set_postfix_tail(base)

    def _parse_lambda_binder(self) -> str:
        if self.cur().kind in {"ident", "kw"} and self.peek().value == "=>":
            bname = self.eat().value
            if bname in (RESERVED | REFS | ZONES | NAMED_SETS | ENTITIES | CARD_TYPE_ENTITIES | {"subject", "step", "gate_mounted"}):
                raise self.err(f"谓词绑定名 {bname!r} 与保留字/座位/区名冲突")
            self.eat("=>")
            return bname
        return "it"

    def _parse_set_postfix_tail(self, res: dict[str, Any]) -> dict[str, Any]:
        cur = res
        while True:
            if self.cur().value == ".":
                node: Any = as_set_val(cur)
                while self.accept("."):
                    field = self.eat().value
                    node = self.apply_field(node, field)
                cur = {"expr": node}
            elif self.accept("where"):
                binder = self._parse_lambda_binder()
                self.lambda_vars.append(binder)
                try:
                    pred = self.parse_cond()
                finally:
                    self.lambda_vars.pop()
                cur = {"filter_where": {"over": as_set_val(cur), "bind": binder, "pred": pred}}
            elif self.cur().value in {"max_by", "min_by"}:
                order = "max" if self.eat().value == "max_by" else "min"
                binder = self._parse_lambda_binder()
                self.lambda_vars.append(binder)
                try:
                    by_val = as_val(self.parse_expr())
                finally:
                    self.lambda_vars.pop()
                cur = {"extrema": {"over": as_set_val(cur), "bind": binder, "order": order, "by": by_val}}
            else:
                break
        return cur

    def _parse_set_atom(self) -> dict[str, Any]:
        if self.accept("("):
            inner = self.parse_set()
            self.eat(")")
            return inner
        if self.accept("each"):
            self.eat("(")
            inner = self.parse_set()
            self.eat(")")
            return {"each": inner}
        if self.accept("union"):
            self.eat("(")
            items = [as_set_val(self.parse_set())]
            while self.accept(","):
                items.append(as_set_val(self.parse_set()))
            self.eat(")")
            return {"set_union": items}
        if self.cur().value == "collected_reactions":
            self.eat()
            return {"named": "collected_reactions"}
        if self.cur().value in NAMED_SETS:
            name = self.eat().value
            spec: dict[str, Any] = {"named": name}
            self.parse_filter_tail(spec)
            return _desugar_filter_spec(spec)
        if self.cur().value in self.binds and self.peek().value not in {".", "("}:
            name = self.eat().value
            spec = {"bind": name}
            self.parse_filter_tail(spec)
            return _desugar_filter_spec(spec)
        if self.cur().value in ENTITIES:
            entity = self.eat().value
            spec = {"entity": entity}
            if self.cur().kind == "string":
                spec["card_code"] = self.eat(kind="string").value
            self.parse_filter_tail(spec)
            return _desugar_filter_spec(spec)
        if self.cur().value in CARD_TYPE_ENTITIES:
            ctype = self.eat().value
            spec = {"entity": "card", "card_types": [ctype]}
            if self.cur().kind == "string":
                spec["card_code"] = self.eat(kind="string").value
            self.parse_filter_tail(spec)
            return _desugar_filter_spec(spec)
        # set-valued call or single entity expression (e.g. controller.location, subject, connected_to(...))
        if self.looks_like_call() or self.cur().kind in {"ident", "kw"}:
            expr = self.parse_expr()
            return {"expr": expr}
        raise self.err("期望集合")

    def parse_filter_tail(self, spec: dict[str, Any]) -> None:
        while self.cur().value in FILTER_KEYS:
            key = self.eat().value
            if key == "at":
                spec["at"] = encode_filter_val(self.parse_filter_arg())
            elif key == "in":
                if self.cur().kind in {"ident", "kw"} and self.cur().value in ZONES and self.peek().value not in {".", "("}:
                    spec.setdefault("zones", []).append(self.eat().value)
                else:
                    spec["in"] = as_set_val(self.parse_filter_arg())
            elif key in {"exhausted", "engaged", "revealed", "has_revelation", "no_enemies", "no_investigators"}:
                spec[key] = self.eat(kind="bool").value == "true"
            elif key in {"engaged_with", "attached_to", "owned_by", "owns", "controlled_by", "controls", "host", "other_than"}:
                spec[key] = encode_filter_val(self.parse_filter_arg())
            elif key == "max_remaining_sanity":
                spec[key] = int(self.eat(kind="int").value)
            elif key == "matching_skill":
                spec[key] = as_val(self.parse_expr())
            elif key == "traits":
                parsed_traits = self.parse_traits()
                if isinstance(spec.get("traits"), dict) and isinstance(parsed_traits, list):
                    spec["traits"]["all"] = parsed_traits
                elif isinstance(spec.get("traits"), dict) and isinstance(parsed_traits, dict):
                    spec["traits"].update(parsed_traits)
                else:
                    spec["traits"] = parsed_traits
            elif key == "without_traits":
                none_list = self.parse_string_list()
                if isinstance(spec.get("traits"), list):
                    spec["traits"] = {"all": spec["traits"], "none": none_list}
                elif isinstance(spec.get("traits"), dict):
                    spec["traits"]["none"] = none_list
                else:
                    spec["traits"] = {"none": none_list}
            elif key == "any_traits":
                any_list = self.parse_string_list()
                if isinstance(spec.get("traits"), list):
                    spec["traits"] = {"all": spec["traits"], "any": any_list}
                elif isinstance(spec.get("traits"), dict):
                    spec["traits"]["any"] = any_list
                else:
                    spec["traits"] = {"any": any_list}
            elif key in {"keywords", "keyword_exclude", "card_types"}:
                spec[key] = self.parse_string_list()
            elif key == "card_code":
                if self.cur().kind == "string":
                    spec[key] = self.eat(kind="string").value
                else:
                    spec[key] = as_val(self.parse_expr())
            elif key == "nearest":
                self.eat("from")
                spec["nearest_by_path_from"] = as_val(self.parse_filter_arg())
            elif key == "farthest":
                self.eat("from")
                spec["farthest_by_path_from"] = as_val(self.parse_filter_arg())
            elif key == "distance_to":
                self.eat("(")
                to = as_val(self.parse_set_or_expr())
                self.eat(")")
                self.eat("==")
                equals = as_val(self.parse_filter_arg())
                spec["shortest_distance_eq"] = {"to": to, "equals": equals}
            elif key == "prey_redirect":
                self.eat("(")
                of = as_val(self.parse_expr())
                self.eat(")")
                spec["prey_redirect"] = {"of": of, "among": "nearest_by_path"}
            elif key == "printed_prey":
                self.eat("(")
                of = as_val(self.parse_expr())
                self.eat(")")
                spec["printed_prey"] = {"of": of}
            elif key == "designated_patrol_target":
                self.eat("(")
                of = as_val(self.parse_expr())
                self.eat(")")
                spec["designated_patrol_target"] = {"of": of}
            else:
                raise self.err(f"未处理过滤 {key}")

    def parse_traits(self) -> Any:
        if self.cur().value == "{":
            return self.parse_object_lit()
        items = self.parse_string_list()
        return items

    def parse_string_list(self) -> list[str]:
        self.eat("[")
        items: list[str] = []
        if self.cur().value != "]":
            items.append(self.eat(kind="string").value)
            while self.accept(","):
                items.append(self.eat(kind="string").value)
        self.eat("]")
        return items

    def set_to_filter(self, parsed: dict[str, Any]) -> dict[str, Any]:
        if "each" in parsed:
            return self.set_to_filter(parsed["each"])
        if "named" in parsed:
            name = parsed["named"]
            filt: dict[str, Any]
            if name == "campaign_investigator_cards":
                filt = {"entity": "card", "in": {"set": name}}
            elif name in {"encounter_deck", "encounter_discard", "set_aside", "transit", "opening_weakness", "mulligan_aside"}:
                filt = {"entity": "card", "zones": [name] if name != "set_aside" else ["set_aside"]}
                if name == "set_aside":
                    filt = {"entity": "card", "zones": ["set_aside"]}
            elif name == "investigators_in_game":
                filt = {"entity": "investigator"}
            else:
                filt = {"entity": "card", "in": {"set": name}}
            for k, v in parsed.items():
                if k != "named":
                    filt[k] = v
            return filt
        if "bind" in parsed:
            filt = {"entity": "card", "in": {"memory": {"key": parsed["bind"]}}}
            # entity unknown; keep in
            extra = {k: v for k, v in parsed.items() if k != "bind"}
            if extra:
                # if filters imply entity? default card is weak; keep entity only if present
                filt = {"in": {"memory": {"key": parsed["bind"]}}}
                filt.update(extra)
                if "entity" not in filt:
                    filt["entity"] = extra.get("entity", "card")
            return filt
        if "entity" in parsed:
            return {k: v for k, v in parsed.items()}
        if "expr" in parsed:
            inner_expr = as_val(parsed["expr"])
            if (
                isinstance(inner_expr, dict)
                and set(inner_expr) == {"each_in"}
                and isinstance(inner_expr["each_in"], dict)
                and "entity" in inner_expr["each_in"]
            ):
                return dict(inner_expr["each_in"])
            return {"entity": "card", "in": inner_expr}
        raise CompileError("候选集合无法收成 filter")


def _desugar_filter_spec(spec: dict[str, Any]) -> dict[str, Any]:
    """Desugar legacy filter shorthands into canonical Boolean Set Algebra (filter_where / set_diff)."""
    diff_excl = spec.pop("other_than", None)
    preds: list[Any] = []
    if "no_enemies" in spec:
        val = spec.pop("no_enemies")
        cnt = {"count": {"set": {"each_in": {"entity": "enemy", "at": {"var": "it"}}}}}
        preds.append({"eq": [cnt, {"lit": 0}]} if val else {"cmp": {"left": cnt, "op": "ge", "right": {"lit": 1}}})
    if "no_investigators" in spec:
        val = spec.pop("no_investigators")
        cnt = {"count": {"set": {"each_in": {"entity": "investigator", "at": {"var": "it"}}}}}
        preds.append({"eq": [cnt, {"lit": 0}]} if val else {"cmp": {"left": cnt, "op": "ge", "right": {"lit": 1}}})
    if "max_remaining_sanity" in spec:
        n = spec.pop("max_remaining_sanity")
        preds.append({"cmp": {"left": {"char": {"of": {"var": "it"}, "name": "remaining_sanity"}}, "op": "le", "right": {"lit": n}}})
    if "has_revelation" in spec:
        b = spec.pop("has_revelation")
        preds.append({"eq": [{"proj": {"of": {"var": "it"}, "field": "has_revelation"}}, {"lit": b}]})
    if "keyword_exclude" in spec:
        kws = spec.pop("keyword_exclude")
        for kw in kws:
            preds.append({"not": {"includes": [{"proj": {"of": {"var": "it"}, "field": "keywords"}}, {"lit": kw}]}})
    if isinstance(spec.get("traits"), dict):
        tdict = spec.pop("traits")
        if tdict.get("all"):
            spec["traits"] = tdict["all"]
        if tdict.get("any"):
            any_items = [
                {"includes": [{"proj": {"of": {"var": "it"}, "field": "traits"}}, {"lit": t}]}
                for t in tdict["any"]
            ]
            preds.append(any_items[0] if len(any_items) == 1 else {"any": any_items})
        if tdict.get("none"):
            for t in tdict["none"]:
                preds.append({"not": {"includes": [{"proj": {"of": {"var": "it"}, "field": "traits"}}, {"lit": t}]}})
    cur: dict[str, Any] = spec
    if diff_excl is not None:
        cur = {"set_diff": {"from": as_set_val(cur), "exclude": diff_excl}}
    if preds:
        pred = preds[0] if len(preds) == 1 else {"all": preds}
        cur = {"filter_where": {"over": as_set_val(cur), "bind": "it", "pred": pred}}
    return cur


def _rightmost_connector_leaf(node: Any) -> Any:
    if isinstance(node, dict):
        if "then" in node:
            return _rightmost_connector_leaf(node["then"]["then"])
        if "and" in node:
            return _rightmost_connector_leaf(node["and"]["right"])
    return node


def _check_untruncated_connector(stmt: Any, parser: Parser) -> None:
    if isinstance(stmt, dict) and ("then" in stmt or "and" in stmt):
        op = "then" if "then" in stmt else "and"
        lhs = stmt[op]["before" if op == "then" else "left"]
        rhs = _rightmost_connector_leaf(stmt)
        for side_name, side in (("左侧", lhs), ("右侧", rhs)):
            if isinstance(side, dict) and ("query" in side or "select" in side):
                raise parser.err(
                    f"{op} {side_name}只有孤立 let/select，后续语句掉出连接词；请用 {{ ... }} 包起多步序列组"
                )


def group_of(stmt: Any) -> Any:
    if isinstance(stmt, list):
        if len(stmt) == 1:
            return stmt[0]
        return {"group": stmt}
    return stmt


def body_as_eff(stmts: list[Any]) -> Any:
    if len(stmts) == 1:
        return stmts[0]
    return {"seq": stmts}


def as_val(node: Any) -> Any:
    if node is None:
        return None
    if isinstance(node, dict) and ("entity" in node or "named" in node or "bind" in node or "each" in node or "union" in node or "expr" in node):
        return as_set_val(node)
    return node


def as_set_spec(node: Any) -> Any:
    if isinstance(node, dict) and set(node) <= SET_ALGEBRA_KEYS:
        return node
    if isinstance(node, dict) and "each" in node:
        return as_set_spec(node["each"])
    if isinstance(node, dict) and "union" in node:
        return {"set_union": [as_set_val(x) for x in node["union"]]}
    if isinstance(node, dict) and "named" in node:
        extra = {k: v for k, v in node.items() if k != "named"}
        if extra:
            spec = dict(extra)
            spec["in"] = {"set": node["named"]}
            if "entity" not in spec:
                spec["entity"] = "card" if node["named"] == "campaign_investigator_cards" else spec.get("entity", "card")
            return spec
        return node["named"] if node["named"] != "collected_reactions" else {"collected_reactions": None}
    if isinstance(node, dict) and "bind" in node:
        extra = {k: v for k, v in node.items() if k != "bind"}
        if extra:
            spec = dict(extra)
            spec["in"] = {"memory": {"key": node["bind"]}}
            return spec
        return {"memory": {"key": node["bind"]}}
    if isinstance(node, dict) and "entity" in node:
        return {k: v for k, v in node.items()}
    if isinstance(node, dict) and "expr" in node:
        return node["expr"]
    if isinstance(node, dict) and "each_in" in node:
        return node["each_in"]
    return node


def as_set_val(node: Any) -> Any:
    if isinstance(node, dict) and set(node) <= SET_ALGEBRA_KEYS:
        return node
    if isinstance(node, dict) and node.get("named") == "collected_reactions":
        return {"collected_reactions": None}
    if isinstance(node, dict) and "named" in node and len(node) == 1:
        return node["named"]
    if isinstance(node, dict) and "bind" in node and len(node) == 1:
        return {"memory": {"key": node["bind"]}}
    if isinstance(node, dict) and "each" in node:
        inner = as_set_spec(node["each"])
        if isinstance(inner, dict) and set(inner) <= SET_ALGEBRA_KEYS:
            return inner
        return {"each_in": inner}
    if isinstance(node, dict) and ("entity" in node or "named" in node or "bind" in node or "union" in node):
        spec = as_set_spec(node)
        if isinstance(spec, str):
            return spec
        if isinstance(spec, dict) and ("collected_reactions" in spec or set(spec) <= SET_ALGEBRA_KEYS):
            return spec
        return {"each_in": spec}
    if isinstance(node, dict) and "expr" in node:
        return node["expr"]
    return node


def coerce_setish(node: Any) -> Any:
    if isinstance(node, dict) and node.get("lit") in ENTITIES:
        return {"each_in": {"matching": {"entity": node["lit"]}}}
    if isinstance(node, dict) and (set(node) <= SET_ALGEBRA_KEYS or "entity" in node or "named" in node or "bind" in node or "each" in node):
        return as_set_val(node)
    return as_val(node)


def encode_filter_val(node: Any) -> Any:
    if isinstance(node, dict) and node.get("lit") in ENTITIES:
        return {"each_in": {"matching": {"entity": node["lit"]}}}
    if isinstance(node, dict) and set(node) <= SET_ALGEBRA_KEYS:
        return node
    if isinstance(node, dict) and "entity" in node:
        return {"each_in": as_set_spec(node)}
    return as_val(node) if not (isinstance(node, dict) and ("named" in node or "bind" in node)) else as_set_val(node)


def encode_set_for_env(parsed: dict[str, Any], key: str) -> Any:
    if isinstance(parsed, dict) and set(parsed) <= SET_ALGEBRA_KEYS:
        return parsed
    if parsed.get("named") and len(parsed) == 1:
        name = parsed["named"]
        if name == "scenario_special_types":
            return {"set": name}
        if name == "collected_reactions":
            return {"collected_reactions": None}
        return name
    spec = as_set_spec(parsed)
    if isinstance(spec, str):
        return spec
    if isinstance(spec, dict) and ("collected_reactions" in spec or set(spec) <= SET_ALGEBRA_KEYS):
        return spec
    return {"each_in": spec}


def encode_expr_for_env(val: Any, key: str) -> Any:
    if val is None:
        return None
    if isinstance(val, dict) and set(val) == {"lit"} and isinstance(val["lit"], (int, bool)):
        return val["lit"]
    if isinstance(val, dict) and set(val) == {"ref"}:
        return val["ref"]
    if isinstance(val, dict) and set(val) == {"lit"} and isinstance(val["lit"], str):
        # zone names and enums as strings; keep quoted strings as strings
        return val["lit"]
    if isinstance(val, dict) and set(val) == {"memory"}:
        return val
    return as_val(val)


def extract_abilities(md: str) -> list[str]:
    blocks = re.findall(r"```text\n(.*?)```", md, flags=re.S)
    return [b for b in blocks if b.lstrip().startswith(("ability ", "card ", "campaign ", "scenario "))]


def compile_source(src: str, filename: str = "") -> dict[str, Any]:
    parser = Parser(src, filename)
    ability = parser.parse_program_ability()
    if parser.cur().kind != "eof":
        raise parser.err("能力后还有记号")
    return ability


def compile_program(src: str, filename: str = "") -> list[dict[str, Any]]:
    parser = Parser(src, filename)
    return parser.parse_program()


def compile_markdown(
    path: Path,
    ids: set[str] | None = None,
    require_card_code: bool = False,
) -> list[dict[str, Any]]:
    text = path.read_text(encoding="utf-8")
    out: list[dict[str, Any]] = []
    seen_ids: set[str] = set()
    for i, src in enumerate(extract_abilities(text)):
        abilities = compile_program(src, f"{path.name}#{i+1}")
        for ability in abilities:
            if require_card_code and not ability.get("card_code"):
                raise CompileError(f"{path.name}#{i+1}: 卡牌能力须包裹在 card \"<code>\" {{ ... }} 块内")
            if ids is None or ability["ability_id"] in ids:
                aid = ability["ability_id"]
                if aid in seen_ids:
                    raise CompileError(f"{path.name}#{i+1}: 全局重复 ability_id {aid!r}")
                seen_ids.add(aid)
                out.append(ability)
    return out


class LoadError(Exception):
    pass


def load_ability(ability: dict[str, Any], path: str) -> None:
    extra = set(ability) - TOP_KEYS
    if extra:
        raise LoadError(f"{path}: 未知字段 {sorted(extra)}")
    for req in ("ability_id", "ability_kind", "condition", "limit", "costs", "effects"):
        if req not in ability:
            raise LoadError(f"{path}: 缺 {req}")
    if "card_code" in ability:
        cc = ability["card_code"]
        if not isinstance(cc, str) or not re.fullmatch(r"[0-9A-Za-z_-]+", cc):
            raise LoadError(f"{path}: 非法 card_code {cc!r}")
    for sc_field in ("campaign_id", "scenario_id"):
        if sc_field in ability:
            sv = ability[sc_field]
            if not isinstance(sv, str) or not re.fullmatch(r"[0-9A-Za-z_:-]+", sv):
                raise LoadError(f"{path}: 非法 {sc_field} {sv!r}")
    if not ability["ability_id"]:
        raise LoadError(f"{path}: ability_id 空")
    if ability["ability_kind"] not in KINDS:
        raise LoadError(f"{path}: 未知 kind")
    if ability.get("play_form") in {"fast_window", "fast_timing"} and ability["ability_kind"] != "play":
        raise LoadError(f"{path}: PlayFormOnNonPlay")
    hook = ability.get("hook")
    if hook is not None:
        keys = [k for k in ("flow_id", "flow_ids", "primitive", "window") if k in hook]
        if len(keys) != 1:
            raise LoadError(f"{path}: hook 须恰有 flow_id/flow_ids/primitive/window 之一")
        if "flow_id" in hook:
            if hook["flow_id"] not in FLOW_IDS:
                raise LoadError(f"{path}: 未列 hook.flow_id {hook['flow_id']!r}")
            if "step" in hook:
                valid_steps = FLOW_NAMED_STEPS.get(hook["flow_id"], set())
                if hook["step"] not in valid_steps:
                    raise LoadError(f"{path}: {hook['flow_id']} 无具名步 {hook['step']!r}")
        if "flow_ids" in hook:
            fids = hook["flow_ids"]
            if not isinstance(fids, list) or len(fids) < 2 or any(f not in FLOW_IDS for f in fids):
                raise LoadError(f"{path}: 非法 hook.flow_ids {fids!r}")
            if "step" in hook:
                for f in fids:
                    valid_steps = FLOW_NAMED_STEPS.get(f, set())
                    if hook["step"] not in valid_steps:
                        raise LoadError(f"{path}: {f} 无具名步 {hook['step']!r}")
        if "primitive" in hook and "step" in hook:
            raise LoadError(f"{path}: primitive 挂钩不能写 step")
        if hook.get("slot") not in {"simultaneous", "resolve", "after"}:
            raise LoadError(f"{path}: 未知 slot")
        if hook.get("slot") == "resolve" and "timing_word" in hook:
            raise LoadError(f"{path}: resolve 不写 timing_word")
        extra_h = set(hook) - {"flow_id", "flow_ids", "primitive", "window", "step", "slot", "timing_word"}
        if extra_h:
            raise LoadError(f"{path}: hook 未知字段 {extra_h}")
        if ability["ability_kind"] == "constant" and hook.get("slot") == "resolve":
            raise LoadError(f"{path}: constant 禁止挂 resolve hook（静态持续请省略 hook，带时点持续请用 simultaneous/after）")
        if ability.get("play_form") == "fast_timing" and hook.get("slot") == "resolve":
            raise LoadError(f"{path}: play fast timed 须挂时点 hook")
    else:
        kind = ability["ability_kind"]
        if kind == "constant":
            if ability["costs"]:
                raise LoadError(f"{path}: 静态 constant 不能有 costs")
            if ability["limit"] != "unlimited":
                raise LoadError(f"{path}: 静态 constant limit 须为 unlimited")
        elif not _is_basic_action(ability["ability_id"], kind, ability.get("action_type")):
            raise LoadError(f"{path}: 缺 hook")
    load_limit(ability["limit"], path)
    if not isinstance(ability["costs"], list) or not isinstance(ability["effects"], list) or not ability["effects"]:
        raise LoadError(f"{path}: costs/effects 须为数组，effects 非空")
    if ability["ability_kind"] == "constant" and hook is None:
        _validate_static_constant_effects(ability["effects"], ability.get("active_zone"), path)
    frame_ctx = frame_ctx_from_hook(hook, ability["ability_kind"])
    load_cond(ability["condition"], path, frame_ctx)
    for item in ability["costs"]:
        load_eff(item, path, in_skill=False, frame_ctx=frame_ctx)
    for item in ability["effects"]:
        load_eff(item, path, in_skill=False, frame_ctx=frame_ctx)


def load_limit(limit: Any, path: str) -> None:
    if limit == "unlimited":
        return
    if isinstance(limit, dict) and set(limit) == {"unlimited"}:
        return
    if isinstance(limit, dict) and set(limit) == {"once_per"} and limit["once_per"] in LIMIT_PERIODS:
        return
    if isinstance(limit, dict) and set(limit) == {"per", "n"} and isinstance(limit["n"], int) and limit["n"] >= 1:
        return
    if isinstance(limit, dict) and set(limit) == {"group_once_per"} and limit["group_once_per"] in LIMIT_PERIODS:
        return
    raise LoadError(f"{path}: 非法 limit {limit!r}")


def load_cond(
    cond: Any,
    path: str,
    frame_ctx: tuple[Any, ...] | None = None,
    lambda_vars: frozenset[str] = frozenset(),
) -> None:
    if not isinstance(cond, dict) or len(cond) != 1:
        raise LoadError(f"{path}: Cond 须单键 {cond!r}")
    key = next(iter(cond))
    val = cond[key]
    if key == "always":
        return
    if key in {"all", "any"}:
        if not isinstance(val, list):
            raise LoadError(f"{path}: {key} 须数组")
        for c in val:
            load_cond(c, path, frame_ctx, lambda_vars)
        return
    if key == "not":
        load_cond(val, path, frame_ctx, lambda_vars)
        return
    if key == "eq":
        if not isinstance(val, list) or len(val) != 2:
            raise LoadError(f"{path}: eq 须两元")
        load_val(val[0], path, frame_ctx, lambda_vars)
        load_val(val[1], path, frame_ctx, lambda_vars)
        return
    if key == "includes":
        load_val(val[0], path, frame_ctx, lambda_vars)
        load_val(val[1], path, frame_ctx, lambda_vars)
        return
    if key == "cmp":
        if val.get("op") not in {"eq", "le", "ge", "lt", "gt"}:
            raise LoadError(f"{path}: 未知 cmp op")
        load_val(val["left"], path, frame_ctx, lambda_vars)
        load_val(val["right"], path, frame_ctx, lambda_vars)
        return
    if key == "test_kind":
        if val not in TEST_KINDS:
            raise LoadError(f"{path}: 未知 test_kind {val!r}")
        return
    if key in {"success", "performing_is", "created_eq", "chronicle_has"}:
        return
    raise LoadError(f"{path}: 未知 Cond {key}")


def load_val(
    val: Any,
    path: str,
    frame_ctx: tuple[Any, ...] | None = None,
    lambda_vars: frozenset[str] = frozenset(),
) -> None:
    if val is None or isinstance(val, (int, bool, str)):
        return
    if isinstance(val, list):
        for x in val:
            load_val(x, path, frame_ctx, lambda_vars)
        return
    if not isinstance(val, dict) or len(val) != 1:
        raise LoadError(f"{path}: Val 须单键 {val!r}")
    key = next(iter(val))
    inner = val[key]
    if key == "lit":
        return
    if key == "var":
        if not isinstance(inner, str) or inner not in lambda_vars:
            raise LoadError(f"{path}: 未绑定谓词变量 var {inner!r}（当前作用域：{sorted(lambda_vars)}）")
        return
    if key == "ref":
        if inner not in REFS:
            raise LoadError(f"{path}: 未知 ref {inner}")
        return
    if key == "step":
        if inner not in STEP_FIELDS:
            raise LoadError(f"{path}: 未知 step 字段 {inner!r}")
        if frame_ctx is not None:
            allowed = allowed_step_fields(frame_ctx)
            if inner not in allowed:
                raise LoadError(
                    f"{path}: 帧 {format_frame_ctx(frame_ctx)} 无字段 step.{inner}（允许：{sorted(allowed)}）"
                )
        return
    if key in {
        "location_of",
        "controller_of",
        "zone_of",
        "zone_class",
        "threat_area_of",
        "connecting_to",
        "connected_to",
        "top_card",
        "prey_designated_target",
    }:
        if key == "prey_designated_target" and isinstance(inner, dict) and "of" in inner:
            load_val(inner["of"], path, frame_ctx, lambda_vars)
        else:
            load_val(inner, path, frame_ctx, lambda_vars)
        return
    if key == "each_in":
        load_set_spec(inner, path, frame_ctx, lambda_vars)
        return
    if key in SET_ALGEBRA_KEYS:
        load_set_spec(val, path, frame_ctx, lambda_vars)
        return
    if key == "count":
        load_set_spec(inner["set"] if isinstance(inner, dict) and "set" in inner else inner, path, frame_ctx, lambda_vars)
        return
    if key in {"add", "mul", "sub"}:
        load_val(inner[0], path, frame_ctx, lambda_vars)
        load_val(inner[1], path, frame_ctx, lambda_vars)
        return
    if key == "causing":
        land_fid = inner.get("land", {}).get("flow_id") if isinstance(inner, dict) else None
        step_f = inner.get("step") if isinstance(inner, dict) else None
        if land_fid not in FLOW_IDS:
            raise LoadError(f"{path}: causing 未知 land.flow_id {land_fid!r}")
        if step_f not in FLOW_FRAME_FIELDS.get(land_fid, set()):
            raise LoadError(f"{path}: causing({land_fid}, {step_f}) 帧无该字段")
        return
    if key in {"proj", "char"}:
        if isinstance(inner, dict) and "of" in inner:
            load_val(inner["of"], path, frame_ctx, lambda_vars)
        return
    if key == "shortest_distance":
        if isinstance(inner, dict):
            load_val(inner.get("from"), path, frame_ctx, lambda_vars)
            load_val(inner.get("to"), path, frame_ctx, lambda_vars)
        return
    if key == "any_of":
        load_set_spec(inner, path, frame_ctx, lambda_vars)
        return
    if key == "matching":
        load_set_spec(inner, path, frame_ctx, lambda_vars)
        return
    if key in {"sum", "max_val"}:
        if not isinstance(inner, dict) or set(inner) != {"over", "bind", "of"}:
            raise LoadError(f"{path}: {key} 须含 over/bind/of")
        if not isinstance(inner["bind"], str) or not inner["bind"]:
            raise LoadError(f"{path}: {key}.bind 须非空字符串")
        load_set_spec(inner["over"], path, frame_ctx, lambda_vars)
        load_val(inner["of"], path, frame_ctx, lambda_vars | {inner["bind"]})
        return
    if key in {"chronicle_has", "chronicle_count", "chronicle_entries"}:
        return
    if key in {"memory", "collected_reactions", "gate_mounted", "set"}:
        return
    raise LoadError(f"{path}: 未知 Val {key}")


PRIMITIVE_SCHEMAS: dict[str, tuple[set[str], set[str] | None]] = {
    "move_card": ({"card", "to"}, {"card", "to", "index"}),
    "transfer_marker": ({"kind", "amount", "from", "to"}, {"kind", "amount", "from", "to"}),
    "set_face": ({"card", "face"}, {"card", "face"}),
    "set_exhausted": ({"card", "exhausted"}, {"card", "exhausted"}),
    "swap_places": ({"a", "b"}, {"a", "b"}),
    "shuffle": ({"region"}, {"region"}),
    "chronicle_log": ({"text"}, {"text", "round", "section", "action"}),
    "chronicle_remember": ({"key", "value"}, {"key", "value"}),
    "register": ({"lifetime"}, None),
    "unregister": (set(), UNREGISTER_ALLOWED),
}


def _check_reg_enum(val: dict[str, Any], key: str, allowed: set[str], path: str, allow_val: bool = False) -> None:
    if key not in val:
        return
    v = val[key]
    if isinstance(v, str):
        if v not in allowed:
            raise LoadError(f"{path}: register 未知 {key} {v!r}")
        return
    if allow_val and isinstance(v, dict):
        return
    raise LoadError(f"{path}: register 非法 {key} {v!r}")


def _validate_register_args(val: dict[str, Any], path: str) -> None:
    lt = val.get("lifetime")
    if not isinstance(lt, str) or lt not in LIFETIMES:
        raise LoadError(f"{path}: register 未知 lifetime {lt!r}")
    if lt == "duration":
        dur = val.get("duration")
        if not isinstance(dur, str) or dur not in DURATIONS:
            raise LoadError(f"{path}: register(lifetime=duration) 须写合法 duration，收到 {dur!r}")
    elif "duration" in val:
        raise LoadError(f"{path}: register 仅 lifetime=duration 时允许 duration")
    discs = [d for d in REGISTER_DISCRIMINATORS if d in val]
    if len(discs) != 1:
        raise LoadError(
            f"{path}: register 须恰匹配 1 类载荷 {list(REGISTER_DISCRIMINATORS)}，收到 {discs}（键：{sorted(val)}）"
        )
    family = discs[0]
    payload_keys = set(val) - {"lifetime", "duration"}
    if family == "rule":
        rname = val["rule"]
        if not isinstance(rname, str) or rname not in REGISTER_RULE_SCHEMAS:
            raise LoadError(f"{path}: register 未知 rule {rname!r}")
        r_req, r_allow = REGISTER_RULE_SCHEMAS[rname]
        req = {"bearer", "rule"} | r_req
        allowed = {"bearer", "rule"} | r_allow
    else:
        req, allowed = REGISTER_FAMILY_SCHEMAS[family]
    missing = req - payload_keys
    if missing:
        raise LoadError(f"{path}: register({family}) 缺必填参数 {sorted(missing)}")
    extra = payload_keys - allowed
    if extra:
        raise LoadError(f"{path}: register({family}) 含未允许参数 {sorted(extra)}")
    if family == "listener_fire":
        has_fires = "fires" in val
        has_body = "body" in val
        if has_fires == has_body:
            raise LoadError(f"{path}: register(listener_fire) 须恰含 fires 或内联 body 之一")
        lf = val["listener_fire"]
        if not isinstance(lf, dict) or not ({"flow_id", "flow_ids", "primitive"} & set(lf)):
            raise LoadError(f"{path}: register.listener_fire 须为有效挂钩对象")
        if "flow_id" in lf and lf["flow_id"] not in FLOW_IDS:
            raise LoadError(f"{path}: register.listener_fire 未列 flow_id {lf['flow_id']!r}")
        if "flow_ids" in lf:
            if not isinstance(lf["flow_ids"], list) or any(f not in FLOW_IDS for f in lf["flow_ids"]):
                raise LoadError(f"{path}: register.listener_fire 非法 flow_ids {lf['flow_ids']!r}")
        if "primitive" in lf and lf["primitive"] not in PRIMITIVES:
            raise LoadError(f"{path}: register.listener_fire 未知 primitive {lf['primitive']!r}")
        if has_body and (not isinstance(val["body"], list) or not val["body"]):
            raise LoadError(f"{path}: register(listener_fire).body 须为非空效果数组")
    elif family == "restriction":
        _check_reg_enum(val, "restriction", ENV_KEY_ENUMS["restriction"], path)
    elif family == "divert":
        _check_reg_enum(val, "divert", DIVERT_NAMES, path)
    elif family == "gate":
        _check_reg_enum(val, "gate", ENV_KEY_ENUMS["gate"], path)
    elif family == "proposition":
        _check_reg_enum(val, "proposition", ENV_KEY_ENUMS["proposition"], path)
    elif family == "keyword":
        _check_reg_enum(val, "keyword", KEYWORDS, path)
    elif family == "stat":
        _check_reg_enum(val, "stat", STATS, path, allow_val=True)
        _check_reg_enum(val, "op", ENV_KEY_ENUMS["op"], path)
    elif family == "plan_kind":
        _check_reg_enum(val, "plan_kind", ENV_KEY_ENUMS["plan_kind"], path)
        _check_reg_enum(val, "op", ENV_KEY_ENUMS["op"], path)
        _check_reg_enum(val, "apply_mode", ENV_KEY_ENUMS["apply_mode"], path)
    elif family == "rule":
        _check_reg_enum(val, "token", TOKEN_KINDS, path, allow_val=True)
        _check_reg_enum(val, "from_token", CHAOS_SYMBOLS, path, allow_val=True)
        _check_reg_enum(val, "as_token", CHAOS_SYMBOLS, path, allow_val=True)
        _check_reg_enum(val, "skill", ENV_KEY_ENUMS["skill"], path, allow_val=True)
        _check_reg_enum(val, "card_type", CARD_TYPES, path, allow_val=True)
        if val.get("rule") == "play_path":
            _check_reg_enum(val, "mode", {"branch", "override"}, path)
            _check_reg_enum(val, "source_zone", ENV_KEY_ENUMS["source_zone"], path)
            _check_reg_enum(val, "play_form", ENV_KEY_ENUMS["play_form"], path)
            _check_reg_enum(val, "window", ENV_KEY_ENUMS["window"], path)
            _check_reg_enum(val, "extra_cost", ENV_KEY_ENUMS["extra_cost"], path)
            _check_reg_enum(val, "extra_cost_token", TOKEN_KINDS, path)
        if "for_skills" in val:
            if not isinstance(val["for_skills"], list) or not val["for_skills"] or any(
                s not in ENV_KEY_ENUMS["skill"] for s in val["for_skills"]
            ):
                raise LoadError(f"{path}: register(rule) 非法 for_skills {val['for_skills']!r}")
        if "actions" in val:
            if not isinstance(val["actions"], list) or not val["actions"] or any(
                a not in ACTION_TYPES for a in val["actions"]
            ):
                raise LoadError(f"{path}: register(rule) 非法 actions {val['actions']!r}")


def _validate_primitive_args(prim: str, val: dict[str, Any], path: str) -> None:
    for pk, pv in val.items():
        if pv is None:
            raise LoadError(f"{path}: {prim}.{pk} 不能为 null")
    if prim == "unregister" and not val:
        raise LoadError(f"{path}: unregister 参数不能空")
    req, allowed = PRIMITIVE_SCHEMAS[prim]
    missing = req - set(val)
    if missing:
        raise LoadError(f"{path}: {prim} 缺必填参数 {sorted(missing)}")
    if allowed is not None:
        extra = set(val) - allowed
        if extra:
            raise LoadError(f"{path}: {prim} 含未允许参数 {sorted(extra)}")
    if prim == "register":
        _validate_register_args(val, path)


def _validate_flow_args(fid: str, env: dict[str, Any], path: str) -> None:
    for pk, pv in env.items():
        if pv is None:
            raise LoadError(f"{path}: {fid} env.{pk} 不能为 null")
    if "step" in env and isinstance(env["step"], str):
        valid_steps = FLOW_NAMED_STEPS.get(fid, set())
        if env["step"] not in valid_steps:
            raise LoadError(f"{path}: {fid} 无具名步 env.step={env['step']!r}")
    if fid == "seq.effect.discard_card":
        if "destination" not in env:
            raise LoadError(f"{path}: seq.effect.discard_card 缺 destination")
        if not ({"card", "cards", "from"} & set(env)):
            raise LoadError(f"{path}: seq.effect.discard_card 缺 card/cards/from")
        if "zone" in env:
            raise LoadError(f"{path}: seq.effect.discard_card 禁旧键 zone")
        if "keep" in env:
            raise LoadError(f"{path}: seq.effect.discard_card 禁旧键 keep（请用 select 指定弃牌张数）")
    elif fid == "seq.effect.search":
        banned = {
            "shuffle",
            "area",
            "filter_trait",
            "then_draw",
            "take_count",
            "include_discard",
            "discard_until_trait",
            "discard_until_enemy_count",
            "deck_scope",
        } & set(env)
        if banned:
            raise LoadError(f"{path}: seq.effect.search 禁旧键/非搜寻糖键 {sorted(banned)}（洗牌请走 seq.effect.shuffle，顶牌弃置循环请用 repeat until + top_card + discard_card）")
    elif fid == "seq.effect.move":
        banned = {"subject_unengaged_trait", "towards"} & set(env)
        if banned:
            raise LoadError(f"{path}: seq.effect.move 禁糖键 {sorted(banned)}（请用地点图算子展开）")
    elif fid == "seq.scenario.resolution":
        banned = {"resolution_act_1_2", "act_3_trauma"} & set(env)
        if banned:
            raise LoadError(f"{path}: seq.scenario.resolution 禁糖键 {sorted(banned)}（请用 if 分支展开）")
    elif fid == "seq.effect.deal":
        missing = {"kind", "amount", "target"} - set(env)
        if missing:
            raise LoadError(f"{path}: seq.effect.deal 缺必填参数 {sorted(missing)}")
        if "redirect_friendly_fire" in env:
            raise LoadError(f"{path}: seq.effect.deal 禁糖键 redirect_friendly_fire")
    elif fid == "seq.draw":
        if "investigator" not in env:
            raise LoadError(f"{path}: seq.draw 缺必填参数 ['investigator']")
        if "step" in env:
            st = env["step"]
            if st == "resolve_drawn":
                if "card" not in env:
                    raise LoadError(f"{path}: seq.draw(step=resolve_drawn) 缺必填参数 ['card']")
                extra = set(env) - {"step", "card", "investigator"}
            else:
                extra = set(env) - {"step", "investigator", "source"}
            if extra:
                raise LoadError(f"{path}: seq.draw 内部步 {st!r} 含未允许参数 {sorted(extra)}")
        else:
            if "amount" not in env:
                raise LoadError(f"{path}: seq.draw 缺必填参数 ['amount']")
            extra = set(env) - {"amount", "investigator", "source", "order"}
            if extra:
                raise LoadError(f"{path}: seq.draw 含未允许参数 {sorted(extra)}")
    elif fid == "seq.enter_hand":
        missing = {"card", "investigator"} - set(env)
        if missing:
            raise LoadError(f"{path}: seq.enter_hand 缺必填参数 {sorted(missing)}")
        extra = set(env) - {"card", "investigator"}
        if extra:
            raise LoadError(f"{path}: seq.enter_hand 含未允许参数 {sorted(extra)}")
    elif fid == "seq.effect.heal":
        missing = {"kind", "amount", "target"} - set(env)
        if missing:
            raise LoadError(f"{path}: seq.effect.heal 缺必填参数 {sorted(missing)}")
        if "investigator" in env:
            raise LoadError(f"{path}: seq.effect.heal 禁 investigator（用 target）")
    elif fid == "seq.effect.attach":
        if "target_most_clues_without" in env:
            raise LoadError(f"{path}: seq.effect.attach 禁单卡糖键 target_most_clues_without（请用 select ... from location where !exists(...) max_by it.clues）")
    elif fid == "seq.replace.instead":
        if "target_kind" not in env:
            raise LoadError(f"{path}: seq.replace.instead 缺必填参数 ['target_kind']")
        if "replacement" in env:
            raise LoadError(f"{path}: seq.replace.instead 禁旧扁平键 replacement（请用结构化块 seq.replace.instead(...) {{ ... }}）")
        extra = set(env) - {"target_kind", "sequence"}
        if extra:
            raise LoadError(f"{path}: seq.replace.instead 含未允许参数 {sorted(extra)}（替换效果请写在 {{ ... }} 块内）")


def load_eff(node: Any, path: str, in_skill: bool, frame_ctx: tuple[Any, ...] | None = None) -> None:
    if not isinstance(node, dict) or len(node) != 1:
        raise LoadError(f"{path}: Eff 须单键 {node!r}")
    key = next(iter(node))
    val = node[key]
    if key in {"empty", "pass", "pay_costs", "resolve_effects", "consume_limit"}:
        return
    if key in PRIMITIVES:
        if not isinstance(val, dict):
            raise LoadError(f"{path}: 原语参数须对象")
        _validate_primitive_args(key, val, path)
        for ek, ev in val.items():
            if key == "register" and ek == "body":
                lf_ctx = frame_ctx_from_hook(val.get("listener_fire"))
                for item in ev:
                    load_eff(item, path, in_skill=False, frame_ctx=lf_ctx)
            else:
                load_env_value(ev, path, frame_ctx)
        return
    if key == "flow":
        fid = val.get("flow_id")
        if fid not in FLOW_IDS:
            raise LoadError(f"{path}: 未列 flow_id {fid}")
        extra = set(val) - {"flow_id", "env", "inserts", "body"}
        if extra:
            raise LoadError(f"{path}: flow 未知字段 {extra}")
        env_map = val.get("env") or {}
        _validate_flow_args(fid, env_map, path)
        for ev in env_map.values():
            load_env_value(ev, path, frame_ctx)
        if "inserts" in val:
            if fid != "seq.skill_test":
                raise LoadError(f"{path}: inserts 只许 seq.skill_test")
            seen = set()
            for ins in val["inserts"]:
                if ins.get("at") not in set(INSERT_AT.values()):
                    raise LoadError(f"{path}: 未知 insert at")
                if ins["at"] in seen:
                    raise LoadError(f"{path}: insert at 重复")
                seen.add(ins["at"])
                ins_ctx = ("insert", ins["at"])
                for item in ins.get("body") or []:
                    load_eff(item, path, in_skill=True, frame_ctx=ins_ctx)
        if fid == "seq.replace.instead":
            body = val.get("body")
            if not isinstance(body, list) or not body:
                raise LoadError(f"{path}: seq.replace.instead 必须带非空替换效果块 body")
            for item in body:
                load_eff(item, path, in_skill, frame_ctx)
        elif "body" in val:
            raise LoadError(f"{path}: body 只许 seq.replace.instead")
        return
    if key == "seq":
        for item in val:
            load_eff(item, path, in_skill, frame_ctx)
        return
    if key == "then":
        load_group(val["before"], path, in_skill, frame_ctx)
        load_group(val["then"], path, in_skill, frame_ctx)
        return
    if key == "and":
        load_group(val["left"], path, in_skill, frame_ctx)
        load_group(val["right"], path, in_skill, frame_ctx)
        return
    if key == "if":
        load_cond(val["pred"], path, frame_ctx)
        load_eff(val["then"], path, in_skill, frame_ctx)
        load_eff(val["else"], path, in_skill, frame_ctx)
        return
    if key == "repeat":
        if "times" in val:
            load_val(val["times"], path, frame_ctx)
        if "over" in val:
            load_set_spec(val["over"], path, frame_ctx)
        if "until" in val:
            load_cond(val["until"], path, frame_ctx)
        body = val.get("body") or []
        if not body:
            raise LoadError(f"{path}: repeat body 空")
        for item in body:
            load_eff(item, path, in_skill, frame_ctx)
        return
    if key == "query":
        load_val(val["val"], path, frame_ctx)
        return
    if key == "select":
        if not isinstance(val, dict):
            raise LoadError(f"{path}: select 须为对象")
        extra_s = set(val) - {"bind_key", "mode", "quantity", "optional", "from", "options"}
        if extra_s:
            raise LoadError(f"{path}: select 未知键 {sorted(extra_s)}")
        if not isinstance(val.get("bind_key"), str) or not val["bind_key"]:
            raise LoadError(f"{path}: select 缺有效 bind_key")
        mode = val.get("mode", "pick")
        if mode not in {"pick", "assign"}:
            raise LoadError(f"{path}: select 未知 mode {mode!r}")
        if "optional" in val and not isinstance(val["optional"], bool):
            raise LoadError(f"{path}: select.optional 须为 bool")
        spec_keys = [k for k in ("from", "options") if k in val]
        if len(spec_keys) != 1:
            raise LoadError(f"{path}: select 须恰有 from 或 options 之一")
        if mode == "assign":
            if "quantity" not in val:
                raise LoadError(f"{path}: select(mode=assign) 必带 quantity")
            if "options" in val:
                raise LoadError(f"{path}: select(mode=assign) 不能用 options")
        if "quantity" in val:
            q = val["quantity"]
            if not isinstance(q, dict):
                raise LoadError(f"{path}: select.quantity 须为对象")
            if set(q) == {"exact"}:
                load_val(q["exact"], path, frame_ctx)
                if isinstance(q["exact"], dict) and set(q["exact"]) == {"lit"} and isinstance(q["exact"]["lit"], int) and q["exact"]["lit"] < 1:
                    raise LoadError(f"{path}: select.quantity.exact 须 >= 1")
            elif "min" in q and set(q) <= {"min", "max"}:
                load_val(q["min"], path, frame_ctx)
                if "max" in q:
                    load_val(q["max"], path, frame_ctx)
                    if (
                        isinstance(q["min"], dict)
                        and set(q["min"]) == {"lit"}
                        and isinstance(q["min"]["lit"], int)
                        and isinstance(q["max"], dict)
                        and set(q["max"]) == {"lit"}
                        and isinstance(q["max"]["lit"], int)
                        and (q["min"]["lit"] < 0 or q["max"]["lit"] < q["min"]["lit"])
                    ):
                        raise LoadError(f"{path}: select.quantity 区间非法")
                elif mode == "assign":
                    raise LoadError(f"{path}: select(mode=assign) 区间必须带 max 上限")
            else:
                raise LoadError(f"{path}: 非法 select.quantity {q!r}")
        if "from" in val:
            load_set_spec(val["from"], path, frame_ctx)
        else:
            if not isinstance(val["options"], list) or not val["options"] or any(not isinstance(o, str) for o in val["options"]):
                raise LoadError(f"{path}: select.options 须非空字符串数组")
        return
    if key == "candidates":
        raise LoadError(f"{path}: 旧节点 candidates 已改名 select")
    if key == "ask":
        raise LoadError(f"{path}: 文本编译装载形不写 ask")
    if key == "group":
        for item in val:
            load_eff(item, path, in_skill, frame_ctx)
        return
    raise LoadError(f"{path}: 未知 Eff {key}")


def load_group(node: Any, path: str, in_skill: bool, frame_ctx: tuple[Any, ...] | None = None) -> None:
    if isinstance(node, dict) and set(node) == {"group"}:
        for item in node["group"]:
            load_eff(item, path, in_skill, frame_ctx)
        return
    load_eff(node, path, in_skill, frame_ctx)


def load_set_spec(
    spec: Any,
    path: str,
    frame_ctx: tuple[Any, ...] | None = None,
    lambda_vars: frozenset[str] = frozenset(),
) -> None:
    if spec is None or isinstance(spec, (str, int, bool)):
        return
    if isinstance(spec, list):
        for item in spec:
            load_set_spec(item, path, frame_ctx, lambda_vars)
        return
    if not isinstance(spec, dict):
        raise LoadError(f"{path}: 非法集合 {spec!r}")
    if len(spec) == 1:
        only_k = next(iter(spec))
        only_v = spec[only_k]
        if only_k in {"set_union", "set_intersect"}:
            if not isinstance(only_v, list) or len(only_v) < 2:
                raise LoadError(f"{path}: {only_k} 须至少 2 项")
            for item in only_v:
                load_set_spec(item, path, frame_ctx, lambda_vars)
            return
        if only_k == "set_diff":
            if not isinstance(only_v, dict) or set(only_v) != {"from", "exclude"}:
                raise LoadError(f"{path}: set_diff 须含 from 与 exclude")
            load_set_spec(only_v["from"], path, frame_ctx, lambda_vars)
            load_set_spec(only_v["exclude"], path, frame_ctx, lambda_vars)
            return
        if only_k == "filter_where":
            if not isinstance(only_v, dict) or set(only_v) != {"over", "bind", "pred"}:
                raise LoadError(f"{path}: filter_where 须含 over/bind/pred")
            if not isinstance(only_v["bind"], str) or not only_v["bind"]:
                raise LoadError(f"{path}: filter_where.bind 须非空字符串")
            load_set_spec(only_v["over"], path, frame_ctx, lambda_vars)
            load_cond(only_v["pred"], path, frame_ctx, lambda_vars | {only_v["bind"]})
            return
        if only_k == "extrema":
            if not isinstance(only_v, dict) or set(only_v) != {"over", "bind", "order", "by"}:
                raise LoadError(f"{path}: extrema 须含 over/bind/order/by")
            if not isinstance(only_v["bind"], str) or not only_v["bind"]:
                raise LoadError(f"{path}: extrema.bind 须非空字符串")
            if only_v["order"] not in {"max", "min"}:
                raise LoadError(f"{path}: extrema.order 须为 max 或 min")
            load_set_spec(only_v["over"], path, frame_ctx, lambda_vars)
            load_val(only_v["by"], path, frame_ctx, lambda_vars | {only_v["bind"]})
            return
    if set(spec) == {"matching"}:
        load_set_spec(spec["matching"], path, frame_ctx, lambda_vars)
        return
    if "any_of" in spec and len(spec) == 1:
        load_set_spec(spec["any_of"], path, frame_ctx, lambda_vars)
        return
    if set(spec) <= {"memory", "key"} or "memory" in spec or "step" in spec or "ref" in spec or "var" in spec or "each_in" in spec or "location_of" in spec or "connected_to" in spec or "chronicle_entries" in spec:
        load_val(spec, path, frame_ctx, lambda_vars)
        return
    extra = set(spec) - CANDIDATE_KEYS - {"set", "cards_in_hand_of", "collected_reactions"}
    if extra:
        raise LoadError(f"{path}: 集合未知键 {extra}")
    for key, val in spec.items():
        if key in {"at", "in", "owned_by", "owns", "controlled_by", "controls", "host", "other_than", "engaged_with", "attached_to", "nearest_by_path_from", "farthest_by_path_from", "matching_skill"}:
            load_val(val, path, frame_ctx, lambda_vars) if not (isinstance(val, dict) and ("entity" in val or "matching" in val or "set" in val or set(val) <= SET_ALGEBRA_KEYS)) else load_set_spec(val, path, frame_ctx, lambda_vars)
        elif key == "shortest_distance_eq" and isinstance(val, dict):
            load_val(val.get("to"), path, frame_ctx, lambda_vars)
            load_val(val.get("equals"), path, frame_ctx, lambda_vars)
        elif key in {"printed_prey", "prey_only_legal", "prey_redirect", "designated_patrol_target"} and isinstance(val, dict):
            load_val(val.get("of"), path, frame_ctx, lambda_vars)


def load_env_value(val: Any, path: str, frame_ctx: tuple[Any, ...] | None = None) -> None:
    if val is None:
        raise LoadError(f"{path}: env 值不能为 null")
    if isinstance(val, (int, bool, str)):
        return
    if isinstance(val, list):
        for item in val:
            load_env_value(item, path, frame_ctx)
        return
    if isinstance(val, dict):
        if len(val) == 1 and next(iter(val)) in ({
            "lit", "ref", "step", "var", "location_of", "controller_of", "zone_of", "zone_class",
            "threat_area_of", "connecting_to", "connected_to", "top_card", "prey_designated_target",
            "each_in", "count", "sum", "max_val", "chronicle_has", "chronicle_count", "chronicle_entries",
            "add", "mul", "sub", "memory", "proj", "char", "causing",
            "shortest_distance", "any_of", "collected_reactions", "gate_mounted", "matching", "set",
        } | SET_ALGEBRA_KEYS):
            load_val(val, path, frame_ctx)
            return
        for item in val.values():
            load_env_value(item, path, frame_ctx)
        return
    raise LoadError(f"{path}: 非法 env 值 {val!r}")


def load_file(path: Path) -> list[dict[str, Any]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, list):
        raise LoadError(f"{path}: 顶层须数组")
    seen_ids: set[str] = set()
    for i, ability in enumerate(data):
        load_ability(ability, f"{path.name}[{i}]")
        aid = ability["ability_id"]
        if aid in seen_ids:
            raise LoadError(f"{path.name}[{i}]: 全局重复 ability_id {aid!r}")
        seen_ids.add(aid)
    return data


TARGETS = [
    ("fp-framework-rules-ir.md", "fp-framework-rules-ir.json", None, False),
    ("fp-keyword-ir.md", "fp-keyword-ir.json", None, False),
    ("fp-instruction-ir.md", "fp-instruction-ir.json", {"prey:mount", "prey_only:mount"}, False),
    ("fp-cards-ir.md", "fp-cards-ir.json", None, True),
    ("fp-campaign-notz-ir.md", "fp-campaign-notz-ir.json", None, False),
]
FENCES = [
    ("fp-framework-rules-translation.md", "fp-framework-rules-ir.json"),
    ("fp-keyword-translation.md", "fp-keyword-ir.json"),
    ("fp-rcore-translation-preview.md", "fp-cards-ir.json"),
]


def dump_json(data: Any) -> str:
    return json.dumps(data, ensure_ascii=False, indent=2) + "\n"


def sync_fences(md_name: str, abilities: list[dict[str, Any]]) -> None:
    path = DOCS / md_name
    text = path.read_text(encoding="utf-8")
    fences = list(re.finditer(r"```json\n(.*?)```", text, flags=re.S))
    if md_name == "fp-instruction-translation.md":
        return
    if len(fences) != len(abilities):
        raise CompileError(f"{md_name}: json 围栏 {len(fences)} ≠ 编译条数 {len(abilities)}")
    out = []
    last = 0
    for fence, ability in zip(fences, abilities):
        out.append(text[last : fence.start()])
        out.append("```json\n")
        out.append(json.dumps(ability, ensure_ascii=False, indent=2))
        out.append("\n```")
        last = fence.end()
    out.append(text[last:])
    path.write_text("".join(out), encoding="utf-8", newline="\n")


def sync_instruction_fences(abilities: list[dict[str, Any]]) -> None:
    path = DOCS / "fp-instruction-translation.md"
    text = path.read_text(encoding="utf-8")
    fences = list(re.finditer(r"```json\n(.*?)```", text, flags=re.S))
    by_id = {a["ability_id"]: a for a in abilities}
    out = []
    last = 0
    for fence in fences:
        raw = fence.group(1)
        try:
            old = json.loads(raw)
        except json.JSONDecodeError:
            continue
        aid = old.get("ability_id")
        if aid in by_id:
            out.append(text[last : fence.start()])
            out.append("```json\n")
            out.append(json.dumps(by_id[aid], ensure_ascii=False, indent=2))
            out.append("\n```")
            last = fence.end()
    out.append(text[last:])
    path.write_text("".join(out), encoding="utf-8", newline="\n")


def compile_all(write: bool) -> dict[str, list[dict[str, Any]]]:
    compiled: dict[str, list[dict[str, Any]]] = {}
    for md, js, ids, req_cc in TARGETS:
        abilities = compile_markdown(DOCS / md, ids, require_card_code=req_cc)
        compiled[js] = abilities
        raw = dump_json(abilities)
        parsed = json.loads(raw)
        seen_ids: set[str] = set()
        for i, ability in enumerate(parsed):
            load_ability(ability, f"{js}[{i}]")
            aid = ability["ability_id"]
            if aid in seen_ids:
                raise LoadError(f"{js}[{i}]: 全局重复 ability_id {aid!r}")
            seen_ids.add(aid)
        if write:
            (DOCS / js).write_text(raw, encoding="utf-8", newline="\n")
    if write:
        for md, js in FENCES:
            sync_fences(md, compiled[js])
        sync_instruction_fences(compiled["fp-instruction-ir.json"])
    return compiled


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    try:
        compiled = compile_all(write=args.write)
    except (CompileError, LoadError) as e:
        print(e, file=sys.stderr)
        return 1
    for js, abilities in compiled.items():
        print(f"{js}: {len(abilities)}")
    if args.check and not args.write:
        for md, js, ids, _ in TARGETS:
            current = json.loads((DOCS / js).read_text(encoding="utf-8"))
            if current != compiled[js]:
                print(f"{js}: 与文本 IR 编译结果不一致", file=sys.stderr)
                return 1
    print("compile+load ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
