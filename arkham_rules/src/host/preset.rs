//! Authoritative preset scenario bootstraps for `RulesSession` / `RulesBridge`.
//!
//! Keeps scenario card/region/profile initialization strictly inside the Rust rules kernel
//! so Godot UI only calls `init_preset_scenario_json("the_gathering")` and never builds
//! or mutates `World_FP` state directly.

use std::collections::{BTreeMap, BTreeSet};

use crate::characteristic::{DefinitionTable, PrintedProfile};
use crate::world::{Board, Card, CardType, Data, Face, Framework, Region, RegionShape, Seat, Snapshot};

/// Build the initial authoritative `(Snapshot, DefinitionTable)` for
/// Night of the Zealot — Scenario I (*The Gathering*).
pub fn build_notz_the_gathering() -> (Snapshot, DefinitionTable) {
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
            face: Face::B,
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

    // Ghoul Priest (01116), Lita Chantler (01117), Encounter Ghoul (01160)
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
    let mut cellar_toks = BTreeMap::new();
    cellar_toks.insert("clue".into(), 2);
    regions.insert(
        "tokens_loc_cellar".into(),
        Region {
            id: "tokens_loc_cellar".into(),
            host_card_id: "loc_cellar".into(),
            place: "tokens".into(),
            token_stacks: cellar_toks,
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

    // Printed profiles for Roland, Dr. Milan, Guard Dog, Ghoul Priest
    let mut defs = DefinitionTable::default();
    let mut roland_skills = BTreeMap::new();
    roland_skills.insert("willpower".into(), 3);
    roland_skills.insert("intellect".into(), 4); // Roland 3 + Dr. Milan +1
    roland_skills.insert("combat".into(), 4);
    roland_skills.insert("agility".into(), 2);
    defs.insert(
        "01501",
        PrintedProfile {
            title: "Roland Banks".into(),
            health: 9,
            sanity: 5,
            skills: roland_skills,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01533",
        PrintedProfile {
            title: "Dr. Milan Christopher".into(),
            health: 1,
            sanity: 2,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01521",
        PrintedProfile {
            title: "Guard Dog".into(),
            health: 3,
            sanity: 1,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01116",
        PrintedProfile {
            title: "Ghoul Priest".into(),
            health: 5,
            victory: 2,
            traits: BTreeSet::from(["Humanoid".into(), "Monster".into(), "Ghoul".into()]),
            ..PrintedProfile::default()
        },
    );

    (snap, defs)
}
