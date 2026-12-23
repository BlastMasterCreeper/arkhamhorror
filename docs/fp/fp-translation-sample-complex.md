# FP 卡面转译样例 · 12126 Forbidden Secrets（复杂）

> **任务**：AHLP-105 续 · 比 [fp-translation-sample.md](fp-translation-sample.md)（12004）更厚的封闭 IR  
> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md)（含 `AbilityKind=free`；本卡用 `revelation`）· prefs（时点≠条件 · test_kind · `ST_6_DETERMINE` · 禁糖）· design/07 §3.3 · skill-test-st7 · design/20–21  
> **硬要求**：封闭 IR；`hook` / `condition` / `effect` 真拆；禁 `successfully_*` 糖；ST.7 fail-by **不**挂 ST.6 reaction，也 **不**放在 Nest pop 后父 Seq  
> **Round-trip**：`arkham_rules::ability_ir`（PR #191 基线 + 本样例 CondAtom/Nest 白名单扩表）

---

## 1. 选卡

| | |
|---|---|
| **卡号** | **12126** Forbidden Secrets（禁忌密辛） |
| **能力** | 显现：无 clue → gains surge；否则智力(3)，每差 1 点 must 选放 clue **或** 承受 1 恐惧 |
| **为何不选 12160 / Chuck** | 12160：Seq+If，无 PI / ST.7。Chuck 09072：Constant 额外打出路径 + 打出正文（`play`）多单元，见 [fp-translation-sample-event.md](fp-translation-sample-event.md) §7；本样专钉显现 If/ST.7。 |
| **个人版** | `personal-card-text` **无**专条 → ArkhamDB / 印刷为准 |
| **仓库已译** | `compiled_abilities` · `if_else` + `skill_test` + `st7.on_fail_by_each` + `choice_must`（status: partial） |

---

## 2. 原文

**EN**

> **Revelation** – If you have no clues, Forbidden Secrets gains surge. Otherwise, test \[intellect\] (3). For each point you fail by, you must either place 1 of your clues on your location, or take 1 horror.

**ZH（ArkhamDB 简中对照）**

> **显现** – 若你没有线索，禁忌密辛获得涌动。否则，进行一次智力(3)技能检定。你每有1点差值，你必须将你的1线索放置在你的地点，或承受1点恐惧。

---

## 3. 复杂度点（相对 12004）

| # | 点 | 12004 | 12126 |
|---|---|---|---|
| 1 | **AbilityKind** | `reaction` | `revelation` |
| 2 | **Hook** | `(seq.skill_test.st_6_determine, after, timing_word=after)` | `(seq.encounter.revelation, resolve)` — 时点由显现入口给，**不是**正文 If |
| 3 | **Ability.condition vs effect If** | 成功∧investigation 在 **L3 condition** | Ability.condition=`Always`；正文 If = **effect 内 Cond**（`investigator_has_no_clues`） |
| 4 | **If / 互斥支** | 无 | then register surge · else **`skill_test`** 叶 |
| 5 | **叶** | 单抽牌 flow | `flow` register + `skill_test` +（ST.7）`place_clue` / `deal` |
| 6 | **PI（Ask）** | 无 | ST.7 `choice_must`（must · dry-run 过滤） |
| 7 | **ST.7 plan** | 无（反应在 ST.6） | `on_fail_by_each` × `fail_by`；**禁止**当 ST.6 hook / 父 Seq 后缀 |
| 8 | **禁糖** | 无 `successfully_investigate` | 无 `grant_surge` / template 糖叶；一律 `flow` / `skill_test` / Ask / If；**禁** `flow.on_success` |

---

## 4. 时点 ≠ 条件（本卡钉死）

| 层 | 落点 | 不是 |
|---|---|---|
| **时点** | 遭遇抽牌 G3 → nest `seq.encounter.revelation` → hook slot **`resolve`** | 正文 *If you have no clues* **不是**新 timing / LISTENER |
| **条件（effect If）** | `investigator_has_no_clues` @ **at_entry**（G3 开步快照） | 不订 `seq.skill_test` / 不冒充 ST.6 |
| **检定种类** | else 支是 **`skill_test`** 叶（env `skill=intellect`）；**无** `test_kind` 场合谓词（本卡不是「成功调查后」类反应） | 不绑 `seq.action.investigate` |

Joe 类「成功调查」仍是：hook=`(st_6_determine, after, timing_word=after)` + condition=`success ∧ test_kind=investigation`。本卡 **没有** 那种 reaction。

---

## 5. ST.6 vs ST.7（本卡只用到 ST.7 内联）

| 步 | 本卡 | 说明 |
|---|---|---|
| **ST.6 Determine** | 框架判成败 / `fail_by` | **无**卡面 AbilitySpec 订在此开火 |
| **ST.7 Apply** | `on_fail_by_each` → Ask(must) | **内联** `skill_test.on_fail_by_each` EffectBody；**不是** `hook.slot=ST_7_APPLY` 的第二份 AbilitySpec；**禁** `flow.on_success` / `env.st7_plan` / 嵌套 `"st7"` |

---

## 6. 两截封闭 JSON

### 6.1 AbilitySpecIr（显现体）

```json
{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.encounter.revelation",
    "slot": "resolve"
  },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": { "investigator_has_no_clues": true },
        "then": {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "template": "keyword_surge",
              "bearer": "self"
            }
          }
        },
        "else": {
          "skill_test": {
            "env": {
              "skill": "intellect",
              "difficulty": 3
            },
            "on_fail_by_each": [
              {
                "ask": {
                  "ask_id": "12126:fail_by",
                  "kind": "choice_must",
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
                            "lit": "clue"
                          }
                        ]
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.place_clue",
                          "env": {
                            "amount": 1,
                            "from": "controller",
                            "to": {
                              "location_of": {
                                "ref": "controller"
                              }
                            }
                          }
                        }
                      },
                      "else": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "horror",
                            "amount": 1,
                            "target": "controller"
                          }
                        }
                      }
                    }
                  },
                  "candidates": {
                    "options": [
                      "clue",
                      "horror"
                    ]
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

### 6.2 ST.7 已内联

槽：`on_fail_by_each`（× `fail_by` 由 plan 展开，不在父 Seq 复制）。见上截 `skill_test.on_fail_by_each`。

Ask 用结构化 `candidates`（filter/options）；**禁** `candidates_spec` 短语 DSL；逾期默认属 Gate/PI（**无** `default_spec`）。答案本身不进 IR。

---

## 7. 树视图

```text
revelation:0
├─ kind:      revelation
├─ hook:      (seq.encounter.revelation, resolve)     ← 时点
├─ condition: Always                                  ← 能力层 L3（无额外场合）
├─ limit:     unlimited
├─ costs:     []
└─ effect:    If                                      ← 正文条件（非时点）
              ├─ pred: investigator_has_no_clues
              ├─ then: Nest seq.effect.register
              │         env: template=keyword_surge, bearer=self
              └─ else: skill_test 叶
                        env: skill=intellect, difficulty=3
                        st7.on_fail_by_each:
                                  Ask choice_must → bind fail_by_choice
                                  └─ If memory_eq(fail_by_choice, clue)
                                     ├─ then: flow seq.effect.place_clue
                                     └─ else: flow seq.effect.deal（kind: horror）
```

---

## 8. 与旧 compiled_abilities 对照（一句）

旧 JSON：`template: if_else` + `skill_test` + `choice_must` 糖树。  
FP IR：显现 hook 真拆；If=effect Cond；叶是 **flow** / **`skill_test`** / **Ask**；ST.7 体 **内联** 在 `skill_test` 叶，禁止 `flow.on_success` / 父 Seq 后缀 / `st7_plan`。

---

## 9. Schema / 装载扩表（相对 12004 竖切）

本样例需要、已在 `ability_ir` 扩入的封闭集增量：

| 集 | 增量 |
|---|---|
| **CondAtom** | `investigator_has_no_clues` · `memory_eq { key, value }` |
| **叶白名单** | `seq.effect.register` flow · `skill_test` 叶 · `seq.effect.place_clue` · `seq.effect.deal` |
| **API** | `load_eff_json`（校验 ST.7 companion EffIr） |

**未扩 / 仍禁止**：`trigger` 糖字段 · `ST_6_RESOLVE_RESULT` · `template: draw|skill_test` 效果叶 · `seq.card.*` · AbilityKind `free_triggered`（只认 `free`；本卡不用 free）。

---

## 10. Round-trip

仓库常量（`arkham_rules::ability_ir`）：

- `FORBIDDEN_SECRETS_12126_REVELATION_JSON`
- `FORBIDDEN_SECRETS_12126_ST7_FAIL_BY_EACH_JSON`

```text
load_ability_json(revelation) → validate → serde → load 再相等
load_eff_json(st7 ask)        → validate_eff → serde → load 再相等
```

测名：`forbidden_secrets_12126_*` · `round_trip_12126_revelation_and_st7_eff`。

---

## 11. 自洽检查

| 检查 | 结果 |
|---|---|
| hook 无糖 trigger | ✅ `(seq.encounter.revelation, resolve)` |
| 时点≠条件 | ✅ If 在 effect；Ability.condition=Always |
| 无 ST.6 错名 | ✅ 本卡不订 ST.6；全局仍禁 `ST_6_RESOLVE_RESULT` |
| ST.7 不进父 Seq | ✅ `skill_test.on_fail_by_each` 内联 EffectBody；禁 `flow.on_success` |
| PI=Ask 非 nest | ✅ `choice_must` |
| 叶 ∈ 白名单 | ✅ register flow / skill_test / place_clue / deal |
| 与 Joe 正交 | ✅ Joe=ST.6 reaction+test_kind；本卡=revelation+ST.7 plan |

---

## 12. 反例（装载须失败）

| 片段 | 原因 |
|---|---|
| `"trigger": "If you have no clues"` | 未知字段 / 糖 |
| else 后 `"seq": [ nest skill_test, ask… ]` | ST.7 后果误挂父 Seq |
| `"hook": { "slot": "ST_7_APPLY" }` 当 fail-by 能力 | 把内联 plan 误做成独立 ability hook |
| `"effect": { "template": "skill_test" }` | 非 Nest |
| `"ability_kind": "free_triggered"` | 只认 `free` |
