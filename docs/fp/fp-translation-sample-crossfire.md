# FP 卡面转译样例 · 12165 Crossfire（NotZ B5）

> **对照**：[fp-translation-sample-downpour.md](fp-translation-sample-downpour.md) · skill-test-st7（`on_fail` 非 fail-by）

**原文**：显现 — 敏捷(3)。若失败，你所在地点的每位调查员承受 1 伤害。

| | |
|---|---|
| hook | `(seq.encounter.revelation, RESOLVE)` |
| effect | Nest skill_test agility/3；`st7_plan=on_fail`（**一次**，非 ×fail_by） |
| ST.7 | Nest `seq.effect.take_damage` · `investigator=each_at_controller_location` |

常量：`CROSSFIRE_12165_REVELATION_JSON` · `CROSSFIRE_12165_ST7_ON_FAIL_JSON`。
