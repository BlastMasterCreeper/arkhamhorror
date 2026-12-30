//! End-to-end headless integration test of Night of the Zealot — Scenario I (*The Gathering*).
//!
//! Loads ALL 5 compiled FP IR JSON files (426 abilities) from `docs/` into `RulesSession`
//! and plays through Campaign Setup -> Scenario Setup -> Investigation Action Window ->
//! Skill Test + Dr. Milan Reaction -> Agenda 1a Choice + Multi-Target Horror Assign ->
//! Act 1a Advance -> Attic Auto-Reveal + Forced Horror -> Ghoul Priest Defeat +
//! Roland Reaction + Act 3 Objective -> Resolution R1 + Campaign Interlude strictly through
//! the unified 5-kind `InteractionRequest` / `InteractionAnswer` protocol and read-only `ViewStateDto`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use arkham_rules::{
    Face, InteractionAnswer, InteractionAnswerPayload, InteractionPayload, InteractionStepDto,
    IrRunOutcome, RulesSession, ViewStateDto,
};

fn docs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("docs")
}

fn build_gathering_session() -> RulesSession {
    let mut session = RulesSession::new();
    let count = session.load_ir_canonical_dir(&docs_dir()).unwrap();
    assert_eq!(count, 426);
    assert_eq!(session.ir_ability_count(), 426);
    let _vs = session.init_preset_scenario("the_gathering").unwrap();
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

#[test]
fn gathering_full_start_from_scratch_mulligan_asset_play_st2_commit_and_round_loop() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    session.set_interactive_skill_tests(true);
    let vs0 = session.init_preset_scenario("the_gathering_full").unwrap();
    // Strictly validate Roland's 33-card deck against core_revised.json deckbuilding rules!
    let deck_reports = session
        .validate_decks()
        .expect("Roland's starter deck must pass official ArkhamDB deckbuilding validation");
    assert_eq!(deck_reports.len(), 1);
    assert_eq!(deck_reports[0].total_cards, 33);
    assert_eq!(deck_reports[0].counted_deck_size, 30);
    assert!(
        !vs0.cards.values().any(|c| c.definition_id == "01564"),
        "Roland's legal deck must NEVER contain Mystic card 01564 (Drawn to the Flame)"
    );
    assert_eq!(vs0.investigators[0].hand_card_ids.len(), 0);
    assert_eq!(vs0.investigators[0].deck_count, 33);
    assert_eq!(vs0.investigators[0].resources, 0);
    let enc_deck_count = vs0
        .cards
        .values()
        .filter(|c| c.place == "encounter_deck")
        .count();
    assert_eq!(
        enc_deck_count, 26,
        "The Gathering official encounter deck must contain 26 cards"
    );

    // 1. Choose campaign difficulty (`standard`) -> 16-token Standard chaos bag
    let camp = session
        .trigger_flow_json(
            "seq.campaign",
            r#"{"step":"campaign_setup","campaign_id":"night_of_the_zealot"}"#,
            "",
            "inv_roland",
            100,
        )
        .unwrap();
    let diff_pi = match camp {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected picked_difficulty, got {other:?}"),
    };
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: diff_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("standard".into()),
            },
        })
        .unwrap();

    // 2. Run opening setup -> Study placed, 5 resources, 5 opening hand cards, Mulligan prompt
    let mul_step = session.run_opening_setup(101).unwrap();
    let mul_pi = match mul_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected mulligan_cards PickEntities, got {other:?}"),
    };
    assert_eq!(mul_pi.prompt, "mulligan_cards");
    let vs1 = session.view_state();
    assert_eq!(vs1.investigators[0].location_id, "loc_study");
    assert_eq!(vs1.investigators[0].resources, 5);
    assert_eq!(vs1.investigators[0].hand_card_ids.len(), 5);
    // Weaknesses (01507 Cover Up, 01597 Paranoia) must NEVER be in opening hand during Mulligan!
    for cid in &vs1.investigators[0].hand_card_ids {
        let code = &vs1.cards[cid].definition_id;
        assert!(
            code != "01507" && code != "01597",
            "Opening hand during Mulligan must set aside weaknesses, found {code}"
        );
    }

    // Mulligan 1 card -> redraws back to 5 cards, shuffles back any set-aside weaknesses, enters INVESTIGATION
    let first_hand_card = vs1.investigators[0].hand_card_ids[0].clone();
    let after_mul = session
        .submit_interaction(InteractionAnswer {
            interaction_id: mul_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec![first_hand_card],
            },
        })
        .unwrap();
    assert!(matches!(after_mul, InteractionStepDto::Resolved { .. }));
    let vs2 = session.view_state();
    assert_eq!(vs2.phase_step, "INVESTIGATION");
    assert_eq!(vs2.investigators[0].hand_card_ids.len(), 5);
    assert_eq!(
        vs2.investigators[0].deck_count, 28,
        "After Mulligan of 33-card deck, 5 cards in hand and 28 cards in deck (including any reshuffled weaknesses)"
    );

    // 3. Action window in Study: shows Investigate + disabled Move hint + playable hand cards
    let pw = match session.open_action_window("inv_roland", 102).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action PlayerWindow, got {other:?}"),
    };
    if let InteractionPayload::PlayerWindow { entries, .. } = &pw.payload {
        assert!(entries.iter().any(|e| e.entry_id == "basic:investigate:loc_study" && e.enabled));
        assert!(entries.iter().any(|e| e.entry_id == "basic:move:none" && !e.enabled));
    } else {
        panic!("expected PlayerWindow payload");
    }

    // 4. Click Investigate -> suspends on ST.2 commit_cards!
    let st2 = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:investigate:loc_study".into()),
            },
        })
        .unwrap();
    let commit_pi = match st2 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected ST.2 commit_cards PickEntities, got {other:?}"),
    };
    assert_eq!(commit_pi.prompt, "commit_cards");

    // Commit 0 cards -> draws chaos token & logs `last_skill_test`
    let after_inv = session
        .submit_interaction(InteractionAnswer {
            interaction_id: commit_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities { entity_ids: vec![] },
        })
        .unwrap();
    assert!(matches!(after_inv, InteractionStepDto::Resolved { .. }));
    let vs3 = session.view_state();
    assert!(vs3.remembered.contains_key("last_skill_test"));

    // 5. Advance round (Enemy + Upkeep + Mythos): Round 1 -> 2, +1 resource, +1 card, +1 doom, encounter draw!
    let mut round_out = session.advance_round(103).unwrap();
    while let IrRunOutcome::NeedInteraction { .. } = round_out {
        // Auto-resolve any Treachery Revelation ST.2 commit or damage/horror assign cleanly
        let step = session.resolve_interaction_timeout(104).unwrap();
        round_out = match step {
            InteractionStepDto::NeedInteraction { interaction, gen } => {
                IrRunOutcome::NeedInteraction { gen, interaction }
            }
            InteractionStepDto::Resolved { gen, .. } => IrRunOutcome::Done {
                gen,
                created: true,
                trace: vec![],
            },
            InteractionStepDto::FailedEmpty { gen, reason } => IrRunOutcome::Halt { gen, reason },
        };
    }
    let vs4 = session.view_state();
    assert_eq!(vs4.round, 2);
    assert_eq!(vs4.investigators[0].actions_remaining, 3);
    assert_eq!(vs4.investigators[0].resources, 6); // 5 + 1 upkeep
}

#[test]
fn committing_deduction_discovers_extra_clue_and_vicious_blow_deals_extra_damage() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    session.set_interactive_skill_tests(true);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();

    // Place Study + Roland cleanly (Study has 2 clues, Shroud 2)
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();

    // Move Deduction (01539), Vicious Blow (01525), and Emergency Cache (01588) into Roland's hand
    let _ = session
        .commit_intents(&[
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_deduction_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_vicious_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_ecache_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
        ])
        .unwrap();

    // 1. Investigate Study: ST.2 should ONLY offer Intellect-icon cards (`c_deduction_1`), NOT Vicious Blow or Emergency Cache!
    let pw = session.open_action_window("inv_roland", 10).unwrap();
    let pw_pi = match pw {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    let inv_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_pi.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:investigate:loc_study".into()),
            },
        })
        .unwrap();
    let commit_pi = match inv_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected ST.2 commit window, got {other:?}"),
    };
    if let InteractionPayload::PickEntities { candidates, .. } = &commit_pi.payload {
        let ids: Vec<&str> = candidates.iter().map(|c| c.entity_id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["c_deduction_1"],
            "ST.2 Intellect test must filter to matching skill-icon cards only"
        );
    } else {
        panic!("expected PickEntities for ST.2 commit");
    }

    // Commit Deduction (`c_deduction_1`): chaos bag is empty (draws 0), base 3 + Deduction 1 = 4 >= 2 -> SUCCESS!
    // Must discover 2 clues total (1 base + 1 Deduction `01539:skill:0`) and discard Deduction!
    let after_inv = session
        .submit_interaction(InteractionAnswer {
            interaction_id: commit_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["c_deduction_1".into()],
            },
        })
        .unwrap();
    assert!(matches!(after_inv, InteractionStepDto::Resolved { .. }));
    let vs_after_inv = session.view_state();
    assert_eq!(
        vs_after_inv.investigators[0].clues, 2,
        "Successful Investigate with committed Deduction must discover 2 clues"
    );
    assert_eq!(
        vs_after_inv
            .locations
            .iter()
            .find(|l| l.card_id == "loc_study")
            .unwrap()
            .clues,
        0
    );
    assert_eq!(vs_after_inv.cards["c_deduction_1"].place, "investigator_discard");

    // 2. Spawn Ghoul Priest (HP 5, Fight 4) at Study and Fight committing Vicious Blow (`01525`):
    // Base Combat 4 + Vicious Blow 1 = 5 >= 4 -> SUCCESS -> must deal 2 damage (1 base + 1 Vicious Blow)!
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_priest","location":"loc_study"}"#,
            "c_priest",
            "inv_roland",
            20,
        )
        .unwrap();
    let pw2 = session.open_action_window("inv_roland", 21).unwrap();
    let pw2_pi = match pw2 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    let fight_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw2_pi.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:fight:c_priest".into()),
            },
        })
        .unwrap();
    let fight_commit_pi = match fight_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected ST.2 commit window for Fight, got {other:?}"),
    };
    let after_fight = session
        .submit_interaction(InteractionAnswer {
            interaction_id: fight_commit_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["c_vicious_1".into()],
            },
        })
        .unwrap();
    assert!(matches!(after_fight, InteractionStepDto::Resolved { .. }));
    let vs_after_fight = session.view_state();
    assert_eq!(
        vs_after_fight.cards["c_priest"].tokens.get("damage").copied().unwrap_or(0),
        2,
        "Successful Fight with committed Vicious Blow must deal 2 damage"
    );
}

#[test]
fn universal_ir_constants_forced_spawn_and_reveal_drive_gathering_without_hardcodes() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    // Auto-loaded from sibling `data/arkhamdb/pack/core/core_revised.json`!
    assert_eq!(
        session.definitions().get("01537").unwrap().skill_icon_bonus("intellect"),
        2
    );
    assert_eq!(
        session.definitions().get("01516").unwrap().uses,
        Some(("ammo".into(), 4))
    );
    assert!(session.definitions().get("01104").unwrap().is_scenario_ref);

    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();

    // 1. Canonical `seq.draw(step: resolve_drawn)` for Obscuring Fog (01168): attaches to Study, raises shroud 2 -> 4!
    let _ = session
        .trigger_flow_json(
            "seq.draw",
            r#"{"step":"resolve_drawn","card":"c_enc_fog_1","investigator":"inv_roland"}"#,
            "c_enc_fog_1",
            "inv_roland",
            10,
        )
        .unwrap();
    let vs_fog = session.view_state();
    assert_eq!(vs_fog.cards["c_enc_fog_1"].place, "on");
    // Study (2) + Fog (2) = 4; Roland printed intellect (3) + Dr. Milan (01533:constant:0 +1) = 4 >= 4 -> SUCCESS!
    // Move Milan into play_area to prove `01533:constant:0` grants +1 intellect cleanly
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
            card_id: "c_milan_1".into(),
            from_region: "investigator_deck_inv_roland".into(),
            to_region: "play_area_inv_roland".into(),
        }])
        .unwrap();
    // Investigate Study with empty chaos bag (draws 0): 3 + 1 (Milan constant) = 4 vs 2 + 2 (Fog constant) = 4 -> SUCCESS!
    // Must ALSO automatically trigger `01168:forced:0` discarding Obscuring Fog to encounter_discard!
    let pw_fog = session.open_action_window("inv_roland", 11).unwrap();
    let pw_fog_pi = match pw_fog {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    let after_fog_inv = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_fog_pi.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:investigate:loc_study".into()),
            },
        })
        .unwrap();
    // Dr. Milan's `01533:reaction:0` pops in ResponseWindow after successful investigation -> pass it
    if let InteractionStepDto::NeedInteraction { interaction, .. } = after_fog_inv {
        let _ = session
            .submit_interaction(InteractionAnswer {
                interaction_id: interaction.interaction_id,
                payload: InteractionAnswerPayload::ResponseWindowChoice { entry_id: None },
            })
            .unwrap();
    }
    let vs_after_fog = session.view_state();
    assert_eq!(
        vs_after_fog.cards["c_enc_fog_1"].place, "encounter_discard",
        "Obscuring Fog must auto-discard via 01168:forced:0 after successful investigation"
    );
    assert_eq!(vs_after_fog.investigators[0].clues, 1);

    // 2. Universal `seq.encounter.reveal` for Dissonant Voices (01165) & Frozen in Fear (01164):
    // Both land in threat_area_inv_roland, enforce constant rules, and discard via universal forced hooks!
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
            card_id: "c_ecache_1".into(),
            from_region: "investigator_deck_inv_roland".into(),
            to_region: "hand_inv_roland".into(),
        }])
        .unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.draw",
            r#"{"step":"resolve_drawn","card":"c_enc_voices_1","investigator":"inv_roland"}"#,
            "c_enc_voices_1",
            "inv_roland",
            20,
        )
        .unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.draw",
            r#"{"step":"resolve_drawn","card":"c_enc_frozen_1","investigator":"inv_roland"}"#,
            "c_enc_frozen_1",
            "inv_roland",
            21,
        )
        .unwrap();
    let vs_threats = session.view_state();
    assert_eq!(vs_threats.cards["c_enc_voices_1"].place, "threat_area");
    assert_eq!(vs_threats.cards["c_enc_frozen_1"].place, "threat_area");

    // Advance Act 1a so Hallway/Attic/Cellar/Parlor enter play (Parlor starts unrevealed!)
    let _ = session
        .trigger_flow_json(
            "seq.advance",
            r#"{"subject":"c_act1"}"#,
            "c_act1",
            "inv_roland",
            22,
        )
        .unwrap();

    // Check Action Window:
    // - Play Event (c_ecache_1) MUST be disabled by `forbid_play_asset_or_event` (01165:constant:0)!
    // - Move to Parlor MUST be disabled by `forbid_move_into` (01115:constant:0 while unrevealed)!
    // - Move to Attic MUST have `action_cost == 2` from `first_action_extra_cost` (01164:constant:0)!
    let pw_check = session.open_action_window("inv_roland", 23).unwrap();
    let pw_pi = match pw_check {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    if let InteractionPayload::PlayerWindow { entries, .. } = &pw_pi.payload {
        let ecache = entries.iter().find(|e| e.card_id == "c_ecache_1").unwrap();
        assert!(!ecache.enabled);
        assert_eq!(ecache.disabled_reason, "forbid_play_asset_or_event");

        let move_parlor = entries
            .iter()
            .find(|e| e.entry_id == "basic:move:loc_parlor")
            .unwrap();
        assert!(!move_parlor.enabled);
        assert_eq!(move_parlor.disabled_reason, "forbid_move_into");

        let move_attic = entries
            .iter()
            .find(|e| e.entry_id == "basic:move:loc_attic")
            .unwrap();
        assert_eq!(move_attic.action_cost, 2);
    } else {
        panic!("expected PlayerWindow payload");
    }

    // Universal `seq.investigation(step: turn_ends)` fires `01164:forced:0` (Willpower 3 vs 3, chaos 0 -> SUCCESS -> discards Frozen in Fear!)
    let _ = session
        .trigger_flow_json(
            "seq.investigation",
            r#"{"step":"turn_ends"}"#,
            "",
            "inv_roland",
            30,
        )
        .unwrap();
    assert_eq!(
        session.view_state().cards["c_enc_frozen_1"].place,
        "encounter_discard",
        "Frozen in Fear must auto-discard via 01164:forced:0 on turn_ends"
    );

    // Universal `seq.round(step: round_ends)` fires `01165:forced:0` (discards Dissonant Voices!)
    let _ = session
        .trigger_flow_json("seq.round", r#"{"step":"round_ends"}"#, "", "inv_roland", 31)
        .unwrap();
    assert_eq!(
        session.view_state().cards["c_enc_voices_1"].place,
        "encounter_discard",
        "Dissonant Voices must auto-discard via 01165:forced:0 on round_ends"
    );

    // 3. Universal `instruction` (`spawn_at`) for Flesh-Eater (01118:spawn:0):
    // While Attic is unrevealed (Face::B), Flesh-Eater has no legal spawn -> discarded!
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_enc_flesheater_1"}"#,
            "c_enc_flesheater_1",
            "inv_roland",
            40,
        )
        .unwrap();
    assert_eq!(
        session.view_state().cards["c_enc_flesheater_1"].place,
        "encounter_discard",
        "Flesh-Eater must discard when Attic is unrevealed via 01118:spawn:0"
    );

    // 4. Exhausting all actions with no remaining fast/free actions:
    // `open_action_window` auto-passes (`Resolved { auto_confirmed: true }`), signaling UI to advance round!
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::SetSeatActions {
            investigator_id: "inv_roland".into(),
            actions_remaining: 0,
        }])
        .unwrap();
    let empty_pw = session.open_action_window("inv_roland", 50).unwrap();
    match empty_pw {
        InteractionStepDto::Resolved { audit, .. } => {
            assert!(audit.auto_confirmed);
            assert_eq!(
                audit.answer,
                InteractionAnswerPayload::PlayerWindowChoice { entry_id: None }
            );
        }
        other => panic!("expected auto-pass Resolved when 0 actions & 0 free/fast entries, got {other:?}"),
    }
    assert!(!session.has_pending_interaction());
}

#[test]
fn investigator_can_voluntarily_forfeit_remaining_actions_and_end_turn() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    session.set_interactive_skill_tests(true);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();

    // Setup Study + Roland (starts with 3 actions)
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();

    // 1. Open action window with 3 actions: must expose `basic:end_turn` (`action_cost == 3`, enabled)
    let pw1 = match session.open_action_window("inv_roland", 2).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window with 3 actions, got {other:?}"),
    };
    if let InteractionPayload::PlayerWindow { entries, .. } = &pw1.payload {
        let et = entries
            .iter()
            .find(|e| e.entry_id == "basic:end_turn")
            .expect("basic:end_turn must be offered when actions_remaining > 0");
        assert!(et.enabled);
        assert_eq!(et.action_cost, 3);
    } else {
        panic!("expected PlayerWindow payload");
    }

    // Spend 1 action (gain resource) -> 2 actions left, spawn an engaged ready enemy to verify NO AOO on end_turn!
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw1.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:resource".into()),
            },
        })
        .unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_enc_rats_1","location":"loc_study"}"#,
            "c_enc_rats_1",
            "inv_roland",
            3,
        )
        .unwrap();
    let dmg_before = session.view_state().investigators[0].damage;
    assert_eq!(session.view_state().investigators[0].actions_remaining, 2);

    // 2. Choose `basic:end_turn` while 2 actions remain:
    //    - Immediately forfeits 2 actions -> `actions_remaining == 0`
    //    - Does NOT provoke Attack of Opportunity from engaged Swarm of Rats!
    //    - Logs voluntary forfeiture in Chronicle!
    let pw2 = match session.open_action_window("inv_roland", 4).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window with 2 actions, got {other:?}"),
    };
    if let InteractionPayload::PlayerWindow { entries, .. } = &pw2.payload {
        let et = entries.iter().find(|e| e.entry_id == "basic:end_turn").unwrap();
        assert_eq!(et.action_cost, 2);
    }
    let end_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw2.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:end_turn".into()),
            },
        })
        .unwrap();
    assert!(matches!(end_step, InteractionStepDto::Resolved { .. }));
    let vs_forfeited = session.view_state();
    assert_eq!(
        vs_forfeited.investigators[0].actions_remaining, 0,
        "basic:end_turn must immediately forfeit remaining actions to 0"
    );
    assert_eq!(
        vs_forfeited.investigators[0].damage, dmg_before,
        "Voluntarily ending turn must NOT provoke Attack of Opportunity"
    );
    assert!(
        vs_forfeited
            .chronicle_log
            .iter()
            .any(|e| e.text.contains("主动放弃剩余 2 点行动")),
        "Chronicle must log voluntary forfeiture of remaining actions"
    );

    // 3. Advance round: during Enemy/Mythos suspension `actions_remaining` stays 0,
    //    and once Round 2 Investigation begins it refills cleanly to 3!
    let mut round_out = session.advance_round(5).unwrap();
    while let IrRunOutcome::NeedInteraction { .. } = round_out {
        assert_eq!(
            session.view_state().investigators[0].actions_remaining, 0,
            "actions_remaining must stay 0 while resolving Enemy/Mythos prompts"
        );
        let step = session.resolve_interaction_timeout(6).unwrap();
        round_out = match step {
            InteractionStepDto::NeedInteraction { interaction, gen } => {
                IrRunOutcome::NeedInteraction { gen, interaction }
            }
            InteractionStepDto::Resolved { gen, .. } => IrRunOutcome::Done {
                gen,
                created: true,
                trace: vec![],
            },
            InteractionStepDto::FailedEmpty { gen, reason } => IrRunOutcome::Halt { gen, reason },
        };
    }
    let vs_r2 = session.view_state();
    assert_eq!(vs_r2.round, 2);
    assert_eq!(vs_r2.investigators[0].actions_remaining, 3);

    // 4. Passing (`entry_id: None`) while 3 actions remain ALSO cleanly forfeits to 0!
    let pw_r2 = match session.open_action_window("inv_roland", 7).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Round 2 action window, got {other:?}"),
    };
    let pass_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_r2.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice { entry_id: None },
        })
        .unwrap();
    assert!(matches!(pass_step, InteractionStepDto::Resolved { .. }));
    assert_eq!(session.view_state().investigators[0].actions_remaining, 0);

    // 5. Direct `seq.investigation(step: turn_ends)` triggers canonical `framework:inv_2_2_2`
    //    via `transfer_marker(kind: "action")` to forfeit remaining actions!
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::SetSeatActions {
            investigator_id: "inv_roland".into(),
            actions_remaining: 2,
        }])
        .unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.investigation",
            r#"{"step":"turn_ends"}"#,
            "",
            "inv_roland",
            8,
        )
        .unwrap();
    assert_eq!(
        session.view_state().investigators[0].actions_remaining, 0,
        "Canonical framework:inv_2_2_2 must forfeit remaining actions via transfer_marker(kind: action)"
    );
}

#[test]
fn dual_rng_modes_fixed_per_save_anti_sl_vs_full_random_with_undo() {
    use arkham_rules::RngMode;

    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    session.set_interactive_skill_tests(true);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    session.set_rng_mode(RngMode::FixedPerSave);
    session.set_rng_seed(987654321);

    // Choose Standard difficulty (16-token chaos bag) + opening setup + keep hand
    let camp = session
        .trigger_flow_json(
            "seq.campaign",
            r#"{"step":"campaign_setup","campaign_id":"night_of_the_zealot"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();
    let diff_pi = match camp {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected picked_difficulty, got {other:?}"),
    };
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: diff_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("standard".into()),
            },
        })
        .unwrap();
    let mul_pi = match session.run_opening_setup(2).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected mulligan_cards, got {other:?}"),
    };
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: mul_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities { entity_ids: vec![] },
        })
        .unwrap();

    // Ensure Roland has Deduction in hand to test changing ST.2 commit after Undo
    let hand_has_ded = session.view_state().investigators[0]
        .hand_card_ids
        .iter()
        .any(|id| id == "c_deduction_1");
    if !hand_has_ded {
        let _ = session
            .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
                card_id: "c_deduction_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            }])
            .unwrap();
    }

    // Helper: run 1 Investigate with given committed cards and return `last_skill_test` string
    let run_investigate = |s: &mut RulesSession, commit: Vec<String>| -> String {
        let pw = match s.open_action_window("inv_roland", 10).unwrap() {
            InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
            other => panic!("expected action window, got {other:?}"),
        };
        let st2 = s
            .submit_interaction(InteractionAnswer {
                interaction_id: pw.interaction_id,
                payload: InteractionAnswerPayload::PlayerWindowChoice {
                    entry_id: Some("basic:investigate:loc_study".into()),
                },
            })
            .unwrap();
        let commit_pi = match st2 {
            InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
            other => panic!("expected ST.2 commit_cards, got {other:?}"),
        };
        let mut step = s
            .submit_interaction(InteractionAnswer {
                interaction_id: commit_pi.interaction_id,
                payload: InteractionAnswerPayload::PickedEntities { entity_ids: commit },
            })
            .unwrap();
        // Pass any trailing ResponseWindow (e.g. Dr. Milan if in play)
        while let InteractionStepDto::NeedInteraction { interaction, .. } = step {
            step = s
                .submit_interaction(InteractionAnswer {
                    interaction_id: interaction.interaction_id,
                    payload: InteractionAnswerPayload::ResponseWindowChoice { entry_id: None },
                })
                .unwrap();
        }
        s.view_state()
            .remembered
            .get("last_skill_test")
            .cloned()
            .unwrap_or_default()
    };

    // Save snapshot JSON right before investigation to also test Save/Reload determinism
    let saved_json = session.snapshot_json().unwrap();
    let cursor_before = session.view_state().rng_cursor;

    // 1. FixedPerSave: Investigate (commit 0) -> record drawn chaos token!
    let res_first = run_investigate(&mut session, vec![]);
    assert_eq!(
        session.view_state().rng_cursor,
        cursor_before + 1,
        "Chaos token draw must advance save RNG cursor by 1"
    );

    // 2. Undo back to ST.2 commit (1 undo) -> commit Deduction (+1) instead of 0 ->
    //    MUST STILL DRAW THE EXACT SAME CHAOS TOKEN (strict anti-SL)!
    assert!(session.undo());
    assert_eq!(session.view_state().rng_cursor, cursor_before);
    let commit_pi_retry = session.pending_interaction().unwrap().clone();
    assert_eq!(commit_pi_retry.prompt, "commit_cards");
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: commit_pi_retry.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["c_deduction_1".into()],
            },
        })
        .unwrap();
    let res_after_commit_change = session
        .view_state()
        .remembered
        .get("last_skill_test")
        .cloned()
        .unwrap();
    // Extract `[token]` substring from `混乱 [xxx]`
    let extract_tok = |s: &str| -> String {
        let start = s.find('[').unwrap();
        let end = s[start..].find(']').unwrap() + start + 1;
        s[start..end].to_string()
    };
    assert_eq!(
        extract_tok(&res_first),
        extract_tok(&res_after_commit_change),
        "FixedPerSave must draw the exact same chaos token after Undo even when changing ST.2 commits"
    );

    // 3. Undo twice (back to Investigation Action Window before Investigate), take a non-random
    //    action (`basic:resource`), THEN Investigate -> MUST STILL DRAW THE EXACT SAME CHAOS TOKEN!
    assert!(session.undo()); // back to ST.2
    assert!(session.undo()); // back to Investigation Action Window
    assert_eq!(session.view_state().rng_cursor, cursor_before);
    let pw_before_res = session.pending_interaction().unwrap().clone();
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_before_res.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:resource".into()),
            },
        })
        .unwrap();
    assert_eq!(
        session.view_state().rng_cursor,
        cursor_before,
        "Non-random action (Gain Resource) must NOT advance save RNG cursor"
    );
    let res_after_non_random = run_investigate(&mut session, vec![]);
    assert_eq!(
        extract_tok(&res_first),
        extract_tok(&res_after_non_random),
        "FixedPerSave must draw the exact same chaos token even after inserting a non-random action"
    );

    // 4. Save/Reload determinism: loading `saved_json` reproduces the exact same token too!
    let mut reloaded = RulesSession::new();
    assert_eq!(reloaded.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    reloaded.set_interactive_skill_tests(true);
    let _ = reloaded.init_preset_scenario("the_gathering_full").unwrap();
    reloaded.load_snapshot_json(&saved_json).unwrap();
    let res_reloaded = run_investigate(&mut reloaded, vec![]);
    assert_eq!(res_first, res_reloaded);

    // 5. Switch to `FullRandom` mid-game -> Undo preserves `FullRandom` AND repeated Undo+Retry
    //    rolls genuinely fresh chaos tokens (does NOT freeze on one token)!
    session.set_rng_mode(RngMode::FullRandom);
    assert!(session.undo()); // back to ST.2; mode must remain FullRandom!
    assert_eq!(session.rng_mode(), RngMode::FullRandom);
    let mut distinct_tokens = std::collections::BTreeSet::new();
    for _ in 0..24 {
        let pi = session.pending_interaction().unwrap().clone();
        assert_eq!(pi.prompt, "commit_cards");
        let _ = session
            .submit_interaction(InteractionAnswer {
                interaction_id: pi.interaction_id,
                payload: InteractionAnswerPayload::PickedEntities { entity_ids: vec![] },
            })
            .unwrap();
        let line = session
            .view_state()
            .remembered
            .get("last_skill_test")
            .cloned()
            .unwrap();
        distinct_tokens.insert(extract_tok(&line));
        assert!(session.undo());
    }
    assert!(
        distinct_tokens.len() >= 3,
        "FullRandom after Undo must roll fresh tokens, got only {distinct_tokens:?}"
    );
}

#[test]
fn unified_constant_play_path_override_branch_immediate_and_select_work_end_to_end() {
    use arkham_rules::world::{Card, CardType, Region, RegionShape};

    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();

    // =========================================================================
    // 1. 01132 Easttown (`constant` `rule: play_path`, `mode: override`, Ally -2):
    //    Put Easttown in play & move Roland there with 1 resource + Guard Dog (3, Ally) + .45 Auto (4, Weapon).
    // =========================================================================
    {
        let snap = session.snapshot_mut();
        snap.data.board.cards.insert(
            "loc_easttown".into(),
            Card {
                id: "loc_easttown".into(),
                definition_id: "01132".into(),
                card_type: CardType::Location,
                face: Face::A,
                ..Card::default()
            },
        );
        snap.data.board.regions.insert(
            "on_loc_easttown".into(),
            Region {
                id: "on_loc_easttown".into(),
                shape: RegionShape::Flat,
                host_card_id: "loc_easttown".into(),
                place: "on".into(),
                ..Region::default()
            },
        );
        snap.data
            .board
            .regions
            .entry("region_locations".into())
            .or_insert_with(|| Region {
                id: "region_locations".into(),
                shape: RegionShape::Flat,
                place: "locations".into(),
                ..Region::default()
            })
            .card_ids
            .push("loc_easttown".into());
    }
    let _ = session
        .commit_intents(&[
            arkham_rules::intent::Intent::MoveCard {
                card_id: "inv_roland".into(),
                from_region: "on_loc_study".into(),
                to_region: "on_loc_easttown".into(),
            },
            arkham_rules::intent::Intent::TransferToken {
                token_type: "resource".into(),
                amount: 1,
                from_region: "$supply".into(),
                to_region: "resource_pool_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_dog_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_45_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_milan_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
        ])
        .unwrap();

    // Guard Dog (printed 3, Ally) -> effective 1 (enabled with 1 resource!); .45 Auto (4, Weapon) -> still 4 (disabled!)
    let pw = match session.open_action_window("inv_roland", 10).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window in Easttown, got {other:?}"),
    };
    if let InteractionPayload::PlayerWindow { entries, .. } = &pw.payload {
        let dog = entries.iter().find(|e| e.card_id == "c_dog_1").unwrap();
        assert!(dog.enabled, "Guard Dog must be playable for 1 resource in Easttown");
        assert_eq!(dog.resource_cost, 1);
        let gun = entries.iter().find(|e| e.card_id == "c_45_1").unwrap();
        assert!(!gun.enabled, ".45 Automatic is not an Ally and stays 4 resources");
        assert_eq!(gun.resource_cost, 4);
    } else {
        panic!("expected PlayerWindow");
    }

    // Playing Guard Dog resolves directly (Override leaves NO bogus overpay select!) and spends 1 resource!
    let play_dog = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play_asset:c_dog_1".into()),
            },
        })
        .unwrap();
    assert!(matches!(play_dog, InteractionStepDto::Resolved { .. }));
    let vs1 = session.view_state();
    assert_eq!(vs1.cards["c_dog_1"].place, "play_area");
    assert_eq!(vs1.investigators[0].resources, 0);

    // =========================================================================
    // 2. 01686 Old Book of Lore Lv.3 (`seq.initiation(ability_kind: play, play_form: immediate, cost_delta: -2)`)
    //    STACKING with 01132 Easttown (`Override -2`):
    //    Dr. Milan (printed 4, Ally) played via 01686 in Easttown costs `4 - 2 - 2 = 0` resources & 0 actions!
    //    Because Guard Dog (Ally) is ALREADY in play_area, `crate::slot` MUST prompt `slot_exact_cover`!
    // =========================================================================
    let acts_before_01686 = session.view_state().investigators[0].actions_remaining;
    let init_out = session
        .trigger_flow_json(
            "seq.initiation",
            r#"{"investigator":"inv_roland","card":"c_milan_1","ability_kind":"play","play_form":"immediate","cost_delta":-2}"#,
            "c_obol",
            "inv_roland",
            11,
        )
        .unwrap();
    let slot_pi = match init_out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected slot_exact_cover PI when 2nd Ally enters play_area, got {other:?}"),
    };
    assert_eq!(slot_pi.prompt, "slot_exact_cover");
    // 2nd Ally entering over Guard Dog (`c_dog_1`) must list ONLY `c_dog_1` with exact(1)!
    match &slot_pi.payload {
        arkham_rules::interaction::InteractionPayload::PickEntities {
            candidates,
            quantity,
            ..
        } => {
            let ids: std::collections::BTreeSet<&str> =
                candidates.iter().map(|c| c.entity_id.as_str()).collect();
            assert_eq!(
                ids,
                std::collections::BTreeSet::from(["c_dog_1"]),
                "Ally overflow pool must contain ONLY Ally assets (c_dog_1)"
            );
            assert_eq!(
                *quantity,
                arkham_rules::interaction::QuantitySpec::exact(1),
                "2nd Ally over 1 Ally must require exact(1) discard"
            );
        }
        other => panic!("expected PickEntities for slot_exact_cover, got {other:?}"),
    }
    let after_slot = session
        .submit_interaction(InteractionAnswer {
            interaction_id: slot_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["c_dog_1".into()],
            },
        })
        .unwrap();
    assert!(matches!(after_slot, InteractionStepDto::Resolved { .. }));
    let vs2 = session.view_state();
    assert_eq!(
        vs2.cards["c_milan_1"].place, "play_area",
        "Dr. Milan (cost 4, Ally) must play for 0 resources when stacking 01686 (-2) + Easttown Override (-2)"
    );
    assert_eq!(
        vs2.cards["c_dog_1"].place, "investigator_discard",
        "Slot overflow exact-cover discard must discard Guard Dog to investigator_discard"
    );
    assert_eq!(vs2.investigators[0].resources, 0);
    assert_eq!(vs2.investigators[0].actions_remaining, acts_before_01686);

    // =========================================================================
    // 3. 01514 Wendy's Amulet (`constant` `rule: play_path`, `mode: branch`, `source_zone: discard_top`):
    //    Put Wendy's Amulet in play_area and Emergency Cache (`01588`) on top of investigator_discard!
    // =========================================================================
    {
        let snap = session.snapshot_mut();
        snap.data.board.cards.insert(
            "c_amulet".into(),
            Card {
                id: "c_amulet".into(),
                definition_id: "01514".into(),
                card_type: CardType::Asset,
                owner_id: "inv_roland".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("play_area_inv_roland")
            .unwrap()
            .card_ids
            .push("c_amulet".into());
    }
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
            card_id: "c_ecache_1".into(),
            from_region: "investigator_deck_inv_roland".into(),
            to_region: "investigator_discard_inv_roland".into(),
        }])
        .unwrap();
    let pw_amulet = match session.open_action_window("inv_roland", 12).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window with Wendy's Amulet, got {other:?}"),
    };
    if let InteractionPayload::PlayerWindow { entries, .. } = &pw_amulet.payload {
        let top_ev = entries
            .iter()
            .find(|e| e.card_id == "c_ecache_1" && e.enabled)
            .expect("Wendy's Amulet constant play_path(discard_top) must expose top discard event");
        assert_eq!(top_ev.entry_id, "play:c_ecache_1:01588:play:0");
    }
    let played_disc = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_amulet.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play:c_ecache_1:01588:play:0".into()),
            },
        })
        .unwrap();
    assert!(matches!(played_disc, InteractionStepDto::Resolved { .. }));
    assert_eq!(
        session.view_state().investigators[0].resources, 3,
        "Playing Emergency Cache from top of discard via Wendy's Amulet must grant +3 resources"
    );

    // =========================================================================
    // 4. Chuck-style `constant` `rule: play_path` (`mode: branch`, `extra_cost: exhaust_source`):
    //    Inject pure IR JSON (zero Rust hardcodes!) granting Fast / -2 / +2 skill_value for Supply events.
    //    Verify `path_choice` `select` PickOption AND 0-action Fast-branch play!
    // =========================================================================
    let chuck_ir = r#"[
      {
        "card_code": "99072",
        "ability_id": "99072:constant:0",
        "ability_kind": "constant",
        "condition": { "always": null },
        "limit": "unlimited",
        "costs": [],
        "effects": [
          {
            "register": {
              "bearer": "controller",
              "lifetime": "while_in_play",
              "rule": "play_path",
              "mode": "branch",
              "path_key": "chuck_fast",
              "card_type": "event",
              "trait": "Supply",
              "play_form": "fast_window",
              "window": "during_controller_turn",
              "extra_cost": "exhaust_source"
            }
          },
          {
            "register": {
              "bearer": "controller",
              "lifetime": "while_in_play",
              "rule": "play_path",
              "mode": "branch",
              "path_key": "chuck_cheap",
              "card_type": "event",
              "trait": "Supply",
              "cost_delta": -2,
              "extra_cost": "exhaust_source"
            }
          }
        ]
      }
    ]"#;
    assert_eq!(session.load_ir_json(chuck_ir, "test_chuck_ir").unwrap(), 1);
    {
        let snap = session.snapshot_mut();
        snap.data.board.cards.insert(
            "c_chuck".into(),
            Card {
                id: "c_chuck".into(),
                definition_id: "99072".into(),
                card_type: CardType::Asset,
                owner_id: "inv_roland".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                exhausted: false,
                ..Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("play_area_inv_roland")
            .unwrap()
            .card_ids
            .push("c_chuck".into());
    }
    // Put second Emergency Cache (Supply event) into hand while Roland has 1 action left -> 3 legal paths -> `path_choice` select!
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
            card_id: "c_ecache_2".into(),
            from_region: "investigator_deck_inv_roland".into(),
            to_region: "hand_inv_roland".into(),
        }])
        .unwrap();
    let pw_chuck = match session.open_action_window("inv_roland", 13).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window with Chuck, got {other:?}"),
    };
    let select_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_chuck.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play:c_ecache_2:01588:play:0".into()),
            },
        })
        .unwrap();
    let path_pi = match select_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected path_choice PickOption select with Chuck ready, got {other:?}"),
    };
    assert_eq!(path_pi.prompt, "path_choice:c_ecache_2");
    let fast_opt_id = match &path_pi.payload {
        InteractionPayload::PickOption { options, .. } => {
            assert_eq!(
                options.len(),
                3,
                "Expected default + chuck_fast + chuck_cheap paths, got {options:?}"
            );
            options
                .iter()
                .find(|o| o.option_id.contains("chuck_fast"))
                .expect("chuck_fast option must be offered")
                .option_id
                .clone()
        }
        other => panic!("expected PickOption payload for path_choice, got {other:?}"),
    };

    // Undo back to action window, set actions_remaining = 0 -> Chuck's Fast branch MUST keep action window open!
    assert!(session.undo());
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::SetSeatActions {
            investigator_id: "inv_roland".into(),
            actions_remaining: 0,
        }])
        .unwrap();
    let pw_zero = match session.open_action_window("inv_roland", 14).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!(
            "0-action window must stay open when Chuck's Fast branch makes Supply event playable, got {other:?}"
        ),
    };
    // Trigger play at 0 actions -> sole legal path is ability-opened `chuck_fast` (with extra cost Exhaust) -> prompts confirm!
    let zero_path_pi = match session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_zero.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play:c_ecache_2:01588:play:0".into()),
            },
        })
        .unwrap()
    {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected sole-extra-cost path_choice confirmation at 0 actions, got {other:?}"),
    };
    let after_fast = session
        .submit_interaction(InteractionAnswer {
            interaction_id: zero_path_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some(fast_opt_id),
            },
        })
        .unwrap();
    assert!(matches!(after_fast, InteractionStepDto::Resolved { .. }));
    let vs_final = session.view_state();
    assert!(
        vs_final.cards["c_chuck"].exhausted,
        "Choosing chuck_fast must exhaust Chuck as its additional cost"
    );
    assert_eq!(vs_final.investigators[0].actions_remaining, 0);
    assert_eq!(vs_final.investigators[0].resources, 6); // 3 + 3 from Emergency Cache!
}

#[test]
fn seq_draw_encounter_never_enters_hand_and_resolves_revelation_or_spawn() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();
    // Test fixture: explicitly inject Mystic `01564` (Drawn to the Flame) into hand for testing
    // `seq.draw(source: encounter_deck)` chaining (it is NOT part of Roland's legal starter deck!).
    session.set_interactive_skill_tests(true);
    {
        let snap = session.snapshot_mut();
        snap.data.board.cards.insert(
            "c_flame_1".into(),
            arkham_rules::world::Card {
                id: "c_flame_1".into(),
                definition_id: "01564".into(),
                card_type: arkham_rules::world::CardType::Event,
                owner_id: "P1".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                ..arkham_rules::world::Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("hand_inv_roland")
            .unwrap()
            .card_ids
            .push("c_flame_1".into());
    }
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
            card_id: "c_45_1".into(),
            from_region: "investigator_deck_inv_roland".into(),
            to_region: "hand_inv_roland".into(),
        }])
        .unwrap();
    // Populate a deterministic chaos bag (+0) so skill tests resolve cleanly
    session.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric(
        "tok_0", 0,
    )];

    // Case 1: Put Grasping Hands (`c_enc_hands_1`, 01162, Treachery Agility 3) on top of encounter_deck.
    // Playing 01564 (Drawn to the Flame) MUST:
    //   - remove c_enc_hands_1 from encounter_deck (NOT put it into hand!),
    //   - open ST.2 Agility(3) Revelation skill test with source_card_id == c_enc_hands_1,
    //   - after ST.2 completes, discard c_enc_hands_1 to encounter_discard AND discover 2 clues at Study!
    {
        let enc_reg = session
            .snapshot_mut()
            .data
            .board
            .regions
            .get_mut("region_encounter_deck")
            .unwrap();
        enc_reg.card_ids.retain(|id| id != "c_enc_hands_1");
        enc_reg.card_ids.insert(0, "c_enc_hands_1".into());
    }
    let pw1 = match session.open_action_window("inv_roland", 20).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    let rev_pi = match session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw1.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play:c_flame_1:01564:play:0".into()),
            },
        })
        .unwrap()
    {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Grasping Hands Revelation ST.2 PI, got {other:?}"),
    };
    assert_eq!(rev_pi.prompt, "commit_cards");
    let vs_mid = session.view_state();
    assert!(
        !vs_mid.investigators[0]
            .hand_card_ids
            .contains(&"c_enc_hands_1".to_string()),
        "Encounter treachery MUST NEVER enter investigator hand!"
    );
    assert_eq!(
        vs_mid.cards["c_enc_hands_1"].place, "limbo",
        "Encounter treachery must be in limbo while resolving Revelation"
    );
    let st_mid = vs_mid
        .active_skill_test
        .as_ref()
        .expect("active_skill_test must be present during Revelation ST.2");
    assert_eq!(st_mid.source_card_id, "c_enc_hands_1");
    assert_eq!(st_mid.skill, "agility");
    assert_eq!(st_mid.difficulty, 3);

    // Commit .45 Auto (agility +1 -> 2 + 1 + 0 = 3 vs 3 -> PASS, 0 damage!)
    let done_rev = session
        .submit_interaction(InteractionAnswer {
            interaction_id: rev_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["c_45_1".into()],
            },
        })
        .unwrap();
    assert!(matches!(done_rev, InteractionStepDto::Resolved { .. }));
    let vs_after_hands = session.view_state();
    assert_eq!(
        vs_after_hands.cards["c_enc_hands_1"].place, "encounter_discard",
        "Grasping Hands must discard to encounter_discard after Revelation"
    );
    assert!(
        !vs_after_hands.investigators[0]
            .hand_card_ids
            .contains(&"c_enc_hands_1".to_string()),
        "Grasping Hands must not be in hand after Revelation"
    );
    assert_eq!(
        vs_after_hands.investigators[0].clues, 2,
        "Drawn to the Flame `then` branch must discover 2 clues after Revelation finishes (even on pass)"
    );

    // Case 2: Put Frozen in Fear (`c_enc_frozen_1`, 01164, Treachery -> threat_area) on top and draw via `seq.draw`.
    {
        let enc_reg = session
            .snapshot_mut()
            .data
            .board
            .regions
            .get_mut("region_encounter_deck")
            .unwrap();
        enc_reg.card_ids.retain(|id| id != "c_enc_frozen_1");
        enc_reg.card_ids.insert(0, "c_enc_frozen_1".into());
    }
    let _ = session
        .trigger_flow_json(
            "seq.draw",
            r#"{"amount":1,"investigator":"inv_roland","source":"encounter_deck"}"#,
            "",
            "inv_roland",
            21,
        )
        .unwrap();
    let vs_frozen = session.view_state();
    assert_eq!(
        vs_frozen.cards["c_enc_frozen_1"].place, "threat_area",
        "Frozen in Fear must enter threat_area via Revelation, not hand!"
    );
    assert!(!vs_frozen.investigators[0]
        .hand_card_ids
        .contains(&"c_enc_frozen_1".to_string()));

    // Case 3: Put Ghoul Minion (`c_enc_ghoul_1`, 01160, Enemy) on top and draw via `seq.draw`.
    {
        let enc_reg = session
            .snapshot_mut()
            .data
            .board
            .regions
            .get_mut("region_encounter_deck")
            .unwrap();
        enc_reg.card_ids.retain(|id| id != "c_enc_ghoul_1");
        enc_reg.card_ids.insert(0, "c_enc_ghoul_1".into());
    }
    let _ = session
        .trigger_flow_json(
            "seq.draw",
            r#"{"amount":1,"investigator":"inv_roland","source":"encounter_deck"}"#,
            "",
            "inv_roland",
            22,
        )
        .unwrap();
    let vs_ghoul = session.view_state();
    assert!(
        !vs_ghoul.investigators[0]
            .hand_card_ids
            .contains(&"c_enc_ghoul_1".to_string()),
        "Enemy drawn from encounter_deck must NEVER enter hand!"
    );
    assert!(
        vs_ghoul
            .engagements
            .iter()
            .any(|e| e.enemy_id == "c_enc_ghoul_1" && e.investigator_id == "inv_roland"),
        "Ghoul Minion drawn from encounter_deck must spawn and engage Roland!"
    );
}

#[test]
fn framework_ir_hunter_retaliate_upkeep_hand_limit_empty_deck_and_slot_overflow() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();
    // Advance Act 1a -> Roland is at Hallway, connected to Attic / Cellar / Parlor
    let _ = session
        .trigger_flow_json(
            "seq.advance",
            r#"{"subject":"c_act1"}"#,
            "c_act1",
            "inv_roland",
            2,
        )
        .unwrap();
    // Place Ghoul Minion on top of encounter deck so Mythos draw resolves cleanly without extra ST.2
    {
        let enc_reg = session
            .snapshot_mut()
            .data
            .board
            .regions
            .get_mut("region_encounter_deck")
            .unwrap();
        enc_reg.card_ids.retain(|id| id != "c_enc_ghoul_1");
        enc_reg.card_ids.insert(0, "c_enc_ghoul_1".into());
    }
    // 1. Reveal Attic & spawn Ghoul Priest (01116: Hunter + Retaliate, 2 dmg / 2 hor) at Attic while Roland is at Hallway!
    session.snapshot_mut().data.board.cards.get_mut("loc_attic").unwrap().face = Face::A;
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_priest","location":"loc_attic"}"#,
            "c_priest",
            "inv_roland",
            3,
        )
        .unwrap();
    assert_eq!(session.view_state().cards["c_priest"].place, "on");
    assert!(!session.view_state().engagements.iter().any(|e| e.enemy_id == "c_priest"));

    // 2. Advance round via pure framework IR:
    //    - Enemy 3.2 `hunter:move` moves Ghoul Priest Attic -> Hallway + `framework:auto_engage` engages Roland!
    //    - Enemy 3.3 `framework:enemy_3_3` attacks Roland (2 dmg / 2 hor) and exhausts Ghoul Priest!
    //    - Upkeep 4.3 `framework:upkeep_4_3` readies Ghoul Priest!
    //    - Mythos 1.2 + 1.4 places 1 doom on Agenda 1a & draws Ghoul Minion!
    let mut round_out = session.advance_round(4).unwrap();
    while let IrRunOutcome::NeedInteraction { .. } = round_out {
        let step = session.resolve_interaction_timeout(5).unwrap();
        round_out = match step {
            InteractionStepDto::NeedInteraction { interaction, gen } => {
                IrRunOutcome::NeedInteraction { gen, interaction }
            }
            InteractionStepDto::Resolved { gen, .. } => IrRunOutcome::Done {
                gen,
                created: true,
                trace: vec![],
            },
            InteractionStepDto::FailedEmpty { gen, reason } => IrRunOutcome::Halt { gen, reason },
        };
    }
    let vs_r2 = session.view_state();
    assert_eq!(vs_r2.round, 2);
    assert!(
        vs_r2
            .engagements
            .iter()
            .any(|e| e.enemy_id == "c_priest" && e.investigator_id == "inv_roland"),
        "hunter:move + framework:auto_engage must move Ghoul Priest from Attic to Hallway and engage Roland"
    );
    assert_eq!(vs_r2.cards["c_priest"].place, "threat_area");
    assert!(
        !vs_r2.cards["c_priest"].exhausted,
        "Upkeep 4.3 must ready Ghoul Priest after Enemy 3.3 exhausted it"
    );
    assert_eq!(vs_r2.investigators[0].damage, 2, "Ghoul Priest Enemy 3.3 must deal 2 damage");
    assert_eq!(vs_r2.investigators[0].horror, 2, "Ghoul Priest Enemy 3.3 must deal 2 horror");
    assert_eq!(vs_r2.cards["c_agenda1"].tokens.get("doom").copied(), Some(1));

    // 3. `retaliate:attack` via `fp-keyword-ir.json`: failed Fight vs ready Ghoul Priest deals +2 dmg / +2 hor!
    session.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::symbol(
        "tok_af",
        "autofail",
    )];
    let pw_ret = match session.open_action_window("inv_roland", 6).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    let after_ret = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_ret.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:fight:c_priest".into()),
            },
        })
        .unwrap();
    assert!(matches!(after_ret, InteractionStepDto::Resolved { .. }));
    let vs_ret = session.view_state();
    assert_eq!(
        vs_ret.investigators[0].damage, 4,
        "Failed Fight vs Ghoul Priest must trigger retaliate:attack (+2 damage)"
    );
    assert_eq!(
        vs_ret.investigators[0].horror, 4,
        "Failed Fight vs Ghoul Priest must trigger retaliate:attack (+2 horror)"
    );

    // 4. `crate::slot` Hand Slot Overflow Exact-Cover (2 Hands base):
    //    Give Roland 3 Hand assets (.45 Auto x2 + extra Hand weapon) and 15 resources -> playing 3rd Hand weapon
    //    MUST suspend with `slot_exact_cover`, reject non-minimal 2-card discard, and accept valid 1-card discard!
    {
        let snap = session.snapshot_mut();
        snap.data.board.cards.insert(
            "c_machete_test".into(),
            arkham_rules::world::Card {
                id: "c_machete_test".into(),
                definition_id: "01520".into(),
                card_type: arkham_rules::world::CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                ..arkham_rules::world::Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("hand_inv_roland")
            .unwrap()
            .card_ids
            .push("c_machete_test".into());
        // Also place an unrelated Ally (Guard Dog 01521) in play_area to prove Hand overflow
        // NEVER lists unrelated Ally assets in `slot_exact_cover` candidates!
        snap.data.board.cards.insert(
            "c_unrelated_ally_test".into(),
            arkham_rules::world::Card {
                id: "c_unrelated_ally_test".into(),
                definition_id: "01521".into(),
                card_type: arkham_rules::world::CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                ..arkham_rules::world::Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("play_area_inv_roland")
            .unwrap()
            .card_ids
            .push("c_unrelated_ally_test".into());
        // Disengage enemies so playing assets doesn't trigger AOO
        snap.data.facts.relations.clear();
        snap.data
            .board
            .regions
            .get_mut("threat_area_inv_roland")
            .unwrap()
            .card_ids
            .clear();
    }
    let _ = session
        .commit_intents(&[
            arkham_rules::intent::Intent::TransferToken {
                token_type: "resource".into(),
                amount: 15,
                from_region: "$supply".into(),
                to_region: "resource_pool_inv_roland".into(),
            },
            arkham_rules::intent::Intent::SetSeatActions {
                investigator_id: "inv_roland".into(),
                actions_remaining: 3,
            },
        ])
        .unwrap();
    // Move c_45_1 and c_45_2 into play_area directly (2/2 Hands occupied)
    for cid in ["c_45_1", "c_45_2"] {
        let from_rid = session
            .snapshot()
            .data
            .board
            .regions
            .iter()
            .find(|(_, r)| r.card_ids.iter().any(|c| c == cid))
            .map(|(id, _)| id.clone())
            .unwrap();
        let _ = session
            .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
                card_id: cid.into(),
                from_region: from_rid,
                to_region: "play_area_inv_roland".into(),
            }])
            .unwrap();
    }
    // Play 3rd Hand weapon (Machete 01520) via Action Window -> MUST open `slot_exact_cover` PI!
    let pw_slot = match session.open_action_window("inv_roland", 7).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    let slot_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_slot.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play_asset:c_machete_test".into()),
            },
        })
        .unwrap();
    let slot_pi = match slot_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected slot_exact_cover PI on 3rd Hand asset, got {other:?}"),
    };
    assert_eq!(slot_pi.prompt, "slot_exact_cover");
    // Unrelated Ally (`c_unrelated_ally_test`) MUST NOT appear in Hand overflow candidates,
    // and `quantity` MUST be exact(1) (not loose range 1..=N)!
    match &slot_pi.payload {
        arkham_rules::interaction::InteractionPayload::PickEntities {
            candidates,
            quantity,
            ..
        } => {
            let ids: std::collections::BTreeSet<&str> =
                candidates.iter().map(|c| c.entity_id.as_str()).collect();
            assert_eq!(
                ids,
                std::collections::BTreeSet::from(["c_45_1", "c_45_2"]),
                "Hand overflow pool must contain ONLY Hand assets (never unrelated Ally)"
            );
            assert_eq!(
                *quantity,
                arkham_rules::interaction::QuantitySpec::exact(1),
                "3rd 1-Hand asset over two 1-Hand assets must require exact(1) discard"
            );
        }
        other => panic!("expected PickEntities for slot_exact_cover, got {other:?}"),
    }

    // Non-exact-cover (discarding BOTH .45 Autos when discarding 1 clears overflow) MUST be rejected and keep PI open!
    let bad_slot = session.submit_interaction(InteractionAnswer {
        interaction_id: slot_pi.interaction_id.clone(),
        payload: InteractionAnswerPayload::PickedEntities {
            entity_ids: vec!["c_45_1".into(), "c_45_2".into()],
        },
    });
    assert!(
        bad_slot.is_err(),
        "Non-minimal discard of 2 one-hand weapons must be rejected by slot exact-cover kernel"
    );
    assert!(
        session.has_pending_interaction(),
        "Rejected non-exact-cover answer must preserve pending slot_exact_cover PI"
    );

    // Valid exact cover (discard 1 `.45 Automatic`) resolves cleanly & runs leave-play cleanup!
    let ok_slot = session
        .submit_interaction(InteractionAnswer {
            interaction_id: slot_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["c_45_1".into()],
            },
        })
        .unwrap();
    assert!(matches!(ok_slot, InteractionStepDto::Resolved { .. }));
    let vs_slot = session.view_state();
    assert_eq!(vs_slot.cards["c_45_1"].place, "investigator_discard");
    assert_eq!(vs_slot.cards["c_45_2"].place, "play_area");
    assert_eq!(vs_slot.cards["c_machete_test"].place, "play_area");
    assert_eq!(vs_slot.cards["c_unrelated_ally_test"].place, "play_area");
    // Remove synthetic unrelated Ally before Step 5 so empty-deck horror lands directly on Roland.
    {
        let snap = session.snapshot_mut();
        snap.data
            .board
            .regions
            .get_mut("play_area_inv_roland")
            .unwrap()
            .card_ids
            .retain(|id| id != "c_unrelated_ally_test");
        snap.data.board.cards.remove("c_unrelated_ally_test");
    }

    // 5. Upkeep 4.5 (`framework:upkeep_4_5`) 8-card hand-size check + Empty Deck Reshuffle Horror (`framework:draw_card`):
    //    Empty investigator deck -> put 9 non-weakness cards in hand and the rest (non-weakness) in discard!
    //    Calling `seq.draw(amount: 1)` on empty deck reshuffles discard, draws 1 card, and deals +1 horror!
    let deck_cards: Vec<String> = session
        .snapshot()
        .region_for_place("inv_roland", "investigator_deck")
        .map(|r| r.card_ids.clone())
        .unwrap_or_default();
    let mut intents = Vec::new();
    let mut moved_to_hand = 0usize;
    for cid in deck_cards {
        let is_weak = session
            .snapshot()
            .data
            .board
            .cards
            .get(&cid)
            .is_some_and(|c| c.definition_id == "01507" || c.definition_id == "01597");
        let dest = if is_weak {
            "removed_from_game"
        } else if moved_to_hand < 9 {
            moved_to_hand += 1;
            "hand_inv_roland"
        } else {
            "investigator_discard_inv_roland"
        };
        if dest == "removed_from_game" {
            session
                .snapshot_mut()
                .data
                .board
                .regions
                .entry("region_removed_from_game".into())
                .or_insert_with(|| arkham_rules::world::Region {
                    id: "region_removed_from_game".into(),
                    place: "removed_from_game".into(),
                    ..arkham_rules::world::Region::default()
                });
            intents.push(arkham_rules::intent::Intent::MoveCard {
                card_id: cid,
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "region_removed_from_game".into(),
            });
        } else {
            intents.push(arkham_rules::intent::Intent::MoveCard {
                card_id: cid,
                from_region: "investigator_deck_inv_roland".into(),
                to_region: dest.into(),
            });
        }
    }
    let _ = session.commit_intents(&intents).unwrap();
    let horror_before_empty = session.view_state().investigators[0].horror;
    let hand_before_empty = session.view_state().investigators[0].hand_card_ids.len();
    assert!(hand_before_empty >= 8);
    let _ = session
        .trigger_flow_json(
            "seq.draw",
            r#"{"amount":1,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            8,
        )
        .unwrap();
    let vs_after_empty = session.view_state();
    assert_eq!(
        vs_after_empty.investigators[0].horror,
        horror_before_empty + 1,
        "Drawing from empty player deck must reshuffle discard and deal 1 horror via framework:draw_card"
    );
    let hand_now = vs_after_empty.investigators[0].hand_card_ids.len();
    assert_eq!(hand_now, hand_before_empty + 1);

    // Now invoke `seq.upkeep(step: check_hand_size)` -> MUST prompt `discard_to_limit` for `hand_now - 8` cards!
    let hs_out = session
        .trigger_flow_json(
            "seq.upkeep",
            r#"{"step":"check_hand_size","investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            9,
        )
        .unwrap();
    let hs_pi = match hs_out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected discard_to_limit PI when hand > 8, got {other:?}"),
    };
    assert_eq!(hs_pi.prompt, "discard_to_limit");
    let excess = hand_now - 8;
    let to_discard: Vec<String> = vs_after_empty.investigators[0]
        .hand_card_ids
        .iter()
        .take(excess)
        .cloned()
        .collect();
    let hs_done = session
        .submit_interaction(InteractionAnswer {
            interaction_id: hs_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: to_discard,
            },
        })
        .unwrap();
    assert!(matches!(hs_done, InteractionStepDto::Resolved { .. }));
    assert_eq!(
        session.view_state().investigators[0].hand_card_ids.len(),
        8,
        "Upkeep 4.5 must discard down to exact hand limit 8"
    );
}

#[test]
fn ability_validity_dry_run_blocks_roland_evidence_hunch_at_zero_clues_and_checks_l6_l7() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();

    // Give Roland 5 resources, put Working a Hunch (`01537`) & Evidence! (`01522`) in hand,
    // Beat Cop (`01518`), .45 Automatic (`01516`, 0 ammo!), and Flashlight (`01587`, 3 supplies) in play,
    // and Cover Up (`01507`, 3 clues!) in threat area.
    // Remove ALL clues from Study -> Study now has 0 clues!
    {
        let snap = session.snapshot_mut();
        snap.data
            .board
            .regions
            .get_mut("tokens_loc_study")
            .unwrap()
            .token_stacks
            .insert("clue".into(), 0);
        snap.data
            .board
            .regions
            .entry("tokens_c_flashlight_1".into())
            .or_insert_with(|| arkham_rules::world::Region {
                id: "tokens_c_flashlight_1".into(),
                host_card_id: "c_flashlight_1".into(),
                place: "tokens".into(),
                ..arkham_rules::world::Region::default()
            })
            .token_stacks
            .insert("supply".into(), 3);
        snap.data
            .board
            .regions
            .entry("tokens_c_coverup".into())
            .or_insert_with(|| arkham_rules::world::Region {
                id: "tokens_c_coverup".into(),
                host_card_id: "c_coverup".into(),
                place: "tokens".into(),
                ..arkham_rules::world::Region::default()
            })
            .token_stacks
            .insert("clue".into(), 3);
    }
    let _ = session
        .commit_intents(&[
            arkham_rules::intent::Intent::TransferToken {
                token_type: "resource".into(),
                amount: 5,
                from_region: "$supply".into(),
                to_region: "resource_pool_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_hunch_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_evidence_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_beatcop_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "play_area_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_45_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "play_area_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_flashlight_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "play_area_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_coverup".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "threat_area_inv_roland".into(),
            },
        ])
        .unwrap();

    // 1. At 0-clue Study (with Cover Up in threat area!), spawn & defeat Ghoul Minion:
    //    NEITHER Roland `01501:reaction:0` NOR Evidence! `01522:play:0` may trigger!
    //    (Official RR + Cover Up FAQ: 0 clues means `discover_clue` has NO potential to change game state!)
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_enc_ghoul_1","location":"loc_study"}"#,
            "c_enc_ghoul_1",
            "inv_roland",
            10,
        )
        .unwrap();
    let kill_at_zero = session
        .trigger_flow_json(
            "seq.effect.deal",
            r#"{"kind":"damage","amount":2,"target":"c_enc_ghoul_1"}"#,
            "inv_roland",
            "inv_roland",
            11,
        )
        .unwrap();
    assert!(
        matches!(kill_at_zero, IrRunOutcome::Done { .. }),
        "At 0-clue location, Roland reaction & Evidence! must NOT open ResponseWindow (got {kill_at_zero:?})"
    );
    assert_eq!(session.view_state().investigators[0].clues, 0);

    // 2. Open Action Window at 0-clue Study (0 enemies):
    //    - Working a Hunch (`01537:play:0`): DISABLED (`effect_no_change`)
    //    - Beat Cop (`01518:free:0`): DISABLED (`effect_no_change`, 0 enemies)
    //    - .45 Automatic (`01516:action:0`, 0 ammo): DISABLED (`cannot_pay_cost`)
    //    - Basic Investigate & Flashlight (3 supplies): STILL ENABLED (skill test allowed at 0 clues!)
    let pw_zero = match session.open_action_window("inv_roland", 12).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    if let InteractionPayload::PlayerWindow { entries, .. } = &pw_zero.payload {
        let hunch = entries
            .iter()
            .find(|e| e.ability_id == "01537:play:0")
            .expect("Working a Hunch entry");
        assert!(!hunch.enabled, "Working a Hunch must be disabled at 0-clue location");
        assert_eq!(hunch.disabled_reason, "effect_no_change");

        let beatcop = entries
            .iter()
            .find(|e| e.ability_id == "01518:free:0")
            .expect("Beat Cop free entry");
        assert!(!beatcop.enabled, "Beat Cop [free] must be disabled with 0 enemies");
        assert_eq!(beatcop.disabled_reason, "effect_no_change");

        let pistol = entries
            .iter()
            .find(|e| e.ability_id == "01516:action:0")
            .expect(".45 Automatic action entry");
        assert!(!pistol.enabled, ".45 Automatic must be disabled with 0 ammo");
        assert_eq!(pistol.disabled_reason, "cannot_pay_cost");

        let flashlight = entries
            .iter()
            .find(|e| e.ability_id == "01587:action:0")
            .expect("Flashlight action entry");
        assert!(flashlight.enabled, "Flashlight with 3 supplies must stay enabled at 0-clue location");
    } else {
        panic!("expected PlayerWindow");
    }

    // 3. Place 1 clue on Study & spawn 2nd Ghoul Minion -> Working a Hunch & Beat Cop now ENABLED!
    //    Defeating the enemy NOW opens ResponseWindow offering BOTH Roland `01501:reaction:0` AND `Evidence!` `01522:play:0`!
    session
        .snapshot_mut()
        .data
        .board
        .regions
        .get_mut("tokens_loc_study")
        .unwrap()
        .token_stacks
        .insert("clue".into(), 1);
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_enc_ghoul_2","location":"loc_study"}"#,
            "c_enc_ghoul_2",
            "inv_roland",
            13,
        )
        .unwrap();
    let pw_one = match session.open_action_window("inv_roland", 14).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    if let InteractionPayload::PlayerWindow { entries, .. } = &pw_one.payload {
        assert!(entries.iter().any(|e| e.ability_id == "01537:play:0" && e.enabled));
        assert!(entries.iter().any(|e| e.ability_id == "01518:free:0" && e.enabled));
    }

    // Defeat 2nd Ghoul Minion with 1 clue on Study -> ResponseWindow MUST offer Roland + Evidence!
    let kill_at_one = session
        .trigger_flow_json(
            "seq.effect.deal",
            r#"{"kind":"damage","amount":2,"target":"c_enc_ghoul_2"}"#,
            "inv_roland",
            "inv_roland",
            15,
        )
        .unwrap();
    let rw_pi = match kill_at_one {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected ResponseWindow at 1-clue Study, got {other:?}"),
    };
    if let InteractionPayload::ResponseWindow { entries, .. } = &rw_pi.payload {
        assert!(entries.iter().any(|e| e.ability_id == "01501:reaction:0"));
        assert!(entries.iter().any(|e| e.ability_id == "01522:play:0"));
        // Trigger Evidence! -> pays 1 resource (5 -> 4), discards c_evidence_1,
        // and Cover Up's `would` reaction (`01507:reaction:0`) is offered to replace discovering the clue!
        let ev_entry = entries
            .iter()
            .find(|e| e.ability_id == "01522:play:0")
            .unwrap()
            .entry_id
            .clone();
        let after_ev = session
            .submit_interaction(InteractionAnswer {
                interaction_id: rw_pi.interaction_id,
                payload: InteractionAnswerPayload::ResponseWindowChoice {
                    entry_id: Some(ev_entry),
                },
            })
            .unwrap();
        // Cover Up (`01507:reaction:0`) `would` replacement window pops! Trigger it -> removes 1 clue from Cover Up!
        let coverup_pi = match after_ev {
            InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
            other => panic!("expected Cover Up `would` ResponseWindow, got {other:?}"),
        };
        let cu_entry = match &coverup_pi.payload {
            InteractionPayload::ResponseWindow { entries, .. } => entries
                .iter()
                .find(|e| e.ability_id == "01507:reaction:0")
                .expect("Cover Up reaction must be offered")
                .entry_id
                .clone(),
            other => panic!("expected ResponseWindow, got {other:?}"),
        };
        let after_cu = session
            .submit_interaction(InteractionAnswer {
                interaction_id: coverup_pi.interaction_id,
                payload: InteractionAnswerPayload::ResponseWindowChoice {
                    entry_id: Some(cu_entry),
                },
            })
            .unwrap();
        // Because Cover Up replaced discovering the clue, Study still has 1 clue, Cover Up dropped 3 -> 2,
        // and the outer `seq.effect.defeat` after-window may still offer Roland's reaction (pass it if open).
        if let InteractionStepDto::NeedInteraction { interaction, .. } = after_cu {
            let _ = session
                .submit_interaction(InteractionAnswer {
                    interaction_id: interaction.interaction_id,
                    payload: InteractionAnswerPayload::ResponseWindowChoice { entry_id: None },
                })
                .unwrap();
        }
        let vs_cu = session.view_state();
        assert_eq!(vs_cu.investigators[0].resources, 4, "Evidence! must spend 1 resource");
        assert_eq!(vs_cu.cards["c_evidence_1"].place, "investigator_discard");
        assert_eq!(
            vs_cu.cards["c_coverup"].tokens.get("clue").copied(),
            Some(2),
            "Cover Up replacement must remove 1 clue from Cover Up (3 -> 2)"
        );
        assert_eq!(
            vs_cu.locations.iter().find(|l| l.card_id == "loc_study").unwrap().clues,
            1,
            "Cover Up `seq.replace.instead` must replace (not duplicate) discovering the clue at Study!"
        );
    } else {
        panic!("expected ResponseWindow payload");
    }
}

#[test]
fn interactive_reveal_prompts_pause_before_encounter_settle_and_on_chaos_token_reveal() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    session.set_interactive_skill_tests(true);
    session.set_interactive_reveal_prompts(true);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();

    // 1. Put Ancient Evils (`01166`) on top of encounter_deck and draw -> MUST pause on `encounter_reveal:c_enc_evils_1`
    //    BEFORE placing doom on Agenda 1a!
    {
        let enc = session
            .snapshot_mut()
            .data
            .board
            .regions
            .get_mut("region_encounter_deck")
            .unwrap();
        enc.card_ids.retain(|id| id != "c_enc_evils_1");
        enc.card_ids.insert(0, "c_enc_evils_1".into());
    }
    let enc_out = session
        .trigger_flow_json(
            "seq.draw",
            r#"{"amount":1,"investigator":"inv_roland","source":"encounter_deck"}"#,
            "",
            "inv_roland",
            10,
        )
        .unwrap();
    let enc_pi = match enc_out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected encounter_reveal confirmation pause, got {other:?}"),
    };
    assert_eq!(enc_pi.prompt, "encounter_reveal:c_enc_evils_1");
    assert_eq!(
        session.view_state().cards["c_agenda1"]
            .tokens
            .get("doom")
            .copied()
            .unwrap_or(0),
        0,
        "Doom must NOT be placed before player confirms encounter_reveal!"
    );

    // Confirm encounter_reveal -> Ancient Evils settles, places 1 doom, and discards to encounter_discard!
    let enc_done = session
        .submit_interaction(InteractionAnswer {
            interaction_id: enc_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("resolve".into()),
            },
        })
        .unwrap();
    assert!(matches!(enc_done, InteractionStepDto::Resolved { .. }));
    let vs_evils = session.view_state();
    assert_eq!(vs_evils.cards["c_agenda1"].tokens.get("doom").copied(), Some(1));
    assert_eq!(vs_evils.cards["c_enc_evils_1"].place, "encounter_discard");

    // 2. Investigate Study with forced `elder_sign` chaos token -> pauses on `chaos_token_reveal`
    //    with revealed token still visible in chaos_bag and structured `last_chaos_reveal` JSON!
    session.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::symbol(
        "tok_es",
        "eldersign",
    )];
    let st_out = session
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"intellect","difficulty":2,"investigator":"inv_roland","test_kind":"investigation"}"#,
            "loc_study",
            "inv_roland",
            20,
        )
        .unwrap();
    let chaos_pi = match st_out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected chaos_token_reveal confirmation pause, got {other:?}"),
    };
    assert_eq!(chaos_pi.prompt, "chaos_token_reveal");
    let vs_mid = session.view_state();
    assert_eq!(vs_mid.chaos_bag.revealed_tokens, vec!["eldersign"]);
    let reveal_json: serde_json::Value =
        serde_json::from_str(vs_mid.remembered.get("last_chaos_reveal").unwrap()).unwrap();
    assert_eq!(reveal_json["token"], "elder_sign");
    assert_eq!(reveal_json["success"], true);
    assert_eq!(reveal_json["modified"], 5); // base 3 + Roland elder_sign (+2 clues at Study) = 5!

    // Confirm chaos_token_reveal -> finishes ST.8 cleanup & returns elder_sign to bag!
    let chaos_done = session
        .submit_interaction(InteractionAnswer {
            interaction_id: chaos_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("continue".into()),
            },
        })
        .unwrap();
    assert!(matches!(chaos_done, InteractionStepDto::Resolved { .. }));
    assert!(session.view_state().chaos_bag.revealed_tokens.is_empty());
}

#[test]
fn multiple_responses_at_same_timing_window_return_and_continue_responding() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();

    // Study has 2 clues! Put TWO copies of Evidence! (`c_evidence_1`, `c_evidence_2`) in Roland's hand
    // plus 5 resources -> defeating 1 enemy opens `after seq.effect.defeat` with 3 eligible responses:
    // Roland `01501:reaction:0`, `c_evidence_1`, and `c_evidence_2`!
    let _ = session
        .commit_intents(&[
            arkham_rules::intent::Intent::TransferToken {
                token_type: "resource".into(),
                amount: 5,
                from_region: "$supply".into(),
                to_region: "resource_pool_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_evidence_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_evidence_2".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
        ])
        .unwrap();

    // Spawn & defeat Ghoul Minion at 2-clue Study
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_enc_ghoul_1","location":"loc_study"}"#,
            "c_enc_ghoul_1",
            "inv_roland",
            10,
        )
        .unwrap();
    let kill_out = session
        .trigger_flow_json(
            "seq.effect.deal",
            r#"{"kind":"damage","amount":2,"target":"c_enc_ghoul_1"}"#,
            "inv_roland",
            "inv_roland",
            11,
        )
        .unwrap();

    // Response pass #1: MUST offer Roland + Evidence! #1 + Evidence! #2 (3 responses!)
    let rw1 = match kill_out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected 1st ResponseWindow, got {other:?}"),
    };
    let ev1_eid = match &rw1.payload {
        InteractionPayload::ResponseWindow { entries, .. } => {
            assert_eq!(entries.len(), 3, "Expected 3 responses (Roland + 2x Evidence!), got {entries:?}");
            entries
                .iter()
                .find(|e| e.card_id == "c_evidence_1")
                .unwrap()
                .entry_id
                .clone()
        }
        other => panic!("expected ResponseWindow, got {other:?}"),
    };

    // Trigger Evidence! #1 -> discovers clue #1 (1 clue remains at Study) -> MUST RETURN to `after seq.effect.defeat`!
    let step2 = session
        .submit_interaction(InteractionAnswer {
            interaction_id: rw1.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(ev1_eid),
            },
        })
        .unwrap();
    let rw2 = match step2 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected timing-window RETURN with remaining responses, got {other:?}"),
    };
    let roland_eid = match &rw2.payload {
        InteractionPayload::ResponseWindow { entries, .. } => {
            assert_eq!(
                entries.len(),
                2,
                "After c_evidence_1 resolved, timing window must return with Roland + c_evidence_2 (got {entries:?})"
            );
            assert!(!entries.iter().any(|e| e.card_id == "c_evidence_1"));
            entries
                .iter()
                .find(|e| e.ability_id == "01501:reaction:0")
                .unwrap()
                .entry_id
                .clone()
        }
        other => panic!("expected 2nd ResponseWindow, got {other:?}"),
    };

    // Trigger Roland's reaction -> discovers clue #2 (0 clues now remain at Study!) ->
    // Returning to `after seq.effect.defeat` re-runs L7 validity on `c_evidence_2` -> 0 clues -> window closes cleanly!
    let step3 = session
        .submit_interaction(InteractionAnswer {
            interaction_id: rw2.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(roland_eid),
            },
        })
        .unwrap();
    assert!(
        matches!(step3, InteractionStepDto::Resolved { .. }),
        "Once 0 clues remain, timing return must re-check L7 validity and NOT offer c_evidence_2 (got {step3:?})"
    );
    let vs = session.view_state();
    assert_eq!(vs.investigators[0].clues, 2, "Evidence! #1 + Roland must discover both clues at Study");
    assert_eq!(vs.investigators[0].resources, 4);
    assert_eq!(vs.cards["c_evidence_1"].place, "investigator_discard");
    assert_eq!(vs.cards["c_evidence_2"].place, "hand");

    // =========================================================================
    // Part 2: Timing-window return inside `SkillTestRuntimePhase::DetermineSuccessAfterWindow`!
    // Give Study 2 clues again, equip Rabbit's Foot (`01575`) in play and put Look what I found!
    // (`01579`) in hand. Fail an investigation by 1 (Intellect 3 vs Shroud 2, forced -2 token -> 1 vs 2):
    // Pass #1 offers BOTH `01575:reaction:0` AND `01579:play:0`.
    // Trigger `01575:reaction:0` (draws 1 card) -> MUST return to `after seq.skill_test(determine_success)`
    // still offering `01579:play:0`! Then trigger `01579:play:0` (discovers 2 clues) -> closes cleanly!
    // =========================================================================
    {
        use arkham_rules::world::{Card, CardType, Face};
        let snap = session.snapshot_mut();
        snap.data.board.cards.insert(
            "c_rabbits_foot".into(),
            Card {
                id: "c_rabbits_foot".into(),
                definition_id: "01575".into(),
                card_type: CardType::Asset,
                owner_id: "inv_roland".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                exhausted: false,
                ..Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("play_area_inv_roland")
            .unwrap()
            .card_ids
            .push("c_rabbits_foot".into());
        snap.data.board.cards.insert(
            "c_lwif".into(),
            Card {
                id: "c_lwif".into(),
                definition_id: "01579".into(),
                card_type: CardType::Event,
                owner_id: "inv_roland".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                exhausted: false,
                ..Card::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("hand_inv_roland")
            .unwrap()
            .card_ids
            .push("c_lwif".into());
    }
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::TransferToken {
            token_type: "clue".into(),
            amount: 2,
            from_region: "$supply".into(),
            to_region: "tokens_loc_study".into(),
        }])
        .unwrap();
    let hand_before_rf = session
        .view_state()
        .cards
        .values()
        .filter(|c| c.place == "hand")
        .count();

    let inv_out = session
        .trigger_flow_json(
            "seq.skill_test",
            r#"{"skill":"intellect","difficulty":2,"test_kind":"investigation","investigator":"inv_roland","forced_chaos_token":"-2"}"#,
            "loc_study",
            "inv_roland",
            12,
        )
        .unwrap();
    // Skip ST.2 commit if prompted
    let st_rw1 = match inv_out {
        IrRunOutcome::NeedInteraction { interaction, .. }
            if matches!(interaction.payload, InteractionPayload::PickEntities { .. }) =>
        {
            match session
                .submit_interaction(InteractionAnswer {
                    interaction_id: interaction.interaction_id,
                    payload: InteractionAnswerPayload::PickedEntities {
                        entity_ids: vec![],
                    },
                })
                .unwrap()
            {
                InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
                other => panic!("expected skill test 1st ResponseWindow, got {other:?}"),
            }
        }
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected skill test interaction, got {other:?}"),
    };
    let rf_eid = match &st_rw1.payload {
        InteractionPayload::ResponseWindow { entries, .. } => {
            assert_eq!(
                entries.len(),
                2,
                "Expected BOTH Rabbit's Foot (01575) and Look what I found! (01579), got {entries:?}"
            );
            entries
                .iter()
                .find(|e| e.ability_id == "01575:reaction:0")
                .unwrap()
                .entry_id
                .clone()
        }
        other => panic!("expected ResponseWindow, got {other:?}"),
    };

    // Resolve Rabbit's Foot -> MUST RETURN to `after seq.skill_test(determine_success)` offering `01579:play:0`!
    let st_step2 = session
        .submit_interaction(InteractionAnswer {
            interaction_id: st_rw1.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(rf_eid),
            },
        })
        .unwrap();
    let st_rw2 = match st_step2 {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected skill test timing-window RETURN for Look what I found!, got {other:?}"),
    };
    let lwif_eid = match &st_rw2.payload {
        InteractionPayload::ResponseWindow { entries, .. } => {
            assert_eq!(
                entries.len(),
                1,
                "After Rabbit's Foot resolved, only Look what I found! should remain (got {entries:?})"
            );
            assert_eq!(entries[0].ability_id, "01579:play:0");
            entries[0].entry_id.clone()
        }
        other => panic!("expected 2nd skill-test ResponseWindow, got {other:?}"),
    };

    // Resolve Look what I found! -> discovers 2 clues and finishes skill test cleanly!
    let st_step3 = session
        .submit_interaction(InteractionAnswer {
            interaction_id: st_rw2.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(lwif_eid),
            },
        })
        .unwrap();
    assert!(
        matches!(st_step3, InteractionStepDto::Resolved { .. }),
        "Expected skill test to resolve after all reactions finish, got {st_step3:?}"
    );
    let vs2 = session.view_state();
    assert_eq!(vs2.investigators[0].clues, 4, "Look what I found! must discover 2 more clues");
    assert_eq!(vs2.cards["c_lwif"].place, "investigator_discard");
    assert!(vs2.cards["c_rabbits_foot"].exhausted);
    let hand_after = vs2.cards.values().filter(|c| c.place == "hand").count();
    assert_eq!(
        hand_after, hand_before_rf,
        "Drew 1 card from Rabbit's Foot and discarded 1 card (Look what I found!) -> net hand size unchanged"
    );
}

#[test]
fn paced_phase_banners_undo_skips_non_decisions_and_comprehensive_chronicle_log() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    session.set_interactive_skill_tests(true);
    session.set_interactive_reveal_prompts(true);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    session.set_rng_seed(20261229);

    // 1. Pick difficulty ("standard") + run opening setup -> Mulligan
    let diff_pi = match session
        .trigger_flow_json(
            "seq.campaign",
            r#"{"step":"campaign_setup","campaign_id":"night_of_the_zealot"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap()
    {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected picked_difficulty, got {other:?}"),
    };
    assert_eq!(session.undo_depth(), 0, "Difficulty screen starts with 0 undo depth");
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: diff_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("standard".into()),
            },
        })
        .unwrap();
    let _mul_pi = match session.run_opening_setup(2).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected mulligan_cards, got {other:?}"),
    };
    assert_eq!(session.undo_depth(), 1, "Mulligan can undo back to difficulty selection");

    // Verify Undo from Mulligan cleanly returns to picked_difficulty and can proceed again!
    assert!(session.undo());
    assert_eq!(
        session.pending_interaction().unwrap().prompt,
        "picked_difficulty"
    );
    let diff_id2 = session.pending_interaction().unwrap().interaction_id.clone();
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: diff_id2,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("standard".into()),
            },
        })
        .unwrap();
    let mul_pi2 = match session.run_opening_setup(3).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected mulligan_cards after redo, got {other:?}"),
    };
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: mul_pi2.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities { entity_ids: vec![] },
        })
        .unwrap();
    assert_eq!(session.undo_depth(), 2);

    // 2. Round 1: Investigate Study -> commit_cards -> chaos_token_reveal (non-decision!) -> Undo skips chaos_token_reveal!
    let pw1 = match session.open_action_window("inv_roland", 10).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Round 1 action window, got {other:?}"),
    };
    let st2_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw1.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:investigate:loc_study".into()),
            },
        })
        .unwrap();
    let depth_before_st3 = session.undo_depth();
    let chaos_pi = match st2_step {
        InteractionStepDto::NeedInteraction { interaction, .. }
            if interaction.prompt == "commit_cards" =>
        {
            match session
                .submit_interaction(InteractionAnswer {
                    interaction_id: interaction.interaction_id,
                    payload: InteractionAnswerPayload::PickedEntities { entity_ids: vec![] },
                })
                .unwrap()
            {
                InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
                other => panic!("expected chaos_token_reveal, got {other:?}"),
            }
        }
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected commit_cards or chaos_token_reveal, got {other:?}"),
    };
    assert_eq!(chaos_pi.prompt, "chaos_token_reveal");
    let depth_at_chaos = session.undo_depth();
    assert!(depth_at_chaos >= depth_before_st3);

    // Submitting `chaos_token_reveal` MUST NOT push an undo checkpoint!
    let mut after_chaos = session
        .submit_interaction(InteractionAnswer {
            interaction_id: chaos_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("continue".into()),
            },
        })
        .unwrap();
    assert_eq!(
        session.undo_depth(),
        depth_at_chaos,
        "chaos_token_reveal must NOT push an undo checkpoint!"
    );
    while let InteractionStepDto::NeedInteraction { .. } = after_chaos {
        after_chaos = session.resolve_interaction_timeout(11).unwrap();
    }

    // Pressing Undo after chaos_token_reveal finished MUST land on real decision (`commit_cards` or `investigation_action_window`), NEVER `chaos_token_reveal`!
    assert!(session.undo());
    let undone_prompt = session
        .pending_interaction()
        .map(|r| r.prompt.clone())
        .unwrap_or_default();
    assert_ne!(
        undone_prompt, "chaos_token_reveal",
        "Undo must NEVER bounce back into auto-dwell chaos_token_reveal!"
    );
    assert!(
        undone_prompt == "commit_cards" || undone_prompt == "investigation_action_window",
        "Unexpected undo landing prompt: {undone_prompt}"
    );
    // Roll back to `investigation_action_window` if landed on `commit_cards`
    if undone_prompt == "commit_cards" {
        assert!(session.undo());
        assert_eq!(
            session.pending_interaction().unwrap().prompt,
            "investigation_action_window"
        );
    }

    // 3. Take 1 basic action (gain resource) and then End Turn -> watch ALL 4 paced phase banners!
    let pw_res = session.pending_interaction().unwrap().interaction_id.clone();
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_res,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:resource".into()),
            },
        })
        .unwrap();
    let pw_end = match session.open_action_window("inv_roland", 12).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window before end turn, got {other:?}"),
    };
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw_end.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:end_turn".into()),
            },
        })
        .unwrap();
    let depth_after_end_turn = session.undo_depth();

    // Advance Round with `interactive_reveal_prompts = true`:
    // Must step visibly through `phase_banner:ENEMY:1` -> `phase_banner:UPKEEP:1` -> `phase_banner:MYTHOS:2` -> `encounter_reveal:*` -> `phase_banner:INVESTIGATION:2`!
    let mut seen_banners: Vec<(String, String)> = Vec::new();
    let mut saw_encounter_reveal = false;
    let mut cur_step: Option<arkham_rules::interaction::InteractionRequest> =
        match session.advance_round(20).unwrap() {
        IrRunOutcome::NeedInteraction { interaction, .. } => Some(interaction),
        other => panic!("expected first phase_banner:ENEMY, got {other:?}"),
    };
    let mut guard = 0;
    while let Some(req) = cur_step {
        guard += 1;
        assert!(guard < 40, "phase advance loop exceeded guard");
        let p = req.prompt.clone();
        let step_name = session.view_state().phase_step.clone();
        if p.starts_with("phase_banner:") {
            seen_banners.push((p.clone(), step_name.clone()));
            if p == "phase_banner:INVESTIGATION:2" {
                assert_eq!(
                    session.view_state().investigators[0].actions_remaining,
                    3,
                    "Investigation banner must show 3/3 action pips already refilled!"
                );
            }
            if p == "phase_banner:MYTHOS:2" {
                let ag_id = session.view_state().current_agenda_id.clone();
                let doom = *session.view_state().cards[&ag_id]
                    .tokens
                    .get("doom")
                    .unwrap_or(&0);
                assert_eq!(
                    doom, 1,
                    "Mythos banner must display AFTER +1 doom has landed on Agenda!"
                );
            }
            let d_before = session.undo_depth();
            let next = session
                .submit_interaction(InteractionAnswer {
                    interaction_id: req.interaction_id,
                    payload: InteractionAnswerPayload::PickedOption {
                        option_id: Some("continue".into()),
                    },
                })
                .unwrap();
            assert_eq!(
                session.undo_depth(),
                d_before,
                "phase_banner ({p}) must NOT push an undo checkpoint!"
            );
            cur_step = match next {
                InteractionStepDto::NeedInteraction { interaction, .. } => Some(interaction),
                InteractionStepDto::Resolved { .. } => None,
                other => panic!("unexpected step after {p}: {other:?}"),
            };
        } else if p.starts_with("encounter_reveal:") {
            saw_encounter_reveal = true;
            let d_before = session.undo_depth();
            let next = session
                .submit_interaction(InteractionAnswer {
                    interaction_id: req.interaction_id,
                    payload: InteractionAnswerPayload::PickedOption {
                        option_id: Some("resolve".into()),
                    },
                })
                .unwrap();
            assert_eq!(
                session.undo_depth(),
                d_before,
                "encounter_reveal must NOT push an undo checkpoint!"
            );
            cur_step = match next {
                InteractionStepDto::NeedInteraction { interaction, .. } => Some(interaction),
                InteractionStepDto::Resolved { .. } => None,
                other => panic!("unexpected step after encounter_reveal: {other:?}"),
            };
        } else if p == "chaos_token_reveal" {
            let d_before = session.undo_depth();
            let next = session
                .submit_interaction(InteractionAnswer {
                    interaction_id: req.interaction_id,
                    payload: InteractionAnswerPayload::PickedOption {
                        option_id: Some("continue".into()),
                    },
                })
                .unwrap();
            assert_eq!(session.undo_depth(), d_before);
            cur_step = match next {
                InteractionStepDto::NeedInteraction { interaction, .. } => Some(interaction),
                InteractionStepDto::Resolved { .. } => None,
                other => panic!("unexpected step after chaos_token_reveal: {other:?}"),
            };
        } else {
            // Any real player decision during Mythos (e.g. commit_cards / assign_amounts)
            let next = session.resolve_interaction_timeout(21).unwrap();
            cur_step = match next {
                InteractionStepDto::NeedInteraction { interaction, .. } => Some(interaction),
                InteractionStepDto::Resolved { .. } => None,
                other => panic!("unexpected step after {p}: {other:?}"),
            };
        }
    }

    assert_eq!(
        seen_banners,
        vec![
            ("phase_banner:ENEMY:1".to_string(), "ENEMY".to_string()),
            ("phase_banner:UPKEEP:1".to_string(), "UPKEEP".to_string()),
            ("phase_banner:MYTHOS:2".to_string(), "MYTHOS".to_string()),
            (
                "phase_banner:INVESTIGATION:2".to_string(),
                "INVESTIGATION".to_string()
            ),
        ],
        "Round transition must emit all 4 paced phase banners in canonical order with matching phase_step"
    );
    assert!(saw_encounter_reveal, "Mythos phase must show encounter_reveal");
    assert_eq!(session.view_state().round, 2);

    // 4. Verify comprehensive Chronicle Log captured all major beats!
    let log_texts: Vec<String> = session
        .view_state()
        .chronicle_log
        .into_iter()
        .map(|e| e.text)
        .collect();
    assert!(log_texts.iter().any(|t| t.contains("选择战役难度：普通")), "missing difficulty log: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("起始调度")), "missing mulligan log: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("━━ 第 1 回合 · 调查阶段 ━━")), "missing R1 inv header: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("获得 1 点资源")), "missing gain resource log: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("━━ 敌军阶段 ━━")), "missing enemy header: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("━━ 补给阶段 ━━")), "missing upkeep header: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("抽取手牌")), "missing upkeep draw log: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("━━ 第 2 回合 · 神话阶段 ━━")), "missing mythos header: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("放置 1 枚毁灭")), "missing mythos doom log: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("抽取遭遇牌")), "missing encounter draw log: {log_texts:?}");
    assert!(log_texts.iter().any(|t| t.contains("━━ 第 2 回合 · 调查阶段 ━━")), "missing R2 inv header: {log_texts:?}");

    // 5. Undo all the way back across Round 2 -> Round 1 end-turn -> never hits any non-decision banner!
    while session.undo_depth() > depth_after_end_turn - 1 {
        assert!(session.undo());
        let p = session
            .pending_interaction()
            .map(|r| r.prompt.clone())
            .unwrap_or_default();
        assert!(!p.starts_with("phase_banner:"), "Undo must never land on phase_banner: {p}");
        assert!(!p.starts_with("encounter_reveal:"), "Undo must never land on encounter_reveal: {p}");
        assert_ne!(p, "chaos_token_reveal", "Undo must never land on chaos_token_reveal");
    }
    assert_eq!(session.view_state().round, 1, "Undoing past Round 2 must cleanly restore Round 1!");
    assert_eq!(
        session.pending_interaction().unwrap().prompt,
        "investigation_action_window"
    );
}

#[test]
fn paranoia_01597_01097_revelation_discards_all_resources_and_lose_resources_amount() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();

    // Give Roland 5 starting resources
    let _ = session
        .trigger_flow_json(
            "seq.effect.gain_resource",
            r#"{"amount":5,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();
    assert_eq!(session.view_state().investigators[0].resources, 5);

    // Put `c_weakness_1` (`01597` Paranoia, duplicate_of `01097`) on top of Roland's deck and draw 1 card
    {
        let deck = session
            .snapshot_mut()
            .data
            .board
            .regions
            .get_mut("investigator_deck_inv_roland")
            .unwrap();
        deck.card_ids.retain(|id| id != "c_weakness_1");
        deck.card_ids.insert(0, "c_weakness_1".into());
    }
    let out = session
        .trigger_flow_json(
            "seq.draw",
            r#"{"amount":1,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            2,
        )
        .unwrap();
    assert!(matches!(out, IrRunOutcome::Done { .. }), "got {out:?}");

    let vs = session.view_state();
    assert_eq!(
        vs.investigators[0].resources, 0,
        "Paranoia (01597/01097) revelation must discard ALL resources (5 -> 0)"
    );
    assert_eq!(
        vs.cards["c_weakness_1"].place, "investigator_discard",
        "Paranoia must be discarded to investigator_discard after revelation"
    );
    assert!(
        vs.chronicle_log
            .iter()
            .any(|e| e.text.contains("失去全部 5 点资源")),
        "Chronicle log must record losing all 5 resources: {:?}",
        vs.chronicle_log
    );

    // Also verify numeric `amount` form of `seq.effect.lose_resources` (including clamping when > current)
    let _ = session
        .trigger_flow_json(
            "seq.effect.gain_resource",
            r#"{"amount":4,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            3,
        )
        .unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.effect.lose_resources",
            r#"{"amount":3,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            4,
        )
        .unwrap();
    assert_eq!(session.view_state().investigators[0].resources, 1);

    let _ = session
        .trigger_flow_json(
            "seq.effect.lose_resources",
            r#"{"amount":10,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            5,
        )
        .unwrap();
    assert_eq!(session.view_state().investigators[0].resources, 0);
}

#[test]
fn ally_in_play_prompts_damage_and_horror_assignment_and_triggers_guard_dog_reaction() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();

    // Setup Study + 5 resources + put Guard Dog (01521, 3H/1S, NO uses!) into Roland's hand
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
            "seq.effect.gain_resource",
            r#"{"amount":5,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            2,
        )
        .unwrap();
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
            card_id: "c_dog_1".into(),
            from_region: "investigator_deck_inv_roland".into(),
            to_region: "hand_inv_roland".into(),
        }])
        .unwrap();

    // 1. Play Guard Dog from hand through normal action window (cost 3 resources)
    let pw = match session.open_action_window("inv_roland", 3).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    let play_dog_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play_asset:c_dog_1".into()),
            },
        })
        .unwrap();
    assert!(
        matches!(play_dog_step, InteractionStepDto::Resolved { .. }),
        "expected Guard Dog to enter play cleanly, got {play_dog_step:?}"
    );
    assert_eq!(session.view_state().cards["c_dog_1"].place, "play_area");

    // 2. Spawn Ghoul Priest (2 damage / 2 horror, 5 health) at Study and trigger Enemy Attack!
    let _ = session
        .trigger_flow_json(
            "seq.encounter.spawn",
            r#"{"subject":"c_priest","location":"loc_study"}"#,
            "c_priest",
            "inv_roland",
            4,
        )
        .unwrap();
    let atk_out = session
        .trigger_flow_json(
            "seq.enemy.attack",
            r#"{"subject":"c_priest","target":"inv_roland","investigator":"inv_roland","attack_kind":"enemy_phase"}"#,
            "c_priest",
            "inv_roland",
            5,
        )
        .unwrap();

    // MUST suspend ONCE with combined `assign_damage_and_horror` offering BOTH damage (2)
    // AND horror (2) simultaneously BEFORE any Guard Dog reaction or token placement!
    let bundle_pi = match atk_out {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected combined assign_damage_and_horror PI when Guard Dog is in play, got {other:?}"),
    };
    assert_eq!(bundle_pi.prompt, "assign_damage_and_horror");
    match &bundle_pi.payload {
        InteractionPayload::AssignAmounts {
            resource_kind,
            targets,
            group_totals,
            ..
        } => {
            assert_eq!(resource_kind, "damage_and_horror");
            assert_eq!(group_totals.get("damage"), Some(&2));
            assert_eq!(group_totals.get("horror"), Some(&2));
            let dog_d = targets
                .iter()
                .find(|t| t.target_id == "damage:c_dog_1")
                .expect("bundled assign MUST include damage:c_dog_1!");
            assert_eq!(dog_d.max_amount, Some(3));
            let dog_h = targets
                .iter()
                .find(|t| t.target_id == "horror:c_dog_1")
                .expect("bundled assign MUST include horror:c_dog_1!");
            assert_eq!(dog_h.max_amount, Some(1));
        }
        other => panic!("expected AssignAmounts payload, got {other:?}"),
    }

    // Invalid sub-pool split (3 damage + 1 horror = 4 total) MUST be rejected!
    let bad_split = session.submit_interaction(InteractionAnswer {
        interaction_id: bundle_pi.interaction_id.clone(),
        payload: InteractionAnswerPayload::AssignedAmounts {
            allocations: std::collections::BTreeMap::from([
                ("damage:c_dog_1".to_string(), 2u32),
                ("damage:inv_roland".to_string(), 1u32),
                ("horror:inv_roland".to_string(), 1u32),
            ]),
        },
    });
    assert!(
        bad_split.is_err(),
        "Violating damage/horror group_totals (3 dmg + 1 hor) MUST be rejected!"
    );

    // 3. Assign BOTH damage (1 Dog + 1 Roland) AND horror (1 Dog + 1 Roland) in ONE step ->
    //    MUST trigger Guard Dog's post-Assign `when` reaction (`01521:reaction:0`) while Dog is still alive!
    let mut allocs_both = std::collections::BTreeMap::new();
    allocs_both.insert("damage:c_dog_1".to_string(), 1u32);
    allocs_both.insert("damage:inv_roland".to_string(), 1u32);
    allocs_both.insert("horror:c_dog_1".to_string(), 1u32);
    allocs_both.insert("horror:inv_roland".to_string(), 1u32);
    let after_assign = session
        .submit_interaction(InteractionAnswer {
            interaction_id: bundle_pi.interaction_id,
            payload: InteractionAnswerPayload::AssignedAmounts {
                allocations: allocs_both,
            },
        })
        .unwrap();
    let dog_rw = match after_assign {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected Guard Dog 01521:reaction:0 ResponseWindow, got {other:?}"),
    };
    let dog_eid = match &dog_rw.payload {
        InteractionPayload::ResponseWindow { entries, .. } => {
            let e = entries
                .iter()
                .find(|e| e.ability_id == "01521:reaction:0")
                .expect("Guard Dog reaction 01521:reaction:0 must be offered!");
            e.entry_id.clone()
        }
        other => panic!("expected ResponseWindow for Guard Dog, got {other:?}"),
    };

    // Trigger Guard Dog reaction -> deals 1 damage to Ghoul Priest, then applies BOTH
    // already-assigned damage AND horror simultaneously (defeating Dog), resolving IMMEDIATELY
    // with NO second horror assignment prompt!
    let done_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: dog_rw.interaction_id,
            payload: InteractionAnswerPayload::ResponseWindowChoice {
                entry_id: Some(dog_eid),
            },
        })
        .unwrap();
    assert!(
        matches!(done_step, InteractionStepDto::Resolved { .. }),
        "After Guard Dog reaction, BOTH damage & horror must apply simultaneously with NO second assign prompt! got {done_step:?}"
    );

    let vs_end = session.view_state();
    assert_eq!(vs_end.investigators[0].damage, 1, "Roland took 1 damage");
    assert_eq!(vs_end.investigators[0].horror, 1, "Roland took 1 horror");
    assert_eq!(
        vs_end.cards["c_dog_1"].place, "investigator_discard",
        "Guard Dog soaked 1 damage + 1 horror simultaneously and was defeated afterward"
    );
    assert_eq!(
        vs_end.cards["c_priest"].tokens.get("damage").copied().unwrap_or(0),
        1,
        "Guard Dog reaction dealt 1 damage to attacking Ghoul Priest"
    );

    // 4. Regression: assigning ONLY horror (0 damage!) to a fresh Guard Dog MUST NOT false-trigger 01521:reaction:0!
    let _ = session
        .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
            card_id: "c_dog_1".into(),
            from_region: "investigator_discard_inv_roland".into(),
            to_region: "play_area_inv_roland".into(),
        }])
        .unwrap();
    let atk2 = session
        .trigger_flow_json(
            "seq.enemy.attack",
            r#"{"subject":"c_priest","target":"inv_roland","investigator":"inv_roland","attack_kind":"enemy_phase"}"#,
            "c_priest",
            "inv_roland",
            6,
        )
        .unwrap();
    let pi2 = match atk2 {
        IrRunOutcome::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected 2nd bundled assign PI, got {other:?}"),
    };
    let done2 = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pi2.interaction_id,
            payload: InteractionAnswerPayload::AssignedAmounts {
                allocations: std::collections::BTreeMap::from([
                    ("damage:inv_roland".to_string(), 2u32),
                    ("horror:c_dog_1".to_string(), 1u32),
                    ("horror:inv_roland".to_string(), 1u32),
                ]),
            },
        })
        .unwrap();
    assert!(
        matches!(done2, InteractionStepDto::Resolved { .. }),
        "Guard Dog taking 0 damage and 1 horror MUST NOT false-trigger damage-only 01521:reaction:0! got {done2:?}"
    );
    assert_eq!(
        session.view_state().cards["c_priest"].tokens.get("damage").copied().unwrap_or(0),
        1,
        "Ghoul Priest must still have only 1 damage (Guard Dog did NOT trigger)"
    );
    assert_eq!(
        vs_end.cards["c_priest"].tokens.get("damage").copied().unwrap_or(0),
        1,
        "Guard Dog reaction must have dealt 1 counter-damage to Ghoul Priest!"
    );
    assert_eq!(
        vs_end.cards["c_dog_1"].place, "investigator_discard",
        "Guard Dog reached 1/1 horror and must be defeated to discard!"
    );
}

#[test]
fn flashlight_01587_lowers_location_shroud_by_2_for_this_skill_test_only() {
    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    session.set_interactive_skill_tests(true);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();

    // Setup Study (shroud 2, 2 clues) + 5 resources + put Flashlight (01587) & Deduction in hand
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
            "seq.effect.gain_resource",
            r#"{"amount":5,"investigator":"inv_roland"}"#,
            "",
            "inv_roland",
            2,
        )
        .unwrap();
    let _ = session
        .commit_intents(&[
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_flashlight_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
            arkham_rules::intent::Intent::MoveCard {
                card_id: "c_deduction_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            },
        ])
        .unwrap();

    // Play Flashlight via action window (2 resources, enters with 3 supplies)
    let pw1 = match session.open_action_window("inv_roland", 3).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window, got {other:?}"),
    };
    let _ = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw1.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("play_asset:c_flashlight_1".into()),
            },
        })
        .unwrap();
    assert_eq!(
        session.view_state().cards["c_flashlight_1"]
            .tokens
            .get("supply")
            .copied()
            .unwrap_or(0),
        3
    );

    // 1. Activate Flashlight (`01587:action:0`) at Study (shroud 2):
    //    - Spends 1 supply (3 -> 2)
    //    - At ST.2 commit_cards, difficulty MUST already be 0 (2 - 2 = 0)!
    let pw2 = match session.open_action_window("inv_roland", 4).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window with Flashlight activate, got {other:?}"),
    };
    let fl_eid = match &pw2.payload {
        InteractionPayload::PlayerWindow { entries, .. } => entries
            .iter()
            .find(|e| e.card_id == "c_flashlight_1" && e.ability_id == "01587:action:0" && e.enabled)
            .expect("Flashlight 01587:action:0 must be enabled")
            .entry_id
            .clone(),
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    let st2_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw2.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some(fl_eid),
            },
        })
        .unwrap();
    let commit_pi = match st2_step {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected ST.2 commit_cards, got {other:?}"),
    };
    assert_eq!(commit_pi.prompt, "commit_cards");
    let st_dto = session
        .view_state()
        .active_skill_test
        .expect("active_skill_test must exist at ST.2");
    assert_eq!(
        st_dto.difficulty, 0,
        "Flashlight (01587) MUST lower Study's shroud from 2 to 0 at ST.2!"
    );

    // Force a `-4` chaos token (lowering Roland's intellect 3 - 4 = 0):
    // With difficulty == 0, `0 >= 0` STILL SUCCEEDS and discovers 1 clue!
    session.snapshot_mut().data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("tok_m4", -4)];
    let done = session
        .submit_interaction(InteractionAnswer {
            interaction_id: commit_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities { entity_ids: vec![] },
        })
        .unwrap();
    assert!(matches!(done, InteractionStepDto::Resolved { .. }));
    let vs_after = session.view_state();
    assert_eq!(
        vs_after.investigators[0].clues, 1,
        "Flashlight at shroud 2 -> difficulty 0 must succeed even on -4 token (0 vs 0)!"
    );
    assert_eq!(
        vs_after.cards["c_flashlight_1"]
            .tokens
            .get("supply")
            .copied()
            .unwrap_or(0),
        2
    );
    assert!(
        vs_after
            .remembered
            .get("last_skill_test")
            .is_some_and(|s| s.contains("vs 难度 0") && s.contains("成功")),
        "Skill test summary must show difficulty 0 and success: {:?}",
        vs_after.remembered.get("last_skill_test")
    );

    // 2. Verify `this_skill_test` shroud modifier EXPIRED after test cleanup:
    //    Next basic Investigate at Study must be back to difficulty 2!
    let pw3 = match session.open_action_window("inv_roland", 5).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected action window for basic investigate, got {other:?}"),
    };
    let st2_basic = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw3.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some("basic:investigate:loc_study".into()),
            },
        })
        .unwrap();
    assert!(matches!(st2_basic, InteractionStepDto::NeedInteraction { .. }));
    assert_eq!(
        session.view_state().active_skill_test.unwrap().difficulty,
        2,
        "After Flashlight test ends, Study's shroud must revert back to 2!"
    );
}

#[test]
fn skill_test_breakdown_exposes_printed_base_itemized_modifiers_difficulty_and_committed_icons() {
    use arkham_rules::world::{Card, CardType, Face, Region, RegionShape, Relation};

    let mut session = RulesSession::new();
    assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
    session.set_interactive_skill_tests(true);
    session.set_interactive_reveal_prompts(true);
    let _ = session.init_preset_scenario("the_gathering_full").unwrap();
    let _ = session
        .trigger_flow_json(
            "seq.setup",
            r#"{"step":"scenario_setup","scenario_id":"the_gathering"}"#,
            "",
            "inv_roland",
            1,
        )
        .unwrap();

    // Place Beat Cop (01518, constant +1 Combat), .45 Automatic (01516, +1 Combat & +1 dmg),
    // Dr. Milan Christopher (01533, constant +1 Intellect), and Flashlight (01587, -2 Shroud)
    // in Roland's play_area, plus Overpower (01591, 2 combat) & Roland's .38 Special (01506, 1 combat + 1 wild) in hand,
    // and engage a Ghoul Minion (01160, fight 2) at Study (shroud 2).
    {
        let snap = session.snapshot_mut();
        let play_rid = snap
            .region_id_for_place("inv_roland", "play_area")
            .unwrap()
            .clone();
        let hand_rid = snap
            .region_id_for_place("inv_roland", "hand")
            .unwrap()
            .clone();
        let study_rid = snap
            .region_id_for_place("loc_study", "at")
            .or_else(|| snap.region_id_for_place("loc_study", "on"))
            .unwrap()
            .clone();

        for (cid, def_id, ctype, tok) in [
            ("c_beatcop_t", "01518", CardType::Asset, None),
            ("c_auto45_t", "01516", CardType::Asset, Some(("ammo", 4))),
            ("c_milan_t", "01533", CardType::Asset, None),
            ("c_flash_t", "01587", CardType::Asset, Some(("supply", 3))),
        ] {
            snap.data.board.cards.insert(
                cid.into(),
                Card {
                    id: cid.into(),
                    definition_id: def_id.into(),
                    card_type: ctype,
                    owner_id: "inv_roland".into(),
                    controller_id: "inv_roland".into(),
                    face: Face::A,
                    exhausted: false,
                    connections: Vec::new(),
                },
            );
            snap.data
                .board
                .regions
                .get_mut(&play_rid)
                .unwrap()
                .card_ids
                .push(cid.into());
            if let Some((tk, amt)) = tok {
                let mut ts = std::collections::BTreeMap::new();
                ts.insert(tk.to_string(), amt);
                let trid = format!("r_tokens_{cid}");
                snap.data.board.regions.insert(
                    trid.clone(),
                    Region {
                        id: trid,
                        host_card_id: cid.into(),
                        place: "tokens".into(),
                        shape: RegionShape::Flat,
                        token_stacks: ts,
                        ..Region::default()
                    },
                );
            }
        }

        for (cid, def_id, ctype) in [
            ("c_overpower_t", "01591", CardType::Skill),
            ("c_38special_t", "01506", CardType::Asset),
        ] {
            snap.data.board.cards.insert(
                cid.into(),
                Card {
                    id: cid.into(),
                    definition_id: def_id.into(),
                    card_type: ctype,
                    owner_id: "inv_roland".into(),
                    controller_id: "inv_roland".into(),
                    face: Face::A,
                    exhausted: false,
                    connections: Vec::new(),
                },
            );
            snap.data
                .board
                .regions
                .get_mut(&hand_rid)
                .unwrap()
                .card_ids
                .push(cid.into());
        }

        snap.data.board.cards.insert(
            "e_ghoul_t".into(),
            Card {
                id: "e_ghoul_t".into(),
                definition_id: "01160".into(),
                card_type: CardType::Enemy,
                owner_id: "scenario".into(),
                controller_id: "scenario".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data
            .board
            .regions
            .get_mut(&study_rid)
            .unwrap()
            .card_ids
            .push("e_ghoul_t".into());
        snap.data.facts.relations.insert(
            "rel_eng_ghoul_t".into(),
            Relation::engagement("rel_eng_ghoul_t", "e_ghoul_t", "e_ghoul_t", "inv_roland"),
        );
        snap.data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("tok_m1", -1)];
    }

    // Part A: Fight Ghoul Minion with .45 Automatic (01516) while Beat Cop (01518) is in play!
    let pw = match session.open_action_window("inv_roland", 10).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    let gun_eid = match &pw.payload {
        InteractionPayload::PlayerWindow { entries, .. } => entries
            .iter()
            .find(|e| e.card_id == "c_auto45_t" && e.ability_id == "01516:action:0" && e.enabled)
            .expect(".45 Automatic action must be enabled")
            .entry_id
            .clone(),
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    let after_gun = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some(gun_eid),
            },
        })
        .unwrap();
    let commit_pi = match after_gun {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected ST.2 commit_cards, got {other:?}"),
    };
    assert_eq!(commit_pi.prompt, "commit_cards");

    let st_dto = session
        .view_state()
        .active_skill_test
        .expect("active_skill_test must be populated at ST.2");
    assert_eq!(st_dto.test_kind, "attack");
    assert_eq!(st_dto.skill, "combat");
    assert_eq!(st_dto.printed_base_skill, 4, "Roland printed Combat is 4");
    assert_eq!(
        st_dto.skill_modifier_total, 2,
        "Beat Cop (+1 constant) + .45 Automatic (+1 effect) = +2"
    );
    assert!(
        st_dto
            .skill_modifiers
            .iter()
            .any(|m| m.definition_id == "01518" && m.kind == "constant" && m.delta == 1),
        "Missing Beat Cop constant +1 in skill_modifiers: {:?}",
        st_dto.skill_modifiers
    );
    assert!(
        st_dto
            .skill_modifiers
            .iter()
            .any(|m| m.definition_id == "01516" && m.kind == "effect" && m.delta == 1),
        "Missing .45 Automatic effect +1 in skill_modifiers: {:?}",
        st_dto.skill_modifiers
    );
    assert_eq!(st_dto.base_difficulty, 2, "Ghoul Minion printed Fight is 2");
    assert_eq!(st_dto.difficulty, 2);
    assert_eq!(st_dto.difficulty_target_card_id, "e_ghoul_t");
    assert_eq!(st_dto.modified_skill, 6, "Pre-commit modified skill = 4 + 2 = 6");

    // Commit Overpower (2 combat) + Roland's .38 Special (1 combat + 1 wild) = +4 icons!
    let reveal_pi = match session
        .submit_interaction(InteractionAnswer {
            interaction_id: commit_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedEntities {
                entity_ids: vec!["c_overpower_t".into(), "c_38special_t".into()],
            },
        })
        .unwrap()
    {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected chaos_token_reveal, got {other:?}"),
    };
    assert_eq!(reveal_pi.prompt, "chaos_token_reveal");

    let vs_rev = session.view_state();
    let rev_json: serde_json::Value =
        serde_json::from_str(vs_rev.remembered.get("last_chaos_reveal").unwrap()).unwrap();
    assert_eq!(rev_json["printed_base_skill"].as_i64(), Some(4));
    assert_eq!(rev_json["skill_modifier_total"].as_i64(), Some(2));
    assert_eq!(rev_json["commit_bonus"].as_i64(), Some(4));
    assert_eq!(rev_json["chaos_modifier"].as_i64(), Some(-1));
    assert_eq!(rev_json["modified"].as_i64(), Some(9), "4 + 2 + 4 - 1 = 9");
    assert_eq!(rev_json["base_difficulty"].as_i64(), Some(2));
    assert_eq!(rev_json["difficulty"].as_i64(), Some(2));
    let ci = rev_json["committed_icons"].as_array().unwrap();
    assert_eq!(ci.len(), 2);
    assert_eq!(ci[0]["definition_id"].as_str(), Some("01591"));
    assert_eq!(ci[0]["matching_icons"].as_i64(), Some(2));
    assert_eq!(ci[0]["wild_icons"].as_i64(), Some(0));
    assert_eq!(ci[1]["definition_id"].as_str(), Some("01506"));
    assert_eq!(ci[1]["matching_icons"].as_i64(), Some(1));
    assert_eq!(ci[1]["wild_icons"].as_i64(), Some(1));

    // Finish combat test (and auto-confirm any reaction/resolution)
    let mut step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: reveal_pi.interaction_id,
            payload: InteractionAnswerPayload::PickedOption {
                option_id: Some("continue".into()),
            },
        })
        .unwrap();
    while let InteractionStepDto::NeedInteraction { .. } = step {
        step = session.resolve_interaction_timeout(11).unwrap();
    }

    // Part B: Investigate Study (shroud 2) with Flashlight (01587, -2 shroud) & Dr. Milan (01533, +1 intellect)!
    let pw2 = match session.open_action_window("inv_roland", 12).unwrap() {
        InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    let fl_eid = match &pw2.payload {
        InteractionPayload::PlayerWindow { entries, .. } => entries
            .iter()
            .find(|e| e.card_id == "c_flash_t" && e.ability_id == "01587:action:0" && e.enabled)
            .expect("Flashlight action must be enabled")
            .entry_id
            .clone(),
        other => panic!("expected PlayerWindow, got {other:?}"),
    };
    let fl_step = session
        .submit_interaction(InteractionAnswer {
            interaction_id: pw2.interaction_id,
            payload: InteractionAnswerPayload::PlayerWindowChoice {
                entry_id: Some(fl_eid),
            },
        })
        .unwrap();
    assert!(matches!(fl_step, InteractionStepDto::NeedInteraction { .. }));
    let st_inv = session
        .view_state()
        .active_skill_test
        .expect("active_skill_test must exist during Flashlight investigation");
    assert_eq!(st_inv.test_kind, "investigation");
    assert_eq!(st_inv.skill, "intellect");
    assert_eq!(st_inv.printed_base_skill, 3, "Roland printed Intellect is 3");
    assert_eq!(st_inv.skill_modifier_total, 1, "Dr. Milan constant +1 Intellect");
    assert!(
        st_inv
            .skill_modifiers
            .iter()
            .any(|m| m.definition_id == "01533" && m.delta == 1),
        "Missing Dr. Milan +1 in skill_modifiers: {:?}",
        st_inv.skill_modifiers
    );
    assert_eq!(st_inv.base_difficulty, 2, "Study printed shroud is 2");
    assert_eq!(st_inv.difficulty, 0, "Flashlight reduces difficulty to 0");
    assert!(
        st_inv
            .difficulty_modifiers
            .iter()
            .any(|m| m.definition_id == "01587" && m.delta == -2),
        "Missing Flashlight -2 in difficulty_modifiers: {:?}",
        st_inv.difficulty_modifiers
    );
}

#[test]
fn cover_up_01507_triggers_once_for_deduction_modified_discovery_and_discards_full_amount() {
    use arkham_rules::world::{Card, CardType, Face, Region, RegionShape};

    let setup_case = |study_clues: i32, cover_up_clues: i32| -> RulesSession {
        let mut session = RulesSession::new();
        assert_eq!(session.load_ir_canonical_dir(&docs_dir()).unwrap(), 426);
        session.set_interactive_skill_tests(true);
        let _ = session.init_preset_scenario("the_gathering_full").unwrap();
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
            .commit_intents(&[arkham_rules::intent::Intent::MoveCard {
                card_id: "c_deduction_1".into(),
                from_region: "investigator_deck_inv_roland".into(),
                to_region: "hand_inv_roland".into(),
            }])
            .unwrap();

        let snap = session.snapshot_mut();
        // Set exact clues on Study
        if let Some(tok_rid) = snap.region_id_for_place("loc_study", "tokens").cloned() {
            if let Some(reg) = snap.data.board.regions.get_mut(&tok_rid) {
                if study_clues > 0 {
                    reg.token_stacks.insert("clue".into(), study_clues);
                } else {
                    reg.token_stacks.remove("clue");
                }
            }
        }
        // Put Cover Up (`01507`) into Roland's threat area with `cover_up_clues` clues
        let threat_rid = snap
            .region_id_for_place("inv_roland", "threat_area")
            .unwrap()
            .clone();
        snap.data.board.cards.insert(
            "c_coverup_t".into(),
            Card {
                id: "c_coverup_t".into(),
                definition_id: "01507".into(),
                card_type: CardType::Treachery,
                owner_id: "inv_roland".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data
            .board
            .regions
            .get_mut(&threat_rid)
            .unwrap()
            .card_ids
            .push("c_coverup_t".into());
        let mut cu_toks = std::collections::BTreeMap::new();
        if cover_up_clues > 0 {
            cu_toks.insert("clue".to_string(), cover_up_clues);
        }
        snap.data.board.regions.insert(
            "r_tokens_c_coverup_t".into(),
            Region {
                id: "r_tokens_c_coverup_t".into(),
                host_card_id: "c_coverup_t".into(),
                place: "tokens".into(),
                shape: RegionShape::Flat,
                token_stacks: cu_toks,
                ..Region::default()
            },
        );
        // Guarantee test success (Intellect 3 + Deduction 1 + 0 >= Shroud 2)
        snap.data.chaos_bag.tokens = vec![arkham_rules::chaos::ChaosToken::numeric("tok_0", 0)];
        session
    };

    let run_investigate_with_deduction = |session: &mut RulesSession, trigger_cover_up: bool| -> usize {
        let pw = match session.open_action_window("inv_roland", 10).unwrap() {
            InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
            other => panic!("expected PlayerWindow, got {other:?}"),
        };
        let commit_pi = match session
            .submit_interaction(InteractionAnswer {
                interaction_id: pw.interaction_id,
                payload: InteractionAnswerPayload::PlayerWindowChoice {
                    entry_id: Some("basic:investigate:loc_study".into()),
                },
            })
            .unwrap()
        {
            InteractionStepDto::NeedInteraction { interaction, .. } => interaction,
            other => panic!("expected ST.2 commit_cards, got {other:?}"),
        };
        assert_eq!(commit_pi.prompt, "commit_cards");
        let mut step = session
            .submit_interaction(InteractionAnswer {
                interaction_id: commit_pi.interaction_id,
                payload: InteractionAnswerPayload::PickedEntities {
                    entity_ids: vec!["c_deduction_1".into()],
                },
            })
            .unwrap();
        let mut cover_up_prompts = 0usize;
        while let InteractionStepDto::NeedInteraction { interaction, .. } = step {
            if let InteractionPayload::ResponseWindow { entries, .. } = &interaction.payload {
                if let Some(cu) = entries.iter().find(|e| e.ability_id == "01507:reaction:0") {
                    cover_up_prompts += 1;
                    step = session
                        .submit_interaction(InteractionAnswer {
                            interaction_id: interaction.interaction_id,
                            payload: InteractionAnswerPayload::ResponseWindowChoice {
                                entry_id: if trigger_cover_up {
                                    Some(cu.entry_id.clone())
                                } else {
                                    None
                                },
                            },
                        })
                        .unwrap();
                    continue;
                }
            }
            panic!("unexpected interaction during Deduction + Cover Up: {interaction:?}");
        }
        cover_up_prompts
    };

    // Case 1: Study=2 clues, Cover Up=3 clues, trigger Cover Up -> prompts ONCE, discards 2 clues (3->1), Study stays 2, Roland stays 0!
    {
        let mut s = setup_case(2, 3);
        let prompts = run_investigate_with_deduction(&mut s, true);
        assert_eq!(prompts, 1, "Cover Up MUST trigger ONCE (not twice!) for Deduction-modified discovery");
        let vs = s.view_state();
        assert_eq!(vs.cards["c_coverup_t"].tokens.get("clue").copied().unwrap_or(0), 1, "Cover Up must discard 2 clues (3 -> 1)");
        assert_eq!(vs.locations.iter().find(|l| l.card_id == "loc_study").unwrap().clues, 2, "Study clues must remain untouched (2)");
        assert_eq!(vs.investigators[0].clues, 0, "Roland must discover 0 clues when replaced by Cover Up");
    }

    // Case 2: Study=2 clues, Cover Up=3 clues, PASS Cover Up -> prompts ONCE, Roland discovers 2 clues (Study 2->0, Roland 0->2)!
    {
        let mut s = setup_case(2, 3);
        let prompts = run_investigate_with_deduction(&mut s, false);
        assert_eq!(prompts, 1, "Cover Up MUST offer ONCE when passed");
        let vs = s.view_state();
        assert_eq!(vs.cards["c_coverup_t"].tokens.get("clue").copied().unwrap_or(0), 3, "Cover Up stays at 3 clues when passed");
        assert_eq!(vs.locations.iter().find(|l| l.card_id == "loc_study").unwrap().clues, 0);
        assert_eq!(vs.investigators[0].clues, 2, "Roland discovers both clues in one batch");
    }

    // Case 3: Study=1 clue left, Cover Up=3 clues, trigger Cover Up -> prompts ONCE, capped at 1 clue (3->2), Study stays 1!
    {
        let mut s = setup_case(1, 3);
        let prompts = run_investigate_with_deduction(&mut s, true);
        assert_eq!(prompts, 1, "Cover Up triggers ONCE on 1-clue location with Deduction");
        let vs = s.view_state();
        assert_eq!(vs.cards["c_coverup_t"].tokens.get("clue").copied().unwrap_or(0), 2, "Cover Up capped at 1 available clue on Study (3 -> 2)");
        assert_eq!(vs.locations.iter().find(|l| l.card_id == "loc_study").unwrap().clues, 1);
        assert_eq!(vs.investigators[0].clues, 0);
    }

    // Case 4: Study=2 clues, Cover Up=1 clue left, trigger Cover Up -> prompts ONCE, discards remaining 1 clue (1->0), Study stays 2!
    {
        let mut s = setup_case(2, 1);
        let prompts = run_investigate_with_deduction(&mut s, true);
        assert_eq!(prompts, 1, "Cover Up triggers ONCE even when fewer clues remain on Cover Up than discovered");
        let vs = s.view_state();
        assert_eq!(vs.cards["c_coverup_t"].tokens.get("clue").copied().unwrap_or(0), 0, "Cover Up discards its remaining 1 clue (1 -> 0)");
        assert_eq!(vs.locations.iter().find(|l| l.card_id == "loc_study").unwrap().clues, 2);
        assert_eq!(vs.investigators[0].clues, 0);
    }

    // Case 5: Study=0 clues, Cover Up=3 clues -> Cover Up MUST NOT trigger at all!
    {
        let mut s = setup_case(0, 3);
        let prompts = run_investigate_with_deduction(&mut s, true);
        assert_eq!(prompts, 0, "Cover Up MUST NOT trigger when location has 0 clues");
        let vs = s.view_state();
        assert_eq!(vs.cards["c_coverup_t"].tokens.get("clue").copied().unwrap_or(0), 3);
    }
}
