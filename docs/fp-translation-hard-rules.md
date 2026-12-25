# FP 卡面转译硬规则（用户已钉 · 须遵守）

翻译 / 审 IR 前自检；**任一违反 = 未完成**。  
形与细则镜像：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) §5.0 / §5.0.1。

## 0. 初版禁糖（硬）
- **时点字段（2026-12-23）**：`hook.slot` / compiled `phase` 只写可听位置 `simultaneous` / `resolve` / `after`。原用语写 `timing_word`：`would` / `when` / `if` / `at` / `after` / `the first time`。`would` / `when` / `if` / `at` / `the first time` 的 slot 是 `simultaneous`；`after` 的 slot 是 `after`；打出、显现、行动效果体的 slot 是 `resolve`。大小写统一小写。对照表：`docs/design/15b-timing-word-priority.md`。
- **显现入口（2026-12-23）**：遭遇显现与玩家/弱点显现共用 `seq.enter_hand`。抽牌默认入手：`seq.draw` 把牌进过渡区后自己调用入手，加入手牌是抽牌的一部分；显现于入手完成前；显现或 G4 可改道。抽牌未改道留在手牌。调用方只写 `seq.draw`。hook `(seq.enter_hand, resolve)`，无 `timing_word`。弱点不是另一种显现。入手显现走 `seq.enter_hand`。
- **抽取 / 抽出（2026-12-23）**：**抽取 = draw**，整条抽取流程开始，牌还在牌库。**抽出 = draw out**，牌在过渡区。效果句「抽取 N 张 / Draw N」保留抽取。印刷 *when you draw* 若指牌已离开牌库，个人版钉 **抽出 / draw out**。抽出时 hook `(seq.enter_hand, simultaneous, timing_word=when)`。已译锚 **01565** 个人版已改为 *when you draw out* /「在你抽出…时」。未译卡不新开。禁止再订已退役的遭遇抽牌子步。抽出挂 `(seq.draw, step: draw_out)`。
- **优先级比较（2026-12-23）**：同一可听位置内，能力/效果类型整体先于时点用语。时点用语不得越过更高类型。显现优先级与 when 优先级是两维，禁止把显现 90 与 when 95 放进同一队列排序。
- **集合实体（2026-12-23）**：外层键已是 `enemy` 或 `investigator` 时，集合不写 `"entity"`，地点过滤直接挂在 `each_in` 上。其它座位（`target` / `bearer` / `card` / `controlled_by` / `count.set` / Ask `filter`）仍写 `matching.entity`。删除 `exclude_massive`；默认包含庞大。规则或卡面明确排除时用 `keyword_exclude: ["massive"]`。
- **At the end of the round**（01156）：hook=`(seq.upkeep, simultaneous, timing_word=at)`；Cond 钉 `boundary=ends` + 线索 &lt; 2×调查员数。**禁** `seq.perform` `after` 冒充。

**第一遍转译不要写糖。** 能拆成 Val / CandidateFilter / 显式字段的，一律展尽。

| 禁（糖） | 要（展尽） |
|---|---|
| `controller_location` 等 env 短语 | `location_of` / `each_in` / `threat_area_of` Val |
| `candidates_spec: "enemy_at:…"` 短语 DSL | 独立 `Candidates`：`{ "candidates": { "bind_key", "filter": { entity, at: Val, … } } }` 或 `{ options: […] }`。**禁**把 filter 嵌进 Ask |
| Ask `default_spec` / first_viable | **删**；Gate/PI 管逾期默认 |
| filter `elite: false/true` / `trait_exclude` / `traits_any` | 统一 `traits` 极性：`["X"]`=`all`；`{ "any":[…] }`；`{ "none":["Elite"] }`；**禁** bool `elite` 与平行 exclude/any 字段 |
| `destination_is_controller_location` flat bool | `Eq(Step, LocationOf(Ref))` |
| preset / 宏原子吞多步 | 逐步 PI + flow / nest |
| `env.st7_plan` / 嵌套 `"st7": {…}` / `flow.apply` / 成败槽名 / 旧步槽 `begin`·`determine`·`apply`·`after` / 旧构造 `skill_test` | `flow` `seq.skill_test` 的 `inserts`；成败写在 `in_st_7_batch` 的 `if success` |
| 独立 `CostIr` / 通道印刷资源/`[action]` 塞进 costs / `lose_*` 顶替 spend | perform 冒号费 = 与 effects 同构的 `spend_*`/exhaust/discard Pay settle |
| **CondFlat 多键检定糖**（同对象塞 `success`+`test_kind`+…） | **优先**单键 tagged（`{ "success": true }`）或显式 `all` / `cmp`；schema **保留** CondFlat+normalize，**转译少用** |
| **`succeed_by_at_least` / `fail_by_at_least` 标签糖** | **优先**显式 `cmp`：`{ "cmp": { "left": { "step": "succeed_by" }, "op": "ge", "right": { "lit": n } } }`（fail_by 同理 `step:fail_by`）；schema **保留** `SucceedByAtLeast`/`FailByAtLeast`+Flat normalize，**转译少用** |

**CondFlat / 检定阈值糖政策（已钉）**：schema / normalize **不删** CondFlat 与 `succeed_by_at_least`/`fail_by_at_least` 标签；装载仍合法。转译实践：**少用糖**——优先 tagged 原子 / 显式 `cmp` / `all`。**等测试验证后再考虑用糖缩短 IR 文本**；在此之前不要为了短而写 Flat 或多键/`*_at_least` 标签。

编译期若仍见短语 DSL → **装载失败**，不算译完。

## 1. Grimoire 连接词是一等 IR

| 纸面 | IR | 禁止 |
|---|---|---|
| **Then,** | `Then { before: SeqGroup, then: SeqGroup }` | 用 `Seq` / 数组 / `If created` 冒充；单步侧再套 `{group:[flow]}` |
| **And** | `And { left: SeqGroup, right: SeqGroup }` | 用裸 `Seq` 顶替；单步侧再套 `{group:[flow]}` |

**effects 形**：效果是 **flow 的组合**，**一律 JSON 数组**——单 flow 也是 `[{ "flow": … }]`。禁止裸单个 flow 对象当 `effects`；禁止再用 `{ "group": […] }` 包每个 flow。`group` 只在 And/Then 某一侧需要显式序列组边界时用。

**Then 细则**

1. `before`/`then` 各是序列组：与 effect 同形，**一律列表**（单步 len=1）。
2. **前面的侧无法被 After 嵌套**：before 闭合；其 After 不得嵌进/打断 before；后侧相对那些 After 优先。
3. 仅 `before` **成功结算**（CREATED≥1）才跑 `then`。

多段 Then 右结合嵌套，勿用数组冒充 Then。

**And 细则**

1. `left`/`right` 各是序列组（一律列表，含单步）。
2. 各侧尽量结算（无侧间 CREATED 门闩）；两侧跑完再 flush After。

## 2. 卡面叶写 `flow`；nest 不进 AbilitySpec

单条能力本身**没有** nest。nest 是相对**父帧 / 时点**的运行时关系（§4.0.5），在**装载/执行**时判定——**禁止**在 `AbilitySpec.effects` 里写 `nest` / `inline`。

| 普通手续叶 | `{ "flow": { "flow_id", "env" } }` — **无** ST.7 槽；**无** `inserts` |
| 检定结算叶 | `{ "flow": { "flow_id": "seq.skill_test", "env", "inserts"? } }` — 检定就是这条命名流程；`skill` 只在 `env` |
| 运行时 | 对照父帧：打开 Would/When/After → nest 子帧；否则同帧解释。卡面不写 nest / inline |
| 拼装点 | `inserts.at` 闭集：`after_st_1_frame`（ST.1 帧已在、ST.2 前）· `after_st_6_after_window`（ST.6 已锁定且 AFTER 窗已关、ST.7 前）· `in_st_7_batch`（ST.7 批次）· `before_st_8`（ST.7 与反击/警戒后、ST.8 前） |
| ST.7 | **仅** `in_st_7_batch`；成败是体内 `if success`；**禁** `flow.apply` / 成败槽名；**禁**旧构造 `{ "skill_test": { … } }`；**禁**嵌套 `"st7"` / `env.st7_plan`；**禁**把 `inserts` 写在其它 `flow` 上 |
| 检定键形 | 与其它 `flow` 同构：`flow_id` + `env`，发起方正文另写 `inserts`。投入、揭示、ST.6 锁定与响应窗、ST.8 不写进卡面 |
| THIS_SKILL_TEST | 开检定后就要生效的 Fold（技能值 / shroud）挂 `after_st_1_frame`；**禁**先验 Seq sibling。依赖 ST.6 差值、须在 ST.7 deal 前生效的 Fold（01688）留在 `in_st_7_batch` |
| ST.6 差值 | *succeed by* / *fail by* 只读 ST.6 已锁定的 `succeed_by` / `fail_by` → `after_st_6_after_window`。**禁**把这类句子写成 `before_st_8`。锚 01687 |
| 纸面 after | *after this test / attack resolves* → `before_st_8` |
| shroud −N | 展开 Register FoldStat（`stat:shroud` · `op:sub` · `value:N` · `duration:this_skill_test`）挂 `after_st_1_frame`；**禁** env `shroud_modifier`；**禁** `buff_type` |
| Constant *+N [skill]* | 展开 Register FoldStat（`lifetime:while_in_play` · `stat:skill_*` · `op`/`value` · `bearer`）；**禁** `buff_type`（Store BuffType≠卡面 IR） |
| 常用查询量 | **QueryQty 白名单**（§5.1.1）：跨难度 / 费用 / 量 / Cond / ST.5；白名单增长。≠ MOD-Q 站（Fold 何时 compute）。禁卡面私货查询 id。见 [fp-ability-ir-schema §5.1.1](fp-ability-ir-schema.md) |
| 检定难度 | **绑定 = QueryQty id**（FAQ 1.38）。常见：`shroud` / `enemy_fight` / `enemy_evade` / `hand_count` / `literal`。禁发起钉死整数；**ST.6** 锁定读取。引擎：`difficulty_bind` + `resolve_difficulty`。见 [04 §3.6.1](../design/04-skill-test-engine.md) |
| Fold 动态量 | Register **`value` 只写 Int / Val**。动态读数用 **`value_bind`**（QueryQty，同 `difficulty_bind`）。禁 `"value": "agility"` / `"horror_on_controller"`；引擎不得把这类字符串当金额。锚 01687 / 01504 |
| 隐式目标 | `attack` / `investigation` / `evasion_attempt` → 独立 `Candidates`（filter+bind）+ 确认 + `env.enemy`/`location`；**不能漏**（21 §3.2）；不 stamp `role` / `exclude_aloof_unengaged`。候选不写进 Ask |
| Evade 候选 | **仅** `evasion_attempt`：默认 `engaged_with: controller`（仅交战）；**Fold** 可扩范围；禁默认同地点全员。**不**套到自动躲避 / 静默 REPLACE |
| 自动躲避目标 | `seq.effect.evade` 钉 **`env.enemy`**（对齐 `enemy_id`；**禁** `env.target`）。单敌=`memory:`/`ref`；*all enemies at your location*（01578）=`each_in{at:location_of(controller)}`（21 §3.1.4 非 choose；无 Ask）。同地点含威胁区交战敌（先取敌人集合再按地点过滤） |
| 隐式目标何时 | **选取**在 **perform 对应行动效果**时开始（候选块挂在该结算叶上）；发起仅检「能否有合法目标」；**非**悬空的先验步骤 |
| 静默吃检定 | 带行动标示但正文**静默吃掉**默认检定/尝试的能力 → **无**该隐式目标流程（无 `attack`/`investigation`/`evasion_attempt` 叶则无 Ask `implicit_*`）；01578 属此（`action_type:evade` + 仅 automatic `enemy:each_in`） |
| `fail_by` / `succeed_by` | **有意义时 ≥ 0**（成功 `fail_by=0`；禁负）。**自动失败**＝技能视为 0，`fail_by` 仍有意义。**只改成败、不改技能值** → `fail_by` **无意义**（禁用难度/0 冒充）。**不**开 IR 下限字段；*fail by X or less*（01579）=`success:false` ∧ `fail_by ≤ X`（依赖有意义的差值；**禁止**叠 `fail_by ≥ 1` 当地板）。`fail_by_at_least` 只校验阈值 **n≥1** |

Catalog 有条目 ≠ 必须 nest。Ask/PI ≠ nest。  
`Seq` 仅非连接词结构序，**不是** And/Then 替身。

## 3. 其它已钉（摘要）

- 卡面正文一律能力；`play` ∈ AbilityKind。
- **Constant 生效区（硬）**：**默认在场上** → Register / 挂载 **`lifetime: while_in_play`**（ENTER_PLAY 武装 · LEAVE_PLAY 卸）。**仅**卡面特说场外区（手牌 / 弃牌堆 / …）才换对应 lifetime。*You get +N [skill]* 资产（**01518**）→ **肯定在场**，必须写 `while_in_play`。见 schema §2.2 · design/06 §3.2.6。
- **禁 `buff_type`（硬）**：`BuffType`（MODIFIER/RESTRICTION/LISTENER）是 Store 载荷判别，**不是**卡面 IR 字段。Register 只展 FoldStat（`stat`/`plan_kind`/`op`/`value`/`lifetime`…）；装载再映射 `BuffSpec`。
- 非 Fast 的 1 action ∉ costs（属 Play 通道）。
- 印刷 **Fast.** → AbilitySpec **`play_form: "fast_window"`**（无时点）或 **`"fast_timing"`**（hook 时点）；kind 仍 `play`；禁止只写在标题/注释。ArkhamDB `[fast]` 免费触发 ≠ 本字段（用 `free`）。
- *Play only during your turn* → Cond **`Eq(controller, active_investigator)`**；禁止 `always`。（玩家牌；地点见下条。）
- **地点 / 无控制者冒险卡（硬）**：卡本身 **无** controller。地点指称用 **`source`** / `location_of(source)`。正文 *you* = **`triggerer`**（触发该能力的调查员：Activate / 反应 / Forced / 免费等同理）——**禁止** `controller`；**禁止**笼统写 `active_investigator` 顶替 *you*（仅当 Cond 需要「在你的回合」才与 triggerer 并列，如 `Eq(triggerer, active_investigator)`）。进场 Forced 等可用更具体步指称（如 `mover`）。
- **硬裁决**：纸面 ***After*** you fail/succeed a skill test… = **检定第六步**。检定信封**可拆** → hook **`(seq.skill_test, step: determine_success, after, timing_word=after)`**（Joe / 01533 / 01575 / 01579 / Sticky Fingers 等同形；含 timed Fast 与 reaction·Forced）。  
  - *you fail/succeed* → `performing_is:controller` + `success`（玩家牌）。  
  - **保留** `slot=after` 与 `timing_word=after`；钩钉 `(seq.skill_test, step: determine_success)`。  
  - **禁止** `(seq.skill_test, after, timing_word=after)`（整段收尾 ≈ 检定结束）。  
  - **禁止**步号 `ST_6_DETERMINE` 或 `seq.skill_test.st_*`。  
  - **内核**：检定游标指向具名步；揭示 / 放回钩 `seq.chaos.reveal` · `seq.chaos.return`。
- **战斗 / 攻击 / 武力（简中）**：**Fight=战斗**（行动类型）；**Attack=攻击**（敌人攻击 / *this attack*）；**Combat=武力**（技能 `[combat]`，对齐意志/智慧/敏捷）。禁混用。
- **取消攻击**：*Cancel that attack*（Dodge / Counterattack 等）→ hook **`(seq.enemy.attack, simultaneous, timing_word=would)`**（个人版 *would attack*；订同时拍）。
- **取消显现（抽遭遇）**：*Cancel that card's revelation*（Ward 01565 等）→ hook **`(seq.enter_hand, simultaneous, timing_word=when)`**（印刷 *Play when you draw…*；个人版 *when you draw out* /「抽出时」，牌在过渡区）。显现仍订同一条 `seq.enter_hand` 的 `resolve`。**禁止**再订已退役的遭遇抽牌子步；**禁止**按来源另开抽牌序列。抽出挂 `(seq.draw, step: draw_out)`。  
  - **内核**：抽遭遇收进过渡区后 nest `seq.enter_hand`；同时拍 = 抽出时。
- **Action 是能力属性**：粗体指示符（Fight./Evade./Investigate. 等）与能力来源（如 Activate）**赋行动类型**；**不**产生固定 `seq.initiation` flow。AbilitySpec **译原生效果**。  
  - **模式**：`action_type` ← 指示符和/或来源（属性；非 effects 挂壳）；`effects` ← 能力实际结算。  
  - **perform（已裁决）**：**整条**带 `action_type` 的能力结算（一次发起 → 一次 perform）。**必然不花行动**（通道 / `[action]` 在发起）。Ammo/exhaust 等 = perform **自带**额外费。  
  - **禁止双重标签**：effects 里多段攻击结算 **不得**再叫 perform。One-Two = **一次** perform，effects 内 **两段攻击结算**。**禁止**用 `seq.initiation` 外壳冒充结算件。  
  - **基本行动外壳须拆**：`seq.initiation/evade/investigate` 只做耗 action/AOO；RESOLVE nest `seq.skill_test` + ST.7 → `seq.effect.deal` / `evade` / `discover_clue`（对齐 draw→seq.draw）。  
  - **take ≠ 免行动**：FAQ *take an action* = **临时给行动再立刻花掉**；**不**等于 waive `[action]`。  
  - **Flurry NEST ≠ 内联攻击**：*take … fight action* = 完整发起资产 Fight 能力；*without paying its [action] cost* = **卡文特写**免费用，≠ take 语义。不是同 perform 里再塞一段攻击结算。  
  - **例**：01551 → 类型 战斗；effects = 展开 Register Fold（`plan_kind:attack_damage` · `op:add` · `value:2` · `duration:this_skill_test`…）→ **`flow` `seq.skill_test`** → ST.7 deal **base** 1（MOD-Q-ATTACK-DAMAGE @ deal；**禁** factory template 糖 / deal.`damage_bonus` / 预加总×3 / `seq.initiation` / `flow.on_success`）。**检定本身不是 Fold**；技能值 +N = MOD-Q-SKILL @ ST.5。01578 → Evade + `seq.effect.evade` automatic。01516 → register Fold(+1) → `flow` `seq.skill_test` + deal base 1 + ammo。  
  - **禁「战斗尝试」**：有名产物 → **攻击（Attack）**。
- **For each / for every（FAQ 2.23）**：能同时算出并一次结算的 for-each → **合并**成单次效果，量用 Val（例：`amount: { "step": "fail_by" }`），挂 `in_st_7_batch` 失败支。**禁止**拆成逐点 `repeat` + `amount: 1` 让引擎暗乘（看不出合并）。需逐点选择/多步依赖的（choice per point）→ `in_st_7_batch` 失败支 `repeat` + `times: { "step": "fail_by" }`。例：01162/01163 合并；01158 / 12126/12128 逐点 Ask。`step:fail_by` **继承域非负**（无下限字段）。
- **放置毁灭 ≠ 默认推进（已裁决）**：`transfer_marker:doom` **无** `may_advance` env（禁糖）。卡文 *can cause … to advance* → **`Then`**：`before`=place@`current_agenda`，`then`=`seq.advance`（CREATED≥1 才跑；只做阈值；IR 不写 `source`/`explicit`）。放置失败不检测。例：01166 / 01513 / 12124。
- Cond 可组合 Val/Proj/Eq/Cmp；禁短语 flat bool。检定 Cond：**保留** CondFlat / `*_at_least` 机器；转译优先显式 `cmp`（`step.succeed_by`/`fail_by` + `ge`）与 `all`（见 §0）；**不要**为短而写 `{ "succeed_by_at_least": n }`。
- ***controlled by an investigator at your location***（01526 等）：候选须显式 **`controlled_by: each_in{matching{entity:investigator, at:location_of(controller)}}`**（动态 **控制**轴；可用 `controller_of` 读头在 Cond 里比）。**禁止**用 **`owned_by`**（牌组/弱点 **所有权**）冒充控制。**禁止**只用 `at: location_of(controller)`——在场地点 ≠ 必有玩家控制器。`own ≠ control`。GD 运行时：`AbilityVal` 求 `controller_of` / 集合；`CandidateEnumerator` 按 **`controller_id`** 过滤（空控制者剔除）。
- ***you defeat***：Cond `eq[controller_of(step:cause_source), ref:controller]`。GD：`AbilityCond` + COLLECT L3 `SequenceHandler.ir_condition`（step 字段来自 TC/app payload）。
- ***take control***：效果 nest **`seq.effect.take_control`**（只改 `controller_id`，不改 `owner_id`）；冒险控制哨兵 `encounter`/`scenario`（或空）≠ 玩家。
- **IR 装载**：`AbilitySpecIrLoader` 把 `ability_spec_ir` 装成 Descriptor（hook→match_kind、cond→`ir_condition`、`Candidates` filter→SelectionSpec；Ask 只确认，不带 filter）；`install_card` / 入手 timed Fast 自动装。
- **`seq.effect.move` 主体类 ≠ 印刷 `card_type`**：筛调查员/敌人/附属/标记移动用 `eq(step.subject_kind, lit …)`（闭集对齐 MoveFlow `SUBJECT_*`）。**禁止** `proj(step.subject, card_type)` 冒充主体类。`card_type` **只**表印刷类型（asset/event/skill/treachery/enemy/location/investigator…；区划转移卡身份等仍可用）。**GD↔IR 对齐**：`subject_kind`=类；`subject`/`entity_id`=移动**实体**（同义）；**禁止**再用 GD `subject` 表示类。**禁止**把 `data.seats` 席位当移动主体（席位仅经调查员卡 id 与实体同键关联）。
- **伤害/恐惧一律 Assign**：卡面效果与 hook 只写 **`seq.effect.deal`**。攻击对单一敌人、直接伤害，合法目标只有一个，仍走 Assign。**禁** `seq.effect.take_damage` / `take_horror` / `deal.assignable`。
- **承伤钩「敌人攻击造成」**（01521）：hook 在 `seq.effect.deal` WHEN；Cond = `includes(step.subjects, ref.source)` ∧ `eq(step.causing_flow, lit seq.enemy.attack)` ∧ `cmp(step.damage, gt, 0)`。承伤帧可多腿（调查员+支援同包），**禁止** `eq(target, source)`（`target` 是 deal 寻址方）。**禁止**只用 `proj(cause_source, card_type)=enemy` 顶替「敌人攻击」；Aquinnah 等直接挂 `seq.enemy.attack` 的不在此列。`subjects`（腿集合）**≠** `subject`（单实体）。
  - *the attacking enemy* = 逆向 nest 溯源链上 **最近** `land.flow_id` 匹配的场合信封的 `subject`（默认跳过纯效果/分配叶），**不是**承伤叶「当前帧」浮动字段。
  - 效果 env：**`kind: damage`** + **`target: { "causing": { "land": { "flow_id": "seq.enemy.attack" }, "step": "subject" } }`**（承受键统一 `target`；`Val::Causing` 与 `cause_source` 实体链正交）。Cond 资格仍可保留 `eq(causing_flow, seq.enemy.attack)` + `includes(subjects,source)`。
  - **承受形 `seq.effect.deal` env**：`kind` + **`target`**；**禁**与 `target` 并列 `investigator` / `enemy`。攻击结算形保留 `enemy` + `investigator`。*受到恐惧* hook 另加 `cmp(step.horror, gt, 0)`。
  - 额外溯源过滤（depth / same-deal / card）**仅**歧义时再白名单增长。见 [fp-causing-chain-design.md](../internal/fp-causing-chain-design.md)。
  - **禁止**写成 `{ "step": "attacker" }` / `{ "step": "cause_source" }` / 座位字面 `attack_subject` / 无 `land` 的隐式 Causing。
  - 直接挂在 `seq.enemy.attack` 上的能力（Aquinnah / Counterattack）：当前帧即攻击帧 → 可用 `{ "step": "subject" }`（不必 Causing）。
- **效果指代与溯源链条（通用四档口诀，禁发明一次性指代词）**：
  - 1）**同能力跨步骤**（`ask` → `cont`、`look_at` → `if`）：用 `{"memory": {"key": "..."}}`（或 `memory:...`）。
  - 2）**当前挂钩帧上的实体**（如 `seq.effect.move` 移动者、`seq.enemy.attack` 攻击者/目标、ST.3 揭示标记、抽出时抽到的卡）：直接用 `{"step": "subject"}` / `{"step": "target"}` 等通用 `Val::Step`；**禁止**发明 `"mover"`、`"step_subject"`、`"attack_subject"` 等一次性字面量。
  - 3）**跨出当前效果叶，读上层场合帧**：用 `{"causing": {"land": {"flow_id": "..."}, "step": "..."}}`（场合轴，与 `cause_source` 归因轴正交）。
  - 4）**问因果归属（是谁干的 / 什么牌造成的）**：用 `{"step": "cause_source"}`（配合 `controller_of` / `proj`）；多跳归因由运行时回溯，IR 不写特判。
  - **集合指代**：用 `{"each_in": ...}`。外层键已是 `enemy` / `investigator` 时过滤直接挂在集合上；其它座位用 `SetSpec::Matching(CandidateFilter)`。**禁止** `"all_enemies"` 等短语字面量。
  - **延续原链 vs 另起新链**：伤害分摊/替代承伤延续原 `causing` 与 `cause_source`；触发出的新能力（如看门狗反伤）另起新 `cause_source` 且不继承原 `seq.enemy.attack`。
- **通道费 vs perform（硬）**：
  - **打出印刷资源费** = `PLAY_CARD` 通道 FoldCost → **不进** AbilitySpec。
  - **激活印刷行动费**（`[action]` / `[action][action]` / N actions）= Activate 通道固定费 FoldCost → **不进** AbilitySpec（与单行动同列）。
  - AbilitySpec 只编 **perform**（能力文本冒号后）：冒号附加费（exhaust / spend uses / discard self / FAQ *additional cost to play* action / 能力正文 spend N resources…）= perform **自身**额外费 + 效果体；**≠** 花行动。
  - `costs` **禁止**塞印刷 `spend_resources`（play）或通道 `spend_action`×N（action，含 2+）。
  - 免费触发/反应的冒号前/冒号费用（exhaust 等）→ 进 `costs`。
- **费用 = 效果同构 settle**：无独立 `CostIr` AST。`costs` = perform **Pay** 挂载（Pay→AOO→Resolve），载荷与 `effects` 同形。
- **花费落在搬标记**：perform 花费与失去同核，场合在付费。弹药 / 充能 / 资源 / 行动写 `transfer_marker`。卡面效果「失去资源」仍走命名 `seq.effect.lose_resources`。横置 / 弃置冒号费仍是 `seq.effect.exhaust` / `seq.effect.discard_card`。Register 写原语 `register`，不铸 `seq.effect.register`。
- **候选与问询分开（硬）**：卡牌、关键词和框架规则只写候选集。询问走既有确认：Ask 只因可能多目标；零候选 dry-run 失败；恰一候选自动确认并绑定 `memory`。**禁**把 candidate filter / `any_of` / `options` 嵌进 Ask。
- `Candidates`：`bind_key` + **结构化** spec（filter / any_of / options）。只算集合；不写 Ask、自动确认或 dry-run。`candidates` = 效果自身约束；最终选项走 U–S–N–V。
- Ask：`kind` + bind/cont；**无** `candidates`；**无** `candidates_spec` / `default_spec` / `role` / 卡面私货 **`assigned`**。`bind_key` 对齐前一条 `Candidates`。`assign_amount` 的纸面 *up to N* 写 Ask **`max_total`**，不写 flow env。
- **多目标 PI / `assign_amount`（通用）**：与 Uptown / Southside / Bank Job 同形——先写 `Candidates`（`assign_amount` 宇宙：`CandidateFilter`，可 `any_of`），再确认份额。动态宇宙用通用 **`in: Val`**（候选 ∈ 集合）。对**已分配点数**选额：`entity: amount_leg` + `in: { step: legs }`（AmountPlan 已 Assign 腿 = subject + 种类 + **点数**）。**`subjects` = 接收者，≠ 点数**。份额由运行时 **AmountPlan Assign** 确认（prefs：Assign≠settle），不另开 `candidates.assigned`。
- ***Cancel up to N damage and/or horror***（01684）：hook **`seq.effect.deal` `simultaneous` / `timing_word=when`**（印刷 *Play when you would take…*；订同时拍，Assign 之后、Apply 之前）。伤/恐 **Assign PI 不挂时点**。先写 `Candidates`：**`filter: { entity: amount_leg, in: { step: legs }, controlled_by: { ref: controller } }`**（本包已分配伤/恐**点数**；FAQ 2.12 *dealt to you* 含你控制的支援）。确认 = 通用 `assign_amount`。翻译命名流程 **`seq.effect.cancel_damage_horror`**（取消伤害/恐惧）。Ask `cont` **只写这一条**；**禁**翻译层写 `seq.effect.reduce` / `inner` 拆封。handler 实现里拆封为减少已分配伤/恐点数。**不是** `seq.interrupt.cancel`，**不是** IMPACT。纸面 *up to N* 写 Ask **`max_total: N`**（01684 = 5），**禁** flow env `max_total`。env **只**留 `amount_plan: memory:cancel_shares`、`bind_cancelled: cancelled_amount`。流程读份额并减少；上限由 Ask 约束。腿由流程从当前帧已分配腿读取；**禁** `legs: {step: legs}`。纸面 **Then** 仅获资源（`memory:cancelled_amount`）；**0 点不结算**。同时拍打开前 `step.legs` 必须可读。**禁** `take_damage` / `take_horror` 单钩；**禁** `candidates.assigned`；**禁** `in: step.subjects` 冒充点数宇宙；**禁** `target_kind: damage_and_horror` / `target: controller`。
- **地点图算子（闭集）**：`connecting_to`（一跳）· `connected_to`（有限路径）· `shortest_distance`（路长）· `nearest_by_path_from`（按该距离的最近集）· `shortest_distance_eq` · `sub`。巡逻一步 = 候选连接当前地点 ∧ 与已选目标联通 ∧ 距离恰等于当前最短距 − 1。猎手一步按原语逐步算：调查员地点 → `nearest_by_path_from` → 仅最近相关地点多于一处时猎物收窄 → 一步三条件。中间集合是 `Query`，不是候选。**禁**吞掉逐步计算的一趟算子。**禁** `unique`（恰一成员自动确认 + `memory`）。**禁**自造 `blocked_move`。单向、阻挡、不在场、无限距哨兵未裁决，见 [fp-location-graph-operators.md](fp-location-graph-operators.md)。
- **中间集合是查询**：`Query` 求值 Val 并绑定 `memory`。**不是什么查询都走 `Candidates`**。只有最终要确认的目的地才写候选。
- **本阶段翻译是原语层伪代码**：能拆成已有 Val / CandidateFilter 的，一律展尽。`Query` 绑定中间集合；中间集合不 Ask。既有确认只作用于最终多目标集合。
- 基线：Revised Core（rcore + core_encounter），非 core_2026。

## 4. 工作方式

转译前读本文件 + schema §5；**每批前审计已译 IR**（纸面 Then/And ↔ IR；叶只有 `flow`；候选在独立 `Candidates`；Ask 无 filter、无短语 DSL）。不确定先查 Grimoire/FAQ。
