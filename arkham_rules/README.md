# arkham_rules

Functional rules kernel (Rust). Shape follows
[`docs/design/37-world-structure.md`](../docs/design/37-world-structure.md) and
[`docs/design/38-functional-data-world.md`](../docs/design/38-functional-data-world.md)
(`World_FP ≜ Data`).

## Current

- `Snapshot` = `data` ⊕ `derived` ⊕ `run` ⊕ `gen`
- `Data` = `Board` × `Facts` × `Constraints` × `Limits` × `Framework` × `Seats` (+ `Audience`)
- **Board** = cards + regions only（物理；勿称「世界」）
- `commit` / `dry_run` · `legal` / `fold_guards` · Gain / Chronicle
- **M2 Eff**：`Do`/`Empty`/`Pass`/`Seq`/`If`/`Nest`/`Ask` + `plan`/`step`/`answer`；外置 `Catalog`
- **FoldStat**：`query_stat` / `fold_stats`（`add`/`set`）
- **AmountPlan**：建 Plan → FoldStat 叠量 → Assign（PI）→ `settle_intents`（fold 后 amount≤0 **禁止结算**，返回空 Intent）
- **淘汰清理**：`eliminate` nest `seq.investigator.eliminate`（威胁区遭遇 + 手牌 Hidden → 遭遇弃；Seat.eliminated）
- **Initiation path**：通用 `AlternatePlayGrant`；Chuck 09072 = Fast / −2 资源 / +2 无类型检定技能值；**非** Would
- **FoldCost**：`resource_cost` 查询站多源 FoldStat → `evaluate_path`（路径 delta 另算）；见 [41](../docs/design/41-fold-cost.md)
- **SwapPlaces**：地点交换原子 Intent（≠ 互相 MoveCard；leave/enter 仅时点）；见 [42](../docs/design/42-swap-places.md)
- **Host（M3）**：`host::RulesSession` — snapshot / query / legal / commit·dry_run JSON / Eff ask 环；gdext 见 [`arkham_gdext/`](../arkham_gdext/) · [40](../docs/design/40-gdext-rules-bridge.md)
- **Eligibility 候选**：dry-run settle（`zone_move` / `perform_attack`），**不**直读 `forbids_*`；硬门仍在 settle 核 · [44](../docs/design/44-eligibility-forbid-consequence.md)

```bash
# from repo root (workspace)
cargo test -p arkham_rules
# or: cd arkham_rules && cargo test
```
