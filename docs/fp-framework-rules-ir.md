# 框架规则 · 文本 IR

> **地位**：文本 IR 书写形（[fp-ability-ir-text.md](fp-ability-ir-text.md)）。JSON 只作装载形。
> **装载形**：[fp-framework-rules-ir.json](fp-framework-rules-ir.json)
> **原文对照**：[fp-framework-rules-translation.md](fp-framework-rules-translation.md)
> **体例**：每条能力一段源程序。问询不写入源程序；`candidates` 之后直接写确认后的结算。无额外条件省略 `when`。`limit` / `costs` 缺省即 `unlimited` / `[]`。
> **范围**：Setup、神话 / 调查 / 敌人 / 维护、抽取入手、交战、基本行动、借机攻击、检定、伤害击败。关键词另见 [fp-keyword-ir.md](fp-keyword-ir.md)。指令另见 [fp-instruction-ir.md](fp-instruction-ir.md)。
> **手续体**：框架单元的 `on … resolve` 是该命名流程（或具名步）自己的 RESOLVE 体，不是卡面监听。`framework:reaction_trigger` 的 `on response_window` 是响应窗自己的 RESOLVE 体。
> **区名**：移牌目的地写具体区。场上写 `play_area`。`in_play` / `out_of_play` 不是区名，不写进 `move_card` 的 `to`。`doom_in_play` / `clear_all_in_play` 是标记集合名，不是区。过渡区写 `transit`。起手弱点子区写 `opening_weakness`。调度旁置写 `mulligan_aside`。结算区写 `limbo`。区域用已有集合查询指出。席位区域写 `region in <区> host <调查员>`，查出的是区域对象。`move_card` 的 `to` 仍写区名。


## 尚未收入闭集的流程 id

下列 id 仍出现在本版源程序中，与活文档同源；本版不另铸闭集条目。

- `seq.setup.choose_investigators`
- `seq.setup.apply_trauma`
- `seq.setup.choose_lead`
- `seq.setup.shuffle_investigator_decks`
- `seq.setup.assemble_token_pool`
- `seq.setup.assemble_chaos_bag`
- `seq.campaign.resolve_outcome`
- `seq.setup.starting_resources`
- `seq.setup.opening_hands`
- `seq.setup.read_intro`
- `seq.setup.scenario_setup`
- `seq.setup.set_agenda_deck`
- `seq.setup.set_act_deck`
- `seq.setup.place_reference`
- `seq.setup.game_begins`
- `seq.effect.reveal`
- `seq.act_agenda.resolve_back`
- `seq.scenario.trigger_resolution`

---

## 目录

- SETUP_FORBID · 游戏设置期间禁显现与反应 · `forced` · 1 条
- SETUP_01 · 选定调查员 · `forced` · 1 条
- SETUP_02 · 放置创伤 · `forced` · 1 条
- SETUP_03 · 选定队长 · `forced` · 1 条
- SETUP_04 · 洗调查员牌库 · `forced` · 1 条
- SETUP_05 · 准备可用标记种类 · `forced` · 1 条
- SETUP_06 · 组混乱袋 · `forced` · 1 条
- SETUP_07 · 起始资源 · `forced` · 1 条
- SETUP_08 · 起手与调度 · `forced` · 1 条
- SETUP_09 · 读冒险导入 · `forced` · 1 条
- SETUP_10 · 冒险设置 · `forced` · 1 条
- SETUP_11 · 置密谋牌库 · `forced` · 1 条
- SETUP_12 · 置场景牌库 · `forced` · 1 条
- SETUP_13 · 置冒险参考卡 · `forced` · 1 条
- SETUP_14 · 游戏开始时 · `forced` · 1 条
- SETUP_LIFT · 卸下设置禁令后开局显现 · `forced` · 1 条
- ROUND_BEGIN · 轮开始 · `forced` · 1 条
- MYTHOS_1_1 · 神话开始 · `forced` · 1 条
- MYTHOS_1_2 · 放置毁灭 · `forced` · 1 条
- MYTHOS_1_3 · 检查毁灭阈值 · `forced` · 1 条
- AGENDA_ADVANCE · 密谋推进 · `forced` · 1 条
- MYTHOS_1_4 · 每位抽取遭遇 · `forced` · 1 条
- MYTHOS_1_5 · 神话结束 · `forced` · 1 条
- INV_2_1 · 调查开始 · `forced` · 1 条
- INV_2_2 · 下一位回合开始 · `forced` · 1 条
- INV_2_2_1 · 采取行动 · `forced` · 1 条
- INV_2_2_2 · 回合结束 · `forced` · 1 条
- INV_2_3 · 调查结束 · `forced` · 1 条
- ENEMY_3_1 · 敌人阶段开始 · `forced` · 1 条
- ENEMY_3_2 · 猎手与巡逻移动 · `forced` · 1 条
- ENEMY_3_3 · 已交战敌人攻击 · `forced` · 1 条
- ENEMY_3_4 · 敌人阶段结束 · `forced` · 1 条
- UPKEEP_4_1 · 维护开始 · `forced` · 1 条
- UPKEEP_4_2 · 翻迷你卡 · `forced` · 1 条
- UPKEEP_4_3 · 重整 · `forced` · 1 条
- UPKEEP_4_4 · 抽取并获得资源 · `forced` · 1 条
- UPKEEP_4_5 · 检查手牌上限 · `forced` · 1 条
- UPKEEP_4_6 · 维护结束 · `forced` · 1 条
- ROUND_END · 轮结束 · `forced` · 1 条
- DRAW · 抽牌 · `forced` · 1 条
- MULLIGAN · 调度 · `forced` · 1 条
- TRANSIT_OPENING_WEAKNESS · 过渡区弱点入子区 · `forced` · 1 条
- ENTER_HAND · 入手与显现 · `forced` · 1 条
- EFFECT_REVELATION · 直接结算显现 · `forced` · 1 条
- INITIATION · 发起 · `forced` · 1 条
- PERFORM · 发起内结算体 · `forced` · 1 条
- LIMBO_FOLLOW · 结算区后续处理 · `forced` · 1 条
- REACTION_TRIGGER · 响应窗逐条触发反应 · `forced` · 1 条
- SPAWN · 生成 · `forced` · 1 条
- ENGAGE_AUTO · 自动接战 · `forced` · 1 条
- ENGAGE_CORE · 接战核 · `forced` · 1 条
- ENGAGE_ACT · 接战行动 · `action` · 1 条
- ACTION_DRAW · 抽取行动 · `action` · 1 条
- ACTION_RESOURCE · 资源行动 · `action` · 1 条
- ACTION_MOVE · 移动行动 · `action` · 1 条
- ACTION_INVESTIGATE · 调查行动 · `action` · 1 条
- ACTION_EVADE · 躲避行动 · `action` · 1 条
- ACTION_FIGHT · 战斗行动 · `action` · 1 条
- ENEMY_ATTACK · 敌人攻击 · `forced` · 1 条
- ST · 检定外层 · `forced` · 1 条
- ST_1 · 开始 · `forced` · 1 条
- ST_2 · 投入 · `forced` · 1 条
- ST_3 · 揭示混乱标记 · `forced` · 1 条
- ST_4 · 结算符号 · `forced` · 1 条
- ST_5 · 合计技能值 · `forced` · 1 条
- ST_6 · 判定成败 · `forced` · 1 条
- ST_7 · 应用结果 · `forced` · 1 条
- ST_8 · 检定结束 · `forced` · 1 条
- DEAL · 造成伤害与恐惧 · `forced` · 1 条
- DEFEAT · 击败 · `forced` · 1 条
- ELIM · 淘汰 · `forced` · 1 条
- REVEAL_LOC · 揭示地点 · `forced` · 1 条
- RESOLUTION · 结局 · `forced` · 1 条

---

## SETUP_FORBID · 游戏设置期间禁显现与反应 · `forced`

游戏设置期间禁止显现和反应能力触发。本手续订 `(seq.setup.choose_investigators, when)`，在 Setup 1 开始时挂上 gate。寿命 `while_setup`：Setup 1 开始到 Setup 14「游戏开始时」结束。寿命本身不卸 gate。卸下见 `SETUP_LIFT`。

```text
ability framework:setup_forbid : forced {
  on seq.setup.choose_investigators when

  effects {
    register(
      gate: forbid_revelation,
      lifetime: while_setup
    )
    and
    register(
      gate: forbid_reaction,
      lifetime: while_setup
    )
  }
}
```

## SETUP_01 · 选定调查员 · `forced`

**EN**

> 1. Choose investigators. Each player chooses an investigator and places that investigator’s card in their play area. (Note that players must each choose a different investigator to play.)

选定调查员，不是只移一张牌。每位玩家是本单元的 `controller`。候选池是本剧本该玩家可选的调查员卡 `campaign_investigator_cards`：剧本进行中已登记且未阵亡、未发疯的那一名；尚未登记或须换人时，是本场仍可选、且未在本剧本阵亡或发疯的调查员卡。不是收藏里每一张类型为调查员的牌，也不是已经放入场面的调查员。确认后，该卡进入该玩家的场面。

放置完成后，本手续进入 after。after 窗开火订在 `(seq.setup.choose_investigators, after)` 上的卡面能力。该调查员自己的 setup 就是订这条 after 的强制能力；框架不另加 after 单元，也不调用 `seq.perform`。

有 Setup 正文的调查员卡，setup 是该卡自己的强制能力：`on seq.setup.choose_investigators after`，`when (investigator controls subject) == controller`，`effects` 是该卡 Setup 段译出的效果组合，与其它卡面强制能力同形。Revised Core 已查 01501 Roland Banks、01502 Daisy Walker、01503 "Skids" O'Toole、01504 Agnes Baker、01505 Wendy Adams：没有 Setup 正文，本版不装调查员 setup 能力，也不写假正文。没有订户时，after 窗没有 setup 可跑。

```text
ability framework:setup_01 : forced {
  on seq.setup.choose_investigators resolve

  effects {
    let already_placed = card
      card_types ["investigator"]
      in play_area
    candidates picked_investigator from campaign_investigator_cards
      other_than already_placed
    move_card(card: picked_investigator, to: play_area)
  }
}
```

## SETUP_02 · 放置创伤 · `forced`

**EN**

> 2. Take trauma damage/horror. In campaign play, each player places damage equal to their physical trauma, and horror equal to their mental trauma, on their investigator card.

```text
ability framework:setup_02 : forced {
  on seq.setup.apply_trauma resolve

  effects {
    seq.effect.deal(
      kind: damage,
      amount: char(controller, physical_trauma),
      target: controller,
      direct: true
    )
    and
    seq.effect.deal(
      kind: horror,
      amount: char(controller, mental_trauma),
      target: controller,
      direct: true
    )
  }
}
```

## SETUP_03 · 选定队长 · `forced`

**EN**

> 3. Choose lead investigator. Choose a player to be the lead investigator for this game. That player takes the lead investigator token.

Grimoire 写 *for this game*。队长的 Registration 跟剧本走，不跟本场场面走：`lifetime: while_in_campaign`。离场或单场结束不卸队长。淘汰后重选见 `ELIM`，同一寿命。

```text
ability framework:setup_03 : forced {
  on seq.setup.choose_lead resolve

  effects {
    candidates lead_investigator from investigator
    register(
      lifetime: while_in_campaign,
      stat: lead,
      bearer: lead_investigator
    )
  }
}
```

## SETUP_04 · 洗调查员牌库 · `forced`

**EN**

> 4. Assemble and shuffle investigator decks.

组牌库是桌外构筑。本步 RESOLVE 洗每位调查员的牌库。

```text
ability framework:setup_04 : forced {
  on seq.setup.shuffle_investigator_decks resolve

  effects {
    repeat setup_investigator in each(investigator) {
      seq.effect.shuffle(region: region in investigator_deck host setup_investigator)
    }
  }
}
```

## SETUP_05 · 准备可用标记种类 · `forced`

**EN**

> 5. Assemble token pool.

Grimoire 原文是把伤害、恐惧、线索/毁灭、资源与连接标记放到伸手可及处。本步在引擎里不是摆实体堆。它一次写入本场就绪可用的标记种类集，从本版已搬标记的种类闭集收成本场要用的子集，缩小当前枚举。只准备就绪种类，不发放标记。本场进行中，同一 `stat` 可再 register，种类集扩大。连接标记不是结算种类，不进本集。

本版 `transfer_marker` 已用的种类全部进入就绪集，含 schema 当作标记种类的 `action`：`damage` · `horror` · `clue` · `doom` · `resource` · `action` · `ammo` · `charge` · `secret` · `supply`。本场特殊种类取集合 `scenario_special_types`：本场冒险设置实际给出的特殊种类。该冒险若不给出特殊种类，查询结果才是空集。框架步不写死空集。两次集合写在同一次 register 里。寿命：`while_in_game`。进行中可再 register，种类集扩大。

```text
ability framework:setup_05 : forced {
  on seq.setup.assemble_token_pool resolve

  effects {
    register(
      lifetime: while_in_game,
      stat: token_types,
      value: [
        damage, horror, clue, doom, resource,
        action, ammo, charge, secret, supply
      ],
      scenario_special_types: scenario_special_types
    )
  }
}
```

## SETUP_06 · 组混乱袋 · `forced`

**EN**

> 6. Assemble the chaos bag. Place the chaos tokens as indicated by the campaign setup instructions into the chaos bag.

```text
ability framework:setup_06 : forced {
  on seq.setup.assemble_chaos_bag resolve

  effects {
    seq.campaign.resolve_outcome(entry: chaos_bag_setup)
  }
}
```

## SETUP_07 · 起始资源 · `forced`

**EN**

> 7. Collect starting resources. Each investigator gains 5 resources from the token pool.

```text
ability framework:setup_07 : forced {
  on seq.setup.starting_resources resolve

  effects {
    seq.effect.gain_resource(amount: 5, investigator: each(investigator))
  }
}
```

## SETUP_08 · 起手与调度 · `forced`

**EN**

> 8. Draw opening hands. Each player draws 5 cards. Each player may mulligan any cards in their opening hand once.
>
> Each weakness card drawn during this step is ignored, set aside (without resolving it), and replaced by drawing another card from the deck. Upon completion of this step, shuffle each of the set-aside weakness cards back into their owner’s deck.

本步调用通用调度序列 `seq.mulligan`。起手抽牌走完整 `seq.draw`，加入手牌是这次抽牌的一部分。进入过渡区的弱点移入 `opening_weakness`，该区的牌不入手、不结算显现。游戏设置期间 `forbid_revelation` 挡住显现发起。调度、补抽和一次洗回都在该序列内。`seq.draw` 只写已登记参数。

```text
ability framework:setup_08 : forced {
  on seq.setup.opening_hands resolve

  effects {
    seq.mulligan(
      investigator: controller,
      amount: 5
    )
  }
}
```

## SETUP_09 · 读冒险导入 · `forced`

**EN**

> 9. Read the scenario introduction in the campaign guide.

```text
ability framework:setup_09 : forced {
  on seq.setup.read_intro resolve

  effects {
    seq.campaign.resolve_outcome(entry: scenario_intro)
  }
}
```

## SETUP_10 · 冒险设置 · `forced`

**EN**

> 10. Perform the scenario setup instructions in the campaign guide.

```text
ability framework:setup_10 : forced {
  on seq.setup.scenario_setup resolve

  effects {
    seq.campaign.resolve_outcome(entry: scenario_setup)
  }
}
```

## SETUP_11 · 置密谋牌库 · `forced`

**EN**

> 11. Set agenda deck. Assemble the agenda deck in sequential order, with the art side faceup, so that “agenda 1a” is on top. Read the story text on agenda 1a.

```text
ability framework:setup_11 : forced {
  on seq.setup.set_agenda_deck resolve

  effects {
    let agenda_cards = card in set_aside card_types ["agenda"]
    set_face(card: agenda_cards, face: a)
    then
    move_card(card: agenda_cards, to: agenda_deck)
  }
}
```

## SETUP_12 · 置场景牌库 · `forced`

**EN**

> 12. Set act deck. Assemble the act deck in sequential order, with the art side faceup, so that “act 1a” is on top.

```text
ability framework:setup_12 : forced {
  on seq.setup.set_act_deck resolve

  effects {
    let act_cards = card in set_aside card_types ["act"]
    set_face(card: act_cards, face: a)
    then
    move_card(card: act_cards, to: act_deck)
  }
}
```

## SETUP_13 · 置冒险参考卡 · `forced`

**EN**

> 13. Place the scenario reference card next to the agenda deck.

```text
ability framework:setup_13 : forced {
  on seq.setup.place_reference resolve

  effects {
    let reference_card = card in set_aside card_types ["scenario_reference"]
    set_face(card: reference_card, face: a)
    then
    move_card(card: reference_card, to: scenario_reference)
  }
}
```

## SETUP_14 · 游戏开始时 · `forced`

**EN**

> 14. Resolve any “When the game begins” abilities.

```text
ability framework:setup_14 : forced {
  on seq.setup.game_begins when

  effects {
    pass
  }
}
```

## SETUP_LIFT · 卸下设置禁令后开局显现 · `forced`

Setup 14「游戏开始时」结束后结算一次。本手续订 `(seq.setup.game_begins, after)`。正文用 Then：先卸下 `while_setup`，再按玩家顺序结算手里的显现。开局显现写在卸下之后，不另订一条相同 after 钩。不订 `seq.enter_hand`，也不走抽出后的入手显现路径。

```text
ability framework:setup_lift : forced {
  on seq.setup.game_begins after

  effects {
    unregister(lifetime: while_setup)
    then
    repeat current_investigator in each(investigator) order player_order {
      seq.effect.revelation(investigator: current_investigator)
    }
  }
}
```

## ROUND_BEGIN · 轮开始 · `forced`

**EN**

> As this is the first framework event of the round, it also formalizes the beginning of a new game round.

一轮开始订独立信封 `seq.round step round_begins`，不绑在 `seq.mythos` 上。第一轮一轮游标直接从调查阶段开始，神话阶段整段不进入。

```text
ability framework:round_begin : forced {
  on seq.round step round_begins resolve

  effects {
    if step.round == 1 {
      seq.investigation()
    } else {
      seq.mythos()
    }
  }
}
```

## MYTHOS_1_1 · 神话开始 · `forced`

**EN**

> 1.1 Mythos phase begins.

```text
ability framework:mythos_1_1 : forced {
  on seq.mythos step phase_begins resolve

  effects {
    pass
  }
}
```

## MYTHOS_1_2 · 放置毁灭 · `forced`

**EN**

> 1.2 Place 1 doom on the current agenda. Take 1 doom from the token pool, and place it on the current agenda card.

```text
ability framework:mythos_1_2 : forced {
  on seq.mythos step place_doom resolve

  effects {
    transfer_marker(
      kind: doom,
      amount: 1,
      from: "$supply",
      to: current_agenda
    )
  }
}
```

## MYTHOS_1_3 · 检查毁灭阈值 · `forced`

**EN**

> 1.3 Check doom threshold. Compare the total number of doom in play with the doom threshold of the current agenda. If the value of doom in play equals or exceeds the doom threshold, the agenda deck advances.

```text
ability framework:mythos_1_3 : forced {
  on seq.mythos.check_doom_threshold resolve

  when proj(current_agenda, has_objective) != true
  effects {
    if count(doom_in_play) >= char(current_agenda, doom_threshold) {
      seq.advance()
    }
  }
}
```

## AGENDA_ADVANCE · 推进 · `forced`

**EN**

> When the agenda deck advances, remove all doom from play, returning them to the token pool. Turn the current agenda over, read the story text, and follow any advancement instructions. Unless otherwise directed, the front side of the next sequential agenda card becomes the new current agenda, and the advancing agenda is simultaneously removed from the game.

场景与密谋共用 `seq.advance`。推进密谋时先清空场上全部毁灭标记回供应池；推进场景时清空当前场景上的线索标记回供应池。

```text
ability framework:agenda_advance : forced {
  on seq.advance resolve

  effects {
    if proj(subject, card_type) == agenda {
      repeat doom_card in (card in play_area) {
        if char(doom_card, doom) > 0 {
          transfer_marker(
            kind: doom,
            amount: char(doom_card, doom),
            from: doom_card,
            to: "$supply"
          )
        }
      }
      seq.act_agenda.resolve_back(kind: agenda)
      then {
        move_card(card: current_agenda, to: removed_from_game)
        and {
          set_face(card: next_agenda, face: a)
          then
          move_card(card: next_agenda, to: current_agenda)
        }
      }
    } else {
      if char(current_act, clues) > 0 {
        transfer_marker(
          kind: clue,
          amount: char(current_act, clues),
          from: current_act,
          to: "$supply"
        )
      }
      seq.act_agenda.resolve_back(kind: act)
      then {
        move_card(card: current_act, to: removed_from_game)
        and {
          set_face(card: next_act, face: a)
          then
          move_card(card: next_act, to: current_act)
        }
      }
    }
  }
}
```

## MYTHOS_1_4 · 每位抽取遭遇 · `forced`

**EN**

> 1.4 Each investigator draws 1 encounter card. In player order, each investigator draws the top card of the encounter deck, resolves any revelation abilities on the card, and follows the instructions below based on the card’s type.

```text
ability framework:mythos_1_4 : forced {
  on seq.mythos step draw_encounter resolve

  effects {
    repeat mythos_investigator in each(investigator) order player_order {
      seq.draw(
        amount: 1,
        investigator: mythos_investigator,
        source: encounter_deck
      )
    }
  }
}
```

## MYTHOS_1_5 · 神话结束 · `forced`

**EN**

> 1.5 Mythos phase ends.

```text
ability framework:mythos_1_5 : forced {
  on seq.mythos step phase_ends resolve

  effects {
    unregister(lifetime: end_of_phase)
  }
}
```

## INV_2_1 · 调查开始 · `forced`

**EN**

> 2.1 Investigation phase begins.

```text
ability framework:inv_2_1 : forced {
  on seq.investigation step phase_begins resolve

  effects {
    pass
  }
}
```

## INV_2_2 · 下一位回合开始 · `forced`

**EN**

> 2.2 Next investigator’s turn begins. The investigators choose among themselves who will take this turn. At the beginning of their turn, each investigator gains three actions.

```text
ability framework:inv_2_2 : forced {
  on seq.investigation step turn_begins resolve

  effects {
    candidates next_turn_investigator from investigator
    transfer_marker(
      kind: action,
      amount: 3,
      from: "$supply",
      to: next_turn_investigator
    )
  }
}
```

## INV_2_2_1 · 采取行动 · `forced`

**EN**

> 2.2.1 Investigator takes an action, if able. After an investigator takes an action, return to the previous player window.

```text
ability framework:inv_2_2_1 : forced {
  on seq.investigation step take_action resolve

  when controller == active_investigator
  effects {
    candidates chosen_action from options("draw", "gain_resource", "activate", "play", "move", "investigate", "engage", "evade", "fight", "parley", "resign", "end_turn")
    if chosen_action == end_turn {
      seq.investigation(step: turn_ends)
    } else {
      seq.initiation(action_type: chosen_action)
    }
  }
}
```

## INV_2_2_2 · 回合结束 · `forced`

**EN**

> 2.2.2 Investigator’s turn ends. … they forfeit all remaining actions.

```text
ability framework:inv_2_2_2 : forced {
  on seq.investigation step turn_ends resolve

  effects {
    if char(active_investigator, actions_remaining) > 0 {
      transfer_marker(
        kind: action,
        amount: char(active_investigator, actions_remaining),
        from: active_investigator,
        to: "$supply"
      )
    }
  }
}
```

## INV_2_3 · 调查结束 · `forced`

**EN**

> 2.3 Investigation phase ends.

```text
ability framework:inv_2_3 : forced {
  on seq.investigation step phase_ends resolve

  effects {
    unregister(lifetime: end_of_phase)
  }
}
```

## ENEMY_3_1 · 敌人阶段开始 · `forced`

**EN**

> 3.1 Enemy phase begins.

```text
ability framework:enemy_3_1 : forced {
  on seq.enemy step phase_begins resolve

  effects {
    pass
  }
}
```

## ENEMY_3_2 · 猎手与巡逻移动 · `forced`

**EN**

> 3.2 Hunter and patrol enemies move. Resolve the hunter and patrol keywords for each ready, unengaged enemy that has one of those keywords.

猎手与巡逻移动由各自关键词能力订 `(seq.enemy, step: hunter_move, at)` 开火；本具名步打开该窗口。

```text
ability framework:enemy_3_2 : forced {
  on seq.enemy step hunter_move resolve

  effects {
    pass
  }
}
```

## ENEMY_3_3 · 已交战敌人攻击 · `forced`

**EN**

> 3.3 Next investigator resolves engaged enemy attacks. Each ready, engaged enemy makes an attack against the investigator to which it is engaged. … exhaust the enemy.

```text
ability framework:enemy_3_3 : forced {
  on seq.enemy step engaged_attacks resolve

  effects {
    repeat until count(enemy exhausted false engaged_with step.investigator keyword_exclude ["massive"]) == 0 {
      {
        candidates attack_order from enemy exhausted false engaged_with step.investigator keyword_exclude ["massive"]
        seq.enemy.attack(
          attack_kind: phase,
          enemy: attack_order,
          investigator: step.investigator
        )
      }
      then
      seq.effect.exhaust(card: attack_order)
    }
  }
}
```

## ENEMY_3_4 · 敌人阶段结束 · `forced`

**EN**

> 3.4 Enemy phase ends.

```text
ability framework:enemy_3_4 : forced {
  on seq.enemy step phase_ends resolve

  effects {
    unregister(lifetime: end_of_phase)
  }
}
```

## UPKEEP_4_1 · 维护开始 · `forced`

**EN**

> 4.1 Upkeep phase begins.

```text
ability framework:upkeep_4_1 : forced {
  on seq.upkeep step phase_begins resolve

  effects {
    pass
  }
}
```

## UPKEEP_4_2 · 翻迷你卡 · `forced`

**EN**

> 4.2 Flip mini-cards or tokens. Flip each investigator’s mini-card or investigator token back to its active side.

```text
ability framework:upkeep_4_2 : forced {
  on seq.upkeep step flip_mini_cards resolve

  effects {
    seq.effect.ready(card: each(investigator))
  }
}
```

## UPKEEP_4_3 · 重整 · `forced`

**EN**

> 4.3 Ready exhausted cards. Simultaneously ready each exhausted card.

```text
ability framework:upkeep_4_3 : forced {
  on seq.upkeep step ready_exhausted resolve

  effects {
    seq.effect.ready(card: card exhausted true)
  }
}
```

## UPKEEP_4_4 · 抽取并获得资源 · `forced`

**EN**

> 4.4 Each investigator draws 1 card and gains 1 resource. In player order, each investigator draws 1 card. Once those cards have been drawn, each investigator gains 1 resource.

```text
ability framework:upkeep_4_4 : forced {
  on seq.upkeep step draw_and_resource resolve

  effects {
    repeat upkeep_investigator in each(investigator) order player_order {
      seq.draw(
        amount: 1,
        investigator: upkeep_investigator,
        source: region in investigator_deck host upkeep_investigator
      )
    }
    then
    seq.effect.gain_resource(
      amount: 1,
      investigator: each(investigator),
      order: player_order
    )
  }
}
```

## UPKEEP_4_5 · 检查手牌上限 · `forced`

**EN**

> 4.5 Each investigator checks hand size. In player order, each investigator with more than 8 cards in hand chooses and discards cards from their hand until they have 8 cards remaining.

```text
ability framework:upkeep_4_5 : forced {
  on seq.upkeep step check_hand_size resolve

  when count(card in (region in hand host controller)) > 8
  effects {
    candidates discard_to_limit from card in (region in hand host controller)
    seq.effect.discard_card(
      from: hand,
      cards: discard_to_limit,
      destination: region in investigator_discard host controller
    )
  }
}
```

## UPKEEP_4_6 · 维护结束 · `forced`

**EN**

> 4.6 Upkeep phase ends.

维护阶段结束。一轮结束与本步解耦，另订 `seq.round step round_ends`，避免跳过维护阶段时丢失一轮结束时点。

```text
ability framework:upkeep_4_6 : forced {
  on seq.upkeep step phase_ends resolve

  effects {
    unregister(lifetime: end_of_phase)
  }
}
```

## ROUND_END · 轮结束 · `forced`

**EN**

> As the upkeep phase is the final phase in the round, this step also formalizes the end of the round. Any active “until the end of the round” lasting effects expire at this time.

一轮结束订独立信封 `seq.round step round_ends`。*At the end of the round* 能力订 `on seq.round step round_ends at`。

```text
ability framework:round_end : forced {
  on seq.round step round_ends resolve

  effects {
    unregister(lifetime: until_end_of_round)
  }
}
```

## DRAW · 抽牌 · `forced`

**EN**

> When a player is instructed to draw one or more cards, those cards are drawn from the top of their investigator deck and added to their hand. If an investigator with an empty deck needs to draw, that investigator immediately shuffles their discard pile back into their deck, then draws the card and takes one horror. If an investigator would draw from an empty deck and has no cards in their discard pile, that investigator is immediately defeated and suffers 1 mental trauma.

抽牌按来源抽出，进入过渡区，再加入手牌。加入手牌是这次抽牌的一部分，走 `seq.enter_hand`。按 `step.amount` 逐张抽完。空库规则跟来源走。调查员牌库抽空洗回后受到的 1 点恐惧按普通恐惧结算。牌若已离开过渡区，不再入手。不读 `causing_flow`。不另订抽出后后续。结算后仍停在结算区的牌，后续处理见 `LIMBO_FOLLOW`。

```text
ability framework:draw : forced {
  on seq.draw resolve

  effects {
    repeat step.amount {
      if step.source == investigator_deck && count(card in (region in investigator_deck host step.investigator)) == 0 {
        if count(card in (region in investigator_discard host step.investigator)) == 0 {
          seq.effect.defeat(investigator: step.investigator)
        } else {
          seq.effect.shuffle(
            region: region in investigator_deck host step.investigator,
            from: region in investigator_discard host step.investigator
          )
          and
          seq.effect.deal(
            kind: horror,
            amount: 1,
            target: step.investigator
          )
        }
      } else {
        if step.source == encounter_deck && count(encounter_deck) == 0 && count(encounter_discard) > 0 {
          seq.effect.shuffle(
            region: encounter_deck,
            from: encounter_discard
          )
        }
      }
      if !(step.source == investigator_deck && count(card in (region in investigator_deck host step.investigator)) == 0 && count(card in (region in investigator_discard host step.investigator)) == 0) {
        move_card(card: subject, to: transit)
        then
        if subject in transit {
          seq.enter_hand(card: subject, investigator: step.investigator)
        } else {
          empty
        }
      }
    }
  }
}
```

## MULLIGAN · 调度 · `forced`

**EN**

> After a player draws a starting hand during setup, that player has a single opportunity to declare a mulligan on any number of the drawn cards they do not wish to keep in their starting hand. These cards are set aside, and an equivalent number of cards are drawn and added to the player’s starting hand. The set-aside cards are then shuffled back into the player’s deck.
>
> As when drawing a starting hand, if a weakness is drawn while taking a mulligan, set it aside, and draw another card in its place. It will be shuffled back into the player’s deck along with any other cards set aside during this process.

通用调度序列。参数 `investigator` / `amount`。本序列内抽牌走完整 `seq.draw`，加入手牌是这次抽牌的一部分。进入过渡区的弱点自动移入 `opening_weakness`，因此不入手、不结算显现。游戏设置期间 `forbid_revelation` 挡住显现发起。每次先调用 `seq.draw`，再检查：该调查员手牌张数达到这次要求则停；未到且这次抽牌后仍双空，则 `seq.draw` 已走空库击败后停。不得在调用抽牌前因双空停。调度可选，允许空选。非空选时把选出的牌移到 `mulligan_aside`，再抽到起手张数。空选时不旁置、不补抽。结束时把 `opening_weakness` 与 `mulligan_aside` 一次洗回该调查员牌库。

```text
ability framework:mulligan : forced {
  on seq.mulligan resolve

  effects {
    repeat until count(card in (region in hand host step.investigator)) == step.amount
        || (count(card in (region in investigator_deck host step.investigator)) == 0 && count(card in (region in investigator_discard host step.investigator)) == 0) {
      seq.draw(
        amount: 1,
        investigator: step.investigator,
        source: region in investigator_deck host step.investigator
      )
    }
    then {
      candidates mulligan_cards from card in (region in hand host step.investigator)
      if count(mulligan_cards) == 0 {
        empty
      } else {
        move_card(card: mulligan_cards, to: mulligan_aside)
        then
        repeat until count(card in (region in hand host step.investigator)) == step.amount
            || (count(card in (region in investigator_deck host step.investigator)) == 0 && count(card in (region in investigator_discard host step.investigator)) == 0) {
          seq.draw(
            amount: 1,
            investigator: step.investigator,
            source: region in investigator_deck host step.investigator
          )
        }
      }
    }
    then {
      let set_aside_together = union(
        card in (region in opening_weakness host step.investigator),
        card in (region in mulligan_aside host step.investigator)
      )
      if count(set_aside_together) == 0 {
        empty
      } else {
        seq.effect.shuffle(
          region: region in investigator_deck host step.investigator,
          from: set_aside_together
        )
      }
    }
  }
}
```

## TRANSIT_OPENING_WEAKNESS · 过渡区弱点入子区 · `forced`

本手续订 `(move_card, after)`。`seq.mulligan` 期间，牌进入过渡区且是弱点时，自动移入 `opening_weakness`。`opening_weakness` 里的牌不结算显现。

```text
ability framework:transit_opening_weakness : forced {
  on move_card after

  when step.destination == transit
    && step.causing_flow == "seq.mulligan"
    && proj(subject, is_weakness) == true
  effects {
    move_card(card: subject, to: opening_weakness)
  }
}
```

## ENTER_HAND · 入手与显现 · `forced`

**EN**

> Revelation abilities … trigger when the card on which they are printed is drawn. When a weakness card enters an investigator’s hand by any means, that investigator must immediately resolve any revelation ability on that card as if it were just drawn.

显现触发入口。先读已挂改道 `skip_public_reveal`：挂上则跳过公开揭示；未挂则调用 `seq.effect.reveal` 公开揭示。`opening_weakness` 里的牌不结算显现。其余牌若印刷带显现，本手续调用 `seq.initiation(card: subject, ability_kind: revelation, investigator: step.investigator)`。`has_revelation` 只读印刷显现。隐秘自带的显现不是印刷显现：没有印刷显现时，由 `hidden:secret_revelation` 在入手时发起；已有印刷显现时，本手续只发起这一次。入手开始时牌可以还在 `transit`。不要因为牌在 `transit` 就跳过显现。调度抽牌仍走本手续。游戏设置期间显现发起由 `forbid_revelation` 拦住。`opening_weakness` 里的牌不结算显现。发起成功的显现进入 `limbo` 并结算。没有结算、仍停在 `transit` 的牌不进结算区：有印刷显现但发起未把它移入 `limbo` 时入手；挂着 `skip_default_g4` 的牌不因本手续直接入手；无显现时按类型处理，敌人生成，诡计按归属弃置，其余入手。生成与弃置跟这次入手的 `step.investigator`。结算后仍停在 `limbo` 的牌由 `LIMBO_FOLLOW` 处理。

```text
ability framework:enter_hand : forced {
  on seq.enter_hand resolve

  effects {
    if subject in opening_weakness {
      empty
    } else {
      if proj(subject, skip_public_reveal) == true {
        pass
      } else {
        seq.effect.reveal(card: subject)
      }
      then
      if proj(subject, has_revelation) == true {
        seq.initiation(card: subject, ability_kind: revelation, investigator: step.investigator)
      } else {
        pass
      }
      then
      if subject in transit {
        if proj(subject, has_revelation) == true {
          move_card(card: subject, to: hand)
        } else {
          if proj(subject, skip_default_g4) == true {
            pass
          } else {
            if proj(subject, card_type) == enemy {
              seq.encounter.spawn(enemy: subject, investigator: step.investigator)
            } else {
              if proj(subject, card_type) == treachery {
                if subject in card owned_by step.investigator {
                  seq.effect.discard_card(card: subject, destination: region in investigator_discard host step.investigator)
                } else {
                  seq.effect.discard_card(card: subject, destination: encounter_discard)
                }
              } else {
                move_card(card: subject, to: hand)
              }
            }
          }
        }
      } else {
        pass
      }
    }
  }
}
```

## EFFECT_REVELATION · 直接结算显现 · `forced`

直接结算显现入口。结算 `step.investigator` 手里带印刷显现的牌。参数只有一名具体调查员。不订 `seq.enter_hand`。对该调查员手里带印刷显现的牌，各调用一次 `seq.initiation(card: revelation_card, ability_kind: revelation, investigator: step.investigator)`。开局时本入口由 `SETUP_LIFT` 在卸下之后调用。

```text
ability framework:effect_revelation : forced {
  on seq.effect.revelation resolve

  effects {
    let hand_revelations = card
      in (region in hand host step.investigator)
      has_revelation true
    if count(hand_revelations) == 0 {
      empty
    } else {
      repeat revelation_card in hand_revelations {
        seq.initiation(card: revelation_card, ability_kind: revelation, investigator: step.investigator)
      }
    }
  }
}
```

## INITIATION · 发起 · `forced`

`seq.initiation` 自己的 RESOLVE 体。这次要发起的能力：调用给出 `card` + `ability_kind` 时取该牌上该种类能力；否则取这次发起正在处理的那条能力。`forbid_revelation` 挂在显现发起上。`forbid_reaction` 挂在反应发起上。打出、激活、免费触发、基本行动的发起上没有这两道设置门。

先读这次发起上已挂的 gate。`gate_mounted == true` 则不发起，也不计 `limit`。通过后再读 `step.limit_remaining`：为 `0` 则不发起；否则发起并 `consume_limit`。剩余大于 `0` 时减 1；为 `-1` 时剩余仍为 `-1`。发起成功后，若这次是显现，且牌在 `hand` 或 `transit`，先移入结算区 `limbo`。然后才 `seq.perform`，并带上这次的 `action_type` 与 `investigator`。结算后若仍在 `limbo`，由 `LIMBO_FOLLOW` 做后续，不在本手续回到手牌。发起和显现结算都是这次显现的计入点；这次已在发起时扣过，同一次不再扣第二遍。

```text
ability framework:initiation : forced {
  on seq.initiation resolve

  effects {
    if gate_mounted == true {
      empty
    } else {
      if step.limit_remaining == 0 {
        empty
      } else {
        consume_limit()
        then
        if step.ability_kind == revelation {
          if step.card in hand {
            move_card(card: step.card, to: limbo)
          } else {
            if step.card in transit {
              move_card(card: step.card, to: limbo)
            } else {
              pass
            }
          }
        } else {
          pass
        }
        then
        seq.perform(card: step.card, ability_kind: step.ability_kind, action_type: step.action_type, investigator: step.investigator)
      }
    }
  }
}
```

## PERFORM · 发起内结算体 · `forced`

`seq.perform` 自己的 RESOLVE 体。这次能力已经发起。调用给出 `card` + `ability_kind` 时取该牌上该种类能力；否则取这次发起正在结算的那条能力。先 `pay_costs` 结算这次能力的 costs。付费之后、效果之前，若这次带有会引发借机的行动类型，结算借机攻击。然后 `resolve_effects` 结算这次被发起能力的 effects。基本行动的 effects 写在对应 `action:*` 单元里，由本步 `resolve_effects` 结算；这些单元不订 `seq.perform`。发起和显现结算都是这次显现的计入点。同一次已在发起时 `consume_limit`，本手续不再扣。发起已被 gate 拦住时不会进入本手续，因此不计。

```text
ability framework:perform : forced {
  on seq.perform resolve

  effects {
    pay_costs
    then
    if step.action_type != "none"
      && !(step.action_type == fight
        || step.action_type == evade
        || step.action_type == parley
        || step.action_type == resign) {
      repeat aoo_enemy in (enemy exhausted false engaged_with step.investigator) {
        seq.enemy.attack(
          attack_kind: opportunity,
          enemy: aoo_enemy,
          investigator: step.investigator,
          exhaust_after: false
        )
      }
    } else {
      pass
    }
    then
    resolve_effects
  }
}
```

## LIMBO_FOLLOW · 结算区后续处理 · `forced`

任何结算结束后，若牌仍停在结算区 `limbo`，由框架做后续。本手续订 `(seq.perform, after)`。没有结算的牌不进结算区，也不走本手续。

后续正文：先读已挂改道 `skip_default_g4`。挂上则跳过生成与弃置；若仍在 `limbo`，秘密移入手牌。未挂上则按类型：敌人生成；诡计按归属弃置，玩家卡进该席位弃牌堆查询，其余进 `encounter_discard`。生成与弃置跟这次结算的调查员。其余仍停在 `limbo` 的牌移入手牌。

```text
ability framework:limbo_follow : forced {
  on seq.perform after

  when subject in limbo
  effects {
    if proj(subject, skip_default_g4) == true {
      if subject in limbo {
        move_card(card: subject, to: hand)
      } else {
        empty
      }
    } else {
      if proj(subject, card_type) == enemy {
        seq.encounter.spawn(enemy: subject, investigator: step.investigator)
      } else {
        if proj(subject, card_type) == treachery {
          if subject in card owned_by step.investigator {
            seq.effect.discard_card(card: subject, destination: region in investigator_discard host step.investigator)
          } else {
            seq.effect.discard_card(card: subject, destination: encounter_discard)
          }
        } else {
          if subject in limbo {
            move_card(card: subject, to: hand)
          } else {
            pass
          }
        }
      }
    }
  }
}
```

## REACTION_TRIGGER · 响应窗逐条触发反应 · `forced`

响应窗自己的 resolve 体。现行已译反应订各自时点的 `when` / `after` / `would`。该钩只把这条反应放进该时点响应窗的 `collected_reactions`。反应牌自己不触发。本手续订 `on response_window`。反应能力不订 `seq.initiation` 的卡面钩。响应窗对每条收集到的反应调用 `seq.initiation`。

本窗不是卡面能力，帧上没有 `source`。循环名 `reaction_card` 是 `collected_reactions` 里当前这项所在的牌。

```text
ability framework:reaction_trigger : forced {
  on response_window

  effects {
    let collected = collected_reactions
    if count(collected) == 0 {
      empty
    } else {
      repeat reaction_card in collected {
        seq.initiation(card: reaction_card, ability_kind: reaction)
      }
    }
  }
}
```

## SPAWN · 生成 · `forced`

**EN**

> If the encountered enemy has no spawn instruction, the enemy spawns engaged with the investigator encountering the card and is placed in that investigator’s threat area. If an enemy has no legal location to spawn at, it does not spawn, and is discarded instead. If an enemy’s spawn instruction has multiple valid locations, the investigator spawning that enemy decides among those locations.

生成指示是指令，自己不开时点。本手续读取已挂上的改道。改道名与投影见 schema §5.1.1 / §4.0.1。

读取顺序：先 `step.spawn_at`（这次调用覆盖），再 `proj(subject, spawn_override)`，再 `proj(subject, spawn_divert) == spawn_engaged_with_prey`，再 `proj(subject, spawn_divert) == spawn_at`，再 `proj(subject, spawn_unengaged)`，否则进抽取调查员的威胁区。合法地点读 `proj(subject, spawn_legal)`。猎物读 `proj(subject, spawn_prey)`。候选只取改道给出的合法地点。无合法地点则不生成并弃置。多个合法地点由生成该敌人的调查员选。

```text
ability framework:spawn : forced {
  on seq.encounter.spawn resolve

  effects {
    if step.spawn_at != "none" {
      let spawn_legal = location card_code step.spawn_at revealed true
      if count(spawn_legal) == 0 {
        seq.effect.discard_card(card: subject, destination: encounter_discard)
      } else {
        candidates spawn_location from location in spawn_legal
        move_card(card: subject, to: spawn_location)
      }
    } else {
      if proj(subject, spawn_override) == true {
        let spawn_legal = proj(subject, spawn_legal)
        if count(spawn_legal) == 0 {
          seq.effect.discard_card(card: subject, destination: encounter_discard)
        } else {
          candidates spawn_location from location in spawn_legal
          move_card(card: subject, to: spawn_location)
        }
      } else {
        if proj(subject, spawn_divert) == spawn_engaged_with_prey {
          let spawn_prey_set = proj(subject, spawn_prey)
          if count(spawn_prey_set) == 0 {
            seq.effect.discard_card(card: subject, destination: encounter_discard)
          } else {
            candidates spawn_prey_pick from investigator in spawn_prey_set
            move_card(card: subject, to: (region in threat_area host spawn_prey_pick))
          }
        } else {
          if proj(subject, spawn_divert) == spawn_at {
            let spawn_legal = proj(subject, spawn_legal)
            if count(spawn_legal) == 0 {
              seq.effect.discard_card(card: subject, destination: encounter_discard)
            } else {
              candidates spawn_location from location in spawn_legal
              move_card(card: subject, to: spawn_location)
            }
          } else {
            if proj(subject, spawn_unengaged) == true {
              move_card(card: subject, to: (location at controller))
            } else {
              move_card(card: subject, to: (region in threat_area host controller))
            }
          }
        }
      }
    }
  }
}
```

## ENGAGE_AUTO · 自动接战 · `forced`

**EN**

> Any time a ready, unengaged enemy is at the same location as an investigator, it engages that investigator. Enemies with the aloof and massive keywords are an exception.

自动接战读取已挂上的指定目标 only 指令：只给指定目标造自动接战的洞。其他调查员仍可用接战行动或卡面效果接战。该指令自己不开时点。普通猎物只在同地平手时读取。

```text
ability framework:auto_engage : forced {
  on move_card after

  when step.subject_kind == enemy
  effects {
    if proj(subject, prey_only_mounted) == true {
      if controller == prey_designated_target(subject) {
        seq.engage(
          mode: auto,
          placement: enter_threat,
          enemy: subject
        )
      } else {
        pass
      }
    } else {
      seq.engage(
        mode: auto,
        placement: enter_threat,
        enemy: subject
      )
    }
  }
}
```

## ENGAGE_CORE · 接战核 · `forced`

**EN**

> To engage an enemy … The investigator and the enemy are now engaged. … simultaneously disengages from the previous investigator and engages the investigator.

```text
ability framework:engage_core : forced {
  on seq.engage resolve

  effects {
    register(
      stat: engagement,
      enemy: step.enemy,
      investigator: step.investigator,
      lifetime: while_engaged
    )
    and
    if step.placement == enter_threat {
      move_card(card: step.enemy, to: (region in threat_area host step.investigator))
    }
  }
}
```

## ENGAGE_ACT · 接战行动 · `action`

**EN**

> “Engage” is an action. To engage an enemy at the same location, an investigator places the chosen enemy in their threat area. An engage action provokes attacks of opportunity. An investigator cannot use the engage action to engage an enemy they are already engaged with, or an enemy with the massive keyword.

```text
ability action:engage : action {
  action engage

  when controller == active_investigator
  effects {
    candidates picked_enemy from enemy at (location at controller) keyword_exclude ["massive"]
    seq.engage(
      mode: effect,
      placement: enter_threat,
      enemy: picked_enemy,
      investigator: controller
    )
  }
}
```

## ACTION_DRAW · 抽取行动 · `action`

**EN**

> “Draw” is an action. When an investigator takes this action, that investigator draws one card from their deck. Taking a draw action provokes attacks of opportunity.

```text
ability action:draw : action {
  action draw

  when controller == active_investigator
  effects {
    seq.draw(amount: 1, investigator: controller, source: region in investigator_deck host controller)
  }
}
```

## ACTION_RESOURCE · 资源行动 · `action`

**EN**

> When an investigator takes this action, that investigator gains one resource.

```text
ability action:gain_resource : action {
  action gain_resource

  when controller == active_investigator
  effects {
    seq.effect.gain_resource(amount: 1, investigator: controller)
  }
}
```

## ACTION_MOVE · 移动行动 · `action`

**EN**

> When an investigator takes this action, move that investigator to any other location that is marked as a connecting location. Taking a move action provokes an attack of opportunity.

```text
ability action:move : action {
  action move

  when controller == active_investigator
  effects {
    candidates picked_location from location distance_to(location at controller) == 1
    seq.effect.move(
      move_kind: move,
      subject_kind: investigator,
      subject: controller,
      destination: picked_location
    )
  }
}
```

## ACTION_INVESTIGATE · 调查行动 · `action`

**EN**

> Each time an investigator takes this action, they make an intellect test against the shroud value of that location. If the test is successful, they discover one clue at the location (during step 7 of the skill test).

```text
ability action:investigate : action {
  action investigate

  when controller == active_investigator
  effects {
    seq.skill_test(
      skill: intellect,
      difficulty_bind: shroud,
      test_kind: investigation,
      location: (location at controller)
    ) {
      in_st_7 {
        if success {
          seq.effect.discover_clue(
            amount: 1,
            investigator: controller,
            location: (location at controller)
          )
        }
      }
    }
  }
}
```

## ACTION_EVADE · 躲避行动 · `action`

**EN**

> To evade an enemy engaged with an investigator, that investigator makes an agility test against the enemy’s evade value. If the test is successful, that investigator evades the enemy (during Step 7).

```text
ability action:evade : action {
  action evade

  when controller == active_investigator
  effects {
    candidates picked_enemy from enemy engaged_with controller
    seq.skill_test(
      skill: agility,
      difficulty_bind: enemy_evade,
      test_kind: evasion_attempt,
      enemy: picked_enemy
    ) {
      in_st_7 {
        if success {
          seq.effect.evade(mode: attempt, enemy: picked_enemy)
        }
      }
    }
  }
}
```

## ACTION_FIGHT · 战斗行动 · `action`

**EN**

> To fight an enemy at their location, an investigator resolves an attack against that enemy by making a combat test against the enemy’s fight value. If the test is successful, the attack succeeds and 1 damage is dealt to the attacked enemy (during Step 7). If the test fails … against an enemy that is engaged with another single investigator, the damage of the attack is dealt to the investigator engaged with that enemy.

```text
ability action:fight : action {
  action fight

  when controller == active_investigator
  effects {
    candidates picked_enemy from enemy at (location at controller)
    seq.skill_test(
      skill: combat,
      difficulty_bind: enemy_fight,
      test_kind: attack,
      enemy: picked_enemy
    ) {
      in_st_7 {
        if success {
          seq.effect.deal(
            kind: damage,
            amount: 1,
            target: picked_enemy
          )
        } else {
          if count(investigator engaged_with picked_enemy) == 1 {
            seq.effect.deal(
              kind: damage,
              amount: 1,
              target: (investigator engaged_with picked_enemy)
            )
          }
        }
      }
    }
  }
}
```

## AOO · 借机攻击

**EN**

> Each time an investigator engaged with one or more ready enemies takes an action other than Fight, Evade, Parley, or Resign, each engaged enemy attacks them. An attack of opportunity is made immediately after the investigator has paid all costs … but before that action’s effects are resolved. An enemy does not exhaust while making an attack of opportunity.

借机写在 `framework:perform` 正文里：`pay_costs` 之后、`resolve_effects` 之前。不另订 `seq.initiation` resolve，也不另立一条与 perform 并行的单元。

## ENEMY_ATTACK · 敌人攻击 · `forced`

**EN**

> When an enemy attacks, deal its attack (both its damage and its horror, simultaneously) to the engaged investigator.

```text
ability framework:enemy_attack : forced {
  on seq.enemy.attack resolve

  effects {
    seq.effect.deal(
      kind: damage,
      amount: char(subject, enemy_damage),
      target: step.target,
      enemy: subject,
      investigator: step.target
    )
    and
    seq.effect.deal(
      kind: horror,
      amount: char(subject, enemy_horror),
      target: step.target,
      enemy: subject,
      investigator: step.target
    )
  }
}
```

## ST · 检定外层 · `forced`

**EN**

> Each time an investigator makes a skill test, use the skill test timing.

```text
ability framework:skill_test : forced {
  on seq.skill_test resolve

  effects {
    seq.skill_test(skill: step.skill, step: begin)
    seq.skill_test(step: commit)
    seq.chaos.reveal()
    seq.skill_test(step: apply_symbols)
    seq.skill_test(step: determine_skill)
    seq.skill_test(step: determine_success)
    seq.skill_test(step: apply_results)
    seq.skill_test(step: end)
  }
}
```

## ST_1 · 开始 · `forced`

**EN**

> ST.1 Determine skill type of test. Skill test of that type begins. If there is a choice of the type of skill test, the performing investigator decides now.

```text
ability framework:st_1 : forced {
  on seq.skill_test step begin resolve

  effects {
    if step.skill == choice {
      candidates chosen_skill from options("willpower", "intellect", "combat", "agility")
      pass
    }
  }
}
```

## ST_2 · 投入 · `forced`

**EN**

> ST.2 Commit cards from hand to skill test. The investigator performing the skill test may commit any number of cards with a matching skill icon. Each other investigator at the same location may commit one card.

```text
ability framework:st_2 : forced {
  on seq.skill_test step commit resolve

  effects {
    candidates committed_cards from card in (region in hand host controller)
    if count(committed_cards) > 0 {
      move_card(card: committed_cards, to: committed)
    }
  }
}
```

## ST_3 · 揭示混乱标记 · `forced`

**EN**

> ST.3 Reveal chaos token. The investigator performing the skill test reveals one chaos token at random from the chaos bag.

```text
ability framework:st_3 : forced {
  on seq.chaos.reveal resolve

  effects {
    seq.chaos.reveal(amount: 1)
  }
}
```

## ST_4 · 结算符号 · `forced`

**EN**

> ST.4 Apply chaos symbol effect(s). [skull], [cultist], [tablet], [elder_thing] initiate the scenario reference card. [elder_sign] initiates the investigator’s elder sign.

```text
ability framework:st_4 : forced {
  on seq.skill_test step apply_symbols resolve

  effects {
    seq.perform(source: scenario_reference_or_elder_sign, token: step.token)
  }
}
```

## ST_5 · 合计技能值 · `forced`

**EN**

> ST.5 Determine investigator’s modified skill value.

```text
ability framework:st_5 : forced {
  on seq.skill_test step determine_skill resolve

  effects {
    pass
  }
}
```

## ST_6 · 判定成败 · `forced`

**EN**

> ST.6 Determine success/failure of skill test. If the investigator’s skill value equals or exceeds the difficulty, the investigator succeeds. If automatically succeeds, difficulty is 0. If automatically fails, skill value is 0.

```text
ability framework:st_6 : forced {
  on seq.skill_test step determine_success resolve

  effects {
    pass
  }
}
```

## ST_7 · 应用结果 · `forced`

**EN**

> ST.7 Apply skill test results. Resolve the appropriate consequences (based on the success or failure established during step ST.6) at this time. If there are multiple results, the investigator performing the test applies those results in the order of their choice.

```text
ability framework:st_7 : forced {
  on seq.skill_test step apply_results resolve

  effects {
    candidates st7_order from options("initiator", "committed", "other")
    pass
  }
}
```

## ST_8 · 检定结束 · `forced`

**EN**

> ST.8 Skill test ends. Discard all cards that were committed to this skill test, and return all revealed chaos tokens to the chaos bag.

```text
ability framework:st_8 : forced {
  on seq.skill_test step end resolve

  effects {
    repeat committed_card in (card in committed) {
      seq.effect.discard_card(
        card: committed_card,
        destination: region in investigator_discard host (investigator owns committed_card)
      )
    }
    and
    seq.chaos.return()
  }
}
```

## DEAL · 造成伤害与恐惧 · `forced`

**EN**

> When an investigator or enemy is dealt damage and/or horror, follow these steps, in order: 1. Assign. 2. Apply. Abilities that prevent, reduce, or reassign are resolved between steps 1 and 2.

```text
ability framework:deal : forced {
  on seq.effect.deal resolve

  effects {
    candidates deal_shares from card controlled_by step.target
    pass
    then
    seq.effect.deal(
      kind: step.kind,
      amount: step.amount,
      target: step.target,
      apply: true
    )
  }
}
```

## DEFEAT · 击败 · `forced`

**EN**

> If an investigator has damage equal to or greater than health, or horror equal to or greater than sanity, that investigator is defeated. If an enemy has damage equal to or greater than its health, that enemy is defeated. If an asset has damage or horror equal to or greater than health or sanity, it is defeated.

```text
ability framework:defeat : forced {
  on seq.effect.defeat resolve

  when char(subject, damage) >= char(subject, health)
    || char(subject, horror) >= char(subject, sanity)
  effects {
    if proj(subject, card_type) == investigator {
      seq.investigator.eliminate(investigator: subject)
    } else {
      if count(investigator owns subject) > 0 {
        seq.effect.discard_card(
          card: subject,
          destination: region in investigator_discard host (investigator owns subject)
        )
      } else {
        seq.effect.discard_card(
          card: subject,
          destination: encounter_discard
        )
      }
    }
  }
}
```

## ELIM · 淘汰 · `forced`

**EN**

> A player is eliminated when their investigator is defeated, or if they resign. … All clue tokens that player possesses are placed on the location where the investigator was. All enemies in that player’s threat area are placed at that location. If the lead investigator is eliminated, the remaining players choose a new lead. If there are no remaining investigators, the scenario ends.

```text
ability framework:eliminate : forced {
  on seq.investigator.eliminate resolve

  effects {
    seq.perform(timing: when_the_game_ends, owner: subject)
    if char(subject, clues) > 0 {
      transfer_marker(
        kind: clue,
        amount: char(subject, clues),
        from: subject,
        to: (location at subject)
      )
    }
    if count(enemy in (region in threat_area host subject)) > 0 {
      move_card(
        card: enemy in (region in threat_area host subject),
        to: (location at subject)
      )
    }
    move_card(card: subject, to: removed_from_game)
    then
    if count(investigators_in_game) == 0 {
      seq.scenario.trigger_resolution(resolution: NO_RESOLUTION)
    } else {
      if subject == lead {
        unregister(
          lifetime: while_in_campaign,
          stat: lead,
          bearer: subject
        )
        then {
          candidates new_lead from investigator
          register(
            lifetime: while_in_campaign,
            stat: lead,
            bearer: new_lead
          )
        }
      }
    }
  }
}
```

## REVEAL_LOC · 揭示地点 · `forced`

**EN**

> When a location is revealed, place clues on it equal to its clue value.

```text
ability framework:reveal_location : forced {
  on seq.effect.move after

  when step.subject_kind == investigator
    && proj(step.destination, revealed) == false
  effects {
    set_face(card: step.destination, face: a)
    then
    transfer_marker(
      kind: clue,
      amount: char(step.destination, clue_value),
      from: "$supply",
      to: step.destination
    )
  }
}
```

## RESOLUTION · 结局 · `forced`

**EN**

> If there are no remaining investigators in the game, the scenario ends. Refer to the “no resolution was reached” entry.

```text
ability framework:resolution : forced {
  on seq.scenario.trigger_resolution resolve

  effects {
    seq.campaign.resolve_outcome(resolution: step.resolution)
  }
}
```
