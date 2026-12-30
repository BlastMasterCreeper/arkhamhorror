# FP 卡面转译样例 · 10069 Bank Job（Double · additional cost to play）

> **任务**：AHLP-108 · Double 事件 · FAQ 1.6 额外费用 vs Play 通道  
> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md)（§6.2）· [fp-translation-sample-event.md](fp-translation-sample-event.md)（01088 干净 play）· prefs（**additional cost to play** 锚 Resolve settle；通道 1 action ∉ costs）· FAQ 1.6 Additional Costs  
> **硬要求**：`ability_kind: play`；卡面「再花 1 行动」进 **`costs`**（settle 额外费），**禁止**并入 Play 通道；`deny_unknown_fields`  
> **范围**：样例文档；仓库常量 `BANK_JOB_10069_PLAY_JSON`（PR 栈 on #194）

---

## 1. 选卡

| | |
|---|---|
| **卡号** | **10069** Bank Job（银行劫案） |
| **包** | The Feast of Hemlock Vale Investigator Expansion（`fhvp`） |
| **特征** | Gambit. **Double**. Illicit. |
| **为何这张** | 用户点名 10069；正文首句即 *As an additional cost to play …, spend an action* — Double 族锚例 |
| **核对** | ArkhamDB `code=10069` 确为 Bank Job；同族备选 Thorough Inquiry（10048）/ Dirty Deeds（10080）同句型，本样不换卡 |
| **个人版** | `personal-card-text.md` **无** 专条 → 以 ArkhamDB / 印刷为准 |

---

## 2. 原文

**EN（ArkhamDB `real_text`）**

> As an additional cost to play Bank Job, spend an action.  
> Investigators at your location gain a total of 8 resources, distributed as you wish.

**ZH（通行译）**

> 作为打出 Bank Job 的额外费用，花费 1 次行动。  
> 你所在地点的调查员合计获得 8 资源（由你分配）。

印刷资源费 **2**；无 Fast → 仍经 **Play 行动通道** 发起（通道另收 1 action）。

---

## 3. 翻译单元钉死

| 钉 | 本卡 |
|---|---|
| **卡面描述文本 = 能力** | 额外费用句 + 获资源句 = **一条** AbilitySpecIr，kind=`play`（费用属规格字段，不是第二条能力） |
| **切分不跟印刷换行** | 首行「额外费用」不是独立 Forced/Constant；它是本打出能力的 **settle 额外费** |
| **禁止** | 把「spend an action」当成第二通道 / 把通道 1 action 与额外 1 action 合成一条通道费 / 另开 `DoublePlayIr` |

---

## 4. 通道 vs settle 额外费（FAQ 1.6 · 本卡钉死）

FAQ 1.6（Additional Costs）：*If an effect that requires an additional cost **would resolve**, the additional cost must be paid **at that time**.*  
prefs / schema：**「additional cost to play」锚在打出将结算（Play Resolve settle）**，不是整段 Initiation；**Play 通道费另计**。

| 层 | 本卡 | 进 AbilitySpecIr.costs？ | 时机 |
|---|---|---|---|
| **Play 行动通道** | 非 Fast → 发起收 **1 action** | ❌ **禁止**再写一遍 | 通道策略（与 01088 同） |
| **印刷资源费** | **2** | ❌ 不进 AbilitySpec | **Play 通道** FoldCost |
| **卡面 additional to play** | **spend an action** | ✅ perform `spend_action` ×1 | **Play Resolve 将结算时**（FAQ 1.6）；付不出 → 该方面失败 |
| **Fast 对照**（非本卡） | 通道不收行动 | 仍勿发明通道 action；若卡面另写 additional action，仍进 costs | |

```text
发起有效性（随拍）
  ├─ Play 通道：须有 ≥1 action（通道；不写 costs）
  ├─ 通道：印刷 resource 2 + Play 1 action；costs：additional action 1（FAQ 1.6）
  └─ effect dry-run …
突变序（design/43）
  通道 Pay（印刷资源+通道 action）→ perform costs（additional action）→ …
  → AOO
  → Resolve settle（事件 limbo 外壳 → 解释 effect → finalize）
```

**合计行动**：通道 1 + costs 内 additional 1 = **2 actions**（Double 设计意图）。IR 必须拆成两层，**禁止**写成「通道收 2」或「costs 空、通道收 2」。

| 错误译法 | 为何错 |
|---|---|
| `costs: []`，通道收 2 action | 把 FAQ 1.6 settle 费并进通道 |
| `costs: [{ action: 1 }]` 且声称这是通道费 | 与 01088「通道 ∉ costs」冲突 |
| 两条 play 能力（一条只付费） | 额外费用不是独立 AbilityKind |

---

## 5. AbilitySpecIr（封闭 JSON）

```json
{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "action",
        "amount": 1,
        "from": "controller",
        "to": "$supply",
        "investigator": "controller"
      }
    }
  ],
  "effects": [
    {
      "candidates": {
        "bind_key": "resource_shares",
        "filter": {
          "entity": "investigator",
          "at": {
            "location_of": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "ask": {
        "ask_id": "10069:distribute_resources",
        "kind": "assign_amount",
        "bind_key": "resource_shares",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 8,
              "investigator": {
                "memory": "resource_shares"
              }
            }
          }
        }
      }
    }
  ]
}
```

| 字段 | 本卡取值 | 说明 |
|---|---|---|
| `ability_kind` | `play` | 与 01088 同级 |
| `hook` | `(seq.perform, resolve)` | 无时点打出 |
| `costs[0]` | spend_action **1** | FAQ 1.6 additional（印刷 2 在通道） |
| `costs[1]` | action **1** | **additional to play**（settle）；≠ 通道 |
| `effects` | Candidates → Ask → flow `seq.effect.gain_resource` | 候选集与确认分开；获资源 = flow 叶；`memory:resource_shares` 为确认后份额 |

**候选 / 确认边界**：filter 写在独立 `Candidates`（禁 `candidates_spec` 短语 DSL）；Ask 不拥有候选。逾期默认属 Gate/PI，**不**写 `default_spec`。Assign 份额展开为多次 Gain settle 属解释边界，不另开糖 Atom。

---

## 6. 事件 Resolve 外壳（kind 策略 · 不进 JSON）

与 01088 相同：`ability_kind=play` ∧ cardtype=**event** →

```text
悬置（limbo）→ 解释 effect（Ask 确认份额 → Nest Gain）→ finalize_limbo_discard
```

外壳不是第二套 IR；**additional action 的支付**属 Pay / Resolve-settle 费用轴，也不编码成 `limbo_shell` 字段。

---

## 7. 树视图

```text
play:0
├─ kind:      play
├─ hook:      (seq.perform, resolve)
├─ condition: Always
├─ limit:     unlimited
├─ costs:     [Resource 2, Action 1]     ← Action 1 = FAQ 1.6 additional to play
└─ effect:    Ask assign_amount
              candidates: matching investigator at controller location
              default: all_to_controller
              bind: resource_shares
              └─ cont: Nest seq.effect.gain_resource
                       env: amount=8, investigator=memory:resource_shares

[runtime · Play action channel · not costs]
non-fast → charge 1 action

[runtime · FAQ 1.6 · in costs]
additional spend 1 action @ play would-resolve / Pay

[runtime · event shell · not IR]
limbo → «effect» → finalize_limbo_discard
```

---

## 8. 与 01088 / Chuck 对照

| | 01088 Emergency Cache | **10069 Bank Job** | Chuck 09072（对照） |
|---|---|---|---|
| kind | `play` | `play` | 打出正文仍 `play`；另有 Constant 路径 |
| 通道 1 action | ❌ ∉ costs | ❌ ∉ costs | Fast 路径：通道不收 |
| costs | resource 0 | resource **2** + action **1**（additional） | 路径费 / FoldCost；非本样 |
| Double / FAQ 1.6 | 无 | **有** | Chuck「additional」是路径门槛，≠ 本卡 settle 费 |

---

## 9. Round-trip

仓库：`BANK_JOB_10069_PLAY_JSON`  
`load_ability_json` → validate → serde → 再 load 相等；断言 `costs` 含 `Action { amount: 1 }` 且 **不止**通道叙事。

---

## 10. 自洽检查

| 检查 | 结果 |
|---|---|
| 卡号 | ✅ 10069 Bank Job（非误认 10048/10080） |
| 打出正文是能力 | ✅ `ability_kind: play` |
| 通道 1 action ∉ costs | ✅ 通道策略另述 |
| additional action ∈ costs | ✅ FAQ 1.6 settle；与通道拆分 |
| 印刷 resource 2 ∉ costs（通道） | ✅ |
| 无第二 IR 形 | ✅ 无 limbo / double_channel 字段 |
| effect 非糖 Atom | ✅ Ask + Nest 白名单 flow |
| 个人版 | ✅ 无专条 → ArkhamDB |
