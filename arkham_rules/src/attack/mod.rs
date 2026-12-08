//! Enemy attack kernel + Initiation AOO nest (23 #2 · 43 INIT_2B).
//!
//! AOO is an **initiation brick**, not a free-floating mount: after paying costs
//! that provoke AOO, nest `perform_attack` per ready engaged enemy unless
//! `SkipAoo` Divert applies.
//!
//! Retaliate / Alert are **keyword mounts** fired from the skill-test brick
//! (post ST.7 / pre ST.8) via [`crate::mount::fire_post_st7_fail`] — presence of
//! the mount is the gate; do not re-read keyword strings at fire time.
//!
//! **Attack target** (prefs): investigator→enemy settle [`settle_attack_target`]
//! — Aloof GuardIntent Restrict when unengaged. Fight 无目标轴；敌人
//! [`perform_attack`]（阶段/AOO/反击/警戒）不是 Aloof「cannot attack」目标禁令。
//!
//! **Damage/horror path:** multi-candidate / dual affliction / explicit legs use
//! AmountPlan Assign via [`crate::damage::deal_assignable_bundle`] (thin overdue
//! default; **no PI UI**). Single-candidate damage-only (or horror-only) may
//! DETERMINED short-cut — engine-equivalent to **already Assigned**.
//!
//! **分配候选**（Grimoire）：调查员 + 其控制且可承伤/承恐的 play_area 卡
//! （[`crate::damage::assign_candidates`]；有 health/sanity 且 remaining > 0）。

use crate::action::read_skip_aoo;
use crate::characteristic::DefinitionTable;
use crate::damage::{
    assign_candidates, deal, deal_assignable_bundle, Affliction, DamageError, DealAssignOpts,
    DEAL_ASSIGNABLE_FLOW,
};
use crate::restriction::forbids_attack_target;
use crate::seq::{RunOpts, SeqError, SeqRuntime, TimingSlot, Trigger};
use crate::world::{CardType, RelationBody, Snapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackKind {
    Opportunity,
    EnemyPhase,
    Retaliate,
    Alert,
}

#[derive(Clone, Debug)]
pub struct AttackSpec {
    pub enemy_id: String,
    pub investigator_id: String,
    pub kind: AttackKind,
    /// Thin: printed enemy damage (caller supplies).
    pub damage: i32,
    /// Thin: printed enemy horror (caller supplies). Grimoire: attack deals both.
    pub horror: i32,
    /// Damage Assign candidates (investigator + controllable cards). Empty → auto
    /// [`assign_candidates`] for Damage.
    pub candidate_ids: Vec<String>,
    /// Horror Assign candidates. Empty → auto [`assign_candidates`] for Horror.
    pub horror_candidate_ids: Vec<String>,
    /// Explicit damage Assign legs; empty → thin overdue default (all on primary).
    /// **No PI UI** this cut.
    pub assign_parts: Vec<(String, i32)>,
    /// Explicit horror Assign legs; empty → thin overdue default.
    pub horror_assign_parts: Vec<(String, i32)>,
}

impl AttackSpec {
    /// Thin constructor: auto assign candidates + overdue Assign default; horror 0.
    pub fn thin(
        enemy_id: impl Into<String>,
        investigator_id: impl Into<String>,
        kind: AttackKind,
        damage: i32,
    ) -> Self {
        Self::thin_dh(enemy_id, investigator_id, kind, damage, 0)
    }

    /// Thin constructor with both damage and horror amounts.
    pub fn thin_dh(
        enemy_id: impl Into<String>,
        investigator_id: impl Into<String>,
        kind: AttackKind,
        damage: i32,
        horror: i32,
    ) -> Self {
        Self {
            enemy_id: enemy_id.into(),
            investigator_id: investigator_id.into(),
            kind,
            damage,
            horror,
            candidate_ids: Vec::new(),
            horror_candidate_ids: Vec::new(),
            assign_parts: Vec::new(),
            horror_assign_parts: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttackReport {
    pub attacked: bool,
    pub damage_dealt: i32,
    pub horror_dealt: i32,
    pub kind: Option<AttackKind>,
    /// `true` when damage/horror went through AmountPlan ASSIGN (`deal_assignable_bundle`).
    pub used_assign: bool,
    /// Primary damage tokens at will-take WHEN (Assign 后 · Apply 前); `None` on
    /// DETERMINED short-cut.
    pub primary_tokens_at_will_take: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttackError {
    Damage(DamageError),
    Seq(SeqError),
    MissingEnemy(String),
    MissingInvestigator(String),
    /// Unengaged aloof (etc.) — enemy may not be an Attack **target**.
    ForbiddenAttackTarget { enemy_id: String },
}

/// Investigator Attack settle vs enemy **target** (Fight-derived Attack, etc.).
///
/// Hard gate: [`forbids_attack_target`] ← Attack GuardIntent / `legal`.
/// Validation-only body (damage lands elsewhere); Eligibility dry-runs this.
pub fn settle_attack_target(
    snap: Snapshot,
    enemy_id: &str,
) -> Result<(Snapshot, AttackReport), AttackError> {
    if !snap.data.board.cards.contains_key(enemy_id) {
        return Err(AttackError::MissingEnemy(enemy_id.into()));
    }
    if forbids_attack_target(&snap, enemy_id) {
        return Err(AttackError::ForbiddenAttackTarget {
            enemy_id: enemy_id.into(),
        });
    }
    Ok((
        snap,
        AttackReport {
            attacked: true,
            ..AttackReport::default()
        },
    ))
}

/// Enemy→investigator attack: AmountPlan DETERMINED short-cut **or** ASSIGN
/// via [`deal_assignable_bundle`].
///
/// Does **not** apply Aloof Attack-target Guard (that gates [`settle_attack_target`]).
///
/// | Situation | Path |
/// |---|---|
/// | single affliction, single primary, empty parts | [`deal`] DETERMINED ≡ already Assigned |
/// | multi-candidate, dual damage+horror, or explicit parts | [`deal_assignable_bundle`] → 将承 → Apply |
///
/// Thin overdue Assign (empty parts) puts the full pool on the investigator.
/// **No PI UI.**
pub fn perform_attack(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    spec: &AttackSpec,
) -> Result<AttackReport, AttackError> {
    if !snap.data.board.cards.contains_key(&spec.enemy_id) {
        return Err(AttackError::MissingEnemy(spec.enemy_id.clone()));
    }
    if !snap.data.board.cards.contains_key(&spec.investigator_id)
        && !snap.data.seats.contains_key(&spec.investigator_id)
    {
        return Err(AttackError::MissingInvestigator(spec.investigator_id.clone()));
    }
    let damage = spec.damage.max(0);
    let horror = spec.horror.max(0);
    if damage <= 0 && horror <= 0 {
        return Ok(AttackReport {
            attacked: true,
            kind: Some(spec.kind),
            ..AttackReport::default()
        });
    }

    let dmg_candidates = if spec.candidate_ids.is_empty() {
        assign_candidates(snap, defs, &spec.investigator_id, Affliction::Damage)
    } else {
        spec.candidate_ids.clone()
    };
    let hor_candidates = if spec.horror_candidate_ids.is_empty() {
        assign_candidates(snap, defs, &spec.investigator_id, Affliction::Horror)
    } else {
        spec.horror_candidate_ids.clone()
    };

    let dmg_needs_assign = damage > 0
        && (dmg_candidates.len() > 1 || !spec.assign_parts.is_empty());
    let hor_needs_assign = horror > 0
        && (hor_candidates.len() > 1 || !spec.horror_assign_parts.is_empty());
    // Dual affliction → one assignable flow (simultaneous Apply); design 07 §4.
    let use_assign = dmg_needs_assign || hor_needs_assign || (damage > 0 && horror > 0);

    if !use_assign {
        let mut dealt_damage = 0;
        let mut dealt_horror = 0;
        if damage > 0 {
            let (next, deal_rep) = deal(
                snap.clone(),
                &spec.investigator_id,
                Affliction::Damage,
                damage,
            )
            .map_err(AttackError::Damage)?;
            *snap = next;
            dealt_damage = deal_rep.dealt_damage;
        }
        if horror > 0 {
            let (next, deal_rep) = deal(
                snap.clone(),
                &spec.investigator_id,
                Affliction::Horror,
                horror,
            )
            .map_err(AttackError::Damage)?;
            *snap = next;
            dealt_horror = deal_rep.dealt_horror;
        }
        return Ok(AttackReport {
            attacked: true,
            damage_dealt: dealt_damage,
            horror_dealt: dealt_horror,
            kind: Some(spec.kind),
            used_assign: false,
            primary_tokens_at_will_take: None,
        });
    }

    let deal_rep = deal_assignable_bundle(
        snap,
        rt,
        Some(defs),
        &spec.investigator_id,
        damage,
        horror,
        dmg_candidates,
        hor_candidates,
        &spec.assign_parts,
        &spec.horror_assign_parts,
        DealAssignOpts::ordinary(),
    )
    .map_err(AttackError::Damage)?;
    Ok(AttackReport {
        attacked: true,
        damage_dealt: deal_rep.dealt_damage,
        horror_dealt: deal_rep.dealt_horror,
        kind: Some(spec.kind),
        used_assign: true,
        primary_tokens_at_will_take: deal_rep.primary_tokens_at_will_take,
    })
}

/// Ready (unexhausted) enemies engaged with `investigator_id` that may Attack.
pub fn ready_engaged_enemies(snap: &Snapshot, investigator_id: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for r in snap.data.facts.relations.values() {
        match &r.body {
            RelationBody::Engagement {
                enemy_id,
                investigator_id: inv,
            } if inv == investigator_id => {
                let Some(enemy) = snap.data.board.cards.get(enemy_id) else {
                    continue;
                };
                if enemy.card_type != CardType::Enemy || enemy.exhausted {
                    continue;
                }
                ids.push(enemy_id.clone());
            }
            RelationBody::Engagement { .. } | RelationBody::HiddenAsIfBearer { .. } => {}
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AooReport {
    pub checked: bool,
    pub skipped_divert: bool,
    pub attacks: Vec<AttackReport>,
}

/// INIT_2B: after provoke-AOO cost paid — nest opportunity attacks (or SkipAoo).
/// `damage_of` / `horror_of` supply thin printed enemy damage/horror.
pub fn resolve_aoo(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    investigator_id: &str,
    damage_of: &dyn Fn(&str) -> i32,
    horror_of: &dyn Fn(&str) -> i32,
) -> Result<AooReport, AttackError> {
    let mut report = AooReport {
        checked: true,
        ..AooReport::default()
    };
    if read_skip_aoo(snap, investigator_id) {
        report.skipped_divert = true;
        return Ok(report);
    }
    let enemies = ready_engaged_enemies(snap, investigator_id);
    for enemy_id in enemies {
        let dmg = damage_of(&enemy_id);
        let hor = horror_of(&enemy_id);
        let inv = investigator_id.to_string();
        let eid = enemy_id.clone();
        let nested = rt.nest(
            snap,
            Trigger::new("seq.attack.opportunity"),
            RunOpts::default(),
            |snap, rt| {
                perform_attack(
                    snap,
                    rt,
                    defs,
                    &AttackSpec::thin_dh(
                        eid.clone(),
                        inv.clone(),
                        AttackKind::Opportunity,
                        dmg,
                        hor,
                    ),
                )
                .map_err(|e| SeqError::Halt(format!("aoo:{e:?}")))
            },
        );
        match nested {
            Ok(rep) => report.attacks.push(rep),
            Err(SeqError::Cancelled) => {}
            Err(e) => return Err(AttackError::Seq(e)),
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::intent::{commit, engagement_relation, Intent};
    use crate::response::{
        AbilityResponseMode, ResponseEntry, ResponseFireBody, ResponseSpec, ResponseWindowOpts,
    };
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn snap_engaged() -> Snapshot {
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
        let mut regions = BTreeMap::new();
        regions.insert(
            "threat".into(),
            Region {
                id: "threat".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["E1".into()],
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
        let rel = engagement_relation("eng1", "E1", "E1", "inv1");
        commit(snap, &[Intent::FactInsert { relation: rel }])
            .unwrap()
            .0
    }

    fn defs_with_asset(health: i32, sanity: i32) -> DefinitionTable {
        let mut defs = DefinitionTable::default();
        defs.insert(
            "asset1",
            PrintedProfile {
                health,
                sanity,
                ..PrintedProfile::default()
            },
        );
        defs
    }

    fn snap_engaged_with_asset() -> Snapshot {
        let mut snap = snap_engaged();
        snap.data.board.cards.insert(
            "asset1".into(),
            Card {
                id: "asset1".into(),
                definition_id: "asset1".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "play".into(),
            Region {
                id: "play".into(),
                place: "play_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["asset1".into()],
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "tok_asset".into(),
            Region {
                id: "tok_asset".into(),
                place: "tokens".into(),
                host_card_id: "asset1".into(),
                ..Region::default()
            },
        );
        snap
    }

    #[test]
    fn aoo_nests_opportunity_damage() {
        let mut snap = snap_engaged();
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let rep = resolve_aoo(&mut snap, &mut rt, &defs, "inv1", &|_| 2, &|_| 0).unwrap();
        assert!(rep.checked);
        assert_eq!(rep.attacks.len(), 1);
        assert_eq!(rep.attacks[0].damage_dealt, 2);
        assert!(!rep.attacks[0].used_assign, "single target → DETERMINED");
        assert_eq!(snap.token_on_card("inv1", "damage"), 2);
        assert!(rt.stack.is_empty());
    }

    #[test]
    fn settle_attack_target_forbids_aloof_unengaged() {
        use crate::restriction::register_aloof;

        let mut cards = BTreeMap::new();
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                definition_id: "inv1".into(),
                card_type: CardType::Investigator,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "E1".into(),
            Card {
                id: "E1".into(),
                definition_id: "E1".into(),
                card_type: CardType::Enemy,
                face: Face::A,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "tok".into(),
            Region {
                id: "tok".into(),
                place: "tokens".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats.insert("inv1".into(), Seat::fresh(3));
        let snap = register_aloof(snap, "E1", "aloof:E1", "E1").unwrap();
        let err = settle_attack_target(snap.clone(), "E1").unwrap_err();
        assert!(matches!(
            err,
            AttackError::ForbiddenAttackTarget { enemy_id } if enemy_id == "E1"
        ));
        // Enemy perform_attack is not the Aloof Attack-target gate.
        let mut snap = snap;
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let rep = perform_attack(
            &mut snap,
            &mut rt,
            &defs,
            &AttackSpec::thin("E1", "inv1", AttackKind::Alert, 1),
        )
        .unwrap();
        assert!(rep.attacked);
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
    }

    #[test]
    fn settle_attack_target_allows_engaged_aloof() {
        use crate::restriction::register_aloof;

        let mut snap = snap_engaged();
        snap = register_aloof(snap, "E1", "aloof:E1", "E1").unwrap();
        let (_out, rep) = settle_attack_target(snap, "E1").unwrap();
        assert!(rep.attacked);
    }

    #[test]
    fn single_target_determined_equiv_assign() {
        let mut snap = snap_engaged();
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let rep = perform_attack(
            &mut snap,
            &mut rt,
            &defs,
            &AttackSpec::thin("E1", "inv1", AttackKind::EnemyPhase, 3),
        )
        .unwrap();
        assert!(rep.attacked);
        assert!(!rep.used_assign);
        assert_eq!(rep.primary_tokens_at_will_take, None);
        assert_eq!(rep.damage_dealt, 3);
        assert_eq!(snap.token_on_card("inv1", "damage"), 3);
    }

    #[test]
    fn asset_without_health_not_damage_candidate() {
        let snap = snap_engaged_with_asset();
        let defs = defs_with_asset(0, 3); // sanity only — cannot take damage
        let cands = assign_candidates(&snap, &defs, "inv1", Affliction::Damage);
        assert_eq!(cands, vec!["inv1".to_string()]);
        let hor = assign_candidates(&snap, &defs, "inv1", Affliction::Horror);
        assert_eq!(hor, vec!["inv1".to_string(), "asset1".to_string()]);
    }

    #[test]
    fn multi_candidate_uses_assign_thin_default() {
        let mut snap = snap_engaged_with_asset();
        let mut rt = SeqRuntime::new();
        let defs = defs_with_asset(3, 0);
        let cands = assign_candidates(&snap, &defs, "inv1", Affliction::Damage);
        assert_eq!(cands, vec!["inv1".to_string(), "asset1".to_string()]);

        let rep = perform_attack(
            &mut snap,
            &mut rt,
            &defs,
            &AttackSpec::thin("E1", "inv1", AttackKind::EnemyPhase, 3),
        )
        .unwrap();
        assert!(rep.used_assign);
        assert_eq!(rep.damage_dealt, 3);
        assert_eq!(rep.primary_tokens_at_will_take, Some(0));
        // Thin overdue default → all on primary investigator.
        assert_eq!(snap.token_on_card("inv1", "damage"), 3);
        assert_eq!(snap.token_on_card("asset1", "damage"), 0);
    }

    #[test]
    fn asset_at_full_damage_excluded_from_candidates() {
        let mut snap = snap_engaged_with_asset();
        snap.data
            .board
            .regions
            .get_mut("tok_asset")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 2);
        let defs = defs_with_asset(2, 0);
        let cands = assign_candidates(&snap, &defs, "inv1", Affliction::Damage);
        assert_eq!(
            cands,
            vec!["inv1".to_string()],
            "remaining health 0 → not a damage assign candidate"
        );
    }

    #[test]
    fn multi_candidate_explicit_legs_and_will_take() {
        let mut snap = snap_engaged_with_asset();
        let mut rt = SeqRuntime::new();
        let defs = defs_with_asset(3, 0);
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: crate::choice::AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced(
                "will_take",
                DEAL_ASSIGNABLE_FLOW,
                TimingSlot::When,
                "src_will",
            ),
            ResponseFireBody::RememberTokenCount {
                subject_id: "inv1".into(),
                token_type: "damage".into(),
                key: "attack_when_saw".into(),
            },
        ));
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced(
                "after_take",
                DEAL_ASSIGNABLE_FLOW,
                TimingSlot::After,
                "src_after",
            ),
            ResponseFireBody::RememberTokenCount {
                subject_id: "inv1".into(),
                token_type: "damage".into(),
                key: "attack_after_saw".into(),
            },
        ));

        let rep = perform_attack(
            &mut snap,
            &mut rt,
            &defs,
            &AttackSpec {
                enemy_id: "E1".into(),
                investigator_id: "inv1".into(),
                kind: AttackKind::Retaliate,
                damage: 3,
                horror: 0,
                candidate_ids: vec!["inv1".into(), "asset1".into()],
                horror_candidate_ids: Vec::new(),
                assign_parts: vec![("inv1".into(), 1), ("asset1".into(), 2)],
                horror_assign_parts: Vec::new(),
            },
        )
        .unwrap();

        assert!(rep.used_assign);
        assert_eq!(rep.damage_dealt, 3);
        assert_eq!(rep.primary_tokens_at_will_take, Some(0));
        assert_eq!(
            snap.data
                .facts
                .chronicle
                .remembered
                .get("attack_when_saw")
                .map(String::as_str),
            Some("0"),
            "will-take WHEN before Apply"
        );
        assert_eq!(
            snap.data
                .facts
                .chronicle
                .remembered
                .get("attack_after_saw")
                .map(String::as_str),
            Some("1"),
            "AFTER is post-Apply on primary leg"
        );
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
        assert_eq!(snap.token_on_card("asset1", "damage"), 2);

        let wi = rt
            .fire_log
            .iter()
            .position(|id| id == "will_take")
            .expect("WHEN");
        let ai = rt
            .fire_log
            .iter()
            .position(|id| id == "after_take")
            .expect("AFTER");
        assert!(wi < ai);
    }

    #[test]
    fn explicit_leg_over_cap_errors() {
        let mut snap = snap_engaged_with_asset();
        let mut rt = SeqRuntime::new();
        let defs = defs_with_asset(1, 0); // only 1 remaining
        let err = perform_attack(
            &mut snap,
            &mut rt,
            &defs,
            &AttackSpec {
                enemy_id: "E1".into(),
                investigator_id: "inv1".into(),
                kind: AttackKind::EnemyPhase,
                damage: 3,
                horror: 0,
                candidate_ids: vec!["inv1".into(), "asset1".into()],
                horror_candidate_ids: Vec::new(),
                assign_parts: vec![("inv1".into(), 1), ("asset1".into(), 2)],
                horror_assign_parts: Vec::new(),
            },
        )
        .unwrap_err();
        assert!(matches!(
            err,
            AttackError::Damage(DamageError::AssignCapExceeded { remaining: 1, .. })
        ));
    }

    #[test]
    fn attack_horror_leg_with_sanity_asset() {
        let mut snap = snap_engaged_with_asset();
        let mut rt = SeqRuntime::new();
        let defs = defs_with_asset(0, 2);
        let rep = perform_attack(
            &mut snap,
            &mut rt,
            &defs,
            &AttackSpec {
                enemy_id: "E1".into(),
                investigator_id: "inv1".into(),
                kind: AttackKind::EnemyPhase,
                damage: 0,
                horror: 2,
                candidate_ids: Vec::new(),
                horror_candidate_ids: Vec::new(),
                assign_parts: Vec::new(),
                horror_assign_parts: vec![("inv1".into(), 1), ("asset1".into(), 1)],
            },
        )
        .unwrap();
        assert!(rep.used_assign);
        assert_eq!(rep.horror_dealt, 2);
        assert_eq!(snap.token_on_card("inv1", "horror"), 1);
        assert_eq!(snap.token_on_card("asset1", "horror"), 1);
    }

    #[test]
    fn attack_damage_and_horror_simultaneous_assign() {
        let mut snap = snap_engaged_with_asset();
        let mut rt = SeqRuntime::new();
        let defs = defs_with_asset(2, 2);
        let rep = perform_attack(
            &mut snap,
            &mut rt,
            &defs,
            &AttackSpec::thin_dh("E1", "inv1", AttackKind::EnemyPhase, 1, 1),
        )
        .unwrap();
        assert!(rep.used_assign, "dual affliction → one assignable flow");
        assert_eq!(rep.damage_dealt, 1);
        assert_eq!(rep.horror_dealt, 1);
        // Thin default → both on investigator.
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
        assert_eq!(snap.token_on_card("inv1", "horror"), 1);
    }

    #[test]
    fn aoo_with_damage_candidate_asset_uses_assign() {
        let mut snap = snap_engaged_with_asset();
        let mut rt = SeqRuntime::new();
        let defs = defs_with_asset(3, 0);
        let rep = resolve_aoo(&mut snap, &mut rt, &defs, "inv1", &|_| 2, &|_| 0).unwrap();
        assert_eq!(rep.attacks.len(), 1);
        assert!(rep.attacks[0].used_assign);
        assert_eq!(rep.attacks[0].damage_dealt, 2);
        assert_eq!(snap.token_on_card("inv1", "damage"), 2);
    }
}
