# FP 卡面转译样例 · 12018 Logan Hastings（NotZ B1）

> **任务**：AHLP-109 · NotZ 首批  
> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) · [fp-notz-translation-plan.md](fp-notz-translation-plan.md) · prefs（卡面一律能力）  
> **本批范围**：反应 + Constant（`LOGAN_HASTINGS_12018_CONSTANT_JSON` · 同 01518）

---

## 1. 选卡

| | |
|---|---|
| **卡号** | **12018** Logan Hastings（洛根·黑斯廷斯） |
| **包** | `core_2026`（NotZ 基础游戏主线） |
| **为何** | 反应 + 结构化 exhaust source + Nest 得资源；hook 落在 **击败** 命名流程，不经 ST.6 |
| **个人版** | 无专条 |

---

## 2. 原文（本批只译反应）

**EN**

> You get +1 \[combat\].  
> \[reaction\] After you defeat an enemy, exhaust Logan Hastings: Gain 1 resource.

**ZH**

> 你的\[战斗\]+1。  
> \[reaction\]你击败一个敌人后，横置洛根·黑斯廷斯：获得1资源。

| 印刷句 | 本批 |
|---|---|
| You get +1 combat | ✅ `LOGAN_HASTINGS_12018_CONSTANT_JSON`（`stat:skill_combat` · `while_in_play`；同 01518） |
| After you defeat… Gain 1 | ✅ `reaction:0` |

---

## 3. Hook

```text
(flow_id, slot, condition)
= (seq.effect.defeat, AFTER, Always)
```

| 钉 | 说明 |
|---|---|
| flow | `seq.effect.defeat`（击败效果手续） |
| slot | `AFTER`（印刷 *After you defeat*） |
| condition | 本版 `Always`；「你」=控制者击败主语若需收紧，后置 CondAtom（开表再钉） |
| costs | Pay `seq.effect.exhaust` @ source |
| effect | Nest `seq.effect.gain_resource` ×1 @ controller |

**禁止**：糖 `trigger`；把击败后果塞进 ST.7；为洛根登记 `seq.card…`。

---

## 4. AbilitySpecIr

```json
{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effect": {
    "nest": {
      "flow_id": "seq.effect.gain_resource",
      "env": {
        "amount": 1,
        "investigator": "controller"
      }
    }
  }
}
```

仓库常量：`LOGAN_HASTINGS_12018_REACTION_JSON`。
