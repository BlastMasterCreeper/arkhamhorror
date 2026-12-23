class_name DrawEncounterFlow
extends RefCounted

## seq.draw.encounter · 抽取步骤 + 卡牌结算队列。关键词消费经 KeywordConsumer nest。


static func run(
	game_ctx: GameContext,
	drawer_id: StringName,
	amount: int = 1
) -> Dictionary:
	if game_ctx == null or game_ctx.mutator == null:
		return _fail("invalid_context")
	if amount <= 0:
		amount = 1
	var frame := EncounterResolutionFrame.create(drawer_id)
	game_ctx.memory.push_encounter_frame(frame)
	## 可拆 G1：第一张 nest `seq.draw.encounter.g1_draw`（01565 Ward）。
	## 其余张内联 collect；中途空库洗弃，已进过渡区的牌不回库。
	var collected: Array[StringName] = []
	var first := true
	while collected.size() < amount:
		var collect: Dictionary
		if first:
			collect = _nest_g1_draw(game_ctx, frame, drawer_id)
			first = false
		else:
			collect = DrawEncounterSubflowHandlers.collect_one_step(game_ctx, frame)
		if collect.get("rules_gap", false):
			if collected.is_empty():
				game_ctx.memory.pop_encounter_frame()
				return _fail("encounter_piles_empty")
			break
		if not collect.get("collected", false):
			if collected.is_empty():
				game_ctx.memory.pop_encounter_frame()
				return {
					"ok": true,
					"drawer_id": drawer_id,
					"cards": [] as Array[StringName],
					"surge_depth": 0,
					"revelations": [] as Array[StringName],
					"spawn_failed_discards": [] as Array[StringName],
					"shuffles": frame.shuffles,
					"shuffled": frame.shuffles > 0,
				}
			break
		collected.append(collect.get("card_id", &"") as StringName)
	if collected.size() == 1 and amount == 1:
		return _finish_single_card_draw(game_ctx, frame, drawer_id, collected[0])
	return _finish_simultaneous_draw(game_ctx, frame, drawer_id, collected)


static func _finish_single_card_draw(
	game_ctx: GameContext,
	frame: EncounterResolutionFrame,
	drawer_id: StringName,
	card_id: StringName
) -> Dictionary:
	frame.current_card_id = card_id
	var body := _resolve_one_card(game_ctx, frame, drawer_id, card_id)
	var resolved_cards: Array[StringName] = [card_id]
	frame.append_resolved(card_id)
	var revelations: Array[StringName] = []
	var spawn_failed_discards: Array[StringName] = []
	for rev_id in body.get("revelations", []):
		revelations.append(rev_id as StringName)
	for failed_id in body.get("spawn_failed_discards", []):
		spawn_failed_discards.append(failed_id as StringName)
	var kw := KeywordConsumer.consume_after_drawn_card(game_ctx, drawer_id, card_id)
	for nested_id in kw.get("cards", []):
		resolved_cards.append(nested_id as StringName)
	for rev_id in kw.get("revelations", []):
		revelations.append(rev_id as StringName)
	for failed_id in kw.get("spawn_failed_discards", []):
		spawn_failed_discards.append(failed_id as StringName)
	frame.surge_depth = int(kw.get("surge_depth", 0))
	var shuffles := frame.shuffles + int(kw.get("shuffles", 0))
	game_ctx.memory.pop_encounter_frame()
	return {
		"ok": true,
		"drawer_id": drawer_id,
		"cards": resolved_cards,
		"surge_depth": frame.surge_depth,
		"revelations": revelations,
		"spawn_failed_discards": spawn_failed_discards,
		"shuffles": shuffles,
		"shuffled": shuffles > 0,
	}


static func _finish_simultaneous_draw(
	game_ctx: GameContext,
	frame: EncounterResolutionFrame,
	drawer_id: StringName,
	collected: Array[StringName]
) -> Dictionary:
	for card_id in collected:
		var def_id := _definition_id(game_ctx, card_id)
		_reveal_encounter_drawn(game_ctx, card_id, drawer_id, def_id)
	## 同时抽出：一组一次 WHEN，牌都在过渡区。
	_offer_draw_slot(game_ctx, AhcEnums.SequencePhase.WHEN)
	var resolved_cards: Array[StringName] = []
	var revelations: Array[StringName] = []
	var spawn_failed_discards: Array[StringName] = []
	for card_id in collected:
		frame.current_card_id = card_id
		var body := _resolve_one_card(
			game_ctx, frame, drawer_id, card_id, true, true
		)
		resolved_cards.append(card_id)
		frame.append_resolved(card_id)
		for rev_id in body.get("revelations", []):
			revelations.append(rev_id as StringName)
		for failed_id in body.get("spawn_failed_discards", []):
			spawn_failed_discards.append(failed_id as StringName)
	var surge_depth := 0
	var extra_shuffles := 0
	for card_id in collected:
		var kw := KeywordConsumer.consume_after_drawn_card(game_ctx, drawer_id, card_id)
		for nested_id in kw.get("cards", []):
			resolved_cards.append(nested_id as StringName)
		for rev_id in kw.get("revelations", []):
			revelations.append(rev_id as StringName)
		for failed_id in kw.get("spawn_failed_discards", []):
			spawn_failed_discards.append(failed_id as StringName)
		surge_depth += int(kw.get("surge_depth", 0))
		extra_shuffles += int(kw.get("shuffles", 0))
	frame.surge_depth = surge_depth
	var shuffles := frame.shuffles + extra_shuffles
	game_ctx.memory.pop_encounter_frame()
	return {
		"ok": true,
		"drawer_id": drawer_id,
		"cards": resolved_cards,
		"surge_depth": frame.surge_depth,
		"revelations": revelations,
		"spawn_failed_discards": spawn_failed_discards,
		"shuffles": shuffles,
		"shuffled": shuffles > 0,
	}


## Catalog resolve for `seq.draw.encounter.g1_draw`：collect 后开同时拍（would / when）。
## Params may carry `frame` (EncounterResolutionFrame) from `_nest_g1_draw`.
static func resolve_g1_draw_step(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var frame: EncounterResolutionFrame = params.get("frame")
	var collect := DrawEncounterSubflowHandlers.collect_one_step(game_ctx, frame)
	if collect.get("collected", false) and game_ctx != null and game_ctx.sequences != null:
		var card_id: StringName = collect.get("card_id", &"")
		if frame != null:
			frame.current_card_id = card_id
		## Subject on G1 frame so `(g1_draw, when 拍)` Cond 可读 treachery/weakness。
		game_ctx.sequences.patch_trigger_payload({"card_id": card_id, "subject": card_id})
	## 已知 subject 后开同时拍（01565 用语 would，与 when 同一同时拍）。
	_offer_draw_slot(game_ctx, AhcEnums.SequencePhase.WHEN)
	return collect


static func _nest_g1_draw(
	game_ctx: GameContext,
	frame: EncounterResolutionFrame,
	drawer_id: StringName
) -> Dictionary:
	if (
		game_ctx != null
		and game_ctx.sequence_catalog != null
		and game_ctx.sequence_catalog.has_flow(&"seq.draw.encounter.g1_draw")
	):
		return game_ctx.sequence_catalog.nest(
			game_ctx,
			&"seq.draw.encounter.g1_draw",
			{"drawer_id": drawer_id, "frame": frame}
		)
	## Catalog 缺省时退回内联（测试旁路）。
	return resolve_g1_draw_step(game_ctx, {"frame": frame, "drawer_id": drawer_id})


## 已持有 card_id：进入 limbo 后走遭遇侧能力体系（与抽遭遇库后的卡面结算同体）。
## 入口含：调查员库抽出的 enemy/treachery、setup、弃牌再结算等——按能力包，非来源重定向。
## `as_drawn=false`：Act/Agenda b 面遭遇类型等——进场/显现同抽取规则，但**不**视为已抽取（FAQ）。
static func resolve_card(
	game_ctx: GameContext,
	drawer_id: StringName,
	card_id: StringName,
	as_drawn: bool = true,
	already_drawn_when: bool = false
) -> Dictionary:
	if game_ctx == null or game_ctx.mutator == null or card_id == &"":
		return _fail("invalid_card")
	var frame := game_ctx.memory.peek_encounter_frame()
	var pushed_frame := false
	if frame == null:
		frame = EncounterResolutionFrame.create(drawer_id)
		game_ctx.memory.push_encounter_frame(frame)
		pushed_frame = true
	frame.current_card_id = card_id
	var card := game_ctx.state.registry.get_card(card_id) if game_ctx.state != null else null
	## 抽牌默认入手：卡先在过渡区；显现在过渡区结算，未改道则入手。G4 可再改道。setup / 弃牌再结算亦进过渡区。
	if card == null or card.zone != AhcEnums.Zone.TRANSIT:
		game_ctx.mutator.enter_transit(card_id, drawer_id)
	var body := _resolve_one_card(
		game_ctx, frame, drawer_id, card_id, as_drawn, already_drawn_when
	)
	if pushed_frame:
		game_ctx.memory.pop_encounter_frame()
	return _resolve_card_result(game_ctx, drawer_id, card_id, as_drawn, body)


static func _resolve_one_card(
	game_ctx: GameContext,
	frame: EncounterResolutionFrame,
	drawer_id: StringName,
	card_id: StringName,
	as_drawn: bool = true,
	already_drawn_when: bool = false
) -> Dictionary:
	var def_id := _definition_id(game_ctx, card_id)
	var outcome := {"revelations": [], "spawn_failed_discards": []}
	if not as_drawn:
		## FAQ：密谋/场景翻到遭遇类型背面 — 进场+显现，不触发 when-drawn。
		## 已翻到 Face B；只写 ALL，禁止 reveal_to_all（会把 face 打回 A）。
		_ensure_transit_for_settlement(game_ctx, drawer_id, card_id)
		if game_ctx.mutator != null:
			FaceVisibilitySync.write_all(game_ctx.mutator, card_id)
		return _run_priority_queue(game_ctx, frame, drawer_id, card_id, def_id, as_drawn)
	_reveal_encounter_drawn(game_ctx, card_id, drawer_id, def_id)
	_emit_encounter_card_drawn(game_ctx, drawer_id, card_id)
	if not already_drawn_when:
		## SPLIT WHEN：抽取步骤完成（过渡区）；显现于入手完成前，G4 可再改道。
		_offer_draw_slot(game_ctx, AhcEnums.SequencePhase.WHEN)
	_ensure_transit_for_settlement(game_ctx, drawer_id, card_id)
	if game_ctx.sequences != null:
		var trigger := TriggeringCondition.encounter_card_drawn(drawer_id, card_id)
		game_ctx.sequences.nest(
			trigger,
			func() -> void:
				var result := _run_priority_queue(
					game_ctx, frame, drawer_id, card_id, def_id, as_drawn
				)
				outcome.merge(result, true)
		)
	else:
		outcome = _run_priority_queue(
			game_ctx, frame, drawer_id, card_id, def_id, as_drawn
		)
	return outcome


static func _ensure_transit_for_settlement(
	game_ctx: GameContext,
	drawer_id: StringName,
	card_id: StringName
) -> void:
	if game_ctx == null or game_ctx.mutator == null or game_ctx.state == null:
		return
	var card := game_ctx.state.registry.get_card(card_id)
	if card != null and card.zone != AhcEnums.Zone.TRANSIT:
		game_ctx.mutator.enter_transit(card_id, drawer_id)


static func _resolve_card_result(
	game_ctx: GameContext,
	drawer_id: StringName,
	card_id: StringName,
	as_drawn: bool,
	body: Dictionary
) -> Dictionary:
	var revelations: Array[StringName] = []
	var spawn_failed_discards: Array[StringName] = []
	for rev_id in body.get("revelations", []):
		revelations.append(rev_id as StringName)
	for failed_id in body.get("spawn_failed_discards", []):
		spawn_failed_discards.append(failed_id as StringName)
	var surged := false
	if as_drawn:
		var kw := KeywordConsumer.consume_after_drawn_card(game_ctx, drawer_id, card_id)
		for rev_id in kw.get("revelations", []):
			revelations.append(rev_id as StringName)
		for failed_id in kw.get("spawn_failed_discards", []):
			spawn_failed_discards.append(failed_id as StringName)
		surged = bool(kw.get("surged", false))
	return {
		"ok": true,
		"drawer_id": drawer_id,
		"card_id": card_id,
		"as_drawn": as_drawn,
		"should_surge": surged,
		"revelations": revelations,
		"spawn_failed_discards": spawn_failed_discards,
	}


static func _offer_draw_slot(game_ctx: GameContext, phase: AhcEnums.SequencePhase) -> void:
	if game_ctx == null or game_ctx.sequences == null:
		return
	game_ctx.sequences.offer_slot(phase)


static func _reveal_encounter_drawn(
	game_ctx: GameContext,
	card_id: StringName,
	drawer_id: StringName,
	def_id: StringName
) -> void:
	if game_ctx == null or game_ctx.mutator == null:
		return
	if CardRegistry.is_hidden(def_id):
		game_ctx.mutator.hide_from_all(card_id)  # 隐私 · E2 不公开
		return
	game_ctx.mutator.reveal_to_all(card_id)


static func _emit_encounter_card_drawn(
	game_ctx: GameContext,
	drawer_id: StringName,
	card_id: StringName
) -> void:
	if game_ctx.timing == null:
		return
	game_ctx.timing.emit_timing(
		&"encounter_card_drawn",
		{"drawer_id": drawer_id, "card_id": card_id}
	)


static func _run_priority_queue(
	game_ctx: GameContext,
	frame: EncounterResolutionFrame,
	drawer_id: StringName,
	card_id: StringName,
	def_id: StringName,
	as_drawn: bool = true
) -> Dictionary:
	var outcome := {"revelations": [], "spawn_failed_discards": []}
	var ctx := {
		"game_ctx": game_ctx,
		"frame": frame,
		"drawer_id": drawer_id,
		"card_id": card_id,
		"def_id": def_id,
		"as_drawn": as_drawn,
		"outcome": outcome,
	}
	var steps: Array[Dictionary] = [
		{
			"priority": EncounterDrawPriority.PERIL_REGISTER,
			"fn": _step_peril_register.bind(ctx),
		},
		{
			"priority": EncounterDrawPriority.REVELATION,
			"fn": _step_revelation.bind(ctx),
		},
		{
			"priority": EncounterDrawPriority.G4_TYPE_RESOLVE,
			"fn": _step_g4_resolve.bind(ctx),
		},
		{
			"priority": EncounterDrawPriority.AFTER_CARD,
			"fn": _step_after_card.bind(ctx),
		},
	]
	steps.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a.get("priority", 0)) > int(b.get("priority", 0))
	)
	for step in steps:
		var fn: Callable = step.get("fn", Callable())
		if fn.is_valid():
			fn.call()
	return outcome


static func _step_peril_register(ctx: Dictionary) -> void:
	var game_ctx: GameContext = ctx.get("game_ctx")
	var drawer_id: StringName = ctx.get("drawer_id", &"")
	var card_id: StringName = ctx.get("card_id", &"")
	var def_id: StringName = ctx.get("def_id", &"")
	EncounterPeril.register_if_peril(
		game_ctx,
		drawer_id,
		card_id,
		CardRegistry.has_keyword(def_id, &"peril")
	)


static func _step_revelation(ctx: Dictionary) -> void:
	var game_ctx: GameContext = ctx.get("game_ctx")
	var drawer_id: StringName = ctx.get("drawer_id", &"")
	var card_id: StringName = ctx.get("card_id", &"")
	var outcome: Dictionary = ctx.get("outcome", {})
	if game_ctx == null or game_ctx.card_abilities == null:
		return
	## 抽牌默认入手：when 之后走共用 `seq.enter_hand`（过渡区显现，未改道则入手完成）。G4 可再改道。
	if (
		game_ctx.sequence_catalog == null
		or not game_ctx.sequence_catalog.has_flow(&"seq.enter_hand")
	):
		push_error("DrawEncounterFlow: seq.enter_hand missing; vacuum refused")
		return
	var nest_result := game_ctx.sequence_catalog.nest(
		game_ctx,
		&"seq.enter_hand",
		{
			"drawer_id": drawer_id,
			"controller_id": drawer_id,
			"card_id": card_id,
			"card_ids": [card_id],
			"provenance_flow_id": &"seq.enter_hand",
		}
	)
	if nest_result.get("resolved", false):
		(outcome.get("revelations", []) as Array).append(card_id)


static func _hidden_enemy_skips_spawn(card: CardInstance, def_id: StringName) -> bool:
	## 隐私 enemy 在手：Framework 默认 spawn 会离手，违反「仅卡面能力可离手」→ G4 跳过。
	if card == null or not CardRegistry.is_hidden(def_id):
		return false
	return card.zone == AhcEnums.Zone.HAND or card.is_hidden


static func _nest_encounter_spawn(
	game_ctx: GameContext,
	drawer_id: StringName,
	card_id: StringName,
	outcome: Dictionary
) -> void:
	if game_ctx == null:
		return
	if (
		game_ctx.sequence_catalog != null
		and game_ctx.sequence_catalog.has_flow(&"seq.encounter.spawn")
	):
		var nest_result := game_ctx.sequence_catalog.nest(
			game_ctx,
			&"seq.encounter.spawn",
			{"drawer_id": drawer_id, "card_id": card_id}
		)
		if nest_result.get("discarded", false):
			(outcome.get("spawn_failed_discards", []) as Array).append(card_id)
		return
	if game_ctx.enemy != null:
		var result := game_ctx.enemy.spawn_from_encounter_draw(game_ctx, card_id, drawer_id)
		if result.get("discarded", false):
			(outcome.get("spawn_failed_discards", []) as Array).append(card_id)


static func _step_g4_resolve(ctx: Dictionary) -> void:
	var game_ctx: GameContext = ctx.get("game_ctx")
	var drawer_id: StringName = ctx.get("drawer_id", &"")
	var card_id: StringName = ctx.get("card_id", &"")
	var def_id: StringName = ctx.get("def_id", &"")
	EncounterPeril.unregister_for_card(game_ctx, card_id)
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null:
		return
	## Face B + back_card_type：按背面遭遇类型路由（act/agenda 翻面）。
	var ctype := CardRegistry.card_type_of(card)
	if ctype == &"":
		ctype = CardRegistry.card_type(def_id)
	if ctype == &"enemy":
		if _hidden_enemy_skips_spawn(card, def_id):
			return
		_nest_encounter_spawn(game_ctx, drawer_id, card_id, ctx.get("outcome", {}))
		return
	if card.is_hidden and card.zone == AhcEnums.Zone.HAND:
		return  # 隐私 treachery · Framework 不得离手 → 跳过
	## 显现已入场 / 附着 / 地点区 → G4 不再改道。入手是抽牌默认落点，不是跳过条件。
	if (
		card.zone == AhcEnums.Zone.PLAY_AREA
		or card.zone == AhcEnums.Zone.ATTACHED
		or card.zone == AhcEnums.Zone.LOCATION_AREA
	):
		return
	## 地点：常靠显现入场；若仍在手/过渡区 → Framework 默认进场（非弃牌）。
	if ctype == &"location":
		_put_drawn_location_into_play(game_ctx, card_id, def_id)
		return
	## 玩家弱点：显现未改道则留在手牌；G4 不按遭遇诡计弃置。
	if CardRegistry.is_weakness(def_id):
		return
	## 抽牌未改道：遭遇诡计留在手牌。Cancel 显现（FAQ）仍弃置。
	## 非抽取结算（翻面 as_drawn=false）仍收尾弃置。
	var as_drawn := bool(ctx.get("as_drawn", true))
	var cancelled := (
		game_ctx.memory != null
		and game_ctx.memory.is_sequence_cancelled(&"seq.enter_hand", {"card_id": card_id})
	)
	if as_drawn and not cancelled:
		return
	_discard_g4_leftover(game_ctx, card, drawer_id)


static func _discard_g4_leftover(
	game_ctx: GameContext,
	card: CardInstance,
	drawer_id: StringName
) -> void:
	if game_ctx == null or game_ctx.mutator == null or card == null:
		return
	var card_id := card.id.instance_id
	if card.zone == AhcEnums.Zone.TRANSIT:
		game_ctx.mutator.finalize_transit_discard(card_id, drawer_id)
		return
	if card.zone == AhcEnums.Zone.LIMBO:
		game_ctx.mutator.finalize_limbo_discard(card_id, drawer_id)
		return
	if card.zone != AhcEnums.Zone.HAND:
		return
	match CardRegistry.limbo_discard_pile(card.id.definition_id, card.face):
		&"encounter_discard":
			game_ctx.mutator.discard_to_slot(card_id, CardSlot.encounter_discard_top())
		_:
			game_ctx.mutator.discard_to_slot(card_id, CardSlot.discard_top(drawer_id))


static func _put_drawn_location_into_play(
	game_ctx: GameContext,
	card_id: StringName,
	def_id: StringName
) -> void:
	if game_ctx == null or game_ctx.state == null:
		return
	var loc := game_ctx.state.registry.get_location(def_id)
	if loc == null:
		loc = LocationState.new()
		loc.id = def_id
		loc.shroud = CardRegistry.location_shroud(def_id)
		game_ctx.state.registry.register_location(loc)
	if not loc.revealed:
		LocationEnterRules.reveal_and_place_clues(
			game_ctx, {"location_id": def_id}
		)
	var card := game_ctx.state.registry.get_card(card_id)
	if card != null:
		if card.zone == AhcEnums.Zone.HAND:
			var holder := game_ctx.state.registry.get_investigator(card.controller_id)
			if holder != null:
				holder.hand.erase(card_id)
		card.zone = AhcEnums.Zone.LOCATION_AREA
		card.owner_id = &"encounter"
		card.controller_id = &"encounter"
		if game_ctx.mutator != null:
			game_ctx.mutator.clear_from_transit(card_id)
			FaceVisibilitySync.after_location_reveal(game_ctx.mutator, card_id)
	ScenarioDeckSetup.install_triggered_abilities(game_ctx, card_id)
	if game_ctx.log != null:
		game_ctx.log.log(
			AhcEnums.LogCategory.SCENARIO,
			"location:drawn_into_play",
			{"card_id": card_id, "location_id": def_id, "clues": loc.clues}
		)


static func _step_after_card(ctx: Dictionary) -> void:
	var game_ctx: GameContext = ctx.get("game_ctx")
	var drawer_id: StringName = ctx.get("drawer_id", &"")
	var card_id: StringName = ctx.get("card_id", &"")
	if game_ctx == null or game_ctx.timing == null:
		return
	game_ctx.timing.emit_timing(
		&"after_encounter_card_resolved",
		{"drawer_id": drawer_id, "card_id": card_id}
	)


static func _definition_id(game_ctx: GameContext, card_id: StringName) -> StringName:
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null:
		return &""
	return card.id.definition_id


static func resolve_encounter_card_tail(
	game_ctx: GameContext,
	drawer_id: StringName,
	card_id: StringName
) -> Dictionary:
	## G3 显现 + G4 finalize + AFTER（不含关键词消费）。
	var def_id := _definition_id(game_ctx, card_id)
	var frame := game_ctx.memory.peek_encounter_frame() if game_ctx.memory != null else null
	if frame == null and game_ctx.memory != null:
		frame = EncounterResolutionFrame.create(drawer_id)
		game_ctx.memory.push_encounter_frame(frame)
	var outcome := {"revelations": [], "spawn_failed_discards": []}
	var ctx := {
		"game_ctx": game_ctx,
		"frame": frame,
		"drawer_id": drawer_id,
		"card_id": card_id,
		"def_id": def_id,
		"as_drawn": true,
		"outcome": outcome,
	}
	_step_revelation(ctx)
	_step_g4_resolve(ctx)
	_step_after_card(ctx)
	return outcome


static func _fail(error: String) -> Dictionary:
	return {
		"ok": false,
		"error": error,
		"cards": [],
		"surge_depth": 0,
		"revelations": [],
		"spawn_failed_discards": [],
		"shuffles": 0,
		"shuffled": false,
	}
