//! ResponseWindow / Eligibility COLLECT thin cut (16 §7.1 · 06 §5–§6).
//!
//! Timing-window responders: **reaction** + **free-triggered** (`[free]` /
//! ArkhamDB `[fast]` text). COLLECT = objective L1–L5 (no L6 cost / L7 dry-run).
//! Sticky [`ResponsePool`] is interaction / Run focus — **not** Data
//! (prefs: PI 不落世界). Timing itself has no priority; [`ResponseSpec::priority`]
//! belongs to the responder.
//!
//! This wave: collect legal candidates + pool target API. No UI countdown /
//! full Gate loop; Forced auto-batch wiring stays call-site / later.

use std::collections::BTreeSet;

use crate::choice::{pick_one, AutoChoiceMode};
use crate::lead::current_lead;
use crate::legal::{legal, GuardedAct, LegalVerdict};
use crate::seq::TimingSlot;
use crate::zone::place_is_in_play;
use crate::world::Snapshot;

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
    /// L0 subscription: WOULD / WHEN / AFTER.
    pub slot: TimingSlot,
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

/// L0–L5 COLLECT: first failing gate, or `None` if eligible.
///
/// L0 = `(sequence_id, slot)` match. L6/L7 are **not** run.
pub fn first_fail_collect(
    spec: &ResponseSpec,
    snap: &Snapshot,
    ctx: &CollectCtx<'_>,
) -> Option<GateFail> {
    if spec.sequence_id != ctx.sequence_id || spec.slot != ctx.slot {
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
/// Optional list is sorted by `priority` desc then `id` asc (responder order;
/// timing itself unordered). Forced sorted the same way for auto-batch.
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
        b.priority
            .cmp(&a.priority)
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
            "hand" | "limbo" | "scenario_reference" | "attached"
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
    fn random_pick_is_deterministic() {
        let mut pool = ResponsePool::new();
        pool.join("x");
        pool.join("y");
        pool.join("z");
        let a = pool.pick_next(AutoChoiceMode::Random, 99, None).unwrap();
        let b = pool.pick_next(AutoChoiceMode::Random, 99, None).unwrap();
        assert_eq!(a, b);
    }
}
