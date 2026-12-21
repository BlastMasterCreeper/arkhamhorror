class_name ReduceFlow
extends RefCounted

## 内部核：减少**已分配**的伤害和/或恐惧点数。
## 仅供 `seq.effect.cancel_damage_horror` 拆封调用；**不**对外登记 Catalog / IR 白名单。
## 0 点 → CREATED 0（Then 不跑）。


static func run(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	if game_ctx == null or game_ctx.memory == null:
		return {"ok": false, "created": false, "cancelled": 0}
	var inv_id: StringName = params.get(
		"controller_id", params.get("inv_id", &"")
	)
	if inv_id == &"":
		return {"ok": false, "created": false, "cancelled": 0}
	## 上限由 Ask.max_total 约束份额；流程只按已确认份额减点。
	var shares: Array = _shares_of(game_ctx, inv_id, params)
	var share_sum := 0
	for raw in shares:
		if raw is Dictionary:
			share_sum += maxi(int((raw as Dictionary).get("amount", 0)), 0)
	var cancelled := DamagePipeline.reduce_assigned_legs(
		game_ctx, inv_id, shares, share_sum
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
