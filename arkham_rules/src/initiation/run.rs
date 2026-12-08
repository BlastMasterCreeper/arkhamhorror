//! Initiation mutate pipeline (43): validity → Pay → AOO stub → Resolve.
//!
//! Default `PLAY_CARD`: asset → owner's play area (rewritable); event → limbo →
//! EmptySettle body → shared after-settle limbo cleanup nest
//! ([`crate::mount::fire_after_card_settle`] / `rules.limbo_cleanup` @ priority 80).
//!
//! **Unique hard-block Divert** (prefs): only the **direct enter-play effect** of
//! PLAY_CARD / player-triggered put-into-play. Conflict → initiation still
//! proceeds; Resolve puts the card in **limbo** (not play), skips that enter
//! package, then limbo cleanup. Forced/scenario enter collisions are a separate
//! LISTENER rail (not this Divert).
//!
//! Asset enter may Simultaneous-discard overflow via [`AssetSlotResolve`].
//! Framework discard is **not** counted for effect CREATED / L7.
//! Slot PI is interaction-only ([`crate::slot::offer_slot_discard_choice`]); confirmation
//! is re-validated before the Simultaneous commit. AOO nests at INIT_2B (23 #2).

use super::slot_play::{asset_slot_resolve_intents, AssetSlotResolve};
use super::{evaluate_path, InitiationPath, PathError, PathEvalContext, PathEvaluation};
use crate::attack::{resolve_aoo, AooReport, AttackError};
use crate::eff::{plan, Eff};
use crate::intent::{commit, dry_run, CommitError, Intent};
use crate::mount::{fire_after_card_settle, MountError};
use crate::seq::SeqRuntime;
use crate::slot::SlotSelectionError;
use crate::world::{CardType, Snapshot};

/// Where the subject sits and where Resolve writes it.
#[derive(Clone, Debug)]
pub struct PlayResolveSpec {
    pub card_type: CardType,
    pub investigator_id: String,
    pub hand_region: String,
    /// Owner's play area (asset dest).
    pub owner_play_area: String,
    /// Limbo / resolving (event mid-shell).
    pub limbo_region: String,
    /// Player discard (event finalize / slot overflow dest).
    pub discard_region: String,
    /// Card-face rewrite of the default asset place package (`None` = owner play area).
    pub asset_effect_rewrite: Option<Vec<Intent>>,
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
    /// Overflow discard selection failed core re-validation (43 §3.3.5).
    SlotSelection(SlotSelectionError),
    Attack(AttackError),
    Mount(MountError),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitiationReport {
    pub paid_resources: i32,
    pub paid_actions: i32,
    /// True when action cost > 0 and AOO brick ran (may nest 0 attacks).
    pub aoo_checked: bool,
    pub aoo_attacks: i32,
    /// Legacy alias: checked but no attack nested (no engaged ready enemy / SkipAoo).
    pub aoo_stubbed: bool,
    pub resolve_created: bool,
}

/// Mount Unique hard-block Divert for PLAY_CARD's direct enter-effect (mount layer).
/// Conflict is **not** a validity Forbid — Resolve limbo-diverts (prefs).
pub fn restriction_allows_play(
    snap: &mut Snapshot,
    path: &InitiationPath,
    defs: &crate::characteristic::DefinitionTable,
) -> Result<(), ValidityError> {
    *snap = crate::restriction::mount_unique_keyword(snap.clone(), defs, None, &path.subject_id)
        .map_err(|e| ValidityError::Restriction(format!("unique_mount:{e:?}")))?;
    Ok(())
}

/// Unique hard-block Divert settle: hand → limbo only (skip enter-play package).
fn unique_conflict_limbo_intents(
    path: &InitiationPath,
    resolve: &PlayResolveSpec,
) -> Vec<Intent> {
    vec![Intent::MoveCard {
        card_id: path.subject_id.clone(),
        from_region: resolve.hand_region.clone(),
        to_region: resolve.limbo_region.clone(),
    }]
}

/// Effect-body intents only (counts for CREATED). Event: hand → limbo (+ EmptySettle separately).
/// Asset default = place into owner's play area; [`PlayResolveSpec::asset_effect_rewrite`] replaces it.
pub fn play_effect_intents(
    path: &InitiationPath,
    resolve: &PlayResolveSpec,
) -> Result<Vec<Intent>, ValidityError> {
    let card_id = path.subject_id.clone();
    match resolve.card_type {
        CardType::Asset => {
            if let Some(rewrite) = &resolve.asset_effect_rewrite {
                return Ok(rewrite.clone());
            }
            Ok(vec![Intent::MoveCard {
                card_id,
                from_region: resolve.hand_region.clone(),
                to_region: resolve.owner_play_area.clone(),
            }])
        }
        CardType::Event => Ok(vec![Intent::MoveCard {
            card_id,
            from_region: resolve.hand_region.clone(),
            to_region: resolve.limbo_region.clone(),
        }]),
        other => Err(ValidityError::UnsupportedCardType(format!("{other:?}"))),
    }
}

/// Framework finalize intents (event still in limbo → discard). **Not** CREATED for L7.
///
/// Prefer running via [`fire_after_card_settle`] / `rules.limbo_cleanup` nest; this
/// helper remains for dry-run / diagnostics of the MoveCard package.
pub fn play_framework_finalize_intents(
    path: &InitiationPath,
    resolve: &PlayResolveSpec,
) -> Result<Vec<Intent>, ValidityError> {
    match resolve.card_type {
        CardType::Event => Ok(vec![Intent::MoveCard {
            card_id: path.subject_id.clone(),
            from_region: resolve.limbo_region.clone(),
            to_region: resolve.discard_region.clone(),
        }]),
        CardType::Asset => Ok(vec![]),
        other => Err(ValidityError::UnsupportedCardType(format!("{other:?}"))),
    }
}

/// Effect-body intents only (framework limbo cleanup is a separate after-settle nest).
pub fn play_resolve_intents(
    path: &InitiationPath,
    resolve: &PlayResolveSpec,
) -> Result<Vec<Intent>, ValidityError> {
    play_effect_intents(path, resolve)
}

/// Event effect body for this cut: [`Eff::Empty`] (EmptySettle).
pub fn play_event_body_eff(_path: &InitiationPath, resolve: &PlayResolveSpec) -> Eff {
    match resolve.card_type {
        CardType::Event => Eff::Empty,
        _ => Eff::Pass,
    }
}

/// L7-style: **effect body** must CREATED — framework discard excluded (07 §4.1.1).
pub fn resolve_would_create(snap: &Snapshot, path: &InitiationPath, resolve: &PlayResolveSpec) -> Result<bool, ValidityError> {
    let intents = play_effect_intents(path, resolve)?;
    if resolve.card_type == CardType::Event {
        // EmptySettle body is CREATED even when counting only the body leaf;
        // limbo move also CREATED — either suffices for initiate.
        if plan(snap, &play_event_body_eff(path, resolve)).created {
            return Ok(true);
        }
    }
    if intents.is_empty() {
        return Ok(plan(snap, &Eff::Empty).created);
    }
    let report = dry_run(snap, &intents).map_err(ValidityError::Commit)?;
    Ok(report.created)
}

/// Snapshot validity: Unique mount + restriction + FoldCost can_pay + effect dry-run.
/// May insert Unique Divert on the play subject (mount layer).
pub fn check_initiation_validity(
    snap: &mut Snapshot,
    path: &InitiationPath,
    eval_ctx: &PathEvalContext,
    resolve: &PlayResolveSpec,
) -> Result<PathEvaluation, ValidityError> {
    restriction_allows_play(snap, path, &eval_ctx.defs)?;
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
///
/// When `asset_slot` is set for an asset, Resolve commits **one** Simultaneous package:
/// place (default / rewrite) ∥ discard exact_cover S. Slot overflow never fails validity.
///
/// `assign_ctx` is required with `asset_slot` (characteristic / FoldStat query for φ and need).
pub fn run_initiation(
    mut snap: Snapshot,
    path: &InitiationPath,
    eval_ctx: &PathEvalContext,
    resolve: &PlayResolveSpec,
    asset_slot: Option<(&AssetSlotResolve, &crate::slot::AssignCtx<'_>)>,
) -> Result<(Snapshot, InitiationReport), ValidityError> {
    let eval = check_initiation_validity(&mut snap, path, eval_ctx, resolve)?;

    let pay = pay_intents(&snap, &eval, resolve)?;
    let (mut snap, _) = commit(snap, &pay).map_err(ValidityError::Commit)?;

    // INIT_2B: nest opportunity attacks (23 #2) — not a free-floating mount.
    let mut rt = SeqRuntime::new();
    let mut aoo = AooReport::default();
    if eval.play_action_cost > 0 {
        aoo = resolve_aoo(
            &mut snap,
            &mut rt,
            &eval_ctx.defs,
            &resolve.investigator_id,
            &|_| 1,
            &|_| 0,
        )
        .map_err(ValidityError::Attack)?;
    }

    // Unique hard-block: same-title already in play → limbo + skip enter package.
    let unique_conflict = crate::restriction::blocks_unique_enter_play(
        &snap,
        &eval_ctx.defs,
        None,
        &path.subject_id,
    );
    let effect = if unique_conflict {
        unique_conflict_limbo_intents(path, resolve)
    } else {
        let place = play_effect_intents(path, resolve)?;
        match (resolve.card_type, asset_slot) {
            (CardType::Asset, Some((slot, ctx))) => {
                // Discards leave the enter destination (rewrite may change owner play area — 08116).
                let enter_area = crate::initiation::place_destination_region(
                    &place,
                    &resolve.owner_play_area,
                )
                .to_string();
                asset_slot_resolve_intents(place, slot, ctx, &enter_area, &resolve.discard_region)
                    .map_err(ValidityError::SlotSelection)?
            }
            _ => place,
        }
    };
    // One commit = Simultaneous enter∥discard when discards present (43 §3.3.2b).
    let (mut snap, effect_report) = commit(snap, &effect).map_err(ValidityError::Commit)?;
    let body_created = match (resolve.card_type, unique_conflict) {
        // Conflict Divert skips subsequent effect body (incl. EmptySettle leaf).
        (_, true) => false,
        (CardType::Event, false) => plan(&snap, &play_event_body_eff(path, resolve)).created,
        _ => false,
    };
    // After settle: once-registered limbo cleanup nest (priority 80); not inline shell.
    let loc = snap.location_of(&resolve.investigator_id).cloned();
    let _settle = fire_after_card_settle(
        &mut snap,
        &mut rt,
        None,
        &path.subject_id,
        Some(&resolve.discard_region),
        loc,
        &eval_ctx.defs,
        None,
    )
    .map_err(ValidityError::Mount)?;

    Ok((
        snap,
        InitiationReport {
            paid_resources: eval.effective_resource_cost,
            paid_actions: eval.play_action_cost,
            aoo_checked: aoo.checked,
            aoo_attacks: aoo.attacks.len() as i32,
            aoo_stubbed: aoo.checked && aoo.attacks.is_empty(),
            resolve_created: effect_report.created || body_created,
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
            resource_copayers: Vec::new(),
            resource_contrib: None,
            defs: crate::characteristic::DefinitionTable::default(),
        }
    }

    fn resolve_spec(card_type: CardType) -> PlayResolveSpec {
        PlayResolveSpec {
            card_type,
            investigator_id: "inv1".into(),
            hand_region: "hand_inv1".into(),
            owner_play_area: "play_P1".into(),
            limbo_region: "limbo_P1".into(),
            discard_region: "discard_P1".into(),
            asset_effect_rewrite: None,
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
            "discard_P1".into(),
            Region {
                id: "discard_P1".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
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
    fn unique_conflict_diverts_to_limbo_then_cleanup_discard() {
        use crate::characteristic::PrintedProfile;
        use std::collections::BTreeSet;

        let mut snap = base_snap(CardType::Asset, 5, 3);
        // Put a unique copy already in play with same title.
        snap.data.board.cards.insert(
            "card_in_play".into(),
            Card {
                id: "card_in_play".into(),
                definition_id: "01000".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data
            .board
            .regions
            .get_mut("play_P1")
            .unwrap()
            .card_ids
            .push("card_in_play".into());
        let mut ctx = eval_ctx(0);
        ctx.defs.insert(
            "01000",
            PrintedProfile {
                keywords: BTreeSet::from(["unique".into()]),
                title: "Fancy Gun".into(),
                ..PrintedProfile::default()
            },
        );
        // In-play copy occupies title by printed unique; play path mounts Divert.
        let path = default_play_path("card1", false);
        let resolve = resolve_spec(CardType::Asset);
        // Validity must still pass (conflict is Divert at Resolve, not Forbid).
        check_initiation_validity(&mut snap, &path, &ctx, &resolve).unwrap();
        let (out, rep) = run_initiation(snap, &path, &ctx, &resolve, None).unwrap();
        assert!(rep.resolve_created);
        // Diverted card never entered play; limbo cleanup sent it to discard.
        assert!(!out
            .data
            .board
            .regions
            .get("play_P1")
            .unwrap()
            .card_ids
            .contains(&"card1".into()));
        assert!(out
            .data
            .board
            .regions
            .get("discard_P1")
            .unwrap()
            .card_ids
            .contains(&"card1".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("limbo_P1")
            .unwrap()
            .card_ids
            .contains(&"card1".into()));
        // Prior unique copy remains in play.
        assert!(out
            .data
            .board
            .regions
            .get("play_P1")
            .unwrap()
            .card_ids
            .contains(&"card_in_play".into()));
    }

    #[test]
    fn validity_rejects_insufficient_resources() {
        let mut snap = base_snap(CardType::Asset, 1, 3);
        let path = default_play_path("card1", false);
        let err = check_initiation_validity(&mut snap, &path, &eval_ctx(3), &resolve_spec(CardType::Asset))
            .unwrap_err();
        assert!(matches!(
            err,
            ValidityError::Path(PathError::InsufficientResources { .. })
        ));
    }

    #[test]
    fn validity_rejects_insufficient_actions() {
        let mut snap = base_snap(CardType::Asset, 5, 0);
        let path = default_play_path("card1", false);
        let err = check_initiation_validity(&mut snap, &path, &eval_ctx(0), &resolve_spec(CardType::Asset))
            .unwrap_err();
        assert!(matches!(
            err,
            ValidityError::InsufficientActions { have: 0, need: 1 }
        ));
    }

    #[test]
    fn run_plays_asset_into_owner_play_area() {
        let mut snap = base_snap(CardType::Asset, 5, 3);
        let path = default_play_path("card1", false);
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(2), &resolve_spec(CardType::Asset), None)
                .unwrap();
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
    fn run_plays_event_limbo_empty_settle_then_finalize_discard() {
        let mut snap = base_snap(CardType::Event, 4, 2);
        let path = default_play_path("card1", false);
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(1), &resolve_spec(CardType::Event), None)
                .unwrap();
        assert_eq!(report.paid_resources, 1);
        assert!(report.resolve_created);
        assert!(out.data.board.regions["discard_P1"]
            .card_ids
            .contains(&"card1".into()));
        assert!(!out.data.board.regions["limbo_P1"]
            .card_ids
            .contains(&"card1".into()));
        assert!(!out.data.board.regions["hand_inv1"]
            .card_ids
            .contains(&"card1".into()));
    }

    #[test]
    fn framework_finalize_excluded_from_effect_and_resolve_intents() {
        let path = default_play_path("card1", false);
        let effect = play_effect_intents(&path, &resolve_spec(CardType::Event)).unwrap();
        let resolve = play_resolve_intents(&path, &resolve_spec(CardType::Event)).unwrap();
        assert_eq!(effect.len(), 1);
        assert_eq!(resolve.len(), 1);
        let finalize = play_framework_finalize_intents(&path, &resolve_spec(CardType::Event)).unwrap();
        assert_eq!(finalize.len(), 1);
        assert!(matches!(
            &finalize[0],
            Intent::MoveCard {
                from_region,
                to_region,
                ..
            } if from_region == "limbo_P1" && to_region == "discard_P1"
        ));
    }

    #[test]
    fn fast_path_skips_action_and_aoo_stub_flag() {
        let mut snap = base_snap(CardType::Asset, 3, 1);
        let path = default_play_path("card1", true);
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(0), &resolve_spec(CardType::Asset), None)
                .unwrap();
        assert_eq!(report.paid_actions, 0);
        assert!(!report.aoo_stubbed);
        assert_eq!(out.data.seats["inv1"].actions_remaining, 1);
        assert!(out.data.board.regions["play_P1"]
            .card_ids
            .contains(&"card1".into()));
    }

    #[test]
    fn check_does_not_mutate() {
        let mut snap = base_snap(CardType::Asset, 5, 3);
        let before = snap.clone();
        let path = default_play_path("card1", false);
        check_initiation_validity(&mut snap, &path, &eval_ctx(2), &resolve_spec(CardType::Asset))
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

    #[test]
    fn asset_effect_rewrite_redirects_place() {
        let mut snap = base_snap(CardType::Asset, 5, 3);
        // Extra region for rewrite target.
        let mut snap = snap;
        snap.data.board.regions.insert(
            "side_P1".into(),
            Region {
                id: "side_P1".into(),
                place: "play_area".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        let mut resolve = resolve_spec(CardType::Asset);
        resolve.asset_effect_rewrite = Some(vec![Intent::MoveCard {
            card_id: "card1".into(),
            from_region: "hand_inv1".into(),
            to_region: "side_P1".into(),
        }]);
        let path = default_play_path("card1", false);
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(0), &resolve, None).unwrap();
        assert!(report.resolve_created);
        assert!(out.data.board.regions["side_P1"]
            .card_ids
            .contains(&"card1".into()));
        assert!(!out.data.board.regions["play_P1"]
            .card_ids
            .contains(&"card1".into()));
    }

    #[test]
    fn asset_slot_overflow_simultaneous_enter_and_discard() {
        use crate::characteristic::DefinitionTable;
        use crate::initiation::{offer_asset_slot_discard, AssetSlotResolve};
        use crate::slot::{
            resolve_slot_discard_choice, AssignCtx, SeatFilter, SlotBoard, SlotKind, SlotOccupier,
            SlotSeat,
        };
        use std::collections::BTreeSet;

        // Already in play: a, b occupy both hand seats. Entering card1 (deferred).
        let mut snap = base_snap(CardType::Asset, 5, 3);
        for id in ["a", "b"] {
            snap.data.board.cards.insert(
                id.into(),
                Card {
                    id: id.into(),
                    definition_id: id.into(),
                    card_type: CardType::Asset,
                    owner_id: "P1".into(),
                    controller_id: "inv1".into(),
                    face: Face::A,
                    exhausted: false,
                    connections: Vec::new(),
                },
            );
            snap.data
                .board
                .regions
                .get_mut("play_P1")
                .unwrap()
                .card_ids
                .push(id.into());
        }

        let board_before = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
            ],
            occupiers: vec![
                SlotOccupier {
                    card_id: "a".into(),
                    need: vec![SlotKind::Hand],
                    can_leave: true,
                    grants: Vec::new(),
                },
                SlotOccupier {
                    card_id: "b".into(),
                    need: vec![SlotKind::Hand],
                    can_leave: true,
                    grants: Vec::new(),
                },
            ],
            deferred: BTreeSet::new(),
        };
        let entering = SlotOccupier {
            card_id: "card1".into(),
            need: vec![SlotKind::Hand],
            can_leave: true,
            grants: Vec::new(),
        };
        let defs = DefinitionTable::default();
        // Any seats + no FoldStat → empty Data is enough for AssignCtx (avoid borrow of snap).
        let slot_data = crate::world::Data::default();
        let ctx = AssignCtx {
            data: &slot_data,
            defs: &defs,
            blanks: None,
        };
        // Validity still ok while slots full.
        let path = default_play_path("card1", false);
        check_initiation_validity(&mut snap, &path, &eval_ctx(0), &resolve_spec(CardType::Asset))
            .unwrap();

        let (board, req) =
            offer_asset_slot_discard(&board_before, entering.clone(), &ctx).unwrap();
        let req = req.expect("overflow must open discard PI");
        assert!(req.requires_prompt);
        assert!(!req.pool.contains("card1")); // deferred until only cover
        let selection = resolve_slot_discard_choice(&board, &ctx, &req, None).unwrap();
        assert_eq!(selection.len(), 1);

        let slot = AssetSlotResolve {
            board_before,
            entering,
            discard_selection: selection.clone(),
        };
        let (out, report) = run_initiation(
            snap,
            &path,
            &eval_ctx(0),
            &resolve_spec(CardType::Asset),
            Some((&slot, &ctx)),
        )
        .unwrap();
        assert!(report.resolve_created);
        assert!(out.data.board.regions["play_P1"]
            .card_ids
            .contains(&"card1".into()));
        let discarded = selection.iter().next().unwrap();
        assert!(out.data.board.regions["discard_P1"]
            .card_ids
            .contains(discarded));
        assert!(!out.data.board.regions["play_P1"]
            .card_ids
            .contains(discarded));
    }
}
