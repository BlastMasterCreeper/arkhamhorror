class_name SequenceCatalog
extends RefCounted

enum EntryKind { RUN, NEST_BATCH }

var _entries: Dictionary = {}


## `split_timing`：同时拍推迟到抽取砖完成（抽牌）。`no_envelope_slot`：信封不开同时拍，
## 由 handler 在砖块边界 `offer_slot`（伤害 Apply 等）。
func register_run(
	flow_id: StringName,
	build_trigger: Callable,
	resolve: Callable,
	split_timing: bool = false,
	no_envelope_slot: bool = false
) -> void:
	_entries[flow_id] = {
		"kind": EntryKind.RUN,
		"build_trigger": build_trigger,
		"handler": resolve,
		"split_timing": split_timing,
		"no_envelope_slot": no_envelope_slot,
	}


func register_nest_batch(flow_id: StringName, handler: Callable) -> void:
	_entries[flow_id] = {
		"kind": EntryKind.NEST_BATCH,
		"handler": handler,
	}


func has_flow(flow_id: StringName) -> bool:
	return _entries.has(flow_id)


func run(game_ctx: GameContext, flow_id: StringName, params: Dictionary = {}) -> Dictionary:
	var entry: Dictionary = _entries.get(flow_id, {})
	if entry.is_empty():
		push_warning("SequenceCatalog: unknown flow %s" % flow_id)
		return {}
	if entry.get("kind", EntryKind.RUN) != EntryKind.RUN:
		push_warning("SequenceCatalog: %s is not a RUN flow" % flow_id)
		return {}
	var resolved: Array[Dictionary] = [{}]
	var resolve_fn := func() -> void:
		var handler: Callable = entry.get("handler", Callable())
		if handler.is_valid():
			resolved[0] = handler.call(game_ctx, params)
	var build_trigger: Callable = entry.get("build_trigger", Callable())
	if game_ctx != null and game_ctx.sequences != null and build_trigger.is_valid():
		var trigger: TriggeringCondition = build_trigger.call(params)
		_stamp_flow_id(trigger, flow_id)
		game_ctx.sequences.run(
			trigger,
			resolve_fn,
			bool(entry.get("split_timing", false)),
			bool(entry.get("no_envelope_slot", false))
		)
	else:
		resolve_fn.call()
	return resolved[0]


func nest_batch(game_ctx: GameContext, flow_id: StringName, params: Dictionary = {}) -> Dictionary:
	var entry: Dictionary = _entries.get(flow_id, {})
	if entry.is_empty():
		push_warning("SequenceCatalog: unknown flow %s" % flow_id)
		return {}
	if entry.get("kind", EntryKind.RUN) != EntryKind.NEST_BATCH:
		push_warning("SequenceCatalog: %s is not a NEST_BATCH flow" % flow_id)
		return {}
	var handler: Callable = entry.get("handler", Callable())
	if not handler.is_valid():
		return {}
	return handler.call(game_ctx, params)


func nest(game_ctx: GameContext, flow_id: StringName, params: Dictionary = {}) -> Dictionary:
	var entry: Dictionary = _entries.get(flow_id, {})
	if entry.is_empty():
		push_warning("SequenceCatalog: unknown flow %s" % flow_id)
		return {}
	if entry.get("kind", EntryKind.RUN) == EntryKind.NEST_BATCH:
		return nest_batch(game_ctx, flow_id, params)
	if entry.get("kind", EntryKind.RUN) != EntryKind.RUN:
		push_warning("SequenceCatalog: %s is not a RUN flow" % flow_id)
		return {}
	var resolved: Array[Dictionary] = [{}]
	var resolve_fn := func() -> void:
		var handler: Callable = entry.get("handler", Callable())
		if handler.is_valid():
			resolved[0] = handler.call(game_ctx, params)
	var build_trigger: Callable = entry.get("build_trigger", Callable())
	if game_ctx != null and game_ctx.sequences != null and build_trigger.is_valid():
		var trigger: TriggeringCondition = build_trigger.call(params)
		_stamp_flow_id(trigger, flow_id)
		game_ctx.sequences.nest(
			trigger,
			resolve_fn,
			bool(entry.get("split_timing", false)),
			bool(entry.get("no_envelope_slot", false))
		)
	else:
		resolve_fn.call()
	return resolved[0]


static func _stamp_flow_id(trigger: TriggeringCondition, flow_id: StringName) -> void:
	if trigger == null or flow_id == &"":
		return
	trigger.flow_id = flow_id
	if not trigger.payload.has("flow_id"):
		trigger.payload["flow_id"] = flow_id
