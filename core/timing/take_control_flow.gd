class_name TakeControlFlow
extends RefCounted

## 夺取控制 · `seq.effect.take_control`。
## 改卡的动态 `controller_id`；**不**改 `owner_id`（own≠control）。
## 若新旧控制者均为调查员且卡在 PLAY_AREA，则在双方 play_area 间搬实例。
## 归还冒险控制 · `seq.effect.release_control` → 哨兵 `scenario`（可覆盖 encounter）。


static func release_control(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var p := params.duplicate()
	var to := StringName(str(p.get("to", p.get("controller", AbilityVal.CONTROLLER_SCENARIO))))
	if to == &"" or to == &"controller":
		to = AbilityVal.CONTROLLER_SCENARIO
	p["controller_id"] = to
	p["controller"] = to
	p.erase("inv_id")  ## 勿把发起者误当作新控制者
	return take_control(game_ctx, p)


static func take_control(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	if game_ctx == null or game_ctx.state == null:
		return {"ok": false, "error": "no_context", "created": false}
	var card_id: StringName = params.get(
		"card_id", params.get("card", params.get("target", &""))
	) as StringName
	if card_id == &"" and typeof(params.get("card", null)) in [TYPE_STRING, TYPE_STRING_NAME]:
		card_id = StringName(str(params.get("card")))
	var new_ctrl: StringName = params.get(
		"controller_id",
		params.get("controller", params.get("investigator", params.get("to", &"")))
	) as StringName
	## 能力发起者作默认新控制者（Lita：成功后 take control → you）。
	if new_ctrl == &"" or new_ctrl == &"controller":
		new_ctrl = params.get("inv_id", &"") as StringName
	if new_ctrl == &"controller":
		new_ctrl = &""
	if card_id == &"" or new_ctrl == &"":
		return {"ok": false, "error": "missing_card_or_controller", "created": false}
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null:
		return {"ok": false, "error": "no_card", "created": false}
	var old_ctrl := card.controller_id
	if old_ctrl == new_ctrl:
		return {
			"ok": true,
			"created": false,
			"card_id": card_id,
			"controller_id": new_ctrl,
			"previous_controller_id": old_ctrl,
		}
	if game_ctx.mutator != null and game_ctx.mutator.has_method("take_control"):
		if not game_ctx.mutator.take_control(card_id, new_ctrl):
			return {"ok": false, "error": "mutator_failed", "created": false}
	else:
		_apply_controller(game_ctx, card, old_ctrl, new_ctrl)
	## 控制权变更：重装能力（Constant 武装 / 反应 handler 控制者刷新）。
	if game_ctx.triggered_abilities != null:
		game_ctx.triggered_abilities.uninstall_by_source(card_id)
		game_ctx.triggered_abilities.install_card(new_ctrl, card_id)
	return {
		"ok": true,
		"created": true,
		"card_id": card_id,
		"controller_id": new_ctrl,
		"previous_controller_id": old_ctrl,
		"owner_id": card.owner_id,
	}


static func _apply_controller(
	game_ctx: GameContext,
	card: CardInstance,
	old_ctrl: StringName,
	new_ctrl: StringName
) -> void:
	var card_id := card.id.instance_id if card.id != null else &""
	if card.zone == AhcEnums.Zone.PLAY_AREA and card_id != &"":
		var old_inv := game_ctx.state.registry.get_investigator(old_ctrl)
		var new_inv := game_ctx.state.registry.get_investigator(new_ctrl)
		if old_inv != null:
			old_inv.play_area.erase(card_id)
		## 哨兵控制者不入调查员 play_area。
		if new_inv != null and not new_inv.play_area.has(card_id):
			new_inv.play_area.append(card_id)
	card.controller_id = new_ctrl
