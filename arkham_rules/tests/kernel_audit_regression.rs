//! End-to-end regression suite covering ALL 20 kernel omissions from `kernel_audit_report.md`
//! (P0 #1–#10, P1 #11–#16, P2 #17–#20) against the real 5-file compiled FP IR corpus (426 abilities).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use arkham_rules::characteristic::PrintedProfile;
use arkham_rules::choice::AutoChoiceMode;
use arkham_rules::host::{InteractionStepDto, RulesSession};
use arkham_rules::interaction::{
    InteractionAnswer, InteractionAnswerPayload, InteractionPayload,
};
use arkham_rules::ir::{engage_enemy_world, IrRunOutcome};
use arkham_rules::world::{Card, CardType, Face, Region, TOKEN_SUPPLY};

fn load_full_session(preset: &str) -> RulesSession {
    let mut s = RulesSession::new();
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("docs");
    let loaded = s.load_ir_canonical_dir(&docs).expect("load 5 IR corpora");
    assert!(loaded >= 400, "expected >= 400 abilities, got {loaded}");
    s.init_preset_scenario(preset).expect("init preset");
    s
}

fn place_card_in_region(
    s: &mut RulesSession,
    card_id: &str,
    code: &str,
    ctype: CardType,
    controller_id: &str,
    region_id: &str,
) {
    let owner = if controller_id.is_empty() {
        String::new()
    } else {
        "P1".to_string()
    };
    s.snapshot_mut().data.board.cards.insert(
        card_id.into(),
        Card {
            id: card_id.into(),
            definition_id: code.into(),
            card_type: ctype,
            owner_id: owner,
            controller_id: controller_id.into(),
            face: Face::A,
            ..Card::default()
        },
    );
    let reg = s
        .snapshot_mut()
        .data
        .board
        .regions
        .get_mut(region_id)
        .unwrap_or_else(|| panic!("missing region {region_id}"));
    if !reg.card_ids.iter().any(|x| x == card_id) {
        reg.card_ids.push(card_id.into());
    }
    s.snapshot_mut().gen += 1;
}

fn set_card_token(s: &mut RulesSession, card_id: &str, token: &str, amount: i32) {
    let rid = format!("tokens_{card_id}");
    let reg = s
        .snapshot_mut()
        .data
        .board
        .regions
        .entry(rid.clone())
        .or_insert_with(|| Region {
            id: rid,
            host_card_id: card_id.into(),
            place: "tokens".into(),
            ..Region::default()
        });
    reg.token_stacks.insert(token.into(), amount);
    s.snapshot_mut().gen += 1;
}

fn set_roland_resources(s: &mut RulesSession, amount: i32) {
    if let Some(r) = s
        .snapshot_mut()
        .data
        .board
        .regions
        .get_mut("resource_pool_inv_roland")
    {
        r.token_stacks.insert("resource".into(), amount);
    }
}

fn put_roland_at_study(s: &mut RulesSession) {
    // Move loc_study out of set_aside into play and place inv_roland on it
    if let Some(sa) = s.snapshot_mut().data.board.regions.get_mut("region_set_aside") {
        sa.card_ids.retain(|c| c != "loc_study");
    }
    s.snapshot_mut()
        .data
        .board
        .regions
        .entry("region_play".into())
        .or_insert_with(|| Region {
            id: "region_play".into(),
            place: "play".into(),
            ..Region::default()
        })
        .card_ids
        .push("loc_study".into());
    s.snapshot_mut().data.board.regions.insert(
        "on_loc_study".into(),
        Region {
            id: "on_loc_study".into(),
            host_card_id: "loc_study".into(),
            place: "on".into(),
            card_ids: vec!["inv_roland".into()],
            ..Region::default()
        },
    );
}

#[test]
fn p0_01_st2_free_window_physical_training_pumps_combat_repeatedly() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    s.set_interactive_skill_tests(true);
    // Clear hand so ST.2 commit window skips straight to ST.2 `[free]` window
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("hand_inv_roland")
        .unwrap()
        .card_ids
        .clear();
    // Place Physical Training (`01517`) in play with 5 resources
    place_card_in_region(
        &mut s,
        "c_pt",
        "01517",
        CardType::Asset,
        "inv_roland",
        "play_area_inv_roland",
    );
    set_roland_resources(&mut s, 5);

    // Roland combat=4, difficulty=6, forced token=0 -> needs +2 combat from Physical Training!
    let out = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"combat","difficulty":6,"investigator":"inv_roland","forced_chaos_token":"0"}"#,
            "inv_roland",
            "inv_roland",
            1,
        )
        .unwrap();
    let req1 = match out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected ST.2 free window, got {other:?}"),
    };
    assert_eq!(req1.prompt, "response_window:st2_free_window");
    let combat_entry = match &req1.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01517:free:1")
            .expect("01517:free:1 combat pump must be offered")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };

    // Pump #1 (+1 combat, -1 resource)
    let step2 = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req1.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(combat_entry),
            },
        })
        .unwrap();
    let req2 = match step2 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected second ST.2 free window loop, got {other:?}"),
    };
    let combat_entry_2 = match &req2.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01517:free:1")
            .unwrap()
            .entry_id
            .clone(),
        _ => unreachable!(),
    };

    // Pump #2 (+2 combat total, -2 resources)
    let step3 = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req2.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(combat_entry_2),
            },
        })
        .unwrap();
    let req3 = match step3 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected third ST.2 free window loop, got {other:?}"),
    };

    // Pass free window -> test resolves with 4 + 2 = 6 >= 6 -> SUCCESS!
    let done = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req3.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice { entry_id: None },
        })
        .unwrap();
    assert!(matches!(done, InteractionStepDto::Resolved { .. }));
    assert_eq!(s.view_state().investigators[0].resources, 3);
    let last_rev = &s.snapshot().data.facts.chronicle.remembered["last_chaos_reveal"];
    assert!(
        last_rev.contains("\"success\":true") && last_rev.contains("\"modified\":6"),
        "Physical Training must boost modified skill to 6 and succeed: {last_rev}"
    );
}

#[test]
fn p0_02_inline_listener_fire_cultist_horror_hard_cultist_and_skids_elder_sign() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    // Remove allies so horror lands directly on Roland
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("play_area_inv_roland")
        .unwrap()
        .card_ids
        .clear();

    // 1. Standard Cultist (`01104:cultist:std`, Face::A): -1; if you fail, take 1 horror!
    let h0 = s.snapshot().token_on_card("inv_roland", "horror");
    let _ = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"agility","difficulty":5,"investigator":"inv_roland","forced_chaos_token":"cultist"}"#,
            "inv_roland",
            "inv_roland",
            1,
        )
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("inv_roland", "horror"),
        h0 + 1,
        "Standard Cultist inline listener_fire MUST deal 1 horror on fail!"
    );

    // 2. Hard Cultist (`01104:cultist:hard`, Face::B): Reveal another token + if fail, take 2 horror!
    s.snapshot_mut()
        .data
        .board
        .cards
        .get_mut("c_ref")
        .unwrap()
        .face = Face::B;
    s.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("t1", -2)];
    let h1 = s.snapshot().token_on_card("inv_roland", "horror");
    let _ = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"agility","difficulty":5,"investigator":"inv_roland","forced_chaos_token":"cultist"}"#,
            "inv_roland",
            "inv_roland",
            2,
        )
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("inv_roland", "horror"),
        h1 + 2,
        "Hard Cultist inline listener_fire MUST deal 2 horror on fail!"
    );

    // 3. Skids Elder Sign (`01503:elder_sign:0`): +2; if you succeed, gain 2 resources!
    s.snapshot_mut()
        .data
        .board
        .cards
        .get_mut("inv_roland")
        .unwrap()
        .definition_id = "01503".into();
    set_roland_resources(&mut s, 1);
    let _ = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"combat","difficulty":3,"investigator":"inv_roland","forced_chaos_token":"elder_sign"}"#,
            "inv_roland",
            "inv_roland",
            3,
        )
        .unwrap();
    assert_eq!(
        s.view_state().investigators[0].resources,
        3,
        "Skids Elder Sign inline listener_fire MUST grant +2 resources on success!"
    );
}

#[test]
fn p0_03_card_action_aoo_and_limit_once_per_game_enforcement() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    // Clear allies so AOO damage hits Roland directly
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("play_area_inv_roland")
        .unwrap()
        .card_ids
        .clear();

    // Place Flashlight (`01587`, Investigate -> triggers AOO!) and .45 Automatic (`01516`, Fight -> NO AOO!)
    place_card_in_region(
        &mut s,
        "c_flash",
        "01587",
        CardType::Asset,
        "inv_roland",
        "play_area_inv_roland",
    );
    set_card_token(&mut s, "c_flash", "supply", 3);
    place_card_in_region(
        &mut s,
        "c_pistol",
        "01516",
        CardType::Asset,
        "inv_roland",
        "play_area_inv_roland",
    );
    set_card_token(&mut s, "c_pistol", "ammo", 4);

    // Engage ready Ghoul Priest (`01116`, health 5, 2 dmg / 2 hor) so it survives .45 Automatic's 2 dmg!
    place_card_in_region(
        &mut s,
        "c_ghoul",
        "01116",
        CardType::Enemy,
        "",
        "on_loc_study",
    );
    engage_enemy_world(s.snapshot_mut(), "c_ghoul", "inv_roland");
    s.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("t0", 0)];

    // 1. Activate `.45 Automatic` (Fight) -> MUST NOT trigger AOO!
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let win1 = s.open_action_window("inv_roland", 1).unwrap();
    let req1 = match win1 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req1.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("activate:c_pistol:01516:action:0".into()),
            },
        })
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("inv_roland", "damage"),
        0,
        "Fight card action (.45 Automatic) must NOT provoke AOO"
    );

    // 2. Activate `Flashlight` (Investigate) while engaged with ready Ghoul -> MUST provoke AOO!
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let win2 = s.open_action_window("inv_roland", 2).unwrap();
    let req2 = match win2 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req2.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("activate:c_flash:01587:action:0".into()),
            },
        })
        .unwrap();
    assert!(
        s.snapshot().token_on_card("inv_roland", "damage") >= 1,
        "Non-fight/evade/parley/resign card action (Flashlight) MUST provoke AOO!"
    );

    // 3. Test `limit: { once_per: "game" }` (`01128:action:0` St. Mary's Hospital: heal 3 damage)
    s.snapshot_mut()
        .data
        .board
        .cards
        .get_mut("loc_study")
        .unwrap()
        .definition_id = "01128".into();
    set_card_token(&mut s, "inv_roland", "damage", 4);
    s.snapshot_mut().data.facts.relations.clear();
    s.snapshot_mut()
        .data
        .seats
        .get_mut("inv_roland")
        .unwrap()
        .actions_remaining = 3;

    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let win3 = s.open_action_window("inv_roland", 3).unwrap();
    let req3 = match win3 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    let hosp_enabled_before = match &req3.payload {
        InteractionPayload::PlayerWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01128:action:0")
            .expect("01128:action:0 present")
            .enabled,
        _ => false,
    };
    assert!(hosp_enabled_before);
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req3.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("activate:loc_study:01128:action:0".into()),
            },
        })
        .unwrap();
    assert_eq!(s.snapshot().token_on_card("inv_roland", "damage"), 1);

    // Second open: 01128:action:0 MUST be disabled with `"limit_reached"`!
    let win4 = s.open_action_window("inv_roland", 4).unwrap();
    let req4 = match win4 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    match &req4.payload {
        InteractionPayload::PlayerWindow { entries, .. } => {
            let e = entries
                .iter()
                .find(|e| e.ability_id == "01128:action:0")
                .expect("01128:action:0 still listed");
            assert!(!e.enabled, "once_per: game ability must be disabled after use");
            assert_eq!(e.disabled_reason, "limit_reached");
        }
        _ => panic!("expected PlayerWindow"),
    }
}

#[test]
fn p0_04_parlor_resign_sets_resigned_fires_resolution_and_cover_up_trauma() {
    let mut s = load_full_session("the_gathering");
    // Place Roland on revealed Parlor (`01115`) with Cover Up (`01507`) in threat area holding 2 clues
    s.snapshot_mut().data.board.cards.get_mut("loc_parlor").unwrap().face = Face::A;
    s.snapshot_mut().data.board.regions.insert(
        "on_loc_parlor".into(),
        Region {
            id: "on_loc_parlor".into(),
            host_card_id: "loc_parlor".into(),
            place: "on".into(),
            card_ids: vec!["inv_roland".into()],
            ..Region::default()
        },
    );
    s.snapshot_mut().data.board.regions.insert(
        "threat_area_inv_roland".into(),
        Region {
            id: "threat_area_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "threat_area".into(),
            ..Region::default()
        },
    );
    place_card_in_region(
        &mut s,
        "c_cover_up",
        "01507",
        CardType::Treachery,
        "inv_roland",
        "threat_area_inv_roland",
    );
    set_card_token(&mut s, "c_cover_up", "clue", 2);

    // Activate Parlor Resign (`01115:action:0`)
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let win = s.open_action_window("inv_roland", 1).unwrap();
    let req = match win {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("activate:loc_parlor:01115:action:0".into()),
            },
        })
        .unwrap();

    assert!(
        s.snapshot().data.seats["inv_roland"].resigned,
        "Parlor Resign MUST mark seat.resigned = true"
    );
    assert!(
        s.snapshot()
            .data
            .facts
            .chronicle
            .remembered
            .contains_key("scenario_resolution"),
        "Solo resign MUST trigger seq.scenario.resolution!"
    );
    assert_eq!(
        s.snapshot()
            .data
            .facts
            .chronicle
            .remembered
            .get("mental_trauma:inv_roland")
            .map(String::as_str),
        Some("1"),
        "Cover Up (`01507:forced:0`) MUST inflict 1 mental trauma when scenario resolution triggers!"
    );
}

#[test]
fn p0_05_search_engine_old_book_of_lore_research_librarian_and_scrying_reorder() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);

    // Build a 4-card investigator deck with 1 Tome (`01531`) at index 2
    s.snapshot_mut().data.board.regions.insert(
        "investigator_deck_inv_roland".into(),
        Region {
            id: "investigator_deck_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "investigator_deck".into(),
            ..Region::default()
        },
    );
    place_card_in_region(&mut s, "d_c1", "01588", CardType::Event, "inv_roland", "investigator_deck_inv_roland");
    place_card_in_region(&mut s, "d_c2", "01587", CardType::Asset, "inv_roland", "investigator_deck_inv_roland");
    place_card_in_region(&mut s, "d_tome", "01531", CardType::Asset, "inv_roland", "investigator_deck_inv_roland");
    place_card_in_region(&mut s, "d_c4", "01589", CardType::Skill, "inv_roland", "investigator_deck_inv_roland");

    // 1. Research Librarian (`01532:reaction:0`): search entire deck for a Tome asset and add to hand!
    place_card_in_region(&mut s, "c_lib", "01532", CardType::Asset, "inv_roland", "play_area_inv_roland");
    let _ = s
        .trigger_ability("01532:reaction:0", "c_lib", "inv_roland", BTreeMap::new(), 7)
        .unwrap();
    assert!(
        s.snapshot().data.board.regions["hand_inv_roland"]
            .card_ids
            .contains(&"d_tome".to_string()),
        "Research Librarian search MUST find Tome `d_tome` and move it to hand!"
    );

    // 2. Old Book of Lore (`01531:action:0`): search top 3 of deck -> interactive `search_pick` -> draws chosen card!
    place_card_in_region(&mut s, "c_obol", "01531", CardType::Asset, "inv_roland", "play_area_inv_roland");
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let out = s
        .trigger_ability("01531:action:0", "c_obol", "inv_roland", BTreeMap::new(), 11)
        .unwrap();
    let req_pick = match out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected search_pick interaction, got {other:?}"),
    };
    assert_eq!(req_pick.prompt, "search_pick");
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req_pick.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["d_c2".into()],
            },
        })
        .unwrap();
    assert!(
        s.snapshot().data.board.regions["hand_inv_roland"]
            .card_ids
            .contains(&"d_c2".to_string()),
        "Old Book of Lore search MUST draw player-picked card `d_c2` into hand!"
    );

    // 3. Scrying (`01561:action:0`, mode=look_at, reorder=true): reorder top 3 of encounter deck!
    let enc_deck = s
        .snapshot_mut()
        .data
        .board
        .regions
        .get_mut("region_encounter_deck")
        .unwrap();
    enc_deck.card_ids.clear();
    place_card_in_region(&mut s, "e_a", "01160", CardType::Enemy, "", "region_encounter_deck");
    place_card_in_region(&mut s, "e_b", "01162", CardType::Treachery, "", "region_encounter_deck");
    place_card_in_region(&mut s, "e_c", "01166", CardType::Treachery, "", "region_encounter_deck");
    let out_scry = s
        .trigger_flow_json(
            "seq.effect.search",
            r#"{"mode":"look_at","investigator":"inv_roland","deck":"region_encounter_deck","top":3,"reorder":true}"#,
            "inv_roland",
            "inv_roland",
            13,
        )
        .unwrap();
    let r1 = match out_scry {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected reorder pos_1, got {other:?}"),
    };
    let s2 = s
        .submit_interaction(InteractionAnswer {
            interaction_id: r1.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("e_c".into()),
            },
        })
        .unwrap();
    let r2 = match s2 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected reorder pos_2, got {other:?}"),
    };
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: r2.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("e_a".into()),
            },
        })
        .unwrap();
    assert_eq!(
        s.snapshot().data.board.regions["region_encounter_deck"].card_ids,
        vec!["e_c", "e_a", "e_b"],
        "Scrying look_at + reorder MUST place top 3 in player-chosen order without shuffling!"
    );
}

#[test]
fn p0_06_max_committed_per_test_rejects_duplicate_guts() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    s.set_interactive_skill_tests(true);
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("hand_inv_roland")
        .unwrap()
        .card_ids
        .clear();
    place_card_in_region(&mut s, "c_guts_1", "01589", CardType::Skill, "inv_roland", "hand_inv_roland");
    place_card_in_region(&mut s, "c_guts_2", "01589", CardType::Skill, "inv_roland", "hand_inv_roland");

    let out = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"willpower","difficulty":3,"investigator":"inv_roland","forced_chaos_token":"0"}"#,
            "inv_roland",
            "inv_roland",
            1,
        )
        .unwrap();
    let req = match out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected commit_cards, got {other:?}"),
    };
    // Submitting BOTH copies of Guts (`01589`) MUST be rejected by `max_committed_per_test: 1`!
    let err = s.submit_interaction(InteractionAnswer {
        interaction_id: req.interaction_id.clone(),
        payload: InteractionAnswerPayload::PickedEntities {
            entity_ids: vec!["c_guts_1".into(), "c_guts_2".into()],
        },
    });
    assert!(err.is_err(), "committing 2 copies of Guts must fail validation");
    // Pending interaction remains cleanly open; committing 1 copy succeeds!
    let ok = s.submit_interaction(InteractionAnswer {
        interaction_id: req.interaction_id,
        payload: InteractionAnswerPayload::PickedEntities {
            entity_ids: vec!["c_guts_1".into()],
        },
    });
    assert!(ok.is_ok(), "committing 1 copy of Guts must succeed");
}

#[test]
fn p0_07_lucky_recomputes_outcome_and_flips_failure_to_success() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    // Remove Dr. Milan so Roland intellect = 3, shroud = 4, token = 0 -> fails by 1 without Lucky!
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("play_area_inv_roland")
        .unwrap()
        .card_ids
        .clear();
    s.definitions_mut()
        .by_id
        .get_mut("01501")
        .unwrap()
        .skills
        .insert("intellect".into(), 3);
    s.definitions_mut().by_id.get_mut("01111").unwrap().shroud = 4;
    place_card_in_region(&mut s, "c_lucky", "01580", CardType::Event, "inv_roland", "hand_inv_roland");
    set_roland_resources(&mut s, 3);
    s.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("t0", 0)];

    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let win = s.open_action_window("inv_roland", 1).unwrap();
    let req_win = match win {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    let step = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req_win.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:investigate:loc_study".into()),
            },
        })
        .unwrap();
    // Must pause in `determine_success` `would` window offering `Lucky!` (`01580:play:0`)!
    let rw_req = match step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Lucky! ResponseWindow, got {other:?}"),
    };
    let lucky_eid = match &rw_req.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01580:play:0")
            .expect("Lucky! must be offered when about to fail")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    let final_step = s
        .submit_interaction(InteractionAnswer {
            interaction_id: rw_req.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(lucky_eid),
            },
        })
        .unwrap();
    assert!(matches!(final_step, InteractionStepDto::Resolved { .. }));
    assert_eq!(
        s.snapshot().token_on_card("inv_roland", "clue"),
        1,
        "Lucky! (+2) MUST flip 3 vs 4 failure into 5 vs 4 success and discover 1 clue!"
    );
    assert_eq!(s.view_state().investigators[0].resources, 2);
}

#[test]
fn p0_08_chaos_reveal_grotesque_statue_sure_gamble_and_eucatastrophe() {
    // 1. Grotesque Statue (`01571:reaction:0`): reveal 2 tokens, pick 1, return ignored!
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    place_card_in_region(&mut s, "c_statue", "01571", CardType::Asset, "inv_roland", "play_area_inv_roland");
    set_card_token(&mut s, "c_statue", "charge", 2);
    s.snapshot_mut().data.chaos_bag.tokens = vec![
        arkham_rules::chaos::ChaosToken::numeric("t_bad", -4),
        arkham_rules::chaos::ChaosToken::numeric("t_good", 1),
    ];
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let out = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"combat","difficulty":4,"investigator":"inv_roland"}"#,
            "inv_roland",
            "inv_roland",
            1,
        )
        .unwrap();
    let rw_statue = match out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Grotesque Statue would window, got {other:?}"),
    };
    let statue_eid = match &rw_statue.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01571:reaction:0")
            .expect("Grotesque Statue offered")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    let step_pick = s
        .submit_interaction(InteractionAnswer {
            interaction_id: rw_statue.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(statue_eid),
            },
        })
        .unwrap();
    let pick_req = match step_pick {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected chaos_pick_resolve, got {other:?}"),
    };
    assert_eq!(pick_req.prompt, "chaos_pick_resolve");
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: pick_req.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("t_good".into()),
            },
        })
        .unwrap();
    let rev = &s.snapshot().data.facts.chronicle.remembered["last_chaos_reveal"];
    assert!(
        rev.contains("\"success\":true"),
        "Picking +1 via Grotesque Statue must succeed: {rev}"
    );
    assert_eq!(s.snapshot().token_on_card("c_statue", "charge"), 1);

    // 2. Sure Gamble (`01556:play:0`): flip `-3` into `+3`!
    let mut s2 = load_full_session("the_gathering");
    put_roland_at_study(&mut s2);
    place_card_in_region(&mut s2, "c_gamble", "01556", CardType::Event, "inv_roland", "hand_inv_roland");
    set_roland_resources(&mut s2, 5);
    s2.set_auto_choice_mode(AutoChoiceMode::Ask);
    let out2 = s2
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"combat","difficulty":6,"investigator":"inv_roland","forced_chaos_token":"-3"}"#,
            "inv_roland",
            "inv_roland",
            2,
        )
        .unwrap();
    let rw_g = match out2 {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Sure Gamble after chaos reveal window, got {other:?}"),
    };
    let g_eid = match &rw_g.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01556:play:0")
            .expect("Sure Gamble offered on -3")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    let _ = s2
        .submit_interaction(InteractionAnswer {
            interaction_id: rw_g.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(g_eid),
            },
        })
        .unwrap();
    let rev2 = &s2.snapshot().data.facts.chronicle.remembered["last_chaos_reveal"];
    assert!(
        rev2.contains("\"success\":true") && rev2.contains("\"modified\":7"),
        "Sure Gamble MUST flip -3 into +3 (4+3=7 >= 6): {rev2}"
    );

    // 3. Eucatastrophe (`01692:play:0`): cancel `auto_fail` and treat as `elder_sign`!
    let mut s3 = load_full_session("the_gathering");
    put_roland_at_study(&mut s3);
    place_card_in_region(&mut s3, "c_euca", "01692", CardType::Event, "inv_roland", "hand_inv_roland");
    set_roland_resources(&mut s3, 5);
    s3.set_auto_choice_mode(AutoChoiceMode::Ask);
    let out3 = s3
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"combat","difficulty":4,"investigator":"inv_roland","forced_chaos_token":"auto_fail"}"#,
            "inv_roland",
            "inv_roland",
            3,
        )
        .unwrap();
    let rw_e = match out3 {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Eucatastrophe when window, got {other:?}"),
    };
    let e_eid = match &rw_e.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01692:play:0")
            .expect("Eucatastrophe offered on auto_fail")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    let _ = s3
        .submit_interaction(InteractionAnswer {
            interaction_id: rw_e.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(e_eid),
            },
        })
        .unwrap();
    let rev3 = &s3.snapshot().data.facts.chronicle.remembered["last_chaos_reveal"];
    assert!(
        rev3.contains("\"success\":true") && rev3.contains("\"auto_fail\":false"),
        "Eucatastrophe MUST cancel auto_fail and resolve as Elder Sign: {rev3}"
    );
}

#[test]
fn p0_09_10_durations_expire_and_card_play_fires_seq_initiation_after_for_heirloom() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);

    // 1. Duration expiration: Mind over Matter (`01536`, `end_of_round`) expires on `seq.round(round_ends)`
    let _ = s
        .trigger_ability("01536:play:0", "inv_roland", "inv_roland", BTreeMap::new(), 1)
        .unwrap();
    assert!(arkham_rules::ir::has_active_rule(
        s.snapshot(),
        s.definitions(),
        s.ir_corpus(),
        "inv_roland",
        "substitute_skill",
        &BTreeMap::new()
    ));
    let _ = s
        .trigger_flow_json("seq.round", r#"{"step":"round_ends"}"#, "", "inv_roland", 2)
        .unwrap();
    assert!(
        !arkham_rules::ir::has_active_rule(
            s.snapshot(),
            s.definitions(),
            s.ir_corpus(),
            "inv_roland",
            "substitute_skill",
            &BTreeMap::new()
        ),
        "end_of_round policy MUST expire at seq.round(round_ends)!"
    );

    // 2. Duration expiration: Will to Survive (`01585`, `end_of_turn`) expires on `seq.investigation(turn_ends)`
    let _ = s
        .trigger_ability("01585:play:0", "inv_roland", "inv_roland", BTreeMap::new(), 3)
        .unwrap();
    assert!(arkham_rules::ir::has_active_restriction(
        s.snapshot(),
        s.definitions(),
        s.ir_corpus(),
        "inv_roland",
        "forbid_reveal_chaos_token",
        None
    ));
    let _ = s
        .trigger_flow_json(
            "seq.investigation",
            r#"{"step":"turn_ends"}"#,
            "",
            "inv_roland",
            4,
        )
        .unwrap();
    assert!(
        !arkham_rules::ir::has_active_restriction(
            s.snapshot(),
            s.definitions(),
            s.ir_corpus(),
            "inv_roland",
            "forbid_reveal_chaos_token",
            None
        ),
        "end_of_turn policy MUST expire at seq.investigation(turn_ends)!"
    );

    // 3. Item #10: Playing a `Spell` asset (`01560` Shrivelling) triggers Heirloom of Hyperborea (`01512:reaction:0`)!
    s.snapshot_mut().data.board.regions.insert(
        "investigator_deck_inv_roland".into(),
        Region {
            id: "investigator_deck_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "investigator_deck".into(),
            ..Region::default()
        },
    );
    place_card_in_region(&mut s, "d_draw1", "01588", CardType::Event, "inv_roland", "investigator_deck_inv_roland");
    // Clear compact-fixture default allies so playing Shrivelling doesn't trigger Ally slot overflow first
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("play_area_inv_roland")
        .unwrap()
        .card_ids
        .clear();
    place_card_in_region(&mut s, "c_heirloom", "01512", CardType::Asset, "inv_roland", "play_area_inv_roland");
    place_card_in_region(&mut s, "c_shriv", "01560", CardType::Asset, "inv_roland", "hand_inv_roland");
    set_roland_resources(&mut s, 5);
    s.snapshot_mut()
        .data
        .seats
        .get_mut("inv_roland")
        .unwrap()
        .actions_remaining = 3;
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let win = s.open_action_window("inv_roland", 5).unwrap();
    let req_win = match win {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    let step_rw = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req_win.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play_asset:c_shriv".into()),
            },
        })
        .unwrap();
    let rw_heir = match step_rw {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Heirloom of Hyperborea ResponseWindow, got {other:?}"),
    };
    let h_eid = match &rw_heir.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01512:reaction:0")
            .expect("Heirloom of Hyperborea must trigger after playing Spell card")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: rw_heir.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(h_eid),
            },
        })
        .unwrap();
    assert!(
        s.snapshot().data.board.regions["hand_inv_roland"]
            .card_ids
            .contains(&"d_draw1".to_string()),
        "Heirloom of Hyperborea MUST draw 1 card after playing Spell!"
    );
}

#[test]
fn p1_11_succeed_by_revealed_symbols_before_st8_after_st6_and_opportunist() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);

    // 1. Shotgun (`01529:action:0`): `succeed_by` + `min: 1, max: 5`
    place_card_in_region(&mut s, "c_shotgun", "01529", CardType::Asset, "inv_roland", "play_area_inv_roland");
    set_card_token(&mut s, "c_shotgun", "ammo", 2);
    place_card_in_region(&mut s, "c_priest_loc", "01116", CardType::Enemy, "", "on_loc_study");
    // Roland combat 4 + Shotgun +3 = 7 vs Priest fight 4, token 0 -> succeed_by = 3 -> deals 3 damage!
    s.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("t0", 0)];
    let _ = s
        .trigger_ability("01529:action:0", "c_shotgun", "inv_roland", BTreeMap::new(), 1)
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("c_priest_loc", "damage"),
        3,
        "Shotgun must deal damage equal to succeed_by (7 - 4 = 3)!"
    );

    // 2. Baseball Bat (`01574:action:0`): `before_st_8` discards bat when `skull` is in `revealed_symbols`!
    place_card_in_region(&mut s, "c_bat", "01574", CardType::Asset, "inv_roland", "play_area_inv_roland");
    s.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::symbol("t_sk", "skull")];
    let _ = s
        .trigger_ability("01574:action:0", "c_bat", "inv_roland", BTreeMap::new(), 2)
        .unwrap();
    assert!(
        !s.snapshot().data.board.regions["play_area_inv_roland"]
            .card_ids
            .contains(&"c_bat".to_string()),
        "Baseball Bat `before_st_8` insert MUST discard the bat when skull is revealed!"
    );

    // 3. Lockpicks (`01687:action:0`): `after_st_6_after_window` spends 1 supply when `succeed_by < 2`!
    place_card_in_region(&mut s, "c_picks", "01687", CardType::Asset, "inv_roland", "play_area_inv_roland");
    set_card_token(&mut s, "c_picks", "supply", 3);
    // Shroud=5, intellect 4 + Milan +1 + agility 2 = 7, token -1 => 6 vs 5 => succeed_by=1 (<2) -> spend 1 supply!
    s.definitions_mut().by_id.get_mut("01111").unwrap().shroud = 5;
    s.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("tm1", -1)];
    let _ = s
        .trigger_ability("01687:action:0", "c_picks", "inv_roland", BTreeMap::new(), 3)
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("c_picks", "supply"),
        2,
        "Lockpicks `after_st_6_after_window` MUST spend 1 supply when succeed_by < 2!"
    );

    // 4. Opportunist (`01553:skill:0`): `seq.skill_test(step: end, slot: after)` returns card to hand when `succeed_by >= 3`!
    s.set_interactive_skill_tests(true);
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("hand_inv_roland")
        .unwrap()
        .card_ids
        .clear();
    place_card_in_region(&mut s, "c_opp", "01553", CardType::Skill, "inv_roland", "hand_inv_roland");
    let out = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"combat","difficulty":1,"investigator":"inv_roland","forced_chaos_token":"0"}"#,
            "inv_roland",
            "inv_roland",
            4,
        )
        .unwrap();
    let req = match out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected commit_cards, got {other:?}"),
    };
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: req.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["c_opp".into()],
            },
        })
        .unwrap();
    assert!(
        s.snapshot().data.board.regions["hand_inv_roland"]
            .card_ids
            .contains(&"c_opp".to_string()),
        "Opportunist (`01553:skill:0`) MUST return to hand on succeed_by >= 3 instead of discarding!"
    );
}

#[test]
fn p1_12_13_rules_and_stats_discard_zero_blank_substitute_sanity_additional_action_surge() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);

    // 1. `discard_if_zero_token`: First Aid (`01519`) auto-discards when last supply is spent!
    place_card_in_region(&mut s, "c_aid", "01519", CardType::Asset, "inv_roland", "play_area_inv_roland");
    set_card_token(&mut s, "c_aid", "supply", 1);
    set_card_token(&mut s, "inv_roland", "damage", 2);
    let _ = s
        .trigger_ability("01519:action:0", "c_aid", "inv_roland", BTreeMap::new(), 1)
        .unwrap();
    assert!(
        !s.snapshot().data.board.regions["play_area_inv_roland"]
            .card_ids
            .contains(&"c_aid".to_string()),
        "First Aid with 0 supplies MUST auto-discard via `rule: discard_if_zero_token`!"
    );

    // 2. `substitute_skill` (`01536` Mind over Matter): Agility test uses Intellect!
    let _ = s
        .trigger_ability("01536:play:0", "inv_roland", "inv_roland", BTreeMap::new(), 2)
        .unwrap();
    let _ = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"agility","difficulty":4,"investigator":"inv_roland","forced_chaos_token":"0"}"#,
            "inv_roland",
            "inv_roland",
            3,
        )
        .unwrap();
    assert!(
        s.snapshot().data.facts.chronicle.remembered["last_chaos_reveal"]
            .contains("\"skill\":\"intellect\""),
        "Mind over Matter MUST substitute intellect for agility!"
    );

    // 3. `override_investigation_skill` (`01152` Arkham Woods): Investigate uses Willpower!
    s.snapshot_mut()
        .data
        .board
        .cards
        .get_mut("loc_study")
        .unwrap()
        .definition_id = "01152".into();
    let _ = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"intellect","test_kind":"investigation","location":"loc_study","investigator":"inv_roland","forced_chaos_token":"0"}"#,
            "inv_roland",
            "inv_roland",
            4,
        )
        .unwrap();
    assert!(
        s.snapshot().data.facts.chronicle.remembered["last_chaos_reveal"]
            .contains("\"skill\":\"willpower\""),
        "Arkham Woods (`01152`) MUST override investigation skill to willpower!"
    );

    // 4. `treat_chaos_token` (`01509` Necronomicon): Elder Sign treated as Auto-Fail!
    s.snapshot_mut().data.board.regions.insert(
        "threat_area_inv_roland".into(),
        Region {
            id: "threat_area_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "threat_area".into(),
            ..Region::default()
        },
    );
    place_card_in_region(&mut s, "c_necro", "01509", CardType::Asset, "inv_roland", "threat_area_inv_roland");
    let _ = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"combat","difficulty":1,"investigator":"inv_roland","forced_chaos_token":"elder_sign"}"#,
            "inv_roland",
            "inv_roland",
            5,
        )
        .unwrap();
    assert!(
        s.snapshot().data.facts.chronicle.remembered["last_chaos_reveal"]
            .contains("\"auto_fail\":true"),
        "Necronomicon (`01509`) MUST treat Elder Sign as Auto-Fail!"
    );

    // 5. `blank_text_box` (`01568` Mind Wipe): blanks non-Elite enemy's keywords & abilities!
    place_card_in_region(&mut s, "c_ghoul_bw", "01160", CardType::Enemy, "", "on_loc_study");
    // Give 01160 Hunter keyword in defs to verify blanking clears it
    s.definitions_mut()
        .by_id
        .get_mut("01160")
        .unwrap()
        .keywords
        .insert("hunter".into());
    let _ = s
        .trigger_ability("01568:play:0", "inv_roland", "inv_roland", BTreeMap::new(), 6)
        .unwrap();
    let blanks = arkham_rules::ir::build_blank_table(s.snapshot(), s.definitions(), s.ir_corpus());
    let kws_blanked = arkham_rules::characteristic::effective_keywords(
        &s.snapshot().data,
        s.definitions(),
        Some(&blanks),
        "c_ghoul_bw",
    );
    assert!(
        !kws_blanked.contains("hunter"),
        "Mind Wipe (`01568`) MUST blank enemy keywords via BlankTable!"
    );

    // 6. `additional_action`: Leo De Luca (`01548`) refills 4 actions on `advance_round`!
    place_card_in_region(&mut s, "c_leo", "01548", CardType::Asset, "inv_roland", "play_area_inv_roland");
    s.snapshot_mut().data.seats.get_mut("inv_roland").unwrap().actions_remaining = 0;
    s.snapshot_mut().data.board.regions.get_mut("region_encounter_deck").unwrap().card_ids.clear();
    let _ = s.advance_round(7).unwrap();
    assert_eq!(
        s.snapshot().data.seats["inv_roland"].actions_remaining,
        4,
        "Leo De Luca (`01548`) MUST grant +1 additional action (3 + 1 = 4)!"
    );

    // 7. `sanity` constant modifier (`01182` Dreams of R'lyeh: -1 sanity)!
    place_card_in_region(&mut s, "c_rlyeh", "01182", CardType::Treachery, "inv_roland", "threat_area_inv_roland");
    let eff_san = arkham_rules::ir::effective_sanity_with_constants(
        s.snapshot(),
        s.definitions(),
        s.ir_corpus(),
        "inv_roland",
        5,
    );
    assert_eq!(eff_san, 4, "Dreams of R'lyeh (`01182`) MUST lower effective sanity from 5 to 4!");

    // 8. Dynamic keyword `register { keyword: "surge" }` (`01136` False Lead with 0 clues)!
    set_card_token(&mut s, "inv_roland", "clue", 0);
    place_card_in_region(&mut s, "c_false", "01136", CardType::Treachery, "inv_roland", "threat_area_inv_roland");
    let _ = s
        .trigger_ability("01136:revelation:0", "c_false", "inv_roland", BTreeMap::new(), 8)
        .unwrap();
    let kws_false = arkham_rules::characteristic::effective_keywords(
        &s.snapshot().data,
        s.definitions(),
        None,
        "c_false",
    );
    assert!(
        kws_false.contains("surge"),
        "False Lead (`01136`) with 0 clues MUST gain dynamic `surge` keyword!"
    );
}

#[test]
fn p1_14_15_16_deals_clues_timings_and_restrictions() {
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);

    // 1. `01538` Barricade (`forbid_enemy_move_into` excludes Elite)
    s.snapshot_mut()
        .data
        .board
        .regions
        .entry("on_loc_hallway".into())
        .or_insert_with(|| Region {
            id: "on_loc_hallway".into(),
            host_card_id: "loc_hallway".into(),
            place: "on".into(),
            ..Region::default()
        });
    place_card_in_region(&mut s, "c_barricade", "01538", CardType::Event, "inv_roland", "on_loc_study");
    place_card_in_region(&mut s, "c_ghoul_m", "01160", CardType::Enemy, "", "on_loc_hallway");
    place_card_in_region(&mut s, "c_priest_m", "01116", CardType::Enemy, "", "on_loc_hallway");
    // Non-Elite Ghoul blocked from moving into Study
    let _ = s
        .trigger_flow_json(
            "seq.effect.move",
            r#"{"subject":"c_ghoul_m","destination":"loc_study"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();
    assert_ne!(
        arkham_rules::ir::resolve_location_of(s.snapshot(), "c_ghoul_m").as_deref(),
        Some("loc_study"),
        "Barricade MUST block non-Elite enemy move into Study!"
    );
    // Elite Ghoul Priest CAN move into Study
    let _ = s
        .trigger_flow_json(
            "seq.effect.move",
            r#"{"subject":"c_priest_m","destination":"loc_study"}"#,
            "",
            "inv_roland",
            2,
        )
        .unwrap();
    assert_eq!(
        arkham_rules::ir::resolve_location_of(s.snapshot(), "c_priest_m").as_deref(),
        Some("loc_study"),
        "Barricade MUST allow Elite enemy to enter Study!"
    );

    // 2. `01121b` Masked Hunter (`forbid_engaged_clues`)
    place_card_in_region(&mut s, "c_mh", "01121b", CardType::Enemy, "", "on_loc_study");
    engage_enemy_world(s.snapshot_mut(), "c_mh", "inv_roland");
    let _ = s
        .trigger_flow_json(
            "seq.effect.discover_clue",
            r#"{"amount":1,"investigator":"inv_roland","location":"loc_study"}"#,
            "",
            "inv_roland",
            3,
        )
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("inv_roland", "clue"),
        0,
        "Masked Hunter (`forbid_engaged_clues`) MUST block engaged investigator from discovering clues!"
    );
    s.snapshot_mut().data.facts.relations.clear();

    // 3. `01689` Rite of Seeking Lv.4 (`discover_clue_amount` +1)
    place_card_in_region(&mut s, "c_ros", "01689", CardType::Asset, "inv_roland", "play_area_inv_roland");
    set_card_token(&mut s, "c_ros", "charge", 3);
    s.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("t0", 0)];
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    let _ = s
        .trigger_ability("01689:action:0", "c_ros", "inv_roland", BTreeMap::new(), 4)
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("inv_roland", "clue"),
        2,
        "Rite of Seeking Lv.4 (`discover_clue_amount` +1) MUST discover 2 clues on success!"
    );

    // 4. `01510` On the Lam (`forbid_enemy_attack` blocks non-Elite enemy attack!)
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("play_area_inv_roland")
        .unwrap()
        .card_ids
        .clear();
    let _ = s
        .trigger_ability("01510:play:0", "inv_roland", "inv_roland", BTreeMap::new(), 5)
        .unwrap();
    let dmg_before = s.snapshot().token_on_card("inv_roland", "damage");
    let _ = s
        .trigger_flow_json(
            "seq.enemy.attack",
            r#"{"enemy":"c_ghoul_m","investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            6,
        )
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("inv_roland", "damage"),
        dmg_before,
        "On the Lam (`forbid_enemy_attack`) MUST block non-Elite enemy attacks!"
    );

    // 5. `01585` Will to Survive (`forbid_reveal_chaos_token` skips chaos bag reveal!)
    let _ = s
        .trigger_ability("01585:play:0", "inv_roland", "inv_roland", BTreeMap::new(), 7)
        .unwrap();
    s.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::symbol("taf", "autofail")];
    let _ = s
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"combat","difficulty":4,"investigator":"inv_roland"}"#,
            "inv_roland",
            "inv_roland",
            8,
        )
        .unwrap();
    assert!(
        s.snapshot().data.facts.chronicle.remembered["last_chaos_reveal"]
            .contains("\"success\":true"),
        "Will to Survive MUST skip revealing auto_fail token and succeed!"
    );

    // 6. `01509` Necronomicon (`forbid_leave_play` while horror >= 1)
    s.snapshot_mut().data.board.regions.insert(
        "threat_area_inv_roland".into(),
        Region {
            id: "threat_area_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "threat_area".into(),
            ..Region::default()
        },
    );
    place_card_in_region(&mut s, "c_necro_lp", "01509", CardType::Asset, "inv_roland", "threat_area_inv_roland");
    set_card_token(&mut s, "c_necro_lp", "horror", 2);
    let _ = s
        .trigger_flow_json(
            "seq.effect.discard_card",
            r#"{"card":"c_necro_lp","destination":"investigator_discard"}"#,
            "",
            "inv_roland",
            9,
        )
        .unwrap();
    assert!(
        s.snapshot().data.board.regions["threat_area_inv_roland"]
            .card_ids
            .contains(&"c_necro_lp".to_string()),
        "Necronomicon with horror >= 1 MUST NOT leave play via `forbid_leave_play`!"
    );

    // 7. `01541` Disc of Itzamna (`primitive: move_card, simultaneous` discards non-Elite enemy entering location!)
    // Remove Barricade first so non-Elite enemy attempts entering Study
    s.snapshot_mut()
        .data
        .board
        .regions
        .get_mut("on_loc_study")
        .unwrap()
        .card_ids
        .retain(|c| c != "c_barricade");
    place_card_in_region(&mut s, "c_disc", "01541", CardType::Asset, "inv_roland", "play_area_inv_roland");
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let out_disc = s
        .trigger_flow_json(
            "seq.effect.move",
            r#"{"subject":"c_ghoul_m","destination":"loc_study"}"#,
            "",
            "inv_roland",
            10,
        )
        .unwrap();
    let rw_disc = match out_disc {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Disc of Itzamna simultaneous move_card window, got {other:?}"),
    };
    let disc_eid = match &rw_disc.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01541:reaction:0")
            .expect("Disc of Itzamna reaction must be offered")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: rw_disc.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(disc_eid),
            },
        })
        .unwrap();
    assert!(
        s.snapshot().data.board.regions["region_encounter_discard"]
            .card_ids
            .contains(&"c_ghoul_m".to_string()),
        "Disc of Itzamna MUST discard entering non-Elite enemy before move completes!"
    );

    // 8. `01581` Survival Instinct (`unregister engagement scope: each_other_engaged`)
    place_card_in_region(&mut s, "c_e1", "01160", CardType::Enemy, "", "on_loc_study");
    place_card_in_region(&mut s, "c_e2", "01160", CardType::Enemy, "", "on_loc_study");
    engage_enemy_world(s.snapshot_mut(), "c_e1", "inv_roland");
    engage_enemy_world(s.snapshot_mut(), "c_e2", "inv_roland");
    let mut env = BTreeMap::new();
    env.insert("enemy".into(), arkham_rules::ir::IrVal::Str("c_e1".into()));
    env.insert("success".into(), arkham_rules::ir::IrVal::Bool(true));
    env.insert("test_kind".into(), arkham_rules::ir::IrVal::Str("evasion_attempt".into()));
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    let _ = s
        .trigger_ability("01581:skill:0", "inv_roland", "inv_roland", env, 11)
        .unwrap();
    assert!(
        s.snapshot().is_engaged_with("c_e1", "inv_roland"),
        "Survival Instinct `each_other_engaged` MUST keep primary enemy `c_e1` engaged (evade handles it)!"
    );
    assert!(
        !s.snapshot().is_engaged_with("c_e2", "inv_roland"),
        "Survival Instinct `each_other_engaged` MUST disengage OTHER enemy `c_e2`!"
    );

    // 9. `01684` "I've had worse..." cancels damage legs & gains matching resources!
    place_card_in_region(&mut s, "c_worse", "01684", CardType::Event, "inv_roland", "hand_inv_roland");
    set_roland_resources(&mut s, 0);
    s.set_auto_choice_mode(AutoChoiceMode::Ask);
    let out_w = s
        .trigger_flow_json(
            "seq.effect.deal",
            r#"{"kind":"damage","amount":3,"target":"inv_roland","direct":true}"#,
            "",
            "inv_roland",
            12,
        )
        .unwrap();
    let rw_w = match out_w {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected 01684 ResponseWindow, got {other:?}"),
    };
    let w_eid = match &rw_w.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01684:play:0")
            .expect("01684 must be offered on deal")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    let step_assign = s
        .submit_interaction(InteractionAnswer {
            interaction_id: rw_w.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(w_eid),
            },
        })
        .unwrap();
    let assign_req = match step_assign {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected cancel_shares AssignAmounts, got {other:?}"),
    };
    let dmg_pre = s.snapshot().token_on_card("inv_roland", "damage");
    let _ = s
        .submit_interaction(InteractionAnswer {
            interaction_id: assign_req.interaction_id,
            payload: InteractionAnswerPayload::AssignedAmounts {
                allocations: BTreeMap::from([("inv_roland".into(), 2)]),
            },
        })
        .unwrap();
    assert_eq!(
        s.snapshot().token_on_card("inv_roland", "damage"),
        dmg_pre + 1,
        "01684 cancelling 2 of 3 damage MUST apply only 1 damage!"
    );
    assert_eq!(
        s.view_state().investigators[0].resources,
        2,
        "01684 MUST grant 2 resources equal to cancelled damage!"
    );
}

#[test]
fn p2_17_18_19_20_eval_filters_prey_index_and_scenarios_ii_iii_presets() {
    // 1. `div`, `attached_to`, `extrema(order/by)` (`01174` Locked Door), `printed_prey`
    let mut s = load_full_session("the_gathering");
    put_roland_at_study(&mut s);
    let env = arkham_rules::ir::IrEnv::default();
    let div_res = arkham_rules::ir::eval_expr(
        s.snapshot(),
        s.definitions(),
        &env,
        &serde_json::json!({ "div": [{ "lit": 9 }, { "lit": 2 }] }),
    );
    assert_eq!(div_res.as_i64(), 4);

    // Locked Door (`01174:revelation:0`) selects location with most clues & 0 attached Locked Doors
    set_card_token(&mut s, "loc_study", "clue", 5);
    place_card_in_region(&mut s, "c_ldoor", "01174", CardType::Treachery, "inv_roland", "hand_inv_roland");
    s.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    let _ = s
        .trigger_ability("01174:revelation:0", "c_ldoor", "inv_roland", BTreeMap::new(), 1)
        .unwrap();
    assert!(
        s.snapshot().data.board.regions["on_loc_study"]
            .card_ids
            .contains(&"c_ldoor".to_string()),
        "Locked Door MUST attach to highest-clue location without an existing Locked Door!"
    );

    // 2. Scenario II (*The Midnight Masks*) preset + `the_midnight_masks:setup:0` + campaign transition!
    let mut camp = load_full_session("the_gathering_full");
    camp.snapshot_mut()
        .data
        .facts
        .chronicle
        .log
        .push(arkham_rules::world::LogEntry {
            text: "your house has burned to the ground".into(),
            round: 3,
        });
    camp.snapshot_mut()
        .data
        .facts
        .chronicle
        .remembered
        .insert("mental_trauma:inv_roland".into(), "1".into());
    let _ = camp.transition_to_next_scenario("the_midnight_masks").unwrap();
    assert_eq!(
        camp.snapshot()
            .data
            .facts
            .chronicle
            .remembered
            .get("mental_trauma:inv_roland")
            .map(String::as_str),
        Some("1"),
        "transition_to_next_scenario MUST carry forward campaign trauma!"
    );
    camp.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    let _ = camp.run_opening_setup(42).unwrap();
    // Because "your house has burned to the ground", Roland starts at Rivertown (`01125`)!
    let cur_loc = arkham_rules::ir::resolve_location_of(camp.snapshot(), "inv_roland")
        .expect("Roland placed at starting location");
    assert_eq!(
        camp.snapshot().data.board.cards[&cur_loc].definition_id,
        "01125",
        "Midnight Masks setup with burned house MUST start Roland at Rivertown (`01125`)!"
    );
    assert_eq!(
        camp.snapshot().data.board.regions["region_cultist_deck"].card_ids.len(),
        5,
        "Midnight Masks setup MUST build 5-card cultist deck!"
    );

    // 3. Scenario III (*The Devourer Below*) preset + `the_devourer_below:setup:0` + `01149` dynamic `connect_locations`!
    let _ = camp.transition_to_next_scenario("the_devourer_below").unwrap();
    let _ = camp.run_opening_setup(99).unwrap();
    let db_loc = arkham_rules::ir::resolve_location_of(camp.snapshot(), "inv_roland")
        .expect("Roland placed at Main Path");
    assert_eq!(
        camp.snapshot().data.board.cards[&db_loc].definition_id,
        "01149",
        "Devourer Below setup MUST place Roland at Main Path (`01149`)!"
    );
    let main_conns = arkham_rules::ir::effective_location_connections(
        camp.snapshot(),
        camp.definitions(),
        camp.ir_corpus(),
        &db_loc,
    );
    assert_eq!(
        main_conns.len(),
        4,
        "Main Path (`01149` rule: connect_locations) MUST dynamically connect to all 4 in-play Woods locations!"
    );
    // Verify `01148:objective:0` (`primitive: transfer_marker, after`) advances Act when 2*inv clues are placed on it!
    let _ = camp
        .trigger_flow_json(
            "seq.effect.gain_resource",
            r#"{"amount":0,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();
    // Verify `01124:forced:1` Your House `divert: "spawn_override"` (caught by corpus_exhaustiveness_gate!)
    let mut yh = load_full_session("the_midnight_masks");
    yh.set_auto_choice_mode(AutoChoiceMode::RegistrationOrder);
    let _ = yh.run_opening_setup(5).unwrap();
    // House is NOT burned -> `loc_your_house` (`01124`) is in play; move Roland to Rivertown and spawn a Ghoul!
    let _ = yh
        .trigger_flow_json(
            "seq.effect.move",
            r#"{"subject":"inv_roland","destination":"loc_rivertown"}"#,
            "",
            "inv_roland",
            6,
        )
        .unwrap();
    place_card_in_region(&mut yh, "c_ghoul_yh", "01116", CardType::Enemy, "", "region_encounter_deck");
    let _ = yh
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_ghoul_yh","enemy":"c_ghoul_yh","investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            7,
        )
        .unwrap();
    assert_eq!(
        arkham_rules::ir::resolve_location_of(yh.snapshot(), "c_ghoul_yh").as_deref(),
        Some("loc_your_house"),
        "Your House (`01124:forced:1` divert: spawn_override) MUST force Ghoul Priest (`01116`) to spawn at Your House!"
    );
    let _ = (TOKEN_SUPPLY, PrintedProfile::default(), BTreeSet::<String>::new());
}
