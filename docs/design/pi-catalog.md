# Player Interaction（PI）种类表

> **角色**：FP / 竖切工作索引 — 按**选择对象**列出现有 id、状态、是否已竖切。  
> **规格全集**：[`ChoiceKind` 与域目录见 16](16-player-interaction.md)；目标 DSL 见 [21](21-selection-spec.md)；**Rust / GDExtension 封闭 5 类交互协议与域适配器**见 [45](45-player-interaction-contract.md)。  
> **本表不另造枚举**：id 是工作名；落地时仍走 `PlayerInteractionGate` + 16 的 Kind。  
> **勿按功能场景硬分桶**：发起前 / 检定 / Setup 等只作「竖切锚」备注，不作一级分类。

竖切期间填充。界面后做；先固定**语义门闩**（候选 / 确认条件 / 默认 / 写入何处）。

## 硬约定

- 一律 `PlayerInteractionGate`：有限期确认；逾期用默认；**不是** nest、也不是 Composition Then。
- **PI 不落世界**：确认 / 点选 / 分配会话仅交互层（含逾期默认）；世界只收确认后折成的 Intent / 结算。
- **普通付费不是 PI**：不专开「如何支付费用」；共付分摊走 `pay_contrib`，X 取值走 `pay_x`。
- 门闩不能代替规则核：确认送达后仍过核谓词（如 exact_cover、分摊和）。
- **一级分类 = 选择对象**；功能锚只写在「竖切锚」列。
- 新增竖切触及 PI 时：**先增行或改状态**，再写代码。

### 薄默认（无 UI / headless）

不假装完整交互窗。电子版自动策略见 [16 §3.2](16-player-interaction.md) `AutoChoiceMode`：

| 选择对象 | 无 UI 薄默认 |
|---|---|
| **非数值**（实体·卡·座位 / 路径·分支·标签 / 排序 pick-next / 是否·二元 / 并列 WHO 等） | **`AutoChoiceMode.RANDOM`**：在**合法候选**中随机（`DefaultChoiceResolver` + seed 可复现） |
| **数值·金额**（`pay_x`）与 **分摊 Assign**（`amount_assign` / `pay_contrib`） | 本波**仍用既有默认**（0/最小、全打默认目标、greedy 等）；RANDOM 也不改摊 |

- `ASK` / `REGISTRATION_ORDER`：仍按 `default_index` / 注册序（测例可钉死）。
- `order_*` 在 RANDOM 下薄实现为**打乱剩余表**（等价反复随机 pick-next），不是多轮 UI。

### 状态图例

| 标记 | 含义 |
|---|---|
| ✅ | 已竖切（核 + 门闩语义可用） |
| 核✅ 窗⏳ | 规则核 / API 已竖切；交互窗 / UI 倒计时后置 |
| ⏳ | 占位或待竖切 |
| ⏳ FP | 依赖检定 / FP 加厚后再切 |

---

## 按选择对象分类

### 1. 实体 · 卡 · 座位

选谁 / 哪几张卡 / 哪个座位（或卡→座映射）。并列 WHO、槽位弃集等同形。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚（功能备注） | 状态 |
|---|---|---|---|---|---|---|---|
| `target_entity` | 实体目标 | Eligibility + SelectionSpec | 单/多选 bound | 薄=随机；否则 `default_index` | RulesMemory / 指称 | 卡面目标；[21](21-selection-spec.md) | ⏳ 按卡填 |
| `control_place` | 控制者/落点 | 同地调查员等 | 单选 | 所有者 / 规则指定（规则钉死优先） | SetController + place | 打出改写；08116 / #116 | ✅ |
| `prey_who` | Prey / 交战 WHO | Prey 过滤后并列 | 选一调查员 | 薄=`AutoChoiceMode.RANDOM` | 交战 Intent | 自动交战 / Prey | 核✅ 窗⏳ |
| `tie_break` | 并列实体裁决 | 等距 inv / spawn 地点等 | 队长选一 | 薄=随机；否则首项/注册序 | 指称 → 后续 | Hunter / spawn | ⏳ |
| `commit_cards` | 投入卡集 | 手牌合法 skill/… | 结束投入（可空） | 薄=随机子集；否则不投入 | 检定状态 | ST.2 | ⏳ FP |
| `search_take` | Search 取留卡 | 顶 N / 可见集 | 取哪些；其余回置 | 薄=随机；否则不取/首张 | 区移动 Intent | `seq.effect.search` | ⏳ |
| `discard_select` | 选弃卡集 | hand / play 合法集 | exactly N 等 | 薄=随机 N；否则前 N | discard settle | 卡面 discard N | ⏳ |
| `slot_exact_cover` | 槽位精确弃集 | pool（可离场占槽） | exact_cover + ⊆pool | 极小可清集（核约束优先） | settle 弃集 | 超占调和；#113/#116 | 核✅ 窗⏳ |
| `slot_assign` | 座位指派 | 卡×合法座 | 全局可指派 | 薄=随机最大匹配；否则任意最大匹配 | 指派表 → 结算 | 手动/移位配座 | ⏳ |
| `chaos_pick` | 选 chaos token | 已揭示 / 可封印集 | 选 1（或规则 N） | 薄=随机；否则首枚/规则 | seal / resolve 载荷 | Olive 等 | ⏳ |

### 2. 数值 · 金额

选一个标量（不是「怎么付」）。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚（功能备注） | 状态 |
|---|---|---|---|---|---|---|---|
| `pay_x` | X 取值 | 合法 X 域 | 取一值 | **既有**：常取 0 或最小（RANDOM 不改） | 费用参数 | Letter X | ⏳ |

### 3. 路径 · 分支 · 标签选项

互斥选项中选一支（发起路径、效果支、枚举标签、局外选项等同形）。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚（功能备注） | 状态 |
|---|---|---|---|---|---|---|---|
| `path_choice` | 路径选一 | 随拍有效路径 | 选一条 | 薄=随机；否则逾期=首条；单候选也提示 | 交互层 only → 世界收 path | 发起前；Chuck 09072 / #112 | ✅ |
| `choose_branch` | 效果分支 | dry-run 可选项 | 选一支 | 薄=随机可执行支；否则 must→首支 / may→跳过 | 后续 Composition | ST.7 Choice 等 | ⏳ |
| `choose_trauma` | 创伤类型标签 | physical / mental | 选一类 | 薄=随机；否则规则/队长惯例 | trauma 记录 | 同时归零 | ⏳ |
| `chaos_resolve` | 符号相关选项 | 依卡选项集 | 依卡 | 薄=随机；否则依卡 | 检定载荷 | ST3↔ST4；07110 / 60406 | ⏳ |
| `setup_choice` | Setup 选项 | 难度 / 队长 / mulligan… | 依项 | 薄=随机 / 规则 | setup 状态 | 16 §5.9 | ⏳ |
| `campaign_decision` | 剧本选项 | 升级 / 换人 / guide… | 依项 | 依指南（规则优先；非薄随机） | CampaignLog | 16 §5.9 | ⏳ |

### 4. 排序（选下一项优先 · 非一次排全序）

**钉**：`order_*` **不是**一次给出全排列。每次从**剩余候选**里选 **1 个优先结算**；对其余可再 ask，或逾期/策略用默认序消化剩余。命名保留 `order_*`（历史 / 16 Kind），语义 = **pick-next / priority among remaining**。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚（功能备注） | 状态 |
|---|---|---|---|---|---|---|---|
| `order_simultaneous` | 同时项·选下一项 | 同窗剩余能力/效果 | 选 1 个优先；再对剩余重复或默认 | 薄=随机打乱剩余；否则注册/COLLECT 序 | 下一项执行指称 | Forced / reaction 批 | ⏳ |
| `order_cards` | 卡牌·选下一项 | 同时入手/弃/显现剩余卡 | 选 1 张优先；再对剩余重复或默认 | 薄=随机打乱剩余；否则揭示序 | 下一项区序指称 | EnterHand 等 | ⏳ |
| `order_player` | 调查员·选下一项 | 在场剩余调查员 | 常先选首动；其余默认可顺时针 | 薄=随机打乱剩余；否则队长为先+向 | 首动/下一项指称 | in player order | ⏳ |
| `order_attacks` | 攻击·选下一项 | 多敌 AOO / Massive 剩余目标 | 选 1 个优先；再对剩余重复或默认 | 薄=随机打乱剩余；否则注册序 | 下一项攻击 nest | AOO / Massive | ⏳ |

### 5. 是否发动 · 二元确认

是/否、发动/跳过、继续/Pass。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚（功能备注） | 状态 |
|---|---|---|---|---|---|---|---|
| `optional_effect` | 是否结算「可以」 | 发动 / 跳过 | 选一端 | 薄=随机；否则常=跳过 | 是否解释子树 | May / Optional | ⏳ |
| `use_ability` | 是否发动能力 | 发动 / 不用 | 选一端 | 薄=随机；否则常=不用（窗超时） | Initiation / 响应池·发起池放行 | [reaction] ResponseWindow #165；PlayerWindow InitiationPool nest #AHLP-76 | 核✅ 窗⏳ |
| `confirm_step` | 确认继续 / 关窗 | 继续 / Pass | 选一端 | 薄=随机；否则超时关窗 | 关 PlayerWindow | 调查阶段窗；FP `drive_player_window` 空池关窗 #AHLP-76 | 核✅ 窗⏳ |

### 6. 分摊 Assign

把已定总量摊到多个接收者（**Assign ≠ settle**；序：建 Plan → Fold → Assign → settle）。见 [07 §4](07-effect-resolution.md)。

| id | 名称 | 候选 | 确认条件 | 默认 | 写入 | 竖切锚（功能备注） | 状态 |
|---|---|---|---|---|---|---|---|
| `amount_assign` | 伤/恐分摊 | 合法承受者 + cap；`kind=damage\|horror` | 分摊和=pending | **既有**：全打默认目标（RANDOM 不改摊） | Assign → Apply settle | AmountPlan；07 §4 | ⏳ FP 加厚 |
| `pay_contrib` | 资源共付分摊 | 可付玩家 + 金额 | 分摊和=应付 | **既有**：greedy / 发起者全付 | PayContribution → settle | 08016 / #117 | 核✅ 窗⏳ |

---

## 已竖切速览（按选择对象）

| 选择对象 | 已竖切 / 核就绪 | 占位 |
|---|---|---|
| 实体·卡·座位 | `control_place` ✅；`prey_who` · `slot_exact_cover` 核✅ | `target_entity` · `tie_break` · `commit_cards` · `search_take` · `discard_select` · `slot_assign` · `chaos_pick` |
| 数值·金额 | — | `pay_x` |
| 路径·分支·标签 | `path_choice` ✅ | `choose_branch` · `choose_trauma` · `chaos_resolve` · `setup_choice` · `campaign_decision` |
| 排序（选下一项优先） | — | `order_*` ×4（非一次排全序） |
| 是否发动·二元 | `use_ability` · `confirm_step` 核✅ 窗⏳ | `optional_effect` |
| 分摊 Assign | `pay_contrib` 核✅ | `amount_assign` |

---

## 变更

- 2026-12-01：初表（发起/槽位/共付/控制 + 占位行；Project store）。
- 2026-12-03：一度按用途分桶；入库 `docs/design/pi-catalog.md`。
- 2026-12-03：裁决——普通付费非 PI；删 `pay_cost`；保留 `pay_contrib` + 可选 `pay_x`。
- 2026-12-03：裁决——伤/恐合并为 `amount_assign`（`kind=damage|horror`）；保留 `choose_trauma`。
- 2026-12-03：纠正——**勿按功能场景硬分桶**；改按**选择对象**重排；功能锚仅作竖切备注。
- 2026-12-03：钉——`order_*` = 从剩余候选选 1 个优先结算（再重复或默认），**不是**一次排全序；命名备注 pick-next。
- 2026-12-03：薄默认——非数值无 UI → `AutoChoiceMode.RANDOM`；数值/`amount_assign`/`pay_contrib` 本波仍既有默认。
- 2026-12-04：`use_ability` / `confirm_step` → 核✅ 窗⏳（PlayerWindow InitiationPool nest 开火 #AHLP-76）。
- 2026-12-28：落地统一 5 类交互协议与域适配器（`arkham_rules::interaction`，含 `ViewStateDto` 与 `RulesBridge` 绑定），详见 [45-player-interaction-contract.md](45-player-interaction-contract.md)。
