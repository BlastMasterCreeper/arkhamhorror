class_name TriggeredAbilityService
extends RefCounted

var _ctx: GameContext
var _descriptors: Array[TriggeredAbilityDescriptor] = []


func bind_game_context(ctx: GameContext) -> void:
	_ctx = ctx


func register(descriptor: TriggeredAbilityDescriptor) -> void:
	if descriptor == null or _ctx == null:
		return
	for existing in _descriptors:
		if existing != null and existing.source_id == descriptor.source_id and existing.id == descriptor.id:
			return
	_descriptors.append(descriptor)
	if descriptor.uses_timing_handler() and _ctx.sequences != null:
		_install_handler(descriptor)


func install_card(controller_id: StringName, card_id: StringName) -> void:
	if _ctx == null or _ctx.state == null:
		return
	var card := _ctx.state.registry.get_card(card_id)
	if card == null:
		return
	var definition_id := card.id.definition_id
	var bind := AbilityBindContext.new()
	bind.controller_id = controller_id
	bind.card_id = card_id
	for unit in CardRegistry.triggered_units_at(definition_id):
		register(
			TriggeredAbilityDescriptor.from_registry_unit(
				unit, controller_id, card_id, definition_id, bind
			)
		)
	## AbilitySpec IR（01522 / 01526 等）：hook + ir_condition + effects。
	for desc in AbilitySpecIrLoader.load_definition(definition_id, controller_id, card_id):
		register(desc)
	## Constant：玩家控制下场上武装（WHILE_IN_PLAY）；场景控制跳过（Lita「while you control」）。
	arm_constants(card_id)


## 执行已装载 Constant 的 effects（进场 / take_control 后）。
func arm_constants(card_id: StringName) -> void:
	if _ctx == null or card_id == &"":
		return
	if not AbilityVal.is_controlled_by_player(card_id, _ctx):
		## 场景/遭遇控制：不武装，并卸掉此前玩家控制时挂上的 WHILE_IN_PLAY。
		if _ctx.registrations != null:
			_ctx.registrations.on_card_leave_play(card_id)
		return
	for desc in _descriptors:
		if desc == null or desc.source_id != card_id:
			continue
		if desc.ability_kind != TriggeredAbilityDescriptor.AbilityKind.CONSTANT:
			continue
		if desc.composition == null:
			continue
		CompositionMount.resolve_ability(
			_ctx,
			desc.composition,
			_effective_controller(desc),
			desc.id,
			desc.source_id
		)


func uninstall_by_source(source_id: StringName) -> void:
	if source_id == &"" or _ctx == null:
		return
	if _ctx.sequences != null:
		_ctx.sequences.unregister_handlers_by_source(source_id)
	for i in range(_descriptors.size() - 1, -1, -1):
		if _descriptors[i].source_id == source_id:
			_descriptors.remove_at(i)
	## Constant WHILE_IN_PLAY 随源卡卸（控制权变更 / 退场）。
	if _ctx.registrations != null:
		_ctx.registrations.on_card_leave_play(source_id)


func list_free_abilities(controller_id: StringName) -> Array[TriggeredAbilityDescriptor]:
	var out: Array[TriggeredAbilityDescriptor] = []
	for desc in _descriptors:
		if desc == null:
			continue
		if desc.ability_kind != TriggeredAbilityDescriptor.AbilityKind.FREE_TRIGGERED:
			continue
		if desc.controller_id != controller_id:
			continue
		if not is_free_eligible(desc):
			continue
		out.append(desc)
	return out


func is_free_eligible(descriptor: TriggeredAbilityDescriptor) -> bool:
	if descriptor == null or _ctx == null or _ctx.state == null:
		return false
	if descriptor.ability_kind != TriggeredAbilityDescriptor.AbilityKind.FREE_TRIGGERED:
		return false
	if not _has_open_free_window():
		return false
	var window: AhcEnums.PlayerWindow = _current_free_window()
	if not _window_allows(descriptor, window):
		return false
	return _source_playable(descriptor)


func _has_open_free_window() -> bool:
	if _ctx.framework != null and _ctx.framework.waiting_player_window:
		return true
	if not _ctx.skill_test_stack.is_empty():
		var st: SkillTestContext = _ctx.skill_test_stack[_ctx.skill_test_stack.size() - 1]
		if st != null and st.waiting_player_window:
			return true
	return false


## 框架 PlayerWindow 或当前检定窗（调用前须 _has_open_free_window）。
func _current_free_window() -> AhcEnums.PlayerWindow:
	if _ctx.framework != null and _ctx.framework.waiting_player_window:
		return _ctx.framework.pending_player_window
	if not _ctx.skill_test_stack.is_empty():
		var st: SkillTestContext = _ctx.skill_test_stack[_ctx.skill_test_stack.size() - 1]
		if st != null and st.waiting_player_window:
			return st.pending_player_window
	return AhcEnums.PlayerWindow.PW_INV_BEFORE_ACTION


func is_action_eligible(descriptor: TriggeredAbilityDescriptor) -> bool:
	if descriptor == null or _ctx == null or _ctx.framework == null or _ctx.state == null:
		return false
	if descriptor.ability_kind != TriggeredAbilityDescriptor.AbilityKind.ACTION:
		return false
	if not _ctx.framework.waiting_player_window:
		return false
	var window: AhcEnums.PlayerWindow = _ctx.framework.pending_player_window
	if not _is_investigation_player_window(window):
		return false
	var activator := _action_activator(descriptor)
	if activator == &"" or _ctx.state.active_investigator_id != activator:
		return false
	var inv := _ctx.state.registry.get_investigator(activator)
	if inv == null or inv.actions_remaining < maxi(descriptor.action_cost, 1):
		return false
	if not _source_playable(descriptor):
		return false
	## AbilitySpec IR Cond（Lita：not controlled_by_player）。
	if descriptor.ir_condition != null:
		if not AbilityCond.matches(
			descriptor.ir_condition, _ctx, activator, {}, descriptor.source_id
		):
			return false
	return true


func list_action_abilities(controller_id: StringName) -> Array[TriggeredAbilityDescriptor]:
	var out: Array[TriggeredAbilityDescriptor] = []
	for desc in _descriptors:
		if desc == null:
			continue
		if desc.ability_kind != TriggeredAbilityDescriptor.AbilityKind.ACTION:
			continue
		if _action_activator(desc) != controller_id:
			continue
		if not is_action_eligible(desc):
			continue
		out.append(desc)
	return out


func _action_activator(descriptor: TriggeredAbilityDescriptor) -> StringName:
	if _ctx != null and _ctx.state != null:
		if _ctx.state.registry.get_investigator(descriptor.controller_id) != null:
			return descriptor.controller_id
		if _is_shared_activate_source(descriptor):
			return _ctx.state.active_investigator_id
	return descriptor.controller_id


func _is_shared_activate_source(descriptor: TriggeredAbilityDescriptor) -> bool:
	if descriptor == null or descriptor.source_id == &"" or _ctx == null:
		return false
	var card := _ctx.state.registry.get_card(descriptor.source_id)
	if card == null:
		return false
	match card.zone:
		AhcEnums.Zone.CURRENT_AGENDA, AhcEnums.Zone.CURRENT_ACT, AhcEnums.Zone.LOCATION_AREA:
			return true
		AhcEnums.Zone.PLAY_AREA, AhcEnums.Zone.THREAT_AREA:
			## 非玩家控制剧情支援（Lita Parley）：活跃调查员可 Activate。
			return not AbilityVal.is_controlled_by_player(descriptor.source_id, _ctx)
		_:
			return false


func _source_playable(descriptor: TriggeredAbilityDescriptor) -> bool:
	if descriptor.source_id == &"":
		return true
	var card := _ctx.state.registry.get_card(descriptor.source_id)
	if card == null:
		return false
	match card.zone:
		AhcEnums.Zone.PLAY_AREA, AhcEnums.Zone.THREAT_AREA, \
		AhcEnums.Zone.CURRENT_AGENDA, AhcEnums.Zone.CURRENT_ACT, \
		AhcEnums.Zone.LOCATION_AREA:
			pass
		_:
			return false
	if card.exhausted:
		return false
	return true


## Player Window 内已选定的免费触发能力；跳过二次 ask。
func activate_free(ability_id: StringName) -> Dictionary:
	var descriptor := _find_by_id(ability_id)
	if descriptor == null:
		return {"ok": false, "error": "unknown_ability"}
	if descriptor.ability_kind != TriggeredAbilityDescriptor.AbilityKind.FREE_TRIGGERED:
		return {"ok": false, "error": "not_free"}
	if not is_free_eligible(descriptor):
		return {"ok": false, "error": "not_eligible"}
	if descriptor.composition == null:
		return {"ok": false, "error": "invalid_intent"}
	return _resolve_via_initiation(descriptor)


func activate_action(ability_id: StringName) -> Dictionary:
	var descriptor := _find_by_id(ability_id)
	if descriptor == null:
		return {"ok": false, "error": "unknown_ability"}
	if descriptor.ability_kind != TriggeredAbilityDescriptor.AbilityKind.ACTION:
		return {"ok": false, "error": "not_action"}
	if not is_action_eligible(descriptor):
		return {"ok": false, "error": "not_eligible"}
	var activator := _action_activator(descriptor)
	if _is_shared_activate_source(descriptor) and activator != &"":
		descriptor = _rebind_descriptor(descriptor, activator)
	if descriptor.composition == null:
		return {"ok": false, "error": "invalid_intent"}
	return _resolve_via_initiation(descriptor)


func _rebind_descriptor(
	descriptor: TriggeredAbilityDescriptor,
	controller_id: StringName
) -> TriggeredAbilityDescriptor:
	if descriptor == null or _ctx == null:
		return descriptor
	var units := CardRegistry.triggered_units_at(descriptor.definition_id)
	for unit in units:
		if not unit is Dictionary:
			continue
		if (unit as Dictionary).get("ability_id", &"") != descriptor.id:
			continue
		var bind := AbilityBindContext.new()
		bind.controller_id = controller_id
		bind.card_id = descriptor.source_id
		return TriggeredAbilityDescriptor.from_registry_unit(
			unit as Dictionary,
			controller_id,
			descriptor.source_id,
			descriptor.definition_id,
			bind
		)
	## AbilitySpec IR：按 ability_id 重绑（共享 Activate / Lita Parley）。
	for raw in CardRegistry.ability_spec_ir(descriptor.definition_id):
		if typeof(raw) != TYPE_DICTIONARY:
			continue
		var spec: Dictionary = raw
		if StringName(str(spec.get("ability_id", ""))) != descriptor.id:
			continue
		var rebound := AbilitySpecIrLoader.from_spec(
			spec, controller_id, descriptor.source_id, descriptor.definition_id
		)
		if rebound != null:
			return rebound
	descriptor.controller_id = controller_id
	return descriptor


## skip_use_prompt：时点窗意愿池已 ask join 后由 stack 回调执行时为 true。
func resolve(
	descriptor: TriggeredAbilityDescriptor,
	skip_use_prompt: bool = false
) -> Dictionary:
	if descriptor == null or _ctx == null:
		return {"ok": false, "error": "no_context"}
	if not _trigger_applies(descriptor):
		return {"ok": false, "error": "not_eligible"}
	if not skip_use_prompt and not _should_use(descriptor):
		return {"ok": false, "error": "declined"}
	if descriptor.composition == null:
		return {"ok": false, "error": "invalid_intent"}
	if descriptor.ability_kind == TriggeredAbilityDescriptor.AbilityKind.FORCED:
		return _resolve_forced(descriptor)
	return _resolve_via_initiation(descriptor)


func _resolve_forced(descriptor: TriggeredAbilityDescriptor) -> Dictionary:
	var source_id := descriptor.source_id
	if source_id != &"" and _ctx.sequences != null:
		_ctx.sequences.begin_ability_resolution(source_id)
	_execute_composition_on_stack(descriptor)
	if source_id != &"" and _ctx.sequences != null:
		_ctx.sequences.end_ability_resolution()
	return {"ok": true}


func _execute_composition_on_stack(descriptor: TriggeredAbilityDescriptor) -> void:
	if descriptor == null or descriptor.composition == null or _ctx == null:
		return
	if not CompositionMount.resolve_ability(
		_ctx,
		descriptor.composition,
		_effective_controller(descriptor),
		descriptor.id,
		descriptor.source_id
	):
		push_error("TriggeredAbilityService: seq.ability.resolve failed; composition not executed")


func _resolve_via_initiation(descriptor: TriggeredAbilityDescriptor) -> Dictionary:
	if _ctx.initiation == null:
		return {"ok": false, "error": "no_initiation"}
	var intent := _build_intent(descriptor)
	var source_id := descriptor.source_id
	if source_id != &"" and _ctx.sequences != null:
		_ctx.sequences.begin_ability_resolution(source_id)
	var result := _ctx.initiation.initiate(intent, _ctx)
	if source_id != &"" and _ctx.sequences != null:
		_ctx.sequences.end_ability_resolution()
	return result


func _should_use(descriptor: TriggeredAbilityDescriptor) -> bool:
	if _ctx == null or _ctx.interaction == null:
		return true
	if descriptor.is_player_initiated():
		return _ctx.interaction.ask_use_ability(
			descriptor, _effective_controller(descriptor), _ctx
		)
	if descriptor.optional:
		return _ctx.interaction.ask_optional_effect(
			_effective_controller(descriptor), descriptor.id, _ctx
		)
	return true


func _build_intent(descriptor: TriggeredAbilityDescriptor) -> InitiationIntent:
	var intent: InitiationIntent
	var controller_id := _effective_controller(descriptor)
	var action_types := descriptor.resolved_action_types()
	if descriptor.ability_kind == TriggeredAbilityDescriptor.AbilityKind.ACTION:
		intent = InitiationIntent.action_ability(
			controller_id,
			descriptor.composition,
			descriptor.action_cost,
			AhcEnums.ActionType.ACTIVATE,
			action_types
		)
		## 类型层判定；卡面「does not provoke…」靠限制类 SKIP_AOO（INIT_2B 读取分支）。
		intent.provokes_aoo = descriptor.provokes_aoo()
	elif descriptor.ability_kind == TriggeredAbilityDescriptor.AbilityKind.PLAY:
		## 打出通道：PLAY_CARD（01522 timed Fast 等）— 支付/离手/弃置走 Initiation。
		intent = InitiationIntent.play_card(
			controller_id,
			descriptor.source_id,
			descriptor.resource_cost,
			descriptor.action_cost,
			descriptor.composition
		)
		## Fast 有时点：不耗行动、不借机（对称反应）。
		if descriptor.play_form == &"fast_timing" or descriptor.play_form == &"fast_window":
			intent.action_cost = 0
			intent.provokes_aoo = false
			intent.action_types = []
	else:
		intent = InitiationIntent.ability(controller_id, descriptor.composition)
		intent.resource_cost = descriptor.resource_cost
		intent.action_cost = descriptor.action_cost
		intent.action_types = action_types
	intent.source_id = descriptor.source_id
	intent.ability_id = descriptor.id
	if not descriptor.token_costs.is_empty():
		intent.token_costs = descriptor.token_costs.duplicate(true)
	return intent


func _install_handler(descriptor: TriggeredAbilityDescriptor) -> void:
	var handler := SequenceHandler.new()
	handler.match_kind = descriptor.match_kind
	handler.phase = descriptor.phase
	handler.timing_word = descriptor.timing_word
	handler.rewrite_head = descriptor.rewrite_head
	handler.source_id = descriptor.source_id
	handler.controller_id = descriptor.controller_id
	handler.definition_id = descriptor.definition_id
	handler.ability_id = descriptor.id
	handler.player_initiated = descriptor.is_player_initiated()
	handler.collect_condition = descriptor.collect_condition
	handler.ir_condition = descriptor.ir_condition
	if descriptor.affliction_filter != &"":
		handler.affliction_filter = descriptor.affliction_filter
	handler.take_self = descriptor.take_self
	match descriptor.ability_kind:
		TriggeredAbilityDescriptor.AbilityKind.FORCED:
			handler.tier = SequenceHandler.Tier.FORCED
		_:
			handler.tier = SequenceHandler.Tier.TRIGGERED
	var desc := descriptor
	handler.callback = func() -> void:
		if not _trigger_applies(desc):
			return
		## player_initiated：join 已由 stack 意愿池确认；此处跳过二次 ask。
		resolve(desc, desc.is_player_initiated())
	_ctx.sequences.register_handler(handler)


func _effective_controller(descriptor: TriggeredAbilityDescriptor) -> StringName:
	if _ctx != null and _ctx.state != null:
		if _ctx.state.registry.get_investigator(descriptor.controller_id) != null:
			return descriptor.controller_id
	if _ctx != null and _ctx.sequences != null:
		var trigger := _ctx.sequences.current_trigger()
		if trigger != null and _ctx.state != null:
			if _ctx.state.registry.get_investigator(trigger.controller_id) != null:
				return trigger.controller_id
	return descriptor.controller_id


func _trigger_applies(descriptor: TriggeredAbilityDescriptor) -> bool:
	if descriptor == null or _ctx == null or _ctx.sequences == null:
		return true
	var trigger := _ctx.sequences.current_trigger()
	if trigger == null:
		return true
	## 敌人击败：敌卡 Forced 仅本实例；玩家反应/时点 Fast（you defeat）听任意击败。
	if descriptor.match_kind == &"enemy_defeated":
		var defeated_id: StringName = trigger.payload.get("enemy_id", &"") as StringName
		if defeated_id == &"":
			return false
		if _ctx.state != null and _ctx.state.registry.get_enemy(descriptor.source_id) != null:
			return defeated_id == descriptor.source_id
		if CardRegistry.card_type(descriptor.definition_id) == &"enemy":
			return defeated_id == descriptor.source_id
		return true
	## 敌人攻击 AFTER：仅本实例攻击源。
	if descriptor.match_kind == &"enemy_attack":
		var attacker_id: StringName = trigger.payload.get("enemy_id", &"") as StringName
		return attacker_id != &"" and attacker_id == descriptor.source_id
	## you take：承伤主体 = 能力控制者（嵌套击败完成后父 deal AFTER 再开火）。
	if descriptor.match_kind == &"damage" and descriptor.take_self:
		if (
			trigger.controller_id != &""
			and descriptor.controller_id != &""
			and trigger.controller_id != descriptor.controller_id
		):
			return false
	if CardRegistry.card_type(descriptor.definition_id) != &"location":
		return true
	var loc: StringName = trigger.payload.get("location_id", &"") as StringName
	if loc == &"":
		return true
	return loc == descriptor.definition_id or loc == descriptor.source_id


func find_by_id(ability_id: StringName) -> TriggeredAbilityDescriptor:
	for desc in _descriptors:
		if desc != null and desc.id == ability_id:
			return desc
	return null


func _find_by_id(ability_id: StringName) -> TriggeredAbilityDescriptor:
	return find_by_id(ability_id)


func _window_allows(
	descriptor: TriggeredAbilityDescriptor,
	window: AhcEnums.PlayerWindow
) -> bool:
	var constraint := descriptor.window
	if constraint == &"" or constraint == &"any_player_window":
		return true
	if constraint == &"during_your_turn":
		if not _is_investigation_player_window(window):
			return false
		return _ctx.state.active_investigator_id == descriptor.controller_id
	return true


func _is_investigation_player_window(window: AhcEnums.PlayerWindow) -> bool:
	match window:
		AhcEnums.PlayerWindow.PW_INV_AFTER_PHASE_BEGIN, \
		AhcEnums.PlayerWindow.PW_INV_BEFORE_ACTION, \
		AhcEnums.PlayerWindow.PW_INV_AFTER_ACTION, \
		AhcEnums.PlayerWindow.PW_INV_BEFORE_TURN_END:
			return true
		_:
			return false
