# Revised Core · AbilitySpecIr 原文对照

> 生成日期：2026-12-23  ·  数据源：`data/arkhamdb/imported/{rcore,core_encounter}.json`
>
> 仅列出 **已有** `ability_spec_ir` 的卡；本表跟随 PR [#198](https://github.com/BlastMasterCreeper/arkhamhorror/pull/198) 分支转译进度。
> 活预览（每批同步）：[`docs/fp/fp-rcore-translation-preview.md`](../fp/fp-rcore-translation-preview.md)
> 计划：[`docs/fp/fp-notz-translation-plan.md`](../fp/fp-notz-translation-plan.md)

**已镜像卡数**：178（rcore 110 + encounter 68）

## 索引

| pack | id | 名 | 原码 | abilities |
|---|---|---|---|---:|
| rcore | **01501** | Roland Banks | 01001 | 2 |
| rcore | **01502** | Daisy Walker | 01002 | 2 |
| rcore | **01503** | "Skids" O'Toole | 01003 | 2 |
| rcore | **01504** | Agnes Baker | 01004 | 2 |
| rcore | **01505** | Wendy Adams | 01005 | 2 |
| rcore | **01506** | Roland's .38 Special | 01006 | 2 |
| rcore | **01507** | Cover Up | 01007 | 3 |
| rcore | **01509** | The Necronomicon | 01009 | 4 |
| rcore | **01510** | On the Lam | 01010 | 1 |
| rcore | **01511** | Hospital Debts | 01011 | 3 |
| rcore | **01512** | Heirloom of Hyperborea | 01012 | 1 |
| rcore | **01513** | Dark Memory | 01013 | 2 |
| rcore | **01514** | Wendy's Amulet | 01014 | 2 |
| rcore | **01515** | Abandoned and Alone | 01015 | 1 |
| rcore | **01516** | .45 Automatic | 01016 | 2 |
| rcore | **01517** | Physical Training | 01017 | 2 |
| rcore | **01518** | Beat Cop | 01018 | 2 |
| rcore | **01519** | First Aid | 01019 | 3 |
| rcore | **01520** | Machete | 01020 | 1 |
| rcore | **01521** | Guard Dog | 01021 | 1 |
| rcore | **01522** | Evidence! | 01022 | 1 |
| rcore | **01523** | Dodge | 01023 | 1 |
| rcore | **01524** | Dynamite Blast | 01024 | 1 |
| rcore | **01525** | Vicious Blow | 01025 | 1 |
| rcore | **01526** | Extra Ammunition | 01026 | 1 |
| rcore | **01527** | Police Badge | 01027 | 2 |
| rcore | **01528** | Beat Cop | 01028 | 2 |
| rcore | **01529** | Shotgun | 01029 | 2 |
| rcore | **01530** | Magnifying Glass | 01030 | 2 |
| rcore | **01531** | Old Book of Lore | 01031 | 1 |
| rcore | **01532** | Research Librarian | 01032 | 1 |
| rcore | **01533** | Dr. Milan Christopher | 01033 | 2 |
| rcore | **01534** | Hyperawareness | 01034 | 2 |
| rcore | **01535** | Medical Texts | 01035 | 1 |
| rcore | **01536** | Mind over Matter | 01036 | 1 |
| rcore | **01537** | Working a Hunch | 01037 | 1 |
| rcore | **01538** | Barricade | 01038 | 3 |
| rcore | **01539** | Deduction | 01039 | 1 |
| rcore | **01540** | Magnifying Glass | 01040 | 3 |
| rcore | **01541** | Disc of Itzamna | 01041 | 1 |
| rcore | **01542** | Encyclopedia | 01042 | 1 |
| rcore | **01543** | Cryptic Research | 01043 | 1 |
| rcore | **01544** | Switchblade | 01044 | 2 |
| rcore | **01545** | Burglary | 01045 | 1 |
| rcore | **01546** | Pickpocketing | 01046 | 1 |
| rcore | **01547** | .41 Derringer | 01047 | 2 |
| rcore | **01548** | Leo De Luca | 01048 | 1 |
| rcore | **01549** | Hard Knocks | 01049 | 2 |
| rcore | **01550** | Elusive | 01050 | 1 |
| rcore | **01551** | Backstab | 01051 | 1 |
| rcore | **01552** | Sneak Attack | 01052 | 1 |
| rcore | **01553** | Opportunist | 01053 | 2 |
| rcore | **01554** | Leo De Luca | 01054 | 1 |
| rcore | **01555** | Cat Burglar | 01055 | 2 |
| rcore | **01556** | Sure Gamble | 01056 | 1 |
| rcore | **01557** | Hot Streak | 01057 | 1 |
| rcore | **01558** | Forbidden Knowledge | 01058 | 3 |
| rcore | **01559** | Holy Rosary | 01059 | 1 |
| rcore | **01560** | Shrivelling | 01060 | 2 |
| rcore | **01561** | Scrying | 01061 | 2 |
| rcore | **01562** | Arcane Studies | 01062 | 2 |
| rcore | **01563** | Arcane Initiate | 01063 | 2 |
| rcore | **01564** | Drawn to the Flame | 01064 | 1 |
| rcore | **01565** | Ward of Protection | 01065 | 1 |
| rcore | **01566** | Blinding Light | 01066 | 1 |
| rcore | **01567** | Fearless | 01067 | 1 |
| rcore | **01568** | Mind Wipe | 01068 | 1 |
| rcore | **01569** | Blinding Light | 01069 | 1 |
| rcore | **01570** | Book of Shadows | 01070 | 1 |
| rcore | **01571** | Grotesque Statue | 01071 | 3 |
| rcore | **01573** | Scavenging | 01073 | 1 |
| rcore | **01574** | Baseball Bat | 01074 | 1 |
| rcore | **01575** | Rabbit's Foot | 01075 | 1 |
| rcore | **01576** | Stray Cat | 01076 | 1 |
| rcore | **01577** | Dig Deep | 01077 | 2 |
| rcore | **01578** | Cunning Distraction | 01078 | 1 |
| rcore | **01579** | "Look what I found!" | 01079 | 1 |
| rcore | **01580** | Lucky! | 01080 | 1 |
| rcore | **01581** | Survival Instinct | 01081 | 1 |
| rcore | **01582** | Aquinnah | 01082 | 1 |
| rcore | **01583** | Close Call | 01083 | 1 |
| rcore | **01584** | Lucky! | 01084 | 1 |
| rcore | **01585** | Will to Survive | 01085 | 1 |
| rcore | **01586** | Knife | 01086 | 2 |
| rcore | **01587** | Flashlight | 01087 | 2 |
| rcore | **01588** | Emergency Cache | 01088 | 1 |
| rcore | **01589** | Guts | 01089 | 2 |
| rcore | **01590** | Perception | 01090 | 2 |
| rcore | **01591** | Overpower | 01091 | 2 |
| rcore | **01592** | Manual Dexterity | 01092 | 2 |
| rcore | **01593** | Unexpected Courage | 01093 | 1 |
| rcore | **01596** | Amnesia | 01096 | 1 |
| rcore | **01597** | Paranoia | 01097 | 1 |
| rcore | **01598** | Haunted | 01098 | 3 |
| rcore | **01599** | Psychosis | 01099 | 3 |
| rcore | **01600** | Hypochondria | 01100 | 3 |
| rcore | **01601** | Mob Enforcer | 01101 | 1 |
| rcore | **01602** | Silver Twilight Acolyte | 01102 | 1 |
| rcore | **01603** | Stubborn Detective | 01103 | 1 |
| rcore | **01683** | First Aid | 03230 | 3 |
| rcore | **01684** | "I've had worse…" | 02261 | 1 |
| rcore | **01685** | Seeking Answers | 60227 | 1 |
| rcore | **01686** | Old Book of Lore | 06279 | 2 |
| rcore | **01687** | Lockpicks | 03031 | 3 |
| rcore | **01688** | .41 Derringer | 03234 | 2 |
| rcore | **01689** | Rite of Seeking | 51007 | 2 |
| rcore | **01690** | Scrying | 03236 | 2 |
| rcore | **01691** | Aquinnah | 02308 | 1 |
| rcore | **01692** | Eucatastrophe | 05324 | 1 |
| rcore | **01693** | Emergency Cache | 02194 | 1 |
| core_encounter | **01105** | What's Going On?! | — | 1 |
| core_encounter | **01106** | Rise of the Ghouls | — | 1 |
| core_encounter | **01107** | They're Getting Out! | — | 3 |
| core_encounter | **01108** | Trapped | — | 1 |
| core_encounter | **01109** | The Barrier | — | 1 |
| core_encounter | **01110** | What Have You Done? | — | 1 |
| core_encounter | **01113** | Attic | — | 1 |
| core_encounter | **01114** | Cellar | — | 1 |
| core_encounter | **01115** | Parlor | — | 1 |
| core_encounter | **01117** | Lita Chantler | — | 3 |
| core_encounter | **01121a** | Predator or Prey? | — | 1 |
| core_encounter | **01121b** | The Masked Hunter | — | 1 |
| core_encounter | **01122** | Time Is Running Short | — | 1 |
| core_encounter | **01123** | Uncovering the Conspiracy | — | 2 |
| core_encounter | **01124** | Your House | — | 1 |
| core_encounter | **01126** | Southside | — | 1 |
| core_encounter | **01127** | Southside | — | 1 |
| core_encounter | **01128** | St. Mary's Hospital | — | 1 |
| core_encounter | **01129** | Miskatonic University | — | 1 |
| core_encounter | **01130** | Downtown | — | 1 |
| core_encounter | **01131** | Downtown | — | 1 |
| core_encounter | **01132** | Easttown | — | 1 |
| core_encounter | **01133** | Graveyard | — | 1 |
| core_encounter | **01134** | Northside | — | 1 |
| core_encounter | **01135** | Hunting Shadow | — | 1 |
| core_encounter | **01136** | False Lead | — | 1 |
| core_encounter | **01137** | "Wolf-Man" Drew | — | 1 |
| core_encounter | **01138** | Herman Collins | — | 1 |
| core_encounter | **01139** | Peter Warren | — | 1 |
| core_encounter | **01140** | Victoria Devereux | — | 1 |
| core_encounter | **01141** | Ruth Turner | — | 1 |
| core_encounter | **01143** | The Arkham Woods | — | 1 |
| core_encounter | **01144** | The Ritual Begins | — | 2 |
| core_encounter | **01145** | Vengeance Awaits | — | 1 |
| core_encounter | **01146** | Investigating the Trail | — | 1 |
| core_encounter | **01147** | Into the Darkness | — | 1 |
| core_encounter | **01148** | Disrupting the Ritual | — | 2 |
| core_encounter | **01149** | Main Path | — | 1 |
| core_encounter | **01150** | Arkham Woods | — | 1 |
| core_encounter | **01151** | Arkham Woods | — | 1 |
| core_encounter | **01152** | Arkham Woods | — | 1 |
| core_encounter | **01153** | Arkham Woods | — | 1 |
| core_encounter | **01154** | Arkham Woods | — | 1 |
| core_encounter | **01155** | Arkham Woods | — | 1 |
| core_encounter | **01156** | Ritual Site | — | 1 |
| core_encounter | **01157** | Umôrdhoth | — | 2 |
| core_encounter | **01158** | Umôrdhoth's Wrath | — | 1 |
| core_encounter | **01162** | Grasping Hands | — | 1 |
| core_encounter | **01163** | Rotting Remains | — | 1 |
| core_encounter | **01164** | Frozen in Fear | — | 3 |
| core_encounter | **01165** | Dissonant Voices | — | 3 |
| core_encounter | **01166** | Ancient Evils | — | 1 |
| core_encounter | **01167** | Crypt Chill | — | 1 |
| core_encounter | **01168** | Obscuring Fog | — | 3 |
| core_encounter | **01169** | Acolyte | — | 1 |
| core_encounter | **01170** | Wizard of the Order | — | 1 |
| core_encounter | **01171** | Mysterious Chanting | — | 1 |
| core_encounter | **01172** | Hunting Nightgaunt | — | 1 |
| core_encounter | **01173** | On Wings of Darkness | — | 1 |
| core_encounter | **01174** | Locked Door | — | 3 |
| core_encounter | **01175** | Screeching Byakhee | — | 1 |
| core_encounter | **01176** | The Yellow Sign | — | 1 |
| core_encounter | **01177** | Yithian Observer | — | 1 |
| core_encounter | **01178** | Offer of Power | — | 1 |
| core_encounter | **01179** | Relentless Dark Young | — | 1 |
| core_encounter | **01180** | Goat Spawn | — | 1 |
| core_encounter | **01181** | Young Deep One | — | 1 |
| core_encounter | **01182** | Dreams of R'lyeh | — | 3 |

## 01501 · Roland Banks

原码 `01001` · pack `rcore`

**EN**

> [reaction] After you defeat an enemy: Discover 1 clue at your location. (Limit once per round.)
> [elder_sign] effect: +1 for each clue on your location.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Guardian cards ([guardian]) level 0-5, Seeker cards ([seeker]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): Roland's .38 Special, Cover Up, 1 random basic weakness.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.enemy.defeat",
      "slot": "after",
      "timing_word": "after"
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
    "limit": {
      "once_per": "round"
    },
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
  },
  {
    "ability_id": "elder_sign:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.skill_test.st_4_symbol",
      "slot": "resolve"
    },
    "condition": {
      "all": [
        {
          "performing_is": "controller"
        },
        {
          "eq": [
            {
              "step": "token_kind"
            },
            {
              "lit": "elder_sign"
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_value",
            "op": "add",
            "value": {
              "char": {
                "of": {
                  "location_of": {
                    "ref": "controller"
                  }
                },
                "name": "clues"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01502 · Daisy Walker

原码 `01002` · pack `rcore`

**EN**

> You may take an additional action during your turn, which can only be used on [[Tome]] [action] abilities.
> [elder_sign] effect: +0. If you succeed, draw 1 card for each [[Tome]] you control.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Seeker cards ([seeker]) level 0-5, Mystic cards ([mystic]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): Daisy’s Tote Bag, The Necronomicon <i>(John Dee Translation)</i>, 1 random basic weakness.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "additional_action",
            "op": "add",
            "value": 1,
            "restrict_trait": "Tome"
          }
        }
      }
    ]
  },
  {
    "ability_id": "elder_sign:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.skill_test.st_4_symbol",
      "slot": "resolve"
    },
    "condition": {
      "all": [
        {
          "performing_is": "controller"
        },
        {
          "eq": [
            {
              "step": "token_kind"
            },
            {
              "lit": "elder_sign"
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_value",
            "op": "add",
            "value": 0,
            "on_success_draw_per_trait": "Tome"
          }
        }
      }
    ]
  }
]
```

## 01503 · "Skids" O'Toole

原码 `01003` · pack `rcore`

**EN**

> [fast] During your turn, spend 2 resources: You may take an additional action this turn. (Limit once per turn.)
> [elder_sign] effect: +2. If you succeed, gain 2 resources.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Rogue cards ([rogue]) level 0-5, Guardian cards ([guardian]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): On the Lam, Hospital Debts, 1 random basic weakness.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
    "limit": {
      "once_per": "turn"
    },
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 2,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.gain_action",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  },
  {
    "ability_id": "elder_sign:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.skill_test.st_4_symbol",
      "slot": "resolve"
    },
    "condition": {
      "all": [
        {
          "performing_is": "controller"
        },
        {
          "eq": [
            {
              "step": "token_kind"
            },
            {
              "lit": "elder_sign"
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_value",
            "op": "add",
            "value": 2,
            "on_success_gain_resource": 2
          }
        }
      }
    ]
  }
]
```

## 01504 · Agnes Baker

原码 `01004` · pack `rcore`

**EN**

> [reaction] After 1 or more horror is placed on Agnes Baker: Deal 1 damage to an enemy at your location. (Limit once per phase.)
> [elder_sign] effect: +1 for each horror on Agnes Baker.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Mystic cards ([mystic]) level 0-5, Survivor cards ([survivor]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): Heirloom of Hyperborea, Dark Memory, 1 random basic weakness.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.effect.deal",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "includes": [
            {
              "step": "subjects"
            },
            {
              "ref": "controller"
            }
          ]
        },
        {
          "cmp": {
            "left": {
              "step": "horror"
            },
            "op": "gt",
            "right": {
              "lit": 0
            }
          }
        }
      ]
    },
    "limit": {
      "once_per": "phase"
    },
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01504:enemy",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "amount": 1,
                "target": "memory:picked_enemy",
                "kind": "damage"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "elder_sign:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.skill_test.st_4_symbol",
      "slot": "resolve"
    },
    "condition": {
      "all": [
        {
          "performing_is": "controller"
        },
        {
          "eq": [
            {
              "step": "token_kind"
            },
            {
              "lit": "elder_sign"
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_value",
            "op": "add",
            "value_bind": "horror"
          }
        }
      }
    ]
  }
]
```

## 01505 · Wendy Adams

原码 `01005` · pack `rcore`

**EN**

> [reaction] When you reveal a chaos token, choose and discard 1 card from your hand: Cancel that chaos token and return it to the bag. Reveal a new chaos token. (Limit once per test/ability.)
> [elder_sign] effect: +0. If Wendy's Amulet is in play, you automatically succeed instead.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Survivor cards ([survivor]) level 0-5, Rogue cards ([rogue]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): Wendy's Amulet, Abandoned and Alone, 1 random basic weakness.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.skill_test.st_3_reveal",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "performing_is": "controller"
    },
    "limit": {
      "once_per": "round"
    },
    "costs": [
      {
        "ask": {
          "ask_id": "01505:discard_hand",
          "kind": "target_entity",
          "bind_key": "discard_card",
          "candidates": {
            "filter": {
              "entity": "card",
              "zones": [
                "hand"
              ],
              "owned_by": {
                "ref": "controller"
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.effect.discard_card",
              "env": {
                "card": "memory:discard_card"
              }
            }
          }
        }
      }
    ],
    "effects": [
      {
        "and": {
          "left": {
            "flow": {
              "flow_id": "seq.interrupt.cancel",
              "env": {
                "target_kind": "chaos_token",
                "token": {
                  "step": "subject"
                }
              }
            }
          },
          "right": {
            "flow": {
              "flow_id": "seq.effect.return_chaos_token",
              "env": {
                "token": {
                  "step": "subject"
                }
              }
            }
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.reveal_chaos_token",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  },
  {
    "ability_id": "elder_sign:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.skill_test.st_4_symbol",
      "slot": "resolve"
    },
    "condition": {
      "all": [
        {
          "performing_is": "controller"
        },
        {
          "eq": [
            {
              "step": "token_kind"
            },
            {
              "lit": "elder_sign"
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
            "cmp": {
              "left": {
                "count": {
                  "set": {
                    "matching": {
                      "entity": "card",
                      "zones": [
                        "play"
                      ],
                      "card_code": "01514"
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
              "flow_id": "seq.effect.register",
              "env": {
                "bearer": "controller",
                "lifetime": "duration",
                "duration": "this_skill_test",
                "auto_succeed": "true"
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.register",
              "env": {
                "bearer": "controller",
                "lifetime": "duration",
                "duration": "this_skill_test",
                "stat": "skill_value",
                "op": "add",
                "value": 0
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01506 · Roland's .38 Special

原码 `01006` · pack `rcore`

**EN**

> Roland Banks deck only.
> Uses (4 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +1 [combat] for this attack (if there are 1 or more clues on your location, you get +3 [combat], instead). This attack deals +1 damage.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01506:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "if": {
                        "pred": {
                          "cmp": {
                            "left": {
                              "char": {
                                "of": {
                                  "location_of": {
                                    "ref": "controller"
                                  }
                                },
                                "name": "clues"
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
                            "flow_id": "seq.effect.register",
                            "env": {
                              "bearer": "controller",
                              "lifetime": "duration",
                              "duration": "this_skill_test",
                              "stat": "skill_combat",
                              "op": "add",
                              "value": 3
                            }
                          }
                        },
                        "else": {
                          "flow": {
                            "flow_id": "seq.effect.register",
                            "env": {
                              "bearer": "controller",
                              "lifetime": "duration",
                              "duration": "this_skill_test",
                              "stat": "skill_combat",
                              "op": "add",
                              "value": 1
                            }
                          }
                        }
                      }
                    },
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "plan_kind": "attack_damage",
                          "op": "add",
                          "value": 1,
                          "apply_mode": "consume_choose_one_leg"
                        }
                      }
                    }
                  ]
                },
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
                              "investigator": "controller",
                              "enemy": "memory:picked_enemy"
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
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "ammo",
            "amount": 4,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01507 · Cover Up

原码 `01007` · pack `rcore`

**EN**

> <b>Revelation</b> - Put Cover Up into play in your threat area, with 3 clues on it.
> [reaction] When you would discover 1 or more clues at your location: Discard that many clues from Cover Up instead.
> <b>Forced</b> - When the game ends, if there are any clues on Cover Up: You suffer 1 mental trauma.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "controller"
              }
            }
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "clue",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.effect.discover_clue",
      "slot": "simultaneous",
      "timing_word": "would"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "actor"
            },
            {
              "ref": "controller"
            }
          ]
        },
        {
          "eq": [
            {
              "step": "location"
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
          "flow_id": "seq.replace.instead",
          "env": {
            "target_kind": "discover_clue",
            "sequence": "current",
            "replacement": "seq.effect.remove_token",
            "token": "clue",
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.scenario.resolution",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "cmp": {
        "left": {
          "char": {
            "of": {
              "ref": "source"
            },
            "name": "clues"
          }
        },
        "op": "ge",
        "right": {
          "lit": 1
        }
      }
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.suffer_trauma",
          "env": {
            "kind": "mental",
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01509 · The Necronomicon

原码 `01009` · pack `rcore`

**EN**

> <b>Revelation</b> - Put The Necronomicon into play in your threat area, with 3 horror on it. It cannot leave play while it has 1 or more horror on it.
> Treat each [elder_sign] you reveal on a chaos token as a [auto_fail].
> [action]: Move 1 horror from The Necronomicon to Daisy Walker. Then, if The Necronomicon has no horror on it, discard it.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "controller"
              }
            }
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "horror",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "treat_token": "elder_sign",
            "as_token": "auto_fail"
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:1",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "cmp": {
        "left": {
          "char": {
            "of": {
              "ref": "source"
            },
            "name": "horror"
          }
        },
        "op": "ge",
        "right": {
          "lit": 1
        }
      }
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "forbid_intent": "leave_play"
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
            "flow": {
              "flow_id": "seq.effect.move_token",
              "env": {
                "token": "horror",
                "amount": 1,
                "from": {
                  "ref": "source"
                },
                "to": {
                  "ref": "controller"
                }
              }
            }
          },
          "then": {
            "if": {
              "pred": {
                "eq": [
                  {
                    "char": {
                      "of": {
                        "ref": "source"
                      },
                      "name": "horror"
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
                      "ref": "source"
                    }
                  }
                }
              },
              "else": "empty"
            }
          }
        }
      }
    ]
  }
]
```

## 01510 · On the Lam

原码 `01010` · pack `rcore`

**EN**

> "Skids" O'Toole deck only.
> Fast. Play after your turn begins.
> Until the end of the round, non-[[Elite]] enemies cannot attack you.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.turn.begin",
      "slot": "after",
      "timing_word": "after"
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
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "end_of_round",
            "forbid_intent": "enemy_attack",
            "exclude_trait": "Elite"
          }
        }
      }
    ]
  }
]
```

## 01511 · Hospital Debts

原码 `01011` · pack `rcore`

**EN**

> <b>Revelation</b> - Put Hospital Debts into play in your threat area.
> [fast]: Move 1 resource from your resource pool to Hospital Debts. (Limit twice per round.)
> <b>Forced</b> - When the game ends, if Hospital Debts has fewer than 6 resources on it: You earn 2 fewer experience for this scenario.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": {
      "per": "round",
      "n": 2
    },
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.move_token",
          "env": {
            "token": "resource",
            "amount": 1,
            "from": {
              "ref": "controller"
            },
            "to": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.scenario.resolution",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "cmp": {
        "left": {
          "char": {
            "of": {
              "ref": "source"
            },
            "name": "resources"
          }
        },
        "op": "lt",
        "right": {
          "lit": 6
        }
      }
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.modify_xp",
          "env": {
            "amount": -2,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01512 · Heirloom of Hyperborea

原码 `01012` · pack `rcore`

**EN**

> Agnes Baker deck only.
> [reaction] After you play a [[Spell]] card: Draw 1 card.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.play_card",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "actor"
            },
            {
              "ref": "controller"
            }
          ]
        },
        {
          "includes": [
            {
              "proj": {
                "of": {
                  "step": "subject"
                },
                "field": "traits"
              }
            },
            {
              "lit": "Spell"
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
            "flow": {
              "flow_id": "seq.effect.place_doom",
              "env": {
                "amount": 1,
                "target": "current_agenda"
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.agenda.advance",
              "env": {}
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "active_zone": "hand",
    "hook": {
      "flow_id": "seq.turn.end",
      "slot": "simultaneous",
      "timing_word": "if"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "zone_of": {
                "ref": "source"
              }
            },
            {
              "lit": "hand"
            }
          ]
        },
        {
          "eq": [
            {
              "ref": "controller"
            },
            {
              "ref": "active_investigator"
            }
          ]
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "and": {
          "left": {
            "flow": {
              "flow_id": "seq.effect.reveal",
              "env": {
                "card": {
                  "ref": "source"
                }
              }
            }
          },
          "right": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "amount": 2,
                "target": "controller",
                "kind": "horror"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01514 · Wendy's Amulet

原码 `01014` · pack `rcore`

**EN**

> Wendy Adams deck only.
> You may play the topmost event in your discard pile as if it were in your hand.
> <b>Forced</b> - After you play an event or discard an event from play: Place it on the bottom of your deck instead of in your discard pile.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "grant_play_from": "top_discard_event"
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.effect.discard_card",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "controller_of": {
                "step": "subject"
              }
            },
            {
              "ref": "controller"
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
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.replace.instead",
          "env": {
            "target_kind": "discard_card",
            "sequence": "current",
            "replacement": "seq.zone.move",
            "subject": {
              "step": "subject"
            },
            "destination": "deck_bottom"
          }
        }
      }
    ]
  }
]
```

## 01515 · Abandoned and Alone

原码 `01015` · pack `rcore`

**EN**

> <b>Revelation</b> - Take 2 direct horror and remove all cards in your discard pile from the game.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
                "amount": 2,
                "direct": "true",
                "target": "controller",
                "kind": "horror"
              }
            }
          },
          "right": {
            "flow": {
              "flow_id": "seq.effect.remove_from_game",
              "env": {
                "zone": "discard",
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
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01516:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "stat": "skill_combat",
                          "op": "add",
                          "value": 1
                        }
                      }
                    },
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "plan_kind": "attack_damage",
                          "op": "add",
                          "value": 1,
                          "apply_mode": "consume_choose_one_leg"
                        }
                      }
                    }
                  ]
                },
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
                              "investigator": "controller",
                              "enemy": "memory:picked_enemy"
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
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "ammo",
            "amount": 4,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01517 · Physical Training

原码 `01017` · pack `rcore`

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test.
> [fast] Spend 1 resource: You get +1 [combat] for this skill test.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_willpower",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:1",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_combat",
            "op": "add",
            "value": 1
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
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "skill_combat",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
              "flow_id": "seq.effect.deal",
              "env": {
                "amount": 1,
                "target": "memory:picked_enemy",
                "kind": "damage"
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

## 01519 · First Aid

原码 `01019` · pack `rcore`

**EN**

> Uses (3 supplies). If First Aid has no supplies, discard it.
> [action] Spend 1 supply: Heal 1 damage or horror from an investigator at your location.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01519:investigator",
          "kind": "target_entity",
          "bind_key": "picked_investigator",
          "candidates": {
            "filter": {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "ask": {
              "ask_id": "01519:heal_kind",
              "kind": "choose_branch",
              "bind_key": "heal_choice",
              "candidates": {
                "options": [
                  "damage",
                  "horror"
                ]
              },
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
                        "investigator": "memory:picked_investigator"
                      }
                    }
                  },
                  "else": {
                    "flow": {
                      "flow_id": "seq.effect.heal",
                      "env": {
                        "kind": "horror",
                        "amount": 1,
                        "investigator": "memory:picked_investigator"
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
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "supply",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:discard_if_empty",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "discard_if_zero_token": "supply"
          }
        }
      }
    ]
  }
]
```

## 01520 · Machete

原码 `01020` · pack `rcore`

**EN**

> [action]: <b>Fight.</b> You get +1 [combat] for this attack. If the attacked enemy is the only enemy engaged with you, this attack deals +1 damage.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01520:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "stat": "skill_combat",
                          "op": "add",
                          "value": 1
                        }
                      }
                    },
                    {
                      "if": {
                        "pred": {
                          "all": [
                            {
                              "cmp": {
                                "left": {
                                  "count": {
                                    "set": {
                                      "matching": {
                                        "entity": "enemy",
                                        "engaged_with": {
                                          "ref": "controller"
                                        }
                                      }
                                    }
                                  }
                                },
                                "op": "eq",
                                "right": {
                                  "lit": 1
                                }
                              }
                            },
                            {
                              "cmp": {
                                "left": {
                                  "count": {
                                    "set": {
                                      "matching": {
                                        "entity": "enemy",
                                        "engaged_with": {
                                          "ref": "controller"
                                        },
                                        "other_than": {
                                          "memory": {
                                            "key": "picked_enemy"
                                          }
                                        }
                                      }
                                    }
                                  }
                                },
                                "op": "eq",
                                "right": {
                                  "lit": 0
                                }
                              }
                            }
                          ]
                        },
                        "then": {
                          "flow": {
                            "flow_id": "seq.effect.register",
                            "env": {
                              "bearer": "controller",
                              "lifetime": "duration",
                              "duration": "this_skill_test",
                              "plan_kind": "attack_damage",
                              "op": "add",
                              "value": 1,
                              "apply_mode": "consume_choose_one_leg"
                            }
                          }
                        },
                        "else": "empty"
                      }
                    }
                  ]
                },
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
                              "investigator": "controller",
                              "enemy": "memory:picked_enemy"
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
      "flow_id": "seq.effect.deal",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "all": [
        {
          "includes": [
            {
              "step": "subjects"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "step": "causing_flow"
            },
            {
              "lit": "seq.enemy.attack"
            }
          ]
        },
        {
          "cmp": {
            "left": {
              "step": "damage"
            },
            "op": "gt",
            "right": {
              "lit": 0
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
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "target": {
              "causing": {
                "land": {
                  "flow_id": "seq.enemy.attack"
                },
                "step": "subject"
              }
            },
            "kind": "damage"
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
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.enemy.defeat",
      "slot": "after",
      "timing_word": "after"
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
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.enemy.attack",
      "slot": "simultaneous",
      "timing_word": "would"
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

## 01524 · Dynamite Blast

原码 `01024` · pack `rcore`

**EN**

> Choose either your location or a connecting location. Deal 3 damage to each enemy and to each investigator at the chosen location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01524:location",
          "kind": "target_entity",
          "bind_key": "picked_location",
          "candidates": {
            "any_of": [
              {
                "entity": "location",
                "at": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              },
              {
                "entity": "location",
                "at": {
                  "connecting_to": {
                    "location_of": {
                      "ref": "controller"
                    }
                  }
                }
              }
            ]
          },
          "cont": {
            "and": {
              "left": {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "amount": 3,
                    "target": {
                      "each_in": {
                        "matching": {
                          "entity": "enemy",
                          "at": {
                            "memory": {
                              "key": "picked_location"
                            }
                          },
                          "exclude_massive": false
                        }
                      }
                    },
                    "kind": "damage"
                  }
                }
              },
              "right": {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "amount": 3,
                    "target": {
                      "each_in": {
                        "matching": {
                          "entity": "investigator",
                          "at": {
                            "memory": {
                              "key": "picked_location"
                            }
                          }
                        }
                      }
                    },
                    "kind": "damage"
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

## 01525 · Vicious Blow

原码 `01025` · pack `rcore`

**EN**

> If this skill test is successful during an attack, that attack deals +1 damage.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_7_apply",
      "slot": "resolve"
    },
    "condition": {
      "all": [
        {
          "success": true
        },
        {
          "test_kind": "attack"
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "performing",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "plan_kind": "attack_damage",
            "op": "add",
            "value": 1,
            "apply_mode": "consume_choose_one_leg"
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
      "slot": "resolve"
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
              "traits": [
                "Firearm"
              ],
              "controlled_by": {
                "each_in": {
                  "matching": {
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
          }
        }
      }
    ]
  }
]
```

## 01527 · Police Badge

原码 `01027` · pack `rcore`

**EN**

> You get +1 [willpower].
> [fast] While an investigator at your location is taking his or her turn, discard Police Badge: That investigator may take 2 additional actions this turn.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "skill_willpower",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "location_of": {
            "ref": "active_investigator"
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
          "flow_id": "seq.effect.gain_action",
          "env": {
            "amount": 2,
            "investigator": "active_investigator"
          }
        }
      }
    ]
  }
]
```

## 01528 · Beat Cop

原码 `01028` · pack `rcore`

**EN**

> You get +1 [combat].
> [fast] Exhaust Beat Cop and deal 1 damage to it: Deal 1 damage to an enemy at your location.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "skill_combat",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
      },
      {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "target": {
              "ref": "source"
            },
            "kind": "damage"
          }
        }
      }
    ],
    "effects": [
      {
        "ask": {
          "ask_id": "01528:enemy",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "amount": 1,
                "target": "memory:picked_enemy",
                "kind": "damage"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01529 · Shotgun

原码 `01029` · pack `rcore`

**EN**

> Uses (2 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +3 [combat] for this attack. Instead of its standard damage, this attack deals 1 damage for each point you succeed by (to a minimum of 1, to a maximum of 5). If you fail and would damage another investigator, this attack deals 1 damage for each point you fail by (to a minimum of 1, to a maximum of 5).

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01529:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "stat": "skill_combat",
                          "op": "add",
                          "value": 3
                        }
                      }
                    }
                  ]
                },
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
                              "amount": {
                                "step": "succeed_by"
                              },
                              "min": 1,
                              "max": 5,
                              "investigator": "controller",
                              "enemy": "memory:picked_enemy"
                            }
                          }
                        },
                        "else": {
                          "flow": {
                            "flow_id": "seq.effect.deal",
                            "env": {
                              "kind": "damage",
                              "amount": {
                                "step": "fail_by"
                              },
                              "min": 1,
                              "max": 5,
                              "investigator": "controller",
                              "redirect_friendly_fire": "true"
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
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "ammo",
            "amount": 2,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01530 · Magnifying Glass

原码 `01030` · pack `rcore`

**EN**

> Fast.
> You get +1 [intellect] while investigating.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "test_kind": "investigation"
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "skill_intellect",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_window",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "empty": null
      }
    ]
  }
]
```

## 01531 · Old Book of Lore

原码 `01031` · pack `rcore`

**EN**

> [action] Exhaust Old Book of Lore: Choose an investigator at your location. That investigator searches the top 3 cards of his or her deck for a card, draws it, and shuffles the remaining cards into his or her deck.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01531:investigator",
          "kind": "target_entity",
          "bind_key": "picked_investigator",
          "candidates": {
            "filter": {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.effect.search",
              "env": {
                "investigator": "memory:picked_investigator",
                "deck": "investigator_deck",
                "top": 3,
                "pick": 1,
                "outcome": "draw",
                "shuffle": "true"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01532 · Research Librarian

原码 `01032` · pack `rcore`

**EN**

> [reaction] After Research Librarian enters play: Search your deck for a [[Tome]] asset and add it to your hand. Shuffle your deck.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.search",
          "env": {
            "investigator": "controller",
            "deck": "investigator_deck",
            "card_type": "asset",
            "trait": "Tome",
            "pick": 1,
            "outcome": "add_to_hand",
            "shuffle": "true"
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
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "skill_intellect",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.skill_test.st_6_determine",
      "slot": "after",
      "timing_word": "after"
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

## 01534 · Hyperawareness

原码 `01034` · pack `rcore`

**EN**

> [fast] Spend 1 resource: You get +1 [intellect] for this skill test.
> [fast] Spend 1 resource: You get +1 [agility] for this skill test.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_intellect",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:1",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_agility",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  }
]
```

## 01535 · Medical Texts

原码 `01035` · pack `rcore`

**EN**

> [action]: Choose an investigator at your location and test [intellect] (2). If you succeed, heal 1 damage from that investigator. If you fail, deal 1 damage to that investigator.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01535:investigator",
          "kind": "target_entity",
          "bind_key": "picked_investigator",
          "candidates": {
            "filter": {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "intellect",
                "difficulty": 2,
                "investigator": "controller"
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
                            "flow_id": "seq.effect.heal",
                            "env": {
                              "kind": "damage",
                              "amount": 1,
                              "investigator": "memory:picked_investigator"
                            }
                          }
                        },
                        "else": {
                          "flow": {
                            "flow_id": "seq.effect.deal",
                            "env": {
                              "amount": 1,
                              "target": "memory:picked_investigator",
                              "kind": "damage"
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
        }
      }
    ]
  }
]
```

## 01536 · Mind over Matter

原码 `01036` · pack `rcore`

**EN**

> Fast. Play only during your turn.
> Until the end of the round, you may use your [intellect] in place of your [combat] and [agility].

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_window",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "end_of_round",
            "substitute_skill": "intellect",
            "for_skills": "combat,agility"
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
    "play_form": "fast_window",
    "hook": {
      "flow_id": "seq.ability.resolve",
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

## 01538 · Barricade

原码 `01038` · pack `rcore`

**EN**

> Attach to your location.
> Non-[[Elite]] enemies cannot move into attached location.
> <b>Forced</b> - When an investigator leaves attached location: Discard Barricade.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.attach",
          "env": {
            "card": {
              "ref": "source"
            },
            "target": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "location_of": {
                "ref": "source"
              }
            },
            "lifetime": "while_in_play",
            "forbid_intent": "enemy_move_into",
            "exclude_trait": "Elite"
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.effect.move",
      "slot": "simultaneous",
      "timing_word": "when"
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
              "step": "origin"
            },
            {
              "location_of": {
                "ref": "source"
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
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01539 · Deduction

原码 `01039` · pack `rcore`

**EN**

> If this skill test is successful while investigating a location, discover 1 additional clue at that location.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_7_apply",
      "slot": "resolve"
    },
    "condition": {
      "all": [
        {
          "success": true
        },
        {
          "test_kind": "investigation"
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
            "investigator": "performing",
            "location": {
              "step": "location"
            }
          }
        }
      }
    ]
  }
]
```

## 01540 · Magnifying Glass

原码 `01040` · pack `rcore`

**EN**

> Fast.
> You get +1 [intellect] while investigating.
> [fast] If there are no clues on your location: Return Magnifying Glass to your hand.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "test_kind": "investigation"
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "skill_intellect",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "cmp": {
        "left": {
          "char": {
            "of": {
              "location_of": {
                "ref": "controller"
              }
            },
            "name": "clues"
          }
        },
        "op": "eq",
        "right": {
          "lit": 0
        }
      }
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": "hand"
          }
        }
      }
    ]
  },
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_window",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "empty": null
      }
    ]
  }
]
```

## 01541 · Disc of Itzamna

原码 `01041` · pack `rcore`

**EN**

> [reaction] When a non-[[Elite]] enemy spawns at your location, discard Disc of Itzamna: Discard that enemy.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "simultaneous",
      "timing_word": "when"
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
        },
        {
          "not": {
            "includes": [
              {
                "proj": {
                  "of": {
                    "step": "subject"
                  },
                  "field": "traits"
                }
              },
              {
                "lit": "Elite"
              }
            ]
          }
        }
      ]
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
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "step": "subject"
            }
          }
        }
      }
    ]
  }
]
```

## 01542 · Encyclopedia

原码 `01042` · pack `rcore`

**EN**

> [action] Exhaust Encyclopedia: Choose an investigator at your location. That investigator gets +2 to a skill of your choice until the end of the phase.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01542:investigator",
          "kind": "target_entity",
          "bind_key": "picked_investigator",
          "candidates": {
            "filter": {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "ask": {
              "ask_id": "01542:skill",
              "kind": "choose_branch",
              "bind_key": "picked_skill",
              "candidates": {
                "options": [
                  "skill_willpower",
                  "skill_intellect",
                  "skill_combat",
                  "skill_agility"
                ]
              },
              "cont": {
                "flow": {
                  "flow_id": "seq.effect.register",
                  "env": {
                    "bearer": "memory:picked_investigator",
                    "lifetime": "duration",
                    "duration": "end_of_phase",
                    "stat": "memory:picked_skill",
                    "op": "add",
                    "value": 2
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
    "play_form": "fast_window",
    "hook": {
      "flow_id": "seq.ability.resolve",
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

## 01544 · Switchblade

原码 `01044` · pack `rcore`

**EN**

> Fast.
> [action]: <b>Fight.</b> If you succeed by 2 or more, this attack deals +1 damage.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01544:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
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
                          "seq": [
                            {
                              "if": {
                                "pred": {
                                  "cmp": {
                                    "left": {
                                      "step": "succeed_by"
                                    },
                                    "op": "ge",
                                    "right": {
                                      "lit": 2
                                    }
                                  }
                                },
                                "then": {
                                  "flow": {
                                    "flow_id": "seq.effect.register",
                                    "env": {
                                      "bearer": "controller",
                                      "lifetime": "duration",
                                      "duration": "this_skill_test",
                                      "plan_kind": "attack_damage",
                                      "op": "add",
                                      "value": 1,
                                      "apply_mode": "consume_choose_one_leg"
                                    }
                                  }
                                },
                                "else": {
                                  "pass": null
                                }
                              }
                            },
                            {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "kind": "damage",
                                  "amount": 1,
                                  "investigator": "controller",
                                  "enemy": "memory:picked_enemy"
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
              ]
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_window",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "empty": null
      }
    ]
  }
]
```

## 01545 · Burglary

原码 `01045` · pack `rcore`

**EN**

> [action] Exhaust Burglary: <b>Investigate.</b> If you succeed, instead of discovering clues, gain 3 resources.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "investigate",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "intellect",
            "test_kind": "investigation",
            "investigator": "controller",
            "location": {
              "location_of": {
                "ref": "controller"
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
                        "flow_id": "seq.replace.instead",
                        "env": {
                          "target_kind": "default_discover_clue",
                          "replacement": "seq.effect.gain_resource",
                          "amount": 3,
                          "investigator": "controller"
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
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "eq": [
        {
          "step": "actor"
        },
        {
          "ref": "controller"
        }
      ]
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

## 01547 · .41 Derringer

原码 `01047` · pack `rcore`

**EN**

> Uses (3 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +2 [combat] for this attack. If you succeed by 2 or more, this attack deals +1 damage.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01547:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "stat": "skill_combat",
                          "op": "add",
                          "value": 2
                        }
                      }
                    }
                  ]
                },
                {
                  "at": "in_st_7_batch",
                  "body": [
                    {
                      "if": {
                        "pred": {
                          "success": true
                        },
                        "then": {
                          "seq": [
                            {
                              "if": {
                                "pred": {
                                  "cmp": {
                                    "left": {
                                      "step": "succeed_by"
                                    },
                                    "op": "ge",
                                    "right": {
                                      "lit": 2
                                    }
                                  }
                                },
                                "then": {
                                  "flow": {
                                    "flow_id": "seq.effect.register",
                                    "env": {
                                      "bearer": "controller",
                                      "lifetime": "duration",
                                      "duration": "this_skill_test",
                                      "plan_kind": "attack_damage",
                                      "op": "add",
                                      "value": 1,
                                      "apply_mode": "consume_choose_one_leg"
                                    }
                                  }
                                },
                                "else": {
                                  "pass": null
                                }
                              }
                            },
                            {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "kind": "damage",
                                  "amount": 1,
                                  "investigator": "controller",
                                  "enemy": "memory:picked_enemy"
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
              ]
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "ammo",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01548 · Leo De Luca

原码 `01048` · pack `rcore`

**EN**

> You may take an additional action during your turn.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "additional_action",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  }
]
```

## 01549 · Hard Knocks

原码 `01049` · pack `rcore`

**EN**

> [fast] Spend 1 resource: You get +1 [combat] for this skill test.
> [fast] Spend 1 resource: You get +1 [agility] for this skill test.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_combat",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:1",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_agility",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  }
]
```

## 01550 · Elusive

原码 `01050` · pack `rcore`

**EN**

> Fast. Play only during your turn.
> Disengage from each enemy engaged with you and move to a revealed location with no enemies.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_window",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
        "and": {
          "left": {
            "flow": {
              "flow_id": "seq.effect.disengage",
              "env": {
                "investigator": "controller",
                "scope": "all_engaged"
              }
            }
          },
          "right": {
            "ask": {
              "ask_id": "01550:location",
              "kind": "target_entity",
              "bind_key": "picked_location",
              "candidates": {
                "filter": {
                  "entity": "location",
                  "revealed": true,
                  "no_enemies": true
                }
              },
              "cont": {
                "flow": {
                  "flow_id": "seq.effect.move",
                  "env": {
                    "move_kind": "move_to",
                    "subject": "controller",
                    "destination": "memory:picked_location"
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

## 01551 · Backstab

原码 `01051` · source `arkham_rules::ability_ir` · pack `rcore`

**EN**

> <b>Fight.</b> This attack uses [agility] instead of [combat]. This attack deals +2 damage.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01551:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "agility",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "plan_kind": "attack_damage",
                          "op": "add",
                          "value": 2,
                          "apply_mode": "consume_choose_one_leg"
                        }
                      }
                    }
                  ]
                },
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
                              "enemy": "memory:picked_enemy",
                              "investigator": "controller"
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
      "slot": "resolve"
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
              "flow_id": "seq.effect.deal",
              "env": {
                "amount": 2,
                "target": "memory:picked_enemy",
                "kind": "damage"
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

## 01553 · Opportunist

原码 `01053` · pack `rcore`

**EN**

> Commit only to a skill test you are performing.
> If you succeed by 3 or more, return Opportunist to your hand after this test instead of discarding it.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_8_end",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "cmp": {
            "left": {
              "step": "succeed_by"
            },
            "op": "ge",
            "right": {
              "lit": 3
            }
          }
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
          "flow_id": "seq.replace.instead",
          "env": {
            "target_kind": "skill_discard",
            "replacement": "seq.zone.move",
            "subject": {
              "ref": "source"
            },
            "destination": "hand"
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:commit_only",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_hand",
            "commit_only": "performing_is_controller"
          }
        }
      }
    ]
  }
]
```

## 01554 · Leo De Luca

原码 `01054` · pack `rcore`

**EN**

> You may take an additional action during your turn.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "additional_action",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  }
]
```

## 01555 · Cat Burglar

原码 `01055` · pack `rcore`

**EN**

> You get +1 [agility].
> [action] Exhaust Cat Burglar: Disengage from each enemy engaged with you and move to a connecting location. This action does not provoke attacks of opportunity.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "skill_agility",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_action",
            "restriction": "skip_aoo"
          }
        }
      },
      {
        "and": {
          "left": {
            "flow": {
              "flow_id": "seq.effect.disengage",
              "env": {
                "investigator": "controller",
                "scope": "all_engaged"
              }
            }
          },
          "right": {
            "ask": {
              "ask_id": "01555:location",
              "kind": "target_entity",
              "bind_key": "picked_location",
              "candidates": {
                "filter": {
                  "entity": "location",
                  "at": {
                    "connecting_to": {
                      "location_of": {
                        "ref": "controller"
                      }
                    }
                  }
                }
              },
              "cont": {
                "flow": {
                  "flow_id": "seq.effect.move",
                  "env": {
                    "move_kind": "move",
                    "subject": "controller",
                    "destination": "memory:picked_location"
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

## 01556 · Sure Gamble

原码 `01056` · pack `rcore`

**EN**

> Fast. Play after you reveal a chaos token with a negative modifier.
> Switch that token's "-" to a "+".

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.skill_test.st_3_reveal",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "performing_is": "controller"
        },
        {
          "cmp": {
            "left": {
              "step": "token_modifier"
            },
            "op": "lt",
            "right": {
              "lit": 0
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
          "flow_id": "seq.effect.modify_chaos_token",
          "env": {
            "token": {
              "step": "subject"
            },
            "op": "negate_negative_to_positive"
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
            "amount": 10,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01558 · Forbidden Knowledge

原码 `01058` · pack `rcore`

**EN**

> Uses (4 secrets). If Forbidden Knowledge has no secrets, discard it.
> [fast] Exhaust Forbidden Knowledge and take 1 horror: Move 1 secret from Forbidden Knowledge to your resource pool, as a resource.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
      },
      {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "target": "controller",
            "kind": "horror"
          }
        }
      }
    ],
    "effects": [
      {
        "then": {
          "before": {
            "flow": {
              "flow_id": "seq.effect.remove_token",
              "env": {
                "token": "secret",
                "amount": 1,
                "card": {
                  "ref": "source"
                }
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.gain_resource",
              "env": {
                "amount": 1,
                "investigator": "controller"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "secret",
            "amount": 4,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:discard_if_empty",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "discard_if_zero_token": "secret"
          }
        }
      }
    ]
  }
]
```

## 01559 · Holy Rosary

原码 `01059` · pack `rcore`

**EN**

> You get +1 [willpower].

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "skill_willpower",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  }
]
```

## 01560 · Shrivelling

原码 `01060` · pack `rcore`

**EN**

> Uses (4 charges).
> [action] Spend 1 charge: <b>Fight.</b> This attack uses [willpower] instead of [combat] and deals +1 damage. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this attack, take 1 horror.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
            "token": "charge",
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
        "ask": {
          "ask_id": "01560:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "willpower",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "plan_kind": "attack_damage",
                          "op": "add",
                          "value": 1,
                          "apply_mode": "consume_choose_one_leg"
                        }
                      }
                    }
                  ]
                },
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
                              "investigator": "controller",
                              "enemy": "memory:picked_enemy"
                            }
                          }
                        },
                        "else": {
                          "pass": null
                        }
                      }
                    }
                  ]
                },
                {
                  "at": "before_st_8",
                  "body": [
                    {
                      "if": {
                        "pred": {
                          "any": [
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "skull"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "cultist"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "tablet"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "elder_thing"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "auto_fail"
                                }
                              ]
                            }
                          ]
                        },
                        "then": {
                          "flow": {
                            "flow_id": "seq.effect.deal",
                            "env": {
                              "amount": 1,
                              "target": "controller",
                              "kind": "horror"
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
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "charge",
            "amount": 4,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01561 · Scrying

原码 `01061` · pack `rcore`

**EN**

> Uses (3 charges).
> [action] Exhaust Scrying and spend 1 charge: Look at the top 3 cards of any investigator's deck or the encounter deck. Return them to the top of that deck in any order.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
      },
      {
        "flow": {
          "flow_id": "seq.effect.spend_token",
          "env": {
            "token": "charge",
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
          "flow_id": "seq.effect.look_at",
          "env": {
            "investigator": "controller",
            "deck_scope": "any_investigator_or_encounter",
            "top": 3,
            "reorder": "true"
          }
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "charge",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01562 · Arcane Studies

原码 `01062` · pack `rcore`

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test.
> [fast] Spend 1 resource: You get +1 [intellect] for this skill test.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_willpower",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:1",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_intellect",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  }
]
```

## 01563 · Arcane Initiate

原码 `01063` · pack `rcore`

**EN**

> <b>Forced</b> - After Arcane Initiate enters play: Place 1 doom on it.
> [fast] Exhaust Arcane Initiate: Search the top 3 cards of your deck for a [[Spell]] card and draw it. Shuffle your deck.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_doom",
          "env": {
            "amount": 1,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
          "flow_id": "seq.effect.search",
          "env": {
            "investigator": "controller",
            "deck": "investigator_deck",
            "top": 3,
            "trait": "Spell",
            "pick": 1,
            "outcome": "draw",
            "shuffle": "true"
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
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.draw.encounter.g1_draw",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "actor"
            },
            {
              "ref": "controller"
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
                "card": {
                  "step": "subject"
                }
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "amount": 1,
                "target": "controller",
                "kind": "horror"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01566 · Blinding Light

原码 `01066` · pack `rcore`

**EN**

> <b>Evade.</b> This evasion attempt uses [willpower] instead of [agility]. If you succeed, deal 1 damage to the enemy just evaded. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this evasion attempt, lose 1 action this turn.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "action_type": "evade",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01566:implicit_evade",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "engaged_with": {
                "ref": "controller"
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "willpower",
                "test_kind": "evasion_attempt",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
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
                          "seq": [
                            {
                              "flow": {
                                "flow_id": "seq.effect.evade",
                                "env": {
                                  "investigator": "controller",
                                  "enemy": "memory:picked_enemy"
                                }
                              }
                            },
                            {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "amount": 1,
                                  "target": "memory:picked_enemy",
                                  "kind": "damage"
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
                {
                  "at": "before_st_8",
                  "body": [
                    {
                      "if": {
                        "pred": {
                          "any": [
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "skull"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "cultist"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "tablet"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "elder_thing"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "auto_fail"
                                }
                              ]
                            }
                          ]
                        },
                        "then": {
                          "flow": {
                            "flow_id": "seq.effect.lose_action",
                            "env": {
                              "amount": 1,
                              "investigator": "controller"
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
        }
      }
    ]
  }
]
```

## 01567 · Fearless

原码 `01067` · pack `rcore`

**EN**

> If this skill test is successful, heal 1 horror.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_7_apply",
      "slot": "resolve"
    },
    "condition": {
      "success": true
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.heal",
          "env": {
            "kind": "horror",
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01568 · Mind Wipe

原码 `01068` · pack `rcore`

**EN**

> Fast. Play after a phase begins.
> Choose a non-[[Elite]] enemy at your location. Treat the chosen enemy's printed text box as if it were blank (except for [[Traits]]) until the end of the phase.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.framework.phase_boundary",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "eq": [
        {
          "step": "boundary"
        },
        {
          "lit": "begins"
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01568:enemy",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              },
              "traits": {
                "none": [
                  "Elite"
                ]
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.effect.register",
              "env": {
                "bearer": "memory:picked_enemy",
                "lifetime": "duration",
                "duration": "end_of_phase",
                "blank_text_box": "true"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01569 · Blinding Light

原码 `01069` · pack `rcore`

**EN**

> <b>Evade.</b> This evasion attempt uses [willpower] instead of [agility]. If you succeed, deal 2 damage to the enemy just evaded. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this evasion attempt, lose 1 action this turn and take 1 horror.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "action_type": "evade",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01569:implicit_evade",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "engaged_with": {
                "ref": "controller"
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "willpower",
                "test_kind": "evasion_attempt",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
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
                          "seq": [
                            {
                              "flow": {
                                "flow_id": "seq.effect.evade",
                                "env": {
                                  "investigator": "controller",
                                  "enemy": "memory:picked_enemy"
                                }
                              }
                            },
                            {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "amount": 2,
                                  "target": "memory:picked_enemy",
                                  "kind": "damage"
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
                {
                  "at": "before_st_8",
                  "body": [
                    {
                      "if": {
                        "pred": {
                          "any": [
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "skull"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "cultist"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "tablet"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "elder_thing"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "auto_fail"
                                }
                              ]
                            }
                          ]
                        },
                        "then": {
                          "and": {
                            "left": {
                              "flow": {
                                "flow_id": "seq.effect.lose_action",
                                "env": {
                                  "amount": 1,
                                  "investigator": "controller"
                                }
                              }
                            },
                            "right": {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "amount": 1,
                                  "target": "controller",
                                  "kind": "horror"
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
        }
      }
    ]
  }
]
```

## 01570 · Book of Shadows

原码 `01070` · pack `rcore`

**EN**

> You have 1 additional arcane slot.
> [action] Exhaust Book of Shadows: Add 1 charge to a [[Spell]] asset you control.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01570:spell",
          "kind": "target_entity",
          "bind_key": "picked_spell",
          "candidates": {
            "filter": {
              "entity": "card",
              "card_types": [
                "asset"
              ],
              "traits": [
                "Spell"
              ],
              "owned_by": {
                "ref": "controller"
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.effect.place_token",
              "env": {
                "token": "charge",
                "amount": 1,
                "target": "memory:picked_spell"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01571 · Grotesque Statue

原码 `01071` · pack `rcore`

**EN**

> Uses (4 charges). If Grotesque Statue has no charges, discard it.
> [reaction] When you would reveal a chaos token, spend 1 charge: Reveal 2 chaos tokens instead of 1. Choose 1 of those tokens to resolve, and ignore the other.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.skill_test.st_3_reveal",
      "slot": "simultaneous",
      "timing_word": "would"
    },
    "condition": {
      "performing_is": "controller"
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_token",
          "env": {
            "token": "charge",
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
          "flow_id": "seq.replace.instead",
          "env": {
            "target_kind": "reveal_chaos_token",
            "sequence": "current",
            "replacement": "seq.effect.reveal_chaos_token",
            "amount": 2,
            "pick_resolve": 1,
            "ignore_rest": "true"
          }
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "charge",
            "amount": 4,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:discard_if_empty",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "discard_if_zero_token": "charge"
          }
        }
      }
    ]
  }
]
```

## 01573 · Scavenging

原码 `01073` · pack `rcore`

**EN**

> [reaction] After you successfully investigate by 2 or more, exhaust Scavenging: Choose an [[Item]] card in your discard pile and add it to your hand.

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.skill_test.st_6_determine",
      "slot": "after",
      "timing_word": "after"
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
          "cmp": {
            "left": {
              "step": "succeed_by"
            },
            "op": "ge",
            "right": {
              "lit": 2
            }
          }
        },
        {
          "performing_is": "controller"
        }
      ]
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
        "ask": {
          "ask_id": "01573:item",
          "kind": "target_entity",
          "bind_key": "picked_item",
          "candidates": {
            "filter": {
              "entity": "card",
              "zones": [
                "discard"
              ],
              "traits": [
                "Item"
              ],
              "owned_by": {
                "ref": "controller"
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.zone.move",
              "env": {
                "subject": "memory:picked_item",
                "destination": "hand"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01574 · Baseball Bat

原码 `01074` · pack `rcore`

**EN**

> [action]: <b>Fight.</b> You get +2 [combat] for this attack. This attack deals +1 damage. If a [skull] or [auto_fail] symbol is revealed during this attack, discard Baseball Bat after the attack resolves.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01574:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "stat": "skill_combat",
                          "op": "add",
                          "value": 2
                        }
                      }
                    },
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "plan_kind": "attack_damage",
                          "op": "add",
                          "value": 1,
                          "apply_mode": "consume_choose_one_leg"
                        }
                      }
                    }
                  ]
                },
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
                              "investigator": "controller",
                              "enemy": "memory:picked_enemy"
                            }
                          }
                        },
                        "else": {
                          "pass": null
                        }
                      }
                    }
                  ]
                },
                {
                  "at": "before_st_8",
                  "body": [
                    {
                      "if": {
                        "pred": {
                          "any": [
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "skull"
                                }
                              ]
                            },
                            {
                              "includes": [
                                {
                                  "step": "revealed_symbols"
                                },
                                {
                                  "lit": "auto_fail"
                                }
                              ]
                            }
                          ]
                        },
                        "then": {
                          "flow": {
                            "flow_id": "seq.effect.discard_card",
                            "env": {
                              "card": {
                                "ref": "source"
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
      "flow_id": "seq.skill_test.st_6_determine",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "success": false
        },
        {
          "performing_is": "controller"
        }
      ]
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
      "slot": "resolve"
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
                "investigator": "controller",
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
              "traits": {
                "none": [
                  "Elite"
                ]
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01577 · Dig Deep

原码 `01077` · pack `rcore`

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test.
> [fast] Spend 1 resource: You get +1 [agility] for this skill test.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_willpower",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "free:1",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_agility",
            "op": "add",
            "value": 1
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
    "action_type": "evade",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.evade",
          "env": {
            "mode": "automatic",
            "investigator": "controller",
            "enemy": {
              "each_in": {
                "matching": {
                  "entity": "enemy",
                  "at": {
                    "location_of": {
                      "ref": "controller"
                    }
                  },
                  "exclude_massive": false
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

## 01579 · "Look what I found!"

原码 `01079` · source `LOOK_WHAT_I_FOUND_01579_PLAY_JSON` · pack `rcore`

**EN**

> Fast. Play after you fail a skill test by 2 or less while investigating.
> Discover 2 clues in your location.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "hook": {
      "flow_id": "seq.skill_test.st_6_determine",
      "slot": "after",
      "timing_word": "after"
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
    ],
    "play_form": "fast_timing"
  }
]
```

## 01580 · Lucky!

原码 `01080` · pack `rcore`

**EN**

> Fast. Play when you would fail a skill test.
> Get +2 to your skill value for that test.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.skill_test.st_6_determine",
      "slot": "simultaneous",
      "timing_word": "would"
    },
    "condition": {
      "all": [
        {
          "success": false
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_value",
            "op": "add",
            "value": 2
          }
        }
      }
    ]
  }
]
```

## 01581 · Survival Instinct

原码 `01081` · pack `rcore`

**EN**

> If this skill test is successful during an evasion attempt, the evading investigator may immediately disengage from each other enemy engaged with him or her, and may move to a connecting location.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_7_apply",
      "slot": "resolve"
    },
    "condition": {
      "all": [
        {
          "success": true
        },
        {
          "test_kind": "evasion_attempt"
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "and": {
          "left": {
            "ask": {
              "ask_id": "01581:disengage_may",
              "kind": "choose_branch",
              "bind_key": "disengage_choice",
              "candidates": {
                "options": [
                  "disengage",
                  "skip"
                ]
              },
              "cont": {
                "if": {
                  "pred": {
                    "eq": [
                      {
                        "memory": {
                          "key": "disengage_choice"
                        }
                      },
                      {
                        "lit": "disengage"
                      }
                    ]
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.disengage",
                      "env": {
                        "investigator": "performing",
                        "scope": "each_other_engaged"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            }
          },
          "right": {
            "ask": {
              "ask_id": "01581:move_may",
              "kind": "choose_branch",
              "bind_key": "move_choice",
              "candidates": {
                "options": [
                  "move",
                  "skip"
                ]
              },
              "cont": {
                "if": {
                  "pred": {
                    "eq": [
                      {
                        "memory": {
                          "key": "move_choice"
                        }
                      },
                      {
                        "lit": "move"
                      }
                    ]
                  },
                  "then": {
                    "ask": {
                      "ask_id": "01581:destination",
                      "kind": "target_entity",
                      "bind_key": "picked_location",
                      "candidates": {
                        "filter": {
                          "entity": "location",
                          "at": {
                            "connecting_to": {
                              "location_of": {
                                "ref": "performing"
                              }
                            }
                          }
                        }
                      },
                      "cont": {
                        "flow": {
                          "flow_id": "seq.effect.move",
                          "env": {
                            "move_kind": "move",
                            "subject": "performing",
                            "destination": "memory:picked_location"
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
        }
      }
    ]
  }
]
```

## 01582 · Aquinnah

原码 `01082` · pack `rcore`

**EN**

> [reaction] When an enemy attacks you, exhaust Aquinnah and deal 1 horror to her: Deal that enemy's damage to another enemy at your location, instead. (You still take horror dealt by the attack.)

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.enemy.attack",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "eq": [
        {
          "step": "target"
        },
        {
          "ref": "controller"
        }
      ]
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
      },
      {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "target": {
              "ref": "source"
            },
            "kind": "horror"
          }
        }
      }
    ],
    "effects": [
      {
        "ask": {
          "ask_id": "01582:enemy",
          "kind": "target_entity",
          "bind_key": "divert_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              },
              "other_than": {
                "step": "subject"
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.replace.instead",
              "env": {
                "target_kind": "attack_damage",
                "sequence": "current",
                "replacement": "seq.effect.deal",
                "amount": {
                  "step": "attack_damage"
                },
                "enemy": "memory:divert_enemy"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01583 · Close Call

原码 `01083` · pack `rcore`

**EN**

> Fast. Play after a non-weakness, non-[[Elite]] enemy at your location is evaded.
> Shuffle that enemy into the encounter deck.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.effect.evade",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "location_of": {
                "step": "subject"
              }
            },
            {
              "location_of": {
                "ref": "controller"
              }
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
        },
        {
          "not": {
            "includes": [
              {
                "proj": {
                  "of": {
                    "step": "subject"
                  },
                  "field": "traits"
                }
              },
              {
                "lit": "Elite"
              }
            ]
          }
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "step": "subject"
            },
            "destination": "encounter_deck",
            "shuffle": "true"
          }
        }
      }
    ]
  }
]
```

## 01584 · Lucky!

原码 `01084` · pack `rcore`

**EN**

> Fast. Play when you would fail a skill test.
> Get +2 to your skill value for that test. Draw 1 card.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.skill_test.st_6_determine",
      "slot": "simultaneous",
      "timing_word": "would"
    },
    "condition": {
      "all": [
        {
          "success": false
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_value",
            "op": "add",
            "value": 2
          }
        }
      },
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

## 01585 · Will to Survive

原码 `01085` · pack `rcore`

**EN**

> Fast. Play only during your turn.
> Until the end of your turn, do not reveal chaos tokens for any skill tests you perform.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_window",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "end_of_turn",
            "forbid_intent": "reveal_chaos_token"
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
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01586:implicit_attack_0",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "stat": "skill_combat",
                          "op": "add",
                          "value": 1
                        }
                      }
                    }
                  ]
                },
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
                              "investigator": "controller",
                              "enemy": "memory:picked_enemy"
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
        }
      }
    ]
  },
  {
    "ability_id": "action:1",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
          "ask_id": "01586:implicit_attack_1",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "stat": "skill_combat",
                          "op": "add",
                          "value": 2
                        }
                      }
                    },
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "plan_kind": "attack_damage",
                          "op": "add",
                          "value": 1,
                          "apply_mode": "consume_choose_one_leg"
                        }
                      }
                    }
                  ]
                },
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
                              "investigator": "controller",
                              "enemy": "memory:picked_enemy"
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
    "action_type": "investigate",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "intellect",
            "test_kind": "investigation",
            "investigator": "controller",
            "location": {
              "location_of": {
                "ref": "controller"
              }
            }
          },
          "inserts": [
            {
              "at": "after_st_1_frame",
              "body": [
                {
                  "flow": {
                    "flow_id": "seq.effect.register",
                    "env": {
                      "bearer": {
                        "location_of": {
                          "ref": "controller"
                        }
                      },
                      "lifetime": "duration",
                      "duration": "this_skill_test",
                      "stat": "shroud",
                      "op": "sub",
                      "value": 2
                    }
                  }
                }
              ]
            },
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
                            "location_of": {
                              "ref": "controller"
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
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "supply",
            "amount": 3,
            "target": {
              "ref": "source"
            }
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
            "amount": 3,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]
```

## 01589 · Guts

原码 `01089` · pack `rcore`

**EN**

> Max 1 committed per skill test.
> If this test is successful, draw 1 card.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_7_apply",
      "slot": "resolve"
    },
    "condition": {
      "success": true
    },
    "limit": "unlimited",
    "costs": [],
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
  },
  {
    "ability_id": "constant:max_committed",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_hand",
            "max_committed_per_test": 1
          }
        }
      }
    ]
  }
]
```

## 01590 · Perception

原码 `01090` · pack `rcore`

**EN**

> Max 1 committed per skill test.
> If this test is successful, draw 1 card.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_7_apply",
      "slot": "resolve"
    },
    "condition": {
      "success": true
    },
    "limit": "unlimited",
    "costs": [],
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
  },
  {
    "ability_id": "constant:max_committed",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_hand",
            "max_committed_per_test": 1
          }
        }
      }
    ]
  }
]
```

## 01591 · Overpower

原码 `01091` · pack `rcore`

**EN**

> Max 1 committed per skill test.
> If this test is successful, draw 1 card.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_7_apply",
      "slot": "resolve"
    },
    "condition": {
      "success": true
    },
    "limit": "unlimited",
    "costs": [],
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
  },
  {
    "ability_id": "constant:max_committed",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_hand",
            "max_committed_per_test": 1
          }
        }
      }
    ]
  }
]
```

## 01592 · Manual Dexterity

原码 `01092` · pack `rcore`

**EN**

> Max 1 committed per skill test.
> If this test is successful, draw 1 card.

```json
[
  {
    "ability_id": "skill:0",
    "ability_kind": "skill",
    "hook": {
      "flow_id": "seq.skill_test.st_7_apply",
      "slot": "resolve"
    },
    "condition": {
      "success": true
    },
    "limit": "unlimited",
    "costs": [],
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
  },
  {
    "ability_id": "constant:max_committed",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_hand",
            "max_committed_per_test": 1
          }
        }
      }
    ]
  }
]
```

## 01593 · Unexpected Courage

原码 `01093` · pack `rcore`

**EN**

> Max 1 committed per skill test.

```json
[
  {
    "ability_id": "constant:max_committed",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_hand",
            "max_committed_per_test": 1
          }
        }
      }
    ]
  }
]
```

## 01596 · Amnesia

原码 `01096` · pack `rcore`

**EN**

> <b>Revelation</b> - Choose and discard all but 1 card from your hand.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.effect.discard_card",
          "env": {
            "investigator": "controller",
            "zone": "hand",
            "keep": 1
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

## 01598 · Haunted

原码 `01098` · pack `rcore`

**EN**

> <b>Revelation</b> - Add Haunted to your threat area.
> You get -1 to each of your skills.
> [action][action]: Discard Haunted.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "stat": "all_skills",
            "op": "sub",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01599 · Psychosis

原码 `01099` · pack `rcore`

**EN**

> <b>Revelation</b> - Add Psychosis to your threat area.
> <b>Forced</b> - After you take 1 or more horror: Take 1 direct damage.
> [action][action]: Discard Psychosis.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.effect.deal",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "includes": [
            {
              "step": "subjects"
            },
            {
              "ref": "controller"
            }
          ]
        },
        {
          "cmp": {
            "left": {
              "step": "horror"
            },
            "op": "gt",
            "right": {
              "lit": 0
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
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "direct": "true",
            "target": "controller",
            "kind": "damage"
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01600 · Hypochondria

原码 `01100` · pack `rcore`

**EN**

> <b>Revelation</b> - Add Hypochondria to your threat area.
> <b>Forced</b> - After you take 1 or more damage: Take 1 direct horror.
> [action][action]: Discard Hypochondria.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.effect.deal",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "includes": [
            {
              "step": "subjects"
            },
            {
              "ref": "controller"
            }
          ]
        },
        {
          "cmp": {
            "left": {
              "step": "damage"
            },
            "op": "gt",
            "right": {
              "lit": 0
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
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "direct": "true",
            "target": "controller",
            "kind": "horror"
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01601 · Mob Enforcer

原码 `01101` · pack `rcore`

**EN**

> <b>Prey</b> - Bearer only.
> Hunter.
> [action] Spend 4 resources: <b>Parley.</b> Discard Mob Enforcer.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "parley",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 4,
            "investigator": "triggerer"
          }
        }
      }
    ],
    "effects": [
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
    ]
  }
]
```

## 01602 · Silver Twilight Acolyte

原码 `01102` · pack `rcore`

**EN**

> <b>Prey</b> - Bearer only.
> Hunter.
> <b>Forced</b> - After Silver Twilight Acolyte attacks: Place 1 doom on the current agenda.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.enemy.attack",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.effect.place_doom",
          "env": {
            "amount": 1,
            "target": "current_agenda"
          }
        }
      }
    ]
  }
]
```

## 01603 · Stubborn Detective

原码 `01103` · pack `rcore`

**EN**

> <b>Prey</b> - Bearer only.
> Hunter.
> While Stubborn Detective is at your location, treat your investigator as if his or her printed text box were blank (except for [[Traits]]).

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "location_of": {
            "ref": "source"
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "while_in_play",
            "blank_text_box": "true"
          }
        }
      }
    ]
  }
]
```

## 01683 · First Aid

原码 `03230` · source `FIRST_AID_01683_ACTION_JSON` · pack `rcore`

**EN**

> Uses (4 supplies). If First Aid has no supplies, discard it.
> [action] Spend 1 supply: Heal 1 damage and 1 horror from an investigator or [[Ally]] asset in your location.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01683:heal_target",
          "kind": "target_entity",
          "bind_key": "heal_target",
          "cont": {
            "and": {
              "left": {
                "flow": {
                  "flow_id": "seq.effect.heal",
                  "env": {
                    "kind": "damage",
                    "amount": 1,
                    "target": "memory:heal_target"
                  }
                }
              },
              "right": {
                "flow": {
                  "flow_id": "seq.effect.heal",
                  "env": {
                    "kind": "horror",
                    "amount": 1,
                    "target": "memory:heal_target"
                  }
                }
              }
            }
          },
          "candidates": {
            "any_of": [
              {
                "entity": "investigator",
                "at": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              },
              {
                "entity": "card",
                "card_types": [
                  "asset"
                ],
                "traits": [
                  "Ally"
                ],
                "at": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              }
            ]
          }
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "supply",
            "amount": 4,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:discard_if_empty",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "discard_if_zero_token": "supply"
          }
        }
      }
    ]
  }
]
```

## 01684 · "I've had worse…"

原码 `02261` · source `IVE_HAD_WORSE_01684_PLAY_JSON` · pack `rcore`

**EN**

> Fast. Play when you are dealt damage and/or horror.
> Cancel up to 5 damage and/or horror just dealt to you. Then, gain that many resources.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.effect.deal",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "eq": [
        {
          "step": "target"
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
        "then": {
          "before": {
            "ask": {
              "ask_id": "01684:cancel_assign",
              "kind": "assign_amount",
              "bind_key": "cancel_shares",
              "max_total": 5,
              "candidates": {
                "filter": {
                  "entity": "amount_leg",
                  "in": {
                    "step": "legs"
                  },
                  "controlled_by": {
                    "ref": "controller"
                  }
                }
              },
              "cont": {
                "flow": {
                  "flow_id": "seq.effect.cancel_damage_horror",
                  "env": {
                    "amount_plan": "memory:cancel_shares",
                    "bind_cancelled": "cancelled_amount"
                  }
                }
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.gain_resource",
              "env": {
                "amount_plan": "memory:cancelled_amount",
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

## 01685 · Seeking Answers

原码 `60227` · source `SEEKING_ANSWERS_01685_PLAY_JSON` · pack `rcore`

**EN**

> <b>Investigate.</b> If you succeed, instead of discovering a clue at your location, discover 2 total clues from among your location and connecting locations.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "action_type": "investigate",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
            "skill": "intellect",
            "investigator": "controller",
            "test_kind": "investigation",
            "location": {
              "location_of": {
                "ref": "controller"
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
                      "ask": {
                        "ask_id": "01685:clue_assign",
                        "kind": "assign_amount",
                        "bind_key": "clue_shares",
                        "max_total": 2,
                        "candidates": {
                          "any_of": [
                            {
                              "entity": "location",
                              "at": {
                                "location_of": {
                                  "ref": "controller"
                                }
                              }
                            },
                            {
                              "entity": "location",
                              "at": {
                                "connecting_to": {
                                  "location_of": {
                                    "ref": "controller"
                                  }
                                }
                              }
                            }
                          ]
                        },
                        "cont": {
                          "flow": {
                            "flow_id": "seq.replace.instead",
                            "env": {
                              "target_kind": "default_discover_clue",
                              "replacement": "seq.effect.discover_clue",
                              "amount_plan": "memory:clue_shares",
                              "investigator": "controller"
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
]
```

## 01686 · Old Book of Lore

原码 `06279` · pack `rcore`

**EN**

> Uses (2 secrets).
> [action] Exhaust Old Book of Lore: Choose an investigator at your location. That investigator searches the top 3 cards of their deck for a card, draws it, and shuffles their deck. Then, you may spend 1 secret to have that investigator immediately play that card, reducing its cost by 2.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01686:investigator",
          "kind": "target_entity",
          "bind_key": "picked_investigator",
          "candidates": {
            "filter": {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "then": {
              "before": {
                "flow": {
                  "flow_id": "seq.effect.search",
                  "env": {
                    "investigator": "memory:picked_investigator",
                    "deck": "investigator_deck",
                    "top": 3,
                    "pick": 1,
                    "outcome": "draw",
                    "bind_picked": "searched_card",
                    "shuffle": "true"
                  }
                }
              },
              "then": {
                "ask": {
                  "ask_id": "01686:play_may",
                  "kind": "choose_branch",
                  "bind_key": "play_choice",
                  "candidates": {
                    "options": [
                      "spend_and_play",
                      "skip"
                    ]
                  },
                  "cont": {
                    "if": {
                      "pred": {
                        "eq": [
                          {
                            "memory": {
                              "key": "play_choice"
                            }
                          },
                          {
                            "lit": "spend_and_play"
                          }
                        ]
                      },
                      "then": {
                        "then": {
                          "before": {
                            "flow": {
                              "flow_id": "seq.effect.spend_token",
                              "env": {
                                "token": "secret",
                                "amount": 1,
                                "card": {
                                  "ref": "source"
                                }
                              }
                            }
                          },
                          "then": {
                            "flow": {
                              "flow_id": "seq.effect.play_card",
                              "env": {
                                "investigator": "memory:picked_investigator",
                                "card": "memory:searched_card",
                                "cost_delta": -2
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
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "secret",
            "amount": 2,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01687 · Lockpicks

原码 `03031` · source `LOCKPICKS_01687_ACTION_JSON` · pack `rcore`

**EN**

> Uses (3 supplies). If Lockpicks has no supplies, discard it.
> [action] Exhaust Lockpicks: <b>Investigate.</b> Add your [agility] value to your skill value for this investigation. If you do not succeed by at least 2, remove 1 supply from Lockpicks.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "investigate",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "intellect",
            "investigator": "controller",
            "test_kind": "investigation",
            "location": {
              "location_of": {
                "ref": "controller"
              }
            }
          },
          "inserts": [
            {
              "at": "after_st_1_frame",
              "body": [
                {
                  "flow": {
                    "flow_id": "seq.effect.register",
                    "env": {
                      "bearer": "controller",
                      "lifetime": "duration",
                      "duration": "this_skill_test",
                      "stat": "skill_value",
                      "op": "add",
                      "value_bind": "skill_agility"
                    }
                  }
                }
              ]
            },
            {
              "at": "after_st_6_after_window",
              "body": [
                {
                  "if": {
                    "pred": {
                      "not": {
                        "cmp": {
                          "left": {
                            "step": "succeed_by"
                          },
                          "op": "ge",
                          "right": {
                            "lit": 2
                          }
                        }
                      }
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.effect.remove_token",
                        "env": {
                          "token": "supply",
                          "amount": 1,
                          "card": {
                            "ref": "source"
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
            },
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
                            "location_of": {
                              "ref": "controller"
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
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "supply",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:discard_if_empty",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "discard_if_zero_token": "supply"
          }
        }
      }
    ]
  }
]
```

## 01688 · .41 Derringer

原码 `03234` · source `DERRINGER_41_01688_ACTION_JSON` · pack `rcore`

**EN**

> Uses (3 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +2 [combat] for this attack. If you succeed by 1 or more, this attack deals +1 damage. Once per turn, if you succeed by 3 or more, you may take an additional action this turn.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "fight",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "ask": {
          "ask_id": "01688:implicit_attack",
          "kind": "target_entity",
          "bind_key": "picked_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "investigator": "controller",
                "test_kind": "attack",
                "enemy": "memory:picked_enemy"
              },
              "inserts": [
                {
                  "at": "after_st_1_frame",
                  "body": [
                    {
                      "flow": {
                        "flow_id": "seq.effect.register",
                        "env": {
                          "bearer": "controller",
                          "lifetime": "duration",
                          "duration": "this_skill_test",
                          "stat": "skill_combat",
                          "op": "add",
                          "value": 2
                        }
                      }
                    }
                  ]
                },
                {
                  "at": "in_st_7_batch",
                  "body": [
                    {
                      "if": {
                        "pred": {
                          "success": true
                        },
                        "then": {
                          "seq": [
                            {
                              "if": {
                                "pred": {
                                  "cmp": {
                                    "left": {
                                      "step": "succeed_by"
                                    },
                                    "op": "ge",
                                    "right": {
                                      "lit": 1
                                    }
                                  }
                                },
                                "then": {
                                  "flow": {
                                    "flow_id": "seq.effect.register",
                                    "env": {
                                      "bearer": "controller",
                                      "lifetime": "duration",
                                      "duration": "this_skill_test",
                                      "plan_kind": "attack_damage",
                                      "op": "add",
                                      "value": 1,
                                      "apply_mode": "consume_choose_one_leg"
                                    }
                                  }
                                },
                                "else": {
                                  "pass": null
                                }
                              }
                            },
                            {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "kind": "damage",
                                  "amount": 1,
                                  "investigator": "controller",
                                  "enemy": "memory:picked_enemy"
                                }
                              }
                            },
                            {
                              "if": {
                                "pred": {
                                  "cmp": {
                                    "left": {
                                      "step": "succeed_by"
                                    },
                                    "op": "ge",
                                    "right": {
                                      "lit": 3
                                    }
                                  }
                                },
                                "then": {
                                  "ask": {
                                    "ask_id": "01688:extra_action",
                                    "kind": "choose_branch",
                                    "bind_key": "extra_action_choice",
                                    "cont": {
                                      "if": {
                                        "pred": {
                                          "eq": [
                                            {
                                              "memory": {
                                                "key": "extra_action_choice"
                                              }
                                            },
                                            {
                                              "lit": "take"
                                            }
                                          ]
                                        },
                                        "then": {
                                          "flow": {
                                            "flow_id": "seq.effect.gain_action",
                                            "env": {
                                              "amount": 1,
                                              "investigator": "controller",
                                              "once_per": "turn"
                                            }
                                          }
                                        },
                                        "else": {
                                          "pass": null
                                        }
                                      }
                                    },
                                    "candidates": {
                                      "options": [
                                        "take",
                                        "skip"
                                      ]
                                    }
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
                          "pass": null
                        }
                      }
                    }
                  ]
                }
              ]
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "ammo",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01689 · Rite of Seeking

原码 `51007` · source `RITE_OF_SEEKING_01689_ACTION_JSON` · pack `rcore`

**EN**

> Uses (3 charges).
> [action] Spend 1 charge: <b>Investigate.</b> Investigate using [willpower] instead of [intellect]. You get +2 [willpower] for this test. If you succeed you discover 1 additional clue at this location. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this test, after this test resolves lose all remaining actions and immediately end your turn.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "investigate",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
            "token": "charge",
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
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "willpower",
            "investigator": "controller",
            "test_kind": "investigation",
            "location": {
              "location_of": {
                "ref": "controller"
              }
            }
          },
          "inserts": [
            {
              "at": "after_st_1_frame",
              "body": [
                {
                  "flow": {
                    "flow_id": "seq.effect.register",
                    "env": {
                      "bearer": "controller",
                      "lifetime": "duration",
                      "duration": "this_skill_test",
                      "stat": "skill_willpower",
                      "op": "add",
                      "value": 2
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.effect.register",
                    "env": {
                      "bearer": "controller",
                      "lifetime": "duration",
                      "duration": "this_skill_test",
                      "plan_kind": "discover_clue_amount",
                      "op": "add",
                      "value": 1
                    }
                  }
                }
              ]
            },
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
                            "location_of": {
                              "ref": "controller"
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
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "charge",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01690 · Scrying

原码 `03236` · pack `rcore`

**EN**

> Uses (3 charges).
> [fast] Exhaust Scrying and spend 1 charge: Look at the top 3 cards of any investigator's deck, or the encounter deck. Return them to the top of that deck, in any order. If a [[Terror]] or [[Omen]] card is among the looked-at cards, take 1 horror.

```json
[
  {
    "ability_id": "free:0",
    "ability_kind": "free",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
      },
      {
        "flow": {
          "flow_id": "seq.effect.spend_token",
          "env": {
            "token": "charge",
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
          "flow_id": "seq.effect.look_at",
          "env": {
            "investigator": "controller",
            "deck_scope": "any_investigator_or_encounter",
            "top": 3,
            "reorder": "true",
            "bind_key": "looked_cards"
          }
        }
      },
      {
        "if": {
          "pred": {
            "any": [
              {
                "includes": [
                  {
                    "proj": {
                      "of": {
                        "memory": {
                          "key": "looked_cards"
                        }
                      },
                      "field": "traits"
                    }
                  },
                  {
                    "lit": "Terror"
                  }
                ]
              },
              {
                "includes": [
                  {
                    "proj": {
                      "of": {
                        "memory": {
                          "key": "looked_cards"
                        }
                      },
                      "field": "traits"
                    }
                  },
                  {
                    "lit": "Omen"
                  }
                ]
              }
            ]
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "amount": 1,
                "target": "controller",
                "kind": "horror"
              }
            }
          },
          "else": "empty"
        }
      }
    ]
  },
  {
    "ability_id": "keyword:uses",
    "ability_kind": "keyword",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_token",
          "env": {
            "token": "charge",
            "amount": 3,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01691 · Aquinnah

原码 `02308` · source `AQUINNAH_01691_REACTION_JSON` · pack `rcore`

**EN**

> [reaction] When an enemy attacks you, exhaust Aquinnah and deal 1 horror to her: Deal that enemy's damage to any enemy at your location, instead. (You still take horror dealt by the attack.)

```json
[
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.enemy.attack",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "eq": [
        {
          "step": "target"
        },
        {
          "ref": "controller"
        }
      ]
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
      },
      {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "target": {
              "ref": "source"
            },
            "kind": "horror"
          }
        }
      }
    ],
    "effects": [
      {
        "ask": {
          "ask_id": "01691:enemy",
          "kind": "target_entity",
          "bind_key": "divert_enemy",
          "candidates": {
            "filter": {
              "entity": "enemy",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "cont": {
            "flow": {
              "flow_id": "seq.replace.instead",
              "env": {
                "target_kind": "attack_damage",
                "sequence": "current",
                "replacement": "seq.effect.deal",
                "amount": {
                  "step": "attack_damage"
                },
                "enemy": "memory:divert_enemy"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01692 · Eucatastrophe

原码 `05324` · source `EUCATASTROPHE_01692_PLAY_JSON` · pack `rcore`

**EN**

> Fast. Play when you reveal a chaos token that would reduce your skill value to 0 during a skill test (including the [auto_fail] token).
> Cancel that token and treat it as an [elder_sign] token, instead.

```json
[
  {
    "ability_id": "play:0",
    "ability_kind": "play",
    "play_form": "fast_timing",
    "hook": {
      "flow_id": "seq.skill_test.st_3_reveal",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "all": [
        {
          "performing_is": "controller"
        },
        {
          "any": [
            {
              "eq": [
                {
                  "step": "token_kind"
                },
                {
                  "lit": "auto_fail"
                }
              ]
            },
            {
              "cmp": {
                "left": {
                  "step": "modified_skill_value"
                },
                "op": "le",
                "right": {
                  "lit": 0
                }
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
          "flow_id": "seq.interrupt.cancel",
          "env": {
            "target_kind": "chaos_token",
            "token": {
              "step": "subject"
            },
            "treat_as": "elder_sign"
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

## 01105 · What's Going On?!

pack `core_encounter`

**EN**

> The lead investigator must decide (choose one): Either each investigator discards 1 card at random from his or her hand, or the lead investigator takes 2 horror.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.agenda.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
        "ask": {
          "ask_id": "01105:lead_choice",
          "kind": "choose_branch",
          "bind_key": "agenda_choice",
          "candidates": {
            "options": [
              "all_discard_random",
              "lead_horror_2"
            ]
          },
          "cont": {
            "if": {
              "pred": {
                "eq": [
                  {
                    "memory": {
                      "key": "agenda_choice"
                    }
                  },
                  {
                    "lit": "all_discard_random"
                  }
                ]
              },
              "then": {
                "flow": {
                  "flow_id": "seq.effect.discard_card",
                  "env": {
                    "investigator": {
                      "each_in": "investigators_in_game"
                    },
                    "zone": "hand",
                    "amount": 1,
                    "random": "true"
                  }
                }
              },
              "else": {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "amount": 2,
                    "target": "lead_investigator",
                    "kind": "horror"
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

## 01106 · Rise of the Ghouls

pack `core_encounter`

**EN**

> Shuffle the encounter discard pile into the encounter deck. Discard cards from the top of the encounter deck until a [[Ghoul]] enemy is discarded. The lead investigator draws that enemy.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.agenda.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.effect.search",
          "env": {
            "investigator": "lead_investigator",
            "deck": "encounter_deck",
            "include_discard": "true",
            "discard_until_trait": "Ghoul",
            "outcome": "draw",
            "shuffle": "true"
          }
        }
      }
    ]
  }
]
```

## 01107 · They're Getting Out!

pack `core_encounter`

**EN**

> <b>Forced</b> - At the end of the enemy phase: Each unengaged [[Ghoul]] enemy moves 1 location towards the Parlor.
> <b>Forced</b> - At the end of the round: Place 1 doom on this agenda for each [[Ghoul]] enemy in the Hallway or Parlor.
> - If the investigators are at Act 1 or 2, they are trapped inside the house as the ghouls tear them apart. <b>(→R3)</b>
> - If the investigators are at Act 3, they barely escape with their lives, allowing the ghouls to run rampant. Each investigator who has not resigned is defeated and suffers 1 physical trauma.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.framework.phase_boundary",
      "slot": "simultaneous",
      "timing_word": "at"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "phase"
            },
            {
              "lit": "enemy"
            }
          ]
        },
        {
          "eq": [
            {
              "step": "boundary"
            },
            {
              "lit": "ends"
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
          "flow_id": "seq.effect.move",
          "env": {
            "move_kind": "move",
            "subject_unengaged_trait": "Ghoul",
            "towards": "01115"
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:1",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.framework.round_boundary",
      "slot": "simultaneous",
      "timing_word": "at"
    },
    "condition": {
      "eq": [
        {
          "step": "boundary"
        },
        {
          "lit": "ends"
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.place_doom",
          "env": {
            "target": {
              "ref": "source"
            },
            "per_ghoul_in": "01112,01115"
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:2",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.agenda.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.scenario.resolution",
          "env": {
            "resolution_act_1_2": "R3",
            "act_3_trauma": 1
          }
        }
      }
    ]
  }
]
```

## 01108 · Trapped

pack `core_encounter`

**EN**

> Put into play the set-aside Hallway, Cellar, Attic, and Parlor.
> Discard each enemy in the Study.
> Place each investigator in the Hallway.
> Remove the Study from the game.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.act.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.zone.move",
          "env": {
            "subjects": "01112,01113,01114,01115",
            "destination": "in_play"
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "each_in": {
                "matching": {
                  "entity": "enemy",
                  "at": {
                    "lit": "01111"
                  },
                  "exclude_massive": false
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
            "move_kind": "move_to",
            "subject": {
              "each_in": "investigators_in_game"
            },
            "destination": "01112"
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.remove_from_game",
          "env": {
            "card": "01111"
          }
        }
      }
    ]
  }
]
```

## 01109 · The Barrier

pack `core_encounter`

**EN**

> <b>Objective</b> - When the round ends, investigators in the hallway may, as a group, spend the requisite number of clues to advance.
> The barrier blocking passage into the parlor has vanished. Reveal the Parlor.
> Put the set-aside Lita Chantler into play in the Parlor.
> Spawn the set-aside Ghoul Priest in the Hallway.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.act.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": "01117",
            "destination": "01115"
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.zone.move",
          "env": {
            "subject": "01116",
            "destination": "01112"
          }
        }
      }
    ]
  }
]
```

## 01110 · What Have You Done?

pack `core_encounter`

**EN**

> <b>Objective</b> - If the Ghoul Priest is Defeated, advance.
> The lead investigator must decide (choose one):
> - It was never much of a home. Burn it down! <b>(→R1)</b>
> - This hell-pit is my home! No way are we burning it! <b>(→R2)</b>

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.act.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
        "ask": {
          "ask_id": "01110:resolution",
          "kind": "choose_branch",
          "bind_key": "res_choice",
          "candidates": {
            "options": [
              "R1",
              "R2"
            ]
          },
          "cont": {
            "flow": {
              "flow_id": "seq.scenario.resolution",
              "env": {
                "resolution": "memory:res_choice"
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
              "step": "destination"
            },
            {
              "location_of": {
                "ref": "source"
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
            "amount": 1,
            "target": {
              "step": "subject"
            },
            "kind": "horror"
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
              "step": "destination"
            },
            {
              "location_of": {
                "ref": "source"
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
            "amount": 1,
            "target": {
              "step": "subject"
            },
            "kind": "damage"
          }
        }
      }
    ]
  }
]
```

## 01115 · Parlor

source `PARLOR_01115_ACTION_JSON` · pack `core_encounter`

**EN**

> [action]: <b>Resign.</b> "This is too much for me!" You run out the front door, fleeing in panic.
> While Lita Chantler is not controlled by a player, she gains: "[action]: <b>Parley.</b> Test [intellect] (4). If you succeed, take control of Lita Chantler."
> The entrance to the Parlor is blocked by a darkly glowing unfathomable barrier. You cannot move into the Parlor.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "resign",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.resign",
          "env": {
            "investigator": "triggerer"
          }
        }
      }
    ]
  }
]
```

## 01117 · Lita Chantler

pack `core_encounter`

**EN**

> While you control Lita Chantler, she gains:
> "Each investigator at your location gets +1 [combat].
> [reaction] When an investigator at your location successfully attacks a [[Monster]] enemy: That investigator deals +1 damage."

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "each_in": {
                "matching": {
                  "entity": "investigator",
                  "at": {
                    "location_of": {
                      "ref": "source"
                    }
                  }
                }
              }
            },
            "lifetime": "while_in_play",
            "stat": "skill_combat",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "reaction:0",
    "ability_kind": "reaction",
    "hook": {
      "flow_id": "seq.skill_test.st_6_determine",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "all": [
        {
          "success": true
        },
        {
          "test_kind": "attack"
        },
        {
          "eq": [
            {
              "location_of": {
                "ref": "performing"
              }
            },
            {
              "location_of": {
                "ref": "source"
              }
            }
          ]
        },
        {
          "includes": [
            {
              "proj": {
                "of": {
                  "step": "target"
                },
                "field": "traits"
              }
            },
            {
              "lit": "Monster"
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "performing",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "plan_kind": "attack_damage",
            "op": "add",
            "value": 1,
            "apply_mode": "consume_choose_one_leg"
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:parley",
    "ability_kind": "action",
    "action_type": "parley",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "not": {
        "controlled_by_player": {
          "ref": "source"
        }
      }
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "intellect",
            "difficulty": 4,
            "test_kind": "parley"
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
                        "flow_id": "seq.effect.take_control",
                        "env": {
                          "card": {
                            "ref": "source"
                          },
                          "controller": "controller"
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
]
```

## 01121a · Predator or Prey?

source `PREDATOR_OR_PREY_01121A_ACTION_JSON` · pack `core_encounter`

**EN**

> [action]: <b>Resign.</b> You don't want to risk taking too long, so you head to safety with the information you've gathered.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "resign",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.resign",
          "env": {
            "investigator": "triggerer"
          }
        }
      }
    ]
  }
]
```

## 01121b · The Masked Hunter

pack `core_encounter`

**EN**

> <b>Spawn</b> - Engaged with Prey.
> <b>Prey</b> - Most clues.
> Hunter.
> The Masked Hunter gets +2 health per investigator.
> While you are engaged with The Masked Hunter, you cannot discover or spend clues.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "forbid_engaged_intent": "discover_or_spend_clues"
          }
        }
      }
    ]
  }
]
```

## 01122 · Time Is Running Short

source `TIME_IS_RUNNING_SHORT_01122_ACTION_JSON` · pack `core_encounter`

**EN**

> [action]: <b>Resign.</b> You don't want to risk taking too long, so you head to safety with the information you've gathered.
> <b>(→R2)</b>

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "resign",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.resign",
          "env": {
            "investigator": "triggerer"
          }
        }
      }
    ]
  }
]
```

## 01123 · Uncovering the Conspiracy

pack `core_encounter`

**EN**

> [action] The investigators spend 2 clues per investigator, as a group: Draw the top card of the Cultist deck.
> <b>Objective</b> - Find as many unique [[Cultist]] enemies as you can and add them to the victory display. If there are 6 unique [[Cultist]] enemies in the victory display, advance. (Note: Not all 6 of them are in the Cultist deck.)
> <b>(→R1)</b>

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_clue",
          "env": {
            "per_investigator": 2,
            "group": "true"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.draw.encounter",
          "env": {
            "amount": 1,
            "deck": "cultist_deck"
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.act.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.scenario.resolution",
          "env": {
            "resolution": "R1"
          }
        }
      }
    ]
  }
]
```

## 01124 · Your House

source `YOUR_HOUSE_01124_ACTION_JSON` · pack `core_encounter`

**EN**

> <b>Forced</b> - When the Ghoul Priest spawns: Spawn it here instead of at its normal location.
> [action]: Draw 1 card and gain 1 resource. (Limit once per turn.)

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
        "and": {
          "left": {
            "flow": {
              "flow_id": "seq.draw.investigator",
              "env": {
                "amount": 1,
                "investigator": "triggerer"
              }
            }
          },
          "right": {
            "flow": {
              "flow_id": "seq.effect.gain_resource",
              "env": {
                "amount": 1,
                "investigator": "triggerer"
              }
            }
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
      "slot": "resolve"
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

## 01127 · Southside

pack `core_encounter`

**EN**

> [action]: Search your deck for an [[Ally]] asset and add it to your hand. Shuffle your deck. (Limit once per game.)

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
          "flow_id": "seq.effect.search",
          "env": {
            "investigator": "triggerer",
            "deck": "investigator_deck",
            "card_type": "asset",
            "trait": "Ally",
            "pick": 1,
            "outcome": "add_to_hand",
            "shuffle": "true"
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
      "slot": "resolve"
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

## 01129 · Miskatonic University

pack `core_encounter`

**EN**

> [action]: Search the top 6 cards of your deck for a [[Tome]] or [[Spell]] card and add it to your hand. Shuffle your deck.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
          "flow_id": "seq.effect.search",
          "env": {
            "investigator": "triggerer",
            "deck": "investigator_deck",
            "top": 6,
            "trait_any": "Tome,Spell",
            "pick": 1,
            "outcome": "add_to_hand",
            "shuffle": "true"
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
      "slot": "resolve"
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
      "slot": "resolve"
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

## 01132 · Easttown

pack `core_encounter`

**EN**

> While you are in Easttown, reduce the cost of each [[Ally]] asset you play by 2.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "each_in": {
                "matching": {
                  "entity": "investigator",
                  "at": {
                    "ref": "source"
                  }
                }
              }
            },
            "lifetime": "while_in_play",
            "play_cost_delta": -2,
            "card_type": "asset",
            "trait": "Ally"
          }
        }
      }
    ]
  }
]
```

## 01133 · Graveyard

source `GRAVEYARD_01133_FORCED_JSON` · pack `core_encounter`

**EN**

> <b>Forced</b> - After you enter the Graveyard: Test [willpower] (3). If you fail, you must either take 2 horror or move to Rivertown.

```json
[
  {
    "ability_id": "forced:0",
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
              "step": "destination"
            },
            {
              "location_of": {
                "ref": "source"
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
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "willpower",
            "difficulty": 3,
            "investigator": {
              "step": "subject"
            }
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "ask": {
                        "ask_id": "01133:fail",
                        "kind": "choose_branch",
                        "bind_key": "fail_choice",
                        "cont": {
                          "if": {
                            "pred": {
                              "eq": [
                                {
                                  "memory": {
                                    "key": "fail_choice"
                                  }
                                },
                                {
                                  "lit": "horror"
                                }
                              ]
                            },
                            "then": {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "amount": 2,
                                  "target": {
                                    "step": "subject"
                                  },
                                  "kind": "horror"
                                }
                              }
                            },
                            "else": {
                              "flow": {
                                "flow_id": "seq.effect.move",
                                "env": {
                                  "move_kind": "move_to",
                                  "subject": {
                                    "step": "subject"
                                  },
                                  "destination": "01125"
                                }
                              }
                            }
                          }
                        },
                        "candidates": {
                          "options": [
                            "horror",
                            "rivertown"
                          ]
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
]
```

## 01134 · Northside

source `NORTHSIDE_01134_ACTION_JSON` · pack `core_encounter`

**EN**

> [action] Spend 5 resources: Gain 2 clues from the token pool. (Group limit once per game.)

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": {
      "group_once_per": "game"
    },
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 5,
            "investigator": "triggerer"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.gain_clue",
          "env": {
            "amount": 2,
            "investigator": "triggerer",
            "source": "token_pool"
          }
        }
      }
    ]
  }
]
```

## 01135 · Hunting Shadow

source `HUNTING_SHADOW_01135_REVELATION_JSON` · pack `core_encounter`

**EN**

> Peril.
> <b>Revelation</b> - You must either (choose one): Spend 1 clue or take 2 damage.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01135:revelation",
          "kind": "choose_branch",
          "bind_key": "revelation_choice",
          "cont": {
            "if": {
              "pred": {
                "eq": [
                  {
                    "memory": {
                      "key": "revelation_choice"
                    }
                  },
                  {
                    "lit": "spend_clue"
                  }
                ]
              },
              "then": {
                "flow": {
                  "flow_id": "seq.effect.spend_clue",
                  "env": {
                    "amount": 1,
                    "investigator": "triggerer"
                  }
                }
              },
              "else": {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "amount": 2,
                    "target": "triggerer",
                    "kind": "damage"
                  }
                }
              }
            }
          },
          "candidates": {
            "options": [
              "spend_clue",
              "take_damage"
            ]
          }
        }
      }
    ]
  }
]
```

## 01136 · False Lead

source `FALSE_LEAD_01136_REVELATION_JSON` · pack `core_encounter`

**EN**

> <b>Revelation</b> - If you have no clues, False Lead gains surge. If you have 1 or more clues, test [intellect] (4). For each point you fail by, place 1 of your clues on your location.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
                    "ref": "triggerer"
                  },
                  "name": "clues"
                }
              },
              "op": "eq",
              "right": {
                "lit": 0
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.register",
              "env": {
                "bearer": "source",
                "lifetime": "duration",
                "duration": "this_revelation",
                "keyword": "surge"
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "intellect",
                "difficulty": 4
              },
              "inserts": [
                {
                  "at": "in_st_7_batch",
                  "body": [
                    {
                      "if": {
                        "pred": {
                          "success": false
                        },
                        "then": {
                          "flow": {
                            "flow_id": "seq.effect.place_clue",
                            "env": {
                              "amount": {
                                "step": "fail_by"
                              },
                              "from": "triggerer",
                              "to": {
                                "location_of": {
                                  "ref": "triggerer"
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
        }
      }
    ]
  }
]
```

## 01137 · "Wolf-Man" Drew

pack `core_encounter`

**EN**

> <b>Spawn</b> - Downtown.
> <b>Forced</b> - When "Wolf-Man" Drew attacks: Heal 1 damage from him.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.enemy.attack",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.effect.heal",
          "env": {
            "kind": "damage",
            "amount": 1,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01138 · Herman Collins

pack `core_encounter`

**EN**

> <b>Spawn</b> - Graveyard.
> [action] Choose and discard 4 cards from your hand: <b>Parley.</b> Add Herman Collins to the victory display.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "parley",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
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
            "investigator": "triggerer",
            "zone": "hand",
            "amount": 4
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": "victory_display"
          }
        }
      }
    ]
  }
]
```

## 01139 · Peter Warren

pack `core_encounter`

**EN**

> <b>Spawn</b> - Miskatonic University.
> [action] Spend 2 clues: <b>Parley.</b> Add Peter Warren to the victory display.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "parley",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_clue",
          "env": {
            "amount": 2,
            "investigator": "triggerer"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": "victory_display"
          }
        }
      }
    ]
  }
]
```

## 01140 · Victoria Devereux

pack `core_encounter`

**EN**

> <b>Spawn</b> - Northside.
> [action] Spend 5 resources: <b>Parley.</b> Add Victoria Devereux to the victory display.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "parley",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_resources",
          "env": {
            "amount": 5,
            "investigator": "triggerer"
          }
        }
      }
    ],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": "victory_display"
          }
        }
      }
    ]
  }
]
```

## 01141 · Ruth Turner

pack `core_encounter`

**EN**

> <b>Spawn</b> - St. Mary's Hospital.
> <b>Forced</b> - After Ruth Turner is evaded: Add her to the victory display.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.effect.evade",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": "victory_display"
          }
        }
      }
    ]
  }
]
```

## 01143 · The Arkham Woods

pack `core_encounter`

**EN**

> Shuffle the encounter discard pile into the encounter deck and discard cards from the top until a [[Monster]] enemy is discarded. Spawn that enemy at the Main Path. Then, place 1 doom on that enemy.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.agenda.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
        "then": {
          "before": {
            "flow": {
              "flow_id": "seq.effect.search",
              "env": {
                "deck": "encounter_deck",
                "include_discard": "true",
                "discard_until_trait": "Monster",
                "spawn_at": "01149",
                "bind_picked": "spawned_monster"
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.place_doom",
              "env": {
                "amount": 1,
                "target": "memory:spawned_monster"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01144 · The Ritual Begins

pack `core_encounter`

**EN**

> Each enemy gets +1 fight and +1 evade.
> In player order, each investigator must test [willpower] (6). Each investigator who fails must search the collection for a random basic [[Madness]] weakness and add it to his or her hand.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "each_in": {
                "matching": {
                  "entity": "enemy",
                  "zones": [
                    "play"
                  ]
                }
              }
            },
            "lifetime": "while_in_play",
            "stat": "enemy_fight",
            "op": "add",
            "value": 1
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "each_in": {
                "matching": {
                  "entity": "enemy",
                  "zones": [
                    "play"
                  ]
                }
              }
            },
            "lifetime": "while_in_play",
            "stat": "enemy_evade",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.agenda.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "willpower",
            "difficulty": 6,
            "investigator": {
              "each_in": "investigators_in_game"
            }
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.effect.search",
                        "env": {
                          "deck": "collection",
                          "trait": "Madness",
                          "weakness": "true",
                          "outcome": "add_to_hand"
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
]
```

## 01145 · Vengeance Awaits

pack `core_encounter`

**EN**

> <b>Forced</b> - When this agenda advances:
> - If the investigators are at Act 1, put the set-aside Ritual Site into play and spawn the set-aside Umôrdhoth there.
> - If the investigators are at Act 2 or 3, discard all enemies at the Ritual Site and spawn the set-aside Umôrdhoth there.
> <b>Revelation</b> - Replace the current Act and Agenda with The Devourer Below. This card is both the current Act and the current Agenda.
> <b>Objective</b> - If Umôrdhoth is defeated, <b>(→R2)</b>

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.agenda.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": "01157",
            "destination": "01156",
            "ensure_location": "01156",
            "on_defeat_resolution": "R2"
          }
        }
      }
    ]
  }
]
```

## 01146 · Investigating the Trail

pack `core_encounter`

**EN**

> Put the set-aside Ritual Site into play if it is not already in play.
> Search the collection for each enemy recorded in your Campaign Log under "Cultists Who Got Away," and spawn those enemies at the Main Path.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.act.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": "01156",
            "destination": "in_play"
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.search",
          "env": {
            "deck": "collection",
            "campaign_log_key": "cultists_who_got_away",
            "spawn_at": "01149"
          }
        }
      }
    ]
  }
]
```

## 01147 · Into the Darkness

pack `core_encounter`

**EN**

> <b>Objective</b> - If an investigator enters the Ritual Site, advance.
> Shuffle the encounter discard pile into the encounter deck. Discard cards from the top of the encounter deck until 1 enemy is discarded (2 enemies instead if there are 3 or more players in the game). Spawn each discarded enemy at the Ritual Site.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.act.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.effect.search",
          "env": {
            "deck": "encounter_deck",
            "include_discard": "true",
            "discard_until_enemy_count": "1_or_2_if_3p",
            "spawn_at": "01156"
          }
        }
      }
    ]
  }
]
```

## 01148 · Disrupting the Ritual

pack `core_encounter`

**EN**

> [action] Spend 1 clue: Test [willpower] (3) or [agility] (3). If you succeed, place 1 clue on this Act.
> <b>Objective</b> - If there are 2 clues per investigator on this Act, advance.
> <b>(→R1)</b>

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [
      {
        "flow": {
          "flow_id": "seq.effect.spend_clue",
          "env": {
            "amount": 1,
            "investigator": "triggerer"
          }
        }
      }
    ],
    "effects": [
      {
        "ask": {
          "ask_id": "01148:skill_choice",
          "kind": "choose_branch",
          "bind_key": "ritual_skill",
          "candidates": {
            "options": [
              "willpower",
              "agility"
            ]
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "memory:ritual_skill",
                "difficulty": 3,
                "investigator": "triggerer"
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
                            "flow_id": "seq.effect.place_clue",
                            "env": {
                              "amount": 1,
                              "to": {
                                "ref": "source"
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
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.act.advance",
      "slot": "resolve"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.scenario.resolution",
          "env": {
            "resolution": "R1"
          }
        }
      }
    ]
  }
]
```

## 01149 · Main Path

source `MAIN_PATH_01149_ACTION_JSON` · pack `core_encounter`

**EN**

> The Main Path is connected to each other [[Woods]] location.
> [action]: <b>Resign.</b> "There's nothing we can do to stop them!" You flee from the woods, leaving Arkham to its grisly fate.

```json
[
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "action_type": "resign",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.resign",
          "env": {
            "investigator": "triggerer"
          }
        }
      }
    ]
  }
]
```

## 01150 · Arkham Woods

source `ARKHAM_WOODS_01150_FORCED_JSON` · pack `core_encounter`

**EN**

> <b>Forced</b> - After you enter this location: Test [willpower] (4). If you fail, take 1 damage and 1 horror.

```json
[
  {
    "ability_id": "forced:0",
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
              "step": "destination"
            },
            {
              "location_of": {
                "ref": "source"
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
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "willpower",
            "difficulty": 4,
            "investigator": {
              "step": "subject"
            }
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "and": {
                        "left": {
                          "flow": {
                            "flow_id": "seq.effect.deal",
                            "env": {
                              "amount": 1,
                              "target": {
                                "step": "subject"
                              },
                              "kind": "damage"
                            }
                          }
                        },
                        "right": {
                          "flow": {
                            "flow_id": "seq.effect.deal",
                            "env": {
                              "amount": 1,
                              "target": {
                                "step": "subject"
                              },
                              "kind": "horror"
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
]
```

## 01151 · Arkham Woods

pack `core_encounter`

**EN**

> <b>Forced</b> - When you move out of this location: Test [intellect] (3). If you fail, cancel the effects of the move.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.effect.move",
      "slot": "simultaneous",
      "timing_word": "when"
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
              "step": "origin"
            },
            {
              "location_of": {
                "ref": "source"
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
          "flow_id": "seq.skill_test",
          "env": {
            "skill": "intellect",
            "difficulty": 3,
            "investigator": {
              "step": "subject"
            }
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.interrupt.cancel",
                        "env": {
                          "target_kind": "sequence",
                          "sequence": "current"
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
]
```

## 01152 · Arkham Woods

pack `core_encounter`

**EN**

> This location is investigated using [willpower] instead of the skill indicated by the investigation attempt.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "investigation_skill_override": "willpower"
          }
        }
      }
    ]
  }
]
```

## 01153 · Arkham Woods

pack `core_encounter`

**EN**

> This location is investigated using [agility] instead of the skill indicated by the investigation attempt.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "investigation_skill_override": "agility"
          }
        }
      }
    ]
  }
]
```

## 01154 · Arkham Woods

pack `core_encounter`

**EN**

> This location is investigated using [combat] instead of the skill indicated by the investigation attempt.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "investigation_skill_override": "combat"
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
      "slot": "resolve"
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

## 01156 · Ritual Site

pack `core_encounter`

**EN**

> <b>Forced</b> - At the end of the round, if there are fewer than 2 clues per investigator on Ritual Site: Add clues to it until it has 2 clues per investigator on it.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.framework.round_boundary",
      "slot": "simultaneous",
      "timing_word": "at"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "boundary"
            },
            {
              "lit": "ends"
            }
          ]
        },
        {
          "cmp": {
            "left": {
              "char": {
                "of": {
                  "ref": "source"
                },
                "name": "clues"
              }
            },
            "op": "lt",
            "right": {
              "mul": [
                {
                  "count": {
                    "set": "investigators_in_game"
                  }
                },
                {
                  "lit": 2
                }
              ]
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
          "flow_id": "seq.effect.place_clue",
          "env": {
            "to": {
              "ref": "source"
            },
            "fill_to_per_investigator": 2
          }
        }
      }
    ]
  }
]
```

## 01157 · Umôrdhoth

pack `core_encounter`

**EN**

> Hunter. Massive.
> Umôrdhoth gets +4 health per investigator.
> <b>Forced</b> - At the end of each investigator's turn: Ready Umôrdhoth.
> [action] If you control Lita Chantler: "It's only after her!" You throw Lita to Umôrdhoth in order to spare your lives. <b>(→R3)</b>

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.turn.end",
      "slot": "simultaneous",
      "timing_word": "at"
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
              "ref": "source"
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "cmp": {
        "left": {
          "count": {
            "set": {
              "matching": {
                "entity": "card",
                "zones": [
                  "play"
                ],
                "owned_by": {
                  "ref": "triggerer"
                },
                "card_code": "01117"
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
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.scenario.resolution",
          "env": {
            "resolution": "R3"
          }
        }
      }
    ]
  }
]
```

## 01158 · Umôrdhoth's Wrath

pack `core_encounter`

**EN**

> <b>Revelation</b> - Test [willpower] (5). For each point you fail by, you must either (choose one): Choose and discard a card from your hand, or take 1 damage and 1 horror.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
            "skill": "willpower",
            "difficulty": 5,
            "investigator": "triggerer"
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "repeat": {
                        "times": {
                          "step": "fail_by"
                        },
                        "body": [
                          {
                            "ask": {
                              "ask_id": "01158:fail_point",
                              "kind": "choose_branch",
                              "bind_key": "wrath_choice",
                              "candidates": {
                                "options": [
                                  "discard_hand",
                                  "damage_and_horror"
                                ]
                              },
                              "cont": {
                                "if": {
                                  "pred": {
                                    "eq": [
                                      {
                                        "memory": {
                                          "key": "wrath_choice"
                                        }
                                      },
                                      {
                                        "lit": "discard_hand"
                                      }
                                    ]
                                  },
                                  "then": {
                                    "ask": {
                                      "ask_id": "01158:discard_card",
                                      "kind": "target_entity",
                                      "bind_key": "picked_card",
                                      "candidates": {
                                        "filter": {
                                          "entity": "card",
                                          "zones": [
                                            "hand"
                                          ],
                                          "owned_by": {
                                            "ref": "triggerer"
                                          }
                                        }
                                      },
                                      "cont": {
                                        "flow": {
                                          "flow_id": "seq.effect.discard_card",
                                          "env": {
                                            "card": "memory:picked_card"
                                          }
                                        }
                                      }
                                    }
                                  },
                                  "else": {
                                    "and": {
                                      "left": {
                                        "flow": {
                                          "flow_id": "seq.effect.deal",
                                          "env": {
                                            "amount": 1,
                                            "target": "triggerer",
                                            "kind": "damage"
                                          }
                                        }
                                      },
                                      "right": {
                                        "flow": {
                                          "flow_id": "seq.effect.deal",
                                          "env": {
                                            "amount": 1,
                                            "target": "triggerer",
                                            "kind": "horror"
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
]
```

## 01162 · Grasping Hands

source `GRASPING_HANDS_01162_REVELATION_JSON` · pack `core_encounter`

**EN**

> <b>Revelation</b> - Test [agility] (3). For each point you fail by, take 1 damage.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
            "skill": "agility",
            "difficulty": 3
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.effect.deal",
                        "env": {
                          "amount": {
                            "step": "fail_by"
                          },
                          "target": "triggerer",
                          "kind": "damage"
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
]
```

## 01163 · Rotting Remains

source `ROTTING_REMAINS_01163_REVELATION_JSON` · pack `core_encounter`

**EN**

> <b>Revelation</b> - Test [willpower] (3). For each point you fail by, take 1 horror.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
            "skill": "willpower",
            "difficulty": 3
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.effect.deal",
                        "env": {
                          "amount": {
                            "step": "fail_by"
                          },
                          "target": "triggerer",
                          "kind": "horror"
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
]
```

## 01164 · Frozen in Fear

pack `core_encounter`

**EN**

> <b>Revelation</b> - Put Frozen in Fear into play in your threat area.
> The first time you perform one of the following actions (move, fight, or evade) each round, it costs 1 additional action.
> <b>Forced</b> - At the end of your turn: Test [willpower] (3). If you succeed, discard Frozen in Fear.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "triggerer"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "triggerer",
            "lifetime": "while_in_play",
            "first_action_extra_cost": "move,fight,evade",
            "extra_actions": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.turn.end",
      "slot": "simultaneous",
      "timing_word": "at"
    },
    "condition": {
      "eq": [
        {
          "ref": "triggerer"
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
            "skill": "willpower",
            "difficulty": 3,
            "investigator": "triggerer"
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
                        "flow_id": "seq.effect.discard_card",
                        "env": {
                          "card": {
                            "ref": "source"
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
]
```

## 01165 · Dissonant Voices

pack `core_encounter`

**EN**

> <b>Revelation</b> - Put Dissonant Voices into play in your threat area.
> You cannot play assets or events.
> <b>Forced</b> - At the end of the round: Discard Dissonant Voices.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "triggerer"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "triggerer",
            "lifetime": "while_in_play",
            "forbid_intent": "play_asset_or_event"
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.framework.round_boundary",
      "slot": "simultaneous",
      "timing_word": "at"
    },
    "condition": {
      "eq": [
        {
          "step": "boundary"
        },
        {
          "lit": "ends"
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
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
            "flow": {
              "flow_id": "seq.effect.place_doom",
              "env": {
                "amount": 1,
                "target": "current_agenda"
              }
            }
          },
          "then": {
            "flow": {
              "flow_id": "seq.agenda.advance",
              "env": {}
            }
          }
        }
      }
    ]
  }
]
```

## 01167 · Crypt Chill

pack `core_encounter`

**EN**

> <b>Revelation</b> - Test [willpower] (4). If you fail, choose and discard 1 asset you control (if you cannot, take 2 damage instead).

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
            "skill": "willpower",
            "difficulty": 4,
            "investigator": "triggerer"
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "if": {
                        "pred": {
                          "cmp": {
                            "left": {
                              "count": {
                                "set": {
                                  "matching": {
                                    "entity": "card",
                                    "zones": [
                                      "play"
                                    ],
                                    "card_types": [
                                      "asset"
                                    ],
                                    "owned_by": {
                                      "ref": "triggerer"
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
                          "ask": {
                            "ask_id": "01167:discard_asset",
                            "kind": "target_entity",
                            "bind_key": "picked_asset",
                            "candidates": {
                              "filter": {
                                "entity": "card",
                                "zones": [
                                  "play"
                                ],
                                "card_types": [
                                  "asset"
                                ],
                                "owned_by": {
                                  "ref": "triggerer"
                                }
                              }
                            },
                            "cont": {
                              "flow": {
                                "flow_id": "seq.effect.discard_card",
                                "env": {
                                  "card": "memory:picked_asset"
                                }
                              }
                            }
                          }
                        },
                        "else": {
                          "flow": {
                            "flow_id": "seq.effect.deal",
                            "env": {
                              "amount": 2,
                              "target": "triggerer",
                              "kind": "damage"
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
]
```

## 01168 · Obscuring Fog

pack `core_encounter`

**EN**

> <b>Revelation</b> - Attach to your location. Limit 1 per location.
> Attached location gets +2 shroud.
> <b>Forced</b> - After attached location is successfully investigated: Discard Obscuring Fog.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.effect.attach",
          "env": {
            "card": {
              "ref": "source"
            },
            "target": {
              "location_of": {
                "ref": "triggerer"
              }
            },
            "limit_per_location": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "location_of": {
                "ref": "source"
              }
            },
            "lifetime": "while_in_play",
            "stat": "shroud",
            "op": "add",
            "value": 2
          }
        }
      }
    ]
  },
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.skill_test.st_6_determine",
      "slot": "after",
      "timing_word": "after"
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
          "eq": [
            {
              "step": "location"
            },
            {
              "location_of": {
                "ref": "source"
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
          "flow_id": "seq.effect.discard_card",
          "env": {
            "card": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01169 · Acolyte

pack `core_encounter`

**EN**

> <b>Spawn</b> - Any empty location.
> <b>Forced</b> - After Acolyte enters play: Place 1 doom on it.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.zone.move",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "subject"
            },
            {
              "ref": "source"
            }
          ]
        },
        {
          "eq": [
            {
              "zone_of": {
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
              "zone_of": {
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
        "flow": {
          "flow_id": "seq.effect.place_doom",
          "env": {
            "amount": 1,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01170 · Wizard of the Order

pack `core_encounter`

**EN**

> <b>Spawn</b> - Any empty location.
> Retaliate.
> <b>Forced</b> - At the end of the mythos phase: Place 1 doom on Wizard of the Order.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.framework.phase_boundary",
      "slot": "simultaneous",
      "timing_word": "at"
    },
    "condition": {
      "all": [
        {
          "eq": [
            {
              "step": "phase"
            },
            {
              "lit": "mythos"
            }
          ]
        },
        {
          "eq": [
            {
              "step": "boundary"
            },
            {
              "lit": "ends"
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
          "flow_id": "seq.effect.place_doom",
          "env": {
            "amount": 1,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01171 · Mysterious Chanting

pack `core_encounter`

**EN**

> <b>Revelation</b> - Place 2 doom on the nearest [[Cultist]] enemy. If there are no [[Cultist]] enemies in play, search the encounter deck and discard pile for a [[Cultist]] enemy and draw it. Shuffle the encounter deck.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
                "count": {
                  "set": {
                    "matching": {
                      "entity": "enemy",
                      "zones": [
                        "play"
                      ],
                      "traits": [
                        "Cultist"
                      ]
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
              "flow_id": "seq.effect.place_doom",
              "env": {
                "amount": 2,
                "target_nearest_trait": "Cultist"
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.search",
              "env": {
                "area": "encounter_deck_and_discard",
                "filter_trait": "Cultist",
                "take_count": 1,
                "then_draw": "true",
                "shuffle": "encounter_deck"
              }
            }
          }
        }
      }
    ]
  }
]
```

## 01172 · Hunting Nightgaunt

pack `core_encounter`

**EN**

> Hunter.
> While attempting to evade Hunting Nightgaunt, double the negative modifier of each revealed chaos token.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "test_kind": "evasion_attempt"
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "double_negative_chaos_modifiers": "true"
          }
        }
      }
    ]
  }
]
```

## 01173 · On Wings of Darkness

pack `core_encounter`

**EN**

> <b>Revelation</b> - Test [agility] (4). If you fail, take 1 damage and 1 horror. Then, disengage from each non-[[Nightgaunt]] enemy engaged with you and move to a [[Central]] location.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
            "skill": "agility",
            "difficulty": 4,
            "investigator": "triggerer"
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "then": {
                        "before": {
                          "and": {
                            "left": {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "amount": 1,
                                  "target": "triggerer",
                                  "kind": "damage"
                                }
                              }
                            },
                            "right": {
                              "flow": {
                                "flow_id": "seq.effect.deal",
                                "env": {
                                  "amount": 1,
                                  "target": "triggerer",
                                  "kind": "horror"
                                }
                              }
                            }
                          }
                        },
                        "then": {
                          "and": {
                            "left": {
                              "flow": {
                                "flow_id": "seq.effect.disengage",
                                "env": {
                                  "investigator": "triggerer",
                                  "exclude_trait": "Nightgaunt"
                                }
                              }
                            },
                            "right": {
                              "ask": {
                                "ask_id": "01173:central_loc",
                                "kind": "target_entity",
                                "bind_key": "picked_location",
                                "candidates": {
                                  "filter": {
                                    "entity": "location",
                                    "traits": [
                                      "Central"
                                    ]
                                  }
                                },
                                "cont": {
                                  "flow": {
                                    "flow_id": "seq.effect.move",
                                    "env": {
                                      "move_kind": "move_to",
                                      "subject": "triggerer",
                                      "destination": "memory:picked_location"
                                    }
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
          ]
        }
      }
    ]
  }
]
```

## 01174 · Locked Door

pack `core_encounter`

**EN**

> <b>Revelation</b> - Attach to the location with the most clues, and without a Locked Door attached.
> The attached location cannot be investigated.
> [action]: Test [combat] (4) to break down the door or [agility] (4) to pick the locks. If you succeed, discard Locked Door.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.effect.attach",
          "env": {
            "card": {
              "ref": "source"
            },
            "target_most_clues_without": "01174"
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "location_of": {
                "ref": "source"
              }
            },
            "lifetime": "while_in_play",
            "forbid_intent": "investigate"
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01174:skill_choice",
          "kind": "choose_branch",
          "bind_key": "door_skill",
          "candidates": {
            "options": [
              "combat",
              "agility"
            ]
          },
          "cont": {
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "memory:door_skill",
                "difficulty": 4,
                "investigator": "triggerer"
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
                            "flow_id": "seq.effect.discard_card",
                            "env": {
                              "card": {
                                "ref": "source"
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
        }
      }
    ]
  }
]
```

## 01175 · Screeching Byakhee

pack `core_encounter`

**EN**

> <b>Prey</b> - Lowest remaining sanity.
> Hunter.
> While engaged with an investigator with remaining sanity 4 or fewer, Screeching Byakhee gets +1 fight and +1 evade.

```json
[
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
      "slot": "resolve"
    },
    "condition": {
      "cmp": {
        "left": {
          "count": {
            "set": {
              "matching": {
                "entity": "investigator",
                "engaged_with": {
                  "ref": "source"
                },
                "max_remaining_sanity": 4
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
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "stat": "enemy_fight",
            "op": "add",
            "value": 1
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": {
              "ref": "source"
            },
            "lifetime": "while_in_play",
            "stat": "enemy_evade",
            "op": "add",
            "value": 1
          }
        }
      }
    ]
  }
]
```

## 01176 · The Yellow Sign

pack `core_encounter`

**EN**

> <b>Revelation</b> - Test [willpower] (4). If you fail, take 2 horror and search your deck for a [[Madness]] weakness. Draw that card and shuffle your deck.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
            "skill": "willpower",
            "difficulty": 4,
            "investigator": "triggerer"
          },
          "inserts": [
            {
              "at": "in_st_7_batch",
              "body": [
                {
                  "if": {
                    "pred": {
                      "success": false
                    },
                    "then": {
                      "and": {
                        "left": {
                          "flow": {
                            "flow_id": "seq.effect.deal",
                            "env": {
                              "amount": 2,
                              "target": "triggerer",
                              "kind": "horror"
                            }
                          }
                        },
                        "right": {
                          "flow": {
                            "flow_id": "seq.effect.search",
                            "env": {
                              "investigator": "triggerer",
                              "deck": "investigator_deck",
                              "trait": "Madness",
                              "weakness": "true",
                              "pick": 1,
                              "outcome": "draw",
                              "shuffle": "true"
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
]
```

## 01177 · Yithian Observer

pack `core_encounter`

**EN**

> <b>Prey</b> - Fewest cards in hand.
> <b>Forced</b> - When Yithian Observer attacks you: Discard 1 card at random from your hand. If you cannot, Yithian Observer deals +1 damage and +1 horror for this attack.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.enemy.attack",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
        "if": {
          "pred": {
            "cmp": {
              "left": {
                "count": {
                  "set": {
                    "cards_in_hand_of": {
                      "step": "target"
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
                "investigator": {
                  "step": "target"
                },
                "zone": "hand",
                "amount": 1,
                "random": "true"
              }
            }
          },
          "else": {
            "and": {
              "left": {
                "flow": {
                  "flow_id": "seq.effect.register",
                  "env": {
                    "bearer": {
                      "ref": "source"
                    },
                    "lifetime": "duration",
                    "duration": "this_attack",
                    "plan_kind": "attack_damage",
                    "op": "add",
                    "value": 1
                  }
                }
              },
              "right": {
                "flow": {
                  "flow_id": "seq.effect.register",
                  "env": {
                    "bearer": {
                      "ref": "source"
                    },
                    "lifetime": "duration",
                    "duration": "this_attack",
                    "plan_kind": "attack_horror",
                    "op": "add",
                    "value": 1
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

## 01178 · Offer of Power

pack `core_encounter`

**EN**

> Peril.
> <b>Revelation</b> - You must either (choose one): draw 2 cards and place 2 doom on the current agenda (this effect can cause the current agenda to advance), or take 2 horror.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
      "slot": "resolve"
    },
    "condition": {
      "always": null
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "ask": {
          "ask_id": "01178:choice",
          "kind": "choose_branch",
          "bind_key": "power_choice",
          "candidates": {
            "options": [
              "draw_and_doom",
              "take_horror"
            ]
          },
          "cont": {
            "if": {
              "pred": {
                "eq": [
                  {
                    "memory": {
                      "key": "power_choice"
                    }
                  },
                  {
                    "lit": "draw_and_doom"
                  }
                ]
              },
              "then": {
                "and": {
                  "left": {
                    "flow": {
                      "flow_id": "seq.draw.investigator",
                      "env": {
                        "amount": 2,
                        "investigator": "triggerer"
                      }
                    }
                  },
                  "right": {
                    "then": {
                      "before": {
                        "flow": {
                          "flow_id": "seq.effect.place_doom",
                          "env": {
                            "amount": 2,
                            "target": "current_agenda"
                          }
                        }
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.agenda.advance",
                          "env": {}
                        }
                      }
                    }
                  }
                }
              },
              "else": {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "amount": 2,
                    "target": "triggerer",
                    "kind": "horror"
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

## 01179 · Relentless Dark Young

pack `core_encounter`

**EN**

> <b>Prey</b> - Lowest [agility].
> <b>Forced</b> - At the end of the round: Heal 2 damage from Relentless Dark Young.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.framework.round_boundary",
      "slot": "simultaneous",
      "timing_word": "at"
    },
    "condition": {
      "eq": [
        {
          "step": "boundary"
        },
        {
          "lit": "ends"
        }
      ]
    },
    "limit": "unlimited",
    "costs": [],
    "effects": [
      {
        "flow": {
          "flow_id": "seq.effect.heal",
          "env": {
            "kind": "damage",
            "amount": 2,
            "target": {
              "ref": "source"
            }
          }
        }
      }
    ]
  }
]
```

## 01180 · Goat Spawn

pack `core_encounter`

**EN**

> Hunter. Retaliate.
> <b>Forced</b> - When Goat Spawn is defeated: Each investigator at this location takes 1 horror.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.enemy.defeat",
      "slot": "simultaneous",
      "timing_word": "when"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "target": {
              "each_in": {
                "matching": {
                  "entity": "investigator",
                  "at": {
                    "location_of": {
                      "ref": "source"
                    }
                  }
                }
              }
            },
            "kind": "horror"
          }
        }
      }
    ]
  }
]
```

## 01181 · Young Deep One

pack `core_encounter`

**EN**

> <b>Prey</b> - Lowest [combat].
> Hunter.
> <b>Forced</b> - After Young Deep One engages you: Take 1 horror.

```json
[
  {
    "ability_id": "forced:0",
    "ability_kind": "forced",
    "hook": {
      "flow_id": "seq.engage",
      "slot": "after",
      "timing_word": "after"
    },
    "condition": {
      "eq": [
        {
          "step": "subject"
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
          "flow_id": "seq.effect.deal",
          "env": {
            "amount": 1,
            "target": {
              "step": "target"
            },
            "kind": "horror"
          }
        }
      }
    ]
  }
]
```

## 01182 · Dreams of R'lyeh

pack `core_encounter`

**EN**

> <b>Revelation</b> - Put Dreams of R'lyeh into play in your threat area.
> You get -1 [willpower] and -1 sanity.
> [action]: Test [willpower] (3). If you succeed, Discard Dreams of R'lyeh.

```json
[
  {
    "ability_id": "revelation:0",
    "ability_kind": "revelation",
    "hook": {
      "flow_id": "seq.encounter.revelation",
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
          "flow_id": "seq.zone.move",
          "env": {
            "subject": {
              "ref": "source"
            },
            "destination": {
              "threat_area_of": {
                "ref": "triggerer"
              }
            }
          }
        }
      }
    ]
  },
  {
    "ability_id": "constant:0",
    "ability_kind": "constant",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "triggerer",
            "lifetime": "while_in_play",
            "stat": "skill_willpower",
            "op": "sub",
            "value": 1
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "triggerer",
            "lifetime": "while_in_play",
            "stat": "sanity",
            "op": "sub",
            "value": 1
          }
        }
      }
    ]
  },
  {
    "ability_id": "action:0",
    "ability_kind": "action",
    "hook": {
      "flow_id": "seq.ability.resolve",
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
            "skill": "willpower",
            "difficulty": 3,
            "investigator": "triggerer"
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
                        "flow_id": "seq.effect.discard_card",
                        "env": {
                          "card": {
                            "ref": "source"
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
]
```
