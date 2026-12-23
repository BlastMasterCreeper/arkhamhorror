class_name SequenceCatalogBootstrap
extends RefCounted


static func register_builtin(
	catalog: SequenceCatalog,
	mutator: StateMutator,
	card_abilities: CardAbilityService
) -> void:
	_register_flows(catalog, mutator, card_abilities)


static func _register_flows(
	catalog: SequenceCatalog,
	mutator: StateMutator,
	card_abilities: CardAbilityService
) -> void:
	catalog.register_nest_batch(
		&"seq.enter_hand",
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return _nest_enter_hand_revelations(game_ctx, params, card_abilities)
	)
	catalog.register_run(
		&"seq.draw.empty_piles_defeated",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", &"")
			return TriggeringCondition.draw_empty_piles_defeated(inv_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			var inv_id: StringName = params.get("inv_id", &"")
			return DrawSubflowHandlers.resolve_empty_piles_defeated(game_ctx, inv_id)
	)
	catalog.register_run(
		&"seq.draw.encounter",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get("drawer_id", &"")
			return TriggeringCondition.draw_encounter(drawer_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			var drawer_id: StringName = params.get("drawer_id", &"")
			if drawer_id == &"":
				drawer_id = params.get("controller_id", params.get("inv_id", &""))
			var amount: int = int(params.get("amount", 1))
			return DrawEncounterFlow.run(game_ctx, drawer_id, amount),
		true ## SPLIT：同时拍推迟到抽取完成；G1 另开同时拍（01565 用语 would）
	)
	## 可拆遭遇抽取步（平行 skill_test.st_*）：hook 挂 g1_draw 等，非整段信封。
	catalog.register_run(
		&"seq.draw.encounter.g1_draw",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get("drawer_id", &"")
			return TriggeringCondition.custom(
				&"draw_encounter_g1", drawer_id, [&"draw_encounter", &"g1_draw"]
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return DrawEncounterFlow.resolve_g1_draw_step(game_ctx, params),
		false,
		true ## no_envelope_slot：砖边界开 when 拍（已知 subject）
	)
	catalog.register_run(
		&"seq.draw.encounter.g2_peril",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get("drawer_id", &"")
			return TriggeringCondition.custom(
				&"draw_encounter_g2", drawer_id, [&"draw_encounter", &"g2_peril"]
			),
		func(_game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return {"ok": true}
	)
	catalog.register_run(
		&"seq.draw.encounter.g4_resolve",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get("drawer_id", &"")
			return TriggeringCondition.custom(
				&"draw_encounter_g4", drawer_id, [&"draw_encounter", &"g4_resolve"]
			),
		func(_game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return {"ok": true}
	)
	catalog.register_run(
		&"seq.draw.investigator.d1_collect",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", &"")
			return TriggeringCondition.custom(
				&"draw_investigator_d1", inv_id, [&"draw_investigator", &"d1_collect"]
			),
		func(_game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return {"ok": true},
		false,
		true
	)
	catalog.register_run(
		&"seq.draw.investigator.d2_reveal",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", &"")
			return TriggeringCondition.custom(
				&"draw_investigator_d2", inv_id, [&"draw_investigator", &"d2_reveal"]
			),
		func(_game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return {"ok": true}
	)
	catalog.register_run(
		&"seq.draw.investigator.d3_enter_hand",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", &"")
			return TriggeringCondition.custom(
				&"draw_investigator_d3", inv_id, [&"draw_investigator", &"d3_enter_hand"]
			),
		func(_game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return {"ok": true}
	)
	## 已持有实例 → 遭遇侧能力体系（与抽库后卡面结算同体；非来源重定向）。
	## `as_drawn=false`：Act/Agenda 遭遇类型背面等 — 进场/显现，不触发 when-drawn。
	catalog.register_run(
		&"seq.encounter.resolve_card",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get("drawer_id", &"")
			var card_id: StringName = params.get("card_id", &"")
			return TriggeringCondition.encounter_resolve_card(drawer_id, card_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			var drawer_id: StringName = params.get("drawer_id", &"")
			var card_id: StringName = params.get("card_id", &"")
			var as_drawn: bool = bool(params.get("as_drawn", true))
			var already_drawn_when: bool = bool(params.get("already_drawn_when", false))
			return DrawEncounterFlow.resolve_card(
				game_ctx, drawer_id, card_id, as_drawn, already_drawn_when
			)
	)
	catalog.register_run(
		&"seq.encounter.revelation",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get("drawer_id", &"")
			var card_id: StringName = params.get("card_id", &"")
			return TriggeringCondition.encounter_revelation(drawer_id, card_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return _resolve_encounter_revelation(game_ctx, params, card_abilities)
	)
	catalog.register_run(
		&"seq.encounter.spawn",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get("drawer_id", &"")
			var card_id: StringName = params.get("card_id", &"")
			var from_hand: bool = bool(params.get("from_hand", false))
			return TriggeringCondition.encounter_spawn(drawer_id, card_id, &"after_encounter_spawn", from_hand),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return _resolve_encounter_spawn(game_ctx, params)
	)
	catalog.register_run(
		&"seq.draw.investigator",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", &"")
			var amount: int = int(params.get("amount", 1))
			var source_tags: Array = params.get("source_tags", [])
			var tags: Array[StringName] = [&"draw_investigator"]
			for tag in source_tags:
				tags.append(tag as StringName)
			return TriggeringCondition.draw_investigator(inv_id, amount, tags),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return _resolve_draw_investigator(game_ctx, params, mutator, catalog),
		true ## SPLIT：when 拍在抽取砖完成边界 emit
	)
	## M4：正式 id = seq.effect.gain_resource；旧 id 保留为别名。
	var gain_build := func(params: Dictionary) -> TriggeringCondition:
		var controller_id: StringName = params.get("controller_id", &"")
		var source_tags: Array = params.get("source_tags", [])
		var tags: Array[StringName] = []
		for tag in source_tags:
			tags.append(tag as StringName)
		return TriggeringCondition.gain_resource(controller_id, tags)
	var gain_resolve := func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
		return _resolve_gain_resource(game_ctx, params, mutator)
	catalog.register_run(&"seq.effect.gain_resource", gain_build, gain_resolve)
	catalog.register_run(&"seq.gain_resource", gain_build, gain_resolve)
	_register_keyword_flows(catalog)
	_register_interrupt_flows(catalog)
	_register_replace_flows(catalog)
	_register_action_flows(catalog)
	_register_skill_test_flows(catalog)
	_register_chaos_flows(catalog)
	_register_mythos_flows(catalog)
	_register_act_agenda_back_flows(catalog)
	_register_enemy_flows(catalog)
	_register_effect_flows(catalog)


static func _register_effect_flows(catalog: SequenceCatalog) -> void:
	## 广义区划迁移（进场/离场 = 过滤别名；非效果）。
	catalog.register_run(
		&"seq.zone.move",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.zone_move(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ZoneMoveFlow.run(game_ctx, params)
	)
	## G3：搜寻（单条；区域/顶 N/过滤/是否取出 → params）。
	catalog.register_run(
		&"seq.effect.search",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.search(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return SearchFlow.run(game_ctx, params)
	)
	## G2：横置 / 重整（平放区卡牌与在场敌人）。
	catalog.register_run(
		&"seq.effect.exhaust",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.exhaust(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ExhaustReadyFlow.exhaust(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.ready",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.ready(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ExhaustReadyFlow.ready(game_ctx, params)
	)
	## 躲避效果核（横置∥脱离同时组）；≠ 行动外壳 seq.action.evade。
	catalog.register_run(
		&"seq.effect.evade",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.evade_effect(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EvadeFlow.resolve(game_ctx, params)
	)
	## 封印 / 释放混乱标记（Domain；Premonition 等）。
	catalog.register_run(
		&"seq.effect.seal",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.seal(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return SealFlow.seal(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.release_seal",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.release_seal(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return SealFlow.release(game_ctx, params)
	)
	## 狭义移动核：调查员 / 敌人 / 地点附属 / 地点标记；行动与卡面 nest 共用。
	var move_build := func(params: Dictionary) -> TriggeringCondition:
		return TriggeringCondition.move(params)
	var move_resolve := func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
		return MoveFlow.run(game_ctx, params)
	catalog.register_run(&"seq.effect.move", move_build, move_resolve)
	## 规则自带：揭示地点 + 首次放线索（调查员进入未揭示时 nest）。
	catalog.register_run(
		&"seq.effect.reveal_location",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.reveal_location(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return LocationEnterRules.reveal_and_place_clues(game_ctx, params)
	)
	## 旧 id 别名（敌人卡面 nest）；resolve 强制 subject_kind=enemy。
	catalog.register_run(
		&"seq.enemy.move",
		func(params: Dictionary) -> TriggeringCondition:
			var p := params.duplicate()
			p["subject_kind"] = MoveFlow.SUBJECT_ENEMY
			return TriggeringCondition.move(p),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			var p := params.duplicate()
			p["subject_kind"] = MoveFlow.SUBJECT_ENEMY
			if not p.has("destination_id") and p.has("target_location"):
				p["destination_id"] = p["target_location"]
			return MoveFlow.run(game_ctx, p)
	)
	catalog.register_run(
		&"seq.effect.discover_clue",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.discover_clue_from_params(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return DiscoverClueFlow.run_params(game_ctx, params)
	)
	## 造成伤害/恐惧：一律先 Assign 再 Apply。单目标只是合法目标只有一个。
	## 旧 flow_id damage* / take_* / deal.assignable 仅作引擎别名，卡面 IR 不写。
	var deal_assignable := func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
		return DealAssignableFlow.run(game_ctx, params)
	var deal_tc := func(params: Dictionary) -> TriggeringCondition:
		return TriggeringCondition.damage_from_params(params)
	catalog.register_run(
		&"seq.effect.deal",
		deal_tc,
		deal_assignable,
		false,
		true ## 伤/恐可同入参；Assign 后同时 Apply
	)
	catalog.register_run(
		&"seq.effect.deal.assignable",
		deal_tc,
		deal_assignable,
		false,
		true
	)
	catalog.register_run(
		&"seq.effect.damage.assignable",
		deal_tc,
		deal_assignable,
		false,
		true
	)
	catalog.register_run(
		&"seq.effect.damage",
		deal_tc,
		deal_assignable,
		false,
		true
	)
	catalog.register_run(
		&"seq.effect.take_damage",
		deal_tc,
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			var p := params.duplicate()
			if not p.has("kind"):
				p["kind"] = &"damage"
			return DealAssignableFlow.run(game_ctx, p),
		false,
		true
	)
	catalog.register_run(
		&"seq.effect.take_horror",
		deal_tc,
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			var p := params.duplicate()
			p["kind"] = &"horror"
			return DealAssignableFlow.run(game_ctx, p),
		false,
		true
	)
	## 取消伤害/恐惧（01684 纸面 Cancel ≤N）。handler 拆封为减少已分配点数。
	## ≠ interrupt.cancel。内部 reduce 不对外登记。
	catalog.register_run(
		&"seq.effect.cancel_damage_horror",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.damage_from_params(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return CancelDamageHorrorFlow.run(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.lose_resources",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.lose_resources(
				params.get("controller_id", params.get("inv_id", &"")) as StringName,
				int(params.get("amount", 1)),
				bool(params.get("all", false))
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.lose_resources(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.heal",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.heal(
				params.get("controller_id", params.get("inv_id", &"")) as StringName,
				StringName(str(params.get("kind", "damage"))),
				int(params.get("amount", 1))
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.heal(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.lose_action",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.lose_action(
				params.get("controller_id", params.get("inv_id", &"")) as StringName,
				int(params.get("amount", 1))
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.lose_action(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.place_doom",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.place_doom(
				params.get("controller_id", params.get("drawer_id", &"")) as StringName,
				StringName(str(params.get("target", "source"))),
				int(params.get("amount", 1)),
				params.get("card_id", &"") as StringName
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.place_doom(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.place_clue",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.place_clue(
				params.get("controller_id", params.get("inv_id", &"")) as StringName
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.place_clue(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.register",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.effect_register(
				params.get("controller_id", &"") as StringName,
				params.get("card_id", &"") as StringName
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.register_buff(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.unregister",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.effect_unregister(
				params.get("controller_id", &"") as StringName,
				params.get("reg_id", &"") as StringName
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.unregister_buff(game_ctx, params)
	)
	## 统一弃牌：指定卡 / 寻址过滤 / from=hand + amount/mode。
	catalog.register_run(
		&"seq.effect.discard_card",
		func(params: Dictionary) -> TriggeringCondition:
			var card_raw: Variant = params.get("card_id", params.get("card", &""))
			var card_id := &""
			if card_raw is Array:
				if not (card_raw as Array).is_empty():
					card_id = StringName(str((card_raw as Array)[0]))
			else:
				card_id = StringName(str(card_raw))
			return TriggeringCondition.discard_card(
				params.get("controller_id", params.get("inv_id", &"")) as StringName,
				card_id,
				&"after_discard_card",
				StringName(str(params.get("from", ""))),
				int(params.get("amount", 1)),
				StringName(str(params.get("mode", "choose")))
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.discard_card(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.attach",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.attach_card(
				params.get("controller_id", &"") as StringName,
				params.get("card_id", &"") as StringName,
				StringName(str(params.get("target", "nearest_without_same")))
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EffectFlowHandlers.attach(game_ctx, params)
	)
	## 夺取控制（own≠control：只改 controller_id）。
	catalog.register_run(
		&"seq.effect.take_control",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.take_control(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return TakeControlFlow.take_control(game_ctx, params)
	)
	## 归还冒险控制（→ scenario / encounter 哨兵）。
	catalog.register_run(
		&"seq.effect.release_control",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.release_control(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return TakeControlFlow.release_control(game_ctx, params)
	)
	## 放置 Uses / ammo 等（01526 等）。
	catalog.register_run(
		&"seq.effect.place_token",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.place_token(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return PlaceTokenFlow.place_token(game_ctx, params)
	)
	## 花费 Uses / ammo（Pay / 效果叶）。
	catalog.register_run(
		&"seq.effect.spend_token",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.spend_token(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return SpendTokenFlow.spend_token(game_ctx, params)
	)
	catalog.register_run(
		&"seq.effect.resign",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.resign(
				params.get("investigator_id", params.get("controller_id", &"")) as StringName
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return InvestigatorElimination.resign(
				game_ctx,
				params.get("investigator_id", params.get("controller_id", &"")) as StringName
			)
	)
	## Initiation / Forced 效果体装载帧：树在此 RESOLVE 内解释（禁真空）。
	catalog.register_run(
		&"seq.ability.resolve",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.ability_resolve(
				params.get("controller_id", &"") as StringName,
				params.get("ability_id", &"") as StringName,
				params.get("source_id", &"") as StringName
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			var tree: Variant = params.get("composition", null)
			if tree is CompositionNode and game_ctx != null and game_ctx.composition != null:
				if game_ctx.composition.execute(tree as CompositionNode):
					return {"ok": true}
				return {"ok": false, "reason": &"vacuum_refused"}
			return {"ok": false, "reason": &"no_composition"}
	)


static func _register_enemy_flows(catalog: SequenceCatalog) -> void:
	catalog.register_run(
		&"seq.enemy.3_2",
		func(_params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.enemy_3_2(),
		func(game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return EnemyPhaseFlow.framework_3_2(game_ctx)
	)
	catalog.register_run(
		&"seq.enemy.phase_attacks",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("investigator_id", &"")
			return TriggeringCondition.enemy_phase_attacks(inv_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			var inv_id: StringName = params.get("investigator_id", &"")
			return EnemyPhaseFlow.phase_attacks_for(game_ctx, inv_id)
	)
	catalog.register_run(
		&"seq.enemy.resolve_location",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get(
				"drawer_id", params.get("controller_id", &"")
			)
			return TriggeringCondition.enemy_resolve_location(drawer_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EnemyPhaseFlow.resolve_location(game_ctx, params)
	)
	## seq.enemy.move 已并入 _register_effect_flows（别名 → seq.effect.move）。
	catalog.register_run(
		&"seq.engage",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.engage(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EngageFlow.resolve(game_ctx, params)
	)
	catalog.register_run(
		&"seq.enemy.attack",
		func(params: Dictionary) -> TriggeringCondition:
			var enemy_id: StringName = params.get("enemy_id", &"")
			var target: StringName = params.get("target_investigator", &"")
			return TriggeringCondition.enemy_attack(enemy_id, target),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return EnemyPhaseFlow.attack(game_ctx, params)
	)
	## G5：击败效果；成功后 nest 退场。敌人别名保留 TC `enemy_defeated`。
	var defeat_resolve := func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
		return DefeatFlow.resolve(game_ctx, params)
	catalog.register_run(
		&"seq.effect.defeat",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.defeat(params),
		defeat_resolve
	)
	catalog.register_run(
		&"seq.enemy.defeat",
		func(params: Dictionary) -> TriggeringCondition:
			var p := params.duplicate()
			p["subject"] = DefeatFlow.SUBJECT_ENEMY
			return TriggeringCondition.enemy_defeated(
				p.get("enemy_id", &"") as StringName,
				p.get("location_id", &"") as StringName,
				p.get("definition_id", &"") as StringName,
				&"after_enemy_defeated",
				p.get("cause_source", &"") as StringName,
				p.get("cap_trigger", &"") as StringName
			),
		defeat_resolve
	)
	catalog.register_run(
		&"seq.defeat.leave_play",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.defeat_leave_play(params),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return DefeatFlow.leave_play(game_ctx, params)
	)


static func _register_mythos_flows(catalog: SequenceCatalog) -> void:
	## G6：单条阶段边界；phase/boundary → params；TC.kind 仍细分。
	var phase_build := func(params: Dictionary) -> TriggeringCondition:
		return TriggeringCondition.phase_boundary_from_params(params)
	var phase_resolve := func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
		return PhaseBoundaryFlow.resolve(game_ctx, params)
	catalog.register_run(PhaseBoundaryFlow.FLOW, phase_build, phase_resolve)
	## 旧 id：调查结束别名 → 固定 params。
	catalog.register_run(
		PhaseBoundaryFlow.FLOW_INVESTIGATION_ENDS_ALIAS,
		func(_params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.investigation_phase_ends(),
		func(game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return PhaseBoundaryFlow.resolve(
				game_ctx,
				{
					"phase": PhaseBoundaryFlow.PHASE_INVESTIGATION,
					"boundary": PhaseBoundaryFlow.BOUNDARY_ENDS,
				}
			)
	)
	catalog.register_run(
		&"seq.mythos.place_doom",
		func(_params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.mythos_place_doom(),
		func(game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return MythosFlow.place_doom(game_ctx)
	)
	catalog.register_run(
		&"seq.mythos.check_doom_threshold",
		func(_params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.mythos_check_doom_threshold(),
		func(game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			return MythosFlow.check_doom_threshold(game_ctx)
	)
	catalog.register_run(
		&"seq.agenda.advance",
		func(params: Dictionary) -> TriggeringCondition:
			var source: StringName = params.get("source", &"unknown")
			return TriggeringCondition.agenda_advance(source),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return AgendaAdvanceFlow.run(game_ctx, params)
	)
	catalog.register_run(
		&"seq.act.advance",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.act_advance(),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ActAdvanceFlow.run(game_ctx, params)
	)


static func _register_act_agenda_back_flows(catalog: SequenceCatalog) -> void:
	catalog.register_run(
		&"seq.act_agenda.resolve_back",
		func(params: Dictionary) -> TriggeringCondition:
			var definition_id: StringName = params.get("definition_id", &"")
			var flipped_card_id: StringName = params.get("flipped_card_id", &"")
			var is_agenda: bool = bool(params.get("is_agenda", false))
			return TriggeringCondition.act_agenda_back_resolve(
				definition_id, flipped_card_id, is_agenda
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ActAgendaBackFlow.run_resolve_back(game_ctx, params)
	)


static func _register_skill_test_flows(catalog: SequenceCatalog) -> void:
	catalog.register_run(
		&"seq.skill_test",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", params.get("controller_id", &""))
			var skill: AhcEnums.SkillType = int(
				params.get("skill", AhcEnums.SkillType.WILLPOWER)
			)
			var difficulty: int = int(params.get("difficulty", 0))
			var card_id: StringName = params.get("card_id", &"")
			return TriggeringCondition.skill_test_revelation(inv_id, skill, difficulty, card_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return SkillTestFlowHandlers.run_revelation_test(game_ctx, params)
	)
	## 可拆 ST.6：判定已在引擎内完成；本信封只开 when 拍 / after 拍（灌 payload）。
	catalog.register_run(
		&"seq.skill_test.st_6_determine",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.skill_test_st6(params),
		func(_game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return {
				"ok": true,
				"created": false,
				"success": bool(params.get("success", false)),
				"fail_by": int(params.get("fail_by", 0)),
				"test_kind": params.get("test_kind", &""),
			}
	)
	## 可拆 ST.7：RESOLVE 内联结算默认后果 + 投入技能（非 AFTER 反应）。
	catalog.register_run(
		&"seq.skill_test.st_7_apply",
		func(params: Dictionary) -> TriggeringCondition:
			return TriggeringCondition.skill_test_st7(params),
		func(game_ctx: GameContext, _params: Dictionary) -> Dictionary:
			if game_ctx == null or game_ctx.skill_tests == null:
				return {"ok": false, "error": &"no_skill_test_engine"}
			var ctx: SkillTestContext = game_ctx.skill_tests.current_context()
			return game_ctx.skill_tests.apply_st7_inline(ctx)
	)


static func _register_chaos_flows(catalog: SequenceCatalog) -> void:
	## ST.3：WHEN = 将要揭示（反应挂 pending）；RESOLVE = 意图规划并离袋。
	catalog.register_run(
		&"seq.chaos.reveal",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", params.get("controller_id", &""))
			var test_id: StringName = params.get("test_id", &"")
			return TriggeringCondition.reveal_chaos_token(inv_id, test_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ChaosRevealFlow.run(game_ctx, params)
	)


static func _register_keyword_flows(catalog: SequenceCatalog) -> void:
	catalog.register_run(
		&"seq.keyword.surge",
		func(params: Dictionary) -> TriggeringCondition:
			var drawer_id: StringName = params.get("drawer_id", &"")
			var card_id: StringName = params.get("card_id", &"")
			return TriggeringCondition.keyword_surge(drawer_id, card_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return SurgeKeywordFlow.run(game_ctx, params)
	)
	catalog.register_run(
		&"seq.keyword.hunter",
		func(params: Dictionary) -> TriggeringCondition:
			var card_id: StringName = params.get("card_id", &"")
			return TriggeringCondition.keyword_hunter(card_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return HunterKeywordFlow.run(game_ctx, params)
	)
	catalog.register_run(
		&"seq.keyword.patrol",
		func(params: Dictionary) -> TriggeringCondition:
			var card_id: StringName = params.get("card_id", &"")
			return TriggeringCondition.keyword_patrol(card_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return PatrolKeywordFlow.run(game_ctx, params)
	)
	catalog.register_run(
		&"seq.keyword.massive",
		func(params: Dictionary) -> TriggeringCondition:
			var card_id: StringName = params.get("card_id", params.get("enemy_id", &""))
			return TriggeringCondition.keyword_massive(card_id),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return MassiveKeywordFlow.run(game_ctx, params)
	)


static func _register_interrupt_flows(catalog: SequenceCatalog) -> void:
	catalog.register_run(
		&"seq.interrupt.cancel",
		func(params: Dictionary) -> TriggeringCondition:
			var controller_id: StringName = params.get("controller_id", &"")
			return TriggeringCondition.custom(
				&"interrupt_cancel", controller_id, [&"interrupt", &"cancel"]
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return InterruptFlowHandlers.resolve_cancel(game_ctx, params)
	)
	catalog.register_run(
		&"seq.interrupt.ignore",
		func(params: Dictionary) -> TriggeringCondition:
			var controller_id: StringName = params.get("controller_id", &"")
			return TriggeringCondition.custom(
				&"interrupt_ignore", controller_id, [&"interrupt", &"ignore"]
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return InterruptFlowHandlers.resolve_ignore(game_ctx, params)
	)


static func _register_replace_flows(catalog: SequenceCatalog) -> void:
	catalog.register_run(
		&"seq.replace.instead",
		func(params: Dictionary) -> TriggeringCondition:
			var controller_id: StringName = params.get("controller_id", &"")
			return TriggeringCondition.custom(
				&"replace_instead", controller_id, [&"replace", &"instead"]
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ReplacementFlowHandlers.resolve_instead(game_ctx, params)
	)


static func _register_action_flows(catalog: SequenceCatalog) -> void:
	catalog.register_run(
		&"seq.action.draw",
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", &"")
			var tags := ActionFlowHandlers._merge_tags([&"draw_action"], params.get("source_tags", []))
			return TriggeringCondition.action_committed(
				&"draw", inv_id, tags, &"after_action_draw", params
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ActionFlowHandlers.resolve_action_draw(game_ctx, catalog, params)
	)
	catalog.register_run(
		&"seq.action.gain_resource",
		func(params: Dictionary) -> TriggeringCondition:
			var controller_id: StringName = params.get("controller_id", &"")
			var tags := ActionFlowHandlers._merge_tags([&"resource_action"], params.get("source_tags", []))
			return TriggeringCondition.action_committed(
				&"gain_resource", controller_id, tags, &"after_action_gain_resource", params
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ActionFlowHandlers.resolve_action_gain_resource(game_ctx, catalog, params)
	)
	_register_basic_action_flow(catalog, &"seq.action.move", &"move", &"after_action_move", AhcEnums.ActionType.MOVE)
	_register_basic_action_flow(
		catalog, &"seq.action.investigate", &"investigate", &"after_action_investigate", AhcEnums.ActionType.INVESTIGATE
	)
	_register_basic_action_flow(catalog, &"seq.action.fight", &"fight", &"after_fight", AhcEnums.ActionType.FIGHT)
	_register_basic_action_flow(catalog, &"seq.action.engage", &"engage", &"after_action_engage", AhcEnums.ActionType.ENGAGE)
	_register_basic_action_flow(catalog, &"seq.action.evade", &"evade", &"after_action_evade", AhcEnums.ActionType.EVADE)


static func _register_basic_action_flow(
	catalog: SequenceCatalog,
	flow_id: StringName,
	action_kind: StringName,
	after_timing: StringName,
	action_type: AhcEnums.ActionType
) -> void:
	catalog.register_run(
		flow_id,
		func(params: Dictionary) -> TriggeringCondition:
			var inv_id: StringName = params.get("inv_id", &"")
			return TriggeringCondition.action_committed(
				action_kind, inv_id, [action_kind], after_timing, params
			),
		func(game_ctx: GameContext, params: Dictionary) -> Dictionary:
			return ActionFlowHandlers.resolve_basic_action(game_ctx, action_type, params)
	)


static func _resolve_draw_investigator(
	game_ctx: GameContext,
	params: Dictionary,
	mutator: StateMutator,
	catalog: SequenceCatalog
) -> Dictionary:
	var inv_id: StringName = params.get("inv_id", &"")
	var amount: int = int(params.get("amount", 1))
	var source_tags: Array = params.get("source_tags", [])
	var result := DrawInvestigatorFlow.run(game_ctx, inv_id, amount)
	var drawn: Array = result.get("drawn", [])
	if game_ctx != null and game_ctx.memory != null:
		game_ctx.memory.set_referent(inv_id, &"last_draw_count", drawn.size())
	var revelations: Array = []
	var pending_hand: Array = []
	for raw in drawn:
		var card_id := raw as StringName
		if CardAbilityPackage.uses_encounter_package(game_ctx, card_id):
			if not pending_hand.is_empty():
				var nest := catalog.nest_batch(
					game_ctx,
					&"seq.enter_hand",
					{
						"controller_id": inv_id,
						"card_ids": pending_hand.duplicate(),
						"source_tags": source_tags,
						"provenance_flow_id": &"seq.draw.investigator",
					}
				)
				for rev_id in nest.get("revelations", []):
					revelations.append(rev_id)
				pending_hand.clear()
			var settle := DrawSubflowHandlers.settle_encounter_package(
				game_ctx, inv_id, card_id, catalog
			)
			for rev_id in settle.get("revelations", []):
				revelations.append(rev_id)
		else:
			pending_hand.append(card_id)
	if not pending_hand.is_empty():
		var nest_tail := catalog.nest_batch(
			game_ctx,
			&"seq.enter_hand",
			{
				"controller_id": inv_id,
				"card_ids": pending_hand,
				"source_tags": source_tags,
				"provenance_flow_id": &"seq.draw.investigator",
			}
		)
		for rev_id in nest_tail.get("revelations", []):
			revelations.append(rev_id)
	result["revelations"] = revelations
	if game_ctx != null and game_ctx.memory != null:
		var failed := DrawInvestigatorComposition.spawn_failed_discards(game_ctx.memory, inv_id)
		if not failed.is_empty():
			result["spawn_failed_discards"] = failed
	return result


static func _resolve_encounter_revelation(
	game_ctx: GameContext,
	params: Dictionary,
	abilities: CardAbilityService
) -> Dictionary:
	var drawer_id: StringName = params.get("drawer_id", &"")
	var card_id: StringName = params.get("card_id", &"")
	if abilities != null and abilities.has_revelation(game_ctx, card_id):
		var ok := abilities.resolve_revelations(
			game_ctx, drawer_id, card_id, &"seq.encounter.revelation", true
		)
		return {"resolved": ok}
	var card := game_ctx.state.registry.get_card(card_id) if game_ctx != null else null
	if card == null:
		return {"resolved": false}
	if CardRegistry.is_hidden(card.id.definition_id) and game_ctx.mutator != null:
		var ok_hidden := game_ctx.mutator.commit_hidden_enter_hand(card_id, drawer_id)
		if ok_hidden:
			EncounterPrivacy.register_leave_hand_restriction(game_ctx, card_id, drawer_id)
			game_ctx.mutator.finalize_limbo_discard(card_id, drawer_id)
			game_ctx.mutator.finalize_transit_discard(card_id, drawer_id)
		return {"resolved": ok_hidden}
	return {"resolved": false}


static func _resolve_encounter_spawn(
	game_ctx: GameContext,
	params: Dictionary
) -> Dictionary:
	var drawer_id: StringName = params.get("drawer_id", &"")
	var card_id: StringName = params.get("card_id", &"")
	var from_hand: bool = bool(params.get("from_hand", false))
	if game_ctx == null or game_ctx.enemy == null or card_id == &"":
		return {"spawned": false, "discarded": false}
	if from_hand:
		if game_ctx.mutator == null:
			return {"spawned": false, "discarded": false, "error": &"no_mutator"}
		EncounterPrivacy.unregister_for_card(game_ctx, card_id)
		if not game_ctx.mutator.prepare_hand_card_for_encounter_spawn(card_id, drawer_id):
			return {"spawned": false, "discarded": false, "error": &"invalid_hand_spawn"}
	var result := game_ctx.enemy.spawn_from_encounter_draw(game_ctx, card_id, drawer_id)
	if result.get("discarded", false):
		return {"spawned": false, "discarded": true, "card_id": card_id}
	if result.get("ok", false) and result.has("enemy_id"):
		return {
			"spawned": true,
			"discarded": false,
			"enemy_id": result.get("enemy_id", card_id),
		}
	return {"spawned": false, "discarded": false, "error": result.get("error", &"")}


static func _nest_enter_hand_revelations(
	game_ctx: GameContext,
	params: Dictionary,
	abilities: CardAbilityService
) -> Dictionary:
	var controller_id: StringName = params.get("controller_id", &"")
	var card_ids: Array = params.get("card_ids", [])
	var source_tags: Array = params.get("source_tags", [])
	var provenance_flow_id: StringName = params.get("provenance_flow_id", &"seq.enter_hand")
	var tags: Array[StringName] = []
	for tag in source_tags:
		tags.append(tag as StringName)
	var policy := EnterHandTimingPolicy.new()
	if game_ctx != null and game_ctx.config != null:
		policy = game_ctx.config.enter_hand_timing
	var ordered_cards := policy.order_cards_for_revelation(
		game_ctx, controller_id, card_ids, params
	)
	var resolved: Array[StringName] = []
	if game_ctx == null:
		return {"revelations": resolved}
	for card_id in ordered_cards:
		var cid := card_id as StringName
		## 任何加入手牌的牌先过过渡区；显现在过渡区结算，再入手或弃置。
		if game_ctx.mutator != null:
			var card := game_ctx.state.registry.get_card(cid) if game_ctx.state != null else null
			if card != null and card.zone != AhcEnums.Zone.HAND and card.zone != AhcEnums.Zone.TRANSIT:
				game_ctx.mutator.enter_transit(cid, controller_id)
			FaceVisibilitySync.after_enter_hand_transit(
				game_ctx.mutator, cid, controller_id
			)
		if abilities.has_revelation(game_ctx, cid):
			if game_ctx.sequences == null:
				push_error("seq.enter_hand: no ResolutionSequenceStack; vacuum refused")
			else:
				var trigger := TriggeringCondition.enter_hand(controller_id, cid, tags)
				game_ctx.sequences.nest(
					trigger,
					func() -> void:
						abilities.resolve_revelations(
							game_ctx, controller_id, cid, provenance_flow_id, true
						)
				)
				resolved.append(cid)
		_finish_enter_hand_from_transit(game_ctx, controller_id, cid)
	return {"revelations": resolved}


static func _finish_enter_hand_from_transit(
	game_ctx: GameContext,
	controller_id: StringName,
	card_id: StringName
) -> void:
	if game_ctx == null or game_ctx.mutator == null or game_ctx.state == null:
		return
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null:
		return
	if card.zone == AhcEnums.Zone.TRANSIT:
		game_ctx.mutator.commit_enter_hand(card_id, controller_id)
		card = game_ctx.state.registry.get_card(card_id)
		if card != null and card.zone == AhcEnums.Zone.TRANSIT:
			game_ctx.mutator.finalize_transit_discard(card_id, controller_id)
		return
	if card.zone == AhcEnums.Zone.LIMBO:
		game_ctx.mutator.finalize_limbo_discard(card_id, controller_id)


static func _resolve_gain_resource(
	game_ctx: GameContext,
	params: Dictionary,
	mutator: StateMutator
) -> Dictionary:
	var controller_id: StringName = params.get("controller_id", &"")
	var base_amount: int = int(params.get("base_amount", params.get("amount", 0)))
	var plan: Variant = params.get("amount_plan", null)
	if plan != null:
		if typeof(plan) == TYPE_INT or typeof(plan) == TYPE_FLOAT:
			base_amount = int(plan)
		elif typeof(plan) == TYPE_STRING or typeof(plan) == TYPE_STRING_NAME:
			var ps := str(plan)
			if ps.begins_with("memory:") and game_ctx != null and game_ctx.memory != null:
				var mv: Variant = game_ctx.memory.get_referent(
					controller_id, StringName(ps.substr(7))
				)
				base_amount = int(mv) if mv != null else 0
			elif ps.is_valid_int():
				base_amount = int(ps)
		else:
			base_amount = int(plan)
	var amount := base_amount
	if game_ctx != null and game_ctx.modifiers != null and game_ctx.sequences != null:
		var app_ctx := game_ctx.sequences.build_application_context(AhcEnums.SequencePhase.RESOLVE)
		var q := ModifierQuery.new()
		q.controller_id = controller_id
		q.stat = AhcEnums.StatRef.RESOURCE_GAIN_AMOUNT
		amount = game_ctx.modifiers.compute(base_amount, q, app_ctx)
	if amount > 0:
		mutator.transfer_marker(
			AhcEnums.MarkerKind.RESOURCE,
			amount,
			MarkerSlot.supply(AhcEnums.MarkerKind.RESOURCE),
			MarkerSlot.investigator(controller_id, AhcEnums.MarkerKind.RESOURCE)
		)
	if game_ctx != null and game_ctx.memory != null:
		game_ctx.memory.set_referent(controller_id, &"last_gain_amount", amount)
	return {"amount": amount, "ok": amount > 0, "created": amount > 0}
