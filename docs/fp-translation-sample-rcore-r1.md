# FP 转译样例 · Revised Core R1（最简玩家打出）

> **基线**：`imported/rcore.json` + `core_encounter.json`（有正文分母 **189**）  
> **本批**：**7** 张玩家打出；可组合 Cond；Rust fixture + 镜像 `ability_spec_ir`  
> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) · [fp-notz-translation-plan.md](fp-notz-translation-plan.md)

---

## 计数

| 口径 | 数 |
|---|---:|
| 分母（有能力正文） | **189** |
| 本批新覆盖（rcore id） | **7** |
| 累计真覆盖（含本批；01088≡01588） | **7** |
| 仍未完成 | **182** |

不计 `core_2026` / 12xxx 体积进度。

---

## 本批卡

| rcore | 原码 | 名 | 要点 |
|---|---|---|---|
| **01588** | 01088 | Emergency Cache | 已有 play 树别名；Gain 3 |
| **01557** | 01057 | Hot Streak | Gain 10；costs resource 3 |
| **01693** | 02194 | Emergency Cache（升级） | Seq：Gain 3 → Draw 1（抽取 = 流程开始，牌还在牌库；不是抽出时） |
| **01564** | 01064 | Drawn to the Flame | Seq：Draw encounter → Discover 2（Draw encounter 是抽取流程，不是抽出时） |
| **01537** | 01037 | Working a Hunch | Fast 打出；Discover 1；「during your turn」=`Eq(controller, active_investigator)` |
| **01522** | 01022 | Evidence! | Fast；defeat AFTER；`Eq(controller_of(cause_source), controller)` → Discover 1 |
| **01552** | 01052 | Sneak Attack | Ask `exhausted_enemy_at:controller_location` → `seq.effect.deal` damage 2 |

## Fixture 常量

`HOT_STREAK_01557_PLAY_JSON` · `EMERGENCY_CACHE_01693_PLAY_JSON` · `DRAWN_TO_THE_FLAME_01564_PLAY_JSON` · `WORKING_A_HUNCH_01537_PLAY_JSON` · `EVIDENCE_01522_PLAY_JSON` · `SNEAK_ATTACK_01552_PLAY_JSON` · `EMERGENCY_CACHE_01588_PLAY_JSON`

测：`cargo test -p arkham_rules rcore_r1`

## 跳过（本批）

Constant 技能修正（Holy Rosary 等）· 技能投入 ST.7（Guts/Fearless…）· Cancel/自动躲避宏（Dodge / Cunning Distraction）· 遭遇包
