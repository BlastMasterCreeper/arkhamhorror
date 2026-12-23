class_name TimingWordPriority
extends RefCounted

## 时点用语对照表（docs/design/15b-timing-word-priority.md）。
## 翻译保留原词；装载时折算可听位置与用语优先级。数值越小越先。

const LISTEN_SIMULTANEOUS := &"simultaneous"
const LISTEN_RESOLVE := &"resolve"
const LISTEN_AFTER := &"after"

const RANK_WOULD := 0
const RANK_WHEN := 1
const RANK_IF_AT := 2
const RANK_AFTER := 3
const RANK_UNKNOWN := 9


## 原用语 / IR 字面 → 规范用语（小写）。
static func canonical_word(raw: Variant) -> StringName:
	var split := split_wording(raw)
	return split.get("word", &"") as StringName


## 装载拆分：时点用语 vs 条件（if / the first time）。
static func split_wording(raw: Variant) -> Dictionary:
	var out := {
		"word": &"",
		"first_time": false,
		"each_turn": false,
		"condition_text": "",
		"original": "",
	}
	if raw is int:
		var phase := raw as AhcEnums.SequencePhase
		match phase:
			AhcEnums.SequencePhase.WOULD:
				out["word"] = &"would"
			AhcEnums.SequencePhase.WHEN:
				out["word"] = &"when"
			AhcEnums.SequencePhase.AFTER:
				out["word"] = &"after"
			_:
				out["word"] = &""
		out["original"] = str(phase)
		return out
	var text := str(raw).strip_edges()
	out["original"] = text
	if text == "":
		return out
	var lower := text.to_lower()
	## 短语：the first time …
	if lower.begins_with("the first time") or lower.begins_with("first time"):
		out["first_time"] = true
		out["each_turn"] = lower.contains("each turn")
		out["condition_text"] = text
		if _contains_word(lower, "after"):
			out["word"] = &"after"
		elif _contains_word(lower, "would"):
			out["word"] = &"would"
		elif _contains_word(lower, "at"):
			out["word"] = &"at"
		elif _contains_word(lower, "if"):
			out["word"] = &"if"
		else:
			out["word"] = &"when"
		return out
	## 短语：If …（时点 if + 条件从句）
	if lower.begins_with("if ") or lower == "if":
		out["word"] = &"if"
		out["condition_text"] = text.substr(2).strip_edges() if lower.begins_with("if ") else ""
		return out
	if _contains_word(lower, "would") or lower == "would":
		out["word"] = &"would"
		return out
	var code := text.to_upper()
	match code:
		"WOULD":
			out["word"] = &"would"
		"WHEN", "WHENEVER":
			out["word"] = &"when"
		"IF":
			out["word"] = &"if"
		"AT":
			out["word"] = &"at"
		"AFTER":
			out["word"] = &"after"
		"RESOLVE":
			out["word"] = &""
		_:
			if lower.begins_with("whenever"):
				out["word"] = &"when"
			elif lower.begins_with("when"):
				out["word"] = &"when"
			elif lower.begins_with("after"):
				out["word"] = &"after"
			elif lower.begins_with("at ") or lower == "at":
				out["word"] = &"at"
			else:
				out["word"] = &""
	return out


static func listen_position(word: StringName) -> StringName:
	match word:
		&"would", &"when", &"whenever":
			return LISTEN_SIMULTANEOUS
		&"if", &"at":
			return LISTEN_RESOLVE
		&"after":
			return LISTEN_AFTER
		_:
			return &""


static func rank(word: StringName) -> int:
	match word:
		&"would":
			return RANK_WOULD
		&"when", &"whenever":
			return RANK_WHEN
		&"if", &"at":
			return RANK_IF_AT
		&"after":
			return RANK_AFTER
		_:
			return RANK_UNKNOWN


static func phase_for_word(word: StringName) -> AhcEnums.SequencePhase:
	match listen_position(word):
		LISTEN_SIMULTANEOUS:
			return AhcEnums.SequencePhase.WHEN
		LISTEN_RESOLVE:
			return AhcEnums.SequencePhase.RESOLVE
		LISTEN_AFTER:
			return AhcEnums.SequencePhase.AFTER
		_:
			return AhcEnums.SequencePhase.RESOLVE


static func _contains_word(lower: String, word: String) -> bool:
	return (
		lower == word
		or lower.begins_with(word + " ")
		or lower.contains(" " + word + " ")
		or lower.ends_with(" " + word)
	)
