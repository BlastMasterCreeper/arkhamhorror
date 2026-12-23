class_name DealAssignableFlow
extends RefCounted

## seq.effect.deal · 造成伤害/恐惧。任何伤害/恐惧都先 Assign，再 Apply。
## 攻击对单一敌人、直接伤害，只是合法目标只有一个，仍走 Assign。
## 伤与恐可同时入参；同帧 Assign 后 **同时** Apply。
## 多目标候选不限卡种：敌人 / 有生命·神智（或 GRANT_CAPACITY）的场上卡 / 调查员。
## `each_in` 解析成多个主体时，每个主体各吃满额，并各自 Assign 到该主体。


static func run(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	if game_ctx == null or game_ctx.mutator == null:
		return {"ok": false, "amount": 0}
	## 腿已是 Assign 结果：只 Apply，不再重分。腿自带点数，不要求另写 amount。
	if _has_assigned_legs(params):
		return EffectFlowHandlers.damage(game_ctx, params)
	var dmg := _amount_of(params, &"damage")
	var hor := _amount_of(params, &"horror")
	## 兼容旧单 kind+amount。
	if dmg <= 0 and hor <= 0:
		var kind := StringName(str(params.get("kind", "damage")))
		var amount := maxi(int(params.get("amount", 0)), 0)
		if kind == &"horror":
			hor = amount
		else:
			dmg = amount
	if dmg <= 0 and hor <= 0:
		return {"ok": false, "amount": 0, "error": "zero_amount"}
	var inv_id: StringName = params.get(
		"controller_id", params.get("inv_id", &"")
	)
	var is_direct := _flag(params.get("direct", false))
	var direct_dmg := _flag(params.get("direct_damage", is_direct))
	var direct_hor := _flag(params.get("direct_horror", is_direct))
	var target_raw: Variant = params.get("target", "controller")
	if str(target_raw) == "lead_investigator":
		var lead := &""
		if game_ctx.state != null:
			lead = game_ctx.state.lead_investigator_id
		if lead == &"" and game_ctx.lead_investigator_id != &"":
			lead = game_ctx.lead_investigator_id
		return _investigator_take(
			game_ctx, params, dmg, hor, lead, direct_dmg, direct_hor
		)
	if target_raw is Array:
		return _each_subject(
			game_ctx, params, target_raw as Array, dmg, hor, direct_dmg, direct_hor, inv_id
		)
	if typeof(target_raw) == TYPE_DICTIONARY:
		var source_id: StringName = params.get(
			"source_card_id", params.get("source", params.get("card_id", &""))
		)
		var resolved: Variant = AbilityVal.eval(
			target_raw, game_ctx, inv_id, {}, source_id
		)
		if resolved is Array:
			return _each_subject(
				game_ctx, params, resolved as Array, dmg, hor, direct_dmg, direct_hor, inv_id
			)
		target_raw = resolved
	var target := StringName(str(target_raw))
	match target:
		&"enemy", &"enemies", &"subjects", &"among_candidates":
			return _among_subjects(game_ctx, params, dmg, hor, inv_id)
		&"each_at_controller_location", &"each_at_source_location":
			return _each_at_location(
				game_ctx, params, dmg, hor, direct_dmg, direct_hor, target
			)
		&"non_elite_with_health_at_attached_location":
			return _each_non_elite_at_attached(
				game_ctx, params, dmg, hor, direct_dmg, direct_hor, inv_id
			)
		&"controller", &"":
			var enemy_id := _entity_id(params.get("enemy_id", params.get("primary_id", &"")))
			if enemy_id != &"" and DealSubject.classify(game_ctx, enemy_id) != &"":
				return _assign_one(
					game_ctx, params, enemy_id, dmg, hor, direct_dmg, direct_hor, inv_id
				)
			return _investigator_take(
				game_ctx, params, dmg, hor, inv_id, direct_dmg, direct_hor
			)
		_:
			var sid := _entity_id(target_raw)
			if sid == &"":
				sid = _entity_id(params.get("primary_id", params.get("enemy_id", &"")))
			if sid != &"" and DealSubject.classify(game_ctx, sid) != &"":
				return _assign_one(
					game_ctx, params, sid, dmg, hor, direct_dmg, direct_hor, inv_id
				)
			return _investigator_take(
				game_ctx, params, dmg, hor, inv_id, direct_dmg, direct_hor
			)


static func _has_assigned_legs(params: Dictionary) -> bool:
	for key in ["legs", "legs_damage", "legs_horror"]:
		var raw: Variant = params.get(key, null)
		if raw is Array and not (raw as Array).is_empty():
			return true
	return false


static func _flag(raw: Variant) -> bool:
	if raw is bool:
		return raw
	var s := str(raw).strip_edges().to_lower()
	return s == "true" or s == "1"


static func _entity_id(raw: Variant) -> StringName:
	if raw == null:
		return &""
	var s := str(raw)
	if s == "" or s in [
		"controller",
		"source",
		"triggerer",
		"enemy",
		"card",
		"asset",
		"enemies",
		"subjects",
		"among_candidates",
		"each_at_controller_location",
		"each_at_source_location",
		"non_elite_with_health_at_attached_location",
		"lead_investigator",
	]:
		return &""
	return StringName(s)


## 单主体：调查员走其合格集 Assign；敌人/支援的合法目标只有该主体。
static func _assign_one(
	game_ctx: GameContext,
	params: Dictionary,
	subject_id: StringName,
	damage_amt: int,
	horror_amt: int,
	direct_dmg: bool,
	direct_hor: bool,
	controller_id: StringName
) -> Dictionary:
	var kind := DealSubject.classify(game_ctx, subject_id)
	if kind == DealSubject.KIND_INVESTIGATOR:
		return _investigator_take(
			game_ctx, params, damage_amt, horror_amt, subject_id, direct_dmg, direct_hor
		)
	var one := params.duplicate()
	one["primary_id"] = subject_id
	one["candidates"] = [subject_id]
	one["target"] = &"subjects"
	return _among_subjects(game_ctx, one, damage_amt, horror_amt, controller_id)


## *each*：每个主体各结算一次满额，不把总额拆开。
static func _each_subject(
	game_ctx: GameContext,
	params: Dictionary,
	subjects: Array,
	damage_amt: int,
	horror_amt: int,
	direct_dmg: bool,
	direct_hor: bool,
	controller_id: StringName
) -> Dictionary:
	var applied_d := 0
	var applied_h := 0
	var any_ok := false
	for raw in subjects:
		var sid := _entity_id(raw)
		if sid == &"":
			continue
		var one := _assign_one(
			game_ctx, params, sid, damage_amt, horror_amt, direct_dmg, direct_hor, controller_id
		)
		applied_d += int(one.get("damage", 0))
		applied_h += int(one.get("horror", 0))
		any_ok = any_ok or bool(one.get("ok", false))
	return {
		"ok": any_ok,
		"amount": applied_d + applied_h,
		"damage": applied_d,
		"horror": applied_h,
		"assignable": true,
		"target": &"each",
	}


static func _amount_of(params: Dictionary, kind: StringName) -> int:
	if kind == &"horror":
		return maxi(
			int(params.get("horror", params.get("horror_amount", 0))),
			0
		)
	return maxi(
		int(params.get("damage", params.get("damage_amount", 0))),
		0
	)


static func _investigator_take(
	game_ctx: GameContext,
	params: Dictionary,
	damage_amt: int,
	horror_amt: int,
	inv_id: StringName,
	direct_dmg: bool,
	direct_hor: bool
) -> Dictionary:
	if inv_id == &"" or game_ctx.state.registry.get_investigator(inv_id) == null:
		return {"ok": false, "amount": 0, "error": "unknown_investigator"}
	var result := DamagePipeline.deal_investigator_bundle(
		game_ctx,
		inv_id,
		damage_amt,
		horror_amt,
		direct_dmg,
		direct_hor
	)
	DealAfflictionReport.patch_current(
		game_ctx, int(result.get("damage", 0)), int(result.get("horror", 0))
	)
	_log(game_ctx, result, params)
	result["assignable"] = true
	result["target"] = &"controller"
	result["simultaneous"] = damage_amt > 0 and horror_amt > 0
	return result


## 在候选主体间分配 damage（默认全量归 primary）；horror 仅落可承恐主体。
## candidates / primary 可为敌人、场上卡、调查员混装。
static func _among_subjects(
	game_ctx: GameContext,
	params: Dictionary,
	damage_amt: int,
	horror_amt: int,
	controller_id: StringName
) -> Dictionary:
	var primary: StringName = params.get(
		"primary_id", params.get("enemy_id", params.get("card_id", &""))
	)
	var candidates: Array = params.get("candidates", [])
	var subject_ids: Array[StringName] = _normalize_subjects(primary, candidates)
	if subject_ids.is_empty():
		return {"ok": false, "amount": 0, "error": "missing_primary"}
	var d_legs: Array = []
	if damage_amt > 0:
		d_legs = _assign_among(
			game_ctx, controller_id, &"damage", damage_amt, subject_ids, &"assign:among:damage"
		)
	var h_legs: Array = []
	if horror_amt > 0:
		## 恐惧：仅落到可承恐的卡/调查员（敌人跳过）。
		var horror_subjects: Array[StringName] = []
		for sid in subject_ids:
			var kind := DealSubject.classify(game_ctx, sid)
			if kind == DealSubject.KIND_CARD or kind == DealSubject.KIND_INVESTIGATOR:
				horror_subjects.append(sid)
		if not horror_subjects.is_empty():
			h_legs = _assign_among(
				game_ctx,
				controller_id,
				&"horror",
				horror_amt,
				horror_subjects,
				&"assign:among:horror"
			)
	## Assign 后 PreImpact（与承伤对称），再 Apply。
	var scope: StringName = controller_id if controller_id != &"" else &"deal_out"
	var pre := DealPreImpact.apply_bundle(game_ctx, d_legs, h_legs, scope)
	var applied_d := int(pre.get("damage", 0))
	var applied_h := int(pre.get("horror", 0))
	var result := {
		"ok": applied_d > 0 or applied_h > 0,
		"amount": applied_d + applied_h,
		"damage": applied_d,
		"horror": applied_h,
		"kind": &"damage" if applied_d > 0 else &"horror",
		"target": &"subjects",
		"legs": pre.get("legs", d_legs),
		"legs_horror": pre.get("legs_horror", h_legs),
		"assignable": true,
		"controller_id": controller_id,
		"simultaneous": damage_amt > 0 and horror_amt > 0,
		"prevented": bool(pre.get("prevented", false)),
	}
	DealAfflictionReport.patch_current(game_ctx, applied_d, applied_h)
	_log(game_ctx, result, params)
	return result


static func _normalize_subjects(
	primary: StringName, candidates: Array
) -> Array[StringName]:
	var out: Array[StringName] = []
	var seen: Dictionary = {}
	if primary != &"":
		out.append(primary)
		seen[primary] = true
	for raw in candidates:
		var sid: StringName = &""
		if raw is StringName or raw is String:
			sid = StringName(str(raw))
		elif raw is Dictionary:
			sid = (raw as Dictionary).get(
				"id", (raw as Dictionary).get("enemy_id", (raw as Dictionary).get("card_id", &""))
			)
		if sid == &"" or seen.has(sid):
			continue
		seen[sid] = true
		out.append(sid)
	return out


## Assign among：有 Gate 则 ask；否则全量归 primary。
static func _assign_among(
	game_ctx: GameContext,
	controller_id: StringName,
	kind: StringName,
	amount: int,
	subjects: Array[StringName],
	prompt_id: StringName
) -> Array:
	var subj: Array = []
	for s in subjects:
		subj.append(s)
	if game_ctx != null and game_ctx.interaction != null:
		return game_ctx.interaction.ask_assign_among(
			game_ctx, controller_id, kind, amount, subj, prompt_id
		)
	return DamageAssigner.default_among(subj, amount)


static func _each_at_location(
	game_ctx: GameContext,
	params: Dictionary,
	damage_amt: int,
	horror_amt: int,
	direct_dmg: bool,
	direct_hor: bool,
	target: StringName
) -> Dictionary:
	var loc_id := _location_for_target(game_ctx, params, target)
	if loc_id == &"":
		return {"ok": false, "amount": 0}
	var applied_d := 0
	var applied_h := 0
	for other_id in game_ctx.state.registry.all_investigator_ids():
		var other := game_ctx.state.registry.get_investigator(other_id)
		if other == null or other.eliminated or other.resigned:
			continue
		if other.location_tag != loc_id:
			continue
		var one := DamagePipeline.deal_investigator_bundle(
			game_ctx, other_id, damage_amt, horror_amt, direct_dmg, direct_hor
		)
		applied_d += int(one.get("damage", 0))
		applied_h += int(one.get("horror", 0))
	var result := {
		"ok": applied_d > 0 or applied_h > 0,
		"amount": applied_d + applied_h,
		"damage": applied_d,
		"horror": applied_h,
		"target": target,
		"assignable": true,
		"simultaneous": damage_amt > 0 and horror_amt > 0,
	}
	_log(game_ctx, result, params)
	return result


## Fire! 形：附着地点上每位调查员 + 非精英敌人，各吃满额并各自 Assign。
static func _each_non_elite_at_attached(
	game_ctx: GameContext,
	params: Dictionary,
	damage_amt: int,
	horror_amt: int,
	direct_dmg: bool,
	direct_hor: bool,
	controller_id: StringName
) -> Dictionary:
	var source_id: StringName = params.get(
		"source", params.get("card_id", params.get("enemy_id", &""))
	)
	var loc_id := EffectFlowHandlers._attached_location_id(game_ctx, source_id)
	if loc_id == &"":
		return {"ok": false, "amount": 0, "error": "missing_attached_location"}
	var subjects: Array = []
	for other_id in game_ctx.state.registry.all_investigator_ids():
		var other := game_ctx.state.registry.get_investigator(other_id)
		if other == null or other.eliminated or other.resigned:
			continue
		if other.location_tag != loc_id:
			continue
		subjects.append(other_id)
	for enemy_id in game_ctx.state.registry.all_enemy_ids():
		var enemy := game_ctx.state.registry.get_enemy(enemy_id)
		if enemy == null or enemy.location_tag != loc_id:
			continue
		var card := game_ctx.state.registry.get_card(enemy_id)
		if card != null and EffectFlowHandlers._has_elite_trait(card.id.definition_id):
			continue
		subjects.append(enemy_id)
	var result := _each_subject(
		game_ctx, params, subjects, damage_amt, horror_amt, direct_dmg, direct_hor, controller_id
	)
	result["target"] = &"non_elite_with_health_at_attached_location"
	return result


static func _location_for_target(
	game_ctx: GameContext, params: Dictionary, target: StringName
) -> StringName:
	if target == &"each_at_source_location":
		var source_id: StringName = params.get(
			"source", params.get("card_id", params.get("enemy_id", &""))
		)
		var enemy := game_ctx.state.registry.get_enemy(source_id)
		if enemy != null:
			return enemy.location_tag
		var card := game_ctx.state.registry.get_card(source_id)
		if card != null and card.attached_to != null:
			var host_id := card.attached_to.instance_id
			if game_ctx.state.registry.get_location(host_id) != null:
				return host_id
			if game_ctx.state.registry.get_location(card.attached_to.definition_id) != null:
				return card.attached_to.definition_id
			return host_id
	var inv_id: StringName = params.get(
		"controller_id", params.get("inv_id", &"")
	)
	var inv := game_ctx.state.registry.get_investigator(inv_id)
	return inv.location_tag if inv != null else &""


static func _log(game_ctx: GameContext, result: Dictionary, params: Dictionary) -> void:
	if game_ctx == null or game_ctx.log == null:
		return
	game_ctx.log.log(
		AhcEnums.LogCategory.CARD,
		"effect:deal",
		{
			"damage": int(result.get("damage", 0)),
			"horror": int(result.get("horror", 0)),
			"amount": int(result.get("amount", 0)),
			"simultaneous": bool(result.get("simultaneous", false)),
			"source": params.get("source", params.get("card_id", &"")),
		}
	)
