class_name SpendTokenFlow
extends RefCounted

## 支付 / 花费 Uses · `seq.effect.spend_token`。
## 自卡 `tokens.uses[token]` 扣减；不足以 CREATED=false。


static func spend_token(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	if game_ctx == null or game_ctx.state == null:
		return {"ok": false, "error": "no_context", "created": false}
	var card_id := _resolve_card_id(game_ctx, params)
	var token := StringName(str(params.get("token", params.get("use_type", ""))))
	var amount := maxi(int(params.get("amount", 1)), 0)
	if card_id == &"" or token == &"" or amount <= 0:
		return {
			"ok": false,
			"error": "missing_card_token_or_amount",
			"created": false,
			"card_id": card_id,
			"token": token,
			"amount": amount,
		}
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null:
		return {"ok": false, "error": "no_card", "created": false, "card_id": card_id}
	var have := int(card.tokens.uses.get(token, 0))
	if have < amount:
		return {
			"ok": false,
			"error": "insufficient_uses",
			"created": false,
			"card_id": card_id,
			"token": token,
			"need": amount,
			"have": have,
		}
	card.tokens.uses[token] = have - amount
	return {
		"ok": true,
		"created": true,
		"card_id": card_id,
		"token": token,
		"amount": amount,
		"remaining": have - amount,
	}


static func can_spend(game_ctx: GameContext, params: Dictionary) -> bool:
	if game_ctx == null or game_ctx.state == null:
		return false
	var card_id := _resolve_card_id(game_ctx, params)
	var token := StringName(str(params.get("token", params.get("use_type", ""))))
	var amount := maxi(int(params.get("amount", 1)), 0)
	if card_id == &"" or token == &"" or amount <= 0:
		return false
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null:
		return false
	return int(card.tokens.uses.get(token, 0)) >= amount


static func _resolve_card_id(game_ctx: GameContext, params: Dictionary) -> StringName:
	for key in ["card_id", "source_card_id", "target", "card", "source"]:
		var raw: Variant = params.get(key, null)
		if raw == null:
			continue
		if typeof(raw) == TYPE_DICTIONARY:
			var d: Dictionary = raw
			if d.has("ref") and str(d["ref"]) == "source":
				return params.get("source_card_id", params.get("card_id", &"")) as StringName
			continue
		var s := str(raw)
		if s == "source" or s == "controller":
			if s == "source":
				return params.get("source_card_id", params.get("card_id", &"")) as StringName
			continue
		if s != "":
			return StringName(s)
	return params.get("source_card_id", &"") as StringName
