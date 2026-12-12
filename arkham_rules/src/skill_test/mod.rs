//! Skill-test spine ST.1–ST.8 (AHLP-26 P0/P4 · design/04 · prefs).
//!
//! Run zipper on [`crate::world::SkillTest`]. ST.3 reveals from [`crate::chaos`];
//! ST.4 is a **framework step** that **nests** symbol abilities — Reveal another
//! re-enters ST.3 under that nest (no ST.3↔ST.4 while).
//!
//! Prefs 60406：只提前**首次** ST.3；ST.4 仍在 Commit 后作框架步（Divert 日程后置）。
//!
//! Player Windows (OQ-04-01 · AHLP-75)：
//! - ST.2 done → [`PW_SKILL_TEST_AFTER_COMMIT`]（进 ST.3 前）
//! - ST.3–ST.4 链末 → [`PW_SKILL_TEST_AFTER_REVEAL`]（进 ST.5 前）
//! - ST.4 内再入 ST.3：**无** PW
//!
//! Outer ResponseWindow: nest [`SKILL_TEST_FLOW`] via [`run_linear_in_seq`].

use crate::catalog::Catalog;
use crate::chaos::{apply_symbol_ability, ChaosError};
use crate::eff::{self, Eff, StepResult};
use crate::initiation::{query_skill_test_value, STAT_SKILL_VALUE};
use crate::initiation_pool;
use crate::intent::{commit, Intent};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{SkillTest, Snapshot};

pub use crate::initiation::STAT_SKILL_VALUE as SKILL_VALUE_STAT;

/// ST.7 leaf body — Composition / Eff stand-in (inline in ST.7; ≠ ResponseWindow).
///
/// Label-only [`St7FireBody::Trace`] remains valid for audit; production leaves
/// use [`St7FireBody::Intents`] or [`St7FireBody::Eff`].
#[derive(Clone, Debug, Default)]
pub enum St7FireBody {
    /// Label audit only — no Data write.
    #[default]
    Trace,
    /// Direct CREATED settle under ST.7 (one-at-a-time).
    Intents(Vec<Intent>),
    /// Eff algebra leaf (Do / Seq / If / Empty / Pass). Nest/Ask → Halt this cut.
    Eff(Eff),
}

/// Named flow for the whole skill-test envelope (WHEN / AFTER ResponseWindow).
///
/// Outer ST.1–ST.8 wrapper. Each step is also a **detachable** child envelope
/// ([`SKILL_TEST_STEP_FLOWS`]) so hooks can mount
/// `(seq.skill_test.st_N_*, WHEN|AFTER)` — numbered ids match `StStep` / Grimoire.
pub const SKILL_TEST_FLOW: &str = "seq.skill_test";

/// Detachable ST.1 Begin envelope.
pub const SKILL_TEST_ST_1_BEGIN: &str = "seq.skill_test.st_1_begin";
/// Detachable ST.2 Commit envelope.
pub const SKILL_TEST_ST_2_COMMIT: &str = "seq.skill_test.st_2_commit";
/// Detachable ST.3 Reveal envelope.
pub const SKILL_TEST_ST_3_REVEAL: &str = "seq.skill_test.st_3_reveal";
/// Detachable ST.4 Resolve chaos symbols envelope.
pub const SKILL_TEST_ST_4_SYMBOL: &str = "seq.skill_test.st_4_symbol";
/// Detachable ST.5 Calculate envelope.
pub const SKILL_TEST_ST_5_CALCULATE: &str = "seq.skill_test.st_5_calculate";
/// Detachable ST.6 Determine success/failure envelope (Grimoire *Determine*).
pub const SKILL_TEST_ST_6_DETERMINE: &str = "seq.skill_test.st_6_determine";
/// Detachable ST.7 Apply results envelope.
pub const SKILL_TEST_ST_7_APPLY: &str = "seq.skill_test.st_7_apply";
/// Detachable ST.8 End envelope.
pub const SKILL_TEST_ST_8_END: &str = "seq.skill_test.st_8_end";

/// All detachable ST.1–ST.8 step envelope flow ids (stable order).
pub const SKILL_TEST_STEP_FLOWS: &[&str] = &[
    SKILL_TEST_ST_1_BEGIN,
    SKILL_TEST_ST_2_COMMIT,
    SKILL_TEST_ST_3_REVEAL,
    SKILL_TEST_ST_4_SYMBOL,
    SKILL_TEST_ST_5_CALCULATE,
    SKILL_TEST_ST_6_DETERMINE,
    SKILL_TEST_ST_7_APPLY,
    SKILL_TEST_ST_8_END,
];

/// Player Window after ST.2 Commit (design/00 · 04 OQ-04-01).
pub const PW_SKILL_TEST_AFTER_COMMIT: &str = "PW_SKILL_TEST_AFTER_COMMIT";

/// Player Window after ST.3–ST.4 reveal chain (before ST.5).
pub const PW_SKILL_TEST_AFTER_REVEAL: &str = "PW_SKILL_TEST_AFTER_REVEAL";

/// Independent step ids (OQ-IDX-01) — not FrameworkStep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StStep {
    St1Begin,
    St2Commit,
    St3Reveal,
    St4Symbol,
    St5Calculate,
    St6ResolveResult,
    St7Apply,
    St8End,
}

/// Map an ST brick to its detachable envelope `flow_id`.
pub fn st_step_envelope_flow(step: StStep) -> &'static str {
    match step {
        StStep::St1Begin => SKILL_TEST_ST_1_BEGIN,
        StStep::St2Commit => SKILL_TEST_ST_2_COMMIT,
        StStep::St3Reveal => SKILL_TEST_ST_3_REVEAL,
        StStep::St4Symbol => SKILL_TEST_ST_4_SYMBOL,
        StStep::St5Calculate => SKILL_TEST_ST_5_CALCULATE,
        StStep::St6ResolveResult => SKILL_TEST_ST_6_DETERMINE,
        StStep::St7Apply => SKILL_TEST_ST_7_APPLY,
        StStep::St8End => SKILL_TEST_ST_8_END,
    }
}

impl StStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::St1Begin => "ST_1_BEGIN",
            Self::St2Commit => "ST_2_COMMIT",
            Self::St3Reveal => "ST_3_REVEAL",
            Self::St4Symbol => "ST_4_SYMBOL",
            Self::St5Calculate => "ST_5_CALCULATE",
            Self::St6ResolveResult => "ST_6_RESOLVE_RESULT",
            Self::St7Apply => "ST_7_APPLY",
            Self::St8End => "ST_8_END",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "ST_1_BEGIN" => Self::St1Begin,
            "ST_2_COMMIT" => Self::St2Commit,
            "ST_3_REVEAL" => Self::St3Reveal,
            "ST_4_SYMBOL" => Self::St4Symbol,
            "ST_5_CALCULATE" => Self::St5Calculate,
            "ST_6_RESOLVE_RESULT" => Self::St6ResolveResult,
            "ST_7_APPLY" => Self::St7Apply,
            "ST_8_END" => Self::St8End,
            _ => return None,
        })
    }

    fn next(self) -> Option<Self> {
        match self {
            Self::St1Begin => Some(Self::St2Commit),
            Self::St2Commit => Some(Self::St3Reveal),
            Self::St3Reveal => Some(Self::St4Symbol),
            Self::St4Symbol => Some(Self::St5Calculate),
            Self::St5Calculate => Some(Self::St6ResolveResult),
            Self::St6ResolveResult => Some(Self::St7Apply),
            Self::St7Apply => Some(Self::St8End),
            Self::St8End => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SkillTestRequest {
    pub test_id: String,
    pub investigator_id: String,
    pub skill: String,
    pub difficulty: i32,
    /// Base before untyped `skill_value` FoldStat (include typed skill folds here).
    pub base_skill: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SkillTestError {
    EmptyStack,
    AlreadyEnded,
    UnknownStep(String),
    /// Open Player Window must be driven / closed before the next ST step.
    WaitingPlayerWindow,
    Chaos(ChaosError),
    Seq(SeqError),
}

fn current_mut(snap: &mut Snapshot) -> Result<&mut SkillTest, SkillTestError> {
    snap.run
        .skill_tests
        .last_mut()
        .ok_or(SkillTestError::EmptyStack)
}

fn current(snap: &Snapshot) -> Result<&SkillTest, SkillTestError> {
    snap.run
        .skill_tests
        .last()
        .ok_or(SkillTestError::EmptyStack)
}

/// True when the top skill test holds an open Player Window.
pub fn waiting_player_window(snap: &Snapshot) -> bool {
    snap.run
        .skill_tests
        .last()
        .map(|st| st.waiting_player_window)
        .unwrap_or(false)
}

/// Pending ST Player Window id (empty if none / not waiting).
pub fn pending_player_window(snap: &Snapshot) -> &str {
    snap.run
        .skill_tests
        .last()
        .map(|st| st.pending_player_window.as_str())
        .unwrap_or("")
}

fn open_player_window(snap: &mut Snapshot, window: &str) -> Result<(), SkillTestError> {
    let st = current_mut(snap)?;
    st.waiting_player_window = true;
    st.pending_player_window = window.into();
    Ok(())
}

/// Close the open ST Player Window (no-op if none).
pub fn close_player_window(snap: &mut Snapshot) {
    if let Some(st) = snap.run.skill_tests.last_mut() {
        st.waiting_player_window = false;
        st.pending_player_window.clear();
    }
}

/// ST.3 body: draw one into bag.revealed; record batch start. Empty bag = no-op.
fn st3_reveal(snap: &mut Snapshot) {
    let batch_start = snap.data.chaos_bag.revealed.len();
    if snap.data.chaos_bag.reveal_one().is_ok() {
        let _ = current_mut(snap).map(|st| st.reveal_batch_start = batch_start);
    }
}

/// Nest one symbol ability; Reveal another → re-enter ST.3 draw then nest again.
fn nest_symbol_ability(snap: &mut Snapshot, index: usize) {
    let table = snap.data.symbol_table.clone();
    let Some(token) = snap.data.chaos_bag.revealed.get_mut(index) else {
        return;
    };
    let applied = apply_symbol_ability(token, &table);
    let reveal_another = applied.reveal_another;
    if let Ok(st) = current_mut(snap) {
        st.chaos_modifier += applied.modifier;
        if applied.auto_fail {
            st.auto_fail = true;
        }
    }
    if !reveal_another {
        return;
    }
    // Re-enter ST.3 under nest (does not rewrite outer st_step schedule).
    // No Player Window on nested re-reveal (OQ-04-01).
    let nested_start = snap.data.chaos_bag.revealed.len();
    if snap.data.chaos_bag.reveal_one().is_err() {
        return;
    }
    for j in nested_start..snap.data.chaos_bag.revealed.len() {
        nest_symbol_ability(snap, j);
    }
}

/// ST.4 framework step: nest symbol abilities for the latest ST.3 batch.
fn st4_symbols(snap: &mut Snapshot) {
    let start = current(snap)
        .map(|st| st.reveal_batch_start)
        .unwrap_or(0);
    let end = snap.data.chaos_bag.revealed.len();
    for i in start..end {
        nest_symbol_ability(snap, i);
    }
}

/// Push a new test at ST.1. Does not pop prior tests (nest later).
pub fn begin(snap: &mut Snapshot, req: SkillTestRequest) {
    // Fresh reveal scope for this test.
    if !snap.data.chaos_bag.revealed.is_empty() {
        snap.data.chaos_bag.return_all_revealed();
    }
    snap.run.skill_tests.push(SkillTest {
        test_id: req.test_id,
        investigator_id: req.investigator_id,
        skill: req.skill,
        difficulty: req.difficulty,
        committed_ids: Vec::new(),
        st_step: StStep::St1Begin.as_str().into(),
        success: None,
        fail_by: 0,
        base_skill: req.base_skill,
        modified_skill: req.base_skill,
        chaos_modifier: 0,
        auto_fail: false,
        reveal_batch_start: 0,
        waiting_player_window: false,
        pending_player_window: String::new(),
        st7_queue: Vec::new(),
        st7_bodies: Vec::new(),
        st7_apply_log: Vec::new(),
    });
}

/// Enqueue an ST.7 result with Trace body (call before ST.7; applied one-at-a-time).
pub fn enqueue_st7(snap: &mut Snapshot, entry: crate::world::St7QueuedResult) {
    enqueue_st7_with_body(snap, entry, St7FireBody::Trace);
}

/// Enqueue ST.7 metadata + fire body (index-aligned with `st7_queue` / `st7_bodies`).
pub fn enqueue_st7_with_body(
    snap: &mut Snapshot,
    entry: crate::world::St7QueuedResult,
    body: St7FireBody,
) {
    if let Ok(st) = current_mut(snap) {
        st.st7_queue.push(entry);
        st.st7_bodies.push(body);
    }
}

fn run_st7_body(
    snap: &mut Snapshot,
    catalog: &Catalog,
    body: &St7FireBody,
) -> Result<(), SkillTestError> {
    match body {
        St7FireBody::Trace => Ok(()),
        St7FireBody::Intents(intents) => {
            if intents.is_empty() {
                return Ok(());
            }
            let (next, _) = commit(snap.clone(), intents).map_err(|e| {
                SkillTestError::Seq(SeqError::Halt(format!("st7_intents:{e:?}")))
            })?;
            *snap = next;
            Ok(())
        }
        St7FireBody::Eff(eff) => match eff::run_to_ask_or_done(snap.clone(), catalog, eff.clone(), 256)
        {
            StepResult::Done { snap: out } => {
                *snap = out;
                Ok(())
            }
            StepResult::NeedAsk { .. } => Err(SkillTestError::Seq(SeqError::Halt(
                "ask in ST.7 fire (no Gate UI this cut)".into(),
            ))),
            StepResult::Halt { reason } => Err(SkillTestError::Seq(SeqError::Halt(reason))),
            StepResult::Next { .. } => Err(SkillTestError::Seq(SeqError::Halt(
                "ST.7 Eff step budget".into(),
            ))),
        },
    }
}

/// Collect matching ST.7 entries and resolve bodies one-at-a-time (stable source order).
fn apply_st7_inline(snap: &mut Snapshot) -> Result<(), SkillTestError> {
    let batch: Vec<(u8, usize, String, St7FireBody)> = {
        let st = match current_mut(snap) {
            Ok(s) => s,
            Err(_) => return Ok(()),
        };
        let success = st.success.unwrap_or(false);
        let mut batch: Vec<(u8, usize, String, St7FireBody)> = st
            .st7_queue
            .iter()
            .enumerate()
            .filter(|(_, e)| e.on_success == success)
            .map(|(i, e)| {
                let body = st.st7_bodies.get(i).cloned().unwrap_or_default();
                (e.source_kind, i, e.label.clone(), body)
            })
            .collect();
        batch.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        st.st7_apply_log.clear();
        batch
    };
    let catalog = Catalog::new();
    for (_, _, label, body) in batch {
        run_st7_body(snap, &catalog, &body)?;
        if let Ok(st) = current_mut(snap) {
            st.st7_apply_log.push(label);
        }
    }
    Ok(())
}

/// One linear step. ST.3/ST.4 use chaos bag; ST.5/ST.6 compute.
///
/// Opens ST Player Windows at Commit / Reveal-chain boundaries. While waiting,
/// further [`step`] calls fail with [`SkillTestError::WaitingPlayerWindow`] —
/// host should [`initiation_pool::drive_player_window`] or [`close_player_window`].
pub fn step(snap: &mut Snapshot) -> Result<StStep, SkillTestError> {
    if waiting_player_window(snap) {
        return Err(SkillTestError::WaitingPlayerWindow);
    }
    let step = {
        let st = current(snap)?;
        StStep::parse(&st.st_step).ok_or_else(|| SkillTestError::UnknownStep(st.st_step.clone()))?
    };
    if step == StStep::St8End {
        return Err(SkillTestError::AlreadyEnded);
    }

    match step {
        StStep::St3Reveal => st3_reveal(snap),
        StStep::St4Symbol => st4_symbols(snap),
        StStep::St5Calculate => {
            let (base, chaos) = {
                let st = current(snap)?;
                (st.base_skill, st.chaos_modifier)
            };
            let folded = query_skill_test_value(&snap.data, base);
            let st = current_mut(snap)?;
            st.modified_skill = folded + chaos;
        }
        StStep::St6ResolveResult => {
            let st = current_mut(snap)?;
            if st.auto_fail {
                st.success = Some(false);
                st.fail_by = st.difficulty;
            } else {
                let success = st.modified_skill >= st.difficulty;
                st.success = Some(success);
                st.fail_by = if success {
                    0
                } else {
                    st.difficulty.saturating_sub(st.modified_skill)
                };
            }
        }
        StStep::St8End => {}
        StStep::St7Apply => {
            // FAQ: determine batch, resolve one at a time (inline Seq; ≠ Simultaneous).
            apply_st7_inline(snap)?;
        }
        StStep::St1Begin | StStep::St2Commit => {}
    }

    let next = step.next().expect("St8 guarded above");
    if next == StStep::St8End {
        // Entering ST.8: return revealed (bag/pool).
        snap.data.chaos_bag.return_all_revealed();
    }
    current_mut(snap)?.st_step = next.as_str().into();

    // Player Window boundaries (OQ-04-01): after leaving the step body.
    match step {
        StStep::St2Commit => open_player_window(snap, PW_SKILL_TEST_AFTER_COMMIT)?,
        StStep::St4Symbol => open_player_window(snap, PW_SKILL_TEST_AFTER_REVEAL)?,
        _ => {}
    }

    Ok(next)
}

/// Headless linear ST1…ST8; auto-closes ST Player Windows (no InitiationPool).
///
/// Leaves ended test on stack (caller may pop). Prefer [`run_linear_in_seq`] when
/// ResponseWindow / PlayerWindow fire must run.
pub fn run_linear(snap: &mut Snapshot, req: SkillTestRequest) -> Result<&SkillTest, SkillTestError> {
    begin(snap, req);
    loop {
        let arrived = step(snap)?;
        if waiting_player_window(snap) {
            close_player_window(snap);
        }
        if arrived == StStep::St8End {
            break;
        }
    }
    current(snap)
}

/// Nest [`SKILL_TEST_FLOW`] envelope (WHEN/AFTER ResponseWindow) and drive ST
/// Player Windows via [`initiation_pool::drive_player_window`] at boundaries.
///
/// Each ST.1–ST.8 brick also nests its detachable step envelope
/// ([`st_step_envelope_flow`]) so subscribers can mount e.g.
/// `(seq.skill_test.st_6_determine, AFTER)` without collapsing into the outer
/// `seq.skill_test` AFTER (≈ ST.8).
pub fn run_linear_in_seq(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    req: SkillTestRequest,
) -> Result<(), SkillTestError> {
    let nested = rt.nest(
        snap,
        Trigger::new(SKILL_TEST_FLOW),
        RunOpts::default(),
        |snap, rt| {
            begin(snap, req.clone());
            loop {
                let cur = {
                    let st = current(snap).map_err(|e| {
                        SeqError::Halt(format!("skill_test:{e:?}"))
                    })?;
                    StStep::parse(&st.st_step).ok_or_else(|| {
                        SeqError::Halt(format!("skill_test:UnknownStep({})", st.st_step))
                    })?
                };
                if cur == StStep::St8End {
                    // Empty ST.8 envelope — WHEN/AFTER available for End subscribers.
                    rt.nest(
                        snap,
                        Trigger::new(SKILL_TEST_ST_8_END),
                        RunOpts::default(),
                        |_snap, _rt| Ok(()),
                    )?;
                    break;
                }
                let step_flow = st_step_envelope_flow(cur);
                rt.nest(
                    snap,
                    Trigger::new(step_flow),
                    RunOpts::default(),
                    |snap, rt| {
                        let arrived = step(snap).map_err(|e| match e {
                            SkillTestError::Seq(se) => se,
                            other => SeqError::Halt(format!("skill_test:{other:?}")),
                        })?;
                        if waiting_player_window(snap) {
                            initiation_pool::drive_player_window(snap, rt)?;
                            // Empty registry / closed pulse → drive closes; ensure clear.
                            if waiting_player_window(snap) {
                                close_player_window(snap);
                            }
                        }
                        Ok(arrived)
                    },
                )?;
            }
            Ok(())
        },
    );
    match nested {
        Ok(()) => Ok(()),
        Err(SeqError::Cancelled) => Ok(()),
        Err(e) => Err(SkillTestError::Seq(e)),
    }
}

/// Pop ended current test (no-op if empty).
pub fn pop_ended(snap: &mut Snapshot) -> Option<SkillTest> {
    let ended = snap
        .run
        .skill_tests
        .last()
        .map(|t| t.st_step == StStep::St8End.as_str())
        .unwrap_or(false);
    if ended {
        snap.run.skill_tests.pop()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chaos::{ChaosBag, ChaosToken, SymbolEffect, SymbolTable};
    use crate::initiation_pool::{InitiationCandidate, InitiationEntry, InitiationFireBody};
    use crate::intent::Intent;
    use crate::query::fold_stat_policy;
    use crate::response::{
        AbilityResponseMode, ResponseEntry, ResponseFireBody, ResponseSpec, ResponseWindowOpts,
    };
    use crate::seq::{TimingSlot, SeqRuntime};
    use crate::world::{ModifierPayload, Seat};
    use crate::choice::AutoChoiceMode;
    use std::collections::BTreeMap;

    fn req(base: i32, diff: i32) -> SkillTestRequest {
        SkillTestRequest {
            test_id: "t1".into(),
            investigator_id: "inv1".into(),
            skill: "combat".into(),
            difficulty: diff,
            base_skill: base,
        }
    }

    #[test]
    fn linear_fail_by_without_folds() {
        let mut snap = Snapshot::default();
        let st = run_linear(&mut snap, req(2, 3)).unwrap();
        assert_eq!(st.st_step, "ST_8_END");
        assert_eq!(st.success, Some(false));
        assert_eq!(st.fail_by, 1);
        assert_eq!(st.modified_skill, 2);
    }

    #[test]
    fn linear_success_with_skill_value_fold() {
        let mut snap = Snapshot::default();
        snap.data.constraints.policies.insert(
            "boost".into(),
            fold_stat_policy(
                "boost",
                "src",
                ModifierPayload {
                    stat: STAT_SKILL_VALUE.into(),
                    op: "add".into(),
                    value: 2,
                    ..ModifierPayload::default()
                },
            ),
        );
        let st = run_linear(&mut snap, req(2, 3)).unwrap();
        assert_eq!(st.success, Some(true));
        assert_eq!(st.fail_by, 0);
        assert_eq!(st.modified_skill, 4);
    }

    #[test]
    fn step_order_is_linear_st1_through_st8() {
        let mut snap = Snapshot::default();
        begin(&mut snap, req(5, 3));
        let mut seen = vec!["ST_1_BEGIN".to_string()];
        for _ in 0..7 {
            let s = step(&mut snap).unwrap();
            if waiting_player_window(&snap) {
                close_player_window(&mut snap);
            }
            seen.push(s.as_str().into());
        }
        assert_eq!(
            seen,
            [
                "ST_1_BEGIN",
                "ST_2_COMMIT",
                "ST_3_REVEAL",
                "ST_4_SYMBOL",
                "ST_5_CALCULATE",
                "ST_6_RESOLVE_RESULT",
                "ST_7_APPLY",
                "ST_8_END",
            ]
        );
        assert!(step(&mut snap).is_err());
        let popped = pop_ended(&mut snap).unwrap();
        assert_eq!(popped.success, Some(true));
    }

    #[test]
    fn st2_opens_after_commit_window() {
        let mut snap = Snapshot::default();
        begin(&mut snap, req(2, 3));
        assert_eq!(step(&mut snap).unwrap(), StStep::St2Commit); // ST.1 → ST.2
        assert!(!waiting_player_window(&snap));
        assert_eq!(step(&mut snap).unwrap(), StStep::St3Reveal); // ST.2 → ST.3 + PW
        assert!(waiting_player_window(&snap));
        assert_eq!(pending_player_window(&snap), PW_SKILL_TEST_AFTER_COMMIT);
        assert_eq!(step(&mut snap), Err(SkillTestError::WaitingPlayerWindow));
        close_player_window(&mut snap);
        assert_eq!(step(&mut snap).unwrap(), StStep::St4Symbol);
    }

    #[test]
    fn st4_opens_after_reveal_window_nested_reenter_no_extra_pw() {
        let mut snap = Snapshot::default();
        snap.data.chaos_bag = ChaosBag::with_tokens(vec![
            ChaosToken::symbol("b1", "bless"),
            ChaosToken::numeric("n1", 0),
        ]);
        begin(&mut snap, req(2, 3));
        // ST.1 → ST.2
        step(&mut snap).unwrap();
        // ST.2 → ST.3 + AFTER_COMMIT
        step(&mut snap).unwrap();
        close_player_window(&mut snap);
        // ST.3 → ST.4
        step(&mut snap).unwrap();
        assert!(!waiting_player_window(&snap));
        // ST.4 (bless nests re-reveal) → ST.5 + AFTER_REVEAL — still one PW
        assert_eq!(step(&mut snap).unwrap(), StStep::St5Calculate);
        assert!(waiting_player_window(&snap));
        assert_eq!(pending_player_window(&snap), PW_SKILL_TEST_AFTER_REVEAL);
        close_player_window(&mut snap);
        // Finish
        while step(&mut snap).unwrap() != StStep::St8End {}
        let st = current(&snap).unwrap();
        assert_eq!(st.chaos_modifier, 2);
        assert_eq!(st.success, Some(true));
    }

    #[test]
    fn drive_fires_free_at_after_commit() {
        let mut snap = Snapshot::default();
        snap.data.seats.insert("inv1".into(), Seat::fresh(3));
        snap.data.framework.active_investigator_id = "inv1".into();
        snap.data.framework.lead_investigator_id = "inv1".into();

        let mut rt = SeqRuntime::new();
        rt.player_window_opts.default_join = AbilityResponseMode::AutoJoin;
        let mut cand = InitiationCandidate::free_triggered("st_free", "inv1", "");
        cand.required_window = PW_SKILL_TEST_AFTER_COMMIT.into();
        rt.initiation_registry.insert(InitiationEntry::new(
            cand,
            InitiationFireBody::Intents(vec![Intent::ChronicleRemember {
                key: "st_pw".into(),
                value: "commit".into(),
            }]),
        ));

        begin(&mut snap, req(2, 3));
        step(&mut snap).unwrap(); // → ST.2
        step(&mut snap).unwrap(); // → ST.3 + PW commit
        assert_eq!(pending_player_window(&snap), PW_SKILL_TEST_AFTER_COMMIT);

        let report = initiation_pool::drive_player_window(&mut snap, &mut rt).unwrap();
        assert!(report.closed);
        assert_eq!(report.fired, vec!["st_free".to_string()]);
        assert!(!waiting_player_window(&snap));
        assert_eq!(
            snap.data.facts.chronicle.remembered.get("st_pw").map(String::as_str),
            Some("commit")
        );
        // Framework cursor untouched
        assert!(!snap.run.framework.waiting_player_window);
    }

    #[test]
    fn run_linear_in_seq_opens_response_and_player_windows() {
        let mut snap = Snapshot::default();
        snap.data.seats.insert("inv1".into(), Seat::fresh(3));
        snap.data.framework.active_investigator_id = "inv1".into();
        snap.data.framework.lead_investigator_id = "inv1".into();

        let mut rt = SeqRuntime::new();
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced("st_when", SKILL_TEST_FLOW, TimingSlot::When, ""),
            ResponseFireBody::Trace,
        ));
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::reaction(
                "st_after",
                SKILL_TEST_FLOW,
                TimingSlot::After,
                "inv1",
                "",
            ),
            ResponseFireBody::Trace,
        ));
        rt.player_window_opts.default_join = AbilityResponseMode::AutoJoin;
        let mut cand = InitiationCandidate::free_triggered("reveal_free", "inv1", "");
        cand.required_window = PW_SKILL_TEST_AFTER_REVEAL.into();
        rt.initiation_registry
            .insert(InitiationEntry::trace(cand));

        run_linear_in_seq(&mut snap, &mut rt, req(5, 1)).unwrap();
        assert!(rt.fire_log.iter().any(|id| id == "st_when"));
        assert!(rt.fire_log.iter().any(|id| id == "st_after"));
        assert!(rt.fire_log.iter().any(|id| id == "reveal_free"));
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == SKILL_TEST_FLOW && e.slot == TimingSlot::When));
        let st = pop_ended(&mut snap).unwrap();
        assert_eq!(st.success, Some(true));
        assert!(!st.waiting_player_window);
    }

    #[test]
    fn detachable_st_determine_after_fires() {
        let mut snap = Snapshot::default();
        snap.data.seats.insert("inv1".into(), Seat::fresh(3));
        snap.data.framework.active_investigator_id = "inv1".into();
        snap.data.framework.lead_investigator_id = "inv1".into();

        let mut rt = SeqRuntime::new();
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        // 01579-shaped mount: AFTER on detachable ST.6 envelope, not outer seq.skill_test.
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::reaction(
                "look_what",
                SKILL_TEST_ST_6_DETERMINE,
                TimingSlot::After,
                "inv1",
                "",
            ),
            ResponseFireBody::Trace,
        ));

        run_linear_in_seq(&mut snap, &mut rt, req(5, 1)).unwrap();
        assert!(rt.fire_log.iter().any(|id| id == "look_what"));
        assert!(rt.bus.events.iter().any(|e| {
            e.sequence_id == SKILL_TEST_ST_6_DETERMINE && e.slot == TimingSlot::When
        }));
        assert!(rt.bus.events.iter().any(|e| {
            e.sequence_id == SKILL_TEST_ST_6_DETERMINE && e.slot == TimingSlot::After
        }));
        // Every detachable step envelope emits WHEN+AFTER.
        for flow in SKILL_TEST_STEP_FLOWS {
            assert!(
                rt.bus
                    .events
                    .iter()
                    .any(|e| e.sequence_id == *flow && e.slot == TimingSlot::After),
                "missing AFTER for {flow}"
            );
        }
        let st = pop_ended(&mut snap).unwrap();
        assert_eq!(st.success, Some(true));
    }

    #[test]
    fn st_step_envelope_flow_ids_match_constants() {
        assert_eq!(
            st_step_envelope_flow(StStep::St6ResolveResult),
            SKILL_TEST_ST_6_DETERMINE
        );
        assert_eq!(SKILL_TEST_STEP_FLOWS.len(), 8);
        assert_eq!(SKILL_TEST_STEP_FLOWS[5], "seq.skill_test.st_6_determine");
    }

    #[test]
    fn st3_st4_numeric_modifier_in_st5() {
        let mut snap = Snapshot::default();
        snap.data.chaos_bag = ChaosBag::with_tokens(vec![ChaosToken::numeric("n1", 1)]);
        let st = run_linear(&mut snap, req(2, 3)).unwrap();
        assert_eq!(st.chaos_modifier, 1);
        assert_eq!(st.modified_skill, 3);
        assert_eq!(st.success, Some(true));
        assert!(snap.data.chaos_bag.revealed.is_empty());
        assert_eq!(snap.data.chaos_bag.tokens.len(), 1);
    }

    #[test]
    fn st4_bless_nests_reveal_another() {
        let mut snap = Snapshot::default();
        snap.data.chaos_bag = ChaosBag::with_tokens(vec![
            ChaosToken::symbol("b1", "bless"),
            ChaosToken::numeric("n1", 0),
        ]);
        let st = run_linear(&mut snap, req(2, 3)).unwrap();
        // bless +2, nested numeric 0
        assert_eq!(st.chaos_modifier, 2);
        assert_eq!(st.modified_skill, 4);
        assert_eq!(st.success, Some(true));
        // bless → pool; numeric → bag
        assert_eq!(snap.data.chaos_bag.pool.len(), 1);
        assert_eq!(snap.data.chaos_bag.pool[0].kind, "bless");
        assert_eq!(snap.data.chaos_bag.tokens.len(), 1);
        assert_eq!(snap.data.chaos_bag.tokens[0].kind, "numeric");
    }

    #[test]
    fn st7_inline_order_success_default_then_initiator() {
        use crate::world::{st7_source, St7QueuedResult};
        let mut snap = Snapshot::default();
        begin(&mut snap, req(5, 1));
        // Enqueue out of source order — apply must restack.
        enqueue_st7(
            &mut snap,
            St7QueuedResult {
                source_kind: st7_source::INITIATOR,
                label: "initiator".into(),
                on_success: true,
            },
        );
        enqueue_st7(
            &mut snap,
            St7QueuedResult {
                source_kind: st7_source::TEST_DEFAULT,
                label: "default".into(),
                on_success: true,
            },
        );
        enqueue_st7(
            &mut snap,
            St7QueuedResult {
                source_kind: st7_source::SYMBOL,
                label: "symbol".into(),
                on_success: true,
            },
        );
        enqueue_st7(
            &mut snap,
            St7QueuedResult {
                source_kind: st7_source::TEST_DEFAULT,
                label: "fail_only".into(),
                on_success: false,
            },
        );
        loop {
            let arrived = step(&mut snap).unwrap();
            if waiting_player_window(&snap) {
                close_player_window(&mut snap);
            }
            if arrived == StStep::St8End {
                break;
            }
        }
        let st = current(&snap).unwrap();
        assert_eq!(st.success, Some(true));
        assert_eq!(
            st.st7_apply_log,
            vec![
                "default".to_string(),
                "initiator".to_string(),
                "symbol".to_string()
            ]
        );
    }

    #[test]
    fn st7_applies_eff_and_intents_in_source_order() {
        use crate::world::{st7_source, St7QueuedResult};
        let mut snap = Snapshot::default();
        begin(&mut snap, req(5, 1));
        // INITIATOR before DEFAULT in enqueue; apply must restack DEFAULT → INITIATOR.
        enqueue_st7_with_body(
            &mut snap,
            St7QueuedResult {
                source_kind: st7_source::INITIATOR,
                label: "initiator_eff".into(),
                on_success: true,
            },
            St7FireBody::Eff(Eff::Do(Intent::ChronicleRemember {
                key: "st7_init".into(),
                value: "ok".into(),
            })),
        );
        enqueue_st7_with_body(
            &mut snap,
            St7QueuedResult {
                source_kind: st7_source::TEST_DEFAULT,
                label: "default_intents".into(),
                on_success: true,
            },
            St7FireBody::Intents(vec![Intent::ChronicleRemember {
                key: "st7_default".into(),
                value: "ok".into(),
            }]),
        );
        loop {
            let arrived = step(&mut snap).unwrap();
            if waiting_player_window(&snap) {
                close_player_window(&mut snap);
            }
            if arrived == StStep::St8End {
                break;
            }
        }
        let st = current(&snap).unwrap();
        assert_eq!(st.success, Some(true));
        assert_eq!(
            st.st7_apply_log,
            vec!["default_intents".to_string(), "initiator_eff".to_string()]
        );
        // DEFAULT settled before INITIATOR — both CREATED writes landed.
        assert_eq!(
            snap.data.facts.chronicle.remembered.get("st7_default").map(String::as_str),
            Some("ok")
        );
        assert_eq!(
            snap.data.facts.chronicle.remembered.get("st7_init").map(String::as_str),
            Some("ok")
        );
    }

    #[test]
    fn st4_table_skull_and_autofail() {
        let mut snap = Snapshot::default();
        let mut by_kind = BTreeMap::new();
        by_kind.insert(
            "skull".into(),
            SymbolEffect {
                modifier: -1,
                ..SymbolEffect::default()
            },
        );
        snap.data.symbol_table = SymbolTable { by_kind };
        snap.data.chaos_bag = ChaosBag::with_tokens(vec![ChaosToken::symbol("sk", "skull")]);
        let st = run_linear(&mut snap, req(3, 3)).unwrap();
        assert_eq!(st.chaos_modifier, -1);
        assert_eq!(st.modified_skill, 2);
        assert_eq!(st.success, Some(false));

        let mut snap2 = Snapshot::default();
        snap2.data.chaos_bag = ChaosBag::with_tokens(vec![ChaosToken::symbol("af", "autofail")]);
        let st2 = run_linear(&mut snap2, req(5, 1)).unwrap();
        assert!(st2.auto_fail);
        assert_eq!(st2.success, Some(false));
    }
}
