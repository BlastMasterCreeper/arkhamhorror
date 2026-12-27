# 40 · gdext Rules Bridge（FP M3）

> **状态**：薄竖切落地（AHLP-14）  
> **范围**：Godot ↔ `arkham_rules` 宿主门面；**不**迁完整 GDScript 引擎、不跑 headless Godot 冒烟（本环境无 `godot` 二进制时）

---

## 0. 一句话

宿主只经 **`RulesSession`（纯 Rust）** / **`RulesBridge`（gdext）** 读写规则；禁止 GDScript 直写 Board/Facts。

---

## 1. 分层

```text
GDScript / 其它宿主
    ↓ JSON 或 Godot 方法
arkham_gdext::RulesBridge   （cdylib · optional）
    ↓
arkham_rules::host::RulesSession
    ↓
query · legal · commit/dry_run · Eff plan/step/answer
```

| Crate | 依赖 | 职责 |
|---|---|---|
| `arkham_rules` | serde only | 内核 + `host` 门面；**无** godot |
| `arkham_gdext` | arkham_rules + godot 0.4 | `#[gdextension]` 薄包装 |

Workspace：根 `Cargo.toml` members = `arkham_rules`, `arkham_gdext`。  
插件描述：`addons/arkham_rules/arkham_rules.gdextension` → `addons/arkham_rules/bin/…`。

---

## 2. 门面 API（对齐 38 ops）

| 族 | `RulesSession` | `RulesBridge`（Godot） |
|---|---|---|
| 会话 | `new` / `reset` / `gen` / `snapshot_json` / `load_snapshot_json` | 同名 |
| query | `query_stat(base, key)` | `query_stat` |
| legal | `legal_play` / `legal_draw` | 同名 |
| 写入 | `commit_json` / `dry_run_json`（`IntentDto[]`） | 同名 → JSON `CommitReportDto` |
| Eff | `run_draw_one` / `answer_ask` / `has_pending_ask` | 同名 → JSON `StepOutcomeDto` |
| 交互与投影（45） | `view_state_json` / `has_pending_interaction` / `pending_interaction_json` / `set_auto_choice_mode_str` / `open_interaction_json` / `submit_interaction_json` / `resolve_interaction_timeout` / `interaction_log_json` | `view_state_json` / `has_pending_interaction` / `pending_interaction_json` / `set_auto_choice_mode` / `open_interaction_json` / `submit_interaction_json` / `resolve_interaction_timeout_json` / `interaction_log_json` |
| FP IR 运行时（45） | `load_ir_json` / `load_ir_canonical_dir` / `ir_ability_count` / `init_preset_scenario_json` / `trigger_flow_json` / `trigger_ability_json` / `open_action_window` | `load_ir_json` / `ir_ability_count` / `init_preset_scenario_json` / `trigger_flow_json` / `trigger_ability_json` / `open_action_window_json` |

**DTO**：`IntentDto` · `CommitReportDto` · `AskDto` · `StepOutcomeDto`（`done` / `need_ask` / `halt`） · `ViewStateDto` · `InteractionRequest` / `InteractionAnswer`（封闭 5 类，详见 [45-player-interaction-contract.md](45-player-interaction-contract.md)） · `InteractionStepDto`（`need_interaction` / `resolved` / `failed_empty`）。

错误：纯 Rust 用 `HostError`；gdext 方法失败时返回以 `ERR:` 开头的字符串（或 `load_snapshot_json` → `false`）。

---

## 3. 构建

```bash
# 内核测（无 Godot）
cargo test -p arkham_rules

# 编译扩展（需 Rust ≥ 1.87，godot-rust 0.4.x）
cargo build -p arkham_gdext
./scripts/install-gdext.sh      # Linux/macOS 拷贝 .so/.dylib 到 addons/…/bin/
.\scripts\install-gdext.ps1     # Windows 编译并拷贝 arkham_gdext.dll 到 addons/…/bin/
```

本竖切 **不**要求本机 `godot` 二进制做加载冒烟；有 Godot 4.3+ 时可在编辑器启用 addon 后 `RulesBridge.new()`。

---

## 4. 非范围

- 完整 Initiation 七步 / ST 栈 / FoldCost 多源经桥暴露  
- Godot 侧迁移现有 `core/` `rules/` GDScript 状态机  
- Would 路径；直写 `RegistrationStore` / Board

---

## 5. 修订

| 日期 | 说明 |
|---|---|
| 2026-11-30 | v0.1：AHLP-14 薄竖切 — host + gdext + .gdextension |
| 2026-12-28 | v0.2：接入统一 5 类玩家交互契约与只读 `ViewStateDto` 投影（见 [45-player-interaction-contract.md](45-player-interaction-contract.md)） |
| 2026-12-28 | v0.3：接入 `arkham_rules::ir` 426 能力加载器与可挂起解释器（`load_ir_json` / `trigger_flow_json` / `trigger_ability_json` / `open_action_window_json`） |
