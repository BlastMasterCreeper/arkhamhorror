# FP 卡面转译样例 · 12019 M1911（NotZ B5）

> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) §6.2 CostIr · prefs（通道 vs costs）

**原文**：Uses (4 ammo). `[action]` Spend 1 ammo: **Fight** (combat). +1 combat and +1 damage for this attack.

| | |
|---|---|
| Uses (4 ammo) | **定义侧** uses，不是 AbilitySpec |
| kind | `action` |
| costs | 仅 perform `spend_token` ammo×1；印刷 \[action\] = Activate 通道 |
| effect | Nest `seq.action.fight` · skill=combat · skill_modifier=1 · damage_bonus=1 |

常量：`M1911_12019_ACTION_JSON`。Schema 本批扩 `CostIr::SpendToken`。
