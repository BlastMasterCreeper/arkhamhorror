//! Enemy attack kernel + Initiation AOO nest (23 #2 · 43 INIT_2B).
//!
//! AOO is an **initiation brick**, not a free-floating mount: after paying costs
//! that provoke AOO, nest `perform_attack` per ready engaged enemy unless
//! `SkipAoo` Divert applies.
//!
//! Retaliate / Alert are a **skill-test brick** (post ST.7, before ST.8): nest
//! `perform_attack` — not ST.7 `on_fail`, not a free-floating global mount
//! (same brick-vs-mount split as AOO · 08 §6).

use crate::action::read_skip_aoo;
use crate::characteristic::{has_effective_keyword, BlankTable, DefinitionTable};
use crate::damage::{deal, Affliction, DamageError};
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
}

/// Thin attack body: deal DETERMINED damage to investigator tokens.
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

fn ready_engaged_enemies(snap: &Snapshot, investigator_id: &str) -> Vec<String> {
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
            RelationBody::Engagement { .. } => {}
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostSt7Report {
    pub considered: bool,
    pub triggered: bool,
    pub kind: Option<AttackKind>,
    pub attack: Option<AttackReport>,
}

fn same_location(snap: &Snapshot, a: &str, b: &str) -> bool {
    match (snap.location_of(a), snap.location_of(b)) {
        (Some(la), Some(lb)) => la == lb,
        _ => false,
    }
}

fn can_trigger_keyword(
    snap: &Snapshot,
    enemy_id: &str,
    investigator_id: &str,
    keyword: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> bool {
    let Some(enemy) = snap.data.board.cards.get(enemy_id) else {
        return false;
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return false;
    }
    if !same_location(snap, enemy_id, investigator_id) {
        return false;
    }
    let owned = blanks.cloned().unwrap_or_default();
    let blanks_ref = blanks.or(Some(&owned));
    has_effective_keyword(&snap.data, defs, blanks_ref, enemy_id, keyword)
}

/// Post ST.7 / pre ST.8: Retaliate (combat fail) or Alert (agility fail).
/// Does **not** require engagement (Alert works on aloof unengaged). Requires
/// ready enemy + same location + effective keyword.
pub fn resolve_post_st7(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    enemy_id: &str,
    investigator_id: &str,
    skill: &str,
    success: bool,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    damage_of: &dyn Fn(&str) -> i32,
) -> Result<PostSt7Report, AttackError> {
    let mut report = PostSt7Report {
        considered: true,
        ..PostSt7Report::default()
    };
    if enemy_id.is_empty() || success {
        return Ok(report);
    }
    let (keyword, kind, flow) = match skill {
        "combat" => ("retaliate", AttackKind::Retaliate, "seq.attack.retaliate"),
        "agility" => ("alert", AttackKind::Alert, "seq.attack.alert"),
        _ => return Ok(report),
    };
    if !can_trigger_keyword(snap, enemy_id, investigator_id, keyword, defs, blanks) {
        return Ok(report);
    }
    let dmg = damage_of(enemy_id);
    let eid = enemy_id.to_string();
    let inv = investigator_id.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new(flow),
        RunOpts::default(),
        |snap, _rt| {
            match perform_attack(
                snap.clone(),
                &AttackSpec {
                    enemy_id: eid.clone(),
                    investigator_id: inv.clone(),
                    kind,
                    damage: dmg,
                },
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep)
                }
                Err(e) => Err(SeqError::Halt(format!("post_st7:{e:?}"))),
            }
        },
    );
    match nested {
        Ok(rep) => {
            report.triggered = true;
            report.kind = Some(kind);
            report.attack = Some(rep);
        }
        Err(SeqError::Cancelled) => {}
        Err(e) => return Err(AttackError::Seq(e)),
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::{DefinitionTable, PrintedProfile};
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

    fn snap_colocation(exhausted: bool) -> Snapshot {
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
                exhausted,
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
        snap
    }

    fn defs_with_keyword(kw: &str) -> DefinitionTable {
        let mut defs = DefinitionTable::default();
        let mut keywords = std::collections::BTreeSet::new();
        keywords.insert(kw.into());
        defs.insert(
            "E1",
            PrintedProfile {
                keywords,
                ..PrintedProfile::default()
            },
        );
        defs
    }

    #[test]
    fn retaliate_on_combat_fail() {
        let mut snap = snap_colocation(false);
        let mut rt = SeqRuntime::new();
        let defs = defs_with_keyword("retaliate");
        let rep = resolve_post_st7(
            &mut snap,
            &mut rt,
            "E1",
            "inv1",
            "combat",
            false,
            &defs,
            None,
            &|_| 2,
        )
        .unwrap();
        assert!(rep.triggered);
        assert_eq!(rep.kind, Some(AttackKind::Retaliate));
        assert_eq!(snap.token_on_card("inv1", "damage"), 2);
    }

    #[test]
    fn alert_on_agility_fail_without_engagement() {
        let mut snap = snap_colocation(false);
        let mut rt = SeqRuntime::new();
        let defs = defs_with_keyword("alert");
        let rep = resolve_post_st7(
            &mut snap,
            &mut rt,
            "E1",
            "inv1",
            "agility",
            false,
            &defs,
            None,
            &|_| 1,
        )
        .unwrap();
        assert!(rep.triggered);
        assert_eq!(rep.kind, Some(AttackKind::Alert));
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
    }

    #[test]
    fn exhausted_skips_retaliate() {
        let mut snap = snap_colocation(true);
        let mut rt = SeqRuntime::new();
        let defs = defs_with_keyword("retaliate");
        let rep = resolve_post_st7(
            &mut snap,
            &mut rt,
            "E1",
            "inv1",
            "combat",
            false,
            &defs,
            None,
            &|_| 2,
        )
        .unwrap();
        assert!(!rep.triggered);
        assert_eq!(snap.token_on_card("inv1", "damage"), 0);
    }

    #[test]
    fn success_skips_retaliate() {
        let mut snap = snap_colocation(false);
        let mut rt = SeqRuntime::new();
        let defs = defs_with_keyword("retaliate");
        let rep = resolve_post_st7(
            &mut snap,
            &mut rt,
            "E1",
            "inv1",
            "combat",
            true,
            &defs,
            None,
            &|_| 2,
        )
        .unwrap();
        assert!(!rep.triggered);
    }
}
