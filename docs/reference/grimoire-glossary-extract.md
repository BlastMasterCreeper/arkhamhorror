# Arkham Grimoire — Glossary Extract (Markdown)

> **现行官方**：Grimoire **v1.2**（[PDF](https://cdn.svc.asmodee.net/production-fantasyflightgames/uploads/2026/12/Arkham-Grimoire-v1.2-web.pdf) · 公告 2026-12-14）  
> **仓库历史抽出**：[`arkham-grimoire-v1.0.pdf`](arkham-grimoire-v1.0.pdf) / [`.md`](arkham-grimoire-v1.0.md)  
> **差异总表**：[`grimoire-v1.2-changelog.md`](grimoire-v1.2-changelog.md)  
> **符号**：[`arkham-symbol-notation.md`](arkham-symbol-notation.md)（`[reaction]` 等）  
> **全文检索（v1.0）**：[`arkham-grimoire-v1.0.md`](arkham-grimoire-v1.0.md) · 对照 [`arkhamdb-rules-reference.md`](arkhamdb-rules-reference.md)  
> **用途**：引擎设计 / 实现对照的**策展摘录**；权威措辞仍以**现行官方 Grimoire PDF** 为准。本文件只保留短摘录，不是规则书全文。

---

## Drawing Cards（v1.2 p.10 · 相对 v1.0 正文未改）

When a player is instructed to draw one or more cards, those cards are drawn from the top of their investigator deck and added to their hand.

When a player is instructed to draw one or more encounter cards, those cards are drawn from the top of the encounter deck, and resolved following the rules for drawing encounter cards under framework step 1.4, “Each investigator draws 1 encounter card.” on page 28.

- When a player draws two or more cards as the result of a **single ability or game step**, those cards are drawn **simultaneously**. If multiple weaknesses or encounter cards are drawn this way, their effects are resolved **in the order that they entered that player's hand**. If a deck empties mid-draw, reset the deck and complete the draw.
- There is no limit to the number of cards a player may draw each round.
- If an investigator with an empty deck needs to draw 1 or more cards, that investigator immediately shuffles their discard pile back into their deck, then draws the card and takes one horror.
  - Drawing the card and taking the horror occur **simultaneously**.
  - If an investigator would draw from an empty deck and has no cards in their discard pile, that investigator is immediately defeated and suffers 1 mental trauma.

v1.0 抽出把本条放在 p.9–10，且 1.4 交叉引用为 p.27。

### 引擎映射（草案）

| 规则 | 引擎含义 |
|---|---|
| `draw one or more` = **一条指令** | `DrawInstruction { amount, source }`；不是 N 次独立 triggering condition |
| 单次 ability / game step 抽 ≥2 张 | **`SimultaneousEffectGroup`**：牌库顶 → 手牌 **同时** 完成；见 [01 §5.3](../design/01-game-state-zones.md) |
| 多张带 Revelation 的牌 | 全部入手后，按 **进入手牌顺序** 依次 nest / resolve（Grimoire v1.2 p.10；与是否为 weakness 无关） |
| 抽牌中牌库空 | shuffle discard → deck，**与** horror（若适用）**同时**；然后 **完成本次 draw**（非终止整批） |
| Draw **行动** | 见 **Draw Action**（每次仅 1 张）；与「指令抽 N 张」区分 |

---

## Draw Action（v1.2 p.10 · v1.0 抽出 p.9）

“Draw” is an action an investigator may take during their turn in the investigation phase.

When an investigator takes this action, that investigator draws **one** card from their deck.

- Taking a draw action provokes attacks of opportunity.

---

## Effects — timing priority（v1.2 p.10，摘录）

- All aspects of an effect have timing priority over all “after...” triggering conditions that might arise as a consequence of that effect. For example, if an effect reads “Gain 3 resources and draw 3 cards,” resolve both aspects of the effect (gaining resources and drawing cards) before initiating an ability that reads “After drawing a card...”

---

## 时点用语 When / At / If / After / Would（v1.2）

相对 v1.0，**when / after / at / if / would 的核心定义句未改**。详见 [`grimoire-v1.2-changelog.md`](grimoire-v1.2-changelog.md)。

- **When**（v1.2 p.25）：指定时点或触发条件 **initiate 之后、对局面产生影响之前**；when 能力打断该时点。
- **After**（v1.2 p.4）：该时点或触发条件 **完全结算之后、进入下一步之前**。
- **At**（v1.2 p.5）：与该时点结算 **同时**。*if* 按条件式 **at**。at/if 插在同条件的 when 与 after 之间。
- **If / the first time**（Triggering Condition，v1.2 p.24）：v1.1 起 *the first time* 与 *if* 同样按条件式 **at**。v1.0 只写 *if*。
- **Would**：仍见 **Instead**（v1.2 p.15）。*would* 定义替换触发条件，并优先于同条件、不含 would 的能力。

Nested Sequences（v1.2 p.18）三步未改：when → 结算时点及同时的 at/if → after。

---

## Heal（v1.2 p.13）

“Heal” is an instruction to remove the indicated amount of damage or the indicated amount of horror from a card.

- If a card is healed for more damage or horror than it currently has on it, remove as much of the indicated amount as possible.
- A card at its maximum health and/or sanity cannot be healed.
- The amount of damage/horror healed is equivalent to the number of damage/horror tokens removed by the effect.
- Moving damage and/or horror from one card to another is not considered to be healing…

v1.0 / v1.1 曾把未去掉的治疗量称为 **“in excess”**；**v1.2 删除该表述**。

---

## Search（v1.2 p.21 · v1.1 新增专条）

When a player is instructed to search for a card, that player looks at all of the cards in the searched area without revealing those cards to other players.

- If an effect searches an **entire deck**, the deck must be shuffled upon completion of the search.
- When resolving a search effect, a player is obligated to find the object of the search should one or more eligible options be found within the searched area.
- While cards are in the process of being searched, they are not considered to have left their current game area.

v1.0 词汇表无此专条。项目简中名仍为 **搜寻**。设计里「顶 N 也须洗」是否继续沿用，见 changelog；本次不改引擎。

---

## Skill Tests — queued tests（v1.2 p.22 · v1.1 增补）

A skill test cannot initiate during another skill test. If during the resolution of a skill test another skill test would initiate, instead the second skill test is **queued** and does not initiate until the first skill test has finished resolving.

- If the first skill test in a queue was part of an action, any subsequent skill tests do not initiate until that action has finished resolving.

---

## 隐秘 Hidden（v1.2 p.14 · Dream-Eaters FAQ）

**中文裁定名（本项目）**：**隐秘**（英文关键词 `Hidden`）。第三方简中摘录/旧稿可仍见「隐私」——**非**本项目规范译名。

> Hidden cards have Revelation abilities that secretly add them to an investigator's hand. This should be done without revealing that card or its text to the other investigators.

v1.0 抽出页码为 p.13；v1.2 为 p.14。首句未改。

**引擎映射**：

| 规则 | 引擎 |
|---|---|
| 显现秘密入手 | E4 · `commit_hidden_enter_hand` · `is_hidden=true` |
| 计入手牌上限 | Domain · `inv.hand` |
| **除卡面能力外不得离手** | E4 Register `FORBID_LEAVE_HAND` · `move_card` 查 Restrictions；G4 skip 为 Framework 优化 |
| 隐秘 treachery 视为威胁区 | Eligibility 模拟；zone 仍为 HAND |
| 隐秘 enemy 不进威胁区 | G4 skip spawn；`expose_hidden` → `spawn_encounter_enemy` |
| 弃置 → 遭遇弃牌堆 | `move_card` → encounter discard |
| 淘汰时手牌隐秘牌 | `InvestigatorElimination` → encounter discard · FAQ 1.22 |

详述：[15 §17.4.3](../design/15-timing-entry-catalog.md) · [01 §3.6.2](../design/01-game-state-zones.md)

---

## 待增补条目（引擎常查）

- [x] 敌人关键词简中对照 → [`terminology-zh.md`](terminology-zh.md) §敌人攻击与关键词
- [x] When / After / Triggering Condition（v1.2 p.4–5, p.24–25）— 定义句相对 v1.0 未改；*the first time* 见上
- [x] Heal / Search / queued skill tests（v1.2 短摘录）
- [ ] Then / Priority of Simultaneous Resolution（v1.2 Nested p.18）
- [ ] Initiation Sequence（v1.2 p.32）
- [ ] Framework 1.4 encounter draw（v1.2 p.28）
- [ ] Skill Test Timing ST.1–ST.8（v1.2 p.31）
- [ ] Blood Tokens / Predator 简中规范名（v1.2 新词条；待用户补术语表）
