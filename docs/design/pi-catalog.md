# Player Interaction（PI）种类表

> **角色**：FP / 竖切工作索引 — 按**用途**分类列出现有 id、状态、是否已竖切。  
> **规格全集**：[`ChoiceKind` 与域目录见 16](16-player-interaction.md)；目标 DSL 见 [21](21-selection-spec.md)。  
> **本表不另造枚举**：id 是工作名；落地时仍走 `PlayerInteractionGate` + 16 的 Kind。

竖切期间填充。界面后做；先固定**语义门闩**（候选 / 确认条件 / 默认 / 写入何处）。

## 硬约定

- 一律 `PlayerInteractionGate`：有限期确认；逾期用默认；**不是** nest、也不是 Composition Then。
- **PI 不落世界**：确认 / 点选 / 分配会话仅交互层（含逾期默认）；世界只收确认后折成的 Intent / 结算。
- **普通付费不是 PI**：不专开「如何支付费用」；费用类仅共付分摊（`pay_contrib`）与可选 X 取值（`pay_x`）。
- 门闩不能代替规则核：确认送达后仍过核谓词（如 exact_cover、分摊和）。
- 新增竖切触及 PI 时：**先增行或改状态**，再写代码。

### 状态图例

| 标记 | 含义 |
|---|---|
| ✅ | 已竖切（核 + 门闩语义可用） |
| 核✅ 窗⏳ | 规则核 / API 已竖切；交互窗 / UI 倒计时后置 |
| ⏳ | 占位或待竖切 |
| ⏳ FP | 依赖检定 / FP 加厚后再切 |

---

## 按用途分类

### 1. 发起前

多路径 / 打出形式择一；确认**仅交互层**，世界只收已选 path。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `path_choice` | 路径选一 | 随拍有效路径 | 选一条 | 单候选也提示；逾期=首条 | 交互层 only → 世界收已选 path | Chuck 09072 / #112 | ✅ |

### 2. 费用分摊（及可选 X 取值）

费用金额由 FoldCost 查询。**普通付费不是 PI**（不专开「如何支付费用」行）；本类只收 **共付谁付多少**，以及可选的 **X 取值参数**（不是「怎么付」）。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `pay_contrib` | 资源共付分摊 | 可付玩家 + 金额 | 分摊和=应付 | greedy / 发起者全付 | PayContribution → settle | 08016 / #117 | 核✅ 窗⏳ |
| `pay_x` | X 费用取值 | 合法 X 域 | 取一值（参数） | 常取 0 或最小 | 费用参数 | Letter X | ⏳ |

### 3. 槽位

超占调和与座位指派；确认后核校验再 settle。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `slot_exact_cover` | 槽位精确弃集 | pool（可离场占槽） | exact_cover + ⊆pool | headless 极小可清集 | 确认后 settle 弃集 | #113/#116 | 核✅ 窗⏳ |
| `slot_assign` | 座位指派 | 卡×合法座 | 全局可指派 | 任意最大匹配 | 指派表（交互→结算） | — | ⏳ |

### 4. 控制者 / 落点

打出默认效果改写（place + SetController）；仍是发起 Resolve 前段，经 PI 选人/落点。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `control_place` | 控制者/落点 | 同地调查员等 | 单选 | 所有者 / 规则指定 | SetController + place | 08116 / #116 | ✅ |

### 5. 目标与分支

卡面选目标 / must·may 分支 / 是否发动；经 SelectionSpec + Gate。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `target_entity` | 实体目标 | Eligibility + SelectionSpec | 单/多选 bound | `default_index` | RulesMemory / 指称 | 21 | ⏳ 按卡填 |
| `choose_branch` | 效果分支 | dry-run 可选项 | 选一支 | must→首支可执行；may→跳过 | 后续 Composition | ST.7 Choice 等 | ⏳ |
| `optional_effect` | 是否结算「可以」 | 发动 / 跳过 | 选一端 | 常=跳过 | 是否解释子树 | May / Optional | ⏳ |
| `use_ability` | 是否发动能力 | 发动 / 不用 | 选一端 | 常=不用（窗超时） | 入 Initiation / 响应池放行 | [reaction] / 窗 | ⏳ |

### 6. 检定相关

ST.2 投入、ST3↔ST4 符号/额外揭示确认；框架步内 Gate，不另开 nest。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `commit_cards` | 投入卡 | 手牌合法 skill/… | 结束投入 | 不投入 | 检定状态 | ST 引擎 | ⏳ FP |
| `chaos_resolve` | 符号/额外揭示相关确认 | 依卡 | 依卡 | 依卡 | 检定 | 07110 / 60406 等 | ⏳ |
| `chaos_pick` | 选 chaos token | 已揭示 / 可封印集 | 选 1（或规则 N） | 首枚 / 规则 | seal / resolve 载荷 | Olive 等 | ⏳ |

### 7. 伤害 / 恐怖分配（AmountPlan Assign）

**Assign = PI，不是结算、不是时点砖**。序：建 Plan → FoldStat 叠量 → Assign（本类）→ settle。见 [07 §4](07-effect-resolution.md)。伤害与恐怖**同一门闩**，用参数区分。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `amount_assign` | 分配伤/恐 | 合法承受者 + cap；`kind=damage\|horror` | 分摊和=pending | headless 全打默认目标 | Assign 确认 → Apply settle | 07 §4；GD Gate 有骨架 | ⏳ FP 加厚 |
| `choose_trauma` | 选创伤类型 | physical / mental | 选一类 | 规则/队长惯例 | trauma 记录 | 同时归零 | ⏳ |

### 8. 并列裁决 / Prey WHO

并列目标、猎物 WHO；**交互层**（含 `AutoChoiceMode`），**不进世界**；世界只收确认后的交战等 Intent。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `prey_who` | Prey / 自动交战 WHO | Prey 过滤后并列 | 选一调查员 | `AutoChoiceMode`：ASK / 注册序 / 随机 | 交战 Intent | FP prey / AutoChoiceMode | 核✅ 窗⏳ |
| `tie_break` | 队长并列裁决 | 等距 / spawn 点等 | 队长选一 | 首项 / 注册序 | 指称 → 后续效果 | Hunter / spawn | ⏳ |

### 9. 排序

同时点多条能力 / 卡序 / 攻击序；队长或触发者决策。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `order_simultaneous` | 同时能力排序 | 同窗多条 | 全排列确认 | 注册 / COLLECT 序 | 执行序 | Forced / reaction 批 | ⏳ |
| `order_cards` | 卡牌顺序 | 同时入手/弃/显现 | 排序 | 揭示序 | 区序 | EnterHand 等 | ⏳ |
| `order_player` | 调查员顺序 | 在场调查员 | 队长定首 + 向 | 队长为先 | 回合/框架序 | in player order | ⏳ |
| `order_attacks` | 攻击结算顺序 | 多敌 AOO / Massive 多 inv | 排序 | 注册序 | 攻击 nest 序 | AOO / Massive | ⏳ |

### 10. 搜寻 / 弃选

Search 取留、选弃哪些牌（费用弃牌亦可能叠 `pay_cost`）。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `search_take` | Search 取留 | 顶 N / 可见集 | 取哪些；其余回置 | 不取 / 首张 | 区移动 Intent | `seq.effect.search` | ⏳ |
| `discard_select` | 选弃哪些牌 | hand / play 合法集 | exactly N 等 | headless 前 N | discard settle | 卡面 discard N | ⏳ |

### 11. 窗口确认 / 客户端意图（薄）

关窗、Pass；**选基础行动本身**属客户端 `ActionRequest`，不进本表核心行（见 16 §4 末）。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `confirm_step` | 确认继续 / 关窗 | 继续 / Pass | 选一端 | 超时关窗 | 关 PlayerWindow | 调查阶段窗 | ⏳ |

### 12. Setup / 剧本

局外与 setup；后置。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚 | 状态 |
|---|---|---|---|---|---|---|---|
| `setup_choice` | Setup 选项 | 难度 / 队长 / mulligan… | 依项 | 随机 / 规则 | setup 状态 | 16 §5.9 | ⏳ |
| `campaign_decision` | 剧本分支 | 升级 / 换人 / guide… | 依项 | 依指南 | CampaignLog | 16 §5.9 | ⏳ |

---

## 已竖切速览

| 用途类 | 已竖切 / 核就绪 | 占位 |
|---|---|---|
| 发起前 | `path_choice` ✅ | — |
| 费用分摊 | `pay_contrib` 核✅ | `pay_x`（取值参数；普通付费非 PI） |
| 槽位 | `slot_exact_cover` 核✅ | `slot_assign` |
| 控制/落点 | `control_place` ✅ | — |
| 目标与分支 | — | `target_entity` · `choose_branch` · `optional_effect` · `use_ability` |
| 检定 | — | `commit_cards` · `chaos_resolve` · `chaos_pick` |
| 伤恐 Assign | —（GD Gate 骨架有） | `amount_assign`（`kind=damage\|horror`）· `choose_trauma` |
| Prey / 并列 | `prey_who` 核✅ | `tie_break` |
| 排序 | — | `order_*` ×4 |
| 搜寻/弃选 | — | `search_take` · `discard_select` |
| 窗确认 | — | `confirm_step` |
| Setup/剧本 | — | `setup_choice` · `campaign_decision` |

---

## 变更

- 2026-12-01：初表（发起/槽位/共付/控制 + 占位行；Project store）。
- 2026-12-03：按用途分类整理；补 Assign / Prey WHO / 排序 / 搜寻 / Setup 等缺类占位；强调 PI 不落世界；入库 `docs/design/pi-catalog.md`。
- 2026-12-03：裁决——普通付费非 PI；删 `pay_cost` 占位；本类仅 `pay_contrib` + 可选 `pay_x`（取值参数）。
- 2026-12-03：裁决——伤/恐分配合并为 `amount_assign`（参数 `kind=damage|horror`）；保留 `choose_trauma`。
