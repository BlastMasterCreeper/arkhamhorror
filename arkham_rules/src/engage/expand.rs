//! Expand enemy keywords into lasting elements (**mount / deriver only**).
//!
//! Keywords are always mounts: base rules must not read keyword strings.
//! Runtime gates read the elements ([`blocks_auto_engage`], [`is_massive`]).
//! This module (with `mount_keyword_*`) is the allowed place to unpack the
//! compressed keyword set.

use crate::characteristic::{has_effective_keyword, BlankTable, DefinitionTable};
use crate::intent::{commit, Intent};
use crate::world::{
    DirectivePayload, InfoShell, Policy, PolicyBody, Snapshot, Subject,
};

use super::{blocks_auto_engage, register_block_auto_engage, EngageError};

/// Whether Massive element is registered (expanded Divert).
pub fn is_massive(snap: &Snapshot, enemy_id: &str) -> bool {
    snap.data.constraints.policies.values().any(|p| match &p.body {
        PolicyBody::DivertFlow {
            divert: DirectivePayload::Massive { subject_id },
        } => subject_id == enemy_id,
        _ => false,
    })
}

/// Register Massive element (never-threat / skip auto-engage hole).
pub fn register_massive(
    snap: Snapshot,
    enemy_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, EngageError> {
    let enemy_id = enemy_id.into();
    if is_massive(&snap, &enemy_id) {
        return Ok(snap);
    }
    let policy = Policy {
        shell: InfoShell {
            id: policy_id.into(),
            source_card_id: source_card_id.into(),
            subject: Subject::Bound {
                card_id: enemy_id.clone(),
            },
            lifetime: "while_in_play".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::DivertFlow {
            divert: DirectivePayload::Massive {
                subject_id: enemy_id,
            },
        },
    };
    let (next, _) = commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(EngageError::Commit)?;
    Ok(next)
}

/// Unpack enemy keywords → Register elements. Call at spawn / enter-play.
///
/// - aloof → [`register_block_auto_engage`]
/// - massive → [`register_massive`]
pub fn expand_enemy_keywords(
    mut snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    enemy_id: &str,
) -> Result<Snapshot, EngageError> {
    if has_effective_keyword(&snap.data, defs, blanks, enemy_id, "aloof")
        && !blocks_auto_engage(&snap, enemy_id)
    {
        snap = register_block_auto_engage(
            snap,
            enemy_id,
            format!("aloof:{enemy_id}"),
            enemy_id,
        )?;
    }
    if has_effective_keyword(&snap.data, defs, blanks, enemy_id, "massive")
        && !is_massive(&snap, enemy_id)
    {
        snap = register_massive(snap, enemy_id, format!("massive:{enemy_id}"), enemy_id)?;
    }
    Ok(snap)
}
