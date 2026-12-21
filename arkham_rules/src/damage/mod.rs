//! Damage / horror deal + defeat threshold (AHLP-26 P5).
//!
//! Builds on AmountPlan. Two deal shapes (prefs · 07 §4 · timing-nl-step-vs-sequence):
//!
//! | API | Shape | Timing |
//! |---|---|---|
//! | [`deal`] | DETERMINED short-cut | no seq; legs fixed at build ≡ **already Assigned** |
//! | [`deal_assignable`] / [`deal_assignable_bundle`] | ASSIGN | build→fold→Assign(thin default)→**将承** (WOULD/WHEN)→Apply |
//!
//! NL「受到伤害时」= **伤害将承**：Assign 后、Apply（标记写入）前 — **不是**应用后。
//! Assign 本身是 PI（非时点砖）；本切用逾期默认腿，不做 PI UI。
//!
//! **分配候选**（Grimoire Dealing Damage/Horror）：调查员可把伤/恐分到
//! 其控制且可承伤（有 health）/可承恐（有 sanity）的场上卡；不超过击败该卡所需量；
//! 分不完的归调查员。见 [`assign_candidates`] / [`card_assign_remaining`]。
//!
//! **Direct Damage / Direct Horror**（Grimoire）：效果造成 direct → Assign **必须**
//! 钉指定卡，cannot 改派别处。调查员受 direct 且未另指卡 → 指定卡 = 调查员卡。
//! [`AmountPlan::direct`] + [`DealAssignOpts`]；Assign 消费标志收窄候选并校验腿。
//! **禁止**靠 `AssignInclude`/`self_deals` 拆 Direct cannot（04015 类 = Assign 后
//! WILL/WOULD 再分配，再分配后该批不再带 Direct — 不在本切竖切）。
//!
//! **GuardIntent Permit 扩候选**（Bodyguard）：`GatePayload::AssignInclude` +
//! `other_at_location` — **非 Direct** 时同地他人受伤可把该卡并入受害者分配候选。
//! Attack 主路径见 [`crate::attack::perform_attack`]。

use crate::amount::{
    apply_folds, assign, build_plan, settle_intents, AmountEffectShape, AmountPlan,
    AmountPlanKind, AssignError, SettleError,
};
use crate::characteristic::{BlankTable, DefinitionTable};
use crate::defeat::{
    self, effective_health, effective_sanity, DefeatError, DefeatReport, InvestigatorDefeatSpec,
};
use crate::intent::{commit, Intent};
use crate::seq::{RunOpts, SeqError, SeqRuntime, TimingSlot, Trigger};
use crate::world::{
    CardType, GatePayload, GuardPolarity, InfoShell, Policy, PolicyBody, Snapshot, Subject,
};
use crate::zone::LeaveRoutes;

/// Named flow: no-assign / already-determined legs (`seq.effect.deal`).
pub const DEAL_FLOW: &str = "seq.effect.deal";
/// Named flow: assignable deal — Assign → will-take → Apply.
pub const DEAL_ASSIGNABLE_FLOW: &str = "seq.effect.deal.assignable";
/// Named flow: cancel assigned damage and/or horror (paper *Cancel ≤N* on 01684).
/// Handler unwraps to [`reduce_assigned_pending`]; translation writes this id only.
pub const CANCEL_DAMAGE_HORROR_FLOW: &str = "seq.effect.cancel_damage_horror";

fn stamp_assignable_payload(
    rt: &mut SeqRuntime,
    primary: &str,
    dmg_plan: &AmountPlan,
    hor_plan: &AmountPlan,
) {
    let mut legs = Vec::new();
    let mut subjects = Vec::new();
    for leg in &dmg_plan.legs {
        if leg.amount <= 0 {
            continue;
        }
        legs.push(serde_json::json!({
            "id": leg.subject_id,
            "kind": "damage",
            "amount": leg.amount,
        }));
        if !subjects.iter().any(|s| s == &leg.subject_id) {
            subjects.push(leg.subject_id.clone());
        }
    }
    for leg in &hor_plan.legs {
        if leg.amount <= 0 {
            continue;
        }
        legs.push(serde_json::json!({
            "id": leg.subject_id,
            "kind": "horror",
            "amount": leg.amount,
        }));
        if !subjects.iter().any(|s| s == &leg.subject_id) {
            subjects.push(leg.subject_id.clone());
        }
    }
    rt.patch_current_payload([
        ("target".into(), primary.to_string()),
        ("legs".into(), serde_json::Value::Array(legs).to_string()),
        (
            "subjects".into(),
            serde_json::to_string(&subjects).unwrap_or_else(|_| "[]".into()),
        ),
    ]);
}

fn store_pending_plans(snap: &mut Snapshot, dmg_plan: &AmountPlan, hor_plan: &AmountPlan) {
    let mem = snap.run.memory.entry("deal".into()).or_default();
    mem.insert(
        "pending_damage".into(),
        serde_json::to_string(&plan_legs_json(dmg_plan, "damage")).unwrap_or_else(|_| "[]".into()),
    );
    mem.insert(
        "pending_horror".into(),
        serde_json::to_string(&plan_legs_json(hor_plan, "horror")).unwrap_or_else(|_| "[]".into()),
    );
}

fn plan_legs_json(plan: &AmountPlan, kind: &str) -> Vec<serde_json::Value> {
    plan.legs
        .iter()
        .filter(|leg| leg.amount > 0)
        .map(|leg| {
            serde_json::json!({
                "id": leg.subject_id,
                "kind": kind,
                "amount": leg.amount,
            })
        })
        .collect()
}

fn reload_pending_plans(snap: &Snapshot, dmg_plan: &mut AmountPlan, hor_plan: &mut AmountPlan) {
    let Some(mem) = snap.run.memory.get("deal") else {
        return;
    };
    if let Some(raw) = mem.get("pending_damage") {
        apply_pending_json(dmg_plan, raw);
    }
    if let Some(raw) = mem.get("pending_horror") {
        apply_pending_json(hor_plan, raw);
    }
}

fn apply_pending_json(plan: &mut AmountPlan, raw: &str) {
    let Ok(serde_json::Value::Array(items)) = serde_json::from_str::<serde_json::Value>(raw) else {
        return;
    };
    plan.legs.clear();
    let mut total = 0;
    for item in items {
        let id = item
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let amount = item.get("amount").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        if id.is_empty() || amount <= 0 {
            continue;
        }
        total += amount;
        plan.legs.push(crate::amount::AmountLeg {
            subject_id: id,
            amount,
        });
    }
    plan.amount = total;
}

/// Reduce already-assigned damage and/or horror points (pending AmountPlan legs).
/// `shares` = `[{id, kind, amount}]` or `[{id: "subject|kind", amount}]`.
/// Returns cancelled point total (0 = no CREATED).
pub fn reduce_assigned_pending(
    snap: &mut Snapshot,
    shares: &[serde_json::Value],
    max_total: i32,
) -> i32 {
    let cap = max_total.max(0);
    if cap <= 0 {
        return 0;
    }
    let mut dmg = pending_json(snap, "pending_damage");
    let mut hor = pending_json(snap, "pending_horror");
    let mut cancelled = 0;
    for share in shares {
        if cancelled >= cap {
            break;
        }
        let (sid, kind, want) = parse_share(share);
        if sid.is_empty() || want <= 0 {
            continue;
        }
        let take = want.min(cap - cancelled);
        let legs = if kind == "horror" { &mut hor } else { &mut dmg };
        cancelled += subtract_json_leg(legs, &sid, take);
    }
    if cancelled > 0 {
        let mem = snap.run.memory.entry("deal".into()).or_default();
        mem.insert(
            "pending_damage".into(),
            serde_json::Value::Array(dmg).to_string(),
        );
        mem.insert(
            "pending_horror".into(),
            serde_json::Value::Array(hor).to_string(),
        );
    }
    cancelled
}

fn pending_json(snap: &Snapshot, key: &str) -> Vec<serde_json::Value> {
    snap.run
        .memory
        .get("deal")
        .and_then(|m| m.get(key))
        .and_then(|raw| serde_json::from_str::<Vec<serde_json::Value>>(raw).ok())
        .unwrap_or_default()
}

fn parse_share(share: &serde_json::Value) -> (String, String, i32) {
    let mut sid = share
        .get("subject_id")
        .or_else(|| share.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut kind = share
        .get("kind")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if kind.is_empty() {
        if let Some((left, right)) = sid.split_once('|') {
            kind = right.to_string();
            sid = left.to_string();
        } else {
            kind = "damage".into();
        }
    }
    let amount = share.get("amount").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    (sid, kind, amount)
}

fn subtract_json_leg(legs: &mut Vec<serde_json::Value>, sid: &str, want: i32) -> i32 {
    let mut got = 0;
    for leg in legs.iter_mut() {
        if got >= want {
            break;
        }
        let id = leg.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if id != sid {
            continue;
        }
        let amt = leg.get("amount").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        let cut = amt.min(want - got);
        if let Some(obj) = leg.as_object_mut() {
            obj.insert("amount".into(), serde_json::json!(amt - cut));
        }
        got += cut;
    }
    legs.retain(|leg| leg.get("amount").and_then(|v| v.as_i64()).unwrap_or(0) > 0);
    got
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Affliction {
    Damage,
    Horror,
}

impl Affliction {
    fn plan_kind(self) -> AmountPlanKind {
        // Reuse AttackDamage token type for damage; horror uses TransferToken rewrite.
        AmountPlanKind::AttackDamage
    }

    fn token_type(self) -> &'static str {
        match self {
            Self::Damage => "damage",
            Self::Horror => "horror",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DamageError {
    MissingTokensRegion(String),
    Settle(SettleError),
    Assign(AssignError),
    /// Explicit Assign leg exceeds card remaining capacity (Grimoire).
    AssignCapExceeded {
        subject_id: String,
        affliction: Affliction,
        amount: i32,
        remaining: i32,
    },
    Commit(crate::intent::CommitError),
    MissingRegion(String),
    Seq(SeqError),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DealReport {
    /// Tokens placed by a **single-affliction** [`deal`] / [`deal_assignable`] call
    /// (damage **or** horror amount). Bundle path mirrors [`Self::dealt_damage`].
    pub dealt: i32,
    pub dealt_damage: i32,
    pub dealt_horror: i32,
    pub defeated: bool,
    /// Primary subject's **damage** token count after will-take WHEN, before Apply.
    /// `None` on DETERMINED short-cut [`deal`] (no timing window).
    pub primary_tokens_at_will_take: Option<i32>,
}

/// Options for assignable deal (Direct flags). Default = ordinary Assign.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DealAssignOpts {
    /// Damage pool is Direct → pin [`deal_assignable_bundle`] primary; no reassign.
    pub direct_damage: bool,
    /// Horror pool is Direct → same pin rule.
    pub direct_horror: bool,
}

impl DealAssignOpts {
    pub const fn ordinary() -> Self {
        Self {
            direct_damage: false,
            direct_horror: false,
        }
    }

    pub const fn direct_damage() -> Self {
        Self {
            direct_damage: true,
            direct_horror: false,
        }
    }

    pub const fn direct_horror() -> Self {
        Self {
            direct_damage: false,
            direct_horror: true,
        }
    }

    pub const fn direct_both() -> Self {
        Self {
            direct_damage: true,
            direct_horror: true,
        }
    }
}

/// Grimoire: remaining assignable capacity on a **card** (not investigator).
///
/// - Damage: must have health; remaining = effective health − damage tokens.
/// - Horror: must have sanity; remaining = effective sanity − horror tokens.
/// - No printed health/sanity → 0 (cannot be assigned that affliction).
/// - Investigator subjects are uncapped — callers should not use this for them.
pub fn card_assign_remaining(
    snap: &Snapshot,
    defs: &DefinitionTable,
    card_id: &str,
    affliction: Affliction,
) -> i32 {
    let Some(card) = snap.data.board.cards.get(card_id) else {
        return 0;
    };
    if card.card_type == CardType::Investigator {
        return i32::MAX;
    }
    let printed = defs
        .get(&card.definition_id)
        .map(|p| match affliction {
            Affliction::Damage => p.health,
            Affliction::Horror => p.sanity,
        })
        .unwrap_or(0);
    if printed <= 0 {
        return 0;
    }
    let effective = match affliction {
        Affliction::Damage => effective_health(snap, card_id, printed),
        Affliction::Horror => effective_sanity(snap, card_id, printed),
    };
    let tokens = snap.token_on_card(card_id, affliction.token_type());
    (effective - tokens).max(0)
}

fn affliction_filter_matches(filter: &str, affliction: Affliction) -> bool {
    match filter {
        "either" | "" => true,
        "damage" => affliction == Affliction::Damage,
        "horror" => affliction == Affliction::Horror,
        _ => false,
    }
}

fn same_location(snap: &Snapshot, a: &str, b: &str) -> bool {
    match (snap.location_of(a), snap.location_of(b)) {
        (Some(la), Some(lb)) => la == lb,
        _ => false,
    }
}

fn push_assign_card_candidate(
    snap: &Snapshot,
    defs: &DefinitionTable,
    ids: &mut Vec<String>,
    card_id: &str,
    affliction: Affliction,
) {
    if ids.iter().any(|x| x == card_id) {
        return;
    }
    if snap.region_id_for_place(card_id, "tokens").is_none() {
        return;
    }
    if card_assign_remaining(snap, defs, card_id, affliction) <= 0 {
        return;
    }
    ids.push(card_id.to_string());
}

/// Assign candidates for damage/horror dealt to an investigator (Grimoire Assign).
///
/// **Ordinary (`direct = false`):**
/// 1. Primary investigator (uncapped).
/// 2. Controlled `play_area` cards with [`card_assign_remaining`] > 0.
/// 3. **GuardIntent Permit** [`GatePayload::AssignInclude`] expansions
///    (Bodyguard `other_at_location`; `self_deals` only for non-Direct).
///
/// **Direct (`direct = true`):** only the specified card. Investigator takes
/// Direct with no other card named → `investigator_id` alone. **No** asset soak,
/// **no** `AssignInclude` / `self_deals` expand — Direct cannot is not split by
/// INCLUDE (04015-class redistribute is post-Assign WOULD/WHEN).
pub fn assign_candidates(
    snap: &Snapshot,
    defs: &DefinitionTable,
    investigator_id: &str,
    affliction: Affliction,
) -> Vec<String> {
    assign_candidates_direct(snap, defs, investigator_id, affliction, false)
}

/// Like [`assign_candidates`], with Direct pin when `direct` is true.
pub fn assign_candidates_direct(
    snap: &Snapshot,
    defs: &DefinitionTable,
    investigator_id: &str,
    affliction: Affliction,
    direct: bool,
) -> Vec<String> {
    if direct {
        // Grimoire: Direct → specified card only (here: investigator card).
        return vec![investigator_id.to_string()];
    }

    let mut ids = vec![investigator_id.to_string()];
    for r in snap.data.board.regions.values() {
        if r.place != "play_area" {
            continue;
        }
        for cid in &r.card_ids {
            let Some(card) = snap.data.board.cards.get(cid) else {
                continue;
            };
            if card.controller_id != investigator_id {
                continue;
            }
            if card.card_type == CardType::Investigator {
                continue;
            }
            push_assign_card_candidate(snap, defs, &mut ids, cid, affliction);
        }
    }

    // GuardIntent Permit → expand assign candidates (Bodyguard class).
    // Never applied under Direct (see [`assign_candidates_direct`] early return).
    for policy in snap.data.constraints.policies.values() {
        let PolicyBody::GuardIntent {
            polarity: GuardPolarity::Permit,
            gate:
                GatePayload::AssignInclude {
                    subject_id,
                    controller_id,
                    expand_scope,
                    affliction: aff_filter,
                },
        } = &policy.body
        else {
            continue;
        };
        if !affliction_filter_matches(aff_filter, affliction) {
            continue;
        }
        match expand_scope.as_str() {
            "other_at_location" => {
                // Bodyguard: controller ≠ dealt investigator; same location.
                if controller_id == investigator_id {
                    continue;
                }
                if !same_location(snap, controller_id, investigator_id) {
                    continue;
                }
                push_assign_card_candidate(snap, defs, &mut ids, subject_id, affliction);
            }
            "self_deals" => {
                // Non-Direct only: owner already sees controlled assets above;
                // kept for explicit Permit subjects that are otherwise filtered.
                // Does **not** authorize Direct reassign (R1 baseline).
                if controller_id != investigator_id {
                    continue;
                }
                push_assign_card_candidate(snap, defs, &mut ids, subject_id, affliction);
            }
            _ => {}
        }
    }
    ids
}

/// Register GuardIntent **Permit** [`GatePayload::AssignInclude`] (Bodyguard…).
pub fn register_assign_include_permit(
    snap: Snapshot,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
    subject_id: impl Into<String>,
    controller_id: impl Into<String>,
    expand_scope: impl Into<String>,
    affliction: impl Into<String>,
) -> Result<Snapshot, DamageError> {
    let subject_id = subject_id.into();
    let policy = Policy {
        shell: InfoShell {
            id: policy_id.into(),
            source_card_id: source_card_id.into(),
            subject: Subject::Bound {
                card_id: subject_id.clone(),
            },
            lifetime: "while_in_play".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::GuardIntent {
            polarity: GuardPolarity::Permit,
            gate: GatePayload::AssignInclude {
                subject_id,
                controller_id: controller_id.into(),
                expand_scope: expand_scope.into(),
                affliction: affliction.into(),
            },
        },
    };
    let (next, _) = commit(snap, &[Intent::ConstraintInsert { policy }]).map_err(DamageError::Commit)?;
    Ok(next)
}

fn validate_assign_caps(
    snap: &Snapshot,
    defs: &DefinitionTable,
    primary_subject_id: &str,
    affliction: Affliction,
    parts: &[(String, i32)],
) -> Result<(), DamageError> {
    for (id, n) in parts {
        if *n <= 0 {
            continue;
        }
        if id == primary_subject_id {
            continue;
        }
        if snap
            .data
            .board
            .cards
            .get(id)
            .is_some_and(|c| c.card_type == CardType::Investigator)
        {
            continue;
        }
        let remaining = card_assign_remaining(snap, defs, id, affliction);
        if *n > remaining {
            return Err(DamageError::AssignCapExceeded {
                subject_id: id.clone(),
                affliction,
                amount: *n,
                remaining,
            });
        }
    }
    Ok(())
}

fn tokens_region<'a>(snap: &'a Snapshot, subject_id: &str) -> Result<&'a str, DamageError> {
    snap.region_id_for_place(subject_id, "tokens")
        .map(String::as_str)
        .ok_or_else(|| DamageError::MissingTokensRegion(subject_id.into()))
}

fn rewrite_horror(intents: &mut [Intent]) {
    for i in intents {
        if let Intent::TransferToken { token_type, .. } = i {
            *token_type = "horror".into();
        }
    }
}

fn settle_plan(
    snap: &Snapshot,
    plan: &AmountPlan,
    affliction: Affliction,
) -> Result<Vec<Intent>, DamageError> {
    let mut intents = settle_intents(plan, |id| {
        snap.region_id_for_place(id, "tokens").cloned()
    })
    .map_err(DamageError::Settle)?;
    if affliction == Affliction::Horror {
        rewrite_horror(&mut intents);
    }
    Ok(intents)
}

fn dealt_from(intents: &[Intent]) -> i32 {
    intents
        .iter()
        .filter_map(|i| match i {
            Intent::TransferToken { amount, .. } => Some(*amount),
            _ => None,
        })
        .sum()
}

/// Deal DETERMINED amount to subject's tokens (folds `attack_damage` for Damage).
///
/// **Short-cut:** no seq envelope and no will-take emit. Legs are fixed at
/// [`build_plan`] — engine-equivalent to **already Assigned** (prefs: Assign is
/// PI, not a timing brick). Prefer [`deal_assignable`] when responses must hang
/// on 将承 (Assign 后 · Apply 前). Ordinary (non-Direct) short-cut.
pub fn deal(
    snap: Snapshot,
    subject_id: &str,
    affliction: Affliction,
    amount: i32,
) -> Result<(Snapshot, DealReport), DamageError> {
    deal_with_direct(snap, subject_id, affliction, amount, false)
}

/// Like [`deal`], marking the AmountPlan as **Direct** (specified card = `subject_id`).
pub fn deal_direct(
    snap: Snapshot,
    subject_id: &str,
    affliction: Affliction,
    amount: i32,
) -> Result<(Snapshot, DealReport), DamageError> {
    deal_with_direct(snap, subject_id, affliction, amount, true)
}

fn deal_with_direct(
    snap: Snapshot,
    subject_id: &str,
    affliction: Affliction,
    amount: i32,
    direct: bool,
) -> Result<(Snapshot, DealReport), DamageError> {
    let _ = tokens_region(&snap, subject_id)?;
    let mut plan = build_plan(
        affliction.plan_kind(),
        AmountEffectShape::Determined,
        amount,
        subject_id,
        vec![subject_id.into()],
    );
    plan.direct = direct;
    apply_folds(&snap.data, &mut plan);
    // DETERMINED legs ≡ already Assigned; Apply is settle+commit only.
    let intents = settle_plan(&snap, &plan, affliction)?;
    let dealt = dealt_from(&intents);
    let (dealt_damage, dealt_horror) = match affliction {
        Affliction::Damage => (dealt, 0),
        Affliction::Horror => (0, dealt),
    };
    let (snap, _) = commit(snap, &intents).map_err(DamageError::Commit)?;
    Ok((
        snap,
        DealReport {
            dealt,
            dealt_damage,
            dealt_horror,
            defeated: false,
            primary_tokens_at_will_take: None,
        },
    ))
}

/// Single-affliction assignable deal (compat). Dual damage+horror → [`deal_assignable_bundle`].
pub fn deal_assignable(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    primary_subject_id: &str,
    candidate_ids: Vec<String>,
    affliction: Affliction,
    amount: i32,
    assign_parts: &[(String, i32)],
) -> Result<DealReport, DamageError> {
    deal_assignable_with_opts(
        snap,
        rt,
        primary_subject_id,
        candidate_ids,
        affliction,
        amount,
        assign_parts,
        DealAssignOpts::ordinary(),
    )
}

/// Like [`deal_assignable`] with Direct opts.
pub fn deal_assignable_with_opts(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    primary_subject_id: &str,
    candidate_ids: Vec<String>,
    affliction: Affliction,
    amount: i32,
    assign_parts: &[(String, i32)],
    opts: DealAssignOpts,
) -> Result<DealReport, DamageError> {
    let mut rep = match affliction {
        Affliction::Damage => deal_assignable_bundle(
            snap,
            rt,
            None,
            primary_subject_id,
            amount,
            0,
            candidate_ids,
            Vec::new(),
            assign_parts,
            &[],
            opts,
        )?,
        Affliction::Horror => deal_assignable_bundle(
            snap,
            rt,
            None,
            primary_subject_id,
            0,
            amount,
            Vec::new(),
            candidate_ids,
            &[],
            assign_parts,
            opts,
        )?,
    };
    rep.dealt = match affliction {
        Affliction::Damage => rep.dealt_damage,
        Affliction::Horror => rep.dealt_horror,
    };
    Ok(rep)
}

/// Assignable deal with **damage and/or horror** in one named flow.
///
/// Assign each affliction (thin overdue default = all on primary), then one
/// 将承 window, then **simultaneous** Apply (07 §4 · 禁止伤/恐各开一条).
///
/// `defs` enables Grimoire capacity checks on explicit card legs; `None` skips
/// cap validation (caller already filtered / test fixtures).
///
/// **Direct** (`opts.direct_*`): narrow that affliction's candidates to the
/// primary (specified) card and set [`AmountPlan::direct`] so Assign rejects
/// reassign legs.
pub fn deal_assignable_bundle(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: Option<&DefinitionTable>,
    primary_subject_id: &str,
    damage: i32,
    horror: i32,
    damage_candidates: Vec<String>,
    horror_candidates: Vec<String>,
    damage_parts: &[(String, i32)],
    horror_parts: &[(String, i32)],
    opts: DealAssignOpts,
) -> Result<DealReport, DamageError> {
    let _ = tokens_region(snap, primary_subject_id)?;

    // Direct → force pin candidates to specified card (primary).
    let damage_candidates = if opts.direct_damage {
        vec![primary_subject_id.to_string()]
    } else {
        damage_candidates
    };
    let horror_candidates = if opts.direct_horror {
        vec![primary_subject_id.to_string()]
    } else {
        horror_candidates
    };

    for id in damage_candidates
        .iter()
        .chain(horror_candidates.iter())
    {
        let _ = tokens_region(snap, id)?;
    }

    let mut dmg_plan = build_plan(
        AmountPlanKind::AttackDamage,
        AmountEffectShape::Assign,
        damage,
        primary_subject_id,
        damage_candidates,
    );
    dmg_plan.direct = opts.direct_damage;
    apply_folds(&snap.data, &mut dmg_plan);

    let mut hor_plan = build_plan(
        AmountPlanKind::AttackDamage,
        AmountEffectShape::Assign,
        horror,
        primary_subject_id,
        horror_candidates,
    );
    hor_plan.direct = opts.direct_horror;
    // Horror pool is not folded via attack_damage; keep base amount.
    hor_plan.amount = horror.max(0);

    // Zero ban: both 0 → no Assign / will-take / settle.
    if dmg_plan.amount <= 0 && hor_plan.amount <= 0 {
        return Ok(DealReport::default());
    }

    if let Some(defs) = defs {
        if dmg_plan.amount > 0 && !damage_parts.is_empty() {
            validate_assign_caps(
                snap,
                defs,
                primary_subject_id,
                Affliction::Damage,
                damage_parts,
            )?;
        }
        if hor_plan.amount > 0 && !horror_parts.is_empty() {
            validate_assign_caps(
                snap,
                defs,
                primary_subject_id,
                Affliction::Horror,
                horror_parts,
            )?;
        }
    }

    let primary = primary_subject_id.to_string();
    let d_parts: Vec<(String, i32)> = damage_parts.to_vec();
    let h_parts: Vec<(String, i32)> = horror_parts.to_vec();

    rt.run(
        snap,
        Trigger::new(DEAL_ASSIGNABLE_FLOW),
        RunOpts {
            // WOULD/WHEN offered inside RESOLVE after Assign (07 §4 PreImpact).
            no_envelope_slot: true,
            ..RunOpts::default()
        },
        |snap, rt| {
            if dmg_plan.amount > 0 {
                assign(&mut dmg_plan, &d_parts)
                    .map_err(|e| SeqError::Halt(format!("assign_damage:{e:?}")))?;
            }
            if hor_plan.amount > 0 {
                assign(&mut hor_plan, &h_parts)
                    .map_err(|e| SeqError::Halt(format!("assign_horror:{e:?}")))?;
            }
            // Assign 完成 → 戳 legs / subjects / target，再开将承窗。
            store_pending_plans(snap, &dmg_plan, &hor_plan);
            stamp_assignable_payload(rt, &primary, &dmg_plan, &hor_plan);
            rt.offer_slot(snap, TimingSlot::Would)?;
            reload_pending_plans(snap, &mut dmg_plan, &mut hor_plan);
            stamp_assignable_payload(rt, &primary, &dmg_plan, &hor_plan);
            rt.offer_slot(snap, TimingSlot::When)?;
            reload_pending_plans(snap, &mut dmg_plan, &mut hor_plan);
            let at_will_take = snap.token_on_card(&primary, "damage");
            snap.run
                .memory
                .entry("deal".into())
                .or_default()
                .insert("primary_tokens_at_will_take".into(), at_will_take.to_string());

            let mut intents = Vec::new();
            if dmg_plan.amount > 0 {
                intents.extend(
                    settle_plan(snap, &dmg_plan, Affliction::Damage)
                        .map_err(|e| SeqError::Halt(format!("settle_damage:{e:?}")))?,
                );
            }
            if hor_plan.amount > 0 {
                intents.extend(
                    settle_plan(snap, &hor_plan, Affliction::Horror)
                        .map_err(|e| SeqError::Halt(format!("settle_horror:{e:?}")))?,
                );
            }
            let dealt_damage = intents
                .iter()
                .filter_map(|i| match i {
                    Intent::TransferToken {
                        token_type,
                        amount,
                        ..
                    } if token_type == "damage" => Some(*amount),
                    _ => None,
                })
                .sum::<i32>();
            let dealt_horror = intents
                .iter()
                .filter_map(|i| match i {
                    Intent::TransferToken {
                        token_type,
                        amount,
                        ..
                    } if token_type == "horror" => Some(*amount),
                    _ => None,
                })
                .sum::<i32>();
            let mem = snap.run.memory.entry("deal".into()).or_default();
            mem.insert("dealt_damage".into(), dealt_damage.to_string());
            mem.insert("dealt_horror".into(), dealt_horror.to_string());
            mem.insert("dealt".into(), dealt_damage.to_string());
            if !intents.is_empty() {
                let (next, _) = commit(snap.clone(), &intents)
                    .map_err(|e| SeqError::Halt(format!("commit:{e:?}")))?;
                *snap = next;
            }
            Ok(())
        },
    )
    .map_err(DamageError::Seq)?;

    let mem = snap.run.memory.get("deal");
    let at_will_take = mem
        .and_then(|m| m.get("primary_tokens_at_will_take"))
        .and_then(|s| s.parse().ok());
    let dealt_damage = mem
        .and_then(|m| m.get("dealt_damage"))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let dealt_horror = mem
        .and_then(|m| m.get("dealt_horror"))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    Ok(DealReport {
        dealt: dealt_damage,
        dealt_damage,
        dealt_horror,
        defeated: false,
        primary_tokens_at_will_take: at_will_take,
    })
}

fn map_zone(e: crate::zone::ZoneError) -> DamageError {
    match e {
        crate::zone::ZoneError::Commit(c) => DamageError::Commit(c),
        crate::zone::ZoneError::MissingRegion(r) => DamageError::MissingRegion(r),
        other => DamageError::MissingRegion(format!("zone:{other:?}")),
    }
}

fn map_defeat(e: DefeatError) -> DamageError {
    match e {
        DefeatError::Commit(c) => DamageError::Commit(c),
        DefeatError::MissingRegion(r) | DefeatError::Zone(crate::zone::ZoneError::MissingRegion(r)) => {
            DamageError::MissingRegion(r)
        }
        other => DamageError::MissingRegion(format!("defeat:{other:?}")),
    }
}

/// If damage+horror ≥ thresholds, nest leave-play (MoveCard to discard).
///
/// Prefer [`defeat_if_threshold_routed`] / [`crate::defeat::check_threshold`] so
/// Victory/Vengeance and typed aftermath apply.
pub fn defeat_if_threshold(
    snap: Snapshot,
    subject_id: &str,
    from_region: &str,
    discard_region: &str,
    health: i32,
    sanity: i32,
) -> Result<(Snapshot, DealReport), DamageError> {
    if snap.data.board.regions.get(from_region).is_none() {
        return Err(DamageError::MissingRegion(from_region.into()));
    }
    if snap.data.board.regions.get(discard_region).is_none() {
        return Err(DamageError::MissingRegion(discard_region.into()));
    }
    let dmg = snap.token_on_card(subject_id, "damage");
    let hor = snap.token_on_card(subject_id, "horror");
    let over = (health > 0 && dmg >= health) || (sanity > 0 && hor >= sanity);
    if !over {
        return Ok((snap, DealReport::default()));
    }
    // Legacy unrouted path — discard_region only (no Victory / typed aftermath).
    let (snap, _) = crate::zone::zone_move(
        snap,
        subject_id,
        from_region,
        discard_region,
        Some(discard_region),
    )
    .map_err(map_zone)?;
    Ok((
        snap,
        DealReport {
            defeated: true,
            ..DealReport::default()
        },
    ))
}

/// Entry 1 via damage deal — delegates to [`defeat::check_threshold`] (shared kernel).
pub fn defeat_if_threshold_routed(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    subject_id: &str,
    from_region: &str,
    routes: &LeaveRoutes,
    health: i32,
    sanity: i32,
) -> Result<(Snapshot, DealReport, DefeatReport), DamageError> {
    let (snap, def_rep) = defeat::check_threshold(
        snap,
        defs,
        blanks,
        subject_id,
        from_region,
        routes,
        health,
        sanity,
        None,
    )
    .map_err(map_defeat)?;
    Ok((
        snap,
        DealReport {
            defeated: def_rep.defeated,
            ..DealReport::default()
        },
        def_rep,
    ))
}

/// Deal then check defeat (legacy unrouted leave).
pub fn deal_then_defeat(
    snap: Snapshot,
    subject_id: &str,
    affliction: Affliction,
    amount: i32,
    from_region: &str,
    discard_region: &str,
    health: i32,
    sanity: i32,
) -> Result<(Snapshot, DealReport), DamageError> {
    let (snap, mut rep) = deal(snap, subject_id, affliction, amount)?;
    let (snap, def) = defeat_if_threshold(
        snap,
        subject_id,
        from_region,
        discard_region,
        health,
        sanity,
    )?;
    rep.defeated = def.defeated;
    let _ = affliction.token_type();
    Ok((snap, rep))
}

/// Deal then Entry-1 routed defeat (shared [`defeat`] kernel + typed aftermath).
pub fn deal_then_defeat_routed(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    subject_id: &str,
    affliction: Affliction,
    amount: i32,
    from_region: &str,
    routes: &LeaveRoutes,
    health: i32,
    sanity: i32,
    inv: Option<&InvestigatorDefeatSpec>,
) -> Result<(Snapshot, DealReport, DefeatReport), DamageError> {
    let (snap, mut rep) = deal(snap, subject_id, affliction, amount)?;
    let (snap, def_rep) = defeat::check_threshold(
        snap,
        defs,
        blanks,
        subject_id,
        from_region,
        routes,
        health,
        sanity,
        inv,
    )
    .map_err(map_defeat)?;
    rep.defeated = def_rep.defeated;
    let _ = affliction.token_type();
    Ok((snap, rep, def_rep))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::{
        ResponseEntry, ResponseFireBody, ResponseSpec, ResponseWindowOpts, AbilityResponseMode,
    };
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn enemy_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "E1".into(),
            Card {
                id: "E1".into(),
                definition_id: "E1".into(),
                card_type: CardType::Enemy,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "loc".into(),
            Region {
                id: "loc".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["E1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "tok".into(),
            Region {
                id: "tok".into(),
                place: "tokens".into(),
                host_card_id: "E1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "edisc".into(),
            Region {
                id: "edisc".into(),
                place: "discard".into(),
                host_card_id: "encounter".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap
    }

    fn inv_assignable_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                definition_id: "inv1".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        cards.insert(
            "asset1".into(),
            Card {
                id: "asset1".into(),
                definition_id: "asset1".into(),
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
            "play".into(),
            Region {
                id: "play".into(),
                place: "play_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["asset1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "tok_inv".into(),
            Region {
                id: "tok_inv".into(),
                place: "tokens".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "tok_asset".into(),
            Region {
                id: "tok_asset".into(),
                place: "tokens".into(),
                host_card_id: "asset1".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap
    }

    #[test]
    fn deal_damage_then_defeat_nests_leave() {
        let snap = enemy_snap();
        let (out, rep) =
            deal_then_defeat(snap, "E1", Affliction::Damage, 2, "loc", "edisc", 2, 0).unwrap();
        assert_eq!(rep.dealt, 2);
        assert!(rep.defeated);
        assert!(out
            .data
            .board
            .regions
            .get("edisc")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn defeat_routed_victory_points_to_display() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};
        use crate::zone::{LeaveDestKind, LeaveRoutes};

        let mut snap = enemy_snap();
        snap.data.board.regions.insert(
            "victory".into(),
            Region {
                id: "victory".into(),
                place: "victory_display".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "removed".into(),
            Region {
                id: "removed".into(),
                place: "removed".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "odisc".into(),
            Region {
                id: "odisc".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        // Pre-load damage to threshold.
        snap.data
            .board
            .regions
            .get_mut("tok")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 2);

        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                victory: 1,
                ..PrintedProfile::default()
            },
        );
        let routes = LeaveRoutes {
            owner_discard: "odisc".into(),
            encounter_discard: "edisc".into(),
            victory_display: "victory".into(),
            removed: "removed".into(),
        };
        let (out, rep, def) =
            defeat_if_threshold_routed(snap, &defs, None, "E1", "loc", &routes, 2, 0).unwrap();
        assert!(rep.defeated);
        assert_eq!(def.leave_kind(), Some(LeaveDestKind::VictoryDisplay));
        assert!(out
            .data
            .board
            .regions
            .get("victory")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn defeat_routed_fake_keyword_stays_discard() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};
        use crate::zone::{LeaveDestKind, LeaveRoutes};
        use std::collections::BTreeSet;

        let mut snap = enemy_snap();
        snap.data.board.regions.insert(
            "victory".into(),
            Region {
                id: "victory".into(),
                place: "victory_display".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "removed".into(),
            Region {
                id: "removed".into(),
                place: "removed".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "odisc".into(),
            Region {
                id: "odisc".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        snap.data
            .board
            .regions
            .get_mut("tok")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 2);

        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["victory".into()]),
                victory: 0,
                vengeance: 0,
                ..PrintedProfile::default()
            },
        );
        let routes = LeaveRoutes {
            owner_discard: "odisc".into(),
            encounter_discard: "edisc".into(),
            victory_display: "victory".into(),
            removed: "removed".into(),
        };
        let (out, rep, def) =
            defeat_if_threshold_routed(snap, &defs, None, "E1", "loc", &routes, 2, 0).unwrap();
        assert!(rep.defeated);
        assert_eq!(def.leave_kind(), Some(LeaveDestKind::EncounterDiscard));
        assert!(out
            .data
            .board
            .regions
            .get("edisc")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(!out
            .data
            .board
            .regions
            .get("victory")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn deal_then_defeat_routed_uses_shared_kernel() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};
        use crate::zone::{LeaveDestKind, LeaveRoutes};

        let mut snap = enemy_snap();
        snap.data.board.regions.insert(
            "victory".into(),
            Region {
                id: "victory".into(),
                place: "victory_display".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "removed".into(),
            Region {
                id: "removed".into(),
                place: "removed".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "odisc".into(),
            Region {
                id: "odisc".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                victory: 1,
                health: 2,
                ..PrintedProfile::default()
            },
        );
        let routes = LeaveRoutes {
            owner_discard: "odisc".into(),
            encounter_discard: "edisc".into(),
            victory_display: "victory".into(),
            removed: "removed".into(),
        };
        let (out, rep, def) = deal_then_defeat_routed(
            snap, &defs, None, "E1", Affliction::Damage, 2, "loc", &routes, 2, 0, None,
        )
        .unwrap();
        assert_eq!(rep.dealt, 2);
        assert!(rep.defeated);
        assert_eq!(def.leave_kind(), Some(LeaveDestKind::VictoryDisplay));
        assert!(out
            .data
            .board
            .regions
            .get("victory")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn determined_short_cut_skips_will_take_window() {
        let snap = enemy_snap();
        let (out, rep) = deal(snap, "E1", Affliction::Damage, 2).unwrap();
        assert_eq!(rep.dealt, 2);
        assert_eq!(rep.primary_tokens_at_will_take, None);
        assert_eq!(out.token_on_card("E1", "damage"), 2);
    }

    #[test]
    fn assignable_will_take_before_apply_responses() {
        let mut snap = inv_assignable_snap();
        let mut rt = SeqRuntime::new();
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: crate::choice::AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        // 将承：Assign 后 · Apply 前 — tokens still 0.
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced(
                "will_take",
                DEAL_ASSIGNABLE_FLOW,
                TimingSlot::When,
                "src_will",
            ),
            ResponseFireBody::RememberTokenCount {
                subject_id: "inv1".into(),
                token_type: "damage".into(),
                key: "when_saw_damage".into(),
            },
        ));
        // Apply 后：伤害应用后 — not the will-take window.
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced(
                "after_take",
                DEAL_ASSIGNABLE_FLOW,
                TimingSlot::After,
                "src_after",
            ),
            ResponseFireBody::RememberTokenCount {
                subject_id: "inv1".into(),
                token_type: "damage".into(),
                key: "after_saw_damage".into(),
            },
        ));

        let rep = deal_assignable(
            &mut snap,
            &mut rt,
            "inv1",
            vec!["inv1".into(), "asset1".into()],
            Affliction::Damage,
            3,
            &[], // thin overdue default → all on primary
        )
        .unwrap();

        assert_eq!(rep.dealt, 3);
        assert_eq!(rep.primary_tokens_at_will_take, Some(0));
        assert_eq!(
            snap.data
                .facts
                .chronicle
                .remembered
                .get("when_saw_damage")
                .map(String::as_str),
            Some("0"),
            "will-take WHEN must see tokens before Apply"
        );
        assert_eq!(
            snap.data
                .facts
                .chronicle
                .remembered
                .get("after_saw_damage")
                .map(String::as_str),
            Some("3"),
            "AFTER is post-Apply (伤害应用后), not will-take"
        );
        assert_eq!(snap.token_on_card("inv1", "damage"), 3);
        assert_eq!(snap.token_on_card("asset1", "damage"), 0);

        let wi = rt
            .fire_log
            .iter()
            .position(|id| id == "will_take")
            .expect("WHEN will-take fired");
        let ai = rt
            .fire_log
            .iter()
            .position(|id| id == "after_take")
            .expect("AFTER fired");
        assert!(wi < ai);

        // Bus: Resolve → Would → When → (Apply) → After
        let deal_slots: Vec<_> = rt
            .bus
            .events
            .iter()
            .filter(|e| e.sequence_id == DEAL_ASSIGNABLE_FLOW)
            .map(|e| e.slot)
            .collect();
        assert_eq!(
            deal_slots,
            vec![
                TimingSlot::Resolve,
                TimingSlot::Would,
                TimingSlot::When,
                TimingSlot::After
            ]
        );
    }

    #[test]
    fn assignable_explicit_legs_still_will_take_before_apply() {
        let mut snap = inv_assignable_snap();
        let mut rt = SeqRuntime::new();
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced(
                "will_take",
                DEAL_ASSIGNABLE_FLOW,
                TimingSlot::When,
                "",
            ),
            ResponseFireBody::RememberTokenCount {
                subject_id: "asset1".into(),
                token_type: "damage".into(),
                key: "asset_at_when".into(),
            },
        ));

        let rep = deal_assignable(
            &mut snap,
            &mut rt,
            "inv1",
            vec!["inv1".into(), "asset1".into()],
            Affliction::Damage,
            3,
            &[("inv1".into(), 1), ("asset1".into(), 2)],
        )
        .unwrap();

        assert_eq!(rep.dealt, 3);
        assert_eq!(rep.primary_tokens_at_will_take, Some(0));
        assert_eq!(
            snap.data
                .facts
                .chronicle
                .remembered
                .get("asset_at_when")
                .map(String::as_str),
            Some("0")
        );
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
        assert_eq!(snap.token_on_card("asset1", "damage"), 2);
        assert!(rt.fire_log.iter().any(|id| id == "will_take"));
    }

    #[test]
    fn assignable_would_sees_legs_and_reduce_before_apply() {
        let mut snap = inv_assignable_snap();
        let mut rt = SeqRuntime::new();
        rt.response_window_opts = ResponseWindowOpts {
            pick_mode: crate::choice::AutoChoiceMode::RegistrationOrder,
            seed: 1,
            default_join: AbilityResponseMode::AutoJoin,
        };
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced(
                "would_legs",
                DEAL_ASSIGNABLE_FLOW,
                TimingSlot::Would,
                "src_legs",
            ),
            ResponseFireBody::RememberRunMemory {
                ns: "deal".into(),
                key: "pending_damage".into(),
                remember_as: "would_legs".into(),
            },
        ));
        rt.response_registry.insert(ResponseEntry::new(
            ResponseSpec::forced(
                "would_reduce",
                DEAL_ASSIGNABLE_FLOW,
                TimingSlot::Would,
                "src_reduce",
            ),
            ResponseFireBody::ReduceAssigned {
                shares: vec![serde_json::json!({"id": "inv1", "kind": "damage", "amount": 2})],
                max_total: 5,
                remember_as: "cancelled".into(),
            },
        ));

        let rep = deal_assignable(
            &mut snap,
            &mut rt,
            "inv1",
            vec!["inv1".into(), "asset1".into()],
            Affliction::Damage,
            3,
            &[],
        )
        .unwrap();

        let legs = snap
            .data
            .facts
            .chronicle
            .remembered
            .get("would_legs")
            .cloned()
            .unwrap_or_default();
        assert!(
            legs.contains("inv1") && legs.contains("damage"),
            "WOULD must see assigned legs, got {legs}"
        );
        assert_eq!(
            snap.data
                .facts
                .chronicle
                .remembered
                .get("cancelled")
                .map(String::as_str),
            Some("2")
        );
        assert_eq!(rep.dealt, 1);
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
    }

    #[test]
    fn reduce_zero_points_is_noop() {
        let mut snap = inv_assignable_snap();
        snap.run.memory.entry("deal".into()).or_default().insert(
            "pending_damage".into(),
            r#"[{"id":"inv1","kind":"damage","amount":3}]"#.into(),
        );
        let cancelled = reduce_assigned_pending(
            &mut snap,
            &[serde_json::json!({"id": "inv1", "kind": "damage", "amount": 0})],
            5,
        );
        assert_eq!(cancelled, 0);
    }

    #[test]
    fn assignable_zero_skips_will_take_and_settle() {
        let mut snap = inv_assignable_snap();
        let mut rt = SeqRuntime::new();
        rt.response_registry.insert(ResponseEntry::trace(ResponseSpec::forced(
            "will_take",
            DEAL_ASSIGNABLE_FLOW,
            TimingSlot::When,
            "",
        )));
        let rep = deal_assignable(
            &mut snap,
            &mut rt,
            "inv1",
            vec!["inv1".into()],
            Affliction::Damage,
            0,
            &[],
        )
        .unwrap();
        assert_eq!(rep.dealt, 0);
        assert!(rt.fire_log.is_empty());
        assert_eq!(snap.token_on_card("inv1", "damage"), 0);
    }

    /// Bodyguard-shaped board: inv1 owns guard; inv2 is another investigator.
    fn bodyguard_board(same_location: bool) -> (Snapshot, DefinitionTable) {
        use crate::characteristic::PrintedProfile;

        let mut cards = BTreeMap::new();
        cards.insert(
            "L1".into(),
            Card {
                id: "L1".into(),
                definition_id: "L1".into(),
                card_type: CardType::Location,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "L2".into(),
            Card {
                id: "L2".into(),
                definition_id: "L2".into(),
                card_type: CardType::Location,
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "inv1".into(),
            Card {
                id: "inv1".into(),
                definition_id: "inv1".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "inv2".into(),
            Card {
                id: "inv2".into(),
                definition_id: "inv2".into(),
                card_type: CardType::Investigator,
                owner_id: "P2".into(),
                controller_id: "inv2".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        cards.insert(
            "guard".into(),
            Card {
                id: "guard".into(),
                definition_id: "guard".into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "on_L1".into(),
            Region {
                id: "on_L1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: if same_location {
                    vec!["inv1".into(), "inv2".into()]
                } else {
                    vec!["inv1".into()]
                },
                ..Region::default()
            },
        );
        if !same_location {
            regions.insert(
                "on_L2".into(),
                Region {
                    id: "on_L2".into(),
                    place: "on".into(),
                    host_card_id: "L2".into(),
                    card_ids: vec!["inv2".into()],
                    ..Region::default()
                },
            );
        }
        regions.insert(
            "play1".into(),
            Region {
                id: "play1".into(),
                place: "play_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["guard".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "tok_inv1".into(),
            Region {
                id: "tok_inv1".into(),
                place: "tokens".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "tok_inv2".into(),
            Region {
                id: "tok_inv2".into(),
                place: "tokens".into(),
                host_card_id: "inv2".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "tok_guard".into(),
            Region {
                id: "tok_guard".into(),
                place: "tokens".into(),
                host_card_id: "guard".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        seats.insert("inv2".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;

        let mut defs = DefinitionTable::default();
        defs.insert(
            "guard",
            PrintedProfile {
                health: 2,
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    #[test]
    fn permit_other_at_location_expands_damage_candidates() {
        let (mut snap, defs) = bodyguard_board(true);
        // Without Permit: inv2 only sees self.
        assert_eq!(
            assign_candidates(&snap, &defs, "inv2", Affliction::Damage),
            vec!["inv2".to_string()]
        );
        snap = register_assign_include_permit(
            snap,
            "permit:guard",
            "guard",
            "guard",
            "inv1",
            "other_at_location",
            "damage",
        )
        .unwrap();
        let cands = assign_candidates(&snap, &defs, "inv2", Affliction::Damage);
        assert_eq!(cands, vec!["inv2".to_string(), "guard".to_string()]);
        // Owner's own deal does not use other_at_location expand.
        let own = assign_candidates(&snap, &defs, "inv1", Affliction::Damage);
        assert_eq!(own, vec!["inv1".to_string(), "guard".to_string()]);
    }

    #[test]
    fn permit_other_at_location_requires_same_location() {
        let (mut snap, defs) = bodyguard_board(false);
        snap = register_assign_include_permit(
            snap,
            "permit:guard",
            "guard",
            "guard",
            "inv1",
            "other_at_location",
            "damage",
        )
        .unwrap();
        let cands = assign_candidates(&snap, &defs, "inv2", Affliction::Damage);
        assert_eq!(
            cands,
            vec!["inv2".to_string()],
            "far location must not expand Bodyguard"
        );
    }

    #[test]
    fn permit_affliction_filter_skips_horror_when_damage_only() {
        let (mut snap, defs) = bodyguard_board(true);
        snap = register_assign_include_permit(
            snap,
            "permit:guard",
            "guard",
            "guard",
            "inv1",
            "other_at_location",
            "damage",
        )
        .unwrap();
        let horror = assign_candidates(&snap, &defs, "inv2", Affliction::Horror);
        assert_eq!(horror, vec!["inv2".to_string()]);
    }

    fn inv_with_asset_defs() -> (Snapshot, DefinitionTable) {
        use crate::characteristic::PrintedProfile;
        let snap = inv_assignable_snap();
        let mut defs = DefinitionTable::default();
        defs.insert(
            "asset1",
            PrintedProfile {
                health: 3,
                sanity: 2,
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    #[test]
    fn ordinary_assign_includes_controlled_asset() {
        let (snap, defs) = inv_with_asset_defs();
        let cands = assign_candidates(&snap, &defs, "inv1", Affliction::Damage);
        assert_eq!(cands, vec!["inv1".to_string(), "asset1".to_string()]);
    }

    #[test]
    fn direct_candidates_pin_investigator_only() {
        let (snap, defs) = inv_with_asset_defs();
        let ordinary = assign_candidates(&snap, &defs, "inv1", Affliction::Damage);
        assert!(ordinary.contains(&"asset1".to_string()));
        let direct =
            assign_candidates_direct(&snap, &defs, "inv1", Affliction::Damage, true);
        assert_eq!(
            direct,
            vec!["inv1".to_string()],
            "investigator Direct must pin investigator card"
        );
    }

    #[test]
    fn direct_assign_rejects_leg_on_asset() {
        let (mut snap, _defs) = inv_with_asset_defs();
        let mut rt = SeqRuntime::new();
        let err = deal_assignable_with_opts(
            &mut snap,
            &mut rt,
            "inv1",
            vec!["inv1".into(), "asset1".into()],
            Affliction::Damage,
            2,
            &[("inv1".into(), 1), ("asset1".into(), 1)],
            DealAssignOpts::direct_damage(),
        )
        .expect_err("Direct damage to asset is illegal when pinned to investigator");
        match err {
            DamageError::Seq(SeqError::Halt(msg)) => {
                assert!(
                    msg.contains("DirectReassignForbidden") || msg.contains("assign_damage"),
                    "unexpected halt: {msg}"
                );
            }
            other => panic!("expected Seq halt on Direct reassign, got {other:?}"),
        }
        assert_eq!(snap.token_on_card("inv1", "damage"), 0);
        assert_eq!(snap.token_on_card("asset1", "damage"), 0);
    }

    #[test]
    fn direct_assign_pins_investigator_card() {
        let (mut snap, _defs) = inv_with_asset_defs();
        let mut rt = SeqRuntime::new();
        let rep = deal_assignable_with_opts(
            &mut snap,
            &mut rt,
            "inv1",
            vec!["inv1".into(), "asset1".into()],
            Affliction::Damage,
            2,
            &[], // overdue default → primary
            DealAssignOpts::direct_damage(),
        )
        .unwrap();
        assert_eq!(rep.dealt, 2);
        assert_eq!(snap.token_on_card("inv1", "damage"), 2);
        assert_eq!(snap.token_on_card("asset1", "damage"), 0);
    }

    #[test]
    fn ordinary_assign_may_leg_asset_contrast() {
        let (mut snap, defs) = inv_with_asset_defs();
        let mut rt = SeqRuntime::new();
        let cands = assign_candidates(&snap, &defs, "inv1", Affliction::Damage);
        let rep = deal_assignable(
            &mut snap,
            &mut rt,
            "inv1",
            cands,
            Affliction::Damage,
            2,
            &[("inv1".into(), 1), ("asset1".into(), 1)],
        )
        .unwrap();
        assert_eq!(rep.dealt, 2);
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
        assert_eq!(snap.token_on_card("asset1", "damage"), 1);
    }

    #[test]
    fn direct_ignores_self_deals_include() {
        // Baseline: INCLUDE·self_deals must not expand Direct candidates /
        // authorize Direct Assign onto the asset (04015 is post-Assign WOULD).
        let (mut snap, defs) = inv_with_asset_defs();
        snap = register_assign_include_permit(
            snap,
            "permit:asset1",
            "asset1",
            "asset1",
            "inv1",
            "self_deals",
            "either",
        )
        .unwrap();
        let direct =
            assign_candidates_direct(&snap, &defs, "inv1", Affliction::Damage, true);
        assert_eq!(direct, vec!["inv1".to_string()]);

        let mut rt = SeqRuntime::new();
        let err = deal_assignable_with_opts(
            &mut snap,
            &mut rt,
            "inv1",
            vec!["inv1".into(), "asset1".into()],
            Affliction::Damage,
            1,
            &[("asset1".into(), 1)],
            DealAssignOpts::direct_damage(),
        )
        .expect_err("self_deals must not split Direct cannot");
        assert!(matches!(err, DamageError::Seq(_)));
    }

    #[test]
    fn deal_direct_determined_pins_subject() {
        let (snap, _) = inv_with_asset_defs();
        let (out, rep) = deal_direct(snap, "inv1", Affliction::Horror, 1).unwrap();
        assert_eq!(rep.dealt, 1);
        assert_eq!(out.token_on_card("inv1", "horror"), 1);
        assert_eq!(out.token_on_card("asset1", "horror"), 0);
    }
}
