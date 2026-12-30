# FP 卡面转译样例 · 12124 Cosmic Evils（NotZ B4）

> **任务**：AHLP-109 · NotZ B4  
> **对照**：[fp-translation-sample-complex.md](fp-translation-sample-complex.md) · [pi-catalog.md](pi-catalog.md) · prefs（Ask 只引 pi-catalog kind）  
> **Peril**：关键词挂载，**不**进本 AbilitySpecIr

---

## 1. 原文

**EN**

> Peril.  
> **Revelation** – You must either (choose one):  
> - Place 1 doom on the current agenda. This effect can cause the agenda to advance.  
> - Take 1 direct damage and 1 direct horror. Cosmic Evils gains surge.

---

## 2. 钉死

| | |
|---|---|
| hook | `(seq.enter_hand, resolve)` |
| effect | **Candidates** `options` → **Ask** `choose_branch`（must）→ If → agenda Nest **或** Seq(直伤, 直恐, register surge) |
| Ask kind | pi-catalog **`choose_branch`**（非自造 `choice_must` 糖名） |
| Direct | Nest env `direct: "true"`（Direct Assign 基线由运行时读） |
| 推进句 | agenda 支：`Then(place_doom → agenda.advance)`（放置成功才阈值检测） |

---

## 3. AbilitySpecIr（节选）

```json
{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "candidates": {
        "bind_key": "revelation_choice",
        "options": [
          "agenda",
          "punish"
        ]
      }
    },
    {
      "ask": {
        "ask_id": "12124:revelation",
        "kind": "choose_branch",
        "bind_key": "revelation_choice",
        "cont": {
          "if": {
            "pred": {
              "eq": [
                {
                  "memory": "revelation_choice"
                },
                {
                  "lit": "agenda"
                }
              ]
            },
            "then": {
              "seq": [
                {
                  "then": {
                    "before": {
                      "transfer_marker": {
                        "kind": "doom",
                        "amount": 1,
                        "target": "current_agenda",
                        "from": "$supply",
                        "to": "current_agenda"
                      }
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.advance",
                        "env": {}
                      }
                    }
                  }
                }
              ]
            },
            "else": {
              "seq": [
                {
                  "flow": {
                    "flow_id": "seq.effect.deal",
                    "env": {
                      "kind": "damage",
                      "amount": 1,
                      "investigator": "controller",
                      "direct": true
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.effect.deal",
                    "env": {
                      "kind": "horror",
                      "amount": 1,
                      "target": "controller",
                      "direct": true
                    }
                  }
                },
                {
                  "register": {
                    "template": "keyword_surge",
                    "bearer": "self"
                  }
                }
              ]
            }
          }
        }
      }
    }
  ]
}
```

常量：`COSMIC_EVILS_12124_REVELATION_JSON`。
