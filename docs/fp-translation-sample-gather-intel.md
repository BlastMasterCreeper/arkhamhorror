# FP 卡面转译样例 · 12036 Gather Intel（NotZ B2）

> **任务**：AHLP-109 · NotZ 续译  
> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) · [fp-translation-sample-event.md](fp-translation-sample-event.md) · [fp-notz-translation-plan.md](fp-notz-translation-plan.md)  
> **硬要求**：kind=`play`（Fast 不改 kind）；通道不收行动、勿发明 action cost；时点 hook ≠ 糖 trigger；Ask 不涉及本卡

---

## 1. 选卡

| | |
|---|---|
| **卡号** | **12036** Gather Intel（收集情报） |
| **包** | `core_2026`（NotZ 基础游戏） |
| **为何** | 最简 **Fast 时点打出**：窗在「敌人进入你的地点」，正文单 Nest 抽 2 |

---

## 2. 原文

**EN**

> Fast. Play when an enemy enters your location.  
> Draw 2 cards.

**ZH**

> 快速。在一个敌人进入你的地点时打出。  
> 抽取2张卡牌。

「抽取2张」是发起抽取，牌还在牌库。这不是抽出时。抽出 = draw out，只用于牌已在过渡区的时点。

印刷资源费 **1**。

---

## 3. 钉死

| 钉 | 本卡 |
|---|---|
| kind | **`play`**（Fast 只改通道/窗，不改 kind） |
| Play 通道 | Fast → **不收** 1 action；**禁止**写入 `costs` |
| `costs` | 仅 `{ resource: 1 }` |
| hook | `(move_card, simultaneous, timing_word=when)` — 生成/移动均经区划安置；印刷 *when* → 同时拍 |
| condition | `proj(step.subject, card_type)=enemy` ∧ `destination=location_of(controller)` — **印刷**类型（`move_card`）；**不是** `subject_kind` |
| effect | `seq.draw` amount=2 |

与弱点 12102 Forced 同一步（敌人进入地点），但 Forced 印刷 *After* → `slot=after`、`timing_word=after`（见 [fp-translation-sample-pursued.md](fp-translation-sample-pursued.md)）。

---

## 4. AbilitySpecIr

```json
{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "slot": "simultaneous",
    "timing_word": "when",
    "primitive": "move_card"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "card_type"
            }
          },
          {
            "lit": "enemy"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "location_of": {
              "ref": "controller"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 2,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

常量：`GATHER_INTEL_12036_PLAY_JSON`。
