class_name ReplacementFlowHandlers
extends RefCounted


static func resolve_instead(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	## IR 卡面 Instead：replacement 可以是 flow_id 字符串（01685 多地发现线索）。
	var replacement_raw: Variant = params.get("replacement", {})
	if (
		typeof(replacement_raw) == TYPE_STRING
		or typeof(replacement_raw) == TYPE_STRING_NAME
	):
		var rid := StringName(str(replacement_raw))
		if rid == &"seq.effect.discover_clue":
			return _replace_with_discover(game_ctx, params)
	var target_raw: Variant = params.get("target", {})
	var target_dict: Dictionary = target_raw as Dictionary if target_raw is Dictionary else {}
	var target := ReplacementTarget.from_params(target_dict)
	var replacement_dict: Dictionary = (
		replacement_raw as Dictionary if replacement_raw is Dictionary else {}
	)
	var replacement := ReplacementHandler.request_from_params(replacement_dict)
	var source_ability_id: StringName = params.get("source_ability_id", &"") as StringName
	return ReplacementHandler.apply_instead(game_ctx, target, replacement, source_ability_id)


static func _replace_with_discover(
	game_ctx: GameContext, params: Dictionary
) -> Dictionary:
	if game_ctx == null:
		return {"ok": false, "created": false, "error": "invalid_context"}
	var inv_raw: Variant = params.get(
		"inv_id", params.get("controller_id", params.get("investigator", &""))
	)
	var inv_id := StringName(str(inv_raw))
	if inv_id == &"controller":
		inv_id = StringName(str(params.get("controller_id", &"")))
	var disc_params := params.duplicate(true)
	disc_params["inv_id"] = inv_id
	disc_params["controller_id"] = inv_id
	var result: Dictionary = {}
	if (
		game_ctx.sequence_catalog != null
		and game_ctx.sequence_catalog.has_flow(&"seq.effect.discover_clue")
	):
		result = game_ctx.sequence_catalog.nest(
			game_ctx, &"seq.effect.discover_clue", disc_params
		)
	else:
		result = DiscoverClueFlow.run_params(game_ctx, disc_params)
	var created := bool(result.get("ok", false)) or int(result.get("amount", 0)) > 0
	result["created"] = created
	## Instead 已执行替换体；0 线索不抬 CREATED，流程不挂死。
	result["ok"] = true
	return result
