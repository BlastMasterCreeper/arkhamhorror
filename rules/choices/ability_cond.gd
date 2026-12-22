class_name AbilityCond
extends RefCounted

## AbilitySpec IR Cond 子集求值（控制轴优先）。
## 「you defeat」= `eq[controller_of(step:cause_source), ref:controller]`。
## step 字段默认来自当前帧 / TC payload（含解析后的 `cause_source`）。
## 检定糖：`success` / `performing_is` / `test_kind` / `fail_by_at_least`（Flat 或多键）。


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
	## Flat 多键糖 → All of tagged。
	if _is_flat_sugar(d):
		return matches(_normalize_flat(d), game_ctx, controller_id, step_fields, source_card_id)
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
		## includes 亦支持集合左值含字面（traits 等尚未 proj 时：左为 Array）。
		if eid == &"" and elem != null:
			eid = StringName(str(elem))
		if eid != &"" and ids.has(eid):
			return true
		## 左值若已是 Array[String]（如 traits），直接含元素。
		if set_v is Array:
			for item in set_v:
				if str(item) == str(elem):
					return true
		return false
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
	if d.has("created_eq"):
		return _eval_created_eq(d["created_eq"], game_ctx, step_fields)
	if d.has("success"):
		return _eval_success(bool(d["success"]), step_fields)
	if d.has("test_kind"):
		return _eval_test_kind(str(d["test_kind"]), step_fields)
	if d.has("fail_by_at_least"):
		return _fail_by(step_fields) >= int(d["fail_by_at_least"])
	if d.has("succeed_by_at_least"):
		return _succeed_by(step_fields) >= int(d["succeed_by_at_least"])
	if d.has("performing_is"):
		return _eval_performing_is(
			d["performing_is"], game_ctx, controller_id, step_fields, source_card_id
		)
	## *controlled by a player*（Lita / Parlor 反面闸）。
	if d.has("controlled_by_player"):
		var of_raw: Variant = d["controlled_by_player"]
		var card_id := source_card_id
		if of_raw != null and typeof(of_raw) != TYPE_BOOL:
			card_id = AbilityVal._as_scalar_id(
				AbilityVal.eval(of_raw, game_ctx, controller_id, step_fields, source_card_id)
			)
		elif typeof(of_raw) == TYPE_BOOL and not bool(of_raw):
			## `{"controlled_by_player": false}` → 非玩家控制。
			return not AbilityVal.is_controlled_by_player(source_card_id, game_ctx)
		return AbilityVal.is_controlled_by_player(card_id, game_ctx)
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


static func _is_flat_sugar(d: Dictionary) -> bool:
	if d.is_empty():
		return false
	var flat_keys := {
		"success": true,
		"test_kind": true,
		"fail_by_at_least": true,
		"succeed_by_at_least": true,
		"performing_is": true,
	}
	var n := 0
	for k in d.keys():
		if not flat_keys.has(str(k)):
			return false
		n += 1
	## 单键 tagged 由各分支直接处理；多键才展成 All。
	return n >= 2


static func _normalize_flat(d: Dictionary) -> Dictionary:
	var atoms: Array = []
	if d.has("success"):
		atoms.append({"success": d["success"]})
	if d.has("test_kind"):
		atoms.append({"test_kind": d["test_kind"]})
	if d.has("fail_by_at_least"):
		atoms.append({"fail_by_at_least": d["fail_by_at_least"]})
	if d.has("succeed_by_at_least"):
		atoms.append({"succeed_by_at_least": d["succeed_by_at_least"]})
	if d.has("performing_is"):
		atoms.append({"performing_is": d["performing_is"]})
	if atoms.size() == 1:
		return atoms[0]
	return {"all": atoms}


static func _eval_success(want: bool, step_fields: Dictionary) -> bool:
	if step_fields.has("success"):
		return bool(step_fields["success"]) == want
	## 兼容 fail_by：成功时 fail_by=0 且 succeed 标记。
	if step_fields.has("failed"):
		return (not bool(step_fields["failed"])) == want
	if step_fields.has("fail_by"):
		var fb := int(step_fields["fail_by"])
		var is_success := fb <= 0 and bool(step_fields.get("determined_success", fb == 0))
		if step_fields.has("determined_success"):
			is_success = bool(step_fields["determined_success"])
		elif step_fields.has("is_success"):
			is_success = bool(step_fields["is_success"])
		else:
			## 无显式成败时：fail_by>0 → 失败；否则不武断。
			if fb > 0:
				is_success = false
			elif step_fields.has("succeed_by"):
				is_success = int(step_fields["succeed_by"]) >= 0
			else:
				return false
		return is_success == want
	return false


static func _eval_test_kind(want: String, step_fields: Dictionary) -> bool:
	if want == "":
		return false
	var got := str(step_fields.get("test_kind", step_fields.get("skill_test_kind", "")))
	return got == want


static func _fail_by(step_fields: Dictionary) -> int:
	return int(step_fields.get("fail_by", 0))


static func _succeed_by(step_fields: Dictionary) -> int:
	return int(step_fields.get("succeed_by", 0))


static func _eval_performing_is(
	raw: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary,
	source_card_id: StringName
) -> bool:
	var want: StringName = &""
	if typeof(raw) == TYPE_STRING or typeof(raw) == TYPE_STRING_NAME:
		want = AbilityVal._eval_ref_or_lit(
			str(raw), game_ctx, controller_id, source_card_id, step_fields
		)
	elif typeof(raw) == TYPE_DICTIONARY:
		want = AbilityVal._as_scalar_id(
			AbilityVal.eval(raw, game_ctx, controller_id, step_fields, source_card_id)
		)
	else:
		return false
	var performing := StringName(
		str(
			step_fields.get(
				"performing",
				step_fields.get("performing_investigator", step_fields.get("actor", &""))
			)
		)
	)
	if performing == &"":
		performing = controller_id
	return performing == want and want != &""


static func _eval_created_eq(
	raw: Variant, game_ctx: GameContext, step_fields: Dictionary
) -> bool:
	if typeof(raw) != TYPE_DICTIONARY:
		return false
	var d: Dictionary = raw
	var n := int(d.get("n", 0))
	var step := str(d.get("step", "prev"))
	var got := 0
	match step:
		"self_step":
			got = int(step_fields.get("created", step_fields.get("created_count", 0)))
			if typeof(step_fields.get("created", null)) == TYPE_BOOL:
				got = 1 if bool(step_fields["created"]) else 0
		"prev", _:
			if step_fields.has("prev_created"):
				var pv: Variant = step_fields["prev_created"]
				got = 1 if (typeof(pv) == TYPE_BOOL and bool(pv)) else int(pv)
			elif step_fields.has("last_step_created"):
				var lv: Variant = step_fields["last_step_created"]
				got = 1 if (typeof(lv) == TYPE_BOOL and bool(lv)) else int(lv)
			elif game_ctx != null and game_ctx.composition != null:
				if game_ctx.composition.has_method("last_step_created"):
					got = 1 if game_ctx.composition.last_step_created() else 0
	return got == n


static func _vals_equal(left: Variant, right: Variant) -> bool:
	## 集合：同元素集（顺序无关）；标量：StringName 相等且非空互比。
	## zone_of 特判：`in_play` / `out_of_play` ↔ place 名。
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
	if ls == rs:
		return true
	if rs == AbilityVal.PLACE_IN_PLAY:
		return AbilityVal.place_is_in_play(ls)
	if rs == AbilityVal.PLACE_OUT_OF_PLAY:
		return ls != &"" and not AbilityVal.place_is_in_play(ls)
	if ls == AbilityVal.PLACE_IN_PLAY:
		return AbilityVal.place_is_in_play(rs)
	if ls == AbilityVal.PLACE_OUT_OF_PLAY:
		return rs != &"" and not AbilityVal.place_is_in_play(rs)
	return false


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
