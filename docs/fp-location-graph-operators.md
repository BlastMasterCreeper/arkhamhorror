# FP 地点图算子（闭集）

> **对照**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md) Val / CandidateFilter BNF · [fp-keyword-translation.md](fp-keyword-translation.md) 猎手 / 巡逻 · [fp-translation-hard-rules.md](fp-translation-hard-rules.md)  
> **范围**：翻译 IR 的地点图查询。不改 Rust / Godot。  
> **已钉**：一跳连接、有限路径、最短路长、按该距离的最近集、一步三条件。  
> **未钉**：单向、卡面阻挡、地点不在场、无限距离的数值哨兵。下列开放项只录规则原文，不补裁决。

---

## 1. 闭集

| 名字 | 层 | 定义 |
|---|---|---|
| 一跳 | 查询 | 表面写 `location distance_to(L) == 1`。装载形用 `shortest_distance_eq`。旧 `connecting_to` 不再作为书写形。 |
| `connected_to` | Val → 地点集合 | **connected**：与给定地点之间存在**有限路径**的地点。Val 为地点集合时，取各地点联通集之并。猎手 / 巡逻一步用 `in: connected_to(目标地点或留下的相关地点集)`。 |
| `shortest_distance` | Val → 整数 | **shortest_distance**：`{ from, to }` 两地点最短路长度（连接数）。`to` 为地点集合时，按成员分别求值，供一步等值使用。 |
| `nearest_by_path_from` | CandidateFilter | **nearest_by_path**：在本 filter 其余字段收窄后的集合内，取 `shortest_distance(参照地点, 候选地点)` 最小的候选。等距则全留。猎手最近集用 `Query` + `matching` 读本字段，不写 `Candidates`。 |
| `farthest_by_path_from` | CandidateFilter | **farthest_by_path**：在本 filter 其余字段收窄后的集合内，取候选地点到参照集合各成员最短路的最小值，再留该值最大的候选。等远则全留。最远空地点先用 `no_investigators` 收窄，再用本字段。 |
| `shortest_distance_eq` | CandidateFilter | 候选地点到 `to` 的 `shortest_distance` **等于** `equals`。候选是地点时 `from` 为该地点。`to` 为地点集合时，候选对集合中至少一处满足等值即保留。 |
| `sub` | Val | `[左, 右]` 整数差。一步等值写 `sub(当前最短距, 1)`。 |

`connecting_to` / `connected_to` 是读头，不是 Cond 谓词。比较距离用 `eq` / `cmp`，或 filter 上的 `shortest_distance_eq`。

不另开 `path` 列表算子。等长一步由下面三条件组合。猎手中间集合用 `Query` 按原语逐步绑定，不另开一趟吞掉逐步计算的算子。只有最终一步地点写 `Candidates`。

**禁**：`unique`（恰一成员走既有确认：自动确认并绑定 `memory`）；`blocked_move`（阻挡未裁决，不进闭集）。

---

## 2. 猎手一步（已钉）

猎手中间集合是查询，不是候选。`hunter:move` 用 `Query` 逐步绑定这些集合，中间集合不 Ask。只有最终一步地点写 `Candidates`。既有确认只作用于该一步集。

原语步：

1. 相关地点：`location_of(全体调查员)`。本拍不按目标调查员过滤。
2. 最近集：`matching` 地点 `in` 相关地点，再 `nearest_by_path_from` 敌人当前地点。等距则全留。
3. 仅当最近相关地点多于一处时，才取这些地点上的调查员，按印刷猎物指令收窄，再取其地点。最近相关地点恰一处时，目标调查员不起筛选作用。
4. 一步过滤：对留下的相关地点集做下面三条件；集合多于一处时取朝各地点的一步之并。本步是唯一的 `Candidates`。

已钉相关地点为 T，当前地点为 A，候选地点为 C：

1. C 连接 A：`at: { connecting_to: A }`
2. C 与 T 联通：`in: { connected_to: T }`
3. 距离恰少 1：`shortest_distance_eq: { to: T, equals: sub(shortest_distance(A, T), 1) }`

巡逻一步在确认指定目标之后用同一组：连接当前、与已选目标联通、距离恰少 1。

当前与目标不联通时，条件 2 使候选为空，不移动。这只使用已钉的 `connected_to`，不引入无限距哨兵。

---

## 3. JSON 形

```json
{ "connecting_to": { "location_of": { "step": "subject" } } }
{ "connected_to": { "memory": { "key": "hunter_targets" } } }
{ "shortest_distance": { "from": { "location_of": { "step": "subject" } }, "to": { "memory": { "key": "hunter_targets" } } } }
{ "nearest_by_path_from": { "location_of": { "step": "subject" } } }
{ "shortest_distance_eq": { "to": { "memory": { "key": "patrol_target" } }, "equals": { "sub": [ { "shortest_distance": { "from": { "location_of": { "step": "subject" } }, "to": { "memory": { "key": "patrol_target" } } } }, { "lit": 1 } ] } } }
```

---

## 4. 开放项（不裁决）

已钉语义保持上表。下列情形的求值等裁决后再补。

### 4.1 单向连接

规则原文：

- Grimoire **Move**：*Connecting locations are identified on the location card representing the entity's current location.*
- 2026 核心规则书 **Move**：*Some location connections may change when a location is revealed, symbolizing a locked door or one-way journey!*
- 仓库设计测例 L-06（`docs/design/09-location-graph.md`）：*Connection 单向 | 不能反向 Move*。

未钉：`connecting_to` / `connected_to` / `shortest_distance` 按当前地点标出的有向边，还是按「任一侧列出即连通」。

### 4.2 卡面阻挡移动或寻路

规则原文：

- FAQ / ArkhamDB **Nearest**：*Nearest refers to the entity of the specified kind at a location that can be reached in the fewest number of connections, even if one or more of those connections are blocked by another card ability. The path to the nearest entity is the "shortest" path to that entity.*
- Grimoire **Hunter**：*If a hunter enemy would be compelled to move into a location but is blocked by a card ability, that enemy does not move.*
- Grimoire **Patrol**：*If an enemy with the patrol keyword would be compelled to move toward a target but is blocked by a card ability, that enemy does not move.*
- FAQ 1.21：**Being at No Location**：*If an effect (such as a "cannot move" effect) would cause an investigator or enemy to not be at a location, ignore that effect.*

未钉：算路是否忽略阻挡；`connecting_to` 是否仍列出被挡边；迈步被挡时如何查询。猎手 / 巡逻 JSON 暂不写阻挡谓词。

### 4.3 地点不在场

规则原文：

- Grimoire **In Play and Out of Play**：*each location in the play space* 在场；*Cards in a player’s hand, in any deck, in any discard pile, in the victory display, and those that have been set aside and/or removed from the game are all considered out of play.*
- Grimoire **Location Cards**：多数地点以未揭示状态进场；调查员进入未揭示地点才揭示。敌人进入未揭示地点则保持未揭示（**Move**）。
- 仓库设计 OQ-08-04：*Patrol 目标 location 不在 play — 不移动还是 discard？*

未钉：连接符号指向尚未进场的地点时，该地点是否进入 `connecting_to` / 路径宇宙；巡逻目标不在场时算子如何求值。

### 4.4 无限距离的数值哨兵

规则原文：规则书用连接数计最近 / 最短路（**Nearest**、**Hunter**、**Patrol**、**Farthest** 例：*5 connections away*）。没有给出「无路」的数值写法。

未钉：无有限路径时 `shortest_distance` 返回什么；该值能否进入 `sub` / `cmp` / `nearest_by_path_from`。不连通的猎手 / 巡逻一步目前只靠 `connected_to` 收成空候选。
