# 五卡总观处理（IR + 可选改写）

依据已钉规范：`action-designator-normative-logic.md`（§3b：`action_type` / flow 决策）  
要点：静默=默认吃掉基础行动效果（描述可不改）；**perform**=整条 typed 能力×1；`action_type`←标示词且≠自动挂 flow；effects 子步不叫 perform；Flurry=NEST take+卡文免 `[action]`；One-Two=内联 Fight 型攻击结算；take≠免花费。

术语：Fight=战斗，Attack=攻击，Combat=武力；禁「战斗尝试」。

---

## 总表

| 卡 | `action_type` | perform× | effects 主路径 | 改写压力 |
|----|---------------|----------|----------------|----------|
| **01078** Cunning | Evade | 1 | REPLACE → 自动躲避全体 | 中（钉「不进行躲避尝试」） |
| **One-Two** 60117/32 | Fight | 1 | 攻击结算×1–2（SEQ） | 高（again / 无 After） |
| **Butterfly** 08025/30 | Fight | 1 | 攻击×1；After → 攻击×2 | 中（*fight again*→*attack again*） |
| **Flurry** 10037 | Fight | 1（外层事件） | NEST：每次 **take** 资产 Fight 能力 + 卡文免其 `[action]`；≤3；收尾结束回合 | 低–中（拆 take vs 免费用） |
| **Sprint** 10047 | Investigate | 1 | LOOP：各地点一回调查结算；失败停 | 低 |

---

## 1. 01078 / 01578 Cunning Distraction

**印刷：** `Evade. Automatically evade all enemies at your location.`

**IR**
- `action_type: evade`
- perform×1（打出本事件）
- effects：`seq.effect.evade` `automatic` + **`env.enemy: each_in{filter:{entity:enemy,at:location_of(controller)}}`**（目标类通用 CandidateFilter；无 Ask；非 engaged）  
- **禁止**注入躲避尝试 / `seq.action.evade` 检定骨架

**描述：** 可不改（静默吃掉默认躲避尝试）；IR 不挂尝试壳。

---

## 2. One-Two Punch 60117 / 60132

**印刷：** Fight. … this attack … fight again … that attack …

**IR**
- `action_type: fight`；perform×1（整张事件）
- effects：  
  - **攻击结算 #1**（`skill_test` 叶 · `test_kind: attack` + ST.7 deal；*+N damage* 先 `register` Fold）+ 本拳 MOD（L0 +1 武力；L5 自动成功 +1 伤害）  
  - **SEQ**：#1 整段闭包后，may **攻击结算 #2**（同形 `skill_test`）+ 本拳 MOD（L0 需成功门闩 + that enemy；L5 无成功门闩、目标未钉死）  
- **禁止**：第二段再开 perform / take；禁止能力挂 `seq.action.fight`；禁止 `flow.on_success`；禁止延时挂载

**可选改写（勿把 fight 改成纯 attack——会丢掉 Fight 行动类型语义，例如无法按 Fight 触发 Haste）**

保留 **Fight** 作第二段类型动词；*this/that attack* 仍作结算物。钉顺序用 After，不改成「只再 attack」。

**60117**  
> **Fight.** You get +1 [combat] for this attack. After this attack succeeds, you may **Fight** that enemy again. You get +2 [combat] and deal +1 damage for that attack.  
> **战斗。**本次攻击中你得到 +1 武力。本次攻击成功后，你可以对该敌人再**战斗**一次。该次攻击中你得到 +2 武力，并造成 +1 伤害。

**60132**  
> **Fight.** You automatically succeed and deal +1 damage for this attack. After this attack resolves, you may **Fight** again. You get +3 [combat] and deal +2 damage for that attack.  
> **战斗。**本次攻击自动成功，并造成 +1 伤害。本次攻击结算后，你可以再**战斗**一次。该次攻击中你得到 +3 武力，并造成 +2 伤害。

IR：第二段仍为 **Fight 类型**的攻击形结算（同 perform 内联 SEQ）；统计/Haste 等认 **Fight**，不认裸「攻击效果」。

---

## 3. Butterfly Swords 08025 / 08030

**印刷：** `[action]: Fight.` … After this attack, you may … fight again …

**IR**
- 发起：Activate（花 `[action]`）→ perform×1，`action_type: fight`
- effects：攻击结算 #1（`skill_test`+deal；伤 bonus 走 register Fold）+ MOD；**After this attack** → may 攻击结算 #2 + MOD（L2 另耗 exhaust；L5 伤可选 exhaust）
- 与 One-Two 同构（同 perform 内联 SEQ）；**禁** `seq.action.fight`；纸面已有 After，歧义小于 One-Two

**可选改写**  
**保留 Fight**（同 One-Two：勿改成纯 attack，以免丢行动类型 / Haste）。只需钉 After（纸面已有）与 *this/that attack* 结算物。  
> … After this attack, you may exhaust Butterfly Swords to **Fight** again, adding your [agility] … for that attack.  
> … 本次攻击后，你可以横置蝶剑再**战斗**一次……该次攻击……

---

## 4. Flurry of Blows 10037

**印刷：** 额外费 spend an action；Fight. … **take** an immediate fight action with that asset (**without paying** its [action] cost). Repeat ≤3. After final attack → end turn.

**IR**
- 外层：Play + 额外通道行动费 → perform×1，`action_type: fight`
- effects：**NEST 循环 ≤3**  
  - 每次：对所选 Melee 资产 **take** 其带 Fight 标示词的能力（**临时给 1 行动并立刻花掉**去做该次发起）  
  - **另**：卡文特写不付该能力印刷 `[action]`（与 take 语义分账：take 会花「临时给的那格」；卡文免的是资产能力印的 `[action]` 需求——编译时按 FAQ/卡面：完整嵌套发起该能力，费用按「免其 [action]」折叠）  
- 收尾：最终攻击后若仍己方回合 → 结束回合  
- **禁止**编成「外层 perform 里多段内联攻击结算」

**可选改写（拆 take vs 免费用）**  
> **Fight.** Choose a Melee asset you control. Take a fight action using that asset's Fight ability without paying its [action] cost. You may repeat this up to three times. After the final attack resolves, if it is your turn, end your turn.  
> **战斗。**选择你控制的一件近战支援。**获得并花费一次行动**以发起该支援的战斗能力，且**不支付**其印刷行动费用。可重复至多三次。……

（若要与 FAQ take/perform 更贴：也可用 *Resolve that asset's Fight ability without paying its [action] cost*——但规范强调纸面是 take；改写宜保留 take=临时给再花，另句写免印刷 `[action]`。）

---

## 5. Testing Sprint 10047

**印刷：** 额外费 spend an action；Investigate. One at a time, investigate … until fail or all done.

**IR**
- Play + 额外行动费 → perform×1，`action_type: investigate`
- effects：**LOOP** — 按遮罩升序，对「你的地点 + 各连接地点」各做一回**调查结算**；任一失败即停  
- 同 perform 内多段调查结算（类似 One-Two 多攻击，但是 LOOP）

**可选改写**  
印刷已可读；最多显式：  
> **Investigate.** One at a time, resolve an investigation at your location and each connecting location …  
> **调查。**逐次在你的地点及每个连接地点结算一次调查……

---

## 处理原则（总观）

1. **先定 perform 边界**：一次打出/激活 = 一次 perform；多拳/多地点 = effects 子步。  
2. **纸面 take → 嵌套完整发起**（Flurry）；纸面 attack/again / After → **内联结算**（One-Two、Butterfly、Sprint）。  
3. **take 与免 `[action]` 分账**；改写时拆成两句更干净。  
4. **01078 REPLACE** 不注入默认尝试。  
5. 改写：**保留 Fight 类型词**（第二段仍 Fight，供 Haste 等认类型）；用 After 钉顺序；*attack* 只作结算物。**禁止**把第二段改成纯 *attack again*。不硬改 Flurry/Sprint 机制。

---

| 日期 | 变更 |
|---|---|
| 2026-12-12 | 攻击结算钉 `skill_test` 叶 + register Fold；禁能力 `seq.action.fight` / `flow.on_success` |
