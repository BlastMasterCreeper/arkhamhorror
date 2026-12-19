# FP 基础规则总览（AHLP-26 · P0–P6）

> **日期**：2026-12-01  
> **口径**：先把现有基础规则 FP 化；卡面竖切丰富后置。无 UI。  
> **计划**：[`fp-base-rules-plan.md`](fp-base-rules-plan.md) · **prefs**：[`../preferences.md`](../preferences.md)  
> **代码**：`arkham_rules/`（Rust）对照 `rules/` + `core/timing`（GDScript）

本轮把 GD 侧已有的基础核薄切进 `arkham_rules`，形成可测的函数内核。卡面 Composition 丰富、PI 表填满、gdext 全量桥接都后置。

---

## 1. 结论

| | |
|---|---|
| **状态** | P0–P6 均已合入 `main`（#118–#125） |
| **形状** | `Data = Board × Facts × Constraints × Limits × Framework × Seats`；突变唯一经 `Intent` + CREATED dry-run |
| **运行** | 命名流程 = `seq::SeqRuntime` 信封 + Catalog/Eff；卡面正文仍走 Composition（本阶段未铺满） |
| **检定** | ST.1–8 线性拉链；ST.4 **nest** 符号能力；Reveal another **再入** ST.3（禁 while） |
| **发起** | Pay → AOO stub → Resolve；多路径 / 共付 / 槽位 PI 已有薄壳 |

---

## 2. PR 地图

| PR | 切片 | 要点 |
|---|---|---|
| [#118](https://github.com/BlastMasterCreeper/arkhamhorror/pull/118) | P0 ST spine | `skill_test` ST.1–8 线性；`Control.SkillTest` |
| [#119](https://github.com/BlastMasterCreeper/arkhamhorror/pull/119) | P1 draw | `draw_investigator` 核 |
| [#120](https://github.com/BlastMasterCreeper/arkhamhorror/pull/120) | ST4 nest 口径 | GD+docs：框架步 nest，非 ST3↔ST4 while |
| [#121](https://github.com/BlastMasterCreeper/arkhamhorror/pull/121) | P2 engage | Auto/Effect + Divert `SuppressAutoEngage` |
| [#122](https://github.com/BlastMasterCreeper/arkhamhorror/pull/122) | P3 framework | `FrameworkCursor` 阶段游标 |
| [#123](https://github.com/BlastMasterCreeper/arkhamhorror/pull/123) | P4 chaos | `ChaosBag` + SymbolTable；接 ST.3/ST.4 |
| [#124](https://github.com/BlastMasterCreeper/arkhamhorror/pull/124) | P5 cost/damage/action | Uses/exhaust；deal+defeat nest；fight/invest/evade/move |
| [#125](https://github.com/BlastMasterCreeper/arkhamhorror/pull/125) | P6 seq Timing | `SeqRuntime` WOULD/WHEN/RESOLVE/AFTER + TimingBus 日志 |

---

## 3. 模块一览（`arkham_rules`）

```text
world / intent / legal / query     Data 地基、唯一写入、Guard、FoldStat
eff / catalog / host               Eff 子集、Catalog 壳、gdext 会话薄桥
amount                             AmountPlan：建→折→Assign(PI)→settle
initiation                         PLAY_CARD 路径、Pay/共付、槽位、Chuck
characteristic / slot              特征查询、槽座位 φ
skill_test + chaos                 ST 拉链 + 混乱袋 / 符号 nest
draw / engage / framework          玩家抽、交战核、框架游标
cost / damage / action             P5：Uses·exhaust、伤恐+击败、行动核
seq                                P6：命名流程栈 + TimingBus
mount                              统一挂载开火：规则自带 + 关键词同路径
zone                               广义移动 + LEAVE_PLAY 同时组清理
```

### 3.1 已落地行为（薄切）

| 域 | 行为 | 明确非范围 |
|---|---|---|
| **ST** | 线性 ST1…8；袋揭示；ST4 nest 符号；bless 再揭示 | ST.7 Composition；Commit PI；60406 Divert 步进器 |
| **抽牌** | 玩家 deck→hand；空库薄洗弃 | 遭遇抽 / 显现 G3–G4 |
| **交战** | 命题 ± 入威胁区；Auto 跳过 aloof/exhausted/Divert | Prey PI、Massive 虚拟、seq nest 外壳 |
| **框架** | 阶段游标 + round | Setup、行动环细节 |
| **费用** | 资源 FoldCost；exhaust；Uses→Pay；共付 PI | 其它 token 费种扩展 |
| **伤害** | DETERMINED deal；阈值击败 nest leave-play | Assign 分摊 PI；资产/调查员完整退场路由 |
| **行动** | fight/investigate/evade nest ST；move/move_to；AOO stub + SkipAoo | 真 AOO 攻击 nest；自动躲避核 |
| **seq** | 信封时点、`offer_slot`、LIFO nest、bus 日志 | Eligibility COLLECT / ResponseWindow |
| **mount** | 开局挂 auto-engage；关键词挂 Hunter；时点 emit→条件→nest；move 后 colocation | Patrol；全图猎手寻路；Register 持久化到 Data |
| **zone** | `zone_move`：场上→场外时同时组 token→pool / 弃附属 / lasting 过期；击败退场走此路径 | Seal 释回袋；完整去向路由 |
| **attack** | INIT_2B AOO nest opportunity（SkipAoo Divert） | 敌军阶段攻击 / Retaliate / Alert |
| **location** | 进未揭示地点 nest 翻开+放线索 | 连接图完整揭示链 |
| **draw #8** | 双空库 nest empty_piles_defeated | 完整淘汰清理同时组 |
| **priority** | `PriorityQueue` + 遭遇档位常量（100/95/90/80/75）；mount 同 emit 按 priority 出队 | ResponseWindow COLLECT |
| **encounter** | draw + peril/when/rev/g4/after；spawn nest；显现薄 nest；空库洗 | 显现真 Composition；Hidden |
| **keywords** | Hunter / Patrol @ 3.2；Surge @ after card | Retaliate / Alert / Massive |

### 3.2 关键裁决（本轮踩过）

- **ST4**：框架步；符号能力 **nest**；Reveal another → 再入 ST.3（prefs / #120）。
- **预见手镜（60406）**：只提前**首次** ST.3；ST.4 仍在 Commit 后。
- **发起序**：Pay → AOO → Resolve；Commence 只是时点包装。
- **击败**：成功后 **nest** 退场（广义移动），不内联进 deal 叶。
- **移动三分**：狭义 `move`（连结）/ `move_to`（无视连结）/ 地点交换（原子，≠ 两次 MoveCard）。
- **命名流程 ≠ 卡面**：卡面是 Composition；禁止 `seq.card…`。

---

## 4. 运行时草图

```text
FrameworkCursor / Action / Initiation
        │
        ▼
  SeqRuntime.run / nest          ← P6 信封
   ├─ WOULD / WHEN（或 offer_slot）
   ├─ RESOLVE：handler / Eff / 内核
   │     ├─ skill_test（可再 nest 符号）
   │     ├─ draw / engage / move / deal…
   │     └─ Catalog Eff（Do/Seq/If/Nest/Ask）
   └─ AFTER → TimingBus.emit（日志；LISTENER 后置）
        │
        ▼
  Intent[] → commit / dry_run → Snapshot'
```

Initiation 打出不占 `seq.card…`：有效性随拍 → Pay → AOO stub → Resolve（支援进场 / 事件 limbo→正文→框架弃）。

---

## 5. 与 GD 对照

| GD | FP 现状 |
|---|---|
| `ResolutionSequenceStack` | `seq::SeqRuntime` 壳（无响应窗） |
| `SequenceCatalog` | `catalog::Catalog` + Eff；`register_run` 旗标后置 |
| `skill_test_engine` | `skill_test` + `chaos`（线性 + nest 符号） |
| `damage_pipeline` | `damage` DETERMINED；无 Assign 窗 |
| `framework_flow_engine` | `framework` 游标 |
| engagement / draw flows | `engage` / `draw` 核 |
| L6 费用 / 行动 | `cost` + `initiation` + `action` |

GD 仍是完整 LCG 宿主；Rust 核负责可证明的基础手续，经 `host` / gdext 渐进替换。

---

## 6. 建议下一刀（非本总览范围）

1. ~~**统一挂载开火**~~：**已竖切** `mount`（auto-engage + Hunter）；续：AOO / 伤恐击败 / Patrol 同表；Mount 持久化进 Data/Register。
2. **遭遇抽 + 显现**：`seq.draw.encounter` / `seq.encounter.revelation` 进 FP。
3. **ST.7 Composition**：success/fail/fail-by 内联 plan。
4. **真 AOO**：挂载表一行；Pay 后时点 nest 攻击；读 SkipAoo。
5. **pi-catalog**：竖切触及再填种类行（见 `pi-catalog.md`）。

---

## 7. 验证

```bash
cd arkham_rules && cargo test --lib
# 本轮收口时：141 passed
```

Godot headless 仍跑 GD 侧回归：`godot --headless --path . -s res://tests/run_headless.gd`。

---

## 8. 修订

| 日期 | |
|---|---|
| 2026-12-01 | v1.0：P0–P6 收口总览（#118–#125） |
| 2026-12-01 | v1.1：`mount` 统一挂载开火竖切（auto-engage + Hunter） |
