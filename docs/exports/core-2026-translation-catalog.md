# Core 2026 · 已编译能力原文对照

> 生成日期：2026-12-23  ·  数据源：`data/arkhamdb/imported/*.json`
>
> 仅列出 **已有** `compiled_abilities` 的卡段；未编译段落不在此表。
> `status`：`full` 完整展开 · `partial` 部分 · `effect_only` 仅效果体（hook/费用等未齐）。
>
> **抽取 / 抽出（2026-12-23）**：抽取 = draw，整条抽取流程开始，牌还在牌库。抽出 = draw out，牌在过渡区。本表已译卡的 *Draw N* 是效果发起抽取，不改成抽出。未译卡不新开。

## 总览

| 包 | 段落总数 | 已编译 |
|---|---:|---:|
| 玩家包 core_2026 | 72 | 24 |
| 遭遇包 core_2026_encounter | 90 | 49 |
| **合计** | **162** | **73** |

## 目录

- [玩家包 core_2026](#玩家包-core_2026)（18 张有编译）
- [遭遇包 core_2026_encounter](#遭遇包-core_2026_encounter)（38 张有编译）

## 玩家包 core_2026

源文件：`data/arkhamdb/imported/core_2026.json`

| 卡码 | 名称 | 类型 | 已编译段 |
|---|---|---|---:|
| 12003 | In Harm's Way | treachery | 2/3 |
| 12004 | Joe Diamond | investigator | 1/1 |
| 12012 | The Necronomicon | asset | 2/3 |
| 12015 | Breaking Point | treachery | 1/1 |
| 12018 | Logan Hastings | asset | 1/1 |
| 12030 | Dorothy Simmons | asset | 1/1 |
| 12046 | Olivier Bishop | asset | 1/1 |
| 12048 | Sticky Fingers | asset | 1/1 |
| 12054 | Sticky Fingers | asset | 1/1 |
| 12059 | Cosmic Flame | asset | 1/1 |
| 12060 | Jim Culver | asset | 1/1 |
| 12068 | Mask of Silenus | asset | 1/1 |
| 12071 | Cosmic Flame | asset | 1/1 |
| 12098 | The Gold Bug | asset | 1/3 |
| 12099 | The Nameless Lurker | enemy | 1/1 |
| 12102 | Pursued | treachery | 3/3 |
| 12103 | Syndicate Obligations | treachery | 3/3 |
| 12104 | Wounded | treachery | 3/3 |

### 12003 · In Harm's Way

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Put In Harm's Way into play in your threat area. / <b>Forced</b> - After you deal damage to an enemy: Take 1 damage and place 1 damage on In Harm's Way. If there is 3 or more damage on this card, discard it. / <b>Forced</b> - When the game ends: Suffer 1 physical trauma.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put In Harm's Way into play in your threat area.
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

#### 段 1 · `forced` · `forced:1` · **effect_only**

**原文**

```text
Take 1 damage and place 1 damage on In Harm's Way. If there is 3 or more damage on this card, discard it.
```

- **trigger**：After you deal damage to an enemy
- **template**：`take_damage`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "After you deal damage to an enemy",
  "template": "take_damage",
  "amount": 1,
  "direct": false,
  "phase": "after",
  "timing_word": "after"
}
```

### 12004 · Joe Diamond

- **类型**：`investigator`
- **卡面全文**：[reaction] After you successfully investigate: Draw 1 card. (Limit once per round.) / [elder_sign] effect: +1. If you succeed, draw 1 card and gain 1 resource. / <b>Deck Size</b>: 30. / <b>Deckbuilding Options</b>: Seeker cards ([seeker]) level 0-5, Guardian cards ([guardian]) level 0-2, Neutral cards level 0-5. / <b>Deckbuilding Requirements</b> (do not count toward deck size): Detective's Intuition, Dead Ends, 1 random basic weakness.

#### 段 0 · `reaction` · `reaction:0` · **partial**

**原文**

```text
After you successfully investigate: Draw 1 card. (Limit once per round.)
```

- **trigger**：After you successfully investigate
- **template**：`draw`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "partial",
  "trigger": "After you successfully investigate",
  "template": "draw",
  "amount": 1,
  "phase": "after",
  "timing_word": "after"
}
```

### 12012 · The Necronomicon

- **类型**：`asset`
- **卡面全文**：<b>Revelation</b> - Put The Necronomicon into play in your threat area. It cannot leave play except by the [action] ability below. / You cannot play assets or trigger abilities on other assets you control. / [action]: Test [willpower] (5). If you succeed, discard The Necronomicon. If you fail, shuffle it into your deck and take 1 horror.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put The Necronomicon into play in your threat area. It cannot leave play except by the
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

#### 段 2 · `action` · `action:2` · **partial**

**原文**

```text
Test [willpower] (5). If you succeed, discard The Necronomicon. If you fail, shuffle it into your deck and take 1 horror.
```

- **template**：`skill_test`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 2,
  "register_as": "action",
  "ability_id": "action:2",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate"
  ],
  "status": "partial",
  "template": "skill_test",
  "skill": "willpower",
  "difficulty": 5,
  "st7": {
    "on_success": {
      "template": "discard_source"
    }
  }
}
```

### 12015 · Breaking Point

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Take 1 direct damage. Then, if you have 6 or fewer remaining sanity, take 1 direct damage. Then, if you have 3 or fewer remaining sanity, take 1 direct damage.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Take 1 direct damage. Then, if you have 6 or fewer remaining sanity, take 1 direct damage. Then, if you have 3 or fewer remaining sanity, take 1 direct damage.
```

- **template**：`take_damage`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "take_damage",
  "amount": 1,
  "direct": true
}
```

### 12018 · Logan Hastings

- **类型**：`asset`
- **卡面全文**：You get +1 [combat]. / [reaction] After you defeat an enemy, exhaust Logan Hastings: Gain 1 resource.

#### 段 0 · `reaction` · `reaction:0` · **effect_only**

**原文**

```text
After you defeat an enemy, exhaust Logan Hastings: Gain 1 resource.
```

- **trigger**：After you defeat an enemy, exhaust Logan Hastings
- **template**：`gain_resources`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "effect_only",
  "trigger": "After you defeat an enemy, exhaust Logan Hastings",
  "template": "gain_resources",
  "amount": 1,
  "phase": "after",
  "timing_word": "after"
}
```

### 12030 · Dorothy Simmons

- **类型**：`asset`
- **卡面全文**：You get +1 [intellect]. / [reaction] After you successfully investigate by exactly 1 or 3, exhaust Dorothy Simmons: Gain 1 resource.

#### 段 0 · `reaction` · `reaction:0` · **effect_only**

**原文**

```text
After you successfully investigate by exactly 1 or 3, exhaust Dorothy Simmons: Gain 1 resource.
```

- **trigger**：After you successfully investigate by exactly 1 or 3, exhaust Dorothy Simmons
- **template**：`gain_resources`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "effect_only",
  "trigger": "After you successfully investigate by exactly 1 or 3, exhaust Dorothy Simmons",
  "template": "gain_resources",
  "amount": 1,
  "phase": "after",
  "timing_word": "after"
}
```

### 12046 · Olivier Bishop

- **类型**：`asset`
- **卡面全文**：You get +1 [agility]. / [fast] During your turn, exhaust Olivier Bishop: Move to a connecting location.

#### 段 0 · `free` · `free:0` · **full**

**原文**

```text
During your turn, exhaust Olivier Bishop: Move to a connecting location.
```

- **template**：`seq`
- **translation**：`full_expand`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "free",
  "ability_id": "free:0",
  "ability_kind": "free",
  "window": "during_your_turn",
  "status": "full",
  "translation": "full_expand",
  "template": "seq",
  "steps": [
    {
      "template": "exhaust_source"
    },
    {
      "template": "pick_target",
      "filter": "location_connecting",
      "prompt_id": "pick:move_connecting",
      "memory_key": "picked_location"
    },
    {
      "template": "nest_move_to",
      "location": "memory:picked_location"
    }
  ]
}
```

### 12048 · Sticky Fingers

- **类型**：`asset`
- **卡面全文**：Limit 1 per investigator. / [reaction] After you successfully evade an enemy, exhaust Sticky Fingers: Gain 1 resource.

#### 段 0 · `reaction` · `reaction:0` · **effect_only**

**原文**

```text
After you successfully evade an enemy, exhaust Sticky Fingers: Gain 1 resource.
```

- **trigger**：After you successfully evade an enemy, exhaust Sticky Fingers
- **template**：`gain_resources`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "effect_only",
  "trigger": "After you successfully evade an enemy, exhaust Sticky Fingers",
  "template": "gain_resources",
  "amount": 1,
  "phase": "after",
  "timing_word": "after"
}
```

### 12054 · Sticky Fingers

- **类型**：`asset`
- **卡面全文**：Fast. Limit 1 per investigator. / [reaction] After you successfully evade an enemy, exhaust Sticky Fingers: Gain 1 resource.

#### 段 0 · `reaction` · `reaction:0` · **effect_only**

**原文**

```text
After you successfully evade an enemy, exhaust Sticky Fingers: Gain 1 resource.
```

- **trigger**：After you successfully evade an enemy, exhaust Sticky Fingers
- **template**：`gain_resources`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "effect_only",
  "trigger": "After you successfully evade an enemy, exhaust Sticky Fingers",
  "template": "gain_resources",
  "amount": 1,
  "phase": "after",
  "timing_word": "after"
}
```

### 12059 · Cosmic Flame

- **类型**：`asset`
- **卡面全文**：Uses (3 charges). / [action]: <b>Fight</b> ([willpower]). If you succeed, you may spend 1 charge to deal +1 damage for this attack. If you reveal a [skull] token during this test, remove 1 charge from Cosmic Flame (if you cannot, take 1 damage and discard this card).

#### 段 0 · `action` · `action:0` · **partial**

**原文**

```text
Fight ([willpower]). If you succeed, you may spend 1 charge to deal +1 damage for this attack. If you reveal a [skull] token during this test, remove 1 charge from Cosmic Flame (if you cannot, take 1 damage and discard this card).
```

- **template**：`skill_test`
- **translation**：`if_revealed_skull`
- **action_types**：`['activate', 'fight']`
- **notes**：partial: succeed may-spend +damage / +willpower not yet; if_revealed skull path full

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "status": "partial",
  "translation": "if_revealed_skull",
  "action_cost": 1,
  "action_types": [
    "activate",
    "fight"
  ],
  "template": "skill_test",
  "skill": "willpower",
  "difficulty": 0,
  "if_revealed": {
    "kind": "skull",
    "mode": "any",
    "then": {
      "template": "if_else",
      "condition": "source_has_use",
      "then": {
        "template": "spend_use",
        "use_type": "charges",
        "amount": 1,
        "card_id": "source"
      },
      "else": {
        "template": "seq",
        "steps": [
          {
            "template": "take_damage",
            "amount": 1
          },
          {
            "template": "discard_source"
          }
        ]
      }
    }
  },
  "notes": "partial: succeed may-spend +damage / +willpower not yet; if_revealed skull path full"
}
```

### 12060 · Jim Culver

- **类型**：`asset`
- **卡面全文**：You get +1 [willpower]. / [reaction] After you take damage and/or horror, exhaust Jim Culver: Draw 1 card.

#### 段 0 · `reaction` · `reaction:0` · **full**

**原文**

```text
After you take damage and/or horror, exhaust Jim Culver: Draw 1 card.
```

- **trigger**：After you take damage and/or horror
- **template**：`seq`
- **translation**：`full_expand`
- **hook**：match=`damage` · phase=`after` · timing=`after_damage`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "full",
  "trigger": "After you take damage and/or horror",
  "template": "seq",
  "translation": "full_expand",
  "steps": [
    {
      "template": "exhaust_source"
    },
    {
      "template": "draw",
      "amount": 1
    }
  ],
  "match_kind": "damage",
  "phase": "after",
  "timing": "after_damage",
  "affliction_filter": "either",
  "take_self": true,
  "timing_word": "after"
}
```

### 12068 · Mask of Silenus

- **类型**：`asset`
- **卡面全文**：Uses (3 charges). / [reaction] When you would reveal a chaos token, spend 1 charge: Reveal 1 additional token. Choose 1 of those tokens to resolve and ignore the other. If you resolved a token with a symbol, take 1 horror.

#### 段 0 · `reaction` · `reaction:0` · **full**

**原文**

```text
When you would reveal a chaos token, spend 1 charge: Reveal 1 additional token. Choose 1 of those tokens to resolve and ignore the other. If you resolved a token with a symbol, take 1 horror.
```

- **trigger**：When you would reveal a chaos token
- **template**：`seq`
- **translation**：`full_expand`
- **hook**：match=`reveal_chaos_token` · phase=`simultaneous` · timing=`would_reveal_chaos_token`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "full",
  "trigger": "When you would reveal a chaos token",
  "template": "seq",
  "steps": [
    {
      "template": "spend_use",
      "use_type": "charges",
      "amount": 1,
      "card_id": "source"
    },
    {
      "template": "chaos_reveal_replace",
      "reveal_count": 2,
      "resolve_count": 1,
      "ability_id": "source"
    },
    {
      "template": "after_reveal_if_resolved_symbol",
      "body": {
        "template": "take_horror",
        "amount": 1
      }
    }
  ],
  "translation": "full_expand",
  "match_kind": "reveal_chaos_token",
  "phase": "simultaneous",
  "timing": "would_reveal_chaos_token",
  "timing_word": "would"
}
```

### 12071 · Cosmic Flame

- **类型**：`asset`
- **卡面全文**：Uses (4 charges). / [action]: <b>Fight</b> ([willpower]). You get +2 [willpower] and deal +1 damage for this attack. If you succeed, you may spend 1 charge to deal 1 damage to an enemy at your location. If you reveal a [skull] token during this test, remove 1 charge from Cosmic Flame (if you cannot, take 1 damage and discard this card).

#### 段 0 · `action` · `action:0` · **partial**

**原文**

```text
Fight ([willpower]). You get +2 [willpower] and deal +1 damage for this attack. If you succeed, you may spend 1 charge to deal 1 damage to an enemy at your location. If you reveal a [skull] token during this test, remove 1 charge from Cosmic Flame (if you cannot, take 1 damage and discard this card).
```

- **template**：`skill_test`
- **translation**：`if_revealed_skull`
- **action_types**：`['activate', 'fight']`
- **notes**：partial: succeed may-spend +damage / +willpower not yet; if_revealed skull path full

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "status": "partial",
  "translation": "if_revealed_skull",
  "action_cost": 1,
  "action_types": [
    "activate",
    "fight"
  ],
  "template": "skill_test",
  "skill": "willpower",
  "difficulty": 0,
  "if_revealed": {
    "kind": "skull",
    "mode": "any",
    "then": {
      "template": "if_else",
      "condition": "source_has_use",
      "then": {
        "template": "spend_use",
        "use_type": "charges",
        "amount": 1,
        "card_id": "source"
      },
      "else": {
        "template": "seq",
        "steps": [
          {
            "template": "take_damage",
            "amount": 1
          },
          {
            "template": "discard_source"
          }
        ]
      }
    }
  },
  "notes": "partial: succeed may-spend +damage / +willpower not yet; if_revealed skull path full"
}
```

### 12098 · The Gold Bug

- **类型**：`asset`
- **卡面全文**：<b>Revelation</b> - Put The Gold Bug into play in your threat area. It cannot leave play except by the [action] ability below. / You get -1 health and -1 sanity. / [action]: Shuffle the Gold Bug into your deck.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put The Gold Bug into play in your threat area. It cannot leave play except by the
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

### 12099 · The Nameless Lurker

- **类型**：`enemy`
- **卡面全文**：Aloof. / <b>Spawn</b> - Farthest empty location. / <b>Forced</b> - When the investigation phase ends, if The Nameless Lurker is ready and has no doom on it: Place 1 doom on it.

#### 段 0 · `forced` · `forced:0` · **effect_only**

**原文**

```text
Place 1 doom on it.
```

- **trigger**：When the investigation phase ends, if The Nameless Lurker is ready and has no doom on it
- **template**：`place_doom_on_source`
- **hook**：match=`` · phase=`simultaneous` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "When the investigation phase ends, if The Nameless Lurker is ready and has no doom on it",
  "template": "place_doom_on_source",
  "amount": 1,
  "phase": "simultaneous",
  "timing_word": "when"
}
```

### 12102 · Pursued

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Put Pursued into play in your threat area. / <b>Forced</b> - After an enemy enters <i>(moves into or spawns at)</i> your location: Take 1 horror. / [action][action]: Discard Pursued.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put Pursued into play in your threat area.
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

#### 段 1 · `forced` · `forced:1` · **effect_only**

**原文**

```text
Take 1 horror.
```

- **trigger**：After an enemy enters (moves into or spawns at) your location
- **template**：`take_horror`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "After an enemy enters (moves into or spawns at) your location",
  "template": "take_horror",
  "amount": 1,
  "direct": false,
  "phase": "after",
  "timing_word": "after"
}
```

#### 段 2 · `action` · `action:2` · **full**

**原文**

```text
[action]: Discard Pursued.
```

- **template**：`discard_source`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 2,
  "register_as": "action",
  "ability_id": "action:2",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 2,
  "action_types": [
    "activate"
  ],
  "status": "full",
  "template": "discard_source"
}
```

### 12103 · Syndicate Obligations

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Put Syndicate Obligations into play in your threat area. / <b>Forced</b> - After you spend 1 or more resources: Take 1 damage. / [action][action]: Discard Syndicate Obligations.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put Syndicate Obligations into play in your threat area.
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

#### 段 1 · `forced` · `forced:1` · **effect_only**

**原文**

```text
Take 1 damage.
```

- **trigger**：After you spend 1 or more resources
- **template**：`take_damage`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "After you spend 1 or more resources",
  "template": "take_damage",
  "amount": 1,
  "direct": false,
  "phase": "after",
  "timing_word": "after"
}
```

#### 段 2 · `action` · `action:2` · **full**

**原文**

```text
[action]: Discard Syndicate Obligations.
```

- **template**：`discard_source`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 2,
  "register_as": "action",
  "ability_id": "action:2",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 2,
  "action_types": [
    "activate"
  ],
  "status": "full",
  "template": "discard_source"
}
```

### 12104 · Wounded

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Put Wounded into play in your threat area. / <b>Forced</b> - The first time you move each turn: Take 1 damage. / [action][action]: Discard Wounded.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put Wounded into play in your threat area.
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

#### 段 1 · `forced` · `forced:1` · **effect_only**

**原文**

```text
Take 1 damage.
```

- **trigger**：The first time you move each turn
- **template**：`take_damage`
- **hook**：match=`` · phase=`simultaneous` · timing=``

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "The first time you move each turn",
  "template": "take_damage",
  "amount": 1,
  "direct": false,
  "phase": "simultaneous",
  "timing_word": "the first time"
}
```

#### 段 2 · `action` · `action:2` · **full**

**原文**

```text
[action]: Discard Wounded.
```

- **template**：`discard_source`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 2,
  "register_as": "action",
  "ability_id": "action:2",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 2,
  "action_types": [
    "activate"
  ],
  "status": "full",
  "template": "discard_source"
}
```

## 遭遇包 core_2026_encounter

源文件：`data/arkhamdb/imported/core_2026_encounter.json`

| 卡码 | 名称 | 类型 | 已编译段 |
|---|---|---|---:|
| 12106 | Past Curfew | agenda | 1/1 |
| 12107 | Lit Up | agenda | 1/1 |
| 12108 | Wild Flames | agenda | 2/2 |
| 12112 | Blaze of Glory | act | 2/2 |
| 12113 | Your Friend's Room | location | 1/1 |
| 12116 | Miskatonic Quad | location | 1/1 |
| 12117 | Dormitories | location | 1/1 |
| 12118 | Science Hall | location | 1/1 |
| 12119 | Warren Observatory | location | 1/1 |
| 12120 | Orne Library | location | 1/1 |
| 12122 | Hellhound | enemy | 1/1 |
| 12124 | Cosmic Evils | treachery | 1/1 |
| 12125 | Unspeakable Truths | treachery | 3/3 |
| 12126 | Forbidden Secrets | treachery | 1/1 |
| 12127 | Extraplanar Visions | treachery | 1/1 |
| 12128 | Wild Compulsion | treachery | 1/1 |
| 12129 | Fire! | treachery | 3/3 |
| 12130 | Noxious Smoke | treachery | 1/1 |
| 12132 | Mutated Experiment | enemy | 1/1 |
| 12134 | Arkham Alive | agenda | 1/1 |
| 12135 | Emergent Evils | agenda | 1/1 |
| 12137 | Mark of Elokoss | treachery | 3/3 |
| 12145 | Downtown | location | 1/1 |
| 12157 | Arcane Lock | treachery | 2/2 |
| 12158 | Downpour | treachery | 1/1 |
| 12159 | Flash Flood | treachery | 2/2 |
| 12160 | Raising Suspicions | treachery | 1/1 |
| 12163 | Aerial Pursuit | treachery | 1/1 |
| 12164 | Rogue Gangster | enemy | 1/1 |
| 12165 | Crossfire | treachery | 1/1 |
| 12182 | Sewer Culvert | location | 1/1 |
| 12184 | Sewer Tunnels | location | 1/1 |
| 12185 | Sewer Tunnels | location | 1/1 |
| 12186 | Sewer Tunnels | location | 1/1 |
| 12187 | Sewer Tunnels | location | 1/1 |
| 12188 | Zealot | enemy | 1/1 |
| 12189 | Dark Magician | enemy | 1/1 |
| 12193 | Langour | treachery | 2/3 |

### 12106 · Past Curfew

- **类型**：`agenda`
- **卡面全文**：[action]: <b>Parley.</b> Test [intellect] (2). If you succeed, discard a Bystander enemy at your location. / In player order, each investigator tests [willpower] (3). Each investigator who fails takes 1 horror.

#### 段 0 · `action` · `action:0` · **full**

**原文**

```text
Parley. Test [intellect] (2). If you succeed, discard a Bystander enemy at your location.
```

- **template**：`skill_test`
- **action_types**：`['activate', 'parley']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate",
    "parley"
  ],
  "status": "full",
  "template": "skill_test",
  "skill": "intellect",
  "difficulty": 2,
  "st7": {
    "on_success": {
      "template": "discard_card",
      "trait": "Bystander",
      "at": "controller_location",
      "mode": "choose"
    }
  }
}
```

### 12107 · Lit Up

- **类型**：`agenda`
- **卡面全文**：[action]: <b>Parley.</b> Test [intellect] (2). If you succeed, discard a Bystander enemy at your location. / If they are still set aside, place 4 set-aside copies of Fire! in the encounter discard pile. / In player order, each investigator tests [agility] (3). Each investigator who fails takes 1 damage.

#### 段 0 · `action` · `action:0` · **full**

**原文**

```text
Parley. Test [intellect] (2). If you succeed, discard a Bystander enemy at your location.
```

- **template**：`skill_test`
- **action_types**：`['activate', 'parley']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate",
    "parley"
  ],
  "status": "full",
  "template": "skill_test",
  "skill": "intellect",
  "difficulty": 2,
  "st7": {
    "on_success": {
      "template": "discard_card",
      "trait": "Bystander",
      "at": "controller_location",
      "mode": "choose"
    }
  }
}
```

### 12108 · Wild Flames

- **类型**：`agenda`
- **卡面全文**：[action]: <b>Parley.</b> Test [intellect] (2). If you succeed, discard a Bystander enemy at your location. / <b>Forced</b> - After doom is placed on the agenda: The lead investigator draws the topmost copy of Fire! in the encounter discard pile / Each surviving investigator who has not resigned is defeated and suffers 1 physical trauma.

#### 段 0 · `action` · `action:0` · **full**

**原文**

```text
Parley. Test [intellect] (2). If you succeed, discard a Bystander enemy at your location.
```

- **template**：`skill_test`
- **action_types**：`['activate', 'parley']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate",
    "parley"
  ],
  "status": "full",
  "template": "skill_test",
  "skill": "intellect",
  "difficulty": 2,
  "st7": {
    "on_success": {
      "template": "discard_card",
      "trait": "Bystander",
      "at": "controller_location",
      "mode": "choose"
    }
  }
}
```

#### 段 1 · `forced` · `forced:1` · **full**

**原文**

```text
The lead investigator draws the topmost copy of Fire! in the encounter discard pile
```

- **trigger**：After doom is placed on the agenda
- **template**：`lead_draw_topmost_encounter_discard_copy`
- **hook**：match=`mythos_place_doom` · phase=`after` · timing=`after_mythos_place_doom`

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "full",
  "trigger": "After doom is placed on the agenda",
  "template": "lead_draw_topmost_encounter_discard_copy",
  "definition_id": "12129",
  "match_kind": "mythos_place_doom",
  "phase": "after",
  "timing": "after_mythos_place_doom",
  "timing_word": "after"
}
```

### 12112 · Blaze of Glory

- **类型**：`act`
- **卡面全文**：[fast] Spend 1 [per_investigator] clues, as a group: Deal 1 [per_investigator] damage to an enemy at your location. / [action]: <b>Resign.</b> You flee the burning campus. <i>(This does not provoke attacks of opportunity.)</i> / <b>Objective</b> - If the Servant of Flame is defeated: Advance. / <b>(→R1)</b> <i>(page 4)</i>

#### 段 0 · `free` · `free:0` · **partial**

**原文**

```text
Spend 1 [per_investigator] clues, as a group: Deal 1 [per_investigator] damage to an enemy at your location.
```

- **template**：`seq`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "free",
  "ability_id": "free:0",
  "ability_kind": "free",
  "window": "during_your_turn",
  "status": "partial",
  "template": "seq",
  "steps": [
    {
      "template": "spend_clues_group",
      "amount": 1,
      "per_investigator": true
    },
    {
      "template": "deal_damage",
      "amount": 1,
      "per_investigator": true,
      "target": "enemy_at_controller_location"
    }
  ]
}
```

#### 段 1 · `action` · `action:1` · **full**

**原文**

```text
Resign. You flee the burning campus. (This does not provoke attacks of opportunity.)
```

- **template**：`seq`
- **translation**：`full_expand`
- **action_types**：`['activate', 'resign']`

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "action",
  "ability_id": "action:1",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate",
    "resign"
  ],
  "status": "full",
  "template": "seq",
  "steps": [
    {
      "template": "nest_resign",
      "flow_id": "seq.effect.resign"
    }
  ],
  "translation": "full_expand"
}
```

### 12113 · Your Friend's Room

- **类型**：`location`
- **卡面全文**：[action]: <b>Engage.</b> Choose an enemy at a connecting location. That enemy moves to this location and engages you. This action does not provoke attacks of opportunity.

#### 段 0 · `action` · `action:0` · **full**

**原文**

```text
Engage. Choose an enemy at a connecting location. That enemy moves to this location and engages you. This action does not provoke attacks of opportunity.
```

- **template**：`seq`
- **translation**：`full_expand`
- **action_types**：`['activate', 'engage']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate",
    "engage"
  ],
  "status": "full",
  "template": "seq",
  "translation": "full_expand",
  "steps": [
    {
      "template": "no_provoke_aoo"
    },
    {
      "template": "pick_target",
      "filter": "enemy_at_connecting",
      "prompt_id": "pick:engage_connecting",
      "memory_key": "picked_enemy"
    },
    {
      "template": "suppress_auto_engage",
      "enemy": "memory:picked_enemy"
    },
    {
      "template": "nest_enemy_move_to",
      "flow_id": "seq.effect.move",
      "enemy": "memory:picked_enemy",
      "location": "source_location"
    },
    {
      "template": "nest_engage",
      "flow_id": "seq.engage",
      "enemy": "memory:picked_enemy",
      "investigator": "controller",
      "mode": "effect"
    }
  ]
}
```

### 12116 · Miskatonic Quad

- **类型**：`location`
- **卡面全文**：[fast] During your turn, if there are exactly 1 or 2 investigators in the game: Move to a connecting location. (Group limit once per round.)

#### 段 0 · `free` · `free:0` · **partial**

**原文**

```text
During your turn, if there are exactly 1 or 2 investigators in the game: Move to a connecting location. (Group limit once per round.)
```

- **template**：`seq`
- **translation**：`full_expand`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "free",
  "ability_id": "free:0",
  "ability_kind": "free",
  "window": "during_your_turn",
  "status": "partial",
  "translation": "full_expand",
  "condition": "investigators_in_game_1_or_2",
  "template": "seq",
  "steps": [
    {
      "template": "pick_target",
      "filter": "location_connecting",
      "prompt_id": "pick:move_connecting",
      "memory_key": "picked_location"
    },
    {
      "template": "nest_move_to",
      "location": "memory:picked_location"
    }
  ]
}
```

### 12117 · Dormitories

- **类型**：`location`
- **卡面全文**：[action]: Heal 1 damage and 1 horror. (Limit once per game.)

#### 段 0 · `action` · `action:0` · **partial**

**原文**

```text
Heal 1 damage and 1 horror. (Limit once per game.)
```

- **template**：`seq`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate"
  ],
  "status": "partial",
  "template": "seq",
  "steps": [
    {
      "template": "heal",
      "kind": "damage",
      "amount": 1
    },
    {
      "template": "heal",
      "kind": "horror",
      "amount": 1
    }
  ]
}
```

### 12118 · Science Hall

- **类型**：`location`
- **卡面全文**：<b>Forced</b> - After you discover 1 or more clues at Science Hall: Choose and discard 1 card from your hand.

#### 段 0 · `forced` · `forced:0` · **full**

**原文**

```text
Choose and discard 1 card from your hand.
```

- **trigger**：After you discover 1 or more clues at Science Hall
- **template**：`discard_card`
- **hook**：match=`discover_clue` · phase=`after` · timing=`after_discover_clue`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "full",
  "trigger": "After you discover 1 or more clues at Science Hall",
  "template": "discard_card",
  "flow_id": "seq.effect.discard_card",
  "from": "hand",
  "investigator": "controller",
  "amount": 1,
  "mode": "choose",
  "match_kind": "discover_clue",
  "phase": "after",
  "timing": "after_discover_clue",
  "timing_word": "after"
}
```

### 12119 · Warren Observatory

- **类型**：`location`
- **卡面全文**：[reaction] After you discover 1 or more clues at this location: Draw 1 card. (Limit once per round.)

#### 段 0 · `reaction` · `reaction:0` · **partial**

**原文**

```text
After you discover 1 or more clues at this location: Draw 1 card. (Limit once per round.)
```

- **trigger**：After you discover 1 or more clues at this location
- **template**：`draw`
- **hook**：match=`discover_clue` · phase=`after` · timing=`after_discover_clue`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "partial",
  "trigger": "After you discover 1 or more clues at this location",
  "template": "draw",
  "amount": 1,
  "match_kind": "discover_clue",
  "phase": "after",
  "timing": "after_discover_clue",
  "timing_word": "after"
}
```

### 12120 · Orne Library

- **类型**：`location`
- **卡面全文**：[action][action]: Draw 3 cards. (Limit once per game.)

#### 段 0 · `action` · `action:0` · **partial**

**原文**

```text
[action]: Draw 3 cards. (Limit once per game.)
```

- **template**：`draw`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 2,
  "action_types": [
    "activate"
  ],
  "status": "partial",
  "template": "draw",
  "amount": 3
}
```

### 12122 · Hellhound

- **类型**：`enemy`
- **卡面全文**：Hunter. / <b>Forced</b> - After Hellhound attacks you during the enemy phase: Choose and discard 1 asset you control.

#### 段 0 · `forced` · `forced:0` · **full**

**原文**

```text
Choose and discard 1 asset you control.
```

- **trigger**：After Hellhound attacks you during the enemy phase
- **template**：`discard_card`
- **hook**：match=`enemy_attack` · phase=`after` · timing=`after_enemy_attack`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "full",
  "trigger": "After Hellhound attacks you during the enemy phase",
  "template": "discard_card",
  "amount": 1,
  "mode": "choose",
  "at": "controlled_assets",
  "match_kind": "enemy_attack",
  "phase": "after",
  "timing": "after_enemy_attack",
  "timing_word": "after"
}
```

### 12124 · Cosmic Evils

- **类型**：`treachery`
- **卡面全文**：Peril. / <b>Revelation</b> - You must either (choose one): / - Place 1 doom on the current agenda. This effect can cause the agenda to advance. / - Take 1 direct damage and 1 direct horror. Cosmic Evils gains surge.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
You must either (choose one): - Place 1 doom on the current agenda. This effect can cause the agenda to advance. - Take 1 direct damage and 1 direct horror. Cosmic Evils gains surge.
```

- **template**：`choice_must`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "choice_must",
  "prompt_id": "12124:revelation",
  "options": [
    {
      "id": "agenda",
      "template": "place_doom_on_current_agenda",
      "may_advance_agenda": true
    },
    {
      "id": "punish",
      "template": "seq",
      "steps": [
        {
          "template": "take_damage",
          "amount": 1,
          "direct": true
        },
        {
          "template": "take_horror",
          "amount": 1,
          "direct": true
        },
        {
          "template": "grant_surge"
        }
      ]
    }
  ]
}
```

### 12125 · Unspeakable Truths

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Put Unspeakable Truths into play in your threat area. Limit 1 per investigator. / <b>Forced</b> - After you discover 1 or more clues: Take 1 horror. / [action][action]: Discard Unspeakable Truths.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put Unspeakable Truths into play in your threat area. Limit 1 per investigator.
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

#### 段 1 · `forced` · `forced:1` · **full**

**原文**

```text
Take 1 horror.
```

- **trigger**：After you discover 1 or more clues
- **template**：`take_horror`
- **hook**：match=`discover_clue` · phase=`after` · timing=`after_discover_clue`

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "full",
  "trigger": "After you discover 1 or more clues",
  "template": "take_horror",
  "amount": 1,
  "direct": false,
  "match_kind": "discover_clue",
  "phase": "after",
  "timing": "after_discover_clue",
  "timing_word": "after"
}
```

#### 段 2 · `action` · `action:2` · **full**

**原文**

```text
[action]: Discard Unspeakable Truths.
```

- **template**：`discard_source`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 2,
  "register_as": "action",
  "ability_id": "action:2",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 2,
  "action_types": [
    "activate"
  ],
  "status": "full",
  "template": "discard_source"
}
```

### 12126 · Forbidden Secrets

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - If you have no clues, Forbidden Secrets gains surge. Otherwise, test [intellect] (3). For each point you fail by, you must either place 1 of your clues on your location, or take 1 horror.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
If you have no clues, Forbidden Secrets gains surge. Otherwise, test [intellect] (3). For each point you fail by, you must either place 1 of your clues on your location, or take 1 horror.
```

- **template**：`if_else`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "if_else",
  "if_kind": "condition",
  "evaluate": "at_entry",
  "condition": "investigator_has_no_clues",
  "then": {
    "template": "grant_surge"
  },
  "else": {
    "template": "skill_test",
    "skill": "intellect",
    "difficulty": 3,
    "st7": {
      "on_fail_by_each": {
        "template": "choice_must",
        "prompt_id": "12126:fail_by",
        "options": [
          {
            "id": "clue",
            "template": "place_clue_on_location"
          },
          {
            "id": "horror",
            "template": "take_horror",
            "amount": 1
          }
        ]
      }
    }
  }
}
```

### 12127 · Extraplanar Visions

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Test [willpower] or [intellect] (X), where X is the number of cards in your hand. If you fail, take 1 damage and discard 1 card at random from your hand.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Test [willpower] or [intellect] (X), where X is the number of cards in your hand. If you fail, take 1 damage and discard 1 card at random from your hand.
```

- **template**：`seq`
- **translation**：`full_expand`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "seq",
  "translation": "full_expand",
  "steps": [
    {
      "template": "pick_option",
      "options": [
        "willpower",
        "intellect"
      ],
      "prompt_id": "skill_test:willpower_or_intellect",
      "memory_key": "picked_skill"
    },
    {
      "template": "nest_skill_test",
      "flow_id": "seq.skill_test",
      "investigator": "controller",
      "skill": "memory:picked_skill",
      "st7": {
        "on_fail": {
          "template": "seq",
          "steps": [
            {
              "template": "take_damage",
              "flow_id": "seq.effect.damage",
              "kind": "damage",
              "amount": 1,
              "target": "controller"
            },
            {
              "template": "discard_card",
              "flow_id": "seq.effect.discard_card",
              "from": "hand",
              "investigator": "controller",
              "amount": 1,
              "mode": "random"
            }
          ]
        }
      },
      "difficulty_source": "hand_count"
    }
  ]
}
```

### 12128 · Wild Compulsion

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Test [willpower] (3). For each point you fail by, you must either discard 1 card at random from your hand, or lose 1 resource.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Test [willpower] (3). For each point you fail by, you must either discard 1 card at random from your hand, or lose 1 resource.
```

- **template**：`skill_test`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "skill_test",
  "skill": "willpower",
  "difficulty": 3,
  "st7": {
    "on_fail_by_each": {
      "template": "choice_must",
      "prompt_id": "fail_by:discard_or_lose_resource",
      "options": [
        {
          "id": "discard",
          "template": "discard_card",
          "flow_id": "seq.effect.discard_card",
          "from": "hand",
          "investigator": "controller",
          "amount": 1,
          "mode": "random"
        },
        {
          "id": "resource",
          "template": "lose_resources",
          "amount": 1
        }
      ]
    }
  }
}
```

### 12129 · Fire!

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Attach Fire! to the nearest location without Fire! attached. / <b>Forced</b> - When the investigation phase ends: Each non-[[Elite]] card with health at this location takes 1 direct damage. / [action]: Test [agility] (3). If you succeed, discard Fire!

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Attach Fire! to the nearest location without Fire! attached.
```

- **template**：`attach_nearest_without_same`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "attach_nearest_without_same"
}
```

#### 段 1 · `forced` · `forced:1` · **full**

**原文**

```text
Each non-[[Elite]] card with health at this location takes 1 direct damage.
```

- **trigger**：When the investigation phase ends
- **template**：`deal_damage`
- **hook**：match=`investigation_phase_ends` · phase=`simultaneous` · timing=`when_investigation_phase_ends`

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "full",
  "trigger": "When the investigation phase ends",
  "template": "deal_damage",
  "amount": 1,
  "direct": true,
  "target": "non_elite_with_health_at_attached_location",
  "match_kind": "investigation_phase_ends",
  "phase": "simultaneous",
  "timing": "when_investigation_phase_ends",
  "timing_word": "when"
}
```

#### 段 2 · `action` · `action:2` · **partial**

**原文**

```text
Test [agility] (3). If you succeed, discard Fire!
```

- **template**：`skill_test`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 2,
  "register_as": "action",
  "ability_id": "action:2",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate"
  ],
  "status": "partial",
  "template": "skill_test",
  "skill": "agility",
  "difficulty": 3,
  "st7": {
    "on_success": {
      "template": "discard_source"
    }
  }
}
```

### 12130 · Noxious Smoke

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Test [willpower] or [agility] (3). Take 1 damage for each point you fail by.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Test [willpower] or [agility] (3). Take 1 damage for each point you fail by.
```

- **template**：`seq`
- **translation**：`full_expand`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "seq",
  "translation": "full_expand",
  "steps": [
    {
      "template": "pick_option",
      "options": [
        "willpower",
        "agility"
      ],
      "prompt_id": "skill_test:willpower_or_agility",
      "memory_key": "picked_skill"
    },
    {
      "template": "nest_skill_test",
      "flow_id": "seq.skill_test",
      "investigator": "controller",
      "skill": "memory:picked_skill",
      "st7": {
        "on_fail_by_each": {
          "template": "take_damage",
          "flow_id": "seq.effect.damage",
          "kind": "damage",
          "amount": 1,
          "target": "controller"
        }
      },
      "difficulty": 3
    }
  ]
}
```

### 12132 · Mutated Experiment

- **类型**：`enemy`
- **卡面全文**：<b>Forced</b> - When this enemy is defeated: Each investigator at its location takes 1 horror.

#### 段 0 · `forced` · `forced:0` · **full**

**原文**

```text
Each investigator at its location takes 1 horror.
```

- **trigger**：When this enemy is defeated
- **template**：`take_horror`
- **hook**：match=`enemy_defeated` · phase=`simultaneous` · timing=`when_enemy_defeated`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "full",
  "trigger": "When this enemy is defeated",
  "template": "take_horror",
  "amount": 1,
  "direct": false,
  "target": {
    "each_in": {
      "matching": {
        "entity": "investigator",
        "at": {
          "location_of": {
            "ref": "source"
          }
        }
      }
    }
  },
  "match_kind": "enemy_defeated",
  "phase": "simultaneous",
  "timing": "when_enemy_defeated",
  "timing_word": "when"
}
```

### 12134 · Arkham Alive

- **类型**：`agenda`
- **卡面全文**：[action]: <b>Resign.</b> You return to compare notes with Dr. Armitage on your friend's whereabouts. / One at a time, each investigator draws 1 copy of the set-aside Mark of Elokoss weakness. Each investigator is now the bearer of that weakness. <i>(Add that card to that investigator's deck, ignoring deckbuilding restrictions. It does not count toward that investigator's deck size.

#### 段 0 · `action` · `action:0` · **full**

**原文**

```text
Resign. You return to compare notes with Dr. Armitage on your friend's whereabouts.
```

- **template**：`seq`
- **translation**：`full_expand`
- **action_types**：`['activate', 'resign']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate",
    "resign"
  ],
  "status": "full",
  "template": "seq",
  "steps": [
    {
      "template": "nest_resign",
      "flow_id": "seq.effect.resign"
    }
  ],
  "translation": "full_expand"
}
```

### 12135 · Emergent Evils

- **类型**：`agenda`
- **卡面全文**：[action]: <b>Resign.</b> You return to compare notes with Dr. Armitage on your friend's whereabouts. / Each investigator immediately resigns.

#### 段 0 · `action` · `action:0` · **full**

**原文**

```text
Resign. You return to compare notes with Dr. Armitage on your friend's whereabouts.
```

- **template**：`seq`
- **translation**：`full_expand`
- **action_types**：`['activate', 'resign']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate",
    "resign"
  ],
  "status": "full",
  "template": "seq",
  "steps": [
    {
      "template": "nest_resign",
      "flow_id": "seq.effect.resign"
    }
  ],
  "translation": "full_expand"
}
```

### 12137 · Mark of Elokoss

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Put Mark of Elokoss into play in your threat area. / <b>Forced</b> - When your turn ends: Take 1 damage. Assign that damage to an asset you control, if able. / [action][action]: Discard Mark of Elokoss.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put Mark of Elokoss into play in your threat area.
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

#### 段 1 · `forced` · `forced:1` · **effect_only**

**原文**

```text
Take 1 damage. Assign that damage to an asset you control, if able.
```

- **trigger**：When your turn ends
- **template**：`take_damage`
- **hook**：match=`` · phase=`simultaneous` · timing=``

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "When your turn ends",
  "template": "take_damage",
  "amount": 1,
  "direct": false,
  "phase": "simultaneous",
  "timing_word": "when"
}
```

#### 段 2 · `action` · `action:2` · **full**

**原文**

```text
[action]: Discard Mark of Elokoss.
```

- **template**：`discard_source`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 2,
  "register_as": "action",
  "ability_id": "action:2",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 2,
  "action_types": [
    "activate"
  ],
  "status": "full",
  "template": "discard_source"
}
```

### 12145 · Downtown

- **类型**：`location`
- **卡面全文**：[reaction] After you discover 1 or more clues at this location: Gain 1 resource.

#### 段 0 · `reaction` · `reaction:0` · **full**

**原文**

```text
After you discover 1 or more clues at this location: Gain 1 resource.
```

- **trigger**：After you discover 1 or more clues at this location
- **template**：`gain_resources`
- **hook**：match=`discover_clue` · phase=`after` · timing=`after_discover_clue`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "full",
  "trigger": "After you discover 1 or more clues at this location",
  "template": "gain_resources",
  "amount": 1,
  "match_kind": "discover_clue",
  "phase": "after",
  "timing": "after_discover_clue",
  "timing_word": "after"
}
```

### 12157 · Arcane Lock

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Attach Arcane Lock to your location. Limit 1 per location. / As an additional cost to enter or leave attached location, you must spend 1 action. / [action]: Test [willpower] or [intellect] (4). If you succeed, discard Arcane Lock.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Attach Arcane Lock to your location. Limit 1 per location. As an additional cost to enter or leave attached location, you must spend 1 action.
```

- **template**：`attach_controller_location`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "attach_controller_location"
}
```

#### 段 1 · `action` · `action:1` · **full**

**原文**

```text
Test [willpower] or [intellect] (4). If you succeed, discard Arcane Lock.
```

- **template**：`seq`
- **translation**：`full_expand`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "action",
  "ability_id": "action:1",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate"
  ],
  "status": "full",
  "template": "seq",
  "translation": "full_expand",
  "steps": [
    {
      "template": "pick_option",
      "options": [
        "willpower",
        "intellect"
      ],
      "prompt_id": "skill_test:willpower_or_intellect",
      "memory_key": "picked_skill"
    },
    {
      "template": "nest_skill_test",
      "flow_id": "seq.skill_test",
      "investigator": "controller",
      "skill": "memory:picked_skill",
      "st7": {
        "on_success": {
          "template": "discard_source",
          "flow_id": "seq.effect.discard_card",
          "card_id": "source"
        }
      },
      "difficulty": 4
    }
  ]
}
```

### 12158 · Downpour

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Test [agility] (3). For each point you fail by, you must either lose 1 action or place 1 of your clues on your location.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Test [agility] (3). For each point you fail by, you must either lose 1 action or place 1 of your clues on your location.
```

- **template**：`skill_test`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "skill_test",
  "skill": "agility",
  "difficulty": 3,
  "st7": {
    "on_fail_by_each": {
      "template": "choice_must",
      "prompt_id": "fail_by:lose_action_or_clue",
      "options": [
        {
          "id": "action",
          "template": "lose_action",
          "amount": 1
        },
        {
          "id": "clue",
          "template": "place_clue_on_location"
        }
      ]
    }
  }
}
```

### 12159 · Flash Flood

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Attach Flash Flood to your location. / Attached location gets +4 shroud. / <b>Forced</b> - When the round ends: Discard Flash Flood.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Attach Flash Flood to your location. Attached location gets +4 shroud.
```

- **template**：`attach_controller_location`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "attach_controller_location"
}
```

#### 段 1 · `forced` · `forced:1` · **effect_only**

**原文**

```text
Discard Flash Flood.
```

- **trigger**：When the round ends
- **template**：`discard_source`
- **hook**：match=`` · phase=`simultaneous` · timing=``

**编译 JSON**

```json
{
  "segment_index": 1,
  "register_as": "forced",
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "When the round ends",
  "template": "discard_source",
  "phase": "simultaneous",
  "timing_word": "when"
}
```

### 12160 · Raising Suspicions

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Place 1 doom on the nearest enemy with no doom on it. If no doom was placed by this effect, Raising Suspicions gains surge.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Place 1 doom on the nearest enemy with no doom on it. If no doom was placed by this effect, Raising Suspicions gains surge.
```

- **template**：`seq`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "seq",
  "steps": [
    {
      "template": "place_doom_nearest_enemy_without_doom"
    },
    {
      "template": "if_else",
      "if_kind": "condition",
      "evaluate": "after_step",
      "condition": "previous_step_not_created",
      "then": {
        "template": "grant_surge"
      }
    }
  ]
}
```

### 12163 · Aerial Pursuit

- **类型**：`treachery`
- **卡面全文**：Surge. / <b>Revelation</b> - The nearest non-[[Elite]] enemy moves once toward your location. If it engages an investigator, it makes an immediate attack.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
The nearest non-[[Elite]] enemy moves once toward your location. If it engages an investigator, it makes an immediate attack.
```

- **template**：`seq`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "seq",
  "steps": [
    {
      "template": "resolve_location",
      "target": "drawer_location"
    },
    {
      "template": "nest_enemy_move",
      "trait_exclude": [
        "Elite"
      ]
    },
    {
      "template": "if_else",
      "if_kind": "condition",
      "evaluate": "after_step",
      "condition": "previous_step_engaged_investigator",
      "then": {
        "template": "nest_enemy_attack"
      }
    }
  ]
}
```

### 12164 · Rogue Gangster

- **类型**：`enemy`
- **卡面全文**：Hunter. Prey (most resources). Retaliate. / <b>Forced</b> - After Rogue Gangster engages you: Lose 1 resource. If you cannot, this enemy attacks you.

#### 段 0 · `forced` · `forced:0` · **effect_only**

**原文**

```text
Lose 1 resource. If you cannot, this enemy attacks you.
```

- **trigger**：After Rogue Gangster engages you
- **template**：`seq`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "After Rogue Gangster engages you",
  "template": "seq",
  "steps": [
    {
      "template": "lose_resources",
      "amount": 1
    },
    {
      "template": "if_else",
      "if_kind": "condition",
      "evaluate": "after_step",
      "condition": "previous_step_not_created",
      "then": {
        "template": "nest_enemy_attack",
        "enemy": "source",
        "target": "controller"
      }
    }
  ],
  "phase": "after",
  "timing_word": "after"
}
```

### 12165 · Crossfire

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Test [agility] (3). If you fail, each investigator at your location takes 1 damage.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Test [agility] (3). If you fail, each investigator at your location takes 1 damage.
```

- **template**：`skill_test`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "skill_test",
  "skill": "agility",
  "difficulty": 3,
  "st7": {
    "on_fail": {
      "template": "deal_damage",
      "amount": 1,
      "target": {
        "each_in": {
          "matching": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  }
}
```

### 12182 · Sewer Culvert

- **类型**：`location`
- **卡面全文**：Sewer Culvert is connected to each Sewer Tunnels location, and vice versa. / [action]: <b>Resign.</b> <i>"I can't take it any more!"</i> You flee the sewers. / Sewer Culvert is connected to each Sewer Tunnels location, and vice versa.

#### 段 0 · `action` · `action:0` · **full**

**原文**

```text
Resign. "I can't take it any more!" You flee the sewers.
```

- **template**：`seq`
- **translation**：`full_expand`
- **action_types**：`['activate', 'resign']`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "action",
  "ability_id": "action:0",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 1,
  "action_types": [
    "activate",
    "resign"
  ],
  "status": "full",
  "template": "seq",
  "steps": [
    {
      "template": "nest_resign",
      "flow_id": "seq.effect.resign"
    }
  ],
  "translation": "full_expand"
}
```

### 12184 · Sewer Tunnels

- **类型**：`location`
- **卡面全文**：<b>Forced</b> - After you enter this location: Lose 1 action.

#### 段 0 · `forced` · `forced:0` · **effect_only**

**原文**

```text
Lose 1 action.
```

- **trigger**：After you enter this location
- **template**：`lose_action`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "After you enter this location",
  "template": "lose_action",
  "amount": 1,
  "phase": "after",
  "timing_word": "after"
}
```

### 12185 · Sewer Tunnels

- **类型**：`location`
- **卡面全文**：<b>Forced</b> - When you end your turn at this location: Take 1 horror.

#### 段 0 · `forced` · `forced:0` · **effect_only**

**原文**

```text
Take 1 horror.
```

- **trigger**：When you end your turn at this location
- **template**：`take_horror`
- **hook**：match=`` · phase=`simultaneous` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "When you end your turn at this location",
  "template": "take_horror",
  "amount": 1,
  "direct": false,
  "phase": "simultaneous",
  "timing_word": "when"
}
```

### 12186 · Sewer Tunnels

- **类型**：`location`
- **卡面全文**：[reaction] When you end your turn at this location: Gain 1 resource.

#### 段 0 · `reaction` · `reaction:0` · **effect_only**

**原文**

```text
When you end your turn at this location: Gain 1 resource.
```

- **trigger**：When you end your turn at this location
- **template**：`gain_resources`
- **hook**：match=`` · phase=`simultaneous` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "reaction",
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "status": "effect_only",
  "trigger": "When you end your turn at this location",
  "template": "gain_resources",
  "amount": 1,
  "phase": "simultaneous",
  "timing_word": "when"
}
```

### 12187 · Sewer Tunnels

- **类型**：`location`
- **卡面全文**：<b>Forced</b> - When you end your turn at this location: Choose and discard 1 card from your hand.

#### 段 0 · `forced` · `forced:0` · **effect_only**

**原文**

```text
Choose and discard 1 card from your hand.
```

- **trigger**：When you end your turn at this location
- **template**：`discard_card`
- **hook**：match=`` · phase=`simultaneous` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "When you end your turn at this location",
  "template": "discard_card",
  "flow_id": "seq.effect.discard_card",
  "from": "hand",
  "investigator": "controller",
  "amount": 1,
  "mode": "choose",
  "phase": "simultaneous",
  "timing_word": "when"
}
```

### 12188 · Zealot

- **类型**：`enemy`
- **卡面全文**：Aloof. / <b>Forced</b> - After this enemy enters play: Place 1 doom on it.

#### 段 0 · `forced` · `forced:0` · **effect_only**

**原文**

```text
Place 1 doom on it.
```

- **trigger**：After this enemy enters play
- **template**：`place_doom_on_source`
- **hook**：match=`` · phase=`after` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "After this enemy enters play",
  "template": "place_doom_on_source",
  "amount": 1,
  "phase": "after",
  "timing_word": "after"
}
```

### 12189 · Dark Magician

- **类型**：`enemy`
- **卡面全文**：Hunter. Retaliate. / <b>Forced</b> - When the round ends: Place 1 doom on the enemy with no doom on it nearest to Dark Magician.

#### 段 0 · `forced` · `forced:0` · **effect_only**

**原文**

```text
Place 1 doom on the enemy with no doom on it nearest to Dark Magician.
```

- **trigger**：When the round ends
- **template**：`place_doom_nearest_to_source`
- **hook**：match=`` · phase=`simultaneous` · timing=``

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "forced",
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "status": "effect_only",
  "trigger": "When the round ends",
  "template": "place_doom_nearest_to_source",
  "amount": 1,
  "phase": "simultaneous",
  "timing_word": "when"
}
```

### 12193 · Langour

- **类型**：`treachery`
- **卡面全文**：<b>Revelation</b> - Put Languor into play in your threat area. Limit 1 per investigator. / <b>Forced</b> - After your turn begins: Discard the top card of your deck. If it is a weakness, draw it. Otherwise, you cannot play or commit cards of that type <i>(asset, event, or skill)</i> this round. / [action][action]: Discard Languor.

#### 段 0 · `revelation` · `revelation:0` · **partial**

**原文**

```text
Put Languor into play in your threat area. Limit 1 per investigator.
```

- **template**：`enter_threat_area`

**编译 JSON**

```json
{
  "segment_index": 0,
  "register_as": "revelation",
  "ability_id": "revelation:0",
  "status": "partial",
  "template": "enter_threat_area"
}
```

#### 段 2 · `action` · `action:2` · **full**

**原文**

```text
[action]: Discard Languor.
```

- **template**：`discard_source`
- **action_types**：`['activate']`

**编译 JSON**

```json
{
  "segment_index": 2,
  "register_as": "action",
  "ability_id": "action:2",
  "ability_kind": "action",
  "window": "during_your_turn",
  "action_cost": 2,
  "action_types": [
    "activate"
  ],
  "status": "full",
  "template": "discard_source"
}
```

## 状态统计（已编译条目）

| status | 数量 |
|---|---:|
| `full` | 25 |
| `partial` | 32 |
| `effect_only` | 18 |
| `other` | 0 |

## 维护

重新生成：

```bash
python3 tools/gen_translation_catalog.py
```

