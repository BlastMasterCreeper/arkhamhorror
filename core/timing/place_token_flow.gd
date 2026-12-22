class_name PlaceTokenFlow
extends RefCounted

## 放置 Uses / ammo 等类型 token · `seq.effect.place_token`。
## 写 `CardInstance.tokens.uses[token] += amount`（01526 Firearm ammo 等）。


static func place_token(game_ctx: GameContext, params: Dictionary) -> Dictionary:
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
	var before := int(card.tokens.uses.get(token, 0))
	card.tokens.uses[token] = before + amount
	return {
		"ok": true,
		"created": true,
		"card_id": card_id,
		"token": token,
		"amount": amount,
		"total": before + amount,
	}


static func _resolve_card_id(game_ctx: GameContext, params: Dictionary) -> StringName:
	for key in ["card_id", "target", "card", "source_card_id"]:
		var raw: Variant = params.get(key, null)
		if raw == null:
			continue
		if typeof(raw) == TYPE_DICTIONARY:
			var d: Dictionary = raw
			if d.has("ref"):
				var r := str(d["ref"])
				if r == "source":
					return params.get("source_card_id", params.get("card_id", &"")) as StringName
				if r == "controller":
					continue
			if d.has("memory"):
				var mem_key := StringName(str(d["memory"]))
				var inv: StringName = params.get("controller_id", params.get("inv_id", &""))
				if game_ctx.memory != null and inv != &"":
					var v: Variant = game_ctx.memory.get_referent(inv, mem_key)
					if v != null and str(v) != "":
						return StringName(str(v))
			continue
		var s := str(raw)
		if s.begins_with("memory:"):
			var key2 := StringName(s.substr(7))
			var inv2: StringName = params.get("controller_id", params.get("inv_id", &""))
			if game_ctx.memory != null and inv2 != &"":
				var v2: Variant = game_ctx.memory.get_referent(inv2, key2)
				if v2 != null and str(v2) != "":
					return StringName(str(v2))
			continue
		if s == "source":
			return params.get("source_card_id", &"") as StringName
		if s != "" and s != "controller":
			return StringName(s)
	return &""
