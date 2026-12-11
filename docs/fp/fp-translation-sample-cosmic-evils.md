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
| hook | `(seq.encounter.revelation, RESOLVE)` |
| effect | **Ask** `choose_branch`（must）→ If → agenda Nest **或** Seq(直伤, 直恐, register surge) |
| Ask kind | pi-catalog **`choose_branch`**（非自造 `choice_must` 糖名） |
| Direct | Nest env `direct: "true"`（Direct Assign 基线由运行时读） |
| 推进句 | agenda 支：`place_doom` **然后** `seq.agenda.advance` explicit（放置不默认推进；禁 env 糖） |

---

## 3. AbilitySpecIr（节选）

```json
{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": { "flow_id": "seq.encounter.revelation", "slot": "RESOLVE" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12124:revelation",
        "kind": "choose_branch",
        "candidates": { "options": ["agenda", "punish"] },
        "bind_key": "revelation_choice",
        "cont": {
          "if": {
            "pred": {
              "eq": [
                { "memory": "revelation_choice" },
                { "lit": "agenda" }
              ]
            },
            "then": {
              "seq": [
                {
                  "flow": {
                    "flow_id": "seq.effect.place_doom",
                    "env": {
                      "amount": 1,
                      "target": "current_agenda"
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.agenda.advance",
                    "env": {
                      "source": "card_effect",
                      "explicit": "true"
                    }
                  }
                }
              ]
            },
            "else": {
              "seq": [
                { "flow": { "flow_id": "seq.effect.take_damage", "env": { "amount": 1, "investigator": "controller", "direct": true } } },
                { "flow": { "flow_id": "seq.effect.take_horror", "env": { "amount": 1, "investigator": "controller", "direct": true } } },
                { "flow": { "flow_id": "seq.effect.register", "env": { "template": "keyword_surge", "bearer": "self" } } }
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
