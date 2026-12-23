class_name AhcEnums
extends RefCounted

## Central enums for Domain / Rules layers (see docs/design/).

enum EntityKind {
	INVESTIGATOR,
	PLAYER_CARD,
	ENEMY,
	LOCATION,
	ACT,
	AGENDA,
	ATTACHMENT,
	SCENARIO_REFERENCE,
	STORY,
}

enum Zone {
	DECK,
	HAND,
	DISCARD,
	SET_ASIDE,
	REMOVED_FROM_GAME,
	VICTORY_DISPLAY,
	PLAY_AREA,
	THREAT_AREA,
	LOCATION_AREA,
	ATTACHED,
	CURRENT_ACT,
	CURRENT_AGENDA,
	SCENARIO_REFERENCE,
	LIMBO,
	## 入手 / 抽牌过渡区：已离原区域，显现与可见性处理后再进 HAND 或 LIMBO。
	TRANSIT,
}

enum CardFace { A, B }

## 卡背类型（无文本背面图案 / 牌库外观）。**仅**此用途；≠ 正面 cardtype；≠ CardFace A/B。
enum CardBackKind { PLAYER, ENCOUNTER }

enum SkillType { WILLPOWER, INTELLECT, COMBAT, AGILITY }

enum ChaosTokenKind {
	NUMERIC,
	SKULL,
	CULTIST,
	TABLET,
	ELDER_THING,
	ELDER_SIGN,
	AUTO_FAIL,
	AUTO_SUCCESS,
	BLESS,
	CURSE,
	FROST,
	CAMPAIGN_CUSTOM,
}

enum ActionType {
	DRAW,
	RESOURCE,
	ACTIVATE,
	PLAY,
	MOVE,
	INVESTIGATE,
	ENGAGE,
	EVADE,
	FIGHT,
	PARLEY,
	RESIGN,
}

enum AttackKind { PHASE, OPPORTUNITY, RETALIATE, ALERT }

enum EffectOp {
	DEAL_DAMAGE,
	DEAL_HORROR,
	DEAL_DIRECT_DAMAGE,
	DEAL_DIRECT_HORROR,
	HEAL,
	TRANSFER_AFFLICTION,
	DISCOVER_CLUE,
	PLACE_CLUE,
	SPEND_CLUE,
	GAIN_RESOURCE,
	SPEND_RESOURCE,
	DRAW_CARDS,
	DISCARD_CARDS,
	MOVE_INVESTIGATOR,
	MOVE_ENEMY,
	SPAWN_ENEMY,
	ENGAGE,
	DISENGAGE,
	EVADE_AUTO,
	DEFEAT,
	EXHAUST,
	READY,
	ATTACH,
	ADVANCE_ACT,
	ADVANCE_AGENDA,
	PLACE_DOOM,
	REMOVE_DOOM,
	SEARCH_DECK,
	SHUFFLE,
	EXILE,
	CUSTOM,
}

enum FrameworkStep {
	SETUP_01_CHOOSE_INVESTIGATORS,
	SETUP_02_APPLY_TRAUMA,
	SETUP_03_CHOOSE_LEAD_INVESTIGATOR,
	SETUP_04_SHUFFLE_INVESTIGATOR_DECKS,
	SETUP_05_ASSEMBLE_TOKEN_POOL,
	SETUP_06_ASSEMBLE_CHAOS_BAG,
	SETUP_07_STARTING_RESOURCES,
	SETUP_08_OPENING_HANDS_MULLIGAN,
	SETUP_09_READ_SCENARIO_INTRO,
	SETUP_10_SCENARIO_SETUP,
	SETUP_11_SET_AGENDA_DECK,
	SETUP_12_SET_ACT_DECK,
	SETUP_13_PLACE_SCENARIO_REFERENCE,
	SETUP_14_GAME_BEGINS_ABOUT,
	MYTHOS_1_1_PHASE_BEGINS,
	MYTHOS_1_2_PLACE_DOOM,
	MYTHOS_1_3_CHECK_DOOM_THRESHOLD,
	MYTHOS_1_4_DRAW_ENCOUNTER_EACH,
	MYTHOS_1_5_PHASE_ENDS,
	INV_2_1_PHASE_BEGINS,
	INV_2_2_TURN_BEGINS,
	INV_2_2_1_TAKE_ACTION,
	INV_2_2_2_TURN_ENDS,
	INV_2_3_PHASE_ENDS,
	ENEMY_3_1_PHASE_BEGINS,
	ENEMY_3_2_HUNTER_PATROL_MOVE,
	ENEMY_3_3_ENGAGED_ATTACKS,
	ENEMY_3_4_PHASE_ENDS,
	UPKEEP_4_1_PHASE_BEGINS,
	UPKEEP_4_2_FLIP_MINI_CARDS,
	UPKEEP_4_3_READY_EXHAUSTED,
	UPKEEP_4_4_DRAW_AND_RESOURCE,
	UPKEEP_4_5_CHECK_HAND_SIZE,
	UPKEEP_4_6_PHASE_ENDS,
	SCENARIO_RESOLUTION,
	GAME_OVER,
}

enum SkillTestStep {
	ST_1_BEGIN,
	ST_2_COMMIT,
	ST_3_REVEAL,
	ST_4_SYMBOL,
	ST_5_CALCULATE,
	ST_6_RESOLVE_RESULT,
	ST_7_APPLY,
	ST_8_END,
}

enum InitiationStep {
	INIT_PRE_RESTRICTIONS,
	INIT_1_APPLY_MODIFIERS,
	INIT_2_PAY_COSTS,
	INIT_2B_AOO,
	INIT_3_COMMENCE,
	INIT_4_RESOLVE,
}

enum ChoiceKind {
	USE_ABILITY,
	OPTIONAL_EFFECT,
	ORDER_SIMULTANEOUS,
	PICK_TARGET,
	PICK_MULTI,
	PICK_OPTION,
	ASSIGN_DAMAGE,
	ASSIGN_HORROR,
	ASSIGN_AMOUNT,
	ORDER_CARDS,
	ORDER_PLAYER,
	ORDER_ATTACKS,
	PLAY_CARD,
	ACTIVATE_ABILITY,
	COMMIT_TO_TEST,
	PAY_COST,
	PAY_X,
	SEARCH_TAKE,
	DISCARD_SELECT,
	CHAOS_PICK,
	INSTEAD_PICK,
	CHOOSE_TRAUMA,
	SETUP_CHOICE,
	CAMPAIGN_DECISION,
	CONFIRM_STEP,
	SILVER_RULE,
	TIE_BREAK,
}

enum PlayerWindow {
	PW_MYTHOS_AFTER_BEGIN,
	PW_MYTHOS_AFTER_ENCOUNTER_DRAW,
	PW_MYTHOS_BEFORE_END,
	PW_INV_AFTER_PHASE_BEGIN,
	PW_INV_BEFORE_ACTION,
	PW_INV_AFTER_ACTION,
	PW_INV_BEFORE_TURN_END,
	PW_ENEMY_AFTER_MOVE,
	PW_ENEMY_BETWEEN_ATTACKS,
	PW_UPKEEP_AFTER_READY,
	PW_SKILL_TEST_AFTER_COMMIT,
	PW_SKILL_TEST_AFTER_REVEAL,
}

enum LogCategory {
	SYSTEM,
	FRAMEWORK,
	ACTION,
	ABILITY,
	SKILL_TEST,
	DAMAGE,
	CARD,
	SCENARIO,
}

enum FaceAudience { HIDDEN_ALL, CONTROLLER, ALL }

enum GrimRuleMode { AUTO_WORST, PAUSE_FOR_RULING, DISABLED }

## 电子版同级选择自动决策（16 §3.2）。FAVOR/DISFAVOR 价值评估后补。
enum AutoChoiceMode {
	ASK,
	REGISTRATION_ORDER,
	RANDOM,
}

## 可选响应入池偏好（16 §7.1.3）；Forced 不受影响。
enum AbilityResponseMode {
	ASK,
	AUTO_JOIN,
	AUTO_DECLINE,
}

enum EventRecordKind {
	FRAMEWORK_STEP,
	INITIATION_STEP,
	SKILL_TEST_STEP,
	EFFECT_APPLIED,
	COMPOSITION_STEP,
	SEQUENCE_STEP,
	SYSTEM,
	TURN_BEGIN,
	TURN_END,
	ACTION_SPEND,
	ACTION_SPEND_VOID,
	ACTION_GRANT,
	## 玩家交互（含 used_default）；见 16 §3 / Gate.ask。
	INTERACTION_CHOICE,
}

enum StatKey {
	TURN_ACTION_SPEND_COUNT,
	TURN_ACTION_SPEND_EMPTY,
}

enum StatCompareOp { EQ, GE, LE }

## 可听位置：WHEN = 同时（would/when/if/at/the first time）；RESOLVE = 结算；AFTER = 后。
## IR `slot` / compiled `phase` 写 `simultaneous` / `resolve` / `after`。
## WOULD 仅兼容旧订阅；运行时并入同时拍，用语为 would。
enum SequencePhase { WOULD, WHEN, RESOLVE, AFTER }

enum PileKind {
	INV_DECK,
	INV_HAND,
	INV_DISCARD,
	INV_TRANSIT,
}

enum InsertMode { TOP, BOTTOM }

enum MarkerKind {
	DAMAGE,
	HORROR,
	DOOM,
	CLUE,
	RESOURCE,
	HORROR_TAKEN,
	POOL_DAMAGE,
	POOL_HORROR,
	POOL_CLUE,
	POOL_RESOURCE,
}

enum BearerKind { CARD, INVESTIGATOR, LOCATION, AGENDA, GLOBAL }

enum AtomOp { MOVE_CARD, TRANSFER_MARKER, REVEAL_CARD, SET_FLAG, SET_REF }

enum FlagField { ELIMINATED, RESIGNED }

enum RestrictionKind {
	FORBID_DRAW,
	FORBID_PLAY,
	FORBID_TRIGGER,
	FORBID_COMMIT_TO_TEST,
	FORBID_LEAVE_HAND,
	## 限制类：卡面「This action does not provoke attacks of opportunity」。
	## 行动开始 Register；INIT_2B 由 AOO **原流程读取** 后自行分支（不跑借机）。
	## 不是 LISTENER，不是 Cancel/Ignore。
	SKIP_AOO,
	## 限制类：抑制 **自动交战**（Prey/Lead 选目标）。
	## 效果移入后仍会走到 auto-engage 入口；入口 **读取** 本限制后自行跳过。
	## 明示交战（seq.engage mode=effect）不受影响。
	SUPPRESS_AUTO_ENGAGE,
	## 交战状态（成对）：与威胁区场面脱钩。真实交战与「视为交战」均 Register 本 Buff。
	## 查询入口读本 Kind；**不是** Intent 拦截，也不是 LISTENER。
	ENGAGEMENT,
	## 交战期间不能发现线索（01121b Masked Hunter）。挂在 ENGAGEMENT 同 Register，脱离时卸。
	FORBID_DISCOVER_CLUE,
	## 交战期间不能花费线索（同上）。
	FORBID_SPEND_CLUE,
	## 冷漠（Aloof）：未交战时不能被 Fight。挂 WHILE_IN_PLAY；已交战则 Evaluator 放行。
	## 禁自动交战仍由 spawn / auto-engage 读拥有（Domain/keyword），不经本 Kind。
	FORBID_ATTACK,
	## 伤害/恐惧 Assign（分摊）约束：原流程（DamageAssigner）读取；非 LISTENER / Cancel。
	## payload 见 RestrictionPayload.assign_* + AssignConstraintOp。
	ASSIGN_CONSTRAINT,
}


## 分摊约束算子（挂在 RestrictionKind.ASSIGN_CONSTRAINT 上，可多条并存）。
enum AssignConstraintOp {
	## 扩大候选：04015 direct 可摊本卡；Bodyguard 可摊他人伤害。
	INCLUDE_CANDIDATE,
	## 优先填满本卡，才可摊到调查员卡（03109）。
	PRIOR_FILL,
	## 至少 N 点摊到本卡（09007；if_able）。
	MIN_TO_SUBJECT,
	## 匹配集合计至多 N 点（60232 trait:Miskatonic）。
	MAX_TO_MATCH,
	## 赋分摊容量：无印刷 health/sanity 亦可摊；有印刷则叠加（特殊 Buff）。
	GRANT_CAPACITY,
}


## 分摊约束适用的 direct 范围。
enum AssignDirectScope {
	NON_DIRECT,
	DIRECT,
	BOTH,
}

enum BuffType { MODIFIER, RESTRICTION, LISTENER, KEYWORD }

enum CompositionNodeKind { SEQ, ATOM, REGISTER, IF, CHOICE, OPTIONAL, REPEAT, FOR_EACH }

enum LifetimeKind {
	WHILE_IN_PLAY,
	DURATION,
	UNTIL_FIRED,
	WHILE_ENCOUNTER_FRAME,
	WHILE_DRAWN_CARD_RESOLVING,
	WHILE_HIDDEN_IN_HAND,
	WHILE_IN_HAND,
	WHILE_IN_DECK,
	WHILE_SET_ASIDE,
}

enum DurationAnchorKind { THIS_TURN, THIS_PHASE, THIS_SKILL_TEST, THIS_ROUND }

enum StatRef {
	SKILL_WILLPOWER,
	SKILL_INTELLECT,
	SKILL_COMBAT,
	SKILL_AGILITY,
	## 无类型技能修正（似 wild）；ST.5 匹配任意技能检定。
	SKILL_ANY,
	## 调查难度（地点 shroud）；MOD-Q-SHROUD。
	SHROUD,
	## 敌人攻击伤害/恐惧印刷量（先修再造成）；MOD-Q-ENEMY-DAMAGE / HORROR。
	ENEMY_DAMAGE,
	ENEMY_HORROR,
	RESOURCE_GAIN_AMOUNT,
	INITIATION_RESOURCE_COST,
	INITIATION_ACTION_COST,
}

enum ModOp { ADD, SUB, MUL, DOUBLE, HALVE }

## MODIFIER：标量 NONE；域 B 效果量挂 AmountPlan.kind。
## 仅保留有消费式多腿场景的 kind（伤 / 发现）；不为对称预留 HORROR。
enum ModifierPlanKind {
	NONE,
	ATTACK_DAMAGE,
	DISCOVER,
}

## Plan 量修正：标量 SCALAR；域 B 效果量 Buff 标记 CONSUME_*（每条用一次）。
## 无名攻击/发现修正 **不含目标**；只改已定效果的量。物化见 AmountEffectShape。
enum ModifierApplyMode {
	SCALAR,
	## 域 B：本条修正消费一次。攻击/发现无名 +N → 改 Plan 攻击伤害（或发现）量。
	CONSUME_CHOOSE_ONE_LEG,
}

## 已定攻击/发现效果的物化形态（卡面写死；先于无名修正）。
## 无名 additional 只改「本次攻击伤害/发现量」数值，不带目标、不改 Assign 步骤。
enum AmountEffectShape {
	## 目标已定（单敌 / 03153 多腿）：攻击伤害量 = primary 腿；修正 += primary。
	DETERMINED,
	## 04305：效果已定（候选集已知）；`amount` = 攻击伤害量；修正 += amount；执行时再 Assign。
	ASSIGN,
}
