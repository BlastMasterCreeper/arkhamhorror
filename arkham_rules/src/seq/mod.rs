//! Named-flow stack + Timing bus shell (AHLP-26 P6 · design/17).
//!
//! Thin cut: simultaneous (would/when) → RESOLVE (impact + if/at) → AFTER;
//! `offer_slot` for brick boundaries; nest = LIFO push. Mount fire lives in
//! [`crate::mount`] (unified rules-builtin + keyword path). Timing-window
//! COLLECT → ResponsePool → nest: [`crate::response`] (Forced auto + optional
//! pick; no UI countdown). PlayerWindow COLLECT → InitiationPool → nest:
//! [`crate::initiation_pool`].

use std::collections::BTreeMap;

use crate::catalog::{Catalog, Flow};
use crate::eff::{self, Eff, StepResult};
use crate::initiation_pool::{InitiationRegistry, PlayerWindowOpts, PlayerWindowReport};
use crate::response::{self, ResponseRegistry, ResponseWindowOpts, WindowReport};
use crate::world::{Frame, Snapshot};

/// Sequence phase (17 · AhcEnums.SequencePhase).
///
/// Listenable positions: simultaneous (`When`) → resolve → after.
/// `Would` is a compatibility alias of the simultaneous beat, not a separate head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimingSlot {
    Would,
    When,
    Resolve,
    After,
}

impl TimingSlot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Would => "WOULD",
            Self::When => "WHEN",
            Self::Resolve => "RESOLVE",
            Self::After => "AFTER",
        }
    }

    /// would / when 订同时拍。
    pub fn same_listen_beat(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::When | Self::Would, Self::When | Self::Would)
        ) || self == other
    }
}

/// 时点用语（卡面 would / when / if / at / after）。对照表见 design/15b。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimingWord {
    Would,
    When,
    If,
    At,
    After,
}

impl TimingWord {
    /// 用语优先级：越小越先。
    pub fn rank(self) -> i32 {
        match self {
            Self::Would => 0,
            Self::When => 1,
            Self::If | Self::At => 2,
            Self::After => 3,
        }
    }

    pub fn listen_simultaneous(self) -> bool {
        matches!(self, Self::Would | Self::When)
    }

    pub fn listen_resolve(self) -> bool {
        matches!(self, Self::If | Self::At)
    }
}

/// TriggeringCondition thin stand-in (kind = sequence_id).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trigger {
    pub sequence_id: String,
    pub tags: Vec<String>,
    pub payload: BTreeMap<String, String>,
}

impl Trigger {
    pub fn new(sequence_id: impl Into<String>) -> Self {
        Self {
            sequence_id: sequence_id.into(),
            tags: Vec::new(),
            payload: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingEvent {
    pub sequence_id: String,
    pub slot: TimingSlot,
    pub depth: usize,
    /// FrameworkPriority when this emit opens a priority window (optional).
    pub priority: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct TimingBus {
    pub events: Vec<TimingEvent>,
}

impl TimingBus {
    pub fn emit(&mut self, sequence_id: &str, slot: TimingSlot, depth: usize) {
        self.emit_priority(sequence_id, slot, depth, None);
    }

    pub fn emit_priority(
        &mut self,
        sequence_id: &str,
        slot: TimingSlot,
        depth: usize,
        priority: Option<i32>,
    ) {
        self.events.push(TimingEvent {
            sequence_id: sequence_id.into(),
            slot,
            depth,
            priority,
        });
    }

    pub fn clear(&mut self) {
        self.events.clear();
    }
}

#[derive(Clone, Debug)]
pub struct SeqFrame {
    pub trigger: Trigger,
    pub phase: TimingSlot,
    pub cancelled: bool,
    pub split_timing: bool,
    pub no_envelope_slot: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SeqStack {
    frames: Vec<SeqFrame>,
}

impl SeqStack {
    pub fn depth(&self) -> usize {
        self.frames.len()
    }

    pub fn current(&self) -> Option<&SeqFrame> {
        self.frames.last()
    }

    pub fn current_mut(&mut self) -> Option<&mut SeqFrame> {
        self.frames.last_mut()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

#[derive(Clone, Debug, Default)]
pub struct SeqRuntime {
    pub stack: SeqStack,
    pub bus: TimingBus,
    /// Timing-window responder subscriptions (Mount-like table; not Data).
    pub response_registry: ResponseRegistry,
    /// Headless join / Lead pick prefs (interaction layer).
    pub response_window_opts: ResponseWindowOpts,
    /// PlayerWindow initiation offers (Mount-like; ≠ ResponseRegistry).
    pub initiation_registry: InitiationRegistry,
    /// Headless PW join / Lead pick prefs (interaction layer).
    pub player_window_opts: PlayerWindowOpts,
    /// Sources currently resolving — L2 self-response block.
    causation_stack: Vec<String>,
    /// Ability / initiation ids nested via ResponseWindow / PlayerWindow (tests / host).
    pub fire_log: Vec<String>,
    /// Last timing-window report (cleared only by overwrite).
    pub last_window: Option<WindowReport>,
    /// Last PlayerWindow drive report.
    pub last_player_window: Option<PlayerWindowReport>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeqError {
    EmptyStack,
    OfferSlotPhase(TimingSlot),
    UnknownFlow(String),
    Halt(String),
    Cancelled,
}

/// Catalog entry flags (mirrors GD SequenceCatalog register_run).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunOpts {
    /// Envelope opens WOULD first (draw SPLIT); else WHEN.
    pub split_timing: bool,
    /// Envelope opens no pre-RESOLVE slot; handler uses [`SeqRuntime::offer_slot`].
    pub no_envelope_slot: bool,
}

impl SeqRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn causation_stack(&self) -> &[String] {
        &self.causation_stack
    }

    pub fn push_causation(&mut self, source_id: &str) {
        if !source_id.is_empty() {
            self.causation_stack.push(source_id.into());
        }
    }

    pub fn pop_causation(&mut self) {
        self.causation_stack.pop();
    }

    fn push_frame(&mut self, snap: &mut Snapshot, trigger: Trigger, opts: RunOpts) {
        let flow_id = trigger.sequence_id.clone();
        self.stack.frames.push(SeqFrame {
            trigger,
            phase: TimingSlot::Would,
            cancelled: false,
            split_timing: opts.split_timing,
            no_envelope_slot: opts.no_envelope_slot,
        });
        // Mirror onto Run.stack so Eff / host see the named-flow frame.
        snap.run.stack.push(Frame {
            flow_id,
            env: BTreeMap::new(),
            step_index: 0,
            cancelled: false,
            created: false,
            cont_after: String::new(),
        });
    }

    fn pop_frame(&mut self, snap: &mut Snapshot) {
        self.stack.frames.pop();
        snap.run.stack.pop();
    }

    fn emit_current(&mut self, slot: TimingSlot) {
        let depth = self.stack.depth();
        if let Some(frame) = self.stack.current_mut() {
            frame.phase = slot;
            let id = frame.trigger.sequence_id.clone();
            self.bus.emit(&id, slot, depth);
        }
    }

    /// Emit slot, then open ResponseWindow (COLLECT → pool → nest) for WOULD/WHEN/AFTER.
    fn run_slot(&mut self, snap: &mut Snapshot, slot: TimingSlot) -> Result<(), SeqError> {
        self.emit_current(slot);
        response::run_response_window(snap, self, slot)?;
        Ok(())
    }

    /// RESOLVE brick boundary: open WOULD or WHEN on the **current** frame.
    pub fn offer_slot(
        &mut self,
        snap: &mut Snapshot,
        slot: TimingSlot,
    ) -> Result<(), SeqError> {
        if self.stack.is_empty() {
            return Err(SeqError::EmptyStack);
        }
        if slot != TimingSlot::Would && slot != TimingSlot::When {
            return Err(SeqError::OfferSlotPhase(slot));
        }
        if self.stack.current().map(|f| f.cancelled).unwrap_or(false) {
            return Err(SeqError::Cancelled);
        }
        // 打开同时拍；传入 Would 不再另开一拍。随后 if/at 在结算位落下。
        self.run_slot(snap, TimingSlot::When)?;
        self.run_slot(snap, TimingSlot::Resolve)
    }

    /// Merge string payload onto the current named-flow frame (Assign 后戳 legs / subjects / target).
    pub fn patch_current_payload(&mut self, patch: impl IntoIterator<Item = (String, String)>) {
        if let Some(frame) = self.stack.current_mut() {
            for (k, v) in patch {
                frame.trigger.payload.insert(k, v);
            }
        }
    }

    /// Mark current frame cancelled (WOULD/WHEN interrupt). AFTER still skipped.
    pub fn cancel_current(&mut self, snap: &mut Snapshot) -> Result<(), SeqError> {
        let frame = self
            .stack
            .current_mut()
            .ok_or(SeqError::EmptyStack)?;
        frame.cancelled = true;
        if let Some(rf) = snap.run.stack.last_mut() {
            rf.cancelled = true;
        }
        Ok(())
    }

    /// Envelope: optional WOULD/WHEN → RESOLVE(resolve) → AFTER → pop.
    /// `nest` is identical (LIFO on the same stack).
    pub fn run<R>(
        &mut self,
        snap: &mut Snapshot,
        trigger: Trigger,
        opts: RunOpts,
        mut resolve: impl FnMut(&mut Snapshot, &mut SeqRuntime) -> Result<R, SeqError>,
    ) -> Result<R, SeqError> {
        self.push_frame(snap, trigger, opts);
        if !opts.no_envelope_slot && !opts.split_timing {
            // 默认信封：同时拍 would/when，再结算位 if/at。
            self.run_slot(snap, TimingSlot::When)?;
            if self.stack.current().map(|f| f.cancelled).unwrap_or(false) {
                self.pop_frame(snap);
                return Err(SeqError::Cancelled);
            }
            self.run_slot(snap, TimingSlot::Resolve)?;
        }
        if self.stack.current().map(|f| f.cancelled).unwrap_or(false) {
            self.pop_frame(snap);
            return Err(SeqError::Cancelled);
        }
        self.emit_current(TimingSlot::Resolve);
        let result = resolve(snap, self);
        let cancelled = self.stack.current().map(|f| f.cancelled).unwrap_or(false);
        if !cancelled {
            self.run_slot(snap, TimingSlot::After)?;
        }
        // Mirror cancel onto Run frame before pop.
        if let Some(rf) = snap.run.stack.last_mut() {
            rf.cancelled = cancelled;
        }
        self.pop_frame(snap);
        if cancelled {
            return Err(SeqError::Cancelled);
        }
        result
    }

    pub fn nest<R>(
        &mut self,
        snap: &mut Snapshot,
        trigger: Trigger,
        opts: RunOpts,
        resolve: impl FnMut(&mut Snapshot, &mut SeqRuntime) -> Result<R, SeqError>,
    ) -> Result<R, SeqError> {
        self.run(snap, trigger, opts, resolve)
    }

    /// Run a Catalog Eff body inside the RESOLVE brick (sync until Done).
    pub fn run_catalog_flow(
        &mut self,
        snap: &mut Snapshot,
        catalog: &Catalog,
        flow_id: &str,
        env: BTreeMap<String, String>,
        opts: RunOpts,
    ) -> Result<Snapshot, SeqError> {
        let body = catalog
            .get(flow_id)
            .map(|f| f.body.clone())
            .ok_or_else(|| SeqError::UnknownFlow(flow_id.into()))?;
        let trigger = Trigger {
            sequence_id: flow_id.into(),
            tags: Vec::new(),
            payload: env.clone(),
        };
        self.run(snap, trigger, opts, |snap, _rt| {
            // Env on mirrored frame.
            if let Some(frame) = snap.run.stack.last_mut() {
                frame.env = env.clone();
            }
            match eff::run_to_ask_or_done(snap.clone(), catalog, body.clone(), 256) {
                StepResult::Done { snap: out } => {
                    *snap = out;
                    Ok(())
                }
                StepResult::NeedAsk { .. } => Err(SeqError::Halt("ask in P6 shell".into())),
                StepResult::Halt { reason } => Err(SeqError::Halt(reason)),
                StepResult::Next { .. } => Err(SeqError::Halt("step budget".into())),
            }
        })?;
        Ok(snap.clone())
    }
}

/// Convenience: insert a Catalog flow with id.
pub fn insert_flow(catalog: &mut Catalog, id: impl Into<String>, body: Eff) {
    let id = id.into();
    catalog.insert(
        id.clone(),
        Flow {
            id,
            body,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use crate::world::{Board, Card, CardType, Face, Region};
    use std::collections::BTreeMap;

    fn snap_two_zones() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "C1".into(),
            Card {
                id: "C1".into(),
                definition_id: "C1".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "deck".into(),
            Region {
                id: "deck".into(),
                place: "deck".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["C1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap
    }

    #[test]
    fn envelope_when_resolve_after() {
        let mut rt = SeqRuntime::new();
        let mut snap = Snapshot::default();
        rt.run(
            &mut snap,
            Trigger::new("seq.effect.demo"),
            RunOpts::default(),
            |_s, _rt| Ok(()),
        )
        .unwrap();
        let slots: Vec<_> = rt.bus.events.iter().map(|e| e.slot).collect();
        assert_eq!(
            slots,
            vec![
                TimingSlot::When,
                TimingSlot::Resolve,
                TimingSlot::Resolve,
                TimingSlot::After
            ]
        );
        assert!(rt.stack.is_empty());
        assert!(snap.run.stack.is_empty());
    }

    #[test]
    fn split_timing_defers_when_beat() {
        let mut rt = SeqRuntime::new();
        let mut snap = Snapshot::default();
        rt.run(
            &mut snap,
            Trigger::new("seq.draw.investigator"),
            RunOpts {
                split_timing: true,
                ..RunOpts::default()
            },
            |_s, _rt| Ok(()),
        )
        .unwrap();
        assert_eq!(rt.bus.events[0].slot, TimingSlot::Resolve);
        assert_eq!(rt.bus.events[1].slot, TimingSlot::After);
    }

    #[test]
    fn no_envelope_offer_slot_in_resolve() {
        let mut rt = SeqRuntime::new();
        let mut snap = Snapshot::default();
        rt.run(
            &mut snap,
            Trigger::new("seq.effect.deal"),
            RunOpts {
                no_envelope_slot: true,
                ..RunOpts::default()
            },
            |s, rt| {
                rt.offer_slot(s, TimingSlot::Would)?;
                Ok(())
            },
        )
        .unwrap();
        let slots: Vec<_> = rt.bus.events.iter().map(|e| e.slot).collect();
        assert_eq!(
            slots,
            vec![
                TimingSlot::Resolve,
                TimingSlot::When,
                TimingSlot::Resolve,
                TimingSlot::After
            ]
        );
    }

    #[test]
    fn nest_deepens_then_pops() {
        let mut rt = SeqRuntime::new();
        let mut snap = Snapshot::default();
        let mut depths = Vec::new();
        rt.run(
            &mut snap,
            Trigger::new("seq.parent"),
            RunOpts::default(),
            |snap, rt| {
                depths.push(rt.stack.depth());
                rt.nest(
                    snap,
                    Trigger::new("seq.child"),
                    RunOpts::default(),
                    |_, rt| {
                        depths.push(rt.stack.depth());
                        Ok(())
                    },
                )?;
                depths.push(rt.stack.depth());
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(depths, vec![1, 2, 1]);
        assert!(rt.stack.is_empty());
        // parent WHEN, RESOLVE(if/at), RESOLVE, child WHEN, RESOLVE(if/at), RESOLVE, AFTER, parent AFTER
        assert_eq!(rt.bus.events.len(), 8);
        assert_eq!(rt.bus.events[3].sequence_id, "seq.child");
        assert_eq!(rt.bus.events[3].depth, 2);
    }

    #[test]
    fn cancel_skips_after() {
        let mut rt = SeqRuntime::new();
        let mut snap = Snapshot::default();
        let err = rt
            .run(
                &mut snap,
                Trigger::new("seq.x"),
                RunOpts::default(),
                |s, rt| {
                    rt.cancel_current(s)?;
                    Ok(())
                },
            )
            .unwrap_err();
        assert_eq!(err, SeqError::Cancelled);
        assert!(!rt.bus.events.iter().any(|e| e.slot == TimingSlot::After));
        assert!(rt.stack.is_empty());
    }

    #[test]
    fn catalog_flow_inside_resolve() {
        let mut catalog = Catalog::new();
        insert_flow(
            &mut catalog,
            "seq.draw.demo",
            Eff::Do(Intent::MoveCard {
                card_id: "C1".into(),
                from_region: "deck".into(),
                to_region: "hand".into(),
            }),
        );
        let mut rt = SeqRuntime::new();
        let mut snap = snap_two_zones();
        let out = rt
            .run_catalog_flow(
                &mut snap,
                &catalog,
                "seq.draw.demo",
                BTreeMap::new(),
                RunOpts {
                    split_timing: true,
                    ..RunOpts::default()
                },
            )
            .unwrap();
        assert!(out
            .data
            .board
            .regions
            .get("hand")
            .unwrap()
            .card_ids
            .contains(&"C1".into()));
        assert_eq!(rt.bus.events[0].slot, TimingSlot::Resolve);
        assert!(rt.stack.is_empty());
    }
}
