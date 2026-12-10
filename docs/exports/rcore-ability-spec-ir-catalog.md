# Revised Core · AbilitySpecIr 原文对照

> 生成日期：2026-12-10  ·  数据源：`data/arkhamdb/imported/{rcore,core_encounter}.json`
>
> 仅列出 **已有** `ability_spec_ir` 的卡；本表跟随 PR [#198](https://github.com/BlastMasterCreeper/arkhamhorror/pull/198) 分支转译进度。
> 活预览（每批同步）：[`docs/fp/fp-rcore-translation-preview.md`](../fp/fp-rcore-translation-preview.md)
> 计划：[`docs/fp/fp-notz-translation-plan.md`](../fp/fp-notz-translation-plan.md)

**已镜像卡数**：35（rcore 25 + encounter 10）

## 索引

| pack | id | 名 | 原码 | abilities |
|---|---|---|---|---:|
| rcore | **01513** | Dark Memory | 01013 | 1 |
| rcore | **01516** | .45 Automatic | 01016 | 1 |
| rcore | **01518** | Beat Cop | 01018 | 1 |
| rcore | **01521** | Guard Dog | 01021 | 1 |
| rcore | **01522** | Evidence! | 01022 | 1 |
| rcore | **01523** | Dodge | 01023 | 1 |
| rcore | **01526** | Extra Ammunition | 01026 | 1 |
| rcore | **01533** | Dr. Milan Christopher | 01033 | 1 |
| rcore | **01537** | Working a Hunch | 01037 | 1 |
| rcore | **01543** | Cryptic Research | 01043 | 1 |
| rcore | **01546** | Pickpocketing | 01046 | 1 |
| rcore | **01551** | Backstab | 01051 | 1 |
| rcore | **01552** | Sneak Attack | 01052 | 1 |
| rcore | **01557** | Hot Streak | 01057 | 1 |
| rcore | **01564** | Drawn to the Flame | 01064 | 1 |
| rcore | **01565** | Ward of Protection | 01065 | 1 |
| rcore | **01575** | Rabbit's Foot | 01075 | 1 |
| rcore | **01576** | Stray Cat | 01076 | 1 |
| rcore | **01578** | Cunning Distraction | 01078 | 1 |
| rcore | **01579** | "Look what I found!" | 01079 | 1 |
| rcore | **01586** | Knife | 01086 | 2 |
| rcore | **01587** | Flashlight | 01087 | 1 |
| rcore | **01588** | Emergency Cache | 01088 | 1 |
| rcore | **01597** | Paranoia | 01097 | 1 |
| rcore | **01693** | Emergency Cache | 02194 | 1 |
| core_encounter | **01113** | Attic | — | 1 |
| core_encounter | **01114** | Cellar | — | 1 |
| core_encounter | **01126** | Southside | — | 1 |
| core_encounter | **01128** | St. Mary's Hospital | — | 1 |
| core_encounter | **01130** | Downtown | — | 1 |
| core_encounter | **01131** | Downtown | — | 1 |
| core_encounter | **01155** | Arkham Woods | — | 1 |
| core_encounter | **01162** | Grasping Hands | — | 1 |
| core_encounter | **01163** | Rotting Remains | — | 1 |
| core_encounter | **01166** | Ancient Evils | — | 1 |

## 01513 · Dark Memory

原码 `01013` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Place 1 doom on the current agenda. This effect can cause the current agenda to advance.
> <b>Forced</b> - If Dark Memory is in your hand at the end of your turn, reveal it and take 2 horror.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.place_doom",
          "env": {
            "amount": 1,
            "target": "current_agenda",
            "may_advance": "true"
          }
        }
      }
    ]
  }
]
```

## 01516 · .45 Automatic

原码 `01016` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Uses (4 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +1 [combat] for this attack. This attack deals +1 damage.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_token",
          "env": {
            "token": "ammo",
            "amount": 1,
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.action.fight",
          "env": {
            "skill": "combat",
            "skill_modifier": 1,
            "damage_bonus": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01518 · Beat Cop

原码 `01018` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> You get +1 [combat].
> [fast] Discard Beat Cop: Deal 1 damage to an enemy at your location.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ],
    "effects": [
      {
        "ask": {
          "ask_id": "01518:enemy",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "cont": {
            "flow": {
              "flow_id": "seq.effect.take_damage",
              "env": {
                "amount": 1,
                "enemy": "memory:picked_enemy"
              }
            }
          },
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01521 · Guard Dog

原码 `01021` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> [reaction] When an enemy attack deals damage to Guard Dog: Deal 1 damage to the attacking enemy.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.effect.take_damage",
      "slot": "WHEN"
    },
    "condition": {
      "eq": [
        {
          "step": "target"
        },
        {
          "ref": "source"
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.take_damage",
          "env": {
            "amount": 1,
            "target": "attack_subject"
          }
        }
      }
    ]
  }
]
```

## 01522 · Evidence!

原码 `01022` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Fast. Play after you defeat an enemy.
> Discover 1 clue at your location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.enemy.defeat",
      "slot": "AFTER"
    },
    "condition": {
      "eq": [
        {
          "controller_of": {
            "step": "cause_source"
          }
        },
        {
          "ref": "controller"
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.discover_clue",
          "env": {
            "amount": 1,
            "investigator": "controller",
            "location": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01523 · Dodge

原码 `01023` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Fast. Play when an enemy attacks an investigator at your location.
> Cancel that attack.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.enemy.attack",
      "slot": "WHEN"
    },
    "condition": {
      "eq": [
        {
          "location_of": {
            "step": "target"
          }
        },
        {
          "location_of": {
            "ref": "controller"
          }
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.interrupt.cancel",
          "env": {
            "target_kind": "sequence",
            "sequence": "current"
          }
        }
      }
    ]
  }
]
```

## 01526 · Extra Ammunition

原码 `01026` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Place 3 ammo tokens on a [[Firearm]] asset controlled by an investigator at your location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01526:firearm",
          "kind": "target_entity",
          "bind_key": "picked_firearm",
          "cont": {
            "flow": {
              "flow_id": "seq.effect.place_token",
              "env": {
                "token": "ammo",
                "amount": 3,
                "target": "memory:picked_firearm"
              }
            }
          },
          "candidates": {
            "filter": {
              "entity": "card",
              "card_types": [
                "asset"
              ],
              "firearm": true,
              "owned_by": {
                "ref": "controller"
              },
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01533 · Dr. Milan Christopher

原码 `01033` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> You get +1 [intellect].
> [reaction] After you successfully investigate: Gain 1 resource.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.skill_test",
      "slot": "AFTER"
    },
    "condition": {
      "all": [
        {
          "success": true
        },
        {
          "test_kind": "investigation"
        },
        {
          "performing_is": "controller"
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
]
```

## 01537 · Working a Hunch

原码 `01037` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Fast. Play only during your turn.
> Discover 1 clue at your location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.discover_clue",
          "env": {
            "amount": 1,
            "investigator": "controller",
            "location": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01543 · Cryptic Research

原码 `01043` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Fast. Play only during your turn.
> Choose an investigator at your location. That investigator draws 3 cards.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01543:investigator",
          "kind": "target_entity",
          "bind_key": "picked_investigator",
          "cont": {
            "flow": {
              "flow_id": "seq.draw.investigator",
              "env": {
                "amount": 3,
                "investigator": "memory:picked_investigator"
              }
            }
          },
          "candidates": {
            "filter": {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01546 · Pickpocketing

原码 `01046` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> [reaction] After you evade an enemy, exhaust Pickpocketing: Draw 1 card.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.effect.evade",
      "slot": "AFTER"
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
    "effects": [
      {
        "flow": {
          "flow_id": "seq.draw.investigator",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01551 · Backstab

原码 `01051` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> <b>Fight.</b> This attack uses [agility] instead of [combat]. This attack deals +2 damage.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.action.fight",
          "env": {
            "skill": "agility",
            "damage_bonus": 2,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01552 · Sneak Attack

原码 `01052` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Deal 2 damage to an exhausted enemy at your location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01552:exhausted_enemy",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "cont": {
            "flow": {
              "flow_id": "seq.effect.take_damage",
              "env": {
                "amount": 2,
                "enemy": "memory:picked_enemy"
              }
            }
          },
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              },
              "exhausted": true
            }
          }
        }
      }
    ]
  }
]
```

## 01557 · Hot Streak

原码 `01057` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Gain 10 resources.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.gain_resource",
          "env": {
            "amount": 10,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01564 · Drawn to the Flame

原码 `01064` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Draw the top card of the encounter deck. Then, discover 2 clues at your location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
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
            "flow": {
              "flow_id": "seq.draw.encounter",
              "env": {
                "amount": 1
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.discover_clue",
              "env": {
                "amount": 2,
                "investigator": "controller",
                "location": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01565 · Ward of Protection

原码 `01065` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Fast. Play when you draw a non-weakness treachery card.
> Cancel that card's revelation effect. Then, take 1 horror.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.draw.encounter",
      "slot": "WHEN"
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
                "field": "is_weakness"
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
            "flow": {
              "flow_id": "seq.interrupt.cancel",
              "env": {
                "target_kind": "revelation",
                "card": "step_subject"
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.take_horror",
              "env": {
                "amount": 1,
                "investigator": "controller"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01575 · Rabbit's Foot

原码 `01075` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> [reaction] After you fail a skill test, exhaust Rabbit's Foot: Draw 1 card.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.skill_test",
      "slot": "ST_6_DETERMINE"
    },
    "condition": {
      "success": false,
      "performing_is": "controller"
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
    "effects": [
      {
        "flow": {
          "flow_id": "seq.draw.investigator",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01576 · Stray Cat

原码 `01076` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> [fast] Discard Stray Cat: Automatically evade a non-[[Elite]] enemy at your location.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ],
    "effects": [
      {
        "ask": {
          "ask_id": "01576:enemy",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "cont": {
            "flow": {
              "flow_id": "seq.effect.evade",
              "env": {
                "mode": "automatic",
                "target": "memory:picked_enemy",
                "investigator": "controller"
              }
            }
          },
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              },
              "elite": false
            }
          }
        }
      }
    ]
  }
]
```

## 01578 · Cunning Distraction

原码 `01078` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> <b>Evade.</b> Automatically evade all enemies at your location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.evade",
          "env": {
            "mode": "automatic",
            "target": {
              "each_in": {
                "enemies_at": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              }
            },
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01579 · "Look what I found!"

原码 `01079` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Fast. Play after you fail a skill test by 2 or less while investigating.
> Discover 2 clues in your location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.skill_test",
      "slot": "AFTER"
    },
    "condition": {
      "all": [
        {
          "success": false
        },
        {
          "test_kind": "investigation"
        },
        {
          "performing_is": "controller"
        },
        {
          "cmp": {
            "left": {
              "step": "fail_by"
            },
            "op": "le",
            "right": {
              "lit": 2
            }
          }
        },
        {
          "cmp": {
            "left": {
              "step": "fail_by"
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.discover_clue",
          "env": {
            "amount": 2,
            "investigator": "controller",
            "location": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01586 · Knife

原码 `01086` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> [action]: <b>Fight.</b> You get +1 [combat] for this attack.
> [action] Discard Knife: <b>Fight.</b> You get +2 [combat] for this attack. This attack deals +1 damage.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.action.fight",
          "env": {
            "skill": "combat",
            "skill_modifier": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:1",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.action.fight",
          "env": {
            "skill": "combat",
            "skill_modifier": 2,
            "damage_bonus": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01587 · Flashlight

原码 `01087` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Uses (3 supplies).
> [action] Spend 1 supply: <b>Investigate.</b> Your location gets -2 shroud for this investigation.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_token",
          "env": {
            "token": "supply",
            "amount": 1,
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.action.investigate",
          "env": {
            "skill": "intellect",
            "shroud_modifier": -2,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01588 · Emergency Cache

原码 `01088` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Gain 3 resources.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.gain_resource",
          "env": {
            "amount": 3,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01597 · Paranoia

原码 `01097` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> <b>Revelation</b> - Discard all your resources.

```json
[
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
          "flow_id": "seq.effect.lose_resources",
          "env": {
            "all": "true",
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01693 · Emergency Cache

原码 `02194` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> Gain 3 resources and draw 1 card.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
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
              "flow_id": "seq.effect.gain_resource",
              "env": {
                "amount": 3,
                "investigator": "controller"
              }
            }
          },
          "right": {
            "flow": {
              "flow_id": "seq.draw.investigator",
              "env": {
                "amount": 1,
                "investigator": "controller"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01113 · Attic

source `arkham_rules::ability_ir` · pack `core_encounter`

**EN**

> <b>Forced</b> - After you enter the Attic: Take 1 horror.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.effect.move",
      "slot": "AFTER"
    },
    "condition": {
      "eq": [
        {
          "step": "destination"
        },
        {
          "location_of": {
            "ref": "source"
          }
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.take_horror",
          "env": {
            "amount": 1,
            "investigator": "mover"
          }
        }
      }
    ]
  }
]
```

## 01114 · Cellar

source `arkham_rules::ability_ir` · pack `core_encounter`

**EN**

> <b>Forced</b> - After you enter the Cellar: Take 1 damage.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.effect.move",
      "slot": "AFTER"
    },
    "condition": {
      "eq": [
        {
          "step": "destination"
        },
        {
          "location_of": {
            "ref": "source"
          }
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.take_damage",
          "env": {
            "amount": 1,
            "investigator": "mover"
          }
        }
      }
    ]
  }
]
```

## 01126 · Southside

source `arkham_rules::ability_ir` · pack `core_encounter`

**EN**

> [action]: Draw 3 cards. (Limit once per game.)

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": {
      "once_per": "game"
    },
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.draw.investigator",
          "env": {
            "amount": 3,
            "investigator": "triggerer"
          }
        }
      }
    ]
  }
]
```

## 01128 · St. Mary's Hospital

source `arkham_rules::ability_ir` · pack `core_encounter`

**EN**

> [action]: Heal 3 damage. (Limit once per game.)

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": {
      "once_per": "game"
    },
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.heal",
          "env": {
            "kind": "damage",
            "amount": 3,
            "investigator": "triggerer"
          }
        }
      }
    ]
  }
]
```

## 01130 · Downtown

source `arkham_rules::ability_ir` · pack `core_encounter`

**EN**

> [action]: Gain 3 resources. (Limit once per game.)

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": {
      "once_per": "game"
    },
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.gain_resource",
          "env": {
            "amount": 3,
            "investigator": "triggerer"
          }
        }
      }
    ]
  }
]
```

## 01131 · Downtown

source `arkham_rules::ability_ir` · pack `core_encounter`

**EN**

> [action]: Heal 3 horror. (Limit once per game.)

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": {
      "once_per": "game"
    },
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.heal",
          "env": {
            "kind": "horror",
            "amount": 3,
            "investigator": "triggerer"
          }
        }
      }
    ]
  }
]
```

## 01155 · Arkham Woods

source `arkham_rules::ability_ir` · pack `core_encounter`

**EN**

> [action]: Heal 1 damage or heal 1 horror. (Limit once per turn.)

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "RESOLVE"
    },
    "condition": {
      "always": null
    },
    "limit": {
      "once_per": "turn"
    },
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01155:heal",
          "kind": "choose_branch",
          "bind_key": "heal_choice",
          "cont": {
            "if": {
              "pred": {
                "eq": [
                  {
                    "memory": {
                      "key": "heal_choice"
                    }
                  },
                  {
                    "lit": "damage"
                  }
                ]
              },
              "then": {
                "flow": {
                  "flow_id": "seq.effect.heal",
                  "env": {
                    "kind": "damage",
                    "amount": 1,
                    "investigator": "triggerer"
                  }
                }
              },
              "else": {
                "flow": {
                  "flow_id": "seq.effect.heal",
                  "env": {
                    "kind": "horror",
                    "amount": 1,
                    "investigator": "triggerer"
                  }
                }
              }
            }
          },
          "candidates": {
            "options": [
              "damage",
              "horror"
            ]
          }
        }
      }
    ]
  }
]
```

## 01162 · Grasping Hands

pack `core_encounter`

**EN**

> <b>Revelation</b> - Test [agility] (3). For each point you fail by, take 1 damage.

```json
[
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
            "skill": "agility",
            "difficulty": 3,
            "st7_plan": "01162:st7:fail_by_each"
          }
        }
      }
    ]
  }
]
```

## 01163 · Rotting Remains

pack `core_encounter`

**EN**

> <b>Revelation</b> - Test [willpower] (3). For each point you fail by, take 1 horror.

```json
[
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
            "difficulty": 3,
            "st7_plan": "01163:st7:fail_by_each"
          }
        }
      }
    ]
  }
]
```

## 01166 · Ancient Evils

source `arkham_rules::ability_ir` · pack `core_encounter`

**EN**

> <b>Revelation</b> - Place 1 doom on the current agenda. This effect can cause the current agenda to advance.

```json
[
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
          "flow_id": "seq.effect.place_doom",
          "env": {
            "amount": 1,
            "target": "current_agenda",
            "may_advance": "true"
          }
        }
      }
    ]
  }
]
```
