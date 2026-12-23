# Arkham Grimoire v1.2 — 相对仓库 v1.0 的摘录与版本说明

> **现行官方版本**：Grimoire **v1.2**（Traces to Nowhere Edition）  
> **仓库原先标注**：Grimoire **v1.0**（2026 Core Set；本地 PDF/Markdown 仍保留作历史抽出）  
> **本文件性质**：项目自写的对照说明 + **短摘录**。不是规则书全文，也不替代官方 PDF。  
> **版权**：Arkham Grimoire © Fantasy Flight Games。只收录引擎常查、且相对 v1.0 有增删改的短句，并写明出处与页码。全文请从官方渠道下载。

## 出处

| 项 | 记录 |
|---|---|
| 官方产品页（Support 列出 v1.2） | [fantasyflightgames.com/product/arkham-horror-the-card-game](https://www.fantasyflightgames.com/product/arkham-horror-the-card-game/) |
| 官方 PDF | [Arkham-Grimoire-v1.2-web.pdf](https://cdn.svc.asmodee.net/production-fantasyflightgames/uploads/2026/12/Arkham-Grimoire-v1.2-web.pdf)（50 页） |
| 官方禁限牌页 | [AHC-Grimoire-1.2-Taboo-Cards-web.pdf](https://cdn.svc.asmodee.net/production-fantasyflightgames/uploads/2026/12/AHC-Grimoire-1.2-Taboo-Cards-web.pdf) |
| 官方公告 | [A Change in the Mythos](https://www.fantasyflightgames.com/a-change-in-the-mythos/) · **2026-12-14** |
| PDF 元数据 | CreationDate `2026-11-17`；ModDate `2026-11-23`（文件落盘早于 12-14 公告） |
| 中间版 v1.1 | [官方公告 2026-07-14](https://www.fantasyflightgames.com/arkham-grimoire-v1-1/) · [PDF](https://cdn.svc.asmodee.net/production-fantasyflightgames/uploads/2026/07/Arkham-Grimoire-v1.1_web-1.pdf)（48 页；CreationDate `2026-07-21`） |

仓库跳过了 v1.1，因此下表同时覆盖 **v1.0 → v1.1** 与 **v1.1 → v1.2**。

v1.2 封面自列相对上一版的红字变更：Activate Action（p.4）、Blood Tokens（p.6）、Heal（p.13）、Predator（p.19）、Triggered Abilities（p.24）、Campaign Guide and Card Errata（p.42）、The List of Taboos（p.43）、Ultimatums and Boons（p.44–45）、Encounter Set Icon Reference（p.47）。

---

## 时点用语 when / if / at / after / would

对照 v1.0 本地抽出与 v1.2 PDF 原文：

| 用语 | v1.2 相对 v1.0 | 页码 |
|---|---|---|
| **when** | 定义句未改：指定时点/触发条件 **initiate 之后、对局面产生影响之前**；when 能力 **打断** 该时点。 | v1.0 p.25 → v1.2 p.25 |
| **after** | 定义句未改：该时点/触发条件 **完全结算之后、进入下一步之前**。 | v1.0 p.4 → v1.2 p.4 |
| **at** | 定义句未改：与该时点/触发条件的结算 **同时**；**if** 按条件式 **at**；at/if 插在同条件的 when 与 after 之间。 | v1.0 p.5 → v1.2 p.5 |
| **if** | At 词条未改。Triggering Condition 在 **v1.1** 起把 *“the first time”* 与 *if* 并列，一律按条件式 **at**。v1.0 只写 *if*。 | v1.2 p.24 |
| **would** | 仍不是独立词条；见 **Instead**。*would* 仍表示替换触发条件，且优先于同条件、不含 would 的能力（例：*When X would occur* 先于 *When X occurs*）。 | v1.0 p.14 → v1.2 p.15 |
| Nested Sequences 三步 | 未改：when 打断 → 结算时点及同时的 at/if → after。 | v1.0 p.17 → v1.2 p.18 |

**结论**：when / after / at / if / would 的核心定义句 **没有改写**。唯一与 if 相关的原文增量是 Triggering Condition 把 *the first time* 收进与 if 相同的 at 处理。Mythos 1.4 步骤与流程图上的 **一个** `[free]` 玩家窗（1.4 之后、1.5 之前）与 v1.0 相同；未见「每抽一张遭遇牌后新开玩家窗」的原文。

---

## 影响本仓库实现或译名的条目

下列对照以官方 PDF 为准。引擎行为与未点名卡牌翻译 **本次不改**；只把差异记在参考目录。

### 1. Heal（v1.2 p.13 · 封面红字）

v1.0 / v1.1 仍写：治疗量超过牌上现有伤害/恐惧时，能去尽去；未去掉的部分视为治疗 **“in excess”**。

v1.2 删去 *in excess*，改为：

> If a card is healed for more damage or horror than it currently has on it, remove as much of the indicated amount as possible.  
> A card at its maximum health and/or sanity cannot be healed.  
> The amount of damage/horror healed is equivalent to the number of damage/horror tokens removed by the effect.

官方说明：满血/满神智时不能再治疗；影响 Carolyn Fern 等「治疗后」类反应。  
仓库：`seq.effect.heal` 已铸造；`composition_dry_runner` 对无伤/无恐目标不视为可治疗。后续若接 Carolyn 类钩，应以 **实际移除的标记数** 为准，不要再按 v1.0 *in excess* 解释。

### 2. Search（v1.1 新增词条 · v1.2 p.21）

v1.0 词汇表 **没有** Search 专条（仓库 [`terminology-zh.md`](terminology-zh.md) 的搜寻规则当时主要对齐旧 RR/FAQ 与引擎注释）。v1.1/v1.2 补上，要点：

> When a player is instructed to search for a card, that player looks at all of the cards in the searched area without revealing those cards to other players.  
> If an effect searches an entire deck, the deck must be shuffled upon completion of the search.  
> When resolving a search effect, a player is obligated to find the object of the search should one or more eligible options be found…  
> While cards are in the process of being searched, they are not considered to have left their current game area.

与现有设计可能不一致、需后续单独裁定（本次不改引擎）：

- 设计/术语写「搜牌库须洗（整库 **或顶 N**）」；Grimoire 专条只写 **整库** 搜完须洗。顶 N 是否洗，专条未写。
- 专条要求：搜到合格对象则 **必须找到**（不能空过）。
- 搜寻过程中牌 **仍视为留在原区域**。

简中规范名仍是 **搜寻**；本词条补的是规则出处，不是改译名。

### 3. Action · “take” an action（v1.1 增补 · v1.2 p.3）

v1.0 Action 词条没有「立即采取行动」专段。v1.1/v1.2：

> Some card abilities instruct an investigator to immediately “take” an action. … immediately gain and then spend an action … These effects resolve immediately even if they occur outside of that investigator’s turn.  
> If an investigator engaged with one or more enemies resolves an ability that causes them to “take” an action, they trigger attacks of opportunity from those enemies.

影响 Daniela Reyes（2026 Core，`12001`）等「视为立刻 Fight」类效果：是否算 take an action、是否引发借机攻击。本次不重译该卡。

### 4. Activate Action（v1.1 已有 AOO 句 · v1.2 封面再标）

v1.0 激活词条 **没有** 借机攻击句。v1.1 起补上；v1.2 把该句挪到能力来源列表之前，并把发起对象写成 **action triggered ability**：

> An activate action provokes attacks of opportunity unless it is also another action type. *(For example, triggering the [action] ability on Cosmic Flame counts as both an activate action and a fight action, and thus does not provoke an attack of opportunity.)*

### 5. Triggered Abilities · 可触发来源（v1.2 p.24 · 封面红字）

v1.0 / v1.1 的 Triggered Abilities 没有来源列表。v1.2 增补，与 Activate Action 同源：

> An investigator is permitted to trigger abilities from the following sources:  
> A card in play and under their control. This includes their investigator card.  
> A scenario card that is in play and at the same location as the investigator. This includes the location itself, encounter cards placed at that location, and all encounter cards in the threat area of **any** investigator at that location.  
> The current act or current agenda card.

影响 Eligibility：谁能从哪张牌上触发能力。本次不改引擎。

### 6. Skill Tests · queued skill tests（v1.1 增补 · v1.2 p.22）

v1.0 词汇表 Skill Tests **没有** 这段。v1.1 起（官方公告称此后用 **queued** 区别于 nested sequences）：

> A skill test cannot initiate during another skill test. If during the resolution of a skill test another skill test would initiate, instead the second skill test is queued and does not initiate until the first skill test has finished resolving.  
> If the first skill test in a queue was part of an action, any subsequent skill tests do not initiate until that action has finished resolving.

旧 ArkhamDB 镜像已有相近句（无 *queued* 一词）。引擎若仍按「检定中再开检定」处理，应以 **排队、先完成后开** 为准，且首检定若属某行动，后续检定等到该 **行动** 结束。本次不改引擎。

### 7. Reward（v1.1 改写 · v1.2 p.20）

v1.0：奖励牌加入 **player cards 收藏**（未写永久、未写可用于今后任意牌组）。  
v1.1/v1.2：奖励由 **player** 获得；解锁后 **permanently** 加入该玩家收藏，可用于今后构筑的任意牌组。影响战役奖励归属，不影响当前 Core 竖切战斗核。

### 8. Blood Tokens（v1.2 新增 · p.6）与 Predator（v1.2 新增 · p.19）

Children of Blood 机制进入词汇表。Blood token：检定中揭示的第一枚为「–1. Reveal another token. If this skill test fails, seal 1 blood token revealed during this test on the performing investigator.」；其后每枚「–1. Reveal another token。」单名调查员至多封印 3 枚；袋中至多 12 枚。  
Predator：敌人阶段、猎手移动之后、敌人攻击之前，每个未横置且未交战的 predator 对同地点、非 *Elite*、攻击值低于自身的敌人造成 1 伤害；多名候选时打剩余生命最低者。

**译名**：项目术语表尚未登记 Blood Tokens / Predator 的简中规范名。本次不新造译名，待用户补表。

### 9. Choose / “must”（v1.1 公告澄清）

官方 v1.1 公告：词汇表不再单列旧版 *must*；凡 **choose** 默认须选出能改变局面的选项，除非文本用 **may** 解除。Target 词条仍要求：目标状态不能被该效果改变则不是合法目标。与仓库「choose 须有可改变的合法目标」方向一致；本次不改 IR。

### 10. 卡牌勘误与禁限（只记账，不改翻译）

v1.1 卡牌勘误（仓库 imported 里已有条目、且本次不重译）：Endurance 增加 wild 图标；Scrape By 成功改为 succeed by 0。  
v1.2 增补：2026 Core **Daniela Reyes** 老年印改为 *You **may** deal 1 damage…*；另有 Machete、Glassing、Hidden Shelter（改为 Forced）、Lie in Wait、Hunter’s Instinct 等（部分属调查员包，不一定在 `core_2026` 导入范围）。  
v1.2 禁限为可选：Scrape By +2 经验等。  
个人版 [`personal-card-text.md`](personal-card-text.md) 里的 Daniela 是 Chapter One / EotE **08001**，与 2026 Core **12001** 不是同一张印刷。

### 11. 页码（引擎常查）

| 主题 | v1.0 | v1.2 |
|---|---|---|
| Drawing Cards | p.9–10 | **p.10**（正文未改；1.4 交叉引用改为 p.28） |
| Heal | p.13 | p.13 |
| Hidden | p.13 | **p.14** |
| Instead / would | p.14 | **p.15** |
| Nested Sequences | p.17 | **p.18** |
| Search | （无专条） | **p.21** |
| Skill Tests | p.21 | **p.22** |
| Triggered Abilities / Triggering Condition | p.23–24 | **p.24** |
| When | p.25 | p.25 |
| Timing and Gameplay / Mythos 1.4 | p.27–29 | **p.28–30** |
| Skill Test Timing | p.30 | **p.31** |
| Initiation Sequence | p.31 | **p.32** |
| Notes and Errata / FAQ | p.41 | **p.42** |
| Quick Reference | p.47 | **p.49** |

Drawing Cards、空库重洗+恐惧同时、同时抽牌按入手顺序结算显现：v1.2 与仓库 v1.0 摘录 **同文**（仅页码与 1.4 交叉引用变化）。

---

## 本次同步范围

- 更新参考目录的版本标注、索引、策展摘录。  
- **不**把 v1.2 PDF 或全文 Markdown 放入仓库。  
- **不**改引擎行为、不改未点名卡牌翻译、不改设计文档里大量历史页码引用（那些仍指向 v1.0 抽出；查现行条文以本文件 + 官方 PDF 为准）。
