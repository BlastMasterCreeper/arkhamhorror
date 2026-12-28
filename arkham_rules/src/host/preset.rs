//! Authoritative preset scenario bootstraps for `RulesSession` / `RulesBridge`.
//!
//! - `"the_gathering"`: compact vertical-slice fixture used by automated tests.
//! - `"the_gathering_full"`: complete start-from-scratch Night of the Zealot Scenario I
//!   (*The Gathering*) with full 14-card Roland deck, 8-card Encounter deck, Act 1a/2a/3a,
//!   Agenda 1a/2a/3a, 5 locations, Ghoul Priest, and Lita Chantler.

use std::collections::{BTreeMap, BTreeSet};

use crate::characteristic::{DefinitionTable, PrintedProfile};
use crate::world::{Board, Card, CardType, Data, Face, Framework, Region, RegionShape, Seat, Snapshot};

/// Printed resource cost for Core / NotZ player cards.
pub fn card_resource_cost(definition_id: &str) -> i32 {
    match definition_id {
        "01516" => 4, // .45 Automatic
        "01521" => 3, // Guard Dog
        "01533" => 4, // Dr. Milan Christopher
        "01537" => 2, // Working a Hunch
        "01522" => 1, // Evidence!
        "01588" => 0, // Emergency Cache
        "01564" => 0, // Drawn to the Flame
        "01524" => 2, // Physical Training
        _ => 0,
    }
}

/// Initial uses `(token_kind, amount)` when an Asset enters play.
pub fn asset_initial_uses(definition_id: &str) -> Option<(&'static str, i32)> {
    match definition_id {
        "01516" => Some(("ammo", 4)),
        _ => None,
    }
}

/// Number of matching + wild skill icons on a player card for committing to `skill` in ST.2.
/// Returns 0 if the card cannot legally be committed to a test of `skill`.
pub fn card_skill_icon_bonus(definition_id: &str, skill: &str) -> i32 {
    let (w, i, c, a, wild) = match definition_id {
        "01516" => (0, 0, 0, 1, 0), // .45 Automatic: Agility x1
        "01521" => (0, 0, 1, 0, 0), // Guard Dog: Combat x1
        "01522" => (0, 2, 0, 0, 0), // Evidence!: Intellect x2
        "01525" => (0, 0, 1, 0, 0), // Vicious Blow: Combat x1
        "01533" => (0, 1, 0, 0, 0), // Dr. Milan Christopher: Intellect x1
        "01537" => (0, 2, 0, 0, 0), // Working a Hunch: Intellect x2
        "01539" => (0, 1, 0, 0, 0), // Deduction: Intellect x1
        "01564" => (1, 1, 0, 0, 0), // Drawn to the Flame: Willpower x1, Intellect x1
        "01588" => (0, 0, 0, 0, 0), // Emergency Cache: no skill icons (cannot commit)
        "01589" => (2, 0, 0, 0, 0), // Guts: Willpower x2
        "01590" => (0, 2, 0, 0, 0), // Perception: Intellect x2
        "01591" => (0, 0, 2, 0, 0), // Overpower: Combat x2
        "01592" => (0, 0, 0, 2, 0), // Manual Dexterity: Agility x2
        "01593" => (0, 0, 0, 0, 2), // Unexpected Courage: Wild x2
        _ => (0, 0, 0, 0, 1),       // Unknown cards fallback: 1 wild icon
    };
    let matching = match skill {
        "willpower" => w,
        "intellect" => i,
        "combat" => c,
        "agility" => a,
        _ => 0,
    };
    matching + wild
}

/// Printed enemy stats `(fight, evade, damage, horror, is_hunter)`.
pub fn enemy_stats(definition_id: &str) -> (i32, i32, i32, i32, bool) {
    match definition_id {
        "01116" => (4, 4, 2, 2, true),  // Ghoul Priest (Hunter, Retaliate)
        "01118" => (4, 1, 1, 2, false), // Flesh-Eater
        "01119" => (3, 4, 2, 1, false), // Icy Ghoul
        "01159" => (1, 3, 1, 0, true),  // Swarm of Rats (Hunter)
        "01160" => (2, 2, 1, 1, false), // Ghoul Minion
        "01161" => (3, 3, 1, 1, false), // Ravenous Ghoul
        _ => (3, 3, 1, 1, false),
    }
}

/// Printed location shroud value.
pub fn location_shroud(definition_id: &str) -> i32 {
    match definition_id {
        "01111" => 2, // Study
        "01112" => 1, // Hallway
        "01113" => 1, // Attic
        "01114" => 4, // Cellar
        "01115" => 2, // Parlor
        _ => 2,
    }
}

/// Printed Agenda doom threshold.
pub fn agenda_doom_threshold(definition_id: &str) -> i32 {
    match definition_id {
        "01105" => 3,  // Agenda 1a
        "01106" => 7,  // Agenda 2a
        "01107" => 10, // Agenda 3a
        _ => 6,
    }
}

/// Printed Act clue threshold (for single investigator; None = objective-only advance).
pub fn act_clue_threshold(definition_id: &str) -> Option<i32> {
    match definition_id {
        "01108" => Some(2), // Act 1a: Trapped (2 per investigator)
        "01109" => Some(3), // Act 2a: The Barrier (3 per investigator)
        "01110" => None,    // Act 3a: Objective (defeat Ghoul Priest)
        _ => None,
    }
}

/// Shared printed card profiles for Night of the Zealot + Revised Core player/encounter cards.
pub fn build_notz_definitions() -> DefinitionTable {
    let mut defs = DefinitionTable::default();

    let mut roland_skills = BTreeMap::new();
    roland_skills.insert("willpower".into(), 3);
    roland_skills.insert("intellect".into(), 3);
    roland_skills.insert("combat".into(), 4);
    roland_skills.insert("agility".into(), 2);
    defs.insert(
        "01501",
        PrintedProfile {
            title: "Roland Banks".into(),
            card_type: Some(CardType::Investigator),
            health: 9,
            sanity: 5,
            skills: roland_skills,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01516",
        PrintedProfile {
            title: ".45 Automatic".into(),
            card_type: Some(CardType::Asset),
            traits: BTreeSet::from(["Item".into(), "Weapon".into(), "Firearm".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01533",
        PrintedProfile {
            title: "Dr. Milan Christopher".into(),
            card_type: Some(CardType::Asset),
            health: 1,
            sanity: 2,
            traits: BTreeSet::from(["Ally".into(), "Miskatonic".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01521",
        PrintedProfile {
            title: "Guard Dog".into(),
            card_type: Some(CardType::Asset),
            health: 3,
            sanity: 1,
            traits: BTreeSet::from(["Ally".into(), "Creature".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01117",
        PrintedProfile {
            title: "Lita Chantler".into(),
            card_type: Some(CardType::Asset),
            health: 3,
            sanity: 3,
            traits: BTreeSet::from(["Ally".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01116",
        PrintedProfile {
            title: "Ghoul Priest".into(),
            card_type: Some(CardType::Enemy),
            health: 5,
            victory: 2,
            keywords: BTreeSet::from(["hunter".into(), "retaliate".into()]),
            traits: BTreeSet::from([
                "Humanoid".into(),
                "Monster".into(),
                "Ghoul".into(),
                "Elite".into(),
            ]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01118",
        PrintedProfile {
            title: "Flesh-Eater".into(),
            card_type: Some(CardType::Enemy),
            health: 4,
            victory: 1,
            traits: BTreeSet::from(["Humanoid".into(), "Monster".into(), "Ghoul".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01119",
        PrintedProfile {
            title: "Icy Ghoul".into(),
            card_type: Some(CardType::Enemy),
            health: 4,
            victory: 1,
            traits: BTreeSet::from(["Humanoid".into(), "Monster".into(), "Ghoul".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01159",
        PrintedProfile {
            title: "Swarm of Rats".into(),
            card_type: Some(CardType::Enemy),
            health: 1,
            keywords: BTreeSet::from(["hunter".into()]),
            traits: BTreeSet::from(["Creature".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01160",
        PrintedProfile {
            title: "Ghoul Minion".into(),
            card_type: Some(CardType::Enemy),
            health: 2,
            traits: BTreeSet::from(["Humanoid".into(), "Monster".into(), "Ghoul".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01161",
        PrintedProfile {
            title: "Ravenous Ghoul".into(),
            card_type: Some(CardType::Enemy),
            health: 3,
            traits: BTreeSet::from(["Humanoid".into(), "Monster".into(), "Ghoul".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01525",
        PrintedProfile {
            title: "Vicious Blow".into(),
            card_type: Some(CardType::Skill),
            icons: BTreeSet::from(["combat".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01539",
        PrintedProfile {
            title: "Deduction".into(),
            card_type: Some(CardType::Skill),
            icons: BTreeSet::from(["intellect".into()]),
            ..PrintedProfile::default()
        },
    );
    defs
}

/// Complete start-from-scratch Night of the Zealot — Scenario I (*The Gathering*).
///
/// Begins BEFORE Setup: Roland has 0 cards in hand, 0 cards in play, 0 resources,
/// a full 14-card investigator deck, full 8-card encounter deck, and complete
/// Act 1a/2a/3a & Agenda 1a/2a/3a decks ready to run from Difficulty → Setup →
/// Opening 5-Card Draw → Mulligan → Round 1 Investigation!
pub fn build_notz_the_gathering_full() -> (Snapshot, DefinitionTable) {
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

    // Roland's 14-card player deck (drawn during Setup + Upkeep)
    let deck_spec: &[(&str, &str, CardType)] = &[
        ("c_ecache_1", "01588", CardType::Event),
        ("c_45_1", "01516", CardType::Asset),
        ("c_milan_1", "01533", CardType::Asset),
        ("c_hunch_1", "01537", CardType::Event),
        ("c_dog_1", "01521", CardType::Asset),
        ("c_deduction_1", "01539", CardType::Skill),
        ("c_evidence_1", "01522", CardType::Event),
        ("c_vicious_1", "01525", CardType::Skill),
        ("c_ecache_2", "01588", CardType::Event),
        ("c_45_2", "01516", CardType::Asset),
        ("c_hunch_2", "01537", CardType::Event),
        ("c_dog_2", "01521", CardType::Asset),
        ("c_flame_1", "01564", CardType::Event),
        ("c_deduction_2", "01539", CardType::Skill),
    ];
    let mut deck_ids = Vec::new();
    for &(cid, code, ctype) in deck_spec {
        deck_ids.push(cid.to_string());
        cards.insert(
            cid.into(),
            Card {
                id: cid.into(),
                definition_id: code.into(),
                card_type: ctype,
                owner_id: "P1".into(),
                controller_id: "inv_roland".into(),
                face: Face::A,
                ..Card::default()
            },
        );
    }

    // Reference Card (01104) + Full Agenda Deck (1a/2a/3a) + Full Act Deck (1a/2a/3a)
    let story_spec: &[(&str, &str, CardType)] = &[
        ("c_ref", "01104", CardType::Asset),
        ("c_agenda1", "01105", CardType::Agenda),
        ("c_agenda2", "01106", CardType::Agenda),
        ("c_agenda3", "01107", CardType::Agenda),
        ("c_act1", "01108", CardType::Act),
        ("c_act2", "01109", CardType::Act),
        ("c_act3", "01110", CardType::Act),
    ];
    for &(cid, code, ctype) in story_spec {
        cards.insert(
            cid.into(),
            Card {
                id: cid.into(),
                definition_id: code.into(),
                card_type: ctype,
                face: Face::A,
                ..Card::default()
            },
        );
    }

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

    // Set-aside scenario cards: Ghoul Priest (01116) & Lita Chantler (01117)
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

    // Official 26-card Encounter Deck for Scenario I: The Gathering
    // (The Gathering 2 + Rats 3 + Ghouls 7 + Striking Fear 7 + Ancient Evils 3 + Chilling Cold 4 = 26)
    let enc_spec: &[(&str, &str, CardType)] = &[
        // The Gathering (torch): Flesh-Eater x1, Icy Ghoul x1
        ("c_enc_flesheater_1", "01118", CardType::Enemy),
        ("c_enc_icyghoul_1", "01119", CardType::Enemy),
        // Rats (rats): Swarm of Rats x3
        ("c_enc_rats_1", "01159", CardType::Enemy),
        ("c_enc_rats_2", "01159", CardType::Enemy),
        ("c_enc_rats_3", "01159", CardType::Enemy),
        // Ghouls (ghouls): Ghoul Minion x3, Ravenous Ghoul x1, Grasping Hands x3
        ("c_enc_ghoul_1", "01160", CardType::Enemy),
        ("c_enc_ghoul_2", "01160", CardType::Enemy),
        ("c_enc_ghoul_3", "01160", CardType::Enemy),
        ("c_enc_ravenous_1", "01161", CardType::Enemy),
        ("c_enc_hands_1", "01162", CardType::Treachery),
        ("c_enc_hands_2", "01162", CardType::Treachery),
        ("c_enc_hands_3", "01162", CardType::Treachery),
        // Striking Fear (striking_fear): Rotting Remains x3, Frozen in Fear x2, Dissonant Voices x2
        ("c_enc_remains_1", "01163", CardType::Treachery),
        ("c_enc_remains_2", "01163", CardType::Treachery),
        ("c_enc_remains_3", "01163", CardType::Treachery),
        ("c_enc_frozen_1", "01164", CardType::Treachery),
        ("c_enc_frozen_2", "01164", CardType::Treachery),
        ("c_enc_voices_1", "01165", CardType::Treachery),
        ("c_enc_voices_2", "01165", CardType::Treachery),
        // Ancient Evils (ancient_evils): Ancient Evils x3
        ("c_enc_evils_1", "01166", CardType::Treachery),
        ("c_enc_evils_2", "01166", CardType::Treachery),
        ("c_enc_evils_3", "01166", CardType::Treachery),
        // Chilling Cold (chilling_cold): Crypt Chill x2, Obscuring Fog x2
        ("c_enc_chill_1", "01167", CardType::Treachery),
        ("c_enc_chill_2", "01167", CardType::Treachery),
        ("c_enc_fog_1", "01168", CardType::Treachery),
        ("c_enc_fog_2", "01168", CardType::Treachery),
    ];
    let mut enc_ids = Vec::new();
    for &(cid, code, ctype) in enc_spec {
        enc_ids.push(cid.to_string());
        cards.insert(
            cid.into(),
            Card {
                id: cid.into(),
                definition_id: code.into(),
                card_type: ctype,
                face: Face::A,
                ..Card::default()
            },
        );
    }

    // Regions
    let mut regions = BTreeMap::new();
    regions.insert(
        "investigator_deck_inv_roland".into(),
        Region {
            id: "investigator_deck_inv_roland".into(),
            shape: RegionShape::Deck,
            host_card_id: "inv_roland".into(),
            place: "investigator_deck".into(),
            card_ids: deck_ids,
            ..Region::default()
        },
    );
    regions.insert(
        "hand_inv_roland".into(),
        Region {
            id: "hand_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "hand".into(),
            ..Region::default()
        },
    );
    regions.insert(
        "play_area_inv_roland".into(),
        Region {
            id: "play_area_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "play_area".into(),
            ..Region::default()
        },
    );
    regions.insert(
        "threat_area_inv_roland".into(),
        Region {
            id: "threat_area_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "threat_area".into(),
            ..Region::default()
        },
    );
    regions.insert(
        "investigator_discard_inv_roland".into(),
        Region {
            id: "investigator_discard_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            place: "investigator_discard".into(),
            ..Region::default()
        },
    );
    regions.insert(
        "resource_pool_inv_roland".into(),
        Region {
            id: "resource_pool_inv_roland".into(),
            host_card_id: "inv_roland".into(),
            host_player_id: "P1".into(),
            place: "resource_pool".into(),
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

    // Location clue pools (for 1 investigator)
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
            card_ids: enc_ids,
            ..Region::default()
        },
    );
    regions.insert(
        "region_encounter_discard".into(),
        Region {
            id: "region_encounter_discard".into(),
            place: "encounter_discard".into(),
            ..Region::default()
        },
    );

    let mut seats = BTreeMap::new();
    seats.insert("inv_roland".into(), Seat::fresh(3));

    let mut snap = Snapshot {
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
    snap.run.framework.step = "SETUP".into();
    (snap, build_notz_definitions())
}

/// Compact vertical-slice fixture for Night of the Zealot — Scenario I (*The Gathering*).
/// Kept intact for headless integration tests (`gathering_integration.rs`, `test_tabletop_bridge.gd`).
pub fn build_notz_the_gathering() -> (Snapshot, DefinitionTable) {
    let mut cards = BTreeMap::new();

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

    let mut defs = build_notz_definitions();
    // Keep Roland's intellect at 4 in the compact fixture where Dr. Milan starts in play
    if let Some(p) = defs.by_id.get_mut("01501") {
        p.skills.insert("intellect".into(), 4);
    }
    (snap, defs)
}
