class_name SkillTestContext
extends RefCounted

var id: StringName = &""
var performing_investigator: StringName = &""
## IR Cond `test_kind`：`attack` / `investigation` / `evasion_attempt`（空=未标）。
var test_kind: StringName = &""
var skill: AhcEnums.SkillType = AhcEnums.SkillType.WILLPOWER
## 难度派生缓存。权威源是 `difficulty_bind`（FAQ 1.38 / OQ-04-DIFF-BIND）；
## ST.5/ST.6 经 `SkillTestEngine.resolve_difficulty` 刷新；ST.6 锁定成败读取。
var difficulty: int = 0
## 空 / `&"literal"` = 用 `difficulty` 字面量；
## `&"shroud"` | `&"enemy_fight"` | `&"enemy_evade"` | `&"hand_count"` = 绑定跟踪。
var difficulty_bind: StringName = &""
## 调查绑定：地点 id（空则回退 performing 所在地点）。
var target_location_id: StringName = &""
var committed: Array[CommittedCard] = []
var revealed_tokens: Array[ChaosToken] = []
var chaos_modifier: int = 0
var modified_value: int = 0
var success: bool = false
var fail_by: int = 0
var peril: bool = false
var auto_fail: bool = false
var auto_success: bool = false
var nested_depth: int = 0
var encounter_resolution_id: StringName = &""
var pending_nested_tests: Array[SkillTestContext] = []
var target_enemy_id: StringName = &""
## @deprecated 兼容旧赋值；ST.7 请用 enqueue_st7_*。step_apply_results 会桥接进队列。
var on_success: Callable
## @deprecated 同上。
var on_fail: Callable
## @deprecated 同上；新路径走 st7_results + ON_FAIL_BY。
var st7_fail_by_effects: Array[Callable] = []
## ST.7 内联结果队列（FAQ：先确定本批，再 one at a time）。
var st7_results: Array = []
## 最近一次 ST.7 apply 的 label 序（测试 / 审计；非 Simultaneous flush）。
var st7_apply_log: Array[StringName] = []
var waiting_player_window: bool = false
var pending_player_window: AhcEnums.PlayerWindow = AhcEnums.PlayerWindow.PW_SKILL_TEST_AFTER_COMMIT
var current_step: AhcEnums.SkillTestStep = AhcEnums.SkillTestStep.ST_1_BEGIN
var ally_committed: bool = false
var success_applied: bool = false
var fail_applied: bool = false


func enqueue_st7_result(entry: SkillTestSt7Result) -> void:
	if entry == null or not entry.effect.is_valid():
		return
	entry.order_index = st7_results.size()
	st7_results.append(entry)


func enqueue_st7_success(
	source_kind: int,
	effect: Callable,
	label: StringName = &""
) -> void:
	enqueue_st7_result(SkillTestSt7Result.make_success(source_kind, effect, label))


func enqueue_st7_fail(
	source_kind: int,
	effect: Callable,
	label: StringName = &""
) -> void:
	enqueue_st7_result(SkillTestSt7Result.make_fail(source_kind, effect, label))


func enqueue_st7_fail_by(
	source_kind: int,
	effect: Callable,
	threshold: int = 1,
	each: bool = false,
	label: StringName = &""
) -> void:
	enqueue_st7_result(
		SkillTestSt7Result.make_fail_by(source_kind, effect, threshold, each, label)
	)
## *If … is revealed*：紧贴 resolved 揭示触发。
## 项：{ "kind"|"kinds", "mode": &"any"|"each", "on_match": Callable, "fired": bool }
## any（默认）= 自肃本检定至多一次；each = for-each，每枚一次、不自肃。
var if_revealed_watchers: Array[Dictionary] = []
## 最近一次揭示结算快照（测试 / 审计）。
var if_revealed_snapshot: Dictionary = {}
## ST.3「将要揭示」替换体（Olive / Grotesque Statue 等）；进入 ST.3 时消费。
var pending_reveal_replace: Array = []
## 本轮 ST.3 批在 `revealed_tokens` 中的起始下标（供 ST.4 扫本批）。
var reveal_batch_start: int = 0
## 最近一次 `ChaosRevealIntentPlanner.plan_and_reveal` 结果（测试 / 审计）。
var last_reveal_intent: Dictionary = {}
## ST.3 批 resolve 后一次性钩：{ "require_symbol": bool, "composition": CompositionNode }
var after_reveal_hooks: Array = []
