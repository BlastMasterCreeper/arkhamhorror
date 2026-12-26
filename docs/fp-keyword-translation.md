# FP 关键词转译

> **文本 IR 版**：[fp-keyword-ir.md](fp-keyword-ir.md)（书写形）· [fp-ir-edition.md](fp-ir-edition.md)  
> **体例**：与 [fp-rcore-translation-preview.md](fp-rcore-translation-preview.md) 同形——**原文** + **短 IR**。  
> **硬规则 / schema**：[fp-translation-hard-rules.md](fp-translation-hard-rules.md) · [fp-ability-ir-schema.md](fp-ability-ir-schema.md)  
> **裁决**：关键词是**固定能力组的索引**，不是单条能力。组内元素分别生效，只是来源于该关键词。见 prefs「关键词 = 压缩的能力集合」与 [keyword-as-compressed-abilities.md](../internal/keyword-as-compressed-abilities.md)。  
> **对照**：框架手续见 [fp-framework-rules-translation.md](fp-framework-rules-translation.md)。基础规则只读挂载后的元素，不读关键词字符串。  
> **指令**：[fp-instruction-translation.md](fp-instruction-translation.md)。猎物与指定目标 only 已移出本关键词索引。  
> **原文**：Arkham Grimoire 关键词词条。

每条关键词先列**能力组**，再把组内每一条单独译开。每条能力自有 `ability_id`、挂钩（何时注册或嵌套）、条件、费用、效果。禁止把整组收成一条 keyword 能力、共用一个 hook。

`ability_kind` 仍写 `keyword`，表示该条来源于关键词展开；发起/窗口按该条自己的 hook 走。

---

## 索引

| 关键词 | 组内能力 |
|---|---|
| **Hunter** 猎手 | `hunter:arm` · `hunter:move` |
| **Patrol** 巡逻 | `patrol:arm` · `patrol:move` |
| **Surge** 涌动 | `surge:arm` · `surge:redraw` |
| **Peril** 险境 | `peril:forbid_play` · `peril:forbid_trigger` · `peril:forbid_commit` · `peril:unregister` |
| **Hidden** 隐秘 | `hidden:skip_public_reveal` · `hidden:secret_revelation` · `hidden:secret_enter_hand` · `hidden:as_if_threat` · `hidden:bearer_only` · `hidden:forbid_leave_hand` · `hidden:skip_g4` · `hidden:discard_to_encounter` |
| **Aloof** 冷漠 | `aloof:spawn_unengaged` · `aloof:suppress_auto_engage` · `aloof:forbid_attack_unengaged` |
| **Massive** 庞大 | `massive:spawn_at_location` · `massive:virtual_engage` · `massive:no_threat_area` · `massive:phase_attacks` · `massive:exhaust_after_all` |
| **Retaliate** 反击 | `retaliate:arm` · `retaliate:attack` |
| **Alert** 警戒 | `alert:arm` · `alert:attack` |
| **Elusive** 飘忽 | `elusive:arm` · `elusive:flee` |
| **Doomed** 毁灭 | `doomed:arm` · `doomed:place_doom` |

猎物（Prey）与指定目标 only 是指令，不是关键词，见 [fp-instruction-translation.md](fp-instruction-translation.md)。普通猎物只在平手时读取。生成指示（Spawn –）是指令，不进本索引；无指示走默认威胁区，有指示改落到指示地点。胜利 X / 复仇 X 是印刷分值。快速（Fast）是打出形式。

---

## Hunter · 猎手

**EN**

> Hunter is a keyword ability.  
> At the start of the enemy phase, each ready, unengaged enemy with the hunter keyword moves to a connecting location, along the shortest path toward the nearest investigator. Enemies at a location with one or more investigators do not move.  
> If there are multiple equidistant investigators who qualify as “the nearest investigator,” the hunter enemy moves toward the one who best meets its designated prey. If none do, or if the enemy has no prey keyword, the lead investigator decides.  
> If a hunter enemy would be compelled to move into a location but is blocked by a card ability, that enemy does not move.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `hunter:arm` | 进场注册：敌人 3.2 开火 `hunter:move` | 进场 after |
| `hunter:move` | 3.2 向相关调查员所在的最近地点移 1 步 | `seq.enemy` 同时拍 `at` |

同地停步写在 `hunter:move` 的 condition 里：当前地点调查员数为 0 才开火。猎手只移动；目的地是连接当前地点的一步地点。中间集合是查询，不是候选：相关地点、最近相关地点、等距调查员、猎物收窄、目标地点都用 `Query` 绑定，不写 `candidates`。只有最终一步目的地写 `Candidates`。问询是最终一步集算出之后的既有确认规则，不另译猎手专用的唯一/多目标 Ask 树。查询：相关地点是调查员所在地点，再按距敌人路径取最近集；仅当最近相关地点等距时，才按目标调查员做猎物收窄，再取目标地点。然后对留下的目标地点做一步过滤。同地停步不是候选过滤。最近相关地点查询不按目标调查员过滤。本条不写 `prey_only_legal`。普通猎物是指令，只在这一拍平手时读取。指定目标 only 的 lasting 注册由移动读取：视为场上只有指定目标。该指令自己不开时点。

### hunter:arm · 进场注册 3.2 开火

**EN**

> （索引展开）进场后武装 3.2 移动；离场卸下。开火只信本条注册，不复验关键词名。

```json
{
  "ability_id": "hunter:arm",
  "ability_kind": "keyword",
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
            "lit": "enemy"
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
        "listener_fire": {
          "flow_id": "seq.enemy",
          "step": "hunter_move",
          "slot": "simultaneous",
          "timing_word": "at"
        },
        "fires": "hunter:move"
      }
    }
  ]
}
```

### hunter:move · 3.2 移动

**EN**

> At the start of the enemy phase, each ready, unengaged enemy with the hunter keyword moves to a connecting location, along the shortest path toward the nearest investigator. Enemies at a location with one or more investigators do not move.  
> If there are multiple equidistant investigators who qualify as “the nearest investigator,” the hunter enemy moves toward the one who best meets its designated prey. If none do, or if the enemy has no prey keyword, the lead investigator decides.  
> If a hunter enemy would be compelled to move into a location but is blocked by a card ability, that enemy does not move.

```json
{
  "ability_id": "hunter:move",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "hunter_move",
    "slot": "simultaneous",
    "timing_word": "at"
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
              "field": "exhausted"
            }
          },
          {
            "lit": false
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
              "field": "engaged"
            }
          },
          {
            "lit": false
          }
        ]
      },
      {
        "eq": [
          {
            "count": {
              "set": {
                "each_in": {
                  "entity": "investigator",
                  "at": {
                    "each_in": {
                      "entity": "location",
                      "at": {
                        "step": "subject"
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
          "query": {
            "bind_key": "hunter_related",
            "val": {
              "each_in": {
                "entity": "location",
                "at": {
                  "prey_designated_target": {
                    "of": {
                      "step": "subject"
                    }
                  }
                }
              }
            }
          }
        },
        "else": {
          "query": {
            "bind_key": "hunter_related",
            "val": {
              "each_in": {
                "entity": "location",
                "at": {
                  "each_in": {
                    "entity": "investigator"
                  }
                }
              }
            }
          }
        }
      }
    },
    {
      "query": {
        "bind_key": "hunter_nearest",
        "val": {
          "each_in": {
            "entity": "location",
            "in": {
              "each_in": {
                "nearest_by_path_from": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "step": "subject"
                    }
                  }
                },
                "in": {
                  "memory": {
                    "key": "hunter_related"
                  }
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
                  "each_in": {
                    "entity": "location",
                    "in": {
                      "memory": {
                        "key": "hunter_nearest"
                      }
                    }
                  }
                }
              }
            },
            "op": "gt",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "query": {
                "bind_key": "hunter_tie_inv",
                "val": {
                  "each_in": {
                    "entity": "investigator",
                    "at": {
                      "memory": {
                        "key": "hunter_nearest"
                      }
                    }
                  }
                }
              }
            },
            {
              "query": {
                "bind_key": "hunter_prey_inv",
                "val": {
                  "each_in": {
                    "entity": "investigator",
                    "in": {
                      "each_in": {
                        "prey_redirect": {
                          "of": {
                            "step": "subject"
                          },
                          "among": "nearest_by_path"
                        },
                        "in": {
                          "memory": {
                            "key": "hunter_tie_inv"
                          }
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "query": {
                "bind_key": "hunter_targets",
                "val": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "memory": {
                        "key": "hunter_prey_inv"
                      }
                    }
                  }
                }
              }
            }
          ]
        },
        "else": {
          "query": {
            "bind_key": "hunter_targets",
            "val": {
              "memory": {
                "key": "hunter_nearest"
              }
            }
          }
        }
      }
    },
    {
      "select": {
        "bind_key": "hunter_step",
        "from": {
          "each_in": {
            "entity": "location",
            "at": {
              "each_in": {
                "entity": "location",
                "shortest_distance_eq": {
                  "to": {
                    "each_in": {
                      "entity": "location",
                      "at": {
                        "step": "subject"
                      }
                    }
                  },
                  "equals": {
                    "lit": 1
                  }
                }
              }
            },
            "in": {
              "connected_to": {
                "memory": {
                  "key": "hunter_targets"
                }
              }
            },
            "shortest_distance_eq": {
              "to": {
                "memory": {
                  "key": "hunter_targets"
                }
              },
              "equals": {
                "sub": [
                  {
                    "shortest_distance": {
                      "from": {
                        "each_in": {
                          "entity": "location",
                          "at": {
                            "step": "subject"
                          }
                        }
                      },
                      "to": {
                        "memory": {
                          "key": "hunter_targets"
                        }
                      }
                    }
                  },
                  {
                    "lit": 1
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
        "flow_id": "seq.effect.move",
        "env": {
          "move_kind": "move",
          "subject_kind": "enemy",
          "subject": {
            "step": "subject"
          },
          "destination": {
            "memory": {
              "key": "hunter_step"
            }
          }
        }
      }
    }
  ]
}
```

猎手只移动。condition 同时要求未横置、未交战、且当前地点调查员数为 0；同地停步因此不是候选过滤，当前地点有调查员则本条不开火。中间集合是查询：用 `Query` 求值已有 Val / `matching` 并绑定 `memory`，不写 `candidates`。只有最终一步地点写 `Candidates`。问询只落在该一步集上，再按既有确认规则绑定目的地，然后移动。

**查询**（中间集合。本段只写集合，不写 Ask、自动确认或 dry-run。这些步不是候选。）

1. 相关地点 `hunter_related`：若挂有指定目标 only 注册，取指定目标的地点；否则 `location_of(全体调查员)`。普通猎物不在本拍过滤。
2. 最近集 `hunter_nearest`：`matching` 地点 `in: hunter_related`，再 `nearest_by_path_from` 敌人当前地点。等距则全留。本拍仍不按目标调查员过滤。
3. 等距收窄，仅当 `count(hunter_nearest) > 1`：先取这些地点上的调查员 `hunter_tie_inv`；再按该敌人印刷猎物指令收窄为 `hunter_prey_inv`（`prey_redirect` 只读等距子集上的猎物指令；无匹配或无猎物则保留该子集）；再取这些调查员的地点为 `hunter_targets`。最近相关地点恰一处时跳过本拍，`hunter_targets` 即 `hunter_nearest`。普通猎物只在这一拍平手时读取。本条不写 `prey_only_legal`。
4. 若该敌人挂有指定目标 only 注册，移动读取该指令：相关调查员只取指定目标，视为场上只有该调查员。指令自己不开时点。

**候选**（仅最终一步目的地。）

5. 一步过滤 `hunter_step`：`at: connecting_to(当前地点)`，`in: connected_to(hunter_targets)`，且 `shortest_distance_eq` 的 `equals` = `sub(shortest_distance(当前 → hunter_targets), 1)`。`hunter_targets` 为集合时：成员来自最近集或其等距收窄，相对敌人当前地点等距。`connected_to(hunter_targets)` 取各地点联通集之并。`shortest_distance` 的 `to` 为集合时按成员分别求值；因成员等距，`sub` 读到的路长与到任一成员相同。`shortest_distance_eq` 在 `to` 为集合时，候选对集合中至少一处满足等值即保留，故一步集为朝这些地点的一步之并。收窄后只剩一处时，三条件与巡逻一步同形。

所得最终集合即 `hunter_step`。不把问询写进查询或该 filter，也不用两次 Ask 补计算。

**问询**（最终一步集算出之后。本段不另译猎手专用 Ask 树。）

既有确认只作用于最终 `hunter_step`：Ask 只因可能存在多目标；零候选 dry-run 失败；恰一候选自动确认。中间集合 `hunter_related` / `hunter_nearest` / `hunter_tie_inv` / `hunter_prey_inv` / `hunter_targets` 由 `Query` 绑定，不确认、不询问。不写 `hunter:target`，不把目标地点 Ask 与一步 Ask 嵌套，也不按唯一/多目标拆猎手自己的问询支。猎物收窄后仍有多处相关地点时，纸面由队长决定朝向；该选择随多目的地确认发生，不先确认相关地点。确认后 `hunter_step` 为已绑定的一步地点。上列 AbilitySpec 先写查询，再写唯一的一步 `Candidates`，再写 `seq.effect.move`，目的地读确认后的 `hunter_step`。

同锚上本条先于巡逻。地点图算子闭集见 [fp-location-graph-operators.md](fp-location-graph-operators.md)。卡面阻挡是否使该敌人不移动、不在场地点是否入图、无路时 `shortest_distance` 的数值，均未写入本 JSON（开放项）。

---

## Patrol · 巡逻

**EN**

> Patrol is a keyword ability.  
> At the start of the enemy phase, each ready, unengaged enemy with the patrol keyword moves to a connecting location along the shortest path toward the designated target, indicated in the parentheses after the patrol keyword.  
> If there are multiple locations that qualify as the designated target, the lead investigator chooses which target the enemy patrols toward.  
> If the designated target is not a location, that target’s location indicates the target.  
> If an enemy with the patrol keyword would move as a result of the patrol keyword, but is already at its target location, it does not move.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `patrol:arm` | 进场注册：敌人 3.2 开火 `patrol:move` | 进场 after |
| `patrol:move` | 3.2 向指定目标移 1 步 | `seq.enemy` 同时拍 `at` |

括号指定目标是本条移动体内的指令读取，不另开能力。

### patrol:arm · 进场注册 3.2 开火

**EN**

> （索引展开）进场后武装 3.2 巡逻移动；离场卸下。

```json
{
  "ability_id": "patrol:arm",
  "ability_kind": "keyword",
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
            "lit": "enemy"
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
        "listener_fire": {
          "flow_id": "seq.enemy",
          "step": "hunter_move",
          "slot": "simultaneous",
          "timing_word": "at"
        },
        "fires": "patrol:move"
      }
    }
  ]
}
```

### patrol:move · 3.2 移动

**EN**

> At the start of the enemy phase, each ready, unengaged enemy with the patrol keyword moves to a connecting location along the shortest path toward the designated target, indicated in the parentheses after the patrol keyword.  
> If there are multiple locations that qualify as the designated target, the lead investigator chooses which target the enemy patrols toward.  
> If the designated target is not a location (and is instead another game element such as an enemy or story asset), that target’s location indicates the target of the patrol keyword’s resolution.  
> If an enemy with the patrol keyword would be compelled to move toward a target but is blocked by a card ability, that enemy does not move.  
> If an enemy with the patrol keyword would move as a result of the patrol keyword, but is already at its target location (or the location of its target), it does not move.

```json
{
  "ability_id": "patrol:move",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "hunter_move",
    "slot": "simultaneous",
    "timing_word": "at"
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
              "field": "exhausted"
            }
          },
          {
            "lit": false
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
              "field": "engaged"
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
      "select": {
        "bind_key": "patrol_target",
        "from": {
          "each_in": {
            "entity": "location",
            "designated_patrol_target": {
              "of": {
                "step": "subject"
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
              "each_in": {
                "entity": "location",
                "at": {
                  "step": "subject"
                }
              }
            },
            {
              "memory": {
                "key": "patrol_target"
              }
            }
          ]
        },
        "then": {
          "pass": null
        },
        "else": {
          "seq": [
            {
              "select": {
                "bind_key": "patrol_step",
                "from": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "each_in": {
                        "entity": "location",
                        "shortest_distance_eq": {
                          "to": {
                            "each_in": {
                              "entity": "location",
                              "at": {
                                "step": "subject"
                              }
                            }
                          },
                          "equals": {
                            "lit": 1
                          }
                        }
                      }
                    },
                    "in": {
                      "connected_to": {
                        "memory": {
                          "key": "patrol_target"
                        }
                      }
                    },
                    "shortest_distance_eq": {
                      "to": {
                        "memory": {
                          "key": "patrol_target"
                        }
                      },
                      "equals": {
                        "sub": [
                          {
                            "shortest_distance": {
                              "from": {
                                "each_in": {
                                  "entity": "location",
                                  "at": {
                                    "step": "subject"
                                  }
                                }
                              },
                              "to": {
                                "memory": {
                                  "key": "patrol_target"
                                }
                              }
                            }
                          },
                          {
                            "lit": 1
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
                "flow_id": "seq.effect.move",
                "env": {
                  "move_kind": "move",
                  "subject_kind": "enemy",
                  "subject": {
                    "step": "subject"
                  },
                  "destination": {
                    "memory": {
                      "key": "patrol_step"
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

候选与问询分开。先写指定目标候选：`designated_patrol_target` 读括号指令；非地点目标取其地点。确认走既有规则：Ask 只因可能多目标；零候选 dry-run 失败；恰一自动确认并绑定 `patrol_target`。不按恰一/多目标拆两支 Ask，也不写 `unique`。已在目标地点则不移动。一步目的地另写候选：`at: connecting_to(当前地点)`，`in: connected_to(已选目标)`，且 `shortest_distance_eq` 的 `equals` = `sub(shortest_distance(当前 → 已选目标), 1)`。目标与当前地点不联通则无合法一步，不移动。卡面阻挡、目标不在场、无路距离值见 [fp-location-graph-operators.md](fp-location-graph-operators.md) 开放项。

---

## Surge · 涌动

**EN**

> Surge is a keyword ability.  
> After an investigator draws and resolves an encounter card that has the surge keyword, that investigator must draw and resolve another encounter card.  
> If an investigator draws a card with the surge keyword during setup, the surge keyword still resolves.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `surge:arm` | 抽出/入手时注册：本张 `seq.enter_hand` after 开火 `surge:redraw` | `seq.enter_hand` 同时拍 `when` |
| `surge:redraw` | 本张遭遇牌结算完毕后，以 `step.investigator` 再抽 1 张遭遇牌 | `seq.enter_hand` after |

### surge:arm · 抽出注册延时再抽

**EN**

> （索引展开）抽出后本条抽取绑定延时再抽，开火后卸下。

```json
{
  "ability_id": "surge:arm",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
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
      "register": {
        "lifetime": "until_fired",
        "bearer": {
          "step": "subject"
        },
        "listener_fire": {
          "flow_id": "seq.enter_hand",
          "slot": "after",
          "timing_word": "after"
        },
        "fires": "surge:redraw"
      }
    }
  ]
}
```

### surge:redraw · 结算后再抽

**EN**

> After an investigator draws and resolves an encounter card that has the surge keyword, that investigator must draw and resolve another encounter card.

`seq.draw` 按张运行具名步 `draw_card` 并调用 `seq.enter_hand`。本条订 `on seq.enter_hand after`。当前牌已在这次单张入手/显现里完成结算。本条以 `step.investigator` 再抽下一张遭遇。若下一张也有涌动，由那张自己的 `seq.enter_hand after` 再抽。

```json
{
  "ability_id": "surge:redraw",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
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
          "investigator": {
            "step": "investigator"
          },
          "source": "encounter_deck"
        }
      }
    }
  ]
}
```

另开一条抽取。设置期间抽出的涌动同样开火。

---

## Peril · 险境

**EN**

> Peril is a keyword ability.  
> While an investigator is resolving an encounter card with the peril keyword, they cannot confer with the other players. Other players cannot play cards, trigger abilities, or commit cards to that investigator’s skill test(s) while the peril encounter card is being resolved.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `peril:forbid_play` | 其他玩家不能打出（`except: step.investigator`） | `seq.enter_hand` 同时拍 `when`，显现前注册 |
| `peril:forbid_trigger` | 其他玩家不能触发能力 | 同上 |
| `peril:forbid_commit` | 其他玩家不能投入该调查员的检定 | 同上 |
| `peril:unregister` | 本张结算完毕卸限制 | `seq.enter_hand` after，遭遇类型牌 |

协商是桌谈，不落 IR。三条禁令分别注册，抽取者除外。

### peril:forbid_play · 禁其他玩家打出

**EN**

> Other players cannot play cards … while the peril encounter card is being resolved.

```json
{
  "ability_id": "peril:forbid_play",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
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
      "register": {
        "restriction": "forbid_play",
        "lifetime": "while_drawn_card_resolving",
        "except": {
          "step": "investigator"
        },
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

### peril:forbid_trigger · 禁其他玩家触发

**EN**

> Other players cannot … trigger abilities … while the peril encounter card is being resolved.

```json
{
  "ability_id": "peril:forbid_trigger",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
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
      "register": {
        "restriction": "forbid_trigger",
        "lifetime": "while_drawn_card_resolving",
        "except": {
          "step": "investigator"
        },
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

### peril:forbid_commit · 禁其他玩家投入

**EN**

> Other players cannot … commit cards to that investigator’s skill test(s) while the peril encounter card is being resolved.

```json
{
  "ability_id": "peril:forbid_commit",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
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
      "register": {
        "restriction": "forbid_commit_to_test",
        "lifetime": "while_drawn_card_resolving",
        "except": {
          "step": "investigator"
        },
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

### peril:unregister · 结算完毕卸限制

**EN**

> … while the peril encounter card is being resolved.

```json
{
  "ability_id": "peril:unregister",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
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
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "unregister": {
        "lifetime": "while_drawn_card_resolving",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

不跨涌动。涌动再抽是新指令。

---

## Hidden · 隐秘

**EN**

> Hidden is a keyword ability.  
> Hidden cards have Revelation abilities that secretly add them to an investigator’s hand. This should be done without revealing that card or its text to the other investigators. While a hidden card is in an investigator’s hand, they treat it as if it were in their threat area. Its constant abilities are active, and abilities on it can be triggered, but only by that investigator.  
> A hidden card counts toward an investigator’s maximum hand size, but it cannot be discarded from hand by any means except those described on the card.  
> When discarded, hidden cards are placed in the encounter discard pile.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `hidden:skip_public_reveal` | 抽出/入手时跳过公开揭示 | `seq.enter_hand` 同时拍 `when` |
| `hidden:secret_revelation` | 无印刷显现时在入手发起隐秘自带显现 | `seq.enter_hand` 同时拍 `when` |
| `hidden:secret_enter_hand` | 隐秘显现结算时秘密入手 | `on seq.perform resolve`（由 `seq.perform` 的 `resolve_effects` 结算） |
| `hidden:as_if_threat` | 手牌中视为在威胁区 | 入手后注册 |
| `hidden:bearer_only` | 常时生效；仅持有者可触发 | 入手后注册 |
| `hidden:forbid_leave_hand` | 非卡面途径不得离手 | 入手后注册 |
| `hidden:skip_g4` | 不走默认诡计弃置 / 生成 | `seq.enter_hand` 同时拍 `when` 注册改道 |
| `hidden:discard_to_encounter` | 弃置进入遭遇弃牌堆 | 合法离手 after |

暴露→生成属卡面正文，不归本关键词。

### hidden:skip_public_reveal · 跳过公开揭示

**EN**

> This should be done without revealing that card or its text to the other investigators.

```json
{
  "ability_id": "hidden:skip_public_reveal",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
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
      "register": {
        "divert": "skip_public_reveal",
        "lifetime": "while_drawn_card_resolving",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

### hidden:secret_revelation · 秘密显现入手

`has_revelation` 只读印刷显现。隐秘自带的这条显现不是印刷显现。框架 `ENTER_HAND` 只对印刷显现调用发起。没有印刷显现时，本条在 `on seq.enter_hand when` 发起这条隐秘显现，走 `seq.initiation`，并带上这次入手的 `step.investigator`。已有印刷显现时本条不发起，避免与框架各发起一次。发起读 gate 与 `limit`，不直接 `seq.perform`。游戏设置期间显现发起由 `forbid_revelation` 拦住。

**EN**

> Hidden cards have Revelation abilities that secretly add them to an investigator’s hand.

```json
{
  "ability_id": "hidden:secret_revelation",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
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
        "lit": false
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.initiation",
        "env": {
          "card": {
            "step": "subject"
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
```

### hidden:secret_enter_hand · 秘密入手

这条是隐秘自带显现的结算体。发起成功后由 `seq.perform` 的 `resolve_effects` 结算。隐秘显现的效果就是秘密入手，本条写出这次入手。不在入手 resolve 移牌。牌面不向其他调查员公开，由 `hidden:skip_public_reveal` 处理。

**EN**

> … secretly add them to an investigator’s hand.

```json
{
  "ability_id": "hidden:secret_enter_hand",
  "ability_kind": "revelation",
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
      "move_card": {
        "card": {
          "step": "card"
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
  ]
}
```

### hidden:as_if_threat · 视为在威胁区

**EN**

> While a hidden card is in an investigator’s hand, they treat it as if it were in their threat area.

```json
{
  "ability_id": "hidden:as_if_threat",
  "ability_kind": "keyword",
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
      {
        "lit": "hand"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "proposition": "as_if_threat_area",
        "lifetime": "while_hidden_in_hand",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

不改真实 Placement。权威位置仍是手牌。

### hidden:bearer_only · 仅持有者可触发

**EN**

> Its constant abilities are active, and abilities on it can be triggered, but only by that investigator.

```json
{
  "ability_id": "hidden:bearer_only",
  "ability_kind": "keyword",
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
      {
        "lit": "hand"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "restriction": "abilities_bearer_only",
        "lifetime": "while_hidden_in_hand",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

### hidden:forbid_leave_hand · 禁非卡面离手

**EN**

> A hidden card counts toward an investigator’s maximum hand size, but it cannot be discarded from hand by any means except those described on the card.

```json
{
  "ability_id": "hidden:forbid_leave_hand",
  "ability_kind": "keyword",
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
      {
        "lit": "hand"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "restriction": "forbid_leave_hand",
        "lifetime": "while_hidden_in_hand",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

计入上限不另开效果。卡面自写离手路径合法。淘汰清手另案。

### hidden:skip_g4 · 跳过默认 G4

**EN**

> （索引展开）隐秘入手后，遭遇类型收束不把该牌按默认诡计弃置或敌人生成。

```json
{
  "ability_id": "hidden:skip_g4",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enter_hand",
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
      "register": {
        "divert": "skip_default_g4",
        "lifetime": "while_drawn_card_resolving",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

### hidden:discard_to_encounter · 弃置进遭遇弃牌堆

**EN**

> When discarded, hidden cards are placed in the encounter discard pile.

```json
{
  "ability_id": "hidden:discard_to_encounter",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.effect.discard_card",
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
        "to": "encounter_discard"
      }
    }
  ]
}
```

---

## Aloof · 冷漠

**EN**

> Aloof is a keyword ability.  
> An enemy with the aloof keyword does not automatically engage investigators at its location.  
> When an aloof enemy spawns, it spawns unengaged.  
> An investigator may use an engage action or a card ability to engage an aloof enemy.  
> An investigator cannot attack an aloof enemy while that enemy is not engaged with an investigator.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `aloof:spawn_unengaged` | 生成时未交战，落在地点 | 生成 simultaneous `when` 注册 |
| `aloof:suppress_auto_engage` | 不自动接战 | 进场 after 注册 |
| `aloof:forbid_attack_unengaged` | 未交战不可被攻击 | 进场 after 注册 |

接战行动 / 卡面效果接战仍走 `seq.engage` `mode=effect`，本关键词不禁止。

### aloof:spawn_unengaged · 生成未交战

**EN**

> When an aloof enemy spawns, it spawns unengaged.

```json
{
  "ability_id": "aloof:spawn_unengaged",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.encounter.spawn",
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
      "register": {
        "divert": "spawn_unengaged",
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

生成手续读 `proj(subject, spawn_unengaged)`，把敌人放到抽取者地点且不写 Engagement。改道定义见 schema §5.1.1。

### aloof:suppress_auto_engage · 禁自动接战

**EN**

> An enemy with the aloof keyword does not automatically engage investigators at its location.

```json
{
  "ability_id": "aloof:suppress_auto_engage",
  "ability_kind": "keyword",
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
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "restriction": "suppress_auto_engage",
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

自动接战读本条注册，不读关键词名。

### aloof:forbid_attack_unengaged · 未交战不可攻击

**EN**

> An investigator cannot attack an aloof enemy while that enemy is not engaged with an investigator.

```json
{
  "ability_id": "aloof:forbid_attack_unengaged",
  "ability_kind": "keyword",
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
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "restriction": "forbid_attack_unengaged",
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

---

## Massive · 庞大

**EN**

> Massive is a keyword ability.  
> A ready enemy with the massive keyword is considered to be engaged with each investigator at its current location.  
> An exhausted enemy with the massive keyword is not considered to be engaged with any investigators.  
> An enemy with the massive keyword cannot be placed in an investigator’s threat area.  
> When an enemy with the massive keyword attacks during the enemy phase, resolve an attack against each investigator it is engaged with, one investigator at a time, in an order chosen by the lead investigator. The enemy with the massive keyword does not exhaust until each attack has been resolved.  
> If an attacking enemy with the massive keyword is exhausted before it has resolved all of its attacks, the remaining attacks are not initiated.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `massive:spawn_at_location` | 生成时落在地点、未交战 | 生成 simultaneous `when` 注册 |
| `massive:virtual_engage` | 未横置时与同地点全体虚拟交战；横置则不交战 | 进场 after 注册 |
| `massive:no_threat_area` | 永不进入威胁区 | 进场 after 注册 |
| `massive:phase_attacks` | 3.3 对每位交战调查员各攻击一次，队长排序 | `seq.enemy` resolve |
| `massive:exhaust_after_all` | 全部攻击完成后才横置；中途横置则剩余不发起 | `seq.enemy` after |

### massive:spawn_at_location · 生成落地点

**EN**

> When an investigator encounters an aloof or massive enemy, the enemy is placed at that investigator’s location (rather than in their threat area).

```json
{
  "ability_id": "massive:spawn_at_location",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.encounter.spawn",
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
      "register": {
        "divert": "spawn_unengaged",
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

### massive:virtual_engage · 虚拟交战

**EN**

> A ready enemy with the massive keyword is considered to be engaged with each investigator at its current location. An exhausted enemy with the massive keyword is not considered to be engaged with any investigators.

```json
{
  "ability_id": "massive:virtual_engage",
  "ability_kind": "keyword",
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
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "proposition": "massive_virtual_engage",
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

查询命题，不写威胁区 Engagement。

### massive:no_threat_area · 不进威胁区

**EN**

> An enemy with the massive keyword cannot be placed in an investigator’s threat area.

```json
{
  "ability_id": "massive:no_threat_area",
  "ability_kind": "keyword",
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
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "restriction": "forbid_threat_area",
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        }
      }
    }
  ]
}
```

### massive:phase_attacks · 3.3 逐人攻击

**EN**

> When an enemy with the massive keyword attacks during the enemy phase, resolve an attack against each investigator it is engaged with, one investigator at a time, in an order chosen by the lead investigator.

```json
{
  "ability_id": "massive:phase_attacks",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "engaged_attacks",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "proj": {
          "of": {
            "step": "subject"
          },
          "field": "exhausted"
        }
      },
      {
        "lit": false
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "repeat": {
        "over": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "step": "subject"
                }
              }
            }
          }
        },
        "bind_key": "massive_target",
        "body": [
          {
            "flow": {
              "flow_id": "seq.enemy.attack",
              "env": {
                "attack_kind": "phase",
                "enemy": {
                  "step": "subject"
                },
                "investigator": {
                  "memory": {
                    "key": "massive_target"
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

### massive:exhaust_after_all · 全部攻击后横置

**EN**

> The enemy with the massive keyword does not exhaust until each attack has been resolved.

```json
{
  "ability_id": "massive:exhaust_after_all",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "engaged_attacks",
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
          "field": "exhausted"
        }
      },
      {
        "lit": false
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "step": "subject"
          }
        }
      }
    }
  ]
}
```

中途被横置则剩余攻击不发起。

---

## Retaliate · 反击

**EN**

> Retaliate is a keyword ability.  
> Each time an investigator fails a skill test while attacking a ready enemy with the retaliate keyword, after applying all results for that skill test, that enemy performs an attack against the attacking investigator. An enemy does not exhaust after performing a retaliate attack.  
> This attack occurs whether or not the enemy is engaged with the attacking investigator.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `retaliate:arm` | 进场注册：ST.7 after 开火 `retaliate:attack` | 进场 after |
| `retaliate:attack` | 攻击检定失败且应用检定结果完毕后攻击，不横置 | `(seq.skill_test, step: apply_results, after)` |

### retaliate:arm · 进场注册 ST.7 开火

**EN**

> （索引展开）进场后武装反击开火；离场卸下。

```json
{
  "ability_id": "retaliate:arm",
  "ability_kind": "keyword",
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
            "lit": "enemy"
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
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "slot": "after",
          "timing_word": "after",
          "step": "apply_results"
        },
        "fires": "retaliate:attack"
      }
    }
  ]
}
```

### retaliate:attack · ST.7 后反击

**EN**

> Each time an investigator fails a skill test while attacking a ready enemy with the retaliate keyword, after applying all results for that skill test, that enemy performs an attack against the attacking investigator. An enemy does not exhaust after performing a retaliate attack.

```json
{
  "ability_id": "retaliate:attack",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "test_kind": "attack"
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "enemy"
              },
              "field": "exhausted"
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
      "flow": {
        "flow_id": "seq.enemy.attack",
        "env": {
          "attack_kind": "retaliate",
          "enemy": {
            "step": "enemy"
          },
          "investigator": "performing",
          "exhaust_after": false
        }
      }
    }
  ]
}
```

失败转嫁仍在 ST.7 体内。

---

## Alert · 警戒

**EN**

> Alert is a keyword ability.  
> Each time an investigator fails a skill test while attempting to evade a ready enemy with the alert keyword, after applying all results for that skill test, that enemy performs an attack against the evading investigator. An enemy does not exhaust after performing an alert attack.  
> This attack occurs whether or not the enemy is engaged with the evading investigator, but does not occur if the enemy is exhausted.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `alert:arm` | 进场注册：ST.7 after 开火 `alert:attack` | 进场 after |
| `alert:attack` | 躲避尝试失败且应用检定结果完毕后攻击，不横置 | `(seq.skill_test, step: apply_results, after)` |

### alert:arm · 进场注册 ST.7 开火

**EN**

> （索引展开）进场后武装警戒开火；离场卸下。

```json
{
  "ability_id": "alert:arm",
  "ability_kind": "keyword",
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
            "lit": "enemy"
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
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "slot": "after",
          "timing_word": "after",
          "step": "apply_results"
        },
        "fires": "alert:attack"
      }
    }
  ]
}
```

### alert:attack · ST.7 后警戒攻击

**EN**

> Each time an investigator fails a skill test while attempting to evade a ready enemy with the alert keyword, after applying all results for that skill test, that enemy performs an attack against the evading investigator.

```json
{
  "ability_id": "alert:attack",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "test_kind": "evasion_attempt"
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "enemy"
              },
              "field": "exhausted"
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
      "flow": {
        "flow_id": "seq.enemy.attack",
        "env": {
          "attack_kind": "alert",
          "enemy": {
            "step": "enemy"
          },
          "investigator": "performing",
          "exhaust_after": false
        }
      }
    }
  ]
}
```

---

## Elusive · 飘忽

**EN**

> Elusive is a keyword ability.  
> If a ready enemy with the elusive keyword attacks or is attacked, after that attack resolves, that enemy immediately disengages from all investigators, moves to a connecting location (with no investigators if able), and exhausts.  
> This effect occurs whether or not the enemy was engaged with the attacking investigator.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `elusive:arm` | 进场注册：攻击 after 开火 `elusive:flee` | 进场 after |
| `elusive:flee` | 攻击 resolve 后脱离、移动、横置 | `seq.enemy.attack` after |

借机攻击也是敌人攻击。

### elusive:arm · 进场注册攻击后开火

**EN**

> （索引展开）进场后武装攻击后离开；离场卸下。

```json
{
  "ability_id": "elusive:arm",
  "ability_kind": "keyword",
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
            "lit": "enemy"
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
        "listener_fire": {
          "flow_id": "seq.enemy.attack",
          "slot": "after",
          "timing_word": "after"
        },
        "fires": "elusive:flee"
      }
    }
  ]
}
```

### elusive:flee · 攻击后离开

**EN**

> If a ready enemy with the elusive keyword attacks or is attacked, after that attack resolves, that enemy immediately disengages from all investigators, moves to a connecting location (with no investigators if able), and exhausts.

```json
{
  "ability_id": "elusive:flee",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enemy.attack",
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
          "field": "exhausted"
        }
      },
      {
        "lit": false
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "group": [
            {
              "select": {
                "bind_key": "flee_location",
                "from": {
                  "each_in": {
                    "entity": "location",
                    "shortest_distance_eq": {
                      "to": {
                        "each_in": {
                          "entity": "location",
                          "at": {
                            "step": "subject"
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
                  "subject_kind": "enemy",
                  "subject": {
                    "step": "subject"
                  },
                  "destination": {
                    "memory": {
                      "key": "flee_location"
                    }
                  },
                  "disengage_all": true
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

能选无调查员的连接地点则优先该候选。

---

## Doomed · 毁灭

**EN**

> Doomed is a keyword ability.  
> When an enemy with the doomed keyword is defeated (either by an investigator or a scenario effect), place 1 doom on the current agenda. This effect can cause the current agenda to advance.  
> An effect that “discards” an enemy is not considered to defeat that enemy and does not trigger the doomed keyword.

**能力组**

| ability_id | 条款 | 何时 |
|---|---|---|
| `doomed:arm` | 进场注册：击败 when 开火 `doomed:place_doom` | 进场 after |
| `doomed:place_doom` | 击败时放置毁灭 Then 推进 | `seq.effect.defeat` 同时拍 `when` |

### doomed:arm · 进场注册击败开火

**EN**

> （索引展开）进场后武装击败时放置毁灭；离场卸下。

```json
{
  "ability_id": "doomed:arm",
  "ability_kind": "keyword",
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
            "lit": "enemy"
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
        "listener_fire": {
          "flow_id": "seq.effect.defeat",
          "slot": "simultaneous",
          "timing_word": "when"
        },
        "fires": "doomed:place_doom"
      }
    }
  ]
}
```

### doomed:place_doom · 击败时放置毁灭

**EN**

> When an enemy with the doomed keyword is defeated, place 1 doom on the current agenda. This effect can cause the current agenda to advance.

```json
{
  "ability_id": "doomed:place_doom",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "simultaneous",
    "timing_word": "when"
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
      "then": {
        "before": {
          "transfer_marker": {
            "kind": "doom",
            "amount": 1,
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
}
```

弃置不是击败。放置失败不推进。

---

## 指令（已移出关键词）

猎物（Prey）与指定目标 only 已移到 [fp-instruction-translation.md](fp-instruction-translation.md)。本文件不再把它们编进关键词能力组。
