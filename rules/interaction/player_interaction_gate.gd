class_name PlayerInteractionGate
extends RefCounted

## Rules 层唯一玩家决策入口（headless / UI 共用）。见 docs/design/16-player-interaction.md
## 默认自动选用：未显式确认时一律 DefaultChoiceResolver.compute_default（无 deadline UI）。

var resolver: ChoiceResolver = DefaultChoiceResolver.new()
## 最近一次 ask 是否采用了默认（测试 / 日志可读）。
var last_used_default: bool = false


func ask(request: ChoiceRequest, ctx: GameContext) -> Variant:
	if request == null:
		return null
	var outcome: Dictionary = {}
	if resolver != null:
		outcome = resolver.resolve_choice(request)
	else:
		outcome = {
			"pick": DefaultChoiceResolver.compute_default(request),
			"used_default": true,
		}
	var picked: Variant = outcome.get("pick")
	var used_default := bool(outcome.get("used_default", true))
	## 显式应答为 null 且仍须有值 → 回落默认（流程不挂死）。
	if picked == null:
		var fallback: Variant = DefaultChoiceResolver.compute_default(request)
		if fallback != null or _null_is_valid_default(request):
			picked = fallback
			used_default = true
	last_used_default = used_default
	_record_choice(request, picked, used_default, ctx)
	return picked


func _null_is_valid_default(request: ChoiceRequest) -> bool:
	if request == null:
		return false
	return (
		request.kind == AhcEnums.ChoiceKind.PICK_MULTI and request.min_picks <= 0
	)


func _record_choice(
	request: ChoiceRequest,
	picked: Variant,
	used_default: bool,
	ctx: GameContext
) -> void:
	var payload := {
		"kind": request.kind,
		"prompt_id": request.prompt_id,
		"decider": request.decider_id,
		"picked": picked,
		"used_default": used_default,
		"default_policy": request.resolved_default_policy(),
		"default_index": request.default_index,
		"deadline_ms": request.deadline_ms,
	}
	if ctx != null and ctx.log != null:
		ctx.log.log(AhcEnums.LogCategory.SYSTEM, "interaction:choice", payload)
	if ctx != null and ctx.events != null:
		ctx.events.append(AhcEnums.EventRecordKind.INTERACTION_CHOICE, payload)


func ask_use_ability(
	handler: Variant,
	controller_id: StringName,
	ctx: GameContext,
	default_use: bool = false,
	prompt_id: StringName = &"reaction:use"
) -> bool:
	var req: ChoiceRequest = ChoiceRequest.new()
	req.kind = AhcEnums.ChoiceKind.USE_ABILITY
	req.decider_id = controller_id
	req.prompt_id = prompt_id
	req.options = [handler]
	req.context = {"handler": handler}
	req.default_index = 1 if default_use else 0
	req.default_policy = &"first_option" if default_use else &"skip"
	var pick: Variant = ask(req, ctx)
	if pick is bool:
		return pick
	return pick != null


## 时点响应窗：控制者是否将可选响应加入意愿池（16 §7.1）。
func ask_willingness_join(
	handler: Variant,
	controller_id: StringName,
	ctx: GameContext
) -> bool:
	return ask_use_ability(
		handler, controller_id, ctx, false, &"willingness:join"
	)


## 意愿池内队长每次放行 1 条；options 为稳定 id（常为 source_id）。
func ask_pick_willingness(
	option_ids: Array,
	lead_id: StringName,
	ctx: GameContext
) -> Variant:
	return ask_pick_option(option_ids, lead_id, &"willingness:pick", ctx)


func ask_optional_effect(
	controller_id: StringName,
	prompt_id: StringName,
	ctx: GameContext,
	default_use: bool = false
) -> bool:
	var req: ChoiceRequest = ChoiceRequest.new()
	req.kind = AhcEnums.ChoiceKind.OPTIONAL_EFFECT
	req.decider_id = controller_id
	req.prompt_id = prompt_id
	req.options = [false, true]
	req.default_index = 1 if default_use else 0
	req.default_policy = &"first_option" if default_use else &"skip"
	var pick: Variant = ask(req, ctx)
	if pick is bool:
		return pick
	return bool(pick)


func ask_order_simultaneous(
	items: Array,
	lead_id: StringName,
	prompt_id: StringName,
	ctx: GameContext
) -> Array:
	if items.size() <= 1:
		return items.duplicate()
	var req: ChoiceRequest = ChoiceRequest.new()
	req.kind = AhcEnums.ChoiceKind.ORDER_SIMULTANEOUS
	req.decider_id = lead_id
	req.prompt_id = prompt_id
	req.options = [items.duplicate()]
	req.context = {"count": items.size()}
	req.default_policy = &"first_option"
	var pick: Variant = ask(req, ctx)
	if pick is Array:
		return pick
	return items.duplicate()


func ask_pick_option(
	option_ids: Array,
	controller_id: StringName,
	prompt_id: StringName,
	ctx: GameContext
) -> Variant:
	if option_ids.is_empty():
		return null
	var req: ChoiceRequest = ChoiceRequest.new()
	req.kind = AhcEnums.ChoiceKind.PICK_OPTION
	req.decider_id = controller_id
	req.prompt_id = prompt_id
	req.options = option_ids.duplicate()
	req.default_index = 0
	req.default_policy = &"first_option"
	## 唯一选项也走 ask → 默认自动选用并记 used_default。
	return ask(req, ctx)


func ask_pick_target(
	candidates: Array,
	controller_id: StringName,
	prompt_id: StringName,
	ctx: GameContext
) -> Variant:
	if candidates.is_empty():
		return null
	var req: ChoiceRequest = ChoiceRequest.new()
	req.kind = AhcEnums.ChoiceKind.PICK_TARGET
	req.decider_id = controller_id
	req.prompt_id = prompt_id
	req.options = candidates.duplicate()
	req.default_index = 0
	req.default_policy = &"first_option"
	req.deadline_ms = -1
	var pick: Variant = ask(req, ctx)
	if pick == null:
		return DefaultChoiceResolver.compute_default(req)
	return pick


## 已分配点数上的份额确认（01684 `assign_amount`）。不是伤/恐 Assign PI。
func ask_assign_amount(
	game_ctx: GameContext,
	inv_id: StringName,
	legs: Array,
	prompt_id: StringName = &"assign:amount",
	max_total: int = 5
) -> Array:
	var defaults: Array = []
	var left := maxi(max_total, 0)
	for raw in legs:
		if left <= 0:
			break
		if not (raw is Dictionary):
			continue
		var d: Dictionary = (raw as Dictionary).duplicate(true)
		var take := mini(int(d.get("max", d.get("amount", 0))), left)
		if take <= 0:
			continue
		d["amount"] = take
		defaults.append(d)
		left -= take
	var req := ChoiceRequest.new()
	req.kind = AhcEnums.ChoiceKind.ASSIGN_AMOUNT
	req.decider_id = inv_id
	req.prompt_id = prompt_id
	req.options = defaults.duplicate(true)
	req.context = {"candidates": legs.duplicate(true), "max_total": maxi(max_total, 0)}
	req.default_policy = &"first_option"
	req.deadline_ms = -1
	var pick: Variant = ask(req, game_ctx)
	if pick is Array:
		return (pick as Array).duplicate(true)
	last_used_default = true
	return defaults.duplicate(true)


## Assign 伤害：静态会话；确认腿表或逾期用默认（DamageAssigner）。
func ask_assign_damage(
	game_ctx: GameContext,
	inv_id: StringName,
	amount: int,
	is_direct: bool = false,
	reserved_legs: Array = [],
	prompt_id: StringName = &"assign:damage"
) -> Array:
	return _ask_assign_investigator(
		game_ctx, inv_id, &"damage", amount, is_direct, reserved_legs, prompt_id
	)


## Assign 恐惧：同上。
func ask_assign_horror(
	game_ctx: GameContext,
	inv_id: StringName,
	amount: int,
	is_direct: bool = false,
	reserved_legs: Array = [],
	prompt_id: StringName = &"assign:horror"
) -> Array:
	return _ask_assign_investigator(
		game_ctx, inv_id, &"horror", amount, is_direct, reserved_legs, prompt_id
	)


## 外向 among（04305 形）：在给定候选 id 间分配 amount；默认全量 primary。
func ask_assign_among(
	game_ctx: GameContext,
	decider_id: StringName,
	kind: StringName,
	amount: int,
	subjects: Array,
	prompt_id: StringName = &"assign:among"
) -> Array:
	var total := maxi(amount, 0)
	var empty: Array = []
	if total <= 0 or subjects.is_empty():
		return empty
	var defaults: Array = DamageAssigner.default_among(subjects, total)
	var candidates: Array = []
	for sid_v in subjects:
		var sid: StringName = sid_v as StringName
		var cap := DealSubject.damage_capacity(game_ctx, sid, decider_id)
		if kind == &"horror" and DealSubject.classify(game_ctx, sid) == DealSubject.KIND_ENEMY:
			continue
		candidates.append(
			{
				"id": sid,
				"bearer": DealSubject.classify(game_ctx, sid),
				"capacity": cap,
				"amount": 0,
			}
		)
	if candidates.is_empty():
		return empty
	## 合法目标只有一个：仍完成 Assign，但不把唯一分法再问一遍。
	if candidates.size() == 1:
		var only_id: StringName = (candidates[0] as Dictionary).get("id", &"")
		return [{"id": only_id, "amount": total}]
	var choice_kind := (
		AhcEnums.ChoiceKind.ASSIGN_HORROR if kind == &"horror" else AhcEnums.ChoiceKind.ASSIGN_DAMAGE
	)
	var req := ChoiceRequest.new()
	req.kind = choice_kind
	req.decider_id = decider_id
	req.prompt_id = prompt_id
	req.options = defaults.duplicate(true)
	req.context = {
		"pending_total": total,
		"candidates": candidates,
		"constraints": [],
		"kind": kind,
		"mode": &"among",
		"subjects": subjects.duplicate(),
	}
	req.default_policy = &"first_option"
	req.deadline_ms = -1
	var pick: Variant = ask(req, game_ctx)
	if pick is Array and DamageAssigner.validate_among(subjects, total, pick as Array):
		return (pick as Array).duplicate(true)
	## 非法确认 → 默认腿；记作 used_default。
	last_used_default = true
	return defaults.duplicate(true)


func _ask_assign_investigator(
	game_ctx: GameContext,
	inv_id: StringName,
	kind: StringName,
	amount: int,
	is_direct: bool,
	reserved_legs: Array,
	prompt_id: StringName
) -> Array:
	var total := maxi(amount, 0)
	var empty: Array = []
	if game_ctx == null or inv_id == &"" or total <= 0:
		return empty
	var defaults: Array = []
	if reserved_legs.is_empty():
		defaults = DamageAssigner.default_assignment(
			game_ctx, inv_id, kind, total, is_direct
		)
	else:
		defaults = DamageAssigner.assign_delta(
			game_ctx, inv_id, kind, total, is_direct, reserved_legs
		)
	var choice_kind := (
		AhcEnums.ChoiceKind.ASSIGN_HORROR if kind == &"horror" else AhcEnums.ChoiceKind.ASSIGN_DAMAGE
	)
	var req := ChoiceRequest.new()
	req.kind = choice_kind
	req.decider_id = inv_id
	req.prompt_id = prompt_id
	req.options = defaults.duplicate(true)
	req.context = {
		"pending_total": total,
		"candidates": DamageAssigner.candidate_entries(
			game_ctx, inv_id, kind, is_direct, reserved_legs
		),
		"constraints": DamageAssigner.constraint_summaries(
			game_ctx, inv_id, kind, is_direct
		),
		"kind": kind,
		"inv_id": inv_id,
		"direct": is_direct,
		"reserved_legs": reserved_legs.duplicate(true) if not reserved_legs.is_empty() else [],
		"mode": &"investigator",
	}
	req.default_policy = &"first_option"
	req.deadline_ms = -1
	var pick: Variant = ask(req, game_ctx)
	if (
		pick is Array
		and DamageAssigner.validate(
			game_ctx, inv_id, kind, is_direct, total, pick as Array, reserved_legs
		)
	):
		return (pick as Array).duplicate(true)
	## 非法确认 → 默认腿；记作 used_default。
	last_used_default = true
	return defaults.duplicate(true)


## 混沌标记多选（Olive 选 resolve 子集；seal 选哪枚等）。
func ask_chaos_pick(
	candidates: Array,
	min_picks: int,
	max_picks: int,
	controller_id: StringName,
	prompt_id: StringName,
	ctx: GameContext
) -> Variant:
	if candidates.is_empty():
		return [] if min_picks <= 0 else null
	var req: ChoiceRequest = ChoiceRequest.new()
	req.kind = AhcEnums.ChoiceKind.CHAOS_PICK
	req.decider_id = controller_id
	req.prompt_id = prompt_id
	req.options = candidates.duplicate()
	req.min_picks = mini(min_picks, candidates.size())
	req.max_picks = clampi(max_picks, req.min_picks, candidates.size())
	req.default_index = 0
	req.default_policy = &"first_option"
	req.deadline_ms = -1
	var pick: Variant = ask(req, ctx)
	if pick == null:
		pick = DefaultChoiceResolver.compute_default(req)
		last_used_default = true
	if pick is Array:
		return pick
	if pick != null:
		return [pick]
	return []


## 通用选择：按 SelectionSpec 建 ChoiceRequest，确认后由调用方 ChoiceBind。
func ask_selection(
	spec: SelectionSpec,
	candidates: Array,
	controller_id: StringName,
	ctx: GameContext
) -> Variant:
	if spec == null:
		return null
	## 不足 min_picks → 无法满足基数（min=0 时允许空候选 → 选无）。
	if candidates.size() < spec.min_picks:
		return null
	if candidates.is_empty():
		return [] if spec.min_picks <= 0 else null
	var decider := controller_id
	if spec.decider == &"lead" and ctx != null and ctx.state != null:
		var lead: StringName = ctx.state.lead_investigator_id
		if lead != &"":
			decider = lead
	var req := spec.to_choice_request(candidates, decider)
	var pick: Variant = ask(req, ctx)
	if pick == null:
		if spec.default_policy == &"skip":
			return [] if spec.min_picks <= 0 else null
		pick = DefaultChoiceResolver.compute_default(req)
		last_used_default = true
	if spec.choice_kind == AhcEnums.ChoiceKind.PICK_MULTI:
		return _normalize_multi_pick(pick, candidates, spec)
	return pick


func _normalize_multi_pick(pick: Variant, candidates: Array, spec: SelectionSpec) -> Variant:
	var list: Array = []
	if pick is Array:
		list = (pick as Array).duplicate()
	elif pick != null:
		list = [pick]
	if list.size() > spec.max_picks:
		list = list.slice(0, spec.max_picks)
	if list.size() < spec.min_picks:
		return null
	return list
