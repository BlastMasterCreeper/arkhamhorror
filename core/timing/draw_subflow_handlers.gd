class_name DrawSubflowHandlers
extends RefCounted

## D1 内联收集步 + 按卡面能力包分流 + `seq.draw.empty_piles_defeated` resolve。


static func collect_one_step(
	game_ctx: GameContext,
	inv_id: StringName,
	catalog: SequenceCatalog = null
) -> Dictionary:
	var mutator := game_ctx.mutator
	var memory := game_ctx.memory
	var executor := game_ctx.composition
	if mutator == null:
		return {"collected": false, "defeated": false}
	if mutator.deck_is_empty(inv_id):
		if mutator.discard_is_empty(inv_id):
			if catalog != null:
				catalog.nest(game_ctx, &"seq.draw.empty_piles_defeated", {"inv_id": inv_id})
			else:
				resolve_empty_piles_defeated(game_ctx, inv_id)
			return {"collected": false, "defeated": true}
		if executor != null:
			executor.execute(DrawInvestigatorComposition.shuffle_and_horror(inv_id))
		else:
			mutator.shuffle_discard_into_deck(inv_id)
			mutator.transfer_marker(
				AhcEnums.MarkerKind.HORROR_TAKEN,
				1,
				MarkerSlot.supply(AhcEnums.MarkerKind.HORROR_TAKEN),
				MarkerSlot.investigator(inv_id, AhcEnums.MarkerKind.HORROR_TAKEN)
			)
		DrawInvestigatorComposition.increment_shuffle_horror(memory, inv_id)
	var card_id := mutator.pop_deck_top(inv_id)
	if card_id == &"":
		return {"collected": false, "defeated": false}
	## 离库后进入过渡区；洗牌碰不到本组已抽出的牌。显现 / 入手在 WHEN 之后。
	if not mutator.enter_transit(card_id, inv_id):
		return {"collected": false, "defeated": false}
	DrawInvestigatorComposition.append_pending(memory, inv_id, card_id)
	return {"collected": true, "defeated": false, "card_id": card_id}


static func settle_encounter_package(
	game_ctx: GameContext,
	inv_id: StringName,
	card_id: StringName,
	catalog: SequenceCatalog
) -> Dictionary:
	var result: Dictionary = {}
	if catalog != null and catalog.has_flow(&"seq.encounter.resolve_card"):
		result = catalog.nest(
			game_ctx,
			&"seq.encounter.resolve_card",
			{"drawer_id": inv_id, "card_id": card_id, "already_drawn_when": true}
		)
	else:
		result = DrawEncounterFlow.resolve_card(
			game_ctx, inv_id, card_id, true, true
		)
	var memory := game_ctx.memory
	if memory != null:
		for failed_id in result.get("spawn_failed_discards", []):
			DrawInvestigatorComposition.append_spawn_failed(
				memory, inv_id, failed_id as StringName
			)
	return result


static func resolve_empty_piles_defeated(game_ctx: GameContext, inv_id: StringName) -> Dictionary:
	## 空库+空弃 → 立即击败并受 1 点精神创伤（Grimoire）。
	if game_ctx != null and game_ctx.state != null:
		var inv := game_ctx.state.registry.get_investigator(inv_id)
		if inv != null:
			inv.mental_trauma += 1
	return DefeatFlow.defeat_investigator_effect(game_ctx, inv_id)
