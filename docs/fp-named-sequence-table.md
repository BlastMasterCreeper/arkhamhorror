# 命名序列表（重写用）

> **地位**：命名序列闭集。大改目录、译文、内核时以本表为准。  
> **范围**：只钉命名。原语见 [fp-primitive-table.md](fp-primitive-table.md)。内核与译文按本表改钉。  
> **本版**：2026-12-27。

---

## 0. 尺子

命名 = 已经用自然语言精简、有特定词或词组指代、边界清晰的序列。

| 是命名 | 不是命名 |
|---|---|
| Drawing Cards / 抽牌 | `seq.draw.empty_piles_defeated` |
| Defeat / 击败 | 步骤编号 `3.2`、`st_6` |
| Skill Test / 技能检定 | 路由 `resolve_card`、装载帧 `ability.resolve` |
| Move / 移动 | 把 begins/ends 收成一条参数壳 |
| Heal / 治疗 | Hunter / 猎手。关键词是能力组索引 |
| Reveal chaos token / 揭示混乱标记 | 目录里先写了 `seq.*` |

命名序列组合原语。时点挂在命名序列上，也可以挂在信封内的具名步上。具名步提供时点，不因此另铸序列。判定步没有结算，仍可有时点。钩子钉 `(seq, step)`；步名用纸面词组，不用步骤编号。已经独立成 seq 的手续，钩在它自己的 seq 上。  
信封用游标前进。改序、跳过、重复、回溯在实现上移动游标，目标是具名步或阶段信封，不因此另铸序列。机制见 [fp-cursor.md](fp-cursor.md)。  
命名不是原语。有指代但已裁决不另铸的，见 §3。

---

## 1. 命名序列

闭集。新增必须先有词组指代，并改本表。  
排列从信封到内容：先入口和发起，再 perform，再 perform 打开的手续，再手续内的命名步。

### 1.1 信封

行动是整段发起流程。声明、限制、费用在这条发起里。付费、借机、结算在随后的 `seq.perform` 里。  
perform 是发起里的结算体，并且带着行动类型。一次发起一次 perform。通道费在发起；冒号后附加费在 perform。

| 指代 | 简中 | 边界 | 命名 id |
|---|---|---|---|
| Initiation Sequence | 发起 | 行动全程。框架正文 `framework:initiation`。先读 gate；挂上则不发起、不计 `limit`。通过后按剩余次数发起并扣次，再 `seq.perform`。打出、激活、免费触发、反应触发是发起种类，不另铸序列。现行已译反应订各自时点；该钩只进入该时点响应窗的收集。响应窗 resolve 逐条调用 `seq.initiation`。`forbid_reaction` 挂在这次发起上 | `seq.initiation` |
| Perform | perform | 发起内的结算体。带行动类型。基本行动的默认 effects 由 `resolve_effects` 结算，不另订本序列。先付费，再借机，再结算 effects。显现同一次只扣一次 `limit`。发起被 gate 拦住时不进入本序列 | `seq.perform` |

玩家发起有四种：打出、激活、免费触发、反应触发。打出、激活、免费触发走 `seq.initiation`。发起时计入该能力的 `limit`。现行已译反应订各自时点；该钩只进入该时点响应窗的收集。响应窗 resolve 逐条调用 `seq.initiation`。发起时计入该反应的 `limit`。`forbid_reaction` 挂在这次发起上；挂上则该条不发起。强制能力和显现由引擎直执。显现发起和这次结算都是计入点；同一次只扣一次。`forbid_revelation` 挂在这次发起上。发起被 gate 拦住时不计。  
基本行动没有单独入口信封。2.2.1 选定类型后直接进发起，perform 带该类型。打出行动同样进发起，类型为 Play。快速打出仍是打出，只改窗口和花费。  
`seq.initiation.resolve` · `seq.ability.resolve` 是旧工程帧，不进本表。

Draw、Resource、Move、Investigate、Fight、Engage、Evade、Play、Activate、Resign、Parley 是行动类型。类型打在发起和 perform 上，不另铸 `seq.initiation`。

| 行动类型 | 发起 / perform 带该类型 | perform 内 | 检定衍生标签 |
|---|---|---|---|
| Draw | 基本抽牌行动 | 抽牌 | — |
| Resource | 基本资源行动 | 获得资源 | — |
| Move | 基本移动行动 | 移动 | — |
| Engage | 基本接战行动 | 接战 | — |
| Investigate | 基本调查行动，或带 Investigate 的 perform | 衍生检定 | `investigation` |
| Fight | 基本攻击行动，或带 Fight 的 perform | 衍生检定 | `attack` |
| Evade | 基本躲避行动，或带 Evade 的 perform | 衍生检定；自动躲避则走躲避效果 | `evasion_attempt` |
| Play | 打出行动 | 打出正文 | — |
| Activate | 激活行动 | 该能力的 perform | — |
| Resign / Parley | 激活，perform 带 Resign / Parley | 该能力正文 | — |

标签可以叠。激活一次带 Fight 标示的能力：发起可带 Activate 与 Fight，perform 带 Fight，检定带 `attack`。One-Two 一次 perform 带 Fight，里面可以有两段 `attack`。

```mermaid
flowchart TB
  subgraph kinds [发起种类]
    play["打出"]
    activate["激活"]
    free["免费触发"]
    reaction["反应触发"]
    basic["基本行动 Draw / Fight / …"]
  end

  init["seq.initiation 发起"]
  perform["seq.perform 带行动类型"]
  pay["付费"]
  aoo["借机"]
  effects["resolve_effects"]

  play --> init
  activate --> init
  free --> init
  reaction --> init
  basic --> init

  init --> perform
  perform --> pay --> aoo --> effects

  subgraph body [perform 内]
    draw["seq.draw"]
    resource["seq.effect.gain_resource"]
    move["seq.effect.move"]
    engage["seq.engage"]
    test["seq.skill_test"]
    card["卡面正文"]
  end

  effects --> draw
  effects --> resource
  effects --> move
  effects --> engage
  effects --> test
  effects --> card

  test --> inv["investigation"]
  test --> atk["attack"]
  test --> eva["evasion_attempt"]
```

读图：上面是发起种类，都进同一条发起。发起成功后进 perform。perform 里先付费，再借机，再结算 effects。下面是这次 effects 打开的后果。调查 / 攻击 / 躲避的 effects 进技能检定，并打上衍生标签。强制能力、显现不进这张图。

效果入口可以没有行动发起。卡面「抽 1 张」仍是抽牌。卡面「test intellect (3)」仍是技能检定，没有 `investigation`。自动躲避走躲避效果，没有 `evasion_attempt`。  
场合钉检定衍生标签。`successfully investigate` = 检定成功且 `investigation`。

### 1.2 抽牌 / 显现 / 生成

| 指代 | 简中 | 边界 | 现行 id |
|---|---|---|---|
| Drawing Cards | 抽牌 | 从来源顶抽出并结算完整单张生命周期。缺省来源是 `step.investigator.deck`（抽调查员牌库可省略 `source`）；来源也可以是 `encounter_deck`、特殊牌库或弃牌堆。外层按 `amount` 逐张跑具名步 `draw_card`（空库规则：调查员牌库空则洗回弃牌堆抽牌并受 1 点恐惧，双空则受 1 点精神创伤并击败；遭遇牌库空则洗回遭遇弃牌堆；`seq.mulligan` 期间弱点直入 `step.investigator.opening_weakness`）；其余牌进入具名步 `resolve_drawn`（`when` 拍挂载 `Peril`/`Surge`/`hidden:skip_public_reveal`；`resolve` 先移入席位过渡区 `step.investigator.transit` 触发 `framework:transit_revelation` 翻面与显现，仍留过渡区则按牌型默认收束：`enemy`→生成、`treachery`→弃置、其余玩家牌→`seq.enter_hand`；`after` 拍卸 `Peril` 并触发 `Surge` 再抽） | `seq.draw` |
| Mulligan | 调度 | 该调查员先抽起手牌，再可调度一次任意张起手牌。本序列内抽牌走 `seq.draw(amount: 1, investigator: step.investigator)`。`draw_card` 在 `causing_flow == "seq.mulligan"` 时将抽到的弱点直接移入 `step.investigator.opening_weakness`（不进 `transit`、不进 `resolve_drawn`，不揭示、不显现、不生成、不入手）。每次先调用 `seq.draw`，再检查手牌张数达到要求或双空。调度可选，允许空选；非空选时把选出的牌移到 `step.investigator.mulligan_aside` 再补抽；结束时把 `opening_weakness` 与 `mulligan_aside` 一次洗回该调查员牌库。参数：`investigator` / `amount` | `seq.mulligan` |
| Enter Hand | 纯粹入手 | 将牌加入调查员手牌。参数：`card` / `investigator`。非抽牌途径（`causing_flow != "seq.draw"`）且牌为弱点（`is_weakness == true`）时遵循规则 *as if it were just drawn* 转发 `seq.draw(step: resolve_drawn)`；其余（抽牌 `resolve_drawn` 转来的玩家牌、01540 放大镜↑、01573 拾荒、搜寻普通玩家牌等）直接移入 `step.investigator.hand` | `seq.enter_hand` |
| Revelation (direct) | 直接结算显现 | 不订入手手续。对该调查员手里带印刷显现的牌各调用一次 `seq.initiation`。参数：`investigator`，一名具体调查员。正文不写 gate 分支。结算后仍停在 `limbo` 的牌走结算区后续 | `seq.effect.revelation` |
| Limbo follow | 结算区后续 | 任何结算结束后，牌仍停在 `limbo` 时由框架处理。订 `(seq.perform, after)`。按牌型收束：敌人生成，诡计或已结算事件（`treachery` / `event`）按 `exists(subject.owner)` 弃入 `subject.owner.discard` 或 `encounter_discard`，其余牌直接移入 `step.investigator.hand`（隐秘牌显现正文已自行移入手牌，不再需要 `skip_default_g4`） | 框架手续，不另铸序列 |
| Spawn | 生成 | 无生成指示时进抽取调查员威胁区；有生成指示则改落到指示地点。卡面写明这次生成到某地时覆盖印刷指示 | `seq.encounter.spawn` |

抽牌不按来源拆序列。调查员牌库作为默认来源时调用方只需写 `seq.draw(amount: N, investigator: …)`；遭遇牌库写 `source: encounter_deck`。`seq.draw` 信封内含两个具名步，均不另铸序列：`draw_card` 负责空库规则、取顶牌与调度弱点直入 `opening_weakness`；`resolve_drawn` 是已确定牌张与所属调查员后的单张抽出信封（`when` 拍挂 `Peril`/`Surge`/`hidden:skip_public_reveal`；`resolve` 先移入席位过渡区 `step.investigator.transit`，由 `on move_card after` 触发 `framework:transit_revelation` 执行翻面与 `has_revelation || hidden` 统一显现发起；显现取消/结束若牌仍留 `transit` 则按牌型默认归宿收束：`enemy`→生成、`treachery`→弃置、玩家牌→`seq.enter_hand`；`after` 拍卸 `Peril` 并触发 `Surge` 再抽）。`01565` 保护护符挂在 `on seq.initiation when` 精准取消显现发起（取消后无论普通/弱点/隐秘诡计均滞留 `transit` 并按 `treachery` 弃置，且不误杀外层 `Surge`）。所有卡面显现能力体（含 `hidden:secret_enter_hand`）统一订 `on seq.perform resolve`，由 `seq.initiation` → `seq.perform` 执行。搜寻 `outcome: draw` 走完整抽牌；指定抽牌（如 `01106` 抽弃牌堆食尸鬼）直接走 `seq.draw(step: resolve_drawn)`；非抽牌拿牌入手直接走 `seq.enter_hand`（若为弱点自动转发 `resolve_drawn`，其余直接入手）。  
开局起手与调度走 `seq.mulligan`。SETUP_08 调用它。本序列内的抽牌仍是完整 `seq.draw`，加入手牌是这次抽牌的一部分。进入过渡区的弱点自动移入 `opening_weakness`，因此不入手、不结算显现。游戏设置期间 `forbid_revelation` 挡住显现发起。每次先调用 `seq.draw`，再检查手牌张数；未到且这次抽牌后仍双空时，空库击败已在 `seq.draw` 内结算。不得在调用抽牌前因双空停。调度可选，允许空选。非空选时把选出的牌移到 `mulligan_aside`，再抽到起手张数。结束时把 `opening_weakness` 与 `mulligan_aside` 一次洗回。  
游戏设置期间禁止显现和反应能力触发。Setup 1 开始时挂上 gate：`forbid_revelation` 与 `forbid_reaction`，寿命 `while_setup`。显现与反应都先调用 `seq.initiation`。`framework:initiation` 读 `gate_mounted`。`seq.enter_hand` 有显现时调用发起；`seq.effect.revelation` 对每张手里显现调用发起。挂上则该次不发起，也不计入 `limit`。反应订各自时点，该钩只进入该时点响应窗的收集。响应窗 resolve 对收集到的每条反应调用 `seq.initiation`。发起成功才 `seq.perform`。流程正文不写 gate 分支。  
Setup 14 结束后，`SETUP_LIFT` 订 `(seq.setup, step: game_begins, after)`。正文先卸下 `while_setup`，然后按玩家顺序对 `each(investigator)` 里的每位调查员调用 `seq.effect.revelation`。这次结算不订 `seq.enter_hand`。发起该张显现成功后，牌进入结算区 `limbo`，再走 `seq.perform`。显现同一次只扣一次 `limit`。结算后若仍在 `limbo`，走结算区后续。  
生成手续读改道 `spawn_override` / `spawn_divert` / `spawn_unengaged`。印刷指示挂 `spawn_at` 或 `spawn_engaged_with_prey`。这次调用覆盖写 env `spawn_at`，手续读 `step.spawn_at`。

### 1.3 检定 / 混乱袋

| 指代 | 简中 | 边界 | 现行 id |
|---|---|---|---|
| Skill Test | 技能检定 | ST.1–ST.8 一条序列。由调查 / 攻击 / 躲避的 perform 衍生时，分别带 `investigation` / `attack` / `evasion_attempt` | `seq.skill_test` |
| Commit | 投入 | 检定 ST.2。从手牌投入技能 | 留在技能检定内 |
| Reveal chaos token | 揭示混乱标记 | 检定 ST.3。从袋揭示到占兆 | `seq.chaos.reveal` |
| Apply chaos symbol effect(s) | 应用混乱符号效果 | 检定 ST.4。结算已揭示符号 | 留在技能检定内 |
| Apply skill test results | 应用检定结果 | 检定 ST.7。成功 / 失败后果 | 留在技能检定内 |
| Return chaos tokens | 放回混乱标记 | 已揭示标记回到袋。检定 ST.8；卡面也可单独指示 | `seq.chaos.return` |

检定内命名步提供时点，不因此另铸序列。钩子钉信封加具名步：`(seq.skill_test, step)`。判定步没有结算，仍有时点。*After you succeed/fail* 订判定成功/失败之后。整段 `seq.skill_test` 的 after 是检定结束。揭示、放回已是独立序列，钩在它们自己的 seq 上。  
检定用游标指向具名步。预见手镜把游标移到揭示；再揭示把游标移回揭示；ST.3 前已知自动成功或失败则游标移过揭示与应用符号效果。见 [fp-cursor.md](fp-cursor.md)。

### 1.4 移动 / 接战 / 攻击

| 指代 | 简中 | 边界 | 现行 id |
|---|---|---|---|
| Move | 移动 | 放到已选定地点。默认目的地须连接，限制在选目的地 | `seq.effect.move` |
| Moved to | 移动到地点 | 直接放到指定地点，中间不经过 | 仍是放置；选目的地不要求连接 |
| Engage | 接战 | 调查员与敌人进入交战 | `seq.engage` |
| Enemy attack | 敌人攻击 | 一次敌人攻击结算 | `seq.enemy.attack` |
| Evade (effect) | 躲避效果 | 横置并解除交战。尝试成功或自动躲避 | `seq.effect.evade` |

移动与移动到地点的差别在选目的地，不在放置写入。

### 1.5 关键词

关键词不是命名序列。关键词是固定能力组的索引，也是一组序列的集合。组内每条能力各自挂钩、各自开火，并调用已有命名序列。禁止把整词收成一条 `seq.keyword.*`。

| 关键词 | 组内能力 | 组内调用的命名序列 |
|---|---|---|
| Hunter / 猎手 | 进场武装；3.2 走一步 | 移动 |
| Patrol / 巡逻 | 进场武装；3.2 向指定目标走一步 | 移动 |
| Surge / 涌动 | 入手武装；结算后再抽 | 抽遭遇牌 |
| Peril / 险境 | 禁打出、禁触发、禁投入；结束后卸下 | Register 限制 |
| Hidden / 隐秘 | 秘密入手、秘密显现、限制离手等 | 入手、显现、移牌、弃牌 |
| Aloof / 冷漠 | 生成不交战；禁自动交战；未交战禁攻击 | Register 限制 |
| Massive / 庞大 | 生成在地点；虚拟交战；不进威胁区；阶段攻击 | 生成、接战、敌人攻击 |
| Retaliate / 反击 | 武装；攻击失败后攻击 | 敌人攻击 |
| Alert / 警戒 | 武装；躲避失败后攻击 | 敌人攻击 |
| Elusive / 飘忽 | 武装；攻击或被攻击后离开并横置 | 移动、横置、解除交战 |
| Seal / 封印 | 进场后把指示标记封到卡上 | 封印 |
| Doomed / 毁灭关键词 | 武装；被击败时放毁灭 | 搬毁灭标记 |

快速（Fast）是打出形式。胜利 X / 复仇 X 是印刷分值。猎物（Prey）是指令读取。这三项不进关键词能力组。

### 1.6 效果词

| 指代 | 简中 | 边界 | 现行 id |
|---|---|---|---|
| Deal damage / horror | 造成伤害 / 恐惧 | 定量，分配，再应用。防止、减免、再分配落在分配之后、应用之前 | `seq.effect.deal` |
| Assign damage / horror | 分配伤害 / 恐惧 | deal 的第一步。确认各卡将承数量。合法目标只有一个也要分配 | 确认，留在 deal 内 |
| Apply damage / horror | 应用伤害 / 恐惧 | deal 的第二步。把未防止的已分配点数放到各卡。没有应用，就没有成功造成 | `seq.effect.apply` |
| Heal | 治疗 | 去掉指示数量的伤害或恐惧。对象用 `target`，可以是调查员、支援或敌人 | `seq.effect.heal` |
| Gain resources | 获得资源 | 从供给池把资源放到调查员 | `seq.effect.gain_resource` |
| Lose resources | 失去资源 | 调查员失去指示数量的资源 | `seq.effect.lose_resources` |
| Discover | 发现线索 | 调查员从地点获得线索 | `seq.effect.discover_clue` |
| Exhaust | 横置 | 改为横置 | `seq.effect.exhaust` |
| Ready | 重整 | 改为未横置 | `seq.effect.ready` |
| Discard | 弃牌 | 把牌放到对应弃牌堆。`destination` 写明落到哪一堆：玩家弃牌堆写 `destination: controller.discard`（即 `region in investigator_discard host …`），遭遇弃牌堆写 `encounter_discard`。禁止只写 `discard` | `seq.effect.discard_card` |
| Search | 搜寻 | 查找（含 `mode: look_at` 查看并重排牌库顶）。调查员牌库写 `deck: controller.deck`。遭遇库写 `encounter_deck`。`outcome: draw` 走完整抽牌，加入手牌是这次抽牌的一部分。搜牌库之后的洗牌走洗牌，弃牌库顶直到命中条件走 `repeat until` + `top_card` + `seq.effect.discard_card`，均不收成搜寻参数 | `seq.effect.search` |
| Shuffle | 洗牌 | 一个区域里的牌重排。调查员牌库写 `region: controller.deck`。并入的牌或区域走可选 `from`。并入调查员弃牌堆时写 `controller.discard`。搜寻之后须洗的，也走本序列 | `seq.effect.shuffle` |
| Revelation (direct) | 直接结算显现 | 见 §1.2。不订入手手续。每张手里显现调用 `seq.initiation`。结算后仍停在 `limbo` 走结算区后续 | `seq.effect.revelation` |
| Attach to | 附属 | 把牌附到目标。进场时可附，已在场也可附。已附属的牌改附到另一目标时，先离开原目标再附上 | `seq.effect.attach` |
| Defeat | 击败 | 伤/恐达上限或卡面击败。成功后再离场 | `seq.effect.defeat` |
| Elimination | 淘汰 | 击败或撤退后的淘汰清理 | `seq.investigator.eliminate` |
| Seal | 封印 | 混乱标记离开袋并封到卡上 | `seq.effect.seal` |
| Release | 释放封印 | 封印标记回到袋 | `seq.effect.release_seal` |
| Cancel | 取消 | 取消指示的效果、时机或已分配伤害/恐惧点数（含 01684 `target_kind: damage_horror`） | `seq.interrupt.cancel` |
| Ignore | 忽略 | 忽略费用或效果 | `seq.interrupt.ignore` |
| Instead | 改为 | 替换即将发生的事 | `seq.replace.instead` |

造成伤害 / 恐惧是信封。分配是其中的确认。应用是其中的结算写入。击败检测在应用之后。

### 1.7 框架 / 密谋 / 场景

| 指代 | 简中 | 边界 | 现行 id |
|---|---|---|---|
| Round | 一轮 | 信封。`round_begins` 开始，一轮游标依次指向阶段信封（第一轮直接指向调查），`round_ends` 结束并卸 `until_end_of_round`。与具体阶段解耦，跳过神话或维护阶段不丢失轮次时点 | `seq.round` |
| Mythos phase | 神话阶段 | 信封。`phase_begins` 开始，`phase_ends` 结束。里面跑 `place_doom`、检查阈值、`draw_encounter` | `seq.mythos` |
| Place 1 doom on the current agenda | 在当前密谋上放置 1 毁灭 | 仅神话 1.2。写入是搬毁灭标记 | — |
| Check doom threshold | 检查毁灭阈值 | 神话 1.3。达标则推进当前密谋 | `seq.mythos.check_doom_threshold` |
| Advance | 推进 | 推进当前场景或当前密谋。清该牌上的标记；推进密谋时另清场上全部毁灭。翻面、读背面、换下一张。花费线索、毁灭阈值、卡面指示是入口，不拆序列 | `seq.advance` |
| Investigation phase | 调查阶段 | 信封。2.1 开始，2.3 结束。里面跑调查员回合与发起 | `seq.investigation` |
| Enemy phase | 敌人阶段 | 信封。3.1 开始，3.4 结束。里面跑猎手 / 巡逻移动、交战敌人攻击 | `seq.enemy` |
| Hunter and patrol enemies move | 猎手与巡逻敌人移动 | 3.2 打开猎手 / 巡逻，本步不写移动路径 | — |
| Engaged enemies attack | 交战敌人攻击 | 3.3 按玩家顺序调用敌人攻击 | — |
| Upkeep phase | 维护阶段 | 信封。4.1 开始，4.6 结束。里面跑翻回调查员标记、重整、抽牌得资源、检查手牌上限 | `seq.upkeep` |
| Ready exhausted cards | 重整已横置的牌 | 维护 4.3。调用重整 | `seq.effect.ready` |
| Each investigator draws 1 card and gains 1 resource | 每位调查员抽 1 张并获得 1 资源 | 维护 4.4。先抽牌，再获得资源 | `seq.draw` · `seq.effect.gain_resource` |
| Setup | 开局 | Setup 信封，含 14 个具名步（`choose_investigators` / `apply_trauma` / … / `game_begins`）。游戏设置期间禁止显现和反应能力触发。第 5 步准备本场就绪标记种类；第 8 步起手与调度调用 `seq.mulligan`；第 13 步按剧本难度摆放冒险参考卡正反面（简单/标准 `a`、困难/专家 `b`）；第 14 步后先卸下设置禁令，再让手里显现走 `seq.effect.revelation` | `seq.setup` |
| Resolution | 结局 | 冒险结束进入指定结局或无结局（`NO_RESOLUTION`），记录结局并转入 `seq.campaign(step: resolve_outcome)` | `seq.scenario.resolution` |
| Campaign | 剧本与幕间 | 剧本级信封，含 5 个具名步：`campaign_setup`（选难度/建初始混乱袋）、`resolve_outcome`（汇总胜利区 XP、创伤阵亡/发疯检查与具体冒险结局分支）、`interlude`（幕间节点读写剧本日志与抉择）、`purchase_window`（冒险间经验消费与牌组升级窗）、`scenario_transition`（阵亡/发疯换人与衔接下一场 `seq.setup`） | `seq.campaign` |

阶段信封本身是命名序列。阶段开始、阶段结束是该信封的时点，不另铸序列，也不收成 `seq.mythos`。  
一轮用游标指向阶段信封。第一轮游标直接指向调查。跳过阶段把游标移到下一阶段；重复阶段把游标移回该阶段开始。跳过阶段内某一步，阶段游标移过该具名步。见 [fp-cursor.md](fp-cursor.md)。

---

## 2. 现行 id 对照：有指代才留

| 现行 id | 本表 |
|---|---|
| 按来源拆的旧抽牌 id | 改钉 `seq.draw`。省略 `source` 时缺省取 `step.investigator.deck`；内部具名步 `draw_card` 承载单张抽取并统一调用 `seq.enter_hand` |
| `seq.enter_hand` · `seq.encounter.spawn` | 留。`seq.enter_hand` 是遭遇显现与玩家/弱点显现的唯一统一入口；敌人生成走 `seq.encounter.spawn` |
| `seq.effect.revelation` | 新钉。直接结算显现。参数只有一名具体调查员。游戏开始后手里的显现走本序列。每张手里显现调用 `seq.initiation` |
| `seq.mulligan` | 新钉。调度。起手抽牌走 `seq.draw`。`draw_card` 在调度期间将抽出的弱点直接移入 `opening_weakness`。调度牌进 `mulligan_aside`。结束时两区一次洗回 |
| 旧显现手续 id | 删出命名。所有入手/抽牌显现统一由 `seq.enter_hand` 调用 `seq.initiation`，全体 `revelation` 能力统一挂 `on seq.perform resolve` |
| `seq.initiation` · `seq.perform` | 新钉。发起是行动全程；perform 带行动类型 |
| `seq.play` · `seq.activate` · `seq.free` · `seq.reaction` | 删出命名。打出、激活、免费触发走 `seq.initiation`。现行已译反应的时点钩只进入该时点响应窗的收集；响应窗 resolve 逐条发起。`forbid_reaction` 挂在这次发起上 |
| `seq.initiation` | 删出命名。行动类型打在发起和 perform 上 |
| `seq.skill_test` · `seq.chaos.reveal` | 留 |
| `seq.chaos.return` | 新钉。放回混乱标记 |
| `seq.effect.apply` | 新钉。应用伤害 / 恐惧 |
| `seq.effect.move` · `seq.engage` · `seq.enemy.attack` · `seq.effect.evade` | 留 |
| `seq.keyword.*` · `seq.attack.alert` · `seq.attack.retaliate` | 删出命名。关键词是能力组索引，组内调用已有序列 |
| `seq.effect.deal` · `heal` · `gain_resource` · `lose_resources` | 留 |
| `seq.effect.discover_clue` | 留。发现是从地点拿到调查员上 |
| `seq.effect.place_clue` · `place_doom` · `seq.mythos.place_doom` | 删出命名。写入是搬标记。神话 1.2 只是放置毁灭的框架入口 |
| `seq.effect.exhaust` · `ready` · `discard_card` · `search` · `attach` | 留 |
| `seq.effect.shuffle` | 新钉。洗牌。`region` 是被洗的区域查询。可选 `from` 是并入的牌或区域查询。搜寻须洗、开局洗库、弃牌洗回牌库都走本序列 |
| `seq.effect.defeat` · `seal` · `release_seal` | 留 |
| `seq.effect.resign` | 撤退走激活；perform 带 Resign。淘汰另见 Elimination |
| `seq.interrupt.cancel` · `ignore` · `seq.replace.instead` | 留 |
| `seq.mythos.check_doom_threshold` | 留 |
| `seq.agenda.advance` · `seq.act.advance` | 改钉 `seq.advance`。场景与密谋共用推进手续 |
| `seq.investigator.eliminate` | 留 |
| `seq.draw.empty_piles_defeated` | 删出命名。双空留在抽牌内，再走击败 |
| `seq.encounter.resolve_card` | 删出命名。路由 |
| `seq.enemy.3_2` · `seq.enemy.phase_attacks` · `seq.enemy.resolve_location` | 删出命名。步骤壳或辅助 |
| `seq.mythos` · `seq.investigation` · `seq.enemy` · `seq.upkeep` | 新钉。四个阶段信封（具名步 `phase_begins` / … / `phase_ends`） |
| `seq.round` | 新钉。一轮信封（`round_begins` / 阶段游标 / `round_ends`） |
| `seq.framework.phase_boundary` | 删出命名。阶段开始 / 结束是对应阶段信封的时点 |
| `seq.ability.resolve` · `seq.initiation.resolve` | 旧工程帧。发起、perform 改钉 `seq.initiation` · `seq.perform` |
| `seq.effect.deal.assignable` | 删出命名。分配窗 |
| `seq.effect.register` · `unregister` | 删出命名。注册是原语 |
| `seq.zone.move` · `seq.defeat.leave_play` | 删出命名。离场是移牌过滤 |
| `seq.effect.reveal_location` | 删出命名。翻面 + 放线索 |
| `seq.skill_test.st_*` | 删出命名。检定拆步 |
| `seq.setup.*`（14 条拆步） | 收成单一信封 `seq.setup` + 14 个具名步（`choose_investigators`…`game_begins`） |
| `seq.act_agenda.resolve_back` | 删出命名。翻面 `set_face(face: b)` + `seq.perform(ability_kind: forced)` |
| `seq.campaign.resolve_outcome` | 删出命名。战役记录走原语 `chronicle_log` |
| `seq.scenario.trigger_resolution` | 并入 `seq.scenario.resolution` |
| `seq.effect.reveal` | 删出命名。显露牌面走原语 `set_face(face: faceup)` |
| `seq.effect.cancel_damage_horror` | 并入 `seq.interrupt.cancel`（`target_kind: damage_horror`） |
| `seq.effect.look_at` | 并入 `seq.effect.search`（`mode: look_at`） |
| `seq.effect.suffer_trauma` · `seq.effect.modify_xp` | 删出命名。战役持久属性变更走 `register(lifetime: while_in_campaign, ...)` |
| `seq.effect.modify_chaos_token` | 删出命名。检定期间混乱标记修正值变更走 `register(lifetime: duration, duration: this_skill_test, ...)` |
| `seq.gain_resource` · `seq.enemy.move` · `seq.enemy.defeat` · `seq.effect.damage*` | 别名，随正式 id |

---

## 3. 有指代，不另铸序列

| 指代 | 落在哪 |
|---|---|
| Draw / Resource / Move / Investigate / Fight / Engage / Evade / Play / Activate / Resign / Parley | 行动类型。打在发起和 perform 上。调查 / 攻击 / 躲避的 perform 再衍生检定标签 |
| Play / Activate / Free triggered ability / Reaction triggered ability | 发起种类。打出、激活、免费触发走 `seq.initiation`。发起时计入该能力的 `limit`。现行已译反应的时点钩只进入该时点响应窗的收集；响应窗 resolve 逐条发起，不另铸入口序列。`forbid_reaction` 挂在反应发起上 |
| Commit / 投入 | 技能检定 ST.2。列入检定内容，不另铸序列 |
| Assign damage / horror / 分配伤害 / 恐惧 | deal 内的确认。列入造成伤害 / 恐惧的内容，不另铸序列 |
| Apply chaos symbol effect(s) / 应用混乱符号效果 | 技能检定 ST.4 |
| Apply skill test results / 应用检定结果 | 技能检定 ST.7 |
| Attack of Opportunity / 借机攻击 | 敌人攻击，场合在 perform 付费之后、效果之前 |
| Put into play / 放入场 | 移牌。不是独立效果 |
| Enter play / Leave play | 移牌后的过滤 |
| Hunter / Patrol / Surge / Massive / Aloof / Peril / Hidden 等关键词 | 能力组索引。组内能力调用已有命名序列或 Register |
| Spend / 花费 | 与失去资源、失去行动同核，场合在付费 |
| Peril / Hidden 限制 | 父序列上的 Register |
| Place clue / 放置线索 | 搬线索标记。揭示地点后放线索也是这次写入 |
| Place doom / 放置毁灭 | 搬毁灭标记。神话 1.2、Doomed、卡面放置都走这次写入 |
| Remove doom / 移除毁灭 | 搬毁灭标记回供给池。推进密谋时清场上毁灭也走这次写入 |
| Act advances / Agenda advances / 场景推进 / 密谋推进 | 都是推进。哪一副牌在推进由当前牌给出，不拆序列 |
| Prevent clue / doom / 防止放置线索或毁灭 | 落在搬标记之前。减少或取消即将搬的点数，不另开序列 |
| Skip this phase / Repeat that phase / 跳过本阶段 / 重复该阶段 | 移动这一轮的游标。不另铸序列 |
| Skip a named step / 跳过具名步 | 移动该信封的游标，越过该具名步。不另铸序列 |
| Perform reveal now / 再揭示一张 | 移动检定游标到揭示。不另铸序列 |

---

## 4. 重写时停用

- 把未精简的条件句、步骤编号、路由、工程帧写成命名。
- 为同一指代再拆一条只换入口的序列。
- 按抽牌来源拆序列。抽遭遇牌走 `seq.draw`。
- 用命名序列冒充原语。
- 把行动铸成 `seq.action.*`。行动是整段发起。类型打在发起和 perform 上。
- 把关键词铸成 `seq.keyword.*`。关键词是能力组索引。
- 借机另铸 `seq.aoo`；进场另铸 `seq.effect.enter_play`。
- 按标记种类铸 `seq.effect.place_clue` · `seq.effect.place_doom`。放置、移除、防止都落在搬标记上。
- 按场景 / 密谋拆 `seq.act.advance` · `seq.agenda.advance`。推进是同一条手续。
- 为打出、激活、免费触发、反应触发各铸入口序列。四种都走发起。
- 为了挂时点，把具名步或判定步铸成 `seq.skill_test.st_*` 这类拆步序列。
- 按步号移动游标，或另铸 `seq.skip_phase` · `seq.repeat_phase`。改序、跳过、重复、回溯移动游标，目标是具名步或阶段信封。
