# 44 — 禁止 payload 与 Eligibility 候选

> **裁决（prefs 2026-12-08）**：禁止 payload 只做**硬门 / `legal`**。  
> 候选排除 = 「以该目标结算序列」**有效性失败**的后果。  
> **禁止** Eligibility 直读 `forbids_*` / Guard payload。

## 分层

| 层 | 职责 | 现码 |
|---|---|---|
| 硬门 | Forbid 结算 | `zone_move` + `commit(MoveCard)`（LeaveHand/LeavePlay）、`settle_attack_target`（Attack 目标）、`legal` |
| Eligibility | 收集池 + dry-run 该 settle | `hand_discard_candidates` → clone + `zone_move`；`attack_candidates` → clone + `settle_attack_target` |
| 印刷事实 | 可直读筛 | Choose 弃手弱点 `is_weakness`（≠ forbid） |

## 隐秘弃手

- **Choose**：discard settle dry-run 失败 → 不出候选（后果）。
- **All / Random**：隐秘**仍可在候选**；无选择弃在 `zone_move` / `commit` **硬挡**，不是「不进候选」。
- 裸 `Intent::MoveCard` hand→非 hand 也走 LeaveHand `legal`（堵绕过 `zone_move`）。

## Aloof · Attack 目标

- Grimoire「An investigator cannot attack an aloof enemy while…」按 **Attack 目标**语义落地。
- **Fight**＝行动类型，**无目标轴**；通常衍生 Attack。不在 Fight 发起上挂 aloof 门禁。
- Aloof 挂载：Divert（禁自动交战）+ **GuardIntent Restrict `GatePayload::Attack`**（主体＝敌人）。
- 硬门：`settle_attack_target` ← `forbids_attack_target` ← `legal(Attack)`；未交战才落匹配集。
- 候选：`attack_candidates` dry-run `settle_attack_target`。
- 敌人 `perform_attack`（阶段/AOO/反击/警戒）**不是**该条目标禁令。

## 挂载 payload 必须有意义

- **禁止**单挂「有无关键词」存在位 Divert/Flag（旧 `is_hidden`/`is_unique`/`is_permanent`）。
- Permanent：只挂 LeavePlay Guard；无 `DirectivePayload::Permanent` Divert。
- Hidden：E2/G4 Divert（`diverts_hidden_encounter`）+ LeaveHand Guard；淘汰读 Guard。
- Unique **硬拦 Divert**（`diverts_unique_title_conflict`）：仅打出/触发能力的**入场直接效果**同名冲突 → 不跑该入场效果后续、牌 **留 limbo** → limbo_cleanup。
- Unique **入场碰撞 LISTENER**（`OnTiming` @ `enter_play` / `unique_title_collision_discard`）：Forced/剧本/遭遇等非硬拦入场 → [`zone_move_with_unique_listeners`] 与入场 **同时组**弃已在场同名（90052）；**豁免 permanent 同名**（LeavePlay）；永久独特冲突走 setup [`PLACE_UNIQUE_OVERFLOW`]（03308）。

## 禁止

- Eligibility / 候选 API `use forbids_leave_hand` / `forbids_attack_target` 等直读。
- 把候选筛当成第二套禁令（与硬门平行的专规）。
- 用 Divert `is_aloof` 当 Attack 禁令读口。
