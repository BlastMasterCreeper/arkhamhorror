# 39 · Chuck 09072 — Constant 额外费用 → 可选发起路径（已通用化）

> **竖切**：AHLP-12 · PR #106 · `cursor/fp-chuck-path-18b0`  
> **权威卡面**：[`personal-card-text.md` · 09072](../reference/personal-card-text.md)  
> **代码**：`arkham_rules/src/initiation/mod.rs`

---

## 0. 一句话

Chuck Constant 打开带额外费用（横置）的**可选 `PLAY_CARD` 路径**（Fast / −2 资源 / +2 无类型检定技能值）。模型已抽成可复用 [`AlternatePlayGrant`](#7-通用-api)。**不是** Would。

---

## 1. 路径目录

```text
Constant（Chuck ready）→ grants
  ├─ default      PlayAction   delta 0     mods ∅
  ├─ chuck_fast   FastWindow   Exhaust     仅己回合可发起 → 0 Play action
  ├─ chuck_cheap  PlayAction   Exhaust−2   任意允许的 PLAY_CARD
  └─ chuck_boost  PlayAction   Exhaust     +2 UntypedTestValue（检定结果轴）
```

可行性**常时**随拍刷新；窗只过滤**可发起**哪条（Fast 须 Fast/玩家窗+回合；cheap/boost = 任意允许的 `PLAY_CARD`）。

---

## 2. 技能值修正：两类勿混（prefs 2026-11-30）

| 种类 | 轴 | FoldStat `stat` | 例 |
|---|---|---|---|
| **无类型**（`SkillModKind::UntypedTestValue`） | **检定结果**（ST.5 skill value） | `skill_value` | Chuck「+2 skill value」；查询 `query_skill_test_value` |
| **带类型**（`TypedInvestigator`） | 调查员对应技能场面值 | `willpower` / `intellect` / `combat` / `agility` | 常驻 +1 combat；查询 `query_typed_skill` |

Chuck 第三条 = **无类型**。选 boost 路径后 `evaluate_path` 产出 `ConstraintInsert` FoldStat（`add` +2 on `skill_value`，寿命 `during_subject_resolution_tests`）。**不**改 `combat` 等 typed 轴。

---

## 3. 资源减费

```text
printed
  → lasting FoldStat @ resource_cost（多源 · MOD-Q-COST）
  → + path.resource_cost_delta（路径局部，如 Chuck cheap −2）
  → max(0, …)
```

API：`query_resource_cost` / `fold_effective_resource_cost`；`evaluate_path` 已接线。  
详见 [41-fold-cost](41-fold-cost.md)。

---

## 4. Fast

`PlayForm::FastWindow` → 整次发起 `play_action_cost = 0`；可发起过滤：`DuringControllerTurn`。

---

## 5. evaluate / commit

1. 窗过滤（仅 Fast Taboo）  
2. 额外费用（exhaust）  
3. 折后资源  
4. `effect_intents`：技能 FoldStat  
5. `PathEvaluation::commit_intents()` → `commit`

---

## 6. 测试要点

- boost：`query_skill_test_value(3)=5` 且 `query_typed_skill(combat,4)=4`  
- typed fold 不碰 `skill_value`  
- offer Chuck ready → 4 路径  
- cheap 非己回合可 evaluate；fast 不可  

`cd arkham_rules && cargo test initiation`

---

## 7. 通用 API

| API | 作用 |
|---|---|
| `AlternatePlayGrant` | 来源、path_key、play_form、window、resource_cost_delta、additional_costs、skill_modifiers |
| `path_from_grant` / `offer_play_paths(event, printed_fast, grants)` | 任意卡复用 |
| `chuck_grants` / `offer_chuck_play_paths` | 09072 薄封装 |
| `SkillModKind` / `query_skill_test_value` / `query_typed_skill` | 两类技能修正 |

---

## 8. 非范围

- 完整 ST.5 接线 / 检定栈（费用站多源见 [41](41-fold-cost.md)）  
- Initiation 七步、AOO、常时 COLLECT 调度实现  
- gdext 完整宿主迁移（薄竖切见 [40](40-gdext-rules-bridge.md)）
