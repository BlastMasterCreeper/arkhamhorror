class_name CardFonts
extends RefCounted

## 诡镇奇谈简中官方版式字体管理（高清锐利渲染）：
## - 标题：汉仪小隶书简（hy_xiaolishu.ttf）
## - 正文：仿宋（simfang_lcg.ttf） / 风味文本：仿宋斜体（simfang_lcg_italic.ttf）
## - 黑体（粗体关键词、数据条、加粗重点）：思源黑体 Bold（source_han_sans_sc_bold.otf）
## - 界面次级无衬线（副标题/元信息/提示）：思源黑体 Regular（source_han_sans_sc_regular.otf）
## - 特性（特性行与正文内联 [[特性]]）：方正舒体（fz_shuti.ttf）

const PATH_TITLE := "res://assets/fonts/hy_xiaolishu.ttf"
const PATH_BODY := "res://assets/fonts/simfang_lcg.ttf"
const PATH_BODY_ITALIC := "res://assets/fonts/simfang_lcg_italic.ttf"
const PATH_HEI_BOLD := "res://assets/fonts/source_han_sans_sc_bold.otf"
const PATH_HEI_REGULAR := "res://assets/fonts/source_han_sans_sc_regular.otf"
const PATH_TRAIT := "res://assets/fonts/fz_shuti.ttf"

static var _initialized: bool = false
static var _title_font: FontFile = null
static var _body_font: FontFile = null
static var _body_crisp_font: Font = null
static var _body_italic_font: FontFile = null
static var _body_italic_crisp_font: Font = null
static var _hei_bold_font: FontFile = null
static var _hei_regular_font: FontFile = null
static var _trait_font: FontFile = null
static var _body_dot_variations: Dictionary = {}


static func _load_sharp_font(
	res_path: String,
	fallback_abs_paths: PackedStringArray,
	hinting_mode: TextServer.Hinting = TextServer.HINTING_LIGHT,
	extra_fallbacks: Array[Font] = []
) -> FontFile:
	var bytes: PackedByteArray = PackedByteArray()
	if FileAccess.file_exists(res_path):
		bytes = FileAccess.get_file_as_bytes(res_path)
	if bytes.is_empty():
		for fp: String in fallback_abs_paths:
			if FileAccess.file_exists(fp):
				bytes = FileAccess.get_file_as_bytes(fp)
				if not bytes.is_empty():
					break
	if bytes.is_empty():
		return null

	var ff: FontFile = FontFile.new()
	ff.data = bytes
	# Crisp CJK FreeType vector rasterization: disable blurry mipmaps & old low-res bitmap strikes,
	# use dynamic viewport oversampling (0.0) so `canvas_items` HiDPI/4K stretch rasterizes every glyph at exact 1:1 physical pixels.
	ff.antialiasing = TextServer.FONT_ANTIALIASING_GRAY
	ff.hinting = hinting_mode
	ff.subpixel_positioning = TextServer.SUBPIXEL_POSITIONING_AUTO
	ff.generate_mipmaps = false
	ff.disable_embedded_bitmaps = true
	ff.multichannel_signed_distance_field = false
	ff.allow_system_fallback = true
	ff.oversampling = 0.0
	if not extra_fallbacks.is_empty():
		ff.fallbacks = extra_fallbacks
	return ff


static func _make_crisp_variation(base: FontFile, embolden: float = 0.0) -> Font:
	if base == null:
		return null
	if is_zero_approx(embolden):
		return base
	var fv: FontVariation = FontVariation.new()
	fv.base_font = base
	fv.variation_embolden = embolden
	return fv


static func _ensure_loaded() -> void:
	if _initialized:
		return
	_initialized = true
	var user_fonts: String = OS.get_environment("LOCALAPPDATA") + "/Microsoft/Windows/Fonts/"
	var win_fonts: String = "C:/Windows/Fonts/"
	var tpl_fonts: String = "G:/arkham horror/DIY/模板/Arkham Horror LCG card template by BlastMaster 3.0 - 副本/字体/中文/"

	_hei_regular_font = _load_sharp_font(
		PATH_HEI_REGULAR,
		PackedStringArray([
			tpl_fonts + "思源黑体/SourceHanSansSC-Regular.otf",
			user_fonts + "SourceHanSansSC-Regular.otf",
			user_fonts + "思源黑体CN-Regular.otf",
		]),
		TextServer.HINTING_LIGHT
	)

	var reg_fb: Array[Font] = []
	if _hei_regular_font != null:
		reg_fb.append(_hei_regular_font)

	_hei_bold_font = _load_sharp_font(
		PATH_HEI_BOLD,
		PackedStringArray([
			tpl_fonts + "思源黑体/SourceHanSansSC-Bold.otf",
			user_fonts + "SourceHanSansSC-Bold.otf",
			user_fonts + "SourceHanSansCN-Bold-2.otf",
		]),
		TextServer.HINTING_LIGHT,
		reg_fb
	)

	var hei_fb: Array[Font] = []
	if _hei_regular_font != null:
		hei_fb.append(_hei_regular_font)
	elif _hei_bold_font != null:
		hei_fb.append(_hei_bold_font)

	_title_font = _load_sharp_font(
		PATH_TITLE,
		PackedStringArray([
			tpl_fonts + "汉仪小隶书简.ttf",
			user_fonts + "汉仪小隶书简.ttf",
		]),
		TextServer.HINTING_LIGHT,
		hei_fb
	)

	_body_font = _load_sharp_font(
		PATH_BODY,
		PackedStringArray([
			tpl_fonts + "simfang-lcg.ttf",
			user_fonts + "simfang-lcg.ttf",
			tpl_fonts + "simfang.ttf",
			win_fonts + "simfang.ttf",
		]),
		TextServer.HINTING_LIGHT,
		hei_fb
	)

	var body_fb: Array[Font] = []
	if _body_font != null:
		body_fb.append(_body_font)
	if _hei_regular_font != null:
		body_fb.append(_hei_regular_font)

	_body_italic_font = _load_sharp_font(
		PATH_BODY_ITALIC,
		PackedStringArray([
			tpl_fonts + "simfang-lcg-italic.ttf",
			user_fonts + "simfang-lcg-italic.ttf",
			win_fonts + "simfang-italic.ttf",
		]),
		TextServer.HINTING_LIGHT,
		body_fb
	)

	_trait_font = _load_sharp_font(
		PATH_TRAIT,
		PackedStringArray([
			tpl_fonts + "方正舒体.TTF",
			win_fonts + "FZSTK.TTF",
		]),
		TextServer.HINTING_LIGHT,
		hei_fb
	)
	# Subtle optical stem-weight compensation for thin FangSong hairlines on dark surfaces
	_body_crisp_font = _make_crisp_variation(_body_font, 0.14)
	_body_italic_crisp_font = _make_crisp_variation(_body_italic_font, 0.10)


static func title_font() -> Font:
	_ensure_loaded()
	return _title_font if _title_font != null else hei_font()


static func body_font() -> Font:
	_ensure_loaded()
	if _body_crisp_font != null:
		return _body_crisp_font
	return _body_font if _body_font != null else ui_sans_font()


static func body_italic_font() -> Font:
	_ensure_loaded()
	if _body_italic_crisp_font != null:
		return _body_italic_crisp_font
	if _body_italic_font != null:
		return _body_italic_font
	return body_font()


## 返回仿宋/仿宋斜体“半角对称间隔符”专用 FontVariation 的虚拟资源路径（用于 RichTextLabel [font=...]）。
## 对「前字 + ﹒」施加 -0.25em 的 spacing_glyph，使全角 ﹒（U+FE52）在左右两侧等距收缩为严格半角（0.50em）且完全居中。
static func body_dot_font_path(size_px: int = 19, italic: bool = false) -> String:
	_ensure_loaded()
	var base: FontFile = (_body_italic_font if _body_italic_font != null else _body_font) if italic else _body_font
	if base == null:
		return ""
	var clamped_sz: int = clampi(size_px, 12, 48)
	var key: String = "%s_%d" % ["it" if italic else "up", clamped_sz]
	var res_path: String = "res://__card_fonts/fangsong_dot_%s.tres" % key
	if not _body_dot_variations.has(key):
		var fv: FontVariation = FontVariation.new()
		fv.base_font = base
		fv.variation_embolden = 0.10 if italic else 0.14
		fv.spacing_glyph = -maxi(3, roundi(float(clamped_sz) * 0.25))
		fv.take_over_path(res_path)
		_body_dot_variations[key] = fv
	return res_path


## 黑体（思源黑体 Bold）：用于卡牌粗体关键词（显现/强制/猎物/调查等）与强调文本。
static func hei_font() -> Font:
	_ensure_loaded()
	return _hei_bold_font if _hei_bold_font != null else _hei_regular_font


## 次级界面无衬线（思源黑体 Regular）：用于副标题、英文原名、状态与操作提示。
static func ui_sans_font() -> Font:
	_ensure_loaded()
	return _hei_regular_font if _hei_regular_font != null else _hei_bold_font


static func trait_font() -> Font:
	_ensure_loaded()
	return _trait_font if _trait_font != null else hei_font()


## 为卡牌标题 Label 应用「汉仪小隶书简」与清晰字号。
static func apply_title(lbl: Label, size_px: int = 28) -> void:
	var f: Font = title_font()
	if f != null:
		lbl.add_theme_font_override("font", f)
	lbl.add_theme_font_size_override("font_size", size_px)
	lbl.add_theme_color_override("font_shadow_color", Color(0.0, 0.0, 0.0, 0.65))
	lbl.add_theme_constant_override("shadow_offset_x", 1)
	lbl.add_theme_constant_override("shadow_offset_y", 1)


## 为副标题 / 英文名 / 元信息 / 提示 Label 应用「思源黑体 Regular」。
static func apply_hei(lbl: Label, size_px: int = 14) -> void:
	var f: Font = ui_sans_font()
	if f != null:
		lbl.add_theme_font_override("font", f)
	lbl.add_theme_font_size_override("font_size", size_px)


## 为按钮应用「思源黑体 Regular」。
static func apply_hei_btn(btn: Button, size_px: int = 12) -> void:
	var f: Font = ui_sans_font()
	if f != null:
		btn.add_theme_font_override("font", f)
	btn.add_theme_font_size_override("font_size", size_px)


## 为卡牌规则正文 RichTextLabel 完整配置四套官方字体与舒适行距：
## - normal  -> 仿宋（正文）
## - bold    -> 思源黑体 Bold（黑体关键词 / 数据条 / 行动词）
## - italics -> 仿宋斜体（风味文本）
## - bold_italics -> 方正舒体（特性行与正文 [[特性]]）
static func apply_card_body(rt: RichTextLabel, body_size: int = 18) -> void:
	var nf: Font = body_font()
	var bf: Font = hei_font()
	var itf: Font = body_italic_font()
	var bif: Font = trait_font()
	if nf != null:
		rt.add_theme_font_override("normal_font", nf)
	if bf != null:
		rt.add_theme_font_override("bold_font", bf)
	if itf != null:
		rt.add_theme_font_override("italics_font", itf)
	if bif != null:
		rt.add_theme_font_override("bold_italics_font", bif)

	# Visual size compensation:
	# - Source Han Sans Regular is slightly taller/heavier than FangSong at the same px -> body_size - 1
	# - FZShuTi (方正舒体) has visually smaller glyph metrics than FangSong -> body_size + 2
	rt.add_theme_font_size_override("normal_font_size", body_size)
	rt.add_theme_font_size_override("bold_font_size", maxi(14, body_size - 1))
	rt.add_theme_font_size_override("italics_font_size", maxi(14, body_size - 1))
	rt.add_theme_font_size_override("bold_italics_font_size", body_size + 2)
	rt.add_theme_constant_override("line_separation", 6 if body_size >= 19 else 5)
	rt.add_theme_color_override("default_color", Color(0.98, 0.97, 0.94))
