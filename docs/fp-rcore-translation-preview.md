# Revised Core · AbilitySpecIr 转译预览（活文档）

> **文本 IR 版**：[fp-cards-ir.md](fp-cards-ir.md)（书写形）· [fp-ir-edition.md](fp-ir-edition.md)  
> **打开本页即可扫进度**。每批（R1 / R2 / …）合入后立刻更新：索引 + **英文原文** + 短 IR。  
> **基线**：`imported/rcore.json` + `imported/core_encounter.json`  
> **分母**：有能力正文 **189**（玩家 113 + 遭遇 76；空正文 7 不计）  
> **计划**：[fp-notz-translation-plan.md](fp-notz-translation-plan.md) · **schema**：[fp-ability-ir-schema.md](fp-ability-ir-schema.md)  
> **PR 栈**：R0 [#197](https://github.com/BlastMasterCreeper/arkhamhorror/pull/197) · R1+R2 [#198](https://github.com/BlastMasterCreeper/arkhamhorror/pull/198)

---

## 进度条

| 口径 | 数 |
|---|---:|
| 分母（有正文） | **189** |
| 已交付卡（≥1 条 AbilitySpecIr） | **180**（+ **9** grant = **189 / 189**） |
| 仍未完成 | **0** 🎉 |
| 最新批次 | **R12** ✅（38 IR · 3 冒险参考卡 grant · Revised Core 100% 清零） |

**状态图例**：`done` = fixture + `imported/*/ability_spec_ir` · `alias` = 与既有树同构 · `grant` = Permanent/Constant 挂载（无 AbilitySpec） · `deferred` = schema 缺口本批跳过

---

## 索引（按 id）

| 批 | id | 名 | 原码 | cardtype | kind | 状态 | fixture |
|---|---|---|---|---|---|---|---|
| R1 | **01588** | Emergency Cache | 01088 | event | `play` | alias | `EMERGENCY_CACHE_01588_PLAY_JSON` |
| R1 | **01557** | Hot Streak | 01057 | event | `play` | done | `HOT_STREAK_01557_PLAY_JSON` |
| R1 | **01693** | Emergency Cache↑ | 02194 | event | `play` | done | `EMERGENCY_CACHE_01693_PLAY_JSON` |
| R1 | **01564** | Drawn to the Flame | 01064 | event | `play` | done | `DRAWN_TO_THE_FLAME_01564_PLAY_JSON` |
| R1 | **01537** | Working a Hunch | 01037 | event | `play` | done | `WORKING_A_HUNCH_01537_PLAY_JSON` |
| R1 | **01522** | Evidence! | 01022 | event | `play` | done | `EVIDENCE_01522_PLAY_JSON` |
| R1 | **01552** | Sneak Attack | 01052 | event | `play` | done | `SNEAK_ATTACK_01552_PLAY_JSON` |
| R2 | **01526** | Extra Ammunition | 01026 | event | `play` | done | `EXTRA_AMMUNITION_01526_PLAY_JSON` |
| R2 | **01543** | Cryptic Research | 01043 | event | `play` | done | `CRYPTIC_RESEARCH_01543_PLAY_JSON` |
| R2 | **01546** | Pickpocketing | 01046 | asset | `reaction` | done | `PICKPOCKETING_01546_REACTION_JSON` |
| R2 | **01575** | Rabbit's Foot | 01075 | asset | `reaction` | done | `RABBITS_FOOT_01575_REACTION_JSON` |
| R2 | **01126** | Southside | — | location | `action` | done | `SOUTHSIDE_01126_ACTION_JSON` |
| R2 | **01128** | St. Mary's Hospital | — | location | `action` | done | `ST_MARYS_01128_ACTION_JSON` |
| R2 | **01130** | Downtown | — | location | `action` | done | `DOWNTOWN_01130_ACTION_JSON` |
| R2 | **01131** | Downtown | — | location | `action` | done | `DOWNTOWN_01131_ACTION_JSON` |
| R2 | **01113** | Attic | — | location | `forced` | done | `ATTIC_01113_FORCED_JSON` |
| R2 | **01114** | Cellar | — | location | `forced` | done | `CELLAR_01114_FORCED_JSON` |
| R3 | **01551** | Backstab | 01051 | event | `play` | done | `BACKSTAB_01551_PLAY_JSON` |
| R3 | **01579** | "Look what I found!" | 01079 | event | `play` | done | `LOOK_WHAT_I_FOUND_01579_PLAY_JSON` |
| R3 | **01597** | Paranoia | 01097 | treachery | `revelation` | done | `PARANOIA_01597_REVELATION_JSON` |
| R3 | **01523** | Dodge | 01023 | event | `play` | done | `DODGE_01523_PLAY_JSON` |
| R3 | **01565** | Ward of Protection | 01065 | event | `play` | done | `WARD_OF_PROTECTION_01565_PLAY_JSON` |
| R3 | **01578** | Cunning Distraction | 01078 | event | `play` | done | `CUNNING_DISTRACTION_01578_PLAY_JSON` |
| R3 | **01166** | Ancient Evils | — | treachery | `revelation` | done | `ANCIENT_EVILS_01166_REVELATION_JSON` |
| R3 | **01162** | Grasping Hands | — | treachery | `revelation` | done | `…_REVELATION_JSON`（`in_st_7_batch` 失败支+`amount:fail_by` 合并） |
| R3 | **01163** | Rotting Remains | — | treachery | `revelation` | done | `…_REVELATION_JSON`（`in_st_7_batch` 失败支+`amount:fail_by` 合并） |
| R3 | **01155** | Arkham Woods | — | location | `action` | done | `ARKHAM_WOODS_01155_ACTION_JSON` |
| R4 | **01516** | .45 Automatic | 01016 | asset | `action` | done | `AUTOMATIC_45_01516_ACTION_JSON` |
| R4 | **01586** | Knife | 01086 | asset | `action`×2 | done | `KNIFE_01586_ACTION_*` |
| R4 | **01587** | Flashlight | 01087 | asset | `action` | done | `FLASHLIGHT_01587_ACTION_JSON` |
| R4 | **01518** | Beat Cop | 01018 | asset | `constant`+`free` | done | `BEAT_COP_01518_CONSTANT_JSON` · `…_FREE_JSON` |
| R4 | **01576** | Stray Cat | 01076 | asset | `free` | done | `STRAY_CAT_01576_FREE_JSON` |
| R4 | **01533** | Dr. Milan Christopher | 01033 | asset | `constant`+`reaction` | done | `DR_MILAN_01533_CONSTANT_JSON` · `…_REACTION_JSON` |
| R4 | **01521** | Guard Dog | 01021 | asset | `reaction` | done | `GUARD_DOG_01521_REACTION_JSON` |
| R4 | **01513** | Dark Memory | 01013 | event | `play`+`forced` | done | `DARK_MEMORY_01513_PLAY_JSON` · `…_FORCED_JSON` |
| R5 | **01683** | First Aid | 03230 | asset | `action` | done | `FIRST_AID_01683_ACTION_JSON` |
| R5 | **01684** | "I've had worse…" | 02261 | event | `play` | done | `IVE_HAD_WORSE_01684_PLAY_JSON` |
| R5 | **01685** | Seeking Answers | 60227 | event | `play` | done | `SEEKING_ANSWERS_01685_PLAY_JSON` |
| R5 | **01686** | Old Book of Lore | 06279 | asset | `action` | done | `OLD_BOOK_OF_LORE_01686_ACTION_JSON`（R10 补齐） |
| R5 | **01687** | Lockpicks | 03031 | asset | `action` | done | `LOCKPICKS_01687_ACTION_JSON` |
| R5 | **01688** | .41 Derringer | 03234 | asset | `action` | done | `DERRINGER_41_01688_ACTION_JSON` |
| R5 | **01689** | Rite of Seeking | 51007 | asset | `action` | done | `RITE_OF_SEEKING_01689_ACTION_JSON` |
| R5 | **01690** | Scrying | 03236 | asset | `free` | done | `SCRYING_01690_FREE_JSON`（R10 补齐） |
| R5 | **01691** | Aquinnah | 02308 | asset | `reaction` | done | `AQUINNAH_01691_REACTION_JSON` |
| R5 | **01692** | Eucatastrophe | 05324 | event | `play` | done | `EUCATASTROPHE_01692_PLAY_JSON` |
| R5 | **01693** | Emergency Cache↑ | 02194 | event | `play` | done | （已在 R1） |
| R5 | **01694** | Charisma | 02158 | asset | `constant` | grant | additional ally slot（Grant） |
| R5 | **01695** | Relic Hunter | 02157 | asset | `constant` | grant | additional accessory slot（Grant） |
| R6 | **01115** | Parlor | — | location | `action` | done | `PARLOR_01115_ACTION_JSON` |
| R6 | **01121a** | Predator or Prey? | — | agenda | `action` | done | `PREDATOR_OR_PREY_01121A_ACTION_JSON` |
| R6 | **01122** | Time Is Running Short | — | agenda | `action` | done | `TIME_IS_RUNNING_SHORT_01122_ACTION_JSON` |
| R6 | **01124** | Your House | — | location | `forced` + `action` | done | `YOUR_HOUSE_01124_ACTION_JSON` |
| R6 | **01133** | Graveyard | — | location | `forced` | done | `GRAVEYARD_01133_FORCED_JSON` |
| R6 | **01134** | Northside | — | location | `action` | done | `NORTHSIDE_01134_ACTION_JSON` |
| R6 | **01135** | Hunting Shadow | — | treachery | `revelation` | done | `HUNTING_SHADOW_01135_REVELATION_JSON` |
| R6 | **01136** | False Lead | — | treachery | `revelation` | done | `FALSE_LEAD_01136_REVELATION_JSON` |
| R6 | **01149** | Main Path | — | location | `action` | done | `MAIN_PATH_01149_ACTION_JSON` |
| R6 | **01150** | Arkham Woods | — | location | `forced` | done | `ARKHAM_WOODS_01150_FORCED_JSON` |
| R6 | **01116** | Ghoul Priest | — | enemy | — | grant | Hunter / Retaliate / Prey |
| R6 | **01118** | Flesh-Eater | — | enemy | `instruction` | done | Spawn Attic |
| R6 | **01119** | Icy Ghoul | — | enemy | `instruction` | done | Spawn Cellar |
| R7 | **01159** | Ravenous Ghoul | — | enemy | — | grant | Hunter |
| R7 | **01161** | Swarm of Rats | — | enemy | — | grant | Prey |
| R8 | **01524** | Dynamite Blast | 01024 | event | `play` | done | `DYNAMITE_BLAST_01524_PLAY_JSON` |
| R8 | **01580** | Lucky! | 01080 | event | `play` | done | `LUCKY_01580_PLAY_JSON` |
| R8 | **01584** | Lucky!↑ | 01084 | event | `play` | done | `LUCKY_01584_PLAY_JSON` |
| R8 | **01583** | Close Call | 01083 | event | `play` | done | `CLOSE_CALL_01583_PLAY_JSON` |
| R8 | **01137** | "Wolf-Man" Drew | — | enemy | `forced` | done | `WOLF_MAN_DREW_01137_FORCED_JSON` |
| R8 | **01139** | Peter Warren | — | enemy | `action` | done | `PETER_WARREN_01139_ACTION_JSON` |
| R8 | **01140** | Victoria Devereux | — | enemy | `action` | done | `VICTORIA_DEVEREUX_01140_ACTION_JSON` |
| R8 | **01141** | Ruth Turner | — | enemy | `forced` | done | `RUTH_TURNER_01141_FORCED_JSON` |
| R8 | **01169** | Acolyte | — | enemy | `forced` | done | `ACOLYTE_01169_FORCED_JSON` |
| R8 | **01180** | Goat Spawn | — | enemy | `forced` | done | `GOAT_SPAWN_01180_FORCED_JSON` |
| R8 | **01181** | Young Deep One | — | enemy | `forced` | done | `YOUNG_DEEP_ONE_01181_FORCED_JSON` |
| R8 | **01151** | Arkham Woods | — | location | `forced` | done | `ARKHAM_WOODS_01151_FORCED_JSON` |
| R9 | **01559** | Holy Rosary | 01059 | asset | `constant` | done | `HOLY_ROSARY_01559_CONSTANT_JSON` |
| R9 | **01517** | Physical Training | 01017 | asset | `free` | done | `PHYSICAL_TRAINING_01517_FREE_0_JSON` · … |
| R9 | **01534** | Hyperawareness | 01034 | asset | `free` | done | `HYPERAWARENESS_01534_FREE_0_JSON` · … |
| R9 | **01549** | Hard Knocks | 01049 | asset | `free` | done | `HARD_KNOCKS_01549_FREE_0_JSON` · … |
| R9 | **01562** | Arcane Studies | 01062 | asset | `free` | done | `ARCANE_STUDIES_01562_FREE_0_JSON` · … |
| R9 | **01577** | Dig Deep | 01077 | asset | `free` | done | `DIG_DEEP_01577_FREE_0_JSON` · … |
| R9 | **01528** | Beat Cop↑ | 01028 | asset | `constant+free` | done | `BEAT_COP_01528_CONSTANT_JSON` · … |
| R9 | **01519** | First Aid | 01019 | asset | `action` | done | `FIRST_AID_01519_ACTION_JSON` |
| R9 | **01530** | Magnifying Glass | 01030 | asset | `constant` | done | `MAGNIFYING_GLASS_01530_CONSTANT_JSON` |
| R9 | **01540** | Magnifying Glass↑ | 01040 | asset | `constant+free` | done | `MAGNIFYING_GLASS_01540_CONSTANT_JSON` · … |
| R9 | **01544** | Switchblade | 01044 | asset | `action` | done | `SWITCHBLADE_01544_ACTION_JSON` |
| R9 | **01547** | .41 Derringer | 01047 | asset | `action` | done | `DERRINGER_41_01547_ACTION_JSON` |
| R9 | **01545** | Burglary | 01045 | asset | `action` | done | `BURGLARY_01545_ACTION_JSON` |
| R9 | **01582** | Aquinnah | 01082 | asset | `reaction` | done | `AQUINNAH_01582_REACTION_JSON` |
| R9 | **01527** | Police Badge | 01027 | asset | `constant+free` | done | `POLICE_BADGE_01527_CONSTANT_JSON` · … |
| R9 | **01535** | Medical Texts | 01035 | asset | `action` | done | `MEDICAL_TEXTS_01535_ACTION_JSON` |
| R9 | **01558** | Forbidden Knowledge | 01058 | asset | `free` | done | `FORBIDDEN_KNOWLEDGE_01558_FREE_JSON` |
| R9 | **01573** | Scavenging | 01073 | asset | `reaction` | done | `SCAVENGING_01573_REACTION_JSON` |
| R9 | **01601** | Mob Enforcer | 01101 | enemy | `action` | done | `MOB_ENFORCER_01601_ACTION_JSON` |
| R9 | **01602** | Silver Twilight Acolyte | 01102 | enemy | `forced` | done | `SILVER_TWILIGHT_ACOLYTE_01602_FORCED_JSON` |
| R10 | **01525** | Vicious Blow | 01025 | skill | `skill` | done | `VICIOUS_BLOW_01525_SKILL_JSON` |
| R10 | **01539** | Deduction | 01039 | skill | `skill` | done | `DEDUCTION_01539_SKILL_JSON` |
| R10 | **01553** | Opportunist | 01053 | skill | `skill` | done | `OPPORTUNIST_01553_SKILL_JSON` |
| R10 | **01567** | Fearless | 01067 | skill | `skill` | done | `FEARLESS_01567_SKILL_JSON` |
| R10 | **01581** | Survival Instinct | 01081 | skill | `skill` | done | `SURVIVAL_INSTINCT_01581_SKILL_JSON` |
| R10 | **01589** | Guts | 01089 | skill | `skill` | done | `GUTS_01589_SKILL_JSON` |
| R10 | **01590** | Perception | 01090 | skill | `skill` | done | `PERCEPTION_01590_SKILL_JSON` |
| R10 | **01591** | Overpower | 01091 | skill | `skill` | done | `OVERPOWER_01591_SKILL_JSON` |
| R10 | **01592** | Manual Dexterity | 01092 | skill | `skill` | done | `MANUAL_DEXTERITY_01592_SKILL_JSON` |
| R10 | **01501** | Roland Banks | 01001 | investigator | `reaction+forced` | done | `ROLAND_BANKS_01501_REACTION_JSON` · … |
| R10 | **01502** | Daisy Walker | 01002 | investigator | `constant+forced` | done | `DAISY_WALKER_01502_CONSTANT_JSON` · … |
| R10 | **01503** | "Skids" O'Toole | 01003 | investigator | `free+forced` | done | `SKIDS_OTOOLE_01503_FREE_JSON` · … |
| R10 | **01504** | Agnes Baker | 01004 | investigator | `reaction+forced` | done | `AGNES_BAKER_01504_REACTION_JSON` · … |
| R10 | **01505** | Wendy Adams | 01005 | investigator | `reaction+forced` | done | `WENDY_ADAMS_01505_REACTION_JSON` · … |
| R10 | **01531** | Old Book of Lore | 01031 | asset | `action` | done | `OLD_BOOK_OF_LORE_01531_ACTION_JSON` |
| R10 | **01532** | Research Librarian | 01032 | asset | `reaction` | done | `RESEARCH_LIBRARIAN_01532_REACTION_JSON` |
| R10 | **01561** | Scrying | 01061 | asset | `action` | done | `SCRYING_01561_ACTION_JSON` |
| R10 | **01563** | Arcane Initiate | 01063 | asset | `forced+free` | done | `ARCANE_INITIATE_01563_FORCED_JSON` · … |
| R10 | **01570** | Book of Shadows | 01070 | asset | `action` | done | `BOOK_OF_SHADOWS_01570_ACTION_JSON` |
| R10 | **01127** | Southside | — | location | `action` | done | `SOUTHSIDE_01127_ACTION_JSON` |
| R10 | **01129** | Miskatonic University | — | location | `action` | done | `MISKATONIC_UNIVERSITY_01129_ACTION_JSON` |
| R10 | **01593** | Unexpected Courage | 01093 | skill | `constant` | done | `UNEXPECTED_COURAGE_01593_MAX_COMMIT_CONSTANT_JSON` |
| R11 | **01506** | Roland's .38 Special | 01006 | asset | `action` | done | `ROLANDS_38_SPECIAL_01506_ACTION_JSON` |
| R11 | **01507** | Cover Up | 01007 | treachery | `revelation+reaction+forced` | done | `COVER_UP_01507_REVELATION_JSON` · … |
| R11 | **01509** | The Necronomicon | 01009 | asset | `revelation+constant+action` | done | `NECRONOMICON_01509_REVELATION_JSON` · … |
| R11 | **01510** | On the Lam | 01010 | event | `play` | done | `ON_THE_LAM_01510_PLAY_JSON` |
| R11 | **01511** | Hospital Debts | 01011 | treachery | `revelation+free+forced` | done | `HOSPITAL_DEBTS_01511_REVELATION_JSON` · … |
| R11 | **01512** | Heirloom of Hyperborea | 01012 | asset | `reaction` | done | `HEIRLOOM_OF_HYPERBOREA_01512_REACTION_JSON` |
| R11 | **01514** | Wendy's Amulet | 01014 | asset | `constant+forced` | done | `WENDYS_AMULET_01514_CONSTANT_JSON` · … |
| R11 | **01515** | Abandoned and Alone | 01015 | treachery | `revelation` | done | `ABANDONED_AND_ALONE_01515_REVELATION_JSON` |
| R11 | **01520** | Machete | 01020 | asset | `action` | done | `MACHETE_01520_ACTION_JSON` |
| R11 | **01529** | Shotgun | 01029 | asset | `action` | done | `SHOTGUN_01529_ACTION_JSON` |
| R11 | **01536** | Mind over Matter | 01036 | event | `play` | done | `MIND_OVER_MATTER_01536_PLAY_JSON` |
| R11 | **01538** | Barricade | 01038 | event | `play+constant+forced` | done | `BARRICADE_01538_PLAY_JSON` · … |
| R11 | **01541** | Disc of Itzamna | 01041 | asset | `reaction` | done | `DISC_OF_ITZAMNA_01541_REACTION_JSON` |
| R11 | **01542** | Encyclopedia | 01042 | asset | `action` | done | `ENCYCLOPEDIA_01542_ACTION_JSON` |
| R11 | **01548** | Leo De Luca | 01048 | asset | `constant` | done | `LEO_DE_LUCA_01548_CONSTANT_JSON` |
| R11 | **01554** | Leo De Luca↑ | 01054 | asset | `constant` | done | `LEO_DE_LUCA_01554_CONSTANT_JSON` |
| R11 | **01550** | Elusive | 01050 | event | `play` | done | `ELUSIVE_01550_PLAY_JSON` |
| R11 | **01555** | Cat Burglar | 01055 | asset | `constant+action` | done | `CAT_BURGLAR_01555_CONSTANT_JSON` · … |
| R11 | **01556** | Sure Gamble | 01056 | event | `play` | done | `SURE_GAMBLE_01556_PLAY_JSON` |
| R11 | **01560** | Shrivelling | 01060 | asset | `action` | done | `SHRIVELLING_01560_ACTION_JSON` |
| R11 | **01566** | Blinding Light | 01066 | event | `play` | done | `BLINDING_LIGHT_01566_PLAY_JSON` |
| R11 | **01569** | Blinding Light↑ | 01069 | event | `play` | done | `BLINDING_LIGHT_01569_PLAY_JSON` |
| R11 | **01568** | Mind Wipe | 01068 | event | `play` | done | `MIND_WIPE_01568_PLAY_JSON` |
| R11 | **01571** | Grotesque Statue | 01071 | asset | `reaction` | done | `GROTESQUE_STATUE_01571_REACTION_JSON` |
| R11 | **01574** | Baseball Bat | 01074 | asset | `action` | done | `BASEBALL_BAT_01574_ACTION_JSON` |
| R11 | **01585** | Will to Survive | 01085 | event | `play` | done | `WILL_TO_SURVIVE_01585_PLAY_JSON` |
| R11 | **01596** | Amnesia | 01096 | treachery | `revelation` | done | `AMNESIA_01596_REVELATION_JSON` |
| R11 | **01598** | Haunted | 01098 | treachery | `revelation+constant+action` | done | `HAUNTED_01598_REVELATION_JSON` · … |
| R11 | **01599** | Psychosis | 01099 | treachery | `revelation+forced+action` | done | `PSYCHOSIS_01599_REVELATION_JSON` · … |
| R11 | **01600** | Hypochondria | 01100 | treachery | `revelation+forced+action` | done | `HYPOCHONDRIA_01600_REVELATION_JSON` · … |
| R11 | **01603** | Stubborn Detective | 01103 | enemy | `constant` | done | `STUBBORN_DETECTIVE_01603_CONSTANT_JSON` |
| R11 | **01508** | Daisy's Tote Bag | 01008 | asset | — | grant | 2 additional Tome hand slots |
| R12 | **01117** | Lita Chantler | — | asset | `constant+reaction` | done | `LITA_CHANTLER_01117_CONSTANT_JSON` · … |
| R12 | **01132** | Easttown | — | location | `constant` | done | `EASTTOWN_01132_CONSTANT_JSON` |
| R12 | **01152** | Arkham Woods | — | location | `constant` | done | `ARKHAM_WOODS_01152_CONSTANT_JSON` |
| R12 | **01153** | Arkham Woods | — | location | `constant` | done | `ARKHAM_WOODS_01153_CONSTANT_JSON` |
| R12 | **01154** | Arkham Woods | — | location | `constant` | done | `ARKHAM_WOODS_01154_CONSTANT_JSON` |
| R12 | **01156** | Ritual Site | — | location | `forced` | done | `RITUAL_SITE_01156_FORCED_JSON` |
| R12 | **01158** | Umôrdhoth's Wrath | — | treachery | `revelation` | done | `UMORDHOTHS_WRATH_01158_REVELATION_JSON` |
| R12 | **01164** | Frozen in Fear | — | treachery | `revelation+constant+forced` | done | `FROZEN_IN_FEAR_01164_REVELATION_JSON` · … |
| R12 | **01165** | Dissonant Voices | — | treachery | `revelation+constant+forced` | done | `DISSONANT_VOICES_01165_REVELATION_JSON` · … |
| R12 | **01167** | Crypt Chill | — | treachery | `revelation` | done | `CRYPT_CHILL_01167_REVELATION_JSON` |
| R12 | **01168** | Obscuring Fog | — | treachery | `revelation+constant+forced` | done | `OBSCURING_FOG_01168_REVELATION_JSON` · … |
| R12 | **01171** | Mysterious Chanting | — | treachery | `revelation` | done | `MYSTERIOUS_CHANTING_01171_REVELATION_JSON` |
| R12 | **01173** | On Wings of Darkness | — | treachery | `revelation` | done | `ON_WINGS_OF_DARKNESS_01173_REVELATION_JSON` |
| R12 | **01174** | Locked Door | — | treachery | `revelation+constant+action` | done | `LOCKED_DOOR_01174_REVELATION_JSON` · … |
| R12 | **01176** | The Yellow Sign | — | treachery | `revelation` | done | `THE_YELLOW_SIGN_01176_REVELATION_JSON` |
| R12 | **01178** | Offer of Power | — | treachery | `revelation` | done | `OFFER_OF_POWER_01178_REVELATION_JSON` |
| R12 | **01182** | Dreams of R'lyeh | — | treachery | `revelation+constant+action` | done | `DREAMS_OF_RLYEH_01182_REVELATION_JSON` · … |
| R12 | **01121b** | The Masked Hunter | — | enemy | `constant` | done | `THE_MASKED_HUNTER_01121B_CONSTANT_JSON` |
| R12 | **01138** | Herman Collins | — | enemy | `action` | done | `HERMAN_COLLINS_01138_ACTION_JSON` |
| R12 | **01157** | Umôrdhoth | — | enemy | `forced+action` | done | `UMORDHOTH_01157_FORCED_JSON` · … |
| R12 | **01170** | Wizard of the Order | — | enemy | `forced` | done | `WIZARD_OF_THE_ORDER_01170_FORCED_JSON` |
| R12 | **01172** | Hunting Nightgaunt | — | enemy | `constant` | done | `HUNTING_NIGHTGAUNT_01172_CONSTANT_JSON` |
| R12 | **01175** | Screeching Byakhee | — | enemy | `constant` | done | `SCREECHING_BYAKHEE_01175_CONSTANT_JSON` |
| R12 | **01177** | Yithian Observer | — | enemy | `forced` | done | `YITHIAN_OBSERVER_01177_FORCED_JSON` |
| R12 | **01179** | Relentless Dark Young | — | enemy | `forced` | done | `RELENTLESS_DARK_YOUNG_01179_FORCED_JSON` |
| R12 | **01105** | What's Going On?! | — | agenda | `forced` | done | `WHATS_GOING_ON_01105_AGENDA_JSON` |
| R12 | **01106** | Rise of the Ghouls | — | agenda | `forced` | done | `RISE_OF_THE_GHOULS_01106_AGENDA_JSON` |
| R12 | **01107** | They're Getting Out! | — | agenda | `forced` | done | `THEYRE_GETTING_OUT_01107_FORCED_0_JSON` · … |
| R12 | **01143** | Arkham Woods (Agenda 1) | — | agenda | `forced` | done | `ARKHAM_WOODS_01143_AGENDA_JSON` |
| R12 | **01144** | The Ritual Begins | — | agenda | `constant+forced` | done | `THE_RITUAL_BEGINS_01144_CONSTANT_JSON` · … |
| R12 | **01145** | Vengeance Awaits | — | agenda | `forced` | done | `VENGEANCE_AWAITS_01145_AGENDA_JSON` |
| R12 | **01108** | Trapped | — | act | `forced` | done | `TRAPPED_01108_ACT_JSON` |
| R12 | **01109** | The Barrier | — | act | `forced` | done | `THE_BARRIER_01109_ACT_JSON` |
| R12 | **01110** | What Have You Done? | — | act | `forced` | done | `WHAT_HAVE_YOU_DONE_01110_ACT_JSON` |
| R12 | **01123** | Uncovering the Conspiracy | — | act | `action+forced` | done | `UNCOVERING_THE_CONSPIRACY_01123_ACTION_JSON` · … |
| R12 | **01146** | Investigating the Trail | — | act | `forced` | done | `INVESTIGATING_THE_TRAIL_01146_ACT_JSON` |
| R12 | **01147** | Into the Darkness | — | act | `forced` | done | `INTO_THE_DARKNESS_01147_ACT_JSON` |
| R12 | **01148** | Disrupting the Ritual | — | act | `action+forced` | done | `DISRUPTING_THE_RITUAL_01148_ACTION_JSON` · … |
| R12 | **01104** | The Gathering | — | scenario | — | grant | ScenarioReferenceDefinition（冒险参考卡） |
| R12 | **01120** | The Midnight Masks | — | scenario | — | grant | ScenarioReferenceDefinition（冒险参考卡） |
| R12 | **01142** | The Devourer Below | — | scenario | — | grant | ScenarioReferenceDefinition（冒险参考卡） |

R1 批注：[fp-translation-sample-rcore-r1.md](fp-translation-sample-rcore-r1.md)

---

## R1 · 原文 + 短 IR

### 01588 Emergency Cache · `play` · alias=01088

**EN**

> Gain 3 resources.

```json
{
  "card_code": "01588",
  "ability_id": "01588:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 3,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01557 Hot Streak · `play`

**EN**

> Gain 10 resources.

```json
{
  "card_code": "01557",
  "ability_id": "01557:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 10,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01693 Emergency Cache↑ · `play` · **And**

**EN**

> Gain 3 resources and draw 1 card.

```json
{
  "card_code": "01693",
  "ability_id": "01693:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 3,
              "investigator": "controller"
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.draw",
            "env": {
              "amount": 1,
              "investigator": "controller"
            }
          }
        }
      }
    }
  ]
}
```

### 01564 Drawn to the Flame · `play` · **Then**

**EN**

> Draw the top card of the encounter deck. Then, discover 2 clues at your location.

```json
{
  "card_code": "01564",
  "ability_id": "01564:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.draw",
            "env": {
              "amount": 1,
              "investigator": "controller",
              "source": "encounter_deck"
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.discover_clue",
            "env": {
              "amount": 2,
              "investigator": "controller",
              "location": {
                "each_in": {
                  "entity": "location",
                  "at": {
                    "ref": "controller"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01537 Working a Hunch · `play` · Fast

**EN**

> Fast. Play only during your turn.  
> Discover 1 clue at your location.

```json
{
  "card_code": "01537",
  "ability_id": "01537:play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 1,
          "investigator": "controller",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01522 Evidence! · `play` · Fast · defeat AFTER

**EN**

> Fast. Play after you defeat an enemy.  
> Discover 1 clue at your location.

「you defeat」= `controller_of(cause_source) == controller`。Defeat 帧暴露 **解析后的** `cause_source`（`resolve_cause_source` 沿 provenance 链到卡/调查员）；**无** `performing`——勿用检定糖 `performing_is`，也勿用 `always`。

```json
{
  "card_code": "01522",
  "ability_id": "01522:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "each_in": {
          "entity": "investigator",
          "controls": {
            "step": "cause_source"
          }
        }
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 1,
          "investigator": "controller",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01552 Sneak Attack · `play` · Ask

**EN**

> Deal 2 damage to an exhausted enemy at your location.

```json
{
  "card_code": "01552",
  "ability_id": "01552:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            },
            "exhausted": true
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 2,
          "target": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        }
      }
    }
  ]
}
```

---

## R2 · 原文 + 短 IR

### 01526 Extra Ammunition · `play`

**EN**

> Place 3 ammo tokens on a [[Firearm]] asset controlled by an investigator at your location.

```json
{
  "card_code": "01526",
  "ability_id": "01526:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_firearm",
        "from": {
          "each_in": {
            "entity": "card",
            "card_types": [
              "asset"
            ],
            "traits": [
              "Firearm"
            ],
            "controlled_by": {
              "each_in": {
                "entity": "investigator",
                "at": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "ref": "controller"
                    }
                  }
                }
              }
            }
          }
        }
      }
    },
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 3,
        "from": "$supply",
        "to": {
          "memory": {
            "key": "picked_firearm"
          }
        }
      }
    }
  ]
}
```

### 01543 Cryptic Research · `play` · Fast

**EN**

> Fast. Play only during your turn.  
> Choose an investigator at your location. That investigator draws 3 cards.

```json
{
  "card_code": "01543",
  "ability_id": "01543:play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_investigator",
        "from": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 3,
          "investigator": {
            "memory": {
              "key": "picked_investigator"
            }
          }
        }
      }
    }
  ]
}
```

### 01546 Pickpocketing · `reaction`

**EN**

> [reaction] After you evade an enemy, exhaust Pickpocketing: Draw 1 card.

```json
{
  "card_code": "01546",
  "ability_id": "01546:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "investigator"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01575 Rabbit's Foot · `reaction`

**EN**

> [reaction] After you fail a skill test, exhaust Rabbit's Foot: Draw 1 card.

Hook = `(seq.skill_test, step: determine_success, after, timing_word=after)`（失败类 *After*；可拆 ST.6 信封）。  
Cond = `success:false` ∧ `performing_is:controller`（*you* fail）。  
Cost = Pay settle `seq.effect.exhaust` @ source（与 effects 同构；禁独立 CostIr）。

```json
{
  "card_code": "01575",
  "ability_id": "01575:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01126 Southside · `action` · once/game

**EN**

> [action]: Draw 3 cards. (Limit once per game.)

```json
{
  "card_code": "01126",
  "ability_id": "01126:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 3,
          "investigator": "triggerer"
        }
      }
    }
  ]
}
```

### 01128 St. Mary's Hospital · `action` · once/game

**EN**

> [action]: Heal 3 damage. (Limit once per game.)

```json
{
  "card_code": "01128",
  "ability_id": "01128:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "damage",
          "amount": 3,
          "target": "triggerer"
        }
      }
    }
  ]
}
```

### 01130 Downtown · `action` · Gain 3 · once/game

**EN**

> [action]: Gain 3 resources. (Limit once per game.)

```json
{
  "card_code": "01130",
  "ability_id": "01130:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 3,
          "investigator": "triggerer"
        }
      }
    }
  ]
}
```

### 01131 Downtown · `action` · Heal 3 horror · once/game

**EN**

> [action]: Heal 3 horror. (Limit once per game.)

```json
{
  "card_code": "01131",
  "ability_id": "01131:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "horror",
          "amount": 3,
          "target": "triggerer"
        }
      }
    }
  ]
}
```

### 01113 Attic · `forced` · enter

**EN**

> **Forced** – After you enter the Attic: Take 1 horror.

```json
{
  "card_code": "01113",
  "ability_id": "01113:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "source"
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "step": "subject"
          }
        }
      }
    }
  ]
}
```

### 01114 Cellar · `forced` · enter

**EN**

> **Forced** – After you enter the Cellar: Take 1 damage.

```json
{
  "card_code": "01114",
  "ability_id": "01114:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "source"
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "step": "subject"
          }
        }
      }
    }
  ]
}
```

---

## R3 · 原文 + 短 IR

### 01551 Backstab · `play`

粗体 **Fight.** → `action_type: fight`；effects = **Candidates（隐式 Fight 目标）** 再确认（21 §3.2 隐式敌人；**不能漏**）→ 统一 **`flow` `seq.skill_test`**（`skill` 在 `env` · `enemy:memory:picked_enemy`）+ **`after_st_1_frame`** Fold + **`in_st_7_batch`** deal base 1 至该敌人。**禁** 先验 sibling / factory 糖 / `flow.apply` / deal.`damage_bonus` / `seq.initiation` / 旧构造 `skill_test`。attack / investigate / evade 检定同构须 stamp 隐式目标候选；确认走既有规则。

**EN**

> **Fight.** This attack uses [agility] instead of [combat]. This attack deals +2 damage.

```json
{
  "card_code": "01551",
  "ability_id": "01551:play:0",
  "ability_kind": "play",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "plan_kind": "attack_damage",
                  "op": "add",
                  "value": 2,
                  "apply_mode": "consume_choose_one_leg"
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01579 "Look what I found!" · `play`

Hook = `(seq.skill_test, step: determine_success, after, timing_word=after)` + `play_form: fast_timing`。  
**裁决**：纸面 *After* = **检定第六步**；钩钉 `(seq.skill_test, step: determine_success, after)`。勿订整段 `(seq.skill_test, after)`（≈检定结束），勿用步号。

**EN**

> Fast. Play after you fail a skill test by 2 or less while investigating.
> Discover 2 clues in your location.

```json
{
  "card_code": "01579",
  "ability_id": "01579:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "test_kind": "investigation"
      },
      {
        "performing_is": "controller"
      },
      {
        "cmp": {
          "left": {
            "step": "fail_by"
          },
          "op": "le",
          "right": {
            "lit": 2
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 2,
          "investigator": "controller",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01597 Paranoia · `revelation`

**EN**

> **Revelation** - Discard all your resources.

```json
{
  "card_code": "01597",
  "ability_id": "01597:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.lose_resources",
        "env": {
          "all": true,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01523 Dodge · `play`

Hook = `(seq.enemy.attack, simultaneous, timing_word=would)`（个人版 *would attack*；订同时拍；同 **12026** Counterattack）。  
印刷 *Play when… attacks* → 个人版 **would attack**。  
对照见 [personal-card-text · Dodge](../reference/personal-card-text.md#01023--01523--dodge躲避)。

| | 正文 |
|---|---|
| **官方印刷** | Fast. Play when an enemy **attacks** an investigator at your location. Cancel that attack. |
| **个人版 EN** | Fast. Play when an enemy **would attack** an investigator at your location. Cancel that attack. |

**问题**：印刷 *when…attacks* 未钉 PreImpact；Cancel 须在攻击尚未发起 impact 前。个人版改 *would attack*（对齐 Counterattack *before resolving*）。不给中文版（现有简中不规范）。

```json
{
  "card_code": "01523",
  "ability_id": "01523:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous",
    "timing_word": "would"
  },
  "condition": {
    "eq": [
      {
        "each_in": {
          "entity": "location",
          "at": {
            "step": "target"
          }
        }
      },
      {
        "each_in": {
          "entity": "location",
          "at": {
            "ref": "controller"
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.interrupt.cancel",
        "env": {
          "target_kind": "sequence",
          "sequence": "current"
        }
      }
    }
  ]
}
```

### 01565 Ward of Protection · `play` · **Then**

Hook = `(seq.enter_hand, simultaneous, timing_word=when)`（印刷 *Play when…*；抽出/尝试入手时牌在过渡区；`resolve` 随后按需揭示并发起显现，全体卡面 `revelation` 能力统一挂 `on seq.perform resolve`）。

印刷 *when you draw* 指牌已离开牌库。个人版钉 **抽出 / draw out**：时点是抽出时，牌在过渡区。**抽取 / draw** 仍只表示整条抽取流程开始。对照见 [personal-card-text · 01565](personal-card-text.md#01565--ward-of-protection守护结界)。

**EN**（印刷）

> Fast. Play when you draw a non-weakness treachery card.
> Cancel that card's revelation effect. Then, take 1 horror.

**个人版 EN**

> Fast. Play when you **draw out** a non-weakness treachery card.
> Cancel that card's revelation effect. Then, take 1 horror.

**个人版 ZH**

> 快速。在你**抽出**一张非弱点的诡计卡牌时打出。
> 取消该卡牌的显现效果。然后，受到1点恐惧。

```json
{
  "card_code": "01565",
  "ability_id": "01565:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.initiation",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "ability_kind"
          },
          {
            "lit": "revelation"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "investigator"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "card"
              },
              "field": "card_type"
            }
          },
          {
            "lit": "treachery"
          }
        ]
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "card"
              },
              "field": "is_weakness"
            }
          },
          {
            "lit": false
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.interrupt.cancel",
            "env": {
              "target_kind": "revelation",
              "card": {
                "step": "card"
              }
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "target": "controller"
            }
          }
        }
      }
    }
  ]
}
```

### 01578 Cunning Distraction · `play`

粗体 **Evade.** → `action_type: evade`（能力属性）；描述可不改。effects 只填 **`seq.effect.evade`** `automatic`；**禁止**默认躲避尝试 / `seq.initiation`。

**目标结构**：静默吃掉躲避尝试 → **无** Ask / **无** `engaged_with` 默认宇宙（那只绑 `evasion_attempt`）。正文 *all enemies at your location* → **`env.enemy: each_in{at:location_of(controller)}`**（21 §3.1.4 非 choose）。核参数键是 **`enemy`**（对齐 `enemy_id`；**禁** 泛 `target`）。

**EN**

> **Evade.** Automatically evade all enemies at your location.

```json
{
  "card_code": "01578",
  "ability_id": "01578:play:0",
  "ability_kind": "play",
  "action_type": "evade",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.evade",
        "env": {
          "mode": "auto",
          "enemy": {
            "each_in": {
              "entity": "card",
              "at": {
                "each_in": {
                  "entity": "location",
                  "at": {
                    "ref": "controller"
                  }
                }
              }
            }
          },
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01166 Ancient Evils · `revelation` · **Then**

**EN**

> **Revelation** - Place 1 doom on the current agenda. This effect can cause the current agenda to advance.

第二句推进：用 **`Then`** — `before` place@agenda，`then` `seq.advance`（放置成功 CREATED≥1 才阈值检测；失败不检测）。**禁** `may_advance` env 糖。

```json
{
  "card_code": "01166",
  "ability_id": "01166:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "transfer_marker": {
            "kind": "doom",
            "amount": 1,
            "from": "$supply",
            "to": "current_agenda"
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.advance",
            "env": {}
          }
        }
      }
    }
  ]
}
```

### 01162 Grasping Hands · `revelation`

**EN**

> **Revelation** - Test [agility] (3). For each point you fail by, take 1 damage.

**AbilitySpecIr**（FAQ 2.23 **可同时结算 → 合并**：`in_st_7_batch` 失败支 + `amount: { step: fail_by }`；**不是** 逐点 `repeat`×1）：

```json
{
  "card_code": "01162",
  "ability_id": "01162:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": {
                          "step": "fail_by"
                        },
                        "target": "triggerer"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01163 Rotting Remains · `revelation`

**EN**

> **Revelation** - Test [willpower] (3). For each point you fail by, take 1 horror.

**AbilitySpecIr**（FAQ 2.23 **可同时结算 → 合并**：`in_st_7_batch` 失败支 + `amount: { step: fail_by }`）：

```json
{
  "card_code": "01163",
  "ability_id": "01163:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "horror",
                        "amount": {
                          "step": "fail_by"
                        },
                        "target": "triggerer"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01155 Arkham Woods · `action`

**EN**

> [action]: Heal 1 damage or heal 1 horror. (Limit once per turn.)

```json
{
  "card_code": "01155",
  "ability_id": "01155:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "turn"
  },
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "heal_choice",
        "options": [
          "damage",
          "horror"
        ]
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "memory": {
                "key": "heal_choice"
              }
            },
            {
              "lit": "damage"
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": "triggerer"
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "target": "triggerer"
            }
          }
        }
      }
    }
  ]
}
```

---

## R4 · 原文 + 短 IR

### 01516 .45 Automatic · `action`

粗体 **Fight.** → `action_type: fight`；*+1 [combat]* 与 *+1 damage* 均展开为 `after_st_1_frame` Register FoldStat + `flow` `seq.skill_test` + deal base 1。**禁** `seq.initiation` / `skill_modifier` / `damage_bonus`。

**EN**

> Uses (4 ammo).
> [action] Spend 1 ammo: **Fight.** You get +1 [combat] for this attack. This attack deals +1 damage.

```json
{
  "card_code": "01516",
  "ability_id": "01516:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_combat",
                  "op": "add",
                  "value": 1
                }
              },
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "plan_kind": "attack_damage",
                  "op": "add",
                  "value": 1,
                  "apply_mode": "consume_choose_one_leg"
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01516",
  "ability_id": "01516:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 4,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01586 Knife · `action`×2

粗体 **Fight.** → `action_type: fight`；effects = Candidates（隐式 Fight 目标）再确认 → `flow` `seq.skill_test` + `after_st_1_frame` Register FoldStat（`skill_combat` +1/+2；第 2 条另加 `attack_damage` +1）+ ST.7 deal base 1。**禁** `seq.initiation` / `skill_modifier` / `damage_bonus`。

**EN**

> [action]: **Fight.** You get +1 [combat] for this attack.
> [action] Discard Knife: **Fight.** You get +2 [combat] for this attack. This attack deals +1 damage.

**`action:0`**

```json
{
  "card_code": "01586",
  "ability_id": "01586:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_combat",
                  "op": "add",
                  "value": 1
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`action:1`（Discard Knife）**

```json
{
  "card_code": "01586",
  "ability_id": "01586:action:1",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_combat",
                  "op": "add",
                  "value": 2
                }
              },
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "plan_kind": "attack_damage",
                  "op": "add",
                  "value": 1,
                  "apply_mode": "consume_choose_one_leg"
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01587 Flashlight · `action`

粗体 **Investigate.** → `action_type: investigate`；effects = `flow` `seq.skill_test`（`location: location_of(controller)`，无单候选隐式地点 Ask）+ **`after_st_1_frame` Register FoldStat SHROUD −2 · THIS_SKILL_TEST** + ST.7 discover。**禁** `shroud_modifier` env 糖 / `seq.initiation`。

**EN**

> Uses (3 supplies).
> [action] Spend 1 supply: **Investigate.** Your location gets -2 shroud for this investigation.

```json
{
  "card_code": "01587",
  "ability_id": "01587:action:0",
  "ability_kind": "action",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "supply",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "test_kind": "investigation",
          "investigator": "controller",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": {
                    "each_in": {
                      "entity": "location",
                      "at": {
                        "ref": "controller"
                      }
                    }
                  },
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "shroud",
                  "op": "sub",
                  "value": 2
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discover_clue",
                      "env": {
                        "amount": 1,
                        "investigator": "controller",
                        "location": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "ref": "controller"
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01587",
  "ability_id": "01587:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "supply",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01518 Beat Cop · `constant` + `free`

**EN**

> You get +1 [combat].
> [fast] Discard Beat Cop: Deal 1 damage to an enemy at your location.

**Constant**（持续能力 · `ability_kind: constant`）

> *You get +1 [combat]* = 同形 AbilitySpecIr。**生效区：肯定在场上** → Register **`lifetime: while_in_play`**。effects = 展开 FoldStat（`stat:skill_combat` · `op:add` · `value:1` · `bearer:controller`）→ **MOD-Q-SKILL**。**禁** `buff_type`（那是 Store `BuffType` 判别，不是卡面字段）。≠ Charisma Permanent slot Grant。见 schema §2.2。

```json
{
  "card_code": "01518",
  "ability_id": "01518:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "skill_combat",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`[free]`**

```json
{
  "card_code": "01518",
  "ability_id": "01518:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        }
      }
    }
  ]
}
```

### 01576 Stray Cat · `free`

**EN**

> [fast] Discard Stray Cat: Automatically evade a non-[[Elite]] enemy at your location.

```json
{
  "card_code": "01576",
  "ability_id": "01576:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "filter_where": {
            "over": {
              "each_in": {
                "entity": "enemy",
                "at": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "ref": "controller"
                    }
                  }
                }
              }
            },
            "bind": "it",
            "pred": {
              "not": {
                "includes": [
                  {
                    "proj": {
                      "of": {
                        "var": "it"
                      },
                      "field": "traits"
                    }
                  },
                  {
                    "lit": "Elite"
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
        "flow_id": "seq.effect.evade",
        "env": {
          "mode": "auto",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          },
          "investigator": "controller"
        }
      }
    }
  ]
}
```

> *non-[[Elite]]* → `traits: { "none": ["Elite"] }`（极性，与 `all`/`any` 同字段）。**禁** `elite` bool；**禁**平行 `trait_exclude` 糖。

### 01533 Dr. Milan Christopher · `constant` + `reaction`

**EN**

> You get +1 [intellect].
> [reaction] After you successfully investigate: Gain 1 resource.

**Constant**（同 01518）

```json
{
  "card_code": "01533",
  "ability_id": "01533:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "skill_intellect",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`[reaction]`** · Hook = `(seq.skill_test, step: determine_success, after, timing_word=after)`

```json
{
  "card_code": "01533",
  "ability_id": "01533:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01521 Guard Dog · `reaction`

**EN**

> [reaction] When an enemy attack deals damage to Guard Dog: Deal 1 damage to the attacking enemy.

```json
{
  "card_code": "01521",
  "ability_id": "01521:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "step": "subjects"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "causing_flow"
          },
          {
            "lit": "seq.enemy.attack"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "damage"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "causing": {
              "land": {
                "flow_id": "seq.enemy.attack"
              },
              "step": "subject"
            }
          }
        }
      }
    }
  ]
}
```

### 01513 Dark Memory · `play` + `forced` · **Then** + **And**

**EN**

> Place 1 doom on the current agenda. This effect can cause the current agenda to advance.
> **Forced** - If Dark Memory is in your hand at the end of your turn, reveal it and take 2 horror.

放置成功才推进：`Then(place → agenda.advance)`；回合末手牌强制：**`active_zone: "hand"`**（入手挂载 `WHILE_IN_HAND`、离手卸下）+ `hook: (seq.turn.end, simultaneous, timing_word=at)` + `zone_of(source)==hand` ∧ `controller==active_investigator` → `And(reveal, seq.effect.deal kind horror 2)`。

**`play:0`**

```json
{
  "card_code": "01513",
  "ability_id": "01513:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "transfer_marker": {
            "kind": "doom",
            "amount": 1,
            "from": "$supply",
            "to": "current_agenda"
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.advance",
            "env": {}
          }
        }
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01513",
  "ability_id": "01513:forced:0",
  "ability_kind": "forced",
  "active_zone": "hand",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "turn_ends",
    "slot": "simultaneous",
    "timing_word": "if"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "lit": "hand"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "ref": "controller"
          },
          {
            "ref": "active_investigator"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "set_face": {
            "card": "source",
            "face": "faceup"
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 2,
              "target": "controller"
            }
          }
        }
      }
    }
  ]
}
```

---


## R5 · 原文 + 短 IR

### 01683 First Aid · `action`

**EN**

> Uses (4 supplies). If First Aid has no supplies, discard it.
> [action] Spend 1 supply: Heal 1 damage and 1 horror from an investigator or [[Ally]] asset in your location.

```json
{
  "card_code": "01683",
  "ability_id": "01683:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "supply",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "heal_target",
        "from": {
          "set_union": [
            {
              "each_in": {
                "entity": "investigator",
                "at": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "ref": "controller"
                    }
                  }
                }
              }
            },
            {
              "each_in": {
                "entity": "card",
                "card_types": [
                  "asset"
                ],
                "at": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "ref": "controller"
                    }
                  }
                },
                "traits": [
                  "Ally"
                ]
              }
            }
          ]
        }
      }
    },
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": {
                "memory": {
                  "key": "heal_target"
                }
              }
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "target": {
                "memory": {
                  "key": "heal_target"
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01683",
  "ability_id": "01683:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "supply",
        "amount": 4,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


**`constant:discard_if_empty`**

```json
{
  "card_code": "01683",
  "ability_id": "01683:constant:discard_if_empty",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "discard_if_zero_token",
        "token": "supply"
      }
    }
  ]
}
```


### 01684 "I've had worse…" · `play`

**EN**

> Fast. Play when you are dealt damage and/or horror.
> Cancel up to 5 damage and/or horror just dealt to you. Then, gain that many resources.

*Cancel up to 5* → hook **`seq.effect.deal` WOULD**（Assign 后、Apply 前；Assign PI 不挂时点）→ 写 **`select assign up_to 5 cancel_shares`**（本包已分配**点数**：`entity: amount_leg` · `in: step.legs` · `controlled_by: controller`；FAQ 2.12 含你控制的支援，**≠** `subjects` 接收者；上限 `0..5` 直接落在 `select.quantity`）→ 命名流程 **`seq.interrupt.cancel`**（`target_kind: "damage_horror"`）。翻译只写这一条；handler 按份额减少已分配点数。env：`target_kind` / `amount_plan` / `bind_cancelled`。腿由流程读当前帧已分配腿。Then 获 `cancelled_amount` 资源。0 点不结算。

```json
{
  "card_code": "01684",
  "ability_id": "01684:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "target"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "cancel_shares",
        "mode": "assign",
        "quantity": {
          "min": {
            "lit": 0
          },
          "max": {
            "lit": 5
          }
        },
        "optional": true,
        "from": {
          "each_in": {
            "entity": "amount_leg",
            "in": {
              "step": "legs"
            },
            "controlled_by": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.interrupt.cancel",
            "env": {
              "target_kind": "damage_horror",
              "amount_plan": {
                "memory": {
                  "key": "cancel_shares"
                }
              },
              "bind_cancelled": "cancelled_amount"
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount_plan": {
                "memory": {
                  "key": "cancelled_amount"
                }
              },
              "investigator": "controller"
            }
          }
        }
      }
    }
  ]
}
```

### 01685 Seeking Answers · `play`

**EN**

> <b>Investigate.</b> If you succeed, instead of discovering a clue at your location, discover 2 total clues from among your location and connecting locations.

成功后在本地点与连接地点之间分配**共计 2** 线索（可一地 2、或两地各 1）：写 **`select assign 2 clue_shares`**（本地点 ∪ 连接地点，总额 `exact: 2` 直接落在 `select.quantity`），份额写入 `clue_shares`，Instead 按份额发现。

```json
{
  "card_code": "01685",
  "ability_id": "01685:play:0",
  "ability_kind": "play",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "investigator": "controller",
          "test_kind": "investigation",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "seq": [
                      {
                        "select": {
                          "bind_key": "clue_shares",
                          "mode": "assign",
                          "quantity": {
                            "exact": {
                              "lit": 2
                            }
                          },
                          "from": {
                            "set_union": [
                              {
                                "each_in": {
                                  "entity": "location",
                                  "at": {
                                    "ref": "controller"
                                  }
                                }
                              },
                              {
                                "each_in": {
                                  "entity": "location",
                                  "shortest_distance_eq": {
                                    "to": {
                                      "each_in": {
                                        "entity": "location",
                                        "at": {
                                          "ref": "controller"
                                        }
                                      }
                                    },
                                    "equals": {
                                      "lit": 1
                                    }
                                  }
                                }
                              }
                            ]
                          }
                        }
                      },
                      {
                        "flow": {
                          "flow_id": "seq.replace.instead",
                          "env": {
                            "target_kind": "default_discover_clue"
                          },
                          "body": [
                            {
                              "flow": {
                                "flow_id": "seq.effect.discover_clue",
                                "env": {
                                  "amount_plan": {
                                    "memory": {
                                      "key": "clue_shares"
                                    }
                                  },
                                  "investigator": "controller"
                                }
                              }
                            }
                          ]
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01687 Lockpicks · `action`

**EN**

> Uses (3 supplies). If Lockpicks has no supplies, discard it.
> [action] Exhaust Lockpicks: <b>Investigate.</b> Add your [agility] value to your skill value for this investigation. If you do not succeed by at least 2, remove 1 supply from Lockpicks.

```json
{
  "card_code": "01687",
  "ability_id": "01687:action:0",
  "ability_kind": "action",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "investigator": "controller",
          "test_kind": "investigation",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_value",
                  "op": "add",
                  "value": {
                    "char": {
                      "of": {
                        "ref": "controller"
                      },
                      "name": "agility"
                    }
                  }
                }
              }
            ]
          },
          {
            "at": "after_st_6_after_window",
            "body": [
              {
                "if": {
                  "pred": {
                    "not": {
                      "cmp": {
                        "left": {
                          "step": "succeed_by"
                        },
                        "op": "ge",
                        "right": {
                          "lit": 2
                        }
                      }
                    }
                  },
                  "then": {
                    "transfer_marker": {
                      "kind": "supply",
                      "amount": 1,
                      "from": "source",
                      "to": "$supply"
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discover_clue",
                      "env": {
                        "amount": 1,
                        "investigator": "controller",
                        "location": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "ref": "controller"
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01687",
  "ability_id": "01687:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "supply",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


**`constant:discard_if_empty`**

```json
{
  "card_code": "01687",
  "ability_id": "01687:constant:discard_if_empty",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "discard_if_zero_token",
        "token": "supply"
      }
    }
  ]
}
```


### 01688 .41 Derringer · `action`

粗体 **Fight.** → `action_type: fight`；*+1 damage if succeed by 1+* → Fold/门闩（**禁** env `damage_bonus`）；额外行动 Ask 挂 `in_st_7_batch` 成功支。**禁** `seq.initiation`。

**EN**

> Uses (3 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +2 [combat] for this attack. If you succeed by 1 or more, this attack deals +1 damage. Once per turn, if you succeed by 3 or more, you may take an additional action this turn.

```json
{
  "card_code": "01688",
  "ability_id": "01688:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "investigator": "controller",
          "test_kind": "attack",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_combat",
                  "op": "add",
                  "value": 2
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "seq": [
                      {
                        "if": {
                          "pred": {
                            "cmp": {
                              "left": {
                                "step": "succeed_by"
                              },
                              "op": "ge",
                              "right": {
                                "lit": 1
                              }
                            }
                          },
                          "then": {
                            "register": {
                              "bearer": "controller",
                              "lifetime": "duration",
                              "duration": "this_skill_test",
                              "plan_kind": "attack_damage",
                              "op": "add",
                              "value": 1,
                              "apply_mode": "consume_choose_one_leg"
                            }
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      },
                      {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "target": {
                              "memory": {
                                "key": "picked_enemy"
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
                                "step": "succeed_by"
                              },
                              "op": "ge",
                              "right": {
                                "lit": 3
                              }
                            }
                          },
                          "then": {
                            "seq": [
                              {
                                "select": {
                                  "bind_key": "extra_action_choice",
                                  "options": [
                                    "take",
                                    "skip"
                                  ]
                                }
                              },
                              {
                                "if": {
                                  "pred": {
                                    "eq": [
                                      {
                                        "memory": {
                                          "key": "extra_action_choice"
                                        }
                                      },
                                      {
                                        "lit": "take"
                                      }
                                    ]
                                  },
                                  "then": {
                                    "transfer_marker": {
                                      "kind": "action",
                                      "amount": 1,
                                      "from": "$supply",
                                      "to": "controller"
                                    }
                                  },
                                  "else": {
                                    "pass": null
                                  }
                                }
                              }
                            ]
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01688",
  "ability_id": "01688:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01689 Rite of Seeking · `action`

**EN**

> Uses (3 charges).
> [action] Spend 1 charge: <b>Investigate.</b> Investigate using [willpower] instead of [intellect]. You get +2 [willpower] for this test. If you succeed you discover 1 additional clue at this location. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this test, after this test resolves lose all remaining actions and immediately end your turn.

```json
{
  "card_code": "01689",
  "ability_id": "01689:action:0",
  "ability_kind": "action",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "investigator": "controller",
          "test_kind": "investigation",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_willpower",
                  "op": "add",
                  "value": 2
                }
              },
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "plan_kind": "discover_clue_amount",
                  "op": "add",
                  "value": 1
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discover_clue",
                      "env": {
                        "amount": 1,
                        "investigator": "controller",
                        "location": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "ref": "controller"
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01689",
  "ability_id": "01689:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01691 Aquinnah · `reaction`

**EN**

> [reaction] When an enemy attacks you, exhaust Aquinnah and deal 1 horror to her: Deal that enemy's damage to any enemy at your location, instead. (You still take horror dealt by the attack.)

```json
{
  "card_code": "01691",
  "ability_id": "01691:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "target"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "divert_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "attack_damage",
          "sequence": "current"
        },
        "body": [
          {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "damage",
                "amount": {
                  "step": "attack_damage"
                },
                "target": {
                  "memory": {
                    "key": "divert_enemy"
                  }
                }
              }
            }
          }
        ]
      }
    }
  ]
}
```

### 01692 Eucatastrophe · `play`

**EN**

> Fast. Play when you reveal a chaos token that would reduce your skill value to 0 during a skill test (including the [auto_fail] token).
> Cancel that token and treat it as an [elder_sign] token, instead.

```json
{
  "card_code": "01692",
  "ability_id": "01692:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.chaos.reveal",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "any": [
          {
            "eq": [
              {
                "step": "token_kind"
              },
              {
                "lit": "auto_fail"
              }
            ]
          },
          {
            "cmp": {
              "left": {
                "step": "modified_skill_value"
              },
              "op": "le",
              "right": {
                "lit": 0
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.interrupt.cancel",
        "env": {
          "target_kind": "chaos_token",
          "token": {
            "step": "subject"
          },
          "treat_as": "elder_sign"
        }
      }
    }
  ]
}
```

### 01694 Charisma · grant

**EN**

> Permanent.
> You have 1 additional ally slot.

> Permanent 额外 ally slot = Grant mount（characteristic / slot）；**无** AbilitySpecIr。≠ Constant *You get +N [skill]*（01518 = `ability_kind: constant`）。

### 01695 Relic Hunter · grant

**EN**

> Permanent.
> You have 1 additional accessory slot.

> Permanent 额外 accessory slot = Grant mount；**无** AbilitySpecIr。


## R6 · 原文 + 短 IR

### 01115 Parlor · `action` · torch

**EN**

> [action]: <b>Resign.</b> "This is too much for me!" You run out the front door, fleeing in panic.
> While Lita Chantler is not controlled by a player, she gains: "[action]: <b>Parley.</b> Test [intellect] (4). If you succeed, take control of Lita Chantler."
> The entrance to the Parlor is blocked by a darkly glowing unfathomable barrier. You cannot move into the Parlor.

```json
{
  "card_code": "01115",
  "ability_id": "01115:constant:0",
  "ability_kind": "constant",
  "condition": {
    "not": {
      "eq": [
        {
          "proj": {
            "of": {
              "ref": "source"
            },
            "field": "revealed"
          }
        },
        {
          "lit": true
        }
      ]
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "restriction": "forbid_move_into"
      }
    }
  ]
}
```

```json
{
  "card_code": "01115",
  "ability_id": "01115:action:0",
  "ability_kind": "action",
  "action_type": "resign",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.investigator.eliminate",
        "env": {
          "investigator": "triggerer",
          "reason": "resign"
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01115",
  "ability_id": "01115:action:1",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "revealed"
            }
          },
          {
            "lit": true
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
                  "controls": {
                    "each_in": {
                      "entity": "card",
                      "card_code": "01117"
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
      },
      {
        "eq": [
          {
            "each_in": {
              "entity": "location",
              "at": {
                "each_in": {
                  "entity": "card",
                  "card_code": "01117"
                }
              }
            }
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "triggerer"
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "difficulty": 4,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "register": {
                      "bearer": {
                        "each_in": {
                          "entity": "card",
                          "card_code": "01117"
                        }
                      },
                      "lifetime": "while_in_play",
                      "stat": "controller",
                      "op": "set",
                      "value": "triggerer"
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01121a Predator or Prey? · `action` · arkham

**EN**

> [action]: <b>Resign.</b> You don't want to risk taking too long, so you head to safety with the information you've gathered.

```json
{
  "card_code": "01121a",
  "ability_id": "01121a:action:0",
  "ability_kind": "action",
  "action_type": "resign",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.investigator.eliminate",
        "env": {
          "investigator": "triggerer",
          "reason": "resign"
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01121a",
  "ability_id": "01121a:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "set_face": {
            "card": "source",
            "face": "b"
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.encounter.spawn",
            "env": {
              "enemy": "source",
              "investigator": "lead_investigator"
            }
          }
        }
      }
    }
  ]
}
```

### 01122 Time Is Running Short · `action` · arkham

**EN**

> [action]: <b>Resign.</b> You don't want to risk taking too long, so you head to safety with the information you've gathered.
> <b>(→R2)</b>

```json
{
  "card_code": "01122",
  "ability_id": "01122:action:0",
  "ability_kind": "action",
  "action_type": "resign",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.investigator.eliminate",
        "env": {
          "investigator": "triggerer",
          "reason": "resign"
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01122",
  "ability_id": "01122:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": "R2"
        }
      }
    }
  ]
}
```

### 01124 Your House · `forced` + `action` · arkham

**EN**

> <b>Forced</b> - When the Ghoul Priest spawns: Spawn it here instead of at its normal location.
> [action]: Draw 1 card and gain 1 resource. (Limit once per turn.)

```json
{
  "card_code": "01124",
  "ability_id": "01124:forced:1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "proj": {
          "of": {
            "step": "subject"
          },
          "field": "card_code"
        }
      },
      {
        "lit": "01116"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "each_in": {
            "entity": "location",
            "at": {
              "ref": "source"
            }
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_override",
        "lifetime": "while_in_play",
        "bearer": {
          "step": "subject"
        },
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01124",
  "ability_id": "01124:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "turn"
  },
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.draw",
            "env": {
              "amount": 1,
              "investigator": "triggerer"
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 1,
              "investigator": "triggerer"
            }
          }
        }
      }
    }
  ]
}
```

### 01133 Graveyard · `forced` · arkham

**EN**

> <b>Forced</b> - After you enter the Graveyard: Test [willpower] (3). If you fail, you must either take 2 horror or move to Rivertown.

```json
{
  "card_code": "01133",
  "ability_id": "01133:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "source"
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3,
          "investigator": {
            "step": "subject"
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "seq": [
                      {
                        "select": {
                          "bind_key": "fail_choice",
                          "options": [
                            "horror",
                            "rivertown"
                          ]
                        }
                      },
                      {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "fail_choice"
                                }
                              },
                              {
                                "lit": "horror"
                              }
                            ]
                          },
                          "then": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "horror",
                                "amount": 2,
                                "target": "performing"
                              }
                            }
                          },
                          "else": {
                            "flow": {
                              "flow_id": "seq.effect.move",
                              "env": {
                                "move_kind": "move_to",
                                "subject": "performing",
                                "destination": "01125"
                              }
                            }
                          }
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01134 Northside · `action` · arkham

**EN**

> [action] Spend 5 resources: Gain 2 clues from the token pool. (Group limit once per game.)

```json
{
  "card_code": "01134",
  "ability_id": "01134:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "group_once_per": "game"
  },
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.lose_resources",
        "env": {
          "amount": 5,
          "investigator": "triggerer"
        }
      }
    }
  ],
  "effects": [
    {
      "transfer_marker": {
        "kind": "clue",
        "amount": 2,
        "from": "$supply",
        "to": "triggerer"
      }
    }
  ]
}
```

### 01135 Hunting Shadow · `revelation` · arkham

> **关键词挂载**：Peril

**EN**

> Peril.
> <b>Revelation</b> - You must either (choose one): Spend 1 clue or take 2 damage.

```json
{
  "card_code": "01135",
  "ability_id": "01135:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "char": {
                "of": {
                  "ref": "triggerer"
                },
                "name": "clues"
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "select": {
                "bind_key": "shadow_choice",
                "options": [
                  "spend_clue",
                  "take_damage"
                ]
              }
            },
            {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "memory": {
                        "key": "shadow_choice"
                      }
                    },
                    {
                      "lit": "spend_clue"
                    }
                  ]
                },
                "then": {
                  "transfer_marker": {
                    "kind": "clue",
                    "amount": 1,
                    "from": "triggerer",
                    "to": "$supply"
                  }
                },
                "else": {
                  "flow": {
                    "flow_id": "seq.effect.deal",
                    "env": {
                      "kind": "damage",
                      "amount": 2,
                      "target": "triggerer"
                    }
                  }
                }
              }
            }
          ]
        },
        "else": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 2,
              "target": "triggerer"
            }
          }
        }
      }
    }
  ]
}
```

### 01136 False Lead · `revelation` · arkham

**EN**

> <b>Revelation</b> - If you have no clues, False Lead gains surge. If you have 1 or more clues, test [intellect] (4). For each point you fail by, place 1 of your clues on your location.

```json
{
  "card_code": "01136",
  "ability_id": "01136:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "eq": [
            {
              "char": {
                "of": {
                  "ref": "triggerer"
                },
                "name": "clues"
              }
            },
            {
              "lit": 0
            }
          ]
        },
        "then": {
          "register": {
            "bearer": "source",
            "lifetime": "duration",
            "duration": "this_revelation",
            "keyword": "surge"
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "intellect",
              "difficulty": 4
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "transfer_marker": {
                          "kind": "clue",
                          "amount": {
                            "step": "fail_by"
                          },
                          "from": "triggerer",
                          "to": {
                            "each_in": {
                              "entity": "location",
                              "at": {
                                "ref": "triggerer"
                              }
                            }
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}
```

### 01149 Main Path · `action` · tentacles

**EN**

> The Main Path is connected to each other [[Woods]] location.
> [action]: <b>Resign.</b> "There's nothing we can do to stop them!" You flee from the woods, leaving Arkham to its grisly fate.

```json
{
  "card_code": "01149",
  "ability_id": "01149:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "connect_locations",
        "target": {
          "set_diff": {
            "from": {
              "each_in": {
                "entity": "location",
                "zones": [
                  "play"
                ],
                "traits": [
                  "Woods"
                ]
              }
            },
            "exclude": {
              "ref": "source"
            }
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01149",
  "ability_id": "01149:action:0",
  "ability_kind": "action",
  "action_type": "resign",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.investigator.eliminate",
        "env": {
          "investigator": "triggerer",
          "reason": "resign"
        }
      }
    }
  ]
}
```

### 01150 Arkham Woods · `forced` · tentacles

**EN**

> <b>Forced</b> - After you enter this location: Test [willpower] (4). If you fail, take 1 damage and 1 horror.

```json
{
  "card_code": "01150",
  "ability_id": "01150:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "source"
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 4,
          "investigator": {
            "step": "subject"
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "and": {
                      "left": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "target": "performing"
                          }
                        }
                      },
                      "right": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "horror",
                            "amount": 1,
                            "target": "performing"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01116 · grant

> **关键词挂载**：Hunter · Retaliate · Prey: Highest [combat]

Ghoul Priest = Hunter/Retaliate/Prey mounts。**无** AbilitySpecIr。

### 01118 Flesh-Eater · `instruction`

> <b>Spawn</b> - Attic.

生成指示 `spawn:0`：生成 when 挂改道，合法地点阁楼 `01113`。

```json
{
  "card_code": "01118",
  "ability_id": "01118:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "each_in": {
            "entity": "location",
            "card_code": "01113",
            "revealed": true
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

### 01119 Icy Ghoul · `instruction`

> <b>Spawn</b> - Cellar.

生成指示 `spawn:0`：生成 when 挂改道，合法地点地窖 `01114`。


## R7 · 关键词-only 挂载登记（2 张）

```json
{
  "card_code": "01119",
  "ability_id": "01119:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "each_in": {
            "entity": "location",
            "card_code": "01114",
            "revealed": true
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

### 01159 / 01161 · grant

> **关键词挂载**：Hunter

Ravenous Ghoul（`01159`）= Hunter 挂载；Swarm of Rats（`01161`）= Prey 挂载。**无** AbilitySpecIr。

## R8 · 原文 + 短 IR（玩家事件 + 遭遇敌人/地点 · 12 张）

### 01524 Dynamite Blast · `play` · **And**

**EN**

> Choose either your location or a connecting location. Deal 3 damage to each enemy and to each investigator at the chosen location.

```json
{
  "card_code": "01524",
  "ability_id": "01524:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_location",
        "from": {
          "set_union": [
            {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            },
            {
              "each_in": {
                "entity": "location",
                "shortest_distance_eq": {
                  "to": {
                    "each_in": {
                      "entity": "location",
                      "at": {
                        "ref": "controller"
                      }
                    }
                  },
                  "equals": {
                    "lit": 1
                  }
                }
              }
            }
          ]
        }
      }
    },
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 3,
              "target": {
                "each_in": {
                  "entity": "enemy",
                  "at": {
                    "memory": {
                      "key": "picked_location"
                    }
                  }
                }
              }
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 3,
              "target": {
                "each_in": {
                  "entity": "investigator",
                  "at": {
                    "memory": {
                      "key": "picked_location"
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01580 Lucky! · `play` · Fast · ST.6 WOULD

**EN**

> Fast. Play when you would fail a skill test.
> Get +2 to your skill value for that test.

```json
{
  "card_code": "01580",
  "ability_id": "01580:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "simultaneous",
    "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": 2
      }
    }
  ]
}
```

### 01584 Lucky!↑ · `play` · Fast · ST.6 WOULD

**EN**

> Fast. Play when you would fail a skill test.
> Get +2 to your skill value for that test. Draw 1 card.

```json
{
  "card_code": "01584",
  "ability_id": "01584:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "simultaneous",
    "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": 2
      }
    },
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01583 Close Call · `play` · Fast · evade AFTER

**EN**

> Fast. Play after a non-weakness, non-[[Elite]] enemy at your location is evaded.
> Shuffle that enemy into the encounter deck.

```json
{
  "card_code": "01583",
  "ability_id": "01583:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "each_in": {
              "entity": "location",
              "at": {
                "step": "subject"
              }
            }
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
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
              "field": "is_weakness"
            }
          },
          {
            "lit": false
          }
        ]
      },
      {
        "not": {
          "includes": [
            {
              "proj": {
                "of": {
                  "step": "subject"
                },
                "field": "traits"
              }
            },
            {
              "lit": "Elite"
            }
          ]
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": "encounter_deck",
          "from": {
            "step": "subject"
          }
        }
      }
    }
  ]
}
```

### 01137 "Wolf-Man" Drew · `instruction` + `forced` · arkham

> **指令**：Spawn – Downtown。`spawn:0` 挂改道，合法地点 `01130` ∪ `01131`

**EN**

> <b>Spawn</b> - Downtown.
> <b>Forced</b> - When "Wolf-Man" Drew attacks: Heal 1 damage from him.

```json
{
  "card_code": "01137",
  "ability_id": "01137:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "filter_where": {
            "over": {
              "set_union": [
                {
                  "each_in": {
                    "entity": "location",
                    "card_code": "01130"
                  }
                },
                {
                  "each_in": {
                    "entity": "location",
                    "card_code": "01131"
                  }
                }
              ]
            },
            "bind": "it",
            "pred": {
              "eq": [
                {
                  "proj": {
                    "of": {
                      "var": "it"
                    },
                    "field": "revealed"
                  }
                },
                {
                  "lit": true
                }
              ]
            }
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01137",
  "ability_id": "01137:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": "source"
        }
      }
    }
  ]
}
```

### 01139 Peter Warren · `instruction` + `action` · Parley · arkham

> **指令**：Spawn – Miskatonic University。`spawn:0` 挂改道，合法地点 `01129`

**EN**

> <b>Spawn</b> - Miskatonic University.
> [action] Spend 2 clues: <b>Parley.</b> Add Peter Warren to the victory display.

```json
{
  "card_code": "01139",
  "ability_id": "01139:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "each_in": {
            "entity": "location",
            "card_code": "01129",
            "revealed": true
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01139",
  "ability_id": "01139:action:0",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "clue",
        "amount": 2,
        "from": "triggerer",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": "victory_display"
      }
    }
  ]
}
```

### 01140 Victoria Devereux · `instruction` + `action` · Parley · arkham

> **指令**：Spawn – Northside。`spawn:0` 挂改道，合法地点 `01134`

**EN**

> <b>Spawn</b> - Northside.
> [action] Spend 5 resources: <b>Parley.</b> Add Victoria Devereux to the victory display.

```json
{
  "card_code": "01140",
  "ability_id": "01140:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "each_in": {
            "entity": "location",
            "card_code": "01134",
            "revealed": true
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01140",
  "ability_id": "01140:action:0",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 5,
        "from": "triggerer",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": "victory_display"
      }
    }
  ]
}
```

### 01141 Ruth Turner · `instruction` + `forced` · arkham

> **指令**：Spawn – St. Mary's Hospital。`spawn:0` 挂改道，合法地点 `01128`

**EN**

> <b>Spawn</b> - St. Mary's Hospital.
> <b>Forced</b> - After Ruth Turner is evaded: Add her to the victory display.

```json
{
  "card_code": "01141",
  "ability_id": "01141:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "each_in": {
            "entity": "location",
            "card_code": "01128",
            "revealed": true
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01141",
  "ability_id": "01141:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": "victory_display"
      }
    }
  ]
}
```

### 01169 Acolyte · `instruction` + `forced` · pentagram

> **指令**：Spawn – Any empty location。`spawn:0` 挂改道，合法地点为任一空地点

**EN**

> <b>Spawn</b> - Any empty location.
> <b>Forced</b> - After Acolyte enters play: Place 1 doom on it.

```json
{
  "card_code": "01169",
  "ability_id": "01169:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "filter_where": {
            "over": {
              "each_in": {
                "entity": "location"
              }
            },
            "bind": "it",
            "pred": {
              "all": [
                {
                  "eq": [
                    {
                      "proj": {
                        "of": {
                          "var": "it"
                        },
                        "field": "revealed"
                      }
                    },
                    {
                      "lit": true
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
                              "var": "it"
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
            }
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01169",
  "ability_id": "01169:forced:0",
  "ability_kind": "forced",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "doom",
        "amount": 1,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```

### 01180 Goat Spawn · `forced` · agents_of_shub

> **关键词挂载**：Hunter · Retaliate

**EN**

> Hunter. Retaliate.
> <b>Forced</b> - When Goat Spawn is defeated: Each investigator at this location takes 1 horror.

```json
{
  "card_code": "01180",
  "ability_id": "01180:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "each_in": {
              "entity": "investigator",
              "at": {
                "each_in": {
                  "entity": "location",
                  "at": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01181 Young Deep One · `forced` · agents_of_cthulhu

> **关键词挂载**：Hunter · Prey: Lowest [combat]

**EN**

> <b>Prey</b> - Lowest [combat].
> Hunter.
> <b>Forced</b> - After Young Deep One engages you: Take 1 horror.

```json
{
  "card_code": "01181",
  "ability_id": "01181:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.engage",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "step": "target"
          }
        }
      }
    }
  ]
}
```

### 01151 Arkham Woods · `forced` · tentacles

**EN**

> <b>Forced</b> - When you move out of this location: Test [intellect] (3). If you fail, cancel the effects of the move.

```json
{
  "card_code": "01151",
  "ability_id": "01151:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "origin"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "source"
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "difficulty": 3,
          "investigator": {
            "step": "subject"
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.interrupt.cancel",
                      "env": {
                        "target_kind": "sequence",
                        "sequence": "current"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```


## R9 · 原文 + 短 IR（玩家基础支援与弱点敌人 · 20 张）

### 01559 Holy Rosary · `constant`

**EN**

> You get +1 [willpower].

```json
{
  "card_code": "01559",
  "ability_id": "01559:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "skill_willpower",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01517 Physical Training · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test.
> [fast] Spend 1 resource: You get +1 [combat] for this skill test.

**`free:0`**

```json
{
  "card_code": "01517",
  "ability_id": "01517:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_willpower",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`free:1`**

```json
{
  "card_code": "01517",
  "ability_id": "01517:free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_combat",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01534 Hyperawareness · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [intellect] for this skill test.
> [fast] Spend 1 resource: You get +1 [agility] for this skill test.

**`free:0`**

```json
{
  "card_code": "01534",
  "ability_id": "01534:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_intellect",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`free:1`**

```json
{
  "card_code": "01534",
  "ability_id": "01534:free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_agility",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01549 Hard Knocks · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [combat] for this skill test.
> [fast] Spend 1 resource: You get +1 [agility] for this skill test.

**`free:0`**

```json
{
  "card_code": "01549",
  "ability_id": "01549:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_combat",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`free:1`**

```json
{
  "card_code": "01549",
  "ability_id": "01549:free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_agility",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01562 Arcane Studies · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test.
> [fast] Spend 1 resource: You get +1 [intellect] for this skill test.

**`free:0`**

```json
{
  "card_code": "01562",
  "ability_id": "01562:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_willpower",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`free:1`**

```json
{
  "card_code": "01562",
  "ability_id": "01562:free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_intellect",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01577 Dig Deep · `free`×2

**EN**

> [fast] Spend 1 resource: You get +1 [willpower] for this skill test.
> [fast] Spend 1 resource: You get +1 [agility] for this skill test.

**`free:0`**

```json
{
  "card_code": "01577",
  "ability_id": "01577:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_willpower",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`free:1`**

```json
{
  "card_code": "01577",
  "ability_id": "01577:free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_agility",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01528 Beat Cop↑ · `constant` + `free`

**EN**

> You get +1 [combat].
> [fast] Exhaust Beat Cop and deal 1 damage to it: Deal 1 damage to an enemy at your location.

**`constant:0`**

```json
{
  "card_code": "01528",
  "ability_id": "01528:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "skill_combat",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`free:0`**

```json
{
  "card_code": "01528",
  "ability_id": "01528:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        }
      }
    }
  ]
}
```

### 01519 First Aid · `action`

**EN**

> Uses (3 supplies). If First Aid has no supplies, discard it.
> [action] Spend 1 supply: Heal 1 damage or horror from an investigator at your location.

```json
{
  "card_code": "01519",
  "ability_id": "01519:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "supply",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_investigator",
        "from": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "select": {
        "bind_key": "heal_choice",
        "options": [
          "damage",
          "horror"
        ]
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "memory": {
                "key": "heal_choice"
              }
            },
            {
              "lit": "damage"
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": {
                "memory": {
                  "key": "picked_investigator"
                }
              }
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "target": {
                "memory": {
                  "key": "picked_investigator"
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01519",
  "ability_id": "01519:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "supply",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


**`constant:discard_if_empty`**

```json
{
  "card_code": "01519",
  "ability_id": "01519:constant:discard_if_empty",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "discard_if_zero_token",
        "token": "supply"
      }
    }
  ]
}
```


### 01530 Magnifying Glass · `constant`

**EN**

> Fast.
> You get +1 [intellect] while investigating.

```json
{
  "card_code": "01530",
  "ability_id": "01530:constant:0",
  "ability_kind": "constant",
  "condition": {
    "test_kind": "investigation"
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "skill_intellect",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`play:0`**

```json
{
  "card_code": "01530",
  "ability_id": "01530:play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "empty": null
    }
  ]
}
```


### 01540 Magnifying Glass↑ · `constant` + `free`

**EN**

> Fast.
> You get +1 [intellect] while investigating.
> [fast] If there are no clues on your location: Return Magnifying Glass to your hand.

**`constant:0`**

```json
{
  "card_code": "01540",
  "ability_id": "01540:play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "pass": null
    }
  ]
}
```

**`free:0`**

```json
{
  "card_code": "01540",
  "ability_id": "01540:constant:0",
  "ability_kind": "constant",
  "condition": {
    "test_kind": "investigation"
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "skill_intellect",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`play:0`**

```json
{
  "card_code": "01540",
  "ability_id": "01540:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "char": {
          "of": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          },
          "name": "clues"
        }
      },
      {
        "lit": 0
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.enter_hand",
        "env": {
          "card": "source",
          "investigator": "controller"
        }
      }
    }
  ]
}
```


### 01544 Switchblade · `action` · Fight

**EN**

> Fast.
> [action]: <b>Fight.</b> If you succeed by 2 or more, this attack deals +1 damage.

```json
{
  "card_code": "01544",
  "ability_id": "01544:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "seq": [
                      {
                        "if": {
                          "pred": {
                            "cmp": {
                              "left": {
                                "step": "succeed_by"
                              },
                              "op": "ge",
                              "right": {
                                "lit": 2
                              }
                            }
                          },
                          "then": {
                            "register": {
                              "bearer": "controller",
                              "lifetime": "duration",
                              "duration": "this_skill_test",
                              "plan_kind": "attack_damage",
                              "op": "add",
                              "value": 1,
                              "apply_mode": "consume_choose_one_leg"
                            }
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      },
                      {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "target": {
                              "memory": {
                                "key": "picked_enemy"
                              }
                            }
                          }
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`play:0`**

```json
{
  "card_code": "01544",
  "ability_id": "01544:play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "empty": null
    }
  ]
}
```


### 01547 .41 Derringer · `action` · Fight

**EN**

> Uses (3 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +2 [combat] for this attack. If you succeed by 2 or more, this attack deals +1 damage.

```json
{
  "card_code": "01547",
  "ability_id": "01547:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_combat",
                  "op": "add",
                  "value": 2
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "seq": [
                      {
                        "if": {
                          "pred": {
                            "cmp": {
                              "left": {
                                "step": "succeed_by"
                              },
                              "op": "ge",
                              "right": {
                                "lit": 2
                              }
                            }
                          },
                          "then": {
                            "register": {
                              "bearer": "controller",
                              "lifetime": "duration",
                              "duration": "this_skill_test",
                              "plan_kind": "attack_damage",
                              "op": "add",
                              "value": 1,
                              "apply_mode": "consume_choose_one_leg"
                            }
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      },
                      {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "target": {
                              "memory": {
                                "key": "picked_enemy"
                              }
                            }
                          }
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01547",
  "ability_id": "01547:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01545 Burglary · `action` · Investigate

**EN**

> [action] Exhaust Burglary: <b>Investigate.</b> If you succeed, instead of discovering clues, gain 3 resources.

```json
{
  "card_code": "01545",
  "ability_id": "01545:action:0",
  "ability_kind": "action",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "test_kind": "investigation",
          "investigator": "controller",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.replace.instead",
                      "env": {
                        "target_kind": "default_discover_clue"
                      },
                      "body": [
                        {
                          "flow": {
                            "flow_id": "seq.effect.gain_resource",
                            "env": {
                              "amount": 3,
                              "investigator": "controller"
                            }
                          }
                        }
                      ]
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01582 Aquinnah · `reaction` · attack WOULD

**EN**

> [reaction] When an enemy attacks you, exhaust Aquinnah and deal 1 horror to her: Deal that enemy's damage to another enemy at your location, instead. (You still take horror dealt by the attack.)

```json
{
  "card_code": "01582",
  "ability_id": "01582:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "target"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "divert_enemy",
        "from": {
          "set_diff": {
            "from": {
              "each_in": {
                "entity": "enemy",
                "at": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "ref": "controller"
                    }
                  }
                }
              }
            },
            "exclude": {
              "step": "subject"
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "attack_damage",
          "sequence": "current"
        },
        "body": [
          {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "damage",
                "amount": {
                  "step": "attack_damage"
                },
                "target": {
                  "memory": {
                    "key": "divert_enemy"
                  }
                }
              }
            }
          }
        ]
      }
    }
  ]
}
```

### 01527 Police Badge · `constant` + `free`

**EN**

> You get +1 [willpower].
> [fast] While an investigator at your location is taking his or her turn, discard Police Badge: That investigator may take 2 additional actions this turn.

**`constant:0`**

```json
{
  "card_code": "01527",
  "ability_id": "01527:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "skill_willpower",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`free:0`**

```json
{
  "card_code": "01527",
  "ability_id": "01527:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "each_in": {
          "entity": "location",
          "at": {
            "ref": "active_investigator"
          }
        }
      },
      {
        "each_in": {
          "entity": "location",
          "at": {
            "ref": "controller"
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ],
  "effects": [
    {
      "transfer_marker": {
        "kind": "action",
        "amount": 2,
        "from": "$supply",
        "to": "active_investigator"
      }
    }
  ]
}
```

### 01535 Medical Texts · `action`

**EN**

> [action]: Choose an investigator at your location and test [intellect] (2). If you succeed, heal 1 damage from that investigator. If you fail, deal 1 damage to that investigator.

```json
{
  "card_code": "01535",
  "ability_id": "01535:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_investigator",
        "from": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "difficulty": 2,
          "investigator": "controller"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.heal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_investigator"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_investigator"
                          }
                        }
                      }
                    }
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01558 Forbidden Knowledge · `free`

**EN**

> Uses (4 secrets). If Forbidden Knowledge has no secrets, discard it.
> [fast] Exhaust Forbidden Knowledge and take 1 horror: Move 1 secret from Forbidden Knowledge to your resource pool, as a resource.

```json
{
  "card_code": "01558",
  "ability_id": "01558:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "then": {
        "before": {
          "transfer_marker": {
            "kind": "secret",
            "amount": 1,
            "from": "source",
            "to": "$supply"
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 1,
              "investigator": "controller"
            }
          }
        }
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01558",
  "ability_id": "01558:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "secret",
        "amount": 4,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


**`constant:discard_if_empty`**

```json
{
  "card_code": "01558",
  "ability_id": "01558:constant:discard_if_empty",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "discard_if_zero_token",
        "token": "secret"
      }
    }
  ]
}
```


### 01573 Scavenging · `reaction` · ST.6 AFTER

**EN**

> [reaction] After you successfully investigate by 2 or more, exhaust Scavenging: Choose an [[Item]] card in your discard pile and add it to your hand.

```json
{
  "card_code": "01573",
  "ability_id": "01573:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      },
      {
        "cmp": {
          "left": {
            "step": "succeed_by"
          },
          "op": "ge",
          "right": {
            "lit": 2
          }
        }
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_item",
        "from": {
          "each_in": {
            "entity": "card",
            "in": {
              "each_in": {
                "entity": "region",
                "zones": [
                  "investigator_discard"
                ],
                "host": {
                  "ref": "controller"
                }
              }
            },
            "traits": [
              "Item"
            ]
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.enter_hand",
        "env": {
          "card": {
            "memory": {
              "key": "picked_item"
            }
          },
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01601 Mob Enforcer · `action` · Parley

> **关键词挂载**：Hunter · Prey: Bearer only

**EN**

> <b>Prey</b> - Bearer only.
> Hunter.
> [action] Spend 4 resources: <b>Parley.</b> Discard Mob Enforcer.

```json
{
  "card_code": "01601",
  "ability_id": "01601:action:0",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 4,
        "from": "triggerer",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01602 Silver Twilight Acolyte · `forced`

> **关键词挂载**：Hunter · Prey: Bearer only

**EN**

> <b>Prey</b> - Bearer only.
> Hunter.
> <b>Forced</b> - After Silver Twilight Acolyte attacks: Place 1 doom on the current agenda.

```json
{
  "card_code": "01602",
  "ability_id": "01602:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "doom",
        "amount": 1,
        "from": "$supply",
        "to": "current_agenda"
      }
    }
  ]
}
```


## R10 · 原文 + 短 IR（技能卡 9+1 · 调查员 5 · 搜寻/看牌/典籍 9）

### 01525 Vicious Blow · `skill` · ST.7

**EN**

> If this skill test is successful during an attack, that attack deals +1 damage.

```json
{
  "card_code": "01525",
  "ability_id": "01525:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "attack"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "plan_kind": "attack_damage",
        "op": "add",
        "value": 1,
        "apply_mode": "consume_choose_one_leg"
      }
    }
  ]
}
```

### 01539 Deduction · `skill` · ST.7

**EN**

> If this skill test is successful while investigating a location, discover 1 additional clue at that location.

成功调查时在**调查目标地点**发现 1 线索。与 01685 等同批 ST.7：01685 仍只分配自己的 2，本条不进入 `max_total`。

```json
{
  "card_code": "01539",
  "ability_id": "01539:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "plan_kind": "discover_clue_amount",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01553 Opportunist · `skill` · ST.8 WOULD

**EN**

> Commit only to a skill test you are performing.
> If you succeed by 3 or more, return Opportunist to your hand after this test instead of discarding it.

```json
{
  "card_code": "01553",
  "ability_id": "01553:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "end",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "cmp": {
          "left": {
            "step": "succeed_by"
          },
          "op": "ge",
          "right": {
            "lit": 3
          }
        }
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "skill_discard"
        },
        "body": [
          {
            "move_card": {
              "card": "source",
              "to": {
                "each_in": {
                  "entity": "region",
                  "zones": [
                    "hand"
                  ],
                  "host": {
                    "ref": "controller"
                  }
                }
              }
            }
          }
        ]
      }
    }
  ]
}
```

**`constant:commit_only`**

```json
{
  "card_code": "01553",
  "ability_id": "01553:constant:commit_only",
  "ability_kind": "constant",
  "active_zone": "hand",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_hand",
        "rule": "commit_only_own_test"
      }
    }
  ]
}
```


### 01567 Fearless · `skill` · ST.7

**EN**

> If this skill test is successful, heal 1 horror.

```json
{
  "card_code": "01567",
  "ability_id": "01567:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": "controller"
        }
      }
    }
  ]
}
```

### 01581 Survival Instinct · `skill` · ST.7 · **And**

**EN**

> If this skill test is successful during an evasion attempt, the evading investigator may immediately disengage from each other enemy engaged with him or her, and may move to a connecting location.

```json
{
  "card_code": "01581",
  "ability_id": "01581:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "evasion_attempt"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "group": [
            {
              "select": {
                "bind_key": "disengage_choice",
                "options": [
                  "disengage",
                  "skip"
                ]
              }
            },
            {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "memory": {
                        "key": "disengage_choice"
                      }
                    },
                    {
                      "lit": "disengage"
                    }
                  ]
                },
                "then": {
                  "unregister": {
                    "stat": "engagement",
                    "lifetime": "while_engaged",
                    "investigator": "performing",
                    "scope": "each_other_engaged"
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          ]
        },
        "right": {
          "group": [
            {
              "select": {
                "bind_key": "picked_location",
                "optional": true,
                "from": {
                  "each_in": {
                    "entity": "location",
                    "shortest_distance_eq": {
                      "to": {
                        "each_in": {
                          "entity": "location",
                          "at": {
                            "ref": "performing"
                          }
                        }
                      },
                      "equals": {
                        "lit": 1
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
                          "memory": {
                            "key": "picked_location"
                          }
                        }
                      }
                    },
                    "op": "ge",
                    "right": {
                      "lit": 1
                    }
                  }
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.effect.move",
                    "env": {
                      "move_kind": "move",
                      "subject_kind": "investigator",
                      "subject": "performing",
                      "destination": {
                        "memory": {
                          "key": "picked_location"
                        }
                      }
                    }
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

### 01589 Guts · `skill` · ST.7

**EN**

> Max 1 committed per skill test.
> If this test is successful, draw 1 card.

```json
{
  "card_code": "01589",
  "ability_id": "01589:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

**`constant:max_committed`**

```json
{
  "card_code": "01589",
  "ability_id": "01589:constant:max_committed",
  "ability_kind": "constant",
  "active_zone": "hand",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_hand",
        "rule": "max_committed_per_test",
        "max": 1
      }
    }
  ]
}
```


### 01590 Perception · `skill` · ST.7

**EN**

> Max 1 committed per skill test.
> If this test is successful, draw 1 card.

```json
{
  "card_code": "01590",
  "ability_id": "01590:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

**`constant:max_committed`**

```json
{
  "card_code": "01590",
  "ability_id": "01590:constant:max_committed",
  "ability_kind": "constant",
  "active_zone": "hand",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_hand",
        "rule": "max_committed_per_test",
        "max": 1
      }
    }
  ]
}
```


### 01591 Overpower · `skill` · ST.7

**EN**

> Max 1 committed per skill test.
> If this test is successful, draw 1 card.

```json
{
  "card_code": "01591",
  "ability_id": "01591:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

**`constant:max_committed`**

```json
{
  "card_code": "01591",
  "ability_id": "01591:constant:max_committed",
  "ability_kind": "constant",
  "active_zone": "hand",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_hand",
        "rule": "max_committed_per_test",
        "max": 1
      }
    }
  ]
}
```


### 01592 Manual Dexterity · `skill` · ST.7

**EN**

> Max 1 committed per skill test.
> If this test is successful, draw 1 card.

```json
{
  "card_code": "01592",
  "ability_id": "01592:skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_results",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

**`constant:max_committed`**

```json
{
  "card_code": "01592",
  "ability_id": "01592:constant:max_committed",
  "ability_kind": "constant",
  "active_zone": "hand",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_hand",
        "rule": "max_committed_per_test",
        "max": 1
      }
    }
  ]
}
```


### 01501 Roland Banks · `reaction` + `elder_sign`

**EN**

> [reaction] After you defeat an enemy: Discover 1 clue at your location. (Limit once per round.)
> [elder_sign] effect: +1 for each clue on your location.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Guardian cards ([guardian]) level 0-5, Seeker cards ([seeker]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): Roland's .38 Special, Cover Up, 1 random basic weakness.

**`reaction:0`**

```json
{
  "card_code": "01501",
  "ability_id": "01501:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "each_in": {
          "entity": "investigator",
          "controls": {
            "step": "cause_source"
          }
        }
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 1,
          "investigator": "controller",
          "location": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}
```

**`elder_sign:0`**

```json
{
  "card_code": "01501",
  "ability_id": "01501:elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": {
          "char": {
            "of": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            },
            "name": "clues"
          }
        }
      }
    }
  ]
}
```

### 01502 Daisy Walker · `constant` + `elder_sign`

**EN**

> You may take an additional action during your turn, which can only be used on [[Tome]] [action] abilities.
> [elder_sign] effect: +0. If you succeed, draw 1 card for each [[Tome]] you control.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Seeker cards ([seeker]) level 0-5, Mystic cards ([mystic]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): Daisy’s Tote Bag, The Necronomicon <i>(John Dee Translation)</i>, 1 random basic weakness.

**`constant:0`**

```json
{
  "card_code": "01502",
  "ability_id": "01502:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "additional_action",
        "op": "add",
        "value": 1,
        "restrict_trait": "Tome"
      }
    }
  ]
}
```

**`elder_sign:0`**

```json
{
  "card_code": "01502",
  "ability_id": "01502:elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": 0
      }
    },
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "step": "apply_results",
          "slot": "resolve"
        },
        "body": [
          {
            "if": {
              "pred": {
                "success": true
              },
              "then": {
                "flow": {
                  "flow_id": "seq.draw",
                  "env": {
                    "amount": {
                      "count": {
                        "set": {
                          "each_in": {
                            "entity": "card",
                            "zones": [
                              "play"
                            ],
                            "controlled_by": {
                              "ref": "controller"
                            },
                            "traits": [
                              "Tome"
                            ]
                          }
                        }
                      }
                    },
                    "investigator": "controller"
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

### 01503 "Skids" O'Toole · `free` + `elder_sign`

**EN**

> [fast] During your turn, spend 2 resources: You may take an additional action this turn. (Limit once per turn.)
> [elder_sign] effect: +2. If you succeed, gain 2 resources.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Rogue cards ([rogue]) level 0-5, Guardian cards ([guardian]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): On the Lam, Hospital Debts, 1 random basic weakness.

**`free:0`**

```json
{
  "card_code": "01503",
  "ability_id": "01503:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": {
    "once_per": "turn"
  },
  "costs": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 2,
        "from": "controller",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "transfer_marker": {
        "kind": "action",
        "amount": 1,
        "from": "$supply",
        "to": "controller"
      }
    }
  ]
}
```

**`elder_sign:0`**

```json
{
  "card_code": "01503",
  "ability_id": "01503:elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": 2
      }
    },
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "step": "apply_results",
          "slot": "resolve"
        },
        "body": [
          {
            "if": {
              "pred": {
                "success": true
              },
              "then": {
                "flow": {
                  "flow_id": "seq.effect.gain_resource",
                  "env": {
                    "amount": 2,
                    "investigator": "controller"
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

### 01504 Agnes Baker · `reaction` + `elder_sign`

**EN**

> [reaction] After 1 or more horror is placed on Agnes Baker: Deal 1 damage to an enemy at your location. (Limit once per phase.)
> [elder_sign] effect: +1 for each horror on Agnes Baker.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Mystic cards ([mystic]) level 0-5, Survivor cards ([survivor]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): Heirloom of Hyperborea, Dark Memory, 1 random basic weakness.

**`reaction:0`**

```json
{
  "card_code": "01504",
  "ability_id": "01504:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "step": "subjects"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "horror"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": {
    "once_per": "phase"
  },
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        }
      }
    }
  ]
}
```

**`elder_sign:0`**

```json
{
  "card_code": "01504",
  "ability_id": "01504:elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": {
          "char": {
            "of": {
              "ref": "controller"
            },
            "name": "horror"
          }
        }
      }
    }
  ]
}
```

### 01505 Wendy Adams · `reaction` + `elder_sign`

**EN**

> [reaction] When you reveal a chaos token, choose and discard 1 card from your hand: Cancel that chaos token and return it to the bag. Reveal a new chaos token. (Limit once per test/ability.)
> [elder_sign] effect: +0. If Wendy's Amulet is in play, you automatically succeed instead.
> <b>Deck Size</b>: 30.
> <b>Deckbuilding Options</b>: Survivor cards ([survivor]) level 0-5, Rogue cards ([rogue]) level 0-2, Neutral cards level 0-5.
> <b>Deckbuilding Requirements</b> (do not count toward deck size): Wendy's Amulet, Abandoned and Alone, 1 random basic weakness.

**`reaction:0`**

```json
{
  "card_code": "01505",
  "ability_id": "01505:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.chaos.reveal",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "performing_is": "controller"
  },
  "limit": {
    "once_per": "test_or_ability"
  },
  "costs": [
    {
      "select": {
        "bind_key": "discard_card",
        "from": {
          "each_in": {
            "entity": "card",
            "in": {
              "each_in": {
                "entity": "region",
                "zones": [
                  "hand"
                ],
                "host": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "memory": {
              "key": "discard_card"
            }
          },
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.interrupt.cancel",
            "env": {
              "target_kind": "chaos_token",
              "token": {
                "step": "subject"
              }
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.chaos.return",
            "env": {
              "token": {
                "step": "subject"
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.chaos.reveal",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

**`elder_sign:0`**

```json
{
  "card_code": "01505",
  "ability_id": "01505:elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "card",
                    "card_code": "01514",
                    "zones": [
                      "play"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "register": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "rule": "auto_succeed"
          }
        },
        "else": {
          "register": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "stat": "skill_value",
            "op": "add",
            "value": 0
          }
        }
      }
    }
  ]
}
```

### 01531 Old Book of Lore · `action` · search

**EN**

> [action] Exhaust Old Book of Lore: Choose an investigator at your location. That investigator searches the top 3 cards of his or her deck for a card, draws it, and shuffles the remaining cards into his or her deck.

```json
{
  "card_code": "01531",
  "ability_id": "01531:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_investigator",
        "from": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": {
            "memory": {
              "key": "picked_investigator"
            }
          },
          "deck": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "memory": {
                  "key": "picked_investigator"
                }
              }
            }
          },
          "top": 3,
          "pick": 1,
          "outcome": "draw"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "memory": {
                  "key": "picked_investigator"
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01686 Old Book of Lore↑ · `action` · search · **Then**

**EN**

> Uses (2 secrets).
> [action] Exhaust Old Book of Lore: Choose an investigator at your location. That investigator searches the top 3 cards of their deck for a card, draws it, and shuffles their deck. Then, you may spend 1 secret to have that investigator immediately play that card, reducing its cost by 2.

```json
{
  "card_code": "01686",
  "ability_id": "01686:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_investigator",
        "from": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "then": {
        "before": {
          "group": [
            {
              "flow": {
                "flow_id": "seq.effect.search",
                "env": {
                  "investigator": {
                    "memory": {
                      "key": "picked_investigator"
                    }
                  },
                  "deck": {
                    "each_in": {
                      "entity": "region",
                      "zones": [
                        "investigator_deck"
                      ],
                      "host": {
                        "memory": {
                          "key": "picked_investigator"
                        }
                      }
                    }
                  },
                  "top": 3,
                  "pick": 1,
                  "outcome": "draw",
                  "bind_picked": "searched_card"
                }
              }
            },
            {
              "flow": {
                "flow_id": "seq.effect.shuffle",
                "env": {
                  "region": {
                    "each_in": {
                      "entity": "region",
                      "zones": [
                        "investigator_deck"
                      ],
                      "host": {
                        "memory": {
                          "key": "picked_investigator"
                        }
                      }
                    }
                  }
                }
              }
            }
          ]
        },
        "then": {
          "group": [
            {
              "select": {
                "bind_key": "play_choice",
                "options": [
                  "spend_and_play",
                  "skip"
                ]
              }
            },
            {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "memory": {
                        "key": "play_choice"
                      }
                    },
                    {
                      "lit": "spend_and_play"
                    }
                  ]
                },
                "then": {
                  "then": {
                    "before": {
                      "transfer_marker": {
                        "kind": "secret",
                        "amount": 1,
                        "from": "source",
                        "to": "$supply"
                      }
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.initiation",
                        "env": {
                          "investigator": {
                            "memory": {
                              "key": "picked_investigator"
                            }
                          },
                          "card": {
                            "memory": {
                              "key": "searched_card"
                            }
                          },
                          "ability_kind": "play",
                          "play_form": "immediate",
                          "cost_delta": -2
                        }
                      }
                    }
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01686",
  "ability_id": "01686:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "secret",
        "amount": 2,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01532 Research Librarian · `reaction` · search

**EN**

> [reaction] After Research Librarian enters play: Search your deck for a [[Tome]] asset and add it to your hand. Shuffle your deck.

```json
{
  "card_code": "01532",
  "ability_id": "01532:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "controller",
          "deck": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "ref": "controller"
              }
            }
          },
          "card_type": "asset",
          "trait": "Tome",
          "pick": 1,
          "outcome": "add_to_hand"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01561 Scrying · `action` · look_at

**EN**

> Uses (3 charges).
> [action] Exhaust Scrying and spend 1 charge: Look at the top 3 cards of any investigator's deck or the encounter deck. Return them to the top of that deck in any order.

```json
{
  "card_code": "01561",
  "ability_id": "01561:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    },
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "target_deck",
        "from": {
          "set_union": [
            {
              "each_in": {
                "entity": "region",
                "zones": [
                  "investigator_deck"
                ],
                "host": {
                  "each_in": {
                    "entity": "investigator"
                  }
                }
              }
            },
            {
              "each_in": {
                "entity": "region",
                "zones": [
                  "encounter_deck"
                ]
              }
            }
          ]
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "mode": "look_at",
          "investigator": "controller",
          "deck": {
            "memory": {
              "key": "target_deck"
            }
          },
          "top": 3,
          "reorder": true
        }
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01561",
  "ability_id": "01561:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01690 Scrying↑ · `free` · look_at

**EN**

> Uses (3 charges).
> [fast] Exhaust Scrying and spend 1 charge: Look at the top 3 cards of any investigator's deck, or the encounter deck. Return them to the top of that deck, in any order. If a [[Terror]] or [[Omen]] card is among the looked-at cards, take 1 horror.

```json
{
  "card_code": "01690",
  "ability_id": "01690:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    },
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "target_deck",
        "from": {
          "set_union": [
            {
              "each_in": {
                "entity": "region",
                "zones": [
                  "investigator_deck"
                ],
                "host": {
                  "each_in": {
                    "entity": "investigator"
                  }
                }
              }
            },
            {
              "each_in": {
                "entity": "region",
                "zones": [
                  "encounter_deck"
                ]
              }
            }
          ]
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "mode": "look_at",
          "investigator": "controller",
          "deck": {
            "memory": {
              "key": "target_deck"
            }
          },
          "top": 3,
          "reorder": true,
          "bind_key": "looked_cards"
        }
      }
    },
    {
      "if": {
        "pred": {
          "any": [
            {
              "includes": [
                {
                  "proj": {
                    "of": {
                      "memory": {
                        "key": "looked_cards"
                      }
                    },
                    "field": "traits"
                  }
                },
                {
                  "lit": "Terror"
                }
              ]
            },
            {
              "includes": [
                {
                  "proj": {
                    "of": {
                      "memory": {
                        "key": "looked_cards"
                      }
                    },
                    "field": "traits"
                  }
                },
                {
                  "lit": "Omen"
                }
              ]
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "target": "controller"
            }
          }
        },
        "else": {
          "empty": null
        }
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01690",
  "ability_id": "01690:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01563 Arcane Initiate · `forced` + `free` · search

**EN**

> <b>Forced</b> - After Arcane Initiate enters play: Place 1 doom on it.
> [fast] Exhaust Arcane Initiate: Search the top 3 cards of your deck for a [[Spell]] card and draw it. Shuffle your deck.

**`forced:0`**

```json
{
  "card_code": "01563",
  "ability_id": "01563:forced:0",
  "ability_kind": "forced",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "doom",
        "amount": 1,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```

**`free:0`**

```json
{
  "card_code": "01563",
  "ability_id": "01563:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "controller",
          "deck": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "ref": "controller"
              }
            }
          },
          "top": 3,
          "trait": "Spell",
          "pick": 1,
          "outcome": "draw"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01570 Book of Shadows · `action`

**EN**

> You have 1 additional arcane slot.
> [action] Exhaust Book of Shadows: Add 1 charge to a [[Spell]] asset you control.

```json
{
  "card_code": "01570",
  "ability_id": "01570:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_spell",
        "from": {
          "each_in": {
            "entity": "card",
            "card_types": [
              "asset"
            ],
            "traits": [
              "Spell"
            ],
            "controlled_by": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 1,
        "from": "$supply",
        "to": {
          "memory": {
            "key": "picked_spell"
          }
        }
      }
    }
  ]
}
```

### 01127 Southside · `action` · search

**EN**

> [action]: Search your deck for an [[Ally]] asset and add it to your hand. Shuffle your deck. (Limit once per game.)

```json
{
  "card_code": "01127",
  "ability_id": "01127:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "triggerer",
          "deck": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "ref": "triggerer"
              }
            }
          },
          "card_type": "asset",
          "trait": "Ally",
          "pick": 1,
          "outcome": "add_to_hand"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "ref": "triggerer"
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01129 Miskatonic University · `action` · search

**EN**

> [action]: Search the top 6 cards of your deck for a [[Tome]] or [[Spell]] card and add it to your hand. Shuffle your deck.

```json
{
  "card_code": "01129",
  "ability_id": "01129:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "triggerer",
          "deck": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "ref": "triggerer"
              }
            }
          },
          "top": 6,
          "trait_any": "Tome,Spell",
          "pick": 1,
          "outcome": "add_to_hand"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_deck"
              ],
              "host": {
                "ref": "triggerer"
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01593 Unexpected Courage · `constant`（投入限制）

**EN**

> Max 1 committed per skill test.

```json
{
  "card_code": "01593",
  "ability_id": "01593:constant:max_committed",
  "ability_kind": "constant",
  "active_zone": "hand",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_hand",
        "rule": "max_committed_per_test",
        "max": 1
      }
    }
  ]
}
```


## R11 · 原文 + 短 IR（剩余全部玩家卡 · 31 IR + 1 grant · 玩家池 100% 完成）

### 01506 Roland's .38 Special · `action` · Fight

**EN**

> Roland Banks deck only.
> Uses (4 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +1 [combat] for this attack (if there are 1 or more clues on your location, you get +3 [combat], instead). This attack deals +1 damage.

```json
{
  "card_code": "01506",
  "ability_id": "01506:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "if": {
                  "pred": {
                    "cmp": {
                      "left": {
                        "char": {
                          "of": {
                            "each_in": {
                              "entity": "location",
                              "at": {
                                "ref": "controller"
                              }
                            }
                          },
                          "name": "clues"
                        }
                      },
                      "op": "ge",
                      "right": {
                        "lit": 1
                      }
                    }
                  },
                  "then": {
                    "register": {
                      "bearer": "controller",
                      "lifetime": "duration",
                      "duration": "this_skill_test",
                      "stat": "skill_combat",
                      "op": "add",
                      "value": 3
                    }
                  },
                  "else": {
                    "register": {
                      "bearer": "controller",
                      "lifetime": "duration",
                      "duration": "this_skill_test",
                      "stat": "skill_combat",
                      "op": "add",
                      "value": 1
                    }
                  }
                }
              },
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "plan_kind": "attack_damage",
                  "op": "add",
                  "value": 1,
                  "apply_mode": "consume_choose_one_leg"
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01506",
  "ability_id": "01506:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 4,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01507 Cover Up · `revelation` + `reaction` + `forced`

**EN**

> <b>Revelation</b> - Put Cover Up into play in your threat area, with 3 clues on it.
> [reaction] When you would discover 1 or more clues at your location: Discard that many clues from Cover Up instead.
> <b>Forced</b> - When the game ends, if there are any clues on Cover Up: You suffer 1 mental trauma.

**`revelation:0`**

```json
{
  "card_code": "01507",
  "ability_id": "01507:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "transfer_marker": {
        "kind": "clue",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```

**`reaction:0`**

```json
{
  "card_code": "01507",
  "ability_id": "01507:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.discover_clue",
    "slot": "simultaneous",
    "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "investigator"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "location"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "amount"
          },
          "op": "ge",
          "right": {
            "lit": 1
          }
        }
      },
      {
        "cmp": {
          "left": {
            "char": {
              "of": {
                "ref": "source"
              },
              "name": "clues"
            }
          },
          "op": "ge",
          "right": {
            "lit": 1
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "discover_clue",
          "sequence": "current"
        },
        "body": [
          {
            "transfer_marker": {
              "kind": "clue",
              "amount": {
                "step": "amount"
              },
              "from": "source",
              "to": "$supply"
            }
          }
        ]
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01507",
  "ability_id": "01507:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.scenario.resolution",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "cmp": {
      "left": {
        "char": {
          "of": {
            "ref": "source"
          },
          "name": "clues"
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "lifetime": "while_in_campaign",
        "bearer": "controller",
        "stat": "mental_trauma",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01509 The Necronomicon · `revelation` + `constant` + `action`

**EN**

> <b>Revelation</b> - Put The Necronomicon into play in your threat area, with 3 horror on it. It cannot leave play while it has 1 or more horror on it.
> Treat each [elder_sign] you reveal on a chaos token as a [auto_fail].
> [action]: Move 1 horror from The Necronomicon to Daisy Walker. Then, if The Necronomicon has no horror on it, discard it.

**`revelation:0`**

```json
{
  "card_code": "01509",
  "ability_id": "01509:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "transfer_marker": {
        "kind": "horror",
        "amount": 3,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```

**`constant:0`**

```json
{
  "card_code": "01509",
  "ability_id": "01509:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "rule": "treat_chaos_token",
        "from_token": "elder_sign",
        "as_token": "auto_fail"
      }
    }
  ]
}
```

**`constant:1`**

```json
{
  "card_code": "01509",
  "ability_id": "01509:constant:1",
  "ability_kind": "constant",
  "condition": {
    "cmp": {
      "left": {
        "char": {
          "of": {
            "ref": "source"
          },
          "name": "horror"
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "restriction": "forbid_leave_play"
      }
    }
  ]
}
```

**`action:0`**

```json
{
  "card_code": "01509",
  "ability_id": "01509:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "transfer_marker": {
            "kind": "horror",
            "amount": 1,
            "from": "source",
            "to": "controller"
          }
        },
        "then": {
          "if": {
            "pred": {
              "eq": [
                {
                  "char": {
                    "of": {
                      "ref": "source"
                    },
                    "name": "horror"
                  }
                },
                {
                  "lit": 0
                }
              ]
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.discard_card",
                "env": {
                  "card": "source",
                  "destination": {
                    "each_in": {
                      "entity": "region",
                      "zones": [
                        "investigator_discard"
                      ],
                      "host": {
                        "each_in": {
                          "entity": "investigator",
                          "owns": {
                            "ref": "source"
                          }
                        }
                      }
                    }
                  }
                }
              }
            },
            "else": {
              "empty": null
            }
          }
        }
      }
    }
  ]
}
```

### 01510 On the Lam · `play` · Fast

**EN**

> "Skids" O'Toole deck only.
> Fast. Play after your turn begins.
> Until the end of the round, non-[[Elite]] enemies cannot attack you.

```json
{
  "card_code": "01510",
  "ability_id": "01510:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "turn_begins",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "end_of_round",
        "restriction": "forbid_enemy_attack",
        "exclude_trait": "Elite"
      }
    }
  ]
}
```

### 01511 Hospital Debts · `revelation` + `free` + `forced`

**EN**

> <b>Revelation</b> - Put Hospital Debts into play in your threat area.
> [fast]: Move 1 resource from your resource pool to Hospital Debts. (Limit twice per round.)
> <b>Forced</b> - When the game ends, if Hospital Debts has fewer than 6 resources on it: You earn 2 fewer experience for this scenario.

**`revelation:0`**

```json
{
  "card_code": "01511",
  "ability_id": "01511:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}
```

**`free:0`**

```json
{
  "card_code": "01511",
  "ability_id": "01511:free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "per": "round",
    "n": 2
  },
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "resource",
        "amount": 1,
        "from": "controller",
        "to": "source"
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01511",
  "ability_id": "01511:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.scenario.resolution",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "cmp": {
      "left": {
        "char": {
          "of": {
            "ref": "source"
          },
          "name": "resources"
        }
      },
      "op": "lt",
      "right": {
        "lit": 6
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "lifetime": "while_in_campaign",
        "bearer": "controller",
        "stat": "xp",
        "op": "add",
        "value": -2
      }
    }
  ]
}
```

### 01512 Heirloom of Hyperborea · `reaction`

**EN**

> Agnes Baker deck only.
> [reaction] After you play a [[Spell]] card: Draw 1 card.

```json
{
  "card_code": "01512",
  "ability_id": "01512:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.initiation",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "investigator"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "includes": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "traits"
            }
          },
          {
            "lit": "Spell"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}
```

### 01514 Wendy's Amulet · `constant` + `forced`

**EN**

> Wendy Adams deck only.
> You may play the topmost event in your discard pile as if it were in your hand.
> <b>Forced</b> - After you play an event or discard an event from play: Place it on the bottom of your deck instead of in your discard pile.

**`constant:0`**

```json
{
  "card_code": "01514",
  "ability_id": "01514:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "rule": "play_path",
        "mode": "branch",
        "card_type": "event",
        "source_zone": "discard_top"
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01514",
  "ability_id": "01514:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.discard_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "each_in": {
              "entity": "investigator",
              "controls": {
                "step": "subject"
              }
            }
          },
          {
            "ref": "controller"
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
              "field": "card_type"
            }
          },
          {
            "lit": "event"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "discard_card",
          "sequence": "current"
        },
        "body": [
          {
            "move_card": {
              "card": {
                "step": "subject"
              },
              "to": {
                "each_in": {
                  "entity": "region",
                  "zones": [
                    "investigator_deck"
                  ],
                  "host": {
                    "ref": "controller"
                  }
                }
              },
              "index": "bottom"
            }
          }
        ]
      }
    }
  ]
}
```

### 01515 Abandoned and Alone · `revelation` · **And**

**EN**

> <b>Revelation</b> - Take 2 direct horror and remove all cards in your discard pile from the game.

```json
{
  "card_code": "01515",
  "ability_id": "01515:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 2,
              "direct": true,
              "target": "controller"
            }
          }
        },
        "right": {
          "if": {
            "pred": {
              "cmp": {
                "left": {
                  "count": {
                    "set": {
                      "each_in": {
                        "entity": "card",
                        "in": {
                          "each_in": {
                            "entity": "region",
                            "zones": [
                              "investigator_discard"
                            ],
                            "host": {
                              "ref": "controller"
                            }
                          }
                        }
                      }
                    }
                  }
                },
                "op": "ge",
                "right": {
                  "lit": 1
                }
              }
            },
            "then": {
              "move_card": {
                "card": {
                  "each_in": {
                    "entity": "card",
                    "in": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "investigator_discard"
                        ],
                        "host": {
                          "ref": "controller"
                        }
                      }
                    }
                  }
                },
                "to": "removed_from_game"
              }
            },
            "else": {
              "pass": null
            }
          }
        }
      }
    }
  ]
}
```

### 01520 Machete · `action` · Fight

**EN**

> [action]: <b>Fight.</b> You get +1 [combat] for this attack. If the attacked enemy is the only enemy engaged with you, this attack deals +1 damage.

```json
{
  "card_code": "01520",
  "ability_id": "01520:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_combat",
                  "op": "add",
                  "value": 1
                }
              },
              {
                "if": {
                  "pred": {
                    "all": [
                      {
                        "eq": [
                          {
                            "count": {
                              "set": {
                                "each_in": {
                                  "entity": "enemy",
                                  "engaged_with": {
                                    "ref": "controller"
                                  }
                                }
                              }
                            }
                          },
                          {
                            "lit": 1
                          }
                        ]
                      },
                      {
                        "eq": [
                          {
                            "count": {
                              "set": {
                                "set_diff": {
                                  "from": {
                                    "each_in": {
                                      "entity": "enemy",
                                      "engaged_with": {
                                        "ref": "controller"
                                      }
                                    }
                                  },
                                  "exclude": {
                                    "memory": {
                                      "key": "picked_enemy"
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
                  "then": {
                    "register": {
                      "bearer": "controller",
                      "lifetime": "duration",
                      "duration": "this_skill_test",
                      "plan_kind": "attack_damage",
                      "op": "add",
                      "value": 1,
                      "apply_mode": "consume_choose_one_leg"
                    }
                  },
                  "else": {
                    "empty": null
                  }
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01529 Shotgun · `action` · Fight

**EN**

> Uses (2 ammo).
> [action] Spend 1 ammo: <b>Fight.</b> You get +3 [combat] for this attack. Instead of its standard damage, this attack deals 1 damage for each point you succeed by (to a minimum of 1, to a maximum of 5). If you fail and would damage another investigator, this attack deals 1 damage for each point you fail by (to a minimum of 1, to a maximum of 5).

```json
{
  "card_code": "01529",
  "ability_id": "01529:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_combat",
                  "op": "add",
                  "value": 3
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": {
                          "step": "succeed_by"
                        },
                        "min": 1,
                        "max": 5,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "if": {
                      "pred": {
                        "eq": [
                          {
                            "count": {
                              "set": {
                                "each_in": {
                                  "entity": "investigator",
                                  "engaged_with": {
                                    "memory": {
                                      "key": "picked_enemy"
                                    }
                                  }
                                }
                              }
                            }
                          },
                          {
                            "lit": 1
                          }
                        ]
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": {
                              "step": "fail_by"
                            },
                            "min": 1,
                            "max": 5,
                            "target": {
                              "each_in": {
                                "entity": "investigator",
                                "engaged_with": {
                                  "memory": {
                                    "key": "picked_enemy"
                                  }
                                }
                              }
                            }
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01529",
  "ability_id": "01529:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "ammo",
        "amount": 2,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01536 Mind over Matter · `play` · Fast

**EN**

> Fast. Play only during your turn.
> Until the end of the round, you may use your [intellect] in place of your [combat] and [agility].

```json
{
  "card_code": "01536",
  "ability_id": "01536:play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "end_of_round",
        "rule": "substitute_skill",
        "skill": "intellect",
        "for_skills": [
          "combat",
          "agility"
        ]
      }
    }
  ]
}
```

### 01538 Barricade · `play` + `constant` + `forced`

**EN**

> Attach to your location.
> Non-[[Elite]] enemies cannot move into attached location.
> <b>Forced</b> - When an investigator leaves attached location: Discard Barricade.

**`play:0`**

```json
{
  "card_code": "01538",
  "ability_id": "01538:play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.attach",
        "env": {
          "card": "source",
          "target": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}
```

**`constant:0`**

```json
{
  "card_code": "01538",
  "ability_id": "01538:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": {
          "each_in": {
            "entity": "location",
            "at": {
              "ref": "source"
            }
          }
        },
        "lifetime": "while_in_play",
        "restriction": "forbid_enemy_move_into",
        "exclude_trait": "Elite"
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01538",
  "ability_id": "01538:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "origin"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "source"
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01541 Disc of Itzamna · `reaction`

**EN**

> [reaction] When a non-[[Elite]] enemy spawns at your location, discard Disc of Itzamna: Discard that enemy.

```json
{
  "card_code": "01541",
  "ability_id": "01541:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "primitive": "move_card",
    "slot": "simultaneous",
    "timing_word": "when"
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
              "field": "card_type"
            }
          },
          {
            "lit": "enemy"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "controller"
              }
            }
          }
        ]
      },
      {
        "not": {
          "includes": [
            {
              "proj": {
                "of": {
                  "step": "subject"
                },
                "field": "traits"
              }
            },
            {
              "lit": "Elite"
            }
          ]
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "step": "subject"
          },
          "destination": "encounter_discard"
        }
      }
    }
  ]
}
```

### 01542 Encyclopedia · `action`

**EN**

> [action] Exhaust Encyclopedia: Choose an investigator at your location. That investigator gets +2 to a skill of your choice until the end of the phase.

```json
{
  "card_code": "01542",
  "ability_id": "01542:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_investigator",
        "from": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "select": {
        "bind_key": "picked_skill",
        "options": [
          "skill_willpower",
          "skill_intellect",
          "skill_combat",
          "skill_agility"
        ]
      }
    },
    {
      "register": {
        "bearer": {
          "memory": {
            "key": "picked_investigator"
          }
        },
        "lifetime": "duration",
        "duration": "end_of_phase",
        "stat": {
          "memory": {
            "key": "picked_skill"
          }
        },
        "op": "add",
        "value": 2
      }
    }
  ]
}
```

### 01548 Leo De Luca · `constant`

**EN**

> You may take an additional action during your turn.

```json
{
  "card_code": "01548",
  "ability_id": "01548:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "additional_action",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01554 Leo De Luca↑ · `constant`

**EN**

> You may take an additional action during your turn.

```json
{
  "card_code": "01554",
  "ability_id": "01554:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "additional_action",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01550 Elusive · `play` · Fast · **And**

**EN**

> Fast. Play only during your turn.
> Disengage from each enemy engaged with you and move to a revealed location with no enemies.

```json
{
  "card_code": "01550",
  "ability_id": "01550:play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "unregister": {
            "stat": "engagement",
            "lifetime": "while_engaged",
            "investigator": "controller",
            "scope": "all_engaged"
          }
        },
        "right": {
          "group": [
            {
              "select": {
                "bind_key": "picked_location",
                "from": {
                  "filter_where": {
                    "over": {
                      "each_in": {
                        "entity": "location"
                      }
                    },
                    "bind": "it",
                    "pred": {
                      "all": [
                        {
                          "eq": [
                            {
                              "proj": {
                                "of": {
                                  "var": "it"
                                },
                                "field": "revealed"
                              }
                            },
                            {
                              "lit": true
                            }
                          ]
                        },
                        {
                          "eq": [
                            {
                              "count": {
                                "set": {
                                  "each_in": {
                                    "entity": "enemy",
                                    "at": {
                                      "var": "it"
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
                    }
                  }
                }
              }
            },
            {
              "flow": {
                "flow_id": "seq.effect.move",
                "env": {
                  "move_kind": "move_to",
                  "subject_kind": "investigator",
                  "subject": "controller",
                  "destination": {
                    "memory": {
                      "key": "picked_location"
                    }
                  }
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

### 01555 Cat Burglar · `constant` + `action`

**EN**

> You get +1 [agility].
> [action] Exhaust Cat Burglar: Disengage from each enemy engaged with you and move to a connecting location. This action does not provoke attacks of opportunity.

**`constant:0`**

```json
{
  "card_code": "01555",
  "ability_id": "01555:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "skill_agility",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`action:0`**

```json
{
  "card_code": "01555",
  "ability_id": "01555:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": "source"
        }
      }
    }
  ],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_action",
        "restriction": "skip_aoo"
      }
    },
    {
      "and": {
        "left": {
          "unregister": {
            "stat": "engagement",
            "lifetime": "while_engaged",
            "investigator": "controller",
            "scope": "all_engaged"
          }
        },
        "right": {
          "group": [
            {
              "select": {
                "bind_key": "picked_location",
                "from": {
                  "each_in": {
                    "entity": "location",
                    "shortest_distance_eq": {
                      "to": {
                        "each_in": {
                          "entity": "location",
                          "at": {
                            "ref": "controller"
                          }
                        }
                      },
                      "equals": {
                        "lit": 1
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
                  "subject_kind": "investigator",
                  "subject": "controller",
                  "destination": {
                    "memory": {
                      "key": "picked_location"
                    }
                  }
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

### 01556 Sure Gamble · `play` · Fast

**EN**

> Fast. Play after you reveal a chaos token with a negative modifier.
> Switch that token's "-" to a "+".

```json
{
  "card_code": "01556",
  "ability_id": "01556:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.chaos.reveal",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "cmp": {
          "left": {
            "step": "token_modifier"
          },
          "op": "lt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": {
          "step": "subject"
        },
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "token_modifier",
        "op": "negate"
      }
    }
  ]
}
```

### 01560 Shrivelling · `action` · Fight

**EN**

> Uses (4 charges).
> [action] Spend 1 charge: <b>Fight.</b> This attack uses [willpower] instead of [combat] and deals +1 damage. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this attack, take 1 horror.

```json
{
  "card_code": "01560",
  "ability_id": "01560:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "plan_kind": "attack_damage",
                  "op": "add",
                  "value": 1,
                  "apply_mode": "consume_choose_one_leg"
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          },
          {
            "at": "before_st_8",
            "body": [
              {
                "if": {
                  "pred": {
                    "any": [
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "skull"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "cultist"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "tablet"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "elder_thing"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "auto_fail"
                          }
                        ]
                      }
                    ]
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "horror",
                        "amount": 1,
                        "target": "controller"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01560",
  "ability_id": "01560:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 4,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


### 01566 Blinding Light · `play` · Evade

**EN**

> <b>Evade.</b> This evasion attempt uses [willpower] instead of [agility]. If you succeed, deal 1 damage to the enemy just evaded. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this evasion attempt, lose 1 action this turn.

```json
{
  "card_code": "01566",
  "ability_id": "01566:play:0",
  "ability_kind": "play",
  "action_type": "evade",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "engaged_with": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "test_kind": "evasion_attempt",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "seq": [
                      {
                        "flow": {
                          "flow_id": "seq.effect.evade",
                          "env": {
                            "enemy": {
                              "memory": {
                                "key": "picked_enemy"
                              }
                            },
                            "investigator": "controller"
                          }
                        }
                      },
                      {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "target": {
                              "memory": {
                                "key": "picked_enemy"
                              }
                            }
                          }
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          },
          {
            "at": "before_st_8",
            "body": [
              {
                "if": {
                  "pred": {
                    "any": [
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "skull"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "cultist"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "tablet"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "elder_thing"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "auto_fail"
                          }
                        ]
                      }
                    ]
                  },
                  "then": {
                    "transfer_marker": {
                      "kind": "action",
                      "amount": 1,
                      "from": "controller",
                      "to": "$supply"
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01569 Blinding Light↑ · `play` · Evade

**EN**

> <b>Evade.</b> This evasion attempt uses [willpower] instead of [agility]. If you succeed, deal 2 damage to the enemy just evaded. If a [skull], [cultist], [tablet], [elder_thing], or [auto_fail] symbol is revealed during this evasion attempt, lose 1 action this turn and take 1 horror.

```json
{
  "card_code": "01569",
  "ability_id": "01569:play:0",
  "ability_kind": "play",
  "action_type": "evade",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "engaged_with": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "test_kind": "evasion_attempt",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "seq": [
                      {
                        "flow": {
                          "flow_id": "seq.effect.evade",
                          "env": {
                            "enemy": {
                              "memory": {
                                "key": "picked_enemy"
                              }
                            },
                            "investigator": "controller"
                          }
                        }
                      },
                      {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 2,
                            "target": {
                              "memory": {
                                "key": "picked_enemy"
                              }
                            }
                          }
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          },
          {
            "at": "before_st_8",
            "body": [
              {
                "if": {
                  "pred": {
                    "any": [
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "skull"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "cultist"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "tablet"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "elder_thing"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "auto_fail"
                          }
                        ]
                      }
                    ]
                  },
                  "then": {
                    "and": {
                      "left": {
                        "transfer_marker": {
                          "kind": "action",
                          "amount": 1,
                          "from": "controller",
                          "to": "$supply"
                        }
                      },
                      "right": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "horror",
                            "amount": 1,
                            "target": "controller"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01568 Mind Wipe · `play` · Fast

**EN**

> Fast. Play after a phase begins.

订四条阶段信封的开始之后：`seq.mythos` · `seq.investigation` · `seq.enemy` · `seq.upkeep`。下面 JSON 只写神话信封作样例。
> Choose a non-[[Elite]] enemy at your location. Treat the chosen enemy's printed text box as if it were blank (except for [[Traits]]) until the end of the phase.

```json
{
  "card_code": "01568",
  "ability_id": "01568:play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_ids": [
      "seq.mythos",
      "seq.investigation",
      "seq.enemy",
      "seq.upkeep"
    ],
    "step": "phase_begins",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "filter_where": {
            "over": {
              "each_in": {
                "entity": "enemy",
                "at": {
                  "each_in": {
                    "entity": "location",
                    "at": {
                      "ref": "controller"
                    }
                  }
                }
              }
            },
            "bind": "it",
            "pred": {
              "not": {
                "includes": [
                  {
                    "proj": {
                      "of": {
                        "var": "it"
                      },
                      "field": "traits"
                    }
                  },
                  {
                    "lit": "Elite"
                  }
                ]
              }
            }
          }
        }
      }
    },
    {
      "register": {
        "bearer": {
          "memory": {
            "key": "picked_enemy"
          }
        },
        "lifetime": "duration",
        "duration": "end_of_phase",
        "rule": "blank_text_box"
      }
    }
  ]
}
```

### 01571 Grotesque Statue · `reaction` · ST.3 WOULD

**EN**

> Uses (4 charges). If Grotesque Statue has no charges, discard it.
> [reaction] When you would reveal a chaos token, spend 1 charge: Reveal 2 chaos tokens instead of 1. Choose 1 of those tokens to resolve, and ignore the other.

```json
{
  "card_code": "01571",
  "ability_id": "01571:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.chaos.reveal",
    "slot": "simultaneous",
    "timing_word": "would"
  },
  "condition": {
    "performing_is": "controller"
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 1,
        "from": "source",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "reveal_chaos_token",
          "sequence": "current"
        },
        "body": [
          {
            "flow": {
              "flow_id": "seq.chaos.reveal",
              "env": {
                "amount": 2,
                "pick_resolve": 1,
                "ignore_rest": true
              }
            }
          }
        ]
      }
    }
  ]
}
```

**`keyword:uses`**

```json
{
  "card_code": "01571",
  "ability_id": "01571:keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_class": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "charge",
        "amount": 4,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```


**`constant:discard_if_empty`**

```json
{
  "card_code": "01571",
  "ability_id": "01571:constant:discard_if_empty",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "discard_if_zero_token",
        "token": "charge"
      }
    }
  ]
}
```


### 01574 Baseball Bat · `action` · Fight

**EN**

> [action]: <b>Fight.</b> You get +2 [combat] for this attack. This attack deals +1 damage. If a [skull] or [auto_fail] symbol is revealed during this attack, discard Baseball Bat after the attack resolves.

```json
{
  "card_code": "01574",
  "ability_id": "01574:action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "picked_enemy",
        "from": {
          "each_in": {
            "entity": "enemy",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "test_kind": "attack",
          "investigator": "controller",
          "enemy": {
            "memory": {
              "key": "picked_enemy"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "stat": "skill_combat",
                  "op": "add",
                  "value": 2
                }
              },
              {
                "register": {
                  "bearer": "controller",
                  "lifetime": "duration",
                  "duration": "this_skill_test",
                  "plan_kind": "attack_damage",
                  "op": "add",
                  "value": 1,
                  "apply_mode": "consume_choose_one_leg"
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "memory": {
                            "key": "picked_enemy"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          },
          {
            "at": "before_st_8",
            "body": [
              {
                "if": {
                  "pred": {
                    "any": [
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "skull"
                          }
                        ]
                      },
                      {
                        "includes": [
                          {
                            "step": "revealed_symbols"
                          },
                          {
                            "lit": "auto_fail"
                          }
                        ]
                      }
                    ]
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discard_card",
                      "env": {
                        "card": "source",
                        "destination": {
                          "each_in": {
                            "entity": "region",
                            "zones": [
                              "investigator_discard"
                            ],
                            "host": {
                              "each_in": {
                                "entity": "investigator",
                                "owns": {
                                  "ref": "source"
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01585 Will to Survive · `play` · Fast

**EN**

> Fast. Play only during your turn.
> Until the end of your turn, do not reveal chaos tokens for any skill tests you perform.

```json
{
  "card_code": "01585",
  "ability_id": "01585:play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "end_of_turn",
        "restriction": "forbid_reveal_chaos_token"
      }
    }
  ]
}
```

### 01596 Amnesia · `revelation`

**EN**

> <b>Revelation</b> - Choose and discard all but 1 card from your hand.

```json
{
  "card_code": "01596",
  "ability_id": "01596:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "card",
                    "in": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "hand"
                        ],
                        "host": {
                          "ref": "controller"
                        }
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
              "select": {
                "bind_key": "discard_cards",
                "quantity": {
                  "exact": {
                    "sub": [
                      {
                        "count": {
                          "set": {
                            "each_in": {
                              "entity": "card",
                              "in": {
                                "each_in": {
                                  "entity": "region",
                                  "zones": [
                                    "hand"
                                  ],
                                  "host": {
                                    "ref": "controller"
                                  }
                                }
                              }
                            }
                          }
                        }
                      },
                      {
                        "lit": 1
                      }
                    ]
                  }
                },
                "from": {
                  "each_in": {
                    "entity": "card",
                    "in": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "hand"
                        ],
                        "host": {
                          "ref": "controller"
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "flow": {
                "flow_id": "seq.effect.discard_card",
                "env": {
                  "from": "hand",
                  "cards": {
                    "memory": {
                      "key": "discard_cards"
                    }
                  },
                  "destination": {
                    "each_in": {
                      "entity": "region",
                      "zones": [
                        "investigator_discard"
                      ],
                      "host": {
                        "ref": "controller"
                      }
                    }
                  }
                }
              }
            }
          ]
        },
        "else": {
          "empty": null
        }
      }
    }
  ]
}
```

### 01598 Haunted · `revelation` + `constant` + `action`

**EN**

> <b>Revelation</b> - Add Haunted to your threat area.
> You get -1 to each of your skills.
> [action][action]: Discard Haunted.

**`revelation:0`**

```json
{
  "card_code": "01598",
  "ability_id": "01598:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}
```

**`constant:0`**

```json
{
  "card_code": "01598",
  "ability_id": "01598:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "stat": "all_skills",
        "op": "sub",
        "value": 1
      }
    }
  ]
}
```

**`action:0`**

```json
{
  "card_code": "01598",
  "ability_id": "01598:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01599 Psychosis · `revelation` + `forced` + `action`

**EN**

> <b>Revelation</b> - Add Psychosis to your threat area.
> <b>Forced</b> - After you take 1 or more horror: Take 1 direct damage.
> [action][action]: Discard Psychosis.

**`revelation:0`**

```json
{
  "card_code": "01599",
  "ability_id": "01599:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01599",
  "ability_id": "01599:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "step": "subjects"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "horror"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "direct": true,
          "target": "controller"
        }
      }
    }
  ]
}
```

**`action:0`**

```json
{
  "card_code": "01599",
  "ability_id": "01599:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01600 Hypochondria · `revelation` + `forced` + `action`

**EN**

> <b>Revelation</b> - Add Hypochondria to your threat area.
> <b>Forced</b> - After you take 1 or more damage: Take 1 direct horror.
> [action][action]: Discard Hypochondria.

**`revelation:0`**

```json
{
  "card_code": "01600",
  "ability_id": "01600:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01600",
  "ability_id": "01600:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "step": "subjects"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "damage"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "direct": true,
          "target": "controller"
        }
      }
    }
  ]
}
```

**`action:0`**

```json
{
  "card_code": "01600",
  "ability_id": "01600:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "each_in": {
                  "entity": "investigator",
                  "owns": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01603 Stubborn Detective · `constant`

> **关键词挂载**：Hunter · Prey: Bearer only

**EN**

> <b>Prey</b> - Bearer only.
> Hunter.
> While Stubborn Detective is at your location, treat your investigator as if his or her printed text box were blank (except for [[Traits]]).

```json
{
  "card_code": "01603",
  "ability_id": "01603:constant:0",
  "ability_kind": "constant",
  "condition": {
    "eq": [
      {
        "each_in": {
          "entity": "location",
          "at": {
            "ref": "source"
          }
        }
      },
      {
        "each_in": {
          "entity": "location",
          "at": {
            "ref": "controller"
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "rule": "blank_text_box"
      }
    }
  ]
}
```

### 01508 Daisy's Tote Bag · grant

**EN**

> Daisy Walker deck only.
> You have 2 additional hand slots, which can only be used to hold [[Tome]] assets.

> 额外 Tome 手部槽位 = Grant mount（同 Charisma / Relic Hunter）；**无** AbilitySpecIr。


## R12 · 原文 + 短 IR（剩余全部遭遇卡 · 38 IR + 3 冒险参考卡 grant · 全盒 100% 清零）

### 01117 Lita Chantler · `constant` + `reaction` · story asset

**EN**

> While you control Lita Chantler, she gains:
> "Each investigator at your location gets +1 [combat].
> [reaction] When an investigator at your location successfully attacks a [[Monster]] enemy: That investigator deals +1 damage."

**`constant:0`**

```json
{
  "card_code": "01117",
  "ability_id": "01117:constant:0",
  "ability_kind": "constant",
  "condition": {
    "cmp": {
      "left": {
        "count": {
          "set": {
            "each_in": {
              "entity": "investigator",
              "controls": {
                "ref": "source"
              }
            }
          }
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "each_in": {
                "entity": "location",
                "at": {
                  "ref": "source"
                }
              }
            }
          }
        },
        "lifetime": "while_in_play",
        "stat": "skill_combat",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`reaction:0`**

```json
{
  "card_code": "01117",
  "ability_id": "01117:reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "cmp": {
          "left": {
            "count": {
              "set": {
                "each_in": {
                  "entity": "investigator",
                  "controls": {
                    "ref": "source"
                  }
                }
              }
            }
          },
          "op": "ge",
          "right": {
            "lit": 1
          }
        }
      },
      {
        "success": true
      },
      {
        "test_kind": "attack"
      },
      {
        "eq": [
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "performing"
              }
            }
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "source"
              }
            }
          }
        ]
      },
      {
        "includes": [
          {
            "proj": {
              "of": {
                "step": "enemy"
              },
              "field": "traits"
            }
          },
          {
            "lit": "Monster"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "plan_kind": "attack_damage",
        "op": "add",
        "value": 1,
        "apply_mode": "consume_choose_one_leg"
      }
    }
  ]
}
```

### 01132 Easttown · `constant`

**EN**

> While you are in Easttown, reduce the cost of each [[Ally]] asset you play by 2.

```json
{
  "card_code": "01132",
  "ability_id": "01132:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": {
          "each_in": {
            "entity": "investigator",
            "at": {
              "ref": "source"
            }
          }
        },
        "lifetime": "while_in_play",
        "rule": "play_path",
        "mode": "override",
        "card_type": "asset",
        "trait": "Ally",
        "cost_delta": -2
      }
    }
  ]
}
```

### 01152 Arkham Woods · `constant` · willpower

**EN**

> This location is investigated using [willpower] instead of the skill indicated by the investigation attempt.

```json
{
  "card_code": "01152",
  "ability_id": "01152:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "override_investigation_skill",
        "skill": "willpower"
      }
    }
  ]
}
```

### 01153 Arkham Woods · `constant` · agility

**EN**

> This location is investigated using [agility] instead of the skill indicated by the investigation attempt.

```json
{
  "card_code": "01153",
  "ability_id": "01153:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "override_investigation_skill",
        "skill": "agility"
      }
    }
  ]
}
```

### 01154 Arkham Woods · `constant` · combat

**EN**

> This location is investigated using [combat] instead of the skill indicated by the investigation attempt.

```json
{
  "card_code": "01154",
  "ability_id": "01154:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "override_investigation_skill",
        "skill": "combat"
      }
    }
  ]
}
```

### 01156 Ritual Site · `forced`

**EN**

> <b>Forced</b> - At the end of the round, if there are fewer than 2 clues per investigator on Ritual Site: Add clues to it until it has 2 clues per investigator on it.

```json
{
  "card_code": "01156",
  "ability_id": "01156:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.round",
    "step": "round_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "cmp": {
      "left": {
        "char": {
          "of": {
            "ref": "source"
          },
          "name": "clues"
        }
      },
      "op": "lt",
      "right": {
        "mul": [
          {
            "count": {
              "set": "investigators_in_game"
            }
          },
          {
            "lit": 2
          }
        ]
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "clue",
        "amount": {
          "sub": [
            {
              "mul": [
                {
                  "count": {
                    "set": "investigators_in_game"
                  }
                },
                {
                  "lit": 2
                }
              ]
            },
            {
              "char": {
                "of": {
                  "ref": "source"
                },
                "name": "clues"
              }
            }
          ]
        },
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```

### 01158 Umôrdhoth's Wrath · `revelation` · `in_st_7_batch` 失败支 repeat fail_by

**EN**

> <b>Revelation</b> - Test [willpower] (5). For each point you fail by, you must either (choose one): Choose and discard a card from your hand, or take 1 damage and 1 horror.

```json
{
  "card_code": "01158",
  "ability_id": "01158:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 5,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "repeat": {
                      "times": {
                        "step": "fail_by"
                      },
                      "body": [
                        {
                          "if": {
                            "pred": {
                              "cmp": {
                                "left": {
                                  "count": {
                                    "set": {
                                      "each_in": {
                                        "entity": "card",
                                        "in": {
                                          "each_in": {
                                            "entity": "region",
                                            "zones": [
                                              "hand"
                                            ],
                                            "host": {
                                              "ref": "triggerer"
                                            }
                                          }
                                        }
                                      }
                                    }
                                  }
                                },
                                "op": "ge",
                                "right": {
                                  "lit": 1
                                }
                              }
                            },
                            "then": {
                              "seq": [
                                {
                                  "select": {
                                    "bind_key": "wrath_choice",
                                    "options": [
                                      "discard_card",
                                      "damage_and_horror"
                                    ]
                                  }
                                },
                                {
                                  "if": {
                                    "pred": {
                                      "eq": [
                                        {
                                          "memory": {
                                            "key": "wrath_choice"
                                          }
                                        },
                                        {
                                          "lit": "discard_card"
                                        }
                                      ]
                                    },
                                    "then": {
                                      "seq": [
                                        {
                                          "select": {
                                            "bind_key": "picked_card",
                                            "from": {
                                              "each_in": {
                                                "entity": "card",
                                                "in": {
                                                  "each_in": {
                                                    "entity": "region",
                                                    "zones": [
                                                      "hand"
                                                    ],
                                                    "host": {
                                                      "ref": "triggerer"
                                                    }
                                                  }
                                                }
                                              }
                                            }
                                          }
                                        },
                                        {
                                          "flow": {
                                            "flow_id": "seq.effect.discard_card",
                                            "env": {
                                              "card": {
                                                "memory": {
                                                  "key": "picked_card"
                                                }
                                              },
                                              "destination": {
                                                "each_in": {
                                                  "entity": "region",
                                                  "zones": [
                                                    "investigator_discard"
                                                  ],
                                                  "host": {
                                                    "ref": "triggerer"
                                                  }
                                                }
                                              }
                                            }
                                          }
                                        }
                                      ]
                                    },
                                    "else": {
                                      "and": {
                                        "left": {
                                          "flow": {
                                            "flow_id": "seq.effect.deal",
                                            "env": {
                                              "kind": "damage",
                                              "amount": 1,
                                              "target": "triggerer"
                                            }
                                          }
                                        },
                                        "right": {
                                          "flow": {
                                            "flow_id": "seq.effect.deal",
                                            "env": {
                                              "kind": "horror",
                                              "amount": 1,
                                              "target": "triggerer"
                                            }
                                          }
                                        }
                                      }
                                    }
                                  }
                                }
                              ]
                            },
                            "else": {
                              "and": {
                                "left": {
                                  "flow": {
                                    "flow_id": "seq.effect.deal",
                                    "env": {
                                      "kind": "damage",
                                      "amount": 1,
                                      "target": "triggerer"
                                    }
                                  }
                                },
                                "right": {
                                  "flow": {
                                    "flow_id": "seq.effect.deal",
                                    "env": {
                                      "kind": "horror",
                                      "amount": 1,
                                      "target": "triggerer"
                                    }
                                  }
                                }
                              }
                            }
                          }
                        }
                      ]
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01164 Frozen in Fear · `revelation` + `constant` + `forced`

**EN**

> <b>Revelation</b> - Put Frozen in Fear into play in your threat area.
> The first time you perform one of the following actions (move, fight, or evade) each round, it costs 1 additional action.
> <b>Forced</b> - At the end of your turn: Test [willpower] (3). If you succeed, discard Frozen in Fear.

**`revelation:0`**

```json
{
  "card_code": "01164",
  "ability_id": "01164:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "triggerer"
            }
          }
        }
      }
    }
  ]
}
```

**`constant:0`**

```json
{
  "card_code": "01164",
  "ability_id": "01164:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "triggerer",
        "lifetime": "while_in_play",
        "rule": "first_action_extra_cost",
        "actions": [
          "move",
          "fight",
          "evade"
        ],
        "extra_actions": 1
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01164",
  "ability_id": "01164:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "turn_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "eq": [
      {
        "ref": "triggerer"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discard_card",
                      "env": {
                        "card": "source",
                        "destination": "encounter_discard"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01165 Dissonant Voices · `revelation` + `constant` + `forced`

**EN**

> <b>Revelation</b> - Put Dissonant Voices into play in your threat area.
> You cannot play assets or events.
> <b>Forced</b> - At the end of the round: Discard Dissonant Voices.

**`revelation:0`**

```json
{
  "card_code": "01165",
  "ability_id": "01165:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "triggerer"
            }
          }
        }
      }
    }
  ]
}
```

**`constant:0`**

```json
{
  "card_code": "01165",
  "ability_id": "01165:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "triggerer",
        "lifetime": "while_in_play",
        "restriction": "forbid_play_asset_or_event"
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01165",
  "ability_id": "01165:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.round",
    "step": "round_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": "encounter_discard"
        }
      }
    }
  ]
}
```

### 01167 Crypt Chill · `revelation`

**EN**

> <b>Revelation</b> - Test [willpower] (4). If you fail, choose and discard 1 asset you control (if you cannot, take 2 damage instead).

```json
{
  "card_code": "01167",
  "ability_id": "01167:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 4,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "if": {
                      "pred": {
                        "cmp": {
                          "left": {
                            "count": {
                              "set": {
                                "each_in": {
                                  "entity": "card",
                                  "card_types": [
                                    "asset"
                                  ],
                                  "zones": [
                                    "play"
                                  ],
                                  "controlled_by": {
                                    "ref": "triggerer"
                                  }
                                }
                              }
                            }
                          },
                          "op": "ge",
                          "right": {
                            "lit": 1
                          }
                        }
                      },
                      "then": {
                        "seq": [
                          {
                            "select": {
                              "bind_key": "picked_asset",
                              "from": {
                                "each_in": {
                                  "entity": "card",
                                  "card_types": [
                                    "asset"
                                  ],
                                  "zones": [
                                    "play"
                                  ],
                                  "controlled_by": {
                                    "ref": "triggerer"
                                  }
                                }
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.discard_card",
                              "env": {
                                "card": {
                                  "memory": {
                                    "key": "picked_asset"
                                  }
                                },
                                "destination": {
                                  "each_in": {
                                    "entity": "region",
                                    "zones": [
                                      "investigator_discard"
                                    ],
                                    "host": {
                                      "each_in": {
                                        "entity": "investigator",
                                        "owns": {
                                          "memory": {
                                            "key": "picked_asset"
                                          }
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 2,
                            "target": "triggerer"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01168 Obscuring Fog · `revelation` + `constant` + `forced`

**EN**

> <b>Revelation</b> - Attach to your location. Limit 1 per location.
> Attached location gets +2 shroud.
> <b>Forced</b> - After attached location is successfully investigated: Discard Obscuring Fog.

**`revelation:0`**

```json
{
  "card_code": "01168",
  "ability_id": "01168:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.attach",
        "env": {
          "card": "source",
          "target": {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "triggerer"
              }
            }
          },
          "limit_per_location": 1
        }
      }
    }
  ]
}
```

**`constant:0`**

```json
{
  "card_code": "01168",
  "ability_id": "01168:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": {
          "each_in": {
            "entity": "location",
            "at": {
              "ref": "source"
            }
          }
        },
        "lifetime": "while_in_play",
        "stat": "shroud",
        "op": "add",
        "value": 2
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01168",
  "ability_id": "01168:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "determine_success",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      },
      {
        "eq": [
          {
            "step": "location"
          },
          {
            "each_in": {
              "entity": "location",
              "at": {
                "ref": "source"
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "source",
          "destination": "encounter_discard"
        }
      }
    }
  ]
}
```

### 01171 Mysterious Chanting · `revelation`

**EN**

> <b>Revelation</b> - Place 2 doom on the nearest [[Cultist]] enemy. If there are no [[Cultist]] enemies in play, search the encounter deck and discard pile for a [[Cultist]] enemy and draw it. Shuffle the encounter deck.

```json
{
  "card_code": "01171",
  "ability_id": "01171:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Cultist"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "select": {
                "bind_key": "nearest_cultist",
                "from": {
                  "each_in": {
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Cultist"
                    ],
                    "nearest_by_path_from": {
                      "each_in": {
                        "entity": "location",
                        "at": {
                          "ref": "triggerer"
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "transfer_marker": {
                "kind": "doom",
                "amount": 2,
                "from": "$supply",
                "to": {
                  "memory": {
                    "key": "nearest_cultist"
                  }
                }
              }
            }
          ]
        },
        "else": {
          "seq": [
            {
              "flow": {
                "flow_id": "seq.effect.search",
                "env": {
                  "investigator": "triggerer",
                  "deck": {
                    "set_union": [
                      "encounter_deck",
                      "encounter_discard"
                    ]
                  },
                  "trait": "Cultist",
                  "pick": 1,
                  "outcome": "draw"
                }
              }
            },
            {
              "flow": {
                "flow_id": "seq.effect.shuffle",
                "env": {
                  "region": "encounter_deck"
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

### 01173 On Wings of Darkness · `revelation` · **Then** + **And**

**EN**

> <b>Revelation</b> - Test [agility] (4). If you fail, take 1 damage and 1 horror. Then, disengage from each non-[[Nightgaunt]] enemy engaged with you and move to a [[Central]] location.

```json
{
  "card_code": "01173",
  "ability_id": "01173:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "difficulty": 4,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "then": {
                      "before": {
                        "and": {
                          "left": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 1,
                                "target": "triggerer"
                              }
                            }
                          },
                          "right": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "horror",
                                "amount": 1,
                                "target": "triggerer"
                              }
                            }
                          }
                        }
                      },
                      "then": {
                        "and": {
                          "left": {
                            "unregister": {
                              "stat": "engagement",
                              "lifetime": "while_engaged",
                              "investigator": "triggerer",
                              "scope": "all_engaged"
                            }
                          },
                          "right": {
                            "group": [
                              {
                                "select": {
                                  "bind_key": "picked_location",
                                  "from": {
                                    "each_in": {
                                      "entity": "location",
                                      "traits": [
                                        "Central"
                                      ]
                                    }
                                  }
                                }
                              },
                              {
                                "flow": {
                                  "flow_id": "seq.effect.move",
                                  "env": {
                                    "move_kind": "move_to",
                                    "subject_kind": "investigator",
                                    "subject": "triggerer",
                                    "destination": {
                                      "memory": {
                                        "key": "picked_location"
                                      }
                                    }
                                  }
                                }
                              }
                            ]
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01174 Locked Door · `revelation` + `constant` + `action`

**EN**

> <b>Revelation</b> - Attach to the location with the most clues, and without a Locked Door attached.
> The attached location cannot be investigated.
> [action]: Test [combat] (4) to break down the door or [agility] (4) to pick the locks. If you succeed, discard Locked Door.

**`revelation:0`**

```json
{
  "card_code": "01174",
  "ability_id": "01174:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "target_loc",
        "from": {
          "extrema": {
            "over": {
              "filter_where": {
                "over": {
                  "each_in": {
                    "entity": "location"
                  }
                },
                "bind": "it",
                "pred": {
                  "eq": [
                    {
                      "count": {
                        "set": {
                          "each_in": {
                            "entity": "card",
                            "card_code": "01174",
                            "attached_to": {
                              "var": "it"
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
              }
            },
            "bind": "it",
            "order": "max",
            "by": {
              "char": {
                "of": {
                  "var": "it"
                },
                "name": "clues"
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.attach",
        "env": {
          "card": "source",
          "target": {
            "memory": {
              "key": "target_loc"
            }
          }
        }
      }
    }
  ]
}
```

**`constant:0`**

```json
{
  "card_code": "01174",
  "ability_id": "01174:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": {
          "each_in": {
            "entity": "location",
            "at": {
              "ref": "source"
            }
          }
        },
        "lifetime": "while_in_play",
        "restriction": "forbid_investigate"
      }
    }
  ]
}
```

**`action:0`**

```json
{
  "card_code": "01174",
  "ability_id": "01174:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "door_skill",
        "options": [
          "combat",
          "agility"
        ]
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": {
            "memory": {
              "key": "door_skill"
            }
          },
          "difficulty": 4,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discard_card",
                      "env": {
                        "card": "source",
                        "destination": "encounter_discard"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01176 The Yellow Sign · `revelation` · **And**

**EN**

> <b>Revelation</b> - Test [willpower] (4). If you fail, take 2 horror and search your deck for a [[Madness]] weakness. Draw that card and shuffle your deck.

```json
{
  "card_code": "01176",
  "ability_id": "01176:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 4,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "and": {
                      "left": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "horror",
                            "amount": 2,
                            "target": "triggerer"
                          }
                        }
                      },
                      "right": {
                        "group": [
                          {
                            "flow": {
                              "flow_id": "seq.effect.search",
                              "env": {
                                "investigator": "triggerer",
                                "deck": {
                                  "each_in": {
                                    "entity": "region",
                                    "zones": [
                                      "investigator_deck"
                                    ],
                                    "host": {
                                      "ref": "triggerer"
                                    }
                                  }
                                },
                                "trait": "Madness",
                                "weakness": true,
                                "pick": 1,
                                "outcome": "draw"
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.shuffle",
                              "env": {
                                "region": {
                                  "each_in": {
                                    "entity": "region",
                                    "zones": [
                                      "investigator_deck"
                                    ],
                                    "host": {
                                      "ref": "triggerer"
                                    }
                                  }
                                }
                              }
                            }
                          }
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01178 Offer of Power · `revelation` · **And** + **Then**

> **关键词挂载**：Peril

**EN**

> Peril.
> <b>Revelation</b> - You must either (choose one): draw 2 cards and place 2 doom on the current agenda (this effect can cause the current agenda to advance), or take 2 horror.

```json
{
  "card_code": "01178",
  "ability_id": "01178:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "power_choice",
        "options": [
          "draw_and_doom",
          "take_horror"
        ]
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "memory": {
                "key": "power_choice"
              }
            },
            {
              "lit": "draw_and_doom"
            }
          ]
        },
        "then": {
          "then": {
            "before": {
              "and": {
                "left": {
                  "flow": {
                    "flow_id": "seq.draw",
                    "env": {
                      "amount": 2,
                      "investigator": "triggerer"
                    }
                  }
                },
                "right": {
                  "transfer_marker": {
                    "kind": "doom",
                    "amount": 2,
                    "from": "$supply",
                    "to": "current_agenda"
                  }
                }
              }
            },
            "then": {
              "flow": {
                "flow_id": "seq.advance",
                "env": {}
              }
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 2,
              "target": "triggerer"
            }
          }
        }
      }
    }
  ]
}
```

### 01182 Dreams of R'lyeh · `revelation` + `constant` + `action`

**EN**

> <b>Revelation</b> - Put Dreams of R'lyeh into play in your threat area.
> You get -1 [willpower] and -1 sanity.
> [action]: Test [willpower] (3). If you succeed, Discard Dreams of R'lyeh.

**`revelation:0`**

```json
{
  "card_code": "01182",
  "ability_id": "01182:revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": {
          "each_in": {
            "entity": "region",
            "zones": [
              "threat_area"
            ],
            "host": {
              "ref": "triggerer"
            }
          }
        }
      }
    }
  ]
}
```

**`constant:0`**

```json
{
  "card_code": "01182",
  "ability_id": "01182:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "triggerer",
        "lifetime": "while_in_play",
        "stat": "skill_willpower",
        "op": "sub",
        "value": 1
      }
    },
    {
      "register": {
        "bearer": "triggerer",
        "lifetime": "while_in_play",
        "stat": "sanity",
        "op": "sub",
        "value": 1
      }
    }
  ]
}
```

**`action:0`**

```json
{
  "card_code": "01182",
  "ability_id": "01182:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discard_card",
                      "env": {
                        "card": "source",
                        "destination": "encounter_discard"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01121b The Masked Hunter · `instruction` + `constant`

> **指令**：Hunter · Prey: Most clues · Spawn – Engaged with Prey。`spawn:0` 挂改道，落到猎物威胁区

**EN**

> <b>Spawn</b> - Engaged with Prey.
> <b>Prey</b> - Most clues.
> Hunter.
> The Masked Hunter gets +2 health per investigator.
> While you are engaged with The Masked Hunter, you cannot discover or spend clues.

```json
{
  "card_code": "01121b",
  "ability_id": "01121b:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_prey",
        "val": {
          "each_in": {
            "entity": "investigator",
            "printed_prey": {
              "of": {
                "ref": "source"
              }
            }
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_engaged_with_prey",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_prey": {
          "memory": {
            "key": "spawn_prey"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01121b",
  "ability_id": "01121b:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "restriction": "forbid_engaged_clues"
      }
    }
  ]
}
```

### 01138 Herman Collins · `instruction` + `action` · Parley

> **指令**：Spawn – Graveyard。`spawn:0` 挂改道，合法地点 `01133`

**EN**

> <b>Spawn</b> - Graveyard.
> [action] Choose and discard 4 cards from your hand: <b>Parley.</b> Add Herman Collins to the victory display.

```json
{
  "card_code": "01138",
  "ability_id": "01138:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "each_in": {
            "entity": "location",
            "card_code": "01133",
            "revealed": true
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01138",
  "ability_id": "01138:action:0",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "select": {
        "bind_key": "discard_cards",
        "quantity": {
          "exact": {
            "lit": 4
          }
        },
        "from": {
          "each_in": {
            "entity": "card",
            "in": {
              "each_in": {
                "entity": "region",
                "zones": [
                  "hand"
                ],
                "host": {
                  "ref": "triggerer"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "from": "hand",
          "cards": {
            "memory": {
              "key": "discard_cards"
            }
          },
          "destination": {
            "each_in": {
              "entity": "region",
              "zones": [
                "investigator_discard"
              ],
              "host": {
                "ref": "triggerer"
              }
            }
          }
        }
      }
    }
  ],
  "effects": [
    {
      "move_card": {
        "card": "source",
        "to": "victory_display"
      }
    }
  ]
}
```

### 01157 Umôrdhoth · `forced` + `action`

> **关键词挂载**：Hunter · Massive

**EN**

> Hunter. Massive.
> Umôrdhoth gets +4 health per investigator.
> <b>Forced</b> - At the end of each investigator's turn: Ready Umôrdhoth.
> [action] If you control Lita Chantler: "It's only after her!" You throw Lita to Umôrdhoth in order to spare your lives. <b>(→R3)</b>

**`forced:0`**

```json
{
  "card_code": "01157",
  "ability_id": "01157:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.investigation",
    "step": "turn_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.ready",
        "env": {
          "card": "source"
        }
      }
    }
  ]
}
```

**`action:0`**

```json
{
  "card_code": "01157",
  "ability_id": "01157:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "cmp": {
      "left": {
        "count": {
          "set": {
            "each_in": {
              "entity": "card",
              "card_code": "01117",
              "zones": [
                "play"
              ],
              "controlled_by": {
                "ref": "triggerer"
              }
            }
          }
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": "R3"
        }
      }
    }
  ]
}
```

### 01170 Wizard of the Order · `instruction` + `forced`

> **关键词挂载**：Retaliate。**指令**：Spawn – Any empty location。`spawn:0` 挂改道，合法地点为任一空地点

**EN**

> <b>Spawn</b> - Any empty location.
> Retaliate.
> <b>Forced</b> - At the end of the mythos phase: Place 1 doom on Wizard of the Order.

```json
{
  "card_code": "01170",
  "ability_id": "01170:spawn:0",
  "ability_kind": "instruction",
  "hook": {
    "flow_id": "seq.encounter.spawn",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "spawn_legal",
        "val": {
          "filter_where": {
            "over": {
              "each_in": {
                "entity": "location"
              }
            },
            "bind": "it",
            "pred": {
              "all": [
                {
                  "eq": [
                    {
                      "proj": {
                        "of": {
                          "var": "it"
                        },
                        "field": "revealed"
                      }
                    },
                    {
                      "lit": true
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
                              "var": "it"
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
            }
          }
        }
      }
    },
    {
      "register": {
        "divert": "spawn_at",
        "lifetime": "while_in_play",
        "bearer": "source",
        "spawn_legal": {
          "memory": {
            "key": "spawn_legal"
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01170",
  "ability_id": "01170:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.mythos",
    "step": "phase_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "transfer_marker": {
        "kind": "doom",
        "amount": 1,
        "from": "$supply",
        "to": "source"
      }
    }
  ]
}
```

### 01172 Hunting Nightgaunt · `constant`

> **关键词挂载**：Hunter

**EN**

> Hunter.
> While attempting to evade Hunting Nightgaunt, double the negative modifier of each revealed chaos token.

```json
{
  "card_code": "01172",
  "ability_id": "01172:constant:0",
  "ability_kind": "constant",
  "condition": {
    "test_kind": "evasion_attempt"
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "rule": "double_negative_chaos_modifiers"
      }
    }
  ]
}
```

### 01175 Screeching Byakhee · `constant`

> **关键词挂载**：Hunter · Prey: Lowest remaining sanity

**EN**

> <b>Prey</b> - Lowest remaining sanity.
> Hunter.
> While engaged with an investigator with remaining sanity 4 or fewer, Screeching Byakhee gets +1 fight and +1 evade.

```json
{
  "card_code": "01175",
  "ability_id": "01175:constant:0",
  "ability_kind": "constant",
  "condition": {
    "cmp": {
      "left": {
        "count": {
          "set": {
            "filter_where": {
              "over": {
                "each_in": {
                  "entity": "investigator",
                  "engaged_with": {
                    "ref": "source"
                  }
                }
              },
              "bind": "it",
              "pred": {
                "cmp": {
                  "left": {
                    "char": {
                      "of": {
                        "var": "it"
                      },
                      "name": "remaining_sanity"
                    }
                  },
                  "op": "le",
                  "right": {
                    "lit": 4
                  }
                }
              }
            }
          }
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "stat": "enemy_fight",
        "op": "add",
        "value": 1
      }
    },
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_play",
        "stat": "enemy_evade",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

### 01177 Yithian Observer · `forced`

> **关键词挂载**：Prey: Fewest cards in hand

**EN**

> <b>Prey</b> - Fewest cards in hand.
> <b>Forced</b> - When Yithian Observer attacks you: Discard 1 card at random from your hand. If you cannot, Yithian Observer deals +1 damage and +1 horror for this attack.

```json
{
  "card_code": "01177",
  "ability_id": "01177:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "card",
                    "in": {
                      "each_in": {
                        "entity": "region",
                        "zones": [
                          "hand"
                        ],
                        "host": {
                          "step": "target"
                        }
                      }
                    }
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.discard_card",
            "env": {
              "from": "hand",
              "investigator": {
                "step": "target"
              },
              "amount": 1,
              "random": true,
              "destination": {
                "each_in": {
                  "entity": "region",
                  "zones": [
                    "investigator_discard"
                  ],
                  "host": {
                    "step": "target"
                  }
                }
              }
            }
          }
        },
        "else": {
          "and": {
            "left": {
              "register": {
                "bearer": "source",
                "lifetime": "duration",
                "duration": "this_attack",
                "plan_kind": "attack_damage",
                "op": "add",
                "value": 1
              }
            },
            "right": {
              "register": {
                "bearer": "source",
                "lifetime": "duration",
                "duration": "this_attack",
                "plan_kind": "attack_horror",
                "op": "add",
                "value": 1
              }
            }
          }
        }
      }
    }
  ]
}
```

### 01179 Relentless Dark Young · `forced`

> **关键词挂载**：Prey: Lowest [agility]

**EN**

> <b>Prey</b> - Lowest [agility].
> <b>Forced</b> - At the end of the round: Heal 2 damage from Relentless Dark Young.

```json
{
  "card_code": "01179",
  "ability_id": "01179:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.round",
    "step": "round_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "damage",
          "amount": 2,
          "target": "source"
        }
      }
    }
  ]
}
```

### 01105 What's Going On?! · `forced` · agenda advance

**EN**

> The lead investigator must decide (choose one): Either each investigator discards 1 card at random from his or her hand, or the lead investigator takes 2 horror.

```json
{
  "card_code": "01105",
  "ability_id": "01105:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "agenda_choice",
        "options": [
          "all_discard_random",
          "lead_horror_2"
        ]
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "memory": {
                "key": "agenda_choice"
              }
            },
            {
              "lit": "all_discard_random"
            }
          ]
        },
        "then": {
          "repeat": {
            "over": {
              "each_in": {
                "entity": "investigator"
              }
            },
            "bind_key": "target_inv",
            "body": [
              {
                "if": {
                  "pred": {
                    "cmp": {
                      "left": {
                        "count": {
                          "set": {
                            "each_in": {
                              "entity": "card",
                              "in": {
                                "each_in": {
                                  "entity": "region",
                                  "zones": [
                                    "hand"
                                  ],
                                  "host": {
                                    "memory": {
                                      "key": "target_inv"
                                    }
                                  }
                                }
                              }
                            }
                          }
                        }
                      },
                      "op": "ge",
                      "right": {
                        "lit": 1
                      }
                    }
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discard_card",
                      "env": {
                        "from": "hand",
                        "investigator": {
                          "memory": {
                            "key": "target_inv"
                          }
                        },
                        "amount": 1,
                        "random": true,
                        "destination": {
                          "each_in": {
                            "entity": "region",
                            "zones": [
                              "investigator_discard"
                            ],
                            "host": {
                              "memory": {
                                "key": "target_inv"
                              }
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 2,
              "target": "lead_investigator"
            }
          }
        }
      }
    }
  ]
}
```

### 01106 Rise of the Ghouls · `forced` · agenda advance

**EN**

> Shuffle the encounter discard pile into the encounter deck. Discard cards from the top of the encounter deck until a [[Ghoul]] enemy is discarded. The lead investigator draws that enemy.

```json
{
  "card_code": "01106",
  "ability_id": "01106:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": "encounter_deck",
          "from": "encounter_discard"
        }
      }
    },
    {
      "repeat": {
        "until": {
          "any": [
            {
              "eq": [
                {
                  "count": {
                    "set": "encounter_deck"
                  }
                },
                {
                  "lit": 0
                }
              ]
            },
            {
              "cmp": {
                "left": {
                  "count": {
                    "set": {
                      "each_in": {
                        "entity": "enemy",
                        "zones": [
                          "encounter_discard"
                        ],
                        "traits": [
                          "Ghoul"
                        ]
                      }
                    }
                  }
                },
                "op": "ge",
                "right": {
                  "lit": 1
                }
              }
            }
          ]
        },
        "body": [
          {
            "flow": {
              "flow_id": "seq.effect.discard_card",
              "env": {
                "card": {
                  "top_card": "encounter_deck"
                },
                "destination": "encounter_discard"
              }
            }
          }
        ]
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
                    "entity": "enemy",
                    "zones": [
                      "encounter_discard"
                    ],
                    "traits": [
                      "Ghoul"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "query": {
                "bind_key": "drawn_ghoul",
                "val": {
                  "each_in": {
                    "entity": "enemy",
                    "zones": [
                      "encounter_discard"
                    ],
                    "traits": [
                      "Ghoul"
                    ]
                  }
                }
              }
            },
            {
              "flow": {
                "flow_id": "seq.draw",
                "env": {
                  "step": "resolve_drawn",
                  "card": {
                    "memory": {
                      "key": "drawn_ghoul"
                    }
                  },
                  "investigator": "lead_investigator"
                }
              }
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

### 01107 They're Getting Out! · `forced`×2 + agenda advance

**EN**

> <b>Forced</b> - At the end of the enemy phase: Each unengaged [[Ghoul]] enemy moves 1 location towards the Parlor.
> <b>Forced</b> - At the end of the round: Place 1 doom on this agenda for each [[Ghoul]] enemy in the Hallway or Parlor.
> - If the investigators are at Act 1 or 2, they are trapped inside the house as the ghouls tear them apart. <b>(→R3)</b>
> - If the investigators are at Act 3, they barely escape with their lives, allowing the ghouls to run rampant. Each investigator who has not resigned is defeated and suffers 1 physical trauma.

**`forced:0`**

```json
{
  "card_code": "01107",
  "ability_id": "01107:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy",
    "step": "phase_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "parlor",
        "val": {
          "each_in": {
            "entity": "location",
            "card_code": "01115"
          }
        }
      }
    },
    {
      "repeat": {
        "over": {
          "each_in": {
            "entity": "enemy",
            "engaged": false,
            "traits": [
              "Ghoul"
            ]
          }
        },
        "bind_key": "ghoul",
        "body": [
          {
            "if": {
              "pred": {
                "not": {
                  "eq": [
                    {
                      "each_in": {
                        "entity": "location",
                        "at": {
                          "memory": {
                            "key": "ghoul"
                          }
                        }
                      }
                    },
                    {
                      "memory": {
                        "key": "parlor"
                      }
                    }
                  ]
                }
              },
              "then": {
                "seq": [
                  {
                    "select": {
                      "bind_key": "ghoul_step",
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
                                      "memory": {
                                        "key": "ghoul"
                                      }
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
                                "key": "parlor"
                              }
                            }
                          },
                          "shortest_distance_eq": {
                            "to": {
                              "memory": {
                                "key": "parlor"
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
                                          "memory": {
                                            "key": "ghoul"
                                          }
                                        }
                                      }
                                    },
                                    "to": {
                                      "memory": {
                                        "key": "parlor"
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
                          "memory": {
                            "key": "ghoul"
                          }
                        },
                        "destination": {
                          "memory": {
                            "key": "ghoul_step"
                          }
                        }
                      }
                    }
                  }
                ]
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

**`forced:1`**

```json
{
  "card_code": "01107",
  "ability_id": "01107:forced:1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.round",
    "step": "round_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "ghouls_in_hall_or_parlor",
        "val": {
          "each_in": {
            "entity": "enemy",
            "traits": [
              "Ghoul"
            ],
            "at": {
              "set_union": [
                {
                  "each_in": {
                    "entity": "location",
                    "card_code": "01112"
                  }
                },
                {
                  "each_in": {
                    "entity": "location",
                    "card_code": "01115"
                  }
                }
              ]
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
                  "memory": {
                    "key": "ghouls_in_hall_or_parlor"
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "transfer_marker": {
            "kind": "doom",
            "amount": {
              "count": {
                "set": {
                  "memory": {
                    "key": "ghouls_in_hall_or_parlor"
                  }
                }
              }
            },
            "from": "$supply",
            "to": "source"
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

**`forced:2`**

```json
{
  "card_code": "01107",
  "ability_id": "01107:forced:2",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "any": [
            {
              "eq": [
                {
                  "proj": {
                    "of": {
                      "ref": "current_act"
                    },
                    "field": "card_code"
                  }
                },
                {
                  "lit": "01108"
                }
              ]
            },
            {
              "eq": [
                {
                  "proj": {
                    "of": {
                      "ref": "current_act"
                    },
                    "field": "card_code"
                  }
                },
                {
                  "lit": "01109"
                }
              ]
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.scenario.resolution",
            "env": {
              "resolution": "R3"
            }
          }
        },
        "else": {
          "repeat": {
            "over": {
              "each_in": {
                "entity": "investigator"
              }
            },
            "bind_key": "surviving_inv",
            "body": [
              {
                "and": {
                  "left": {
                    "flow": {
                      "flow_id": "seq.effect.defeat",
                      "env": {
                        "investigator": {
                          "memory": {
                            "key": "surviving_inv"
                          }
                        }
                      }
                    }
                  },
                  "right": {
                    "register": {
                      "lifetime": "while_in_campaign",
                      "bearer": {
                        "memory": {
                          "key": "surviving_inv"
                        }
                      },
                      "stat": "physical_trauma",
                      "op": "add",
                      "value": 1
                    }
                  }
                }
              }
            ]
          }
        }
      }
    }
  ]
}
```

### 01143 Arkham Woods (Agenda 1) · `forced` · agenda advance

**EN**

> Shuffle the encounter discard pile into the encounter deck and discard cards from the top until a [[Monster]] enemy is discarded. Spawn that enemy at the Main Path. Then, place 1 doom on that enemy.

```json
{
  "card_code": "01143",
  "ability_id": "01143:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": "encounter_deck",
          "from": "encounter_discard"
        }
      }
    },
    {
      "repeat": {
        "until": {
          "any": [
            {
              "eq": [
                {
                  "count": {
                    "set": "encounter_deck"
                  }
                },
                {
                  "lit": 0
                }
              ]
            },
            {
              "cmp": {
                "left": {
                  "count": {
                    "set": {
                      "each_in": {
                        "entity": "enemy",
                        "zones": [
                          "encounter_discard"
                        ],
                        "traits": [
                          "Monster"
                        ]
                      }
                    }
                  }
                },
                "op": "ge",
                "right": {
                  "lit": 1
                }
              }
            }
          ]
        },
        "body": [
          {
            "flow": {
              "flow_id": "seq.effect.discard_card",
              "env": {
                "card": {
                  "top_card": "encounter_deck"
                },
                "destination": "encounter_discard"
              }
            }
          }
        ]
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
                    "entity": "enemy",
                    "zones": [
                      "encounter_discard"
                    ],
                    "traits": [
                      "Monster"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "query": {
                "bind_key": "spawned_monster",
                "val": {
                  "each_in": {
                    "entity": "enemy",
                    "zones": [
                      "encounter_discard"
                    ],
                    "traits": [
                      "Monster"
                    ]
                  }
                }
              }
            },
            {
              "then": {
                "before": {
                  "flow": {
                    "flow_id": "seq.encounter.spawn",
                    "env": {
                      "enemy": {
                        "memory": {
                          "key": "spawned_monster"
                        }
                      },
                      "investigator": "lead_investigator",
                      "spawn_at": "01149"
                    }
                  }
                },
                "then": {
                  "transfer_marker": {
                    "kind": "doom",
                    "amount": 1,
                    "from": "$supply",
                    "to": {
                      "memory": {
                        "key": "spawned_monster"
                      }
                    }
                  }
                }
              }
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

### 01144 The Ritual Begins · `constant` + agenda advance

**EN**

> Each enemy gets +1 fight and +1 evade.
> In player order, each investigator must test [willpower] (6). Each investigator who fails must search the collection for a random basic [[Madness]] weakness and add it to his or her hand.

**`constant:0`**

```json
{
  "card_code": "01144",
  "ability_id": "01144:constant:0",
  "ability_kind": "constant",
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": {
          "each_in": {
            "entity": "enemy",
            "zones": [
              "play"
            ]
          }
        },
        "lifetime": "while_in_play",
        "stat": "enemy_fight",
        "op": "add",
        "value": 1
      }
    },
    {
      "register": {
        "bearer": {
          "each_in": {
            "entity": "enemy",
            "zones": [
              "play"
            ]
          }
        },
        "lifetime": "while_in_play",
        "stat": "enemy_evade",
        "op": "add",
        "value": 1
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01144",
  "ability_id": "01144:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 6,
          "investigator": "investigators_in_game"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.search",
                      "env": {
                        "deck": "collection",
                        "trait": "Madness",
                        "weakness": true,
                        "outcome": "add_to_hand"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

### 01145 Vengeance Awaits · `forced` · agenda advance

**EN**

> <b>Forced</b> - When this agenda advances:
> - If the investigators are at Act 1, put the set-aside Ritual Site into play and spawn the set-aside Umôrdhoth there.
> - If the investigators are at Act 2 or 3, discard all enemies at the Ritual Site and spawn the set-aside Umôrdhoth there.
> <b>Revelation</b> - Replace the current Act and Agenda with The Devourer Below. This card is both the current Act and the current Agenda.
> <b>Objective</b> - If Umôrdhoth is defeated, <b>(→R2)</b>

```json
{
  "card_code": "01145",
  "ability_id": "01145:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "set_face": {
        "card": "source",
        "face": "b"
      }
    },
    {
      "register": {
        "bearer": "source",
        "lifetime": "while_in_game",
        "rule": "dual_act_agenda"
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "location",
                    "card_code": "01156",
                    "zones": [
                      "play"
                    ]
                  }
                }
              }
            },
            {
              "lit": 0
            }
          ]
        },
        "then": {
          "move_card": {
            "card": {
              "each_in": {
                "entity": "card",
                "card_code": "01156",
                "zones": [
                  "set_aside"
                ]
              }
            },
            "to": "play"
          }
        },
        "else": {
          "if": {
            "pred": {
              "cmp": {
                "left": {
                  "count": {
                    "set": {
                      "each_in": {
                        "entity": "enemy",
                        "at": {
                          "each_in": {
                            "entity": "location",
                            "card_code": "01156"
                          }
                        }
                      }
                    }
                  }
                },
                "op": "ge",
                "right": {
                  "lit": 1
                }
              }
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.discard_card",
                "env": {
                  "card": {
                    "each_in": {
                      "entity": "enemy",
                      "at": {
                        "each_in": {
                          "entity": "location",
                          "card_code": "01156"
                        }
                      }
                    }
                  },
                  "destination": "encounter_discard"
                }
              }
            },
            "else": {
              "pass": null
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.encounter.spawn",
        "env": {
          "enemy": {
            "each_in": {
              "entity": "card",
              "card_code": "01157",
              "zones": [
                "set_aside"
              ]
            }
          },
          "spawn_at": "01156"
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01145",
  "ability_id": "01145:objective:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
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
              "field": "card_code"
            }
          },
          {
            "lit": "01157"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": "R2"
        }
      }
    }
  ]
}
```

### 01108 Trapped · `forced` · act advance

**EN**

> Put into play the set-aside Hallway, Cellar, Attic, and Parlor.
> Discard each enemy in the Study.
> Place each investigator in the Hallway.
> Remove the Study from the game.

```json
{
  "card_code": "01108",
  "ability_id": "01108:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "query": {
        "bind_key": "house_locations",
        "val": {
          "set_union": [
            {
              "each_in": {
                "entity": "card",
                "card_code": "01112",
                "zones": [
                  "set_aside"
                ]
              }
            },
            {
              "each_in": {
                "entity": "card",
                "card_code": "01113",
                "zones": [
                  "set_aside"
                ]
              }
            },
            {
              "each_in": {
                "entity": "card",
                "card_code": "01114",
                "zones": [
                  "set_aside"
                ]
              }
            },
            {
              "each_in": {
                "entity": "card",
                "card_code": "01115",
                "zones": [
                  "set_aside"
                ]
              }
            }
          ]
        }
      }
    },
    {
      "move_card": {
        "card": {
          "memory": {
            "key": "house_locations"
          }
        },
        "to": "play"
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
                    "entity": "enemy",
                    "at": {
                      "each_in": {
                        "entity": "location",
                        "card_code": "01111"
                      }
                    }
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.discard_card",
            "env": {
              "card": {
                "each_in": {
                  "entity": "enemy",
                  "at": {
                    "each_in": {
                      "entity": "location",
                      "card_code": "01111"
                    }
                  }
                }
              },
              "destination": "encounter_discard"
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.move",
        "env": {
          "move_kind": "move_to",
          "subject_kind": "investigator",
          "subject": {
            "each_in": {
              "entity": "investigator"
            }
          },
          "destination": {
            "each_in": {
              "entity": "location",
              "card_code": "01112"
            }
          }
        }
      }
    },
    {
      "move_card": {
        "card": {
          "each_in": {
            "entity": "location",
            "card_code": "01111"
          }
        },
        "to": "removed_from_game"
      }
    }
  ]
}
```

### 01109 The Barrier · `forced` · act advance

**EN**

> <b>Objective</b> - When the round ends, investigators in the hallway may, as a group, spend the requisite number of clues to advance.
> The barrier blocking passage into the parlor has vanished. Reveal the Parlor.
> Put the set-aside Lita Chantler into play in the Parlor.
> Spawn the set-aside Ghoul Priest in the Hallway.

```json
{
  "card_code": "01109",
  "ability_id": "01109:objective:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.round",
    "step": "round_ends",
    "slot": "simultaneous",
    "timing_word": "at"
  },
  "condition": {
    "cmp": {
      "left": {
        "sum": {
          "over": {
            "each_in": {
              "entity": "investigator",
              "at": {
                "each_in": {
                  "entity": "location",
                  "card_code": "01112"
                }
              }
            }
          },
          "bind": "it",
          "of": {
            "char": {
              "of": {
                "var": "it"
              },
              "name": "clues"
            }
          }
        }
      },
      "op": "ge",
      "right": {
        "mul": [
          {
            "count": {
              "set": "investigators_in_game"
            }
          },
          {
            "lit": 2
          }
        ]
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "advance_choice",
        "options": [
          "advance",
          "skip"
        ]
      }
    },
    {
      "if": {
        "pred": {
          "eq": [
            {
              "memory": {
                "key": "advance_choice"
              }
            },
            {
              "lit": "advance"
            }
          ]
        },
        "then": {
          "seq": [
            {
              "select": {
                "bind_key": "clue_shares",
                "mode": "assign",
                "quantity": {
                  "exact": {
                    "mul": [
                      {
                        "count": {
                          "set": "investigators_in_game"
                        }
                      },
                      {
                        "lit": 2
                      }
                    ]
                  }
                },
                "from": {
                  "each_in": {
                    "entity": "investigator",
                    "at": {
                      "each_in": {
                        "entity": "location",
                        "card_code": "01112"
                      }
                    }
                  }
                }
              }
            },
            {
              "then": {
                "before": {
                  "transfer_marker": {
                    "kind": "clue",
                    "amount": {
                      "memory": {
                        "key": "clue_shares"
                      }
                    },
                    "from": {
                      "memory": {
                        "key": "clue_shares"
                      }
                    },
                    "to": "$supply"
                  }
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.advance",
                    "env": {
                      "card": "source"
                    }
                  }
                }
              }
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01109",
  "ability_id": "01109:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "set_face": {
            "card": {
              "each_in": {
                "entity": "location",
                "card_code": "01115"
              }
            },
            "face": "a"
          }
        },
        "then": {
          "transfer_marker": {
            "kind": "clue",
            "amount": {
              "char": {
                "of": {
                  "each_in": {
                    "entity": "location",
                    "card_code": "01115"
                  }
                },
                "name": "clue_value"
              }
            },
            "from": "$supply",
            "to": {
              "each_in": {
                "entity": "location",
                "card_code": "01115"
              }
            }
          }
        }
      }
    },
    {
      "move_card": {
        "card": {
          "each_in": {
            "entity": "card",
            "card_code": "01117",
            "zones": [
              "set_aside"
            ]
          }
        },
        "to": "play"
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.move",
        "env": {
          "move_kind": "move_to",
          "subject_kind": "attachment",
          "subject": {
            "each_in": {
              "entity": "card",
              "card_code": "01117"
            }
          },
          "destination": {
            "each_in": {
              "entity": "location",
              "card_code": "01115"
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.encounter.spawn",
        "env": {
          "enemy": {
            "each_in": {
              "entity": "card",
              "card_code": "01116",
              "zones": [
                "set_aside"
              ]
            }
          },
          "spawn_at": "01112"
        }
      }
    }
  ]
}
```

### 01110 What Have You Done? · `forced` · act advance

**EN**

> <b>Objective</b> - If the Ghoul Priest is Defeated, advance.
> The lead investigator must decide (choose one):
> - It was never much of a home. Burn it down! <b>(→R1)</b>
> - This hell-pit is my home! No way are we burning it! <b>(→R2)</b>

```json
{
  "card_code": "01110",
  "ability_id": "01110:objective:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "proj": {
          "of": {
            "step": "subject"
          },
          "field": "card_code"
        }
      },
      {
        "lit": "01116"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.advance",
        "env": {
          "card": "source"
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01110",
  "ability_id": "01110:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "select": {
        "bind_key": "res_choice",
        "options": [
          "R1",
          "R2"
        ]
      }
    },
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": {
            "memory": {
              "key": "res_choice"
            }
          }
        }
      }
    }
  ]
}
```

### 01123 Uncovering the Conspiracy · `action` + act advance

**EN**

> [action] The investigators spend 2 clues per investigator, as a group: Draw the top card of the Cultist deck.
> <b>Objective</b> - Find as many unique [[Cultist]] enemies as you can and add them to the victory display. If there are 6 unique [[Cultist]] enemies in the victory display, advance. (Note: Not all 6 of them are in the Cultist deck.)
> <b>(→R1)</b>

**`action:0`**

```json
{
  "card_code": "01123",
  "ability_id": "01123:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "select": {
        "bind_key": "clue_shares",
        "mode": "assign",
        "quantity": {
          "exact": {
            "mul": [
              {
                "count": {
                  "set": "investigators_in_game"
                }
              },
              {
                "lit": 2
              }
            ]
          }
        },
        "from": {
          "each_in": {
            "entity": "investigator",
            "zones": [
              "play"
            ]
          }
        }
      }
    },
    {
      "transfer_marker": {
        "kind": "clue",
        "amount": {
          "memory": {
            "key": "clue_shares"
          }
        },
        "from": {
          "memory": {
            "key": "clue_shares"
          }
        },
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw",
        "env": {
          "amount": 1,
          "investigator": "triggerer",
          "source": "cultist_deck"
        }
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01123",
  "ability_id": "01123:objective:0",
  "ability_kind": "forced",
  "hook": {
    "primitive": "move_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "lit": "victory_display"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "count": {
              "set": {
                "each_in": {
                  "entity": "enemy",
                  "zones": [
                    "victory_display"
                  ],
                  "traits": [
                    "Cultist"
                  ]
                }
              }
            }
          },
          "op": "ge",
          "right": {
            "lit": 6
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.advance",
        "env": {
          "card": "source"
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01123",
  "ability_id": "01123:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": "R1"
        }
      }
    }
  ]
}
```

### 01146 Investigating the Trail · `forced` · act advance

**EN**

> Put the set-aside Ritual Site into play if it is not already in play.
> Search the collection for each enemy recorded in your Campaign Log under "Cultists Who Got Away," and spawn those enemies at the Main Path.

```json
{
  "card_code": "01146",
  "ability_id": "01146:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "eq": [
            {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "location",
                    "card_code": "01156",
                    "zones": [
                      "play"
                    ]
                  }
                }
              }
            },
            {
              "lit": 0
            }
          ]
        },
        "then": {
          "move_card": {
            "card": {
              "each_in": {
                "entity": "card",
                "card_code": "01156",
                "zones": [
                  "set_aside"
                ]
              }
            },
            "to": "play"
          }
        },
        "else": {
          "pass": null
        }
      }
    },
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.effect.search",
            "env": {
              "deck": "collection",
              "campaign_log_key": "cultists_who_got_away",
              "bind_picked": "escaped_cultists"
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.encounter.spawn",
            "env": {
              "enemy": {
                "memory": {
                  "key": "escaped_cultists"
                }
              },
              "spawn_at": "01149"
            }
          }
        }
      }
    }
  ]
}
```

### 01147 Into the Darkness · `forced` · act advance

**EN**

> <b>Objective</b> - If an investigator enters the Ritual Site, advance.
> Shuffle the encounter discard pile into the encounter deck. Discard cards from the top of the encounter deck until 1 enemy is discarded (2 enemies instead if there are 3 or more players in the game). Spawn each discarded enemy at the Ritual Site.

```json
{
  "card_code": "01147",
  "ability_id": "01147:objective:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "each_in": {
              "entity": "location",
              "card_code": "01156"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.advance",
        "env": {
          "card": "source"
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01147",
  "ability_id": "01147:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.shuffle",
        "env": {
          "region": "encounter_deck",
          "from": "encounter_discard"
        }
      }
    },
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": "investigators_in_game"
              }
            },
            "op": "ge",
            "right": {
              "lit": 3
            }
          }
        },
        "then": {
          "query": {
            "bind_key": "enemy_quota",
            "val": {
              "lit": 2
            }
          }
        },
        "else": {
          "query": {
            "bind_key": "enemy_quota",
            "val": {
              "lit": 1
            }
          }
        }
      }
    },
    {
      "repeat": {
        "until": {
          "any": [
            {
              "eq": [
                {
                  "count": {
                    "set": "encounter_deck"
                  }
                },
                {
                  "lit": 0
                }
              ]
            },
            {
              "cmp": {
                "left": {
                  "count": {
                    "set": {
                      "each_in": {
                        "entity": "enemy",
                        "zones": [
                          "encounter_discard"
                        ]
                      }
                    }
                  }
                },
                "op": "ge",
                "right": {
                  "memory": {
                    "key": "enemy_quota"
                  }
                }
              }
            }
          ]
        },
        "body": [
          {
            "flow": {
              "flow_id": "seq.effect.discard_card",
              "env": {
                "card": {
                  "top_card": "encounter_deck"
                },
                "destination": "encounter_discard"
              }
            }
          }
        ]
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
                    "entity": "enemy",
                    "zones": [
                      "encounter_discard"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "query": {
                "bind_key": "discarded_enemies",
                "val": {
                  "each_in": {
                    "entity": "enemy",
                    "zones": [
                      "encounter_discard"
                    ]
                  }
                }
              }
            },
            {
              "repeat": {
                "over": {
                  "memory": {
                    "key": "discarded_enemies"
                  }
                },
                "bind_key": "spawned_enemy",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.encounter.spawn",
                      "env": {
                        "enemy": {
                          "memory": {
                            "key": "spawned_enemy"
                          }
                        },
                        "investigator": "lead_investigator",
                        "spawn_at": "01156"
                      }
                    }
                  }
                ]
              }
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

### 01148 Disrupting the Ritual · `action` + act advance

**EN**

> [action] Spend 1 clue: Test [willpower] (3) or [agility] (3). If you succeed, place 1 clue on this Act.
> <b>Objective</b> - If there are 2 clues per investigator on this Act, advance.
> <b>(→R1)</b>

**`action:0`**

```json
{
  "card_code": "01148",
  "ability_id": "01148:action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.perform",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "transfer_marker": {
        "kind": "clue",
        "amount": 1,
        "from": "triggerer",
        "to": "$supply"
      }
    }
  ],
  "effects": [
    {
      "select": {
        "bind_key": "ritual_skill",
        "options": [
          "willpower",
          "agility"
        ]
      }
    },
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": {
            "memory": {
              "key": "ritual_skill"
            }
          },
          "difficulty": 3,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "transfer_marker": {
                      "kind": "clue",
                      "amount": 1,
                      "from": "$supply",
                      "to": "source"
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}
```

**`forced:0`**

```json
{
  "card_code": "01148",
  "ability_id": "01148:objective:0",
  "ability_kind": "forced",
  "hook": {
    "primitive": "transfer_marker",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "kind"
          },
          {
            "lit": "clue"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "char": {
              "of": {
                "ref": "source"
              },
              "name": "clues"
            }
          },
          "op": "ge",
          "right": {
            "mul": [
              {
                "count": {
                  "set": "investigators_in_game"
                }
              },
              {
                "lit": 2
              }
            ]
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.advance",
        "env": {
          "card": "source"
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01148",
  "ability_id": "01148:forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": "R1"
        }
      }
    }
  ]
}
```

### 01104 The Gathering · 冒险参考卡混乱符号

```json
{
  "card_code": "01104",
  "ability_id": "01104:skull:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "skull"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": {
          "sub": [
            {
              "lit": 0
            },
            {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "enemy",
                    "at": {
                      "each_in": {
                        "entity": "location",
                        "at": {
                          "ref": "performing"
                        }
                      }
                    },
                    "traits": [
                      "Ghoul"
                    ]
                  }
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01104",
  "ability_id": "01104:cultist:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "cultist"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -1
      }
    },
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "step": "apply_results",
          "slot": "resolve"
        },
        "body": [
          {
            "if": {
              "pred": {
                "success": false
              },
              "then": {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "kind": "horror",
                    "amount": 1,
                    "target": "performing"
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

```json
{
  "card_code": "01104",
  "ability_id": "01104:tablet:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "tablet"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -2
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
                    "entity": "enemy",
                    "at": {
                      "each_in": {
                        "entity": "location",
                        "at": {
                          "ref": "performing"
                        }
                      }
                    },
                    "traits": [
                      "Ghoul"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": "performing"
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01104",
  "ability_id": "01104:skull:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "skull"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -2
      }
    },
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "slot": "after",
          "timing_word": "after"
        },
        "body": [
          {
            "if": {
              "pred": {
                "success": false
              },
              "then": {
                "then": {
                  "before": {
                    "flow": {
                      "flow_id": "seq.effect.search",
                      "env": {
                        "deck": {
                          "set_union": [
                            "encounter_deck",
                            "encounter_discard"
                          ]
                        },
                        "trait": "Ghoul",
                        "outcome": "draw",
                        "investigator": "performing"
                      }
                    }
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.shuffle",
                      "env": {
                        "region": "encounter_deck"
                      }
                    }
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

```json
{
  "card_code": "01104",
  "ability_id": "01104:cultist:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "cultist"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.chaos.reveal",
        "env": {
          "amount": 1,
          "investigator": "performing"
        }
      }
    },
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "step": "apply_results",
          "slot": "resolve"
        },
        "body": [
          {
            "if": {
              "pred": {
                "success": false
              },
              "then": {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "kind": "horror",
                    "amount": 2,
                    "target": "performing"
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

```json
{
  "card_code": "01104",
  "ability_id": "01104:tablet:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "tablet"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -4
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
                    "entity": "enemy",
                    "at": {
                      "each_in": {
                        "entity": "location",
                        "at": {
                          "ref": "performing"
                        }
                      }
                    },
                    "traits": [
                      "Ghoul"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "and": {
            "left": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "damage",
                  "amount": 1,
                  "target": "performing"
                }
              }
            },
            "right": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "horror",
                  "amount": 1,
                  "target": "performing"
                }
              }
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

### 01120 The Midnight Masks · 冒险参考卡混乱符号

```json
{
  "card_code": "01120",
  "ability_id": "01120:skull:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "skull"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": {
          "sub": [
            {
              "lit": 0
            },
            {
              "max_val": {
                "over": {
                  "each_in": {
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Cultist"
                    ]
                  }
                },
                "bind": "it",
                "of": {
                  "char": {
                    "of": {
                      "var": "it"
                    },
                    "name": "doom"
                  }
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01120",
  "ability_id": "01120:cultist:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "cultist"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -2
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
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Cultist"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "select": {
                "bind_key": "nearest_cultist",
                "from": {
                  "extrema": {
                    "over": {
                      "each_in": {
                        "entity": "enemy",
                        "zones": [
                          "play"
                        ],
                        "traits": [
                          "Cultist"
                        ]
                      }
                    },
                    "bind": "it",
                    "order": "min",
                    "by": {
                      "shortest_distance": {
                        "from": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "ref": "performing"
                            }
                          }
                        },
                        "to": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "var": "it"
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "transfer_marker": {
                "kind": "doom",
                "amount": 1,
                "from": "$supply",
                "to": {
                  "memory": {
                    "key": "nearest_cultist"
                  }
                }
              }
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01120",
  "ability_id": "01120:tablet:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "tablet"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -3
      }
    },
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "step": "apply_results",
          "slot": "resolve"
        },
        "body": [
          {
            "if": {
              "pred": {
                "all": [
                  {
                    "success": false
                  },
                  {
                    "cmp": {
                      "left": {
                        "char": {
                          "of": {
                            "ref": "performing"
                          },
                          "name": "clues"
                        }
                      },
                      "op": "gt",
                      "right": {
                        "lit": 0
                      }
                    }
                  }
                ]
              },
              "then": {
                "transfer_marker": {
                  "kind": "clue",
                  "amount": 1,
                  "from": "performing",
                  "to": {
                    "each_in": {
                      "entity": "location",
                      "at": {
                        "ref": "performing"
                      }
                    }
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

```json
{
  "card_code": "01120",
  "ability_id": "01120:skull:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "skull"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": {
          "sub": [
            {
              "lit": 0
            },
            {
              "sum": {
                "over": {
                  "each_in": {
                    "entity": "card",
                    "zones": [
                      "play"
                    ]
                  }
                },
                "bind": "it",
                "of": {
                  "char": {
                    "of": {
                      "var": "it"
                    },
                    "name": "doom"
                  }
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01120",
  "ability_id": "01120:cultist:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "cultist"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -2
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
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Cultist"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "repeat": {
            "over": {
              "each_in": {
                "entity": "enemy",
                "zones": [
                  "play"
                ],
                "traits": [
                  "Cultist"
                ]
              }
            },
            "bind_key": "cultist_enemy",
            "body": [
              {
                "transfer_marker": {
                  "kind": "doom",
                  "amount": 1,
                  "from": "$supply",
                  "to": {
                    "memory": {
                      "key": "cultist_enemy"
                    }
                  }
                }
              }
            ]
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.chaos.reveal",
            "env": {
              "amount": 1,
              "investigator": "performing"
            }
          }
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01120",
  "ability_id": "01120:tablet:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "tablet"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -4
      }
    },
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "step": "apply_results",
          "slot": "resolve"
        },
        "body": [
          {
            "if": {
              "pred": {
                "all": [
                  {
                    "success": false
                  },
                  {
                    "cmp": {
                      "left": {
                        "char": {
                          "of": {
                            "ref": "performing"
                          },
                          "name": "clues"
                        }
                      },
                      "op": "gt",
                      "right": {
                        "lit": 0
                      }
                    }
                  }
                ]
              },
              "then": {
                "transfer_marker": {
                  "kind": "clue",
                  "amount": {
                    "char": {
                      "of": {
                        "ref": "performing"
                      },
                      "name": "clues"
                    }
                  },
                  "from": "performing",
                  "to": {
                    "each_in": {
                      "entity": "location",
                      "at": {
                        "ref": "performing"
                      }
                    }
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

### 01142 The Devourer Below · 冒险参考卡混乱符号

```json
{
  "card_code": "01142",
  "ability_id": "01142:skull:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "skull"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": {
          "sub": [
            {
              "lit": 0
            },
            {
              "count": {
                "set": {
                  "each_in": {
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Monster"
                    ]
                  }
                }
              }
            }
          ]
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01142",
  "ability_id": "01142:cultist:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "cultist"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -2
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
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "select": {
                "bind_key": "nearest_enemy",
                "from": {
                  "extrema": {
                    "over": {
                      "each_in": {
                        "entity": "enemy",
                        "zones": [
                          "play"
                        ]
                      }
                    },
                    "bind": "it",
                    "order": "min",
                    "by": {
                      "shortest_distance": {
                        "from": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "ref": "performing"
                            }
                          }
                        },
                        "to": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "var": "it"
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "transfer_marker": {
                "kind": "doom",
                "amount": 1,
                "from": "$supply",
                "to": {
                  "memory": {
                    "key": "nearest_enemy"
                  }
                }
              }
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01142",
  "ability_id": "01142:tablet:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "tablet"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -3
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
                    "entity": "enemy",
                    "at": {
                      "each_in": {
                        "entity": "location",
                        "at": {
                          "ref": "performing"
                        }
                      }
                    },
                    "traits": [
                      "Monster"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": "performing"
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01142",
  "ability_id": "01142:elder_thing:std",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "a"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_thing"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -5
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
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Ancient One"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.chaos.reveal",
            "env": {
              "amount": 1,
              "investigator": "performing"
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01142",
  "ability_id": "01142:skull:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "skull"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -3
      }
    },
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "listener_fire": {
          "flow_id": "seq.skill_test",
          "slot": "after",
          "timing_word": "after"
        },
        "body": [
          {
            "if": {
              "pred": {
                "success": false
              },
              "then": {
                "then": {
                  "before": {
                    "flow": {
                      "flow_id": "seq.effect.search",
                      "env": {
                        "deck": {
                          "set_union": [
                            "encounter_deck",
                            "encounter_discard"
                          ]
                        },
                        "trait": "Monster",
                        "outcome": "draw",
                        "investigator": "performing"
                      }
                    }
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.shuffle",
                      "env": {
                        "region": "encounter_deck"
                      }
                    }
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          }
        ]
      }
    }
  ]
}
```

```json
{
  "card_code": "01142",
  "ability_id": "01142:cultist:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "cultist"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -4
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
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "seq": [
            {
              "select": {
                "bind_key": "nearest_enemy",
                "from": {
                  "extrema": {
                    "over": {
                      "each_in": {
                        "entity": "enemy",
                        "zones": [
                          "play"
                        ]
                      }
                    },
                    "bind": "it",
                    "order": "min",
                    "by": {
                      "shortest_distance": {
                        "from": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "ref": "performing"
                            }
                          }
                        },
                        "to": {
                          "each_in": {
                            "entity": "location",
                            "at": {
                              "var": "it"
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            },
            {
              "transfer_marker": {
                "kind": "doom",
                "amount": 2,
                "from": "$supply",
                "to": {
                  "memory": {
                    "key": "nearest_enemy"
                  }
                }
              }
            }
          ]
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01142",
  "ability_id": "01142:tablet:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "tablet"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -5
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
                    "entity": "enemy",
                    "at": {
                      "each_in": {
                        "entity": "location",
                        "at": {
                          "ref": "performing"
                        }
                      }
                    },
                    "traits": [
                      "Monster"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "and": {
            "left": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "damage",
                  "amount": 1,
                  "target": "performing"
                }
              }
            },
            "right": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "horror",
                  "amount": 1,
                  "target": "performing"
                }
              }
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

```json
{
  "card_code": "01142",
  "ability_id": "01142:elder_thing:hard",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test",
    "step": "apply_symbols",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "ref": "source"
              },
              "field": "face"
            }
          },
          {
            "lit": "b"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_thing"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "register": {
        "bearer": "performing",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": -7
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
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Ancient One"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.chaos.reveal",
            "env": {
              "amount": 1,
              "investigator": "performing"
            }
          }
        },
        "else": {
          "pass": null
        }
      }
    }
  ]
}
```

## 维护约定

1. **每批落地后立刻**更新本文件：进度条 + 索引 + **每卡 EN 原文** + 短 IR。  
2. EN 原文取自 `imported/*/text`（ArkhamDB 英文）；保留 `[action]` / `<b>Forced</b>` 等符号，预览里可把 Forced 写成 **Forced**。  
3. 真源：`arkham_rules/src/ability_ir/mod.rs`；镜像：`imported/*/ability_spec_ir`。  
4. **禁止**把 `core_2026` / 12xxx 计入分母。  
5. **地点 *you*** = `triggerer`（触发该能力的调查员；Activate/反应/Forced/免费同理）；地点指称 `source`；禁止 `controller`。
6. **通道费 ∉ costs（硬）**：打出印刷资源费 = `PLAY_CARD` FoldCost；激活印刷行动费（`[action]` / `[action][action]` / N actions）= Activate FoldCost，与单行动同列。预览 IR 的 `costs` **只**含 perform 冒号附加费（ammo / discard / FAQ additional `spend_action` / 能力正文 spend N…）；禁止把 N action 编进 `costs`。 

| 日期 | 更新 |
|---|---|
| 2026-12-24 | **候选与问询拆开**：57 个 Ask 的 filter / `any_of` / `options` 挪到独立 `Candidates`；Ask 不再拥有候选。确认走既有规则 |
| 2026-12-23 | **01565**：hook 改订 `(seq.enter_hand, simultaneous, when)`。抽出时牌在过渡区。不再订 `g1_draw` |
| 2026-12-23 | **01565**：个人版 *when you draw out* /「抽出时」；抽出 = 牌在过渡区。印刷 *when you draw* 仍作对照 |
| 2026-12-23 | **时点字段拆分**：预览 `hook.slot` / compiled `phase` 只写 `simultaneous` / `resolve` / `after`；原用语进 `timing_word`；大小写统一小写 |
| 2026-12-23 | **集合实体 / 庞大**：`env.enemy` 不写 `matching.entity`；删 `exclude_massive`，默认包含庞大 |
| 2026-12-22 | **检定步槽**：`begin` / `determine` / `apply` / `after`；成败折进 `apply` 的 `if success`；逐点 fail-by 用 `repeat` |
| 2026-12-22 | **01687 ST.6**：*not succeed by at least 2* 改挂 `skill_test.determine`；ST.6 锁定 `succeed_by` |
| 2026-12-22 | **检定拼装点**：`seq.skill_test.inserts`；01687 差值句挂 `after_st_6_after_window`；开检定后生效的 Fold 挂 `after_st_1_frame` |
| 2026-12-22 | **检定折进 `flow`**：删平级 `skill_test` 构造；写 `{ "flow": { "flow_id": "seq.skill_test", "env", "inserts"? } }` |
| 2026-12-22 | **伤害一律 Assign**：已译 IR 的效果与 hook 改 `seq.effect.deal`（`kind`）；废 `take_damage` / `take_horror` / `deal.assignable` |
| 2026-12-22 | **Fold `value_bind`**：01687 `skill_agility`、01504 `horror`；禁 `value` 字符串糖 |
| 2026-12-22 | **调查地点 Ask**：当前地点仅一候选时去掉 `*:implicit_investigate`；skill_test 读控制者当前地点。01685 分配 Ask、攻击/躲避隐式敌人 Ask 保留 |
| 2026-12-21 | **01539 Deduction**：ST.7 在调查地点发现 1；不并入 01685 `max_total: 2` |
| 2026-12-21 | **01685**：ST.7 改为 Ask `assign_amount` `max_total: 2` + 地点 `any_of`（本地点∪连接）；份额 `memory:clue_shares`；废选单一地点发现 2 |
| 2026-12-21 | **01684**：*up to 5* 写 Ask `max_total`；flow env 去掉上限。hook 仍 WOULD |
| 2026-12-21 | **01684**：命名流程改 `seq.effect.cancel_damage_horror`；handler 拆封减少已分配点数。hook 仍 `deal.assignable` WOULD。信封无 `legs` 抄写 |
| 2026-12-21 | **01684**：hook WOULD；信封 `seq.effect.reduce`；FAQ 2.12 `controlled_by`；0 点不跑 Then |
| 2026-12-19 | **多目标 PI 通用化**：废 `candidates.assigned`；`amount_leg` + `in: step.legs`。01684 点数宇宙 ≠ `subjects` |
| 2026-12-09 | 初建；收入 **R1**（7） |
| 2026-12-09 | **R2**（10）；累计 **17**/189 剩 **172** |
| 2026-12-09 | 每卡补 **EN 原文**（R1+R2）；后续批次同格式 |
| 2026-12-09 | **R3**（10）；累计 **27**/189 剩 **162**；每卡 EN |
| 2026-12-09 | **R4**（8 卡 / 9 单元）；累计 **35**/189 剩 **154** |
| 2026-12-09 | **Then** 显式：`EffIr::Then`；01564 / 01565 由 Seq 改正 |
| 2026-12-09 | Then 形改正：数组 → 二元 `{ "then": { "first", "then" } }`（CREATED 门闩）；非 Seq / 非 If.then |
| 2026-12-09 | Then 精化：前后**序列组** `{ before, then }`；前组不可 After 嵌套；01564/01565 同步 |
| 2026-12-09 | **And**+**Inline**：硬规则清单；01693 And；假 Nest→Inline；schema §5.0 |
| 2026-12-09 | **全量对账硬规则**：已译 35 卡 IR+预览；And/Then/Inline；core_encounter 假 Nest 同步 |
| 2026-12-09 | Then/And 两侧改为 **SeqGroup** 容器 `{ group: [...] }`（非叶特化） |
| 2026-12-09 | 卡面 IR 去掉 nest/inline；仅 `flow` 引用；§4.0.5 nest 在装载/执行相对父帧判定 |
| 2026-12-09 | **AbilitySpec.effect** 一律 **SeqGroup** `{ group: [...] }`（能力体根，不只 Then/And 两侧） |
| 2026-12-09 | **撤销** effect 根 `{group}` 包壳：effect = 数组或 Eff 树；`group` 仅 And/Then 两侧 |
| 2026-12-09 | And/Then **单步侧**改为裸 flow；`{group}` 仅多步边界；effect 默认列表/单 flow 叶 |
| 2026-12-09 | **effect 一律数组**：单 flow 也是 `[{flow}]`，禁止裸 flow 对象 |
| 2026-12-09 | AbilitySpec 字段 `effect` → **`effects`**（数组） |
| 2026-12-09 | env 禁 `controller_location` 糖 → `location_of` / `each_in` / `threat_area_of` Val |
| 2026-12-09 | Ask 去掉 `default_spec`（选择策略属 Gate/PI，不进 AbilitySpec） |
| 2026-12-09 | Ask `candidates` 结构化（filter/options）；禁 `candidates_spec` 短语 DSL；初版禁糖 |
| 2026-12-09 | **01522**：`you defeat` = `Eq(controller_of(cause_source), controller)`；defeat 帧暴露 cause_source |
| 2026-12-09 | damage_cap 伤变/血变两路径；血变 cause_source=改血卡 + cap_trigger=health_change |
| 2026-12-09 | 基本 Fight：cause_source=inv id（controller_of→自身）；禁虚拟默认卡 |
| 2026-12-09 | cause_source 多跳 provenance：`resolve_cause_source(seed)`；禁一层 Registration/ability lookup |
| 2026-12-09 | 引擎穿线：伤/血变/直败入口写 seed→resolve；G5-13…18 竖切 |
| 2026-12-09 | Fast → `play_form`（`fast_window`/`fast_timing`）；01543 等补字段 |
| 2026-12-09 | *during your turn* → `Eq(controller, active_investigator)`；01537/01543 禁 always |
| 2026-12-09 | **通道 vs perform**：印刷资源 / Activate N-action ∉ `costs`；维护约定 §5 |
| 2026-12-10 | 地点 *you* = `triggerer`；01126/128/130/131/155 等禁 controller |
| 2026-12-10 | **R5** 十三替牌：8 IR（01683/684/685/687/688/689/691/692）+ 2 grant（694/695）+ 2 deferred（686/690）；`SucceedBy`/`succeed_by_at_least`；累计 **43**/189 剩 **146** |
| 2026-12-10 | **R6** NotZ 遭遇续（torch/arkham/tentacles）：10 IR + 3 grant；累计 **53**/189 剩 **136** |
| 2026-12-10 | **fix 01579**：hook `AFTER` → `ST_6_DETERMINE`（失败类 timed Fast） |
| 2026-12-10 | **澄清 01579**：纸面 *after* ≠ 信封 AFTER；不恢复 AFTER；硬规则补 timed Fast |
| 2026-12-10 | **01579**：hook.slot 恢复 **AFTER**（timed Fast Play after fail） |
| 2026-12-10 | **01579 澄清**：纸面 After = 检定第六步 → `ST_6_DETERMINE`（非信封 AFTER） |
| 2026-12-10 | **01579**：保留 AFTER；可拆信封 → `(seq.skill_test, step: determine_success, after, timing_word=after)`（bug=flow_id） |
| 2026-12-10 | **内核**：登记 `seq.skill_test.st_*`（含 `st_6_determine`）；`run_linear_in_seq` 逐步 nest；01579 hook 不变 |
| 2026-12-10 | **裁决**：flow id 编号 `st_N_*`（`st_6_determine`）；Joe/01533/01575/01579/Sticky → `(st_6_determine, after, timing_word=after)` |
| 2026-12-10 | **01523 Dodge**：hook WHEN → **WOULD**（取消攻击 PreImpact；对齐 Counterattack） |
| 2026-12-10 | **01565 Ward**：unpack draw → 抽出时；后改钉 `(seq.draw, step: draw_out)` |
| 2026-12-15 | **01156**：hook → `phase_boundary` WHEN + Cond clues&lt;2×PI |
| 2026-12-15 | **take_damage**：`investigator`/`enemy` → 统一 `target`（含 01521 causing） |
| 2026-12-15 | **01521**：`causing.land.flow_id=seq.enemy.attack` + `step.subject`（最近祖先攻击信封） |
| 2026-12-15 | **01521**：`attacker` → `causing.subject`（时点 Cond 溯源攻击发起者，非当前帧） |
| 2026-12-15 | **01521**：`cause_source` → `step.attacker`（可读 *attacking enemy*） |
| 2026-12-15 | **01521**：`target:attack_subject` → `enemy:{step:cause_source}`（*attacking enemy*） |
| 2026-12-15 | **succeed_by_at_least → cmp**：01544/547/553/573/687/688 样例改显式 `cmp`；标签机器保留 |
| 2026-12-15 | **CondFlat 少糖**：01525/539/553/573/575/580/581/584 等多键检定 Cond → tagged `all`；schema 保留 CondFlat |
| 2026-12-15 | **关键词种类裁决**：新增 `AbilityKind::Keyword`（`"keyword"`）；全部 16 张 `Uses` 能力由 `constant:uses` 改为 `keyword:uses`（`ability_kind: "keyword"`） |
| 2026-12-15 | **01513 Dark Memory**：补齐回合末手牌 `forced:0`（`(seq.turn.end, simultaneous, timing_word=when)` → `And(seq.effect.reveal, take_horror 2)`） |
| 2026-12-16 | **`subject_kind`**：`seq.effect.move` 主体类（MoveFlow）；01113/01114/01133/01150/01151/01538 告别误用 `proj(card_type)`；印刷 `card_type` 保留给区划/弃抽等 |
| 2026-12-16 | **GD↔IR 对齐**：MoveFlow `subject_kind`=类、`subject`/`entity_id`=实体（不再用 `subject` 表示类） |
| 2026-12-17 | **01526**：`controlled_by: each_in matching investigator at location_of(controller)`；own≠control；禁 `owned_by` / 仅 `at` |
| 2026-12-17 | **GD 控制轴**：`AbilityVal.controller_of` + `CandidateFilter.controlled_by` 已接线 Enumerator（`controller_id`） |
| 2026-12-17 | **GD 续**：`AbilityCond` you-defeat → L3 `ir_condition`；`seq.effect.take_control`；冒险哨兵 / `is_controlled_by_player` |
| 2026-12-17 | **GD IR 装载器**：01522/01526 控制谓词可绑（`AbilitySpecIrLoader` + install / 入手 timed Fast） |
| 2026-12-17 | **GD 续**：`seq.effect.place_token` / `release_control`；Cond `success`·`performing_is`·`controlled_by_player`；Val `zone_of`·`memory`·`threat_area_of` |
| 2026-12-17 | **GD 续**：Val `proj`/`char`/`count`；ST.6 `st_6_determine` stamp；Loader Then/And/costs；01522 打出 E2E；PLAY→`PLAY_CARD` |
| 2026-12-14 | **关键词补齐**：`Uses (N ...)`（16 张）与用尽弃置（5 张）补为 `constant` AbilitySpecIr；支援 `Fast.`（01530/540/544）补 `play_form: fast_window`；技能投入限制（01553/589–593）补为 `constant`（01593 升格 IR → **178 IR + 11 grant = 189/189**）；`preview.md` 补齐 Peril/Hunter/Retaliate/Massive/Prey/Spawn 挂载标注 |
| 2026-12-13 | **R12**：剩余全部 NotZ 遭遇卡 38 IR + 3 冒险参考卡 grant（01104/1120/1142），**Revised Core 全盒 189/189（177 IR + 12 grant）100% 清零** |
| 2026-12-13 | **R11**：剩余全部玩家事件/支援/弱点 31 IR + 01508 grant，**玩家池 `rcore.json` 113/113 清零**；累计 **139**/189 剩 **50** |
| 2026-12-13 | **R10**：铸造 `AbilityKind::Skill` + 扩 `seq.effect.search`/`look_at`/`disengage` 等白名单；落地 9 技能卡 + 01593 grant + 5 调查员（含 `[elder_sign]`）+ 9 搜寻/看牌/典籍卡（含补齐 R5 01686/01690）；累计 **108**/189 剩 **81** |
| 2026-12-13 | **R9**：玩家基础支援与弱点敌人 20 张（01559/517/534/549/562/577/528/519/530/540/544/547/545/582/527/535/558/573/601/602）；累计 **85**/189 剩 **104** |
| 2026-12-13 | **R7 + R8**：R7 关键词挂载 2 张（01159/01161）；R8 12 张 IR（01524/580/584/583 + 01137/139/140/141/169/180/181/151）；新增 `ProjField::Traits`；累计 **65**/189 剩 **124** |
| 2026-12-12 | **R1–R6 全量审计收口**：三方对齐（`mod.rs`/`imported`/`preview`/`catalog`）；01516/01586/01688/01689 展开 `skill_combat`/`skill_willpower` FoldStat；补齐 01685/01687/01688/01689/01115/01121a/01122/01149 `action_type`；补 01687 `on_success` & `remove_token`、01688 `deal` & `gain_action`、01546/01565/01692 缺失条件；01526 `traits:[Firearm]` 任意同地点调查员；01683/01685 `any_of` 去复合糖；01691 `WOULD`+`replace.instead`；01133 `move_to`；01134 `group_once_per`+`gain_clue`；01135 `spend_clue`+`triggerer`；01136/01162/01163 `triggerer` |
| 2026-12-12 | **废嵌套 `st7`**：ST.7 槽扁平到 `skill_test` 叶（`on_success`/`on_fail`/…）；01551 等同级 |
| 2026-12-12 | **`EffIr::SkillTest`**：成败槽仅此叶；**禁** generic `flow.on_success` / flow `seq.skill_test` |
| 2026-12-12 | **统一** `skill_test` 键形=`flow_id`+`env`（同 Flow）；**`on_begin`** 挂 THIS_SKILL_TEST；**禁**先验 sibling |
| 2026-12-14 | **01578 / evade 目标键**：`seq.effect.evade` 用 `env.enemy`（禁 `target`）；静默全体=`each_in{at:location_of(controller)}`、无 Ask、非 engaged 默认宇宙；01566/69/76 同键 |
| 2026-12-12 | **隐式目标**：`test_kind` attack / investigation / evasion_attempt → Ask（隐式目标） + env.enemy/location；**不能漏** |
| 2026-12-12 | **Lean Ask**：无 `Ask.role`；无 wire `exclude_aloof_unengaged`（V 收口）；Evade 默认 `engaged_with:controller`；Fold 可扩 |
| 2026-12-12 | **`fail_by`/`succeed_by` 有意义时 ≥ 0**：成功=0；无 IR 下限字段。自动失败＝技能视为 0；**只改成败** → fail_by 无意义 |
| 2026-12-12 | **01579**：去掉 Cond `fail_by ≥ 1`；失败 ∧ investigation ∧ `fail_by ≤ 2`（依赖有意义的差值） |
| 2026-12-12 | 文档同步：能力禁 `seq.initiation` 糖；伤 bonus = register Fold；武器/样例改 `skill_test` 叶 |
| 2026-12-12 | **01551 Backstab**：*+2 damage* → 展开 Register Fold（plan_kind/op/value/duration…）+ deal base 1；禁 factory template 糖 / deal.`damage_bonus` / 预加总×3 |
| 2026-12-12 | **01587 Flashlight**：*−2 shroud* → `on_begin` FoldStat `stat:shroud` · `op:sub` · THIS_SKILL_TEST；**禁** env `shroud_modifier` / `seq.initiation` |
| 2026-12-12 | **裁决**：检定难度 = **绑定关系**（非发起整数快照；FAQ 1.38）；调查跟踪有效 shroud；ST.6 锁定成败读取 |
| 2026-12-12 | **引擎落地**：`difficulty_bind`（shroud/enemy_fight/enemy_evade/hand_count）；`resolve_difficulty` @ ST.5/ST.6；调查/攻/躲入口只钉绑定 |
| 2026-12-12 | **裁决**：难度绑定**一律查询头**（shroud 亦查询）；无原生量/查询二分 |
| 2026-12-12 | **QueryQty 白名单**（schema §5.1.1）：常用查询量跨难度/费用/量/Cond；≠ MOD-Q；难度绑定是消费者之一 |
| 2026-12-12 | **裁决**：Register Fold **序在 skill_test 前**（THIS_SKILL_TEST 于 ST.1–ST.8 存活）；Fold **查询**在 ST.7 deal；**检定本身不是 Fold**（技能值 Fold = MOD-Q-SKILL @ ST.5） |
| 2026-12-12 | **01551 Backstab**：`action_type: fight` + `seq.skill_test`(agility/attack) + ST.7 `seq.effect.deal`；禁 `seq.initiation`；基本 Fight/Evade/Investigate 外壳拆 nest |
| 2026-12-12 | **01551 Backstab**：先落地 `action_type: fight`（effects 仍误挂 `seq.initiation` 壳） |
| 2026-12-11 | **01578 Cunning**：落地 `action_type: evade`；effects 仅 `seq.effect.evade` automatic；禁默认躲避尝试；描述不改 |
| 2026-12-11 | **01166 / 01513 / 12124**：`Then(place_doom → seq.advance)`；放置成功才阈值检测；禁 `may_advance`/`source`/`explicit` |
| 2026-12-10 | **01578 Cunning**：Action=能力属性；IR `seq.effect.evade` `automatic` |
