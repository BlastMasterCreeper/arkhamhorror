class_name CardTextCatalog
extends RefCounted

## 简中译文字段查找 · 以 `ahlcg简中信息录入.xlsx` 导出的 `cards_all.json` 为权威标准，
## 自动支持前导零卡码（如 "01001" / "01104" / "01121a"）及新版基础卡重印映射（如 "01501" -> "01001"），
## 缺译时回退 CardRegistry / 英文 imported JSON。

static var _zh: Dictionary = {}
static var _aliases: Dictionary = {}
static var _loaded: bool = false
static var _re_trait: RegEx = null
static var _re_card_ref: RegEx = null
static var _re_name_sep: RegEx = null
static var _re_fangsong_dot: RegEx = null
static var _re_fangsong_dot_pair: RegEx = null
static var _re_action_desig_period: RegEx = null
static var _re_trait_dot: RegEx = null
static var _re_has_cjk: RegEx = null


static func _normalize_name_sep(s: String) -> String:
	if s == "" or (not s.contains("﹒") and not s.contains("•") and not s.contains("・") and not s.contains("‧")):
		return s
	if _re_name_sep == null:
		_re_name_sep = RegEx.new()
		_re_name_sep.compile("(?<=[\\x{4e00}-\\x{9fff}A-Za-z0-9])[﹒•・‧](?=[\\x{4e00}-\\x{9fff}A-Za-z0-9])")
	return _re_name_sep.sub(s, "·", true)


static func _apply_fangsong_name_dots(
	bbcode: String,
	fangsong_font_path: String = "",
	fangsong_italic_font_path: String = "",
	base_italic: bool = false
) -> String:
	## 仿宋（simfang-lcg / simfang-lcg-italic）中 U+00B7（·）点径偏粗，而 U+FE52（﹒）是垂直居中的小圆点但为全角宽；
	## 思源黑体 Bold（[b]...[/b]）与方正舒体（[b][i]...[/i][/b]）中 U+FE52 会掉到基线，必须保留标准 U+00B7（·）。
	## 因此仅对非 [b] 区段（仿宋/仿宋斜体正文与风味片段）将人名分隔符转为 ﹒；
	## 若提供 FontVariation 路径，则包裹「前字 + ﹒」实现左右对称收缩的严格半角居中间隔符。
	if bbcode == "" or not bbcode.contains("·"):
		return bbcode
	if _re_fangsong_dot == null:
		_re_fangsong_dot = RegEx.new()
		_re_fangsong_dot.compile("(?<=[\\x{4e00}-\\x{9fff}A-Za-z0-9])·(?=[\\x{4e00}-\\x{9fff}A-Za-z0-9])")
	if _re_fangsong_dot_pair == null:
		_re_fangsong_dot_pair = RegEx.new()
		_re_fangsong_dot_pair.compile("([\\x{4e00}-\\x{9fff}A-Za-z0-9])·(?=[\\x{4e00}-\\x{9fff}A-Za-z0-9])")
	var out: String = ""
	var bold_depth: int = 0
	var italic_depth: int = 1 if base_italic else 0
	var pos: int = 0
	var n: int = bbcode.length()
	while pos < n:
		var lb: int = bbcode.find("[", pos)
		var chunk_end: int = n if lb == -1 else lb
		if chunk_end > pos:
			var chunk: String = bbcode.substr(pos, chunk_end - pos)
			if bold_depth == 0 and chunk.contains("·"):
				var fpath: String = fangsong_italic_font_path if (italic_depth > 0 and fangsong_italic_font_path != "") else fangsong_font_path
				if fpath != "":
					chunk = _re_fangsong_dot_pair.sub(chunk, "[font=%s]$1﹒[/font]" % fpath, true)
				else:
					chunk = _re_fangsong_dot.sub(chunk, "﹒", true)
			out += chunk
		if lb == -1:
			break
		var rb: int = bbcode.find("]", lb)
		if rb == -1:
			var rest: String = bbcode.substr(lb)
			if bold_depth == 0 and rest.contains("·"):
				var fpath2: String = fangsong_italic_font_path if (italic_depth > 0 and fangsong_italic_font_path != "") else fangsong_font_path
				if fpath2 != "":
					rest = _re_fangsong_dot_pair.sub(rest, "[font=%s]$1﹒[/font]" % fpath2, true)
				else:
					rest = _re_fangsong_dot.sub(rest, "﹒", true)
			out += rest
			break
		var tag: String = bbcode.substr(lb, rb - lb + 1)
		if tag == "[b]":
			bold_depth += 1
		elif tag == "[/b]":
			bold_depth = maxi(0, bold_depth - 1)
		elif tag == "[i]":
			italic_depth += 1
		elif tag == "[/i]":
			italic_depth = maxi(0, italic_depth - 1)
		out += tag
		pos = rb + 1
	return out


static func _normalize_traits(s: String) -> String:
	var out: String = _normalize_name_sep(s).strip_edges()
	if out == "":
		return ""
	if _re_has_cjk == null:
		_re_has_cjk = RegEx.new()
		_re_has_cjk.compile("[\\x{4e00}-\\x{9fff}]")
	if _re_has_cjk.search(out) != null:
		while out.ends_with(".") or out.ends_with(" "):
			out = out.left(out.length() - 1)
		if _re_trait_dot == null:
			_re_trait_dot = RegEx.new()
			_re_trait_dot.compile("\\.\\s*")
		out = _re_trait_dot.sub(out, "，", true)
	return out


static func ensure_loaded() -> void:
	if _loaded:
		return
	_loaded = true
	if _load_unified("res://data/arkhamdb/translations/zh-cn/cards_all.json"):
		return
	_load_zh_array("res://data/arkhamdb/translations/zh-cn/pack/core/core.json")
	_load_zh_array("res://data/arkhamdb/translations/zh-cn/pack/core/core_2026_encounter.json")
	_load_zh_array("res://data/arkhamdb/translations/zh-cn/pack/core/core_2026.json")


static func _load_unified(path: String) -> bool:
	if not FileAccess.file_exists(path):
		return false
	var f: FileAccess = FileAccess.open(path, FileAccess.READ)
	if f == null:
		return false
	var parsed: Variant = JSON.parse_string(f.get_as_text())
	if not (parsed is Dictionary):
		return false
	var root: Dictionary = parsed as Dictionary
	var cards_var: Variant = root.get("cards", {})
	if not (cards_var is Dictionary):
		return false
	_zh = cards_var as Dictionary
	var alias_var: Variant = root.get("aliases", {})
	if alias_var is Dictionary:
		_aliases = alias_var as Dictionary
	return not _zh.is_empty()


static func _load_zh_array(path: String) -> void:
	if not FileAccess.file_exists(path):
		return
	var f: FileAccess = FileAccess.open(path, FileAccess.READ)
	if f == null:
		return
	var parsed: Variant = JSON.parse_string(f.get_as_text())
	if parsed is Array:
		for item: Variant in parsed as Array:
			if item is Dictionary:
				var d: Dictionary = item as Dictionary
				var code: String = _normalize_code(str(d.get("code", "")))
				if code != "":
					_zh[code] = d.duplicate(true)


static func _normalize_code(raw: String) -> String:
	var s: String = raw.strip_edges()
	if s == "":
		return ""
	if s.is_valid_int() and s.length() < 5:
		return s.lpad(5, "0")
	return s


static func resolve_code(definition_id: StringName) -> String:
	ensure_loaded()
	var key: String = _normalize_code(str(definition_id))
	if key == "":
		return ""
	if _zh.has(key):
		return key
	if _aliases.has(key):
		var target: String = str(_aliases[key])
		if _zh.has(target):
			return target
	# Fallback for unpadded numeric lookup (e.g. "01104" vs "1104")
	var stripped: String = key.lstrip("0")
	if stripped != "" and _zh.has(stripped):
		return stripped
	return key


static func zh_entry(definition_id: StringName) -> Dictionary:
	var key: String = resolve_code(definition_id)
	if key == "":
		return {}
	var raw: Variant = _zh.get(key, {})
	if raw is Dictionary:
		return raw as Dictionary
	return {}


static func _strip_unique_star(name_s: String) -> String:
	if name_s.begins_with("*"):
		return name_s.substr(1).strip_edges()
	return name_s


static func display_title(definition_id: StringName) -> String:
	var zh: Dictionary = zh_entry(definition_id)
	var name_zh: String = _normalize_name_sep(_strip_unique_star(str(zh.get("name", ""))))
	if name_zh != "":
		return name_zh
	var t: String = _normalize_name_sep(CardRegistry.title(definition_id))
	return t if t != "" else str(definition_id)


static func display_subname(definition_id: StringName, face_b: bool = false) -> String:
	var zh: Dictionary = zh_entry(definition_id)
	if face_b:
		var bsn: String = _normalize_name_sep(str(zh.get("back_subname", "")))
		if bsn != "":
			return bsn
	return _normalize_name_sep(str(zh.get("subname", "")))


static func display_traits(definition_id: StringName, face_b: bool = false) -> String:
	var zh: Dictionary = zh_entry(definition_id)
	if face_b:
		var bt: String = _normalize_traits(str(zh.get("back_traits", "")))
		if bt != "":
			return bt
	return _normalize_traits(str(zh.get("traits", "")))


static func display_text(definition_id: StringName, face_b: bool = false) -> String:
	var zh: Dictionary = zh_entry(definition_id)
	if face_b:
		var back_zh: String = _normalize_name_sep(str(zh.get("back_text", "")))
		if back_zh != "":
			return back_zh
		return _normalize_name_sep(CardRegistry.back_text(definition_id))
	var text_zh: String = _normalize_name_sep(str(zh.get("text", "")))
	if text_zh != "":
		return text_zh
	return _normalize_name_sep(str(CardRegistry.definition_data(definition_id).get("text", "")))


static func display_flavor(definition_id: StringName, face_b: bool = false) -> String:
	var zh: Dictionary = zh_entry(definition_id)
	if face_b:
		return _normalize_name_sep(str(zh.get("back_flavor", "")))
	return _normalize_name_sep(str(zh.get("flavor", "")))


static func display_back_name(definition_id: StringName) -> String:
	var zh: Dictionary = zh_entry(definition_id)
	var bn: String = _normalize_name_sep(_strip_unique_star(str(zh.get("back_name", ""))))
	if bn != "":
		return bn
	return _normalize_name_sep(CardRegistry.back_name(definition_id))


static func to_bbcode(
	raw: String,
	icon_size: int = 14,
	fangsong_dots: bool = false,
	fangsong_font_path: String = "",
	fangsong_italic_font_path: String = "",
	base_italic: bool = false
) -> String:
	## 清洗 Excel / ArkhamDB 标记 → Godot RichTextLabel BBCode，并将规则符号映射为 arkham_icon3.ttf 矢量图标。
	## 当 `fangsong_dots = true` 时，仅把仿宋/仿宋斜体正文区段中的人名间隔符 `·` 转为仿宋专用小居中点 `﹒`（可选半角 FontVariation）。
	if raw == "":
		return ""
	var s: String = raw

	# 1. Trait double brackets `[[食尸鬼]]` -> `[b][i]食尸鬼[/i][/b]`
	if s.contains("[["):
		if _re_trait == null:
			_re_trait = RegEx.new()
			_re_trait.compile("\\[\\[([^\\[\\]]+)\\]\\]")
		s = _re_trait.sub(s, "[b][i]$1[/i][/b]", true)

	# 2. ArkhamDB rule/skill/chaos icon tags -> arkham_icon3.ttf inline glyphs
	s = ArkhamIcons.format_bbcode(s, icon_size)

	# 3. Core 2026 card-title single brackets `[丹妮拉的扳手]` -> `《丹妮拉的扳手》`
	#    (Matches brackets containing CJK characters so BBCode tags like [b], [color=...], [font=...] are untouched)
	if s.contains("["):
		if _re_card_ref == null:
			_re_card_ref = RegEx.new()
			_re_card_ref.compile("\\[([^\\[\\]]*[\\x{4e00}-\\x{9fff}][^\\[\\]]*)\\]")
		s = _re_card_ref.sub(s, "《$1》", true)

	# 4. HTML tags used in ArkhamDB / Excel -> RichTextLabel BBCode
	s = s.replace("<b>", "[b]").replace("</b>", "[/b]")
	s = s.replace("<i>", "[i]").replace("</i>", "[/i]")
	s = s.replace("<u>", "[u]").replace("</u>", "[/u]")
	s = s.replace("<center>", "[center]").replace("</center>", "[/center]")
	s = s.replace("<blockquote>", "[i]").replace("</blockquote>", "[/i]")
	s = s.replace("<cite>", "[i][color=#a8a296]—— ").replace("</cite>", "[/color][/i]")
	s = s.replace("<hr>", "\n──────────\n").replace("<hr/>", "\n──────────\n")
	s = s.replace("<br>", "\n").replace("<br/>", "\n")
	# 5. 行动标示词后面的句号统一为粗体半角空心句号（U+FF61 ｡）：[b]攻击[/b]。 / [b]攻击。[/b] -> [b]攻击｡[/b]
	if s.contains("[/b]"):
		if _re_action_desig_period == null:
			_re_action_desig_period = RegEx.new()
			_re_action_desig_period.compile("(^|(?<=\\[/b\\])|[：: \\n\\r\\t\\x{201c}\"\\]])\\[b\\]((?:攻击|调查|躲避|谈判|撤退|移动|交战|探索|阵法|抽取)(?:/(?:攻击|调查|躲避|谈判|撤退|移动|交战|探索|阵法|抽取))*)(?:[。｡]\\[/b\\]|\\[/b\\]\\s*[。｡])[ \\t]*")
		s = _re_action_desig_period.sub(s, "$1[b]$2｡[/b]", true)
	if fangsong_dots:
		s = _apply_fangsong_name_dots(s, fangsong_font_path, fangsong_italic_font_path, base_italic)
	return s
