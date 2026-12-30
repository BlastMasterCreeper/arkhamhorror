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
signal auto_dwell_showcased(card_id: String)
signal card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2)
signal card_unhovered(card_id: String)
signal card_right_clicked(card_id: String, definition_id: String)
signal card_right_clicked_at(card_id: String, definition_id: String, back_face: bool, screen_pos: Vector2)

var _art_cache: CardArtCache = null
var _right_safe_margin: float = 0.0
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

# Automatic non-click dwell showcase state (Encounter Reveal, Chaos Token Reveal & Phase Banners)
var _auto_dwell_total: float = 0.0
var _auto_dwell_left: float = 0.0
var _auto_dwell_option_id: String = ""
var _auto_dwell_card_id: String = ""
var _auto_dwell_finishing: bool = false
var _auto_dwell_bar: ProgressBar = null
var _auto_dwell_hint: Label = null
var _auto_dwell_hover_paused: bool = false
var _auto_dwell_hover_enabled: bool = true
var _auto_dwell_pause_target: Control = null
var _auto_dwell_open_mouse: Vector2 = Vector2.ZERO
var _auto_dwell_mouse_moved: bool = false
var _auto_dwell_tween: Tween = null
var _auto_dwell_seq: int = 0
var _default_panel_style: StyleBoxFlat = null

# 2-step armed option confirmation state (zero accidental 1-click triggers!)
var _armed_option_key: String = ""
var _armed_option_payload: Dictionary = {}
var _armed_option_label: String = ""
var _armed_option_buttons: Dictionary = {}
var _armed_confirm_btn: Button = null

# pick_entities state
var _selected_entities: Array[String] = []
var _pick_widgets: Dictionary = {}
var _pick_confirm_btn: Button = null
var _pick_status_label: Label = null
var _st_equation_label: RichTextLabel = null
var _st_detail_label: RichTextLabel = null

# assign_amounts state
var _assign_values: Dictionary = {}
var _assign_value_labels: Dictionary = {}
var _assign_bounds: Dictionary = {}
var _assign_inc_buttons: Dictionary = {}
var _assign_dec_buttons: Dictionary = {}
var _assign_group_totals: Dictionary = {}
var _assign_group_status_labels: Dictionary = {}
var _assign_confirm_btn: Button = null
var _assign_status_label: Label = null


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	z_index = 90
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_build_shell()
	clear_request()


func _unhandled_input(event: InputEvent) -> void:
	if not visible or _current_request.is_empty():
		return
	# Keyboard early-skip (Space/Enter/Esc) during any auto-dwell showcase or phase banner
	if event is InputEventKey:
		var kev: InputEventKey = event as InputEventKey
		if kev.pressed and not kev.echo and kev.keycode in [KEY_SPACE, KEY_ENTER, KEY_KP_ENTER, KEY_ESCAPE]:
			if _auto_dwell_total > 0.0 and not _auto_dwell_finishing:
				_finish_auto_dwell(true)
				get_viewport().set_input_as_handled()


func _process(delta: float) -> void:
	if _auto_dwell_total > 0.0 and not _current_request.is_empty() and not _auto_dwell_finishing:
		var hovered: bool = false
		# Only pause when explicitly hovering the card art itself — NEVER freeze when moving mouse to "立即继续"!
		if _auto_dwell_hover_enabled and _auto_dwell_pause_target != null and is_instance_valid(_auto_dwell_pause_target):
			var mpos: Vector2 = get_viewport().get_mouse_position()
			if not _auto_dwell_mouse_moved and mpos.distance_to(_auto_dwell_open_mouse) > 14.0:
				_auto_dwell_mouse_moved = true
			hovered = _auto_dwell_mouse_moved and _auto_dwell_pause_target.get_global_rect().has_point(mpos)
		if hovered != _auto_dwell_hover_paused:
			_auto_dwell_hover_paused = hovered
			if _auto_dwell_hint != null:
				_auto_dwell_hint.text = "悬停卡图暂留中 · 移开继续或点右侧按钮提前结束" if hovered else "展示中 · 即将自动继续（悬停卡图可暂留，点右侧立即继续）"
				_auto_dwell_hint.modulate = Color(0.96, 0.84, 0.44) if hovered else Color(0.70, 0.78, 0.86)
		if not _auto_dwell_hover_paused:
			_auto_dwell_left = maxf(0.0, _auto_dwell_left - delta)
			if _auto_dwell_bar != null:
				_auto_dwell_bar.value = (_auto_dwell_left / _auto_dwell_total) * 100.0
			if _auto_dwell_left <= 0.0:
				_finish_auto_dwell(false)
		return
	if _deadline_total_sec <= 0.0 or _current_request.is_empty():
		return
	_deadline_left_sec = maxf(0.0, _deadline_left_sec - delta)
	if _deadline_bar != null:
		_deadline_bar.value = (_deadline_left_sec / _deadline_total_sec) * 100.0
	if _deadline_left_sec <= 0.0:
		_deadline_total_sec = 0.0
		timeout_requested.emit()


func _kill_auto_dwell() -> void:
	_auto_dwell_seq += 1
	if _auto_dwell_tween != null and _auto_dwell_tween.is_valid():
		_auto_dwell_tween.kill()
	_auto_dwell_tween = null
	_auto_dwell_total = 0.0
	_auto_dwell_left = 0.0
	_auto_dwell_option_id = ""
	_auto_dwell_card_id = ""
	_auto_dwell_finishing = false
	_auto_dwell_hover_paused = false
	_auto_dwell_hover_enabled = true
	_auto_dwell_pause_target = null
	_auto_dwell_mouse_moved = false
	_auto_dwell_bar = null
	_auto_dwell_hint = null
	_armed_option_key = ""
	_armed_option_payload = {}
	_armed_option_label = ""
	_armed_option_buttons.clear()
	_armed_confirm_btn = null
	if _modal_panel != null:
		_modal_panel.modulate.a = 1.0


func _finish_auto_dwell(instant: bool = false) -> void:
	if _auto_dwell_finishing or _auto_dwell_option_id == "":
		return
	_auto_dwell_finishing = true
	var seq: int = _auto_dwell_seq
	var opt_id: String = _auto_dwell_option_id
	var cid: String = _auto_dwell_card_id
	var iid: String = str(_current_request.get("interaction_id", ""))
	if cid != "":
		auto_dwell_showcased.emit(cid)
	if _auto_dwell_tween != null and _auto_dwell_tween.is_valid():
		_auto_dwell_tween.kill()
	var fade_dur: float = 0.06 if instant else 0.18
	_auto_dwell_tween = create_tween().set_trans(Tween.TRANS_SINE).set_ease(Tween.EASE_IN)
	_auto_dwell_tween.tween_property(_modal_panel, "modulate:a", 0.0, fade_dur)
	_auto_dwell_tween.tween_callback(func() -> void:
		if seq != _auto_dwell_seq:
			return
		_auto_dwell_tween = null
		if is_instance_valid(_modal_panel):
			_modal_panel.modulate.a = 1.0
		_auto_dwell_total = 0.0
		_auto_dwell_left = 0.0
		_auto_dwell_option_id = ""
		_auto_dwell_card_id = ""
		_auto_dwell_finishing = false
		if iid != "" and str(_current_request.get("interaction_id", "")) == iid:
			answer_submitted.emit(iid, {"kind": "picked_option", "option_id": opt_id})
	)


func is_blocking_modal_visible() -> bool:
	if not visible or _current_request.is_empty():
		return false
	var p: String = str(_current_request.get("prompt", ""))
	return not (p.begins_with("phase_banner:") or p.begins_with("encounter_reveal:") or p == "chaos_token_reveal")


func bind_art_cache(cache: CardArtCache) -> void:
	_art_cache = cache


## 留出右侧固定详情栏安全区，确保所有模态弹窗与遮罩均只居中于左侧牌桌区，绝不遮挡或压暗右侧卡牌详情栏！
func set_right_safe_margin(margin_px: float) -> void:
	_right_safe_margin = maxf(0.0, margin_px)
	if _backdrop != null:
		_backdrop.offset_right = -_right_safe_margin
	if _center_host != null:
		_center_host.offset_right = -_right_safe_margin
	if _top_host != null:
		_top_host.offset_right = -_right_safe_margin
		_top_host.add_theme_constant_override("margin_left", 42 if _right_safe_margin > 0.0 else 252)
		_top_host.add_theme_constant_override("margin_right", 42 if _right_safe_margin > 0.0 else 248)


func is_pick_candidate(entity_id: String) -> bool:
	return visible and _pick_widgets.has(entity_id)


func is_pick_selected(entity_id: String) -> bool:
	return _selected_entities.has(entity_id)


func toggle_pick_candidate(entity_id: String) -> void:
	if not visible or not _pick_widgets.has(entity_id):
		return
	var prompt: String = str(_current_request.get("prompt", ""))
	var payload: Dictionary = _current_request.get("payload", {}) as Dictionary
	var cands: Array = payload.get("candidates", []) as Array
	var optional: bool = bool(payload.get("optional", false))
	var bounds: Vector2i = _quantity_bounds(payload.get("quantity", {}), cands.size())
	if prompt == "mulligan_cards":
		_toggle_pick_card(entity_id, 0, -1, true, "↻ 重抽", Color(0.76, 0.44, 0.14, 0.96))
	elif prompt == "commit_cards":
		_toggle_pick_card(entity_id, 0, -1, true, "✓ 投", Color(0.16, 0.54, 0.34, 0.96))
		_refresh_skill_test_equation()
	else:
		_toggle_pick_card(entity_id, bounds.x, bounds.y, optional, "✓ 已选", Color(0.18, 0.54, 0.36, 0.96))


func clear_request() -> void:
	_current_request = {}
	_deadline_total_sec = 0.0
	_deadline_left_sec = 0.0
	_kill_auto_dwell()
	if _modal_panel != null and _default_panel_style != null:
		_modal_panel.add_theme_stylebox_override("panel", _default_panel_style)
		_modal_panel.mouse_filter = Control.MOUSE_FILTER_STOP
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
	_modal_vbox.add_theme_constant_override("separation", 10)
	_st_equation_label = null
	_st_detail_label = null
	_kill_auto_dwell()
	if _modal_panel != null and _default_panel_style != null:
		_modal_panel.add_theme_stylebox_override("panel", _default_panel_style)
		_modal_panel.mouse_filter = Control.MOUSE_FILTER_STOP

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
	var is_phase_banner: bool = prompt.begins_with("phase_banner:")
	var is_auto_showcase: bool = (prompt == "chaos_token_reveal" or prompt.begins_with("encounter_reveal:"))
	# Mount auto-showcases & phase banners in the compact top stage WITHOUT darkening/blocking the central board!
	var is_compact_top: bool = (is_phase_banner or is_auto_showcase or prompt == "commit_cards" or kind == "response_window")
	_mount_modal(is_compact_top)
	_backdrop.visible = not is_compact_top
	_backdrop.color = Color(0.02, 0.03, 0.05, 0.72)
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
			elif prompt.begins_with("phase_banner:"):
				_build_phase_banner(prompt)
			elif prompt == "chaos_token_reveal":
				_build_chaos_reveal_modal()
			elif prompt.begins_with("encounter_reveal:"):
				_build_encounter_reveal_modal(prompt.trim_prefix("encounter_reveal:"))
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
	# Keep Top HUD Bar (y = 0..44) ALWAYS unoccluded so Undo / Chronicle / Chaos Bag / Restart stay clickable on EVERY modal!
	_backdrop = ColorRect.new()
	_backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_backdrop.offset_top = 46
	_backdrop.color = Color(0.02, 0.03, 0.05, 0.72)
	_backdrop.visible = false
	_backdrop.offset_right = -_right_safe_margin
	add_child(_backdrop)

	_center_host = CenterContainer.new()
	_center_host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_center_host.offset_top = 46
	_center_host.offset_right = -_right_safe_margin
	_center_host.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_center_host)

	_top_host = MarginContainer.new()
	_top_host.set_anchors_preset(Control.PRESET_TOP_WIDE)
	_top_host.offset_top = 52
	_top_host.offset_right = -_right_safe_margin
	_top_host.add_theme_constant_override("margin_left", 42 if _right_safe_margin > 0.0 else 252)
	_top_host.add_theme_constant_override("margin_right", 42 if _right_safe_margin > 0.0 else 248)
	_top_host.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_top_host)

	_modal_panel = PanelContainer.new()
	_modal_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_default_panel_style = StyleBoxFlat.new()
	_default_panel_style.bg_color = Color(0.07, 0.09, 0.12, 0.96)
	_default_panel_style.border_color = Color(0.84, 0.68, 0.36, 0.95)
	_default_panel_style.set_border_width_all(2)
	_default_panel_style.set_corner_radius_all(12)
	_default_panel_style.shadow_size = 24
	_default_panel_style.shadow_color = Color(0.0, 0.0, 0.0, 0.78)
	_default_panel_style.content_margin_left = 18
	_default_panel_style.content_margin_right = 18
	_default_panel_style.content_margin_top = 14
	_default_panel_style.content_margin_bottom = 14
	_modal_panel.add_theme_stylebox_override("panel", _default_panel_style)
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


func _build_header_strip(badge_text: String, title_text: String, subtitle_text: String = "", show_timeout_btn: bool = true) -> void:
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

	if show_timeout_btn:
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
		_register_armed_option(card_btn, oid, title, {"kind": "picked_option", "option_id": oid})
		opts_col.add_child(card_btn)

	_add_armed_confirm_footer("✓ 确认难度并开始调查")
	# Pre-select Standard as highlighted default (still requires clicking Confirm!)
	if _armed_option_buttons.has("standard"):
		_arm_option("standard", "普通 (Standard)  ★ 推荐", {"kind": "picked_option", "option_id": "standard"})


# =============================================================================
# Case A1: Sleek Phase Transition Ribbon Banner (Zero-Click Paced Cursor Beat!)
# =============================================================================

func _build_phase_banner(prompt: String) -> void:
	var parts: PackedStringArray = prompt.split(":")
	var phase_key: String = parts[1] if parts.size() >= 2 else "INVESTIGATION"
	var round_num: int = int(parts[2]) if parts.size() >= 3 else int(_current_view.get("round", 1))

	var roman: String = "Ⅱ"
	var phase_title: String = "调查阶段"
	var accent: Color = Color(0.95, 0.80, 0.38)
	var bg_col: Color = Color(0.09, 0.08, 0.05, 0.90)
	var icon_name: String = "action"
	var subtitle: String = "行动点已恢复至 3/3 · 轮到你展开调查"
	var dwell_sec: float = 1.15

	match phase_key:
		"ENEMY":
			roman = "Ⅲ"
			phase_title = "敌军阶段"
			accent = Color(0.92, 0.36, 0.34)
			bg_col = Color(0.14, 0.05, 0.06, 0.90)
			icon_name = "combat"
			dwell_sec = 1.10
			var enemy_cnt: int = _count_in_play_enemies()
			if enemy_cnt > 0:
				subtitle = "场上共有 %d 名敌人 · 执行猎手移动与交战攻击" % enemy_cnt
			else:
				subtitle = "场上暂无敌人 · 敌军阶段即将安然度过"
		"UPKEEP":
			roman = "Ⅳ"
			phase_title = "补给阶段"
			accent = Color(0.36, 0.86, 0.64)
			bg_col = Color(0.05, 0.12, 0.10, 0.90)
			icon_name = "resource"
			dwell_sec = 1.30
			subtitle = "已重置横置卡牌 · 抽 1 张手牌并获得 1 点资源"
		"MYTHOS":
			roman = "Ⅰ"
			phase_title = "神话阶段"
			accent = Color(0.86, 0.40, 0.68)
			bg_col = Color(0.12, 0.05, 0.11, 0.90)
			icon_name = "doom"
			dwell_sec = 1.35
			var ag_info: Vector2i = _current_agenda_doom_pair()
			if ag_info.y > 0:
				subtitle = "密谋放置 1 枚毁灭（当前 %d/%d）· 即将检查阈值并抽取遭遇牌" % [ag_info.x, ag_info.y]
			else:
				subtitle = "密谋放置 1 枚毁灭标记 · 即将抽取遭遇牌"
		"INVESTIGATION":
			roman = "Ⅱ"
			phase_title = "调查阶段"
			accent = Color(0.95, 0.80, 0.38)
			bg_col = Color(0.11, 0.09, 0.05, 0.90)
			icon_name = "clue"
			dwell_sec = 1.15
			subtitle = "行动点已恢复至 3/3 · 轮到你展开本回合调查"

	# Sleek translucent ribbon style — keeps the entire 2D board, card flights & token deltas visible!
	var ribbon_style: StyleBoxFlat = StyleBoxFlat.new()
	ribbon_style.bg_color = bg_col
	ribbon_style.border_color = accent
	ribbon_style.set_border_width_all(2)
	ribbon_style.set_corner_radius_all(10)
	ribbon_style.shadow_size = 18
	ribbon_style.shadow_color = Color(0.0, 0.0, 0.0, 0.58)
	ribbon_style.content_margin_left = 20
	ribbon_style.content_margin_right = 20
	ribbon_style.content_margin_top = 10
	ribbon_style.content_margin_bottom = 10
	_modal_panel.add_theme_stylebox_override("panel", ribbon_style)
	_modal_panel.mouse_filter = Control.MOUSE_FILTER_PASS
	_modal_panel.custom_minimum_size = Vector2(560, 0)

	var top_row: HBoxContainer = HBoxContainer.new()
	top_row.alignment = BoxContainer.ALIGNMENT_CENTER
	top_row.add_theme_constant_override("separation", 12)
	_modal_vbox.add_child(top_row)

	var ic_tex: Texture2D = TabletopAssets.icon_for_name(icon_name)
	if ic_tex != null:
		top_row.add_child(TabletopAssets.make_icon_rect(ic_tex, Vector2(26, 26)))
	elif ArkhamIcons.has_icon(icon_name):
		top_row.add_child(ArkhamIcons.make_icon_label(icon_name, 22, accent))

	var round_badge: PanelContainer = _make_pill_label(
		"第 %d 回合" % round_num,
		Color(accent.r * 0.28, accent.g * 0.28, accent.b * 0.28, 0.95),
		accent,
		Color(0.98, 0.95, 0.88)
	)
	top_row.add_child(round_badge)

	var title_lbl: Label = Label.new()
	title_lbl.text = "%s  %s" % [roman, phase_title]
	title_lbl.add_theme_font_size_override("font_size", 22)
	title_lbl.modulate = accent.lightened(0.24)
	top_row.add_child(title_lbl)

	var sub_lbl: Label = Label.new()
	sub_lbl.text = subtitle
	sub_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	sub_lbl.add_theme_font_size_override("font_size", 13)
	sub_lbl.modulate = Color(0.88, 0.90, 0.94)
	_modal_vbox.add_child(sub_lbl)

	_deadline_bar = ProgressBar.new()
	_deadline_bar.visible = false
	_modal_vbox.add_child(_deadline_bar)
	_error_label = Label.new()
	_error_label.visible = false
	_modal_vbox.add_child(_error_label)

	# Smooth fade-in entrance
	_modal_panel.modulate.a = 0.0
	var enter_tw: Tween = create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	enter_tw.tween_property(_modal_panel, "modulate:a", 1.0, 0.20)

	_build_auto_dwell_footer(dwell_sec, "continue", "", accent, false, null, "跳过 ⏭")


func _count_in_play_enemies() -> int:
	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	var cnt: int = 0
	for cid_var: Variant in cards_dict.keys():
		var c: Dictionary = cards_dict[cid_var] as Dictionary
		if str(c.get("card_type", "")) == "enemy":
			var pl: String = str(c.get("place", ""))
			if pl in ["on", "at", "location", "threat_area", "play", "play_area"]:
				cnt += 1
	return cnt


func _current_agenda_doom_pair() -> Vector2i:
	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	var ag_id: String = str(_current_view.get("current_agenda_id", ""))
	if ag_id == "" or not cards_dict.has(ag_id):
		return Vector2i(0, 0)
	var ainfo: Dictionary = cards_dict[ag_id] as Dictionary
	var adef: String = str(ainfo.get("definition_id", ""))
	var atoks: Dictionary = ainfo.get("tokens", {}) as Dictionary
	var doom: int = int(atoks.get("doom", 0))
	var total_doom: int = 0
	for cid_k: Variant in cards_dict.keys():
		var c_map: Dictionary = cards_dict[cid_k] as Dictionary
		var c_pl: String = str(c_map.get("place", ""))
		if c_pl in ["play", "play_area", "locations", "on", "at", "location", "threat_area", "agenda_deck", "act_deck", ""]:
			total_doom += int((c_map.get("tokens", {}) as Dictionary).get("doom", 0))
	return Vector2i(maxi(doom, total_doom), TabletopCatalog.doom_threshold(adef))


# =============================================================================
# Case A2: Encounter / Weakness Draw Confirmation Buffer Modal
# =============================================================================

func _build_encounter_reveal_modal(card_id: String) -> void:
	_modal_panel.custom_minimum_size = Vector2(620, 0)
	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	var cinfo: Dictionary = cards_dict.get(card_id, {}) as Dictionary
	var def_id: String = str(cinfo.get("definition_id", ""))
	var raw_type: String = str(cinfo.get("card_type", ""))
	var title: String = TabletopCatalog.card_title(def_id, card_id, false)
	var en_title: String = TabletopCatalog.card_en_title(def_id)
	var type_lbl: String = TabletopCatalog.card_type_label(def_id, raw_type)
	var is_enemy: bool = (raw_type == "enemy")
	var is_weak: bool = def_id in ["01507", "01596", "01597", "01598", "01599", "01600"]

	var badge_icon: String = "mythos" if is_weak else "skull"
	var badge_txt: String = "弱点揭示" if is_weak else ("遭遇敌人" if is_enemy else "遭遇牌揭示")
	var accent_col: Color = Color(0.88, 0.42, 0.34) if is_enemy else (Color(0.86, 0.56, 0.24) if is_weak else Color(0.76, 0.34, 0.56))

	var hdr: HBoxContainer = HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 10)
	_modal_vbox.add_child(hdr)

	var badge_p: PanelContainer = PanelContainer.new()
	var bs: StyleBoxFlat = StyleBoxFlat.new()
	bs.bg_color = Color(0.30, 0.11, 0.16)
	bs.border_color = accent_col
	bs.set_border_width_all(1)
	bs.set_corner_radius_all(10)
	bs.content_margin_left = 10
	bs.content_margin_right = 10
	bs.content_margin_top = 4
	bs.content_margin_bottom = 4
	badge_p.add_theme_stylebox_override("panel", bs)
	var bh: HBoxContainer = HBoxContainer.new()
	bh.add_theme_constant_override("separation", 6)
	badge_p.add_child(bh)
	var enc_ic_tex: Texture2D = TabletopAssets.icon_for_name("doom" if is_weak else "skull")
	if enc_ic_tex != null:
		bh.add_child(TabletopAssets.make_icon_rect(enc_ic_tex, Vector2(18, 18)))
	else:
		bh.add_child(ArkhamIcons.make_icon_label(badge_icon, 16, accent_col.lightened(0.25)))
	var bl: Label = Label.new()
	bl.text = badge_txt
	bl.add_theme_font_size_override("font_size", 13)
	bl.modulate = Color(0.98, 0.90, 0.84)
	bh.add_child(bl)
	hdr.add_child(badge_p)

	var title_lbl: Label = Label.new()
	title_lbl.text = "%s  ·  %s" % [title, type_lbl]
	CardFonts.apply_title(title_lbl, 26)
	title_lbl.modulate = Color(0.98, 0.92, 0.72)
	title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hdr.add_child(title_lbl)

	_deadline_bar = ProgressBar.new()
	_deadline_bar.visible = false
	_modal_vbox.add_child(_deadline_bar)
	_error_label = Label.new()
	_error_label.visible = false
	_modal_vbox.add_child(_error_label)

	var split: HBoxContainer = HBoxContainer.new()
	split.add_theme_constant_override("separation", 16)
	_modal_vbox.add_child(split)

	var cw: CardWidget = CardWidget.new()
	cw.hover_scale = 1.03
	split.add_child(cw)
	cw.setup(card_id, def_id, _art_cache, Vector2(164, 230), false, false)
	cw.set_visual_flags(true, accent_col, false, false)
	_wire_card_hover(cw)
	cw.pivot_offset = Vector2(82, 115)
	cw.scale = Vector2(0.80, 0.80)
	cw.modulate.a = 0.0
	var pop_tw: Tween = cw.create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	pop_tw.tween_property(cw, "scale", Vector2.ONE, 0.36)
	pop_tw.tween_property(cw, "modulate:a", 1.0, 0.28)

	var info_col: VBoxContainer = VBoxContainer.new()
	info_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	info_col.add_theme_constant_override("separation", 6)
	split.add_child(info_col)

	if en_title != "":
		var en_lbl: Label = Label.new()
		en_lbl.text = en_title
		CardFonts.apply_hei(en_lbl, 13)
		en_lbl.modulate = Color(0.68, 0.72, 0.80)
		info_col.add_child(en_lbl)

	var body_panel: PanelContainer = PanelContainer.new()
	body_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var bps: StyleBoxFlat = StyleBoxFlat.new()
	bps.bg_color = Color(0.05, 0.065, 0.09, 0.92)
	bps.border_color = Color(0.28, 0.30, 0.38, 0.82)
	bps.set_border_width_all(1)
	bps.set_corner_radius_all(8)
	bps.content_margin_left = 12
	bps.content_margin_right = 12
	bps.content_margin_top = 8
	bps.content_margin_bottom = 8
	body_panel.add_theme_stylebox_override("panel", bps)
	info_col.add_child(body_panel)

	var body_rt: RichTextLabel = RichTextLabel.new()
	body_rt.bbcode_enabled = true
	body_rt.fit_content = true
	body_rt.scroll_active = true
	body_rt.custom_minimum_size = Vector2(440, 150)
	CardFonts.apply_card_body(body_rt, 18)
	var full_text: String = TabletopCatalog.card_text(def_id, false, 19)
	body_rt.text = full_text if full_text != "" else "（准备结算卡牌效果）"
	body_panel.add_child(body_rt)

	# Auto-dwell footer with ALWAYS-clickable early-skip button; hover-pause limited ONLY to the CardWidget!
	_build_auto_dwell_footer(2.35, "resolve", card_id, accent_col, true, cw, "⏭ 立即继续")


# =============================================================================
# Case A3: Chaos Token Reveal Dramatic Stage (Compact Non-Blocking + Early Skip!)
# =============================================================================

func _build_chaos_reveal_modal() -> void:
	_modal_panel.custom_minimum_size = Vector2(580, 0)
	var rem: Dictionary = _current_view.get("remembered", {}) as Dictionary
	var raw_json: String = str(rem.get("last_chaos_reveal", ""))
	var info: Dictionary = {}
	if raw_json != "":
		var parsed: Variant = JSON.parse_string(raw_json)
		if parsed is Dictionary:
			info = parsed as Dictionary

	var tok_str: String = str(info.get("token", "0"))
	var skill_raw: String = str(info.get("skill", "intellect"))
	var test_kind: String = str(info.get("test_kind", "skill_test"))
	var base_skill: int = int(info.get("base_skill", 0))
	var commit_bonus: int = int(info.get("commit_bonus", 0))
	var extra_skill: int = int(info.get("extra_skill", 0))
	var chaos_mod: int = int(info.get("chaos_modifier", 0))
	var modified: int = int(info.get("modified", 0))
	var difficulty: int = int(info.get("difficulty", 0))
	var success: bool = bool(info.get("success", false))
	var auto_fail: bool = bool(info.get("auto_fail", false))
	var fail_by: int = int(info.get("fail_by", 0))
	var src_cid: String = str(info.get("source_card_id", ""))

	var meta: Dictionary = TabletopCatalog.chaos_token_meta(tok_str)
	var tok_bg: Color = meta.get("bg", Color(0.24, 0.24, 0.30)) as Color
	var tok_border: Color = meta.get("border", Color(0.76, 0.72, 0.62)) as Color
	var tok_name: String = str(meta.get("name", tok_str))
	var use_icon_font: bool = bool(meta.get("use_icon_font", false))
	var tok_glyph: String = str(meta.get("glyph", tok_str))

	var test_zh: String = _test_kind_zh(test_kind)
	var skill_zh: String = TabletopCatalog.skill_zh(skill_raw)
	var src_title: String = TabletopCatalog.entity_title(src_cid, _current_view) if src_cid != "" else ""
	var hdr_title: String = "%s · %s检定" % [test_zh, skill_zh]
	if src_title != "" and src_title != src_cid:
		hdr_title += "（%s）" % src_title
	_build_header_strip("揭示混乱标记", hdr_title, "", false)

	var stage: HBoxContainer = HBoxContainer.new()
	stage.add_theme_constant_override("separation", 24)
	stage.alignment = BoxContainer.ALIGNMENT_CENTER
	_modal_vbox.add_child(stage)

	# Left: Giant 128x128 Physical Chaos Coin (REAL printed Chaos Token PNG for symbol tokens!)
	var coin_col: VBoxContainer = VBoxContainer.new()
	coin_col.alignment = BoxContainer.ALIGNMENT_CENTER
	coin_col.add_theme_constant_override("separation", 8)
	stage.add_child(coin_col)

	var coin_tex: Texture2D = TabletopAssets.chaos_token(tok_str)
	var coin: PanelContainer = PanelContainer.new()
	coin.custom_minimum_size = Vector2(96, 96)
	var cs: StyleBoxFlat = StyleBoxFlat.new()
	cs.bg_color = Color(0.04, 0.05, 0.07, 0.72) if coin_tex != null else tok_bg
	cs.border_color = tok_border
	cs.set_border_width_all(3 if coin_tex != null else 4)
	cs.set_corner_radius_all(48)
	cs.shadow_size = 16
	cs.shadow_color = Color(tok_border.r, tok_border.g, tok_border.b, 0.52)
	cs.content_margin_left = 4 if coin_tex != null else 0
	cs.content_margin_right = 4 if coin_tex != null else 0
	cs.content_margin_top = 4 if coin_tex != null else 0
	cs.content_margin_bottom = 4 if coin_tex != null else 0
	coin.add_theme_stylebox_override("panel", cs)
	coin_col.add_child(coin)

	if coin_tex != null:
		var coin_img: TextureRect = TabletopAssets.make_icon_rect(coin_tex, Vector2(88, 88))
		coin_img.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		coin_img.size_flags_vertical = Control.SIZE_EXPAND_FILL
		coin.add_child(coin_img)
	else:
		var coin_lbl: Label = Label.new()
		coin_lbl.text = tok_glyph
		coin_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		coin_lbl.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		coin_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		coin_lbl.size_flags_vertical = Control.SIZE_EXPAND_FILL
		if use_icon_font:
			var f: Font = ArkhamIcons.icon_font()
			if f != null:
				coin_lbl.add_theme_font_override("font", f)
			coin_lbl.add_theme_font_size_override("font_size", 46)
		else:
			coin_lbl.add_theme_font_size_override("font_size", 34)
		coin_lbl.add_theme_color_override("font_color", Color(0.98, 0.96, 0.92))
		coin.add_child(coin_lbl)

	coin.pivot_offset = Vector2(48, 48)
	coin.scale = Vector2(0.38, 0.38)
	coin.rotation_degrees = -22.0
	var coin_tw: Tween = coin.create_tween().set_parallel(true).set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	coin_tw.tween_property(coin, "scale", Vector2.ONE, 0.54)
	coin_tw.tween_property(coin, "rotation_degrees", 0.0, 0.54)

	var coin_cap: Label = Label.new()
	coin_cap.text = tok_name
	coin_cap.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	coin_cap.add_theme_font_size_override("font_size", 14)
	coin_cap.modulate = tok_border.lightened(0.22)
	coin_col.add_child(coin_cap)

	var right_col: VBoxContainer = VBoxContainer.new()
	right_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right_col.alignment = BoxContainer.ALIGNMENT_CENTER
	right_col.add_theme_constant_override("separation", 10)
	stage.add_child(right_col)

	var headline_rt: RichTextLabel = RichTextLabel.new()
	headline_rt.bbcode_enabled = true
	headline_rt.fit_content = true
	headline_rt.scroll_active = false
	headline_rt.add_theme_font_size_override("normal_font_size", 18)
	if use_icon_font:
		var tok_inline: String = ArkhamIcons.bb(tok_str, 22)
		headline_rt.text = "抽出标记：%s  [b]%s[/b]" % [tok_inline, tok_name]
	else:
		headline_rt.text = "抽出标记：[b][color=#f4df9a]%s[/color][/b]" % tok_name
	right_col.add_child(headline_rt)

	var eq_panel: PanelContainer = PanelContainer.new()
	var eqs: StyleBoxFlat = StyleBoxFlat.new()
	eqs.bg_color = Color(0.05, 0.07, 0.10, 0.94)
	eqs.border_color = Color(0.30, 0.34, 0.44, 0.85)
	eqs.set_border_width_all(1)
	eqs.set_corner_radius_all(8)
	eqs.content_margin_left = 14
	eqs.content_margin_right = 14
	eqs.content_margin_top = 10
	eqs.content_margin_bottom = 10
	eq_panel.add_theme_stylebox_override("panel", eqs)
	right_col.add_child(eq_panel)

	var eq_vbox: VBoxContainer = VBoxContainer.new()
	eq_vbox.add_theme_constant_override("separation", 6)
	eq_panel.add_child(eq_vbox)

	var inv_id_rev: String = str(info.get("investigator_id", ""))
	var printed_base_rev: int = int(info.get("printed_base_skill", base_skill))
	var skill_mods_rev: Array = info.get("skill_modifiers", []) as Array
	var skill_mod_total_rev: int = int(info.get("skill_modifier_total", extra_skill + (base_skill - printed_base_rev)))
	var base_diff_rev: int = int(info.get("base_difficulty", difficulty))
	var diff_target_rev: String = str(info.get("difficulty_target_card_id", ""))
	var diff_mods_rev: Array = info.get("difficulty_modifiers", []) as Array
	var committed_icons_rev: Array = info.get("committed_icons", []) as Array

	var eq_rt: RichTextLabel = RichTextLabel.new()
	eq_rt.bbcode_enabled = true
	eq_rt.fit_content = true
	eq_rt.scroll_active = false
	eq_rt.add_theme_font_size_override("normal_font_size", 15)
	var sk_bb: String = ArkhamIcons.bb(skill_raw, 18)
	var parts: PackedStringArray = PackedStringArray()
	parts.append("%s %s 基础 [b]%d[/b]" % [sk_bb, skill_zh, printed_base_rev])
	if skill_mod_total_rev != 0:
		var sm_sign: String = "+%d" % skill_mod_total_rev if skill_mod_total_rev > 0 else str(skill_mod_total_rev)
		var sm_col: String = "#7de8a2" if skill_mod_total_rev > 0 else "#f48880"
		parts.append("修正 [color=%s][b]%s[/b][/color]" % [sm_col, sm_sign])
	else:
		parts.append("修正 [color=#8894a4]0[/color]")
	if commit_bonus != 0:
		parts.append("投入 [color=#f2d16b][b]+%d[/b][/color]" % commit_bonus)
	else:
		parts.append("投入 [color=#8894a4]+0[/color]")
	if auto_fail:
		parts.append("混乱 %s [color=#ff6a62][b](归零)[/b][/color]" % ArkhamIcons.bb("auto_fail", 18))
	elif not use_icon_font:
		var cm_s: String = "+%d" % chaos_mod if chaos_mod > 0 else str(chaos_mod)
		var cm_col: String = "#7de8a2" if chaos_mod >= 0 else "#f4a878"
		parts.append("混乱 [color=%s][b]%s[/b][/color]" % [cm_col, cm_s])
	else:
		var sym_mod_s: String = "+%d" % chaos_mod if chaos_mod > 0 else str(chaos_mod)
		var sym_col: String = "#7de8a2" if chaos_mod >= 0 else "#f4a878"
		parts.append("混乱 %s [color=%s][b]%s[/b][/color]" % [ArkhamIcons.bb(tok_str, 18), sym_col, sym_mod_s])

	var diff_eq_txt: String = "难度 [b][font_size=18]%d[/font_size][/b]" % difficulty
	if not diff_mods_rev.is_empty():
		var d_delta_sum: int = 0
		for dm_var: Variant in diff_mods_rev:
			if dm_var is Dictionary:
				d_delta_sum += int((dm_var as Dictionary).get("delta", 0))
		var dd_s: String = "+ %d" % d_delta_sum if d_delta_sum > 0 else "- %d" % absi(d_delta_sum)
		diff_eq_txt += " [color=#96a4b4](基础 %d %s)[/color]" % [base_diff_rev, dd_s]
	var eq_str: String = "  +  ".join(parts)
	eq_str += "\n总计 [b][font_size=18]%d[/font_size][/b]   对比   %s" % [modified, diff_eq_txt]
	eq_rt.text = eq_str
	eq_vbox.add_child(eq_rt)

	var rev_div: ColorRect = ColorRect.new()
	rev_div.custom_minimum_size = Vector2(0, 1)
	rev_div.color = Color(0.26, 0.31, 0.40, 0.60)
	eq_vbox.add_child(rev_div)

	var detail_rt: RichTextLabel = RichTextLabel.new()
	detail_rt.bbcode_enabled = true
	detail_rt.fit_content = true
	detail_rt.scroll_active = false
	detail_rt.add_theme_font_size_override("normal_font_size", 13)
	detail_rt.text = _format_skill_test_detail_bb(
		inv_id_rev,
		skill_raw,
		test_kind,
		printed_base_rev,
		skill_mods_rev,
		base_diff_rev,
		difficulty,
		diff_target_rev,
		diff_mods_rev,
		committed_icons_rev,
		"无"
	)
	eq_vbox.add_child(detail_rt)

	var sym_note: String = _chaos_symbol_effect_bbcode(tok_str)
	if sym_note != "":
		var note_rt: RichTextLabel = RichTextLabel.new()
		note_rt.bbcode_enabled = true
		note_rt.fit_content = true
		note_rt.scroll_active = false
		note_rt.add_theme_font_size_override("normal_font_size", 13)
		note_rt.add_theme_color_override("default_color", Color(0.84, 0.82, 0.74))
		note_rt.text = sym_note
		right_col.add_child(note_rt)

	var verdict_p: PanelContainer = PanelContainer.new()
	var vs_box: StyleBoxFlat = StyleBoxFlat.new()
	vs_box.bg_color = Color(0.10, 0.28, 0.18, 0.96) if success else Color(0.34, 0.10, 0.12, 0.96)
	vs_box.border_color = Color(0.46, 0.92, 0.64) if success else Color(0.98, 0.40, 0.36)
	vs_box.set_border_width_all(2)
	vs_box.set_corner_radius_all(8)
	vs_box.content_margin_left = 14
	vs_box.content_margin_right = 14
	vs_box.content_margin_top = 8
	vs_box.content_margin_bottom = 8
	verdict_p.add_theme_stylebox_override("panel", vs_box)
	right_col.add_child(verdict_p)

	var verdict_rt: RichTextLabel = RichTextLabel.new()
	verdict_rt.bbcode_enabled = true
	verdict_rt.fit_content = true
	verdict_rt.scroll_active = false
	verdict_rt.add_theme_font_size_override("normal_font_size", 16)
	if success:
		verdict_rt.text = "[center][color=#7ef2a6][b]✔ 检定成功！（%d ≥ %d）[/b][/color][/center]" % [modified, difficulty]
	elif auto_fail:
		verdict_rt.text = "[center]%s [color=#ff726a][b]自动失败！（差 %d 点）[/b][/color][/center]" % [ArkhamIcons.bb("auto_fail", 19), fail_by]
	else:
		verdict_rt.text = "[center][color=#ff8a80][b]✘ 检定失败（差 %d 点）[/b][/color][/center]" % fail_by
	verdict_p.add_child(verdict_rt)

	# Auto-dwell footer with ALWAYS-clickable early-skip button!
	_build_auto_dwell_footer(2.15, "continue", "", Color(0.46, 0.90, 0.64) if success else Color(0.94, 0.48, 0.42), false, null, "⏭ 立即继续")


func _build_auto_dwell_footer(
	duration_sec: float,
	option_id: String,
	showcased_card_id: String,
	accent: Color,
	allow_hover_pause: bool = true,
	pause_target: Control = null,
	skip_label: String = "⏭ 立即继续"
) -> void:
	_auto_dwell_total = duration_sec
	_auto_dwell_left = duration_sec
	_auto_dwell_option_id = option_id
	_auto_dwell_card_id = showcased_card_id
	_auto_dwell_finishing = false
	_auto_dwell_hover_paused = false
	_auto_dwell_hover_enabled = allow_hover_pause and pause_target != null
	_auto_dwell_pause_target = pause_target
	_auto_dwell_open_mouse = get_viewport().get_mouse_position()
	_auto_dwell_mouse_moved = false

	var dwell_row: HBoxContainer = HBoxContainer.new()
	dwell_row.add_theme_constant_override("separation", 10)
	dwell_row.alignment = BoxContainer.ALIGNMENT_CENTER
	_modal_vbox.add_child(dwell_row)

	var left_v: VBoxContainer = VBoxContainer.new()
	left_v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left_v.alignment = BoxContainer.ALIGNMENT_CENTER
	left_v.add_theme_constant_override("separation", 4)
	dwell_row.add_child(left_v)

	_auto_dwell_bar = ProgressBar.new()
	_auto_dwell_bar.custom_minimum_size = Vector2(0, 6)
	_auto_dwell_bar.show_percentage = false
	_auto_dwell_bar.value = 100.0
	var bg_sb: StyleBoxFlat = StyleBoxFlat.new()
	bg_sb.bg_color = Color(0.08, 0.10, 0.14, 0.90)
	bg_sb.set_corner_radius_all(3)
	var fg_sb: StyleBoxFlat = StyleBoxFlat.new()
	fg_sb.bg_color = accent
	fg_sb.set_corner_radius_all(3)
	_auto_dwell_bar.add_theme_stylebox_override("background", bg_sb)
	_auto_dwell_bar.add_theme_stylebox_override("fill", fg_sb)
	left_v.add_child(_auto_dwell_bar)

	if _auto_dwell_hover_enabled:
		_auto_dwell_hint = Label.new()
		_auto_dwell_hint.text = "展示中 · 即将自动继续（悬停卡图可暂留，点右侧立即继续）"
		_auto_dwell_hint.add_theme_font_size_override("font_size", 11)
		_auto_dwell_hint.modulate = Color(0.70, 0.78, 0.86)
		left_v.add_child(_auto_dwell_hint)
	else:
		_auto_dwell_hint = null

	var skip_btn: Button = _styled_button(skip_label, Color(0.18, 0.24, 0.30), accent)
	skip_btn.add_theme_font_size_override("font_size", 12)
	skip_btn.custom_minimum_size = Vector2(96, 28)
	skip_btn.tooltip_text = "立即结束滞留展示并继续（Space / Enter / Esc）"
	skip_btn.pressed.connect(func() -> void: _finish_auto_dwell(true))
	dwell_row.add_child(skip_btn)


func _test_kind_zh(kind_s: String) -> String:
	match kind_s:
		"investigation":
			return "调查"
		"attack", "fight":
			return "攻击"
		"evasion_attempt", "evade":
			return "躲避"
		"parley":
			return "谈判"
		_:
			return "技能"


func _chaos_symbol_effect_bbcode(tok_str: String) -> String:
	match tok_str:
		"auto_fail", "autofail":
			return "%s [b]自动失败[/b]：修正后技能值视为 0，本次检定自动失败。" % ArkhamIcons.bb("auto_fail", 15)
		"elder_sign", "eldersign":
			return "%s [b]罗兰旧印效果[/b]：+X，X 等于你所在地点的线索数量。" % ArkhamIcons.bb("elder_sign", 15)
		"skull":
			return "%s [b]骷髅效果[/b]：-X，X 等于你所在地点的食尸鬼敌人数量。" % ArkhamIcons.bb("skull", 15)
		"cultist":
			return "%s [b]异教徒效果[/b]：-1。若你失败，受到 1 点[horror]恐惧。" % ArkhamIcons.bb("cultist", 15)
		"tablet":
			return "%s [b]石板效果[/b]：-2。若你所在地有食尸鬼敌人，受到 1 点[damage]伤害。" % ArkhamIcons.bb("tablet", 15)
		"elder_thing":
			return "%s [b]古神效果[/b]：触发当前剧本参考卡上的古神符号效果。" % ArkhamIcons.bb("elder_thing", 15)
		_:
			return ""


# =============================================================================
# Case B: Opening Mulligan Modal (5 Visual Cards)
# =============================================================================

func _build_mulligan_modal(payload: Dictionary) -> void:
	_modal_panel.custom_minimum_size = Vector2(840, 0)
	_selected_entities.clear()
	_pick_widgets.clear()

	_build_header_strip(
		"起手调度",
		"检查你的 5 张起始手牌",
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
	_modal_vbox.add_theme_constant_override("separation", 8)

	var st_var: Variant = _current_view.get("active_skill_test", null)
	var st: Dictionary = st_var as Dictionary if st_var is Dictionary else {}
	var skill_raw: String = str(st.get("skill", "intellect"))
	var skill_name: String = TabletopCatalog.skill_zh(skill_raw)
	var test_kind: String = str(st.get("test_kind", ""))
	var test_zh: String = _test_kind_zh(test_kind)
	var src_cid: String = str(st.get("source_card_id", ""))
	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	var src_info: Dictionary = cards_dict.get(src_cid, {}) as Dictionary
	var src_def: String = str(src_info.get("definition_id", ""))
	var src_type: String = str(src_info.get("card_type", ""))
	var is_encounter_test: bool = src_def != "" and (src_type == "treachery" or src_type == "enemy")

	if is_encounter_test:
		_build_header_strip(
			"遭遇显现 · 投入卡牌",
			"%s · %s检定" % [TabletopCatalog.card_title(src_def, src_cid), skill_name],
			"点击下方手牌即可横向勾选投入图标（悬停卡面可看完整译文）。"
		)
	else:
		var src_suffix: String = ""
		if src_def != "" and src_type != "investigator":
			src_suffix = "（%s）" % TabletopCatalog.card_title(src_def, src_cid)
		_build_header_strip(
			"技能检定 · 投入卡牌",
			"%s · %s检定%s" % [test_zh, skill_name, src_suffix],
			"点击下方手牌投入匹配或万能图标；悬停任意卡面可查看完整效果。"
		)

	# Unified Breakdown Card (Equation + Printed Base / Modifiers / Difficulty / Committed Icons)
	var bd_panel: PanelContainer = PanelContainer.new()
	var bds: StyleBoxFlat = StyleBoxFlat.new()
	bds.bg_color = Color(0.05, 0.07, 0.10, 0.94)
	bds.border_color = Color(0.32, 0.38, 0.48, 0.85)
	bds.set_border_width_all(1)
	bds.set_corner_radius_all(8)
	bds.content_margin_left = 14
	bds.content_margin_right = 14
	bds.content_margin_top = 8
	bds.content_margin_bottom = 8
	bd_panel.add_theme_stylebox_override("panel", bds)
	_modal_vbox.add_child(bd_panel)

	var bd_vbox: VBoxContainer = VBoxContainer.new()
	bd_vbox.add_theme_constant_override("separation", 5)
	bd_panel.add_child(bd_vbox)

	_st_equation_label = RichTextLabel.new()
	_st_equation_label.bbcode_enabled = true
	_st_equation_label.fit_content = true
	_st_equation_label.scroll_active = false
	_st_equation_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_st_equation_label.add_theme_font_size_override("normal_font_size", 15)
	bd_vbox.add_child(_st_equation_label)

	var bd_div: ColorRect = ColorRect.new()
	bd_div.custom_minimum_size = Vector2(0, 1)
	bd_div.color = Color(0.24, 0.30, 0.40, 0.58)
	bd_vbox.add_child(bd_div)

	_st_detail_label = RichTextLabel.new()
	_st_detail_label.bbcode_enabled = true
	_st_detail_label.fit_content = true
	_st_detail_label.scroll_active = false
	_st_detail_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_st_detail_label.add_theme_font_size_override("normal_font_size", 13)
	bd_vbox.add_child(_st_detail_label)

	# Single-row horizontal card strip (NEVER wraps vertically!)
	var stage_row: HBoxContainer = HBoxContainer.new()
	stage_row.alignment = BoxContainer.ALIGNMENT_CENTER
	stage_row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	stage_row.add_theme_constant_override("separation", 12)
	_modal_vbox.add_child(stage_row)

	if is_encounter_test:
		var src_cw: CardWidget = CardWidget.new()
		src_cw.hover_scale = 1.04
		stage_row.add_child(src_cw)
		src_cw.setup(src_cid, src_def, _art_cache, Vector2(86, 120), false, true)
		src_cw.set_visual_flags(true, Color(0.92, 0.34, 0.44), false, false)
		src_cw.set_corner_badges("显现", Color(0.56, 0.14, 0.24, 0.96), "", Color.TRANSPARENT)
		_wire_card_hover(src_cw)

		var vsep: ColorRect = ColorRect.new()
		vsep.custom_minimum_size = Vector2(1, 114)
		vsep.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		vsep.color = Color(0.36, 0.40, 0.50, 0.55)
		stage_row.add_child(vsep)

	var cands: Array = payload.get("candidates", []) as Array
	if not cands.is_empty():
		var strip_scroll: ScrollContainer = ScrollContainer.new()
		strip_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		strip_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO
		strip_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		strip_scroll.custom_minimum_size = Vector2(0, 146)
		stage_row.add_child(strip_scroll)

		var strip_pad: MarginContainer = MarginContainer.new()
		strip_pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		strip_pad.size_flags_vertical = Control.SIZE_EXPAND_FILL
		strip_pad.add_theme_constant_override("margin_top", 8)
		strip_pad.add_theme_constant_override("margin_bottom", 4)
		strip_pad.add_theme_constant_override("margin_left", 4)
		strip_pad.add_theme_constant_override("margin_right", 4)
		strip_scroll.add_child(strip_pad)

		var cards_row: HBoxContainer = HBoxContainer.new()
		cards_row.alignment = BoxContainer.ALIGNMENT_CENTER
		cards_row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		cards_row.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		cards_row.add_theme_constant_override("separation", 8)
		strip_pad.add_child(cards_row)

		for item_var: Variant in cands:
			if not (item_var is Dictionary):
				continue
			var item: Dictionary = item_var as Dictionary
			var eid: String = str(item.get("entity_id", ""))
			var def_id: String = str(item.get("definition_id", ""))
			var cw: CardWidget = CardWidget.new()
			cw.hover_lift_px = 5.0
			cw.hover_scale = 1.04
			cards_row.add_child(cw)
			cw.setup(eid, def_id, _art_cache, Vector2(96, 132), false, true)
			var icon_badge: String = _commit_card_icon_badge_text(def_id, skill_raw)
			cw.set_corner_badges(icon_badge, Color(0.14, 0.24, 0.38, 0.95), "", Color.TRANSPARENT)
			_wire_card_hover(cw)
			cw.card_clicked.connect(func(_c: String, _d: String) -> void:
				_toggle_pick_card(eid, 0, -1, true, "✓ 投", Color(0.16, 0.54, 0.34, 0.96))
				_refresh_skill_test_equation()
			)
			_pick_widgets[eid] = cw

	var footer: HBoxContainer = HBoxContainer.new()
	footer.alignment = BoxContainer.ALIGNMENT_CENTER
	footer.add_theme_constant_override("separation", 12)
	_modal_vbox.add_child(footer)

	_pick_confirm_btn = _styled_button("🎲 抽取混乱标记（不投入）", Color(0.18, 0.46, 0.34), Color(0.52, 0.92, 0.68))
	_pick_confirm_btn.custom_minimum_size = Vector2(280, 36)
	_pick_confirm_btn.pressed.connect(func() -> void:
		_emit_answer({"kind": "picked_entities", "entity_ids": _selected_entities.duplicate()})
	)
	footer.add_child(_pick_confirm_btn)

	_refresh_skill_test_equation()


func _commit_card_icon_badge_text(def_id: String, skill_raw: String) -> String:
	var bd: Dictionary = TabletopCatalog.card_skill_icon_breakdown(def_id, skill_raw)
	var m: int = int(bd.get("matching", 0))
	var w: int = int(bd.get("wild", 0))
	var tot: int = int(bd.get("total", 0))
	var tags: String = TabletopCatalog.format_skill_icons_tags(skill_raw, m, w)
	if tags != "":
		return "%s +%d" % [tags, tot]
	return "+%d" % tot


func _format_modifier_list_bb(mods: Array, is_difficulty: bool = false) -> String:
	if mods.is_empty():
		return "[color=#7c8898]无[/color]"
	var chips: PackedStringArray = PackedStringArray()
	for m_var: Variant in mods:
		if not (m_var is Dictionary):
			continue
		var m: Dictionary = m_var as Dictionary
		var delta: int = int(m.get("delta", 0))
		if delta == 0:
			continue
		var def_id: String = str(m.get("definition_id", ""))
		var src_id: String = str(m.get("source_card_id", ""))
		var label: String = ""
		if def_id != "":
			label = TabletopCatalog.card_title(def_id, "")
		if label == "" and src_id != "":
			label = TabletopCatalog.entity_title(src_id, _current_view)
		if label == "":
			label = "效果修正"
		var favorable: bool = (delta < 0) if is_difficulty else (delta > 0)
		var col: String = "#7de8a2" if favorable else "#f6847c"
		var s_val: String = "+%d" % delta if delta > 0 else str(delta)
		chips.append("[color=%s][b]%s %s[/b][/color]" % [col, label, s_val])
	if chips.is_empty():
		return "[color=#7c8898]无[/color]"
	return "  ·  ".join(chips)


func _format_difficulty_base_bb(test_kind: String, target_cid: String, base_diff: int) -> String:
	var tgt_title: String = ""
	if target_cid != "":
		var resolved: String = TabletopCatalog.entity_title(target_cid, _current_view)
		if resolved != "" and resolved != target_cid:
			tgt_title = resolved + " "
	match test_kind:
		"investigation":
			return "%s隐藏值 [b]%d[/b]" % [tgt_title, base_diff]
		"attack", "fight":
			return "%s搏斗值 [b]%d[/b]" % [tgt_title, base_diff]
		"evasion_attempt", "evade":
			return "%s躲避值 [b]%d[/b]" % [tgt_title, base_diff]
		_:
			return "%s基础难度 [b]%d[/b]" % [tgt_title, base_diff]


func _format_committed_icons_bb(skill_raw: String, committed_entries: Array, empty_hint: String) -> String:
	var total_m: int = 0
	var total_w: int = 0
	var card_parts: PackedStringArray = PackedStringArray()
	for entry_var: Variant in committed_entries:
		if not (entry_var is Dictionary):
			continue
		var entry: Dictionary = entry_var as Dictionary
		var m: int = int(entry.get("matching_icons", 0))
		var w: int = int(entry.get("wild_icons", 0))
		if m + w <= 0:
			continue
		total_m += m
		total_w += w
		var def_id: String = str(entry.get("definition_id", ""))
		var cid: String = str(entry.get("card_id", ""))
		var title: String = TabletopCatalog.card_title(def_id, "") if def_id != "" else TabletopCatalog.entity_title(cid, _current_view)
		var card_icons: String = TabletopCatalog.format_skill_icons_bb(skill_raw, m, w, 14)
		card_parts.append("%s %s" % [title, card_icons])
	if total_m + total_w <= 0:
		return "[color=#7c8898]%s[/color]" % empty_hint
	var all_icons: String = TabletopCatalog.format_skill_icons_bb(skill_raw, total_m, total_w, 16)
	var sum_n: int = total_m + total_w
	return "%s [color=#f2d16b][b](+%d)[/b][/color]  [color=#92a0b2]（%s）[/color]" % [all_icons, sum_n, " · ".join(card_parts)]


func _format_skill_test_detail_bb(
	inv_id: String,
	skill_raw: String,
	test_kind: String,
	printed_base: int,
	skill_mods: Array,
	base_diff: int,
	eff_diff: int,
	diff_target_cid: String,
	diff_mods: Array,
	committed_entries: Array,
	empty_commit_hint: String
) -> String:
	var inv_title: String = TabletopCatalog.entity_title(inv_id, _current_view) if inv_id != "" else "调查员"
	if inv_title == inv_id:
		inv_title = "调查员"
	var sk_bb: String = ArkhamIcons.bb(skill_raw, 15)
	var diff_line: String = _format_difficulty_base_bb(test_kind, diff_target_cid, base_diff)
	if not diff_mods.is_empty():
		diff_line += "  ·  " + _format_modifier_list_bb(diff_mods, true) + "  →  [b]%d[/b]" % eff_diff
	var lines: PackedStringArray = PackedStringArray()
	lines.append("[color=#94a3b8]基础值：[/color]%s %s [b]%d[/b]    [color=#475569]|[/color]    [color=#94a3b8]难度：[/color]%s" % [sk_bb, inv_title, printed_base, diff_line])
	lines.append("[color=#94a3b8]修正值：[/color]%s" % _format_modifier_list_bb(skill_mods, false))
	lines.append("[color=#94a3b8]投入符号：[/color]%s" % _format_committed_icons_bb(skill_raw, committed_entries, empty_commit_hint))
	return "\n".join(lines)


func _refresh_skill_test_equation() -> void:
	var st_var: Variant = _current_view.get("active_skill_test", null)
	var st: Dictionary = st_var as Dictionary if st_var is Dictionary else {}
	var skill_raw: String = str(st.get("skill", "intellect"))
	var skill_name: String = TabletopCatalog.skill_zh(skill_raw)
	var test_kind: String = str(st.get("test_kind", ""))
	var inv_id: String = str(st.get("investigator_id", ""))
	var legacy_base: int = int(st.get("base_skill", 0))
	var printed_base: int = int(st.get("printed_base_skill", legacy_base))
	var skill_mods: Array = st.get("skill_modifiers", []) as Array
	var skill_mod_total: int = int(st.get("skill_modifier_total", legacy_base - printed_base))
	var diff_val: int = int(st.get("difficulty", 0))
	var base_diff: int = int(st.get("base_difficulty", diff_val))
	var diff_target_cid: String = str(st.get("difficulty_target_card_id", ""))
	var diff_mods: Array = st.get("difficulty_modifiers", []) as Array

	var committed_entries: Array = []
	var existing_ci: Variant = st.get("committed_icons", [])
	if existing_ci is Array:
		for e_var: Variant in (existing_ci as Array):
			if e_var is Dictionary:
				committed_entries.append(e_var)

	var commit_cards_n: int = _selected_entities.size()
	var commit_icons: int = 0
	for e_var: Variant in committed_entries:
		commit_icons += int((e_var as Dictionary).get("total_icons", 0))
	for eid: String in _selected_entities:
		var cw: CardWidget = _pick_widgets.get(eid, null) as CardWidget
		if cw != null:
			var bd: Dictionary = TabletopCatalog.card_skill_icon_breakdown(cw.definition_id, skill_raw)
			var tot: int = int(bd.get("total", 0))
			commit_icons += tot
			committed_entries.append({
				"card_id": eid,
				"definition_id": cw.definition_id,
				"matching_icons": int(bd.get("matching", 0)),
				"wild_icons": int(bd.get("wild", 0)),
				"total_icons": tot,
			})

	var total_val: int = maxi(0, printed_base + skill_mod_total + commit_icons)
	var diff_delta: int = total_val - diff_val
	var delta_col: String = "#7de8a2" if diff_delta >= 2 else ("#f2cf66" if diff_delta >= 0 else "#f67870")
	var sign_s: String = "+%d" % diff_delta if diff_delta >= 0 else str(diff_delta)
	var skill_icon: String = ArkhamIcons.bb(skill_raw, 17)
	var mod_txt: String = ""
	if skill_mod_total > 0:
		mod_txt = "[color=#7de8a2][b]+%d[/b][/color]" % skill_mod_total
	elif skill_mod_total < 0:
		mod_txt = "[color=#f6847c][b]%d[/b][/color]" % skill_mod_total
	else:
		mod_txt = "[color=#8894a4]0[/color]"
	var commit_txt: String = "[color=#f2d16b][b]+%d[/b][/color]" % commit_icons if commit_icons > 0 else "[color=#8894a4]+0[/color]"
	var diff_txt: String = "难度 [b]%d[/b]" % diff_val
	if not diff_mods.is_empty():
		var dm_sum: int = 0
		for dm_var: Variant in diff_mods:
			if dm_var is Dictionary:
				dm_sum += int((dm_var as Dictionary).get("delta", 0))
		var dm_s: String = "+ %d" % dm_sum if dm_sum > 0 else "- %d" % absi(dm_sum)
		diff_txt += " [color=#94a3b8](基础 %d %s)[/color]" % [base_diff, dm_s]

	if _st_equation_label != null:
		_st_equation_label.text = "[center]%s %s：基础 [b]%d[/b]  +  修正 %s  +  投入 %s  =  [b][font_size=17]%d[/font_size][/b]    对比    %s    （余量 [color=%s][b]%s[/b][/color]）[/center]" % [
			skill_icon, skill_name, printed_base, mod_txt, commit_txt, total_val, diff_txt, delta_col, sign_s
		]
	if _st_detail_label != null:
		_st_detail_label.text = _format_skill_test_detail_bb(
			inv_id,
			skill_raw,
			test_kind,
			printed_base,
			skill_mods,
			base_diff,
			diff_val,
			diff_target_cid,
			diff_mods,
			committed_entries,
			"无（点击下方手牌投入）"
		)
	if _pick_confirm_btn != null:
		if commit_cards_n > 0:
			_pick_confirm_btn.text = "🎲 投入 %d 张 (+%d) 并抽取混乱标记" % [commit_cards_n, commit_icons]
		else:
			_pick_confirm_btn.text = "🎲 不投入 · 直接抽取混乱标记"


# =============================================================================
# Case D: Assign Damage / Horror / Clues Modal (Visual Soak Portraits!)
# =============================================================================

func _assign_visual_kind(prompt: String, res_kind: String) -> String:
	var rk: String = res_kind.strip_edges().to_lower()
	var pr: String = prompt.strip_edges().to_lower()
	if rk.contains("horror") or rk.contains("sanity") or pr.contains("horror"):
		return "horror"
	if rk.contains("damage") or rk.contains("health") or pr.contains("damage"):
		return "damage"
	if rk.contains("clue") or pr.contains("clue"):
		return "clue"
	if rk.contains("resource") or rk.contains("pay") or pr.contains("pay"):
		return "resource"
	return ""


func _assign_theme_for(vkind: String) -> Dictionary:
	match vkind:
		"horror":
			return {
				"accent": Color(0.54, 0.64, 0.98, 0.96),
				"badge_bg": Color(0.14, 0.18, 0.44, 0.95),
				"val_col": Color(0.78, 0.84, 1.0),
				"inc_bg": Color(0.18, 0.24, 0.56),
				"inc_bd": Color(0.56, 0.66, 0.98),
				"dec_bd": Color(0.40, 0.46, 0.74),
				"halo_bg": Color(0.12, 0.16, 0.36, 0.95),
				"halo_bd": Color(0.52, 0.62, 0.96, 0.90),
			}
		"damage":
			return {
				"accent": Color(0.92, 0.42, 0.38, 0.96),
				"badge_bg": Color(0.46, 0.14, 0.18, 0.95),
				"val_col": Color(1.0, 0.60, 0.54),
				"inc_bg": Color(0.48, 0.16, 0.18),
				"inc_bd": Color(0.94, 0.44, 0.40),
				"dec_bd": Color(0.60, 0.40, 0.42),
				"halo_bg": Color(0.30, 0.10, 0.12, 0.95),
				"halo_bd": Color(0.92, 0.42, 0.38, 0.90),
			}
		"clue":
			return {
				"accent": Color(0.38, 0.86, 0.68, 0.96),
				"badge_bg": Color(0.10, 0.30, 0.24, 0.95),
				"val_col": Color(0.62, 0.96, 0.82),
				"inc_bg": Color(0.14, 0.38, 0.30),
				"inc_bd": Color(0.42, 0.88, 0.72),
				"dec_bd": Color(0.36, 0.56, 0.50),
				"halo_bg": Color(0.08, 0.24, 0.18, 0.95),
				"halo_bd": Color(0.42, 0.88, 0.70, 0.90),
			}
		_:
			return {
				"accent": Color(0.90, 0.74, 0.36, 0.96),
				"badge_bg": Color(0.34, 0.24, 0.10, 0.94),
				"val_col": Color(0.98, 0.86, 0.48),
				"inc_bg": Color(0.40, 0.28, 0.10),
				"inc_bd": Color(0.92, 0.76, 0.36),
				"dec_bd": Color(0.54, 0.50, 0.42),
				"halo_bg": Color(0.22, 0.17, 0.08, 0.94),
				"halo_bd": Color(0.86, 0.70, 0.34, 0.88),
			}


func _add_assign_stepper_row(
	parent: VBoxContainer,
	tid: String,
	row_vkind: String,
	min_amt: int,
	max_amt: int,
	res_kind: String,
	min_total: int,
	max_total: int,
	optional: bool
) -> void:
	var th: Dictionary = _assign_theme_for(row_vkind)
	var ctrl_row: HBoxContainer = HBoxContainer.new()
	ctrl_row.alignment = BoxContainer.ALIGNMENT_CENTER
	ctrl_row.add_theme_constant_override("separation", 8)
	parent.add_child(ctrl_row)

	var dec_btn: Button = _styled_button(" − ", Color(0.18, 0.20, 0.28), th["dec_bd"] as Color)
	dec_btn.pressed.connect(_adjust_assign.bind(tid, -1, min_amt, max_amt, res_kind, min_total, max_total, optional))
	ctrl_row.add_child(dec_btn)
	_assign_dec_buttons[tid] = dec_btn

	var val_pill: PanelContainer = PanelContainer.new()
	var vp_style: StyleBoxFlat = StyleBoxFlat.new()
	vp_style.bg_color = th["halo_bg"] as Color
	vp_style.border_color = th["halo_bd"] as Color
	vp_style.set_border_width_all(1)
	vp_style.set_corner_radius_all(8)
	vp_style.content_margin_left = 8
	vp_style.content_margin_right = 10
	vp_style.content_margin_top = 3
	vp_style.content_margin_bottom = 3
	val_pill.add_theme_stylebox_override("panel", vp_style)
	ctrl_row.add_child(val_pill)

	var vp_row: HBoxContainer = HBoxContainer.new()
	vp_row.alignment = BoxContainer.ALIGNMENT_CENTER
	vp_row.add_theme_constant_override("separation", 6)
	val_pill.add_child(vp_row)

	if row_vkind != "":
		var tok_tex: Texture2D = TabletopAssets.token(row_vkind)
		if tok_tex != null:
			vp_row.add_child(TabletopAssets.make_icon_rect(tok_tex, Vector2(24, 24)))
		elif ArkhamIcons.has_icon(row_vkind):
			vp_row.add_child(ArkhamIcons.make_icon_label(row_vkind, 18, th["val_col"] as Color))

	var val_lbl: Label = Label.new()
	val_lbl.custom_minimum_size = Vector2(24, 0)
	val_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	val_lbl.add_theme_font_size_override("font_size", 17)
	val_lbl.modulate = th["val_col"] as Color
	val_lbl.text = str(min_amt)
	vp_row.add_child(val_lbl)
	_assign_value_labels[tid] = val_lbl

	var inc_btn: Button = _styled_button(" + ", th["inc_bg"] as Color, th["inc_bd"] as Color)
	inc_btn.pressed.connect(_adjust_assign.bind(tid, 1, min_amt, max_amt, res_kind, min_total, max_total, optional))
	ctrl_row.add_child(inc_btn)
	_assign_inc_buttons[tid] = inc_btn


func _build_assign_amounts_modal(prompt: String, payload: Dictionary) -> void:
	_modal_panel.custom_minimum_size = Vector2(680, 0)
	_assign_values.clear()
	_assign_value_labels.clear()
	_assign_bounds.clear()
	_assign_inc_buttons.clear()
	_assign_dec_buttons.clear()
	_assign_group_totals.clear()
	_assign_group_status_labels.clear()
	_assign_status_label = null

	var res_kind: String = str(payload.get("resource_kind", ""))
	var raw_groups_var: Variant = payload.get("group_totals", {})
	if raw_groups_var is Dictionary:
		for gk: Variant in (raw_groups_var as Dictionary).keys():
			_assign_group_totals[str(gk)] = int((raw_groups_var as Dictionary)[gk])
	var is_bundled: bool = not _assign_group_totals.is_empty()
	var vkind: String = "" if is_bundled else _assign_visual_kind(prompt, res_kind)
	var res_zh: String = TabletopCatalog.resource_label(res_kind if res_kind != "" else vkind)
	var targets: Array = payload.get("targets", []) as Array
	var optional: bool = bool(payload.get("optional", false))
	var bounds: Vector2i = _quantity_bounds(payload.get("quantity", {}), 999)
	var min_total: int = bounds.x
	var max_total: int = bounds.y

	var th: Dictionary = _assign_theme_for(vkind)
	if _default_panel_style != null:
		var themed_panel: StyleBoxFlat = _default_panel_style.duplicate() as StyleBoxFlat
		themed_panel.border_color = Color(0.84, 0.54, 0.88, 0.96) if is_bundled else (th["accent"] as Color)
		_modal_panel.add_theme_stylebox_override("panel", themed_panel)

	var subtitle_txt: String = (
		"伤害与恐惧需一次性同时分配完成（在任何「将承受」反应与结算之前）；确认后同步生效。"
		if is_bundled
		else ("使用各卡牌下方的「- / +」按钮分配 %s，或点击「一键默认分配」。" % res_zh)
	)
	_build_header_strip("数值分摊", TabletopCatalog.prompt_label(prompt), subtitle_txt)

	if is_bundled:
		var status_bar: HBoxContainer = HBoxContainer.new()
		status_bar.alignment = BoxContainer.ALIGNMENT_CENTER
		status_bar.add_theme_constant_override("separation", 22)
		_modal_vbox.add_child(status_bar)
		var group_order: Array[String] = ["damage", "horror"]
		for gk_raw: Variant in _assign_group_totals.keys():
			var gs: String = str(gk_raw)
			if not group_order.has(gs):
				group_order.append(gs)
		for gkey: String in group_order:
			if not _assign_group_totals.has(gkey):
				continue
			var gth: Dictionary = _assign_theme_for(gkey)
			var g_pill: PanelContainer = PanelContainer.new()
			var gp_st: StyleBoxFlat = StyleBoxFlat.new()
			gp_st.bg_color = gth["halo_bg"] as Color
			gp_st.border_color = gth["halo_bd"] as Color
			gp_st.set_border_width_all(1)
			gp_st.set_corner_radius_all(8)
			gp_st.content_margin_left = 10
			gp_st.content_margin_right = 12
			gp_st.content_margin_top = 4
			gp_st.content_margin_bottom = 4
			g_pill.add_theme_stylebox_override("panel", gp_st)
			status_bar.add_child(g_pill)

			var g_row: HBoxContainer = HBoxContainer.new()
			g_row.alignment = BoxContainer.ALIGNMENT_CENTER
			g_row.add_theme_constant_override("separation", 6)
			g_pill.add_child(g_row)
			var g_tex: Texture2D = TabletopAssets.token(gkey)
			if g_tex != null:
				g_row.add_child(TabletopAssets.make_icon_rect(g_tex, Vector2(22, 22)))
			var g_lbl: Label = Label.new()
			g_lbl.add_theme_font_size_override("font_size", 14)
			g_row.add_child(g_lbl)
			_assign_group_status_labels[gkey] = g_lbl
	else:
		var status_row: HBoxContainer = HBoxContainer.new()
		status_row.alignment = BoxContainer.ALIGNMENT_CENTER
		status_row.add_theme_constant_override("separation", 8)
		_modal_vbox.add_child(status_row)

		var header_tok_tex: Texture2D = TabletopAssets.token(vkind) if vkind != "" else null
		if header_tok_tex != null:
			status_row.add_child(TabletopAssets.make_icon_rect(header_tok_tex, Vector2(24, 24)))
		elif vkind != "" and ArkhamIcons.has_icon(vkind):
			status_row.add_child(ArkhamIcons.make_icon_label(vkind, 20, th["val_col"] as Color))

		_assign_status_label = Label.new()
		_assign_status_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		_assign_status_label.add_theme_font_size_override("font_size", 14)
		status_row.add_child(_assign_status_label)

	var cards_row: HFlowContainer = HFlowContainer.new()
	cards_row.alignment = FlowContainer.ALIGNMENT_CENTER
	cards_row.add_theme_constant_override("h_separation", 20)
	cards_row.add_theme_constant_override("v_separation", 12)
	_modal_vbox.add_child(cards_row)

	var cards_dict: Dictionary = _current_view.get("cards", {}) as Dictionary
	if is_bundled:
		# Merge `"damage:<cid>"` & `"horror:<cid>"` targets so each card renders ONCE with stacked Damage + Horror steppers!
		var card_order: Array[String] = []
		var card_entries: Dictionary = {}
		for item_var: Variant in targets:
			if not (item_var is Dictionary):
				continue
			var t: Dictionary = item_var as Dictionary
			var full_tid: String = str(t.get("target_id", ""))
			var colon_idx: int = full_tid.find(":")
			var grp: String = full_tid.substr(0, colon_idx) if colon_idx > 0 else "damage"
			var base_cid: String = full_tid.substr(colon_idx + 1) if colon_idx > 0 else full_tid
			var min_amt: int = int(t.get("min_amount", 0))
			var max_var: Variant = t.get("max_amount", null)
			var max_amt: int = -1 if max_var == null else int(max_var)
			_assign_values[full_tid] = min_amt
			_assign_bounds[full_tid] = {"min": min_amt, "max": max_amt, "group": grp}
			if not card_entries.has(base_cid):
				card_order.append(base_cid)
				card_entries[base_cid] = {}
			(card_entries[base_cid] as Dictionary)[grp] = {"tid": full_tid, "min": min_amt, "max": max_amt}

		for base_cid: String in card_order:
			var grp_map: Dictionary = card_entries[base_cid] as Dictionary
			var col: VBoxContainer = VBoxContainer.new()
			col.alignment = BoxContainer.ALIGNMENT_CENTER
			col.add_theme_constant_override("separation", 6)
			cards_row.add_child(col)

			var cinfo: Dictionary = cards_dict.get(base_cid, {}) as Dictionary
			var def_id: String = str(cinfo.get("definition_id", ""))
			var ctoks: Dictionary = cinfo.get("tokens", {}) as Dictionary
			var is_land: bool = TabletopCatalog.is_landscape(def_id)
			var csize: Vector2 = Vector2(180, 126) if is_land else Vector2(114, 158)
			var cw: CardWidget = CardWidget.new()
			col.add_child(cw)
			cw.setup(base_cid, def_id, _art_cache, csize, false, true)

			var tl_txt: String = ""
			var tl_bg: Color = Color.TRANSPARENT
			var tl_icon: String = ""
			if grp_map.has("damage"):
				var d_info: Dictionary = grp_map["damage"] as Dictionary
				var d_max: int = int(d_info["max"])
				if d_max < 0:
					var mhp: int = TabletopCatalog.card_health(def_id)
					var cdmg: int = int(ctoks.get("damage", 0))
					tl_txt = ("生命 %d/%d" % [maxi(0, mhp - cdmg), mhp]) if mhp > 0 else "承受伤害"
				else:
					tl_txt = "上限 %d" % d_max
				tl_bg = Color(0.46, 0.14, 0.18, 0.95)
				tl_icon = "damage"

			var tr_txt: String = ""
			var tr_bg: Color = Color.TRANSPARENT
			var tr_icon: String = ""
			if grp_map.has("horror"):
				var h_info: Dictionary = grp_map["horror"] as Dictionary
				var h_max: int = int(h_info["max"])
				if h_max < 0:
					var msan: int = TabletopCatalog.card_sanity(def_id)
					var chor: int = int(ctoks.get("horror", 0))
					tr_txt = ("神智 %d/%d" % [maxi(0, msan - chor), msan]) if msan > 0 else "承受恐惧"
				else:
					tr_txt = "上限 %d" % h_max
				tr_bg = Color(0.14, 0.18, 0.44, 0.95)
				tr_icon = "horror"

			cw.set_corner_badges(tl_txt, tl_bg, tr_txt, tr_bg, tl_icon, tr_icon)
			cw.set_physical_tokens(ctoks)
			_wire_card_hover(cw)

			for gkey: String in ["damage", "horror"]:
				if grp_map.has(gkey):
					var ginfo: Dictionary = grp_map[gkey] as Dictionary
					_add_assign_stepper_row(
						col,
						str(ginfo["tid"]),
						gkey,
						int(ginfo["min"]),
						int(ginfo["max"]),
						res_kind,
						min_total,
						max_total,
						optional
					)
	else:
		for item_var: Variant in targets:
			if not (item_var is Dictionary):
				continue
			var t: Dictionary = item_var as Dictionary
			var tid: String = str(t.get("target_id", ""))
			var min_amt: int = int(t.get("min_amount", 0))
			var max_var: Variant = t.get("max_amount", null)
			var max_amt: int = -1 if max_var == null else int(max_var)
			_assign_values[tid] = min_amt
			_assign_bounds[tid] = {"min": min_amt, "max": max_amt, "group": ""}

			var col: VBoxContainer = VBoxContainer.new()
			col.alignment = BoxContainer.ALIGNMENT_CENTER
			col.add_theme_constant_override("separation", 6)
			cards_row.add_child(col)

			var cinfo: Dictionary = cards_dict.get(tid, {}) as Dictionary
			var def_id: String = str(cinfo.get("definition_id", ""))
			var ctoks: Dictionary = cinfo.get("tokens", {}) as Dictionary
			var is_land: bool = TabletopCatalog.is_landscape(def_id)
			var csize: Vector2 = Vector2(180, 126) if is_land else Vector2(114, 158)
			var cw: CardWidget = CardWidget.new()
			col.add_child(cw)
			cw.setup(tid, def_id, _art_cache, csize, false, true)
			var cap_tag: String = "最多 %d" % max_amt
			if max_amt < 0:
				if vkind == "horror":
					var max_san: int = TabletopCatalog.card_sanity(def_id)
					var cur_hor: int = int(ctoks.get("horror", 0))
					cap_tag = ("神智 %d/%d" % [maxi(0, max_san - cur_hor), max_san]) if max_san > 0 else "调查员承受"
				elif vkind == "damage":
					var max_hp: int = TabletopCatalog.card_health(def_id)
					var cur_dmg: int = int(ctoks.get("damage", 0))
					cap_tag = ("生命 %d/%d" % [maxi(0, max_hp - cur_dmg), max_hp]) if max_hp > 0 else "调查员承受"
				else:
					cap_tag = "无上限"
			cw.set_corner_badges("", Color.TRANSPARENT, cap_tag, th["badge_bg"] as Color, "", vkind)
			cw.set_physical_tokens(ctoks)
			_wire_card_hover(cw)

			_add_assign_stepper_row(col, tid, vkind, min_amt, max_amt, res_kind, min_total, max_total, optional)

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
	var entries: Array = payload.get("entries", []) as Array
	var sub_msg: String = "以下卡牌满足触发条件，是否立即发动？"
	if entries.size() > 1:
		sub_msg = "当前时点共有 %d 个可用响应；结算完一个后将自动返回此时点继续响应其余卡牌。" % entries.size()
	_build_header_strip("⚡ 响应时点", timing, sub_msg, false)

	# When responding inside an active skill test (e.g. ST.2 Physical Training / ST.6 Lucky!), show live breakdown!
	var st_active_var: Variant = _current_view.get("active_skill_test", null)
	if st_active_var is Dictionary and not (st_active_var as Dictionary).is_empty():
		var st_r: Dictionary = st_active_var as Dictionary
		var r_skill: String = str(st_r.get("skill", "intellect"))
		var r_kind: String = str(st_r.get("test_kind", ""))
		var r_inv: String = str(st_r.get("investigator_id", ""))
		var r_pbase: int = int(st_r.get("printed_base_skill", int(st_r.get("base_skill", 0))))
		var r_mods: Array = st_r.get("skill_modifiers", []) as Array
		var r_diff: int = int(st_r.get("difficulty", 0))
		var r_bdiff: int = int(st_r.get("base_difficulty", r_diff))
		var r_dtgt: String = str(st_r.get("difficulty_target_card_id", ""))
		var r_dmods: Array = st_r.get("difficulty_modifiers", []) as Array
		var r_ci: Array = st_r.get("committed_icons", []) as Array
		var r_mod_tot: int = int(st_r.get("skill_modifier_total", 0))
		var r_commit_tot: int = 0
		for e_v: Variant in r_ci:
			if e_v is Dictionary:
				r_commit_tot += int((e_v as Dictionary).get("total_icons", 0))
		var r_panel: PanelContainer = PanelContainer.new()
		var rps: StyleBoxFlat = StyleBoxFlat.new()
		rps.bg_color = Color(0.05, 0.07, 0.10, 0.90)
		rps.border_color = Color(0.32, 0.38, 0.48, 0.80)
		rps.set_border_width_all(1)
		rps.set_corner_radius_all(6)
		rps.content_margin_left = 12
		rps.content_margin_right = 12
		rps.content_margin_top = 6
		rps.content_margin_bottom = 6
		r_panel.add_theme_stylebox_override("panel", rps)
		_modal_vbox.add_child(r_panel)

		var r_rt: RichTextLabel = RichTextLabel.new()
		r_rt.bbcode_enabled = true
		r_rt.fit_content = true
		r_rt.scroll_active = false
		r_rt.add_theme_font_size_override("normal_font_size", 12)
		var r_total: int = int(st_r.get("modified_skill", maxi(0, r_pbase + r_mod_tot + r_commit_tot)))
		var r_head: String = "%s 当前检定：总计 [b]%d[/b]  对比  难度 [b]%d[/b]\n" % [ArkhamIcons.bb(r_skill, 15), r_total, r_diff]
		r_rt.text = r_head + _format_skill_test_detail_bb(
			r_inv, r_skill, r_kind, r_pbase, r_mods, r_bdiff, r_diff, r_dtgt, r_dmods, r_ci, "无"
		)
		r_panel.add_child(r_rt)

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
		item_box.add_theme_constant_override("separation", 8)
		row.add_child(item_box)

		if def_id != "":
			var is_land: bool = TabletopCatalog.is_landscape(def_id)
			var cw: CardWidget = CardWidget.new()
			item_box.add_child(cw)
			cw.setup(cid, def_id, _art_cache, Vector2(126, 90) if is_land else Vector2(74, 102), false, false)
			cw.set_visual_flags(enabled, Color(0.96, 0.80, 0.32), false, false)
			_wire_card_hover(cw)

		var title: String = TabletopCatalog.ability_label(ab_id, cid, _current_view, str(entry.get("label", eid)))
		var btn: Button = _styled_button("⚡ 选择发动\n%s" % title, Color(0.48, 0.36, 0.12), Color(0.96, 0.80, 0.34))
		btn.disabled = not enabled
		btn.custom_minimum_size = Vector2(214, 66)
		btn.clip_text = true
		btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		btn.tooltip_text = title + "\n（点击选中，再点击或按下方确认按钮执行）"
		_register_armed_option(btn, "rw:" + eid, "发动：" + title, {"kind": "response_window_choice", "entry_id": eid})
		item_box.add_child(btn)

	if bool(payload.get("can_pass", true)):
		var pass_btn: Button = _styled_button("放弃响应", Color(0.18, 0.20, 0.26), Color(0.48, 0.52, 0.62))
		pass_btn.custom_minimum_size = Vector2(180, 36)
		_register_armed_option(pass_btn, "rw:__pass__", "放弃响应", {"kind": "response_window_choice", "entry_id": null})
		row.add_child(pass_btn)

	_add_armed_confirm_footer("✓ 确认执行所选响应")


# =============================================================================
# Case F: Story Choice Modal (Agenda 1a / Act 3a R1-R2 / Generic PickOption)
# =============================================================================

func _build_story_option_modal(prompt: String, payload: Dictionary) -> void:
	_modal_panel.custom_minimum_size = Vector2(720, 0)
	_build_header_strip("剧情抉择", TabletopCatalog.prompt_label(prompt), "先点击选中方案，再点击下方确认按钮（或双击所选方案）执行：")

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
		_register_armed_option(btn, "opt:" + oid, label, {"kind": "picked_option", "option_id": oid})
		opts_col.add_child(btn)

	if bool(payload.get("optional", false)):
		var skip_btn: Button = _styled_button("跳过（不选择）", Color(0.18, 0.20, 0.26), Color(0.46, 0.50, 0.60))
		_register_armed_option(skip_btn, "opt:__skip__", "跳过（不选择）", {"kind": "picked_option", "option_id": null})
		opts_col.add_child(skip_btn)

	_add_armed_confirm_footer("✓ 确认该抉择")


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
		var slot_tags: PackedStringArray = PackedStringArray()
		for item_var: Variant in cands:
			if item_var is Dictionary:
				var s_zh: String = TabletopCatalog.card_slot_zh(TabletopCatalog.card_slot(str((item_var as Dictionary).get("definition_id", ""))))
				if s_zh != "" and not slot_tags.has(s_zh):
					slot_tags.append(s_zh)
		var slot_prefix: String = ("【%s】" % " / ".join(slot_tags)) if not slot_tags.is_empty() else "槽位"
		var cnt_hint: String = ("%d 张" % min_n) if min_n == max_n else ("%d ~ %d 张" % [min_n, max_n])
		sub_txt = "%s已满 · 请选择 %s 要弃置的支援牌（仅列出与超占槽位相关的支援）：" % [slot_prefix, cnt_hint]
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
		if prompt == "slot_exact_cover":
			var slot_lbl: String = TabletopCatalog.card_slot_zh(TabletopCatalog.card_slot(def_id))
			if slot_lbl != "":
				cw.set_corner_badges(slot_lbl, Color(0.28, 0.22, 0.12, 0.94), "", Color.TRANSPARENT)
		_wire_card_hover(cw)
		cw.card_clicked.connect(func(_c: String, _d: String) -> void:
			_toggle_pick_card(eid, min_n, max_n, optional, "✓ 弃置" if prompt == "slot_exact_cover" else "✓ 已选", Color(0.68, 0.20, 0.22, 0.96) if prompt == "slot_exact_cover" else Color(0.18, 0.54, 0.36, 0.96))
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
	_build_header_strip("快速窗口", TabletopCatalog.prompt_label(prompt), "先点击选择能力，再确认执行：")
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
		_register_armed_option(btn, "gw:" + eid, title, {"kind": ans_kind, "entry_id": eid})
		_modal_vbox.add_child(btn)
	if bool(payload.get("can_pass", true)):
		var pass_btn: Button = _styled_button("跳过窗口", Color(0.18, 0.20, 0.26), Color(0.48, 0.52, 0.62))
		_register_armed_option(pass_btn, "gw:__pass__", "跳过窗口", {"kind": ans_kind, "entry_id": null})
		_modal_vbox.add_child(pass_btn)
	_add_armed_confirm_footer("✓ 确认执行")


func _register_armed_option(btn: Button, key: String, label: String, answer_payload: Dictionary) -> void:
	_armed_option_buttons[key] = btn
	btn.pressed.connect(func() -> void:
		if _armed_option_key == key:
			_emit_answer(answer_payload)
		else:
			_arm_option(key, label, answer_payload)
	)


func _arm_option(key: String, label: String, answer_payload: Dictionary) -> void:
	_armed_option_key = key
	_armed_option_label = label
	_armed_option_payload = answer_payload.duplicate(true)
	for k: Variant in _armed_option_buttons.keys():
		var b: Button = _armed_option_buttons[k] as Button
		if b == null or not is_instance_valid(b):
			continue
		var is_sel: bool = str(k) == key
		var sb: StyleBoxFlat = b.get_theme_stylebox("normal") as StyleBoxFlat
		if sb != null:
			sb.set_border_width_all(3 if is_sel else 1)
			sb.border_color = Color(0.98, 0.86, 0.34) if is_sel else Color(0.48, 0.52, 0.62)
	if _armed_confirm_btn != null and is_instance_valid(_armed_confirm_btn):
		_armed_confirm_btn.disabled = false
		var short_lbl: String = label.split("\n")[0]
		if short_lbl.length() > 26:
			short_lbl = short_lbl.substr(0, 25) + "…"
		_armed_confirm_btn.text = "✓ 确认：%s" % short_lbl


func _add_armed_confirm_footer(default_txt: String) -> void:
	var footer: HBoxContainer = HBoxContainer.new()
	footer.alignment = BoxContainer.ALIGNMENT_CENTER
	footer.add_theme_constant_override("separation", 10)
	_modal_vbox.add_child(footer)
	_armed_confirm_btn = _styled_button(default_txt, Color(0.16, 0.46, 0.34), Color(0.48, 0.92, 0.66))
	_armed_confirm_btn.custom_minimum_size = Vector2(260, 38)
	_armed_confirm_btn.disabled = true
	_armed_confirm_btn.pressed.connect(func() -> void:
		if _armed_option_key != "" and not _armed_option_payload.is_empty():
			_emit_answer(_armed_option_payload)
	)
	footer.add_child(_armed_confirm_btn)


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
			var tl: String = ""
			var tl_col: Color = Color(0.14, 0.22, 0.34, 0.94)
			if prompt_s == "commit_cards":
				tl = _commit_card_icon_badge_text(def_id, test_skill)
				tl_col = Color(0.14, 0.24, 0.38, 0.95)
			elif prompt_s == "slot_exact_cover":
				tl = TabletopCatalog.card_slot_zh(TabletopCatalog.card_slot(def_id))
				tl_col = Color(0.28, 0.22, 0.12, 0.94)
			else:
				tl = TabletopCatalog.card_hand_corner_badge(def_id, raw_type)
			cw.set_corner_badges(tl, tl_col, "", Color.TRANSPARENT)
	else:
		if max_n > 0 and _selected_entities.size() >= max_n:
			return
		_selected_entities.append(eid)
		if cw != null:
			cw.set_visual_flags(true, Color(0.98, 0.84, 0.32), true, false)
			var def_id: String = cw.definition_id
			var tl: String = ""
			var tl_col: Color = Color(0.14, 0.22, 0.34, 0.94)
			if prompt_s == "commit_cards":
				tl = _commit_card_icon_badge_text(def_id, test_skill)
				tl_col = Color(0.14, 0.24, 0.38, 0.95)
			elif prompt_s == "slot_exact_cover":
				tl = TabletopCatalog.card_slot_zh(TabletopCatalog.card_slot(def_id))
				tl_col = Color(0.28, 0.22, 0.12, 0.94)
			else:
				tl = TabletopCatalog.card_hand_corner_badge(def_id, raw_type)
			cw.set_corner_badges(tl, tl_col, tag_text, tag_col)

	var p: String = str(_current_request.get("prompt", ""))
	if p == "mulligan_cards":
		_refresh_mulligan_labels()
	elif p != "commit_cards":
		_update_generic_pick_status(min_n, max_n, optional)


func _update_generic_pick_status(min_n: int, max_n: int, optional: bool) -> void:
	var count: int = _selected_entities.size()
	var valid: bool = (count == 0 and (optional or min_n == 0)) or (count >= min_n and (max_n < 0 or count <= max_n))
	if _pick_status_label != null:
		if max_n < 0:
			_pick_status_label.text = "已选 %d 项 · 至少 %d 项" % [count, min_n]
		elif min_n == max_n:
			_pick_status_label.text = "已选 %d / %d 项" % [count, min_n]
		else:
			_pick_status_label.text = "已选 %d 项 · 要求 %d ~ %d 项" % [count, min_n, max_n]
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
	var binfo: Dictionary = _assign_bounds.get(tid, {}) as Dictionary
	var grp: String = str(binfo.get("group", ""))
	var next: int = maxi(min_amt, cur + delta)
	if max_amt >= 0:
		next = mini(max_amt, next)
	if grp != "" and _assign_group_totals.has(grp):
		var g_max: int = int(_assign_group_totals[grp])
		var other_in_grp: int = 0
		for k: Variant in _assign_values.keys():
			var ks: String = str(k)
			if ks != tid and str((_assign_bounds.get(ks, {}) as Dictionary).get("group", "")) == grp:
				other_in_grp += int(_assign_values[k])
		next = mini(maxi(min_amt, g_max - other_in_grp), next)
	elif max_total >= 0:
		var other_total: int = 0
		for k: Variant in _assign_values.keys():
			if str(k) != tid:
				other_total += int(_assign_values[k])
		var pool_cap: int = maxi(min_amt, max_total - other_total)
		next = mini(pool_cap, next)
	_assign_values[tid] = next
	var lbl_var: Variant = _assign_value_labels.get(tid, null)
	if lbl_var is Label:
		(lbl_var as Label).text = str(next)
	_update_assign_status(res_kind, min_total, max_total, optional)


func _fill_assign_greedy(targets: Array, target_total: int) -> void:
	if not _assign_group_totals.is_empty():
		for gk_var: Variant in _assign_group_totals.keys():
			var gk: String = str(gk_var)
			var g_target: int = int(_assign_group_totals[gk])
			var pref: String = gk + ":"
			var g_assigned: int = 0
			for item_var: Variant in targets:
				if not (item_var is Dictionary):
					continue
				var t: Dictionary = item_var as Dictionary
				var tid: String = str(t.get("target_id", ""))
				if not tid.begins_with(pref):
					continue
				var min_amt: int = int(t.get("min_amount", 0))
				_assign_values[tid] = min_amt
				g_assigned += min_amt
			for item_var: Variant in targets:
				if g_assigned >= g_target:
					break
				if not (item_var is Dictionary):
					continue
				var t: Dictionary = item_var as Dictionary
				var tid: String = str(t.get("target_id", ""))
				if not tid.begins_with(pref):
					continue
				var cur: int = int(_assign_values.get(tid, 0))
				var max_var: Variant = t.get("max_amount", null)
				var cap_rem: int = (g_target - g_assigned) if max_var == null else maxi(0, int(max_var) - cur)
				var take: int = mini(g_target - g_assigned, cap_rem)
				_assign_values[tid] = cur + take
				g_assigned += take
	else:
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
	if not _assign_group_totals.is_empty():
		var all_valid: bool = true
		var group_sums: Dictionary = {}
		for gk_var: Variant in _assign_group_totals.keys():
			var gk: String = str(gk_var)
			var req_g: int = int(_assign_group_totals[gk])
			var g_sum: int = 0
			for k: Variant in _assign_values.keys():
				var ks: String = str(k)
				if str((_assign_bounds.get(ks, {}) as Dictionary).get("group", "")) == gk:
					g_sum += int(_assign_values[k])
			group_sums[gk] = g_sum
			var g_ok: bool = g_sum == req_g
			if not g_ok:
				all_valid = false
			var gl_var: Variant = _assign_group_status_labels.get(gk, null)
			if gl_var is Label:
				var gl: Label = gl_var as Label
				var g_zh: String = TabletopCatalog.resource_label(gk)
				var rem_g: int = maxi(0, req_g - g_sum)
				var rem_txt: String = "已完" if rem_g == 0 else ("还剩 %d" % rem_g)
				gl.text = "%s：%d / %d（%s）" % [g_zh, g_sum, req_g, rem_txt]
				gl.modulate = Color(0.56, 0.92, 0.66) if g_ok else Color(0.98, 0.82, 0.44)
		for tid_var: Variant in _assign_values.keys():
			var tid: String = str(tid_var)
			var cur: int = int(_assign_values[tid])
			var b: Dictionary = _assign_bounds.get(tid, {}) as Dictionary
			var min_amt: int = int(b.get("min", 0))
			var max_amt: int = int(b.get("max", -1))
			var gk: String = str(b.get("group", ""))
			var g_sum: int = int(group_sums.get(gk, 0))
			var g_max: int = int(_assign_group_totals.get(gk, -1))
			var dec_var: Variant = _assign_dec_buttons.get(tid, null)
			if dec_var is Button:
				(dec_var as Button).disabled = cur <= min_amt
			var inc_var: Variant = _assign_inc_buttons.get(tid, null)
			if inc_var is Button:
				var at_card_cap: bool = max_amt >= 0 and cur >= max_amt
				var at_grp_cap: bool = g_max >= 0 and g_sum >= g_max
				(inc_var as Button).disabled = at_card_cap or at_grp_cap
		if _assign_confirm_btn != null:
			_assign_confirm_btn.disabled = not all_valid
		return

	var total: int = 0
	for v: Variant in _assign_values.values():
		total += int(v)
	var kind_zh: String = TabletopCatalog.resource_label(res_kind)
	var target_str: String = str(min_total) if min_total == max_total else "%d ~ %d" % [min_total, max_total]
	var valid: bool = (total == 0 and (optional or min_total == 0)) or (total >= min_total and (max_total < 0 or total <= max_total))
	if _assign_status_label != null:
		if max_total >= 0:
			var rem: int = maxi(0, max_total - total)
			var rem_str: String = "已全部分配" if rem == 0 else ("还可分配 %d" % rem)
			_assign_status_label.text = "待分配 %s：已分配 %d / 目标 %s（%s）" % [kind_zh, total, target_str, rem_str]
		else:
			_assign_status_label.text = "待分配 %s：已分配 %d / 目标 %s" % [kind_zh, total, target_str]
		_assign_status_label.modulate = Color(0.56, 0.92, 0.66) if valid else Color(0.96, 0.78, 0.40)
	for tid_var: Variant in _assign_values.keys():
		var tid: String = str(tid_var)
		var cur: int = int(_assign_values[tid])
		var b: Dictionary = _assign_bounds.get(tid, {}) as Dictionary
		var min_amt: int = int(b.get("min", 0))
		var max_amt: int = int(b.get("max", -1))
		var dec_var: Variant = _assign_dec_buttons.get(tid, null)
		if dec_var is Button:
			(dec_var as Button).disabled = cur <= min_amt
		var inc_var: Variant = _assign_inc_buttons.get(tid, null)
		if inc_var is Button:
			var at_card_cap: bool = max_amt >= 0 and cur >= max_amt
			var at_pool_cap: bool = max_total >= 0 and total >= max_total
			(inc_var as Button).disabled = at_card_cap or at_pool_cap
	if _assign_confirm_btn != null:
		_assign_confirm_btn.disabled = not valid


func _wire_card_hover(cw: CardWidget) -> void:
	cw.card_hovered.connect(func(cid: String, did: String, bf: bool, rect: Rect2) -> void:
		card_hovered.emit(cid, did, bf, rect)
	)
	cw.card_unhovered.connect(func(cid: String) -> void: card_unhovered.emit(cid))
	cw.card_right_clicked.connect(func(cid: String, did: String) -> void: card_right_clicked.emit(cid, did))
	cw.card_right_clicked_at.connect(func(cid: String, did: String, bf: bool, pos: Vector2) -> void:
		card_right_clicked_at.emit(cid, did, bf, pos)
	)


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
