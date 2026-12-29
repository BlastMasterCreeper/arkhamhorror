//! GDExtension entry — thin wrap of [`arkham_rules::host::RulesSession`].
//!
//! Host must only call these methods; never mutate Board/Facts from GDScript.

use arkham_rules::host::{InteractionStepDto, RulesSession, StepOutcomeDto};
use godot::prelude::*;

struct ArkhamGdext;

#[gdextension]
unsafe impl ExtensionLibrary for ArkhamGdext {}

#[derive(GodotClass)]
#[class(base=RefCounted)]
struct RulesBridge {
    session: RulesSession,
    base: Base<RefCounted>,
}

#[godot_api]
impl IRefCounted for RulesBridge {
    fn init(base: Base<RefCounted>) -> Self {
        Self {
            session: RulesSession::new(),
            base,
        }
    }
}

#[godot_api]
impl RulesBridge {
    #[func]
    fn reset(&mut self) {
        self.session.reset();
    }

    #[func]
    fn gen(&self) -> i64 {
        self.session.gen() as i64
    }

    #[func]
    fn snapshot_json(&self) -> GString {
        match self.session.snapshot_json() {
            Ok(s) => GString::from(s.as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn load_snapshot_json(&mut self, json: GString) -> bool {
        self.session
            .load_snapshot_json(&json.to_string())
            .is_ok()
    }

    #[func]
    fn query_stat(&self, base: i64, stat_key: GString) -> i64 {
        self.session.query_stat(base as i32, &stat_key.to_string()) as i64
    }

    #[func]
    fn legal_play(&self, actor_id: GString) -> bool {
        self.session.legal_play(&actor_id.to_string())
    }

    #[func]
    fn legal_draw(&self, actor_id: GString) -> bool {
        self.session.legal_draw(&actor_id.to_string())
    }

    /// `intents_json`: JSON array of IntentDto. Returns JSON CommitReportDto or `ERR:…`.
    #[func]
    fn commit_json(&mut self, intents_json: GString) -> GString {
        match self.session.commit_json(&intents_json.to_string()) {
            Ok(r) => GString::from(serde_json::to_string(&r).unwrap_or_default().as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn dry_run_json(&self, intents_json: GString) -> GString {
        match self.session.dry_run_json(&intents_json.to_string()) {
            Ok(r) => GString::from(serde_json::to_string(&r).unwrap_or_default().as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    /// Run investigator draw-one Eff. Returns JSON StepOutcomeDto or `ERR:…`.
    #[func]
    fn run_draw_one(&mut self, investigator_id: GString) -> GString {
        match self.session.run_draw_one(&investigator_id.to_string()) {
            Ok(o) => outcome_json(&o),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn answer_ask(&mut self, choice: GString) -> GString {
        match self.session.answer_ask(&choice.to_string()) {
            Ok(o) => outcome_json(&o),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn has_pending_ask(&self) -> bool {
        self.session.has_pending_ask()
    }

    // —— Unified Player Interaction + Read-Only ViewState (PI Contract) ——

    /// Read-only tabletop projection (`ViewStateDto` JSON) for UI rendering.
    #[func]
    fn view_state_json(&self) -> GString {
        match self.session.view_state_json() {
            Ok(s) => GString::from(s.as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn has_pending_interaction(&self) -> bool {
        self.session.has_pending_interaction()
    }

    #[func]
    fn pending_interaction_json(&self) -> GString {
        match self.session.pending_interaction_json() {
            Ok(s) => GString::from(s.as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn set_auto_choice_mode(&mut self, mode: GString) -> bool {
        self.session
            .set_auto_choice_mode_str(&mode.to_string())
            .is_ok()
    }

    /// Enable interactive ST.2 card-commit prompts during Investigate / Fight skill tests.
    #[func]
    fn set_interactive_skill_tests(&mut self, enabled: bool) {
        self.session.set_interactive_skill_tests(enabled);
    }

    /// Enable interactive confirmation buffers on Encounter/Weakness draw & Chaos Token reveal.
    #[func]
    fn set_interactive_reveal_prompts(&mut self, enabled: bool) {
        self.session.set_interactive_reveal_prompts(enabled);
    }

    /// Set RNG mode (`"fixed_per_save"` or `"full_random"`).
    #[func]
    fn set_rng_mode(&mut self, mode: GString) -> bool {
        self.session.set_rng_mode_str(&mode.to_string()).is_ok()
    }

    /// Active RNG mode string (`"fixed_per_save"` or `"full_random"`).
    #[func]
    fn rng_mode(&self) -> GString {
        GString::from(self.session.rng_mode().as_str())
    }

    /// Explicitly set the save's deterministic root seed (resets cursor to 0).
    #[func]
    fn set_rng_seed(&mut self, seed: i64) {
        self.session.set_rng_seed(seed as u64);
    }

    /// Generate and install a fresh OS-entropy root seed for a new game/save.
    #[func]
    fn randomize_rng_seed(&mut self) -> i64 {
        self.session.randomize_rng_seed() as i64
    }

    /// Undo back to the immediately preceding player-decision checkpoint.
    #[func]
    fn undo(&mut self) -> bool {
        self.session.undo()
    }

    /// Number of Undo checkpoints currently available.
    #[func]
    fn undo_depth(&self) -> i64 {
        self.session.undo_depth() as i64
    }

    #[func]
    fn open_interaction_json(&mut self, request_json: GString, seed: i64) -> GString {
        match self
            .session
            .open_interaction_json(&request_json.to_string(), seed as u64)
        {
            Ok(step) => interaction_step_json(&step),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn submit_interaction_json(&mut self, answer_json: GString) -> GString {
        match self
            .session
            .submit_interaction_json(&answer_json.to_string())
        {
            Ok(step) => interaction_step_json(&step),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn resolve_interaction_timeout_json(&mut self, seed: i64) -> GString {
        match self.session.resolve_interaction_timeout(seed as u64) {
            Ok(step) => interaction_step_json(&step),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    #[func]
    fn interaction_log_json(&self) -> GString {
        match self.session.interaction_log_json() {
            Ok(s) => GString::from(s.as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    // —— FP IR Corpus & Suspendable Runtime ——

    /// Load a compiled `docs/fp-*-ir.json` string into the session IR corpus. Returns count or `-1` on error.
    #[func]
    fn load_ir_json(&mut self, json: GString, source_label: GString) -> i64 {
        match self
            .session
            .load_ir_json(&json.to_string(), &source_label.to_string())
        {
            Ok(n) => n as i64,
            Err(_) => -1,
        }
    }

    #[func]
    fn ir_ability_count(&self) -> i64 {
        self.session.ir_ability_count() as i64
    }

    /// Execute an FP IR flow (`seq.*`) with JSON object `env_json`. Returns `IrRunOutcome` JSON or `ERR:...`.
    #[func]
    fn trigger_flow_json(
        &mut self,
        flow_id: GString,
        env_json: GString,
        source_card_id: GString,
        controller_id: GString,
        seed: i64,
    ) -> GString {
        match self.session.trigger_flow_json(
            &flow_id.to_string(),
            &env_json.to_string(),
            &source_card_id.to_string(),
            &controller_id.to_string(),
            seed as u64,
        ) {
            Ok(o) => GString::from(serde_json::to_string(&o).unwrap_or_default().as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    /// Execute a compiled ability by `ability_id`. Returns `IrRunOutcome` JSON or `ERR:...`.
    #[func]
    fn trigger_ability_json(
        &mut self,
        ability_id: GString,
        source_card_id: GString,
        controller_id: GString,
        env_json: GString,
        seed: i64,
    ) -> GString {
        match self.session.trigger_ability_json(
            &ability_id.to_string(),
            &source_card_id.to_string(),
            &controller_id.to_string(),
            &env_json.to_string(),
            seed as u64,
        ) {
            Ok(o) => GString::from(serde_json::to_string(&o).unwrap_or_default().as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    /// Initialize an authoritative preset scenario (`"the_gathering_full"`, `"the_midnight_masks"`, `"the_devourer_below"`). Returns initial `ViewStateDto` JSON or `ERR:...`.
    #[func]
    fn init_preset_scenario_json(&mut self, scenario_id: GString) -> GString {
        match self
            .session
            .init_preset_scenario_json(&scenario_id.to_string())
        {
            Ok(s) => GString::from(s.as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    /// Transition cleanly to the next Night of the Zealot scenario while preserving campaign chronicle, trauma & XP.
    #[func]
    fn transition_to_next_scenario_json(&mut self, next_scenario_id: GString) -> GString {
        match self
            .session
            .transition_to_next_scenario(&next_scenario_id.to_string())
        {
            Ok(vs) => GString::from(serde_json::to_string(&vs).unwrap_or_default().as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    /// Open an Investigation-phase `PlayerWindow` for `investigator_id`. Returns `InteractionStepDto` JSON.
    #[func]
    fn open_action_window_json(&mut self, investigator_id: GString, seed: i64) -> GString {
        match self
            .session
            .open_action_window(&investigator_id.to_string(), seed as u64)
        {
            Ok(step) => interaction_step_json(&step),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    /// Perform Upkeep + Next Round transition (ready cards, +1 resource, refill 3 actions, +1 doom on Agenda).
    #[func]
    fn advance_round_json(&mut self, seed: i64) -> GString {
        match self.session.advance_round_json(seed as u64) {
            Ok(s) => GString::from(s.as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }

    /// Execute full post-difficulty scenario Setup (Study + 5 resources + 5 opening cards + Mulligan PI).
    #[func]
    fn run_opening_setup_json(&mut self, seed: i64) -> GString {
        match self.session.run_opening_setup_json(seed as u64) {
            Ok(s) => GString::from(s.as_str()),
            Err(e) => GString::from(format!("ERR:{e}").as_str()),
        }
    }
}

fn outcome_json(o: &StepOutcomeDto) -> GString {
    GString::from(serde_json::to_string(o).unwrap_or_default().as_str())
}

fn interaction_step_json(s: &InteractionStepDto) -> GString {
    GString::from(serde_json::to_string(s).unwrap_or_default().as_str())
}
