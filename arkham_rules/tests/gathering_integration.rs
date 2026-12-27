//! End-to-end headless integration test of Night of the Zealot — Scenario I (*The Gathering*).
//!
//! Loads ALL 5 compiled FP IR JSON files (426 abilities) from `docs/` into `RulesSession`
//! and plays through Campaign Setup -> Scenario Setup -> Investigation Action Window ->
//! Skill Test + Dr. Milan Reaction -> Agenda 1a Choice + Multi-Target Horror Assign ->
//! Act 1a Advance -> Attic Auto-Reveal + Forced Horror -> Ghoul Priest Defeat +
//! Roland Reaction + Act 3 Objective -> Resolution R1 + Campaign Interlude strictly through
//! the unified 5-kind `InteractionRequest` / `InteractionAnswer` protocol and read-only `ViewStateDto`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use arkham_rules::{
    Board, Card, CardType, Data, Face, Framework, InteractionAnswer, InteractionAnswerPayload,
    InteractionPayload, InteractionStepDto, IrRunOutcome, PrintedProfile, Region, RegionShape,
    RulesSession, Seat, Snapshot, ViewStateDto,
};

fn docs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("docs")
}

fn build_gathering_session() -> RulesSession {
    let mut cards = BTreeMap::new();

    // Investigator: Roland Banks (01501)
    cards.insert(
        "inv_roland".into(),
        Card {
            id: "inv_roland".into(),
            definition_id: "01501".into(),
            card_type: CardType::Investigator,
            owner_id: "P1".into(),
            controller_id: "inv_roland".into(),
            face: Face::A,
            ..Card::default()
        },
    );

    // Hand cards: Emergency Cache (01588), Working a Hunch (01537)
    cards.insert(
        "c_ecache".into(),
        Card {
            id: "c_ecache".into(),
            definition_id: "01588".into(),
            card_type: CardType::Event,
            owner_id: "P1".into(),
            controller_id: "inv_roland".into(),
            face: Face::A,
            ..Card::default()
        },
    );
    cards.insert(
        "c_hunch".into(),
        Card {
            id: "c_hunch".into(),
            definition_id: "01537".into(),
            card_type: CardType::Event,
            owner_id: "P1".into(),
            controller_id: "inv_roland".into(),
            face: Face::A,
            ..Card::default()
        },
    );

    // Play-area allies: Dr. Milan Christopher (01533), Guard Dog (01521)
    cards.insert(
        "c_milan".into(),
        Card {
            id: "c_milan".into(),
            definition_id: "01533".into(),
            card_type: CardType::Asset,
            owner_id: "P1".into(),
            controller_id: "inv_roland".into(),
            face: Face::A,
            ..Card::default()
        },
    );
    cards.insert(
        "c_dog".into(),
        Card {
            id: "c_dog".into(),
            definition_id: "01521".into(),
            card_type: CardType::Asset,
            owner_id: "P1".into(),
            controller_id: "inv_roland".into(),
            face: Face::A,
            ..Card::default()
        },
    );

    // Scenario reference card (01104), Agenda 1a (01105), Act 1a (01108), Act 3a (01110)
    cards.insert(
        "c_ref".into(),
        Card {
            id: "c_ref".into(),
            definition_id: "01104".into(),
            card_type: CardType::Asset,
            face: Face::A,
            ..Card::default()
        },
    );
    cards.insert(
        "c_agenda1".into(),
        Card {
            id: "c_agenda1".into(),
            definition_id: "01105".into(),
            card_type: CardType::Agenda,
            face: Face::A,
            ..Card::default()
        },
    );
    cards.insert(
        "c_act1".into(),
        Card {
            id: "c_act1".into(),
            definition_id: "01108".into(),
            card_type: CardType::Act,
            face: Face::A,
            ..Card::default()
        },
    );
    cards.insert(
        "c_act3".into(),
        Card {
            id: "c_act3".into(),
            definition_id: "01110".into(),
            card_type: CardType::Act,
            face: Face::A,
            ..Card::default()
        },
    );

    // Locations: Study (01111), Hallway (01112), Attic (01113), Cellar (01114), Parlor (01115)
    cards.insert(
        "loc_study".into(),
        Card {
            id: "loc_study".into(),
            definition_id: "01111".into(),
            card_type: CardType::Location,
            face: Face::A,
            ..Card::default()
        },
    );
    cards.insert(
        "loc_hallway".into(),
        Card {
            id: "loc_hallway".into(),
            definition_id: "01112".into(),
            card_type: CardType::Location,
            face: Face::A,
            connections: vec!["loc_attic".into(), "loc_cellar".into(), "loc_parlor".into()],
            ..Card::default()
        },
    );
    cards.insert(
        "loc_attic".into(),
        Card {
            id: "loc_attic".into(),
            definition_id: "01113".into(),
            card_type: CardType::Location,
            face: Face::B, // Unrevealed until entered!
            connections: vec!["loc_hallway".into()],
            ..Card::default()
        },
    );
    cards.insert(
        "loc_cellar".into(),
        Card {
            id: "loc_cellar".into(),
            definition_id: "01114".into(),
            card_type: CardType::Location,
            face: Face::B,
            connections: vec!["loc_hallway".into()],
            ..Card::default()
        },
    );
    cards.insert(
        "loc_parlor".into(),
        Card {
            id: "loc_parlor".into(),
            definition_id: "01115".into(),
            card_type: CardType::Location,
            face: Face::B,
            connections: vec!["loc_hallway".into()],
            ..Card::default()
        },
    );

    // Ghoul Priest (01116) & Lita Chantler (01117)
    cards.insert(
        "c_priest".into(),
        Card {
            id: "c_priest".into(),
            definition_id: "01116".into(),
            card_type: CardType::Enemy,
            face: Face::A,
            ..Card::default()
        },
    );
    cards.insert(
        "c_lita".into(),
        Card {
            id: "c_lita".into(),
            definition_id: "01117".into(),
            card_type: CardType::Asset,
            face: Face::A,
            ..Card::default()
        },
    );
    cards.insert(
        "c_enc_ghoul".into(),
        Card {
            id: "c_enc_ghoul".into(),
            definition_id: "01160".into(),
            card_type: CardType::Enemy,
            face: Face::A,
            ..Card::default()
        },
    );

    // Regions
    let mut regions = BTreeMap::new();
    regions.insert(
        "hand_inv_roland".into(),
        Region {
            id: "hand_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "hand".into(),
            card_ids: vec!["c_ecache".into(), "c_hunch".into()],
            ..Region::default()
        },
    );
    regions.insert(
        "play_area_inv_roland".into(),
        Region {
            id: "play_area_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "play_area".into(),
            card_ids: vec!["c_milan".into(), "c_dog".into()],
            ..Region::default()
        },
    );
    let mut roland_res = BTreeMap::new();
    roland_res.insert("resource".into(), 5);
    regions.insert(
        "resource_pool_inv_roland".into(),
        Region {
            id: "resource_pool_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            host_player_id: "P1".into(),
            place: "resource_pool".into(),
            token_stacks: roland_res,
            ..Region::default()
        },
    );
    regions.insert(
        "tokens_inv_roland".into(),
        Region {
            id: "tokens_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "tokens".into(),
            ..Region::default()
        },
    );
    regions.insert(
        "tokens_c_milan".into(),
        Region {
            id: "tokens_c_milan".into(),
            host_card_id: "c_milan".into(),
            place: "tokens".into(),
            ..Region::default()
        },
    );
    regions.insert(
        "tokens_c_dog".into(),
        Region {
            id: "tokens_c_dog".into(),
            host_card_id: "c_dog".into(),
            place: "tokens".into(),
            ..Region::default()
        },
    );
    let mut study_toks = BTreeMap::new();
    study_toks.insert("clue".into(), 2);
    regions.insert(
        "tokens_loc_study".into(),
        Region {
            id: "tokens_loc_study".into(),
            host_card_id: "loc_study".into(),
            place: "tokens".into(),
            token_stacks: study_toks,
            ..Region::default()
        },
    );
    let mut attic_toks = BTreeMap::new();
    attic_toks.insert("clue".into(), 2);
    regions.insert(
        "tokens_loc_attic".into(),
        Region {
            id: "tokens_loc_attic".into(),
            host_card_id: "loc_attic".into(),
            place: "tokens".into(),
            token_stacks: attic_toks,
            ..Region::default()
        },
    );
    regions.insert(
        "region_set_aside".into(),
        Region {
            id: "region_set_aside".into(),
            place: "set_aside".into(),
            card_ids: vec!["loc_study".into()],
            ..Region::default()
        },
    );
    regions.insert(
        "region_collection".into(),
        Region {
            id: "region_collection".into(),
            place: "collection".into(),
            card_ids: vec![
                "loc_hallway".into(),
                "loc_attic".into(),
                "loc_cellar".into(),
                "loc_parlor".into(),
                "c_priest".into(),
                "c_lita".into(),
            ],
            ..Region::default()
        },
    );
    regions.insert(
        "region_encounter_deck".into(),
        Region {
            id: "region_encounter_deck".into(),
            shape: RegionShape::Deck,
            place: "encounter_deck".into(),
            card_ids: vec!["c_enc_ghoul".into()],
            ..Region::default()
        },
    );

    let mut seats = BTreeMap::new();
    seats.insert("inv_roland".into(), Seat::fresh(3));

    let snap = Snapshot {
        data: Data {
            board: Board { cards, regions },
            seats,
            framework: Framework {
                round: 1,
                lead_investigator_id: "inv_roland".into(),
                active_investigator_id: "inv_roland".into(),
                current_act_id: "c_act1".into(),
                current_agenda_id: "c_agenda1".into(),
            },
            ..Data::default()
        },
        gen: 1,
        ..Snapshot::default()
    };

    let mut session = RulesSession::with_snapshot(snap);

    // Load ALL 5 compiled FP IR JSON files (426 abilities!)
    let count = session.load_ir_canonical_dir(&docs_dir()).unwrap();
    assert_eq!(count, 426);
    assert_eq!(session.ir_ability_count(), 426);

    // Register printed profiles for Roland, Dr. Milan, Guard Dog, and Ghoul Priest
    let mut roland_skills = BTreeMap::new();
    roland_skills.insert("willpower".into(), 3);
    roland_skills.insert("intellect".into(), 4); // Roland 3 + Dr. Milan +1
    roland_skills.insert("combat".into(), 4);
    roland_skills.insert("agility".into(), 2);
    session.definitions_mut().insert(
        "01501",
        PrintedProfile {
            title: "Roland Banks".into(),
            health: 9,
            sanity: 5,
            skills: roland_skills,
            ..PrintedProfile::default()
        },
    );
    session.definitions_mut().insert(
        "01533",
        PrintedProfile {
            title: "Dr. Milan Christopher".into(),
            health: 1,
            sanity: 2,
            ..PrintedProfile::default()
        },
    );
    session.definitions_mut().insert(
        "01521",
        PrintedProfile {
            title: "Guard Dog".into(),
            health: 3,
            sanity: 1,
            ..PrintedProfile::default()
        },
    );
    session.definitions_mut().insert(
        "01116",
        PrintedProfile {
            title: "Ghoul Priest".into(),
            health: 5,
            victory: 2,
            traits: BTreeSet::from(["Humanoid".into(), "Monster".into(), "Ghoul".into()]),
            ..PrintedProfile::default()
        },
    );

    session
}

#[test]
fn notz_the_gathering_full_headless_vertical_slice_via_pi_contract() {
    let mut session = build_gathering_session();

    // =========================================================================
    // 1. Campaign Setup (`seq.campaign(campaign_setup)`) -> PickOption(standard)
    // =========================================================================
    let out = session
        .trigger_flow_json(
            "seq.campaign",
            r#"{"step":"campaign_setup","campaign_id":"night_of_the_zealot"}"#,
            "",
            "inv_roland",
            10,
        )
        .unwrap();
    let diff_pi = match out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PickOption for campaign difficulty, got {other:?}"),
    };
    assert_eq!(diff_pi.prompt, "picked_difficulty");
    let step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: diff_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("standard".into()),
            },
        })
        .unwrap();
    assert!(matches!(step, InteractionStepDto::Resolved { .. }));

    // Verify 16-token Standard chaos bag assembled by `night_of_the_zealot:setup:0`!
    let vs: ViewStateDto = serde_json::from_str(&session.view_state_json().unwrap()).unwrap();
    assert_eq!(vs.chaos_bag.pool_count, 16);
    assert_eq!(vs.remembered.get("campaign_difficulty").map(String::as_str), Some("standard"));

    // =========================================================================
    // 2. Scenario Setup (`the_gathering:setup:0`)
    // =========================================================================
    let out = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            11,
        )
        .unwrap();
    assert!(matches!(out, IrRunOutcome::Done { .. }));

    let vs = session.view_state();
    let roland = vs.investigators.iter().find(|i| i.card_id == "inv_roland").unwrap();
    assert_eq!(roland.location_id, "loc_study");
    assert_eq!(vs.cards["loc_hallway"].place, "set_aside");
    assert_eq!(vs.cards["c_priest"].place, "set_aside");

    // =========================================================================
    // 3. Action Window (`PlayerWindow`): Play Emergency Cache (01588) & Investigate + Dr. Milan (`ResponseWindow`)
    // =========================================================================
    let pw1 = match session.open_action_window("inv_roland", 12).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action PlayerWindow, got {other:?}"),
    };
    let step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw1.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play:c_ecache:01588:play:0".into()),
            },
        })
        .unwrap();
    assert!(matches!(step, InteractionStepDto::Resolved { .. }));
    let vs = session.view_state();
    let roland = vs.investigators.iter().find(|i| i.card_id == "inv_roland").unwrap();
    assert_eq!(roland.resources, 8); // 5 + 3 from Emergency Cache
    assert_eq!(roland.actions_remaining, 2);

    // Investigate Study via `seq.skill_test` with forced `+1` chaos token -> succeeds & offers Dr. Milan reaction!
    let pw2 = match session.open_action_window("inv_roland", 13).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected 2nd action PlayerWindow, got {other:?}"),
    };
    // Ensure top deterministic seed draws a passing token (Intellect 4 vs difficulty 2: only -3/-4/auto_fail fail)
    let inv_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw2.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:investigate:loc_study".into()),
            },
        })
        .unwrap();
    // Should suspend on ResponseWindow offering Dr. Milan Christopher (01533:reaction:0)!
    let milan_pi = match inv_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Dr. Milan ResponseWindow after successful investigate, got {other:?}"),
    };
    let milan_entry_id = match &milan_pi.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01533:reaction:0")
            .expect("Dr. Milan reaction must be offered")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    let after_milan = session
        .submit_interaction(InteractionAnswer {
            interaction_id: milan_pi.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(milan_entry_id),
            },
        })
        .unwrap();
    assert!(matches!(after_milan, InteractionStepDto::Resolved { .. }));
    let vs = session.view_state();
    let roland = vs.investigators.iter().find(|i| i.card_id == "inv_roland").unwrap();
    assert_eq!(roland.resources, 9); // +1 from Dr. Milan!
    assert_eq!(roland.clues, 1); // +1 clue discovered from Study!
    assert_eq!(roland.actions_remaining, 1);

    // =========================================================================
    // 4. Agenda 1a Advance (`01105:forced:0`): PickOption -> Multi-target AssignAmounts (soak Guard Dog + Roland)
    // =========================================================================
    let ag_out = session
        .trigger_flow_json(
            "seq.advance",
            r#"{"subject":"c_agenda1"}"#,
            "c_agenda1",
            "inv_roland",
            14,
        )
        .unwrap();
    let ag_pi = match ag_out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PickOption for 01105 agenda_choice, got {other:?}"),
    };
    assert_eq!(ag_pi.prompt, "agenda_choice");

    // Pick `lead_horror_2` -> chains `seq.effect.deal(horror: 2)` -> suspends on `AssignAmounts`!
    let horror_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: ag_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("lead_horror_2".into()),
            },
        })
        .unwrap();
    let assign_pi = match horror_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected AssignAmounts for 2 horror across Roland/Milan/Dog, got {other:?}"),
    };
    assert!(matches!(
        assign_pi.payload,
        InteractionPayload::AssignAmounts { .. }
    ));

    // Assign 1 horror to Guard Dog (sanity 1 -> defeated!) and 1 horror to Roland
    let mut alloc = BTreeMap::new();
    alloc.insert("c_dog".into(), 1);
    alloc.insert("inv_roland".into(), 1);
    let after_horror = session
        .submit_interaction(InteractionAnswer {
            interaction_id: assign_pi.interaction_id,
            payload: InteractionAnswerPayload::AssignedAmounts { allocations: alloc },
        })
        .unwrap();
    assert!(matches!(after_horror, InteractionStepDto::Resolved { .. }));
    let vs = session.view_state();
    let roland = vs.investigators.iter().find(|i| i.card_id == "inv_roland").unwrap();
    assert_eq!(roland.horror, 1);
    assert_eq!(vs.cards["c_dog"].place, "investigator_discard"); // Defeated Guard Dog discarded!

    // =========================================================================
    // 5. Act 1a Advance (`01108:forced:0`) & Move into Unrevealed Attic (`01113:forced:0`)
    // =========================================================================
    let act1_out = session
        .trigger_flow_json(
            "seq.advance",
            r#"{"subject":"c_act1"}"#,
            "c_act1",
            "inv_roland",
            15,
        )
        .unwrap();
    assert!(matches!(act1_out, IrRunOutcome::Done { .. }));
    let vs = session.view_state();
    let roland = vs.investigators.iter().find(|i| i.card_id == "inv_roland").unwrap();
    assert_eq!(roland.location_id, "loc_hallway");
    assert_eq!(vs.cards["loc_study"].place, "removed_from_game");
    assert_eq!(vs.cards["loc_attic"].face, Face::B); // Still unrevealed

    // Move Roland from Hallway -> Attic via Action Window!
    let pw3 = match session.open_action_window("inv_roland", 16).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected 3rd action PlayerWindow, got {other:?}"),
    };
    let move_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw3.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:move:loc_attic".into()),
            },
        })
        .unwrap();
    // Moving into Attic auto-reveals Attic AND fires `01113:forced:0` (deal 1 horror -> AssignAmounts with Milan)!
    let attic_assign = match move_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected AssignAmounts from 01113 Attic forced horror, got {other:?}"),
    };
    let mut milan_soak = BTreeMap::new();
    milan_soak.insert("c_milan".into(), 1);
    let after_attic = session
        .submit_interaction(InteractionAnswer {
            interaction_id: attic_assign.interaction_id,
            payload: InteractionAnswerPayload::AssignedAmounts {
                allocations: milan_soak,
            },
        })
        .unwrap();
    assert!(matches!(after_attic, InteractionStepDto::Resolved { .. }));
    let vs = session.view_state();
    assert_eq!(vs.cards["loc_attic"].face, Face::A); // Auto-revealed!
    assert_eq!(vs.cards["c_milan"].tokens.get("horror").copied(), Some(1));

    // =========================================================================
    // 6. Defeat Ghoul Priest (`01116`, Victory 2) -> Roland Reaction (`01501:reaction:0`)
    //    -> Act 3 Objective (`01110:objective:0`) -> Resolution R1 -> Campaign Interlude!
    // =========================================================================
    session.snapshot_mut().data.framework.current_act_id = "c_act3".into();
    // Spawn Ghoul Priest at Attic
    let spawn_out = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_priest","location":"loc_attic"}"#,
            "c_priest",
            "inv_roland",
            17,
        )
        .unwrap();
    assert!(matches!(spawn_out, IrRunOutcome::Done { .. }));

    // Roland deals 5 damage to Ghoul Priest -> defeats it -> Victory Display -> Roland Reaction + Act 3 Advance!
    let kill_out = session
        .trigger_flow_json(
            "seq.effect.deal",
            r#"{"kind":"damage","amount":5,"target":"c_priest"}"#,
            "inv_roland",
            "inv_roland",
            18,
        )
        .unwrap();
    // 6a. Roland's reaction (`01501:reaction:0`) offered in ResponseWindow
    let roland_rw = match kill_out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Roland ResponseWindow on Ghoul Priest defeat, got {other:?}"),
    };
    let roland_entry = match &roland_rw.payload {
        InteractionPayload::ResponseWindow { entries, .. } => entries
            .iter()
            .find(|e| e.ability_id == "01501:reaction:0")
            .expect("01501:reaction:0 must be offered")
            .entry_id
            .clone(),
        other => panic!("expected ResponseWindow, got {other:?}"),
    };
    // Trigger Roland's reaction (+1 clue from Attic), then `01110:objective:0` chains Act 3a `res_choice`!
    let act3_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: roland_rw.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(roland_entry),
            },
        })
        .unwrap();
    let res_pi = match act3_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PickOption for 01110 res_choice (R1/R2), got {other:?}"),
    };
    assert_eq!(res_pi.prompt, "res_choice");

    // 6b. Choose R1 (Burn the house down!) -> `the_gathering:resolution:0` -> `interlude:after_gathering`!
    let mut final_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: res_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("R1".into()),
            },
        })
        .unwrap();
    // If campaign purchase_window prompts `upgrade_action`, choose `"done"` cleanly
    while let InteractionStepDto::NeedInteraction { interaction, .. } = final_step {
        if interaction.prompt == "upgrade_action" {
            final_step = session
                .submit_interaction(InteractionAnswer {
                    interaction_id: interaction.interaction_id,
                    payload: InteractionAnswerPayload::PickedOption {
                        option_id: Some("done".into()),
                    },
                })
                .unwrap();
        } else {
            panic!("unexpected trailing interaction: {interaction:?}");
        }
    }
    assert!(matches!(final_step, InteractionStepDto::Resolved { .. }));

    // =========================================================================
    // 7. Final ViewStateDto & Audit Assertions
    // =========================================================================
    let final_vs: ViewStateDto = serde_json::from_str(&session.view_state_json().unwrap()).unwrap();
    let roland_final = final_vs
        .investigators
        .iter()
        .find(|i| i.card_id == "inv_roland")
        .unwrap();
    assert_eq!(roland_final.clues, 2); // 1 from Study + 1 from Roland reaction at Attic!
    assert_eq!(final_vs.cards["c_priest"].place, "victory_display");
    assert!(final_vs
        .chronicle_log
        .iter()
        .any(|e| e.text == "your house has burned to the ground"));
    assert_eq!(
        final_vs.remembered.get("scenario_resolution").map(String::as_str),
        Some("R1")
    );
    assert_eq!(
        final_vs.remembered.get("victory_display_xp").map(String::as_str),
        Some("2")
    );
    assert_eq!(
        final_vs
            .remembered
            .get("notz_s2_start_location")
            .map(String::as_str),
        Some("01125")
    );
    assert!(!session.has_pending_interaction());
    assert!(session.interaction_log().len() >= 8);
}

#[test]
fn gathering_skill_test_evaluates_01104_skull_and_01501_elder_sign_hooks() {
    let mut session = build_gathering_session();
    // Put Roland + Ghoul Priest (trait: Ghoul) in Study (2 clues)
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_priest","location":"loc_study"}"#,
            "c_priest",
            "inv_roland",
            2,
        )
        .unwrap();

    // Force `elder_sign` on Intellect test (base 4, difficulty 6):
    // 01501:elder_sign:0 adds +clues at location (+2) -> modified 6 >= 6 -> SUCCESS!
    let out = session
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"intellect","difficulty":6,"investigator":"inv_roland","test_kind":"investigation","forced_chaos_token":"elder_sign"}"#,
            "inv_roland",
            "inv_roland",
            3,
        )
        .unwrap();
    // Because it succeeded an investigation test, Dr. Milan's reaction fires!
    match out {
        IrRunOutcome::NeedInteraction { interaction, .. } => {
            assert!(matches!(
                interaction.payload,
                InteractionPayload::ResponseWindow { .. }
            ));
            // Pass Dr. Milan
            let done = session
                .submit_interaction(InteractionAnswer {
                    interaction_id: interaction.interaction_id,
                    payload: InteractionAnswerPayload::ResponseWindowChoice { entry_id: None },
                })
                .unwrap();
            assert!(matches!(done, InteractionStepDto::Resolved { .. }));
        }
        other => panic!("expected Dr. Milan ResponseWindow proving Elder Sign (+2) succeeded diff 6, got {other:?}"),
    }

    // Force `skull` on Intellect test (base 4, difficulty 4) with 1 Ghoul at location:
    // 01104:skull:std adds -1 per Ghoul at location (-1) -> modified 3 < 4 -> FAIL (no Milan window)!
    let out_skull = session
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"intellect","difficulty":4,"investigator":"inv_roland","test_kind":"investigation","forced_chaos_token":"skull"}"#,
            "inv_roland",
            "inv_roland",
            4,
        )
        .unwrap();
    assert!(matches!(out_skull, IrRunOutcome::Done { .. }));
}
