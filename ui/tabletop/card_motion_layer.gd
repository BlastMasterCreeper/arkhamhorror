class_name CardMotionLayer
extends Control

## 原语级卡牌移动与标记变化动画层（纯视觉叠加，MOUSE_FILTER_IGNORE 绝不阻塞点击）：
## 每次 ViewStateDto 刷新前后捕获实体坐标与区域快照，自动检测：
## - 抽牌（玩家牌堆 → 手牌，5 张起手牌自动交错发牌）
## - 调度洗回（手牌 → 玩家牌堆）
## - 打出卡牌（手牌 → 场上支援 / 弃牌堆）
## - 遭遇牌生成与结算（遭遇牌堆 → 地点 / 威胁区 / 遭遇弃牌堆）
## - 交战与躲避（地点 ↔ 威胁区）
## - 猎手敌人移动与调查员移动（地点 A → 地点 B）
## - 击败离场（场上 → 遭遇弃牌堆 / 胜利区）
## - 线索 / 资源 / 伤害 / 恐惧 / 毁灭 增减飘字反馈

var _art_cache: CardArtCache = null
var _prev_cards: Dictionary = {} # card_id -> {region_id, place, def_id, card_type, rect, tokens}
var _prev_inv_loc: String = ""
var _prev_inv_loc_rect: Rect2 = Rect2()
var _prev_inv_stats: Dictionary = {}
var _prev_agenda_doom: int = -1
var _prev_loc_clues: Dictionary = {}
var _has_snapshot: bool = false
var _active_ghosts: Array[Node] = []
var _active_tweens: Array[Tween] = []


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	z_index = 185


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
	_clear_ghosts()


func _clear_ghosts() -> void:
	for tw: Tween in _active_tweens:
		if tw != null and tw.is_valid():
			tw.kill()
	_active_tweens.clear()
	for n: Node in _active_ghosts:
		if is_instance_valid(n):
			n.queue_free()
	_active_ghosts.clear()


## 在 _refresh_view() 重建 UI 前调用，记录所有卡牌与调查员的当前屏幕位置与状态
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


## 在新 ViewState 渲染完成并完成一帧布局后调用，自动播放卡牌飞行与标记变化动画
func animate_after_refresh(
	new_view: Dictionary,
	new_widgets: Dictionary,
	new_zone_anchors: Dictionary,
	standee_node: Control = null
) -> void:
	if not _has_snapshot or new_view.is_empty():
		return

	var new_rects: Dictionary = {}
	for cid_var: Variant in new_widgets.keys():
		var w: Variant = new_widgets[cid_var]
		if w is Control and is_instance_valid(w):
			new_rects[str(cid_var)] = (w as Control).get_global_rect()

	var cards_dict: Dictionary = new_view.get("cards", {}) as Dictionary
	var moves: Array[Dictionary] = []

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

		# Investigator movement is animated via the dedicated Investigator Standee glide!
		if ctype == "investigator":
			continue

		if old_rid == new_rid and old_place == new_place:
			continue

		# Ignore purely off-board reshuffles/setup where neither end is visible on tabletop
		if not _is_tabletop_place(old_place) and not _is_tabletop_place(new_place):
			continue

		var from_rect: Rect2 = old_c.get("rect", Rect2()) as Rect2
		var to_rect: Rect2 = _resolve_card_rect(cid, new_place, new_rid, new_rects, new_zone_anchors)
		if from_rect.size.x < 4.0 or to_rect.size.x < 4.0:
			continue
		if from_rect.get_center().distance_to(to_rect.get_center()) < 14.0:
			continue

		moves.append({
			"card_id": cid,
			"definition_id": str(new_c.get("definition_id", old_c.get("definition_id", ""))),
			"card_type": ctype,
			"old_place": old_place,
			"new_place": new_place,
			"from_rect": from_rect,
			"to_rect": to_rect,
			"dest_widget": new_widgets.get(cid, null),
		})

	# Cap excessive bulk moves (e.g., scenario teardown) while keeping opening 5-card deal silky!
	if moves.size() <= 10:
		for i: int in range(moves.size()):
			var mv: Dictionary = moves[i]
			var delay: float = float(i) * 0.048
			_spawn_card_flight(mv, delay)

	# Animate Investigator Standee glide on location move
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
				var stw: Tween = create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
				stw.tween_property(standee_node, "position", target_pos, 0.34)
				stw.tween_property(standee_node, "scale", Vector2(1.18, 1.18), 0.14)
				stw.chain().tween_property(standee_node, "scale", Vector2.ONE, 0.16)

		# Token Delta Floating Popups for Investigator stats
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
			_spawn_delta_popup("-%d HP" % (new_dmg - old_dmg), new_rects[cid] as Rect2, Color(0.98, 0.44, 0.34), "damage")


func _spawn_card_flight(mv: Dictionary, delay: float) -> void:
	var cid: String = str(mv["card_id"])
	var def_id: String = str(mv["definition_id"])
	var ctype: String = str(mv["card_type"])
	var old_place: String = str(mv["old_place"])
	var new_place: String = str(mv["new_place"])
	var from_rect: Rect2 = mv["from_rect"] as Rect2
	var to_rect: Rect2 = mv["to_rect"] as Rect2
	var dest_w: Variant = mv["dest_widget"]

	var from_size: Vector2 = Vector2(
		clampf(from_rect.size.x, 62.0, 148.0),
		clampf(from_rect.size.y, 84.0, 204.0)
	)
	var to_size: Vector2 = Vector2(
		clampf(to_rect.size.x, 62.0, 148.0),
		clampf(to_rect.size.y, 84.0, 204.0)
	)
	var show_back: bool = (old_place == "investigator_deck" and new_place == "investigator_deck")
	var ghost: CardWidget = CardWidget.new()
	ghost.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ghost.hover_scale = 1.0
	ghost.hover_lift_px = 0.0
	add_child(ghost)
	ghost.setup(cid, def_id, _art_cache, to_size, show_back, false)
	ghost.mouse_filter = Control.MOUSE_FILTER_IGNORE

	# Accent trail glow based on move semantics
	var glow_col: Color = Color(0.42, 0.86, 0.96)
	if ctype == "enemy" or old_place == "encounter_deck" or new_place == "threat_area":
		glow_col = Color(0.96, 0.36, 0.32)
	elif new_place == "play_area" or new_place == "play":
		glow_col = Color(0.98, 0.82, 0.34)
	elif new_place.ends_with("discard"):
		glow_col = Color(0.64, 0.68, 0.78)
	ghost.set_visual_flags(true, glow_col, false, false)

	var start_center: Vector2 = from_rect.get_center()
	var end_center: Vector2 = to_rect.get_center()
	var start_scale: Vector2 = Vector2(
		clampf(from_size.x / maxf(1.0, to_size.x), 0.50, 1.25),
		clampf(from_size.y / maxf(1.0, to_size.y), 0.50, 1.25)
	)
	var arc_lift: float = clampf(start_center.distance_to(end_center) * 0.16, 22.0, 88.0)
	var mid_center: Vector2 = (start_center + end_center) * 0.5 - Vector2(0.0, arc_lift)
	var tilt_deg: float = clampf((end_center.x - start_center.x) * 0.015, -10.0, 10.0)

	ghost.pivot_offset = to_size * 0.5
	ghost.position = start_center - to_size * 0.5
	ghost.scale = start_scale
	ghost.modulate.a = 0.0 if delay > 0.0 else 0.96
	_active_ghosts.append(ghost)

	# Hide real destination widget until ghost lands (use WeakRef so rapid refreshes never trigger freed lambda captures!)
	var dest_ref: WeakRef = null
	if dest_w is Control and is_instance_valid(dest_w):
		(dest_w as Control).modulate.a = 0.0
		dest_ref = weakref(dest_w)
	var ghost_ref: WeakRef = weakref(ghost)

	var duration: float = 0.32
	var fade_out_at_end: bool = new_place in ["investigator_deck", "investigator_discard", "encounter_discard", "victory_display", "set_aside"]
	var tw: Tween = ghost.create_tween()
	_active_tweens.append(tw)
	if delay > 0.0:
		tw.tween_interval(delay)
		tw.tween_callback(func() -> void:
			var g: Object = ghost_ref.get_ref()
			if g is Control and is_instance_valid(g):
				(g as Control).modulate.a = 0.96
		)
	tw.tween_method(func(t: float) -> void:
		var g: Object = ghost_ref.get_ref()
		if not (g is Control) or not is_instance_valid(g):
			return
		var gc: Control = g as Control
		var ease_t: float = 1.0 - pow(1.0 - t, 3.0)
		var inv_t: float = 1.0 - ease_t
		var pos_c: Vector2 = inv_t * inv_t * start_center + 2.0 * inv_t * ease_t * mid_center + ease_t * ease_t * end_center
		gc.position = pos_c - to_size * 0.5
		var s_end: Vector2 = Vector2(0.62, 0.62) if fade_out_at_end else Vector2.ONE
		gc.scale = start_scale.lerp(s_end, ease_t)
		gc.rotation_degrees = sin(ease_t * PI) * tilt_deg
		if fade_out_at_end and ease_t > 0.65:
			gc.modulate.a = clampf(1.0 - (ease_t - 0.65) / 0.35, 0.0, 1.0)
	, 0.0, 1.0, duration)
	tw.tween_callback(func() -> void:
		if dest_ref != null:
			var d: Object = dest_ref.get_ref()
			if d is Control and is_instance_valid(d):
				var ctrl: Control = d as Control
				ctrl.modulate.a = 1.0
				ctrl.pivot_offset = ctrl.size * 0.5
				var pop: Tween = ctrl.create_tween().set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
				ctrl.scale = Vector2(1.08, 1.08)
				pop.tween_property(ctrl, "scale", Vector2.ONE, 0.14)
		var g: Object = ghost_ref.get_ref()
		if g is Node and is_instance_valid(g):
			_active_ghosts.erase(g)
			(g as Node).queue_free()
	)


func _spawn_delta_popup(txt: String, anchor_rect: Rect2, col: Color, icon_name: String = "") -> void:
	if anchor_rect.size.x < 4.0:
		return
	var pill: PanelContainer = PanelContainer.new()
	pill.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var st: StyleBoxFlat = StyleBoxFlat.new()
	st.bg_color = Color(0.05, 0.065, 0.095, 0.94)
	st.border_color = col
	st.set_border_width_all(1)
	st.set_corner_radius_all(10)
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
	var start_pos: Vector2 = anchor_rect.get_center() - Vector2(36.0, 12.0)
	pill.position = start_pos
	pill.modulate.a = 0.0
	var tw: Tween = pill.create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	_active_tweens.append(tw)
	tw.tween_property(pill, "modulate:a", 1.0, 0.12)
	tw.tween_property(pill, "position:y", start_pos.y - 26.0, 0.72)
	tw.chain().tween_property(pill, "modulate:a", 0.0, 0.22)
	tw.chain().tween_callback(func() -> void:
		var p: Object = pill_ref.get_ref()
		if p is Node and is_instance_valid(p):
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
			# Try extracting host location id from region_id (e.g. `on_loc_study` -> `loc_study`)
			var loc_key: String = region_id.trim_prefix("on_").trim_prefix("at_")
			if widget_rects.has(loc_key):
				return widget_rects[loc_key] as Rect2
			return zone_anchors.get("board_center", Rect2()) as Rect2
		_:
			return zone_anchors.get("board_center", Rect2()) as Rect2
