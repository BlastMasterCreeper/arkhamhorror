class_name TabletopCatalog
extends RefCounted

## 正式牌桌展示字典：统一映射卡码结构属性、区域、混乱标记、交互提示与能力文案。
## 所有卡牌简中名称、副名称、特性、正文与风味文本均以 `ahlcg简中信息录入.xlsx` 导出的
## `CardTextCatalog`（`data/arkhamdb/translations/zh-cn/cards_all.json`）为唯一权威标准。

const CORE_REVISED_PATH := "res://data/arkhamdb/pack/core/core_revised.json"

static var _core_loaded: bool = false
static var _core_cards: Dictionary = {}
static var _core_skill_icons: Dictionary = {}


static func _faction_accent(faction_code: String) -> Color:
	match faction_code:
		"guardian":
			return Color(0.28, 0.56, 0.86)
		"seeker":
			return Color(0.86, 0.62, 0.22)
		"rogue":
			return Color(0.24, 0.68, 0.42)
		"mystic":
			return Color(0.62, 0.36, 0.82)
		"survivor":
			return Color(0.82, 0.34, 0.30)
		"mythos":
			return Color(0.68, 0.26, 0.42)
		_:
			return Color(0.60, 0.62, 0.66)


static func _type_code_zh(type_code: String, subtype_code: String = "") -> String:
	if subtype_code == "basicweakness":
		return "基础弱点"
	if subtype_code == "weakness":
		return "弱点"
	match type_code:
		"investigator":
			return "调查员"
		"asset":
			return "支援"
		"event":
			return "事件"
		"skill":
			return "技能"
		"enemy":
			return "敌人"
		"treachery":
			return "诡计"
		"location":
			return "地点"
		"act":
			return "场景"
		"agenda":
			return "密谋"
		"scenario":
			return "剧本参考"
		_:
			return type_code


static func _ensure_core_loaded() -> void:
	if _core_loaded:
		return
	_core_loaded = true
	if not FileAccess.file_exists(CORE_REVISED_PATH):
		return
	var f: FileAccess = FileAccess.open(CORE_REVISED_PATH, FileAccess.READ)
	if f == null:
		return
	var parsed: Variant = JSON.parse_string(f.get_as_text())
	f.close()
	if not (parsed is Array):
		return
	for item_var: Variant in (parsed as Array):
		if not (item_var is Dictionary):
			continue
		var item: Dictionary = item_var as Dictionary
		var code: String = str(item.get("code", ""))
		if code == "":
			continue
		var tc: String = str(item.get("type_code", ""))
		var sub: String = str(item.get("subtype_code", ""))
		var fac: String = str(item.get("faction_code", ""))
		var info: Dictionary = {
			"en": str(item.get("name", "")),
			"type": _type_code_zh(tc, sub),
			"faction": fac,
			"slot": str(item.get("real_slot", item.get("slot", ""))),
			"double_sided": bool(item.get("double_sided", false)) or tc in ["investigator", "location", "act", "agenda", "scenario"],
			"landscape": tc in ["investigator", "act", "agenda"],
			"accent": _faction_accent(fac),
		}
		if item.has("cost") and item["cost"] != null:
			info["cost"] = int(item["cost"])
		elif tc == "skill":
			info["cost"] = -1
		if item.has("health") and item["health"] != null:
			info["health"] = int(item["health"])
		if item.has("sanity") and item["sanity"] != null:
			info["sanity"] = int(item["sanity"])
		if tc == "investigator":
			info["willpower"] = int(item.get("skill_willpower", 0))
			info["intellect"] = int(item.get("skill_intellect", 0))
			info["combat"] = int(item.get("skill_combat", 0))
			info["agility"] = int(item.get("skill_agility", 0))
		else:
			var sk_map: Dictionary = {}
			for pair: Array in [
				["skill_willpower", "willpower"],
				["skill_intellect", "intellect"],
				["skill_combat", "combat"],
				["skill_agility", "agility"],
				["skill_wild", "wild"],
			]:
				var v: Variant = item.get(pair[0], null)
				if v != null and int(v) > 0:
					sk_map[pair[1]] = int(v)
			_core_skill_icons[code] = sk_map
		if tc == "location":
			info["shroud"] = int(item.get("shroud", 0))
			info["printed_clues"] = int(item.get("clues", 0))
		if tc == "enemy":
			info["fight"] = int(item.get("enemy_fight", 0))
			info["evade"] = int(item.get("enemy_evade", 0))
			info["enemy_damage"] = int(item.get("enemy_damage", 0))
			info["enemy_horror"] = int(item.get("enemy_horror", 0))
		if tc == "agenda" and item.get("doom", null) != null:
			info["doom_threshold"] = int(item["doom"])
		if tc == "act":
			var c_val: Variant = item.get("clues", null)
			info["clue_threshold"] = int(c_val) if c_val != null else -1
		if item.get("victory", null) != null and int(item["victory"]) > 0:
			info["victory"] = int(item["victory"])
		if item.get("slot", null) != null and str(item["slot"]) != "":
			info["slot"] = str(item["slot"])
		_core_cards[code] = info


const NOTZ_CARDS: Dictionary = {
	"01104": {
		"en": "The Gathering",
		"type": "剧本参考",
		"double_sided": true,
		"landscape": false,
		"accent": Color(0.55, 0.44, 0.78),
	},
	"01105": {
		"prefix": "密谋 1a",
		"back_prefix": "密谋 1b",
		"en": "What's Going On?!",
		"type": "密谋",
		"double_sided": true,
		"landscape": true,
		"doom_threshold": 3,
		"accent": Color(0.76, 0.30, 0.44),
	},
	"01106": {
		"prefix": "密谋 2a",
		"back_prefix": "密谋 2b",
		"en": "Rise of the Ghouls",
		"type": "密谋",
		"double_sided": true,
		"landscape": true,
		"doom_threshold": 7,
		"accent": Color(0.76, 0.30, 0.44),
	},
	"01107": {
		"prefix": "密谋 3a",
		"back_prefix": "密谋 3b",
		"en": "They're Getting Out!",
		"type": "密谋",
		"double_sided": true,
		"landscape": true,
		"doom_threshold": 10,
		"accent": Color(0.84, 0.24, 0.32),
	},
	"01108": {
		"prefix": "场景 1a",
		"back_prefix": "场景 1b",
		"en": "Trapped",
		"type": "场景",
		"double_sided": true,
		"landscape": true,
		"clue_threshold": 2,
		"accent": Color(0.28, 0.66, 0.86),
	},
	"01109": {
		"prefix": "场景 2a",
		"back_prefix": "场景 2b",
		"en": "The Barrier",
		"type": "场景",
		"double_sided": true,
		"landscape": true,
		"clue_threshold": 3,
		"accent": Color(0.28, 0.66, 0.86),
	},
	"01110": {
		"prefix": "场景 3a",
		"back_prefix": "场景 3b",
		"en": "What Have You Done?",
		"type": "场景",
		"double_sided": true,
		"landscape": true,
		"clue_threshold": -1,
		"accent": Color(0.92, 0.72, 0.32),
	},
	"01111": {
		"en": "Study",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 2,
		"printed_clues": 2,
		"accent": Color(0.74, 0.58, 0.34),
	},
	"01112": {
		"en": "Hallway",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 1,
		"printed_clues": 0,
		"accent": Color(0.56, 0.62, 0.74),
	},
	"01113": {
		"en": "Attic",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 1,
		"printed_clues": 2,
		"victory": 1,
		"accent": Color(0.52, 0.44, 0.72),
	},
	"01114": {
		"en": "Cellar",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 4,
		"printed_clues": 2,
		"victory": 1,
		"accent": Color(0.68, 0.36, 0.30),
	},
	"01115": {
		"en": "Parlor",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 2,
		"printed_clues": 0,
		"accent": Color(0.36, 0.70, 0.56),
	},
	"01116": {
		"en": "Ghoul Priest",
		"type": "敌人 · 精英",
		"double_sided": false,
		"landscape": false,
		"fight": 4,
		"health": 5,
		"evade": 4,
		"enemy_damage": 2,
		"enemy_horror": 2,
		"victory": 2,
		"accent": Color(0.92, 0.24, 0.24),
	},
	"01117": {
		"en": "Lita Chantler",
		"type": "支援 · 剧情盟友",
		"double_sided": false,
		"landscape": false,
		"cost": 0,
		"health": 3,
		"sanity": 3,
		"accent": Color(0.88, 0.72, 0.36),
	},
	"01118": {
		"en": "Flesh-Eater",
		"type": "敌人",
		"double_sided": false,
		"landscape": false,
		"fight": 4,
		"health": 4,
		"evade": 1,
		"enemy_damage": 1,
		"enemy_horror": 2,
		"victory": 1,
		"accent": Color(0.82, 0.30, 0.26),
	},
	"01119": {
		"en": "Icy Ghoul",
		"type": "敌人",
		"double_sided": false,
		"landscape": false,
		"fight": 3,
		"health": 4,
		"evade": 4,
		"enemy_damage": 2,
		"enemy_horror": 1,
		"victory": 1,
		"accent": Color(0.46, 0.68, 0.88),
	},
	"01159": {
		"en": "Swarm of Rats",
		"type": "敌人",
		"double_sided": false,
		"landscape": false,
		"fight": 1,
		"health": 1,
		"evade": 3,
		"enemy_damage": 1,
		"enemy_horror": 0,
		"accent": Color(0.68, 0.48, 0.34),
	},
	"01160": {
		"en": "Ghoul Minion",
		"type": "敌人",
		"double_sided": false,
		"landscape": false,
		"fight": 2,
		"health": 2,
		"evade": 2,
		"enemy_damage": 1,
		"enemy_horror": 1,
		"accent": Color(0.80, 0.32, 0.28),
	},
	"01161": {
		"en": "Ravenous Ghoul",
		"type": "敌人",
		"double_sided": false,
		"landscape": false,
		"fight": 3,
		"health": 3,
		"evade": 3,
		"enemy_damage": 1,
		"enemy_horror": 1,
		"accent": Color(0.84, 0.28, 0.26),
	},
	"01162": {
		"en": "Grasping Hands",
		"type": "诡计",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.68, 0.26, 0.42),
	},
	"01163": {
		"en": "Rotting Remains",
		"type": "诡计",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.58, 0.28, 0.68),
	},
	"01164": {
		"en": "Frozen in Fear",
		"type": "诡计",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.42, 0.62, 0.88),
	},
	"01165": {
		"en": "Dissonant Voices",
		"type": "诡计",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.68, 0.34, 0.78),
	},
	"01166": {
		"en": "Ancient Evils",
		"type": "诡计",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.72, 0.20, 0.34),
	},
	"01167": {
		"en": "Crypt Chill",
		"type": "诡计",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.36, 0.60, 0.76),
	},
	"01168": {
		"en": "Obscuring Fog",
		"type": "诡计",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.54, 0.60, 0.72),
	},
	"01501": {
		"en": "Roland Banks",
		"type": "调查员 · 守卫者",
		"faction": "guardian",
		"double_sided": true,
		"landscape": true,
		"health": 9,
		"sanity": 5,
		"willpower": 3,
		"intellect": 3,
		"combat": 4,
		"agility": 2,
		"accent": Color(0.28, 0.56, 0.86),
	},
	"01516": {
		"en": ".45 Automatic",
		"type": "支援",
		"double_sided": false,
		"landscape": false,
		"cost": 4,
		"accent": Color(0.28, 0.56, 0.86),
	},
	"01521": {
		"en": "Guard Dog",
		"type": "支援",
		"double_sided": false,
		"landscape": false,
		"cost": 3,
		"health": 3,
		"sanity": 1,
		"accent": Color(0.28, 0.56, 0.86),
	},
	"01522": {
		"en": "Evidence!",
		"type": "事件",
		"double_sided": false,
		"landscape": false,
		"cost": 1,
		"accent": Color(0.28, 0.56, 0.86),
	},
	"01525": {
		"en": "Vicious Blow",
		"type": "技能",
		"double_sided": false,
		"landscape": false,
		"cost": -1,
		"accent": Color(0.28, 0.56, 0.86),
	},
	"01533": {
		"en": "Dr. Milan Christopher",
		"type": "支援",
		"double_sided": false,
		"landscape": false,
		"cost": 4,
		"health": 1,
		"sanity": 2,
		"accent": Color(0.86, 0.62, 0.22),
	},
	"01537": {
		"en": "Working a Hunch",
		"type": "事件",
		"double_sided": false,
		"landscape": false,
		"cost": 2,
		"accent": Color(0.86, 0.62, 0.22),
	},
	"01539": {
		"en": "Deduction",
		"type": "技能",
		"double_sided": false,
		"landscape": false,
		"cost": -1,
		"accent": Color(0.86, 0.62, 0.22),
	},
	"01564": {
		"en": "Drawn to the Flame",
		"type": "事件",
		"double_sided": false,
		"landscape": false,
		"cost": 0,
		"accent": Color(0.62, 0.36, 0.82),
	},
	"01588": {
		"en": "Emergency Cache",
		"type": "事件",
		"double_sided": false,
		"landscape": false,
		"cost": 0,
		"accent": Color(0.60, 0.62, 0.66),
	},
}

const CARD_SKILL_ICONS: Dictionary = {
	"01516": {"agility": 1},
	"01521": {"combat": 1},
	"01522": {"intellect": 2},
	"01525": {"combat": 1},
	"01533": {"intellect": 1},
	"01537": {"intellect": 2},
	"01539": {"intellect": 1},
	"01564": {"willpower": 1, "intellect": 1},
	"01588": {},
	"01589": {"willpower": 2},
	"01590": {"intellect": 2},
	"01591": {"combat": 2},
	"01592": {"agility": 2},
	"01593": {"wild": 2},
}

const ZONE_LABELS: Dictionary = {
	"play": "场面",
	"play_area": "支援区",
	"on": "地点上",
	"at": "地点上",
	"location": "地点",
	"hand": "手牌",
	"threat_area": "威胁区",
	"set_aside": "置于一旁",
	"collection": "收藏盒",
	"victory_display": "胜利展示区",
	"removed_from_game": "移出游戏",
	"investigator_deck": "玩家牌堆",
	"investigator_discard": "玩家弃牌堆",
	"encounter_deck": "遭遇牌堆",
	"encounter_discard": "遭遇弃牌堆",
	"limbo": "结算中",
	"transit": "过渡区",
}

const PROMPT_LABELS: Dictionary = {
	"picked_difficulty": "选择战役难度 · 组装混乱袋",
	"agenda_choice": "密谋 1a · 到底发生了什么？！",
	"res_choice": "场景 3b · 保卫家园",
	"assign_horror": "分配恐惧",
	"assign_damage": "分配伤害",
	"assign_damage_and_horror": "同时分配伤害与恐惧",
	"deal_shares": "分配伤害 / 恐惧",
	"cancel_shares": "选择取消伤害 / 恐惧",
	"clue_shares": "分摊线索",
	"pay_contrib": "共付资源分摊",
	"slot_exact_cover": "槽位超占 · 选择弃置支援",
	"discard_to_limit": "手牌超限 · 弃牌至 8 张",
	"attack_order": "敌军阶段 · 选择率先攻击的敌人",
	"mulligan_cards": "起始手牌调度",
	"commit_cards": "技能检定 · 投入手牌",
	"chaos_token_reveal": "揭示混乱标记",
	"picked_enemy": "选择目标敌人",
	"picked_asset": "地窖寒风 · 选择弃置的支援",
	"advance_choice": "场景推进确认",
	"upgrade_action": "幕间经验升级",
	"investigation_action_window": "调查阶段 · 行动窗",
}

const OPTION_LABELS: Dictionary = {
	"easy": "简单 (Easy)",
	"standard": "普通 (Standard)",
	"hard": "困难 (Hard)",
	"expert": "专家 (Expert)",
	"all_discard_random": "每位调查员随机从其手中弃掉一张卡牌",
	"lead_horror_2": "调查员队长受到 2 点恐惧",
	"R1": "结局 1 (R1) · 这房子从来也没什么家的感觉。我们烧了它吧！",
	"R2": "结局 2 (R2) · 这座“地狱坑洞”可是我家！我们绝不能烧毁它！",
	"upgrade_deck": "消耗经验升级牌组",
	"done": "完成并进入下一剧本",
	"damage": "伤害",
	"horror": "恐惧",
	"damage_and_horror": "伤害与恐惧",
	"physical": "肉体创伤",
	"mental": "精神创伤",
	"advance": "花费线索 · 立即推进场景",
	"skip": "跳过",
}

const DIFFICULTY_DESCS: Dictionary = {
	"easy": "温和开局：含 2×+1、3×0、3×-1、2×-2 等 16 枚标记，适合熟悉节奏。",
	"standard": "官方推荐体验：+1、2×0、3×-1、2×-2、-3、-4 及 6 枚符号标记（共 16 枚）。",
	"hard": "高压调查：3×0、2×-1、3×-2、2×-3、-4、-5 及严苛符号标记（共 17 枚）。",
	"expert": "噩梦试炼：无 +1，含 -6 与 -8 致命惩罚，每一步都需精算投入。",
}

const ABILITY_LABELS: Dictionary = {
	"01506:action:0": "罗兰的.38特制手枪 · 花费 1 子弹攻击（+1/+3战斗，+1伤）",
	"01507:reaction:0": "掩盖罪证 [反应] · 改为从本卡弃置等量线索",
	"01518:free:0": "巡警 [免费] · 弃置本卡对当前地点敌人造成 1 点伤害",
	"01520:action:0": "砍刀 · 攻击（+1战斗，仅与目标交战时+1伤）",
	"01523:play:0": "闪避 [快速] · 取消一次敌军攻击",
	"01530:play:0": "放大镜 [快速] · 调查时 +1 智力",
	"01587:action:0": "手电筒 · 花费 1 补给调查（地点隐藏值 -2）",
	"01533:reaction:0": "米兰·克里斯托弗博士 [反应] · 成功调查后获得 1 资源",
	"01501:reaction:0": "罗兰·班克斯 [反应] · 击败敌人后发现 1 线索",
	"01521:reaction:0": "看门狗 [反应] · 受到敌人攻击伤害时造成 1 点伤害",
	"01522:play:0": "证据！[快速] · 击败敌人后发现 1 线索",
	"01588:play:0": "应急物品 · 获得 3 资源",
	"01537:play:0": "专业的直觉 [快速] · 发现 1 个线索",
	"action:investigate": "调查当前地点",
	"action:move": "移动至相邻地点",
	"action:move_blocked": "移动（被困于此：先推进场景 1a）",
	"action:fight": "攻击当前地点敌人",
	"action:evade": "躲避交战敌人",
	"action:engage": "与敌人交战",
	"action:advance_act": "推进当前场景",
	"action:advance_01108": "推进场景 1a · 被困于此（花费 2 线索）",
	"action:advance_01109": "推进场景 2a · 灼热屏障（花费 3 线索）",
	"01516:action:0": ".45自动手枪 · 花费 1 子弹攻击（+1战斗/+1伤）",
	"01115:action:0": "客厅 [撤退] · 从前门夺路而逃",
	"01115:action:1": "客厅 [谈判] · 与丽塔·钱德勒谈判（智力 4）",
	"01564:play:0": "飞蛾扑火 · 抽 1 遭遇并发现 2 线索",
	"action:draw": "抽取 1 张卡牌",
	"action:gain_resource": "获得 1 点资源",
	"action:end_turn": "放弃剩余行动 · 结束回合",
}

const RESOURCE_LABELS: Dictionary = {
	"damage": "伤害",
	"horror": "恐惧",
	"damage_and_horror": "伤害与恐惧",
	"clue": "线索",
	"clue_shares": "线索",
	"resource": "资源",
	"ammo": "子弹",
	"doom": "毁灭",
	"cancel_damage": "取消伤害",
	"cancel_horror": "取消恐惧",
	"cancel_shares": "取消伤害/恐惧",
	"cancel_damage_horror": "取消伤害/恐惧",
}


static func card_info(definition_id: String) -> Dictionary:
	_ensure_core_loaded()
	var base: Dictionary = {}
	if _core_cards.has(definition_id):
		base = (_core_cards[definition_id] as Dictionary).duplicate()
	if NOTZ_CARDS.has(definition_id):
		var overlay: Dictionary = NOTZ_CARDS[definition_id] as Dictionary
		for k: Variant in overlay.keys():
			base[k] = overlay[k]
	return base


static func is_landscape(definition_id: String) -> bool:
	var info: Dictionary = card_info(definition_id)
	return bool(info.get("landscape", false))


static func is_double_sided(definition_id: String) -> bool:
	var info: Dictionary = card_info(definition_id)
	if info.has("double_sided"):
		return bool(info["double_sided"])
	if definition_id != "":
		var zh: Dictionary = CardTextCatalog.zh_entry(StringName(definition_id))
		return zh.has("back_text") or zh.has("back_name") or zh.has("back_flavor")
	return false


## 是否允许玩家手动翻面查阅另一面（严格遵守官方规则）：
## - 场景（act）与密谋（agenda）的背面属于未公开剧情，禁止玩家主动翻阅；
## - 未揭示地点的已揭示面属于隐藏信息，禁止在揭示前偷看；
## - 调查员、剧本参考卡与已揭示地点允许自由翻面查阅。
static func can_player_flip(definition_id: String, card_id: String = "", view_state: Dictionary = {}) -> bool:
	if not is_double_sided(definition_id):
		return false
	var raw_type: String = ""
	var cards_var: Variant = view_state.get("cards", {})
	if cards_var is Dictionary and card_id != "" and (cards_var as Dictionary).has(card_id):
		var cinfo: Dictionary = (cards_var as Dictionary)[card_id] as Dictionary
		raw_type = str(cinfo.get("card_type", ""))
	var info: Dictionary = card_info(definition_id)
	var type_zh: String = str(info.get("type", ""))
	if raw_type in ["act", "agenda"] or type_zh in ["场景", "密谋"]:
		return false
	if raw_type == "location" or type_zh == "地点":
		var locs_var: Variant = view_state.get("locations", [])
		if locs_var is Array and card_id != "":
			for loc_v: Variant in (locs_var as Array):
				if loc_v is Dictionary and str((loc_v as Dictionary).get("card_id", "")) == card_id:
					return bool((loc_v as Dictionary).get("revealed", false))
	return true


static func card_accent(definition_id: String) -> Color:
	var info: Dictionary = card_info(definition_id)
	if info.has("accent"):
		return info["accent"] as Color
	return Color(0.58, 0.50, 0.36)


static func card_faction(definition_id: String) -> String:
	var info: Dictionary = card_info(definition_id)
	return str(info.get("faction", "")).to_lower()


static func card_slot(definition_id: String) -> String:
	var info: Dictionary = card_info(definition_id)
	return str(info.get("slot", ""))


static func card_slot_zh(slot_raw: String) -> String:
	var k: String = slot_raw.strip_edges().to_lower()
	match k:
		"hand":
			return "单手槽位"
		"hand x2", "2hand":
			return "双手槽位"
		"arcane":
			return "法术槽位"
		"arcane x2", "2arcane":
			return "双法术槽位"
		"ally":
			return "盟友槽位"
		"body":
			return "身体槽位"
		"accessory":
			return "饰品槽位"
		"tarot":
			return "塔罗槽位"
		"head":
			return "头部槽位"
		_:
			return slot_raw


static func card_title(definition_id: String, fallback_id: String = "", back_face: bool = false) -> String:
	var base_title: String = ""
	if definition_id != "":
		if back_face:
			base_title = CardTextCatalog.display_back_name(StringName(definition_id))
		if base_title == "":
			base_title = CardTextCatalog.display_title(StringName(definition_id))
		if base_title == definition_id:
			base_title = ""
	if base_title == "":
		base_title = fallback_id if fallback_id != "" else definition_id
	var info: Dictionary = card_info(definition_id)
	var pref_key: String = "back_prefix" if back_face else "prefix"
	var pref: String = str(info.get(pref_key, ""))
	if pref != "" and base_title != "":
		return "%s · %s" % [pref, base_title]
	return base_title


static func card_subtitle(definition_id: String, back_face: bool = false) -> String:
	if definition_id == "":
		return ""
	return CardTextCatalog.display_subname(StringName(definition_id), back_face)


static func card_traits(definition_id: String, back_face: bool = false) -> String:
	if definition_id == "":
		return ""
	return CardTextCatalog.display_traits(StringName(definition_id), back_face)


static func card_en_title(definition_id: String) -> String:
	var info: Dictionary = card_info(definition_id)
	return str(info.get("en", ""))


static func card_type_label(definition_id: String, raw_type: String = "") -> String:
	if NOTZ_CARDS.has(definition_id):
		var entry: Dictionary = NOTZ_CARDS[definition_id] as Dictionary
		return str(entry.get("type", raw_type))
	match raw_type:
		"investigator":
			return "调查员"
		"asset":
			return "支援"
		"event":
			return "事件"
		"skill":
			return "技能"
		"enemy":
			return "敌人"
		"treachery":
			return "诡计"
		"location":
			return "地点"
		"act":
			return "场景"
		"agenda":
			return "密谋"
		_:
			return raw_type


static func card_stats_bbcode(definition_id: String, back_face: bool = false, icon_size: int = 18) -> String:
	var info: Dictionary = card_info(definition_id)
	if info.is_empty():
		return ""
	var parts: PackedStringArray = PackedStringArray()

	# Investigator front stats
	if info.has("willpower") and not back_face:
		var fac: String = str(info.get("faction", ""))
		var fac_prefix: String = ("[%s] " % fac) if fac != "" else ""
		var stat_str: String = "%s[willpower] %d / [intellect] %d / [combat] %d / [agility] %d · [health] %d / [sanity] %d" % [
			fac_prefix,
			int(info.get("willpower", 0)),
			int(info.get("intellect", 0)),
			int(info.get("combat", 0)),
			int(info.get("agility", 0)),
			int(info.get("health", 0)),
			int(info.get("sanity", 0)),
		]
		return "[b]%s[/b]" % ArkhamIcons.format_bbcode(stat_str, icon_size)

	# Agenda / Act thresholds on front
	if info.has("doom_threshold") and not back_face:
		parts.append("[mythos] 毁灭阈值 %d" % int(info["doom_threshold"]))
	if info.has("clue_threshold") and not back_face:
		var ct: int = int(info["clue_threshold"])
		if ct > 0:
			parts.append("[compass] 线索目标 %d[per_investigator]" % ct)

	# Revealed location stats
	if info.has("shroud") and not back_face:
		parts.append("隐藏值 %d" % int(info["shroud"]))
		var pc: int = int(info.get("printed_clues", 0))
		parts.append("线索 %d[per_investigator]" % pc if pc > 0 else "线索 0")

	# Enemy combat stats
	if info.has("fight"):
		parts.append("[combat] %d / [health] %d / [agility] %d" % [
			int(info.get("fight", 0)),
			int(info.get("health", 0)),
			int(info.get("evade", 0)),
		])
		var ed: int = int(info.get("enemy_damage", 0))
		var eh: int = int(info.get("enemy_horror", 0))
		var atk_parts: PackedStringArray = PackedStringArray()
		if ed > 0:
			atk_parts.append("%d[damage]" % ed)
		if eh > 0:
			atk_parts.append("%d[horror]" % eh)
		if not atk_parts.is_empty():
			parts.append("攻击 %s" % " ".join(atk_parts))

	# Player card cost / soak / skill pips
	if (info.has("cost") or info.has("slot") or info.has("health") or info.has("sanity")) and not info.has("willpower") and not info.has("fight"):
		if info.has("cost"):
			var cost: int = int(info["cost"])
			if cost >= 0:
				parts.append("费用 %d" % cost)
		if info.has("health") or info.has("sanity"):
			parts.append("[health] %d / [sanity] %d" % [int(info.get("health", 0)), int(info.get("sanity", 0))])
		var sk_map: Dictionary = _skill_icons_for(definition_id)
		if not sk_map.is_empty():
			var pip_str: String = ""
			for sk: String in ["willpower", "intellect", "combat", "agility", "wild"]:
				var cnt: int = int(sk_map.get(sk, 0))
				for _i: int in range(cnt):
					pip_str += "[%s]" % sk
			if pip_str != "":
				parts.append("投入 %s" % pip_str)

	if int(info.get("victory", 0)) > 0 and not back_face:
		parts.append("胜利 %d" % int(info["victory"]))

	if parts.is_empty():
		return ""
	return "[b]%s[/b]" % ArkhamIcons.format_bbcode(" · ".join(parts), icon_size)


static func card_text(definition_id: String, back_face: bool = false, icon_size: int = 18) -> String:
	if definition_id == "":
		return ""
	var sections: PackedStringArray = PackedStringArray()

	var traits_s: String = card_traits(definition_id, back_face)
	if traits_s != "":
		sections.append("[color=#ecd69f][b][i]%s[/i][/b][/color]" % traits_s)

	var stats_s: String = card_stats_bbcode(definition_id, back_face, icon_size)
	if stats_s != "":
		sections.append("[color=#e8e4d8]%s[/color]" % stats_s)

	var body_px: int = maxi(14, icon_size - 1)
	var flavor_px: int = maxi(14, body_px - 1)
	var fs_up: String = CardFonts.body_dot_font_path(body_px, false)
	var fs_it: String = CardFonts.body_dot_font_path(flavor_px, true)

	var raw_body: String = CardTextCatalog.display_text(StringName(definition_id), back_face)
	if raw_body != "":
		sections.append(CardTextCatalog.to_bbcode(raw_body, icon_size, true, fs_up, fs_it, false))

	var raw_flavor: String = CardTextCatalog.display_flavor(StringName(definition_id), back_face)
	if raw_flavor != "":
		sections.append("[color=#b2aba0][i]%s[/i][/color]" % CardTextCatalog.to_bbcode(raw_flavor, maxi(14, icon_size - 1), true, fs_up, fs_it, true))

	return "\n".join(sections)


static func card_cost(definition_id: String) -> int:
	var info: Dictionary = card_info(definition_id)
	return int(info.get("cost", -1))


static func card_hand_corner_badge(definition_id: String, raw_type: String = "") -> String:
	var cost: int = card_cost(definition_id)
	if cost >= 0:
		return "%d 费" % cost
	var type_lbl: String = card_type_label(definition_id, raw_type)
	if raw_type == "skill" or type_lbl == "技能":
		return "技能"
	return type_lbl if type_lbl != "" else "卡牌"


static func card_shroud(definition_id: String) -> int:
	var info: Dictionary = card_info(definition_id)
	return int(info.get("shroud", -1))


static func card_health(definition_id: String) -> int:
	var info: Dictionary = card_info(definition_id)
	return int(info.get("health", 0))


static func card_sanity(definition_id: String) -> int:
	var info: Dictionary = card_info(definition_id)
	return int(info.get("sanity", 0))


static func doom_threshold(definition_id: String) -> int:
	var info: Dictionary = card_info(definition_id)
	return int(info.get("doom_threshold", 0))


static func clue_threshold(definition_id: String) -> int:
	var info: Dictionary = card_info(definition_id)
	return int(info.get("clue_threshold", -1))


static func _skill_icons_for(definition_id: String) -> Dictionary:
	_ensure_core_loaded()
	if _core_skill_icons.has(definition_id):
		return _core_skill_icons[definition_id] as Dictionary
	if CARD_SKILL_ICONS.has(definition_id):
		return CARD_SKILL_ICONS[definition_id] as Dictionary
	return {}


static func card_skill_icon_breakdown(definition_id: String, skill: String) -> Dictionary:
	var entry: Dictionary = _skill_icons_for(definition_id)
	if entry.is_empty():
		return {"matching": 0, "wild": 0, "total": 0}
	var matching: int = int(entry.get(skill, 0))
	var wild: int = int(entry.get("wild", 0))
	return {"matching": matching, "wild": wild, "total": matching + wild}


static func card_skill_icon_bonus(definition_id: String, skill: String) -> int:
	var bd: Dictionary = card_skill_icon_breakdown(definition_id, skill)
	return int(bd.get("total", 0))


static func format_skill_icons_bb(skill: String, matching: int, wild: int, icon_px: int = 16) -> String:
	var out: String = ""
	for _i: int in range(matching):
		out += ArkhamIcons.bb(skill, icon_px)
	for _j: int in range(wild):
		out += ArkhamIcons.bb("wild", icon_px)
	return out


static func format_skill_icons_tags(skill: String, matching: int, wild: int) -> String:
	var out: String = ""
	for _i: int in range(matching):
		out += "[%s]" % skill
	for _j: int in range(wild):
		out += "[wild]"
	return out


static func chaos_token_meta(token_str: String) -> Dictionary:
	match token_str:
		"elder_sign", "eldersign":
			return {"glyph": ArkhamIcons.glyph("elder_sign"), "use_icon_font": true, "name": "旧印", "bg": Color(0.14, 0.42, 0.56), "border": Color(0.46, 0.88, 0.96)}
		"auto_fail", "autofail":
			return {"glyph": ArkhamIcons.glyph("auto_fail"), "use_icon_font": true, "name": "自动失败", "bg": Color(0.58, 0.10, 0.12), "border": Color(0.98, 0.34, 0.30)}
		"skull":
			return {"glyph": ArkhamIcons.glyph("skull"), "use_icon_font": true, "name": "骷髅", "bg": Color(0.32, 0.22, 0.28), "border": Color(0.86, 0.64, 0.72)}
		"cultist":
			return {"glyph": ArkhamIcons.glyph("cultist"), "use_icon_font": true, "name": "异教徒", "bg": Color(0.16, 0.32, 0.24), "border": Color(0.48, 0.84, 0.62)}
		"tablet":
			return {"glyph": ArkhamIcons.glyph("tablet"), "use_icon_font": true, "name": "石板", "bg": Color(0.26, 0.28, 0.38), "border": Color(0.68, 0.72, 0.90)}
		"elder_thing":
			return {"glyph": ArkhamIcons.glyph("elder_thing"), "use_icon_font": true, "name": "古神", "bg": Color(0.34, 0.22, 0.44), "border": Color(0.80, 0.56, 0.94)}
		"bless":
			return {"glyph": ArkhamIcons.glyph("bless"), "use_icon_font": true, "name": "祝福", "bg": Color(0.42, 0.34, 0.12), "border": Color(0.96, 0.84, 0.44)}
		"curse":
			return {"glyph": ArkhamIcons.glyph("curse"), "use_icon_font": true, "name": "诅咒", "bg": Color(0.28, 0.14, 0.34), "border": Color(0.76, 0.46, 0.90)}
		"frost":
			return {"glyph": ArkhamIcons.glyph("frost"), "use_icon_font": true, "name": "寒霜", "bg": Color(0.14, 0.28, 0.42), "border": Color(0.56, 0.84, 0.98)}
		"+1", "1":
			return {"glyph": "+1", "use_icon_font": false, "name": "+1", "bg": Color(0.18, 0.38, 0.24), "border": Color(0.54, 0.90, 0.64)}
		"0":
			return {"glyph": "0", "use_icon_font": false, "name": "0", "bg": Color(0.24, 0.27, 0.32), "border": Color(0.72, 0.76, 0.82)}
		_:
			return {"glyph": token_str, "use_icon_font": false, "name": token_str, "bg": Color(0.26, 0.20, 0.18), "border": Color(0.78, 0.60, 0.42)}


static func skill_zh(skill: String) -> String:
	match skill:
		"willpower":
			return "意志"
		"intellect":
			return "智力"
		"combat":
			return "战斗"
		"agility":
			return "敏捷"
		_:
			return skill


static func zone_label(zone: String) -> String:
	if ZONE_LABELS.has(zone):
		return str(ZONE_LABELS[zone])
	return zone if zone != "" else "未知区域"


static func prompt_label(prompt: String) -> String:
	if PROMPT_LABELS.has(prompt):
		return str(PROMPT_LABELS[prompt])
	if prompt.begins_with("response_window:"):
		var timing: String = prompt.trim_prefix("response_window:")
		return "时点响应 · %s" % timing_label(timing)
	if prompt.begins_with("player_window:"):
		return "玩家窗口 · %s" % prompt.trim_prefix("player_window:")
	if prompt.begins_with("path_choice:"):
		return "选择打出路径 · %s" % prompt.trim_prefix("path_choice:")
	if prompt == "search_pick":
		return "检索牌库 · 请选择卡牌"
	if prompt == "chaos_pick_resolve":
		return "选择要结算的混乱标记"
	if prompt == "cancel_shares":
		return "选择要取消的伤害 / 恐惧点数"
	if prompt == "clue_shares":
		return "分配要发现 / 花费的线索"
	if prompt.begins_with("reorder_deck:"):
		var pos_lbl: String = prompt.trim_prefix("reorder_deck:pos_")
		return "重排牌库顶顺序 · 第 %s 张" % pos_lbl
	if prompt.begins_with("encounter_reveal:"):
		return "遭遇牌揭示"
	if prompt.begins_with("phase_banner:"):
		var parts: PackedStringArray = prompt.split(":")
		var pk: String = parts[1] if parts.size() >= 2 else ""
		match pk:
			"ENEMY":
				return "阶段切换 · 敌军阶段"
			"UPKEEP":
				return "阶段切换 · 补给阶段"
			"MYTHOS":
				return "阶段切换 · 神话阶段"
			"INVESTIGATION":
				return "阶段切换 · 调查阶段"
			_:
				return "阶段切换"
	return prompt


static func timing_label(raw: String) -> String:
	match raw:
		"when_seq.skill_test_determine_success":
			return "即将判定技能检定结果时"
		"after_seq.skill_test_determine_success":
			return "判定技能检定结果后"
		"after_seq.skill_test_apply_results":
			return "结算技能检定效果后"
		"after_seq.effect.defeat":
			return "击败敌人后"
		"when_seq.effect.discover_clue":
			return "即将发现线索时"
		"after_seq.effect.discover_clue":
			return "发现线索后"
		"when_seq.effect.deal":
			return "即将承受伤害 / 恐惧时"
		"after_seq.effect.deal":
			return "承受伤害 / 恐惧后"
		"when_seq.enemy.attack":
			return "敌人即将发起攻击时"
		"after_seq.enemy.attack":
			return "敌人攻击结算后"
		"after_seq.effect.evade":
			return "躲避敌人后"
		"after_seq.effect.move":
			return "移动完成后"
		"when_seq.initiation":
			return "即将发起能力 / 打出卡牌时"
		"after_seq.initiation":
			return "发起能力 / 打出卡牌后"
		"when_seq.chaos.reveal":
			return "即将揭示混乱标记时"
		"after_seq.chaos.reveal":
			return "揭示混乱标记后"
		"st2_free_window":
			return "检定快速能力窗口"
		"when_move_card":
			return "敌人即将进入你所在地点时"
		"after_seq.investigation_turn_begins":
			return "调查员回合开始后"
		"after_seq.mythos_phase_begins", "after_seq.investigation_phase_begins", "after_seq.enemy_phase_begins", "after_seq.upkeep_phase_begins":
			return "阶段开始后"
		_:
			return raw


static func option_label(option_id: String, fallback_label: String = "") -> String:
	if OPTION_LABELS.has(option_id):
		return str(OPTION_LABELS[option_id])
	return fallback_label if fallback_label != "" else option_id


static func difficulty_desc(option_id: String) -> String:
	return str(DIFFICULTY_DESCS.get(option_id, ""))


static func ability_label(ability_id: String, card_id: String, view_state: Dictionary, fallback_label: String = "") -> String:
	if ability_id == "action:investigate" and card_id != "":
		return "调查 · %s" % entity_title(card_id, view_state)
	if ability_id == "action:move" and card_id != "":
		return "移动至 · %s" % entity_title(card_id, view_state)
	if ability_id == "action:fight" and card_id != "":
		return "攻击 · %s" % entity_title(card_id, view_state)
	if ability_id == "action:evade" and card_id != "":
		return "躲避 · %s" % entity_title(card_id, view_state)
	if ability_id == "action:engage" and card_id != "":
		return "交战 · %s" % entity_title(card_id, view_state)
	if ability_id.begins_with("play_asset:"):
		var code: String = ability_id.trim_prefix("play_asset:")
		return "打出支援 · %s" % card_title(code, card_id)
	if ABILITY_LABELS.has(ability_id):
		return str(ABILITY_LABELS[ability_id])
	if fallback_label != "":
		return fallback_label
	return ability_id


static func resource_label(kind: String) -> String:
	if RESOURCE_LABELS.has(kind):
		return str(RESOURCE_LABELS[kind])
	return kind


static func entity_title(entity_id: String, view_state: Dictionary) -> String:
	var cards_var: Variant = view_state.get("cards", {})
	if cards_var is Dictionary:
		var cards_dict: Dictionary = cards_var as Dictionary
		if cards_dict.has(entity_id):
			var c_var: Variant = cards_dict[entity_id]
			if c_var is Dictionary:
				var c: Dictionary = c_var as Dictionary
				var def_id: String = str(c.get("definition_id", ""))
				return card_title(def_id, entity_id)
	return entity_id


static func entry_kind_label(kind: String) -> String:
	match kind:
		"basic_action":
			return "基础行动"
		"action":
			return "行动"
		"play":
			return "打出"
		"free":
			return "免费"
		"reaction":
			return "反应"
		"forced":
			return "强制"
		"commit":
			return "投入"
		_:
			return kind


static func disabled_reason_label(reason: String) -> String:
	match reason:
		"no_actions_remaining":
			return "行动点已用尽"
		"no_connected_locations":
			return "当前地点无相连通道"
		"not_enough_resources":
			return "资源不足"
		"dissonant_voices":
			return "受「刺耳之声」封印"
		"forbid_play_asset_or_event":
			return "禁止打出支援/事件"
		"forbid_move_into":
			return "屏障封锁：不可进入"
		"forbid_investigate":
			return "被封锁：不可调查"
		"no_ammo":
			return "无子弹"
		"cannot_pay_cost":
			return "无法支付费用"
		"effect_no_change":
			return "效果无法改变局势"
		"no_enemy_here":
			return "本地点无敌人"
		"condition_not_met":
			return "条件未满足"
		"limit_reached":
			return "本轮次数已用尽"
		"disabled":
			return "暂不可用"
		_:
			return reason
