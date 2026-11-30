//! Initiation mutate pipeline (43): validity → Pay → AOO stub → Resolve.
//!
//! Thin cut: default `PLAY_CARD` — asset → owner's play area; event → limbo / EmptySettle.
//! No full slot PI, AOO nest, COLLECT UI, or gdext.

use super::{evaluate_path, InitiationPath, PathError, PathEvalContext, PathEvaluation};
use crate::eff::{plan, Eff};
use crate::intent::{commit, dry_run, CommitError, Intent};
use crate::world::{CardType, Snapshot};

/// Where the subject sits and where Resolve writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayResolveSpec {
    pub card_type: CardType,
    pub investigator_id: String,
    pub hand_region: String,
    /// Owner's play area (asset dest).
    pub owner_play_area: String,
    /// Limbo / resolving (event dest).
    pub limbo_region: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValidityError {
    Path(PathError),
    /// Restriction stub — reserved for Guard/Cannot; unused when Allow.
    Restriction(String),
    InsufficientActions { have: i32, need: i32 },
    MissingSeat(String),
    EffectNotCreated,
    Commit(CommitError),
    UnsupportedCardType(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitiationReport {
    pub paid_resources: i32,
    pub paid_actions: i32,
    /// AOO not executed this cut — always true when action was paid.
    pub aoo_stubbed: bool,
    pub resolve_created: bool,
}

/// Restriction stub: always allow (thin cut).
pub fn restriction_allows_play(_snap: &Snapshot, _path: &InitiationPath) -> Result<(), ValidityError> {
    Ok(())
}

/// Resolve intents for default PLAY_CARD (asset → owner play area; event → limbo).
pub fn play_resolve_intents(
    path: &InitiationPath,
    resolve: &PlayResolveSpec,
) -> Result<Vec<Intent>, ValidityError> {
    let card_id = path.subject_id.clone();
    match resolve.card_type {
        CardType::Asset => Ok(vec![Intent::MoveCard {
            card_id,
            from_region: resolve.hand_region.clone(),
            to_region: resolve.owner_play_area.clone(),
        }]),
        CardType::Event => Ok(vec![Intent::MoveCard {
            card_id,
            from_region: resolve.hand_region.clone(),
            to_region: resolve.limbo_region.clone(),
        }]),
        other => Err(ValidityError::UnsupportedCardType(format!("{other:?}"))),
    }
}

/// L7-style: resolve package must be able to CREATED (asset/event move, or EmptySettle).
pub fn resolve_would_create(snap: &Snapshot, path: &InitiationPath, resolve: &PlayResolveSpec) -> Result<bool, ValidityError> {
    let intents = play_resolve_intents(path, resolve)?;
    if intents.is_empty() {
        // EmptySettle (FAQ empty event body): framework-complete CREATED without writes.
        return Ok(plan(snap, &Eff::Empty).created);
    }
    let report = dry_run(snap, &intents).map_err(ValidityError::Commit)?;
    if report.created {
        return Ok(true);
    }
    // Event with EmptySettle after limbo still counts if move somehow no-ops — treat Empty as CREATED.
    if resolve.card_type == CardType::Event {
        return Ok(plan(snap, &Eff::Empty).created);
    }
    Ok(false)
}

/// Snapshot validity (read-only): restriction stub + FoldCost can_pay (via evaluate_path) + effect dry-run.
pub fn check_initiation_validity(
    snap: &Snapshot,
    path: &InitiationPath,
    eval_ctx: &PathEvalContext,
    resolve: &PlayResolveSpec,
) -> Result<PathEvaluation, ValidityError> {
    restriction_allows_play(snap, path)?;
    let eval = evaluate_path(&snap.data, path, eval_ctx).map_err(ValidityError::Path)?;

    if eval.play_action_cost > 0 {
        let seat = snap
            .data
            .seats
            .get(&resolve.investigator_id)
            .ok_or_else(|| ValidityError::MissingSeat(resolve.investigator_id.clone()))?;
        if seat.actions_remaining < eval.play_action_cost {
            return Err(ValidityError::InsufficientActions {
                have: seat.actions_remaining,
                need: eval.play_action_cost,
            });
        }
    }

    if !resolve_would_create(snap, path, resolve)? {
        return Err(ValidityError::EffectNotCreated);
    }
    Ok(eval)
}

fn pay_intents(
    snap: &Snapshot,
    eval: &PathEvaluation,
    resolve: &PlayResolveSpec,
) -> Result<Vec<Intent>, ValidityError> {
    let mut intents = eval.cost_intents.clone();
    // Path-armed lasting effects (e.g. skill FoldStat) commit with pay package this cut.
    intents.extend(eval.effect_intents.iter().cloned());
    if eval.play_action_cost > 0 {
        let seat = snap
            .data
            .seats
            .get(&resolve.investigator_id)
            .ok_or_else(|| ValidityError::MissingSeat(resolve.investigator_id.clone()))?;
        let next = seat.actions_remaining - eval.play_action_cost;
        intents.push(Intent::SetSeatActions {
            investigator_id: resolve.investigator_id.clone(),
            actions_remaining: next,
        });
    }
    Ok(intents)
}

/// Mutate: validity → Pay → AOO stub → Resolve (Commence is timing wrap only).
pub fn run_initiation(
    snap: Snapshot,
    path: &InitiationPath,
    eval_ctx: &PathEvalContext,
    resolve: &PlayResolveSpec,
) -> Result<(Snapshot, InitiationReport), ValidityError> {
    let eval = check_initiation_validity(&snap, path, eval_ctx, resolve)?;

    let pay = pay_intents(&snap, &eval, resolve)?;
    let (snap, _) = commit(snap, &pay).map_err(ValidityError::Commit)?;

    // AOO stub: no nest / no attacks this cut.
    let aoo_stubbed = eval.play_action_cost > 0;

    let resolve_intents = play_resolve_intents(path, resolve)?;
    let (snap, report) = commit(snap, &resolve_intents).map_err(ValidityError::Commit)?;

    Ok((
        snap,
        InitiationReport {
            paid_resources: eval.effective_resource_cost,
            paid_actions: eval.play_action_cost,
            aoo_stubbed,
            resolve_created: report.created || resolve.card_type == CardType::Event,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::initiation::default_play_path;
    use crate::world::{Card, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn eval_ctx(printed: i32) -> PathEvalContext {
        PathEvalContext {
            during_controller_turn: true,
            printed_resource_cost: printed,
            payer_player_id: "P1".into(),
        }
    }

    fn resolve_spec(card_type: CardType) -> PlayResolveSpec {
        PlayResolveSpec {
            card_type,
            investigator_id: "inv1".into(),
            hand_region: "hand_inv1".into(),
            owner_play_area: "play_P1".into(),
            limbo_region: "limbo_P1".into(),
        }
    }

    fn base_snap(card_type: CardType, resources: i32, actions: i32) -> Snapshot {
        let mut snap = Snapshot::default();
        snap.data.seats.insert("inv1".into(), Seat::fresh(actions));
        snap.data.board.cards.insert(
            "card1".into(),
            Card {
                id: "card1".into(),
                definition_id: "01000".into(),
                card_type,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "hand_inv1".into(),
            Region {
                id: "hand_inv1".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["card1".into()],
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "play_P1".into(),
            Region {
                id: "play_P1".into(),
                place: "play_area".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "limbo_P1".into(),
            Region {
                id: "limbo_P1".into(),
                place: "limbo".into(),
                host_player_id: "P1".into(),
                limbo_kind: crate::world::LimboKind::Resolving,
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "pool_P1".into(),
            Region {
                id: "pool_P1".into(),
                place: "resource_pool".into(),
                host_player_id: "P1".into(),
                token_stacks: BTreeMap::from([("resource".into(), resources)]),
                ..Region::default()
            },
        );
        snap
    }

    #[test]
    fn validity_rejects_insufficient_resources() {
        let snap = base_snap(CardType::Asset, 1, 3);
        let path = default_play_path("card1", false);
        let err = check_initiation_validity(&snap, &path, &eval_ctx(3), &resolve_spec(CardType::Asset))
            .unwrap_err();
        assert!(matches!(
            err,
            ValidityError::Path(PathError::InsufficientResources { .. })
        ));
    }

    #[test]
    fn validity_rejects_insufficient_actions() {
        let snap = base_snap(CardType::Asset, 5, 0);
        let path = default_play_path("card1", false);
        let err = check_initiation_validity(&snap, &path, &eval_ctx(0), &resolve_spec(CardType::Asset))
            .unwrap_err();
        assert!(matches!(
            err,
            ValidityError::InsufficientActions { have: 0, need: 1 }
        ));
    }

    #[test]
    fn run_plays_asset_into_owner_play_area() {
        let snap = base_snap(CardType::Asset, 5, 3);
        let path = default_play_path("card1", false);
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(2), &resolve_spec(CardType::Asset)).unwrap();
        assert_eq!(report.paid_resources, 2);
        assert_eq!(report.paid_actions, 1);
        assert!(report.aoo_stubbed);
        assert!(report.resolve_created);
        assert!(out.data.board.regions["play_P1"]
            .card_ids
            .contains(&"card1".into()));
        assert!(!out.data.board.regions["hand_inv1"]
            .card_ids
            .contains(&"card1".into()));
        assert_eq!(out.data.seats["inv1"].actions_remaining, 2);
        assert_eq!(
            out.data.board.regions["pool_P1"].token_stacks["resource"],
            3
        );
    }

    #[test]
    fn run_plays_event_into_limbo_empty_settle() {
        let snap = base_snap(CardType::Event, 4, 2);
        let path = default_play_path("card1", false);
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(1), &resolve_spec(CardType::Event)).unwrap();
        assert_eq!(report.paid_resources, 1);
        assert!(report.resolve_created);
        assert!(out.data.board.regions["limbo_P1"]
            .card_ids
            .contains(&"card1".into()));
        assert!(!out.data.board.regions["hand_inv1"]
            .card_ids
            .contains(&"card1".into()));
    }

    #[test]
    fn fast_path_skips_action_and_aoo_stub_flag() {
        let snap = base_snap(CardType::Asset, 3, 1);
        let path = default_play_path("card1", true);
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(0), &resolve_spec(CardType::Asset)).unwrap();
        assert_eq!(report.paid_actions, 0);
        assert!(!report.aoo_stubbed);
        assert_eq!(out.data.seats["inv1"].actions_remaining, 1);
        assert!(out.data.board.regions["play_P1"]
            .card_ids
            .contains(&"card1".into()));
    }

    #[test]
    fn check_does_not_mutate() {
        let snap = base_snap(CardType::Asset, 5, 3);
        let before = snap.clone();
        let path = default_play_path("card1", false);
        check_initiation_validity(&snap, &path, &eval_ctx(2), &resolve_spec(CardType::Asset))
            .unwrap();
        assert_eq!(
            snap.data.board.regions["pool_P1"].token_stacks["resource"],
            before.data.board.regions["pool_P1"].token_stacks["resource"]
        );
        assert_eq!(
            snap.data.seats["inv1"].actions_remaining,
            before.data.seats["inv1"].actions_remaining
        );
    }
}
