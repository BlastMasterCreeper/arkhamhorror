# 15b — 时点用语优先级对照表

> **依赖**：[15-timing-entry-catalog.md](15-timing-entry-catalog.md)、[06-ability-initiation.md](06-ability-initiation.md)  
> **状态**：v1.2.1 · 2026-12-23 — 类型整体先于时点用语；显现与 when 分维  
> **代码**：Godot `core/timing/timing_word_priority.gd` · Rust `arkham_rules/src/seq/mod.rs` `TimingWord`

本表由系统根据已裁口径与魔典用语出具。翻译保留原词（`would` / `when` / `if` / `at` / `after` / `the first time`），写在 `timing_word`，**不**写进 `slot` / `phase`，也**不**改成纯数字。装载器查本表，得到可听位置与用语优先级。

## 1. 可听位置

命名流程只有三类可听位置，顺序固定：

```text
同时 → 结算 → 后
```

| 可听位置 | IR `slot` / compiled `phase` | 含义 |
|---|---|---|
| **同时** | `simultaneous` | 触发条件发起之后、效果尚未落下之前。`would` / `when` / `if` / `at` / `the first time` 在此听 |
| **结算** | `resolve` | 效果本身落下。打出、显现、行动效果体订此位置。时点用语不在此听 |
| **后** | `after` | 整组（含 when 嵌套）完成后。`after` 在此听 |

`slot` / `phase` **只**写这三类。`when` / `if` / `at` / `would` 不进 `slot`。

大小写统一为**小写**。检定砖名 `ST_1_BEGIN` … `ST_8_END` 仍是 API 名，不是时点用语。

不再把可听位置叫作时点槽。不再为 Would 单开流程头。

## 2. 原用语 → 可听位置 → 用语优先级

用语优先级数值 **越小越先**。只在**同一可听位置、同一能力/效果类型**内比较。类型维仍先于用语维。

`would` / `when` / `if` / `at` / `the first time` **都听同时拍**。用语优先级仍分档：`would` 0、`when` 1、`if` / `at` 2。结算拍只留给效果本身落下。`after` 听后。

| 原用语 `timing_word` | 可听位置 `slot` | 用语优先级 |
|---|---|---:|
| `would` | `simultaneous` | **0** |
| `when` | `simultaneous` | **1** |
| `whenever` | `simultaneous` | **1**（按 `when`） |
| `if` | `simultaneous` | **2** |
| `at` | `simultaneous` | **2** |
| `after` | `after` | **3** |
| `the first time` | `simultaneous`（见 §3） | （见 §3） |

对应关系：

- **would** 高于不含 would 的同类触发（*When X would occur* 先于 *When X occurs*）。
- **when** 打断触发条件，并先于结算。
- **if** / **at** 与 `when` 同在同时拍；同类型时 `when`（1）先于 `if` / `at`（2）。`if` 按带条件的 `at`。
- **after** 在整组完成后。

## 3. 装载拆分

`if`、`the first time` 可同时带条件。装载时拆开：

| 翻译原词 | 时点（查表） | 条件 |
|---|---|---|
| `if` / `If …` | 用语 `if`，可听位置同时，优先级 2 | 其后从句仍是条件 |
| `the first time` / `The first time …` | 可听位置同时；无其它用语时按 `when`（优先级 1） | `first_time`；若写 `each turn` 再加每回合一次 |
| `when` / `would` / `at` / `after` | 按 §2 | 不把时点写进条件 |

已译卡：

```json
{ "flow_id": "seq.enemy.attack", "slot": "simultaneous", "timing_word": "when" }
{ "flow_id": "seq.enemy.defeat", "slot": "after", "timing_word": "after" }
{ "flow_id": "seq.ability.resolve", "slot": "resolve" }
```

compiled `phase` 同样只写 `simultaneous` / `resolve` / `after`；原词在 `timing_word`。

装载器仍接受旧 IR 字面（`WOULD` / `WHEN` / `IF` / `AT` / `AFTER` / `RESOLVE`，以及把原词写在 `slot` 里的过渡写法），折算到上表位置与用语。

## 4. 优先级两维

1. **能力/效果类型**（Forced 整类先于 Triggered 等）
2. **时点用语**（本表数值）

同类型、同一同时拍时：`would`（0）先于 `when`（1），`when` 先于 `if` / `at`（2）。**能力/效果类型整体先于时点用语**：类型不同时只比类型，时点用语不得越过更高类型。Forced `if` 先于 Triggered `when`；Triggered `would` 不得先于 Forced `when`。

显现优先级与 when 优先级是另一组两维，不要和「类型 / 时点用语」混排，也不要把显现档 90 与 when 窗 95 放进同一队列比大小。

## 5. 兼容字面

| 旧字面 | 折算 |
|---|---|
| `WOULD` / `would` 写在旧 `slot` | `slot=simultaneous`，`timing_word=would` |
| `WHEN` / `when` | `slot=simultaneous`，`timing_word=when` |
| `IF` / `if` | `slot=simultaneous`，`timing_word=if` |
| `AT` / `at` | `slot=simultaneous`，`timing_word=at` |
| `AFTER` / `after`（旧：用语写在 slot） | `slot=after`，`timing_word=after` |
| `RESOLVE` | `slot=resolve` |
