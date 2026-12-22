class_name CancelDamageHorrorFlow
extends RefCounted

## seq.effect.cancel_damage_horror · 取消已分配的伤害和/或恐惧。
## 对外命名流程（翻译只写这一条）。handler 拆封为减少已分配伤/恐点数。
## ≠ `seq.interrupt.cancel`；≠ IMPACT。0 点 → CREATED 0（Then 不跑）。
## 已分配腿从当前帧 / pending plan 读取，不要求 env.legs。


static func run(game_ctx: GameContext, params: Dictionary) -> Dictionary:
	## 拆封：取消伤害/恐惧 = 减少已分配点数。
	return ReduceFlow.run(game_ctx, params)
