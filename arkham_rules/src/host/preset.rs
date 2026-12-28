//! Authoritative preset scenario bootstraps for `RulesSession` / `RulesBridge`.
//!
//! - `"the_gathering"`: compact vertical-slice fixture used by automated tests.
//! - `"the_gathering_full"`: complete start-from-scratch Night of the Zealot Scenario I
//!   (*The Gathering*) with Roland's strictly validated 33-card official starter deck
//!   (30 legal Guardian/Seeker/Neutral lv0 cards + `01506` Roland's .38 Special +
//!   `01507` Cover Up + 1 Core Basic Weakness), official 26-card Encounter deck,
//!   Act 1a/2a/3a, Agenda 1a/2a/3a, 5 locations, Ghoul Priest, and Lita Chantler.

use std::collections::{BTreeMap, BTreeSet};

use crate::characteristic::{DeckOptionRule, DefinitionTable, PrintedProfile};
use crate::slot::SlotKind;
use crate::world::{Board, Card, CardType, Data, Face, Framework, Region, RegionShape, Seat, Snapshot};

/// Shared printed card profiles for Night of the Zealot + Revised Core player/encounter cards.
/// Used as an offline fallback when `data/arkhamdb/pack/core/core_revised.json` is not loaded.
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
            faction_code: "guardian".into(),
            deck_limit: 1,
            duplicate_of_code: Some("01001".into()),
            deck_size: 30,
            deck_options: vec![
                DeckOptionRule {
                    factions: vec!["guardian".into(), "neutral".into()],
                    min_level: 0,
                    max_level: 5,
                    ..DeckOptionRule::default()
                },
                DeckOptionRule {
                    factions: vec!["seeker".into()],
                    min_level: 0,
                    max_level: 2,
                    ..DeckOptionRule::default()
                },
            ],
            deck_required_cards: vec![vec!["01006".into()], vec!["01007".into()]],
            deck_random_subtypes: vec!["basicweakness".into()],
            health: 9,
            sanity: 5,
            skills: roland_skills,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01506",
        PrintedProfile {
            title: "Roland's .38 Special".into(),
            card_type: Some(CardType::Asset),
            faction_code: "neutral".into(),
            deck_limit: 1,
            duplicate_of_code: Some("01006".into()),
            restricted_investigators: BTreeSet::from(["01001".into()]),
            cost: Some(3),
            uses: Some(("ammo".into(), 4)),
            slots: vec![SlotKind::Hand],
            icons: BTreeSet::from(["combat".into(), "agility".into(), "wild".into()]),
            icon_counts: BTreeMap::from([
                ("combat".into(), 1),
                ("agility".into(), 1),
                ("wild".into(), 1),
            ]),
            traits: BTreeSet::from(["Item".into(), "Weapon".into(), "Firearm".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01507",
        PrintedProfile {
            title: "Cover Up".into(),
            card_type: Some(CardType::Treachery),
            faction_code: "neutral".into(),
            subtype_code: Some("weakness".into()),
            deck_limit: 1,
            duplicate_of_code: Some("01007".into()),
            restricted_investigators: BTreeSet::from(["01001".into()]),
            is_weakness: true,
            traits: BTreeSet::from(["Task".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01597",
        PrintedProfile {
            title: "Paranoia".into(),
            card_type: Some(CardType::Treachery),
            faction_code: "neutral".into(),
            subtype_code: Some("basicweakness".into()),
            deck_limit: 2,
            duplicate_of_code: Some("01097".into()),
            is_weakness: true,
            traits: BTreeSet::from(["Madness".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01104",
        PrintedProfile {
            title: "The Gathering".into(),
            card_type: Some(CardType::Asset),
            is_scenario_ref: true,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01105",
        PrintedProfile {
            title: "What's Going On?!".into(),
            card_type: Some(CardType::Agenda),
            doom_threshold: 3,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01106",
        PrintedProfile {
            title: "Rise of the Ghouls".into(),
            card_type: Some(CardType::Agenda),
            doom_threshold: 7,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01107",
        PrintedProfile {
            title: "They're Getting Out!".into(),
            card_type: Some(CardType::Agenda),
            doom_threshold: 10,
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01108",
        PrintedProfile {
            title: "Trapped".into(),
            card_type: Some(CardType::Act),
            clue_threshold: Some(2),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01109",
        PrintedProfile {
            title: "The Barrier".into(),
            card_type: Some(CardType::Act),
            clue_threshold: Some(3),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01110",
        PrintedProfile {
            title: "What Have You Done?".into(),
            card_type: Some(CardType::Act),
            clue_threshold: None,
            ..PrintedProfile::default()
        },
    );
    for &(code, title, shroud, clues) in &[
        ("01111", "Study", 2, 2),
        ("01112", "Hallway", 1, 0),
        ("01113", "Attic", 1, 2),
        ("01114", "Cellar", 4, 2),
        ("01115", "Parlor", 2, 0),
    ] {
        defs.insert(
            code,
            PrintedProfile {
                title: title.into(),
                card_type: Some(CardType::Location),
                shroud,
                printed_clues: clues,
                ..PrintedProfile::default()
            },
        );
    }
    defs.insert(
        "01516",
        PrintedProfile {
            title: ".45 Automatic".into(),
            card_type: Some(CardType::Asset),
            faction_code: "guardian".into(),
            deck_limit: 2,
            cost: Some(4),
            uses: Some(("ammo".into(), 4)),
            slots: vec![SlotKind::Hand],
            icons: BTreeSet::from(["agility".into()]),
            icon_counts: BTreeMap::from([("agility".into(), 1)]),
            traits: BTreeSet::from(["Item".into(), "Weapon".into(), "Firearm".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01518",
        PrintedProfile {
            title: "Beat Cop".into(),
            card_type: Some(CardType::Asset),
            faction_code: "guardian".into(),
            deck_limit: 2,
            cost: Some(4),
            slots: vec![SlotKind::Ally],
            health: 2,
            sanity: 2,
            icons: BTreeSet::from(["combat".into()]),
            icon_counts: BTreeMap::from([("combat".into(), 1)]),
            traits: BTreeSet::from(["Ally".into(), "Police".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01520",
        PrintedProfile {
            title: "Machete".into(),
            card_type: Some(CardType::Asset),
            faction_code: "guardian".into(),
            deck_limit: 2,
            cost: Some(3),
            slots: vec![SlotKind::Hand],
            icons: BTreeSet::from(["combat".into()]),
            icon_counts: BTreeMap::from([("combat".into(), 1)]),
            traits: BTreeSet::from(["Item".into(), "Weapon".into(), "Melee".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01530",
        PrintedProfile {
            title: "Magnifying Glass".into(),
            card_type: Some(CardType::Asset),
            faction_code: "seeker".into(),
            deck_limit: 2,
            cost: Some(1),
            slots: vec![SlotKind::Hand],
            keywords: BTreeSet::from(["fast".into()]),
            icons: BTreeSet::from(["intellect".into()]),
            icon_counts: BTreeMap::from([("intellect".into(), 1)]),
            traits: BTreeSet::from(["Item".into(), "Tool".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01533",
        PrintedProfile {
            title: "Dr. Milan Christopher".into(),
            card_type: Some(CardType::Asset),
            faction_code: "seeker".into(),
            deck_limit: 2,
            cost: Some(4),
            slots: vec![SlotKind::Ally],
            health: 1,
            sanity: 2,
            icons: BTreeSet::from(["intellect".into()]),
            icon_counts: BTreeMap::from([("intellect".into(), 1)]),
            traits: BTreeSet::from(["Ally".into(), "Miskatonic".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01521",
        PrintedProfile {
            title: "Guard Dog".into(),
            card_type: Some(CardType::Asset),
            faction_code: "guardian".into(),
            deck_limit: 2,
            cost: Some(3),
            slots: vec![SlotKind::Ally],
            health: 3,
            sanity: 1,
            icons: BTreeSet::from(["combat".into()]),
            icon_counts: BTreeMap::from([("combat".into(), 1)]),
            traits: BTreeSet::from(["Ally".into(), "Creature".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01522",
        PrintedProfile {
            title: "Evidence!".into(),
            card_type: Some(CardType::Event),
            faction_code: "guardian".into(),
            deck_limit: 2,
            cost: Some(1),
            keywords: BTreeSet::from(["fast".into()]),
            icons: BTreeSet::from(["intellect".into()]),
            icon_counts: BTreeMap::from([("intellect".into(), 2)]),
            traits: BTreeSet::from(["Insight".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01523",
        PrintedProfile {
            title: "Dodge".into(),
            card_type: Some(CardType::Event),
            faction_code: "guardian".into(),
            deck_limit: 2,
            cost: Some(1),
            keywords: BTreeSet::from(["fast".into()]),
            icons: BTreeSet::from(["willpower".into(), "agility".into()]),
            icon_counts: BTreeMap::from([("willpower".into(), 1), ("agility".into(), 1)]),
            traits: BTreeSet::from(["Tactic".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01537",
        PrintedProfile {
            title: "Working a Hunch".into(),
            card_type: Some(CardType::Event),
            faction_code: "seeker".into(),
            deck_limit: 2,
            cost: Some(2),
            keywords: BTreeSet::from(["fast".into()]),
            icons: BTreeSet::from(["intellect".into()]),
            icon_counts: BTreeMap::from([("intellect".into(), 2)]),
            traits: BTreeSet::from(["Insight".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01564",
        PrintedProfile {
            title: "Drawn to the Flame".into(),
            card_type: Some(CardType::Event),
            faction_code: "mystic".into(),
            deck_limit: 2,
            cost: Some(0),
            icons: BTreeSet::from(["willpower".into(), "intellect".into()]),
            icon_counts: BTreeMap::from([("willpower".into(), 1), ("intellect".into(), 1)]),
            traits: BTreeSet::from(["Insight".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01587",
        PrintedProfile {
            title: "Flashlight".into(),
            card_type: Some(CardType::Asset),
            faction_code: "neutral".into(),
            deck_limit: 2,
            cost: Some(2),
            uses: Some(("supply".into(), 3)),
            slots: vec![SlotKind::Hand],
            icons: BTreeSet::from(["intellect".into()]),
            icon_counts: BTreeMap::from([("intellect".into(), 1)]),
            traits: BTreeSet::from(["Item".into(), "Tool".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01588",
        PrintedProfile {
            title: "Emergency Cache".into(),
            card_type: Some(CardType::Event),
            faction_code: "neutral".into(),
            deck_limit: 2,
            cost: Some(0),
            traits: BTreeSet::from(["Supply".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01589",
        PrintedProfile {
            title: "Guts".into(),
            card_type: Some(CardType::Skill),
            faction_code: "neutral".into(),
            deck_limit: 2,
            icons: BTreeSet::from(["willpower".into()]),
            icon_counts: BTreeMap::from([("willpower".into(), 2)]),
            traits: BTreeSet::from(["Innate".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01590",
        PrintedProfile {
            title: "Perception".into(),
            card_type: Some(CardType::Skill),
            faction_code: "neutral".into(),
            deck_limit: 2,
            icons: BTreeSet::from(["intellect".into()]),
            icon_counts: BTreeMap::from([("intellect".into(), 2)]),
            traits: BTreeSet::from(["Practiced".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01591",
        PrintedProfile {
            title: "Overpower".into(),
            card_type: Some(CardType::Skill),
            faction_code: "neutral".into(),
            deck_limit: 2,
            icons: BTreeSet::from(["combat".into()]),
            icon_counts: BTreeMap::from([("combat".into(), 2)]),
            traits: BTreeSet::from(["Practiced".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01593",
        PrintedProfile {
            title: "Unexpected Courage".into(),
            card_type: Some(CardType::Skill),
            faction_code: "neutral".into(),
            deck_limit: 2,
            icons: BTreeSet::from(["wild".into()]),
            icon_counts: BTreeMap::from([("wild".into(), 2)]),
            traits: BTreeSet::from(["Innate".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01117",
        PrintedProfile {
            title: "Lita Chantler".into(),
            card_type: Some(CardType::Asset),
            faction_code: "neutral".into(),
            deck_limit: 1,
            slots: vec![SlotKind::Ally],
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
            enemy_fight: 4,
            enemy_evade: 4,
            enemy_damage: 2,
            enemy_horror: 2,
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
            enemy_fight: 4,
            enemy_evade: 1,
            enemy_damage: 1,
            enemy_horror: 2,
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
            enemy_fight: 3,
            enemy_evade: 4,
            enemy_damage: 2,
            enemy_horror: 1,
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
            enemy_fight: 1,
            enemy_evade: 3,
            enemy_damage: 1,
            enemy_horror: 0,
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
            enemy_fight: 2,
            enemy_evade: 2,
            enemy_damage: 1,
            enemy_horror: 1,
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
            enemy_fight: 3,
            enemy_evade: 3,
            enemy_damage: 1,
            enemy_horror: 1,
            traits: BTreeSet::from(["Humanoid".into(), "Monster".into(), "Ghoul".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01525",
        PrintedProfile {
            title: "Vicious Blow".into(),
            card_type: Some(CardType::Skill),
            faction_code: "guardian".into(),
            deck_limit: 2,
            icons: BTreeSet::from(["combat".into()]),
            icon_counts: BTreeMap::from([("combat".into(), 1)]),
            traits: BTreeSet::from(["Practiced".into()]),
            ..PrintedProfile::default()
        },
    );
    defs.insert(
        "01539",
        PrintedProfile {
            title: "Deduction".into(),
            card_type: Some(CardType::Skill),
            faction_code: "seeker".into(),
            deck_limit: 2,
            icons: BTreeSet::from(["intellect".into()]),
            icon_counts: BTreeMap::from([("intellect".into(), 1)]),
            traits: BTreeSet::from(["Practiced".into()]),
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

    // Roland Banks' strictly validated 33-card official Revised Core starter deck:
    // 30 legal Guardian (0-5) / Seeker (0-2) / Neutral (0-5) lv0 cards (max 2 copies each)
    // + 2 required signatures (`01506` Roland's .38 Special, `01507` Cover Up)
    // + 1 random Core Basic Weakness (`01597` Paranoia). Zero Mystic/illegal cards!
    let deck_spec: &[(&str, &str, CardType)] = &[
        // Signatures (2)
        ("c_roland38", "01506", CardType::Asset),
        ("c_coverup", "01507", CardType::Treachery),
        // Core Basic Weakness (1)
        ("c_weakness_1", "01597", CardType::Treachery),
        // Guardian lv0 (14)
        ("c_45_1", "01516", CardType::Asset),
        ("c_45_2", "01516", CardType::Asset),
        ("c_machete_1", "01520", CardType::Asset),
        ("c_machete_2", "01520", CardType::Asset),
        ("c_beatcop_1", "01518", CardType::Asset),
        ("c_beatcop_2", "01518", CardType::Asset),
        ("c_dog_1", "01521", CardType::Asset),
        ("c_dog_2", "01521", CardType::Asset),
        ("c_evidence_1", "01522", CardType::Event),
        ("c_evidence_2", "01522", CardType::Event),
        ("c_dodge_1", "01523", CardType::Event),
        ("c_dodge_2", "01523", CardType::Event),
        ("c_vicious_1", "01525", CardType::Skill),
        ("c_vicious_2", "01525", CardType::Skill),
        // Seeker lv0 (8)
        ("c_milan_1", "01533", CardType::Asset),
        ("c_milan_2", "01533", CardType::Asset),
        ("c_magglass_1", "01530", CardType::Asset),
        ("c_magglass_2", "01530", CardType::Asset),
        ("c_hunch_1", "01537", CardType::Event),
        ("c_hunch_2", "01537", CardType::Event),
        ("c_deduction_1", "01539", CardType::Skill),
        ("c_deduction_2", "01539", CardType::Skill),
        // Neutral lv0 (8)
        ("c_flashlight_1", "01587", CardType::Asset),
        ("c_flashlight_2", "01587", CardType::Asset),
        ("c_ecache_1", "01588", CardType::Event),
        ("c_ecache_2", "01588", CardType::Event),
        ("c_guts_1", "01589", CardType::Skill),
        ("c_perception_1", "01590", CardType::Skill),
        ("c_overpower_1", "01591", CardType::Skill),
        ("c_courage_1", "01593", CardType::Skill),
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
