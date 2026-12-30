class_name RulesBridgeClient
extends RefCounted

## Godot 侧对 GDExtension `RulesBridge` 的严格类型封装。
## 铁律：UI 仅消费只读 `ViewStateDto` 并提交 `InteractionAnswer`，永不直写牌桌数据。

const CANONICAL_IR_PATHS: PackedStringArray = [
	"res://docs/fp-framework-rules-ir.json",
	"res://docs/fp-keyword-ir.json",
	"res://docs/fp-instruction-ir.json",
	"res://docs/fp-cards-ir.json",
	"res://docs/fp-campaign-notz-ir.json",
]

var _bridge: Object = null
var _last_error: String = ""


func _init() -> void:
	if ClassDB.class_exists(&"RulesBridge") and ClassDB.can_instantiate(&"RulesBridge"):
		_bridge = ClassDB.instantiate(&"RulesBridge")
	else:
		_last_error = "未检测到 GDExtension 类 RulesBridge；请先执行 scripts/install-gdext.ps1 编译安装 arkham_gdext.dll 后重启 Godot。"


func is_ready() -> bool:
	return _bridge != null


func last_error() -> String:
	return _last_error


func ability_count() -> int:
	if _bridge == null:
		return 0
	return int(_bridge.call("ir_ability_count"))


func load_canonical_ir() -> int:
	_last_error = ""
	if _bridge == null:
		return -1
	var total: int = 0
	for path: String in CANONICAL_IR_PATHS:
		if not FileAccess.file_exists(path):
			_last_error = "缺少编译 IR 文件：%s" % path
			return -1
		var f: FileAccess = FileAccess.open(path, FileAccess.READ)
		if f == null:
			_last_error = "无法打开 IR 文件：%s" % path
			return -1
		var content: String = f.get_as_text()
		var loaded: int = int(_bridge.call("load_ir_json", content, path.get_file()))
		if loaded < 0:
			_last_error = "解析 IR 文件失败：%s" % path
			return -1
		total += loaded
	return total


func init_preset_scenario(scenario_id: String) -> Dictionary:
	return _parse_dict_result(_call_str("init_preset_scenario_json", [scenario_id]))


func fetch_view_state() -> Dictionary:
	return _parse_dict_result(_call_str("view_state_json", []))


func has_pending_interaction() -> bool:
	if _bridge == null:
		return false
	return bool(_bridge.call("has_pending_interaction"))


func set_auto_choice_mode(mode: String) -> bool:
	if _bridge == null:
		return false
	return bool(_bridge.call("set_auto_choice_mode", mode))


func set_interactive_skill_tests(enabled: bool) -> void:
	if _bridge == null:
		return
	_bridge.call("set_interactive_skill_tests", enabled)


func set_interactive_reveal_prompts(enabled: bool) -> void:
	if _bridge == null:
		return
	_bridge.call("set_interactive_reveal_prompts", enabled)


func set_rng_mode(mode: String) -> bool:
	if _bridge == null:
		return false
	return bool(_bridge.call("set_rng_mode", mode))


func rng_mode() -> String:
	if _bridge == null:
		return "fixed_per_save"
	return str(_bridge.call("rng_mode"))


func set_rng_seed(seed_val: int) -> void:
	if _bridge == null:
		return
	_bridge.call("set_rng_seed", seed_val)


func randomize_rng_seed() -> int:
	if _bridge == null:
		return 0
	return int(_bridge.call("randomize_rng_seed"))


func undo() -> bool:
	if _bridge == null:
		return false
	return bool(_bridge.call("undo"))


func undo_depth() -> int:
	if _bridge == null:
		return 0
	return int(_bridge.call("undo_depth"))


func trigger_flow(
	flow_id: String,
	env: Dictionary,
	source_card_id: String = "",
	controller_id: String = "",
	seed_val: int = 1
) -> Dictionary:
	var env_json: String = JSON.stringify(env)
	return _parse_dict_result(
		_call_str("trigger_flow_json", [flow_id, env_json, source_card_id, controller_id, seed_val])
	)


func trigger_ability(
	ability_id: String,
	source_card_id: String,
	controller_id: String,
	env: Dictionary = {},
	seed_val: int = 1
) -> Dictionary:
	var env_json: String = JSON.stringify(env)
	return _parse_dict_result(
		_call_str("trigger_ability_json", [ability_id, source_card_id, controller_id, env_json, seed_val])
	)


func open_action_window(investigator_id: String, seed_val: int = 1) -> Dictionary:
	return _parse_dict_result(_call_str("open_action_window_json", [investigator_id, seed_val]))


func advance_round(seed_val: int = 1) -> Dictionary:
	return _parse_dict_result(_call_str("advance_round_json", [seed_val]))


func run_opening_setup(seed_val: int = 1) -> Dictionary:
	return _parse_dict_result(_call_str("run_opening_setup_json", [seed_val]))


func submit_interaction(interaction_id: String, answer_payload: Dictionary) -> Dictionary:
	var envelope: Dictionary = {
		"interaction_id": interaction_id,
		"payload": answer_payload,
	}
	return _parse_dict_result(_call_str("submit_interaction_json", [JSON.stringify(envelope)]))


func resolve_timeout(seed_val: int = 1) -> Dictionary:
	return _parse_dict_result(_call_str("resolve_interaction_timeout_json", [seed_val]))


func fetch_interaction_log() -> Array:
	var raw: String = _call_str("interaction_log_json", [])
	if raw == "" or raw.begins_with("ERR:"):
		return []
	var parsed: Variant = JSON.parse_string(raw)
	if parsed is Array:
		return parsed as Array
	return []


func _call_str(method: String, args: Array) -> String:
	_last_error = ""
	if _bridge == null:
		_last_error = "RulesBridge 未初始化"
		return "ERR:" + _last_error
	var res: Variant = _bridge.callv(method, args)
	var text: String = str(res)
	if text.begins_with("ERR:"):
		_last_error = text.trim_prefix("ERR:")
	return text


func _parse_dict_result(raw: String) -> Dictionary:
	if raw == "":
		return {}
	if raw.begins_with("ERR:"):
		_last_error = raw.trim_prefix("ERR:")
		return {"_error": _last_error}
	var parsed: Variant = JSON.parse_string(raw)
	if parsed is Dictionary:
		return parsed as Dictionary
	_last_error = "无法解析桥接 JSON：%s" % raw.left(120)
	return {"_error": _last_error}
