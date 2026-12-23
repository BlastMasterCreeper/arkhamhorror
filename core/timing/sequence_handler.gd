class_name SequenceHandler
extends RefCounted

## 能力**类别**优先级（跨类整批；见 06 §8.1 / 14 §5.2）。
## 显现（Revelation）是独立类，**不是** FORCED；不进同窗口 Forced 批（06 §8.1.1）。
## 同类内：Forced 自动批；player_initiated TRIGGERED → 意愿池（16 §7.1）。
enum Tier { FORCED, FRAMEWORK, TRIGGERED, REVELATION, LISTENER }

var match_kind: StringName = &""
var phase: AhcEnums.SequencePhase = AhcEnums.SequencePhase.WHEN
## 时点用语：`would` | `when` | `if` | `at` | `after`。
var timing_word: StringName = &"when"
## 兼容旧字段；would 已是用语，排序不再读此旗。
var rewrite_head: bool = false
var tier: Tier = Tier.FORCED
var callback: Callable
## 能力来源（卡实例 / ability id）；用于自身效果结算禁响应。
var source_id: StringName = &""
var controller_id: StringName = &""
## 响应模式查找键（16 §7.1.3）；可空。
var definition_id: StringName = &""
var ability_id: StringName = &""
var player_initiated: bool = false
var enabled: bool = true
## COLLECT L3 情景（可空 = 无条件）。
var collect_condition: Condition = null
## COLLECT L3 · AbilitySpec IR Cond（可空）；与 collect_condition 同时存在则皆须过。
## 例：you defeat = `eq[controller_of(step:cause_source), ref:controller]`。
var ir_condition: Variant = null
## COLLECT L5：剩余次数；`< 0` = 无限；`0` = 耗尽不出候选。
var limit_remaining: int = -1
## deal / 受到伤恐：同一时点的条件过滤。`damage` | `horror` | `either`（空=either）。
var affliction_filter: StringName = &"either"
## true = 「you take」：仅调查员承伤帧（非外向 among/敌腿）。
var take_self: bool = false


static func when_forced(kind: StringName, fn: Callable) -> SequenceHandler:
	var h := SequenceHandler.new()
	h.match_kind = kind
	h.phase = AhcEnums.SequencePhase.WHEN
	h.timing_word = &"when"
	h.tier = Tier.FORCED
	h.callback = fn
	return h


static func would_forced(kind: StringName, fn: Callable) -> SequenceHandler:
	var h := SequenceHandler.new()
	h.match_kind = kind
	h.phase = AhcEnums.SequencePhase.WHEN
	h.timing_word = &"would"
	h.rewrite_head = false
	h.tier = Tier.FORCED
	h.callback = fn
	return h


static func after_forced(kind: StringName, fn: Callable) -> SequenceHandler:
	var h := SequenceHandler.new()
	h.match_kind = kind
	h.phase = AhcEnums.SequencePhase.AFTER
	h.timing_word = &"after"
	h.tier = Tier.FORCED
	h.callback = fn
	return h


## 受到伤害后（须 damage>0）。
static func after_take_damage(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.AFTER, &"damage", fn)


## 受到恐惧后（须 horror>0）。
static func after_take_horror(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.AFTER, &"horror", fn)


## 受到伤害和/或恐惧后（至少一种 >0）。
static func after_take_damage_or_horror(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.AFTER, &"either", fn)


## 将受到伤害时（同时拍 · 用语 when）。
## 取消/防止/additional 走 would_take_*（用语 would，同拍内更高优先级）。
static func when_take_damage(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.WHEN, &"damage", fn)


static func when_take_horror(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.WHEN, &"horror", fn)


static func when_take_damage_or_horror(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.WHEN, &"either", fn)


## 用语 would：cancel / prevent / reduce / additional。订同时拍。
static func would_take_damage(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.WOULD, &"damage", fn)


static func would_take_horror(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.WOULD, &"horror", fn)


static func would_take_damage_or_horror(fn: Callable) -> SequenceHandler:
	return _take_handler(AhcEnums.SequencePhase.WOULD, &"either", fn)


static func _take_handler(
	phase: AhcEnums.SequencePhase,
	affliction_filter: StringName,
	fn: Callable
) -> SequenceHandler:
	var h := SequenceHandler.new()
	h.match_kind = &"damage"
	h.phase = AhcEnums.SequencePhase.WHEN if phase == AhcEnums.SequencePhase.WOULD else phase
	if phase == AhcEnums.SequencePhase.WOULD:
		h.timing_word = &"would"
	elif h.phase == AhcEnums.SequencePhase.AFTER:
		h.timing_word = &"after"
	else:
		h.timing_word = &"when"
	h.rewrite_head = false
	h.tier = Tier.FORCED
	h.callback = fn
	h.affliction_filter = affliction_filter
	h.take_self = true
	return h


static func after_reaction(
	kind: StringName,
	source_id: StringName,
	controller_id: StringName,
	fn: Callable,
	ability_id: StringName = &"",
	definition_id: StringName = &""
) -> SequenceHandler:
	var h := SequenceHandler.new()
	h.match_kind = kind
	h.phase = AhcEnums.SequencePhase.AFTER
	h.timing_word = &"after"
	h.tier = Tier.TRIGGERED
	h.source_id = source_id
	h.controller_id = controller_id
	h.ability_id = ability_id if ability_id != &"" else source_id
	h.definition_id = definition_id
	h.player_initiated = true
	h.callback = fn
	return h


## 显现订结算拍，无时点用语。不要把它挂到 when 拍。
static func resolve_revelation(kind: StringName, fn: Callable) -> SequenceHandler:
	var h := SequenceHandler.new()
	h.match_kind = kind
	h.phase = AhcEnums.SequencePhase.RESOLVE
	h.timing_word = &""
	h.tier = Tier.REVELATION
	h.callback = fn
	return h


## 兼容旧名；现行落点同 `resolve_revelation`。
static func when_revelation(kind: StringName, fn: Callable) -> SequenceHandler:
	return resolve_revelation(kind, fn)


static func timing_word_rank(word: StringName) -> int:
	return TimingWordPriority.rank(word)


## 两维比较：能力/效果类型整类先于时点用语（15b §4）。
## 类型不同时只比 tier；时点用语（would / when / if / at / after）不得越过更高类型。
## 显现 REVELATION 与 when 拍响应者不在同一可听位置上比较。
static func orders_before(a: SequenceHandler, b: SequenceHandler) -> bool:
	if int(a.tier) != int(b.tier):
		return int(a.tier) < int(b.tier)
	var ra := timing_word_rank(a.timing_word)
	var rb := timing_word_rank(b.timing_word)
	if ra != rb:
		return ra < rb
	return str(a.ability_id) < str(b.ability_id)


func matches(trigger: TriggeringCondition) -> bool:
	if match_kind != &"" and (trigger == null or trigger.kind != match_kind):
		return false
	if match_kind == &"damage" and take_self and not _is_investigator_take(trigger):
		return false
	if match_kind == &"damage" and not _affliction_filter_ok(trigger):
		return false
	return true


## 调查员承伤帧（controller）；外向 among/敌腿不算「you take」。
func _is_investigator_take(trigger: TriggeringCondition) -> bool:
	if trigger == null:
		return false
	var target := StringName(str(trigger.payload.get("target", "controller")))
	match target:
		&"controller", &"", &"investigator":
			return true
		&"each_at_controller_location", &"each_at_source_location":
			## 地点广播仍是调查员承伤（同帧多主体；精确 per-inv 后补）。
			return true
		_:
			var raw_target: Variant = trigger.payload.get("target", "controller")
			if raw_target is Array or typeof(raw_target) == TYPE_DICTIONARY:
				return true
			## 实况 assignable 会把 payload.target 戳成承伤调查员 id（如 inv_1）。
			if trigger.controller_id != &"" and target == trigger.controller_id:
				return true
			return false


func _affliction_filter_ok(trigger: TriggeringCondition) -> bool:
	var filt := affliction_filter if affliction_filter != &"" else &"either"
	var amounts := TriggeringCondition.affliction_amounts(trigger)
	var dmg := int(amounts.get("damage", 0))
	var hor := int(amounts.get("horror", 0))
	match filt:
		&"damage":
			return dmg > 0
		&"horror":
			return hor > 0
		_:
			return dmg > 0 or hor > 0
