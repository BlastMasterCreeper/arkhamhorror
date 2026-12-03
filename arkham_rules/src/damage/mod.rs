//! Damage / horror deal + defeat threshold (AHLP-26 P5).
//!
//! Builds on AmountPlan DETERMINED settle. Routed defeat entries delegate to
//! [`crate::defeat`] (shared multi-entry kernel → typed aftermath).

use crate::amount::{
    apply_folds, build_plan, settle_intents, AmountEffectShape, AmountPlanKind, SettleError,
};
use crate::characteristic::{BlankTable, DefinitionTable};
use crate::defeat::{self, DefeatError, DefeatReport, InvestigatorDefeatSpec};
use crate::intent::{commit, Intent};
use crate::world::Snapshot;
use crate::zone::LeaveRoutes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Affliction {
    Damage,
    Horror,
}

impl Affliction {
    fn plan_kind(self) -> AmountPlanKind {
        // Reuse AttackDamage token type for damage; horror uses TransferToken directly.
        AmountPlanKind::AttackDamage
    }

    fn token_type(self) -> &'static str {
        match self {
            Self::Damage => "damage",
            Self::Horror => "horror",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DamageError {
    MissingTokensRegion(String),
    Settle(SettleError),
    Commit(crate::intent::CommitError),
    MissingRegion(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DealReport {
    pub dealt: i32,
    pub defeated: bool,
}

/// Deal DETERMINED amount to subject's tokens (folds `attack_damage` for Damage).
pub fn deal(
    snap: Snapshot,
    subject_id: &str,
    affliction: Affliction,
    amount: i32,
) -> Result<(Snapshot, DealReport), DamageError> {
    let region = snap
        .region_id_for_place(subject_id, "tokens")
        .ok_or_else(|| DamageError::MissingTokensRegion(subject_id.into()))?
        .clone();
    let intents = match affliction {
        Affliction::Damage => {
            let mut plan = build_plan(
                affliction.plan_kind(),
                AmountEffectShape::Determined,
                amount,
                subject_id,
                vec![subject_id.into()],
            );
            apply_folds(&snap.data, &mut plan);
            settle_intents(&plan, |_| Some(region.clone())).map_err(DamageError::Settle)?
        }
        Affliction::Horror => {
            let mut plan = build_plan(
                AmountPlanKind::AttackDamage,
                AmountEffectShape::Determined,
                amount,
                subject_id,
                vec![subject_id.into()],
            );
            // Horror: settle as damage plan then rewrite token type.
            apply_folds(&snap.data, &mut plan);
            let mut intents =
                settle_intents(&plan, |_| Some(region.clone())).map_err(DamageError::Settle)?;
            for i in &mut intents {
                if let Intent::TransferToken { token_type, .. } = i {
                    *token_type = "horror".into();
                }
            }
            intents
        }
    };
    let dealt = intents
        .iter()
        .filter_map(|i| match i {
            Intent::TransferToken { amount, .. } => Some(*amount),
            _ => None,
        })
        .sum();
    let (snap, _) = commit(snap, &intents).map_err(DamageError::Commit)?;
    Ok((
        snap,
        DealReport {
            dealt,
            defeated: false,
        },
    ))
}

fn map_zone(e: crate::zone::ZoneError) -> DamageError {
    match e {
        crate::zone::ZoneError::Commit(c) => DamageError::Commit(c),
        crate::zone::ZoneError::MissingRegion(r) => DamageError::MissingRegion(r),
        other => DamageError::MissingRegion(format!("zone:{other:?}")),
    }
}

fn map_defeat(e: DefeatError) -> DamageError {
    match e {
        DefeatError::Commit(c) => DamageError::Commit(c),
        DefeatError::MissingRegion(r) | DefeatError::Zone(crate::zone::ZoneError::MissingRegion(r)) => {
            DamageError::MissingRegion(r)
        }
        other => DamageError::MissingRegion(format!("defeat:{other:?}")),
    }
}

/// If damage+horror ≥ thresholds, nest leave-play (MoveCard to discard).
///
/// Prefer [`defeat_if_threshold_routed`] / [`crate::defeat::check_threshold`] so
/// Victory/Vengeance and typed aftermath apply.
pub fn defeat_if_threshold(
    snap: Snapshot,
    subject_id: &str,
    from_region: &str,
    discard_region: &str,
    health: i32,
    sanity: i32,
) -> Result<(Snapshot, DealReport), DamageError> {
    if snap.data.board.regions.get(from_region).is_none() {
        return Err(DamageError::MissingRegion(from_region.into()));
    }
    if snap.data.board.regions.get(discard_region).is_none() {
        return Err(DamageError::MissingRegion(discard_region.into()));
    }
    let dmg = snap.token_on_card(subject_id, "damage");
    let hor = snap.token_on_card(subject_id, "horror");
    let over = (health > 0 && dmg >= health) || (sanity > 0 && hor >= sanity);
    if !over {
        return Ok((
            snap,
            DealReport {
                dealt: 0,
                defeated: false,
            },
        ));
    }
    // Legacy unrouted path — discard_region only (no Victory / typed aftermath).
    let (snap, _) = crate::zone::zone_move(
        snap,
        subject_id,
        from_region,
        discard_region,
        Some(discard_region),
    )
    .map_err(map_zone)?;
    Ok((
        snap,
        DealReport {
            dealt: 0,
            defeated: true,
        },
    ))
}

/// Entry 1 via damage deal — delegates to [`defeat::check_threshold`] (shared kernel).
pub fn defeat_if_threshold_routed(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    subject_id: &str,
    from_region: &str,
    routes: &LeaveRoutes,
    health: i32,
    sanity: i32,
) -> Result<(Snapshot, DealReport, DefeatReport), DamageError> {
    let (snap, def_rep) = defeat::check_threshold(
        snap,
        defs,
        blanks,
        subject_id,
        from_region,
        routes,
        health,
        sanity,
        None,
    )
    .map_err(map_defeat)?;
    Ok((
        snap,
        DealReport {
            dealt: 0,
            defeated: def_rep.defeated,
        },
        def_rep,
    ))
}

/// Deal then check defeat (legacy unrouted leave).
pub fn deal_then_defeat(
    snap: Snapshot,
    subject_id: &str,
    affliction: Affliction,
    amount: i32,
    from_region: &str,
    discard_region: &str,
    health: i32,
    sanity: i32,
) -> Result<(Snapshot, DealReport), DamageError> {
    let (snap, mut rep) = deal(snap, subject_id, affliction, amount)?;
    let (snap, def) = defeat_if_threshold(
        snap,
        subject_id,
        from_region,
        discard_region,
        health,
        sanity,
    )?;
    rep.defeated = def.defeated;
    let _ = affliction.token_type();
    Ok((snap, rep))
}

/// Deal then Entry-1 routed defeat (shared [`defeat`] kernel + typed aftermath).
pub fn deal_then_defeat_routed(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    subject_id: &str,
    affliction: Affliction,
    amount: i32,
    from_region: &str,
    routes: &LeaveRoutes,
    health: i32,
    sanity: i32,
    inv: Option<&InvestigatorDefeatSpec>,
) -> Result<(Snapshot, DealReport, DefeatReport), DamageError> {
    let (snap, mut rep) = deal(snap, subject_id, affliction, amount)?;
    let (snap, def_rep) = defeat::check_threshold(
        snap,
        defs,
        blanks,
        subject_id,
        from_region,
        routes,
        health,
        sanity,
        inv,
    )
    .map_err(map_defeat)?;
    rep.defeated = def_rep.defeated;
    let _ = affliction.token_type();
    Ok((snap, rep, def_rep))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Board, Card, CardType, Face, Region};
    use std::collections::BTreeMap;

    fn enemy_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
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
            "loc".into(),
            Region {
                id: "loc".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["E1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "tok".into(),
            Region {
                id: "tok".into(),
                place: "tokens".into(),
                host_card_id: "E1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "edisc".into(),
            Region {
                id: "edisc".into(),
                place: "discard".into(),
                host_card_id: "encounter".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap
    }

    #[test]
    fn deal_damage_then_defeat_nests_leave() {
        let snap = enemy_snap();
        let (out, rep) =
            deal_then_defeat(snap, "E1", Affliction::Damage, 2, "loc", "edisc", 2, 0).unwrap();
        assert_eq!(rep.dealt, 2);
        assert!(rep.defeated);
        assert!(out
            .data
            .board
            .regions
            .get("edisc")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn defeat_routed_victory_points_to_display() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};
        use crate::zone::{LeaveDestKind, LeaveRoutes};

        let mut snap = enemy_snap();
        snap.data.board.regions.insert(
            "victory".into(),
            Region {
                id: "victory".into(),
                place: "victory_display".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "removed".into(),
            Region {
                id: "removed".into(),
                place: "removed".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "odisc".into(),
            Region {
                id: "odisc".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        // Pre-load damage to threshold.
        snap.data
            .board
            .regions
            .get_mut("tok")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 2);

        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                victory: 1,
                ..PrintedProfile::default()
            },
        );
        let routes = LeaveRoutes {
            owner_discard: "odisc".into(),
            encounter_discard: "edisc".into(),
            victory_display: "victory".into(),
            removed: "removed".into(),
        };
        let (out, rep, def) =
            defeat_if_threshold_routed(snap, &defs, None, "E1", "loc", &routes, 2, 0).unwrap();
        assert!(rep.defeated);
        assert_eq!(def.leave_kind(), Some(LeaveDestKind::VictoryDisplay));
        assert!(out
            .data
            .board
            .regions
            .get("victory")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn defeat_routed_fake_keyword_stays_discard() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};
        use crate::zone::{LeaveDestKind, LeaveRoutes};
        use std::collections::BTreeSet;

        let mut snap = enemy_snap();
        snap.data.board.regions.insert(
            "victory".into(),
            Region {
                id: "victory".into(),
                place: "victory_display".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "removed".into(),
            Region {
                id: "removed".into(),
                place: "removed".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "odisc".into(),
            Region {
                id: "odisc".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("tok")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 2);

        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["victory".into()]),
                victory: 0,
                vengeance: 0,
                ..PrintedProfile::default()
            },
        );
        let routes = LeaveRoutes {
            owner_discard: "odisc".into(),
            encounter_discard: "edisc".into(),
            victory_display: "victory".into(),
            removed: "removed".into(),
        };
        let (out, rep, def) =
            defeat_if_threshold_routed(snap, &defs, None, "E1", "loc", &routes, 2, 0).unwrap();
        assert!(rep.defeated);
        assert_eq!(def.leave_kind(), Some(LeaveDestKind::EncounterDiscard));
        assert!(out
            .data
            .board
            .regions
            .get("edisc")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("victory")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn deal_then_defeat_routed_uses_shared_kernel() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};
        use crate::zone::{LeaveDestKind, LeaveRoutes};

        let mut snap = enemy_snap();
        snap.data.board.regions.insert(
            "victory".into(),
            Region {
                id: "victory".into(),
                place: "victory_display".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "removed".into(),
            Region {
                id: "removed".into(),
                place: "removed".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "odisc".into(),
            Region {
                id: "odisc".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                victory: 1,
                health: 2,
                ..PrintedProfile::default()
            },
        );
        let routes = LeaveRoutes {
            owner_discard: "odisc".into(),
            encounter_discard: "edisc".into(),
            victory_display: "victory".into(),
            removed: "removed".into(),
        };
        let (out, rep, def) = deal_then_defeat_routed(
            snap, &defs, None, "E1", Affliction::Damage, 2, "loc", &routes, 2, 0, None,
        )
        .unwrap();
        assert_eq!(rep.dealt, 2);
        assert!(rep.defeated);
        assert_eq!(def.leave_kind(), Some(LeaveDestKind::VictoryDisplay));
        assert!(out
            .data
            .board
            .regions
            .get("victory")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }
}
