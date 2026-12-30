class_name CardWidget
extends Control

## 可复用的 2D 卡牌实体组件：承载 ArkhamDB 英文实拍卡面、圆角阴影框、可交互高亮光环、
## 角落标记徽章（线索/毁灭/弹药/伤害/恐惧/选中）、中文底栏与直操快捷按钮。

signal card_clicked(card_id: String, definition_id: String)
signal card_drag_started(card_id: String, definition_id: String, screen_pos: Vector2)
signal card_right_clicked(card_id: String, definition_id: String)
signal card_right_clicked_at(card_id: String, definition_id: String, back_face: bool, screen_pos: Vector2)
signal card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2)
signal card_unhovered(card_id: String)
signal card_long_pressed(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2)
signal action_badge_pressed(entry_id: String)

const LONG_PRESS_SEC: float = 0.32
static var _global_long_press_cb: Callable = Callable()


static func set_long_press_handler(cb: Callable) -> void:
	_global_long_press_cb = cb

var card_id: String = ""
var definition_id: String = ""
var back_face: bool = false
var is_exhausted: bool = false
var is_selected: bool = false
var is_glowing: bool = false
var glow_color: Color = Color(0.95, 0.78, 0.34)
var hover_lift_px: float = 0.0
var hover_scale: float = 1.0
var show_zh_ribbon: bool = true
var drag_enabled: bool = false

var _left_pressed: bool = false
var _left_press_pos: Vector2 = Vector2.ZERO
var _left_hold_time: float = 0.0
var _drag_started: bool = false
var _long_press_triggered: bool = false

var _art_cache: CardArtCache = null
var _shadow_panel: Panel
var _frame_panel: PanelContainer
var _border_overlay: Panel
var _art_rect: TextureRect
var _fallback_box: VBoxContainer
var _fallback_title: Label
var _fallback_type: Label
var _zh_ribbon: PanelContainer
var _zh_label: Label
var _exhausted_stamp: Label
var _top_left_badge: PanelContainer
var _top_left_icon: TextureRect
var _top_left_lbl: RichTextLabel
var _top_right_badge: PanelContainer
var _top_right_icon: TextureRect
var _top_right_lbl: RichTextLabel
var _fallback_frame: TextureRect
var _bottom_badges: HBoxContainer
var _action_bar: HBoxContainer
var _pulse_time: float = 0.0
var _base_pos: Vector2 = Vector2.ZERO
var _hovered: bool = false
var _hover_tween: Tween = null


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_build_visuals()
	mouse_entered.connect(_on_mouse_entered)
	mouse_exited.connect(_on_mouse_exited)
	resized.connect(_on_resized)
	_refresh_visual_state()


func _process(delta: float) -> void:
	if is_glowing or is_selected:
		_pulse_time += delta * 3.4
		var pulse: float = 0.72 + 0.28 * sin(_pulse_time)
		var col: Color = Color(0.98, 0.84, 0.32) if is_selected else glow_color
		var style: StyleBoxFlat = _border_overlay.get_theme_stylebox("panel") as StyleBoxFlat if _border_overlay != null else null
		if style != null:
			style.border_color = Color(col.r, col.g, col.b, pulse)
			style.shadow_color = Color(col.r, col.g, col.b, 0.42 * pulse)

	if _left_pressed and not _drag_started and not _long_press_triggered:
		var mpos: Vector2 = get_viewport().get_mouse_position()
		if not Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
			_left_pressed = false
			_left_hold_time = 0.0
			return
		if mpos.distance_to(_left_press_pos) >= 12.0:
			if drag_enabled:
				_drag_started = true
				_left_pressed = false
				card_drag_started.emit(card_id, definition_id, mpos)
			else:
				_left_pressed = false
				_left_hold_time = 0.0
			return
		_left_hold_time += delta
		if _left_hold_time >= LONG_PRESS_SEC:
			_long_press_triggered = true
			var grect: Rect2 = get_global_rect()
			card_long_pressed.emit(card_id, definition_id, back_face, grect)
			if _global_long_press_cb.is_valid():
				_global_long_press_cb.call(card_id, definition_id, back_face, grect)


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mb: InputEventMouseButton = event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_LEFT:
			if mb.pressed:
				_left_pressed = true
				_left_press_pos = get_viewport().get_mouse_position()
				_left_hold_time = 0.0
				_drag_started = false
				_long_press_triggered = false
				accept_event()
			else:
				if _left_pressed or _long_press_triggered:
					var was_long: bool = _long_press_triggered
					var was_drag: bool = _drag_started
					_left_pressed = false
					_left_hold_time = 0.0
					_drag_started = false
					_long_press_triggered = false
					if not was_drag and not was_long:
						card_clicked.emit(card_id, definition_id)
					accept_event()
		elif mb.pressed and mb.button_index == MOUSE_BUTTON_RIGHT:
			_left_pressed = false
			_left_hold_time = 0.0
			_drag_started = false
			_long_press_triggered = false
			card_right_clicked.emit(card_id, definition_id)
			card_right_clicked_at.emit(card_id, definition_id, back_face, get_viewport().get_mouse_position())
			accept_event()
	elif event is InputEventMouseMotion and _left_pressed and not _drag_started and not _long_press_triggered:
		var mpos: Vector2 = get_viewport().get_mouse_position()
		if mpos.distance_to(_left_press_pos) >= 10.0:
			if drag_enabled:
				_drag_started = true
				_left_pressed = false
				_left_hold_time = 0.0
				card_drag_started.emit(card_id, definition_id, mpos)
				accept_event()
			else:
				_left_pressed = false
				_left_hold_time = 0.0


func setup(
	p_card_id: String,
	p_definition_id: String,
	p_art_cache: CardArtCache,
	p_size: Vector2,
	p_back_face: bool = false,
	p_show_zh_ribbon: bool = true
) -> void:
	card_id = p_card_id
	definition_id = p_definition_id
	_art_cache = p_art_cache
	back_face = p_back_face
	show_zh_ribbon = p_show_zh_ribbon
	custom_minimum_size = p_size
	size = p_size
	pivot_offset = p_size * 0.5
	if _art_cache != null and not _art_cache.texture_loaded.is_connected(_on_cache_texture_loaded):
		_art_cache.texture_loaded.connect(_on_cache_texture_loaded)
	if is_inside_tree():
		_refresh_visual_state()


func set_visual_flags(p_glowing: bool, p_glow_color: Color, p_selected: bool = false, p_exhausted: bool = false) -> void:
	is_glowing = p_glowing
	glow_color = p_glow_color
	is_selected = p_selected
	is_exhausted = p_exhausted
	if is_inside_tree():
		_apply_border_and_exhaust()


func set_corner_badges(
	top_left_text: String,
	top_left_bg: Color,
	top_right_text: String,
	top_right_bg: Color,
	top_left_icon_name: String = "",
	top_right_icon_name: String = ""
) -> void:
	if not is_inside_tree():
		return
	var compact: bool = size.x <= 90.0
	var fsz: int = 10 if compact else 11
	var isz: int = 10 if compact else 12
	var tex_sz: Vector2 = Vector2(13, 13) if compact else Vector2(15, 15)
	_top_left_lbl.add_theme_font_size_override("normal_font_size", fsz)
	_top_right_lbl.add_theme_font_size_override("normal_font_size", fsz)

	var tl_tex: Texture2D = TabletopAssets.icon_for_name(top_left_icon_name) if top_left_icon_name != "" else null
	if top_left_text != "" or tl_tex != null:
		_top_left_badge.visible = true
		_top_left_icon.texture = tl_tex
		_top_left_icon.custom_minimum_size = tex_sz
		_top_left_icon.visible = tl_tex != null
		_top_left_lbl.visible = top_left_text != ""
		_top_left_lbl.text = ArkhamIcons.format_bbcode(top_left_text, isz)
		_style_pill(_top_left_badge, top_left_bg, top_left_bg.lightened(0.45), compact)
	else:
		_top_left_badge.visible = false

	var tr_tex: Texture2D = TabletopAssets.icon_for_name(top_right_icon_name) if top_right_icon_name != "" else null
	if top_right_text != "" or tr_tex != null:
		_top_right_badge.visible = true
		_top_right_icon.texture = tr_tex
		_top_right_icon.custom_minimum_size = tex_sz
		_top_right_icon.visible = tr_tex != null
		_top_right_lbl.visible = top_right_text != ""
		_top_right_lbl.text = ArkhamIcons.format_bbcode(top_right_text, isz)
		_style_pill(_top_right_badge, top_right_bg, top_right_bg.lightened(0.45), compact)
	else:
		_top_right_badge.visible = false


func set_physical_tokens(tokens: Dictionary) -> void:
	if not is_inside_tree():
		return
	for ch: Node in _bottom_badges.get_children():
		_bottom_badges.remove_child(ch)
		ch.queue_free()
	if tokens.is_empty():
		return

	var compact: bool = size.x <= 92.0
	var icon_px: int = 18 if compact else 23
	var font_px: int = 11 if compact else 13
	_bottom_badges.offset_top = (-50 if compact else -56) if show_zh_ribbon else (-30 if compact else -36)
	_bottom_badges.offset_bottom = (-24 if show_zh_ribbon else -4)

	var order: Array[String] = ["clue", "doom", "damage", "horror", "resource", "ammo", "supply", "charge", "secret"]
	var keys_to_show: Array[String] = []
	for k: String in order:
		if int(tokens.get(k, 0)) > 0:
			keys_to_show.append(k)
	for raw_k: Variant in tokens.keys():
		var ks: String = str(raw_k)
		if not keys_to_show.has(ks) and int(tokens[raw_k]) > 0:
			keys_to_show.append(ks)

	for ks: String in keys_to_show:
		var amt: int = int(tokens.get(ks, 0))
		if amt <= 0:
			continue
		var bg: Color = Color(0.06, 0.08, 0.11, 0.92)
		var bd: Color = Color(0.76, 0.66, 0.42, 0.96)
		var fg: Color = Color(0.98, 0.96, 0.90)
		var tok_tex: Texture2D = TabletopAssets.token(ks)
		var count_txt: String = "×%d" % amt if not compact else "%d" % amt
		match ks:
			"clue":
				bg = Color(0.08, 0.22, 0.14, 0.94)
				bd = Color(0.56, 0.88, 0.56, 0.98)
				fg = Color(0.90, 0.98, 0.86)
			"doom":
				bg = Color(0.28, 0.06, 0.10, 0.95)
				bd = Color(0.94, 0.34, 0.40, 0.98)
				fg = Color(0.99, 0.84, 0.84)
			"damage":
				bg = Color(0.32, 0.08, 0.09, 0.95)
				bd = Color(0.96, 0.40, 0.36, 0.98)
				fg = Color(0.99, 0.88, 0.86)
			"horror":
				bg = Color(0.11, 0.14, 0.32, 0.95)
				bd = Color(0.56, 0.64, 0.96, 0.98)
				fg = Color(0.88, 0.92, 0.99)
			"resource":
				bg = Color(0.24, 0.17, 0.08, 0.94)
				bd = Color(0.90, 0.72, 0.34, 0.98)
				fg = Color(0.99, 0.92, 0.72)
			"ammo":
				tok_tex = TabletopAssets.token("resource")
				bg = Color(0.26, 0.18, 0.08, 0.94)
				bd = Color(0.92, 0.74, 0.34, 0.96)
				count_txt = ("弹%d" if compact else "弹药 %d") % amt
			"supply":
				tok_tex = TabletopAssets.token("resource")
				bg = Color(0.24, 0.18, 0.09, 0.94)
				bd = Color(0.88, 0.72, 0.36, 0.96)
				count_txt = ("补%d" if compact else "补给 %d") % amt
			"charge":
				tok_tex = TabletopAssets.token("resource")
				bg = Color(0.18, 0.12, 0.30, 0.94)
				bd = Color(0.76, 0.54, 0.96, 0.96)
				count_txt = ("充%d" if compact else "充能 %d") % amt
			"secret":
				tok_tex = TabletopAssets.token("resource")
				bg = Color(0.22, 0.18, 0.10, 0.94)
				bd = Color(0.88, 0.76, 0.42, 0.96)
				count_txt = ("密%d" if compact else "秘密 %d") % amt
			_:
				count_txt = "%s %d" % [TabletopCatalog.resource_label(ks), amt]

		var pill: PanelContainer = PanelContainer.new()
		pill.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var ps: StyleBoxFlat = StyleBoxFlat.new()
		ps.bg_color = bg
		ps.border_color = bd
		ps.set_border_width_all(1)
		ps.set_corner_radius_all(11 if not compact else 9)
		ps.shadow_size = 6
		ps.shadow_color = Color(0.0, 0.0, 0.0, 0.72)
		ps.content_margin_left = 4 if compact else 6
		ps.content_margin_right = 5 if compact else 7
		ps.content_margin_top = 1 if compact else 2
		ps.content_margin_bottom = 1 if compact else 2
		pill.add_theme_stylebox_override("panel", ps)

		var row: HBoxContainer = HBoxContainer.new()
		row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.alignment = BoxContainer.ALIGNMENT_CENTER
		row.add_theme_constant_override("separation", 3 if compact else 4)
		pill.add_child(row)

		if tok_tex != null:
			var tr: TextureRect = TabletopAssets.make_icon_rect(tok_tex, Vector2(icon_px, icon_px))
			row.add_child(tr)

		var lbl: Label = Label.new()
		lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
		lbl.text = count_txt
		lbl.add_theme_font_size_override("font_size", font_px)
		lbl.modulate = fg
		row.add_child(lbl)
		_bottom_badges.add_child(pill)


func set_bottom_tokens(badges: Array[Dictionary]) -> void:
	if not is_inside_tree():
		return
	for ch: Node in _bottom_badges.get_children():
		_bottom_badges.remove_child(ch)
		ch.queue_free()
	for b: Dictionary in badges:
		var pill: PanelContainer = PanelContainer.new()
		pill.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var bg: Color = b.get("bg", Color(0.18, 0.20, 0.26, 0.94)) as Color
		var bd: Color = b.get("border", Color(0.75, 0.65, 0.42)) as Color
		_style_pill(pill, bg, bd)
		var row: HBoxContainer = HBoxContainer.new()
		row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.alignment = BoxContainer.ALIGNMENT_CENTER
		row.add_theme_constant_override("separation", 3)
		pill.add_child(row)
		var ic_name: String = str(b.get("icon", ""))
		var ic_tex: Texture2D = TabletopAssets.icon_for_name(ic_name) if ic_name != "" else null
		if ic_tex != null:
			row.add_child(TabletopAssets.make_icon_rect(ic_tex, Vector2(14, 14)))
		var lbl: RichTextLabel = _make_badge_rtl(b.get("fg", Color(0.98, 0.96, 0.92)) as Color)
		lbl.text = ArkhamIcons.format_bbcode(str(b.get("text", "")), 12)
		row.add_child(lbl)
		_bottom_badges.add_child(pill)


## 构造独立排布的快捷操作胶囊按钮（用于卡位容器底栏，由父 VBoxContainer 分配真实空间，绝不越界重叠）
static func make_action_pill_control(act: Dictionary, on_press: Callable) -> Control:
	var entry_id: String = str(act.get("entry_id", ""))
	var label_txt: String = str(act.get("label", ""))
	var icon_name: String = str(act.get("icon", ""))
	var bg: Color = act.get("bg", Color(0.18, 0.48, 0.36, 0.96)) as Color
	var icon_tex: Texture2D = TabletopAssets.icon_for_name(icon_name) if icon_name != "" else null
	if icon_tex != null or (icon_name != "" and ArkhamIcons.has_icon(icon_name)):
		var wrap: PanelContainer = PanelContainer.new()
		var wst: StyleBoxFlat = StyleBoxFlat.new()
		wst.bg_color = bg
		wst.border_color = bg.lightened(0.42)
		wst.set_border_width_all(1)
		wst.set_corner_radius_all(8)
		wst.content_margin_left = 0
		wst.content_margin_right = 0
		wst.content_margin_top = 0
		wst.content_margin_bottom = 0
		wrap.add_theme_stylebox_override("panel", wst)

		var mg: MarginContainer = MarginContainer.new()
		mg.mouse_filter = Control.MOUSE_FILTER_IGNORE
		mg.add_theme_constant_override("margin_left", 6)
		mg.add_theme_constant_override("margin_right", 6)
		mg.add_theme_constant_override("margin_top", 2)
		mg.add_theme_constant_override("margin_bottom", 2)
		wrap.add_child(mg)

		var hb: HBoxContainer = HBoxContainer.new()
		hb.mouse_filter = Control.MOUSE_FILTER_IGNORE
		hb.alignment = BoxContainer.ALIGNMENT_CENTER
		hb.add_theme_constant_override("separation", 3)
		mg.add_child(hb)
		if icon_tex != null:
			hb.add_child(TabletopAssets.make_icon_rect(icon_tex, Vector2(14, 14)))
		else:
			hb.add_child(ArkhamIcons.make_icon_label(icon_name, 12, Color(0.98, 0.95, 0.84)))
		var tx: Label = Label.new()
		tx.mouse_filter = Control.MOUSE_FILTER_IGNORE
		tx.text = label_txt
		tx.add_theme_font_size_override("font_size", 11)
		tx.modulate = Color(0.98, 0.97, 0.93)
		hb.add_child(tx)

		var hit: Button = Button.new()
		hit.text = ""
		hit.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		var hs_n: StyleBoxFlat = StyleBoxFlat.new()
		hs_n.bg_color = Color(0.0, 0.0, 0.0, 0.0)
		hs_n.set_corner_radius_all(8)
		var hs_h: StyleBoxFlat = StyleBoxFlat.new()
		hs_h.bg_color = Color(1.0, 1.0, 1.0, 0.16)
		hs_h.set_corner_radius_all(8)
		hit.add_theme_stylebox_override("normal", hs_n)
		hit.add_theme_stylebox_override("hover", hs_h)
		hit.add_theme_stylebox_override("pressed", hs_n)
		hit.add_theme_stylebox_override("focus", hs_n)
		hit.pressed.connect(func() -> void: on_press.call(entry_id))
		wrap.add_child(hit)
		return wrap
	else:
		var btn: Button = Button.new()
		btn.text = label_txt
		btn.add_theme_font_size_override("font_size", 11)
		btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		var st: StyleBoxFlat = StyleBoxFlat.new()
		st.bg_color = bg
		st.border_color = bg.lightened(0.42)
		st.set_border_width_all(1)
		st.set_corner_radius_all(8)
		st.content_margin_left = 7
		st.content_margin_right = 7
		st.content_margin_top = 2
		st.content_margin_bottom = 2
		btn.add_theme_stylebox_override("normal", st)
		var st_h: StyleBoxFlat = st.duplicate() as StyleBoxFlat
		st_h.bg_color = bg.lightened(0.16)
		btn.add_theme_stylebox_override("hover", st_h)
		btn.add_theme_stylebox_override("pressed", st)
		btn.add_theme_color_override("font_color", Color(0.98, 0.97, 0.93))
		btn.pressed.connect(func() -> void: on_press.call(entry_id))
		return btn


func set_action_pills(actions: Array[Dictionary]) -> void:
	if not is_inside_tree():
		return
	for ch: Node in _action_bar.get_children():
		_action_bar.remove_child(ch)
		ch.queue_free()
	_action_bar.visible = not actions.is_empty()
	for act: Dictionary in actions:
		var ctrl: Control = CardWidget.make_action_pill_control(act, func(eid: String) -> void:
			action_badge_pressed.emit(eid)
		)
		_action_bar.add_child(ctrl)


func _make_badge_rtl(col: Color) -> RichTextLabel:
	var rtl: RichTextLabel = RichTextLabel.new()
	rtl.bbcode_enabled = true
	rtl.fit_content = true
	rtl.scroll_active = false
	rtl.autowrap_mode = TextServer.AUTOWRAP_OFF
	rtl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	rtl.add_theme_font_size_override("normal_font_size", 11)
	rtl.add_theme_color_override("default_color", col)
	return rtl


func _build_visuals() -> void:
	_shadow_panel = Panel.new()
	_shadow_panel.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_shadow_panel.offset_left = 3
	_shadow_panel.offset_top = 5
	_shadow_panel.offset_right = 3
	_shadow_panel.offset_bottom = 5
	_shadow_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var sh: StyleBoxFlat = StyleBoxFlat.new()
	sh.bg_color = Color(0.0, 0.0, 0.0, 0.55)
	sh.set_corner_radius_all(9)
	sh.corner_detail = 16
	sh.anti_aliasing = true
	sh.anti_aliasing_size = 1.25
	_shadow_panel.add_theme_stylebox_override("panel", sh)
	add_child(_shadow_panel)

	_frame_panel = PanelContainer.new()
	_frame_panel.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_frame_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_frame_panel.clip_children = CanvasItem.CLIP_CHILDREN_AND_DRAW
	var fs: StyleBoxFlat = StyleBoxFlat.new()
	fs.bg_color = Color(0.10, 0.09, 0.08)
	fs.set_border_width_all(0)
	fs.set_corner_radius_all(8)
	fs.corner_detail = 16
	fs.anti_aliasing = true
	fs.content_margin_left = 1
	fs.content_margin_right = 1
	fs.content_margin_top = 1
	fs.content_margin_bottom = 1
	_frame_panel.add_theme_stylebox_override("panel", fs)
	add_child(_frame_panel)

	var inner: Control = Control.new()
	inner.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	inner.mouse_filter = Control.MOUSE_FILTER_IGNORE
	inner.clip_contents = false
	_frame_panel.add_child(inner)

	_art_rect = TextureRect.new()
	_art_rect.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_art_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_art_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	_art_rect.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC
	_art_rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	inner.add_child(_art_rect)

	_fallback_frame = TextureRect.new()
	_fallback_frame.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_fallback_frame.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_fallback_frame.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	_fallback_frame.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC
	_fallback_frame.modulate = Color(0.75, 0.75, 0.78, 0.82)
	_fallback_frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_fallback_frame.visible = false
	inner.add_child(_fallback_frame)

	_fallback_box = VBoxContainer.new()
	_fallback_box.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_fallback_box.alignment = BoxContainer.ALIGNMENT_CENTER
	_fallback_box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	inner.add_child(_fallback_box)

	_fallback_type = Label.new()
	_fallback_type.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	CardFonts.apply_hei(_fallback_type, 11)
	_fallback_type.modulate = Color(0.84, 0.72, 0.48)
	_fallback_type.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_fallback_box.add_child(_fallback_type)

	_fallback_title = Label.new()
	_fallback_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_fallback_title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	CardFonts.apply_hei(_fallback_title, 14)
	_fallback_title.modulate = Color(0.95, 0.92, 0.84)
	_fallback_title.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_fallback_box.add_child(_fallback_title)

	# Bottom Chinese title strip
	_zh_ribbon = PanelContainer.new()
	_zh_ribbon.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	_zh_ribbon.offset_top = -23
	_zh_ribbon.offset_bottom = 0
	_zh_ribbon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var rs: StyleBoxFlat = StyleBoxFlat.new()
	rs.bg_color = Color(0.05, 0.06, 0.09, 0.86)
	rs.content_margin_left = 4
	rs.content_margin_right = 4
	rs.content_margin_top = 2
	rs.content_margin_bottom = 2
	_zh_ribbon.add_theme_stylebox_override("panel", rs)
	inner.add_child(_zh_ribbon)

	_zh_label = Label.new()
	_zh_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_zh_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	CardFonts.apply_hei(_zh_label, 11)
	_zh_label.modulate = Color(0.96, 0.93, 0.82)
	_zh_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_zh_ribbon.add_child(_zh_label)

	# Anti-aliased top border frame drawn ABOVE stencil-clipped card art (eliminates rotated edge seams)
	_border_overlay = Panel.new()
	_border_overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_border_overlay.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var bs: StyleBoxFlat = StyleBoxFlat.new()
	bs.draw_center = false
	bs.border_color = Color(0.38, 0.34, 0.26)
	bs.set_border_width_all(2)
	bs.set_corner_radius_all(8)
	bs.corner_detail = 16
	bs.anti_aliasing = true
	bs.anti_aliasing_size = 1.25
	_border_overlay.add_theme_stylebox_override("panel", bs)
	add_child(_border_overlay)

	# Exhausted overlay tag
	_exhausted_stamp = Label.new()
	_exhausted_stamp.set_anchors_preset(Control.PRESET_CENTER)
	_exhausted_stamp.text = "横置"
	_exhausted_stamp.add_theme_font_size_override("font_size", 14)
	_exhausted_stamp.modulate = Color(0.98, 0.82, 0.42, 0.95)
	_exhausted_stamp.visible = false
	_exhausted_stamp.mouse_filter = Control.MOUSE_FILTER_IGNORE
	inner.add_child(_exhausted_stamp)

	# Corner overlay badges (with optional real token TextureRect + compact text)
	_top_left_badge = PanelContainer.new()
	_top_left_badge.position = Vector2(3, 3)
	_top_left_badge.visible = false
	_top_left_badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_top_left_badge)
	var tl_row: HBoxContainer = HBoxContainer.new()
	tl_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	tl_row.alignment = BoxContainer.ALIGNMENT_CENTER
	tl_row.add_theme_constant_override("separation", 3)
	_top_left_badge.add_child(tl_row)
	_top_left_icon = TabletopAssets.make_icon_rect(null, Vector2(14, 14))
	_top_left_icon.visible = false
	tl_row.add_child(_top_left_icon)
	_top_left_lbl = _make_badge_rtl(Color(0.98, 0.96, 0.90))
	tl_row.add_child(_top_left_lbl)

	_top_right_badge = PanelContainer.new()
	_top_right_badge.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_top_right_badge.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_top_right_badge.offset_right = -3
	_top_right_badge.offset_top = 3
	_top_right_badge.visible = false
	_top_right_badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_top_right_badge)
	var tr_row: HBoxContainer = HBoxContainer.new()
	tr_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	tr_row.alignment = BoxContainer.ALIGNMENT_CENTER
	tr_row.add_theme_constant_override("separation", 3)
	_top_right_badge.add_child(tr_row)
	_top_right_icon = TabletopAssets.make_icon_rect(null, Vector2(14, 14))
	_top_right_icon.visible = false
	tr_row.add_child(_top_right_icon)
	_top_right_lbl = _make_badge_rtl(Color(0.98, 0.96, 0.90))
	tr_row.add_child(_top_right_lbl)

	_bottom_badges = HBoxContainer.new()
	_bottom_badges.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	_bottom_badges.alignment = BoxContainer.ALIGNMENT_CENTER
	_bottom_badges.offset_top = -48
	_bottom_badges.offset_bottom = -25
	_bottom_badges.add_theme_constant_override("separation", 4)
	_bottom_badges.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_bottom_badges)

	_action_bar = HBoxContainer.new()
	_action_bar.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	_action_bar.alignment = BoxContainer.ALIGNMENT_CENTER
	_action_bar.offset_top = 4
	_action_bar.offset_bottom = 28
	_action_bar.add_theme_constant_override("separation", 4)
	_action_bar.visible = false
	add_child(_action_bar)


func _refresh_visual_state() -> void:
	var title: String = TabletopCatalog.card_title(definition_id, card_id)
	_fallback_title.text = title
	_fallback_type.text = TabletopCatalog.card_type_label(definition_id, "")
	_zh_label.text = title
	_zh_ribbon.visible = show_zh_ribbon

	var tex: ImageTexture = null
	if _art_cache != null and definition_id != "":
		tex = _art_cache.get_card_texture(definition_id, back_face)
	if tex != null:
		_art_rect.texture = tex
		_art_rect.visible = true
		_fallback_frame.visible = false
		_fallback_box.visible = false
	else:
		_art_rect.texture = null
		_art_rect.visible = false
		var f_key: String = TabletopCatalog.card_faction(definition_id)
		var f_tex: Texture2D = TabletopAssets.frame(f_key)
		if f_tex == null:
			f_tex = TabletopAssets.frame("treachery")
		_fallback_frame.texture = f_tex
		_fallback_frame.visible = f_tex != null
		_fallback_box.visible = true

	_apply_border_and_exhaust()


func _apply_border_and_exhaust() -> void:
	var style: StyleBoxFlat = _border_overlay.get_theme_stylebox("panel") as StyleBoxFlat if _border_overlay != null else null
	if style != null:
		if is_selected:
			style.border_color = Color(0.98, 0.84, 0.30)
			style.set_border_width_all(3)
			style.shadow_size = 10
			style.shadow_color = Color(0.98, 0.82, 0.28, 0.45)
		elif is_glowing:
			style.border_color = glow_color
			style.set_border_width_all(3)
			style.shadow_size = 9
			style.shadow_color = Color(glow_color.r, glow_color.g, glow_color.b, 0.42)
		else:
			var acc: Color = TabletopCatalog.card_accent(definition_id)
			style.border_color = acc.darkened(0.25)
			style.set_border_width_all(2)
			style.shadow_size = 0
	_exhausted_stamp.visible = is_exhausted
	_art_rect.modulate = Color(0.58, 0.58, 0.64, 1.0) if is_exhausted else Color(1.0, 1.0, 1.0, 1.0)


func _on_cache_texture_loaded(cache_key: String, texture: ImageTexture) -> void:
	if cache_key == CardArtCache.key_for(definition_id, back_face):
		_art_rect.texture = texture
		_art_rect.visible = true
		_fallback_box.visible = false


func _on_resized() -> void:
	pivot_offset = size * 0.5


func _on_mouse_entered() -> void:
	_hovered = true
	if hover_lift_px > 0.0 or hover_scale > 1.0:
		if _hover_tween != null:
			_hover_tween.kill()
		_base_pos = position
		z_index = 25
		_hover_tween = create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
		if hover_scale > 1.0:
			_hover_tween.tween_property(self, "scale", Vector2(hover_scale, hover_scale), 0.12)
		if hover_lift_px > 0.0:
			_hover_tween.tween_property(self, "position:y", _base_pos.y - hover_lift_px, 0.12)
	card_hovered.emit(card_id, definition_id, back_face, get_global_rect())


func _on_mouse_exited() -> void:
	_hovered = false
	if hover_lift_px > 0.0 or hover_scale > 1.0:
		if _hover_tween != null:
			_hover_tween.kill()
		z_index = 0
		_hover_tween = create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
		_hover_tween.tween_property(self, "scale", Vector2.ONE, 0.12)
		if hover_lift_px > 0.0:
			_hover_tween.tween_property(self, "position:y", _base_pos.y, 0.12)
	card_unhovered.emit(card_id)


func _style_pill(pill: PanelContainer, bg: Color, border: Color, compact: bool = false) -> void:
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.set_border_width_all(1)
	s.set_corner_radius_all(7 if compact else 9)
	s.content_margin_left = 4 if compact else 6
	s.content_margin_right = 4 if compact else 6
	s.content_margin_top = 1
	s.content_margin_bottom = 1
	pill.add_theme_stylebox_override("panel", s)
