# Revised Core 卡牌 · 文本 IR

> **地位**：文本 IR 书写形（[fp-ability-ir-text.md](fp-ability-ir-text.md)）。JSON 只作装载形。
> **装载形**：[fp-cards-ir.json](fp-cards-ir.json)
> **原文对照**：[fp-rcore-translation-preview.md](fp-rcore-translation-preview.md)
> **体例**：每条能力一段源程序。问询不写入源程序；`candidates` 之后直接写确认后的结算。无额外条件省略 `when`。`limit` / `costs` 缺省即 `unlimited` / `[]`。
> **范围**：已译 Revised Core。只改书写形，不新开未译卡。
> **分母**：有正文 189 = AbilitySpecIr 卡 + grant 挂载。grant 无能力体。生成指示写 `instruction`，不是 grant。


---

## 目录

- 01588 Emergency Cache · `play` · alias=01088 · 1 条
- 01557 Hot Streak · `play` · 1 条
- 01693 Emergency Cache↑ · `play` · **And** · 1 条
- 01564 Drawn to the Flame · `play` · **Then** · 1 条
- 01537 Working a Hunch · `play` · Fast · 1 条
- 01522 Evidence! · `play` · Fast · defeat AFTER · 1 条
- 01552 Sneak Attack · `play` · Ask · 1 条
- 01526 Extra Ammunition · `play` · 1 条
- 01543 Cryptic Research · `play` · Fast · 1 条
- 01546 Pickpocketing · `reaction` · 1 条
- 01575 Rabbit's Foot · `reaction` · 1 条
- 01126 Southside · `action` · once/game · 1 条
- 01128 St. Mary's Hospital · `action` · once/game · 1 条
- 01130 Downtown · `action` · Gain 3 · once/game · 1 条
- 01131 Downtown · `action` · Heal 3 horror · once/game · 1 条
- 01113 Attic · `forced` · enter · 1 条
- 01114 Cellar · `forced` · enter · 1 条
- 01551 Backstab · `play` · 1 条
- 01579 "Look what I found!" · `play` · 1 条
- 01597 Paranoia · `revelation` · 1 条
- 01523 Dodge · `play` · 1 条
- 01565 Ward of Protection · `play` · **Then** · 1 条
- 01578 Cunning Distraction · `play` · 1 条
- 01166 Ancient Evils · `revelation` · **Then** · 1 条
- 01162 Grasping Hands · `revelation` · 1 条
- 01163 Rotting Remains · `revelation` · 1 条
- 01155 Arkham Woods · `action` · 1 条
- 01516 .45 Automatic · `action` · 2 条
- 01586 Knife · `action`×2 · 2 条
- 01587 Flashlight · `action` · 2 条
- 01518 Beat Cop · `constant` + `free` · 2 条
- 01576 Stray Cat · `free` · 1 条
- 01533 Dr. Milan Christopher · `constant` + `reaction` · 2 条
- 01521 Guard Dog · `reaction` · 1 条
- 01513 Dark Memory · `play` + `forced` · **Then** + **And** · 2 条
- 01683 First Aid · `action` · 3 条
- 01684 "I've had worse…" · `play` · 1 条
- 01685 Seeking Answers · `play` · 1 条
- 01687 Lockpicks · `action` · 3 条
- 01688 .41 Derringer · `action` · 2 条
- 01689 Rite of Seeking · `action` · 2 条
- 01691 Aquinnah · `reaction` · 1 条
- 01692 Eucatastrophe · `play` · 1 条
- 01694 Charisma · grant · grant
- 01695 Relic Hunter · grant · grant
- 01115 Parlor · `action` · torch · 1 条
- 01121a Predator or Prey? · `action` · arkham · 1 条
- 01122 Time Is Running Short · `action` · arkham · 1 条
- 01124 Your House · `forced` + `action` · arkham · 2 条
- 01133 Graveyard · `forced` · arkham · 1 条
- 01134 Northside · `action` · arkham · 1 条
- 01135 Hunting Shadow · `revelation` · arkham · 1 条
- 01136 False Lead · `revelation` · arkham · 1 条
- 01149 Main Path · `action` · tentacles · 1 条
- 01150 Arkham Woods · `forced` · tentacles · 1 条
- 01116 · grant · grant
- 01118 Flesh-Eater · `instruction` · 1 条
- 01119 Icy Ghoul · `instruction` · 1 条
- 01159 / 01161 · grant · grant
- 01524 Dynamite Blast · `play` · **And** · 1 条
- 01580 Lucky! · `play` · Fast · ST.6 WOULD · 1 条
- 01584 Lucky!↑ · `play` · Fast · ST.6 WOULD · 1 条
- 01583 Close Call · `play` · Fast · evade AFTER · 1 条
- 01137 "Wolf-Man" Drew · `instruction` + `forced` · arkham · 2 条
- 01139 Peter Warren · `instruction` + `action` · Parley · arkham · 2 条
- 01140 Victoria Devereux · `instruction` + `action` · Parley · arkham · 2 条
- 01141 Ruth Turner · `instruction` + `forced` · arkham · 2 条
- 01169 Acolyte · `instruction` + `forced` · pentagram · 2 条
- 01180 Goat Spawn · `forced` · agents_of_shub · 1 条
- 01181 Young Deep One · `forced` · agents_of_cthulhu · 1 条
- 01151 Arkham Woods · `forced` · tentacles · 1 条
- 01559 Holy Rosary · `constant` · 1 条
- 01517 Physical Training · `free`×2 · 2 条
- 01534 Hyperawareness · `free`×2 · 2 条
- 01549 Hard Knocks · `free`×2 · 2 条
- 01562 Arcane Studies · `free`×2 · 2 条
- 01577 Dig Deep · `free`×2 · 2 条
- 01528 Beat Cop↑ · `constant` + `free` · 2 条
- 01519 First Aid · `action` · 3 条
- 01530 Magnifying Glass · `constant` · 2 条
- 01540 Magnifying Glass↑ · `constant` + `free` · 3 条
- 01544 Switchblade · `action` · Fight · 2 条
- 01547 .41 Derringer · `action` · Fight · 2 条
- 01545 Burglary · `action` · Investigate · 1 条
- 01582 Aquinnah · `reaction` · attack WOULD · 1 条
- 01527 Police Badge · `constant` + `free` · 2 条
- 01535 Medical Texts · `action` · 1 条
- 01558 Forbidden Knowledge · `free` · 3 条
- 01573 Scavenging · `reaction` · ST.6 AFTER · 1 条
- 01601 Mob Enforcer · `action` · Parley · 1 条
- 01602 Silver Twilight Acolyte · `forced` · 1 条
- 01525 Vicious Blow · `skill` · ST.7 · 1 条
- 01539 Deduction · `skill` · ST.7 · 1 条
- 01553 Opportunist · `skill` · ST.8 WOULD · 2 条
- 01567 Fearless · `skill` · ST.7 · 1 条
- 01581 Survival Instinct · `skill` · ST.7 · **And** · 1 条
- 01589 Guts · `skill` · ST.7 · 2 条
- 01590 Perception · `skill` · ST.7 · 2 条
- 01591 Overpower · `skill` · ST.7 · 2 条
- 01592 Manual Dexterity · `skill` · ST.7 · 2 条
- 01501 Roland Banks · `reaction` + `elder_sign` · 2 条
- 01502 Daisy Walker · `constant` + `elder_sign` · 2 条
- 01503 "Skids" O'Toole · `free` + `elder_sign` · 2 条
- 01504 Agnes Baker · `reaction` + `elder_sign` · 2 条
- 01505 Wendy Adams · `reaction` + `elder_sign` · 2 条
- 01531 Old Book of Lore · `action` · search · 1 条
- 01686 Old Book of Lore↑ · `action` · search · **Then** · 2 条
- 01532 Research Librarian · `reaction` · search · 1 条
- 01561 Scrying · `action` · look_at · 2 条
- 01690 Scrying↑ · `free` · look_at · 2 条
- 01563 Arcane Initiate · `forced` + `free` · search · 2 条
- 01570 Book of Shadows · `action` · 1 条
- 01127 Southside · `action` · search · 1 条
- 01129 Miskatonic University · `action` · search · 1 条
- 01593 Unexpected Courage · `constant`（投入限制） · 1 条
- 01506 Roland's .38 Special · `action` · Fight · 2 条
- 01507 Cover Up · `revelation` + `reaction` + `forced` · 3 条
- 01509 The Necronomicon · `revelation` + `constant` + `action` · 4 条
- 01510 On the Lam · `play` · Fast · 1 条
- 01511 Hospital Debts · `revelation` + `free` + `forced` · 3 条
- 01512 Heirloom of Hyperborea · `reaction` · 1 条
- 01514 Wendy's Amulet · `constant` + `forced` · 2 条
- 01515 Abandoned and Alone · `revelation` · **And** · 1 条
- 01520 Machete · `action` · Fight · 1 条
- 01529 Shotgun · `action` · Fight · 2 条
- 01536 Mind over Matter · `play` · Fast · 1 条
- 01538 Barricade · `play` + `constant` + `forced` · 3 条
- 01541 Disc of Itzamna · `reaction` · 1 条
- 01542 Encyclopedia · `action` · 1 条
- 01548 Leo De Luca · `constant` · 1 条
- 01554 Leo De Luca↑ · `constant` · 1 条
- 01550 Elusive · `play` · Fast · **And** · 1 条
- 01555 Cat Burglar · `constant` + `action` · 2 条
- 01556 Sure Gamble · `play` · Fast · 1 条
- 01560 Shrivelling · `action` · Fight · 2 条
- 01566 Blinding Light · `play` · Evade · 1 条
- 01569 Blinding Light↑ · `play` · Evade · 1 条
- 01568 Mind Wipe · `play` · Fast · 1 条
- 01571 Grotesque Statue · `reaction` · ST.3 WOULD · 3 条
- 01574 Baseball Bat · `action` · Fight · 1 条
- 01585 Will to Survive · `play` · Fast · 1 条
- 01596 Amnesia · `revelation` · 1 条
- 01598 Haunted · `revelation` + `constant` + `action` · 3 条
- 01599 Psychosis · `revelation` + `forced` + `action` · 3 条
- 01600 Hypochondria · `revelation` + `forced` + `action` · 3 条
- 01603 Stubborn Detective · `constant` · 1 条
- 01508 Daisy's Tote Bag · grant · grant
- 01117 Lita Chantler · `constant` + `reaction` · story asset · 2 条
- 01132 Easttown · `constant` · 1 条
- 01152 Arkham Woods · `constant` · willpower · 1 条
- 01153 Arkham Woods · `constant` · agility · 1 条
- 01154 Arkham Woods · `constant` · combat · 1 条
- 01156 Ritual Site · `forced` · 1 条
- 01158 Umôrdhoth's Wrath · `revelation` · `in_st_7_batch` 失败支 repeat fail_by · 1 条
- 01164 Frozen in Fear · `revelation` + `constant` + `forced` · 3 条
- 01165 Dissonant Voices · `revelation` + `constant` + `forced` · 3 条
- 01167 Crypt Chill · `revelation` · 1 条
- 01168 Obscuring Fog · `revelation` + `constant` + `forced` · 3 条
- 01171 Mysterious Chanting · `revelation` · 1 条
- 01173 On Wings of Darkness · `revelation` · **Then** + **And** · 1 条
- 01174 Locked Door · `revelation` + `constant` + `action` · 3 条
- 01176 The Yellow Sign · `revelation` · **And** · 1 条
- 01178 Offer of Power · `revelation` · **And** + **Then** · 1 条
- 01182 Dreams of R'lyeh · `revelation` + `constant` + `action` · 3 条
- 01121b The Masked Hunter · `instruction` + `constant` · 2 条
- 01138 Herman Collins · `instruction` + `action` · Parley · 2 条
- 01157 Umôrdhoth · `forced` + `action` · 2 条
- 01170 Wizard of the Order · `instruction` + `forced` · 2 条
- 01172 Hunting Nightgaunt · `constant` · 1 条
- 01175 Screeching Byakhee · `constant` · 1 条
- 01177 Yithian Observer · `forced` · 1 条
- 01179 Relentless Dark Young · `forced` · 1 条
- 01105 What's Going On?! · `forced` · agenda advance · 1 条
- 01106 Rise of the Ghouls · `forced` · agenda advance · 1 条
- 01107 They're Getting Out! · `forced`×2 + agenda advance · 3 条
- 01143 Arkham Woods (Agenda 1) · `forced` · agenda advance · 1 条
- 01144 The Ritual Begins · `constant` + agenda advance · 2 条
- 01145 Vengeance Awaits · `forced` + `objective` · agenda advance · 2 条
- 01108 Trapped · `forced` · act advance · 1 条
- 01109 The Barrier · `forced` + `objective` · act advance · 2 条
- 01110 What Have You Done? · `forced` + `objective` · act advance · 2 条
- 01123 Uncovering the Conspiracy · `action` + `objective` + act advance · 3 条
- 01146 Investigating the Trail · `forced` · act advance · 1 条
- 01147 Into the Darkness · `forced` + `objective` · act advance · 2 条
- 01148 Disrupting the Ritual · `action` + `objective` + act advance · 3 条
- 01104 The Gathering · 冒险参考卡混乱符号 · 6 条
- 01120 The Midnight Masks · 冒险参考卡混乱符号 · 6 条
- 01142 The Devourer Below · 冒险参考卡混乱符号 · 8 条

---

## 01588 Emergency Cache · `play` · alias=01088

**EN**

> Gain 3 resources.

```text
card "01588" {
  ability play:0 : play {
    effects {
      seq.effect.gain_resource(amount: 3, investigator: controller)
    }
  }
}
```

## 01557 Hot Streak · `play`

**EN**

> Gain 10 resources.

```text
card "01557" {
  ability play:0 : play {
    effects {
      seq.effect.gain_resource(amount: 10, investigator: controller)
    }
  }
}
```

## 01693 Emergency Cache↑ · `play` · **And**

**EN**

> Gain 3 resources and draw 1 card.

```text
card "01693" {
  ability play:0 : play {
    effects {
      seq.effect.gain_resource(amount: 3, investigator: controller)
      and
      seq.draw(amount: 1, investigator: controller)
    }
  }
}
```

## 01564 Drawn to the Flame · `play` · **Then**

**EN**

> Draw the top card of the encounter deck. Then, discover 2 clues at your location.

```text
card "01564" {
  ability play:0 : play {
    effects {
      seq.draw(amount: 1, investigator: controller, source: encounter_deck)
      then
      seq.effect.discover_clue(
        amount: 2,
        investigator: controller,
        location: controller.location
      )
    }
  }
}
```

## 01537 Working a Hunch · `play` · Fast

**EN**

> Fast. Play only during your turn. Discover 1 clue at your location.

```text
card "01537" {
  ability play:0 : play {
    play fast
    when controller == active_investigator
    effects {
      seq.effect.discover_clue(
        amount: 1,
        investigator: controller,
        location: controller.location
      )
    }
  }
}
```

## 01522 Evidence! · `play` · Fast · defeat AFTER

**EN**

> Fast. Play after you defeat an enemy. Discover 1 clue at your location.

```text
card "01522" {
  ability play:0 : play {
    play fast timed
    on seq.effect.defeat after

    when step.cause_source.controller == controller
    effects {
      seq.effect.discover_clue(
        amount: 1,
        investigator: controller,
        location: controller.location
      )
    }
  }
}
```

## 01552 Sneak Attack · `play` · Ask

**EN**

> Deal 2 damage to an exhausted enemy at your location.

```text
card "01552" {
  ability play:0 : play {
    effects {
      select picked_enemy from enemy at controller.location exhausted true
      seq.effect.deal(
        kind: damage,
        amount: 2,
        target: picked_enemy
      )
    }
  }
}
```

## 01526 Extra Ammunition · `play`

**EN**

> Place 3 ammo tokens on a [[Firearm]] asset controlled by an investigator at your location.

```text
card "01526" {
  ability play:0 : play {
    effects {
      select picked_firearm from asset traits ["Firearm"] controlled_by investigator at controller.location
      transfer_marker(
        kind: ammo,
        amount: 3,
        from: "$supply",
        to: picked_firearm
      )
    }
  }
}
```

## 01543 Cryptic Research · `play` · Fast

**EN**

> Fast. Play only during your turn. Choose an investigator at your location. That investigator draws 3 cards.

```text
card "01543" {
  ability play:0 : play {
    play fast
    when controller == active_investigator
    effects {
      select picked_investigator from investigator at controller.location
      seq.draw(amount: 3, investigator: picked_investigator)
    }
  }
}
```

## 01546 Pickpocketing · `reaction`

**EN**

> [reaction] After you evade an enemy, exhaust Pickpocketing: Draw 1 card.

```text
card "01546" {
  ability reaction:0 : reaction {
    on seq.effect.evade after

    when step.investigator == controller
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      seq.draw(amount: 1, investigator: controller)
    }
  }
}
```

## 01575 Rabbit's Foot · `reaction`

**EN**

> [reaction] After you fail a skill test, exhaust Rabbit's Foot: Draw 1 card.

```text
card "01575" {
  ability reaction:0 : reaction {
    on seq.skill_test step determine_success after

    when !success
      && performing == controller
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      seq.draw(amount: 1, investigator: controller)
    }
  }
}
```

## 01126 Southside · `action` · once/game

**EN**

> [action]: Draw 3 cards. (Limit once per game.)

```text
card "01126" {
  ability action:0 : action {
    limit once per game
    effects {
      seq.draw(amount: 3, investigator: triggerer)
    }
  }
}
```

## 01128 St. Mary's Hospital · `action` · once/game

**EN**

> [action]: Heal 3 damage. (Limit once per game.)

```text
card "01128" {
  ability action:0 : action {
    limit once per game
    effects {
      seq.effect.heal(
        kind: damage,
        amount: 3,
        target: triggerer
      )
    }
  }
}
```

## 01130 Downtown · `action` · Gain 3 · once/game

**EN**

> [action]: Gain 3 resources. (Limit once per game.)

```text
card "01130" {
  ability action:0 : action {
    limit once per game
    effects {
      seq.effect.gain_resource(amount: 3, investigator: triggerer)
    }
  }
}
```

## 01131 Downtown · `action` · Heal 3 horror · once/game

**EN**

> [action]: Heal 3 horror. (Limit once per game.)

```text
card "01131" {
  ability action:0 : action {
    limit once per game
    effects {
      seq.effect.heal(
        kind: horror,
        amount: 3,
        target: triggerer
      )
    }
  }
}
```

## 01113 Attic · `forced` · enter

**EN**

> **Forced** – After you enter the Attic: Take 1 horror.

```text
card "01113" {
  ability forced:0 : forced {
    on seq.effect.move after

    when step.subject_kind == investigator
      && step.destination == source.location
    effects {
      seq.effect.deal(
        kind: horror,
        amount: 1,
        target: subject
      )
    }
  }
}
```

## 01114 Cellar · `forced` · enter

**EN**

> **Forced** – After you enter the Cellar: Take 1 damage.

```text
card "01114" {
  ability forced:0 : forced {
    on seq.effect.move after

    when step.subject_kind == investigator
      && step.destination == source.location
    effects {
      seq.effect.deal(
        kind: damage,
        amount: 1,
        target: subject
      )
    }
  }
}
```

## 01551 Backstab · `play`

**EN**

> **Fight.** This attack uses [agility] instead of [combat]. This attack deals +2 damage.

```text
card "01551" {
  ability play:0 : play {
    action fight
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: agility,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            plan_kind: attack_damage,
            op: add,
            value: 2,
            apply_mode: consume_choose_one_leg
          )
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
      }
    }
  }
}
```

## 01579 "Look what I found!" · `play`

**EN**

> Fast. Play after you fail a skill test by 2 or less while investigating. Discover 2 clues in your location.

```text
card "01579" {
  ability play:0 : play {
    play fast timed
    on seq.skill_test step determine_success after

    when !success
      && test_kind == investigation
      && performing == controller
      && step.fail_by <= 2
    effects {
      seq.effect.discover_clue(
        amount: 2,
        investigator: controller,
        location: controller.location
      )
    }
  }
}
```

## 01597 Paranoia · `revelation`

**EN**

> **Revelation** - Discard all your resources.

```text
card "01597" {
  ability revelation:0 : revelation {
    effects {
      seq.effect.lose_resources(all: true, investigator: controller)
    }
  }
}
```

## 01523 Dodge · `play`

```text
card "01523" {
  ability play:0 : play {
    play fast timed
    on seq.enemy.attack would

    when step.target.location == controller.location
    effects {
      seq.interrupt.cancel(target_kind: sequence, sequence: current)
    }
  }
}
```

## 01565 Ward of Protection · `play` · **Then**

**EN**

> Fast. Play when you draw a non-weakness treachery card. Cancel that card's revelation effect. Then, take 1 horror.

```text
card "01565" {
  ability play:0 : play {
    play fast timed
    on seq.initiation when

    when step.ability_kind == revelation
      && step.investigator == controller
      && step.card.card_type == treachery
      && step.card.is_weakness == false
    effects {
      seq.interrupt.cancel(target_kind: revelation, card: step.card)
      then
      seq.effect.deal(
        kind: horror,
        amount: 1,
        target: controller
      )
    }
  }
}
```

## 01578 Cunning Distraction · `play`

**EN**

> **Evade.** Automatically evade all enemies at your location.

```text
card "01578" {
  ability play:0 : play {
    action evade
    effects {
      seq.effect.evade(
        mode: auto,
        enemy: card at controller.location,
        investigator: controller
      )
    }
  }
}
```

## 01166 Ancient Evils · `revelation` · **Then**

**EN**

> **Revelation** - Place 1 doom on the current agenda. This effect can cause the current agenda to advance.

```text
card "01166" {
  ability revelation:0 : revelation {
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
}
```

## 01162 Grasping Hands · `revelation`

**EN**

> **Revelation** - Test [agility] (3). For each point you fail by, take 1 damage.

```text
card "01162" {
  ability revelation:0 : revelation {
    effects {
      seq.skill_test(skill: agility, difficulty: 3) {
        in_st_7 {
          if !success {
            seq.effect.deal(
              kind: damage,
              amount: step.fail_by,
              target: triggerer
            )
          }
        }
      }
    }
  }
}
```

## 01163 Rotting Remains · `revelation`

**EN**

> **Revelation** - Test [willpower] (3). For each point you fail by, take 1 horror.

```text
card "01163" {
  ability revelation:0 : revelation {
    effects {
      seq.skill_test(skill: willpower, difficulty: 3) {
        in_st_7 {
          if !success {
            seq.effect.deal(
              kind: horror,
              amount: step.fail_by,
              target: triggerer
            )
          }
        }
      }
    }
  }
}
```

## 01155 Arkham Woods · `action`

**EN**

> [action]: Heal 1 damage or heal 1 horror. (Limit once per turn.)

```text
card "01155" {
  ability action:0 : action {
    limit once per turn
    effects {
      select heal_choice from options("damage", "horror")
      if heal_choice == "damage" {
        seq.effect.heal(
          kind: damage,
          amount: 1,
          target: triggerer
        )
      } else {
        seq.effect.heal(
          kind: horror,
          amount: 1,
          target: triggerer
        )
      }
    }
  }
}
```

## 01516 .45 Automatic · `action`

**EN**

> Uses (4 ammo). [action] Spend 1 ammo: **Fight.** You get +1 [combat] for this attack. This attack deals +1 damage.

```text
card "01516" {
  ability action:0 : action {
    action fight
    costs {
      transfer_marker(
        kind: ammo,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_combat,
            op: add,
            value: 1
          )
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            plan_kind: attack_damage,
            op: add,
            value: 1,
            apply_mode: consume_choose_one_leg
          )
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: ammo,
        amount: 4,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01586 Knife · `action`×2

**EN**

> [action]: **Fight.** You get +1 [combat] for this attack. [action] Discard Knife: **Fight.** You get +2 [combat] for this attack. This attack deals +1 damage.

```text
card "01586" {
  ability action:0 : action {
    action fight
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_combat,
            op: add,
            value: 1
          )
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
      }
    }
  }

  ability action:1 : action {
    action fight
    costs {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_combat,
            op: add,
            value: 2
          )
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            plan_kind: attack_damage,
            op: add,
            value: 1,
            apply_mode: consume_choose_one_leg
          )
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
      }
    }
  }
}
```

## 01587 Flashlight · `action`

**EN**

> Uses (3 supplies). [action] Spend 1 supply: **Investigate.** Your location gets -2 shroud for this investigation.

```text
card "01587" {
  ability action:0 : action {
    action investigate
    costs {
      transfer_marker(
        kind: supply,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      seq.skill_test(
        skill: intellect,
        test_kind: investigation,
        investigator: controller,
        location: controller.location
      ) {
        after_st_1 {
          register(
            bearer: controller.location,
            lifetime: duration,
            duration: this_skill_test,
            stat: shroud,
            op: sub,
            value: 2
          )
        }
        in_st_7 {
          if success {
            seq.effect.discover_clue(
              amount: 1,
              investigator: controller,
              location: controller.location
            )
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: supply,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01518 Beat Cop · `constant` + `free`

**EN**

> You get +1 [combat]. [fast] Discard Beat Cop: Deal 1 damage to an enemy at your location.

```text
card "01518" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: skill_combat,
        op: add,
        value: 1
      )
    }
  }

  ability free:0 : free {
    costs {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.effect.deal(
        kind: damage,
        amount: 1,
        target: picked_enemy
      )
    }
  }
}
```

## 01576 Stray Cat · `free`

**EN**

> [fast] Discard Stray Cat: Automatically evade a non-[[Elite]] enemy at your location.

```text
card "01576" {
  ability free:0 : free {
    costs {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
    effects {
      select picked_enemy from enemy at controller.location where !("Elite" in it.traits)
      seq.effect.evade(
        mode: auto,
        enemy: picked_enemy,
        investigator: controller
      )
    }
  }
}
```

## 01533 Dr. Milan Christopher · `constant` + `reaction`

**EN**

> You get +1 [intellect]. [reaction] After you successfully investigate: Gain 1 resource.

```text
card "01533" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: skill_intellect,
        op: add,
        value: 1
      )
    }
  }

  ability reaction:0 : reaction {
    on seq.skill_test step determine_success after

    when success
      && test_kind == investigation
      && performing == controller
    effects {
      seq.effect.gain_resource(amount: 1, investigator: controller)
    }
  }
}
```

## 01521 Guard Dog · `reaction`

**EN**

> [reaction] When an enemy attack deals damage to Guard Dog: Deal 1 damage to the attacking enemy.

```text
card "01521" {
  ability reaction:0 : reaction {
    on seq.effect.deal when

    when source in step.subjects
      && step.causing_flow == "seq.enemy.attack"
      && step.damage > 0
    effects {
      seq.effect.deal(
        kind: damage,
        amount: 1,
        target: causing(seq.enemy.attack, subject)
      )
    }
  }
}
```

## 01513 Dark Memory · `play` + `forced` · **Then** + **And**

**EN**

> Place 1 doom on the current agenda. This effect can cause the current agenda to advance. **Forced** - If Dark Memory is in your hand at the end of your turn, reveal it and take 2 horror.

```text
card "01513" {
  ability play:0 : play {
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

  ability forced:0 : forced {
    zone hand
    on seq.investigation step turn_ends if

    when source in hand
      && controller == active_investigator
    effects {
      set_face(card: source, face: faceup)
      and
      seq.effect.deal(
        kind: horror,
        amount: 2,
        target: controller
      )
    }
  }
}
```

## 01683 First Aid · `action`

**EN**

> Uses (4 supplies). If First Aid has no supplies, discard it. [action] Spend 1 supply: Heal 1 damage and 1 horror from an investigator or [[Ally]] asset in your location.

```text
card "01683" {
  ability action:0 : action {
    costs {
      transfer_marker(
        kind: supply,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select heal_target from (investigator at controller.location) | (asset at controller.location traits ["Ally"])
      seq.effect.heal(
        kind: damage,
        amount: 1,
        target: heal_target
      )
      and
      seq.effect.heal(
        kind: horror,
        amount: 1,
        target: heal_target
      )
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: supply,
        amount: 4,
        from: "$supply",
        to: source
      )
    }
  }

  ability constant:discard_if_empty : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: discard_if_zero_token,
        token: supply
      )
    }
  }
}
```

## 01684 "I've had worse…" · `play`

**EN**

> Fast. Play when you are dealt damage and/or horror. Cancel up to 5 damage and/or horror just dealt to you. Then, gain that many resources.

```text
card "01684" {
  ability play:0 : play {
    play fast timed
    on seq.effect.deal when

    when step.target == controller
    effects {
      select assign up_to 5 cancel_shares from amount_leg in step.legs controlled_by controller
      seq.interrupt.cancel(
        target_kind: damage_horror,
        amount_plan: cancel_shares,
        bind_cancelled: cancelled_amount
      )
      then
      seq.effect.gain_resource(amount_plan: cancelled_amount, investigator: controller)
    }
  }
}
```

## 01685 Seeking Answers · `play`

**EN**

> <b>Investigate.</b> If you succeed, instead of discovering a clue at your location, discover 2 total clues from among your location and connecting locations.

```text
card "01685" {
  ability play:0 : play {
    action investigate
    effects {
      seq.skill_test(
        skill: intellect,
        investigator: controller,
        test_kind: investigation,
        location: controller.location
      ) {
        in_st_7 {
          if success {
            select assign 2 clue_shares from controller.location | (location distance_to(controller.location) == 1)
            seq.replace.instead(target_kind: default_discover_clue) {
              seq.effect.discover_clue(
                amount_plan: clue_shares,
                investigator: controller
              )
            }
          }
        }
      }
    }
  }
}
```

## 01687 Lockpicks · `action`

**EN**

> Uses (3 supplies). If Lockpicks has no supplies, discard it. [action] Exhaust Lockpicks: <b>Investigate.</b> Add your [agility] value to your skill value for this investigation. If you do not succeed by at least 2, remove 1 supply from Lockpicks.

```text
card "01687" {
  ability action:0 : action {
    action investigate
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      seq.skill_test(
        skill: intellect,
        investigator: controller,
        test_kind: investigation,
        location: controller.location
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_value,
            op: add,
            value: controller.agility
          )
        }
        after_st_6 {
          if !(step.succeed_by >= 2) {
            transfer_marker(
              kind: supply,
              amount: 1,
              from: source,
              to: "$supply"
            )
          }
        }
        in_st_7 {
          if success {
            seq.effect.discover_clue(
              amount: 1,
              investigator: controller,
              location: controller.location
            )
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: supply,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }

  ability constant:discard_if_empty : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: discard_if_zero_token,
        token: supply
      )
    }
  }
}
```

## 01688 .41 Derringer · `action`

**EN**

> Uses (3 ammo). [action] Spend 1 ammo: <b>Fight.</b> You get +2 [combat] for this attack. If you succeed by 1 or more, this attack deals +1 damage. Once per turn, if you succeed by 3 or more, you may take an additional action this turn.

```text
card "01688" {
  ability action:0 : action {
    action fight
    costs {
      transfer_marker(
        kind: ammo,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        investigator: controller,
        test_kind: attack,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_combat,
            op: add,
            value: 2
          )
        }
        in_st_7 {
          if success {
            if step.succeed_by >= 1 {
              register(
                bearer: controller,
                lifetime: duration,
                duration: this_skill_test,
                plan_kind: attack_damage,
                op: add,
                value: 1,
                apply_mode: consume_choose_one_leg
              )
            }
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
            if step.succeed_by >= 3 {
              select extra_action_choice from options("take", "skip")
              if extra_action_choice == "take" {
                transfer_marker(
                  kind: action,
                  amount: 1,
                  from: "$supply",
                  to: controller
                )
              }
            }
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: ammo,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01689 Rite of Seeking · `action`

**EN**

> Uses (3 charges). [action] Spend 1 charge: <b>Investigate.</b> Investigate using [willpower] instead of [intellect]. You get +2 [willpower] for this test. If you succeed you discover 1 additional clue at this location. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this test, after this test resolves lose all remaining actions and immediately end your turn.

```text
card "01689" {
  ability action:0 : action {
    action investigate
    costs {
      transfer_marker(
        kind: charge,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      seq.skill_test(
        skill: willpower,
        investigator: controller,
        test_kind: investigation,
        location: controller.location
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_willpower,
            op: add,
            value: 2
          )
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            plan_kind: discover_clue_amount,
            op: add,
            value: 1
          )
        }
        in_st_7 {
          if success {
            seq.effect.discover_clue(
              amount: 1,
              investigator: controller,
              location: controller.location
            )
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: charge,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01691 Aquinnah · `reaction`

**EN**

> [reaction] When an enemy attacks you, exhaust Aquinnah and deal 1 horror to her: Deal that enemy's damage to any enemy at your location, instead. (You still take horror dealt by the attack.)

```text
card "01691" {
  ability reaction:0 : reaction {
    on seq.enemy.attack when

    when step.target == controller
    costs {
      seq.effect.exhaust(card: source)
      seq.effect.deal(
        kind: horror,
        amount: 1,
        target: source
      )
    }
    effects {
      select divert_enemy from enemy at controller.location
      seq.replace.instead(target_kind: attack_damage, sequence: current) {
        seq.effect.deal(
          kind: damage,
          amount: step.attack_damage,
          target: divert_enemy
        )
      }
    }
  }
}
```

## 01692 Eucatastrophe · `play`

**EN**

> Fast. Play when you reveal a chaos token that would reduce your skill value to 0 during a skill test (including the [auto_fail] token). Cancel that token and treat it as an [elder_sign] token, instead.

```text
card "01692" {
  ability play:0 : play {
    play fast timed
    on seq.chaos.reveal when

    when performing == controller
      && (step.token_kind == auto_fail
      || step.modified_skill_value <= 0)
    effects {
      seq.interrupt.cancel(
        target_kind: chaos_token,
        token: subject,
        treat_as: elder_sign
      )
    }
  }
}
```

## 01694 Charisma · grant

**EN**

> Permanent. You have 1 additional ally slot.

Permanent 额外 ally slot = Grant mount（characteristic / slot）；**无** AbilitySpecIr。≠ Constant *You get +N [skill]*（01518 = `ability_kind: constant`）。

## 01695 Relic Hunter · grant

**EN**

> Permanent. You have 1 additional accessory slot.

Permanent 额外 accessory slot = Grant mount；**无** AbilitySpecIr。

## 01115 Parlor · `action` · torch

**EN**

> [action]: <b>Resign.</b> "This is too much for me!" You run out the front door, fleeing in panic. While Lita Chantler is not controlled by a player, she gains: "[action]: <b>Parley.</b> Test [intellect] (4). If you succeed, take control of Lita Chantler." The entrance to the Parlor is blocked by a darkly glowing unfathomable barrier. You cannot move into the Parlor.

```text
card "01115" {
  ability constant:0 : constant {
    when !source.revealed
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        restriction: forbid_move_into
      )
    }
  }

  ability action:0 : action {
    action resign
    effects {
      seq.investigator.eliminate(investigator: triggerer, reason: resign)
    }
  }

  ability action:1 : action {
    action parley
    when source.revealed
      && !exists((card "01117").controller)
      && (card "01117").location == triggerer.location
    effects {
      seq.skill_test(
        skill: intellect,
        difficulty: 4,
        investigator: triggerer
      ) {
        in_st_7 {
          if success {
            register(
              bearer: card "01117",
              lifetime: while_in_play,
              stat: controller,
              op: set,
              value: triggerer
            )
          }
        }
      }
    }
  }
}
```

## 01121a Predator or Prey? · `action` · arkham

**EN**

> [action]: <b>Resign.</b> You don't want to risk taking too long, so you head to safety with the information you've gathered.

```text
card "01121a" {
  ability action:0 : action {
    action resign
    effects {
      seq.investigator.eliminate(investigator: triggerer, reason: resign)
    }
  }

  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      set_face(card: source, face: b)
      then
      seq.encounter.spawn(enemy: source, investigator: lead_investigator)
    }
  }
}
```

## 01122 Time Is Running Short · `action` · arkham

**EN**

> [action]: <b>Resign.</b> You don't want to risk taking too long, so you head to safety with the information you've gathered. <b>(→R2)</b>

```text
card "01122" {
  ability action:0 : action {
    action resign
    effects {
      seq.investigator.eliminate(investigator: triggerer, reason: resign)
    }
  }

  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      seq.scenario.resolution(resolution: "R2")
    }
  }
}
```

## 01124 Your House · `forced` + `action` · arkham

**EN**

> <b>Forced</b> - When the Ghoul Priest spawns: Spawn it here instead of at its normal location. [action]: Draw 1 card and gain 1 resource. (Limit once per turn.)

这次生成覆盖印刷指示：食尸鬼祭司落到本地点。

```text
card "01124" {
  ability forced:1 : forced {
    on seq.encounter.spawn when

    when subject.card_code == "01116"
    effects {
      let spawn_legal = source.location
      register(
        divert: spawn_override,
        lifetime: while_in_play,
        bearer: subject,
        spawn_legal: spawn_legal
      )
    }
  }

  ability action:0 : action {
    limit once per turn
    effects {
      seq.draw(amount: 1, investigator: triggerer)
      and
      seq.effect.gain_resource(amount: 1, investigator: triggerer)
    }
  }
}
```

## 01133 Graveyard · `forced` · arkham

**EN**

> <b>Forced</b> - After you enter the Graveyard: Test [willpower] (3). If you fail, you must either take 2 horror or move to Rivertown.

```text
card "01133" {
  ability forced:0 : forced {
    on seq.effect.move after

    when step.subject_kind == investigator
      && step.destination == source.location
    effects {
      seq.skill_test(
        skill: willpower,
        difficulty: 3,
        investigator: subject
      ) {
        in_st_7 {
          if !success {
            select fail_choice from options("horror", "rivertown")
            if fail_choice == "horror" {
              seq.effect.deal(
                kind: horror,
                amount: 2,
                target: performing
              )
            } else {
              seq.effect.move(
                move_kind: move_to,
                subject: performing,
                destination: "01125"
              )
            }
          }
        }
      }
    }
  }
}
```

## 01134 Northside · `action` · arkham

**EN**

> [action] Spend 5 resources: Gain 2 clues from the token pool. (Group limit once per game.)

```text
card "01134" {
  ability action:0 : action {
    limit group once per game
    costs {
      seq.effect.lose_resources(amount: 5, investigator: triggerer)
    }
    effects {
      transfer_marker(
        kind: clue,
        amount: 2,
        from: "$supply",
        to: triggerer
      )
    }
  }
}
```

## 01135 Hunting Shadow · `revelation` · arkham

**EN**

> Peril. <b>Revelation</b> - You must either (choose one): Spend 1 clue or take 2 damage.

```text
card "01135" {
  ability revelation:0 : revelation {
    effects {
      if triggerer.clues >= 1 {
        select shadow_choice from options("spend_clue", "take_damage")
        if shadow_choice == "spend_clue" {
          transfer_marker(
            kind: clue,
            amount: 1,
            from: triggerer,
            to: "$supply"
          )
        } else {
          seq.effect.deal(
            kind: damage,
            amount: 2,
            target: triggerer
          )
        }
      } else {
        seq.effect.deal(
          kind: damage,
          amount: 2,
          target: triggerer
        )
      }
    }
  }
}
```

## 01136 False Lead · `revelation` · arkham

**EN**

> <b>Revelation</b> - If you have no clues, False Lead gains surge. If you have 1 or more clues, test [intellect] (4). For each point you fail by, place 1 of your clues on your location.

```text
card "01136" {
  ability revelation:0 : revelation {
    effects {
      if triggerer.clues == 0 {
        register(
          bearer: source,
          lifetime: duration,
          duration: this_revelation,
          keyword: surge
        )
      } else {
        seq.skill_test(skill: intellect, difficulty: 4) {
          in_st_7 {
            if !success {
              transfer_marker(
                kind: clue,
                amount: step.fail_by,
                from: triggerer,
                to: triggerer.location
              )
            }
          }
        }
      }
    }
  }
}
```

## 01149 Main Path · `action` · tentacles

**EN**

> The Main Path is connected to each other [[Woods]] location. [action]: <b>Resign.</b> "There's nothing we can do to stop them!" You flee from the woods, leaving Arkham to its grisly fate.

```text
card "01149" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: connect_locations,
        target: location in play traits ["Woods"] except source
      )
    }
  }

  ability action:0 : action {
    action resign
    effects {
      seq.investigator.eliminate(investigator: triggerer, reason: resign)
    }
  }
}
```

## 01150 Arkham Woods · `forced` · tentacles

**EN**

> <b>Forced</b> - After you enter this location: Test [willpower] (4). If you fail, take 1 damage and 1 horror.

```text
card "01150" {
  ability forced:0 : forced {
    on seq.effect.move after

    when step.subject_kind == investigator
      && step.destination == source.location
    effects {
      seq.skill_test(
        skill: willpower,
        difficulty: 4,
        investigator: subject
      ) {
        in_st_7 {
          if !success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: performing
            )
            and
            seq.effect.deal(
              kind: horror,
              amount: 1,
              target: performing
            )
          }
        }
      }
    }
  }
}
```

## 01116 · grant

**关键词挂载**：Hunter · Retaliate · Prey: Highest [combat]

## 01118 Flesh-Eater · `instruction`

**EN**

> <b>Spawn</b> - Attic.

生成指示是指令，自己不开时点。本条在生成 when 挂改道：合法地点是阁楼。框架生成读取该改道，不再走默认威胁区。

```text
card "01118" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = location "01113" revealed true
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }
}
```

## 01119 Icy Ghoul · `instruction`

**EN**

> <b>Spawn</b> - Cellar.

生成指示是指令，自己不开时点。本条在生成 when 挂改道：合法地点是地窖。框架生成读取该改道，不再走默认威胁区。

```text
card "01119" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = location "01114" revealed true
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }
}
```

## 01159 / 01161 · grant

**关键词挂载**：Hunter

## 01524 Dynamite Blast · `play` · **And**

**EN**

> Choose either your location or a connecting location. Deal 3 damage to each enemy and to each investigator at the chosen location.

```text
card "01524" {
  ability play:0 : play {
    effects {
      select picked_location from controller.location | (location distance_to(controller.location) == 1)
      seq.effect.deal(
        kind: damage,
        amount: 3,
        target: enemy at picked_location
      )
      and
      seq.effect.deal(
        kind: damage,
        amount: 3,
        target: investigator at picked_location
      )
    }
  }
}
```

## 01580 Lucky! · `play` · Fast · ST.6 WOULD

**EN**

> Fast. Play when you would fail a skill test. Get +2 to your skill value for that test.

```text
card "01580" {
  ability play:0 : play {
    play fast timed
    on seq.skill_test step determine_success would

    when !success
      && performing == controller
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: 2
      )
    }
  }
}
```

## 01584 Lucky!↑ · `play` · Fast · ST.6 WOULD

**EN**

> Fast. Play when you would fail a skill test. Get +2 to your skill value for that test. Draw 1 card.

```text
card "01584" {
  ability play:0 : play {
    play fast timed
    on seq.skill_test step determine_success would

    when !success
      && performing == controller
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: 2
      )
      seq.draw(amount: 1, investigator: controller)
    }
  }
}
```

## 01583 Close Call · `play` · Fast · evade AFTER

**EN**

> Fast. Play after a non-weakness, non-[[Elite]] enemy at your location is evaded. Shuffle that enemy into the encounter deck.

```text
card "01583" {
  ability play:0 : play {
    play fast timed
    on seq.effect.evade after

    when subject.location == controller.location
      && subject.is_weakness == false
      && !("Elite" in subject.traits)
    effects {
      seq.effect.shuffle(
        region: encounter_deck,
        from: subject
      )
    }
  }
}
```

## 01137 "Wolf-Man" Drew · `instruction` + `forced` · arkham

**EN**

> <b>Spawn</b> - Downtown. <b>Forced</b> - When "Wolf-Man" Drew attacks: Heal 1 damage from him.

生成指示是指令。本条挂改道：合法地点是 Downtown 的两份地点。

```text
card "01137" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = (location "01130" | location "01131") where it.revealed
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }

  ability forced:0 : forced {
    on seq.enemy.attack when

    when subject == source
    effects {
      seq.effect.heal(
        kind: damage,
        amount: 1,
        target: source
      )
    }
  }
}
```

## 01139 Peter Warren · `instruction` + `action` · Parley · arkham

**EN**

> <b>Spawn</b> - Miskatonic University. [action] Spend 2 clues: <b>Parley.</b> Add Peter Warren to the victory display.

生成指示是指令。本条挂改道：合法地点是米斯卡塔尼克大学。

```text
card "01139" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = location "01129" revealed true
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }

  ability action:0 : action {
    action parley
    costs {
      transfer_marker(
        kind: clue,
        amount: 2,
        from: triggerer,
        to: "$supply"
      )
    }
    effects {
      move_card(card: source, to: victory_display)
    }
  }
}
```

## 01140 Victoria Devereux · `instruction` + `action` · Parley · arkham

**EN**

> <b>Spawn</b> - Northside. [action] Spend 5 resources: <b>Parley.</b> Add Victoria Devereux to the victory display.

生成指示是指令。本条挂改道：合法地点是北区。

```text
card "01140" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = location "01134" revealed true
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }

  ability action:0 : action {
    action parley
    costs {
      transfer_marker(
        kind: resource,
        amount: 5,
        from: triggerer,
        to: "$supply"
      )
    }
    effects {
      move_card(card: source, to: victory_display)
    }
  }
}
```

## 01141 Ruth Turner · `instruction` + `forced` · arkham

**EN**

> <b>Spawn</b> - St. Mary's Hospital. <b>Forced</b> - After Ruth Turner is evaded: Add her to the victory display.

生成指示是指令。本条挂改道：合法地点是圣玛丽医院。

```text
card "01141" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = location "01128" revealed true
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }

  ability forced:0 : forced {
    on seq.effect.evade after

    when subject == source
    effects {
      move_card(card: source, to: victory_display)
    }
  }
}
```

## 01169 Acolyte · `instruction` + `forced` · pentagram

**EN**

> <b>Spawn</b> - Any empty location. <b>Forced</b> - After Acolyte enters play: Place 1 doom on it.

生成指示是指令。本条挂改道：合法地点是任一空地点。

```text
card "01169" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = location where it.revealed && !exists(investigator at it)
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }

  ability forced:0 : forced {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: doom,
        amount: 1,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01180 Goat Spawn · `forced` · agents_of_shub

**EN**

> Hunter. Retaliate. <b>Forced</b> - When Goat Spawn is defeated: Each investigator at this location takes 1 horror.

```text
card "01180" {
  ability forced:0 : forced {
    on seq.effect.defeat when

    when subject == source
    effects {
      seq.effect.deal(
        kind: horror,
        amount: 1,
        target: investigator at source.location
      )
    }
  }
}
```

## 01181 Young Deep One · `forced` · agents_of_cthulhu

**EN**

> <b>Prey</b> - Lowest [combat]. Hunter. <b>Forced</b> - After Young Deep One engages you: Take 1 horror.

```text
card "01181" {
  ability forced:0 : forced {
    on seq.engage after

    when subject == source
    effects {
      seq.effect.deal(
        kind: horror,
        amount: 1,
        target: step.target
      )
    }
  }
}
```

## 01151 Arkham Woods · `forced` · tentacles

**EN**

> <b>Forced</b> - When you move out of this location: Test [intellect] (3). If you fail, cancel the effects of the move.

```text
card "01151" {
  ability forced:0 : forced {
    on seq.effect.move when

    when step.subject_kind == investigator
      && step.origin == source.location
    effects {
      seq.skill_test(
        skill: intellect,
        difficulty: 3,
        investigator: subject
      ) {
        in_st_7 {
          if !success {
            seq.interrupt.cancel(target_kind: sequence, sequence: current)
          }
        }
      }
    }
  }
}
```

## 01559 Holy Rosary · `constant`

**EN**

> You get +1 [willpower].

```text
card "01559" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: skill_willpower,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01517 Physical Training · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test. [fast] Spend 1 resource: You get +1 [combat] for this skill test.

```text
card "01517" {
  ability free:0 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_willpower,
        op: add,
        value: 1
      )
    }
  }

  ability free:1 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_combat,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01534 Hyperawareness · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [intellect] for this skill test. [fast] Spend 1 resource: You get +1 [agility] for this skill test.

```text
card "01534" {
  ability free:0 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_intellect,
        op: add,
        value: 1
      )
    }
  }

  ability free:1 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_agility,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01549 Hard Knocks · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [combat] for this skill test. [fast] Spend 1 resource: You get +1 [agility] for this skill test.

```text
card "01549" {
  ability free:0 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_combat,
        op: add,
        value: 1
      )
    }
  }

  ability free:1 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_agility,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01562 Arcane Studies · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test. [fast] Spend 1 resource: You get +1 [intellect] for this skill test.

```text
card "01562" {
  ability free:0 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_willpower,
        op: add,
        value: 1
      )
    }
  }

  ability free:1 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_intellect,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01577 Dig Deep · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test. [fast] Spend 1 resource: You get +1 [agility] for this skill test.

```text
card "01577" {
  ability free:0 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_willpower,
        op: add,
        value: 1
      )
    }
  }

  ability free:1 : free {
    costs {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_agility,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01528 Beat Cop↑ · `constant` + `free`

**EN**

> You get +1 [combat]. [fast] Exhaust Beat Cop and deal 1 damage to it: Deal 1 damage to an enemy at your location.

```text
card "01528" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: skill_combat,
        op: add,
        value: 1
      )
    }
  }

  ability free:0 : free {
    costs {
      seq.effect.exhaust(card: source)
      seq.effect.deal(
        kind: damage,
        amount: 1,
        target: source
      )
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.effect.deal(
        kind: damage,
        amount: 1,
        target: picked_enemy
      )
    }
  }
}
```

## 01519 First Aid · `action`

**EN**

> Uses (3 supplies). If First Aid has no supplies, discard it. [action] Spend 1 supply: Heal 1 damage or horror from an investigator at your location.

```text
card "01519" {
  ability action:0 : action {
    costs {
      transfer_marker(
        kind: supply,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select picked_investigator from investigator at controller.location
      select heal_choice from options("damage", "horror")
      if heal_choice == "damage" {
        seq.effect.heal(
          kind: damage,
          amount: 1,
          target: picked_investigator
        )
      } else {
        seq.effect.heal(
          kind: horror,
          amount: 1,
          target: picked_investigator
        )
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: supply,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }

  ability constant:discard_if_empty : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: discard_if_zero_token,
        token: supply
      )
    }
  }
}
```

## 01530 Magnifying Glass · `constant`

**EN**

> Fast. You get +1 [intellect] while investigating.

```text
card "01530" {
  ability constant:0 : constant {
    when test_kind == investigation
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: skill_intellect,
        op: add,
        value: 1
      )
    }
  }

  ability play:0 : play {
    play fast
    effects {
      empty
    }
  }
}
```

## 01540 Magnifying Glass↑ · `constant` + `free`

**EN**

> Fast. You get +1 [intellect] while investigating. [fast] If there are no clues on your location: Return Magnifying Glass to your hand.

```text
card "01540" {
  ability play:0 : play {
    play fast
    when controller == active_investigator
    effects {
      pass
    }
  }

  ability constant:0 : constant {
    when test_kind == investigation
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: skill_intellect,
        op: add,
        value: 1
      )
    }
  }

  ability free:0 : free {
    when controller.location.clues == 0
    effects {
      seq.enter_hand(card: source, investigator: controller)
    }
  }
}
```

## 01544 Switchblade · `action` · Fight

**EN**

> Fast. [action]: <b>Fight.</b> If you succeed by 2 or more, this attack deals +1 damage.

```text
card "01544" {
  ability action:0 : action {
    action fight
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        in_st_7 {
          if success {
            if step.succeed_by >= 2 {
              register(
                bearer: controller,
                lifetime: duration,
                duration: this_skill_test,
                plan_kind: attack_damage,
                op: add,
                value: 1,
                apply_mode: consume_choose_one_leg
              )
            }
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
      }
    }
  }

  ability play:0 : play {
    play fast
    effects {
      empty
    }
  }
}
```

## 01547 .41 Derringer · `action` · Fight

**EN**

> Uses (3 ammo). [action] Spend 1 ammo: <b>Fight.</b> You get +2 [combat] for this attack. If you succeed by 2 or more, this attack deals +1 damage.

```text
card "01547" {
  ability action:0 : action {
    action fight
    costs {
      transfer_marker(
        kind: ammo,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_combat,
            op: add,
            value: 2
          )
        }
        in_st_7 {
          if success {
            if step.succeed_by >= 2 {
              register(
                bearer: controller,
                lifetime: duration,
                duration: this_skill_test,
                plan_kind: attack_damage,
                op: add,
                value: 1,
                apply_mode: consume_choose_one_leg
              )
            }
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: ammo,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01545 Burglary · `action` · Investigate

**EN**

> [action] Exhaust Burglary: <b>Investigate.</b> If you succeed, instead of discovering clues, gain 3 resources.

```text
card "01545" {
  ability action:0 : action {
    action investigate
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      seq.skill_test(
        skill: intellect,
        test_kind: investigation,
        investigator: controller,
        location: controller.location
      ) {
        in_st_7 {
          if success {
            seq.replace.instead(target_kind: default_discover_clue) {
              seq.effect.gain_resource(
                amount: 3,
                investigator: controller
              )
            }
          }
        }
      }
    }
  }
}
```

## 01582 Aquinnah · `reaction` · attack WOULD

**EN**

> [reaction] When an enemy attacks you, exhaust Aquinnah and deal 1 horror to her: Deal that enemy's damage to another enemy at your location, instead. (You still take horror dealt by the attack.)

```text
card "01582" {
  ability reaction:0 : reaction {
    on seq.enemy.attack when

    when step.target == controller
    costs {
      seq.effect.exhaust(card: source)
      seq.effect.deal(
        kind: horror,
        amount: 1,
        target: source
      )
    }
    effects {
      select divert_enemy from (enemy at controller.location) \ subject
      seq.replace.instead(target_kind: attack_damage, sequence: current) {
        seq.effect.deal(
          kind: damage,
          amount: step.attack_damage,
          target: divert_enemy
        )
      }
    }
  }
}
```

## 01527 Police Badge · `constant` + `free`

**EN**

> You get +1 [willpower]. [fast] While an investigator at your location is taking his or her turn, discard Police Badge: That investigator may take 2 additional actions this turn.

```text
card "01527" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: skill_willpower,
        op: add,
        value: 1
      )
    }
  }

  ability free:0 : free {
    when active_investigator.location == controller.location
    costs {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
    effects {
      transfer_marker(
        kind: action,
        amount: 2,
        from: "$supply",
        to: active_investigator
      )
    }
  }
}
```

## 01535 Medical Texts · `action`

**EN**

> [action]: Choose an investigator at your location and test [intellect] (2). If you succeed, heal 1 damage from that investigator. If you fail, deal 1 damage to that investigator.

```text
card "01535" {
  ability action:0 : action {
    effects {
      select picked_investigator from investigator at controller.location
      seq.skill_test(
        skill: intellect,
        difficulty: 2,
        investigator: controller
      ) {
        in_st_7 {
          if success {
            seq.effect.heal(
              kind: damage,
              amount: 1,
              target: picked_investigator
            )
          } else {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_investigator
            )
          }
        }
      }
    }
  }
}
```

## 01558 Forbidden Knowledge · `free`

**EN**

> Uses (4 secrets). If Forbidden Knowledge has no secrets, discard it. [fast] Exhaust Forbidden Knowledge and take 1 horror: Move 1 secret from Forbidden Knowledge to your resource pool, as a resource.

```text
card "01558" {
  ability free:0 : free {
    costs {
      seq.effect.exhaust(card: source)
      seq.effect.deal(
        kind: horror,
        amount: 1,
        target: controller
      )
    }
    effects {
      transfer_marker(
        kind: secret,
        amount: 1,
        from: source,
        to: "$supply"
      )
      then
      seq.effect.gain_resource(amount: 1, investigator: controller)
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: secret,
        amount: 4,
        from: "$supply",
        to: source
      )
    }
  }

  ability constant:discard_if_empty : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: discard_if_zero_token,
        token: secret
      )
    }
  }
}
```

## 01573 Scavenging · `reaction` · ST.6 AFTER

**EN**

> [reaction] After you successfully investigate by 2 or more, exhaust Scavenging: Choose an [[Item]] card in your discard pile and add it to your hand.

```text
card "01573" {
  ability reaction:0 : reaction {
    on seq.skill_test step determine_success after

    when success
      && test_kind == investigation
      && step.succeed_by >= 2
      && performing == controller
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      select picked_item from card in controller.discard traits ["Item"]
      seq.enter_hand(card: picked_item, investigator: controller)
    }
  }
}
```

## 01601 Mob Enforcer · `action` · Parley

**EN**

> <b>Prey</b> - Bearer only. Hunter. [action] Spend 4 resources: <b>Parley.</b> Discard Mob Enforcer.

```text
card "01601" {
  ability action:0 : action {
    action parley
    costs {
      transfer_marker(
        kind: resource,
        amount: 4,
        from: triggerer,
        to: "$supply"
      )
    }
    effects {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
  }
}
```

## 01602 Silver Twilight Acolyte · `forced`

**EN**

> <b>Prey</b> - Bearer only. Hunter. <b>Forced</b> - After Silver Twilight Acolyte attacks: Place 1 doom on the current agenda.

```text
card "01602" {
  ability forced:0 : forced {
    on seq.enemy.attack after

    when subject == source
    effects {
      transfer_marker(
        kind: doom,
        amount: 1,
        from: "$supply",
        to: current_agenda
      )
    }
  }
}
```

## 01525 Vicious Blow · `skill` · ST.7

**EN**

> If this skill test is successful during an attack, that attack deals +1 damage.

```text
card "01525" {
  ability skill:0 : skill {
    on seq.skill_test step apply_results resolve

    when success
      && test_kind == attack
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        plan_kind: attack_damage,
        op: add,
        value: 1,
        apply_mode: consume_choose_one_leg
      )
    }
  }
}
```

## 01539 Deduction · `skill` · ST.7

**EN**

> If this skill test is successful while investigating a location, discover 1 additional clue at that location.

```text
card "01539" {
  ability skill:0 : skill {
    on seq.skill_test step apply_results resolve

    when success
      && test_kind == investigation
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        plan_kind: discover_clue_amount,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01553 Opportunist · `skill` · ST.8 WOULD

**EN**

> Commit only to a skill test you are performing. If you succeed by 3 or more, return Opportunist to your hand after this test instead of discarding it.

```text
card "01553" {
  ability skill:0 : skill {
    on seq.skill_test step end after

    when step.succeed_by >= 3
      && performing == controller
    effects {
      seq.replace.instead(target_kind: skill_discard) {
        move_card(
          card: source,
          to: controller.hand
        )
      }
    }
  }

  ability constant:commit_only : constant {
    zone hand
    effects {
      register(
        bearer: source,
        lifetime: while_in_hand,
        rule: commit_only_own_test
      )
    }
  }
}
```

## 01567 Fearless · `skill` · ST.7

**EN**

> If this skill test is successful, heal 1 horror.

```text
card "01567" {
  ability skill:0 : skill {
    on seq.skill_test step apply_results resolve

    when success
    effects {
      seq.effect.heal(
        kind: horror,
        amount: 1,
        target: controller
      )
    }
  }
}
```

## 01581 Survival Instinct · `skill` · ST.7 · **And**

**EN**

> If this skill test is successful during an evasion attempt, the evading investigator may immediately disengage from each other enemy engaged with him or her, and may move to a connecting location.

```text
card "01581" {
  ability skill:0 : skill {
    on seq.skill_test step apply_results resolve

    when success
      && test_kind == evasion_attempt
    effects {
      {
        select disengage_choice from options("disengage", "skip")
        if disengage_choice == "disengage" {
          unregister(
            stat: engagement,
            lifetime: while_engaged,
            investigator: performing,
            scope: each_other_engaged
          )
        }
      }
      and {
        select optional picked_location from location distance_to(performing.location) == 1
        if exists(picked_location) {
          seq.effect.move(
            move_kind: move,
            subject_kind: investigator,
            subject: performing,
            destination: picked_location
          )
        }
      }
    }
  }
}
```

## 01589 Guts · `skill` · ST.7

**EN**

> Max 1 committed per skill test. If this test is successful, draw 1 card.

```text
card "01589" {
  ability skill:0 : skill {
    on seq.skill_test step apply_results resolve

    when success
    effects {
      seq.draw(amount: 1, investigator: controller)
    }
  }

  ability constant:max_committed : constant {
    zone hand
    effects {
      register(
        bearer: source,
        lifetime: while_in_hand,
        rule: max_committed_per_test,
        max: 1
      )
    }
  }
}
```

## 01590 Perception · `skill` · ST.7

**EN**

> Max 1 committed per skill test. If this test is successful, draw 1 card.

```text
card "01590" {
  ability skill:0 : skill {
    on seq.skill_test step apply_results resolve

    when success
    effects {
      seq.draw(amount: 1, investigator: controller)
    }
  }

  ability constant:max_committed : constant {
    zone hand
    effects {
      register(
        bearer: source,
        lifetime: while_in_hand,
        rule: max_committed_per_test,
        max: 1
      )
    }
  }
}
```

## 01591 Overpower · `skill` · ST.7

**EN**

> Max 1 committed per skill test. If this test is successful, draw 1 card.

```text
card "01591" {
  ability skill:0 : skill {
    on seq.skill_test step apply_results resolve

    when success
    effects {
      seq.draw(amount: 1, investigator: controller)
    }
  }

  ability constant:max_committed : constant {
    zone hand
    effects {
      register(
        bearer: source,
        lifetime: while_in_hand,
        rule: max_committed_per_test,
        max: 1
      )
    }
  }
}
```

## 01592 Manual Dexterity · `skill` · ST.7

**EN**

> Max 1 committed per skill test. If this test is successful, draw 1 card.

```text
card "01592" {
  ability skill:0 : skill {
    on seq.skill_test step apply_results resolve

    when success
    effects {
      seq.draw(amount: 1, investigator: controller)
    }
  }

  ability constant:max_committed : constant {
    zone hand
    effects {
      register(
        bearer: source,
        lifetime: while_in_hand,
        rule: max_committed_per_test,
        max: 1
      )
    }
  }
}
```

## 01501 Roland Banks · `reaction` + `elder_sign`

**EN**

> [reaction] After you defeat an enemy: Discover 1 clue at your location. (Limit once per round.) [elder_sign] effect: +1 for each clue on your location.

```text
card "01501" {
  ability reaction:0 : reaction {
    on seq.effect.defeat after

    when step.cause_source.controller == controller
    limit once per round
    effects {
      seq.effect.discover_clue(
        amount: 1,
        investigator: controller,
        location: controller.location
      )
    }
  }

  ability elder_sign:0 : forced {
    on seq.skill_test step apply_symbols resolve

    when performing == controller
      && step.token_kind == elder_sign
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: controller.location.clues
      )
    }
  }
}
```

## 01502 Daisy Walker · `constant` + `elder_sign`

**EN**

> You may take an additional action during your turn, which can only be used on [[Tome]] [action] abilities. [elder_sign] effect: +0. If you succeed, draw 1 card for each [[Tome]] you control.

```text
card "01502" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: additional_action,
        op: add,
        value: 1,
        restrict_trait: "Tome"
      )
    }
  }

  ability elder_sign:0 : forced {
    on seq.skill_test step apply_symbols resolve

    when performing == controller
      && step.token_kind == elder_sign
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: 0
      )
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        listener_fire: {
          flow_id: seq.skill_test,
          step: apply_results,
          slot: resolve
        }
      ) {
        if success {
          seq.draw(
            amount: count(card in play controlled_by controller traits ["Tome"]),
            investigator: controller
          )
        }
      }
    }
  }
}
```

## 01503 "Skids" O'Toole · `free` + `elder_sign`

**EN**

> [fast] During your turn, spend 2 resources: You may take an additional action this turn. (Limit once per turn.) [elder_sign] effect: +2. If you succeed, gain 2 resources.

```text
card "01503" {
  ability free:0 : free {
    when controller == active_investigator
    limit once per turn
    costs {
      transfer_marker(
        kind: resource,
        amount: 2,
        from: controller,
        to: "$supply"
      )
    }
    effects {
      transfer_marker(
        kind: action,
        amount: 1,
        from: "$supply",
        to: controller
      )
    }
  }

  ability elder_sign:0 : forced {
    on seq.skill_test step apply_symbols resolve

    when performing == controller
      && step.token_kind == elder_sign
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: 2
      )
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        listener_fire: {
          flow_id: seq.skill_test,
          step: apply_results,
          slot: resolve
        }
      ) {
        if success {
          seq.effect.gain_resource(amount: 2, investigator: controller)
        }
      }
    }
  }
}
```

## 01504 Agnes Baker · `reaction` + `elder_sign`

**EN**

> [reaction] After 1 or more horror is placed on Agnes Baker: Deal 1 damage to an enemy at your location. (Limit once per phase.) [elder_sign] effect: +1 for each horror on Agnes Baker.

```text
card "01504" {
  ability reaction:0 : reaction {
    on seq.effect.deal after

    when controller in step.subjects
      && step.horror > 0
    limit once per phase
    effects {
      select picked_enemy from enemy at controller.location
      seq.effect.deal(
        kind: damage,
        amount: 1,
        target: picked_enemy
      )
    }
  }

  ability elder_sign:0 : forced {
    on seq.skill_test step apply_symbols resolve

    when performing == controller
      && step.token_kind == elder_sign
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: controller.horror
      )
    }
  }
}
```

## 01505 Wendy Adams · `reaction` + `elder_sign`

**EN**

> [reaction] When you reveal a chaos token, choose and discard 1 card from your hand: Cancel that chaos token and return it to the bag. Reveal a new chaos token. (Limit once per test/ability.) [elder_sign] effect: +0. If Wendy's Amulet is in play, you automatically succeed instead.

```text
card "01505" {
  ability reaction:0 : reaction {
    on seq.chaos.reveal when

    when performing == controller
    limit once per test_or_ability
    costs {
      select discard_card from card in controller.hand
      seq.effect.discard_card(
        card: discard_card,
        destination: controller.discard
      )
    }
    effects {
      {
        seq.interrupt.cancel(target_kind: chaos_token, token: subject)
        and
        seq.chaos.return(token: subject)
      }
      seq.chaos.reveal(amount: 1, investigator: controller)
    }
  }

  ability elder_sign:0 : forced {
    on seq.skill_test step apply_symbols resolve

    when performing == controller
      && step.token_kind == elder_sign
    effects {
      if exists(card "01514" in play) {
        register(
          bearer: controller,
          lifetime: duration,
          duration: this_skill_test,
          rule: auto_succeed
        )
      } else {
        register(
          bearer: controller,
          lifetime: duration,
          duration: this_skill_test,
          stat: skill_value,
          op: add,
          value: 0
        )
      }
    }
  }
}
```

## 01531 Old Book of Lore · `action` · search

**EN**

> [action] Exhaust Old Book of Lore: Choose an investigator at your location. That investigator searches the top 3 cards of his or her deck for a card, draws it, and shuffles the remaining cards into his or her deck.

```text
card "01531" {
  ability action:0 : action {
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      select picked_investigator from investigator at controller.location
      seq.effect.search(
        investigator: picked_investigator,
        deck: picked_investigator.deck,
        top: 3,
        pick: 1,
        outcome: draw
      )
      seq.effect.shuffle(region: picked_investigator.deck)
    }
  }
}
```

## 01686 Old Book of Lore↑ · `action` · search · **Then**

**EN**

> Uses (2 secrets). [action] Exhaust Old Book of Lore: Choose an investigator at your location. That investigator searches the top 3 cards of their deck for a card, draws it, and shuffles their deck. Then, you may spend 1 secret to have that investigator immediately play that card, reducing its cost by 2.

```text
card "01686" {
  ability action:0 : action {
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      select picked_investigator from investigator at controller.location
      {
        seq.effect.search(
          investigator: picked_investigator,
          deck: picked_investigator.deck,
          top: 3,
          pick: 1,
          outcome: draw,
          bind_picked: searched_card
        )
        seq.effect.shuffle(region: picked_investigator.deck)
      }
      then {
        select play_choice from options("spend_and_play", "skip")
        if play_choice == "spend_and_play" {
          transfer_marker(
            kind: secret,
            amount: 1,
            from: source,
            to: "$supply"
          )
          then
          seq.initiation(
            investigator: picked_investigator,
            card: searched_card,
            ability_kind: play,
            play_form: immediate,
            cost_delta: -2
          )
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: secret,
        amount: 2,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01532 Research Librarian · `reaction` · search

**EN**

> [reaction] After Research Librarian enters play: Search your deck for a [[Tome]] asset and add it to your hand. Shuffle your deck.

```text
card "01532" {
  ability reaction:0 : reaction {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      seq.effect.search(
        investigator: controller,
        deck: controller.deck,
        card_type: asset,
        trait: "Tome",
        pick: 1,
        outcome: add_to_hand
      )
      seq.effect.shuffle(region: controller.deck)
    }
  }
}
```

## 01561 Scrying · `action` · look_at

**EN**

> Uses (3 charges). [action] Exhaust Scrying and spend 1 charge: Look at the top 3 cards of any investigator's deck or the encounter deck. Return them to the top of that deck in any order.

```text
card "01561" {
  ability action:0 : action {
    costs {
      seq.effect.exhaust(card: source)
      transfer_marker(
        kind: charge,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select target_deck from each(investigator).deck | (region in encounter_deck)
      seq.effect.search(
        mode: look_at,
        investigator: controller,
        deck: target_deck,
        top: 3,
        reorder: true
      )
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: charge,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01690 Scrying↑ · `free` · look_at

**EN**

> Uses (3 charges). [fast] Exhaust Scrying and spend 1 charge: Look at the top 3 cards of any investigator's deck, or the encounter deck. Return them to the top of that deck, in any order. If a [[Terror]] or [[Omen]] card is among the looked-at cards, take 1 horror.

```text
card "01690" {
  ability free:0 : free {
    costs {
      seq.effect.exhaust(card: source)
      transfer_marker(
        kind: charge,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select target_deck from each(investigator).deck | (region in encounter_deck)
      seq.effect.search(
        mode: look_at,
        investigator: controller,
        deck: target_deck,
        top: 3,
        reorder: true,
        bind_key: looked_cards
      )
      if "Terror" in looked_cards.traits || "Omen" in looked_cards.traits {
        seq.effect.deal(
          kind: horror,
          amount: 1,
          target: controller
        )
      } else {
        empty
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: charge,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01563 Arcane Initiate · `forced` + `free` · search

**EN**

> <b>Forced</b> - After Arcane Initiate enters play: Place 1 doom on it. [fast] Exhaust Arcane Initiate: Search the top 3 cards of your deck for a [[Spell]] card and draw it. Shuffle your deck.

```text
card "01563" {
  ability forced:0 : forced {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: doom,
        amount: 1,
        from: "$supply",
        to: source
      )
    }
  }

  ability free:0 : free {
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      seq.effect.search(
        investigator: controller,
        deck: controller.deck,
        top: 3,
        trait: "Spell",
        pick: 1,
        outcome: draw
      )
      seq.effect.shuffle(region: controller.deck)
    }
  }
}
```

## 01570 Book of Shadows · `action`

**EN**

> You have 1 additional arcane slot. [action] Exhaust Book of Shadows: Add 1 charge to a [[Spell]] asset you control.

```text
card "01570" {
  ability action:0 : action {
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      select picked_spell from asset traits ["Spell"] controlled_by controller
      transfer_marker(
        kind: charge,
        amount: 1,
        from: "$supply",
        to: picked_spell
      )
    }
  }
}
```

## 01127 Southside · `action` · search

**EN**

> [action]: Search your deck for an [[Ally]] asset and add it to your hand. Shuffle your deck. (Limit once per game.)

```text
card "01127" {
  ability action:0 : action {
    limit once per game
    effects {
      seq.effect.search(
        investigator: triggerer,
        deck: triggerer.deck,
        card_type: asset,
        trait: "Ally",
        pick: 1,
        outcome: add_to_hand
      )
      seq.effect.shuffle(region: triggerer.deck)
    }
  }
}
```

## 01129 Miskatonic University · `action` · search

**EN**

> [action]: Search the top 6 cards of your deck for a [[Tome]] or [[Spell]] card and add it to your hand. Shuffle your deck.

```text
card "01129" {
  ability action:0 : action {
    effects {
      seq.effect.search(
        investigator: triggerer,
        deck: triggerer.deck,
        top: 6,
        trait_any: "Tome,Spell",
        pick: 1,
        outcome: add_to_hand
      )
      seq.effect.shuffle(region: triggerer.deck)
    }
  }
}
```

## 01593 Unexpected Courage · `constant`（投入限制）

**EN**

> Max 1 committed per skill test.

```text
card "01593" {
  ability constant:max_committed : constant {
    zone hand
    effects {
      register(
        bearer: source,
        lifetime: while_in_hand,
        rule: max_committed_per_test,
        max: 1
      )
    }
  }
}
```

## 01506 Roland's .38 Special · `action` · Fight

**EN**

> Roland Banks deck only. Uses (4 ammo). [action] Spend 1 ammo: <b>Fight.</b> You get +1 [combat] for this attack (if there are 1 or more clues on your location, you get +3 [combat], instead). This attack deals +1 damage.

```text
card "01506" {
  ability action:0 : action {
    action fight
    costs {
      transfer_marker(
        kind: ammo,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          if controller.location.clues >= 1 {
            register(
              bearer: controller,
              lifetime: duration,
              duration: this_skill_test,
              stat: skill_combat,
              op: add,
              value: 3
            )
          } else {
            register(
              bearer: controller,
              lifetime: duration,
              duration: this_skill_test,
              stat: skill_combat,
              op: add,
              value: 1
            )
          }
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            plan_kind: attack_damage,
            op: add,
            value: 1,
            apply_mode: consume_choose_one_leg
          )
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: ammo,
        amount: 4,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01507 Cover Up · `revelation` + `reaction` + `forced`

**EN**

> <b>Revelation</b> - Put Cover Up into play in your threat area, with 3 clues on it. [reaction] When you would discover 1 or more clues at your location: Discard that many clues from Cover Up instead. <b>Forced</b> - When the game ends, if there are any clues on Cover Up: You suffer 1 mental trauma.

```text
card "01507" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: controller.threat_area)
      transfer_marker(
        kind: clue,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }

  ability reaction:0 : reaction {
    on seq.effect.discover_clue would

    when step.investigator == controller
      && step.location == controller.location
      && step.amount >= 1
      && source.clues >= 1
    effects {
      seq.replace.instead(target_kind: discover_clue, sequence: current) {
        transfer_marker(
          kind: clue,
          amount: step.amount,
          from: source,
          to: "$supply"
        )
      }
    }
  }

  ability forced:0 : forced {
    on seq.scenario.resolution when

    when source.clues >= 1
    effects {
      register(
        lifetime: while_in_campaign,
        bearer: controller,
        stat: mental_trauma,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01509 The Necronomicon · `revelation` + `constant` + `action`

**EN**

> <b>Revelation</b> - Put The Necronomicon into play in your threat area, with 3 horror on it. It cannot leave play while it has 1 or more horror on it. Treat each [elder_sign] you reveal on a chaos token as a [auto_fail]. [action]: Move 1 horror from The Necronomicon to Daisy Walker. Then, if The Necronomicon has no horror on it, discard it.

```text
card "01509" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: controller.threat_area)
      transfer_marker(
        kind: horror,
        amount: 3,
        from: "$supply",
        to: source
      )
    }
  }

  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        rule: treat_chaos_token,
        from_token: elder_sign,
        as_token: auto_fail
      )
    }
  }

  ability constant:1 : constant {
    when source.horror >= 1
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        restriction: forbid_leave_play
      )
    }
  }

  ability action:0 : action {
    effects {
      transfer_marker(
        kind: horror,
        amount: 1,
        from: source,
        to: controller
      )
      then
      if source.horror == 0 {
        seq.effect.discard_card(card: source, destination: source.owner.discard)
      } else {
        empty
      }
    }
  }
}
```

## 01510 On the Lam · `play` · Fast

**EN**

> "Skids" O'Toole deck only. Fast. Play after your turn begins. Until the end of the round, non-[[Elite]] enemies cannot attack you.

```text
card "01510" {
  ability play:0 : play {
    play fast timed
    on seq.investigation step turn_begins after

    when controller == active_investigator
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: end_of_round,
        restriction: forbid_enemy_attack,
        exclude_trait: "Elite"
      )
    }
  }
}
```

## 01511 Hospital Debts · `revelation` + `free` + `forced`

**EN**

> <b>Revelation</b> - Put Hospital Debts into play in your threat area. [fast]: Move 1 resource from your resource pool to Hospital Debts. (Limit twice per round.) <b>Forced</b> - When the game ends, if Hospital Debts has fewer than 6 resources on it: You earn 2 fewer experience for this scenario.

```text
card "01511" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: controller.threat_area)
    }
  }

  ability free:0 : free {
    limit 2 per round
    effects {
      transfer_marker(
        kind: resource,
        amount: 1,
        from: controller,
        to: source
      )
    }
  }

  ability forced:0 : forced {
    on seq.scenario.resolution when

    when source.resources < 6
    effects {
      register(
        lifetime: while_in_campaign,
        bearer: controller,
        stat: xp,
        op: add,
        value: -2
      )
    }
  }
}
```

## 01512 Heirloom of Hyperborea · `reaction`

**EN**

> Agnes Baker deck only. [reaction] After you play a [[Spell]] card: Draw 1 card.

```text
card "01512" {
  ability reaction:0 : reaction {
    on seq.initiation after

    when step.investigator == controller
      && "Spell" in subject.traits
    effects {
      seq.draw(amount: 1, investigator: controller)
    }
  }
}
```

## 01514 Wendy's Amulet · `constant` + `forced`

**EN**

> Wendy Adams deck only. You may play the topmost event in your discard pile as if it were in your hand. <b>Forced</b> - After you play an event or discard an event from play: Place it on the bottom of your deck instead of in your discard pile.

```text
card "01514" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        rule: play_path,
        mode: branch,
        card_type: event,
        source_zone: discard_top
      )
    }
  }

  ability forced:0 : forced {
    on seq.effect.discard_card after

    when subject.controller == controller
      && subject.card_type == event
    effects {
      seq.replace.instead(target_kind: discard_card, sequence: current) {
        move_card(
          card: subject,
          to: controller.deck,
          index: bottom
        )
      }
    }
  }
}
```

## 01515 Abandoned and Alone · `revelation` · **And**

**EN**

> <b>Revelation</b> - Take 2 direct horror and remove all cards in your discard pile from the game.

```text
card "01515" {
  ability revelation:0 : revelation {
    effects {
      seq.effect.deal(
        kind: horror,
        amount: 2,
        direct: true,
        target: controller
      )
      and
      if exists(card in controller.discard) {
        move_card(
          card: card in controller.discard,
          to: removed_from_game
        )
      }
    }
  }
}
```

## 01520 Machete · `action` · Fight

**EN**

> [action]: <b>Fight.</b> You get +1 [combat] for this attack. If the attacked enemy is the only enemy engaged with you, this attack deals +1 damage.

```text
card "01520" {
  ability action:0 : action {
    action fight
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_combat,
            op: add,
            value: 1
          )
          if count(enemy engaged_with controller) == 1 && !exists((enemy engaged_with controller) \ picked_enemy) {
            register(
              bearer: controller,
              lifetime: duration,
              duration: this_skill_test,
              plan_kind: attack_damage,
              op: add,
              value: 1,
              apply_mode: consume_choose_one_leg
            )
          } else {
            empty
          }
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
      }
    }
  }
}
```

## 01529 Shotgun · `action` · Fight

**EN**

> Uses (2 ammo). [action] Spend 1 ammo: <b>Fight.</b> You get +3 [combat] for this attack. Instead of its standard damage, this attack deals 1 damage for each point you succeed by (to a minimum of 1, to a maximum of 5). If you fail and would damage another investigator, this attack deals 1 damage for each point you fail by (to a minimum of 1, to a maximum of 5).

```text
card "01529" {
  ability action:0 : action {
    action fight
    costs {
      transfer_marker(
        kind: ammo,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_combat,
            op: add,
            value: 3
          )
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: step.succeed_by,
              min: 1,
              max: 5,
              target: picked_enemy
            )
          } else {
            if count(investigator engaged_with picked_enemy) == 1 {
              seq.effect.deal(
                kind: damage,
                amount: step.fail_by,
                min: 1,
                max: 5,
                target: (investigator engaged_with picked_enemy)
              )
            }
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: ammo,
        amount: 2,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01536 Mind over Matter · `play` · Fast

**EN**

> Fast. Play only during your turn. Until the end of the round, you may use your [intellect] in place of your [combat] and [agility].

```text
card "01536" {
  ability play:0 : play {
    play fast
    when controller == active_investigator
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: end_of_round,
        rule: substitute_skill,
        skill: intellect,
        for_skills: [combat, agility]
      )
    }
  }
}
```

## 01538 Barricade · `play` + `constant` + `forced`

**EN**

> Attach to your location. Non-[[Elite]] enemies cannot move into attached location. <b>Forced</b> - When an investigator leaves attached location: Discard Barricade.

```text
card "01538" {
  ability play:0 : play {
    effects {
      seq.effect.attach(card: source, target: controller.location)
    }
  }

  ability constant:0 : constant {
    effects {
      register(
        bearer: source.location,
        lifetime: while_in_play,
        restriction: forbid_enemy_move_into,
        exclude_trait: "Elite"
      )
    }
  }

  ability forced:0 : forced {
    on seq.effect.move when

    when step.subject_kind == investigator
      && step.origin == source.location
    effects {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
  }
}
```

## 01541 Disc of Itzamna · `reaction`

**EN**

> [reaction] When a non-[[Elite]] enemy spawns at your location, discard Disc of Itzamna: Discard that enemy.

```text
card "01541" {
  ability reaction:0 : reaction {
    on move_card when

    when subject.card_type == enemy
      && step.destination == controller.location
      && !("Elite" in subject.traits)
    costs {
      seq.effect.discard_card(
        card: source,
        destination: source.owner.discard
      )
    }
    effects {
      seq.effect.discard_card(
        card: subject,
        destination: encounter_discard
      )
    }
  }
}
```

## 01542 Encyclopedia · `action`

**EN**

> [action] Exhaust Encyclopedia: Choose an investigator at your location. That investigator gets +2 to a skill of your choice until the end of the phase.

```text
card "01542" {
  ability action:0 : action {
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      select picked_investigator from investigator at controller.location
      select picked_skill from options("skill_willpower", "skill_intellect", "skill_combat", "skill_agility")
      register(
        bearer: picked_investigator,
        lifetime: duration,
        duration: end_of_phase,
        stat: picked_skill,
        op: add,
        value: 2
      )
    }
  }
}
```

## 01548 Leo De Luca · `constant`

**EN**

> You may take an additional action during your turn.

```text
card "01548" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: additional_action,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01554 Leo De Luca↑ · `constant`

**EN**

> You may take an additional action during your turn.

```text
card "01554" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: additional_action,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01550 Elusive · `play` · Fast · **And**

**EN**

> Fast. Play only during your turn. Disengage from each enemy engaged with you and move to a revealed location with no enemies.

```text
card "01550" {
  ability play:0 : play {
    play fast
    when controller == active_investigator
    effects {
      unregister(
        stat: engagement,
        lifetime: while_engaged,
        investigator: controller,
        scope: all_engaged
      )
      and {
        select picked_location from location where it.revealed && !exists(enemy at it)
        seq.effect.move(
          move_kind: move_to,
          subject_kind: investigator,
          subject: controller,
          destination: picked_location
        )
      }
    }
  }
}
```

## 01555 Cat Burglar · `constant` + `action`

**EN**

> You get +1 [agility]. [action] Exhaust Cat Burglar: Disengage from each enemy engaged with you and move to a connecting location. This action does not provoke attacks of opportunity.

```text
card "01555" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: skill_agility,
        op: add,
        value: 1
      )
    }
  }

  ability action:0 : action {
    costs {
      seq.effect.exhaust(card: source)
    }
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: this_action,
        restriction: skip_aoo
      )
      {
        unregister(
          stat: engagement,
          lifetime: while_engaged,
          investigator: controller,
          scope: all_engaged
        )
        and {
          select picked_location from location distance_to(controller.location) == 1
          seq.effect.move(
            move_kind: move,
            subject_kind: investigator,
            subject: controller,
            destination: picked_location
          )
        }
      }
    }
  }
}
```

## 01556 Sure Gamble · `play` · Fast

**EN**

> Fast. Play after you reveal a chaos token with a negative modifier. Switch that token's "-" to a "+".

```text
card "01556" {
  ability play:0 : play {
    play fast timed
    on seq.chaos.reveal after

    when performing == controller
      && step.token_modifier < 0
    effects {
      register(
        bearer: subject,
        lifetime: duration,
        duration: this_skill_test,
        stat: token_modifier,
        op: negate
      )
    }
  }
}
```

## 01560 Shrivelling · `action` · Fight

**EN**

> Uses (4 charges). [action] Spend 1 charge: <b>Fight.</b> This attack uses [willpower] instead of [combat] and deals +1 damage. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this attack, take 1 horror.

```text
card "01560" {
  ability action:0 : action {
    action fight
    costs {
      transfer_marker(
        kind: charge,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: willpower,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            plan_kind: attack_damage,
            op: add,
            value: 1,
            apply_mode: consume_choose_one_leg
          )
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
        before_st_8 {
          if skull in step.revealed_symbols || cultist in step.revealed_symbols || tablet in step.revealed_symbols || elder_thing in step.revealed_symbols || auto_fail in step.revealed_symbols {
            seq.effect.deal(
              kind: horror,
              amount: 1,
              target: controller
            )
          }
        }
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: charge,
        amount: 4,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01566 Blinding Light · `play` · Evade

**EN**

> <b>Evade.</b> This evasion attempt uses [willpower] instead of [agility]. If you succeed, deal 1 damage to the enemy just evaded. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this evasion attempt, lose 1 action this turn.

```text
card "01566" {
  ability play:0 : play {
    action evade
    effects {
      select picked_enemy from enemy engaged_with controller
      seq.skill_test(
        skill: willpower,
        test_kind: evasion_attempt,
        investigator: controller,
        enemy: picked_enemy
      ) {
        in_st_7 {
          if success {
            seq.effect.evade(enemy: picked_enemy, investigator: controller)
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
        before_st_8 {
          if skull in step.revealed_symbols || cultist in step.revealed_symbols || tablet in step.revealed_symbols || elder_thing in step.revealed_symbols || auto_fail in step.revealed_symbols {
            transfer_marker(
              kind: action,
              amount: 1,
              from: controller,
              to: "$supply"
            )
          }
        }
      }
    }
  }
}
```

## 01569 Blinding Light↑ · `play` · Evade

**EN**

> <b>Evade.</b> This evasion attempt uses [willpower] instead of [agility]. If you succeed, deal 2 damage to the enemy just evaded. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this evasion attempt, lose 1 action this turn and take 1 horror.

```text
card "01569" {
  ability play:0 : play {
    action evade
    effects {
      select picked_enemy from enemy engaged_with controller
      seq.skill_test(
        skill: willpower,
        test_kind: evasion_attempt,
        investigator: controller,
        enemy: picked_enemy
      ) {
        in_st_7 {
          if success {
            seq.effect.evade(enemy: picked_enemy, investigator: controller)
            seq.effect.deal(
              kind: damage,
              amount: 2,
              target: picked_enemy
            )
          }
        }
        before_st_8 {
          if skull in step.revealed_symbols || cultist in step.revealed_symbols || tablet in step.revealed_symbols || elder_thing in step.revealed_symbols || auto_fail in step.revealed_symbols {
            transfer_marker(
              kind: action,
              amount: 1,
              from: controller,
              to: "$supply"
            )
            and
            seq.effect.deal(
              kind: horror,
              amount: 1,
              target: controller
            )
          }
        }
      }
    }
  }
}
```

## 01568 Mind Wipe · `play` · Fast

**EN**

> Fast. Play after a phase begins.

```text
card "01568" {
  ability play:0 : play {
    play fast timed
    on [seq.mythos, seq.investigation, seq.enemy, seq.upkeep] step phase_begins after

    effects {
      select picked_enemy from enemy at controller.location where !("Elite" in it.traits)
      register(
        bearer: picked_enemy,
        lifetime: duration,
        duration: end_of_phase,
        rule: blank_text_box
      )
    }
  }
}
```

## 01571 Grotesque Statue · `reaction` · ST.3 WOULD

**EN**

> Uses (4 charges). If Grotesque Statue has no charges, discard it. [reaction] When you would reveal a chaos token, spend 1 charge: Reveal 2 chaos tokens instead of 1. Choose 1 of those tokens to resolve, and ignore the other.

```text
card "01571" {
  ability reaction:0 : reaction {
    on seq.chaos.reveal would

    when performing == controller
    costs {
      transfer_marker(
        kind: charge,
        amount: 1,
        from: source,
        to: "$supply"
      )
    }
    effects {
      seq.replace.instead(target_kind: reveal_chaos_token, sequence: current) {
        seq.chaos.reveal(
          amount: 2,
          pick_resolve: 1,
          ignore_rest: true
        )
      }
    }
  }

  ability keyword:uses : keyword {
    on move_card after

    when subject == source
      && zone_class(step.origin) == out_of_play
      && zone_class(step.destination) == in_play
    effects {
      transfer_marker(
        kind: charge,
        amount: 4,
        from: "$supply",
        to: source
      )
    }
  }

  ability constant:discard_if_empty : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: discard_if_zero_token,
        token: charge
      )
    }
  }
}
```

## 01574 Baseball Bat · `action` · Fight

**EN**

> [action]: <b>Fight.</b> You get +2 [combat] for this attack. This attack deals +1 damage. If a [skull] or [auto_fail] symbol is revealed during this attack, discard Baseball Bat after the attack resolves.

```text
card "01574" {
  ability action:0 : action {
    action fight
    effects {
      select picked_enemy from enemy at controller.location
      seq.skill_test(
        skill: combat,
        test_kind: attack,
        investigator: controller,
        enemy: picked_enemy
      ) {
        after_st_1 {
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            stat: skill_combat,
            op: add,
            value: 2
          )
          register(
            bearer: controller,
            lifetime: duration,
            duration: this_skill_test,
            plan_kind: attack_damage,
            op: add,
            value: 1,
            apply_mode: consume_choose_one_leg
          )
        }
        in_st_7 {
          if success {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: picked_enemy
            )
          }
        }
        before_st_8 {
          if skull in step.revealed_symbols || auto_fail in step.revealed_symbols {
            seq.effect.discard_card(card: source, destination: source.owner.discard)
          }
        }
      }
    }
  }
}
```

## 01585 Will to Survive · `play` · Fast

**EN**

> Fast. Play only during your turn. Until the end of your turn, do not reveal chaos tokens for any skill tests you perform.

```text
card "01585" {
  ability play:0 : play {
    play fast
    when controller == active_investigator
    effects {
      register(
        bearer: controller,
        lifetime: duration,
        duration: end_of_turn,
        restriction: forbid_reveal_chaos_token
      )
    }
  }
}
```

## 01596 Amnesia · `revelation`

**EN**

> <b>Revelation</b> - Choose and discard all but 1 card from your hand.

```text
card "01596" {
  ability revelation:0 : revelation {
    effects {
      if count(card in controller.hand) > 1 {
        select (count(card in controller.hand) - 1) discard_cards from card in controller.hand
        seq.effect.discard_card(
          from: hand,
          cards: discard_cards,
          destination: controller.discard
        )
      } else {
        empty
      }
    }
  }
}
```

## 01598 Haunted · `revelation` + `constant` + `action`

**EN**

> <b>Revelation</b> - Add Haunted to your threat area. You get -1 to each of your skills. [action][action]: Discard Haunted.

```text
card "01598" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: controller.threat_area)
    }
  }

  ability constant:0 : constant {
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        stat: all_skills,
        op: sub,
        value: 1
      )
    }
  }

  ability action:0 : action {
    effects {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
  }
}
```

## 01599 Psychosis · `revelation` + `forced` + `action`

**EN**

> <b>Revelation</b> - Add Psychosis to your threat area. <b>Forced</b> - After you take 1 or more horror: Take 1 direct damage. [action][action]: Discard Psychosis.

```text
card "01599" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: controller.threat_area)
    }
  }

  ability forced:0 : forced {
    on seq.effect.deal after

    when controller in step.subjects
      && step.horror > 0
    effects {
      seq.effect.deal(
        kind: damage,
        amount: 1,
        direct: true,
        target: controller
      )
    }
  }

  ability action:0 : action {
    effects {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
  }
}
```

## 01600 Hypochondria · `revelation` + `forced` + `action`

**EN**

> <b>Revelation</b> - Add Hypochondria to your threat area. <b>Forced</b> - After you take 1 or more damage: Take 1 direct horror. [action][action]: Discard Hypochondria.

```text
card "01600" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: controller.threat_area)
    }
  }

  ability forced:0 : forced {
    on seq.effect.deal after

    when controller in step.subjects
      && step.damage > 0
    effects {
      seq.effect.deal(
        kind: horror,
        amount: 1,
        direct: true,
        target: controller
      )
    }
  }

  ability action:0 : action {
    effects {
      seq.effect.discard_card(card: source, destination: source.owner.discard)
    }
  }
}
```

## 01603 Stubborn Detective · `constant`

**EN**

> <b>Prey</b> - Bearer only. Hunter. While Stubborn Detective is at your location, treat your investigator as if his or her printed text box were blank (except for [[Traits]]).

```text
card "01603" {
  ability constant:0 : constant {
    when source.location == controller.location
    effects {
      register(
        bearer: controller,
        lifetime: while_in_play,
        rule: blank_text_box
      )
    }
  }
}
```

## 01508 Daisy's Tote Bag · grant

**EN**

> Daisy Walker deck only. You have 2 additional hand slots, which can only be used to hold [[Tome]] assets.

额外 Tome 手部槽位 = Grant mount（同 Charisma / Relic Hunter）；**无** AbilitySpecIr。

## 01117 Lita Chantler · `constant` + `reaction` · story asset

**EN**

> While you control Lita Chantler, she gains: "Each investigator at your location gets +1 [combat]. [reaction] When an investigator at your location successfully attacks a [[Monster]] enemy: That investigator deals +1 damage."

```text
card "01117" {
  ability constant:0 : constant {
    when exists(source.controller)
    effects {
      register(
        bearer: investigator at source.location,
        lifetime: while_in_play,
        stat: skill_combat,
        op: add,
        value: 1
      )
    }
  }

  ability reaction:0 : reaction {
    on seq.skill_test step determine_success when

    when exists(source.controller)
      && success
      && test_kind == attack
      && performing.location == source.location
      && "Monster" in step.enemy.traits
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        plan_kind: attack_damage,
        op: add,
        value: 1,
        apply_mode: consume_choose_one_leg
      )
    }
  }
}
```

## 01132 Easttown · `constant`

**EN**

> While you are in Easttown, reduce the cost of each [[Ally]] asset you play by 2.

```text
card "01132" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: investigator at source,
        lifetime: while_in_play,
        rule: play_path,
        mode: override,
        card_type: asset,
        trait: "Ally",
        cost_delta: -2
      )
    }
  }
}
```

## 01152 Arkham Woods · `constant` · willpower

**EN**

> This location is investigated using [willpower] instead of the skill indicated by the investigation attempt.

```text
card "01152" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: override_investigation_skill,
        skill: willpower
      )
    }
  }
}
```

## 01153 Arkham Woods · `constant` · agility

**EN**

> This location is investigated using [agility] instead of the skill indicated by the investigation attempt.

```text
card "01153" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: override_investigation_skill,
        skill: agility
      )
    }
  }
}
```

## 01154 Arkham Woods · `constant` · combat

**EN**

> This location is investigated using [combat] instead of the skill indicated by the investigation attempt.

```text
card "01154" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: override_investigation_skill,
        skill: combat
      )
    }
  }
}
```

## 01156 Ritual Site · `forced`

**EN**

> <b>Forced</b> - At the end of the round, if there are fewer than 2 clues per investigator on Ritual Site: Add clues to it until it has 2 clues per investigator on it.

```text
card "01156" {
  ability forced:0 : forced {
    on seq.round step round_ends at

    when source.clues < (count(investigators_in_game) * 2)
    effects {
      transfer_marker(
        kind: clue,
        amount: (count(investigators_in_game) * 2) - source.clues,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01158 Umôrdhoth's Wrath · `revelation` · `in_st_7_batch` 失败支 repeat fail_by

**EN**

> <b>Revelation</b> - Test [willpower] (5). For each point you fail by, you must either (choose one): Choose and discard a card from your hand, or take 1 damage and 1 horror.

```text
card "01158" {
  ability revelation:0 : revelation {
    effects {
      seq.skill_test(
        skill: willpower,
        difficulty: 5,
        investigator: triggerer
      ) {
        in_st_7 {
          if !success {
            repeat step.fail_by {
              if exists(card in triggerer.hand) {
                select wrath_choice from options("discard_card", "damage_and_horror")
                if wrath_choice == "discard_card" {
                  select picked_card from card in triggerer.hand
                  seq.effect.discard_card(
                    card: picked_card,
                    destination: triggerer.discard
                  )
                } else {
                  seq.effect.deal(
                    kind: damage,
                    amount: 1,
                    target: triggerer
                  )
                  and
                  seq.effect.deal(
                    kind: horror,
                    amount: 1,
                    target: triggerer
                  )
                }
              } else {
                seq.effect.deal(
                  kind: damage,
                  amount: 1,
                  target: triggerer
                )
                and
                seq.effect.deal(
                  kind: horror,
                  amount: 1,
                  target: triggerer
                )
              }
            }
          }
        }
      }
    }
  }
}
```

## 01164 Frozen in Fear · `revelation` + `constant` + `forced`

**EN**

> <b>Revelation</b> - Put Frozen in Fear into play in your threat area. The first time you perform one of the following actions (move, fight, or evade) each round, it costs 1 additional action. <b>Forced</b> - At the end of your turn: Test [willpower] (3). If you succeed, discard Frozen in Fear.

```text
card "01164" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: triggerer.threat_area)
    }
  }

  ability constant:0 : constant {
    effects {
      register(
        bearer: triggerer,
        lifetime: while_in_play,
        rule: first_action_extra_cost,
        actions: [move, fight, evade],
        extra_actions: 1
      )
    }
  }

  ability forced:0 : forced {
    on seq.investigation step turn_ends at

    when triggerer == active_investigator
    effects {
      seq.skill_test(
        skill: willpower,
        difficulty: 3,
        investigator: triggerer
      ) {
        in_st_7 {
          if success {
            seq.effect.discard_card(card: source, destination: encounter_discard)
          }
        }
      }
    }
  }
}
```

## 01165 Dissonant Voices · `revelation` + `constant` + `forced`

**EN**

> <b>Revelation</b> - Put Dissonant Voices into play in your threat area. You cannot play assets or events. <b>Forced</b> - At the end of the round: Discard Dissonant Voices.

```text
card "01165" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: triggerer.threat_area)
    }
  }

  ability constant:0 : constant {
    effects {
      register(
        bearer: triggerer,
        lifetime: while_in_play,
        restriction: forbid_play_asset_or_event
      )
    }
  }

  ability forced:0 : forced {
    on seq.round step round_ends at

    effects {
      seq.effect.discard_card(
        card: source,
        destination: encounter_discard
      )
    }
  }
}
```

## 01167 Crypt Chill · `revelation`

**EN**

> <b>Revelation</b> - Test [willpower] (4). If you fail, choose and discard 1 asset you control (if you cannot, take 2 damage instead).

```text
card "01167" {
  ability revelation:0 : revelation {
    effects {
      seq.skill_test(
        skill: willpower,
        difficulty: 4,
        investigator: triggerer
      ) {
        in_st_7 {
          if !success {
            if exists(asset in play controlled_by triggerer) {
              select picked_asset from asset in play controlled_by triggerer
              seq.effect.discard_card(
                card: picked_asset,
                destination: picked_asset.owner.discard
              )
            } else {
              seq.effect.deal(
                kind: damage,
                amount: 2,
                target: triggerer
              )
            }
          }
        }
      }
    }
  }
}
```

## 01168 Obscuring Fog · `revelation` + `constant` + `forced`

**EN**

> <b>Revelation</b> - Attach to your location. Limit 1 per location. Attached location gets +2 shroud. <b>Forced</b> - After attached location is successfully investigated: Discard Obscuring Fog.

```text
card "01168" {
  ability revelation:0 : revelation {
    effects {
      seq.effect.attach(
        card: source,
        target: triggerer.location,
        limit_per_location: 1
      )
    }
  }

  ability constant:0 : constant {
    effects {
      register(
        bearer: source.location,
        lifetime: while_in_play,
        stat: shroud,
        op: add,
        value: 2
      )
    }
  }

  ability forced:0 : forced {
    on seq.skill_test step determine_success after

    when success
      && test_kind == investigation
      && step.location == source.location
    effects {
      seq.effect.discard_card(card: source, destination: encounter_discard)
    }
  }
}
```

## 01171 Mysterious Chanting · `revelation`

**EN**

> <b>Revelation</b> - Place 2 doom on the nearest [[Cultist]] enemy. If there are no [[Cultist]] enemies in play, search the encounter deck and discard pile for a [[Cultist]] enemy and draw it. Shuffle the encounter deck.

```text
card "01171" {
  ability revelation:0 : revelation {
    effects {
      if exists(enemy in play traits ["Cultist"]) {
        select nearest_cultist from enemy in play traits ["Cultist"] nearest from triggerer.location
        transfer_marker(
          kind: doom,
          amount: 2,
          from: "$supply",
          to: nearest_cultist
        )
      } else {
        seq.effect.search(
          investigator: triggerer,
          deck: encounter_deck | encounter_discard,
          trait: "Cultist",
          pick: 1,
          outcome: draw
        )
        seq.effect.shuffle(region: encounter_deck)
      }
    }
  }
}
```

## 01173 On Wings of Darkness · `revelation` · **Then** + **And**

**EN**

> <b>Revelation</b> - Test [agility] (4). If you fail, take 1 damage and 1 horror. Then, disengage from each non-[[Nightgaunt]] enemy engaged with you and move to a [[Central]] location.

```text
card "01173" {
  ability revelation:0 : revelation {
    effects {
      seq.skill_test(
        skill: agility,
        difficulty: 4,
        investigator: triggerer
      ) {
        in_st_7 {
          if !success {
            {
              seq.effect.deal(
                kind: damage,
                amount: 1,
                target: triggerer
              )
              and
              seq.effect.deal(
                kind: horror,
                amount: 1,
                target: triggerer
              )
            }
            then {
              unregister(
                stat: engagement,
                lifetime: while_engaged,
                investigator: triggerer,
                scope: all_engaged
              )
              and {
                select picked_location from location traits ["Central"]
                seq.effect.move(
                  move_kind: move_to,
                  subject_kind: investigator,
                  subject: triggerer,
                  destination: picked_location
                )
              }
            }
          }
        }
      }
    }
  }
}
```

## 01174 Locked Door · `revelation` + `constant` + `action`

**EN**

> <b>Revelation</b> - Attach to the location with the most clues, and without a Locked Door attached. The attached location cannot be investigated. [action]: Test [combat] (4) to break down the door or [agility] (4) to pick the locks. If you succeed, discard Locked Door.

```text
card "01174" {
  ability revelation:0 : revelation {
    effects {
      select target_loc from location
        where !exists(card "01174" attached_to it)
        max_by it.clues
      seq.effect.attach(card: source, target: target_loc)
    }
  }

  ability constant:0 : constant {
    effects {
      register(
        bearer: source.location,
        lifetime: while_in_play,
        restriction: forbid_investigate
      )
    }
  }

  ability action:0 : action {
    effects {
      select door_skill from options("combat", "agility")
      seq.skill_test(
        skill: door_skill,
        difficulty: 4,
        investigator: triggerer
      ) {
        in_st_7 {
          if success {
            seq.effect.discard_card(card: source, destination: encounter_discard)
          }
        }
      }
    }
  }
}
```

## 01176 The Yellow Sign · `revelation` · **And**

**EN**

> <b>Revelation</b> - Test [willpower] (4). If you fail, take 2 horror and search your deck for a [[Madness]] weakness. Draw that card and shuffle your deck.

```text
card "01176" {
  ability revelation:0 : revelation {
    effects {
      seq.skill_test(
        skill: willpower,
        difficulty: 4,
        investigator: triggerer
      ) {
        in_st_7 {
          if !success {
            seq.effect.deal(
              kind: horror,
              amount: 2,
              target: triggerer
            )
            and {
              seq.effect.search(
                investigator: triggerer,
                deck: triggerer.deck,
                trait: "Madness",
                weakness: true,
                pick: 1,
                outcome: draw
              )
              seq.effect.shuffle(region: triggerer.deck)
            }
          }
        }
      }
    }
  }
}
```

## 01178 Offer of Power · `revelation` · **And** + **Then**

**EN**

> Peril. <b>Revelation</b> - You must either (choose one): draw 2 cards and place 2 doom on the current agenda (this effect can cause the current agenda to advance), or take 2 horror.

```text
card "01178" {
  ability revelation:0 : revelation {
    effects {
      select power_choice from options("draw_and_doom", "take_horror")
      if power_choice == "draw_and_doom" {
        seq.draw(amount: 2, investigator: triggerer)
        and
        transfer_marker(
          kind: doom,
          amount: 2,
          from: "$supply",
          to: current_agenda
        )
        then
        seq.advance()
      } else {
        seq.effect.deal(
          kind: horror,
          amount: 2,
          target: triggerer
        )
      }
    }
  }
}
```

## 01182 Dreams of R'lyeh · `revelation` + `constant` + `action`

**EN**

> <b>Revelation</b> - Put Dreams of R'lyeh into play in your threat area. You get -1 [willpower] and -1 sanity. [action]: Test [willpower] (3). If you succeed, Discard Dreams of R'lyeh.

```text
card "01182" {
  ability revelation:0 : revelation {
    effects {
      move_card(card: source, to: triggerer.threat_area)
    }
  }

  ability constant:0 : constant {
    effects {
      register(
        bearer: triggerer,
        lifetime: while_in_play,
        stat: skill_willpower,
        op: sub,
        value: 1
      )
      register(
        bearer: triggerer,
        lifetime: while_in_play,
        stat: sanity,
        op: sub,
        value: 1
      )
    }
  }

  ability action:0 : action {
    effects {
      seq.skill_test(
        skill: willpower,
        difficulty: 3,
        investigator: triggerer
      ) {
        in_st_7 {
          if success {
            seq.effect.discard_card(card: source, destination: encounter_discard)
          }
        }
      }
    }
  }
}
```

## 01121b The Masked Hunter · `instruction` + `constant`

**EN**

> <b>Spawn</b> - Engaged with Prey. <b>Prey</b> - Most clues. Hunter. The Masked Hunter gets +2 health per investigator. While you are engaged with The Masked Hunter, you cannot discover or spend clues.

生成指示是指令。本条挂改道：与猎物交战，落到猎物调查员的威胁区。

```text
card "01121b" {
  ability spawn:0 : instruction {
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

  ability constant:0 : constant {
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        restriction: forbid_engaged_clues
      )
    }
  }
}
```

## 01138 Herman Collins · `instruction` + `action` · Parley

**EN**

> <b>Spawn</b> - Graveyard. [action] Choose and discard 4 cards from your hand: <b>Parley.</b> Add Herman Collins to the victory display.

生成指示是指令。本条挂改道：合法地点是墓地。

```text
card "01138" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = location "01133" revealed true
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }

  ability action:0 : action {
    action parley
    costs {
      select 4 discard_cards from card in triggerer.hand
      seq.effect.discard_card(
        from: hand,
        cards: discard_cards,
        destination: triggerer.discard
      )
    }
    effects {
      move_card(card: source, to: victory_display)
    }
  }
}
```

## 01157 Umôrdhoth · `forced` + `action`

**EN**

> Hunter. Massive. Umôrdhoth gets +4 health per investigator. <b>Forced</b> - At the end of each investigator's turn: Ready Umôrdhoth. [action] If you control Lita Chantler: "It's only after her!" You throw Lita to Umôrdhoth in order to spare your lives. <b>(→R3)</b>

```text
card "01157" {
  ability forced:0 : forced {
    on seq.investigation step turn_ends at

    effects {
      seq.effect.ready(card: source)
    }
  }

  ability action:0 : action {
    when exists(card "01117" in play controlled_by triggerer)
    effects {
      seq.scenario.resolution(resolution: "R3")
    }
  }
}
```

## 01170 Wizard of the Order · `instruction` + `forced`

**EN**

> <b>Spawn</b> - Any empty location. Retaliate. <b>Forced</b> - At the end of the mythos phase: Place 1 doom on Wizard of the Order.

生成指示是指令。本条挂改道：合法地点是任一空地点。

```text
card "01170" {
  ability spawn:0 : instruction {
    on seq.encounter.spawn when

    when subject == source
    effects {
      let spawn_legal = location where it.revealed && !exists(investigator at it)
      register(
        divert: spawn_at,
        lifetime: while_in_play,
        bearer: source,
        spawn_legal: spawn_legal
      )
    }
  }

  ability forced:0 : forced {
    on seq.mythos step phase_ends at

    effects {
      transfer_marker(
        kind: doom,
        amount: 1,
        from: "$supply",
        to: source
      )
    }
  }
}
```

## 01172 Hunting Nightgaunt · `constant`

**EN**

> Hunter. While attempting to evade Hunting Nightgaunt, double the negative modifier of each revealed chaos token.

```text
card "01172" {
  ability constant:0 : constant {
    when test_kind == evasion_attempt
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        rule: double_negative_chaos_modifiers
      )
    }
  }
}
```

## 01175 Screeching Byakhee · `constant`

**EN**

> <b>Prey</b> - Lowest remaining sanity. Hunter. While engaged with an investigator with remaining sanity 4 or fewer, Screeching Byakhee gets +1 fight and +1 evade.

```text
card "01175" {
  ability constant:0 : constant {
    when exists(investigator engaged_with source where it.remaining_sanity <= 4)
    effects {
      register(
        bearer: source,
        lifetime: while_in_play,
        stat: enemy_fight,
        op: add,
        value: 1
      )
      register(
        bearer: source,
        lifetime: while_in_play,
        stat: enemy_evade,
        op: add,
        value: 1
      )
    }
  }
}
```

## 01177 Yithian Observer · `forced`

**EN**

> <b>Prey</b> - Fewest cards in hand. <b>Forced</b> - When Yithian Observer attacks you: Discard 1 card at random from your hand. If you cannot, Yithian Observer deals +1 damage and +1 horror for this attack.

```text
card "01177" {
  ability forced:0 : forced {
    on seq.enemy.attack when

    when subject == source
    effects {
      if exists(card in step.target.hand) {
        seq.effect.discard_card(
          from: hand,
          investigator: step.target,
          amount: 1,
          random: true,
          destination: step.target.discard
        )
      } else {
        register(
          bearer: source,
          lifetime: duration,
          duration: this_attack,
          plan_kind: attack_damage,
          op: add,
          value: 1
        )
        and
        register(
          bearer: source,
          lifetime: duration,
          duration: this_attack,
          plan_kind: attack_horror,
          op: add,
          value: 1
        )
      }
    }
  }
}
```

## 01179 Relentless Dark Young · `forced`

**EN**

> <b>Prey</b> - Lowest [agility]. <b>Forced</b> - At the end of the round: Heal 2 damage from Relentless Dark Young.

```text
card "01179" {
  ability forced:0 : forced {
    on seq.round step round_ends at

    effects {
      seq.effect.heal(
        kind: damage,
        amount: 2,
        target: source
      )
    }
  }
}
```

## 01105 What's Going On?! · `forced` · agenda advance

**EN**

> The lead investigator must decide (choose one): Either each investigator discards 1 card at random from his or her hand, or the lead investigator takes 2 horror.

```text
card "01105" {
  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      select agenda_choice from options("all_discard_random", "lead_horror_2")
      if agenda_choice == "all_discard_random" {
        repeat target_inv in each(investigator) {
          if exists(card in target_inv.hand) {
            seq.effect.discard_card(
              from: hand,
              investigator: target_inv,
              amount: 1,
              random: true,
              destination: target_inv.discard
            )
          }
        }
      } else {
        seq.effect.deal(
          kind: horror,
          amount: 2,
          target: lead_investigator
        )
      }
    }
  }
}
```

## 01106 Rise of the Ghouls · `forced` · agenda advance

**EN**

> Shuffle the encounter discard pile into the encounter deck. Discard cards from the top of the encounter deck until a [[Ghoul]] enemy is discarded. The lead investigator draws that enemy.

```text
card "01106" {
  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      seq.effect.shuffle(
        region: encounter_deck,
        from: encounter_discard
      )
      repeat until !exists(encounter_deck) || exists(enemy in encounter_discard traits ["Ghoul"]) {
        seq.effect.discard_card(
          card: top_card(encounter_deck),
          destination: encounter_discard
        )
      }
      if exists(enemy in encounter_discard traits ["Ghoul"]) {
        let drawn_ghoul = enemy in encounter_discard traits ["Ghoul"]
        seq.draw(step: resolve_drawn, card: drawn_ghoul, investigator: lead_investigator)
      }
    }
  }
}
```

## 01107 They're Getting Out! · `forced`×2 + agenda advance

**EN**

> <b>Forced</b> - At the end of the enemy phase: Each unengaged [[Ghoul]] enemy moves 1 location towards the Parlor. <b>Forced</b> - At the end of the round: Place 1 doom on this agenda for each [[Ghoul]] enemy in the Hallway or Parlor. - If the investigators are at Act 1 or 2, they are trapped inside the house as the ghouls tear them apart. <b>(→R3)</b> - If the investigators are at Act 3, they barely escape with their lives, allowing the ghouls to run rampant. Each investigator who has not resigned is defeated and suffers 1 physical trauma.

```text
card "01107" {
  ability forced:0 : forced {
    on seq.enemy step phase_ends at

    effects {
      let parlor = location "01115"
      repeat ghoul in (enemy engaged false traits ["Ghoul"]) {
        if ghoul.location != parlor {
          select ghoul_step from location
            at (location distance_to(ghoul.location) == 1)
            in connected_to(parlor)
            distance_to(parlor) == (shortest_distance(ghoul.location, parlor) - 1)
          seq.effect.move(
            move_kind: move,
            subject_kind: enemy,
            subject: ghoul,
            destination: ghoul_step
          )
        }
      }
    }
  }

  ability forced:1 : forced {
    on seq.round step round_ends at

    effects {
      let ghouls_in_hall_or_parlor = enemy traits ["Ghoul"] at (location "01112" | location "01115")
      if exists(ghouls_in_hall_or_parlor) {
        transfer_marker(
          kind: doom,
          amount: count(ghouls_in_hall_or_parlor),
          from: "$supply",
          to: source
        )
      }
    }
  }

  ability forced:2 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      if current_act.card_code == "01108" || current_act.card_code == "01109" {
        seq.scenario.resolution(resolution: "R3")
      } else {
        repeat surviving_inv in each(investigator) {
          seq.effect.defeat(investigator: surviving_inv)
          and
          register(
            lifetime: while_in_campaign,
            bearer: surviving_inv,
            stat: physical_trauma,
            op: add,
            value: 1
          )
        }
      }
    }
  }
}
```

## 01143 Arkham Woods (Agenda 1) · `forced` · agenda advance

**EN**

> Shuffle the encounter discard pile into the encounter deck and discard cards from the top until a [[Monster]] enemy is discarded. Spawn that enemy at the Main Path. Then, place 1 doom on that enemy.

```text
card "01143" {
  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      seq.effect.shuffle(
        region: encounter_deck,
        from: encounter_discard
      )
      repeat until !exists(encounter_deck) || exists(enemy in encounter_discard traits ["Monster"]) {
        seq.effect.discard_card(
          card: top_card(encounter_deck),
          destination: encounter_discard
        )
      }
      if exists(enemy in encounter_discard traits ["Monster"]) {
        let spawned_monster = enemy in encounter_discard traits ["Monster"]
        seq.encounter.spawn(
          enemy: spawned_monster,
          investigator: lead_investigator,
          spawn_at: "01149"
        )
        then
        transfer_marker(
          kind: doom,
          amount: 1,
          from: "$supply",
          to: spawned_monster
        )
      }
    }
  }
}
```

## 01144 The Ritual Begins · `constant` + agenda advance

**EN**

> Each enemy gets +1 fight and +1 evade. In player order, each investigator must test [willpower] (6). Each investigator who fails must search the collection for a random basic [[Madness]] weakness and add it to his or her hand.

```text
card "01144" {
  ability constant:0 : constant {
    effects {
      register(
        bearer: enemy in play,
        lifetime: while_in_play,
        stat: enemy_fight,
        op: add,
        value: 1
      )
      register(
        bearer: enemy in play,
        lifetime: while_in_play,
        stat: enemy_evade,
        op: add,
        value: 1
      )
    }
  }

  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      seq.skill_test(
        skill: willpower,
        difficulty: 6,
        investigator: investigators_in_game
      ) {
        in_st_7 {
          if !success {
            seq.effect.search(
              deck: collection,
              trait: "Madness",
              weakness: true,
              outcome: add_to_hand
            )
          }
        }
      }
    }
  }
}
```

## 01145 Vengeance Awaits · `forced` · agenda advance

**EN**

> <b>Forced</b> - When this agenda advances: - If the investigators are at Act 1, put the set-aside Ritual Site into play and spawn the set-aside Umôrdhoth there. - If the investigators are at Act 2 or 3, discard all enemies at the Ritual Site and spawn the set-aside Umôrdhoth there. <b>Revelation</b> - Replace the current Act and Agenda with The Devourer Below. This card is both the current Act and the current Agenda. <b>Objective</b> - If Umôrdhoth is defeated, <b>(→R2)</b>

```text
card "01145" {
  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      set_face(card: source, face: b)
      register(
        bearer: source,
        lifetime: while_in_game,
        rule: dual_act_agenda
      )
      if !exists(location "01156" in play) {
        move_card(card: card "01156" in set_aside, to: play)
      } else {
        if exists(enemy at location "01156") {
          seq.effect.discard_card(
            card: enemy at location "01156",
            destination: encounter_discard
          )
        }
      }
      seq.encounter.spawn(
        enemy: card "01157" in set_aside,
        spawn_at: "01156"
      )
    }
  }

  ability objective:0 : forced {
    on seq.effect.defeat after

    when source.face == b
      && subject.card_code == "01157"
    effects {
      seq.scenario.resolution(resolution: "R2")
    }
  }
}
```

## 01108 Trapped · `forced` · act advance

**EN**

> Put into play the set-aside Hallway, Cellar, Attic, and Parlor. Discard each enemy in the Study. Place each investigator in the Hallway. Remove the Study from the game.

```text
card "01108" {
  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      let house_locations = (card "01112" in set_aside)
        | (card "01113" in set_aside)
        | (card "01114" in set_aside)
        | (card "01115" in set_aside)
      move_card(card: house_locations, to: play)
      if exists(enemy at location "01111") {
        seq.effect.discard_card(
          card: enemy at location "01111",
          destination: encounter_discard
        )
      }
      seq.effect.move(
        move_kind: move_to,
        subject_kind: investigator,
        subject: each(investigator),
        destination: location "01112"
      )
      move_card(
        card: location "01111",
        to: removed_from_game
      )
    }
  }
}
```

## 01109 The Barrier · `forced` · act advance

**EN**

> <b>Objective</b> - When the round ends, investigators in the hallway may, as a group, spend the requisite number of clues to advance. The barrier blocking passage into the parlor has vanished. Reveal the Parlor. Put the set-aside Lita Chantler into play in the Parlor. Spawn the set-aside Ghoul Priest in the Hallway.

```text
card "01109" {
  ability objective:0 : forced {
    on seq.round step round_ends at

    when sum(investigator at location "01112", it.clues) >= (count(investigators_in_game) * 2)
    effects {
      select advance_choice from options("advance", "skip")
      if advance_choice == "advance" {
        select assign (count(investigators_in_game) * 2) clue_shares from investigator at location "01112"
        transfer_marker(
          kind: clue,
          amount: clue_shares,
          from: clue_shares,
          to: "$supply"
        )
        then
        seq.advance(card: source)
      }
    }
  }

  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      set_face(card: location "01115", face: a)
      then
      transfer_marker(
        kind: clue,
        amount: (location "01115").clue_value,
        from: "$supply",
        to: location "01115"
      )
      move_card(card: card "01117" in set_aside, to: play)
      seq.effect.move(
        move_kind: move_to,
        subject_kind: attachment,
        subject: card "01117",
        destination: location "01115"
      )
      seq.encounter.spawn(
        enemy: card "01116" in set_aside,
        spawn_at: "01112"
      )
    }
  }
}
```

## 01110 What Have You Done? · `forced` · act advance

**EN**

> <b>Objective</b> - If the Ghoul Priest is Defeated, advance. The lead investigator must decide (choose one): - It was never much of a home. Burn it down! <b>(→R1)</b> - This hell-pit is my home! No way are we burning it! <b>(→R2)</b>

```text
card "01110" {
  ability objective:0 : forced {
    on seq.effect.defeat after

    when subject.card_code == "01116"
    effects {
      seq.advance(card: source)
    }
  }

  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      select res_choice from options("R1", "R2")
      seq.scenario.resolution(resolution: res_choice)
    }
  }
}
```

## 01123 Uncovering the Conspiracy · `action` + act advance

**EN**

> [action] The investigators spend 2 clues per investigator, as a group: Draw the top card of the Cultist deck. <b>Objective</b> - Find as many unique [[Cultist]] enemies as you can and add them to the victory display. If there are 6 unique [[Cultist]] enemies in the victory display, advance. (Note: Not all 6 of them are in the Cultist deck.) <b>(→R1)</b>

```text
card "01123" {
  ability action:0 : action {
    costs {
      select assign (count(investigators_in_game) * 2) clue_shares from investigator in play
      transfer_marker(
        kind: clue,
        amount: clue_shares,
        from: clue_shares,
        to: "$supply"
      )
    }
    effects {
      seq.draw(amount: 1, investigator: triggerer, source: cultist_deck)
    }
  }

  ability objective:0 : forced {
    on move_card after

    when step.destination == victory_display
      && count(enemy in victory_display traits ["Cultist"]) >= 6
    effects {
      seq.advance(card: source)
    }
  }

  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      seq.scenario.resolution(resolution: "R1")
    }
  }
}
```

## 01146 Investigating the Trail · `forced` · act advance

**EN**

> Put the set-aside Ritual Site into play if it is not already in play. Search the collection for each enemy recorded in your Campaign Log under "Cultists Who Got Away," and spawn those enemies at the Main Path.

```text
card "01146" {
  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      if !exists(location "01156" in play) {
        move_card(card: card "01156" in set_aside, to: play)
      }
      seq.effect.search(
        deck: collection,
        campaign_log_key: "cultists_who_got_away",
        bind_picked: escaped_cultists
      )
      then
      seq.encounter.spawn(
        enemy: escaped_cultists,
        spawn_at: "01149"
      )
    }
  }
}
```

## 01147 Into the Darkness · `forced` · act advance

**EN**

> <b>Objective</b> - If an investigator enters the Ritual Site, advance. Shuffle the encounter discard pile into the encounter deck. Discard cards from the top of the encounter deck until 1 enemy is discarded (2 enemies instead if there are 3 or more players in the game). Spawn each discarded enemy at the Ritual Site.

```text
card "01147" {
  ability objective:0 : forced {
    on seq.effect.move after

    when step.subject_kind == investigator
      && step.destination == location "01156"
    effects {
      seq.advance(card: source)
    }
  }

  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      seq.effect.shuffle(
        region: encounter_deck,
        from: encounter_discard
      )
      if count(investigators_in_game) >= 3 {
        let enemy_quota = 2
      } else {
        let enemy_quota = 1
      }
      repeat until !exists(encounter_deck) || count(enemy in encounter_discard) >= enemy_quota {
        seq.effect.discard_card(
          card: top_card(encounter_deck),
          destination: encounter_discard
        )
      }
      if exists(enemy in encounter_discard) {
        let discarded_enemies = enemy in encounter_discard
        repeat spawned_enemy in discarded_enemies {
          seq.encounter.spawn(
            enemy: spawned_enemy,
            investigator: lead_investigator,
            spawn_at: "01156"
          )
        }
      }
    }
  }
}
```

## 01148 Disrupting the Ritual · `action` + act advance

**EN**

> [action] Spend 1 clue: Test [willpower] (3) or [agility] (3). If you succeed, place 1 clue on this Act. <b>Objective</b> - If there are 2 clues per investigator on this Act, advance. <b>(→R1)</b>

```text
card "01148" {
  ability action:0 : action {
    costs {
      transfer_marker(
        kind: clue,
        amount: 1,
        from: triggerer,
        to: "$supply"
      )
    }
    effects {
      select ritual_skill from options("willpower", "agility")
      seq.skill_test(
        skill: ritual_skill,
        difficulty: 3,
        investigator: triggerer
      ) {
        in_st_7 {
          if success {
            transfer_marker(
              kind: clue,
              amount: 1,
              from: "$supply",
              to: source
            )
          }
        }
      }
    }
  }

  ability objective:0 : forced {
    on transfer_marker after

    when step.kind == clue
      && source.clues >= (count(investigators_in_game) * 2)
    effects {
      seq.advance(card: source)
    }
  }

  ability forced:0 : forced {
    on seq.advance resolve

    when subject == source
    effects {
      seq.scenario.resolution(resolution: "R1")
    }
  }
}
```

## 01104 The Gathering · 冒险参考卡混乱符号

**EN**

> **Easy / Standard (a)**: [skull]: -X. X is the number of [[Ghoul]] enemies at your location. [cultist]: -1. If you fail, take 1 horror. [tablet]: -2. If there is a [[Ghoul]] enemy at your location, take 1 damage.
> **Hard / Expert (b)**: [skull]: -2. If you fail, after this skill test, search the encounter deck and discard pile for a [[Ghoul]] enemy, and draw it. Shuffle the encounter deck. [cultist]: Reveal another token. If you fail, take 2 horror. [tablet]: -4. If there is a [[Ghoul]] enemy at your location, take 1 damage and 1 horror.

```text
card "01104" {
  ability skull:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == skull
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -count(enemy at performing.location traits ["Ghoul"])
      )
    }
  }

  ability cultist:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == cultist
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -1
      )
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        listener_fire: {
          flow_id: seq.skill_test,
          step: apply_results,
          slot: resolve
        }
      ) {
        if !success {
          seq.effect.deal(kind: horror, amount: 1, target: performing)
        }
      }
    }
  }

  ability tablet:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == tablet
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -2
      )
      if exists(enemy at performing.location traits ["Ghoul"]) {
        seq.effect.deal(kind: damage, amount: 1, target: performing)
      }
    }
  }

  ability skull:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == skull
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -2
      )
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        listener_fire: {
          flow_id: seq.skill_test,
          slot: after,
          timing_word: after
        }
      ) {
        if !success {
          seq.effect.search(
            deck: encounter_deck | encounter_discard,
            trait: "Ghoul",
            outcome: draw,
            investigator: performing
          )
          then
          seq.effect.shuffle(region: encounter_deck)
        }
      }
    }
  }

  ability cultist:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == cultist
    effects {
      seq.chaos.reveal(amount: 1, investigator: performing)
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        listener_fire: {
          flow_id: seq.skill_test,
          step: apply_results,
          slot: resolve
        }
      ) {
        if !success {
          seq.effect.deal(kind: horror, amount: 2, target: performing)
        }
      }
    }
  }

  ability tablet:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == tablet
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -4
      )
      if exists(enemy at performing.location traits ["Ghoul"]) {
        seq.effect.deal(kind: damage, amount: 1, target: performing)
        and
        seq.effect.deal(kind: horror, amount: 1, target: performing)
      }
    }
  }
}
```

## 01120 The Midnight Masks · 冒险参考卡混乱符号

**EN**

> **Easy / Standard (a)**: [skull]: -X. X is the highest number of doom on a [[Cultist]] enemy in play. [cultist]: -2. Place 1 doom on the nearest [[Cultist]] enemy. [tablet]: -3. If you fail, place 1 of your clues on your location.
> **Hard / Expert (b)**: [skull]: -X. X is the total number of doom in play. [cultist]: -2. Place 1 doom on each [[Cultist]] enemy in play. If there are no [[Cultist]] enemies in play, reveal another token. [tablet]: -4. If you fail, place all of your clues on your location.

```text
card "01120" {
  ability skull:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == skull
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -max(enemy in play traits ["Cultist"], it.doom)
      )
    }
  }

  ability cultist:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == cultist
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -2
      )
      if exists(enemy in play traits ["Cultist"]) {
        select nearest_cultist from enemy in play traits ["Cultist"] min_by shortest_distance(performing.location, it.location)
        transfer_marker(
          kind: doom,
          amount: 1,
          from: "$supply",
          to: nearest_cultist
        )
      }
    }
  }

  ability tablet:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == tablet
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -3
      )
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        listener_fire: {
          flow_id: seq.skill_test,
          step: apply_results,
          slot: resolve
        }
      ) {
        if !success && performing.clues > 0 {
          transfer_marker(
            kind: clue,
            amount: 1,
            from: performing,
            to: performing.location
          )
        }
      }
    }
  }

  ability skull:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == skull
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -sum(card in play, it.doom)
      )
    }
  }

  ability cultist:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == cultist
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -2
      )
      if exists(enemy in play traits ["Cultist"]) {
        repeat cultist_enemy in (enemy in play traits ["Cultist"]) {
          transfer_marker(
            kind: doom,
            amount: 1,
            from: "$supply",
            to: cultist_enemy
          )
        }
      } else {
        seq.chaos.reveal(amount: 1, investigator: performing)
      }
    }
  }

  ability tablet:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == tablet
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -4
      )
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        listener_fire: {
          flow_id: seq.skill_test,
          step: apply_results,
          slot: resolve
        }
      ) {
        if !success && performing.clues > 0 {
          transfer_marker(
            kind: clue,
            amount: performing.clues,
            from: performing,
            to: performing.location
          )
        }
      }
    }
  }
}
```

## 01142 The Devourer Below · 冒险参考卡混乱符号

**EN**

> **Easy / Standard (a)**: [skull]: -X. X is the number of [[Monster]] enemies in play. [cultist]: -2. Place 1 doom on the nearest enemy. [tablet]: -3. If there is a [[Monster]] enemy at your location, take 1 damage. [elder_thing]: -5. If there is an [[Ancient One]] enemy in play, reveal another token.
> **Hard / Expert (b)**: [skull]: -3. If you fail, after this skill test, search the encounter deck and discard pile for a [[Monster]] enemy, and draw it. Shuffle the encounter deck. [cultist]: -4. Place 2 doom on the nearest enemy. [tablet]: -5. If there is a [[Monster]] enemy at your location, take 1 damage and 1 horror. [elder_thing]: -7. If there is an [[Ancient One]] enemy in play, reveal another token.

```text
card "01142" {
  ability skull:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == skull
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -count(enemy in play traits ["Monster"])
      )
    }
  }

  ability cultist:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == cultist
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -2
      )
      if exists(enemy in play) {
        select nearest_enemy from enemy in play min_by shortest_distance(performing.location, it.location)
        transfer_marker(
          kind: doom,
          amount: 1,
          from: "$supply",
          to: nearest_enemy
        )
      }
    }
  }

  ability tablet:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == tablet
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -3
      )
      if exists(enemy at performing.location traits ["Monster"]) {
        seq.effect.deal(kind: damage, amount: 1, target: performing)
      }
    }
  }

  ability elder_thing:std : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == a
      && step.token_kind == elder_thing
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -5
      )
      if exists(enemy in play traits ["Ancient One"]) {
        seq.chaos.reveal(amount: 1, investigator: performing)
      }
    }
  }

  ability skull:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == skull
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -3
      )
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        listener_fire: {
          flow_id: seq.skill_test,
          slot: after,
          timing_word: after
        }
      ) {
        if !success {
          seq.effect.search(
            deck: encounter_deck | encounter_discard,
            trait: "Monster",
            outcome: draw,
            investigator: performing
          )
          then
          seq.effect.shuffle(region: encounter_deck)
        }
      }
    }
  }

  ability cultist:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == cultist
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -4
      )
      if exists(enemy in play) {
        select nearest_enemy from enemy in play min_by shortest_distance(performing.location, it.location)
        transfer_marker(
          kind: doom,
          amount: 2,
          from: "$supply",
          to: nearest_enemy
        )
      }
    }
  }

  ability tablet:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == tablet
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -5
      )
      if exists(enemy at performing.location traits ["Monster"]) {
        seq.effect.deal(kind: damage, amount: 1, target: performing)
        and
        seq.effect.deal(kind: horror, amount: 1, target: performing)
      }
    }
  }

  ability elder_thing:hard : forced {
    on seq.skill_test step apply_symbols resolve

    when source.face == b
      && step.token_kind == elder_thing
    effects {
      register(
        bearer: performing,
        lifetime: duration,
        duration: this_skill_test,
        stat: skill_value,
        op: add,
        value: -7
      )
      if exists(enemy in play traits ["Ancient One"]) {
        seq.chaos.reveal(amount: 1, investigator: performing)
      }
    }
  }
}
```
