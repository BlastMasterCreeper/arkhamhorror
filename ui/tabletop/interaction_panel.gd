class_name InteractionPanel
extends Control

## 情景化 2D 卡牌交互浮层（严格实现 5 类封闭协议）：
## - 普通调查行动窗（player_window）隐藏浮层，全部行动直接映射到牌桌实体与右侧快捷栏；
## - 战役难度选择：全屏氛围封面（01104 聚集卡图 + 四档难度卡）；
## - 起手调度（mulligan_cards）：居中实拍 5 张起手牌大卡直点勾选；
## - ST.2 技能检定投入（commit_cards）：顶部半透明检定舞台（实时计算技能值 vs 难度 + 卡牌直点投入）；
## - 伤害/恐惧分摊（assign_amounts）：实拍调查员/盟友头像卡带 +/- 计数器；
## - 响应窗（response_window）：金边反应触发横幅 + 触发卡实拍图；
## - 密谋/场景剧情抉择（pick_option）：实拍密谋/场景横卡 + 剧情选项按钮；
## - 其余任意交互均有完整通用兜底，绝不死锁。

signal answer_submitted(interaction_id: String, answer_payload: Dictionary)
signal timeout_requested()
signal card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2)
signal card_unhovered(card_id: String)
signal card_right_clicked(card_id: String, definition_id: String)

var _art_cache: CardArtCache = null
var _backdrop: ColorRect
var _center_host: CenterContainer
var _top_host: MarginContainer
var _modal_panel: PanelContainer
var _modal_vbox: VBoxContainer
var _error_label: Label
var _deadline_bar: ProgressBar

var _current_request: Dictionary = {}
var _current_view: Dictionary = {}
var _deadline_total_sec: float = 0.0
var _deadline_left_sec: float = 0.0

# pick_entities state
var _selected_entities: Array[String] = []
var _pick_widgets: Dictionary = {}
var _pick_confirm_btn: Button = null
var _pick_status_label: Label = null
var _st_equation_label: RichTextLabel = null

# assign_amounts state
var _assign_values: Dictionary = {}
var _assign_value_labels: Dictionary = {}
var _assign_confirm_btn: Button = null
var _assign_status_label: Label = null


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	z_index = 90
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_build_shell()
	clear_request()


func _process(delta: float) -> void:
	if _deadline_total_sec <= 0.0 or _current_request.is_empty():
		return
	_deadline_left_sec = maxf(0.0, _deadline_left_sec - delta)
	if _deadline_bar != null:
		_deadline_bar.value = (_deadline_left_sec / _deadline_total_sec) * 100.0
	if _deadline_left_sec <= 0.0:
		_deadline_total_sec = 0.0
		timeout_requested.emit()


func bind_art_cache(cache: CardArtCache) -> void:
	_art_cache = cache


func clear_request() -> void:
	_current_request = {}
	_deadline_total_sec = 0.0
	_deadline_left_sec = 0.0
	visible = false
	_backdrop.visible = false
	_clear_children(_modal_vbox)


func show_validation_error(err_msg: String) -> void:
	if _error_label != null:
		_error_label.text = "规则校验未通过（状态已保留）：%s" % err_msg
		_error_label.visible = true


func render_request(request: Dictionary, view_state: Dictionary) -> void:
	_current_request = request.duplicate(true)
	_current_view = view_state
	_clear_children(_modal_vbox)
	_st_equation_label = null

	if request.is_empty():
		clear_request()
		return

	var payload_var: Variant = request.get("payload", {})
	if not (payload_var is Dictionary):
		clear_request()
		return
	var payload: Dictionary = payload_var as Dictionary
	var kind: String = str(payload.get("kind", ""))
	var prompt: String = str(request.get("prompt", ""))

	# Investigation player_window is handled directly on the 2D tabletop board & action dock!
	if kind == "player_window" and str(payload.get("window_kind", "")) == "investigation_action":
		visible = false
		_backdrop.visible = false
		return

	visible = true
	var is_compact_top: bool = (prompt == "commit_cards" or kind == "response_window")
	_mount_modal(is_compact_top)
	_backdrop.visible = not is_compact_top
	_backdrop.mouse_filter = Control.MOUSE_FILTER_IGNORE if is_compact_top else Control.MOUSE_FILTER_STOP

	# Deadline setup
	var deadline_var: Variant = request.get("deadline_ms", null)
	if deadline_var != null and int(deadline_var) > 0:
		_deadline_total_sec = float(int(deadline_var)) / 1000.0
		_deadline_left_sec = _deadline_total_sec
	else:
		_deadline_total_sec = 0.0

	match kind:
		"pick_option":
			if prompt == "picked_difficulty":
				_build_difficulty_cover(payload)
			else:
				_build_story_option_modal(prompt, payload)
		"pick_entities":
			if prompt == "mulligan_cards":
				_build_mulligan_modal(payload)
			elif prompt == "commit_cards":
				_build_skill_test_commit_banner(payload)
			else:
				_build_generic_pick_entities(prompt, payload)
		"assign_amounts":
			_build_assign_amounts_modal(prompt, payload)
		"response_window":
			_build_response_banner(payload)
		"player_window":
			_build_generic_window_modal(prompt, payload, false)
		_:
			_build_header_strip("待决交互", kind)


# =============================================================================
# Shell & Modal Mounting
# =============================================================================

func _build_shell() -> void:
	_backdrop = ColorRect.new()
	_backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_backdrop.color = Color(0.02, 0.03, 0.05, 0.72)
	_backdrop.visible = false
	add_child(_backdrop)

	_center_host = CenterContainer.new()
	_center_host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_center_host.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_center_host)

	_top_host = MarginContainer.new()
	_top_host.set_anchors_preset(Control.PRESET_TOP_WIDE)
	_top_host.offset_top = 56
	_top_host.add_theme_constant_override("margin_left", 240)
	_top_host.add_theme_constant_override("margin_right", 220)
	_top_host.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_top_host)

	_modal_panel = PanelContainer.new()
	_modal_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	var style: StyleBoxFlat = StyleBoxFlat.new()
	style.bg_color = Color(0.07, 0.09, 0.12, 0.96)
	style.border_color = Color(0.84, 0.68, 0.36, 0.95)
	style.set_border_width_all(2)
	style.set_corner_radius_all(12)
	style.shadow_size = 24
	style.shadow_color = Color(0.0, 0.0, 0.0, 0.78)
	style.content_margin_left = 18
	style.content_margin_right = 18
	style.content_margin_top = 14
	style.content_margin_bottom = 14
	_modal_panel.add_theme_stylebox_override("panel", style)
	_center_host.add_child(_modal_panel)

	_modal_vbox = VBoxContainer.new()
	_modal_vbox.add_theme_constant_override("separation", 10)
	_modal_panel.add_child(_modal_vbox)


func _mount_modal(top_dock: bool) -> void:
	var target_parent: Node = _top_host if top_dock else _center_host
	if _modal_panel.get_parent() != target_parent:
		_modal_panel.get_parent().remove_child(_modal_panel)
		target_parent.add_child(_modal_panel)
	_modal_panel.custom_minimum_size = Vector2(680, 0) if top_dock else Vector2(640, 0)


func _build_header_strip(badge_text: String, title_text: String, subtitle_text: String = "") -> void:
	var hdr: HBoxContainer = HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 10)
	_modal_vbox.add_child(hdr)

	var badge: PanelContainer = _make_pill_label(badge_text, Color(0.24, 0.19, 0.10), Color(0.88, 0.72, 0.36), Color(0.98, 0.86, 0.48))
	hdr.add_child(badge)

	var title_lbl: Label = Label.new()
	title_lbl.text = title_text
	title_lbl.add_theme_font_size_override("font_size", 19)
	title_lbl.modulate = Color(0.97, 0.94, 0.86)
	title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hdr.add_child(title_lbl)

	var timeout_btn: Button = _styled_button("默认 / 跳过", Color(0.18, 0.20, 0.26), Color(0.46, 0.50, 0.60))
	timeout_btn.add_theme_font_size_override("font_size", 11)
	timeout_btn.pressed.connect(func() -> void: timeout_requested.emit())
	hdr.add_child(timeout_btn)

	if subtitle_text != "":
		var sub: Label = Label.new()
		sub.text = subtitle_text
		sub.add_theme_font_size_override("font_size", 13)
		sub.modulate = Color(0.74, 0.78, 0.84)
		sub.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		_modal_vbox.add_child(sub)

	_deadline_bar = ProgressBar.new()
	_deadline_bar.custom_minimum_size = Vector2(0, 5)
	_deadline_bar.show_percentage = false
	_deadline_bar.visible = _deadline_total_sec > 0.0
	_deadline_bar.value = 100.0
	_modal_vbox.add_child(_deadline_bar)

	_error_label = Label.new()
	_error_label.add_theme_font_size_override("font_size", 12)
	_error_label.modulate = Color(0.98, 0.44, 0.40)
	_error_label.visible = false
	_error_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_modal_vbox.add_child(_error_label)


# =============================================================================
# Case A: Difficulty Selection Cover (Scenario I: The Gathering)
# =============================================================================

func _build_difficulty_cover(payload: Dictionary) -> void:
	_modal_panel.custom_minimum_size = Vector2(780, 0)
	_build_header_strip("第一幕 · 开局", "狂热者之夜 · 聚集于此（The Gathering）", "选择本局战役难度，系统将自动组装混乱袋、部署书房并发放罗兰的 5 张起手牌。")

	var split: HBoxContainer = HBoxContainer.new()
	split.add_theme_constant_override("separation", 20)
	_modal_vbox.add_child(split)

	# Left: Scenario Reference Card Art (01104)
	var cover_box: VBoxContainer = VBoxContainer.new()
	cover_box.alignment = BoxContainer.ALIGNMENT_CENTER
	cover_box.add_theme_constant_override("separation", 6)
	split.add_child(cover_box)

	var cw: CardWidget = CardWidget.new()
	cover_box.add_child(cw)
	cw.setup("c_ref", "01104", _art_cache, Vector2(210, 294), false, false)
	cw.set_visual_flags(true, Color(0.84, 0.68, 0.36), false, false)
	_wire_card_hover(cw)

	var cap: Label = Label.new()
	cap.text = "悬停查看剧本参考卡译文"
	cap.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	cap.add_theme_font_size_override("font_size", 11)
	cap.modulate = Color(0.68, 0.72, 0.78)
	cover_box.add_child(cap)

	# Right: 4 Styled Difficulty Cards
	var opts_col: VBoxContainer = VBoxContainer.new()
	opts_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	opts_col.alignment = BoxContainer.ALIGNMENT_CENTER
	opts_col.add_theme_constant_override("separation", 10)
	split.add_child(opts_col)

	var opts: Array = payload.get("options", []) as Array
	for item_var: Variant in opts:
		if not (item_var is Dictionary):
			continue
		var item: Dictionary = item_var as Dictionary
		var oid: String = str(item.get("option_id", ""))
		var enabled: bool = bool(item.get("enabled", true))
		var is_rec: bool = oid == "standard"
		var title: String = TabletopCatalog.option_label(oid, str(item.get("label", oid)))
		if is_rec:
			title += "  ★ 推荐"
		var desc: String = TabletopCatalog.difficulty_desc(oid)

		var bg: Color = Color(0.14, 0.24, 0.20) if is_rec else Color(0.11, 0.14, 0.19)
		var bd: Color = Color(0.92, 0.76, 0.38) if is_rec else Color(0.32, 0.38, 0.48)
		var card_btn: Button = _styled_button("%s\n%s" % [title, desc], bg, bd)
		card_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		card_btn.custom_minimum_size = Vector2(460, 62)
		card_btn.disabled = not enabled
		card_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "picked_option", "option_id": oid})
		)
		opts_col.add_child(card_btn)


# =============================================================================
# Case B: Opening Mulligan Modal (5 Visual Cards)
# =============================================================================

func _build_mulligan_modal(payload: Dictionary) -> void:
	_modal_panel.custom_minimum_size = Vector2(840, 0)
	_selected_entities.clear()
	_pick_widgets.clear()

	_build_header_strip(
		"起手调度",
		"检查你的 5 张起手牌（Mulligan）",
		"点击想要换掉的卡牌（标记金色「↻ 重抽」），重抽等量新牌后洗回牌堆；也可直接保留全部手牌进入第 1 回合。"
	)

	var cands: Array = payload.get("candidates", []) as Array
	var cards_row: HBoxContainer = HBoxContainer.new()
	cards_row.alignment = BoxContainer.ALIGNMENT_CENTER
	cards_row.add_theme_constant_override("separation", 14)
	_modal_vbox.add_child(cards_row)

	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	for item_var: Variant in cands:
		if not (item_var is Dictionary):
			continue
		var item: Dictionary = item_var as Dictionary
		var eid: String = str(item.get("entity_id", ""))
		var def_id: String = str(item.get("definition_id", ""))
		var cinfo: Dictionary = cards_dict.get(eid, {}) as Dictionary
		var raw_type: String = str(cinfo.get("card_type", ""))
		var cw: CardWidget = CardWidget.new()
		cw.hover_lift_px = 10.0
		cw.hover_scale = 1.04
		cards_row.add_child(cw)
		cw.setup(eid, def_id, _art_cache, Vector2(142, 198), false, true)
		cw.set_corner_badges(TabletopCatalog.card_hand_corner_badge(def_id, raw_type), Color(0.14, 0.22, 0.34, 0.94), "", Color.TRANSPARENT)
		_wire_card_hover(cw)
		cw.card_clicked.connect(func(_c: String, _d: String) -> void:
			_toggle_pick_card(eid, 0, -1, true, "↻ 重抽", Color(0.76, 0.44, 0.14, 0.96))
		)
		_pick_widgets[eid] = cw

	_pick_status_label = Label.new()
	_pick_status_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_pick_status_label.add_theme_font_size_override("font_size", 13)
	_modal_vbox.add_child(_pick_status_label)

	var footer: HBoxContainer = HBoxContainer.new()
	footer.alignment = BoxContainer.ALIGNMENT_CENTER
	footer.add_theme_constant_override("separation", 14)
	_modal_vbox.add_child(footer)

	_pick_confirm_btn = _styled_button("重抽已选卡牌", Color(0.56, 0.38, 0.14), Color(0.95, 0.78, 0.36))
	_pick_confirm_btn.custom_minimum_size = Vector2(210, 40)
	_pick_confirm_btn.pressed.connect(func() -> void:
		_emit_answer({"kind": "picked_entities", "entity_ids": _selected_entities.duplicate()})
	)
	footer.add_child(_pick_confirm_btn)

	var keep_btn: Button = _styled_button("保留全部起手牌 · 开始第 1 回合", Color(0.16, 0.44, 0.32), Color(0.46, 0.90, 0.64))
	keep_btn.custom_minimum_size = Vector2(260, 40)
	keep_btn.pressed.connect(func() -> void:
		_emit_answer({"kind": "picked_entities", "entity_ids": []})
	)
	footer.add_child(keep_btn)

	_refresh_mulligan_labels()


func _refresh_mulligan_labels() -> void:
	var cnt: int = _selected_entities.size()
	if _pick_status_label != null:
		_pick_status_label.text = ("已选择重抽 %d 张手牌" % cnt) if cnt > 0 else "未选择重抽卡牌（点击任意卡面即可标记）"
		_pick_status_label.modulate = Color(0.96, 0.82, 0.42) if cnt > 0 else Color(0.68, 0.74, 0.80)
	if _pick_confirm_btn != null:
		_pick_confirm_btn.disabled = cnt == 0
		_pick_confirm_btn.text = "重抽已选 (%d 张)" % cnt


# =============================================================================
# Case C: Skill Test ST.2 Commit Floating Theatre Banner
# =============================================================================

func _build_skill_test_commit_banner(payload: Dictionary) -> void:
	_selected_entities.clear()
	_pick_widgets.clear()

	var st_var: Variant = _current_view.get("active_skill_test", null)
	var st: Dictionary = st_var as Dictionary if st_var is Dictionary else {}
	var skill_raw: String = str(st.get("skill", "intellect"))
	var skill_name: String = TabletopCatalog.skill_zh(skill_raw)
	var src_cid: String = str(st.get("source_card_id", ""))
	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	var src_info: Dictionary = cards_dict.get(src_cid, {}) as Dictionary
	var src_def: String = str(src_info.get("definition_id", ""))
	var src_type: String = str(src_info.get("card_type", ""))
	var is_encounter_test: bool = src_def != "" and (src_type == "treachery" or src_type == "enemy")

	if is_encounter_test:
		_build_header_strip(
			"遭遇显现 · ST.2",
			"%s · %s检定" % [TabletopCatalog.card_title(src_def, src_cid), skill_name],
			"你抽到了遭遇牌「%s」，正在结算其显现检定；点击下方手牌可投入图标（悬停左侧卡面可看完整译文）。" % TabletopCatalog.card_title(src_def, src_cid)
		)
	else:
		_build_header_strip(
			"技能检定 · ST.2",
			"%s检定 · 投入手牌" % skill_name,
			"仅显示含匹配图标的手牌；投入「推理」成功调查额外发现 1 线索，投入「致命打击」成功攻击额外 +1 伤害。"
		)

	_st_equation_label = RichTextLabel.new()
	_st_equation_label.bbcode_enabled = true
	_st_equation_label.fit_content = true
	_st_equation_label.add_theme_font_size_override("normal_font_size", 16)
	_modal_vbox.add_child(_st_equation_label)

	var stage_row: HBoxContainer = HBoxContainer.new()
	stage_row.alignment = BoxContainer.ALIGNMENT_CENTER
	stage_row.add_theme_constant_override("separation", 18)
	_modal_vbox.add_child(stage_row)

	if is_encounter_test:
		var src_cw: CardWidget = CardWidget.new()
		src_cw.hover_scale = 1.05
		stage_row.add_child(src_cw)
		src_cw.setup(src_cid, src_def, _art_cache, Vector2(106, 148), false, true)
		src_cw.set_visual_flags(true, Color(0.92, 0.34, 0.44), false, false)
		src_cw.set_corner_badges("显现", Color(0.56, 0.14, 0.24, 0.96), "", Color.TRANSPARENT)
		_wire_card_hover(src_cw)

	var cands: Array = payload.get("candidates", []) as Array
	if not cands.is_empty():
		var cards_row: HFlowContainer = HFlowContainer.new()
		cards_row.alignment = FlowContainer.ALIGNMENT_CENTER
		cards_row.size_flags_horizontal = Control.SIZE_EXPAND_FILL if is_encounter_test else Control.SIZE_SHRINK_CENTER
		cards_row.add_theme_constant_override("h_separation", 10)
		cards_row.add_theme_constant_override("v_separation", 8)
		stage_row.add_child(cards_row)

		for item_var: Variant in cands:
			if not (item_var is Dictionary):
				continue
			var item: Dictionary = item_var as Dictionary
			var eid: String = str(item.get("entity_id", ""))
			var def_id: String = str(item.get("definition_id", ""))
			var cw: CardWidget = CardWidget.new()
			cw.hover_lift_px = 6.0
			cw.hover_scale = 1.05
			cards_row.add_child(cw)
			cw.setup(eid, def_id, _art_cache, Vector2(106, 148), false, true)
			var bonus_n: int = TabletopCatalog.card_skill_icon_bonus(def_id, skill_raw)
			cw.set_corner_badges("+%d" % bonus_n, Color(0.18, 0.36, 0.54, 0.94), "", Color.TRANSPARENT)
			_wire_card_hover(cw)
			cw.card_clicked.connect(func(_c: String, _d: String) -> void:
				_toggle_pick_card(eid, 0, -1, true, "✓ 已投入", Color(0.16, 0.54, 0.34, 0.96))
				_refresh_skill_test_equation()
			)
			_pick_widgets[eid] = cw

	var footer: HBoxContainer = HBoxContainer.new()
	footer.alignment = BoxContainer.ALIGNMENT_CENTER
	footer.add_theme_constant_override("separation", 12)
	_modal_vbox.add_child(footer)

	_pick_confirm_btn = _styled_button("🎲 抽取混乱标记（不投入）", Color(0.18, 0.46, 0.34), Color(0.52, 0.92, 0.68))
	_pick_confirm_btn.custom_minimum_size = Vector2(280, 38)
	_pick_confirm_btn.pressed.connect(func() -> void:
		_emit_answer({"kind": "picked_entities", "entity_ids": _selected_entities.duplicate()})
	)
	footer.add_child(_pick_confirm_btn)

	_refresh_skill_test_equation()


func _refresh_skill_test_equation() -> void:
	var st_var: Variant = _current_view.get("active_skill_test", null)
	var st: Dictionary = st_var as Dictionary if st_var is Dictionary else {}
	var skill_raw: String = str(st.get("skill", "intellect"))
	var skill_name: String = TabletopCatalog.skill_zh(skill_raw)
	var base_val: int = int(st.get("base_skill", 0))
	var diff_val: int = int(st.get("difficulty", 0))
	var commit_cards_n: int = _selected_entities.size()
	var commit_icons: int = 0
	for eid: String in _selected_entities:
		var cw: CardWidget = _pick_widgets.get(eid, null) as CardWidget
		if cw != null:
			commit_icons += TabletopCatalog.card_skill_icon_bonus(cw.definition_id, skill_raw)
	var total_val: int = base_val + commit_icons
	var diff_delta: int = total_val - diff_val
	var delta_col: String = "#7de8a2" if diff_delta >= 2 else ("#f2cf66" if diff_delta >= 0 else "#f67870")
	var sign_s: String = "+%d" % diff_delta if diff_delta >= 0 else str(diff_delta)
	var skill_icon: String = ArkhamIcons.bb(skill_raw, 18)
	if _st_equation_label != null:
		_st_equation_label.text = "[center]%s %s [b]%d[/b]  +  投入 [color=#f2d16b][b]+%d[/b][/color]  =  [b]%d[/b]   VS   难度 [b]%d[/b]   （余量 [color=%s][b]%s[/b][/color]）[/center]" % [
			skill_icon, skill_name, base_val, commit_icons, total_val, diff_val, delta_col, sign_s
		]
	if _pick_confirm_btn != null:
		if commit_cards_n > 0:
			_pick_confirm_btn.text = "🎲 投入 %d 张 (+%d) 并抽取混乱标记" % [commit_cards_n, commit_icons]
		else:
			_pick_confirm_btn.text = "🎲 不投入 · 直接抽取混乱标记"


# =============================================================================
# Case D: Assign Damage / Horror / Clues Modal (Visual Soak Portraits!)
# =============================================================================

func _build_assign_amounts_modal(prompt: String, payload: Dictionary) -> void:
	_modal_panel.custom_minimum_size = Vector2(680, 0)
	_assign_values.clear()
	_assign_value_labels.clear()

	var res_kind: String = str(payload.get("resource_kind", ""))
	var res_zh: String = TabletopCatalog.resource_label(res_kind)
	var targets: Array = payload.get("targets", []) as Array
	var optional: bool = bool(payload.get("optional", false))
	var bounds: Vector2i = _quantity_bounds(payload.get("quantity", {}), 999)
	var min_total: int = bounds.x
	var max_total: int = bounds.y

	_build_header_strip(
		"数值分摊",
		TabletopCatalog.prompt_label(prompt),
		"使用各卡牌下方的「- / +」按钮分配 %s，或点击「一键默认分配」。" % res_zh
	)

	_assign_status_label = Label.new()
	_assign_status_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_assign_status_label.add_theme_font_size_override("font_size", 14)
	_modal_vbox.add_child(_assign_status_label)

	var cards_row: HFlowContainer = HFlowContainer.new()
	cards_row.alignment = FlowContainer.ALIGNMENT_CENTER
	cards_row.add_theme_constant_override("h_separation", 18)
	cards_row.add_theme_constant_override("v_separation", 12)
	_modal_vbox.add_child(cards_row)

	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	for item_var: Variant in targets:
		if not (item_var is Dictionary):
			continue
		var t: Dictionary = item_var as Dictionary
		var tid: String = str(t.get("target_id", ""))
		var min_amt: int = int(t.get("min_amount", 0))
		var max_var: Variant = t.get("max_amount", null)
		var max_amt: int = -1 if max_var == null else int(max_var)
		_assign_values[tid] = min_amt

		var col: VBoxContainer = VBoxContainer.new()
		col.alignment = BoxContainer.ALIGNMENT_CENTER
		col.add_theme_constant_override("separation", 6)
		cards_row.add_child(col)

		var cinfo: Dictionary = cards_dict.get(tid, {}) as Dictionary
		var def_id: String = str(cinfo.get("definition_id", ""))
		var is_land: bool = TabletopCatalog.is_landscape(def_id)
		var csize: Vector2 = Vector2(180, 126) if is_land else Vector2(114, 158)
		var cw: CardWidget = CardWidget.new()
		col.add_child(cw)
		cw.setup(tid, def_id, _art_cache, csize, false, true)
		var cap_tag: String = "无上限" if max_amt < 0 else "最多 %d" % max_amt
		cw.set_corner_badges("", Color.TRANSPARENT, cap_tag, Color(0.46, 0.16, 0.22, 0.94))
		_wire_card_hover(cw)

		var ctrl_row: HBoxContainer = HBoxContainer.new()
		ctrl_row.alignment = BoxContainer.ALIGNMENT_CENTER
		ctrl_row.add_theme_constant_override("separation", 8)
		col.add_child(ctrl_row)

		var dec_btn: Button = _styled_button(" − ", Color(0.22, 0.24, 0.30), Color(0.50, 0.54, 0.64))
		dec_btn.pressed.connect(_adjust_assign.bind(tid, -1, min_amt, max_amt, res_kind, min_total, max_total, optional))
		ctrl_row.add_child(dec_btn)

		var kind_icon_name: String = "damage" if res_kind == "damage" else ("horror" if res_kind == "horror" else "")
		if kind_icon_name != "":
			var ic_col: Color = Color(0.98, 0.56, 0.50) if res_kind == "damage" else Color(0.76, 0.60, 0.98)
			ctrl_row.add_child(ArkhamIcons.make_icon_label(kind_icon_name, 18, ic_col))

		var val_lbl: Label = Label.new()
		val_lbl.custom_minimum_size = Vector2(38, 0)
		val_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		val_lbl.add_theme_font_size_override("font_size", 18)
		val_lbl.modulate = Color(0.98, 0.56, 0.50) if res_kind == "damage" else Color(0.76, 0.60, 0.98)
		val_lbl.text = str(min_amt)
		ctrl_row.add_child(val_lbl)
		_assign_value_labels[tid] = val_lbl

		var inc_btn: Button = _styled_button(" + ", Color(0.48, 0.18, 0.20), Color(0.92, 0.44, 0.42))
		inc_btn.pressed.connect(_adjust_assign.bind(tid, 1, min_amt, max_amt, res_kind, min_total, max_total, optional))
		ctrl_row.add_child(inc_btn)

	var footer: HBoxContainer = HBoxContainer.new()
	footer.alignment = BoxContainer.ALIGNMENT_CENTER
	footer.add_theme_constant_override("separation", 12)
	_modal_vbox.add_child(footer)

	_assign_confirm_btn = _styled_button("确认分配", Color(0.16, 0.46, 0.34), Color(0.48, 0.90, 0.66))
	_assign_confirm_btn.custom_minimum_size = Vector2(180, 38)
	_assign_confirm_btn.pressed.connect(func() -> void:
		var out: Dictionary = {}
		for k: Variant in _assign_values.keys():
			var amt: int = int(_assign_values[k])
			if amt > 0:
				out[str(k)] = amt
		_emit_answer({"kind": "assigned_amounts", "allocations": out})
	)
	footer.add_child(_assign_confirm_btn)

	var greedy_btn: Button = _styled_button("一键默认分配", Color(0.24, 0.28, 0.38), Color(0.58, 0.66, 0.80))
	greedy_btn.custom_minimum_size = Vector2(160, 38)
	greedy_btn.pressed.connect(func() -> void:
		_fill_assign_greedy(targets, min_total)
		_update_assign_status(res_kind, min_total, max_total, optional)
	)
	footer.add_child(greedy_btn)

	if optional or min_total == 0:
		var skip_btn: Button = _styled_button("跳过（分配 0）", Color(0.18, 0.20, 0.26), Color(0.46, 0.50, 0.60))
		skip_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "assigned_amounts", "allocations": {}})
		)
		footer.add_child(skip_btn)

	_update_assign_status(res_kind, min_total, max_total, optional)


# =============================================================================
# Case E: Response Window Floating Banner (Triggering Card Art + Instant Fire!)
# =============================================================================

func _build_response_banner(payload: Dictionary) -> void:
	var timing: String = TabletopCatalog.timing_label(str(payload.get("timing_label", "")))
	_build_header_strip("⚡ 响应时点", timing, "以下卡牌满足触发条件，是否立即发动？")

	var entries: Array = payload.get("entries", []) as Array
	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	var row: HFlowContainer = HFlowContainer.new()
	row.alignment = FlowContainer.ALIGNMENT_CENTER
	row.add_theme_constant_override("h_separation", 14)
	row.add_theme_constant_override("v_separation", 10)
	_modal_vbox.add_child(row)

	for item_var: Variant in entries:
		if not (item_var is Dictionary):
			continue
		var entry: Dictionary = item_var as Dictionary
		var eid: String = str(entry.get("entry_id", ""))
		var cid: String = str(entry.get("card_id", ""))
		var ab_id: String = str(entry.get("ability_id", ""))
		var enabled: bool = bool(entry.get("enabled", true))
		var cinfo: Dictionary = cards_dict.get(cid, {}) as Dictionary
		var def_id: String = str(cinfo.get("definition_id", ""))

		var item_box: HBoxContainer = HBoxContainer.new()
		item_box.add_theme_constant_override("separation", 10)
		row.add_child(item_box)

		if def_id != "":
			var is_land: bool = TabletopCatalog.is_landscape(def_id)
			var cw: CardWidget = CardWidget.new()
			item_box.add_child(cw)
			cw.setup(cid, def_id, _art_cache, Vector2(138, 98) if is_land else Vector2(82, 114), false, false)
			cw.set_visual_flags(enabled, Color(0.96, 0.80, 0.32), false, false)
			_wire_card_hover(cw)

		var title: String = TabletopCatalog.ability_label(ab_id, cid, _current_view, str(entry.get("label", eid)))
		var btn: Button = _styled_button("⚡ 发动\n%s" % title, Color(0.48, 0.36, 0.12), Color(0.96, 0.80, 0.34))
		btn.disabled = not enabled
		btn.custom_minimum_size = Vector2(260, 68)
		btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "response_window_choice", "entry_id": eid})
		)
		item_box.add_child(btn)

	if bool(payload.get("can_pass", true)):
		var footer: HBoxContainer = HBoxContainer.new()
		footer.alignment = BoxContainer.ALIGNMENT_CENTER
		_modal_vbox.add_child(footer)
		var pass_btn: Button = _styled_button("放弃响应（Pass）", Color(0.18, 0.20, 0.26), Color(0.48, 0.52, 0.62))
		pass_btn.custom_minimum_size = Vector2(180, 34)
		pass_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "response_window_choice", "entry_id": null})
		)
		footer.add_child(pass_btn)


# =============================================================================
# Case F: Story Choice Modal (Agenda 1a / Act 3a R1-R2 / Generic PickOption)
# =============================================================================

func _build_story_option_modal(prompt: String, payload: Dictionary) -> void:
	_modal_panel.custom_minimum_size = Vector2(720, 0)
	_build_header_strip("剧情抉择", TabletopCatalog.prompt_label(prompt), "请根据当前局势做出决定：")

	var split: HBoxContainer = HBoxContainer.new()
	split.add_theme_constant_override("separation", 18)
	_modal_vbox.add_child(split)

	# Show contextual Agenda or Act artwork when relevant!
	var art_card_id: String = ""
	var art_def_id: String = ""
	var art_back: bool = true
	if prompt == "agenda_choice":
		art_card_id = str(_current_view.get("current_agenda_id", "c_agenda1"))
		art_def_id = "01105"
	elif prompt == "res_choice":
		art_card_id = str(_current_view.get("current_act_id", "c_act3"))
		art_def_id = "01110"

	if art_def_id != "":
		var cw: CardWidget = CardWidget.new()
		split.add_child(cw)
		cw.setup(art_card_id, art_def_id, _art_cache, Vector2(280, 198), art_back, false)
		cw.set_visual_flags(true, Color(0.84, 0.64, 0.34), false, false)
		_wire_card_hover(cw)

	var opts_col: VBoxContainer = VBoxContainer.new()
	opts_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	opts_col.alignment = BoxContainer.ALIGNMENT_CENTER
	opts_col.add_theme_constant_override("separation", 10)
	split.add_child(opts_col)

	var opts: Array = payload.get("options", []) as Array
	var default_id: String = str(payload.get("default_option_id", ""))
	for item_var: Variant in opts:
		if not (item_var is Dictionary):
			continue
		var item: Dictionary = item_var as Dictionary
		var oid: String = str(item.get("option_id", ""))
		var enabled: bool = bool(item.get("enabled", true))
		var label: String = TabletopCatalog.option_label(oid, str(item.get("label", oid)))
		if oid == default_id and oid != "":
			label += "  ★ 默认"
		var btn: Button = _styled_button(label, Color(0.14, 0.18, 0.25), Color(0.76, 0.62, 0.36))
		btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		btn.custom_minimum_size = Vector2(340, 48)
		btn.disabled = not enabled
		btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "picked_option", "option_id": oid})
		)
		opts_col.add_child(btn)

	if bool(payload.get("optional", false)):
		var skip_btn: Button = _styled_button("跳过（不选择）", Color(0.18, 0.20, 0.26), Color(0.46, 0.50, 0.60))
		skip_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "picked_option", "option_id": null})
		)
		opts_col.add_child(skip_btn)


# =============================================================================
# Generic Fallbacks (pick_entities & non-investigation player_window)
# =============================================================================

func _build_generic_pick_entities(prompt: String, payload: Dictionary) -> void:
	_selected_entities.clear()
	_pick_widgets.clear()
	var cands: Array = payload.get("candidates", []) as Array
	var optional: bool = bool(payload.get("optional", false))
	var bounds: Vector2i = _quantity_bounds(payload.get("quantity", {}), cands.size())
	var min_n: int = bounds.x
	var max_n: int = bounds.y

	var sub_txt: String = "请点击要选择的卡牌实体："
	if prompt == "slot_exact_cover":
		sub_txt = "槽位已满 · 请选择最少需要弃置的支援牌以腾出对应槽位："
	elif prompt == "discard_to_limit":
		sub_txt = "维持阶段手牌超过 8 张上限 · 请选择要弃置的多余手牌："
	_build_header_strip("目标选择", TabletopCatalog.prompt_label(prompt), sub_txt)

	var row: HFlowContainer = HFlowContainer.new()
	row.alignment = FlowContainer.ALIGNMENT_CENTER
	row.add_theme_constant_override("h_separation", 12)
	row.add_theme_constant_override("v_separation", 10)
	_modal_vbox.add_child(row)

	for item_var: Variant in cands:
		if not (item_var is Dictionary):
			continue
		var item: Dictionary = item_var as Dictionary
		var eid: String = str(item.get("entity_id", ""))
		var def_id: String = str(item.get("definition_id", ""))
		var cw: CardWidget = CardWidget.new()
		cw.hover_lift_px = 6.0
		row.add_child(cw)
		cw.setup(eid, def_id, _art_cache, Vector2(124, 174), false, true)
		_wire_card_hover(cw)
		cw.card_clicked.connect(func(_c: String, _d: String) -> void:
			_toggle_pick_card(eid, min_n, max_n, optional, "✓ 已选", Color(0.18, 0.54, 0.36, 0.96))
		)
		_pick_widgets[eid] = cw

	_pick_status_label = Label.new()
	_pick_status_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_modal_vbox.add_child(_pick_status_label)

	var footer: HBoxContainer = HBoxContainer.new()
	footer.alignment = BoxContainer.ALIGNMENT_CENTER
	footer.add_theme_constant_override("separation", 12)
	_modal_vbox.add_child(footer)

	_pick_confirm_btn = _styled_button("确认选择", Color(0.16, 0.46, 0.34), Color(0.48, 0.90, 0.66))
	_pick_confirm_btn.pressed.connect(func() -> void:
		_emit_answer({"kind": "picked_entities", "entity_ids": _selected_entities.duplicate()})
	)
	footer.add_child(_pick_confirm_btn)

	if optional or min_n == 0:
		var skip_btn: Button = _styled_button("跳过（不选）", Color(0.18, 0.20, 0.26), Color(0.46, 0.50, 0.60))
		skip_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "picked_entities", "entity_ids": []})
		)
		footer.add_child(skip_btn)

	_update_generic_pick_status(min_n, max_n, optional)


func _build_generic_window_modal(prompt: String, payload: Dictionary, is_response: bool) -> void:
	_build_header_strip("快速窗口", TabletopCatalog.prompt_label(prompt), "选择要发动的能力或结束窗口：")
	var ans_kind: String = "response_window_choice" if is_response else "player_window_choice"
	var entries: Array = payload.get("entries", []) as Array
	for item_var: Variant in entries:
		if not (item_var is Dictionary):
			continue
		var entry: Dictionary = item_var as Dictionary
		var eid: String = str(entry.get("entry_id", ""))
		var title: String = TabletopCatalog.ability_label(
			str(entry.get("ability_id", "")),
			str(entry.get("card_id", "")),
			_current_view,
			str(entry.get("label", eid))
		)
		var btn: Button = _styled_button(title, Color(0.16, 0.22, 0.30), Color(0.56, 0.72, 0.88))
		btn.disabled = not bool(entry.get("enabled", true))
		btn.pressed.connect(func() -> void: _emit_answer({"kind": ans_kind, "entry_id": eid}))
		_modal_vbox.add_child(btn)
	if bool(payload.get("can_pass", true)):
		var pass_btn: Button = _styled_button("结束窗口（Pass）", Color(0.18, 0.20, 0.26), Color(0.48, 0.52, 0.62))
		pass_btn.pressed.connect(func() -> void: _emit_answer({"kind": ans_kind, "entry_id": null}))
		_modal_vbox.add_child(pass_btn)


# =============================================================================
# Shared Pick / Assign State Helpers
# =============================================================================

func _toggle_pick_card(eid: String, min_n: int, max_n: int, optional: bool, tag_text: String, tag_col: Color) -> void:
	var cw: CardWidget = _pick_widgets.get(eid, null) as CardWidget
	var prompt_s: String = str(_current_request.get("prompt", ""))
	var st_var: Variant = _current_view.get("active_skill_test", null)
	var test_skill: String = str((st_var as Dictionary).get("skill", "intellect")) if st_var is Dictionary else "intellect"
	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	var c_info: Dictionary = cards_dict.get(eid, {}) as Dictionary
	var raw_type: String = str(c_info.get("card_type", ""))
	if _selected_entities.has(eid):
		_selected_entities.erase(eid)
		if cw != null:
			cw.set_visual_flags(false, Color.WHITE, false, false)
			var def_id: String = cw.definition_id
			var tl: String = ("+%d" % TabletopCatalog.card_skill_icon_bonus(def_id, test_skill)) if prompt_s == "commit_cards" else TabletopCatalog.card_hand_corner_badge(def_id, raw_type)
			cw.set_corner_badges(tl, Color(0.14, 0.22, 0.34, 0.94), "", Color.TRANSPARENT)
	else:
		if max_n > 0 and _selected_entities.size() >= max_n:
			return
		_selected_entities.append(eid)
		if cw != null:
			cw.set_visual_flags(true, Color(0.98, 0.84, 0.32), true, false)
			var def_id: String = cw.definition_id
			var tl: String = ("+%d" % TabletopCatalog.card_skill_icon_bonus(def_id, test_skill)) if prompt_s == "commit_cards" else TabletopCatalog.card_hand_corner_badge(def_id, raw_type)
			cw.set_corner_badges(tl, Color(0.14, 0.22, 0.34, 0.94), tag_text, tag_col)

	var p: String = str(_current_request.get("prompt", ""))
	if p == "mulligan_cards":
		_refresh_mulligan_labels()
	elif p != "commit_cards":
		_update_generic_pick_status(min_n, max_n, optional)


func _update_generic_pick_status(min_n: int, max_n: int, optional: bool) -> void:
	var count: int = _selected_entities.size()
	var max_txt: String = "不限" if max_n < 0 else str(max_n)
	var valid: bool = (count == 0 and (optional or min_n == 0)) or (count >= min_n and (max_n < 0 or count <= max_n))
	if _pick_status_label != null:
		_pick_status_label.text = "已选 %d 项 · 要求 %d ~ %s" % [count, min_n, max_txt]
		_pick_status_label.modulate = Color(0.56, 0.92, 0.66) if valid else Color(0.96, 0.78, 0.40)
	if _pick_confirm_btn != null:
		_pick_confirm_btn.disabled = not valid


func _adjust_assign(
	tid: String,
	delta: int,
	min_amt: int,
	max_amt: int,
	res_kind: String,
	min_total: int,
	max_total: int,
	optional: bool
) -> void:
	var cur: int = int(_assign_values.get(tid, 0))
	var next: int = maxi(min_amt, cur + delta)
	if max_amt >= 0:
		next = mini(max_amt, next)
	_assign_values[tid] = next
	var lbl_var: Variant = _assign_value_labels.get(tid, null)
	if lbl_var is Label:
		(lbl_var as Label).text = str(next)
	_update_assign_status(res_kind, min_total, max_total, optional)


func _fill_assign_greedy(targets: Array, target_total: int) -> void:
	var assigned: int = 0
	for item_var: Variant in targets:
		if not (item_var is Dictionary):
			continue
		var t: Dictionary = item_var as Dictionary
		var tid: String = str(t.get("target_id", ""))
		var min_amt: int = int(t.get("min_amount", 0))
		_assign_values[tid] = min_amt
		assigned += min_amt
	for item_var: Variant in targets:
		if assigned >= target_total:
			break
		if not (item_var is Dictionary):
			continue
		var t: Dictionary = item_var as Dictionary
		var tid: String = str(t.get("target_id", ""))
		var cur: int = int(_assign_values.get(tid, 0))
		var max_var: Variant = t.get("max_amount", null)
		var cap_rem: int = (target_total - assigned) if max_var == null else maxi(0, int(max_var) - cur)
		var take: int = mini(target_total - assigned, cap_rem)
		_assign_values[tid] = cur + take
		assigned += take
	for k: Variant in _assign_values.keys():
		var lbl_var: Variant = _assign_value_labels.get(k, null)
		if lbl_var is Label:
			(lbl_var as Label).text = str(int(_assign_values[k]))


func _update_assign_status(res_kind: String, min_total: int, max_total: int, optional: bool) -> void:
	var total: int = 0
	for v: Variant in _assign_values.values():
		total += int(v)
	var kind_zh: String = TabletopCatalog.resource_label(res_kind)
	var target_str: String = str(min_total) if min_total == max_total else "%d ~ %d" % [min_total, max_total]
	var valid: bool = (total == 0 and (optional or min_total == 0)) or (total >= min_total and (max_total < 0 or total <= max_total))
	if _assign_status_label != null:
		_assign_status_label.text = "待分配 %s：已分配 %d / 目标 %s" % [kind_zh, total, target_str]
		_assign_status_label.modulate = Color(0.56, 0.92, 0.66) if valid else Color(0.96, 0.78, 0.40)
	if _assign_confirm_btn != null:
		_assign_confirm_btn.disabled = not valid


func _wire_card_hover(cw: CardWidget) -> void:
	cw.card_hovered.connect(func(cid: String, did: String, bf: bool, rect: Rect2) -> void:
		card_hovered.emit(cid, did, bf, rect)
	)
	cw.card_unhovered.connect(func(cid: String) -> void: card_unhovered.emit(cid))
	cw.card_right_clicked.connect(func(cid: String, did: String) -> void: card_right_clicked.emit(cid, did))


func _emit_answer(answer_payload: Dictionary) -> void:
	var iid: String = str(_current_request.get("interaction_id", ""))
	if iid == "":
		return
	answer_submitted.emit(iid, answer_payload)


func _quantity_bounds(qty_var: Variant, avail: int) -> Vector2i:
	if not (qty_var is Dictionary):
		return Vector2i(1, 1)
	var q: Dictionary = qty_var as Dictionary
	if q.has("exact"):
		var ex: int = mini(int(q["exact"]), avail)
		return Vector2i(ex, ex)
	if q.has("range") and q["range"] is Dictionary:
		var r: Dictionary = q["range"] as Dictionary
		var min_n: int = int(r.get("min", 0))
		var max_var: Variant = r.get("max", null)
		var max_n: int = -1 if max_var == null else int(max_var)
		return Vector2i(min_n, max_n)
	return Vector2i(1, 1)


func _styled_button(text_str: String, bg: Color, border: Color) -> Button:
	var btn: Button = Button.new()
	btn.text = text_str
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.set_border_width_all(1)
	s.set_corner_radius_all(8)
	s.content_margin_left = 14
	s.content_margin_right = 14
	s.content_margin_top = 8
	s.content_margin_bottom = 8
	btn.add_theme_stylebox_override("normal", s)
	var sh: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sh.bg_color = bg.lightened(0.14)
	sh.border_color = border.lightened(0.18)
	btn.add_theme_stylebox_override("hover", sh)
	var sp: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sp.bg_color = bg.darkened(0.10)
	btn.add_theme_stylebox_override("pressed", sp)
	var sd: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sd.bg_color = Color(0.12, 0.13, 0.16, 0.72)
	sd.border_color = Color(0.26, 0.28, 0.34, 0.72)
	btn.add_theme_stylebox_override("disabled", sd)
	btn.add_theme_color_override("font_color", Color(0.96, 0.94, 0.88))
	btn.add_theme_color_override("font_disabled_color", Color(0.50, 0.52, 0.58))
	return btn


func _make_pill_label(txt: String, bg: Color, border: Color, fg: Color) -> PanelContainer:
	var p: PanelContainer = PanelContainer.new()
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.set_border_width_all(1)
	s.set_corner_radius_all(10)
	s.content_margin_left = 10
	s.content_margin_right = 10
	s.content_margin_top = 3
	s.content_margin_bottom = 3
	p.add_theme_stylebox_override("panel", s)
	var l: Label = Label.new()
	l.text = txt
	l.add_theme_font_size_override("font_size", 12)
	l.modulate = fg
	p.add_child(l)
	return p


func _clear_children(node: Node) -> void:
	if node == null:
		return
	for child: Node in node.get_children():
		node.remove_child(child)
		child.queue_free()
