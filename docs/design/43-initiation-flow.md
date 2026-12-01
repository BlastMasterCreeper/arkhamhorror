# 43 · 发起流程（FP · 重整理）

> **状态**：设计裁决稿（AHLP-17）  
> **口径**：不拘泥旧 `AbilityInitiationPipeline` / `INIT_PRE_*` 拆步代码  
> **偏好**：有效性含费用可行性；叠费 = 查询折叠，**非**独立突变步；可行性常时随拍；**Commence = 包装时点**（非独立突变）

**对照**：Grimoire V 叙述 · [06](06-ability-initiation.md) Eligibility · [07-composition §4](07-composition.md) 有效性=CREATED · FoldCost [41](41-fold-cost.md)

---

## 0. 一句话

**发起 = 随拍有效性（只读）过门 → 突变序（Pay → AOO → Resolve）。**  
Grimoire「Commence」= **包装时点**（可 Cancel / 日志），不是与 Pay 同级的 Data 写入。  
支援打出的 Resolve **效果**默认=进入**调查员的玩家区域**；入场默认**所有者**控制 → 即进入**所有者的玩家区域**（可被卡面改写控制/落点）。事件走悬置→正文→**内联**收尾弃置（`finalize_limbo_discard`）。  
打出（`PLAY_CARD`）与发动能力**共用**这两段；入口种类不同，不要把打出收成能力。

---

## 1. 两段式总图

```text
┌─ 候选 / 窗 ─────────────────────────────────────────────┐
│  offer_play_paths / 能力枚举 → 每条路径随拍算有效性        │
│  窗只过滤「此刻可发起」；不替代有效性                       │
└────────────────────────────┬────────────────────────────┘
                             ▼
┌─ 路径的玩家选择（PI · 有限期确认）───────────────────────┐
│  ≥2 条仍合法 → Gate 选一条（或 InitiationPool 条目即路径） │
│  1 条 → 可直接发起；0 条 → 不能发起                         │
│  ≠ nest · ≠ 突变序 · ≠ Resolve 里卡面 Choice               │
└────────────────────────────┬────────────────────────────┘
                             ▼ 过门（已选定 path|ability）
┌─ A. 有效性（随 Snapshot；不写 Data；不占手续栈）─────────┐
│  对**选定**路径再读现态：限制 · 费用可行性 · 效果 dry-run  │
│  （展示/高亮阶段已按路径算过；过门前可再读，非「复核仪式」） │
│  失败 → 不进入突变序                                       │
└────────────────────────────┬────────────────────────────┘
                             ▼
┌─ B. 突变序（可记步；改 Data / nest）─────────────────────┐
│  1. Pay costs                                            │
│  2. AOO（条件触发；可 SKIP_AOO）                           │
│  3. Resolve（支援=入所有者游戏区±改写；事件=悬置+正文+内联弃置；§3.2）│
│     · Commence = 进入 Resolve 时的包装时点（非第 4 突变）  │
└──────────────────────────────────────────────────────────┘
```

COLLECT / 池选用 / **路径选择** 都是**窗侧 · PI**，**不是**突变序里的一步。

---

## 2. A · 有效性（随拍）

对**当前** `Snapshot` 求值；偏好：**常时刷新**，不为「选用后」另开复核仪式。

| 块 | 问什么 | 引擎落点（FP） |
|---|---|---|
| 限制 / 情景 / 配额 | 规则与卡面条件是否允许 | `legal` / GuardIntent · 条件 · Limit（旧 L3–L5） |
| **费用可行性** | 叠费后能否付清 | FoldCost 查询站 + 路径 `resource_cost_delta` 等 → `can_pay`（旧 L6） |
| **效果体 dry-run** | 自身效果体能否至少一项 **CREATED** | 同源走树；费用/框架弃置**不计** CREATED（旧 L7 · [07 §4](07-composition.md)） |

### 2.1 费用可行性 ∈ 有效性

- 付不起 → **不能发起**（与限制失败同类）。  
- 费用本身**不是**效果体 CREATED（弃牌/付资源是成本，不是「正文改变局面」）。  
- 空正文事件 → 编译 `EmptySettle`，L7 认 CREATED（FAQ 1.27 收口），仍须过费用可行性。

### 2.2 叠费 ≠ 独立突变步

```text
effective_cost = fold(printed, lasting FoldStat…) ± path_delta → max(0, ·)
```

- 发生在**读费用**时（有效性 `can_pay` 与突变序 Pay **共用同一折叠**）。  
- **禁止**：单独 brick「先把修正写进 Data / Intent，再付费」。  
- Grimoire「1. Apply cost modifiers」= **先叠后付**的序关系；引擎落成查询折叠，不是 `INIT_1` 写局面。

### 2.3 与窗的关系

| | |
|---|---|
| 窗 | 过滤可展示 / 可点选的路径（如 Fast 绑玩家窗；cheap = 任意允许的 PLAY_CARD） |
| 有效性 | 对**每条**候选路径**随时**可算；高亮、AI、强制自动发起都读同一套 |

### 2.4 路径的玩家选择（PI）

同一张卡可同时有多条发起路径（默认 + `AlternatePlayGrant`，如 Chuck [39](39-chuck-initiation-path.md)）。印刷「Choose one — Fast / −2 / +2」落成 **选路径**，不是打出后效果体里的 Composition `Choice`。

**选路径通常伴随能力**：Grant 来自某条 Constant / 能力时，选定该路径 **即表示使用该能力**（付其额外费用、吃其窗约束）。UI / Gate 须把「用哪条能力 → 哪条路径」一并提示，而不是只显示抽象 path_key。

| | |
|---|---|
| **是什么** | `PlayerInteractionGate` 有限期确认（或 `InitiationPool` 里每条路径各一条目，点选即选定） |
| **何时** | 突变序**之前**；对已过窗、随拍有效的路径菜单选一 |
| **输入** | 合法路径列表（每条已带自己的费用 / Fast / 额外 cost / **来源能力**） |
| **输出** | 选定的 `InitiationPath`（隐含已确认使用其 Grant 能力）→ 再进 §2 过门 / §3 突变 |
| **单路径仍提示** | 过滤后**只剩**「该能力才能实现」的路径时，**仍要做交互确认提示**（告知将使用该能力），不得因候选唯一而静默跳过 |
| **逾期** | `default_*` / headless `DefaultChoiceResolver`；不挂死 |
| **不是** | nest 子 `seq.*`；Pay/Resolve 砖；卡面正文 Choice（那是 §3 Resolve 内另一类 PI） |
| **不是 Data 参数** | 此确认只在**交互层**；**不**写入函数世界 `Data` / Intent 载荷 / `RulesMemory` 业务键——世界只看见**已选定的路径**及其费用 Intent |

```text
offer → 按路径 validity+窗 过滤
  → Gate / 池：玩家确认 path_k（= 使用其来源能力；单候选也提示）
  → 世界侧仅收到 path_k（无「已确认能力」布尔参数）
  → check_initiation_validity(snap, path_k)
  → Ok → Pay(path_k) → AOO → Resolve（含打出外壳）
```

**一条路径 = 一次完整发起候选**（费用、窗、来源能力已绑在路径上）。禁止：先按默认路径开启发起，再在中途「改选」成 Chuck Fast（那是 Would 失败读法）。禁止：把「是否用 Chuck」做成 `Data` 字段或发起参数再分支。

---

## 3. B · 突变序（过门后）

仅在有效性通过后执行。步序固定；步间可记 Chronicle / EventRecord（可选），**不要**为日志锚伪造突变。

| # | 步 | 写什么 | 备注 |
|---|---|---|---|
| 1 | **Pay** | 资源 / 行动 / 横置 / 弃牌… Intent `commit` | **唯一**费用写入步；数额来自 §2.2 折叠 |
| 2 | **AOO** | 条件满足则 nest 敌人攻击 | 付完**会引发借机**的 cost 后、主体前；`SKIP_AOO` → 原流程跳过 |
| 3 | **Resolve** | 打出效果包 / 能力体（§3.2） | 真空禁止；须在已压栈手续或本帧约定宿主内 |

**In-play 源卡在发起中离场**：手续仍跑完（Grimoire）。

### 3.1 Commence = 包装时点（非独立突变）

Grimoire「The card commences being played / effects attempt to initiate」在 FP 里落成：

| | |
|---|---|
| **是** | 进入 Resolve 时的**时点 / 日志锚**（可挂 Cancel「未结算前打断」；`INIT_3_COMMENCE` 可留作遥测名） |
| **不是** | 与 Pay 同级、单独 `commit` 一批「Commence Intent」的义务 brick |
| **区划写入** | 并入 Resolve（见 §3.2），不单开 Commence 突变步 |

能力发动：往往无打出区划；Commence 更薄，几乎只剩时点/日志。

### 3.2 打出 Resolve：支援的「打出效果」= 进入调查员玩家区域

对 **支援（asset）**，打出**不是**「空壳进场再另跑正文」。裁决链：

```text
入场默认控制者 = 所有者
打出默认效果   = 进入「调查员的玩家区域」
⇒ 常态落点     = 所有者的玩家区域
```

这是可 **CREATED** 的结算（物理区划写入），不是手续旁路。表述以**区域**为准；`SetController` 只在卡面改写控制权时对齐 `Card.controller_id`。支援卡自身的能力 / 关键词 / lasting **可以改写这一包**——改的是**这次打出的效果**，不是另开一条与打出无关的流程。

| | |
|---|---|
| **默认** | 进入**所有者的玩家区域**（因默认所有者控制） |
| **可被改** | 同卡（及适用的 Grant/Buff）叠进本次 `PLAY_CARD` Resolve 的效果包 |
| **与「进场不是效果」** | 听进场仍听**广义移动**再过滤，不铸 `seq.effect.enter_play` 钩 |

#### 3.2.0 改写控制 / 打出他人牌

| 锚 | 手牌来源 | 打出后控制 | 资源费用 |
|---|---|---|---|
| **默认** | 自己 | **所有者** | 发起者独付 |
| **08116** | 自己 | PI：同地点**任一**调查员 | 发起者独付 |
| **05319** | 另一调查员手牌 | **你的**（发起者）控制 | 发起者独付（正文未开共付） |
| **08016** | 同地点调查员手牌的 Item | **他们的**（手牌所有者 = 所有者默认） | **双方都可付资源**（见 §3.2.2） |

05319 / 08016 是「打出他人牌」能力：卡面**另行说明**控制权；不要从默认所有者控制推断「发起者必夺控制」。

**竖切锚 · 08116**（官方正文，无 personal 改写）：同地 PI → `MoveCard` 入所选 play area + `SetController`；装载 `asset_effect_rewrite`；槽位 discard `from` = 入场落点。禁止把选控制者编成 nest。

```text
Resolve（PLAY_CARD）
  ├─ [时点 Commence]                 ← 包装；可 Cancel
  ├─ 支援：打出效果 = 入调查员玩家区（默=所有者；可改写）± 其余正文
  │         └─ 槽位变化 → §3.3 槽位调和（与入槽同时）
  ├─ 事件：→悬置 → 正文 → 收尾弃置（§3.2.1 内联）
  └─ 空正文事件：EmptySettle（框架完备；L7 仍认 CREATED）
```

#### 3.2.1 事件收尾弃置 = Resolve 外壳末步内联（已裁决）

事件打出后「放入弃牌堆」是 **Resolve 外壳的最后一步**，与入手 / 显现后的 **`finalize_limbo_discard`** 同原语：

```text
悬置（limbo） → 正文（Composition / EmptySettle） → finalize_limbo_discard（仍 limbo → 对应弃牌堆）
```

| | |
|---|---|
| **形态** | **内联**（同帧连续 then；[15 §4.0.5](15-timing-entry-catalog.md)） |
| **不是** | Pay→AOO→Resolve **整趟结束后**再 nest 一条弃置子 `seq.*` |
| **归属** | **框架弃置**（每张事件都有）— **不计** 效果体 CREATED / 发起 dry-run（[07 §4.1.1](07-composition.md)）；≠ `EmptySettle` |
| **卡面「弃置某牌」** | 效果叶，另按 §4.0.5 判内联或 nest；与本框架收尾无关 |

正文未打开「须 nest 弃置」的独立时点锚 → 收尾弃置不得拆成事后 nest。

#### 3.2.2 共付资源费用（08016 · 方案+薄竖切）

**锚 · 08016** Bob Jenkins（官方；personal 无改写）：

> … play an [[Item]] asset from the hand of an investigator at your location, **under their control**. (**Both investigators may spend resources to pay its cost**).

FAQ：仅当卡面/规则指示 **as a group** 共付时，所列调查员才可贡献；默认仍「仅控制者/发起相关方可付」。

| 层 | 是什么 | 不是什么 |
|---|---|---|
| **FoldCost** [41] | 叠 **金额**（lasting ±N / 路径 delta） | **谁付** |
| **PayContribution** | 金额既定后 **谁出多少**（PI Assign） | 再叠一次费用修正 |

```text
printed → FoldCost → effective N
  → can_pay：Σ(允许支付者资源池) ≥ N
  → PI 分摊腿（player_id, amount）；sum = N；0 合法；各腿 ≤ 该池
  → 逾期默认：greedy 发起者优先再填满其余
  → Pay：多条 TransferToken（各池 → $supply）同一 Pay 包
```

| 裁决点 | 取舍 |
|---|---|
| 行动费 | 仍只扣 **发起者**（Bob 额外行动）；共付仅资源 |
| 控制 | 「under their control」= 所有者默认，**不必** SetController 改写 |
| 与 AmountPlan | 同「Assign=PI、settle=Intent[]」形；资源方向相反（池→supply），独立 `pay_contrib`，不扭伤伤/发现 Plan |
| #116 已落 | `assign_resource_contrib` / `resource_pay_intents`；`PathEvalContext.resource_copayers` + `resource_contrib` |
| 本刀已落 | `other_hand` 外壳；`offer_pay_contrib_choice` PI；05319 `run_owe_me_inner_play`（夺控+双抽） |

#### 3.2.3 他人手牌发起外壳（05319 / 08016）

```text
选牌（能力体 PI；本竖切假定已选定）
  → OtherHandPlaySpec（手牌区=所有者手牌；控制模式 KeepOwner|TakeInitiator）
  → [08016] offer_pay_contrib_choice → 确认腿 → resource_contrib
  → run_initiation（hand_region=他人手；rewrite 仅 TakeInitiator）
  → [05319] dual_draw（双方牌库顶→手牌）
```

| 模式 | 落点 | SetController |
|---|---|---|
| `KeepOwner`（08016） | `hand_owner_play_area` | 否（所有者默认） |
| `TakeInitiator`（05319） | `initiator_play_area` | 是 |

### 3.3 槽位调和（Slot reconcile）

触发：**槽位局面变化时**——带槽符号的支援入场 / 得控；减少或转换可用槽；改写占用（不再占槽、改占别类等）。**不是**「槽满则禁止打出」的默认有效性（除非卡面另写 play restriction）。

#### 3.3.1 查询模型（FP）

容量是**座位多重集**，不是「每 kind 一个整数」：

| 量 | 含义 |
|---|---|
| **座位** `Seats` | 每座 \(s=(\mathrm{kind},\,\phi)\)；\(\phi=\top\) 或 [`CharPred`](06-registration-buff-model.md)（有效特性：printed∖blank ∪ gained；常见糖 \(\mathrm{Trait}(T)\)） |
| **基础座** | RR：手 2 / 奥术 2 / 盟友·身体·饰品·塔罗各 1（皆 \(\phi=\top\)） |
| **附加座** | Grant 等折叠进 `Seats`（常带特征限制，如「额外手座位·仅 Firearm」） |
| **需求** `need(c)` | 卡面槽符展开的种类多重集（如 `[hand_2]` → Hand×2）；**印刷底** |
| **有效占用** | 印刷 `need` 经 subject-bound FoldStat `slot_need.<kind>`（`add`/`set`→≥0）→ 通用座占用数；本步**不**改限制座 φ / 授座 payload |
| **竖切锚** | **07261** Enchant Weapon：附着武器 `add +1` `slot_need.arcane`（兼 Gain Relic）；**08089** Quickdraw Holster：附着 Firearm `set 0` `slot_need.hand`（选目标须有效手占用=1） |
| **占用指派** `assignment` | 每张卡的每个**有效**需求 → 互异座位；须 kind 匹配且 \(\phi(c)\)（Shifting Slots：入场时定；座位/内容变时可重指派） |

**无溢出** \(\iff\) 存在合法指派。  
禁止只用 \(\sum\mathrm{occ}(k)\le\mathrm{cap}(k)\)：限制座不能被不合格卡占用。

**弃集反事实（已裁决）**：对候选 \(S\)，

\[
\mathrm{clear}(S) \iff \mathrm{assignable}\bigl(O\setminus S,\ \mathrm{Seats}\setminus \mathrm{grants}(S)\bigr)
\]

即同一静态终态里扣掉占用**与** \(S\) 授予的座位；不是 PI 中途动态模拟，也不是冻住检测瞬间座位只减占用。settle 后若因**其它效果**再改座位 → **新一轮** reconcile。

旧 `SlotOccupancy` 单槽单卡硬表不够用；以 **座位折叠 + 可指派性** 为准。

#### 3.3.2 检测与**同时**弃置（精确复选）

规则：超出时须 **choose and discard**（复数）其它占用支援，与新卡入槽**同时**——引擎落成 **一次确认、一批同时弃**，不是一张一张 settle 再重开窗。

```text
槽位变化 settle 后（或与入槽同时）
  → （可选）重指派：座位/内容变时允许切换谁占哪座
  → 若仍可指派 → 结束
  → 否则溢出：开 PI 复选窗
        点选 / 反选占槽支援（构建待弃集合 S）
        若 S 已 exact_cover（弃后可指派且极小）→ **禁止再点选**（仍可反选）
        仅当 S 恰好满足 → 允许「确认」
        确认后：对 S **同时**弃置（一批 Intent / Simultaneous）
```

| 操作 | |
|---|---|
| **点选 / 反选** | 在候选上开关；未满时可继续点选；**随时可反选**改口 |
| **一旦满足 → 禁再选** | 当前勾选已 **exact_cover** 时：**禁止再点选**（重点）；只能反选后再调 |
| **不可超额** | 再点使 \(S\cup\{c\}\) 已能清超但**非**极小 → 该点拒绝 |
| **确认门闩** | 仅当勾选 **exact_cover** 时才可确认 |
| **逾期** | `default_*` / headless 解一组合法精确集；不挂死 |

- **PI** = 有限期复选 + 确认；**不是** nest `seq.choose.*`，也**不是**「弃一张 → 再 ask」。  
- **禁止真空**改 Store；弃置仍走 Intent / 退场结算。

#### 3.3.2b 同时 settle vs 入场时点上的响应 nest（勿混）

两件不同的事：

| 问题 | 答案 |
|---|---|
| **槽位弃置** 要不要做成「入场完成后再 nest 子调和」？ | **不要**——弃置与入槽**同时**；PI 预选 S → 核校验 → 同一 settle 包 `入场(C) ∥ 弃置(S)` |
| **入场时**（听广义移动→进场过滤）上，其它能力/响应能不能 **nest**？ | **能**——同时弃置**不关闭、不禁止**入场时点开窗；合法 Forced / `[reaction]` 等仍按 TimingBus / ResponsePool 进窗，选用后照常 nest |

```text
commit Simultaneous { Place(C), Discard(S…) }
  → 入场时点（C）：可 offer → 其它响应可 nest     ← 本题：允许
  → 退场时点（S 中各卡）：同样可 offer / nest
  （不要把「弃置与入场同时」理解成「入场时点禁止嵌套响应」）
```

同时批内多条结算的时点竞争 / 队长排序仍走既有同时点规则（07）；与「槽位调和本身不要事后 nest」无关。

#### 3.3.3 入场导致超出：新来者非优先（规则缺口补）

Grimoire / RR：超出时弃 **其它** 支援腾位。规则未写「若其它皆不可离场」时是否可弃刚入场卡——**下列为项目补全（推测）**，与 03530 等局面对齐。

| 规则 | |
|---|---|
| **保护集** | 因卡 **C 入场/得控** 触发 → C ∈ `deferred` |
| **默认候选** | 控制者下、占相关溢出槽、**可离场**、∉ `deferred` |
| **放开 deferred** | 仅当默认候选**无法组成**任何恰好满足缺口的集合时，才把 `deferred ∩ can_leave` 纳入可选 |
| **不可离场** | Permanent、partner「除非击败」、卡面 cannot leave、Restriction 拦住离场 → **不进**候选 |

例：威胁区 **约束衣（03530）** 占手/身体时再打占手/身体支援 → 勾选集合默认不含新卡；仅当没有其它可选组合能凑够腾位时，才允许勾选刚入场卡。

```text
pool = can_leave_occupiers \ deferred
  → 存在精确满足的子集？ → PI 复选于 pool
  → 否 → pool′ = pool ∪ (deferred ∩ can_leave)；再 PI
仍无合法子集 → 规则边界 / 裁决钩
```

#### 3.3.4 与有效性

| | |
|---|---|
| 默认 | 槽满**不**阻断 `PLAY_CARD` 有效性；入场后/同时调和 |
| 例外 | 卡面写明须有空槽等 → 进 §2 限制/条件 |

#### 3.3.5 规则核心 vs 玩家交互

世界 / 规则核只认**客观谓词与结算**；勾选过程停在 Gate，**不**写入 `Data`。  
PI 上的禁再选 / 拒超额 = **交互便利**，**不能**代替规则核校验——确认送达的 S 必须再过核。

| 层 | 内容 |
|---|---|
| **规则核心** | 何时触发；`Seats`（含 \(\phi\)）/ 可指派性；超限；`can_leave`；`deferred` 与 pool；**`exact_cover(S)` 谓词**；确认后对 S **同时**弃置 |
| **玩家交互（PI）** | 展示 pool；点选 / 反选；满足后禁再选、未满拒超额（UX）；确认门闩；时限 / 逾期默认 |
| **核校验（必做）** | 收到确认（或逾期默认）的 S 后：`S ⊆ pool`、每张可离场、无非法 deferred、**`exact_cover(S)`**；失败 → 拒收 / 重开窗 / 回落默认合法集——**禁止**盲信客户端勾选直接 `commit` |

```text
规则核：overflow? → pool → Legal = { S ⊆ pool | exact_cover(S) }
PI：点选/反选（可做 UX 门闩）→ 提交 S′
规则核：S′ ∈ Legal？ → 是：同时弃置(S′)；否：拒收
```

Shifting Slots 的座次选择同理：PI 提交指派，**规则核校验**合法性后再写入。

### 3.4 明确不是突变序的东西

| 旧名 / 说法 | 归宿 |
|---|---|
| `INIT_PRE_RESTRICTIONS`「复核」 | 并入 §2 随拍有效性 |
| `INIT_PRE_COST_CHECK` | 并入 §2 费用可行性 |
| `INIT_1_APPLY_MODIFIERS` | 并入 §2.2 查询折叠（可打日志，不写 Data） |
| `INIT_3_COMMENCE` | §3.1 包装时点；区划并入 Resolve |
| COLLECT L0–L5 | 窗侧候选；发起前有效性会再读现态 |
| 多路径「Choose one」 | §2.4 PI 选路径（非 Resolve Choice） |
| leave / enter | 时点视角（如 SwapPlaces）；不是发起步骤 |

---

## 4. 入口种类（同管线，不同载荷）

| 入口 | 有效性要点 | Resolve |
|---|---|---|
| `PLAY_CARD` 支援 | 路径；Fast 窗约束 | **打出效果**=入调查员玩家区（默=所有者；可改写）± 其余正文 |
| `PLAY_CARD` 事件 | 同上 | 悬置 → 正文 → **内联** `finalize_limbo_discard`（§3.2.1）；空正文=`EmptySettle` |
| 激活 / 免费 / 反应 | Hook + 能力费用 | 能力体（通常无打出效果包） |
| Forced | 窗内自动；仍过有效性 | 同能力体 |

路径模型（Chuck 等）见 [39](39-chuck-initiation-path.md)：额外费用 → **可选路径**，非 Would。

---

## 5. 与旧七步 ID 对照（迁移）

| 旧 Pipeline ID | 本整理 |
|---|---|
| `INIT_PRE_RESTRICTIONS` | §2 限制块 |
| `INIT_PRE_COST_CHECK` | §2 费用可行性 |
| `INIT_1_APPLY_MODIFIERS` | §2.2 折叠（非突变） |
| `INIT_2_PAY_COSTS` | §3 Pay |
| `INIT_2B_AOO` | §3 AOO |
| `INIT_3_COMMENCE` | §3.1 包装时点（非突变 brick） |
| `INIT_4_RESOLVE` | §3 Resolve（含原 commence 区划） |

实现时可保留字符串作**遥测/日志**，语义以本文为准；**禁止**再把 Pre/叠费/Commence 做成与 Pay 同级的 Data 写入 brick。

---

## 6. FP 落地建议（后续竖切，本文不实现）

1. `check_initiation_validity(snap, path|ability) -> Ok|Forbid(reason)` — 只读；含 FoldCost `can_pay` + 效果 dry-run。  
2. `run_initiation(snap, …) -> Snapshot'` — 仅 Ok 后：Pay intents →（AOO stub/SKIP）→ Resolve（外壳+正文）。  
3. 首刀：`PLAY_CARD` 默认路径 + 资源费；AOO stub；支援 Resolve = 入所有者游戏区 Intent；事件 = limbo/`EmptySettle`。  
4. 不接：完整 COLLECT UI、完整 AOO nest、gdext 暴露。

---

## 7. 修订

| 日期 | 说明 |
|---|---|
| 2026-11-30 | v0.1：AHLP-17 两段式重整理；有效性含费用；叠费非独立突变步 |
| 2026-11-30 | v0.2：§2.4 路径玩家选择 = 发起前 PI；≠ Resolve 卡面 Choice |
| 2026-11-30 | v0.3：选路径=用对应能力；单候选仍提示；确认仅交互层，非 Data 参数 |
| 2026-11-30 | v0.4：突变序=Pay→AOO→Resolve；Commence=包装时点；limbo/进场并入 Resolve |
| 2026-11-30 | v0.5：支援打出效果=放到所有者游戏区域；卡面可改写该包；≠另开外壳 |
| 2026-11-30 | v0.6：§3.3 槽位调和；入场溢出新来者非优先；03530 例 |
| 2026-11-30 | v0.7：槽位弃置=同时精确复选（点选/反选至恰好满足才确认）；新卡兜底标为规则缺口补 |
| 2026-11-30 | v0.8：勾选一旦恰好满足 → 禁止再点选（仍可反选） |
| 2026-11-30 | v0.9：§3.3.5 槽位：规则核 vs PI 分界 |
| 2026-11-30 | v0.10：确认后的 S 必须经规则核 exact_cover 等校验；PI 门闩不可代核 |
| 2026-11-30 | v0.11：入场∥弃置同时 settle；入场时点上其它响应仍可 nest（与调和勿事后 nest 区分） |
| 2026-11-30 | v0.12：§3.2.1 事件收尾弃置 = Resolve 外壳末步内联 `finalize_limbo_discard`；非整趟后再 nest |
| 2026-11-30 | v0.13：§3.3.1 容量=带 \(\phi\) 的座位多重集；溢出=无可指派；限制特征座计入检测 |
| 2026-11-30 | v0.14：`clear(S)` 反事实同时撤 \(\mathrm{grants}(S)\)；非冻座只减占用 |
| 2026-11-30 | v0.15：座位 \(\phi\) = `CharPred`（有效特性查询）；`AssignCtx` 注入 defs/blank/Data |
| 2026-11-30 | v0.16：通用座占用数 = 印刷 need ⊕ subject FoldStat `slot_need.<kind>`；限制座 payload 另开 |
| 2026-11-30 | v0.17：竖切 07261（+arcane）/ 08089（手占用 set 0）；有效需求须扫各类（含印刷 0 的 add） |
| 2026-12-01 | v0.18：支援打出默认入所有者区（`asset_effect_rewrite`）；入场溢出 PI exact_cover → Simultaneous 入场∥弃置 |
| 2026-12-01 | v0.19：§3.2 竖切 08116 控制者改写（PI 选同地调查员 → rewrite MoveCard+SetController） |
| 2026-12-01 | v0.20：入场默认所有者控制；§3.2.0 05319/08016；§3.2.2 共付=PayContribution≠FoldCost |
| 2026-12-01 | v0.21：§3.2.3 他人手牌外壳；共付 PI offer；05319 夺控+双抽竖切 |
