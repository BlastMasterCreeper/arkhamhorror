# 44 — 禁止 payload 与 Eligibility 候选

> **裁决（prefs 2026-12-08）**：禁止 payload 只做**硬门 / `legal`**。  
> 候选排除 = 「以该目标结算序列」**有效性失败**的后果。  
> **禁止** Eligibility 直读 `forbids_*` / Guard payload。

## 分层

| 层 | 职责 | 现码 |
|---|---|---|
| 硬门 | Forbid 结算 | `zone_move`（LeaveHand/LeavePlay）、`perform_attack`（Aloof∧未交战）、`legal` |
| Eligibility | 收集池 + dry-run 该 settle | `hand_discard_candidates` → clone + `zone_move`；`attack_candidates` → clone + `perform_attack` |
| 印刷事实 | 可直读筛 | Choose 弃手弱點 `is_weakness`（≠ forbid） |

## 隐秘弃手

- **Choose**：discard settle dry-run 失败 → 不出候选（后果）。
- **All / Random**：隐秘**仍可在候选**；无选择弃在 `zone_move` **硬挡**，不是「不进候选」。

## Aloof · Attack

- Fight≠Attack；禁的是 **Attack** settle。
- 候选：`attack_candidates` dry-run `perform_attack`；硬门仍在 `perform_attack`。

## 禁止

- Eligibility / 候选 API `use forbids_leave_hand` / `forbids_unengaged_attack` 等直读。
- 把候选筛当成第二套禁令（与硬门平行的专规）。
