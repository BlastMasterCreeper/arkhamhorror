# FP 卡面转译样例 · NotZ B7 易卡批

> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) · [fp-notz-translation-plan.md](fp-notz-translation-plan.md) · prefs（禁糖；Ask kind∈pi-catalog）

## 已译 AbilitySpecIr

| 卡 | kind | 要点 |
|---|---|---|
| **12145** Downtown | reaction | discover AFTER + `at_source_location` → gain_resource |
| **12046** Olivier | free + constant | Constant +1 agility FoldStat；`exhaust` → Ask connecting → move |
| **12184** Sewer | forced | move AFTER + `destination_is_source_location` → lose_action |
| **12188** Zealot | forced | zone.move AFTER + subject∧enter_play → place_doom；Aloof 挂载 |
| **12132** Mutated | forced | defeat **WHEN** + subject → horror@地点全员 |
| **12164** Gangster | forced | engage AFTER → lose_resources → If 未 CREATED → enemy.attack |
| **12022** Lesson Learned | play | Fast 时点：attack AFTER；costs 仅 resource 1；discover_clue |
| **12015** Breaking Point | revelation | Seq 直伤 + sanity≤6 + sanity≤3 |

## 仅关键词挂载（无 AbilitySpec）

| 卡 | 关键词 |
|---|---|
| **12121** Cantor of Flame | Retaliate |
| **12114** Servant of Flame | Hunter · Prey(lowest agility) · Retaliate |

## 本批记下的缺口（未发明糖）

- **12185–87**：缺封闭 end_turn hook
- ~~**Constant**「You get +1 …」~~ → 已落地：01518 / 01533 / 12018 / 12046（`traits`/`skill_*` FoldStat）
- **Jim Culver**：伤/恐复合 hook
- **Dorothy**：`succeed_by` 精确值
