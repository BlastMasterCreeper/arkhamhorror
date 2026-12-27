//! FP IR JSON loader, pure expression/set evaluator, and suspendable stepping interpreter.
//!
//! Bridges the 5 compiled `docs/fp-*-ir.json` corpora (426 abilities) directly onto
//! `World_FP` [`crate::world::Snapshot`] and the unified 5-kind [`crate::interaction`]
//! contract (`PickEntities`, `PickOption`, `AssignAmounts`, `PlayerWindow`, `ResponseWindow`).

pub mod eval;
pub mod runtime;
pub mod schema;

pub use eval::{
    card_zone_of, eval_expr, ir_eq, resolve_location_of, shortest_location_distance,
    zone_class_of, zone_matches, IrEnv, IrVal,
};
pub use runtime::{
    build_action_window, chaos_token_kind_str, engage_enemy_world, parse_chaos_token, IrExecState,
    IrRunOutcome,
};
pub use schema::{
    AndStmt, ChronicleLogStmt, ChronicleRememberStmt, FlowInsert, FlowStmt, IfStmt, IrAbility,
    IrCorpus, IrHook, IrLimit, IrLoadError, IrStmt, MoveCardStmt, QueryStmt, RepeatStmt,
    SelectQuantity, SelectStmt, SetFaceStmt, ThenStmt, TransferMarkerStmt, CANONICAL_IR_FILES,
};
