# 原语与命名流程重分

> **地位**：重分结算原语、查询原语、命名流程。有名字不等于原语。命名也不等于目录里有一个 `seq.*`。  
> **范围**：只钉分层。不改写既有卡牌 / 关键词 / 框架译文；不改 Rust / Godot。  
> **对照**：[fp-primitive-table.md](fp-primitive-table.md) · [fp-named-sequence-table.md](fp-named-sequence-table.md) · [fp-ability-ir-schema.md](fp-ability-ir-schema.md) · [fp-ability-ir-text.md](fp-ability-ir-text.md) · 仓库 `docs/design/07-effect-primitives.md` · `docs/design/22-seq-granularity.md`  
> **本版**：2026-12-24。命名按「自然语言精简后、指代明确、边界清晰」收。尚未回写译文。

---

## 0. 分法

| 层 | 做什么 | 不做什么 |
|---|---|---|
| **查询原语** | 读局面、读帧、读图 | 不写入 |
| **结算原语** | 改区/序、标记、形态、注册、记事 | 不选目标、不查连接、不寻路、不提供时点 |
| **命名流程** | 已用自然语言精简、有特定词或词组指代、边界清晰的序列 | 不把条件句、路由、工程帧、步骤编号收成命名 |
| **效果种类** | 纸面效果词，落到一条或几条结算原语 | 不因有名字就升成原语 |
| **卡面正文** | 效果组合 | 不登记 `seq.card…` |
| **非结算** | 可见性、派生索引 | 不计 CREATED |

**命名**：有特定的词或词组指代。该词组已经从自然语言里精简出来，指代明确，边界清晰。  
目录里先写了 `seq.*`，不等于已经命名。

`seq.draw.empty_piles_defeated` 不是命名。规则原文是抽牌手续里的条件：牌库空且弃牌堆空，则该调查员立刻被击败，并承受 1 点精神创伤。这里可指代的是 **抽牌**、**击败**、**承受恐惧**。把「双空 → 击败」收成一条 id，是把条件句和后果焊在一起，没有精简。

---

## 1. 查询原语

只读。书写形见 [fp-ability-ir-text.md](fp-ability-ir-text.md) §4。

| 名字 | 读什么 |
|---|---|
| `location_of` | 实体所在地点 |
| `controller_of` | 卡的控制器 |
| `zone_of` | 卡所在的具体区名 |
| `zone_class` | 区所属类别：场上 / 场外 |
| `char` | 线索、剩余神智等特征 |
| `count` | 集合大小 |
| `threat_area_of` | 威胁区 |
| `proj` | 印刷或投影字段 |
| `connecting_to` | 一跳连接地点 |
| `connected_to` | 有限路径联通地点 |
| `shortest_distance` | 最短路长 |
| `nearest_by_path_from` | 集合内最近集 |
| `shortest_distance_eq` | 到目标的距离等值 |
| `sub` / `mul` | 整数差 / 积 |
| `causing` | 逆向最近匹配帧的字段 |
| `step` / `ref` / `memory` | 帧字段、座位、能力内指称 |

条件只用关系：`==` `!=` `<` `<=` `>` `>=` `in` `&&` `||` `!`。查询原语不是结算原语。

---

## 2. 结算原语

写入才是原语。闭集以 [fp-primitive-table.md](fp-primitive-table.md) 为准。下面是同一张表的摘要。

### 2.1 物理

| 原语 | 改什么 | 现有写入 |
|---|---|---|
| **移牌** | 一张牌的区域与次序 | `MoveCard` / `AtomMoveCard` |
| **搬标记** | 标记从一处到另一处，含供给池 | `TransferToken` / `AtomTransferMarker` |
| **翻面** | 哪一面朝上 | `SetFace` / `AtomFlipCard` |
| **横置 / 重整** | 是否横置 | `SetExhausted` / `AtomSetExhausted` |
| **洗牌** | 一堆牌的次序 | 区序工具 |
| **地点交换** | 两实体互换地点，一次写入 | `SwapPlaces` |

地点交换不是两次移牌。移牌不查连接：目的区域已经选定。

### 2.2 信息

| 原语 | 改什么 | 现有写入 |
|---|---|---|
| **注册 / 注销** | 一条 Registration | Register / Unregister |
| **记事** | 日志或记住 | Chronicle log / remember |

### 2.3 局面基础设施

这些会改 Data，但不是规则书效果词：

| 写入 | 用途 |
|---|---|
| `CreateRegion` / `DestroyRegion` | 中途开关空区域 |
| `FactInsert` / `ConstraintInsert` | FP 事实与约束 |
| `GainInsert` / `GainRemove` | 获得特征行 |
| `CompanionRemove` | 同伴行删除 |
| `SetController` | 控制者 |
| `SetSeatActions` | 座位剩余行动；规则上应归入搬标记 |

### 2.4 非原语

| 写入 | 原因 |
|---|---|
| `SetAudience` | 可见性是权限，不计 CREATED |
| `location_tag`、威胁区成员、`attached_to` | 随物理维护的派生索引 |

---

## 3. 命名流程

命名流程是精简后的序列集合。闭集以 [fp-named-sequence-table.md](fp-named-sequence-table.md) 为准。下面是同一张表的摘要。  
时点挂在命名序列上，也可以挂在信封内的具名步上。具名步不因此另铸序列。  
信封用游标前进。改序、跳过、重复、回溯移动游标，不是命名流程。见 [fp-cursor.md](fp-cursor.md)。

### 3.1 已有词组指代的序列

| 指代 | 现有 id |
|---|---|
| Drawing Cards / 抽牌 | `seq.draw`。按来源抽出并进入过渡区。普通抽牌随后调用 `seq.enter_hand`。不另订抽出后后续 |
| Revelation / 显现 | `seq.enter_hand`。遭遇抽取与玩家入手共用，先经过渡区。有显现则调用 `seq.initiation`。`forbid_revelation` 挂在这次发起上 |
| Spawn / 生成 | `seq.encounter.spawn` |
| Initiation Sequence / 发起 | `seq.initiation`。先读 gate；挂上则不发起、不计 `limit` |
| Perform | `seq.perform`。带行动类型。先付费，再借机，再 `resolve_effects`。显现同一次只扣一次 `limit` |
| Limbo follow / 结算区后续 | 结算后仍停在 `limbo` 时由框架处理。订 `(seq.perform, after)` |
| Play / Activate / Free / Reaction | 发起种类。打出、激活、免费触发走 `seq.initiation`。发起时计入该能力的 `limit`。现行已译反应的时点钩只进入该时点响应窗的收集；响应窗 resolve 逐条发起，不另铸入口序列。`forbid_reaction` 挂在反应发起上 |
| Draw / Resource / Move / Investigate / Fight / Engage / Evade | 行动类型。打在发起和 perform 上，不铸 `seq.initiation` |
| Skill Test / 技能检定 | `seq.skill_test`。调查 / 攻击 / 躲避的 perform 衍生 `investigation` · `attack` · `evasion_attempt` |
| Reveal chaos token / 揭示混乱标记 | `seq.chaos.reveal` |
| Return chaos tokens / 放回混乱标记 | `seq.chaos.return` |
| Engage / 接战 | `seq.engage` |
| Enemy attack / 敌人攻击 | `seq.enemy.attack` |
| Hunter / Patrol / Surge / Massive 等关键词 | 不铸序列。关键词是能力组索引，组内调用移动、抽遭遇牌、敌人攻击等已有序列 |
| Place doom（神话 1.2） | 框架步。写入是搬毁灭标记，不铸 `seq.mythos.place_doom` |
| Advance / 推进 | `seq.advance`。场景与密谋共用。花费线索、毁灭阈值、卡面指示是入口 |
| Mythos / Investigation / Enemy / Upkeep phase | `seq.mythos` · `seq.investigation` · `seq.enemy` · `seq.upkeep`。阶段信封。开始 / 结束是该信封时点 |
| Cancel / Ignore / Instead | `seq.interrupt.cancel` · `seq.interrupt.ignore` · `seq.replace.instead` |
| Move / 移动到地点 | `seq.effect.move` |
| Exhaust / Ready | `seq.effect.exhaust` · `seq.effect.ready` |
| Automatically evade / 躲避效果 | `seq.effect.evade` |
| Gain / lose resources | `seq.effect.gain_resource` · `seq.effect.lose_resources` |
| Deal damage / horror | `seq.effect.deal`。内含分配与应用 |
| Apply damage / horror | `seq.effect.apply` |
| Heal | `seq.effect.heal` |
| Place doom / place clue / remove doom | 不铸序列。写入是 `transfer_marker` |
| Discover clue | `seq.effect.discover_clue` |
| Discard | `seq.effect.discard_card` |
| Search | `seq.effect.search` |
| Attach / 附属 | `seq.effect.attach`。进场可附，已在场也可附 |
| Defeat / 击败 | `seq.effect.defeat` |
| Resign / 撤退 | `seq.effect.resign` |
| Seal / 释放封印 | `seq.effect.seal` · `seq.effect.release_seal` |

行动是整段发起。perform 带着行动类型。调查 / 攻击 / 躲避的 perform 里套衍生检定。关键词是能力组索引。猎手、巡逻组内能力选出下一步地点后调用移动；这两步移动不走行动发起。

`seq.effect.move` 的指代是放置到已选定的地点。连接限制属于选目的地，不进这条写入。

### 3.2 目录里有 id，但还不是命名

这些没有完成自然语言精简，或指代、边界不清。先从命名集合里拿掉。

| 现有 id | 问题 |
|---|---|
| `seq.draw.empty_piles_defeated` | 条件句焊上击败与创伤。应留在抽牌手续内：双空则击败 |
| `seq.encounter.resolve_card` | 路由：已持有实例走遭遇能力。没有独立词组 |
| `seq.enemy.3_2` | 步骤编号，不是词组指代 |
| `seq.enemy.phase_attacks` | 3.3 步骤壳。可指代的是敌人攻击 |
| `seq.enemy.resolve_location` | 猎物 / 地点解析辅助，不是独立序列 |
| `seq.framework.phase_boundary` | 把各阶段 begins/ends 收成一条参数壳。阶段信封改钉 `seq.mythos` 等四条 |
| `seq.framework.investigation_phase_ends` | 上条的调查结束别名 |
| `seq.mythos.check_doom_threshold` | 阈值检测，边界未精简成独立指代 |
| `seq.act_agenda.resolve_back` | 背面结算工程入口 |
| `seq.ability.resolve` | 能力装载工程帧 |
| `seq.initiation.resolve` | 旧工程帧。发起改钉 `seq.initiation` |
| `seq.effect.deal.assignable` | 把分配窗从「造成伤害/恐惧」里拆出的工程 id |
| `seq.effect.register` / `unregister` | 注册是原语。创建 Buff 的纸面句应精简到注册，而不是另起一条未展开的流程名 |
| `seq.zone.move` | 广义区划。进场 / 离场是过滤结果，不是这条 id 自己的指代 |
| `seq.defeat.leave_play` | 击败后的退场。退场本身是离场过滤，不是独立命名 |
| `seq.effect.reveal_location` | 地点揭示 = 翻面 + 放线索，尚未精简成单一指代 |
| `seq.effect.place_clue` · `seq.effect.place_doom` · `seq.mythos.place_doom` | 按标记种类或框架入口拆出的搬标记。写入已是 `transfer_marker` |
| `seq.effect.lose_action` | 失去行动。与花费行动的边界未收清 |
| `seq.effect.gain_action` | 获得行动，译文用名，未按词组收口 |

框架译文里的 `seq.setup.*`、`seq.framework.turn`、`seq.skill_test.st_*` 同样先不算命名：它们是步骤编号或拆步信封，要等对应自然语言手续精简后再收。

### 3.3 别名

别名跟着正式 id 走。正式 id 若不是命名，别名也不是。

| 别名 | 现挂正式 id |
|---|---|
| `seq.gain_resource` | `seq.effect.gain_resource` |
| `seq.enemy.move` | `seq.effect.move` |
| `seq.enemy.defeat` | `seq.effect.defeat` |
| `seq.effect.damage` | `seq.effect.deal` |
| `seq.effect.damage.assignable` | `seq.effect.deal.assignable` |

### 3.4 抽牌里的双空

调查员抽牌遇到空库，精简后仍在抽牌序列内：

1. 牌库空、弃牌堆不空：洗回牌库，再抽，并承受 1 恐惧。
2. 牌库空且弃牌堆空：该调查员立刻被击败，并承受 1 精神创伤。

第 2 步调用 **击败**，不另开 `seq.draw.empty_piles_defeated`。

---

## 4. 移动重分

放置只做移牌。选目的地在放置之前。

| 步 | 层 | 做什么 |
|---|---|---|
| 1 | 命名流程 / 卡面 | 决定这次要不要动 |
| 2 | 查询原语 | 读当前地点、连接、距离、目标 |
| 3 | 候选 | 筛合法目的地。移动行动、猎手、巡逻在这里要求连接地点。卡面「移动到某地点」在这里不要求相连 |
| 4 | 确认 | 零个失败，一个自动确认，多个才问 |
| 5 | 结算原语 | 把实体移到已确认的目的地区域 |
| 6 | 后续 | 调查员进入未揭示地点 → 翻面并放线索。自动交战 → 接战 |

`move_kind`、目的地限制参数都不进放置。放置已经有目的地。

猎手示例：

```text
candidates one_step from location
  at connecting_to(location_of(subject))
  in connected_to(targets)
  distance_to(targets) == shortest_distance(location_of(subject), targets) - 1

seq.effect.move(
  subject_kind: enemy,
  subject: subject,
  destination: one_step
)
```

这里的 `seq.effect.move` 指代放置：把敌人放到 `one_step`。底层写入是移牌。

---

## 5. 现有混装，重分时拆开

| 现有条目 | 现在捆在一起的事 | 重分后 |
|---|---|---|
| `seq.effect.move` | 连接检查、敌人寻路、放置、揭示地点、自动交战 | 选目的地在调用方；放置只移牌；翻面、放线索、交战另走已命名序列 |
| `seq.action.move` | 花费、借机、选连接地点、放置 | 发起付费与借机；perform 带 Move；选目的地后放置仍是移牌 |
| `seq.keyword.hunter` / `patrol` | 选目标、选一步、放置 | 不铸关键词序列。组内能力选步后调用移动 |
| 按来源拆的旧抽牌 id | 按来源拆抽牌，并旁挂双空击败 id | 改钉 `seq.draw`。只抽出到过渡区。入手与显现不绑牌库 |
| `seq.effect.evade` | 横置 + 解除交战 | 形态写入 + 交战状态，由躲避序列组合 |
| `seq.effect.deal` | 分配 + 应用 | 分配是确认；应用搬标记。两条都列入 deal 的内容 |

---

## 6. 本版不改

- 本版回写译文：抽牌走 `seq.draw` 入过渡区；入手与显现走 `seq.enter_hand`，不绑牌库。
- Rust / Godot 目录与 `MoveFlow` 暂不改。
- 回写译文和目录，等这套分法确认后再做。
