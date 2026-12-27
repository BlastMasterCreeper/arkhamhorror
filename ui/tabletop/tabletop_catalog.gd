class_name TabletopCatalog
extends RefCounted

## 正式牌桌展示字典：统一映射卡码、区域、交互提示、分支选项与能力 ID 到简中展示文本。
## 优先覆盖《狂热之夜》（修订核心 01xxx），其余回退到 CardTextCatalog（2026 核心 12xxx）。

const NOTZ_CARDS: Dictionary = {
	"01104": {
		"title": "聚集（剧本参考卡）",
		"type": "剧本参考",
		"text": "标准面：[skull] -X（X 为你所在地点食尸鬼敌人数量）。[cultist] -1，若检定失败受到 1 点恐惧。[tablet] -2，若你所在地点有食尸鬼敌人受到 1 点伤害。",
	},
	"01105": {
		"title": "密谋 1a · 怎么回事？",
		"type": "密谋",
		"text": "推进时选择一项：所有调查员随机弃置 1 张手牌；或调查员队长承受 2 点恐惧。",
	},
	"01106": {
		"title": "密谋 2a · 食尸鬼崛起",
		"type": "密谋",
		"text": "推进时从遭遇牌堆/弃牌堆搜寻并生成一名食尸鬼敌人。",
	},
	"01107": {
		"title": "密谋 3a · 它们出没了！",
		"type": "密谋",
		"text": "每回合结束时持续生成食尸鬼威胁；推进触发失败结局。",
	},
	"01108": {
		"title": "场景 1a · 受困",
		"type": "场景",
		"text": "推进：将置于一旁的走廊、阁楼、地下室、客厅放入场面，所有调查员移至走廊，并将书房移出游戏。",
	},
	"01109": {
		"title": "场景 2a · 屏障",
		"type": "场景",
		"text": "目标：回合结束时若调查员在走廊集齐足够线索，可推进场景。",
	},
	"01110": {
		"title": "场景 3a · 怎么回事？",
		"type": "场景",
		"text": "目标：食尸鬼祭司被击败后立即推进。推进时决定是否听从丽塔烧毁房屋（R1 / R2）。",
	},
	"01111": {
		"title": "书房",
		"type": "地点",
		"text": "起始地点。隐蔽值 2，初始线索 2。",
	},
	"01112": {
		"title": "走廊",
		"type": "地点",
		"text": "连接阁楼、地下室与客厅。隐蔽值 1。",
	},
	"01113": {
		"title": "阁楼",
		"type": "地点",
		"text": "强制 —— 在你进入阁楼后：受到 1 点恐惧。",
	},
	"01114": {
		"title": "地下室",
		"type": "地点",
		"text": "强制 —— 在你进入地下室后：受到 1 点伤害。",
	},
	"01115": {
		"title": "客厅",
		"type": "地点",
		"text": "行动：撤退。行动：与丽塔·钱特勒谈判（智力 4）。",
	},
	"01116": {
		"title": "食尸鬼祭司",
		"type": "敌人 · 精英",
		"text": "食尸鬼 · 怪物 · 类人。生命 5，胜利 2。猎手，反击。",
	},
	"01117": {
		"title": "丽塔·钱特勒",
		"type": "支援 · 剧情",
		"text": "同地点的调查员攻击怪物敌人时 +1 战力；攻击命中可额外造成 1 点伤害。",
	},
	"01118": {
		"title": "血肉吞噬者",
		"type": "敌人",
		"text": "生成 —— 已揭示的阁楼。",
	},
	"01160": {
		"title": "食尸鬼爪牙",
		"type": "敌人 · 食尸鬼",
		"text": "战力 2 / 生命 2 / 躲避 2 · 攻击 1 伤 1 恐。",
	},
	"01161": {
		"title": "贪婪食尸鬼",
		"type": "敌人 · 食尸鬼",
		"text": "战力 3 / 生命 3 / 躲避 3 · 攻击 1 伤 1 恐。",
	},
	"01162": {
		"title": "紧抓之手",
		"type": "诡计 · 遭遇",
		"text": "显现 —— 进行敏捷（3）检定，每失败 1 点受到 1 点伤害。",
	},
	"01163": {
		"title": "腐烂残骸",
		"type": "诡计 · 遭遇",
		"text": "显现 —— 进行意志（3）检定，每失败 1 点受到 1 点恐惧。",
	},
	"01166": {
		"title": "古老的邪恶",
		"type": "诡计 · 遭遇",
		"text": "显现 —— 在当前密谋上放置 1 个毁灭标记（若达阈值将立即推进密谋）。",
	},
	"01525": {
		"title": "猛击",
		"type": "技能",
		"text": "投入战斗检定：+1 战力（检定成功额外造成伤害）。",
	},
	"01538": {
		"title": "推理",
		"type": "技能",
		"text": "投入调查检定：+1 智力（检定成功额外发现线索）。",
	},
	"01501": {
		"title": "罗兰·班克斯",
		"type": "调查员 · 守卫者",
		"text": "意志 3 / 智力 3 / 战力 4 / 敏捷 2 · 生命 9 / 神智 5。\n反应（每轮限一次）：在你击败一名敌人后，在你的地点发现 1 个线索。\n旧印：+X（X 为你所在地点上的线索数）。",
	},
	"01516": {
		"title": ".45 自动手枪",
		"type": "支援 · 武器",
		"text": "使用（4 发弹药）。行动：花费 1 弹药进行攻击，本次攻击 +1 战力且 +1 伤害。",
	},
	"01521": {
		"title": "看门狗",
		"type": "支援 · 盟友",
		"text": "生命 3 / 神智 1。反应：因敌人攻击将伤害分配到看门狗时，对该敌人造成 1 点伤害。",
	},
	"01522": {
		"title": "证据！",
		"type": "事件 · 快速",
		"text": "快速。在你击败一名敌人后打出：在你的地点发现 1 个线索。",
	},
	"01533": {
		"title": "米兰·克里斯托弗博士",
		"type": "支援 · 盟友",
		"text": "生命 1 / 神智 2。你 +1 智力。\n反应：在你成功调查后，获得 1 点资源。",
	},
	"01537": {
		"title": "灵机一动",
		"type": "事件 · 快速",
		"text": "快速。仅限你的回合打出：在你的地点发现 1 个线索。",
	},
	"01564": {
		"title": "飞蛾扑火",
		"type": "事件",
		"text": "抽取遭遇牌堆顶部的 1 张卡牌，然后发现你所在地区的 2 个线索。",
	},
	"01588": {
		"title": "紧急储备",
		"type": "事件",
		"text": "获得 3 点资源。",
	},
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
	"investigator_deck": "牌堆",
	"investigator_discard": "弃牌堆",
	"encounter_deck": "遭遇牌堆",
	"encounter_discard": "遭遇弃牌堆",
	"limbo": "结算中",
	"transit": "过渡区",
}

const PROMPT_LABELS: Dictionary = {
	"picked_difficulty": "选择战役难度",
	"agenda_choice": "密谋 1a 推进抉择",
	"res_choice": "场景 3a 结局抉择",
	"assign_horror": "分配恐惧",
	"assign_damage": "分配伤害",
	"deal_shares": "分配伤害 / 恐惧",
	"clue_shares": "分摊线索",
	"pay_contrib": "共付资源分摊",
	"slot_exact_cover": "槽位超占：选择弃置的支援",
	"mulligan_cards": "起始手牌调度（Mulligan）：勾选需要重抽并洗回牌堆的手牌",
	"commit_cards": "技能检定（ST.2）：投入手牌提升技能值（每张 +1，可选）",
	"picked_enemy": "选择目标敌人",
	"upgrade_action": "幕间经验升级",
	"investigation_action_window": "调查阶段 · 行动窗",
}

const OPTION_LABELS: Dictionary = {
	"easy": "简单 (Easy)",
	"standard": "标准 (Standard)",
	"hard": "困难 (Hard)",
	"expert": "专家 (Expert)",
	"all_discard_random": "所有调查员随机弃置 1 张手牌",
	"lead_horror_2": "调查员队长承受 2 点恐惧",
	"R1": "结局 1 (R1) · 听从丽塔，烧毁房屋",
	"R2": "结局 2 (R2) · 拒绝烧毁房屋",
	"upgrade_deck": "消耗经验升级牌组",
	"done": "完成并进入下一剧本",
	"damage": "伤害",
	"horror": "恐惧",
	"physical": "肉体创伤",
	"mental": "精神创伤",
	"skip": "跳过",
}

const ABILITY_LABELS: Dictionary = {
	"01533:reaction:0": "米兰·克里斯托弗博士 [反应] · 调查成功获得 1 点资源",
	"01501:reaction:0": "罗兰·班克斯 [反应] · 击败敌人后在当前地点发现 1 个线索",
	"01521:reaction:0": "看门狗 [反应] · 受击时对攻击敌人造成 1 点伤害",
	"01522:play:0": "证据！[快速] · 击败敌人后发现 1 个线索",
	"01588:play:0": "打出 紧急储备 · 获得 3 点资源",
	"01537:play:0": "打出 灵机一动 [快速] · 发现 1 个线索",
	"action:investigate": "调查当前地点",
	"action:move": "移动至相邻地点",
	"action:move_blocked": "移动（受困：需先推进场景 1a 展开相连房间）",
	"action:fight": "攻击当前地点敌人",
	"action:evade": "躲避交战敌人",
	"action:engage": "与敌人交战",
	"action:advance_act": "推进当前场景",
	"action:advance_01108": "推进场景 1a · 受困（花费 2 线索，展开房屋）",
	"action:advance_01109": "推进场景 2a · 屏障（花费 3 线索，召唤祭司）",
	"01516:action:0": ".45 自动手枪 [行动] · 消耗 1 弹药攻击（+1战力/+1伤害）",
	"01115:action:0": "客厅 [行动] · 撤退",
	"01115:action:1": "客厅 [谈判] · 与丽塔·钱特勒谈判（智力 4）",
	"01564:play:0": "打出 飞蛾扑火 · 抽 1 张遭遇牌并发现 2 线索",
	"action:draw": "抽取 1 张卡牌",
	"action:gain_resource": "获得 1 点资源",
}

const RESOURCE_LABELS: Dictionary = {
	"damage": "伤害",
	"horror": "恐惧",
	"clue": "线索",
	"clue_shares": "线索",
	"resource": "资源",
	"ammo": "弹药",
	"cancel_damage_horror": "取消伤害/恐惧",
}


static func card_title(definition_id: String, fallback_id: String = "") -> String:
	if NOTZ_CARDS.has(definition_id):
		var entry: Dictionary = NOTZ_CARDS[definition_id] as Dictionary
		return str(entry.get("title", definition_id))
	if definition_id != "":
		var zh_title: String = CardTextCatalog.display_title(StringName(definition_id))
		if zh_title != "" and zh_title != definition_id:
			return zh_title
	return fallback_id if fallback_id != "" else definition_id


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


static func card_text(definition_id: String) -> String:
	if NOTZ_CARDS.has(definition_id):
		var entry: Dictionary = NOTZ_CARDS[definition_id] as Dictionary
		return str(entry.get("text", ""))
	if definition_id != "":
		return CardTextCatalog.to_bbcode(CardTextCatalog.display_text(StringName(definition_id), false))
	return ""


static func zone_label(zone: String) -> String:
	if ZONE_LABELS.has(zone):
		return str(ZONE_LABELS[zone])
	return zone if zone != "" else "未知区域"


static func prompt_label(prompt: String) -> String:
	if PROMPT_LABELS.has(prompt):
		return str(PROMPT_LABELS[prompt])
	if prompt.begins_with("response_window:"):
		var timing: String = prompt.trim_prefix("response_window:")
		return "时点响应窗 · %s" % timing_label(timing)
	if prompt.begins_with("player_window:"):
		return "玩家窗口 · %s" % prompt.trim_prefix("player_window:")
	return prompt


static func timing_label(raw: String) -> String:
	match raw:
		"after_seq.skill_test_determine_success":
			return "技能检定判定成功后"
		"after_seq.effect.defeat":
			return "卡牌被击败后"
		"when_seq.effect.deal":
			return "伤害/恐惧将承时"
		"after_seq.effect.move":
			return "移动完成后"
		_:
			return raw


static func option_label(option_id: String, fallback_label: String = "") -> String:
	if OPTION_LABELS.has(option_id):
		return str(OPTION_LABELS[option_id])
	return fallback_label if fallback_label != "" else option_id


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
			return "行动能力"
		"play":
			return "打出卡牌"
		"free":
			return "免费能力"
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
		"no_ammo":
			return "无弹药"
		"no_enemy_here":
			return "本地点无敌人"
		"condition_not_met":
			return "条件未满足"
		"limit_reached":
			return "次数已达上限"
		"disabled":
			return "已禁用"
		_:
			return reason
