//! Skill-test spine ST.1–ST.8 (AHLP-26 P0 · design/04 · prefs).
//!
//! Run zipper only: advances [`crate::world::SkillTest`] on `Snapshot.run`.
//! No chaos bag, commit PI, nested tests, or ST.7 Composition this cut.
//!
//! ST.5 folds untyped [`STAT_SKILL_VALUE`] onto `base_skill` (typed investigator
//! skill must already be folded into `base_skill` by the caller — prefs).
//! Default schedule is linear ST1…ST8.
//! Prefs 60406：只提前**首次** ST.3；ST.4 仍在 Commit 后作框架步，其内符号能力 nest
//! （Reveal another = 再入 ST.3，禁止把 ST.3↔ST.4 写成同帧 while）。

use crate::initiation::{query_skill_test_value, STAT_SKILL_VALUE};
use crate::world::{SkillTest, Snapshot};

pub use crate::initiation::STAT_SKILL_VALUE as SKILL_VALUE_STAT;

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

/// Push a new test at ST.1. Does not pop prior tests (nest later).
pub fn begin(snap: &mut Snapshot, req: SkillTestRequest) {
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
    });
}

/// One linear step. ST.5/ST.6 compute; others are stubs this cut.
pub fn step(snap: &mut Snapshot) -> Result<StStep, SkillTestError> {
    let step = {
        let st = current(snap)?;
        StStep::parse(&st.st_step).ok_or_else(|| SkillTestError::UnknownStep(st.st_step.clone()))?
    };
    if step == StStep::St8End {
        return Err(SkillTestError::AlreadyEnded);
    }

    match step {
        StStep::St5Calculate => {
            let (base, difficulty) = {
                let st = current(snap)?;
                (st.base_skill, st.difficulty)
            };
            let modified = query_skill_test_value(&snap.data, base);
            let st = current_mut(snap)?;
            st.modified_skill = modified;
            // Keep difficulty on the row; comparison at ST.6.
            let _ = difficulty;
        }
        StStep::St6ResolveResult => {
            let st = current_mut(snap)?;
            let success = st.modified_skill >= st.difficulty;
            st.success = Some(success);
            st.fail_by = if success {
                0
            } else {
                st.difficulty.saturating_sub(st.modified_skill)
            };
        }
        // ST.2 commit / ST.3 reveal / ST.7 apply: empty stubs.
        // ST.4: framework step stub — symbol abilities nest when chaos bag lands (P4).
        StStep::St1Begin
        | StStep::St2Commit
        | StStep::St3Reveal
        | StStep::St4Symbol
        | StStep::St7Apply
        | StStep::St8End => {}
    }

    let next = step.next().expect("St8 guarded above");
    current_mut(snap)?.st_step = next.as_str().into();
    Ok(next)
}

/// Run linear ST1…ST8; leaves ended test on stack (caller may pop).
pub fn run_linear(snap: &mut Snapshot, req: SkillTestRequest) -> Result<&SkillTest, SkillTestError> {
    begin(snap, req);
    loop {
        let arrived = step(snap)?;
        if arrived == StStep::St8End {
            break;
        }
    }
    current(snap)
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
    use crate::query::fold_stat_policy;
    use crate::world::ModifierPayload;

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
}
