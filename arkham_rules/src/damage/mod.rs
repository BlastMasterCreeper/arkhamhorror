//! Damage / horror deal + defeat threshold (AHLP-26 P5).
//!
//! Builds on AmountPlan DETERMINED settle; defeat nests leave-play via
//! [`crate::zone::zone_move`] (simultaneous LEAVE_PLAY cleanup).

use crate::amount::{
    apply_folds, build_plan, settle_intents, AmountEffectShape, AmountPlanKind, SettleError,
};
use crate::intent::{commit, Intent};
use crate::world::Snapshot;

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

/// If damage+horror ≥ thresholds, nest leave-play (MoveCard to discard).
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
    // Defeat nest leave-play via zone move (simultaneous LEAVE_PLAY cleanup).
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

/// Threshold defeat with Victory / REMOVED leave routing (23 #13).
pub fn defeat_if_threshold_routed(
    snap: Snapshot,
    defs: &crate::characteristic::DefinitionTable,
    blanks: Option<&crate::characteristic::BlankTable>,
    subject_id: &str,
    from_region: &str,
    routes: &crate::zone::LeaveRoutes,
    health: i32,
    sanity: i32,
) -> Result<(Snapshot, DealReport, Option<crate::zone::LeaveDestKind>), DamageError> {
    if snap.data.board.regions.get(from_region).is_none() {
        return Err(DamageError::MissingRegion(from_region.into()));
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
            None,
        ));
    }
    let (snap, _, kind) = crate::zone::leave_play_routed(
        snap,
        defs,
        blanks,
        subject_id,
        from_region,
        routes,
        None,
    )
    .map_err(map_zone)?;
    Ok((
        snap,
        DealReport {
            dealt: 0,
            defeated: true,
        },
        Some(kind),
    ))
}

/// Deal then check defeat (nest leave after deal settle).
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
}
