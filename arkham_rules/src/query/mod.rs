//! Query-station folds — minimal FoldStat (38).
//!
//! `query_stat(data, base, key) = fold(folds(data), base)`.
//! Subject-scoped variant filters `InfoShell.subject == Bound { card_id }`.
//! AmountPlan settle / full ST.5 wiring are out of this module.

use crate::world::{Data, ModifierPayload, Policy, PolicyBody, Subject};

/// Fold all matching `FoldStat` policies onto `base` for `stat_key`.
/// Stable order = policy id (BTreeMap). Ops: `add` | `set` (unknown op = no-op).
/// Empty `condition` always matches; non-empty condition matching is stubbed as always-true (M2).
pub fn query_stat(data: &Data, base: i32, stat_key: &str) -> i32 {
    fold_stats(data.constraints.policies.values(), base, stat_key)
}

/// Like [`query_stat`], but only policies whose subject is `Bound { card_id }`.
pub fn query_stat_for_subject(
    data: &Data,
    base: i32,
    stat_key: &str,
    subject_card_id: &str,
) -> i32 {
    fold_stats_for_subject(
        data.constraints.policies.values(),
        base,
        stat_key,
        subject_card_id,
    )
}

pub fn fold_stats<'a, I>(policies: I, mut value: i32, stat_key: &str) -> i32
where
    I: IntoIterator<Item = &'a Policy>,
{
    for policy in policies {
        let PolicyBody::FoldStat { fold } = &policy.body else {
            continue;
        };
        if !fold_matches(fold, stat_key) {
            continue;
        }
        value = apply_op(value, fold);
    }
    value
}

pub fn fold_stats_for_subject<'a, I>(
    policies: I,
    mut value: i32,
    stat_key: &str,
    subject_card_id: &str,
) -> i32
where
    I: IntoIterator<Item = &'a Policy>,
{
    for policy in policies {
        if !subject_is_bound_card(policy, subject_card_id) {
            continue;
        }
        let PolicyBody::FoldStat { fold } = &policy.body else {
            continue;
        };
        if !fold_matches(fold, stat_key) {
            continue;
        }
        value = apply_op(value, fold);
    }
    value
}

fn subject_is_bound_card(policy: &Policy, card_id: &str) -> bool {
    match &policy.shell.subject {
        Subject::Bound { card_id: bound } => bound == card_id,
        Subject::Matching { .. } => false,
    }
}

/// Source cards (`InfoShell.source_card_id`) of FoldStat policies bound to
/// `subject_card_id` for `stat_key` — stable order by policy id.
///
/// Used as a **seed** for defeat "you defeat" attribution on the
/// **health/sanity-change** path; callers should
/// [`resolve_cause_source`](crate::defeat::resolve_cause_source) (multi-hop).
pub fn fold_stat_source_cards(
    data: &Data,
    subject_card_id: &str,
    stat_key: &str,
) -> Vec<String> {
    fold_stat_policies(data, subject_card_id, stat_key)
        .into_iter()
        .filter_map(|(_id, source)| {
            if source.is_empty() {
                None
            } else {
                Some(source)
            }
        })
        .collect()
}

/// FoldStat policies bound to `subject_card_id` for `stat_key`:
/// `(policy_id, source_card_id)` in stable policy-id order.
pub fn fold_stat_policies(
    data: &Data,
    subject_card_id: &str,
    stat_key: &str,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for policy in data.constraints.policies.values() {
        if !subject_is_bound_card(policy, subject_card_id) {
            continue;
        }
        let PolicyBody::FoldStat { fold } = &policy.body else {
            continue;
        };
        if !fold_matches(fold, stat_key) {
            continue;
        }
        out.push((
            policy.shell.id.clone(),
            policy.shell.source_card_id.clone(),
        ));
    }
    out
}

fn fold_matches(fold: &ModifierPayload, stat_key: &str) -> bool {
    if fold.stat != stat_key {
        return false;
    }
    // Condition language deferred; empty = always, non-empty = treat as match for thin cut.
    true
}

fn apply_op(current: i32, fold: &ModifierPayload) -> i32 {
    match fold.op.as_str() {
        "add" => current.saturating_add(fold.value),
        "set" => fold.value,
        _ => current,
    }
}

/// Helper: FoldStat policy shell.
pub fn fold_stat_policy(
    id: impl Into<String>,
    source_card_id: impl Into<String>,
    fold: ModifierPayload,
) -> Policy {
    use crate::world::{InfoShell, Subject};
    let id = id.into();
    let source = source_card_id.into();
    Policy {
        shell: InfoShell {
            id: id.clone(),
            source_card_id: source.clone(),
            subject: Subject::Bound { card_id: source },
            lifetime: "while_in_play".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::FoldStat { fold },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Constraints, Data};
    use std::collections::BTreeMap;

    fn data_with(policies: Vec<Policy>) -> Data {
        let mut map = BTreeMap::new();
        for p in policies {
            map.insert(p.shell.id.clone(), p);
        }
        Data {
            constraints: Constraints { policies: map },
            ..Data::default()
        }
    }

    #[test]
    fn no_folds_returns_base() {
        let data = Data::default();
        assert_eq!(query_stat(&data, 4, "combat"), 4);
    }

    #[test]
    fn add_stacks_in_id_order() {
        let data = data_with(vec![
            fold_stat_policy(
                "a_plus1",
                "A",
                ModifierPayload {
                    stat: "combat".into(),
                    op: "add".into(),
                    value: 1,
                    ..ModifierPayload::default()
                },
            ),
            fold_stat_policy(
                "b_plus2",
                "B",
                ModifierPayload {
                    stat: "combat".into(),
                    op: "add".into(),
                    value: 2,
                    ..ModifierPayload::default()
                },
            ),
        ]);
        // Catalog base fight 4 → +1 +2 = 7
        assert_eq!(query_stat(&data, 4, "combat"), 7);
    }

    #[test]
    fn set_overrides_then_later_add() {
        let data = data_with(vec![
            fold_stat_policy(
                "a_add",
                "A",
                ModifierPayload {
                    stat: "willpower".into(),
                    op: "add".into(),
                    value: 3,
                    ..ModifierPayload::default()
                },
            ),
            fold_stat_policy(
                "m_set",
                "M",
                ModifierPayload {
                    stat: "willpower".into(),
                    op: "set".into(),
                    value: 1,
                    ..ModifierPayload::default()
                },
            ),
            fold_stat_policy(
                "z_add",
                "Z",
                ModifierPayload {
                    stat: "willpower".into(),
                    op: "add".into(),
                    value: 1,
                    ..ModifierPayload::default()
                },
            ),
        ]);
        // base 5 → +3 → set 1 → +1 = 2
        assert_eq!(query_stat(&data, 5, "willpower"), 2);
    }

    #[test]
    fn other_stat_ignored() {
        let data = data_with(vec![fold_stat_policy(
            "g1",
            "A",
            ModifierPayload {
                stat: "agility".into(),
                op: "add".into(),
                value: 9,
                ..ModifierPayload::default()
            },
        )]);
        assert_eq!(query_stat(&data, 2, "combat"), 2);
    }

    #[test]
    fn unknown_op_is_noop() {
        let data = data_with(vec![fold_stat_policy(
            "g1",
            "A",
            ModifierPayload {
                stat: "combat".into(),
                op: "mul".into(),
                value: 99,
                ..ModifierPayload::default()
            },
        )]);
        assert_eq!(query_stat(&data, 4, "combat"), 4);
    }

    #[test]
    fn subject_scoped_fold_ignores_other_cards() {
        let data = data_with(vec![
            fold_stat_policy(
                "a_set0",
                "card_a",
                ModifierPayload {
                    stat: "slot_need.hand".into(),
                    op: "set".into(),
                    value: 0,
                    ..ModifierPayload::default()
                },
            ),
            fold_stat_policy(
                "b_add1",
                "card_b",
                ModifierPayload {
                    stat: "slot_need.hand".into(),
                    op: "add".into(),
                    value: 1,
                    ..ModifierPayload::default()
                },
            ),
        ]);
        assert_eq!(query_stat_for_subject(&data, 1, "slot_need.hand", "card_a"), 0);
        assert_eq!(query_stat_for_subject(&data, 1, "slot_need.hand", "card_b"), 2);
        assert_eq!(query_stat_for_subject(&data, 1, "slot_need.hand", "card_c"), 1);
    }
}
