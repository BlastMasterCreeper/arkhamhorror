class_name HandFan
extends Control

## 杀戮尖塔 / 炉石传说风格扇形弧线手牌区：
## 真实 ArkhamDB 英文牌面 + 平滑悬浮抬升/回正/放大动画 + 向上拖动至牌桌打出 + 投入/调度勾选模式。

signal card_clicked(card_id: String, definition_id: String)
signal card_drag_started(card_id: String, definition_id: String, screen_pos: Vector2)
signal card_hovered(card_id: String, definition_id: String, back_face: bool, global_rect: Rect2)
signal card_unhovered(card_id: String)
signal card_right_clicked(card_id: String, definition_id: String)
signal card_right_clicked_at(card_id: String, definition_id: String, back_face: bool, screen_pos: Vector2)

var _art_cache: CardArtCache = null
var _cards: Array[CardWidget] = []
var _base_positions: Array[Vector2] = []
var _base_rotations: Array[float] = []
var _hovered_idx: int = -1
var _empty_lbl: Label


func _ready() -> void:
	clip_contents = false
	_empty_lbl = Label.new()
	_empty_lbl.set_anchors_preset(Control.PRESET_CENTER)
	_empty_lbl.text = "（手牌为空）"
	_empty_lbl.add_theme_font_size_override("font_size", 13)
	_empty_lbl.modulate = Color(0.54, 0.58, 0.66)
	_empty_lbl.visible = false
	add_child(_empty_lbl)
	resized.connect(_relayout_existing)


func bind_art_cache(cache: CardArtCache) -> void:
	_art_cache = cache


func get_card_widgets() -> Dictionary:
	var out: Dictionary = {}
	for cw: CardWidget in _cards:
		if is_instance_valid(cw) and cw.card_id != "":
			out[cw.card_id] = cw
	return out


func set_card_dragging(target_card_id: String, dragging: bool) -> void:
	for cw: CardWidget in _cards:
		if is_instance_valid(cw) and cw.card_id == target_card_id:
			cw.modulate.a = 0.28 if dragging else 1.0
	if dragging:
		_set_hovered_index(-1)


## items: Array[Dictionary] with keys:
##   card_id, definition_id, playable (bool), selectable (bool), selected (bool), badge_text (String), badge_color (Color)
func render_hand(items: Array[Dictionary]) -> void:
	for cw: CardWidget in _cards:
		if is_instance_valid(cw):
			remove_child(cw)
			cw.queue_free()
	_cards.clear()
	_base_positions.clear()
	_base_rotations.clear()
	_hovered_idx = -1

	_empty_lbl.visible = items.is_empty()
	if items.is_empty():
		return

	var card_size: Vector2 = Vector2(100, 140)
	for i: int in range(items.size()):
		var item: Dictionary = items[i]
		var cid: String = str(item.get("card_id", ""))
		var def_id: String = str(item.get("definition_id", ""))
		var playable: bool = bool(item.get("playable", false))
		var selectable: bool = bool(item.get("selectable", false))
		var selected: bool = bool(item.get("selected", false))
		var badge_txt: String = str(item.get("badge_text", ""))
		var badge_col: Color = item.get("badge_color", Color(0.18, 0.46, 0.62, 0.95)) as Color

		var cw: CardWidget = CardWidget.new()
		cw.hover_lift_px = 0.0
		cw.hover_scale = 1.0
		cw.drag_enabled = playable
		add_child(cw)
		cw.setup(cid, def_id, _art_cache, card_size, false, true)

		if selected:
			cw.set_visual_flags(true, Color(0.98, 0.84, 0.30), true, false)
		elif selectable:
			cw.set_visual_flags(true, Color(0.95, 0.72, 0.28), false, false)
		elif playable:
			cw.set_visual_flags(true, Color(0.32, 0.86, 0.94), false, false)
		else:
			cw.set_visual_flags(false, Color.WHITE, false, false)

		var card_type: String = str(item.get("card_type", ""))
		var tl_txt: String = TabletopCatalog.card_hand_corner_badge(def_id, card_type)
		cw.set_corner_badges(
			tl_txt,
			Color(0.14, 0.22, 0.34, 0.92),
			badge_txt,
			badge_col
		)

		var idx: int = i
		cw.card_clicked.connect(func(c: String, d: String) -> void: card_clicked.emit(c, d))
		cw.card_drag_started.connect(func(c: String, d: String, sp: Vector2) -> void:
			card_drag_started.emit(c, d, sp)
		)
		cw.card_right_clicked.connect(func(c: String, d: String) -> void: card_right_clicked.emit(c, d))
		cw.card_right_clicked_at.connect(func(c: String, d: String, bf: bool, pos: Vector2) -> void:
			card_right_clicked_at.emit(c, d, bf, pos)
		)
		cw.card_hovered.connect(func(c: String, d: String, bf: bool, rect: Rect2) -> void:
			_set_hovered_index(idx)
			card_hovered.emit(c, d, bf, rect)
		)
		cw.card_unhovered.connect(func(c: String) -> void:
			if _hovered_idx == idx:
				_set_hovered_index(-1)
			card_unhovered.emit(c)
		)
		_cards.append(cw)

	_relayout_existing()


func _relayout_existing() -> void:
	var n: int = _cards.size()
	if n == 0:
		return
	_base_positions.clear()
	_base_rotations.clear()

	var card_w: float = 100.0
	var card_h: float = 140.0
	var avail_w: float = maxf(size.x - 28.0, 320.0)
	var step: float = 112.0
	if n > 1:
		step = minf(112.0, (avail_w - card_w) / float(n - 1))
	var total_w: float = card_w + step * float(maxi(0, n - 1))
	var start_x: float = (size.x - total_w) * 0.5
	var base_y: float = maxf(16.0, size.y - card_h - 14.0)
	var mid: float = float(n - 1) * 0.5

	for i: int in range(n):
		var norm: float = 0.0 if n == 1 else (float(i) - mid) / maxf(1.0, mid)
		var arc_y: float = absf(norm) * absf(norm) * 4.0
		var rot_deg: float = norm * minf(3.8, float(n) * 0.75)
		var pos: Vector2 = Vector2(start_x + float(i) * step, base_y + arc_y)
		_base_positions.append(pos)
		_base_rotations.append(rot_deg)

		var cw: CardWidget = _cards[i]
		cw.position = pos
		cw.rotation_degrees = rot_deg
		cw.scale = Vector2.ONE
		cw.z_index = 2 + i


func _set_hovered_index(target_idx: int) -> void:
	_hovered_idx = target_idx
	var n: int = _cards.size()
	for i: int in range(n):
		var cw: CardWidget = _cards[i]
		if not is_instance_valid(cw) or i >= _base_positions.size():
			continue
		var bp: Vector2 = _base_positions[i]
		var br: float = _base_rotations[i]
		var tw: Tween = create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
		if i == _hovered_idx:
			cw.z_index = 60
			tw.tween_property(cw, "position", Vector2(bp.x, bp.y - 18.0), 0.12)
			tw.tween_property(cw, "rotation_degrees", 0.0, 0.12)
			tw.tween_property(cw, "scale", Vector2(1.12, 1.12), 0.12)
		else:
			cw.z_index = 2 + i
			var nudge_x: float = 0.0
			if _hovered_idx >= 0:
				nudge_x = -12.0 if i < _hovered_idx else 12.0
			tw.tween_property(cw, "position", Vector2(bp.x + nudge_x, bp.y), 0.12)
			tw.tween_property(cw, "rotation_degrees", br, 0.12)
			tw.tween_property(cw, "scale", Vector2.ONE, 0.12)
