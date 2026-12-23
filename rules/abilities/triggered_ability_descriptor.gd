class_name TriggeredAbilityDescriptor
extends RefCounted

enum AbilityKind {
	FORCED,
	REACTION,
	FREE_TRIGGERED,
	ACTION,
	## Play asset/event (`PLAY_CARD`); FP Ability IR treats play as a kind symmetric with triggered.
	PLAY,
	## Constant：进场 / 玩家夺取控制时武装 effects（WHILE_IN_PLAY Register）；非时点 handler。
	CONSTANT,
	## 技能卡投入效果（ST.7 队列 COMMITTED；非 Forced handler）。
	SKILL,
}

var id: StringName = &""
var match_kind: StringName = &""
var phase: AhcEnums.SequencePhase = AhcEnums.SequencePhase.AFTER
## 时点用语：`would` | `when` | `if` | `at` | `after` | `the first time`。
var timing_word: StringName = &"after"
## 兼容旧字段；would 已是用语。
var rewrite_head: bool = false
## 装载拆出：the first time …
var first_time: bool = false
var first_time_each_turn: bool = false
## if / the first time 拆出的条件原文（翻译保留原词）。
var timing_condition_text: String = ""
var ability_kind: AbilityKind = AbilityKind.FORCED
var controller_id: StringName = &""
var source_id: StringName = &""
var definition_id: StringName = &""
var composition: CompositionNode = null
var resource_cost: int = 0
var action_cost: int = 0
## Uses 支付条目（见 InitiationIntent.token_costs）。
var token_costs: Array = []
var optional: bool = false
## COLLECT L3 情景（可空）；装入 SequenceHandler.collect_condition。
var collect_condition: Condition = null
## COLLECT L3 · AbilitySpec IR Cond（可空）；装入 SequenceHandler.ir_condition。
var ir_condition: Variant = null
## AbilitySpec IR `play_form`（`fast_timing` / `fast_window` / `play_action` / 空）。
var play_form: StringName = &""
## AbilitySpec IR `hook.flow_id`（审计 / 装载溯源）。
var hook_flow_id: StringName = &""
## Free：`during_your_turn` | `any_player_window`（空 = any）。
var window: StringName = &""
## 玩家窗意图池是否允许入池次数 n>1（16 §7.3.2）；默认否。
var pw_intent_batch: bool = false
var max_batch: int = 1
## 行动类型全集（可多选，如 Activate+Parley）；借机攻击按全集判断。
var action_types: Array = []
## 卡面显式覆盖借机（如「不引发借机攻击」）；null = 按 action_types 判定。
## Engage 类型本身会借机；仅卡面写明豁免时才覆盖为 false。
var provokes_aoo_override: Variant = null
## 受到伤/恐条件：`damage` | `horror` | `either`（空 = 默认 either）。
var affliction_filter: StringName = &""
## 「you take」：仅匹配调查员承伤帧。
var take_self: bool = false


func is_player_initiated() -> bool:
	return (
		ability_kind == AbilityKind.REACTION
		or ability_kind == AbilityKind.FREE_TRIGGERED
		or ability_kind == AbilityKind.ACTION
		or ability_kind == AbilityKind.PLAY
	)


func provokes_aoo() -> bool:
	if ability_kind != AbilityKind.ACTION:
		return false
	if provokes_aoo_override != null:
		return bool(provokes_aoo_override)
	var types := resolved_action_types()
	return AttackOfOpportunityResolver.provokes_for_types(types)


func resolved_action_types() -> Array:
	if not action_types.is_empty():
		return action_types.duplicate()
	if ability_kind == AbilityKind.ACTION:
		return [AhcEnums.ActionType.ACTIVATE]
	return []


func uses_timing_handler() -> bool:
	if ability_kind == AbilityKind.FORCED or ability_kind == AbilityKind.REACTION:
		return true
	## 有时点 Fast 打出：对称反应，挂 SequenceHandler（01522 Evidence!）。
	if ability_kind == AbilityKind.PLAY:
		return (
			play_form == &"fast_timing"
			or play_form == &"fast_window"
		)
	return false


static func forced(
	match_kind: StringName,
	phase: AhcEnums.SequencePhase,
	controller_id: StringName,
	composition: CompositionNode,
	source_id: StringName = &"",
	definition_id: StringName = &""
) -> TriggeredAbilityDescriptor:
	var desc := TriggeredAbilityDescriptor.new()
	desc.id = StringName("trig_%s_%d" % [match_kind, Time.get_ticks_msec()])
	desc.match_kind = match_kind
	desc.phase = phase
	desc.apply_listen_from_phase(phase)
	desc.ability_kind = AbilityKind.FORCED
	desc.controller_id = controller_id
	desc.composition = composition
	desc.source_id = source_id
	desc.definition_id = definition_id
	return desc


static func reaction(
	match_kind: StringName,
	phase: AhcEnums.SequencePhase,
	controller_id: StringName,
	composition: CompositionNode,
	source_id: StringName = &"",
	definition_id: StringName = &""
) -> TriggeredAbilityDescriptor:
	var desc := forced(
		match_kind, phase, controller_id, composition, source_id, definition_id
	)
	desc.ability_kind = AbilityKind.REACTION
	return desc


static func free_triggered(
	controller_id: StringName,
	composition: CompositionNode,
	window: StringName = &"any_player_window",
	source_id: StringName = &"",
	definition_id: StringName = &""
) -> TriggeredAbilityDescriptor:
	var desc := TriggeredAbilityDescriptor.new()
	desc.id = StringName("free_%d" % Time.get_ticks_msec())
	desc.ability_kind = AbilityKind.FREE_TRIGGERED
	desc.controller_id = controller_id
	desc.composition = composition
	desc.window = window
	desc.source_id = source_id
	desc.definition_id = definition_id
	return desc


static func from_registry_unit(
	unit: Dictionary,
	controller_id: StringName,
	card_id: StringName,
	definition_id: StringName,
	bind: AbilityBindContext
) -> TriggeredAbilityDescriptor:
	var builder: Callable = unit.get("builder", Callable())
	var composition: CompositionNode = null
	if builder.is_valid():
		composition = builder.call(bind)
	var desc := TriggeredAbilityDescriptor.new()
	desc.id = unit.get("ability_id", &"") as StringName
	desc.match_kind = unit.get("match_kind", &"") as StringName
	if unit.has("listen_raw"):
		desc.apply_hook_listen(unit.get("listen_raw"))
	elif unit.has("timing_word") and str(unit.get("timing_word", "")) != "":
		desc.apply_hook_listen(unit.get("timing_word"))
	else:
		desc.apply_hook_listen(unit.get("phase", AhcEnums.SequencePhase.AFTER))
	if unit.has("timing_word") and str(unit.get("timing_word", "")) != "":
		desc.apply_hook_listen(unit.get("timing_word"))
	desc.first_time = bool(unit.get("first_time", desc.first_time))
	desc.first_time_each_turn = bool(unit.get("first_time_each_turn", desc.first_time_each_turn))
	desc.controller_id = controller_id
	desc.source_id = card_id
	desc.definition_id = definition_id
	desc.composition = composition
	desc.resource_cost = int(unit.get("resource_cost", 0))
	desc.action_cost = int(unit.get("action_cost", 0))
	desc.optional = bool(unit.get("optional", false))
	desc.window = unit.get("window", &"") as StringName
	desc.ability_kind = _parse_kind(unit.get("ability_kind", &"forced"))
	desc.action_types = _parse_action_types(unit.get("action_types", []))
	if unit.has("provokes_aoo"):
		desc.provokes_aoo_override = bool(unit.get("provokes_aoo"))
	desc.affliction_filter = unit.get("affliction_filter", &"") as StringName
	desc.take_self = bool(unit.get("take_self", false))
	return desc


static func _parse_action_types(raw: Variant) -> Array:
	var out: Array = []
	if not raw is Array:
		return out
	for entry in raw:
		var parsed := action_type_from_raw(entry)
		if parsed >= 0:
			out.append(parsed)
	return out


static func action_type_from_raw(raw: Variant) -> int:
	if raw is int:
		return int(raw)
	match str(raw).to_lower():
		"draw":
			return AhcEnums.ActionType.DRAW
		"resource":
			return AhcEnums.ActionType.RESOURCE
		"activate":
			return AhcEnums.ActionType.ACTIVATE
		"play":
			return AhcEnums.ActionType.PLAY
		"move":
			return AhcEnums.ActionType.MOVE
		"investigate":
			return AhcEnums.ActionType.INVESTIGATE
		"engage":
			return AhcEnums.ActionType.ENGAGE
		"evade":
			return AhcEnums.ActionType.EVADE
		"fight":
			return AhcEnums.ActionType.FIGHT
		"parley":
			return AhcEnums.ActionType.PARLEY
		"resign":
			return AhcEnums.ActionType.RESIGN
		_:
			return -1


static func _parse_kind(raw: Variant) -> AbilityKind:
	var name := String(raw)
	match name:
		"reaction":
			return AbilityKind.REACTION
		"free", "fast":
			return AbilityKind.FREE_TRIGGERED
		"action":
			return AbilityKind.ACTION
		"play":
			return AbilityKind.PLAY
		"constant":
			return AbilityKind.CONSTANT
		"skill":
			return AbilityKind.SKILL
		_:
			return AbilityKind.FORCED


func apply_listen_from_phase(raw_phase: AhcEnums.SequencePhase) -> void:
	apply_hook_listen(raw_phase)


## IR hook：`slot` 只写可听位置；原用语在 `timing_word`。旧字面仍可装载。
func apply_hook(hook: Dictionary) -> void:
	var slot_raw: Variant = hook.get("slot", "after")
	var word_raw := str(hook.get("timing_word", "")).strip_edges()
	var slot_code := str(slot_raw).strip_edges()
	var slot_lower := slot_code.to_lower()
	if (
		slot_lower == "resolve"
		or slot_code.to_upper() == "RESOLVE"
		or slot_code == "结算"
	):
		apply_hook_listen("resolve")
		return
	if word_raw != "":
		apply_hook_listen(word_raw)
		return
	apply_hook_listen(slot_raw)


## IR / 注册表听点：按 15b 对照表折算原用语。
func apply_hook_listen(raw: Variant) -> void:
	rewrite_head = false
	first_time = false
	first_time_each_turn = false
	timing_condition_text = ""
	if raw is int:
		var stored := raw as AhcEnums.SequencePhase
		if stored == AhcEnums.SequencePhase.RESOLVE:
			phase = AhcEnums.SequencePhase.RESOLVE
			timing_word = &""
			return
		var split_i := TimingWordPriority.split_wording(stored)
		timing_word = split_i.get("word", &"") as StringName
		phase = TimingWordPriority.phase_for_word(timing_word)
		return
	var code := str(raw).strip_edges()
	var lower := code.to_lower()
	if lower == "resolve" or code.to_upper() == "RESOLVE" or code == "结算":
		phase = AhcEnums.SequencePhase.RESOLVE
		timing_word = &""
		return
	if lower == "simultaneous" or code == "同时":
		phase = AhcEnums.SequencePhase.WHEN
		timing_word = &"when"
		return
	if code == "后":
		phase = AhcEnums.SequencePhase.AFTER
		timing_word = &"after"
		return
	var split := TimingWordPriority.split_wording(code)
	timing_word = split.get("word", &"") as StringName
	first_time = bool(split.get("first_time", false))
	first_time_each_turn = bool(split.get("each_turn", false))
	timing_condition_text = str(split.get("condition_text", ""))
	if timing_word == &"":
		phase = AhcEnums.SequencePhase.AFTER
		timing_word = &"after"
		return
	phase = TimingWordPriority.phase_for_word(timing_word)


static func phase_from_raw(raw: Variant) -> AhcEnums.SequencePhase:
	var probe := TriggeredAbilityDescriptor.new()
	probe.apply_hook_listen(raw)
	return probe.phase
