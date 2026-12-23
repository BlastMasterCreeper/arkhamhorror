class_name EncounterDrawPriority
extends RefCounted

## 卡面 draw 转译：Would = 这次抽取 PreImpact（pop 前 zone=DECK）。
## When 拍 = 抽取步骤完成后的同时拍（默认 zone=TRANSIT；显现结算仍在 TRANSIT）。
## AFTER_CARD 75 = 抽取后 = 该次抽取整段结算完毕（after_encounter_card_resolved）。
##
## 两维不要混排：
## - when 优先级：同时拍内响应者（反应 / Fast）的窗内排序键 `PLAYER_WHEN_DRAW`。
## - 显现优先级：独立类 `REVELATION`，订 `seq.enter_hand` 结算拍，无 timing_word。
## 90 与 95 不是同一维，禁止放进同一队列用数值比先后。
## 管线顺序来自可听位置：险境结算 → when 同时拍 → 显现结算 → G4 → after。

const PERIL_REGISTER: int = 100
## when 拍窗内响应者排序键。不是时点属性，也不与显现 90 同队列比较。
const PLAYER_WHEN_DRAW: int = 95
## 显现类结算体档。不是 when 拍排序键。
const REVELATION: int = 90
const G4_TYPE_RESOLVE: int = 80
const AFTER_CARD: int = 75
## 涌动不再进本队列；消费槽见 KeywordProfileTable.SLOT_AFTER_DRAWN_CARD → seq.keyword.surge。
