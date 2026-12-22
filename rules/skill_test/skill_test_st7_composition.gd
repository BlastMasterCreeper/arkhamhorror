class_name SkillTestSt7Composition
extends RefCounted

## ST.7 Apply results · 内联 Composition 执行槽（非 ST.6 nest；非 nest pop 后父 Seq）。
##
## FAQ：本批成功（失败同理）效果先一并确定，再 **one at a time** 结算。
## 默认序（稳定）：TEST_DEFAULT → INITIATOR → COMMITTED → SYMBOL；同档按入队序。
## ORDER_ST7 若做：仅可重排本内联队列；**不是** Simultaneous / ResponseWindow。
##
## 覆盖：*If you succeed/fail* · *If this test is successful/failed* · *for each fail by* ·
## committed skill *If successful…*（由发起方/提交方注册进同一队列）。


static func register_plan(
	test: SkillTestContext,
	game_ctx: GameContext,
	plan: SkillTestSt7Plan,
	source_kind: int = SkillTestSt7Result.SourceKind.INITIATOR
) -> void:
	if test == null or plan == null or game_ctx == null or plan.is_empty():
		return
	if plan.apply != null:
		var apply_body := plan.apply
		test.enqueue_st7_result(
			SkillTestSt7Result.make_always(
				source_kind,
				func(ctx: SkillTestContext) -> void:
					CompositionMount.resolve_ability(
						game_ctx, apply_body, ctx.performing_investigator
					),
				&"plan.apply"
			)
		)
	if plan.on_success != null:
		var success_body := plan.on_success
		test.enqueue_st7_success(
			source_kind,
			func(ctx: SkillTestContext) -> void:
				CompositionMount.resolve_ability(
					game_ctx, success_body, ctx.performing_investigator
				),
			&"plan.on_success"
		)
	if plan.on_fail != null:
		var fail_body := plan.on_fail
		test.enqueue_st7_fail(
			source_kind,
			func(ctx: SkillTestContext) -> void:
				CompositionMount.resolve_ability(
					game_ctx, fail_body, ctx.performing_investigator
				),
			&"plan.on_fail"
		)
	if plan.on_fail_by_each != null:
		var each_body := plan.on_fail_by_each
		test.enqueue_st7_fail_by(
			source_kind,
			func(ctx: SkillTestContext) -> void:
				CompositionMount.resolve_ability(
					game_ctx, each_body, ctx.performing_investigator
				),
			1,
			true,
			&"plan.on_fail_by_each"
		)


## @deprecated 用 register_plan + SkillTestSt7Plan.on_fail_by_each
static func register_fail_by_loop(
	test: SkillTestContext,
	game_ctx: GameContext,
	per_fail_body: CompositionNode,
	source_kind: int = SkillTestSt7Result.SourceKind.INITIATOR
) -> void:
	var plan := SkillTestSt7Plan.new()
	plan.on_fail_by_each = per_fail_body
	register_plan(test, game_ctx, plan, source_kind)


## 收集本批应结算项：按 OutcomeGate 过滤 → 默认 source_kind 序 → fail_by_each 展开。
static func collect_batch(test: SkillTestContext) -> Array:
	var matched: Array = []
	if test == null:
		return matched
	for raw in test.st7_results:
		if raw is SkillTestSt7Result:
			var entry: SkillTestSt7Result = raw as SkillTestSt7Result
			if entry.matches_outcome(test.success, test.fail_by):
				matched.append(entry)
	matched.sort_custom(func(a: SkillTestSt7Result, b: SkillTestSt7Result) -> bool:
		if a.source_kind != b.source_kind:
			return a.source_kind < b.source_kind
		return a.order_index < b.order_index
	)
	var batch: Array = []
	for raw2 in matched:
		var e: SkillTestSt7Result = raw2 as SkillTestSt7Result
		for expanded in e.expand_for_apply(test.fail_by):
			batch.append(expanded)
	return batch


## 投入技能 *If this test is successful…*：装进 COMMITTED 档，ST.7 与默认后果同批结算。
static func enqueue_committed_skills(test: SkillTestContext, game_ctx: GameContext) -> void:
	if test == null or game_ctx == null or game_ctx.state == null:
		return
	var steps := _st7_step_fields(test, game_ctx)
	for commit in test.committed:
		if commit == null:
			continue
		var card := game_ctx.state.registry.get_card(commit.card_id)
		if card == null or card.id == null:
			continue
		var def_id := card.id.definition_id
		if not CardRegistry.has_ability_spec_ir(def_id):
			continue
		var committer := commit.from_investigator
		for desc in AbilitySpecIrLoader.load_definition(def_id, committer, commit.card_id):
			if desc == null or desc.composition == null:
				continue
			if desc.hook_flow_id != &"seq.skill_test.st_7_apply":
				continue
			if desc.ir_condition != null and not AbilityCond.matches(
				desc.ir_condition, game_ctx, committer, steps, commit.card_id
			):
				continue
			var ability_id := desc.id
			test.enqueue_st7_success(
				SkillTestSt7Result.SourceKind.COMMITTED,
				_resolve_committed_skill.bind(
					game_ctx,
					desc.composition,
					test.performing_investigator,
					ability_id,
					desc.source_id
				),
				ability_id if ability_id != &"" else &"committed.skill"
			)


static func _resolve_committed_skill(
	_ctx: SkillTestContext,
	game_ctx: GameContext,
	composition: CompositionNode,
	performing: StringName,
	ability_id: StringName,
	source_id: StringName
) -> void:
	CompositionMount.resolve_ability(
		game_ctx, composition, performing, ability_id, source_id
	)


static func _st7_step_fields(test: SkillTestContext, game_ctx: GameContext) -> Dictionary:
	var steps: Dictionary = {}
	if game_ctx != null and game_ctx.sequences != null:
		steps = game_ctx.sequences.merged_payload()
	steps["success"] = test.success
	steps["fail_by"] = test.fail_by
	steps["test_kind"] = test.test_kind
	steps["performing"] = test.performing_investigator
	steps["performing_investigator"] = test.performing_investigator
	steps["location_id"] = test.target_location_id
	steps["location"] = test.target_location_id
	steps["target"] = (
		test.target_enemy_id if test.target_enemy_id != &"" else test.target_location_id
	)
	return steps


## 将遗留 on_success / on_fail / st7_fail_by_effects 桥进队列（各至多一次）。
static func bridge_legacy_callables(test: SkillTestContext) -> void:
	if test == null:
		return
	if test.on_success.is_valid():
		var ok := test.on_success
		test.on_success = Callable()
		test.enqueue_st7_success(
			SkillTestSt7Result.SourceKind.TEST_DEFAULT,
			ok,
			&"legacy.on_success"
		)
	if test.on_fail.is_valid():
		var fail := test.on_fail
		test.on_fail = Callable()
		test.enqueue_st7_fail(
			SkillTestSt7Result.SourceKind.TEST_DEFAULT,
			fail,
			&"legacy.on_fail"
		)
	while not test.st7_fail_by_effects.is_empty():
		var fb: Callable = test.st7_fail_by_effects.pop_front()
		if fb.is_valid():
			test.enqueue_st7_fail_by(
				SkillTestSt7Result.SourceKind.SYMBOL,
				fb,
				1,
				false,
				&"legacy.fail_by"
			)
