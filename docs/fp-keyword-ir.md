# 关键词 · 文本 IR

> **地位**：文本 IR 书写形（[fp-ability-ir-text.md](fp-ability-ir-text.md)）。JSON 只作装载形。
> **装载形**：[fp-keyword-ir.json](fp-keyword-ir.json)
> **原文对照**：[fp-keyword-translation.md](fp-keyword-translation.md)
> **体例**：每条能力一段源程序。问询不写入源程序；`candidates` 之后直接写确认后的结算。无额外条件省略 `when`。`limit` / `costs` 缺省即 `unlimited` / `[]`。
> **范围**：关键词能力组。组内每条能力各自成段。猎物与指定目标 only 是指令，见 [fp-instruction-ir.md](fp-instruction-ir.md)。
> **进场 / 离场**：挂钩写 `on move_card after`。`origin` / `destination` 是区。条件写 `zone_class(step.origin)` / `zone_class(step.destination)` 判场外→场上或反向。

---

## 目录

- hunter:arm · 进场注册 3.2 开火 · 1 条
- hunter:move · 3.2 移动 · 1 条
- patrol:arm · 进场注册 3.2 开火 · 1 条
- patrol:move · 3.2 移动 · 1 条
- surge:arm · 抽出注册延时再抽 · 1 条
- surge:redraw · 结算后再抽 · 1 条
- peril:forbid_play · 禁其他玩家打出 · 1 条
- peril:forbid_trigger · 禁其他玩家触发 · 1 条
- peril:forbid_commit · 禁其他玩家投入 · 1 条
- peril:unregister · 结算完毕卸限制 · 1 条
- hidden:skip_public_reveal · 跳过公开揭示 · 1 条
- hidden:secret_revelation · 秘密显现入手 · 1 条
- hidden:secret_enter_hand · 秘密入手 · 1 条
- hidden:as_if_threat · 视为在威胁区 · 1 条
- hidden:bearer_only · 仅持有者可触发 · 1 条
- hidden:forbid_leave_hand · 禁非卡面离手 · 1 条
- hidden:skip_g4 · 跳过默认 G4 · 1 条
- hidden:discard_to_encounter · 弃置进遭遇弃牌堆 · 1 条
- aloof:spawn_unengaged · 生成未交战 · 1 条
- aloof:suppress_auto_engage · 禁自动接战 · 1 条
- aloof:forbid_attack_unengaged · 未交战不可攻击 · 1 条
- massive:spawn_at_location · 生成落地点 · 1 条
- massive:virtual_engage · 虚拟交战 · 1 条
- massive:no_threat_area · 不进威胁区 · 1 条
- massive:phase_attacks · 3.3 逐人攻击 · 1 条
- massive:exhaust_after_all · 全部攻击后横置 · 1 条
- retaliate:arm · 进场注册 ST.7 开火 · 1 条
- retaliate:attack · ST.7 后反击 · 1 条
- alert:arm · 进场注册 ST.7 开火 · 1 条
- alert:attack · ST.7 后警戒攻击 · 1 条
- elusive:arm · 进场注册攻击后开火 · 1 条
- elusive:flee · 攻击后离开 · 1 条
- doomed:arm · 进场注册击败开火 · 1 条
- doomed:place_doom · 击败时放置毁灭 · 1 条

---

## hunter:arm · 进场注册 3.2 开火

**EN**

> （索引展开）进场后武装 3.2 移动；离场卸下。开火只信本条注册，不复验关键词名。

```text
ability hunter:arm : keyword {
  on move_card after

  when subject.card_type == enemy
    && zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      lifetime: while_in_play,
      bearer: subject,
      listener_fire: { flow_id: seq.enemy, step: hunter_move, slot: simultaneous, timing_word: at },
      fires: "hunter:move"
    )
  }
}
```

## hunter:move · 3.2 移动

**EN**

> At the start of the enemy phase, each ready, unengaged enemy with the hunter keyword moves to a connecting location, along the shortest path toward the nearest investigator. Enemies at a location with one or more investigators do not move. If there are multiple equidistant investigators who qualify as “the nearest investigator,” the hunter enemy moves toward the one who best meets its designated prey. If none do, or if the enemy has no prey keyword, the lead investigator decides. If a hunter enemy would be compelled to move into a location but is blocked by a card ability, that enemy does not move.

```text
ability hunter:move : keyword {
  on seq.enemy step hunter_move at

  when subject.exhausted == false
    && subject.engaged == false
    && !exists(investigator at subject.location)
  effects {
    if subject.prey_only_mounted == true {
      let hunter_related = prey_designated_target(subject).location
    } else {
      let hunter_related = each(investigator).location
    }
    let hunter_nearest = location in hunter_related nearest from subject.location
    if count(location in hunter_nearest) > 1 {
      let hunter_tie_inv = investigator at hunter_nearest
      let hunter_prey_inv = investigator in hunter_tie_inv prey_redirect(subject)
      let hunter_targets = hunter_prey_inv.location
    } else {
      let hunter_targets = hunter_nearest
    }
    candidates hunter_step from location at (location distance_to(subject.location) == 1) in connected_to(hunter_targets) distance_to(hunter_targets) == (shortest_distance(subject.location, hunter_targets) - 1)
    seq.effect.move(
      move_kind: move,
      subject_kind: enemy,
      subject: subject,
      destination: hunter_step
    )
  }
}
```

## patrol:arm · 进场注册 3.2 开火

**EN**

> （索引展开）进场后武装 3.2 巡逻移动；离场卸下。

```text
ability patrol:arm : keyword {
  on move_card after

  when subject.card_type == enemy
    && zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      lifetime: while_in_play,
      bearer: subject,
      listener_fire: { flow_id: seq.enemy, step: hunter_move, slot: simultaneous, timing_word: at },
      fires: "patrol:move"
    )
  }
}
```

## patrol:move · 3.2 移动

**EN**

> At the start of the enemy phase, each ready, unengaged enemy with the patrol keyword moves to a connecting location along the shortest path toward the designated target, indicated in the parentheses after the patrol keyword. If there are multiple locations that qualify as the designated target, the lead investigator chooses which target the enemy patrols toward. If the designated target is not a location (and is instead another game element such as an enemy or story asset), that target’s location indicates the target of the patrol keyword’s resolution. If an enemy with the patrol keyword would be compelled to move toward a target but is blocked by a card ability, that enemy does not move. If an enemy with the patrol keyword would move as a result of the patrol keyword, but is already at its target location (or the location of its target), it does not move.

```text
ability patrol:move : keyword {
  on seq.enemy step hunter_move at

  when subject.exhausted == false
    && subject.engaged == false
  effects {
    candidates patrol_target from location designated_patrol_target(subject)
    if subject.location == patrol_target {
      pass
    } else {
      candidates patrol_step from location at (location distance_to(subject.location) == 1) in connected_to(patrol_target) distance_to(patrol_target) == (shortest_distance(subject.location, patrol_target) - 1)
      seq.effect.move(
        move_kind: move,
        subject_kind: enemy,
        subject: subject,
        destination: patrol_step
      )
    }
  }
}
```

## surge:arm · 抽出注册延时再抽

**EN**

> （索引展开）抽出后本张抽取绑定延时再抽，单张结算完毕开火后卸下。

```text
ability surge:arm : keyword {
  on seq.draw step draw_out when

  effects {
    register(
      lifetime: until_fired,
      bearer: subject,
      listener_fire: { flow_id: seq.draw, step: draw_card, slot: after, timing_word: after },
      fires: "surge:redraw"
    )
  }
}
```

## surge:redraw · 结算后再抽

**EN**

> After an investigator draws and resolves an encounter card that has the surge keyword, that investigator must draw and resolve another encounter card.

```text
ability surge:redraw : keyword {
  on seq.draw step draw_card after

  when subject.card_type == enemy || subject.card_type == treachery
  effects {
    seq.draw(amount: 1, investigator: step.investigator, source: encounter_deck)
  }
}
```

## peril:forbid_play · 禁其他玩家打出

**EN**

> Other players cannot play cards … while the peril encounter card is being resolved.

```text
ability peril:forbid_play : keyword {
  on seq.draw step draw_out when

  effects {
    register(
      restriction: forbid_play,
      lifetime: while_drawn_card_resolving,
      except: step.investigator,
      bearer: subject
    )
  }
}
```

## peril:forbid_trigger · 禁其他玩家触发

**EN**

> Other players cannot … trigger abilities … while the peril encounter card is being resolved.

```text
ability peril:forbid_trigger : keyword {
  on seq.draw step draw_out when

  effects {
    register(
      restriction: forbid_trigger,
      lifetime: while_drawn_card_resolving,
      except: step.investigator,
      bearer: subject
    )
  }
}
```

## peril:forbid_commit · 禁其他玩家投入

**EN**

> Other players cannot … commit cards to that investigator’s skill test(s) while the peril encounter card is being resolved.

```text
ability peril:forbid_commit : keyword {
  on seq.draw step draw_out when

  effects {
    register(
      restriction: forbid_commit_to_test,
      lifetime: while_drawn_card_resolving,
      except: step.investigator,
      bearer: subject
    )
  }
}
```

## peril:unregister · 结算完毕卸限制

**EN**

> … while the peril encounter card is being resolved.

```text
ability peril:unregister : keyword {
  on seq.draw step draw_card after

  when subject.card_type == enemy || subject.card_type == treachery
  effects {
    unregister(lifetime: while_drawn_card_resolving, bearer: subject)
  }
}
```

## hidden:skip_public_reveal · 跳过公开揭示

**EN**

> This should be done without revealing that card or its text to the other investigators.

```text
ability hidden:skip_public_reveal : keyword {
  on seq.draw step draw_out when

  effects {
    register(
      divert: skip_public_reveal,
      lifetime: while_drawn_card_resolving,
      bearer: subject
    )
  }
}
```

## hidden:secret_revelation · 秘密显现入手

**EN**

> Hidden cards have Revelation abilities that secretly add them to an investigator’s hand.

`has_revelation` 只读印刷显现。隐秘自带的这条显现不是印刷显现。抽牌 `DRAW_OUT` 只对印刷显现调用发起，随后对挂着 `skip_default_g4` 的隐秘牌调用 `seq.enter_hand`。没有印刷显现时，本条在 `on seq.enter_hand when` 发起这条隐秘显现，走 `seq.initiation`，并带上这次入手的 `step.investigator`。已有印刷显现时本条不发起，避免与框架各发起一次。发起读 gate 与 `limit`，不直接 `seq.perform`。游戏设置期间显现发起由 `forbid_revelation` 拦住。

```text
ability hidden:secret_revelation : keyword {
  on seq.enter_hand when

  when subject.has_revelation == false
  effects {
    seq.initiation(
      card: subject,
      ability_kind: revelation,
      investigator: step.investigator
    )
  }
}
```

## hidden:secret_enter_hand · 秘密入手

**EN**

> … secretly add them to an investigator’s hand.

这条是隐秘自带显现的结算体，与卡面 `revelation` 一致统一挂 `on seq.perform resolve`。发起成功后由 `seq.perform` 的 `resolve_effects` 结算，将 `step.card` 秘密移入 `step.investigator.hand`。

```text
ability hidden:secret_enter_hand : revelation {
  on seq.perform resolve

  effects {
    move_card(card: step.card, to: step.investigator.hand)
  }
}
```

## hidden:as_if_threat · 视为在威胁区

**EN**

> While a hidden card is in an investigator’s hand, they treat it as if it were in their threat area.

```text
ability hidden:as_if_threat : keyword {
  on move_card after

  when step.destination == hand
  effects {
    register(
      proposition: as_if_threat_area,
      lifetime: while_hidden_in_hand,
      bearer: subject
    )
  }
}
```

## hidden:bearer_only · 仅持有者可触发

**EN**

> Its constant abilities are active, and abilities on it can be triggered, but only by that investigator.

```text
ability hidden:bearer_only : keyword {
  on move_card after

  when step.destination == hand
  effects {
    register(
      restriction: abilities_bearer_only,
      lifetime: while_hidden_in_hand,
      bearer: subject
    )
  }
}
```

## hidden:forbid_leave_hand · 禁非卡面离手

**EN**

> A hidden card counts toward an investigator’s maximum hand size, but it cannot be discarded from hand by any means except those described on the card.

```text
ability hidden:forbid_leave_hand : keyword {
  on move_card after

  when step.destination == hand
  effects {
    register(
      restriction: forbid_leave_hand,
      lifetime: while_hidden_in_hand,
      bearer: subject
    )
  }
}
```

## hidden:skip_g4 · 跳过默认 G4

**EN**

> （索引展开）隐秘入手后，遭遇类型收束不把该牌按默认诡计弃置或敌人生成。

```text
ability hidden:skip_g4 : keyword {
  on seq.draw step draw_out when

  effects {
    register(
      divert: skip_default_g4,
      lifetime: while_drawn_card_resolving,
      bearer: subject
    )
  }
}
```

## hidden:discard_to_encounter · 弃置进遭遇弃牌堆

**EN**

> When discarded, hidden cards are placed in the encounter discard pile.

```text
ability hidden:discard_to_encounter : keyword {
  on seq.effect.discard_card resolve

  effects {
    move_card(card: subject, to: encounter_discard)
  }
}
```

## aloof:spawn_unengaged · 生成未交战

**EN**

> When an aloof enemy spawns, it spawns unengaged.

```text
ability aloof:spawn_unengaged : keyword {
  on seq.encounter.spawn when

  effects {
    register(
      divert: spawn_unengaged,
      lifetime: while_in_play,
      bearer: subject
    )
  }
}
```

## aloof:suppress_auto_engage · 禁自动接战

**EN**

> An enemy with the aloof keyword does not automatically engage investigators at its location.

```text
ability aloof:suppress_auto_engage : keyword {
  on move_card after

  when zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      restriction: suppress_auto_engage,
      lifetime: while_in_play,
      bearer: subject
    )
  }
}
```

## aloof:forbid_attack_unengaged · 未交战不可攻击

**EN**

> An investigator cannot attack an aloof enemy while that enemy is not engaged with an investigator.

```text
ability aloof:forbid_attack_unengaged : keyword {
  on move_card after

  when zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      restriction: forbid_attack_unengaged,
      lifetime: while_in_play,
      bearer: subject
    )
  }
}
```

## massive:spawn_at_location · 生成落地点

**EN**

> When an investigator encounters an aloof or massive enemy, the enemy is placed at that investigator’s location (rather than in their threat area).

```text
ability massive:spawn_at_location : keyword {
  on seq.encounter.spawn when

  effects {
    register(
      divert: spawn_unengaged,
      lifetime: while_in_play,
      bearer: subject
    )
  }
}
```

## massive:virtual_engage · 虚拟交战

**EN**

> A ready enemy with the massive keyword is considered to be engaged with each investigator at its current location. An exhausted enemy with the massive keyword is not considered to be engaged with any investigators.

```text
ability massive:virtual_engage : keyword {
  on move_card after

  when zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      proposition: massive_virtual_engage,
      lifetime: while_in_play,
      bearer: subject
    )
  }
}
```

## massive:no_threat_area · 不进威胁区

**EN**

> An enemy with the massive keyword cannot be placed in an investigator’s threat area.

```text
ability massive:no_threat_area : keyword {
  on move_card after

  when zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      restriction: forbid_threat_area,
      lifetime: while_in_play,
      bearer: subject
    )
  }
}
```

## massive:phase_attacks · 3.3 逐人攻击

**EN**

> When an enemy with the massive keyword attacks during the enemy phase, resolve an attack against each investigator it is engaged with, one investigator at a time, in an order chosen by the lead investigator.

```text
ability massive:phase_attacks : keyword {
  on seq.enemy step engaged_attacks resolve

  when subject.exhausted == false
  effects {
    repeat massive_target in (investigator at subject.location) {
      seq.enemy.attack(
        attack_kind: phase,
        enemy: subject,
        investigator: massive_target
      )
    }
  }
}
```

## massive:exhaust_after_all · 全部攻击后横置

**EN**

> The enemy with the massive keyword does not exhaust until each attack has been resolved.

```text
ability massive:exhaust_after_all : keyword {
  on seq.enemy step engaged_attacks after

  when subject.exhausted == false
  effects {
    seq.effect.exhaust(card: subject)
  }
}
```

## retaliate:arm · 进场注册 ST.7 开火

**EN**

> （索引展开）进场后武装反击开火；离场卸下。

```text
ability retaliate:arm : keyword {
  on move_card after

  when subject.card_type == enemy
    && zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      lifetime: while_in_play,
      bearer: subject,
      listener_fire: { flow_id: seq.skill_test, slot: after, timing_word: after, step: apply_results },
      fires: "retaliate:attack"
    )
  }
}
```

## retaliate:attack · ST.7 后反击

**EN**

> Each time an investigator fails a skill test while attacking a ready enemy with the retaliate keyword, after applying all results for that skill test, that enemy performs an attack against the attacking investigator. An enemy does not exhaust after performing a retaliate attack.

```text
ability retaliate:attack : keyword {
  on seq.skill_test step apply_results after

  when !success
    && test_kind == attack
    && step.enemy.exhausted == false
  effects {
    seq.enemy.attack(
      attack_kind: retaliate,
      enemy: step.enemy,
      investigator: step.performing,
      exhaust_after: false
    )
  }
}
```

## alert:arm · 进场注册 ST.7 开火

**EN**

> （索引展开）进场后武装警戒开火；离场卸下。

```text
ability alert:arm : keyword {
  on move_card after

  when subject.card_type == enemy
    && zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      lifetime: while_in_play,
      bearer: subject,
      listener_fire: { flow_id: seq.skill_test, slot: after, timing_word: after, step: apply_results },
      fires: "alert:attack"
    )
  }
}
```

## alert:attack · ST.7 后警戒攻击

**EN**

> Each time an investigator fails a skill test while attempting to evade a ready enemy with the alert keyword, after applying all results for that skill test, that enemy performs an attack against the evading investigator.

```text
ability alert:attack : keyword {
  on seq.skill_test step apply_results after

  when !success
    && test_kind == evasion_attempt
    && step.enemy.exhausted == false
  effects {
    seq.enemy.attack(
      attack_kind: alert,
      enemy: step.enemy,
      investigator: step.performing,
      exhaust_after: false
    )
  }
}
```

## elusive:arm · 进场注册攻击后开火

**EN**

> （索引展开）进场后武装攻击后离开；离场卸下。

```text
ability elusive:arm : keyword {
  on move_card after

  when subject.card_type == enemy
    && zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      lifetime: while_in_play,
      bearer: subject,
      listener_fire: { flow_id: seq.enemy.attack, slot: after, timing_word: after },
      fires: "elusive:flee"
    )
  }
}
```

## elusive:flee · 攻击后离开

**EN**

> If a ready enemy with the elusive keyword attacks or is attacked, after that attack resolves, that enemy immediately disengages from all investigators, moves to a connecting location (with no investigators if able), and exhausts.

```text
ability elusive:flee : keyword {
  on seq.enemy.attack after

  when subject.exhausted == false
  effects {
    {
      candidates flee_location from location distance_to(subject.location) == 1
      seq.effect.move(
        move_kind: move,
        subject_kind: enemy,
        subject: subject,
        destination: flee_location,
        disengage_all: true
      )
    }
    then
    seq.effect.exhaust(card: subject)
  }
}
```

## doomed:arm · 进场注册击败开火

**EN**

> （索引展开）进场后武装击败时放置毁灭；离场卸下。

```text
ability doomed:arm : keyword {
  on move_card after

  when subject.card_type == enemy
    && zone_class(step.origin) == out_of_play
    && zone_class(step.destination) == in_play
  effects {
    register(
      lifetime: while_in_play,
      bearer: subject,
      listener_fire: { flow_id: seq.effect.defeat, slot: simultaneous, timing_word: when },
      fires: "doomed:place_doom"
    )
  }
}
```

## doomed:place_doom · 击败时放置毁灭

**EN**

> When an enemy with the doomed keyword is defeated, place 1 doom on the current agenda. This effect can cause the current agenda to advance.

```text
ability doomed:place_doom : keyword {
  on seq.effect.defeat when

  when subject.card_type == enemy
  effects {
    transfer_marker(
      kind: doom,
      amount: 1,
      from: "$supply",
      to: current_agenda
    )
    then
    seq.advance()
  }
}
```
