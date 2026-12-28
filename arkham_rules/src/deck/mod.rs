//! Authoritative Arkham Horror LCG deckbuilding validator.
//!
//! Validates an investigator's deck strictly against the investigator's printed
//! `deck_size`, `deck_options`, `deck_required_cards`, and `deck_random_subtypes`
//! loaded from ArkhamDB JSON (`data/arkhamdb/pack/core/core_revised.json`) into
//! [`DefinitionTable`].

use std::collections::{BTreeMap, BTreeSet};

use crate::characteristic::{DeckOptionRule, DefinitionTable, PrintedProfile};
use crate::world::{CardType, Snapshot};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeckValidationError {
    UnknownInvestigator(String),
    UnknownCard(String),
    IllegalCardForInvestigator { code: String, reason: String },
    TooManyCopies { title: String, limit: usize, count: usize },
    WrongDeckSize { expected: usize, actual: usize },
    MissingRequiredCard { group: Vec<String> },
    MissingRandomSubtype {
        subtype: String,
        expected: usize,
        actual: usize,
    },
    RuleLimitExceeded {
        rule_index: usize,
        limit: usize,
        actual: usize,
    },
}

impl std::fmt::Display for DeckValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownInvestigator(c) => write!(f, "unknown investigator: {c}"),
            Self::UnknownCard(c) => write!(f, "unknown card definition: {c}"),
            Self::IllegalCardForInvestigator { code, reason } => {
                write!(f, "illegal card {code}: {reason}")
            }
            Self::TooManyCopies {
                title,
                limit,
                count,
            } => write!(f, "too many copies of '{title}': {count} > limit {limit}"),
            Self::WrongDeckSize { expected, actual } => {
                write!(f, "deck size mismatch: expected {expected}, got {actual}")
            }
            Self::MissingRequiredCard { group } => {
                write!(f, "missing required signature card from {group:?}")
            }
            Self::MissingRandomSubtype {
                subtype,
                expected,
                actual,
            } => write!(
                f,
                "missing random {subtype}: expected >= {expected}, got {actual}"
            ),
            Self::RuleLimitExceeded {
                rule_index,
                limit,
                actual,
            } => write!(
                f,
                "deck_options[{rule_index}] limit exceeded: {actual} > {limit}"
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckValidationReport {
    pub investigator_code: String,
    pub total_cards: usize,
    pub counted_deck_size: usize,
    pub signature_cards: usize,
    pub weakness_cards: usize,
}

fn canonical_code_set(code: &str, profile: &PrintedProfile) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    set.insert(code.to_string());
    if let Some(dup) = &profile.duplicate_of_code {
        set.insert(dup.clone());
    }
    set
}

fn is_required_card(
    code: &str,
    profile: &PrintedProfile,
    inv_profile: &PrintedProfile,
) -> Option<usize> {
    let card_codes = canonical_code_set(code, profile);
    for (idx, group) in inv_profile.deck_required_cards.iter().enumerate() {
        if group.iter().any(|req| card_codes.contains(req)) {
            return Some(idx);
        }
    }
    None
}

fn matches_deck_option(rule: &DeckOptionRule, profile: &PrintedProfile) -> bool {
    // Check faction match (if specified)
    if !rule.factions.is_empty() {
        let f1_ok = !profile.faction_code.is_empty()
            && rule
                .factions
                .iter()
                .any(|f| f.eq_ignore_ascii_case(&profile.faction_code));
        let f2_ok = profile
            .faction2_code
            .as_deref()
            .is_some_and(|f2| rule.factions.iter().any(|f| f.eq_ignore_ascii_case(f2)));
        if !f1_ok && !f2_ok {
            return false;
        }
    }
    // Check trait match (if specified)
    if !rule.traits.is_empty() {
        let has_trait = rule.traits.iter().any(|rt| {
            profile
                .traits
                .iter()
                .any(|pt| pt.eq_ignore_ascii_case(rt))
        });
        if !has_trait {
            return false;
        }
    }
    // Check level/experience range
    profile.experience >= rule.min_level && profile.experience <= rule.max_level
}

/// Validate a deck list of `card_codes` for `investigator_code` against `defs`.
pub fn validate_deck(
    defs: &DefinitionTable,
    investigator_code: &str,
    card_codes: &[&str],
) -> Result<DeckValidationReport, Vec<DeckValidationError>> {
    let Some(inv_profile) = defs.get(investigator_code) else {
        return Err(vec![DeckValidationError::UnknownInvestigator(
            investigator_code.to_string(),
        )]);
    };
    let inv_codes = canonical_code_set(investigator_code, inv_profile);
    let mut errors = Vec::new();
    let mut satisfied_req_groups: BTreeSet<usize> = BTreeSet::new();
    let mut copy_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut subtype_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut rule_usage: BTreeMap<usize, usize> = BTreeMap::new();

    let mut counted_deck_size = 0usize;
    let mut signature_cards = 0usize;
    let mut weakness_cards = 0usize;

    for &code in card_codes {
        let Some(profile) = defs.get(code) else {
            errors.push(DeckValidationError::UnknownCard(code.to_string()));
            continue;
        };

        // Track title copy counts against deck_limit
        let title_key = if profile.title.is_empty() {
            code.to_string()
        } else {
            profile.title.clone()
        };
        let lim = profile.deck_limit.max(1) as usize;
        let entry = copy_counts.entry(title_key).or_insert((0, lim));
        entry.0 += 1;
        entry.1 = entry.1.min(lim);

        if let Some(sub) = &profile.subtype_code {
            *subtype_counts.entry(sub.clone()).or_insert(0) += 1;
        }

        // 1. Check investigator signature restrictions
        if !profile.restricted_investigators.is_empty() {
            let allowed = profile
                .restricted_investigators
                .iter()
                .any(|rid| inv_codes.contains(rid));
            if !allowed {
                errors.push(DeckValidationError::IllegalCardForInvestigator {
                    code: code.to_string(),
                    reason: format!(
                        "restricted to investigators {:?}",
                        profile.restricted_investigators
                    ),
                });
                continue;
            }
        }

        // 2. Signature required cards do NOT count toward `deck_size`
        if let Some(req_idx) = is_required_card(code, profile, inv_profile) {
            satisfied_req_groups.insert(req_idx);
            signature_cards += 1;
            if profile.is_weakness {
                weakness_cards += 1;
            }
            continue;
        }

        // 3. Basic weaknesses (and scenario weaknesses) do NOT count toward `deck_size`
        if profile.is_weakness {
            weakness_cards += 1;
            continue;
        }

        // 4. Reject non-player / mythos cards in investigator deck
        if profile.faction_code.eq_ignore_ascii_case("mythos")
            || matches!(
                profile.card_type,
                Some(
                    CardType::Investigator
                        | CardType::Location
                        | CardType::Act
                        | CardType::Agenda
                        | CardType::Enemy
                        | CardType::Treachery
                )
            )
        {
            errors.push(DeckValidationError::IllegalCardForInvestigator {
                code: code.to_string(),
                reason: "encounter/scenario card cannot be included in investigator deck".into(),
            });
            continue;
        }

        // 5. Evaluate `deck_options` in order (honoring `not_rule` exclusions and `limit` caps)
        let mut matched_rule: Option<usize> = None;
        let mut explicitly_forbidden = false;
        for (idx, rule) in inv_profile.deck_options.iter().enumerate() {
            if matches_deck_option(rule, profile) {
                if rule.not_rule {
                    explicitly_forbidden = true;
                    break;
                }
                matched_rule = Some(idx);
                break;
            }
        }
        if explicitly_forbidden || matched_rule.is_none() {
            errors.push(DeckValidationError::IllegalCardForInvestigator {
                code: code.to_string(),
                reason: format!(
                    "faction '{}' (xp {}) is not permitted by {}'s deckbuilding options",
                    profile.faction_code, profile.experience, inv_profile.title
                ),
            });
            continue;
        }
        if let Some(ridx) = matched_rule {
            *rule_usage.entry(ridx).or_insert(0) += 1;
        }
        counted_deck_size += 1;
    }

    // Check copy limits
    for (title, (count, limit)) in copy_counts {
        if count > limit {
            errors.push(DeckValidationError::TooManyCopies {
                title,
                limit,
                count,
            });
        }
    }

    // Check deck_options rule limits
    for (ridx, rule) in inv_profile.deck_options.iter().enumerate() {
        if let Some(cap) = rule.limit {
            let actual = rule_usage.get(&ridx).copied().unwrap_or(0);
            if actual > cap {
                errors.push(DeckValidationError::RuleLimitExceeded {
                    rule_index: ridx,
                    limit: cap,
                    actual,
                });
            }
        }
    }

    // Check required signature card groups
    for (idx, group) in inv_profile.deck_required_cards.iter().enumerate() {
        if !satisfied_req_groups.contains(&idx) {
            errors.push(DeckValidationError::MissingRequiredCard {
                group: group.clone(),
            });
        }
    }

    // Check required random subtypes (e.g. 1 basicweakness)
    let mut required_sub_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for sub in &inv_profile.deck_random_subtypes {
        *required_sub_counts.entry(sub.as_str()).or_insert(0) += 1;
    }
    for (sub, expected) in required_sub_counts {
        let actual = subtype_counts.get(sub).copied().unwrap_or(0);
        if actual < expected {
            errors.push(DeckValidationError::MissingRandomSubtype {
                subtype: sub.to_string(),
                expected,
                actual,
            });
        }
    }

    // Check base deck size (typically 30)
    if inv_profile.deck_size > 0 && counted_deck_size != inv_profile.deck_size {
        errors.push(DeckValidationError::WrongDeckSize {
            expected: inv_profile.deck_size,
            actual: counted_deck_size,
        });
    }

    if errors.is_empty() {
        Ok(DeckValidationReport {
            investigator_code: investigator_code.to_string(),
            total_cards: card_codes.len(),
            counted_deck_size,
            signature_cards,
            weakness_cards,
        })
    } else {
        Err(errors)
    }
}

/// Validate every investigator's owned deck in `snap` against `defs`.
pub fn validate_snapshot_decks(
    snap: &Snapshot,
    defs: &DefinitionTable,
) -> Result<Vec<DeckValidationReport>, Vec<DeckValidationError>> {
    let mut reports = Vec::new();
    let mut all_errors = Vec::new();
    for (inv_id, card) in &snap.data.board.cards {
        if card.card_type != CardType::Investigator {
            continue;
        }
        let owner = if card.owner_id.is_empty() {
            inv_id.as_str()
        } else {
            card.owner_id.as_str()
        };
        let owned_codes: Vec<&str> = snap
            .data
            .board
            .cards
            .iter()
            .filter(|(cid, c)| {
                *cid != inv_id
                    && (c.owner_id == owner || c.owner_id == *inv_id)
                    && c.card_type != CardType::Investigator
            })
            .map(|(_, c)| c.definition_id.as_str())
            .collect();
        match validate_deck(defs, &card.definition_id, &owned_codes) {
            Ok(rep) => reports.push(rep),
            Err(errs) => all_errors.extend(errs),
        }
    }
    if all_errors.is_empty() {
        Ok(reports)
    } else {
        Err(all_errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn load_core_defs() -> DefinitionTable {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("data")
            .join("arkhamdb")
            .join("pack")
            .join("core")
            .join("core_revised.json");
        let mut defs = DefinitionTable::default();
        let raw = std::fs::read_to_string(&path).expect("core_revised.json present");
        defs.load_arkhamdb_json_str(&raw).unwrap();
        defs
    }

    fn roland_legal_33() -> Vec<&'static str> {
        vec![
            // Signatures (2)
            "01506", // Roland's .38 Special
            "01507", // Cover Up
            // Basic Weakness (1)
            "01597", // Paranoia
            // Guardian lv0 (14)
            "01516", "01516", // .45 Automatic x2
            "01520", "01520", // Machete x2
            "01518", "01518", // Beat Cop x2
            "01521", "01521", // Guard Dog x2
            "01522", "01522", // Evidence! x2
            "01523", "01523", // Dodge x2
            "01525", "01525", // Vicious Blow x2
            // Seeker lv0 (8)
            "01533", "01533", // Dr. Milan Christopher x2
            "01530", "01530", // Magnifying Glass x2
            "01537", "01537", // Working a Hunch x2
            "01539", "01539", // Deduction x2
            // Neutral lv0 (8)
            "01587", "01587", // Flashlight x2
            "01588", "01588", // Emergency Cache x2
            "01589", // Guts
            "01590", // Perception
            "01591", // Overpower
            "01593", // Unexpected Courage
        ]
    }

    #[test]
    fn validates_official_roland_33_card_deck_against_core_revised_json() {
        let defs = load_core_defs();
        let rep = validate_deck(&defs, "01501", &roland_legal_33()).expect("legal 33-card deck");
        assert_eq!(rep.total_cards, 33);
        assert_eq!(rep.counted_deck_size, 30);
        assert_eq!(rep.signature_cards, 2);
        assert_eq!(rep.weakness_cards, 2); // Cover Up + Paranoia
    }

    #[test]
    fn rejects_mystic_drawn_to_the_flame_in_roland_deck() {
        let defs = load_core_defs();
        let mut bad = roland_legal_33();
        bad.pop(); // remove Unexpected Courage
        bad.push("01564"); // Mystic: Drawn to the Flame!
        let errs = validate_deck(&defs, "01501", &bad).expect_err("Mystic card must be rejected");
        assert!(
            errs.iter().any(|e| matches!(
                e,
                DeckValidationError::IllegalCardForInvestigator { code, .. } if code == "01564"
            )),
            "Expected IllegalCardForInvestigator for 01564, got {errs:?}"
        );
    }

    #[test]
    fn rejects_missing_signature_weakness_and_excess_copies() {
        let defs = load_core_defs();
        // Missing 01506, 01507, and basic weakness + 3 copies of .45 Automatic
        let mut bad = roland_legal_33();
        bad.retain(|c| *c != "01506" && *c != "01507" && *c != "01597");
        bad.push("01516"); // 3rd .45 Automatic -> deck size 31 + TooManyCopies
        let errs = validate_deck(&defs, "01501", &bad).unwrap_err();
        assert!(errs
            .iter()
            .any(|e| matches!(e, DeckValidationError::MissingRequiredCard { .. })));
        assert!(errs
            .iter()
            .any(|e| matches!(e, DeckValidationError::MissingRandomSubtype { subtype, .. } if subtype == "basicweakness")));
        assert!(errs
            .iter()
            .any(|e| matches!(e, DeckValidationError::TooManyCopies { count: 3, .. })));
        assert!(errs
            .iter()
            .any(|e| matches!(e, DeckValidationError::WrongDeckSize { expected: 30, actual: 31 })));
    }
}
