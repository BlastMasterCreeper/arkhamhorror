class_name IrRegisterTemplate
extends RefCounted

## AbilitySpec IR `seq.effect.register` env → `RegistrationTemplate`（禁 factory 糖名）。
## FoldStat：`stat`/`op`/`value`/`lifetime`/`duration`/`plan_kind`/`apply_mode`/`bearer`。


static func templates_from_params(game_ctx: GameContext, params: Dictionary) -> Array[RegistrationTemplate]:
	var out: Array[RegistrationTemplate] = []
	var payload := _build_modifier_payload(game_ctx, params)
	if payload == null:
		return out
	var lifetime := _parse_lifetime(params)
	var duration := _parse_duration(params)
	var source_card := params.get(
		"source_card_id", params.get("card_id", &"")
	) as StringName
	var bearers := _resolve_bearers(game_ctx, params)
	if bearers.is_empty():
		return out
	for bearer_id in bearers:
		var ctrl := _controller_for_bearer(game_ctx, bearer_id, params, payload)
		if ctrl == &"" and lifetime == AhcEnums.LifetimeKind.WHILE_IN_PLAY:
			## WHILE_IN_PLAY 仍需 drawn_card 锚；controller 可空（全局匹配）。
			pass
		var t := RegistrationTemplate.new()
		t.controller_id = ctrl
		t.lifetime_kind = lifetime
		t.duration = duration
		t.drawn_card_id = source_card
		t.buffs.append(BuffSpec.modifier_buff(payload))
		out.append(t)
	return out


static func _build_modifier_payload(game_ctx: GameContext, params: Dictionary) -> ModifierPayload:
	var plan_kind_raw := str(params.get("plan_kind", "")).to_lower()
	var op := _parse_op(params.get("op", "add"))
	var value := _resolve_fold_value(game_ctx, params)
	if plan_kind_raw == "attack_damage":
		var p := ModifierPayload.new()
		p.plan_kind = AhcEnums.ModifierPlanKind.ATTACK_DAMAGE
		p.apply_mode = _parse_apply_mode(params.get("apply_mode", "consume_choose_one_leg"))
		p.op = op
		p.value = value
		return p
	if plan_kind_raw == "discover_clue_amount" or plan_kind_raw == "discover":
		var p2 := ModifierPayload.new()
		p2.plan_kind = AhcEnums.ModifierPlanKind.DISCOVER
		p2.apply_mode = _parse_apply_mode(params.get("apply_mode", "consume_choose_one_leg"))
		p2.op = op
		p2.value = value
		return p2
	var stat := _parse_stat(params.get("stat", ""))
	if stat < 0:
		## forbid_intent / play_cost_delta 等非 FoldStat：本切片不建 template。
		return null
	var p3 := ModifierPayload.new()
	p3.stat = stat as AhcEnums.StatRef
	p3.op = op
	p3.value = value
	p3.plan_kind = AhcEnums.ModifierPlanKind.NONE
	p3.apply_mode = AhcEnums.ModifierApplyMode.SCALAR
	return p3


static func _resolve_bearers(game_ctx: GameContext, params: Dictionary) -> Array[StringName]:
	var out: Array[StringName] = []
	var raw: Variant = params.get("bearer", null)
	if raw == null:
		var fallback := params.get("controller_id", params.get("inv_id", &"")) as StringName
		if fallback != &"":
			out.append(fallback)
		return out
	if raw is Array:
		for item in raw as Array:
			var sid := _as_id(item)
			if sid != &"":
				out.append(sid)
		return out
	var one := _as_id(raw)
	if one != &"":
		out.append(one)
	return out


## 地点 bearer（shroud Fold）→ 修正挂在检定执行者；调查员 bearer → 自身。
static func _controller_for_bearer(
	game_ctx: GameContext,
	bearer_id: StringName,
	params: Dictionary,
	payload: ModifierPayload
) -> StringName:
	if bearer_id == &"":
		return params.get("controller_id", params.get("inv_id", &"")) as StringName
	if game_ctx != null and game_ctx.state != null:
		if game_ctx.state.registry.get_investigator(bearer_id) != null:
			return bearer_id
		if (
			payload != null
			and payload.stat == AhcEnums.StatRef.SHROUD
			and game_ctx.state.registry.get_location(bearer_id) != null
		):
			return params.get("controller_id", params.get("inv_id", &"")) as StringName
	return bearer_id


static func _parse_lifetime(params: Dictionary) -> AhcEnums.LifetimeKind:
	var raw := str(params.get("lifetime", "duration")).to_lower()
	match raw:
		"while_in_play":
			return AhcEnums.LifetimeKind.WHILE_IN_PLAY
		"until_fired":
			return AhcEnums.LifetimeKind.UNTIL_FIRED
		_:
			return AhcEnums.LifetimeKind.DURATION


static func _parse_duration(params: Dictionary) -> AhcEnums.DurationAnchorKind:
	var raw := str(params.get("duration", "this_turn")).to_lower()
	match raw:
		"this_skill_test":
			return AhcEnums.DurationAnchorKind.THIS_SKILL_TEST
		"this_phase":
			return AhcEnums.DurationAnchorKind.THIS_PHASE
		"this_round":
			return AhcEnums.DurationAnchorKind.THIS_ROUND
		_:
			return AhcEnums.DurationAnchorKind.THIS_TURN


## Fold 量：`value` 只接受数字 / 已求值 Val。动态量走 `value_bind`（QueryQty），
## 不把 `"agility"` / `"horror_on_controller"` 这类字符串当金额。
static func _resolve_fold_value(game_ctx: GameContext, params: Dictionary) -> int:
	var bind_raw: Variant = params.get("value_bind", null)
	if bind_raw != null and str(bind_raw) != "":
		return _eval_value_bind(game_ctx, params, str(bind_raw))
	var raw: Variant = params.get("value", 0)
	if typeof(raw) == TYPE_INT or typeof(raw) == TYPE_FLOAT:
		return int(raw)
	if typeof(raw) == TYPE_STRING or typeof(raw) == TYPE_STRING_NAME:
		var s := str(raw)
		if s.is_valid_int():
			return int(s)
		return 0
	return 0


static func _eval_value_bind(game_ctx: GameContext, params: Dictionary, bind: String) -> int:
	var ctrl: StringName = params.get("controller_id", params.get("inv_id", &"")) as StringName
	if game_ctx == null or game_ctx.state == null or ctrl == &"":
		return 0
	var inv := game_ctx.state.registry.get_investigator(ctrl)
	if inv == null:
		return 0
	match bind:
		"skill_willpower":
			return _effective_skill(game_ctx, inv, AhcEnums.StatRef.SKILL_WILLPOWER, inv.skill_willpower)
		"skill_intellect":
			return _effective_skill(game_ctx, inv, AhcEnums.StatRef.SKILL_INTELLECT, inv.skill_intellect)
		"skill_combat":
			return _effective_skill(game_ctx, inv, AhcEnums.StatRef.SKILL_COMBAT, inv.skill_combat)
		"skill_agility":
			return _effective_skill(game_ctx, inv, AhcEnums.StatRef.SKILL_AGILITY, inv.skill_agility)
		"horror":
			return maxi(inv.horror_taken, 0)
		"resources":
			return maxi(inv.resource_pool, 0)
		"hand_count":
			return inv.hand.size()
		"clues_on":
			return maxi(inv.clues_on_card, 0)
		_:
			return 0


static func _effective_skill(
	game_ctx: GameContext, inv: InvestigatorState, stat: AhcEnums.StatRef, printed: int
) -> int:
	if game_ctx.modifiers != null:
		var q := ModifierQuery.new()
		q.controller_id = inv.id
		q.stat = stat
		return maxi(game_ctx.modifiers.compute(printed, q), 0)
	return maxi(printed, 0)


static func _parse_stat(raw: Variant) -> int:
	var s := str(raw).to_lower()
	match s:
		"skill_willpower", "willpower":
			return AhcEnums.StatRef.SKILL_WILLPOWER
		"skill_intellect", "intellect":
			return AhcEnums.StatRef.SKILL_INTELLECT
		"skill_combat", "combat":
			return AhcEnums.StatRef.SKILL_COMBAT
		"skill_agility", "agility":
			return AhcEnums.StatRef.SKILL_AGILITY
		"skill_any", "any":
			return AhcEnums.StatRef.SKILL_ANY
		"shroud":
			return AhcEnums.StatRef.SHROUD
		"enemy_damage":
			return AhcEnums.StatRef.ENEMY_DAMAGE
		"enemy_horror":
			return AhcEnums.StatRef.ENEMY_HORROR
		_:
			return -1


static func _parse_op(raw: Variant) -> AhcEnums.ModOp:
	match str(raw).to_lower():
		"sub", "subtract":
			return AhcEnums.ModOp.SUB
		"mul", "multiply":
			return AhcEnums.ModOp.MUL
		"double":
			return AhcEnums.ModOp.DOUBLE
		"halve":
			return AhcEnums.ModOp.HALVE
		_:
			return AhcEnums.ModOp.ADD


static func _parse_apply_mode(raw: Variant) -> AhcEnums.ModifierApplyMode:
	match str(raw).to_lower():
		"consume_choose_one_leg", "consume":
			return AhcEnums.ModifierApplyMode.CONSUME_CHOOSE_ONE_LEG
		_:
			return AhcEnums.ModifierApplyMode.SCALAR


static func _as_id(raw: Variant) -> StringName:
	if typeof(raw) == TYPE_STRING or typeof(raw) == TYPE_STRING_NAME:
		return StringName(str(raw))
	return &""
