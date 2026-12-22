# FP 卡面转译样例 · 01088 Emergency Cache（打出）

> **任务**：AHLP-107 · `play` ∈ AbilityKind  
> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md)（§6.2 通道 vs costs）· prefs（**卡面描述文本一律是能力**；play 与触发同为 kind）· design/43 §3.2.1 · design/07 EmptySettle  
> **硬要求**：打出正文 = AbilitySpecIr（`ability_kind: play`）；事件 limbo 外壳是 **kind 策略**，不是第二套 IR；`deny_unknown_fields`  
> **范围**：样例文档；仓库常量 `EMERGENCY_CACHE_01088_PLAY_JSON`（PR 栈）

---

## 1. 选卡

| | |
|---|---|
| **卡号** | **01088** Emergency Cache（应急储备；2026 重印位 `12089` = `duplicate_of`） |
| **为何这张** | 无 Fast、无时点句、正文单句 Gain — 最干净的 **play 能力** 单元 |
| **为何不选 Chuck 09072 作主样** | Chuck 是支援 + Constant **额外打出路径**；多路径本身有用，但主竖切应先钉「打出正文 = 能力」。路径 PI 见 §8 |
| **个人版** | 无专条 → 印刷 / ArkhamDB 为准 |

---

## 2. 原文

**EN**

> Gain 3 resources.

**ZH（通行译）**

> 获得3资源。

印刷资源费 0；无 Fast → 经 **Play 行动通道** 发起（通道收 1 action，**不**写入 `costs`）。

---

## 3. 翻译单元钉死

| 钉 | 本卡 |
|---|---|
| **卡面描述文本 = 能力** | 「Gain 3 resources.」整句是 **一条** AbilitySpecIr，kind=`play` |
| **Ability = Composition 包装 + 转译单元** | hook / condition / costs / limit / effect 同形；effect = Nest 已有 seq |
| **不按印刷换行切** | 本卡本就一行；若将来卡面多段，按发起/窗/效果边界拆单元，不按段落 |
| **禁止** | 把打出收成非 AbilityKind 旁路 / 另开 `PlayCardIr` / 把通道 1 action 塞进 `costs` |

---

## 4. 通道 vs `costs`（本卡钉死）

| 层 | 本卡 | 进 AbilitySpecIr？ |
|---|---|---|
| **Play 行动通道** | 非 Fast → 发起时收 **1 action** | ❌ 通道策略；**禁止** `{ "action": { "amount": 1 } }` |
| **`costs`** | （无冒号附加费） | ✅ `[]` — 印刷资源费在 **Play 通道**，不进 AbilitySpec |
| **Fast 打出**（对照，非本卡） | 通道不收行动 | 仍 **勿** 在 costs 发明 action |

`costs` 只收印刷 / 冒号体 / 卡面额外费用。通道是否收费由 play 形式（普通 Play 行动 vs Fast 窗）决定，与 kind=`play` 正交。

Double 事件 *As an additional cost to play …, spend an action*：该 **action 进 costs**（FAQ 1.6 settle），**仍不是**通道费 — 见 [fp-translation-sample-double.md](fp-translation-sample-double.md)（10069）。

---

## 5. AbilitySpecIr（封闭 JSON）

```json
{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "RESOLVE"
  },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effect": {
    "nest": {
      "flow_id": "seq.effect.gain_resource",
      "env": {
        "amount": 3,
        "investigator": "controller"
      }
    }
  }
}
```

| 字段 | 本卡取值 | 说明 |
|---|---|---|
| `ability_kind` | `play` | 与 reaction/free/action **同级** kind |
| `hook` | `(seq.ability.resolve, RESOLVE)` | 无时点打出：效果体装载帧（与触发共用外壳） |
| `condition` | Always | 无额外场合谓词 |
| `costs` | `[]` | 印刷资源在通道；无 perform 冒号费 |
| `effect` | Nest `seq.effect.gain_resource` | 正文；∈ 白名单 |

---

## 6. 事件 Resolve 外壳（kind 策略 · 不进 JSON）

`ability_kind=play` ∧ cardtype=**event** → 运行时套框架外壳（design/43 §3.2.1）：

```text
悬置（limbo）
  → 解释本 AbilitySpecIr.effect
  → finalize_limbo_discard（仍 limbo → 弃牌堆；框架弃置不计 CREATED）
```

| 是 | 不是 |
|---|---|
| 按 kind + cardtype 选的策略 | `EventPlayIr` / JSON 里 `limbo_shell` 字段 |
| 同一棵 AbilitySpecIr 上的外壳 | 第二套转译形 |

空正文事件（锚 09125）仍是 kind=`play`，effect=`Empty`（EmptySettle）；外壳照旧。

---

## 7. 树视图

```text
play:0
├─ kind:      play                         ← 卡面打出正文 = 能力
├─ hook:      (seq.ability.resolve, RESOLVE)
├─ condition: Always
├─ limit:     unlimited
├─ costs:     [Resource 0]                 ← 印刷费；通道 1 action 不在此
└─ effect:    Nest seq.effect.gain_resource
              env: amount=3, investigator=controller

[runtime · Play action channel · not costs]
non-fast → charge 1 action

[runtime · event shell · not IR]
limbo → «effect» → finalize_limbo_discard
```

---

## 8. 多路径诚实说明（Chuck · 非本卡）

Chuck（09072）等 **Constant 打开可选 PLAY_CARD 路径**（Fast / −2 资源）：

1. **路径选择 = 发起前 PI**（随拍有效性过滤后选一）；**不是** nest、不是 Pay、不是 Resolve 内 Choice。
2. 每条选定路径发起时，打出正文能力仍是 **`ability_kind: play`**（Initiation=`PLAY_CARD`）。
3. Constant「额外费用 → 可选路径」是 **另一条** 能力单元（kind=`constant`），按机械边界与打出正文拆开——**不**要求跟随印刷换行。
4. Fast 路径：通道不收行动；−2 资源进路径/FoldCost，**不是**把「省掉的 action」写进 `costs`。
5. 过滤后仅剩一条路径也要交互提示，不得静默（prefs）。

本样例 **不** 把 Chuck 多路径编进 01088 JSON。

---

## 9. Round-trip

仓库：`EMERGENCY_CACHE_01088_PLAY_JSON`  
`load_ability_json` → validate → serde → 再 load 相等。

---

## 10. 自洽检查

| 检查 | 结果 |
|---|---|
| 打出正文是能力 | ✅ `ability_kind: play` + 全套 AbilitySpecIr 字段 |
| 通道费 ∉ costs | ✅ 印刷资源 + 通道 1 action 均在通道 |
| 无第二 IR 形 | ✅ 无 limbo/finalize 字段；外壳 = 策略 |
| effect 非糖 | ✅ Nest `seq.effect.gain_resource` |
| 与 Joe / 12126 同形 | ✅ 仅 kind/hook/effect 不同 |
| deny_unknown_fields | ✅ 多写 `play_channel` / `limbo_shell` 须拒 |
