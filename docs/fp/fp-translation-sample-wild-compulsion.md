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

hook `(seq.encounter.revelation, RESOLVE)` → `seq.skill_test`（willpower / 3 / 内联 `st7.on_fail_by_each`）

### ST.7（已内联于上截 `flow.st7.on_fail_by_each`）

Ask `choose_branch`：`discard`（Nest discard_card hand random）| `resource`（Nest lose_resources ×1）

倍数 × `fail_by` 由 plan 展开，不在 IR 里 Seq 复制。

---

## 3. JSON

**显现：**

```json
{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.encounter.revelation",
    "slot": "RESOLVE"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3
        },
        "st7": {
          "on_fail_by_each": [
            {
              "ask": {
                "ask_id": "12128:fail_by",
                "kind": "choose_branch",
                "bind_key": "fail_by_choice",
                "cont": {
                  "if": {
                    "pred": {
                      "eq": [
                        {
                          "memory": {
                            "key": "fail_by_choice"
                          }
                        },
                        {
                          "lit": "discard"
                        }
                      ]
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.effect.discard_card",
                        "env": {
                          "from": "hand",
                          "amount": 1,
                          "mode": "random",
                          "investigator": "controller"
                        }
                      }
                    },
                    "else": {
                      "flow": {
                        "flow_id": "seq.effect.lose_resources",
                        "env": {
                          "amount": 1,
                          "investigator": "controller"
                        }
                      }
                    }
                  }
                },
                "candidates": {
                  "options": [
                    "discard",
                    "resource"
                  ]
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

常量：`WILD_COMPULSION_12128_REVELATION_JSON` · `WILD_COMPULSION_12128_ST7_FAIL_BY_EACH_JSON`。
