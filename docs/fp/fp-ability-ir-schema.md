# FP AbilitySpec 可装载 IR（封闭 schema）

> **任务**：AHLP-105 / AHLP-107  
> **对照**：prefs（时点≠条件 · 调查=test_kind · ST.6=Determine · **卡面描述文本一律是能力** · play ∈ AbilityKind · **additional cost to play**）· [fp-translation-sample.md](fp-translation-sample.md) · [fp-translation-sample-event.md](fp-translation-sample-event.md) · [fp-translation-sample-double.md](fp-translation-sample-double.md) · design/06 AbilitySpec · design/07 Composition · design/25 Eff · design/04 ST · design/43 Initiation · FAQ 1.6 / 1.7  
> **硬要求**：核可反序列化 + 未知字段/未知变体拒绝；**禁止**糖 trigger（如 `successfully_investigate`）；hook=`(flow_id, slot)`；成功与检定种类属 **condition**  
> **范围**：静态装载规格（Capability 挂载前）。场面答案、PI 会话、运行时 limit 计数 **不进** IR。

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
  ability_id:     AbilityId          // 非空稳定 id，如 "reaction:0" / "play:0"
  ability_kind:   AbilityKind        // 封闭枚举（含 play；同级）
  active_zone:    ActiveZoneIr?      // 可选；仅场外生效能力显式标明（hand / committed / discard / out_of_play；省略 = 默认 in_play）
  action_type:    ActionTypeIr?      // 可选；粗体标示词 Fight./Evade./… → 能力属性（≠ 自动挂 seq.action.*）
  play_form:      PlayForm           // 默认 play_action；仅 play 可 fast_*（省略 = play_action）
  hook:           AbilityHookIr      // L0 订阅键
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
| `reaction` | 否（规则） | `[reaction]` | 响应窗 / `ResponseAbilityKind::Reaction` |
| `forced` | 否（规则） | `Forced –` | 引擎直执 Forced |
| `free` | 否（规则；IR 短名） | `[free]`（ArkhamDB 文本常标 `[fast]`） | 装载映射 `FreeTriggered`（runtime 长名；IR 只认 `free`） |
| `action` | 否（规则） | 激活触发 `[action]` | Activate / 行动窗 |
| **`play`** | 否（规则） | **打出正文**（asset/event；Initiation=`PLAY_CARD`） | 卡面打出描述即本能力；Fast 只改窗/花费，**kind 仍是 `play`** |
| `constant` | 否（规则） | Constant（持续能力） | **同形** AbilitySpecIr。*You get +N [skill]* → effects = `seq.effect.register` FoldStat（`lifetime` 见 §2.2 · `stat:skill_*` · MOD-Q-SKILL）；kind 驱动挂载策略（同 `play`→事件外壳）。**≠** Permanent 额外 slot Grant（01694；无 AbilitySpec）。锚 **01518** / **01533** / **12018** / **12046** |
| `skill` | **是（铸造）** | 技能卡投入后效果（*If this test is successful…* 等） | 规则书未给技能卡 ST.7 效果独立种名；投入进 `LIMBO/COMMITTED` 后挂 `(seq.skill_test.st_7_apply, resolve)`（或 ST.8 `after`，如 01553）；≠ `play` |
| `keyword` | 否（规则） | 关键词能力（如 `Uses (N ammo/charges/supplies/secrets)` 等） | 关键词是一类独立能力；`Uses` 挂进场 `(seq.zone.move, after, timing_word=after)` 放 token，不写为 `constant` |
| `revelation` | 否（规则） | 显现（Revelation） | hook `(seq.enter_hand, resolve)`；无 `timing_word`；弱点不是另一种显现 |

### 2.2 Constant 生效区 / lifetime（翻译硬门槛）

**默认**：持续能力只在 **场上** 生效 → Register / 能力挂载 **`lifetime: while_in_play`**（进场 ENTER_PLAY 武装，离场 LEAVE_PLAY 卸）。对照 [06 §3.2.6 能力表](../design/06-registration-buff-model.md)。

| 纸面 | IR lifetime | 武装时 zone |
|---|---|---|
| **默认**（无场外说明）· 资产/敌人/地点/密谋·场景 Constant | `while_in_play` | PLAY |
| 明文 **手牌** 生效（含隐秘牌上的 Constant） | `while_hidden_in_hand` / 手牌 lifetime | HAND |
| 明文 **弃牌堆** / 其它场外区生效 | 对应 zone lifetime（须卡面写明；禁默认） | 该区 |
| 明文 **牌库** 等 | 对应 lifetime（须卡面写明） | 该区 |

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

## 3. Hook：`(flow_id, slot)`

```text
AbilityHookIr {
  flow_id:      FlowId     // Catalog 命名流程 id；非空
  slot:         HookSlot   // 可听位置：simultaneous / resolve / after；或 ST 砖
  timing_word?: string     // 原时点用语；resolve 不写
}
```

JSON 字段名：`flow_id`（与样例一致；等同旧稿 `sequence_id`）。反序列化 **只认** `flow_id`；`sequence_id` 视为未知字段 → 拒绝（逼迁移）。

无时点的普通打出：效果体挂在装载帧 — 典型 hook=`(seq.ability.resolve, resolve)`（与触发能力共用外壳）。有时点的 Fast 打出（*Play after…*）则 `slot=after` 且 `timing_word=after`；kind 仍是 `play`。

### 3.1 `HookSlot`（封闭）

两类订阅身份共处同一枚举——**都是 L0 订阅身份**，不是 condition。IR 字段名仍是 `slot`。`slot` 只写可听位置；原时点用语写 `timing_word`。机器字面统一小写。

#### A. 信封可听位置（design/15 · 15b）

| `slot` | 可听位置 | 用途 |
|---|---|---|
| `simultaneous` | 同时 | `timing_word` 为 `would` / `when` / `if` / `at` / `the first time` |
| `resolve` | 结算 | 框架/显现/打出/行动效果体砖；不写 `timing_word` |
| `after` | 后 | `timing_word` 为 `after` |

对照表全文见 [15b-timing-word-priority.md](../design/15b-timing-word-priority.md)。同一可听位置内，能力/效果类型整体先于时点用语；类型不同时只比类型。显现优先级与 when 优先级是两维，禁止把 90 与 95 放进同一队列。装载器仍接受旧字面，折算结果相同。

#### B. 检定砖槽（Grimoire IV · design/04 API 名）

| IR 字面 | Grimoire | 对照现状 `StStep::as_str` | 备注 |
|---|---|---|---|
| `ST_1_BEGIN` | Begin | `ST_1_BEGIN` | |
| `ST_2_COMMIT` | Commit | `ST_2_COMMIT` | |
| `ST_3_REVEAL` | Reveal | `ST_3_REVEAL` | |
| `ST_4_SYMBOL` | Resolve chaos symbols | `ST_4_SYMBOL` | |
| `ST_5_CALCULATE` | Calculate | `ST_5_CALCULATE` | |
| **`ST_6_DETERMINE`** | **Determine success/failure** | 现状误名 `ST_6_RESOLVE_RESULT` | **IR 只认 DETERMINE**；runtime 映射见 §7 |
| `ST_7_APPLY` | Apply results | `ST_7_APPLY` | |
| `ST_8_END` | End | `ST_8_END` | |

**Joe / FAQ 1.7**：成功/失败类 *After*（reaction·Forced·timed Fast）订 **`(seq.skill_test.st_6_determine, after, timing_word=after)`** — 可拆 ST.6 信封；不是整段 `(seq.skill_test, after)`（≈ST.8），也不是砖槽 `ST_6_DETERMINE` / `ST_7_APPLY`。

**可拆检定信封**：`flow_id` 用**编号**步名 `st_1_begin` … `st_8_end`（常量 `SKILL_TEST_ST_N_*` / `SKILL_TEST_STEP_FLOWS`）；`run_linear_in_seq` 逐步 nest emit WHEN/AFTER。

本版 **不**开放任意字符串 brick id；新砖须先扩本枚举。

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
| **Val** | **读头 / 投影**（不是谓词） | `step` · `ref` · `proj` · `location_of` · `connecting_to` · `zone_of` · `char` · `count` · `mul` · `each_in` · `threat_area_of` · `memory` |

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
  | Step StepField           # … | subject | subject_kind（MoveFlow 主体类）| fail_by | succeed_by | cause_source | causing_flow | subjects（承伤腿**接收者**）| legs（AmountPlan 已分配腿：subject+种类+点数）| …
  | Causing { land: { flow_id }, step: StepField }  # 逆向 nest 最近匹配 land；读该帧字段
  | Proj { of: Val, field }  # field: card_type = **印刷** CardType（asset/event/…）；≠ subject_kind
  | LocationOf Val
  | ControllerOf Val         # 卡的控制器；you defeat 用
  | ZoneOf Val               # lit in_play | out_of_play（place_is_in_play）
  | Char { of: Val, name }   # clues | remaining_sanity
  | Count { set }            # investigators_in_game | cards_in_hand_of | matching{entity, at}；外层键已是 enemy/investigator 时 each_in 直接挂 at，不写 entity
  | Memory { key }
```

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
| `moved_card_is_enemy`（**卡**区划转移 / 印刷身份，如 `seq.zone.move`） | `Eq(Proj(Step(subject), card_type), Lit(enemy))` — 此处 `card_type` = 印刷类型 |
| `destination_is_controller_location` | `Eq(Step(destination), LocationOf(Ref(controller)))` |
| `destination_is_source_location` | `Eq(Step(destination), LocationOf(Ref(source)))` |
| `at_source_location` | `Eq(Step(location), LocationOf(Ref(source)))` |
| `subject_is_source` | `Eq(Step(subject), Ref(source))` |
| *you defeat*（01522 等） | `Eq(ControllerOf(Step(cause_source)), Ref(controller))` |
| *enemy attack deals damage to this card*（01521） | Cond：`All[ Includes(Step(subjects), Ref(source)), Eq(Step(causing_flow), Lit(seq.enemy.attack)), Cmp(Step(damage), Gt, Lit(0)) ]` — hook 在 `seq.effect.deal` WHEN。效果 *attacking enemy* → `kind: damage` + `target: { causing: { land: { flow_id: seq.enemy.attack }, step: subject } }`（最近祖先攻击信封；承受键只用 `target`） |
| *Play only during your turn* | `Eq(Ref(controller), Ref(active_investigator))` — **禁止** `always`；与 `play_form: fast_window` 并存 |
| `attack_target_is_controller` | `Eq(Step(target), Ref(controller))` |
| `attack_kind_is_phase` | `Eq(Step(attack_kind), Lit(phase))` |
| `enter_play` | `All[ Eq(ZoneOf(origin), out_of_play), Eq(ZoneOf(destination), in_play) ]`（可另加 subject=source） |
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
    "left": { "step": "succeed_by" },
    "op": "ge",
    "right": { "lit": 2 }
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
| `phase` / `boundary` | schema `StepField::Phase` / `Boundary`；`seq.framework.phase_boundary`（`phase` + `boundary`）与 `seq.framework.round_boundary`（仅 `boundary`；与阶段边界解耦，避免跳过阶段丢失一轮时点） |
| `token_modifier` | schema `StepField::TokenModifier`；ST.3 揭示混沌标记的数值修正值（01556 稳操胜券：`cmp(step.token_modifier, lt, 0)`） |
| `causing`（Val） | `{ "causing": { "land": { "flow_id" }, "step" } }`：从当前叶**逆向 nest**，**最近**匹配 `land.flow_id` 的场合信封（跳过纯效果/分配叶）上读 `step`。与 `cause_source` 实体链正交。01521 = land `seq.enemy.attack` + `subject`。见 [fp-causing-chain-design.md](../internal/fp-causing-chain-design.md) |
| `subjects`（承伤） | schema `StepField::Subjects`：当前伤/恐帧 **腿接收者集合**（可多；单目标则单元素）。**≠** `target`（deal 寻址方，常为调查员）。**≠** `subject`（单实体）。**≠** `legs`（带点数的已分配腿）。01521：`includes(subjects, source)` |
| `damage` / `horror`（本帧点数） | schema `StepField::Damage` / `Horror`：当前 `seq.effect.deal` 帧的伤害/恐惧**点数**。*受到伤害* → `cmp(step.damage, gt, 0)`；*受到恐惧* → `cmp(step.horror, gt, 0)`。伤+恐同帧时两者都可 > 0。**≠** `Char(horror)`（调查员已承恐惧） |
| `legs`（AmountPlan） | schema `StepField::Legs`：当前承伤帧 **已 Assign 腿**，每腿 `(subject, damage\|horror, amount)`。取消/改 ≤N **点**读此；**禁**用 `subjects` 冒充点数 |
| `subject_kind`（狭义移动） | schema `StepField::SubjectKind`：`seq.effect.move` 上 MoveFlow 主体类 `investigator\|enemy\|attachment\|marker`。**≠** 印刷 `proj(..., card_type)`。`step.subject` = 移动**实体**（GD 结果同字段；`entity_id` 同义）。席位 `data.seats` **不是**移动主体（仅经调查员卡 id 同键关联） |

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
  | Ask { ask_id, kind, candidates: CandidatesIr, bind_key, max_total?: i32, cont: EffIr }
  // `max_total`：`assign_amount` 点数上限（纸面 *up to N*）。Ask 约束份额；**不是** flow env。
  // 发起方结算 **only** on `flow` `seq.skill_test` 的 `inserts` (**ban** 其它 flow 的 inserts / nested `"st7"` / `env.st7_plan`)
  // Success / fail are **conditions** inside `in_st_7_batch`, not insert names.
CandidatesIr = Filter(CandidateFilter) | AnyOf [CandidateFilter] | Options [String]
// **禁**卡面私货 `candidates.assigned`。多目标 / `assign_amount` 与其它卡同形：结构化 filter。
CandidateFilter = { entity, at?: Val, in?: Val（成员 ∈ 集合）, zones?, exhausted?, traits?, keywords?, keyword_exclude?, owned_by?: Val（所有权）, controlled_by?: Val（动态控制）, … }
// entity ∈ enemy|investigator|location|card|**amount_leg**
// `amount_leg` = AmountPlan 已分配腿（subject + 种类 + **点数**），**不是**世界实体。
// `in`：候选 ∈ 求值集合。点数宇宙用 `{ "step": "legs" }`；**禁** `amount_leg` + `in: step.subjects`。
// 01684 = hook `seq.effect.deal` **WOULD** + `assign_amount` + Ask `max_total: 5` + filter `amount_leg`/`in: step.legs`/`controlled_by: controller`；份额由 AmountPlan Assign 确认。翻译只写 **`seq.effect.cancel_damage_horror`**（取消伤害/恐惧；≠ `seq.interrupt.cancel`）。handler 拆封为减少已分配点数；翻译层不写 reduce / inner。env：`amount_plan`、`bind_cancelled`。**禁** flow env `max_total`。腿读当前帧；**禁** `legs: {step: legs}`。
// traits 极性：["Arkham"] | { all } | { any } | { none:["Elite"] }
// *non-[[Elite]]* → traits:{ none:["Elite"] }；**禁** bool `elite`；**禁**平行 `trait_exclude` / `traits_any`
```

| 构造 | 对照 `eff::Eff` | 说明 |
|---|---|---|
| `Empty` | `Empty` | 框架完备空结算（CREATED 语义另议） |
| `Pass` | `Pass` | 无 CREATED |
| `Flow` | Catalog / 铸造 `seq.*` 引用 | `{ "flow": { "flow_id", "env" } }`；**单能力体无内禀 nest**；**禁** ST.7 槽。检定写 `{ "flow": { "flow_id": "seq.skill_test", "env", "inserts"? } }`；`skill` 只在 `env`；`inserts` 仅此 flow |
| `Repeat` | 按次重复 | `{ "repeat": { "times": { "step": "fail_by" }, "body": […] } }`；逐点 Ask 挂 `in_st_7_batch` 失败支 |
| `Seq` | 右结合结构序 | **禁止**顶替纸面 **And** / **Then** |
| `EffectBody` | 能力体根 | **一律数组** `[flow, …]`；单 flow = `[{flow}]`；**禁止**裸 flow / `{group}` |
| `SeqGroup` | Then/And 侧 | 单步裸 Eff；**仅**多步需要边界时用 `{ "group": […] }` |
| `Then` | 前后侧 + CREATED 门闩 | 例：`{ "then": { "before": {flow}, "then": {flow} } }`；**≠** `If.then` |
| `And` | 两侧 + After 整组优先 | 例：`{ "and": { "left": {flow}, "right": {flow} } }` |
| `If` | `If { pred, then, else }` | pred 用 `Cond`；求值只读世界 |
| `Ask` | `Ask { … }` | 结构化 `candidates`；**无**短语 `candidates_spec`；**无** `default_spec`。`assign_amount` 上限用 **`max_total`** |

### 5.0 §Then / §And（Grimoire 连接词 · 一等）

对齐 [硬规则 §1](fp-translation-hard-rules.md)。

**EffectBody（能力体 = flows 数组）**

单 flow 也是数组：

```json
[ { "flow": { "flow_id": "seq.draw.investigator", "env": { "amount": 1 } } } ]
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
- **隐式目标（21 §3.2）**：`test_kind` 为 `attack` / `investigation` / `evasion_attempt` 时，须外层 Ask（candidates + bind），并在 `env` 钉 `enemy` / `location`（`memory:picked_*`）；**不能漏**。**选取**在 **perform 该行动效果**时开始。**静默吃检定**（标示词仍在、正文吃掉默认尝试/检定）→ **无**该 Ask 管线；自动躲避同。发起仅检合法目标可否存在（有检定叶时）。
  - **candidates**：只 stamp 效果自身约束；最终选项仍走 U–S–N–V（冷漠等靠 V，不 stamp `exclude_aloof_unengaged`）。
  - **Evade 默认宇宙**（**仅** `evasion_attempt` Ask）：`engaged_with: controller`（仅交战敌人）；**不是**同地点全员。**Fold** 可扩展候选范围。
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
| 糖 `template: "draw"` | 须 `{ "flow": { "flow_id": "seq.draw.investigator", … } }` |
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

**Fold 量绑定**（`value_bind`）= 同一 QueryQty 消费者：Register `value` 只写 Int 或 Val；动态量写 `value_bind`（如 01687 `skill_agility`、01504 `horror`）。**禁** `"value": "agility"` / `"value": "horror_on_controller"`。

**扩表规则**：新卡需要新「叫得出来的量」→ 先查本表 → 无则扩一行（写清消费者 + 是否有 Fold 站）→ 再译卡。禁止 `env` 糖、禁止把查询量伪装成世界字段去真空改。

### 5.2 `Flow` `flow_id` 最小白名单（本版校验用）

装载器对 [`Flow`] 的 `flow_id` 做 **闭集检查**（可随 Catalog 增长扩表；未列 id → 拒绝）。**在白名单 ≠ 运行时 nest** — nest 相对父帧按 §5.0.1 / §4.0.5 判定：

| `flow_id` | 用途 |
|---|---|
| `seq.draw.investigator` | 抽玩家牌 |
| `seq.draw.investigator.d1_collect` … `d3_enter_hand` | 可拆调查员抽取步信封 |
| `seq.draw.encounter` | 抽遭遇 |
| `seq.draw.encounter.g1_draw` … `g4_resolve` | 可拆遭遇抽取步信封（遗留 unpack；抽出时 / 01565 不再订 `g1_draw`） |
| `seq.enter_hand` | 入手手续。抽出时 = simultaneous when，牌在过渡区。显现 = resolve。01565 hook `(seq.enter_hand, simultaneous, timing_word=when)` |
| `seq.effect.gain_resource` | 得资源（铸造） |
| `seq.ability.resolve` | 能力开火外壳（`ABILITY_RESOLVE_FLOW`） |
| `seq.effect.register` | Register（12126）。Constant *+N [skill]*（01518）→ **展开 FoldStat**：`lifetime:while_in_play`（§2.2）· `stat:skill_combat` · `op:add` · `value:N` · `bearer:controller`；查询站 **MOD-Q-SKILL**。装载器由 Fold 字段推导 Store `BuffSpec`（MODIFIER）。**禁** env `buff_type`（Store 判别，非卡面 IR）；**禁** factory template 糖；**禁**降成 grant 另案；**禁**省略在场 lifetime |
| `seq.skill_test` | 检定外层 nest（整段 ST.1–ST.8） |
| `seq.skill_test.st_1_begin` … `st_8_end` | 可拆 ST.1–ST.8 步信封（含 `st_6_determine`）；hook 可挂 `(st_*, WHEN\|AFTER)` |
| `seq.effect.place_clue` | 放线索 |
| `seq.zone.move` | 广义区划（威胁区安置等；进场过滤听此） |
| `seq.effect.discard_card` | 统一弃牌（弱点自弃） |
| `seq.effect.place_doom` | 放毁灭；`target: current_agenda`。**无** `may_advance`；**不**默认推进 |
| `seq.agenda.advance` | 密谋推进核：阈值检测，达标才推进（无授权门闩；IR **无** env）。卡文推进句用 **`Then(place_doom → agenda.advance)`**（01166 / 01513 / 12124） |
| `seq.effect.lose_resources` | 失去资源（效果叶；12128 fail-by） |
| `seq.effect.spend_resources` | **花费**资源信封（Pay / 「spend」；核仍 lose_resources） |
| `seq.effect.lose_action` | 失去行动（效果叶；12158） |
| `seq.effect.spend_action` | **花费**行动信封（perform / FAQ additional；**不是** Activate 通道 N action；核仍 lose_action） |
| `seq.effect.spend_token` | 花费 Uses/ammo… 信封 |
| `seq.action.fight` | Fight **行动外壳**（耗 action/AOO；RESOLVE 须 nest 结算件，≠ ability effects 黑盒） |
| `seq.effect.deal` | 造成伤害/恐惧。**任何**伤/恐都先 Assign 再 Apply。攻击对单一敌人、直接伤害，只是合法目标只有一个，仍走 Assign。env：**`kind`** `damage`\|`horror` + `amount`。承受形用 **`target`**（Val/ref/`memory:`/`causing`/`each_in`…）+ 可选 `direct`；**禁**与 `target` 并列 `investigator` / `enemy`。攻击结算形保留 `enemy` + `investigator`（无 `target`）。`each_in` 每个主体各吃满额并各自 Assign。01551 ST.7 攻击伤 **base**：攻击 *+N damage* → 先 `seq.effect.register` **展开** Fold（`lifetime:duration` · `duration:this_skill_test` · `plan_kind:attack_damage` · `op:add` · `value:N` · `apply_mode:consume_choose_one_leg`），再 deal `amount: 1`；**查询站** MOD-Q-ATTACK-DAMAGE @ ST.7 deal（`apply_folds`）。**禁** `seq.effect.take_damage` / `take_horror` / `deal.assignable`；**禁** factory `template: attack_damage_bonus_this_test`；**禁** deal `damage_bonus`；**禁**预加总字面；**禁** `buff_type` |
| `seq.effect.register`（shroud） | 地点 *−N shroud for this investigation*（01587）→ **`after_st_1_frame`** 展开 FoldStat（`stat:shroud` · `op:sub` · `value:N` · `duration:this_skill_test` · bearer=调查地点）；调查难度**绑定**有效 shroud（FAQ 1.38 动态跟踪；ST.6 锁定读取）；**禁** env `shroud_modifier`；**禁** `buff_type`；**禁**进 ST 前快照 |
| `seq.effect.heal` | 治疗伤/恐（12117） |
| `seq.effect.cancel_damage_horror` | 取消伤害/恐惧（01684 纸面 *Cancel ≤N*）。翻译只写此名。handler 拆封为减少**已分配**伤/恐点数；内部 reduce **不**进白名单。env：`amount_plan`、`bind_cancelled`。上限 N 在 Ask `max_total`，**不**在 flow env。腿读当前帧；**禁** `legs: {step: legs}`。**≠** `seq.interrupt.cancel`；**≠** IMPACT。0 点 → CREATED 0 |
| `seq.effect.move` | 狭义移动 / 移动到地点（12113/12116） |
| `seq.engage` | 交战核（12113 mode=effect） |
| `seq.effect.discover_clue` | 发现线索（12022） |
| `seq.enemy.attack` | 敌人攻击（12164 不能失去资源时） |
| `seq.effect.ready` | 重整（12009 不能放线索时） |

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

运行时计数在 Registration/Mount，**不**序列化进 IR。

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
{ "flow": { "flow_id": "seq.effect.spend_token", "env": { "token": "ammo", "amount": 1, "card": { "ref": "source" } } } }
{ "flow": { "flow_id": "seq.effect.spend_action", "env": { "amount": 1, "investigator": "controller" } } }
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
| `LimitIr` | `limit_remaining: i32` | IR 描述配额规则；剩余次数运行时 |
| `effect` Nest draw | `eff::draw_one_eff` / Catalog `seq.draw.investigator` | env `investigator=controller` 解析为具体 id |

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
    { "success": true },
    { "test_kind": "investigation" },
    {
      "cmp": {
        "left": { "step": "succeed_by" },
        "op": "ge",
        "right": { "lit": 2 }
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
    "flow_id": "seq.draw.investigator",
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
{ "once_per": "round" }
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
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "success": true,
    "test_kind": "investigation"
  },
  "limit": { "once_per": "round" },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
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
| hook 无糖 trigger | ✅ `(seq.skill_test.st_6_determine, after, timing_word=after)` |
| 成功在 condition | ✅ `success: true` |
| 调查 = test_kind 非行动 | ✅ `investigation`；未订 `seq.action.investigate` |
| ST.6 槽名 Determine | ✅ `ST_6_DETERMINE`；非 RESOLVE/APPLY |
| effects 为 flows 数组（单步 `[{flow}]`）；叶 Flow 已有 seq | ✅ `seq.draw.investigator` ∈ 白名单 |
| limit once/round | ✅ |
| 与旧印 Elder Sign | 正交：旧印成功抽牌+资源属 **ST.7** plan，不进本反应 IR |

### 9.4 树视图

```text
reaction:0
├─ kind:      reaction
├─ hook:      (seq.skill_test.st_6_determine, after, timing_word=after)
├─ condition: success ∧ test_kind=investigation
├─ limit:     once_per round
├─ costs:     []
└─ effect:    Nest seq.draw.investigator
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
| 2026-12-10 | 可拆抽牌步：`seq.draw.encounter.g1_draw` 等；01565 → `(g1_draw, simultaneous, timing_word=would)` |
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
| 2026-12-12 | **Constant *You get +N [skill]***：`ability_kind: constant` + `seq.effect.register` FoldStat `WHILE_IN_PLAY`（MOD-Q-SKILL）；锚 01518；≠ Permanent slot Grant |
| 2026-12-12 | **§2.2 Constant 生效区**：默认 `while_in_play`；仅卡面特说手牌/弃牌堆等场外区才换 lifetime；01518 肯定在场 |
| 2026-12-12 | **禁 `buff_type` env**：BuffType=Store 判别；卡面 Register 只展 FoldStat 字段；锚 01518 / 01587 / 01551 |
| 2026-12-12 | **禁 filter `elite` / `trait_exclude` / `traits_any`**：统一 `traits` 极性（`all`/`any`/`none`）；*non-[[Elite]]* → `{ none:["Elite"] }`；锚 01576 |
| 2026-12-12 | **`StepField::causing_flow`**：多跳溯源命名手续；01521 + `causing_flow=seq.enemy.attack`（禁仅 cause 卡种） |
| 2026-12-12 | **`includes` + `step.subjects`**：承伤多腿；01521 = `includes(subjects,source)` ∧ `causing_flow`；**禁** `eq(target,source)` |
| 2026-12-14 | **`seq.effect.evade` env.enemy**：禁 `target`；01578 静默全体=`each_in{at:location_of(controller)}`（无 Ask；engaged 宇宙仅 evasion_attempt） |
| 2026-12-15 | **01156**：`(seq.framework.phase_boundary, simultaneous, timing_word=when)` + Cond `phase=upkeep∧boundary=ends∧clues<2×PI`；`StepField::{Phase,Boundary}` · `Val::Mul` |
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
| 2026-12-15 | **`seq.framework.round_boundary` + 条件审计收口**：新增独立轮次边界（解耦阶段跳过），迁 01156/01107/01165/01179；新增 `StepField::TokenModifier`、`CharName::{Resources,Horror}`、`SetSpec::Matching(CandidateFilter)`、`CandidateFilter::{card_code,no_enemies,max_remaining_sanity}`；补全 27 张卡的时点钩子、条件与 `If` 分支 |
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
