# FP 卡面转译样例 · 12102 Pursued（NotZ B3 弱点）

> **任务**：AHLP-109 · NotZ 续译  
> **对照**：[fp-notz-translation-plan.md](fp-notz-translation-plan.md) · [fp-translation-sample-gather-intel.md](fp-translation-sample-gather-intel.md) · prefs（入手显现入口 · 进场≠效果）  
> **切分**：3 条 AbilitySpecIr（显现 / Forced / 激活）— 按机械边界，不跟印刷换行教条

---

## 1. 原文

**EN**

> **Revelation** – Put Pursued into play in your threat area.  
> **Forced** – After an enemy enters *(moves into or spawns at)* your location: Take 1 horror.  
> \[action\]\[action\]: Discard Pursued.

**ZH**：显现→放入威胁区；强制→敌人进入地点后承受 1 恐惧；激活×2→弃置本品。

孪卡同形：**12103**（Forced=花费资源后受伤）· **12104**（Forced=每回合首次移动后受伤）。显现/激活树可复用本卡；Forced 各异。

---

## 2. 三单元

### 2.1 `revelation:0`

| | |
|---|---|
| hook | `(seq.enter_hand, resolve)` — 共用显现入口（遭遇抽牌与玩家入手同一条；弱点不是另一种显现；无 `timing_word`） |
| effect | Nest **`move_card`** → `controller_threat_area`（进场是区划结果，不铸 `seq.effect.enter_play`） |

### 2.2 `forced:1`

| | |
|---|---|
| hook | `(move_card, after, timing_word=after)` — 印刷 *After*；与 12036 的 *when* 同一步、不同 `timing_word` |
| condition | `proj(step.subject, card_type)=enemy` ∧ `destination=location_of(controller)` — 印刷类型（`move_card`）；≠ `subject_kind` |
| effect | `seq.effect.deal`（`kind: horror`）×1 |

### 2.3 `action:2`

| | |
|---|---|
| hook | `(seq.perform, resolve)` |
| costs | `[]` — 印刷 \[action\]\[action\] = Activate **通道** ×2，不进 AbilitySpec |
| effect | Nest `seq.effect.discard_card` card=`self` |

---

## 3. JSON（forced 示例）

```json
{
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "hook": {
    "slot": "after",
    "timing_word": "after",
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
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": "controller"
        }
      }
    }
  ]
}
```

常量：`PURSUED_12102_{REVELATION,FORCED,ACTION}_JSON` · `SYNDICATE_12103_FORCED_JSON` · `WOUNDED_12104_FORCED_JSON`。

### 孪 Forced 备注

| 卡 | hook | limit | effect |
|---|---|---|---|
| 12103 | `(seq.effect.spend_resources, after, timing_word=after)` — 花费信封（核仍 lose_resources） | unlimited | `seq.effect.deal`（`kind: damage`） |
| 12104 | `(seq.effect.move, after, timing_word=after)` + Cond `subject_kind=investigator ∧ subject=controller` | **`once_per: turn`** | `seq.effect.deal`（`kind: damage`） |
