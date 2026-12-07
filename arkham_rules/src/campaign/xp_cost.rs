//! Purchase / upgrade XP FoldCost (`xp_cost`) — Taboo → Exceptional → floor → Fold → settle.
//!
//! Orthogonal to Award [`super::earn_xp`] / `FORBID_EARN_XP` (do **not** reuse those keys).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::characteristic::DefinitionTable;
use crate::query::fold_stats_for_subject;
use crate::world::{
    Constraints, InfoShell, ModifierPayload, Policy, PolicyBody, Subject,
};

use super::{
    CampaignState, DeckEntry, PurchaseKind, UpgradeWindowOp, STAT_XP_COST,
};

/// Arcane Research (04109).
pub const CARD_ARCANE_RESEARCH: &str = "04109";
/// Down the Rabbit Hole (08059).
pub const CARD_DOWN_THE_RABBIT_HOLE: &str = "08059";
/// Pelt Shipment (10109).
pub const CARD_PELT_SHIPMENT: &str = "10109";
/// Example Taboo XP delta target — Scavenging (01073): printed 0 → +2.
pub const CARD_SCAVENGING_TABOO_EXAMPLE: &str = "01073";

/// FoldStat condition: first [[Spell]] upgrade this purchase window (Arcane).
pub const COND_ARCANE_SPELL_UPGRADE: &str = "arcane_spell_upgrade";
/// FoldStat condition: DtRH permanent +1 on **new** purchases.
pub const COND_DTRH_NEW: &str = "dtrh_new";
/// FoldStat condition: DtRH first N upgrades this window −1 each.
pub const COND_DTRH_UPGRADE: &str = "dtrh_upgrade";
/// FoldStat condition: next **new** purchase pending (Pelt).
pub const COND_PENDING_NEXT_NEW: &str = "pending_next_new";

/// DtRH window upgrade −1 uses (「前 2 次升级」).
pub const DTRH_UPGRADE_QUOTA: i32 = 2;

/// Non-FoldCost modifiers on one purchase / upgrade (design §2.2 / §3).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct XpCostModifiers {
    /// Target card has Exceptional (新购 / 升级目标).
    pub exceptional: bool,
    /// Source card in an upgrade was Exceptional (affects paid-from pips).
    pub exceptional_from: bool,
    /// Myriad additional copy / FAQ 1.18 refill / explicit free purchase.
    pub at_no_experience_cost: bool,
    /// Explicit Taboo absolute XP (host override). `None` → use campaign delta table.
    pub taboo_xp: Option<i32>,
    /// Explicit Taboo absolute XP for upgrade **from** card.
    pub taboo_from_xp: Option<i32>,
    /// Traits of the card being acquired (e.g. `Spell` for Arcane).
    pub target_traits: BTreeSet<String>,
}

impl XpCostModifiers {
    pub fn with_spell_trait() -> Self {
        let mut m = Self::default();
        m.target_traits.insert("Spell".into());
        m
    }

    pub fn has_trait(&self, name: &str) -> bool {
        self.target_traits
            .iter()
            .any(|t| t.eq_ignore_ascii_case(name))
    }
}

/// One-shot campaign pending consumed in the purchase window (Pelt / Medallion…).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PurchasePending {
    /// 10109: next **new** card purchase −`amount` XP before next scenario.
    NextNewPurchaseDiscount {
        investigator_id: String,
        amount: i32,
        source_card_id: String,
    },
}

/// Per-window quotas reset by [`begin_purchase_window`].
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PurchaseWindowQuotas {
    /// investigator → remaining Arcane first-Spell-upgrade −1 uses.
    pub arcane_spell_upgrade: BTreeMap<String, i32>,
    /// investigator → remaining DtRH upgrade −1 uses (starts at [`DTRH_UPGRADE_QUOTA`]).
    pub dtrh_upgrade: BTreeMap<String, i32>,
}

/// Which gated FoldStat clauses matched for one op (for consume-on-settle).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XpCostFoldHits {
    pub arcane_spell_upgrade: bool,
    /// DtRH new-purchase +1 hit (permanent; no quota consume).
    pub dtrh_new: bool,
    pub dtrh_upgrade: bool,
    pub pending_next_new: bool,
}

/// Experience pips after Exceptional doubling (RR keyword · not FoldStat).
pub fn paid_xp_pips(level: i32, exceptional: bool) -> i32 {
    let n = level.max(0);
    if exceptional {
        n.saturating_mul(2)
    } else {
        n
    }
}

/// Taboo delta table slice (ArkhamDB taboo `xp` field = **delta** on printed).
///
/// Example: Scavenging `01073` printed 0 +2 → purchase as 2 XP.
pub fn example_taboo_xp_deltas() -> BTreeMap<String, i32> {
    let mut m = BTreeMap::new();
    m.insert(CARD_SCAVENGING_TABOO_EXAMPLE.into(), 2);
    m
}

/// Apply campaign Taboo delta (or explicit absolute override) to printed pips.
pub fn taboo_adjusted_pips(
    campaign: &CampaignState,
    definition_id: &str,
    printed: i32,
    absolute_override: Option<i32>,
) -> i32 {
    if let Some(abs) = absolute_override {
        return abs.max(0);
    }
    let delta = campaign
        .taboo_xp_delta
        .get(definition_id)
        .copied()
        .unwrap_or(0);
    printed.saturating_add(delta).max(0)
}

/// Base XP cost: Taboo overlay → Exceptional premultiply → kind floor.
pub fn base_xp_cost(
    kind: PurchaseKind,
    from_level: i32,
    to_level: i32,
    mods: &XpCostModifiers,
) -> i32 {
    base_xp_cost_with_taboo(None, "", "", kind, from_level, to_level, mods)
}

/// Base cost with campaign Taboo table + optional definition ids.
pub fn base_xp_cost_with_taboo(
    campaign: Option<&CampaignState>,
    to_definition_id: &str,
    from_definition_id: &str,
    kind: PurchaseKind,
    from_level: i32,
    to_level: i32,
    mods: &XpCostModifiers,
) -> i32 {
    if mods.at_no_experience_cost {
        return 0;
    }
    let to = match campaign {
        Some(c) => taboo_adjusted_pips(c, to_definition_id, to_level, mods.taboo_xp),
        None => mods.taboo_xp.unwrap_or(to_level).max(0),
    };
    let from = match campaign {
        Some(c) => taboo_adjusted_pips(c, from_definition_id, from_level, mods.taboo_from_xp),
        None => mods.taboo_from_xp.unwrap_or(from_level).max(0),
    };
    let raw = match kind {
        PurchaseKind::New => paid_xp_pips(to, mods.exceptional),
        PurchaseKind::Upgrade => {
            paid_xp_pips(to, mods.exceptional) - paid_xp_pips(from, mods.exceptional_from)
        }
    };
    raw.max(1)
}

fn pending_next_new_amount(campaign: &CampaignState, investigator_id: &str) -> i32 {
    campaign
        .purchase_pending
        .iter()
        .filter_map(|p| match p {
            PurchasePending::NextNewPurchaseDiscount {
                investigator_id: inv,
                amount,
                ..
            } if inv == investigator_id => Some(*amount),
            _ => None,
        })
        .sum()
}

fn arcane_quota_remaining(campaign: &CampaignState, investigator_id: &str) -> i32 {
    campaign
        .purchase_window
        .arcane_spell_upgrade
        .get(investigator_id)
        .copied()
        .unwrap_or(0)
}

fn dtrh_upgrade_quota_remaining(campaign: &CampaignState, investigator_id: &str) -> i32 {
    campaign
        .purchase_window
        .dtrh_upgrade
        .get(investigator_id)
        .copied()
        .unwrap_or(0)
}

/// Whether Arcane's gated −1 applies to this op (quota + Spell upgrade).
pub fn arcane_applies(campaign: &CampaignState, op: &UpgradeWindowOp) -> bool {
    op.kind() == PurchaseKind::Upgrade
        && op.modifiers().has_trait("Spell")
        && arcane_quota_remaining(campaign, op.investigator_id()) > 0
        && campaign.purchase_constraints.policies.values().any(|p| {
            matches!(&p.body, PolicyBody::FoldStat { fold }
                if fold.stat == STAT_XP_COST
                    && fold.condition == COND_ARCANE_SPELL_UPGRADE
                    && matches!(&p.shell.subject, Subject::Bound { card_id } if card_id == op.investigator_id()))
        })
}

/// Whether Pelt-style pending −N applies (new purchase + pending).
pub fn pending_next_new_applies(campaign: &CampaignState, op: &UpgradeWindowOp) -> bool {
    op.kind() == PurchaseKind::New && pending_next_new_amount(campaign, op.investigator_id()) > 0
}

/// FoldCost station with purchase-gated conditions (Arcane quota / Pelt pending).
pub fn fold_effective_xp_cost(
    campaign: &CampaignState,
    investigator_id: &str,
    base: i32,
    kind: PurchaseKind,
    mods: &XpCostModifiers,
) -> i32 {
    fold_effective_xp_cost_detailed(campaign, investigator_id, base, kind, mods).0
}

/// Same as [`fold_effective_xp_cost`], also returns which gated clauses hit.
pub fn fold_effective_xp_cost_detailed(
    campaign: &CampaignState,
    investigator_id: &str,
    base: i32,
    kind: PurchaseKind,
    mods: &XpCostModifiers,
) -> (i32, XpCostFoldHits) {
    let mut hits = XpCostFoldHits::default();
    if mods.at_no_experience_cost {
        return (0, hits);
    }

    let mut value = base;
    for policy in campaign.purchase_constraints.policies.values() {
        let PolicyBody::FoldStat { fold } = &policy.body else {
            continue;
        };
        if fold.stat != STAT_XP_COST {
            continue;
        }
        match &policy.shell.subject {
            Subject::Bound { card_id } if card_id == investigator_id => {}
            _ => continue,
        }
        match fold.condition.as_str() {
            "" | "always" => {
                value = apply_fold_op(value, fold);
            }
            COND_ARCANE_SPELL_UPGRADE => {
                if kind == PurchaseKind::Upgrade
                    && mods.has_trait("Spell")
                    && arcane_quota_remaining(campaign, investigator_id) > 0
                {
                    value = apply_fold_op(value, fold);
                    hits.arcane_spell_upgrade = true;
                }
            }
            COND_DTRH_NEW => {
                if kind == PurchaseKind::New {
                    value = apply_fold_op(value, fold);
                    hits.dtrh_new = true;
                }
            }
            COND_DTRH_UPGRADE => {
                if kind == PurchaseKind::Upgrade
                    && dtrh_upgrade_quota_remaining(campaign, investigator_id) > 0
                {
                    value = apply_fold_op(value, fold);
                    hits.dtrh_upgrade = true;
                }
            }
            COND_PENDING_NEXT_NEW => {
                if kind == PurchaseKind::New
                    && pending_next_new_amount(campaign, investigator_id) > 0
                {
                    // Use pending amount when policy value is −1 sentinel; scale if amount>1.
                    let amount = pending_next_new_amount(campaign, investigator_id);
                    let mut adj = fold.clone();
                    if adj.op == "add" && adj.value < 0 {
                        adj.value = -amount;
                    }
                    value = apply_fold_op(value, &adj);
                    hits.pending_next_new = true;
                }
            }
            _ => {
                // Unknown purchase condition: skip (do not treat as always-true).
            }
        }
    }

    let effective = match kind {
        PurchaseKind::New => value.max(1),
        PurchaseKind::Upgrade => value.max(0),
    };
    (effective, hits)
}

fn apply_fold_op(current: i32, fold: &ModifierPayload) -> i32 {
    match fold.op.as_str() {
        "add" => current.saturating_add(fold.value),
        "set" => fold.value,
        _ => current,
    }
}

/// Subject-bound FoldStat policy for personal purchase XP ±N.
pub fn xp_cost_fold_policy(
    id: impl Into<String>,
    source_card_id: impl Into<String>,
    investigator_id: impl Into<String>,
    delta: i32,
) -> Policy {
    xp_cost_fold_policy_cond(id, source_card_id, investigator_id, delta, "")
}

pub fn xp_cost_fold_policy_cond(
    id: impl Into<String>,
    source_card_id: impl Into<String>,
    investigator_id: impl Into<String>,
    delta: i32,
    condition: impl Into<String>,
) -> Policy {
    let id = id.into();
    let source = source_card_id.into();
    let inv = investigator_id.into();
    Policy {
        shell: InfoShell {
            id: id.clone(),
            source_card_id: source,
            subject: Subject::Bound { card_id: inv },
            lifetime: "campaign".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::FoldStat {
            fold: ModifierPayload {
                stat: STAT_XP_COST.into(),
                op: "add".into(),
                value: delta,
                condition: condition.into(),
                ..ModifierPayload::default()
            },
        },
    }
}

/// Register ungated purchase-cost FoldStat on the campaign bucket.
pub fn register_xp_cost_fold(
    campaign: &mut CampaignState,
    investigator_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
    delta: i32,
) {
    let policy = xp_cost_fold_policy(policy_id, source_card_id, investigator_id, delta);
    campaign
        .purchase_constraints
        .policies
        .insert(policy.shell.id.clone(), policy);
}

/// Register **04109 Arcane Research**: first Spell upgrade this window −1.
///
/// Call [`begin_purchase_window`] to reset the per-window quota to 1.
pub fn register_arcane_research(
    campaign: &mut CampaignState,
    investigator_id: impl Into<String>,
) {
    let inv = investigator_id.into();
    let policy = xp_cost_fold_policy_cond(
        format!("fold.{CARD_ARCANE_RESEARCH}.xp_cost.{inv}"),
        CARD_ARCANE_RESEARCH,
        inv.clone(),
        -1,
        COND_ARCANE_SPELL_UPGRADE,
    );
    campaign
        .purchase_constraints
        .policies
        .insert(policy.shell.id.clone(), policy);
}

/// Register **08059 Down the Rabbit Hole** dual-leaf:
/// - permanent **+1** on new purchases (`COND_DTRH_NEW`)
/// - first [`DTRH_UPGRADE_QUOTA`] upgrades this window each **−1** (`COND_DTRH_UPGRADE`)
///
/// Call [`begin_purchase_window`] to reset the upgrade quota.
pub fn register_down_the_rabbit_hole(
    campaign: &mut CampaignState,
    investigator_id: impl Into<String>,
) {
    let inv = investigator_id.into();
    let new_leaf = xp_cost_fold_policy_cond(
        format!("fold.{CARD_DOWN_THE_RABBIT_HOLE}.new.{inv}"),
        CARD_DOWN_THE_RABBIT_HOLE,
        inv.clone(),
        1,
        COND_DTRH_NEW,
    );
    let up_leaf = xp_cost_fold_policy_cond(
        format!("fold.{CARD_DOWN_THE_RABBIT_HOLE}.upgrade.{inv}"),
        CARD_DOWN_THE_RABBIT_HOLE,
        inv,
        -1,
        COND_DTRH_UPGRADE,
    );
    campaign
        .purchase_constraints
        .policies
        .insert(new_leaf.shell.id.clone(), new_leaf);
    campaign
        .purchase_constraints
        .policies
        .insert(up_leaf.shell.id.clone(), up_leaf);
}

/// Open a purchase window: reset Arcane / DtRH quotas from registered FoldStats.
pub fn begin_purchase_window(campaign: &mut CampaignState) {
    campaign.purchase_window = PurchaseWindowQuotas::default();
    for policy in campaign.purchase_constraints.policies.values() {
        let PolicyBody::FoldStat { fold } = &policy.body else {
            continue;
        };
        if fold.stat != STAT_XP_COST {
            continue;
        }
        let Subject::Bound { card_id } = &policy.shell.subject else {
            continue;
        };
        match fold.condition.as_str() {
            COND_ARCANE_SPELL_UPGRADE => {
                campaign
                    .purchase_window
                    .arcane_spell_upgrade
                    .insert(card_id.clone(), 1);
            }
            COND_DTRH_UPGRADE => {
                campaign
                    .purchase_window
                    .dtrh_upgrade
                    .insert(card_id.clone(), DTRH_UPGRADE_QUOTA);
            }
            _ => {}
        }
    }
}

/// Write **10109 Pelt** pending: next new purchase −1 (before next scenario).
pub fn write_pelt_pending(campaign: &mut CampaignState, investigator_id: impl Into<String>) {
    let inv = investigator_id.into();
    campaign.purchase_pending.retain(|p| match p {
        PurchasePending::NextNewPurchaseDiscount {
            investigator_id,
            source_card_id,
            ..
        } => !(investigator_id == &inv && source_card_id == CARD_PELT_SHIPMENT),
    });
    campaign.purchase_pending.push(PurchasePending::NextNewPurchaseDiscount {
        investigator_id: inv.clone(),
        amount: 1,
        source_card_id: CARD_PELT_SHIPMENT.into(),
    });
    let policy_id = format!("fold.{CARD_PELT_SHIPMENT}.xp_cost.{inv}");
    let policy = xp_cost_fold_policy_cond(
        policy_id,
        CARD_PELT_SHIPMENT,
        inv,
        -1,
        COND_PENDING_NEXT_NEW,
    );
    campaign
        .purchase_constraints
        .policies
        .insert(policy.shell.id.clone(), policy);
}

/// Drop unused purchase pendings (文面：before next scenario).
pub fn expire_purchase_pendings(campaign: &mut CampaignState) {
    let sources: BTreeSet<String> = campaign
        .purchase_pending
        .iter()
        .map(|p| match p {
            PurchasePending::NextNewPurchaseDiscount { source_card_id, .. } => {
                source_card_id.clone()
            }
        })
        .collect();
    campaign.purchase_pending.clear();
    campaign.purchase_constraints.policies.retain(|_, p| {
        let PolicyBody::FoldStat { fold } = &p.body else {
            return true;
        };
        !(fold.stat == STAT_XP_COST
            && fold.condition == COND_PENDING_NEXT_NEW
            && sources.contains(&p.shell.source_card_id))
    });
}

/// Consume gated discounts that hit for this settled op.
pub fn consume_purchase_fold_hits(campaign: &mut CampaignState, op: &UpgradeWindowOp, hits: &XpCostFoldHits) {
    if hits.arcane_spell_upgrade {
        let inv = op.investigator_id();
        if let Some(q) = campaign.purchase_window.arcane_spell_upgrade.get_mut(inv) {
            *q = (*q - 1).max(0);
        }
    }
    if hits.dtrh_upgrade {
        let inv = op.investigator_id();
        if let Some(q) = campaign.purchase_window.dtrh_upgrade.get_mut(inv) {
            *q = (*q - 1).max(0);
        }
    }
    if hits.pending_next_new {
        let inv = op.investigator_id();
        campaign.purchase_pending.retain(|p| match p {
            PurchasePending::NextNewPurchaseDiscount {
                investigator_id, ..
            } => investigator_id != inv,
        });
        // Drop pending FoldStat for this investigator (one-shot).
        campaign.purchase_constraints.policies.retain(|_, p| {
            let PolicyBody::FoldStat { fold } = &p.body else {
                return true;
            };
            if fold.stat != STAT_XP_COST || fold.condition != COND_PENDING_NEXT_NEW {
                return true;
            }
            match &p.shell.subject {
                Subject::Bound { card_id } => card_id != inv,
                _ => true,
            }
        });
    }
}

/// Load example Taboo XP deltas into the campaign (idempotent merge).
pub fn load_example_taboo_xp(campaign: &mut CampaignState) {
    for (k, v) in example_taboo_xp_deltas() {
        campaign.taboo_xp_delta.insert(k, v);
    }
}

/// Myriad purchase: 1 paid copy + up to 2 additional at no XP (RR).
///
/// `extra_free_copies` clamped to 0..=2. First op may include deck-size remove.
pub fn myriad_purchase_ops(
    investigator_id: impl Into<String>,
    definition_id: impl Into<String>,
    level: i32,
    extra_free_copies: u32,
    remove_definition_id: Option<String>,
    base_modifiers: XpCostModifiers,
) -> Vec<UpgradeWindowOp> {
    let inv = investigator_id.into();
    let def = definition_id.into();
    let extras = extra_free_copies.min(2);
    let mut ops = Vec::with_capacity(1 + extras as usize);
    ops.push(UpgradeWindowOp::Purchase {
        investigator_id: inv.clone(),
        definition_id: def.clone(),
        level,
        remove_definition_id,
        modifiers: base_modifiers.clone(),
    });
    for _ in 0..extras {
        let mut free = base_modifiers.clone();
        free.at_no_experience_cost = true;
        ops.push(UpgradeWindowOp::Purchase {
            investigator_id: inv.clone(),
            definition_id: def.clone(),
            level,
            remove_definition_id: None,
            modifiers: free,
        });
    }
    ops
}

/// Deck experience total (FAQ 1.20): Myriad copies after the first do **not** count.
///
/// Uses printed `experience` (+ campaign Taboo delta). Exceptional doubling is a
/// **purchase** rule — deck XP accounting uses adjusted printed pips, not 2×.
pub fn deck_experience_total(
    campaign: &CampaignState,
    investigator_id: &str,
    defs: &DefinitionTable,
) -> i32 {
    let Some(rec) = campaign.investigators.get(investigator_id) else {
        return 0;
    };
    deck_list_experience_total(campaign, &rec.deck_list, defs)
}

pub fn deck_list_experience_total(
    campaign: &CampaignState,
    deck: &[DeckEntry],
    defs: &DefinitionTable,
) -> i32 {
    // Group by title when available, else definition_id.
    let mut groups: BTreeMap<String, Vec<(String, i32, bool)>> = BTreeMap::new();
    for entry in deck {
        let id = &entry.definition_id;
        let profile = defs.get(id);
        let title = profile
            .map(|p| {
                if p.title.is_empty() {
                    id.clone()
                } else {
                    p.title.clone()
                }
            })
            .unwrap_or_else(|| id.clone());
        let printed = profile.map(|p| p.experience).unwrap_or(0);
        let xp = taboo_adjusted_pips(campaign, id, printed, None);
        let myriad = profile
            .map(|p| {
                p.keywords
                    .iter()
                    .any(|k| k.eq_ignore_ascii_case("myriad"))
            })
            .unwrap_or(false);
        groups
            .entry(title)
            .or_default()
            .push((id.clone(), xp, myriad));
    }
    let mut total = 0;
    for copies in groups.values() {
        let myriad = copies.iter().any(|(_, _, m)| *m);
        if myriad {
            // First copy only (highest xp if mixed levels — pay for the first listed).
            if let Some((_, xp, _)) = copies.first() {
                total += *xp;
            }
        } else {
            for (_, xp, _) in copies {
                total += *xp;
            }
        }
    }
    total
}

/// Resolve base cost for an op (Taboo table + Exceptional + floor).
pub fn op_base_xp_cost(campaign: &CampaignState, op: &UpgradeWindowOp) -> i32 {
    match op {
        UpgradeWindowOp::Purchase {
            definition_id,
            level,
            modifiers,
            ..
        } => base_xp_cost_with_taboo(
            Some(campaign),
            definition_id,
            "",
            PurchaseKind::New,
            *level,
            *level,
            modifiers,
        ),
        UpgradeWindowOp::Upgrade {
            from_definition_id,
            to_definition_id,
            from_level,
            to_level,
            modifiers,
            ..
        } => base_xp_cost_with_taboo(
            Some(campaign),
            to_definition_id,
            from_definition_id,
            PurchaseKind::Upgrade,
            *from_level,
            *to_level,
            modifiers,
        ),
    }
}

/// Effective cost + fold hits for an op.
pub fn op_effective_xp_cost(
    campaign: &CampaignState,
    op: &UpgradeWindowOp,
) -> (i32, XpCostFoldHits) {
    let base = op_base_xp_cost(campaign, op);
    fold_effective_xp_cost_detailed(
        campaign,
        op.investigator_id(),
        base,
        op.kind(),
        op.modifiers(),
    )
}

/// Thin helper for tests that still use ungated subject folds via query crate.
#[allow(dead_code)]
pub fn fold_ungated_only(campaign: &CampaignState, investigator_id: &str, base: i32) -> i32 {
    // Filter to empty-condition policies only via temporary Constraints.
    let mut tmp = Constraints::default();
    for (id, p) in &campaign.purchase_constraints.policies {
        if let PolicyBody::FoldStat { fold } = &p.body {
            if fold.condition.is_empty() || fold.condition == "always" {
                tmp.policies.insert(id.clone(), p.clone());
            }
        }
    }
    fold_stats_for_subject(tmp.policies.values(), base, STAT_XP_COST, investigator_id)
}
