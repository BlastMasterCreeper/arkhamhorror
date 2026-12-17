class_name AbilityVal
extends RefCounted

## IR Val 子集求值（控制轴 / 地点 / 集合）。见 docs/design/21-selection-spec.md · fp-ability-ir-schema。
## `controller_of`：卡 → `controller_id`；调查员 id → 自身（基本行动无卡归因）。**≠** `owner_id`。

## 非玩家控制者哨兵（冒险 / 遭遇区划）。空串亦视为无玩家控制。
const CONTROLLER_ENCOUNTER := &"encounter"
const CONTROLLER_SCENARIO := &"scenario"


## 求值结果：标量 `StringName`、集合 `Array[StringName]`、或空 `&""` / `[]`。
static func eval(
	val: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary = {},
	source_card_id: StringName = &""
) -> Variant:
	if val == null:
		return &""
	if typeof(val) == TYPE_STRING or typeof(val) == TYPE_STRING_NAME:
		return _eval_ref_or_lit(str(val), game_ctx, controller_id, source_card_id)
	if typeof(val) != TYPE_DICTIONARY:
		return &""
	var d: Dictionary = val
	if d.has("lit"):
		return _eval_lit(d["lit"])
	if d.has("ref"):
		return _eval_ref_or_lit(str(d["ref"]), game_ctx, controller_id, source_card_id)
	if d.has("step"):
		var key := str(d["step"])
		if step_fields.has(key):
			return StringName(str(step_fields[key]))
		return &""
	if d.has("controller_of"):
		var of_id := _as_scalar_id(
			eval(d["controller_of"], game_ctx, controller_id, step_fields, source_card_id)
		)
		return controller_of(of_id, game_ctx)
	if d.has("location_of"):
		var of_id2 := _as_scalar_id(
			eval(d["location_of"], game_ctx, controller_id, step_fields, source_card_id)
		)
		return location_of(of_id2, game_ctx)
	if d.has("each_in"):
		return eval_set(d["each_in"], game_ctx, controller_id, step_fields, source_card_id)
	if d.has("investigators_at"):
		## 裸 SetSpec 亦可直接求值。
		return eval_set(d, game_ctx, controller_id, step_fields, source_card_id)
	if d.has("enemies_at"):
		return eval_set(d, game_ctx, controller_id, step_fields, source_card_id)
	return &""


## 卡 → 动态控制者；调查员 → 自身；未知 / 空 → `&""`。
static func controller_of(of_id: StringName, game_ctx: GameContext) -> StringName:
	if of_id == &"" or game_ctx == null or game_ctx.state == null:
		return &""
	var card := game_ctx.state.registry.get_card(of_id)
	if card != null:
		return card.controller_id
	if game_ctx.state.registry.get_investigator(of_id) != null:
		return of_id
	return &""


## id 是否为在册调查员（玩家控制者）。
static func is_player_controller(controller_id: StringName, game_ctx: GameContext) -> bool:
	if controller_id == &"" or game_ctx == null or game_ctx.state == null:
		return false
	if (
		controller_id == CONTROLLER_ENCOUNTER
		or controller_id == CONTROLLER_SCENARIO
	):
		return false
	return game_ctx.state.registry.get_investigator(controller_id) != null


## 卡是否由玩家控制（*controlled by a player* / Lita 反面）。
static func is_controlled_by_player(card_id: StringName, game_ctx: GameContext) -> bool:
	if card_id == &"" or game_ctx == null or game_ctx.state == null:
		return false
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null:
		return false
	return is_player_controller(card.controller_id, game_ctx)


static func location_of(of_id: StringName, game_ctx: GameContext) -> StringName:
	if of_id == &"" or game_ctx == null or game_ctx.state == null:
		return &""
	if game_ctx.state.registry.get_location(of_id) != null:
		return of_id
	var inv := game_ctx.state.registry.get_investigator(of_id)
	if inv != null:
		return inv.location_tag
	var enemy := game_ctx.state.registry.get_enemy(of_id)
	if enemy != null:
		return enemy.location_tag
	## 支援等：跟控制者地点（无独立地点字段）。
	var card := game_ctx.state.registry.get_card(of_id)
	if card != null and card.controller_id != &"":
		var cinv := game_ctx.state.registry.get_investigator(card.controller_id)
		if cinv != null:
			return cinv.location_tag
	return &""


## SetSpec 字典 → `Array[StringName]`。
static func eval_set(
	set_spec: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary = {},
	source_card_id: StringName = &""
) -> Array[StringName]:
	var out: Array[StringName] = []
	if set_spec == null or game_ctx == null or game_ctx.state == null:
		return out
	if typeof(set_spec) != TYPE_DICTIONARY:
		return out
	var d: Dictionary = set_spec
	if d.has("investigators_in_game") or str(set_spec) == "investigators_in_game":
		for inv_id in game_ctx.state.registry.all_investigator_ids():
			var inv := game_ctx.state.registry.get_investigator(inv_id)
			if inv != null and not inv.eliminated:
				out.append(inv_id)
		return out
	if d.has("investigators_at"):
		var loc := _as_scalar_id(
			eval(d["investigators_at"], game_ctx, controller_id, step_fields, source_card_id)
		)
		if loc == &"":
			return out
		for inv_id in game_ctx.state.registry.all_investigator_ids():
			var inv2 := game_ctx.state.registry.get_investigator(inv_id)
			if inv2 == null or inv2.eliminated:
				continue
			if inv2.location_tag == loc:
				out.append(inv_id)
		return out
	if d.has("enemies_at"):
		var eloc := _as_scalar_id(
			eval(d["enemies_at"], game_ctx, controller_id, step_fields, source_card_id)
		)
		if eloc == &"":
			return out
		for enemy_id in game_ctx.state.registry.all_enemy_ids():
			var enemy := game_ctx.state.registry.get_enemy(enemy_id)
			if enemy != null and enemy.location_tag == eloc:
				out.append(enemy_id)
		return out
	return out


## 标量或集合 → id 集（空标量 → 空集）。
static func as_id_set(resolved: Variant) -> Array[StringName]:
	var out: Array[StringName] = []
	if resolved == null:
		return out
	if resolved is Array:
		for item in resolved:
			var id := StringName(str(item))
			if id != &"":
				out.append(id)
		return out
	var one := StringName(str(resolved))
	if one != &"":
		out.append(one)
	return out


## 候选 `controller_id` 是否满足 `controlled_by` Val（标量=精确；集合=∈）。
static func controller_matches(
	card_controller_id: StringName,
	controlled_by: Variant,
	game_ctx: GameContext,
	ability_controller_id: StringName,
	step_fields: Dictionary = {},
	source_card_id: StringName = &""
) -> bool:
	if controlled_by == null:
		return true
	## 无玩家控制者 → 永不匹配「被调查员控制」谓词。
	if card_controller_id == &"":
		return false
	var resolved: Variant = eval(
		controlled_by, game_ctx, ability_controller_id, step_fields, source_card_id
	)
	var ids := as_id_set(resolved)
	return ids.has(card_controller_id)


static func _eval_lit(raw: Variant) -> StringName:
	if typeof(raw) == TYPE_DICTIONARY:
		var d: Dictionary = raw
		if d.has("str"):
			return StringName(str(d["str"]))
		if d.has("int"):
			return StringName(str(d["int"]))
	return StringName(str(raw))


static func _eval_ref_or_lit(
	token: String,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName
) -> StringName:
	match token:
		"controller":
			return controller_id
		"source":
			return source_card_id
		"performing", "active_investigator", "triggerer":
			if game_ctx != null and game_ctx.state != null:
				var lead := game_ctx.state.lead_investigator_id
				if token == "active_investigator" and lead != &"":
					return lead
			return controller_id
		_:
			if token.begins_with("memory:"):
				return &""
			return StringName(token)


static func _as_scalar_id(resolved: Variant) -> StringName:
	if resolved is Array:
		var arr: Array = resolved
		if arr.is_empty():
			return &""
		return StringName(str(arr[0]))
	if resolved == null:
		return &""
	return StringName(str(resolved))
