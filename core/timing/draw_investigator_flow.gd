class_name DrawInvestigatorFlow
extends RefCounted

## 调查员抽牌：D1 内联 collect + L1 Composition 批量 D2/D3。


static func run(game_ctx: GameContext, inv_id: StringName, amount: int) -> Dictionary:
	if game_ctx == null or game_ctx.mutator == null:
		return _fail_result()
	return _run_core(game_ctx, inv_id, amount)


## 仅供 dry-run / GameSimulator（无 Catalog、无堆栈）。
## 生产路径必须走 `DrawInvestigatorService.draw_cards` → `seq.draw.investigator`。
static func run_mutator_only(mutator: StateMutator, inv_id: StringName, amount: int) -> Dictionary:
	var inv := mutator.state().registry.get_investigator(inv_id)
	if inv == null:
		return _fail_result()
	if amount <= 0:
		return _empty_result()
	var memory := RulesMemory.new()
	var ctx := GameContext.new()
	ctx.mutator = mutator
	ctx.memory = memory
	## 故意不绑 composition / sequences：走 L0 旁路，避免误触 I2 execute 守卫。
	return _run_core(ctx, inv_id, amount)


static func _run_core(game_ctx: GameContext, inv_id: StringName, amount: int) -> Dictionary:
	var mutator := game_ctx.mutator
	var executor := game_ctx.composition
	var memory := game_ctx.memory
	var catalog := game_ctx.sequence_catalog
	var inv := mutator.state().registry.get_investigator(inv_id)
	if inv == null:
		return _fail_result()
	if amount <= 0:
		return _empty_result()
	DrawInvestigatorComposition.init_draw_state(memory, inv_id)
	## 抽牌同时拍推迟到抽取步骤完成；此处开 would / when / if / at。结算只留给入手等效果落下。
	while DrawInvestigatorComposition.draw_slots_filled(memory, inv_id) < amount:
		var collect := DrawSubflowHandlers.collect_one_step(game_ctx, inv_id, catalog)
		if collect.get("defeated", false):
			return _result_from_memory(memory, inv_id, true)
		if not collect.get("collected", false):
			if mutator.discard_is_empty(inv_id):
				return _result_from_memory(memory, inv_id, true)
			continue
	var drawn := DrawInvestigatorComposition.pending_cards(memory, inv_id)
	if executor != null:
		executor.execute(DrawInvestigatorComposition.reveal_batch(inv_id, drawn))
	else:
		for card_id in drawn:
			mutator.reveal_to_controller(card_id, inv_id)
	## SPLIT WHEN：抽取步骤完成，牌在过渡区；显现 / 入手在 bootstrap 返回后。
	_offer_draw_slot(game_ctx, AhcEnums.SequencePhase.WHEN)
	## dry-run 无 Catalog：WHEN 之后直接完成入手，避免牌停在过渡区。
	if catalog == null:
		_finish_mutator_only_enter(game_ctx, inv_id, drawn)
	return _result_from_memory(memory, inv_id, false)


static func _finish_mutator_only_enter(
	game_ctx: GameContext,
	inv_id: StringName,
	drawn: Array
) -> void:
	if game_ctx == null or game_ctx.mutator == null:
		return
	for raw in drawn:
		var card_id := raw as StringName
		if CardAbilityPackage.uses_encounter_package(game_ctx, card_id):
			DrawEncounterFlow.resolve_card(game_ctx, inv_id, card_id, true, true)
			continue
		game_ctx.mutator.commit_enter_hand(card_id, inv_id)
		var card := game_ctx.mutator.state().registry.get_card(card_id)
		if card != null and card.zone == AhcEnums.Zone.TRANSIT:
			game_ctx.mutator.finalize_transit_discard(card_id, inv_id)


static func _offer_draw_slot(game_ctx: GameContext, phase: AhcEnums.SequencePhase) -> void:
	if game_ctx == null or game_ctx.sequences == null:
		return
	game_ctx.sequences.offer_slot(phase)


static func _result_from_memory(memory: RulesMemory, inv_id: StringName, defeated: bool) -> Dictionary:
	var drawn := DrawInvestigatorComposition.merged_drawn_cards(memory, inv_id)
	var shuffles := int(memory.get_referent(inv_id, DrawInvestigatorComposition.SHUFFLES_KEY)) if memory else 0
	var horror := int(memory.get_referent(inv_id, DrawInvestigatorComposition.HORROR_KEY)) if memory else 0
	var spawn_failed := (
		DrawInvestigatorComposition.spawn_failed_discards(memory, inv_id)
		if memory
		else [] as Array[StringName]
	)
	return _result(drawn, shuffles, horror, defeated, spawn_failed)


static func _fail_result() -> Dictionary:
	return {
		"ok": false,
		"error": "unknown_investigator",
		"drawn": [],
		"drew": false,
		"shuffled": false,
		"shuffles": 0,
		"horror_taken": 0,
		"defeated": false,
	}


static func _empty_result() -> Dictionary:
	return _result([], 0, 0, false)


static func _result(
	drawn: Array[StringName],
	shuffles: int,
	horror_taken: int,
	defeated: bool,
	spawn_failed_discards: Array[StringName] = []
) -> Dictionary:
	return {
		"ok": true,
		"drawn": drawn.duplicate(),
		"drew": not drawn.is_empty(),
		"shuffled": shuffles > 0,
		"shuffles": shuffles,
		"horror_taken": horror_taken,
		"defeated": defeated,
		"spawn_failed_discards": spawn_failed_discards.duplicate(),
	}
