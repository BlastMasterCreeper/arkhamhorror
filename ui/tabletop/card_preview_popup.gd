class_name CardPreviewPopup
extends Control

## 卡牌高清详情展示器：支持两种模式：
## 1. 固定停靠模式（Docked Mode，牌桌右侧独立固定详情栏）：常驻不遮挡牌桌、不被弹窗遮挡、支持长文本滚动、翻面与一键放大检视；
## 2. 传统悬浮模式（Floating Mode，默认兼容独立测试脚本）：跟随锚点自动避让边缘。

signal inspect_requested(card_id: String, definition_id: String, back_face: bool)

var _art_cache: CardArtCache = null
var _docked_mode: bool = false
var _built: bool = false

var _root_panel: PanelContainer
var _hbox: HBoxContainer
var _dock_vbox: VBoxContainer
var _dock_hdr: HBoxContainer
var _dock_flip_btn: Button
var _dock_inspect_btn: Button
var _dock_close_btn: Button
var _art_stage: CenterContainer
var _art_frame: PanelContainer
var _art_rect: TextureRect
var _info_panel: PanelContainer
var _body_scroll: ScrollContainer
var _class_icon: TextureRect
var _slot_icon: TextureRect
var _title_lbl: Label
var _en_lbl: Label
var _meta_lbl: Label
var _body_lbl: RichTextLabel
var _hint_lbl: Label
var _empty_lbl: Label

var _current_card_id: String = ""
var _current_def_id: String = ""
var _current_back: bool = false
var _last_view_state: Dictionary = {}
var _fade_tween: Tween = null
var _dock_width: float = 388.0
var _dock_side: String = "right" # "right" or "left" (auto-avoids long-pressed card on the far right!)
var _opened_frame: int = -1


func _ready() -> void:
	_rebuild_if_needed()


func _input(event: InputEvent) -> void:
	if not _docked_mode or not visible:
		return
	if event is InputEventKey:
		var kev: InputEventKey = event as InputEventKey
		if kev.pressed and not kev.echo and kev.keycode == KEY_ESCAPE:
			_fade_out_docked()
			get_viewport().set_input_as_handled()
	elif event is InputEventMouseButton:
		var mb: InputEventMouseButton = event as InputEventMouseButton
		if mb.pressed and Engine.get_process_frames() > _opened_frame:
			var inside: bool = _root_panel != null and _root_panel.get_global_rect().has_point(get_viewport().get_mouse_position())
			if not inside:
				# Clicking anywhere outside smoothly dismisses the sidebar without blocking the click itself!
				_fade_out_docked()


func set_docked_mode(enabled: bool) -> void:
	if _docked_mode == enabled and _built:
		return
	_docked_mode = enabled
	_rebuild_if_needed(true)


func is_docked() -> bool:
	return _docked_mode


func bind_art_cache(cache: CardArtCache) -> void:
	_art_cache = cache


func _rebuild_if_needed(force: bool = false) -> void:
	if _built and not force:
		return
	for ch: Node in get_children():
		remove_child(ch)
		ch.queue_free()
	_built = true
	if _docked_mode:
		mouse_filter = Control.MOUSE_FILTER_STOP
		z_index = 140
		visible = false
		_build_docked()
	else:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		z_index = 200
		visible = false
		_build_floating()


func show_preview(
	card_id: String,
	definition_id: String,
	back_face: bool,
	anchor_rect: Rect2,
	view_state: Dictionary
) -> void:
	_rebuild_if_needed()
	if definition_id == "":
		if not _docked_mode:
			hide_preview()
		return
	_current_card_id = card_id
	_current_def_id = definition_id
	_current_back = back_face
	_last_view_state = view_state

	var is_land: bool = TabletopCatalog.is_landscape(definition_id)
	var can_flip: bool = TabletopCatalog.can_player_flip(definition_id, card_id, view_state)
	var tex: ImageTexture = null
	if _art_cache != null:
		tex = _art_cache.get_card_texture(definition_id, back_face)
	_art_rect.texture = tex

	_title_lbl.text = TabletopCatalog.card_title(definition_id, card_id, back_face)
	var cls_tex: Texture2D = TabletopAssets.class_icon(TabletopCatalog.card_faction(definition_id))
	_class_icon.texture = cls_tex
	_class_icon.visible = cls_tex != null
	var slot_raw: String = TabletopCatalog.card_slot(definition_id)
	var slot_tex: Texture2D = TabletopAssets.slot_icon(slot_raw) if slot_raw != "" else null
	_slot_icon.texture = slot_tex
	_slot_icon.visible = slot_tex != null

	var sub_zh: String = TabletopCatalog.card_subtitle(definition_id, back_face)
	var en_name: String = TabletopCatalog.card_en_title(definition_id)
	var sub_parts: PackedStringArray = PackedStringArray()
	if sub_zh != "":
		sub_parts.append(sub_zh)
	if en_name != "":
		sub_parts.append(en_name)
	elif sub_zh == "":
		sub_parts.append(definition_id)
	_en_lbl.text = " · ".join(sub_parts)
	_en_lbl.visible = _en_lbl.text != ""

	var cards_dict: Dictionary = view_state.get("cards", {}) as Dictionary
	var card_info: Dictionary = cards_dict.get(card_id, {}) as Dictionary
	var raw_type: String = str(card_info.get("card_type", ""))
	var place: String = str(card_info.get("place", ""))
	var exhausted: bool = bool(card_info.get("exhausted", false))
	var meta_parts: PackedStringArray = PackedStringArray()
	meta_parts.append(TabletopCatalog.card_type_label(definition_id, raw_type))
	if place != "":
		meta_parts.append(TabletopCatalog.zone_label(place))
	if raw_type == "location":
		meta_parts.append("未揭示面" if back_face else "已揭示面")
	elif can_flip:
		meta_parts.append("背面" if back_face else "正面")
	if exhausted:
		meta_parts.append("已横置")
	_meta_lbl.text = " · ".join(meta_parts)

	var icon_px: int = 19 if _docked_mode else 20
	var body_lines: PackedStringArray = PackedStringArray()
	var txt: String = TabletopCatalog.card_text(definition_id, back_face, icon_px)
	if txt != "":
		body_lines.append(txt)

	var tokens: Dictionary = card_info.get("tokens", {}) as Dictionary
	if not tokens.is_empty():
		var tok_parts: PackedStringArray = PackedStringArray()
		for k: Variant in tokens.keys():
			var amt: int = int(tokens[k])
			if amt > 0:
				var ks: String = str(k)
				var icon_prefix: String = ""
				if ks == "damage":
					icon_prefix = ArkhamIcons.bb("damage", 16) + " "
				elif ks == "horror":
					icon_prefix = ArkhamIcons.bb("horror", 16) + " "
				elif ks == "doom":
					icon_prefix = ArkhamIcons.bb("mythos", 16) + " "
				elif ks == "clue":
					icon_prefix = ArkhamIcons.bb("compass", 16) + " "
				tok_parts.append("%s%s ×%d" % [icon_prefix, TabletopCatalog.resource_label(ks), amt])
		if not tok_parts.is_empty():
			body_lines.append("\n[color=#f2d16b][b]当前标记：[/b]%s[/color]" % " · ".join(tok_parts))

	if _docked_mode:
		_opened_frame = Engine.get_process_frames()
		if _fade_tween != null and _fade_tween.is_valid():
			_fade_tween.kill()
		if _empty_lbl != null:
			_empty_lbl.visible = false
		_art_stage.visible = true
		_info_panel.visible = true
		var dock_art_size: Vector2 = Vector2(352, 248) if is_land else Vector2(214, 298)
		_art_frame.custom_minimum_size = dock_art_size
		_body_lbl.text = "\n".join(body_lines)
		if _body_scroll != null:
			_body_scroll.scroll_vertical = 0
		if _dock_flip_btn != null:
			_dock_flip_btn.visible = can_flip
			_dock_flip_btn.text = "⇄ 看正面" if back_face else "⇄ 翻背面"
		if _dock_inspect_btn != null:
			_dock_inspect_btn.visible = true
		if _dock_close_btn != null:
			_dock_close_btn.visible = true
		_hint_lbl.text = "长按其他卡牌切换 · 点击边栏外或按 Esc 收起"

		var vp: Vector2 = get_viewport_rect().size
		var desired_side: String = _dock_side
		if anchor_rect.size.x > 4.0:
			# Default slide-out from RIGHT screen edge; if long-pressed card sits inside the right edge band, slide from LEFT edge!
			desired_side = "left" if anchor_rect.end.x > (vp.x - _dock_width - 20.0) else "right"
		var side_changed: bool = desired_side != _dock_side
		_dock_side = desired_side

		var top_y: float = 50.0
		var dock_h: float = maxf(480.0, vp.y - top_y - 8.0)
		var target_x: float = 8.0 if _dock_side == "left" else (vp.x - _dock_width - 8.0)
		var slide_offset: float = -34.0 if _dock_side == "left" else 34.0

		size = Vector2(_dock_width, dock_h)
		var was_hidden: bool = not visible
		visible = true
		if was_hidden or side_changed:
			position = Vector2(roundf(target_x + slide_offset), top_y)
			modulate.a = 0.0
			_fade_tween = create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
			_fade_tween.tween_property(self, "position:x", roundf(target_x), 0.14)
			_fade_tween.tween_property(self, "modulate:a", 1.0, 0.12)
		else:
			position = Vector2(roundf(target_x), top_y)
			modulate.a = 1.0
		return

	# Floating mode layout & smart viewport clamping
	var art_size: Vector2 = Vector2(396, 278) if is_land else Vector2(296, 414)
	var info_w: float = 456.0 if is_land else 442.0
	_art_frame.custom_minimum_size = art_size
	_info_panel.custom_minimum_size = Vector2(info_w, art_size.y)
	_en_lbl.custom_minimum_size = Vector2(info_w - 28.0, 0)
	_meta_lbl.custom_minimum_size = Vector2(info_w - 28.0, 0)
	_body_lbl.custom_minimum_size = Vector2(info_w - 28.0, 0)
	_root_panel.custom_minimum_size = Vector2(art_size.x + info_w + 36.0, art_size.y + 22.0)

	_body_lbl.size = Vector2(info_w - 28.0, 0.0)
	_body_lbl.text = "\n".join(body_lines)
	_hint_lbl.text = "提示：右键卡牌可打开操作菜单、放大检视或翻面" if can_flip else "提示：右键卡牌可打开操作菜单与放大检视"
	_hint_lbl.visible = true

	visible = true
	_root_panel.custom_minimum_size = Vector2(art_size.x + info_w + 36.0, art_size.y + 22.0)
	_root_panel.size = Vector2.ZERO
	_root_panel.reset_size()
	var total_w: float = maxf(_root_panel.size.x, art_size.x + info_w + 36.0)
	var total_h: float = maxf(_root_panel.size.y, art_size.y + 22.0)
	var vp: Vector2 = get_viewport_rect().size

	var px: float = anchor_rect.end.x + 14.0
	if px + total_w > vp.x - 12.0:
		px = anchor_rect.position.x - total_w - 14.0
	if px < 12.0:
		px = clampf((vp.x - total_w) * 0.5, 12.0, maxf(12.0, vp.x - total_w - 12.0))
	var py: float = anchor_rect.position.y + (anchor_rect.size.y - total_h) * 0.5
	py = clampf(py, 54.0, maxf(54.0, vp.y - total_h - 16.0))
	_root_panel.position = Vector2(roundf(px), roundf(py))


## 仅在详情栏当前已展开时同步实时标记/状态；空闲时绝不主动常驻弹出。
func refresh_view_state(view_state: Dictionary) -> void:
	_last_view_state = view_state
	if not _docked_mode or not visible or _current_def_id == "":
		return
	var cards_dict: Dictionary = view_state.get("cards", {}) as Dictionary
	var live_back: bool = _current_back
	if _current_card_id != "" and cards_dict.has(_current_card_id):
		var cinfo: Dictionary = cards_dict[_current_card_id] as Dictionary
		if str(cinfo.get("card_type", "")) == "location":
			var locs: Array = view_state.get("locations", []) as Array
			for loc_v: Variant in locs:
				if loc_v is Dictionary and str((loc_v as Dictionary).get("card_id", "")) == _current_card_id:
					if not bool((loc_v as Dictionary).get("revealed", false)):
						live_back = true
	show_preview(_current_card_id, _current_def_id, live_back, Rect2(), view_state)


func toggle_face_if_visible(view_state: Dictionary) -> void:
	var vs: Dictionary = view_state if not view_state.is_empty() else _last_view_state
	if not visible or _current_def_id == "" or not TabletopCatalog.can_player_flip(_current_def_id, _current_card_id, vs):
		return
	var cur_rect: Rect2 = Rect2(_root_panel.position, Vector2(10, 10)) if _root_panel != null else Rect2()
	show_preview(_current_card_id, _current_def_id, not _current_back, cur_rect, vs)


func hide_preview(card_id: String = "") -> void:
	if card_id != "" and card_id != _current_card_id:
		return
	if _docked_mode:
		_hide_immediately()
		return
	visible = false
	_current_card_id = ""


func _hide_immediately() -> void:
	if _fade_tween != null and _fade_tween.is_valid():
		_fade_tween.kill()
	visible = false
	modulate.a = 1.0
	_current_card_id = ""
	_current_def_id = ""


func _fade_out_docked() -> void:
	if not visible:
		return
	if _fade_tween != null and _fade_tween.is_valid():
		_fade_tween.kill()
	var slide_out_dx: float = -28.0 if _dock_side == "left" else 28.0
	var closing_id: String = _current_card_id
	_fade_tween = create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_IN)
	_fade_tween.tween_property(self, "position:x", roundf(position.x + slide_out_dx), 0.12)
	_fade_tween.tween_property(self, "modulate:a", 0.0, 0.12)
	_fade_tween.finished.connect(func() -> void:
		if _current_card_id == closing_id:
			visible = false
			modulate.a = 1.0
			_current_card_id = ""
			_current_def_id = ""
	)


func _make_dock_btn(txt: String, bg: Color, border: Color) -> Button:
	var b: Button = Button.new()
	b.text = txt
	b.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	CardFonts.apply_hei_btn(b, 12)
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.set_border_width_all(1)
	s.set_corner_radius_all(6)
	s.corner_detail = 12
	s.content_margin_left = 8
	s.content_margin_right = 8
	s.content_margin_top = 3
	s.content_margin_bottom = 3
	var sh: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sh.bg_color = bg.lightened(0.14)
	sh.border_color = border.lightened(0.15)
	b.add_theme_stylebox_override("normal", s)
	b.add_theme_stylebox_override("hover", sh)
	b.add_theme_stylebox_override("pressed", sh)
	b.add_theme_color_override("font_color", Color(0.96, 0.94, 0.88))
	return b


func _build_docked() -> void:
	_root_panel = PanelContainer.new()
	_root_panel.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_root_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	var rs: StyleBoxFlat = StyleBoxFlat.new()
	rs.bg_color = Color(0.052, 0.064, 0.088, 0.97)
	rs.border_color = Color(0.76, 0.62, 0.36, 0.92)
	rs.set_border_width_all(2)
	rs.set_corner_radius_all(10)
	rs.corner_detail = 16
	rs.shadow_size = 20
	rs.shadow_color = Color(0.0, 0.0, 0.0, 0.72)
	rs.content_margin_left = 10
	rs.content_margin_right = 10
	rs.content_margin_top = 8
	rs.content_margin_bottom = 8
	_root_panel.add_theme_stylebox_override("panel", rs)
	add_child(_root_panel)

	_dock_vbox = VBoxContainer.new()
	_dock_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_dock_vbox.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_dock_vbox.add_theme_constant_override("separation", 8)
	_root_panel.add_child(_dock_vbox)

	# Dock Header Bar (Title + Flip + High-Res Inspector)
	_dock_hdr = HBoxContainer.new()
	_dock_hdr.add_theme_constant_override("separation", 6)
	_dock_vbox.add_child(_dock_hdr)

	var hdr_lbl: Label = Label.new()
	hdr_lbl.text = "✦ 卡牌详情"
	CardFonts.apply_hei(hdr_lbl, 13)
	hdr_lbl.modulate = Color(0.94, 0.82, 0.48)
	hdr_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_dock_hdr.add_child(hdr_lbl)

	_dock_flip_btn = _make_dock_btn("⇄ 翻背面", Color(0.14, 0.20, 0.28), Color(0.46, 0.66, 0.84))
	_dock_flip_btn.visible = false
	_dock_flip_btn.pressed.connect(func() -> void: toggle_face_if_visible(_last_view_state))
	_dock_hdr.add_child(_dock_flip_btn)

	_dock_inspect_btn = _make_dock_btn("🔍 放大", Color(0.20, 0.17, 0.11), Color(0.76, 0.62, 0.34))
	_dock_inspect_btn.visible = false
	_dock_inspect_btn.pressed.connect(func() -> void:
		if _current_def_id != "":
			inspect_requested.emit(_current_card_id, _current_def_id, _current_back)
	)
	_dock_hdr.add_child(_dock_inspect_btn)

	_dock_close_btn = _make_dock_btn("✕", Color(0.20, 0.15, 0.18), Color(0.62, 0.40, 0.44))
	_dock_close_btn.visible = false
	_dock_close_btn.pressed.connect(_fade_out_docked)
	_dock_hdr.add_child(_dock_close_btn)

	# Fixed-Height Centered Art Stage (eliminates layout jumps between portrait and landscape cards!)
	_art_stage = CenterContainer.new()
	_art_stage.custom_minimum_size = Vector2(0, 304)
	_art_stage.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_dock_vbox.add_child(_art_stage)

	_art_frame = PanelContainer.new()
	_art_frame.custom_minimum_size = Vector2(214, 298)
	var afs: StyleBoxFlat = StyleBoxFlat.new()
	afs.bg_color = Color(0.07, 0.08, 0.10)
	afs.border_color = Color(0.36, 0.31, 0.22, 0.85)
	afs.set_border_width_all(1)
	afs.set_corner_radius_all(8)
	afs.corner_detail = 16
	_art_frame.add_theme_stylebox_override("panel", afs)
	_art_stage.add_child(_art_frame)

	_art_rect = TextureRect.new()
	_art_rect.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_art_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_art_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_art_rect.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC
	_art_frame.add_child(_art_rect)

	# Chinese Card Detail & Scrollable Body Panel
	_info_panel = PanelContainer.new()
	_info_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_info_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var ips: StyleBoxFlat = StyleBoxFlat.new()
	ips.bg_color = Color(0.078, 0.088, 0.114, 0.96)
	ips.border_color = Color(0.36, 0.31, 0.24, 0.86)
	ips.set_border_width_all(1)
	ips.set_corner_radius_all(8)
	ips.corner_detail = 16
	ips.content_margin_left = 12
	ips.content_margin_right = 12
	ips.content_margin_top = 10
	ips.content_margin_bottom = 10
	_info_panel.add_theme_stylebox_override("panel", ips)
	_dock_vbox.add_child(_info_panel)

	var v: VBoxContainer = VBoxContainer.new()
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_EXPAND_FILL
	v.add_theme_constant_override("separation", 5)
	_info_panel.add_child(v)

	var title_row: HBoxContainer = HBoxContainer.new()
	title_row.add_theme_constant_override("separation", 8)
	v.add_child(title_row)

	_class_icon = TabletopAssets.make_icon_rect(null, Vector2(26, 26))
	_class_icon.visible = false
	title_row.add_child(_class_icon)

	_title_lbl = Label.new()
	_title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	CardFonts.apply_title(_title_lbl, 26)
	_title_lbl.modulate = Color(0.98, 0.90, 0.66)
	_title_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	title_row.add_child(_title_lbl)

	_slot_icon = TabletopAssets.make_icon_rect(null, Vector2(26, 26))
	_slot_icon.visible = false
	title_row.add_child(_slot_icon)

	_en_lbl = Label.new()
	CardFonts.apply_hei(_en_lbl, 13)
	_en_lbl.modulate = Color(0.72, 0.76, 0.82)
	_en_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	v.add_child(_en_lbl)

	_meta_lbl = Label.new()
	CardFonts.apply_hei(_meta_lbl, 13)
	_meta_lbl.modulate = Color(0.62, 0.86, 0.78)
	_meta_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	v.add_child(_meta_lbl)

	v.add_child(HSeparator.new())

	_body_scroll = ScrollContainer.new()
	_body_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_body_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_body_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	v.add_child(_body_scroll)

	_body_lbl = RichTextLabel.new()
	_body_lbl.bbcode_enabled = true
	_body_lbl.fit_content = true
	_body_lbl.scroll_active = false
	_body_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	CardFonts.apply_card_body(_body_lbl, 18)
	_body_scroll.add_child(_body_lbl)

	_hint_lbl = Label.new()
	_hint_lbl.text = "长按其他卡牌切换 · 点击边栏外或按 Esc 收起"
	CardFonts.apply_hei(_hint_lbl, 12)
	_hint_lbl.modulate = Color(0.76, 0.68, 0.50)
	_hint_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_dock_vbox.add_child(_hint_lbl)

	_empty_lbl = Label.new()
	_empty_lbl.text = "将鼠标移至任意卡牌\n在此查看高清卡图与完整译文"
	_empty_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_empty_lbl.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_empty_lbl.size_flags_vertical = Control.SIZE_EXPAND_FILL
	CardFonts.apply_hei(_empty_lbl, 14)
	_empty_lbl.modulate = Color(0.62, 0.68, 0.76)
	_empty_lbl.visible = false
	_dock_vbox.add_child(_empty_lbl)


func _build_floating() -> void:
	_root_panel = PanelContainer.new()
	_root_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var rs: StyleBoxFlat = StyleBoxFlat.new()
	rs.bg_color = Color(0.06, 0.07, 0.10, 0.96)
	rs.border_color = Color(0.82, 0.68, 0.38, 0.92)
	rs.set_border_width_all(2)
	rs.set_corner_radius_all(10)
	rs.corner_detail = 16
	rs.shadow_size = 18
	rs.shadow_color = Color(0.0, 0.0, 0.0, 0.72)
	rs.content_margin_left = 10
	rs.content_margin_right = 10
	rs.content_margin_top = 10
	rs.content_margin_bottom = 10
	_root_panel.add_theme_stylebox_override("panel", rs)
	add_child(_root_panel)

	_hbox = HBoxContainer.new()
	_hbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_hbox.add_theme_constant_override("separation", 10)
	_root_panel.add_child(_hbox)

	_art_frame = PanelContainer.new()
	_art_frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_art_frame.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var afs: StyleBoxFlat = StyleBoxFlat.new()
	afs.bg_color = Color(0.08, 0.08, 0.10)
	afs.set_corner_radius_all(8)
	afs.corner_detail = 16
	_art_frame.add_theme_stylebox_override("panel", afs)
	_hbox.add_child(_art_frame)

	_art_rect = TextureRect.new()
	_art_rect.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_art_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_art_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_art_rect.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC
	_art_rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_art_frame.add_child(_art_rect)

	_info_panel = PanelContainer.new()
	_info_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var ips: StyleBoxFlat = StyleBoxFlat.new()
	ips.bg_color = Color(0.085, 0.092, 0.118, 0.97)
	ips.border_color = Color(0.38, 0.33, 0.25)
	ips.set_border_width_all(1)
	ips.set_corner_radius_all(8)
	ips.corner_detail = 16
	ips.content_margin_left = 14
	ips.content_margin_right = 14
	ips.content_margin_top = 12
	ips.content_margin_bottom = 12
	_info_panel.add_theme_stylebox_override("panel", ips)
	_hbox.add_child(_info_panel)

	var v: VBoxContainer = VBoxContainer.new()
	v.mouse_filter = Control.MOUSE_FILTER_IGNORE
	v.add_theme_constant_override("separation", 6)
	_info_panel.add_child(v)

	var title_row: HBoxContainer = HBoxContainer.new()
	title_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	title_row.add_theme_constant_override("separation", 8)
	v.add_child(title_row)

	_class_icon = TabletopAssets.make_icon_rect(null, Vector2(28, 28))
	_class_icon.visible = false
	title_row.add_child(_class_icon)

	_title_lbl = Label.new()
	_title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	CardFonts.apply_title(_title_lbl, 30)
	_title_lbl.modulate = Color(0.98, 0.90, 0.66)
	_title_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_title_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	title_row.add_child(_title_lbl)

	_slot_icon = TabletopAssets.make_icon_rect(null, Vector2(28, 28))
	_slot_icon.visible = false
	title_row.add_child(_slot_icon)

	_en_lbl = Label.new()
	_en_lbl.custom_minimum_size = Vector2(384, 0)
	CardFonts.apply_hei(_en_lbl, 14)
	_en_lbl.modulate = Color(0.72, 0.76, 0.82)
	_en_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_en_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	v.add_child(_en_lbl)

	_meta_lbl = Label.new()
	_meta_lbl.custom_minimum_size = Vector2(384, 0)
	CardFonts.apply_hei(_meta_lbl, 14)
	_meta_lbl.modulate = Color(0.62, 0.86, 0.78)
	_meta_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_meta_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	v.add_child(_meta_lbl)

	var sep: HSeparator = HSeparator.new()
	sep.mouse_filter = Control.MOUSE_FILTER_IGNORE
	v.add_child(sep)

	_body_lbl = RichTextLabel.new()
	_body_lbl.bbcode_enabled = true
	_body_lbl.fit_content = true
	_body_lbl.scroll_active = false
	_body_lbl.size_flags_vertical = Control.SIZE_EXPAND_FILL
	CardFonts.apply_card_body(_body_lbl, 19)
	_body_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	v.add_child(_body_lbl)

	_hint_lbl = Label.new()
	_hint_lbl.text = "提示：右键卡牌可打开操作菜单与放大检视"
	CardFonts.apply_hei(_hint_lbl, 13)
	_hint_lbl.modulate = Color(0.80, 0.70, 0.48)
	_hint_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	v.add_child(_hint_lbl)
