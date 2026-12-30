//! Effective characteristic query (06 §3.2) — printed ∪ gained, composable predicates.
//!
//! Grimoire *characteristic* = trait / keyword / icon / ability text (not only ArkhamDB
//! `traits`). Gained ≠ printed: callers that need printed-only use `has_printed_*`.
//! Blank removes printed contribution only — **never** gained (RR / 07 §5.4).
//!
//! Candidate / seat φ should evaluate [`CharPred`] via [`eval_pred`], not ad-hoc
//! `BTreeSet::contains`. Deriver / ability mount are out of this cut.

use crate::world::{CardType, Data, GainedCharacteristic};
use std::collections::{BTreeMap, BTreeSet};

pub mod loader;

/// Gain / printed kind keys (stable strings in [`GainedCharacteristic::kind`]).
pub const KIND_TRAIT: &str = "trait";
pub const KIND_KEYWORD: &str = "keyword";
pub const KIND_ICON: &str = "icon";
pub const KIND_ABILITY: &str = "ability";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CharacteristicKind {
    Trait,
    Keyword,
    Icon,
    Ability,
}

impl CharacteristicKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trait => KIND_TRAIT,
            Self::Keyword => KIND_KEYWORD,
            Self::Icon => KIND_ICON,
            Self::Ability => KIND_ABILITY,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            KIND_TRAIT | "TRAIT" => Some(Self::Trait),
            KIND_KEYWORD | "KEYWORD" => Some(Self::Keyword),
            KIND_ICON | "ICON" => Some(Self::Icon),
            KIND_ABILITY | "ABILITY" => Some(Self::Ability),
            _ => None,
        }
    }
}

/// One `deck_options` rule parsed from ArkhamDB investigator JSON (e.g. Guardian/Neutral 0–5, Seeker 0–2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckOptionRule {
    pub factions: Vec<String>,
    pub traits: Vec<String>,
    pub min_level: i32,
    pub max_level: i32,
    pub limit: Option<usize>,
    pub not_rule: bool,
}

/// Printed profile keyed by `definition_id` (Catalog / CardRegistry analogue).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrintedProfile {
    pub traits: BTreeSet<String>,
    pub keywords: BTreeSet<String>,
    /// Skill / wild icons etc. as stable ids (`"wild"`, `"combat"`, …).
    pub icons: BTreeSet<String>,
    /// Multiplicity-preserving skill icon counts (`"willpower"`, `"intellect"`, `"combat"`, `"agility"`, `"wild"`).
    pub icon_counts: BTreeMap<String, i32>,
    /// Printed ability unit ids (thin: opaque strings).
    pub ability_ids: BTreeSet<String>,
    pub card_type: Option<CardType>,
    /// True for Scenario Reference cards (`type_code == "scenario"`, e.g. `01104`, `01120`, `01142`).
    pub is_scenario_ref: bool,
    /// Printed resource cost (`None` for Skills, Locations, Enemies, Acts, Agendas).
    pub cost: Option<i32>,
    /// Initial uses `(token_kind, amount)` parsed from `Uses (N <kind>).` (e.g. `("ammo", 4)`).
    pub uses: Option<(String, i32)>,
    /// Printed asset slot icons (e.g. `[Hand]`, `[Hand, Hand]`, `[Ally]`).
    pub slots: Vec<crate::slot::SlotKind>,
    /// Printed static extra-seat grants (e.g. Daisy's Tote Bag `+2 Tome Hand`,
    /// Book of Shadows `+1 Arcane`, Charisma `+1 Ally`, Relic Hunter `+1 Accessory`).
    pub slot_grants: Vec<crate::slot::SlotGrantSpec>,
    /// Printed faction code (`guardian`, `seeker`, `rogue`, `mystic`, `survivor`, `neutral`, `mythos`).
    pub faction_code: String,
    /// Optional secondary faction for multi-class cards.
    pub faction2_code: Option<String>,
    /// Optional subtype (`weakness`, `basicweakness`).
    pub subtype_code: Option<String>,
    /// Max copies allowed in a deck (default 2 for normal player cards, 1 for signatures/exceptional).
    pub deck_limit: i32,
    /// Original core/pack card code if this is a reprint (e.g. `01501` -> `01001`, `01506` -> `01006`).
    pub duplicate_of_code: Option<String>,
    /// Investigator codes allowed to include this signature card (empty = unrestricted).
    pub restricted_investigators: BTreeSet<String>,
    /// Investigator deckbuilding requirements: base deck size (typically 30).
    pub deck_size: usize,
    /// Investigator `deck_options` inclusion/exclusion rules.
    pub deck_options: Vec<DeckOptionRule>,
    /// Investigator required signature card groups (each inner `Vec<String>` is a set of equivalent codes).
    pub deck_required_cards: Vec<Vec<String>>,
    /// Investigator required random card subtypes (e.g. `["basicweakness"]`).
    pub deck_random_subtypes: Vec<String>,
    /// Location printed shroud value.
    pub shroud: i32,
    /// Location printed clues (per investigator).
    pub printed_clues: i32,
    /// Agenda printed doom threshold.
    pub doom_threshold: i32,
    /// Act printed clue threshold (`None` for objective-only acts).
    pub clue_threshold: Option<i32>,
    /// Enemy printed combat stats.
    pub enemy_fight: i32,
    pub enemy_evade: i32,
    pub enemy_damage: i32,
    pub enemy_horror: i32,
    /// Enemy Prey – instruction (① parameter; not a keyword).
    pub prey: Option<crate::prey::PreyInstruction>,
    /// Investigator printed skill values (`agility`, `combat`, …).
    pub skills: BTreeMap<String, i32>,
    /// Display / Prey title match (investigator).
    pub title: String,
    /// Printed Victory X points (not a keyword).
    pub victory: i32,
    /// Printed Vengeance X points (not a keyword).
    pub vengeance: i32,
    /// Printed card level / experience pips (0–5). Not FoldCost.
    pub experience: i32,
    /// Printed health (0 = no damage-cap auto-defeat).
    pub health: i32,
    /// Printed sanity (0 = no horror-cap auto-defeat).
    pub sanity: i32,
    /// Weakness card (subtype / ArkhamDB `is_weakness`) — not a keyword mount.
    pub is_weakness: bool,
}

impl PrintedProfile {
    /// Returns `(matching_icons, wild_icons)` for committing this card to a test of `skill`.
    pub fn skill_icon_breakdown(&self, skill: &str) -> (i32, i32) {
        if !self.icon_counts.is_empty() {
            let matching = self.icon_counts.get(skill).copied().unwrap_or(0);
            let wild = self.icon_counts.get("wild").copied().unwrap_or(0);
            (matching, wild)
        } else if !self.icons.is_empty() {
            let matching = i32::from(self.icons.contains(skill));
            let wild = i32::from(self.icons.contains("wild"));
            (matching, wild)
        } else {
            (0, 0)
        }
    }

    /// Total matching + wild skill icons for committing this card to a test of `skill`.
    pub fn skill_icon_bonus(&self, skill: &str) -> i32 {
        let (matching, wild) = self.skill_icon_breakdown(skill);
        matching + wild
    }

    /// True if the card carries the printed `hunter` keyword.
    pub fn is_hunter(&self) -> bool {
        self.keywords
            .iter()
            .any(|k| k.eq_ignore_ascii_case("hunter"))
    }
}

/// Printed experience level / pips (0 if missing).
pub fn experience_level(defs: &DefinitionTable, definition_id: &str) -> i32 {
    defs.get(definition_id).map(|p| p.experience).unwrap_or(0)
}

/// Printed Victory X (0 if missing).
pub fn victory_points(defs: &DefinitionTable, definition_id: &str) -> i32 {
    defs.get(definition_id).map(|p| p.victory).unwrap_or(0)
}

/// Printed Vengeance X (0 if missing).
pub fn vengeance_points(defs: &DefinitionTable, definition_id: &str) -> i32 {
    defs.get(definition_id).map(|p| p.vengeance).unwrap_or(0)
}

/// Defeat/overcome leave → victory display when either printed score is > 0.
pub fn routes_to_victory_display(defs: &DefinitionTable, definition_id: &str) -> bool {
    victory_points(defs, definition_id) > 0 || vengeance_points(defs, definition_id) > 0
}

/// Printed weakness flag on the card's definition (not a keyword Divert).
pub fn definition_is_weakness(defs: &DefinitionTable, definition_id: &str) -> bool {
    defs.get(definition_id)
        .map(|p| p.is_weakness)
        .unwrap_or(false)
}

/// Instance → definition weakness query.
pub fn is_weakness(snap: &crate::world::Snapshot, defs: &DefinitionTable, card_id: &str) -> bool {
    let Some(card) = snap.data.board.cards.get(card_id) else {
        return false;
    };
    definition_is_weakness(defs, &card.definition_id)
}

#[derive(Clone, Debug, Default)]
pub struct DefinitionTable {
    pub by_id: BTreeMap<String, PrintedProfile>,
}

impl DefinitionTable {
    pub fn insert(&mut self, definition_id: impl Into<String>, profile: PrintedProfile) {
        self.by_id.insert(definition_id.into(), profile);
    }

    pub fn get(&self, definition_id: &str) -> Option<&PrintedProfile> {
        self.by_id.get(definition_id)
    }
}

/// Which **printed** kinds are blanked on an instance (gained never blanked).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlankMask {
    pub traits: bool,
    pub keywords: bool,
    pub icons: bool,
    pub abilities: bool,
}

impl BlankMask {
    pub fn blanks(&self, kind: CharacteristicKind) -> bool {
        match kind {
            CharacteristicKind::Trait => self.traits,
            CharacteristicKind::Keyword => self.keywords,
            CharacteristicKind::Icon => self.icons,
            CharacteristicKind::Ability => self.abilities,
        }
    }
}

/// Per-instance blank overlay (card_id → mask). Missing = no blank.
#[derive(Clone, Debug, Default)]
pub struct BlankTable {
    pub by_card: BTreeMap<String, BlankMask>,
}

/// Composable characteristic / structural predicate (candidate + seat φ).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CharPred {
    Any,
    /// Effective trait (printed∪gained, minus blanked printed).
    Trait(String),
    Keyword(String),
    Icon(String),
    Ability(String),
    /// Printed-only trait (excludes gained).
    PrintedTrait(String),
    PrintedKeyword(String),
    /// Structural cardtype from instance / definition.
    CardType(CardType),
    And(Vec<CharPred>),
    Or(Vec<CharPred>),
    Not(Box<CharPred>),
}

fn definition_id_of(data: &Data, card_id: &str) -> Option<String> {
    data.board
        .cards
        .get(card_id)
        .map(|c| c.definition_id.clone())
}

fn card_type_of(data: &Data, defs: &DefinitionTable, card_id: &str) -> Option<CardType> {
    if let Some(c) = data.board.cards.get(card_id) {
        return Some(c.card_type);
    }
    let def = definition_id_of(data, card_id)?;
    defs.get(&def).and_then(|p| p.card_type)
}

fn printed_set<'a>(
    defs: &'a DefinitionTable,
    definition_id: &str,
    kind: CharacteristicKind,
) -> BTreeSet<String> {
    let Some(p) = defs.get(definition_id) else {
        return BTreeSet::new();
    };
    match kind {
        CharacteristicKind::Trait => p.traits.clone(),
        CharacteristicKind::Keyword => p.keywords.clone(),
        CharacteristicKind::Icon => p.icons.clone(),
        CharacteristicKind::Ability => p.ability_ids.clone(),
    }
}

fn gained_set(data: &Data, card_id: &str, kind: CharacteristicKind) -> BTreeSet<String> {
    let key = kind.as_str();
    data.facts
        .gains
        .values()
        .filter(|g| g.card_id == card_id && kind_matches(g, key))
        .map(|g| g.characteristic_id.clone())
        .collect()
}

fn kind_matches(g: &GainedCharacteristic, key: &str) -> bool {
    CharacteristicKind::parse(&g.kind)
        .map(|k| k.as_str() == key)
        .unwrap_or_else(|| g.kind.eq_ignore_ascii_case(key))
}

fn blank_mask<'a>(blanks: Option<&'a BlankTable>, card_id: &str) -> BlankMask {
    blanks
        .and_then(|b| b.by_card.get(card_id))
        .cloned()
        .unwrap_or_default()
}

/// Printed contribution after blank (gained excluded).
pub fn printed_after_blank(
    defs: &DefinitionTable,
    definition_id: &str,
    kind: CharacteristicKind,
    mask: &BlankMask,
) -> BTreeSet<String> {
    if mask.blanks(kind) {
        BTreeSet::new()
    } else {
        printed_set(defs, definition_id, kind)
    }
}

pub fn has_printed(
    data: &Data,
    defs: &DefinitionTable,
    card_id: &str,
    kind: CharacteristicKind,
    id: &str,
) -> bool {
    let Some(def) = definition_id_of(data, card_id) else {
        return false;
    };
    printed_set(defs, &def, kind).contains(id)
}

pub fn has_gained(data: &Data, card_id: &str, kind: CharacteristicKind, id: &str) -> bool {
    gained_set(data, card_id, kind).contains(id)
}

/// \((printed \setminus blank) \cup gained\).
pub fn effective_set(
    data: &Data,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
    kind: CharacteristicKind,
) -> BTreeSet<String> {
    let Some(def) = definition_id_of(data, card_id) else {
        return gained_set(data, card_id, kind);
    };
    let mask = blank_mask(blanks, card_id);
    let mut out = printed_after_blank(defs, &def, kind, &mask);
    out.extend(gained_set(data, card_id, kind));
    out
}

pub fn has_effective(
    data: &Data,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
    kind: CharacteristicKind,
    id: &str,
) -> bool {
    effective_set(data, defs, blanks, card_id, kind).contains(id)
}

pub fn has_effective_trait(
    data: &Data,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
    trait_name: &str,
) -> bool {
    has_effective(
        data,
        defs,
        blanks,
        card_id,
        CharacteristicKind::Trait,
        trait_name,
    )
}

pub fn has_effective_keyword(
    data: &Data,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
    keyword: &str,
) -> bool {
    has_effective(
        data,
        defs,
        blanks,
        card_id,
        CharacteristicKind::Keyword,
        keyword,
    )
}

pub fn effective_traits(
    data: &Data,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> BTreeSet<String> {
    effective_set(data, defs, blanks, card_id, CharacteristicKind::Trait)
}

pub fn effective_keywords(
    data: &Data,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
) -> BTreeSet<String> {
    effective_set(data, defs, blanks, card_id, CharacteristicKind::Keyword)
}

/// Evaluate a composable predicate against one card.
pub fn eval_pred(
    data: &Data,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: &str,
    pred: &CharPred,
) -> bool {
    match pred {
        CharPred::Any => true,
        CharPred::Trait(t) => has_effective_trait(data, defs, blanks, card_id, t),
        CharPred::Keyword(k) => has_effective_keyword(data, defs, blanks, card_id, k),
        CharPred::Icon(i) => {
            has_effective(data, defs, blanks, card_id, CharacteristicKind::Icon, i)
        }
        CharPred::Ability(a) => {
            has_effective(data, defs, blanks, card_id, CharacteristicKind::Ability, a)
        }
        CharPred::PrintedTrait(t) => {
            has_printed(data, defs, card_id, CharacteristicKind::Trait, t)
        }
        CharPred::PrintedKeyword(k) => {
            has_printed(data, defs, card_id, CharacteristicKind::Keyword, k)
        }
        CharPred::CardType(ct) => card_type_of(data, defs, card_id) == Some(*ct),
        CharPred::And(ps) => ps
            .iter()
            .all(|p| eval_pred(data, defs, blanks, card_id, p)),
        CharPred::Or(ps) => ps
            .iter()
            .any(|p| eval_pred(data, defs, blanks, card_id, p)),
        CharPred::Not(p) => !eval_pred(data, defs, blanks, card_id, p),
    }
}

/// Filter card ids by predicate (candidate enumeration helper).
pub fn filter_cards<'a, I>(
    data: &Data,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_ids: I,
    pred: &CharPred,
) -> Vec<String>
where
    I: IntoIterator<Item = &'a str>,
{
    card_ids
        .into_iter()
        .filter(|id| eval_pred(data, defs, blanks, id, pred))
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::{commit, gained, Intent};
    use crate::world::{Card, CardType, Face, Snapshot};

    fn defs_gun() -> DefinitionTable {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "gun_def",
            PrintedProfile {
                traits: BTreeSet::from(["Weapon".into(), "Item".into()]),
                keywords: BTreeSet::from(["uses".into()]),
                icons: BTreeSet::from(["combat".into()]),
                ability_ids: BTreeSet::from(["gun.action".into()]),
                card_type: Some(CardType::Asset),
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "tome_def",
            PrintedProfile {
                traits: BTreeSet::from(["Tome".into()]),
                keywords: BTreeSet::new(),
                icons: BTreeSet::new(),
                ability_ids: BTreeSet::new(),
                card_type: Some(CardType::Asset),
                ..PrintedProfile::default()
            },
        );
        defs
    }

    fn snap_with_gun() -> Snapshot {
        let mut snap = Snapshot::default();
        snap.data.board.cards.insert(
            "gun".into(),
            Card {
                id: "gun".into(),
                definition_id: "gun_def".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.cards.insert(
            "tome".into(),
            Card {
                id: "tome".into(),
                definition_id: "tome_def".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap
    }

    #[test]
    fn printed_trait_without_gained() {
        let snap = snap_with_gun();
        let defs = defs_gun();
        assert!(has_printed(
            &snap.data,
            &defs,
            "gun",
            CharacteristicKind::Trait,
            "Weapon"
        ));
        assert!(!has_effective_trait(
            &snap.data,
            &defs,
            None,
            "gun",
            "Firearm"
        ));
    }

    #[test]
    fn gained_trait_unions_into_effective_not_printed() {
        let snap = snap_with_gun();
        let defs = defs_gun();
        let (snap, _) = commit(
            snap,
            &[Intent::GainInsert {
                gain: gained("g1", "gun", KIND_TRAIT, "Firearm"),
            }],
        )
        .unwrap();
        assert!(!has_printed(
            &snap.data,
            &defs,
            "gun",
            CharacteristicKind::Trait,
            "Firearm"
        ));
        assert!(has_effective_trait(
            &snap.data,
            &defs,
            None,
            "gun",
            "Firearm"
        ));
        assert!(has_effective_trait(
            &snap.data,
            &defs,
            None,
            "gun",
            "Weapon"
        ));
        assert!(eval_pred(
            &snap.data,
            &defs,
            None,
            "gun",
            &CharPred::PrintedTrait("Weapon".into())
        ));
        assert!(!eval_pred(
            &snap.data,
            &defs,
            None,
            "gun",
            &CharPred::PrintedTrait("Firearm".into())
        ));
    }

    #[test]
    fn blank_clears_printed_keeps_gained() {
        let snap = snap_with_gun();
        let defs = defs_gun();
        let (snap, _) = commit(
            snap,
            &[Intent::GainInsert {
                gain: gained("g1", "gun", KIND_TRAIT, "Firearm"),
            }],
        )
        .unwrap();
        let mut blanks = BlankTable::default();
        blanks.by_card.insert(
            "gun".into(),
            BlankMask {
                traits: true,
                ..BlankMask::default()
            },
        );
        let traits = effective_traits(&snap.data, &defs, Some(&blanks), "gun");
        assert!(!traits.contains("Weapon"));
        assert!(traits.contains("Firearm"));
    }

    #[test]
    fn pred_and_or_not_and_filter_cards() {
        let snap = snap_with_gun();
        let defs = defs_gun();
        let (snap, _) = commit(
            snap,
            &[Intent::GainInsert {
                gain: gained("g1", "gun", KIND_KEYWORD, "fast"),
            }],
        )
        .unwrap();
        let pred = CharPred::And(vec![
            CharPred::Trait("Weapon".into()),
            CharPred::Or(vec![
                CharPred::Keyword("fast".into()),
                CharPred::Keyword("surge".into()),
            ]),
            CharPred::Not(Box::new(CharPred::Trait("Tome".into()))),
            CharPred::CardType(CardType::Asset),
        ]);
        assert!(eval_pred(&snap.data, &defs, None, "gun", &pred));
        assert!(!eval_pred(&snap.data, &defs, None, "tome", &pred));
        let hits = filter_cards(
            &snap.data,
            &defs,
            None,
            ["gun", "tome"],
            &CharPred::Trait("Tome".into()),
        );
        assert_eq!(hits, vec!["tome".to_string()]);
    }

    #[test]
    fn effective_keyword_and_icon() {
        let snap = snap_with_gun();
        let defs = defs_gun();
        assert!(has_effective_keyword(
            &snap.data, &defs, None, "gun", "uses"
        ));
        assert!(has_effective(
            &snap.data,
            &defs,
            None,
            "gun",
            CharacteristicKind::Icon,
            "combat"
        ));
        assert!(has_effective(
            &snap.data,
            &defs,
            None,
            "gun",
            CharacteristicKind::Ability,
            "gun.action"
        ));
    }
}
