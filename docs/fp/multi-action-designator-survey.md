# Survey · Designator + multi perform（Flurry / Butterfly / One-Two / Testing Sprint）

供 Crystal 对照。**未改仓库 / 未 push。**  
**规范逻辑：** [`action-designator-normative-logic.md`](./action-designator-normative-logic.md)  
**五卡总观（IR+改写）：** [`multi-card-designator-treatment.md`](./multi-card-designator-treatment.md)  
相关：`internal/one-two-punch-60117-60132-action-vs-effects.md` · 术语 Fight=战斗 / Attack=攻击 / 禁「战斗尝试」。

## 硬规则锚（RR · Action Designators）

RR：*Activating such an ability performs the designated action as described in the rules, but modified in the manner described by the ability.*  
（Grimoire 同义：*perform the effects of the designated action(s) as described in the rules, modified according to that ability’s text.*）

- **标示词** = 本能力按该行动**种类**发动（AOO 等）；RR：*performs the designated action … **modified in the manner described by the ability***。
- **纠正（01078）**：**有标示词 ≠ 一定跑完整默认程序**（躲避尝试 / 战斗攻击检定等）。正文可以**整段替换**默认步骤。
- **01078 Cunning Distraction：** EN `Evade. Automatically evade all enemies at your location.`｜ZH `躲避。自动躲避你所在地点的所有敌人。` → 有 **Evade.**，但结算是 **自动躲避**（无躲避尝试、无检定）；**不**跑默认 evade 程序。
- **缺省判定：** 正文沉默才走完整默认；正文写出替代结算（*Automatically evade* / *take a fight action*…）→ **以正文为准**，不先插入未被提到的默认尝试。
- Fight 有名结算物 → **攻击**；禁「战斗尝试」。

## 印刷摘录

### One-Two Punch · 60117 / 60132

> **60117:** Fight. You get +1 [combat] for this attack. If you succeed, you may fight that enemy again. You get +2 [combat] and deal +1 damage for that attack.  
> **60132:** Fight. You automatically succeed and deal +1 damage for this attack. You may fight again. You get +3 [combat] and deal +2 damage for that attack.

### Butterfly Swords · 08025 / 08030

> **08025:** [action]: Fight. You get +1 [combat] for this attack. After this attack, you may exhaust Butterfly Swords to fight again, adding your [agility] to your skill value for that attack. That attack deals +1 damage.  
> **08030:** [action]: Fight. You get +2 [combat] for this attack. After this attack, you may fight again, adding your [agility] to your skill value for that attack. If both attacks are successful, you may exhaust Butterfly Swords to have the second attack deal +1 damage.

### Flurry of Blows · 10037

> Play only if you control a Melee asset. As an additional cost to play Flurry of Blows, spend an action.  
> Fight. Choose a Melee asset you control and take an immediate fight action with that asset (without paying its [action] cost). You may repeat this effect up to three times. After the final attack resolves, if it is your turn, end your turn.

### Testing Sprint · 10047

> As an additional cost to play Testing Sprint, spend an action.  
> Investigate. One at a time, investigate your location and each connecting location once each in ascending order of shroud, until you either fail to investigate or successfully investigate each eligible location.

（FAQ 2.5：失败一次即停，不扫完全部地点。）

---

## 描述问题（印刷）

| 卡 | 指示符 | 多段怎么写 | 主要毛病 |
|----|--------|------------|----------|
| **One-Two** | Fight. ×1 | *fight again* + *this/that attack* | Fight 动词占第 2 拳槽；与 Attack 名词抢概念；L0 *If you succeed, you may fight* 像 ST.7 嵌套 |
| **Butterfly** | Fight. ×1（Activate） | *After this attack… fight again* + *that attack* | 同病（*fight again*）；但门闩是 *After this attack*（顺序较 One-Two L0 清楚） |
| **Flurry** | Fight. ×1 | *take an immediate fight action*… repeat；收尾 *final attack* | 明示 **fight action**（嵌套武器 Fight 能力），又用 *attack* 收尾；外层 Fight. 与内层 fight action 两级 |
| **Testing Sprint** | Investigate. ×1 | 小写 *investigate* 循环地点 | 用词一致（指示符=动词族）；多段是「调查过程」重复，不混第二名词 |

**光谱（描述清晰度）：** Testing Sprint（干净）→ Butterfly（有 After，仍 *fight again*）→ One-Two（成功门闩贴 ST.7）→ Flurry（明示 take fight action，模型最重）。

---

## 观点 · `action_type` vs `effects`

### 共同读法

四卡都是：**一个**粗体指示符 → **一个** `action_type`；多段在 **`effects`**。

| 卡 | `action_type` | effects 里实际跑什么 |
|----|---------------|----------------------|
| One-Two | Fight | Fight perform ×1–2 → 各结算 **一次攻击** |
| Butterfly | Fight（Activate 通道） | 同上；第 2 次另付 exhaust（L2）或无 exhaust（L5 再可选 exhaust 加伤） |
| Flurry | Fight（Play；另付 +1 action） | 最多 ×3：**对所选 Melee 资产 take fight action**（跑该资产 Fight 能力，免其 [action]）；收尾结束回合 |
| Testing Sprint | Investigate（Play；另付 +1 action） | 对地点队列 **逐次 investigate perform**（各一次调查检定），失败即停 |

### 分层不要塌

1. **指示符 ≠ 次数。** `action_type` 计数永远是能力属性 ×1；次数只在 effects。
2. **Fight vs Attack（仅战斗系）。** 指示符/perform 叫 Fight；有名结算物叫 Attack。印刷 *fight again* 是描述债，不是第二指示符。
3. **Flurry 例外档。** 正文 *take an immediate fight action* = effects 里 **嵌套完整 Fight 能力**（武器上的 Fight.），不是「只再结算一次攻击」的轻量句。外层 Fight. 仍只标事件类型（AOO 等）；内层才是资产 Fight perform。
4. **Testing Sprint 对照。** Investigate. + 重复 *investigate* = 同族动词，无第二术语；改写压力小于 One-Two/Butterfly。
5. **Double + 额外行动费（Flurry / Sprint）。** 额外 action 是 **Play 通道费**，不进 AbilitySpec perform；也不等于「指示符写了两次」。

### 个人改写压力（仅观点，未点选）

- **One-Two / Butterfly：** 第 2 段改 *attack again*（或显式 After this attack resolves…），去掉 *fight again*。
- **Flurry：** 保留 *take fight action*（机制需要）；可加一句外层指示符只赋类型、内层为资产 Fight——或个人版拆「选用 Melee 的 Fight 能力并结算其攻击」。
- **Testing Sprint：** 印刷已可编译；最多钉「每次 = 一次调查 perform / 检定」。

---

## 「改默认」vs「默认 + 另加」——卡面能否区分？

### 对 Crystal 主张的正面回应

**RR 不提供二元开关。** 只有一句：*performs the designated action … **but modified in the manner described by the ability**。*  
「改参数 / 换技能」和「默认跑完再另开一段」在 RR 里**同属** *manner described*——**不是**规则书里两个互斥标签。  
因此：若要求「仅凭卡面 + RR 形式系统、零惯例」唯一判定，**主张成立：无法机械二分。**

**但卡面并非全盲。** AH 句法惯例能在多数句上给出可操作读法（仍是惯例+平行卡，不是 RR 新条款）：

| 句法信号 | 通常读法 | 例 |
|----------|----------|-----|
| *instead of / rather than* | **改**默认程序的某一参数/步骤 | *uses [agility] instead of [combat]* |
| *for this/that attack*、*+N [combat]*、*deals +N damage*、*automatically succeed* | **改**本次攻击实例（仍在同一次 Fight perform 内） | Butterfly / One-Two 第 1 拳 |
| *After this attack* / *After … resolves* | **默认攻击先完整结算，再另加**后续 | Butterfly；Flurry 收尾 *After the final attack* |
| *One at a time … until* | **同一能力内**对默认程序做**循环/队列**（改「对谁、几次」），不是「一次默认 + 无关新效果」 | Testing Sprint |
| *take a … action* / *take an immediate fight action* | **另启完整行动/能力**（嵌套），不是轻量「再改同一攻击」 | Flurry |
| *additional cost* | **费用层**，不改效果是改还是加 | Flurry / Sprint 多付 1 action |
| **缺省**（仅标示词） | **纯默认**基础程序 | 光秃 **Fight.** |

### 四卡落点

| 卡 | 能从印刷看出什么 | 缺口 |
|----|------------------|------|
| **Butterfly** | *+combat for this attack* = 改第 1 次攻击；***After this attack*** = 明确「默认攻击完 → 另加」 | *fight again* 用词仍糊 |
| **Sprint** | *One at a time, investigate …* = 调查程序按地点队列重复 | 「几次 Investigate 行动」vs「一次能力内多次调查」靠标示词×1 + 惯例，RR 未钉标签 |
| **Flurry** | *take an immediate fight action* = 正文规定结算物是**嵌套 fight action**；外层 Fight. 仍加载「本能力算 Fight」 | 外层是否还跑一次「徒手默认 Fight」？印刷**几乎否定**（效果句从头就是 choose Melee + take fight action）——属**正文重写方式**，不是「默认徒手 + 另加」 |
| **One-Two L0** | *+1 for this attack* = 改第 1 次攻击 | ***If you succeed, you may fight again*** **无 After**：看不出是 ST.7 成功后果还是「攻击结束后另加」——**印刷缺口最大**；靠嵌套检定禁令 + FAQ「顺序攻击」惯例补，不是卡面自明 |

### IR / 翻译缺省（印刷歧义时）

1. **标示词在 → 默认加载该行动程序**（不问设计师口头）。  
2. 绑 *this/that attack*（或调查等价物）的句 → **改该次 perform**。  
3. *After …* / 明确顺序 → **先完整 perform，再另段**。  
4. *take a … action* → **嵌套完整行动**，不假装成同一攻击上的修饰。  
5. *If you succeed, you may … again* 且无 After（One-Two L0）→ **承认卡面歧义**；IR 默认落成：**第 1 次攻击整段结束后**再闸门 may 第 2 次 perform（禁 ST.7 真嵌套）；个人版应用 *After this attack succeeds* 钉死。  
6. 正文从标示词后**整段改写结算路径**（Flurry）→ **以正文路径为准**，不先插入一次未被提到的徒手默认攻击再「另加」。

### 一句话（对本主张）

**半对：** RR 确实没给「改 vs 另加」的形式二分，不能假装卡面总有唯一语法树。  
**半不对：** 多数句有可用信号（*instead* / *for this attack* / *After* / *one at a time* / *take a … action* / 缺省）；真缺口集中在 One-Two 式「成功门闩 + again」无 After——那里才是「靠惯例/改写，而非卡面自明」。
