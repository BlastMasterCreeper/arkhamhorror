extends Control

## 阿卡姆恐怖 · 正式牌桌主界面（只读 ViewStateDto 投影 + 5 类封闭交互协议）。
## 严禁在此脚本中直写任何规则状态；全部变更均通过 RulesBridgeClient 走 Rust 内核。

var _client: RulesBridgeClient
var _view_state: Dictionary = {}
var _selected_card_id: String = ""
var _seed_counter: int = 100

# Header & Status
var _status_label: Label
var _meta_strip_label: Label
var _auto_mode_opt: OptionButton
var _debug_bar: HFlowContainer

# Left column: Act/Agenda + SkillTest + Locations
var _story_box: VBoxContainer
var _skill_test_panel: PanelContainer
var _skill_test_label: RichTextLabel
var _locations_box: VBoxContainer

# Center column: Investigator dashboard + Hand/Play/Threat + LastTestBanner + InteractionPanel
var _inv_header_label: RichTextLabel
var _hand_box: HFlowContainer
var _play_box: HFlowContainer
var _threat_box: HFlowContainer
var _last_test_panel: PanelContainer
var _last_test_label: Label
var _interaction_panel: InteractionPanel

# Right column: Card inspector + Chronicle/Audit tabs
var _inspector_title: Label
var _inspector_meta: Label
var _inspector_body: RichTextLabel
var _chronicle_text: RichTextLabel
var _audit_text: RichTextLabel


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	CardTextCatalog.ensure_loaded()
	_build_ui()
	_boot_rules_bridge()


func _boot_rules_bridge() -> void:
	_client = RulesBridgeClient.new()
	if not _client.is_ready():
		_set_status("引擎未就绪：%s" % _client.last_error(), Color(0.95, 0.45, 0.40))
		_interaction_panel.show_validation_error(_client.last_error())
		return

	var loaded: int = _client.load_canonical_ir()
	if loaded < 0:
		_set_status("加载 FP IR 失败：%s" % _client.last_error(), Color(0.95, 0.45, 0.40))
		return

	_client.set_interactive_skill_tests(true)
	_restart_gathering()


func _restart_gathering() -> void:
	if _client == null or not _client.is_ready():
		return
	var res: Dictionary = _client.init_preset_scenario("the_gathering_full")
	if res.has("_error"):
		_set_status("初始化剧本失败：%s" % str(res["_error"]), Color(0.95, 0.45, 0.40))
		return
	# 从头开始：1. 先选战役难度 -> 2. 自动布置书房/5资源/抽5张起手牌并进入 Mulligan -> 3. 第1回合调查阶段
	var camp_res: Dictionary = _client.trigger_flow(
		"seq.campaign",
		{"step": "campaign_setup", "campaign_id": "night_of_the_zealot"},
		"",
		"inv_roland",
		_next_seed()
	)
	if camp_res.has("_error"):
		_set_status("战役 Setup 失败：%s" % str(camp_res["_error"]), Color(0.95, 0.45, 0.40))
		return
	_selected_card_id = "inv_roland"
	_set_status("新局已开启（426 条 IR）· 第一步：选择战役难度", Color(0.58, 0.88, 0.66))
	_refresh_view()


func _next_seed() -> int:
	_seed_counter += 1
	return _seed_counter


func _set_status(msg: String, color: Color = Color(0.70, 0.82, 0.72)) -> void:
	_status_label.text = msg
	_status_label.modulate = color


# =============================================================================
# UI Construction (Dark Lovecraftian Brass & Parchment Theme)
# =============================================================================

func _build_ui() -> void:
	var bg: ColorRect = ColorRect.new()
	bg.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	bg.color = Color(0.06, 0.07, 0.10)
	bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(bg)

	var margin: MarginContainer = MarginContainer.new()
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	margin.add_theme_constant_override("margin_left", 12)
	margin.add_theme_constant_override("margin_right", 12)
	margin.add_theme_constant_override("margin_top", 10)
	margin.add_theme_constant_override("margin_bottom", 10)
	add_child(margin)

	var root_v: VBoxContainer = VBoxContainer.new()
	root_v.add_theme_constant_override("separation", 8)
	margin.add_child(root_v)

	# 1. Top Header
	var header: HBoxContainer = HBoxContainer.new()
	header.add_theme_constant_override("separation", 10)
	root_v.add_child(header)

	var title: Label = Label.new()
	title.text = "阿卡姆恐怖 · 正式牌桌 (RulesBridge FP IR)"
	title.add_theme_font_size_override("font_size", 21)
	title.modulate = Color(0.93, 0.82, 0.52)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title)

	_status_label = Label.new()
	_status_label.add_theme_font_size_override("font_size", 13)
	header.add_child(_status_label)

	_auto_mode_opt = OptionButton.new()
	_auto_mode_opt.add_item("交互模式：询问 (Ask)", 0)
	_auto_mode_opt.add_item("交互模式：注册序", 1)
	_auto_mode_opt.add_item("交互模式：随机", 2)
	_auto_mode_opt.item_selected.connect(_on_auto_mode_changed)
	header.add_child(_auto_mode_opt)

	var restart_btn: Button = Button.new()
	restart_btn.text = "新开一局《聚集》"
	restart_btn.pressed.connect(_restart_gathering)
	header.add_child(restart_btn)

	var debug_toggle: Button = Button.new()
	debug_toggle.text = "调试面板"
	debug_toggle.pressed.connect(func() -> void:
		if _debug_bar != null:
			_debug_bar.visible = not _debug_bar.visible
	)
	header.add_child(debug_toggle)

	var sandbox_btn: Button = Button.new()
	sandbox_btn.text = "测卡沙盒"
	sandbox_btn.pressed.connect(func() -> void:
		get_tree().change_scene_to_file("res://ui/sandbox/sandbox.tscn")
	)
	header.add_child(sandbox_btn)

	# 2. Global Frame Telemetry + Optional Collapsible Debug Strip
	var bar_panel: PanelContainer = _make_panel(Color(0.09, 0.10, 0.14), Color(0.24, 0.27, 0.34))
	root_v.add_child(bar_panel)

	var bar_v: VBoxContainer = VBoxContainer.new()
	bar_v.add_theme_constant_override("separation", 6)
	bar_panel.add_child(bar_v)

	_meta_strip_label = Label.new()
	_meta_strip_label.add_theme_font_size_override("font_size", 13)
	_meta_strip_label.modulate = Color(0.84, 0.86, 0.90)
	bar_v.add_child(_meta_strip_label)

	_debug_bar = HFlowContainer.new()
	_debug_bar.visible = false
	_debug_bar.add_theme_constant_override("h_separation", 6)
	_debug_bar.add_theme_constant_override("v_separation", 4)
	bar_v.add_child(_debug_bar)

	_add_drive_button(_debug_bar, "[调试] 强推密谋", _on_drive_advance_agenda1)
	_add_drive_button(_debug_bar, "[调试] 强推场景1a", _on_drive_advance_act1)
	_add_drive_button(_debug_bar, "[调试] 召唤祭司", _on_drive_spawn_priest)
	_add_drive_button(_debug_bar, "[调试] 秒杀祭司", _on_drive_defeat_priest)

	# 3. Main 3-Column Body
	var body: HBoxContainer = HBoxContainer.new()
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation", 10)
	root_v.add_child(body)

	# —— Left Column: Story (Act/Agenda) + Active Skill Test + Locations ——
	var left_col: VBoxContainer = VBoxContainer.new()
	left_col.custom_minimum_size = Vector2(320, 0)
	left_col.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left_col.add_theme_constant_override("separation", 8)
	body.add_child(left_col)

	var story_panel: PanelContainer = _make_panel(Color(0.10, 0.10, 0.13), Color(0.45, 0.34, 0.24))
	left_col.add_child(story_panel)
	_story_box = VBoxContainer.new()
	_story_box.add_theme_constant_override("separation", 4)
	story_panel.add_child(_story_box)

	_skill_test_panel = _make_panel(Color(0.14, 0.11, 0.18), Color(0.72, 0.48, 0.85))
	_skill_test_panel.visible = false
	left_col.add_child(_skill_test_panel)
	_skill_test_label = RichTextLabel.new()
	_skill_test_label.bbcode_enabled = true
	_skill_test_label.fit_content = true
	_skill_test_panel.add_child(_skill_test_label)

	var loc_panel: PanelContainer = _make_panel(Color(0.09, 0.10, 0.13), Color(0.26, 0.30, 0.38))
	loc_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left_col.add_child(loc_panel)

	var loc_v: VBoxContainer = VBoxContainer.new()
	loc_v.add_theme_constant_override("separation", 6)
	loc_panel.add_child(loc_v)
	loc_v.add_child(_section_label("地点网络（点击卡牌查看详情）"))

	var loc_scroll: ScrollContainer = ScrollContainer.new()
	loc_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	loc_v.add_child(loc_scroll)
	_locations_box = VBoxContainer.new()
	_locations_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_locations_box.add_theme_constant_override("separation", 6)
	loc_scroll.add_child(_locations_box)

	# —— Center Column: Investigator Tabletop + Unified 5-Kind InteractionPanel ——
	var center_col: VBoxContainer = VBoxContainer.new()
	center_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	center_col.size_flags_vertical = Control.SIZE_EXPAND_FILL
	center_col.add_theme_constant_override("separation", 8)
	body.add_child(center_col)

	var inv_panel: PanelContainer = _make_panel(Color(0.09, 0.11, 0.14), Color(0.32, 0.45, 0.56))
	inv_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	center_col.add_child(inv_panel)

	var inv_scroll: ScrollContainer = ScrollContainer.new()
	inv_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	inv_panel.add_child(inv_scroll)

	var inv_v: VBoxContainer = VBoxContainer.new()
	inv_v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	inv_v.add_theme_constant_override("separation", 8)
	inv_scroll.add_child(inv_v)

	_inv_header_label = RichTextLabel.new()
	_inv_header_label.bbcode_enabled = true
	_inv_header_label.fit_content = true
	inv_v.add_child(_inv_header_label)

	inv_v.add_child(_section_label("场上支援区"))
	_play_box = HFlowContainer.new()
	_play_box.add_theme_constant_override("h_separation", 6)
	_play_box.add_theme_constant_override("v_separation", 6)
	inv_v.add_child(_play_box)

	inv_v.add_child(_section_label("手牌区"))
	_hand_box = HFlowContainer.new()
	_hand_box.add_theme_constant_override("h_separation", 6)
	_hand_box.add_theme_constant_override("v_separation", 6)
	inv_v.add_child(_hand_box)

	inv_v.add_child(_section_label("威胁区"))
	_threat_box = HFlowContainer.new()
	_threat_box.add_theme_constant_override("h_separation", 6)
	_threat_box.add_theme_constant_override("v_separation", 6)
	inv_v.add_child(_threat_box)

	_last_test_panel = _make_panel(Color(0.11, 0.14, 0.19), Color(0.42, 0.62, 0.82))
	_last_test_panel.visible = false
	center_col.add_child(_last_test_panel)
	_last_test_label = Label.new()
	_last_test_label.add_theme_font_size_override("font_size", 13)
	_last_test_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_last_test_panel.add_child(_last_test_label)

	_interaction_panel = InteractionPanel.new()
	_interaction_panel.answer_submitted.connect(_on_interaction_answer_submitted)
	_interaction_panel.timeout_requested.connect(_on_interaction_timeout_requested)
	center_col.add_child(_interaction_panel)

	# —— Right Column: Parchment Card Inspector + Chronicle/Audit Tabs ——
	var right_col: VBoxContainer = VBoxContainer.new()
	right_col.custom_minimum_size = Vector2(330, 0)
	right_col.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right_col.add_theme_constant_override("separation", 8)
	body.add_child(right_col)

	var insp_panel: PanelContainer = _make_panel(Color(0.92, 0.88, 0.78), Color(0.32, 0.24, 0.16))
	insp_panel.custom_minimum_size = Vector2(0, 240)
	right_col.add_child(insp_panel)

	var insp_v: VBoxContainer = VBoxContainer.new()
	insp_v.add_theme_constant_override("separation", 4)
	insp_panel.add_child(insp_v)

	_inspector_title = Label.new()
	_inspector_title.add_theme_font_size_override("font_size", 18)
	_inspector_title.modulate = Color(0.12, 0.08, 0.05)
	_inspector_title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	insp_v.add_child(_inspector_title)

	_inspector_meta = Label.new()
	_inspector_meta.add_theme_font_size_override("font_size", 12)
	_inspector_meta.modulate = Color(0.32, 0.24, 0.16)
	_inspector_meta.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	insp_v.add_child(_inspector_meta)

	insp_v.add_child(HSeparator.new())

	_inspector_body = RichTextLabel.new()
	_inspector_body.bbcode_enabled = true
	_inspector_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_inspector_body.custom_minimum_size = Vector2(0, 140)
	_inspector_body.add_theme_color_override("default_color", Color(0.10, 0.08, 0.05))
	insp_v.add_child(_inspector_body)

	var tabs: TabContainer = TabContainer.new()
	tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right_col.add_child(tabs)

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


# =============================================================================
# Read-Only ViewState Rendering (`ViewStateDto` -> UI)
# =============================================================================

func _refresh_view() -> void:
	if _client == null or not _client.is_ready():
		return
	var vs: Dictionary = _client.fetch_view_state()
	if vs.has("_error"):
		_set_status("读取 ViewState 失败：%s" % str(vs["_error"]), Color(0.95, 0.45, 0.40))
		return
	_view_state = vs

	_render_telemetry()
	_render_story_and_skill_test()
	_render_locations()
	_render_investigator_area()
	_render_last_test_banner()
	_render_card_inspector()
	_render_chronicle_and_audit()

	var pending_var: Variant = _view_state.get("pending_interaction", null)
	if pending_var is Dictionary and not (pending_var as Dictionary).is_empty():
		_interaction_panel.render_request(pending_var as Dictionary, _view_state)
	else:
		_interaction_panel.clear_request()


func _render_telemetry() -> void:
	var gen_num: int = int(_view_state.get("gen", 0))
	var round_num: int = int(_view_state.get("round", 1))
	var phase_step: String = str(_view_state.get("phase_step", ""))
	var lead_id: String = str(_view_state.get("lead_investigator_id", ""))
	var chaos_var: Variant = _view_state.get("chaos_bag", {})
	var chaos: Dictionary = chaos_var as Dictionary if chaos_var is Dictionary else {}
	var bag_count: int = int(chaos.get("pool_count", 0))
	var revealed_var: Variant = chaos.get("revealed_tokens", [])
	var revealed: PackedStringArray = _to_packed_strings(revealed_var)
	var rev_str: String = "无" if revealed.is_empty() else ", ".join(revealed)
	var phase_zh: String = _phase_label(phase_step)
	_meta_strip_label.text = "第 %d 回合 · %s · 队长：%s · 混乱袋：%d 枚（已揭示：%s）· Gen #%d" % [
		round_num,
		phase_zh,
		TabletopCatalog.entity_title(lead_id, _view_state),
		bag_count,
		rev_str,
		gen_num,
	]


func _render_story_and_skill_test() -> void:
	_clear_children(_story_box)
	_story_box.add_child(_section_label("当前密谋 / 场景"))

	var agenda_id: String = str(_view_state.get("current_agenda_id", ""))
	var act_id: String = str(_view_state.get("current_act_id", ""))
	var row: HBoxContainer = HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	_story_box.add_child(row)

	if agenda_id != "":
		var cards_d: Dictionary = _view_state.get("cards", {}) as Dictionary
		var ag_info: Dictionary = cards_d.get(agenda_id, {}) as Dictionary
		var ag_toks: Dictionary = ag_info.get("tokens", {}) as Dictionary
		var ag_doom: int = int(ag_toks.get("doom", 0))
		var ag_btn: Button = Button.new()
		ag_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		ag_btn.text = "密谋：%s（毁灭 %d）" % [TabletopCatalog.entity_title(agenda_id, _view_state), ag_doom]
		ag_btn.pressed.connect(_select_card.bind(agenda_id))
		row.add_child(ag_btn)
	if act_id != "":
		var act_btn: Button = Button.new()
		act_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		act_btn.text = "场景：%s" % TabletopCatalog.entity_title(act_id, _view_state)
		act_btn.pressed.connect(_select_card.bind(act_id))
		row.add_child(act_btn)

	var st_var: Variant = _view_state.get("active_skill_test", null)
	if st_var is Dictionary and not (st_var as Dictionary).is_empty():
		var st: Dictionary = st_var as Dictionary
		_skill_test_panel.visible = true
		var toks_var: Variant = st.get("revealed_tokens", [])
		var toks: PackedStringArray = _to_packed_strings(toks_var)
		var res_str: String = "进行中"
		if st.get("success", null) != null:
			res_str = "成功" if bool(st["success"]) else "失败（差 %d）" % int(st.get("fail_by", 0))
		_skill_test_label.text = "[b]技能检定（%s）[/b]\n调查员：%s · 技能：%s · 难度：%d\n基础 %d → 修正 %d（混乱 %d · 标记：%s）· 结果：%s" % [
			str(st.get("st_step", "")),
			TabletopCatalog.entity_title(str(st.get("investigator_id", "")), _view_state),
			str(st.get("skill", "")),
			int(st.get("difficulty", 0)),
			int(st.get("base_skill", 0)),
			int(st.get("modified_skill", 0)),
			int(st.get("chaos_modifier", 0)),
			", ".join(toks),
			res_str,
		]
	else:
		_skill_test_panel.visible = false


func _render_locations() -> void:
	_clear_children(_locations_box)
	var locs_var: Variant = _view_state.get("locations", [])
	var locs: Array = locs_var as Array if locs_var is Array else []
	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary

	var in_play_locs: Array[Dictionary] = []
	var aside_locs: Array[Dictionary] = []
	for item_var: Variant in locs:
		if not (item_var is Dictionary):
			continue
		var loc: Dictionary = item_var as Dictionary
		var loc_id: String = str(loc.get("card_id", ""))
		var card_info: Dictionary = cards_dict.get(loc_id, {}) as Dictionary
		var place: String = str(card_info.get("place", ""))
		if place == "play" or place == "play_area" or place == "locations" or place == "":
			in_play_locs.append(loc)
		elif place == "set_aside" or place == "collection":
			aside_locs.append(loc)

	if in_play_locs.is_empty():
		var empty_lbl: Label = Label.new()
		empty_lbl.text = "（暂无在场地点，请点击上方「② 剧本 Setup」部署书房）"
		empty_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		empty_lbl.modulate = Color(0.90, 0.72, 0.42)
		_locations_box.add_child(empty_lbl)
	else:
		for loc: Dictionary in in_play_locs:
			_add_location_card(loc, cards_dict, false)

	if not aside_locs.is_empty():
		var sep: HSeparator = HSeparator.new()
		_locations_box.add_child(sep)
		var aside_hdr: Label = Label.new()
		aside_hdr.text = "置于一旁 · 待展开地点（推进场景 1a 后入场）"
		aside_hdr.add_theme_font_size_override("font_size", 11)
		aside_hdr.modulate = Color(0.62, 0.65, 0.72)
		_locations_box.add_child(aside_hdr)
		for loc: Dictionary in aside_locs:
			_add_location_card(loc, cards_dict, true)


func _add_location_card(loc: Dictionary, cards_dict: Dictionary, is_aside: bool) -> void:
	var loc_id: String = str(loc.get("card_id", ""))
	var revealed: bool = bool(loc.get("revealed", false))
	var clues: int = int(loc.get("clues", 0))
	var doom: int = int(loc.get("doom", 0))
	var def_id: String = str(loc.get("definition_id", ""))
	var here_var: Variant = loc.get("card_ids_here", [])
	var here: Array = here_var as Array if here_var is Array else []
	var conns_var: Variant = loc.get("connections", [])
	var conns: Array = conns_var as Array if conns_var is Array else []

	var bg_col: Color = Color(0.08, 0.08, 0.10) if is_aside else (Color(0.14, 0.18, 0.23) if revealed else Color(0.11, 0.12, 0.17))
	var bd_col: Color = Color(0.26, 0.27, 0.32) if is_aside else (Color(0.45, 0.78, 0.56) if revealed else Color(0.55, 0.50, 0.72))
	var card_panel: PanelContainer = _make_panel(bg_col, bd_col)
	_locations_box.add_child(card_panel)

	var v: VBoxContainer = VBoxContainer.new()
	v.add_theme_constant_override("separation", 4)
	card_panel.add_child(v)

	var state_tag: String = "置于一旁" if is_aside else ("已揭示" if revealed else "未揭示")
	var top_row: HBoxContainer = HBoxContainer.new()
	top_row.add_theme_constant_override("separation", 6)
	v.add_child(top_row)

	var hdr_btn: Button = Button.new()
	hdr_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hdr_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	hdr_btn.text = "%s [%s]  线索:%d  毁灭:%d" % [
		TabletopCatalog.card_title(def_id, loc_id),
		state_tag,
		clues,
		doom,
	]
	if is_aside:
		hdr_btn.modulate = Color(0.72, 0.74, 0.78)
	hdr_btn.pressed.connect(_select_card.bind(loc_id))
	top_row.add_child(hdr_btn)

	# 若当前行动窗允许直接调查或移动到该地点，在地点卡右侧提供快捷按钮
	if not is_aside:
		var inv_entry_id: String = "basic:investigate:%s" % loc_id
		var inv_pi_id: String = _find_enabled_window_entry_interaction_id(inv_entry_id)
		if inv_pi_id != "":
			var inv_btn: Button = Button.new()
			inv_btn.text = "🔍 调查"
			inv_btn.modulate = Color(0.62, 0.86, 0.98)
			inv_btn.pressed.connect(func() -> void:
				_on_interaction_answer_submitted(
					inv_pi_id,
					{"kind": "player_window_choice", "entry_id": inv_entry_id}
				)
			)
			top_row.add_child(inv_btn)

		var move_entry_id: String = "basic:move:%s" % loc_id
		var pending_id: String = _find_enabled_window_entry_interaction_id(move_entry_id)
		if pending_id != "":
			var mv_btn: Button = Button.new()
			mv_btn.text = "→ 移动"
			mv_btn.modulate = Color(0.55, 0.94, 0.65)
			mv_btn.pressed.connect(func() -> void:
				_on_interaction_answer_submitted(
					pending_id,
					{"kind": "player_window_choice", "entry_id": move_entry_id}
				)
			)
			top_row.add_child(mv_btn)

	if not conns.is_empty():
		var conn_names: PackedStringArray = PackedStringArray()
		for c_id: Variant in conns:
			conn_names.append(TabletopCatalog.entity_title(str(c_id), _view_state))
		var c_lbl: Label = Label.new()
		c_lbl.add_theme_font_size_override("font_size", 11)
		c_lbl.modulate = Color(0.65, 0.72, 0.80)
		c_lbl.text = "连接：%s" % " / ".join(conn_names)
		v.add_child(c_lbl)

	if not here.is_empty():
		var occ_row: HFlowContainer = HFlowContainer.new()
		occ_row.add_theme_constant_override("h_separation", 4)
		v.add_child(occ_row)
		for occ_var: Variant in here:
			var occ_id: String = str(occ_var)
			var occ_info: Dictionary = cards_dict.get(occ_id, {}) as Dictionary
			var occ_type: String = str(occ_info.get("card_type", ""))
			var icon: String = "☠" if occ_type == "enemy" else "★"
			var pill: Button = Button.new()
			pill.text = "%s %s" % [icon, TabletopCatalog.entity_title(occ_id, _view_state)]
			pill.modulate = Color(0.98, 0.56, 0.52) if occ_type == "enemy" else Color(0.95, 0.88, 0.58)
			pill.pressed.connect(_select_card.bind(occ_id))
			occ_row.add_child(pill)


func _render_investigator_area() -> void:
	_clear_children(_play_box)
	_clear_children(_hand_box)
	_clear_children(_threat_box)

	var invs_var: Variant = _view_state.get("investigators", [])
	var invs: Array = invs_var as Array if invs_var is Array else []
	if invs.is_empty():
		_inv_header_label.text = "当前无在场调查员"
		return

	var inv: Dictionary = invs[0] as Dictionary
	var inv_id: String = str(inv.get("card_id", ""))
	var def_id: String = str(inv.get("definition_id", ""))
	var loc_id: String = str(inv.get("location_id", ""))
	_inv_header_label.text = "[b]%s[/b]（所在地点：%s）\n行动：[color=#f2d16b]%d[/color]  ·  资源：[color=#7ed999]%d[/color]  ·  线索：[color=#78c2f4]%d[/color]  ·  伤害：[color=#f2746b]%d[/color]  ·  恐惧：[color=#b98bf2]%d[/color]  ·  牌堆 %d / 弃牌 %d" % [
		TabletopCatalog.card_title(def_id, inv_id),
		TabletopCatalog.entity_title(loc_id, _view_state) if loc_id != "" else "待部署",
		int(inv.get("actions_remaining", 0)),
		int(inv.get("resources", 0)),
		int(inv.get("clues", 0)),
		int(inv.get("damage", 0)),
		int(inv.get("horror", 0)),
		int(inv.get("deck_count", 0)),
		int(inv.get("discard_count", 0)),
	]

	_populate_card_pills(_play_box, inv.get("play_card_ids", []) as Array, "（无支援）")
	_populate_card_pills(_hand_box, inv.get("hand_card_ids", []) as Array, "（无手牌）")

	# 威胁区：展示与调查员交战中的敌人 + 快捷攻击/躲避按钮
	var eng_var: Variant = _view_state.get("engagements", [])
	var engs: Array = eng_var as Array if eng_var is Array else []
	var threat_ids: Array = (inv.get("threat_card_ids", []) as Array).duplicate()
	var engaged_enemies: Array[String] = []
	for item_var: Variant in engs:
		if item_var is Dictionary:
			var rel: Dictionary = item_var as Dictionary
			if str(rel.get("investigator_id", "")) == inv_id:
				engaged_enemies.append(str(rel.get("enemy_id", "")))
	if engaged_enemies.is_empty() and threat_ids.is_empty():
		var lbl: Label = Label.new()
		lbl.text = "（无交战敌人或威胁卡）"
		lbl.modulate = Color(0.55, 0.58, 0.65)
		_threat_box.add_child(lbl)
	else:
		var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
		for eid: String in engaged_enemies:
			var info: Dictionary = cards_dict.get(eid, {}) as Dictionary
			var edef: String = str(info.get("definition_id", ""))
			var etoks: Dictionary = info.get("tokens", {}) as Dictionary
			var edmg: int = int(etoks.get("damage", 0))
			var exh: bool = bool(info.get("exhausted", false))
			var ebtn: Button = Button.new()
			ebtn.text = "☠ %s（伤害:%d%s）" % [TabletopCatalog.card_title(edef, eid), edmg, " · 横置" if exh else ""]
			ebtn.modulate = Color(0.98, 0.56, 0.52)
			ebtn.pressed.connect(_select_card.bind(eid))
			_threat_box.add_child(ebtn)

			var fight_eid: String = "basic:fight:%s" % eid
			var fight_pi: String = _find_enabled_window_entry_interaction_id(fight_eid)
			if fight_pi != "":
				var fbtn: Button = Button.new()
				fbtn.text = "⚔ 攻击"
				fbtn.modulate = Color(0.98, 0.72, 0.42)
				fbtn.pressed.connect(func() -> void:
					_on_interaction_answer_submitted(fight_pi, {"kind": "player_window_choice", "entry_id": fight_eid})
				)
				_threat_box.add_child(fbtn)
			var evade_eid: String = "basic:evade:%s" % eid
			var evade_pi: String = _find_enabled_window_entry_interaction_id(evade_eid)
			if evade_pi != "":
				var vbtn: Button = Button.new()
				vbtn.text = "💨 躲避"
				vbtn.modulate = Color(0.62, 0.88, 0.96)
				vbtn.pressed.connect(func() -> void:
					_on_interaction_answer_submitted(evade_pi, {"kind": "player_window_choice", "entry_id": evade_eid})
				)
				_threat_box.add_child(vbtn)
		if not threat_ids.is_empty():
			_populate_card_pills(_threat_box, threat_ids, "")


func _populate_card_pills(container: HFlowContainer, card_ids: Array, empty_text: String) -> void:
	if card_ids.is_empty():
		var lbl: Label = Label.new()
		lbl.text = empty_text
		lbl.modulate = Color(0.55, 0.58, 0.65)
		container.add_child(lbl)
		return
	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	for cid_var: Variant in card_ids:
		var cid: String = str(cid_var)
		var info: Dictionary = cards_dict.get(cid, {}) as Dictionary
		var def_id: String = str(info.get("definition_id", ""))
		var tokens: Dictionary = info.get("tokens", {}) as Dictionary
		var tok_parts: PackedStringArray = PackedStringArray()
		for k: Variant in tokens.keys():
			var amt: int = int(tokens[k])
			if amt > 0:
				tok_parts.append("%s:%d" % [TabletopCatalog.resource_label(str(k)), amt])
		var suffix: String = "" if tok_parts.is_empty() else " (%s)" % " ".join(tok_parts)
		var btn: Button = Button.new()
		btn.text = "%s%s" % [TabletopCatalog.card_title(def_id, cid), suffix]
		btn.pressed.connect(_select_card.bind(cid))
		container.add_child(btn)


func _render_card_inspector() -> void:
	var cards_dict: Dictionary = _view_state.get("cards", {}) as Dictionary
	if _selected_card_id == "" or not cards_dict.has(_selected_card_id):
		_inspector_title.text = "点击任意卡牌查看详情"
		_inspector_meta.text = ""
		_inspector_body.text = ""
		return
	var info: Dictionary = cards_dict[_selected_card_id] as Dictionary
	var def_id: String = str(info.get("definition_id", ""))
	var raw_type: String = str(info.get("card_type", ""))
	var place: String = str(info.get("place", ""))
	var face: String = str(info.get("face", "A"))
	var exhausted: bool = bool(info.get("exhausted", false))
	var tokens: Dictionary = info.get("tokens", {}) as Dictionary

	_inspector_title.text = TabletopCatalog.card_title(def_id, _selected_card_id)
	_inspector_meta.text = "类型：%s · 卡码：%s · 区域：%s · 面：%s%s" % [
		TabletopCatalog.card_type_label(def_id, raw_type),
		def_id,
		TabletopCatalog.zone_label(place),
		face,
		" · 已消耗" if exhausted else "",
	]

	var lines: PackedStringArray = PackedStringArray()
	var body_text: String = TabletopCatalog.card_text(def_id)
	if body_text != "":
		lines.append(body_text)
	if not tokens.is_empty():
		var tok_strs: PackedStringArray = PackedStringArray()
		for k: Variant in tokens.keys():
			tok_strs.append("%s ×%d" % [TabletopCatalog.resource_label(str(k)), int(tokens[k])])
		lines.append("\n[b]当前标记：[/b]" + " · ".join(tok_strs))
	_inspector_body.text = "\n".join(lines)


func _render_chronicle_and_audit() -> void:
	var log_lines: PackedStringArray = PackedStringArray()
	log_lines.append("[b]— 剧本记录 —[/b]")
	var clog_var: Variant = _view_state.get("chronicle_log", [])
	var clog: Array = clog_var as Array if clog_var is Array else []
	if clog.is_empty():
		log_lines.append("（暂无记录）")
	else:
		for entry_var: Variant in clog:
			if entry_var is Dictionary:
				var e: Dictionary = entry_var as Dictionary
				log_lines.append("• [R%d] %s" % [int(e.get("round", 0)), str(e.get("text", ""))])

	var rem_var: Variant = _view_state.get("remembered", {})
	var rem: Dictionary = rem_var as Dictionary if rem_var is Dictionary else {}
	if not rem.is_empty():
		log_lines.append("\n[b]— 战役记忆 (Remembered) —[/b]")
		for k: Variant in rem.keys():
			log_lines.append("• %s = [color=#f0d070]%s[/color]" % [str(k), str(rem[k])])
	_chronicle_text.text = "\n".join(log_lines)

	var audit_lines: PackedStringArray = PackedStringArray()
	var audits: Array = _client.fetch_interaction_log()
	if audits.is_empty():
		audit_lines.append("（尚无交互记录）")
	else:
		for item_var: Variant in audits:
			if item_var is Dictionary:
				var a: Dictionary = item_var as Dictionary
				var tag: String = "自动" if bool(a.get("auto_confirmed", false)) else ("超时默认" if bool(a.get("used_default", false)) else "玩家确认")
				audit_lines.append("• [%s] %s → %s" % [
					tag,
					TabletopCatalog.prompt_label(str(a.get("prompt", ""))),
					JSON.stringify(a.get("answer", {})),
				])
	_audit_text.text = "\n".join(audit_lines)


# =============================================================================
# Interaction Panel & Scenario Drive Callbacks
# =============================================================================

func _on_interaction_answer_submitted(interaction_id: String, answer_payload: Dictionary) -> void:
	var prev_prompt: String = ""
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if pend_var is Dictionary:
		prev_prompt = str((pend_var as Dictionary).get("prompt", ""))
	var is_end_turn_pass: bool = (
		prev_prompt == "investigation_action_window"
		and str(answer_payload.get("kind", "")) == "player_window_choice"
		and answer_payload.get("entry_id", null) == null
	)
	var res: Dictionary = _client.submit_interaction(interaction_id, answer_payload)
	if res.has("_error"):
		_interaction_panel.show_validation_error(str(res["_error"]))
		_set_status("提交被内核拒绝：%s" % str(res["_error"]), Color(0.95, 0.48, 0.42))
		return
	# 刚选完战役难度 -> 自动执行剧本 Setup（布置书房 + 5资源 + 抽5牌 + 起始调度 Mulligan）!
	if prev_prompt == "picked_difficulty" and not _client.has_pending_interaction():
		var setup_step: Dictionary = _client.run_opening_setup(_next_seed())
		if setup_step.has("_error"):
			_set_status("剧本开局布置失败：%s" % str(setup_step["_error"]), Color(0.95, 0.48, 0.42))
			_refresh_view()
			return
		_selected_card_id = "loc_study"
		_set_status("已组装 16 枚混乱袋、布置书房并发放 5 张起手牌 · 请决定是否调度", Color(0.58, 0.88, 0.66))
		_refresh_view()
		return
	_auto_continue_turn_loop(is_end_turn_pass, str(res.get("status", "ok")))


func _on_interaction_timeout_requested() -> void:
	var prev_prompt: String = ""
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if pend_var is Dictionary:
		prev_prompt = str((pend_var as Dictionary).get("prompt", ""))
	var is_end_turn_pass: bool = prev_prompt == "investigation_action_window"
	var res: Dictionary = _client.resolve_timeout(_next_seed())
	if res.has("_error"):
		_set_status("超时默认失败：%s" % str(res["_error"]), Color(0.95, 0.48, 0.42))
		return
	_auto_continue_turn_loop(is_end_turn_pass, "timeout_default")


func _auto_continue_turn_loop(end_turn_passed: bool, status_tag: String) -> void:
	# 若当前仍有嵌套挂起交互（如响应窗、分摊、分支选择），直接渲染等待玩家抉择
	if _client.has_pending_interaction():
		_set_status("等待后续交互 · 状态：%s" % status_tag)
		_refresh_view()
		return

	var vs_now: Dictionary = _client.fetch_view_state()
	var rem_var: Variant = vs_now.get("remembered", {})
	var rem: Dictionary = rem_var as Dictionary if rem_var is Dictionary else {}
	if rem.has("scenario_resolution"):
		_set_status("剧本已抵达结局：%s" % str(rem["scenario_resolution"]), Color(0.95, 0.84, 0.46))
		_refresh_view()
		return

	if end_turn_passed:
		var adv_res: Dictionary = _client.advance_round(_next_seed())
		if adv_res.has("_error"):
			_set_status("推进下一回合失败：%s" % str(adv_res["_error"]), Color(0.95, 0.48, 0.42))
			_refresh_view()
			return
		if _client.has_pending_interaction():
			_set_status("神话阶段触发密谋推进！请做出抉择", Color(0.95, 0.72, 0.42))
			_refresh_view()
			return
		var _pw_next: Dictionary = _client.open_action_window("inv_roland", _next_seed())
		_set_status("已完成补给与神话阶段，进入新回合行动窗", Color(0.58, 0.88, 0.66))
		_refresh_view()
		return

	# 任意行动 / 反应 / 分摊完成后自动续开行动窗，无需手动点击「打开行动窗」
	var invs: Array = vs_now.get("investigators", []) as Array
	var has_location: bool = not invs.is_empty() and str((invs[0] as Dictionary).get("location_id", "")) != ""
	if has_location:
		var _pw: Dictionary = _client.open_action_window("inv_roland", _next_seed())
		var left_acts: int = int((invs[0] as Dictionary).get("actions_remaining", 0))
		if left_acts > 0:
			_set_status("行动完成 · 剩余 %d 点行动，已自动续开行动窗" % left_acts, Color(0.58, 0.88, 0.66))
		else:
			_set_status("本回合行动点已用尽 · 可发动快速能力或点击「结束本回合」", Color(0.92, 0.80, 0.45))
	else:
		_set_status("已完成 · 状态：%s" % status_tag)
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
	_set_status("AutoChoiceMode 已切换为：%s" % mode)


func _on_drive_campaign_setup() -> void:
	_run_flow("seq.campaign", {"step": "campaign_setup", "campaign_id": "night_of_the_zealot"}, "", "inv_roland")


func _on_drive_scenario_setup() -> void:
	_run_flow("seq.setup", {"step": "scenario_setup", "scenario_id": "the_gathering"}, "", "inv_roland")


func _on_drive_action_window() -> void:
	var res: Dictionary = _client.open_action_window("inv_roland", _next_seed())
	if res.has("_error"):
		_set_status("打开行动窗失败：%s" % str(res["_error"]), Color(0.95, 0.48, 0.42))
		return
	_set_status("调查阶段行动窗已开启")
	_refresh_view()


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
		_set_status("执行 %s 失败：%s" % [flow_id, str(res["_error"])], Color(0.95, 0.48, 0.42))
		return
	_auto_continue_turn_loop(false, "%s→%s" % [flow_id, str(res.get("status", "ok"))])


func _select_card(card_id: String) -> void:
	_selected_card_id = card_id
	_render_card_inspector()


# =============================================================================
# Visual Helpers
# =============================================================================

func _make_panel(bg_color: Color, border_color: Color) -> PanelContainer:
	var p: PanelContainer = PanelContainer.new()
	var s: StyleBoxFlat = StyleBoxFlat.new()
	s.bg_color = bg_color
	s.border_color = border_color
	s.set_border_width_all(1)
	s.set_corner_radius_all(6)
	s.content_margin_left = 10
	s.content_margin_right = 10
	s.content_margin_top = 8
	s.content_margin_bottom = 8
	p.add_theme_stylebox_override("panel", s)
	return p


func _section_label(text: String) -> Label:
	var l: Label = Label.new()
	l.text = text
	l.add_theme_font_size_override("font_size", 13)
	l.modulate = Color(0.86, 0.78, 0.56)
	return l


func _add_drive_button(parent: Control, label_text: String, cb: Callable) -> void:
	var btn: Button = Button.new()
	btn.text = label_text
	btn.pressed.connect(cb)
	parent.add_child(btn)


func _clear_children(node: Node) -> void:
	for child: Node in node.get_children():
		node.remove_child(child)
		child.queue_free()


func _render_last_test_banner() -> void:
	var rem_var: Variant = _view_state.get("remembered", {})
	var rem: Dictionary = rem_var as Dictionary if rem_var is Dictionary else {}
	var txt: String = str(rem.get("last_skill_test", ""))
	if txt == "":
		_last_test_panel.visible = false
		return
	_last_test_panel.visible = true
	var is_ok: bool = txt.contains("成功")
	_last_test_label.text = ("✔ 上次检定：" if is_ok else "✘ 上次检定：") + txt
	_last_test_label.modulate = Color(0.58, 0.94, 0.68) if is_ok else Color(0.98, 0.56, 0.52)


func _find_enabled_window_entry_interaction_id(target_entry_id: String) -> String:
	var pend_var: Variant = _view_state.get("pending_interaction", null)
	if not (pend_var is Dictionary):
		return ""
	var pend: Dictionary = pend_var as Dictionary
	var payload_var: Variant = pend.get("payload", {})
	if not (payload_var is Dictionary):
		return ""
	var payload: Dictionary = payload_var as Dictionary
	if str(payload.get("kind", "")) != "player_window":
		return ""
	var entries_var: Variant = payload.get("entries", [])
	if not (entries_var is Array):
		return ""
	for item_var: Variant in entries_var as Array:
		if item_var is Dictionary:
			var e: Dictionary = item_var as Dictionary
			if str(e.get("entry_id", "")) == target_entry_id and bool(e.get("enabled", false)):
				return str(pend.get("interaction_id", ""))
	return ""


func _phase_label(raw: String) -> String:
	match raw:
		"SETUP":
			return "准备阶段（选择难度）"
		"SETUP_MULLIGAN":
			return "准备阶段（起手调度）"
		"INVESTIGATION", "":
			return "调查阶段"
		"ENEMY":
			return "敌军阶段"
		"UPKEEP":
			return "补给阶段"
		"MYTHOS":
			return "神话阶段"
		_:
			return raw


func _to_packed_strings(raw: Variant) -> PackedStringArray:
	var out: PackedStringArray = PackedStringArray()
	if raw is Array:
		for item: Variant in raw as Array:
			out.append(str(item))
	return out
