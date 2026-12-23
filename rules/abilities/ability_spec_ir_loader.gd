class_name AbilitySpecIrLoader
extends RefCounted

## AbilitySpec IR → TriggeredAbilityDescriptor（控制轴优先切片）。
## 装载 hook / ir_condition / 效果叶（flow·ask）；足以绑定 01522 you-defeat 与 01526 controlled_by。


## IR `hook.flow_id` → SequenceHandler.match_kind（TC kind）。
const FLOW_TO_MATCH := {
	"seq.enemy.defeat": &"enemy_defeated",
	"seq.effect.defeat": &"defeat",
	"seq.enemy.attack": &"enemy_attack",
	"seq.effect.deal": &"damage",
	"seq.draw.investigator": &"draw_investigator",
	"seq.draw.encounter": &"draw_encounter",
	"seq.enter_hand": &"enter_hand",
	"seq.effect.move": &"move",
	"seq.skill_test.st_6_determine": &"skill_test_st6",
	"seq.skill_test.st_7_apply": &"skill_test_st7",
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
	## action_type / action_types（Parley 等）。
	if spec.has("action_type"):
		var at := TriggeredAbilityDescriptor.action_type_from_raw(spec.get("action_type"))
		if at >= 0:
			desc.action_types = [at]
	elif spec.has("action_types"):
		desc.action_types = TriggeredAbilityDescriptor._parse_action_types(spec.get("action_types"))
	## ACTION 默认耗 1 行动（印刷 [action]；非 costs）。
	if desc.ability_kind == TriggeredAbilityDescriptor.AbilityKind.ACTION and desc.action_cost <= 0:
		desc.action_cost = 1
	var hook: Variant = spec.get("hook", {})
	if typeof(hook) == TYPE_DICTIONARY:
		var hd: Dictionary = hook
		var flow_id := str(hd.get("flow_id", ""))
		if _is_retired_deal_flow(flow_id):
			push_error("AbilitySpec IR hook must use seq.effect.deal, not %s" % flow_id)
			return null
		if flow_id == "seq.encounter.revelation":
			push_error("AbilitySpec IR hook.flow_id seq.encounter.revelation is retired; revelation uses seq.enter_hand")
			return null
		if str(spec.get("ability_kind", "")) == "revelation" and flow_id != "seq.enter_hand":
			push_error("AbilitySpec IR revelation hook must use seq.enter_hand, not %s" % flow_id)
			return null
		desc.hook_flow_id = StringName(flow_id)
		desc.match_kind = match_kind_for_flow(flow_id)
		desc.apply_hook(hd)
	var cond: Variant = spec.get("condition", null)
	if cond != null and not _is_always(cond):
		desc.ir_condition = cond
	var effects: Variant = spec.get("effects", [])
	if effects is Array:
		desc.composition = build_effects(effects as Array, bind)
	## 费用：最小展开（resource / spend_token）；空 costs 跳过。
	_apply_costs(spec.get("costs", []), desc)
	return desc


static func _is_retired_deal_flow(flow_id: String) -> bool:
	return (
		flow_id == "seq.effect.take_damage"
		or flow_id == "seq.effect.take_horror"
		or flow_id == "seq.effect.deal.assignable"
	)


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
	if eff.has("then"):
		## Grimoire Then：右结合两侧序 → Seq。
		return _build_then(eff["then"], bind)
	if eff.has("and"):
		## And：同时结算包装 → 现实现为 Seq（同帧顺序）。
		return _build_and(eff["and"], bind)
	if eff.has("if"):
		## 形：`{ "if": { "pred", "then", "else" } }`
		var inner: Variant = eff["if"]
		if typeof(inner) == TYPE_DICTIONARY:
			return _build_if(inner as Dictionary, bind)
		return null
	if eff.has("seq"):
		var seq_raw: Variant = eff["seq"]
		if seq_raw is Array:
			return build_effects(seq_raw as Array, bind)
		return null
	if eff.has("repeat"):
		return _build_repeat(eff["repeat"], bind)
	if eff.has("pass") or eff.has("empty"):
		return CompositionNode.seq([])
	return null


static func _build_repeat(raw: Variant, bind: AbilityBindContext) -> CompositionNode:
	## `{ "repeat": { "times": { "step": "fail_by" } | lit, "body": [Eff…] } }`
	if typeof(raw) != TYPE_DICTIONARY:
		return null
	var d: Dictionary = raw
	var body: CompositionNode = null
	var body_raw: Variant = d.get("body", null)
	if body_raw is Array:
		body = build_effects(body_raw as Array, bind)
	elif typeof(body_raw) == TYPE_DICTIONARY:
		body = build_eff(body_raw as Dictionary, bind)
	var times: Variant = d.get("times", null)
	if typeof(times) == TYPE_DICTIONARY and str((times as Dictionary).get("step", "")) == "fail_by":
		return CompositionNode.repeat_fail_by(body)
	var n := CompositionNode.repeat_fail_by(body)
	n.repeat_count_source = &""
	if typeof(times) == TYPE_INT or typeof(times) == TYPE_FLOAT:
		n.repeat_count_fixed = maxi(int(times), 0)
	elif typeof(times) == TYPE_DICTIONARY and (times as Dictionary).has("lit"):
		n.repeat_count_fixed = maxi(int((times as Dictionary).get("lit", 0)), 0)
	return n


static func _build_then(then_raw: Variant, bind: AbilityBindContext) -> CompositionNode:
	## 规范形：`{ "before": Eff|group, "then": Eff|group }`。CREATED≥1 才跑后侧。
	if typeof(then_raw) == TYPE_DICTIONARY:
		var td: Dictionary = then_raw
		if td.has("before") and td.has("then"):
			var before_n := _build_then_side(td["before"], bind)
			var then_n := _build_then_side(td["then"], bind)
			return CompositionNode.then_gate(before_n, then_n)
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
		return CompositionNode.then_gate(left, right)
	return null


static func _build_then_side(raw: Variant, bind: AbilityBindContext) -> CompositionNode:
	if raw is Array:
		return build_effects(raw as Array, bind)
	if typeof(raw) == TYPE_DICTIONARY:
		var d: Dictionary = raw
		if d.has("group") and d["group"] is Array:
			return build_effects(d["group"] as Array, bind)
		return build_eff(d, bind)
	return CompositionNode.seq([])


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


static func _build_if(inner: Dictionary, bind: AbilityBindContext) -> CompositionNode:
	## IR If 体：`{ "pred": Cond, "then": Eff, "else": Eff }`
	var cond: Variant = inner.get("pred", inner.get("condition", null))
	var then_n: CompositionNode = null
	var else_n: CompositionNode = null
	if typeof(inner.get("then", null)) == TYPE_DICTIONARY:
		then_n = build_eff(inner["then"] as Dictionary, bind)
	elif typeof(inner.get("then", null)) == TYPE_ARRAY:
		then_n = build_effects(inner["then"] as Array, bind)
	if typeof(inner.get("else", null)) == TYPE_DICTIONARY:
		else_n = build_eff(inner["else"] as Dictionary, bind)
	elif typeof(inner.get("else", null)) == TYPE_ARRAY:
		else_n = build_effects(inner["else"] as Array, bind)
	if cond == null:
		if then_n != null:
			return then_n
		return else_n
	return CompositionNode.if_ir(cond, then_n, else_n, bind.controller_id, bind.card_id)


static func _skill_test_insert_body(st: Dictionary, at: String) -> Variant:
	var inserts: Variant = st.get("inserts", [])
	if typeof(inserts) != TYPE_ARRAY:
		return null
	for raw in inserts as Array:
		if typeof(raw) != TYPE_DICTIONARY:
			continue
		var ins: Dictionary = raw
		if str(ins.get("at", "")) == at:
			return ins.get("body", null)
	return null


static func build_skill_test(st: Variant, bind: AbilityBindContext) -> CompositionNode:
	## `{ "flow": { "flow_id": "seq.skill_test", "env", "inserts"? } }`
	## `skill` 等检定参数只在 `env` 里；inserts.at 是发起方正文的拼装点，不是响应窗 hook。
	if typeof(st) != TYPE_DICTIONARY:
		return null
	var d: Dictionary = st
	var env: Dictionary = {}
	if typeof(d.get("env", null)) == TYPE_DICTIONARY:
		env = (d["env"] as Dictionary).duplicate(true)
	var skill := _parse_skill(env.get("skill", "willpower"))
	var difficulty := int(env.get("difficulty", 0))
	var difficulty_bind := StringName(str(env.get("difficulty_bind", "")))
	var plan := SkillTestSt7Plan.new()
	## in_st_7_batch：ST.7 批次；成败是体内 `if success`。
	plan.apply = _build_st7_body(_skill_test_insert_body(d, "in_st_7_batch"), bind)
	## before_st_8：ST.7 与反击/警戒之后、ST.8 之前。
	plan.after = _build_st7_body(_skill_test_insert_body(d, "before_st_8"), bind)
	## after_st_1_frame：ST.1 帧已存在、ST.2 投入之前。开检定后就要生效的 Fold 挂这里。
	var begin_n := _build_st7_body(_skill_test_insert_body(d, "after_st_1_frame"), bind)
	## after_st_6_after_window：ST.6 已锁定，且 ST.6 AFTER 窗已关闭。
	var determine_n := _build_st7_body(_skill_test_insert_body(d, "after_st_6_after_window"), bind)
	var test_n := CompositionNode.nest_skill_test(
		bind.controller_id,
		skill,
		difficulty,
		bind.card_id,
		plan if not plan.is_empty() else null,
		difficulty_bind,
		&"",
		[],
		begin_n,
		determine_n
	)
	## 透传 test_kind / enemy / location 至 nest params（经 nest_env）。
	test_n.nest_env = env.duplicate(true)
	if env.has("test_kind"):
		test_n.nest_env["test_kind"] = env["test_kind"]
	## enemy / location memory 指称。
	_stamp_skill_test_target(test_n, env)
	return test_n


static func _build_st7_body(raw: Variant, bind: AbilityBindContext) -> CompositionNode:
	if raw == null:
		return null
	if raw is Array:
		return build_effects(raw as Array, bind)
	if typeof(raw) == TYPE_DICTIONARY:
		return build_eff(raw as Dictionary, bind)
	return null


static func _stamp_skill_test_target(node: CompositionNode, env: Dictionary) -> void:
	var enemy: Variant = env.get("enemy", null)
	if typeof(enemy) == TYPE_STRING or typeof(enemy) == TYPE_STRING_NAME:
		var es := str(enemy)
		if es.begins_with("memory:"):
			node.memory_key = StringName(es.substr(7))
			node.nest_env["target_enemy_memory"] = node.memory_key
		elif es != "":
			node.nest_env["target_enemy_id"] = StringName(es)
	var loc: Variant = env.get("location", null)
	if typeof(loc) == TYPE_STRING or typeof(loc) == TYPE_STRING_NAME:
		var ls := str(loc)
		if ls.begins_with("memory:"):
			node.nest_env["location_memory"] = StringName(ls.substr(7))
		elif ls != "":
			node.nest_env["location_id"] = StringName(ls)
	elif typeof(loc) == TYPE_DICTIONARY:
		## `location_of` 等 Val：nest 时再求值到 location_id。
		node.nest_env["location"] = (loc as Dictionary).duplicate(true)


static func _parse_skill(raw: Variant) -> AhcEnums.SkillType:
	var s := str(raw).to_lower()
	match s:
		"intellect":
			return AhcEnums.SkillType.INTELLECT
		"combat":
			return AhcEnums.SkillType.COMBAT
		"agility":
			return AhcEnums.SkillType.AGILITY
		_:
			return AhcEnums.SkillType.WILLPOWER


static func _apply_costs(costs: Variant, desc: TriggeredAbilityDescriptor) -> void:
	if not (costs is Array):
		return
	for raw in costs as Array:
		if typeof(raw) != TYPE_DICTIONARY:
			continue
		var d: Dictionary = raw
		## 扁平糖 `{ "spend_token": { "token", "amount" } }`
		if d.has("spend_token") and typeof(d["spend_token"]) == TYPE_DICTIONARY:
			var st: Dictionary = d["spend_token"]
			desc.token_costs.append({
				"token": StringName(str(st.get("token", "charges"))),
				"amount": int(st.get("amount", 1)),
				"card_id": desc.source_id,
			})
			continue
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
			"seq.effect.spend_token":
				desc.token_costs.append({
					"token": StringName(str(env.get("token", env.get("use_type", "charges")))),
					"amount": int(env.get("amount", 1)),
					"card_id": desc.source_id,
				})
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
		if cd.has("any_of") and cd["any_of"] is Array:
			for item in cd["any_of"] as Array:
				filter.any_of.append(CandidateFilter.from_variant(item))
			if not filter.any_of.is_empty():
				filter.entity = filter.any_of[0].entity
		elif cd.has("filter"):
			filter = CandidateFilter.from_variant(cd["filter"])
	var ask_kind := str(d.get("kind", "pick_entity"))
	var spec: SelectionSpec
	if ask_kind == "assign_amount":
		spec = SelectionSpec.assign_amount(
			filter, ask_id, bind_key, int(d.get("max_total", -1))
		)
	else:
		spec = SelectionSpec.pick_entity(filter, ask_id, bind_key)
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
	if _is_retired_deal_flow(str(flow_id)):
		push_error("AbilitySpec IR must use seq.effect.deal, not %s" % flow_id)
		return null
	## 检定是命名流程 `seq.skill_test`，不是与 flow 平级的构造。
	if flow_id == &"seq.skill_test":
		return build_skill_test(d, bind)
	var env: Dictionary = {}
	if typeof(d.get("env", null)) == TYPE_DICTIONARY:
		env = (d["env"] as Dictionary).duplicate(true)
	match str(flow_id):
		"seq.effect.discover_clue":
			## 多地份额 / 运行时地点 Val / 非 controller 调查员：走 nest_ir。
			## `location_of` 仍走既有 nest_discover_clue（01522 等）。
			if (
				env.has("amount_plan")
				or env.has("legs")
				or _discover_location_needs_ir(env.get("location", null))
				or str(env.get("investigator", "controller")) != "controller"
			):
				return _nest_ir_flow(flow_id, bind, env)
			var amount := int(env.get("amount", 1))
			var loc := _env_location_spec(env.get("location", null), bind)
			return CompositionNode.nest_discover_clue(
				bind.controller_id, loc, amount, bind.card_id
			)
		"seq.effect.gain_resource":
			if env.has("amount_plan") or env.has("amount"):
				return _nest_ir_flow(flow_id, bind, env)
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


static func _discover_location_needs_ir(raw: Variant) -> bool:
	## nest_discover_clue 只收静态地点规格；`location_of` / `lit` 已有占位解析。
	if typeof(raw) != TYPE_DICTIONARY:
		return false
	var d: Dictionary = raw
	return not (d.has("location_of") or d.has("lit"))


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
