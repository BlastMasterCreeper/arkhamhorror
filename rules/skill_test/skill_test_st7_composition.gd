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
