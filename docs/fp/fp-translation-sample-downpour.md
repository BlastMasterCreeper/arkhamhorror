# FP 卡面转译样例 · 12158 Downpour（NotZ B5）

> **对照**：[fp-translation-sample-wild-compulsion.md](fp-translation-sample-wild-compulsion.md)（同形 fail-by Ask）

**原文**：显现 — 敏捷(3)。每差 1 点 must：失去 1 行动 **或** 将你的 1 线索放到你的地点。

| | |
|---|---|
| hook | `(seq.encounter.revelation, RESOLVE)` |
| effect | `seq.skill_test` agility/3 + 内联 `st7.on_fail_by_each` |
| ST.7 | Ask `choose_branch` → lose_action **或** place_clue |

常量：`DOWNPOUR_12158_REVELATION_JSON` · `DOWNPOUR_12158_ST7_FAIL_BY_EACH_JSON`。
