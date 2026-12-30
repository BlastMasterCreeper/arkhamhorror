class_name LocationBoard
extends Control

## 第一关《聚集于此》2D 空间地点棋盘（Node-Graph Tabletop Mat）：
## - 按真实宅邸拓扑摆放地点卡，每个地点采用「卡面 + 独立底栏容器」排布，杜绝操作按钮越界重叠；
## - 未交战敌人/场景盟友自动做碰撞避让选位（绝不盖住相邻地点或路径）；
## - 已交战敌人严格只在调查员威胁区展示，地图上绝不重复渲染；
## - 全部地点卡与未交战单位均接入右键菜单与动画坐标注册。

signal card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2)
signal card_unhovered(card_id: String)
signal card_right_clicked(card_id: String, definition_id: String)
signal card_right_clicked_at(card_id: String, definition_id: String, back_face: bool, screen_pos: Vector2)
signal card_clicked(card_id: String, definition_id: String)
signal window_entry_triggered(interaction_id: String, entry_id: String)
signal aside_pile_clicked()

var _art_cache: CardArtCache = null
var _view_state: Dictionary = {}
var _loc_centers: Dictionary = {}
var _connections_to_draw: Array[Dictionary] = []
var _rendered_widgets: Dictionary = {} # card_id -> CardWidget
var _standee_node: Control = null
var _cards_layer: Control
var _aside_btn: Button
var _empty_hint: Label


func _ready() -> void:
	clip_contents = false
	_cards_layer = Control.new()
	_cards_layer.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_cards_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_cards_layer)

	_aside_btn = Button.new()
	_aside_btn.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_aside_btn.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_aside_btn.offset_right = -10
	_aside_btn.offset_top = 8
	_aside_btn.add_theme_font_size_override("font_size", 11)
	_aside_btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = Color(0.08, 0.10, 0.14, 0.88)
	s.border_color = Color(0.42, 0.46, 0.56, 0.90)
	s.set_border_width_all(1)
	s.set_corner_radius_all(8)
	s.content_margin_left = 10
	s.content_margin_right = 10
	s.content_margin_top = 4
	s.content_margin_bottom = 4
	_aside_btn.add_theme_stylebox_override("normal", s)
	var sh: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sh.bg_color = Color(0.14, 0.18, 0.24, 0.94)
	sh.border_color = Color(0.76, 0.66, 0.42)
	_aside_btn.add_theme_stylebox_override("hover", sh)
	_aside_btn.add_theme_stylebox_override("pressed", s)
	_aside_btn.add_theme_color_override("font_color", Color(0.80, 0.84, 0.90))
	_aside_btn.tooltip_text = "点击浏览置于一旁的地点与卡牌"
	_aside_btn.pressed.connect(func() -> void: aside_pile_clicked.emit())
	_aside_btn.visible = false
	_aside_btn.z_index = 20
	add_child(_aside_btn)

	_empty_hint = Label.new()
	_empty_hint.set_anchors_preset(Control.PRESET_CENTER)
	_empty_hint.text = "正在等待剧本布置地点…"
	_empty_hint.add_theme_font_size_override("font_size", 15)
	_empty_hint.modulate = Color(0.84, 0.74, 0.50)
	_empty_hint.visible = false
	add_child(_empty_hint)

	resized.connect(_rebuild_board)


func bind_art_cache(cache: CardArtCache) -> void:
	_art_cache = cache


func get_card_widgets() -> Dictionary:
	return _rendered_widgets


func get_standee_node() -> Control:
	return _standee_node


func get_aside_anchor_rect() -> Rect2:
	if _aside_btn != null and _aside_btn.visible:
		return _aside_btn.get_global_rect()
	return Rect2(get_global_rect().end - Vector2(140, 60), Vector2(120, 32))


func render(view_state: Dictionary) -> void:
	_view_state = view_state
	_rebuild_board()


func _draw() -> void:
	var r: Rect2 = Rect2(Vector2.ZERO, size)
	# Subtle ornate tabletop playmat border & corner brass flourishes
	draw_rect(r.grow(-4.0), Color(0.32, 0.27, 0.18, 0.40), false, 1.5, true)
	draw_rect(r.grow(-9.0), Color(0.24, 0.34, 0.30, 0.25), false, 1.0, true)

	# Draw spatial connection pathways between in-play locations
	for conn: Dictionary in _connections_to_draw:
		var p1: Vector2 = conn["a"] as Vector2
		var p2: Vector2 = conn["b"] as Vector2
		var active_move: bool = bool(conn.get("movable", false))
		var line_col: Color = Color(0.34, 0.90, 0.62, 0.86) if active_move else Color(0.76, 0.64, 0.38, 0.52)
		var width: float = 4.0 if active_move else 2.5
		draw_line(p1, p2, Color(line_col.r, line_col.g, line_col.b, 0.22), width + 6.0, true)
		draw_line(p1, p2, line_col, width, true)
		var mid: Vector2 = (p1 + p2) * 0.5
		draw_circle(mid, 5.0 if active_move else 3.5, line_col, true, -1.0, true)


func _rebuild_board() -> void:
	if _cards_layer == null:
		return
	for ch: Node in _cards_layer.get_children():
		_cards_layer.remove_child(ch)
		ch.queue_free()
	_loc_centers.clear()
	_connections_to_draw.clear()
	_rendered_widgets.clear()
	_standee_node = null

	if _view_state.is_empty():
		queue_redraw()
		return

	var locs_var: Variant = _view_state.get("locations", [])
	var locs: Array = locs_var as Array if locs_var is Array else []
	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	var in_play: Array[Dictionary] = []
	var aside_names: PackedStringArray = PackedStringArray()

	for item_var: Variant in locs:
		if not (item_var is Dictionary):
			continue
		var loc: Dictionary = item_var as Dictionary
		var lid: String = str(loc.get("card_id", ""))
		var cinfo: Dictionary = cards_dict.get(lid, {}) as Dictionary
		var place: String = str(cinfo.get("place", ""))
		if place == "play" or place == "play_area" or place == "locations" or place == "":
			in_play.append(loc)
		elif place == "set_aside" or place == "collection":
			aside_names.append(TabletopCatalog.card_title(str(loc.get("definition_id", "")), lid))

	if aside_names.is_empty():
		_aside_btn.visible = false
	else:
		_aside_btn.visible = true
		_aside_btn.text = "📦 置于一旁（%d）：%s" % [aside_names.size(), " / ".join(aside_names)]

	_empty_hint.visible = in_play.is_empty()
	if in_play.is_empty():
		queue_redraw()
		return

	var board_w: float = maxf(size.x, 580.0)
	var board_h: float = maxf(size.y, 320.0)

	# Determine card size & spatial coordinates for The Gathering topology (reserving footer cleanly!)
	var single_mode: bool = in_play.size() == 1
	var card_size: Vector2 = Vector2(160, 224) if single_mode else Vector2(96, 132)
	var footer_h: float = 30.0 if single_mode else 28.0
	var positions: Dictionary = _compute_layout(in_play, board_w, board_h, card_size, footer_h)

	var inv_loc: String = ""
	var invs: Array = _view_state.get("investigators", []) as Array
	if not invs.is_empty() and invs[0] is Dictionary:
		inv_loc = str((invs[0] as Dictionary).get("location_id", ""))

	var enabled_entries: Dictionary = _enabled_window_entries()
	var active_pi_id: String = _active_player_window_id()

	# Collect engaged enemies & threat_area cards so they NEVER duplicate on the map
	var engaged_or_threat_set: Dictionary = {}
	for eng_var: Variant in _view_state.get("engagements", []) as Array:
		if eng_var is Dictionary:
			engaged_or_threat_set[str((eng_var as Dictionary).get("enemy_id", ""))] = true
	for inv_var: Variant in invs:
		if inv_var is Dictionary:
			for tid_var: Variant in (inv_var as Dictionary).get("threat_card_ids", []) as Array:
				engaged_or_threat_set[str(tid_var)] = true

	# Store centers for connection lines + build occupied rects list for collision-free occupant layout
	var occupied_rects: Array[Rect2] = []
	for loc: Dictionary in in_play:
		var lid: String = str(loc.get("card_id", ""))
		var pos: Vector2 = positions.get(lid, Vector2(board_w * 0.5, board_h * 0.5)) as Vector2
		_loc_centers[lid] = pos + card_size * 0.5
		occupied_rects.append(Rect2(pos - Vector2(8.0, 8.0), Vector2(card_size.x + 16.0, card_size.y + footer_h + 14.0)))

	# Build deduplicated connection lines
	var drawn_pairs: Dictionary = {}
	for loc: Dictionary in in_play:
		var lid: String = str(loc.get("card_id", ""))
		if not _loc_centers.has(lid):
			continue
		var conns: Array = loc.get("connections", []) as Array
		for c_var: Variant in conns:
			var target: String = str(c_var)
			if not _loc_centers.has(target):
				continue
			var pair_key: String = "%s__%s" % [lid, target] if lid < target else "%s__%s" % [target, lid]
			if drawn_pairs.has(pair_key):
				continue
			drawn_pairs[pair_key] = true
			var movable: bool = (
				(lid == inv_loc and enabled_entries.has("basic:move:%s" % target))
				or (target == inv_loc and enabled_entries.has("basic:move:%s" % lid))
			)
			_connections_to_draw.append({
				"a": _loc_centers[lid],
				"b": _loc_centers[target],
				"movable": movable,
			})

	# Spawn Location Slots (CardWidget + Integrated Non-Overlapping Footer Tray)
	for loc: Dictionary in in_play:
		var lid: String = str(loc.get("card_id", ""))
		var def_id: String = str(loc.get("definition_id", ""))
		var revealed: bool = bool(loc.get("revealed", false))
		var clues: int = int(loc.get("clues", 0))
		var doom: int = int(loc.get("doom", 0))
		var pos: Vector2 = positions.get(lid, Vector2(board_w * 0.5 - card_size.x * 0.5, board_h * 0.5 - card_size.y * 0.5)) as Vector2

		var slot_v: VBoxContainer = VBoxContainer.new()
		slot_v.position = pos
		slot_v.add_theme_constant_override("separation", 4)
		slot_v.z_index = 4
		_cards_layer.add_child(slot_v)

		var cw: CardWidget = CardWidget.new()
		cw.hover_scale = 1.04
		slot_v.add_child(cw)
		cw.setup(lid, def_id, _art_cache, card_size, not revealed, true)
		_rendered_widgets[lid] = cw

		var is_here: bool = lid == inv_loc
		var move_eid: String = "basic:move:%s" % lid
		var inv_eid: String = "basic:investigate:%s" % lid
		var can_move: bool = active_pi_id != "" and enabled_entries.has(move_eid)
		var can_inv: bool = active_pi_id != "" and enabled_entries.has(inv_eid)

		if can_move:
			cw.set_visual_flags(true, Color(0.32, 0.92, 0.62), false, false)
		elif is_here:
			cw.set_visual_flags(true, Color(0.95, 0.80, 0.36), false, false)
		else:
			cw.set_visual_flags(false, Color.WHITE, false, false)

		var shroud: int = TabletopCatalog.card_shroud(def_id)
		var here_arr_pre: Array = loc.get("card_ids_here", []) as Array
		var has_fog: bool = false
		for pre_var: Variant in here_arr_pre:
			var pre_info: Dictionary = cards_dict.get(str(pre_var), {}) as Dictionary
			if str(pre_info.get("definition_id", "")) == "01168":
				has_fog = true
				break
		var eff_shroud: int = shroud + (2 if has_fog else 0)
		var tl_txt: String = ""
		if revealed and shroud >= 0:
			tl_txt = ("隐藏 %d (+2雾)" % eff_shroud) if has_fog else ("隐藏 %d" % shroud)
		elif not revealed:
			tl_txt = "未揭示"
		cw.set_corner_badges(
			tl_txt,
			Color(0.38, 0.24, 0.52, 0.96) if has_fog else Color(0.16, 0.19, 0.26, 0.94),
			"",
			Color.TRANSPARENT
		)

		# Display ALL physical tokens on this Location directly on the card face (clues, doom, resources, etc.)
		var loc_cinfo: Dictionary = cards_dict.get(lid, {}) as Dictionary
		var loc_tokens: Dictionary = (loc_cinfo.get("tokens", {}) as Dictionary).duplicate()
		if clues > 0:
			loc_tokens["clue"] = clues
		if doom > 0:
			loc_tokens["doom"] = doom
		cw.set_physical_tokens(loc_tokens)

		# Integrated footer action pills (never hang outside or collide!)
		var act_pills: Array[Dictionary] = []
		if can_inv:
			act_pills.append({
				"entry_id": inv_eid,
				"icon": "intellect",
				"label": "调查",
				"bg": Color(0.38, 0.17, 0.42, 0.96),
			})
		if can_move:
			act_pills.append({
				"entry_id": move_eid,
				"label": "→ 移动",
				"bg": Color(0.14, 0.50, 0.34, 0.96),
			})
		if is_here and def_id == "01115" and active_pi_id != "":
			for eid_key: Variant in enabled_entries.keys():
				var ek: String = str(eid_key)
				if ek.contains("01115:action:1"):
					act_pills.append({"entry_id": ek, "label": "💬 谈判", "bg": Color(0.62, 0.46, 0.16, 0.96)})
				elif ek.contains("01115:action:0"):
					act_pills.append({"entry_id": ek, "label": "🚪 撤退", "bg": Color(0.48, 0.24, 0.24, 0.96)})

		if not act_pills.is_empty():
			var footer_row: HBoxContainer = HBoxContainer.new()
			footer_row.alignment = BoxContainer.ALIGNMENT_CENTER
			footer_row.add_theme_constant_override("separation", 4)
			slot_v.add_child(footer_row)
			for act: Dictionary in act_pills:
				var pill: Control = CardWidget.make_action_pill_control(act, func(eid: String) -> void:
					if active_pi_id != "":
						window_entry_triggered.emit(active_pi_id, eid)
				)
				footer_row.add_child(pill)

		cw.card_hovered.connect(func(cid: String, did: String, bf: bool, rect: Rect2) -> void:
			card_hovered.emit(cid, did, bf, rect)
		)
		cw.card_unhovered.connect(func(cid: String) -> void: card_unhovered.emit(cid))
		cw.card_right_clicked.connect(func(cid: String, did: String) -> void: card_right_clicked.emit(cid, did))
		cw.card_right_clicked_at.connect(func(cid: String, did: String, bf: bool, sp: Vector2) -> void:
			card_right_clicked_at.emit(cid, did, bf, sp)
		)
		cw.card_clicked.connect(func(cid: String, did: String) -> void:
			if can_move and active_pi_id != "":
				window_entry_triggered.emit(active_pi_id, move_eid)
			elif can_inv and active_pi_id != "":
				window_entry_triggered.emit(active_pi_id, inv_eid)
			else:
				card_clicked.emit(cid, did)
		)

		# Investigator Standee Token on current location
		if is_here:
			var standee: PanelContainer = _make_investigator_standee()
			standee.position = Vector2(pos.x - 14.0, pos.y + card_size.y * 0.34)
			standee.z_index = 14
			_cards_layer.add_child(standee)
			_standee_node = standee

		# Render non-investigator, non-engaged cards physically at this location (unengaged Enemies, Lita, Fog)
		var here_arr: Array = loc.get("card_ids_here", []) as Array
		for occ_var: Variant in here_arr:
			var oid: String = str(occ_var)
			if engaged_or_threat_set.has(oid):
				continue
			var oinfo: Dictionary = cards_dict.get(oid, {}) as Dictionary
			var otype: String = str(oinfo.get("card_type", ""))
			if otype == "investigator":
				continue
			var odef: String = str(oinfo.get("definition_id", ""))
			var mini_size: Vector2 = Vector2(78, 108)
			var slot_size: Vector2 = Vector2(mini_size.x, mini_size.y + 26.0)
			var mini_pos: Vector2 = _find_free_occupant_pos(pos, card_size, slot_size, board_w, board_h, occupied_rects)
			occupied_rects.append(Rect2(mini_pos - Vector2(4.0, 4.0), slot_size + Vector2(8.0, 8.0)))

			var occ_v: VBoxContainer = VBoxContainer.new()
			occ_v.position = mini_pos
			occ_v.add_theme_constant_override("separation", 3)
			occ_v.z_index = 10
			_cards_layer.add_child(occ_v)

			var ow: CardWidget = CardWidget.new()
			ow.hover_scale = 1.07
			occ_v.add_child(ow)
			ow.setup(oid, odef, _art_cache, mini_size, false, true)
			_rendered_widgets[oid] = ow

			var is_enemy: bool = otype == "enemy"
			var otoks: Dictionary = oinfo.get("tokens", {}) as Dictionary
			var odmg: int = int(otoks.get("damage", 0))
			var oexh: bool = bool(oinfo.get("exhausted", false))
			ow.set_visual_flags(is_enemy, Color(0.95, 0.34, 0.30), false, oexh)

			var e_acts: Array[Dictionary] = []
			if is_enemy:
				var max_hp: int = TabletopCatalog.card_health(odef)
				var rem_hp: int = maxi(0, max_hp - odmg)
				ow.set_corner_badges(
					"",
					Color(0.42, 0.12, 0.14, 0.96),
					("[health] %d/%d" % [rem_hp, max_hp]) if max_hp > 0 else "",
					Color(0.48, 0.14, 0.16, 0.96),
					"skull"
				)
				ow.set_physical_tokens(otoks)
				var fight_eid: String = "basic:fight:%s" % oid
				var eng_eid: String = "basic:engage:%s" % oid
				if active_pi_id != "" and enabled_entries.has(fight_eid):
					e_acts.append({"entry_id": fight_eid, "icon": "combat", "label": "攻", "bg": Color(0.56, 0.18, 0.14, 0.96)})
				if active_pi_id != "" and enabled_entries.has(eng_eid):
					e_acts.append({"entry_id": eng_eid, "label": "交战", "bg": Color(0.48, 0.36, 0.16, 0.96)})
			elif otype == "treachery":
				ow.set_corner_badges("⚠", Color(0.42, 0.20, 0.54, 0.96), "", Color.TRANSPARENT)
				ow.set_physical_tokens(otoks)
			else:
				ow.set_physical_tokens(otoks)

			if not e_acts.is_empty():
				var e_row: HBoxContainer = HBoxContainer.new()
				e_row.alignment = BoxContainer.ALIGNMENT_CENTER
				e_row.add_theme_constant_override("separation", 3)
				occ_v.add_child(e_row)
				for act: Dictionary in e_acts:
					var pill: Control = CardWidget.make_action_pill_control(act, func(eid: String) -> void:
						if active_pi_id != "":
							window_entry_triggered.emit(active_pi_id, eid)
					)
					e_row.add_child(pill)

			ow.card_hovered.connect(func(cid: String, did: String, bf: bool, rect: Rect2) -> void:
				card_hovered.emit(cid, did, bf, rect)
			)
			ow.card_unhovered.connect(func(cid: String) -> void: card_unhovered.emit(cid))
			ow.card_right_clicked.connect(func(cid: String, did: String) -> void: card_right_clicked.emit(cid, did))
			ow.card_right_clicked_at.connect(func(cid: String, did: String, bf: bool, sp: Vector2) -> void:
				card_right_clicked_at.emit(cid, did, bf, sp)
			)
			ow.card_clicked.connect(func(cid: String, did: String) -> void:
				if is_enemy and active_pi_id != "" and enabled_entries.has("basic:fight:%s" % oid):
					window_entry_triggered.emit(active_pi_id, "basic:fight:%s" % oid)
				else:
					card_clicked.emit(cid, did)
			)

	queue_redraw()


func _find_free_occupant_pos(
	loc_pos: Vector2,
	loc_size: Vector2,
	slot_size: Vector2,
	board_w: float,
	board_h: float,
	occupied: Array[Rect2]
) -> Vector2:
	var candidates: Array[Vector2] = [
		Vector2(loc_pos.x + (loc_size.x - slot_size.x) * 0.5, loc_pos.y - slot_size.y - 6.0),
		Vector2(loc_pos.x + loc_size.x + 14.0, loc_pos.y - 22.0),
		Vector2(loc_pos.x + loc_size.x + 14.0, loc_pos.y + 8.0),
		Vector2(loc_pos.x - slot_size.x - 14.0, loc_pos.y + 8.0),
		Vector2(loc_pos.x + loc_size.x + 14.0, loc_pos.y + loc_size.y - slot_size.y + 12.0),
		Vector2(loc_pos.x - slot_size.x - 14.0, loc_pos.y + loc_size.y - slot_size.y + 12.0),
		Vector2(loc_pos.x + loc_size.x + 100.0, loc_pos.y + 8.0),
		Vector2(loc_pos.x - slot_size.x * 2.0 - 20.0, loc_pos.y + 8.0),
	]
	var best_pos: Vector2 = candidates[0]
	var best_penalty: float = INF
	var bounds: Rect2 = Rect2(Vector2(10.0, 12.0), Vector2(maxf(120.0, board_w - 20.0), maxf(140.0, board_h - 22.0)))

	for raw_p: Vector2 in candidates:
		var clamped: Vector2 = Vector2(
			clampf(raw_p.x, bounds.position.x, maxf(bounds.position.x, bounds.end.x - slot_size.x)),
			clampf(raw_p.y, bounds.position.y, maxf(bounds.position.y, bounds.end.y - slot_size.y))
		)
		var cand_rect: Rect2 = Rect2(clamped, slot_size)
		var penalty: float = raw_p.distance_to(clamped) * 14.0
		for occ: Rect2 in occupied:
			if cand_rect.intersects(occ):
				var inter: Rect2 = cand_rect.intersection(occ)
				penalty += inter.size.x * inter.size.y * 2.0
		# Prefer NOT covering any location connection pathway midpoint!
		for conn: Dictionary in _connections_to_draw:
			var mid: Vector2 = ((conn["a"] as Vector2) + (conn["b"] as Vector2)) * 0.5
			if cand_rect.grow(8.0).has_point(mid):
				penalty += 2400.0
		if penalty < 0.01:
			return clamped
		if penalty < best_penalty:
			best_penalty = penalty
			best_pos = clamped
	return best_pos


func _compute_layout(in_play: Array[Dictionary], w: float, h: float, card_size: Vector2, footer_h: float) -> Dictionary:
	var out: Dictionary = {}
	var slot_h: float = card_size.y + footer_h
	if in_play.size() == 1:
		var lid: String = str(in_play[0].get("card_id", ""))
		out[lid] = Vector2((w - card_size.x) * 0.5, maxf(24.0, (h - slot_h) * 0.5))
		return out

	var has_hallway: bool = false
	for loc: Dictionary in in_play:
		if str(loc.get("card_id", "")) == "loc_hallway":
			has_hallway = true
			break

	if has_hallway:
		var cx: float = w * 0.50
		var cy: float = h * 0.50
		var dx: float = minf(290.0, w * 0.27)
		var max_dy: float = maxf(slot_h * 0.5 + 8.0, (h - slot_h - 18.0) * 0.5)
		var dy: float = minf(114.0, max_dy)
		var slot_map: Dictionary = {
			"loc_hallway": Vector2(cx, cy),
			"loc_attic": Vector2(cx - dx, cy - dy),
			"loc_cellar": Vector2(cx - dx, cy + dy),
			"loc_parlor": Vector2(cx + dx, cy),
			"loc_study": Vector2(cx, cy - dy),
		}
		var fallback_i: int = 0
		for loc: Dictionary in in_play:
			var lid: String = str(loc.get("card_id", ""))
			var center: Vector2 = slot_map.get(lid, Vector2(120.0 + float(fallback_i) * 160.0, cy)) as Vector2
			if not slot_map.has(lid):
				fallback_i += 1
			var top_left: Vector2 = Vector2(center.x - card_size.x * 0.5, center.y - slot_h * 0.5)
			top_left.x = clampf(top_left.x, 20.0, maxf(20.0, w - card_size.x - 20.0))
			top_left.y = clampf(top_left.y, 10.0, maxf(10.0, h - slot_h - 8.0))
			out[lid] = top_left
		return out

	var count: int = in_play.size()
	var spacing: float = minf(card_size.x + 42.0, (w - 60.0) / maxf(1.0, float(count)))
	var total_w: float = spacing * float(count - 1) + card_size.x
	var start_x: float = (w - total_w) * 0.5
	var y: float = maxf(24.0, (h - slot_h) * 0.5)
	for i: int in range(count):
		var lid: String = str(in_play[i].get("card_id", ""))
		out[lid] = Vector2(start_x + float(i) * spacing, y)
	return out


func _make_investigator_standee() -> PanelContainer:
	var p: PanelContainer = PanelContainer.new()
	p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = Color(0.14, 0.28, 0.46, 0.96)
	s.border_color = Color(0.96, 0.82, 0.36)
	s.set_border_width_all(2)
	s.set_corner_radius_all(18)
	s.shadow_size = 8
	s.shadow_color = Color(0.0, 0.0, 0.0, 0.65)
	s.content_margin_left = 8
	s.content_margin_right = 8
	s.content_margin_top = 4
	s.content_margin_bottom = 4
	p.add_theme_stylebox_override("panel", s)

	var row: HBoxContainer = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.add_theme_constant_override("separation", 4)
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p.add_child(row)

	var cls_tex: Texture2D = TabletopAssets.class_icon("guardian")
	if cls_tex != null:
		row.add_child(TabletopAssets.make_icon_rect(cls_tex, Vector2(20, 20)))
	else:
		row.add_child(ArkhamIcons.make_icon_label("guardian", 14, Color(0.98, 0.90, 0.56)))

	var lbl: Label = Label.new()
	lbl.text = "罗兰"
	lbl.add_theme_font_size_override("font_size", 12)
	lbl.modulate = Color(0.98, 0.92, 0.68)
	lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(lbl)
	return p


func _active_player_window_id() -> String:
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if not (pend_var is Dictionary):
		return ""
	var pend: Dictionary = pend_var as Dictionary
	var payload_var: Variant = pend.get("payload", {})
	if payload_var is Dictionary and str((payload_var as Dictionary).get("kind", "")) == "player_window":
		return str(pend.get("interaction_id", ""))
	return ""


func _enabled_window_entries() -> Dictionary:
	var out: Dictionary = {}
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if not (pend_var is Dictionary):
		return out
	var payload_var: Variant = (pend_var as Dictionary).get("payload", {})
	if not (payload_var is Dictionary):
		return out
	var payload: Dictionary = payload_var as Dictionary
	if str(payload.get("kind", "")) != "player_window":
		return out
	var entries: Array = payload.get("entries", []) as Array
	for item_var: Variant in entries:
		if item_var is Dictionary:
			var e: Dictionary = item_var as Dictionary
			if bool(e.get("enabled", false)):
				out[str(e.get("entry_id", ""))] = e
	return out
