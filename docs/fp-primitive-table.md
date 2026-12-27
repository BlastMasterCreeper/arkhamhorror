# 原语表（重写用）

> **地位**：结算原语与查询原语的闭集。大改目录、译文、内核时以本表为准。  
> **范围**：只钉原语。命名序列见 [fp-named-sequence-table.md](fp-named-sequence-table.md)。游标见 [fp-cursor.md](fp-cursor.md)。内核与译文按本表改钉。  
> **本版**：2026-12-24。

---

## 0. 尺子

原语 = 一次写入，或一次只读。

| 是原语 | 不是原语 |
|---|---|
| 改一张牌的区域或次序 | 抽牌、搜寻、弃牌、进场、离场 |
| 搬若干标记 | 治疗、放毁灭、得资源、造成伤害 |
| 翻面；横置或重整 | 揭示地点、躲避效果 |
| 写入或卸下一条 Registration | `seq.effect.register` 这种目录名 |
| 写一条记事 | 条件句、路由、工程帧 |
| 读地点、连接、距离、特征 | `hunter_one_step` 这类打包查询 |

有词组指代的，是命名或效果种类。它们组合原语，自己不是原语。

---

## 1. 结算原语

闭集。新增必须先改本表。

### 1.1 物理

| id | 写入 | 参数 | 现行实现 |
|---|---|---|---|
| `move_card` | 一张牌从当前区域移到目标区域的指定次序 | `card` · `to` · `index?` | `MoveCard` / `PhysicalOps.move_card` |
| `shuffle` | 一个区域里的牌重排 | `region` | `PhysicalOps.shuffle` |
| `transfer_marker` | 若干标记从一处搬到另一处，含供给池 | `kind` · `amount` · `from` · `to` | `TransferToken` / `StateMutator.transfer_marker` |
| `set_face` | 一张牌哪一面朝上 | `card` · `face` | `SetFace` / `PhysicalOps.set_face` |
| `set_exhausted` | 一张牌或在场敌人是否横置 | `card` · `exhausted` | `SetExhausted` / `PhysicalOps.set_exhausted` |
| `swap_places` | 两实体互换地点，一次写入 | `a` · `b` | `SwapPlaces` |

`move_card` 不查连接，不选目的地。目的区域由调用方事先选定。  
`swap_places` 不是两次 `move_card`。  
资源、行动、伤害、恐惧、毁灭、线索、弹药、充能，一律走 `transfer_marker`。禁止 `adjust`。

### 1.2 信息

| id | 写入 | 参数 | 现行实现 |
|---|---|---|---|
| `register` | 插入一条 Registration | 载荷字段按 schema。改道载荷写 `divert` / `lifetime` / `bearer`，附带字段见 schema §5.1.1。gate 载荷写 `gate` / `lifetime`，有挂靠实体时再写 `bearer`，见 schema §5.1.2 | RegistrationStore |
| `unregister` | 卸下 Registration | 按 `reg_id`，或按改道 `divert` + `bearer`，或按 `lifetime` 卸下该寿命的全部 Registration | RegistrationStore |
| `chronicle_log` | 追加或划掉一条剧本日志 | `text` · `round?` · `section?` · `action?`（`record` \| `cross_out`） | `ChronicleLog` |
| `chronicle_remember` | 写入或覆盖一条记住 | `key` · `value` | `ChronicleRemember` |

Register 只写 Buff / Registration。Forced、反应、免费触发是能力，不走这条原语冒充。

### 1.3 不进本表

这些现行写入先不算规则原语。重写时要么收进上表，要么留在宿主基础设施。

| 现行写入 | 处理 |
|---|---|
| `SetSeatActions` | 收成 `transfer_marker`（行动） |
| `SetController` | 控制权走 Register，不单立原语 |
| `SetAudience` | 可见性，非结算，不计 CREATED |
| `CreateRegion` / `DestroyRegion` | 宿主开关空区域 |
| `FactInsert` / `ConstraintInsert` / `GainInsert` / `GainRemove` / `CompanionRemove` | FP 宿主行，不进规则原语表 |
| `location_tag`、威胁区成员、`attached_to` | 派生索引，随物理维护 |

---

## 2. 查询原语

只读。闭集。

| id | 读出 |
|---|---|
| `location_of` | 实体所在地点 |
| `controller_of` | 卡的控制器 |
| `zone_of` | 卡所在的具体区名 |
| `zone_class` | 区所属类别：场上 / 场外 |
| `top_card` | 牌库或区域顶牌 |
| `char` | 线索、剩余神智等特征 |
| `count` | 集合大小 |
| `sum` / `max` | 对集合成员投影求和 / 取最大值（空集返回 0，如胜利点数汇总、邪教徒最高毁灭） |
| `chronicle_has` / `chronicle_count` / `chronicle_entries` | 读取剧本日志条目存在性、分区条目数与分区条目集 |
| `threat_area_of` | 威胁区 |
| `proj` | 印刷或投影字段 |
| `connecting_to` | 一跳连接地点 |
| `connected_to` | 有限路径联通地点 |
| `shortest_distance` | 最短路长 |
| `nearest_by_path_from` | 集合内最近集 |
| `shortest_distance_eq` | 到目标的距离等值 |
| `add` | 整数和 |
| `sub` | 整数差 |
| `mul` | 整数积 |
| `causing` | 逆向最近匹配帧的字段 |
| `step` | 当前帧字段 |
| `ref` | 座位或指称 |
| `memory` | 本能力内已绑定的名字 |

条件只用关系：`==` `!=` `<` `<=` `>` `>=` `in` `&&` `||` `!`。  
中间集合用查询绑定。只有最终要确认的集合才是候选。

---

## 3. 纸面词落到哪条原语

| 纸面 / 效果种类 | 原语 |
|---|---|
| 放置到已选定地点 | `move_card` |
| 抽一张到手上 | `move_card` |
| 弃牌 | `move_card` |
| 洗牌 | 命名序列 `seq.effect.shuffle` 组合原语 `shuffle` |
| 得 / 失资源，失去行动 | `transfer_marker` |
| 造成 / 治疗伤害或恐惧 | `transfer_marker` |
| 放 / 发现 / 移除线索，放 / 移除 / 防止毁灭 | `transfer_marker`。防止落在这次搬标记之前 |
| 花费弹药、充能 | `transfer_marker` |
| 揭示地点（翻面） | `set_face` |
| 揭示地点后放线索 | `transfer_marker` |
| 横置 / 重整 | `set_exhausted` |
| 躲避效果里的横置 | `set_exhausted` |
| 地点交换 | `swap_places` |
| 获得持续、延时、不能、gate | `register` |
| 卸下上述 | `unregister` |

连接限制写在选目的地，不写进 `move_card`。  
双空精神创伤与击败写在抽牌具名步 `draw_card` 里：条件成立则走创伤与击败，不另开原语。空库规则跟这次抽牌的来源走，留在 `seq.draw` 内。`draw_card` 用 `top_card` 取顶牌送进过渡区 `transit`，随后统一交由 `seq.enter_hand` 揭示、发起显现并按敌人生成 / 诡计弃置 / 玩家牌移入手牌分流。结算后仍停在 `limbo` 的牌由框架后续处理。

---

## 4. 重写时停用

- 用 `seq.effect.*` 冒充原语。
- 为未精简的条件句新开原语或命名。
- `move_kind`、目的地限制参数。
- 打包查询，如 `hunter_one_step`。
- 真空调用原语：原语只在已进入的手续或效果体里执行。
