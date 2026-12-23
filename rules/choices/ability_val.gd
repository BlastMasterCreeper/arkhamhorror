class_name AbilityVal
extends RefCounted

## IR Val 子集求值（控制轴 / 地点 / 集合）。见 docs/design/21-selection-spec.md · fp-ability-ir-schema。
## `controller_of`：卡 → `controller_id`；调查员 id → 自身（基本行动无卡归因）。**≠** `owner_id`。

## 非玩家控制者哨兵（冒险 / 遭遇区划）。空串亦视为无玩家控制。
const CONTROLLER_ENCOUNTER := &"encounter"
const CONTROLLER_SCENARIO := &"scenario"

## 粗粒度在场类（对齐 Rust `place_is_in_play`）。
const PLACE_IN_PLAY := &"in_play"
const PLACE_OUT_OF_PLAY := &"out_of_play"


## 求值结果：标量 `StringName`、集合 `Array[StringName]`、或空 `&""` / `[]`。
static func eval(
	val: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary = {},
	source_card_id: StringName = &"",
	implied_entity: StringName = &""
) -> Variant:
	if val == null:
		return &""
	if typeof(val) == TYPE_STRING or typeof(val) == TYPE_STRING_NAME:
		return _eval_ref_or_lit(str(val), game_ctx, controller_id, source_card_id, step_fields)
	if typeof(val) != TYPE_DICTIONARY:
		return &""
	var d: Dictionary = val
	if d.has("lit"):
		return _eval_lit(d["lit"])
	if d.has("ref"):
		return _eval_ref_or_lit(str(d["ref"]), game_ctx, controller_id, source_card_id, step_fields)
	if d.has("step"):
		var key := str(d["step"])
		if key == "causing_flow":
			return _eval_causing_flow(game_ctx, step_fields)
		if step_fields.has(key):
			return _preserve_step_value(step_fields[key])
		return &""
	if d.has("causing"):
		return _eval_causing(d["causing"], game_ctx, controller_id, step_fields, source_card_id)
	if d.has("memory"):
		return _eval_memory(str(d["memory"]), game_ctx, controller_id)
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
	if d.has("zone_of"):
		var of_id3 := _as_scalar_id(
			eval(d["zone_of"], game_ctx, controller_id, step_fields, source_card_id)
		)
		return zone_of(of_id3, game_ctx)
	if d.has("threat_area_of"):
		var of_id4 := _as_scalar_id(
			eval(d["threat_area_of"], game_ctx, controller_id, step_fields, source_card_id)
		)
		return threat_area_of(of_id4, game_ctx)
	if d.has("proj"):
		return _eval_proj(d["proj"], game_ctx, controller_id, step_fields, source_card_id)
	if d.has("char"):
		return _eval_char(d["char"], game_ctx, controller_id, step_fields, source_card_id)
	if d.has("count"):
		return _eval_count(d["count"], game_ctx, controller_id, step_fields, source_card_id)
	if d.has("connecting_to"):
		return connecting_to(
			_as_scalar_id(
				eval(d["connecting_to"], game_ctx, controller_id, step_fields, source_card_id)
			),
			game_ctx
		)
	if d.has("mul"):
		return _eval_mul(d["mul"], game_ctx, controller_id, step_fields, source_card_id)
	if d.has("each_in"):
		return eval_set(
			d["each_in"], game_ctx, controller_id, step_fields, source_card_id, implied_entity
		)
	if d.has("matching"):
		## 裸 SetSpec 亦可直接求值。
		return eval_set(d, game_ctx, controller_id, step_fields, source_card_id, implied_entity)
	if d.has("cards_in_hand_of"):
		return eval_set(d, game_ctx, controller_id, step_fields, source_card_id, implied_entity)
	if _is_keyed_set_filter(d):
		return eval_set(d, game_ctx, controller_id, step_fields, source_card_id, implied_entity)
	return &""


## 卡 → 动态控制者；调查员 → 自身；未知 / 空 → `&""`。
static func controller_of(of_id: StringName, game_ctx: GameContext) -> StringName:
	if of_id == &"":
		return &""
	## 无局面（装载竖切 matches(..., null)）：无法查卡，id 视为自身控制者。
	if game_ctx == null or game_ctx.state == null:
		return of_id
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


## 卡 → 区划 place 名；place 字面 → `in_play` / `out_of_play`（对齐 schema ZoneOf）。
static func zone_of(of_id: StringName, game_ctx: GameContext) -> StringName:
	if of_id == &"":
		return &""
	if of_id == PLACE_IN_PLAY or of_id == PLACE_OUT_OF_PLAY:
		return of_id
	if game_ctx != null and game_ctx.state != null:
		var card := game_ctx.state.registry.get_card(of_id)
		if card != null:
			return zone_enum_to_place(card.zone)
	## step origin/destination 等已是 place 名 → 粗粒度。
	if _is_known_place(of_id):
		return PLACE_IN_PLAY if place_is_in_play(of_id) else PLACE_OUT_OF_PLAY
	return of_id


## 调查员威胁区实体 id 集。
static func threat_area_of(of_id: StringName, game_ctx: GameContext) -> Array[StringName]:
	var out: Array[StringName] = []
	if of_id == &"" or game_ctx == null or game_ctx.state == null:
		return out
	var inv_id := of_id
	if game_ctx.state.registry.get_investigator(of_id) == null:
		## 卡 → 其控制者威胁区。
		inv_id = controller_of(of_id, game_ctx)
	var inv := game_ctx.state.registry.get_investigator(inv_id)
	if inv == null:
		return out
	for eid in inv.threat_area:
		out.append(eid)
	return out


static func zone_enum_to_place(zone: AhcEnums.Zone) -> StringName:
	match zone:
		AhcEnums.Zone.DECK:
			return &"deck"
		AhcEnums.Zone.HAND:
			return &"hand"
		AhcEnums.Zone.DISCARD:
			return &"discard"
		AhcEnums.Zone.SET_ASIDE:
			return &"set_aside"
		AhcEnums.Zone.REMOVED_FROM_GAME:
			return &"removed_from_game"
		AhcEnums.Zone.VICTORY_DISPLAY:
			return &"victory_display"
		AhcEnums.Zone.PLAY_AREA:
			return &"play_area"
		AhcEnums.Zone.THREAT_AREA:
			return &"threat_area"
		AhcEnums.Zone.LOCATION_AREA:
			return &"location_area"
		AhcEnums.Zone.ATTACHED:
			return &"attached"
		AhcEnums.Zone.CURRENT_ACT:
			return &"current_act"
		AhcEnums.Zone.CURRENT_AGENDA:
			return &"current_agenda"
		AhcEnums.Zone.SCENARIO_REFERENCE:
			return &"scenario_reference"
		AhcEnums.Zone.LIMBO:
			return &"limbo"
		AhcEnums.Zone.TRANSIT:
			return &"transit"
		_:
			return &""


static func place_is_in_play(place: StringName) -> bool:
	return (
		place == &"play_area"
		or place == &"threat_area"
		or place == &"attached"
		or place == &"on"
		or place == &"current_agenda"
		or place == &"current_act"
		or place == PLACE_IN_PLAY
	)


## SetSpec 字典 → `Array[StringName]`。
static func eval_set(
	set_spec: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary = {},
	source_card_id: StringName = &"",
	implied_entity: StringName = &""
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
	if d.has("matching"):
		var raw_filter: Variant = d["matching"]
		var filt := CandidateFilter.from_variant(raw_filter)
		return CandidateEnumerator.enumerate(
			filt, game_ctx, controller_id, source_card_id
		)
	if _is_keyed_set_filter(d):
		## 外层键已是 enemy / investigator 时，过滤直接挂在集合上，实体由父键补。
		if implied_entity != &"enemy" and implied_entity != &"investigator":
			return out
		var keyed := CandidateFilter.from_variant(d)
		keyed.entity = implied_entity
		return CandidateEnumerator.enumerate(
			keyed, game_ctx, controller_id, source_card_id
		)
	if d.has("threat_area_of"):
		return threat_area_of(
			_as_scalar_id(
				eval(d["threat_area_of"], game_ctx, controller_id, step_fields, source_card_id)
			),
			game_ctx
		)
	if d.has("cards_in_hand_of"):
		var hid := _as_scalar_id(
			eval(d["cards_in_hand_of"], game_ctx, controller_id, step_fields, source_card_id)
		)
		var hinv := game_ctx.state.registry.get_investigator(hid)
		if hinv == null:
			return out
		for cid in hinv.hand:
			out.append(cid)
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
		if d.has("bool"):
			return StringName("true" if bool(d["bool"]) else "false")
	if typeof(raw) == TYPE_BOOL:
		return StringName("true" if raw else "false")
	return StringName(str(raw))


static func _eval_ref_or_lit(
	token: String,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName,
	step_fields: Dictionary = {}
) -> Variant:
	match token:
		"controller":
			return controller_id
		"source":
			return source_card_id
		"performing", "triggerer":
			if step_fields.has("performing"):
				return StringName(str(step_fields["performing"]))
			if step_fields.has("performing_investigator"):
				return StringName(str(step_fields["performing_investigator"]))
			if step_fields.has("triggerer"):
				return StringName(str(step_fields["triggerer"]))
			return controller_id
		"active_investigator":
			if game_ctx != null and game_ctx.state != null:
				var aid := game_ctx.state.active_investigator_id
				if aid != &"":
					return aid
				var lead := game_ctx.state.lead_investigator_id
				if lead != &"":
					return lead
			return controller_id
		_:
			if token.begins_with("memory:"):
				return _eval_memory(token.substr(7), game_ctx, controller_id)
			return StringName(token)


static func _eval_memory(
	key: String, game_ctx: GameContext, controller_id: StringName
) -> Variant:
	if key == "" or game_ctx == null or game_ctx.memory == null or controller_id == &"":
		return &""
	var v: Variant = game_ctx.memory.get_referent(controller_id, StringName(key))
	if v == null or str(v) == "":
		return &""
	return _preserve_step_value(v)


## 集合 / 字典 / 数值保持原形；标量转 StringName（含 entity id）。
static func _preserve_step_value(raw: Variant) -> Variant:
	if raw is Array or raw is Dictionary:
		return raw
	if typeof(raw) == TYPE_INT or typeof(raw) == TYPE_FLOAT or typeof(raw) == TYPE_BOOL:
		return raw
	return StringName(str(raw))


static func _is_known_place(place: StringName) -> bool:
	return (
		place == &"deck"
		or place == &"hand"
		or place == &"discard"
		or place == &"set_aside"
		or place == &"removed_from_game"
		or place == &"victory_display"
		or place == &"play_area"
		or place == &"threat_area"
		or place == &"location_area"
		or place == &"attached"
		or place == &"current_act"
		or place == &"current_agenda"
		or place == &"scenario_reference"
		or place == &"limbo"
		or place == &"on"
	)


## 地点 → 连结地点 id 集。
## `{ "causing": { "land": { "flow_id": "seq.enemy.attack" }, "step": "subject" } }`
## 自当前栈帧向上找最近 land.flow_id 祖先，再读该帧 step 字段。
static func _eval_causing(
	raw: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary,
	source_card_id: StringName
) -> Variant:
	if typeof(raw) != TYPE_DICTIONARY:
		return &""
	var d: Dictionary = raw
	var land_flow := &""
	var land_raw: Variant = d.get("land", null)
	if typeof(land_raw) == TYPE_DICTIONARY:
		land_flow = StringName(str((land_raw as Dictionary).get("flow_id", "")))
	elif typeof(land_raw) == TYPE_STRING or typeof(land_raw) == TYPE_STRING_NAME:
		land_flow = StringName(str(land_raw))
	var step_name := str(d.get("step", "subject"))
	if land_flow == &"":
		return &""
	var ancestor := _nearest_land_trigger(game_ctx, land_flow)
	if ancestor == null:
		## 测试 / 无栈：允许 step_fields 直接带 causing_* 或嵌套 payload。
		if step_fields.has("causing_%s" % step_name):
			return StringName(str(step_fields["causing_%s" % step_name]))
		if step_fields.has(step_name) and StringName(str(step_fields.get("flow_id", ""))) == land_flow:
			return StringName(str(step_fields[step_name]))
		return &""
	var payload := ancestor.payload
	if payload.has(step_name):
		return StringName(str(payload[step_name]))
	## 常见别名。
	match step_name:
		"subject":
			return StringName(
				str(
					payload.get(
						"subject",
						payload.get("enemy_id", payload.get("entity_id", payload.get("card_id", &"")))
					)
				)
			)
		"actor", "performing":
			return StringName(
				str(
					payload.get(
						"performing",
						payload.get("actor", payload.get("inv_id", ancestor.controller_id))
					)
				)
			)
		_:
			return &""


static func _eval_causing_flow(game_ctx: GameContext, step_fields: Dictionary) -> StringName:
	if step_fields.has("causing_flow"):
		return StringName(str(step_fields["causing_flow"]))
	## 跳过纯效果叶，落在最近 occasion 信封（攻击等）。
	var skip := {
		"seq.effect.take_damage": true,
		"seq.effect.deal": true,
		"seq.effect.deal.assignable": true,
		"seq.effect.damage": true,
		"seq.effect.damage.assignable": true,
		"seq.effect.take_horror": true,
		"seq.effect.heal": true,
	}
	if game_ctx == null or game_ctx.sequences == null:
		return &""
	if not game_ctx.sequences.has_method("frame_triggers_top_down"):
		return &""
	for t in game_ctx.sequences.frame_triggers_top_down():
		var fid := t.flow_id
		if fid == &"":
			fid = StringName(str(t.payload.get("flow_id", "")))
		if fid == &"" or skip.has(str(fid)):
			continue
		return fid
	return &""


static func _nearest_land_trigger(
	game_ctx: GameContext, land_flow_id: StringName
) -> TriggeringCondition:
	if game_ctx == null or game_ctx.sequences == null:
		return null
	if game_ctx.sequences.has_method("nearest_ancestor_trigger"):
		return game_ctx.sequences.nearest_ancestor_trigger(land_flow_id)
	return null


static func connecting_to(of_id: StringName, game_ctx: GameContext) -> Array[StringName]:
	var out: Array[StringName] = []
	if of_id == &"" or game_ctx == null or game_ctx.state == null:
		return out
	var loc_id := location_of(of_id, game_ctx)
	if loc_id == &"":
		loc_id = of_id
	var loc := game_ctx.state.registry.get_location(loc_id)
	if loc == null:
		return out
	for c in loc.connections:
		out.append(c)
	return out


static func _eval_proj(
	raw: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary,
	source_card_id: StringName
) -> Variant:
	if typeof(raw) != TYPE_DICTIONARY:
		return &""
	var d: Dictionary = raw
	var of_id := _as_scalar_id(
		eval(d.get("of", null), game_ctx, controller_id, step_fields, source_card_id)
	)
	var field := str(d.get("field", ""))
	if of_id == &"" or field == "":
		return &""
	match field:
		"card_type":
			var card := game_ctx.state.registry.get_card(of_id) if game_ctx != null else null
			if card != null:
				return CardRegistry.card_type_of(card)
			## 敌人实例：经同 id 卡或印刷类型回退。
			if game_ctx != null and game_ctx.state.registry.get_enemy(of_id) != null:
				var ecard := game_ctx.state.registry.get_card(of_id)
				if ecard != null:
					return CardRegistry.card_type_of(ecard)
				return &"enemy"
			return CardRegistry.card_type(of_id)
		"is_weakness":
			var card2 := game_ctx.state.registry.get_card(of_id) if game_ctx != null else null
			var def2 := card2.id.definition_id if card2 != null and card2.id != null else of_id
			return StringName("true" if CardRegistry.is_weakness(def2) else "false")
		"traits":
			var card3 := game_ctx.state.registry.get_card(of_id) if game_ctx != null else null
			var traits: Array = []
			if card3 != null:
				traits = CardRegistry.traits_of_card(card3)
			else:
				traits = CardRegistry.traits(of_id)
			var out: Array[StringName] = []
			for t in traits:
				out.append(StringName(str(t)))
			return out
		_:
			return &""


static func _eval_char(
	raw: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary,
	source_card_id: StringName
) -> StringName:
	if typeof(raw) != TYPE_DICTIONARY:
		return &""
	var d: Dictionary = raw
	var of_id := _as_scalar_id(
		eval(d.get("of", null), game_ctx, controller_id, step_fields, source_card_id)
	)
	var name := str(d.get("name", ""))
	if of_id == &"" or name == "" or game_ctx == null or game_ctx.state == null:
		return &""
	var inv := game_ctx.state.registry.get_investigator(of_id)
	var card := game_ctx.state.registry.get_card(of_id)
	var loc := game_ctx.state.registry.get_location(of_id)
	match name:
		"clues":
			if inv != null:
				return StringName(str(inv.clues_on_card))
			if loc != null:
				return StringName(str(loc.clues))
			if card != null:
				return StringName(str(int(card.tokens.clue)))
			return &"0"
		"resources":
			if inv != null:
				return StringName(str(inv.resource_pool))
			return &"0"
		"horror":
			if inv != null:
				return StringName(str(inv.horror_taken))
			if card != null:
				return StringName(str(int(card.tokens.horror)))
			return &"0"
		"remaining_sanity":
			if inv != null:
				return StringName(str(maxi(inv.sanity - inv.horror_taken, 0)))
			if card != null and card.id != null:
				var san := CardRegistry.printed_sanity(card.id.definition_id)
				return StringName(str(maxi(san - int(card.tokens.horror), 0)))
			return &"0"
		_:
			return &""


static func _eval_count(
	raw: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary,
	source_card_id: StringName
) -> StringName:
	## `{ "count": { "set": SetSpec } }` 或直接 SetSpec。
	var set_spec: Variant = raw
	if typeof(raw) == TYPE_DICTIONARY and (raw as Dictionary).has("set"):
		set_spec = (raw as Dictionary)["set"]
	var ids := eval_set(set_spec, game_ctx, controller_id, step_fields, source_card_id)
	return StringName(str(ids.size()))


static func _is_keyed_set_filter(d: Dictionary) -> bool:
	if d.has("matching") or d.has("cards_in_hand_of") or d.has("investigators_in_game"):
		return false
	if d.has("entity"):
		return false
	for k in [
		"at",
		"zones",
		"exhausted",
		"owned_by",
		"controlled_by",
		"card_types",
		"traits",
		"keywords",
		"keyword_exclude",
		"revealed",
		"other_than",
		"max_level",
		"story",
		"engaged_with",
		"card_code",
		"no_enemies",
		"max_remaining_sanity",
		"in",
	]:
		if d.has(k):
			return true
	return false


static func _eval_mul(
	raw: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	step_fields: Dictionary,
	source_card_id: StringName
) -> StringName:
	## `{ "mul": [left, right] }` 或 `{ "mul": { "left", "right" } }`。
	var left_v: Variant = null
	var right_v: Variant = null
	if raw is Array and (raw as Array).size() >= 2:
		left_v = (raw as Array)[0]
		right_v = (raw as Array)[1]
	elif typeof(raw) == TYPE_DICTIONARY:
		var d: Dictionary = raw
		left_v = d.get("left", d.get("0", null))
		right_v = d.get("right", d.get("1", null))
	else:
		return &"0"
	var left: Variant = eval(left_v, game_ctx, controller_id, step_fields, source_card_id)
	var right: Variant = eval(right_v, game_ctx, controller_id, step_fields, source_card_id)
	var li := int(str(left)) if str(left).is_valid_int() else 0
	var ri := int(str(right)) if str(right).is_valid_int() else 0
	return StringName(str(li * ri))


static func _as_scalar_id(resolved: Variant) -> StringName:
	if resolved is Array:
		var arr: Array = resolved
		if arr.is_empty():
			return &""
		return StringName(str(arr[0]))
	if resolved == null:
		return &""
	return StringName(str(resolved))
