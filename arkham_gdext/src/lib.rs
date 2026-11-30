//! GDExtension entry — thin wrap of [`arkham_rules::host::RulesSession`].
//!
//! Host must only call these methods; never mutate Board/Facts from GDScript.

use arkham_rules::host::{RulesSession, StepOutcomeDto};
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
}

fn outcome_json(o: &StepOutcomeDto) -> GString {
    GString::from(serde_json::to_string(o).unwrap_or_default().as_str())
}
