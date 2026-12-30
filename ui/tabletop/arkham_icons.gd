class_name ArkhamIcons
extends RefCounted

## 统一管理自定义阿卡姆恐怖符号字体 `arkham_icon3.ttf`（arkham-icons3）的字形映射与渲染工具。
## 全部码位均经字形实图与 TTF `post` 表双重核验，零猜测。

const FONT_PATH: String = "res://assets/fonts/arkham_icon3.ttf"
const CRISP_FONT_PATH: String = "res://__card_fonts/arkham_icon3_crisp.tres"

## 符号名 -> `arkham_icon3.ttf` 对应字符
const GLYPHS: Dictionary = {
	# 行动与触发时点
	"action": "1",
	"free": "2",
	"fast": "2",
	"reaction": "l",
	# 技能属性
	"willpower": "3",
	"intellect": "4",
	"combat": "5",
	"agility": "c",
	"wild": "a",
	# 阵营职业
	"guardian": "b",
	"seeker": "g",
	"rogue": "i",
	"mystic": "e",
	"survivor": "h",
	# 混乱标记
	"skull": "L",
	"cultist": "M",
	"tablet": "N",
	"elder_thing": "O",
	"elder_sign": "P",
	"auto_fail": "Q",
	"autofail": "Q",
	"eldersign": "P",
	"bless": "0",
	"curse": "Y",
	"frost": ".",
	# 生命 / 神智 / 伤害 / 恐惧
	"health": "E",
	"damage": "E",
	"sanity": "F",
	"horror": "F",
	# 装备槽位
	"slot_hand": "A",
	"slot_hand_x2": "B",
	"slot_body": "C",
	"slot_ally": "D",
	"slot_tarot": "G",
	"slot_accessory": "I",
	"slot_arcane": "J",
	"slot_arcane_x2": "d",
	# 杂项规则符号
	"per_investigator": "R",
	"unique": "w",
	"bullet": "X",
	"dash": "x",
	"tome": "t",
	"day": "u",
	"night": "y",
	"mythos": "q",
	"compass": "p",
}

## 默认符号配色（用于 RichTextLabel 内联着色）
const DEFAULT_COLORS: Dictionary = {
	"action": "#f4d16c",
	"free": "#f6c94c",
	"fast": "#f6c94c",
	"reaction": "#f0c858",
	"willpower": "#42a6e2",
	"intellect": "#c86cd4",
	"combat": "#e25a44",
	"agility": "#3ec484",
	"wild": "#ebb848",
	"guardian": "#5aa0e8",
	"seeker": "#f2b84b",
	"rogue": "#58c878",
	"mystic": "#b87cf0",
	"survivor": "#e8645a",
	"skull": "#e0a8b8",
	"cultist": "#7ee0a4",
	"tablet": "#a6b2f0",
	"elder_thing": "#cb98f0",
	"elder_sign": "#6ee6f8",
	"auto_fail": "#ff6a62",
	"bless": "#f8e084",
	"curse": "#c484e8",
	"frost": "#9ad8ff",
	"health": "#f27874",
	"damage": "#f27874",
	"sanity": "#9896f6",
	"horror": "#9896f6",
	"per_investigator": "#e8d6a8",
	"unique": "#f4d474",
	"mythos": "#e87e88",
	"compass": "#7ae6f4",
	"bullet": "#f4d16c",
	"tome": "#e8cfa0",
}

static var _cached_font: Font = null


static func icon_font() -> Font:
	if _cached_font != null:
		return _cached_font
	var ff: FontFile = FontFile.new()
	var bytes: PackedByteArray = PackedByteArray()
	if FileAccess.file_exists(FONT_PATH):
		bytes = FileAccess.get_file_as_bytes(FONT_PATH)
	if not bytes.is_empty():
		ff.data = bytes
	elif ff.load_dynamic_font(FONT_PATH) != OK and ResourceLoader.exists(FONT_PATH):
		var res: Resource = ResourceLoader.load(FONT_PATH)
		if res is Font:
			_cached_font = res as Font
			return _cached_font
	ff.antialiasing = TextServer.FONT_ANTIALIASING_GRAY
	ff.hinting = TextServer.HINTING_NONE
	ff.subpixel_positioning = TextServer.SUBPIXEL_POSITIONING_AUTO
	ff.generate_mipmaps = false
	ff.disable_embedded_bitmaps = true
	ff.multichannel_signed_distance_field = false
	ff.oversampling = 0.0
	ff.take_over_path(CRISP_FONT_PATH)
	_cached_font = ff
	return _cached_font


static func icon_font_path() -> String:
	var f: Font = icon_font()
	return CRISP_FONT_PATH if f is FontFile else FONT_PATH


static func glyph(icon_name: String) -> String:
	return str(GLYPHS.get(icon_name, ""))


static func has_icon(icon_name: String) -> bool:
	return GLYPHS.has(icon_name)


static func color_for(icon_name: String, fallback: Color = Color.WHITE) -> Color:
	var hex: String = str(DEFAULT_COLORS.get(icon_name, ""))
	if hex != "":
		return Color.from_string(hex, fallback)
	return fallback


## 创建单独渲染阿卡姆矢量符号的 Label 节点（支持任意像素字号与颜色）。
static func make_icon_label(icon_name: String, font_size: int = 16, col: Color = Color.WHITE) -> Label:
	var lbl: Label = Label.new()
	lbl.text = glyph(icon_name)
	var f: Font = icon_font()
	if f != null:
		lbl.add_theme_font_override("font", f)
	lbl.add_theme_font_size_override("font_size", font_size)
	lbl.add_theme_color_override("font_color", col)
	lbl.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return lbl


## 生成用于 RichTextLabel 的内联 BBCode 图标片段。
static func bb(icon_name: String, font_size: int = 0, color_hex: String = "") -> String:
	var g: String = glyph(icon_name)
	if g == "":
		return ""
	var col: String = color_hex if color_hex != "" else str(DEFAULT_COLORS.get(icon_name, ""))
	var inner: String = "[font=%s]%s[/font]" % [icon_font_path(), g]
	if font_size > 0:
		inner = "[font_size=%d]%s[/font_size]" % [font_size, inner]
	if col != "":
		inner = "[color=%s]%s[/color]" % [col, inner]
	return inner


## 将文本中的 `[action]` / `[willpower]` / `[skull]` / `[elder_sign]` 等 ArkhamDB 标记替换为内联矢量图标 BBCode。
static func format_bbcode(raw: String, icon_size: int = 0) -> String:
	var s: String = raw
	var tags: PackedStringArray = PackedStringArray([
		"action", "free", "fast", "reaction",
		"willpower", "intellect", "combat", "agility", "wild",
		"guardian", "seeker", "rogue", "mystic", "survivor",
		"skull", "cultist", "tablet", "elder_thing", "elder_sign", "auto_fail",
		"bless", "curse", "frost",
		"health", "damage", "sanity", "horror",
		"per_investigator", "unique", "bullet", "mythos", "compass", "tome",
		"day", "night",
		"slot_hand", "slot_hand_x2", "slot_body", "slot_ally",
		"slot_tarot", "slot_accessory", "slot_arcane", "slot_arcane_x2",
	])
	for tag: String in tags:
		var token: String = "[%s]" % tag
		if s.contains(token):
			s = s.replace(token, bb(tag, icon_size))
	return s
