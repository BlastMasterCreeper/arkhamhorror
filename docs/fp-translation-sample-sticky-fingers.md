# FP 卡面转译样例 · 12048 Sticky Fingers（NotZ B1）

> **任务**：AHLP-109 · NotZ 首批  
> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) · [fp-translation-sample.md](fp-translation-sample.md)（12004）· [fp-notz-translation-plan.md](fp-notz-translation-plan.md)  
> **硬要求**：时点≠条件；成功躲避 = `success ∧ test_kind=evasion_attempt`；横置进 `costs`（结构化 `exhaust` source）；禁糖 `trigger`  
> **孪卡**：`12054` 同反应树（卡面另印 Fast，不改本单元）

---

## 1. 选卡

| | |
|---|---|
| **卡号** | **12048** Sticky Fingers（妙手空空） |
| **包** | `core_2026`（NotZ 基础游戏主线） |
| **为何** | 与 12004 同构：ST.6 反应 + Nest 单叶；换 `test_kind` + 结构化 exhaust source |
| **个人版** | 无专条 → ArkhamDB / 印刷 |

---

## 2. 原文

**EN**

> Limit 1 per investigator.  
> \[reaction\] After you successfully evade an enemy, exhaust Sticky Fingers: Gain 1 resource.

**ZH**

> 每位调查员限1张。  
> \[reaction\]你成功躲避一个敌人后，横置妙手空空：获得1资源。

（「Limit 1 per investigator」= 构筑/持有限制，**不是**本 AbilitySpec 的 `limit` 字段。）

---

## 3. Hook + condition

```text
(flow_id, slot, condition)
= (seq.skill_test, ST_6_DETERMINE, success ∧ test_kind=evasion_attempt)
```

| 元 | 值 |
|---|---|
| flow_id | `seq.skill_test` · `step: determine_success` |
| slot | `AFTER` |
| condition | success + `test_kind: evasion_attempt` |
| costs | Pay `seq.effect.exhaust` @ source（与 effects 同构） |
| effect | Nest `seq.effect.gain_resource` amount=1 |

**禁止**：`trigger: "After you successfully evade"`；把躲避钉成 `seq.initiation` AFTER。

---

## 4. AbilitySpecIr

```json
{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "slot": "after",
    "timing_word": "after",
    "step": "determine_success"
  },
  "condition": {
    "success": true,
    "test_kind": "evasion_attempt"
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

仓库常量：`STICKY_FINGERS_12048_REACTION_JSON`（PR 栈）。

---

## 5. 12054

进阶版正文反应句相同 → **同一棵** `reaction:0` IR。卡面「Fast.」不写入本反应；不另造 kind。
