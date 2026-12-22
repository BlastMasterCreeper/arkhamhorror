class_name SkillTestFlowHandlers
extends RefCounted

## seq.skill_test resolve · ST.1–ST.8 全窗口（params.skill · 04-skill-test-engine · 15 §17.5）。


static func run_revelation_test(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	if game_ctx == null or game_ctx.skill_tests == null:
		return {"ok": false, "error": &"no_skill_test_engine"}
	var inv_id: StringName = params.get("inv_id", params.get("controller_id", &""))
	var skill: AhcEnums.SkillType = int(params.get("skill", AhcEnums.SkillType.WILLPOWER))
	var difficulty: int = int(params.get("difficulty", 0))
	var difficulty_bind: StringName = params.get("difficulty_bind", &"") as StringName
	var card_id: StringName = params.get("card_id", &"")
	var st7_body: Variant = params.get("st7_fail_by_composition")
	var st7_plan: Variant = params.get("st7_plan")
	var test := SkillTestContext.new()
	test.performing_investigator = inv_id
	test.skill = skill
	test.test_kind = StringName(str(params.get("test_kind", &"")))
	## 有绑定则跟踪依赖量；字面 difficulty 仅 literal 路径（OQ-04-DIFF-BIND）。
	test.difficulty_bind = difficulty_bind
	if difficulty_bind == &"" or difficulty_bind == &"literal":
		test.difficulty = maxi(difficulty, 0)
	var target_enemy: StringName = params.get("target_enemy_id", &"") as StringName
	if target_enemy != &"":
		test.target_enemy_id = target_enemy
	var location_id: StringName = params.get("location_id", &"") as StringName
	if location_id == &"" and str(params.get("test_kind", "")) == "investigation":
		## 当前地点调查：无地点 Ask 时直接读执行者所在地。
		if game_ctx.state != null:
			var inv_loc := game_ctx.state.registry.get_investigator(inv_id)
			if inv_loc != null:
				location_id = inv_loc.location_tag
	if location_id != &"":
		test.target_location_id = location_id
	if st7_plan is SkillTestSt7Plan:
		SkillTestSt7Composition.register_plan(
			test, game_ctx, st7_plan as SkillTestSt7Plan, SkillTestSt7Result.SourceKind.TEST_DEFAULT
		)
	elif st7_body is CompositionNode:
		SkillTestSt7Composition.register_fail_by_loop(
			test, game_ctx, st7_body as CompositionNode
		)
	## Fight 外壳：ST.7 success → AmountPlan(ATTACK_DAMAGE) 此时再折 THIS_SKILL_TEST 修正。
	## 查询站 MOD-Q-ATTACK-DAMAGE：攻击成功后、伤害落点前（06 §16.3）。
	var fight_dmg: Variant = params.get("fight_attack_damage", null)
	if fight_dmg is Dictionary:
		var atk: Dictionary = fight_dmg as Dictionary
		var atk_inv: StringName = atk.get("inv_id", inv_id) as StringName
		var atk_enemy: StringName = atk.get("enemy_id", target_enemy) as StringName
		var atk_base: int = int(atk.get("base", 1))
		var atk_cause: StringName = atk.get(
			"cause_source", params.get("cause_source", &"")
		) as StringName
		test.enqueue_st7_success(
			SkillTestSt7Result.SourceKind.TEST_DEFAULT,
			func(_ctx: SkillTestContext) -> void:
				var plan := AmountPlan.attack_damage_single(atk_enemy, atk_base)
				if game_ctx.modifiers != null:
					plan = game_ctx.modifiers.apply_to_amount_plan(
						plan, atk_inv, game_ctx
					)
				ModifierEngine.settle_amount_plan(
					game_ctx,
					plan,
					{"cause_source": atk_cause, "inv_id": atk_inv}
				),
			&"fight.damage"
		)
	## Fight 外壳：ST.7 fail → 失败转嫁（仍在 ST.7 内，非 post-pop）。
	var redirect: Variant = params.get("fight_fail_redirect", null)
	if redirect is Dictionary:
		var red: Dictionary = redirect as Dictionary
		var red_inv: StringName = red.get("inv_id", inv_id) as StringName
		var red_enemy: StringName = red.get("enemy_id", target_enemy) as StringName
		var red_dmg: int = int(red.get("fight_damage", 1))
		test.enqueue_st7_fail(
			SkillTestSt7Result.SourceKind.TEST_DEFAULT,
			func(_ctx: SkillTestContext) -> void:
				FightFailRedirectResolver.try_redirect(game_ctx, red_inv, red_enemy, red_dmg),
			&"fight.fail_redirect"
		)
	var if_specs: Variant = params.get("if_revealed_specs", [])
	if if_specs is Array and not (if_specs as Array).is_empty():
		SkillTestIfRevealed.register_specs(test, game_ctx, if_specs as Array)
	if game_ctx.memory != null:
		EncounterPeril.sync_test_context_from_frame(test, game_ctx)
	var commits: Array[CommittedCard] = []
	var raw_commits: Variant = params.get("commits", [])
	if raw_commits is Array:
		for item in raw_commits as Array:
			if item is CommittedCard:
				commits.append(item as CommittedCard)
	var on_begin: CompositionNode = null
	var on_begin_raw: Variant = params.get("on_begin", params.get("begin", null))
	if on_begin_raw is CompositionNode:
		on_begin = on_begin_raw as CompositionNode
	var on_determine: CompositionNode = null
	var on_determine_raw: Variant = params.get("on_determine", params.get("determine", null))
	if on_determine_raw is CompositionNode:
		on_determine = on_determine_raw as CompositionNode
	var after_body: CompositionNode = null
	if st7_plan is SkillTestSt7Plan:
		after_body = (st7_plan as SkillTestSt7Plan).after
	var after_raw: Variant = params.get("after", null)
	if after_raw is CompositionNode:
		after_body = after_raw as CompositionNode
	var result := game_ctx.skill_tests.run_full_test(
		test, game_ctx, commits, on_begin, on_determine, after_body
	)
	var fail_by := maxi(result.fail_by, 0) if result != null else 0
	var success := result.success if result != null else false
	var test_id: StringName = result.context.id if result != null and result.context != null else &""
	if game_ctx.memory != null and inv_id != &"":
		game_ctx.memory.set_referent(inv_id, &"last_skill_test_fail_by", fail_by)
	if game_ctx.log != null:
		game_ctx.log.log(
			AhcEnums.LogCategory.CARD,
			"skill_test:revelation_complete",
			{
				"inv": inv_id,
				"skill": skill,
				"difficulty_bind": difficulty_bind,
				"difficulty": test.difficulty,
				"card": card_id,
				"success": success,
				"fail_by": fail_by,
				"test_id": test_id,
				"test_kind": params.get("test_kind", &""),
				"target_enemy": target_enemy,
			}
		)
	return {
		"ok": true,
		"success": success,
		"fail_by": fail_by,
		"test_id": test_id,
		"modified_value": result.modified_value if result != null else 0,
	}


static func skill_type_for_flow(flow_id: StringName) -> AhcEnums.SkillType:
	## 兼容旧调用；统一后 skill 只来自 params。
	match flow_id:
		&"seq.skill_test.intellect":
			return AhcEnums.SkillType.INTELLECT
		&"seq.skill_test.combat":
			return AhcEnums.SkillType.COMBAT
		&"seq.skill_test.agility":
			return AhcEnums.SkillType.AGILITY
		_:
			return AhcEnums.SkillType.WILLPOWER


static func flow_id_for_skill(_skill: AhcEnums.SkillType) -> StringName:
	return &"seq.skill_test"
