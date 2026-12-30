class_name CardMotionLayer
extends Control

## 原语级卡牌移动、结算滞留与标记变化动画层（纯视觉叠加，MOUSE_FILTER_IGNORE 绝不阻塞点击）：
## - 放慢全部卡牌飞行与立牌滑行节奏，便于玩家清晰追踪每一步规则结算；
## - 事件打出 / 支援入场 / 敌人现身 / 敌人击败 / 场上能力发动均配备「入场 → 居中滞留 → 归位」三段式演出；
## - 自动识别刚刚经过「遭遇揭示滞留」展示过的卡牌，从居中舞台直接优雅飞向落点，避免重复滞留；
## - 所有 Tween 均绑定到独立视觉替身并配合 WeakRef，快速操作或刷新绝不产生悬空捕获报错。

var _art_cache: CardArtCache = null
var right_safe_margin: float = 0.0
var _prev_cards: Dictionary = {} # card_id -> {region_id, place, def_id, card_type, rect, tokens}
var _prev_inv_loc: String = ""
var _prev_inv_loc_rect: Rect2 = Rect2()
var _prev_inv_stats: Dictionary = {}
var _prev_agenda_doom: int = -1
var _prev_loc_clues: Dictionary = {}
var _has_snapshot: bool = false
var _active_ghosts: Array[Node] = []
var _active_tweens: Array[Tween] = []
var _active_dwell_finishers: Array[Callable] = []

# Context hints supplied by TabletopRoot right before a resolution refresh
var _pending_activation: Dictionary = {} # {card_id, def_id, caption}
var _recently_showcased: Dictionary = {} # card_id -> timestamp_msec (avoid double dwell after encounter_reveal)


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	# Stay above all tabletop zones/cards, but below InteractionPanel (z=90) so modals are never occluded!
	z_index = 80


func bind_art_cache(cache: CardArtCache) -> void:
	_art_cache = cache


func reset_history() -> void:
	_has_snapshot = false
	_prev_cards.clear()
	_prev_inv_loc = ""
	_prev_inv_loc_rect = Rect2()
	_prev_inv_stats.clear()
	_prev_agenda_doom = -1
	_prev_loc_clues.clear()
	_pending_activation.clear()
	_recently_showcased.clear()
	_clear_ghosts()


## 记录刚刚在遭遇揭示横幅里滞留展示过的卡牌（随后生成或弃置时直接从居中平滑滑向落点，不二次滞留）
func mark_recently_showcased(card_id: String) -> void:
	if card_id != "":
		_recently_showcased[card_id] = Time.get_ticks_msec()


## 记录即将结算的卡牌/能力（若该卡未发生区域移动，则在原地触发结算滞留高亮演出）
func record_resolving_card(card_id: String, definition_id: String, caption: String) -> void:
	if card_id == "" and definition_id == "":
		return
	_pending_activation = {
		"card_id": card_id,
		"definition_id": definition_id,
		"caption": caption,
	}


func _clear_ghosts() -> void:
	_active_dwell_finishers.clear()
	for tw: Tween in _active_tweens:
		if tw != null and tw.is_valid():
			tw.kill()
	_active_tweens.clear()
	for n: Node in _active_ghosts:
		if is_instance_valid(n):
			n.queue_free()
	_active_ghosts.clear()


## 立即跳过/收尾所有在途的卡牌滞留展示（恢复落点卡显示并清理替身）
func skip_active_dwells() -> bool:
	if _active_dwell_finishers.is_empty():
		return false
	var list: Array[Callable] = _active_dwell_finishers.duplicate()
	_active_dwell_finishers.clear()
	for fn: Callable in list:
		if fn.is_valid():
			fn.call()
	return true


func has_active_dwells() -> bool:
	return not _active_dwell_finishers.is_empty()


func capture_before_refresh(
	view_state: Dictionary,
	widget_rects: Dictionary,
	zone_anchors: Dictionary
) -> void:
	_prev_cards.clear()
	_prev_loc_clues.clear()
	if view_state.is_empty():
		_has_snapshot = false
		return

	var cards_dict: Dictionary = view_state.get("cards", {}) as Dictionary
	for cid_var: Variant in cards_dict.keys():
		var cid: String = str(cid_var)
		var cinfo: Dictionary = cards_dict[cid_var] as Dictionary
		var place: String = str(cinfo.get("place", ""))
		var rid: String = str(cinfo.get("region_id", ""))
		var rect: Rect2 = _resolve_card_rect(cid, place, rid, widget_rects, zone_anchors)
		_prev_cards[cid] = {
			"region_id": rid,
			"place": place,
			"definition_id": str(cinfo.get("definition_id", "")),
			"card_type": str(cinfo.get("card_type", "")),
			"rect": rect,
			"tokens": (cinfo.get("tokens", {}) as Dictionary).duplicate(true),
		}

	var invs: Array = view_state.get("investigators", []) as Array
	if not invs.is_empty() and invs[0] is Dictionary:
		var inv: Dictionary = invs[0] as Dictionary
		_prev_inv_loc = str(inv.get("location_id", ""))
		if _prev_inv_loc != "":
			_prev_inv_loc_rect = widget_rects.get(_prev_inv_loc, zone_anchors.get("board_center", Rect2())) as Rect2
		_prev_inv_stats = {
			"clues": int(inv.get("clues", 0)),
			"resources": int(inv.get("resources", 0)),
			"damage": int(inv.get("damage", 0)),
			"horror": int(inv.get("horror", 0)),
		}

	var agenda_id: String = str(view_state.get("current_agenda_id", ""))
	if agenda_id != "" and cards_dict.has(agenda_id):
		var atoks: Dictionary = (cards_dict[agenda_id] as Dictionary).get("tokens", {}) as Dictionary
		_prev_agenda_doom = int(atoks.get("doom", 0))
	else:
		_prev_agenda_doom = -1

	for loc_var: Variant in view_state.get("locations", []) as Array:
		if loc_var is Dictionary:
			var loc: Dictionary = loc_var as Dictionary
			_prev_loc_clues[str(loc.get("card_id", ""))] = int(loc.get("clues", 0))

	_has_snapshot = true


func animate_after_refresh(
	new_view: Dictionary,
	new_widgets: Dictionary,
	new_zone_anchors: Dictionary,
	standee_node: Control = null,
	modal_open: bool = false
) -> void:
	if not _has_snapshot or new_view.is_empty():
		_pending_activation.clear()
		return

	var new_rects: Dictionary = {}
	for cid_var: Variant in new_widgets.keys():
		var w: Variant = new_widgets[cid_var]
		if is_instance_valid(w) and w is Control:
			new_rects[str(cid_var)] = (w as Control).get_global_rect()

	var cards_dict: Dictionary = new_view.get("cards", {}) as Dictionary
	var moves: Array[Dictionary] = []
	var moved_card_ids: Dictionary = {}
	var now_ms: int = Time.get_ticks_msec()

	for cid_var: Variant in cards_dict.keys():
		var cid: String = str(cid_var)
		if not _prev_cards.has(cid):
			continue
		var old_c: Dictionary = _prev_cards[cid] as Dictionary
		var new_c: Dictionary = cards_dict[cid_var] as Dictionary
		var old_rid: String = str(old_c.get("region_id", ""))
		var new_rid: String = str(new_c.get("region_id", ""))
		var old_place: String = str(old_c.get("place", ""))
		var new_place: String = str(new_c.get("place", ""))
		var ctype: String = str(new_c.get("card_type", ""))

		if ctype == "investigator":
			continue
		if old_rid == new_rid and old_place == new_place:
			continue
		if not _is_tabletop_place(old_place) and not _is_tabletop_place(new_place):
			continue

		var was_showcased: bool = _recently_showcased.has(cid) and (now_ms - int(_recently_showcased[cid])) < 6000
		if was_showcased:
			_recently_showcased.erase(cid)

		var from_rect: Rect2 = old_c.get("rect", Rect2()) as Rect2
		if was_showcased:
			# Start smoothly from the center showcase stage where the card just lingered!
			var vp: Vector2 = get_viewport_rect().size
			from_rect = Rect2(vp * 0.5 - Vector2(80, 112), Vector2(160, 224))
		var to_rect: Rect2 = _resolve_card_rect(cid, new_place, new_rid, new_rects, new_zone_anchors)
		if from_rect.size.x < 4.0 or to_rect.size.x < 4.0:
			continue
		if from_rect.get_center().distance_to(to_rect.get_center()) < 14.0:
			continue

		moved_card_ids[cid] = true
		moves.append({
			"card_id": cid,
			"definition_id": str(new_c.get("definition_id", old_c.get("definition_id", ""))),
			"card_type": ctype,
			"old_place": old_place,
			"new_place": new_place,
			"from_rect": from_rect,
			"to_rect": to_rect,
			"dest_widget": new_widgets.get(cid, null),
			"was_showcased": was_showcased,
		})

	# Play flights with generous stagger & dramatic dwell on resolution moves!
	if moves.size() <= 10:
		for i: int in range(moves.size()):
			var mv: Dictionary = moves[i]
			var delay: float = float(i) * 0.13
			_spawn_card_flight(mv, delay, modal_open)

	# If an in-play card triggered an ability/reaction without changing zones, showcase its dwell spotlight!
	if not _pending_activation.is_empty():
		var act_cid: String = str(_pending_activation.get("card_id", ""))
		var act_def: String = str(_pending_activation.get("definition_id", ""))
		var act_cap: String = str(_pending_activation.get("caption", ""))
		_pending_activation.clear()
		if act_cid != "" and not moved_card_ids.has(act_cid):
			var src_r: Rect2 = new_rects.get(act_cid, new_zone_anchors.get("board_center", Rect2())) as Rect2
			_spawn_inplace_activation_dwell(act_cid, act_def, act_cap, src_r, modal_open)

	# Animate Investigator Standee glide (slower, graceful 0.68s)
	var invs: Array = new_view.get("investigators", []) as Array
	if not invs.is_empty() and invs[0] is Dictionary:
		var inv: Dictionary = invs[0] as Dictionary
		var new_loc: String = str(inv.get("location_id", ""))
		if (
			standee_node != null
			and is_instance_valid(standee_node)
			and _prev_inv_loc != ""
			and new_loc != ""
			and _prev_inv_loc != new_loc
			and _prev_inv_loc_rect.size.x > 4.0
		):
			var target_pos: Vector2 = standee_node.position
			var parent_ctrl: Control = standee_node.get_parent() as Control
			if parent_ctrl != null:
				var parent_global: Vector2 = parent_ctrl.get_global_rect().position
				var old_standee_local: Vector2 = Vector2(
					_prev_inv_loc_rect.position.x - parent_global.x - 14.0,
					_prev_inv_loc_rect.position.y - parent_global.y + _prev_inv_loc_rect.size.y * 0.34
				)
				standee_node.position = old_standee_local
				standee_node.pivot_offset = standee_node.size * 0.5
				var stw: Tween = standee_node.create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_IN_OUT)
				stw.tween_property(standee_node, "position", target_pos, 0.68)
				stw.tween_property(standee_node, "scale", Vector2(1.22, 1.22), 0.28)
				stw.chain().tween_property(standee_node, "scale", Vector2.ONE, 0.24)

		# Token Delta Floating Popups (slower, clear 1.65s lifetime)
		if not _prev_inv_stats.is_empty():
			var d_clues: int = int(inv.get("clues", 0)) - int(_prev_inv_stats.get("clues", 0))
			var d_res: int = int(inv.get("resources", 0)) - int(_prev_inv_stats.get("resources", 0))
			var d_dmg: int = int(inv.get("damage", 0)) - int(_prev_inv_stats.get("damage", 0))
			var d_hor: int = int(inv.get("horror", 0)) - int(_prev_inv_stats.get("horror", 0))
			if d_clues != 0:
				_spawn_delta_popup(
					("%+d 线索" % d_clues),
					new_zone_anchors.get("stat_clues", Rect2()) as Rect2,
					Color(0.46, 0.94, 0.98) if d_clues > 0 else Color(0.76, 0.72, 0.58),
					"clue"
				)
			if d_res != 0:
				_spawn_delta_popup(
					("%+d 资源" % d_res),
					new_zone_anchors.get("stat_resources", Rect2()) as Rect2,
					Color(0.98, 0.84, 0.40) if d_res > 0 else Color(0.86, 0.66, 0.44),
					"resource"
				)
			if d_dmg != 0:
				_spawn_delta_popup(
					("%+d 伤害" % d_dmg),
					new_zone_anchors.get("stat_health", Rect2()) as Rect2,
					Color(0.98, 0.42, 0.38) if d_dmg > 0 else Color(0.54, 0.94, 0.66),
					"damage"
				)
			if d_hor != 0:
				_spawn_delta_popup(
					("%+d 恐惧" % d_hor),
					new_zone_anchors.get("stat_sanity", Rect2()) as Rect2,
					Color(0.76, 0.56, 0.98) if d_hor > 0 else Color(0.54, 0.94, 0.66),
					"horror"
				)

	# Agenda Doom Delta Popup
	var agenda_id: String = str(new_view.get("current_agenda_id", ""))
	if _prev_agenda_doom >= 0 and agenda_id != "" and cards_dict.has(agenda_id):
		var new_doom: int = int(((cards_dict[agenda_id] as Dictionary).get("tokens", {}) as Dictionary).get("doom", 0))
		var d_doom: int = new_doom - _prev_agenda_doom
		if d_doom > 0:
			var a_rect: Rect2 = new_rects.get(agenda_id, new_zone_anchors.get("agenda", Rect2())) as Rect2
			_spawn_delta_popup("+%d 毁灭" % d_doom, a_rect, Color(0.98, 0.38, 0.52), "doom")

	# Enemy Damage Delta Popups
	for cid_var: Variant in cards_dict.keys():
		var cid: String = str(cid_var)
		if not _prev_cards.has(cid):
			continue
		var new_c: Dictionary = cards_dict[cid_var] as Dictionary
		if str(new_c.get("card_type", "")) != "enemy":
			continue
		var old_dmg: int = int(((_prev_cards[cid] as Dictionary).get("tokens", {}) as Dictionary).get("damage", 0))
		var new_dmg: int = int((new_c.get("tokens", {}) as Dictionary).get("damage", 0))
		if new_dmg > old_dmg and new_rects.has(cid):
			_spawn_delta_popup("+%d 伤害" % (new_dmg - old_dmg), new_rects[cid] as Rect2, Color(0.98, 0.44, 0.34), "damage")


func _spawn_card_flight(mv: Dictionary, delay: float, modal_open: bool) -> void:
	var cid: String = str(mv["card_id"])
	var def_id: String = str(mv["definition_id"])
	var ctype: String = str(mv["card_type"])
	var old_place: String = str(mv["old_place"])
	var new_place: String = str(mv["new_place"])
	var from_rect: Rect2 = mv["from_rect"] as Rect2
	var to_rect: Rect2 = mv["to_rect"] as Rect2
	var dest_w: Variant = mv["dest_widget"]
	var was_showcased: bool = bool(mv.get("was_showcased", false))

	var title_zh: String = TabletopCatalog.card_title(def_id, cid)

	# Classify dramatic resolution moves that deserve a clear Center Stage Dwell!
	var is_event_resolve: bool = (old_place == "hand" and new_place == "investigator_discard" and ctype == "event")
	var is_asset_enter: bool = (old_place == "hand" and (new_place == "play_area" or new_place == "play"))
	var is_enemy_spawn: bool = (
		not was_showcased
		and old_place == "encounter_deck"
		and ctype == "enemy"
		and new_place in ["on", "at", "location", "threat_area"]
	)
	var is_enemy_defeat: bool = (
		ctype == "enemy"
		and old_place in ["on", "at", "location", "threat_area"]
		and new_place in ["encounter_discard", "victory_display"]
	)

	var dwell_sec: float = 0.0
	var stage_caption: String = ""
	var glow_col: Color = Color(0.42, 0.86, 0.96)
	if is_event_resolve:
		dwell_sec = 0.95
		stage_caption = "✨ 结算事件 · %s" % title_zh
		glow_col = Color(0.98, 0.82, 0.34)
	elif is_asset_enter:
		dwell_sec = 0.72
		stage_caption = "🛡 装备入场 · %s" % title_zh
		glow_col = Color(0.42, 0.88, 0.98)
	elif is_enemy_spawn:
		dwell_sec = 0.82
		stage_caption = "☠ 敌人现身 · %s" % title_zh
		glow_col = Color(0.96, 0.34, 0.30)
	elif is_enemy_defeat:
		dwell_sec = 0.70
		stage_caption = "⚔ 已击败 · %s" % title_zh
		glow_col = Color(0.98, 0.68, 0.28)
	elif ctype == "enemy" or old_place == "encounter_deck" or new_place == "threat_area":
		glow_col = Color(0.96, 0.36, 0.32)
	elif new_place == "play_area" or new_place == "play":
		glow_col = Color(0.98, 0.82, 0.34)
	elif new_place.ends_with("discard"):
		glow_col = Color(0.64, 0.68, 0.78)

	var to_size: Vector2 = Vector2(
		clampf(to_rect.size.x, 70.0, 148.0),
		clampf(to_rect.size.y, 94.0, 204.0)
	)
	var from_size: Vector2 = Vector2(
		clampf(from_rect.size.x, 66.0, 154.0),
		clampf(from_rect.size.y, 88.0, 214.0)
	)
	# Keep dwelling card compact so it NEVER obscures the central tabletop locations!
	var render_size: Vector2 = Vector2(114, 160) if dwell_sec > 0.0 else to_size

	var show_back: bool = (old_place == "investigator_deck" and new_place == "investigator_deck")
	var ghost: CardWidget = CardWidget.new()
	ghost.mouse_filter = Control.MOUSE_FILTER_STOP if dwell_sec > 0.0 else Control.MOUSE_FILTER_IGNORE
	ghost.hover_scale = 1.0
	ghost.hover_lift_px = 0.0
	add_child(ghost)
	ghost.setup(cid, def_id, _art_cache, render_size, show_back, true)
	ghost.mouse_filter = Control.MOUSE_FILTER_STOP if dwell_sec > 0.0 else Control.MOUSE_FILTER_IGNORE
	ghost.set_visual_flags(true, glow_col, false, false)

	var caption_pill: PanelContainer = null
	if stage_caption != "":
		caption_pill = _make_stage_caption(stage_caption, glow_col, dwell_sec > 0.0)
		caption_pill.position = Vector2((render_size.x - 190.0) * 0.5, -34.0)
		caption_pill.custom_minimum_size = Vector2(190.0, 0.0)
		caption_pill.modulate.a = 0.0
		ghost.add_child(caption_pill)

	var start_center: Vector2 = from_rect.get_center()
	var end_center: Vector2 = to_rect.get_center()
	var start_scale: Vector2 = Vector2(
		clampf(from_size.x / maxf(1.0, render_size.x), 0.45, 1.20),
		clampf(from_size.y / maxf(1.0, render_size.y), 0.45, 1.20)
	)
	var end_scale: Vector2 = Vector2(
		clampf(to_size.x / maxf(1.0, render_size.x), 0.45, 1.15),
		clampf(to_size.y / maxf(1.0, render_size.y), 0.45, 1.15)
	)

	ghost.pivot_offset = render_size * 0.5
	ghost.position = start_center - render_size * 0.5
	ghost.scale = start_scale
	ghost.modulate.a = 0.0 if delay > 0.0 else 0.98
	_active_ghosts.append(ghost)

	var dest_ref: WeakRef = null
	var dest_target: Control = null
	if is_instance_valid(dest_w) and dest_w is Control:
		var dw_ctrl: Control = dest_w as Control
		# If the card sits inside a dedicated card-slot VBoxContainer (Play/Threat/Location),
		# fade the entire slot so its action pills appear cleanly together with the landing card!
		if dw_ctrl.get_parent() is VBoxContainer and dw_ctrl.get_parent().get_child_count() <= 2:
			dest_target = dw_ctrl.get_parent() as Control
		else:
			dest_target = dw_ctrl
		dest_target.modulate.a = 0.0
		dest_ref = weakref(dest_target)
	var ghost_ref: WeakRef = weakref(ghost)
	var cap_ref: WeakRef = weakref(caption_pill) if caption_pill != null else null

	var fade_out_at_end: bool = new_place in ["investigator_deck", "investigator_discard", "encounter_discard", "victory_display", "set_aside"]
	var tw: Tween = ghost.create_tween()
	_active_tweens.append(tw)
	if delay > 0.0:
		tw.tween_interval(delay)
		tw.tween_callback(func() -> void:
			var g: Object = ghost_ref.get_ref()
			if is_instance_valid(g) and g is Control:
				(g as Control).modulate.a = 0.98
		)

	var finish_cb: Callable = func() -> void:
		if tw != null and tw.is_valid():
			tw.kill()
		if dest_ref != null:
			var d: Object = dest_ref.get_ref()
			if is_instance_valid(d) and d is Control:
				var ctrl: Control = d as Control
				ctrl.modulate.a = 1.0
				ctrl.scale = Vector2.ONE
		var g: Object = ghost_ref.get_ref()
		if is_instance_valid(g) and g is Node:
			_active_ghosts.erase(g)
			(g as Node).queue_free()

	if dwell_sec > 0.0:
		_active_dwell_finishers.append(finish_cb)
		ghost.tooltip_text = "点击立即跳过滞留展示"
		ghost.card_clicked.connect(func(_c: String, _d: String) -> void:
			_active_dwell_finishers.erase(finish_cb)
			finish_cb.call()
		)
		# 3-Phase Non-Blocking Side-Lane Showcase: Glide to Play-Area Right-Edge Lane -> Dwell -> Glide to Destination!
		var vp: Vector2 = get_viewport_rect().size
		var lane_x: float = vp.x - right_safe_margin - 112.0
		var stage_center: Vector2 = Vector2(lane_x, clampf(vp.y * 0.36, 195.0, 310.0))
		if is_enemy_defeat:
			stage_center = start_center - Vector2(0.0, 20.0)
		elif modal_open:
			stage_center = Vector2(lane_x, clampf(vp.y * 0.44, 210.0, 360.0))
		var stage_scale: Vector2 = Vector2(1.0, 1.0) if not is_enemy_defeat else Vector2(0.90, 0.90)
		var enter_dur: float = 0.26 if is_enemy_defeat else 0.40
		var exit_dur: float = 0.44

		# Phase 1: Glide to Showcase Stage
		var mid1: Vector2 = (start_center + stage_center) * 0.5 - Vector2(0.0, 36.0)
		tw.tween_method(func(t: float) -> void:
			var g: Object = ghost_ref.get_ref()
			if not is_instance_valid(g) or not (g is Control):
				return
			var gc: Control = g as Control
			var e: float = 1.0 - pow(1.0 - t, 3.0)
			var inv_e: float = 1.0 - e
			var pc: Vector2 = inv_e * inv_e * start_center + 2.0 * inv_e * e * mid1 + e * e * stage_center
			gc.position = pc - render_size * 0.5
			gc.scale = start_scale.lerp(stage_scale, e)
			gc.rotation_degrees = sin(e * PI) * 4.0
			if cap_ref != null:
				var cp: Object = cap_ref.get_ref()
				if is_instance_valid(cp) and cp is Control:
					(cp as Control).modulate.a = clampf(e * 1.4, 0.0, 1.0)
		, 0.0, 1.0, enter_dur)

		# Phase 2: Dwell / Linger steadily on stage with gentle breathing pulse!
		tw.tween_method(func(t: float) -> void:
			var g: Object = ghost_ref.get_ref()
			if not is_instance_valid(g) or not (g is Control):
				return
			var gc: Control = g as Control
			var breathe: float = 1.0 + 0.025 * sin(t * PI)
			gc.scale = stage_scale * breathe
		, 0.0, 1.0, dwell_sec)

		# Phase 3: Graceful Glide to Final Destination / Discard
		var mid2: Vector2 = (stage_center + end_center) * 0.5 - Vector2(0.0, 42.0)
		var final_scale: Vector2 = end_scale * 0.65 if fade_out_at_end else end_scale
		tw.tween_method(func(t: float) -> void:
			var g: Object = ghost_ref.get_ref()
			if not is_instance_valid(g) or not (g is Control):
				return
			var gc: Control = g as Control
			var e: float = t * t * (3.0 - 2.0 * t)
			var inv_e: float = 1.0 - e
			var pc: Vector2 = inv_e * inv_e * stage_center + 2.0 * inv_e * e * mid2 + e * e * end_center
			gc.position = pc - render_size * 0.5
			gc.scale = stage_scale.lerp(final_scale, e)
			gc.rotation_degrees = sin(e * PI) * clampf((end_center.x - stage_center.x) * 0.012, -9.0, 9.0)
			if cap_ref != null:
				var cp: Object = cap_ref.get_ref()
				if is_instance_valid(cp) and cp is Control:
					(cp as Control).modulate.a = clampf(1.0 - e * 2.2, 0.0, 1.0)
			if fade_out_at_end and e > 0.55:
				gc.modulate.a = clampf(1.0 - (e - 0.55) / 0.45, 0.0, 1.0)
		, 0.0, 1.0, exit_dur)
	else:
		# Graceful slowed single-arc flight (0.68s)
		var arc_lift: float = clampf(start_center.distance_to(end_center) * 0.17, 26.0, 92.0)
		var mid_center: Vector2 = (start_center + end_center) * 0.5 - Vector2(0.0, arc_lift)
		var tilt_deg: float = clampf((end_center.x - start_center.x) * 0.014, -9.0, 9.0)
		var duration: float = 0.72 if was_showcased else 0.68
		var s_end: Vector2 = end_scale * 0.62 if fade_out_at_end else end_scale
		tw.tween_method(func(t: float) -> void:
			var g: Object = ghost_ref.get_ref()
			if not is_instance_valid(g) or not (g is Control):
				return
			var gc: Control = g as Control
			var ease_t: float = 1.0 - pow(1.0 - t, 3.0)
			var inv_t: float = 1.0 - ease_t
			var pos_c: Vector2 = inv_t * inv_t * start_center + 2.0 * inv_t * ease_t * mid_center + ease_t * ease_t * end_center
			gc.position = pos_c - render_size * 0.5
			gc.scale = start_scale.lerp(s_end, ease_t)
			gc.rotation_degrees = sin(ease_t * PI) * tilt_deg
			if fade_out_at_end and ease_t > 0.62:
				gc.modulate.a = clampf(1.0 - (ease_t - 0.62) / 0.38, 0.0, 1.0)
		, 0.0, 1.0, duration)

	tw.tween_callback(func() -> void:
		_active_dwell_finishers.erase(finish_cb)
		if dest_ref != null:
			var d: Object = dest_ref.get_ref()
			if is_instance_valid(d) and d is Control:
				var ctrl: Control = d as Control
				ctrl.modulate.a = 1.0
				ctrl.pivot_offset = ctrl.size * 0.5
				var pop: Tween = ctrl.create_tween().set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
				ctrl.scale = Vector2(1.09, 1.09)
				pop.tween_property(ctrl, "scale", Vector2.ONE, 0.22)
		var g: Object = ghost_ref.get_ref()
		if is_instance_valid(g) and g is Node:
			_active_ghosts.erase(g)
			(g as Node).queue_free()
	)


## 原地触发能力 / 反应结算时的侧边短时展示（不遮挡棋盘中心，点击即可提前结束）
func _spawn_inplace_activation_dwell(
	card_id: String,
	def_id: String,
	caption: String,
	src_rect: Rect2,
	_modal_open: bool
) -> void:
	if def_id == "":
		return
	var is_land: bool = TabletopCatalog.is_landscape(def_id)
	var render_size: Vector2 = Vector2(162, 114) if is_land else Vector2(114, 160)
	var ghost: CardWidget = CardWidget.new()
	ghost.mouse_filter = Control.MOUSE_FILTER_STOP
	ghost.hover_scale = 1.0
	ghost.hover_lift_px = 0.0
	add_child(ghost)
	ghost.setup(card_id, def_id, _art_cache, render_size, false, true)
	ghost.mouse_filter = Control.MOUSE_FILTER_STOP
	ghost.tooltip_text = "点击立即跳过滞留展示"
	var glow_col: Color = Color(0.98, 0.80, 0.32)
	ghost.set_visual_flags(true, glow_col, false, false)

	var cap_txt: String = caption if caption != "" else ("⚡ 触发结算 · %s" % TabletopCatalog.card_title(def_id, card_id))
	var cap_pill: PanelContainer = _make_stage_caption(cap_txt, glow_col, true)
	cap_pill.position = Vector2((render_size.x - 194.0) * 0.5, -34.0)
	cap_pill.custom_minimum_size = Vector2(194.0, 0.0)
	ghost.add_child(cap_pill)

	var vp: Vector2 = get_viewport_rect().size
	var lane_x: float = vp.x - right_safe_margin - 112.0
	var start_c: Vector2 = src_rect.get_center() if src_rect.size.x > 4.0 else Vector2(lane_x, 260.0)
	var stage_c: Vector2 = Vector2(lane_x, clampf(vp.y * 0.36, 195.0, 310.0))

	ghost.pivot_offset = render_size * 0.5
	ghost.position = start_c - render_size * 0.5
	ghost.scale = Vector2(0.55, 0.55)
	ghost.modulate.a = 0.0
	_active_ghosts.append(ghost)
	var ghost_ref: WeakRef = weakref(ghost)

	var tw: Tween = ghost.create_tween()
	_active_tweens.append(tw)
	var finish_cb: Callable = func() -> void:
		if tw != null and tw.is_valid():
			tw.kill()
		var g: Object = ghost_ref.get_ref()
		if is_instance_valid(g) and g is Node:
			_active_ghosts.erase(g)
			(g as Node).queue_free()
	_active_dwell_finishers.append(finish_cb)
	ghost.card_clicked.connect(func(_c: String, _d: String) -> void:
		_active_dwell_finishers.erase(finish_cb)
		finish_cb.call()
	)

	tw.tween_method(func(t: float) -> void:
		var g: Object = ghost_ref.get_ref()
		if not is_instance_valid(g) or not (g is Control):
			return
		var gc: Control = g as Control
		var e: float = 1.0 - pow(1.0 - t, 3.0)
		gc.position = start_c.lerp(stage_c, e) - render_size * 0.5
		gc.scale = Vector2(0.55, 0.55).lerp(Vector2.ONE, e)
		gc.modulate.a = clampf(e * 1.6, 0.0, 1.0)
	, 0.0, 1.0, 0.32)
	tw.tween_method(func(t: float) -> void:
		var g: Object = ghost_ref.get_ref()
		if not is_instance_valid(g) or not (g is Control):
			return
		var gc: Control = g as Control
		var s: float = 1.0 + 0.024 * sin(t * PI)
		gc.scale = Vector2(s, s)
	, 0.0, 1.0, 0.85)
	tw.tween_method(func(t: float) -> void:
		var g: Object = ghost_ref.get_ref()
		if not is_instance_valid(g) or not (g is Control):
			return
		var gc: Control = g as Control
		var e: float = t * t
		gc.position = stage_c.lerp(start_c, e) - render_size * 0.5
		gc.scale = Vector2.ONE.lerp(Vector2(0.68, 0.68), e)
		gc.modulate.a = clampf(1.0 - e, 0.0, 1.0)
	, 0.0, 1.0, 0.30)
	tw.tween_callback(func() -> void:
		_active_dwell_finishers.erase(finish_cb)
		var g: Object = ghost_ref.get_ref()
		if is_instance_valid(g) and g is Node:
			_active_ghosts.erase(g)
			(g as Node).queue_free()
	)


func _make_stage_caption(txt: String, col: Color, show_skip_hint: bool = false) -> PanelContainer:
	var p: PanelContainer = PanelContainer.new()
	p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var st: StyleBoxFlat = StyleBoxFlat.new()
	st.bg_color = Color(0.05, 0.065, 0.095, 0.95)
	st.border_color = col
	st.set_border_width_all(1)
	st.set_corner_radius_all(10)
	st.shadow_size = 10
	st.shadow_color = Color(0.0, 0.0, 0.0, 0.72)
	st.content_margin_left = 10
	st.content_margin_right = 10
	st.content_margin_top = 4
	st.content_margin_bottom = 4
	p.add_theme_stylebox_override("panel", st)
	var l: Label = Label.new()
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	l.text = (txt + " · 点击跳过") if show_skip_hint else txt
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	l.add_theme_font_size_override("font_size", 11)
	l.modulate = col.lightened(0.28)
	p.add_child(l)
	return p


func _spawn_delta_popup(txt: String, anchor_rect: Rect2, col: Color, icon_name: String = "") -> void:
	if anchor_rect.size.x < 4.0:
		return
	var pill: PanelContainer = PanelContainer.new()
	pill.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var st: StyleBoxFlat = StyleBoxFlat.new()
	st.bg_color = Color(0.05, 0.065, 0.095, 0.95)
	st.border_color = col
	st.set_border_width_all(1)
	st.set_corner_radius_all(10)
	st.shadow_size = 8
	st.shadow_color = Color(0.0, 0.0, 0.0, 0.65)
	st.content_margin_left = 8
	st.content_margin_right = 10
	st.content_margin_top = 3
	st.content_margin_bottom = 3
	pill.add_theme_stylebox_override("panel", st)

	var row: HBoxContainer = HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.add_theme_constant_override("separation", 5)
	pill.add_child(row)

	var ic_tex: Texture2D = TabletopAssets.icon_for_name(icon_name) if icon_name != "" else null
	if ic_tex != null:
		row.add_child(TabletopAssets.make_icon_rect(ic_tex, Vector2(18, 18)))

	var lbl: Label = Label.new()
	lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	lbl.text = txt
	lbl.add_theme_font_size_override("font_size", 13)
	lbl.modulate = col.lightened(0.22)
	row.add_child(lbl)

	add_child(pill)
	_active_ghosts.append(pill)
	var pill_ref: WeakRef = weakref(pill)
	var start_pos: Vector2 = anchor_rect.get_center() - Vector2(36.0, 14.0)
	pill.position = start_pos
	pill.modulate.a = 0.0
	var tw: Tween = pill.create_tween()
	_active_tweens.append(tw)
	tw.set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	tw.tween_property(pill, "modulate:a", 1.0, 0.22)
	tw.tween_property(pill, "position:y", start_pos.y - 38.0, 1.25)
	tw.chain().tween_interval(0.20)
	tw.chain().tween_property(pill, "modulate:a", 0.0, 0.42)
	tw.chain().tween_callback(func() -> void:
		var p: Object = pill_ref.get_ref()
		if is_instance_valid(p) and p is Node:
			_active_ghosts.erase(p)
			(p as Node).queue_free()
	)


func _is_tabletop_place(place: String) -> bool:
	return place in [
		"hand",
		"play_area",
		"play",
		"threat_area",
		"on",
		"location",
		"at",
		"locations",
		"investigator_deck",
		"investigator_discard",
		"encounter_deck",
		"encounter_discard",
		"victory_display",
		"mulligan_aside",
		"opening_weakness",
	]


func _resolve_card_rect(
	card_id: String,
	place: String,
	region_id: String,
	widget_rects: Dictionary,
	zone_anchors: Dictionary
) -> Rect2:
	if widget_rects.has(card_id):
		return widget_rects[card_id] as Rect2
	match place:
		"investigator_deck", "deck", "mulligan_aside", "opening_weakness":
			return zone_anchors.get("player_deck", Rect2()) as Rect2
		"investigator_discard", "discard":
			return zone_anchors.get("player_discard", Rect2()) as Rect2
		"encounter_deck":
			return zone_anchors.get("encounter_deck", Rect2()) as Rect2
		"encounter_discard":
			return zone_anchors.get("encounter_discard", Rect2()) as Rect2
		"hand":
			return zone_anchors.get("hand", Rect2()) as Rect2
		"play_area", "play":
			return zone_anchors.get("play_area", Rect2()) as Rect2
		"threat_area":
			return zone_anchors.get("threat_area", Rect2()) as Rect2
		"set_aside", "victory_display":
			return zone_anchors.get("set_aside", zone_anchors.get("encounter_discard", Rect2())) as Rect2
		"on", "location", "at":
			var loc_key: String = region_id.trim_prefix("on_").trim_prefix("at_")
			if widget_rects.has(loc_key):
				return widget_rects[loc_key] as Rect2
			return zone_anchors.get("board_center", Rect2()) as Rect2
		_:
			return zone_anchors.get("board_center", Rect2()) as Rect2
