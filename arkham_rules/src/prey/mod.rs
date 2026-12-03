//! Prey instruction (① rule parameter) — sync read inside engage / Hunter.
//!
//! Not a keyword mount, not nest, not Register. See design/08 §4 · 15 §17.4.1c.

use crate::characteristic::DefinitionTable;
use crate::choice::{pick_one, AutoChoiceMode};
use crate::world::{CardType, Snapshot};

/// Printed Prey – instruction (Catalog / CardRegistry analogue).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreyInstruction {
    LowestSkill { skill: String },
    HighestSkill { skill: String },
    MostResources,
    FewestResources,
    MostClues,
    FewestClues,
    /// Match investigator printed/display title (case-insensitive).
    InvestigatorTitle { title: String },
}

#[derive(Clone, Debug, Default)]
pub struct WhoPick {
    pub mode: AutoChoiceMode,
    /// Reproducible seed for [`AutoChoiceMode::Random`].
    pub rng_seed: u64,
}

/// Filter candidates by Prey; empty instruction → unchanged.
pub fn filter_candidates(
    snap: &Snapshot,
    defs: &DefinitionTable,
    prey: &PreyInstruction,
    candidates: &[String],
) -> Vec<String> {
    match prey {
        PreyInstruction::InvestigatorTitle { title } => {
            let want = title.to_lowercase();
            candidates
                .iter()
                .filter(|id| investigator_title(snap, defs, id).to_lowercase() == want)
                .cloned()
                .collect()
        }
        PreyInstruction::LowestSkill { .. }
        | PreyInstruction::HighestSkill { .. }
        | PreyInstruction::MostResources
        | PreyInstruction::FewestResources
        | PreyInstruction::MostClues
        | PreyInstruction::FewestClues => {
            let high = matches!(
                prey,
                PreyInstruction::HighestSkill { .. }
                    | PreyInstruction::MostResources
                    | PreyInstruction::MostClues
            );
            let skill = match prey {
                PreyInstruction::LowestSkill { skill }
                | PreyInstruction::HighestSkill { skill } => skill.as_str(),
                _ => "",
            };
            let mut best: Option<i32> = None;
            for id in candidates {
                let v = candidate_value(snap, defs, id, prey, skill);
                best = Some(match (best, high) {
                    (None, _) => v,
                    (Some(b), true) => b.max(v),
                    (Some(b), false) => b.min(v),
                });
            }
            let Some(best) = best else {
                return Vec::new();
            };
            candidates
                .iter()
                .filter(|id| candidate_value(snap, defs, id, prey, skill) == best)
                .cloned()
                .collect()
        }
    }
}

fn candidate_value(
    snap: &Snapshot,
    defs: &DefinitionTable,
    inv_id: &str,
    prey: &PreyInstruction,
    skill: &str,
) -> i32 {
    match prey {
        PreyInstruction::LowestSkill { .. } | PreyInstruction::HighestSkill { .. } => {
            skill_of(snap, defs, inv_id, skill)
        }
        PreyInstruction::MostResources | PreyInstruction::FewestResources => {
            snap.resources_of(inv_id)
        }
        PreyInstruction::MostClues | PreyInstruction::FewestClues => {
            snap.token_on_card(inv_id, "clue")
        }
        PreyInstruction::InvestigatorTitle { .. } => 0,
    }
}

fn skill_of(snap: &Snapshot, defs: &DefinitionTable, inv_id: &str, skill: &str) -> i32 {
    let Some(card) = snap.data.board.cards.get(inv_id) else {
        return 0;
    };
    defs.get(&card.definition_id)
        .and_then(|p| p.skills.get(skill).copied())
        .unwrap_or(0)
}

fn investigator_title(snap: &Snapshot, defs: &DefinitionTable, inv_id: &str) -> String {
    let Some(card) = snap.data.board.cards.get(inv_id) else {
        return String::new();
    };
    defs.get(&card.definition_id)
        .map(|p| {
            if p.title.is_empty() {
                inv_id.to_string()
            } else {
                p.title.clone()
            }
        })
        .unwrap_or_else(|| inv_id.to_string())
}

/// Prey filter then pick WHO. Empty prey filter → fall back to all `candidates`.
///
/// `ask` only used when [`AutoChoiceMode::Ask`] and ≥2 remain (Lead window).
pub fn pick_who(
    snap: &Snapshot,
    defs: &DefinitionTable,
    prey: Option<&PreyInstruction>,
    candidates: &[String],
    who: &WhoPick,
    ask: Option<&dyn Fn(&[String]) -> String>,
) -> Option<String> {
    if candidates.is_empty() {
        return None;
    }
    let mut pool: Vec<String> = if let Some(p) = prey {
        let filtered = filter_candidates(snap, defs, p, candidates);
        if filtered.is_empty() {
            candidates.to_vec()
        } else {
            filtered
        }
    } else {
        candidates.to_vec()
    };
    if pool.is_empty() {
        return None;
    }
    if pool.len() == 1 {
        return Some(pool.remove(0));
    }
    Some(pick_one(&pool, who.mode, who.rng_seed, ask))
}

/// Prey on enemy definition (if any).
pub fn prey_of(defs: &DefinitionTable, snap: &Snapshot, enemy_id: &str) -> Option<PreyInstruction> {
    let card = snap.data.board.cards.get(enemy_id)?;
    defs.get(&card.definition_id)?.prey.clone()
}

pub fn is_investigator(snap: &Snapshot, id: &str) -> bool {
    snap.data
        .board
        .cards
        .get(id)
        .map(|c| c.card_type == CardType::Investigator)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::world::{Board, Card, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn two_inv_snap() -> (Snapshot, DefinitionTable) {
        let mut cards = BTreeMap::new();
        cards.insert(
            "L1".into(),
            Card {
                id: "L1".into(),
                card_type: CardType::Location,
                ..Card::default()
            },
        );
        for id in ["inv1", "inv2"] {
            cards.insert(
                id.into(),
                Card {
                    id: id.into(),
                    definition_id: id.into(),
                    card_type: CardType::Investigator,
                    face: Face::A,
                    ..Card::default()
                },
            );
        }
        cards.insert(
            "E1".into(),
            Card {
                id: "E1".into(),
                definition_id: "E1".into(),
                card_type: CardType::Enemy,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into(), "inv2".into(), "E1".into()],
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        seats.insert("inv2".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;

        let mut defs = DefinitionTable::default();
        defs.insert(
            "inv1",
            PrintedProfile {
                skills: BTreeMap::from([("agility".into(), 2)]),
                title: "Roland".into(),
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "inv2",
            PrintedProfile {
                skills: BTreeMap::from([("agility".into(), 4)]),
                title: "Daisy".into(),
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "E1",
            PrintedProfile {
                prey: Some(PreyInstruction::LowestSkill {
                    skill: "agility".into(),
                }),
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    #[test]
    fn lowest_agility_picks_unique() {
        let (snap, defs) = two_inv_snap();
        let prey = prey_of(&defs, &snap, "E1");
        let who = pick_who(
            &snap,
            &defs,
            prey.as_ref(),
            &["inv1".into(), "inv2".into()],
            &WhoPick::default(),
            None,
        );
        assert_eq!(who.as_deref(), Some("inv1"));
    }

    #[test]
    fn prey_tie_ask_callback() {
        let (snap, mut defs) = two_inv_snap();
        defs.insert(
            "inv2",
            PrintedProfile {
                skills: BTreeMap::from([("agility".into(), 2)]),
                title: "Daisy".into(),
                ..PrintedProfile::default()
            },
        );
        let prey = prey_of(&defs, &snap, "E1");
        let ask = |opts: &[String]| {
            assert_eq!(opts, &["inv1".to_string(), "inv2".to_string()]);
            "inv2".into()
        };
        let who = pick_who(
            &snap,
            &defs,
            prey.as_ref(),
            &["inv1".into(), "inv2".into()],
            &WhoPick {
                mode: AutoChoiceMode::Ask,
                rng_seed: 0,
            },
            Some(&ask),
        );
        assert_eq!(who.as_deref(), Some("inv2"));
    }
}
