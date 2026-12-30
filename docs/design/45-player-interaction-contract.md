# 45 · 玩家交互协议与只读桌面投影（Player Interaction Contract）

> **状态**：v1.0 落地（路线 A 第一步）  
> **代码事实源**：`arkham_rules::interaction`（`arkham_rules/src/interaction/mod.rs`、`adapters.rs`）、`arkham_rules::host::RulesSession`、`arkham_gdext::RulesBridge`  
> **依赖**：[16-player-interaction.md](16-player-interaction.md) · [pi-catalog.md](pi-catalog.md) · [40-gdext-rules-bridge.md](40-gdext-rules-bridge.md) · [../fp-ability-ir-text.md](../fp-ability-ir-text.md)

---

## 0. 核心约束（铁律）

1. **交互不落世界**：待决交互（`pending_interaction`）、窗口池、倒计时与交互审计日志全部驻留在宿主控制层（`RulesSession`），**永不**直接写入 `World_FP::Data`。
2. **只读投影 + 严格应答**：前端 / Godot UI 仅通过 `view_state_json()` 获取只读桌面投影（`ViewStateDto`），仅通过 `submit_interaction_json(answer_json)` 提交玩家抉择；严禁 UI 直写牌桌或绕过合法性校验。
3. **封闭 5 类载荷**：全部卡牌 `select`、基础/派生行动窗、技能检定投入窗、时点响应窗、伤恐/资源分摊、发起路径与槽位调和，全部收敛到 **5 种封闭交互载荷**，不按单卡或功能场景膨胀新协议。
4. **永不挂死与失败可恢复**：
   - 非法应答（过期 `interaction_id`、重复选、越界、禁用项、分摊和不等）返回 `Err` 且**保留当前 `pending_interaction`**，UI 可提示重试而不丢单；
   - 任意挂起交互均可通过 `resolve_interaction_timeout_json(seed)` 在 `AutoChoiceMode` 下产出经过 `validate_answer` 复检的确定性默认应答。

---

## 1. 封闭 5 类交互载荷（`InteractionRequest` / `InteractionAnswer`）

所有请求/应答结构均启用 `#[serde(deny_unknown_fields)]`，外层信封统一为：

```json
{
  "interaction_id": "pi_001",
  "decider_id": "inv_roland",
  "prompt": "choose_enemy_to_damage",
  "bind_key": "target_enemy",
  "deadline_ms": 15000,
  "always_prompt": false,
  "payload": { "kind": "...", "...": "..." }
}
```

应答信封统一为：

```json
{
  "interaction_id": "pi_001",
  "payload": { "kind": "...", "...": "..." }
}
```

### 1.1 五类载荷与应答映射表

| # | `InteractionPayload.kind` | `InteractionAnswerPayload.kind` | 典型对应（FP IR / `pi-catalog`） | 预检（`preflight_request`）行为 |
|---|---|---|---|---|
| 1 | `pick_entities` | `picked_entities` (`entity_ids: string[]`) | `select [optional] [qty] from <Set>`、`target_entity`、`control_place`、`prey_who`、`tie_break`、`commit_cards`、`search_take`、`discard_select`、`slot_exact_cover`、`order_*`（`ordered: true`） | 必选 0 候选 → `failed_empty`；必选无序且 `avail == exact`（且 `!always_prompt`）→ `auto_confirmed`；可选 0 候选 → `auto_confirmed([])`；可选 ≥1 候选 **永不自动非空确认** |
| 2 | `pick_option` | `picked_option` (`option_id: string \| null`) | `select from options(...)`、`path_choice`、`choose_branch`、`choose_trauma`、`optional_effect`、`setup_choice`、`campaign_decision` | 必选 0 可用 → `failed_empty`；必选仅 1 可用（且 `!always_prompt`）→ `auto_confirmed`；可选 0 可用 → `auto_confirmed(null)` |
| 3 | `assign_amounts` | `assigned_amounts` (`allocations: { [id]: u32 }`) | `select assign <qty> from <Set>`、`amount_assign`（伤/恐含 `max_amount` 承伤上限与 Direct 钉死）、`pay_contrib`（共付资源分摊） | 必须有界数量；0 容量且必选 → `failed_empty`；单目标 `exact(N)`（且 `!always_prompt`）→ `auto_confirmed`；`auto_answer` 始终保底 `min_amount` 再按目标序贪心填充（`RANDOM` 不改分摊） |
| 4 | `player_window` | `player_window_choice` (`entry_id: string \| null`) | 调查阶段行动窗、`PW_*` 快速/免费能力窗、`InitiationPool` 争用放行、技能检定投入窗 | 空可 Pass 窗 → `auto_confirmed(null)`（无空弹窗）；必选仅 1 可用项（且 `!always_prompt`）→ `auto_confirmed`；禁用的 `enabled: false` 项可展示灰显原因 `disabled_reason` 但提交会被拒 |
| 5 | `response_window` | `response_window_choice` (`entry_id: string \| null`) | `WOULD` / `WHEN` / `AFTER` 时点反应窗、`ResponsePool` 队长选序放行 | 同 `player_window`；默认/超时对可 Pass 窗一律返回 `null`（Pass） |

### 1.2 `QuantitySpec`（对齐 FP IR `select.quantity`）

```json
{ "exact": 2 }
{ "range": { "min": 0, "max": 5 } }
{ "range": { "min": 0, "max": null } }
```

- `min == 0` 或 `optional == true` 等价于可选选择：0 候选自动空确认，≥1 候选进入 `need_player`，超时默认空选。
- `always_prompt: true`（默认 `false`）：用于 `PathChoiceRequest`（单条能力发起路径仍需玩家确认）与 `SlotDiscardChoiceRequest`（唯一合法槽位弃集仍提示玩家确认），在 `AutoChoiceMode::Ask` 下关闭「唯一候选静默确认」捷径。
- `PickEntities.default_entity_ids` + `pin_default_on_auto: true`：用于核约束集合（如 `slot_exact_cover` 的 `first_exact_cover`），确保即使在 `AutoChoiceMode::Random` 下自动回退仍满足核心 `exact_cover` 谓词。

---

## 2. 现有规则域适配器（`arkham_rules::interaction::adapters`）

内核已将既有域级 PI 对象统一适配到上述 5 类请求，并提供强类型回解 / 核谓词复检函数：

| 规则域源结构 | 构造器（→ `InteractionRequest`） | 载荷类型 | 回解 / 核复检 |
|---|---|---|---|
| `InitiationCandidate[]` / `InitiationPool` | `from_initiation_candidates` / `from_initiation_pool` | `player_window` | `decode_player_window_choice` |
| `ResponseSpec[]` / `ResponsePool` | `from_response_candidates` / `from_response_pool` | `response_window` | `decode_response_window_choice` |
| `AmountPlan`（+ `DefinitionTable` + `Affliction`） | `from_amount_plan`（自动填入 `card_assign_remaining` 上限与 Direct 钉死） | `assign_amounts` | `decode_amount_allocations` → `amount::assign` |
| `PayContribChoiceRequest` | `from_pay_contrib_request`（保留主付优先序，默认即 greedy） | `assign_amounts` | `decode_pay_contrib_allocations` → `confirm_pay_contrib_choice` |
| `PathChoiceRequest` | `from_path_choice_request`（透传 `requires_prompt`） | `pick_option` | `decode_path_choice_index` → `confirm_path_choice` |
| `AssetControlPlaceRequest` | `from_asset_control_place_request` | `pick_entities` | `decode_asset_control_place_index` → `resolve_asset_control_place` |
| `SlotDiscardChoiceRequest` | `from_slot_discard_request`（透传 `requires_prompt` 与 `pin_default_on_auto`） | `pick_entities` | `validate_slot_discard_answer`（复检 `validate_discard_selection` / `exact_cover`） |
| 通用实体 ID 集合（`prey_who`、`tie_break`、FP IR `select`） | `from_entity_ids`（自动从 `Snapshot` 补全 `definition_id` / `zone`） | `pick_entities` | `PickedEntities.entity_ids` |

---

## 3. 只读桌面投影（`ViewStateDto`）

由纯函数 `project_view_state(&Snapshot, Option<&InteractionRequest>) -> ViewStateDto` 生成，包含 UI 渲染一帧所需的全部只读字段：

- **全局帧状态**：`gen`、`round`、`phase_step`、`lead_investigator_id`、`active_investigator_id`、`current_act_id`、`current_agenda_id`
- **地点图**：`locations[]`（`card_id`、`definition_id`、`revealed`、`clues`、`doom`、`connections`、`card_ids_here`——兼容 `on` / `at` / `location` 区域）
- **调查员面板**：`investigators[]`（`actions_remaining`、`eliminated`、`resigned`、`location_id`、`resources`、`clues`、`damage`、`horror`、`hand_card_ids`、`play_card_ids`、`threat_card_ids`、`deck_count`、`discard_count`）
- **卡牌索引与交战**：`cards`（按 `card_id` 索引，含 `face`、`exhausted`、`region_id`、`place`、`tokens`、`audience`）、`engagements[]`
- **检定与混乱袋**：`active_skill_test`（当前检定栈顶：技能、难度、基础/修正值、投入卡、已揭示标记、成败与差值）、`chaos_bag`
- **剧本记录与挂起交互**：`chronicle_log`、`remembered`、`pending_interaction`

---

## 4. `RulesSession` / `RulesBridge`（GDExtension）接口契约

Godot 客户端通过 `RulesBridge` 的以下方法驱动完整交互闭环（返回 JSON，错误以 `ERR:` 前缀返回）：

| 方法 | 作用 | 返回 JSON 结构 |
|---|---|---|
| `view_state_json()` | 拉取当前只读桌面投影（含 `pending_interaction`） | `ViewStateDto` |
| `has_pending_interaction()` | 是否处于等待玩家输入状态 | `bool` |
| `pending_interaction_json()` | 拉取当前挂起请求（无则 `"null"`） | `InteractionRequest \| null` |
| `set_auto_choice_mode(mode)` | 切换 `"ask"` / `"registration_order"` / `"random"` | `bool` |
| `open_interaction_json(request_json, seed)` | 预检并开启交互（或自动确认/空失败） | `InteractionStepDto` |
| `submit_interaction_json(answer_json)` | 校验并提交玩家应答（非法时保留挂起请求） | `InteractionStepDto` |
| `resolve_interaction_timeout_json(seed)` | 超时/放弃时走确定性默认应答 | `InteractionStepDto` |
| `interaction_log_json()` | 读取本次会话的全部交互审计日志 | `InteractionAuditEntry[]` |
| `load_ir_json(json, label)` | 加载已编译的 `docs/fp-*-ir.json` 到会话语料库 | `i64`（加载条数，失败 `-1`） |
| `ir_ability_count()` | 当前已加载的 FP IR 能力总数 | `i64` |
| `trigger_flow_json(flow_id, env_json, src, ctrl, seed)` | 执行命名流（`seq.*`），遇玩家抉择自动挂起 | `IrRunOutcome` |
| `trigger_ability_json(ability_id, src, ctrl, env_json, seed)` | 按 ID 执行单条已编译能力 | `IrRunOutcome` |
| `open_action_window_json(investigator_id, seed)` | 由实时牌桌 + IR 语料构造调查阶段行动 `PlayerWindow` | `InteractionStepDto` |
| `init_preset_scenario_json(scenario_id)` | 在内核侧初始化预设剧本（如 `"the_gathering"`）并返回初始投影 | `ViewStateDto` |

`InteractionStepDto` 仅有 3 种返回态（`status` 标签）：
- `need_interaction`：`{ "status": "need_interaction", "gen": ..., "interaction": InteractionRequest }`
- `resolved`：`{ "status": "resolved", "gen": ..., "audit": InteractionAuditEntry }`
- `failed_empty`：`{ "status": "failed_empty", "gen": ..., "reason": "..." }`

> 当挂起的交互来自活动中的 FP IR 解释器（`ir_exec`）或调查阶段行动窗时，`submit_interaction_json` / `resolve_interaction_timeout_json` 会自动续跑解释器，直至完成（`resolved`）或命中下一处交互（`need_interaction`）。

---

## 5. 与下一步的衔接

- **第二步（已完成 — `arkham_rules::ir`）**：已落地强类型 FP IR 加载器（426 条能力无损解析）、纯表达式/集合求值器（`ir/eval.rs`）、可挂起延续栈解释器（`ir/runtime.rs`）、`RulesSession`/`RulesBridge` 接入，以及《狂热之夜》剧本一《聚集》全流程无头集成测试（`arkham_rules/tests/gathering_integration.rs`）。
- **第三步（已完成 — Godot 正式牌桌 `res://ui/tabletop/`）**：已落地 [tabletop.tscn](../../ui/tabletop/tabletop.tscn)、只读牌桌主场景 [tabletop_root.gd](../../ui/tabletop/tabletop_root.gd)、严格类型桥梁封装 [rules_bridge_client.gd](../../ui/tabletop/rules_bridge_client.gd)、简中展示字典 [tabletop_catalog.gd](../../ui/tabletop/tabletop_catalog.gd)、统一 5 类交互小组件面板 [interaction_panel.gd](../../ui/tabletop/interaction_panel.gd)，以及 Windows DLL 安装脚本 [install-gdext.ps1](../../scripts/install-gdext.ps1) 与 Godot 桥接冒烟脚本 [test_tabletop_bridge.gd](../../tests/test_tabletop_bridge.gd)。
