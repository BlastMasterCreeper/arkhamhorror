# NotZ / Revised Core · FP AbilitySpecIr 转译主线计划

> **任务**：AHLP-109 · 库存 + 转译主线（非一次译完全包）  
> **缩写**：**NotZ** = *Night of the Zealot*（勿写 ZotN）  
> **基线（已纠正）**：**Revised Core Set**（ArkhamDB **`rcore`** + 经典 **`core_encounter`**）  
> **对照**：`preferences.md` · [fp-ability-ir-schema.md](fp-ability-ir-schema.md) · [pi-catalog.md](pi-catalog.md)  
> **预览（活文档）**：[fp-rcore-translation-preview.md](fp-rcore-translation-preview.md) — 已译 id / **EN 原文** / kind / 短 IR / 189 分母进度  
> **绑定**：卡面描述文本一律是能力；`play` ∈ AbilityKind；Play 通道 1 action ∉ `costs`；Ask 只引 pi-catalog `kind`

---

## 0. 口径纠正（2026-12-09）

| 项 | 错误口径（已废） | 正确口径（现行） |
|---|---|---|
| 产品 | 把 **`core_2026*`** 当成「NotZ 基础游戏」 | **Revised Core Set**（`rcore` / NotZ revised） |
| 遭遇剧本 | Spreading Flames / Smoke and Mirrors / Queen of Ash | **The Gathering / The Midnight Masks / The Devourer Below** |
| 进度分母 | imported 有正文 **164**（74+92 口径混用） | 有能力正文 **189**（见 §2） |
| B1–B13 体量 | 对 **12xxx** 推进「剩余 79/164」 | **几乎全部打在错误包上**；对 rcore **有效重叠 ≈ 1 张**（见 §2.4） |

**已停**：对 `core_2026*` 的体积转译（含未提交的 B14 WIP，已丢弃）。  
**未停**：`ability_ir` 里已落地的 schema / Cond 可组合改造（仍有效，只是样例卡多数不属于本基线）。

---

## 1. 「NotZ / 基础游戏」口径（钉 Revised Core）

| 说法 | 数据锚 | 本主线？ |
|---|---|---|
| **NotZ / Revised Core（现行）** | 玩家：**`rcore`**（116，全为 `duplicate_of` 桩）+ 遭遇：经典 **`core` / `core_encounter`**（80 面） | ✅ **唯一范围** |
| Core Set (2026) | `core_2026` + `core_2026_encounter` | ❌ **另一产品**；已做 fixture 仅作 schema 样例库存，**不计**本主线完成度 |
| Return to NotZ | `rtnotz` | ❌ 不在本盒 |
| 其它 Cycle（仅为 rcore 替牌原码） | 见 §2.2 十三张替牌 | ✅ **正文源**要拉，但 **不算**另开 cycle 主线 |

**产品构成（ArkhamDB）**：

| 层 | 内容 |
|---|---|
| `packs.json` | `rcore` · name *Revised Core Set* · **`size`: 195** |
| 玩家文件 | upstream `pack/core/rcore.json`：**116** 条（`015xx`/`016xx`，均 `duplicate_of` → 原码） |
| 遭遇文件 | upstream `pack/core/core_encounter.json`：**80** 面（`011xx`；剧本仍挂 `pack_code: core`） |
| size 对齐 | 116 + 80 面 = **196** 面；**01121a/b** 作一张双面 → **195**（与 meta size 一致） |

**本仓现状（R0 ✅ 2026-12-09）**：已同步 `pack/core/{rcore,core,core_encounter}.json` + 十三替牌原包；`imported/rcore.json`（116，桩已展开）+ `imported/core_encounter.json`（80）；加载入口 `ArkhamDbCardLoader.load_revised_core()`。

### 1.1 数据路径（R0 已落地）

| 层 | 路径 |
|---|---|
| 源 pack | `data/arkhamdb/pack/core/rcore.json`（116）· `core.json`（104，解析/参照）· `core_encounter.json`（80） |
| 替牌原码 | `pack/dwl/{bota,litas,tece,wda}` · `pack/ptc/{ptc,tpm}` · `pack/tcu/bbt` · `pack/tde/wgd` · `pack/return/rtdwl` · `pack/investigator/har` |
| 导入层 | `imported/rcore.json`（**116**）· `imported/core_encounter.json`（**80**）· `imported/core.json`（104，参照） |
| 旧错误锚 | `pack/core/core_2026*.json` / `imported/core_2026*` — **仅历史 / schema 样例**；**不要**当本主线分母 |

### 1.2 玩家池 vs 经典 core

| | 数 |
|---:|
| 经典 `core` 玩家条目 | 104（含 **01000** Random Basic Weakness） |
| `rcore` 玩家条目 | **116** |
| 相对经典 | **去掉 01000**；**加入 13** 张扩展升级/替牌（§2.2）；其余为经典玩家牌重印桩 |

遭遇与经典 core 盒相同（NotZ 三场），**不是** 2026 新剧本。

---

## 2. 盘点计数（2026-12-09 · upstream Kamalisk 快照）

| 包 | 条目 | 有能力正文 | 无正文（不计 IR） | 说明 |
|---|---:|---:|---:|---|
| 玩家 `rcore`（解析 `duplicate_of`） | **116** | **113** | 3 | Leather Coat / Bulletproof Vest / Elder Sign Amulet |
| 遭遇 `core_encounter` | **80** 面 | **76** | 4 | Study / Hallway / Rivertown / Ghoul Minion |
| **合计（面）** | **196** | **189** | 7 | meta size **195**（01121a/b 合一） |

**进度口径（本主线）**：分母 = **有能力正文 189**（或按「需 AbilitySpec / 关键词挂载登记」的卡面集合，空正文 7 张直接标 N/A）。以封闭 AbilitySpecIr + `ability_ir` fixture 为准。

### 2.1 类型拆分

**玩家（116）**：investigator 5 · asset 59 · event 31 · skill 10 · treachery 8 · enemy 3  

**遭遇（80）**：location 24 · enemy 21 · treachery 16 · agenda 8 · act 7 · scenario 3 · asset 1  

**遭遇组**：`torch` / `arkham` / `tentacles` + cultists / ghouls / striking_fear / pentagram / chilling_cold / nightgaunts / agents_of_* / rats / ancient_evils / locked_doors

### 2.2 十三张替牌（rcore 有、经典 core 玩家包无）

| rcore | → 原码 | 原包 | 名 |
|---|---|---|---|
| 01683 | 03230 | tpm | First Aid |
| 01684 | 02261 | wda | "I've had worse…" |
| 01685 | 60227 | har | Seeking Answers |
| 01686 | 06279 | wgd | Old Book of Lore |
| 01687 | 03031 | ptc | Lockpicks |
| 01688 | 03234 | tpm | .41 Derringer |
| 01689 | 51007 | rtdwl | Rite of Seeking |
| 01690 | 03236 | tpm | Scrying |
| 01691 | 02308 | litas | Aquinnah |
| 01692 | 05324 | bbt | Eucatastrophe |
| 01693 | 02194 | bota | Emergency Cache（升级） |
| 01694 | 02158 | tece | Charisma |
| 01695 | 02157 | tece | Relic Hunter |

另：rcore 仍保留经典 **01088** Emergency Cache（`01588`→`01088`），与升级 **02194** 并存。

### 2.3 完整 id（转译用原码 / 遭遇码）

**玩家原码（116）** — 转译键建议用 `duplicate_of` 原码（规则文本所在）；展示可用 `015xx`：

```
01001–01103（缺 01000）
+ 02157 02158 02194 02261 02308 03031 03230 03234 03236 05324 06279 51007 60227
```

**遭遇（80 面）**：

```
01104–01182（含 01121a / 01121b）
```

### 2.4 与已有 AbilitySpecIr fixture 的重叠

栈上 `ability_ir` fixture 卡号以 **12xxx（core_2026）** 为主；相对 Revised Core：

| 类 | 结论 |
|---|---|
| **真重叠（同规则文本/同原码）** | **`01088` Emergency Cache**（样例；`12089` 仅为 core_2026 重印桩别名）。升级 **02194** 尚无独立 fixture。 |
| **core_2026→rcore 的 `duplicate_of` 桩** | pack 内约 **17** 张桩指向 rcore 宇宙原码（如 12020→01020）；**未**做体积 IR（空桩跳过） |
| **仅同名异卡** | 如 Downtown / Northside / Southside：**2026 剧本地点 ≠ NotZ 地点**，**不算**重叠 |
| **B1–B13 体量卡** | **≈80+ 张 12xxx** 属于 Core Set (2026)，**不属于**本基线完成度 |

**因此**：先前「已交付 85 / 剩余 79（分母 164）」是对 **错误包** 的进度；对本基线应视为 **≈1 / 189** 真覆盖（外加 Cond/schema 基建），**188** 张有正文卡仍待按 rcore 计划重排。

栈上非本盒样例：**10069**（Hemlock Vale）仍可留作 Double/FAQ 机制样，**不计** NotZ/rcore 进度。

---

## 3. 推荐转译顺序（按 rcore 重排 · 体积已停）

按 **schema 已够用 → 小扩白名单 → 大缺口**；**先同步数据**，再按经典 NotZ 玩家/遭遇切批。勿再扫 `12xxx` 体积。

| 批 | 优先 | 典型 | 理由 |
|---|---|---|---|
| **R0** ✅ | 数据 | sync `rcore,core,core_encounter` + 13 替牌原包；`imported/rcore`+`core_encounter`；`load_revised_core()` | 2026-12-09 已落地 |
| **R1** ✅ | 最简玩家打出 | **01588**/01557/01693/01564/01537/01522/01552 | Gain/Draw/Discover/Ask；预览 [fp-rcore-translation-preview.md](fp-rcore-translation-preview.md) |
| **R2** ✅ | 玩家反应 + NotZ 地点 | **01526**/543/546/575 · **01126**/128/130/131/113/114 | place_token / Ask 抽 / evade·fail 反应 / 地点 action·Forced |
| **R3** ✅ | 经典通用 + NotZ 显现 | **01551**/579/597/523/565/578 · **01166**/162/163/155 | Fight agility / fail-by≤2 / Cancel / 自动躲避 / place_doom / fail-by-each / heal Ask |
| **R4** ✅ | 武器 / 盟友 / 签名打出 | **01516**/586/587/518/576/533/521/513 | Fight ammo / DiscardSelf / 自动躲避 / investigate shroud / Milan / Guard Dog / Dark Memory |
| **R5** ✅ | 十三替牌 | **01683**/684/685/687/688/689/691/692 + grant 694/695；deferred 686/690 | SucceedBy；First Aid And heal；Lockpicks/Derringer；Aquinnah divert |
| **R6** ✅ | NotZ 遭遇续 | **01115**/121a/122/124/133/134/135/136/149/150 + grant 116/118/119 | Resign / Your House And / Hunting Shadow Ask / False Lead / Woods·Graveyard Forced |
| **R7** ✅ | 关键词-only | **01159**/1161（Ravenous Ghoul / Swarm of Rats） | 挂载登记（Hunter / Prey），不造空 AbilitySpec |
| **R8** ✅ | 玩家事件 + 遭遇敌人/地点 | **01524**/580/584/583 · **01137**/139/140/141/169/180/181/151 | Dynamite `any_of`+`And` / Lucky ST.6 WOULD / Close Call `ProjField::Traits` / Parley 胜利区 / Acolyte 进场 / Arkham Woods 离开取消 |
| **R9** ✅ | 玩家基础支援 + 弱点敌人 | **01559**/517/534/549/562/577/528/519/530/540/544/547/545/582/527/535/558/573/601/602 | 5 张资源加值天赋 / Beat Cop↑ / Magnifying Glass / Switchblade / Derringer(0) / Burglary / Aquinnah(1) / Police Badge / Medical Texts / Forbidden Knowledge / Scavenging / Mob Enforcer / Silver Twilight Acolyte |
| **R10** ✅ | 技能卡 + 调查员 + 搜寻/看牌 | **01525**/539/553/567/581/589–592 + grant 593 · **01501–01505** · **01531**/532/561/563/570/686/690 + **01127**/129 | 铸造 `AbilityKind::Skill` / `[elder_sign]` 独立 IR / `seq.effect.search` & `look_at`（补齐 R5 01686/01690） |
| **R11** ✅ | 剩余全部玩家卡（玩家池清零） | **01506**/507/509/510/511/512/514/515/520/529/536/538/541/542/548/550/554/555/556/560/566/568/569/571/574/585/596/598/599/600/603 + grant 508 | **玩家池 `rcore.json` 113/113 清零**（31 IR + 1 grant） |
| **R12** ✅ | 剩余全部 NotZ 遭遇卡（全盒清零） | **01117**/132/152–154/156 · **01158**/164/165/167/168/171/173/174/176/178/182 · **01121b**/138/157/170/172/175/177/179 · **01105–110**/123/143–148 + grant 104/120/142 | **遭遇池 `core_encounter.json` 76/76 清零**（38 IR + 3 冒险参考卡 grant）→ **全盒 189/189 完成** |

**关键词-only**：正文仅关键词 → 不造空 `AbilitySpecIr`；进度标「挂载，非卡面 IR」。

历史 B1–B13（12xxx）清单见 §5，**只作 schema 回归样例**，不写入 rcore 完成计数。

---

## 4. Schema / 运行时缺口（开译前会撞）

| 缺口 | 影响 | 状态 |
|---|---|---|
| 本仓缺 `rcore`/`core_encounter` 同步 | 无法按原码 imported 竖切 | ✅ R0 已解除 |
| Nest 白名单 | 按卡扩 `NEST_FLOW_WHITELIST` | 续扩 |
| `SkillTest.test_kind` 写入世界 | 反应 condition | schema 有；运行时仍缺 |
| Ask `kind` 只引 pi-catalog | 分配/二选一 | 禁自造 kind |
| Cond 可组合 | 新卡只用 Val+eq/cmp；禁短语 flat | ✅ 已落地 |
| Group limit / end_turn hook / Constant Grant | 地点与常时 | 未封则跳过或另案 |
| 旧 `core_2026` 体积进度 | — | **作废**；勿再当作剩余队列 |

---

## 5. 已交付批次（历史 · 错误包 `core_2026*`）

> 以下批次曾按错误分母 **164** 推进。**保留作 fixture/schema 资产**；**不计入** Revised Core 完成度。

### B1–B13（摘要）

| 批 | 代表卡（12xxx） | 备注 |
|---|---|---|
| B1 | 12048/12054/12018 | |
| B2 | 12036 | |
| B3 | 12102–12104 | |
| B4 | 12124/12128 + 12089←01088 | **唯一切入 rcore 的真重叠** |
| B5–B9 | 显现/地点/Fight 等 | 均为 2026 剧本/玩家 |
| B10–B13 | 组合 Cond 体量 | 停于 B13；**B14 未提交已丢弃** |

历史「B13 后剩余 79/164」→ **作废**。

### Cond 可组合 ✅（短语 flat 已清）

| 层 | 内容 |
|---|---|
| **CondTagged** | `all`/`any`/`not` + `eq`/`cmp`/`created_eq` + 检定标签 |
| **Val** | `lit`/`ref`/`step`/`proj`/`location_of`/`zone_of`/`char`/`count`/`memory` |
| **CondFlat** / `*_at_least` | **仅**检定糖（含 `succeed_by_at_least`）；**保留** normalize/标签；**转译少用**——优先显式 `cmp(step.succeed_by, ge, lit n)` / `all`；等测试验证后再考虑用糖缩短文本 |

详见 schema §4 · hard-rules §0 · `internal/cond-composable-redesign-12102.md`。

### 现行进度（纠正后 · Revised Core）

| 口径 | 数 |
|---|---:|
| 有能力正文（分母） | **189** |
| **已交付（R1–R12 AbilitySpecIr）** | **178** |
| 关键词/Grant 挂载 | **11**（01694/01695 · 01116/118/119 · 01159/1161 · 01508 · 01104/1120/1142） |
| **仍未完成（正文卡）** | **0**（178 IR + 11 grant = **189 / 189** ✅） |
| 错误包上已有 12xxx fixture（不计分母） | ~85（B1–B13 + 样例） |
| 活预览 | [fp-rcore-translation-preview.md](fp-rcore-translation-preview.md) |

### R1 ✅ · 最简玩家打出（2026-12-09）

| 卡 | 要点 |
|---|---|
| **01588** | =01088 Emergency Cache 别名 |
| **01557** Hot Streak | Gain 10；resource 3 |
| **01693** Emergency Cache↑ | Seq Gain 3 + Draw 1 |
| **01564** Drawn to the Flame | Then 序列组：encounter draw → Discover 2 |
| **01537** Working a Hunch | Fast；Discover 1 |
| **01522** Evidence! | Fast；defeat `after` / `timing_word=after`；`controller_of(cause_source)==controller` → Discover 1 |
| **01552** Sneak Attack | Ask exhausted enemy → `seq.effect.deal` damage 2 |

Fixture + `imported/rcore.json` 字段 `ability_spec_ir`；测 `rcore_r1_simplest_player_plays_load`。

### R2 ✅ · 玩家反应 + NotZ 地点（2026-12-09）

| 卡 | 要点 |
|---|---|
| **01526** Extra Ammunition | Ask Firearm → place_token ammo×3 |
| **01543** Cryptic Research | Fast；Ask 调查员 → draw 3 |
| **01546** Pickpocketing | evade `after` / `timing_word=after` + exhaust → draw 1 |
| **01575** Rabbit's Foot | `(seq.skill_test.st_6_determine, after, timing_word=after)` + fail∧performing=controller + exhaust source → draw 1 |
| **01126** Southside | action draw 3；once/game |
| **01128** St. Mary's | action heal damage 3；once/game |
| **01130** Downtown | action gain 3；once/game |
| **01131** Downtown | action heal horror 3；once/game |
| **01113** Attic | move `after` / `timing_word=after` dest=source → horror mover |
| **01114** Cellar | move `after` / `timing_word=after` dest=source → damage mover |

测 `rcore_r2_player_and_locations_load`；预览已同步。

### R3 ✅ · 经典通用 + NotZ 显现（2026-12-09）

| 卡 | 要点 |
|---|---|
| **01551** Backstab | `action_type: fight`；展开 Register Fold（attack_damage add +2 · this_skill_test）→ `flow` `seq.skill_test` → deal base 1；禁 factory template / `seq.action.fight` / deal.`damage_bonus` |
| **01579** Look what I found! | Fast；`(seq.skill_test.st_6_determine, after, timing_word=after)`；failed ∧ fail_by≤2 + investigation → Discover 2（无 ≥1 地板；依赖有意义差值） |
| **01597** Paranoia | lose_resources `all:true` |
| **01523** Dodge | attack `simultaneous` / `timing_word=would` + 同地点 → Cancel（个人版 *would attack*） |
| **01565** Ward of Protection | `(seq.enter_hand, simultaneous, timing_word=when)`；个人版 *when you draw out* /「抽出时」（牌在过渡区）；treachery ∧ ¬weakness → Cancel revelation + horror |
| **01578** Cunning Distraction | `seq.effect.evade` `automatic` 各地点敌人（不进行躲避尝试；Action=能力属性） |
| **01166** Ancient Evils | `Then(place_doom@agenda → agenda.advance)`（放置成功才阈值检测） |
| **01162** Grasping Hands | agility(3)；`in_st_7_batch` 失败支 `seq.effect.deal` kind damage amount=fail_by（FAQ 2.23 合并） |
| **01163** Rotting Remains | willpower(3)；`in_st_7_batch` 失败支 `seq.effect.deal` kind horror amount=fail_by（FAQ 2.23 合并） |
| **01155** Arkham Woods | Ask heal damage\|horror；once/turn |

Schema：`StepField::FailBy`；`ProjField::IsWeakness`；Nest 加 `seq.effect.evade`。测 `rcore_r3_fight_cancel_revelation_locations_load`；预览每卡 **EN**。

### R3 勘误 · Then 显式（2026-12-09）

纸面 **Then,** 不得压成普通 `Seq`。`EffIr::Then` 接合**前后序列组**：`{ "then": { "before", "then" } }`。（1）两侧是序列组，非仅双叶；（2）前组不可被 After 嵌套；（3）仅前组成功结算（CREATED≥1）才跑后组。**01564** / **01565** 用此形（曾误用数组 / Seq / `first`）。

### R4 ✅ · 武器 / 盟友 / 签名打出（2026-12-09）

| 卡 | 要点 |
|---|---|
| **01516** .45 Automatic | ammo Fight +1/+1 |
| **01586** Knife | Fight +1；DiscardSelf Fight +2/+1 |
| **01587** Flashlight | supply Investigate；`after_st_1_frame` Register FoldStat SHROUD −2 · THIS_SKILL_TEST（**禁** `shroud_modifier`） |
| **01518** Beat Cop | Constant +1 combat = `register` FoldStat `WHILE_IN_PLAY`；free DiscardSelf → Ask 敌伤 1 |
| **01576** Stray Cat | free DiscardSelf → Ask `traits:{none:[Elite]}` 自动躲避（**禁** `elite`/`trait_exclude`） |
| **01533** Dr. Milan | Constant +1 intellect FoldStat `WHILE_IN_PLAY`；investigate success `after` / `timing_word=after` → gain 1 |
| **01521** Guard Dog | `seq.effect.deal` `simultaneous` / `timing_word=when`；Cond `includes(subjects,source)` ∧ `causing_flow=seq.enemy.attack` ∧ `damage>0` → 伤 `kind:damage` `target:{causing:{land:seq.enemy.attack,step:subject}}`（最近祖先攻击信封；承受键统一 `target`） |
| **01513** Dark Memory | `Then(place_doom@agenda → agenda.advance)` + 回合末手牌 `forced:0`（reveal & 2 horror） |

Schema：`CostIr::DiscardSelf`。测 `rcore_r4_weapons_allies_signature_load`。

### R5 ✅ · 十三替牌（2026-12-10）

| 卡 | 要点 |
|---|---|
| **01683** First Aid | supply → Ask investigator/Ally → And heal damage+horror |
| **01684** I've had worse | Fast `seq.effect.deal` `simultaneous` / `timing_word=when`；Ask `assign_amount` `max_total: 5` + `amount_leg`/`in:legs`/`controlled_by` → `seq.effect.cancel_damage_horror`（handler 拆封减少）；Then 获资源；0 点不结算 |
| **01685** Seeking Answers | Investigate + ST.7 Ask `assign_amount` `max_total: 2`（本地点∪连接地点线索份额）→ instead discover `memory:clue_shares` |
| **01686** Old Book of Lore | **deferred**（search / immediate play） |
| **01687** Lockpicks | exhaust Investigate；`skill_agility` Fold；`after_st_6_after_window` not succeed-by≥2 → remove supply |
| **01688** .41 Derringer | ammo Fight +2；`damage_bonus_gate:succeed_by_at_least:1`；ST.7 succeed-by≥3 may additional action |
| **01689** Rite of Seeking | charge Investigate willpower +2；ST.7 +1 clue（符号 end_turn 缺口） |
| **01690** Scrying | **deferred**（look-at） |
| **01691** Aquinnah | enemy.attack `simultaneous` / `timing_word=when`；exhaust+horror → cancel attack_damage + Ask divert |
| **01692** Eucatastrophe | Fast ST.3 Reveal；cancel token `treat_as:elder_sign` |
| **01693** | （R1 已译） |
| **01694** Charisma | **grant** 额外 ally slot |
| **01695** Relic Hunter | **grant** 额外 accessory slot |

Schema：`StepField::SucceedBy`；转译样例用显式 `cmp`（`succeed_by_at_least` 机器仍保留）。测 `rcore_r5_replacement_cards_load`。

### R6 ✅ · NotZ 遭遇续 torch→arkham→tentacles（2026-12-10）

| 卡 | 要点 |
|---|---|
| **01115** Parlor | Resign（Lita/barrier 另案） |
| **01121a** Predator or Prey? | Resign |
| **01122** Time Is Running Short | Resign |
| **01149** Main Path | Resign |
| **01124** Your House | once/turn And draw+gain（Priest spawn redirect 缺口） |
| **01134** Northside | spend 5 → discover 2 from token pool |
| **01135** Hunting Shadow | Ask spend clue **or** take 2 damage |
| **01136** False Lead | clues=0 → Surge；else intellect(4) fail-by place clue |
| **01150** Arkham Woods | Forced enter willpower(4)；fail → damage+horror |
| **01133** Graveyard | Forced enter willpower(3)；fail → horror **or** move Rivertown |
| **01116**/118/119 | **grant** Hunter/Retaliate/Prey · Spawn |

测 `rcore_r6_notz_encounter_continuation_load`。

---

## 6. 每卡 DoD（FP IR）

1. 封闭 JSON 可 `load_ability_json`（`deny_unknown_fields`）  
2. 无糖 `trigger`；hook=`(flow_id, slot)`；成功/检定种类在 condition  
3. `play` 通道 1 action **不**进 costs；additional to play 的 action **进** costs  
4. Ask 仅 `kind` ∈ pi-catalog  
5. 效果叶 = Nest 白名单 / Seq / If / Ask / Empty / Pass  
6. 文档样例 + Rust fixture round-trip  
7. **卡号属于 rcore 宇宙**（`015xx`/`01xxx`/`011xx` 或 §2.2 替牌原码）

---

## 7. 变更

| 日期 | 说明 |
|---|---|
| 2026-12-09 | 初稿（**错误**）：范围钉 `core_2026*`；分母 164 |
| 2026-12-09 | B1–B13 在错误包上推进；Cond 可组合落地 |
| 2026-12-09 | **纠正**：基线改为 **Revised Core（rcore + core_encounter）**；合计面 196 / meta 195 / 有正文 **189**；与 fixture 真重叠 ≈ **01088**；停止 `core_2026` 体积转译；丢弃 B14 WIP |
| 2026-12-09 | **R0**：同步 `rcore`+`core`+`core_encounter`+替牌原包；`import` 展开 `duplicate_of`/`back_link`；`imported/rcore` 116 · `core_encounter` 80；`load_revised_core()` |
| 2026-12-09 | **R1**：7 张最简玩家打出（01588/557/693/564/537/522/552）；分母 189 → 已交付 7 / 剩 182；镜像 `ability_spec_ir` |
| 2026-12-09 | 新增活预览 [fp-rcore-translation-preview.md](fp-rcore-translation-preview.md)（R1 索引 + 短 IR；每批同步） |
| 2026-12-09 | **R2**：10 张（01526/543/546/575 + 01126/128/130/131/113/114）；累计 **17**/189 剩 **172**；预览已同步 |
| 2026-12-09 | 预览每卡补 **EN 原文**（与 IR 并列；R1+R2 已回填；后续批次必带） |
| 2026-12-09 | **R3**：10 张（01551/579/597/523/565/578 + 01166/162/163/155）；`FailBy`/`IsWeakness`/`seq.effect.evade`；累计 **27**/189 剩 **162**；预览每卡 EN |
| 2026-12-09 | **Then 显式**：`EffIr::Then`；01564/01565 Seq→Then；**R4** 8 卡（01516/586/587/518/576/533/521/513）+ `DiscardSelf`；累计 **35**/189 剩 **154** |
| 2026-12-09 | Then 精化：前后序列组 `{ before, then }`；前组不可 After 嵌套；01564/01565 同步 |
| 2026-12-09 | 硬规则清单：And/Inline；审计已译 IR；01693 And；假 Nest 降级 |
| 2026-12-09 | **全量对账**：35 卡（rcore+core_encounter）Then/And/Nest§4.0.5；预览从 fixture 重生；core_encounter 镜像同步 |
| 2026-12-09 | 卡面 IR 去掉 nest/inline；仅 Flow 叶；nest=相对父帧运行时 |
| 2026-12-10 | **R5**：替牌 8 IR + 2 grant + 2 deferred；`SucceedBy`；累计 **43**/189 剩 **146** |
| 2026-12-10 | **R6**：NotZ 遭遇续 10 IR + 3 grant；累计 **53**/189 剩 **136** |
| 2026-12-10 | **fix 01579**：失败类 timed Fast hook `AFTER` → `ST_6_DETERMINE` |
| 2026-12-10 | **澄清 01579**：纸面 *after* ≠ 信封 `AFTER`；硬规则补 timed Fast 与 reaction 同座；**不**恢复 `AFTER` |
| 2026-12-10 | **01579**：hook.slot 恢复 **AFTER**（timed Fast；非 ST_6_DETERMINE） |
| 2026-12-10 | **01579 澄清**：纸面 After = 检定第六步 → `ST_6_DETERMINE`（非信封 AFTER） |
| 2026-12-10 | **01579**：保留 AFTER；可拆信封 → `(seq.skill_test.st_6_determine, after, timing_word=after)`（bug=flow_id） |
| 2026-12-10 | **裁决**：`st_N_*` 编号；Joe/01533/01575/01579/Sticky → `(st_6_determine, after, timing_word=after)` |
| 2026-12-10 | **01523 Dodge**：hook WHEN → WOULD（取消攻击 PreImpact） |
| 2026-12-10 | **01565 Ward**：`(seq.draw.encounter.g1_draw, simultaneous, timing_word=would)`；可拆 draw 步 + nest |
| 2026-12-10 | **01578 Cunning**：不进行躲避尝试；Action=能力属性；IR `seq.effect.evade` `automatic` |
| 2026-12-21 | **01684**：*up to 5* 在 Ask `max_total`；flow 不带上限。hook 仍 WOULD |
| 2026-12-21 | **01684**：命名流程 `seq.effect.cancel_damage_horror`；handler 拆封减少。hook 仍 WOULD |
| 2026-12-21 | **01684**：WOULD + `seq.effect.reduce`（纸面 Cancel 统称）；FAQ 2.12 候选含控制支援 |
| 2026-12-19 | **多目标 PI 通用化**：01684 = `assign_amount` + `amount_leg`/`in:legs`（点数≠`subjects`）；禁 `candidates.assigned` |
| 2026-12-22 | **伤害一律 Assign**：已译 IR 效果与 hook 改 `seq.effect.deal`；废 `take_damage` / `take_horror` / `deal.assignable` |
| 2026-12-23 | **时点字段拆分**：`slot`/`phase` 只写 `simultaneous` / `resolve` / `after`；原用语进 `timing_word`；大小写统一小写 |
| 2026-12-23 | **01565**：个人版改为抽出 / draw out；抽出时牌在过渡区。抽取仍是流程开始 |
| 2026-12-23 | **01565**：hook 改订 `seq.enter_hand` 同时拍；不再订 `g1_draw` |
