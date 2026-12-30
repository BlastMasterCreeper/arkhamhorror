//! FP IR JSON loader, pure expression/set evaluator, and suspendable stepping interpreter.
//!
//! Bridges the 5 compiled `docs/fp-*-ir.json` corpora (426 abilities) directly onto
//! `World_FP` [`crate::world::Snapshot`] and the unified 5-kind [`crate::interaction`]
//! contract (`PickEntities`, `PickOption`, `AssignAmounts`, `PlayerWindow`, `ResponseWindow`).

pub mod constants;
pub mod eval;
pub mod runtime;
pub mod schema;

pub use constants::{
    active_rule_payloads, build_blank_table, card_bearer_host, collect_play_path_transforms,
    compose_card_play_paths, constant_first_action_extra_cost, discard_if_zero_token_kind,
    discard_top_playable_cards, effective_enemy_evade, effective_enemy_fight,
    effective_health_with_constants, effective_location_connections, effective_location_shroud,
    effective_sanity_with_constants, effective_substituted_skill, eval_constant_additional_actions,
    eval_constant_stat_delta, eval_spawn_diversion, evaluate_card_play_paths,
    has_active_restriction, has_active_rule, has_constant_restriction,
    has_double_negative_chaos_modifiers, is_card_active_in_play, is_commit_only_own_test,
    max_committed_per_test, override_investigation_skill, treat_chaos_token_as,
};
pub use eval::{
    card_zone_of, eval_expr, eval_expr_with_corpus, ir_eq, ir_eq_in_snap, resolve_location_of,
    shortest_location_distance, zone_class_of, zone_matches, IrEnv, IrVal,
};
pub use runtime::{
    build_action_window, chaos_token_kind_str, engage_enemy_world, expire_policies_by_lifetime,
    limit_exhausted_in_snap, parse_chaos_token, record_limit_use_in_snap, IrExecState,
    IrRunOutcome,
};
pub use schema::{
    AndStmt, ChronicleLogStmt, ChronicleRememberStmt, FlowInsert, FlowStmt, IfStmt, IrAbility,
    IrCorpus, IrHook, IrLimit, IrLoadError, IrStmt, MoveCardStmt, QueryStmt, RepeatStmt,
    SelectQuantity, SelectStmt, SetFaceStmt, ThenStmt, TransferMarkerStmt, CANONICAL_IR_FILES,
};
