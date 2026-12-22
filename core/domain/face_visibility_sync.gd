class_name FaceVisibilitySync
extends RefCounted

## 命名流程步上的牌面可见性同步。
## 调用方点名手续步；本类不读 zone 推导 audience。
## 写入 FaceAudience；除手续本身是揭示/抽牌外，不翻 CardFace。

static func write_hidden(mutator: StateMutator, card_id: StringName) -> bool:
	if mutator == null or card_id == &"":
		return false
	return mutator.write_audience_hidden(card_id)


static func write_controller(
	mutator: StateMutator,
	card_id: StringName,
	controller_id: StringName
) -> bool:
	if mutator == null or card_id == &"" or controller_id == &"":
		return false
	return mutator.write_audience_controller(card_id, controller_id)


static func write_all(mutator: StateMutator, card_id: StringName) -> bool:
	if mutator == null or card_id == &"":
		return false
	return mutator.write_audience_all(card_id)


static func restore_audience(
	mutator: StateMutator,
	card_id: StringName,
	audience: AhcEnums.FaceAudience,
	controller_id: StringName
) -> bool:
	match audience:
		AhcEnums.FaceAudience.ALL:
			return write_all(mutator, card_id)
		AhcEnums.FaceAudience.CONTROLLER:
			return write_controller(mutator, card_id, controller_id)
		_:
			return write_hidden(mutator, card_id)


## seq.enter_hand / 加入手牌：过渡区上控制者可见。
static func after_enter_hand_transit(
	mutator: StateMutator,
	card_id: StringName,
	controller_id: StringName
) -> void:
	write_controller(mutator, card_id, controller_id)


## 过渡区处理完毕进入 HAND：手牌仅控制者可见。隐秘牌同为 CONTROLLER。
static func after_commit_enter_hand(
	mutator: StateMutator,
	card_id: StringName,
	controller_id: StringName
) -> void:
	write_controller(mutator, card_id, controller_id)


## 打出：事件进悬置或支援进场，牌面公开。
static func after_play(mutator: StateMutator, card_id: StringName) -> void:
	write_all(mutator, card_id)


## 投入：技能仍在手牌，牌面公开给全体。
static func after_commit(mutator: StateMutator, card_id: StringName) -> void:
	write_all(mutator, card_id)


## 弃置落堆：弃牌堆公开。
static func after_discard(mutator: StateMutator, card_id: StringName) -> void:
	write_all(mutator, card_id)


## 进场（支援 / 敌人 / 附着 / 剧情支援）：公开。仍隐秘的牌须先暴露。
static func after_enter_play(mutator: StateMutator, card_id: StringName) -> void:
	if mutator == null or card_id == &"":
		return
	var card := mutator.state().registry.get_card(card_id)
	if card != null and card.is_hidden:
		return
	write_all(mutator, card_id)


## 地点揭示手续：公开牌面，不把 Face B 打回 A。
static func after_location_reveal(mutator: StateMutator, card_id: StringName) -> void:
	write_all(mutator, card_id)


## 当前场景 / 密谋成为桌面公开面；翻面后仍公开，不翻回 A。
static func after_act_agenda_reveal(mutator: StateMutator, card_id: StringName) -> void:
	write_all(mutator, card_id)


## 冒险参考卡 setup 公开。
static func after_reference_reveal(mutator: StateMutator, card_id: StringName) -> void:
	write_all(mutator, card_id)


## 洗回牌库：库内无人知牌面。
static func after_return_to_deck(mutator: StateMutator, card_id: StringName) -> void:
	write_hidden(mutator, card_id)


## 置边：通常背面朝上，收可见性。
static func after_set_aside(mutator: StateMutator, card_id: StringName) -> void:
	write_hidden(mutator, card_id)


## 移出游戏：离开桌面公开面。
static func after_remove_from_game(mutator: StateMutator, card_id: StringName) -> void:
	write_hidden(mutator, card_id)


## 胜利展示区公开。
static func after_victory(mutator: StateMutator, card_id: StringName) -> void:
	write_all(mutator, card_id)
