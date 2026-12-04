//! PlayerWindow **InitiationPool** (16 §7.3 · 06 §6 · 43 §2.4).
//!
//! Active initiation candidates during an open player time window (Fast play /
//! `[free]`). Sticky pool is interaction / Run focus — **not** Data
//! (prefs: PI 不落世界). Aligns with [`crate::initiation`] paths; **≠**
//! [`crate::response::ResponsePool`] (timing-window sticky responders).
//!
//! Thin slice: COLLECT eligible path/ability candidates + pool API
//! (join / withdraw / pick / lock / pulse). No UI countdown; no ResponseWindow
//! rewrite; no nest fire loop this wave.

use crate::choice::{pick_one, AutoChoiceMode};
use crate::initiation::{InitiationPath, WindowConstraint};
use crate::lead::current_lead;
use crate::legal::{legal, GuardedAct, LegalVerdict};
use crate::response::AbilityResponseMode;
use crate::zone::place_is_in_play;
use crate::world::Snapshot;

/// What may join a PlayerWindow InitiationPool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitiationOfferKind {
    /// Fast `PLAY_CARD` path (`PlayForm::FastWindow` / `FastTiming`).
    FastPlay,
    /// Free triggered ability (`[free]` / ArkhamDB `[fast]` text) in a PW.
    FreeTriggered,
}

/// Thin stand-in for a PlayerWindow-eligible initiation (path or free ability).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitiationCandidate {
    /// Stable pool member key.
    pub id: String,
    /// Bound [`InitiationPath::id`] (FastPlay) or ability id (FreeTriggered).
    pub path_or_ability_id: String,
    pub controller_id: String,
    pub source_id: String,
    pub subject_id: String,
    pub kind: InitiationOfferKind,
    /// Path window constraint (free → [`WindowConstraint::None`]).
    pub window: WindowConstraint,
    pub enabled: bool,
    /// `-1` = unlimited; `0` = exhausted.
    pub limit_remaining: i32,
    /// Batch `n` whitelist (`pw_intent_batch`); default 1.
    pub max_batch: u32,
    /// Empty = any open PlayerWindow id.
    pub required_window: String,
    /// No card instance / test synthetic — skip zone presence.
    pub synthetic: bool,
}

impl InitiationCandidate {
    /// Fast play path candidate (PlayAction paths return `None` — not PW pool).
    pub fn from_fast_path(
        path: &InitiationPath,
        controller_id: impl Into<String>,
    ) -> Option<Self> {
        if !path.play_form.waives_play_action() {
            return None;
        }
        let controller_id = controller_id.into();
        Some(Self {
            id: path.id.clone(),
            path_or_ability_id: path.id.clone(),
            controller_id,
            source_id: path.opened_by.clone().unwrap_or_default(),
            subject_id: path.subject_id.clone(),
            kind: InitiationOfferKind::FastPlay,
            window: path.window.clone(),
            enabled: true,
            limit_remaining: -1,
            max_batch: 1,
            required_window: String::new(),
            synthetic: path.opened_by.is_none() && path.subject_id.is_empty(),
        })
    }

    pub fn free_triggered(
        id: impl Into<String>,
        controller_id: impl Into<String>,
        source_id: impl Into<String>,
    ) -> Self {
        let id = id.into();
        let source_id = source_id.into();
        Self {
            path_or_ability_id: id.clone(),
            id,
            controller_id: controller_id.into(),
            source_id: source_id.clone(),
            subject_id: String::new(),
            kind: InitiationOfferKind::FreeTriggered,
            window: WindowConstraint::None,
            enabled: true,
            limit_remaining: -1,
            max_batch: 1,
            required_window: String::new(),
            synthetic: source_id.is_empty(),
        }
    }

    /// Clamp requested batch `n` against whitelist / `max_batch`.
    pub fn clamp_repeat(&self, requested: u32) -> u32 {
        let n = requested.max(1);
        if self.max_batch <= 1 {
            1
        } else {
            n.min(self.max_batch)
        }
    }
}

/// Open PlayerWindow snapshot for one COLLECT pass.
#[derive(Clone, Debug)]
pub struct PlayerWindowCtx<'a> {
    /// Framework / ST window id (e.g. `PW_INV_BEFORE_ACTION`).
    pub window_id: &'a str,
    /// Active investigator (turn owner) — for [`WindowConstraint::DuringControllerTurn`].
    pub active_investigator_id: &'a str,
    /// Window open (framework waiting / ST PW).
    pub window_open: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateFail {
    pub level: u8,
    pub reason: &'static str,
}

impl GateFail {
    fn new(level: u8, reason: &'static str) -> Self {
        Self { level, reason }
    }
}

/// COLLECT report: PlayerWindow-eligible initiation candidates (no Forced partition).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollectReport {
    pub candidates: Vec<InitiationCandidate>,
    pub rejected: Vec<(String, GateFail)>,
}

/// One sticky InitiationPool member (16 §7.3 entry + optional batch `n`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitiationPoolEntry {
    pub id: String,
    pub controller_id: String,
    pub repeat_count: u32,
}

/// Sticky initiation pool (16 §7.3) — interaction layer; optional Run.focus mirror.
///
/// ≠ [`crate::response::ResponsePool`]: active join while PW open; per-controller
/// limit 1; lock during settle; no Forced batch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitiationPool {
    entries: Vec<InitiationPoolEntry>,
    locked: bool,
    active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JoinError {
    WindowClosed,
    Locked,
    AlreadyIn,
    ControllerLimit,
    InvalidEntry,
}

impl InitiationPool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin_window(&mut self) {
        self.entries.clear();
        self.locked = false;
        self.active = true;
    }

    pub fn end_window(&mut self) {
        self.entries.clear();
        self.locked = false;
        self.active = false;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    pub fn lock(&mut self) {
        self.locked = true;
    }

    pub fn unlock(&mut self) {
        self.locked = false;
    }

    pub fn entries(&self) -> &[InitiationPoolEntry] {
        &self.entries
    }

    pub fn member_ids(&self) -> Vec<String> {
        self.entries.iter().map(|e| e.id.clone()).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.entries.iter().any(|e| e.id == id)
    }

    pub fn controller_has_entry(&self, controller_id: &str) -> bool {
        self.entries
            .iter()
            .any(|e| e.controller_id == controller_id)
    }

    /// Join after COLLECT / player enqueue. Per-controller limit 1 (16 §7.3.1).
    pub fn join(
        &mut self,
        id: impl Into<String>,
        controller_id: impl Into<String>,
        repeat_count: u32,
    ) -> Result<&InitiationPoolEntry, JoinError> {
        if !self.active {
            return Err(JoinError::WindowClosed);
        }
        if self.locked {
            return Err(JoinError::Locked);
        }
        let id = id.into();
        let controller_id = controller_id.into();
        if id.is_empty() || controller_id.is_empty() {
            return Err(JoinError::InvalidEntry);
        }
        if self.contains(&id) {
            return Err(JoinError::AlreadyIn);
        }
        if self.controller_has_entry(&controller_id) {
            return Err(JoinError::ControllerLimit);
        }
        self.entries.push(InitiationPoolEntry {
            id,
            controller_id,
            repeat_count: repeat_count.max(1),
        });
        Ok(self.entries.last().unwrap())
    }

    /// Withdraw before lock (controller must own the entry).
    pub fn withdraw(&mut self, id: &str, controller_id: &str) -> Result<(), JoinError> {
        if !self.active {
            return Err(JoinError::WindowClosed);
        }
        if self.locked {
            return Err(JoinError::Locked);
        }
        let Some(idx) = self.entries.iter().position(|e| e.id == id) else {
            return Err(JoinError::InvalidEntry);
        };
        if self.entries[idx].controller_id != controller_id {
            return Err(JoinError::InvalidEntry);
        }
        self.entries.remove(idx);
        Ok(())
    }

    /// After settle / refresh: drop members that fail `still_ok`.
    pub fn prune_with<F>(&mut self, mut still_ok: F)
    where
        F: FnMut(&InitiationPoolEntry) -> bool,
    {
        self.entries.retain(|e| still_ok(e));
    }

    /// Lead / AutoChoice picks **one** member (contention ≥2). Does not remove.
    pub fn pick_next(
        &self,
        mode: AutoChoiceMode,
        seed: u64,
        ask: Option<&dyn Fn(&[String]) -> String>,
    ) -> Option<String> {
        if self.entries.is_empty() {
            return None;
        }
        let ids = self.member_ids();
        Some(pick_one(&ids, mode, seed, ask))
    }

    /// Remove one released member (after pick + re-check).
    pub fn take(&mut self, id: &str) -> Option<InitiationPoolEntry> {
        let idx = self.entries.iter().position(|e| e.id == id)?;
        Some(self.entries.remove(idx))
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.locked = false;
    }
}

/// Thin pulse without timers (16 §7.3.1 headless): empty → close; 1 → sole; ≥2 → pick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PulseOutcome {
    /// Pool empty → close PlayerWindow (caller).
    WindowClose,
    /// Exactly one entry — lock/recheck/initiate that id.
    Sole { id: String, repeat_count: u32 },
    /// Contention — Lead/AutoChoice picked one to release.
    Contention {
        picked: String,
        repeat_count: u32,
    },
}

/// Headless / no-UI pulse step (no countdown). Pool must be active & unlocked.
pub fn pulse(
    pool: &InitiationPool,
    pick_mode: AutoChoiceMode,
    seed: u64,
) -> Result<PulseOutcome, JoinError> {
    if !pool.active {
        return Err(JoinError::WindowClosed);
    }
    if pool.locked {
        return Err(JoinError::Locked);
    }
    match pool.len() {
        0 => Ok(PulseOutcome::WindowClose),
        1 => {
            let e = &pool.entries[0];
            Ok(PulseOutcome::Sole {
                id: e.id.clone(),
                repeat_count: e.repeat_count,
            })
        }
        _ => {
            let picked = pool
                .pick_next(pick_mode, seed, None)
                .ok_or(JoinError::InvalidEntry)?;
            let repeat_count = pool
                .entries
                .iter()
                .find(|e| e.id == picked)
                .map(|e| e.repeat_count)
                .unwrap_or(1);
            Ok(PulseOutcome::Contention {
                picked,
                repeat_count,
            })
        }
    }
}

/// Whether a candidate should auto-join under PlayerWindow mode (16 §7.3.3).
///
/// `AUTO_JOIN` → join pool only (pin/highlight) — **never** silent fire.
/// Headless `ASK` without ask → false (stay off pool until manual enqueue).
pub fn decide_join(mode: AbilityResponseMode, ask: Option<&dyn Fn() -> bool>) -> bool {
    match mode {
        AbilityResponseMode::AutoJoin => true,
        AbilityResponseMode::AutoDecline => false,
        AbilityResponseMode::Ask => ask.map(|f| f()).unwrap_or(false),
    }
}

/// COLLECT: first failing gate, or `None` if eligible for this PlayerWindow.
///
/// Thin gates (no L6 cost / L7 dry-run — Initiation validity stays separate).
pub fn first_fail_collect(
    cand: &InitiationCandidate,
    snap: &Snapshot,
    ctx: &PlayerWindowCtx<'_>,
) -> Option<GateFail> {
    if !ctx.window_open {
        return Some(GateFail::new(0, "window_closed"));
    }
    if !cand.required_window.is_empty() && cand.required_window != ctx.window_id {
        return Some(GateFail::new(0, "window_mismatch"));
    }
    if let Some(f) = gate_enabled_zone(cand, snap) {
        return Some(f);
    }
    if let Some(f) = gate_window_constraint(cand, ctx) {
        return Some(f);
    }
    if let Some(f) = gate_fast_form(cand) {
        return Some(f);
    }
    if let Some(f) = gate_restriction(cand, snap) {
        return Some(f);
    }
    gate_limit(cand)
}

pub fn passes_collect(
    cand: &InitiationCandidate,
    snap: &Snapshot,
    ctx: &PlayerWindowCtx<'_>,
) -> bool {
    first_fail_collect(cand, snap, ctx).is_none()
}

/// Collect PlayerWindow-eligible Fast play / free-triggered candidates.
pub fn collect_eligible(
    cands: &[InitiationCandidate],
    snap: &Snapshot,
    ctx: &PlayerWindowCtx<'_>,
) -> CollectReport {
    let mut report = CollectReport::default();
    for cand in cands {
        match first_fail_collect(cand, snap, ctx) {
            Some(fail) => report.rejected.push((cand.id.clone(), fail)),
            None => report.candidates.push(cand.clone()),
        }
    }
    report
        .candidates
        .sort_by(|a, b| a.id.cmp(&b.id));
    report
}

/// Build FastPlay candidates from offered [`InitiationPath`]s (skips PlayAction).
pub fn candidates_from_paths(
    paths: &[InitiationPath],
    controller_id: &str,
) -> Vec<InitiationCandidate> {
    paths
        .iter()
        .filter_map(|p| InitiationCandidate::from_fast_path(p, controller_id))
        .collect()
}

/// Offer auto-join for eligible candidates not already pooled.
///
/// Unlike ResponsePool: **no permanent decline set** — AutoDecline / Ask-no only
/// skips this offer; manual [`InitiationPool::join`] remains allowed (16 §7.3.3).
pub fn offer_joins(
    pool: &mut InitiationPool,
    candidates: &[InitiationCandidate],
    mode_for: &dyn Fn(&InitiationCandidate) -> AbilityResponseMode,
    ask_for: &dyn Fn(&InitiationCandidate) -> bool,
) -> Vec<String> {
    let mut joined = Vec::new();
    for cand in candidates {
        if pool.contains(&cand.id) || pool.controller_has_entry(&cand.controller_id) {
            continue;
        }
        let mode = mode_for(cand);
        if decide_join(mode, Some(&|| ask_for(cand))) {
            let n = cand.clamp_repeat(1);
            if pool
                .join(cand.id.clone(), cand.controller_id.clone(), n)
                .is_ok()
            {
                joined.push(cand.id.clone());
            }
        }
    }
    joined
}

/// Re-validate pool members; drop illegal entries.
pub fn prune_pool(
    pool: &mut InitiationPool,
    cands: &[InitiationCandidate],
    snap: &Snapshot,
    ctx: &PlayerWindowCtx<'_>,
) {
    pool.prune_with(|entry| {
        cands
            .iter()
            .find(|c| c.id == entry.id)
            .map(|c| passes_collect(c, snap, ctx))
            .unwrap_or(false)
    });
}

/// Mirror pool member ids into `run.focus.initiation_pool_ids` (Run, not Data).
pub fn sync_pool_to_focus(snap: &mut Snapshot, pool: &InitiationPool) {
    snap.run.focus.initiation_pool_ids = pool.member_ids();
}

/// Load sticky members from Run focus (controller_id empty until re-join metadata).
pub fn load_pool_from_focus(snap: &Snapshot) -> InitiationPool {
    let mut pool = InitiationPool::new();
    pool.begin_window();
    for id in &snap.run.focus.initiation_pool_ids {
        // Focus only mirrors ids; controller recovered as id placeholder for restore tests.
        let _ = pool.join(id.clone(), format!("ctrl:{id}"), 1);
    }
    pool
}

/// Lead seat id for contention pick.
pub fn lead_decider_id(snap: &Snapshot) -> String {
    current_lead(snap).to_string()
}

fn gate_enabled_zone(cand: &InitiationCandidate, snap: &Snapshot) -> Option<GateFail> {
    if !cand.enabled {
        return Some(GateFail::new(1, "disabled"));
    }
    if cand.synthetic || cand.source_id.is_empty() {
        // Fast subject may still need a card in hand/play for non-synthetic.
        if cand.kind == InitiationOfferKind::FastPlay
            && !cand.subject_id.is_empty()
            && !cand.synthetic
        {
            return gate_subject_zone(cand, snap);
        }
        return None;
    }
    if snap.data.board.cards.get(&cand.source_id).is_none() {
        return None; // unknown → synthetic stand-in
    }
    let Some(place) = card_region_place(snap, &cand.source_id) else {
        return Some(GateFail::new(1, "source_zone"));
    };
    if triggerable_place(&place) {
        None
    } else {
        Some(GateFail::new(1, "source_zone"))
    }
}

fn gate_subject_zone(cand: &InitiationCandidate, snap: &Snapshot) -> Option<GateFail> {
    if snap.data.board.cards.get(&cand.subject_id).is_none() {
        return None;
    }
    let Some(place) = card_region_place(snap, &cand.subject_id) else {
        return Some(GateFail::new(1, "source_zone"));
    };
    // Fast event typically from hand; asset free from play.
    if place == "hand" || triggerable_place(&place) {
        None
    } else {
        Some(GateFail::new(1, "source_zone"))
    }
}

fn gate_window_constraint(
    cand: &InitiationCandidate,
    ctx: &PlayerWindowCtx<'_>,
) -> Option<GateFail> {
    if cand.window == WindowConstraint::DuringControllerTurn {
        if ctx.active_investigator_id.is_empty()
            || cand.controller_id != ctx.active_investigator_id
        {
            return Some(GateFail::new(2, "window_not_controller_turn"));
        }
    }
    None
}

fn gate_fast_form(cand: &InitiationCandidate) -> Option<GateFail> {
    // PlayAction must never enter InitiationPool (ActionRequest path).
    if cand.kind == InitiationOfferKind::FastPlay {
        // Constructor already filters; defend against hand-built structs.
        match cand.window {
            WindowConstraint::None | WindowConstraint::DuringControllerTurn => None,
        }
    } else {
        None
    }
}

fn gate_restriction(cand: &InitiationCandidate, snap: &Snapshot) -> Option<GateFail> {
    let actor = if cand.controller_id.is_empty() {
        return None;
    } else {
        &cand.controller_id
    };
    let act = match cand.kind {
        InitiationOfferKind::FastPlay => GuardedAct::Play {
            actor_id: actor.clone(),
        },
        InitiationOfferKind::FreeTriggered => GuardedAct::Trigger {
            actor_id: actor.clone(),
        },
    };
    match legal(&snap.data, &act) {
        LegalVerdict::Ok => None,
        LegalVerdict::Forbid => Some(GateFail::new(4, "restriction_forbid")),
    }
}

fn gate_limit(cand: &InitiationCandidate) -> Option<GateFail> {
    if cand.limit_remaining == 0 {
        Some(GateFail::new(5, "limit_reached"))
    } else {
        None
    }
}

fn card_region_place(snap: &Snapshot, card_id: &str) -> Option<String> {
    snap.data.board.regions.values().find_map(|r| {
        if r.card_ids.iter().any(|id| id == card_id) {
            Some(r.place.clone())
        } else {
            None
        }
    })
}

fn triggerable_place(place: &str) -> bool {
    place_is_in_play(place)
        || matches!(
            place,
            "hand" | "limbo" | "scenario_reference" | "attached"
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::initiation::{default_play_path, offer_chuck_play_paths, PlayForm};
    use crate::world::{
        Board, Card, CardType, Face, GatePayload, GateScope, GuardPolarity, InfoShell, Policy,
        PolicyBody, Region, Seat,
    };
    use std::collections::BTreeMap;

    fn empty_snap() -> Snapshot {
        Snapshot::default()
    }

    fn pw<'a>(window: &'a str, active: &'a str, open: bool) -> PlayerWindowCtx<'a> {
        PlayerWindowCtx {
            window_id: window,
            active_investigator_id: active,
            window_open: open,
        }
    }

    fn card(id: &str, owner: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Asset,
            owner_id: owner.into(),
            controller_id: owner.into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn snap_with_asset_in(place: &str) -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("asset1".into(), card("asset1", "inv1"));
        let mut regions = BTreeMap::new();
        regions.insert(
            "r1".into(),
            Region {
                id: "r1".into(),
                place: place.into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["asset1".into()],
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap.data.framework.lead_investigator_id = "inv1".into();
        snap
    }

    #[test]
    fn collect_fast_and_free_skips_play_action() {
        let snap = empty_snap();
        let ctx = pw("PW_INV_BEFORE_ACTION", "inv1", true);
        let offer = offer_chuck_play_paths("event", false, Some("chuck"));
        let mut cands = candidates_from_paths(&offer.paths, "inv1");
        cands.push(InitiationCandidate::free_triggered("free1", "inv1", ""));
        // default PlayAction path must not appear
        assert!(!cands.iter().any(|c| {
            c.path_or_ability_id.contains("default") && c.kind == InitiationOfferKind::FastPlay
        }));
        assert!(cands.iter().any(|c| c.id.contains("chuck_fast")));
        let rep = collect_eligible(&cands, &snap, &ctx);
        // DuringControllerTurn: active == inv1 → fast ok; free ok
        assert!(rep.candidates.iter().any(|c| c.id.contains("chuck_fast")));
        assert!(rep.candidates.iter().any(|c| c.id == "free1"));
    }

    #[test]
    fn window_closed_rejects() {
        let snap = empty_snap();
        let ctx = pw("PW_INV_BEFORE_ACTION", "inv1", false);
        let cand = InitiationCandidate::free_triggered("f", "inv1", "");
        assert_eq!(
            first_fail_collect(&cand, &snap, &ctx).unwrap().reason,
            "window_closed"
        );
    }

    #[test]
    fn during_controller_turn_requires_active() {
        let snap = empty_snap();
        let ctx = pw("PW_INV_BEFORE_ACTION", "inv2", true);
        let offer = offer_chuck_play_paths("event", false, Some("chuck"));
        let fast = InitiationCandidate::from_fast_path(
            offer
                .paths
                .iter()
                .find(|p| p.play_form == PlayForm::FastWindow)
                .unwrap(),
            "inv1",
        )
        .unwrap();
        assert_eq!(
            first_fail_collect(&fast, &snap, &ctx).unwrap().reason,
            "window_not_controller_turn"
        );
    }

    #[test]
    fn play_action_path_not_candidated() {
        let path = default_play_path("event", false);
        assert!(InitiationCandidate::from_fast_path(&path, "inv1").is_none());
    }

    #[test]
    fn printed_fast_default_is_candidated() {
        let path = default_play_path("event", true);
        let c = InitiationCandidate::from_fast_path(&path, "inv1").unwrap();
        assert_eq!(c.kind, InitiationOfferKind::FastPlay);
    }

    #[test]
    fn l1_rejects_discard_source() {
        let snap = snap_with_asset_in("discard");
        let ctx = pw("PW_INV_BEFORE_ACTION", "inv1", true);
        let mut cand = InitiationCandidate::free_triggered("f", "inv1", "asset1");
        cand.synthetic = false;
        assert_eq!(
            first_fail_collect(&cand, &snap, &ctx).unwrap().reason,
            "source_zone"
        );
    }

    #[test]
    fn l1_allows_play_area_source() {
        let snap = snap_with_asset_in("play_area");
        let ctx = pw("PW_INV_BEFORE_ACTION", "inv1", true);
        let mut cand = InitiationCandidate::free_triggered("f", "inv1", "asset1");
        cand.synthetic = false;
        assert!(passes_collect(&cand, &snap, &ctx));
    }

    #[test]
    fn peril_blocks_other_controller_trigger() {
        let mut snap = empty_snap();
        snap.data.constraints.policies.insert(
            "peril".into(),
            Policy {
                shell: InfoShell {
                    id: "peril".into(),
                    source_card_id: "enc1".into(),
                    subject: crate::world::Subject::Bound {
                        card_id: "enc1".into(),
                    },
                    lifetime: "while_in_play".into(),
                    bound_id: String::new(),
                },
                body: PolicyBody::GuardIntent {
                    polarity: GuardPolarity::Restrict,
                    gate: GatePayload::Trigger {
                        scope: GateScope::Peril {
                            drawer_id: "inv1".into(),
                            drawn_card_id: "enc1".into(),
                            encounter_frame_id: "f1".into(),
                        },
                    },
                },
            },
        );
        let ctx = pw("PW_INV_BEFORE_ACTION", "inv1", true);
        let blocked = InitiationCandidate::free_triggered("f2", "inv2", "");
        assert_eq!(
            first_fail_collect(&blocked, &snap, &ctx).unwrap().reason,
            "restriction_forbid"
        );
        let drawer = InitiationCandidate::free_triggered("f1", "inv1", "");
        assert!(passes_collect(&drawer, &snap, &ctx));
    }

    #[test]
    fn limit_exhausted() {
        let snap = empty_snap();
        let ctx = pw("PW_X", "inv1", true);
        let mut cand = InitiationCandidate::free_triggered("f", "inv1", "");
        cand.limit_remaining = 0;
        assert_eq!(first_fail_collect(&cand, &snap, &ctx).unwrap().level, 5);
    }

    #[test]
    fn pool_join_controller_limit_withdraw_focus() {
        let mut snap = empty_snap();
        snap.data.framework.lead_investigator_id = "inv1".into();
        let mut pool = InitiationPool::new();
        pool.begin_window();
        assert!(pool.join("a", "inv1", 1).is_ok());
        assert_eq!(
            pool.join("b", "inv1", 1).unwrap_err(),
            JoinError::ControllerLimit
        );
        assert!(pool.join("b", "inv2", 1).is_ok());
        assert_eq!(pool.len(), 2);
        let picked = pool
            .pick_next(AutoChoiceMode::RegistrationOrder, 0, None)
            .unwrap();
        assert_eq!(picked, "a");
        assert!(pool.withdraw("a", "inv1").is_ok());
        assert!(!pool.contains("a"));
        sync_pool_to_focus(&mut snap, &pool);
        assert_eq!(snap.run.focus.initiation_pool_ids, vec!["b".to_string()]);
        assert!(snap.run.focus.response_pool_ids.is_empty());
        assert_eq!(lead_decider_id(&snap), "inv1");
    }

    #[test]
    fn pool_lock_rejects_join() {
        let mut pool = InitiationPool::new();
        pool.begin_window();
        pool.lock();
        assert_eq!(
            pool.join("a", "inv1", 1).unwrap_err(),
            JoinError::Locked
        );
    }

    #[test]
    fn pulse_empty_sole_contention() {
        let mut pool = InitiationPool::new();
        pool.begin_window();
        assert_eq!(
            pulse(&pool, AutoChoiceMode::RegistrationOrder, 0).unwrap(),
            PulseOutcome::WindowClose
        );
        pool.join("only", "inv1", 2).unwrap();
        assert_eq!(
            pulse(&pool, AutoChoiceMode::RegistrationOrder, 0).unwrap(),
            PulseOutcome::Sole {
                id: "only".into(),
                repeat_count: 2,
            }
        );
        pool.join("other", "inv2", 1).unwrap();
        match pulse(&pool, AutoChoiceMode::RegistrationOrder, 0).unwrap() {
            PulseOutcome::Contention { picked, .. } => {
                assert!(picked == "only" || picked == "other");
            }
            other => panic!("expected contention, got {other:?}"),
        }
    }

    #[test]
    fn offer_joins_auto_join_not_decline_ask() {
        let mut pool = InitiationPool::new();
        pool.begin_window();
        let cands = vec![
            InitiationCandidate::free_triggered("ask_yes", "inv1", ""),
            InitiationCandidate::free_triggered("auto", "inv2", ""),
            InitiationCandidate::free_triggered("no", "inv3", ""),
        ];
        let joined = offer_joins(
            &mut pool,
            &cands,
            &|c| match c.id.as_str() {
                "auto" => AbilityResponseMode::AutoJoin,
                "no" => AbilityResponseMode::AutoDecline,
                _ => AbilityResponseMode::Ask,
            },
            &|c| c.id == "ask_yes",
        );
        assert_eq!(joined, vec!["ask_yes".to_string(), "auto".to_string()]);
        // AutoDecline skipped auto-offer but manual join still allowed.
        assert!(!pool.contains("no"));
        assert!(pool.join("no", "inv3", 1).is_ok());
    }

    #[test]
    fn prune_drops_illegal() {
        let snap = empty_snap();
        let ctx = pw("PW_X", "inv1", true);
        let ok = InitiationCandidate::free_triggered("ok", "inv1", "");
        let mut bad = InitiationCandidate::free_triggered("bad", "inv2", "");
        bad.limit_remaining = 0;
        let cands = [ok, bad];
        let mut pool = InitiationPool::new();
        pool.begin_window();
        pool.join("ok", "inv1", 1).unwrap();
        pool.join("bad", "inv2", 1).unwrap();
        prune_pool(&mut pool, &cands, &snap, &ctx);
        assert!(pool.contains("ok"));
        assert!(!pool.contains("bad"));
    }

    #[test]
    fn clamp_repeat_respects_max_batch() {
        let mut cand = InitiationCandidate::free_triggered("batch", "inv1", "");
        assert_eq!(cand.clamp_repeat(5), 1);
        cand.max_batch = 3;
        assert_eq!(cand.clamp_repeat(5), 3);
        assert_eq!(cand.clamp_repeat(2), 2);
    }

    #[test]
    fn focus_mirror_cleared_on_end_window() {
        let mut snap = empty_snap();
        let mut pool = InitiationPool::new();
        pool.begin_window();
        pool.join("a", "inv1", 1).unwrap();
        sync_pool_to_focus(&mut snap, &pool);
        assert!(!snap.run.focus.initiation_pool_ids.is_empty());
        pool.end_window();
        sync_pool_to_focus(&mut snap, &pool);
        assert!(snap.run.focus.initiation_pool_ids.is_empty());
        // PI must not write Data
        assert!(snap.data.facts.chronicle.remembered.is_empty());
    }

    #[test]
    fn required_window_mismatch() {
        let snap = empty_snap();
        let ctx = pw("PW_INV_BEFORE_ACTION", "inv1", true);
        let mut cand = InitiationCandidate::free_triggered("st_only", "inv1", "");
        cand.required_window = "PW_SKILL_TEST_AFTER_COMMIT".into();
        assert_eq!(
            first_fail_collect(&cand, &snap, &ctx).unwrap().reason,
            "window_mismatch"
        );
    }
}
