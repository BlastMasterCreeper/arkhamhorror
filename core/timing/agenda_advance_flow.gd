class_name AgendaAdvanceFlow
extends RefCounted

## seq.agenda.advance · 阈值检测 → 清 doom → flip/advance 当前密谋（Grimoire · 10 §4.2）。
## Crystal：无通道授权/防呆；谁 nest 谁定。本流程只做阈值：不够不推，够了就推。


static func run(game_ctx: GameContext, params: Dictionary = {}) -> Dictionary:
	if game_ctx == null or game_ctx.state == null:
		return {"ok": false, "advanced": false, "reason": &"invalid_context"}
	var source: StringName = params.get("source", &"unknown")
	if not AgendaDoomPolicy.meets_threshold(game_ctx.state):
		return {"ok": true, "advanced": false, "reason": &"below_threshold"}
	var from_agenda := game_ctx.state.current_agenda_number
	var cleared := AgendaDoomPolicy.clear_all_doom(game_ctx)
	if game_ctx.state.current_agenda_card_id == &"":
		game_ctx.state.current_agenda_number = from_agenda + 1
		if game_ctx.log != null:
			game_ctx.log.log(
				AhcEnums.LogCategory.SCENARIO,
				"agenda:advanced",
				{
					"from": from_agenda,
					"to": game_ctx.state.current_agenda_number,
					"source": source,
					"doom_cleared": cleared,
					"legacy": true,
				}
			)
		return {
			"ok": true,
			"advanced": true,
			"from_agenda": from_agenda,
			"to_agenda": game_ctx.state.current_agenda_number,
			"doom_cleared": cleared,
			"legacy": true,
		}
	var flip := ActAgendaFlipFlow.flip_agenda(game_ctx)
	if not flip.get("flipped", false):
		return {"ok": false, "advanced": false, "reason": flip.get("reason", &"flip_failed")}
	if game_ctx.log != null:
		game_ctx.log.log(
			AhcEnums.LogCategory.SCENARIO,
			"agenda:advanced",
			{
				"from": from_agenda,
				"to": game_ctx.state.current_agenda_number,
				"source": source,
				"doom_cleared": cleared,
				"current_card": game_ctx.state.current_agenda_card_id,
				"threshold": game_ctx.state.agenda_threshold,
			}
		)
	return {
		"ok": true,
		"advanced": true,
		"from_agenda": from_agenda,
		"to_agenda": game_ctx.state.current_agenda_number,
		"doom_cleared": cleared,
		"flip": flip,
	}
