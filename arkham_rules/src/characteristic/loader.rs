//! Data-driven loader populating [`DefinitionTable`] (`PrintedProfile`) directly
//! from standard ArkhamDB JSON card arrays (`data/arkhamdb/pack/core/*.json`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use super::{CharPred, DeckOptionRule, DefinitionTable, PrintedProfile};
use crate::slot::{SeatFilter, SlotGrantSpec, SlotKind};
use crate::world::CardType;

impl DefinitionTable {
    /// Merge entries from `other` into `self` (keys in `other` overwrite existing entries).
    pub fn merge_from(&mut self, other: DefinitionTable) {
        for (code, profile) in other.by_id {
            self.by_id.insert(code, profile);
        }
    }

    /// Parse a standard ArkhamDB JSON array of card objects into `self`.
    pub fn load_arkhamdb_json_str(&mut self, json: &str) -> Result<usize, String> {
        let arr: Vec<Value> = serde_json::from_str(json)
            .map_err(|e| format!("arkhamdb json parse error: {e}"))?;
        let mut count = 0usize;
        for item in &arr {
            let Some(code) = item.get("code").and_then(Value::as_str) else {
                continue;
            };
            if code.is_empty() {
                continue;
            }
            let profile = parse_arkhamdb_card(item);
            self.insert(code.to_string(), profile);
            count += 1;
        }
        Ok(count)
    }

    /// Load every `*.json` card pack file inside `dir` (sorted deterministically).
    pub fn load_arkhamdb_dir(&mut self, dir: &Path) -> Result<usize, String> {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .map_err(|e| format!("read_dir {}: {e}", dir.display()))?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "json"))
            .collect();
        entries.sort();
        let mut total = 0usize;
        for path in entries {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            if let Ok(n) = self.load_arkhamdb_json_str(&text) {
                total += n;
            }
        }
        Ok(total)
    }
}

pub fn parse_arkhamdb_card(v: &Value) -> PrintedProfile {
    let type_code = v.get("type_code").and_then(Value::as_str).unwrap_or("");
    let is_scenario_ref = type_code == "scenario";
    let card_type = match type_code {
        "investigator" => Some(CardType::Investigator),
        "asset" | "scenario" => Some(CardType::Asset),
        "event" => Some(CardType::Event),
        "skill" => Some(CardType::Skill),
        "enemy" => Some(CardType::Enemy),
        "treachery" => Some(CardType::Treachery),
        "location" => Some(CardType::Location),
        "act" => Some(CardType::Act),
        "agenda" => Some(CardType::Agenda),
        _ => None,
    };

    let title = v
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let mut traits = BTreeSet::new();
    if let Some(raw_traits) = v.get("traits").and_then(Value::as_str) {
        for part in raw_traits.split('.') {
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                traits.insert(trimmed.to_string());
            }
        }
    }

    let text = v.get("text").and_then(Value::as_str).unwrap_or("");
    let real_text = v
        .get("real_text")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(text);
    let keywords = parse_keywords_from_text(text);
    let uses = parse_uses_from_text(text);
    let prey = parse_prey_from_text(text);
    let slot_grants = parse_slot_grants_from_text(real_text);

    let mut skills = BTreeMap::new();
    let mut icon_counts = BTreeMap::new();
    let mut icons = BTreeSet::new();
    let skill_fields = [
        ("skill_willpower", "willpower"),
        ("skill_intellect", "intellect"),
        ("skill_combat", "combat"),
        ("skill_agility", "agility"),
        ("skill_wild", "wild"),
    ];
    for (json_key, stat_key) in skill_fields {
        if let Some(val) = v.get(json_key).and_then(Value::as_i64) {
            let n = val as i32;
            if n > 0 {
                if type_code == "investigator" {
                    if stat_key != "wild" {
                        skills.insert(stat_key.to_string(), n);
                    }
                } else {
                    icon_counts.insert(stat_key.to_string(), n);
                    icons.insert(stat_key.to_string());
                }
            }
        }
    }

    let cost = v.get("cost").and_then(Value::as_i64).map(|n| n as i32);
    let health = v.get("health").and_then(Value::as_i64).unwrap_or(0) as i32;
    let sanity = v.get("sanity").and_then(Value::as_i64).unwrap_or(0) as i32;
    let shroud = v.get("shroud").and_then(Value::as_i64).unwrap_or(0) as i32;
    let clues_raw = v.get("clues").and_then(Value::as_i64).map(|n| n as i32);
    let printed_clues = if type_code == "location" {
        clues_raw.unwrap_or(0)
    } else {
        0
    };
    let clue_threshold = if type_code == "act" {
        clues_raw.filter(|&c| c > 0)
    } else {
        None
    };
    let doom_threshold = if type_code == "agenda" {
        v.get("doom").and_then(Value::as_i64).unwrap_or(0) as i32
    } else {
        0
    };
    let enemy_fight = v.get("enemy_fight").and_then(Value::as_i64).unwrap_or(0) as i32;
    let enemy_evade = v.get("enemy_evade").and_then(Value::as_i64).unwrap_or(0) as i32;
    let enemy_damage = v.get("enemy_damage").and_then(Value::as_i64).unwrap_or(0) as i32;
    let enemy_horror = v.get("enemy_horror").and_then(Value::as_i64).unwrap_or(0) as i32;
    let victory = v.get("victory").and_then(Value::as_i64).unwrap_or(0) as i32;
    let vengeance = v.get("vengeance").and_then(Value::as_i64).unwrap_or(0) as i32;
    let experience = v.get("xp").and_then(Value::as_i64).unwrap_or(0) as i32;
    let subtype_code = v
        .get("subtype_code")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let is_weakness = subtype_code
        .as_deref()
        .is_some_and(|s| s == "weakness" || s == "basicweakness")
        || v.get("is_weakness").and_then(Value::as_bool).unwrap_or(false);
    let slots = v
        .get("slot")
        .and_then(Value::as_str)
        .map(parse_slots_from_str)
        .unwrap_or_default();
    let faction_code = v
        .get("faction_code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let faction2_code = v
        .get("faction2_code")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase());
    let deck_limit = v.get("deck_limit").and_then(Value::as_i64).unwrap_or(2) as i32;
    let duplicate_of_code = v
        .get("duplicate_of_code")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let mut restricted_investigators = BTreeSet::new();
    if let Some(inv_obj) = v
        .get("restrictions")
        .and_then(|r| r.get("investigator"))
        .and_then(Value::as_object)
    {
        for (k, val) in inv_obj {
            restricted_investigators.insert(k.clone());
            if let Some(s) = val.as_str() {
                restricted_investigators.insert(s.to_string());
            }
        }
    }
    let (deck_size, deck_required_cards, deck_random_subtypes) = parse_deck_requirements(v);
    let deck_options = parse_deck_options(v);

    PrintedProfile {
        traits,
        keywords,
        icons,
        icon_counts,
        ability_ids: BTreeSet::new(),
        card_type,
        is_scenario_ref,
        cost,
        uses,
        slots,
        slot_grants,
        faction_code,
        faction2_code,
        subtype_code,
        deck_limit,
        duplicate_of_code,
        restricted_investigators,
        deck_size,
        deck_options,
        deck_required_cards,
        deck_random_subtypes,
        shroud,
        printed_clues,
        doom_threshold,
        clue_threshold,
        enemy_fight,
        enemy_evade,
        enemy_damage,
        enemy_horror,
        prey,
        skills,
        title,
        victory,
        vengeance,
        experience,
        health,
        sanity,
        is_weakness,
    }
}

pub fn parse_slots_from_str(raw: &str) -> Vec<SlotKind> {
    let mut out = Vec::new();
    for seg in raw.split(|c| c == '.' || c == ',') {
        let part = seg.trim().to_ascii_lowercase();
        if part.is_empty() {
            continue;
        }
        let (base, count) = if let Some(b) = part.strip_suffix(" x2") {
            (b.trim(), 2usize)
        } else if let Some(b) = part.strip_suffix(" x3") {
            (b.trim(), 3usize)
        } else {
            (part.as_str(), 1usize)
        };
        let kind = match base {
            "hand" => Some(SlotKind::Hand),
            "arcane" => Some(SlotKind::Arcane),
            "ally" => Some(SlotKind::Ally),
            "body" => Some(SlotKind::Body),
            "accessory" => Some(SlotKind::Accessory),
            "tarot" => Some(SlotKind::Tarot),
            _ => None,
        };
        if let Some(k) = kind {
            for _ in 0..count {
                out.push(k);
            }
        }
    }
    out
}

/// Parse static extra-slot grants from ArkhamDB English card text, e.g.:
/// - `"You have 1 additional ally slot."` (`01694` Charisma)
/// - `"You have 1 additional accessory slot."` (`01695` Relic Hunter)
/// - `"You have 1 additional arcane slot."` (`01570` Book of Shadows)
/// - `"You have 2 additional hand slots, which can only be used to hold [[Tome]] assets."` (`01508` Daisy's Tote Bag)
pub fn parse_slot_grants_from_text(raw: &str) -> Vec<SlotGrantSpec> {
    let mut out = Vec::new();
    for line in raw.lines() {
        for sentence in line.split('.') {
            let trimmed = sentence.trim();
            if trimmed.is_empty() {
                continue;
            }
            let lower = trimmed.to_ascii_lowercase();
            let Some(pos) = lower.find("you have ") else {
                continue;
            };
            let rest = &lower[pos + "you have ".len()..];
            let tokens: Vec<&str> = rest.split_whitespace().collect();
            if tokens.len() < 4 {
                continue;
            }
            let Ok(count) = tokens[0].parse::<usize>() else {
                continue;
            };
            if count == 0 || tokens[1] != "additional" {
                continue;
            }
            let kind = match tokens[2] {
                "hand" => Some(SlotKind::Hand),
                "arcane" => Some(SlotKind::Arcane),
                "ally" => Some(SlotKind::Ally),
                "body" => Some(SlotKind::Body),
                "accessory" => Some(SlotKind::Accessory),
                "tarot" => Some(SlotKind::Tarot),
                _ => None,
            };
            let Some(kind) = kind else {
                continue;
            };
            let slot_word = tokens[3].trim_end_matches(|c: char| !c.is_ascii_alphabetic());
            if slot_word != "slot" && slot_word != "slots" {
                continue;
            }
            let mut restricted_traits = Vec::new();
            let orig_tail = &trimmed[pos..];
            if lower[pos..].contains("which can only be used to hold") {
                let mut scan = orig_tail;
                while let Some(open) = scan.find("[[") {
                    let after_open = &scan[open + 2..];
                    let Some(close) = after_open.find("]]") else {
                        break;
                    };
                    let tr = after_open[..close].trim();
                    if !tr.is_empty() {
                        restricted_traits.push(tr.to_string());
                    }
                    scan = &after_open[close + 2..];
                }
            }
            let filter = match restricted_traits.len() {
                0 => SeatFilter::Any,
                1 => SeatFilter::trait_named(restricted_traits.remove(0)),
                _ => SeatFilter::Pred(CharPred::Or(
                    restricted_traits
                        .into_iter()
                        .map(CharPred::Trait)
                        .collect(),
                )),
            };
            out.push(SlotGrantSpec {
                kind,
                count,
                filter,
            });
        }
    }
    out
}

fn parse_deck_requirements(v: &Value) -> (usize, Vec<Vec<String>>, Vec<String>) {
    let Some(req) = v.get("deck_requirements").and_then(Value::as_object) else {
        return (0, Vec::new(), Vec::new());
    };
    let size = req.get("size").and_then(Value::as_u64).unwrap_or(0) as usize;
    let mut required_groups = Vec::new();
    if let Some(card_obj) = req.get("card").and_then(Value::as_object) {
        for (primary, alts) in card_obj {
            let mut group = vec![primary.clone()];
            if let Some(alt_map) = alts.as_object() {
                for k in alt_map.keys() {
                    if !group.contains(k) {
                        group.push(k.clone());
                    }
                }
            }
            required_groups.push(group);
        }
    }
    let mut random_subtypes = Vec::new();
    if let Some(rand_arr) = req.get("random").and_then(Value::as_array) {
        for item in rand_arr {
            if item.get("target").and_then(Value::as_str) == Some("subtype") {
                if let Some(val) = item.get("value").and_then(Value::as_str) {
                    random_subtypes.push(val.to_string());
                }
            }
        }
    }
    (size, required_groups, random_subtypes)
}

fn parse_deck_options(v: &Value) -> Vec<DeckOptionRule> {
    let Some(arr) = v.get("deck_options").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let factions: Vec<String> = obj
            .get("faction")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.to_ascii_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        let traits: Vec<String> = obj
            .get("trait")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.to_ascii_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        let (min_level, max_level) = if let Some(lv) = obj.get("level").and_then(Value::as_object) {
            (
                lv.get("min").and_then(Value::as_i64).unwrap_or(0) as i32,
                lv.get("max").and_then(Value::as_i64).unwrap_or(5) as i32,
            )
        } else {
            (0, 5)
        };
        let limit = obj
            .get("limit")
            .and_then(Value::as_u64)
            .map(|n| n as usize);
        let not_rule = obj.get("not").and_then(Value::as_bool).unwrap_or(false);
        out.push(DeckOptionRule {
            factions,
            traits,
            min_level,
            max_level,
            limit,
            not_rule,
        });
    }
    out
}

fn parse_keywords_from_text(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    const KNOWN: &[&str] = &[
        "Hunter",
        "Retaliate",
        "Aloof",
        "Massive",
        "Peril",
        "Surge",
        "Fast",
        "Permanent",
        "Exceptional",
        "Hidden",
        "Alert",
        "Patrol",
    ];
    for line in text.lines() {
        let clean = line.replace("<b>", "").replace("</b>", "");
        for seg in clean.split('.') {
            let tok = seg.trim();
            for &kw in KNOWN {
                if tok.eq_ignore_ascii_case(kw) {
                    out.insert(kw.to_ascii_lowercase());
                }
            }
        }
    }
    out
}

fn parse_uses_from_text(text: &str) -> Option<(String, i32)> {
    let idx = text.find("Uses (")?;
    let rest = &text[idx + 6..];
    let end = rest.find(')')?;
    let inner = rest[..end].trim();
    let mut parts = inner.split_whitespace();
    let count: i32 = parts.next()?.parse().ok()?;
    let raw_kind = parts.next()?.to_ascii_lowercase();
    let norm_kind = match raw_kind.as_str() {
        "charges" => "charge".to_string(),
        "supplies" => "supply".to_string(),
        "secrets" => "secret".to_string(),
        "resources" => "resource".to_string(),
        "offerings" => "offering".to_string(),
        "evidence" => "evidence".to_string(),
        other => other.trim_end_matches('s').to_string(),
    };
    let norm_kind = if raw_kind == "ammo" {
        "ammo".to_string()
    } else {
        norm_kind
    };
    Some((norm_kind, count))
}

fn parse_prey_from_text(text: &str) -> Option<crate::prey::PreyInstruction> {
    use crate::prey::PreyInstruction;
    for line in text.lines() {
        let clean = line
            .replace("<b>", "")
            .replace("</b>", "")
            .replace("<i>", "")
            .replace("</i>", "");
        let lower = clean.to_ascii_lowercase();
        let Some(idx) = lower.find("prey") else {
            continue;
        };
        let rest = lower[idx + 4..].trim_start_matches(|c: char| {
            c.is_whitespace() || c == '-' || c == '–' || c == '—' || c == ':'
        });
        let clause = rest.split('.').next().unwrap_or(rest).trim();
        for skill in ["willpower", "intellect", "combat", "agility"] {
            if clause.contains(&format!("lowest [{skill}]"))
                || clause.contains(&format!("lowest {skill}"))
            {
                return Some(PreyInstruction::LowestSkill {
                    skill: skill.into(),
                });
            }
            if clause.contains(&format!("highest [{skill}]"))
                || clause.contains(&format!("highest {skill}"))
            {
                return Some(PreyInstruction::HighestSkill {
                    skill: skill.into(),
                });
            }
        }
        if clause.contains("most clues") {
            return Some(PreyInstruction::MostClues);
        }
        if clause.contains("fewest clues") {
            return Some(PreyInstruction::FewestClues);
        }
        if clause.contains("most resources") {
            return Some(PreyInstruction::MostResources);
        }
        if clause.contains("fewest resources") {
            return Some(PreyInstruction::FewestResources);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_core_revised_json_into_printed_profiles() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("data")
            .join("arkhamdb")
            .join("pack")
            .join("core")
            .join("core_revised.json");
        let mut defs = DefinitionTable::default();
        let raw = std::fs::read_to_string(&path).expect("core_revised.json present");
        let n = defs.load_arkhamdb_json_str(&raw).unwrap();
        assert!(n >= 200, "expected >= 200 core cards, got {n}");

        let roland = defs.get("01501").unwrap();
        assert_eq!(roland.health, 9);
        assert_eq!(roland.sanity, 5);
        assert_eq!(roland.skills.get("combat"), Some(&4));

        let pistol = defs.get("01516").unwrap();
        assert_eq!(pistol.cost, Some(4));
        assert_eq!(pistol.uses, Some(("ammo".into(), 4)));
        assert_eq!(pistol.skill_icon_bonus("agility"), 1);
        assert_eq!(pistol.skill_icon_bonus("intellect"), 0);

        let hunch = defs.get("01537").unwrap();
        assert_eq!(hunch.cost, Some(2));
        assert_eq!(hunch.skill_icon_bonus("intellect"), 2);

        let ecache = defs.get("01588").unwrap();
        assert_eq!(ecache.cost, Some(0));
        assert_eq!(ecache.skill_icon_bonus("intellect"), 0);

        let study = defs.get("01111").unwrap();
        assert_eq!(study.shroud, 2);
        assert_eq!(study.printed_clues, 2);

        let priest = defs.get("01116").unwrap();
        assert_eq!(priest.enemy_fight, 4);
        assert_eq!(priest.enemy_evade, 4);
        assert_eq!(priest.enemy_damage, 2);
        assert_eq!(priest.enemy_horror, 2);
        assert!(priest.is_hunter());
        assert!(priest.keywords.contains("retaliate"));

        let scenario_ref = defs.get("01104").unwrap();
        assert!(scenario_ref.is_scenario_ref);

        let agenda1 = defs.get("01105").unwrap();
        assert_eq!(agenda1.doom_threshold, 3);

        let act1 = defs.get("01108").unwrap();
        assert_eq!(act1.clue_threshold, Some(2));

        // Verify static extra-slot grants parsed from core_revised.json text!
        let tote = defs.get("01508").unwrap();
        assert_eq!(
            tote.slot_grants,
            vec![SlotGrantSpec {
                kind: SlotKind::Hand,
                count: 2,
                filter: SeatFilter::trait_named("Tome"),
            }]
        );
        let bos = defs.get("01570").unwrap();
        assert_eq!(
            bos.slot_grants,
            vec![SlotGrantSpec {
                kind: SlotKind::Arcane,
                count: 1,
                filter: SeatFilter::Any,
            }]
        );
        let charisma = defs.get("01694").unwrap();
        assert_eq!(
            charisma.slot_grants,
            vec![SlotGrantSpec {
                kind: SlotKind::Ally,
                count: 1,
                filter: SeatFilter::Any,
            }]
        );
        let relic_hunter = defs.get("01695").unwrap();
        assert_eq!(
            relic_hunter.slot_grants,
            vec![SlotGrantSpec {
                kind: SlotKind::Accessory,
                count: 1,
                filter: SeatFilter::Any,
            }]
        );
    }
}
