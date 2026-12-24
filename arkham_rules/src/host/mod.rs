//! Host / bridge facade — stable surface for gdext (M3) and other hosts.
//!
//! Maps World_FP ops (38): query · legal · commit/dry_run · step/answer.
//! Godot must not write Board/Facts directly; only these entry points.

use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::eff::{
    answer as eff_answer, draw_one_eff, run_to_ask_or_done, AskRequest, Eff, StepResult,
};
use crate::intent::{commit, dry_run, CommitError, Intent};
use crate::legal::{legal, GuardedAct, LegalVerdict};
use crate::query::query_stat;
use crate::world::Snapshot;

const MAX_EFF_STEPS: usize = 64;

/// Host-owned rules session (holds Snapshot + Catalog + pending Ask).
#[derive(Clone, Debug, Default)]
pub struct RulesSession {
    snap: Snapshot,
    catalog: Catalog,
    pending: Option<PendingAsk>,
    defs: crate::characteristic::DefinitionTable,
    blanks: crate::characteristic::BlankTable,
}

#[derive(Clone, Debug)]
struct PendingAsk {
    request: AskRequest,
    cont: Eff,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommitReportDto {
    pub created: bool,
    pub gen: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AskDto {
    pub ask_id: String,
    pub kind: String,
    pub candidates: Vec<String>,
    pub default_value: String,
    pub bind_key: String,
    pub controller_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepOutcomeDto {
    Done { gen: u64 },
    NeedAsk { gen: u64, ask: AskDto },
    Halt { reason: String, gen: u64 },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum IntentDto {
    MoveCard {
        card_id: String,
        from_region: String,
        to_region: String,
    },
    TransferToken {
        token_type: String,
        amount: i32,
        from_region: String,
        to_region: String,
    },
    SetExhausted {
        card_id: String,
        exhausted: bool,
    },
    SetSeatActions {
        investigator_id: String,
        actions_remaining: i32,
    },
}

impl IntentDto {
    pub fn into_intent(self) -> Intent {
        match self {
            Self::MoveCard {
                card_id,
                from_region,
                to_region,
            } => Intent::MoveCard {
                card_id,
                from_region,
                to_region,
            },
            Self::TransferToken {
                token_type,
                amount,
                from_region,
                to_region,
            } => Intent::TransferToken {
                token_type,
                amount,
                from_region,
                to_region,
            },
            Self::SetExhausted {
                card_id,
                exhausted,
            } => Intent::SetExhausted {
                card_id,
                exhausted,
            },
            Self::SetSeatActions {
                investigator_id,
                actions_remaining,
            } => Intent::SetSeatActions {
                investigator_id,
                actions_remaining,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostError {
    Json(String),
    Commit(CommitError),
    Eff(String),
    NoPendingAsk,
}

impl std::fmt::Display for HostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(s) => write!(f, "json: {s}"),
            Self::Commit(e) => write!(f, "commit: {e:?}"),
            Self::Eff(s) => write!(f, "eff: {s}"),
            Self::NoPendingAsk => write!(f, "no pending ask"),
        }
    }
}

impl RulesSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_snapshot(snap: Snapshot) -> Self {
        Self {
            snap,
            catalog: Catalog::new(),
            pending: None,
            defs: crate::characteristic::DefinitionTable::default(),
            blanks: crate::characteristic::BlankTable::default(),
        }
    }

    pub fn reset(&mut self) {
        self.snap = Snapshot::default();
        self.catalog = Catalog::new();
        self.pending = None;
        self.defs = crate::characteristic::DefinitionTable::default();
        self.blanks = crate::characteristic::BlankTable::default();
    }

    pub fn gen(&self) -> u64 {
        self.snap.gen
    }

    pub fn snapshot(&self) -> &Snapshot {
        &self.snap
    }

    pub fn snapshot_mut(&mut self) -> &mut Snapshot {
        &mut self.snap
    }

    /// Serialize authoritative Snapshot (Data + control + derived + gen).
    pub fn snapshot_json(&self) -> Result<String, HostError> {
        serde_json::to_string(&self.snap).map_err(|e| HostError::Json(e.to_string()))
    }

    pub fn load_snapshot_json(&mut self, json: &str) -> Result<(), HostError> {
        self.snap = serde_json::from_str(json).map_err(|e| HostError::Json(e.to_string()))?;
        self.pending = None;
        Ok(())
    }

    // —— query ——

    pub fn query_stat(&self, base: i32, stat_key: &str) -> i32 {
        query_stat(&self.snap.data, base, stat_key)
    }

    // —— legal ——

    pub fn legal_play(&self, actor_id: &str) -> bool {
        legal(
            &self.snap.data,
            &GuardedAct::Play {
                actor_id: actor_id.into(),
            },
        ) == LegalVerdict::Ok
    }

    pub fn legal_draw(&self, actor_id: &str) -> bool {
        legal(
            &self.snap.data,
            &GuardedAct::Draw {
                actor_id: actor_id.into(),
            },
        ) == LegalVerdict::Ok
    }

    // —— commit / dry_run ——

    pub fn commit_intents(&mut self, intents: &[Intent]) -> Result<CommitReportDto, HostError> {
        let mut rt = crate::seq::SeqRuntime::new();
        rt.bind_auto_engage_tables(&self.defs, Some(&self.blanks));
        let _wb = crate::engage::enter_writeback_session(&self.defs, Some(&self.blanks));
        let (mut snap, report) = commit(self.snap.clone(), intents).map_err(HostError::Commit)?;
        crate::engage::flush_auto_engage_writeback(&mut snap, &mut rt)
            .map_err(|e| HostError::Commit(crate::intent::CommitError::Writeback(format!("{e:?}"))))?;
        self.snap = snap;
        Ok(CommitReportDto {
            created: report.created,
            gen: self.snap.gen,
        })
    }

    pub fn dry_run_intents(&self, intents: &[Intent]) -> Result<CommitReportDto, HostError> {
        let report = dry_run(&self.snap, intents).map_err(HostError::Commit)?;
        Ok(CommitReportDto {
            created: report.created,
            gen: self.snap.gen,
        })
    }

    pub fn commit_json(&mut self, intents_json: &str) -> Result<CommitReportDto, HostError> {
        let dtos: Vec<IntentDto> =
            serde_json::from_str(intents_json).map_err(|e| HostError::Json(e.to_string()))?;
        let intents: Vec<Intent> = dtos.into_iter().map(IntentDto::into_intent).collect();
        self.commit_intents(&intents)
    }

    pub fn dry_run_json(&self, intents_json: &str) -> Result<CommitReportDto, HostError> {
        let dtos: Vec<IntentDto> =
            serde_json::from_str(intents_json).map_err(|e| HostError::Json(e.to_string()))?;
        let intents: Vec<Intent> = dtos.into_iter().map(IntentDto::into_intent).collect();
        self.dry_run_intents(&intents)
    }

    // —— Eff step / ask / answer ——

    pub fn run_draw_one(&mut self, investigator_id: &str) -> Result<StepOutcomeDto, HostError> {
        let eff = draw_one_eff(investigator_id, &self.snap).map_err(HostError::Eff)?;
        self.apply_step_result(run_to_ask_or_done(
            self.snap.clone(),
            &self.catalog,
            eff,
            MAX_EFF_STEPS,
        ))
    }

    pub fn answer_ask(&mut self, choice: &str) -> Result<StepOutcomeDto, HostError> {
        let pending = self.pending.take().ok_or(HostError::NoPendingAsk)?;
        let result = eff_answer(
            self.snap.clone(),
            &self.catalog,
            &pending.request,
            choice,
            pending.cont,
        );
        let result = match result {
            StepResult::Next { snap, cont } => {
                run_to_ask_or_done(snap, &self.catalog, cont, MAX_EFF_STEPS)
            }
            other => other,
        };
        self.apply_step_result(result)
    }

    pub fn has_pending_ask(&self) -> bool {
        self.pending.is_some()
    }

    fn apply_step_result(&mut self, result: StepResult) -> Result<StepOutcomeDto, HostError> {
        match result {
            StepResult::Done { snap } => {
                self.snap = snap;
                self.pending = None;
                Ok(StepOutcomeDto::Done { gen: self.snap.gen })
            }
            StepResult::NeedAsk {
                snap,
                request,
                cont,
            } => {
                self.snap = snap;
                let ask = AskDto {
                    ask_id: request.ask_id.clone(),
                    kind: request.kind.clone(),
                    candidates: request.candidates.clone(),
                    default_value: request.default_value.clone(),
                    bind_key: request.bind_key.clone(),
                    controller_id: request.controller_id.clone(),
                };
                self.pending = Some(PendingAsk { request, cont });
                Ok(StepOutcomeDto::NeedAsk {
                    gen: self.snap.gen,
                    ask,
                })
            }
            StepResult::Halt { reason, .. } => {
                self.pending = None;
                Ok(StepOutcomeDto::Halt {
                    reason,
                    gen: self.snap.gen,
                })
            }
            StepResult::Next { .. } => Err(HostError::Eff(
                "internal: Next leaked past run_to_ask_or_done".into(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Board, Card, CardType, Data, Face, Region, RegionShape, Seat};
    use std::collections::BTreeMap;

    fn mini_draw_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "I".into(),
            Card {
                id: "I".into(),
                definition_id: "inv".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "I".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        cards.insert(
            "C1".into(),
            Card {
                id: "C1".into(),
                definition_id: "e1".into(),
                card_type: CardType::Event,
                owner_id: "P1".into(),
                controller_id: "I".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "deck_I".into(),
            Region {
                id: "deck_I".into(),
                shape: RegionShape::Deck,
                host_card_id: "I".into(),
                place: "deck".into(),
                card_ids: vec!["C1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "hand_I".into(),
            Region {
                id: "hand_I".into(),
                place: "hand".into(),
                host_card_id: "I".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("I".into(), Seat::fresh(3));
        Snapshot {
            data: Data {
                board: Board {
                    cards,
                    regions,
                    ..Board::default()
                },
                seats,
                ..Data::default()
            },
            gen: 1,
            ..Snapshot::default()
        }
    }

    #[test]
    fn session_commit_and_dry_run_json() {
        let mut s = RulesSession::with_snapshot(mini_draw_snap());
        let json = r#"[{"op":"move_card","card_id":"C1","from_region":"deck_I","to_region":"hand_I"}]"#;
        let dry = s.dry_run_json(json).unwrap();
        assert!(dry.created);
        assert!(s.snap.data.board.regions["deck_I"].card_ids.contains(&"C1".into()));
        let report = s.commit_json(json).unwrap();
        assert!(report.created);
        assert!(s.snap.data.board.regions["hand_I"].card_ids.contains(&"C1".into()));
        assert!(s.legal_play("I"));
    }

    #[test]
    fn session_draw_one_smoke() {
        let mut s = RulesSession::with_snapshot(mini_draw_snap());
        let out = s.run_draw_one("I").unwrap();
        assert!(matches!(out, StepOutcomeDto::Done { .. }));
        assert!(s.snap.data.board.regions["hand_I"].card_ids.contains(&"C1".into()));
        assert!(s.snap.data.board.regions["deck_I"].card_ids.is_empty());
    }

    #[test]
    fn snapshot_roundtrip_json() {
        let s = RulesSession::with_snapshot(mini_draw_snap());
        let j = s.snapshot_json().unwrap();
        let mut s2 = RulesSession::new();
        s2.load_snapshot_json(&j).unwrap();
        assert_eq!(s2.gen(), s.gen());
        assert!(s2.snap.data.board.cards.contains_key("I"));
    }
}
