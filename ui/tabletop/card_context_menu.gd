class_name CardContextMenu
extends Control

## 卡牌右键交互菜单 + 锁定高清检视窗 + 弃牌堆/置旁牌堆浏览器
## - 右键牌桌任意卡牌：弹出上下文菜单（展示当前合法动作 + 放大检视 + 双面卡翻转 + 所属牌堆浏览）
## - 放大检视模式：居中大尺寸实拍卡图 + 可滚动中文规则/特性/属性/实时标记 + 双面翻转动画 + 直达可执行动作
## - 牌堆浏览模式：点击玩家弃牌堆 / 遭遇弃牌堆 / 置于一旁，可视化网格浏览全部卡牌并支持右键检视

signal action_chosen(action: Dictionary)
signal pile_requested(pile_key: String)
signal card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2)
signal card_unhovered(card_id: String)

var _art_cache: CardArtCache = null

# Layer 1: Right-click Context Popup
var _ctx_catcher: ColorRect
var _ctx_panel: PanelContainer
var _ctx_vbox: VBoxContainer

# Layer 2: Pinned Full Card Inspector Modal
var _insp_backdrop: ColorRect
var _insp_center: CenterContainer
var _insp_panel: PanelContainer
var _insp_art_frame: PanelContainer
var _insp_art_rect: TextureRect
var _insp_class_icon: TextureRect
var _insp_slot_icon: TextureRect
var _insp_title_lbl: Label
var _insp_sub_lbl: Label
var _insp_meta_lbl: Label
var _insp_body_rt: RichTextLabel
var _insp_actions_flow: HFlowContainer
var _insp_flip_btn: Button
var _insp_card_id: String = ""
var _insp_def_id: String = ""
var _insp_back: bool = false
var _insp_view: Dictionary = {}
var _insp_legal_actions: Array = []

# Layer 3: Visual Pile Viewer Modal (Player Discard / Encounter Discard / Set Aside / Victory)
var _pile_backdrop: ColorRect
var _pile_center: CenterContainer
var _pile_panel: PanelContainer
var _pile_title_lbl: Label
var _pile_sub_lbl: Label
var _pile_grid: HFlowContainer
var _pile_empty_lbl: Label


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	z_index = 225
	_build_context_menu()
	_build_inspector_modal()
	_build_pile_viewer()


func bind_art_cache(cache: CardArtCache) -> void:
	_art_cache = cache


func is_any_open() -> bool:
	return (
		(_ctx_catcher != null and _ctx_catcher.visible)
		or (_insp_backdrop != null and _insp_backdrop.visible)
		or (_pile_backdrop != null and _pile_backdrop.visible)
	)


func close_topmost() -> bool:
	if _ctx_catcher != null and _ctx_catcher.visible:
		close_context_menu()
		return true
	if _insp_backdrop != null and _insp_backdrop.visible:
		close_inspector()
		return true
	if _pile_backdrop != null and _pile_backdrop.visible:
		close_pile_viewer()
		return true
	return false


func close_all() -> void:
	close_context_menu()
	close_inspector()
	close_pile_viewer()


func close_context_menu() -> void:
	if _ctx_catcher != null:
		_ctx_catcher.visible = false
	if _ctx_panel != null:
		_ctx_panel.visible = false


func close_inspector() -> void:
	if _insp_backdrop != null:
		_insp_backdrop.visible = false
	if _insp_center != null:
		_insp_center.visible = false


func close_pile_viewer() -> void:
	if _pile_backdrop != null:
		_pile_backdrop.visible = false
	if _pile_center != null:
		_pile_center.visible = false


## 打开右键上下文菜单
## legal_actions: Array[Dictionary] with keys:
##   label (String), icon (String), bg (Color), border (Color), enabled (bool), disabled_reason (String),
##   kind ("player_window" | "response_window" | "toggle_pick" | "custom"), interaction_id, entry_id, entity_id
func open_for_card(
	card_id: String,
	definition_id: String,
	back_face: bool,
	screen_pos: Vector2,
	view_state: Dictionary,
	legal_actions: Array = []
) -> void:
	if definition_id == "" and card_id == "":
		return
	close_context_menu()
	_clear_children(_ctx_vbox)

	var cards_dict: Dictionary = view_state.get("cards", {}) as Dictionary
	var cinfo: Dictionary = cards_dict.get(card_id, {}) as Dictionary
	var raw_type: String = str(cinfo.get("card_type", ""))
	var place: String = str(cinfo.get("place", ""))
	var title: String = TabletopCatalog.card_title(definition_id, card_id, back_face)
	var accent: Color = TabletopCatalog.card_accent(definition_id)

	var pstyle: StyleBoxFlat = _ctx_panel.get_theme_stylebox("panel") as StyleBoxFlat
	if pstyle != null:
		pstyle.border_color = accent.lightened(0.25)

	# Header
	var hdr_title: Label = Label.new()
	hdr_title.text = title
	hdr_title.add_theme_font_size_override("font_size", 14)
	hdr_title.modulate = Color(0.98, 0.90, 0.62)
	_ctx_vbox.add_child(hdr_title)

	var meta_parts: PackedStringArray = PackedStringArray()
	meta_parts.append(TabletopCatalog.card_type_label(definition_id, raw_type))
	if place != "":
		meta_parts.append(TabletopCatalog.zone_label(place))
	if bool(cinfo.get("exhausted", false)):
		meta_parts.append("已横置")
	var hdr_sub: Label = Label.new()
	hdr_sub.text = " · ".join(meta_parts)
	hdr_sub.add_theme_font_size_override("font_size", 11)
	hdr_sub.modulate = Color(0.64, 0.72, 0.78)
	_ctx_vbox.add_child(hdr_sub)

	_ctx_vbox.add_child(HSeparator.new())

	# Contextual Legal Actions
	var has_actions: bool = not legal_actions.is_empty()
	if has_actions:
		for act: Dictionary in legal_actions:
			var label_txt: String = str(act.get("label", "执行"))
			var enabled: bool = bool(act.get("enabled", true))
			var reason: String = str(act.get("disabled_reason", ""))
			if not enabled and reason != "":
				label_txt += "（%s）" % TabletopCatalog.disabled_reason_label(reason)
			var bg: Color = act.get("bg", Color(0.14, 0.28, 0.34)) as Color
			var bd: Color = act.get("border", bg.lightened(0.40)) as Color
			var btn: Button = _make_menu_btn(label_txt, bg, bd, enabled)
			var act_copy: Dictionary = act.duplicate(true)
			btn.pressed.connect(func() -> void:
				close_context_menu()
				action_chosen.emit(act_copy)
			)
			_ctx_vbox.add_child(btn)
		_ctx_vbox.add_child(HSeparator.new())

	# Universal Inspection Actions
	var inspect_btn: Button = _make_menu_btn(
		"🔎 放大检视完整卡面与译文",
		Color(0.13, 0.18, 0.26),
		Color(0.46, 0.62, 0.82),
		true
	)
	inspect_btn.pressed.connect(func() -> void:
		close_context_menu()
		open_inspector(card_id, definition_id, back_face, view_state, legal_actions)
	)
	_ctx_vbox.add_child(inspect_btn)

	if TabletopCatalog.can_player_flip(definition_id, card_id, view_state):
		var flip_lbl: String = "↻ 翻转查看正面" if back_face else "↻ 翻转查看背面"
		var flip_btn: Button = _make_menu_btn(
			flip_lbl,
			Color(0.20, 0.16, 0.26),
			Color(0.68, 0.54, 0.86),
			true
		)
		flip_btn.pressed.connect(func() -> void:
			close_context_menu()
			open_inspector(card_id, definition_id, not back_face, view_state, legal_actions)
		)
		_ctx_vbox.add_child(flip_btn)

	if place == "investigator_discard":
		var disc_btn: Button = _make_menu_btn("📚 浏览玩家弃牌堆", Color(0.14, 0.16, 0.22), Color(0.46, 0.52, 0.64), true)
		disc_btn.pressed.connect(func() -> void:
			close_context_menu()
			pile_requested.emit("investigator_discard")
		)
		_ctx_vbox.add_child(disc_btn)
	elif place == "encounter_discard":
		var edisc_btn: Button = _make_menu_btn("📚 浏览遭遇弃牌堆", Color(0.22, 0.12, 0.16), Color(0.68, 0.36, 0.44), true)
		edisc_btn.pressed.connect(func() -> void:
			close_context_menu()
			pile_requested.emit("encounter_discard")
		)
		_ctx_vbox.add_child(edisc_btn)

	var cancel_btn: Button = _make_menu_btn("关闭菜单（Esc）", Color(0.10, 0.11, 0.14), Color(0.30, 0.34, 0.40), true)
	cancel_btn.pressed.connect(close_context_menu)
	_ctx_vbox.add_child(cancel_btn)

	_ctx_catcher.visible = true
	_ctx_panel.visible = true
	_ctx_panel.reset_size()
	await get_tree().process_frame
	if not is_instance_valid(_ctx_panel) or not _ctx_panel.visible:
		return
	var vp: Vector2 = get_viewport_rect().size
	var msz: Vector2 = _ctx_panel.size
	var px: float = clampf(screen_pos.x + 8.0, 10.0, maxf(10.0, vp.x - msz.x - 10.0))
	var py: float = clampf(screen_pos.y + 6.0, 48.0, maxf(48.0, vp.y - msz.y - 10.0))
	_ctx_panel.position = Vector2(px, py)
	_ctx_panel.pivot_offset = Vector2(0.0, 0.0)
	_ctx_panel.scale = Vector2(0.92, 0.92)
	var tw: Tween = create_tween().set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	tw.tween_property(_ctx_panel, "scale", Vector2.ONE, 0.11)


## 打开居中高清卡牌检视窗（可滚动阅读长规则、可翻转双面卡、可直接触发可执行动作）
func open_inspector(
	card_id: String,
	definition_id: String,
	back_face: bool,
	view_state: Dictionary,
	legal_actions: Array = []
) -> void:
	_insp_card_id = card_id
	_insp_def_id = definition_id
	_insp_back = back_face
	_insp_view = view_state
	_insp_legal_actions = legal_actions.duplicate(true)
	_refresh_inspector_contents()
	_insp_backdrop.visible = true
	_insp_center.visible = true
	_insp_panel.pivot_offset = _insp_panel.size * 0.5
	_insp_panel.scale = Vector2(0.92, 0.92)
	var tw: Tween = create_tween().set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	tw.tween_property(_insp_panel, "scale", Vector2.ONE, 0.16)


func _refresh_inspector_contents() -> void:
	var is_land: bool = TabletopCatalog.is_landscape(_insp_def_id)
	var art_size: Vector2 = Vector2(464, 326) if is_land else Vector2(326, 456)
	_insp_art_frame.custom_minimum_size = art_size
	var tex: ImageTexture = _art_cache.get_card_texture(_insp_def_id, _insp_back) if _art_cache != null else null
	_insp_art_rect.texture = tex

	_insp_title_lbl.text = TabletopCatalog.card_title(_insp_def_id, _insp_card_id, _insp_back)
	var cls_tex: Texture2D = TabletopAssets.class_icon(TabletopCatalog.card_faction(_insp_def_id))
	_insp_class_icon.texture = cls_tex
	_insp_class_icon.visible = cls_tex != null
	var slot_raw: String = TabletopCatalog.card_slot(_insp_def_id)
	var slot_tex: Texture2D = TabletopAssets.slot_icon(slot_raw) if slot_raw != "" else null
	_insp_slot_icon.texture = slot_tex
	_insp_slot_icon.visible = slot_tex != null
	if slot_raw != "":
		_insp_slot_icon.tooltip_text = TabletopCatalog.card_slot_zh(slot_raw)
	var sub_parts: PackedStringArray = PackedStringArray()
	var sub_zh: String = TabletopCatalog.card_subtitle(_insp_def_id, _insp_back)
	var en_name: String = TabletopCatalog.card_en_title(_insp_def_id)
	if sub_zh != "":
		sub_parts.append(sub_zh)
	if en_name != "":
		sub_parts.append(en_name)
	_insp_sub_lbl.text = " · ".join(sub_parts)
	_insp_sub_lbl.visible = _insp_sub_lbl.text != ""

	var cards_dict: Dictionary = _insp_view.get("cards", {}) as Dictionary
	var cinfo: Dictionary = cards_dict.get(_insp_card_id, {}) as Dictionary
	var raw_type: String = str(cinfo.get("card_type", ""))
	var place: String = str(cinfo.get("place", ""))
	var meta_parts: PackedStringArray = PackedStringArray()
	meta_parts.append(TabletopCatalog.card_type_label(_insp_def_id, raw_type))
	if place != "":
		meta_parts.append(TabletopCatalog.zone_label(place))
	var can_flip: bool = TabletopCatalog.can_player_flip(_insp_def_id, _insp_card_id, _insp_view)
	if raw_type == "location":
		meta_parts.append("未揭示面" if _insp_back else "已揭示面")
	elif can_flip:
		meta_parts.append("背面" if _insp_back else "正面")
	if bool(cinfo.get("exhausted", false)):
		meta_parts.append("已横置")
	_insp_meta_lbl.text = " · ".join(meta_parts)

	var lines: PackedStringArray = PackedStringArray()
	var txt: String = TabletopCatalog.card_text(_insp_def_id, _insp_back)
	if txt != "":
		lines.append(txt)
	var tokens: Dictionary = cinfo.get("tokens", {}) as Dictionary
	if not tokens.is_empty():
		var tok_parts: PackedStringArray = PackedStringArray()
		for k: Variant in tokens.keys():
			var amt: int = int(tokens[k])
			if amt > 0:
				var ks: String = str(k)
				var prefix: String = ""
				if ks == "damage":
					prefix = ArkhamIcons.bb("damage", 14) + " "
				elif ks == "horror":
					prefix = ArkhamIcons.bb("horror", 14) + " "
				elif ks == "doom":
					prefix = ArkhamIcons.bb("mythos", 14) + " "
				elif ks == "clue":
					prefix = ArkhamIcons.bb("compass", 14) + " "
				tok_parts.append("%s%s ×%d" % [prefix, TabletopCatalog.resource_label(ks), amt])
		if not tok_parts.is_empty():
			lines.append("\n[color=#f2cf6b][b]当前标记：[/b]%s[/color]" % " · ".join(tok_parts))

	_insp_body_rt.text = "\n".join(lines) if not lines.is_empty() else "（无额外规则文本）"

	_insp_flip_btn.visible = can_flip
	if can_flip:
		_insp_flip_btn.text = "↻ 翻转至正面" if _insp_back else "↻ 翻转至背面"

	_clear_children(_insp_actions_flow)
	for act: Dictionary in _insp_legal_actions:
		if not bool(act.get("enabled", true)):
			continue
		var bg: Color = act.get("bg", Color(0.16, 0.34, 0.42)) as Color
		var bd: Color = act.get("border", bg.lightened(0.35)) as Color
		var btn: Button = _make_menu_btn(str(act.get("label", "执行")), bg, bd, true)
		var act_copy: Dictionary = act.duplicate(true)
		btn.pressed.connect(func() -> void:
			close_inspector()
			action_chosen.emit(act_copy)
		)
		_insp_actions_flow.add_child(btn)


## 打开牌堆浏览窗（玩家弃牌堆 / 遭遇弃牌堆 / 置于一旁 / 胜利区）
func open_pile_viewer(
	title: String,
	subtitle: String,
	card_entries: Array,
	view_state: Dictionary
) -> void:
	_pile_title_lbl.text = title
	_pile_sub_lbl.text = subtitle
	_clear_children(_pile_grid)
	_pile_empty_lbl.visible = card_entries.is_empty()

	for entry: Dictionary in card_entries:
		var cid: String = str(entry.get("card_id", ""))
		var def_id: String = str(entry.get("definition_id", ""))
		var back_f: bool = bool(entry.get("back_face", false))
		var is_land: bool = TabletopCatalog.is_landscape(def_id)
		var sz: Vector2 = Vector2(168, 120) if is_land else Vector2(114, 158)
		var cw: CardWidget = CardWidget.new()
		cw.hover_scale = 1.05
		_pile_grid.add_child(cw)
		cw.setup(cid, def_id, _art_cache, sz, back_f, true)
		cw.card_hovered.connect(func(c: String, d: String, bf: bool, r: Rect2) -> void:
			card_hovered.emit(c, d, bf, r)
		)
		cw.card_unhovered.connect(func(c: String) -> void: card_unhovered.emit(c))
		cw.card_clicked.connect(func(c: String, d: String) -> void:
			open_inspector(c, d, back_f, view_state, [])
		)
		cw.card_right_clicked.connect(func(c: String, d: String) -> void:
			open_inspector(c, d, back_f, view_state, [])
		)

	_pile_backdrop.visible = true
	_pile_center.visible = true


# =============================================================================
# UI Construction
# =============================================================================

func _build_context_menu() -> void:
	_ctx_catcher = ColorRect.new()
	_ctx_catcher.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_ctx_catcher.color = Color(0.0, 0.0, 0.0, 0.01)
	_ctx_catcher.visible = false
	_ctx_catcher.gui_input.connect(func(ev: InputEvent) -> void:
		if ev is InputEventMouseButton and (ev as InputEventMouseButton).pressed:
			close_context_menu()
			get_viewport().set_input_as_handled()
	)
	add_child(_ctx_catcher)

	_ctx_panel = PanelContainer.new()
	_ctx_panel.visible = false
	_ctx_panel.custom_minimum_size = Vector2(248, 0)
	var st: StyleBoxFlat = StyleBoxFlat.new()
	st.bg_color = Color(0.06, 0.075, 0.105, 0.97)
	st.border_color = Color(0.84, 0.68, 0.36, 0.96)
	st.set_border_width_all(2)
	st.set_corner_radius_all(10)
	st.shadow_size = 18
	st.shadow_color = Color(0.0, 0.0, 0.0, 0.78)
	st.content_margin_left = 10
	st.content_margin_right = 10
	st.content_margin_top = 8
	st.content_margin_bottom = 8
	_ctx_panel.add_theme_stylebox_override("panel", st)
	add_child(_ctx_panel)

	_ctx_vbox = VBoxContainer.new()
	_ctx_vbox.add_theme_constant_override("separation", 5)
	_ctx_panel.add_child(_ctx_vbox)


func _build_inspector_modal() -> void:
	_insp_backdrop = ColorRect.new()
	_insp_backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_insp_backdrop.color = Color(0.015, 0.022, 0.036, 0.78)
	_insp_backdrop.visible = false
	_insp_backdrop.gui_input.connect(func(ev: InputEvent) -> void:
		if ev is InputEventMouseButton and (ev as InputEventMouseButton).pressed:
			close_inspector()
			get_viewport().set_input_as_handled()
	)
	add_child(_insp_backdrop)

	_insp_center = CenterContainer.new()
	_insp_center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_insp_center.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_insp_center.visible = false
	add_child(_insp_center)

	_insp_panel = PanelContainer.new()
	_insp_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_insp_panel.custom_minimum_size = Vector2(820, 490)
	var ps: StyleBoxFlat = StyleBoxFlat.new()
	ps.bg_color = Color(0.06, 0.072, 0.10, 0.98)
	ps.border_color = Color(0.86, 0.70, 0.38, 0.96)
	ps.set_border_width_all(2)
	ps.set_corner_radius_all(12)
	ps.shadow_size = 28
	ps.shadow_color = Color(0.0, 0.0, 0.0, 0.84)
	ps.content_margin_left = 18
	ps.content_margin_right = 18
	ps.content_margin_top = 14
	ps.content_margin_bottom = 14
	_insp_panel.add_theme_stylebox_override("panel", ps)
	_insp_center.add_child(_insp_panel)

	var main_v: VBoxContainer = VBoxContainer.new()
	main_v.add_theme_constant_override("separation", 12)
	_insp_panel.add_child(main_v)

	var top_bar: HBoxContainer = HBoxContainer.new()
	top_bar.add_theme_constant_override("separation", 10)
	main_v.add_child(top_bar)

	var badge: Label = Label.new()
	badge.text = "🔎 卡牌高清检视"
	badge.add_theme_font_size_override("font_size", 14)
	badge.modulate = Color(0.94, 0.80, 0.44)
	badge.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top_bar.add_child(badge)

	_insp_flip_btn = _make_menu_btn("↻ 翻转至背面", Color(0.22, 0.17, 0.30), Color(0.72, 0.56, 0.90), true)
	_insp_flip_btn.pressed.connect(func() -> void:
		if not TabletopCatalog.can_player_flip(_insp_def_id, _insp_card_id, _insp_view):
			return
		_insp_back = not _insp_back
		var tw: Tween = create_tween().set_trans(Tween.TRANS_SINE)
		_insp_art_frame.pivot_offset = _insp_art_frame.size * 0.5
		tw.tween_property(_insp_art_frame, "scale:x", 0.04, 0.09)
		tw.tween_callback(_refresh_inspector_contents)
		tw.tween_property(_insp_art_frame, "scale:x", 1.0, 0.11)
	)
	top_bar.add_child(_insp_flip_btn)

	var close_btn: Button = _make_menu_btn("✕ 关闭 (Esc)", Color(0.20, 0.14, 0.16), Color(0.70, 0.42, 0.46), true)
	close_btn.pressed.connect(close_inspector)
	top_bar.add_child(close_btn)

	var split: HBoxContainer = HBoxContainer.new()
	split.add_theme_constant_override("separation", 18)
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	main_v.add_child(split)

	_insp_art_frame = PanelContainer.new()
	_insp_art_frame.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var afs: StyleBoxFlat = StyleBoxFlat.new()
	afs.bg_color = Color(0.08, 0.08, 0.10)
	afs.border_color = Color(0.42, 0.36, 0.24)
	afs.set_border_width_all(1)
	afs.set_corner_radius_all(10)
	_insp_art_frame.add_theme_stylebox_override("panel", afs)
	split.add_child(_insp_art_frame)

	_insp_art_rect = TextureRect.new()
	_insp_art_rect.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_insp_art_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_insp_art_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_insp_art_rect.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	_insp_art_frame.add_child(_insp_art_rect)

	var right_v: VBoxContainer = VBoxContainer.new()
	right_v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right_v.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right_v.custom_minimum_size = Vector2(360, 0)
	right_v.add_theme_constant_override("separation", 6)
	split.add_child(right_v)

	var title_row: HBoxContainer = HBoxContainer.new()
	title_row.add_theme_constant_override("separation", 8)
	right_v.add_child(title_row)

	_insp_class_icon = TabletopAssets.make_icon_rect(null, Vector2(28, 28))
	_insp_class_icon.visible = false
	title_row.add_child(_insp_class_icon)

	_insp_title_lbl = Label.new()
	_insp_title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_insp_title_lbl.add_theme_font_size_override("font_size", 22)
	_insp_title_lbl.modulate = Color(0.98, 0.90, 0.64)
	_insp_title_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	title_row.add_child(_insp_title_lbl)

	_insp_slot_icon = TabletopAssets.make_icon_rect(null, Vector2(28, 28))
	_insp_slot_icon.visible = false
	title_row.add_child(_insp_slot_icon)

	_insp_sub_lbl = Label.new()
	_insp_sub_lbl.add_theme_font_size_override("font_size", 13)
	_insp_sub_lbl.modulate = Color(0.66, 0.72, 0.78)
	_insp_sub_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	right_v.add_child(_insp_sub_lbl)

	_insp_meta_lbl = Label.new()
	_insp_meta_lbl.add_theme_font_size_override("font_size", 12)
	_insp_meta_lbl.modulate = Color(0.56, 0.84, 0.76)
	right_v.add_child(_insp_meta_lbl)

	right_v.add_child(HSeparator.new())

	_insp_body_rt = RichTextLabel.new()
	_insp_body_rt.bbcode_enabled = true
	_insp_body_rt.scroll_active = true
	_insp_body_rt.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_insp_body_rt.add_theme_font_size_override("normal_font_size", 14)
	_insp_body_rt.add_theme_font_size_override("bold_font_size", 14)
	_insp_body_rt.add_theme_font_size_override("italics_font_size", 13)
	_insp_body_rt.add_theme_color_override("default_color", Color(0.92, 0.90, 0.86))
	right_v.add_child(_insp_body_rt)

	_insp_actions_flow = HFlowContainer.new()
	_insp_actions_flow.add_theme_constant_override("h_separation", 8)
	_insp_actions_flow.add_theme_constant_override("v_separation", 6)
	right_v.add_child(_insp_actions_flow)


func _build_pile_viewer() -> void:
	_pile_backdrop = ColorRect.new()
	_pile_backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_pile_backdrop.color = Color(0.015, 0.022, 0.036, 0.76)
	_pile_backdrop.visible = false
	_pile_backdrop.gui_input.connect(func(ev: InputEvent) -> void:
		if ev is InputEventMouseButton and (ev as InputEventMouseButton).pressed:
			close_pile_viewer()
			get_viewport().set_input_as_handled()
	)
	add_child(_pile_backdrop)

	_pile_center = CenterContainer.new()
	_pile_center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_pile_center.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_pile_center.visible = false
	add_child(_pile_center)

	_pile_panel = PanelContainer.new()
	_pile_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_pile_panel.custom_minimum_size = Vector2(820, 480)
	var ps: StyleBoxFlat = StyleBoxFlat.new()
	ps.bg_color = Color(0.06, 0.072, 0.10, 0.98)
	ps.border_color = Color(0.66, 0.56, 0.36, 0.95)
	ps.set_border_width_all(2)
	ps.set_corner_radius_all(12)
	ps.shadow_size = 24
	ps.shadow_color = Color(0.0, 0.0, 0.0, 0.80)
	ps.content_margin_left = 18
	ps.content_margin_right = 18
	ps.content_margin_top = 14
	ps.content_margin_bottom = 14
	_pile_panel.add_theme_stylebox_override("panel", ps)
	_pile_center.add_child(_pile_panel)

	var v: VBoxContainer = VBoxContainer.new()
	v.add_theme_constant_override("separation", 10)
	_pile_panel.add_child(v)

	var hdr: HBoxContainer = HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 10)
	v.add_child(hdr)

	var title_v: VBoxContainer = VBoxContainer.new()
	title_v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title_v.add_theme_constant_override("separation", 2)
	hdr.add_child(title_v)

	_pile_title_lbl = Label.new()
	_pile_title_lbl.add_theme_font_size_override("font_size", 18)
	_pile_title_lbl.modulate = Color(0.96, 0.86, 0.56)
	title_v.add_child(_pile_title_lbl)

	_pile_sub_lbl = Label.new()
	_pile_sub_lbl.add_theme_font_size_override("font_size", 12)
	_pile_sub_lbl.modulate = Color(0.68, 0.74, 0.80)
	title_v.add_child(_pile_sub_lbl)

	var close_b: Button = _make_menu_btn("✕ 关闭 (Esc)", Color(0.18, 0.20, 0.26), Color(0.48, 0.54, 0.64), true)
	close_b.pressed.connect(close_pile_viewer)
	hdr.add_child(close_b)

	v.add_child(HSeparator.new())

	_pile_empty_lbl = Label.new()
	_pile_empty_lbl.text = "（此牌堆当前为空）"
	_pile_empty_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_pile_empty_lbl.add_theme_font_size_override("font_size", 14)
	_pile_empty_lbl.modulate = Color(0.60, 0.64, 0.72)
	_pile_empty_lbl.visible = false
	v.add_child(_pile_empty_lbl)

	var scroll: ScrollContainer = ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	v.add_child(scroll)

	_pile_grid = HFlowContainer.new()
	_pile_grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_pile_grid.add_theme_constant_override("h_separation", 12)
	_pile_grid.add_theme_constant_override("v_separation", 12)
	scroll.add_child(_pile_grid)


func _make_menu_btn(txt: String, bg: Color, border: Color, enabled: bool) -> Button:
	var btn: Button = Button.new()
	btn.text = txt
	btn.disabled = not enabled
	btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	btn.add_theme_font_size_override("font_size", 12)
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.set_border_width_all(1)
	s.set_corner_radius_all(7)
	s.content_margin_left = 10
	s.content_margin_right = 10
	s.content_margin_top = 6
	s.content_margin_bottom = 6
	btn.add_theme_stylebox_override("normal", s)
	var sh: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sh.bg_color = bg.lightened(0.16)
	sh.border_color = border.lightened(0.18)
	btn.add_theme_stylebox_override("hover", sh)
	var sp: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sp.bg_color = bg.darkened(0.10)
	btn.add_theme_stylebox_override("pressed", sp)
	var sd: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sd.bg_color = Color(0.10, 0.11, 0.14, 0.70)
	sd.border_color = Color(0.24, 0.26, 0.32, 0.70)
	btn.add_theme_stylebox_override("disabled", sd)
	btn.add_theme_color_override("font_color", Color(0.96, 0.94, 0.88))
	btn.add_theme_color_override("font_disabled_color", Color(0.48, 0.50, 0.56))
	return btn


func _clear_children(node: Node) -> void:
	if node == null:
		return
	for ch: Node in node.get_children():
		node.remove_child(ch)
		ch.queue_free()
