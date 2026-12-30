# FP AbilitySpec 可装载 IR（封闭 schema）

> **任务**：AHLP-105 / AHLP-107  
> **对照**：prefs（时点≠条件 · 调查=test_kind · ST.6=Determine · **卡面描述文本一律是能力** · play ∈ AbilityKind · **additional cost to play**）· [fp-translation-sample.md](fp-translation-sample.md) · [fp-translation-sample-event.md](fp-translation-sample-event.md) · [fp-translation-sample-double.md](fp-translation-sample-double.md) · design/06 AbilitySpec · design/07 Composition · design/25 Eff · design/04 ST · design/43 Initiation · FAQ 1.6 / 1.7  
> **硬要求**：核可反序列化 + 未知字段/未知变体拒绝；**禁止**糖 trigger（如 `successfully_investigate`）；hook=`(flow_id, slot)`；成功与检定种类属 **condition**  
> **范围**：静态装载规格（Capability 挂载前）。场面答案、PI 会话、运行时 limit 计数 **不进** IR。  
> **书写 / 装载**：规则内核专用语言是首选书写形，见 [fp-ability-ir-text.md](fp-ability-ir-text.md)。本文件钉 JSON 装载形。文本 IR 版见 [fp-ir-edition.md](fp-ir-edition.md)；既有 JSON 活文档保持对照，不替换。

---

## 0. 裁决钉死（本 schema 必须服从）

| # | 裁决 | IR 后果 |
|---|---|---|
| 1 | **时点 ≠ 条件** | `hook` 订 `(flow_id, slot)`，原用语另写 `timing_word`；成功/失败、检定种类等一律进 `condition` |
| 2 | **禁糖 trigger** | 无 `trigger` 字符串字段；无 `successfully_investigate` / `after_fight` 等合并键 |
| 3 | **调查场合 = `test_kind: investigation`** | 不绑 `seq.action.investigate`；行动只是衍生入口之一 |
| 4 | **ST.6 = Determine success/failure** | 槽名 **`ST_6_DETERMINE`**；禁止 `ST_6_RESOLVE_RESULT` / 把 ST.6 叫成 resolve/apply |
| 5 | **ST.7 = Apply results** | 槽名 `ST_7_APPLY`；卡面 *If you succeed* 后果属 ST.7 内联 plan，**不是** ST.6 reaction hook |
| 6 | **卡面描述文本一律是能力** | 含打出正文；Ability = **Composition 包装** + **转译单元**；`play` 只是 AbilityKind 之一 |
| 7 | **切分不跟印刷换行** | 按机械发起 / 窗口 / 效果边界拆单元；印刷段落仅参考 |

---

## 1. 顶层：`AbilitySpecIr`

**能力（Ability）** 是卡面可执行描述的统一包装：静态、可装载、可校验的一棵规格 = 转译单元。打出正文、反应、显现、Constant… 都落在同一形上，仅 `ability_kind`（及 hook 等字段取值）不同。

对应 design/06 `AbilitySpec` 的 FP 核（hook / condition / limit / effect）；费用（`costs`）本版可空数组，竖切后置。

```text
AbilitySpecIr {
  card_code:      string?            // 可选；卡牌语料（fp-cards-ir.json）每条必填，由顶层 card "<code>" { ... } 自动注入
  campaign_id:    string?            // 可选；剧本语料由 campaign "<id>" { ... } 自动注入
  scenario_id:    string?            // 可选；冒险语料由 scenario "<id>" { ... } 自动注入
  ability_id:     AbilityId          // 非空全局唯一 id；带作用域块自动规范化为 "<scope>:<ability_id>"
  ability_kind:   AbilityKind        // 封闭枚举（含 play；同级）
  active_zone:    ActiveZoneIr?      // 可选；仅非默认区生效能力显式标明具体区名（hand / committed / discard）。省略 = 默认场上区 play。框架正文写 play_area，与 play 同属场上区。in_play / out_of_play 不是区名
  action_type:    ActionTypeIr?      // 可选；粗体标示词 Fight./Evade./… → 能力属性（≠ 自动挂 seq.initiation）
  play_form:      PlayForm           // 默认 play_action；仅 play 可 fast_*（省略 = play_action）
  hook:           AbilityHookIr?     // L0 订阅键。基本行动与静态持续（constant）不写 hook
  condition:      Cond               // L3；可 Always
  limit:          LimitIr            // L5；可 Unlimited
  costs:          PayBody (= EffIr[]) // Pay 挂载；与 effects 同构；可空
  effects:        EffectBody         // 一律 flows 数组（单 flow = [{flow}]；无裸对象 / 无 {group}）
}
```

### 1.0 `action_type`（粗体行动标示词 · 能力属性）

| 规则 | |
|---|---|
| 来源 | 印刷粗体 `Fight.` / `Evade.` / `Investigate.` / … |
| 字面 | `fight` / `evade` / `investigate` / `move` / `engage` / `parley` / `resign` |
| 语义 | ability **属性**；标定 perform 种类与借机等 |
| **不**做 | **不**因有标示词就默认挂 `seq.action.fight` / `seq.action.evade` 等尝试壳 |
| effects | 另写实际结算（例：01578 → `action_type: evade` + 仅 `seq.effect.evade` `automatic`；01551 → `action_type: fight` + `seq.skill_test`/`attack` + ST.7 `seq.effect.deal`） |

静默/改写：能力可直接吃掉基础行动默认效果；卡面描述可不改（已裁决）。

### 1.1 `PlayForm`（打出发起形式 · 对齐 `initiation::PlayForm`）

印刷 **Fast.** 关键词 = **PlayForm**，**不是** AbilityKind、**不是** Cond、**不是** costs 里发明的 action。与引擎发起路径同一枚举。

| 字面 | 含义 | 通道 | 窗 |
|---|---|---|---|
| `play_action`（默认；可省略） | 非 Fast 打出 | Play 行动通道收 **1 action**（∉ costs） | 行动窗 |
| `fast_window` | 无时点 Fast | **不收** 行动 | 玩家窗；*during your turn* 另写 Cond（§4.2） |
| `fast_timing` | 有时点 Fast（*Play when/after…*） | **不收** 行动 | hook 已订 `simultaneous` / `after` + `timing_word` |

| 规则 | |
|---|---|
| kind 仍是 `play` | Fast 不改 AbilityKind |
| Fast 打出 **必须** 写 `fast_window` 或 `fast_timing` | 禁止只写在 markdown 标题 |
| 非 play + `fast_*` | **拒绝**（`PlayFormOnNonPlay`） |
| ArkhamDB 文本 `[fast]`（免费触发） | → `ability_kind: free`；**不是**本字段 |

装载拒绝追加：`play_form` ∈ {`fast_window`,`fast_timing`} 且 `ability_kind ≠ play`。

**切分**：一张卡可有多条 AbilitySpecIr。拆分依据是机械边界（不同发起路径、不同时点窗、独立 Forced/显现体等），**不要求**跟随印刷换行 / 段落排版。

**装载拒绝（硬）**

- JSON 出现未声明字段（`deny_unknown_fields`）
- 枚举字符串不在封闭集
- `ability_id` 空
- `hook.flow_id` 空
- `effect` 含禁糖构造（见 §5）
- `hook.slot = ST_6_RESOLVE_RESULT`（旧错名）

**不进 IR**

| 禁止 | 理由 |
|---|---|
| `trigger: "After you successfully investigate"` | 糖；拆入 hook+condition |
| `from_action: investigate` 当唯一场合 | 调查≠行动 |
| 实例 id / 场面答案 | 运行时 |
| `template: "draw"` 无 `flow_id` | 糖叶；须 `Nest` 已有 seq |
| 事件 limbo / `finalize_limbo_discard` 外壳字段 | **kind 驱动策略**，不是第二套 IR 形（见 §2.1） |

---

## 2. `AbilityKind`（封闭）

**语义**：`AbilityKind` = 该能力单元的 **发起 / 窗口路由**（哪类 Initiation、哪类窗、引擎是否直执）。全体 kind **同级**：都是能力；打出不是「非能力通道」。

### 2.0 字面命名策略（封闭集增长）

| 规则 | 说明 |
|---|---|
| **优先规则用语** | 规则书 / 卡面已有名称 → IR 用短稳定英文蛇形字面：`play` · `reaction` · `forced` · `free` · `action` · `constant` · `revelation` |
| **可铸造** | 规则正文 **未** 给出独立种名、但仍须进封闭 `AbilityKind` 时，允许 **发明** 短稳定英文字面（snake_case；一经列入本表即封闭） |
| **文档义务** | 凡铸造字面，须在本表新增一行：字面 · 含义 · 为何规则无名 · 路由对照；并记入 §12 变更 |
| **禁止** | 同义多名（如再加 `free_triggered`）；运行时长名冒充 IR；自然语言种名 |

本版封闭集 **全部** 已有规则用语，**无** 铸造字面。下表「铸造?」列预留扩表时标注。

| 字面 | 铸造? | 含义 | 路由对照 |
|---|---|---|---|
| `reaction` | 否（规则） | `[reaction]` | 响应窗 / `ResponseAbilityKind::Reaction`。现行已译反应订各自时点的 `when` / `after` / `would`。该钩只把这条反应放进该时点响应窗的收集。反应牌自己不触发。触发只走响应窗 resolve：对收集到的每条反应调用 `seq.initiation`。发起时计入该反应的 `limit`。`forbid_reaction` 挂在这次发起上。发起成功才 `seq.perform`。反应牌不订 `seq.initiation` resolve |
| `forced` | 否（规则） | `Forced –` | 引擎直执 Forced |
| `free` | 否（规则；IR 短名） | `[free]`（ArkhamDB 文本常标 `[fast]`） | 装载映射 `FreeTriggered`（runtime 长名；IR 只认 `free`） |
| `action` | 否（规则） | 激活触发 `[action]`；基本行动默认正文也是本种类 | Activate / 行动窗。基本行动默认正文不订 `seq.perform`，effects 由 `resolve_effects` 结算 |
| **`play`** | 否（规则） | **打出正文**（asset/event；Initiation=`PLAY_CARD`） | 卡面打出描述即本能力；Fast 只改窗/花费，**kind 仍是 `play`** |
| `constant` | 否（规则） | Constant（持续能力） | **同形** AbilitySpecIr。*You get +N [skill]* → effects = `register` FoldStat（`lifetime` 见 §2.2 · `stat:skill_*` · MOD-Q-SKILL）；kind 驱动挂载策略（同 `play`→事件外壳）。**≠** Permanent 额外 slot Grant（01694；无 AbilitySpec）。锚 **01518** / **01533** / **12018** / **12046** |
| `skill` | **是（铸造）** | 技能卡投入后效果（*If this test is successful…* 等） | 规则书未给技能卡 ST.7 效果独立种名；投入进 `LIMBO/COMMITTED` 后挂 `(seq.skill_test, step: apply_results, resolve)`（或检定结束 `after`，如 01553）；≠ `play` |
| `keyword` | 否（规则） | 关键词能力（如 `Uses (N ammo/charges/supplies/secrets)` 等） | 关键词是一类独立能力；`Uses` 挂进场 `(move_card, after, timing_word=after)` 放 token，不写为 `constant` |
| `revelation` | 否（规则） | 显现（Revelation） | 结算体统一订 `(seq.perform, resolve)`，无 `timing_word`；弱点不是另一种显现。显现统一由两处入口调用 `seq.initiation(card, ability_kind: revelation, investigator)` 发起：① 入手与显现统一入口 `seq.enter_hand`（抽牌默认调用、非抽牌入手直接调用；隐秘牌无印刷显现时由 `hidden:secret_revelation` 在 `seq.enter_hand when` 发起）；② 开局卸下设置门后 `seq.effect.revelation` 对手牌中印刷显现发起。`forbid_revelation` 挂在 `seq.initiation` 上；发起成功后牌移入 `limbo` 再进 `seq.perform`，同一次只扣一次 `limit` |
| `instruction` | 否（规则；简中 **指令**） | 印刷指令（Prey、Prey-only、Spawn –） | 来源是指令，不是关键词。可挂成能力，因为改道既有手续。自己不开时点。普通猎物只在平手时被既有手续读取。指定目标 only 挂 lasting 注册，自动接战与移动读取后自行改道。生成指示在 `seq.encounter.spawn when` 挂改道；框架生成读取该改道。无生成指示走默认威胁区 |

### 2.2 Constant 生效区 / lifetime（翻译硬门槛）

**默认**：持续能力只在 **场上** 生效 → Register / 能力挂载 **`lifetime: while_in_play`**（进场 ENTER_PLAY 武装，离场 LEAVE_PLAY 卸）。对照 [06 §3.2.6 能力表](../design/06-registration-buff-model.md)。

| 纸面 | IR lifetime | 武装时 zone |
|---|---|---|
| **默认**（无场外说明）· 资产/敌人/地点/密谋·场景 Constant | `while_in_play` | PLAY |
| 明文 **手牌** 生效（含隐秘牌上的 Constant） | `while_hidden_in_hand` / 手牌 lifetime | HAND |
| 明文 **弃牌堆** / 其它场外区生效 | 对应 zone lifetime（须卡面写明；禁默认） | 该区 |
| 明文 **牌库** 等 | 对应 lifetime（须卡面写明） | 该区 |
| 剧本范围事实（队长等，跨单场） | `while_in_campaign` | 不按场面区武装；单场结束或调查员离场不卸 |
| 本场范围事实（就绪标记种类等） | `while_in_game` | 本场 setup 武装；本场结束卸。进行中可再写入以扩大种类集 |
| 游戏设置期间 | `while_setup` | Setup 1 开始到 Setup 14「游戏开始时」结束。Setup 14 结束后由 `SETUP_LIFT` 卸下。同一条 after 正文先卸下，再开局显现。寿命本身不自动卸 |

| 规则 | |
|---|---|
| **01518** 等「You get +N [skill]」资产 Constant | **肯定在场** → 必须 `while_in_play`；禁止省略 lifetime、禁止写成 `duration`/`this_*` |
| 翻译时 | **先判生效区**再写 Register env；多数卡 = 在场；**仅**卡面特说场外区才换 lifetime |
| 禁止 | 把默认在场 Constant 译成无 lifetime / 真空常驻；用 Permanent slot Grant 顶替 *You get +N*；在 Register env 写 **`buff_type`**（见下） |

**`buff_type` ≠ 卡面 IR**：design/06 `BuffType`（MODIFIER / RESTRICTION / LISTENER）是 **RegistrationStore 载荷判别**，结算面不按它拆原语。卡面只展尽 FoldStat / Restriction 字段（`stat`/`plan_kind`/`op`/`value`/`lifetime`…）；装载映射到 `BuffSpec`。**禁止**把 `buff_type: modifier` 写进 AbilitySpecIr env（与 `shroud_modifier` 同级糖）。

**禁止** IR 字面 `free_triggered`（旧稿）；只认 `free`。

**废止**：旧句「打出（Play）不是 AbilityKind / 不是能力」。仓库 design/06 §4.2 历史措辞以本 FP IR 为准重读：Initiation 种类名仍是 `PLAY_CARD`，但打出正文 **就是** AbilitySpecIr（kind=`play`），与触发正文同为转译单元。

### 2.1 事件 Resolve 外壳 = kind 驱动策略（不是第二 IR 形）

`ability_kind: play` + 正面 cardtype=**event** 时，运行时对 **同一棵** 打出能力套事件 Resolve 外壳：

```text
悬置（limbo） → 解释 effect（Composition / EmptySettle） → finalize_limbo_discard
```

| | |
|---|---|
| **是** | 按 kind（+ cardtype）选的框架策略；内联于 Play Resolve（design/43 §3.2.1） |
| **不是** | 另一套 `EventPlayIr` / JSON 里再嵌 `limbo_shell` / 「打出非能力通道」 |
| **支援 play** | 同 kind；默认效果=入所有者玩家区（可改写）— 仍是策略，不是第二形 |

多路径打出（如 Chuck 09072 Fast vs −2 资源）：**发起前**路径 PI；每条路径仍发起 **同一类** 打出能力（`ability_kind: play`）。选路径 ≠ nest、≠ 把打出降成非能力。见 [fp-translation-sample-event.md](fp-translation-sample-event.md)。

---

## 3. Hook：`(flow_id, step?, slot)` 或原语场合

```text
AbilityHookIr {
  flow_id?:     FlowId     // Catalog 命名流程 id；与 flow_ids / primitive / window 四选一
  flow_ids?:    FlowId[]   // 多信封并列订阅（长度 ≥2，如任意阶段开始：[seq.mythos, seq.investigation, seq.enemy, seq.upkeep]）
  primitive?:   PrimitiveId // 听原语写入，如 move_card（进场 / 离场过滤）
  window?:      WindowId   // 响应窗。本版只认 `response`
  step?:        NamedStep  // 信封内具名步；纸面词，不用步号
  slot:         HookSlot   // 可听位置：simultaneous / resolve / after
  timing_word?: string     // 原时点用语；resolve 不写
}
```

JSON 字段名：命名手续用 `flow_id`（等同旧稿 `sequence_id`）。原语场合用 `primitive`。响应窗用 `window`。`sequence_id` 视为未知字段 → 拒绝（逼迁移）。具名步写 `step`，不把步号铸成 `seq.skill_test.st_*`。`flow_id` / `primitive` / `window` 必须恰有一个。

`WindowId` 闭集：`response`。响应窗在时点上收集订该时点的反应能力。`framework:reaction_trigger` 是该窗自己的 resolve 体，不是与反应牌并行的监听。反应牌的时点钩只进入收集，不自行触发。不另铸命名序列。

无时点的普通打出：效果体挂在装载帧 — 典型 hook=`(seq.perform, resolve)`（与触发能力共用外壳）。有时点的 Fast 打出（*Play after…*）则 `slot=after` 且 `timing_word=after`；kind 仍是 `play`。基本行动默认正文不写 `hook`。`framework:perform` 的 `resolve_effects` 结算这次被发起能力的 effects。多条基本行动若都订 `seq.perform` resolve，会一起开火。

### 3.1 `HookSlot`（封闭）

两类订阅身份共处同一枚举——**都是 L0 订阅身份**，不是 condition。IR 字段名仍是 `slot`。`slot` 只写可听位置；原时点用语写 `timing_word`。机器字面统一小写。

#### A. 信封可听位置（design/15 · 15b）

| `slot` | 可听位置 | 用途 |
|---|---|---|
| `simultaneous` | 同时 | `timing_word` 为 `would` / `when` / `if` / `at` / `the first time` |
| `resolve` | 结算 | 框架/显现/打出/行动效果体砖；不写 `timing_word` |
| `after` | 后 | `timing_word` 为 `after` |

对照表全文见 [15b-timing-word-priority.md](../design/15b-timing-word-priority.md)。同一可听位置内，能力/效果类型整体先于时点用语；类型不同时只比类型。显现优先级与 when 优先级是两维，禁止把 90 与 95 放进同一队列。装载器仍接受旧字面，折算结果相同。

#### B. 检定具名步（纸面词，不用步号）

| `step` | 纸面 | 备注 |
|---|---|---|
| `begin` | Begin | |
| `commit` | Commit | |
| `reveal` | Reveal chaos token | 揭示已是独立序列，钩 `seq.chaos.reveal` |
| `apply_symbols` | Apply chaos symbol effects | |
| `determine_skill` | Determine modified skill | |
| **`determine_success`** | **Determine success/failure** | 成功/失败类 *After* |
| `apply_results` | Apply skill test results | |
| `end` | End | 整段 `seq.skill_test` 的 after ≈ 本步之后 |

**Joe / FAQ 1.7**：成功/失败类 *After*（reaction·Forced·timed Fast）订 **`(seq.skill_test, step: determine_success, after, timing_word=after)`**。不是整段 `(seq.skill_test, after)`（≈检定结束），也不是步号 `ST_6_DETERMINE`。

揭示、放回钩在它们自己的 seq 上：`seq.chaos.reveal` · `seq.chaos.return`。

### 3.2 与 `ResponseSpec` 的差距（诚实对照）

| | IR `AbilityHookIr` | 现状 `response::ResponseSpec` |
|---|---|---|
| flow | `flow_id` | `sequence_id` |
| slot | `HookSlot`（信封 **或** ST 砖） | 仅 `TimingSlot`（WOULD/WHEN/AFTER） |
| condition | 独立 `Cond` | 薄 `required_tags: Vec<String>` |

装载路径（目标）：IR → Mount/Registry 行时，ST 砖 hook 不得压扁成信封 `AFTER`；tags 不得冒充 `test_kind` / `success`（那是 condition）。

---

## 4. `Cond`：可组合条件（L3）

**分层**（对齐世界 + 命名流程帧）：

| 层 | 职责 | 例 |
|---|---|---|
| **Cond / CondTagged** | 组合子 + **关系**原子 | `all` · `any` · `not` · `eq` · `cmp` · `created_eq` |
| **Val** | **读头 / 投影**（不是谓词） | `step` · `ref` · `proj` · `connected_to` · `shortest_distance` · `zone_class` · `char` · `count` · `mul` · `sub` · `each_in` · `memory` |

**禁止**：英文短语级 flat bool（`destination_is_controller_location`、`moved_card_is_enemy`、…）。  
**禁止**：把 cardtype / clues / 进场过滤提升为与 `eq` 并列的 Cond 原子——一律 `Val` 投影 + `eq`/`cmp`。

```text
Cond =
  | Tagged CondTagged
  | Flat CondFlat          # 仅检定糖（见 §4.3）

CondTagged =
  | Always | All [Cond] | Any [Cond] | Not Cond
  | Eq (Val, Val)
  | Includes (Val, Val)      # set ⊇ elem；JSON `{"includes":[set, elem]}`
  | Cmp { left: Val, op, right: Val }
  | CreatedEq { step: prev|self_step, n: u32 }
  | Success bool | TestKind | FailByAtLeast n | SucceedByAtLeast n | PerformingIs EntityRef

Val =
  | Lit (bool|int|string)
  | Ref EntityRef            # controller | source | performing | active_investigator | triggerer
  | Step StepField           # … | subject | subject_kind（MoveFlow 主体类）| fail_by | succeed_by | cause_source | causing_flow | subjects（承伤腿**接收者**）| legs（AmountPlan 已分配腿：subject+种类+点数）| spawn_at（这次生成覆盖落到的地点）| investigator（`seq.draw` 这次抽牌的调查员，或 `seq.enter_hand` 这次入手的调查员，或 `seq.mulligan` 的调度调查员，或 `seq.effect.revelation` 的这次具体调查员，或 `seq.initiation` / `seq.perform` 这次结算的调查员）| amount（`seq.draw` 的这次张数，或 `seq.mulligan` 的起手张数）| initiation_kind（`seq.initiation` 的发起种类：play / activate / free / reaction）| …
  | Causing { land: { flow_id }, step: StepField }  # 逆向 nest 最近匹配 land；读该帧字段
  | Proj { of: Val, field }  # field 见 §4.0.1。card_type = **印刷** CardType（asset/event/…）；≠ subject_kind
  | LocationOf Val
  | ControllerOf Val         # 卡的控制器；you defeat 用
  | ZoneOf Val               # 卡所在具体区名：hand | discard | play | play_area | set_aside | transit | opening_weakness | mulligan_aside | committed | …
  | ZoneClass Val            # 区划类别：lit in_play | out_of_play。参数是区，不是卡。in_play / out_of_play 不是区名
  | TopCard Val              # 牌库或区域顶牌。JSON `{ "top_card": Val }`
  | Char { of: Val, name }   # clues | remaining_sanity | …
  | Count { set }            # investigators_in_game | campaign_investigator_cards | scenario_special_types | investigator_deck | investigator_discard | encounter_deck | encounter_discard | set_aside | transit | opening_weakness | mulligan_aside | cards_in_hand_of | collected_reactions | matching{entity, at}；计数某调查员牌库 / 弃牌堆里的牌写 `card in region in investigator_deck host …` / `card in region in investigator_discard host …`；外层键已是 enemy/investigator 时 each_in 直接挂 at，不写 entity
  | AnyOf [SetSpec]          # 并集查询。文本写 `union(...)`；JSON 仍用 `any_of`
  | EachIn SetSpec           # 集合读头；外层键已是 enemy/investigator 时可直接挂 at
  | CollectedReactions       # 本响应窗收集到的反应所在的牌。集合元素是牌。JSON `{ "collected_reactions": null }`
  | ThreatAreaOf Val
  | Add [Val, Val]           # 左 + 右
  | Mul [Val, Val]
  | Sub [Val, Val]           # 左 − 右；猎手/巡逻一步距离 = 当前最短距 − 1
  | ConnectingTo Val         # 一跳：从该地点到另一地点的地点集合
  | ConnectedTo Val          # 与该地点存在有限路径的地点集合；Val 为地点集合时取并
  | ShortestDistance { from: Val, to: Val }  # 两地点最短路长度（连接数）；`to` 为地点集合时按成员分别求值，供一步等值使用
  | Memory { key }
  | PreyDesignatedTarget Val  # 读取指定目标 only 挂上的指定调查员。普通猎物不走本读头
```

地点图算子语义、猎手一步过滤与未裁决项见 [fp-location-graph-operators.md](fp-location-graph-operators.md)。一跳地点写查询 `location distance_to(L) == 1`。`connected_to` 求值为地点集合，供 `CandidateFilter.in` 使用。`shortest_distance` 是整数读头，比较走 `eq` / `cmp`。所在地点写 `location at E`。控制者写 `investigator controls E`。威胁区写 `region in threat_area host E`。

### 4.0 区名、区划类别、`move_card` 场所

具体区名例如 `hand`、`investigator_discard`、`encounter_discard`、`play`、`play_area`、`set_aside`、`committed`、`transit`、`opening_weakness`、`mulligan_aside`、`limbo`、`victory_display`、`removed_from_game`、`threat_area`。玩家弃牌堆写 `investigator_discard`。遭遇弃牌堆写 `encounter_discard`。禁止只写 `discard`。区域实体用已有集合查询指出，不另增区域 Val。共用区域用集合名 `encounter_deck` / `encounter_discard`。席位区域写 `region in … host …`，查出区域对象。取该区牌写 `card in (region in … host …)`。牌在不在某区写 `card in 区名`。`owned_by` 只用于所有权。`host` 指出区域宿主。`move_card` 的 `to` 仍写区名。卡牌过滤写 `play`；框架正文写 `play_area`。二者都是场上区，本版不合并写法。

结算区：

| 区名 | 含义 |
|---|---|
| `limbo` | 结算区。能力结算期间牌所在的区。亦称悬置。显现发起成功后，牌先进入本区，再走 `seq.perform`。结算后仍停在本区的牌，由框架后续处理 |
| `investigator_discard` | 该席位的弃牌堆。弃牌 `destination` 写 `region in investigator_discard host …`。不写 `discard` |
| `encounter_discard` | 遭遇弃牌堆。弃牌 `destination` 写本区名 |

过渡区与起手子区：

| 区名 | 含义 |
|---|---|
| `transit` | 席位过渡区（`E.transit` / `region in transit host E`），严格仅用于抽取与弱点入手。`resolve_drawn` 将牌移入 `step.investigator.transit` 后，`move_card after` 自动触发 `framework:transit_revelation`（通过 `step.destination.host` 读所属调查员）执行翻面与 `has_revelation \|\| hidden` 显现发起；显现取消或结束后若牌仍留过渡区，按牌型默认收束（敌人生成 / 诡计弃置 / 其余玩家牌调 `seq.enter_hand`） |
| `opening_weakness` | 过渡区的弱点子区。起手与调度（`seq.mulligan`）期间，`draw_card` 抽入过渡区的弱点直接移入本子区，不调用 `seq.enter_hand`，因此不揭示、不显现、不生成、不入手 |
| `mulligan_aside` | 调度选出牌的旁置区。与 `opening_weakness` 分开。结束时与 `opening_weakness` 一次洗回该调查员牌库 |

`in_play` / `out_of_play` 是区划**类别**，不是区名。禁止用区名比较判场上 / 场外，禁止把它们写成 `move_card` 的 `to`，禁止写入 `active_zone`。

`zone_class(zone)` 读出该区所属类别：

| 类别 | 区 |
|---|---|
| `in_play` | `play` · `play_area` · 威胁区（`region in threat_area host …`） |
| `out_of_play` | `hand` · `investigator_deck` · `investigator_discard` · `encounter_deck` · `encounter_discard` · `set_aside` · `victory_display` · `removed_from_game` · `committed` · `transit` · `opening_weakness` · `mulligan_aside` · `limbo` · `agenda_deck` · `act_deck` · `scenario_reference` · `chaos_bag` |

`move_card` 帧：`step.origin` / `step.destination` 是**区**。具体区比较直接写 `step.destination == hand`。进场 / 离场比较类别：`zone_class(step.origin)` / `zone_class(step.destination)`。

`seq.effect.move` 帧：`step.origin` / `step.destination` 是**地点**。比较写 `step.origin == (location at source)`，不走区名 / `zone_class`。

同一字段名按帧区分类型：区划转移的场所是区；狭义移动的场所是地点。

### 4.0.1 `Proj` 字段与已登记改道

`proj(of, field)` 读印刷字段，或读该实体上已挂上的 Registration 投影。`field` 随本表增长。本表先钉这次改稿用到、以及译文已广泛使用的字段。

| `field` | 读什么 | 真值 |
|---|---|---|
| `card_type` | 印刷卡牌类型 | `asset` / `event` / `skill` / `enemy` / `treachery` / `location` … |
| `card_code` | 印刷卡号 | 字符串 |
| `traits` | 印刷特性 | 特性集合 |
| `is_weakness` | 印刷弱点 | bool |
| `hidden` | 印刷隐秘 | bool |
| `host` | 席位区域宿主调查员 | 调查员（如 `step.destination.host`） |
| `skip_public_reveal` | bearer 上是否挂着改道 `skip_public_reveal` | 挂着为 `true`；未挂为 `false` |
| `has_revelation` | 印刷显现 | bool |
| `has_objective` | 印刷目标句 | bool |
| `revealed` | 地点是否已揭示 | bool |
| `exhausted` | 是否已横置 | bool |
| `has_prey_instruction` | 印刷猎物指示 | bool |
| `prey_designated_only` | 印刷指定目标 only | bool |
| `prey_only_mounted` | 已挂指定目标 only | bool |
| `spawn_unengaged` | bearer 上是否挂着改道 `spawn_unengaged` | 挂着为 `true`；未挂为 `false` |
| `spawn_override` | bearer 上是否挂着改道 `spawn_override` | 挂着为 `true`；未挂为 `false` |
| `spawn_divert` | bearer 上印刷生成指示挂上的改道名 | `spawn_at` / `spawn_engaged_with_prey`；未挂则为空 |
| `spawn_legal` | 与 `spawn_at` 或 `spawn_override` 同挂的合法地点集 | 地点集合 |
| `spawn_prey` | 与 `spawn_engaged_with_prey` 同挂的猎物调查员集 | 调查员集合 |

`spawn_unengaged` / `spawn_override` 既是改道名，也是投影字段：投影读该改道是否挂着。  
`spawn_at` / `spawn_engaged_with_prey` 是改道名。框架读印刷指示改道时，用 `proj(subject, spawn_divert)` 与这两个改道名比较。

### 4.1 关系原子（并列的只有关系）

| 变体 | JSON 形 | 读什么 |
|---|---|---|
| `eq` | `{ "eq": [Val, Val] }` | 两读头相等 |
| `includes` | `{ "includes": [set, elem] }` | elem ∈ set（承伤多腿：`source ∈ step.subjects`） |
| `cmp` | `{ "cmp": { "left", "op", "right" } }` | `op` ∈ `eq\|le\|ge\|lt\|gt` |
| `created_eq` | `{ "created_eq": { "step": "prev"\|"self_step", "n" } }` | 效应帧 CREATED 计数 |
| `success` / `test_kind` / `fail_by_at_least` / `performing_is` | 单键标签 | 检定事实（亦可 Flat 糖） |

`All` / `Any` 空数组：`All []` = true；`Any []` = false。

### 4.2 短语 → 组合对照（已迁 fixture）

| 旧短语 flat（已删） | 组合 |
|---|---|
| *investigator/enemy/… moved*（`seq.effect.move`） | `Eq(Step(subject_kind), Lit(investigator\|enemy\|attachment\|marker))` — 对齐 MoveFlow `SUBJECT_*`；**禁止** `proj(subject, card_type)` |
| `moved_card_is_enemy`（**卡**区划转移 / 印刷身份，如 `move_card`） | `Eq(Proj(Step(subject), card_type), Lit(enemy))` — 此处 `card_type` = 印刷类型 |
| `destination_is_controller_location` | `Eq(Step(destination), LocationOf(Ref(controller)))` |
| `destination_is_source_location` | `Eq(Step(destination), LocationOf(Ref(source)))` |
| `at_source_location` | `Eq(Step(location), LocationOf(Ref(source)))` |
| `subject_is_source` | `Eq(Step(subject), Ref(source))` |
| *you defeat*（01522 等） | `Eq(ControllerOf(Step(cause_source)), Ref(controller))` |
| *enemy attack deals damage to this card*（01521） | Cond：`All[ Includes(Step(subjects), Ref(source)), Eq(Step(causing_flow), Lit(seq.enemy.attack)), Cmp(Step(damage), Gt, Lit(0)) ]` — hook 在 `seq.effect.deal` WHEN。效果 *attacking enemy* → `kind: damage` + `target: { causing: { land: { flow_id: seq.enemy.attack }, step: subject } }`（最近祖先攻击信封；承受键只用 `target`） |
| *Play only during your turn* | `Eq(Ref(controller), Ref(active_investigator))` — **禁止** `always`；与 `play_form: fast_window` 并存 |
| `attack_target_is_controller` | `Eq(Step(target), Ref(controller))` |
| `attack_kind_is_phase` | `Eq(Step(attack_kind), Lit(phase))` |
| `enter_play` | `All[ Eq(ZoneClass(origin), out_of_play), Eq(ZoneClass(destination), in_play) ]`（可另加 subject=source）。`origin` / `destination` 是 `move_card` 帧上的区 |
| `leave_play` | `All[ Eq(ZoneClass(origin), in_play), Eq(ZoneClass(destination), out_of_play) ]` |
| `investigators_in_game_1_or_2` | `Any[ Cmp(Count(investigators),eq,1), Cmp(...,eq,2) ]` |
| `remaining_sanity_at_most: n` | `Cmp(Char{controller, remaining_sanity}, le, Lit(n))` |
| `investigator_has_no_clues` | `Cmp(Char{controller, clues}, eq, 0)` |
| `previous_step_not_created` | `CreatedEq { prev, 0 }` |
| `memory_eq` | `Eq(Memory{key}, Lit(value))` |

锚例 **12036 / zone 卡身份**（印刷 `card_type`，非 MoveFlow kind）：

```json
"condition": {
  "all": [
    {
      "eq": [
        { "proj": { "of": { "step": "subject" }, "field": "card_type" } },
        { "lit": "enemy" }
      ]
    },
    {
      "eq": [
        { "step": "destination" },
        { "location_of": { "ref": "controller" } }
      ]
    }
  ]
}
```

锚例 **01113 / `seq.effect.move` 主体类**（`subject_kind`；`step.subject` 仍是移动实体）：

```json
"condition": {
  "all": [
    {
      "eq": [
        { "step": "subject_kind" },
        { "lit": "investigator" }
      ]
    },
    {
      "eq": [
        { "step": "destination" },
        { "location_of": { "ref": "source" } }
      ]
    }
  ]
}
```

### 4.3 `CondFlat`（仅检定糖）

扁平多键 **只允许**检定字段；normalize → `All` of tagged：

| 字段 | 含义 |
|---|---|
| `success` | 当前检定成败 |
| `test_kind` | 检定种类（见 §4.4） |
| `fail_by_at_least` | `fail_by >= n`（**n≥1**；阈值下限，非 fail_by 值域字段） |
| `succeed_by_at_least` | `succeed_by >= n`（**n≥1**） |
| `performing_is` | 执行者参照 |

新区划 / 攻击 / 神智 / memory **不得**再进 Flat。

**转译偏好（硬规则对齐）**：CondFlat 与 `SucceedByAtLeast`/`FailByAtLeast` **保留**（schema + normalize 不删）。新译 / 修订样例 **优先**显式 `cmp` 与 `all`：

```json
{
  "cmp": {
    "left": {
      "step": "succeed_by"
    },
    "op": "ge",
    "right": {
      "lit": 2
    }
  }
}
```

**少用**多键 Flat 与 `{ "succeed_by_at_least": n }` 标签糖。用糖缩短 IR 文本 **延后**到测试验证之后。

### 4.4 `TestKind`（封闭）

| 字面 | 含义 | 典型衍生入口（非 hook） |
|---|---|---|
| `investigation` | 调查检定 | Investigate 行动等 |
| `attack` | 攻击检定 | Fight 行动等 |
| `evasion_attempt` | 躲避尝试 | Evade 行动等 |

**禁止**把行动 flow（`seq.action.investigate`）当作本场合的唯一 hook。卡面「successfully investigate」= `success ∧ test_kind=investigation`。

### 4.5 运行时缺口（schema 已要求，世界尚未齐）

| IR 需要 | `arkham_rules` 现状 |
|---|---|
| `test_kind` | `SkillTest` **无**该字段；须在 begin 检定时写入（行动/效果入口打标） |
| `success` | ✅ `SkillTest.success: Option<bool>`（ST.6 后 `Some`） |
| `fail_by` | ✅ `SkillTest.fail_by`；**有意义时 ≥ 0**（成功=0；无 IR 下限字段）。自动失败将技能视为 0 → 差值仍有意义。**只改成败** → fail_by **无意义** |
| `succeed_by` | schema `StepField::SucceedBy`；有意义时 ≥ 0（与 fail_by 对偶）；只改成败时同理可无意义；世界字段对齐后置 |
| `Val` 求值 | 评估器后置；装载期只校验结构 / 空 memory key |
| 纸面「you defeat」 | `Eq(controller_of(step:cause_source), ref:controller)`。伤变/血变归因见设计文；**基本 Fight 无卡** → `cause_source=inv id`，`controller_of(inv)→inv`（禁虚拟卡）。帧上 `cause_source` 须经 **多跳 provenance** `resolve_cause_source(seed)`（禁一层 lookup）。见 [fp-you-defeat-cond-design.md](../internal/fp-you-defeat-cond-design.md) §0.1 / §5 |
| `causing_flow` | schema `StepField::CausingFlow`；**多跳** nest / `provenance_flow_id` 上溯，跳过纯效果叶，落在场合信封（如 `seq.enemy.attack`）。01521 Guard Dog：承伤 hook + `eq(causing_flow, seq.enemy.attack)`；**禁止**用 `proj(cause_source, card_type)=enemy` 顶替「敌人攻击」场合 |
| `phase` / `boundary` | schema `StepField::Phase` / `Boundary`；阶段开始 / 结束订对应信封（`seq.mythos` 等）；一轮结束订 `seq.upkeep` 的结束时点，避免跳过阶段丢失一轮时点 |
| `token_modifier` | schema `StepField::TokenModifier`；ST.3 揭示混沌标记的数值修正值（01556 稳操胜券：`cmp(step.token_modifier, lt, 0)`） |
| `causing`（Val） | `{ "causing": { "land": { "flow_id" }, "step" } }`：从当前叶**逆向 nest**，**最近**匹配 `land.flow_id` 的场合信封（跳过纯效果/分配叶）上读 `step`。与 `cause_source` 实体链正交。01521 = land `seq.enemy.attack` + `subject`。见 [fp-causing-chain-design.md](../internal/fp-causing-chain-design.md) |
| `subjects`（承伤） | schema `StepField::Subjects`：当前伤/恐帧 **腿接收者集合**（可多；单目标则单元素）。**≠** `target`（deal 寻址方，常为调查员）。**≠** `subject`（单实体）。**≠** `legs`（带点数的已分配腿）。01521：`includes(subjects, source)` |
| `damage` / `horror`（本帧点数） | schema `StepField::Damage` / `Horror`：当前 `seq.effect.deal` 帧的伤害/恐惧**点数**。*受到伤害* → `cmp(step.damage, gt, 0)`；*受到恐惧* → `cmp(step.horror, gt, 0)`。伤+恐同帧时两者都可 > 0。**≠** `Char(horror)`（调查员已承恐惧） |
| `legs`（AmountPlan） | schema `StepField::Legs`：当前承伤帧 **已 Assign 腿**，每腿 `(subject, damage\|horror, amount)`。取消/改 ≤N **点**读此；**禁**用 `subjects` 冒充点数 |
| `subject_kind`（狭义移动） | schema `StepField::SubjectKind`：`seq.effect.move` 上 MoveFlow 主体类 `investigator\|enemy\|attachment\|marker`。**≠** 印刷 `proj(..., card_type)`。`step.subject` = 移动**实体**（GD 结果同字段；`entity_id` 同义）。席位 `data.seats` **不是**移动主体（仅经调查员卡 id 同键关联） |
| `origin` / `destination`（`move_card`） | 区划转移的来源区 / 目的区。类型是区名，不是卡，也不是地点。具体区：`eq(step.destination, hand)`。类别：`eq(zone_class(step.origin), out_of_play)` |
| `source`（`seq.draw`） | 这次抽牌的来源。调用传入区域查询。帧上 `step.source` 是落到的区名。比较写 `eq(step.source, lit investigator_deck)` 或 `eq(step.source, lit encounter_deck)` |
| `origin` / `destination`（`seq.effect.move`） | 狭义移动的来源地点 / 目的地点。类型是地点。比较写 `eq(step.origin, location_of(source))` |
| `initiation_kind` | `seq.initiation` 帧字段。发起种类：`play` / `activate` / `free` / `reaction`。基本行动用行动类型，不走反应入口 |
| `limit_remaining` | 发起帧与 perform 帧字段。这次能力的剩余次数。`unlimited` 为 `-1` |
| `ability_kind` | 发起 / perform 调用参数，也是帧字段。这次要结算的能力种类 |
| `card` | 发起 / perform 调用参数，也是帧字段。这次能力所在的牌 |
| `investigator`（发起 / 结算） | 发起 / perform 调用参数，也是帧字段。这次结算的调查员。入手显现与直接结算显现调用发起时带上这次的 `investigator`。结算区后续生成与弃置跟本字段 |
| `gate_mounted` | 读头。这次发起上是否已挂 gate。JSON `{ "gate_mounted": null }` |
| `limit` | AbilitySpec 字段。发起时按 §6.1 计入。显现的这次结算本身也是计入点。同一次只扣一次。发起被 gate 拦住时不计 |
| `action_type` | 发起 / perform 帧字段。这次行动类型。基本行动由发起带入 perform |
| `collected_reactions` | 集合。本响应窗为当前时点收集到的反应。元素是该反应所在的牌。收集条件：能力种类是 `reaction`，挂钩对上该时点，且该能力 `when` 成立。收集不触发。只许写在 `framework:reaction_trigger` |

评估器不在本 schema 文档范围；无 `test_kind` 时 condition 不得用 tag 糖绕过。

---

## 5. `EffIr`：效果组合封闭构造（对齐 M2 `eff::Eff`）

卡面正文 = 待解释树；**只能**在已压栈 `seq.*` 的 RESOLVE 里跑（禁真空）。

> **硬规则清单（权威自检）**：[fp-translation-hard-rules.md](fp-translation-hard-rules.md) — Then/And 一等；卡面叶写 `flow`；检定也是 `flow` `seq.skill_test`；禁止用 Seq 顶替连接词。

```text
EffectBody = [EffIr; ≥1]           // 能力体：一律 flows 数组；单 flow = 长度 1
SeqGroup   = EffIr | { group: [EffIr; ≥1] }
  // And/Then 侧：单步 = 裸 Eff（通常 flow）；多步才用 {group:[…]} 边界

EffIr =
  | Empty
  | Pass
  | Primitive { move_card | shuffle | transfer_marker | set_face | set_exhausted | swap_places | register | unregister | chronicle_log | chronicle_remember }
  | PayCosts                                    // 只许出现在 seq.perform resolve。结算这次能力的 costs
  | ResolveEffects                              // 只许出现在 seq.perform resolve。结算这次能力的 effects
  | ConsumeLimit                                // 发起成功扣次。显现同一次只扣一次。JSON `{ "consume_limit": null }`
  | Flow { flow_id: FlowId, env: EnvMap,
          inserts?: [ { at: InsertAt, body: EffectBody } ] }
  // InsertAt = after_st_1_frame | after_st_6_after_window | in_st_7_batch | before_st_8
  // `inserts` **仅** `flow_id: seq.skill_test`。检定参数（`skill` 等）只在 `env`，与其它 flow 同级，不另开 `skill_test` 构造。
  // 框架砖（投入、揭示、ST.6 锁定与 AFTER 窗、ST.8）留在 seq.skill_test。
  // 其它能力仍订 (flow_id, slot)。卡面不写 nest / inline。
  | Seq [EffIr]                               // 结构序；**不是**纸面 And/Then
  | Then { before: SeqGroup, then: SeqGroup } // Grimoire **Then**
  | And { left: SeqGroup, right: SeqGroup }   // Grimoire **And**
  | If { pred: Cond, then: EffIr, else: EffIr }
  | Repeat { times: Val, body: EffectBody }   // *for each point you fail by*
  | Repeat { over: Val, bind_key, order?: "player_order", body: EffectBody }  // 按集合逐项。`order: player_order` 时按玩家顺序。`bind_key` 在循环体内可读，装载为 memory。body ≥1
  | Repeat { until: Cond, body: EffectBody }  // 每次先执行 body，再检查 until。until 为真则停。body ≥1。起手/调度：until 为手牌张数达到要求，或这次抽牌后牌库与弃牌堆仍双空。双空不得在调用 seq.draw 前成立而跳过抽牌
  | Query { bind_key, val: Val }
  // 求值 `val`（Val 读头，含集合），写入 `memory[bind_key]`。不是候选，不 Ask，不确认。
  // 中间集合查询用本节点。`Select` 只用于最终要确认的目标选取 / 选项枚举 / 点数分摊。
  | Select {
      bind_key,
      mode?: "pick" | "assign",           // 默认 "pick"（可省）；"assign" 产出 AmountPlan
      quantity?: QuantityIr,              // 默认 { exact: { lit: 1 } }（可省）；assign 必填
      optional?: bool,                    // 默认 false（可省）；允许空选/放弃（不触发零候选失败且永不自动确认非空）
      from?: SetExpr,                     // 任意布尔集合代数表达式（与 options 二选一）
      options?: [String]                  // 选项枚举（assign 禁 options）
    }
  // 取代旧节点 `Candidates`：直接承载选取基数、可选性与分摊上限/总额；`from` 与 `Query`/`Count`/`Repeat` 共享统一递归 `SetExpr`。
  // QuantityIr = { exact: Val } | { min: Val, max?: Val }（range 缺 max 表示无上限 `*`；assign 必须带 max）。
  // SetExpr = { each_in: CandidateFilter } | NamedSet | { memory }
  //         | { set_union: [SetExpr; ≥2] }
  //         | { set_intersect: [SetExpr; ≥2] }
  //         | { set_diff: { from: SetExpr, exclude: Val | SetExpr } }
  //         | { filter_where: { over: SetExpr, bind: String, pred: Cond } }
  //         | { extrema: { over: SetExpr, bind: String, order: "max" | "min", by: Val } }
  // 谓词内词法变量用 `{ "var": bind }`，不污染能力级 `memory`。
  | Ask { ask_id, kind, bind_key, max_total?: i32, cont: EffIr }
  // 仅旧手写 JSON 兼容保留；文本编译装载形禁写 `Ask`，由 `Select` 驱动运行时确认。
  // 发起方结算 **only** on `flow` `seq.skill_test` 的 `inserts` (**ban** 其它 flow 的 inserts / nested `"st7"` / `env.st7_plan`)
  // Success / fail are **conditions** inside `in_st_7_batch`, not insert names.
CandidatesIr = Filter(CandidateFilter) | AnyOf [CandidateFilter] | Options [String]
// **禁**卡面私货 `candidates.assigned`。多目标 / `assign_amount` 与其它卡同形：结构化 filter。
CandidateFilter = {
  entity,                              // enemy|investigator|location|card|region|amount_leg
  at?: Val,                            // 候选是调查员/敌人/牌时：所在地点 ∈ 该地点或地点集合。候选是地点时：查出 at 所指实体的所在地点；at 若已是地点或地点集合，则候选 ∈ 该集合
  in?: Val,                            // 候选 ∈ 求值集合（含 connected_to）。候选是区域、in 是牌时：查出该牌所在区域
  zones?, exhausted?, engaged?, engaged_with?: Val, attached_to?: Val,
  traits?, keywords?, keyword_exclude?, card_types?, card_code?,
  owned_by?: Val,                      // 所有权（候选是牌）
  owns?: Val,                          // 所有权反查（候选是调查员：拥有该牌的调查员）
  controlled_by?: Val,                 // 动态控制。候选是牌
  controls?: Val,                      // 候选是调查员时：该调查员控制这张牌；这张若是调查员则读出其自己
  host?: Val,                          // 区域宿主。席位区域写 region … host 调查员
  has_revelation?: bool,               // 印刷显现
  other_than?: Val,
  revealed?: bool,
  no_enemies?: bool,
  no_investigators?: bool,             // 空地点：该地点上没有调查员
  max_remaining_sanity?: int,
  matching_skill?: Val,
  nearest_by_path_from?: Val,          // 在本 filter 其余字段收窄后的集合内，按路径距离取最近集
  farthest_by_path_from?: Val,         // 在本 filter 其余字段收窄后的集合内，取到参照集合最近成员最短路最大的候选
  printed_prey?: { of: Val },          // 按该敌人印刷猎物标准收窄调查员
  shortest_distance_eq?: { to: Val, equals: Val },
  // 候选地点 → `to` 的 shortest_distance 等于 `equals`。
  // 候选是地点时 `from` = 该地点；否则 `from` = location_of(候选)。
  // `to` 为地点集合时：候选对集合中至少一处满足等值即保留（朝这些地点的一步之并）。
  prey_only_legal?: { of: Val },
  prey_redirect?: { of: Val, among: "nearest_by_path" },
  designated_patrol_target?: { of: Val }
}
// **禁**省略号扩字段。未列键装载拒绝。
// `amount_leg` = AmountPlan 已分配腿（subject + 种类 + **点数**），**不是**世界实体。
// `in`：候选 ∈ 求值集合。点数宇宙用 `{ "step": "legs" }`；**禁** `amount_leg` + `in: step.subjects`。
// 猎手：相关地点、最近集、等距调查员、猎物收窄、目标地点都是 `Query`（`matching` / `each_in` / `location_of` / `nearest_by_path_from` / `prey_redirect`）。只有最终一步地点写 `Candidates`。既有确认只作用于该一步集。见 [fp-keyword-translation.md](fp-keyword-translation.md) `hunter:move`。
// 巡逻一步：`at: connecting_to(当前地点)` ∧ `in: connected_to(已选目标)` ∧ `shortest_distance_eq` 当前最短距 − 1。
// **禁** `unique`。恰一成员走既有确认：自动确认并绑定 `memory`，再读该指称。Ask 只因可能多目标。
// **禁** `blocked_move`：卡面阻挡是否改图 / 是否只挡迈步，见地点图开放项。
// 01684 = hook `seq.effect.deal` **WOULD** + `Select(mode: assign, quantity: 0..5, optional: true)` filter `amount_leg`/`in: step.legs`/`controlled_by: controller`；份额由 AmountPlan Assign 确认。翻译写 **`seq.interrupt.cancel`**（`target_kind: "damage_horror"`）；handler 按份额减少已分配点数，翻译层不写 reduce / inner。env：`target_kind`、`amount_plan`、`bind_cancelled`。**禁** flow env `max_total`。腿读当前帧；**禁** `legs: {step: legs}`。
// traits 极性：["Arkham"] | { all } | { any } | { none:["Elite"] }
// *non-[[Elite]]* → traits:{ none:["Elite"] }；**禁** bool `elite`；**禁**平行 `trait_exclude` / `traits_any`
```

| 构造 | 对照 `eff::Eff` | 说明 |
|---|---|---|
| `Empty` | `Empty` | 框架完备空结算（CREATED 语义另议） |
| `Pass` | `Pass` | 无 CREATED |
| `Primitive` | 原语写入 | `{ "register": { … } }` · `{ "unregister": { … } }` · `{ "transfer_marker": { "kind", "amount", "from", "to" } }` · `{ "move_card": { "card", "to" } }` 等。改道载荷见 §5.1.1。gate 载荷见 §5.1.2。不铸 `seq.effect.register` / `seq.zone.move` |
| `PayCosts` | 结算这次能力的 costs | `{ "pay_costs": null }`。只许 `framework:perform`。空 costs 仍结算该空 Pay 体 |
| `ResolveEffects` | 结算这次能力的 effects | `{ "resolve_effects": null }`。只许 `framework:perform`。结算这次能力已装载的 effects 体 |
| `ConsumeLimit` | 计入这次 `limit` | `{ "consume_limit": null }`。剩余大于 `0` 时减 1；为 `-1` 时剩余仍为 `-1`。只许 `framework:initiation`。显现同一次只在发起时扣一次 |
| `Flow` | Catalog / 铸造 `seq.*` 引用 | `{ "flow": { "flow_id", "env" } }`；**单能力体无内禀 nest**；**禁** ST.7 槽。检定写 `{ "flow": { "flow_id": "seq.skill_test", "env", "inserts"? } }`；`skill` 只在 `env`；`inserts` 仅此 flow |
| `Repeat` | 按次重复，按集合逐项，或重复到条件成立 | `{ "repeat": { "times": { "step": "fail_by" }, "body": […] } }`；逐点 Ask 挂 `in_st_7_batch` 失败支。按集合：`{ "repeat": { "over": …, "bind_key", "order"?: "player_order", "body": […] } }`。`player_order` 是玩家顺序。`bind_key` 在循环体内可读。重复到条件：`{ "repeat": { "until": Cond, "body": […] } }`。每次先执行 body，再检查 until。body ≥1 |
| `Seq` | 右结合结构序 | **禁止**顶替纸面 **And** / **Then** |
| `EffectBody` | 能力体根 | **一律数组** `[flow, …]`；单 flow = `[{flow}]`；**禁止**裸 flow / `{group}` |
| `SeqGroup` | Then/And 侧 | 单步裸 Eff；**仅**多步需要边界时用 `{ "group": […] }` |
| `Then` | 前后侧 + CREATED 门闩 | 例：`{ "then": { "before": {flow}, "then": {flow} } }`；**≠** `If.then` |
| `And` | 两侧 + After 整组优先 | 例：`{ "and": { "left": {flow}, "right": {flow} } }` |
| `If` | `If { pred, then, else }` | pred 用 `Cond`；求值只读世界 |
| `Query` | 集合 / 读头查询 | `{ "query": { "bind_key", "val" } }`。求值 Val 并绑定 `memory`；**不是**候选；不 Ask |
| `Select` | 目标选取 / 分摊 | `{ "select": { "bind_key", "mode"?, "quantity"?, "optional"?, "from": SetExpr \| "options": [String] } }`。取代旧 `Candidates`，直接承载选取基数、可选性与分摊总额/上限，`from` 支持完整布尔集合代数（`set_union` / `set_intersect` / `set_diff` / `filter_where` / `extrema`） |
| `Ask` | `Ask { … }` | 确认：`kind` + bind/cont；**无** `candidates`。**无**短语 `candidates_spec`；**无** `default_spec`。`assign_amount` 上限用 **`max_total`**。只因可能多目标才真正询问 |

### 5.0 §Then / §And（Grimoire 连接词 · 一等）

对齐 [硬规则 §1](fp-translation-hard-rules.md)。

**EffectBody（能力体 = flows 数组）**

单 flow 也是数组：

```json
[
  {
    "flow": {
      "flow_id": "seq.draw",
      "env": {
        "amount": 1
      }
    }
  }
]
```

多步：

```json
[ { "flow": { … } }, { "flow": { … } } ]
```

**禁止**裸 `{ "flow": … }` 对象；**禁止** `{ "group": [flow] }`。ST.7 companion 同形。

**SeqGroup（And/Then 侧）**

- 单步：直接写 Eff（通常一个 `flow`）
- 多步才需要边界：`{ "group": [ /* steps */ ] }`

**Then**

1. `before` / `then` 均为 **SeqGroup**（单步 = 裸 flow，不是 `{group:[flow]}`）。
2. **前面的侧无法被 After 嵌套**：before 闭合；其 After 不得嵌进/打断 before；后侧相对那些 After 优先。
3. 仅 `before` **成功结算**（CREATED≥1）才跑 `then`；成功则 `then` 必须 settle。

多段 Then 右结合嵌套；**禁止**数组 / `Seq` / `If created_eq` 冒充 Then。

**And**（Effects：「Gain 3 resources and draw 3 cards」）

1. `left` / `right` 均为 **SeqGroup**（单步裸 flow）。
2. 各侧尽量结算（无侧间 CREATED 门闩）。
3. 两侧都跑完再 flush After；纸面 **and** → `And`；**禁止**裸 `Seq`。

其它带规则效力的连接/替换（摘要）：`Instead` → Replace / 运行时 nest `seq.replace.instead`；`may`/choose → Ask（PI）。不是 Seq。

### 5.0.1 Nest 不是 AbilitySpec 字段（§4.0.5）

**卡面 `effect` 树不写 `nest` / `inline`。** 单条能力本身没有 nest；nest 是相对**父帧 / 时点**的运行时关系。

- 卡面叶一律写 **`flow`**（`flow_id` + `env`）。检定是 `flow_id: seq.skill_test`，可另加 `inserts`；**禁止**与 `flow` 平级的 `skill_test` 构造，**禁止**把 `skill` 与 `flow` 或其它逻辑字段平级。
- 框架手续留在 `seq.skill_test`。卡面只写自己正文占用的拼装点：`inserts: [{ "at", "body" }]`。`at` 闭集：
  - `after_st_1_frame`：ST.1 帧已存在，ST.2 投入之前。开检定后就要生效的 `THIS_SKILL_TEST` Fold（技能值 / shroud）挂这里；**禁止**先验 Seq sibling（dangling `this`）。依赖 ST.6 差值、且须在 ST.7 deal 前生效的 Fold（01688 *succeed by 1+*）留在 `in_st_7_batch`。
  - `after_st_6_after_window`：ST.6 已锁定 `success` / `succeed_by` / `fail_by`，且 ST.6 AFTER 响应窗已关闭，ST.7 之前。只读这些差值的发起方句子挂这里（锚 01687 *If you do not succeed by at least 2*）。
  - `in_st_7_batch`：ST.7 内联批次。成败是体内 `if` + `{ "success": true/false }`。
  - `before_st_8`：ST.7 与反击/警戒之后、ST.8 之前。只收纸面 *after this test / attack resolves*。
- 同一 `at` 不得重复。旧键 `begin` / `determine` / `apply` / `after` 装载拒绝。
- **隐式目标（21 §3.2）**：`test_kind` 为 `attack` / `investigation` / `evasion_attempt` 时，须外层 `Candidates`（filter + bind）再接确认，并在 `env` 钉 `enemy` / `location`（`memory:picked_*`）；**不能漏**。**选取**在 **perform 该行动效果**时开始。**静默吃检定**（标示词仍在、正文吃掉默认尝试/检定）→ **无**该候选/确认管线；自动躲避同。发起仅检合法目标可否存在（有检定叶时）。
  - **candidates**：只 stamp 效果自身约束；最终选项仍走 U–S–N–V（冷漠等靠 V，不 stamp `exclude_aloof_unengaged`）。写在独立 `Candidates` 节点，不写进 Ask。
  - **Evade 默认宇宙**（**仅** `evasion_attempt` 候选）：`engaged_with: controller`（仅交战敌人）；**不是**同地点全员。**Fold** 可扩展候选范围。
  - **`seq.effect.evade` env**：钉 **`enemy`**（`enemy_id`；**禁** `target`）。自动躲避单敌 / ST.7 成功叶同。*all enemies at your location*（01578）→ `enemy: each_in{at:location_of(controller)}`（无 Ask；先取敌人集合再按地点过滤，含威胁区）。
  - **Fight 默认宇宙**：同地点敌人；默认包含庞大。规则或卡面明确排除时写 `keyword_exclude: ["massive"]`，不设布尔开关。
- **ST.7 批次**：仅在 `flow` `seq.skill_test` 的 `inserts` 写 `at: in_st_7_batch`。*If you succeed/fail* 写成体内 `if` + `{ "success": true/false }`，**禁止**再开成败槽名。**禁止** `flow.apply` 或把 `inserts` 挂在其它 `flow` 上；**禁止**旧构造 `{ "skill_test": { … } }`；**禁止**嵌套 `"st7": {…}` / `env.st7_plan`；**禁止**把 ST.7 做成第二份 AbilitySpec / 父 Seq 后缀。
- **For each 合并（FAQ 2.23）**：可同时结算的 fail-by 伤害/线索等 → `in_st_7_batch` 失败支 + `amount: { "step": "fail_by" }`（单次累计）。需逐点选择/多步依赖的 → 该失败支里 `repeat` + `times: { "step": "fail_by" }`。例：01162/01163 合并；01158 / 12126 / 12128 逐点 Ask。
- 装载/执行时对照父帧，按设计 **15 §4.0.5** 判定：上一步是否打开本步 Would/When/After → 压子帧 nest，否则同帧解释。
- Catalog 有条目 ≠ 必须 nest；Ask = PI，另册。

**本版不收录**

| 排除 | 理由 |
|---|---|
| 卡面 `nest` / `inline` 构造 | nest 属运行时相对父帧；叶用 `flow` |
| 自由 `Do(Intent)` | Intent 面过大；卡面叶用 `flow` + 铸造 `flow_id` |
| 糖 `template: "draw"` | 须 `{ "flow": { "flow_id": "seq.draw", … } }` |
| `Par` / `ForEach` | M2 后置；需要时扩枚举 |
| 通用 `flow.apply` / 旧 `flow.on_success` / 旧步槽 `begin`·`determine`·`apply`·`after` / 旧构造 `skill_test` | 发起方正文仅 `seq.skill_test` 的 `inserts`；装载拒绝 |

### 5.1 `EnvMap`（封闭键值形）

```text
EnvMap = { <env_key>: EnvValue }
EnvValue =
  | Int i32
  | Val …               // 可组合读头（location_of / each_in / threat_area_of / ref / …）
  | Str string          // 仅 Catalog 参数字面（skill / mode / …）；**不是**地点/each 糖
```

**禁止 env 糖字面**（须写成 Val）：`controller_location` · `source_location` · `each_at_controller_location` · `each_enemy_at_*` · `*_threat_area` · `attach_controller_location` · `count:cards_in_controller_hand` …

| 糖（禁） | 可组合 Val |
|---|---|
| `"controller_location"` | `{ "location_of": { "ref": "controller" } }` |
| `"source_location"` | `{ "location_of": { "ref": "source" } }` |
| `"each_at_controller_location"` | `{ "each_in": { "matching": { "entity": "investigator", "at": { "location_of": { "ref": "controller" } } } } }` |
| `"each_enemy_at_controller_location"` | 外层键已是 `enemy` 时：`{ "each_in": { "at": { "location_of": { "ref": "controller" } } } }`；其它座位：`{ "each_in": { "matching": { "entity": "enemy", "at": { "location_of": { "ref": "controller" } } } } }` |
| `"controller_threat_area"` | `{ "threat_area_of": { "ref": "controller" } }` |
| `"count:cards_in_controller_hand"` | `{ "count": { "set": { "cards_in_hand_of": { "ref": "controller" } } } }` |
| `"attack_subject"` | 承伤溯源攻击：`{ "causing": { "land": { "flow_id": "seq.enemy.attack" }, "step": "subject" } }`；已在攻击帧上：`{ "step": "subject" }` |

简单座位仍可用短字面：`controller` · `performing` · `source` · `active_investigator` · `triggerer` · `memory:<key>`（非空）。  
**12004**：`amount: Int(1)` + `investigator: "controller"`。糖字面 / 空 memory key → 装载失败。

**地点 / 无控制者卡**：`source` = 本品；*you* = **`triggerer`**（触发该能力的调查员，含 Activate / 反应 / Forced / 免费）——禁止 `controller`；禁止用 `active_investigator` 冒充 *you*（「在你的回合」Cond 另写 `Eq(triggerer, active_investigator)`）。

响应窗 resolve 不是卡面能力，帧上没有 `source`。这次要触发的那条反应，用循环名 `reaction_card`：它是 `collected_reactions` 里当前这项所在的牌。不写 `ref: source`。

### 5.1.1 常用查询量（QueryQty）白名单

> **已裁决（2026-12-12）**：纸面反复出现的「读一个数」应钉 **查询量 id**，**白名单增长**（同 `flow_id` / nest 表）。**不止**难度绑定——费用、量、Cond、ST.5 技能值、难度等都可以是同一查询量的消费者。  
> **≠** [06 §16.3 MOD-Q-*](../design/06-registration-buff-model.md)：MOD-Q 是 Fold **何时** `compute`；QueryQty 是 **读哪条量**。可 Fold 的量往往两者成对（shroud ↔ MOD-Q-SHROUD）；纯计数（hand_count）可只有 QueryQty、无 Fold 站。  
> **≠** 自由 Val 拼装：`location_of` / `count` / `char` 仍是通用读头；具名 QueryQty 是「卡面常叫这个量」的闭集别名，禁止每张卡发明私货 id。

| `query_id` | 读什么 | 典型消费者 | Fold / MOD-Q | 状态 |
|---|---|---|---|---|
| `literal` | 常值 N（括号难度等） | 难度绑定；amount | — | ✅ |
| `shroud` | 地点有效隐藏值 | 调查难度；Cond/量 | MOD-Q-SHROUD | ✅ |
| `enemy_fight` | 敌人有效战斗值 | 攻击难度 | MOD-Q-PRINTED（待） | ✅ 读；Fold 待 |
| `enemy_evade` | 敌人有效躲避值 | 躲避难度 | 同上 | ✅ 读；Fold 待 |
| `skill_willpower` … `skill_agility` | 调查员有效技能（单维） | ST.5 底座；Cond | MOD-Q-SKILL | ✅ |
| `skill_any` | 无类型技能修正维 | ST.5（任意检定 +N） | MOD-Q-SKILL | ✅ |
| `hand_count` | 主体手牌张数（检定中排除已投入） | 难度（12127 / Empyrean）；量 | —（无 Fold 站） | ✅ |
| `clues_on` | 实体上线索数 | Cond（`Char`）；量 | — / 域 A 读 | ✅ Val `char` |
| `doom_on` | 实体上毁灭数 | Cond；量；推进阈值 | — | 按卡增量 |
| `resources` | 调查员资源池 | Cond；量；费用对照 | — | 按卡增量 |
| `initiation_resource_cost` | 本次发起资源费用 | Initiation 付费前 | MOD-Q-COST | ✅ |
| `resource_gain_amount` | 即将获得的资源量 | 获得落点前 | MOD-Q-GAIN-RES | ✅ |
| `attack_damage` | 本次攻击伤害 Plan 量 | ST.7 deal 前 | MOD-Q-ATTACK-DAMAGE | ✅ |
| `discover` | 本次发现线索 Plan 量 | ST.7 discover 前 | MOD-Q-DISCOVER | ✅ |
| `enemy_damage` / `enemy_horror` | 敌人攻击造成量 | 敌人攻击前 | MOD-Q-ENEMY-* | ✅ |
| `fail_by` / `succeed_by` | 本检定差值（有意义时 ≥0） | Cond；amount | —（序列标量） | ✅ |
| `health` / `sanity` | 有效生命/神智（及剩余） | Cond；击败 | MOD-Q-PRINTED（待） | 按卡增量 |
| `horror` | 调查员身上恐惧数 | Fold `value_bind`；Cond（`Char`） | — | ✅ |

**难度绑定**（`difficulty_bind`）= 上表某 `query_id` 的消费者之一（常见：`shroud` / `enemy_fight` / `enemy_evade` / `hand_count` / `literal`）。见 [04 §3.6.1](../design/04-skill-test-engine.md)。

**Fold 动态量**：Register `value` 直接接受 `Int` 或任意合法 `Val` 表达式（如 `{ "char": { "of": { "ref": "controller" }, "name": "agility" } }`、`{ "char": { "of": { "ref": "controller" }, "name": "horror" } }`）。原 `value_bind` 键已退场并禁用。**禁** `"value": "agility"` / `"value": "horror_on_controller"` 等字符串糖。

**扩表规则**：新卡需要新「叫得出来的量」→ 先查本表 → 无则扩一行（写清消费者 + 是否有 Fold 站）→ 再译卡。禁止 `env` 糖、禁止把查询量伪装成世界字段去真空改。

### 5.1.1 Register 载荷 · `divert`（改道）

`divert` 是 Register 的一种载荷。它登记一条改道：既有手续在默认路径上读取该登记，自行改道。改道自己不开时点。

写改道必须同时有：

| 键 | 含义 |
|---|---|
| `divert` | 改道名。闭集见下表 |
| `lifetime` | 寿命。用已登记 Lifetime |
| `bearer` | 挂在谁身上。后续投影读这个 bearer |

按改道名附带的载荷：

| `divert` | 挂在 | 附带 | 谁读 | 改哪条默认路径 |
|---|---|---|---|---|
| `spawn_at` | 敌人（生成指示写 `source`） | `spawn_legal`：合法地点集 | `framework:spawn` resolve。读 `proj(subject, spawn_divert) == spawn_at`，再读 `proj(subject, spawn_legal)` | 生成默认进抽取者威胁区 |
| `spawn_engaged_with_prey` | 敌人（生成指示写 `source`） | `spawn_prey`：猎物调查员集 | `framework:spawn` resolve。读 `proj(subject, spawn_divert) == spawn_engaged_with_prey`，再读 `proj(subject, spawn_prey)` | 生成默认进抽取者威胁区 |
| `spawn_override` | 敌人（01124 写这次生成的 `subject`） | `spawn_legal`：覆盖落到的地点集 | `framework:spawn` resolve。读 `proj(subject, spawn_override) == true`，再读 `proj(subject, spawn_legal)` | 覆盖印刷生成指示与默认威胁区 |
| `spawn_unengaged` | 敌人（冷漠 / 庞大写 `subject`） | 无 | `framework:spawn` resolve。读 `proj(subject, spawn_unengaged) == true`。落到抽取者地点，不写 Engagement | 生成默认进抽取者威胁区并交战 |
| `skip_public_reveal` | 抽出牌 | 无 | 过渡区显现读该改道，跳过公开揭示 | 进过渡区默认公开揭示 |

`spawn_legal` / `spawn_prey` 是改道附带载荷，也是投影字段。查询绑定名可以叫同一个字，装载后进 `memory`；框架手续读的是 bearer 上的投影，不是这次查询的临时绑定。

卸下改道写 `unregister`：`divert` + `bearer`。卸下某一寿命的全部 Registration 写 `unregister(lifetime: …)`。

### 5.1.2 Register 载荷 · `gate`

`gate` 是 Register 的一种载荷。既有入口在发起或候选收窄时读取已挂上的 gate。流程正文不写 gate 分支来冒充这道门。gate 自己不开时点。卡面 Cannot 仍用已有 `restriction` 载荷（如 `forbid_play`），不改成 gate。

现行写法：`register` 写 `gate` + `lifetime`。有挂靠实体时再写 `bearer`。猎物平手门另写 `criterion`。

| `gate` | 挂在 | 谁读 | 挂上时 |
|---|---|---|---|
| `prey_tie_narrow` | 敌人（`bearer: subject`）。另写 `criterion: printed_prey(subject)` | 猎手移动（`hunter:move` 平手时 `prey_redirect`）与自动接战（`framework:auto_engage` 同地平手） | 按印刷猎物标准收窄平手候选 |
| `forbid_revelation` | 本场范围。不写 `bearer`。寿命 `while_setup` | 显现发起：`framework:initiation` 对这次 `seq.initiation` 读 `gate_mounted`。`seq.enter_hand` 与 `seq.effect.revelation` 都先调用 `seq.initiation` | 该次显现不发起，也不计入 `limit` |
| `forbid_reaction` | 本场范围。不写 `bearer`。寿命 `while_setup` | 反应发起：响应窗 resolve 对 `collected_reactions` 逐条发起时 | 该条反应不发起，也不计入 `limit` |

游戏设置期间由 `framework:setup_forbid` 挂上 `forbid_revelation` 与 `forbid_reaction`。Setup 14 结束后，`framework:setup_lift` 先写 `unregister(lifetime: while_setup)`，然后才开局显现。卸下后这两道门不再挂着。

### 5.1.3 `register` 封闭 9 族载荷、`unregister` 闭集与 `seq.replace.instead` 结构化替换体

- **`register` 9 族判别闭集**：每条 `register` 必含 `lifetime`（`duration` 当且仅当 `lifetime == "duration"` 时必填），且必须**恰含下列 9 个判别键之一**（未知键 / 跨族混写 / 退场旧键一律拒绝）：
  1. `stat`：`stat`（闭集或动态 `Val`）、`op?`、`value?`、`bearer?`、`restrict_trait?`、`enemy?`、`investigator?`、`scenario_special_types?`。
  2. `plan_kind`：`bearer`、`plan_kind`、`op`、`value`、`apply_mode?`。
  3. `divert`：`bearer`、`divert`、`spawn_legal?`、`spawn_prey?`（详见 §5.1.1）。
  4. `gate`：`gate`、`bearer?`、`criterion?`（详见 §5.1.2）。
  5. `restriction`：`bearer`、`restriction`（含原 `forbid_intent` / `forbid_engaged_intent` 合并后的完整闭集：`abilities_bearer_only` / `forbid_attack_unengaged` / `forbid_commit_to_test` / `forbid_enemy_attack` / `forbid_enemy_move_into` / `forbid_engaged_clues` / `forbid_investigate` / `forbid_leave_hand` / `forbid_leave_play` / `forbid_play` / `forbid_play_asset_or_event` / `forbid_reveal_chaos_token` / `forbid_threat_area` / `forbid_trigger` / `skip_aoo` / `suppress_auto_engage`）、`except?`、`exclude_trait?`。
  6. `proposition`：`bearer`、`proposition`、`designated?`。
  7. `listener_fire`：`bearer`、`listener_fire`（合法挂钩对象），且 `fires`（引用已有能力 id）与 `body: EffIr[]`（非空内联延时效果体，按 `listener_fire` 分帧校验）恰二选一。
  8. `keyword`：`bearer`、`keyword`。
  9. `rule`：`bearer`、`rule`（闭集：`auto_succeed` / `blank_text_box` / `commit_only_own_test` / `double_negative_chaos_modifiers` / `discard_if_zero_token(token)` / `max_committed_per_test(max)` / `treat_chaos_token(from_token, as_token)` / `override_investigation_skill(skill)` / `substitute_skill(skill, for_skills: Skill[])` / `play_path(mode: branch|override, path_key?, card_type?, trait?, source_zone?, play_form?, window?, cost_delta?, extra_cost?, extra_cost_token?, extra_cost_amount?, skill_value_delta?)` / `first_action_extra_cost(actions: ActionType[], extra_actions)`）。所有减费、赋予快速、跨区打出等影响 `PLAY_CARD` 发起路径的效果统一建模为 `constant` 能力注册 `rule: play_path`（`override` 原地覆写必选叠加，如 01132 东城；`branch` 新增可选分支并走发起前 `select`，如 Chuck 09072、01514 温蒂护身符）。
- **`unregister` 闭集**：非空对象，仅允许键 `lifetime` / `bearer` / `stat` / `divert` / `gate` / `restriction` / `investigator` / `scope`。
- **`seq.replace.instead` 结构化替换体**：`Flow` 节点仅在 `flow_id == "seq.replace.instead"` 时允许并要求非空 `"body": EffIr[]`；`env` 封闭为 `{"target_kind", "sequence"}`，禁用旧扁平字符串键 `replacement`。`move_card` 增枚举键 `index: top | bottom` 表达牌库顶/底落位。

`seq.encounter.spawn` 的 env / 帧字段 `spawn_at` 是这次调用给出的地点。它覆盖印刷指示。它与改道名 `spawn_at` 分属两处：调用参数读 `step.spawn_at`；印刷指示读 `proj(subject, spawn_divert) == spawn_at`。

读取顺序由 `framework:spawn` 写明：先 `step.spawn_at`，再 `spawn_override`，再 `spawn_divert == spawn_engaged_with_prey`，再 `spawn_divert == spawn_at`，再 `spawn_unengaged`，否则默认威胁区。

### 5.2 `Flow` `flow_id` 最小白名单（本版校验用）

装载器对 [`Flow`] 的 `flow_id` 做 **闭集检查**（可随 Catalog 增长扩表；未列 id → 拒绝）。**在白名单 ≠ 运行时 nest** — nest 相对父帧按 §5.0.1 / §4.0.5 判定：

| `flow_id` | 用途 |
|---|---|
| `seq.draw` | 抽牌。已登记外部参数：`investigator`（必填）/ `amount`（必填）/ `source`（可选，省略时 `framework:draw` 缺省取 `step.investigator.deck`）/ `order`。内部具名步 `draw_card` 处理空库规则、取顶牌与 `seq.mulligan` 弱点直入 `opening_weakness`；具名步 `resolve_drawn`（必填 `card` / `investigator`）包裹单张抽出生命周期：`when` 挂 `Peril`/`Surge`/`hidden:skip_public_reveal`；`resolve` 先移入 `step.investigator.transit`（由 `on move_card after` 触发 `framework:transit_revelation` 翻面与显现），若仍留过渡区按牌型收束（`enemy`→生成、`treachery`→弃置、其余玩家牌→`seq.enter_hand`）；`after` 卸 `Peril` 并触发 `Surge` 再抽 |
| `seq.mulligan` | 调度。已登记参数：`investigator` / `amount`。`amount` 是起手张数。本序列内抽牌走 `seq.draw(amount: 1, investigator: step.investigator)`。`draw_card` 在 `causing_flow == "seq.mulligan"` 时将抽到的弱点直接移入 `step.investigator.opening_weakness`（不进 `transit`、不进 `resolve_drawn`）。每次先调用 `seq.draw`，再检查手牌张数达到要求或双空。调度可选，允许空选；非空选时移入 `step.investigator.mulligan_aside` 再补抽；结束把 `opening_weakness` 与 `mulligan_aside` 一次洗回 `step.investigator.deck` |
| `seq.enter_hand` | 纯粹加入手牌。已登记参数：`card` / `investigator`。帧字段：`step.card` / `step.investigator` / `step.causing_flow`。非抽牌途径（`causing_flow != "seq.draw"`）且牌为弱点（`is_weakness == true`）时转发 `seq.draw(step: resolve_drawn)`；其余（抽牌 `resolve_drawn` 转来的玩家牌、01540 / 01573、搜寻普通玩家牌等）直接移入 `step.investigator.hand` |
| `seq.effect.revelation` | 直接结算显现。已登记参数：`investigator`。对该调查员手里带印刷显现的牌各调用一次 `seq.initiation`，并带上这次的 `investigator`。不订 `seq.enter_hand`。帧字段：`step.investigator`。正文不写 gate 分支 |
| `seq.encounter.spawn` | 生成。可选 env `spawn_at`：这次生成覆盖印刷指示，落到该地点。帧字段 `step.spawn_at` 读这次覆盖。改道名 `spawn_at` 见 §5.1.1 |
| `seq.initiation` | 发起全程。框架正文 `framework:initiation`。先读 `gate_mounted`；挂上则不发起、不计 `limit`。通过后读 `limit_remaining`：`0` 不发起；否则 `consume_limit` 再 `seq.perform`，并带上这次的 `investigator`。显现发起成功后先入 `limbo`。帧字段：`step.card` / `step.ability_kind` / `step.limit_remaining` / `step.initiation_kind` / `step.investigator` |
| `seq.perform` | 发起内结算体，带行动类型。框架正文 `framework:perform`。已登记参数含 `card` / `ability_kind` / `action_type` / `investigator`。帧字段：`step.investigator`。先 `pay_costs`，再借机攻击，再 `resolve_effects`。显现同一次只在发起时扣一次 `limit`。发起被 gate 拦住时不进入本序列。`(seq.perform, after)` 上，结算后仍停在 `limbo` 的牌走结算区后续。后续生成与弃置跟 `step.investigator` |
| `seq.effect.gain_resource` | 得资源 |
| `seq.skill_test` | 检定外层（ST.1–ST.8）。步钩钉 `(seq.skill_test, step)`，步名用纸面词 |
| `seq.chaos.reveal` · `seq.chaos.return` | 揭示 / 放回混乱标记 |
| `seq.effect.discard_card` | 统一弃牌。`destination` 必须写明落到哪一堆：玩家弃牌堆写 `destination: region in investigator_discard host …`，遭遇弃牌堆写 `encounter_discard`。禁止只写 `discard` |
| `seq.advance` | 场景与密谋共用推进核。卡文推进句用 **`Then(transfer_marker doom → seq.advance)`**（01166 / 01513 / 12124） |
| `seq.effect.lose_resources` | 失去资源（效果叶；12128 fail-by） |
| `seq.effect.deal` | 造成伤害/恐惧。**任何**伤/恐都先 Assign 再 Apply。env：**`kind`** `damage`\|`horror` + `amount`。承受形用 **`target`**。**禁** `seq.effect.take_damage` / `take_horror` / `deal.assignable` / `seq.effect.damage` |
| `seq.effect.apply` | 应用已分配伤害 / 恐惧 |
| `seq.effect.heal` | 治疗伤/恐（12117）。env 对象键 **`target`**；对象可以是调查员、支援或敌人。**禁** `investigator` |
| `seq.effect.move` | 移动 / 移动到地点（12113/12116） |
| `seq.engage` | 接战核（12113 mode=effect） |
| `seq.effect.discover_clue` | 发现线索（12022） |
| `seq.enemy.attack` | 敌人攻击（12164 不能失去资源时） |
| `seq.effect.exhaust` · `seq.effect.ready` | 横置 / 重整 |
| `seq.effect.search` | 搜寻（含 `mode: look_at` 查看并重排）。搜牌库之后若须洗，另走 `seq.effect.shuffle`；弃牌库顶直到命中条件走 `repeat until` + `top_card` + `seq.effect.discard_card`。调查员牌库写 `deck: controller.deck`，遭遇库写 `encounter_deck`，收藏写 `collection`。`outcome: draw` 走完整抽牌，加入手牌是这次抽牌的一部分 |
| `seq.effect.shuffle` | 洗牌。env：`region` 是被洗的区域查询。调查员牌库写 `region: controller.deck`。共用区域写集合名 `encounter_deck`。可选 `from`：并入后再排的牌或区域 |
| `seq.effect.evade` | 躲避效果 |
| `seq.effect.defeat` | 击败 |
| `seq.investigator.eliminate` | 淘汰 |
| `seq.effect.seal` · `seq.effect.release_seal` | 封印 / 释放封印 |
| `seq.round` | 一轮信封（`round_begins` / 阶段游标 / `round_ends`；与具体阶段解耦，跳过神话或维护阶段不丢轮次时点） |
| `seq.mythos` · `seq.investigation` · `seq.enemy` · `seq.upkeep` | 阶段信封（具名步 `phase_begins` / … / `phase_ends`） |
| `seq.setup` | 开局设置信封（14 个具名步：`choose_investigators` / `apply_trauma` / … / `game_begins`） |
| `seq.mythos.check_doom_threshold` | 神话 1.3 |
| `seq.interrupt.cancel` · `seq.interrupt.ignore` · `seq.replace.instead` | Cancel（含 01684 取消已分配伤/恐点数）/ Ignore / Instead |
| `seq.effect.attach` | 附属 |
| `seq.scenario.resolution` | 冒险结局（含编号结局 `R1`/`R2`/`R3` 与 `NO_RESOLUTION`，并衔接 `seq.campaign(step: resolve_outcome)`） |
| `seq.campaign` | 剧本与幕间信封（5 具名步：`campaign_setup` / `resolve_outcome` / `interlude` / `purchase_window` / `scenario_transition`） |

放置线索 / 毁灭、移除、防止走原语 `transfer_marker`，不进本白名单。Register 是原语，不铸 `register`。行动类型打在 `seq.initiation` / `seq.perform` 上，不铸 `seq.initiation`。

12004 / 01088 分别用 draw / gain_resource；NotZ B2–B9 续扩白名单。

---

## 6. `LimitIr` / Pay `costs`

### 6.1 `LimitIr`（封闭）

| 变体 | JSON | L5 |
|---|---|---|
| `unlimited` | `"unlimited"` 或 `{ "unlimited": true }` | `limit_remaining = -1` |
| `once_per_round` | `{ "once_per": "round" }` | 每轮 1 |
| `once_per_phase` | `{ "once_per": "phase" }` | |
| `once_per_game` | `{ "once_per": "game" }` | |
| `once_per_turn` | `{ "once_per": "turn" }` | 每调查员回合 1（12104） |
| `n_per_round` | `{ "per": "round", "n": k }` | k≥1 |
| `group_once_per_game` | `{ "group_once_per": "game" }` | 团体每场 1（01134） |

运行时计数在 Registration/Mount，**不**序列化进 AbilitySpecIr。发起计入 `limit`。显现的这次结算本身也是计入点。同一次只扣一次。发起被 gate 拦住时不计。

`framework:initiation` 正文：

1. 读 `gate_mounted`。为真则不发起，也不计 `limit`。
2. 读 `step.limit_remaining`。为 `0` 则不发起，不进入 `seq.perform`。
3. 否则 `consume_limit`。剩余大于 `0` 时减 1；为 `-1` 时剩余仍为 `-1`。
4. 若这次是显现，且牌在 `hand` 或 `transit`，移入 `limbo`。
5. 然后 `seq.perform`，并带上这次的 `investigator`。

`framework:perform` 正文：`pay_costs`，然后若这次行动会引发借机则结算借机攻击，然后 `resolve_effects`。显现同一次已在发起时扣过 `limit`，本手续不再扣。

发起发生在这些步，都调用 `seq.initiation`：

| 能力 | 发起步 |
|---|---|
| 打出 / 激活 / 免费触发 / 基本行动 | `seq.initiation` |
| 反应 | 响应窗 resolve 对每条收集到的反应调用 `seq.initiation` |
| 入手显现 | `seq.enter_hand` 调用 `seq.initiation` |
| 直接结算显现 | `seq.effect.revelation` 对每张手里显现调用 `seq.initiation` |
| 强制能力 | 引擎发起该强制能力时 |

### 6.2 `costs` = perform Pay（与 `effects` 同构）

**通道费 vs perform（已钉）**

| 费用 | 归属 | AbilitySpec？ |
|---|---|---|
| 打出**印刷资源费** | `PLAY_CARD` 通道 FoldCost | ❌ |
| 激活印刷行动费（`[action]` / N actions） | Activate 通道 FoldCost | ❌ |
| 冒号附加费（exhaust / spend uses / discard / FAQ additional action / 能力正文 spend N…） | **perform** Pay | ✅ `costs` |
| 效果体 | Resolve | ✅ `effects` |

**裁决**：perform 费用与效果 **同一套** settle AST（`EffIr`）。**禁止**第二套 `CostIr`；**禁止**把通道印刷资源/`[action]` 塞进 `costs`。

| 字段 | 类型 | 含义 |
|---|---|---|
| `costs` | `PayBody` = `EffIr[]`（可空） | perform Pay 挂载（Pay → AOO → Resolve） |
| `effects` | `EffectBody` = `EffIr[]`（非空） | Resolve 体 |

**信封 vs 核**：perform `spend_*` 信封 → 核 `lose_*`/扣标记。卡面「失去」在 **effects** 直写 `lose_resources`。

Pay 叶例（perform only）：

```json
{ "flow": { "flow_id": "seq.effect.exhaust", "env": { "card": { "ref": "source" } } } }
{ "flow": { "flow_id": "seq.effect.discard_card", "env": { "card": { "ref": "source" } } } }
{ "transfer_marker": { "kind": "ammo", "amount": 1, "from": { "ref": "source" }, "to": "$supply" } }
{ "transfer_marker": { "kind": "action", "amount": 1, "from": "controller", "to": "$supply" } }
```

（末例 = FAQ 1.6 *additional cost to play*；**不是** Play 通道 1 action。Northside 能力正文 spend 5 → perform `spend_resources`，≠ 打出印刷费。）

01088 / Hot Streak：`costs: []`（印刷资源在通道）。  
10069：`costs` 仅 additional `spend_action ×1`；印刷资源 2 + 通道 1 action 均在通道。  
12019：`costs` 仅 `spend_token` ammo；`[action]` 在 Activate 通道。  
12102 / 12028 / Orne：`[action][action]`（N=2）全在 Activate 通道；`costs: []`（或仅有冒号附加费）。

---

## 7. 与 `arkham_rules` 类型对照表

| IR | Rust 现状 | 装载/映射注意 |
|---|---|---|
| `AbilitySpecIr` | `ability_ir::AbilitySpecIr` | `deny_unknown_fields` |
| `AbilityKind` | `ability_ir::AbilityKind`（含 **`Play`**） | IR `free` ↔ runtime `FreeTriggered`；`play` ↔ `PLAY_CARD` Initiation |
| `hook.flow_id` | `ResponseSpec.sequence_id` | 同义；IR 字段名统一 `flow_id` |
| `hook.slot` 信封 | `TimingSlot` | `simultaneous`→同时拍；`resolve`→结算；`after`→后。`timing_word` 另折优先级 |
| `hook.slot` ST 砖 | `StStep` | **`ST_6_DETERMINE` ↔ 现状 `St6ResolveResult` / `"ST_6_RESOLVE_RESULT"`**（错名待改；IR 不跟错） |
| `Cond` | 无完整评估器；tags 糖不够 | 评估器后置；须读 `SkillTest` + 未来 `test_kind` |
| `EffIr` | `eff::Eff` | Nest/Seq/If/Empty/Pass/Ask 同构；Env Ref 解析在装载→解释边界 |
| `LimitIr` | `limit_remaining: i32` | IR 描述配额规则；剩余次数运行时。发起时计入。显现结算也是计入点。同一次只扣一次。gate 拦住时不计 |
| `effect` Nest draw | `eff::draw_one_eff` / Catalog `seq.draw` | env `investigator=controller` 解析为具体 id |

---

## 8. JSON Schema 形（核可装载约定）

实现约定（Rust serde）：

1. 所有 struct：`#[serde(deny_unknown_fields)]`
2. 枚举：`#[serde(rename_all = "snake_case")]`；`HookSlot` 用 **已列字面**（`ST_6_DETERMINE` 等保持大写蛇形）
3. `Cond` / `EffIr` / `LimitIr`：**外部标签**或扁平 atom 二选一，见下（实现已钉）

### 8.1 已钉编码（与样例 / 竖切一致）

**Cond**

- 检定 Cond：**转译优先**显式 `cmp` / tagged / `all`：

```json
{
  "all": [
    {
      "success": true
    },
    {
      "test_kind": "investigation"
    },
    {
      "cmp": {
        "left": {
          "step": "succeed_by"
        },
        "op": "ge",
        "right": {
          "lit": 2
        }
      }
    }
  ]
}
```

- CondFlat 多键糖与 `{ "succeed_by_at_least": n }` **仍合法**（normalize / tagged ≡ `cmp succeed_by ≥ n`）；**不要**当首选写法（见 §4.3 / hard-rules §0）。

- 关系 / 组合一律 tagged（`eq` / `cmp` / `all` / …）；见 §4.2。

**禁止**同层再写 `trigger`；**禁止**短语级 flat bool。

**Eff Flow**（装入 `SeqGroup.group`）

```json
{
  "flow": {
    "flow_id": "seq.draw",
    "env": {
      "amount": 1,
      "investigator": "controller"
    }
  }
}
```

`env` 整数 → `Int`；字符串若 ∈ EnvRef 封闭集 → `Ref`，否则当字面 `Str`（且 Flow 白名单校验可再收紧）。

**Limit**

```json
{
  "once_per": "round"
}
```

---

## 9. 完整实例：12004 Joe Diamond 反应

### 9.1 原文

> \[reaction\] After you successfully investigate: Draw 1 card. (Limit once per round.)

### 9.2 可装载 JSON（封闭）

```json
{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "slot": "after",
    "timing_word": "after",
    "step": "determine_success"
  },
  "condition": {
    "success": true,
    "test_kind": "investigation"
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 9.3 自洽检查

| 检查 | 结果 |
|---|---|
| hook 无糖 trigger | ✅ `(seq.skill_test, step: determine_success, after, timing_word=after)` |
| 成功在 condition | ✅ `success: true` |
| 调查 = test_kind 非行动 | ✅ `investigation`；未订 `seq.action.investigate` |
| 判定成功/失败具名步 | ✅ `step: determine_success`；非步号 |
| effects 为 flows 数组（单步 `[{flow}]`）；叶 Flow 已有 seq | ✅ `seq.draw` ∈ 白名单 |
| limit once/round | ✅ |
| 与旧印 Elder Sign | 正交：旧印成功抽牌+资源属 **ST.7** plan，不进本反应 IR |

### 9.4 树视图

```text
reaction:0
├─ kind:      reaction
├─ hook:      (seq.skill_test, step: determine_success, after, timing_word=after)
├─ condition: success ∧ test_kind=investigation
├─ limit:     once_per round
├─ costs:     []
└─ effect:    Nest seq.draw
              env: amount=1, investigator=controller
```

事件打出完整实例见 [fp-translation-sample-event.md](fp-translation-sample-event.md)（01088 · `ability_kind: play`）。  
Double / FAQ 1.6 additional action 见 [fp-translation-sample-double.md](fp-translation-sample-double.md)（10069 · costs 含 action 1 ≠ 通道）。

---

## 10. 反例（必须装载失败）

| JSON 片段 | 拒绝原因 |
|---|---|
| `"trigger": "After you successfully investigate"` | 未知字段 / 糖 |
| `"slot": "ST_6_RESOLVE_RESULT"` | 非封闭 HookSlot |
| `"slot": "after"` + 无 condition 冒充成功调查 | 合法字面但 **语义错**（过晚）；样例规范不用。结构上 `after` 可装载，**审卡**用 §0 否决 |
| `"condition": { "from_action": "investigate" }` | 未知 atom |
| `"effects": { "template": "draw", "amount": 1 }` | 未知构造；非 Nest |
| `"effects": { "nest": { "flow_id": "seq.card.12004" } }` | 禁卡面 seq；且不在白名单 |
| `"test_kind": "investigate_action"` | 非封闭 TestKind |
| `"limbo_shell": true` 旁路事件外壳 | 未知字段；外壳是 kind 策略 |
| 缺 `ability_kind` 却另开 `play_card_ir` 形 | 禁止第二套 IR |

---

## 11. 竖切实现

仓库模块：`arkham_rules::ability_ir`  
- 类型 + `serde` 反序列化（`deny_unknown_fields`）  
- `validate(&AbilitySpecIr) -> Result<(), AbilityIrError>`（白名单 Nest、ST_6 错名、空 id）  
- 测：12004 / 12126 / **01088 play** / **10069 Double play** round-trip；糖 trigger / 错槽名应失败  
- GD：`TriggeredAbilityDescriptor.AbilityKind.PLAY` + `_parse_kind("play")`

---

## 12. 变更

| 日期 | 说明 |
|---|---|
| 2026-12-08 | AHLP-105 初版：封闭 AbilitySpecIr；12004 完整实例；对照 Eff/ResponseSpec/StStep |
| 2026-12-08 | AbilityKind：`free_triggered` → `free`（与 reaction/action 短名对齐） |
| 2026-12-09 | AHLP-107：`play` 进入封闭 AbilityKind；卡面描述文本一律是能力；切分按机械边界；事件 limbo 外壳 = kind 策略 |
| 2026-12-09 | AbilityKind 命名：优先规则用语；规则无名可铸造短稳定英文字面，须入表文档化（§2.0） |
| 2026-12-09 | play：通道 1 action ∉ `costs`；`costs` 仅印刷/冒号/额外费用（§6.2） |
| 2026-12-09 | AHLP-108：§6.2 钉 *additional cost to play* action ∈ costs（FAQ 1.6 settle）；样例 10069 |
| 2026-12-09 | Cond 可组合：`Val` 读头 + `eq`/`cmp`/`created_eq`；删短语 flat；Flat 仅检定糖；锚 12102/12036 |
| 2026-12-09 | `EffIr::Then` 显式（纸面 Then, ≠ Seq）；`CostIr::DiscardSelf`；锚 01564/01565 / Beat Cop |
| 2026-12-09 | Then 形钉二元 `{ first, then }`（废数组）；语义 = 前段 CREATED≥1 才跑后段 |
| 2026-12-09 | Then 精化：接合**前后序列组**；字段 `before`/`then`；前组不可被 After 嵌套；成功门闩保 |
| 2026-12-09 | 镜像硬规则：`EffIr::And` / `Inline`；§5.0 Then/And；§5.0.1 Nest vs Inline；禁 Seq 顶替 |
| 2026-12-09 | 全量对账 35 已译卡；§5.2 白名单说明 Nest/Inline 共用且 ≠ 必须 Nest |
| 2026-12-09 | Then/And 两侧钉 **SeqGroup** `{ group: [...] }` 容器（非叶特化）；锚 01564/01565/01693 |
| 2026-12-09 | §5.0.1 短注：nest/inline 仅标 §4.0.5 时点边界；不收成 flow-only+运行时再判 |
| 2026-12-09 | **裁决**：卡面 IR **去掉** nest/inline；仅 `Flow` 叶；nest 在装载/执行相对父帧判定；§5.0.1/§5.2 重写 |
| 2026-12-09 | **AbilitySpec.effects: SeqGroup**（能力体根一律序列组；ST.7 companion 同形） |
| 2026-12-09 | **撤销** effects 根 `{group}` 包壳：`EffectBody` = Eff 树或 steps 数组；`SeqGroup` 仅 And/Then 两侧 |
| 2026-12-09 | And/Then 单步侧 = 裸 flow；`{group}` 仅多步边界；effect 默认 flow 列表 |
| 2026-12-09 | **effects 一律数组**：单 flow = `[{flow}]`；禁止裸 flow 对象 |
| 2026-12-09 | 字段 **`effect` → `effects`**（flows 数组） |
| 2026-12-09 | env 禁 `controller_location` 等糖 → `location_of` / `each_in` / `threat_area_of`；SetSpec 可组合 |
| 2026-12-09 | Ask 去掉 `default_spec`；选择策略（first_viable 等）属 Gate/PI |
| 2026-12-09 | Ask `candidates` = filter/options；禁 `candidates_spec` 短语 DSL；硬规则 §0 初版禁糖 |
| 2026-12-09 | §4.5 / Val：`cause_source` + `controller_of`；01522「you defeat」Cond |
| 2026-12-09 | §1.1 **`play_form`**：对齐 `initiation::PlayForm`（`play_action`/`fast_window`/`fast_timing`）；印刷 Fast. 必须进 IR |
| 2026-12-09 | `EntityRef::active_investigator`；*during your turn* = `Eq(controller, active_investigator)`（禁 always） |
| 2026-12-09 | **废 `CostIr`**：`costs` = Pay 挂载，`EffIr[]` 与 effects 同构；exhaust→`seq.effect.exhaust` 等；锚 01546/01575/Beat Cop/M1911 |
| 2026-12-09 | Spend 信封：`spend_resources` / `spend_action` / `spend_token`；核仍 `lose_*`/扣标记；卡面「失去」直写 `lose_resources`；禁 costs 直接 lose |
| 2026-12-09 | 费用轴 0：编译可有 amount 0；Pay 展开后仍 0 则丢弃、不 settle；validate 不拒载 |
| 2026-12-09 | **通道 vs perform**：印刷资源 / Activate N action ∉ costs；AbilitySpec 只编冒号附加费+效果 |
| 2026-12-10 | `EntityRef::triggerer`：地点/无控制者卡 *you*；禁 controller；禁笼统 active_investigator 顶替 |
| 2026-12-10 | 可拆抽牌步；01565 后改钉抽出时 `(seq.draw, step: draw_out)` |
| 2026-12-11 | **`Flow.st7: St7PlanIr`**：ST.7 后果内联（`on_success` / `on_fail` / `on_fail_by_each` / `after`）；**禁** `env.st7_plan` 字符串指针；锚 01162/01163 |
| 2026-12-11 | **For each 合并（FAQ 2.23）**：可同时结算 → `on_fail`+`amount:fail_by`（01162/01163/01136/12130）；逐点选择仍 `on_fail_by_each` |
| 2026-12-12 | 攻击伤 *+N damage*：展开 Register Fold（plan_kind/op/value/duration…）+ deal base 1；禁 factory template 糖 / deal.`damage_bonus` / 预加总×3 |
| 2026-12-12 | 地点 *−N shroud*（01587）：`on_begin` FoldStat `stat:shroud`；**禁** env `shroud_modifier` |
| 2026-12-12 | 检定难度 = **绑定 = 查询头**（FAQ 1.38）；shroud/fight/hand_count/literal 同构；非发起钉死整数；ST.6 锁定读取 |
| 2026-12-12 | **§5.1.1 QueryQty 白名单**：常用查询量跨难度/费用/量/Cond/ST.5；≠ MOD-Q 站；难度绑定是消费者之一 |
| 2026-12-12 | Register Fold 序在 skill_test 前（THIS_SKILL_TEST）；Fold 查询 @ ST.7 deal；检定本身 ≠ Fold |
| 2026-12-12 | **废嵌套 `st7` 键**：ST.7 槽扁平到 skill_test 叶（`on_success`/`on_fail`/… 与 `env` 同级）；禁 `"st7":{…}` / `env.st7_plan` |
| 2026-12-12 | **`EffIr::SkillTest`**：检定专用叶；**禁** `flow.on_success` / `{flow:{flow_id:seq.skill_test}}`；锚 01551 / 01162 |
| 2026-12-12 | **统一** `skill_test`=`flow_id`+`env`（同 Flow）；**`on_begin`** 挂 THIS_SKILL_TEST；禁先验 sibling |
| 2026-12-12 | Ask + env 目标；attack/investigate/evade 检定不能漏隐式目标；无 Ask.role / 无 wire stamp exclude_aloof_unengaged（V 收口） |
| 2026-12-12 | **`fail_by`/`succeed_by` 有意义时 ≥ 0**：成功=0；无 IR 下限字段；运行时 clamp |
| 2026-12-12 | **裁决**：**自动失败**＝技能视为 0（fail_by 仍有意义）。**只改成败、不改技能值** → fail_by **失去意义**（≠ auto_fail） |
| 2026-12-12 | 文档同步：能力禁 `seq.action.fight` 糖；伤 bonus = register Fold；基本外壳只框架拆 nest |
| 2026-12-12 | **Constant *You get +N [skill]***：`ability_kind: constant` + `register` FoldStat `WHILE_IN_PLAY`（MOD-Q-SKILL）；锚 01518；≠ Permanent slot Grant |
| 2026-12-12 | **§2.2 Constant 生效区**：默认 `while_in_play`；仅卡面特说手牌/弃牌堆等场外区才换 lifetime；01518 肯定在场 |
| 2026-12-12 | **禁 `buff_type` env**：BuffType=Store 判别；卡面 Register 只展 FoldStat 字段；锚 01518 / 01587 / 01551 |
| 2026-12-12 | **禁 filter `elite` / `trait_exclude` / `traits_any`**：统一 `traits` 极性（`all`/`any`/`none`）；*non-[[Elite]]* → `{ none:["Elite"] }`；锚 01576 |
| 2026-12-12 | **`StepField::causing_flow`**：多跳溯源命名手续；01521 + `causing_flow=seq.enemy.attack`（禁仅 cause 卡种） |
| 2026-12-12 | **`includes` + `step.subjects`**：承伤多腿；01521 = `includes(subjects,source)` ∧ `causing_flow`；**禁** `eq(target,source)` |
| 2026-12-14 | **`seq.effect.evade` env.enemy**：禁 `target`；01578 静默全体=`each_in{at:location_of(controller)}`（无 Ask；engaged 宇宙仅 evasion_attempt） |
| 2026-12-15 | **01156**：`(seq.upkeep, simultaneous, timing_word=at)` + Cond `boundary=ends∧clues<2×PI`；`StepField::{Phase,Boundary}` · `Val::Mul` |
| 2026-12-15 | **take_damage env.target**：统一承受者；禁 investigator/enemy 轴（≠ evade.enemy） |
| 2026-12-17 | **take_horror env.target**：与 take_damage 对齐；禁 investigator/enemy 轴；01113 等从 `investigator` 迁出 |
| 2026-12-19 | **多目标 PI 通用化**：废 `candidates.assigned`。`CandidateFilter.in` + `FilterEntity::AmountLeg`。01684 点数宇宙 = `amount_leg`/`in: step.legs`（**≠** `subjects` 接收者）；AmountPlan Assign 确认份额 |
| 2026-12-21 | **01684**：*up to 5* 挪到 Ask **`max_total`**；flow env 去掉 `max_total`。hook 仍 **WOULD** |
| 2026-12-21 | **01684**：翻译命名流程 **`seq.effect.cancel_damage_horror`**；handler 拆封减少已分配点数。hook 仍 **WOULD**。信封无 `legs` 抄写 |
| 2026-12-22 | **检定步槽改 Grimoire 名**：`begin` / `determine` / `apply` / `after`；成败折进 `apply` 的 `if success`；逐点 fail-by 用 `repeat` |
| 2026-12-22 | **检定翻译改拼装点**：`seq.skill_test` 的 `inserts[{at, body}]`；`after_st_1_frame` / `after_st_6_after_window` / `in_st_7_batch` / `before_st_8`。框架砖不进卡面 |
| 2026-12-22 | **检定折进 `flow`**：删 `EffIr::SkillTest`；写 `{ "flow": { "flow_id": "seq.skill_test", "env", "inserts"? } }`。`skill` 只在 `env`，不与 `flow` 平级 |
| 2026-12-22 | **01687 ST.6 `determine`**：*not succeed by at least 2* 挂 ST.6；禁写成 ST.7 `after` |
| 2026-12-22 | **伤害一律 Assign**：卡面只写 `seq.effect.deal`（`kind`）；废 `take_damage` / `take_horror` / `deal.assignable`。单目标仍分配。`step.damage` / `step.horror` 区分受到伤害/恐惧 |
| 2026-12-22 | **Fold `value_bind`**：动态 Register 量用 QueryQty 绑定（01687 `skill_agility`、01504 `horror`）；禁 `value` 字符串糖 |
| 2026-12-21 | **01684**：hook **WOULD**（非 WHEN）。纸面 Cancel 统称 → 信封 **`seq.effect.reduce`**。候选腿 = 你或你控制的卡（FAQ 2.12）。Then 获 `cancelled_amount`；0 点不结算 |
| 2026-12-15 | **Val::Causing.land**：`{land:{flow_id},step}` 最近祖先；01521 落地；撤无 land 短捷径 |
| 2026-12-15 | **Val::Causing**：从时点 Cond 溯源场合帧读字段；01521 `enemy:{causing:{step:subject}}`（撤 StepField::Attacker） |
| 2026-12-15 | **StepField::Attacker**：*attacking enemy*；01521 `enemy:{step:attacker}`（优先于 `cause_source`） |
| 2026-12-15 | **01521 Guard Dog**：`attack_subject` → `enemy:{step:cause_source}`；禁发明攻击座位字面 |
| 2026-12-15 | **succeed_by → cmp**：样例 `{succeed_by_at_least:n}` → `cmp(step.succeed_by, ge, lit n)`；机器保留；锚 01544/547/553/573/687/688 |
| 2026-12-15 | **CondFlat 政策**：保留 schema/normalize；转译优先 tagged/`all`/`cmp`；延后用糖缩短文本；样例去多键 Flat |
| 2026-12-15 | **`seq.investigation` + 条件审计收口**：新增独立轮次边界（解耦阶段跳过），迁 01156/01107/01165/01179；新增 `StepField::TokenModifier`、`CharName::{Resources,Horror}`、`SetSpec::Matching(CandidateFilter)`、`CandidateFilter::{card_code,no_enemies,max_remaining_sanity}`；补全 27 张卡的时点钩子、条件与 `If` 分支 |
| 2026-12-16 | **`StepField::subject_kind`**：`seq.effect.move` 主体类（MoveFlow `SUBJECT_*`）；01113/01114/01133/01150/01151/01538 从误用 `proj(card_type)` 迁出；`card_type` 仅印刷类型；席位≠移动主体 |
| 2026-12-16 | **GD MoveFlow 字段对齐 IR**：结果/入参 `subject_kind`=类，`subject`/`entity_id`=实体；废止 GD `subject` 表示类 |
| 2026-12-17 | **01526 *controlled by***：`controlled_by: each_in matching investigator at location_of(controller)`；**禁** `owned_by`（所有权≠控制）；禁仅 `at` |
| 2026-12-17 | **GD 控制轴落地**：`AbilityVal.controller_of` / `controlled_by` → `CandidateFilter`+`CandidateEnumerator`（比 `controller_id`）；空控制者不入选 |
| 2026-12-17 | **GD 续**：`AbilityCond`（you-defeat `eq`）→ COLLECT L3 `ir_condition`；`seq.effect.take_control`；冒险哨兵 `encounter`/`scenario` + `is_controlled_by_player` |
| 2026-12-17 | **GD 续**：`seq.effect.place_token` / `release_control`；Cond Flat/`success`/`performing_is`/`controlled_by_player`；Val `zone_of`/`memory`/`threat_area_of` |
| 2026-12-17 | **GD 续**：Val `proj`/`char`/`count`；ST.6 envelope stamp；Loader Then/And/costs；01522 play E2E |
| 2026-12-17 | **GD IR 装载器**：`AbilitySpecIrLoader` → Descriptor（hook/cond/effects·ask）；`install_card`+入手 timed Fast；01522/01526 控制谓词可绑 |
| 2026-12-23 | **时点字段拆分**：`slot` 只写 `simultaneous` / `resolve` / `after`；原用语写 `timing_word`；机器字面统一小写。对照 [15b](../design/15b-timing-word-priority.md) |
| 2026-12-23 | **拆类型+地点集合糖**：`enemies_at` / `investigators_at` 不再规范；先 `matching.entity` 再 `at`（`location_of` 等）。装载拒绝旧集合名。01578 仍用 `env.enemy` |
| 2026-12-23 | **外层键已标明实体**：`env.enemy` / `env.investigator` 的集合不写 `matching.entity`，地点过滤直接挂在集合上。删除 `exclude_massive`；默认包含庞大，明确排除时用 `keyword_exclude: ["massive"]` |
| 2026-12-23 | **优先级比较**：同一可听位置内，能力/效果类型整体先于时点用语。显现 90 与 when 95 分维，不入同一队列 |
| 2026-12-23 | 01565 个人版钉抽出 / draw out；抽出时牌在过渡区。抽取 = 流程开始 |
| 2026-12-23 | 01565 hook 改订 `(seq.enter_hand, simultaneous, when)`；装载拒绝 `g1_draw` |
| 2026-12-24 | **地点图闭集**：Val `connecting_to` / `connected_to` / `shortest_distance` / `sub`；CandidateFilter `nearest_by_path_from` / `shortest_distance_eq`。猎手一步 = 连接当前 ∧ 联通已选调查员地点 ∧ 距离恰少 1。见 [fp-location-graph-operators.md](fp-location-graph-operators.md) |
| 2026-12-24 | **候选与问询拆开**：`Candidates` 独立成节点；Ask 不再拥有 `candidates`。既有确认：Ask 只因可能多目标；零候选 dry-run 失败；恰一自动确认。 |
| 2026-12-24 | **猎手候选展尽为原语步**：删 CandidateFilter `hunter_one_step`。`hunter:move` 逐步绑定调查员地点、最近集、等距猎物收窄、一步过滤；中间集合不 Ask。见 [fp-keyword-translation.md](fp-keyword-translation.md) |
| 2026-12-24 | **`EffIr::Query`**：中间集合用 `{ "query": { "bind_key", "val" } }` 绑定 Val。不是候选。猎手只有最终一步地点写 `Candidates`。因既有 IR 只能经 `Candidates` / `Ask` 写 `memory`，补本节点；不加猎手专用糖。 |
| 2026-12-24 | **文本 IR 书写形**：首选书写见 [fp-ability-ir-text.md](fp-ability-ir-text.md)。JSON 仍是装载形。本版不改写既有译文。 |
| 2026-12-24 | **规则内核语言**：书写形收成专用语言（`on` / `when` / 运算符 / 集合表达式 / 流程调用）。JSON 仍是装载形。 |
| 2026-12-24 | 规则内核语言：`limit` / `costs` 可缺省，分别编译为 `unlimited` 与 `[]`。JSON 装载形仍保留这两字段。 |
| 2026-12-25 | 抽遭遇收进 `seq.draw`；显现只订 `seq.enter_hand`。来源由这次指示给出。 |
| 2026-12-25 | 铸造 `seq.effect.shuffle`。框架洗牌走本序列。剧本范围 Registration 寿命 `while_in_campaign`。本场范围寿命 `while_in_game`。 |
| 2026-12-25 | 调查员 setup 订 `(seq.setup.choose_investigators, after)`，不走 `seq.perform`。选定候选集 `campaign_investigator_cards`。SETUP_05 的 `scenario_special_types` 是冒险设置给出的种类集。 |
| 2026-12-25 | `seq.effect.shuffle` 的 env 改为一条 `deck` 查询。禁 `region` + `investigator`。并入后再排用 `any(deck, discard)`，不另写 `from`。 |
| 2026-12-25 | `seq.effect.shuffle` 恢复可选 `from`。`from` 是并入的牌，可以是区域查询，也可以是选出若干张牌的查询。 |
| 2026-12-25 | 调查员 setup 由卡面能力订 `(seq.setup.choose_investigators, after)` 跑自己的正文。框架不装空 after 单元。`scenario_special_types` 是本场冒险设置给出的集合，框架步不写死空集。 |
| 2026-12-25 | 文本并集改为 `union(...)`。JSON 装载形仍用 `any_of`。条件或仍是 `||`。 |
| 2026-12-25 | `AbilityKind` 增 `instruction`（指令）。猎物 / 指定目标 only / 生成指示用来源指令。指令可挂能力，不开自己的时点。 |
| 2026-12-25 | `zone_of` 改读具体区名。新增 `zone_class` 判场上 / 场外。`in_play` / `out_of_play` 不是区名。`move_card` 的 `origin` / `destination` 是区；`seq.effect.move` 的同名字段是地点。`enter_play` 改为 `ZoneClass`。`active_zone` 只写具体区名。 |
| 2026-12-25 | 生成指示挂改道。默认无指示进抽取者威胁区。有指示改落到指示地点。候选闭集增 `no_investigators` / `farthest_by_path_from` / `printed_prey`。`seq.encounter.spawn` 可选 env `spawn_at` 覆盖印刷指示。 |
| 2026-12-25 | `seq.draw` 已登记参数只有 `amount` / `investigator` / `source` / `order`。SETUP_08 起手抽牌就是抽牌。本步弱点旁置由 SETUP_08 挂改道，`DRAW_FOLLOW` 读取。 |
| 2026-12-25 | 登记 `divert` 改道载荷。钉 `spawn_at` / `spawn_engaged_with_prey` / `spawn_override` / `spawn_unengaged` 及投影字段 `spawn_divert` / `spawn_legal` / `spawn_prey`。 |
| 2026-12-25 | 铸造通用调度序列 `seq.mulligan`。参数 `investigator` / `amount`。起手弱点旁置走本序列。`seq.draw` 仍只保留已登记参数。 |
| 2026-12-25 | `seq.mulligan` 非空选时先把选出的牌移到旁置，再补抽。调度可选，允许空选。洗回只写旁置查询。`choose_cards` 可选子集允许空选。 |
| 2026-12-25 | `seq.mulligan` 期间抽出并入手的牌不结算显现。`seq.enter_hand` 读 `step.causing_flow == seq.mulligan` 时仍入手、不结算显现。弱点仍旁置、不入手。 |
| 2026-12-25 | 铸造 `seq.effect.revelation`。参数 `investigator` / `order`。游戏开始后直接结算手里的显现，不订 `seq.enter_hand`。集合尾增 `has_revelation`。 |
| 2026-12-25 | `seq.effect.revelation` 只收一名具体调查员。删掉未读的 `order`。`HAND_REVELATION` 用 `each(investigator)` 按 `player_order` 逐位调用。直接结算由本序列 resolve 解释显现正文，不走 `seq.perform`。增按集合 `repeat`。 |
| 2026-12-25 | 增 `InterpretRevelation`。直接结算当前牌显现正文写 `interpret_revelation`。删掉 `seq.effect.revelation` 允许空 `repeat` body 的特例。循环体 `body` 一律 ≥1。 |
| 2026-12-25 | 过渡区 `transit` 禁止显现。子区 `opening_weakness` 收起手与调度期间进入过渡区的弱点。调度选出牌进 `mulligan_aside`。增 `repeat until`。`seq.mulligan` 抽到过渡区张数达到要求或无法再放入才停。删 `MULLIGAN_FOLLOW`。 |
| 2026-12-25 | 显现禁止写成区的规则：牌在 `transit` 或 `opening_weakness` 时不结算显现。`seq.enter_hand` 不读 `causing_flow`。`opening_weakness` 与 `mulligan_aside` 结束时一次洗回。`repeat until` 先抽再检查；双空不得在调用 `seq.draw` 前跳过空库击败。 |
| 2026-12-25 | `seq.enter_hand` 恢复普通入手显现。入手开始时牌可以还在 `transit`，不因在过渡区跳过显现。调度期间不调用本序列，因此起手和调度不结算显现。`opening_weakness` 里的牌不结算显现。 |
| 2026-12-25 | `seq.enter_hand` 已登记参数只有 `card` / `investigator`。诡计弃置按归属：玩家卡进该玩家 `discard`，遭遇卡进 `encounter_discard`。 |
| 2026-12-25 | 游戏设置期间禁止显现和反应能力触发。寿命 `while_setup`。限制名 `forbid_revelation` / `forbid_reaction`。结算区 = `limbo`。游戏开始后 `seq.effect.revelation` 把牌移入结算区，再 `seq.perform`，计入该显现自己的 `limit`。删 `InterpretRevelation`。 |
| 2026-12-25 | 限制由显现触发入口与反应触发入口读取：挂上时不触发。读头 `restriction_mounted`。`while_setup` 由 `SETUP_LIFT` 在 Setup 14 之后、`HAND_REVELATION` 之前卸下。`seq.perform` 正文按 §6.1 读 `limit_remaining` 并扣减。 |
| 2026-12-25 | `pay_costs` / `resolve_effects` / `consume_limit` 写入 `seq.perform` 正文。`SETUP_LIFT` 用 Then 先卸下再开局显现。反应触发入口改订响应窗，不订未使用的 `seq.initiation` resolve。 |
| 2026-12-25 | 响应窗 resolve 收集 `collected_reactions`，逐条触发。每条触发前读 `forbid_reaction`。挂上则该条不触发。反应牌时点钩只进入收集。响应窗帧不写 `source`。循环名 `reaction_card` 是当前这条反应所在的牌。 |
| 2026-12-25 | `limit` 在发起时计入。`seq.perform` 只结算已发起能力的 costs 与 effects。设置禁令改挂 gate：`forbid_revelation` / `forbid_reaction`。入口在发起时读 gate。流程正文不再用 `restriction_mounted` 分支。删设置禁令的 `restriction` 载荷、读头 `restriction_mounted`、原语 `consume_limit`、`seq.perform` 帧字段 `limit_remaining`。卡面 Cannot 的 `restriction` 载荷保留。运行时剩余次数仍在 Registration/Mount。 |
| 2026-12-25 | 写出 `framework:initiation`。入口调用 `seq.initiation`。显现结算再计入 `limit`。结算区后续订 `(seq.perform, after)` 与 `(seq.enter_hand, after)`。弃牌 `destination` 写 `investigator_discard` 或 `encounter_discard`，禁止只写 `discard`。 |
| 2026-12-25 | 删 `DRAW_FOLLOW`。不另订 `seq.draw` 抽出后后续。普通抽牌由 `seq.draw` resolve 调用 `seq.enter_hand`。结算后仍停在 `limbo` 的牌由框架后续接手。 |
| 2026-12-25 | 显现同一次只扣一次 `limit`。基本行动不订 `seq.perform`，由 `resolve_effects` 结算。借机写在 `pay_costs` 之后、`resolve_effects` 之前。没有结算的牌不进 `limbo`。删 `framework:enter_hand_follow`。 |
| 2026-12-25 | 调查员牌库 / 弃牌堆用已有写法 `card in investigator_deck owned_by …` / `card in investigator_discard owned_by …` 指出是哪一位。不新造查询名。入手手续读 `skip_public_reveal`。投影字段增 `skip_public_reveal`。 |
| 2026-12-25 | 牌库与弃牌堆是区域。`seq.draw` 的 `source` 与 `seq.effect.shuffle` 的 `region` 写区名；是哪一位写同一次调用的 `investigator`。`seq.draw` 帧字段增 `step.investigator`。空库判断跟这次抽牌的调查员走。入手未挂 `skip_public_reveal` 时调用 `seq.effect.reveal`。白名单收入 `seq.effect.reveal`。 |
| 2026-12-25 | `seq.enter_hand` 帧字段增 `step.investigator`。入手生成与弃置跟这次入手的调查员。隐秘显现结算体写出秘密入手。 |
| 2026-12-25 | `seq.initiation` / `seq.perform` 帧字段增 `step.investigator`。结算区后续生成与弃置跟这次结算的调查员。玩家弃牌堆写 `investigator_discard`，是哪一位由这位调查员指出。 |
| 2026-12-25 | `seq.draw` 只抽到过渡区。删 `causing_flow == seq.mulligan` 分支。普通抽牌由调用方入手。调度自己把过渡区牌移入手牌。 |
| 2026-12-25 | 区域实体用已有集合查询指出。席位区域写 `card in … owned_by …`。不另增区域 Val。 |
| 2026-12-25 | `seq.draw` 是完整抽牌。加入手牌是其一部分，由本序列调用 `seq.enter_hand`。调用方不再在抽完后另写入手。调度按手牌张数停抽。帧字段增 `step.amount`。 |
| 2026-12-25 | `LimitIr` 增 `group_once_per`。流程白名单收入已译文本 IR 用到的 Setup / 结局 / 附属等 `flow_id`。装载 JSON 由文本 IR 编译器写出。 |
| 2026-12-25 | 席位区域写区名，是哪一位写同一次调用的 `investigator`。取该区牌写 `card in … controlled_by …`。`owned_by` 只用于所有权。洗牌席位牌库写 `region` + `investigator`。 |
| 2026-12-25 | 席位区域参数改写已有集合查询。查询里同时写区域类型和是哪一位：`card in investigator_deck controlled_by …`。不另增区域 Val。`owned_by` 仍只用于所有权。 |
| 2026-12-25 | 席位区域参数改查区域对象。`CandidateFilter.entity` 增 `region`。写 `region in investigator_deck controlled_by …`。取牌仍写 `card in …`。不另增区域 Val。 |
| 2026-12-25 | 席位区域按宿主指出。`CandidateFilter` 增 `host`。写 `region in investigator_deck host …`。取该区牌写 `card in region in … host …`。牌库、手牌、弃牌堆不再用控制过滤指出。 |
| 2026-12-25 | 反查改走集合查询。`location at` 反查所在地点。`controls` 反查控制者。威胁区写 `region in threat_area host …`。一跳写 `distance_to == 1`。 |
| 2026-12-27 | 按 [fp-named-sequence-table.md](fp-named-sequence-table.md) 清空全部 24 条未入闭集/残留 `seq.*`：14 条 `seq.setup.*` 收成单一信封 `seq.setup` + 具名步；`seq.scenario.trigger_resolution` 合并入 `seq.scenario.resolution`；删 `seq.act_agenda.resolve_back` / `seq.campaign.resolve_outcome` / `seq.effect.reveal` / `seq.effect.cancel_damage_horror` / `seq.effect.look_at` / `seq.effect.suffer_trauma` / `seq.effect.modify_xp` / `seq.effect.modify_chaos_token`，分别收敛至已有闭集序列与原语（`set_face` / `chronicle_log` / `register` / `seq.interrupt.cancel` / `seq.effect.search`），编译器 `FLOW_IDS` 与命名序列表严格 1:1（42 条）。 |
| 2026-12-27 | 补齐编译与装载静态校验缺漏：消除未绑定裸标识符静默降级为 `lit`（全量区分已绑定变量、闭集枚举与引号字符串；校验 `options(...)` 比较值；自动注册 `bind_key`/`bind_picked`/`bind_cancelled`）；增座位 `lead_investigator`/`current_agenda`/`current_act`；按 `(flow_id, step)` / `primitive` / `seq.skill_test insert` 分帧校验 `step.<field>`、`causing(flow, field)` 及 `hook.step`/`env.step`；退场 `step.actor`/`step.performing` 并修复语料中的帧字段与未绑定引用错误（`01690`/`01686`/`01684`/`01146`/`01507`/`01512`/`01546`/`01117`/`01133`/`01150`/`retaliate`/`alert`/`ENGAGE_AUTO`/`AGENDA_ADVANCE`）。 |
| 2026-12-27 | `Candidates` 改名并升级为 `Select`（文本 IR `select [optional] [assign] [<Qty>] <name> from <Spec>`，JSON `select` 节点增 `mode?: "pick" \| "assign"`、`quantity?: { exact } \| { min, max? }`、`optional?: bool`），彻底补回先前去掉 `Ask` 后丢失的选取基数、可选性与分摊上限/总额语义（修复 `01684`/`01685`/`DEAL`/`UPKEEP_4_5`/`MULLIGAN`/`ST_2`/`01581`/`01138`/`01596`，并在 `seq.effect.discard_card` 禁用旧键 `keep`）。 |
| 2026-12-27 | 集合查询升级为完整**两层布尔代数** + 极值算子：文本 IR 新增集合间 `\|`（并）、`&`（交）、`\` 与 `except`（差）、元素谓词 `where [x =>] <Cond>`（默认 `it`）、极值 `max_by`/`min_by`、布尔属性直写与 `attached_to`/`keywords`/`cost`；旧简写（`union`/`other_than`/`without_traits`/`any_traits`/`keyword_exclude`/`no_enemies`/`no_investigators`/`max_remaining_sanity`/`has_revelation`）继续兼容并统一脱糖为规范 JSON（`set_union`/`set_intersect`/`set_diff`/`filter_where`/`extrema` + 词法 `{"var": ...}`）；`select` 统一收口为 `from: SetExpr \| options`，彻底清理 `01174` 单卡私货 `target_most_clues_without`。 |
| 2026-12-27 | 直接发起能力（`action`/`free`/`revelation`/非 `timed` 的 `play`）缺省 `on` 自动编译到 `(seq.perform, resolve)`（框架基本行动 `action:<type>` 仍不带 `hook`）；`constant` 正式区分两类：静态持续能力不写 `on` 且 JSON 省略 `hook`（编译器校验仅含声明式 `register`、无 `costs`/`limit`、无 `step.*`，并联动校验 `zone hand` ↔ `while_in_hand`），带时点的持续替代/被动触发能力直接写 `on <时点>` 并保留 `ability_kind: "constant"`；禁用假的 `constant` + `on seq.perform resolve`。 |
| 2026-12-27 | 新增顶层 `card "<card_code>" { ... }` 块：卡牌语料全部能力自动注入 `"card_code"` 并将 `ability_id` 规范化为全局唯一 `"<card_code>:<ability_id>"`，`fp-cards-ir.json` 成为自包含可独立装载包（编译器与装载器强制全局唯一性）。 |
| 2026-12-27 | `seq.replace.instead` 升级为结构化替换体 `Flow.body: EffIr[]`（文本 IR `seq.replace.instead(...) { ... }`），封闭其 `env` 为 `{"target_kind", "sequence"}` 并禁用旧扁平 `replacement` 字符串黑盒；`move_card` 增 `index: top \| bottom` 取代伪区名 `deck_bottom`；全量迁移语料 8 处替换效果。 |
| 2026-12-27 | 收紧 `register` / `unregister` 为封闭结构化 schema：`register` 须恰匹配 9 族判别载荷之一（`stat`/`plan_kind`/`divert`/`gate`/`restriction`/`proposition`/`listener_fire`/`keyword`/`rule`），`duration` 与 `lifetime: duration` 双向约束，`listener_fire` 新增内联延时效果块 `body: EffIr[]`；新增 `willpower`/`intellect`/`combat`/`agility` 属性读头取代 `value_bind`；退场 `forbid_intent`/`forbid_engaged_intent`/`on_success_*`/CSV 列表与散装 rule 键；全量迁移 33 处卡牌 `register` 调用。 |
| 2026-12-27 | 重构抽牌、过渡区显现与入手边界：`transit` 升级为席位区域 `E.transit`（增 `Proj.host`），`seq.draw` 新增具名步 `resolve_drawn` 承载单张抽出信封（`Peril`/`Surge`/`hidden:skip_public_reveal` 挂其 `when`/`after`）；显现与公开翻面改由 `framework:transit_revelation` 挂 `on move_card after (step.destination == transit)` 对 `has_revelation \|\| hidden` 统一发起，`01565` 改挂 `on seq.initiation when` 精准取消显现；滞留 `inv.transit` 严格按牌型固有归宿收束（敌人生成 / 诡计弃置 / 其余玩家牌调 `seq.enter_hand`）；彻底删除 `hidden:skip_g4`、`skip_default_g4` 与抢跑的 `hidden:secret_revelation`，根治隐秘诡计显现被取消后误入手的 Bug；`seq.enter_hand` 回归纯粹入手（仅非抽牌弱点转发 `resolve_drawn`），`01106` 改调 `seq.draw(step: resolve_drawn)`。 |
| 2026-12-27 | 补全 NotZ 卡牌 IR 缺漏并落地剧本与幕间层：① 增 `seq.campaign`（5 具名步：`campaign_setup`/`resolve_outcome`/`interlude`/`purchase_window`/`scenario_transition`，官方命名序列闭集 42→43）、顶层 `campaign`/`scenario` 块、聚合读头 `sum`/`max` + 一元负号、剧本日志读头 `chronicle_has`/`chronicle_count`/`chronicle_entries`、`chronicle_log` 分区与划除（`section`/`action`）、`E.campaign_deck`、`Proj.{face,killed,insane}`、`LimitPeriod.test_or_ability`、`rule.{connect_locations,dual_act_agenda}`、`restriction.forbid_move_into`；② 补齐 `01104`/`01120`/`01142` 三张冒险参考卡双面 20 条混乱符号 IR、4 张 Resign 改调 `seq.investigator.eliminate(reason: resign)`、补全 `01115`/`01121a`/`01122`/`01145`/`01149` 与 5 张 Act `Objective` 及 `01117`/`01505`（卡牌 270→301 条）；③ 框架规则加厚 `SETUP_13`/`ELIM`/`RESOLUTION` 并新增 5 条剧本/幕间通用手续（75→80 单元），落地完整基础剧本 [fp-campaign-notz-ir.md](fp-campaign-notz-ir.md)（11 条，覆盖 NotZ 开局、2 处幕间与三场冒险全部 Setup/结局）。 |
