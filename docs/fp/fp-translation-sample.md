# FP 卡面转译样例 · 12004 Joe Diamond（反应）

> **任务**：AHLP-105（重做 · 时点≠条件 · 调查≠行动 · ST.6 命名）  
> **对照**：effect-translation · [20](https://github.com/BlastMasterCreeper/arkhamhorror/blob/main/docs/design/20-card-translation-schema.md) · [21](https://github.com/BlastMasterCreeper/arkhamhorror/blob/main/docs/design/21-selection-spec.md) · [07-composition](https://github.com/BlastMasterCreeper/arkhamhorror/blob/main/docs/design/07-composition.md) · [04-skill-test-engine](https://github.com/BlastMasterCreeper/arkhamhorror/blob/main/docs/design/04-skill-test-engine.md) §3.6–3.7 · Grimoire IV Skill Test Timing · FAQ 1.7 · [17 §1.1](https://github.com/BlastMasterCreeper/arkhamhorror/blob/main/docs/design/17-seq-runtime.md)  
> **硬要求**：hook = `(flow_id, slot)`；成功与检定种类是 **condition**；**禁止** `successfully_investigate`；**禁止** `from_action` 当唯一场合；**禁止**把 ST.6 写成 resolve/apply。  
> **范围**：已有 `compiled_abilities` 的玩家牌；未改仓库 JSON。

---

## 1. 选卡

| | |
|---|---|
| **卡号** | **12004** Joe Diamond（乔·戴蒙德） |
| **能力** | 反应：成功调查后抽 1（每轮一次） |
| **个人版** | `personal-card-text` **无**专条 → ArkhamDB / 印刷为准 |

---

## 2. 原文

**EN**

> \[reaction\] After you successfully investigate: Draw 1 card. (Limit once per round.)

**ZH**

> \[reaction\]你成功调查后：抽取1张卡牌。(每轮仅限一次)

「抽取1张」是发起抽取，牌还在牌库。这不是抽出时。抽出 = draw out，只用于牌已在过渡区的时点。

---

## 3. 行动 ≠ 检定种类

| 行动外壳（可缺） | 衍生检定种类（condition 读这个） |
|---|---|
| Fight 行动 → | **attack** 检定 |
| Investigate 行动 → | **investigation** 检定 |
| Evade 行动 → | **evasion attempt** 检定 |

「successfully investigate」钉 **investigation 检定**，不要求刚跑完 `seq.action.investigate`。

---

## 4. ST.6 vs ST.7（Grimoire / design 04）

| 步 | Grimoire | 做什么 | 本反应 |
|---|---|---|---|
| **ST.6** | **Determine success/failure of skill test** | 只判定 success/fail（及 `fail_by`） | FAQ：成功/失败类 reaction / Forced **在此开火** |
| **ST.7** | **Apply results** | 应用检定后果（发现线索、伤、卡面 If succeed…） | **不是**本反应窗；后果内联 Composition |

**槽位标识（样例采用）**：`ST_6_DETERMINE`（对齐 Grimoire *Determine success/failure*；对应 design/04 `step_determine_success`）。

**禁止**：`ST_6_RESOLVE_RESULT`——把 ST.6 误叫成 resolve/apply；resolve results = **ST.7**（`ST_7_APPLY`）。main 枚举若仍残留旧名，以 Grimoire / 04 语义为准，样例不跟错名。

---

## 5. Hook 三元组

```text
(flow_id, slot, condition)
= (seq.skill_test, ST_6_DETERMINE, success ∧ test_kind=investigation)
```

| 元 | 值 |
|---|---|
| **flow_id** | `seq.skill_test.st_6_determine` |
| **slot** | `AFTER` |
| **condition** | `{ "success": true, "test_kind": "investigation" }` |

信封 TimingSlot `AFTER`（≈ST.8）与行动 `AFTER` 均 **过晚**，不用于本卡。

---

## 6. FP 静态树

### 6.1 AbilitySpec

```json
{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "success": true,
    "test_kind": "investigation"
  },
  "limit": { "once_per": "round" },
  "costs": [],
  "effect": {
    "nest": {
      "flow_id": "seq.draw.investigator",
      "env": {
        "amount": 1,
        "investigator": "controller"
      }
    }
  }
}
```

### 6.2 Eff / 缩进

```text
Ability.effect =
  Nest("seq.draw.investigator", { amount: 1, investigator: controller })

reaction:0
├─ hook:      (seq.skill_test.st_6_determine, after, timing_word=after)
├─ condition: success ∧ test_kind=investigation
├─ limit:     once/round
└─ effect:    Nest seq.draw.investigator (amount=1, investigator=controller)
```

---

## 7. 与旧编译差异（一句）

旧 JSON 用糖 trigger「After you successfully investigate」+ `"template": "draw"`；FP 样例改为 **`(seq.skill_test.st_6_determine, after, timing_word=after)` + `{ success, test_kind: investigation }`**，效果 Nest `seq.draw.investigator`。

---

## 8. 附：同卡旧印

`[elder_sign] … If you succeed…` → 「成功」属 **ST.7 Apply** 内联 plan，不是本反应的 ST.6 Determine hook。
)
