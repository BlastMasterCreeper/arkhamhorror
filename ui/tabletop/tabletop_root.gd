extends Control

## 阿卡姆恐怖 · 第一关《聚集于此》2D 沉浸式桌面主界面
## 严格架构：全量画面由只读 ViewStateDto 驱动，全部玩家操作转为 5 类封闭 InteractionAnswer 走 Rust 内核。
## 交互体验：
## - 清晰的分区层次（顶栏 / 左侧密谋场景栏 / 中央空间棋盘 / 底部三栏驾驶舱），所有卡位按钮均由独立底栏排布，杜绝重叠；
## - 严格去重已交战敌人（单张敌人仅在威胁区呈现一次，不再与威胁卡重复）；
## - 任意卡牌支持右键上下文菜单（展示当前合法动作 + 高清放大检视 + 双面翻转 + 弃牌堆浏览）；
## - 原语级卡牌移动飞行动画 + 调查员立牌滑行 + 线索/资源/伤害/恐惧/毁灭增减飘字。

var _client: RulesBridgeClient
var _art_cache: CardArtCache
var _view_state: Dictionary = {}
var _seed_counter: int = 100
var _last_seen_test_str: String = ""
var _refresh_seq: int = 0
var _rendered_card_widgets: Dictionary = {} # card_id -> CardWidget

const DETAIL_DOCK_WIDTH: float = 388.0
const DETAIL_SAFE_RIGHT: float = 402.0

# Top HUD Bar
var _round_pill_box: PanelContainer
var _round_pill_lbl: Label
var _phase_pills: Dictionary = {}
var _last_active_phase: String = ""
var _last_round_num: int = 0
var _chaos_btn: Button
var _rng_mode_btn: Button
var _undo_btn: Button
var _last_test_btn: Button
var _status_lbl: Label
var _auto_mode_opt: OptionButton

# Middle Tabletop: Horizontal Story Strip + Spatial Location Board
var _agenda_host: HBoxContainer
var _act_host: HBoxContainer
var _act_advance_host: VBoxContainer
var _ref_host: Control
var _enc_pile_panel: PanelContainer
var _enc_deck_lbl: Label
var _enc_discard_btn: Button
var _location_board: LocationBoard

# Bottom Player Cockpit: Investigator Dashboard + Play/Threat Strip + HandFan + Action Dock
var _roland_card_host: Control
var _action_pips_box: HBoxContainer
var _health_chip: PanelContainer
var _health_lbl: Label
var _sanity_chip: PanelContainer
var _sanity_lbl: Label
var _resource_chip: PanelContainer
var _resource_lbl: Label
var _clue_chip: PanelContainer
var _clue_lbl: Label
var _player_deck_panel: PanelContainer
var _deck_lbl: Label
var _player_discard_btn: Button
var _play_panel: PanelContainer
var _slot_bar_box: HBoxContainer
var _play_cards_box: HBoxContainer
var _threat_panel: PanelContainer
var _threat_cards_box: HBoxContainer
var _hand_panel: PanelContainer
var _hand_fan: HandFan
var _basic_actions_grid: GridContainer
var _extra_actions_box: VBoxContainer
var _end_turn_btn: Button

# Overlays, Drawers, Right-Click Menu & Motion Layer
var _interaction_panel: InteractionPanel
var _preview_popup: CardPreviewPopup
var _context_menu: CardContextMenu
var _motion_layer: CardMotionLayer
var _chaos_drawer: PanelContainer
var _chaos_tokens_flow: HFlowContainer
var _log_drawer: PanelContainer
var _chronicle_text: RichTextLabel
var _audit_text: RichTextLabel
var _debug_drawer: PanelContainer
var _resolution_overlay: PanelContainer
var _resolution_title: Label
var _resolution_body: Label

# Unified Action Confirmation Bar (prevents accidental 1-click board/dock triggers)
var _confirm_bar: PanelContainer
var _confirm_title_lbl: Label
var _confirm_detail_lbl: Label
var _confirm_ok_btn: Button
var _staged_action: Dictionary = {} # {key, label, detail, aoo_warn, on_confirm: Callable}

# Hand Card Drag-to-Play Overlay State
var _dragging_card_id: String = ""
var _dragging_def_id: String = ""
var _dragging_pi_id: String = ""
var _dragging_entry_id: String = ""
var _drag_ghost: CardWidget = null
var _drag_drop_banner: PanelContainer = null
var _drag_drop_lbl: Label = null
var _drag_in_zone: bool = false
var _drag_prev_mouse: Vector2 = Vector2.ZERO


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	CardTextCatalog.ensure_loaded()
	_art_cache = CardArtCache.new()
	add_child(_art_cache)
	_build_tabletop_ui()
	_boot_rules_bridge()


func _input(event: InputEvent) -> void:
	if _dragging_card_id != "":
		if event is InputEventMouseMotion:
			_update_hand_drag(get_viewport().get_mouse_position())
			get_viewport().set_input_as_handled()
			return
		if event is InputEventMouseButton:
			var mb: InputEventMouseButton = event as InputEventMouseButton
			if mb.button_index == MOUSE_BUTTON_LEFT and not mb.pressed:
				_finish_hand_drag(get_viewport().get_mouse_position())
				get_viewport().set_input_as_handled()
				return
			elif mb.button_index == MOUSE_BUTTON_RIGHT and mb.pressed:
				_cancel_hand_drag("已取消打出")
				get_viewport().set_input_as_handled()
				return
		if event is InputEventKey:
			var dkev: InputEventKey = event as InputEventKey
			if dkev.pressed and dkev.keycode == KEY_ESCAPE:
				_cancel_hand_drag("已取消打出")
				get_viewport().set_input_as_handled()
				return


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey:
		var kev: InputEventKey = event as InputEventKey
		if kev.pressed and not kev.echo:
			if kev.keycode == KEY_ESCAPE:
				if _dragging_card_id != "":
					_cancel_hand_drag("已取消打出")
					get_viewport().set_input_as_handled()
					return
				if not _staged_action.is_empty():
					_clear_staged_action("已取消操作")
					get_viewport().set_input_as_handled()
					return
				if _motion_layer != null and _motion_layer.skip_active_dwells():
					get_viewport().set_input_as_handled()
					return
				if _context_menu != null and _context_menu.close_topmost():
					get_viewport().set_input_as_handled()
					return
				if _chaos_drawer != null and _chaos_drawer.visible:
					_chaos_drawer.visible = false
					get_viewport().set_input_as_handled()
					return
				if _log_drawer != null and _log_drawer.visible:
					_log_drawer.visible = false
					get_viewport().set_input_as_handled()
					return
				if _debug_drawer != null and _debug_drawer.visible:
					_debug_drawer.visible = false
					get_viewport().set_input_as_handled()
					return
			elif kev.keycode in [KEY_ENTER, KEY_KP_ENTER] and not _staged_action.is_empty():
				_confirm_staged_action()
				get_viewport().set_input_as_handled()
				return
			elif kev.keycode == KEY_SPACE and _motion_layer != null and _motion_layer.has_active_dwells():
				_motion_layer.skip_active_dwells()
				get_viewport().set_input_as_handled()
				return
			elif kev.ctrl_pressed and kev.keycode == KEY_Z:
				_on_undo_pressed()
				get_viewport().set_input_as_handled()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.042, 0.056, 0.074))


func _boot_rules_bridge() -> void:
	_client = RulesBridgeClient.new()
	if not _client.is_ready():
		_set_status("引擎未就绪：%s" % _client.last_error(), Color(0.96, 0.45, 0.40))
		return

	var loaded: int = _client.load_canonical_ir()
	if loaded < 0:
		_set_status("加载 FP IR 失败：%s" % _client.last_error(), Color(0.96, 0.45, 0.40))
		return

	_client.set_interactive_skill_tests(true)
	_client.set_interactive_reveal_prompts(true)
	_restart_gathering()


func _restart_gathering() -> void:
	if _client == null or not _client.is_ready():
		return
	_last_seen_test_str = ""
	_last_active_phase = ""
	_last_round_num = 0
	if _motion_layer != null:
		_motion_layer.reset_history()
	if _context_menu != null:
		_context_menu.close_all()
	if _resolution_overlay != null:
		_resolution_overlay.visible = false
	var res: Dictionary = _client.init_preset_scenario("the_gathering_full")
	if res.has("_error"):
		_set_status("初始化剧本失败：%s" % str(res["_error"]), Color(0.96, 0.45, 0.40))
		return
	var _new_seed: int = _client.randomize_rng_seed()
	var camp_res: Dictionary = _client.trigger_flow(
		"seq.campaign",
		{"step": "campaign_setup", "campaign_id": "night_of_the_zealot"},
		"",
		"inv_roland",
		_next_seed()
	)
	if camp_res.has("_error"):
		_set_status("战役 Setup 失败：%s" % str(camp_res["_error"]), Color(0.96, 0.45, 0.40))
		return
	_set_status("欢迎来到《聚集于此》· 请选择难度开始调查", Color(0.88, 0.80, 0.52))
	_refresh_view(false)


func _next_seed() -> int:
	_seed_counter += 1
	return _seed_counter


func _set_status(msg: String, color: Color = Color(0.76, 0.84, 0.78)) -> void:
	if _status_lbl != null:
		_status_lbl.text = msg
		_status_lbl.tooltip_text = msg
		_status_lbl.modulate = color


# =============================================================================
# 2D Card Game UI Construction (Clean Non-Overlapping Zones)
# =============================================================================

func _build_tabletop_ui() -> void:
	# Smooth radial Lovecraftian felt backdrop
	var bg_tex: TextureRect = TextureRect.new()
	bg_tex.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	bg_tex.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bg_tex.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	var grad: Gradient = Gradient.new()
	grad.offsets = PackedFloat32Array([0.0, 0.42, 0.78, 1.0])
	grad.colors = PackedColorArray([
		Color(0.110, 0.168, 0.178, 1.0),
		Color(0.072, 0.110, 0.125, 1.0),
		Color(0.048, 0.068, 0.088, 1.0),
		Color(0.032, 0.044, 0.060, 1.0),
	])
	var rtex: GradientTexture2D = GradientTexture2D.new()
	rtex.width = 512
	rtex.height = 512
	rtex.fill = GradientTexture2D.FILL_RADIAL
	rtex.fill_from = Vector2(0.54, 0.36)
	rtex.fill_to = Vector2(1.05, 0.98)
	rtex.gradient = grad
	bg_tex.texture = rtex
	add_child(bg_tex)

	var root_v: VBoxContainer = VBoxContainer.new()
	root_v.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	root_v.add_theme_constant_override("separation", 0)
	add_child(root_v)

	# ── 1. Slim Top HUD Bar (44px, zero crowding) ────────────────────────────
	var top_bar: PanelContainer = _make_styled_panel(
		Color(0.04, 0.055, 0.076, 0.95),
		Color(0.34, 0.28, 0.17, 0.82),
		0, 0, 10, 10, 5, 5
	)
	top_bar.custom_minimum_size = Vector2(0, 44)
	root_v.add_child(top_bar)

	var top_h: HBoxContainer = HBoxContainer.new()
	top_h.add_theme_constant_override("separation", 7)
	top_bar.add_child(top_h)

	var emblem: Label = Label.new()
	emblem.text = "✦ 聚集于此"
	emblem.add_theme_font_size_override("font_size", 14)
	emblem.modulate = Color(0.95, 0.81, 0.46)
	top_h.add_child(emblem)

	var round_box: PanelContainer = _make_styled_panel(Color(0.11, 0.14, 0.19), Color(0.46, 0.38, 0.24), 1, 9, 8, 8, 2, 2)
	_round_pill_box = round_box
	top_h.add_child(round_box)
	_round_pill_lbl = Label.new()
	_round_pill_lbl.text = "第 1 回合"
	_round_pill_lbl.add_theme_font_size_override("font_size", 11)
	_round_pill_lbl.modulate = Color(0.95, 0.92, 0.84)
	round_box.add_child(_round_pill_lbl)

	# 4-Phase Stepper
	var phase_row: HBoxContainer = HBoxContainer.new()
	phase_row.add_theme_constant_override("separation", 3)
	top_h.add_child(phase_row)
	for p_key: String in ["MYTHOS", "INVESTIGATION", "ENEMY", "UPKEEP"]:
		var p_pill: PanelContainer = _make_styled_panel(Color(0.08, 0.10, 0.13), Color(0.22, 0.25, 0.30), 1, 7, 7, 7, 2, 2)
		var p_lbl: Label = Label.new()
		p_lbl.text = _phase_short(p_key)
		p_lbl.add_theme_font_size_override("font_size", 11)
		p_pill.add_child(p_lbl)
		phase_row.add_child(p_pill)
		_phase_pills[p_key] = {"panel": p_pill, "label": p_lbl}

	# Compact clickable last skill test chip (cleanly sized, never collapses to a thin slit!)
	_last_test_btn = _make_hud_btn("", Color(0.10, 0.18, 0.22), Color(0.42, 0.72, 0.86))
	_last_test_btn.custom_minimum_size = Vector2(0, 28)
	_last_test_btn.visible = false
	_last_test_btn.pressed.connect(func() -> void: _log_drawer.visible = true)
	top_h.add_child(_last_test_btn)

	# Expanding status ticker (clips smoothly, never collides)
	_status_lbl = Label.new()
	_status_lbl.add_theme_font_size_override("font_size", 12)
	_status_lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_status_lbl.clip_text = true
	_status_lbl.custom_minimum_size = Vector2(80, 0)
	_status_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_status_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	top_h.add_child(_status_lbl)

	# Right Utility Cluster
	_chaos_btn = _make_hud_btn("🎲 混乱袋 (0)", Color(0.14, 0.13, 0.22), Color(0.56, 0.44, 0.78))
	_chaos_btn.pressed.connect(func() -> void:
		_chaos_drawer.visible = not _chaos_drawer.visible
		if _chaos_drawer.visible:
			_render_chaos_drawer()
	)
	top_h.add_child(_chaos_btn)

	_rng_mode_btn = _make_hud_btn("🔒 存档固定", Color(0.11, 0.20, 0.22), Color(0.38, 0.72, 0.78))
	_rng_mode_btn.pressed.connect(_on_toggle_rng_mode_pressed)
	top_h.add_child(_rng_mode_btn)

	_undo_btn = _make_hud_btn("↩ 撤回", Color(0.16, 0.17, 0.24), Color(0.52, 0.58, 0.80))
	_undo_btn.disabled = true
	_undo_btn.pressed.connect(_on_undo_pressed)
	top_h.add_child(_undo_btn)

	var log_btn: Button = _make_hud_btn("📜 战报", Color(0.12, 0.15, 0.20), Color(0.42, 0.48, 0.58))
	log_btn.pressed.connect(func() -> void: _log_drawer.visible = not _log_drawer.visible)
	top_h.add_child(log_btn)

	var dbg_btn: Button = _make_hud_btn("⚙ 调试", Color(0.12, 0.14, 0.18), Color(0.38, 0.42, 0.50))
	dbg_btn.pressed.connect(func() -> void: _debug_drawer.visible = not _debug_drawer.visible)
	top_h.add_child(dbg_btn)

	var restart_btn: Button = _make_hud_btn("↻ 重开", Color(0.20, 0.15, 0.12), Color(0.68, 0.50, 0.30))
	restart_btn.pressed.connect(_restart_gathering)
	top_h.add_child(restart_btn)

	# ── 2. Main Split Body: Left Tabletop Play Area + Right Fixed Card Detail Dock ──
	var body_margin: MarginContainer = MarginContainer.new()
	body_margin.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body_margin.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body_margin.add_theme_constant_override("margin_left", 8)
	body_margin.add_theme_constant_override("margin_right", 8)
	body_margin.add_theme_constant_override("margin_top", 6)
	body_margin.add_theme_constant_override("margin_bottom", 6)
	root_v.add_child(body_margin)

	var main_h: HBoxContainer = HBoxContainer.new()
	main_h.size_flags_vertical = Control.SIZE_EXPAND_FILL
	main_h.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	main_h.add_theme_constant_override("separation", 10)
	body_margin.add_child(main_h)

	# Left Main Column (Horizontal Story Strip -> Spatial Location Map -> Player Cockpit)
	var left_v: VBoxContainer = VBoxContainer.new()
	left_v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left_v.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left_v.add_theme_constant_override("separation", 6)
	main_h.add_child(left_v)

	# 2A. Horizontal Story & Encounter Strip (Agenda LEFT + Act RIGHT side-by-side!)
	var story_panel: PanelContainer = _make_styled_panel(
		Color(0.052, 0.064, 0.086, 0.88),
		Color(0.36, 0.29, 0.20, 0.78),
		1, 10, 10, 10, 6, 6
	)
	story_panel.custom_minimum_size = Vector2(0, 138)
	left_v.add_child(story_panel)

	var story_h: HBoxContainer = HBoxContainer.new()
	story_h.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	story_h.size_flags_vertical = Control.SIZE_EXPAND_FILL
	story_h.alignment = BoxContainer.ALIGNMENT_BEGIN
	story_h.add_theme_constant_override("separation", 10)
	story_panel.add_child(story_h)

	_agenda_host = HBoxContainer.new()
	_agenda_host.alignment = BoxContainer.ALIGNMENT_CENTER
	_agenda_host.add_theme_constant_override("separation", 6)
	story_h.add_child(_agenda_host)

	_act_host = HBoxContainer.new()
	_act_host.alignment = BoxContainer.ALIGNMENT_CENTER
	_act_host.add_theme_constant_override("separation", 6)
	story_h.add_child(_act_host)

	_act_advance_host = VBoxContainer.new()
	_act_advance_host.alignment = BoxContainer.ALIGNMENT_CENTER
	_act_advance_host.add_theme_constant_override("separation", 4)
	story_h.add_child(_act_advance_host)

	var story_sep: VSeparator = VSeparator.new()
	story_h.add_child(story_sep)

	_ref_host = Control.new()
	_ref_host.custom_minimum_size = Vector2(82, 114)
	_ref_host.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	story_h.add_child(_ref_host)

	var enc_col: VBoxContainer = VBoxContainer.new()
	enc_col.custom_minimum_size = Vector2(142, 0)
	enc_col.alignment = BoxContainer.ALIGNMENT_CENTER
	enc_col.add_theme_constant_override("separation", 6)
	story_h.add_child(enc_col)

	_enc_pile_panel = _make_styled_panel(Color(0.18, 0.09, 0.12, 0.92), Color(0.64, 0.28, 0.34), 1, 8, 8, 8, 6, 6)
	enc_col.add_child(_enc_pile_panel)
	var enc_v: VBoxContainer = VBoxContainer.new()
	enc_v.alignment = BoxContainer.ALIGNMENT_CENTER
	enc_v.add_theme_constant_override("separation", 2)
	_enc_pile_panel.add_child(enc_v)
	var enc_hdr_h: HBoxContainer = HBoxContainer.new()
	enc_hdr_h.alignment = BoxContainer.ALIGNMENT_CENTER
	enc_hdr_h.add_theme_constant_override("separation", 5)
	enc_v.add_child(enc_hdr_h)
	var enc_skull_tex: Texture2D = TabletopAssets.chaos_token("skull")
	if enc_skull_tex != null:
		enc_hdr_h.add_child(TabletopAssets.make_icon_rect(enc_skull_tex, Vector2(18, 18)))
	else:
		enc_hdr_h.add_child(ArkhamIcons.make_icon_label("skull", 13, Color(0.94, 0.68, 0.74)))
	var enc_title: Label = Label.new()
	enc_title.text = "遭遇牌堆"
	enc_title.add_theme_font_size_override("font_size", 11)
	enc_title.modulate = Color(0.95, 0.78, 0.78)
	enc_hdr_h.add_child(enc_title)
	_enc_deck_lbl = Label.new()
	_enc_deck_lbl.text = "26 张"
	_enc_deck_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_enc_deck_lbl.add_theme_font_size_override("font_size", 12)
	_enc_deck_lbl.modulate = Color(0.98, 0.84, 0.82)
	enc_v.add_child(_enc_deck_lbl)

	_enc_discard_btn = _make_hud_btn("📚 遭遇弃牌：0", Color(0.12, 0.11, 0.16), Color(0.42, 0.38, 0.50))
	_enc_discard_btn.add_theme_font_size_override("font_size", 11)
	_enc_discard_btn.tooltip_text = "点击浏览遭遇弃牌堆"
	_enc_discard_btn.pressed.connect(func() -> void: _open_pile_viewer("encounter_discard"))
	enc_col.add_child(_enc_discard_btn)

	var story_hint: Label = Label.new()
	story_hint.text = "密谋（左）· 场景（右）横排推进\n悬停卡牌时在右侧固定区展开详情"
	story_hint.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	story_hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	story_hint.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	story_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	CardFonts.apply_hei(story_hint, 11)
	story_hint.modulate = Color(0.62, 0.66, 0.72, 0.78)
	story_h.add_child(story_hint)

	# 2B. Spatial Location Board
	_location_board = LocationBoard.new()
	_location_board.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_location_board.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_location_board.bind_art_cache(_art_cache)
	_location_board.card_hovered.connect(_on_card_hovered)
	_location_board.card_unhovered.connect(_on_card_unhovered)
	_location_board.card_right_clicked_at.connect(_on_card_right_clicked_at)
	_location_board.window_entry_triggered.connect(_on_window_entry_direct)
	_location_board.aside_pile_clicked.connect(func() -> void: _open_pile_viewer("set_aside"))
	left_v.add_child(_location_board)

	# ── 3. Bottom Player Cockpit (336px, clearly partitioned 3-column cockpit) ─
	var cockpit: PanelContainer = _make_styled_panel(
		Color(0.045, 0.056, 0.076, 0.95),
		Color(0.42, 0.34, 0.22, 0.86),
		1, 10, 8, 8, 6, 6
	)
	cockpit.custom_minimum_size = Vector2(0, 336)
	left_v.add_child(cockpit)

	var cock_h: HBoxContainer = HBoxContainer.new()
	cock_h.add_theme_constant_override("separation", 8)
	cockpit.add_child(cock_h)

	# 3A. Left: Investigator Portrait, Action Pips, Stats & Player Piles (232px)
	var inv_col: VBoxContainer = VBoxContainer.new()
	inv_col.custom_minimum_size = Vector2(232, 0)
	inv_col.add_theme_constant_override("separation", 5)
	cock_h.add_child(inv_col)

	_roland_card_host = Control.new()
	_roland_card_host.custom_minimum_size = Vector2(228, 154)
	inv_col.add_child(_roland_card_host)

	var pips_panel: PanelContainer = _make_styled_panel(Color(0.08, 0.10, 0.14), Color(0.38, 0.31, 0.19), 1, 8, 8, 8, 4, 4)
	inv_col.add_child(pips_panel)
	var pips_h: HBoxContainer = HBoxContainer.new()
	pips_h.alignment = BoxContainer.ALIGNMENT_CENTER
	pips_h.add_theme_constant_override("separation", 7)
	pips_panel.add_child(pips_h)
	var pips_title: Label = Label.new()
	pips_title.text = "行动点"
	pips_title.add_theme_font_size_override("font_size", 11)
	pips_title.modulate = Color(0.86, 0.78, 0.56)
	pips_h.add_child(pips_title)
	_action_pips_box = HBoxContainer.new()
	_action_pips_box.add_theme_constant_override("separation", 6)
	pips_h.add_child(_action_pips_box)

	var stats_grid: GridContainer = GridContainer.new()
	stats_grid.columns = 2
	stats_grid.add_theme_constant_override("h_separation", 6)
	stats_grid.add_theme_constant_override("v_separation", 5)
	inv_col.add_child(stats_grid)

	var hp_pair: Dictionary = _add_stat_chip_pair(stats_grid, Color(0.32, 0.11, 0.13), Color(0.86, 0.36, 0.34), Color(0.98, 0.76, 0.74), "damage")
	_health_chip = hp_pair["panel"] as PanelContainer
	_health_lbl = hp_pair["label"] as Label
	var san_pair: Dictionary = _add_stat_chip_pair(stats_grid, Color(0.15, 0.16, 0.32), Color(0.56, 0.54, 0.92), Color(0.86, 0.84, 0.98), "horror")
	_sanity_chip = san_pair["panel"] as PanelContainer
	_sanity_lbl = san_pair["label"] as Label
	var res_pair: Dictionary = _add_stat_chip_pair(stats_grid, Color(0.24, 0.19, 0.10), Color(0.86, 0.70, 0.30), Color(0.98, 0.88, 0.58), "resource")
	_resource_chip = res_pair["panel"] as PanelContainer
	_resource_lbl = res_pair["label"] as Label
	var clue_pair: Dictionary = _add_stat_chip_pair(stats_grid, Color(0.11, 0.24, 0.19), Color(0.46, 0.84, 0.58), Color(0.84, 0.98, 0.86), "clue")
	_clue_chip = clue_pair["panel"] as PanelContainer
	_clue_lbl = clue_pair["label"] as Label

	var deck_info_h: HBoxContainer = HBoxContainer.new()
	deck_info_h.add_theme_constant_override("separation", 6)
	inv_col.add_child(deck_info_h)

	_player_deck_panel = _make_styled_panel(Color(0.09, 0.12, 0.17), Color(0.30, 0.38, 0.50), 1, 7, 8, 8, 4, 4)
	_player_deck_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	deck_info_h.add_child(_player_deck_panel)
	_deck_lbl = Label.new()
	_deck_lbl.text = "牌堆：28"
	_deck_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_deck_lbl.add_theme_font_size_override("font_size", 11)
	_deck_lbl.modulate = Color(0.76, 0.82, 0.90)
	_player_deck_panel.add_child(_deck_lbl)

	_player_discard_btn = _make_hud_btn("📚 弃牌：0", Color(0.12, 0.14, 0.20), Color(0.42, 0.48, 0.62))
	_player_discard_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_player_discard_btn.add_theme_font_size_override("font_size", 11)
	_player_discard_btn.tooltip_text = "点击浏览玩家弃牌堆"
	_player_discard_btn.pressed.connect(func() -> void: _open_pile_viewer("investigator_discard"))
	deck_info_h.add_child(_player_discard_btn)

	# 3B. Center: Strictly Separated 2-Tier Zone (In-Play Field ABOVE, HandFan BELOW)
	var center_cock: VBoxContainer = VBoxContainer.new()
	center_cock.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	center_cock.add_theme_constant_override("separation", 6)
	cock_h.add_child(center_cock)

	# Upper Tier (148px): Play Area (58%) + Threat Area (42%), both horizontally scrollable with dedicated footer slots!
	var field_strip: HBoxContainer = HBoxContainer.new()
	field_strip.custom_minimum_size = Vector2(0, 148)
	field_strip.add_theme_constant_override("separation", 8)
	center_cock.add_child(field_strip)

	_play_panel = _make_styled_panel(Color(0.062, 0.084, 0.112, 0.90), Color(0.24, 0.36, 0.48), 1, 8, 8, 8, 4, 4)
	_play_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_play_panel.size_flags_stretch_ratio = 1.55
	field_strip.add_child(_play_panel)
	var play_v: VBoxContainer = VBoxContainer.new()
	play_v.add_theme_constant_override("separation", 4)
	_play_panel.add_child(play_v)
	var play_hdr_h: HBoxContainer = HBoxContainer.new()
	play_hdr_h.add_theme_constant_override("separation", 8)
	play_v.add_child(play_hdr_h)
	var play_hdr_lbl: Label = _mini_section("场上支援区")
	play_hdr_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	play_hdr_h.add_child(play_hdr_lbl)
	_slot_bar_box = HBoxContainer.new()
	_slot_bar_box.add_theme_constant_override("separation", 4)
	play_hdr_h.add_child(_slot_bar_box)
	var play_scroll: ScrollContainer = ScrollContainer.new()
	play_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	play_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	play_v.add_child(play_scroll)
	_play_cards_box = HBoxContainer.new()
	_play_cards_box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_play_cards_box.add_theme_constant_override("separation", 10)
	play_scroll.add_child(_play_cards_box)

	_threat_panel = _make_styled_panel(Color(0.15, 0.065, 0.08, 0.92), Color(0.76, 0.28, 0.28), 1, 8, 8, 8, 4, 4)
	_threat_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_threat_panel.size_flags_stretch_ratio = 1.0
	_threat_panel.custom_minimum_size = Vector2(220, 0)
	field_strip.add_child(_threat_panel)
	var threat_v: VBoxContainer = VBoxContainer.new()
	threat_v.add_theme_constant_override("separation", 4)
	_threat_panel.add_child(threat_v)
	var threat_hdr_h: HBoxContainer = HBoxContainer.new()
	threat_hdr_h.add_theme_constant_override("separation", 5)
	threat_v.add_child(threat_hdr_h)
	var th_ic: Texture2D = TabletopAssets.skill_icon("combat")
	if th_ic != null:
		threat_hdr_h.add_child(TabletopAssets.make_icon_rect(th_ic, Vector2(15, 15)))
	else:
		threat_hdr_h.add_child(ArkhamIcons.make_icon_label("combat", 13, ArkhamIcons.color_for("combat")))
	var threat_hdr: Label = _mini_section("威胁区（交战敌人与持续诡计）")
	threat_hdr.modulate = Color(0.98, 0.66, 0.62)
	threat_hdr_h.add_child(threat_hdr)
	var threat_scroll: ScrollContainer = ScrollContainer.new()
	threat_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	threat_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	threat_v.add_child(threat_scroll)
	_threat_cards_box = HBoxContainer.new()
	_threat_cards_box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_threat_cards_box.add_theme_constant_override("separation", 10)
	threat_scroll.add_child(_threat_cards_box)

	# Lower Tier (182px): Framed HandFan Zone with generous hover headroom (zero overlap with Play/Threat!)
	_hand_panel = _make_styled_panel(Color(0.052, 0.066, 0.090, 0.78), Color(0.24, 0.30, 0.38, 0.75), 1, 8, 6, 6, 2, 2)
	_hand_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_hand_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	center_cock.add_child(_hand_panel)

	var hand_overlay_host: Control = Control.new()
	hand_overlay_host.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hand_overlay_host.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_hand_panel.add_child(hand_overlay_host)

	var hand_tag: Label = Label.new()
	hand_tag.text = "手牌区 · 向上拖动至牌桌打出 / 右键检视"
	hand_tag.position = Vector2(6, 2)
	hand_tag.add_theme_font_size_override("font_size", 10)
	hand_tag.modulate = Color(0.56, 0.64, 0.72, 0.85)
	hand_tag.mouse_filter = Control.MOUSE_FILTER_IGNORE
	hand_overlay_host.add_child(hand_tag)

	_hand_fan = HandFan.new()
	_hand_fan.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_hand_fan.bind_art_cache(_art_cache)
	_hand_fan.card_hovered.connect(_on_card_hovered)
	_hand_fan.card_unhovered.connect(_on_card_unhovered)
	_hand_fan.card_right_clicked_at.connect(_on_card_right_clicked_at)
	_hand_fan.card_clicked.connect(_on_hand_card_clicked)
	_hand_fan.card_drag_started.connect(_on_hand_card_drag_started)
	hand_overlay_host.add_child(_hand_fan)

	# 3C. Right: Structured Investigator Action Dock (208px)
	var dock_panel: PanelContainer = _make_styled_panel(Color(0.056, 0.074, 0.102, 0.94), Color(0.38, 0.32, 0.21), 1, 8, 8, 8, 6, 6)
	dock_panel.custom_minimum_size = Vector2(208, 0)
	cock_h.add_child(dock_panel)

	var dock_v: VBoxContainer = VBoxContainer.new()
	dock_v.add_theme_constant_override("separation", 6)
	dock_panel.add_child(dock_v)
	dock_v.add_child(_mini_section("调查行动快捷栏"))

	var dock_scroll: ScrollContainer = ScrollContainer.new()
	dock_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	dock_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	dock_v.add_child(dock_scroll)

	var dock_inner: VBoxContainer = VBoxContainer.new()
	dock_inner.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	dock_inner.add_theme_constant_override("separation", 6)
	dock_scroll.add_child(dock_inner)

	_basic_actions_grid = GridContainer.new()
	_basic_actions_grid.columns = 3
	_basic_actions_grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_basic_actions_grid.add_theme_constant_override("h_separation", 4)
	_basic_actions_grid.add_theme_constant_override("v_separation", 4)
	dock_inner.add_child(_basic_actions_grid)

	_extra_actions_box = VBoxContainer.new()
	_extra_actions_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_extra_actions_box.add_theme_constant_override("separation", 4)
	dock_inner.add_child(_extra_actions_box)

	_end_turn_btn = _make_hud_btn("结束本回合 ⏭", Color(0.24, 0.20, 0.12), Color(0.76, 0.62, 0.32))
	_end_turn_btn.custom_minimum_size = Vector2(0, 40)
	_end_turn_btn.add_theme_font_size_override("font_size", 13)
	_end_turn_btn.pressed.connect(_on_end_turn_pressed)
	dock_v.add_child(_end_turn_btn)

	# ── 3D. Reserved Fixed Right Spacer (keeps tabletop width stable; detail panel mounts above overlays at z=140 on demand!) ──
	var detail_slot: Control = Control.new()
	detail_slot.custom_minimum_size = Vector2(DETAIL_DOCK_WIDTH, 0)
	detail_slot.size_flags_vertical = Control.SIZE_EXPAND_FILL
	detail_slot.mouse_filter = Control.MOUSE_FILTER_IGNORE
	main_h.add_child(detail_slot)

	# ── 4. Top-Layer Overlays, Motion Layer & Right-Click Menu ───────────────
	_interaction_panel = InteractionPanel.new()
	_interaction_panel.bind_art_cache(_art_cache)
	_interaction_panel.set_right_safe_margin(DETAIL_SAFE_RIGHT)
	_interaction_panel.answer_submitted.connect(_on_interaction_answer_submitted)
	_interaction_panel.timeout_requested.connect(_on_interaction_timeout_requested)
	_interaction_panel.auto_dwell_showcased.connect(func(cid: String) -> void:
		if _motion_layer != null:
			_motion_layer.mark_recently_showcased(cid)
	)
	_interaction_panel.card_hovered.connect(_on_card_hovered)
	_interaction_panel.card_unhovered.connect(_on_card_unhovered)
	_interaction_panel.card_right_clicked_at.connect(_on_card_right_clicked_at)
	add_child(_interaction_panel)

	_build_chaos_drawer()
	_build_log_drawer()
	_build_debug_drawer()
	_build_resolution_overlay()
	_build_action_confirm_bar()
	_build_drag_drop_banner()

	_motion_layer = CardMotionLayer.new()
	_motion_layer.bind_art_cache(_art_cache)
	_motion_layer.right_safe_margin = DETAIL_SAFE_RIGHT
	add_child(_motion_layer)

	# Fixed-slot on-demand Card Detail Dock (mounted above InteractionPanel backdrop at z=140 so it stays bright & scrollable even during modals!)
	_preview_popup = CardPreviewPopup.new()
	_preview_popup.set_anchors_preset(Control.PRESET_RIGHT_WIDE)
	_preview_popup.offset_left = -(DETAIL_DOCK_WIDTH + 8.0)
	_preview_popup.offset_right = -8.0
	_preview_popup.offset_top = 50.0
	_preview_popup.offset_bottom = -6.0
	_preview_popup.bind_art_cache(_art_cache)
	_preview_popup.set_docked_mode(true)
	_preview_popup.inspect_requested.connect(func(cid: String, did: String, bf: bool) -> void:
		if _context_menu != null:
			_context_menu.open_inspector(cid, did, bf, _view_state)
	)
	add_child(_preview_popup)

	_context_menu = CardContextMenu.new()
	_context_menu.bind_art_cache(_art_cache)
	_context_menu.action_chosen.connect(_on_context_menu_action_chosen)
	_context_menu.pile_requested.connect(_open_pile_viewer)
	_context_menu.card_hovered.connect(_on_card_hovered)
	_context_menu.card_unhovered.connect(_on_card_unhovered)
	add_child(_context_menu)


func _build_chaos_drawer() -> void:
	_chaos_drawer = _make_styled_panel(Color(0.06, 0.07, 0.10, 0.96), Color(0.62, 0.48, 0.84), 2, 10, 14, 14, 10, 10)
	_chaos_drawer.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_chaos_drawer.offset_left = -820
	_chaos_drawer.offset_right = -410
	_chaos_drawer.offset_top = 50
	_chaos_drawer.custom_minimum_size = Vector2(410, 0)
	_chaos_drawer.z_index = 115
	_chaos_drawer.visible = false
	add_child(_chaos_drawer)

	var v: VBoxContainer = VBoxContainer.new()
	v.add_theme_constant_override("separation", 8)
	_chaos_drawer.add_child(v)

	var hdr: HBoxContainer = HBoxContainer.new()
	v.add_child(hdr)
	var lbl: Label = Label.new()
	lbl.text = "🎲 混乱袋当前标记一览"
	lbl.add_theme_font_size_override("font_size", 14)
	lbl.modulate = Color(0.92, 0.84, 0.98)
	lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hdr.add_child(lbl)
	var close_b: Button = _make_hud_btn("✕", Color(0.18, 0.18, 0.24), Color(0.45, 0.45, 0.55))
	close_b.pressed.connect(func() -> void: _chaos_drawer.visible = false)
	hdr.add_child(close_b)

	_chaos_tokens_flow = HFlowContainer.new()
	_chaos_tokens_flow.add_theme_constant_override("h_separation", 6)
	_chaos_tokens_flow.add_theme_constant_override("v_separation", 6)
	v.add_child(_chaos_tokens_flow)


func _build_log_drawer() -> void:
	_log_drawer = _make_styled_panel(Color(0.055, 0.065, 0.09, 0.96), Color(0.76, 0.64, 0.36), 2, 10, 12, 12, 10, 10)
	_log_drawer.set_anchors_preset(Control.PRESET_RIGHT_WIDE)
	_log_drawer.offset_left = -800
	_log_drawer.offset_top = 50
	_log_drawer.offset_right = -410
	_log_drawer.offset_bottom = -12
	_log_drawer.z_index = 120
	_log_drawer.visible = false
	add_child(_log_drawer)

	var v: VBoxContainer = VBoxContainer.new()
	v.add_theme_constant_override("separation", 8)
	_log_drawer.add_child(v)

	var hdr: HBoxContainer = HBoxContainer.new()
	v.add_child(hdr)
	var lbl: Label = Label.new()
	lbl.text = "📜 战役战报与交互审计"
	lbl.add_theme_font_size_override("font_size", 15)
	lbl.modulate = Color(0.95, 0.84, 0.52)
	lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hdr.add_child(lbl)
	var close_b: Button = _make_hud_btn("✕ 关闭", Color(0.18, 0.20, 0.26), Color(0.46, 0.50, 0.60))
	close_b.pressed.connect(func() -> void: _log_drawer.visible = false)
	hdr.add_child(close_b)

	var tabs: TabContainer = TabContainer.new()
	tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	v.add_child(tabs)

	_chronicle_text = RichTextLabel.new()
	_chronicle_text.name = "战役日志"
	_chronicle_text.bbcode_enabled = true
	_chronicle_text.scroll_following = true
	tabs.add_child(_chronicle_text)

	_audit_text = RichTextLabel.new()
	_audit_text.name = "交互审计"
	_audit_text.bbcode_enabled = true
	_audit_text.scroll_following = true
	tabs.add_child(_audit_text)


func _build_debug_drawer() -> void:
	_debug_drawer = _make_styled_panel(Color(0.06, 0.07, 0.10, 0.96), Color(0.45, 0.52, 0.64), 2, 10, 12, 12, 10, 10)
	_debug_drawer.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_debug_drawer.offset_left = -700
	_debug_drawer.offset_right = -410
	_debug_drawer.offset_top = 50
	_debug_drawer.z_index = 125
	_debug_drawer.visible = false
	add_child(_debug_drawer)

	var v: VBoxContainer = VBoxContainer.new()
	v.add_theme_constant_override("separation", 6)
	_debug_drawer.add_child(v)

	var hdr: HBoxContainer = HBoxContainer.new()
	v.add_child(hdr)
	var title: Label = Label.new()
	title.text = "⚙ 开发者调试工具"
	title.modulate = Color(0.84, 0.88, 0.96)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hdr.add_child(title)
	var close_b: Button = _make_hud_btn("✕", Color(0.18, 0.20, 0.26), Color(0.46, 0.50, 0.60))
	close_b.pressed.connect(func() -> void: _debug_drawer.visible = false)
	hdr.add_child(close_b)

	_auto_mode_opt = OptionButton.new()
	_auto_mode_opt.add_item("交互模式：询问 (Ask)", 0)
	_auto_mode_opt.add_item("交互模式：注册序", 1)
	_auto_mode_opt.add_item("交互模式：随机", 2)
	_auto_mode_opt.item_selected.connect(_on_auto_mode_changed)
	v.add_child(_auto_mode_opt)

	var b1: Button = _make_hud_btn("[调试] 强推密谋 1a", Color(0.24, 0.14, 0.20), Color(0.72, 0.36, 0.48))
	b1.pressed.connect(_on_drive_advance_agenda1)
	v.add_child(b1)
	var b2: Button = _make_hud_btn("[调试] 强推场景 1a（展开房屋）", Color(0.14, 0.24, 0.30), Color(0.38, 0.72, 0.88))
	b2.pressed.connect(_on_drive_advance_act1)
	v.add_child(b2)
	var b3: Button = _make_hud_btn("[调试] 召唤食尸鬼祭司", Color(0.30, 0.14, 0.14), Color(0.86, 0.36, 0.34))
	b3.pressed.connect(_on_drive_spawn_priest)
	v.add_child(b3)
	var b4: Button = _make_hud_btn("[调试] 秒杀食尸鬼祭司", Color(0.28, 0.22, 0.12), Color(0.88, 0.72, 0.36))
	b4.pressed.connect(_on_drive_defeat_priest)
	v.add_child(b4)
	var b5: Button = _make_hud_btn("切换至测卡沙盒", Color(0.14, 0.16, 0.22), Color(0.46, 0.52, 0.64))
	b5.pressed.connect(func() -> void: get_tree().change_scene_to_file("res://ui/sandbox/sandbox.tscn"))
	v.add_child(b5)


func _build_resolution_overlay() -> void:
	_resolution_overlay = _make_styled_panel(Color(0.06, 0.07, 0.10, 0.96), Color(0.92, 0.76, 0.38), 2, 12, 24, 24, 18, 18)
	_resolution_overlay.set_anchors_preset(Control.PRESET_CENTER)
	_resolution_overlay.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_resolution_overlay.grow_vertical = Control.GROW_DIRECTION_BOTH
	_resolution_overlay.custom_minimum_size = Vector2(540, 240)
	_resolution_overlay.z_index = 130
	_resolution_overlay.visible = false
	add_child(_resolution_overlay)

	var res_bg_tex: Texture2D = TabletopAssets.frame("parchment_warm")
	if res_bg_tex != null:
		var rbg: TextureRect = TextureRect.new()
		rbg.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		rbg.texture = res_bg_tex
		rbg.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		rbg.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
		rbg.modulate = Color(1.0, 0.95, 0.86, 0.14)
		rbg.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_resolution_overlay.add_child(rbg)

	var v: VBoxContainer = VBoxContainer.new()
	v.alignment = BoxContainer.ALIGNMENT_CENTER
	v.add_theme_constant_override("separation", 12)
	_resolution_overlay.add_child(v)

	_resolution_title = Label.new()
	_resolution_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_resolution_title.add_theme_font_size_override("font_size", 24)
	_resolution_title.modulate = Color(0.96, 0.84, 0.46)
	v.add_child(_resolution_title)

	_resolution_body = Label.new()
	_resolution_body.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_resolution_body.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_resolution_body.add_theme_font_size_override("font_size", 14)
	_resolution_body.modulate = Color(0.86, 0.88, 0.92)
	v.add_child(_resolution_body)

	var btn_row: HBoxContainer = HBoxContainer.new()
	btn_row.alignment = BoxContainer.ALIGNMENT_CENTER
	btn_row.add_theme_constant_override("separation", 12)
	v.add_child(btn_row)

	var replay_btn: Button = _make_hud_btn("↻ 再玩一局《聚集于此》", Color(0.18, 0.46, 0.34), Color(0.48, 0.92, 0.66))
	replay_btn.custom_minimum_size = Vector2(200, 40)
	replay_btn.pressed.connect(_restart_gathering)
	btn_row.add_child(replay_btn)

	var close_btn: Button = _make_hud_btn("查看战局与日志", Color(0.16, 0.18, 0.24), Color(0.48, 0.54, 0.64))
	close_btn.custom_minimum_size = Vector2(150, 40)
	close_btn.pressed.connect(func() -> void: _resolution_overlay.visible = false)
	btn_row.add_child(close_btn)


# =============================================================================
# Read-Only ViewState Rendering (`ViewStateDto` -> 2D Tabletop + Animations)
# =============================================================================

func _refresh_view(animate_transitions: bool = true) -> void:
	if _client == null or not _client.is_ready():
		return
	var vs: Dictionary = _client.fetch_view_state()
	if vs.has("_error"):
		_set_status("读取 ViewState 失败：%s" % str(vs["_error"]), Color(0.96, 0.45, 0.40))
		return

	# Snapshot previous visual widget coordinates BEFORE rebuilding UI so CardMotionLayer can animate diffs!
	if animate_transitions and _motion_layer != null and not _view_state.is_empty():
		var prev_rects: Dictionary = _collect_current_widget_rects()
		var prev_anchors: Dictionary = _collect_zone_anchors()
		_motion_layer.capture_before_refresh(_view_state, prev_rects, prev_anchors)
	elif not animate_transitions and _motion_layer != null:
		_motion_layer.reset_history()

	_view_state = vs
	_cancel_hand_drag("")
	_clear_staged_action("")
	_rendered_card_widgets.clear()
	_preview_popup.hide_preview()
	if _context_menu != null:
		_context_menu.close_context_menu()

	_render_top_hud()
	_render_story_dock()
	_location_board.render(_view_state)
	_merge_widget_registry(_location_board.get_card_widgets())
	_render_player_cockpit()
	_merge_widget_registry(_hand_fan.get_card_widgets())
	_render_action_dock()
	_render_chronicle_and_audit()
	if _chaos_drawer.visible:
		_render_chaos_drawer()
	_render_resolution_if_done()
	if _preview_popup != null:
		_preview_popup.refresh_view_state(_view_state)

	var pending_var: Variant = _view_state.get("pending_interaction", null)
	if pending_var is Dictionary and not (pending_var as Dictionary).is_empty():
		_interaction_panel.render_request(pending_var as Dictionary, _view_state)
	else:
		_interaction_panel.clear_request()

	# Wait 1 frame so all HBox/VBox/HandFan/LocationBoard global rects settle, then trigger flight animations!
	_refresh_seq += 1
	var my_seq: int = _refresh_seq
	if animate_transitions and _motion_layer != null:
		_trigger_deferred_animations(my_seq)


func _trigger_deferred_animations(seq: int) -> void:
	await get_tree().process_frame
	if seq != _refresh_seq or not is_inside_tree() or _motion_layer == null:
		return
	var modal_up: bool = _interaction_panel != null and _interaction_panel.is_blocking_modal_visible()
	_motion_layer.animate_after_refresh(
		_view_state,
		_rendered_card_widgets,
		_collect_zone_anchors(),
		_location_board.get_standee_node(),
		modal_up
	)


func _merge_widget_registry(map: Dictionary) -> void:
	for k: Variant in map.keys():
		_rendered_card_widgets[str(k)] = map[k]


func _collect_current_widget_rects() -> Dictionary:
	var out: Dictionary = {}
	for k: Variant in _rendered_card_widgets.keys():
		var w: Variant = _rendered_card_widgets[k]
		if is_instance_valid(w) and w is Control:
			out[str(k)] = (w as Control).get_global_rect()
	return out


func _collect_zone_anchors() -> Dictionary:
	var out: Dictionary = {}
	if _player_deck_panel != null:
		out["player_deck"] = _player_deck_panel.get_global_rect()
	if _player_discard_btn != null:
		out["player_discard"] = _player_discard_btn.get_global_rect()
	if _enc_pile_panel != null:
		out["encounter_deck"] = _enc_pile_panel.get_global_rect()
	if _enc_discard_btn != null:
		out["encounter_discard"] = _enc_discard_btn.get_global_rect()
	if _play_panel != null:
		out["play_area"] = _play_panel.get_global_rect()
	if _threat_panel != null:
		out["threat_area"] = _threat_panel.get_global_rect()
	if _hand_panel != null:
		out["hand"] = _hand_panel.get_global_rect()
	if _location_board != null:
		var br: Rect2 = _location_board.get_global_rect()
		out["board_center"] = Rect2(br.get_center() - Vector2(60, 84), Vector2(120, 168))
		out["set_aside"] = _location_board.get_aside_anchor_rect()
	if _agenda_host != null:
		out["agenda"] = _agenda_host.get_global_rect()
	if _health_chip != null:
		out["stat_health"] = _health_chip.get_global_rect()
	if _sanity_chip != null:
		out["stat_sanity"] = _sanity_chip.get_global_rect()
	if _resource_chip != null:
		out["stat_resources"] = _resource_chip.get_global_rect()
	if _clue_chip != null:
		out["stat_clues"] = _clue_chip.get_global_rect()
	return out


func _render_top_hud() -> void:
	var round_num: int = int(_view_state.get("round", 1))
	_round_pill_lbl.text = "第 %d 回合" % round_num
	if round_num != _last_round_num:
		if _last_round_num > 0 and _round_pill_box != null:
			_pulse_hud_pill(_round_pill_box, 1.20)
		_last_round_num = round_num

	var phase_step: String = str(_view_state.get("phase_step", "INVESTIGATION"))
	var active_phase: String = "INVESTIGATION" if (phase_step == "" or phase_step.begins_with("SETUP")) else phase_step
	var phase_changed: bool = (active_phase != _last_active_phase)
	for pk: Variant in _phase_pills.keys():
		var k: String = str(pk)
		var entry: Dictionary = _phase_pills[k] as Dictionary
		var p: PanelContainer = entry["panel"] as PanelContainer
		var l: Label = entry["label"] as Label
		var is_on: bool = k == active_phase
		var st: StyleBoxFlat = p.get_theme_stylebox("panel") as StyleBoxFlat
		if st != null:
			st.bg_color = Color(0.32, 0.24, 0.11) if is_on else Color(0.08, 0.10, 0.13)
			st.border_color = Color(0.98, 0.82, 0.36) if is_on else Color(0.20, 0.24, 0.30)
			st.set_border_width_all(2 if is_on else 1)
		l.modulate = Color(1.0, 0.93, 0.60) if is_on else Color(0.56, 0.60, 0.68)
		if is_on and phase_changed and _last_active_phase != "":
			_pulse_hud_pill(p, 1.26)
	_last_active_phase = active_phase

	var chaos: Dictionary = _view_state.get("chaos_bag", {}) as Dictionary
	var bag_count: int = int(chaos.get("pool_count", 0))
	_chaos_btn.text = "🎲 混乱袋 (%d)" % bag_count

	var rng_m: String = str(_view_state.get("rng_mode", "fixed_per_save"))
	var rng_seed_val: int = int(_view_state.get("rng_seed", 0))
	var rng_cur: int = int(_view_state.get("rng_cursor", 0))
	if rng_m == "full_random":
		_apply_hud_btn_style(
			_rng_mode_btn,
			Color(0.24, 0.14, 0.28),
			Color(0.78, 0.52, 0.94),
			"🎲 完全随机",
			"当前模式：完全随机（撤回重做将重新随机）。点击切换为存档固定乱数。"
		)
	else:
		_apply_hud_btn_style(
			_rng_mode_btn,
			Color(0.11, 0.21, 0.22),
			Color(0.38, 0.76, 0.80),
			"🔒 存档固定",
			"当前模式：存档固定乱数（撤回后乱数序列保持不变）\n本局种子：%d · 已消耗 %d 次乱数\n点击切换为完全随机。" % [rng_seed_val, rng_cur]
		)

	var u_depth: int = int(_view_state.get("undo_depth", 0))
	_undo_btn.disabled = u_depth <= 0
	_undo_btn.text = ("↩ 撤回(%d)" % u_depth) if u_depth > 0 else "↩ 撤回"
	_undo_btn.tooltip_text = "撤回上一步玩家操作（Ctrl+Z，当前可撤回 %d 步）" % u_depth

	var rem: Dictionary = _view_state.get("remembered", {}) as Dictionary
	var last_test: String = str(rem.get("last_skill_test", ""))
	if last_test == "":
		_last_test_btn.visible = false
	else:
		_last_test_btn.visible = true
		var ok: bool = last_test.contains("成功")
		var short_txt: String = _compact_test_plain(last_test, ok)
		_apply_hud_btn_style(
			_last_test_btn,
			Color(0.09, 0.22, 0.16) if ok else Color(0.26, 0.10, 0.12),
			Color(0.42, 0.86, 0.58) if ok else Color(0.92, 0.42, 0.38),
			short_txt,
			last_test + "\n（点击打开完整战报）"
		)
		_last_test_btn.add_theme_color_override("font_color", Color(0.68, 0.96, 0.76) if ok else Color(0.98, 0.62, 0.58))
		if last_test != _last_seen_test_str:
			_last_seen_test_str = last_test
			_last_test_btn.pivot_offset = _last_test_btn.size * 0.5
			var tw: Tween = create_tween().set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
			_last_test_btn.scale = Vector2(1.12, 1.12)
			tw.tween_property(_last_test_btn, "scale", Vector2.ONE, 0.24)


func _render_story_dock() -> void:
	_clear_children(_agenda_host)
	_clear_children(_act_host)
	_clear_children(_act_advance_host)
	_clear_children(_ref_host)

	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	var agenda_id: String = str(_view_state.get("current_agenda_id", ""))
	var act_id: String = str(_view_state.get("current_act_id", ""))
	var enabled_map: Dictionary = _enabled_window_entries()
	var pi_id: String = _active_player_window_id()

	# Horizontal Story Strip: Agenda (LEFT, 186x122) + Act (RIGHT, 186x122) side-by-side!
	if agenda_id != "" and cards_dict.has(agenda_id):
		var ainfo: Dictionary = cards_dict[agenda_id] as Dictionary
		var adef: String = str(ainfo.get("definition_id", "01105"))
		var atoks: Dictionary = ainfo.get("tokens", {}) as Dictionary
		var doom: int = int(atoks.get("doom", 0))
		var thresh: int = TabletopCatalog.doom_threshold(adef)
		var total_doom: int = 0
		for cid_k: Variant in cards_dict.keys():
			var c_map: Dictionary = cards_dict[cid_k] as Dictionary
			var c_pl: String = str(c_map.get("place", ""))
			if c_pl in ["play", "play_area", "locations", "on", "at", "location", "threat_area", "agenda_deck", "act_deck", ""]:
				total_doom += int((c_map.get("tokens", {}) as Dictionary).get("doom", 0))
		total_doom = maxi(total_doom, doom)

		var cw: CardWidget = CardWidget.new()
		cw.hover_scale = 1.03
		_agenda_host.add_child(cw)
		cw.setup(agenda_id, adef, _art_cache, Vector2(186, 122), false, true)
		_rendered_card_widgets[agenda_id] = cw
		var danger: bool = thresh > 0 and total_doom >= thresh - 1
		cw.set_visual_flags(danger, Color(0.94, 0.30, 0.44), false, false)
		var thresh_txt: String = ("阈值 %d/%d" % [total_doom, thresh]) if thresh > 0 else ("毁灭 %d" % total_doom)
		cw.set_corner_badges(
			"密谋",
			Color(0.36, 0.14, 0.22, 0.94),
			thresh_txt,
			Color(0.46, 0.16, 0.24, 0.96)
		)
		cw.set_physical_tokens(atoks)
		_wire_card_hover(cw)

	# Act Card Slot (186x122, placed directly to the RIGHT of Agenda horizontally!)
	if act_id != "" and cards_dict.has(act_id):
		var cinfo: Dictionary = cards_dict[act_id] as Dictionary
		var cdef: String = str(cinfo.get("definition_id", "01108"))
		var ctoks: Dictionary = cinfo.get("tokens", {}) as Dictionary
		var inv_clues: int = 0
		var invs: Array = _view_state.get("investigators", []) as Array
		if not invs.is_empty() and invs[0] is Dictionary:
			inv_clues = int((invs[0] as Dictionary).get("clues", 0))
		var clue_req: int = TabletopCatalog.clue_threshold(cdef)
		var adv_eid: String = "advance:%s" % act_id
		var can_adv: bool = pi_id != "" and enabled_map.has(adv_eid)

		var cw: CardWidget = CardWidget.new()
		cw.hover_scale = 1.03
		_act_host.add_child(cw)
		cw.setup(act_id, cdef, _art_cache, Vector2(186, 122), false, true)
		_rendered_card_widgets[act_id] = cw
		cw.set_visual_flags(can_adv, Color(0.98, 0.84, 0.32), false, false)
		var progress_tag: String = ("线索需求 %d/%d" % [inv_clues, clue_req]) if clue_req > 0 else "目标：击败祭司"
		cw.set_corner_badges(
			"场景",
			Color(0.14, 0.28, 0.42, 0.94),
			progress_tag,
			Color(0.16, 0.32, 0.44, 0.96) if not can_adv else Color(0.68, 0.50, 0.12, 0.98)
		)
		cw.set_physical_tokens(ctoks)
		if can_adv:
			cw.card_clicked.connect(func(_c: String, _d: String) -> void: _on_window_entry_direct(pi_id, adv_eid))
			var adv_btn: Button = _make_hud_btn("✦ 推进\n当前场景！", Color(0.64, 0.46, 0.12), Color(0.98, 0.84, 0.34))
			adv_btn.custom_minimum_size = Vector2(96, 68)
			adv_btn.pressed.connect(func() -> void: _on_window_entry_direct(pi_id, adv_eid))
			_act_advance_host.add_child(adv_btn)
		_wire_card_hover(cw)

	# Scenario Reference Mini Card (01104)
	var ref_cw: CardWidget = CardWidget.new()
	ref_cw.hover_scale = 1.05
	_ref_host.add_child(ref_cw)
	ref_cw.setup("c_ref", "01104", _art_cache, Vector2(82, 114), false, false)
	_rendered_card_widgets["c_ref"] = ref_cw
	_wire_card_hover(ref_cw)

	var enc_deck_n: int = 0
	var enc_disc_n: int = 0
	for cid_var: Variant in cards_dict.keys():
		var c: Dictionary = cards_dict[cid_var] as Dictionary
		var pl: String = str(c.get("place", ""))
		if pl == "encounter_deck":
			enc_deck_n += 1
		elif pl == "encounter_discard":
			enc_disc_n += 1
	_enc_deck_lbl.text = "%d 张" % enc_deck_n
	_enc_discard_btn.text = "📚 遭遇弃牌：%d" % enc_disc_n


func _render_player_cockpit() -> void:
	_clear_children(_roland_card_host)
	_clear_children(_action_pips_box)
	_clear_children(_play_cards_box)
	_clear_children(_threat_cards_box)

	var invs: Array = _view_state.get("investigators", []) as Array
	if invs.is_empty() or not (invs[0] is Dictionary):
		return
	var inv: Dictionary = invs[0] as Dictionary
	var inv_id: String = str(inv.get("card_id", "inv_roland"))
	var inv_def: String = str(inv.get("definition_id", "01501"))
	var acts_left: int = int(inv.get("actions_remaining", 0))
	var dmg: int = int(inv.get("damage", 0))
	var hor: int = int(inv.get("horror", 0))
	var max_hp: int = TabletopCatalog.card_health(inv_def)
	var max_san: int = TabletopCatalog.card_sanity(inv_def)
	var resources: int = int(inv.get("resources", 0))
	var clues: int = int(inv.get("clues", 0))

	# Investigator Portrait Card (226x152)
	var rcw: CardWidget = CardWidget.new()
	rcw.hover_scale = 1.03
	_roland_card_host.add_child(rcw)
	rcw.setup(inv_id, inv_def, _art_cache, Vector2(226, 152), false, false)
	_rendered_card_widgets[inv_id] = rcw
	_wire_card_hover(rcw)

	for i: int in range(3):
		var lit: bool = i < acts_left
		var pip_col: Color = Color(0.98, 0.82, 0.34) if lit else Color(0.30, 0.34, 0.42)
		_action_pips_box.add_child(ArkhamIcons.make_icon_label("action", 18, pip_col))
	var act_num: Label = Label.new()
	act_num.text = "%d/3" % acts_left
	act_num.add_theme_font_size_override("font_size", 12)
	act_num.modulate = Color(0.94, 0.86, 0.58) if acts_left > 0 else Color(0.54, 0.58, 0.66)
	_action_pips_box.add_child(act_num)

	_health_lbl.text = "生命 %d/%d" % [maxi(0, max_hp - dmg), max_hp]
	_sanity_lbl.text = "神智 %d/%d" % [maxi(0, max_san - hor), max_san]
	_resource_lbl.text = "资源 %d" % resources
	_clue_lbl.text = "线索 %d" % clues
	_deck_lbl.text = "牌堆：%d 张" % int(inv.get("deck_count", 0))
	_player_discard_btn.text = "📚 弃牌：%d" % int(inv.get("discard_count", 0))

	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	var enabled_map: Dictionary = _enabled_window_entries()
	var pi_id: String = _active_player_window_id()

	# ── Play Area Assets (each inside a VBoxContainer slot: 76x100 card + dedicated 24px action row!) ──
	var play_ids: Array = inv.get("play_card_ids", []) as Array
	_render_equipment_slot_bar(play_ids, cards_dict)
	if play_ids.is_empty():
		var empty_l: Label = Label.new()
		empty_l.text = "（暂无场上支援 · 从下方手牌区向上拖动打出支援卡）"
		empty_l.add_theme_font_size_override("font_size", 12)
		empty_l.modulate = Color(0.50, 0.56, 0.64)
		_play_cards_box.add_child(empty_l)
	else:
		for cid_var: Variant in play_ids:
			var cid: String = str(cid_var)
			var cinfo: Dictionary = cards_dict.get(cid, {}) as Dictionary
			var def_id: String = str(cinfo.get("definition_id", ""))
			var exh: bool = bool(cinfo.get("exhausted", false))
			var toks: Dictionary = cinfo.get("tokens", {}) as Dictionary
			var activate_eids: Array[String] = _find_all_activate_entries_for_card(cid, enabled_map)
			var can_act: bool = pi_id != "" and not activate_eids.is_empty()

			var slot_v: VBoxContainer = VBoxContainer.new()
			slot_v.alignment = BoxContainer.ALIGNMENT_BEGIN
			slot_v.add_theme_constant_override("separation", 3)
			_play_cards_box.add_child(slot_v)

			var cw: CardWidget = CardWidget.new()
			cw.hover_scale = 1.05
			slot_v.add_child(cw)
			cw.setup(cid, def_id, _art_cache, Vector2(80, 104), false, true)
			_rendered_card_widgets[cid] = cw
			cw.set_visual_flags(can_act, Color(0.98, 0.78, 0.32), false, exh)

			cw.set_corner_badges("", Color.TRANSPARENT, "", Color.TRANSPARENT)
			cw.set_physical_tokens(toks)

			if can_act:
				var first_eid: String = activate_eids[0]
				cw.card_clicked.connect(func(_c: String, _d: String) -> void: _on_window_entry_direct(pi_id, first_eid))
				var act_row: HBoxContainer = HBoxContainer.new()
				act_row.alignment = BoxContainer.ALIGNMENT_CENTER
				act_row.add_theme_constant_override("separation", 3)
				slot_v.add_child(act_row)
				var pill: Control = CardWidget.make_action_pill_control(
					{"entry_id": first_eid, "icon": "action", "label": "使用", "bg": Color(0.64, 0.36, 0.12, 0.96)},
					func(ent: String) -> void: _on_window_entry_direct(pi_id, ent)
				)
				act_row.add_child(pill)
			_wire_card_hover(cw)

	# ── Threat Area (STRICTLY DEDUPLICATED: engaged enemies NEVER render twice!) ──
	var engs: Array = _view_state.get("engagements", []) as Array
	var engaged_ids: Array[String] = []
	var seen_threat: Dictionary = {}
	for e_var: Variant in engs:
		if e_var is Dictionary and str((e_var as Dictionary).get("investigator_id", "")) == inv_id:
			var eid_s: String = str((e_var as Dictionary).get("enemy_id", ""))
			if eid_s != "" and not seen_threat.has(eid_s):
				seen_threat[eid_s] = true
				engaged_ids.append(eid_s)

	var non_engaged_threats: Array[String] = []
	for tid_var: Variant in inv.get("threat_card_ids", []) as Array:
		var tid_s: String = str(tid_var)
		if tid_s != "" and not seen_threat.has(tid_s):
			seen_threat[tid_s] = true
			non_engaged_threats.append(tid_s)

	if engaged_ids.is_empty() and non_engaged_threats.is_empty():
		var safe_l: Label = Label.new()
		safe_l.text = "（无交战敌人或持续诡计）"
		safe_l.add_theme_font_size_override("font_size", 12)
		safe_l.modulate = Color(0.56, 0.52, 0.56)
		_threat_cards_box.add_child(safe_l)
	else:
		for eid: String in engaged_ids:
			var einfo: Dictionary = cards_dict.get(eid, {}) as Dictionary
			var edef: String = str(einfo.get("definition_id", ""))
			var eexh: bool = bool(einfo.get("exhausted", false))
			var etoks: Dictionary = einfo.get("tokens", {}) as Dictionary
			var edmg: int = int(etoks.get("damage", 0))
			var emax: int = TabletopCatalog.card_health(edef)

			var slot_v: VBoxContainer = VBoxContainer.new()
			slot_v.alignment = BoxContainer.ALIGNMENT_BEGIN
			slot_v.add_theme_constant_override("separation", 3)
			_threat_cards_box.add_child(slot_v)

			var ew: CardWidget = CardWidget.new()
			ew.hover_scale = 1.05
			slot_v.add_child(ew)
			ew.setup(eid, edef, _art_cache, Vector2(80, 104), false, true)
			_rendered_card_widgets[eid] = ew
			ew.set_visual_flags(not eexh, Color(0.96, 0.32, 0.28), false, eexh)
			var rem_hp: int = maxi(0, emax - edmg)
			ew.set_corner_badges(
				"",
				Color(0.42, 0.12, 0.14, 0.96),
				("[health] %d/%d" % [rem_hp, emax]) if emax > 0 else "",
				Color(0.48, 0.14, 0.16, 0.96),
				"skull"
			)
			ew.set_physical_tokens(etoks)

			var fight_eid: String = "basic:fight:%s" % eid
			var evade_eid: String = "basic:evade:%s" % eid
			var can_fight: bool = pi_id != "" and enabled_map.has(fight_eid)
			var can_evade: bool = pi_id != "" and enabled_map.has(evade_eid)
			if can_fight or can_evade:
				var e_row: HBoxContainer = HBoxContainer.new()
				e_row.alignment = BoxContainer.ALIGNMENT_CENTER
				e_row.add_theme_constant_override("separation", 3)
				slot_v.add_child(e_row)
				if can_fight:
					e_row.add_child(CardWidget.make_action_pill_control(
						{"entry_id": fight_eid, "icon": "combat", "label": "攻", "bg": Color(0.56, 0.18, 0.14, 0.96)},
						func(ent: String) -> void: _on_window_entry_direct(pi_id, ent)
					))
					ew.card_clicked.connect(func(_c: String, _d: String) -> void: _on_window_entry_direct(pi_id, fight_eid))
				if can_evade:
					e_row.add_child(CardWidget.make_action_pill_control(
						{"entry_id": evade_eid, "icon": "agility", "label": "躲", "bg": Color(0.10, 0.40, 0.28, 0.96)},
						func(ent: String) -> void: _on_window_entry_direct(pi_id, ent)
					))
			_wire_card_hover(ew)

		for tid: String in non_engaged_threats:
			var tinfo: Dictionary = cards_dict.get(tid, {}) as Dictionary
			var tdef: String = str(tinfo.get("definition_id", ""))
			var ttoks: Dictionary = tinfo.get("tokens", {}) as Dictionary
			var t_acts: Array[String] = _find_all_activate_entries_for_card(tid, enabled_map)

			var slot_v: VBoxContainer = VBoxContainer.new()
			slot_v.alignment = BoxContainer.ALIGNMENT_BEGIN
			slot_v.add_theme_constant_override("separation", 3)
			_threat_cards_box.add_child(slot_v)

			var tw_card: CardWidget = CardWidget.new()
			tw_card.hover_scale = 1.05
			slot_v.add_child(tw_card)
			tw_card.setup(tid, tdef, _art_cache, Vector2(80, 104), false, true)
			_rendered_card_widgets[tid] = tw_card
			tw_card.set_visual_flags(true, Color(0.76, 0.36, 0.86), false, false)
			tw_card.set_corner_badges("⚠", Color(0.46, 0.16, 0.56, 0.96), "", Color.TRANSPARENT)
			tw_card.set_physical_tokens(ttoks)

			if pi_id != "" and not t_acts.is_empty():
				var first_t: String = t_acts[0]
				var t_row: HBoxContainer = HBoxContainer.new()
				t_row.alignment = BoxContainer.ALIGNMENT_CENTER
				slot_v.add_child(t_row)
				t_row.add_child(CardWidget.make_action_pill_control(
					{"entry_id": first_t, "icon": "action", "label": "解除", "bg": Color(0.44, 0.24, 0.56, 0.96)},
					func(ent: String) -> void: _on_window_entry_direct(pi_id, ent)
				))
				tw_card.card_clicked.connect(func(_c: String, _d: String) -> void: _on_window_entry_direct(pi_id, first_t))
			_wire_card_hover(tw_card)

	# ── Arched Interactive HandFan ──
	var hand_ids: Array = inv.get("hand_card_ids", []) as Array
	var hand_items: Array[Dictionary] = []
	for hid_var: Variant in hand_ids:
		var hid: String = str(hid_var)
		var hinfo: Dictionary = cards_dict.get(hid, {}) as Dictionary
		var hdef: String = str(hinfo.get("definition_id", ""))
		var play_eid: String = _find_play_entry_for_card(hid, enabled_map)
		var playable: bool = pi_id != "" and play_eid != ""
		hand_items.append({
			"card_id": hid,
			"definition_id": hdef,
			"card_type": str(hinfo.get("card_type", "")),
			"playable": playable,
			"selectable": false,
			"selected": false,
			"badge_text": "↑ 拖出" if playable else "",
			"badge_color": Color(0.14, 0.52, 0.62, 0.96),
		})
	_hand_fan.render_hand(hand_items)


func _render_action_dock() -> void:
	_clear_children(_basic_actions_grid)
	_clear_children(_extra_actions_box)
	var rem: Dictionary = _view_state.get("remembered", {}) as Dictionary
	var has_resolution: bool = rem.has("scenario_resolution")
	var invs: Array = _view_state.get("investigators", []) as Array
	var has_loc: bool = not invs.is_empty() and str((invs[0] as Dictionary).get("location_id", "")) != ""
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if not (pend_var is Dictionary):
		_end_turn_btn.disabled = has_resolution or not has_loc
		if not _end_turn_btn.disabled:
			_apply_end_turn_btn_style(
				Color(0.56, 0.40, 0.12),
				Color(0.98, 0.84, 0.36),
				"✨ 推进至下一回合 ⏭",
				13,
				"立即推进至敌军 / 补给 / 神话阶段"
			)
		return
	var pend: Dictionary = pend_var as Dictionary
	var pi_id: String = str(pend.get("interaction_id", ""))
	var payload_var: Variant = pend.get("payload", {})
	if not (payload_var is Dictionary):
		_end_turn_btn.disabled = true
		return
	var payload: Dictionary = payload_var as Dictionary
	if str(payload.get("kind", "")) != "player_window":
		_end_turn_btn.disabled = true
		return

	var entries: Array = payload.get("entries", []) as Array
	var has_forfeit_entry: bool = false
	for item_var: Variant in entries:
		if not (item_var is Dictionary):
			continue
		var entry: Dictionary = item_var as Dictionary
		var eid: String = str(entry.get("entry_id", ""))
		var kind_s: String = str(entry.get("kind", ""))
		if kind_s == "play":
			continue
		if eid == "basic:end_turn":
			has_forfeit_entry = bool(entry.get("enabled", false))
			continue

		var ab_id: String = str(entry.get("ability_id", ""))
		var cid: String = str(entry.get("card_id", ""))
		var enabled: bool = bool(entry.get("enabled", true))
		var reason: String = str(entry.get("disabled_reason", ""))
		var full_label: String = TabletopCatalog.ability_label(ab_id, cid, _view_state, str(entry.get("label", eid)))
		var tip: String = full_label
		if not enabled and reason != "":
			tip += "（不可用：%s）" % TabletopCatalog.disabled_reason_label(reason)

		# Compact 2-column grid for Draw / Resource / Investigate!
		var is_compact_basic: bool = (
			eid == "basic:draw"
			or eid == "basic:resource"
			or eid.begins_with("basic:investigate:")
		)
		if is_compact_basic:
			var short_lbl: String = "🔍 调查" if eid.begins_with("basic:investigate:") else ("🃏 抽牌" if eid == "basic:draw" else "💰 资源")
			var bg: Color = Color(0.28, 0.14, 0.34) if eid.begins_with("basic:investigate:") else (Color(0.12, 0.22, 0.32) if eid == "basic:draw" else Color(0.26, 0.20, 0.10))
			var bd: Color = Color(0.76, 0.44, 0.88) if eid.begins_with("basic:investigate:") else (Color(0.40, 0.72, 0.90) if eid == "basic:draw" else Color(0.88, 0.72, 0.32))
			var b: Button = _make_hud_btn(short_lbl, bg, bd)
			b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			b.custom_minimum_size = Vector2(0, 30)
			b.disabled = not enabled
			b.tooltip_text = tip
			b.add_theme_font_size_override("font_size", 11)
			b.pressed.connect(func() -> void: _on_window_entry_direct(pi_id, eid))
			_basic_actions_grid.add_child(b)
			continue

		var bg2: Color = Color(0.12, 0.22, 0.30)
		var bd2: Color = Color(0.36, 0.66, 0.80)
		if eid.begins_with("advance:"):
			bg2 = Color(0.46, 0.34, 0.10)
			bd2 = Color(0.96, 0.80, 0.32)
		elif eid.begins_with("basic:fight:") or eid.begins_with("activate:"):
			bg2 = Color(0.38, 0.16, 0.14)
			bd2 = Color(0.88, 0.42, 0.34)
		elif eid.begins_with("basic:evade:"):
			bg2 = Color(0.10, 0.32, 0.24)
			bd2 = Color(0.38, 0.86, 0.62)
		elif eid.begins_with("basic:move:"):
			bg2 = Color(0.12, 0.28, 0.22)
			bd2 = Color(0.36, 0.82, 0.56)

		var disp: String = full_label
		if not enabled and reason != "":
			disp += " [%s]" % TabletopCatalog.disabled_reason_label(reason)
		var btn: Button = _make_hud_btn(disp, bg2, bd2)
		btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		btn.clip_text = true
		btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		btn.tooltip_text = tip
		btn.disabled = not enabled
		btn.add_theme_font_size_override("font_size", 11)
		btn.pressed.connect(func() -> void: _on_window_entry_direct(pi_id, eid))
		_extra_actions_box.add_child(btn)

	# Style End Turn / Voluntary Action Forfeit button clearly
	var can_pass: bool = bool(payload.get("can_pass", true))
	var can_end_turn: bool = has_forfeit_entry or can_pass
	_end_turn_btn.disabled = not can_end_turn
	var acts_left: int = 0
	if not invs.is_empty() and invs[0] is Dictionary:
		acts_left = int((invs[0] as Dictionary).get("actions_remaining", 0))
	if acts_left <= 0 and can_pass:
		_apply_end_turn_btn_style(
			Color(0.56, 0.40, 0.12),
			Color(0.98, 0.84, 0.36),
			"✨ 结束本回合 ⏭",
			14,
			"跳过剩余快速/免费窗口，立即结束调查回合并推进至敌军 / 补给 / 神话阶段"
		)
	elif acts_left > 0 and can_end_turn:
		_apply_end_turn_btn_style(
			Color(0.32, 0.22, 0.11),
			Color(0.88, 0.68, 0.34),
			"⏭ 放弃剩余 %d 行动 · 结束回合" % acts_left,
			12,
			"主动放弃当前剩余的 %d 点行动并立即结束调查回合（不触发借机攻击）" % acts_left
		)
	else:
		_apply_end_turn_btn_style(
			Color(0.18, 0.16, 0.14),
			Color(0.56, 0.48, 0.30),
			"结束本回合 ⏭",
			13,
			""
		)


func _render_chaos_drawer() -> void:
	_clear_children(_chaos_tokens_flow)
	var chaos: Dictionary = _view_state.get("chaos_bag", {}) as Dictionary
	var toks: Array = chaos.get("pool_tokens", []) as Array
	if toks.is_empty():
		var empty_l: Label = Label.new()
		empty_l.text = "混乱袋尚未组装（选择战役难度后自动装入）"
		empty_l.modulate = Color(0.68, 0.72, 0.78)
		_chaos_tokens_flow.add_child(empty_l)
		return
	for t_var: Variant in toks:
		var t_str: String = str(t_var)
		var meta: Dictionary = TabletopCatalog.chaos_token_meta(t_str)
		var coin_tex: Texture2D = TabletopAssets.chaos_token(t_str)
		if coin_tex != null:
			var icon_wrap: PanelContainer = _make_styled_panel(
				Color(0.05, 0.06, 0.09, 0.65),
				meta["border"] as Color,
				1, 22, 2, 2, 2, 2
			)
			icon_wrap.custom_minimum_size = Vector2(44, 44)
			icon_wrap.tooltip_text = str(meta["name"])
			var tr: TextureRect = TabletopAssets.make_icon_rect(coin_tex, Vector2(38, 38), str(meta["name"]))
			icon_wrap.add_child(tr)
			_chaos_tokens_flow.add_child(icon_wrap)
		else:
			var coin: PanelContainer = _make_styled_panel(
				meta["bg"] as Color,
				meta["border"] as Color,
				2, 22, 4, 4, 4, 4
			)
			coin.custom_minimum_size = Vector2(44, 44)
			var l: Label = Label.new()
			l.text = str(meta["glyph"])
			l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
			l.add_theme_font_size_override("font_size", 15)
			l.modulate = Color(0.98, 0.96, 0.92)
			l.tooltip_text = str(meta["name"])
			coin.add_child(l)
			_chaos_tokens_flow.add_child(coin)


func _render_chronicle_and_audit() -> void:
	var log_lines: PackedStringArray = PackedStringArray()
	var rng_m: String = str(_view_state.get("rng_mode", "fixed_per_save"))
	var rng_seed_val: int = int(_view_state.get("rng_seed", 0))
	var rng_cur: int = int(_view_state.get("rng_cursor", 0))
	var mode_zh: String = "完全随机" if rng_m == "full_random" else "存档固定乱数"
	log_lines.append("[b]— 随机系统 —[/b]")
	log_lines.append("• 模式：[color=#70d8e0]%s[/color] · 种子 [color=#f0d070]%d[/color] · 指针 #%d" % [mode_zh, rng_seed_val, rng_cur])
	log_lines.append("\n[b]— 剧本战报 —[/b]")
	var clog: Array = _view_state.get("chronicle_log", []) as Array
	if clog.is_empty():
		log_lines.append("（暂无记录）")
	else:
		for entry_var: Variant in clog:
			if entry_var is Dictionary:
				var e: Dictionary = entry_var as Dictionary
				var raw_txt: String = str(e.get("text", ""))
				var localized: String = _localize_log_text(raw_txt)
				var formatted: String = ArkhamIcons.format_bbcode(localized, 13)
				var r_num: int = int(e.get("round", 0))
				if localized.begins_with("━━"):
					log_lines.append("\n[color=#f2cf6c][b]%s[/b][/color]" % formatted)
				else:
					var col_hex: String = _log_entry_color_hex(localized)
					log_lines.append("[color=#7a8494][R%d][/color] [color=%s]%s[/color]" % [r_num, col_hex, formatted])
	var rem: Dictionary = _view_state.get("remembered", {}) as Dictionary
	if not rem.is_empty():
		log_lines.append("\n[b]— 战役记忆 —[/b]")
		for k: Variant in rem.keys():
			var ks: String = str(k)
			if ks == "last_chaos_reveal":
				continue
			var k_zh: String = _localize_memory_key(ks)
			var v_zh: String = _localize_memory_value(ks, str(rem[k]))
			log_lines.append("• %s：[color=#f0d070]%s[/color]" % [k_zh, ArkhamIcons.format_bbcode(v_zh, 13)])
	_chronicle_text.text = "\n".join(log_lines)

	var audit_lines: PackedStringArray = PackedStringArray()
	var audits: Array = _client.fetch_interaction_log()
	for item_var: Variant in audits:
		if item_var is Dictionary:
			var a: Dictionary = item_var as Dictionary
			var tag: String = "自动" if bool(a.get("auto_confirmed", false)) else ("超时" if bool(a.get("used_default", false)) else "玩家")
			audit_lines.append("• [%s] %s" % [tag, TabletopCatalog.prompt_label(str(a.get("prompt", "")))])
	_audit_text.text = "\n".join(audit_lines)


func _render_resolution_if_done() -> void:
	var rem: Dictionary = _view_state.get("remembered", {}) as Dictionary
	if not rem.has("scenario_resolution"):
		_resolution_overlay.visible = false
		return
	var res_code: String = str(rem["scenario_resolution"])
	_resolution_overlay.visible = true
	match res_code:
		"R1":
			_resolution_title.text = "🔥 结局 1 · 宅邸化为灰烬"
			_resolution_body.text = "你听从了丽塔·钱德勒的警告，将吞噬一切的宅邸付之一炬。食尸鬼祭司已伏诛，第一幕《聚集于此》胜利通关！"
		"R2":
			_resolution_title.text = "🏛 结局 2 · 宅邸仍旧矗立"
			_resolution_body.text = "你击败了食尸鬼祭司并拒绝烧毁你的家。虽然保住了宅邸，但丽塔对你充满戒心……第一幕《聚集于此》胜利通关！"
		"R3_AGENDA_TIMEOUT":
			_resolution_title.text = "☠ 密谋失控 · 食尸鬼涌出"
			_resolution_body.text = "毁灭标记已满，成群食尸鬼冲破房屋涌入阿卡姆街道。"
		"R_DEFEATED":
			_resolution_title.text = "💀 调查员被击败"
			_resolution_body.text = "罗兰·班克斯在书房深处的恐怖中倒下了。"
		_:
			_resolution_title.text = "第一幕结束 · %s" % res_code
			_resolution_body.text = "已抵达剧本结局记录：%s" % res_code


# =============================================================================
# Right-Click Context Menu, Pinned Inspector & Pile Viewer Handlers
# =============================================================================

func _on_card_right_clicked_at(card_id: String, definition_id: String, back_face: bool, screen_pos: Vector2) -> void:
	_preview_popup.hide_preview()
	var legal_actions: Array[Dictionary] = _collect_legal_actions_for_card(card_id, definition_id)
	_context_menu.open_for_card(card_id, definition_id, back_face, screen_pos, _view_state, legal_actions)


func _collect_legal_actions_for_card(card_id: String, _definition_id: String) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if not (pend_var is Dictionary):
		return out
	var pend: Dictionary = pend_var as Dictionary
	var pi_id: String = str(pend.get("interaction_id", ""))
	var payload_var: Variant = pend.get("payload", {})
	if not (payload_var is Dictionary):
		return out
	var payload: Dictionary = payload_var as Dictionary
	var kind: String = str(payload.get("kind", ""))

	if kind == "player_window":
		for item_var: Variant in payload.get("entries", []) as Array:
			if not (item_var is Dictionary):
				continue
			var e: Dictionary = item_var as Dictionary
			var eid: String = str(e.get("entry_id", ""))
			var ecid: String = str(e.get("card_id", ""))
			var matches: bool = (
				ecid == card_id
				or eid == "basic:investigate:%s" % card_id
				or eid == "basic:move:%s" % card_id
				or eid == "basic:fight:%s" % card_id
				or eid == "basic:evade:%s" % card_id
				or eid == "basic:engage:%s" % card_id
				or eid == "advance:%s" % card_id
			)
			if not matches:
				continue
			var enabled: bool = bool(e.get("enabled", false))
			var reason: String = str(e.get("disabled_reason", ""))
			var ab_id: String = str(e.get("ability_id", ""))
			var lbl: String = TabletopCatalog.ability_label(ab_id, ecid, _view_state, str(e.get("label", eid)))
			var bg: Color = Color(0.14, 0.34, 0.42)
			var prefix: String = "▶ "
			if str(e.get("kind", "")) == "play":
				prefix = "🃏 打出："
				bg = Color(0.12, 0.36, 0.44)
			elif eid.begins_with("basic:fight:") or eid.begins_with("activate:"):
				prefix = "⚔ "
				bg = Color(0.46, 0.16, 0.14)
			elif eid.begins_with("basic:evade:"):
				prefix = "💨 "
				bg = Color(0.12, 0.38, 0.26)
			elif eid.begins_with("basic:move:"):
				prefix = "→ "
				bg = Color(0.14, 0.40, 0.28)
			elif eid.begins_with("basic:investigate:"):
				prefix = "🔍 "
				bg = Color(0.34, 0.16, 0.40)
			elif eid.begins_with("advance:"):
				prefix = "✦ "
				bg = Color(0.56, 0.40, 0.12)
			out.append({
				"kind": "player_window",
				"interaction_id": pi_id,
				"entry_id": eid,
				"label": prefix + lbl,
				"bg": bg,
				"border": bg.lightened(0.42),
				"enabled": enabled,
				"disabled_reason": reason,
			})
	elif kind == "response_window":
		for item_var: Variant in payload.get("entries", []) as Array:
			if not (item_var is Dictionary):
				continue
			var e: Dictionary = item_var as Dictionary
			if str(e.get("card_id", "")) != card_id:
				continue
			var eid: String = str(e.get("entry_id", ""))
			var ab_id: String = str(e.get("ability_id", ""))
			var lbl: String = TabletopCatalog.ability_label(ab_id, card_id, _view_state, str(e.get("label", eid)))
			out.append({
				"kind": "response_window",
				"interaction_id": pi_id,
				"entry_id": eid,
				"label": "⚡ 立即发动响应：" + lbl,
				"bg": Color(0.52, 0.38, 0.12),
				"border": Color(0.96, 0.80, 0.34),
				"enabled": bool(e.get("enabled", true)),
				"disabled_reason": str(e.get("disabled_reason", "")),
			})
	elif kind == "pick_entities" and _interaction_panel.is_pick_candidate(card_id):
		var selected: bool = _interaction_panel.is_pick_selected(card_id)
		out.append({
			"kind": "toggle_pick",
			"entity_id": card_id,
			"label": "✕ 取消选中此卡" if selected else "✓ 选中此卡",
			"bg": Color(0.42, 0.22, 0.16) if selected else Color(0.16, 0.44, 0.32),
			"border": Color(0.90, 0.50, 0.40) if selected else Color(0.46, 0.90, 0.64),
			"enabled": true,
			"disabled_reason": "",
		})
	return out


func _on_context_menu_action_chosen(action: Dictionary) -> void:
	var kind: String = str(action.get("kind", ""))
	if kind == "player_window":
		_on_window_entry_direct(str(action.get("interaction_id", "")), str(action.get("entry_id", "")))
	elif kind == "response_window":
		var pi_id: String = str(action.get("interaction_id", ""))
		var eid: String = str(action.get("entry_id", ""))
		var lbl: String = str(action.get("label", "发动响应"))
		_stage_action_confirmation(
			"rw:" + eid,
			lbl,
			"确认触发此响应能力？",
			false,
			func() -> void:
				_on_interaction_answer_submitted(pi_id, {"kind": "response_window_choice", "entry_id": eid})
		)
	elif kind == "toggle_pick":
		_interaction_panel.toggle_pick_candidate(str(action.get("entity_id", "")))


func _open_pile_viewer(pile_key: String) -> void:
	_preview_popup.hide_preview()
	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	var entries: Array[Dictionary] = []
	var title: String = "牌堆浏览"
	var sub: String = "点击任意卡牌可放大检视完整译文"

	match pile_key:
		"investigator_discard":
			title = "📚 玩家弃牌堆"
			sub = "按弃牌堆内容展示 · 点击任意卡牌可放大检视"
			for cid_var: Variant in cards_dict.keys():
				var c: Dictionary = cards_dict[cid_var] as Dictionary
				if str(c.get("place", "")) == "investigator_discard":
					entries.append({"card_id": str(cid_var), "definition_id": str(c.get("definition_id", "")), "back_face": false})
		"encounter_discard":
			title = "📚 遭遇弃牌堆"
			sub = "已弃置的遭遇卡与被击败敌人 · 点击任意卡牌可放大检视"
			for cid_var: Variant in cards_dict.keys():
				var c: Dictionary = cards_dict[cid_var] as Dictionary
				if str(c.get("place", "")) == "encounter_discard":
					entries.append({"card_id": str(cid_var), "definition_id": str(c.get("definition_id", "")), "back_face": false})
		"set_aside":
			title = "📦 置于一旁的卡牌与地点"
			sub = "当前剧本尚未入场的地点与剧情牌 · 点击可检视"
			for cid_var: Variant in cards_dict.keys():
				var c: Dictionary = cards_dict[cid_var] as Dictionary
				var pl: String = str(c.get("place", ""))
				if pl == "set_aside" or pl == "collection":
					var def_id: String = str(c.get("definition_id", ""))
					var is_loc: bool = str(c.get("card_type", "")) == "location"
					entries.append({"card_id": str(cid_var), "definition_id": def_id, "back_face": is_loc})

	_context_menu.open_pile_viewer(title, sub, entries, _view_state)


# =============================================================================
# Interaction Dispatch, Drag-to-Play & Action Confirmation Bar
# =============================================================================

func _build_action_confirm_bar() -> void:
	_confirm_bar = _make_styled_panel(
		Color(0.06, 0.085, 0.12, 0.97),
		Color(0.95, 0.78, 0.34, 0.96),
		2, 10, 14, 14, 8, 8
	)
	_confirm_bar.set_anchors_preset(Control.PRESET_CENTER_BOTTOM)
	_confirm_bar.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_confirm_bar.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_confirm_bar.offset_left = -DETAIL_SAFE_RIGHT * 0.5
	_confirm_bar.offset_right = -DETAIL_SAFE_RIGHT * 0.5
	_confirm_bar.offset_bottom = -346
	_confirm_bar.custom_minimum_size = Vector2(460, 0)
	_confirm_bar.z_index = 105
	_confirm_bar.visible = false
	add_child(_confirm_bar)

	var h: HBoxContainer = HBoxContainer.new()
	h.add_theme_constant_override("separation", 12)
	h.alignment = BoxContainer.ALIGNMENT_CENTER
	_confirm_bar.add_child(h)

	var info_v: VBoxContainer = VBoxContainer.new()
	info_v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	info_v.add_theme_constant_override("separation", 2)
	h.add_child(info_v)

	_confirm_title_lbl = Label.new()
	_confirm_title_lbl.add_theme_font_size_override("font_size", 14)
	_confirm_title_lbl.modulate = Color(0.98, 0.94, 0.84)
	info_v.add_child(_confirm_title_lbl)

	_confirm_detail_lbl = Label.new()
	_confirm_detail_lbl.add_theme_font_size_override("font_size", 11)
	_confirm_detail_lbl.modulate = Color(0.76, 0.82, 0.88)
	info_v.add_child(_confirm_detail_lbl)

	_confirm_ok_btn = _make_hud_btn("✓ 确认执行", Color(0.16, 0.48, 0.34), Color(0.46, 0.92, 0.64))
	_confirm_ok_btn.custom_minimum_size = Vector2(104, 34)
	_confirm_ok_btn.add_theme_font_size_override("font_size", 12)
	_confirm_ok_btn.pressed.connect(_confirm_staged_action)
	h.add_child(_confirm_ok_btn)

	var cancel_btn: Button = _make_hud_btn("✕ 取消", Color(0.22, 0.16, 0.18), Color(0.68, 0.44, 0.46))
	cancel_btn.custom_minimum_size = Vector2(72, 34)
	cancel_btn.add_theme_font_size_override("font_size", 12)
	cancel_btn.pressed.connect(func() -> void: _clear_staged_action("已取消操作"))
	h.add_child(cancel_btn)


func _build_drag_drop_banner() -> void:
	_drag_drop_banner = _make_styled_panel(
		Color(0.06, 0.14, 0.16, 0.92),
		Color(0.36, 0.88, 0.94, 0.96),
		2, 10, 18, 18, 8, 8
	)
	_drag_drop_banner.set_anchors_preset(Control.PRESET_CENTER_BOTTOM)
	_drag_drop_banner.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_drag_drop_banner.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_drag_drop_banner.offset_left = -DETAIL_SAFE_RIGHT * 0.5
	_drag_drop_banner.offset_right = -DETAIL_SAFE_RIGHT * 0.5
	_drag_drop_banner.offset_bottom = -352
	_drag_drop_banner.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_drag_drop_banner.z_index = 190
	_drag_drop_banner.visible = false
	add_child(_drag_drop_banner)

	_drag_drop_lbl = Label.new()
	_drag_drop_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_drag_drop_lbl.add_theme_font_size_override("font_size", 14)
	_drag_drop_lbl.modulate = Color(0.92, 0.98, 0.96)
	_drag_drop_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_drag_drop_banner.add_child(_drag_drop_lbl)


func _stage_action_confirmation(
	key: String,
	title: String,
	detail: String,
	aoo_warn: bool,
	on_confirm: Callable
) -> void:
	# Clicking the exact same action while already staged acts as a quick 2nd-click confirmation!
	if not _staged_action.is_empty() and str(_staged_action.get("key", "")) == key:
		_confirm_staged_action()
		return
	if _motion_layer != null:
		_motion_layer.skip_active_dwells()
	_staged_action = {
		"key": key,
		"title": title,
		"detail": detail,
		"on_confirm": on_confirm,
	}
	_confirm_title_lbl.text = "确认执行：%s" % title
	_confirm_detail_lbl.text = detail
	_confirm_detail_lbl.modulate = Color(0.98, 0.56, 0.48) if aoo_warn else Color(0.76, 0.82, 0.88)
	var sb: StyleBoxFlat = _confirm_bar.get_theme_stylebox("panel") as StyleBoxFlat
	if sb != null:
		sb.border_color = Color(0.96, 0.40, 0.34, 0.98) if aoo_warn else Color(0.95, 0.78, 0.34, 0.96)
	_confirm_bar.visible = true
	_confirm_bar.modulate.a = 0.0
	var tw: Tween = create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	tw.tween_property(_confirm_bar, "modulate:a", 1.0, 0.14)
	_set_status("待确认：%s（点「确认执行」或按 Enter 生效，Esc 取消）" % title, Color(0.96, 0.84, 0.44))


func _confirm_staged_action() -> void:
	if _staged_action.is_empty():
		return
	var cb: Variant = _staged_action.get("on_confirm", Callable())
	_staged_action.clear()
	if _confirm_bar != null:
		_confirm_bar.visible = false
	if cb is Callable and (cb as Callable).is_valid():
		(cb as Callable).call()


func _clear_staged_action(status_msg: String = "") -> void:
	_staged_action.clear()
	if _confirm_bar != null:
		_confirm_bar.visible = false
	if status_msg != "":
		_set_status(status_msg, Color(0.72, 0.78, 0.84))


func _has_ready_engaged_enemy() -> bool:
	var invs: Array = _view_state.get("investigators", []) as Array
	if invs.is_empty() or not (invs[0] is Dictionary):
		return false
	var inv_id: String = str((invs[0] as Dictionary).get("card_id", "inv_roland"))
	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	for e_var: Variant in _view_state.get("engagements", []) as Array:
		if e_var is Dictionary and str((e_var as Dictionary).get("investigator_id", "")) == inv_id:
			var eid: String = str((e_var as Dictionary).get("enemy_id", ""))
			var einfo: Dictionary = cards_dict.get(eid, {}) as Dictionary
			if not bool(einfo.get("exhausted", false)):
				return true
	return false


func _action_provokes_aoo(entry_id: String, entry: Dictionary) -> bool:
	if not _has_ready_engaged_enemy():
		return false
	if int(entry.get("action_cost", 1)) <= 0:
		return false
	if (
		entry_id.begins_with("basic:fight:")
		or entry_id.begins_with("basic:evade:")
		or entry_id.begins_with("basic:engage:")
		or entry_id == "basic:end_turn"
		or entry_id.begins_with("advance:")
	):
		return false
	var ab_id: String = str(entry.get("ability_id", ""))
	if ab_id in ["01115:action:0", "01115:action:1", "01516:action:0", "01520:action:0", "01506:action:0"]:
		return false
	return true


func _execute_window_entry(interaction_id: String, entry_id: String) -> void:
	_on_interaction_answer_submitted(interaction_id, {"kind": "player_window_choice", "entry_id": entry_id})


func _on_window_entry_direct(interaction_id: String, entry_id: String) -> void:
	var enabled_map: Dictionary = _enabled_window_entries()
	var entry: Dictionary = enabled_map.get(entry_id, {}) as Dictionary
	var ab_id: String = str(entry.get("ability_id", ""))
	var cid: String = str(entry.get("card_id", ""))
	var label: String = TabletopCatalog.ability_label(ab_id, cid, _view_state, str(entry.get("label", entry_id)))
	var act_cost: int = int(entry.get("action_cost", 1))
	var aoo: bool = _action_provokes_aoo(entry_id, entry)
	var detail_parts: PackedStringArray = PackedStringArray()
	if act_cost > 0:
		detail_parts.append("消耗 %d 点行动" % act_cost)
	else:
		detail_parts.append("免费 / 快速（0 行动）")
	if aoo:
		detail_parts.append("⚠ 将触发已交战敌人的借机攻击！")
	detail_parts.append("再次点击或按 Enter 立即确认")
	_stage_action_confirmation(
		"pw:%s:%s" % [interaction_id, entry_id],
		label,
		" · ".join(detail_parts),
		aoo,
		func() -> void: _execute_window_entry(interaction_id, entry_id)
	)


func _on_hand_card_clicked(card_id: String, def_id: String) -> void:
	# Never immediately play on left-click! Play requires dragging upward onto the playmat.
	var title: String = TabletopCatalog.card_title(def_id, card_id)
	var pi_id: String = _active_player_window_id()
	var play_eid: String = _find_play_entry_for_card(card_id, _enabled_window_entries()) if pi_id != "" else ""
	if play_eid != "":
		_set_status("请按住《%s》向上拖动至牌桌打出（或右键查看详情）" % title, Color(0.56, 0.88, 0.94))
	else:
		_set_status("《%s》当前无法打出 · 可右键检视完整牌面" % title, Color(0.74, 0.78, 0.84))


func _on_hand_card_drag_started(card_id: String, def_id: String, screen_pos: Vector2) -> void:
	var pi_id: String = _active_player_window_id()
	if pi_id == "":
		return
	var play_eid: String = _find_play_entry_for_card(card_id, _enabled_window_entries())
	if play_eid == "":
		return
	_clear_staged_action("")
	if _motion_layer != null:
		_motion_layer.skip_active_dwells()
	_preview_popup.hide_preview()
	if _context_menu != null:
		_context_menu.close_context_menu()

	_dragging_card_id = card_id
	_dragging_def_id = def_id
	_dragging_pi_id = pi_id
	_dragging_entry_id = play_eid
	_drag_prev_mouse = screen_pos
	_drag_in_zone = false
	_hand_fan.set_card_dragging(card_id, true)

	_drag_ghost = CardWidget.new()
	_drag_ghost.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_drag_ghost.hover_scale = 1.0
	_drag_ghost.hover_lift_px = 0.0
	_drag_ghost.z_index = 195
	add_child(_drag_ghost)
	var gsize: Vector2 = Vector2(114, 158)
	_drag_ghost.setup(card_id, def_id, _art_cache, gsize, false, true)
	_drag_ghost.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_drag_ghost.pivot_offset = gsize * 0.5
	_drag_ghost.set_visual_flags(true, Color(0.34, 0.88, 0.94), false, false)

	_drag_drop_banner.visible = true
	_update_hand_drag(screen_pos)


func _update_hand_drag(screen_pos: Vector2) -> void:
	if _drag_ghost == null or not is_instance_valid(_drag_ghost):
		return
	var gsize: Vector2 = _drag_ghost.size
	_drag_ghost.position = screen_pos - gsize * 0.5
	var vx: float = screen_pos.x - _drag_prev_mouse.x
	_drag_prev_mouse = screen_pos
	_drag_ghost.rotation_degrees = lerpf(_drag_ghost.rotation_degrees, clampf(vx * 0.45, -14.0, 14.0), 0.35)

	var hand_top: float = _hand_panel.get_global_rect().position.y if _hand_panel != null else (size.y - 190.0)
	var in_zone: bool = screen_pos.y < (hand_top - 12.0)
	_drag_in_zone = in_zone

	var title: String = TabletopCatalog.card_title(_dragging_def_id, _dragging_card_id)
	var cost: int = TabletopCatalog.card_cost(_dragging_def_id)
	var cost_txt: String = ("（费用 %d 资源）" % cost) if cost >= 0 else ""
	var entry: Dictionary = _enabled_window_entries().get(_dragging_entry_id, {}) as Dictionary
	var aoo: bool = _action_provokes_aoo(_dragging_entry_id, entry)
	var aoo_txt: String = " · ⚠ 将触发借机攻击" if aoo else ""

	var sb: StyleBoxFlat = _drag_drop_banner.get_theme_stylebox("panel") as StyleBoxFlat
	if in_zone:
		_drag_ghost.set_visual_flags(true, Color(0.98, 0.82, 0.32), true, false)
		_drag_ghost.scale = Vector2(1.08, 1.08)
		_drag_drop_lbl.text = "✦ 松开即可打出《%s》%s%s" % [title, cost_txt, aoo_txt]
		_drag_drop_lbl.modulate = Color(0.98, 0.90, 0.56)
		if sb != null:
			sb.bg_color = Color(0.14, 0.24, 0.16, 0.95)
			sb.border_color = Color(0.98, 0.82, 0.34, 0.98)
	else:
		_drag_ghost.set_visual_flags(true, Color(0.36, 0.84, 0.92), false, false)
		_drag_ghost.scale = Vector2.ONE
		_drag_drop_lbl.text = "↑ 向上拖出《%s》至牌桌打出 · 松开回手取消（右键取消）" % title
		_drag_drop_lbl.modulate = Color(0.82, 0.90, 0.94)
		if sb != null:
			sb.bg_color = Color(0.06, 0.11, 0.15, 0.90)
			sb.border_color = Color(0.36, 0.80, 0.90, 0.90)


func _finish_hand_drag(screen_pos: Vector2) -> void:
	_update_hand_drag(screen_pos)
	var should_play: bool = _drag_in_zone
	var pi_id: String = _dragging_pi_id
	var entry_id: String = _dragging_entry_id
	_cancel_hand_drag("")
	if should_play and pi_id != "" and entry_id != "":
		_execute_window_entry(pi_id, entry_id)
	else:
		_set_status("已放回手牌（未打出）", Color(0.72, 0.78, 0.84))


func _cancel_hand_drag(status_msg: String = "") -> void:
	if _dragging_card_id != "" and _hand_fan != null:
		_hand_fan.set_card_dragging(_dragging_card_id, false)
	_dragging_card_id = ""
	_dragging_def_id = ""
	_dragging_pi_id = ""
	_dragging_entry_id = ""
	_drag_in_zone = false
	if _drag_ghost != null and is_instance_valid(_drag_ghost):
		_drag_ghost.queue_free()
	_drag_ghost = null
	if _drag_drop_banner != null:
		_drag_drop_banner.visible = false
	if status_msg != "":
		_set_status(status_msg, Color(0.72, 0.78, 0.84))


func _on_end_turn_pressed() -> void:
	var pi_id: String = _active_player_window_id()
	var acts_left: int = 0
	var invs: Array = _view_state.get("investigators", []) as Array
	if not invs.is_empty() and invs[0] is Dictionary:
		acts_left = int((invs[0] as Dictionary).get("actions_remaining", 0))
	if pi_id != "":
		var enabled_map: Dictionary = _enabled_window_entries()
		var target_eid: Variant = "basic:end_turn" if enabled_map.has("basic:end_turn") else null
		var title: String = ("放弃剩余 %d 点行动并结束本回合" % acts_left) if acts_left > 0 else "结束本回合（进入敌军 / 补给 / 神话阶段）"
		_stage_action_confirmation(
			"end_turn:" + pi_id,
			title,
			"不会触发借机攻击 · 确认后将逐步推进敌军、补给与神话阶段",
			false,
			func() -> void:
				_on_interaction_answer_submitted(pi_id, {"kind": "player_window_choice", "entry_id": target_eid})
		)
		return
	if not _client.has_pending_interaction():
		_stage_action_confirmation(
			"advance_round",
			"推进至下一回合",
			"确认后将推进敌军、补给与神话阶段",
			false,
			func() -> void: _advance_to_next_round(0, false)
		)


func _on_interaction_answer_submitted(interaction_id: String, answer_payload: Dictionary) -> void:
	var prev_prompt: String = ""
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if pend_var is Dictionary:
		prev_prompt = str((pend_var as Dictionary).get("prompt", ""))
	var acts_before: int = 0
	var invs_before: Array = _view_state.get("investigators", []) as Array
	if not invs_before.is_empty() and invs_before[0] is Dictionary:
		acts_before = int((invs_before[0] as Dictionary).get("actions_remaining", 0))
	var ans_eid: Variant = answer_payload.get("entry_id", null)
	# Record triggered card/reaction so CardMotionLayer highlights in-place resolution with clear dwell!
	if _motion_layer != null and ans_eid != null and pend_var is Dictionary:
		var chosen_id: String = str(ans_eid)
		var p_payload: Variant = (pend_var as Dictionary).get("payload", {})
		if p_payload is Dictionary:
			var p_kind: String = str((p_payload as Dictionary).get("kind", ""))
			if p_kind in ["player_window", "response_window"]:
				for e_var: Variant in (p_payload as Dictionary).get("entries", []) as Array:
					if e_var is Dictionary and str((e_var as Dictionary).get("entry_id", "")) == chosen_id:
						var e_dict: Dictionary = e_var as Dictionary
						var ecid: String = str(e_dict.get("card_id", ""))
						if ecid != "" and (p_kind == "response_window" or chosen_id.begins_with("activate:")):
							var cdict: Dictionary = _view_state.get("cards", {}) as Dictionary
							var edef: String = str((cdict.get(ecid, {}) as Dictionary).get("definition_id", ""))
							var elbl: String = TabletopCatalog.card_title(edef, ecid)
							var cap: String = ("⚡ 响应结算 · %s" if p_kind == "response_window" else "⚡ 能力发动 · %s") % elbl
							_motion_layer.record_resolving_card(ecid, edef, cap)
						break
	var is_end_turn_pass: bool = (
		prev_prompt == "investigation_action_window"
		and str(answer_payload.get("kind", "")) == "player_window_choice"
		and (ans_eid == null or str(ans_eid) == "basic:end_turn")
	)
	var forfeited_acts: int = acts_before if is_end_turn_pass else 0
	var res: Dictionary = _client.submit_interaction(interaction_id, answer_payload)
	if res.has("_error"):
		_interaction_panel.show_validation_error(str(res["_error"]))
		_set_status("操作被规则拒绝：%s" % str(res["_error"]), Color(0.96, 0.48, 0.42))
		return

	if prev_prompt == "picked_difficulty" and not _client.has_pending_interaction():
		var setup_step: Dictionary = _client.run_opening_setup(_next_seed())
		if setup_step.has("_error"):
			_set_status("开局布置失败：%s" % str(setup_step["_error"]), Color(0.96, 0.48, 0.42))
			_refresh_view()
			return
		_set_status("已部署书房并抽取 5 张起手牌 · 请决定是否调度", Color(0.62, 0.90, 0.70))
		_refresh_view()
		return
	_auto_continue_turn_loop(is_end_turn_pass, str(res.get("status", "ok")), forfeited_acts)


func _on_interaction_timeout_requested() -> void:
	var prev_prompt: String = ""
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if pend_var is Dictionary:
		prev_prompt = str((pend_var as Dictionary).get("prompt", ""))
	var acts_before: int = 0
	var invs_before: Array = _view_state.get("investigators", []) as Array
	if not invs_before.is_empty() and invs_before[0] is Dictionary:
		acts_before = int((invs_before[0] as Dictionary).get("actions_remaining", 0))
	var is_end_turn_pass: bool = prev_prompt == "investigation_action_window"
	var forfeited_acts: int = acts_before if is_end_turn_pass else 0
	var res: Dictionary = _client.resolve_timeout(_next_seed())
	if res.has("_error"):
		_set_status("默认处理失败：%s" % str(res["_error"]), Color(0.96, 0.48, 0.42))
		return
	_auto_continue_turn_loop(is_end_turn_pass, "timeout_default", forfeited_acts)


func _auto_continue_turn_loop(end_turn_passed: bool, status_tag: String, forfeited_acts: int = 0) -> void:
	if _client.has_pending_interaction():
		var vs_p: Dictionary = _client.fetch_view_state()
		var p_var: Variant = vs_p.get("pending_interaction", null)
		var p_name: String = str((p_var as Dictionary).get("prompt", "")) if p_var is Dictionary else ""
		if p_name.begins_with("phase_banner:"):
			_set_status(_phase_banner_status_text(p_name), Color(0.96, 0.84, 0.46))
		elif p_name.begins_with("encounter_reveal:"):
			_set_status("遭遇牌揭示 · 正在展示牌面并自动结算…", Color(0.96, 0.68, 0.58))
		elif p_name == "chaos_token_reveal":
			_set_status("混乱标记揭示 · 正在展示检定结果并自动继续…", Color(0.70, 0.90, 0.98))
		else:
			_set_status("等待玩家抉择 · %s" % TabletopCatalog.prompt_label(p_name if p_name != "" else status_tag), Color(0.94, 0.82, 0.46))
		_refresh_view()
		return

	var vs_now: Dictionary = _client.fetch_view_state()
	var rem: Dictionary = vs_now.get("remembered", {}) as Dictionary
	if rem.has("scenario_resolution"):
		_set_status("剧本已抵达结局：%s" % str(rem["scenario_resolution"]), Color(0.96, 0.84, 0.46))
		_refresh_view()
		return

	if end_turn_passed:
		_advance_to_next_round(forfeited_acts, false)
		return

	var invs: Array = vs_now.get("investigators", []) as Array
	if invs.is_empty() or not (invs[0] is Dictionary):
		_refresh_view()
		return
	var inv0: Dictionary = invs[0] as Dictionary
	var has_loc: bool = str(inv0.get("location_id", "")) != ""
	var is_eliminated: bool = bool(inv0.get("eliminated", false)) or bool(inv0.get("resigned", false))
	if has_loc and not is_eliminated:
		var pw: Dictionary = _client.open_action_window("inv_roland", _next_seed())
		var pw_status: String = str(pw.get("status", ""))
		if pw_status == "resolved":
			_advance_to_next_round(0, true)
			return
		var left_acts: int = int(inv0.get("actions_remaining", 0))
		if left_acts > 0:
			_set_status("剩余 %d 点行动 · 左键操作卡牌/地点，右键打开菜单" % left_acts, Color(0.62, 0.90, 0.72))
		else:
			_set_status("行动点已用尽 · 可使用快速能力或点右下角结束回合", Color(0.96, 0.82, 0.44))
	_refresh_view()


func _advance_to_next_round(forfeited_acts: int = 0, auto_advanced: bool = false) -> void:
	var adv_res: Dictionary = _client.advance_round(_next_seed())
	if adv_res.has("_error"):
		_set_status("回合推进失败：%s" % str(adv_res["_error"]), Color(0.96, 0.48, 0.42))
		_refresh_view()
		return
	var lead_msg: String = "已结束调查回合"
	if forfeited_acts > 0:
		lead_msg = "已主动放弃剩余 %d 点行动并结束回合" % forfeited_acts
	elif auto_advanced:
		lead_msg = "行动耗尽，已自动推进"
	if _client.has_pending_interaction():
		var vs_adv: Dictionary = _client.fetch_view_state()
		var p_var: Variant = vs_adv.get("pending_interaction", null)
		var p_name: String = str((p_var as Dictionary).get("prompt", "")) if p_var is Dictionary else ""
		if p_name.begins_with("phase_banner:"):
			_set_status("%s · %s" % [lead_msg, _phase_banner_status_text(p_name)], Color(0.96, 0.84, 0.46))
		else:
			_set_status("%s · 进入敌军 / 神话阶段，请处理交互" % lead_msg, Color(0.96, 0.72, 0.42))
		_refresh_view()
		return
	var vs_after: Dictionary = _client.fetch_view_state()
	var rem_after: Dictionary = vs_after.get("remembered", {}) as Dictionary
	if rem_after.has("scenario_resolution"):
		_set_status("剧本已抵达结局：%s" % str(rem_after["scenario_resolution"]), Color(0.96, 0.84, 0.46))
		_refresh_view()
		return
	var _pw_next: Dictionary = _client.open_action_window("inv_roland", _next_seed())
	var new_round: int = int(vs_after.get("round", 1))
	_set_status("%s · 已进入第 %d 回合！" % [lead_msg, new_round], Color(0.58, 0.90, 0.68))
	_refresh_view()


func _on_card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2) -> void:
	if _dragging_card_id != "":
		return
	if _context_menu != null and _context_menu.is_any_open():
		return
	_preview_popup.show_preview(card_id, definition_id, back_face, global_rect, _view_state)


func _on_card_unhovered(card_id: String) -> void:
	_preview_popup.hide_preview(card_id)


func _on_toggle_rng_mode_pressed() -> void:
	if _client == null or not _client.is_ready():
		return
	var cur_mode: String = _client.rng_mode()
	var next_mode: String = "full_random" if cur_mode == "fixed_per_save" else "fixed_per_save"
	if _client.set_rng_mode(next_mode):
		if next_mode == "full_random":
			_set_status("已切换为「完全随机」：每次结算实时重掷", Color(0.84, 0.66, 0.96))
		else:
			_set_status("已切换为「存档固定乱数」：撤回后乱数保持不变", Color(0.54, 0.88, 0.92))
		_refresh_view(false)


func _on_undo_pressed() -> void:
	if _client == null or not _client.is_ready():
		return
	_cancel_hand_drag("")
	_clear_staged_action("")
	# Immediately cancel any active auto-dwell showcase or phase banner so stale tweens never submit!
	if _interaction_panel != null:
		_interaction_panel.clear_request()
	if _context_menu != null:
		_context_menu.close_all()
	if _preview_popup != null:
		_preview_popup.hide_preview()
	if not _client.undo():
		_set_status("没有可撤回的操作", Color(0.70, 0.74, 0.80))
		return
	_last_seen_test_str = ""
	if _resolution_overlay != null:
		_resolution_overlay.visible = false
	# Ensure player is never stranded without an action window if undo lands on an idle Investigation state
	var vs_after_undo: Dictionary = _client.fetch_view_state()
	var pend_after: Variant = vs_after_undo.get("pending_interaction", null)
	var rem_after: Dictionary = vs_after_undo.get("remembered", {}) as Dictionary
	var step_after: String = str(vs_after_undo.get("phase_step", ""))
	if (pend_after == null or (pend_after is Dictionary and (pend_after as Dictionary).is_empty())) and not rem_after.has("scenario_resolution"):
		if step_after == "" or step_after == "INVESTIGATION":
			var invs_u: Array = vs_after_undo.get("investigators", []) as Array
			if not invs_u.is_empty() and invs_u[0] is Dictionary:
				var inv0: Dictionary = invs_u[0] as Dictionary
				if str(inv0.get("location_id", "")) != "" and not bool(inv0.get("eliminated", false)) and not bool(inv0.get("resigned", false)):
					var _pw_reopen: Dictionary = _client.open_action_window("inv_roland", _next_seed())
	var mode_tag: String = "完全随机" if _client.rng_mode() == "full_random" else "存档固定"
	_set_status("↩ 已撤回上一步玩家操作（随机模式：%s）" % mode_tag, Color(0.72, 0.84, 0.98))
	_refresh_view(false)


func _on_auto_mode_changed(index: int) -> void:
	if _client == null or not _client.is_ready():
		return
	var mode: String = "ask"
	if index == 1:
		mode = "registration_order"
	elif index == 2:
		mode = "random"
	_client.set_auto_choice_mode(mode)
	_set_status("交互模式已切换为：%s" % mode)


# Debug Flow Drivers
func _on_drive_advance_agenda1() -> void:
	_run_flow("seq.advance", {"subject": "c_agenda1"}, "c_agenda1", "inv_roland")


func _on_drive_advance_act1() -> void:
	_run_flow("seq.advance", {"subject": "c_act1"}, "c_act1", "inv_roland")


func _on_drive_spawn_priest() -> void:
	var loc_id: String = "loc_hallway"
	var invs: Array = _view_state.get("investigators", []) as Array
	if not invs.is_empty():
		var cur: String = str((invs[0] as Dictionary).get("location_id", ""))
		if cur != "":
			loc_id = cur
	_run_flow("seq.encounter.spawn", {"subject": "c_priest", "location": loc_id}, "c_priest", "inv_roland")


func _on_drive_defeat_priest() -> void:
	_run_flow("seq.effect.deal", {"kind": "damage", "amount": 5, "target": "c_priest"}, "inv_roland", "inv_roland")


func _run_flow(flow_id: String, env: Dictionary, src: String, ctrl: String) -> void:
	var res: Dictionary = _client.trigger_flow(flow_id, env, src, ctrl, _next_seed())
	if res.has("_error"):
		_set_status("执行 %s 失败：%s" % [flow_id, str(res["_error"])], Color(0.96, 0.48, 0.42))
		return
	var vs_chk: Dictionary = _client.fetch_view_state()
	var pend_var: Variant = vs_chk.get("pending_interaction", null)
	if pend_var is Dictionary and str((pend_var as Dictionary).get("prompt", "")) == "investigation_action_window":
		var _pw: Dictionary = _client.open_action_window("inv_roland", _next_seed())
		_set_status("调试指令完成 · 行动窗已同步更新", Color(0.62, 0.90, 0.72))
		_refresh_view()
		return
	_auto_continue_turn_loop(false, "%s→%s" % [flow_id, str(res.get("status", "ok"))])


func _pulse_hud_pill(pill: Control, peak_scale: float = 1.24) -> void:
	if pill == null or not is_instance_valid(pill):
		return
	pill.pivot_offset = pill.size * 0.5
	var tw: Tween = pill.create_tween().set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	pill.scale = Vector2(peak_scale, peak_scale)
	tw.tween_property(pill, "scale", Vector2.ONE, 0.44)


func _phase_banner_status_text(prompt: String) -> String:
	var parts: PackedStringArray = prompt.split(":")
	var pk: String = parts[1] if parts.size() >= 2 else ""
	var rn: String = parts[2] if parts.size() >= 3 else ""
	match pk:
		"ENEMY":
			return "Ⅲ 敌军阶段（第 %s 回合）· 正在推进敌军行动…" % rn
		"UPKEEP":
			return "Ⅳ 补给阶段（第 %s 回合）· 重置卡牌、抽牌并获得资源…" % rn
		"MYTHOS":
			return "Ⅰ 神话阶段（第 %s 回合）· 已放置毁灭标记，即将抽取遭遇牌…" % rn
		"INVESTIGATION":
			return "Ⅱ 调查阶段（第 %s 回合）· 行动点已恢复至 3/3" % rn
		_:
			return "正在切换阶段…"


func _localize_log_text(raw: String) -> String:
	var s: String = raw
	# 1. Translate internal framework chronicle keys
	if s == "campaign_setup":
		return "开启战役《狂热者之夜》"
	if s == "the_gathering":
		return "载入第一幕剧本《聚集于此》"
	if s == "scenario_setup":
		return "布置剧本《聚集于此》：放置书房与初始线索"
	if s == "chaos_bag_setup":
		return "组装混乱袋完成"
	if s == "scenario_intro":
		return "阅读剧本开场导语"

	# 2. Translate embedded 5-digit card codes (e.g. 《01516》 or bare 01160) into Simplified Chinese titles!
	var re: RegEx = RegEx.new()
	if re.compile("\\b01\\d{3}\\b") == OK:
		var matches: Array[RegExMatch] = re.search_all(s)
		# Replace from back to front so string indices remain valid
		for idx: int in range(matches.size() - 1, -1, -1):
			var m: RegExMatch = matches[idx]
			var code: String = m.get_string()
			var zh_name: String = TabletopCatalog.card_title(code, code)
			s = s.substr(0, m.get_start()) + zh_name + s.substr(m.get_end())

	# 3. Translate known entity IDs & English skill-test labels
	s = s.replace("inv_roland", "罗兰·班克斯")
	s = s.replace("loc_study", "书房")
	s = s.replace("loc_hallway", "门厅")
	s = s.replace("loc_attic", "阁楼")
	s = s.replace("loc_cellar", "地窖")
	s = s.replace("loc_parlor", "客厅")
	s = s.replace("investigation · intellect", "调查 · 智力")
	s = s.replace("attack · combat", "攻击 · 战斗")
	s = s.replace("fight · combat", "战斗 · 战斗")
	s = s.replace("evasion_attempt · agility", "躲避 · 敏捷")
	s = s.replace("evade · agility", "躲避 · 敏捷")
	s = s.replace("parley · intellect", "谈判 · 智力")
	s = s.replace("treachery · willpower", "诡计 · 意志")
	s = s.replace("treachery · intellect", "诡计 · 智力")
	s = s.replace("treachery · combat", "诡计 · 战斗")
	s = s.replace("treachery · agility", "诡计 · 敏捷")
	s = s.replace("skill_test · willpower", "技能检定 · 意志")
	s = s.replace("skill_test · intellect", "技能检定 · 智力")
	s = s.replace("skill_test · combat", "技能检定 · 战斗")
	s = s.replace("skill_test · agility", "技能检定 · 敏捷")
	return s


func _localize_memory_key(key: String) -> String:
	match key:
		"campaign_difficulty":
			return "战役难度"
		"campaign_id":
			return "当前战役"
		"scenario_id":
			return "当前剧本"
		"last_skill_test":
			return "上次检定"
		"scenario_resolution":
			return "剧本结局"
		_:
			return key


func _localize_memory_value(key: String, val: String) -> String:
	if key == "campaign_difficulty":
		return TabletopCatalog.option_label(val, val)
	if val == "night_of_the_zealot":
		return "狂热者之夜"
	if val == "the_gathering":
		return "第一幕 · 聚集于此"
	return _localize_log_text(val)


func _log_entry_color_hex(txt: String) -> String:
	if txt.contains("攻击") or txt.contains("造成") or txt.contains("毁灭") or txt.contains("遭遇") or txt.contains("失败") or txt.contains("被击败"):
		return "#f2948c"
	if txt.contains("线索") or txt.contains("成功") or txt.contains("推进") or txt.contains("击败敌人") or txt.contains("治疗"):
		return "#84e8aa"
	if txt.contains("打出") or txt.contains("发动") or txt.contains("反应") or txt.contains("投入") or txt.contains("资源") or txt.contains("抽取手牌"):
		return "#9cd2f4"
	return "#dcd8cc"


func _compact_test_plain(raw: String, ok: bool) -> String:
	var icon: String = "✔ " if ok else "✘ "
	var c: String = raw
	c = c.replace("investigation · intellect", "调查")
	c = c.replace("attack · combat", "攻击")
	c = c.replace("fight · combat", "战斗")
	c = c.replace("evasion_attempt · agility", "躲避")
	c = c.replace("evade · agility", "躲避")
	c = c.replace("parley · intellect", "谈判")
	c = c.replace("treachery · willpower", "意志")
	c = c.replace("treachery · intellect", "智力")
	c = c.replace("treachery · combat", "战斗")
	c = c.replace("treachery · agility", "敏捷")
	c = c.replace("skill_test · willpower", "意志")
	c = c.replace("skill_test · intellect", "智力")
	c = c.replace("skill_test · combat", "战斗")
	c = c.replace("skill_test · agility", "敏捷")
	c = c.replace("基础", "")
	c = c.replace(" 投入+0", "")
	c = c.replace(" 修正+0", "")
	c = c.replace("混乱", "")
	c = c.replace("总计 ", "")
	c = c.replace("难度 ", "")
	c = c.replace("[elder_sign]", "[旧印]").replace("[eldersign]", "[旧印]")
	c = c.replace("[auto_fail]", "[自动失败]").replace("[autofail]", "[自动失败]")
	c = c.replace("[skull]", "[骷髅]").replace("[cultist]", "[异教徒]")
	c = c.replace("[tablet]", "[石板]").replace("[elder_thing]", "[古神]")
	return icon + c


# =============================================================================
# Lookup & Styling Helpers
# =============================================================================

func _wire_card_hover(cw: CardWidget) -> void:
	cw.card_hovered.connect(_on_card_hovered)
	cw.card_unhovered.connect(_on_card_unhovered)
	cw.card_right_clicked_at.connect(_on_card_right_clicked_at)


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
	for item_var: Variant in payload.get("entries", []) as Array:
		if item_var is Dictionary:
			var e: Dictionary = item_var as Dictionary
			if bool(e.get("enabled", false)):
				out[str(e.get("entry_id", ""))] = e
	return out


func _find_play_entry_for_card(card_id: String, enabled_map: Dictionary) -> String:
	for eid_var: Variant in enabled_map.keys():
		var e: Dictionary = enabled_map[eid_var] as Dictionary
		if str(e.get("kind", "")) == "play" and str(e.get("card_id", "")) == card_id:
			return str(eid_var)
	return ""


func _find_all_activate_entries_for_card(card_id: String, enabled_map: Dictionary) -> Array[String]:
	var out: Array[String] = []
	for eid_var: Variant in enabled_map.keys():
		var eid: String = str(eid_var)
		var e: Dictionary = enabled_map[eid_var] as Dictionary
		if eid.begins_with("activate:") and str(e.get("card_id", "")) == card_id:
			out.append(eid)
	return out


func _phase_short(key: String) -> String:
	match key:
		"MYTHOS":
			return "Ⅰ 神话"
		"INVESTIGATION":
			return "Ⅱ 调查"
		"ENEMY":
			return "Ⅲ 敌军"
		"UPKEEP":
			return "Ⅳ 补给"
		_:
			return key


func _render_equipment_slot_bar(play_ids: Array, cards_dict: Dictionary) -> void:
	if _slot_bar_box == null:
		return
	_clear_children(_slot_bar_box)
	# Count occupied base equipment slots from live in-play Assets
	var occ_names: Dictionary = {
		"hand": [],
		"ally": [],
		"body": [],
		"accessory": [],
		"arcane": [],
	}
	for cid_var: Variant in play_ids:
		var cid: String = str(cid_var)
		var cinfo: Dictionary = cards_dict.get(cid, {}) as Dictionary
		var def_id: String = str(cinfo.get("definition_id", ""))
		var slot_s: String = TabletopCatalog.card_slot(def_id).strip_edges().to_lower()
		if slot_s == "":
			continue
		var cname: String = TabletopCatalog.card_title(def_id, cid)
		if slot_s.contains("hand") and slot_s.contains("2"):
			(occ_names["hand"] as Array).append(cname)
			(occ_names["hand"] as Array).append(cname)
		elif slot_s.contains("hand"):
			(occ_names["hand"] as Array).append(cname)
		elif slot_s.contains("arcane") and slot_s.contains("2"):
			(occ_names["arcane"] as Array).append(cname)
			(occ_names["arcane"] as Array).append(cname)
		elif slot_s.contains("arcane"):
			(occ_names["arcane"] as Array).append(cname)
		elif slot_s.contains("ally"):
			(occ_names["ally"] as Array).append(cname)
		elif slot_s.contains("body"):
			(occ_names["body"] as Array).append(cname)
		elif slot_s.contains("accessory"):
			(occ_names["accessory"] as Array).append(cname)

	var base_slots: Array[Dictionary] = [
		{"key": "hand", "cap": 2, "zh": "手部"},
		{"key": "ally", "cap": 1, "zh": "盟友"},
		{"key": "body", "cap": 1, "zh": "身体"},
		{"key": "accessory", "cap": 1, "zh": "饰品"},
		{"key": "arcane", "cap": 2, "zh": "法术"},
	]
	for spec: Dictionary in base_slots:
		var skey: String = str(spec["key"])
		var cap: int = int(spec["cap"])
		var zh: String = str(spec["zh"])
		var used_arr: Array = occ_names.get(skey, []) as Array
		var tex: Texture2D = TabletopAssets.slot_icon(skey)
		if tex == null:
			continue
		for idx: int in range(cap):
			var filled: bool = idx < used_arr.size()
			var holder: String = str(used_arr[idx]) if filled else ""
			var tip: String = ("%s槽位（已装备：%s）" % [zh, holder]) if filled else ("%s槽位（空闲）" % zh)
			var chip: PanelContainer = _make_styled_panel(
				Color(0.24, 0.20, 0.10, 0.94) if filled else Color(0.08, 0.10, 0.13, 0.65),
				Color(0.94, 0.78, 0.34, 0.95) if filled else Color(0.24, 0.28, 0.34, 0.55),
				1, 11, 2, 2, 2, 2
			)
			chip.custom_minimum_size = Vector2(22, 22)
			chip.tooltip_text = tip
			var tr: TextureRect = TabletopAssets.make_icon_rect(tex, Vector2(18, 18), tip)
			tr.modulate = Color(1.0, 1.0, 1.0, 1.0) if filled else Color(0.68, 0.72, 0.78, 0.42)
			chip.add_child(tr)
			_slot_bar_box.add_child(chip)


func _add_stat_chip_pair(parent: Control, bg: Color, border: Color, fg: Color, icon_name: String = "") -> Dictionary:
	var p: PanelContainer = _make_styled_panel(bg, border, 1, 7, 6, 6, 3, 3)
	p.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(p)
	var row: HBoxContainer = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.add_theme_constant_override("separation", 5)
	p.add_child(row)
	var tex: Texture2D = TabletopAssets.icon_for_name(icon_name) if icon_name != "" else null
	if tex != null:
		row.add_child(TabletopAssets.make_icon_rect(tex, Vector2(19, 19)))
	elif icon_name != "" and ArkhamIcons.has_icon(icon_name):
		row.add_child(ArkhamIcons.make_icon_label(icon_name, 14, fg))
	var l: Label = Label.new()
	l.add_theme_font_size_override("font_size", 12)
	l.modulate = fg
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	row.add_child(l)
	return {"panel": p, "label": l}


func _mini_section(txt: String) -> Label:
	var l: Label = Label.new()
	l.text = txt
	l.add_theme_font_size_override("font_size", 11)
	l.modulate = Color(0.84, 0.76, 0.56)
	return l


func _make_styled_panel(
	bg: Color,
	border: Color,
	bw: int = 1,
	radius: int = 8,
	ml: int = 8,
	mr: int = 8,
	mt: int = 6,
	mb: int = 6
) -> PanelContainer:
	var p: PanelContainer = PanelContainer.new()
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.set_border_width_all(bw)
	s.set_corner_radius_all(radius)
	s.content_margin_left = ml
	s.content_margin_right = mr
	s.content_margin_top = mt
	s.content_margin_bottom = mb
	p.add_theme_stylebox_override("panel", s)
	return p


func _make_hud_btn(txt: String, bg: Color, border: Color) -> Button:
	var btn: Button = Button.new()
	btn.text = txt
	btn.add_theme_font_size_override("font_size", 11)
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.set_border_width_all(1)
	s.set_corner_radius_all(7)
	s.content_margin_left = 8
	s.content_margin_right = 8
	s.content_margin_top = 4
	s.content_margin_bottom = 4
	btn.add_theme_stylebox_override("normal", s)
	var sh: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sh.bg_color = bg.lightened(0.15)
	sh.border_color = border.lightened(0.15)
	btn.add_theme_stylebox_override("hover", sh)
	var sp: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sp.bg_color = bg.darkened(0.10)
	btn.add_theme_stylebox_override("pressed", sp)
	var sd: StyleBoxFlat = s.duplicate() as StyleBoxFlat
	sd.bg_color = Color(0.10, 0.11, 0.14, 0.65)
	sd.border_color = Color(0.24, 0.26, 0.32, 0.65)
	btn.add_theme_stylebox_override("disabled", sd)
	btn.add_theme_color_override("font_color", Color(0.96, 0.94, 0.88))
	btn.add_theme_color_override("font_disabled_color", Color(0.46, 0.50, 0.56))
	return btn


func _apply_hud_btn_style(btn: Button, bg: Color, border: Color, label: String, tip: String) -> void:
	btn.text = label
	btn.tooltip_text = tip
	var n_sb: StyleBoxFlat = btn.get_theme_stylebox("normal") as StyleBoxFlat
	if n_sb != null:
		n_sb.bg_color = bg
		n_sb.border_color = border
	var h_sb: StyleBoxFlat = btn.get_theme_stylebox("hover") as StyleBoxFlat
	if h_sb != null:
		h_sb.bg_color = bg.lightened(0.15)
		h_sb.border_color = border.lightened(0.15)
	var p_sb: StyleBoxFlat = btn.get_theme_stylebox("pressed") as StyleBoxFlat
	if p_sb != null:
		p_sb.bg_color = bg.darkened(0.10)
		p_sb.border_color = border


func _apply_end_turn_btn_style(bg: Color, border: Color, label: String, font_sz: int, tip: String) -> void:
	_end_turn_btn.text = label
	_end_turn_btn.tooltip_text = tip
	_end_turn_btn.add_theme_font_size_override("font_size", font_sz)
	var et_norm: StyleBoxFlat = _end_turn_btn.get_theme_stylebox("normal") as StyleBoxFlat
	if et_norm != null:
		et_norm.bg_color = bg
		et_norm.border_color = border
	var et_hov: StyleBoxFlat = _end_turn_btn.get_theme_stylebox("hover") as StyleBoxFlat
	if et_hov != null:
		et_hov.bg_color = bg.lightened(0.15)
		et_hov.border_color = border.lightened(0.15)
	var et_prs: StyleBoxFlat = _end_turn_btn.get_theme_stylebox("pressed") as StyleBoxFlat
	if et_prs != null:
		et_prs.bg_color = bg.darkened(0.10)
		et_prs.border_color = border


func _clear_children(node: Node) -> void:
	if node == null:
		return
	for ch: Node in node.get_children():
		node.remove_child(ch)
		ch.queue_free()
