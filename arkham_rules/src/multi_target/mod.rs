//! Multi-target settlement timing (kernel).
//!
//! Simultaneous plural `target` on one named flow is **one** settlement and
//! opens **one** timing window. Listeners filter with `subjects` / `legs`.
//!
//! `and` is different: each effect segment opens timing for its own settlement.
//!
//! Sequential multi-target (each step a different target) splits: each
//! single-target settlement opens its own timing. After each settlement, that
//! target leaves the remaining set; the next pick is from what remains.
//!
//! *For each* without a choice **merges** into one settlement. Do not model
//! that as repeat-per-point.

use std::collections::BTreeMap;

use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::Snapshot;

/// Payload key: plural targets of this settlement (comma-separated ids).
pub const PAYLOAD_TARGET: &str = "target";
/// Payload key: receiving subjects (comma-separated ids). Same set as `target`.
pub const PAYLOAD_SUBJECTS: &str = "subjects";
/// Payload key: `id:amount` legs (comma-separated).
pub const PAYLOAD_LEGS: &str = "legs";

/// One `and` segment: its own flow + targets + timing envelope.
#[derive(Clone, Debug)]
pub struct AndSegment {
    pub flow_id: String,
    pub targets: Vec<String>,
    pub legs: Vec<(String, i32)>,
    pub opts: RunOpts,
}

pub fn write_target_payload(
    payload: &mut BTreeMap<String, String>,
    targets: &[String],
    legs: &[(String, i32)],
) {
    let joined = targets.join(",");
    payload.insert(PAYLOAD_TARGET.into(), joined.clone());
    payload.insert(PAYLOAD_SUBJECTS.into(), joined);
    if legs.is_empty() {
        payload.remove(PAYLOAD_LEGS);
    } else {
        let encoded = legs
            .iter()
            .map(|(id, n)| format!("{id}:{n}"))
            .collect::<Vec<_>>()
            .join(",");
        payload.insert(PAYLOAD_LEGS.into(), encoded);
    }
}

pub fn payload_subjects(payload: &BTreeMap<String, String>) -> Vec<String> {
    split_ids(
        payload
            .get(PAYLOAD_SUBJECTS)
            .or_else(|| payload.get(PAYLOAD_TARGET))
            .map(String::as_str)
            .unwrap_or(""),
    )
}

pub fn payload_leg_subjects(payload: &BTreeMap<String, String>) -> Vec<String> {
    payload
        .get(PAYLOAD_LEGS)
        .map(|s| {
            s.split(',')
                .filter(|p| !p.is_empty())
                .map(|p| p.split(':').next().unwrap_or("").to_string())
                .filter(|id| !id.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn split_ids(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Simultaneous multi-target: one named-flow run, one timing envelope.
pub fn settle_simultaneous<R>(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    flow_id: &str,
    targets: &[String],
    legs: &[(String, i32)],
    opts: RunOpts,
    resolve: impl FnMut(&mut Snapshot, &mut SeqRuntime) -> Result<R, SeqError>,
) -> Result<R, SeqError> {
    rt.run(
        snap,
        Trigger::with_targets(flow_id, targets, legs),
        opts,
        resolve,
    )
}

/// *For each* without a choice: merge into one settlement (not repeat-per-point).
pub fn settle_for_each<R>(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    flow_id: &str,
    targets: &[String],
    legs: &[(String, i32)],
    opts: RunOpts,
    resolve: impl FnMut(&mut Snapshot, &mut SeqRuntime) -> Result<R, SeqError>,
) -> Result<R, SeqError> {
    settle_simultaneous(snap, rt, flow_id, targets, legs, opts, resolve)
}

/// `and`: each segment is its own settlement and opens its own timing.
pub fn settle_and(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    segments: &[AndSegment],
    mut resolve_segment: impl FnMut(
        usize,
        &mut Snapshot,
        &mut SeqRuntime,
    ) -> Result<(), SeqError>,
) -> Result<(), SeqError> {
    for (i, seg) in segments.iter().enumerate() {
        settle_simultaneous(
            snap,
            rt,
            &seg.flow_id,
            &seg.targets,
            &seg.legs,
            seg.opts,
            |snap, rt| resolve_segment(i, snap, rt),
        )?;
    }
    Ok(())
}

/// Sequential multi-target: pick-next from the remaining set; one timing per pick.
///
/// After each single-target settlement, that id is removed from `remaining`.
/// `pick_next` receives the live remaining set (order is the caller's remaining order).
pub fn settle_sequential(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    flow_id: &str,
    remaining: &mut Vec<String>,
    opts: RunOpts,
    mut pick_next: impl FnMut(&[String]) -> Option<String>,
    mut resolve_one: impl FnMut(&str, &mut Snapshot, &mut SeqRuntime) -> Result<(), SeqError>,
) -> Result<Vec<String>, SeqError> {
    let mut settled = Vec::new();
    while !remaining.is_empty() {
        let Some(picked) = pick_next(remaining) else {
            break;
        };
        let Some(idx) = remaining.iter().position(|id| id == &picked) else {
            return Err(SeqError::Halt(format!(
                "sequential pick {picked} not in remaining set"
            )));
        };
        let one = [picked.clone()];
        settle_simultaneous(snap, rt, flow_id, &one, &[], opts, |snap, rt| {
            resolve_one(&picked, snap, rt)
        })?;
        remaining.remove(idx);
        settled.push(picked);
    }
    Ok(settled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::{ResponseEntry, ResponseFireBody, ResponseSpec};
    use crate::seq::TimingSlot;
    use crate::world::Snapshot;

    const FLOW: &str = "seq.effect.deal";

    fn when_count(rt: &SeqRuntime, flow: &str) -> usize {
        rt.bus
            .events
            .iter()
            .filter(|e| e.sequence_id == flow && e.slot == TimingSlot::When)
            .count()
    }

    #[test]
    fn simultaneous_plural_target_opens_one_when() {
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let targets = vec!["e1".into(), "e2".into()];
        let legs = vec![("e1".into(), 1), ("e2".into(), 2)];
        settle_simultaneous(
            &mut snap,
            &mut rt,
            FLOW,
            &targets,
            &legs,
            RunOpts::default(),
            |snap, _rt| {
                let env = snap
                    .run
                    .stack
                    .last()
                    .map(|f| f.env.clone())
                    .unwrap_or_default();
                assert_eq!(payload_subjects(&env), targets);
                assert_eq!(payload_leg_subjects(&env), vec!["e1", "e2"]);
                assert_eq!(env.get(PAYLOAD_TARGET).map(String::as_str), Some("e1,e2"));
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(when_count(&rt, FLOW), 1);
        assert!(rt.stack.is_empty());
    }

    #[test]
    fn listener_filters_subjects_and_legs_on_one_window() {
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let mut hit_e2 = ResponseSpec::forced("hit_e2", FLOW, TimingSlot::When, "");
        hit_e2.required_subjects = vec!["e2".into()];
        hit_e2.required_leg_subjects = vec!["e2".into()];
        let mut miss_e3 = ResponseSpec::forced("miss_e3", FLOW, TimingSlot::When, "");
        miss_e3.required_subjects = vec!["e3".into()];
        rt.response_registry.insert(ResponseEntry::trace(hit_e2));
        rt.response_registry.insert(ResponseEntry::trace(miss_e3));

        let targets = vec!["e1".into(), "e2".into()];
        let legs = vec![("e1".into(), 1), ("e2".into(), 2)];
        settle_simultaneous(
            &mut snap,
            &mut rt,
            FLOW,
            &targets,
            &legs,
            RunOpts::default(),
            |_s, _rt| Ok(()),
        )
        .unwrap();
        assert_eq!(when_count(&rt, FLOW), 1);
        assert!(rt.fire_log.iter().any(|id| id == "hit_e2"));
        assert!(!rt.fire_log.iter().any(|id| id == "miss_e3"));
    }

    #[test]
    fn and_segments_each_open_own_timing() {
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let segments = vec![
            AndSegment {
                flow_id: FLOW.into(),
                targets: vec!["e1".into()],
                legs: vec![("e1".into(), 1)],
                opts: RunOpts::default(),
            },
            AndSegment {
                flow_id: FLOW.into(),
                targets: vec!["e2".into()],
                legs: vec![("e2".into(), 1)],
                opts: RunOpts::default(),
            },
        ];
        settle_and(&mut snap, &mut rt, &segments, |_i, _s, _rt| Ok(())).unwrap();
        assert_eq!(when_count(&rt, FLOW), 2);
    }

    #[test]
    fn sequential_pick_next_splits_and_shrinks_remaining() {
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let mut remaining = vec!["e1".into(), "e2".into(), "e3".into()];
        // Prefer e2 first, then first of remaining.
        let settled = settle_sequential(
            &mut snap,
            &mut rt,
            FLOW,
            &mut remaining,
            RunOpts::default(),
            |left| {
                if left.iter().any(|id| id == "e2") {
                    Some("e2".into())
                } else {
                    left.first().cloned()
                }
            },
            |id, snap, _rt| {
                let env = snap.run.stack.last().map(|f| f.env.clone()).unwrap();
                assert_eq!(payload_subjects(&env), vec![id.to_string()]);
                snap.run
                    .memory
                    .entry("seq".into())
                    .or_default()
                    .entry("order".into())
                    .and_modify(|s| {
                        s.push(',');
                        s.push_str(id);
                    })
                    .or_insert_with(|| id.to_string());
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(settled, vec!["e2", "e1", "e3"]);
        assert!(remaining.is_empty());
        assert_eq!(when_count(&rt, FLOW), 3);
        assert_eq!(
            snap.run.memory["seq"]["order"].as_str(),
            "e2,e1,e3"
        );
    }

    #[test]
    fn sequential_listener_sees_only_current_target() {
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let mut on_e2 = ResponseSpec::forced("on_e2", FLOW, TimingSlot::When, "");
        on_e2.required_subjects = vec!["e2".into()];
        rt.response_registry.insert(ResponseEntry::new(
            on_e2,
            ResponseFireBody::Trace,
        ));
        let mut remaining = vec!["e1".into(), "e2".into()];
        settle_sequential(
            &mut snap,
            &mut rt,
            FLOW,
            &mut remaining,
            RunOpts::default(),
            |left| left.first().cloned(),
            |_id, _s, _rt| Ok(()),
        )
        .unwrap();
        assert_eq!(rt.fire_log.iter().filter(|id| *id == "on_e2").count(), 1);
        assert_eq!(when_count(&rt, FLOW), 2);
    }

    #[test]
    fn for_each_without_choice_merges_one_window() {
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let targets = vec!["e1".into(), "e2".into(), "e3".into()];
        settle_for_each(
            &mut snap,
            &mut rt,
            FLOW,
            &targets,
            &[],
            RunOpts::default(),
            |snap, _rt| {
                let env = snap.run.stack.last().map(|f| f.env.clone()).unwrap();
                assert_eq!(payload_subjects(&env).len(), 3);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(when_count(&rt, FLOW), 1);
        // Repeat-per-point would open one window per target.
        assert_ne!(when_count(&rt, FLOW), targets.len());
    }
}
