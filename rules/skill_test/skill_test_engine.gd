class_name SkillTestEngine
extends RefCounted

var _state: GameStateStore
var _events: EventRecordLog
var _log: GameLog
var _modifiers: ModifierEngine
var _mutator: StateMutator
var _timing: TimingBus
var _stack: Array[SkillTestContext] = []
var _next_id: int = 0
var _pending_nested: Array[SkillTestContext] = []
var _game_ctx: GameContext = null


func _init(
	state: GameStateStore,
	events: EventRecordLog,
	log: GameLog,
	modifiers: ModifierEngine = null,
	mutator: StateMutator = null,
	timing: TimingBus = null
) -> void:
	_state = state
	_events = events
	_log = log
	_modifiers = modifiers
	_mutator = mutator
	_timing = timing


func begin_test(ctx: SkillTestContext, game_ctx: GameContext = null) -> SkillTestContext:
	_game_ctx = game_ctx
	if game_ctx != null and game_ctx.memory != null:
		EncounterPeril.sync_test_context_from_frame(ctx, game_ctx)
	if ctx.id == &"":
		_next_id += 1
		ctx.id = StringName("skill_test_%d" % _next_id)
	_stack.append(ctx)
	_sync_stack(game_ctx)
	_state.chaos_bag.begin_reveal_scope(ctx.id)
	## 紧贴 resolved 揭示：袋在 disposition 定案时回调。
	_state.chaos_bag.on_resolved_reveal = _on_bag_resolved_reveal
	ctx.current_step = AhcEnums.SkillTestStep.ST_1_BEGIN
	_advance_step(AhcEnums.SkillTestStep.ST_1_BEGIN, ctx)
	if _timing:
		_timing.emit_timing(&"skill_test_begins", {"test_id": ctx.id})
	return ctx


func step_commit(ctx: SkillTestContext, commits: Array[CommittedCard]) -> Dictionary:
	if ctx.current_step != AhcEnums.SkillTestStep.ST_1_BEGIN:
		return {"ok": false, "error": "wrong_step"}
	for commit in commits:
		var res := commit_card(ctx, commit.from_investigator, commit.card_id)
		if not res.ok:
			return res
	ctx.current_step = AhcEnums.SkillTestStep.ST_2_COMMIT
	_advance_step(AhcEnums.SkillTestStep.ST_2_COMMIT, ctx)
	_open_player_window(ctx, AhcEnums.PlayerWindow.PW_SKILL_TEST_AFTER_COMMIT)
	return {"ok": true}


func commit_card(ctx: SkillTestContext, from_inv: StringName, card_id: StringName) -> Dictionary:
	var store := _game_ctx.registrations if _game_ctx != null else null
	var peril_reason := RestrictionEvaluator.block_reason(
		RestrictionEvaluator.Intent.COMMIT_TO_TEST,
		from_inv,
		store,
		ctx
	)
	if peril_reason != &"":
		return {"ok": false, "error": RestrictionEvaluator.commit_block_error(peril_reason)}
	var performer := _state.registry.get_investigator(ctx.performing_investigator)
	var committer := _state.registry.get_investigator(from_inv)
	if performer == null or committer == null:
		return {"ok": false, "error": "missing_investigator"}
	if from_inv != ctx.performing_investigator:
		if ctx.ally_committed:
			return {"ok": false, "error": "ally_already_committed"}
		if not performer.shares_location_with(committer):
			return {"ok": false, "error": "not_same_location"}
	var card := _state.registry.get_card(card_id)
	if card == null or card.zone != AhcEnums.Zone.HAND:
		return {"ok": false, "error": "not_in_hand"}
	if card.owner_id != from_inv and card.controller_id != from_inv:
		return {"ok": false, "error": "not_controller"}
	if not committer.hand.has(card_id):
		return {"ok": false, "error": "not_in_hand"}
	var bonus := _matching_icon_bonus(card, ctx.skill)
	if bonus <= 0:
		return {"ok": false, "error": "no_matching_icon"}
	if card.max_committed_per_test >= 0:
		var title_count := _count_committed_by_definition(ctx, card.id.definition_id)
		if title_count >= card.max_committed_per_test:
			return {"ok": false, "error": "max_committed"}
	ctx.committed.append(CommittedCard.create(card_id, from_inv, bonus))
	if from_inv != ctx.performing_investigator:
		ctx.ally_committed = true
	if _game_ctx != null and _game_ctx.mutator != null:
		FaceVisibilitySync.after_commit(_game_ctx.mutator, card_id)
	return {"ok": true}


func resolve_reveal_chain(ctx: SkillTestContext) -> void:
	## 框架日程：ST.3 一次 → ST.4 一次。禁止 ST.3↔ST.4 同帧 while。
	## ST.4 内 nest 隐式符号能力；「Reveal another」再入 ST.3（无 PW）。
	if ctx.current_step != AhcEnums.SkillTestStep.ST_2_COMMIT:
		return
	step_reveal_token(ctx)
	step_apply_symbol_effects(ctx)
	## ST.4 框架步结束 → PW_AFTER_REVEAL（窗内能力揭示仍走 on_resolved_reveal）→ ST.5。
	## *If revealed* 已在各次 resolved 结算时 eager 触发，不再固定时点读账本。
	_open_player_window(ctx, AhcEnums.PlayerWindow.PW_SKILL_TEST_AFTER_REVEAL)


func continue_after_reveal_window(ctx: SkillTestContext) -> void:
	_snapshot_if_revealed(ctx)
	step_calculate_modified_value(ctx)
	step_determine_success(ctx)


## 一枚 token 已定案为 resolved：驱动 if_revealed_watchers（紧贴揭示）。
func notify_resolved_reveal(ctx: SkillTestContext, token: ChaosToken) -> void:
	if ctx == null or token == null:
		return
	_dispatch_if_revealed(ctx, token.kind)


func _on_bag_resolved_reveal(token: ChaosToken, _rec: ChaosRevealRecord) -> void:
	var ctx := current_context()
	if ctx == null:
		return
	notify_resolved_reveal(ctx, token)


func _dispatch_if_revealed(ctx: SkillTestContext, kind: AhcEnums.ChaosTokenKind) -> void:
	var kind_i := int(kind)
	for entry in ctx.if_revealed_watchers:
		if typeof(entry) != TYPE_DICTIONARY:
			continue
		if not _watcher_matches_kind(entry, kind_i):
			continue
		var cb: Variant = entry.get("on_match")
		if typeof(cb) != TYPE_CALLABLE or not (cb as Callable).is_valid():
			continue
		var mode: StringName = entry.get("mode", &"any")
		if mode == &"each":
			## for-each：每枚 resolved 一次，不自肃。
			(cb as Callable).call(ctx, kind_i, 1)
			continue
		## any / binary：自肃 — 本检定至多一次。
		if bool(entry.get("fired", false)):
			continue
		entry["fired"] = true
		(cb as Callable).call(ctx, kind_i, 1)
	if _timing:
		_timing.emit_timing(
			&"skill_test_if_revealed",
			{"test_id": ctx.id, "kind": kind_i}
		)


func _watcher_matches_kind(entry: Dictionary, kind_i: int) -> bool:
	var kinds_raw: Variant = entry.get("kinds", null)
	if kinds_raw is Array:
		for k in kinds_raw as Array:
			if int(k) == kind_i:
				return true
		return false
	return int(entry.get("kind", -1)) == kind_i


func _snapshot_if_revealed(ctx: SkillTestContext) -> void:
	var bag := _state.chaos_bag
	ctx.if_revealed_snapshot = {
		"scope_id": bag.reveal_scope_id,
		"resolved": bag.resolved_records().duplicate(),
		"revealed": bag.revealed_records().duplicate(),
		"uncanceled": bag.revealed_records().duplicate(),
	}


func step_reveal_token(ctx: SkillTestContext) -> ChaosToken:
	ctx.current_step = AhcEnums.SkillTestStep.ST_3_REVEAL
	ctx.reveal_batch_start = ctx.revealed_tokens.size()
	if _game_ctx != null and _game_ctx.sequence_catalog != null:
		## WHEN：将要揭示反应挂 pending；RESOLVE：意图规划并离袋。
		_game_ctx.sequence_catalog.run(
			_game_ctx,
			&"seq.chaos.reveal",
			{
				"inv_id": ctx.performing_investigator,
				"test_id": ctx.id,
				"skill_test_ctx": ctx,
			}
		)
	else:
		var abilities: Array = ctx.pending_reveal_replace.duplicate()
		ctx.pending_reveal_replace.clear()
		var gate: PlayerInteractionGate = _game_ctx.interaction if _game_ctx != null else null
		var plan: Dictionary = ChaosRevealIntentPlanner.plan_and_reveal(
			_state.chaos_bag,
			1,
			abilities,
			gate,
			_game_ctx,
			ctx.performing_investigator,
			&"skill_test"
		)
		ctx.last_reveal_intent = plan
		var resolved_fb: Array = plan.get("resolved", [])
		for item in resolved_fb:
			if item is ChaosToken:
				ctx.revealed_tokens.append(item as ChaosToken)
		_state.chaos_bag.notify_resolved_tokens(resolved_fb)
	_advance_step(AhcEnums.SkillTestStep.ST_3_REVEAL, ctx)
	if ctx.revealed_tokens.is_empty():
		return null
	return ctx.revealed_tokens[ctx.revealed_tokens.size() - 1]


func step_apply_symbol_effects(ctx: SkillTestContext) -> bool:
	## 框架 ST.4：对本批 resolved 逐枚 nest 隐式符号能力（非与 ST.3 内联 while）。
	ctx.current_step = AhcEnums.SkillTestStep.ST_4_SYMBOL
	var asked_reveal_another := false
	var start := clampi(ctx.reveal_batch_start, 0, ctx.revealed_tokens.size())
	## range 固定本批；nest 再揭追加的 token 只在符号能力内处理，不回扫。
	var end := ctx.revealed_tokens.size()
	for i in range(start, end):
		var token: ChaosToken = ctx.revealed_tokens[i]
		if token == null:
			continue
		_initiate_symbol_ability(ctx, token)
		if token.reveal_another:
			asked_reveal_another = true
	ctx.current_step = AhcEnums.SkillTestStep.ST_4_SYMBOL
	_advance_step(AhcEnums.SkillTestStep.ST_4_SYMBOL, ctx)
	return asked_reveal_another


## Nest：发起本枚 token 的隐式符号能力。Reveal another → 再入 ST.3，再 nest 新批符号能力。
func _initiate_symbol_ability(ctx: SkillTestContext, token: ChaosToken) -> void:
	ctx.current_step = AhcEnums.SkillTestStep.ST_4_SYMBOL
	_apply_token_effect(ctx, token)
	if not token.reveal_another:
		return
	## 嵌套/再入 ST.3（无 Player Window）；不把 ST.3/ST.4 写成同级循环。
	step_reveal_token(ctx)
	var nested_start := clampi(ctx.reveal_batch_start, 0, ctx.revealed_tokens.size())
	for j in range(nested_start, ctx.revealed_tokens.size()):
		var nested_tok: ChaosToken = ctx.revealed_tokens[j]
		if nested_tok == null:
			continue
		_initiate_symbol_ability(ctx, nested_tok)
	ctx.current_step = AhcEnums.SkillTestStep.ST_4_SYMBOL


## FAQ 1.38 / OQ-04-DIFF-BIND：按绑定解析当前难度并写入 `ctx.difficulty` 缓存。
## 可变难度在检定中跟踪依赖量；ST.6 读取后该次成败不再因后续变化重算。
func resolve_difficulty(ctx: SkillTestContext) -> int:
	var value := 0
	match ctx.difficulty_bind:
		&"shroud":
			var loc_id := ctx.target_location_id
			if loc_id == &"":
				var inv_sh := _state.registry.get_investigator(ctx.performing_investigator)
				if inv_sh != null:
					loc_id = inv_sh.location_tag
			var loc := _state.registry.get_location(loc_id)
			var printed := loc.shroud if loc != null else 0
			if _modifiers != null:
				var shroud_q := ModifierQuery.new()
				shroud_q.controller_id = ctx.performing_investigator
				shroud_q.stat = AhcEnums.StatRef.SHROUD
				value = _modifiers.compute(printed, shroud_q)
			else:
				value = printed
		&"enemy_fight":
			var enemy_f := _state.registry.get_enemy(ctx.target_enemy_id)
			value = enemy_f.fight if enemy_f != null else 0
		&"enemy_evade":
			var enemy_e := _state.registry.get_enemy(ctx.target_enemy_id)
			value = enemy_e.evade if enemy_e != null else 0
		&"hand_count":
			## 投入牌多在 ST.8 才出手牌区；FAQ Empyrean：ST.2 投入即计入手牌减少。
			var inv_h := _state.registry.get_investigator(ctx.performing_investigator)
			if inv_h == null:
				value = 0
			else:
				value = inv_h.hand.size()
				for commit in ctx.committed:
					if (
						commit.from_investigator == ctx.performing_investigator
						and inv_h.hand.has(commit.card_id)
					):
						value -= 1
		_:
			## literal / 空：沿用已写入的字面难度。
			value = ctx.difficulty
	value = maxi(value, 0)
	ctx.difficulty = value
	return value


func step_calculate_modified_value(ctx: SkillTestContext) -> int:
	ctx.current_step = AhcEnums.SkillTestStep.ST_5_CALCULATE
	## 自动成功比较前先按绑定刷新难度（跟踪至 ST.6 锁定）。
	resolve_difficulty(ctx)
	var inv := _state.registry.get_investigator(ctx.performing_investigator)
	var base := inv.get_skill(ctx.skill) if inv else 0
	var commit_bonus := 0
	for c in ctx.committed:
		commit_bonus += c.icon_bonus
	var reg_bonus := 0
	if _modifiers:
		var q := ModifierQuery.new()
		q.controller_id = ctx.performing_investigator
		q.stat = _skill_to_stat(ctx.skill)
		reg_bonus = _modifiers.compute(0, q)
	ctx.modified_value = base + commit_bonus + reg_bonus + ctx.chaos_modifier
	if ctx.auto_success:
		ctx.modified_value = maxi(ctx.modified_value, ctx.difficulty)
	if ctx.auto_fail:
		ctx.modified_value = 0
	ctx.modified_value = maxi(ctx.modified_value, 0)
	_advance_step(AhcEnums.SkillTestStep.ST_5_CALCULATE, ctx)
	return ctx.modified_value


func step_determine_success(ctx: SkillTestContext) -> bool:
	ctx.current_step = AhcEnums.SkillTestStep.ST_6_RESOLVE_RESULT
	## ST.6：锁定本效果对可变难度的读取（FAQ 1.38）。
	resolve_difficulty(ctx)
	var effective_difficulty := 0 if ctx.auto_success else ctx.difficulty
	if ctx.auto_fail:
		ctx.success = false
	else:
		ctx.success = ctx.modified_value >= effective_difficulty
	## fail_by 域：有意义时 ≥ 0（成功=0；禁负）。无 IR 下限字段。
	## - 数值失败：difficulty−modified（持平算成功 → 通常 ≥1）。
	## - auto_fail：ST.5 已将 modified 视为 0 → fail_by=difficulty，**仍有意义**（≠ 只改成败）。
	## - **只改成败、不改技能值**：fail_by **失去意义**——禁止用难度/0 冒充差值；读 fail_by 的 Cond 不得当真。
	## fail_by_at_least 的 n≥1 只是条件阈值，不是值域地板。
	if ctx.success:
		ctx.fail_by = 0
	elif ctx.auto_fail:
		## ST.5 已把技能视为 0；与 maxi(difficulty − 0, 0) 同构。难度 0 时仍强制失败。
		ctx.fail_by = maxi(ctx.difficulty, 0)
	else:
		ctx.fail_by = maxi(ctx.difficulty - ctx.modified_value, 0)
	_advance_step(AhcEnums.SkillTestStep.ST_6_RESOLVE_RESULT, ctx)
	## 可拆 ST.6 信封：AFTER 窗 Cond 读 success / performing / test_kind（Lita 等）。
	_nest_st6_determine(ctx)
	return ctx.success


## 压 `seq.skill_test.st_6_determine`，payload 灌 IR step 字段。
func _nest_st6_determine(ctx: SkillTestContext) -> void:
	if ctx == null or _game_ctx == null or _game_ctx.sequence_catalog == null:
		return
	if not _game_ctx.sequence_catalog.has_flow(&"seq.skill_test.st_6_determine"):
		return
	var succeed_by := 0
	if ctx.success:
		succeed_by = maxi(ctx.modified_value - ctx.difficulty, 0)
	var target: StringName = ctx.target_enemy_id
	if target == &"":
		target = ctx.target_location_id
	var params := {
		"inv_id": ctx.performing_investigator,
		"controller_id": ctx.performing_investigator,
		"performing": ctx.performing_investigator,
		"performing_investigator": ctx.performing_investigator,
		"actor": ctx.performing_investigator,
		"success": ctx.success,
		"fail_by": ctx.fail_by,
		"succeed_by": succeed_by,
		"test_kind": ctx.test_kind,
		"skill": ctx.skill,
		"test_id": ctx.id,
		"target": target,
		"target_enemy_id": ctx.target_enemy_id,
		"location_id": ctx.target_location_id,
		"modified_value": ctx.modified_value,
		"difficulty": ctx.difficulty,
	}
	_game_ctx.sequence_catalog.nest(
		_game_ctx, &"seq.skill_test.st_6_determine", params
	)


func _stamp_st6_step_fields(ctx: SkillTestContext) -> void:
	if ctx == null or _game_ctx == null or _game_ctx.sequences == null:
		return
	var succeed_by := 0
	if ctx.success:
		succeed_by = maxi(ctx.modified_value - ctx.difficulty, 0)
	_game_ctx.sequences.patch_trigger_payload(
		{
			"success": ctx.success,
			"fail_by": ctx.fail_by,
			"succeed_by": succeed_by,
			"test_kind": ctx.test_kind,
			"performing": ctx.performing_investigator,
			"performing_investigator": ctx.performing_investigator,
		}
	)


func step_apply_results(ctx: SkillTestContext) -> Dictionary:
	ctx.current_step = AhcEnums.SkillTestStep.ST_7_APPLY
	## 可拆 ST.7 信封：payload 供投入技能 Cond / 地点指称。
	if (
		_game_ctx != null
		and _game_ctx.sequence_catalog != null
		and _game_ctx.sequence_catalog.has_flow(&"seq.skill_test.st_7_apply")
	):
		_game_ctx.sequence_catalog.nest(
			_game_ctx, &"seq.skill_test.st_7_apply", _st7_payload(ctx)
		)
	else:
		apply_st7_inline(ctx)
	_advance_step(AhcEnums.SkillTestStep.ST_7_APPLY, ctx)
	return {"ok": true, "applied": ctx.st7_apply_log.duplicate()}


func apply_st7_inline(ctx: SkillTestContext) -> Dictionary:
	if ctx == null:
		return {"ok": false, "error": "no_test", "applied": []}
	## FAQ：本批效果先确定，再内联 one at a time（非 Simultaneous flush）。
	SkillTestSt7Composition.bridge_legacy_callables(ctx)
	SkillTestSt7Composition.enqueue_committed_skills(ctx, _game_ctx)
	var batch: Array = SkillTestSt7Composition.collect_batch(ctx)
	ctx.st7_apply_log.clear()
	for raw in batch:
		var entry: SkillTestSt7Result = raw as SkillTestSt7Result
		if entry == null or not entry.effect.is_valid():
			continue
		ctx.st7_apply_log.append(entry.label)
		entry.effect.call(ctx)
	if ctx.success:
		ctx.success_applied = true
	else:
		ctx.fail_applied = true
	return {"ok": true, "applied": ctx.st7_apply_log.duplicate()}


func _st7_payload(ctx: SkillTestContext) -> Dictionary:
	var succeed_by := 0
	if ctx.success:
		succeed_by = maxi(ctx.modified_value - ctx.difficulty, 0)
	var target: StringName = ctx.target_enemy_id
	if target == &"":
		target = ctx.target_location_id
	return {
		"inv_id": ctx.performing_investigator,
		"controller_id": ctx.performing_investigator,
		"performing": ctx.performing_investigator,
		"performing_investigator": ctx.performing_investigator,
		"actor": ctx.performing_investigator,
		"success": ctx.success,
		"fail_by": ctx.fail_by,
		"succeed_by": succeed_by,
		"test_kind": ctx.test_kind,
		"skill": ctx.skill,
		"test_id": ctx.id,
		"target": target,
		"target_enemy_id": ctx.target_enemy_id,
		"location_id": ctx.target_location_id,
		"location": ctx.target_location_id,
		"modified_value": ctx.modified_value,
		"difficulty": ctx.difficulty,
	}


func step_end(ctx: SkillTestContext, game_ctx: GameContext = null) -> void:
	ctx.current_step = AhcEnums.SkillTestStep.ST_8_END
	_discard_committed(ctx)
	_state.chaos_bag.return_all_revealed()
	_state.chaos_bag.end_reveal_scope()
	if _stack.size() > 0 and _stack[_stack.size() - 1] == ctx:
		_stack.pop_back()
	## 嵌套检定可能仍在栈上；仅栈空时卸回调。
	if _stack.is_empty():
		_state.chaos_bag.on_resolved_reveal = Callable()
	_sync_stack(game_ctx)
	## ST.8：卸 THIS_SKILL_TEST lasting。
	if game_ctx != null and game_ctx.registrations != null:
		game_ctx.registrations.tick_duration(AhcEnums.DurationAnchorKind.THIS_SKILL_TEST)
	_advance_step(AhcEnums.SkillTestStep.ST_8_END, ctx)
	if _timing:
		_timing.emit_timing(&"skill_test_ends", {"test_id": ctx.id})
	for nested in ctx.pending_nested_tests:
		_pending_nested.append(nested)
	_drain_pending_nested(game_ctx)


func run_full_test(
	ctx: SkillTestContext,
	game_ctx: GameContext = null,
	commits: Array[CommittedCard] = [],
	on_begin: CompositionNode = null,
	on_determine: CompositionNode = null,
	after_body: CompositionNode = null
) -> SkillTestResult:
	begin_test(ctx, game_ctx)
	## ST.1：检定已存在 → 装载 on_begin（THIS_SKILL_TEST Register）。
	if on_begin != null and game_ctx != null:
		CompositionMount.resolve_ability(
			game_ctx,
			on_begin,
			ctx.performing_investigator,
			&"skill_test:on_begin",
			&""
		)
	step_commit(ctx, commits)
	close_player_window(ctx)
	resolve_reveal_chain(ctx)
	close_player_window(ctx)
	continue_after_reveal_window(ctx)
	## ST.6 已锁定 success / fail_by / succeed_by；先写入当前帧再跑 on_determine。
	_stamp_st6_step_fields(ctx)
	if on_determine != null and game_ctx != null:
		CompositionMount.resolve_ability(
			game_ctx,
			on_determine,
			ctx.performing_investigator,
			&"skill_test:on_determine",
			&""
		)
	step_apply_results(ctx)
	if game_ctx != null:
		RetaliateAlertResolver.resolve_post_st7(game_ctx, ctx)
	## 纸面 *after this test / attack resolves*：ST.7 与反击/警戒之后、ST.8 之前。
	if after_body != null and game_ctx != null:
		_stamp_st6_step_fields(ctx)
		CompositionMount.resolve_ability(
			game_ctx,
			after_body,
			ctx.performing_investigator,
			&"skill_test:after",
			&""
		)
	step_end(ctx, game_ctx)
	var result := SkillTestResult.new()
	result.context = ctx
	result.success = ctx.success
	result.modified_value = ctx.modified_value
	result.fail_by = ctx.fail_by
	return result


func close_player_window(ctx: SkillTestContext) -> void:
	ctx.waiting_player_window = false


func queue_nested_test(parent: SkillTestContext, child: SkillTestContext) -> void:
	child.nested_depth = parent.nested_depth + 1
	child.encounter_resolution_id = parent.encounter_resolution_id
	if _game_ctx != null and _game_ctx.memory != null:
		EncounterPeril.sync_test_context_from_frame(child, _game_ctx)
	else:
		child.peril = parent.peril
	parent.pending_nested_tests.append(child)


func current_context() -> SkillTestContext:
	if _stack.is_empty():
		return null
	return _stack[_stack.size() - 1]


func skill_test_step_count(kind: AhcEnums.SkillTestStep) -> int:
	var n := 0
	for rec in _events.get_records():
		if rec.kind == AhcEnums.EventRecordKind.SKILL_TEST_STEP and rec.skill_test_step == kind:
			n += 1
	return n


func _drain_pending_nested(game_ctx: GameContext) -> void:
	while not _pending_nested.is_empty():
		var child: SkillTestContext = _pending_nested.pop_front()
		run_full_test(child, game_ctx)


func _discard_committed(ctx: SkillTestContext) -> void:
	for commit in ctx.committed:
		var card := _state.registry.get_card(commit.card_id)
		if card == null:
			continue
		var inv := _state.registry.get_investigator(commit.from_investigator)
		if inv == null:
			continue
		inv.hand.erase(commit.card_id)
		card.zone = AhcEnums.Zone.DISCARD
		inv.discard.append(commit.card_id)
		if _game_ctx != null and _game_ctx.mutator != null:
			FaceVisibilitySync.after_discard(_game_ctx.mutator, commit.card_id)


func _apply_token_effect(ctx: SkillTestContext, token: ChaosToken) -> void:
	## ST.4：规则自带 Bless/Curse 先于参考卡 / Elder Sign。
	if BlessCurseRules.try_apply(ctx, token):
		return
	## 参考卡隐式符号能力（空白则跳过印刷条）；Elder Sign 走调查员印刷。
	ScenarioReferenceApplier.apply_token(_game_ctx, ctx, token, _state)


func _matching_icon_bonus(card: CardInstance, skill: AhcEnums.SkillType) -> int:
	var key := _skill_icon_key(skill)
	if int(card.skill_icons.get(key, 0)) > 0 or int(card.skill_icons.get(&"wild", 0)) > 0:
		return 1
	return 0


func _count_committed_by_definition(ctx: SkillTestContext, definition_id: StringName) -> int:
	var count := 0
	for commit in ctx.committed:
		var card := _state.registry.get_card(commit.card_id)
		if card and card.id.definition_id == definition_id:
			count += 1
	return count


func _open_player_window(ctx: SkillTestContext, window: AhcEnums.PlayerWindow) -> void:
	ctx.waiting_player_window = true
	ctx.pending_player_window = window
	if _game_ctx != null and _game_ctx.player_window_intents != null:
		_game_ctx.player_window_intents.begin_window()


func _advance_step(step: AhcEnums.SkillTestStep, ctx: SkillTestContext) -> void:
	ctx.current_step = step
	_events.append_skill_test(step, _state.compute_state_hash(), {"test_id": ctx.id})
	_log.log(AhcEnums.LogCategory.SKILL_TEST, "st:%s" % step, {"test_id": ctx.id})


func _sync_stack(game_ctx: GameContext) -> void:
	if game_ctx == null:
		return
	game_ctx.skill_test_stack = _stack.duplicate()


func _skill_icon_key(skill: AhcEnums.SkillType) -> StringName:
	match skill:
		AhcEnums.SkillType.WILLPOWER:
			return &"willpower"
		AhcEnums.SkillType.INTELLECT:
			return &"intellect"
		AhcEnums.SkillType.COMBAT:
			return &"combat"
		AhcEnums.SkillType.AGILITY:
			return &"agility"
	return &""


func _skill_to_stat(skill: AhcEnums.SkillType) -> AhcEnums.StatRef:
	match skill:
		AhcEnums.SkillType.WILLPOWER:
			return AhcEnums.StatRef.SKILL_WILLPOWER
		AhcEnums.SkillType.INTELLECT:
			return AhcEnums.StatRef.SKILL_INTELLECT
		AhcEnums.SkillType.COMBAT:
			return AhcEnums.StatRef.SKILL_COMBAT
		AhcEnums.SkillType.AGILITY:
			return AhcEnums.StatRef.SKILL_AGILITY
	return AhcEnums.StatRef.SKILL_WILLPOWER
