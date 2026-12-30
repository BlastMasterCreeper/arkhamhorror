# 狂热者之夜（Night of the Zealot）· 剧本、幕间与冒险文本 IR

> **地位**：基础游戏剧本（NotZ / Revised Core）的剧本开局、三场冒险设置、全部结局分支与幕间衔接的文本 IR 书写形。  
> **装载形**：[fp-campaign-notz-ir.json](fp-campaign-notz-ir.json)  
> **语言与框架**：[fp-ability-ir-text.md](fp-ability-ir-text.md) · [fp-framework-rules-ir.md](fp-framework-rules-ir.md) · [fp-cards-ir.md](fp-cards-ir.md)  
> **范围**：`night_of_the_zealot` 剧本开局与 2 处冒险间幕间（`notz:after_gathering` / `notz:after_midnight_masks`），以及全部 3 场冒险（`the_gathering` / `the_midnight_masks` / `the_devourer_below`）的 Setup 10 场景设置、Setup 14 开局检定与全部结局（`NO_RESOLUTION` / `R1` / `R2` / `R3`）。

---

## 目录

- `campaign "night_of_the_zealot"` · 剧本开局（4 难度初始混乱袋）+ 2 处幕间衔接 · 3 条
- `scenario "the_gathering"` · 冒险 I：聚集（Setup + 4 结局分支） · 2 条
- `scenario "the_midnight_masks"` · 冒险 II：午夜假面（Setup + 邪教徒审讯/逃脱结局） · 2 条
- `scenario "the_devourer_below"` · 冒险 III：地底噬魔（Setup + 密谋开局毁灭 + 午夜已过惩罚 + 4 终局分支） · 4 条

---

## Campaign · 狂热者之夜（`night_of_the_zealot`）

### 剧本开局（4 难度初始混乱袋）与冒险间幕间

**EN**

> Assemble the chaos bag according to difficulty (Easy / Standard / Hard / Expert: 16 tokens each). Between scenarios, check Campaign Log entries, resolve killed/insane investigator replacement, open the Experience Purchase Window, and proceed to the next scenario.

```text
campaign "night_of_the_zealot" {
  ability setup:0 : forced {
    on seq.campaign step campaign_setup after

    when step.campaign_id == "night_of_the_zealot"
    effects {
      if step.difficulty == easy {
        register(
          lifetime: while_in_campaign,
          stat: chaos_bag_tokens,
          op: set,
          value: [
            "+1", "+1", "0", "0", "0", "-1", "-1", "-1", "-2", "-2",
            skull, skull, cultist, tablet, auto_fail, elder_sign
          ]
        )
      } else if step.difficulty == standard {
        register(
          lifetime: while_in_campaign,
          stat: chaos_bag_tokens,
          op: set,
          value: [
            "+1", "0", "0", "-1", "-1", "-1", "-2", "-2", "-3", "-4",
            skull, skull, cultist, tablet, auto_fail, elder_sign
          ]
        )
      } else if step.difficulty == hard {
        register(
          lifetime: while_in_campaign,
          stat: chaos_bag_tokens,
          op: set,
          value: [
            "0", "0", "0", "-1", "-1", "-2", "-2", "-3", "-3", "-4", "-5",
            skull, skull, cultist, tablet, auto_fail, elder_sign
          ]
        )
      } else {
        register(
          lifetime: while_in_campaign,
          stat: chaos_bag_tokens,
          op: set,
          value: [
            "0", "-1", "-1", "-2", "-2", "-3", "-3", "-4", "-4", "-5", "-6", "-8",
            skull, skull, cultist, tablet, auto_fail, elder_sign
          ]
        )
      }
      seq.campaign(
        step: scenario_transition,
        campaign_id: "night_of_the_zealot",
        scenario_id: "the_gathering"
      )
    }
  }

  ability interlude:after_gathering : forced {
    on seq.campaign step interlude after

    when step.interlude_id == "notz:after_gathering"
    effects {
      if chronicle_has("your house has burned to the ground") {
        chronicle_remember(key: "notz_s2_start_location", value: "01125")
      } else {
        chronicle_remember(key: "notz_s2_start_location", value: "01124")
      }
      if chronicle_has("the Ghoul Priest is still alive") {
        chronicle_remember(key: "notz_ghoul_priest_pending", value: true)
      }
      seq.campaign(
        step: purchase_window,
        campaign_id: "night_of_the_zealot"
      )
      then
      seq.campaign(
        step: scenario_transition,
        campaign_id: "night_of_the_zealot",
        scenario_id: "the_midnight_masks"
      )
    }
  }

  ability interlude:after_midnight_masks : forced {
    on seq.campaign step interlude after

    when step.interlude_id == "notz:after_midnight_masks"
    effects {
      let escaped_total = chronicle_count("Cultists Who Got Away")
      chronicle_remember(key: "notz_s3_escaped_cultists", value: escaped_total)
      if chronicle_has("it is past midnight") {
        chronicle_remember(key: "notz_s3_past_midnight", value: true)
      }
      seq.campaign(
        step: purchase_window,
        campaign_id: "night_of_the_zealot"
      )
      then
      seq.campaign(
        step: scenario_transition,
        campaign_id: "night_of_the_zealot",
        scenario_id: "the_devourer_below"
      )
    }
  }
}
```

---

## Scenario I · 聚集（`the_gathering` · 参考卡 `01104`）

### Setup 10 与全部结局（`NO_RESOLUTION` / `R1` / `R2` / `R3`）

**EN**

> **Setup**: Gather all cards from The Gathering, Rats, Ghouls, Striking Fear, Ancient Evils, and Chilling Cold. Put Study (`01111`) into play; each investigator begins in Study. Set aside Hallway (`01112`), Attic (`01113`), Cellar (`01114`), Parlor (`01115`), Ghoul Priest (`01116`), and Lita Chantler (`01117`). Shuffle the encounter deck.
> **No Resolution**: Record "your house is still standing" and "the Ghoul Priest is still alive". Lead investigator earns Lita Chantler (`01117`). Each investigator earns XP equal to Victory Display + 2 bonus XP.
> **R1**: Record "your house has burned to the ground". Lead investigator earns Lita Chantler (`01117`) and suffers 1 mental trauma. Each investigator earns XP equal to Victory Display + 2 bonus XP.
> **R2**: Record "your house is still standing". Lead investigator earns 1 bonus XP. Each investigator earns XP equal to Victory Display + 2 bonus XP.
> **R3**: Record "Lita was forced to find others to help her cause", "your house is still standing", and "the Ghoul Priest is still alive". The lead investigator is killed. Each surviving investigator earns XP equal to Victory Display + 2 bonus XP.

```text
scenario "the_gathering" {
  ability setup:0 : forced {
    on seq.setup step scenario_setup after

    when step.scenario_id == "the_gathering"
    effects {
      move_card(card: card "01111" in set_aside, to: play)
      seq.effect.move(
        move_kind: move_to,
        subject_kind: investigator,
        subject: each(investigator),
        destination: location "01111"
      )
      let gathering_aside = (card "01112" in collection)
        | (card "01113" in collection)
        | (card "01114" in collection)
        | (card "01115" in collection)
        | (card "01116" in collection)
        | (card "01117" in collection)
      move_card(card: gathering_aside, to: set_aside)
      seq.effect.shuffle(region: encounter_deck)
    }
  }

  ability resolution:0 : forced {
    on seq.campaign step resolve_outcome after

    when step.scenario_id == "the_gathering"
    effects {
      let base_xp = sum(card in victory_display, it.victory)
      if step.resolution == "R1" {
        chronicle_log(text: "your house has burned to the ground")
        move_card(card: card "01117", to: lead_investigator.campaign_deck)
        register(
          lifetime: while_in_campaign,
          bearer: lead_investigator,
          stat: mental_trauma,
          op: add,
          value: 1
        )
        repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
          register(
            lifetime: while_in_campaign,
            bearer: inv,
            stat: xp,
            op: add,
            value: base_xp + 2
          )
        }
      } else if step.resolution == "R2" {
        chronicle_log(text: "your house is still standing")
        register(
          lifetime: while_in_campaign,
          bearer: lead_investigator,
          stat: xp,
          op: add,
          value: 1
        )
        repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
          register(
            lifetime: while_in_campaign,
            bearer: inv,
            stat: xp,
            op: add,
            value: base_xp + 2
          )
        }
      } else if step.resolution == "R3" {
        chronicle_log(text: "Lita was forced to find others to help her cause")
        chronicle_log(text: "your house is still standing")
        chronicle_log(text: "the Ghoul Priest is still alive")
        register(
          lifetime: while_in_campaign,
          bearer: lead_investigator,
          stat: killed,
          op: set,
          value: true
        )
        repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
          register(
            lifetime: while_in_campaign,
            bearer: inv,
            stat: xp,
            op: add,
            value: base_xp + 2
          )
        }
      } else {
        chronicle_log(text: "your house is still standing")
        chronicle_log(text: "the Ghoul Priest is still alive")
        move_card(card: card "01117", to: lead_investigator.campaign_deck)
        repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
          register(
            lifetime: while_in_campaign,
            bearer: inv,
            stat: xp,
            op: add,
            value: base_xp + 2
          )
        }
      }
      seq.campaign(
        step: interlude,
        campaign_id: "night_of_the_zealot",
        interlude_id: "notz:after_gathering"
      )
    }
  }
}
```

---

## Scenario II · 午夜假面（`the_midnight_masks` · 参考卡 `01120`）

### Setup 10 与全部结局（`NO_RESOLUTION` → `R1` / `R1` / `R2`）

**EN**

> **Setup**: Put Rivertown (`01125`), 1 random Southside (`01126`/`01127`), St. Mary's Hospital (`01128`), Miskatonic University (`01129`), 1 random Downtown (`01130`/`01131`), Easttown (`01132`), Graveyard (`01133`), and Northside (`01134`) into play. If "your house has burned to the ground", remove Your House (`01124`) from the game and start at Rivertown (`01125`); otherwise put Your House (`01124`) into play and start there. Shuffle the 5 Cult of Umôrdhoth enemies (`01137`–`01141`) into the Cultist deck. Spawn Acolytes (`01169`) by player count (2p: Southside; 3p: Southside + Downtown; 4p: Southside + Downtown + Graveyard). If "the Ghoul Priest is still alive", shuffle Ghoul Priest (`01116`) into the encounter deck.
> **No Resolution → R1 / R1 / R2**: Record each unique [[Cultist]] enemy in the victory display under "Cultists We Interrogated", and each remaining unique [[Cultist]] enemy under "Cultists Who Got Away". If Ghoul Priest (`01116`) is in the victory display, cross out "the Ghoul Priest is still alive". On **R2**, also record "it is past midnight". Each investigator earns XP equal to Victory Display.

```text
scenario "the_midnight_masks" {
  ability setup:0 : forced {
    on seq.setup step scenario_setup after

    when step.scenario_id == "the_midnight_masks"
    effects {
      let fixed_arkham = (card "01125" in set_aside)
        | (card "01128" in set_aside)
        | (card "01129" in set_aside)
        | (card "01132" in set_aside)
        | (card "01133" in set_aside)
        | (card "01134" in set_aside)
      move_card(card: fixed_arkham, to: play)
      select chosen_southside from (card "01126" in set_aside) | (card "01127" in set_aside)
      move_card(card: chosen_southside, to: play)
      select chosen_downtown from (card "01130" in set_aside) | (card "01131" in set_aside)
      move_card(card: chosen_downtown, to: play)
      if chronicle_has("your house has burned to the ground") {
        move_card(card: card "01124" in set_aside, to: removed_from_game)
        seq.effect.move(
          move_kind: move_to,
          subject_kind: investigator,
          subject: each(investigator),
          destination: location "01125"
        )
      } else {
        move_card(card: card "01124" in set_aside, to: play)
        seq.effect.move(
          move_kind: move_to,
          subject_kind: investigator,
          subject: each(investigator),
          destination: location "01124"
        )
      }
      let five_cultists = (card "01137" in set_aside)
        | (card "01138" in set_aside)
        | (card "01139" in set_aside)
        | (card "01140" in set_aside)
        | (card "01141" in set_aside)
      move_card(card: five_cultists, to: cultist_deck)
      seq.effect.shuffle(region: cultist_deck)
      if count(investigators_in_game) >= 2 {
        select acolyte_s from card "01169" in encounter_deck
        seq.encounter.spawn(enemy: acolyte_s, investigator: lead_investigator, spawn_at: chosen_southside)
      }
      if count(investigators_in_game) >= 3 {
        select acolyte_d from card "01169" in encounter_deck
        seq.encounter.spawn(enemy: acolyte_d, investigator: lead_investigator, spawn_at: chosen_downtown)
      }
      if count(investigators_in_game) >= 4 {
        select acolyte_g from card "01169" in encounter_deck
        seq.encounter.spawn(enemy: acolyte_g, investigator: lead_investigator, spawn_at: "01133")
      }
      if chronicle_has("the Ghoul Priest is still alive") {
        move_card(card: card "01116" in collection, to: encounter_deck)
      }
      seq.effect.shuffle(region: encounter_deck)
    }
  }

  ability resolution:0 : forced {
    on seq.campaign step resolve_outcome after

    when step.scenario_id == "the_midnight_masks"
    effects {
      repeat interrogated in (enemy in victory_display traits ["Cultist"]) {
        chronicle_log(
          section: "Cultists We Interrogated",
          action: record,
          text: interrogated.card_code
        )
      }
      let remaining_cultists = (enemy in play traits ["Cultist"]) | (enemy in cultist_deck traits ["Cultist"])
      repeat escaped in remaining_cultists {
        chronicle_log(
          section: "Cultists Who Got Away",
          action: record,
          text: escaped.card_code
        )
      }
      if !exists(card "01121b" in victory_display) && !exists(card "01121b" in play) {
        chronicle_log(
          section: "Cultists Who Got Away",
          action: record,
          text: "01121b"
        )
      }
      if chronicle_has("the Ghoul Priest is still alive") && exists(card "01116" in victory_display) {
        chronicle_log(
          action: cross_out,
          text: "the Ghoul Priest is still alive"
        )
      }
      if step.resolution == "R2" {
        chronicle_log(text: "it is past midnight")
      }
      let base_xp = sum(card in victory_display, it.victory)
      repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
        register(
          lifetime: while_in_campaign,
          bearer: inv,
          stat: xp,
          op: add,
          value: base_xp
        )
      }
      seq.campaign(
        step: interlude,
        campaign_id: "night_of_the_zealot",
        interlude_id: "notz:after_midnight_masks"
      )
    }
  }
}
```

---

## Scenario III · 地底噬魔（`the_devourer_below` · 参考卡 `01142`）

### Setup 10、午夜已过开局惩罚与全部终局（`NO_RESOLUTION` / `R1` / `R2` / `R3`）

**EN**

> **Setup**: Add 1 [elder_thing] chaos token to the chaos bag. Put Main Path (`01149`) into play and place each investigator there. Randomly select 4 of the 6 Arkham Woods (`01150`–`01155`) and put them into play (remove the other 2 from the game). Set aside Ritual Site (`01156`) and Umôrdhoth (`01157`). Randomly select 1 of the 4 Ancient One encounter sets (`agents_of_yog` / `agents_of_shub` / `agents_of_cthulhu` / `agents_of_hastur`) and shuffle it into the encounter deck. If "the Ghoul Priest is still alive", shuffle Ghoul Priest (`01116`) into the encounter deck. Check "Cultists Who Got Away": 1–2 names → +1 doom on Agenda 1a; 3–4 names → +2 doom; 5–6 names → +3 doom. If "it is past midnight", each investigator discards 2 cards at random from their starting hand.
> **No Resolution**: Record "Arkham succumbed to Umôrdhoth's vengeance". Each surviving investigator is killed. Investigators lose the campaign.
> **R1**: Record "the ritual to summon Umôrdhoth was broken". Each investigator suffers 2 mental trauma and earns Victory Display + 5 bonus XP. Investigators win the campaign.
> **R2**: Record "the investigators repelled Umôrdhoth". Each investigator suffers 2 physical trauma and 2 mental trauma, and earns Victory Display + 10 bonus XP. Investigators win the campaign.
> **R3**: Record "the investigators sacrificed Lita Chantler to Umôrdhoth". Remove Lita Chantler (`01117`) from campaign deck. Each investigator suffers 2 physical trauma and 2 mental trauma, and earns Victory Display XP. Investigators win the campaign.

```text
scenario "the_devourer_below" {
  ability setup:0 : forced {
    on seq.setup step scenario_setup after

    when step.scenario_id == "the_devourer_below"
    effects {
      transfer_marker(
        kind: elder_thing,
        amount: 1,
        from: "$supply",
        to: chaos_bag
      )
      move_card(card: card "01149" in set_aside, to: play)
      seq.effect.move(
        move_kind: move_to,
        subject_kind: investigator,
        subject: each(investigator),
        destination: location "01149"
      )
      let all_woods = (card "01150" in set_aside)
        | (card "01151" in set_aside)
        | (card "01152" in set_aside)
        | (card "01153" in set_aside)
        | (card "01154" in set_aside)
        | (card "01155" in set_aside)
      select 4 chosen_woods from all_woods
      move_card(card: chosen_woods, to: play)
      let unused_woods = all_woods \ chosen_woods
      move_card(card: unused_woods, to: removed_from_game)
      let devourer_aside = (card "01156" in collection) | (card "01157" in collection)
      move_card(card: devourer_aside, to: set_aside)
      select ancient_one_set from options("agents_of_yog", "agents_of_shub", "agents_of_cthulhu", "agents_of_hastur")
      chronicle_remember(key: "devourer_ancient_one_set", value: ancient_one_set)
      if chronicle_has("the Ghoul Priest is still alive") {
        move_card(card: card "01116" in collection, to: encounter_deck)
      }
      seq.effect.shuffle(region: encounter_deck)
    }
  }

  ability setup:agenda_doom : forced {
    on seq.setup step set_agenda_deck after

    when step.scenario_id == "the_devourer_below"
    effects {
      let escaped_count = chronicle_count("Cultists Who Got Away")
      if escaped_count >= 5 {
        transfer_marker(kind: doom, amount: 3, from: "$supply", to: current_agenda)
      } else if escaped_count >= 3 {
        transfer_marker(kind: doom, amount: 2, from: "$supply", to: current_agenda)
      } else if escaped_count >= 1 {
        transfer_marker(kind: doom, amount: 1, from: "$supply", to: current_agenda)
      }
    }
  }

  ability setup:past_midnight : forced {
    on seq.setup step game_begins when

    when step.scenario_id == "the_devourer_below"
      && chronicle_has("it is past midnight")
    effects {
      repeat inv in each(investigator) {
        seq.effect.discard_card(
          from: hand,
          investigator: inv,
          amount: 2,
          random: true,
          destination: inv.discard
        )
      }
    }
  }

  ability resolution:0 : forced {
    on seq.campaign step resolve_outcome after

    when step.scenario_id == "the_devourer_below"
    effects {
      let base_xp = sum(card in victory_display, it.victory)
      if step.resolution == "R1" {
        chronicle_log(text: "the ritual to summon Umordhoth was broken")
        repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
          register(lifetime: while_in_campaign, bearer: inv, stat: mental_trauma, op: add, value: 2)
          register(lifetime: while_in_campaign, bearer: inv, stat: xp, op: add, value: base_xp + 5)
        }
        register(lifetime: while_in_campaign, stat: campaign_outcome, op: set, value: "win")
      } else if step.resolution == "R2" {
        chronicle_log(text: "the investigators repelled Umordhoth")
        repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
          register(lifetime: while_in_campaign, bearer: inv, stat: physical_trauma, op: add, value: 2)
          register(lifetime: while_in_campaign, bearer: inv, stat: mental_trauma, op: add, value: 2)
          register(lifetime: while_in_campaign, bearer: inv, stat: xp, op: add, value: base_xp + 10)
        }
        register(lifetime: while_in_campaign, stat: campaign_outcome, op: set, value: "win")
      } else if step.resolution == "R3" {
        chronicle_log(text: "the investigators sacrificed Lita Chantler to Umordhoth")
        move_card(card: card "01117", to: removed_from_game)
        repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
          register(lifetime: while_in_campaign, bearer: inv, stat: physical_trauma, op: add, value: 2)
          register(lifetime: while_in_campaign, bearer: inv, stat: mental_trauma, op: add, value: 2)
          register(lifetime: while_in_campaign, bearer: inv, stat: xp, op: add, value: base_xp)
        }
        register(lifetime: while_in_campaign, stat: campaign_outcome, op: set, value: "win")
      } else {
        chronicle_log(text: "Arkham succumbed to Umordhoth's vengeance")
        repeat inv in (campaign_investigator_cards where !it.killed && !it.insane) {
          register(lifetime: while_in_campaign, bearer: inv, stat: killed, op: set, value: true)
        }
        register(lifetime: while_in_campaign, stat: campaign_outcome, op: set, value: "lose")
      }
    }
  }
}
```
