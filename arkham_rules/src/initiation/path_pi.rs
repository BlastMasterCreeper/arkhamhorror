//! Pre-initiation path choice (43 §2.4) — Player Interaction Gate.
//!
//! Filter offered paths by snapshot validity → timed confirm (even sole candidate) →
//! selected [`InitiationPath`] only. Confirmation stays on the interaction layer:
//! **does not** write `Data` / Intent / business `RulesMemory`.

use super::run::{check_initiation_validity, PlayResolveSpec, ValidityError};
use super::{InitiationPath, PathEvalContext, PathEvaluation, PathOffer};

use crate::world::Snapshot;

/// One still-legal path after validity filter, with UI prompt payload.
#[derive(Clone, Debug)]
pub struct PathMenuItem {
    pub path: InitiationPath,
    /// Feasibility snapshot at filter time (Pay will re-check).
    pub evaluation: PathEvaluation,
    /// Human/gate hint: which ability/grant opens this path (`opened_by`), if any.
    pub ability_source: Option<String>,
    /// Short prompt key for Gate / InitiationPool (not Data).
    pub prompt_key: String,
}

#[derive(Clone, Debug)]
pub struct PathChoiceRequest {
    pub subject_id: String,
    pub items: Vec<PathMenuItem>,
    /// Default when timed out / headless (index into `items`).
    pub default_index: usize,
    /// Always true while `items` non-empty — sole ability-backed path still prompts.
    pub requires_prompt: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathChoiceError {
    NoValidPaths,
    EmptyOffer,
    BadIndex(usize),
    Validity(ValidityError),
}

/// Filter `offer` by [`check_initiation_validity`] (window + FoldCost + dry-run).
pub fn filter_valid_play_paths(
    snap: &Snapshot,
    offer: &PathOffer,
    eval_ctx: &PathEvalContext,
    resolve: &PlayResolveSpec,
) -> Result<Vec<PathMenuItem>, PathChoiceError> {
    if offer.paths.is_empty() {
        return Err(PathChoiceError::EmptyOffer);
    }
    let mut out = Vec::new();
    let mut work = snap.clone();
    for path in &offer.paths {
        match check_initiation_validity(&mut work, path, eval_ctx, resolve) {
            Ok(evaluation) => {
                let ability_source = path.opened_by.clone();
                let prompt_key = path_prompt_key(path);
                out.push(PathMenuItem {
                    path: path.clone(),
                    evaluation,
                    ability_source,
                    prompt_key,
                });
            }
            Err(_) => continue,
        }
    }
    if out.is_empty() {
        return Err(PathChoiceError::NoValidPaths);
    }
    Ok(out)
}

fn path_prompt_key(path: &InitiationPath) -> String {
    match &path.opened_by {
        Some(src) => format!("use_ability:{src}:{}", path.id),
        None => format!("default_play:{}", path.id),
    }
}

/// Build a Gate request. Sole remaining path still `requires_prompt = true`.
pub fn offer_path_choice(
    snap: &Snapshot,
    offer: &PathOffer,
    eval_ctx: &PathEvalContext,
    resolve: &PlayResolveSpec,
) -> Result<PathChoiceRequest, PathChoiceError> {
    let items = filter_valid_play_paths(snap, offer, eval_ctx, resolve)?;
    let subject_id = items[0].path.subject_id.clone();
    // Prefer printed default path when still legal; else first valid.
    let default_index = items
        .iter()
        .position(|i| i.path.opened_by.is_none())
        .unwrap_or(0);
    Ok(PathChoiceRequest {
        subject_id,
        items,
        default_index,
        requires_prompt: true,
    })
}

/// Confirm a menu index (player pick). Pure: returns path, mutates nothing.
pub fn confirm_path_choice(
    request: &PathChoiceRequest,
    index: usize,
) -> Result<InitiationPath, PathChoiceError> {
    request
        .items
        .get(index)
        .map(|i| i.path.clone())
        .ok_or(PathChoiceError::BadIndex(index))
}

/// Timed-out / headless: take `default_index`. Pure: no Data write.
pub fn default_path_choice(request: &PathChoiceRequest) -> Result<InitiationPath, PathChoiceError> {
    confirm_path_choice(request, request.default_index)
}

/// Resolve Gate answer: `Some(i)` = player confirm; `None` = use default.
pub fn resolve_path_choice(
    request: &PathChoiceRequest,
    chosen_index: Option<usize>,
) -> Result<InitiationPath, PathChoiceError> {
    match chosen_index {
        Some(i) => confirm_path_choice(request, i),
        None => default_path_choice(request),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::initiation::{
        chuck_grants, default_play_path, offer_chuck_play_paths, offer_play_paths, run_initiation,
        PlayForm,
    };
    use crate::world::{Card, CardType, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn eval_ctx(printed: i32, during_turn: bool) -> PathEvalContext {
        PathEvalContext {
            during_controller_turn: during_turn,
            printed_resource_cost: printed,
            payer_player_id: "P1".into(),
            resource_copayers: Vec::new(),
            resource_contrib: None,
            defs: crate::characteristic::DefinitionTable::default(),
        }
    }

    fn resolve_event() -> PlayResolveSpec {
        PlayResolveSpec {
            card_type: CardType::Event,
            investigator_id: "inv1".into(),
            hand_region: "hand_inv1".into(),
            owner_play_area: "play_P1".into(),
            limbo_region: "limbo_P1".into(),
            discard_region: "discard_P1".into(),
            asset_effect_rewrite: None,
        }
    }

    fn snap_chuck(resources: i32, actions: i32, chuck_exhausted: bool) -> Snapshot {
        let mut snap = Snapshot::default();
        snap.data.seats.insert("inv1".into(), Seat::fresh(actions));
        snap.data.board.cards.insert(
            "chuck".into(),
            Card {
                id: "chuck".into(),
                definition_id: "09072".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: chuck_exhausted,
                connections: Vec::new(),
            },
        );
        snap.data.board.cards.insert(
            "event".into(),
            Card {
                id: "event".into(),
                definition_id: "01023".into(),
                card_type: CardType::Event,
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
                card_ids: vec!["event".into()],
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
    fn sole_default_path_still_requires_prompt() {
        let snap = snap_chuck(5, 3, false);
        let offer = offer_play_paths("event", false, &[]);
        let req = offer_path_choice(&snap, &offer, &eval_ctx(2, true), &resolve_event()).unwrap();
        assert_eq!(req.items.len(), 1);
        assert!(req.requires_prompt);
        assert!(req.items[0].ability_source.is_none());
        assert!(req.items[0].prompt_key.starts_with("default_play:"));
    }

    #[test]
    fn chuck_menu_filters_fast_outside_turn_keeps_cheap() {
        let snap = snap_chuck(5, 3, false);
        let offer = offer_chuck_play_paths("event", false, Some("chuck"));
        // Outside controller turn: fast invalid; default/cheap/boost ok.
        let req = offer_path_choice(&snap, &offer, &eval_ctx(3, false), &resolve_event()).unwrap();
        let keys: Vec<_> = req
            .items
            .iter()
            .map(|i| i.path.id.as_str())
            .collect();
        assert!(keys.iter().any(|k| k.contains("default")));
        assert!(keys.iter().any(|k| k.contains("chuck_cheap")));
        assert!(keys.iter().any(|k| k.contains("chuck_boost")));
        assert!(!keys.iter().any(|k| k.contains("chuck_fast")));
        assert!(req.requires_prompt);
        // Grant paths carry ability source for Gate hint.
        let cheap = req
            .items
            .iter()
            .find(|i| i.path.id.contains("chuck_cheap"))
            .unwrap();
        assert_eq!(cheap.ability_source.as_deref(), Some("chuck"));
        assert!(cheap.prompt_key.starts_with("use_ability:chuck:"));
    }

    #[test]
    fn confirm_does_not_mutate_snapshot() {
        let snap = snap_chuck(5, 3, false);
        let before = snap.clone();
        let offer = offer_chuck_play_paths("event", false, Some("chuck"));
        let req = offer_path_choice(&snap, &offer, &eval_ctx(3, true), &resolve_event()).unwrap();
        let cheap_idx = req
            .items
            .iter()
            .position(|i| i.path.id.contains("chuck_cheap"))
            .unwrap();
        let path = resolve_path_choice(&req, Some(cheap_idx)).unwrap();
        assert!(path.id.contains("chuck_cheap"));
        assert_eq!(
            snap.data.board.regions["pool_P1"].token_stacks["resource"],
            before.data.board.regions["pool_P1"].token_stacks["resource"]
        );
        assert!(!snap.data.board.cards["chuck"].exhausted);
        assert!(snap.run.open_choice.is_none());
        assert!(snap.run.memory.is_empty());
    }

    #[test]
    fn timeout_uses_default_index_then_run() {
        let snap = snap_chuck(5, 3, false);
        let offer = offer_chuck_play_paths("event", false, Some("chuck"));
        let req = offer_path_choice(&snap, &offer, &eval_ctx(2, true), &resolve_event()).unwrap();
        assert_eq!(req.items[req.default_index].path.opened_by, None);
        let path = resolve_path_choice(&req, None).unwrap();
        assert_eq!(path.play_form, PlayForm::PlayAction);
        assert!(path.opened_by.is_none());
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(2, true), &resolve_event(), None).unwrap();
        assert_eq!(report.paid_resources, 2);
        assert!(out.data.board.regions["discard_P1"]
            .card_ids
            .contains(&"event".into()));
        assert!(!out.data.board.regions["limbo_P1"]
            .card_ids
            .contains(&"event".into()));
    }

    #[test]
    fn pick_chuck_cheap_pays_minus_two_and_exhausts() {
        let snap = snap_chuck(5, 3, false);
        let offer = offer_chuck_play_paths("event", false, Some("chuck"));
        let req = offer_path_choice(&snap, &offer, &eval_ctx(3, true), &resolve_event()).unwrap();
        let idx = req
            .items
            .iter()
            .position(|i| i.path.id.contains("chuck_cheap"))
            .unwrap();
        let path = confirm_path_choice(&req, idx).unwrap();
        let (out, report) =
            run_initiation(snap, &path, &eval_ctx(3, true), &resolve_event(), None).unwrap();
        assert_eq!(report.paid_resources, 1); // 3-2
        assert!(out.data.board.cards["chuck"].exhausted);
        assert_eq!(
            out.data.board.regions["pool_P1"].token_stacks["resource"],
            4
        );
    }

    #[test]
    fn no_valid_paths_errors() {
        let snap = snap_chuck(0, 0, false);
        let offer = PathOffer {
            paths: vec![default_play_path("event", false)],
        };
        let err = offer_path_choice(&snap, &offer, &eval_ctx(3, true), &resolve_event()).unwrap_err();
        assert!(matches!(err, PathChoiceError::NoValidPaths));
    }

    #[test]
    fn grants_api_surfaces_all_when_ready_and_funded() {
        let snap = snap_chuck(5, 3, false);
        let offer = offer_play_paths("event", false, &chuck_grants("chuck"));
        let req = offer_path_choice(&snap, &offer, &eval_ctx(0, true), &resolve_event()).unwrap();
        assert_eq!(req.items.len(), 4);
    }
}
