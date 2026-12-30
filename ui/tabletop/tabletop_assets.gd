class_name TabletopAssets
extends RefCounted

## 官方美术纹理资源集中加载与缓存器（全部基于 res://assets/ui/）：
## - 6 枚实体混乱标记（auto_fail / cultist / elder_sign / elder_thing / skull / tablet）
## - 5 枚实体透明标记（clue / damage / doom / horror / resource）
## - 5 枚职阶徽章（guardian / seeker / rogue / mystic / survivor）
## - 5 枚技能属性图标（willpower / intellect / combat / agility / wild）
## - 8 枚装备槽位图标（hand / 2hand / arcane / 2arcane / accessory / ally / body / head）
## - 7 张官方羊皮纸/卡框背景纹理（parchment_warm / parchment_sage / frame_*）

static var _cache: Dictionary = {}

const CHAOS_PATHS := {
	"auto_fail": "res://assets/ui/chaos_tokens/auto_fail.png",
	"autofail": "res://assets/ui/chaos_tokens/auto_fail.png",
	"cultist": "res://assets/ui/chaos_tokens/cultist.png",
	"elder_sign": "res://assets/ui/chaos_tokens/elder_sign.png",
	"eldersign": "res://assets/ui/chaos_tokens/elder_sign.png",
	"elder_thing": "res://assets/ui/chaos_tokens/elder_thing.png",
	"elderthing": "res://assets/ui/chaos_tokens/elder_thing.png",
	"skull": "res://assets/ui/chaos_tokens/skull.png",
	"tablet": "res://assets/ui/chaos_tokens/tablet.png",
}

const TOKEN_PATHS := {
	"clue": "res://assets/ui/tokens/clue.png",
	"compass": "res://assets/ui/tokens/clue.png",
	"damage": "res://assets/ui/tokens/damage.png",
	"health": "res://assets/ui/tokens/damage.png",
	"doom": "res://assets/ui/tokens/doom.png",
	"mythos": "res://assets/ui/tokens/doom.png",
	"horror": "res://assets/ui/tokens/horror.png",
	"sanity": "res://assets/ui/tokens/horror.png",
	"resource": "res://assets/ui/tokens/resource.png",
	"resources": "res://assets/ui/tokens/resource.png",
}

const CLASS_PATHS := {
	"guardian": "res://assets/ui/classes/guardian.png",
	"seeker": "res://assets/ui/classes/seeker.png",
	"rogue": "res://assets/ui/classes/rogue.png",
	"mystic": "res://assets/ui/classes/mystic.png",
	"survivor": "res://assets/ui/classes/survivor.png",
}

const SKILL_PATHS := {
	"willpower": "res://assets/ui/skills/willpower.png",
	"intellect": "res://assets/ui/skills/intellect.png",
	"combat": "res://assets/ui/skills/combat.png",
	"agility": "res://assets/ui/skills/agility.png",
	"wild": "res://assets/ui/skills/wild.png",
}

const SLOT_PATHS := {
	"hand": "res://assets/ui/slots/hand.png",
	"2hand": "res://assets/ui/slots/2hand.png",
	"hand x2": "res://assets/ui/slots/2hand.png",
	"arcane": "res://assets/ui/slots/arcane.png",
	"2arcane": "res://assets/ui/slots/2arcane.png",
	"arcane x2": "res://assets/ui/slots/2arcane.png",
	"accessory": "res://assets/ui/slots/accessory.png",
	"ally": "res://assets/ui/slots/ally.png",
	"body": "res://assets/ui/slots/body.png",
	"head": "res://assets/ui/slots/head.png",
}

const FRAME_PATHS := {
	"parchment_warm": "res://assets/ui/frames/parchment_warm.png",
	"parchment_sage": "res://assets/ui/frames/parchment_sage.png",
	"location": "res://assets/ui/frames/frame_location.png",
	"treachery": "res://assets/ui/frames/frame_treachery.png",
	"guardian": "res://assets/ui/frames/frame_guardian.png",
	"mystic": "res://assets/ui/frames/frame_mystic.png",
	"survivor": "res://assets/ui/frames/frame_survivor.png",
}


static func _load_tex(res_path: String) -> Texture2D:
	if res_path == "":
		return null
	if _cache.has(res_path):
		return _cache[res_path] as Texture2D
	var tex: Texture2D = null
	var abs_path: String = ProjectSettings.globalize_path(res_path)
	if FileAccess.file_exists(abs_path):
		var img: Image = Image.new()
		if img.load(abs_path) == OK and not img.is_empty():
			img.generate_mipmaps()
			tex = ImageTexture.create_from_image(img)
	if tex == null and ResourceLoader.exists(res_path):
		tex = ResourceLoader.load(res_path) as Texture2D
	_cache[res_path] = tex
	return tex


static func chaos_token(token_str: String) -> Texture2D:
	var key: String = token_str.strip_edges().to_lower().replace("-", "_").replace(" ", "_")
	return _load_tex(str(CHAOS_PATHS.get(key, "")))


static func token(kind: String) -> Texture2D:
	var key: String = kind.strip_edges().to_lower()
	return _load_tex(str(TOKEN_PATHS.get(key, "")))


static func class_icon(faction: String) -> Texture2D:
	var key: String = faction.strip_edges().to_lower()
	return _load_tex(str(CLASS_PATHS.get(key, "")))


static func skill_icon(skill: String) -> Texture2D:
	var key: String = skill.strip_edges().to_lower()
	return _load_tex(str(SKILL_PATHS.get(key, "")))


static func slot_icon(slot_raw: String) -> Texture2D:
	var key: String = slot_raw.strip_edges().to_lower()
	if SLOT_PATHS.has(key):
		return _load_tex(str(SLOT_PATHS[key]))
	if key.contains("hand") and key.contains("2"):
		return _load_tex(str(SLOT_PATHS["2hand"]))
	if key.contains("hand"):
		return _load_tex(str(SLOT_PATHS["hand"]))
	if key.contains("arcane") and key.contains("2"):
		return _load_tex(str(SLOT_PATHS["2arcane"]))
	if key.contains("arcane"):
		return _load_tex(str(SLOT_PATHS["arcane"]))
	if key.contains("ally"):
		return _load_tex(str(SLOT_PATHS["ally"]))
	if key.contains("body"):
		return _load_tex(str(SLOT_PATHS["body"]))
	if key.contains("accessory"):
		return _load_tex(str(SLOT_PATHS["accessory"]))
	if key.contains("head"):
		return _load_tex(str(SLOT_PATHS["head"]))
	return null


static func frame(key: String) -> Texture2D:
	return _load_tex(str(FRAME_PATHS.get(key.strip_edges().to_lower(), "")))


## 统一名称查表（供按钮、徽章、飘字、弹窗直接优先使用实体图片素材）
static func icon_for_name(icon_name: String) -> Texture2D:
	var k: String = icon_name.strip_edges().to_lower()
	if SKILL_PATHS.has(k):
		return _load_tex(str(SKILL_PATHS[k]))
	if TOKEN_PATHS.has(k):
		return _load_tex(str(TOKEN_PATHS[k]))
	if CLASS_PATHS.has(k):
		return _load_tex(str(CLASS_PATHS[k]))
	if CHAOS_PATHS.has(k):
		return _load_tex(str(CHAOS_PATHS[k]))
	if SLOT_PATHS.has(k):
		return _load_tex(str(SLOT_PATHS[k]))
	return null


static func make_icon_rect(tex: Texture2D, sz: Vector2, tip: String = "") -> TextureRect:
	var tr: TextureRect = TextureRect.new()
	tr.texture = tex
	tr.custom_minimum_size = sz
	tr.size = sz
	tr.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	tr.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	tr.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC
	tr.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	tr.mouse_filter = Control.MOUSE_FILTER_PASS if tip != "" else Control.MOUSE_FILTER_IGNORE
	if tip != "":
		tr.tooltip_text = tip
	return tr
