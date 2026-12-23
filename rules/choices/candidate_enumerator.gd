class_name CandidateEnumerator
extends RefCounted

## 按 CandidateFilter 客观枚举合法候选。见 docs/design/21-selection-spec.md


static func enumerate(
	filter: CandidateFilter,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName = &""
) -> Array[StringName]:
	var out: Array[StringName] = []
	if filter == null or game_ctx == null or game_ctx.state == null:
		return out
	if not filter.any_of.is_empty():
		return _enum_any_of(filter.any_of, game_ctx, controller_id, source_card_id)
	match filter.entity:
		&"enemy":
			_enum_enemies(filter, game_ctx, controller_id, source_card_id, out)
		&"location":
			_enum_locations(filter, game_ctx, controller_id, source_card_id, out)
		&"investigator":
			_enum_investigators(filter, game_ctx, controller_id, source_card_id, out)
		&"card":
			_enum_cards(filter, game_ctx, controller_id, out)
		&"amount_leg":
			return _enum_amount_legs(filter, game_ctx, controller_id, source_card_id)
		_:
			pass
	if not filter.preds.is_empty() and not out.is_empty():
		out = CandidatePreds.filter_candidates(
			out,
			filter.preds,
			game_ctx.state,
			controller_id,
			filter.entity,
			game_ctx,
			game_ctx.memory
		)
	return out


## V / L7 dry-run：仅有 GameSimulator 时枚举（state + memory_referents）。
static func enumerate_on_sim(
	filter: CandidateFilter,
	sim: GameSimulator,
	controller_id: StringName,
	source_card_id: StringName = &""
) -> Array[StringName]:
	var out: Array[StringName] = []
	if filter == null or sim == null or sim.state == null:
		return out
	if not filter.any_of.is_empty():
		var seen_sim: Dictionary = {}
		for sub_sim in filter.any_of:
			if sub_sim == null:
				continue
			for sid in enumerate_on_sim(sub_sim, sim, controller_id, source_card_id):
				if seen_sim.has(sid):
					continue
				seen_sim[sid] = true
				out.append(sid)
		return out
	match filter.entity:
		&"enemy":
			_enum_enemies_sim(filter, sim, controller_id, source_card_id, out)
		&"location":
			for loc_id in _location_universe_sim(filter, sim, controller_id, source_card_id):
				if sim.state.registry.get_location(loc_id) != null:
					out.append(loc_id)
		&"investigator":
			var inv_locs := _location_universe_sim(filter, sim, controller_id, source_card_id)
			for inv_id in sim.state.registry.all_investigator_ids():
				var inv := sim.state.registry.get_investigator(inv_id)
				if inv == null or inv.eliminated:
					continue
				if filter.owned_by == &"controller" and inv_id != controller_id:
					continue
				if not inv_locs.is_empty() and not inv_locs.has(inv.location_tag):
					continue
				out.append(inv_id)
		_:
			pass
	if not filter.preds.is_empty() and not out.is_empty():
		out = CandidatePreds.filter_candidates(
			out, filter.preds, sim.state, controller_id, filter.entity, null, sim
		)
	return out


static func _enum_enemies_sim(
	filter: CandidateFilter,
	sim: GameSimulator,
	controller_id: StringName,
	source_card_id: StringName,
	out: Array[StringName]
) -> void:
	var locs := _location_universe_sim(filter, sim, controller_id, source_card_id)
	for enemy_id in sim.state.registry.all_enemy_ids():
		var enemy := sim.state.registry.get_enemy(enemy_id)
		if enemy == null:
			continue
		if not _enemy_structure_ok(filter, enemy, controller_id):
			continue
		if not locs.is_empty() and not locs.has(enemy.location_tag):
			continue
		out.append(enemy_id)


static func _location_universe_sim(
	filter: CandidateFilter,
	sim: GameSimulator,
	controller_id: StringName,
	source_card_id: StringName
) -> Array[StringName]:
	var out: Array[StringName] = []
	if filter.at_raw != null:
		return _locs_from_eval_sim(filter.at_raw, sim, controller_id, source_card_id)
	if filter.in_set != null:
		return _locs_from_in_set_sim(filter, sim)
	var at := filter.at
	if at == &"":
		return out
	var inv := sim.state.registry.get_investigator(controller_id)
	var here := &""
	if source_card_id != &"" and sim.state.registry.get_location(source_card_id) != null:
		here = source_card_id
	elif inv != null:
		here = inv.location_tag
	match at:
		&"connecting":
			var loc := sim.state.registry.get_location(here) if here != &"" else null
			if loc != null:
				for conn in loc.connections:
					out.append(conn)
		&"controller_location", &"source_location":
			if here != &"":
				out.append(here)
		_:
			if str(at).begins_with("memory:"):
				var key := StringName(str(at).substr(7))
				var ref: Variant = sim.get_referent(controller_id, key)
				if ref != null and str(ref) != "":
					out.append(StringName(str(ref)))
			elif sim.state.registry.get_location(at) != null:
				out.append(at)
	return out


static func _enum_enemies(
	filter: CandidateFilter,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName,
	out: Array[StringName]
) -> void:
	var locs := _location_universe(filter, game_ctx, controller_id, source_card_id)
	for enemy_id in game_ctx.state.registry.all_enemy_ids():
		var enemy := game_ctx.state.registry.get_enemy(enemy_id)
		if enemy == null:
			continue
		if not _enemy_structure_ok(filter, enemy, controller_id):
			continue
		if not locs.is_empty() and not locs.has(enemy.location_tag):
			continue
		if not _traits_ok(game_ctx, enemy_id, filter):
			continue
		if not _keywords_ok(game_ctx, enemy_id, filter):
			continue
		out.append(enemy_id)


static func _enemy_structure_ok(
	filter: CandidateFilter, enemy: EnemyState, controller_id: StringName
) -> bool:
	if filter.exclude_massive and enemy.massive:
		return false
	if filter.exclude_aloof and enemy.aloof:
		return false
	if filter.exclude_aloof_unengaged and enemy.aloof and enemy.engaged_with == &"":
		return false
	if filter.exhausted != null and bool(enemy.exhausted) != bool(filter.exhausted):
		return false
	var want_with := filter.engaged_with
	if want_with == &"" and filter.engaged != null:
		var eng_raw := str(filter.engaged)
		if eng_raw == "controller" or eng_raw == "self":
			want_with = &"controller"
		elif eng_raw == "true" or eng_raw == "false":
			var is_eng := enemy.engaged_with != &""
			if is_eng != bool(filter.engaged):
				return false
		else:
			want_with = StringName(eng_raw)
	if want_with != &"":
		var target_inv := controller_id if want_with == &"controller" or want_with == &"self" else want_with
		if enemy.engaged_with != target_inv:
			return false
	return true


static func _enum_locations(
	filter: CandidateFilter,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName,
	out: Array[StringName]
) -> void:
	var locs := _location_universe(filter, game_ctx, controller_id, source_card_id)
	for loc_id in locs:
		if game_ctx.state.registry.get_location(loc_id) != null:
			out.append(loc_id)


static func _enum_investigators(
	filter: CandidateFilter,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName,
	out: Array[StringName]
) -> void:
	var locs := _location_universe(filter, game_ctx, controller_id, source_card_id)
	for inv_id in game_ctx.state.registry.all_investigator_ids():
		var inv := game_ctx.state.registry.get_investigator(inv_id)
		if inv == null or inv.eliminated:
			continue
		if filter.owned_by == &"controller" and inv_id != controller_id:
			continue
		if not locs.is_empty() and not locs.has(inv.location_tag):
			continue
		out.append(inv_id)


static func _enum_cards(
	filter: CandidateFilter,
	game_ctx: GameContext,
	controller_id: StringName,
	out: Array[StringName]
) -> void:
	## zones 空：默认手牌；若写了 `controlled_by`（01526 等在场控制）→ 场上。
	var want_hand := false
	var want_play := false
	if filter.zones.is_empty():
		if filter.controlled_by != null:
			want_play = true
		else:
			want_hand = true
	else:
		want_hand = filter.zones.has(&"hand")
		want_play = (
			filter.zones.has(&"play")
			or filter.zones.has(&"play_area")
		)
	if not want_hand and not want_play:
		return
	for card_id in game_ctx.state.registry.all_card_ids():
		var card := game_ctx.state.registry.get_card(card_id)
		if card == null:
			continue
		if filter.owned_by == &"controller" or filter.owned_by == &"any":
			if card.owner_id != controller_id and filter.owned_by == &"controller":
				continue
		## 动态控制轴：比 `controller_id`，**不是** `owner_id`。
		if filter.controlled_by != null:
			if not AbilityVal.controller_matches(
				card.controller_id, filter.controlled_by, game_ctx, controller_id
			):
				continue
		var in_hand := want_hand and _card_in_hand(game_ctx, card_id, controller_id)
		var in_play := want_play and card.zone == AhcEnums.Zone.PLAY_AREA
		if not in_hand and not in_play:
			continue
		if filter.exhausted != null and bool(card.exhausted) != bool(filter.exhausted):
			continue
		if not _traits_ok(game_ctx, card_id, filter):
			continue
		if not _keywords_ok(game_ctx, card_id, filter):
			continue
		if not filter.card_types.is_empty():
			var def_id := card.id.definition_id if card.id != null else &""
			var ctype := _card_type_of(def_id)
			if ctype != &"" and not filter.card_types.has(ctype):
				continue
		out.append(card_id)


static func _location_universe(
	filter: CandidateFilter,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName
) -> Array[StringName]:
	var out: Array[StringName] = []
	if filter.at_raw != null:
		return _locs_from_eval(
			filter.at_raw, game_ctx, controller_id, source_card_id
		)
	if filter.in_set != null:
		return _locs_from_in_set(filter, game_ctx, controller_id, source_card_id)
	var at := filter.at
	if at == &"":
		return out
	var inv := game_ctx.state.registry.get_investigator(controller_id)
	var here := &""
	if source_card_id != &"" and game_ctx.state.registry.get_location(source_card_id) != null:
		here = source_card_id
	elif inv != null:
		here = inv.location_tag
	match at:
		&"connecting":
			var loc := game_ctx.state.registry.get_location(here) if here != &"" else null
			if loc != null:
				for conn in loc.connections:
					out.append(conn)
		&"controller_location", &"source_location":
			if here != &"":
				out.append(here)
		_:
			if str(at).begins_with("memory:"):
				var key := StringName(str(at).substr(7))
				if game_ctx.memory != null:
					var ref: Variant = game_ctx.memory.get_referent(controller_id, key)
					if ref != null and str(ref) != "":
						out.append(StringName(str(ref)))
			elif game_ctx.state.registry.get_location(at) != null:
				out.append(at)
	return out


static func _traits_ok(
	game_ctx: GameContext, entity_id: StringName, filter: CandidateFilter
) -> bool:
	if (
		filter.traits.is_empty()
		and filter.traits_any.is_empty()
		and filter.trait_exclude.is_empty()
	):
		return true
	var have := _traits_of(game_ctx, entity_id)
	for t in filter.traits:
		if not have.has(t):
			return false
	if not filter.traits_any.is_empty():
		var any_hit := false
		for t in filter.traits_any:
			if have.has(t):
				any_hit = true
				break
		if not any_hit:
			return false
	for t in filter.trait_exclude:
		if have.has(t):
			return false
	return true


static func _keywords_ok(
	game_ctx: GameContext, entity_id: StringName, filter: CandidateFilter
) -> bool:
	if filter.keywords.is_empty() and filter.keyword_exclude.is_empty():
		return true
	var have := _keywords_of(game_ctx, entity_id)
	for k in filter.keywords:
		if not have.has(k):
			return false
	for k in filter.keyword_exclude:
		if have.has(k):
			return false
	return true


static func _traits_of(game_ctx: GameContext, entity_id: StringName) -> Array[StringName]:
	var card := game_ctx.state.registry.get_card(entity_id)
	if card == null or card.id == null:
		return []
	return CandidateFilter._to_name_array(CardRegistry.traits(card.id.definition_id))


static func _keywords_of(game_ctx: GameContext, entity_id: StringName) -> Array[StringName]:
	var out: Array[StringName] = []
	var enemy := game_ctx.state.registry.get_enemy(entity_id)
	if enemy != null:
		if enemy.aloof:
			out.append(&"aloof")
		if enemy.massive:
			out.append(&"massive")
	if game_ctx.registrations != null and game_ctx.registrations.has_method("has_keyword_buff"):
		for kw in [&"surge", &"peril", &"hunter", &"alert", &"retaliate", &"elusive"]:
			if game_ctx.registrations.has_keyword_buff(entity_id, kw):
				out.append(kw)
	return out


static func _card_in_hand(
	game_ctx: GameContext, card_id: StringName, controller_id: StringName
) -> bool:
	var inv := game_ctx.state.registry.get_investigator(controller_id)
	if inv == null:
		return false
	return inv.hand.has(card_id)


static func _card_type_of(definition_id: StringName) -> StringName:
	if definition_id == &"":
		return &""
	return CardRegistry.card_type(definition_id)


## 已分配点数腿候选 id = `subject|kind`。宇宙 = filter.in（通常 `step.legs`）。
static func _enum_amount_legs(
	filter: CandidateFilter,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName
) -> Array[StringName]:
	var out: Array[StringName] = []
	var steps := _current_step_fields(game_ctx)
	var universe: Variant = null
	if filter.in_set != null:
		universe = AbilityVal.eval(
			filter.in_set, game_ctx, controller_id, steps, source_card_id
		)
	elif steps.has("legs"):
		universe = steps["legs"]
	if not (universe is Array):
		return out
	for raw in universe as Array:
		var parsed := _amount_leg_parts(raw)
		var sid: StringName = parsed.get("id", &"")
		var kind: StringName = parsed.get("kind", &"damage")
		var amt := int(parsed.get("amount", 0))
		if sid == &"" or amt <= 0:
			continue
		if filter.controlled_by != null:
			var ctrl := AbilityVal.controller_of(sid, game_ctx)
			if not AbilityVal.controller_matches(
				ctrl, filter.controlled_by, game_ctx, controller_id, steps, source_card_id
			):
				continue
		out.append(StringName("%s|%s" % [sid, kind]))
	return out


## 地点线索上限，或已分配伤/恐腿容量。
static func assign_capacity(
	candidate_id: StringName, game_ctx: GameContext, controller_id: StringName
) -> int:
	if (
		game_ctx != null
		and game_ctx.state != null
		and game_ctx.state.registry.get_location(candidate_id) != null
	):
		var loc := game_ctx.state.registry.get_location(candidate_id)
		return maxi(int(loc.clues), 0) if loc != null else 0
	return amount_leg_capacity(candidate_id, game_ctx, controller_id)


static func amount_leg_capacity(
	leg_id: StringName, game_ctx: GameContext, controller_id: StringName
) -> int:
	var steps := _current_step_fields(game_ctx)
	var universe: Variant = steps.get("legs", [])
	if not (universe is Array):
		return 0
	for raw in universe as Array:
		var parsed := _amount_leg_parts(raw)
		var sid: StringName = parsed.get("id", &"")
		var kind: StringName = parsed.get("kind", &"damage")
		if StringName("%s|%s" % [sid, kind]) == leg_id:
			return maxi(int(parsed.get("amount", 0)), 0)
	var _c := controller_id
	return 0


static func _amount_leg_parts(raw: Variant) -> Dictionary:
	if raw is Dictionary:
		var d: Dictionary = raw
		var sid: StringName = d.get("id", d.get("subject_id", &"")) as StringName
		var kind: StringName = StringName(str(d.get("kind", "damage")))
		if str(kind) == "":
			kind = &"damage"
		return {"id": sid, "kind": kind, "amount": int(d.get("amount", 0))}
	var s := str(raw)
	if s.contains("|"):
		var parts := s.split("|")
		return {
			"id": StringName(parts[0]),
			"kind": StringName(parts[1]) if parts.size() > 1 else &"damage",
			"amount": 1,
		}
	return {"id": StringName(s), "kind": &"damage", "amount": 1}


static func _current_step_fields(game_ctx: GameContext) -> Dictionary:
	if game_ctx == null or game_ctx.sequences == null:
		return {}
	return game_ctx.sequences.merged_payload()


static func _enum_any_of(
	filters: Array[CandidateFilter],
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName
) -> Array[StringName]:
	var out: Array[StringName] = []
	var seen: Dictionary = {}
	for sub in filters:
		if sub == null:
			continue
		for cid in enumerate(sub, game_ctx, controller_id, source_card_id):
			if seen.has(cid):
				continue
			seen[cid] = true
			out.append(cid)
	return out


static func _locs_from_eval(
	at_raw: Variant,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName
) -> Array[StringName]:
	var steps := _current_step_fields(game_ctx)
	var ev: Variant = AbilityVal.eval(
		at_raw, game_ctx, controller_id, steps, source_card_id
	)
	return _location_ids_of(ev, game_ctx.state)


static func _locs_from_in_set(
	filter: CandidateFilter,
	game_ctx: GameContext,
	controller_id: StringName,
	source_card_id: StringName
) -> Array[StringName]:
	var steps := _current_step_fields(game_ctx)
	var ev: Variant = AbilityVal.eval(
		filter.in_set, game_ctx, controller_id, steps, source_card_id
	)
	return _location_ids_of(ev, game_ctx.state)


static func _locs_from_eval_sim(
	at_raw: Variant,
	sim: GameSimulator,
	controller_id: StringName,
	source_card_id: StringName
) -> Array[StringName]:
	return _location_ids_of(
		_eval_at_on_sim(at_raw, sim, controller_id, source_card_id), sim.state
	)


static func _locs_from_in_set_sim(
	filter: CandidateFilter, sim: GameSimulator
) -> Array[StringName]:
	var raw: Variant = filter.in_set
	if raw is Array:
		return _location_ids_of(raw, sim.state)
	return []


static func _eval_at_on_sim(
	at_raw: Variant,
	sim: GameSimulator,
	controller_id: StringName,
	source_card_id: StringName
) -> Variant:
	if typeof(at_raw) != TYPE_DICTIONARY or sim == null or sim.state == null:
		return &""
	var d: Dictionary = at_raw
	var here := &""
	var inv := sim.state.registry.get_investigator(controller_id)
	if source_card_id != &"" and sim.state.registry.get_location(source_card_id) != null:
		here = source_card_id
	elif inv != null:
		here = inv.location_tag
	if d.has("location_of"):
		var of_raw: Variant = d["location_of"]
		var of_id := controller_id
		if typeof(of_raw) == TYPE_DICTIONARY and (of_raw as Dictionary).has("ref"):
			var ref_s := str((of_raw as Dictionary).get("ref", "controller"))
			if ref_s == "source":
				of_id = source_card_id
			elif ref_s != "controller":
				of_id = StringName(ref_s)
		elif typeof(of_raw) == TYPE_STRING or typeof(of_raw) == TYPE_STRING_NAME:
			var rs := str(of_raw)
			of_id = source_card_id if rs == "source" else (
				controller_id if rs == "controller" else StringName(rs)
			)
		if sim.state.registry.get_location(of_id) != null:
			return of_id
		var of_inv := sim.state.registry.get_investigator(of_id)
		if of_inv != null:
			return of_inv.location_tag
		return here
	if d.has("connecting_to"):
		var origin: Variant = _eval_at_on_sim(
			d["connecting_to"], sim, controller_id, source_card_id
		)
		var loc_id := StringName(str(origin))
		if sim.state.registry.get_location(loc_id) == null:
			var oinv := sim.state.registry.get_investigator(loc_id)
			if oinv != null:
				loc_id = oinv.location_tag
		var loc := sim.state.registry.get_location(loc_id)
		var conns: Array[StringName] = []
		if loc != null:
			for conn in loc.connections:
				conns.append(conn)
		return conns
	return here


static func _location_ids_of(raw: Variant, state: GameStateStore) -> Array[StringName]:
	var out: Array[StringName] = []
	if state == null:
		return out
	if raw is Array:
		for item in raw as Array:
			var lid := StringName(str(item))
			if lid != &"" and state.registry.get_location(lid) != null and not out.has(lid):
				out.append(lid)
		return out
	if raw == null:
		return out
	var one := StringName(str(raw))
	if one != &"" and state.registry.get_location(one) != null:
		out.append(one)
	return out
