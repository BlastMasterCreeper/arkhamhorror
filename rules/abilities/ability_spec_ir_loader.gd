class_name AbilitySpecIrLoader
extends RefCounted

## AbilitySpec IR → TriggeredAbilityDescriptor（控制轴优先切片）。
## 装载 hook / ir_condition / 效果叶（flow·ask）；足以绑定 01522 you-defeat 与 01526 controlled_by。


## IR `hook.flow_id` → SequenceHandler.match_kind（TC kind）。
const FLOW_TO_MATCH := {
	"seq.enemy.defeat": &"enemy_defeated",
	"seq.effect.defeat": &"defeat",
	"seq.enemy.attack": &"enemy_attack",
	"seq.effect.take_damage": &"damage",
	"seq.effect.take_horror": &"damage",
	"seq.effect.deal": &"damage",
	"seq.draw.investigator": &"draw_investigator",
	"seq.draw.encounter": &"draw_encounter",
	"seq.effect.move": &"move",
	"seq.skill_test.st_6_determine": &"skill_test_st6",
	"seq.ability.resolve": &"ability_resolve",
}


static func load_definition(
	definition_id: StringName,
	controller_id: StringName,
	card_id: StringName
) -> Array[TriggeredAbilityDescriptor]:
	var out: Array[TriggeredAbilityDescriptor] = []
	for raw in CardRegistry.ability_spec_ir(definition_id):
		if typeof(raw) != TYPE_DICTIONARY:
			continue
		var desc := from_spec(raw as Dictionary, controller_id, card_id, definition_id)
		if desc != null:
			out.append(desc)
	return out


static func from_spec(
	spec: Dictionary,
	controller_id: StringName,
	card_id: StringName,
	definition_id: StringName
) -> TriggeredAbilityDescriptor:
	if spec.is_empty():
		return null
	var bind := AbilityBindContext.new()
	bind.controller_id = controller_id
	bind.card_id = card_id
	var desc := TriggeredAbilityDescriptor.new()
	desc.id = StringName(str(spec.get("ability_id", "ir:0")))
	desc.definition_id = definition_id
	desc.source_id = card_id
	desc.controller_id = controller_id
	desc.ability_kind = TriggeredAbilityDescriptor._parse_kind(spec.get("ability_kind", "forced"))
	desc.play_form = StringName(str(spec.get("play_form", "")))
	var hook: Variant = spec.get("hook", {})
	if typeof(hook) == TYPE_DICTIONARY:
		var hd: Dictionary = hook
		var flow_id := str(hd.get("flow_id", ""))
		desc.hook_flow_id = StringName(flow_id)
		desc.match_kind = match_kind_for_flow(flow_id)
		desc.phase = TriggeredAbilityDescriptor.phase_from_raw(hd.get("slot", "AFTER"))
	var cond: Variant = spec.get("condition", null)
	if cond != null and not _is_always(cond):
		desc.ir_condition = cond
	var effects: Variant = spec.get("effects", [])
	if effects is Array:
		desc.composition = build_effects(effects as Array, bind)
	## 费用：最小展开（resource / spend_token）；空 costs 跳过。
	_apply_costs(spec.get("costs", []), desc)
	return desc


static func match_kind_for_flow(flow_id: String) -> StringName:
	if FLOW_TO_MATCH.has(flow_id):
		return FLOW_TO_MATCH[flow_id] as StringName
	## 默认：最后一段作 kind（seq.effect.foo → foo）。
	var parts := flow_id.split(".")
	if parts.is_empty():
		return &""
	return StringName(parts[parts.size() - 1])


static func build_effects(effects: Array, bind: AbilityBindContext) -> CompositionNode:
	var nodes: Array = []
	for raw in effects:
		if typeof(raw) != TYPE_DICTIONARY:
			continue
		var n := build_eff(raw as Dictionary, bind)
		if n != null:
			nodes.append(n)
	if nodes.is_empty():
		return CompositionNode.seq([])
	if nodes.size() == 1:
		return nodes[0] as CompositionNode
	return CompositionNode.seq(nodes)


static func build_eff(eff: Dictionary, bind: AbilityBindContext) -> CompositionNode:
	if eff.has("flow"):
		return build_flow(eff["flow"], bind)
	if eff.has("ask"):
		return build_ask(eff["ask"], bind)
	if eff.has("skill_test"):
		return build_flow(eff["skill_test"], bind)
	if eff.has("then"):
		## Grimoire Then：右结合两侧序 → Seq。
		return _build_then(eff["then"], bind)
	if eff.has("and"):
		## And：同时结算包装 → 现实现为 Seq（同帧顺序）。
		return _build_and(eff["and"], bind)
	if eff.has("if"):
		return _build_if(eff, bind)
	return null


static func _build_then(then_raw: Variant, bind: AbilityBindContext) -> CompositionNode:
	if then_raw is Array and (then_raw as Array).size() >= 2:
		var tarr: Array = then_raw
		var left := (
			build_eff(tarr[0] as Dictionary, bind)
			if typeof(tarr[0]) == TYPE_DICTIONARY
			else CompositionNode.seq([])
		)
		var right_raw: Variant = tarr[1]
		## 右结合：其余元素再包 then。
		var right: CompositionNode
		if tarr.size() > 2:
			right = _build_then(tarr.slice(1), bind)
		elif typeof(right_raw) == TYPE_DICTIONARY:
			right = build_eff(right_raw as Dictionary, bind)
		else:
			right = CompositionNode.seq([])
		return CompositionNode.seq([left, right])
	return null


static func _build_and(and_raw: Variant, bind: AbilityBindContext) -> CompositionNode:
	if not (and_raw is Array):
		return null
	var nodes: Array = []
	for item in and_raw as Array:
		if typeof(item) != TYPE_DICTIONARY:
			continue
		var n := build_eff(item as Dictionary, bind)
		if n != null:
			nodes.append(n)
	if nodes.is_empty():
		return CompositionNode.seq([])
	if nodes.size() == 1:
		return nodes[0] as CompositionNode
	return CompositionNode.seq(nodes)


static func _build_if(eff: Dictionary, bind: AbilityBindContext) -> CompositionNode:
	## 最小 If：仅展开 then/else 子树；条件保留在节点上供执行器（若支持）。
	var then_n: CompositionNode = null
	var else_n: CompositionNode = null
	if typeof(eff.get("then", null)) == TYPE_DICTIONARY:
		then_n = build_eff(eff["then"] as Dictionary, bind)
	elif typeof(eff.get("then", null)) == TYPE_ARRAY:
		then_n = build_effects(eff["then"] as Array, bind)
	if typeof(eff.get("else", null)) == TYPE_DICTIONARY:
		else_n = build_eff(eff["else"] as Dictionary, bind)
	elif typeof(eff.get("else", null)) == TYPE_ARRAY:
		else_n = build_effects(eff["else"] as Array, bind)
	if then_n == null:
		return else_n
	if else_n == null:
		return then_n
	## 无完整 If 原子时退化为 then（条件执行留给后续）。
	return then_n


static func _apply_costs(costs: Variant, desc: TriggeredAbilityDescriptor) -> void:
	if not (costs is Array):
		return
	for raw in costs as Array:
		if typeof(raw) != TYPE_DICTIONARY:
			continue
		var d: Dictionary = raw
		## PayBody 形：`{ "flow": { "flow_id": "seq.effect.spend_resources", "env": { "amount": N }}}`
		var flow: Variant = d.get("flow", d)
		if typeof(flow) != TYPE_DICTIONARY:
			continue
		var fd: Dictionary = flow
		var fid := str(fd.get("flow_id", ""))
		var env: Dictionary = {}
		if typeof(fd.get("env", null)) == TYPE_DICTIONARY:
			env = fd["env"] as Dictionary
		match fid:
			"seq.effect.spend_resources", "seq.effect.lose_resources":
				desc.resource_cost += int(env.get("amount", 1))
			"seq.effect.spend_action", "seq.effect.lose_action":
				desc.action_cost += int(env.get("amount", 1))
			_:
				pass


static func build_ask(ask: Variant, bind: AbilityBindContext) -> CompositionNode:
	if typeof(ask) != TYPE_DICTIONARY:
		return null
	var d: Dictionary = ask
	var bind_key := StringName(str(d.get("bind_key", "picked")))
	var ask_id := StringName(str(d.get("ask_id", "ask")))
	var filter := CandidateFilter.new()
	var cand: Variant = d.get("candidates", {})
	if typeof(cand) == TYPE_DICTIONARY:
		var cd: Dictionary = cand
		if cd.has("filter"):
			filter = CandidateFilter.from_variant(cd["filter"])
	var spec := SelectionSpec.pick_entity(filter, ask_id, bind_key)
	var select_n := CompositionNode.select_entities(bind.controller_id, spec, bind.card_id)
	var cont_n: CompositionNode = null
	if d.has("cont"):
		cont_n = build_eff(d["cont"] as Dictionary, bind) if typeof(d["cont"]) == TYPE_DICTIONARY else null
	if cont_n == null:
		return select_n
	return CompositionNode.seq([select_n, cont_n])


static func build_flow(flow: Variant, bind: AbilityBindContext) -> CompositionNode:
	if typeof(flow) != TYPE_DICTIONARY:
		return null
	var d: Dictionary = flow
	var flow_id := StringName(str(d.get("flow_id", "")))
	if flow_id == &"":
		return null
	var env: Dictionary = {}
	if typeof(d.get("env", null)) == TYPE_DICTIONARY:
		env = (d["env"] as Dictionary).duplicate(true)
	match str(flow_id):
		"seq.effect.discover_clue":
			var amount := int(env.get("amount", 1))
			var loc := _env_location_spec(env.get("location", null), bind)
			return CompositionNode.nest_discover_clue(
				bind.controller_id, loc, amount, bind.card_id
			)
		"seq.effect.gain_resource":
			return CompositionNode.nest_gain_resource(
				bind.controller_id, int(env.get("amount", 1))
			)
		"seq.effect.take_control":
			return _nest_ir_flow(flow_id, bind, env)
		"seq.effect.place_token":
			return _nest_ir_flow(flow_id, bind, env)
		_:
			return _nest_ir_flow(flow_id, bind, env)


static func _nest_ir_flow(
	flow_id: StringName, bind: AbilityBindContext, env: Dictionary
) -> CompositionNode:
	var n := CompositionNode.nest_ir_flow(flow_id, bind.controller_id, env, bind.card_id)
	## 常见指称：memory:picked_* → memory_key；amount → marker_delta。
	if env.has("amount"):
		n.marker_delta = int(env.get("amount", 1))
	var target: Variant = env.get("target", env.get("card", null))
	if typeof(target) == TYPE_STRING or typeof(target) == TYPE_STRING_NAME:
		var ts := str(target)
		if ts.begins_with("memory:"):
			n.memory_key = StringName(ts.substr(7))
	elif typeof(target) == TYPE_DICTIONARY and (target as Dictionary).has("memory"):
		n.memory_key = StringName(str((target as Dictionary).get("memory")))
	if env.has("token"):
		n.use_type = StringName(str(env.get("token")))
	return n


static func _env_location_spec(raw: Variant, bind: AbilityBindContext) -> StringName:
	if raw == null:
		return &"controller_location"
	if typeof(raw) == TYPE_STRING or typeof(raw) == TYPE_STRING_NAME:
		return StringName(str(raw))
	if typeof(raw) == TYPE_DICTIONARY:
		var d: Dictionary = raw
		if d.has("location_of"):
			## 运行时由 discover 解析；此处占位 controller_location。
			return &"controller_location"
		if d.has("lit"):
			return StringName(str(d["lit"]))
	return &"controller_location"


static func _is_always(cond: Variant) -> bool:
	if typeof(cond) != TYPE_DICTIONARY:
		return false
	return (cond as Dictionary).has("always")
