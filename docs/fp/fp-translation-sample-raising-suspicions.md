# FP 卡面转译样例 · 12160 Raising Suspicions（NotZ B6）

> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) §4 Cond · §5 Seq/If · prefs

**原文**：Revelation – Place 1 doom on the nearest enemy with no doom on it. If no doom was placed by this effect, Raising Suspicions gains surge.

| | |
|---|---|
| kind | `revelation` |
| hook | `(seq.encounter.revelation, RESOLVE)` |
| effect | **Seq**：Nest `seq.effect.place_doom`（target=`nearest_enemy_without_doom`）→ **If** `previous_step_not_created` → Nest register `keyword_surge` · else Pass |

常量：`RAISING_SUSPICIONS_12160_REVELATION_JSON`。Schema 本批扩 Cond `previous_step_not_created`。
