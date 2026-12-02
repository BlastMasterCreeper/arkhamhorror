//! Skill-test spine ST.1–ST.8 (AHLP-26 P0/P4 · design/04 · prefs).
//!
//! Run zipper on [`crate::world::SkillTest`]. ST.3 reveals from [`crate::chaos`];
//! ST.4 is a **framework step** that **nests** symbol abilities — Reveal another
//! re-enters ST.3 under that nest (no ST.3↔ST.4 while).
//!
//! Prefs 60406：只提前**首次** ST.3；ST.4 仍在 Commit 后作框架步（Divert 日程后置）。

use crate::attack::{self, AttackError, PostSt7Report};
use crate::chaos::{apply_symbol_ability, ChaosError};
use crate::characteristic::{BlankTable, DefinitionTable};
use crate::initiation::{query_skill_test_value, STAT_SKILL_VALUE};
use crate::seq::SeqRuntime;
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
    /// Fight/Evade target; empty skips Retaliate/Alert.
    pub target_enemy_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SkillTestError {
    EmptyStack,
    AlreadyEnded,
    UnknownStep(String),
    Chaos(ChaosError),
    Attack(AttackError),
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
        target_enemy_id: req.target_enemy_id,
    });
}

/// Optional post-ST.7 keyword nest (Retaliate / Alert).
pub struct PostSt7Hook<'a> {
    pub rt: &'a mut SeqRuntime,
    pub defs: &'a DefinitionTable,
    pub blanks: Option<&'a BlankTable>,
    pub damage_of: &'a dyn Fn(&str) -> i32,
}

/// One linear step. ST.3/ST.4 use chaos bag; ST.5/ST.6 compute.
/// After ST.7 Apply and **before** ST.8 token return, optionally nest Retaliate/Alert.
pub fn step(snap: &mut Snapshot) -> Result<StStep, SkillTestError> {
    step_inner(snap, None).map(|(s, _)| s)
}

pub fn step_with_post_st7(
    snap: &mut Snapshot,
    hook: &mut PostSt7Hook<'_>,
) -> Result<(StStep, Option<PostSt7Report>), SkillTestError> {
    step_inner(snap, Some(hook))
}

fn step_inner(
    snap: &mut Snapshot,
    mut hook: Option<&mut PostSt7Hook<'_>>,
) -> Result<(StStep, Option<PostSt7Report>), SkillTestError> {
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
            // ST.7 plan Composition later; Retaliate/Alert nest below (post apply).
        }
        StStep::St1Begin | StStep::St2Commit => {}
    }

    let mut post_rep = None;
    if step == StStep::St7Apply {
        if let Some(h) = hook.as_mut() {
            let (enemy_id, inv_id, skill, success) = {
                let st = current(snap)?;
                (
                    st.target_enemy_id.clone(),
                    st.investigator_id.clone(),
                    st.skill.clone(),
                    st.success.unwrap_or(true),
                )
            };
            if !enemy_id.is_empty() {
                post_rep = Some(
                    attack::resolve_post_st7(
                        snap,
                        h.rt,
                        &enemy_id,
                        &inv_id,
                        &skill,
                        success,
                        h.defs,
                        h.blanks,
                        h.damage_of,
                    )
                    .map_err(SkillTestError::Attack)?,
                );
            }
        }
    }

    let next = step.next().expect("St8 guarded above");
    if next == StStep::St8End {
        // Entering ST.8: return revealed (bag/pool).
        snap.data.chaos_bag.return_all_revealed();
    }
    current_mut(snap)?.st_step = next.as_str().into();
    Ok((next, post_rep))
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

/// Linear ST1…ST8 with post-ST.7 Retaliate/Alert nest when `target_enemy_id` set.
pub fn run_linear_with_post_st7(
    snap: &mut Snapshot,
    req: SkillTestRequest,
    hook: &mut PostSt7Hook<'_>,
) -> Result<(SkillTest, Option<PostSt7Report>), SkillTestError> {
    begin(snap, req);
    let mut last_post = None;
    loop {
        let (arrived, post) = step_with_post_st7(snap, hook)?;
        if post.is_some() {
            last_post = post;
        }
        if arrived == StStep::St8End {
            break;
        }
    }
    Ok((current(snap)?.clone(), last_post))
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
    use crate::query::fold_stat_policy;
    use crate::world::ModifierPayload;
    use std::collections::BTreeMap;

    fn req(base: i32, diff: i32) -> SkillTestRequest {
        SkillTestRequest {
            test_id: "t1".into(),
            investigator_id: "inv1".into(),
            skill: "combat".into(),
            difficulty: diff,
            base_skill: base,
            target_enemy_id: String::new(),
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
    fn post_st7_hook_fires_retaliate_on_fail() {
        use crate::attack::AttackKind;
        use crate::characteristic::{DefinitionTable, PrintedProfile};
        use crate::world::{Board, Card, CardType, Face, Region, Seat};
        use std::collections::BTreeMap;

        let mut cards = BTreeMap::new();
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                definition_id: "inv1".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        cards.insert(
            "E1".into(),
            Card {
                id: "E1".into(),
                definition_id: "E1".into(),
                card_type: CardType::Enemy,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        cards.insert(
            "L1".into(),
            Card {
                id: "L1".into(),
                definition_id: "L1".into(),
                card_type: CardType::Location,
                owner_id: "scenario".into(),
                controller_id: "scenario".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "on_L1".into(),
            Region {
                id: "on_L1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into(), "E1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "tok".into(),
            Region {
                id: "tok".into(),
                place: "tokens".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;

        let mut defs = DefinitionTable::default();
        let mut keywords = std::collections::BTreeSet::new();
        keywords.insert("retaliate".into());
        defs.insert(
            "E1",
            PrintedProfile {
                keywords,
                ..PrintedProfile::default()
            },
        );
        let mut rt = SeqRuntime::new();
        let mut hook = PostSt7Hook {
            rt: &mut rt,
            defs: &defs,
            blanks: None,
            damage_of: &|_| 2,
        };
        let mut req = req(0, 5); // auto-failish: base 0 vs 5
        req.target_enemy_id = "E1".into();
        let (st, post) = run_linear_with_post_st7(&mut snap, req, &mut hook).unwrap();
        assert_eq!(st.success, Some(false));
        let post = post.expect("post_st7 report");
        assert!(post.triggered);
        assert_eq!(post.kind, Some(AttackKind::Retaliate));
        assert_eq!(snap.token_on_card("inv1", "damage"), 2);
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
