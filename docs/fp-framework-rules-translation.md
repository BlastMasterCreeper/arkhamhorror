# FP 框架规则转译

> **文本 IR 版**：[fp-framework-rules-ir.md](fp-framework-rules-ir.md)（书写形）· [fp-ir-edition.md](fp-ir-edition.md)  
> **体例**：与 [fp-rcore-translation-preview.md](fp-rcore-translation-preview.md) 同形——**原文** + **短 IR**。  
> **硬规则 / schema**：[fp-translation-hard-rules.md](fp-translation-hard-rules.md) · [fp-ability-ir-schema.md](fp-ability-ir-schema.md)  
> **原文**：Arkham Grimoire（仓库 `docs/reference/arkham-grimoire-v1.0.md`）。  
> **基线**：规则手续译成命名流程；IR 字段与卡面 AbilitySpecIr 同集。  
> 仓库 `docs/fp/` 与 `docs/design/15b-timing-word-priority.md` 在本 `main` 上不存在。卡面对照仍以项目库预览与硬规则为准。

卡面叶只写 `{ "flow": { "flow_id", "env" } }`。本文件展开的是**框架手续自己的 RESOLVE 体**：同样的 `effects` 数组、`Then` / `And` / `If` / `Candidates` / `Ask`、同时拍 / `timing_word`。候选与问询分开：手续只写候选集，询问走既有确认。能力订钩时，订本文件各单元的 `flow_id`。

**框架单元字段**（与卡面同形）：

| 字段 | 框架取值 |
|---|---|
| `ability_id` | `framework:<步>` / `action:<名>` |
| `ability_kind` | 框架强制步用 `forced`；基本行动用 `action`；玩家时间段仍由发起池打开，单元只登记手续 |
| `action_type` | 仅基本行动：`draw` / `gain_resource` / `move` / `investigate` / `engage` / `evade` / `fight` |
| `hook` | 本手续的命名流程、原语场合或响应窗 + `slot`；`resolve` 不写 `timing_word`。响应窗 resolve 订 `window: response` |
| `condition` | 场合谓词；Always 写 `{ "always": null }` |
| `costs` | 通道费不进；基本行动的 1 行动在行动通道 |
| `effects` | 一律数组；叶是 `flow`；候选是 `candidates`；确认是 `ask`（Ask 不拥有 filter） |

`ability_kind: framework` 未列入封闭集，故框架步写 `forced`（引擎直执、无选用）。

---

## 索引

| id | 原文锚 | kind | 命名流程 |
|---|---|---|---|
| `SETUP_FORBID` | 游戏设置期间禁显现与反应 | `forced` | `seq.setup`（具名步 `choose_investigators`） |
| `SETUP_01`…`SETUP_14` | Setup 1–14 | `forced` | `seq.setup`（具名步 `choose_investigators`…`game_begins`） |
| `SETUP_LIFT` | 卸下设置禁令后开局显现 | `forced` | `seq.setup`（具名步 `game_begins`） |
| `MYTHOS_1_1`…`1_5` | 神话 1.1–1.5 | `forced` | `seq.mythos` · `seq.mythos.*` · `seq.draw` |
| `INV_2_1`…`2_3` | 调查 2.1–2.3 | `forced` | `seq.investigation`（具名步 `phase_begins` / `turn_begins` / `take_action` / `turn_ends`） |
| `ENEMY_3_1`…`3_4` | 敌人 3.1–3.4 | `forced` | `seq.enemy` · `seq.enemy` |
| `UPKEEP_4_1`…`4_6` | 维护 4.1–4.6 | `forced` | `seq.upkeep` |
| `DRAW` / `DRAW_CARD` / `RESOLVE_DRAWN` / `TRANSIT_REVELATION` / `ENTER_HAND` | Drawing Cards · Revelation · Enter Hand | `forced` | `seq.draw`（具名步 `draw_card` / `resolve_drawn`）· `move_card` after · `seq.enter_hand` |
| `EFFECT_REVELATION` | 直接结算显现 | `forced` | `seq.effect.revelation` |
| `INITIATION` | 发起 | `forced` | `seq.initiation` |
| `PERFORM` | 发起内结算体 | `forced` | `seq.perform` |
| `LIMBO_FOLLOW` | 结算区后续 | `forced` | `seq.perform` |
| `REACTION_TRIGGER` | 响应窗逐条触发反应 | `forced` | `response_window` |
| `MULLIGAN` | Mulligan | `forced` | `seq.mulligan` |
| `SPAWN` / `ENGAGE_AUTO` / `ENGAGE_ACT` | Spawn · Engagement | `forced` / `action` | `seq.encounter.spawn` · `seq.engage` |
| `ACTION_*` | Draw / Resource / Move / Investigate / Engage / Evade / Fight | `action` | 默认 effects，由 `resolve_effects` 结算，不订 `seq.perform` |
| `AOO` | Attack of Opportunity | 写在 `framework:perform` | 付费之后、效果之前 |
| `ST` | Skill Test Timing | `forced` | `seq.skill_test` |
| `DEAL` / `DEFEAT` / `ELIM` | Dealing · Defeat · Elimination | `forced` | `seq.effect.deal` · `seq.effect.defeat` · `seq.investigator.eliminate` |

玩家时间段（`[free]` Player Window）不是能力单元：神话 1.1 后、1.4 每位后、1.5 前；调查 2.1 后、2.2.1 前/后、2.2.2 前；敌人 3.2 后、3.3 每位后；维护 4.3 后；检定 ST.2 后、ST.3 后。

---

## Setup

### SETUP_FORBID · 游戏设置期间禁显现与反应 · `forced`

游戏设置期间禁止显现和反应能力触发。本手续订 `(seq.setup, step: choose_investigators, when)`，在 Setup 1 开始时挂上 gate。寿命 `while_setup`：Setup 1 开始到 Setup 14「游戏开始时」结束。寿命本身不卸 gate。卸下见 `SETUP_LIFT`。

```json
{
  "ability_id": "framework:setup_forbid",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "choose_investigators",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "register": {
            "gate": "forbid_revelation",
            "lifetime": "while_setup"
          }
        },
        "right": {
          "register": {
            "gate": "forbid_reaction",
            "lifetime": "while_setup"
          }
        }
      }
    }
  ]
}
```

### SETUP_01 · 选定调查员 · `forced`

**EN**

> 1. Choose investigators. Each player chooses an investigator and places that investigator’s card in their play area. (Note that players must each choose a different investigator to play.)

每位玩家从本剧本该玩家可选、且尚未放置的调查员卡里选定一名，放入自己的场面。放置后，after 窗开火该调查员订在 `(seq.setup, step: choose_investigators, after)` 上的 setup 能力。框架不另加空 after 单元，也不调用 `seq.perform`。

```json
{
  "ability_id": "framework:setup_01",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "choose_investigators",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "already_placed",
        "val": {
          "each_in": {
            "entity": "investigator",
            "zones": [
              "play_area"
            ]
          }
        }
      }
    },
    {
      "select": {
        "bind_key": "picked_investigator",
        "from": {
          "set_diff": {
            "from": "campaign_investigator_cards",
            "exclude": {
              "memory": {
                "key": "already_placed"
              }
            }
          }
        }
      }
    },
    {
      "move_card": {
        "card": {
          "memory": {
            "key": "picked_investigator"
          }
        },
        "to": "play_area"
      }
    }
  ]
}
```

有 Setup 正文时，该调查员卡自己的强制能力订 `on seq.setup step choose_investigators after`，`when controller_of(subject) == controller`，正文是 Setup 段译出的效果组合。Revised Core 01501–01505 没有 Setup 正文，本版不装这条能力。

### SETUP_02 · 放置创伤 · `forced`

**EN**

> 2. Take trauma damage/horror. In campaign play, each player places damage equal to their physical trauma, and horror equal to their mental trauma, on their investigator card.

```json
{
  "ability_id": "framework:setup_02",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "apply_trauma",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": {
                "char": {
                  "of": {
                    "ref": "controller"
                  },
                  "name": "physical_trauma"
                }
              },
              "target": "controller",
              "direct": true
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": {
                "char": {
                  "of": {
                    "ref": "controller"
                  },
                  "name": "mental_trauma"
                }
              },
              "target": "controller",
              "direct": true
            }
          }
        }
      }
    }
  ]
}
```

创伤点数为 0 时不结算。本步不另开击败手续；击败由放置后的常态检测开火。

### SETUP_03 · 选定队长 · `forced`

**EN**

> 3. Choose lead investigator. Choose a player to be the lead investigator for this game. That player takes the lead investigator token.

Grimoire 写 *for this game*。队长 Registration 用 `lifetime: while_in_campaign`，不随单场或离场卸下。

```json
{
  "ability_id": "framework:setup_03",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "choose_lead",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_lead",
        "from": {
          "each_in": {
            "entity": "investigator"
          }
        }
      }
    },
    {
      "register": {
        "lifetime": "while_in_campaign",
        "stat": "lead",
        "bearer": {
          "memory": {
            "key": "picked_lead"
          }
        }
      }
    }
  ]
}
```

### SETUP_04 · 洗调查员牌库 · `forced`

**EN**

> 4. Assemble and shuffle investigator decks.

```json
{
  "ability_id": "framework:setup_04",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "shuffle_investigator_decks",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "repeat": {
        "over": {
          "each_in": {
            "entity": "investigator"
          }
        },
        "bind_key": "setup_investigator",
        "body": [
          {
            "flow": {
              "flow_id": "seq.effect.shuffle",
              "env": {
                "region": {
                  "each_in": {
                    "entity": "region",
                    "zones": [
                      "investigator_deck"
                    ],
                    "host": {
                      "memory": {
                        "key": "setup_investigator"
                      }
                    }
                  }
                }
              }
            }
          }
        ]
      }
    }
  ]
}
```

组牌库是桌外构筑。洗牌是本手续 RESOLVE 的区划序写入，走 `seq.effect.shuffle`。

### SETUP_05 · 准备可用标记种类 · `forced`

**EN**

> 5. Assemble token pool.

本步准备本场就绪可用的标记种类，缩小当前枚举。不是摆实体供应堆。本场特殊种类取本场冒险设置给出的集合 `scenario_special_types`。该冒险若不给出特殊种类，查询结果才是空集。框架步不写死空集。本场进行中种类集仍可扩大。

```json
{
  "ability_id": "framework:setup_05",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "assemble_token_pool",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "lifetime": "while_in_game",
        "stat": "token_types",
        "value": [
          "damage",
          "horror",
          "clue",
          "doom",
          "resource",
          "action",
          "ammo",
          "charge",
          "secret",
          "supply"
        ],
        "scenario_special_types": {
          "set": "scenario_special_types"
        }
      }
    }
  ]
}
```

### SETUP_06 · 组混乱袋 · `forced`

**EN**

> 6. Assemble the chaos bag. Place the chaos tokens as indicated by the campaign setup instructions into the chaos bag.

```json
{
  "ability_id": "framework:setup_06",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "assemble_chaos_bag",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "chronicle_log": {
        "text": "chaos_bag_setup"
      }
    }
  ]
}
```

### SETUP_07 · 起始资源 · `forced`

**EN**

> 7. Collect starting resources. Each investigator gains 5 resources from the token pool.

```json
{
  "ability_id": "framework:setup_07",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "starting_resources",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 5,
          "investigator": {
            "each_in": {
              "entity": "investigator"
            }
          }
        }
      }
    }
  ]
}
```

### SETUP_08 · 起手与调度 · `forced`

**EN**

> 8. Draw opening hands. Each player draws 5 cards. Each player may mulligan any cards in their opening hand once.
>
> Each weakness card drawn during this step is ignored, set aside (without resolving it), and replaced by drawing another card from the deck. Upon completion of this step, shuffle each of the set-aside weakness cards back into their owner’s deck.

本步调用通用调度序列 `seq.mulligan`。起手抽牌走完整 `seq.draw`，加入手牌是这次抽牌的一部分。进入过渡区的弱点移入 `opening_weakness`，该区的牌不入手、不结算显现。游戏设置期间 `forbid_revelation` 挡住显现发起。调度、补抽和一次洗回都在该序列内。`seq.draw` 只写已登记参数。

```json
{
  "ability_id": "framework:setup_08",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "opening_hands",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.mulligan",
        "env": {
          "investigator": "controller",
          "amount": 5
        }
      }
    }
  ]
}
```

`may` 调度：Ask 允许空选。SETUP_08 只调用 `seq.mulligan(investigator: controller, amount: 5)`。

### SETUP_09 · 读冒险导入 · `forced`

**EN**

> 9. Read the scenario introduction in the campaign guide.

```json
{
  "ability_id": "framework:setup_09",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "read_intro",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "chronicle_log": {
        "text": "scenario_intro"
      }
    }
  ]
}
```

桌谈可空。导入改写前步时，按指南重跑被改写的步。

### SETUP_10 · 冒险设置 · `forced`

**EN**

> 10. Perform the scenario setup instructions in the campaign guide.

```json
{
  "ability_id": "framework:setup_10",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "scenario_setup",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "chronicle_log": {
        "text": "scenario_setup"
      }
    }
  ]
}
```

指南正文是效果组合，挂在本手续 RESOLVE。地点进场若已揭示，随后按揭示放线索。

### SETUP_11 · 置密谋牌库 · `forced`

**EN**

> 11. Set agenda deck. Assemble the agenda deck in sequential order, with the art side faceup, so that “agenda 1a” is on top. Read the story text on agenda 1a.

```json
{
  "ability_id": "framework:setup_11",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "set_agenda_deck",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "agenda_cards",
        "val": {
          "each_in": {
            "entity": "card",
            "card_types": [
              "agenda"
            ],
            "zones": [
              "set_aside"
            ]
          }
        }
      }
    },
    {
      "then": {
        "before": {
          "set_face": {
            "card": {
              "memory": {
                "key": "agenda_cards"
              }
            },
            "face": "a"
          }
        },
        "then": {
          "move_card": {
            "card": {
              "memory": {
                "key": "agenda_cards"
              }
            },
            "to": "agenda_deck"
          }
        }
      }
    }
  ]
}
```

### SETUP_12 · 置场景牌库 · `forced`

**EN**

> 12. Set act deck. Assemble the act deck in sequential order, with the art side faceup, so that “act 1a” is on top.

```json
{
  "ability_id": "framework:setup_12",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "set_act_deck",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "act_cards",
        "val": {
          "each_in": {
            "entity": "card",
            "card_types": [
              "act"
            ],
            "zones": [
              "set_aside"
            ]
          }
        }
      }
    },
    {
      "then": {
        "before": {
          "set_face": {
            "card": {
              "memory": {
                "key": "act_cards"
              }
            },
            "face": "a"
          }
        },
        "then": {
          "move_card": {
            "card": {
              "memory": {
                "key": "act_cards"
              }
            },
            "to": "act_deck"
          }
        }
      }
    }
  ]
}
```

### SETUP_13 · 置冒险参考卡 · `forced`

**EN**

> 13. Place the scenario reference card next to the agenda deck.

```json
{
  "ability_id": "framework:setup_13",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "place_reference",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "reference_card",
        "val": {
          "each_in": {
            "entity": "card",
            "card_types": [
              "scenario_reference"
            ],
            "zones": [
              "set_aside"
            ]
          }
        }
      }
    },
    {
      "then": {
        "before": {
          "if": {
            "pred": {
              "any": [
                {
                  "eq": [
                    {
                      "step": "difficulty"
                    },
                    {
                      "lit": "hard"
                    }
                  ]
                },
                {
                  "eq": [
                    {
                      "step": "difficulty"
                    },
                    {
                      "lit": "expert"
                    }
                  ]
                }
              ]
            },
            "then": {
              "set_face": {
                "card": {
                  "memory": {
                    "key": "reference_card"
                  }
                },
                "face": "b"
              }
            },
            "else": {
              "set_face": {
                "card": {
                  "memory": {
                    "key": "reference_card"
                  }
                },
                "face": "a"
              }
            }
          }
        },
        "then": {
          "move_card": {
            "card": {
              "memory": {
                "key": "reference_card"
              }
            },
            "to": "scenario_reference"
          }
        }
      }
    }
  ]
}
```

### SETUP_14 · 游戏开始时 · `forced`

**EN**

> 14. Resolve any “When the game begins” abilities.

```json
{
  "ability_id": "framework:setup_14",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "game_begins",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

本步只打开「游戏开始时」同时拍。具体能力各自订本钩。本步结束后由 `SETUP_LIFT` 先卸下设置禁令，再开局显现。

### SETUP_LIFT · 卸下设置禁令后开局显现 · `forced`

Setup 14「游戏开始时」结束后结算一次。本手续订 `(seq.setup, step: game_begins, after)`。正文用 Then：先卸下 `while_setup`，再按玩家顺序结算手里的显现。开局显现写在卸下之后，不另订一条相同 after 钩。不订 `seq.enter_hand`，也不走抽出后的入手显现路径。

```json
{
  "ability_id": "framework:setup_lift",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.setup",
    "step": "game_begins",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "unregister": {
            "lifetime": "while_setup"
          }
        },
        "then": {
          "repeat": {
            "over": {
              "each_in": {
                "entity": "investigator"
              }
            },
            "bind_key": "current_investigator",
            "body": [
              {
                "flow": {
                  "flow_id": "seq.effect.revelation",
                  "env": {
                    "investigator": {
                      "memory": {
                        "key": "current_investigator"
                      }
                    }
                  }
                }
              }
            ],
            "order": "player_order"
          }
        }
      }
    }
  ]
}
```

### ROUND_BEGIN · 轮开始 · `forced`

**EN**

> As this is the first framework event of the round, it also formalizes the beginning of a new game round.

第一轮跳过神话，直接进入调查。

```json
{
  "ability_id": "framework:round_begin",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.round",
    "step": "round_begins",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "eq": [
            {
              "step": "round"
            },
            {
              "lit": 1
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.investigation",
            "env": {}
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.mythos",
            "env": {}
          }
        }
      }
    }
  ]
}
```

### MYTHOS_1_1 · 神话开始 · `forced`

**EN**

> 1.1 Mythos phase begins.

```json
{
  "ability_id": "framework:mythos_1_1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.mythos",
    "step": "phase_begins",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

手续打开后接 `[free]` 玩家时间段。

### MYTHOS_1_2 · 放置毁灭 · `forced`

**EN**

> 1.2 Place 1 doom on the current agenda. Take 1 doom from the token pool, and place it on the current agenda card.

```json
{
  "ability_id": "framework:mythos_1_2",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.mythos",
    "step": "place_doom",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "doom",
        "amount": 1,
        "from": "$supply",
        "to": "current_agenda"
      }
    }
  ]
}
```

神话放置与卡面放置共用毁灭叶；本步**不**推进密谋。阈值在 1.3。

### MYTHOS_1_3 · 检查毁灭阈值 · `forced`

**EN**

> 1.3 Check doom threshold. Compare the total number of doom in play with the doom threshold of the current agenda. If the value of doom in play equals or exceeds the doom threshold, the agenda deck advances.

密谋带 Objective 时本步不因阈值推进。除非卡面写明可推进，这是密谋唯一自动推进时点。

```json
{
  "ability_id": "framework:mythos_1_3",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.mythos.check_doom_threshold",
    "slot": "resolve"
  },
  "condition": {
    "not": {
      "eq": [
        {
          "proj": {
            "of": {
              "ref": "current_agenda"
            },
            "field": "has_objective"
          }
        },
        {
          "lit": true
        }
      ]
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": "doom_in_play"
              }
            },
            "op": "ge",
            "right": {
              "char": {
                "of": {
                  "ref": "current_agenda"
                },
                "name": "doom_threshold"
              }
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.advance",
            "env": {}
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

清场上全部毁灭与推进是 `Then`：清毁灭 CREATED≥1 才翻面。`place_doom` 无 `may_advance`。卡面「可导致推进」另写 `Then(place → seq.advance)`，与本步同核。

### AGENDA_ADVANCE · 密谋推进 · `forced`

**EN**

> When the agenda deck advances, remove all doom from play, returning them to the token pool. Turn the current agenda over, read the story text, and follow any advancement instructions. Unless otherwise directed, the front side of the next sequential agenda card becomes the new current agenda, and the advancing agenda is simultaneously removed from the game.

```json
{
  "ability_id": "framework:agenda_advance",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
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
              "lit": "agenda"
            }
          ]
        },
        "then": {
          "seq": [
            {
              "repeat": {
                "over": {
                  "each_in": {
                    "entity": "card",
                    "zones": [
                      "play_area"
                    ]
                  }
                },
                "bind_key": "doom_card",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "cmp": {
                          "left": {
                            "char": {
                              "of": {
                                "memory": {
                                  "key": "doom_card"
                                }
                              },
                              "name": "doom"
                            }
                          },
                          "op": "gt",
                          "right": {
                            "lit": 0
                          }
                        }
                      },
                      "then": {
                        "transfer_marker": {
                          "kind": "doom",
                          "amount": {
                            "char": {
                              "of": {
                                "memory": {
                                  "key": "doom_card"
                                }
                              },
                              "name": "doom"
                            }
                          },
                          "from": {
                            "memory": {
                              "key": "doom_card"
                            }
                          },
                          "to": "$supply"
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            },
            {
              "then": {
                "before": {
                  "set_face": {
                    "card": "current_agenda",
                    "face": "b"
                  }
                },
                "then": {
                  "then": {
                    "before": {
                      "flow": {
                        "flow_id": "seq.perform",
                        "env": {
                          "card": "current_agenda",
                          "ability_kind": "forced"
                        }
                      }
                    },
                    "then": {
                      "and": {
                        "left": {
                          "move_card": {
                            "card": "current_agenda",
                            "to": "removed_from_game"
                          }
                        },
                        "right": {
                          "group": [
                            {
                              "query": {
                                "bind_key": "next_agenda",
                                "val": {
                                  "top_card": {
                                    "lit": "agenda_deck"
                                  }
                                }
                              }
                            },
                            {
                              "then": {
                                "before": {
                                  "set_face": {
                                    "card": {
                                      "memory": {
                                        "key": "next_agenda"
                                      }
                                    },
                                    "face": "a"
                                  }
                                },
                                "then": {
                                  "move_card": {
                                    "card": {
                                      "memory": {
                                        "key": "next_agenda"
                                      }
                                    },
                                    "to": "current_agenda"
                                  }
                                }
                              }
                            }
                          ]
                        }
                      }
                    }
                  }
                }
              }
            }
          ]
        },
        "else": {
          "seq": [
            {
              "if": {
                "pred": {
                  "cmp": {
                    "left": {
                      "char": {
                        "of": {
                          "ref": "current_act"
                        },
                        "name": "clues"
                      }
                    },
                    "op": "gt",
                    "right": {
                      "lit": 0
                    }
                  }
                },
                "then": {
                  "transfer_marker": {
                    "kind": "clue",
                    "amount": {
                      "char": {
                        "of": {
                          "ref": "current_act"
                        },
                        "name": "clues"
                      }
                    },
                    "from": "current_act",
                    "to": "$supply"
                  }
                },
                "else": {
                  "pass": null
                }
              }
            },
            {
              "then": {
                "before": {
                  "set_face": {
                    "card": "current_act",
                    "face": "b"
                  }
                },
                "then": {
                  "then": {
                    "before": {
                      "flow": {
                        "flow_id": "seq.perform",
                        "env": {
                          "card": "current_act",
                          "ability_kind": "forced"
                        }
                      }
                    },
                    "then": {
                      "and": {
                        "left": {
                          "move_card": {
                            "card": "current_act",
                            "to": "removed_from_game"
                          }
                        },
                        "right": {
                          "group": [
                            {
                              "query": {
                                "bind_key": "next_act",
                                "val": {
                                  "top_card": {
                                    "lit": "act_deck"
                                  }
                                }
                              }
                            },
                            {
                              "then": {
                                "before": {
                                  "set_face": {
                                    "card": {
                                      "memory": {
                                        "key": "next_act"
                                      }
                                    },
                                    "face": "a"
                                  }
                                },
                                "then": {
                                  "move_card": {
                                    "card": {
                                      "memory": {
                                        "key": "next_act"
                                      }
                                    },
                                    "to": "current_act"
                                  }
                                }
                              }
                            }
                          ]
                        }
                      }
                    }
                  }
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

背面写 `(→R#)` 时，背面结算调用 `seq.scenario.resolution`。场景推进同核，命名流程 `seq.advance`，默认入口是花费线索的卡面/场景能力，不是本阈值步。

### MYTHOS_1_4 · 每位抽取遭遇 · `forced`

**EN**

> 1.4 Each investigator draws 1 encounter card. In player order, each investigator draws the top card of the encounter deck, resolves any revelation abilities on the card, and follows the instructions below based on the card’s type.

```json
{
  "ability_id": "framework:mythos_1_4",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.mythos",
    "step": "draw_encounter",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "repeat": {
        "over": {
          "each_in": {
            "entity": "investigator"
          }
        },
        "bind_key": "mythos_investigator",
        "body": [
          {
            "flow": {
              "flow_id": "seq.draw",
              "env": {
                "amount": 1,
                "investigator": {
                  "memory": {
                    "key": "mythos_investigator"
                  }
                },
                "source": "encounter_deck"
              }
            }
          }
        ],
        "order": "player_order"
      }
    }
  ]
}
```

每位抽完、仍有下一位时，打开神话抽取后玩家时间段。本步按玩家顺序逐位抽遭遇：每位只调用完整 `seq.draw`，加入手牌是这次抽牌的一部分。结算后仍停在结算区的牌见 `LIMBO_FOLLOW`。

### MYTHOS_1_5 · 神话结束 · `forced`

**EN**

> 1.5 Mythos phase ends.

```json
{
  "ability_id": "framework:mythos_1_5",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.mythos",
    "step": "phase_ends",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "unregister": {
        "lifetime": "end_of_phase"
      }
    }
  ]
}
```

结束前打开神话结束前玩家时间段。

### INV_2_1 · 调查开始 · `forced`

**EN**

> 2.1 Investigation phase begins.

```json
{
  "ability_id": "framework:inv_2_1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "phase_begins",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

### INV_2_2 · 下一位回合开始 · `forced`

**EN**

> 2.2 Next investigator’s turn begins. The investigators choose among themselves who will take this turn. At the beginning of their turn, each investigator gains three actions.

```json
{
  "ability_id": "framework:inv_2_2",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "turn_begins",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "next_turn_investigator",
        "from": {
          "each_in": {
            "entity": "investigator"
          }
        }
      }
    },
    {
      "transfer_marker": {
        "kind": "action",
        "amount": 3,
        "from": "$supply",
        "to": {
          "memory": {
            "key": "next_turn_investigator"
          }
        }
      }
    }
  ]
}
```

候选排除本轮已结束回合的调查员。跨回合 ±行动在本步消耗 Constraints，不写进座位常值。`seq.effect.gain_action` 是纸面无名的框架句铸造叶。

### INV_2_2_1 · 采取行动 · `forced`

**EN**

> 2.2.1 Investigator takes an action, if able. After an investigator takes an action, return to the previous player window.

```json
{
  "ability_id": "framework:inv_2_2_1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "take_action",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "chosen_action",
        "options": [
          "draw",
          "gain_resource",
          "activate",
          "play",
          "move",
          "investigate",
          "engage",
          "evade",
          "fight",
          "parley",
          "resign",
          "end_turn"
        ]
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "memory": {
                "key": "chosen_action"
              }
            },
            {
              "lit": "end_turn"
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.investigation",
            "env": {
              "step": "turn_ends"
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.initiation",
            "env": {
              "action_type": {
                "memory": {
                  "key": "chosen_action"
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

选定后由对应行动单元结算。行动通道收 1 行动，不写入本单元 `costs`。

### INV_2_2_2 · 回合结束 · `forced`

**EN**

> 2.2.2 Investigator’s turn ends. … they forfeit all remaining actions.

```json
{
  "ability_id": "framework:inv_2_2_2",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "turn_ends",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "char": {
                "of": {
                  "ref": "active_investigator"
                },
                "name": "actions_remaining"
              }
            },
            "op": "gt",
            "right": {
              "lit": 0
            }
          }
        },
        "then": {
          "transfer_marker": {
            "kind": "action",
            "amount": {
              "char": {
                "of": {
                  "ref": "active_investigator"
                },
                "name": "actions_remaining"
              }
            },
            "from": "active_investigator",
            "to": "$supply"
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

仍有调查员未行动则回到 2.2；否则 2.3。

### INV_2_3 · 调查结束 · `forced`

**EN**

> 2.3 Investigation phase ends.

```json
{
  "ability_id": "framework:inv_2_3",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "phase_ends",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "unregister": {
        "lifetime": "end_of_phase"
      }
    }
  ]
}
```

### ENEMY_3_1 · 敌人阶段开始 · `forced`

**EN**

> 3.1 Enemy phase begins.

```json
{
  "ability_id": "framework:enemy_3_1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "phase_begins",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

### ENEMY_3_2 · 猎手与巡逻移动 · `forced`

**EN**

> 3.2 Hunter and patrol enemies move. Resolve the hunter and patrol keywords for each ready, unengaged enemy that has one of those keywords.

```json
{
  "ability_id": "framework:enemy_3_2",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "hunter_move",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

本步只枚举未横置、未交战的敌人，并打开消费槽。移动体不在本文件展开。移动后的自动接战见 `ENGAGE_AUTO`。步末打开敌人移动后玩家时间段。

### ENEMY_3_3 · 已交战敌人攻击 · `forced`

**EN**

> 3.3 Next investigator resolves engaged enemy attacks. Each ready, engaged enemy makes an attack against the investigator to which it is engaged. … exhaust the enemy.

```json
{
  "ability_id": "framework:enemy_3_3",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "engaged_attacks",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "repeat": {
        "until": {
          "eq": [
            {
              "count": {
                "set": {
                  "filter_where": {
                    "over": {
                      "each_in": {
                        "entity": "enemy",
                        "engaged_with": {
                          "step": "investigator"
                        }
                      }
                    },
                    "bind": "it",
                    "pred": {
                      "all": [
                        {
                          "not": {
                            "eq": [
                              {
                                "proj": {
                                  "of": {
                                    "var": "it"
                                  },
                                  "field": "exhausted"
                                }
                              },
                              {
                                "lit": true
                              }
                            ]
                          }
                        },
                        {
                          "not": {
                            "includes": [
                              {
                                "proj": {
                                  "of": {
                                    "var": "it"
                                  },
                                  "field": "keywords"
                                }
                              },
                              {
                                "lit": "massive"
                              }
                            ]
                          }
                        }
                      ]
                    }
                  }
                }
              }
            },
            {
              "lit": 0
            }
          ]
        },
        "body": [
          {
            "then": {
              "before": {
                "group": [
                  {
                    "select": {
                      "bind_key": "attack_order",
                      "from": {
                        "filter_where": {
                          "over": {
                            "each_in": {
                              "entity": "enemy",
                              "engaged_with": {
                                "step": "investigator"
                              }
                            }
                          },
                          "bind": "it",
                          "pred": {
                            "all": [
                              {
                                "not": {
                                  "eq": [
                                    {
                                      "proj": {
                                        "of": {
                                          "var": "it"
                                        },
                                        "field": "exhausted"
                                      }
                                    },
                                    {
                                      "lit": true
                                    }
                                  ]
                                }
                              },
                              {
                                "not": {
                                  "includes": [
                                    {
                                      "proj": {
                                        "of": {
                                          "var": "it"
                                        },
                                        "field": "keywords"
                                      }
                                    },
                                    {
                                      "lit": "massive"
                                    }
                                  ]
                                }
                              }
                            ]
                          }
                        }
                      }
                    }
                  },
                  {
                    "flow": {
                      "flow_id": "seq.enemy.attack",
                      "env": {
                        "attack_kind": "phase",
                        "enemy": {
                          "memory": {
                            "key": "attack_order"
                          }
                        },
                        "investigator": {
                          "step": "investigator"
                        }
                      }
                    }
                  }
                ]
              },
              "then": {
                "flow": {
                  "flow_id": "seq.effect.exhaust",
                  "env": {
                    "card": {
                      "memory": {
                        "key": "attack_order"
                      }
                    }
                  }
                }
              }
            }
          }
        ]
      }
    }
  ]
}
```

按玩家顺序，每位调查员结算其全部已交战未横置敌人。多敌顺序由被攻击者 Ask。攻击手续见 `ENEMY_ATTACK`。每位后打开攻击之间玩家时间段。

### ENEMY_3_4 · 敌人阶段结束 · `forced`

**EN**

> 3.4 Enemy phase ends.

```json
{
  "ability_id": "framework:enemy_3_4",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "phase_ends",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "unregister": {
        "lifetime": "end_of_phase"
      }
    }
  ]
}
```

### UPKEEP_4_1 · 维护开始 · `forced`

**EN**

> 4.1 Upkeep phase begins.

```json
{
  "ability_id": "framework:upkeep_4_1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.upkeep",
    "step": "phase_begins",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

### UPKEEP_4_2 · 翻迷你卡 · `forced`

**EN**

> 4.2 Flip mini-cards or tokens. Flip each investigator’s mini-card or investigator token back to its active side.

```json
{
  "ability_id": "framework:upkeep_4_2",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.upkeep",
    "step": "flip_mini_cards",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.ready",
        "env": {
          "card": {
            "each_in": {
              "entity": "investigator"
            }
          }
        }
      }
    }
  ]
}
```

迷你卡朝向是形态原语；此处用重整叶表示翻回可行动面。

### UPKEEP_4_3 · 重整 · `forced`

**EN**

> 4.3 Ready exhausted cards. Simultaneously ready each exhausted card.

```json
{
  "ability_id": "framework:upkeep_4_3",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.upkeep",
    "step": "ready_exhausted",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.ready",
        "env": {
          "card": {
            "each_in": {
              "entity": "card",
              "exhausted": true
            }
          }
        }
      }
    }
  ]
}
```

同时重整。重整后自动接战见 `ENGAGE_AUTO`。其后打开维护重整后玩家时间段。

### UPKEEP_4_4 · 抽取并获得资源 · `forced`

**EN**

> 4.4 Each investigator draws 1 card and gains 1 resource. In player order, each investigator draws 1 card. Once those cards have been drawn, each investigator gains 1 resource.

```json
{
  "ability_id": "framework:upkeep_4_4",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.upkeep",
    "step": "draw_and_resource",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "repeat": {
            "over": {
              "each_in": {
                "entity": "investigator"
              }
            },
            "bind_key": "upkeep_investigator",
            "body": [
              {
                "flow": {
                  "flow_id": "seq.draw",
                  "env": {
                    "amount": 1,
                    "investigator": {
                      "memory": {
                        "key": "upkeep_investigator"
                      }
                    }
                  }
                }
              }
            ],
            "order": "player_order"
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 1,
              "investigator": {
                "each_in": {
                  "entity": "investigator"
                }
              },
              "order": "player_order"
            }
          }
        }
      }
    }
  ]
}
```

先全员抽取，再全员获得资源。抽取核见 `DRAW`。

### UPKEEP_4_5 · 检查手牌上限 · `forced`

**EN**

> 4.5 Each investigator checks hand size. In player order, each investigator with more than 8 cards in hand chooses and discards cards from their hand until they have 8 cards remaining.

```json
{
  "ability_id": "framework:upkeep_4_5",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.upkeep",
    "step": "check_hand_size",
    "slot": "resolve"
  },
  "condition": {
    "cmp": {
      "left": {
        "count": {
          "set": {
            "each_in": {
              "entity": "card",
              "in": {
                "each_in": {
                  "entity": "region",
                  "zones": [
                    "hand"
                  ],
                  "host": {
                    "ref": "controller"
                  }
                }
              }
            }
          }
        }
      },
      "op": "gt",
      "right": {
        "lit": 8
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "discard_to_limit",
        "quantity": {
          "exact": {
            "sub": [
              {
                "count": {
                  "set": {
                    "each_in": {
                      "entity": "card",
                      "in": {
                        "each_in": {
                          "entity": "region",
                          "zones": [
                            "hand"
                          ],
                          "host": {
                            "ref": "controller"
                          }
                        }
                      }
                    }
                  }
                }
              },
              {
                "lit": 8
              }
            ]
          }
        },
        "from": {
          "each_in": {
            "entity": "card",
            "in": {
              "each_in": {
                "entity": "region",
                "zones": [
                  "hand"
                ],
                "host": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "from": "hand",
          "cards": {
            "memory": {
              "key": "discard_to_limit"
            }
          },
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}
```

Ask 次数 = 手牌数 − 上限。按玩家顺序逐人确认。

### UPKEEP_4_6 · 维护结束 · `forced`

**EN**

> 4.6 Upkeep phase ends.

```json
{
  "ability_id": "framework:upkeep_4_6",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.upkeep",
    "step": "phase_ends",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "unregister": {
        "lifetime": "end_of_phase"
      }
    }
  ]
}
```

维护阶段结束。一轮结束另订 `seq.round step round_ends`，避免跳过维护阶段丢失一轮结束时点。

### ROUND_END · 轮结束 · `forced`

**EN**

> As the upkeep phase is the final phase in the round, this step also formalizes the end of the round. Any active “until the end of the round” lasting effects expire at this time.

```json
{
  "ability_id": "framework:round_end",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.round",
    "step": "round_ends",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "unregister": {
        "lifetime": "until_end_of_round"
      }
    }
  ]
}
```

*At the end of the round* 订 `on seq.round step round_ends at`。

---

## 抽取与入手

### DRAW · 抽牌外层 · `forced`

**EN**

> When a player is instructed to draw one or more cards, those cards are drawn from the top of their investigator deck and added to their hand. If an investigator with an empty deck needs to draw, that investigator immediately shuffles their discard pile back into their deck, then draws the card and takes one horror. If an investigator would draw from an empty deck and has no cards in their discard pile, that investigator is immediately defeated and suffers 1 mental trauma.

抽牌外层统一归一化来源与张数循环：调用方未显式传 `source`（帧读 `"none"`）时，缺省取 `step.investigator.deck`；显式传 `encounter_deck` / `cultist_deck` 等非玩家牌库时按传入来源走。随后按 `step.amount` 逐次进入单张抽取具名步 `draw_card`，再对非调度弱点的牌进入单张抽出结算步 `resolve_drawn`（先入 `step.investigator.transit` 触发过渡区显现，再按牌型默认收束）。

```json
{
  "ability_id": "framework:draw",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.draw",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "eq": [
            {
              "step": "source"
            },
            {
              "lit": "none"
            }
          ]
        },
        "then": {
          "query": {
            "bind_key": "draw_source",
            "val": {
              "each_in": {
                "entity": "region",
                "zones": [
                  "investigator_deck"
                ],
                "host": {
                  "step": "investigator"
                }
              }
            }
          }
        },
        "else": {
          "query": {
            "bind_key": "draw_source",
            "val": {
              "step": "source"
            }
          }
        }
      }
    },
    {
      "repeat": {
        "times": {
          "step": "amount"
        },
        "body": [
          {
            "flow": {
              "flow_id": "seq.draw",
              "env": {
                "step": "draw_card",
                "investigator": {
                  "step": "investigator"
                },
                "source": {
                  "memory": {
                    "key": "draw_source"
                  }
                }
              }
            }
          }
        ]
      }
    }
  ]
}
```

### DRAW_CARD · 单张抽取 · `forced`

单张抽取生命周期（`on seq.draw step draw_card`）：先检查空牌库（调查员牌库与弃牌堆双空 → 立即承受 1 点精神创伤并击败；调查员牌库为空而弃牌堆非空 → 先洗回弃牌堆并在抽出该牌时同时受 1 点恐惧；遭遇牌库为空而遭遇弃牌堆非空 → 洗回遭遇弃牌堆）。若来源非空，用 `top_card(step.source)` 取顶牌；若处于 `seq.mulligan` 且为弱点则直接移入 `step.investigator.opening_weakness`（不进过渡区、不触发显现），否则调用 `seq.draw(step: resolve_drawn)` 统一结算单张抽出。

```json
{
  "ability_id": "framework:draw_card",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.draw",
    "step": "draw_card",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "all": [
            {
              "eq": [
                {
                  "step": "source"
                },
                {
                  "each_in": {
                    "entity": "region",
                    "zones": [
                      "investigator_deck"
                    ],
                    "host": {
                      "step": "investigator"
                    }
                  }
                }
              ]
            },
            {
              "eq": [
                {
                  "count": {
                    "set": {
                      "each_in": {
                        "entity": "card",
                        "in": {
                          "each_in": {
                            "entity": "region",
                            "zones": [
                              "investigator_deck"
                            ],
                            "host": {
                              "step": "investigator"
                            }
                          }
                        }
                      }
                    }
                  }
                },
                {
                  "lit": 0
                }
              ]
            }
          ]
        },
        "then": {
          "if": {
            "pred": {
              "eq": [
                {
                  "count": {
                    "set": {
                      "each_in": {
                        "entity": "card",
                        "in": {
                          "each_in": {
                            "entity": "region",
                            "zones": [
                              "investigator_discard"
                            ],
                            "host": {
                              "step": "investigator"
                            }
                          }
                        }
                      }
                    }
                  }
                },
                {
                  "lit": 0
                }
              ]
            },
            "then": {
              "seq": [
                {
                  "query": {
                    "bind_key": "empty_reshuffle_horror",
                    "val": {
                      "lit": false
                    }
                  }
                },
                {
                  "and": {
                    "left": {
                      "register": {
                        "lifetime": "while_in_campaign",
                        "bearer": {
                          "step": "investigator"
                        },
                        "stat": "mental_trauma",
                        "op": "add",
                        "value": 1
                      }
                    },
                    "right": {
                      "flow": {
                        "flow_id": "seq.effect.defeat",
                        "env": {
                          "investigator": {
                            "step": "investigator"
                          }
                        }
                      }
                    }
                  }
                }
              ]
            },
            "else": {
              "seq": [
                {
                  "query": {
                    "bind_key": "empty_reshuffle_horror",
                    "val": {
                      "lit": true
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.effect.shuffle",
                    "env": {
                      "region": {
                        "each_in": {
                          "entity": "region",
                          "zones": [
                            "investigator_deck"
                          ],
                          "host": {
                            "step": "investigator"
                          }
                        }
                      },
                      "from": {
                        "each_in": {
                          "entity": "region",
                          "zones": [
                            "investigator_discard"
                          ],
                          "host": {
                            "step": "investigator"
                          }
                        }
                      }
                    }
                  }
                }
              ]
            }
          }
        },
        "else": {
          "seq": [
            {
              "query": {
                "bind_key": "empty_reshuffle_horror",
                "val": {
                  "lit": false
                }
              }
            },
            {
              "if": {
                "pred": {
                  "all": [
                    {
                      "eq": [
                        {
                          "step": "source"
                        },
                        "encounter_deck"
                      ]
                    },
                    {
                      "eq": [
                        {
                          "count": {
                            "set": "encounter_deck"
                          }
                        },
                        {
                          "lit": 0
                        }
                      ]
                    },
                    {
                      "cmp": {
                        "left": {
                          "count": {
                            "set": "encounter_discard"
                          }
                        },
                        "op": "ge",
                        "right": {
                          "lit": 1
                        }
                      }
                    }
                  ]
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.effect.shuffle",
                    "env": {
                      "region": "encounter_deck",
                      "from": "encounter_discard"
                    }
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          ]
        }
      }
    },
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "card",
                    "in": {
                      "step": "source"
                    }
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "query": {
                "bind_key": "drawn_card",
                "val": {
                  "top_card": {
                    "step": "source"
                  }
                }
              }
            },
            {
              "if": {
                "pred": {
                  "all": [
                    {
                      "eq": [
                        {
                          "step": "causing_flow"
                        },
                        {
                          "lit": "seq.mulligan"
                        }
                      ]
                    },
                    {
                      "eq": [
                        {
                          "proj": {
                            "of": {
                              "memory": {
                                "key": "drawn_card"
                              }
                            },
                            "field": "is_weakness"
                          }
                        },
                        {
                          "lit": true
                        }
                      ]
                    }
                  ]
                },
                "then": {
                  "move_card": {
                    "card": {
                      "memory": {
                        "key": "drawn_card"
                      }
                    },
                    "to": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "opening_weakness"
                        ],
                        "host": {
                          "step": "investigator"
                        }
                      }
                    }
                  }
                },
                "else": {
                  "if": {
                    "pred": {
                      "eq": [
                        {
                          "memory": {
                            "key": "empty_reshuffle_horror"
                          }
                        },
                        {
                          "lit": true
                        }
                      ]
                    },
                    "then": {
                      "and": {
                        "left": {
                          "flow": {
                            "flow_id": "seq.draw",
                            "env": {
                              "step": "resolve_drawn",
                              "card": {
                                "memory": {
                                  "key": "drawn_card"
                                }
                              },
                              "investigator": {
                                "step": "investigator"
                              }
                            }
                          }
                        },
                        "right": {
                          "flow": {
                            "flow_id": "seq.effect.deal",
                            "env": {
                              "kind": "horror",
                              "amount": 1,
                              "target": {
                                "step": "investigator"
                              }
                            }
                          }
                        }
                      }
                    },
                    "else": {
                      "flow": {
                        "flow_id": "seq.draw",
                        "env": {
                          "step": "resolve_drawn",
                          "card": {
                            "memory": {
                              "key": "drawn_card"
                            }
                          },
                          "investigator": {
                            "step": "investigator"
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

### RESOLVE_DRAWN · 单张抽出结算 · `forced`

已确定具体牌张与所属调查员后的单张抽出信封（`on seq.draw step resolve_drawn`）。牌库抽牌（`draw_card`）、指定抽牌（如 `01106` 抽弃牌堆食尸鬼）与非抽牌途径加入手牌的弱点均汇入本步：`when` 拍挂载 `Peril` / `Surge` / `hidden:skip_public_reveal`；`resolve` 先将牌移入 `step.investigator.transit`（自动触发 `TRANSIT_REVELATION` 翻面与显现），若牌仍停留在 `step.investigator.transit` 则严格按牌型固有默认归宿收束（`enemy` → 生成、`treachery` → 弃置、其余玩家牌 → `seq.enter_hand`）；`after` 拍卸 `Peril` 并触发 `Surge` 再抽。

```json
{
  "ability_id": "framework:resolve_drawn",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.draw",
    "step": "resolve_drawn",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": {
          "step": "subject"
        },
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "transit"
            ],
            "host": {
              "step": "investigator"
            }
          }
        }
      }
    },
    {
      "if": {
        "pred": {
          "includes": [
            {
              "each_in": {
                "entity": "region",
                "zones": [
                  "transit"
                ],
                "host": {
                  "step": "investigator"
                }
              }
            },
            {
              "step": "subject"
            }
          ]
        },
        "then": {
          "if": {
            "pred": {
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
            "then": {
              "flow": {
                "flow_id": "seq.encounter.spawn",
                "env": {
                  "enemy": {
                    "step": "subject"
                  },
                  "investigator": {
                    "step": "investigator"
                  }
                }
              }
            },
            "else": {
              "if": {
                "pred": {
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
                      "lit": "treachery"
                    }
                  ]
                },
                "then": {
                  "if": {
                    "pred": {
                      "cmp": {
                        "left": {
                          "count": {
                            "set": {
                              "each_in": {
                                "entity": "investigator",
                                "owns": {
                                  "step": "subject"
                                }
                              }
                            }
                          }
                        },
                        "op": "ge",
                        "right": {
                          "lit": 1
                        }
                      }
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.effect.discard_card",
                        "env": {
                          "card": {
                            "step": "subject"
                          },
                          "destination": {
                            "each_in": {
                              "entity": "region",
                              "zones": [
                                "investigator_discard"
                              ],
                              "host": {
                                "each_in": {
                                  "entity": "investigator",
                                  "owns": {
                                    "step": "subject"
                                  }
                                }
                              }
                            }
                          }
                        }
                      }
                    },
                    "else": {
                      "flow": {
                        "flow_id": "seq.effect.discard_card",
                        "env": {
                          "card": {
                            "step": "subject"
                          },
                          "destination": "encounter_discard"
                        }
                      }
                    }
                  }
                },
                "else": {
                  "flow": {
                    "flow_id": "seq.enter_hand",
                    "env": {
                      "card": {
                        "step": "subject"
                      },
                      "investigator": {
                        "step": "investigator"
                      }
                    }
                  }
                }
              }
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

### TRANSIT_REVELATION · 过渡区揭示与显现 · `forced`

**EN**

> Revelation abilities … trigger when the card on which they are printed is drawn. When a weakness card enters an investigator’s hand by any means, that investigator must immediately resolve any revelation ability on that card as if it were just drawn.

当牌移入调查员席位过渡区（`on move_card after` 且 `step.destination == transit`）时，从 `step.destination.host` 读出所属调查员 `drawer`：未挂 `skip_public_reveal` 且牌属 `enemy` / `treachery` 或带印刷显现时公开翻面；对 `has_revelation == true || hidden == true` 统一调用 `seq.initiation(card: subject, ability_kind: revelation, investigator: drawer)`。`01565` 挂在 `on seq.initiation when` 取消显现本身；若被取消，牌留在 `drawer.transit`，由 `RESOLVE_DRAWN` 按 `treachery` 弃置。

```json
{
  "ability_id": "framework:transit_revelation",
  "ability_kind": "forced",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "destination"
      },
      "transit"
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "drawer",
        "val": {
          "proj": {
            "of": {
              "step": "destination"
            },
            "field": "host"
          }
        }
      }
    },
    {
      "if": {
        "pred": {
          "all": [
            {
              "not": {
                "eq": [
                  {
                    "proj": {
                      "of": {
                        "step": "subject"
                      },
                      "field": "skip_public_reveal"
                    }
                  },
                  {
                    "lit": true
                  }
                ]
              }
            },
            {
              "any": [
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
                      "proj": {
                        "of": {
                          "step": "subject"
                        },
                        "field": "card_type"
                      }
                    },
                    {
                      "lit": "treachery"
                    }
                  ]
                },
                {
                  "eq": [
                    {
                      "proj": {
                        "of": {
                          "step": "subject"
                        },
                        "field": "has_revelation"
                      }
                    },
                    {
                      "lit": true
                    }
                  ]
                }
              ]
            }
          ]
        },
        "then": {
          "set_face": {
            "card": {
              "step": "subject"
            },
            "face": "faceup"
          }
        },
        "else": {
          "pass": null
        }
      }
    },
    {
      "if": {
        "pred": {
          "any": [
            {
              "eq": [
                {
                  "proj": {
                    "of": {
                      "step": "subject"
                    },
                    "field": "has_revelation"
                  }
                },
                {
                  "lit": true
                }
              ]
            },
            {
              "eq": [
                {
                  "proj": {
                    "of": {
                      "step": "subject"
                    },
                    "field": "hidden"
                  }
                },
                {
                  "lit": true
                }
              ]
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.initiation",
            "env": {
              "card": {
                "step": "subject"
              },
              "ability_kind": "revelation",
              "investigator": {
                "memory": {
                  "key": "drawer"
                }
              }
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

### MULLIGAN · 调度 · `forced`

**EN**

> After a player draws a starting hand during setup, that player has a single opportunity to declare a mulligan on any number of the drawn cards they do not wish to keep in their starting hand. These cards are set aside, and an equivalent number of cards are drawn and added to the player's starting hand. The set-aside cards are then shuffled back into the player's deck.
>
> As when drawing a starting hand, if a weakness is drawn while taking a mulligan, set it aside, and draw another card in its place. It will be shuffled back into the player's deck along with any other cards set aside during this process.

通用调度序列。参数 `investigator` / `amount`。本序列内抽牌直接写 `seq.draw(amount: 1, investigator: step.investigator)`；`DRAW_CARD` 在 `step.causing_flow == "seq.mulligan"` 时自动把抽出的弱点移入 `step.investigator.opening_weakness`。每次先调用 `seq.draw`，再检查手牌张数是否达到要求或双空。调度可选，允许空选。非空选时把选出的牌移到 `step.investigator.mulligan_aside`，再补抽到起手张数。结束时把 `opening_weakness` 与 `mulligan_aside` 一次洗回该调查员牌库。

```json
{
  "ability_id": "framework:mulligan",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.mulligan",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "repeat": {
            "until": {
              "any": [
                {
                  "eq": [
                    {
                      "count": {
                        "set": {
                          "each_in": {
                            "entity": "card",
                            "in": {
                              "each_in": {
                                "entity": "region",
                                "zones": [
                                  "hand"
                                ],
                                "host": {
                                  "step": "investigator"
                                }
                              }
                            }
                          }
                        }
                      }
                    },
                    {
                      "step": "amount"
                    }
                  ]
                },
                {
                  "all": [
                    {
                      "eq": [
                        {
                          "count": {
                            "set": {
                              "each_in": {
                                "entity": "card",
                                "in": {
                                  "each_in": {
                                    "entity": "region",
                                    "zones": [
                                      "investigator_deck"
                                    ],
                                    "host": {
                                      "step": "investigator"
                                    }
                                  }
                                }
                              }
                            }
                          }
                        },
                        {
                          "lit": 0
                        }
                      ]
                    },
                    {
                      "eq": [
                        {
                          "count": {
                            "set": {
                              "each_in": {
                                "entity": "card",
                                "in": {
                                  "each_in": {
                                    "entity": "region",
                                    "zones": [
                                      "investigator_discard"
                                    ],
                                    "host": {
                                      "step": "investigator"
                                    }
                                  }
                                }
                              }
                            }
                          }
                        },
                        {
                          "lit": 0
                        }
                      ]
                    }
                  ]
                }
              ]
            },
            "body": [
              {
                "flow": {
                  "flow_id": "seq.draw",
                  "env": {
                    "amount": 1,
                    "investigator": {
                      "step": "investigator"
                    }
                  }
                }
              }
            ]
          }
        },
        "then": {
          "then": {
            "before": {
              "group": [
                {
                  "select": {
                    "bind_key": "mulligan_cards",
                    "quantity": {
                      "min": {
                        "lit": 0
                      }
                    },
                    "optional": true,
                    "from": {
                      "each_in": {
                        "entity": "card",
                        "in": {
                          "each_in": {
                            "entity": "region",
                            "zones": [
                              "hand"
                            ],
                            "host": {
                              "step": "investigator"
                            }
                          }
                        }
                      }
                    }
                  }
                },
                {
                  "if": {
                    "pred": {
                      "eq": [
                        {
                          "count": {
                            "set": {
                              "memory": {
                                "key": "mulligan_cards"
                              }
                            }
                          }
                        },
                        {
                          "lit": 0
                        }
                      ]
                    },
                    "then": {
                      "empty": null
                    },
                    "else": {
                      "then": {
                        "before": {
                          "move_card": {
                            "card": {
                              "memory": {
                                "key": "mulligan_cards"
                              }
                            },
                            "to": {
                              "each_in": {
                                "entity": "region",
                                "zones": [
                                  "mulligan_aside"
                                ],
                                "host": {
                                  "step": "investigator"
                                }
                              }
                            }
                          }
                        },
                        "then": {
                          "repeat": {
                            "until": {
                              "any": [
                                {
                                  "eq": [
                                    {
                                      "count": {
                                        "set": {
                                          "each_in": {
                                            "entity": "card",
                                            "in": {
                                              "each_in": {
                                                "entity": "region",
                                                "zones": [
                                                  "hand"
                                                ],
                                                "host": {
                                                  "step": "investigator"
                                                }
                                              }
                                            }
                                          }
                                        }
                                      }
                                    },
                                    {
                                      "step": "amount"
                                    }
                                  ]
                                },
                                {
                                  "all": [
                                    {
                                      "eq": [
                                        {
                                          "count": {
                                            "set": {
                                              "each_in": {
                                                "entity": "card",
                                                "in": {
                                                  "each_in": {
                                                    "entity": "region",
                                                    "zones": [
                                                      "investigator_deck"
                                                    ],
                                                    "host": {
                                                      "step": "investigator"
                                                    }
                                                  }
                                                }
                                              }
                                            }
                                          }
                                        },
                                        {
                                          "lit": 0
                                        }
                                      ]
                                    },
                                    {
                                      "eq": [
                                        {
                                          "count": {
                                            "set": {
                                              "each_in": {
                                                "entity": "card",
                                                "in": {
                                                  "each_in": {
                                                    "entity": "region",
                                                    "zones": [
                                                      "investigator_discard"
                                                    ],
                                                    "host": {
                                                      "step": "investigator"
                                                    }
                                                  }
                                                }
                                              }
                                            }
                                          }
                                        },
                                        {
                                          "lit": 0
                                        }
                                      ]
                                    }
                                  ]
                                }
                              ]
                            },
                            "body": [
                              {
                                "flow": {
                                  "flow_id": "seq.draw",
                                  "env": {
                                    "amount": 1,
                                    "investigator": {
                                      "step": "investigator"
                                    }
                                  }
                                }
                              }
                            ]
                          }
                        }
                      }
                    }
                  }
                }
              ]
            },
            "then": {
              "group": [
                {
                  "query": {
                    "bind_key": "set_aside_together",
                    "val": {
                      "set_union": [
                        {
                          "each_in": {
                            "entity": "card",
                            "in": {
                              "each_in": {
                                "entity": "region",
                                "zones": [
                                  "opening_weakness"
                                ],
                                "host": {
                                  "step": "investigator"
                                }
                              }
                            }
                          }
                        },
                        {
                          "each_in": {
                            "entity": "card",
                            "in": {
                              "each_in": {
                                "entity": "region",
                                "zones": [
                                  "mulligan_aside"
                                ],
                                "host": {
                                  "step": "investigator"
                                }
                              }
                            }
                          }
                        }
                      ]
                    }
                  }
                },
                {
                  "if": {
                    "pred": {
                      "eq": [
                        {
                          "count": {
                            "set": {
                              "memory": {
                                "key": "set_aside_together"
                              }
                            }
                          }
                        },
                        {
                          "lit": 0
                        }
                      ]
                    },
                    "then": {
                      "empty": null
                    },
                    "else": {
                      "flow": {
                        "flow_id": "seq.effect.shuffle",
                        "env": {
                          "region": {
                            "each_in": {
                              "entity": "region",
                              "zones": [
                                "investigator_deck"
                              ],
                              "host": {
                                "step": "investigator"
                              }
                            }
                          },
                          "from": {
                            "memory": {
                              "key": "set_aside_together"
                            }
                          }
                        }
                      }
                    }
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

### ENTER_HAND · 纯粹入手 · `forced`

**EN**

> When a weakness card enters an investigator’s hand by any means, that investigator must immediately resolve any revelation ability on that card as if it were just drawn.

纯粹的「加入手牌」手续（`on seq.enter_hand resolve`）：非抽牌途径（`step.causing_flow != "seq.draw"`）且牌为弱点（`subject.is_weakness == true`）时转发 `seq.draw(step: resolve_drawn)` 走统一过渡区显现与牌型收束；其余全部直接 `move_card(card: subject, to: step.investigator.hand)`。

```json
{
  "ability_id": "framework:enter_hand",
  "ability_kind": "forced",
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
      "if": {
        "pred": {
          "all": [
            {
              "not": {
                "eq": [
                  {
                    "step": "causing_flow"
                  },
                  {
                    "lit": "seq.draw"
                  }
                ]
              }
            },
            {
              "eq": [
                {
                  "proj": {
                    "of": {
                      "step": "subject"
                    },
                    "field": "is_weakness"
                  }
                },
                {
                  "lit": true
                }
              ]
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.draw",
            "env": {
              "step": "resolve_drawn",
              "card": {
                "step": "subject"
              },
              "investigator": {
                "step": "investigator"
              }
            }
          }
        },
        "else": {
          "move_card": {
            "card": {
              "step": "subject"
            },
            "to": {
              "each_in": {
                "entity": "region",
                "zones": [
                  "hand"
                ],
                "host": {
                  "step": "investigator"
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### EFFECT_REVELATION · 直接结算显现 · `forced`

直接结算显现入口。结算 `step.investigator` 手里带印刷显现的牌。参数只有一名具体调查员。不订 `seq.enter_hand`。对该调查员手里带印刷显现的牌，各调用一次 `seq.initiation(card: revelation_card, ability_kind: revelation, investigator: step.investigator)`。开局时本入口由 `SETUP_LIFT` 在卸下之后调用。gate 与入结算区由发起手续写。本手续正文不写 gate 分支。

```json
{
  "ability_id": "framework:effect_revelation",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.revelation",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "hand_revelations",
        "val": {
          "filter_where": {
            "over": {
              "each_in": {
                "entity": "card",
                "in": {
                  "each_in": {
                    "entity": "region",
                    "zones": [
                      "hand"
                    ],
                    "host": {
                      "step": "investigator"
                    }
                  }
                }
              }
            },
            "bind": "it",
            "pred": {
              "eq": [
                {
                  "proj": {
                    "of": {
                      "var": "it"
                    },
                    "field": "has_revelation"
                  }
                },
                {
                  "lit": true
                }
              ]
            }
          }
        }
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "count": {
                "set": {
                  "memory": {
                    "key": "hand_revelations"
                  }
                }
              }
            },
            {
              "lit": 0
            }
          ]
        },
        "then": {
          "empty": null
        },
        "else": {
          "repeat": {
            "over": {
              "memory": {
                "key": "hand_revelations"
              }
            },
            "bind_key": "revelation_card",
            "body": [
              {
                "flow": {
                  "flow_id": "seq.initiation",
                  "env": {
                    "card": {
                      "memory": {
                        "key": "revelation_card"
                      }
                    },
                    "ability_kind": "revelation",
                    "investigator": {
                      "step": "investigator"
                    }
                  }
                }
              }
            ]
          }
        }
      }
    }
  ]
}
```

---



### INITIATION · 发起 · `forced`

`seq.initiation` 自己的 RESOLVE 体。这次要发起的能力：调用给出 `card` + `ability_kind` 时取该牌上该种类能力；否则取这次发起正在处理的那条能力。`forbid_revelation` 挂在显现发起上。`forbid_reaction` 挂在反应发起上。

先读这次发起上已挂的 gate。`gate_mounted == true` 则不发起，也不计 `limit`。通过后再读 `step.limit_remaining`：为 `0` 则不发起；否则发起并 `consume_limit`。剩余大于 `0` 时减 1；为 `-1` 时剩余仍为 `-1`。发起成功后，若这次是显现，且牌在 `hand` 或 `transit`，先移入结算区 `limbo`。然后才 `seq.perform`，并带上这次的 `action_type` 与 `investigator`。结算后若仍在 `limbo`，由 `LIMBO_FOLLOW` 做后续。发起和显现结算都是这次显现的计入点；这次已在发起时扣过，同一次不再扣第二遍。

```json
{
  "ability_id": "framework:initiation",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.initiation",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "eq": [
            {
              "gate_mounted": null
            },
            {
              "lit": true
            }
          ]
        },
        "then": {
          "empty": null
        },
        "else": {
          "if": {
            "pred": {
              "eq": [
                {
                  "step": "limit_remaining"
                },
                {
                  "lit": 0
                }
              ]
            },
            "then": {
              "empty": null
            },
            "else": {
              "then": {
                "before": {
                  "consume_limit": null
                },
                "then": {
                  "then": {
                    "before": {
                      "if": {
                        "pred": {
                          "eq": [
                            {
                              "step": "ability_kind"
                            },
                            {
                              "lit": "revelation"
                            }
                          ]
                        },
                        "then": {
                          "if": {
                            "pred": {
                              "any": [
                                {
                                  "includes": [
                                    {
                                      "lit": "hand"
                                    },
                                    {
                                      "step": "card"
                                    }
                                  ]
                                },
                                {
                                  "includes": [
                                    "transit",
                                    {
                                      "step": "card"
                                    }
                                  ]
                                }
                              ]
                            },
                            "then": {
                              "move_card": {
                                "card": {
                                  "step": "card"
                                },
                                "to": "limbo"
                              }
                            },
                            "else": {
                              "pass": null
                            }
                          }
                        },
                        "else": {
                          "pass": null
                        }
                      }
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.perform",
                        "env": {
                          "card": {
                            "step": "card"
                          },
                          "ability_kind": {
                            "step": "ability_kind"
                          },
                          "action_type": {
                            "step": "action_type"
                          },
                          "investigator": {
                            "step": "investigator"
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### PERFORM · 发起内结算体 · `forced`

`seq.perform` 自己的 RESOLVE 体。这次能力已经发起。调用给出 `card` + `ability_kind` 时取该牌上该种类能力；否则取这次发起正在结算的那条能力。先 `pay_costs`。付费之后、效果之前结算借机攻击。然后 `resolve_effects` 结算这次被发起能力的 effects。基本行动不订 `seq.perform`。发起和显现结算都是这次显现的计入点。同一次已在发起时扣过，本手续不再扣。发起已被 gate 拦住时不会进入本手续，因此不计。

```json
{
  "ability_id": "framework:perform",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "pay_costs": null
        },
        "then": {
          "then": {
            "before": {
              "if": {
                "pred": {
                  "all": [
                    {
                      "not": {
                        "eq": [
                          {
                            "step": "action_type"
                          },
                          {
                            "lit": "none"
                          }
                        ]
                      }
                    },
                    {
                      "not": {
                        "any": [
                          {
                            "eq": [
                              {
                                "step": "action_type"
                              },
                              {
                                "lit": "fight"
                              }
                            ]
                          },
                          {
                            "eq": [
                              {
                                "step": "action_type"
                              },
                              {
                                "lit": "evade"
                              }
                            ]
                          },
                          {
                            "eq": [
                              {
                                "step": "action_type"
                              },
                              {
                                "lit": "parley"
                              }
                            ]
                          },
                          {
                            "eq": [
                              {
                                "step": "action_type"
                              },
                              {
                                "lit": "resign"
                              }
                            ]
                          }
                        ]
                      }
                    }
                  ]
                },
                "then": {
                  "repeat": {
                    "over": {
                      "each_in": {
                        "entity": "enemy",
                        "exhausted": false,
                        "engaged_with": {
                          "step": "investigator"
                        }
                      }
                    },
                    "bind_key": "aoo_enemy",
                    "body": [
                      {
                        "flow": {
                          "flow_id": "seq.enemy.attack",
                          "env": {
                            "attack_kind": "opportunity",
                            "enemy": {
                              "memory": {
                                "key": "aoo_enemy"
                              }
                            },
                            "investigator": {
                              "step": "investigator"
                            },
                            "exhaust_after": false
                          }
                        }
                      }
                    ]
                  }
                },
                "else": {
                  "pass": null
                }
              }
            },
            "then": {
              "resolve_effects": null
            }
          }
        }
      }
    }
  ]
}
```


### LIMBO_FOLLOW · 结算区后续处理 · `forced`

任何结算结束后，若牌仍停在结算区 `limbo`，由框架做后续。本手续订 `(seq.perform, after)`。没有结算的牌不进结算区，也不走本手续。

后续正文按类型收束：敌人调用 `seq.encounter.spawn` 生成；诡计或已结算事件（`treachery` / `event`，含打出的事件与已结算显现的 Dilemma 事件）按 `exists(subject.owner)` 弃入 `subject.owner.discard` 或 `encounter_discard`；其余仍停在 `limbo` 的牌直接移入 `step.investigator.hand`（不再反调 `seq.enter_hand`）。隐秘牌显现正文已自行移入手牌，已移除 `skip_default_g4` 改道。

```json
{
  "ability_id": "framework:limbo_follow",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "includes": [
      {
        "lit": "limbo"
      },
      {
        "step": "subject"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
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
        "then": {
          "flow": {
            "flow_id": "seq.encounter.spawn",
            "env": {
              "enemy": {
                "step": "subject"
              },
              "investigator": {
                "step": "investigator"
              }
            }
          }
        },
        "else": {
          "if": {
            "pred": {
              "any": [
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
                      "lit": "treachery"
                    }
                  ]
                },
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
                      "lit": "event"
                    }
                  ]
                }
              ]
            },
            "then": {
              "if": {
                "pred": {
                  "cmp": {
                    "left": {
                      "count": {
                        "set": {
                          "each_in": {
                            "entity": "investigator",
                            "owns": {
                              "step": "subject"
                            }
                          }
                        }
                      }
                    },
                    "op": "ge",
                    "right": {
                      "lit": 1
                    }
                  }
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.effect.discard_card",
                    "env": {
                      "card": {
                        "step": "subject"
                      },
                      "destination": {
                        "each_in": {
                          "entity": "region",
                          "zones": [
                            "investigator_discard"
                          ],
                          "host": {
                            "each_in": {
                              "entity": "investigator",
                              "owns": {
                                "step": "subject"
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                },
                "else": {
                  "flow": {
                    "flow_id": "seq.effect.discard_card",
                    "env": {
                      "card": {
                        "step": "subject"
                      },
                      "destination": "encounter_discard"
                    }
                  }
                }
              }
            },
            "else": {
              "move_card": {
                "card": {
                  "step": "subject"
                },
                "to": {
                  "each_in": {
                    "entity": "region",
                    "zones": [
                      "hand"
                    ],
                    "host": {
                      "step": "investigator"
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### REACTION_TRIGGER · 响应窗逐条触发反应 · `forced`

响应窗自己的 resolve 体。现行已译反应订各自时点的 `when` / `after` / `would`。该钩只把这条反应放进该时点响应窗的 `collected_reactions`。反应牌自己不触发。本手续订 `response_window`。反应能力不订 `seq.initiation` 的卡面钩。响应窗对每条收集到的反应调用 `seq.initiation`。

本窗不是卡面能力，帧上没有 `source`。循环名 `reaction_card` 是 `collected_reactions` 里当前这项所在的牌。

对收集到的每条反应逐条调用 `seq.initiation(card: reaction_card, ability_kind: reaction)`。gate 与 `limit` 由发起手续读取。本手续正文不写 gate 分支。

```json
{
  "ability_id": "framework:reaction_trigger",
  "ability_kind": "forced",
  "hook": {
    "window": "response",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "collected",
        "val": {
          "collected_reactions": null
        }
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "count": {
                "set": {
                  "memory": {
                    "key": "collected"
                  }
                }
              }
            },
            {
              "lit": 0
            }
          ]
        },
        "then": {
          "empty": null
        },
        "else": {
          "repeat": {
            "over": {
              "memory": {
                "key": "collected"
              }
            },
            "bind_key": "reaction_card",
            "body": [
              {
                "flow": {
                  "flow_id": "seq.initiation",
                  "env": {
                    "card": {
                      "memory": {
                        "key": "reaction_card"
                      }
                    },
                    "ability_kind": "reaction"
                  }
                }
              }
            ]
          }
        }
      }
    }
  ]
}
```

## 生成与接战

### SPAWN · 生成 · `forced`

**EN**

> If the encountered enemy has no spawn instruction, the enemy spawns engaged with the investigator encountering the card and is placed in that investigator’s threat area. If an enemy has no legal location to spawn at, it does not spawn, and is discarded instead. If an enemy’s spawn instruction has multiple valid locations, the investigator spawning that enemy decides among those locations.

```json
{
  "ability_id": "framework:spawn",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "not": {
            "eq": [
              {
                "step": "spawn_at"
              },
              {
                "lit": "none"
              }
            ]
          }
        },
        "then": {
          "seq": [
            {
              "query": {
                "bind_key": "spawn_legal",
                "val": {
                  "each_in": {
                    "entity": "location",
                    "card_code": {
                      "step": "spawn_at"
                    },
                    "revealed": true
                  }
                }
              }
            },
            {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "count": {
                        "set": {
                          "memory": {
                            "key": "spawn_legal"
                          }
                        }
                      }
                    },
                    {
                      "lit": 0
                    }
                  ]
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.effect.discard_card",
                    "env": {
                      "card": {
                        "step": "subject"
                      },
                      "destination": "encounter_discard"
                    }
                  }
                },
                "else": {
                  "seq": [
                    {
                      "select": {
                        "bind_key": "spawn_location",
                        "from": {
                          "each_in": {
                            "entity": "location",
                            "in": {
                              "memory": {
                                "key": "spawn_legal"
                              }
                            }
                          }
                        }
                      }
                    },
                    {
                      "move_card": {
                        "card": {
                          "step": "subject"
                        },
                        "to": {
                          "memory": {
                            "key": "spawn_location"
                          }
                        }
                      }
                    }
                  ]
                }
              }
            }
          ]
        },
        "else": {
          "if": {
            "pred": {
              "eq": [
                {
                  "proj": {
                    "of": {
                      "step": "subject"
                    },
                    "field": "spawn_override"
                  }
                },
                {
                  "lit": true
                }
              ]
            },
            "then": {
              "seq": [
                {
                  "query": {
                    "bind_key": "spawn_legal",
                    "val": {
                      "proj": {
                        "of": {
                          "step": "subject"
                        },
                        "field": "spawn_legal"
                      }
                    }
                  }
                },
                {
                  "if": {
                    "pred": {
                      "eq": [
                        {
                          "count": {
                            "set": {
                              "memory": {
                                "key": "spawn_legal"
                              }
                            }
                          }
                        },
                        {
                          "lit": 0
                        }
                      ]
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.effect.discard_card",
                        "env": {
                          "card": {
                            "step": "subject"
                          },
                          "destination": "encounter_discard"
                        }
                      }
                    },
                    "else": {
                      "seq": [
                        {
                          "select": {
                            "bind_key": "spawn_location",
                            "from": {
                              "each_in": {
                                "entity": "location",
                                "in": {
                                  "memory": {
                                    "key": "spawn_legal"
                                  }
                                }
                              }
                            }
                          }
                        },
                        {
                          "move_card": {
                            "card": {
                              "step": "subject"
                            },
                            "to": {
                              "memory": {
                                "key": "spawn_location"
                              }
                            }
                          }
                        }
                      ]
                    }
                  }
                }
              ]
            },
            "else": {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "proj": {
                        "of": {
                          "step": "subject"
                        },
                        "field": "spawn_divert"
                      }
                    },
                    {
                      "lit": "spawn_engaged_with_prey"
                    }
                  ]
                },
                "then": {
                  "seq": [
                    {
                      "query": {
                        "bind_key": "spawn_prey_set",
                        "val": {
                          "proj": {
                            "of": {
                              "step": "subject"
                            },
                            "field": "spawn_prey"
                          }
                        }
                      }
                    },
                    {
                      "if": {
                        "pred": {
                          "eq": [
                            {
                              "count": {
                                "set": {
                                  "memory": {
                                    "key": "spawn_prey_set"
                                  }
                                }
                              }
                            },
                            {
                              "lit": 0
                            }
                          ]
                        },
                        "then": {
                          "flow": {
                            "flow_id": "seq.effect.discard_card",
                            "env": {
                              "card": {
                                "step": "subject"
                              },
                              "destination": "encounter_discard"
                            }
                          }
                        },
                        "else": {
                          "seq": [
                            {
                              "select": {
                                "bind_key": "spawn_prey_pick",
                                "from": {
                                  "each_in": {
                                    "entity": "investigator",
                                    "in": {
                                      "memory": {
                                        "key": "spawn_prey_set"
                                      }
                                    }
                                  }
                                }
                              }
                            },
                            {
                              "move_card": {
                                "card": {
                                  "step": "subject"
                                },
                                "to": {
                                  "each_in": {
                                    "entity": "region",
                                    "zones": [
                                      "threat_area"
                                    ],
                                    "host": {
                                      "memory": {
                                        "key": "spawn_prey_pick"
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          ]
                        }
                      }
                    }
                  ]
                },
                "else": {
                  "if": {
                    "pred": {
                      "eq": [
                        {
                          "proj": {
                            "of": {
                              "step": "subject"
                            },
                            "field": "spawn_divert"
                          }
                        },
                        {
                          "lit": "spawn_at"
                        }
                      ]
                    },
                    "then": {
                      "seq": [
                        {
                          "query": {
                            "bind_key": "spawn_legal",
                            "val": {
                              "proj": {
                                "of": {
                                  "step": "subject"
                                },
                                "field": "spawn_legal"
                              }
                            }
                          }
                        },
                        {
                          "if": {
                            "pred": {
                              "eq": [
                                {
                                  "count": {
                                    "set": {
                                      "memory": {
                                        "key": "spawn_legal"
                                      }
                                    }
                                  }
                                },
                                {
                                  "lit": 0
                                }
                              ]
                            },
                            "then": {
                              "flow": {
                                "flow_id": "seq.effect.discard_card",
                                "env": {
                                  "card": {
                                    "step": "subject"
                                  },
                                  "destination": "encounter_discard"
                                }
                              }
                            },
                            "else": {
                              "seq": [
                                {
                                  "select": {
                                    "bind_key": "spawn_location",
                                    "from": {
                                      "each_in": {
                                        "entity": "location",
                                        "in": {
                                          "memory": {
                                            "key": "spawn_legal"
                                          }
                                        }
                                      }
                                    }
                                  }
                                },
                                {
                                  "move_card": {
                                    "card": {
                                      "step": "subject"
                                    },
                                    "to": {
                                      "memory": {
                                        "key": "spawn_location"
                                      }
                                    }
                                  }
                                }
                              ]
                            }
                          }
                        }
                      ]
                    },
                    "else": {
                      "if": {
                        "pred": {
                          "eq": [
                            {
                              "proj": {
                                "of": {
                                  "step": "subject"
                                },
                                "field": "spawn_unengaged"
                              }
                            },
                            {
                              "lit": true
                            }
                          ]
                        },
                        "then": {
                          "move_card": {
                            "card": {
                              "step": "subject"
                            },
                            "to": {
                              "each_in": {
                                "entity": "location",
                                "at": {
                                  "ref": "controller"
                                }
                              }
                            }
                          }
                        },
                        "else": {
                          "move_card": {
                            "card": {
                              "step": "subject"
                            },
                            "to": {
                              "each_in": {
                                "entity": "region",
                                "zones": [
                                  "threat_area"
                                ],
                                "host": {
                                  "ref": "controller"
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

生成指示是指令，自己不开时点。本手续读取已挂上的改道。读取顺序：先 `step.spawn_at`，再 `proj(subject, spawn_override)`，再 `proj(subject, spawn_divert) == spawn_engaged_with_prey`，再 `proj(subject, spawn_divert) == spawn_at`，再 `proj(subject, spawn_unengaged)`，否则默认进抽取调查员的威胁区并写 Engagement，不开 `seq.engage`。合法地点读 `proj(subject, spawn_legal)`。猎物读 `proj(subject, spawn_prey)`。候选只取改道给出的合法地点。无合法地点则不生成并弃置。多个合法地点由生成该敌人的调查员选。卡面写明这次生成到某地时，这次生成覆盖印刷指示。先写合法地点候选，再走既有确认：零候选弃置；恰一自动确认；多地点才由生成该敌人的调查员 Ask。进场后若成洞，由自动接战补。

### ENGAGE_AUTO · 自动接战 · `forced`

**EN**

> Any time a ready, unengaged enemy is at the same location as an investigator, it engages that investigator. Enemies with the aloof and massive keywords are an exception.

自动接战读取已挂上的指定目标 only 指令：只给指定目标造自动接战的洞。其他调查员仍可用接战行动或卡面效果接战。该指令自己不开时点。普通猎物只在同地平手时读取。

```json
{
  "ability_id": "framework:auto_engage",
  "ability_kind": "forced",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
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
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "eq": [
            {
              "proj": {
                "of": {
                  "step": "subject"
                },
                "field": "prey_only_mounted"
              }
            },
            {
              "lit": true
            }
          ]
        },
        "then": {
          "if": {
            "pred": {
              "eq": [
                {
                  "ref": "controller"
                },
                {
                  "prey_designated_target": {
                    "of": {
                      "step": "subject"
                    }
                  }
                }
              ]
            },
            "then": {
              "flow": {
                "flow_id": "seq.engage",
                "env": {
                  "mode": "auto",
                  "placement": "enter_threat",
                  "enemy": {
                    "step": "subject"
                  }
                }
              }
            },
            "else": {
              "pass": null
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.engage",
            "env": {
              "mode": "auto",
              "placement": "enter_threat",
              "enemy": {
                "step": "subject"
              }
            }
          }
        }
      }
    }
  ]
}
```

洞条件由接战核读取：在场、未横置、未禁自动接战、无 Engagement、与未淘汰调查员同地。多调查员同地需选择时 Ask，不另铸选择手续。重整后同样成洞，订 `seq.effect.ready` 的 after。默认生成已写 Engagement，不会再成洞。指定目标 only 挂上后，自动接战只对指定目标成洞。

### ENGAGE_CORE · 接战核 · `forced`

**EN**

> To engage an enemy … The investigator and the enemy are now engaged. … simultaneously disengages from the previous investigator and engages the investigator.

```json
{
  "ability_id": "framework:engage_core",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.engage",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "register": {
            "stat": "engagement",
            "enemy": {
              "step": "enemy"
            },
            "investigator": {
              "step": "investigator"
            },
            "lifetime": "while_engaged"
          }
        },
        "right": {
          "if": {
            "pred": {
              "eq": [
                {
                  "step": "placement"
                },
                {
                  "lit": "enter_threat"
                }
              ]
            },
            "then": {
              "move_card": {
                "card": {
                  "step": "enemy"
                },
                "to": {
                  "each_in": {
                    "entity": "region",
                    "zones": [
                      "threat_area"
                    ],
                    "host": {
                      "step": "investigator"
                    }
                  }
                }
              }
            },
            "else": {
              "pass": null
            }
          }
        }
      }
    }
  ]
}
```

`mode=auto`：跳过已横置、已交战，以及禁自动接战的敌人。`mode=effect`：可接战横置或与他人交战的敌人。

### ENGAGE_ACT · 接战行动 · `action`

**EN**

> “Engage” is an action. To engage an enemy at the same location, an investigator places the chosen enemy in their threat area. An engage action provokes attacks of opportunity. An investigator cannot use the engage action to engage an enemy they are already engaged with, or an enemy with the massive keyword.

```json
{
  "ability_id": "action:engage",
  "ability_kind": "action",
  "action_type": "engage",
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "filter_where": {
            "over": {
              "each_in": {
                "entity": "enemy",
                "at": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "ref": "controller"
                    }
                  }
                }
              }
            },
            "bind": "it",
            "pred": {
              "not": {
                "includes": [
                  {
                    "proj": {
                      "of": {
                        "var": "it"
                      },
                      "field": "keywords"
                    }
                  },
                  {
                    "lit": "massive"
                  }
                ]
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.engage",
        "env": {
          "mode": "effect",
          "placement": "enter_threat",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          },
          "investigator": "controller"
        }
      }
    }
  ]
}
```

通道 1 行动与借机攻击在发起序，不进 `costs`。已与自己交战的敌人不进候选。候选与问询分开：先写同地点、排除庞大的敌人集，再走既有确认。

---

## 基本行动

通道 1 行动不进 `costs`。基本行动单元只写 effects，由 `framework:perform` 的 `resolve_effects` 结算，不订 `seq.perform`。借机攻击在付费后、效果前，写在 `framework:perform`。

### ACTION_DRAW · 抽取行动 · `action`

**EN**

> “Draw” is an action. When an investigator takes this action, that investigator draws one card from their deck. Taking a draw action provokes attacks of opportunity.

```json
{
  "ability_id": "action:draw",
  "ability_kind": "action",
  "action_type": "draw",
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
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
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### ACTION_RESOURCE · 资源行动 · `action`

**EN**

> When an investigator takes this action, that investigator gains one resource.

```json
{
  "ability_id": "action:gain_resource",
  "ability_kind": "action",
  "action_type": "gain_resource",
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### ACTION_MOVE · 移动行动 · `action`

**EN**

> When an investigator takes this action, move that investigator to any other location that is marked as a connecting location. Taking a move action provokes an attack of opportunity.

```json
{
  "ability_id": "action:move",
  "ability_kind": "action",
  "action_type": "move",
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_location",
        "from": {
          "each_in": {
            "entity": "location",
            "shortest_distance_eq": {
              "to": {
                "each_in": {
                  "entity": "location",
                  "at": {
                    "ref": "controller"
                  }
                }
              },
              "equals": {
                "lit": 1
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.move",
        "env": {
          "move_kind": "move",
          "subject_kind": "investigator",
          "subject": "controller",
          "destination": {
            "memory": {
              "key": "picked_location"
            }
          }
        }
      }
    }
  ]
}
```

进入未揭示地点：移动 after 后揭示并放线索，见 `REVEAL_LOC`。

### ACTION_INVESTIGATE · 调查行动 · `action`

**EN**

> Each time an investigator takes this action, they make an intellect test against the shroud value of that location. If the test is successful, they discover one clue at the location (during step 7 of the skill test).

```json
{
  "ability_id": "action:investigate",
  "ability_kind": "action",
  "action_type": "investigate",
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "difficulty_bind": "shroud",
          "test_kind": "investigation",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discover_clue",
                      "env": {
                        "amount": 1,
                        "investigator": "controller",
                        "location": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "ref": "controller"
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

当前地点仅一处，不另 Ask。地点无线索时成功发现量为 0，不结算。

### ACTION_EVADE · 躲避行动 · `action`

**EN**

> To evade an enemy engaged with an investigator, that investigator makes an agility test against the enemy’s evade value. If the test is successful, that investigator evades the enemy (during Step 7).

```json
{
  "ability_id": "action:evade",
  "ability_kind": "action",
  "action_type": "evade",
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "engaged_with": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "difficulty_bind": "enemy_evade",
          "test_kind": "evasion_attempt",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.evade",
                      "env": {
                        "mode": "attempt",
                        "enemy": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

躲避尝试默认只选已交战敌人。

### ACTION_FIGHT · 战斗行动 · `action`

**EN**

> To fight an enemy at their location, an investigator resolves an attack against that enemy by making a combat test against the enemy’s fight value. If the test is successful, the attack succeeds and 1 damage is dealt to the attacked enemy (during Step 7). If the test fails … against an enemy that is engaged with another single investigator, the damage of the attack is dealt to the investigator engaged with that enemy.

```json
{
  "ability_id": "action:fight",
  "ability_kind": "action",
  "action_type": "fight",
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "difficulty_bind": "enemy_fight",
          "test_kind": "attack",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "if": {
                      "pred": {
                        "eq": [
                          {
                            "count": {
                              "set": {
                                "each_in": {
                                  "entity": "investigator",
                                  "engaged_with": {
                                    "memory": {
                                      "key": "picked_enemy"
                                    }
                                  }
                                }
                              }
                            }
                          },
                          {
                            "lit": 1
                          }
                        ]
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "target": {
                              "each_in": {
                                "entity": "investigator",
                                "engaged_with": {
                                  "memory": {
                                    "key": "picked_enemy"
                                  }
                                }
                              }
                            }
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

战斗不引发借机攻击。失败转嫁在 ST.7。

借机攻击写在 `framework:perform`：`pay_costs` 之后、`resolve_effects` 之前。不另订 `seq.initiation` resolve。

### ENEMY_ATTACK · 敌人攻击 · `forced`

**EN**

> When an enemy attacks, deal its attack (both its damage and its horror, simultaneously) to the engaged investigator.

```json
{
  "ability_id": "framework:enemy_attack",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": {
                "char": {
                  "of": {
                    "step": "subject"
                  },
                  "name": "enemy_damage"
                }
              },
              "target": {
                "step": "target"
              },
              "enemy": {
                "step": "subject"
              },
              "investigator": {
                "step": "target"
              }
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": {
                "char": {
                  "of": {
                    "step": "subject"
                  },
                  "name": "enemy_horror"
                }
              },
              "target": {
                "step": "target"
              },
              "enemy": {
                "step": "subject"
              },
              "investigator": {
                "step": "target"
              }
            }
          }
        }
      }
    }
  ]
}
```

伤害与恐惧同时造成。取消攻击订本流程同时拍、`timing_word: would`。横置不属于本核：阶段攻击在攻击完成后由 3.3 横置；借机攻击不横置。

---

## 技能检定

卡面只写发起方 `inserts`。下列单元是检定手续本身。

### ST · 检定外层 · `forced`

**EN**

> Each time an investigator makes a skill test, use the skill test timing.

```json
{
  "ability_id": "framework:skill_test",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "slot": "resolve"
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
          "skill": {
            "step": "skill"
          },
          "step": "begin"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "step": "commit"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.chaos.reveal",
        "env": {}
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "step": "apply_symbols"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "step": "determine_skill"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "step": "determine_success"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "step": "apply_results"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "step": "end"
        }
      }
    }
  ]
}
```

成功/失败类 *After* 订 `(seq.skill_test, step: determine_success, after, timing_word=after)`。

### ST_1 · 开始 · `forced`

**EN**

> ST.1 Determine skill type of test. Skill test of that type begins. If there is a choice of the type of skill test, the performing investigator decides now.

```json
{
  "ability_id": "framework:st_1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "begin",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "eq": [
            {
              "step": "skill"
            },
            {
              "lit": "choice"
            }
          ]
        },
        "then": {
          "seq": [
            {
              "select": {
                "bind_key": "chosen_skill",
                "options": [
                  "willpower",
                  "intellect",
                  "combat",
                  "agility"
                ]
              }
            },
            {
              "pass": null
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

### ST_2 · 投入 · `forced`

**EN**

> ST.2 Commit cards from hand to skill test. The investigator performing the skill test may commit any number of cards with a matching skill icon. Each other investigator at the same location may commit one card.

```json
{
  "ability_id": "framework:st_2",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "commit",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "eq": [
            {
              "ref": "controller"
            },
            {
              "ref": "performing"
            }
          ]
        },
        "then": {
          "seq": [
            {
              "select": {
                "bind_key": "committed_cards",
                "quantity": {
                  "min": {
                    "lit": 0
                  }
                },
                "optional": true,
                "from": {
                  "each_in": {
                    "entity": "card",
                    "in": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "hand"
                        ],
                        "host": {
                          "ref": "controller"
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "if": {
                "pred": {
                  "cmp": {
                    "left": {
                      "count": {
                        "set": {
                          "memory": {
                            "key": "committed_cards"
                          }
                        }
                      }
                    },
                    "op": "ge",
                    "right": {
                      "lit": 1
                    }
                  }
                },
                "then": {
                  "move_card": {
                    "card": {
                      "memory": {
                        "key": "committed_cards"
                      }
                    },
                    "to": "committed"
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          ]
        },
        "else": {
          "seq": [
            {
              "select": {
                "bind_key": "committed_card",
                "optional": true,
                "from": {
                  "each_in": {
                    "entity": "card",
                    "in": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "hand"
                        ],
                        "host": {
                          "ref": "controller"
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "if": {
                "pred": {
                  "cmp": {
                    "left": {
                      "count": {
                        "set": {
                          "memory": {
                            "key": "committed_card"
                          }
                        }
                      }
                    },
                    "op": "ge",
                    "right": {
                      "lit": 1
                    }
                  }
                },
                "then": {
                  "move_card": {
                    "card": {
                      "memory": {
                        "key": "committed_card"
                      }
                    },
                    "to": "committed"
                  }
                },
                "else": {
                  "pass": null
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

投入不支付印刷资源费。同地点其他调查员各至多一张。其后打开投入后玩家时间段。

### ST_3 · 揭示混乱标记 · `forced`

**EN**

> ST.3 Reveal chaos token. The investigator performing the skill test reveals one chaos token at random from the chaos bag.

```json
{
  "ability_id": "framework:st_3",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.chaos.reveal",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.chaos.reveal",
        "env": {
          "amount": 1
        }
      }
    }
  ]
}
```

已知自动成功或自动失败且早于 ST.3：跳过 ST.3 与 ST.4。其后打开揭示后玩家时间段。

### ST_4 · 结算符号 · `forced`

**EN**

> ST.4 Apply chaos symbol effect(s). [skull], [cultist], [tablet], [elder_thing] initiate the scenario reference card. [elder_sign] initiates the investigator’s elder sign.

```json
{
  "ability_id": "framework:st_4",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.perform",
        "env": {
          "source": "scenario_reference_or_elder_sign",
          "token": {
            "step": "token"
          }
        }
      }
    }
  ]
}
```

无对应能力则本步空结算。再揭示回到 ST.3。

### ST_5 · 合计技能值 · `forced`

**EN**

> ST.5 Determine investigator’s modified skill value.

```json
{
  "ability_id": "framework:st_5",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_skill",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

本步只读 Fold 与投入图标，不写局面。难度在 ST.6 锁定读取。

### ST_6 · 判定成败 · `forced`

**EN**

> ST.6 Determine success/failure of skill test. If the investigator’s skill value equals or exceeds the difficulty, the investigator succeeds. If automatically succeeds, difficulty is 0. If automatically fails, skill value is 0.

```json
{
  "ability_id": "framework:st_6",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

ST.6 只锁定 `success` / `succeed_by` / `fail_by`。发起方 *If you succeed* 不在本步。

### ST_7 · 应用结果 · `forced`

**EN**

> ST.7 Apply skill test results. Resolve the appropriate consequences (based on the success or failure established during step ST.6) at this time. If there are multiple results, the investigator performing the test applies those results in the order of their choice.

```json
{
  "ability_id": "framework:st_7",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "st7_order",
        "options": [
          "initiator",
          "committed",
          "other"
        ]
      }
    },
    {
      "pass": null
    }
  ]
}
```

发起方后果挂 `in_st_7_batch`。

### ST_8 · 检定结束 · `forced`

**EN**

> ST.8 Skill test ends. Discard all cards that were committed to this skill test, and return all revealed chaos tokens to the chaos bag.

```json
{
  "ability_id": "framework:st_8",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "end",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "repeat": {
            "over": {
              "each_in": {
                "entity": "card",
                "zones": [
                  "committed"
                ]
              }
            },
            "bind_key": "committed_card",
            "body": [
              {
                "flow": {
                  "flow_id": "seq.effect.discard_card",
                  "env": {
                    "card": {
                      "memory": {
                        "key": "committed_card"
                      }
                    },
                    "destination": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "investigator_discard"
                        ],
                        "host": {
                          "each_in": {
                            "entity": "investigator",
                            "owns": {
                              "memory": {
                                "key": "committed_card"
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            ]
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.chaos.return",
            "env": {}
          }
        }
      }
    }
  ]
}
```

---

## 伤害、击败、淘汰、地点、结局

### DEAL · 造成伤害与恐惧 · `forced`

**EN**

> When an investigator or enemy is dealt damage and/or horror, follow these steps, in order: 1. Assign. 2. Apply. Abilities that prevent, reduce, or reassign are resolved between steps 1 and 2.

```json
{
  "ability_id": "framework:deal",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "deal_shares",
        "mode": "assign",
        "quantity": {
          "exact": {
            "step": "amount"
          }
        },
        "from": {
          "each_in": {
            "entity": "card",
            "controlled_by": {
              "step": "target"
            }
          }
        }
      }
    },
    {
      "then": {
        "before": {
          "pass": null
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": {
                "step": "kind"
              },
              "amount": {
                "step": "amount"
              },
              "target": {
                "step": "target"
              },
              "apply": true
            }
          }
        }
      }
    }
  ]
}
```

合法目标只有一个时仍走分配。直接伤害钉调查员卡，跳过支援分配。应用后做击败常态检测。*would take* 订本流程同时拍。承受形 env 用 `kind` + `target`。

### DEFEAT · 击败 · `forced`

**EN**

> If an investigator has damage equal to or greater than health, or horror equal to or greater than sanity, that investigator is defeated. If an enemy has damage equal to or greater than its health, that enemy is defeated. If an asset has damage or horror equal to or greater than health or sanity, it is defeated.

```json
{
  "ability_id": "framework:defeat",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "resolve"
  },
  "condition": {
    "any": [
      {
        "cmp": {
          "left": {
            "char": {
              "of": {
                "step": "subject"
              },
              "name": "damage"
            }
          },
          "op": "ge",
          "right": {
            "char": {
              "of": {
                "step": "subject"
              },
              "name": "health"
            }
          }
        }
      },
      {
        "cmp": {
          "left": {
            "char": {
              "of": {
                "step": "subject"
              },
              "name": "horror"
            }
          },
          "op": "ge",
          "right": {
            "char": {
              "of": {
                "step": "subject"
              },
              "name": "sanity"
            }
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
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
              "lit": "investigator"
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.investigator.eliminate",
            "env": {
              "investigator": {
                "step": "subject"
              }
            }
          }
        },
        "else": {
          "if": {
            "pred": {
              "cmp": {
                "left": {
                  "count": {
                    "set": {
                      "each_in": {
                        "entity": "investigator",
                        "owns": {
                          "step": "subject"
                        }
                      }
                    }
                  }
                },
                "op": "ge",
                "right": {
                  "lit": 1
                }
              }
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.discard_card",
                "env": {
                  "card": {
                    "step": "subject"
                  },
                  "destination": {
                    "each_in": {
                      "entity": "region",
                      "zones": [
                        "investigator_discard"
                      ],
                      "host": {
                        "each_in": {
                          "entity": "investigator",
                          "owns": {
                            "step": "subject"
                          }
                        }
                      }
                    }
                  }
                }
              }
            },
            "else": {
              "flow": {
                "flow_id": "seq.effect.discard_card",
                "env": {
                  "card": {
                    "step": "subject"
                  },
                  "destination": "encounter_discard"
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

击败是效果，可取消；取消则不退场。退场 nest 广义移动，不内联进击败叶。胜利 X / 复仇 X 读印刷分值，进胜利区。调查员击败随后淘汰。

### ELIM · 淘汰 · `forced`

**EN**

> A player is eliminated when their investigator is defeated, or if they resign. … All clue tokens that player possesses are placed on the location where the investigator was. All enemies in that player’s threat area are placed at that location. If the lead investigator is eliminated, the remaining players choose a new lead. If there are no remaining investigators, the scenario ends.

```json
{
  "ability_id": "framework:eliminate",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.investigator.eliminate",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.perform",
        "env": {
          "timing": "when_the_game_ends",
          "owner": {
            "step": "subject"
          }
        }
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "step": "reason"
            },
            {
              "lit": "resign"
            }
          ]
        },
        "then": {
          "chronicle_remember": {
            "key": "investigator_resigned",
            "value": {
              "step": "subject"
            }
          }
        },
        "else": {
          "seq": [
            {
              "if": {
                "pred": {
                  "all": [
                    {
                      "cmp": {
                        "left": {
                          "char": {
                            "of": {
                              "step": "subject"
                            },
                            "name": "damage"
                          }
                        },
                        "op": "ge",
                        "right": {
                          "char": {
                            "of": {
                              "step": "subject"
                            },
                            "name": "health"
                          }
                        }
                      }
                    },
                    {
                      "cmp": {
                        "left": {
                          "char": {
                            "of": {
                              "step": "subject"
                            },
                            "name": "horror"
                          }
                        },
                        "op": "ge",
                        "right": {
                          "char": {
                            "of": {
                              "step": "subject"
                            },
                            "name": "sanity"
                          }
                        }
                      }
                    }
                  ]
                },
                "then": {
                  "seq": [
                    {
                      "select": {
                        "bind_key": "defeat_trauma",
                        "options": [
                          "physical",
                          "mental"
                        ]
                      }
                    },
                    {
                      "if": {
                        "pred": {
                          "eq": [
                            {
                              "memory": {
                                "key": "defeat_trauma"
                              }
                            },
                            {
                              "lit": "physical"
                            }
                          ]
                        },
                        "then": {
                          "register": {
                            "lifetime": "while_in_campaign",
                            "bearer": {
                              "step": "subject"
                            },
                            "stat": "physical_trauma",
                            "op": "add",
                            "value": 1
                          }
                        },
                        "else": {
                          "register": {
                            "lifetime": "while_in_campaign",
                            "bearer": {
                              "step": "subject"
                            },
                            "stat": "mental_trauma",
                            "op": "add",
                            "value": 1
                          }
                        }
                      }
                    }
                  ]
                },
                "else": {
                  "if": {
                    "pred": {
                      "cmp": {
                        "left": {
                          "char": {
                            "of": {
                              "step": "subject"
                            },
                            "name": "damage"
                          }
                        },
                        "op": "ge",
                        "right": {
                          "char": {
                            "of": {
                              "step": "subject"
                            },
                            "name": "health"
                          }
                        }
                      }
                    },
                    "then": {
                      "register": {
                        "lifetime": "while_in_campaign",
                        "bearer": {
                          "step": "subject"
                        },
                        "stat": "physical_trauma",
                        "op": "add",
                        "value": 1
                      }
                    },
                    "else": {
                      "if": {
                        "pred": {
                          "cmp": {
                            "left": {
                              "char": {
                                "of": {
                                  "step": "subject"
                                },
                                "name": "horror"
                              }
                            },
                            "op": "ge",
                            "right": {
                              "char": {
                                "of": {
                                  "step": "subject"
                                },
                                "name": "sanity"
                              }
                            }
                          }
                        },
                        "then": {
                          "register": {
                            "lifetime": "while_in_campaign",
                            "bearer": {
                              "step": "subject"
                            },
                            "stat": "mental_trauma",
                            "op": "add",
                            "value": 1
                          }
                        },
                        "else": {
                          "pass": null
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "if": {
                "pred": {
                  "cmp": {
                    "left": {
                      "char": {
                        "of": {
                          "step": "subject"
                        },
                        "name": "physical_trauma"
                      }
                    },
                    "op": "ge",
                    "right": {
                      "char": {
                        "of": {
                          "step": "subject"
                        },
                        "name": "health"
                      }
                    }
                  }
                },
                "then": {
                  "register": {
                    "lifetime": "while_in_campaign",
                    "bearer": {
                      "step": "subject"
                    },
                    "stat": "killed",
                    "op": "set",
                    "value": true
                  }
                },
                "else": {
                  "pass": null
                }
              }
            },
            {
              "if": {
                "pred": {
                  "cmp": {
                    "left": {
                      "char": {
                        "of": {
                          "step": "subject"
                        },
                        "name": "mental_trauma"
                      }
                    },
                    "op": "ge",
                    "right": {
                      "char": {
                        "of": {
                          "step": "subject"
                        },
                        "name": "sanity"
                      }
                    }
                  }
                },
                "then": {
                  "register": {
                    "lifetime": "while_in_campaign",
                    "bearer": {
                      "step": "subject"
                    },
                    "stat": "insane",
                    "op": "set",
                    "value": true
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          ]
        }
      }
    },
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "char": {
                "of": {
                  "step": "subject"
                },
                "name": "clues"
              }
            },
            "op": "gt",
            "right": {
              "lit": 0
            }
          }
        },
        "then": {
          "transfer_marker": {
            "kind": "clue",
            "amount": {
              "char": {
                "of": {
                  "step": "subject"
                },
                "name": "clues"
              }
            },
            "from": {
              "step": "subject"
            },
            "to": {
              "each_in": {
                "entity": "location",
                "at": {
                  "step": "subject"
                }
              }
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    },
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "enemy",
                    "in": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "threat_area"
                        ],
                        "host": {
                          "step": "subject"
                        }
                      }
                    }
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "move_card": {
            "card": {
              "each_in": {
                "entity": "enemy",
                "in": {
                  "each_in": {
                    "entity": "region",
                    "zones": [
                      "threat_area"
                    ],
                    "host": {
                      "step": "subject"
                    }
                  }
                }
              }
            },
            "to": {
              "each_in": {
                "entity": "location",
                "at": {
                  "step": "subject"
                }
              }
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    },
    {
      "then": {
        "before": {
          "move_card": {
            "card": {
              "step": "subject"
            },
            "to": "removed_from_game"
          }
        },
        "then": {
          "if": {
            "pred": {
              "eq": [
                {
                  "count": {
                    "set": "investigators_in_game"
                  }
                },
                {
                  "lit": 0
                }
              ]
            },
            "then": {
              "flow": {
                "flow_id": "seq.scenario.resolution",
                "env": {
                  "resolution": "NO_RESOLUTION"
                }
              }
            },
            "else": {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "step": "subject"
                    },
                    {
                      "ref": "lead_investigator"
                    }
                  ]
                },
                "then": {
                  "then": {
                    "before": {
                      "unregister": {
                        "lifetime": "while_in_campaign",
                        "stat": "lead",
                        "bearer": {
                          "step": "subject"
                        }
                      }
                    },
                    "then": {
                      "group": [
                        {
                          "select": {
                            "bind_key": "new_lead",
                            "from": {
                              "each_in": {
                                "entity": "investigator"
                              }
                            }
                          }
                        },
                        {
                          "register": {
                            "lifetime": "while_in_campaign",
                            "stat": "lead",
                            "bearer": {
                              "memory": {
                                "key": "new_lead"
                              }
                            }
                          }
                        }
                      ]
                    }
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### REVEAL_LOC · 揭示地点 · `forced`

**EN**

> When a location is revealed, place clues on it equal to its clue value.

```json
{
  "ability_id": "framework:reveal_location",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "destination"
              },
              "field": "revealed"
            }
          },
          {
            "lit": false
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "set_face": {
            "card": {
              "step": "destination"
            },
            "face": "a"
          }
        },
        "then": {
          "transfer_marker": {
            "kind": "clue",
            "amount": {
              "char": {
                "of": {
                  "step": "destination"
                },
                "name": "clue_value"
              }
            },
            "from": "$supply",
            "to": {
              "step": "destination"
            }
          }
        }
      }
    }
  ]
}
```

### RESOLUTION · 结局 · `forced`

**EN**

> If there are no remaining investigators in the game, the scenario ends. Refer to the “no resolution was reached” entry.

```json
{
  "ability_id": "framework:resolution",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.scenario.resolution",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "chronicle_remember": {
        "key": "scenario_resolution",
        "value": {
          "step": "resolution"
        }
      }
    },
    {
      "chronicle_log": {
        "text": {
          "step": "resolution"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.campaign",
        "env": {
          "step": "resolve_outcome",
          "campaign_id": {
            "step": "campaign_id"
          },
          "scenario_id": {
            "step": "scenario_id"
          },
          "resolution": {
            "step": "resolution"
          }
        }
      }
    }
  ]
}
```

## 剧本与幕间

### CAMPAIGN_SETUP · 剧本开局 · `forced`

**EN**

> To begin a campaign, choose a difficulty level, assemble the chaos bag according to the campaign guide, and create investigator campaign records.

```json
{
  "ability_id": "framework:campaign_setup",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.campaign",
    "step": "campaign_setup",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_difficulty",
        "options": [
          "easy",
          "standard",
          "hard",
          "expert"
        ]
      }
    },
    {
      "register": {
        "lifetime": "while_in_campaign",
        "stat": "campaign_difficulty",
        "op": "set",
        "value": {
          "memory": {
            "key": "picked_difficulty"
          }
        }
      }
    },
    {
      "chronicle_log": {
        "text": "campaign_setup"
      }
    }
  ]
}
```

### CAMPAIGN_RESOLVE_OUTCOME · 冒险结局剧本结算 · `forced`

**EN**

> Resolve the scenario’s resolution in the campaign guide: record entries in the Campaign Log, earn experience from the victory display plus scenario bonuses, apply trauma/killed/insane thresholds, and proceed to the next interlude or scenario.

```json
{
  "ability_id": "framework:campaign_resolve_outcome",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.campaign",
    "step": "resolve_outcome",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "victory_xp",
        "val": {
          "sum": {
            "over": {
              "each_in": {
                "entity": "card",
                "zones": [
                  "victory_display"
                ]
              }
            },
            "bind": "it",
            "of": {
              "proj": {
                "of": {
                  "var": "it"
                },
                "field": "victory"
              }
            }
          }
        }
      }
    },
    {
      "chronicle_remember": {
        "key": "victory_display_xp",
        "value": {
          "memory": {
            "key": "victory_xp"
          }
        }
      }
    },
    {
      "repeat": {
        "over": "campaign_investigator_cards",
        "bind_key": "camp_inv",
        "body": [
          {
            "if": {
              "pred": {
                "cmp": {
                  "left": {
                    "char": {
                      "of": {
                        "memory": {
                          "key": "camp_inv"
                        }
                      },
                      "name": "physical_trauma"
                    }
                  },
                  "op": "ge",
                  "right": {
                    "char": {
                      "of": {
                        "memory": {
                          "key": "camp_inv"
                        }
                      },
                      "name": "health"
                    }
                  }
                }
              },
              "then": {
                "register": {
                  "lifetime": "while_in_campaign",
                  "bearer": {
                    "memory": {
                      "key": "camp_inv"
                    }
                  },
                  "stat": "killed",
                  "op": "set",
                  "value": true
                }
              },
              "else": {
                "pass": null
              }
            }
          },
          {
            "if": {
              "pred": {
                "cmp": {
                  "left": {
                    "char": {
                      "of": {
                        "memory": {
                          "key": "camp_inv"
                        }
                      },
                      "name": "mental_trauma"
                    }
                  },
                  "op": "ge",
                  "right": {
                    "char": {
                      "of": {
                        "memory": {
                          "key": "camp_inv"
                        }
                      },
                      "name": "sanity"
                    }
                  }
                }
              },
              "then": {
                "register": {
                  "lifetime": "while_in_campaign",
                  "bearer": {
                    "memory": {
                      "key": "camp_inv"
                    }
                  },
                  "stat": "insane",
                  "op": "set",
                  "value": true
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

### CAMPAIGN_INTERLUDE · 幕间节点 · `forced`

**EN**

> Interludes occur between scenarios in a campaign. Read the campaign guide, check Campaign Log entries, resolve player choices, modify the Campaign Log, chaos bag, trauma, XP, or story assets, and advance the campaign.

```json
{
  "ability_id": "framework:campaign_interlude",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.campaign",
    "step": "interlude",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "chronicle_remember": {
        "key": "current_interlude",
        "value": {
          "step": "interlude_id"
        }
      }
    },
    {
      "chronicle_log": {
        "text": {
          "step": "interlude_id"
        }
      }
    }
  ]
}
```

### CAMPAIGN_PURCHASE_WINDOW · 冒险间经验升级窗 · `forced`

**EN**

> Between scenarios, investigators may spend unspent experience to purchase new cards or upgrade existing cards in their campaign deck while maintaining deck size.

```json
{
  "ability_id": "framework:campaign_purchase_window",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.campaign",
    "step": "purchase_window",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "repeat": {
        "over": {
          "filter_where": {
            "over": "campaign_investigator_cards",
            "bind": "it",
            "pred": {
              "all": [
                {
                  "not": {
                    "eq": [
                      {
                        "proj": {
                          "of": {
                            "var": "it"
                          },
                          "field": "killed"
                        }
                      },
                      {
                        "lit": true
                      }
                    ]
                  }
                },
                {
                  "not": {
                    "eq": [
                      {
                        "proj": {
                          "of": {
                            "var": "it"
                          },
                          "field": "insane"
                        }
                      },
                      {
                        "lit": true
                      }
                    ]
                  }
                }
              ]
            }
          }
        },
        "bind_key": "camp_inv",
        "body": [
          {
            "if": {
              "pred": {
                "cmp": {
                  "left": {
                    "char": {
                      "of": {
                        "memory": {
                          "key": "camp_inv"
                        }
                      },
                      "name": "unspent_xp"
                    }
                  },
                  "op": "gt",
                  "right": {
                    "lit": 0
                  }
                }
              },
              "then": {
                "seq": [
                  {
                    "select": {
                      "bind_key": "upgrade_action",
                      "options": [
                        "upgrade_deck",
                        "done"
                      ]
                    }
                  },
                  {
                    "if": {
                      "pred": {
                        "eq": [
                          {
                            "memory": {
                              "key": "upgrade_action"
                            }
                          },
                          {
                            "lit": "upgrade_deck"
                          }
                        ]
                      },
                      "then": {
                        "seq": [
                          {
                            "select": {
                              "bind_key": "bought_card",
                              "optional": true,
                              "from": {
                                "each_in": {
                                  "entity": "card",
                                  "in": "collection"
                                }
                              }
                            }
                          },
                          {
                            "if": {
                              "pred": {
                                "cmp": {
                                  "left": {
                                    "count": {
                                      "set": {
                                        "memory": {
                                          "key": "bought_card"
                                        }
                                      }
                                    }
                                  },
                                  "op": "ge",
                                  "right": {
                                    "lit": 1
                                  }
                                }
                              },
                              "then": {
                                "seq": [
                                  {
                                    "move_card": {
                                      "card": {
                                        "memory": {
                                          "key": "bought_card"
                                        }
                                      },
                                      "to": {
                                        "each_in": {
                                          "entity": "region",
                                          "zones": [
                                            "campaign_deck"
                                          ],
                                          "host": {
                                            "memory": {
                                              "key": "camp_inv"
                                            }
                                          }
                                        }
                                      }
                                    }
                                  },
                                  {
                                    "select": {
                                      "bind_key": "removed_card",
                                      "optional": true,
                                      "from": {
                                        "filter_where": {
                                          "over": {
                                            "each_in": {
                                              "entity": "card",
                                              "in": {
                                                "each_in": {
                                                  "entity": "region",
                                                  "zones": [
                                                    "campaign_deck"
                                                  ],
                                                  "host": {
                                                    "memory": {
                                                      "key": "camp_inv"
                                                    }
                                                  }
                                                }
                                              }
                                            }
                                          },
                                          "bind": "it",
                                          "pred": {
                                            "not": {
                                              "eq": [
                                                {
                                                  "proj": {
                                                    "of": {
                                                      "var": "it"
                                                    },
                                                    "field": "is_weakness"
                                                  }
                                                },
                                                {
                                                  "lit": true
                                                }
                                              ]
                                            }
                                          }
                                        }
                                      }
                                    }
                                  },
                                  {
                                    "if": {
                                      "pred": {
                                        "cmp": {
                                          "left": {
                                            "count": {
                                              "set": {
                                                "memory": {
                                                  "key": "removed_card"
                                                }
                                              }
                                            }
                                          },
                                          "op": "ge",
                                          "right": {
                                            "lit": 1
                                          }
                                        }
                                      },
                                      "then": {
                                        "move_card": {
                                          "card": {
                                            "memory": {
                                              "key": "removed_card"
                                            }
                                          },
                                          "to": "removed_from_game"
                                        }
                                      },
                                      "else": {
                                        "pass": null
                                      }
                                    }
                                  },
                                  {
                                    "register": {
                                      "lifetime": "while_in_campaign",
                                      "bearer": {
                                        "memory": {
                                          "key": "camp_inv"
                                        }
                                      },
                                      "stat": "xp",
                                      "op": "sub",
                                      "value": {
                                        "char": {
                                          "of": {
                                            "memory": {
                                              "key": "bought_card"
                                            }
                                          },
                                          "name": "cost"
                                        }
                                      }
                                    }
                                  }
                                ]
                              },
                              "else": {
                                "pass": null
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

### CAMPAIGN_SCENARIO_TRANSITION · 冒险衔接与换人 · `forced`

**EN**

> Before beginning the next scenario, any player whose investigator was killed or driven insane chooses a new investigator. Then proceed to Scenario Setup.

```json
{
  "ability_id": "framework:campaign_scenario_transition",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.campaign",
    "step": "scenario_transition",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "repeat": {
        "over": {
          "filter_where": {
            "over": "campaign_investigator_cards",
            "bind": "it",
            "pred": {
              "any": [
                {
                  "eq": [
                    {
                      "proj": {
                        "of": {
                          "var": "it"
                        },
                        "field": "killed"
                      }
                    },
                    {
                      "lit": true
                    }
                  ]
                },
                {
                  "eq": [
                    {
                      "proj": {
                        "of": {
                          "var": "it"
                        },
                        "field": "insane"
                      }
                    },
                    {
                      "lit": true
                    }
                  ]
                }
              ]
            }
          }
        },
        "bind_key": "fallen_inv",
        "body": [
          {
            "select": {
              "bind_key": "replacement_inv",
              "from": {
                "filter_where": {
                  "over": {
                    "each_in": {
                      "entity": "card",
                      "in": "collection"
                    }
                  },
                  "bind": "it",
                  "pred": {
                    "eq": [
                      {
                        "proj": {
                          "of": {
                            "var": "it"
                          },
                          "field": "card_type"
                        }
                      },
                      {
                        "lit": "investigator"
                      }
                    ]
                  }
                }
              }
            }
          },
          {
            "chronicle_log": {
              "text": "investigator_replaced"
            }
          }
        ]
      }
    },
    {
      "chronicle_log": {
        "text": {
          "step": "scenario_id"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.setup",
        "env": {
          "step": "choose_investigators",
          "campaign_id": {
            "step": "campaign_id"
          },
          "scenario_id": {
            "step": "scenario_id"
          }
        }
      }
    }
  ]
}
```

---

## 命名流程目录（本文件引用）

| `flow_id` | 单元 |
|---|---|
| `seq.campaign`（具名步 `campaign_setup` / `resolve_outcome` / `interlude` / `purchase_window` / `scenario_transition`） | CAMPAIGN_SETUP / CAMPAIGN_RESOLVE_OUTCOME / CAMPAIGN_INTERLUDE / CAMPAIGN_PURCHASE_WINDOW / CAMPAIGN_SCENARIO_TRANSITION |
| `seq.setup`（具名步 `choose_investigators`…`game_begins`） | SETUP_FORBID / SETUP_01–14 / SETUP_LIFT |
| `seq.mythos` · `seq.investigation` · `seq.enemy` · `seq.upkeep` | 各阶段 begins/ends 与阶段具名步 |
| 一轮游标 | 轮始指向阶段信封；轮末 = 维护结束 |
| `seq.mythos` 具名步 `place_doom` | 1.2 搬毁灭标记 |
| `seq.mythos.check_doom_threshold` | 1.3 |
| `seq.advance` | 推进核（翻面 `set_face` + `seq.perform`） |
| `seq.draw` | 抽牌。来源由这次指示给出。抽出后加入手牌。加入手牌是这次抽牌的一部分。不另订抽出后后续 |
| `seq.mulligan` | 调度。参数 `investigator` / `amount` |
| `seq.enter_hand` | 纯粹加入手牌。非抽牌途径加入的弱点转发 `seq.draw(step: resolve_drawn)`；其余直接移入 `step.investigator.hand` |
| `seq.perform` | 发起内结算体。先付费，再借机，再 `resolve_effects`。显现同一次只扣一次 `limit` |
| `seq.initiation` | 发起。先读 gate；挂上则不发起、不计 `limit`。通过后按剩余次数发起并扣次 |
| `response_window` | 响应窗自己的 resolve。收集 `collected_reactions` 后逐条发起。发起时计入该反应的 `limit`。`forbid_reaction` 挂在这次发起上。反应牌时点钩只进入收集 |
| `seq.effect.revelation` | 直接结算显现。参数只有一名具体调查员。每张手里显现调用 `seq.initiation`。结算后仍停在 `limbo` 走结算区后续 |
| 结算区后续 | 订 `(seq.perform, after)`。结算后仍停在 `limbo` 时处理 |
| `seq.encounter.spawn` | 生成 |
| `seq.engage` | 接战核 |
| `seq.enemy`（具名步 `hunters_move` / `enemies_attack`） | 敌人 3.2 / 3.3 |
| `seq.enemy.attack` | 敌人攻击 |
| `seq.skill_test` 与 `st_*` | 检定 |
| `seq.effect.deal` | 伤害 / 恐惧 |
| `seq.effect.defeat` | 击败（含退场与双空击败） |
| `seq.investigator.eliminate` | 淘汰 |
| `seq.scenario.resolution` | 剧本结局（含 `NO_RESOLUTION` 与具体 `R#`） |
