# FP 翻译 · 文本 IR 版

> **地位**：规则翻译与卡牌翻译的首选书写形。JSON 只作装载形。  
> **语言**：[fp-ability-ir-text.md](fp-ability-ir-text.md) · **装载 schema**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md)  
> **对照活文档**：JSON 短 IR 仍留在框架 / 关键词 / Revised Core 译文里，供逐条核对。本版不新开未译卡。

按 2026-12-24 偏好：翻译首选书写形是文本 IR；JSON 只作装载形。

## 书写形

| 范围 | 文本 IR | 条数 |
|---|---|---|
| 框架规则 | [fp-framework-rules-ir.md](fp-framework-rules-ir.md) | 80 单元 |
| 关键词能力组 | [fp-keyword-ir.md](fp-keyword-ir.md) | 32 条 |
| 指令 | [fp-instruction-ir.md](fp-instruction-ir.md) | 2 条全局挂载 · 生成指示按卡挂改道 |
| Revised Core 卡牌 | [fp-cards-ir.md](fp-cards-ir.md) | 301 条 AbilitySpecIr · 183 张有能力体（含 3 张冒险参考卡） · 6 张 grant |
| 狂热者之夜剧本与幕间 | [fp-campaign-notz-ir.md](fp-campaign-notz-ir.md) | 11 条（剧本开局 + 2 幕间 + 3 场冒险 Setup 与全部结局） |

关键词单独成文，与框架规则并列，同属规则翻译。指令单独成文。猎物、指定目标 only、生成指示不进关键词索引。

## 装载形

| 范围 | JSON |
|---|---|
| 框架规则 | [fp-framework-rules-ir.json](fp-framework-rules-ir.json) |
| 关键词 | [fp-keyword-ir.json](fp-keyword-ir.json) |
| 指令 | [fp-instruction-ir.json](fp-instruction-ir.json) |
| Revised Core | [fp-cards-ir.json](fp-cards-ir.json) |
| 狂热者之夜剧本与幕间 | [fp-campaign-notz-ir.json](fp-campaign-notz-ir.json) |

装载形由 [`tools/fp_ir_compile.py`](../tools/fp_ir_compile.py) 从文本 IR 编译。文本 IR 不写问询：`select` 之后直接写确认后的结算。编译后的 JSON 不写 `ask`。

## 体例

- 卡牌语料按卡包裹在 `card "<card_code>" { ... }` 顶层块内，编译器自动注入 `card_code` 与全局唯一 `<card_code>:<ability_id>`。
- 每条能力一段 `ability … { [on] / [when] / [limit] / [costs] / effects }`。直接发起能力与静态持续省略 `on`；无额外条件省略 `when`。
- 检定钩写具名步：`on seq.skill_test step determine_success after`。
- 进场 / 离场写 `on move_card after`，条件再用 `zone_class` 过滤区划类别。
- 替换效果写结构化块 `seq.replace.instead(...) { ... }`；`register` 严格按 9 族封闭载荷书写，延时触发支持 `register(listener_fire: ...) { ... }`。
- 放置标记写 `transfer_marker`，不另铸序列。
- 框架手续体写 `on … resolve`；具名步手续写 `on seq.… step … resolve`。响应窗 resolve 写 `on response_window`。
- grant 无 AbilitySpecIr，只保留挂载说明。

## 流程闭集

全库源程序（框架、关键词、指令、卡牌、剧本）仅允许使用 [fp-named-sequence-table.md](fp-named-sequence-table.md) 登记的 43 条闭集命名序列，不再保留未入闭集的临时/工程 `seq.*` id。

## 变更

| 日期 | 说明 |
|---|---|
| 2026-12-25 | 初版：从活文档 JSON 抽出文本 IR 书写形与 JSON 装载形 |
| 2026-12-25 | 无额外条件省略 `when`；编译仍为 `always` |
| 2026-12-25 | 抽遭遇收进 `seq.draw`；来源由这次指示给出；入手显现仍订 `seq.enter_hand` |
| 2026-12-25 | `DRAW_ENC` 只在 `step.source == encounter_deck` 时走 1.4 后续；特殊牌库不套遭遇结算 |
| 2026-12-25 | 入手统一走过渡区。`seq.draw` 只抽出到过渡区；入手、显现、抽出后类型后续不绑牌库 |
| 2026-12-25 | 有时点快速打出书写形改为 `play fast timed`；无时点仍是 `play fast` |
| 2026-12-25 | `seq.effect.heal` 对象参数改为 `target` |
| 2026-12-25 | 框架：选定调查员加厚；队长寿命 `while_in_campaign`；铸造 `seq.effect.shuffle`；SETUP_05 改为准备本场就绪标记种类 |
| 2026-12-25 | SETUP_01 候选改为尚未放置的调查员卡，放置后 `seq.perform` 跑调查员 setup。SETUP_05 一次集合写入就绪种类，含 `action` 与本场特殊种类 |
| 2026-12-25 | SETUP_01 不走 `seq.perform`。候选为 `campaign_investigator_cards` 且尚未放置。调查员 setup 订 `(seq.setup.choose_investigators, after)`。SETUP_05 写入冒险设置给出的 `scenario_special_types` |
| 2026-12-25 | `seq.effect.shuffle` 只收一条 `deck` 查询。禁 `region` + `investigator`。并入后再排写 `any(deck, discard)` |
| 2026-12-25 | `seq.effect.shuffle` 的 `from` 是并入的牌：区域查询或选出若干张牌的查询 |
| 2026-12-25 | SETUP_01 去掉空 after 框架单元。调查员 setup 由卡面能力订 after 跑自己的正文。SETUP_05 的 `scenario_special_types` 取本场冒险设置给出的集合。SETUP_08 补抽张数改为 `count(mulligan_cards)` |
| 2026-12-25 | 文本并集由 `any(...)` 改为 `union(...)`。JSON 仍用 `any_of` |
| 2026-12-25 | 能力来源增 **指令**（instruction）。猎物与指定目标 only 移出关键词索引。普通猎物只在平手读取。指定目标 only 挂 lasting 注册，自动接战与移动读取后自行改道。生成指示仍是指令，不扩写 |
| 2026-12-25 | `zone_of` 读具体区名。进场 / 离场用 `zone_class` 判场上 / 场外。`in_play` / `out_of_play` 不是区名 |
| 2026-12-25 | 生成指示在 `seq.encounter.spawn when` 挂改道。无指示默认进抽取者威胁区。有指示改落到指示地点。候选只取合法地点。卡面写明这次生成到某地时覆盖印刷指示。已译 Spawn 行写入卡牌 IR |
| 2026-12-25 | SETUP_08 的 `seq.draw` 去掉未登记参数。起手抽牌就是抽牌。本步弱点旁置、不结算显现、结束洗回，写进 SETUP_08 手续并由 `DRAW_FOLLOW` 读取改道 |
| 2026-12-25 | 登记 Register 载荷 `divert`。钉生成改道名与投影字段 |
| 2026-12-25 | 铸造通用调度序列 `seq.mulligan`。SETUP_08 调用它。调度、补抽、弱点旁置和洗回走本序列。`DRAW_FOLLOW` 不再处理起手弱点 |
| 2026-12-25 | `seq.mulligan` 非空选时先把选出的牌移到旁置，再补抽。调度可选，允许空选。洗回只写旁置查询 |
| 2026-12-25 | `seq.mulligan` 期间抽出并入手的牌不结算显现。`MULLIGAN_FOLLOW` 非弱点仍走 `seq.enter_hand`。入手手续读 `causing_flow == seq.mulligan` 时仍入手、不结算显现 |
| 2026-12-25 | 游戏开始后，`HAND_REVELATION` 调用 `seq.effect.revelation`，直接结算手里的显现。不订 `seq.enter_hand` |
| 2026-12-25 | `HAND_REVELATION` 按 `each(investigator)` 与 `player_order` 逐位调用 `seq.effect.revelation`。该序列只收一名具体调查员，去掉未读的 `order`。`EFFECT_REVELATION` 由本 resolve 直接解释手里显现正文，不走 `seq.perform` |
| 2026-12-25 | `EFFECT_REVELATION` 循环体内写 `interpret_revelation` 结算当前牌显现正文。删掉空 `repeat` 特例 |
| 2026-12-25 | 重写 `seq.mulligan`：抽牌进过渡区。过渡区禁止显现。弱点进 `opening_weakness`。调度牌进 `mulligan_aside`。抽到过渡区张数达到要求或无法再放入才停。删 `MULLIGAN_FOLLOW`。游戏开始后直接显现结算保留 |
| 2026-12-25 | 显现禁止写成区的规则：牌在 `transit` 或 `opening_weakness` 时不结算显现。`ENTER_HAND` 去掉 `causing_flow`。两区结束时一次洗回。抽牌先调用 `seq.draw` 再检查；双空不跳过空库击败 |
| 2026-12-25 | `ENTER_HAND` 恢复普通入手显现。入手开始时牌可以还在 `transit`。调度期间不调用 `seq.enter_hand`，因此起手和调度不结算显现。`opening_weakness` 里的牌不结算显现。隐秘秘密显现恢复普通入手路径 |
| 2026-12-25 | 普通猎物也挂载：`prey:mount` 挂平手候选门。猎手移动与自动接战只在平手读取该门；仍多于一名由队长决定。不改自动接战目的地 |
| 2026-12-25 | `zone_of` 读具体区名。进场 / 离场用 `zone_class` 判场上 / 场外。`in_play` / `out_of_play` 不是区名 |
| 2026-12-25 | `DRAW_FOLLOW` 诡计弃置按归属：玩家卡进该玩家 `discard`，遭遇卡进 `encounter_discard`。`seq.enter_hand` 调用只写 `card` / `investigator` |
| 2026-12-25 | 游戏设置期间禁止显现和反应能力触发。游戏开始后按玩家顺序依次结算各位调查员手里的显现。结算计入该显现自己的 `limit`，牌进入结算区 `limbo`。`seq.effect.revelation` 改走 `seq.perform`，不再真空解释 |
| 2026-12-25 | 显现触发入口与反应触发入口读取设置禁令，挂上时不触发。`SETUP_LIFT` 在 Setup 14 之后、`HAND_REVELATION` 之前卸下 `while_setup`。`seq.perform` 正文按剩余次数结算并扣减 |
| 2026-12-25 | `seq.perform` 正文写 `pay_costs` / `resolve_effects`，剩余次数大于 0 时再 `consume_limit`。`SETUP_LIFT` 用 Then 先卸下再开局显现，不再另订相同 after 钩。反应禁令改由响应窗入口读取 |
| 2026-12-25 | 响应窗 resolve 收集 `collected_reactions` 后逐条触发。每条触发前读 `forbid_reaction`。挂上则该条不触发。反应牌时点钩只进入收集。响应窗帧不写 `source`。循环名 `reaction_card` 是当前这条反应所在的牌 |
| 2026-12-25 | `limit` 在发起时计入。`seq.perform` 只结算已发起能力的 costs 与 effects。设置禁令改挂 gate：`forbid_revelation` / `forbid_reaction`。显现发起与反应发起读这两道门。流程正文不再用 `restriction_mounted` 分支 |
| 2026-12-25 | 写出 `framework:initiation`。入口改调用 `seq.initiation`。显现结算再计入 `limit`。结算区后续改订 `(seq.perform, after)` 与 `(seq.enter_hand, after)`。弃牌 `destination` 写 `investigator_discard` 或 `encounter_discard` |
| 2026-12-25 | 删 `DRAW_FOLLOW`。不另订 `seq.draw` 抽出后后续。普通抽牌由 `seq.draw` resolve 调用 `seq.enter_hand`。结算后仍停在 `limbo` 的牌由框架后续接手 |
| 2026-12-25 | 显现同一次只扣一次 `limit`。基本行动不订 `seq.perform`。借机写在付费之后、效果之前。没有结算的牌不进 `limbo`。删 `ENTER_HAND_FOLLOW` |
| 2026-12-25 | 隐秘自带显现走 `seq.initiation`。`has_revelation` 只读印刷显现。入手手续读 `skip_public_reveal`。调查员牌库 / 弃牌堆用 `card in … owned_by …` 指出是哪一位。空库洗回后的 1 点恐惧按普通恐惧结算 |
| 2026-12-25 | 牌库与弃牌堆是区域。抽牌 `source` 与洗牌 `region` 写区名，是哪一位写 `investigator`。空库判断跟这次抽牌的调查员走。未挂 `skip_public_reveal` 时公开揭示。隐秘牌若已有印刷显现，只发起一次。隐秘显现结算不直接入手 |
| 2026-12-25 | 隐秘显现结算体写出秘密入手。`ENTER_HAND` 生成与弃置跟这次入手的 `step.investigator` |
| 2026-12-25 | `LIMBO_FOLLOW` 生成与弃置跟这次结算的调查员。玩家弃牌堆写 `investigator_discard`，是哪一位由这位调查员指出 |
| 2026-12-25 | `seq.draw` 只抽到过渡区。删掉抽牌里的调度分支。普通抽牌由调用方入手 |
| 2026-12-25 | 区域实体用已有集合查询指出。席位区域写 `card in … owned_by …`。不另增区域语法 |
| 2026-12-25 | `seq.draw` 是完整抽牌。加入手牌是其一部分。调用方不再在抽完后另写入手。调度按手牌张数停抽 |
| 2026-12-25 | 装载 JSON 改由文本 IR 编译器写出。框架 72、关键词 34、指令 2、Revised Core 270。编译结果通过装载校验 |
| 2026-12-25 | 席位区域写区名，是哪一位写同一次调用的 `investigator`。取该区牌写 `card in … controlled_by …`。`owned_by` 只用于所有权 |
| 2026-12-25 | 席位区域参数写已有集合查询。查询里同时写区域类型和是哪一位：`card in investigator_deck controlled_by …`。不另增区域语法。`owned_by` 仍只用于所有权 |
| 2026-12-25 | 席位区域参数改查区域对象。通用查询实体增 `region`。写 `region in investigator_deck controlled_by …`。取牌仍写 `card in …` |
| 2026-12-25 | 席位区域按宿主指出。写 `region in investigator_deck host …`。取该区牌写 `card in region in … host …`。牌库、手牌、弃牌堆不再用控制过滤指出 |
| 2026-12-25 | 反查改走集合查询。所在地点写 `location at …`。控制者写 `investigator controls …`。所在区写成员判断。威胁区写 `region in threat_area host …`。一跳地点写 `location distance_to(…) == 1` |
| 2026-12-27 | 按 [fp-named-sequence-table.md](fp-named-sequence-table.md) 彻底清理 24 条未入闭集/残留 `seq.*`（14 条 `seq.setup.*` → 单一信封 `seq.setup` + 具名步；`seq.scenario.trigger_resolution` → `seq.scenario.resolution`；删 `seq.act_agenda.resolve_back` / `seq.campaign.resolve_outcome` / `seq.effect.reveal` / `seq.effect.cancel_damage_horror` / `seq.effect.look_at` / `seq.effect.suffer_trauma` / `seq.effect.modify_xp` / `seq.effect.modify_chaos_token`），并清理 `01106`/`01107`/`01143`/`01147` 里的搜寻/移动/结局私货参数，编译器 `FLOW_IDS` 与命名序列表严格 1:1（42 条） |
| 2026-12-27 | 补齐编译器与装载器静态校验缺漏：消除裸标识符静默降级 `lit`、按参数位置校验闭集枚举与引号字符串、静态校验 `options(...)` 比较值、自动注册 `bind_key`/`bind_picked`/`bind_cancelled`、按 `(flow_id, step)` / `primitive` / `insert` 分帧校验 `step.<field>` / `causing` / `hook.step`，并顺带修复语料中暴露的 10+ 处静默 bug（`looked_cards`/`searched_card`/`escaped_cultists`/`cancelled_amount` 未绑定引用、`step.actor`/`step.performing`/`step.target`/`move_card step.subject_kind`/`in_st_7 subject`/`mode: automatic`/`lead` 不统一） |
| 2026-12-27 | `candidates` 改名并升级为 `select`（`select [optional] [assign] [<Qty>] <name> from <Spec>` → JSON `select` 含 `mode?`/`quantity?`/`optional?`），全量迁移 4 份语料 85+ 处选取点，补回 `01684`（`assign up_to 5`）、`01685`（`assign 2`）、`DEAL`（`assign step.amount`）、`UPKEEP_4_5`（`count-8`）、`MULLIGAN`（`any`）、`ST_2`（主检定 `any` / 他人 `optional`）、`01581`（`optional` 移动）、`01138`（`4` 张）、`01596`（`count-1` 张）的选取基数、可选性与分摊上限语义 |
| 2026-12-27 | 集合查询升级为两层布尔代数（`\|` 并、`&` 交、`\` / `except` 差、`where [x =>] <Cond>`、`max_by`/`min_by`、布尔属性直写、`attached_to`/`keywords`/`cost`）；旧过滤简写保持兼容并全部脱糖为规范 `set_union`/`set_intersect`/`set_diff`/`filter_where`/`extrema` + `{"var": ...}`；`select` 统一使用 `from: SetExpr \| options`，消除 `01174` 单卡私货 `target_most_clues_without` |
| 2026-12-27 | 直接发起能力（`action`/`free`/`revelation`/非 `timed` `play`）省略 `on` 默认补 `(seq.perform, resolve)`，清掉全库 160 处机械 `on seq.perform resolve` 样板；`constant` 拆清静态持续（省略 `on`、JSON 无 `hook`、仅许声明式 `register` 并校验 `zone hand` ↔ `while_in_hand`，补齐 6 条手牌持续能力的 `zone hand`）与带时点持续（直写 `on <时点>`，禁 `on seq.perform resolve`） |
| 2026-12-27 | 新增 `card "<card_code>" { ... }` 顶层块包裹 `fp-cards-ir.md` 全量 180 张卡（270 条能力），编译自动注入 `card_code` 与全局唯一 `<card_code>:<ability_id>`，`fp-cards-ir.json` 可自包含独立装载 |
| 2026-12-27 | `seq.replace.instead` 改为结构化替换效果块 `{ ... }`（JSON `flow.body: EffIr[]`），禁用旧扁平 `replacement:` 字符串并新增 `move_card.index: top \| bottom`，迁移全库 8 处替换效果 |
| 2026-12-27 | 收紧 `register` 为 9 族封闭判别载荷（`stat`/`plan_kind`/`divert`/`gate`/`restriction`/`proposition`/`listener_fire`/`keyword`/`rule`）并封闭 `unregister` 键集；`listener_fire` 新增内联延时效果块 `{ ... }`；新增 `willpower`/`intellect`/`combat`/`agility` 属性读头，退场 `forbid_intent`/`forbid_engaged_intent`/`value_bind`/`on_success_*`/CSV 列表与散装规则键，迁移全库 33 处 `register` 调用 |
| 2026-12-27 | 重构抽牌、过渡区显现与入手：`transit` 升级为席位区 `inv.transit`（增 `.host`）；`seq.draw` 增具名步 `resolve_drawn` 承载单张抽出信封（`Peril`/`Surge`/`hidden:skip_public_reveal` 挂其 `when`/`after`）；`framework:transit_revelation` 挂 `on move_card after (step.destination == transit)` 统一翻面并发起 `has_revelation \|\| hidden` 显现，`01565` 改挂 `on seq.initiation when` 取消显现；滞留 `inv.transit` 按牌型收束（敌人生成 / 诡计弃置 / 玩家牌调 `seq.enter_hand`）；删除 `hidden:skip_g4`/`skip_default_g4` 与 `hidden:secret_revelation`，根治隐秘诡计显现被取消后误入手的 Bug；`seq.enter_hand` 回归纯粹入手（框架 75 / 关键词 32） |
| 2026-12-27 | 补全 NotZ 卡牌 IR 缺漏（`01104`/`01120`/`01142` 三张冒险参考卡双面 20 条混乱符号、4 张 Resign 改走 `seq.investigator.eliminate`、`01115`/`01121a`/`01122`/`01145`/`01149` + 5 张 Act `Objective` + `01117`/`01505`，卡牌 270→301 条）；新增 `seq.campaign` 剧本信封（闭集 42→43）、`campaign`/`scenario` 顶层块、`sum`/`max` 聚合与 `chronicle_*` 剧本日志读头，加厚框架 `SETUP_13`/`ELIM`/`RESOLUTION` 及 5 条剧本/幕间通用单元（框架 75→80），并新增完整基础游戏剧本 IR [fp-campaign-notz-ir.md](fp-campaign-notz-ir.md)（11 条） |
