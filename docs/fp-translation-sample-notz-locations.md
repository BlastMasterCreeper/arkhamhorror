# FP 卡面转译样例 · NotZ 地点能力（B6）

> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) · [pi-catalog.md](pi-catalog.md) · prefs（Ask kind 只引目录）  
> **地点硬规则**：本品 = `source`；正文 *you* = **`triggerer`**（触发该能力者，Activate/反应/Forced/免费同理）——禁止 `controller`。

## 12120 Orne Library

`[action][action]` Draw 3 cards. (Limit once per game.)

Draw 3 = 抽取，流程开始时牌还在牌库。这不是抽出时（抽出 = draw out，牌在过渡区）。

| | |
|---|---|
| kind / costs | `action` · `costs: []`（`[action][action]` = 通道 ×2） |
| limit | `once_per: game` |
| effect | Nest `seq.draw` amount=3 · `investigator=triggerer` |

## 12117 Dormitories

`[action]` Heal 1 damage and 1 horror. (Limit once per game.)

| | |
|---|---|
| effect | **Seq** Nest heal(damage) · Nest heal(horror)（`investigator=triggerer`） |

## 12119 Warren Observatory

`[reaction]` After you discover 1 or more clues at this location: Draw 1 card. (Limit once per round.)

Draw 1 = 抽取，流程开始时牌还在牌库。这不是抽出时。

| | |
|---|---|
| hook | `(seq.effect.discover_clue, after, timing_word=after)` |
| condition | `at_source_location`（`location_of(source)`） |
| effect | Nest draw 1 · `investigator=triggerer` |

## 12118 Science Hall

**Forced** – After you discover 1 or more clues at Science Hall: Choose and discard 1 card from your hand.

| | |
|---|---|
| hook / cond | 同 12119 |
| effect | Ask `discard_select`（`owned_by=triggerer`）→ Nest discard |

## 12116 Miskatonic Quad

`[fast]` During your turn, if there are exactly 1 or 2 investigators in the game: Move to a connecting location. (Group limit once per round.)

| | |
|---|---|
| kind / cond | `free` · `Eq(triggerer, active_investigator)` ∧ inv-count 1\|2 |
| limit | 暂 `once_per: round`（**group** 作用域缺口） |
| effect | Ask `target_entity` connecting → Nest move · `subject=triggerer` |

## 12113 Your Friend's Room

`[action]` **Engage.** Choose an enemy at a connecting location. That enemy moves to this location and engages you. This action does not provoke attacks of opportunity.

| | |
|---|---|
| effect | **Seq**：register `skip_aoo` → Ask `target_entity` → register `suppress_auto_engage` → Nest move_to → Nest `seq.engage` mode=`effect` |

常量：`ORNE_LIBRARY_12120_*` · `DORMITORIES_12117_*` · `WARREN_OBSERVATORY_12119_*` · `SCIENCE_HALL_12118_*` · `MISKATONIC_QUAD_12116_*` · `YOUR_FRIENDS_ROOM_12113_*`。
