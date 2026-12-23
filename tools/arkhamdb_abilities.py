"""Segment and template-compile ArkhamDB card ability text.

Compile policy: reuse established templates/conditions (07 §3.3, prior vertical slices).
Split timing · condition · cost · effect when possible. Ask before extending when no precedent.
"""

from __future__ import annotations

import re
from typing import Any

REVELATION = re.compile(
    r"<b>Revelation</b>\s*[-–]\s*(.+?)(?=\n<b>|\[(?:reaction|action|fast)\]|\Z)",
    re.I | re.S,
)
FORCED = re.compile(
    r"<b>Forced</b>\s*[-–]\s*(.+?)(?=\n<b>|\[(?:reaction|action|fast)\]|\Z)",
    re.I | re.S,
)
TRIGGERED = re.compile(
    r"\[(reaction|action|fast)\]\s*:?\s*(.+?)(?=\n\[|\n<b>|\Z)",
    re.I | re.S,
)

STRIP_HTML = re.compile(r"<[^>]+>")

# Forced / Reaction / LISTENER 共用触发短语 → match_kind / 原时点用语。
# 仅映射已有命名流程 kind；未映射则 JSON 可带效果但不 register_triggered。
# compiled `phase` 只写可听位置 simultaneous / after；原用语写 timing_word。
TRIGGER_PHRASE_MAP: list[tuple[re.Pattern[str], str, str]] = [
    (
        re.compile(r"^After doom is placed on the agenda\.?$", re.I),
        "mythos_place_doom",
        "after",
    ),
    (
        re.compile(r"^After you discover 1 or more clues(?: at .+)?\.?$", re.I),
        "discover_clue",
        "after",
    ),
    (
        re.compile(r"^When the investigation phase ends\.?$", re.I),
        "investigation_phase_ends",
        "when",
    ),
    (
        re.compile(r"^When this enemy is defeated\.?$", re.I),
        "enemy_defeated",
        "when",
    ),
    (
        re.compile(
            r"^After .+ attacks you during the enemy phase\.?$",
            re.I,
        ),
        "enemy_attack",
        "after",
    ),
    (
        re.compile(
            r"^When you would reveal a chaos token(?:[, ]+spend \d+ charges?)?\.?$",
            re.I,
        ),
        "reveal_chaos_token",
        "would",
    ),
]


def listen_fields_for_word(word: str) -> dict[str, str]:
    """原用语 → compiled phase + timing_word（15b）。"""
    slot = "after" if word == "after" else "simultaneous"
    return {"phase": slot, "timing_word": word}

# 「受到伤/恐」：match_kind 恒 damage；affliction_filter 分条件；take_self=true。
# 允许 trigger 尾部挂费用（, exhaust X）。
# would take → timing_word=would（取消/防止/降低/additional 02221 均在此）；
# when take（无 would）→ timing_word=when（预留；现无生产卡）；after take → after。
_TAKE_AFFLICTION = (
    r"(?:damage and/or horror|horror and/or damage|"
    r"damage or horror|horror or damage|"
    r"damage and horror|horror and damage|"
    r"damage|horror)"
)
TAKE_TRIGGER_PHRASE = re.compile(
    rf"^(?P<slot>After|When) you (?P<would>would )?take "
    rf"(?:1 or more )?{_TAKE_AFFLICTION}"
    rf"(?P<tail>\b.*)?$",
    re.I,
)
EXHAUST_COST_TAIL = re.compile(r",\s*exhaust\s+.+$", re.I)

## Mask of Silenus / Statue 式：揭额外 + 选 resolve；费用可在冒号前。
REVEAL_ADDITIONAL_RESOLVE = re.compile(
    r"^(?:When you would reveal a chaos token,\s*)?"
    r"(?:spend (?P<spend>\d+) (?P<use_type>charges?)\s*:\s*)?"
    r"Reveal (?P<extra>\d+) additional tokens?\.\s*"
    r"Choose (?P<resolve>\d+) of those tokens? to resolve(?: and ignore the other)?\.?"
    r"(?P<rest>.*)$",
    re.I | re.S,
)

LEAD_DRAW_FIRE = re.compile(
    r"^The lead investigator draws the topmost copy of Fire! "
    r"in the encounter discard pile",
    re.I,
)

TAKE_HORROR = re.compile(r"^Take (\d+) (direct )?horror\.?", re.I)
TAKE_DAMAGE = re.compile(r"^Take (\d+) (direct )?damage\.?", re.I)
## Optional / may 窄切片：You may take N (direct) horror|damage.
YOU_MAY_TAKE = re.compile(
    r"^You may take (\d+) (direct )?(horror|damage)\.?$",
    re.I,
)
LOSE_RESOURCES = re.compile(r"^Lose (\d+) resource", re.I)
LOSE_ALL_RESOURCES = re.compile(r"^Lose all of your resources\.?", re.I)
GAIN_RESOURCES = re.compile(r"^Gain (\d+) resource", re.I)
ENTER_THREAT = re.compile(r"^Put .+ into play in your threat area\.?", re.I)
LOSE_ACTION = re.compile(r"^Lose (\d+) actions?\.?$", re.I)
PLACE_DOOM_ON_IT = re.compile(r"^Place (\d+) doom on it\.?$", re.I)
PLACE_DOOM_NEAREST_TO_NAMED = re.compile(
    r"^Place 1 doom on the enemy with no doom on it nearest to .+\.?$",
    re.I,
)
LOSE_OR_ATTACK = re.compile(
    r"^Lose (\d+) resource(?:s)?\. If you cannot, this enemy attacks you\.?$",
    re.I,
)
HEAL_SELF = re.compile(r"^Heal (\d+) (damage|horror)\.?$", re.I)
HEAL_DAMAGE_AND_HORROR = re.compile(
    r"^Heal (\d+) damage and (\d+) horror\.?(?:\s*\(Limit once per game\.?\))?\s*\.?$",
    re.I,
)
DISCARD_SOURCE = re.compile(
    r"^(?:\[action\]:\s*)?Discard ([A-Za-z0-9'!\-]+(?:\s+[A-Za-z0-9'!\-]+){0,4})\.?$",
    re.I,
)
CHOOSE_DISCARD_FROM_HAND = re.compile(
    r"^Choose and discard (\d+) cards? from your hand\.?$",
    re.I,
)
CHOOSE_DISCARD_ASSET = re.compile(
    r"^Choose and discard (\d+) assets? you control\.?$",
    re.I,
)
DRAW_CARDS = re.compile(
    r"^(?:\[action\]:\s*)?Draw (\d+) cards?\."
    r"(?:\s*\(Limit once per (?:game|round|phase)\.?\))?\s*$",
    re.I,
)
ATTACH_NEAREST_WITHOUT = re.compile(
    r"^Attach .+ to the nearest location without .+ attached\.?$",
    re.I,
)
ATTACH_YOUR_LOCATION = re.compile(
    r"^Attach .+ to your location(?:\. Limit 1 per location)?\.?$",
    re.I,
)
TEST_SKILL_FAIL_DAMAGE = re.compile(
    r"^Test \[(willpower|intellect|combat|agility)\] \((\d+)\)\. "
    r"If you fail, each investigator at your location takes (\d+) damage\.?$",
    re.I,
)
TEST_SKILL_FAIL_BY_DISCARD_OR_LOSE = re.compile(
    r"^Test \[(willpower|intellect|combat|agility)\] \((\d+)\)\. "
    r"For each point you fail by, you must either "
    r"discard 1 card at random from your hand, or lose 1 resource\.?$",
    re.I,
)
TEST_SKILL_FAIL_BY_ACTION_OR_CLUE = re.compile(
    r"^Test \[(willpower|intellect|combat|agility)\] \((\d+)\)\. "
    r"For each point you fail by, you must either "
    r"lose 1 action or place 1 of your clues on your location\.?$",
    re.I,
)
TEST_SKILL_SUCCEED_DISCARD_SOURCE = re.compile(
    r"^Test \[(willpower|intellect|combat|agility)\] \((\d+)\)\. "
    r"If you succeed, discard .+\.?$",
    re.I,
)
TEST_WP_OR_INT_SUCCEED_DISCARD = re.compile(
    r"^Test \[willpower\] or \[intellect\] \((\d+)\)\. "
    r"If you succeed, discard .+\.?$",
    re.I,
)
TEST_WP_OR_AGI_FAIL_BY = re.compile(
    r"^Test \[willpower\] or \[agility\] \((\d+)\)\. "
    r"Take (\d+) damage for each point you fail by\.?$",
    re.I,
)
## 12127 Extraplanar Visions：难度 X = 手牌数；失败受伤+随机弃手。
TEST_WP_OR_INT_HAND_X_FAIL = re.compile(
    r"^Test \[willpower\] or \[intellect\] \(X\), where X is the number of cards "
    r"in your hand\. If you fail, take (\d+) damage and discard (\d+) cards? "
    r"at random from your hand\.?$",
    re.I,
)
EACH_INV_AT_LOCATION_HORROR = re.compile(
    r"^Each investigator at (?:its|your|this|the attached) location "
    r"takes (\d+) (direct )?horror\.?$",
    re.I,
)
EACH_INV_AT_LOCATION_DAMAGE = re.compile(
    r"^Each investigator at (?:its|your|this|the attached) location "
    r"takes (\d+) (direct )?damage\.?$",
    re.I,
)
FIRE_LOCATION_HEALTH_DAMAGE = re.compile(
    r"^Each non-\[\[Elite\]\] card with health at this location "
    r"takes (\d+) direct damage\.?$",
    re.I,
)

# 12126 · If = L3 情景条件（非 timing）；Otherwise = 互斥效果支
FORBIDDEN_SECRETS_IF_ELSE = re.compile(
    r"^If you have no clues, .+ gains surge\.\s*Otherwise,\s*(.+)\.?\s*$",
    re.I | re.S,
)
RAISING_SUSPICIONS = re.compile(
    r"^Place 1 doom on the nearest enemy with no doom on it\.\s*"
    r"If no doom was placed by this effect, .+ gains surge\.?\s*$",
    re.I | re.S,
)
AERIAL_PURSUIT = re.compile(
    r"^The nearest non-\[\[Elite\]\] enemy moves once toward your location\.\s*"
    r"If it engages an investigator, it makes an immediate attack\.?\s*$",
    re.I | re.S,
)
COSMIC_EVILS = re.compile(
    r"^You must either \(choose one\):\s*"
    r"- Place 1 doom on the current agenda\..*?"
    r"- Take 1 direct damage and 1 direct horror\..+ gains surge\.?\s*$",
    re.I | re.S,
)
FORBIDDEN_SECRETS_FAIL_BY = re.compile(
    r"^test \[intellect\] \(3\)\. For each point you fail by, you must either "
    r"place 1 of your clues on your location, or take 1 horror\.?\s*$",
    re.I | re.S,
)

RESIGN_ABILITY = re.compile(r"^Resign\b", re.I)
GROUP_SPEND_CLUES_DEAL_DAMAGE = re.compile(
    r"^Spend (\d+) \[per_investigator\] clues, as a group:\s*"
    r"Deal (\d+) \[per_investigator\] damage to an enemy at your location\.?$",
    re.I,
)

# Agenda Parley：检定成功后弃掉同地点旁人敌人（title/trait Bystander）
PARLEY_TEST_DISCARD_BYSTANDER = re.compile(
    r"^Parley\.\s*Test \[intellect\] \((\d+)\)\.\s*"
    r"If you succeed, discard a (?:\[\[)?Bystander(?:\]\])? enemy at your location\.?$",
    re.I,
)

# Location Engage：选连结地点敌人 → 移至本地点并交战；卡面可显式豁免借机。
# Engage 类型本身会引发借机攻击；仅正文写明「does not provoke…」时才覆盖。
ENGAGE_FROM_CONNECTING = re.compile(
    r"^Engage\.\s*"
    r"Choose an enemy at a connecting location\.\s*"
    r"That enemy moves to this location and engages you\.?"
    r"(?:\s*This action does not provoke attacks? of opportunity\.?)?$",
    re.I,
)
# 「This action does not…」与括注「(This does not…)」均识别。
NO_AOO_PHRASE = re.compile(
    r"This(?: action)? does not provoke attacks? of opportunity\.?",
    re.I,
)

# ArkhamDB Core 玩家牌用 [fast] 标记 Free triggered（闪电图标）；≠ Fast 关键词打出。
FAST_DURING_TURN_EXHAUST_MOVE = re.compile(
    r"^During your turn,\s*exhaust\s+.+?:\s*Move to a connecting location\.?\s*$",
    re.I,
)
FAST_DURING_TURN_MOVE_INV_COUNT = re.compile(
    r"^During your turn,\s*"
    r"if there are exactly 1 or 2 investigators in the game:\s*"
    r"Move to a connecting location\."
    r"(?:\s*\(Group limit once per round\.?\))?\s*$",
    re.I,
)

# If 子句分类（编译元数据 · 07-composition §3.3）
# 能力多要素：Forced When=timing、if=condition、能拆就拆（OQ-ADB-10）
IF_TIMING_HINTS = re.compile(
    r"\b(during this test|when you draw|after you|before you|at the start of|"
    r"when your turn begins|while .+ test is resolving)\b",
    re.I,
)
IF_REVEAL_TOKEN = re.compile(r"if you reveal a \[", re.I)


def plain_text(raw: str) -> str:
    text = STRIP_HTML.sub("", raw)
    return re.sub(r"\s+", " ", text).strip()


def _affliction_filter_from_take_text(text: str) -> str:
    lower = text.lower()
    ## 勿把「1 or more damage」里的 or 当成伤/恐双通道。
    if re.search(
        r"damage\s+and/or\s+horror|horror\s+and/or\s+damage|"
        r"damage\s+or\s+horror|horror\s+or\s+damage|"
        r"damage\s+and\s+horror|horror\s+and\s+damage",
        lower,
    ):
        return "either"
    has_dmg = "damage" in lower
    has_hor = "horror" in lower
    if has_dmg and has_hor:
        return "either"
    if has_hor:
        return "horror"
    return "damage"


def match_take_trigger_phrase(trigger: str) -> dict[str, str] | None:
    """After/When you (would) take damage|horror|and/or → damage + affliction_filter."""
    text = plain_text(trigger).rstrip(".").strip()
    if not text:
        return None
    cleaned = EXHAUST_COST_TAIL.sub("", text).strip().rstrip(".,").strip()
    m = TAKE_TRIGGER_PHRASE.match(cleaned)
    if m is None:
        return None
    slot = m.group("slot")
    would = bool(m.group("would"))
    # would take → would（含 cancel/additional）；裸 when take → when（预留）。
    if would:
        word = "would"
    elif slot.lower() == "when":
        word = "when"
    else:
        word = "after"
    filt = _affliction_filter_from_take_text(cleaned)
    fields = listen_fields_for_word(word)
    return {
        "match_kind": "damage",
        "phase": fields["phase"],
        "timing_word": fields["timing_word"],
        "timing": f"{word}_damage",
        "affliction_filter": filt,
        "take_self": True,
    }


def match_trigger_phrase(trigger: str) -> dict[str, Any] | None:
    text = plain_text(trigger).rstrip(".").strip()
    if not text:
        return None
    take = match_take_trigger_phrase(text)
    if take is not None:
        return take
    for pattern, match_kind, word in TRIGGER_PHRASE_MAP:
        if pattern.match(text):
            fields = listen_fields_for_word(word)
            return {
                "match_kind": match_kind,
                "phase": fields["phase"],
                "timing_word": fields["timing_word"],
                "timing": f"{word}_{match_kind}",
            }
    return None


def peel_exhaust_cost(trigger: str) -> tuple[str, bool]:
    """从 trigger 尾剥 `, exhaust …` 费用；返回 (干净 trigger, 是否有 exhaust)。"""
    text = plain_text(trigger).strip()
    if not text:
        return "", False
    if EXHAUST_COST_TAIL.search(text):
        return EXHAUST_COST_TAIL.sub("", text).strip().rstrip(",").strip(), True
    return text, False


def split_forced_body(body: str) -> tuple[str, str]:
    if ":" in body:
        trigger, effect = body.split(":", 1)
        return trigger.strip(), effect.strip()
    return "", body.strip()


def _with_exhaust_cost(compiled: dict[str, Any]) -> dict[str, Any]:
    """效果前插入 exhaust_source（reaction 费用）。"""
    if compiled.get("template") == "seq":
        steps = list(compiled.get("steps", []))
        return {
            **compiled,
            "steps": [{"template": "exhaust_source"}, *steps],
            "translation": compiled.get("translation", "full_expand"),
        }
    return {
        "template": "seq",
        "translation": "full_expand",
        "steps": [{"template": "exhaust_source"}, compiled],
    }


def classify_if_kind(body: str, segment_kind: str) -> str:
    """Classify leading If: timing | condition | both."""
    if not body.lower().startswith("if "):
        return ""
    if segment_kind in ("reaction", "action", "fast", "forced"):
        trigger, _ = split_forced_body(body) if segment_kind == "forced" else ("", body)
        if trigger:
            return "timing"
    if IF_REVEAL_TOKEN.search(body) and IF_TIMING_HINTS.search(body):
        return "both"
    if IF_TIMING_HINTS.search(body):
        return "timing"
    return "condition"


def segment_abilities(text: str) -> list[dict[str, Any]]:
    if not text:
        return []
    hits: list[tuple[int, dict[str, Any]]] = []
    for match in REVELATION.finditer(text):
        body = plain_text(match.group(1))
        hits.append(
            (
                match.start(),
                {
                    "kind": "revelation",
                    "body": body,
                },
            )
        )
    for match in FORCED.finditer(text):
        raw = match.group(1)
        body = plain_text(raw)
        trigger, effect = split_forced_body(body)
        hits.append(
            (
                match.start(),
                {
                    "kind": "forced",
                    "body": effect if effect else body,
                    "trigger": trigger,
                },
            )
        )
    for match in TRIGGERED.finditer(text):
        kind = match.group(1).lower()
        body = plain_text(match.group(2))
        hits.append(
            (
                match.start(),
                {
                    "kind": kind,
                    "body": body,
                },
            )
        )
    hits.sort(key=lambda item: item[0])
    segments: list[dict[str, Any]] = []
    for index, (_, payload) in enumerate(hits):
        payload["index"] = index
        if_kind = classify_if_kind(str(payload.get("body", "")), str(payload.get("kind", "")))
        if if_kind:
            payload["if_kind"] = if_kind
        segments.append(payload)
    return segments


def compile_forbidden_secrets_fail_by(body: str) -> dict[str, Any] | None:
    if not FORBIDDEN_SECRETS_FAIL_BY.match(body.strip()):
        return None
    return {
        "template": "skill_test",
        "skill": "intellect",
        "difficulty": 3,
        "st7": {
            "on_fail_by_each": {
                "template": "choice_must",
                "prompt_id": "12126:fail_by",
                "options": [
                    {"id": "clue", "template": "place_clue_on_location"},
                    {"id": "horror", "template": "take_horror", "amount": 1},
                ],
            },
        },
    }


def compile_cosmic_evils(body: str) -> dict[str, Any] | None:
    if not COSMIC_EVILS.match(body):
        return None
    return {
        "template": "choice_must",
        "prompt_id": "12124:revelation",
        "options": [
            {"id": "agenda", "template": "place_doom_on_current_agenda", "may_advance_agenda": True},
            {
                "id": "punish",
                "template": "seq",
                "steps": [
                    {"template": "take_damage", "amount": 1, "direct": True},
                    {"template": "take_horror", "amount": 1, "direct": True},
                    {"template": "grant_surge"},
                ],
            },
        ],
    }


def compile_revelation_if_else(body: str) -> dict[str, Any] | None:
    m = FORBIDDEN_SECRETS_IF_ELSE.match(body)
    if not m:
        return None
    else_body = m.group(1).strip()
    else_compiled = compile_forbidden_secrets_fail_by(else_body)
    if else_compiled is None:
        else_compiled = {
            "template": "uncompiled",
            "body": else_body,
            "status": "stub",
        }
    return {
        "template": "if_else",
        "if_kind": "condition",
        "evaluate": "at_entry",
        "condition": "investigator_has_no_clues",
        "then": {"template": "grant_surge"},
        "else": else_compiled,
    }


def compile_aerial_pursuit(body: str) -> dict[str, Any] | None:
    if not AERIAL_PURSUIT.match(body):
        return None
    return {
        "template": "seq",
        "steps": [
            {"template": "resolve_location", "target": "drawer_location"},
            {
                "template": "nest_enemy_move",
                "trait_exclude": ["Elite"],
            },
            {
                "template": "if_else",
                "if_kind": "condition",
                "evaluate": "after_step",
                "condition": "previous_step_engaged_investigator",
                "then": {"template": "nest_enemy_attack"},
            },
        ],
    }


def compile_raising_suspicions(body: str) -> dict[str, Any] | None:
    # 12160 · Seq(place_doom → if_else after_step · 07 §3.3)
    if not RAISING_SUSPICIONS.match(body):
        return None
    return {
        "template": "seq",
        "steps": [
            {"template": "place_doom_nearest_enemy_without_doom"},
            {
                "template": "if_else",
                "if_kind": "condition",
                "evaluate": "after_step",
                "condition": "previous_step_not_created",
                "then": {"template": "grant_surge"},
            },
        ],
    }


def compile_lose_or_attack(body: str) -> dict[str, Any] | None:
    m = LOSE_OR_ATTACK.match(body.strip())
    if not m:
        return None
    return {
        "template": "seq",
        "steps": [
            {"template": "lose_resources", "amount": int(m.group(1))},
            {
                "template": "if_else",
                "if_kind": "condition",
                "evaluate": "after_step",
                "condition": "previous_step_not_created",
                "then": {
                    "template": "nest_enemy_attack",
                    "enemy": "source",
                    "target": "controller",
                },
            },
        ],
    }


def _leaf_take_damage(amount: int, **extra: Any) -> dict[str, Any]:
    """D→C：nest `seq.effect.deal.assignable`（待分配；kind+amount）。"""
    out: dict[str, Any] = {
        "template": "take_damage",
        "flow_id": "seq.effect.deal.assignable",
        "kind": "damage",
        "amount": amount,
        "target": "controller",
    }
    out.update(extra)
    return out


def _leaf_deal_assignable(
    damage: int = 0, horror: int = 0, **extra: Any
) -> dict[str, Any]:
    """伤+恐同条待分配；翻译用 Simultaneous 修饰 Apply 侧（引擎同帧同时写）。"""
    out: dict[str, Any] = {
        "template": "deal_assignable",
        "flow_id": "seq.effect.deal.assignable",
        "damage": damage,
        "horror": horror,
        "target": "controller",
        "simultaneous": damage > 0 and horror > 0,
    }
    out.update(extra)
    return out


def _leaf_discard_from_hand(amount: int, mode: str = "random") -> dict[str, Any]:
    """D→C：统一 nest `seq.effect.discard_card` + from=hand。"""
    return {
        "template": "discard_card",
        "flow_id": "seq.effect.discard_card",
        "from": "hand",
        "investigator": "controller",
        "amount": amount,
        "mode": mode,
    }


def _leaf_discard_source() -> dict[str, Any]:
    """弃置来源卡 · nest `seq.effect.discard_card`（card_id=source）。"""
    return {
        "template": "discard_source",
        "flow_id": "seq.effect.discard_card",
        "card_id": "source",
    }


def expand_skill_or_test(
    skills: list[str],
    prompt_id: str,
    st7: dict[str, Any],
    *,
    difficulty: int | None = None,
    difficulty_source: str | None = None,
    memory_key: str = "picked_skill",
) -> dict[str, Any]:
    """应展尽展 · 禁糖：PI 只选技能 → nest `seq.skill_test`（检定体不重复）。"""
    test: dict[str, Any] = {
        "template": "nest_skill_test",
        "flow_id": "seq.skill_test",
        "investigator": "controller",
        "skill": f"memory:{memory_key}",
        "st7": st7,
    }
    if difficulty is not None:
        test["difficulty"] = difficulty
    if difficulty_source is not None:
        test["difficulty_source"] = difficulty_source
    return {
        "template": "seq",
        "translation": "full_expand",
        "steps": [
            {
                "template": "pick_option",
                "options": list(skills),
                "prompt_id": prompt_id,
                "memory_key": memory_key,
            },
            test,
        ],
    }


def compile_test_wp_or_agi_fail_by(body: str) -> dict[str, Any] | None:
    m = TEST_WP_OR_AGI_FAIL_BY.match(body.strip())
    if not m:
        return None
    difficulty = int(m.group(1))
    amount = int(m.group(2))
    return expand_skill_or_test(
        ["willpower", "agility"],
        "skill_test:willpower_or_agility",
        {"on_fail_by_each": _leaf_take_damage(amount)},
        difficulty=difficulty,
    )


def compile_test_wp_or_int_hand_x_fail(body: str) -> dict[str, Any] | None:
    """12127：Willpower/Intellect；难度 = 手牌张数；失败受伤+随机弃手。"""
    m = TEST_WP_OR_INT_HAND_X_FAIL.match(body.strip())
    if m is None:
        return None
    dmg = int(m.group(1))
    discard_n = int(m.group(2))
    return expand_skill_or_test(
        ["willpower", "intellect"],
        "skill_test:willpower_or_intellect",
        {
            "on_fail": {
                "template": "seq",
                "steps": [
                    _leaf_take_damage(dmg),
                    _leaf_discard_from_hand(discard_n, "random"),
                ],
            },
        },
        difficulty_source="hand_count",
    )


def compile_resign(body: str) -> dict[str, Any] | None:
    text = body.strip()
    if not RESIGN_ABILITY.match(text):
        return None
    # Resign 类型本身不借机；卡面「does not provoke…」只是复述，不另挂 SKIP_AOO。
    # 信封：nest seq.effect.resign（after_resign 可听）。叙事句不译效果。
    return {
        "template": "seq",
        "action_types": ["activate", "resign"],
        "steps": [
            {
                "template": "nest_resign",
                "flow_id": "seq.effect.resign",
            }
        ],
        "translation": "full_expand",
    }


def compile_group_spend_clues_deal_damage(body: str) -> dict[str, Any] | None:
    m = GROUP_SPEND_CLUES_DEAL_DAMAGE.match(body.strip())
    if not m:
        return None
    spend_n = int(m.group(1))
    dmg_n = int(m.group(2))
    return {
        "template": "seq",
        "steps": [
            {
                "template": "spend_clues_group",
                "amount": spend_n,
                "per_investigator": True,
            },
            {
                "template": "deal_damage",
                "amount": dmg_n,
                "per_investigator": True,
                "target": "enemy_at_controller_location",
            },
        ],
    }


def compile_move_to_connecting_steps() -> list[dict[str, Any]]:
    """PI 选连接地点 + nest 移动（无内嵌 Gate；清 nest_move_connecting 债）。"""
    return [
        {
            "template": "pick_target",
            "filter": "location_connecting",
            "prompt_id": "pick:move_connecting",
            "memory_key": "picked_location",
        },
        {
            "template": "nest_move_to",
            "location": "memory:picked_location",
        },
    ]


def compile_engage_from_connecting(body: str) -> dict[str, Any] | None:
    text = body.strip()
    if not ENGAGE_FROM_CONNECTING.match(text):
        return None
    # SKIP_AOO → PI → 限制类抑制自动交战 → nest move（仍走 auto-engage 入口）→ nest 明示交战。
    # 移入后按常识会尝试自动交战；SUPPRESS_AUTO_ENGAGE 在该入口读取后分支，改由 nest seq.engage。
    steps: list[dict[str, Any]] = []
    if NO_AOO_PHRASE.search(text):
        steps.append({"template": "no_provoke_aoo"})
    steps.extend(
        [
            {
                "template": "pick_target",
                "filter": "enemy_at_connecting",
                "prompt_id": "pick:engage_connecting",
                "memory_key": "picked_enemy",
            },
            {
                "template": "suppress_auto_engage",
                "enemy": "memory:picked_enemy",
            },
            {
                "template": "nest_enemy_move_to",
                "flow_id": "seq.enemy.move",
                "enemy": "memory:picked_enemy",
                "location": "source_location",
            },
            {
                "template": "nest_engage",
                "flow_id": "seq.engage",
                "enemy": "memory:picked_enemy",
                "investigator": "controller",
                "mode": "effect",
            },
        ]
    )
    return {
        "template": "seq",
        "action_types": ["activate", "engage"],
        "translation": "full_expand",
        "steps": steps,
    }


def compile_parley_discard_bystander(body: str) -> dict[str, Any] | None:
    m = PARLEY_TEST_DISCARD_BYSTANDER.match(body.strip())
    if not m:
        return None
    return {
        "template": "skill_test",
        "skill": "intellect",
        "difficulty": int(m.group(1)),
        "action_types": ["activate", "parley"],
        "st7": {
            "on_success": {
                "template": "discard_card",
                "trait": "Bystander",
                "at": "controller_location",
                "mode": "choose",
            },
        },
    }


def compile_heal_damage_and_horror(body: str) -> dict[str, Any] | None:
    m = HEAL_DAMAGE_AND_HORROR.match(body.strip())
    if not m:
        return None
    return {
        "template": "seq",
        "steps": [
            {"template": "heal", "kind": "damage", "amount": int(m.group(1))},
            {"template": "heal", "kind": "horror", "amount": int(m.group(2))},
        ],
    }


def compile_discard_source(body: str) -> dict[str, Any] | None:
    m = DISCARD_SOURCE.match(body.strip())
    if not m:
        return None
    name = m.group(1).strip().lower()
    # 排除「弃遭遇牌库顶直至…」等手续句，仅匹配弃置具名来源卡。
    if any(tok in name for tok in ("from the", "until", "cards", "top of")):
        return None
    return {"template": "discard_source"}


def compile_choose_discard_from_hand(body: str) -> dict[str, Any] | None:
    m = CHOOSE_DISCARD_FROM_HAND.match(body.strip())
    if not m:
        return None
    return _leaf_discard_from_hand(int(m.group(1)), "choose")


def compile_choose_discard_asset(body: str) -> dict[str, Any] | None:
    m = CHOOSE_DISCARD_ASSET.match(body.strip())
    if not m:
        return None
    return {
        "template": "discard_card",
        "amount": int(m.group(1)),
        "mode": "choose",
        "at": "controlled_assets",
    }


def compile_draw_cards(body: str) -> dict[str, Any] | None:
    m = DRAW_CARDS.match(body.strip())
    if not m:
        return None
    return {
        "template": "draw",
        "amount": int(m.group(1)),
    }


def compile_attach(body: str) -> dict[str, Any] | None:
    text = body.strip()
    if ATTACH_NEAREST_WITHOUT.match(text):
        return {"template": "attach_nearest_without_same"}
    if ATTACH_YOUR_LOCATION.match(text):
        return {"template": "attach_controller_location"}
    # 显现段常附带 lasting / 附加句；只译首句 Attach（其余标 partial）
    if text.lower().startswith("attach "):
        parts = [p.strip() for p in text.split(".") if p.strip()]
        for end in range(1, min(len(parts), 2) + 1):
            prefix = ". ".join(parts[:end]) + "."
            if ATTACH_NEAREST_WITHOUT.match(prefix):
                return {"template": "attach_nearest_without_same"}
            if ATTACH_YOUR_LOCATION.match(prefix):
                return {"template": "attach_controller_location"}
    return None


def compile_test_wp_or_int_succeed_discard(body: str) -> dict[str, Any] | None:
    m = TEST_WP_OR_INT_SUCCEED_DISCARD.match(body.strip())
    if not m:
        return None
    difficulty = int(m.group(1))
    return expand_skill_or_test(
        ["willpower", "intellect"],
        "skill_test:willpower_or_intellect",
        {"on_success": _leaf_discard_source()},
        difficulty=difficulty,
    )


def compile_each_investigator_at_location(body: str) -> dict[str, Any] | None:
    text = body.strip()
    m = EACH_INV_AT_LOCATION_HORROR.match(text)
    if m:
        return {
            "template": "take_horror",
            "amount": int(m.group(1)),
            "direct": bool(m.group(2)),
            "target": {
                "each_in": {
                    "matching": {
                        "entity": "investigator",
                        "at": {"location_of": {"ref": "source"}},
                    }
                }
            },
        }
    m = EACH_INV_AT_LOCATION_DAMAGE.match(text)
    if m:
        return {
            "template": "take_damage",
            "amount": int(m.group(1)),
            "direct": bool(m.group(2)),
            "target": {
                "each_in": {
                    "matching": {
                        "entity": "investigator",
                        "at": {"location_of": {"ref": "source"}},
                    }
                }
            },
        }
    return None


def compile_fire_location_health_damage(body: str) -> dict[str, Any] | None:
    m = FIRE_LOCATION_HEALTH_DAMAGE.match(body.strip())
    if not m:
        return None
    return {
        "template": "deal_damage",
        "amount": int(m.group(1)),
        "direct": True,
        "target": "non_elite_with_health_at_attached_location",
    }


def compile_test_skill_fail_damage(body: str) -> dict[str, Any] | None:
    m = TEST_SKILL_FAIL_DAMAGE.match(body.strip())
    if not m:
        return None
    return {
        "template": "skill_test",
        "skill": m.group(1).lower(),
        "difficulty": int(m.group(2)),
        "st7": {
            "on_fail": {
                "template": "deal_damage",
                "amount": int(m.group(3)),
                "target": {
                    "each_in": {
                        "matching": {
                            "entity": "investigator",
                            "at": {"location_of": {"ref": "controller"}},
                        }
                    }
                },
            },
        },
    }


def compile_test_fail_by_discard_or_lose(body: str) -> dict[str, Any] | None:
    m = TEST_SKILL_FAIL_BY_DISCARD_OR_LOSE.match(body.strip())
    if not m:
        return None
    return {
        "template": "skill_test",
        "skill": m.group(1).lower(),
        "difficulty": int(m.group(2)),
        "st7": {
            "on_fail_by_each": {
                "template": "choice_must",
                "prompt_id": "fail_by:discard_or_lose_resource",
                "options": [
                    {
                        "id": "discard",
                        **_leaf_discard_from_hand(1, "random"),
                    },
                    {"id": "resource", "template": "lose_resources", "amount": 1},
                ],
            },
        },
    }


def compile_test_fail_by_action_or_clue(body: str) -> dict[str, Any] | None:
    m = TEST_SKILL_FAIL_BY_ACTION_OR_CLUE.match(body.strip())
    if not m:
        return None
    return {
        "template": "skill_test",
        "skill": m.group(1).lower(),
        "difficulty": int(m.group(2)),
        "st7": {
            "on_fail_by_each": {
                "template": "choice_must",
                "prompt_id": "fail_by:lose_action_or_clue",
                "options": [
                    {"id": "action", "template": "lose_action", "amount": 1},
                    {"id": "clue", "template": "place_clue_on_location"},
                ],
            },
        },
    }


def compile_test_succeed_discard_source(body: str) -> dict[str, Any] | None:
    m = TEST_SKILL_SUCCEED_DISCARD_SOURCE.match(body.strip())
    if not m:
        return None
    return {
        "template": "skill_test",
        "skill": m.group(1).lower(),
        "difficulty": int(m.group(2)),
        "st7": {"on_success": {"template": "discard_source"}},
    }


def compile_you_may_take(body: str) -> dict[str, Any] | None:
    """Optional 编译糖：You may take N horror/damage → choice_optional。"""
    m = YOU_MAY_TAKE.match(body.strip())
    if m is None:
        return None
    amount = int(m.group(1))
    direct = bool(m.group(2))
    kind = m.group(3).lower()
    template = "take_horror" if kind == "horror" else "take_damage"
    return {
        "template": "choice_optional",
        "prompt_id": f"may:{template}",
        "memory_key": "optional_chose",
        "body": {
            "template": template,
            "amount": amount,
            "direct": direct,
        },
    }


def compile_reveal_additional_resolve(body: str) -> dict[str, Any] | None:
    """将要揭示：揭 N+1、选 M resolve（Mask of Silenus / Grotesque Statue）。"""
    m = REVEAL_ADDITIONAL_RESOLVE.match(body.strip())
    if m is None:
        return None
    extra = int(m.group("extra"))
    resolve_n = int(m.group("resolve"))
    reveal_count = extra + 1
    steps: list[dict[str, Any]] = []
    spend = m.group("spend")
    if spend:
        use_raw = str(m.group("use_type") or "charge").lower()
        use_type = "charges" if use_raw.startswith("charge") else use_raw
        steps.append(
            {
                "template": "spend_use",
                "use_type": use_type,
                "amount": int(spend),
                "card_id": "source",
            }
        )
    steps.append(
        {
            "template": "chaos_reveal_replace",
            "reveal_count": reveal_count,
            "resolve_count": resolve_n,
            "ability_id": "source",
        }
    )
    rest = plain_text(m.group("rest") or "")
    ## 「If you resolved a token with a symbol, take N horror.」
    horror_m = re.search(
        r"If you resolved a token with a symbol,\s*take\s+(\d+)\s+horror\.?",
        rest,
        re.I,
    )
    if horror_m:
        steps.append(
            {
                "template": "after_reveal_if_resolved_symbol",
                "body": {
                    "template": "take_horror",
                    "amount": int(horror_m.group(1)),
                },
            }
        )
        rest = (rest[: horror_m.start()] + rest[horror_m.end() :]).strip()
    ## 去掉句末残余标点，避免「…horror.」拆分后只剩「.」判 partial。
    rest = rest.strip(" .;,").strip()
    status = "full" if not rest else "partial"
    return {
        "template": "seq",
        "steps": steps,
        "translation": "full_expand",
        "status": status,
    }


## Olive 式：reveal N instead of 1, choose M … ignore the other.
REVEAL_INSTEAD_RESOLVE = re.compile(
    r"^[Rr]eveal\s+(?P<reveal>\d+)\s+chaos tokens?\s+instead of\s+1,?\s*"
    r"choose\s+(?P<resolve>\d+)\s+of those tokens?\s+to resolve"
    r"(?:,?\s*and ignore the other)?\.?\s*(?P<rest>.*)$",
    re.I | re.S,
)


def compile_reveal_instead_resolve(body: str) -> dict[str, Any] | None:
    m = REVEAL_INSTEAD_RESOLVE.match(body.strip())
    if m is None:
        return None
    return {
        "template": "chaos_reveal_replace",
        "reveal_count": int(m.group("reveal")),
        "resolve_count": int(m.group("resolve")),
        "ability_id": "source",
        "translation": "full_expand",
        "status": "full" if not plain_text(m.group("rest") or "") else "partial",
    }


def compile_effect_body(body: str) -> dict[str, Any] | None:
    if not body:
        return None
    reveal_extra = compile_reveal_additional_resolve(body)
    if reveal_extra is not None:
        return reveal_extra
    reveal_instead = compile_reveal_instead_resolve(body)
    if reveal_instead is not None:
        return reveal_instead
    you_may = compile_you_may_take(body)
    if you_may is not None:
        return you_may
    cosmic = compile_cosmic_evils(body)
    if cosmic is not None:
        return cosmic
    revelation_branch = compile_revelation_if_else(body)
    if revelation_branch is not None:
        return revelation_branch
    raising = compile_raising_suspicions(body)
    if raising is not None:
        return raising
    aerial = compile_aerial_pursuit(body)
    if aerial is not None:
        return aerial
    lose_or_attack = compile_lose_or_attack(body)
    if lose_or_attack is not None:
        return lose_or_attack
    each_loc = compile_each_investigator_at_location(body)
    if each_loc is not None:
        return each_loc
    fire_dmg = compile_fire_location_health_damage(body)
    if fire_dmg is not None:
        return fire_dmg
    skill_choice = compile_test_wp_or_agi_fail_by(body)
    if skill_choice is not None:
        return skill_choice
    hand_x = compile_test_wp_or_int_hand_x_fail(body)
    if hand_x is not None:
        return hand_x
    wp_or_int = compile_test_wp_or_int_succeed_discard(body)
    if wp_or_int is not None:
        return wp_or_int
    fail_dmg = compile_test_skill_fail_damage(body)
    if fail_dmg is not None:
        return fail_dmg
    fail_by_disc = compile_test_fail_by_discard_or_lose(body)
    if fail_by_disc is not None:
        return fail_by_disc
    fail_by_act = compile_test_fail_by_action_or_clue(body)
    if fail_by_act is not None:
        return fail_by_act
    succeed_disc = compile_test_succeed_discard_source(body)
    if succeed_disc is not None:
        return succeed_disc
    parley = compile_parley_discard_bystander(body)
    if parley is not None:
        return parley
    engage_conn = compile_engage_from_connecting(body)
    if engage_conn is not None:
        return engage_conn
    resign = compile_resign(body)
    if resign is not None:
        return resign
    group_clues = compile_group_spend_clues_deal_damage(body)
    if group_clues is not None:
        return group_clues
    attach = compile_attach(body)
    if attach is not None:
        return attach
    discard_src = compile_discard_source(body)
    if discard_src is not None:
        return discard_src
    discard_hand = compile_choose_discard_from_hand(body)
    if discard_hand is not None:
        return discard_hand
    discard_asset = compile_choose_discard_asset(body)
    if discard_asset is not None:
        return discard_asset
    draw_cards = compile_draw_cards(body)
    if draw_cards is not None:
        return draw_cards
    heal_both = compile_heal_damage_and_horror(body)
    if heal_both is not None:
        return heal_both
    m = HEAL_SELF.match(body.strip())
    if m:
        return {
            "template": "heal",
            "kind": m.group(2).lower(),
            "amount": int(m.group(1)),
        }
    m = PLACE_DOOM_ON_IT.match(body.strip())
    if m:
        return {"template": "place_doom_on_source", "amount": int(m.group(1))}
    if PLACE_DOOM_NEAREST_TO_NAMED.match(body.strip()):
        return {"template": "place_doom_nearest_to_source", "amount": 1}
    m = LOSE_ACTION.match(body.strip())
    if m:
        return {"template": "lose_action", "amount": int(m.group(1))}
    if LOSE_ALL_RESOURCES.match(body):
        return {"template": "lose_all_resources"}
    m = LOSE_RESOURCES.match(body)
    if m:
        return {"template": "lose_resources", "amount": int(m.group(1))}
    m = GAIN_RESOURCES.match(body)
    if m:
        return {"template": "gain_resources", "amount": int(m.group(1))}
    m = TAKE_HORROR.match(body)
    if m:
        return {
            "template": "take_horror",
            "amount": int(m.group(1)),
            "direct": bool(m.group(2)),
        }
    m = TAKE_DAMAGE.match(body)
    if m:
        return {
            "template": "take_damage",
            "amount": int(m.group(1)),
            "direct": bool(m.group(2)),
        }
    if ENTER_THREAT.match(body):
        return {"template": "enter_threat_area"}
    if LEAD_DRAW_FIRE.match(body):
        return {
            "template": "lead_draw_topmost_encounter_discard_copy",
            "definition_id": "12129",
        }
    return None


def compile_fast_segment(segment: dict[str, Any]) -> dict[str, Any] | None:
    """Compile ArkhamDB [fast] segment as Free triggered ability（免费触发能力）."""
    body = str(segment.get("body", "")).strip()
    if FAST_DURING_TURN_EXHAUST_MOVE.match(body):
        return {
            "segment_index": segment["index"],
            "register_as": "free",
            "ability_id": f"free:{segment['index']}",
            "ability_kind": "free",
            "window": "during_your_turn",
            "status": "full",
            "translation": "full_expand",
            "template": "seq",
            "steps": [
                {"template": "exhaust_source"},
                *compile_move_to_connecting_steps(),
            ],
        }
    if FAST_DURING_TURN_MOVE_INV_COUNT.match(body):
        # 条件：场上恰 1–2 调查员；Group limit 运行时后补。
        return {
            "segment_index": segment["index"],
            "register_as": "free",
            "ability_id": f"free:{segment['index']}",
            "ability_kind": "free",
            "window": "during_your_turn",
            "status": "partial",
            "translation": "full_expand",
            "condition": "investigators_in_game_1_or_2",
            "template": "seq",
            "steps": compile_move_to_connecting_steps(),
        }
    group_clues = compile_group_spend_clues_deal_damage(body)
    if group_clues is not None:
        return {
            "segment_index": segment["index"],
            "register_as": "free",
            "ability_id": f"free:{segment['index']}",
            "ability_kind": "free",
            "window": "during_your_turn",
            # 群体线索分配交互后补；先落地效果骨架。
            "status": "partial",
            **group_clues,
        }
    return None


def compile_action_segment(segment: dict[str, Any]) -> dict[str, Any] | None:
    """Compile [action] segment as Action ability（行动能力）."""
    body = str(segment.get("body", "")).strip()
    compiled = compile_effect_body(body)
    if compiled is None:
        return None
    # 弱点自弃常为 [action][action]；分段后 body 可能只剩 Discard …
    action_cost = 2 if compiled.get("template") == "discard_source" else 1
    if body.lower().startswith("[action]"):
        action_cost = 2
    action_types = compiled.pop("action_types", ["activate"])
    if not isinstance(action_types, list) or not action_types:
        action_types = ["activate"]
    status = "full"
    if compiled.get("template") in ("if_else", "seq", "choice_must", "choice_optional"):
        status = "partial"
    elif compiled.get("template") == "skill_test" and "parley" not in [
        str(t).lower() for t in action_types
    ]:
        status = "partial"
    elif "(limit" in body.lower():
        status = "partial"
    # 应展尽展的 Resign / Engage-from-connecting 视为 full。
    if compiled.get("translation") == "full_expand":
        status = "full"
    if compiled.get("template") == "choice_optional":
        body_tpl = ""
        body_entry = compiled.get("body", {})
        if isinstance(body_entry, dict):
            body_tpl = str(body_entry.get("template", ""))
        if body_tpl in ("take_horror", "take_damage"):
            status = "full"
    entry: dict[str, Any] = {
        "segment_index": segment["index"],
        "register_as": "action",
        "ability_id": f"action:{segment['index']}",
        "ability_kind": "action",
        "window": "during_your_turn",
        "action_cost": action_cost,
        "action_types": action_types,
        "status": status,
        **compiled,
    }
    return entry


def compile_segment(segment: dict[str, Any]) -> dict[str, Any] | None:
    kind = segment.get("kind", "")
    body = str(segment.get("body", ""))
    if kind == "revelation":
        compiled = compile_effect_body(body)
        if compiled is None and body.lower().startswith("take "):
            compiled = compile_effect_body(body.split(".")[0] + ".")
        if compiled is None:
            return None
        status = "full"
        if compiled.get("template") in (
            "if_else",
            "seq",
            "choice_must",
            "choice_optional",
            "skill_test",
        ):
            status = "partial"
        if compiled.get("template") == "choice_optional":
            body_entry = compiled.get("body", {})
            if isinstance(body_entry, dict) and body_entry.get("template") in (
                "take_horror",
                "take_damage",
            ):
                status = "full"
        elif plain_text(body) != _template_body_preview(compiled):
            status = "partial"
        entry: dict[str, Any] = {
            "segment_index": segment["index"],
            "register_as": "revelation",
            "ability_id": f"revelation:{segment['index']}",
            "status": status,
            **compiled,
        }
        if segment.get("if_kind"):
            entry["if_kind"] = segment["if_kind"]
        return entry
    if kind == "forced":
        effect = compile_effect_body(body)
        if effect is None:
            return None
        entry = {
            "segment_index": segment["index"],
            "register_as": "forced",
            "ability_id": f"forced:{segment['index']}",
            "ability_kind": "forced",
            "status": "effect_only",
            "trigger": segment.get("trigger", ""),
            **effect,
        }
        timing = match_trigger_phrase(str(segment.get("trigger", "")))
        if timing is not None:
            entry.update(timing)
            entry["status"] = "full"
        if segment.get("if_kind"):
            entry["if_kind"] = segment["if_kind"]
        return entry
    if kind == "fast":
        return compile_fast_segment(segment)
    if kind == "action":
        return compile_action_segment(segment)
    if kind == "reaction":
        return compile_reaction_segment(segment)
    return None


def compile_reaction_segment(segment: dict[str, Any]) -> dict[str, Any] | None:
    """Compile [reaction] as Reaction triggered ability（反应触发能力）."""
    body = str(segment.get("body", "")).strip()
    ## 费用在冒号前时（spend N charge: …）整段匹配，避免 split 丢费用。
    compiled = compile_reveal_additional_resolve(body)
    trigger = ""
    trigger_clean = ""
    has_exhaust = False
    if compiled is None:
        trigger, effect = split_forced_body(body)
        trigger_clean, has_exhaust = peel_exhaust_cost(trigger)
        compiled = compile_effect_body(effect if effect else body)
    else:
        trig_m = re.match(
            r"^(When you would reveal a chaos token)",
            body,
            re.I,
        )
        trigger = trig_m.group(1) if trig_m else "When you would reveal a chaos token"
        trigger_clean = trigger
    if compiled is None:
        return None
    if has_exhaust:
        compiled = _with_exhaust_cost(compiled)
    entry: dict[str, Any] = {
        "segment_index": segment["index"],
        "register_as": "reaction",
        "ability_id": f"reaction:{segment['index']}",
        "ability_kind": "reaction",
        "status": "effect_only",
        "trigger": trigger_clean if trigger_clean else trigger,
        **compiled,
    }
    timing = match_trigger_phrase(trigger_clean if trigger_clean else trigger)
    if timing is None and compiled.get("template") == "seq":
        ## 费用夹在 trigger 与冒号之间时，用规范短语再匹配一次。
        timing = match_trigger_phrase("When you would reveal a chaos token")
    if timing is not None:
        entry.update(timing)
        if entry.get("status") != "partial":
            entry["status"] = "full"
    if "(limit" in body.lower():
        entry["status"] = "partial"
    if segment.get("if_kind"):
        entry["if_kind"] = segment["if_kind"]
    return entry


def _preview_skill_or_seq(steps: list[Any]) -> str | None:
    """展开后的 pick_option + nest_skill_test 预览。"""
    if len(steps) < 2:
        return None
    pick = steps[0] if isinstance(steps[0], dict) else None
    test = steps[1] if isinstance(steps[1], dict) else None
    if pick is None or test is None:
        return None
    if pick.get("template") != "pick_option":
        return None
    if test.get("template") not in ("nest_skill_test", "skill_test"):
        return None
    options = pick.get("options", [])
    prompt = str(pick.get("prompt_id", ""))
    st7 = test.get("st7", {}) if isinstance(test.get("st7"), dict) else {}
    if (
        options == ["willpower", "intellect"]
        and test.get("difficulty_source") == "hand_count"
    ):
        on_fail = st7.get("on_fail", {}) if isinstance(st7.get("on_fail"), dict) else {}
        fail_steps = on_fail.get("steps", []) if isinstance(on_fail.get("steps"), list) else []
        dmg = 1
        discard_n = 1
        for step in fail_steps:
            if not isinstance(step, dict):
                continue
            if step.get("template") == "take_damage":
                dmg = int(step.get("amount", 1))
            if step.get("template") in ("discard_from_hand", "discard_card") and (
                step.get("from") in (None, "hand") or step.get("template") == "discard_from_hand"
            ):
                discard_n = int(step.get("amount", 1))
        card_word = "card" if discard_n == 1 else "cards"
        return (
            f"Test [willpower] or [intellect] (X), where X is the number of cards "
            f"in your hand. If you fail, take {dmg} damage and discard {discard_n} "
            f"{card_word} at random from your hand."
        )
    if prompt == "skill_test:willpower_or_agility" or options == ["willpower", "agility"]:
        diff = int(test.get("difficulty", 3))
        each = st7.get("on_fail_by_each", {}) if isinstance(st7.get("on_fail_by_each"), dict) else {}
        amount = int(each.get("amount", 1))
        return (
            f"Test [willpower] or [agility] ({diff}). "
            f"Take {amount} damage for each point you fail by."
        )
    if prompt == "skill_test:willpower_or_intellect" or options == ["willpower", "intellect"]:
        diff = int(test.get("difficulty", 0))
        return f"Test [willpower] or [intellect] ({diff})."
    return None


def _template_body_preview(compiled: dict[str, Any]) -> str:
    template = compiled.get("template", "")
    amount = compiled.get("amount", 0)
    direct = "direct " if compiled.get("direct") else ""
    if template == "take_horror":
        return f"Take {amount} {direct}horror.".replace("  ", " ")
    if template == "take_damage":
        return f"Take {amount} {direct}damage.".replace("  ", " ")
    if template == "lose_resources":
        return f"Lose {amount} resource."
    if template == "gain_resources":
        return f"Gain {amount} resource."
    if template == "lose_all_resources":
        return "Lose all of your resources."
    if template == "lose_action":
        return f"Lose {amount} action." if amount == 1 else f"Lose {amount} actions."
    if template == "heal":
        kind = compiled.get("kind", "damage")
        return f"Heal {amount} {kind}."
    if template == "place_doom_on_source":
        return f"Place {compiled.get('amount', 1)} doom on it."
    if template == "place_doom_nearest_to_source":
        return "Place 1 doom on the enemy with no doom on it nearest to …"
    if template == "enter_threat_area":
        return "Put … into play in your threat area."
    if template == "discard_source":
        return "Discard …"
    if template == "discard_from_hand" or (
        template == "discard_card" and compiled.get("from") == "hand"
    ):
        mode = str(compiled.get("mode", "random")).lower()
        n = int(compiled.get("amount", 1))
        card_word = "card" if n == 1 else "cards"
        if mode == "choose":
            return f"Choose and discard {n} {card_word} from your hand."
        return f"Discard {n} {card_word} at random from your hand."
    if template == "discard_card":
        return "Discard …"
    if template == "draw":
        n = int(compiled.get("amount", 1))
        return f"Draw {n} card." if n == 1 else f"Draw {n} cards."
    if template == "attach_nearest_without_same":
        return "Attach … to the nearest location without … attached."
    if template == "attach_controller_location":
        return "Attach … to your location."
    if template == "deal_damage":
        return f"Deal {amount} damage."
    if template in ("skill_test", "nest_skill_test"):
        return "Test …"
    if template == "lead_draw_topmost_encounter_discard_copy":
        return (
            "The lead investigator draws the topmost copy of Fire! "
            "in the encounter discard pile."
        )
    if template == "if_else":
        return "If you have no clues, … gains surge."
    if template == "seq":
        steps = compiled.get("steps", [])
        skill_or = _preview_skill_or_seq(steps if isinstance(steps, list) else [])
        if skill_or:
            return skill_or
        if steps:
            first = steps[0]
            if first.get("template") == "resolve_location":
                return (
                    "The nearest non-[[Elite]] enemy moves once toward your location. "                    "If it engages an investigator, it makes an immediate attack."
                )
            if first.get("template") == "lose_resources":
                return "Lose 1 resource. If you cannot, this enemy attacks you."
            if first.get("template") == "heal":
                return "Heal 1 damage and 1 horror."
            if (
                len(steps) >= 2
                and first.get("template") == "exhaust_source"
                and (
                    steps[1].get("template") == "nest_move_connecting"
                    or (
                        steps[1].get("template") == "pick_target"
                        and steps[1].get("filter") == "location_connecting"
                    )
                )
            ):
                return "During your turn, exhaust …: Move to a connecting location."
            if (
                len(steps) >= 2
                and first.get("template") == "pick_target"
                and first.get("filter") == "location_connecting"
                and steps[1].get("template") == "nest_move_to"
            ):
                return "Move to a connecting location."
        return "Place 1 doom on the nearest enemy…"
    if template == "choice_must":
        return "You must either (choose one)…"
    if template == "choice_optional":
        body_entry = compiled.get("body", {})
        if isinstance(body_entry, dict):
            inner = _template_body_preview(body_entry)
            if inner:
                return f"You may {inner[0].lower() + inner[1:]}" if inner else ""
        return "You may…"
    return ""


def compile_card_abilities(text: str) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    segments = segment_abilities(text)
    compiled: list[dict[str, Any]] = []
    for segment in segments:
        entry = compile_segment(segment)
        if entry is not None:
            compiled.append(entry)
    return segments, compiled


def summarize_compile(all_cards: dict[str, Any]) -> dict[str, Any]:
    segment_total = 0
    compiled_total = 0
    by_kind: dict[str, int] = {}
    by_template: dict[str, int] = {}
    for key, card in all_cards.items():
        if key.startswith("_") or not isinstance(card, dict):
            continue
        for seg in card.get("ability_segments", []):
            segment_total += 1
            by_kind[seg.get("kind", "unknown")] = by_kind.get(seg.get("kind", "unknown"), 0) + 1
        for comp in card.get("compiled_abilities", []):
            compiled_total += 1
            tpl = comp.get("template", "unknown")
            by_template[tpl] = by_template.get(tpl, 0) + 1
    return {
        "segment_total": segment_total,
        "compiled_total": compiled_total,
        "by_kind": by_kind,
        "by_template": by_template,
    }
