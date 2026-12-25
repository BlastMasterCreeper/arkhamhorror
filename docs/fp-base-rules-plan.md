# FP 基础规则计划（AHLP-26）

> **口径**：先把现有基础规则 FP 化；卡面竖切丰富后置。无 UI。  
> **对照**：prefs · design/38–43 · `arkham_rules` vs `rules/`+`core/timing` GDScript  
> **PI 表**：`docs/pi-catalog.md` 本阶段不主攻（竖切触及再填）

---

## 0. 已在 `arkham_rules`（薄/部分）

| 域 | 状态 |
|---|---|
| Data / Intent / CREATED dry-run | ✅ |
| Eff 子集 · Catalog 壳 | ✅ 薄 |
| FoldStat / FoldCost / AmountPlan | ✅ |
| Guard / legal | ✅ 薄 |
| Initiation Pay→AOO stub→Resolve | ✅ |
| Characteristic · Slot · SwapPlaces | ✅ |
| Engagement 命题 + engage 核 | ✅ P2 · #121 |
| Control.`SkillTest` 行 | ✅ P0 · #118 |
| ST4 符号 nest 口径 | ✅ #120 + P4 接线 |
| 玩家抽牌核 | ✅ P1 · #119 |
| 框架阶段游标 | ✅ P3 · #122 |
| 混乱袋 + ST3/ST4 | ✅ P4 `chaos` + skill_test 接线 |
| Framework 标量 | ✅ round 由 `begin_round` 推进 |

---

## 1. 仍主要在 GDScript 的基础核

| 缺口 | GD 锚 | FP 目标 |
|---|---|---|
| **技能检定** | `rules/skill_test/*` | ST 步进；P4 已接袋；ST.7 plan / commit PI 仍后置 |
| **抽牌** | `draw_*_flow` | 玩家核已有；遭遇抽后置 |
| **交战核** | engagement | ✅ P2 |
| **阶段框架** | `framework_flow_engine` | ✅ P3 游标；Setup/行动环后置 |
| **费用核补全** | GD L6 | ✅ P5 Uses/exhaust Pay helpers + Initiation Uses |
| **混乱袋** | chaos reveal | ✅ P4 薄；多能力替换 / Seal 后置 |
| **伤害/恐惧管线** | `damage_pipeline` | ✅ P5 DETERMINED deal + defeat nest leave |
| **行动内核** | fight/evade/… | ✅ P5 nest ST / move；AOO stub + SkipAoo |
| **命名流程栈** | `ResolutionSequenceStack` | ✅ P6 `seq`：WOULD/WHEN/RESOLVE/AFTER + nest + bus 日志 |
| **统一挂载开火** | 23 内建 + keyword LISTENER | ✅ `mount`：auto-engage + Hunter 同路径 |

---

## 2. 优先级切片

```text
P0–P6  ✅（#118–#125）
总览  ✅ docs/fp-base-rules-overview.md
```

---

## 3f. P5 费用 / 伤害 / 行动

**范围**：

- `cost`：exhaust + Uses → Pay Intent 包；`AdditionalCost::Uses` 进 Initiation
- `damage`：AmountPlan DETERMINED deal；阈值击败 nest `MoveCard` leave-play
- `action`：fight/investigate/evade nest `skill_test`；move/move_to；AOO stub / SkipAoo Divert

**非范围**：Assign 形伤害分摊 PI、真 AOO 攻击 nest、自动躲避核、ST.7 Composition。

---

## 3g. P6 序列栈 / Timing

**范围**：

- `seq::SeqRuntime`：信封 WOULD/WHEN → RESOLVE → AFTER；`offer_slot`；`nest` LIFO
- `TimingBus`：排放日志（LISTENER / ResponseWindow 后置）
- 与 `Run.stack` Frame 镜像；Catalog Eff 可在 RESOLVE 内跑

**非范围**：Eligibility COLLECT、ResponseWindow、LISTENER Buff、Cancel/Ignore 账本。

---

## 4. 衔接

| 项 | |
|---|---|
| #118–#125 | ✅ P0–P6 |
| AHLP-26 | 本阶段基础核收口；总览已写 |
| 总览 | [`fp-base-rules-overview.md`](fp-base-rules-overview.md) |
| pi-catalog | 本阶段不主攻 |

---

## 5. 修订

| 日期 | |
|---|---|
| 2026-12-01 | v0.1–v0.6：P0–P3 |
| 2026-12-01 | v0.7：#122 已合；P4 chaos + ST3/ST4 nest |
| 2026-12-01 | v0.8：#123 已合；P5 cost/damage/action |
| 2026-12-01 | v0.9：#124 已合；P6 seq Timing 壳 |
| 2026-12-01 | v1.0：#125 已合；总览落地 |
