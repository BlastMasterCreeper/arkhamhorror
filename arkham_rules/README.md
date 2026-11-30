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
- **AmountPlan**：建 Plan → FoldStat 叠量 → Assign（PI）→ `settle_intents`
- **Initiation path**：通用 `AlternatePlayGrant`；Chuck 09072 = Fast / −2 资源 / +2 无类型检定技能值；**非** Would
- **FoldCost**：`resource_cost` 查询站多源 FoldStat → `evaluate_path`（路径 delta 另算）；见 [41](../docs/design/41-fold-cost.md)

```bash
cargo test -p arkham_rules
# or: cd arkham_rules && cargo test
```
