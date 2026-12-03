# 06 — 能力与 Initiation 管线 (AbilitySystem)

> **依赖**：[02-framework-flow.md](02-framework-flow.md), [07-effect-resolution.md](07-effect-resolution.md), **[07-composition.md](07-composition.md)**, **[15-timing-entry-catalog.md](15-timing-entry-catalog.md)**  
> **引擎统一模型**：[06-registration-buff-model.md](06-registration-buff-model.md)（Register / Buff / Context）  
> **规则来源**：Grimoire Ability, Triggered Abilities, Initiation Sequence (p.31)  
> **符号记法**：[`[reaction]` / `[action]` 等](../reference/arkham-symbol-notation.md)（ArkhamDB 标准）  
> **状态**：v0.4.15 · 2026-09-21 — 卡牌正文译 Composition；hook 只订 seq 槽

---

## 1. 目标

分类并实现全部 **Card Ability** 类型，以及 Grimoire **Initiation Sequence** 七步管线；管理 Limit/Max、触发优先级。

---

## 2. 能力分类

```gdscript
enum AbilityKind {
    CONSTANT,           # 无图标，always active in play
    FORCED,             # Forced – when/after/at/if
    REVELATION,         # Treachery/Weakness 抽到时
    TRIGGERED_FREE,     # [free]
    TRIGGERED_REACTION, # [reaction]
    TRIGGERED_ACTION,   # [action]
    KEYWORD,            # Fast, Surge, …
    # SPAWN 已移出 — 「Spawn –」为 CardDefinition.spawn_instruction，非 AbilityKind（见 15 §17.4.1b）
}
```

| 类型 | 发起者 | 时机 |
|---|---|---|
| Constant | 引擎 | 查询 modifier 时 |
| Forced | 引擎 | timing point 自动 |
| Revelation | 引擎 | 按 **能力** + **cardtype** 分流：遭遇 priority 90 / 玩家 D3 `seq.enter_hand`；weakness 路由见 [11 §10](11-investigator-campaign.md) |
| Free `[free]` | 玩家 | Player Window 或文本指定 |
| Reaction `[reaction]` | 玩家 | when/at/after 条件 |
| Action `[action]` | 玩家 | Activate action |
| Keyword | 引擎 | 规则 shorthand；**③** 编译 REGISTER/LISTENER（险境、涌动、Hunter/Patrol 移动…）；Patrol 括号 = **①** `PatrolTargetSpec`（[07 §0.1](07-effect-primitives.md#01-规则参数字段ruleparameter--信息型卡面描述)）。**Fast.** 快速 **不是** 本表独立 AbilityKind 消费者：打出走 §4.2 与触发对称的 Initiation |
| **Spawn – 指令** | — | **非本表** — `CardDefinition.spawn_instruction`；G4 内联读 WHERE（[07 §0.1](07-effect-primitives.md#01-规则参数字段ruleparameter--信息型卡面描述)、[15 §17.4.1b](15-timing-entry-catalog.md)） |
| **Prey – 指令** | — | **非本表** — `CardDefinition.prey_instruction`（**①**）；**②** engage / **③** Hunter 等距 handler 内 `PreyResolver`；**不 nest**（[07 §0.1.2](07-effect-primitives.md#012-敌人指令spawn-与-prey已裁决)） |

---

## 3. AbilityDefinition

> **v0.3+** 运行时统一为 **AbilitySpec**（§4）：Hook / 情景 / 费用 / 效果；本节保留 Grimoire 对照字段。

```gdscript
class AbilityDefinition:
    var id: StringName
    var kind: AbilityKind
    var source_card: EntityId
    var text: String
    var triggering_condition: TriggerCondition   # when/at/after/if + event
    var costs: Array[Cost]
    var play_restrictions: Array[Restriction]
    var targets: TargetSpec
    var effects: Array[EffectTemplate]
    var limits: LimitSpec                        # Limit once per round, Max 1 in play, ...
    var designators: Array[ActionType]
    var is_optional: bool                        # "may"
```

---

## 4. 能力规格：Hook / 情景 / 费用 / 效果

卡面四段在编译期映射为：

```gdscript
class AbilitySpec:
    var hook: AbilityHook           # 结构：挂在哪、怎么走（见 §4.1）
    var situational: Condition      # 卡面 If / While…（玩家口中的「条件」）
    var limits: LimitSpec
    var costs: Array[CostSpec]      # 见 §5 L6 CostPipeline
    var effect: CompositionNode

class AbilityHook:
    var sequence_id: StringName           # RuleSequence / 事件族 id（见 15）
    var slot: TimingSlot                  # WOULD | WHEN | AFTER
    var tier: AbilityTier                 # FORCED | TRIGGERED | REVELATION | LISTENER
```

> **v0.3 兼容**：旧字段 `event_family` + `SequencePhase` 迁移为 `(sequence_id, slot)`，见 [15 §2–§3](15-timing-entry-catalog.md)。  
> 卡面 would / when / after draw **转译**为 `(seq.draw.*, WOULD\|WHEN\|AFTER)`：Would = 这次抽取 PreImpact；When = 抽取步骤；After = 整段结算完毕。显现 / G4 ≠ 「抽取时」。

| 部分 | 引擎含义 | 参与订阅？ | 参与门槛？ |
|---|---|---|---|
| **Hook** | catalog 入口 `(sequence_id, slot)` + tier | ✅ L0 | ✅ L2 |
| **情景** | 卡面特殊情景 | ❌ | ✅ L3 |
| **费用** | Initiation 支付 | ❌ | ✅ L6（Initiation 专段） |
| **效果** | Composition resolve（**卡牌正文**；不为该能力另开 `seq.card…`） | ❌ | ✅ L7 dry_run |

**修正值**无 Hook：仅在 `ModifierEngine.compute` 时用 **L3 情景** + scope。

### 4.1 订阅键 vs 情景（L0 vs L3）

**订阅键（L0）** = catalog 的 `(sequence_id, slot)`。完整规范见 **[15-timing-entry-catalog.md](15-timing-entry-catalog.md)**。

| 用作 L0 订阅 | 不作订阅键（L3 Condition） |
|---|---|
| `sequence_id` + `WOULD` / `WHEN` / `AFTER` | tags、framework_step 细项 |
| | controller、Domain 事实、payload、referents |
| | zone / location（**禁止**用 zone 推导触发） |

例：调查员「仅 Upkeep 4.4 框架 gain +1」→ 订阅 `seq.action.gain_resource`, `AFTER`；L3：`framework_step == UPKEEP_4_4` 且 tags 含 `framework`。

详见 [06-registration-buff-model §12](06-registration-buff-model.md)。

### 4.2 打出与触发对称（Fast）；打出 **不是** 能力

事件和支援是对称设计，但 **打出（Play）始终不是能力**：

| | 支援（asset） | 事件（event） |
|---|---|---|
| 核心形式 | 进场后，其上的 **触发能力** 经 Initiation **发起** | **打出** 卡牌（游戏核心形式，独立入口） |
| 引擎入口 | `InitiationIntent.Kind.ABILITY` | `InitiationIntent.Kind.PLAY_CARD`（**保持独立**） |

二者可以 **共用 Initiation Sequence 七步**（付费、AOO、resolve），因为打出和发起能力都要过这套手续；**不要**把 `PLAY_CARD` 收成 `ABILITY` + `[action]`/`[free]`/`[reaction]`。

**打出包装（已裁决 2026-10-27 · [22 G8](22-seq-granularity.md)）**：打出是完整流程、有可响应时点；须在共用的发起七步外加一层 **打出包装**（命名流程或等价包装帧），把打出窗与包装时点订在包装上。精确 `flow_id` 实现时钉；**禁止**为好听另造与 Initiation 平行的第二套七步。

**打出本身没有行动费用。** `PLAY_CARD` / 打出包装 **不**内建「耗 1 action」的 cost 属性。无快速时，调查员是用 **Play 行动** 作为 **入口** 去发起这次打出（对称激活触发的入口）；快速只改 **入口与窗口**（以及是否引起借机攻击），不是给打出加减一条 action cost。

**快速（Fast）** 只改 **从哪类入口/窗口发起打出**，与三种触发 **窗口/入口对称**，种类仍是打出：

| 打出形态 | 入口 / 窗口（对称） | 种类 |
|---|---|---|
| **无 Fast** | 对称 **激活触发** `[action]`：**Play 行动** 入口；可引起借机攻击 | 仍是 `PLAY_CARD` |
| **Fast、无时点**（常有「你的回合」等期间限制；无时点快速支援同此） | 对称 **免费触发** `[free]`：Player Window；**不经** Play 行动入口；不引起借机攻击 | 仍是 `PLAY_CARD` |
| **Fast、有时点**（`Play when/after …`） | 对称 **反应触发** `[reaction]`：该 when/after 槽；**不经** Play 行动入口；不引起借机攻击 | 仍是 `PLAY_CARD` |

编译：`KeywordProfileTable.play_form(has_fast, has_timing_point)` → `PLAY_ACTION` / `PLAY_FAST_WINDOW` / `PLAY_FAST_TIMING`。

**禁止**：把打出改成 `AbilityKind`；把规则书 **Fast.** 与 ArkhamDB `[fast]`（= 免费触发符号）合并；为快速另建 `*FastPolicy`；把有时点快速事件 Register 成场上 LISTENER；用外层能力的 `[free]`/`[action]` **冒充** 被打出牌的快速形态。

### 4.2.1 打出声明支（额外费用包装 · Fence / Chuck · 可推广）

**已裁决（2026-10-28）**：

1. **打出声明支（Play Declaration Branch）** 为通用模式：Constant *as an additional cost to play …*（及引擎改写等价句）在声明期提供 **可选/强制支**；支上可打包多种修正，不限于降费。  
2. 一支可携带（可组合）：**额外费用**、**本帧快速**、**资源 `cost_delta`**、**结算期修正**（如检定 +技能）。  
3. **本帧快速**：只覆盖 **本次 `seq.play` 期间**（改本帧 `entry` / `provokes_aoo` 等）；**不**写入牌面 Fast 关键词；即使印刷未写 “for this play” 也按本帧解释。  
4. **合法性 = 声明支析取**：任一完整可付/可入口的支成立即可；**禁止** provisional / 用发起后反应回写合法性。  
5. 获快速、降费、结算加值 **优先收成同一 Constant 的多支/多选**，避免拆成 `[free] Play` + 反应 + 降费三条（描述更短，时序一致）。

锚例：`04108` Fence；`09072` Chuck Fergus。

#### A. 改写卡文（规范格式 · 对齐 05114）

句式锚：**Meat Cleaver（05114）**  
`As an additional cost to initiate this ability, you may take 1 horror to have this attack deal +1 damage.`  
→ 打出域同构：`As an additional cost to play …, you may {additional} to {benefit}.`（`you may … to …`；可选额外费用换本帧利益）

**Fence**

```text
Constant – As an additional cost to play an [[Illicit]] card during your turn,
you may exhaust Fence to have that play gain “Fast. Play only during your turn.”
If that card was already fast, instead reduce its cost by 1.
```

（引擎：OPTIONAL 声明支；已快速时出示 −1 支，否则出示本帧快速支；PI 只列当前可付支。本帧快速的入口窗钉在**你的回合**玩家窗，与勘误一致。）

**Chuck Fergus**

（官方勘误 · Chuck Fergus 32/72：原「gains fast」第一条改为 gains **「Fast. Play only during your turn.」**；FAQ：赋快速不能用来回合外打出。）

```text
Constant – As an additional cost to play a [[Tactic]] or [[Trick]] event,
you may exhaust Chuck Fergus to choose one —
- Have that play gain “Fast. Play only during your turn.”
- Have that event cost 2 fewer resources to play.
- Get +2 skill value while performing a skill test during the resolution of that event.
```

不再另写 `[free] Play` / 单独 `[reaction]` +2；一律声明期选支。能力发起上的同型句（*to initiate this ability*）与打出句（*to play …*）共用 `PlayDeclarationPlan` / 发起费用支轴。

#### B. `PlayDeclarationPlan`（原 PlayCostPlan 升级）

```text
PlayDeclarationPlan（一次拟打出）
  baseline:
    entry ← 印刷 play_form（PLAY_ACTION / PLAY_FAST_*）
    resource_cost ← 印刷 ± 预挂 MODIFIER
    resolution_mods ← ∅
  offers[]: PlayBranchOffer   ← 场上 Constant 收集
```

| Offer / 支字段 | 含义 |
|---|---|
| `filter` | 哪次打出可挂（trait / 已快速 / during your turn…） |
| `mode` | `OPTIONAL` / `REQUIRED` |
| `additional` | 额外费用（exhaust 本卡、花资源、弃牌…） |
| `grant_fast` | true → **本帧** `entry=PLAY_FAST_WINDOW`、`provokes_aoo=false`；窗口谓词默认 **仅你的回合**（勘误「Fast. Play only during your turn.」）；**不**改牌面关键词；**禁止**靠本支回合外打出 |
| `cost_delta` | 资源费修正 |
| `resolution` | 结算期修正（如 `skill_value:+2` 于本帧检定） |
| `choose_one` | 同一 offer 内互斥子支（Chuck 三选一） |

**析取支（示意）**：

```text
支 Ø：不接受 OPTIONAL → baseline 入口 + baseline 费
支 F：exhaust Fence → 本帧快速入口 + baseline 费（Illicit · 你的回合）
支 F−：exhaust Fence → 保持快速入口 + 费−1（已快速 Illicit）
支 C1：exhaust Chuck → 本帧快速 + baseline 费
支 C2：exhaust Chuck → baseline 入口 + 费−2
支 C3：exhaust Chuck → baseline 入口 + baseline 费 + 结算 +2
```

COLLECT：对每条支检查 **当前窗口是否匹配该支 entry**、**additional+资源是否可付**；任一支过 → 可进打出候选。  
玩家只在 **已匹配当前窗口的可付支** 里选（有时点快速窗不会出现「仅玩家窗才合法的本帧快速支」乱入——`grant_fast` 支的 entry 窗与当前窗求交）。

#### C. 本帧快速（硬门槛）

| 是 | 否 |
|---|---|
| 本帧 `entry` / AOO 按快速；**默认仅你的回合**（Chuck 勘误原文） | 改牌面关键词或持久 Fast；回合外靠赋快速打出（FAQ） |
| 本帧内问「此次是否按快速」→ **是** | 打出结束后仍视为永久 Fast 牌 |
| 已印刷快速：入口已是快速；Fence 走 instead −1 | 无回合谓词的裸 `grant_fast` |

#### D. 玩家意向（PI · 声明期）

| 情况 | 行为 |
|---|---|
| ≥2 条当前窗可付支 | **必问**选支（含「不付额外费用」） |
| 仅 1 条可付支且含 `additional` | **仍问**意向；拒绝 / 逾期 → **不发起** |
| 仅 1 条且无 additional | 可默认 |
| offer 含 `choose_one` | 先/同时问子项（降费 vs 本帧快速 vs +2） |
| 0 条 | 不可打出 |

选定后写入 intent：`entry`、`resource_cost`、`additional`、`resolution_mods`；再硬 L6。

#### E. `seq.play` 帧序

```text
当前合法入口窗打开（Play 行动 / 快速玩家窗 / 快速时点窗）
  → 收集对该牌的 PlayDeclarationPlan（baseline + offers）
  → 滤：支.entry 匹配本窗 ∧ 可付
  → PI 选支
  → catalog.run(seq.play, 选定参)
       PRE → L6 pay(资源+additional) → AOO → resolve（应用 resolution_mods）→ pop
```

无「先非法发起再补快速/降费」。本帧快速支只在 **快速窗已开**（或本支把 entry 标成快速且收集时在对应窗出示）时出现在候选里——COLLECT 在窗内做，不预测未来窗。

#### F. 推广与编译

| 纸面/改写 | 编译 |
|---|---|
| *additional cost to play … you may …* + 获快速/降费/+技能 | `OPTIONAL` `PlayBranchOffer`（可 `choose_one`） |
| *additional cost to play …*（无 may） | `REQUIRED` |
| *When you play … gains fast / reduce cost / +skill*（引擎改写） | 同上；**禁止**字面 WHEN 事后改入口/费用 |
| Seal 等额外费用 | 同轴 `additional`，可无 benefit |

Schema：`play_branch_offer` / 兼容 `play_additional_cost`（[20 §7.1](20-card-translation-schema.md)）。

#### G. 落地切片

| 序 | 切片 | 验收 |
|---|---|---|
| 1 | 铸 `seq.play`；`play_card` → `catalog.run` | 旧测绿 |
| 2 | `PlayDeclarationPlan` + PI（费用支） | 双支询问；单强制支也问 |
| 3 | `grant_fast` 本帧入口 | 0 行动窗可出走快速支；牌面无 Fast 关键词 |
| 4 | `resolution` 加值 | Chuck +2 在结算检定生效 |
| 5 | Fence/Chuck 编译收束为 Constant 多支 | 描述短；无独立 `[free] Play` 债 |

#### H. 禁止

| 禁止 | 理由 |
|---|---|
| provisional / 预测事后反应洗白合法性 | 时序与信息不可知 |
| 本帧快速写成持久关键词 / 另挂 `[free] Play` 冒充 | 应用声明支 `grant_fast` |
| 静默扣额外费用或静默选 Chuck 子项 | PI 必问 |
| `*FencePolicy` / `seq.card…` | 翻译红线 |

---
## 5. Eligibility 关卡（L0–L7）

以 **能力能否被考虑 / 能否 Initiation** 为标准，门槛像关卡一样 **由便宜到贵** 排序。**玩家选用不是关卡**（见 §6）。

### 5.1 总览

```text
L0  订阅匹配        — 引入监听（索引，非门槛）
L1  注册存续
L2  结构钩子
L3  情景条件        — 卡面 If / While…（*your clues* 默认 = 调查员卡上 · OQ-ADB-06）
L4  规则限制        — RESTRICTION buff
L5  次数配额
        ─── 收集阶段（COLLECT）到此为止 ───
L6  费用            — CostPipeline（修正后）
L7  合法性终检      — dry_run（终端关，最后一步）
        ─── Initiation 专段 ───
```

```gdscript
enum EligibilityStage { COLLECT, PRE_INITIATE, PRE_RESOLVE }

class GateReport:
    var level: int           # 1–7；L0 单独为 listen
    var passed: bool
    var reason: StringName   # situational_fail, limit_reached, cannot_pay…

class EligibilityPipeline:
    func run(spec: AbilitySpec, ctx: ApplicationContext, stage: EligibilityStage) -> Array[GateReport]
```

| 阶段 | 跑到哪一关 | 何时 |
|---|---|---|
| `COLLECT` | L1–L5 | 窗口打开、refresh 每轮、obligation 放出 |
| `PRE_INITIATE` | L1–L6 | 强制自动发起前；[reaction] 控制者确认使用后 |
| `PRE_RESOLVE` | L1–L7 | Initiation resolve 前（L7 仅当前面全过） |

**原则：** L7 dry_run **绝不**在 COLLECT 阶段对全量候选运行；L6 费用 **不**在 COLLECT 阶段检查（资源费用虽简单，但与耗尽/弃牌等统一放在 Initiation）。

### 5.2 各关说明

| 关 | 问什么 | 典型检查 |
|---|---|---|
| **L0** | 此刻是否叫醒这类能力？ | 阶段+事件族 / `after_*` / 框架窗口 |
| **L1** | 注册还有效？ | 源卡在场、Lifetime、UNTIL_FIRED |
| **L2** | 结构位置对吗？ | tier、禁自响应、Forced vs [reaction] 槽位 |
| **L3** | 卡面情景满足？ | `Condition.matches(ctx, snapshot)` — 现态读 Domain；**历史谓词**读 [06c StatProjection](06c-stat-projections.md) |
| **L4** | 全局规则禁止？ | **RESTRICTION buff**（含 E3 险境 Register）；`RestrictionEvaluator`；**cannot 绝对** |
| **L5** | 次数还有？ | Limit / Max；Forced 不过→跳过；[reaction] 不过→不出候选 |
| **L6** | 费用可付？ | 分类型 Evaluator（见 §5.5） |
| **L7** | 效果能落地？ | `CompositionDryRunner`；目标仍合法 |

### 5.4 L3 · 现态 vs 历史谓词（已裁决）

卡面 If / While / 「本回合第 N 次 action」等 **发动条件** 均属 L3，在 **TimingCatalog emit → COLLECT** 时即时验证。**Forced** 段首 **When** = timing（L0/LISTENER），段内 **if** = L3；**能拆就拆**（OQ-ADB-10 · [07 §3.3](07-composition.md)）。

| 子类 | 数据源 | 示例 |
|---|---|---|
| **现态** | `GameStateStore` / `RegistrationStore`（L4 另关） | 在某地点、已 engage、手牌数 |
| **历史谓词** | `EventRecord` + **StatProjectionStore** | 本 turn action spend 次数、first action、Limit fold |

历史谓词 **禁止** 从 `actions_remaining` 等标量推导；详见 **[06c-stat-projections.md](06c-stat-projections.md)**：

```text
Register → attach(stat_queries)           # 不 fold
COLLECT  → 首次 demand → cold fold → HOT
Emitter  → on_event 增量（仅 HOT）
Unregister → detach → ref=0 丢弃 HOT
```

`ApplicationContext` 仅场合快照；COLLECT 派生 `EvaluationContext` + `snapshot` 传入 `Condition.matches`。

### 5.5 L6 · CostPipeline（非通用 Condition）

费用种类各异，**不做订阅、不进 L0–L5**，Initiation 内专用管道：

```text
apply_cost_modifiers(intent)
  → ResourceCostEvaluator
  → ExhaustCostEvaluator
  → DiscardCostEvaluator
  → MarkerCostEvaluator（doom、线索…）
  → SealKeywordCost（袋内有 SealSpec 候选；支付在进场序列）
  → CustomCostEvaluator（卡脚本）
  → 全部 can_pay → pay
```

**Seal 关键词**：L6 只做门槛（`SealFlow.can_satisfy`）；真正搜袋封印在 ENTER_PLAY（`SealFlow.pay_keyword_on_enter` → nest `seq.effect.seal`）。见 [05 §2](05-chaos-bag.md)、[06-buff §3.2.5 B](06-registration-buff-model.md)。

### 5.6 能力形态 · 过哪些关

| 形态 | COLLECT L1–L5 | Initiation L6–L7 |
|---|---|---|
| 修正值 | 仅 L3（查询时） | — |
| RESTRICTION | L3–L4 | — |
| 延时监听 | L0–L5 | 通常无；效果内发起再 L6–L7 |
| 强制 | L0–L5 | ✓ |
| 反应 [reaction] | L0–L5 | 控制者选用 **后** ✓ |
| 行动 [action] | 另走 Action Initiation | ✓ |

### 5.7 与 Initiation 步骤对照

| Initiation 步 | 对应关卡 |
|---|---|
| Pre-restrictions | L3–L5 已在 COLLECT 做过；可选用后 **可快速复核** L3–L5 |
| Apply cost modifiers + Pay | **L6** |
| Dry-run / legality | **L7**（终端） |
| Commence + Resolve | 效果执行 |

---

## 6. ResponseWindow（窗口交互，非门槛）

**EligibilityPipeline** 只回答客观问题：「这条能力 eligible 吗？Initiation 能过 L6–L7 吗？」  
**ResponseWindow** 处理玩家 / 流程主观决策 — **不计入 L0–L7**。

**已裁决（2026-10-22）**：时点响应窗用 **粘性响应池**（`ResponsePool`；详 [16 §7.1](16-player-interaction.md)）。玩家时间段窗（`PlayerWindow`）用 **发起池 + 倒计时**（`InitiationPool`；[16 §7.3](16-player-interaction.md)），二者勿混。代码标识符待重命名。

```text
COLLECT（L0–L5）→ eligible 集合
        │
        ▼
ResponseWindow（时点响应窗）
  ├─ Forced：eligible → 自动 PRE_INITIATE（L6–L7）→ resolve（不进响应池）
  ├─ 可选 [reaction] / 有时点快速等 → 控制者决定是否加入响应池
  │      · 入池后可撤回（锁池结算前）
  │      · 池非空 → 队长每次选 1 条 → Initiation → nest
  │      · nest 返回 → 再 COLLECT 未入池者；非法自动出池
  └─ 终止：无人新加入 且 池空
        │
        ▼
窗口仍 open → refresh → 再 COLLECT（nest 后新 eligible）
```

| 行为 | 层 | 说明 |
|---|---|---|
| 控制者加入响应池 | ResponseWindow | 授权发起，不是门槛 |
| 控制者拒绝入池 / 撤回 | ResponseWindow | 不发起（非 gate fail） |
| 队长从池中放行 1 条 | ResponseWindow | **不**整批锁死总序 |
| 「May」跳过整条强制 | ResponseWindow | 可选强制的不发起 |
| eligible 但 L6 失败 | Eligibility | Initiation 中止；出池 |

队长 **不**替其他调查员决定进不进池；只在池内 **每次选 1 条** 放行。见 [14 §5](14-nested-sequences.md)、[16 §7.1](16-player-interaction.md)。

Presentation：`ResponsePrompt`（`core/timing/response_prompt.gd`）为单次选用轻量 DTO；完整交互见 **[16-player-interaction.md](16-player-interaction.md)**（`ChoiceRequest` + `PlayerInteractionGate`）。

---

## 7. Initiation Sequence（Grimoire V）

> **FP 流程重整理（2026-11-30）**：两段式——**随拍有效性**（含费用可行性；叠费=查询折叠）→ 突变序 **Pay → AOO → Resolve**。  
> **Commence** = Grimoire 包装时点 / 日志锚（可 Cancel），**非**与 Pay 同级的独立 Data 写入；事件→limbo、支援进场并入 Resolve 前段。  
> 权威叙述见 **[43-initiation-flow.md](43-initiation-flow.md)**。下文 Grimoire/旧 Pipeline ID 保留对照；实现勿再把 Pre/叠费/Commence 做成独立突变 brick。

```gdscript
class AbilityInitiationPipeline:
    func initiate(intent: InitiationIntent, ctx: GameContext) -> InitiationResult:
        event_log.record_initiation(INIT_PRE_RESTRICTIONS, intent)
        # L1–L5 快速复核（可选用后场面可能已变）
        if not eligibility.passes_through(intent.spec, ctx, EligibilityStage.PRE_INITIATE, up_to_level = 5):
            return ABORT
        # PLAY_CARD 经 seq.play：声明期已 PI 选定 PlayDeclarationPlan 支（§4.2.1）；无 provisional
        event_log.record_initiation(INIT_1_APPLY_MODIFIERS, intent)
        apply_cost_modifiers(intent)                    # L6 前半（预挂 Buff + 选定支 cost_delta）
        event_log.record_initiation(INIT_2_PAY_COSTS, intent)
        if not cost_pipeline.pay(intent): return ABORT  # L6 硬门（含 additional）
        event_log.record_initiation(INIT_2B_AOO, intent)
        resolve_attacks_of_opportunity(intent)
        if cancel_before_initiate(intent): return CANCELLED
        if not legality.dry_run(intent, ctx).passes:     # L7 终端
            return ABORT
        event_log.record_initiation(INIT_3_COMMENCE, intent)
        commence_play_or_ability(intent)
        event_log.record_initiation(INIT_4_RESOLVE, intent)
        resolve_effects(intent)
        return SUCCESS
```

打出完整路径见 **§4.2.1 E**（窗内收集 `PlayDeclarationPlan` → PI 选支 → `seq.play` 硬 L6）。能力发起无打出包装时行为同今日。

Initiation 各步 **完整写入 EventRecord**，与 Framework 同级（已裁决 OQ-IDX-02）。

### 7.1 步骤对照

| Step | Grimoire | 实现 |
|---|---|---|
| Pre | Play restrictions + 效果可结算性 | Eligibility **L3–L5** 复核；**L7** `dry_run()` |
| Pre（打出） | 声明支可行性 | **`PlayDeclarationPlan` 析取**（入口+费用+additional；§4.2.1 B）；**无** provisional |
| Pre（打出） | 选支意向 | **PI**（多支必问；仅含 additional 的单支也问；`choose_one` 子项）（§4.2.1 D） |
| 1 | Apply cost modifiers | L6 前半（`apply_modifiers` + 选定 `cost_delta`） |
| 2 | Pay costs | L6 硬支付（资源 + additional） |
| 2b | AOO | `AttackOfOpportunityResolver` |
| 3 | Commence play / ability | Limbo, enter play |
| 4 | Resolve effects | `CompositionExecutor`（见 [07-composition](07-composition.md)） |

**In-play 卡 leave play during initiation**：initiation **仍完成**（Grimoire p.31）。

### 7.2 合法性 Dry-run（已裁决 OQ-06-02，v0.2 细化）

打出 / 发动能力前须 **dry-run**（**Eligibility L7，终端关**）；**仅当效果组合中至少有一段「把效果创建出来」** 时才算合法。COLLECT 阶段 **不** 对候选批量 dry_run。

完整规则见 **[07-composition.md §4](07-composition.md)**。要点：

| 检查项 | 说明 |
|---|---|
| Play restrictions | RESTRICTION buff + play restriction |
| Cost feasibility | 能否支付（含 modifier 后） |
| **效果创建** | fork 上至少一个组合节点 **CREATED** |

**「创建」的定义**（仅此，不查创建后是否退化）：

| 节点 | CREATED = |
|---|---|
| **Register** | `RegistrationStore` **成功插入**一条 Registration |
| **Atom** | `StateMutator` **执行成功** |
| **CancelPending / ReplacePending** | 对存在的 pending **操作成功** |

**明确不查**：Register 后 MODIFIER 是否用到、Listener 将来是否触发、延时触发时牌堆是否为空、+0 modifier 等。

**Seq / Choice（合法性）**：子分支 **OR**——任一段 CREATED 即可发起。  
**Then（真实结算）**：仍顺序 resolve；前段 fizzle 可挡后段（Grimoire Then）。

```gdscript
class InitiationLegalityChecker:
    func dry_run(intent: InitiationIntent) -> DryRunResult:
        var sim := GameSimulator.fork(context)   # state + registrations + pending
        simulate_pre_restrictions(intent, sim)
        simulate_cost_modifiers_and_payability(intent, sim)
        var comp := CompositionDryRunner.simulate(intent.composition, sim)
        return DryRunResult.new(
            passes = comp.has_any_created,
            violations = ...
        )
```

UI 高亮、AI、headless 在 **Initiation PRE_RESOLVE** 调用 `dry_run()`；COLLECT 仅用 L1–L5。**禁止**仅用静态 restriction 表。

---

## 8. TimingBus 与优先级

> **collect eligible** 走 `EligibilityPipeline.run(..., COLLECT)`（L0–L5），见 §5。窗口交互见 §6、[14 §5、§8](14-nested-sequences.md)。  
> **同时点竞争**总览（含 **替换竞争** / Replacement）见 [07 §3.2–§3.4](07-effect-resolution.md)。

**两层模型（必须区分）：**

| 层 | 名称 | 裁决者 | 含义 |
|---|---|---|---|
| **A** | **类别优先级**（`AbilityCategoryTier`） | **引擎** | 不同**能力类别**之间的整体先后；**跨类不可**由玩家对调 |
| **B** | **同类内顺序** | **玩家 / 流程** | **仅当**两条能力 **同属一类 tier** 时，才进入选用、队长选序、注册序等 |

```text
COLLECT → eligible（按 tier 分组）
  → 先 resolve 整个 FORCED 类（类内自排）
  → 再 resolve 整个 FRAMEWORK 类（类内自排）
  → 再 TRIGGERED 类 …
  → 禁止「一条 [reaction] 插进 Forced 批次中间」
  → 显现（Revelation）**不在本批**：见 §8.1.1
```

### 8.1 类别优先级（跨类 · 引擎固定）

同一 Timing Window 内，**类别**按下列顺序 **整批** 推进；**上一类全部 resolve 完** 才进入下一类：

| 顺序 | `AbilityCategoryTier` | 典型能力 |
|---|---|---|
| 1 | **FORCED** | Forced – when/after/at（**不含**显现） |
| 2 | **FRAMEWORK** | 框架步内嵌 forced / 规则流程 |
| 3 | **TRIGGERED** | `[reaction]` / `[action]` / `[free]` 触发 |
| 4 | **DELAYED** | 延时替换、延时监听（timing 匹配时） |
| 5 | **LISTENER** | `after_timing` 放出（AFTER-B） |

```gdscript
## 与 SequenceHandler.Tier 对齐；数值越小越先（整类 batch）。
## REVELATION 不进入本表同窗口批（§8.1.1）；代码枚举见 SequenceHandler.Tier。
enum AbilityCategoryTier { FORCED, FRAMEWORK, TRIGGERED, DELAYED, LISTENER }
enum SequenceHandler.Tier { FORCED, FRAMEWORK, TRIGGERED, REVELATION, LISTENER }
```

> **与 Cannot / Silver Rule / Replacement 分工**：**Cannot** 非竞争、绝对拦截（07 §3.2）。**同时点竞争** 含 **替换竞争**（Instead：最后 initiate，§3.4）与 **能力竞争**（本节 tier + 类内自排）。**Silver Rule** 仅文本无法调和。

#### 8.1.1 显现（Revelation）独立类（已裁决）

显现 **不是** 流程上的 Forced，也 **不** 并入 §8.1 同窗口 FORCED 批。`AbilityKind.REVELATION` 与 `SequenceHandler.Tier.REVELATION` 是 **独立优先级类**。

抽牌 **When 打断槽**（Fast 打出 / `[reaction]` When you draw，FrameworkPriority **95** `PLAYER_WHEN_DRAW`）之后，显现作为抽牌 **管线后续步骤** nest（FrameworkPriority **90** `REVELATION`），**不是**「抽取时」窗内：

| 入口 | 命名流程 | 档位 |
|---|---|---|
| 遭遇 G3 | `seq.encounter.revelation` | 90 · 在 When 槽之后 |
| 玩家 D3 | `seq.enter_hand` 内显现 nest | 入手子时点触发；**非** When 窗 Forced 批 |

**禁止**：把显现收进 When 窗 Forced 批，从而得到「Forced 整类先于 [reaction]」的假跨类序（那会挡 Ward 等 When-draw Fast）。Fast 在 When 槽内是 **打出发起**，不是 TRIGGERED 对 Forced 的全局倒置。

### 8.2 同类内顺序（仅同 tier · 玩家自排）

**不得**用「队长选序」跨越 §8.1 的类别边界。同类内规则：

| 同类情况 | 自排规则 |
|---|---|
| 多个 **replacement** 同 trigger 且 **conflict** | **不**自排；**最后 initiate** 自动生效（07 §3.4）。Forced 同时时 **先** 队长定 initiate 顺序 |
| 多个 **Forced** | **Lead Investigator** 选结算顺序；无可选 UI 时 → 注册顺序 |
| 多个 **[reaction]** eligible | **控制者**对每条 **选用 / 不选用**（非队长） |
| 多个 **[reaction]** **均已选用** | **Lead Investigator** 在 **TRIGGERED 类内** 排顺序（OQ-06-03） |
| 多个 **LISTENER** | 默认注册顺序；若设计师要求可选则另定 |
| **enter_hand** 多张牌显现（均属 **REVELATION 类**） | `EnterHandTimingPolicy` 管 **类内** 牌序（见 [15 §16.4.1](15-timing-entry-catalog.md)） |

### 8.3 When / At / After / Would

| 词 | 相对 timing |
|---|---|
| would | 该次流程 **PreImpact**（抽牌转译：这次抽取尚未发生） |
| when | 发起 impact **之后**（抽牌转译：抽取步骤已完成，不含显现 / G4） |
| at / if | 与 impact **同时** |
| after | 该次结算 **整段完毕** 之后、下一步之前 |

卡面「draw」不细，**转译钉语义**，不为原文买单。Would 时 zone=**DECK**；When 时调查员 **HAND**、遭遇默认 **LIMBO**。见 [15 §2–§3](15-timing-entry-catalog.md)。

### 8.4 Then（内联顺序，不是时点）

卡面 **Then** = 同一棵效果组合（Composition）上的 `Seq`：**内联**顺序结算。后段读前段已 CREATED 的局面；前段未 CREATED 则后段不进。

Then **不是** timing 槽，**不**在 Then 前后另开反应窗。前段间接产生的 **after** 等整段 Seq 跑完再 flush，后段优先于该 after（Grimoire Then 优先）——这是 After 冲洗顺序，不是在 Then 中间插入反应。见 [07-composition §3.1.1](07-composition.md)。

---

## 9. Limit / Max 追踪

```gdscript
class LimitTracker:
    var counters: Dictionary  # key = ability_id + period + player/group

    func can_trigger(spec: LimitSpec, ctx: GameContext) -> bool
    func record_trigger(spec: LimitSpec) -> void
    func reset_on_enter_play(card: EntityId) -> void   # Limit X per card 重置
```

| 类型 | 示例 |
|---|---|
| Limit once per round | Joe [reaction] investigate |
| Group limit once per game | Orne Library [action][action] |
| Max 1 in play by title | Exceptional |
| Max 1 committed per test | Perception |

---

## 10. AbilityRegistry

```gdscript
class AbilityRegistry:
    func register_from_card(def: CardDefinition, script: CardScript) -> void
    func get_constants_affecting(entity: EntityId) -> Array[AbilityDefinition]
    func get_forced_listeners(timing: TimingPoint) -> Array[AbilityDefinition]
    func get_triggered_candidates(timing: TimingPoint, inv: StringName) -> Array[AbilityDefinition]
```

Constant abilities 在 modifier 计算时 lazy 查询，不注册 listener。

> **v0.2+**：Constant / Lasting / Delayed 统一为 [RegistrationStore](06-registration-buff-model.md)；`AbilityRegistry.get_constants_affecting` 等价于 `collect(MODIFIER, ctx)`。下文 AbilityKind 表保留 Grimoire 对照。

---

## 11. Play Restrictions 常见类型

- **快速** 打出：无时点 → Player Window / 期间限制（窗口对称 `[free]`）；有时点 → when/after 槽（窗口对称 `[reaction]`）。种类仍是打出。见 §4.2。
- 无 Fast 的 event/asset：仅能用 Play action 打出（花费对称 `[action]`）。种类仍是打出。
- Asset：slots 可用、unique 不在场
- Activate：来源合法、exhausted 否（若 cost 含 exhaust）
- Target 存在且 valid

---

## 12. 测试场景

| ID | 场景 | 预期 |
|---|---|---|
| B-01 | Ward of Protection fast cancel treachery | revelation 未 resolve；**treachery 仍在 encounter discard**；仍 take horror；译法见 [07 §6.0.1](07-effect-resolution.md#601-样例ward-of-protectioncancel--sequence) |
| B-02 | Forced before [reaction] After draw | Forced 先 |
| B-03 | Limit once per round 第二次 | L5 拒绝 |
| B-04 | Pay cost fail mid-initiate | L6 失败；无 cost 已付 |
| B-05 | Then 链 vs After draw | Then 段优先 |
| B-06 | Card leaves play during initiate | 效果仍 resolve |
| ELIG-01 | COLLECT 不跑 dry_run | 仅 L1–L5（无 composition / dry_run 调用） |
| ELIG-02 | [reaction] 选用后进 L6–L7 | 选用非 gate |
| ELIG-03 | 关闭时点 vs 不选用 | 轮次结束 vs 单条跳过 |
| ELIG-L3-01 | collect_condition 标签不匹配 | 不出响应池 |
| ELIG-L3-02 | collect_condition 标签匹配 | 可入池结算 |
| ELIG-L4-01 | 险境 FORBID_TRIGGER 挡队友反应 | COLLECT 即筛掉（不经 Initiation） |
| ELIG-L5-01 | limit_remaining=0 | 不出候选 |

---

## 13. Open Questions

| ID | 优先级 | 问题 |
|---|---|---|
| OQ-06-04 | P1 | Forced [reaction] 是否存在？（通常无，但 scenario 卡） |
| OQ-06-05 | P2 | Constant ability 在 out-of-play 被引用（少数卡）— 如何标记 `references_out_of_play`？ |
| OQ-06-06 | P1 | Ignore 效果仍计 Limit — 触发时 record 还是 resolve 后 record？ |

### 已裁决

| ID | 裁决 | 日期 |
|---|---|---|
| OQ-06-01 | Replacement 冲突：**最后 initiate**。见 [07 §3.4、§7](07-effect-resolution.md)。 | 2026-06-18 |
| OQ-06-02 | 打出/发动须 **dry-run**（**L7 终端**）；COLLECT 不批量 dry-run。见 §7.2。 | 2026-05-25 |
| OQ-06-03 | 多个 [reaction] 同时选用后：**Lead Investigator** 选顺序；选用权在控制者。见 §8.2。 | 2026-05-25 |
| OQ-IDX-02 | Initiation 各步完整 **EventRecord**，与 Framework 同级。见 §4 pipeline。 | 2026-05-25 |
| OQ-06-07 | 显现 **不是** 流程 Forced；独立 `REVELATION` 类；抽取步骤 When 95 之后的后续步骤 90。见 §8.1.1。 | 2026-09-20 |

---

## 14. 变更记录

| 日期 | 版本 | 说明 |
|---|---|---|
| 2026-05-25 | v0.1 | 初稿 |
| 2026-05-25 | v0.2 | OQ-06-01/02 裁决：Replacement 优先级 + Initiation dry-run |
| 2026-05-25 | v0.3 | AbilitySpec；Eligibility L0–L7；ResponseWindow；Hook→(sequence_id,slot)；链到 15 |
| 2026-06-18 | v0.4.3 | **§5.4** L3 历史谓词；链 [06c StatProjection](06c-stat-projections.md) |
| 2026-06-18 | v0.4 | **§8** 两层优先级：类别整批 vs 同类内自排 |
| 2026-06-18 | v0.4.1 | 移除 Replacement→Silver Rule 误链；指向 07 §3.2 Cannot |
| 2026-06-18 | v0.4.2 | §8 链 07 同时点竞争；§8.2 replacement 类内自动最近 initiate |
| 2026-09-20 | v0.4.4 | **§8.1.1** 显现独立类：不并入 FORCED 批；When 槽 95 之后剩余 impact 90 |
| 2026-09-20 | v0.4.5 | **§8.3** Would/When 对齐同一 TC；步骤差=发起 impact |
| 2026-09-20 | v0.4.6 | §8.3 Would=DECK；When 调查员 HAND / 遭遇 LIMBO |
| 2026-09-20 | v0.4.7 | §8.3 中间有 impact 非同一时刻 |
| 2026-09-20 | v0.4.8 | §4 Hook：would/when 为同一 seq 的槽，不是两套流程 |
| 2026-09-20 | v0.4.9 | §4/§8.3：抽取时钉抽取步骤 |
| 2026-09-20 | v0.4.10 | §8.3：抽取后 = 整段抽取结算完毕；抽取时仍只钉步骤 |
| 2026-09-20 | v0.4.11 | §8.3：Would / When / After 的抽牌转译指称 |
| 2026-10-28 | v0.4.26 | **§4.2.1** 本帧快速纳入 Chuck 勘误：`Fast. Play only during your turn.` |
| 2026-10-28 | v0.4.25 | **§4.2.1** 卡文句式对齐 05114：`you may {cost} to {benefit}` |
| 2026-10-28 | v0.4.24 | **§4.2.1** 升级 `PlayDeclarationPlan`：支可本帧快速/降费/结算加值；卡文收束 Constant |
| 2026-10-28 | v0.4.23 | **§4.2.1** 降费→Constant 额外费用；废 provisional（后由 v0.4.24 扩支） |
| 2026-10-28 | v0.4.22 | **§4.2.1** 曾写 provisional/WHEN（已由 v0.4.23 废止） |
| 2026-10-28 | v0.4.21 | **§4.2.1** 卡文迭代 |
| 2026-10-28 | v0.4.20 | **§4.2.1** 初稿 |
| 2026-10-27 | v0.4.19 | **§4.2** 打出包装：完整流程 + 可响应时点；链 [22 G8](22-seq-granularity.md) |
| 2026-10-22 | v0.4.18 | **§6** `ActivationPool` → `InitiationPool` / 发起池（避 Activate） |
| 2026-10-22 | v0.4.17 | **§6** 术语对齐 16 §7.0：响应池 / 发起池 |
| 2026-10-22 | v0.4.16 | **§6** 时点响应窗改意愿池（链 16 §7.1）；与 PlayerWindow 意图池（16 §7.3）分立 |
| 2026-09-21 | v0.4.15 | §4：卡牌正文 = Composition；hook 只订阅已有 seq 槽，不建 `seq.card…` |
| 2026-09-21 | v0.4.14 | **§4.2** 打出始终 `PLAY_CARD`（不是能力）；Fast 只改窗口/花费。**§8.4** Then = 内联 Seq |
| 2026-09-21 | v0.4.13 | **§4.2** 快速：打出与触发对称；无 Fast≈激活、无时点 Fast≈免费、有时点 Fast≈反应 |
| 2026-09-20 | v0.4.12 | §8.3：卡面时点不细、转译钉语义 |
