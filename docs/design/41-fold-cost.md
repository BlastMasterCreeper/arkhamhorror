# 41 · FoldCost 多源最小（FP）

> **状态**：薄竖切落地（AHLP-15）  
> **范围**：资源费用查询站（MOD-Q-COST）多源 FoldStat + `evaluate_path`；**不**扩其它查询站、不接 Initiation 七步

---

## 0. 一句话

lasting「费用 ±N」经同一套 `query_stat` / FoldStat 叠到印刷资源费用；路径局部 `resource_cost_delta` 另算；二者再 `max(0, …)`。

---

## 1. 序

```text
printed_resource_cost
  → query_resource_cost(data, printed)   # FoldStat · stat = resource_cost
  → + path.resource_cost_delta           # Chuck cheap 等路径局部
  → max(0, ·)                            # fold_effective_resource_cost
  → evaluate_path 付费 / 可行性
```

| 层 | 键 / API | 说明 |
|---|---|---|
| 查询站 | `STAT_RESOURCE_COST` = `"resource_cost"` | 06 §16.3 MOD-Q-COST · 域 A |
| 多源 | `Constraints.policies` 中多条 `FoldStat` | 按 policy id 稳定序 `add`/`set` |
| 路径局部 | `InitiationPath.resource_cost_delta` | **不是** lasting；与 FoldCost 正交 |
| 接线 | `evaluate_path` | 用 `fold_effective_resource_cost` 替代裸 `printed+delta` |

---

## 2. 与其它 fold

| 轴 | 键 | 竖切 |
|---|---|---|
| 资源费用 | `resource_cost` | **本竖切** |
| 无类型检定技能值 | `skill_value` | Chuck boost（已有） |
| 类型技能 | willpower/… | Chuck 对照测（已有） |
| 攻击伤 / 发现 | AmountPlan | AHLP-11（已有） |

一个 Engine（`query_stat`）；本刀只接通费用站。

---

## 3. 非范围

- 行动费用、其它 `INITIATION_*_COST` 键  
- 完整 Initiation 七步 / COLLECT / AOO  
- ST.5 / 难度站；Godot 桥（#107 独立）  
- **谁付资源**（08016 共付）— 见 [43 §3.2.2](43-initiation-flow.md) `PayContribution`；本文件只叠金额

---

## 4. 测

```bash
cargo test -p arkham_rules --lib initiation::
```

- lasting −1/−1 @ printed 3 → evaluate 付 1  
- 同上 + Chuck cheap −2 → 0（无资源 Transfer）  
- 过大 −N → floor 0  

---

## 5. 修订

| 日期 | 说明 |
|---|---|
| 2026-11-30 | v0.1：AHLP-15 费用站多源 + evaluate_path |
