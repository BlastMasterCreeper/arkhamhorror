class_name DefeatFlow
extends RefCounted

## 击败内核 · `seq.effect.defeat`（敌人别名 `seq.enemy.defeat`）。
## 大信封：退场（nest `seq.defeat.leave_play`）是击败效果体的一部分，不是信封外另起后续。
## Cancel 整封击败 → 退场不跑。伤/恐达上限 = 常态检测；卡面击败 = cause=effect。
## 支援：退场经 L0 `move_card` → 拥有者弃牌堆；**不**走 `seq.effect.discard_card`。

const SUBJECT_ENEMY := &"enemy"
const SUBJECT_INVESTIGATOR := &"investigator"
const SUBJECT_ASSET := &"asset"

const CAUSE_DAMAGE_CAP := &"damage_cap"
const CAUSE_HORROR_CAP := &"horror_cap"
const CAUSE_EFFECT := &"effect"

## 阈值过线触发轴（damage_cap / horror_cap 共用；effect 不用）。
## 伤变 = 标记升高；血变 = effective health/sanity 降低后 recheck。
const CAP_TRIGGER_DAMAGE_WRITE := &"damage_write"
const CAP_TRIGGER_HEALTH_CHANGE := &"health_change"
const CAP_TRIGGER_HORROR_WRITE := &"horror_write"
const CAP_TRIGGER_SANITY_CHANGE := &"sanity_change"

const FLOW_DEFEAT := &"seq.effect.defeat"
const FLOW_ENEMY_DEFEAT := &"seq.enemy.defeat"
const FLOW_LEAVE := &"seq.defeat.leave_play"


## 基本行动 / 有宿主卡的归因：有卡用卡，无卡用调查员 id（ownership）。
## 禁止铸造虚拟默认卡；`controller_of(inv)` → inv 自身。
## 返回值仍是 **seed**；写击败帧前须 `resolve_cause_source`（§5 多跳）。
static func cause_source_for_actor(
	investigator_id: StringName,
	source_card_id: StringName = &""
) -> StringName:
	if source_card_id != &"":
		return source_card_id
	return investigator_id


## 多跳 provenance 上限（环 / 代理链）；触顶 → truncated，不发明虚拟卡。
const MAX_CAUSE_SOURCE_HOPS := 8


## 将伤害/health-mod **种子**解析为终端 cause_source（卡或调查员）。
## 一层 `source_card_id` / deal params 不够时沿 Registration → AbilityUnitRef → 卡/调查员走链。
## `seed`：StringName，或 Dictionary FrameHint / AbilityUnitRef.to_log_dict()。
static func resolve_cause_source(game_ctx: GameContext, seed: Variant) -> StringName:
	var hit := resolve_cause_source_hit(game_ctx, seed)
	return hit.get("id", &"") as StringName


## 详细命中：`{ id, kind, hops, truncated }`；kind = &"card" | &"investigator" | &""。
static func resolve_cause_source_hit(game_ctx: GameContext, seed: Variant) -> Dictionary:
	var hops: Array = []
	var seen: Dictionary = {}
	var cur: Variant = seed
	var truncated := false
	for _i in range(MAX_CAUSE_SOURCE_HOPS):
		var key := _cause_seed_key(cur)
		if key == &"":
			return _cause_hit(&"", &"", hops, truncated)
		if seen.has(key):
			truncated = true
			break
		seen[key] = true
		hops.append({"seed": key})

		var classified := _classify_cause_seed(game_ctx, cur)
		var kind: StringName = classified.get("kind", &"") as StringName
		var id: StringName = classified.get("id", &"") as StringName
		var next: Variant = classified.get("next", null)

		if kind == &"card" or kind == &"investigator":
			return _cause_hit(id, kind, hops, truncated)
		if next == null or _cause_seed_key(next) == &"":
			## 无法再 hop：若 id 非空权当终端猜测，否则失败。
			if id != &"":
				return _cause_hit(id, &"card", hops, truncated)
			return _cause_hit(&"", &"", hops, truncated)
		cur = next
	return _cause_hit(&"", &"", hops, true)


static func _cause_hit(
	id: StringName, kind: StringName, hops: Array, truncated: bool
) -> Dictionary:
	return {"id": id, "kind": kind, "hops": hops, "truncated": truncated}


static func _cause_seed_key(seed: Variant) -> StringName:
	if seed == null:
		return &""
	if typeof(seed) == TYPE_STRING_NAME or typeof(seed) == TYPE_STRING:
		return seed as StringName
	if typeof(seed) == TYPE_DICTIONARY:
		var d: Dictionary = seed
		if d.has("instance_id") and str(d.get("instance_id", "")) != "":
			return StringName("ability:%s" % str(d.get("instance_id")))
		if d.has("cause_source") and str(d.get("cause_source", "")) != "":
			return StringName("hint:%s" % str(d.get("cause_source")))
		if d.has("card_id") and str(d.get("card_id", "")) != "":
			return StringName("hint:%s" % str(d.get("card_id")))
		if d.has("id") and str(d.get("id", "")) != "":
			return StringName("ref:%s" % str(d.get("id")))
		if d.has("ability_id") and str(d.get("ability_id", "")) != "":
			return StringName("ability_id:%s" % str(d.get("ability_id")))
	return &""


## 分类当前种子：终端 card/investigator，或给出 next hop。
static func _classify_cause_seed(game_ctx: GameContext, seed: Variant) -> Dictionary:
	if typeof(seed) == TYPE_DICTIONARY:
		return _classify_cause_dict(game_ctx, seed as Dictionary)
	var id := seed as StringName
	if id == &"":
		return {"kind": &"", "id": &"", "next": null}
	if _is_investigator_id(game_ctx, id):
		return {"kind": &"investigator", "id": id, "next": null}
	if _is_card_id(game_ctx, id):
		return {"kind": &"card", "id": id, "next": null}
	var from_reg := _hop_registration_source(game_ctx, id)
	if from_reg != &"":
		return {"kind": &"", "id": &"", "next": from_reg}
	## 未知 id：保守当作卡终端（调用方已给卡 id、世界尚未登记时）。
	return {"kind": &"card", "id": id, "next": null}


static func _classify_cause_dict(game_ctx: GameContext, d: Dictionary) -> Dictionary:
	## AbilityUnitRef / log dict
	if d.has("instance_id") or d.has("definition_id") or d.has("ability_id"):
		var inst: StringName = d.get("instance_id", &"") as StringName
		if inst != &"":
			return {"kind": &"", "id": &"", "next": inst}
		## definition-only：P1 再按 controller 场上定位；P0 停。
		return {"kind": &"", "id": &"", "next": null}
	## FrameHint
	var cs: StringName = d.get("cause_source", &"") as StringName
	if cs != &"":
		return {"kind": &"", "id": &"", "next": cs}
	var card: StringName = d.get("card_id", &"") as StringName
	if card != &"":
		return {"kind": &"", "id": &"", "next": card}
	var ab: StringName = d.get("source_ability_id", &"") as StringName
	if ab != &"":
		return {"kind": &"", "id": &"", "next": {"ability_id": ab}}
	var inv: StringName = d.get("controller_id", &"") as StringName
	if inv != &"" and _is_investigator_id(game_ctx, inv):
		return {"kind": &"investigator", "id": inv, "next": null}
	return {"kind": &"", "id": &"", "next": null}


static func _is_investigator_id(game_ctx: GameContext, id: StringName) -> bool:
	if game_ctx == null or game_ctx.state == null or game_ctx.state.registry == null or id == &"":
		return false
	return game_ctx.state.registry.get_investigator(id) != null


static func _is_card_id(game_ctx: GameContext, id: StringName) -> bool:
	if game_ctx == null or game_ctx.state == null or game_ctx.state.registry == null or id == &"":
		return false
	return game_ctx.state.registry.get_card(id) != null


## Registration → 卡宿主 hop（controller_id 常为挂载卡；drawn_card 视 WHILE_DRAWN）。
static func _hop_registration_source(game_ctx: GameContext, reg_id: StringName) -> StringName:
	if game_ctx == null or game_ctx.registrations == null or reg_id == &"":
		return &""
	var reg: Registration = game_ctx.registrations.get_by_id(reg_id)
	if reg == null:
		return &""
	if reg.controller_id != &"":
		return reg.controller_id
	return reg.drawn_card_id


static func nest_or_run(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var p := _normalize_params(game_ctx, params)
	if p.is_empty():
		return {"ok": false, "defeated": false, "error": "invalid_params"}
	if not _eligible(game_ctx, p):
		return {"ok": true, "defeated": false, "subject": p.get("subject", &"")}
	var flow_id := _entry_flow_id(game_ctx, p)
	if (
		game_ctx != null
		and game_ctx.sequence_catalog != null
		and flow_id != &""
		and game_ctx.sequence_catalog.has_flow(flow_id)
	):
		return game_ctx.sequence_catalog.nest(game_ctx, flow_id, p)
	return resolve(game_ctx, p)


static func run(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var p := _normalize_params(game_ctx, params)
	if p.is_empty():
		return {"ok": false, "defeated": false, "error": "invalid_params"}
	if not _eligible(game_ctx, p):
		return {"ok": true, "defeated": false, "subject": p.get("subject", &"")}
	var flow_id := _entry_flow_id(game_ctx, p)
	if (
		game_ctx != null
		and game_ctx.sequence_catalog != null
		and flow_id != &""
		and game_ctx.sequence_catalog.has_flow(flow_id)
	):
		return game_ctx.sequence_catalog.run(game_ctx, flow_id, p)
	return resolve(game_ctx, p)


## 伤变路径常态检测：damage ≥ health → 击败（cause=damage_cap, cap_trigger=damage_write）。
## `cause_source` = **本次写入伤害**、把量推过线的来源卡（「you defeat」读 step:cause_source）。
static func check_enemy_damage_cap(
	game_ctx: GameContext,
	enemy_id: StringName,
	cause_source: StringName = &""
) -> Dictionary:
	return _enemy_damage_cap(
		game_ctx, enemy_id, cause_source, CAP_TRIGGER_DAMAGE_WRITE
	)


## 血变路径：effective health 变更后 recheck（对齐 Rust `recheck_after_stat_change`）。
## `cause_source` 参数是 **种子**（FoldStat/Registration 的 source 卡，或 Policy/reg id）—
## 写帧前经 `resolve_cause_source`。**不是** subject 敌人，也 **不是** 先前堆伤的卡。
## cap_trigger=health_change。
static func recheck_enemy_after_stat_change(
	game_ctx: GameContext,
	enemy_id: StringName,
	cause_source: StringName = &""
) -> Dictionary:
	return _enemy_damage_cap(
		game_ctx, enemy_id, cause_source, CAP_TRIGGER_HEALTH_CHANGE
	)


## 瞬时改敌 health（血变入口）：写入新值后若已过线 → recheck（seed → resolve）。
## 所有中局改敌血量应走此 API，禁止裸写 `enemy.health` 后不 recheck。
static func apply_enemy_health_change(
	game_ctx: GameContext,
	enemy_id: StringName,
	new_health: int,
	cause_source_seed: StringName = &""
) -> Dictionary:
	if game_ctx == null or game_ctx.state == null or enemy_id == &"":
		return {"ok": false, "defeated": false, "error": "invalid_params"}
	var enemy := game_ctx.state.registry.get_enemy(enemy_id)
	if enemy == null:
		return {"ok": false, "defeated": false, "error": "unknown_enemy"}
	enemy.health = new_health
	var recheck := recheck_enemy_after_stat_change(
		game_ctx, enemy_id, cause_source_seed
	)
	recheck["ok"] = true
	recheck["health"] = enemy.health
	return recheck


## Composition 叶 → 击败归因种子：卡宿主优先，否则 AbilityUnitRef / FrameHint。
static func seed_from_composition(node: CompositionNode) -> Variant:
	if node == null:
		return &""
	if node.card_id != &"":
		return node.card_id
	if node.provenance != null:
		var d := node.provenance.to_log_dict()
		if str(d.get("instance_id", "")) != "" or str(d.get("ability_id", "")) != "":
			return d
	if node.source_ability_id != &"":
		return {
			"source_ability_id": node.source_ability_id,
			"controller_id": node.inv_id,
		}
	return &""


static func _enemy_damage_cap(
	game_ctx: GameContext,
	enemy_id: StringName,
	cause_source: StringName,
	cap_trigger: StringName
) -> Dictionary:
	var params := {
		"subject": SUBJECT_ENEMY,
		"enemy_id": enemy_id,
		"cause": CAUSE_DAMAGE_CAP,
		"cap_trigger": cap_trigger,
	}
	if cause_source != &"":
		## seed → 多跳解析后的终端（卡或调查员）；可选保留种子供调试。
		params["cause_source_seed"] = cause_source
		params["cause_source"] = resolve_cause_source(game_ctx, cause_source)
	return nest_or_run(game_ctx, params)


## 调查员伤/恐常态检测。
static func check_investigator_caps(game_ctx: GameContext, inv_id: StringName) -> Dictionary:
	if game_ctx == null or game_ctx.state == null or inv_id == &"":
		return {"ok": false, "defeated": false}
	var inv := game_ctx.state.registry.get_investigator(inv_id)
	if inv == null or inv.eliminated:
		return {"ok": false, "defeated": false}
	var cause := &""
	if inv.health > 0 and inv.damage_taken >= inv.health:
		cause = CAUSE_DAMAGE_CAP
	elif inv.sanity > 0 and inv.horror_taken >= inv.sanity:
		cause = CAUSE_HORROR_CAP
	if cause == &"":
		return {"ok": true, "defeated": false}
	return nest_or_run(
		game_ctx,
		{
			"subject": SUBJECT_INVESTIGATOR,
			"investigator_id": inv_id,
			"cause": cause,
		}
	)


## 支援资产伤/恐常态检测（tokens vs 印刷 health/sanity）。
static func check_asset_caps(game_ctx: GameContext, card_id: StringName) -> Dictionary:
	if game_ctx == null or game_ctx.state == null or card_id == &"":
		return {"ok": false, "defeated": false}
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null or not _asset_in_play(card):
		return {"ok": false, "defeated": false}
	var health := CardRegistry.printed_health(card.id.definition_id)
	var sanity := CardRegistry.printed_sanity(card.id.definition_id)
	var cause := &""
	if health > 0 and card.tokens.damage >= health:
		cause = CAUSE_DAMAGE_CAP
	elif sanity > 0 and card.tokens.horror >= sanity:
		cause = CAUSE_HORROR_CAP
	if cause == &"":
		return {"ok": true, "defeated": false}
	return nest_or_run(
		game_ctx,
		{
			"subject": SUBJECT_ASSET,
			"card_id": card_id,
			"cause": cause,
		}
	)


## 对场上支援造成伤害并常态检测击败（POOL → 卡 Transfer）。
static func deal_damage_to_asset(
	game_ctx: GameContext,
	card_id: StringName,
	amount: int
) -> Dictionary:
	if game_ctx == null or game_ctx.state == null or card_id == &"" or amount <= 0:
		return {"ok": false, "defeated": false}
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null or not _asset_in_play(card):
		return {"ok": false, "defeated": false}
	if game_ctx.mutator == null:
		return {"ok": false, "defeated": false}
	if not game_ctx.mutator.transfer_marker(
		AhcEnums.MarkerKind.DAMAGE,
		amount,
		MarkerSlot.supply(AhcEnums.MarkerKind.DAMAGE),
		MarkerSlot.card(card_id, AhcEnums.MarkerKind.DAMAGE)
	):
		return {"ok": false, "defeated": false}
	var check := check_asset_caps(game_ctx, card_id)
	check["ok"] = true
	check["damage"] = card.tokens.damage
	return check


## 对场上支援造成恐惧并常态检测击败（POOL → 卡 Transfer）。
static func deal_horror_to_asset(
	game_ctx: GameContext,
	card_id: StringName,
	amount: int
) -> Dictionary:
	if game_ctx == null or game_ctx.state == null or card_id == &"" or amount <= 0:
		return {"ok": false, "defeated": false}
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null or not _asset_in_play(card):
		return {"ok": false, "defeated": false}
	if game_ctx.mutator == null:
		return {"ok": false, "defeated": false}
	if not game_ctx.mutator.transfer_marker(
		AhcEnums.MarkerKind.HORROR,
		amount,
		MarkerSlot.supply(AhcEnums.MarkerKind.HORROR),
		MarkerSlot.card(card_id, AhcEnums.MarkerKind.HORROR)
	):
		return {"ok": false, "defeated": false}
	var check := check_asset_caps(game_ctx, card_id)
	check["ok"] = true
	check["horror"] = card.tokens.horror
	return check


static func defeat_enemy_effect(
	game_ctx: GameContext,
	enemy_id: StringName,
	cause_source: StringName = &""
) -> Dictionary:
	var params := {
		"subject": SUBJECT_ENEMY,
		"enemy_id": enemy_id,
		"cause": CAUSE_EFFECT,
	}
	if cause_source != &"":
		params["cause_source_seed"] = cause_source
		params["cause_source"] = resolve_cause_source(game_ctx, cause_source)
	return nest_or_run(game_ctx, params)


static func defeat_investigator_effect(game_ctx: GameContext, inv_id: StringName) -> Dictionary:
	return nest_or_run(
		game_ctx,
		{
			"subject": SUBJECT_INVESTIGATOR,
			"investigator_id": inv_id,
			"cause": CAUSE_EFFECT,
		}
	)


static func defeat_asset_effect(game_ctx: GameContext, card_id: StringName) -> Dictionary:
	return nest_or_run(
		game_ctx,
		{
			"subject": SUBJECT_ASSET,
			"card_id": card_id,
			"cause": CAUSE_EFFECT,
		}
	)


## Catalog handler（`seq.effect.defeat` / `seq.enemy.defeat`）：Cancel 则停；否则 nest 退场。
static func resolve(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var p := _normalize_params(game_ctx, params)
	if p.is_empty():
		return {"ok": false, "defeated": false, "error": "invalid_params"}
	var subject: StringName = p.get("subject", &"") as StringName
	var bind := _cancel_bind(p, subject)
	if (
		game_ctx != null
		and game_ctx.memory != null
		and (
			game_ctx.memory.is_sequence_cancelled(FLOW_DEFEAT, bind)
			or game_ctx.memory.is_sequence_cancelled(FLOW_ENEMY_DEFEAT, bind)
		)
	):
		## 消费本次 Cancel：伤/恐常态检测之后仍可再触发。
		game_ctx.memory.clear_sequence_cancel(FLOW_DEFEAT, bind)
		game_ctx.memory.clear_sequence_cancel(FLOW_ENEMY_DEFEAT, bind)
		return {
			"ok": false,
			"defeated": false,
			"cancelled": true,
			"subject": subject,
			"cause_source": p.get("cause_source", &""),
			"cause_source_seed": p.get("cause_source_seed", &""),
			"cap_trigger": p.get("cap_trigger", &""),
			"cause": p.get("cause", &""),
		}
	var leave_res: Dictionary
	if (
		game_ctx != null
		and game_ctx.sequence_catalog != null
		and game_ctx.sequence_catalog.has_flow(FLOW_LEAVE)
	):
		leave_res = game_ctx.sequence_catalog.nest(game_ctx, FLOW_LEAVE, p)
	else:
		leave_res = leave_play(game_ctx, p)
	## 把解析后的归因带回调用方 / 竖切测（TC payload 已在建帧时带上）。
	if leave_res == null:
		leave_res = {}
	leave_res["cause_source"] = p.get("cause_source", &"")
	leave_res["cause_source_seed"] = p.get("cause_source_seed", &"")
	leave_res["cap_trigger"] = p.get("cap_trigger", &"")
	leave_res["cause"] = p.get("cause", &"")
	return leave_res


static func leave_play(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var p := _normalize_params(game_ctx, params)
	var subject: StringName = p.get("subject", &"") as StringName
	match subject:
		SUBJECT_ENEMY:
			return _leave_enemy(game_ctx, p)
		SUBJECT_INVESTIGATOR:
			return _leave_investigator(game_ctx, p)
		SUBJECT_ASSET:
			return _leave_asset(game_ctx, p)
	return {"ok": false, "defeated": false, "error": "unknown_subject"}


static func _entry_flow_id(game_ctx: GameContext, params: Dictionary) -> StringName:
	var subject: StringName = params.get("subject", &"") as StringName
	if (
		subject == SUBJECT_ENEMY
		and game_ctx != null
		and game_ctx.sequence_catalog != null
		and game_ctx.sequence_catalog.has_flow(FLOW_ENEMY_DEFEAT)
	):
		return FLOW_ENEMY_DEFEAT
	return FLOW_DEFEAT


static func _eligible(game_ctx: GameContext, params: Dictionary) -> bool:
	if game_ctx == null or game_ctx.state == null:
		return false
	var subject: StringName = params.get("subject", &"") as StringName
	var cause: StringName = params.get("cause", CAUSE_EFFECT) as StringName
	match subject:
		SUBJECT_ENEMY:
			var enemy_id: StringName = params.get("enemy_id", &"") as StringName
			var enemy := game_ctx.state.registry.get_enemy(enemy_id)
			if enemy == null:
				return false
			if cause == CAUSE_DAMAGE_CAP:
				return enemy.damage >= enemy.health
			return true
		SUBJECT_INVESTIGATOR:
			var inv_id: StringName = params.get("investigator_id", &"") as StringName
			var inv := game_ctx.state.registry.get_investigator(inv_id)
			if inv == null or inv.eliminated:
				return false
			if cause == CAUSE_DAMAGE_CAP:
				return inv.health > 0 and inv.damage_taken >= inv.health
			if cause == CAUSE_HORROR_CAP:
				return inv.sanity > 0 and inv.horror_taken >= inv.sanity
			return true
		SUBJECT_ASSET:
			var card_id: StringName = params.get("card_id", &"") as StringName
			var card := game_ctx.state.registry.get_card(card_id)
			if card == null or not _asset_in_play(card):
				return false
			var health := CardRegistry.printed_health(card.id.definition_id)
			var sanity := CardRegistry.printed_sanity(card.id.definition_id)
			if cause == CAUSE_DAMAGE_CAP:
				return health > 0 and card.tokens.damage >= health
			if cause == CAUSE_HORROR_CAP:
				return sanity > 0 and card.tokens.horror >= sanity
			return true
	return false


static func _normalize_params(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	if params == null or params.is_empty():
		return {}
	var p := params.duplicate()
	var subject := _subject(p)
	if subject == &"":
		return {}
	p["subject"] = subject
	if subject == SUBJECT_ENEMY:
		var enemy_id: StringName = p.get("enemy_id", &"") as StringName
		if enemy_id == &"" or game_ctx == null or game_ctx.state == null:
			return {}
		var enemy := game_ctx.state.registry.get_enemy(enemy_id)
		if enemy == null:
			return {}
		p["location_id"] = p.get("location_id", enemy.location_tag)
		p["definition_id"] = p.get("definition_id", _enemy_definition_id(game_ctx, enemy_id))
		if not p.has("cause"):
			p["cause"] = CAUSE_DAMAGE_CAP
		## 保留 cause_source（解析后的终端卡/调查员）；空串也保留键以便 TC/Cond 读 step。
		## 若调用方只给了种子（StringName / FrameHint dict）、尚未 resolve，在此多跳查询。
		if not p.has("cause_source"):
			p["cause_source"] = &""
		else:
			var raw_cs: Variant = p.get("cause_source", &"")
			if not p.has("cause_source_seed") and _cause_seed_key(raw_cs) != &"":
				p["cause_source_seed"] = raw_cs
			p["cause_source"] = resolve_cause_source(game_ctx, raw_cs)
		## 阈值类：伤变 vs 血变（缺省伤变，兼容旧调用）。
		var cause: StringName = p.get("cause", CAUSE_DAMAGE_CAP) as StringName
		if cause == CAUSE_DAMAGE_CAP or cause == CAUSE_HORROR_CAP:
			if not p.has("cap_trigger") or (p.get("cap_trigger", &"") as StringName) == &"":
				p["cap_trigger"] = (
					CAP_TRIGGER_DAMAGE_WRITE
					if cause == CAUSE_DAMAGE_CAP
					else CAP_TRIGGER_HORROR_WRITE
				)
			else:
				p["cap_trigger"] = p.get("cap_trigger", &"") as StringName
		elif p.has("cap_trigger"):
			p.erase("cap_trigger")
	elif subject == SUBJECT_INVESTIGATOR:
		var inv_id: StringName = p.get(
			"investigator_id", p.get("inv_id", &"")
		) as StringName
		if inv_id == &"":
			return {}
		p["investigator_id"] = inv_id
		if not p.has("cause"):
			p["cause"] = CAUSE_EFFECT
	elif subject == SUBJECT_ASSET:
		var card_id: StringName = p.get("card_id", &"") as StringName
		if card_id == &"" or game_ctx == null or game_ctx.state == null:
			return {}
		var card := game_ctx.state.registry.get_card(card_id)
		if card == null:
			return {}
		p["card_id"] = card_id
		p["definition_id"] = p.get("definition_id", card.id.definition_id)
		p["owner_id"] = p.get("owner_id", card.owner_id)
		if not p.has("cause"):
			p["cause"] = CAUSE_DAMAGE_CAP
	return p


static func _leave_enemy(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var enemy_id: StringName = params.get("enemy_id", &"") as StringName
	var definition_id: StringName = params.get("definition_id", &"") as StringName
	return EnemyDefeatResolver.finalize_leave_play(game_ctx, enemy_id, definition_id)


static func _leave_investigator(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var inv_id: StringName = params.get("investigator_id", &"") as StringName
	var elim := InvestigatorElimination.eliminate(game_ctx, inv_id)
	return {
		"ok": bool(elim.get("eliminated", false)),
		"defeated": bool(elim.get("defeated", false)),
		"eliminated": bool(elim.get("eliminated", false)),
		"investigator_id": inv_id,
		"discarded": elim.get("discarded", []),
		"subject": SUBJECT_INVESTIGATOR,
	}


## 支援退场（≠ discard 效果包装）：
## Victory/复仇 → 胜利区；有玩家所有者 → 其弃牌堆；否则（无主剧情支援）→ REMOVED。
## 依据：FAQ · Lita Chantler（01117）— 临时控制、非牌组成员时离场 → remove from the game。
static func _leave_asset(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	var card_id: StringName = params.get("card_id", &"") as StringName
	if game_ctx == null or game_ctx.state == null or card_id == &"":
		return {"ok": false, "defeated": false}
	var card := game_ctx.state.registry.get_card(card_id)
	if card == null or game_ctx.mutator == null:
		return {"ok": false, "defeated": false}
	var owner_id: StringName = card.owner_id
	var dest := &""
	var moved := false
	var def_id := card.id.definition_id if card.id != null else &""
	if CardRegistry.routes_to_victory_display(def_id):
		moved = game_ctx.mutator.move_card(card_id, CardSlot.victory_display())
		dest = &"victory_display"
	elif game_ctx.state.registry.get_investigator(owner_id) != null:
		moved = game_ctx.mutator.move_card(card_id, CardSlot.discard_top(owner_id))
		dest = &"owner_discard"
	else:
		## 无玩家所有者（临时控制的剧情支援等）→ 从游戏中移除。
		moved = game_ctx.mutator.remove_from_game(card_id)
		dest = &"removed_from_game"
	if game_ctx.log != null:
		game_ctx.log.log(
			AhcEnums.LogCategory.SCENARIO,
			"asset:defeated",
			{"card_id": card_id, "owner": owner_id, "dest": dest, "ok": moved}
		)
	return {
		"ok": moved,
		"defeated": moved,
		"card_id": card_id,
		"subject": SUBJECT_ASSET,
		"dest": dest,
		"via_discard_effect": false,
	}


static func _asset_in_play(card: CardInstance) -> bool:
	if card == null:
		return false
	return (
		card.zone == AhcEnums.Zone.PLAY_AREA
		or card.zone == AhcEnums.Zone.THREAT_AREA
		or card.zone == AhcEnums.Zone.ATTACHED
	)


static func _subject(params: Dictionary) -> StringName:
	var s: StringName = params.get("subject", &"") as StringName
	if s != &"":
		return s
	if params.get("enemy_id", &"") as StringName != &"":
		return SUBJECT_ENEMY
	if (
		params.get("investigator_id", &"") as StringName != &""
		or params.get("inv_id", &"") as StringName != &""
	):
		return SUBJECT_INVESTIGATOR
	if params.get("card_id", &"") as StringName != &"":
		return SUBJECT_ASSET
	return &""


static func _cancel_bind(params: Dictionary, subject: StringName) -> Dictionary:
	match subject:
		SUBJECT_ENEMY:
			return {"card_id": params.get("enemy_id", &"")}
		SUBJECT_INVESTIGATOR:
			return {"card_id": params.get("investigator_id", &"")}
		SUBJECT_ASSET:
			return {"card_id": params.get("card_id", &"")}
	return {}


static func _enemy_definition_id(game_ctx: GameContext, enemy_id: StringName) -> StringName:
	var card := game_ctx.state.registry.get_card(enemy_id)
	if card != null:
		return card.id.definition_id
	return enemy_id

