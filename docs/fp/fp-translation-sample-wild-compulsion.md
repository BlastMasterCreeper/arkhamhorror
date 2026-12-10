# FP 卡面转译样例 · 12128 Wild Compulsion（NotZ B4）

> **任务**：AHLP-109 · NotZ B4  
> **对照**：[fp-translation-sample-complex.md](fp-translation-sample-complex.md)（12126 ST.7）· skill-test-st7 规则  
> **硬要求**：fail-by 后果在 ST.7 plan；禁 Nest pop 后父 Seq；Ask kind=`choose_branch`

---

## 1. 原文

**EN**

> **Revelation** – Test \[willpower\] (3). For each point you fail by, you must either discard 1 card at random from your hand, or lose 1 resource.

---

## 2. 两截

### AbilitySpecIr

hook `(seq.encounter.revelation, RESOLVE)` → Nest `seq.skill_test`（willpower / 3 / `st7_plan`）

### ST.7 companion EffIr（`on_fail_by_each`）

Ask `choose_branch`：`discard`（Nest discard_card hand random）| `resource`（Nest lose_resources ×1）

倍数 × `fail_by` 由 plan 展开，不在 IR 里 Seq 复制。

---

## 3. JSON

**显现：**

```json
{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": { "flow_id": "seq.encounter.revelation", "slot": "RESOLVE" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effect": {
    "nest": {
      "flow_id": "seq.skill_test",
      "env": {
        "skill": "willpower",
        "difficulty": 3,
        "st7_plan": "12128:st7:fail_by_each"
      }
    }
  }
}
```

常量：`WILD_COMPULSION_12128_REVELATION_JSON` · `WILD_COMPULSION_12128_ST7_FAIL_BY_EACH_JSON`。
