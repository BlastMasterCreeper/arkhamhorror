class_name AbilityCond
extends RefCounted

## AbilitySpec IR Cond 子集求值（控制轴优先）。
## 「you defeat」= `eq[controller_of(step:cause_source), ref:controller]`。
## step 字段默认来自当前帧 / TC payload（含解析后的 `cause_source`）。


## 01522 / Logan 等固定形（便于测试与装载）。
static func you_defeat_eq() -> Dictionary:
	return {
		"eq": [
			{"controller_of": {"step": "cause_source"}},
			{"ref": "controller"},
		]
	}


static func matches(
	cond: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary = {},
	source_card_id: StringName = &""
) -> bool:
	if cond == null:
		return true
	if typeof(cond) != TYPE_DICTIONARY:
		return false
	var d: Dictionary = cond
	if d.has("always"):
		return true
	if d.has("eq"):
		var pair: Variant = d["eq"]
		if not (pair is Array) or (pair as Array).size() < 2:
			return false
		var arr: Array = pair
		var left: Variant = AbilityVal.eval(
			arr[0], game_ctx, controller_id, step_fields, source_card_id
		)
		var right: Variant = AbilityVal.eval(
			arr[1], game_ctx, controller_id, step_fields, source_card_id
		)
		return _vals_equal(left, right)
	if d.has("includes"):
		var inc: Variant = d["includes"]
		if not (inc is Array) or (inc as Array).size() < 2:
			return false
		var ia: Array = inc
		var set_v: Variant = AbilityVal.eval(
			ia[0], game_ctx, controller_id, step_fields, source_card_id
		)
		var elem: Variant = AbilityVal.eval(
			ia[1], game_ctx, controller_id, step_fields, source_card_id
		)
		var ids := AbilityVal.as_id_set(set_v)
		var eid := StringName(str(elem)) if elem != null else &""
		return eid != &"" and ids.has(eid)
	if d.has("all"):
		var all_raw: Variant = d["all"]
		if not (all_raw is Array):
			return false
		for c in all_raw:
			if not matches(c, game_ctx, controller_id, step_fields, source_card_id):
				return false
		return true
	if d.has("any"):
		var any_raw: Variant = d["any"]
		if not (any_raw is Array) or (any_raw as Array).is_empty():
			return false
		for c2 in any_raw:
			if matches(c2, game_ctx, controller_id, step_fields, source_card_id):
				return true
		return false
	if d.has("not"):
		return not matches(d["not"], game_ctx, controller_id, step_fields, source_card_id)
	if d.has("cmp"):
		return _eval_cmp(d["cmp"], game_ctx, controller_id, step_fields, source_card_id)
	## 未识别键：保守失败（避免静默放行）。
	return false


## COLLECT L3：用 app_ctx.payload 作 step 字段（击败帧含 `cause_source`）。
static func matches_app(
	cond: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	app_ctx: ApplicationContext,
	source_card_id: StringName = &""
) -> bool:
	var steps: Dictionary = {}
	if app_ctx != null:
		steps = app_ctx.payload.duplicate()
	return matches(cond, game_ctx, controller_id, steps, source_card_id)


static func _vals_equal(left: Variant, right: Variant) -> bool:
	## 集合：同元素集（顺序无关）；标量：StringName 相等且非空互比。
	if left is Array or right is Array:
		var a := AbilityVal.as_id_set(left)
		var b := AbilityVal.as_id_set(right)
		if a.size() != b.size():
			return false
		for id in a:
			if not b.has(id):
				return false
		return true
	var ls := StringName(str(left)) if left != null else &""
	var rs := StringName(str(right)) if right != null else &""
	return ls == rs


static func _eval_cmp(
	cmp: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary,
	source_card_id: StringName
) -> bool:
	if typeof(cmp) != TYPE_DICTIONARY:
		return false
	var d: Dictionary = cmp
	var left: Variant = AbilityVal.eval(
		d.get("left", null), game_ctx, controller_id, step_fields, source_card_id
	)
	var right: Variant = AbilityVal.eval(
		d.get("right", null), game_ctx, controller_id, step_fields, source_card_id
	)
	var op := str(d.get("op", "eq"))
	var li := int(str(left)) if str(left).is_valid_int() else 0
	var ri := int(str(right)) if str(right).is_valid_int() else 0
	match op:
		"eq":
			return _vals_equal(left, right)
		"le":
			return li <= ri
		"ge":
			return li >= ri
		"lt":
			return li < ri
		"gt":
			return li > ri
		_:
			return false
