class_name ActionFlowHandlers
extends RefCounted


static func resolve_action_draw(
	game_ctx: GameContext,
	catalog: SequenceCatalog,
	params: Dictionary
) -> Dictionary:
	var inv_id: StringName = params.get("inv_id", &"")
	var amount: int = int(params.get("amount", 1))
	var tags := _merge_tags([&"draw_action"], params.get("source_tags", []))
	return catalog.nest(
		game_ctx,
		&"seq.draw.investigator",
		{
			"inv_id": inv_id,
			"amount": amount,
			"source_tags": tags,
		}
	)


static func resolve_action_gain_resource(
	game_ctx: GameContext,
	catalog: SequenceCatalog,
	params: Dictionary
) -> Dictionary:
	var controller_id: StringName = params.get("controller_id", &"")
	var base_amount: int = int(params.get("base_amount", 1))
	var tags := _merge_tags([&"resource_action"], params.get("source_tags", []))
	return catalog.nest(
		game_ctx,
		&"seq.effect.gain_resource",
		{
			"controller_id": controller_id,
			"base_amount": base_amount,
			"source_tags": tags,
		}
	)


static func resolve_basic_action(
	game_ctx: GameContext,
	action_type: AhcEnums.ActionType,
	params: Dictionary
) -> Dictionary:
	if game_ctx == null or game_ctx.skill_tests == null:
		return {"ok": false, "error": "basic_actions_unavailable"}
	var inv_id: StringName = params.get("inv_id", &"")
	var extra: Dictionary = params.get("extra", {})
	var resolver := BasicActionResolver.new(game_ctx.state, game_ctx.skill_tests)
	var catalog: SequenceCatalog = game_ctx.sequence_catalog
	match action_type:
		AhcEnums.ActionType.MOVE:
			## 行动外壳 → nest 狭义移动内核（与 draw/gain/engage 对称）。
			if catalog != null and catalog.has_flow(&"seq.effect.move"):
				var dest_id: StringName = extra.get("destination_id", &"")
				return catalog.nest(
					game_ctx,
					&"seq.effect.move",
					{
						"subject": MoveFlow.SUBJECT_INVESTIGATOR,
						"investigator_id": inv_id,
						"destination_id": dest_id,
						"move_kind": MoveFlow.KIND_MOVE,
						"auto_engage_after": true,
					}
				)
			var move_result := resolver.move(game_ctx, inv_id, extra)
			if bool(move_result.get("ok", false)):
				var dest: StringName = move_result.get("destination_id", &"") as StringName
				if dest != &"":
					EngageFlow.nest_after_area_change(game_ctx, dest)
			return move_result
		AhcEnums.ActionType.INVESTIGATE:
			## 外壳 → nest skill_test + ST.7 discover（≠ opaque BasicActionResolver）。
			if (
				catalog != null
				and catalog.has_flow(&"seq.skill_test")
				and catalog.has_flow(&"seq.effect.discover_clue")
			):
				return _nest_investigate(game_ctx, catalog, inv_id, extra, resolver)
			return resolver.investigate(game_ctx, inv_id, extra)
		AhcEnums.ActionType.FIGHT:
			## 外壳 → nest skill_test + ST.7 seq.effect.deal（≠ opaque / ≠ ability 黑盒）。
			if (
				catalog != null
				and catalog.has_flow(&"seq.skill_test")
				and catalog.has_flow(&"seq.effect.deal")
			):
				return _nest_fight(game_ctx, catalog, inv_id, extra, resolver)
			return resolver.fight(game_ctx, inv_id, extra)
		AhcEnums.ActionType.ENGAGE:
			## 基础行动 = 调查员自带能力 → nest 效果交战（mode=effect）；溯源靠行动外壳栈帧。
			if catalog != null and catalog.has_flow(&"seq.engage"):
				var enemy_id: StringName = extra.get("enemy_id", &"")
				var enemy := game_ctx.state.registry.get_enemy(enemy_id)
				if enemy != null and enemy.massive:
					return {"ok": false, "error": "massive"}
				return catalog.nest(
					game_ctx,
					&"seq.engage",
					{
						"mode": EngageFlow.MODE_EFFECT,
						"placement": EngageFlow.PLACEMENT_ENTER_THREAT,
						"require_same_location": true,
						"enemy_id": enemy_id,
						"investigator_id": inv_id,
					}
				)
			return resolver.engage(game_ctx, inv_id, extra)
		AhcEnums.ActionType.EVADE:
			## 外壳 → nest skill_test + ST.7 seq.effect.evade attempt。
			if (
				catalog != null
				and catalog.has_flow(&"seq.skill_test")
				and catalog.has_flow(&"seq.effect.evade")
			):
				return _nest_evade(game_ctx, catalog, inv_id, extra, resolver)
			return resolver.evade(game_ctx, inv_id, extra)
	return {"ok": false, "error": "unsupported_action"}


## Fight 外壳 RESOLVE：校验 → nest `seq.skill_test`（combat / attack）→ ST.7 deal。
static func _nest_fight(
	game_ctx: GameContext,
	catalog: SequenceCatalog,
	inv_id: StringName,
	extra: Dictionary,
	resolver: BasicActionResolver
) -> Dictionary:
	var gate := resolver.validate_fight(game_ctx, inv_id, extra)
	if not bool(gate.get("ok", false)):
		return gate
	var enemy_id: StringName = gate.get("enemy_id", &"")
	var enemy: EnemyState = gate.get("enemy")
	var source_card: StringName = extra.get("source_card_id", &"") as StringName
	var cause_source: StringName = DefeatFlow.cause_source_for_actor(inv_id, source_card)
	var dmg_plan := AmountPlan.attack_damage_single(enemy_id, 1)
	if game_ctx.modifiers != null:
		dmg_plan = game_ctx.modifiers.apply_to_amount_plan(dmg_plan, inv_id, game_ctx)
	var deal_amt := maxi(dmg_plan.amount, 0)
	var st7 := SkillTestSt7Plan.new()
	if deal_amt > 0:
		var deal := CompositionNode.nest_damage(
			inv_id, &"damage", deal_amt, false, &"enemy", source_card
		)
		deal.enemy_ref_id = enemy_id
		st7.on_success = deal
	var fight_damage: int = int(extra.get("fight_damage", 1))
	return catalog.nest(
		game_ctx,
		&"seq.skill_test",
		{
			"inv_id": inv_id,
			"skill": AhcEnums.SkillType.COMBAT,
			"difficulty": enemy.fight,
			"target_enemy_id": enemy_id,
			"test_kind": &"attack",
			"st7_plan": st7,
			"fight_fail_redirect": {
				"inv_id": inv_id,
				"enemy_id": enemy_id,
				"fight_damage": fight_damage,
			},
			"commits": extra.get("commits", []),
			"cause_source": cause_source,
		}
	)


## Evade 外壳 RESOLVE：校验 → nest skill_test（agility / evasion_attempt）→ ST.7 evade effect。
static func _nest_evade(
	game_ctx: GameContext,
	catalog: SequenceCatalog,
	inv_id: StringName,
	extra: Dictionary,
	resolver: BasicActionResolver
) -> Dictionary:
	var gate := resolver.validate_evade(game_ctx, inv_id, extra)
	if not bool(gate.get("ok", false)):
		return gate
	var enemy_id: StringName = gate.get("enemy_id", &"")
	var enemy: EnemyState = gate.get("enemy")
	var st7 := SkillTestSt7Plan.new()
	st7.on_success = CompositionNode.nest_evade(inv_id, enemy_id, EvadeFlow.MODE_ATTEMPT)
	return catalog.nest(
		game_ctx,
		&"seq.skill_test",
		{
			"inv_id": inv_id,
			"skill": AhcEnums.SkillType.AGILITY,
			"difficulty": enemy.evade,
			"target_enemy_id": enemy_id,
			"test_kind": &"evasion_attempt",
			"st7_plan": st7,
			"commits": extra.get("commits", []),
		}
	)


## Investigate 外壳 RESOLVE：校验 → nest skill_test（intellect / investigation）→ ST.7 discover。
static func _nest_investigate(
	game_ctx: GameContext,
	catalog: SequenceCatalog,
	inv_id: StringName,
	extra: Dictionary,
	resolver: BasicActionResolver
) -> Dictionary:
	var gate := resolver.validate_investigate(game_ctx, inv_id, extra)
	if not bool(gate.get("ok", false)):
		return gate
	var location_id: StringName = gate.get("location_id", &"")
	var difficulty: int = int(gate.get("difficulty", 0))
	var disc_plan := AmountPlan.discover_single(location_id, 1)
	if game_ctx.modifiers != null:
		disc_plan = game_ctx.modifiers.apply_to_amount_plan(disc_plan, inv_id, game_ctx)
	var disc_amt := maxi(disc_plan.amount, 0)
	var st7 := SkillTestSt7Plan.new()
	if disc_amt > 0:
		st7.on_success = CompositionNode.nest_discover_clue(inv_id, location_id, disc_amt)
	return catalog.nest(
		game_ctx,
		&"seq.skill_test",
		{
			"inv_id": inv_id,
			"skill": AhcEnums.SkillType.INTELLECT,
			"difficulty": difficulty,
			"test_kind": &"investigation",
			"st7_plan": st7,
			"commits": extra.get("commits", []),
		}
	)


static func _merge_tags(base: Array[StringName], source_tags: Array) -> Array[StringName]:
	var tags := base.duplicate()
	for tag in source_tags:
		tags.append(tag as StringName)
	return tags
