class_name TabletopCatalog
extends RefCounted

## 正式牌桌展示字典：统一映射卡码、双面/横竖排、属性、区域、混乱标记、交互提示与能力文案。
## 优先覆盖《狂热之夜》第一关《聚集》（011xx / 015xx），其余回退到 CardTextCatalog（2026 核心 12xxx）。

const NOTZ_CARDS: Dictionary = {
	"01104": {
		"title": "聚集（剧本参考卡）",
		"en": "The Gathering",
		"type": "剧本参考",
		"double_sided": true,
		"landscape": false,
		"accent": Color(0.55, 0.44, 0.78),
		"text": "标准面：\n[skull] -X（X 为你所在地点食尸鬼敌人数量）。\n[cultist] -1，若检定失败，受到 1 点恐惧。\n[tablet] -2，若你所在地点有食尸鬼敌人，受到 1 点伤害。",
		"back_text": "困难 / 专家面：更高惩罚与额外食尸鬼效果。",
	},
	"01105": {
		"title": "密谋 1a · 怎么回事？",
		"en": "What's Going On?!",
		"type": "密谋",
		"double_sided": true,
		"landscape": true,
		"doom_threshold": 3,
		"accent": Color(0.76, 0.30, 0.44),
		"text": "毁灭阈值：3。\n推进（1b）时选择一项：\n• 所有调查员随机弃置 1 张手牌；\n• 或调查员队长承受 2 点恐惧。",
		"back_text": "1b · 时光流逝：房门消失，客厅传来诡异的吟唱与刨土声。",
	},
	"01106": {
		"title": "密谋 2a · 食尸鬼崛起",
		"en": "Rise of the Ghouls",
		"type": "密谋",
		"double_sided": true,
		"landscape": true,
		"doom_threshold": 7,
		"accent": Color(0.76, 0.30, 0.44),
		"text": "毁灭阈值：7。\n推进（2b）时从遭遇牌堆/弃牌堆搜寻并生成一名食尸鬼敌人。",
		"back_text": "2b · 地底回声：成群食尸鬼破土而出。",
	},
	"01107": {
		"title": "密谋 3a · 它们出没了！",
		"en": "They're Getting Out!",
		"type": "密谋",
		"double_sided": true,
		"landscape": true,
		"doom_threshold": 10,
		"accent": Color(0.84, 0.24, 0.32),
		"text": "毁灭阈值：10。\n每回合结束持续滋生食尸鬼威胁；达到阈值触发失败结局（R3）。",
		"back_text": "3b · 食尸鬼涌入阿卡姆街道。",
	},
	"01108": {
		"title": "场景 1a · 受困",
		"en": "Trapped",
		"type": "场景",
		"double_sided": true,
		"landscape": true,
		"clue_threshold": 2,
		"accent": Color(0.28, 0.66, 0.86),
		"text": "线索目标：2（单人）。\n推进（1b）：将置于一旁的走廊、阁楼、地下室、客厅放入场面，所有调查员移至走廊，并将书房移出游戏。",
		"back_text": "1b · 地板上的暗门：掀开地毯，跃入泥泞走廊。",
	},
	"01109": {
		"title": "场景 2a · 屏障",
		"en": "The Barrier",
		"type": "场景",
		"double_sided": true,
		"landscape": true,
		"clue_threshold": 3,
		"accent": Color(0.28, 0.66, 0.86),
		"text": "线索目标：3（单人）。\n推进（2b）：揭示客厅、在客厅放置丽塔·钱特勒、在走廊生成食尸鬼祭司！",
		"back_text": "2b · 破碎的封印：客厅门轰然开启，丽塔警告你食尸鬼祭司正在逼近。",
	},
	"01110": {
		"title": "场景 3a · 你做了什么？",
		"en": "What Have You Done?",
		"type": "场景",
		"double_sided": true,
		"landscape": true,
		"clue_threshold": -1,
		"accent": Color(0.92, 0.72, 0.32),
		"text": "目标：击败食尸鬼祭司后立即推进。\n推进（3b）时决定是否听从丽塔烧毁房屋（结局 R1 / R2）。",
		"back_text": "3b · 抉择时刻：付之一炬，还是保留诡异宅邸？",
	},
	"01111": {
		"title": "书房",
		"en": "Study",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 2,
		"printed_clues": 2,
		"accent": Color(0.74, 0.58, 0.34),
		"text": "隐蔽值 2 · 初始线索 2。\n书房的房门已经凭空消失，你必须寻找线索脱离此处。",
		"back_text": "未揭示面：桌上堆满阿卡姆离奇失踪案的剪报与笔录。",
	},
	"01112": {
		"title": "走廊",
		"en": "Hallway",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 1,
		"printed_clues": 0,
		"accent": Color(0.56, 0.62, 0.74),
		"text": "隐蔽值 1 · 初始线索 0。\n连接阁楼、地下室与客厅的中央枢纽。",
		"back_text": "未揭示面：坠落泥泞走廊，木地板已化作湿冷泥土。",
	},
	"01113": {
		"title": "阁楼",
		"en": "Attic",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 1,
		"printed_clues": 2,
		"accent": Color(0.52, 0.44, 0.72),
		"text": "隐蔽值 1 · 初始线索 2 · 胜利 1。\n强制 —— 在你进入阁楼后：受到 1 点恐惧。",
		"back_text": "未揭示面：楼上传来令人作呕的血腥与腐臭气息。",
	},
	"01114": {
		"title": "地下室",
		"en": "Cellar",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 4,
		"printed_clues": 2,
		"accent": Color(0.68, 0.36, 0.30),
		"text": "隐蔽值 4 · 初始线索 2 · 胜利 1。\n强制 —— 在你进入地下室后：受到 1 点伤害。",
		"back_text": "未揭示面：漆黑的阶梯深处传来利爪抓挠声。",
	},
	"01115": {
		"title": "客厅",
		"en": "Parlor",
		"type": "地点",
		"double_sided": true,
		"landscape": false,
		"shroud": 2,
		"printed_clues": 0,
		"accent": Color(0.36, 0.70, 0.56),
		"text": "隐蔽值 2 · 初始线索 0。\n[action] 撤退（逃离宅邸）。\n[action] 与丽塔·钱特勒谈判（[intellect] 4），成功后控制丽塔。",
		"back_text": "未揭示面：被神秘屏障封锁的客厅。",
	},
	"01116": {
		"title": "食尸鬼祭司",
		"en": "Ghoul Priest",
		"type": "敌人 · 精英",
		"double_sided": false,
		"landscape": false,
		"fight": 4,
		"health": 5,
		"evade": 4,
		"enemy_damage": 2,
		"enemy_horror": 2,
		"accent": Color(0.92, 0.24, 0.24),
		"text": "食尸鬼 · 怪物 · 类人 · 精英。胜利 2。\n[combat] 4 / [health] 5 / [agility] 4 · 攻击 2[damage] 2[horror]。\n猎手，反击。击败它即可推进场景 3a！",
	},
	"01117": {
		"title": "丽塔·钱特勒",
		"en": "Lita Chantler",
		"type": "支援 · 剧情盟友",
		"double_sided": false,
		"landscape": false,
		"cost": 0,
		"health": 3,
		"sanity": 3,
		"accent": Color(0.88, 0.72, 0.36),
		"text": "[health] 3 / [sanity] 3。\n同地点的调查员攻击怪物敌人时 +1 [combat]；攻击命中时可额外造成 1 点伤害。",
	},
	"01118": {
		"title": "血肉吞噬者",
		"en": "Flesh-Eater",
		"type": "敌人 · 食尸鬼",
		"double_sided": false,
		"landscape": false,
		"fight": 4,
		"health": 4,
		"evade": 1,
		"enemy_damage": 1,
		"enemy_horror": 2,
		"accent": Color(0.82, 0.30, 0.26),
		"text": "生成 —— 已揭示的阁楼（若阁楼未揭示则弃置）。胜利 1。\n[combat] 4 / [health] 4 / [agility] 1 · 攻击 1[damage] 2[horror]。",
	},
	"01119": {
		"title": "寒冰食尸鬼",
		"en": "Icy Ghoul",
		"type": "敌人 · 食尸鬼",
		"double_sided": false,
		"landscape": false,
		"fight": 3,
		"health": 4,
		"evade": 4,
		"enemy_damage": 2,
		"enemy_horror": 1,
		"accent": Color(0.46, 0.68, 0.88),
		"text": "生成 —— 已揭示的地下室（若地下室未揭示则弃置）。胜利 1。\n[combat] 3 / [health] 4 / [agility] 4 · 攻击 2[damage] 1[horror]。",
	},
	"01159": {
		"title": "鼠群",
		"en": "Swarm of Rats",
		"type": "敌人 · 生物",
		"double_sided": false,
		"landscape": false,
		"fight": 1,
		"health": 1,
		"evade": 3,
		"enemy_damage": 1,
		"enemy_horror": 0,
		"accent": Color(0.68, 0.48, 0.34),
		"text": "猎手。\n[combat] 1 / [health] 1 / [agility] 3 · 攻击 1[damage]。",
	},
	"01160": {
		"title": "食尸鬼爪牙",
		"en": "Ghoul Minion",
		"type": "敌人 · 食尸鬼",
		"double_sided": false,
		"landscape": false,
		"fight": 2,
		"health": 2,
		"evade": 2,
		"enemy_damage": 1,
		"enemy_horror": 1,
		"accent": Color(0.80, 0.32, 0.28),
		"text": "[combat] 2 / [health] 2 / [agility] 2 · 攻击 1[damage] 1[horror]。",
	},
	"01161": {
		"title": "贪婪食尸鬼",
		"en": "Ravenous Ghoul",
		"type": "敌人 · 食尸鬼",
		"double_sided": false,
		"landscape": false,
		"fight": 3,
		"health": 3,
		"evade": 3,
		"enemy_damage": 1,
		"enemy_horror": 1,
		"accent": Color(0.84, 0.28, 0.26),
		"text": "[combat] 3 / [health] 3 / [agility] 3 · 攻击 1[damage] 1[horror]。",
	},
	"01162": {
		"title": "紧抓之手",
		"en": "Grasping Hands",
		"type": "诡计 · 遭遇",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.68, 0.26, 0.42),
		"text": "显现 —— 进行 [agility]（3）检定，每失败 1 点受到 1[damage]。",
	},
	"01163": {
		"title": "腐烂残骸",
		"en": "Rotting Remains",
		"type": "诡计 · 遭遇",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.58, 0.28, 0.68),
		"text": "显现 —— 进行 [willpower]（3）检定，每失败 1 点受到 1[horror]。",
	},
	"01164": {
		"title": "恐惧冰封",
		"en": "Frozen in Fear",
		"type": "诡计 · 恐怖",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.42, 0.62, 0.88),
		"text": "显现 —— 放入你的威胁区。\n你每回合首次执行移动、搏斗或躲避行动时，需额外消耗 1[action]。\n强制 —— 在你回合结束时：进行 [willpower]（3）检定，若成功则弃置本卡。",
	},
	"01165": {
		"title": "刺耳杂音",
		"en": "Dissonant Voices",
		"type": "诡计 · 恐怖",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.68, 0.34, 0.78),
		"text": "显现 —— 放入你的威胁区。\n你不能打出支援牌或事件牌。\n强制 —— 在本轮结束时：弃置本卡。",
	},
	"01166": {
		"title": "古老的邪恶",
		"en": "Ancient Evils",
		"type": "诡计 · 遭遇",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.72, 0.20, 0.34),
		"text": "显现 —— 在当前密谋上放置 1 个毁灭标记（若达到阈值将立即推进密谋）。",
	},
	"01167": {
		"title": "墓穴寒意",
		"en": "Crypt Chill",
		"type": "诡计 · 危机",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.36, 0.60, 0.76),
		"text": "显现 —— 进行 [willpower]（4）检定。若失败，你必须选择并弃置 1 张你控制的支援牌；若无法弃置，改为受到 2[damage]。",
	},
	"01168": {
		"title": "遮蔽浓雾",
		"en": "Obscuring Fog",
		"type": "诡计 · 危机",
		"double_sided": false,
		"landscape": false,
		"accent": Color(0.54, 0.60, 0.72),
		"text": "显现 —— 叠加到你所在地点（每个地点限 1 张）。\n叠加的地点 +2 隐蔽值。\n强制 —— 在叠加的地点调查成功后：弃置本卡。",
	},
	"01501": {
		"title": "罗兰·班克斯",
		"en": "Roland Banks",
		"type": "调查员 · 守卫者",
		"double_sided": true,
		"landscape": true,
		"health": 9,
		"sanity": 5,
		"willpower": 3,
		"intellect": 3,
		"combat": 4,
		"agility": 2,
		"accent": Color(0.28, 0.56, 0.86),
		"text": "[guardian] [willpower] 3 / [intellect] 3 / [combat] 4 / [agility] 2 · [health] 9 / [sanity] 5。\n[reaction]（每轮限一次）：在你击败一名敌人后，在你的地点发现 1 个线索。\n[elder_sign] +X（X 为你所在地点上的线索数）。",
		"back_text": "联邦探员：牌组构筑规则与背景故事。",
	},
	"01516": {
		"title": ".45 自动手枪",
		"en": ".45 Automatic",
		"type": "支援 · 武器",
		"double_sided": false,
		"landscape": false,
		"cost": 4,
		"accent": Color(0.28, 0.56, 0.86),
		"text": "费用 4 · 道具 · 武器 · 枪械 · 使用（4 发弹药）。\n[action] 花费 1 弹药进行攻击，本次攻击 +1 [combat] 且额外造成 +1 伤害。",
	},
	"01521": {
		"title": "看门狗",
		"en": "Guard Dog",
		"type": "支援 · 盟友",
		"double_sided": false,
		"landscape": false,
		"cost": 3,
		"health": 3,
		"sanity": 1,
		"accent": Color(0.28, 0.56, 0.86),
		"text": "费用 3 · 盟友 · 生物 · [health] 3 / [sanity] 1。\n[reaction] 因敌人攻击将伤害分配到看门狗时，对该敌人造成 1 点伤害。",
	},
	"01522": {
		"title": "证据！",
		"en": "Evidence!",
		"type": "事件 · 快速",
		"double_sided": false,
		"landscape": false,
		"cost": 1,
		"accent": Color(0.28, 0.56, 0.86),
		"text": "费用 1 · [fast] 快速。在你击败一名敌人后打出：在你的地点发现 1 个线索。",
	},
	"01525": {
		"title": "猛击",
		"en": "Vicious Blow",
		"type": "技能",
		"double_sided": false,
		"landscape": false,
		"cost": -1,
		"accent": Color(0.28, 0.56, 0.86),
		"text": "技能牌（投入 [combat] +1）。\n若本次战斗检定成功，攻击额外造成 +1 伤害。",
	},
	"01533": {
		"title": "米兰·克里斯托弗博士",
		"en": "Dr. Milan Christopher",
		"type": "支援 · 盟友",
		"double_sided": false,
		"landscape": false,
		"cost": 4,
		"health": 1,
		"sanity": 2,
		"accent": Color(0.86, 0.62, 0.22),
		"text": "费用 4 · 盟友 · 密斯卡托尼克 · [health] 1 / [sanity] 2。\n持续：你 +1 [intellect]。\n[reaction] 在你成功调查后，获得 1 点资源。",
	},
	"01537": {
		"title": "灵机一动",
		"en": "Working a Hunch",
		"type": "事件 · 快速",
		"double_sided": false,
		"landscape": false,
		"cost": 2,
		"accent": Color(0.86, 0.62, 0.22),
		"text": "费用 2 · [fast] 快速。仅限你的回合打出：在你的地点发现 1 个线索。",
	},
	"01539": {
		"title": "推理",
		"en": "Deduction",
		"type": "技能",
		"double_sided": false,
		"landscape": false,
		"cost": -1,
		"accent": Color(0.86, 0.62, 0.22),
		"text": "技能牌（投入 [intellect] +1）。\n若本次调查检定成功，在你的地点额外发现 1 个线索。",
	},
	"01564": {
		"title": "飞蛾扑火",
		"en": "Drawn to the Flame",
		"type": "事件",
		"double_sided": false,
		"landscape": false,
		"cost": 0,
		"accent": Color(0.62, 0.36, 0.82),
		"text": "费用 0。抽取遭遇牌堆顶部的 1 张卡牌，然后发现你所在地点的 2 个线索。",
	},
	"01588": {
		"title": "紧急储备",
		"en": "Emergency Cache",
		"type": "事件",
		"double_sided": false,
		"landscape": false,
		"cost": 0,
		"accent": Color(0.60, 0.62, 0.66),
		"text": "费用 0 · 补给。获得 3 点资源。",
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
	"investigator_deck": "玩家牌堆",
	"investigator_discard": "玩家弃牌堆",
	"encounter_deck": "遭遇牌堆",
	"encounter_discard": "遭遇弃牌堆",
	"limbo": "结算中",
	"transit": "过渡区",
}

const PROMPT_LABELS: Dictionary = {
	"picked_difficulty": "选择战役难度 · 组装混乱袋",
	"agenda_choice": "密谋 1a 推进抉择",
	"res_choice": "场景 3a · 最终抉择",
	"assign_horror": "分配恐惧",
	"assign_damage": "分配伤害",
	"deal_shares": "分配伤害 / 恐惧",
	"clue_shares": "分摊线索",
	"pay_contrib": "共付资源分摊",
	"slot_exact_cover": "槽位超占 · 选择弃置支援",
	"mulligan_cards": "起始手牌调度（Mulligan）",
	"commit_cards": "技能检定 · 投入手牌（ST.2）",
	"picked_enemy": "选择目标敌人",
	"picked_asset": "墓穴寒意 · 选择弃置的支援",
	"advance_choice": "场景推进确认",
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
	"01533:reaction:0": "米兰博士 [反应] · 成功调查后获得 1 资源",
	"01501:reaction:0": "罗兰·班克斯 [反应] · 击败敌人后发现 1 线索",
	"01521:reaction:0": "看门狗 [反应] · 受击时反击 1 点伤害",
	"01522:play:0": "证据！[快速] · 击败敌人后发现 1 线索",
	"01588:play:0": "紧急储备 · 获得 3 点资源",
	"01537:play:0": "灵机一动 [快速] · 发现 1 个线索",
	"action:investigate": "调查当前地点",
	"action:move": "移动至相邻地点",
	"action:move_blocked": "移动（受困：先推进场景 1a）",
	"action:fight": "攻击当前地点敌人",
	"action:evade": "躲避交战敌人",
	"action:engage": "与敌人交战",
	"action:advance_act": "推进当前场景",
	"action:advance_01108": "推进场景 1a · 受困（花费 2 线索）",
	"action:advance_01109": "推进场景 2a · 屏障（花费 3 线索）",
	"01516:action:0": ".45 自动手枪 · 消耗 1 弹药射击（+1战力/+1伤）",
	"01115:action:0": "客厅 [行动] · 撤退逃离",
	"01115:action:1": "客厅 [谈判] · 与丽塔·钱特勒谈判（智力 4）",
	"01564:play:0": "飞蛾扑火 · 抽 1 遭遇并发现 2 线索",
	"action:draw": "抽取 1 张卡牌",
	"action:gain_resource": "获得 1 点资源",
	"action:end_turn": "放弃剩余行动 · 结束回合",
}

const RESOURCE_LABELS: Dictionary = {
	"damage": "伤害",
	"horror": "恐惧",
	"clue": "线索",
	"clue_shares": "线索",
	"resource": "资源",
	"ammo": "弹药",
	"doom": "毁灭",
	"cancel_damage_horror": "取消伤害/恐惧",
}


static func card_info(definition_id: String) -> Dictionary:
	if NOTZ_CARDS.has(definition_id):
		return NOTZ_CARDS[definition_id] as Dictionary
	return {}


static func is_landscape(definition_id: String) -> bool:
	var info: Dictionary = card_info(definition_id)
	return bool(info.get("landscape", false))


static func is_double_sided(definition_id: String) -> bool:
	var info: Dictionary = card_info(definition_id)
	return bool(info.get("double_sided", false))


static func card_accent(definition_id: String) -> Color:
	var info: Dictionary = card_info(definition_id)
	if info.has("accent"):
		return info["accent"] as Color
	return Color(0.58, 0.50, 0.36)


static func card_title(definition_id: String, fallback_id: String = "") -> String:
	if NOTZ_CARDS.has(definition_id):
		var entry: Dictionary = NOTZ_CARDS[definition_id] as Dictionary
		return str(entry.get("title", definition_id))
	if definition_id != "":
		var zh_title: String = CardTextCatalog.display_title(StringName(definition_id))
		if zh_title != "" and zh_title != definition_id:
			return zh_title
	return fallback_id if fallback_id != "" else definition_id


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


static func card_text(definition_id: String, back_face: bool = false) -> String:
	if NOTZ_CARDS.has(definition_id):
		var entry: Dictionary = NOTZ_CARDS[definition_id] as Dictionary
		var raw_txt: String = str(entry["back_text"]) if (back_face and entry.has("back_text")) else str(entry.get("text", ""))
		return ArkhamIcons.format_bbcode(raw_txt, 14)
	if definition_id != "":
		return CardTextCatalog.to_bbcode(CardTextCatalog.display_text(StringName(definition_id), back_face))
	return ""


static func card_cost(definition_id: String) -> int:
	var info: Dictionary = card_info(definition_id)
	return int(info.get("cost", -1))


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


static func card_skill_icon_bonus(definition_id: String, skill: String) -> int:
	var icons: Dictionary = {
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
	if not icons.has(definition_id):
		return 1
	var entry: Dictionary = icons[definition_id] as Dictionary
	return int(entry.get(skill, 0)) + int(entry.get("wild", 0))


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
			return "战力"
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
	return prompt


static func timing_label(raw: String) -> String:
	match raw:
		"after_seq.skill_test_determine_success":
			return "技能检定成功后"
		"after_seq.effect.defeat":
			return "击败敌人后"
		"when_seq.effect.deal":
			return "即将承受伤害/恐惧"
		"after_seq.effect.move":
			return "移动完成后"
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
			return "受「刺耳杂音」封印"
		"forbid_play_asset_or_event":
			return "禁止打出支援/事件"
		"forbid_move_into":
			return "屏障封锁：不可进入"
		"forbid_investigate":
			return "被封锁：不可调查"
		"no_ammo":
			return "无弹药"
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
