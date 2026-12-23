//! ResponseWindow / Eligibility COLLECT + nest fire (16 §7.1 · 06 §5–§6 · 17 W3).
//!
//! Timing-window responders: **reaction** + **free-triggered** (`[free]` /
//! ArkhamDB `[fast]` text). COLLECT = objective L1–L5 (no L6 cost / L7 dry-run).
//! Sticky [`ResponsePool`] is interaction / Run focus — **not** Data
//! (prefs: PI 不落世界). Timing itself has no priority; [`ResponseSpec::priority`]
//! belongs to the responder.
//!
//! SeqRuntime simultaneous (would/when/if/at) / after → COLLECT → Forced auto nest → optional pool
//! pick → nest `seq.ability.resolve`. No UI countdown.
//! PlayerWindow active pool → [`crate::initiation_pool`] (≠ this module).

use std::collections::{BTreeMap, BTreeSet};

use crate::catalog::Catalog;
use crate::choice::{pick_one, AutoChoiceMode};
use crate::eff::{self, Eff, StepResult};
use crate::intent::{commit, Intent};
use crate::lead::current_lead;
use crate::legal::{legal, GuardedAct, LegalVerdict};
use crate::seq::{RunOpts, SeqError, SeqRuntime, TimingSlot, Trigger};
use crate::zone::place_is_in_play;
use crate::world::Snapshot;

/// Named flow nested when a collected responder is released (thin Initiation stand-in).
pub const ABILITY_RESOLVE_FLOW: &str = "seq.ability.resolve";

/// Safety cap for sticky-pool refresh rounds in one timing window.
const MAX_WINDOW_ROUNDS: u32 = 64;

/// Optional response preference (16 §7.1.3) — session / Gate config, not Data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AbilityResponseMode {
    /// Ask controller whether to join the pool (headless: use ask / default skip).
    #[default]
    Ask,
    /// Eligible → silent join.
    AutoJoin,
    /// Never join (no ask).
    AutoDecline,
}

/// Ability shape that may answer a timing window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseAbilityKind {
    /// Forced – auto Initiation; **not** pooled.
    Forced,
    /// `[reaction]` — controller may join ResponsePool.
    Reaction,
    /// Free triggered (`[free]` / ArkhamDB `[fast]` text) hooked to this timing.
    FreeTriggered,
}

impl ResponseAbilityKind {
    pub fn enters_response_pool(self) -> bool {
        matches!(self, Self::Reaction | Self::FreeTriggered)
    }

    /// Ability-type rank (smaller first). Forced as a whole before Reaction /
    /// FreeTriggered. Timing-word rank is compared only after this.
    pub fn type_rank(self) -> u8 {
        match self {
            Self::Forced => 0,
            Self::Reaction | Self::FreeTriggered => 1,
        }
    }
}

/// Thin AbilitySpec stand-in for COLLECT / pool (not a full Initiation path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResponseSpec {
    /// Stable id used as pool member key.
    pub id: String,
    pub ability_id: String,
    pub source_id: String,
    pub controller_id: String,
    pub definition_id: String,
    pub kind: ResponseAbilityKind,
    /// L0 subscription: named flow id.
    pub sequence_id: String,
    /// L0 subscription: simultaneous (`When`/`Would`) / AFTER.
    pub slot: TimingSlot,
    /// 时点用语维（15b 对照表）。
    pub timing_word: crate::seq::TimingWord,
    /// 兼容旧字段；would 已是用语。
    pub rewrite_head: bool,
    /// Responder FrameworkPriority band (not a property of the timing).
    pub priority: i32,
    pub enabled: bool,
    /// `-1` = unlimited; `0` = exhausted (L5).
    pub limit_remaining: i32,
    /// Thin L3: every tag must appear in the window tag set (empty = always ok).
    pub required_tags: Vec<String>,
    /// No card instance / test synthetic — skip L1 zone presence.
    pub synthetic: bool,
}

impl ResponseSpec {
    pub fn reaction(
        id: impl Into<String>,
        sequence_id: impl Into<String>,
        slot: TimingSlot,
        controller_id: impl Into<String>,
        source_id: impl Into<String>,
    ) -> Self {
        let id = id.into();
        let source_id = source_id.into();
        Self {
            ability_id: id.clone(),
            id,
            source_id: source_id.clone(),
            controller_id: controller_id.into(),
            definition_id: String::new(),
            kind: ResponseAbilityKind::Reaction,
            sequence_id: sequence_id.into(),
            slot,
            timing_word: if matches!(slot, TimingSlot::After) {
                crate::seq::TimingWord::After
            } else if matches!(slot, TimingSlot::Would) {
                crate::seq::TimingWord::Would
            } else {
                crate::seq::TimingWord::When
            },
            rewrite_head: false,
            priority: 0,
            enabled: true,
            limit_remaining: -1,
            required_tags: Vec::new(),
            synthetic: source_id.is_empty(),
        }
    }

    pub fn free_triggered(
        id: impl Into<String>,
        sequence_id: impl Into<String>,
        slot: TimingSlot,
        controller_id: impl Into<String>,
        source_id: impl Into<String>,
    ) -> Self {
        let mut s = Self::reaction(id, sequence_id, slot, controller_id, source_id);
        s.kind = ResponseAbilityKind::FreeTriggered;
        s
    }

    pub fn forced(
        id: impl Into<String>,
        sequence_id: impl Into<String>,
        slot: TimingSlot,
        source_id: impl Into<String>,
    ) -> Self {
        let mut s = Self::reaction(id, sequence_id, slot, "", source_id);
        s.kind = ResponseAbilityKind::Forced;
        s
    }
}

/// Window snapshot for one COLLECT pass (L0 already implied by caller filter,
/// or re-checked here).
#[derive(Clone, Debug)]
pub struct CollectCtx<'a> {
    pub sequence_id: &'a str,
    pub slot: TimingSlot,
    pub tags: &'a [String],
    /// Sources currently resolving — L2 self-response block.
    pub causation_stack: &'a [String],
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

/// COLLECT partition: Forced (auto) vs optional pool candidates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollectReport {
    pub forced: Vec<ResponseSpec>,
    pub optional: Vec<ResponseSpec>,
    pub rejected: Vec<(String, GateFail)>,
}

/// Sticky response pool (16 §7.1) — interaction layer; optional Run.focus mirror.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResponsePool {
    members: Vec<String>,
    declined: BTreeSet<String>,
}

impl ResponsePool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn members(&self) -> &[String] {
        &self.members
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    pub fn len(&self) -> usize {
        self.members.len()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.members.iter().any(|m| m == id)
    }

    pub fn is_declined(&self, id: &str) -> bool {
        self.declined.contains(id)
    }

    /// Controller joins after COLLECT (or AUTO_JOIN). No-op if already in / declined.
    pub fn join(&mut self, id: impl Into<String>) -> bool {
        let id = id.into();
        if self.declined.contains(&id) || self.contains(&id) {
            return false;
        }
        self.members.push(id);
        true
    }

    /// Withdraw before Lead locks a pick (16 §7.1).
    pub fn withdraw(&mut self, id: &str) -> bool {
        let before = self.members.len();
        self.members.retain(|m| m != id);
        before != self.members.len()
    }

    /// Mark declined for this window (AUTO_DECLINE / ask=no).
    pub fn decline(&mut self, id: impl Into<String>) {
        let id = id.into();
        self.withdraw(&id);
        self.declined.insert(id);
    }

    /// After nest / refresh: drop members that fail `still_ok`.
    pub fn prune_with<F>(&mut self, mut still_ok: F)
    where
        F: FnMut(&str) -> bool,
    {
        self.members.retain(|id| still_ok(id));
    }

    /// Lead picks **one** member to release (AutoChoiceMode; thin = RANDOM default).
    ///
    /// Does **not** remove from the pool — caller locks / removes after re-check.
    pub fn pick_next(
        &self,
        mode: AutoChoiceMode,
        seed: u64,
        ask: Option<&dyn Fn(&[String]) -> String>,
    ) -> Option<String> {
        if self.members.is_empty() {
            return None;
        }
        Some(pick_one(&self.members, mode, seed, ask))
    }

    /// Remove one released member (after Lead pick + re-check).
    pub fn take(&mut self, id: &str) -> bool {
        self.withdraw(id)
    }

    pub fn clear(&mut self) {
        self.members.clear();
        self.declined.clear();
    }
}

/// Whether an optional responder should join the pool under `mode`.
///
/// `ask` is only consulted for [`AbilityResponseMode::Ask`]. Headless without
/// ask → **false** (skip / decline), matching GD conservative default.
pub fn decide_join(mode: AbilityResponseMode, ask: Option<&dyn Fn() -> bool>) -> bool {
    match mode {
        AbilityResponseMode::AutoJoin => true,
        AbilityResponseMode::AutoDecline => false,
        AbilityResponseMode::Ask => ask.map(|f| f()).unwrap_or(false),
    }
}

fn fires_in_window(spec: &ResponseSpec, window: TimingSlot) -> bool {
    match window {
        TimingSlot::When | TimingSlot::Would => spec.timing_word.listen_simultaneous(),
        TimingSlot::Resolve => spec.timing_word.listen_resolve(),
        TimingSlot::After => {
            spec.timing_word == crate::seq::TimingWord::After || spec.slot == TimingSlot::After
        }
    }
}

/// L0–L5 COLLECT: first failing gate, or `None` if eligible.
///
/// L0 = `(sequence_id, slot)` match. L6/L7 are **not** run.
pub fn first_fail_collect(
    spec: &ResponseSpec,
    snap: &Snapshot,
    ctx: &CollectCtx<'_>,
) -> Option<GateFail> {
    if spec.sequence_id != ctx.sequence_id || !fires_in_window(spec, ctx.slot) {
        return Some(GateFail::new(0, "l0_subscribe_mismatch"));
    }
    if let Some(f) = gate_l1(spec, snap) {
        return Some(f);
    }
    if let Some(f) = gate_l2(spec, ctx) {
        return Some(f);
    }
    if let Some(f) = gate_l3(spec, ctx) {
        return Some(f);
    }
    if let Some(f) = gate_l4(spec, snap) {
        return Some(f);
    }
    gate_l5(spec)
}

pub fn passes_collect(spec: &ResponseSpec, snap: &Snapshot, ctx: &CollectCtx<'_>) -> bool {
    first_fail_collect(spec, snap, ctx).is_none()
}

/// Collect eligible Forced vs optional (reaction / free-triggered) candidates.
///
/// Forced and optional are already split (ability type as a whole). Within a
/// list: ability-type rank, then responder `priority` desc, then timing-word
/// rank, then `id` asc. Timing itself has no priority; a timing word must not
/// outrank a higher ability type.
pub fn collect_eligible(
    specs: &[ResponseSpec],
    snap: &Snapshot,
    ctx: &CollectCtx<'_>,
) -> CollectReport {
    let mut report = CollectReport::default();
    for spec in specs {
        match first_fail_collect(spec, snap, ctx) {
            Some(fail) => report.rejected.push((spec.id.clone(), fail)),
            None => {
                if spec.kind.enters_response_pool() {
                    report.optional.push(spec.clone());
                } else {
                    report.forced.push(spec.clone());
                }
            }
        }
    }
    sort_by_responder_priority(&mut report.forced);
    sort_by_responder_priority(&mut report.optional);
    report
}

fn sort_by_responder_priority(list: &mut [ResponseSpec]) {
    list.sort_by(|a, b| {
        a.kind
            .type_rank()
            .cmp(&b.kind.type_rank())
            .then_with(|| b.priority.cmp(&a.priority))
            .then_with(|| a.timing_word.rank().cmp(&b.timing_word.rank()))
            .then_with(|| a.id.cmp(&b.id))
    });
}

/// Offer join for each optional candidate not already pooled / declined / resolved.
pub fn offer_joins(
    pool: &mut ResponsePool,
    optional: &[ResponseSpec],
    resolved: &BTreeSet<String>,
    mode_for: &dyn Fn(&ResponseSpec) -> AbilityResponseMode,
    ask_for: &dyn Fn(&ResponseSpec) -> bool,
) -> Vec<String> {
    let mut joined = Vec::new();
    for spec in optional {
        if resolved.contains(&spec.id) || pool.contains(&spec.id) || pool.is_declined(&spec.id) {
            continue;
        }
        let mode = mode_for(spec);
        if decide_join(mode, Some(&|| ask_for(spec))) {
            if pool.join(spec.id.clone()) {
                joined.push(spec.id.clone());
            }
        } else {
            pool.decline(spec.id.clone());
        }
    }
    joined
}

/// Re-validate pool members against COLLECT; drop illegal entries.
pub fn prune_pool(
    pool: &mut ResponsePool,
    specs: &[ResponseSpec],
    snap: &Snapshot,
    ctx: &CollectCtx<'_>,
) {
    pool.prune_with(|id| {
        specs
            .iter()
            .find(|s| s.id == id)
            .map(|spec| passes_collect(spec, snap, ctx))
            .unwrap_or(false)
    });
}

/// Mirror pool member ids into `run.focus.response_pool_ids` (Run, not Data).
pub fn sync_pool_to_focus(snap: &mut Snapshot, pool: &ResponsePool) {
    snap.run.focus.response_pool_ids = pool.members().to_vec();
}

/// Load sticky members from Run focus (e.g. after restore). Declined set cleared.
pub fn load_pool_from_focus(snap: &Snapshot) -> ResponsePool {
    let mut pool = ResponsePool::new();
    for id in &snap.run.focus.response_pool_ids {
        pool.join(id.clone());
    }
    pool
}

/// Lead seat id for pool pick (empty → still pick via AutoChoice among members).
pub fn lead_decider_id(snap: &Snapshot) -> String {
    current_lead(snap).to_string()
}

/// What to run inside nested [`ABILITY_RESOLVE_FLOW`] (Eff / Intents; not Gate UI).
#[derive(Clone, Debug)]
pub enum ResponseFireBody {
    /// Nest only — prove stack/bus; no Data write.
    Trace,
    /// Nest + commit intents (vertical proof of CREATED settle under nest).
    Intents(Vec<Intent>),
    /// Read `token_on_card` at fire time → ChronicleRemember (will-take / AFTER proofs).
    RememberTokenCount {
        subject_id: String,
        token_type: String,
        key: String,
    },
    /// Read the card's current region `place` at fire time → ChronicleRemember.
    RecordCardPlace {
        card_id: String,
        key: String,
    },
    /// Read `snap.run.memory[ns][key]` → ChronicleRemember (Assign 后 legs 可读).
    RememberRunMemory {
        ns: String,
        key: String,
        remember_as: String,
    },
    /// Reduce already-assigned pending points (`seq.effect.cancel_damage_horror` unwrap stand-in).
    ReduceAssigned {
        shares: Vec<serde_json::Value>,
        max_total: i32,
        remember_as: String,
    },
    /// Eff algebra leaf under the ability-resolve nest (Composition stand-in).
    Eff(Eff),
}

/// Subscription row: AbilitySpec stand-in + fire body (Mount-like table for responders).
#[derive(Clone, Debug)]
pub struct ResponseEntry {
    pub spec: ResponseSpec,
    pub body: ResponseFireBody,
}

impl ResponseEntry {
    pub fn new(spec: ResponseSpec, body: ResponseFireBody) -> Self {
        Self { spec, body }
    }

    pub fn trace(spec: ResponseSpec) -> Self {
        Self::new(spec, ResponseFireBody::Trace)
    }
}

/// Mount-style subscription table for timing-window responders.
#[derive(Clone, Debug, Default)]
pub struct ResponseRegistry {
    entries: BTreeMap<String, ResponseEntry>,
}

impl ResponseRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn insert(&mut self, entry: ResponseEntry) {
        self.entries.insert(entry.spec.id.clone(), entry);
    }

    pub fn remove(&mut self, id: &str) -> Option<ResponseEntry> {
        self.entries.remove(id)
    }

    pub fn get(&self, id: &str) -> Option<&ResponseEntry> {
        self.entries.get(id)
    }

    pub fn specs(&self) -> Vec<ResponseSpec> {
        self.entries.values().map(|e| e.spec.clone()).collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Headless ResponseWindow options (interaction layer — not Data).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResponseWindowOpts {
    /// Lead pool pick among members.
    pub pick_mode: AutoChoiceMode,
    pub seed: u64,
    /// Default join mode when no per-id override.
    pub default_join: AbilityResponseMode,
}

impl Default for ResponseWindowOpts {
    fn default() -> Self {
        Self {
            // Conservative: without ask, optional responders decline (GD parity).
            pick_mode: AutoChoiceMode::RegistrationOrder,
            seed: 0,
            default_join: AbilityResponseMode::Ask,
        }
    }
}

/// Report for one timing-window open (Forced batch + optional pool releases).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowReport {
    pub sequence_id: String,
    pub slot: Option<TimingSlot>,
    pub rounds: u32,
    pub forced_fired: Vec<String>,
    pub optional_fired: Vec<String>,
    pub joined: Vec<String>,
    pub declined: Vec<String>,
}

/// Open sticky ResponseWindow on the current seq frame slot (16 §7.1).
///
/// Called from [`SeqRuntime`] simultaneous / resolve / after emits. Empty registry → no-op.
pub fn run_response_window(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    slot: TimingSlot,
) -> Result<WindowReport, SeqError> {
    let sequence_id = rt
        .stack
        .current()
        .map(|f| f.trigger.sequence_id.clone())
        .unwrap_or_default();
    let tags = rt
        .stack
        .current()
        .map(|f| f.trigger.tags.clone())
        .unwrap_or_default();
    let mut report = WindowReport {
        sequence_id: sequence_id.clone(),
        slot: Some(slot),
        ..WindowReport::default()
    };
    if rt.response_registry.is_empty() || sequence_id.is_empty() {
        return Ok(report);
    }

    let opts = rt.response_window_opts.clone();
    let mut pool = ResponsePool::new();
    let mut resolved: BTreeSet<String> = BTreeSet::new();
    // Save outer focus mirror; restore after window (nested windows use own pool).
    let previous_focus_pool = snap.run.focus.response_pool_ids.clone();

    for round in 1..=MAX_WINDOW_ROUNDS {
        report.rounds = round;
        let causation = rt.causation_stack().to_vec();
        let ctx = CollectCtx {
            sequence_id: &sequence_id,
            slot,
            tags: &tags,
            causation_stack: &causation,
        };
        let specs = rt.response_registry.specs();
        let mut collect = collect_eligible(&specs, snap, &ctx);
        collect
            .forced
            .retain(|s| !resolved.contains(&s.id));
        collect
            .optional
            .retain(|s| !resolved.contains(&s.id));

        prune_pool(&mut pool, &specs, snap, &ctx);
        sync_pool_to_focus(snap, &pool);

        let mut handled = 0u32;

        // Forced auto batch — priority-sorted; each nests ability resolve.
        for spec in collect.forced {
            let Some(entry) = rt.response_registry.get(&spec.id).cloned() else {
                continue;
            };
            fire_entry(snap, rt, &entry)?;
            resolved.insert(spec.id.clone());
            report.forced_fired.push(spec.id);
            handled += 1;
        }

        // Re-collect tags/causation may have changed after Forced nests.
        let causation = rt.causation_stack().to_vec();
        let ctx = CollectCtx {
            sequence_id: &sequence_id,
            slot,
            tags: &tags,
            causation_stack: &causation,
        };
        let specs = rt.response_registry.specs();
        let mut optional = collect_eligible(&specs, snap, &ctx).optional;
        optional.retain(|s| !resolved.contains(&s.id));
        prune_pool(&mut pool, &specs, snap, &ctx);

        let joined = offer_joins(
            &mut pool,
            &optional,
            &resolved,
            &|s| join_mode_for(&opts, s),
            &|_| false, // no Gate ask this wave → Ask declines
        );
        for id in &joined {
            report.joined.push(id.clone());
        }
        for spec in &optional {
            if pool.is_declined(&spec.id) && !report.declined.iter().any(|d| d == &spec.id) {
                report.declined.push(spec.id.clone());
            }
        }
        if !joined.is_empty() {
            handled += 1;
        }
        sync_pool_to_focus(snap, &pool);

        if pool.is_empty() {
            if handled == 0 {
                break;
            }
            continue;
        }

        // Lead releases exactly one pooled responder.
        let Some(picked_id) = pool.pick_next(opts.pick_mode, opts.seed.wrapping_add(round as u64), None)
        else {
            break;
        };
        let still_ok = rt
            .response_registry
            .get(&picked_id)
            .map(|e| passes_collect(&e.spec, snap, &ctx))
            .unwrap_or(false);
        if !still_ok {
            pool.take(&picked_id);
            sync_pool_to_focus(snap, &pool);
            // Refresh COLLECT next round (member dropped; window stays open).
            continue;
        }
        let Some(entry) = rt.response_registry.get(&picked_id).cloned() else {
            pool.take(&picked_id);
            continue;
        };
        pool.take(&picked_id);
        sync_pool_to_focus(snap, &pool);
        fire_entry(snap, rt, &entry)?;
        resolved.insert(picked_id.clone());
        report.optional_fired.push(picked_id);
        // Round had a release → continue so nest-spawned responders can COLLECT.
    }

    snap.run.focus.response_pool_ids = previous_focus_pool;
    rt.last_window = Some(report.clone());
    Ok(report)
}

fn join_mode_for(opts: &ResponseWindowOpts, _spec: &ResponseSpec) -> AbilityResponseMode {
    opts.default_join
}

fn fire_entry(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    entry: &ResponseEntry,
) -> Result<(), SeqError> {
    let source = entry.spec.source_id.clone();
    if !source.is_empty() {
        rt.push_causation(&source);
    }
    let ability_id = entry.spec.id.clone();
    let body = entry.body.clone();
    let mut payload = BTreeMap::new();
    payload.insert("ability_id".into(), ability_id.clone());
    payload.insert("kind".into(), format!("{:?}", entry.spec.kind));
    let nested = rt.nest(
        snap,
        Trigger {
            sequence_id: ABILITY_RESOLVE_FLOW.into(),
            tags: Vec::new(),
            payload,
        },
        RunOpts {
            // Ability resolve body is the effect; no nested response envelope needed for Trace.
            no_envelope_slot: true,
            ..RunOpts::default()
        },
        |snap, _rt| apply_fire_body(snap, &body),
    );
    if !source.is_empty() {
        rt.pop_causation();
    }
    match nested {
        Ok(()) => {
            rt.fire_log.push(ability_id);
            Ok(())
        }
        Err(SeqError::Cancelled) => {
            // Cancelled ability still counts as attempted; do not re-offer.
            rt.fire_log.push(ability_id);
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn apply_fire_body(snap: &mut Snapshot, body: &ResponseFireBody) -> Result<(), SeqError> {
    match body {
        ResponseFireBody::Trace => Ok(()),
        ResponseFireBody::Intents(intents) => {
            if intents.is_empty() {
                return Ok(());
            }
            let (next, _) = commit(snap.clone(), intents)
                .map_err(|e| SeqError::Halt(format!("response_fire:{e:?}")))?;
            *snap = next;
            Ok(())
        }
        ResponseFireBody::RememberTokenCount {
            subject_id,
            token_type,
            key,
        } => {
            let n = snap.token_on_card(subject_id, token_type);
            let (next, _) = commit(
                snap.clone(),
                &[Intent::ChronicleRemember {
                    key: key.clone(),
                    value: n.to_string(),
                }],
            )
            .map_err(|e| SeqError::Halt(format!("response_fire:{e:?}")))?;
            *snap = next;
            Ok(())
        }
        ResponseFireBody::RecordCardPlace { card_id, key } => {
            let place = snap
                .data
                .board
                .regions
                .values()
                .find(|r| r.card_ids.iter().any(|id| id == card_id))
                .map(|r| r.place.clone())
                .unwrap_or_default();
            let (next, _) = commit(
                snap.clone(),
                &[Intent::ChronicleRemember {
                    key: key.clone(),
                    value: place,
                }],
            )
            .map_err(|e| SeqError::Halt(format!("response_fire:{e:?}")))?;
            *snap = next;
            Ok(())
        }
        ResponseFireBody::RememberRunMemory {
            ns,
            key,
            remember_as,
        } => {
            let value = snap
                .run
                .memory
                .get(ns)
                .and_then(|m| m.get(key))
                .cloned()
                .unwrap_or_default();
            let (next, _) = commit(
                snap.clone(),
                &[Intent::ChronicleRemember {
                    key: remember_as.clone(),
                    value,
                }],
            )
            .map_err(|e| SeqError::Halt(format!("response_fire:{e:?}")))?;
            *snap = next;
            Ok(())
        }
        ResponseFireBody::ReduceAssigned {
            shares,
            max_total,
            remember_as,
        } => {
            let cancelled = crate::damage::reduce_assigned_pending(snap, shares, *max_total);
            let (next, _) = commit(
                snap.clone(),
                &[Intent::ChronicleRemember {
                    key: remember_as.clone(),
                    value: cancelled.to_string(),
                }],
            )
            .map_err(|e| SeqError::Halt(format!("response_fire:{e:?}")))?;
            *snap = next;
            Ok(())
        }
        ResponseFireBody::Eff(eff) => {
            let catalog = Catalog::new();
            match eff::run_to_ask_or_done(snap.clone(), &catalog, eff.clone(), 256) {
                StepResult::Done { snap: out } => {
                    *snap = out;
                    Ok(())
                }
                StepResult::NeedAsk { .. } => {
                    Err(SeqError::Halt("ask in response fire (no Gate UI)".into()))
                }
                StepResult::Halt { reason } => Err(SeqError::Halt(reason)),
                StepResult::Next { .. } => Err(SeqError::Halt("response Eff step budget".into())),
            }
        }
    }
}

fn gate_l1(spec: &ResponseSpec, snap: &Snapshot) -> Option<GateFail> {
    if !spec.enabled {
        return Some(GateFail::new(1, "disabled"));
    }
    if spec.synthetic || spec.source_id.is_empty() {
        return None;
    }
    let Some(card) = snap.data.board.cards.get(&spec.source_id) else {
        // Unknown source id → treat as synthetic stand-in (tests / non-card).
        return None;
    };
    let Some(place) = card_region_place(snap, &spec.source_id) else {
        return Some(GateFail::new(1, "source_zone"));
    };
    if triggerable_place(&place) {
        // Controller mismatch is not L1; keep card for later Initiation.
        let _ = card;
        None
    } else {
        Some(GateFail::new(1, "source_zone"))
    }
}

fn gate_l2(spec: &ResponseSpec, ctx: &CollectCtx<'_>) -> Option<GateFail> {
    if spec.source_id.is_empty() {
        return None;
    }
    if ctx.causation_stack.iter().any(|s| s == &spec.source_id) {
        return Some(GateFail::new(2, "self_response"));
    }
    None
}

fn gate_l3(spec: &ResponseSpec, ctx: &CollectCtx<'_>) -> Option<GateFail> {
    if spec.required_tags.is_empty() {
        return None;
    }
    for tag in &spec.required_tags {
        if !ctx.tags.iter().any(|t| t == tag) {
            return Some(GateFail::new(3, "situational_fail"));
        }
    }
    None
}

fn gate_l4(spec: &ResponseSpec, snap: &Snapshot) -> Option<GateFail> {
    // Forced / framework-like auto bodies still pass L4 in GD for LISTENER skip;
    // player-initiated reaction / free use Trigger guard (Peril FORBID_TRIGGER).
    if !spec.kind.enters_response_pool() {
        return None;
    }
    let actor = if spec.controller_id.is_empty() {
        return None;
    } else {
        &spec.controller_id
    };
    match legal(
        &snap.data,
        &GuardedAct::Trigger {
            actor_id: actor.clone(),
        },
    ) {
        LegalVerdict::Ok => None,
        LegalVerdict::Forbid => Some(GateFail::new(4, "restriction_forbid_trigger")),
    }
}

fn gate_l5(spec: &ResponseSpec) -> Option<GateFail> {
    if spec.limit_remaining == 0 {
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
            "hand" | "limbo" | "transit" | "scenario_reference" | "attached"
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{
        Board, Card, CardType, Face, GatePayload, GateScope, GuardPolarity, InfoShell, Policy,
        PolicyBody, Region, Seat,
    };
    use std::collections::BTreeMap;

    fn empty_snap() -> Snapshot {
        Snapshot::default()
    }

    fn ctx<'a>(
        seq: &'a str,
        slot: TimingSlot,
        tags: &'a [String],
        causation: &'a [String],
    ) -> CollectCtx<'a> {
        CollectCtx {
            sequence_id: seq,
            slot,
            tags,
            causation_stack: causation,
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
    fn collect_splits_forced_and_optional() {
        let snap = empty_snap();
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.draw.investigator", TimingSlot::When, &tags, &causation);
        let specs = vec![
            ResponseSpec::forced("f1", "seq.draw.investigator", TimingSlot::When, ""),
            ResponseSpec::reaction(
                "r1",
                "seq.draw.investigator",
                TimingSlot::When,
                "inv1",
                "",
            ),
            ResponseSpec::free_triggered(
                "free1",
                "seq.draw.investigator",
                TimingSlot::When,
                "inv1",
                "",
            ),
        ];
        let rep = collect_eligible(&specs, &snap, &c);
        assert_eq!(rep.forced.len(), 1);
        assert_eq!(rep.optional.len(), 2);
        assert!(rep.rejected.is_empty());
        assert!(rep.optional.iter().any(|s| s.id == "r1"));
        assert!(rep.optional.iter().any(|s| s.id == "free1"));
    }

    #[test]
    fn l0_mismatch_rejects() {
        let snap = empty_snap();
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.a", TimingSlot::When, &tags, &causation);
        let spec = ResponseSpec::reaction("r", "seq.b", TimingSlot::When, "inv1", "");
        let fail = first_fail_collect(&spec, &snap, &c).unwrap();
        assert_eq!(fail.level, 0);
    }

    #[test]
    fn l2_self_response_blocked() {
        let snap = empty_snap();
        let tags: Vec<String> = vec![];
        let causation = vec!["src".into()];
        let c = ctx("seq.x", TimingSlot::After, &tags, &causation);
        let spec = ResponseSpec::reaction("r", "seq.x", TimingSlot::After, "inv1", "src");
        let fail = first_fail_collect(&spec, &snap, &c).unwrap();
        assert_eq!(fail.level, 2);
        assert_eq!(fail.reason, "self_response");
    }

    #[test]
    fn l3_required_tags() {
        let snap = empty_snap();
        let tags = vec!["gain_resource".into()];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.x", TimingSlot::After, &tags, &causation);
        let mut ok = ResponseSpec::reaction("r", "seq.x", TimingSlot::After, "inv1", "");
        ok.required_tags = vec!["gain_resource".into()];
        assert!(passes_collect(&ok, &snap, &c));
        let mut bad = ok.clone();
        bad.required_tags = vec!["missing".into()];
        assert_eq!(
            first_fail_collect(&bad, &snap, &c).unwrap().level,
            3
        );
    }

    #[test]
    fn l4_peril_blocks_other_controller_trigger() {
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
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.x", TimingSlot::After, &tags, &causation);
        let blocked = ResponseSpec::reaction("r2", "seq.x", TimingSlot::After, "inv2", "");
        assert_eq!(
            first_fail_collect(&blocked, &snap, &c).unwrap().reason,
            "restriction_forbid_trigger"
        );
        let drawer = ResponseSpec::reaction("r1", "seq.x", TimingSlot::After, "inv1", "");
        assert!(passes_collect(&drawer, &snap, &c));
    }

    #[test]
    fn l5_limit_exhausted() {
        let snap = empty_snap();
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.x", TimingSlot::When, &tags, &causation);
        let mut spec = ResponseSpec::reaction("r", "seq.x", TimingSlot::When, "inv1", "");
        spec.limit_remaining = 0;
        assert_eq!(first_fail_collect(&spec, &snap, &c).unwrap().level, 5);
    }

    #[test]
    fn l1_rejects_discard_zone() {
        let snap = snap_with_asset_in("discard");
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.x", TimingSlot::When, &tags, &causation);
        let mut spec = ResponseSpec::reaction("r", "seq.x", TimingSlot::When, "inv1", "asset1");
        spec.synthetic = false;
        assert_eq!(
            first_fail_collect(&spec, &snap, &c).unwrap().reason,
            "source_zone"
        );
    }

    #[test]
    fn l1_allows_play_area() {
        let snap = snap_with_asset_in("play_area");
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.x", TimingSlot::When, &tags, &causation);
        let mut spec = ResponseSpec::reaction("r", "seq.x", TimingSlot::When, "inv1", "asset1");
        spec.synthetic = false;
        assert!(passes_collect(&spec, &snap, &c));
    }

    #[test]
    fn pool_join_pick_withdraw_and_focus_sync() {
        let mut snap = empty_snap();
        snap.data.framework.lead_investigator_id = "inv1".into();
        let mut pool = ResponsePool::new();
        assert!(pool.join("a"));
        assert!(pool.join("b"));
        assert!(!pool.join("a"));
        assert_eq!(pool.len(), 2);
        let picked = pool
            .pick_next(AutoChoiceMode::RegistrationOrder, 0, None)
            .unwrap();
        assert_eq!(picked, "a"); // sorted: a, b
        assert!(pool.withdraw("a"));
        assert!(!pool.contains("a"));
        sync_pool_to_focus(&mut snap, &pool);
        assert_eq!(snap.run.focus.response_pool_ids, vec!["b".to_string()]);
        let loaded = load_pool_from_focus(&snap);
        assert!(loaded.contains("b"));
        assert_eq!(lead_decider_id(&snap), "inv1");
    }

    #[test]
    fn pool_prune_drops_illegal() {
        let snap = empty_snap();
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.x", TimingSlot::When, &tags, &causation);
        let ok = ResponseSpec::reaction("ok", "seq.x", TimingSlot::When, "inv1", "");
        let mut bad = ResponseSpec::reaction("bad", "seq.x", TimingSlot::When, "inv1", "");
        bad.limit_remaining = 0;
        let specs = [ok, bad];
        let mut pool = ResponsePool::new();
        pool.join("ok");
        pool.join("bad");
        prune_pool(&mut pool, &specs, &snap, &c);
        assert!(pool.contains("ok"));
        assert!(!pool.contains("bad"));
    }

    #[test]
    fn offer_joins_respects_modes() {
        let mut pool = ResponsePool::new();
        let resolved = BTreeSet::new();
        let specs = vec![
            ResponseSpec::reaction("ask_yes", "seq.x", TimingSlot::When, "inv1", ""),
            ResponseSpec::reaction("auto", "seq.x", TimingSlot::When, "inv1", ""),
            ResponseSpec::reaction("no", "seq.x", TimingSlot::When, "inv1", ""),
        ];
        let joined = offer_joins(
            &mut pool,
            &specs,
            &resolved,
            &|s| match s.id.as_str() {
                "auto" => AbilityResponseMode::AutoJoin,
                "no" => AbilityResponseMode::AutoDecline,
                _ => AbilityResponseMode::Ask,
            },
            &|s| s.id == "ask_yes",
        );
        assert_eq!(joined, vec!["ask_yes".to_string(), "auto".to_string()]);
        assert!(pool.contains("ask_yes"));
        assert!(pool.contains("auto"));
        assert!(pool.is_declined("no"));
        assert!(!pool.contains("no"));
    }

    #[test]
    fn optional_sorted_by_responder_priority_not_timing() {
        let snap = empty_snap();
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.x", TimingSlot::When, &tags, &causation);
        let mut low = ResponseSpec::reaction("low", "seq.x", TimingSlot::When, "inv1", "");
        low.priority = 10;
        let mut high = ResponseSpec::reaction("high", "seq.x", TimingSlot::When, "inv1", "");
        high.priority = 95;
        let rep = collect_eligible(&[low, high], &snap, &c);
        assert_eq!(rep.optional[0].id, "high");
        assert_eq!(rep.optional[1].id, "low");
    }

    #[test]
    fn same_priority_orders_would_before_when_and_if_on_simultaneous() {
        let snap = empty_snap();
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let when_ctx = ctx("seq.x", TimingSlot::When, &tags, &causation);
        let resolve_ctx = ctx("seq.x", TimingSlot::Resolve, &tags, &causation);
        let mut if_word = ResponseSpec::reaction("if_word", "seq.x", TimingSlot::When, "inv1", "");
        if_word.timing_word = crate::seq::TimingWord::If;
        let when_word = ResponseSpec::reaction("when_word", "seq.x", TimingSlot::When, "inv1", "");
        let would = ResponseSpec::forced("would", "seq.x", TimingSlot::Would, "");
        let simultaneous = collect_eligible(&[if_word.clone(), when_word.clone()], &snap, &when_ctx);
        assert_eq!(simultaneous.optional.len(), 2);
        assert_eq!(simultaneous.optional[0].id, "when_word");
        assert_eq!(simultaneous.optional[1].id, "if_word");
        let at_resolve = collect_eligible(&[if_word, when_word], &snap, &resolve_ctx);
        assert_eq!(at_resolve.optional.len(), 0);
        let forced = collect_eligible(
            &[would, ResponseSpec::forced("plain", "seq.x", TimingSlot::When, "")],
            &snap,
            &when_ctx,
        );
        assert_eq!(forced.forced[0].id, "would");
        assert_eq!(forced.forced[1].id, "plain");
    }

    #[test]
    fn ability_type_ranks_before_timing_word() {
        let snap = empty_snap();
        let tags: Vec<String> = vec![];
        let causation: Vec<String> = vec![];
        let c = ctx("seq.x", TimingSlot::When, &tags, &causation);
        let mut forced_if = ResponseSpec::forced("forced_if", "seq.x", TimingSlot::When, "");
        forced_if.timing_word = crate::seq::TimingWord::If;
        let mut reaction_would =
            ResponseSpec::reaction("reaction_would", "seq.x", TimingSlot::When, "inv1", "");
        reaction_would.timing_word = crate::seq::TimingWord::Would;
        let mut mixed = vec![reaction_would, forced_if];
        sort_by_responder_priority(&mut mixed);
        assert_eq!(mixed[0].id, "forced_if");
        assert_eq!(mixed[1].id, "reaction_would");
        let collected = collect_eligible(&mixed, &snap, &c);
        assert_eq!(collected.forced[0].id, "forced_if");
        assert_eq!(collected.optional[0].id, "reaction_would");
    }

    #[test]
    fn random_pick_is_deterministic() {
        let mut pool = ResponsePool::new();
        pool.join("x");
        pool.join("y");
        pool.join("z");
        let a = pool.pick_next(AutoChoiceMode::Random, 99, None).unwrap();
        let b = pool.pick_next(AutoChoiceMode::Random, 99, None).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn seq_when_forced_nests_before_optional_pool_pick() {
        use crate::intent::Intent;
        use crate::seq::{RunOpts, SeqRuntime, Trigger};
        use crate::world::Seat;

        let mut snap = Snapshot::default();
        snap.data.seats.insert("inv1".into(), Seat::fresh(3));
        snap.data.framework.lead_investigator_id = "inv1".into();

        let mut rt = SeqRuntime::new();
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        rt.response_registry.insert(ResponseEntry::trace(ResponseSpec::forced(
            "forced_a",
            "seq.demo",
            TimingSlot::When,
            "src_f",
        )));
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::reaction(
                "react_b",
                "seq.demo",
                TimingSlot::When,
                "inv1",
                "src_r",
            ),
            ResponseFireBody::Intents(vec![Intent::ChronicleRemember {
                key: "reacted".into(),
                value: "1".into(),
            }]),
        ));

        rt.run(
            &mut snap,
            Trigger::new("seq.demo"),
            RunOpts::default(),
            |_s, _rt| Ok(()),
        )
        .unwrap();

        assert_eq!(rt.fire_log, vec!["forced_a".to_string(), "react_b".to_string()]);
        let win = rt.last_window.as_ref().unwrap();
        // last_window is AFTER slot (envelope ends there); WHEN fired into fire_log.
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == ABILITY_RESOLVE_FLOW));
        assert_eq!(
            snap.data.facts.chronicle.remembered.get("reacted").map(String::as_str),
            Some("1")
        );
        // PI pool must not linger in focus after window close.
        assert!(snap.run.focus.response_pool_ids.is_empty());
        let _ = win;
    }

    #[test]
    fn ask_default_skips_optional_forced_still_fires() {
        use crate::seq::{RunOpts, SeqRuntime, Trigger};

        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        // default_join = Ask → headless declines optional
        rt.response_registry.insert(ResponseEntry::trace(ResponseSpec::forced(
            "f1",
            "seq.x",
            TimingSlot::When,
            "",
        )));
        rt.response_registry.insert(ResponseEntry::trace(ResponseSpec::reaction(
            "r1",
            "seq.x",
            TimingSlot::When,
            "inv1",
            "",
        )));
        rt.run(
            &mut snap,
            Trigger::new("seq.x"),
            RunOpts::default(),
            |_s, _rt| Ok(()),
        )
        .unwrap();
        assert_eq!(rt.fire_log, vec!["f1".to_string()]);
        assert!(!rt.fire_log.iter().any(|id| id == "r1"));
    }

    #[test]
    fn response_fire_body_eff_settles_under_nest() {
        use crate::seq::{RunOpts, SeqRuntime, Trigger};

        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        rt.response_window_opts.default_join = AbilityResponseMode::AutoJoin;
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced("eff_forced", "seq.demo", TimingSlot::When, ""),
            ResponseFireBody::Eff(Eff::Do(Intent::ChronicleRemember {
                key: "resp_eff".into(),
                value: "1".into(),
            })),
        ));
        rt.run(
            &mut snap,
            Trigger::new("seq.demo"),
            RunOpts::default(),
            |_s, _rt| Ok(()),
        )
        .unwrap();
        assert_eq!(rt.fire_log, vec!["eff_forced".to_string()]);
        assert_eq!(
            snap.data.facts.chronicle.remembered.get("resp_eff").map(String::as_str),
            Some("1")
        );
    }

    #[test]
    fn causation_blocks_self_response_during_nest() {
        use crate::seq::{RunOpts, SeqRuntime, Trigger};

        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        rt.response_window_opts.default_join = AbilityResponseMode::AutoJoin;
        // Forced from srcA nests; reaction also from srcA on same WHEN — L2 blocks.
        rt.response_registry.insert(ResponseEntry::trace(ResponseSpec::forced(
            "f_self",
            "seq.y",
            TimingSlot::When,
            "srcA",
        )));
        let mut react = ResponseSpec::reaction(
            "r_self",
            "seq.y",
            TimingSlot::When,
            "inv1",
            "srcA",
        );
        react.synthetic = true;
        rt.response_registry
            .insert(ResponseEntry::trace(react));

        // Only fire Forced first in same round: during Forced nest causation has srcA,
        // but optional COLLECT for join happens *after* Forced batch completes (causation
        // popped). L2 during Forced fire doesn't apply to later optional COLLECT.
        // So seed a second Forced that nests while we try to collect a listener on AFTER
        // of ability resolve — use AFTER subscription on parent with causation still set
        // via overlapping: register reaction on seq.ability.resolve WHEN instead.
        rt.response_registry.insert(ResponseEntry::trace({
            let mut s = ResponseSpec::reaction(
                "r_on_ability",
                ABILITY_RESOLVE_FLOW,
                TimingSlot::After,
                "inv1",
                "srcA",
            );
            s.synthetic = true;
            s
        }));

        rt.run(
            &mut snap,
            Trigger::new("seq.y"),
            RunOpts::default(),
            |_s, _rt| Ok(()),
        )
        .unwrap();
        // Forced fired; self-reaction on ability AFTER blocked by causation.
        assert!(rt.fire_log.iter().any(|id| id == "f_self"));
        assert!(!rt.fire_log.iter().any(|id| id == "r_on_ability"));
    }

    #[test]
    fn free_triggered_joins_pool_and_nests() {
        use crate::seq::{RunOpts, SeqRuntime, Trigger};

        let mut snap = Snapshot::default();
        snap.data.framework.lead_investigator_id = "inv1".into();
        let mut rt = SeqRuntime::new();
        rt.response_window_opts.default_join = AbilityResponseMode::AutoJoin;
        rt.response_registry.insert(ResponseEntry::trace(
            ResponseSpec::free_triggered(
                "free1",
                "seq.z",
                TimingSlot::After,
                "inv1",
                "",
            ),
        ));
        rt.run(
            &mut snap,
            Trigger::new("seq.z"),
            RunOpts::default(),
            |_s, _rt| Ok(()),
        )
        .unwrap();
        assert_eq!(rt.fire_log, vec!["free1".to_string()]);
        let win = rt.last_window.as_ref().unwrap();
        assert_eq!(win.slot, Some(TimingSlot::After));
        assert_eq!(win.optional_fired, vec!["free1".to_string()]);
    }
}
