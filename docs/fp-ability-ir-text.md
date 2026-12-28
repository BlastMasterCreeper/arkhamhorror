# FP 规则内核语言（AbilitySpec 书写形）

> **地位**：这是规则内核的专用编程语言，用来写 `AbilitySpec`。JSON 仍是装载形（[fp-ability-ir-schema.md](fp-ability-ir-schema.md)）。  
> **编译**：源程序 → 既有封闭 JSON `AbilitySpecIr`。装载器只吃 JSON。  
> **本版**：钉语言与编译对照。文本 IR 版译文见 [fp-ir-edition.md](fp-ir-edition.md)。不改 Rust / Godot。  
> **对照**：schema · [fp-translation-hard-rules.md](fp-translation-hard-rules.md) · [fp-location-graph-operators.md](fp-location-graph-operators.md) · [fp-keyword-translation.md](fp-keyword-translation.md)。  
> **禁糖**：查询保持原语，嵌套可用；不把整段规则收成打包函数；不加 `hunter_one_step`。表面语法可以更好写，编译后仍是原来的 Val / Filter / `flow`。

---

## 0. 这门语言要解决什么

作者写的是规则，不是 JSON。因此：

| 要 | 不要 |
|---|---|
| 像小语言：声明、块、语句、表达式 | `eq (...)` / `cmp (..., ge, ...)` / `"all": [...]` |
| 条件用 `&&` `==` `>` | 字符串 op |
| 读头用 `subject.exhausted` · `step.damage` | 层层 `{ "step": "subject" }` |
| 导航与集合用 `investigator at subject.location` · `asset "01514" in play` | `matching` + `entity` 对象 |
| 效果用 `seq.effect.move(...)` | `{ "flow": { "flow_id", "env" } }` |
| `let` 命名中间查询 | 把中间集写成候选 |
| 只对最终目标/分摊写 `select` | 在源程序里写问询 |

编译器负责补上 JSON 所需的字段名、`matching.entity`、`memory` 键。作者不手写装载形。

钉死的语义不变：时点 ≠ 条件；`let` 不是候选、不写跨步记忆；问询不进源程序（零候选 dry-run 失败，恰一自动确认，多目标才问）。

---

## 1. 词法

空白分隔记号。注释：`//` 到行末，或 `--` 到行末。

```text
Ident      = [A-Za-z_][A-Za-z0-9_]*
BindName   = Ident                         -- 不得为保留字
FlowSeg    = [A-Za-z0-9_]+
FlowId     = "seq" ("." FlowSeg)+
AbilityId  = Ident (":" (Ident | Int))?
Int        = [0-9]+
String     = '"' { 非引号 | '\"' } '"'
Bool       = "true" | "false"
```

运算符（最长匹配）：

```text
&&   ||   !   ==   !=   <   <=   >   >=   ..   =>
+    -    *    .    |    &    \
:    ,    ( )  { }  [ ]
```

`=` 只用于 `let`。`..` 用于 `select` 的数量区间（如 `1..3` / `0..*`）。`|` / `&` / `\`（同 `except`）用于集合并/交/差。`=>` 用于 `where` / `max_by` / `min_by` 显式谓词绑定名（默认 `it`）。流程 id 由词法一次识别为 `FlowId`，其中的 `.` 不是字段访问。

保留字：

```text
card ability on when limit costs effects
always success test_kind performing created exists
let if else then and repeat until empty pass
select from where except max_by min_by
once per unlimited group
at in
true false null
```

`seq.*` 是流程名，不是保留字表里的普通 Ident。

源程序**禁止**出现 JSON 条件键：`eq` `cmp` `all` `any` `not` `includes` `lit` `ref` `matching`。

---

## 2. 程序与能力

```text
Program       = { CardBlock | CampaignBlock | ScenarioBlock | Ability }

CardBlock     = "card" String "{" { Ability } "}"
CampaignBlock = "campaign" String "{" { Ability } "}"
ScenarioBlock = "scenario" String "{" { Ability } "}"

Ability   = "ability" AbilityId ":" AbilityKind "{"
              [ Hook ]
              [ When ]
              [ Limit ]
              [ Costs ]
              Effects
            "}"

AbilityKind = reaction | forced | free | action | play
            | constant | skill | keyword | revelation | instruction
```

卡牌语料（[fp-cards-ir.md](fp-cards-ir.md)）中的全部能力须包裹在 `card "<card_code>" { ... }` 顶层块内（不得为空块）：编译器自动为块内每条能力注入 `"card_code": "<card_code>"`，并将局部 `ability_id` 规范化为全局唯一的 `"<card_code>:<ability_id>"`。剧本与冒险语料（如 [fp-campaign-notz-ir.md](fp-campaign-notz-ir.md)）同理可使用 `campaign "<campaign_id>" { ... }` / `scenario "<scenario_id>" { ... }` 顶层块，分别自动注入 `"campaign_id"` / `"scenario_id"` 并加前缀确保全局唯一。框架规则、关键词与指令文件仍直接写顶层 `ability`。

`instruction` 是能力来源 **指令**（instruction）。猎物（Prey）、指定目标 only、生成指示（Spawn –）走本种类。指令可以挂成能力，因为它们改道既有手续；指令自己不开时点。既有手续读取已挂上的指令后自行改道。生成指示订 `seq.encounter.spawn when` 挂改道；无生成指示时框架走默认威胁区。`keyword` 仍只表示关键词展开来源。

可选头（写在 `:` 种类之后、`{` 之前，或块内 `on` 之前）：

```text
zone hand | committed | discard | play
action fight | evade | investigate | move | engage | parley | resign
play fast | play fast timed         -- 分别编译 play_form fast_window / fast_timing
```

`play fast timed` 只表示有时点快速打出；具体时点仍写在 `on`。无时点快速打出仍是 `play fast`。非 `play` 写 `play fast` → 编译失败。

### 2.1 挂钩 `on`

作者写流程 + 时点用语。槽由用语推出，不必手写 `simultaneous`。

```text
Hook = "on" FlowId Timing
     | "on" FlowId "resolve"
     | "on" FlowId "step" NamedStep Timing
     | "on" FlowId "step" NamedStep "resolve"
     | "on" "[" FlowId { "," FlowId } "]" [ "step" NamedStep ] Timing
     | "on" Primitive Timing
     | "on" "response_window"

Timing  = "would" | "when" | "if" | "at" | "after" | "the" "first" "time"
NamedStep = begin | commit | reveal | apply_symbols | determine_skill
          | determine_success | apply_results | end
          | draw_card | resolve_drawn
          | round_begins | round_ends
          | phase_begins | phase_ends | place_doom | draw_encounter
          | turn_begins | take_action | turn_ends
          | hunter_move | engaged_attacks
          | flip_mini_cards | ready_exhausted | draw_and_resource | check_hand_size | …
```

| 源程序 | 编译 `slot` / `timing_word` |
|---|---|
| `on seq.enemy at` | `simultaneous` / `at` |
| `on seq.skill_test step determine_success after` | `after` / `after`，`step: determine_success` |
| `on seq.skill_test step determine_success resolve` | `resolve`，`step: determine_success`，无 `timing_word`。框架手续体用 |
| `on seq.chaos.reveal when` | `simultaneous` / `when` |
| `on seq.draw step resolve_drawn when` | `simultaneous` / `when`。单张牌确定抽出时（险境武装、涌动武装、`hidden:skip_public_reveal`） |
| `on seq.draw step resolve_drawn resolve` | `resolve`，无 `timing_word`。只许 `framework:resolve_drawn`（移入 `inv.transit` 并按牌型默认收束） |
| `on seq.draw step resolve_drawn after` | `after` / `after`。单张抽出结算完毕（险境卸下、涌动再抽） |
| `on seq.enter_hand resolve` | `resolve`，无 `timing_word`。只许 `framework:enter_hand`（纯粹加入手牌；非抽牌弱点转发 `seq.draw(step: resolve_drawn)`） |
| `on seq.perform resolve` | `resolve`，无 `timing_word`。框架 `framework:perform` 与被发起能力（`play` / `action` / `free` / `revelation`）结算体；上述直接发起能力在源程序里**可省略 `on`**，由编译器自动补全 |
| `on seq.perform after` | `after` / `after`。只许 `framework:limbo_follow` |
| 框架基本行动（`action:<type>`）不写 `on` | 默认 effects 由 `resolve_effects` 结算，JSON 无 `hook`，不订 `seq.perform` |
| `constant`（持续能力） | **双形态**：① 静态持续省略 `on`（JSON 无 `hook`，仅允许声明式 `register`，且 `zone hand` 与 `while_in_hand` 联动校验）；② 带时点的持续替代 / 被动触发直接写 `on <seq/primitive> would\|when\|after`（保留 `constant` 身份与分帧 `step.*` 校验）。**禁止**对 `constant` 写假的 `on seq.perform resolve` |
| `on move_card after` | `primitive: move_card`，进场 / 离场再按区划类别过滤 |
| `on response_window` | `window: response`，`slot: resolve`，无 `timing_word`。只许 `framework:reaction_trigger`。该单元是响应窗自己的 resolve 体 |
| `on seq.draw step draw_card resolve` | `resolve`，`step: draw_card`。单张抽取（空库规则、`top_card`、调度弱点直入 `opening_weakness`，其余调 `seq.draw(step: resolve_drawn)`） |

`resolve` 不得再跟时点用语。`after` 的用语就是 `after`。

### 2.2 条件头 `when`

```text
When = "when" Cond
     | "when" "always"
```

无额外条件省略 `when`，编译为 `always`。`when always` 仍合法，与省略同义。成功、检定种类、同地停步有条件时再写 `when`，不写进 `on`。

### 2.3 限制 / 费用 / 效果

```text
Limit   = "limit" "unlimited"
        | "limit" "once" "per" Period
        | "limit" "group" "once" "per" Period
        | "limit" Int "per" Period
Period  = round | phase | game | turn | test_or_ability

Costs   = "costs" Block          -- 空块 = []
Effects = "effects" Block        -- 至少一条语句
Block   = "{" { Stmt } "}"
```

必写：`effects`；时点驱动能力（`reaction` / `forced` / `play fast timed` / `skill` / `keyword` / `instruction`）必写 `on`。种类写在 `ability` 行。

`on`（直接发起与静态持续）、`when` / `limit` / `costs` 可缺省：

| 源程序省略 | 编译 JSON |
|---|---|
| `action` / `free` / `revelation` / 非 `timed` 的 `play` 无 `on` | `"hook": { "flow_id": "seq.perform", "slot": "resolve" }`（框架基本行动 `action:<type>` 除外，不写 `hook`） |
| `constant` 无 `on` | 无 `"hook"` 字段（静态持续挂载；只允许声明式 `register`，`costs=[]`，`limit="unlimited"`） |
| 无 `when` | `"condition": { "always": null }` |
| 无 `limit` | `"limit": "unlimited"` |
| 无 `costs` | `"costs": []` |

有额外条件、次数限制或冒号附加费时再写。`when always`、`limit unlimited` 与 `costs { }` 仍合法，与省略同义。JSON 装载形仍保留 `condition` / `limit` / `costs`。

---

## 3. 条件

优先级（高 → 低）：`!` → `*` → `+` `-` → 比较与 `in` → `&&` → `||`。括号可改。比较不连锁。

```text
Cond  = Or
Or    = And { "||" And }
And   = Not { "&&" Not }
Not   = "!" Not | Rel
Rel   = Expr RelOp Expr
      | "exists" "(" Set ")"
      | "always"
      | "success"
      | "test_kind" "==" TestKind
      | "performing" "==" Name
      | "created" "(" ( "prev" | "self" ) ")" "==" Int
      | "(" Cond ")"
RelOp = "==" | "!=" | "<" | "<=" | ">" | ">=" | "in"
```

| 源程序 | JSON |
|---|---|
| `A && B` | `{ "all": [A, B] }` |
| `A \|\| B` | `{ "any": [A, B] }` |
| `!C` | `{ "not": C }` |
| `A == B` | `{ "eq": [A, B] }` |
| `A != B` | `{ "not": { "eq": [A, B] } }` |
| `A < B` / `<=` / `>` / `>=` | `cmp` · `lt` / `le` / `gt` / `ge` |
| `E in S` | `{ "includes": [S, E] }` |
| `exists(S)` | `{ "cmp": { "left": { "count": { "set": S } }, "op": "ge", "right": { "lit": 1 } } }` |
| `!exists(S)` | `{ "eq": [{ "count": { "set": S } }, { "lit": 0 }] }` |
| `success` | `{ "success": true }` |
| `!success` | `{ "success": false }` |
| `test_kind == investigation` | `{ "test_kind": "investigation" }` |
| `created(prev) == 0` | `{ "created_eq": { "step": "prev", "n": 0 } }` |

`!` 否定条件。已知布尔型实体投影（`revealed` / `exhausted` / `engaged` / `is_weakness` / `hidden` / `has_revelation` / `has_objective` 等）可直接作为条件原子（如 `it.revealed && !it.exhausted`，编译为 `eq(..., true)` / `not(eq(..., true))`），也可显式写 `== true` / `== false`。集合非空/为空优先写 `exists(S)` / `!exists(S)`，编译为既有 `count` 比较，不增 JSON 节点。

例：

```text
when success && test_kind == investigation

when subject.exhausted == false
  && subject.engaged == false
  && !exists(investigator at subject.location)

when step.succeed_by >= 2

when source in step.subjects
  && step.causing_flow == "seq.enemy.attack"
  && step.damage > 0

when step.source == step.investigator.deck
```

---

## 4. 表达式（查询原语）

表达式分三级：值、集合、过滤。查询算子仍是原来那些，只是写成可读形式。

### 4.1 值 `Expr`

```text
Expr = Sum
Sum  = Prod { ("+" | "-") Prod }
Prod = Atom { "*" Atom }
Atom = Int | Bool | String
     | Name
     | FlowId                         -- 仅比较场合字面，如 step.causing_flow == "…" 更常见；裸 FlowId 编译为 lit
     | Atom "." Field                 -- subject.exhausted · step.damage
     | Call
     | "(" Expr ")"

Call = Prim "(" [ Arg { "," Arg } ] ")"
Arg  = Expr | Set | Name ":" Expr | Name ":" Set
```

`+` → JSON `add`，`-` → JSON `sub`，`*` → JSON `mul`。

字段访问与可组合点号导航（左结合，支持任意链式组合）：

| 源程序 | JSON |
|---|---|
| `subject` | `{ "step": "subject" }`（本能力挂钩帧的主体实体） |
| `step.<field>` | `{ "step": "<field>" }`（帧字段严格走 `step.`，不与实体属性混淆） |
| `controller` / `source` / `performing` / `triggerer` / `active_investigator` / `lead_investigator` / `current_agenda` / `current_act` | `{ "ref": "…" }` |
| `E.location` | `{ "each_in": { "entity": "location", "at": E } }`（`location at E` 的可组合导航形） |
| `E.owner` | `{ "each_in": { "entity": "investigator", "owns": E } }`（`investigator owns E`） |
| `E.controller` | `{ "each_in": { "entity": "investigator", "controls": E } }`（`investigator controls E`） |
| `E.hand` / `E.deck` / `E.discard` / `E.threat_area` / `E.transit` / `E.opening_weakness` / `E.mulligan_aside` / `E.campaign_deck` | `{ "each_in": { "entity": "region", "zones": ["…"], "host": E } }`（席位宿主区域对象，其中 `deck`→`investigator_deck`，`discard`→`investigator_discard`） |
| `E.<char>`（`clues` / `clue_value` / `doom` / `doom_threshold` / `resources` / `actions_remaining` / `damage` / `horror` / `health` / `sanity` / `remaining_sanity` / `shroud` / `enemy_damage` / `enemy_horror` / `physical_trauma` / `mental_trauma` / `unspent_xp` / `cost` / `willpower` / `intellect` / `combat` / `agility` 等） | `{ "char": { "of": E, "name": "<char>" } }`（与 `char(E, <char>)` 同义） |
| `E.<proj>`（`card_type` / `card_code` / `face` / `traits` / `keywords` / `host` / `is_weakness` / `hidden` / `has_revelation` / `has_objective` / `revealed` / `exhausted` / `engaged` / `killed` / `insane` / `victory` / `skip_public_reveal` / `spawn_divert` / `spawn_legal` / `spawn_prey` 等） | `{ "proj": { "of": E, "field": "<proj>" } }`（与 `proj(E, <proj>)` 同义） |

链式组合示例：

- `source.owner.discard` → `region in investigator_discard host (investigator owns source)`
- `controller.location.clues` → `char((location at controller), clues)`
- `card in controller.hand` → `card in (region in hand host controller)`
- `(location "01115").clue_value` → `char(location card_code "01115", clue_value)`

帧字段按当前挂钩帧 `(flow_id, step)` / `primitive` / `seq.skill_test insert` 分帧校验（`causing(flow_id, field)` 亦按目标 `flow_id` 帧校验；`hook.step` 与 `env.step` 按 `FLOW_NAMED_STEPS` 分流校验）。`actor` / `performing` 已退场：统一用 `step.investigator` 与座位 `performing`。

严格标识符与枚举规则：

- **禁止未绑定裸标识符静默降级为 `lit`**：表达式、条件、具名实参中出现的裸标识符必须是当前作用域已绑定变量（`let` / `select` / `repeat` / `bind_key` / `bind_picked` / `bind_cancelled`）、内置座位（`REFS`）、`subject` / `step.*`、具名集合或对应位置的闭集枚举值；否则编译报错。
- **特征名（`"Elite"` / `"Tome"` / `"Monster"` 等）、结局编号（`"R1"` / `"NO_RESOLUTION"`）、战役记录键、以及 `options(...)` 选项值比较**一律写引号字符串；对 `options(...)` 绑定的变量做 `==` / `!=` 比较时，编译器还会静态校验该字符串属于其声明的选项闭集。
- **实体类实参**（`target` / `enemy` / `investigator` / `card` / `cards` / `bearer` / `owner` / `subject` / `location` / `amount_plan`）禁止传入非变量的裸枚举字面量。

`move_card` 帧上 `origin` / `destination` 是区，与 hidden 的 `step.destination == hand` 同型。`seq.effect.move` 帧上同名字段是地点，与 `step.origin == source.location` 同型。

禁止旧函数形 `location_of` / `controller_of` / `zone_of` / `threat_area_of` / `connecting_to` 与 `.zone`（所在区一律写成员判断 `source in hand`）。点号导航在编译期直接展开为封闭 JSON 的 `each_in` / `char` / `proj`，不增加任何装载器新节点。

原语调用（名字与 schema 同，只是改成调用形）：

| 源程序 | JSON Val |
|---|---|
| `top_card(R)` | `{ "top_card": R }`。`R` 是牌库或区域查询，读出顶牌 |
| `zone_class(z)` | `{ "zone_class": z }`。`z` 是区；读出 `in_play` 或 `out_of_play` |
| `char(x, clues)` | `{ "char": { "of": x, "name": "clues" } }`（可简写为 `x.clues`） |
| `count(S)` | `{ "count": { "set": S } }` |
| `sum(S, [x =>] E)` / `max(S, [x =>] E)` | `{ "sum" \| "max_val": { "over": S, "bind": "it"\|"x", "of": E } }`（支持一元负号 `-E`） |
| `chronicle_has(text)` / `chronicle_count(sec)` / `chronicle_entries(sec)` | 剧本日志存在性条件 / 分区计数 / 分区条目集 |
| `connected_to(x)` | `{ "connected_to": x }` |
| `shortest_distance(a, b)` | `{ "shortest_distance": { "from": a, "to": b } }` |
| `causing(seq.enemy.attack, subject)` | `{ "causing": { "land": { "flow_id": "seq.enemy.attack" }, "step": "subject" } }` |
| `proj(x, card_type)` | `{ "proj": { "of": x, "field": "card_type" } }`（可简写为 `x.card_type`） |
| `prey_designated_target(x)` | `{ "prey_designated_target": { "of": x } }` |

具体区：`source in hand`，或 `move_card` 帧上 `step.destination == hand`。

进场：

```text
zone_class(step.origin) == out_of_play
&& zone_class(step.destination) == in_play
```

离场把两侧类别对调。禁止用区名比较判场上 / 场外。`in_play` / `out_of_play` 只作 `zone_class` 的类别字面。

`let` 名、`select` 名在表达式里直接用，编译为 `{ "memory": { "key": 名 } }`。这是装载形的能力内指称。

共用区域用已有集合名：`encounter_deck`、`encounter_discard`。席位区域用宿主点号导航 `E.deck` / `E.discard` / `E.hand` / `E.threat_area`（等价于 `region in <区> host E`，编译为同一 `each_in` 区域查询）：

```text
seq.draw(amount: 1, investigator: controller)
seq.effect.shuffle(region: controller.deck, from: controller.discard)
seq.effect.search(investigator: controller, deck: controller.deck)
seq.effect.discard_card(card: source, destination: source.owner.discard)
```

取某席位某区里的牌，直接写 `in E.<区>`：

```text
card in step.investigator.deck
card in controller.discard
card in controller.hand
```

`owned_by` / `.owner` 只用于牌的所有权。纸面 *you control* 仍写 `controlled_by` / `.controller`。席位牌库、手牌、弃牌堆、威胁区按区域宿主指出。

`move_card` 的 `to` 可写共用区名（如 `transit`、`play`、`encounter_discard`）或席位区域查询（如 `step.investigator.hand`、`controller.threat_area`）；`move_card` 帧上的 `step.destination` 仍读出目标所属区名（如 `hand`）。

### 4.2 集合 `Set`

集合是查询，支持完整**两层布尔代数**（集合间 `|` 并、`&` 交、`\` / `except` 差 + 元素级 `where [x =>] <Cond>` 布尔谓词）与极值算子 `max_by` / `min_by`。优先级：`where` / `max_by` / `min_by`（最紧）→ `&` → `\` / `except` → `|`（最松），`(...)` 可改序。

```text
Set        = SetUnion
SetUnion   = SetDiff { "|" SetDiff }
SetDiff    = SetInter { ("\\" | "except") SetInter }
SetInter   = SetPostfix { "&" SetPostfix }

SetPostfix = SetBase { PostfixOp }
PostfixOp  = "." Field
           | "where" [ Ident "=>" ] Cond            -- 默认绑定元素变量 it
           | ("max_by" | "min_by") [ Ident "=>" ] Expr

SetBase = "(" Set ")"
        | ( Entity | CardTypeEntity ) [ String ] [ FilterTail ]
        | "each" "(" Set ")"
        | "union" "(" Set { "," Set } ")"           -- 并集兼容简写，等价 A | B
        | BindName [ FilterTail ]
        | "campaign_investigator_cards"             -- 本剧本该玩家可选的调查员卡
        | "scenario_special_types"                  -- 本场冒险设置给出的特殊标记种类
        | "collected_reactions"                     -- 本响应窗收集到的反应所在的牌
        | "encounter_deck" | "encounter_discard"
        | "set_aside"
        | "transit" | "opening_weakness" | "mulligan_aside"
        | Call                                      -- connected_to 等集合调用
        | Expr                                      -- 点号导航或单实体（如 controller.location / subject）

Entity         = investigator | enemy | location | card | region | amount_leg
CardTypeEntity = asset | event | skill | treachery | agenda | act | scenario_reference

FilterTail = { FilterField }

FilterField =
    "at" Expr
  | "in" Expr
  | "attached_to" Expr
  | "exhausted" Bool
  | "engaged" Bool
  | "engaged_with" Expr
  | "traits" Traits
  | "without_traits" "[" String { "," String } "]"   -- 兼容简写，脱糖为 filter_where
  | "any_traits" "[" String { "," String } "]"       -- 兼容简写，脱糖为 filter_where
  | "keywords" "[" String { "," String } "]"
  | "keyword_exclude" "[" String { "," String } "]"  -- 兼容简写，脱糖为 filter_where
  | "card_types" "[" String { "," String } "]"
  | "owned_by" Expr
  | "owns" Expr
  | "controlled_by" Expr
  | "controls" Expr
  | "host" Expr
  | "other_than" Expr                                -- 兼容简写，脱糖为 set_diff
  | "revealed" Bool
  | "card_code" String
  | "has_revelation" Bool                            -- 兼容简写，脱糖为 filter_where
  | "no_enemies" Bool                                -- 兼容简写，脱糖为 filter_where
  | "no_investigators" Bool                          -- 兼容简写，脱糖为 filter_where
  | "max_remaining_sanity" Int                       -- 兼容简写，脱糖为 filter_where
  | "matching_skill" Expr
  | "nearest" "from" Expr             -- 编译 nearest_by_path_from
  | "farthest" "from" Expr            -- 编译 farthest_by_path_from
  | "distance_to" "(" Expr ")" "==" Expr   -- 编译 shortest_distance_eq
  | "prey_redirect" "(" Expr ")"       -- among 固定 nearest_by_path
  | "printed_prey" "(" Expr ")"        -- 按该敌人印刷猎物标准收窄调查员
  | "designated_patrol_target" "(" Expr ")"
```

编译与推荐写法：

- **集合布尔代数**：`A | B` → `{"set_union": [A, B]}`；`A & B` → `{"set_intersect": [A, B]}`；`A \ B` 或 `A except B` → `{"set_diff": {"from": A, "exclude": B}}`。
- **元素布尔谓词 `where`**：`S where P` → `{"filter_where": {"over": S, "bind": "it", "pred": P}}`，谓词内 `it`（或显式 `x => ...`）编译为词法变量 `{"var": "it"}`，不污染能力级 `memory`：
  - `location where it.revealed && !exists(enemy at it)`
  - `enemy engaged_with step.investigator where !it.exhausted && !("massive" in it.keywords)`
  - `asset in controller.hand where ("Item" in it.traits || "Ally" in it.traits) && it.cost <= 3`
  - 双层嵌套需要同时引用外/内层元素时写显式绑定：`location where loc => exists(enemy at loc where e => e.enemy_fight > loc.shroud)`
- **极值 `max_by` / `min_by`**：`S max_by E` → `{"extrema": {"over": S, "bind": "it", "order": "max", "by": E}}`（平手保留集合，接 `select` 自动裁决平手），如 `location where !exists(card "01174" attached_to it) max_by it.clues`。
- **兼容简写脱糖**：旧简写 `union(...)` / `other_than` / `without_traits` / `any_traits` / `keyword_exclude` / `no_enemies` / `no_investigators` / `max_remaining_sanity` / `has_revelation` 仍受解析器支持，但一律在编译期脱糖为规范 `set_union` / `set_diff` / `filter_where`，保持 JSON AST 极简正交。
- **一等卡牌类型名词与内联卡号**：`asset "01514" in play controlled_by controller` → `{ "entity": "card", "card_types": ["asset"], "card_code": "01514", "zones": ["play"], "controlled_by": { "ref": "controller" } }`。
- **空间与归属**：`at`、`in`、`attached_to`、`owned_by`/`E.owner`、`controlled_by`/`E.controller`、`E.hand`/`E.deck`/`E.discard`/`E.threat_area`、`each(S)`。

`nearest from x` 是 `nearest_by_path_from` 的可读写法，不是新算子。

读法 `nearest_by_path among S from x` 仍然接受，等价于：

```text
location in S nearest from x
```

禁止 `hunter_one_step`、`unique`、`blocked_move`、`enemies_at`。

### 4.3 集合值距离

与 [fp-location-graph-operators.md](fp-location-graph-operators.md) 同：

- `connected_to(T)`：`T` 为集合时取联通并
- `shortest_distance(A, T)`：`T` 为集合时按成员分别求值
- 过滤里 `distance_to(T) == N`：`T` 为集合时，对至少一处满足等值即保留

猎手目标集等距，所以 `shortest_distance((location at subject), targets) - 1` 与到任一成员相同。

---

## 5. 语句

```text
Stmt = Let | If | Then | And | Repeat | Select | Flow | Primitive
     | PayCosts | ResolveEffects | ConsumeLimit
     | "empty" | "pass"

PayCosts = "pay_costs"
ResolveEffects = "resolve_effects"
ConsumeLimit = "consume_limit" "(" ")"

Primitive = PrimName "(" [ Named { "," Named } ] ")"
PrimName = move_card | shuffle | transfer_marker | set_face | set_exhausted
         | swap_places | register | unregister | chronicle_log | chronicle_remember

Lifetime = while_in_play | while_hidden_in_hand | while_in_hand
         | while_engaged | until_end_of_round
         | while_in_campaign | while_in_game | while_setup
         | duration

Let = "let" BindName "=" Expr
    | "let" BindName "=" Set

If  = "if" Cond Block [ "else" Block ]

Then = (Stmt | Block) "then" (Stmt | Block)   -- 纸面 Then；多步侧用 { … } 包成序列组（编译为 {"group":[…]}）
And  = (Stmt | Block) "and" (Stmt | Block)    -- 纸面 And；≠ 条件 &&；多步侧用 { … } 包成序列组

Repeat = "repeat" Expr Block
       | "repeat" BindName "in" Set Block
       | "repeat" BindName "in" Set "order" "player_order" Block
       | "repeat" "until" Cond Block

Select   = "select" [ "optional" ] [ "assign" ] [ Quantity ] BindName "from" SelectSpec
Quantity = "any"
         | "up_to" Expr
         | Expr [ ".." ( "*" | Expr ) ]
SelectSpec = Set
           | "union" "(" Set { "," Set } ")"
           | "options" "(" String { "," String } ")"

Flow = FlowId "(" [ Named { "," Named } ] ")" [ Inserts ]
Named = Ident ":" ( Expr | Set | FlowId | String | Int | Bool | KindList )
KindList = "[" Ident { "," Ident } "]" | "[]"

Inserts = "{" { InsertAt Block } "}"
InsertAt = after_st_1 | after_st_6 | in_st_7 | before_st_8
```

`inserts` 拼装点编译：

| 源程序 | JSON `at` |
|---|---|
| `after_st_1` | `after_st_1_frame` |
| `after_st_6` | `after_st_6_after_window` |
| `in_st_7` | `in_st_7_batch` |
| `before_st_8` | `before_st_8` |

仅 `seq.skill_test(...)` 可带拼装块。

### 5.1 `let`

`let` 给本能力里的一次查询起名。不是候选，不问询，不写跨步记忆。绑定名不得与保留字、座位名（`REFS`）、区名（`ZONES`）、内置集合名或实体名重名；同一顺序块内不得重复绑定同名。互斥 `if / else` 两分支同时绑定的同名在分支后汇合可见；仅单分支绑定的名字不得在分支外读取。

```text
let related = (location at investigator)
let nearest = location in related nearest from (location at subject)
```

### 5.2 `select`

只用于**最终要确认**的目标选取、选项枚举或点数分摊（取代旧关键字 `candidates`）。

```text
// 1. 默认：必选恰 1 个
select one_step from location
  at (location distance_to(subject.location) == 1)
  in connected_to(targets)
  distance_to(targets) == shortest_distance(subject.location, targets) - 1

// 2. 可选单选（0 或 1 个，允许跳过且无候选不失败）
select optional picked_location from location distance_to(performing.location) == 1

// 3. 精确 N 个（常量或动态表达式）
select 4 discard_cards from card in triggerer.hand
select (count(card in controller.hand) - 8) discard_to_limit from card in controller.hand

// 4. 任意个 / 区间 / 最多 N（允许空选）
select any mulligan_cards from card in step.investigator.hand
select 1..3 picked_cards from card in controller.hand
select optional 2 discard_cards from card in controller.hand

// 5. 分摊点数（AmountPlan）：必须指定总额或上限（不能用 options / * / any）
select assign up_to 5 cancel_shares from amount_leg in step.legs controlled_by controller
select assign 2 clue_shares from union(controller.location, location distance_to(controller.location) == 1)
select assign step.amount deal_shares from card controlled_by step.target
```

源程序不写 `ask`。运行时不变量：
- **必选且精确 `N`**（默认 `N = 1`）：候选数为 0 失败；恰等于 `N` 自动确认；多于 `N` 才问。
- **`optional: true` 或 `min == 0`**：候选不足时直接绑定空（不触发零候选失败）；有合法候选时**绝不自动确认非空**，由玩家决定是否选取或选多少。
- **`mode: "assign"`**：产出 `AmountPlan`；`exact T` 须分满 `min(T, 总容量)`，`min..max`（含 `up_to N`）由玩家在范围内决定分摊总额与各目标份额。

### 5.3 流程调用

```text
seq.draw(amount: 1, investigator: controller)

seq.draw(amount: 1, investigator: controller, source: encounter_deck)

seq.effect.heal(kind: damage, amount: 1, target: controller)

seq.effect.shuffle(region: controller.deck)

seq.effect.shuffle(region: encounter_deck)

seq.effect.shuffle(
  region: controller.deck,
  from: controller.discard
)

seq.effect.shuffle(
  region: controller.deck,
  from: mulligan_cards
)

seq.effect.move(
  move_kind: move,
  subject_kind: enemy,
  subject: subject,
  destination: one_step
)
```

具名实参 → JSON `env`。未加引号的枚举字面（`move`、`enemy`、`damage`）编译为字符串。座位名 `controller` 按 schema §5.1 短字面。

原语写入与流程调用同形。

**替换块 `seq.replace.instead(...) { ... }`**：「Instead」替代效果不再把替代动作塞进扁平字符串 `replacement:`，而是在 `seq.replace.instead(target_kind: ..., sequence: current) { ... }` 后直接接结构化效果体 `{ ... }`（编译为 `flow.body: EffIr[]`，完整受 `load_eff` 静态校验；原 `replacement` 键已禁用）。牌库顶/底放回配合 `move_card(..., index: top | bottom)`。

**封闭 9 族 `register` 与封闭 `unregister`**：

- `register` 必带 `lifetime`（且 `duration` 仅在 `lifetime: duration` 时必填、其余寿命禁用），并且**恰匹配 9 个封闭判别族之一**（禁自由发明键，禁 `forbid_intent` / `forbid_engaged_intent` / `value_bind` / `on_success_*` / 逗号拼接字符串）：
  1. `stat`：数值/状态修正（`stat`、`op`、`value`、`bearer`、`restrict_trait`、`enemy`、`investigator`、`scenario_special_types`；动态量直写 `Val` 表达式，如 `value: controller.agility` / `value: controller.horror`）。
  2. `plan_kind`：单次计划量修正（`bearer`、`plan_kind`、`op`、`value`、`apply_mode?`）。
  3. `divert`：流程改道（`bearer`、`divert`、`spawn_legal?`、`spawn_prey?`）。
  4. `gate`：规则门禁（`gate`、`bearer?`、`criterion?`）。
  5. `restriction`：行为禁令（`bearer`、`restriction`、`except?`、`exclude_trait?`；原 `forbid_intent` / `forbid_engaged_intent` 全量并入 `restriction` 闭集）。
  6. `proposition`：持续命题（`bearer`、`proposition`、`designated?`）。
  7. `listener_fire`：延时/监听注册（`bearer`、`listener_fire`；与 `fires` 能力引用或尾随内联效果体 `{ ... }` 二选一）。内联延时效果 `register(..., listener_fire: { ... }) { ... }` 编译为 `register.body: EffIr[]`，体内按目标 `listener_fire` 挂钩分帧校验。
  8. `keyword`：临时赋予关键词（`bearer`、`keyword`）。
  9. `rule`：具名规则修饰闭集（`bearer`、`rule` + 按 `rule` 严格校验的专用参数，如 `discard_if_zero_token(token)`、`max_committed_per_test(max)`、`commit_only_own_test`、`blank_text_box`、`auto_succeed`、`double_negative_chaos_modifiers`、`treat_chaos_token(from_token, as_token)`、`override_investigation_skill(skill)`、`substitute_skill(skill, for_skills: [...])`、`play_path(mode: branch|override, path_key?, card_type?, trait?, source_zone?, play_form?, window?, cost_delta?, extra_cost?, extra_cost_token?, extra_cost_amount?, skill_value_delta?)`、`first_action_extra_cost(actions: [...], extra_actions)`）。减费、赋快、跨区打出等统一写成 `constant` 能力注册 `rule: play_path`（必选覆写用 `mode: override`，可选分支用 `mode: branch`）。
- `unregister` 仅允许闭集键 `{ lifetime, bearer, stat, divert, gate, restriction, investigator, scope }`，且不能为空参。

`while_in_campaign` 是剧本范围事实；`while_in_game` 是本场范围事实。`while_setup` 是游戏设置期间：Setup 1 开始到 Setup 14「游戏开始时」结束。寿命本身不自动卸。Setup 14 结束后，`SETUP_LIFT` 先写 `unregister(lifetime: while_setup)`，然后才开局显现。`register` 的集合值写 `KindList`（如 `[combat, agility]` / `[move, fight, evade]`），一次写入多种类，不拆成每种一条，也不再写逗号拼接字符串。

`gate` 是 Register 载荷。闭集与读法见 schema §5.1.2。现行写法：`register` 写 `gate` + `lifetime`。有挂靠实体时再写 `bearer`。猎物平手门另写 `criterion`。设置禁令写 `gate: forbid_revelation` / `gate: forbid_reaction`，寿命 `while_setup`，不写 `bearer`。既有入口在发起或候选收窄时读取已挂上的 gate。流程正文不写 gate 分支。结算区写区名 `limbo`。

`divert` 是 Register 载荷。改道名闭集与附带字段见 schema §5.1.1。写改道必须有 `divert` / `lifetime` / `bearer`。`spawn_at` 与 `spawn_override` 另写 `spawn_legal`。`spawn_engaged_with_prey` 另写 `spawn_prey`。卸下改道写 `unregister(divert: …, bearer: …)`。

卡面 Cannot 仍用已有 `restriction` 载荷。设置期间禁止显现和反应触发走 `gate`，不走 `restriction`。

投影读改道：`proj(bearer, spawn_unengaged)` / `proj(bearer, spawn_override)` 为 bool。印刷生成指示读 `proj(bearer, spawn_divert)`，与改道名 `spawn_at` 或 `spawn_engaged_with_prey` 比较。合法地点读 `proj(bearer, spawn_legal)`。猎物读 `proj(bearer, spawn_prey)`。

`seq.encounter.spawn` 的调用参数 `spawn_at` 编译进 env。框架读这次覆盖写 `step.spawn_at`。

`seq.mulligan` 的调用参数是 `investigator` / `amount`。框架读这次调度写 `step.investigator` / `step.amount`。本序列内抽牌写 `seq.draw(amount: 1, investigator: step.investigator)`。单张抽牌 `draw_card` 在 `step.causing_flow == "seq.mulligan"` 且抽出弱点时，直接将弱点移入 `step.investigator.opening_weakness`，不调用 `seq.enter_hand`（不揭示、不显现、不生成、不入手）。调度选出的牌移入 `step.investigator.mulligan_aside`，与弱点子区分开。抽牌写 `repeat until`。每次先调用 `seq.draw`，再检查：手牌张数达到这次要求则停；未到且这次抽牌后仍双空，则空库击败与创伤已在 `draw_card` 内结算后停。不得在调用抽牌前因双空停。调度可选，允许空选。结束时把 `opening_weakness` 与 `mulligan_aside` 一次洗回。

`seq.draw` 参数为 `investigator`（必填）、`amount`（外部调用必填）、`source`（可选，省略时 `framework:draw` 缺省取 `step.investigator.deck`）。外层 `framework:draw` 按 `step.amount` 逐次调用内部具名步 `seq.draw(step: draw_card, investigator: step.investigator, source: draw_source)`：`draw_card` 先处理空牌库（调查员牌库与弃牌堆双空 → 承受 1 点精神创伤并立即击败；调查员牌库为空而弃牌堆非空 → 先洗回弃牌堆，抽出该牌并同时承受 1 点恐惧；遭遇牌库为空而遭遇弃牌堆非空 → 洗回遭遇弃牌堆）；来源非空时取 `top_card(step.source)`，若处于 `seq.mulligan` 且为弱点则直接移入 `step.investigator.opening_weakness`（不进过渡区、不触发显现），否则调用单张抽出信封 `seq.draw(step: resolve_drawn, card: drawn_card, investigator: step.investigator)`。

**单张抽出与过渡区显现模型**（`seq.draw(step: resolve_drawn)` + `framework:transit_revelation` + 纯粹 `seq.enter_hand`）：

- **`on seq.draw step resolve_drawn when`**：已确定抽出牌张与所属调查员时的前置窗（险境 `Peril` 武装、涌动 `Surge` 武装、`hidden:skip_public_reveal` 均订此拍）。
- **`on seq.draw step resolve_drawn resolve`**：先把牌移入所属调查员席位过渡区 `step.investigator.transit`；移区后由 `framework:transit_revelation`（`on move_card after` 且 `step.destination == transit`，从 `step.destination.host` 读所属调查员）执行公开翻面与 `has_revelation || hidden` 统一显现发起（`seq.initiation(ability_kind: revelation)`，`01565` 挂在 `on seq.initiation when` 精准取消显现本身）。显现结束或被取消后，若牌仍滞留 `step.investigator.transit`，严格按牌型固有默认归宿收束：`enemy` → `seq.encounter.spawn`；`treachery` → 按 `exists(subject.owner)` 弃入 `subject.owner.discard` 或 `encounter_discard`（无论无显现、还是普通/弱点/隐秘诡计显现被取消，均在此弃置，绝不误入手）；其余玩家牌（`asset` / `event` / `skill`）→ 调用 `seq.enter_hand`。
- **`on seq.draw step resolve_drawn after`**：单张牌离开过渡区并彻底结算完毕后卸下 `while_drawn_card_resolving`（险境）并触发 `surge:redraw`（无显现敌人或显现被取消的诡计均照常触发涌动）。
- **`seq.enter_hand`**（参数 `card` / `investigator`）：回归纯粹「加入手牌」语义。非抽牌途径（`step.causing_flow != "seq.draw"`）加入的弱点按规则 *as if it were just drawn* 转发 `seq.draw(step: resolve_drawn)`；其余（抽牌转来的玩家牌、01540 放大镜↑、01573 拾荒、搜寻普通玩家牌等）直接 `move_card(card: subject, to: step.investigator.hand)`。

所有卡面 `revelation` 能力（含 `hidden:secret_enter_hand`）统一挂 `on seq.perform resolve`（可省略 `on` 由编译器自动补齐），由 `seq.initiation` → `seq.perform` 统一驱动。

结算期间进入 `limbo` 且在 `(seq.perform, after)` 仍停在 `limbo` 的牌，由 `LIMBO_FOLLOW` 按牌型统一收尾：敌人 → `seq.encounter.spawn`；诡计或已结算事件（`treachery` / `event`，含打出的事件与已结算显现的 Dilemma 事件）→ 按 `exists(subject.owner)` 弃入 `subject.owner.discard` 或 `encounter_discard`；其余（如显现未自行移走的支援/技能）→ 直接移入 `step.investigator.hand`（隐秘牌显现体已自行移入手牌，已彻底移除 `skip_default_g4` 改道）。

`repeat until C { S }` 每次先执行 body，再检查 `C`。`C` 为真则停。循环体至少一条语句。

`seq.effect.revelation` 的调用参数是 `investigator`，且必须是一名具体调查员。框架读这次直接结算写 `step.investigator`。本序列不订 `seq.enter_hand`。对该调查员手里带印刷显现的牌，各调用一次 `seq.initiation`，并带上这次的 `step.investigator`。游戏开始后由 `SETUP_LIFT` 在卸下之后按玩家顺序逐位调用它。正文不写 gate 分支。

`collected_reactions` 是本响应窗为当前时点收集到的反应。元素是该反应所在的牌。收集：种类是 `reaction`，挂钩对上该时点，且该能力 `when` 成立。收集不触发。只许写在 `framework:reaction_trigger`。

现行已译反应订各自时点。该钩只把这条反应放进该时点响应窗的 `collected_reactions`。反应牌自己不触发。`framework:reaction_trigger` 是响应窗自己的 resolve 体，不是与反应牌并行的监听。

响应窗 resolve 不是卡面能力，帧上没有 `source`。循环名 `reaction_card` 是 `collected_reactions` 里当前这项所在的牌。不写 `source`。

响应窗对 `collected_reactions` 逐条调用 `seq.initiation(card: reaction_card, ability_kind: reaction)`。正文不写 gate 分支。

`pay_costs` 结算这次已发起能力的 `costs`。借机攻击在付费之后、效果之前，写在 `framework:perform`。`resolve_effects` 结算这次被发起能力的 `effects`。基本行动不订 `seq.perform`。发起由 `framework:initiation` 读 `gate_mounted` 与 `step.limit_remaining`，通过后 `consume_limit`，再 `seq.perform` 并带上这次的 `investigator`。显现同一次只扣一次。gate 拦住时不计。`limit` 按 schema §6.1。`seq.perform` 帧字段含这次结算的 `step.investigator`。

游戏设置期间由 `framework:setup_forbid` 挂上 `gate: forbid_revelation` 与 `gate: forbid_reaction`，寿命 `while_setup`。`SETUP_LIFT` 订 `(seq.setup.game_begins, after)`。正文先 `unregister(lifetime: while_setup)`，然后才按玩家顺序调用 `seq.effect.revelation`。开局显现的先后写在这条 Then 里。

`repeat name in S` 按集合逐项绑定。`repeat name in S order player_order` 按玩家顺序。`player_order` 是已定义的顺序字面。`each(investigator)` 是场上全体调查员。循环名在体内可读，编译为 `memory`。循环体至少一条语句。

```text
register(
  lifetime: while_in_campaign,
  stat: lead,
  bearer: lead_investigator
)

register(
  lifetime: while_in_game,
  stat: token_types,
  value: [damage, horror, clue, doom, resource, action]
)

register(
  divert: spawn_at,
  lifetime: while_in_play,
  bearer: source,
  spawn_legal: spawn_legal
)

seq.mulligan(
  investigator: controller,
  amount: 5
)

repeat until count(card in step.investigator.hand) == step.amount
    || (!exists(card in step.investigator.deck) && !exists(card in step.investigator.discard)) {
  seq.draw(
    amount: 1,
    investigator: step.investigator
  )
}

seq.effect.revelation(
  investigator: current_investigator
)

repeat current_investigator in each(investigator) order player_order {
  seq.effect.revelation(investigator: current_investigator)
}
```

纸面 Then：

```text
transfer_marker:doom(amount: 1, target: current_agenda)
then seq.advance()
```

---

## 6. 编译

源程序先按本语言解析，再降到 JSON。编译器：[`tools/fp_ir_compile.py`](../tools/fp_ir_compile.py)。`--write` 写出装载 JSON 并同步译文围栏；`--check` 核对已写出的 JSON 与当前源程序一致。失败条件：未知记号、未绑定名、JSON 条件键出现在源程序、非检定 `inserts`、源程序里的 `ask`、缺 `on` / `effects`。缺 `when` / `limit` / `costs` 不失败。仅带 `action <type>` 的基本行动省略 `on`。

头：

| 源程序 | JSON |
|---|---|
| `card "01516" { ability action:0 : action { ... } }` | 注入 `"card_code": "01516"`，`"ability_id": "01516:action:0"` |
| `ability hunter:move : keyword` | `ability_id` + `ability_kind` |
| `ability prey_only:mount : instruction` | `ability_id` + `ability_kind`（来源为指令） |
| `on seq.enemy at` | hook 三元组 |
| `when C` | `condition` |
| 省略 `when` 或 `when always` | `{ "always": null }` |
| 省略 `limit` 或 `limit unlimited` | `"unlimited"` |
| `limit once per round` | `{ "once_per": "round" }` |
| 省略 `costs` 或 `costs { }` | `[]` |
| `effects { S… }` | `[ S… ]` |

语句：

| 源程序 | JSON |
|---|---|
| `let n = E` | `{ "query": { "bind_key": "n", "val": E } }` |
| `select n from S` | `{ "select": { "bind_key": "n", "from": S } }`（默认 `mode="pick"`、`exact 1`、`optional=false` 省略；`from` 接受任意 `SetExpr`） |
| `select optional n from S` | `{ "select": { "bind_key": "n", "optional": true, "from": S } }` |
| `select N n from S` | `{ "select": { "bind_key": "n", "quantity": { "exact": N }, "from": S } }` |
| `select any n from S` | `{ "select": { "bind_key": "n", "quantity": { "min": { "lit": 0 } }, "optional": true, "from": S } }` |
| `select assign up_to 5 n from S` | `{ "select": { "bind_key": "n", "mode": "assign", "quantity": { "min": { "lit": 0 }, "max": { "lit": 5 } }, "optional": true, "from": S } }` |
| `select assign 2 n from S` | `{ "select": { "bind_key": "n", "mode": "assign", "quantity": { "exact": { "lit": 2 } }, "from": S } }` |
| `A \| B` / `union(A, B)` | `{ "set_union": [A, B] }` |
| `A & B` | `{ "set_intersect": [A, B] }` |
| `A \ B` / `A except B` | `{ "set_diff": { "from": A, "exclude": B } }` |
| `S where [x =>] P` | `{ "filter_where": { "over": S, "bind": "it"\|"x", "pred": P } }` |
| `S max_by [x =>] E` / `min_by` | `{ "extrema": { "over": S, "bind": "it"\|"x", "order": "max"\|"min", "by": E } }` |
| `seq.foo(a: 1)` | `{ "flow": { "flow_id": "seq.foo", "env": { "a": 1 } } }` |
| `seq.replace.instead(target_kind: ..., sequence: current) { S… }` | `{ "flow": { "flow_id": "seq.replace.instead", "env": { ... }, "body": [ S… ] } }` |
| `register(..., listener_fire: { ... }) { S… }` | `{ "register": { ..., "listener_fire": { ... }, "body": [ S… ] } }` |
| `if C { T } else { E }` | `{ "if": … }`；块内多语句 → `seq` |
| `A then B` | `{ "then": { "before": A, "then": B } }` |
| `A and B` | `{ "and": { "left": A, "right": B } }` |
| `repeat n in S` | `{ "repeat": { "over": S, "bind_key": "n", "body": […] } }` |
| `repeat n in S order player_order` | 同上，并写 `"order": "player_order"` |
| `repeat until C { S }` | `{ "repeat": { "until": C, "body": […] } }` |
| `repeat n { S }` | `{ "repeat": { "times": n, "body": […] } }` |
| `pay_costs` | `{ "pay_costs": null }` |
| `resolve_effects` | `{ "resolve_effects": null }` |
| `consume_limit()` | `{ "consume_limit": null }` |
| `gate_mounted` | `{ "gate_mounted": null }` |
| `on response_window` | `{ "window": "response", "slot": "resolve" }` |
| `collected_reactions` | `{ "collected_reactions": null }` |

编译后再走 schema 装载校验。源程序合法但 JSON 拒载 = 未完成。

---

## 7. 完整实例：`hunter:move`

### 7.1 原文

> At the start of the enemy phase, each ready, unengaged enemy with the hunter keyword moves to a connecting location, along the shortest path toward the nearest investigator. Enemies at a location with one or more investigators do not move.  
> If there are multiple equidistant investigators who qualify as “the nearest investigator,” the hunter enemy moves toward the one who best meets its designated prey. If none do, or if the enemy has no prey keyword, the lead investigator decides.

### 7.2 源程序

```text
ability hunter:move : keyword {
  on seq.enemy step hunter_move at

  when subject.exhausted == false
    && subject.engaged == false
    && !exists(investigator at subject.location)

  effects {
    let related = each(investigator).location
    let nearest = location in related nearest from subject.location

    if count(location in nearest) > 1 {
      let tie_inv  = investigator at nearest
      let prey_inv = investigator in tie_inv prey_redirect(subject)
      let targets  = prey_inv.location
    } else {
      let targets = nearest
    }

    select one_step from location
      at (location distance_to(subject.location) == 1)
      in connected_to(targets)
      distance_to(targets) == shortest_distance(subject.location, targets) - 1

    seq.effect.move(
      move_kind: move,
      subject_kind: enemy,
      subject: subject,
      destination: one_step
    )
  }
}
```

读法：

1. `on seq.enemy step hunter_move at` → hook `(seq.enemy, hunter_move, simultaneous, at)`。
2. 同地停步在 `when`：`!exists(investigator at subject.location)` 编译为当前地点调查员数等于 0。
3. `related` / `nearest` / `targets` 是 `let` 查询；`.location` 直接展开为 `location at …`。
4. 只有 `one_step` 是 `select`。
5. 移动读确认后的 `one_step`。
6. 无 `ask`。无 `hunter_one_step`。

`nearest_by_path among related from subject.location` 与第 2 条 `let` 等价。

### 7.3 编译 JSON

绑定名用源程序里的 `related` / `nearest` / `targets` / `one_step`（正式关键词库 `fp-keyword-ir.md` 带 `prey_only_mounted` 分支并用 `hunter_*` 绑定名）。`subject.exhausted` / `subject.engaged` 统一按实体投影编译为 `proj`。

```json
{
  "ability_id": "hunter:move",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "hunter_move",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "exhausted"
            }
          },
          {
            "lit": false
          }
        ]
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "engaged"
            }
          },
          {
            "lit": false
          }
        ]
      },
      {
        "eq": [
          {
            "count": {
              "set": {
                "each_in": {
                  "entity": "investigator",
                  "at": {
                    "each_in": {
                      "entity": "location",
                      "at": {
                        "step": "subject"
                      }
                    }
                  }
                }
              }
            }
          },
          {
            "lit": 0
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "related",
        "val": {
          "each_in": {
            "entity": "location",
            "at": {
              "each_in": {
                "entity": "investigator"
              }
            }
          }
        }
      }
    },
    {
      "query": {
        "bind_key": "nearest",
        "val": {
          "each_in": {
            "entity": "location",
            "in": {
              "each_in": {
                "nearest_by_path_from": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "step": "subject"
                    }
                  }
                },
                "in": {
                  "memory": {
                    "key": "related"
                  }
                }
              }
            }
          }
        }
      }
    },
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "location",
                    "in": {
                      "memory": {
                        "key": "nearest"
                      }
                    }
                  }
                }
              }
            },
            "op": "gt",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "query": {
                "bind_key": "tie_inv",
                "val": {
                  "each_in": {
                    "entity": "investigator",
                    "at": {
                      "memory": {
                        "key": "nearest"
                      }
                    }
                  }
                }
              }
            },
            {
              "query": {
                "bind_key": "prey_inv",
                "val": {
                  "each_in": {
                    "entity": "investigator",
                    "in": {
                      "each_in": {
                        "prey_redirect": {
                          "of": {
                            "step": "subject"
                          },
                          "among": "nearest_by_path"
                        },
                        "in": {
                          "memory": {
                            "key": "tie_inv"
                          }
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "query": {
                "bind_key": "targets",
                "val": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "memory": {
                        "key": "prey_inv"
                      }
                    }
                  }
                }
              }
            }
          ]
        },
        "else": {
          "query": {
            "bind_key": "targets",
            "val": {
              "memory": {
                "key": "nearest"
              }
            }
          }
        }
      }
    },
    {
      "select": {
        "bind_key": "one_step",
        "from": {
          "each_in": {
            "entity": "location",
            "at": {
              "each_in": {
                "entity": "location",
                "shortest_distance_eq": {
                  "to": {
                    "each_in": {
                      "entity": "location",
                      "at": {
                        "step": "subject"
                      }
                    }
                  },
                  "equals": {
                    "lit": 1
                  }
                }
              }
            },
            "in": {
              "connected_to": {
                "memory": {
                  "key": "targets"
                }
              }
            },
            "shortest_distance_eq": {
              "to": {
                "memory": {
                  "key": "targets"
                }
              },
              "equals": {
                "sub": [
                  {
                    "shortest_distance": {
                      "from": {
                        "each_in": {
                          "entity": "location",
                          "at": {
                            "step": "subject"
                          }
                        }
                      },
                      "to": {
                        "memory": {
                          "key": "targets"
                        }
                      }
                    }
                  },
                  {
                    "lit": 1
                  }
                ]
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.move",
        "env": {
          "move_kind": "move",
          "subject_kind": "enemy",
          "subject": {
            "step": "subject"
          },
          "destination": {
            "memory": {
              "key": "one_step"
            }
          }
        }
      }
    }
  ]
}
```

### 7.4 短例：12004

```text
ability reaction:0 : reaction {
  on seq.skill_test step determine_success after
  when success && test_kind == investigation
  limit once per round
  effects {
    seq.draw(amount: 1, investigator: controller)
  }
}
```

---

## 8. 反例

| 源程序 | 拒绝 |
|---|---|
| `when eq(subject.exhausted, false)` | 条件不用字符串 op |
| `when all(success, test_kind == investigation)` | 写 `&&` |
| `count(investigator at (location at subject)) + 1` | 合法，编译为 `add` |
| `on seq.enemy` | 缺时点用语或 `resolve` |
| `let x = hunter_one_step(subject)` | 禁捆绑算子 |
| `select related from location in related` | 中间集用 `let` |
| `candidates x from enemy` | 已改名 `select` |
| `ask one_step` | 问询不进源程序 |
| `effects { }` | 效果不能空 |

---

## 9. 与 JSON 的分工

| | 本语言 | JSON |
|---|---|---|
| 谁写 | 人 | 编译器 / 装载器 |
| 条件 | `&&` `==` `>` | `all` `eq` `cmp` |
| 查询 | `let` + 集合表达式 | `query` + `matching` |
| 最终目标 / 分摊 | `select` | `select` |
| 问询 | 不写 | 旧样例可仍含 `Ask` |
| 既有 JSON 活文档 | 不替换 | 保持原样 |
| 文本 IR 版 | [fp-ir-edition.md](fp-ir-edition.md) | 同名 `*-ir.json` |

---

## 10. 变更

| 日期 | 说明 |
|---|---|
| 2026-12-24 | 初版文本 IR 语法 |
| 2026-12-24 | 条件改运算符 |
| 2026-12-24 | 收成规则内核专用语言：能力声明、`on`/`when`、集合表达式、流程调用、块式 `if`；猎手例改按此书写。JSON 仍是装载形 |
| 2026-12-24 | `limit` / `costs` 可缺省：省略分别编译为 `unlimited` 与 `[]` |
| 2026-12-25 | 具名步手续体可写 `on Flow step Named resolve`。框架 / 关键词 / Revised Core 出文本 IR 版，见 [fp-ir-edition.md](fp-ir-edition.md) |
| 2026-12-25 | `when` 可缺省：省略编译为 `always`。JSON 装载形仍保留 `condition` |
| 2026-12-25 | 流程调用例补 `seq.effect.shuffle`。未新增语句种类 |
| 2026-12-25 | 语句补原语写入。`lifetime` 闭集写入文本语法，含 `while_in_campaign` · `while_in_game`。`register` 集合值写 `KindList` |
| 2026-12-25 | `seq.effect.shuffle` 只收一条 `deck` 查询。并集写 `any(...)`。禁 `region` + `investigator` |
| 2026-12-25 | 并集书写形改为 `union(...)`。条件或仍写 `||`，编译仍为 JSON `any` |
| 2026-12-25 | `seq.effect.shuffle` 可选 `from`。`from` 可以是区域查询，也可以是选出若干张牌的查询 |
| 2026-12-25 | `AbilityKind` 增 `instruction`（指令）。猎物与指定目标 only 用来源指令，不用 `keyword`。指令可挂能力，不开自己的时点 |
| 2026-12-25 | `zone_of` 读具体区名。类别判定写 `zone_class`。`zone` 头去掉 `out_of_play`。`move_card` 的场所是区 |
| 2026-12-25 | 集合尾增 `card_code` / `no_investigators` / `farthest from` / `printed_prey`。生成覆盖读帧字段 `spawn_at` |
| 2026-12-25 | `register` 增载荷 `divert`。改道名与投影读法按 schema §5.1.1 / §4.0.1。卸下改道写 `unregister(divert, bearer)` |
| 2026-12-25 | 流程调用增 `seq.mulligan`。参数 `investigator` / `amount`。帧字段增 `investigator` / `amount` |
| 2026-12-25 | 调度可选子集允许空选。非空选先把选出的牌移到旁置，再补抽。洗回只写旁置查询 |
| 2026-12-25 | `seq.mulligan` 期间入手不结算显现。入手手续与显现能力读 `step.causing_flow == "seq.mulligan"` |
| 2026-12-25 | 流程调用增 `seq.effect.revelation`。参数 `investigator` / `order`。集合尾增 `has_revelation` |
| 2026-12-25 | `seq.effect.revelation` 只收一名具体调查员。增 `repeat name in S` 与 `order player_order`。直接结算不走 `seq.perform` |
| 2026-12-25 | 语句增 `interpret_revelation(card: C)`。直接结算当前牌显现正文写本步。循环体一律至少一条语句 |
| 2026-12-25 | 区名增 `opening_weakness` / `mulligan_aside`。过渡区禁止显现。增 `repeat until`。`seq.mulligan` 按过渡区张数停抽 |
| 2026-12-25 | 显现禁止写成区的规则。`ENTER_HAND` 不读 `causing_flow`。两区一次洗回。`repeat until` 先抽再检查 |
| 2026-12-25 | `ENTER_HAND` 恢复普通入手显现。不因牌在 `transit` 跳过显现。调度期间不调用入手。`opening_weakness` 里的牌不结算显现 |
| 2026-12-25 | `seq.enter_hand` 调用参数只有 `card` / `investigator`。`DRAW_FOLLOW` 诡计弃置按 `owned_by` 分到 `discard` 或 `encounter_discard` |
| 2026-12-25 | 删 `DRAW_FOLLOW`。普通抽牌由 `seq.draw` 调用入手。结算区后续订 `(seq.perform, after)` 与 `(seq.enter_hand, after)`。弃牌 `destination` 写 `investigator_discard` 或 `encounter_discard`。语句增 `consume_limit()`。读头增 `gate_mounted` |
| 2026-12-25 | 寿命增 `while_setup`。限制名 `forbid_revelation` / `forbid_reaction`。结算区 `limbo`。删 `interpret_revelation`。游戏开始后直接结算显现走 `seq.perform` 并计入 `limit` |
| 2026-12-25 | 增读头 `restriction_mounted`。帧字段增 `initiation_kind` / `limit_remaining`。`while_setup` 由卸下步骤卸，不自动卸。显现触发入口与反应触发入口挂上限制时不触发。`seq.perform` 按剩余次数结算并扣减 |
| 2026-12-25 | 语句增 `pay_costs` / `resolve_effects`。原语增 `consume_limit`。挂钩增 `on response_window`。`SETUP_LIFT` 用 Then 连接卸下与开局显现 |
| 2026-12-25 | 集合增 `collected_reactions`。响应窗 resolve 逐条触发收集到的反应。每条触发前读 `forbid_reaction`。反应牌时点钩只进入收集。响应窗帧不写 `source`。循环名 `reaction_card` 是当前这条反应所在的牌 |
| 2026-12-25 | `limit` 在发起时计入。`seq.perform` 只结算已发起能力的 costs 与 effects。设置禁令改挂 `gate`。删读头 `restriction_mounted`、原语 `consume_limit`、帧字段 `limit_remaining`。反应逐条发起时读 `forbid_reaction` |
| 2026-12-25 | 显现同一次只扣一次 `limit`。基本行动不写 `on`。借机写在 `framework:perform` 的付费之后、效果之前。没有结算的牌不进 `limbo`。删 `ENTER_HAND_FOLLOW` |
| 2026-12-25 | 调查员牌库 / 弃牌堆用已有集合写法 `card in … owned_by …` 指出是哪一位。入手手续读 `skip_public_reveal` |
| 2026-12-25 | 牌库与弃牌堆是区域。抽牌 `source` 与洗牌 `region` 写区名，是哪一位写同一次调用的 `investigator`。`card in … owned_by …` 只用于计数或取牌。洗牌恢复 `region` + `investigator` |
| 2026-12-25 | 结算区后续生成与弃置跟这次结算的 `step.investigator`。玩家弃牌堆写 `investigator_discard`，是哪一位由这位调查员指出 |
| 2026-12-25 | `seq.draw` 只抽到过渡区。删掉 `causing_flow == seq.mulligan` 分支。普通抽牌由调用方入手。调查员牌库 / 弃牌堆在同一处写 `owned_by` |
| 2026-12-25 | 区域实体用已有集合查询指出。席位区域写 `card in … owned_by …`。不另增区域语法 |
| 2026-12-25 | `seq.draw` 是完整抽牌。加入手牌是其一部分。调用方不再在抽完后另写入手。调度按手牌张数停抽 |
| 2026-12-25 | 写出编译器 `tools/fp_ir_compile.py`。文本 IR 编译为可装载 JSON。团体限制写 `limit group once per game` |
| 2026-12-25 | 席位区域写区名，是哪一位写同一次调用的 `investigator`。取该区牌写 `card in … controlled_by …`。`owned_by` 只用于所有权 |
| 2026-12-25 | 席位区域参数写已有集合查询。查询里同时写区域类型和是哪一位：`card in investigator_deck controlled_by …`。不另增区域语法。`owned_by` 仍只用于所有权 |
| 2026-12-25 | 席位区域参数改查区域对象。通用查询实体增 `region`。写 `region in investigator_deck controlled_by …`。取牌仍写 `card in …`。`controlled_by` 仍是已有过滤 |
| 2026-12-25 | 席位区域按宿主指出。写 `region in investigator_deck host …`。取该区牌写 `card in region in … host …`。牌库、手牌、弃牌堆不再用控制过滤指出 |
| 2026-12-25 | 反查改走集合查询。所在地点写 `location at …`。控制者写 `investigator controls …`。所在区写 `… in 区名`。威胁区写 `region in threat_area host …`。一跳地点写 `location distance_to(…) == 1` |
| 2026-12-25 | 编译器与语法加固：① 裸实体词仅在带过滤尾或集合槽位作集合，比较与标量参数位作字面量；② 绑定名在 env 编译为 `memory`（不再误套 `each_in`），禁遮蔽座位/区名/集合名，支持 `if/else` 双分支同名汇合；③ `then`/`and` 多步侧支持 `{ … }` 序列组块并拦截截断写法；④ 支持整数加法 `+`（`add`）、`owns` 反查、多阶段信封并列挂钩 `on [seq.mythos, …]` 与独立轮次信封 `seq.round`；⑤ 启用原语与核心序列参数签名强校验、禁 `null` 参数 |
| 2026-12-26 | 抽取管线优化与实体查询易用化：① `seq.draw` 缺省来源自动落到 `step.investigator.deck`，拆清具名步 `draw_card`（空库洗回抽牌同时受恐 / 双空精神创伤并击败、`top_card` 取顶牌入 `transit`、调度弱点直入 `opening_weakness`、调 `seq.enter_hand`）；② 坚持显现统一绑定 `seq.enter_hand`（遭遇显现、玩家弱点与 Dilemma 显现同轨；`enter_hand` 自动置入 `transit` 并按需公开揭示；01565 护身符 / 险境 / 涌动 / 隐秘统一订 `seq.enter_hand when` 与 `after`；全体 `revelation` 能力统一订 `on seq.perform resolve`；`LIMBO_FOLLOW` 补齐 `event` 弃入拥有者弃牌堆并直接落手杜绝重入）；③ 实体查询支持链式点号导航（`.location` / `.owner` / `.controller` / `.hand` / `.deck` / `.discard` / `.threat_area` / `.<char>` / `.<proj>`，帧字段严格走 `step.`）、一等卡牌类型名词（`asset` / `treachery` / `agenda` 等）、内联卡号选择器（`location "01112"`）、特性极性过滤（`without_traits` / `any_traits`）、`exists(S)` / `!exists(S)` 与 `top_card(R)` |
