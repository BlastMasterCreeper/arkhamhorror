class_name SkillTestSt7Result
extends RefCounted

## ST.7 内联结果项（FAQ「Skill Test Results and Advanced Timing」）。
## 本批先全部确定，再 **one at a time** 结算 —— 规则自带内联序，
## **不是** Simultaneous 同优先级嵌套，也 **不是** TimingBus ResponseWindow。

enum SourceKind {
	## 检定本身默认后果（investigate 发现线索、fight 伤害、evade 核…）
	TEST_DEFAULT = 0,
	## 发起方卡面 *If this test is successful/fails…*
	INITIATOR = 1,
	## 投入 skill 的成功/失败支
	COMMITTED = 2,
	## 混乱符号 on_success / on_fail / fail-by
	SYMBOL = 3,
}

enum OutcomeGate {
	ON_SUCCESS = 0,
	ON_FAIL = 1,
	## 失败且 fail_by ≥ threshold；`each` 时按点展开为多条
	ON_FAIL_BY = 2,
	## 无论成败都结算（IR `apply` 体内再用 `if success` 分流）
	ALWAYS = 3,
}

var source_kind: int = SourceKind.TEST_DEFAULT
var gate: int = OutcomeGate.ON_SUCCESS
var effect: Callable = Callable()
var label: StringName = &""
## 入队序号（同 source_kind 内稳定序）
var order_index: int = 0
## ON_FAIL_BY：门槛（默认 1）
var fail_by_threshold: int = 1
## ON_FAIL_BY：true = 按 fail_by 次数各成一条（内联逐条）
var fail_by_each: bool = false


static func make_always(
	source_kind: int,
	effect: Callable,
	label: StringName = &""
) -> SkillTestSt7Result:
	var r := SkillTestSt7Result.new()
	r.source_kind = source_kind
	r.gate = OutcomeGate.ALWAYS
	r.effect = effect
	r.label = label
	return r


static func make_success(
	source_kind: int,
	effect: Callable,
	label: StringName = &""
) -> SkillTestSt7Result:
	var r := SkillTestSt7Result.new()
	r.source_kind = source_kind
	r.gate = OutcomeGate.ON_SUCCESS
	r.effect = effect
	r.label = label
	return r


static func make_fail(
	source_kind: int,
	effect: Callable,
	label: StringName = &""
) -> SkillTestSt7Result:
	var r := SkillTestSt7Result.new()
	r.source_kind = source_kind
	r.gate = OutcomeGate.ON_FAIL
	r.effect = effect
	r.label = label
	return r


static func make_fail_by(
	source_kind: int,
	effect: Callable,
	threshold: int = 1,
	each: bool = false,
	label: StringName = &""
) -> SkillTestSt7Result:
	var r := SkillTestSt7Result.new()
	r.source_kind = source_kind
	r.gate = OutcomeGate.ON_FAIL_BY
	r.effect = effect
	r.fail_by_threshold = maxi(threshold, 1)
	r.fail_by_each = each
	r.label = label
	return r


func matches_outcome(success: bool, fail_by: int) -> bool:
	match gate:
		OutcomeGate.ON_SUCCESS:
			return success
		OutcomeGate.ON_FAIL:
			return not success
		OutcomeGate.ON_FAIL_BY:
			return not success and fail_by >= fail_by_threshold
		OutcomeGate.ALWAYS:
			return true
		_:
			return false


func expand_for_apply(fail_by: int) -> Array:
	## 返回本条在 apply 时要逐条跑的副本列表（fail_by_each → × fail_by）。
	var out: Array = []
	if gate == OutcomeGate.ON_FAIL_BY and fail_by_each:
		var n := maxi(fail_by, 0)
		for i in n:
			var copy := SkillTestSt7Result.new()
			copy.source_kind = source_kind
			copy.gate = gate
			copy.effect = effect
			copy.order_index = order_index
			copy.fail_by_threshold = fail_by_threshold
			copy.fail_by_each = false
			copy.label = StringName("%s#%d" % [str(label), i + 1]) if label != &"" else &""
			out.append(copy)
		return out
	out.append(self)
	return out
