# 个人版卡面改写（Personal Card Text）

> **性质**：仓库维护者个人版；**不是**官方 errata / FAQ。  
> **用途**：让「持续效果 / 延时 / 仍投入才生效 / `may` 辖域 / 取消攻击时点 / 抽取与抽出时点」从描述自明，供编译与引擎落地。  
> **引擎落地（已裁决 2026-11-28）**：卡面效果实现 **必须** 按本文件个人版正文；官方印刷 / ArkhamDB / FAQ 仅作 **对照**，不直接驱动编译或运行时。  
> **对照栏**：各卡仍保留官方印刷（及 FAQ 摘要）以便对照；与个人版冲突时以个人版为准。

---

## 术语改写 · Fight / Attack / Combat

官方/第三方简中常把三者都压成「攻击／战斗」，引擎与卡面不可区分。个人版正文与文档统一：

| English | 简中 | 用途 |
|---------|------|------|
| **Fight** | **战斗** | 行动类型 / 粗体指示符；`action_type`；effects 里 Fight perform |
| **Attack** | **攻击** | Fight perform 的结算物（*this/that attack*）；亦敌人攻击 / `seq.enemy.attack` |
| **Combat** | **武力** | 技能 `[combat]` / 武力技能值（对齐意志/智慧/敏捷） |
| **attack attempt** | **攻击尝试** | 调查员攻击过程中的武力技能检定（平行「躲避尝试」）；**禁**「战斗尝试」 |

例：*Fight. This attack uses [agility]…* → **战斗。**本次**攻击**使用敏捷……（Fight perform → 结算为攻击）；*Cancel that attack* → 取消该次**攻击**（≠ 取消 `action_type`）。

---

## 术语改写 · 抽取 / 抽出（已裁决 2026-12-23）

个人版把抽牌手续拆成两个词。官方印刷与第三方简中仍可写 *draw* /「抽取」，对照栏保留原文。

| English | 简中 | 时点 | 牌所在区 |
|---------|------|------|----------|
| **draw** | **抽取** | **抽取时** = 整条抽取流程开始 | 牌还在牌库 |
| **draw out** | **抽出** | **抽出时** = 牌已离开牌库 | 牌在**过渡区**（transit） |

- 效果句「抽取 N 张」「将其抽取」「抽取该卡牌」是发起整条抽取流程，保留 **抽取 / draw**。
- 时点句若指牌已经离开牌库，个人版改 **抽出 / draw out**。例：01565 *when you draw* → *when you draw out* /「在你抽出…时」。
- **抽出时**对应过渡区；显现、入手、G4 另算，不算抽出时。

---

## 默认模型（技能）

区划对齐 Grimoire（OQ-01-03 重裁）：投入 → **`LIMBO` / `LimboKind.COMMITTED`**（与显现用的 `RESOLVING` 分子区）。

**Constant 扩展（2026-11-20）**：`AbilityKind.CONSTANT` = 持续生效、无需 Initiation；寿命不必 in play。投入期间**持续句** → Constant + `WHILE_COMMITTED`（与隐秘 Constant + `WHILE_HIDDEN_IN_HAND`、场上 Constant + `WHILE_IN_PLAY` 同形）。LIMBO 仍不算 in play——改的是 Constant 种类定义，不是把 LIMBO 算进场。

| | 事件 | 技能 | 支援 |
|---|---|---|---|
| 区 | LIMBO/`RESOLVING` | LIMBO/`COMMITTED` | PLAY |
| 持续句 | — | **Constant** + `WHILE_COMMITTED` | Constant + `WHILE_IN_PLAY` |
| *If succeed/fail* | — | ST.7（非 Constant） | — |
| *After this test ends* | — | **延时** LISTENER @ `skill_test_ends`（ST.8 弃置后开火；提前 uncommit 取消） | — |
| 显式 lasting | — | Gain + `DURATION`（非 Constant） | — |

仅当卡面写出 **创建时刻 + 寿命**（如 *When you commit… gains … for the duration of…*）时，才编译为 **持续效果**（Gain/Lose + `DURATION`），源牌可离 LIMBO 仍活。

---

## 06111 · Daring（大胆）

### 官方印刷（ArkhamDB）

> Commit only to a skill test during an attack or evasion attempt against an enemy. That enemy gains retaliate and alert for the duration of this skill test. After this test ends, draw 1 card.

### 官方 FAQ（v2.0 · Silas 收回）

- *gains retaliate and alert for the duration…* → **持续效果**，收回手牌后仍保留至检定结束。  
- *After this test ends, draw 1 card* → FAQ 称技能能力、须坚持投入到检定结束；**引擎落地为延时**（ST.8 弃置后才 `skill_test_ends`，牌已不在 LIMBO）。Silas 提前收回 → 取消该延时。

现文未写出「投入时创建」；持续身份靠 FAQ 补丁，描述本身不自明。

### 个人版改写（对齐 FAQ 预期且描述自明）

**EN**

> Commit only to a skill test during an attack or evasion attempt against an enemy. **When you commit Daring,** that enemy gains retaliate and alert for the duration of this skill test. After this test ends, draw 1 card.

**ZH**

> 仅可投入对敌人的攻击尝试或躲避尝试中的技能检定。**投入 Daring 后，**该敌人在本次检定期间获得反击（retaliate）和警戒（alert）。本次检定结束后，抽 1 张牌。

### 引擎映射（个人版）

| 句 | 译法 | Lifetime / 条件 |
|---|---|---|
| Commit only… attack or evasion | `commit` + `commit_only.kinds: [fight, evade]` | `test_kind` 不符 → 不可投入 |
| When you commit → gains retaliate + alert | `on_commit` → Gain KEYWORD×2 | `DURATION(THIS_SKILL_TEST)`；**不**随收回手牌卸 |
| After this test ends, draw 1 | **延时** `after_test_ends` @ `skill_test_ends` | commit 武装；**提前** uncommit → 卸；ST.8 弃置后开火（不要求当时仍 LIMBO） |

竖切：`data/arkhamdb/imported/daring_06111.json` · `ADB-06111-*`。

---

## `may … and you get`（技能替换 + 修正）

### 问题

印刷常见：

> you **may use** ⟨A⟩ instead of ⟨B⟩[,] **and you get** +N skill value.

`may` 与直陈 `you get` 并用 `and` 并列时有歧义：

| 读法 | 选「不」换技能时 |
|---|---|
| A · `may` 只罩替换；`+N` 必给 | `and` 连「跳过的方面」与「仍结算的方面」——口语悬空 |
| B · `may` 罩整包（替换 **与** `+N`） | 拒绝则两边都不发生；`and` 始终连可选包内两项 |

对照已自明的印刷（**90063** Trusty Bullwhip）：

> This attack uses ⟨agi⟩ instead of ⟨combat⟩. You get +2 skill value for this attack.

两句、无 `may`：替换与 `+N` 都必结算。后文另有 *you may exhaust … **to** deal +1 **and** automatically evade*——此处 `may` 才真罩住 `and` 两边（同一 `to` 目的语）。

**个人版裁决（2026-11-22）**：对 *may use … instead of … and you get +N* 模板，采 **读法 B**——`may` 辖域含替换与 `+N`；选「不」则本句两方面都不创建。改写时把后项收进情态补语（*and get*），去掉易误导的直陈 *and you get*。

---

## 08101 · Divination（占兆）

### 官方印刷（ArkhamDB）

> [action]: Investigate. For this investigation, you may use [willpower] instead of [intellect], and you get +1 skill value. If you succeed, spend 1 or 2 charges. …

（同循环 **08090** Brand of Cthugha：*For this attack, you may use [willpower] instead of [combat], and you get +1 skill value.* ——同一模板，个人版同裁。）

### 个人版改写

**EN**

> [action]: Investigate. For this investigation, **you may use [willpower] instead of [intellect] and get +1 skill value.** If you succeed, spend 1 or 2 charges. …

**ZH**

> [行动]：调查。本次调查中，**你可以使用意志代替智慧，并获得 +1 技能值**（二者同属可选；不选则都不适用）。若成功，花费 1 或 2 充能。…

### 引擎映射（个人版）

| 句 | 译法 |
|---|---|
| may use will instead of int **and get +1** | 一次 PI 确认：接受 → 本调查 skill=will **且** +1；拒绝 → 仍用智慧、无此句 +1 |
| 成功后 spend charges / 发现线索 | 仍在检定 ST.7 等原槽；与 `may` 包无关 |

---

## 10077 · British Bull Dog

### 官方印刷（ArkhamDB）

> [action] Spend 1 ammo: Fight. You may use [agility] instead of [combat] for this attack and you get +2 skill value. This attack deals +1 damage. Ignore the aloof keyword for this attack.

（无逗号；仍是 *may use … and you get*。）

### 个人版改写

**EN**

> [action] Spend 1 ammo: Fight. **You may use [agility] instead of [combat] for this attack and get +2 skill value.** This attack deals +1 damage. Ignore the aloof keyword for this attack.

**ZH**

> [行动] 花费 1 弹药：战斗。**你可以使用敏捷代替武力，并获得 +2 技能值**（同属可选）。本次攻击造成 +1 伤害。本次攻击忽略冷漠（aloof）。

### 引擎映射（个人版）

| 句 | 译法 |
|---|---|
| may use agi instead of combat **and get +2** | 与 08101 同：一包 PI；拒绝则无替换、无此句 +2 |
| deals +1 damage / Ignore aloof | **不在** `may` 包内；发动本 Fight 即适用 |

---

## 08001 · Daniela Reyes（丹妮拉·雷耶斯）

### 官方印刷（ArkhamDB · Edge of the Earth Investigator Expansion）

> [reaction] After an enemy attacks you (except an attack of opportunity you provoked), even if that attack was canceled: Either deal 1 damage to that enemy, or automatically evade it.
> [elder_sign] effect: +1. If you were attacked by an enemy this round, you automatically succeed, instead.

**次数限制**：官方印刷 **无** *Limit once per round*（勿与 2026 Core 重印 Daniela 的不同能力混淆）。

### 问题

官方把 *even if that attack was canceled* 挂在「敌人攻击你后」一条 After-attack 上。引擎侧：

- **Cancel 不会打开一般 After-attack**——被取消的攻击 **未发起成功**，不能假装发起已完成再开 After。
- 「攻击被取消后」是 **另一条时点**，不能靠把取消情形塞进 After-attack 钩来模拟。

### 个人版改写（拆成两条共享效果体的时点钩）

**EN**

> [reaction] After an enemy attacks you (except an attack of opportunity you provoked): Either deal 1 damage to that enemy, or automatically evade it.
>
> [reaction] After an attack against you is canceled (except an attack of opportunity you provoked): Either deal 1 damage to that enemy, or automatically evade it.

**ZH**

> [反应] 一名敌人攻击你后（你引起的借机攻击除外）：对该敌人造成 1 点伤害，或自动躲避它。
>
> [反应] 对你的一次攻击被取消后（你引起的借机攻击除外）：对该敌人造成 1 点伤害，或自动躲避它。

（两条钩 **共享同一效果体**；官方无 once/round → 个人版亦不加跨钩共用次数限制。）

### 引擎映射（个人版）

| 句 | 译法 | 备注 |
|---|---|---|
| After an enemy attacks you（除 AOO you provoked） | 反应钩 @ 一般 After-attack（对你） | Cancel **不**打开此窗 |
| After an attack against you is canceled（同 AOO 例外） | 反应钩 @ **取消对你的攻击后**（新时点） | 不假装 initiate 成功 |
| Either deal 1 damage **or** automatically evade | 共享效果体：PI 二选一 → 伤害 **或** 自动躲避（`seq.effect.evade` / `mode=automatic`） | 两条钩各挂同一 Composition |

**对照（可选）**：05046 Gavriella Mizrah 同有 *even if that attack was canceled*；若采本模板可拆成「攻击你后 / 取消对你的攻击后」两条（该卡官方另有 *Limit once per round*，跨钩共用）。本文件不展开其全文。

---

## 09072 · Chuck Fergus（查克·弗格斯）

### 官方印刷（ArkhamDB · The Scarlet Keys · Taboo 首条）

> When you play a Tactic or Trick event, exhaust Chuck Fergus: Choose one -
>
> - That event gains: "Fast. Play only during your turn."
> - That event costs 2 fewer resources to play.
> - You get +2 skill value while performing a skill test during the resolution of that event.

### 问题

印刷用 *When you play… gains Fast* 易被读成：先按 **无 Fast** 的 `PLAY_CARD` 发起（已评估 Play 行动花费）→ 再在发起/结算中「获得快速」。则：

1. **行动花费已在发起路径上定死**，后加的 Fast **盖不住整个发起**（广义打出），无法减免那 1 点 Play action。
2. 用 Would / 「提前批时序」假装改写已开的发起，违背「时点只由可执行结算产生；有效性不过则无发起时点」。

FAQ（2024-03）：Chuck 给的 Fast **不能**用来在回合外打出——须卡面自带回合外许可；Taboo 已写 *Play only during your turn*。

### 个人版改写（Constant · 额外费用 → 可选发起路径）

印刷 *choose one* → 个人版 **选路径**（互斥）。+2 skill value = **无类型**检定结果轴修正（不改调查员印刷技能）。

**EN**

> **Constant** — While Chuck Fergus is ready and in play, you have **additional ways** to play a Tactic or Trick event from your hand. As an **additional cost** to initiate on one of these paths, exhaust Chuck Fergus and choose **one**:
>
> - **Fast path:** That initiation uses **Fast** (*Play only during your turn*) for the **entire** play initiation: it does **not** cost a Play action.
> - **Cheap path:** That initiation costs **2 fewer resources** (floored at 0). Resource feasibility uses the reduced cost. Play-action cost is unchanged (not Fast).
> - **Boost path:** You get **+2 skill value** (untyped test-result axis) while performing a skill test during the resolution of that event. This does **not** change your printed typed skills (willpower/intellect/combat/agility).
>
> These are **not** Would rewrites of a default Play-action initiation.

**ZH**

> **Constant** — 当 Chuck Fergus 在场且未横置时，你有 **额外的** 打出 Tactic / Trick 事件的发起路径。走其中一条时，以 **额外费用** 横置 Chuck Fergus 并 **选一**：
>
> - **快速路径：** 该次发起全程按 **快速**（*仅可在你的回合打出*）：**不**花费 Play 行动。
> - **减费路径：** 该次发起的资源费用 **减少 2**（不低于 0）；可行性按折后费用判断。Play 行动花费不变（不是快速）。
> - **加值路径：** 在该事件结算期间进行技能检定时，你得到 **+2 技能值**（**无类型**·只叠检定结果轴）。**不**改调查员印刷的带类型技能（意志/智慧/武力/敏捷）。
>
> 这 **不是** 对默认行动打出发起的 Would / 时点改写。

### 引擎映射（个人版）

| 句 | 译法 | 备注 |
|---|---|---|
| Constant · ready in play | `AlternatePlayGrant` 目录（`chuck_grants`） | 通用路径模型；寿命随 Chuck ready |
| additional cost: exhaust Chuck | `AdditionalCost::Exhaust` 挂路径 | 发起有效性阶段评估/支付 |
| choose Fast | `chuck_fast` · `FastWindow` + `DuringControllerTurn` | `play_action_cost = 0`；可发起须 Fast/玩家窗+回合 |
| choose −2 resources | `chuck_cheap` · `resource_cost_delta = -2` | 任意允许的 `PLAY_CARD`；可行性常时刷新 |
| choose +2 skill value | `chuck_boost` · `SkillModKind::UntypedTestValue` +2 | FoldStat `stat=skill_value`；**勿**写成 typed combat 等 |
| kinds still PLAY_CARD | 打出不是能力 | 06 §4.2 |
| **禁止** Would | `is_would_rewrite ≡ false` | prefs |

竖切 / 通用：`arkham_rules::initiation` · `AlternatePlayGrant` / `offer_play_paths` / `chuck_*`。  
走查：[39-chuck-initiation-path](../design/39-chuck-initiation-path.md)。

---

## 05319 · "You owe me one!"（你欠我一次！）

### 官方印刷（ArkhamDB）

> Look at another investigator's hand. You may play a non-weakness card in that investigator's hand, under your control. If you do, you and that investigator each draw 1 card.

### 个人版

**不改写**。对照：打出他人牌 → 控制权改为**发起者**（非默认所有者）；资源费用仍发起者独付（正文未开共付）。

---

## 08016 · Bob Jenkins（鲍勃·詹金斯）

### 官方印刷（ArkhamDB）

> At any time, an investigator at your location may reveal to you the [[Item]] assets in their hand.  
> You may take an additional action during your turn, which can only be used to play an [[Item]] asset from the hand of an investigator at your location, under their control. (Both investigators may spend resources to pay its cost).  
> [elder_sign] effect: +1 for each [[Item]] asset you control.

### 个人版

**不改写**。对照：

| 句 | 引擎 |
|---|---|
| under **their** control | 所有者默认控制；落其玩家区；**不必** SetController 改写 |
| Both … spend resources | **PayContribution** PI 分摊（≠ FoldCost）；见 [43 §3.2.2](../design/43-initiation-flow.md) |
| additional action | 发起者行动费；共付只谈资源 |

---

## 08116 · Talisman of Protection（护身符）

### 官方印刷（ArkhamDB）

> Fast. Play only during your turn.  
> Play Talisman of Protection under the control of any investigator at your location.  
> [reaction] When you assign damage and/or horror that would defeat you, discard Talisman of Protection: Cancel up to 2 of that damage and/or horror.

### 个人版

**不改写**——官方正文已自明。对照用途：支援打出默认「入所有者游戏区」被本句改写为「入所选同地点调查员 play area + 控制者」；选人 = PI，非 nest。见 [43 §3.2](../design/43-initiation-flow.md)。

---

## 02003 · Jenny Barnes（珍妮·巴恩斯 · The Dilettante）

### 官方印刷（ArkhamDB）

> You collect 1 additional resource during each upkeep phase.

### 问题

- 印刷用 **collect**，与资源 **gain** / Beast「cannot gain…」「cannot modify the amount…」用语不齐。
- **01039 Deduction** FAQ：**additional** = 对原有效果数量的修正（Fold）；仍是 **一次** 效果，不是第二次 Gain。个人版只做 **collect → gain** 用词归一，**不**把句式改写成显式 modify 长句。
- 与 **98003** 的配合仍靠 **additional**＝数量修正（Fold），由 Beast 第二禁令挡住；框架保养基础收取仍允许。

### 个人版改写

**EN**

> You gain 1 additional resource during each upkeep phase.

**ZH**

> 在每个保养阶段，你获得 1 额外资源。

### 引擎映射（个人版）

| 句 | 引擎 |
|---|---|
| gain 1 **additional** resource（upkeep） | **FoldStat** +1 叠在框架保养资源收取量上（additional ≠ 第二次 Gain） |
| 相对印刷 | 仅 **collect → gain**；句式不变 |

（本条仅文档对照，引擎接通另开。对照：98003。）

---

## 98003 · Sacrificial Beast（献祭之兽）

### 官方印刷（ArkhamDB）

> Jenny Barnes cannot gain resources via card effects.

### 官方 FAQ（ArkhamDB / rules form · 2018-02-17）

> Q: Sacrificial Beast indicates Jenny cannot gain resources through card effects. Is Jenny's own effect of collecting an additional resource in upkeep considered gaining resources through a card effect…?
>
> A: Yes, the additional resource collected from Jenny’s ability is still a resource gained via a card effect, so while Sacrificial Beast is in play, you will not collect the additional resource from Jenny’s ability.

### 问题

- **01039 Deduction** FAQ：**additional** = 修正原有效果的数量（Fold）；仍是 **一次** 效果，不是第二次 Gain。
- 官方 Beast FAQ 把 Jenny「collect 1 additional」当成「via a card effect」的 **Gain**，把 Fold/修正量并进 Gain，与上述模型冲突。
- 个人版拆成两条禁令：(1) 不能通过卡牌效果 **获得** 资源；(2) 卡牌效果不能 **修正** 她将获得的资源数量。框架保养阶段的基础资源收取仍允许；Jenny 的 additional 按数量修正（Fold）禁止，不当第二次 Gain。见 **02003** 个人版。

### 个人版改写

**EN**

> Jenny Barnes cannot gain resources from card effects, and card effects cannot modify the amount of resources she would gain.

**ZH**

> Jenny Barnes 不能通过卡牌效果获得资源，且卡牌效果不能修正她将获得的资源数量。

### 引擎映射（个人版）

| 句 | 引擎 |
|---|---|
| cannot gain resources from card effects | RESTRICTION / Forbid：卡牌效果来源的资源 **Gain** 入口 |
| cannot modify the amount she would gain | Forbid：卡牌效果对资源获得量的 **FoldStat**（覆盖 Jenny 保养「gain 1 additional」／02003） |
| framework upkeep base resource | 非卡牌效果 → 仍收取 |

（不铸 `seq.card…`；本条仅文档对照，引擎接通另开。）

---

## 01023 / 01523 · Dodge（躲避）

### 官方印刷（ArkhamDB）

> Fast. Play when an enemy attacks an investigator at your location.
> Cancel that attack.

### 问题

印刷 *when an enemy attacks* 未区分 PreImpact / 发起后。**Cancel that attack** 只能在攻击尚未成功发起时生效；挂 WHEN（发起 impact 后）已晚。同模 **12026** Counterattack 官方用 *before resolving that attack* 钉死结算前。

### 改写

**EN**

> Fast. Play when an enemy **would attack** an investigator at your location.
> Cancel that attack.

（不给中文版：现有简中不规范，不以中文为对照源。）

### 引擎映射

| 句 | 译法 |
|---|---|
| Play when an enemy would attack … at your location | hook **`(seq.enemy.attack, simultaneous, timing_word=would)`** + Cond 目标与控制者同地点 |
| Cancel that attack | Nest `seq.interrupt.cancel` @ current sequence |

（对齐 **12026** Counterattack 的 Cancel 锚。）

---

## 01078 / 01578 · Cunning Distraction（狡黠干扰）

### 官方印刷（ArkhamDB）— **不改描述**（静默吃掉默认）

> **Evade.** Automatically evade all enemies at your location.

### 引擎映射（01578 已落地）

| 句 | 译法 |
|---|---|
| **Evade.** | `action_type: evade`（能力属性）；**禁止**默认挂 `seq.action.evade` |
| Automatically evade all enemies at your location | 仅 **`seq.effect.evade`** `mode: automatic` + **`enemy:`** `each_in{at:location_of(controller)}`（**无** Ask；**非** `engaged_with`；**禁** `env.target`） |

01078 同文；本批 rcore 只落 01578 IR（01078 imported 尚无 `ability_spec_ir`）。

---

## 01565 · Ward of Protection（守护结界）

已译条目。原码 **01065** 尚无 `ability_spec_ir`，本条不新开该卡翻译；中文对照取 01065 的 ArkhamDB 简中。

### 官方印刷（ArkhamDB）

> Fast. Play when you draw a non-weakness treachery card.  
> Cancel that card's revelation effect. Then, take 1 horror.

### 第三方简中（01065 对照，非个人版）

> 快速。在你抽取一张非弱点的诡计卡牌时打出。  
> 取消该卡牌的显现效果。然后，受到1点恐惧。

### 问题

印刷 *when you draw* /「在你抽取…时」没有把时点钉在牌已离开牌库之后。该窗应对 **抽出时**：诡计已在**过渡区**，显现尚未开始。若仍写「抽取」，会读成整条抽取流程开始、牌还在牌库。

### 个人版改写

**EN**

> Fast. Play when you **draw out** a non-weakness treachery card.  
> Cancel that card's revelation effect. Then, take 1 horror.

**ZH**

> 快速。在你**抽出**一张非弱点的诡计卡牌时打出。  
> 取消该卡牌的显现效果。然后，受到1点恐惧。

### 引擎映射（个人版）

| 句 | 译法 |
|---|---|
| Play when you draw out a non-weakness treachery | 抽出时；牌在过渡区。IR hook `(seq.enter_hand, simultaneous, timing_word=when)` |
| Cancel that card's revelation effect. Then, take 1 horror | 效果体不改；Cancel 显现后 Then 恐惧 |

---

## 已译条目里保留的「抽取」

下列已译卡中文对照里的「抽取」都是发起整条抽取流程，牌尚未因该句进入过渡区。个人版不改成「抽出」。未译卡（含 01065、12005、12065）不新开。

| 卡 | 句子 | 时点 |
|---|---|---|
| 01012 / 01046 / 01075 / 01124 / 01126 / 01178 / 12004 / 12060 | 抽取 N 张卡牌 | 抽取流程开始；牌还在牌库 |
| 01063 | 找出一张法术并将其抽取 | 查找结束后开始抽取该牌；牌仍在牌库顶 3 张 |
| 01123 | 抽取异教徒牌库顶的卡牌 | 抽取流程开始；牌还在该牌库顶 |
| 01176 | 抽取该卡牌 | 查找牌库后开始抽取；牌还在牌库 |
| 01106 | 调查员队长抽取该敌人 | 弃牌找到后开始抽取该敌人；牌在遭遇弃牌堆，尚未进过渡区 |
| 01171 | 找出并抽取一个异教徒敌人 | 查找后开始抽取；牌在遭遇牌库或弃牌堆，尚未进过渡区 |

已有个人版原先没有「抽取 / 抽出」。01565 是本次唯一把「牌已离开牌库」的抽牌时点改成「抽出 / draw out」的已译卡。

---

## 变更记录

| 日期 | 卡 / 主题 | 摘要 |
|---|---|---|
| 2026-12-23 | 抽取 / 抽出 · 01565 | 抽取 = draw，流程开始且牌在牌库；抽出 = draw out，牌在过渡区。01565 个人版改为抽出 / draw out |
| 2026-12-23 | 01565 hook | 抽出时改订 `(seq.enter_hand, simultaneous, when)`；不再订 `g1_draw` |
| 2026-12-14 | 01078 / 01578 Cunning | 目标键 `env.enemy`（非 `target`）；无 Ask / 非 engaged 候选；`each_in{at:location_of(controller)}` |
| 2026-12-11 | 01078 / 01578 Cunning | 不改描述；`action_type: evade` + 仅 automatic evade；禁默认躲避尝试 |
| 2026-12-11 | Fight / Attack / Combat | 战斗 / 攻击 / 武力；禁「战斗尝试」；Fight perform 结算为攻击 |
| 2026-12-10 | 01078 / 01578 Cunning Distraction | Action=能力属性；IR `seq.effect.evade` `automatic` |
| 2026-12-10 | 01023 / 01523 Dodge | *would attack*；IR hook WOULD（取消攻击 PreImpact；对齐 Counterattack） |
| 2026-12-07 | 02003 Jenny Barnes | 个人版仅 collect→gain 用词归一；additional 仍＝Fold（对齐 01039 / 98003） |
| 2026-12-07 | 98003 Sacrificial Beast | 个人版拆 Gain 禁与数量修正禁；Jenny additional＝Fold，非第二次 Gain；官方 FAQ 不兼容 |
| 2026-12-01 | 05319 / 08016 | 无改写；打出他人牌控制权 + 08016 共付对照 |
| 2026-12-01 | 08116 Talisman | 无改写；登记为控制者改写锚（官方 SoT） |
| 2026-11-30 | 09072 Chuck Fergus | 补 +2 无类型检定技能值路径；分清 untyped `skill_value` vs typed 调查员技能；`AlternatePlayGrant` 通用化 |
| 2026-11-28 | 09072 Chuck Fergus | Constant 额外费用→可选路径：Fast（广义打出）与 −2 资源（可行性折算）；非 Would |
| 2026-11-28 | 页眉裁决 | 引擎/卡面效果落地 **必须** 跟个人版；官方印刷仅对照 |
| 2026-11-28 | 08001 Daniela Reyes | 「even if canceled」拆成 After-attack + After-cancel 两条钩，共享效果体；官方无 once/round |
| 2026-11-23 | After this test ends | 改裁为延时 @ `skill_test_ends`（ST.8 弃置后；提前 uncommit 取消） |
| 2026-11-22 | may…and you get | 裁决读法 B；08101 / 10077（及同模 08090）个人版改为 *and get* |
| 2026-11-20 | Constant | 扩展：持续句可 Constant + 非 in-play 寿命（含 `WHILE_COMMITTED`） |
| 2026-11-19 | 区划 | 投入进 LIMBO/`COMMITTED`；与 `RESOLVING` 分子区（对齐 OQ-01-03 重裁） |
| 2026-11-19 | 06111 | 个人版加 *When you commit* /「投入后」，显式创建持续；抽牌句仍绑投入 |
