class_name InteractionPanel
extends PanelContainer

## 统一 5 类玩家交互小组件面板（对齐 docs/design/45-player-interaction-contract.md）：
## 1. pick_entities  2. pick_option  3. assign_amounts  4. player_window  5. response_window

signal answer_submitted(interaction_id: String, answer_payload: Dictionary)
signal timeout_requested()

var _title_label: Label
var _kind_badge: Label
var _subtitle_label: Label
var _error_label: Label
var _body_box: VBoxContainer
var _footer_box: HBoxContainer
var _deadline_bar: ProgressBar
var _timeout_btn: Button

var _current_request: Dictionary = {}
var _current_view: Dictionary = {}
var _deadline_total_sec: float = 0.0
var _deadline_left_sec: float = 0.0

# State for `pick_entities`
var _selected_entities: Array[String] = []
var _entity_buttons: Dictionary = {}
var _pick_confirm_btn: Button = null
var _pick_status_label: Label = null

# State for `assign_amounts`
var _assign_values: Dictionary = {}
var _assign_value_labels: Dictionary = {}
var _assign_confirm_btn: Button = null
var _assign_status_label: Label = null


func _ready() -> void:
	_build_shell()
	clear_request()


func _process(delta: float) -> void:
	if _deadline_total_sec <= 0.0 or _current_request.is_empty():
		return
	_deadline_left_sec = maxf(0.0, _deadline_left_sec - delta)
	_deadline_bar.value = (_deadline_left_sec / _deadline_total_sec) * 100.0
	if _deadline_left_sec <= 0.0:
		_deadline_total_sec = 0.0
		timeout_requested.emit()


func _build_shell() -> void:
	custom_minimum_size = Vector2(0, 310)
	var style: StyleBoxFlat = StyleBoxFlat.new()
	style.bg_color = Color(0.11, 0.12, 0.16)
	style.border_color = Color(0.76, 0.62, 0.34)
	style.set_border_width_all(2)
	style.set_corner_radius_all(8)
	style.content_margin_left = 12
	style.content_margin_right = 12
	style.content_margin_top = 10
	style.content_margin_bottom = 10
	add_theme_stylebox_override("panel", style)

	var root_v: VBoxContainer = VBoxContainer.new()
	root_v.add_theme_constant_override("separation", 8)
	add_child(root_v)

	var hdr: HBoxContainer = HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 8)
	root_v.add_child(hdr)

	_kind_badge = Label.new()
	_kind_badge.add_theme_font_size_override("font_size", 12)
	_kind_badge.modulate = Color(0.95, 0.80, 0.42)
	hdr.add_child(_kind_badge)

	_title_label = Label.new()
	_title_label.add_theme_font_size_override("font_size", 17)
	_title_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_title_label.modulate = Color(0.96, 0.94, 0.88)
	hdr.add_child(_title_label)

	_timeout_btn = Button.new()
	_timeout_btn.text = "默认 / 超时"
	_timeout_btn.pressed.connect(func() -> void: timeout_requested.emit())
	hdr.add_child(_timeout_btn)

	_subtitle_label = Label.new()
	_subtitle_label.add_theme_font_size_override("font_size", 12)
	_subtitle_label.modulate = Color(0.70, 0.74, 0.80)
	_subtitle_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	root_v.add_child(_subtitle_label)

	_deadline_bar = ProgressBar.new()
	_deadline_bar.custom_minimum_size = Vector2(0, 6)
	_deadline_bar.show_percentage = false
	_deadline_bar.visible = false
	root_v.add_child(_deadline_bar)

	_error_label = Label.new()
	_error_label.add_theme_font_size_override("font_size", 12)
	_error_label.modulate = Color(0.96, 0.42, 0.38)
	_error_label.visible = false
	_error_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	root_v.add_child(_error_label)

	var scroll: ScrollContainer = ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.custom_minimum_size = Vector2(0, 200)
	root_v.add_child(scroll)

	_body_box = VBoxContainer.new()
	_body_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_body_box.add_theme_constant_override("separation", 6)
	scroll.add_child(_body_box)

	_footer_box = HBoxContainer.new()
	_footer_box.add_theme_constant_override("separation", 8)
	root_v.add_child(_footer_box)


func clear_request() -> void:
	_current_request = {}
	_deadline_total_sec = 0.0
	_deadline_left_sec = 0.0
	_deadline_bar.visible = false
	_error_label.visible = false
	_timeout_btn.visible = false
	_clear_children(_body_box)
	_clear_children(_footer_box)
	_kind_badge.text = "[空闲]"
	_title_label.text = "当前无待决玩家交互"
	_subtitle_label.text = "请点击上方阶段推进按钮或「打开行动窗」，由 RulesBridge 驱动下一步交互。"


func show_validation_error(err_msg: String) -> void:
	_error_label.text = "校验未通过（挂起状态已保留，请重新确认）：%s" % err_msg
	_error_label.visible = true


func render_request(request: Dictionary, view_state: Dictionary) -> void:
	_current_request = request.duplicate(true)
	_current_view = view_state
	_error_label.visible = false
	_clear_children(_body_box)
	_clear_children(_footer_box)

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
	var decider_id: String = str(request.get("decider_id", ""))
	var decider_name: String = TabletopCatalog.entity_title(decider_id, view_state)

	_title_label.text = TabletopCatalog.prompt_label(prompt)
	_subtitle_label.text = "决策者：%s  ·  交互 ID：%s" % [decider_name, str(request.get("interaction_id", ""))]
	_timeout_btn.visible = true

	var deadline_var: Variant = request.get("deadline_ms", null)
	if deadline_var != null and int(deadline_var) > 0:
		_deadline_total_sec = float(int(deadline_var)) / 1000.0
		_deadline_left_sec = _deadline_total_sec
		_deadline_bar.value = 100.0
		_deadline_bar.visible = true
	else:
		_deadline_total_sec = 0.0
		_deadline_bar.visible = false

	match kind:
		"pick_entities":
			_kind_badge.text = "[实体选择]"
			_render_pick_entities(payload)
		"pick_option":
			_kind_badge.text = "[分支选项]"
			_render_pick_option(payload)
		"assign_amounts":
			_kind_badge.text = "[数值分摊]"
			_render_assign_amounts(payload)
		"player_window":
			_kind_badge.text = "[玩家窗口]"
			_render_window(payload, false)
		"response_window":
			_kind_badge.text = "[响应窗口]"
			_render_window(payload, true)
		_:
			_kind_badge.text = "[未知]"
			var lbl: Label = Label.new()
			lbl.text = "未知交互类型：%s" % kind
			_body_box.add_child(lbl)


# =============================================================================
# Widget 1: pick_entities
# =============================================================================

func _render_pick_entities(payload: Dictionary) -> void:
	_selected_entities.clear()
	_entity_buttons.clear()
	var cands_var: Variant = payload.get("candidates", [])
	var cands: Array = cands_var as Array if cands_var is Array else []
	var optional: bool = bool(payload.get("optional", false))
	var ordered: bool = bool(payload.get("ordered", false))
	var bounds: Vector2i = _quantity_bounds(payload.get("quantity", {}), cands.size())
	var min_n: int = bounds.x
	var max_n: int = bounds.y

	_pick_status_label = Label.new()
	_pick_status_label.add_theme_font_size_override("font_size", 12)
	_body_box.add_child(_pick_status_label)

	var grid: HFlowContainer = HFlowContainer.new()
	grid.add_theme_constant_override("h_separation", 6)
	grid.add_theme_constant_override("v_separation", 6)
	_body_box.add_child(grid)

	for item_var: Variant in cands:
		if not (item_var is Dictionary):
			continue
		var item: Dictionary = item_var as Dictionary
		var eid: String = str(item.get("entity_id", ""))
		var def_id: String = str(item.get("definition_id", ""))
		var zone: String = str(item.get("zone", ""))
		var title: String = TabletopCatalog.card_title(def_id, eid)
		var btn: Button = Button.new()
		btn.toggle_mode = true
		btn.text = "%s [%s]" % [title, TabletopCatalog.zone_label(zone)]
		btn.pressed.connect(_on_entity_toggled.bind(eid, btn, min_n, max_n, optional, ordered))
		grid.add_child(btn)
		_entity_buttons[eid] = btn

	_pick_confirm_btn = Button.new()
	_pick_confirm_btn.text = "确认选择"
	_pick_confirm_btn.pressed.connect(func() -> void:
		var ids: Array[String] = _selected_entities.duplicate()
		_emit_answer({"kind": "picked_entities", "entity_ids": ids})
	)
	_footer_box.add_child(_pick_confirm_btn)

	if optional or min_n == 0:
		var skip_btn: Button = Button.new()
		var prompt_str: String = str(_current_request.get("prompt", ""))
		if prompt_str == "commit_cards":
			skip_btn.text = "不投入 · 抽取混乱标记"
		elif prompt_str == "mulligan_cards":
			skip_btn.text = "保留全部起手牌 · 开始第 1 回合"
		else:
			skip_btn.text = "跳过（不选）"
		skip_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "picked_entities", "entity_ids": []})
		)
		_footer_box.add_child(skip_btn)

	_update_pick_entities_status(min_n, max_n, optional, ordered)


func _on_entity_toggled(
	eid: String,
	btn: Button,
	min_n: int,
	max_n: int,
	optional: bool,
	ordered: bool
) -> void:
	if btn.button_pressed:
		if not _selected_entities.has(eid):
			_selected_entities.append(eid)
	else:
		_selected_entities.erase(eid)
	_update_pick_entities_status(min_n, max_n, optional, ordered)


func _update_pick_entities_status(min_n: int, max_n: int, optional: bool, ordered: bool) -> void:
	var count: int = _selected_entities.size()
	var order_tag: String = "（顺序敏感）" if ordered else ""
	var max_text: String = "不限" if max_n < 0 else str(max_n)
	var opt_tag: String = "（可选）" if optional else ""
	_pick_status_label.text = "已选 %d 项 · 要求：%d ~ %s%s%s" % [count, min_n, max_text, opt_tag, order_tag]
	var valid: bool = (count == 0 and (optional or min_n == 0)) or (count >= min_n and (max_n < 0 or count <= max_n))
	_pick_status_label.modulate = Color(0.58, 0.90, 0.64) if valid else Color(0.95, 0.78, 0.42)
	if _pick_confirm_btn != null:
		_pick_confirm_btn.disabled = not valid


# =============================================================================
# Widget 2: pick_option
# =============================================================================

func _render_pick_option(payload: Dictionary) -> void:
	var opts_var: Variant = payload.get("options", [])
	var opts: Array = opts_var as Array if opts_var is Array else []
	var optional: bool = bool(payload.get("optional", false))
	var default_id: String = str(payload.get("default_option_id", ""))

	for item_var: Variant in opts:
		if not (item_var is Dictionary):
			continue
		var item: Dictionary = item_var as Dictionary
		var oid: String = str(item.get("option_id", ""))
		var enabled: bool = bool(item.get("enabled", true))
		var raw_label: String = str(item.get("label", oid))
		var display: String = TabletopCatalog.option_label(oid, raw_label)
		if oid == default_id and oid != "":
			display += "  ★ 默认"
		var btn: Button = Button.new()
		btn.text = display
		btn.disabled = not enabled
		btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "picked_option", "option_id": oid})
		)
		_body_box.add_child(btn)

	if optional:
		var skip_btn: Button = Button.new()
		skip_btn.text = "跳过（不选择）"
		skip_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "picked_option", "option_id": null})
		)
		_footer_box.add_child(skip_btn)


# =============================================================================
# Widget 3: assign_amounts
# =============================================================================

func _render_assign_amounts(payload: Dictionary) -> void:
	_assign_values.clear()
	_assign_value_labels.clear()
	var res_kind: String = str(payload.get("resource_kind", ""))
	var targets_var: Variant = payload.get("targets", [])
	var targets: Array = targets_var as Array if targets_var is Array else []
	var optional: bool = bool(payload.get("optional", false))
	var bounds: Vector2i = _quantity_bounds(payload.get("quantity", {}), 999)
	var min_total: int = bounds.x
	var max_total: int = bounds.y

	_assign_status_label = Label.new()
	_assign_status_label.add_theme_font_size_override("font_size", 13)
	_body_box.add_child(_assign_status_label)

	for item_var: Variant in targets:
		if not (item_var is Dictionary):
			continue
		var t: Dictionary = item_var as Dictionary
		var tid: String = str(t.get("target_id", ""))
		var min_amt: int = int(t.get("min_amount", 0))
		var max_var: Variant = t.get("max_amount", null)
		var max_amt: int = -1 if max_var == null else int(max_var)
		_assign_values[tid] = min_amt

		var row: HBoxContainer = HBoxContainer.new()
		row.add_theme_constant_override("separation", 8)
		_body_box.add_child(row)

		var name_lbl: Label = Label.new()
		var cap_text: String = "无上限" if max_amt < 0 else "上限 %d" % max_amt
		name_lbl.text = "%s（%s）" % [TabletopCatalog.entity_title(tid, _current_view), cap_text]
		name_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(name_lbl)

		var dec_btn: Button = Button.new()
		dec_btn.text = " - "
		dec_btn.pressed.connect(_adjust_assign.bind(tid, -1, min_amt, max_amt, res_kind, min_total, max_total, optional))
		row.add_child(dec_btn)

		var val_lbl: Label = Label.new()
		val_lbl.custom_minimum_size = Vector2(36, 0)
		val_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		val_lbl.text = str(min_amt)
		row.add_child(val_lbl)
		_assign_value_labels[tid] = val_lbl

		var inc_btn: Button = Button.new()
		inc_btn.text = " + "
		inc_btn.pressed.connect(_adjust_assign.bind(tid, 1, min_amt, max_amt, res_kind, min_total, max_total, optional))
		row.add_child(inc_btn)

	_assign_confirm_btn = Button.new()
	_assign_confirm_btn.text = "确认分配"
	_assign_confirm_btn.pressed.connect(func() -> void:
		var out: Dictionary = {}
		for k: Variant in _assign_values.keys():
			var amt: int = int(_assign_values[k])
			if amt > 0:
				out[str(k)] = amt
		_emit_answer({"kind": "assigned_amounts", "allocations": out})
	)
	_footer_box.add_child(_assign_confirm_btn)

	var greedy_btn: Button = Button.new()
	greedy_btn.text = "一键填满默认"
	greedy_btn.pressed.connect(func() -> void:
		_fill_assign_greedy(targets, min_total)
		_update_assign_status(res_kind, min_total, max_total, optional)
	)
	_footer_box.add_child(greedy_btn)

	if optional or min_total == 0:
		var skip_btn: Button = Button.new()
		skip_btn.text = "跳过（分配 0）"
		skip_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": "assigned_amounts", "allocations": {}})
		)
		_footer_box.add_child(skip_btn)

	_update_assign_status(res_kind, min_total, max_total, optional)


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
	_assign_status_label.text = "分摊类型：%s  ·  已分配 %d / 目标 %s" % [kind_zh, total, target_str]
	var valid: bool = (total == 0 and (optional or min_total == 0)) or (total >= min_total and (max_total < 0 or total <= max_total))
	_assign_status_label.modulate = Color(0.58, 0.90, 0.64) if valid else Color(0.95, 0.78, 0.42)
	if _assign_confirm_btn != null:
		_assign_confirm_btn.disabled = not valid


# =============================================================================
# Widgets 4 & 5: player_window / response_window
# =============================================================================

func _render_window(payload: Dictionary, is_response: bool) -> void:
	var entries_var: Variant = payload.get("entries", [])
	var entries: Array = entries_var as Array if entries_var is Array else []
	var can_pass: bool = bool(payload.get("can_pass", true))
	var ans_kind: String = "response_window_choice" if is_response else "player_window_choice"

	if is_response:
		var t_lbl: Label = Label.new()
		t_lbl.text = "时点：%s" % TabletopCatalog.timing_label(str(payload.get("timing_label", "")))
		t_lbl.modulate = Color(0.94, 0.80, 0.46)
		_body_box.add_child(t_lbl)

	var list_host: Control = _body_box
	if not is_response:
		var grid: GridContainer = GridContainer.new()
		grid.columns = 2
		grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		grid.add_theme_constant_override("h_separation", 8)
		grid.add_theme_constant_override("v_separation", 6)
		_body_box.add_child(grid)
		list_host = grid

	for item_var: Variant in entries:
		if not (item_var is Dictionary):
			continue
		var entry: Dictionary = item_var as Dictionary
		var eid: String = str(entry.get("entry_id", ""))
		var card_id: String = str(entry.get("card_id", ""))
		var ab_id: String = str(entry.get("ability_id", ""))
		var kind_str: String = str(entry.get("kind", ""))
		var act_cost: int = int(entry.get("action_cost", 0))
		var res_cost: int = int(entry.get("resource_cost", 0))
		var enabled: bool = bool(entry.get("enabled", true))
		var disabled_reason: String = str(entry.get("disabled_reason", ""))

		var title: String = TabletopCatalog.ability_label(ab_id, card_id, _current_view, str(entry.get("label", eid)))
		var cost_parts: PackedStringArray = PackedStringArray()
		if act_cost > 0:
			cost_parts.append("%d行动" % act_cost)
		if res_cost > 0:
			cost_parts.append("%d资源" % res_cost)
		var cost_suffix: String = "" if cost_parts.is_empty() else " （%s）" % " · ".join(cost_parts)
		var reason_suffix: String = "" if enabled or disabled_reason == "" else "  [%s]" % TabletopCatalog.disabled_reason_label(disabled_reason)

		var btn: Button = Button.new()
		btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		btn.text = "[%s] %s%s%s" % [TabletopCatalog.entry_kind_label(kind_str), title, cost_suffix, reason_suffix]
		btn.disabled = not enabled
		btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		btn.pressed.connect(func() -> void:
			_emit_answer({"kind": ans_kind, "entry_id": eid})
		)
		list_host.add_child(btn)

	if can_pass:
		var pass_btn: Button = Button.new()
		var win_kind: String = str(payload.get("window_kind", ""))
		if is_response:
			pass_btn.text = "放弃响应（Pass）"
		elif win_kind == "investigation_action":
			pass_btn.text = "结束本回合 → 补给并进入下一回合"
		else:
			pass_btn.text = "结束当前窗口（Pass）"
		pass_btn.pressed.connect(func() -> void:
			_emit_answer({"kind": ans_kind, "entry_id": null})
		)
		_footer_box.add_child(pass_btn)


# =============================================================================
# Helpers
# =============================================================================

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


func _clear_children(node: Node) -> void:
	for child: Node in node.get_children():
		node.remove_child(child)
		child.queue_free()
