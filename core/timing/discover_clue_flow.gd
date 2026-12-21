class_name DiscoverClueFlow
extends RefCounted

## seq.effect.discover_clue · 发现线索（调查成功 nest；Forced AFTER 可听到）。
## 多目标：params.legs = [{location_id, amount}, ...]；状态原语仍单目标逐腿写入。


static func run_params(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var inv_raw: Variant = params.get(
		"inv_id", params.get("investigator", params.get("controller_id", &""))
	)
	var inv_id := StringName(str(inv_raw))
	if inv_id == &"controller":
		inv_id = StringName(str(params.get("controller_id", inv_id)))
	var plan_legs := _legs_from_amount_plan(game_ctx, inv_id, params)
	if not plan_legs.is_empty():
		return _run_legs(game_ctx, inv_id, plan_legs)
	var raw_legs: Variant = params.get("legs", null)
	if raw_legs is Array and not (raw_legs as Array).is_empty():
		return _run_legs(game_ctx, inv_id, raw_legs as Array)
	var loc_raw: Variant = params.get("location_id", params.get("location", &""))
	return run(
		game_ctx,
		inv_id,
		StringName(str(loc_raw)),
		int(params.get("amount", 1))
	)


static func run(
	game_ctx: GameContext,
	inv_id: StringName,
	location_id: StringName,
	amount: int = 1
) -> Dictionary:
	if game_ctx == null or game_ctx.state == null:
		return {"ok": false, "error": "invalid_context"}
	var inv := game_ctx.state.registry.get_investigator(inv_id)
	var loc := game_ctx.state.registry.get_location(location_id)
	if inv == null:
		return {"ok": false, "error": "unknown_investigator"}
	if loc == null:
		return {"ok": false, "error": "unknown_location"}
	## REST-E-EFFECT：交战期间 FORBID_DISCOVER_CLUE（01121b 等）。
	if (
		game_ctx.registrations != null
		and RestrictionEvaluator.blocks_discover_clue(inv_id, game_ctx.registrations)
	):
		return {
			"ok": false,
			"error": "restriction_forbid_discover_clue",
			"amount": 0,
			"location_id": location_id,
			"inv_id": inv_id,
		}
	## 0 量不结算（与 AmountPlan / 06 §16.3.2 同向；禁止 maxi(amount,1) 抬升）。
	if amount <= 0:
		return {
			"ok": false,
			"error": "zero_amount",
			"amount": 0,
			"location_id": location_id,
			"inv_id": inv_id,
		}
	var moved := 0
	var n := amount
	if game_ctx.mutator == null:
		return {"ok": false, "error": "no_mutator", "amount": 0}
	while moved < n and loc.clues > 0:
		if not game_ctx.mutator.transfer_marker(
			AhcEnums.MarkerKind.CLUE,
			1,
			MarkerSlot.location(location_id, AhcEnums.MarkerKind.CLUE),
			MarkerSlot.investigator(inv_id, AhcEnums.MarkerKind.CLUE)
		):
			break
		moved += 1
	if game_ctx.log != null:
		game_ctx.log.log(
			AhcEnums.LogCategory.CARD,
			"effect:discover_clue",
			{"inv": inv_id, "location": location_id, "amount": moved}
		)
	return {
		"ok": moved > 0,
		"amount": moved,
		"location_id": location_id,
		"inv_id": inv_id,
	}


## Ask 份额 → discover 腿。`amount_plan` 可为数组或 `memory:` 指称。
static func _legs_from_amount_plan(
	game_ctx: GameContext, inv_id: StringName, params: Dictionary
) -> Array:
	var raw: Variant = params.get("amount_plan", null)
	if raw == null:
		return []
	if typeof(raw) == TYPE_STRING or typeof(raw) == TYPE_STRING_NAME:
		var key := str(raw)
		if key.begins_with("memory:"):
			key = key.substr(7)
		if key != "" and game_ctx != null and game_ctx.memory != null:
			raw = game_ctx.memory.get_referent(inv_id, StringName(key))
	if not (raw is Array):
		return []
	var legs: Array = []
	for item in raw as Array:
		if not (item is Dictionary):
			continue
		var d: Dictionary = item
		var loc_raw: Variant = d.get(
			"location_id", d.get("id", d.get("subject_id", &""))
		)
		var loc_id := StringName(str(loc_raw))
		var amt := int(d.get("amount", 0))
		if loc_id == &"" or amt <= 0:
			continue
		legs.append({"location_id": loc_id, "amount": amt})
	return legs


static func _run_legs(game_ctx: GameContext, inv_id: StringName, legs: Array) -> Dictionary:
	## 一条 seq、多主体；每腿仍走单目标原语。
	var total := 0
	var subjects: Array[StringName] = []
	var leg_results: Array = []
	for raw in legs:
		if not (raw is Dictionary):
			continue
		var loc_id: StringName = (raw as Dictionary).get(
			"location_id", (raw as Dictionary).get("id", &"")
		)
		var amt := int((raw as Dictionary).get("amount", 0))
		if loc_id == &"" or amt <= 0:
			continue
		var one := run(game_ctx, inv_id, loc_id, amt)
		leg_results.append(one)
		var moved := int(one.get("amount", 0))
		if moved > 0:
			total += moved
			subjects.append(loc_id)
	return {
		"ok": total > 0,
		"amount": total,
		"inv_id": inv_id,
		"subjects": subjects,
		"locations": subjects,
		"legs": leg_results,
		"multi": true,
	}
