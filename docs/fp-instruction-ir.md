# 指令 · 文本 IR

> **地位**：文本 IR 书写形（[fp-ability-ir-text.md](fp-ability-ir-text.md)）。JSON 只作装载形。
> **装载形**：[fp-instruction-ir.json](fp-instruction-ir.json)
> **原文对照**：[fp-instruction-translation.md](fp-instruction-translation.md)
> **体例**：每条可挂能力一段源程序。问询不写入源程序。无额外条件省略 `when`。
> **范围**：能力来源 **指令**（instruction）。猎物、指定目标 only、生成指示。不扩写其它指令。
> **时点**：指令自己不开时点。既有手续读取已挂上的指令后自行改道。
> **进场**：挂钩写 `on move_card after`。`origin` / `destination` 是区。进场过滤写 `zone_class(step.origin) == out_of_play` 且 `zone_class(step.destination) == in_play`。
> **生成**：生成发生在进场之前。生成指示挂钩写 `on seq.encounter.spawn when`，与冷漠 / 庞大的生成改道同一拍。各张已译卡的印刷 Spawn 行写在卡牌 IR，不在本文件重复挂载。

---

## 目录

- prey:mount · 普通猎物 · 挂平手候选门 · 1 条
- prey_only:mount · 指定目标 only · 挂 lasting 注册 · 1 条
- spawn:mount · 生成指示 · 挂改道 · 按印刷选择器

---

## prey:mount · 普通猎物

**EN**

> Prey is a keyword ability.  
> If there are multiple investigators tied for nearest, or multiple investigators at the enemy’s location, the enemy chooses the investigator who best meets its designated prey.

普通猎物是指令，不是关键词。进场后挂 gate payload，按印刷猎物标准收窄平手时候选。猎手移动与自动接战只在平手时读取该门。收窄后仍多于一名，由队长决定。普通猎物不改自动接战的目的地；那是指定目标 only。指令自己不开时点。

```text
ability prey:mount : instruction {
  on move_card after

  when proj(subject, card_type) == enemy
    && zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
    && proj(subject, has_prey_instruction) == true
    && proj(subject, prey_designated_only) == false
  effects {
    register(
      lifetime: while_in_play,
      bearer: subject,
      gate: prey_tie_narrow,
      criterion: printed_prey(subject)
    )
  }
}
```

挂钩与 `prey_only:mount` 同为进场 `on move_card after`。本条只挂平手候选门，不把自动接战改到指定目的地。

---

## prey_only:mount · 指定目标 only

**EN**

> If an enemy’s designated target contains the word “only,” that enemy only moves toward and engages that investigator (as if they were the only investigator in play), and ignores all other investigators while moving and engaging. Other investigators may still use the engage action or card abilities to engage that enemy.

指定目标由印刷括号给出，不一定是持有者。`Bearer only` 只是其中一种印刷。

本条挂 lasting 注册。自动接战与移动读取该注册后自行改道：移动视为场上只有指定目标；自动接战只给指定目标造洞。其他调查员仍可用接战行动或卡面效果接战。指令自己不开时点。

```text
ability prey_only:mount : instruction {
  on move_card after

  when proj(subject, card_type) == enemy
    && zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
    && proj(subject, prey_designated_only) == true
  effects {
    register(
      lifetime: while_in_play,
      bearer: subject,
      proposition: prey_only_target,
      designated: { prey_designated_target: { of: subject } }
    )
  }
}
```

挂钩 `on move_card after` 只把 lasting 注册挂上。改道发生在自动接战与移动读取该注册时，不另开指令自己的时点窗。

---

## spawn · 生成指示

**EN**

> If the encountered enemy has no spawn instruction, the enemy spawns engaged with the investigator encountering the card and is placed in that investigator’s threat area. If an enemy has no legal location to spawn at, it does not spawn, and is discarded instead. If an enemy’s spawn instruction has multiple valid locations, the investigator spawning that enemy decides among those locations.

生成指示（Spawn –）是指令，自己不开时点。无生成指示时，生成走默认路径：进抽取调查员的威胁区。有生成指示时挂改道 `spawn_at` 或 `spawn_engaged_with_prey`：框架读 `proj(subject, spawn_divert)`，落到指示给出的地点或猎物威胁区。`spawn_at` 附带 `spawn_legal`。`spawn_engaged_with_prey` 附带 `spawn_prey`。卡面写明这次生成到某地时，调用参数 `spawn_at` 覆盖印刷指示。改道定义见 schema §5.1.1。

挂钩订既有生成手续的 `when`，只挂改道。生成进场发生在本手续 resolve，不能订进场 `on move_card after`。

各张已译卡按印刷选择器写出自己的 `spawn:0`。下面四条是已译卡用到的选择器模板。合法地点由选择器给出，不是全体地点。

### spawn:named · 指名地点

印刷 *Spawn – [location]*。同名地点多于一处时，合法集含这些地点。

```text
ability spawn:named : instruction {
  on seq.encounter.spawn when

  when subject == source
  effects {
    let spawn_legal = location card_code "<printed>" revealed true
    register(
      divert: spawn_at,
      lifetime: while_in_play,
      bearer: source,
      spawn_legal: spawn_legal
    )
  }
}
```

Downtown 印两份地点，合法集写 `union(location card_code "01130" revealed true, location card_code "01131" revealed true)`。

### spawn:empty · 任一空地点

印刷 *Spawn – Any empty location.* 空地点 = 该地点上没有调查员。

```text
ability spawn:empty : instruction {
  on seq.encounter.spawn when

  when subject == source
  effects {
    let spawn_legal = location revealed true no_investigators true
    register(
      divert: spawn_at,
      lifetime: while_in_play,
      bearer: source,
      spawn_legal: spawn_legal
    )
  }
}
```

### spawn:farthest_empty · 最远空地点

印刷 *Spawn – Farthest empty location.* 先取空地点，再留到最近调查员最短路最大的那些。imported JSON 已译卡 12099 用本选择器；Revised Core 卡牌 IR 无此张，不新开。

```text
ability spawn:farthest_empty : instruction {
  on seq.encounter.spawn when

  when subject == source
  effects {
    let spawn_empty = location revealed true no_investigators true
    let spawn_legal = location in spawn_empty farthest from (location at investigator)
    register(
      divert: spawn_at,
      lifetime: while_in_play,
      bearer: source,
      spawn_legal: spawn_legal
    )
  }
}
```

### spawn:engaged_with_prey · 与猎物交战

印刷 *Spawn – Engaged with Prey.* 改道落到猎物调查员的威胁区，不是默认抽取者威胁区。猎物按印刷 Prey 收窄。

```text
ability spawn:engaged_with_prey : instruction {
  on seq.encounter.spawn when

  when subject == source
  effects {
    let spawn_prey = investigator printed_prey(source)
    register(
      divert: spawn_engaged_with_prey,
      lifetime: while_in_play,
      bearer: source,
      spawn_prey: spawn_prey
    )
  }
}
```
