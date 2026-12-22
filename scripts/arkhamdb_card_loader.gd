class_name ArkhamDbCardLoader
extends RefCounted

const _AbilityCompiler = preload("res://scripts/arkhamdb_ability_compiler.gd")

## 将 `data/arkhamdb/imported/*.json` 载入 CardRegistry（Phase 1–3）。


static func load_imported_file(path: String) -> int:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		push_warning("ArkhamDbCardLoader: cannot open %s" % path)
		return 0
	var parsed: Variant = JSON.parse_string(file.get_as_text())
	if parsed == null or not parsed is Dictionary:
		push_warning("ArkhamDbCardLoader: invalid JSON %s" % path)
		return 0
	return load_imported_dict(parsed as Dictionary)


static func load_imported_dict(data: Dictionary) -> int:
	var count := 0
	for key in data.keys():
		if String(key).begins_with("_"):
			continue
		var entry: Variant = data[key]
		if entry is Dictionary:
			var def_id := StringName(String(key))
			CardRegistry.register_definition(def_id, _to_registry_dict(entry as Dictionary, def_id))
			count += 1
	return count


static func load_core_2026() -> int:
	var player := load_imported_file("res://data/arkhamdb/imported/core_2026.json")
	var encounter := load_imported_file("res://data/arkhamdb/imported/core_2026_encounter.json")
	return player + encounter


## Revised Core Set / NotZ baseline：`rcore` 玩家（已展开 duplicate_of）+ 经典遭遇。
static func load_revised_core() -> int:
	var player := load_imported_file("res://data/arkhamdb/imported/rcore.json")
	var encounter := load_imported_file("res://data/arkhamdb/imported/core_encounter.json")
	return player + encounter


static func _to_registry_dict(src: Dictionary, definition_id: StringName) -> Dictionary:
	var keywords: Array = src.get("keywords", [])
	var kw_out: Array[StringName] = []
	for kw in keywords:
		kw_out.append(StringName(str(kw)))
	var out := {
		"card_type": StringName(str(src.get("card_type", "treachery"))),
		"title": str(src.get("title", "")),
		"resource_cost": int(src.get("resource_cost", 0)),
		"resource_cost_sentinel": StringName(str(src.get("resource_cost_sentinel", "none"))),
		"is_weakness": bool(src.get("is_weakness", false)),
		"hidden": bool(src.get("hidden", false)),
		"aloof": bool(src.get("aloof", false)),
		"hunter": "hunter" in keywords,
		"retaliate": "retaliate" in keywords,
		"alert": "alert" in keywords,
		"elusive": "elusive" in keywords,
		"massive": "massive" in keywords,
		"doomed": "doomed" in keywords or _text_has_doomed(str(src.get("text", ""))),
		"permanent": bool(src.get("permanent", false)),
		"victory": int(src.get("victory", 0)),
		"back_text": str(src.get("back_text", "")),
		"back_name": str(src.get("back_name", "")),
		"pack_code": StringName(str(src.get("pack_code", ""))),
		"faction_code": StringName(str(src.get("faction_code", ""))),
		"encounter_code": StringName(str(src.get("encounter_code", ""))),
		"text": str(src.get("text", "")),
		"keywords": kw_out,
	}
	## Act/Agenda linked 遭遇背面（如 01121a → 01121b）。
	var back_ctype := str(src.get("back_card_type", ""))
	if back_ctype != "":
		out["back_card_type"] = StringName(back_ctype)
	if src.has("back_definition_id") and str(src.get("back_definition_id", "")) != "":
		out["back_definition_id"] = StringName(str(src.get("back_definition_id")))
	if bool(src.get("forbid_clues_while_engaged", false)):
		out["forbid_clues_while_engaged"] = true
	## 卡背类型：仅背面图案/牌库外观；显式优先，否则按定义推断写入（与正面 card_type 分列）。
	var back_raw := str(src.get("card_back", ""))
	if back_raw == "player" or back_raw == "encounter":
		out["card_back"] = StringName(back_raw)
	else:
		out["card_back"] = CardRegistry.infer_card_back(out)
	if src.has("slot") and str(src.get("slot", "")) != "":
		out["slot"] = StringName(str(src.get("slot")))
	var traits: Array = src.get("traits", [])
	var trait_out: Array[StringName] = []
	for tr in traits:
		trait_out.append(StringName(str(tr)))
	out["traits"] = trait_out
	var hints: Array = src.get("ability_hints", [])
	var hint_out: Array[StringName] = []
	for h in hints:
		hint_out.append(StringName(str(h)))
	out["ability_hints"] = hint_out
	var skills: Variant = src.get("skills_icons", {})
	if skills is Dictionary:
		out["skills_icons"] = skills.duplicate()
	var enemy: Variant = src.get("enemy", {})
	if enemy is Dictionary and not enemy.is_empty():
		out["enemy"] = enemy.duplicate()
	if src.has("doom"):
		out["doom"] = src.get("doom")
	var location: Variant = src.get("location", {})
	if location is Dictionary and not location.is_empty():
		out["location"] = location.duplicate()
	var segments: Variant = src.get("ability_segments", [])
	if segments is Array:
		out["ability_segments"] = segments.duplicate(true)
	var compiled: Variant = src.get("compiled_abilities", [])
	if compiled is Array:
		out["compiled_abilities"] = compiled.duplicate(true)
	var spec_ir: Variant = src.get("ability_spec_ir", [])
	if spec_ir is Array and not (spec_ir as Array).is_empty():
		out["ability_spec_ir"] = (spec_ir as Array).duplicate(true)
		if src.has("ability_spec_ir_source"):
			out["ability_spec_ir_source"] = src.get("ability_spec_ir_source")
	## Uses (X type)：显式字段或从正文解析；进场 Domain 放 token。
	var uses_raw: Variant = src.get("uses", {})
	if uses_raw is Dictionary and not (uses_raw as Dictionary).is_empty():
		out["uses"] = (uses_raw as Dictionary).duplicate()
	else:
		var parsed_uses := CardRegistry.parse_uses_from_text(str(src.get("text", "")))
		if not parsed_uses.is_empty():
			out["uses"] = parsed_uses
			if not kw_out.has(&"uses"):
				kw_out.append(&"uses")
				out["keywords"] = kw_out
	ArkhamDbInstructionCompiler.apply_instructions(out, src)
	_AbilityCompiler.apply_to_registry(definition_id, src)
	return out


static func _text_has_doomed(text: String) -> bool:
	return text.to_lower().contains("doomed")
