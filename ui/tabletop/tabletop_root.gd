extends Control

## 阿卡姆恐怖 · 第一关《聚集于此》2D 沉浸式桌面主界面
## 严格架构：全量画面由只读 ViewStateDto 驱动，全部玩家操作转为 5 类封闭 InteractionAnswer 走 Rust 内核。

var _client: RulesBridgeClient
var _art_cache: CardArtCache
var _view_state: Dictionary = {}
var _seed_counter: int = 100
var _last_seen_test_str: String = ""

# Top HUD Bar
var _round_pill_lbl: Label
var _phase_pills: Dictionary = {}
var _chaos_btn: Button
var _rng_mode_btn: Button
var _undo_btn: Button
var _last_test_pill: PanelContainer
var _last_test_lbl: RichTextLabel
var _status_lbl: Label
var _auto_mode_opt: OptionButton

# Middle Tabletop: Story Column + Spatial Location Board
var _agenda_host: Control
var _act_host: Control
var _ref_host: Control
var _enc_deck_lbl: Label
var _enc_discard_lbl: Label
var _location_board: LocationBoard

# Bottom Player Cockpit: Roland Dashboard + Play/Threat Strip + HandFan + Action Dock
var _roland_card_host: Control
var _action_pips_box: HBoxContainer
var _health_lbl: Label
var _sanity_lbl: Label
var _resource_lbl: Label
var _clue_lbl: Label
var _deck_lbl: Label
var _discard_lbl: Label
var _play_cards_box: HBoxContainer
var _threat_panel: PanelContainer
var _threat_cards_box: HBoxContainer
var _hand_fan: HandFan
var _action_dock_box: VBoxContainer
var _end_turn_btn: Button

# Overlays & Drawers
var _interaction_panel: InteractionPanel
var _preview_popup: CardPreviewPopup
var _chaos_drawer: PanelContainer
var _chaos_tokens_flow: HFlowContainer
var _log_drawer: PanelContainer
var _chronicle_text: RichTextLabel
var _audit_text: RichTextLabel
var _debug_drawer: PanelContainer
var _resolution_overlay: PanelContainer
var _resolution_title: Label
var _resolution_body: Label


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	CardTextCatalog.ensure_loaded()
	_art_cache = CardArtCache.new()
	add_child(_art_cache)
	_build_tabletop_ui()
	_boot_rules_bridge()


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey:
		var kev: InputEventKey = event as InputEventKey
		if kev.pressed and not kev.echo and kev.ctrl_pressed and kev.keycode == KEY_Z:
			_on_undo_pressed()
			get_viewport().set_input_as_handled()


func _draw() -> void:
	# Smooth obsidian base (radial lantern glow rendered by GradientTexture2D background node)
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.045, 0.062, 0.080))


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
	if _resolution_overlay != null:
		_resolution_overlay.visible = false
	var res: Dictionary = _client.init_preset_scenario("the_gathering_full")
	if res.has("_error"):
		_set_status("初始化剧本失败：%s" % str(res["_error"]), Color(0.96, 0.45, 0.40))
		return
	# Generate a fresh random root seed for each new game/save (preserved across Undo in FixedPerSave mode!)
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
	_refresh_view()


func _next_seed() -> int:
	_seed_counter += 1
	return _seed_counter


func _set_status(msg: String, color: Color = Color(0.76, 0.84, 0.78)) -> void:
	if _status_lbl != null:
		_status_lbl.text = msg
		_status_lbl.modulate = color


# =============================================================================
# 2D Card Game UI Construction
# =============================================================================

func _build_tabletop_ui() -> void:
	# Smooth radial gradient Lovecraftian playmat felt (zero banding rings!)
	var bg_tex: TextureRect = TextureRect.new()
	bg_tex.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	bg_tex.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bg_tex.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	var grad: Gradient = Gradient.new()
	grad.offsets = PackedFloat32Array([0.0, 0.42, 0.78, 1.0])
	grad.colors = PackedColorArray([
		Color(0.115, 0.175, 0.185, 1.0),
		Color(0.075, 0.115, 0.130, 1.0),
		Color(0.050, 0.070, 0.090, 1.0),
		Color(0.035, 0.045, 0.062, 1.0),
	])
	var rtex: GradientTexture2D = GradientTexture2D.new()
	rtex.width = 512
	rtex.height = 512
	rtex.fill = GradientTexture2D.FILL_RADIAL
	rtex.fill_from = Vector2(0.55, 0.38)
	rtex.fill_to = Vector2(1.05, 0.98)
	rtex.gradient = grad
	bg_tex.texture = rtex
	add_child(bg_tex)

	var root_v: VBoxContainer = VBoxContainer.new()
	root_v.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	root_v.add_theme_constant_override("separation", 0)
	add_child(root_v)

	# ── 1. Slim Top HUD Bar (46px) ───────────────────────────────────────────
	var top_bar: PanelContainer = _make_styled_panel(
		Color(0.04, 0.055, 0.075, 0.94),
		Color(0.32, 0.26, 0.16, 0.80),
		0, 0, 12, 12, 6, 6
	)
	top_bar.custom_minimum_size = Vector2(0, 46)
	root_v.add_child(top_bar)

	var top_h: HBoxContainer = HBoxContainer.new()
	top_h.add_theme_constant_override("separation", 10)
	top_bar.add_child(top_h)

	var emblem: Label = Label.new()
	emblem.text = "✦ 聚集于此 · THE GATHERING"
	emblem.add_theme_font_size_override("font_size", 15)
	emblem.modulate = Color(0.94, 0.80, 0.46)
	top_h.add_child(emblem)

	var round_box: PanelContainer = _make_styled_panel(Color(0.11, 0.14, 0.19), Color(0.46, 0.38, 0.24), 1, 10, 10, 10, 2, 2)
	top_h.add_child(round_box)
	_round_pill_lbl = Label.new()
	_round_pill_lbl.text = "第 1 回合"
	_round_pill_lbl.add_theme_font_size_override("font_size", 12)
	_round_pill_lbl.modulate = Color(0.95, 0.92, 0.84)
	round_box.add_child(_round_pill_lbl)

	# 4-Phase Stepper
	var phase_row: HBoxContainer = HBoxContainer.new()
	phase_row.add_theme_constant_override("separation", 4)
	top_h.add_child(phase_row)
	for p_key: String in ["MYTHOS", "INVESTIGATION", "ENEMY", "UPKEEP"]:
		var p_pill: PanelContainer = _make_styled_panel(Color(0.08, 0.10, 0.13), Color(0.22, 0.25, 0.30), 1, 8, 8, 8, 2, 2)
		var p_lbl: Label = Label.new()
		p_lbl.text = _phase_short(p_key)
		p_lbl.add_theme_font_size_override("font_size", 11)
		p_pill.add_child(p_lbl)
		phase_row.add_child(p_pill)
		_phase_pills[p_key] = {"panel": p_pill, "label": p_lbl}

	# Chaos Bag Drawer Toggle
	_chaos_btn = _make_hud_btn("🎲 混乱袋 (0)", Color(0.14, 0.13, 0.22), Color(0.56, 0.44, 0.78))
	_chaos_btn.pressed.connect(func() -> void:
		_chaos_drawer.visible = not _chaos_drawer.visible
		if _chaos_drawer.visible:
			_render_chaos_drawer()
	)
	top_h.add_child(_chaos_btn)

	# Last Skill Test Compact Result Chip (RichTextLabel supports inline arkham_icon3.ttf glyphs!)
	_last_test_pill = _make_styled_panel(Color(0.10, 0.16, 0.20, 0.94), Color(0.42, 0.72, 0.86), 1, 10, 10, 10, 3, 3)
	_last_test_pill.visible = false
	top_h.add_child(_last_test_pill)
	_last_test_lbl = RichTextLabel.new()
	_last_test_lbl.bbcode_enabled = true
	_last_test_lbl.fit_content = true
	_last_test_lbl.scroll_active = false
	_last_test_lbl.autowrap_mode = TextServer.AUTOWRAP_OFF
	_last_test_lbl.add_theme_font_size_override("normal_font_size", 12)
	_last_test_pill.add_child(_last_test_lbl)

	_status_lbl = Label.new()
	_status_lbl.add_theme_font_size_override("font_size", 12)
	_status_lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_status_lbl.clip_text = true
	_status_lbl.custom_minimum_size = Vector2(120, 0)
	_status_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_status_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	top_h.add_child(_status_lbl)

	var log_btn: Button = _make_hud_btn("📜 战报", Color(0.12, 0.15, 0.20), Color(0.42, 0.48, 0.58))
	log_btn.pressed.connect(func() -> void: _log_drawer.visible = not _log_drawer.visible)
	top_h.add_child(log_btn)

	_rng_mode_btn = _make_hud_btn("🔒 存档固定", Color(0.11, 0.20, 0.22), Color(0.38, 0.72, 0.78))
	_rng_mode_btn.pressed.connect(_on_toggle_rng_mode_pressed)
	top_h.add_child(_rng_mode_btn)

	_undo_btn = _make_hud_btn("↩ 撤回", Color(0.16, 0.17, 0.24), Color(0.52, 0.58, 0.80))
	_undo_btn.disabled = true
	_undo_btn.pressed.connect(_on_undo_pressed)
	top_h.add_child(_undo_btn)

	var dbg_btn: Button = _make_hud_btn("⚙ 调试", Color(0.12, 0.14, 0.18), Color(0.38, 0.42, 0.50))
	dbg_btn.pressed.connect(func() -> void: _debug_drawer.visible = not _debug_drawer.visible)
	top_h.add_child(dbg_btn)

	var restart_btn: Button = _make_hud_btn("↻ 重开", Color(0.20, 0.15, 0.12), Color(0.68, 0.50, 0.30))
	restart_btn.pressed.connect(_restart_gathering)
	top_h.add_child(restart_btn)

	# ── 2. Middle Playmat (Story Dock + Spatial Location Board) ──────────────
	var mid_margin: MarginContainer = MarginContainer.new()
	mid_margin.size_flags_vertical = Control.SIZE_EXPAND_FILL
	mid_margin.add_theme_constant_override("margin_left", 12)
	mid_margin.add_theme_constant_override("margin_right", 12)
	mid_margin.add_theme_constant_override("margin_top", 8)
	mid_margin.add_theme_constant_override("margin_bottom", 6)
	root_v.add_child(mid_margin)

	var mid_h: HBoxContainer = HBoxContainer.new()
	mid_h.add_theme_constant_override("separation", 12)
	mid_margin.add_child(mid_h)

	# Left Story Column (Agenda + Act + Scenario Ref & Encounter Stack)
	var story_panel: PanelContainer = _make_styled_panel(
		Color(0.055, 0.068, 0.090, 0.82),
		Color(0.36, 0.29, 0.20, 0.72),
		1, 10, 10, 10, 8, 8
	)
	story_panel.custom_minimum_size = Vector2(236, 0)
	mid_h.add_child(story_panel)

	var story_v: VBoxContainer = VBoxContainer.new()
	story_v.add_theme_constant_override("separation", 8)
	story_panel.add_child(story_v)

	story_v.add_child(_mini_section("密谋与场景（悬停看译文 · 右键翻面）"))

	_agenda_host = Control.new()
	_agenda_host.custom_minimum_size = Vector2(214, 150)
	story_v.add_child(_agenda_host)

	_act_host = Control.new()
	_act_host.custom_minimum_size = Vector2(214, 150)
	story_v.add_child(_act_host)

	var deck_row: HBoxContainer = HBoxContainer.new()
	deck_row.add_theme_constant_override("separation", 8)
	deck_row.size_flags_vertical = Control.SIZE_EXPAND_FILL
	story_v.add_child(deck_row)

	_ref_host = Control.new()
	_ref_host.custom_minimum_size = Vector2(72, 100)
	deck_row.add_child(_ref_host)

	var enc_col: VBoxContainer = VBoxContainer.new()
	enc_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	enc_col.alignment = BoxContainer.ALIGNMENT_CENTER
	enc_col.add_theme_constant_override("separation", 6)
	deck_row.add_child(enc_col)

	var enc_pile: PanelContainer = _make_styled_panel(Color(0.18, 0.09, 0.12, 0.92), Color(0.62, 0.28, 0.34), 1, 8, 8, 8, 6, 6)
	enc_col.add_child(enc_pile)
	var enc_v: VBoxContainer = VBoxContainer.new()
	enc_v.alignment = BoxContainer.ALIGNMENT_CENTER
	enc_v.add_theme_constant_override("separation", 2)
	enc_pile.add_child(enc_v)
	var enc_hdr_h: HBoxContainer = HBoxContainer.new()
	enc_hdr_h.alignment = BoxContainer.ALIGNMENT_CENTER
	enc_hdr_h.add_theme_constant_override("separation", 4)
	enc_v.add_child(enc_hdr_h)
	enc_hdr_h.add_child(ArkhamIcons.make_icon_label("skull", 14, Color(0.94, 0.68, 0.74)))
	var enc_title: Label = Label.new()
	enc_title.text = "遭遇牌堆"
	enc_title.add_theme_font_size_override("font_size", 12)
	enc_title.modulate = Color(0.95, 0.78, 0.78)
	enc_hdr_h.add_child(enc_title)
	_enc_deck_lbl = Label.new()
	_enc_deck_lbl.text = "26 张"
	_enc_deck_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_enc_deck_lbl.add_theme_font_size_override("font_size", 12)
	_enc_deck_lbl.modulate = Color(0.95, 0.78, 0.78)
	enc_v.add_child(_enc_deck_lbl)

	var enc_disc: PanelContainer = _make_styled_panel(Color(0.10, 0.11, 0.15, 0.88), Color(0.32, 0.35, 0.42), 1, 8, 8, 8, 4, 4)
	enc_col.add_child(enc_disc)
	_enc_discard_lbl = Label.new()
	_enc_discard_lbl.text = "遭遇弃牌：0"
	_enc_discard_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_enc_discard_lbl.add_theme_font_size_override("font_size", 11)
	_enc_discard_lbl.modulate = Color(0.72, 0.76, 0.82)
	enc_disc.add_child(_enc_discard_lbl)

	# Center-Right Spatial Location Board
	_location_board = LocationBoard.new()
	_location_board.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_location_board.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_location_board.bind_art_cache(_art_cache)
	_location_board.card_hovered.connect(_on_card_hovered)
	_location_board.card_unhovered.connect(_on_card_unhovered)
	_location_board.card_right_clicked.connect(_on_card_right_clicked)
	_location_board.window_entry_triggered.connect(_on_window_entry_direct)
	mid_h.add_child(_location_board)

	# ── 3. Bottom Player Cockpit (308px) ─────────────────────────────────────
	var cockpit: PanelContainer = _make_styled_panel(
		Color(0.048, 0.058, 0.078, 0.94),
		Color(0.42, 0.34, 0.22, 0.85),
		1, 0, 12, 12, 8, 8
	)
	cockpit.custom_minimum_size = Vector2(0, 322)
	root_v.add_child(cockpit)

	var cock_h: HBoxContainer = HBoxContainer.new()
	cock_h.add_theme_constant_override("separation", 12)
	cockpit.add_child(cock_h)

	# Left: Investigator Portrait & Tactile Counters (246px)
	var inv_col: VBoxContainer = VBoxContainer.new()
	inv_col.custom_minimum_size = Vector2(246, 0)
	inv_col.add_theme_constant_override("separation", 6)
	cock_h.add_child(inv_col)

	_roland_card_host = Control.new()
	_roland_card_host.custom_minimum_size = Vector2(242, 170)
	inv_col.add_child(_roland_card_host)

	# Action Pips Row
	var pips_panel: PanelContainer = _make_styled_panel(Color(0.08, 0.10, 0.14), Color(0.36, 0.30, 0.18), 1, 8, 8, 8, 4, 4)
	inv_col.add_child(pips_panel)
	var pips_h: HBoxContainer = HBoxContainer.new()
	pips_h.alignment = BoxContainer.ALIGNMENT_CENTER
	pips_h.add_theme_constant_override("separation", 8)
	pips_panel.add_child(pips_h)
	var pips_title: Label = Label.new()
	pips_title.text = "行动点"
	pips_title.add_theme_font_size_override("font_size", 11)
	pips_title.modulate = Color(0.84, 0.76, 0.56)
	pips_h.add_child(pips_title)
	_action_pips_box = HBoxContainer.new()
	_action_pips_box.add_theme_constant_override("separation", 6)
	pips_h.add_child(_action_pips_box)

	# Health / Sanity / Resource / Clue Tactile Grid
	var stats_grid: GridContainer = GridContainer.new()
	stats_grid.columns = 2
	stats_grid.add_theme_constant_override("h_separation", 6)
	stats_grid.add_theme_constant_override("v_separation", 4)
	inv_col.add_child(stats_grid)

	_health_lbl = _add_stat_chip(stats_grid, Color(0.34, 0.12, 0.14), Color(0.86, 0.36, 0.34), Color(0.98, 0.74, 0.72), "health")
	_sanity_lbl = _add_stat_chip(stats_grid, Color(0.16, 0.16, 0.34), Color(0.56, 0.54, 0.92), Color(0.84, 0.82, 0.98), "sanity")
	_resource_lbl = _add_stat_chip(stats_grid, Color(0.24, 0.20, 0.10), Color(0.86, 0.70, 0.30), Color(0.98, 0.88, 0.58), "bullet")
	_clue_lbl = _add_stat_chip(stats_grid, Color(0.10, 0.24, 0.28), Color(0.38, 0.82, 0.88), Color(0.76, 0.96, 0.98), "compass")

	var deck_info_h: HBoxContainer = HBoxContainer.new()
	deck_info_h.add_theme_constant_override("separation", 8)
	inv_col.add_child(deck_info_h)
	_deck_lbl = Label.new()
	_deck_lbl.add_theme_font_size_override("font_size", 11)
	_deck_lbl.modulate = Color(0.70, 0.76, 0.84)
	_deck_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	deck_info_h.add_child(_deck_lbl)
	_discard_lbl = Label.new()
	_discard_lbl.add_theme_font_size_override("font_size", 11)
	_discard_lbl.modulate = Color(0.64, 0.68, 0.76)
	deck_info_h.add_child(_discard_lbl)

	# Center: Play Area + Threat Area + Arched HandFan (Expands!)
	var center_cock: VBoxContainer = VBoxContainer.new()
	center_cock.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	center_cock.add_theme_constant_override("separation", 6)
	cock_h.add_child(center_cock)

	# Upper strip: Assets & Engaged Threat (136px so bottom action pills never clip!)
	var field_strip: HBoxContainer = HBoxContainer.new()
	field_strip.custom_minimum_size = Vector2(0, 138)
	field_strip.add_theme_constant_override("separation", 10)
	center_cock.add_child(field_strip)

	var play_panel: PanelContainer = _make_styled_panel(Color(0.065, 0.085, 0.11, 0.88), Color(0.24, 0.34, 0.44), 1, 8, 8, 8, 4, 4)
	play_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	field_strip.add_child(play_panel)
	var play_v: VBoxContainer = VBoxContainer.new()
	play_v.add_theme_constant_override("separation", 3)
	play_panel.add_child(play_v)
	play_v.add_child(_mini_section("场上支援（点击发光武器/能力可直用）"))
	_play_cards_box = HBoxContainer.new()
	_play_cards_box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_play_cards_box.add_theme_constant_override("separation", 10)
	play_v.add_child(_play_cards_box)

	_threat_panel = _make_styled_panel(Color(0.16, 0.07, 0.08, 0.90), Color(0.76, 0.28, 0.26), 1, 8, 8, 8, 4, 4)
	_threat_panel.custom_minimum_size = Vector2(210, 0)
	field_strip.add_child(_threat_panel)
	var threat_v: VBoxContainer = VBoxContainer.new()
	threat_v.add_theme_constant_override("separation", 3)
	_threat_panel.add_child(threat_v)
	var threat_hdr_h: HBoxContainer = HBoxContainer.new()
	threat_hdr_h.add_theme_constant_override("separation", 4)
	threat_v.add_child(threat_hdr_h)
	threat_hdr_h.add_child(ArkhamIcons.make_icon_label("combat", 13, ArkhamIcons.color_for("combat")))
	var threat_hdr: Label = _mini_section("威胁区（交战敌人）")
	threat_hdr.modulate = Color(0.98, 0.64, 0.60)
	threat_hdr_h.add_child(threat_hdr)
	_threat_cards_box = HBoxContainer.new()
	_threat_cards_box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_threat_cards_box.add_theme_constant_override("separation", 12)
	threat_v.add_child(_threat_cards_box)

	# Lower strip: Fanned Hand
	_hand_fan = HandFan.new()
	_hand_fan.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_hand_fan.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_hand_fan.bind_art_cache(_art_cache)
	_hand_fan.card_hovered.connect(_on_card_hovered)
	_hand_fan.card_unhovered.connect(_on_card_unhovered)
	_hand_fan.card_right_clicked.connect(_on_card_right_clicked)
	_hand_fan.card_clicked.connect(_on_hand_card_clicked)
	center_cock.add_child(_hand_fan)

	# Right: Action Dock & Prominent End Turn / Forfeit Button (228px)
	var dock_panel: PanelContainer = _make_styled_panel(Color(0.06, 0.078, 0.105, 0.92), Color(0.36, 0.30, 0.20), 1, 8, 8, 8, 6, 6)
	dock_panel.custom_minimum_size = Vector2(228, 0)
	cock_h.add_child(dock_panel)

	var dock_v: VBoxContainer = VBoxContainer.new()
	dock_v.add_theme_constant_override("separation", 6)
	dock_panel.add_child(dock_v)
	dock_v.add_child(_mini_section("调查行动快捷栏"))

	var dock_scroll: ScrollContainer = ScrollContainer.new()
	dock_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	dock_v.add_child(dock_scroll)
	_action_dock_box = VBoxContainer.new()
	_action_dock_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_action_dock_box.add_theme_constant_override("separation", 4)
	dock_scroll.add_child(_action_dock_box)

	_end_turn_btn = _make_hud_btn("结束本回合 ⏭", Color(0.24, 0.20, 0.12), Color(0.76, 0.62, 0.32))
	_end_turn_btn.custom_minimum_size = Vector2(0, 42)
	_end_turn_btn.add_theme_font_size_override("font_size", 14)
	_end_turn_btn.pressed.connect(_on_end_turn_pressed)
	dock_v.add_child(_end_turn_btn)

	# ── 4. Top-Layer Overlays, Drawers & Floating Preview ────────────────────
	_interaction_panel = InteractionPanel.new()
	_interaction_panel.bind_art_cache(_art_cache)
	_interaction_panel.answer_submitted.connect(_on_interaction_answer_submitted)
	_interaction_panel.timeout_requested.connect(_on_interaction_timeout_requested)
	_interaction_panel.card_hovered.connect(_on_card_hovered)
	_interaction_panel.card_unhovered.connect(_on_card_unhovered)
	_interaction_panel.card_right_clicked.connect(_on_card_right_clicked)
	add_child(_interaction_panel)

	_build_chaos_drawer()
	_build_log_drawer()
	_build_debug_drawer()
	_build_resolution_overlay()

	_preview_popup = CardPreviewPopup.new()
	_preview_popup.bind_art_cache(_art_cache)
	add_child(_preview_popup)


func _build_chaos_drawer() -> void:
	_chaos_drawer = _make_styled_panel(Color(0.06, 0.07, 0.10, 0.96), Color(0.62, 0.48, 0.84), 2, 10, 14, 14, 10, 10)
	_chaos_drawer.set_anchors_preset(Control.PRESET_TOP_LEFT)
	_chaos_drawer.position = Vector2(360, 52)
	_chaos_drawer.custom_minimum_size = Vector2(400, 0)
	_chaos_drawer.z_index = 110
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
	_log_drawer.offset_left = -380
	_log_drawer.offset_top = 52
	_log_drawer.offset_right = -10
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
	_debug_drawer.offset_left = -300
	_debug_drawer.offset_right = -12
	_debug_drawer.offset_top = 52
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
	_resolution_overlay.custom_minimum_size = Vector2(520, 220)
	_resolution_overlay.z_index = 130
	_resolution_overlay.visible = false
	add_child(_resolution_overlay)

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
# Read-Only ViewState Rendering (`ViewStateDto` -> 2D Tabletop)
# =============================================================================

func _refresh_view() -> void:
	if _client == null or not _client.is_ready():
		return
	var vs: Dictionary = _client.fetch_view_state()
	if vs.has("_error"):
		_set_status("读取 ViewState 失败：%s" % str(vs["_error"]), Color(0.96, 0.45, 0.40))
		return
	_view_state = vs
	_preview_popup.hide_preview()

	_render_top_hud()
	_render_story_dock()
	_location_board.render(_view_state)
	_render_player_cockpit()
	_render_action_dock()
	_render_chronicle_and_audit()
	if _chaos_drawer.visible:
		_render_chaos_drawer()
	_render_resolution_if_done()

	var pending_var: Variant = _view_state.get("pending_interaction", null)
	if pending_var is Dictionary and not (pending_var as Dictionary).is_empty():
		_interaction_panel.render_request(pending_var as Dictionary, _view_state)
	else:
		_interaction_panel.clear_request()


func _render_top_hud() -> void:
	var round_num: int = int(_view_state.get("round", 1))
	_round_pill_lbl.text = "第 %d 回合" % round_num

	var phase_step: String = str(_view_state.get("phase_step", "INVESTIGATION"))
	var active_phase: String = "INVESTIGATION" if (phase_step == "" or phase_step.begins_with("SETUP")) else phase_step
	for pk: Variant in _phase_pills.keys():
		var k: String = str(pk)
		var entry: Dictionary = _phase_pills[k] as Dictionary
		var p: PanelContainer = entry["panel"] as PanelContainer
		var l: Label = entry["label"] as Label
		var is_on: bool = k == active_phase
		var st: StyleBoxFlat = p.get_theme_stylebox("panel") as StyleBoxFlat
		if st != null:
			st.bg_color = Color(0.28, 0.22, 0.11) if is_on else Color(0.08, 0.10, 0.13)
			st.border_color = Color(0.94, 0.78, 0.36) if is_on else Color(0.20, 0.24, 0.30)
		l.modulate = Color(0.98, 0.90, 0.56) if is_on else Color(0.56, 0.60, 0.68)

	var chaos: Dictionary = _view_state.get("chaos_bag", {}) as Dictionary
	var bag_count: int = int(chaos.get("pool_count", 0))
	_chaos_btn.text = "🎲 混乱袋 (%d)" % bag_count

	# RNG Mode Toggle Pill + Undo Button
	var rng_m: String = str(_view_state.get("rng_mode", "fixed_per_save"))
	var rng_seed_val: int = int(_view_state.get("rng_seed", 0))
	var rng_cur: int = int(_view_state.get("rng_cursor", 0))
	if rng_m == "full_random":
		_apply_hud_btn_style(
			_rng_mode_btn,
			Color(0.24, 0.14, 0.28),
			Color(0.78, 0.52, 0.94),
			"🎲 完全随机",
			"当前模式：完全随机\n每次涉及随机的结算都会使用全新熵源；撤回后重做也会重新随机。\n点击切换为「存档固定乱数」。"
		)
	else:
		_apply_hud_btn_style(
			_rng_mode_btn,
			Color(0.11, 0.21, 0.22),
			Color(0.38, 0.76, 0.80),
			"🔒 存档固定",
			"当前模式：存档固定乱数（严防 SL）\n本局种子：%d · 已消耗 %d 次乱数\n撤回后即使改做非随机操作，下一次抽标记/洗牌仍完全一致。\n点击切换为「完全随机」。" % [rng_seed_val, rng_cur]
		)

	var u_depth: int = int(_view_state.get("undo_depth", 0))
	_undo_btn.disabled = u_depth <= 0
	_undo_btn.text = ("↩ 撤回 (%d)" % u_depth) if u_depth > 0 else "↩ 撤回"
	_undo_btn.tooltip_text = "撤回上一步玩家操作（快捷键 Ctrl+Z，当前可撤回 %d 步）" % u_depth

	var rem: Dictionary = _view_state.get("remembered", {}) as Dictionary
	var last_test: String = str(rem.get("last_skill_test", ""))
	if last_test == "":
		_last_test_pill.visible = false
	else:
		_last_test_pill.visible = true
		var ok: bool = last_test.contains("成功")
		_last_test_lbl.text = _compact_test_summary(last_test, ok)
		_last_test_lbl.tooltip_text = last_test
		_last_test_lbl.add_theme_color_override("default_color", Color(0.62, 0.96, 0.72) if ok else Color(0.98, 0.58, 0.54))
		var pst: StyleBoxFlat = _last_test_pill.get_theme_stylebox("panel") as StyleBoxFlat
		if pst != null:
			pst.bg_color = Color(0.09, 0.22, 0.16, 0.96) if ok else Color(0.26, 0.10, 0.12, 0.96)
			pst.border_color = Color(0.42, 0.86, 0.58) if ok else Color(0.92, 0.42, 0.38)
		if last_test != _last_seen_test_str:
			_last_seen_test_str = last_test
			_last_test_pill.pivot_offset = _last_test_pill.size * 0.5
			var tw: Tween = create_tween().set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
			_last_test_pill.scale = Vector2(1.18, 1.18)
			tw.tween_property(_last_test_pill, "scale", Vector2.ONE, 0.28)


func _render_story_dock() -> void:
	_clear_children(_agenda_host)
	_clear_children(_act_host)
	_clear_children(_ref_host)

	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	var agenda_id: String = str(_view_state.get("current_agenda_id", ""))
	var act_id: String = str(_view_state.get("current_act_id", ""))
	var enabled_map: Dictionary = _enabled_window_entries()
	var pi_id: String = _active_player_window_id()

	# Agenda Card (Landscape 212x148)
	if agenda_id != "" and cards_dict.has(agenda_id):
		var ainfo: Dictionary = cards_dict[agenda_id] as Dictionary
		var adef: String = str(ainfo.get("definition_id", "01105"))
		var atoks: Dictionary = ainfo.get("tokens", {}) as Dictionary
		var doom: int = int(atoks.get("doom", 0))
		var thresh: int = TabletopCatalog.doom_threshold(adef)
		var cw: CardWidget = CardWidget.new()
		cw.hover_scale = 1.04
		_agenda_host.add_child(cw)
		cw.setup(agenda_id, adef, _art_cache, Vector2(212, 148), false, true)
		var danger: bool = thresh > 0 and doom >= thresh - 1
		cw.set_visual_flags(danger, Color(0.94, 0.30, 0.44), false, false)
		cw.set_corner_badges(
			"密谋",
			Color(0.36, 0.14, 0.22, 0.94),
			"[mythos] %d / %d" % [doom, thresh] if thresh > 0 else "[mythos] %d" % doom,
			Color(0.56, 0.14, 0.26, 0.96)
		)
		_wire_card_hover(cw)

	# Act Card (Landscape 212x148) — glows bright gold when advanceable!
	if act_id != "" and cards_dict.has(act_id):
		var cinfo: Dictionary = cards_dict[act_id] as Dictionary
		var cdef: String = str(cinfo.get("definition_id", "01108"))
		var inv_clues: int = 0
		var invs: Array = _view_state.get("investigators", []) as Array
		if not invs.is_empty() and invs[0] is Dictionary:
			inv_clues = int((invs[0] as Dictionary).get("clues", 0))
		var clue_req: int = TabletopCatalog.clue_threshold(cdef)
		var adv_eid: String = "advance:%s" % act_id
		var can_adv: bool = pi_id != "" and enabled_map.has(adv_eid)

		var cw: CardWidget = CardWidget.new()
		cw.hover_scale = 1.04
		_act_host.add_child(cw)
		cw.setup(act_id, cdef, _art_cache, Vector2(212, 148), false, true)
		cw.set_visual_flags(can_adv, Color(0.98, 0.84, 0.32), false, false)
		var progress_tag: String = ("[compass] %d / %d" % [inv_clues, clue_req]) if clue_req > 0 else "目标：击败祭司"
		cw.set_corner_badges(
			"场景",
			Color(0.14, 0.28, 0.42, 0.94),
			progress_tag,
			Color(0.14, 0.46, 0.56, 0.96) if not can_adv else Color(0.68, 0.50, 0.12, 0.98)
		)
		if can_adv:
			cw.set_action_pills([{"entry_id": adv_eid, "icon": "fast", "label": "推进场景！", "bg": Color(0.68, 0.48, 0.12, 0.98)}])
			cw.action_badge_pressed.connect(func(eid: String) -> void: _on_window_entry_direct(pi_id, eid))
			cw.card_clicked.connect(func(_c: String, _d: String) -> void: _on_window_entry_direct(pi_id, adv_eid))
		_wire_card_hover(cw)

	# Scenario Reference Mini Card (01104)
	var ref_cw: CardWidget = CardWidget.new()
	ref_cw.hover_scale = 1.06
	_ref_host.add_child(ref_cw)
	ref_cw.setup("c_ref", "01104", _art_cache, Vector2(72, 100), false, false)
	_wire_card_hover(ref_cw)

	# Count Encounter Deck & Discard live from cards map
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
	_enc_discard_lbl.text = "遭遇弃牌：%d" % enc_disc_n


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

	# Roland Banks Landscape Card (240x168)
	var rcw: CardWidget = CardWidget.new()
	rcw.hover_scale = 1.03
	_roland_card_host.add_child(rcw)
	rcw.setup(inv_id, inv_def, _art_cache, Vector2(240, 168), false, false)
	_wire_card_hover(rcw)

	# 3 Action Pips using official Arkham [action] arrow glyph
	for i: int in range(3):
		var lit: bool = i < acts_left
		var pip_col: Color = Color(0.98, 0.82, 0.34) if lit else Color(0.32, 0.36, 0.44)
		var pip: Label = ArkhamIcons.make_icon_label("action", 19, pip_col)
		_action_pips_box.add_child(pip)
	var act_num: Label = Label.new()
	act_num.text = "%d/3" % acts_left
	act_num.add_theme_font_size_override("font_size", 12)
	act_num.modulate = Color(0.94, 0.86, 0.58) if acts_left > 0 else Color(0.54, 0.58, 0.66)
	_action_pips_box.add_child(act_num)

	_health_lbl.text = "生命 %d / %d" % [maxi(0, max_hp - dmg), max_hp]
	_sanity_lbl.text = "神智 %d / %d" % [maxi(0, max_san - hor), max_san]
	_resource_lbl.text = "资源 %d" % resources
	_clue_lbl.text = "线索 %d" % clues
	_deck_lbl.text = "玩家牌堆：%d 张" % int(inv.get("deck_count", 0))
	_discard_lbl.text = "弃牌：%d" % int(inv.get("discard_count", 0))

	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	var enabled_map: Dictionary = _enabled_window_entries()
	var pi_id: String = _active_player_window_id()

	# Play Area Assets (Visual Cards 72x100)
	var play_ids: Array = inv.get("play_card_ids", []) as Array
	if play_ids.is_empty():
		var empty_l: Label = Label.new()
		empty_l.text = "（暂无场上支援 · 从下方手牌点击蓝色发光支援卡打出）"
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
			var activate_eid: String = _find_activate_entry_for_card(cid, enabled_map)
			var can_act: bool = pi_id != "" and activate_eid != ""

			var cw: CardWidget = CardWidget.new()
			cw.hover_scale = 1.06
			_play_cards_box.add_child(cw)
			cw.setup(cid, def_id, _art_cache, Vector2(64, 88), false, true)
			cw.set_visual_flags(can_act, Color(0.98, 0.78, 0.32), false, exh)

			var ammo: int = int(toks.get("ammo", 0))
			var admg: int = int(toks.get("damage", 0))
			var ahor: int = int(toks.get("horror", 0))
			var tr_tag: String = ("[bullet] %d" % ammo) if ammo > 0 else ""
			var tl_tag: String = ""
			if admg > 0 or ahor > 0:
				tl_tag = "[damage]%d [horror]%d" % [admg, ahor]
			cw.set_corner_badges(tl_tag, Color(0.46, 0.16, 0.18, 0.94), tr_tag, Color(0.56, 0.42, 0.12, 0.96))
			if can_act:
				cw.set_action_pills([{"entry_id": activate_eid, "icon": "action", "label": "使用", "bg": Color(0.64, 0.36, 0.12, 0.96)}])
				cw.action_badge_pressed.connect(func(eid: String) -> void: _on_window_entry_direct(pi_id, eid))
				cw.card_clicked.connect(func(_c: String, _d: String) -> void: _on_window_entry_direct(pi_id, activate_eid))
			_wire_card_hover(cw)

	# Threat Area (Engaged Enemies)
	var engs: Array = _view_state.get("engagements", []) as Array
	var engaged_ids: Array[String] = []
	for e_var: Variant in engs:
		if e_var is Dictionary and str((e_var as Dictionary).get("investigator_id", "")) == inv_id:
			engaged_ids.append(str((e_var as Dictionary).get("enemy_id", "")))
	var threat_ids: Array = inv.get("threat_card_ids", []) as Array

	if engaged_ids.is_empty() and threat_ids.is_empty():
		_threat_panel.custom_minimum_size = Vector2(180, 0)
		var safe_l: Label = Label.new()
		safe_l.text = "（无交战敌人或持续诡计）"
		safe_l.add_theme_font_size_override("font_size", 12)
		safe_l.modulate = Color(0.56, 0.52, 0.56)
		_threat_cards_box.add_child(safe_l)
	else:
		var total_threats: int = engaged_ids.size() + threat_ids.size()
		_threat_panel.custom_minimum_size = Vector2(clampf(110.0 + float(total_threats) * 96.0, 220.0, 420.0), 0)
		for eid: String in engaged_ids:
			var einfo: Dictionary = cards_dict.get(eid, {}) as Dictionary
			var edef: String = str(einfo.get("definition_id", ""))
			var eexh: bool = bool(einfo.get("exhausted", false))
			var etoks: Dictionary = einfo.get("tokens", {}) as Dictionary
			var edmg: int = int(etoks.get("damage", 0))
			var emax: int = TabletopCatalog.card_health(edef)

			var ew: CardWidget = CardWidget.new()
			ew.hover_scale = 1.06
			_threat_cards_box.add_child(ew)
			ew.setup(eid, edef, _art_cache, Vector2(64, 88), false, true)
			ew.set_visual_flags(not eexh, Color(0.96, 0.32, 0.28), false, eexh)
			ew.set_corner_badges(
				"[skull]",
				Color(0.56, 0.14, 0.16, 0.96),
				("[damage]%d/%d" % [edmg, emax]) if emax > 0 else "",
				Color(0.62, 0.16, 0.16, 0.96)
			)
			var e_acts: Array[Dictionary] = []
			var fight_eid: String = "basic:fight:%s" % eid
			var evade_eid: String = "basic:evade:%s" % eid
			if pi_id != "" and enabled_map.has(fight_eid):
				e_acts.append({"entry_id": fight_eid, "icon": "combat", "label": "攻", "bg": Color(0.56, 0.18, 0.14, 0.96)})
			if pi_id != "" and enabled_map.has(evade_eid):
				e_acts.append({"entry_id": evade_eid, "icon": "agility", "label": "躲", "bg": Color(0.10, 0.40, 0.28, 0.96)})
			ew.set_action_pills(e_acts)
			ew.action_badge_pressed.connect(func(ent: String) -> void: _on_window_entry_direct(pi_id, ent))
			_wire_card_hover(ew)
		for tid_var: Variant in threat_ids:
			var tid: String = str(tid_var)
			var tinfo: Dictionary = cards_dict.get(tid, {}) as Dictionary
			var tdef: String = str(tinfo.get("definition_id", ""))
			var tw_card: CardWidget = CardWidget.new()
			tw_card.hover_scale = 1.06
			_threat_cards_box.add_child(tw_card)
			tw_card.setup(tid, tdef, _art_cache, Vector2(64, 88), false, true)
			tw_card.set_visual_flags(true, Color(0.76, 0.36, 0.86), false, false)
			tw_card.set_corner_badges("⚠", Color(0.46, 0.16, 0.56, 0.96), "", Color.TRANSPARENT)
			_wire_card_hover(tw_card)

	# Arched Interactive HandFan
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
			"badge_text": "打出" if playable else "",
			"badge_color": Color(0.14, 0.52, 0.62, 0.96),
		})
	_hand_fan.render_hand(hand_items)


func _render_action_dock() -> void:
	_clear_children(_action_dock_box)
	var rem: Dictionary = _view_state.get("remembered", {}) as Dictionary
	var has_resolution: bool = rem.has("scenario_resolution")
	var invs: Array = _view_state.get("investigators", []) as Array
	var has_loc: bool = not invs.is_empty() and str((invs[0] as Dictionary).get("location_id", "")) != ""
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if not (pend_var is Dictionary):
		# Defensive fallback: if in play with no pending modal/window, allow direct phase advance!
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
		# Hand plays live on HandFan; `basic:end_turn` lives on the dedicated pinned bottom button!
		if kind_s == "play":
			continue
		if eid == "basic:end_turn":
			has_forfeit_entry = bool(entry.get("enabled", false))
			continue
		var ab_id: String = str(entry.get("ability_id", ""))
		var cid: String = str(entry.get("card_id", ""))
		var enabled: bool = bool(entry.get("enabled", true))
		var reason: String = str(entry.get("disabled_reason", ""))
		var label: String = TabletopCatalog.ability_label(ab_id, cid, _view_state, str(entry.get("label", eid)))
		if not enabled and reason != "":
			label += " [%s]" % TabletopCatalog.disabled_reason_label(reason)

		var bg: Color = Color(0.12, 0.24, 0.30)
		var bd: Color = Color(0.36, 0.68, 0.80)
		if eid.begins_with("advance:"):
			bg = Color(0.46, 0.34, 0.10)
			bd = Color(0.96, 0.80, 0.32)
		elif eid.begins_with("basic:fight:") or eid.begins_with("activate:"):
			bg = Color(0.38, 0.16, 0.14)
			bd = Color(0.88, 0.42, 0.34)
		elif eid.begins_with("basic:move:"):
			bg = Color(0.12, 0.30, 0.22)
			bd = Color(0.36, 0.84, 0.56)

		var btn: Button = _make_hud_btn(label, bg, bd)
		btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		btn.clip_text = true
		btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		btn.tooltip_text = label
		btn.disabled = not enabled
		btn.add_theme_font_size_override("font_size", 11)
		btn.pressed.connect(func() -> void: _on_window_entry_direct(pi_id, eid))
		_action_dock_box.add_child(btn)

	# Style End Turn / Voluntary Action Forfeit button clearly for both states!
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
			"主动放弃当前剩余的 %d 点行动并立即结束调查回合（不触发借机攻击），直接推进至敌军 / 补给 / 神话阶段" % acts_left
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
		var coin: PanelContainer = _make_styled_panel(
			meta["bg"] as Color,
			meta["border"] as Color,
			2, 20, 6, 6, 4, 4
		)
		coin.custom_minimum_size = Vector2(42, 40)
		var l: Label = Label.new()
		l.text = str(meta["glyph"])
		l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		if bool(meta.get("use_icon_font", false)):
			var f: Font = ArkhamIcons.icon_font()
			if f != null:
				l.add_theme_font_override("font", f)
			l.add_theme_font_size_override("font_size", 21)
		else:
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
	var mode_zh: String = "完全随机" if rng_m == "full_random" else "存档固定乱数（严防 SL）"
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
				log_lines.append("• [R%d] %s" % [int(e.get("round", 0)), ArkhamIcons.format_bbcode(str(e.get("text", "")), 13)])
	var rem: Dictionary = _view_state.get("remembered", {}) as Dictionary
	if not rem.is_empty():
		log_lines.append("\n[b]— 战役记忆 —[/b]")
		for k: Variant in rem.keys():
			log_lines.append("• %s = [color=#f0d070]%s[/color]" % [str(k), ArkhamIcons.format_bbcode(str(rem[k]), 13)])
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
# Interaction Dispatch & Board Direct Callbacks
# =============================================================================

func _on_window_entry_direct(interaction_id: String, entry_id: String) -> void:
	_on_interaction_answer_submitted(interaction_id, {"kind": "player_window_choice", "entry_id": entry_id})


func _on_hand_card_clicked(card_id: String, _def_id: String) -> void:
	var pi_id: String = _active_player_window_id()
	if pi_id == "":
		return
	var play_eid: String = _find_play_entry_for_card(card_id, _enabled_window_entries())
	if play_eid != "":
		_on_window_entry_direct(pi_id, play_eid)


func _on_end_turn_pressed() -> void:
	var pi_id: String = _active_player_window_id()
	if pi_id != "":
		var enabled_map: Dictionary = _enabled_window_entries()
		if enabled_map.has("basic:end_turn"):
			_on_interaction_answer_submitted(pi_id, {"kind": "player_window_choice", "entry_id": "basic:end_turn"})
		else:
			_on_interaction_answer_submitted(pi_id, {"kind": "player_window_choice", "entry_id": null})
		return
	# Fallback when no player_window is open (e.g. auto-passed empty window)
	if not _client.has_pending_interaction():
		_advance_to_next_round(0, false)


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
		if p_name.begins_with("encounter_reveal:"):
			_set_status("遭遇牌已揭示 · 请确认牌面效果后继续", Color(0.96, 0.68, 0.58))
		elif p_name == "chaos_token_reveal":
			_set_status("混乱标记已揭示 · 请确认检定结果", Color(0.70, 0.90, 0.98))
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
		# When 0 actions remain AND no free/fast actions exist, preflight auto-passes (`status == "resolved"`).
		# Automatically advance through Enemy -> Upkeep -> Mythos -> Next Round!
		if pw_status == "resolved":
			_advance_to_next_round(0, true)
			return
		var left_acts: int = int(inv0.get("actions_remaining", 0))
		if left_acts > 0:
			_set_status("剩余 %d 点行动 · 操作地点/手牌，或放弃行动结束回合" % left_acts, Color(0.62, 0.90, 0.72))
		else:
			_set_status("行动点已用尽 · 仍有快速/免费操作可用，或点右下角「结束本回合」", Color(0.96, 0.82, 0.44))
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
	_set_status("%s · 已完成敌军/补给/神话阶段，进入第 %d 回合！" % [lead_msg, new_round], Color(0.58, 0.90, 0.68))
	_refresh_view()


func _on_card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2) -> void:
	_preview_popup.show_preview(card_id, definition_id, back_face, global_rect, _view_state)


func _on_card_unhovered(card_id: String) -> void:
	_preview_popup.hide_preview(card_id)


func _on_card_right_clicked(_card_id: String, _definition_id: String) -> void:
	_preview_popup.toggle_face_if_visible(_view_state)


func _on_toggle_rng_mode_pressed() -> void:
	if _client == null or not _client.is_ready():
		return
	var cur_mode: String = _client.rng_mode()
	var next_mode: String = "full_random" if cur_mode == "fixed_per_save" else "fixed_per_save"
	if _client.set_rng_mode(next_mode):
		if next_mode == "full_random":
			_set_status("已切换为「完全随机」：每次结算均实时重掷，撤回后会重新随机", Color(0.84, 0.66, 0.96))
		else:
			_set_status("已切换为「存档固定乱数」：乱数流锁定于存档，撤回重做不改变结果", Color(0.54, 0.88, 0.92))
		_refresh_view()


func _on_undo_pressed() -> void:
	if _client == null or not _client.is_ready():
		return
	if not _client.undo():
		_set_status("没有可撤回的操作", Color(0.70, 0.74, 0.80))
		return
	_last_seen_test_str = ""
	if _resolution_overlay != null:
		_resolution_overlay.visible = false
	var mode_tag: String = "完全随机" if _client.rng_mode() == "full_random" else "存档固定"
	_set_status("↩ 已撤回上一步操作（当前随机模式：%s）" % mode_tag, Color(0.72, 0.84, 0.98))
	_refresh_view()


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
	# If debug flow didn't open a new modal interaction, refresh the investigation action window so new map/enemies sync immediately!
	var vs_chk: Dictionary = _client.fetch_view_state()
	var pend_var: Variant = vs_chk.get("pending_interaction", null)
	if pend_var is Dictionary and str((pend_var as Dictionary).get("prompt", "")) == "investigation_action_window":
		var _pw: Dictionary = _client.open_action_window("inv_roland", _next_seed())
		_set_status("调试指令完成 · 行动窗已同步更新", Color(0.62, 0.90, 0.72))
		_refresh_view()
		return
	_auto_continue_turn_loop(false, "%s→%s" % [flow_id, str(res.get("status", "ok"))])


func _compact_test_summary(raw: String, ok: bool) -> String:
	var icon: String = "✔ " if ok else "✘ "
	var compact: String = raw
	compact = compact.replace("investigation · intellect", "%s 调查" % ArkhamIcons.bb("intellect", 14))
	compact = compact.replace("attack · combat", "%s 攻击" % ArkhamIcons.bb("combat", 14))
	compact = compact.replace("fight · combat", "%s 战斗" % ArkhamIcons.bb("combat", 14))
	compact = compact.replace("evasion_attempt · agility", "%s 躲避" % ArkhamIcons.bb("agility", 14))
	compact = compact.replace("evade · agility", "%s 躲避" % ArkhamIcons.bb("agility", 14))
	compact = compact.replace("parley · intellect", "%s 谈判" % ArkhamIcons.bb("intellect", 14))
	compact = compact.replace("treachery · willpower", "%s 意志" % ArkhamIcons.bb("willpower", 14))
	compact = compact.replace("treachery · intellect", "%s 智力" % ArkhamIcons.bb("intellect", 14))
	compact = compact.replace("treachery · combat", "%s 战斗" % ArkhamIcons.bb("combat", 14))
	compact = compact.replace("treachery · agility", "%s 敏捷" % ArkhamIcons.bb("agility", 14))
	compact = compact.replace("skill_test · willpower", "%s 意志" % ArkhamIcons.bb("willpower", 14))
	compact = compact.replace("skill_test · intellect", "%s 智力" % ArkhamIcons.bb("intellect", 14))
	compact = compact.replace("skill_test · combat", "%s 战斗" % ArkhamIcons.bb("combat", 14))
	compact = compact.replace("skill_test · agility", "%s 敏捷" % ArkhamIcons.bb("agility", 14))
	compact = compact.replace("基础", "")
	compact = compact.replace(" 投入+0", "")
	compact = compact.replace("混乱", "")
	compact = compact.replace("总计 ", "")
	compact = compact.replace("难度 ", "")
	compact = ArkhamIcons.format_bbcode(compact, 15)
	return icon + compact


# =============================================================================
# Lookup & Styling Helpers
# =============================================================================

func _wire_card_hover(cw: CardWidget) -> void:
	cw.card_hovered.connect(_on_card_hovered)
	cw.card_unhovered.connect(_on_card_unhovered)
	cw.card_right_clicked.connect(_on_card_right_clicked)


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


func _find_activate_entry_for_card(card_id: String, enabled_map: Dictionary) -> String:
	for eid_var: Variant in enabled_map.keys():
		var eid: String = str(eid_var)
		var e: Dictionary = enabled_map[eid_var] as Dictionary
		if eid.begins_with("activate:") and str(e.get("card_id", "")) == card_id:
			return eid
	return ""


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


func _add_stat_chip(parent: Control, bg: Color, border: Color, fg: Color, icon_name: String = "") -> Label:
	var p: PanelContainer = _make_styled_panel(bg, border, 1, 7, 6, 6, 3, 3)
	p.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(p)
	var row: HBoxContainer = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.add_theme_constant_override("separation", 4)
	p.add_child(row)
	if icon_name != "" and ArkhamIcons.has_icon(icon_name):
		row.add_child(ArkhamIcons.make_icon_label(icon_name, 14, fg))
	var l: Label = Label.new()
	l.add_theme_font_size_override("font_size", 12)
	l.modulate = fg
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	row.add_child(l)
	return l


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
	btn.add_theme_font_size_override("font_size", 12)
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.set_border_width_all(1)
	s.set_corner_radius_all(7)
	s.content_margin_left = 10
	s.content_margin_right = 10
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
