# 行动标示词 · 规范逻辑（能力 / 行动 / 类型 / perform）

供 Crystal。RR 单句仍歧义；本页是**可编译规范层**。  
对照：01078、Butterfly、One-Two、Flurry、Sprint、纯标示词沉默。  
术语：Fight=战斗，Attack=攻击，Combat=武力；禁「战斗尝试」。

RR：*Activating such an ability performs the designated action as described in the rules, but modified in the manner described by the ability.*

**Crystal 已同意：** 沉默（正文不提任何基础效果）＝**用能力替换基础效果**的译法。

**Crystal 异议（双重标签）：** 带标示词的能力本身就是 perform；若 effects 里每一段攻击再叫 perform → 一段效果两套名，不可接受。

---

## 0. 用词（去双重标签）

| 词 | 是什么 | 不是什么 |
|----|--------|----------|
| **ability** | 卡上一条可发起块 | ≠ 基础行动本身 |
| **action** | RR 行动种类 | ≠ 某一句正文 |
| **action_type** | ability **属性**（标示词赋） | ≠ effects |
| **perform** | **整条**带 `action_type` 的 ability 的结算（一次发起 → **一次** perform） | ≠ effects 里每一段攻击；**必然不花行动**（通道费在发起）；仅 ability 冒号附加费算 perform 自带费 |
| **攻击结算**（IR：`skill_test` 叶 · `test_kind: attack` + ST.7 `seq.effect.deal`；*+N damage* 先 `register` Fold） | perform 的 **effects 子步** | **禁止再叫 perform**；**禁止**能力 effects 挂 `seq.action.fight` 糖 |

### 结构

```
take / Free 发起
└─ 一条带标示词 ability  →  一次 perform（整能力）
   ├─ action_type
   ├─（可选）perform 自带额外费：ammo / exhaust…
   └─ effects[]          ← perform 的正文序列（勿再标 perform）
         ├─ 攻击结算 #1（`skill_test` + ST.7 deal；可选 register Fold）
         ├─ may 攻击结算 #2
         ├─ REPLACE / NEST / LOOP / MOD…
         └─ 有名产物 → 攻击（Attack）
```

- 带标示词 ability = 用能力**替换**一次该种类行动的槽；**整槽结算 = 一次 perform**。  
- 槽内可以有多段攻击结算；**不是**多次 perform。

---

## 1. 弊端（仍成立，催生规范）

| # | 冲突 |
|---|------|
| B1 | RR「performs the designated action」易读成必跑完整默认 ↔ **01078** 有 Evade. 但不跑躲避尝试 |
| B2 | *modified* 揉改参数/替换/追加 ↔ 印刷常无 instead/After |
| B3 | 「标示词=已提到默认⇒必结算默认」 ↔ 01078 正文不提也不跑默认尝试 |
| B4 | 「整条正文只是改同一默认程序」 ↔ Flurry 是 NEST 资产 fight action |
| B5 | Butterfly *After* vs One-Two L0 无 After |
| B6 | 硬规则 Action=属性 ↔ 口头「标示词加载 seq.action.*」 |
| B7 | 01078 自动躲避 ↔ Hope 仍开 attempt |

---

## 2. 公理（对齐「沉默=能力替换基础效果」）

| ID | 公理 |
|----|------|
| A1 | **标示词 ⇒ 只写 `action_type`。** 单独不入 effects。 |
| A2 | **结算只看该 ability 的 perform 体**（冒号后 Pay + `effects`）。 |
| A2b | **perform** = **整条**带 `action_type` 的能力结算；一次发起一次 perform；**必然不花行动**（通道费在发起）。Ammo/exhaust 等 = perform **自带**额外费。 |
| A2c | effects 内战斗/调查程序段叫 **攻击结算 / 调查结算**（`skill_test` 叶 + ST.7；**非** `seq.action.*` 外壳），**禁止**再叫 perform——避免与能力级 perform 双重标签。 |
| A3 | **带标示词的 ability = 用能力替换「进行一次该种类基础行动」的槽。** 不先跑基础行动再跑能力。 |
| A4 | **沉默（正文不提任何基础效果）⇒ 替换内容 = 该种类行动的默认结算全文。** 记入 **本 ability 的 effects**（能力替换基础效果）。**禁止**说成「标示词额外注入」；**禁止**在能力外再跑一份基础行动。 |
| A5 | **正文 REPLACE**（*Automatically evade…* 等）⇒ 同一替换槽，**替换内容 = 正文**；不跑默认尝试。 |
| A6 | **正文 MOD**（*for this attack* 等）⇒ 替换槽内先有默认形宿主（由沉默或缺省带入），再改该实例。 |
| A7 | **SEQ / LOOP / NEST / AMBIG_AGAIN** 同前：After=前段闭包后再段；Sprint=循环默认形；Flurry=NEST；无 After 的 again=标 AMBIG，缺省当 SEQ。 |
| A8 | RR 歧义保留；编译以本页为准。 |

### A4 与旧「A7 注入模板」对齐说明

| 旧说法 | 新说法（Crystal） |
|--------|-------------------|
| 沉默 → 往 effects「注入默认模板」 | 沉默 → **能力整槽替换基础行动**，effects **内容**取默认结算 |
| 像标示词的副作用 | 是 **ability 替换基础效果** 的译法 |
| 01078 例外不注入 | 01078 同是能力替换槽，**内容**改由正文 REPLACE |

结果同构（纯 `Fight.` 仍结算一次攻击程序）；**本体论**：结算属于 ability.effects，不是 designator 旁路。

---

## 3. 决策树（编译）

```
输入：能力块（标示词 D? + 正文 T）

1. 若有 D → action_type := D。

2. 分类 T → REPLACE | NEST | LOOP | SEQ | MOD | AMBIG_AGAIN | 沉默。

3. 定「替换槽」内容 → 写入 effects：
   - 沉默            → effects := [默认结算×1]          // 能力替换基础效果
   - REPLACE         → effects := 正文替代结算          // 同槽，换内容（01078）
   - MOD（无宿主）   → effects := [默认结算×1 + MOD]
   - SEQ / After     → 前段闭包 + 后段（可再默认形或 NEST）
   - LOOP            → 每目标一回默认结算
   - NEST            → 嵌套 take … action（Flurry）；无徒手默认额外份
   - AMBIG_AGAIN     → 缺省当 SEQ；个人版钉 After；禁 ST.7 嵌套

4. 校验：有 action_type 则 effects 非空；REPLACE 与默认尝试不得双挂；Fight 有名产物=攻击。
```

---

## 3b. 翻译钉：`action_type` 与 flow 怎么定（Crystal 一致：静默=默认吃掉基础；描述可不改）

### 行动类型（`action_type`）

| 来源 | 规则 |
|------|------|
| 粗体标示词 Fight./Evade./Investigate./… | **直接** → `action_type` |
| 无标示词 | 不因「像 Fight」臆造；仅能力来源通道（Activate/Play/…）若规范需要另记 `ability_kind`，**不**冒充 Fight/Evade |
| 多标示词（罕见 Fight/Investigate） | 按印刷；或选一/可选——以卡面为准 |

**与 flow 无关：** `action_type` **不**自动等于挂上 `seq.action.*`。

### flow / effects 怎么定

| 正文形态 | flow 落法 | 例 |
|----------|-----------|-----|
| **静默**（标示词后无基础效果描述） | 默认吃掉基础行动效果 → effects 接该类型**默认结算**一遍（描述可不改） | 纯 `Fight.` |
| **REPLACE**（Automatically evade… 等） | effects = 替代结算 flow；**不**挂默认尝试 | **01078** → `seq.effect.evade` automatic |
| **MOD**（+N / instead of / for this attack） | 先有默认形宿主 flow，再挂修饰 | Backstab、Butterfly 第 1 拳 |
| **SEQ / again**（同能力多段） | **同一 perform**；多段 **攻击/调查结算**（各段 `skill_test`+ST.7，不叫子 perform；**禁** `seq.action.fight`） | **One-Two**、Butterfly |
| **LOOP** | 同一 perform；每目标一回默认形调查/… 子步 | **Sprint** → 多段调查结算 |
| **NEST**（*take … action*） | 外层 perform 的 effects 发 **take 嵌套发起**；子能力自有 `action_type`+perform；卡文免 `[action]` 另记 | **Flurry** |

### 四例速查

| 卡 | `action_type` | flow |
|----|---------------|------|
| **01078** | Evade（标示词） | REPLACE：`seq.effect.evade` automatic；无 `seq.action.evade` 尝试 |
| **One-Two** | Fight | 一次 perform；effects：攻击结算 ×1–2（各 `skill_test`+deal；SEQ）；第二段仍 Fight **类型**子步 |
| **Flurry** | Fight（外层事件） | 外层 perform；effects：NEST take 资产 Fight 能力（子 perform）；+卡文免其 `[action]` |
| **Sprint** | Investigate | 一次 perform；effects：LOOP 各地点调查结算子步 |

---

## 4. 覆盖表

| 情形 | action_type | 槽语义 | effects 内容 |
|------|-------------|--------|--------------|
| 纯 `Fight.` | Fight | 能力替换基础战斗 | 默认战斗结算×1（→一次攻击） |
| Backstab 等 | Fight | 同上 + MOD | 展开 Register Fold（attack_damage add +2 · this_skill_test）→ **`skill_test`** → deal base 1；禁 factory template / deal.`damage_bonus` / `flow.on_success` / `seq.action.fight` |
| **01078** | Evade | 能力替换基础躲避 | **自动躲避**全体（无尝试） |
| Butterfly | Fight | 替换槽 + SEQ | 攻击×1；After → 攻击×2 |
| One-Two L0 | Fight | 替换槽 + AMBIG→SEQ | 攻击×1；成功后 may 攻击×2 |
| Flurry | Fight | 替换槽 = NEST | 资产 fight action ≤3 |
| Sprint | Investigate | 替换槽 = LOOP | 各地点一回调查 |
| Hope | Evade | 替换槽 + MOD | 躲避尝试模板 + 可自动成功 |

---

## 5. 一次 activate vs 一次 RR action

| | 基础行动（无卡） | 带标示词的能力 |
|--|------------------|----------------|
| 发起 | 选「做 Fight/Evade/…」 | Play / Activate / … **这条 ability** |
| 种类 | 即该行动 | `action_type`（标示词） |
| 结算 | RR 默认程序 | **ability.effects**（沉默=默认内容；正文可改/换/加） |
| 行动费 | 通常 1 action | 通道费（印刷 [action]、额外 action、Play 费…）≠ effects |
| 次数 | 一次基础行动 | **一次 perform** = 跑完本 ability；内部可多段**攻击/调查结算** |

**一句话：** 带标示词 ability = **一次 perform**；`action_type` 记种类；多拳 = 同 perform 的 effects 里多段攻击结算，不是多次 perform。

---

## 5b. One-Two · 推荐 + 去双重标签

### 推荐
**一次 perform（整张事件能力）**；第二次攻击 = 同 perform 的 **effects 内联 SEQ 攻击结算** — 禁延时挂载，禁再开一次 perform。

```
Play One-Two → 一次 perform（action_type=Fight）
└─ effects
   ├─ 攻击结算 #1 + MOD
   └─ may 攻击结算 #2 + MOD   ← 仍在同一次 perform 内
→ perform / 能力结完
```

### fight again vs 纯 attack again
**Crystal：** 改成纯 *attack* 会丢 Fight **行动类型**语义（如 Haste 认 Fight）。  
改写：**保留 Fight** 作第二段类型词；*this/that attack* 只名结算物；用 After 钉顺序。  
IR：同 perform 内第二段 = **Fight 类型的攻击形结算**（不是无类型「裸攻击效果」）。perform 仍只有能力×1。

### 双重标签怎么消
能力级 = **perform**×1；段内 = Fight 类型的**攻击结算**×N（不叫 perform）。

---

## 6. 发起通道 · 两口径

### 6.1 泛指 RR *take an action*（上一轮）

覆盖 basic（Fight/Investigate/Evade…）与 Activate/Play 等；**不是**仅 Activate∪Play。

### 6.2 带行动类型（标示词）的能力 · **发起通道**（勿与 take 混词）

对象 = 卡上带粗体 Fight./Evade./Investigate./… 的 **ability**。

| 通道 | 是否 *take an action* | 说明 | 例 |
|------|----------------------|------|-----|
| **Play**（含快速打出） | **是**（打出动作；快速打出不占 Play **行动**，但仍是打出通道） | 事件以标示词起头 | One-Two、01078 |
| **Activate** | **是**（花 Activate 行动，或能力印 `[action]`） | 场上带标示词的行动能力；Parley/Resign/Explore 亦经 Activate | Butterfly、M1911 |
| **Free / [fast] 触发** | **否 — 不是 take** | 免费触发：不获得/花费行动；**仅玩家窗口**（RR：*during any player window*）；FAQ：带标示词亦不引借机。有标示词 ⇒ 仍按标示词结算效果，发起 ≠ take | Garrote Wire `[fast]…Fight.` |

**对 Crystal「free 是哪门子 take」：**  
**同意。Free/[fast] 不是 take 的一种。** 上轮把 Free 塞进 take 列表是混词，作废。

**对 Crystal「free 只能在玩家时间段触发」：**  
**同意（[free] 能力）。** RR：*A [free] triggered ability may be triggered … during any player window.*  
**例外（勿与 [free] 混）：**  
- **Fast 事件**：按正文 *when/after* 可在该时点打出（不当玩家窗口限制）；无时点则窗口内。  
- **[reaction]**：在触发条件成立时点，**不限**玩家窗口。  
- 卡面可再收窄窗口（如 *During your turn*）。

**重答「带类型能力是否只经激活/打出」：**  
- 若问 **take 路径**：是 → 带标示词且经 **take** 发起的，就是 **Activate / Play（打出）**（外加卡效 *take/perform a fight action* 去拉一条本属 Activate 的能力，如 Flurry）。  
- 若问 **一切发起**：否 → 另有 **Free/[fast]**，但是 **非 take** 通道。  
- basic Fight：**无标示词能力**，不在本口径。

### 6.3 take 语义 vs Flurry 免费用（拆开）

**Crystal：** *take* **不免**行动花费——是**临时给行动再立刻花掉**（FAQ 2.19）。免 `[action]` 是**卡文特写**，≠ take 语义。

| 用语 | 语义 |
|------|------|
| ***take* an action** | **临时获得** 1 行动并**立刻花费**去做该行动；可借机；计入已做行动数。**不**等于 waive |
| ***perform/resolve* an action**（FAQ） | 常忽略 `[action]`；**不**获得/花费行动 |
| Flurry *without paying its [action] cost* | **卡面附加**的免费用句；与 *take* 一词并列出现时**以卡文为准**改费用，**不要**说「take 的意思就是免行动」 |

### 6.4 Flurry NEST ≠ 内联攻击结算

*take an immediate fight action with that asset (without paying its [action] cost)*

| | One-Two 第二段 | Flurry 每一击 |
|--|----------------|---------------|
| 纸面 | fight/attack again | **take** fight action with asset + **卡文**免其 `[action]` |
| 规范 | 同 perform 内 **攻击结算** | **NEST：完整发起**资产 Fight 能力 |
| 行动 | 不另 take | 按 take：**临时给再花**；又因卡文 **不付**该能力印刷 `[action]`——两层分开记账 |
| 是否新开 ability | 否 | **是** |

**钉：** NEST = 完整发起（take 家族）；免 `[action]` = Flurry **特写**，不是 take 定义。与 One-Two 内联攻击结算分档。

### 规范钉

| 命题 | 判定 |
|------|------|
| take = 免行动花费 | **否** → take = 临时给行动再花掉 |
| Flurry 免 `[action]` | **卡文特写**，≠ take 语义 |
| Free/[fast] ∈ take | **否** |
| Flurry NEST | 完整发起资产 Fight 能力 + 卡文免其 `[action]`；≠ One-Two 内联攻击结算 |

---

| 日期 | 变更 |
|---|---|
| 2026-12-12 | 能力攻击结算 = `skill_test` 叶 + ST.7 deal；*+N damage* = register Fold；**禁** effects 挂 `seq.action.fight`；基本外壳仅框架拆 nest |
