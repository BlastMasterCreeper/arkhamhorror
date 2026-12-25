# FP 指令转译

> **文本 IR 版**：[fp-instruction-ir.md](fp-instruction-ir.md)（书写形）· [fp-ir-edition.md](fp-ir-edition.md)  
> **硬规则 / schema**：[fp-translation-hard-rules.md](fp-translation-hard-rules.md) · [fp-ability-ir-schema.md](fp-ability-ir-schema.md)  
> **裁决**：猎物与指定目标 only 是指令，不是关键词。生成指示也是指令。指令可挂成能力，因为它们改道既有手续；指令自己不开时点。自动接战与移动读取已挂上的猎物指令后自行改道。生成手续读取已挂上的生成改道。  
> **对照**：关键词索引见 [fp-keyword-translation.md](fp-keyword-translation.md)。生成手续见 [fp-framework-rules-translation.md](fp-framework-rules-translation.md)。

`ability_kind` 写 `instruction`，表示该条来源于指令。发起/窗口不另开指令自己的时点。

---

## 索引

| 指令 | 组内能力 |
|---|---|
| **Prey** 猎物 | `prey:mount` |
| **Prey – designated only** 指定目标 only | `prey_only:mount` |
| **Spawn –** 生成指示 | 各已译卡 `spawn:0` 挂改道。框架 `framework:spawn` 读取 |

普通猎物挂平手候选门。指定目标 only 挂 lasting 注册。生成指示在生成 when 挂改道。无生成指示走默认威胁区。胜利 X / 复仇 X 是印刷分值。快速（Fast）是打出形式。

---

## Prey · 猎物

**EN**

> Prey is a keyword ability.

普通猎物不含 *only*。进场挂 gate payload，按印刷猎物标准收窄平手时候选。猎手移动与自动接战只在平手时读取该门。收窄后仍多于一名，由队长决定。普通猎物不改自动接战目的地。

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `prey:mount` | 进场挂平手候选门 | 进场 after；与 `prey_only:mount` 同挂钩 |

### prey:mount · 挂普通猎物

**EN**

> （索引展开）进场后挂印刷猎物的平手候选门；离场卸下。不含 *only*。

```json
{
  "ability_id": "prey:mount",
  "ability_kind": "instruction",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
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
            "each_in": {
              "entity": "enemy"
            }
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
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
              "field": "has_prey_instruction"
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
              "field": "prey_designated_only"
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
      "register": {
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        },
        "gate": "prey_tie_narrow",
        "criterion": {
          "printed_prey": {
            "of": {
              "step": "subject"
            }
          }
        }
      }
    }
  ]
}
```

猎手移动与自动接战在平手时读取 `prey_tie_narrow`。该门按印刷猎物标准收窄候选。仍多于一名则队长决定。本条不改自动接战目的地。

---

## Prey – designated only · 指定目标 only

**EN**

> Prey is a keyword ability.  
> If an enemy’s designated target contains the word “only,” that enemy only moves toward and engages that investigator (as if they were the only investigator in play), and ignores all other investigators while moving and engaging. Other investigators may still use the engage action or card abilities to engage that enemy.

指定目标由印刷括号给出，不一定是持有者。`Bearer only` 只是其中一种印刷。

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `prey_only:mount` | 进场挂 lasting 注册 | 进场 after；只挂注册，不开指令自己的时点 |

自动接战读取该注册：只给指定目标造自动接战的洞。移动读取该注册：视为场上只有指定目标。其他调查员仍可用接战行动或卡面效果与该敌人交战。

### prey_only:mount · 挂指定目标 only

**EN**

> （索引展开）进场后挂印刷指定目标 only；离场卸下。指定目标不一定是持有者。

```json
{
  "ability_id": "prey_only:mount",
  "ability_kind": "instruction",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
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
            "each_in": {
              "entity": "enemy"
            }
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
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
              "field": "prey_designated_only"
            }
          },
          {
            "lit": true
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        },
        "proposition": "prey_only_target",
        "designated": {
          "prey_designated_target": {
            "of": {
              "step": "subject"
            }
          }
        }
      }
    }
  ]
}
```

挂钩只负责挂上 lasting 注册。自动接战与移动读取 `prey_only_mounted` / `prey_designated_target` 后自行改道。

---

## Spawn – · 生成指示

**EN**

> Spawn – …
>
> If the encountered enemy has no spawn instruction, the enemy spawns engaged with the investigator encountering the card and is placed in that investigator’s threat area. If an enemy has no legal location to spawn at, it does not spawn, and is discarded instead. If an enemy’s spawn instruction has multiple valid locations, the investigator spawning that enemy decides among those locations.

生成指示是指令，自己不开时点。无生成指示时，默认进抽取调查员的威胁区。有生成指示时挂改道 `spawn_at` 或 `spawn_engaged_with_prey`。框架 `framework:spawn` 读 `proj(subject, spawn_divert)`，再读 `spawn_legal` 或 `spawn_prey`，落到指示给出的地点或猎物威胁区。候选只取指示给出的合法地点。无合法地点则不生成并弃置。多个合法地点由生成该敌人的调查员选。卡面写明这次生成到某地时，调用参数 `spawn_at` 覆盖印刷指示。改道定义见 schema §5.1.1。

挂钩订 `seq.encounter.spawn when`，只挂改道。各已译卡的印刷 Spawn 行写在卡牌 IR 的 `spawn:0`，不留英文引用当挂载。

**能力组（选择器模板）**

| 选择器 | 合法落点 |
|---|---|
| 指名地点 | 该 `card_code` 的在场地点。Downtown 为 `01130` ∪ `01131` |
| 任一空地点 | 在场且没有调查员的地点 |
| 最远空地点 | 空地点中，到最近调查员最短路最大者。12099 用本选择器；Revised Core 卡牌 IR 不新开此张 |
| 与猎物交战 | 猎物调查员的威胁区 |

```json
{
  "ability_id": "spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      { "step": "subject" },
      { "ref": "source" }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "matching": {
            "entity": "location",
            "card_code": "<printed>",
            "revealed": true
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": { "ref": "source" },
        "spawn_legal": { "memory": { "key": "spawn_legal" } }
      }
    }
  ]
}
```

空地点把 `card_code` 换成 `no_investigators: true`。最远空地点先查空地点，再 `farthest_by_path_from: location_of(investigator)`。与猎物交战改挂 `divert: spawn_engaged_with_prey`，查询 `investigator` + `printed_prey`。装载形以各卡 `spawn:0` 为准。
