# 42 · Swap places 原子效果（FP）

> **状态**：薄竖切落地（AHLP-16）  
> **偏好**：交换 = **不可再拆**原子；leave / enter（地点区）= **同一写入的两种时点视角**，**不**作效果描述  
> **FAQ**：2.26 Switch/Swap · Ethereal Slip — leave+enter 发生，但对 Buried Secrets 等 **不算 moved**

---

## 0. 一句话

`Intent::SwapPlaces { a, b }` 一次 CREATED 交换双方所在地点 `on` 区成员；**禁止**编成两次互相 `MoveCard` / nest `seq.effect.move`。

---

## 1. 三分对照（22）

| 种类 | 效果描述 | 时点 |
|---|---|---|
| 狭义 move / move_to | `MoveCard` / `seq.effect.move` | leave+enter **= move 的视角**（可听 move） |
| 广义区划转移 | `MoveCard` 等 | 进场/退场过滤 |
| **地点交换** | **仅** `SwapPlaces` | leave+enter **视角可发**；**不**匹配 move 订阅 |

leave / enter 类比造成 / 受到伤害：同一结算的两面描述，**只用于时点**，卡面效果体写「swap places」，不写「各自 move」。

---

## 2. 运行面（本竖切）

| API | 作用 |
|---|---|
| `Intent::SwapPlaces` | 原子写入；两卡须已在不同地点 `on` |
| `leave_enter_views_of_swap(...)` | 产出 4 条 `PlaceTimingView`（Leave/Enter×2）；**非** Intent |
| `GuardedAct::Move` / `GatePayload::Move` | 「cannot move」门；**不**挡 SwapPlaces |

不变量（RR）：交换后 ready/exhausted、卡上 token、附属关系保持（本刀：exhausted + `tokens` place 保留）。

---

## 3. 非范围

- 完整 `seq.effect.swap_places` Catalog / TimingBus 接线  
- 交战威胁区 vs `on` 的完整位置模型（夹具双方均在 `on`）  
- Ethereal Slip 卡面编译 / gdext  
- 把 leave/enter 升成可 nest 效果叶  

---

## 4. 测

```bash
cd arkham_rules && cargo test intent::
```

- 交换后地点对调；CREATED；token/exhausted 保留  
- Restrict Move 仍 Forbid move 发起，但 SwapPlaces commit 成功  
- 同地点 → `SameLocation`  

---

## 5. 修订

| 日期 | 说明 |
|---|---|
| 2026-11-30 | v0.1：AHLP-16 原子 SwapPlaces + 时点视角 API |
