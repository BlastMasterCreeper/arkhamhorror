class_name LocationBoard
extends Control

## 第一关《聚集于此》2D 空间地点棋盘（Node-Graph Tabletop Mat）：
## 自动按《聚集于此》真实宅邸拓扑摆放地点卡（单书房居中 / 走廊枢纽 + 阁楼/地窖/客厅星形展开），
## 使用 _draw() 绘制黄铜/翡翠相连路径，并在地点上直绘调查员立牌、未交战敌人、快捷调查/移动按钮。

signal card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2)
signal card_unhovered(card_id: String)
signal card_right_clicked(card_id: String, definition_id: String)
signal card_clicked(card_id: String, definition_id: String)
signal window_entry_triggered(interaction_id: String, entry_id: String)

var _art_cache: CardArtCache = null
var _view_state: Dictionary = {}
var _loc_centers: Dictionary = {}
var _connections_to_draw: Array[Dictionary] = []
var _cards_layer: Control
var _aside_pill: PanelContainer
var _aside_lbl: Label
var _empty_hint: Label


func _ready() -> void:
	clip_contents = false
	_cards_layer = Control.new()
	_cards_layer.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_cards_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_cards_layer)

	_aside_pill = PanelContainer.new()
	_aside_pill.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_aside_pill.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_aside_pill.offset_right = -10
	_aside_pill.offset_top = 8
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = Color(0.08, 0.10, 0.13, 0.84)
	s.border_color = Color(0.34, 0.38, 0.46)
	s.set_border_width_all(1)
	s.set_corner_radius_all(8)
	s.content_margin_left = 10
	s.content_margin_right = 10
	s.content_margin_top = 4
	s.content_margin_bottom = 4
	_aside_pill.add_theme_stylebox_override("panel", s)
	_aside_pill.visible = false
	add_child(_aside_pill)

	_aside_lbl = Label.new()
	_aside_lbl.add_theme_font_size_override("font_size", 11)
	_aside_lbl.modulate = Color(0.72, 0.76, 0.84)
	_aside_pill.add_child(_aside_lbl)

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


func render(view_state: Dictionary) -> void:
	_view_state = view_state
	_rebuild_board()


func _draw() -> void:
	var r: Rect2 = Rect2(Vector2.ZERO, size)
	# Subtle ornate tabletop playmat border & corner brass flourishes
	draw_rect(r.grow(-4.0), Color(0.28, 0.24, 0.16, 0.35), false, 1.5)
	draw_rect(r.grow(-9.0), Color(0.24, 0.32, 0.28, 0.25), false, 1.0)

	# Draw spatial connection pathways between in-play locations
	for conn: Dictionary in _connections_to_draw:
		var p1: Vector2 = conn["a"] as Vector2
		var p2: Vector2 = conn["b"] as Vector2
		var active_move: bool = bool(conn.get("movable", false))
		var line_col: Color = Color(0.36, 0.88, 0.62, 0.82) if active_move else Color(0.76, 0.64, 0.38, 0.52)
		var width: float = 4.0 if active_move else 2.5
		# Outer soft glow
		draw_line(p1, p2, Color(line_col.r, line_col.g, line_col.b, 0.22), width + 6.0, true)
		draw_line(p1, p2, line_col, width, true)
		var mid: Vector2 = (p1 + p2) * 0.5
		draw_circle(mid, 5.0 if active_move else 3.5, line_col)


func _rebuild_board() -> void:
	if _cards_layer == null:
		return
	for ch: Node in _cards_layer.get_children():
		_cards_layer.remove_child(ch)
		ch.queue_free()
	_loc_centers.clear()
	_connections_to_draw.clear()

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
		_aside_pill.visible = false
	else:
		_aside_pill.visible = true
		_aside_lbl.text = "置于一旁（%d）：%s" % [aside_names.size(), " / ".join(aside_names)]

	_empty_hint.visible = in_play.is_empty()
	if in_play.is_empty():
		queue_redraw()
		return

	var board_w: float = maxf(size.x, 560.0)
	var board_h: float = maxf(size.y, 320.0)

	# Determine card size & spatial coordinates for The Gathering topology
	var single_mode: bool = in_play.size() == 1
	var card_size: Vector2 = Vector2(174, 244) if single_mode else Vector2(126, 176)
	var positions: Dictionary = _compute_layout(in_play, board_w, board_h, card_size)

	# Identify investigator's current location + active playable window actions
	var inv_loc: String = ""
	var invs: Array = _view_state.get("investigators", []) as Array
	if not invs.is_empty() and invs[0] is Dictionary:
		inv_loc = str((invs[0] as Dictionary).get("location_id", ""))

	var enabled_entries: Dictionary = _enabled_window_entries()
	var active_pi_id: String = _active_player_window_id()

	# Collect engaged enemies so they are shown cleanly in Threat Area without duplicating on map
	var engaged_enemy_set: Dictionary = {}
	for eng_var: Variant in _view_state.get("engagements", []) as Array:
		if eng_var is Dictionary:
			engaged_enemy_set[str((eng_var as Dictionary).get("enemy_id", ""))] = true

	# Store centers for path drawing
	for loc: Dictionary in in_play:
		var lid: String = str(loc.get("card_id", ""))
		var pos: Vector2 = positions.get(lid, Vector2(board_w * 0.5, board_h * 0.5)) as Vector2
		_loc_centers[lid] = pos + card_size * 0.5

	# Build connection lines (deduplicated undirected pairs)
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

	# Spawn Location CardWidgets + Investigator Standee + Unengaged Occupants
	for loc: Dictionary in in_play:
		var lid: String = str(loc.get("card_id", ""))
		var def_id: String = str(loc.get("definition_id", ""))
		var revealed: bool = bool(loc.get("revealed", false))
		var clues: int = int(loc.get("clues", 0))
		var doom: int = int(loc.get("doom", 0))
		var pos: Vector2 = positions.get(lid, Vector2(board_w * 0.5 - card_size.x * 0.5, board_h * 0.5 - card_size.y * 0.5)) as Vector2

		var cw: CardWidget = CardWidget.new()
		cw.position = pos
		cw.hover_scale = 1.05
		_cards_layer.add_child(cw)
		# Revealed = Face A (01111.png with shroud/clues); Unrevealed = Face B (01111b.png keyhole)
		cw.setup(lid, def_id, _art_cache, card_size, not revealed, true)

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
		var tr_txt: String = ("[compass] %d" % clues) if clues > 0 else ""
		cw.set_corner_badges(
			tl_txt,
			Color(0.38, 0.24, 0.52, 0.96) if has_fog else Color(0.16, 0.19, 0.26, 0.94),
			tr_txt,
			Color(0.12, 0.44, 0.54, 0.96)
		)

		var tok_badges: Array[Dictionary] = []
		if doom > 0:
			tok_badges.append({
				"text": "[mythos] 毁灭 %d" % doom,
				"bg": Color(0.46, 0.14, 0.24, 0.95),
				"border": Color(0.92, 0.42, 0.56),
			})
		cw.set_bottom_tokens(tok_badges)

		# Direct board action buttons right under the Location card
		var act_pills: Array[Dictionary] = []
		if can_inv:
			act_pills.append({
				"entry_id": inv_eid,
				"icon": "intellect",
				"label": "调查",
				"bg": Color(0.38, 0.17, 0.40, 0.96),
			})
		if can_move:
			act_pills.append({
				"entry_id": move_eid,
				"label": "→ 移动至此",
				"bg": Color(0.16, 0.52, 0.36, 0.96),
			})
		# Parlor special actions (Parley Lita / Resign)
		if is_here and def_id == "01115" and active_pi_id != "":
			for eid_key: Variant in enabled_entries.keys():
				var ek: String = str(eid_key)
				if ek.contains("01115:action:1"):
					act_pills.append({"entry_id": ek, "label": "💬 与丽塔谈判", "bg": Color(0.62, 0.46, 0.16, 0.96)})
				elif ek.contains("01115:action:0"):
					act_pills.append({"entry_id": ek, "label": "🚪 撤退", "bg": Color(0.48, 0.26, 0.26, 0.96)})
		cw.set_action_pills(act_pills)

		cw.card_hovered.connect(func(cid: String, did: String, bf: bool, rect: Rect2) -> void:
			card_hovered.emit(cid, did, bf, rect)
		)
		cw.card_unhovered.connect(func(cid: String) -> void: card_unhovered.emit(cid))
		cw.card_right_clicked.connect(func(cid: String, did: String) -> void: card_right_clicked.emit(cid, did))
		cw.action_badge_pressed.connect(func(eid: String) -> void:
			if active_pi_id != "":
				window_entry_triggered.emit(active_pi_id, eid)
		)
		cw.card_clicked.connect(func(cid: String, did: String) -> void:
			if can_move and active_pi_id != "":
				window_entry_triggered.emit(active_pi_id, move_eid)
			else:
				card_clicked.emit(cid, did)
		)

		# Investigator Standee Token on current location
		if is_here:
			var standee: PanelContainer = _make_investigator_standee()
			standee.position = Vector2(pos.x - 16.0, pos.y + card_size.y * 0.36)
			standee.z_index = 12
			_cards_layer.add_child(standee)

		# Render non-investigator, non-engaged cards physically at this location (unengaged Enemies, Lita, etc.)
		var here_arr: Array = loc.get("card_ids_here", []) as Array
		var occ_idx: int = 0
		for occ_var: Variant in here_arr:
			var oid: String = str(occ_var)
			if engaged_enemy_set.has(oid):
				continue
			var oinfo: Dictionary = cards_dict.get(oid, {}) as Dictionary
			var otype: String = str(oinfo.get("card_type", ""))
			if otype == "investigator":
				continue
			var odef: String = str(oinfo.get("definition_id", ""))
			var mini_size: Vector2 = Vector2(82, 114)
			var mini_pos: Vector2 = Vector2(pos.x + card_size.x + 12.0 + float(occ_idx) * 88.0, pos.y + 18.0)
			if mini_pos.x + mini_size.x > board_w - 12.0:
				mini_pos = Vector2(pos.x - mini_size.x - 12.0, pos.y + 18.0 + float(occ_idx) * 26.0)
			var ow: CardWidget = CardWidget.new()
			ow.position = mini_pos
			ow.hover_scale = 1.08
			ow.z_index = 10 + occ_idx
			_cards_layer.add_child(ow)
			ow.setup(oid, odef, _art_cache, mini_size, false, true)
			var is_enemy: bool = otype == "enemy"
			var otoks: Dictionary = oinfo.get("tokens", {}) as Dictionary
			var odmg: int = int(otoks.get("damage", 0))
			var oexh: bool = bool(oinfo.get("exhausted", false))
			ow.set_visual_flags(is_enemy, Color(0.95, 0.34, 0.30), false, oexh)
			if is_enemy:
				var max_hp: int = TabletopCatalog.card_health(odef)
				ow.set_corner_badges(
					"[skull]",
					Color(0.56, 0.14, 0.16, 0.96),
					("[damage] %d/%d" % [odmg, max_hp]) if max_hp > 0 else "",
					Color(0.58, 0.16, 0.16, 0.96)
				)
				var e_acts: Array[Dictionary] = []
				var fight_eid: String = "basic:fight:%s" % oid
				var eng_eid: String = "basic:engage:%s" % oid
				if active_pi_id != "" and enabled_entries.has(fight_eid):
					e_acts.append({"entry_id": fight_eid, "icon": "combat", "label": "攻", "bg": Color(0.56, 0.18, 0.14, 0.96)})
				if active_pi_id != "" and enabled_entries.has(eng_eid):
					e_acts.append({"entry_id": eng_eid, "label": "交战", "bg": Color(0.48, 0.36, 0.16, 0.96)})
				ow.set_action_pills(e_acts)
			ow.card_hovered.connect(func(cid: String, did: String, bf: bool, rect: Rect2) -> void:
				card_hovered.emit(cid, did, bf, rect)
			)
			ow.card_unhovered.connect(func(cid: String) -> void: card_unhovered.emit(cid))
			ow.card_clicked.connect(func(cid: String, did: String) -> void: card_clicked.emit(cid, did))
			ow.action_badge_pressed.connect(func(eid: String) -> void:
				if active_pi_id != "":
					window_entry_triggered.emit(active_pi_id, eid)
			)
			occ_idx += 1

	queue_redraw()


func _compute_layout(in_play: Array[Dictionary], w: float, h: float, card_size: Vector2) -> Dictionary:
	var out: Dictionary = {}
	if in_play.size() == 1:
		var lid: String = str(in_play[0].get("card_id", ""))
		out[lid] = Vector2((w - card_size.x) * 0.5, (h - card_size.y) * 0.5 - 6.0)
		return out

	var has_hallway: bool = false
	for loc: Dictionary in in_play:
		if str(loc.get("card_id", "")) == "loc_hallway":
			has_hallway = true
			break

	if has_hallway:
		var cx: float = w * 0.50
		var cy: float = h * 0.48
		var dx: float = minf(260.0, w * 0.28)
		var dy: float = minf(126.0, h * 0.28)
		var slot_map: Dictionary = {
			"loc_hallway": Vector2(cx, cy),
			"loc_attic": Vector2(cx - dx, cy - dy * 0.78),
			"loc_cellar": Vector2(cx - dx, cy + dy * 0.84),
			"loc_parlor": Vector2(cx + dx, cy),
			"loc_study": Vector2(cx, cy - dy),
		}
		var fallback_i: int = 0
		for loc: Dictionary in in_play:
			var lid: String = str(loc.get("card_id", ""))
			var center: Vector2 = slot_map.get(lid, Vector2(120.0 + float(fallback_i) * 160.0, cy)) as Vector2
			if not slot_map.has(lid):
				fallback_i += 1
			var top_left: Vector2 = center - card_size * 0.5
			top_left.x = clampf(top_left.x, 18.0, maxf(18.0, w - card_size.x - 18.0))
			top_left.y = clampf(top_left.y, 16.0, maxf(16.0, h - card_size.y - 34.0))
			out[lid] = top_left
		return out

	# Generic horizontal row fallback
	var count: int = in_play.size()
	var spacing: float = minf(card_size.x + 36.0, (w - 60.0) / maxf(1.0, float(count)))
	var total_w: float = spacing * float(count - 1) + card_size.x
	var start_x: float = (w - total_w) * 0.5
	var y: float = (h - card_size.y) * 0.5 - 6.0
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
