class_name ReduceFlow
extends RefCounted

## seq.effect.reduce · 减少**已分配**的伤害和/或恐惧点数。
## 纸面 *Cancel up to N* 的结算信封（01684）；≠ `seq.interrupt.cancel`；≠ IMPACT。
## 0 点 → CREATED 0（Then 不跑）。


static func run(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	if game_ctx == null or game_ctx.memory == null:
		return {"ok": false, "created": false, "cancelled": 0}
	var inv_id: StringName = params.get(
		"controller_id", params.get("inv_id", &"")
	)
	if inv_id == &"":
		return {"ok": false, "created": false, "cancelled": 0}
	var max_total := int(params.get("max_total", 5))
	var shares: Array = _shares_of(game_ctx, inv_id, params)
	var cancelled := DamagePipeline.reduce_assigned_legs(
		game_ctx, inv_id, shares, max_total
	)
	var bind_key := StringName(str(params.get("bind_cancelled", "cancelled_amount")))
	if bind_key == &"":
		bind_key = &"cancelled_amount"
	game_ctx.memory.set_referent(inv_id, bind_key, cancelled)
	var created := cancelled > 0
	return {
		"ok": true,
		"created": created,
		"cancelled": cancelled,
		"amount": cancelled,
	}


static func _shares_of(
	game_ctx: GameContext, inv_id: StringName, params: Dictionary
) -> Array:
	var raw: Variant = params.get("amount_plan", params.get("cancel_shares", []))
	if raw is Array:
		return (raw as Array).duplicate(true)
	var key := str(raw)
	if key.begins_with("memory:"):
		key = key.substr(7)
	if key != "" and game_ctx.memory != null:
		var mem: Variant = game_ctx.memory.get_referent(inv_id, StringName(key))
		if mem is Array:
			return (mem as Array).duplicate(true)
	return []
