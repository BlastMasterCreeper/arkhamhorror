class_name DealAfflictionReport
extends RefCounted

## 将实发伤/恐写回当前 deal 帧 TC.payload，供 AFTER 条件（受到伤害后 / 恐惧后 / 和或）匹配。


static func patch_current(game_ctx: GameContext, damage: int, horror: int) -> void:
	if game_ctx == null or game_ctx.sequences == null:
		return
	game_ctx.sequences.patch_trigger_payload(
		{
			"damage": maxi(damage, 0),
			"horror": maxi(horror, 0),
			"amount": maxi(damage, 0) + maxi(horror, 0),
		}
	)


## WHEN 前：从 pending 腿戳 `subjects`（Guard Dog includes(step:subjects, source)）。
static func patch_subjects_from_legs(game_ctx: GameContext, legs: Array) -> void:
	if game_ctx == null or game_ctx.sequences == null:
		return
	var subjects: Array[StringName] = []
	for raw in legs:
		if not (raw is Dictionary):
			continue
		var d: Dictionary = raw
		var sid: StringName = d.get("id", &"") as StringName
		if sid == &"":
			continue
		if not subjects.has(sid):
			subjects.append(sid)
	if subjects.is_empty():
		return
	game_ctx.sequences.patch_trigger_payload({"subjects": subjects})


## 已分配点数腿：`{id, kind, amount}`（同主体伤/恐分腿）。
static func assigned_amount_legs(damage_legs: Array, horror_legs: Array) -> Array:
	var out: Array = []
	_append_kind_legs(out, damage_legs, &"damage")
	_append_kind_legs(out, horror_legs, &"horror")
	return out


static func _append_kind_legs(out: Array, legs: Array, kind: StringName) -> void:
	for raw in legs:
		if not (raw is Dictionary):
			continue
		var d: Dictionary = raw
		var amt := int(d.get("amount", 0))
		if amt <= 0:
			continue
		var sid: StringName = d.get(
			"id", d.get("subject_id", d.get("enemy_id", d.get("card_id", &"")))
		)
		if sid == &"":
			continue
		out.append({"id": sid, "kind": kind, "amount": amt})


## when 拍打开前：`step.legs` / `subjects` / `target` 必须可读（01684 Ask `in: step.legs`）。
static func patch_assigned_window(
	game_ctx: GameContext,
	target_id: StringName,
	damage_legs: Array,
	horror_legs: Array
) -> void:
	if game_ctx == null or game_ctx.sequences == null:
		return
	var legs := assigned_amount_legs(damage_legs, horror_legs)
	var subjects: Array[StringName] = []
	for raw in legs:
		if not (raw is Dictionary):
			continue
		var sid: StringName = (raw as Dictionary).get("id", &"") as StringName
		if sid != &"" and not subjects.has(sid):
			subjects.append(sid)
	var patch := {
		"legs": legs,
		"subjects": subjects,
	}
	if target_id != &"":
		patch["target"] = target_id
	game_ctx.sequences.patch_trigger_payload(patch)
