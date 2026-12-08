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

use crate::action::read_skip_aoo;
use crate::damage::{deal, Affliction, DamageError};
use crate::restriction::forbids_attack_target;
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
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
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttackReport {
    pub attacked: bool,
    pub damage_dealt: i32,
    pub kind: Option<AttackKind>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttackError {
    Damage(DamageError),
    Seq(SeqError),
    MissingEnemy(String),
    MissingInvestigator(String),
    /// Unengaged aloof (etc.) — enemy may not be an Attack **target**.
    ForbiddenAttackTarget {
        enemy_id: String,
    },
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
            damage_dealt: 0,
            kind: None,
        },
    ))
}

/// Thin enemy→investigator attack body: deal DETERMINED damage to investigator tokens.
///
/// Does **not** apply Aloof Attack-target Guard (that gates [`settle_attack_target`]).
/// Uses [`crate::damage::deal`] short-cut (DETERMINED ≡ already Assigned; no Assign
/// PI / will-take emit). Wiring AmountPlan ASSIGN into the attack main path is P2-2.
pub fn perform_attack(
    snap: Snapshot,
    spec: &AttackSpec,
) -> Result<(Snapshot, AttackReport), AttackError> {
    if !snap.data.board.cards.contains_key(&spec.enemy_id) {
        return Err(AttackError::MissingEnemy(spec.enemy_id.clone()));
    }
    if !snap.data.board.cards.contains_key(&spec.investigator_id)
        && !snap.data.seats.contains_key(&spec.investigator_id)
    {
        return Err(AttackError::MissingInvestigator(spec.investigator_id.clone()));
    }
    if spec.damage <= 0 {
        return Ok((
            snap,
            AttackReport {
                attacked: true,
                damage_dealt: 0,
                kind: Some(spec.kind),
            },
        ));
    }
    let (snap, deal_rep) = deal(
        snap,
        &spec.investigator_id,
        Affliction::Damage,
        spec.damage,
    )
    .map_err(AttackError::Damage)?;
    Ok((
        snap,
        AttackReport {
            attacked: true,
            damage_dealt: deal_rep.dealt,
            kind: Some(spec.kind),
        },
    ))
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
/// `damage_of(enemy_id)` supplies thin printed enemy damage.
pub fn resolve_aoo(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    investigator_id: &str,
    damage_of: &dyn Fn(&str) -> i32,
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
        let inv = investigator_id.to_string();
        let eid = enemy_id.clone();
        let nested = rt.nest(
            snap,
            Trigger::new("seq.attack.opportunity"),
            RunOpts::default(),
            |snap, _rt| {
                match perform_attack(
                    snap.clone(),
                    &AttackSpec {
                        enemy_id: eid.clone(),
                        investigator_id: inv.clone(),
                        kind: AttackKind::Opportunity,
                        damage: dmg,
                    },
                ) {
                    Ok((next, rep)) => {
                        *snap = next;
                        Ok(rep)
                    }
                    Err(e) => Err(SeqError::Halt(format!("aoo:{e:?}"))),
                }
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
    use crate::intent::{commit, engagement_relation, Intent};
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

    #[test]
    fn aoo_nests_opportunity_damage() {
        let mut snap = snap_engaged();
        let mut rt = SeqRuntime::new();
        let rep = resolve_aoo(&mut snap, &mut rt, "inv1", &|_| 2).unwrap();
        assert!(rep.checked);
        assert_eq!(rep.attacks.len(), 1);
        assert_eq!(rep.attacks[0].damage_dealt, 2);
        assert_eq!(snap.token_on_card("inv1", "damage"), 2);
        assert!(rt.stack.is_empty());
    }

    #[test]
    fn settle_attack_target_forbids_aloof_unengaged() {
        use crate::restriction::register_aloof;
        use crate::world::{Board, Seat};
        use std::collections::BTreeMap;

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
        let (out, rep) = perform_attack(
            snap,
            &AttackSpec {
                enemy_id: "E1".into(),
                investigator_id: "inv1".into(),
                kind: AttackKind::Alert,
                damage: 1,
            },
        )
        .unwrap();
        assert!(rep.attacked);
        assert_eq!(out.token_on_card("inv1", "damage"), 1);
    }

    #[test]
    fn settle_attack_target_allows_engaged_aloof() {
        use crate::restriction::register_aloof;

        let mut snap = snap_engaged();
        snap = register_aloof(snap, "E1", "aloof:E1", "E1").unwrap();
        let (_out, rep) = settle_attack_target(snap, "E1").unwrap();
        assert!(rep.attacked);
    }
}
