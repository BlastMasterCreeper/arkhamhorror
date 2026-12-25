class_name SequenceCatalog
extends RefCounted

enum EntryKind { RUN, NEST_BATCH }

var _entries: Dictionary = {}


## `split_timing`：信封头 WOULD（抽牌 SPLIT）。`no_envelope_slot`：信封不开槽，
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


## Copy an existing flow entry onto a closed-set id (or keep a retired alias).
## Never overwrite a distinct handler already registered under either id.
func register_alias(alias_id: StringName, canonical_id: StringName) -> void:
	if _entries.has(canonical_id) and not _entries.has(alias_id):
		_entries[alias_id] = _entries[canonical_id]
	elif _entries.has(alias_id) and not _entries.has(canonical_id):
		_entries[canonical_id] = _entries[alias_id]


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
		game_ctx.sequences.nest(
			trigger,
			resolve_fn,
			bool(entry.get("split_timing", false)),
			bool(entry.get("no_envelope_slot", false))
		)
	else:
		resolve_fn.call()
	return resolved[0]
