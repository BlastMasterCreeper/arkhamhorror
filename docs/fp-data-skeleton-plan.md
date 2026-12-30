# FP Data skeleton — foundation plan

> **任务**：AHLP-5 · 按用户批准的 [38](38-functional-data-world.md) 在 `main`（含 personal-card-text / #98）上落地 **Data 地基**  
> **范围**：仅 foundation；**不**做完整 FoldStat / AmountPlan / Chuck / M3 gdext  
> **基准**：store 38 v0.8（GuardIntent = 限制∪准许，名称保留）；37 分区表；preferences.md

---

## 0. 目标与非目标

| 做 | 不做 |
|---|---|
| `World_FP ≜ Data` 类型骨架进 `arkham_rules` | 完整 Eff 演算 / Nest 抽牌（M2 已另枝，本 PR 不搬） |
| Board = **仅** cards+regions | FoldStat 查询折叠实现 |
| Facts（Proposition + Log/Chronicle）· Constraints（Endomorphism 四体壳） | AmountPlan 建 Plan / Assign / settle |
| Data 顶层 limits · framework · seats · audience · next_id | Chuck / Fast 额外费用路径 |
| `FactInsert` / `ConstraintInsert` + `commit` 写路径 | Audience 写入当 CREATED |
| GuardIntent **两端**（Restrict ∪ Permit）类型形状 | `legal` 完整竞争/规范序折叠 |
| cargo 测：分区形状 + insert → CREATED | Godot headless 竖切 / gdext |

---

## 1. 权威口径（对照 38）

```text
Snapshot = { data: Data, derived, run, gen }
Data     = Board × Facts × Constraints × Limits × Framework × Seats
           (+ Audience 不计 CREATED · next_id)
Board    = { cards, regions }          -- 物理；勿称「世界」
Facts    = relations ∪ gains ∪ chronicle
Constraints = policies (PolicyBody)
```

- **Proposition** → `Facts.relations` / `gains`；写入 `FactInsert` → CREATED  
- **Endomorphism** → `Constraints.policies`；写入 `ConstraintInsert` → CREATED  
- **GuardIntent**：同一 `Intent → Ok|Forbid` 门；`GuardPolarity::{Restrict, Permit}`；名称不改  
- 个人版卡面（`docs/reference/personal-card-text.md`）是效果实现 SoT；本 PR 不译卡

---

## 2. 相对已有 PR #97 的策略

`cursor/fp-ability-open-c165`（#97）已有接近形状的 `arkham_rules`，但：

- 叠在 `fp-lang-bridge` 栈上，**未**合入 `main`
- GuardIntent 仅 Forbid* 端，缺准许端（38 v0.8）
- 含 M2 Eff / catalog，超出本 PR foundation 范围

**本 PR**：从最新 `main`（`d5239c0`）新开分支；**移植并对齐** Data/Board 类型 + 最小 Intent；**不**整枝 rebase #97；文档以 store 批准的 38 同步进 `docs/design/`。

---

## 3. 落地步骤

1. **文档**  
   - 写入 `docs/design/38-functional-data-world.md`（= store 批准稿 v0.8）  
   - 写入 `docs/design/37-world-structure.md`（自 FP 枝取分区表；GuardIntent 补准许端注）  
   - `docs/README.md` 链到 37/38（轻量）

2. **crate `arkham_rules/`**  
   - `world`：`Snapshot` / `Data` / `Board` / `Facts` / `Constraints` / `LimitStore` / `Framework` / `Seat` / `Audience`  
   - `PolicyBody` 四变体壳（FoldStat/GuardIntent/DivertFlow/OnTiming）— **壳即可**，不实现 fold  
   - `GuardPolarity` + Gate 种类；Restrict/Permit 同挂 GuardIntent  
   - `intent`：`FactInsert` · `ConstraintInsert` · 必要的最小物理 Intent（测夹具用）  
   - `commit` → `(Snapshot, CommitReport { created })`：结算排序写入则 `created=true`；仅 Audience 不计（本 PR 可不暴露 Audience Intent）  
   - **不**建 `eff` / 完整 `catalog`（或空 stub，避免误用）

3. **测试**（`cargo test`）  
   - 空 Snapshot 分区字段存在且 Board 无 limits/framework/seats  
   - `FactInsert` Engagement → relations 有行 ∧ `created`  
   - `ConstraintInsert` GuardIntent Restrict **与** Permit → policies 有行 ∧ `created`  
   - 资源池区 `host_player_id`（非调查员卡）形状冒烟（偏好）

4. **PR** → `main`；说明 foundation-only；链 38/37

---

## 4. DoD

- [x] store 38 已同步到 repo `docs/design/38-…`  
- [x] `cd arkham_rules && cargo test` 全绿  
- [x] GuardIntent 类型可见 Restrict + Permit  
- [x] FactInsert / ConstraintInsert 测断言 CREATED  
- [x] 无 FoldStat 折叠 / AmountPlan / Chuck / Eff M2 实现  
- [x] PR URL 回报 coordinator — [#99](https://github.com/BlastMasterCreeper/arkhamhorror/pull/99) **已合入** `main` @ `d9ffef3`（用户「先合」）

---

## 5. 后续

用户「先合」后下一竖切（**新枝**，不叠未合 PR）：

### 5.1 ✅ fold_guards / legal 最小

- [#100](https://github.com/BlastMasterCreeper/arkhamhorror/pull/100) **已合入** `main` @ `53e20fa`

### 5.2 ✅ CREATED dry-run

- [#101](https://github.com/BlastMasterCreeper/arkhamhorror/pull/101) **已合入** · `dry_run` + Audience 不计 CREATED

### 5.3 ✅ GainInsert / Chronicle

- [#102](https://github.com/BlastMasterCreeper/arkhamhorror/pull/102) **已合入** `main` @ `07d53e0`
- `GainInsert` / `GainRemove` / `ChronicleLog` / `ChronicleRemember` → Facts；CREATED

### 5.4 ✅ M2 Eff 择要（AHLP-9）

- [#103](https://github.com/BlastMasterCreeper/arkhamhorror/pull/103) · `Eff` Do/Empty/Pass/Seq/If/Nest/Ask + Catalog/`plan`/`step`
- 样例：调查员抽 1（deck→hand MoveCard）

### 5.5 ✅ FoldStat 查询折叠最小（AHLP-10）

- [#104](https://github.com/BlastMasterCreeper/arkhamhorror/pull/104) · `query_stat` add/set

### 5.6 ✅ AmountPlan 最小（AHLP-11）

- [#105](https://github.com/BlastMasterCreeper/arkhamhorror/pull/105) · Assign=PI → settle_intents

### 5.7 ✅ Chuck 09072 发起路径（AHLP-12）

- [#106](https://github.com/BlastMasterCreeper/arkhamhorror/pull/106) **已合入** `main` @ `488a79e`
- Constant **额外费用 → 可选路径**：Fast / −2 资源 / +2 **无类型**检定技能值；**禁止** Would
- 技能两类：`UntypedTestValue`（`skill_value`）vs `TypedInvestigator`（willpower…）
- 通用：`AlternatePlayGrant` + `offer_play_paths`；Chuck = `chuck_grants` 薄封装

### 5.8 ✅ gdext M3 rules bridge（AHLP-14）

- [#107](https://github.com/BlastMasterCreeper/arkhamhorror/pull/107) **已合入** `main` @ `edabaa2`

### 5.9 ✅ FoldCost multi-source（AHLP-15）

- [#108](https://github.com/BlastMasterCreeper/arkhamhorror/pull/108) **已合入** `main` @ `9ca6326`

### 5.10 ✅ Swap places atomic（AHLP-16）

- [#109](https://github.com/BlastMasterCreeper/arkhamhorror/pull/109) **已合入** `main` @ `d774430`

`main` tip after batch merge：`d774430`

### 5.11 Initiation flow redesign（AHLP-17）

- [#110](https://github.com/BlastMasterCreeper/arkhamhorror/pull/110) **已合入** `main` @ `5e5298f`
- 设计：`docs/design/43-initiation-flow.md` — 有效性随拍 ∪ Pay→AOO→Resolve；§3.2.1 事件内联弃置

### 5.12 Initiation run 首刀（AHLP-18）

- [#111](https://github.com/BlastMasterCreeper/arkhamhorror/pull/111) **已合入** `main` @ `bca446a`
- `check_initiation_validity` / `run_initiation`：Pay → AOO stub → Resolve
- PLAY_CARD：支援→所有者 play_area；事件→limbo（EmptySettle；finalize 收尾待补）
- **不做**：完整槽位 PI、AOO nest、COLLECT、gdext

### 5.13 路径选一 PI

- 枝：`cursor/fp-path-pi-5e0b` · PR #112
- `offer_path_choice` / `resolve_path_choice`：随拍过滤 → 有限期确认（单候选也提示）→ 世界只收 path
- 确认不写 Data / Intent / RulesMemory

### 5.14 槽位规则核

- 枝：`cursor/fp-slot-core-5e0b` · PR #113
- `exact_cover` / `build_pool` / `validate_discard_selection`；无 COLLECT UI

### 5.15 事件内联 finalize discard

- 枝：`cursor/fp-event-finalize-5e0b`
- limbo → EmptySettle → inline discard；框架弃置不计 CREATED
