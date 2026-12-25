//! Named-flow closed set and alias canonicalize (fp-named-sequence-table).
//!
//! Production IDs are the closed set. Retired engineering frames and aliases
//! map here so hooks and Catalog lookups stay one identity.

/// Official named sequences. Setup `seq.setup.*` is kept as paper steps until
/// those steps are condensed; campaign / scenario envelopes stay until rewritten.
pub const CLOSED: &[&str] = &[
    "seq.initiation",
    "seq.perform",
    "seq.draw",
    "seq.enter_hand",
    "seq.encounter.spawn",
    "seq.skill_test",
    "seq.chaos.reveal",
    "seq.chaos.return",
    "seq.effect.move",
    "seq.engage",
    "seq.enemy.attack",
    "seq.effect.evade",
    "seq.effect.deal",
    "seq.effect.apply",
    "seq.effect.heal",
    "seq.effect.gain_resource",
    "seq.effect.lose_resources",
    "seq.effect.discover_clue",
    "seq.effect.exhaust",
    "seq.effect.ready",
    "seq.effect.discard_card",
    "seq.effect.search",
    "seq.effect.attach",
    "seq.effect.defeat",
    "seq.investigator.eliminate",
    "seq.effect.seal",
    "seq.effect.release_seal",
    "seq.interrupt.cancel",
    "seq.interrupt.ignore",
    "seq.replace.instead",
    "seq.mythos",
    "seq.mythos.check_doom_threshold",
    "seq.advance",
    "seq.investigation",
    "seq.enemy",
    "seq.upkeep",
];

/// Retired or alias id → closed-set id. Unknown ids pass through (tests, leftover
/// engineering frames such as `seq.effect.deal.assignable`).
pub fn canonical_flow_id(id: &str) -> &str {
    match id {
        "seq.draw.investigator" | "seq.draw.encounter" => "seq.draw",
        "seq.encounter.revelation" => "seq.enter_hand",
        "seq.gain_resource" => "seq.effect.gain_resource",
        "seq.effect.damage" | "seq.effect.damage.horror" => "seq.effect.deal",
        "seq.enemy.move" | "seq.keyword.hunter" | "seq.keyword.patrol" => "seq.effect.move",
        "seq.enemy.defeat" | "seq.draw.empty_piles_defeated" => "seq.effect.defeat",
        "seq.act_agenda.advance" | "seq.agenda.advance" | "seq.act.advance" => "seq.advance",
        "seq.ability.resolve" => "seq.perform",
        "seq.initiation.resolve" | "seq.effect.resign" => "seq.initiation",
        "seq.attack.opportunity"
        | "seq.attack.enemy_phase"
        | "seq.attack.retaliate"
        | "seq.attack.alert"
        | "seq.enemy.phase_attacks" => "seq.enemy.attack",
        "seq.keyword.surge" => "seq.draw",
        "seq.action.draw"
        | "seq.action.gain_resource"
        | "seq.action.move"
        | "seq.action.investigate"
        | "seq.action.fight"
        | "seq.action.engage"
        | "seq.action.evade"
        | "seq.action.play"
        | "seq.action.activate"
        | "seq.play"
        | "seq.activate"
        | "seq.free"
        | "seq.reaction" => "seq.initiation",
        other => other,
    }
}

pub fn is_closed(id: &str) -> bool {
    CLOSED.contains(&canonical_flow_id(id)) || canonical_flow_id(id).starts_with("seq.setup.")
}

/// Split a retired numbered skill-test hook into `(flow_id, named_step)`.
/// Independent sequences (`seq.chaos.reveal` / `seq.chaos.return`) keep an empty step.
pub fn split_hook(id: &str) -> (String, String) {
    match id {
        "seq.skill_test.st_1_begin" | "st_1_begin" | "ST_1_BEGIN" => {
            ("seq.skill_test".into(), skill_test_step::BEGIN.into())
        }
        "seq.skill_test.st_2_commit" | "st_2_commit" | "ST_2_COMMIT" => {
            ("seq.skill_test".into(), skill_test_step::COMMIT.into())
        }
        "seq.skill_test.st_3_reveal" | "st_3_reveal" | "ST_3_REVEAL" => {
            ("seq.chaos.reveal".into(), String::new())
        }
        "seq.skill_test.st_4_symbol" | "st_4_symbol" | "ST_4_SYMBOL" => {
            ("seq.skill_test".into(), skill_test_step::APPLY_SYMBOLS.into())
        }
        "seq.skill_test.st_5_calculate" | "st_5_calculate" | "ST_5_CALCULATE" => {
            ("seq.skill_test".into(), skill_test_step::DETERMINE_SKILL.into())
        }
        "seq.skill_test.st_6_determine"
        | "st_6_determine"
        | "ST_6_DETERMINE"
        | "ST_6_RESOLVE_RESULT" => (
            "seq.skill_test".into(),
            skill_test_step::DETERMINE_SUCCESS.into(),
        ),
        "seq.skill_test.st_7_apply" | "st_7_apply" | "ST_7_APPLY" => {
            ("seq.skill_test".into(), skill_test_step::APPLY_RESULTS.into())
        }
        "seq.skill_test.st_8_end" | "st_8_end" | "ST_8_END" => {
            ("seq.skill_test".into(), skill_test_step::END.into())
        }
        other => (canonical_flow_id(other).to_string(), String::new()),
    }
}

/// Skill-test named steps (paper phrases, not `ST_*` numbers).
pub mod skill_test_step {
    pub const BEGIN: &str = "begin";
    pub const COMMIT: &str = "commit";
    pub const REVEAL: &str = "reveal";
    pub const APPLY_SYMBOLS: &str = "apply_symbols";
    pub const DETERMINE_SKILL: &str = "determine_skill";
    pub const DETERMINE_SUCCESS: &str = "determine_success";
    pub const APPLY_RESULTS: &str = "apply_results";
    pub const END: &str = "end";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_canonicalize_to_closed_set() {
        assert_eq!(canonical_flow_id("seq.draw.investigator"), "seq.draw");
        assert_eq!(canonical_flow_id("seq.draw.encounter"), "seq.draw");
        assert_eq!(canonical_flow_id("seq.encounter.revelation"), "seq.enter_hand");
        assert!(!CLOSED.contains(&"seq.draw.encounter"));
        assert!(!CLOSED.contains(&"seq.encounter.revelation"));
        assert_eq!(canonical_flow_id("seq.act_agenda.advance"), "seq.advance");
        assert_eq!(canonical_flow_id("seq.ability.resolve"), "seq.perform");
        assert_eq!(canonical_flow_id("seq.attack.retaliate"), "seq.enemy.attack");
        assert_eq!(canonical_flow_id("seq.keyword.hunter"), "seq.effect.move");
        assert_eq!(canonical_flow_id("seq.effect.damage"), "seq.effect.deal");
        assert_eq!(canonical_flow_id("seq.effect.resign"), "seq.initiation");
        assert!(is_closed("seq.draw.investigator"));
        assert!(is_closed("seq.setup.choose_investigators"));
        assert!(!is_closed("seq.keyword.elusive"));
    }

    #[test]
    fn numbered_skill_test_hooks_split_to_named_steps() {
        assert_eq!(
            split_hook("seq.skill_test.st_6_determine"),
            ("seq.skill_test".into(), "determine_success".into())
        );
        assert_eq!(
            split_hook("seq.skill_test.st_3_reveal"),
            ("seq.chaos.reveal".into(), String::new())
        );
        assert_eq!(
            split_hook("seq.skill_test.st_7_apply"),
            ("seq.skill_test".into(), "apply_results".into())
        );
    }
}
