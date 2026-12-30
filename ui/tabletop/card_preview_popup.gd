class_name CardPreviewPopup
extends Control

## MTG Arena / LoR 风格悬浮高清卡图预览：
## 全屏顶层非阻塞（MOUSE_FILTER_IGNORE），展示完整英文卡图 + 伴随中文规则译文与实时标记。

var _art_cache: CardArtCache = null
var _root_panel: PanelContainer
var _hbox: HBoxContainer
var _art_frame: PanelContainer
var _art_rect: TextureRect
var _info_panel: PanelContainer
var _class_icon: TextureRect
var _slot_icon: TextureRect
var _title_lbl: Label
var _en_lbl: Label
var _meta_lbl: Label
var _body_lbl: RichTextLabel
var _hint_lbl: Label

var _current_card_id: String = ""
var _current_def_id: String = ""
var _current_back: bool = false


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	z_index = 200
	visible = false
	_build()


func bind_art_cache(cache: CardArtCache) -> void:
	_art_cache = cache


func show_preview(
	card_id: String,
	definition_id: String,
	back_face: bool,
	anchor_rect: Rect2,
	view_state: Dictionary
) -> void:
	if definition_id == "":
		hide_preview()
		return
	_current_card_id = card_id
	_current_def_id = definition_id
	_current_back = back_face

	var is_land: bool = TabletopCatalog.is_landscape(definition_id)
	var art_size: Vector2 = Vector2(396, 278) if is_land else Vector2(296, 414)
	var info_w: float = 456.0 if is_land else 442.0
	_art_frame.custom_minimum_size = art_size
	_info_panel.custom_minimum_size = Vector2(info_w, art_size.y)
	_en_lbl.custom_minimum_size = Vector2(info_w - 28.0, 0)
	_meta_lbl.custom_minimum_size = Vector2(info_w - 28.0, 0)
	_body_lbl.custom_minimum_size = Vector2(info_w - 28.0, 0)
	_root_panel.custom_minimum_size = Vector2(art_size.x + info_w + 36.0, art_size.y + 22.0)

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
	var can_flip: bool = TabletopCatalog.can_player_flip(definition_id, card_id, view_state)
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

	var body_lines: PackedStringArray = PackedStringArray()
	var txt: String = TabletopCatalog.card_text(definition_id, back_face, 20)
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
					icon_prefix = ArkhamIcons.bb("damage", 17) + " "
				elif ks == "horror":
					icon_prefix = ArkhamIcons.bb("horror", 17) + " "
				elif ks == "doom":
					icon_prefix = ArkhamIcons.bb("mythos", 17) + " "
				elif ks == "clue":
					icon_prefix = ArkhamIcons.bb("compass", 17) + " "
				tok_parts.append("%s%s ×%d" % [icon_prefix, TabletopCatalog.resource_label(ks), amt])
		if not tok_parts.is_empty():
			body_lines.append("\n[color=#f2d16b][b]当前标记：[/b]%s[/color]" % " · ".join(tok_parts))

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

	# Smart placement: try right of anchor, else left of anchor, strictly clamped & pixel-snapped!
	var px: float = anchor_rect.end.x + 14.0
	if px + total_w > vp.x - 12.0:
		px = anchor_rect.position.x - total_w - 14.0
	if px < 12.0:
		px = clampf((vp.x - total_w) * 0.5, 12.0, maxf(12.0, vp.x - total_w - 12.0))
	var py: float = anchor_rect.position.y + (anchor_rect.size.y - total_h) * 0.5
	py = clampf(py, 54.0, maxf(54.0, vp.y - total_h - 16.0))
	_root_panel.position = Vector2(roundf(px), roundf(py))


func toggle_face_if_visible(view_state: Dictionary) -> void:
	if not visible or _current_def_id == "" or not TabletopCatalog.can_player_flip(_current_def_id, _current_card_id, view_state):
		return
	var cur_rect: Rect2 = Rect2(_root_panel.position, Vector2(10, 10))
	show_preview(_current_card_id, _current_def_id, not _current_back, cur_rect, view_state)


func hide_preview(card_id: String = "") -> void:
	if card_id != "" and card_id != _current_card_id:
		return
	visible = false
	_current_card_id = ""


func _build() -> void:
	_root_panel = PanelContainer.new()
	_root_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var rs: StyleBoxFlat = StyleBoxFlat.new()
	rs.bg_color = Color(0.06, 0.07, 0.10, 0.96)
	rs.border_color = Color(0.82, 0.68, 0.38, 0.92)
	rs.set_border_width_all(2)
	rs.set_corner_radius_all(10)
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
