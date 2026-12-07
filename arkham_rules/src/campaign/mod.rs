//! Campaign archive + Campaign Log (剧本日志) — Victory → XP + earn_xp Fold + purchase window.
//!
//! **Separation:** [`CampaignState`] is **not** inside a scenario [`Snapshot`].
//! Scenario-scoped Remember stays on `facts.chronicle.remembered`; persistent
//! *Record* phrases, trauma, unspent XP, and thin deck lists land here
//! (Chronicle family, CREATED, not Register Buff).
//!
//! Named flows:
//! - [`RESOLVE_OUTCOME_FLOW`] = `seq.campaign.resolve_outcome` — guide body after
//!   [`crate::scenario::enter_resolution`] (RecordPhrase / TraumaDelta / XpDelta /
//!   AwardVictoryXp / …).
//! - [`PURCHASE_WINDOW_FLOW`] = `seq.campaign.purchase_window` — RR Experience step 2:
//!   purchase new cards / upgrade existing, spending [`CampaignInvestigatorRecord::unspent_xp`]
//!   via [`CampaignIntent::XpDelta`] (−) + thin deck mutate; XP amount via
//!   [`STAT_XP_COST`] FoldCost (orthogonal to Award [`earn_xp`]).
//! - [`APPLY_TRAUMA_FLOW`] = `seq.setup.apply_trauma` — SETUP_02 body: project
//!   campaign trauma onto board damage/horror (**no** defeat nest).
//!
//! **Victory → XP:** guide step reads printed Victory X in the victory display
//! (+ optional guide constant) as shared base, then per-investigator
//! [`STAT_EARN_XP`] FoldStat + [`FORBID_EARN_XP`] Restriction →
//! [`CampaignIntent::XpDelta`] only when earned ≥ 1. Victory X is a printed
//! score, **not** a keyword mount. Cannot-earn is Restriction (not Cancel).
//!
//! **Purchase / upgrade spend:** Taboo overlay → Exceptional ×2 base → kind floor
//! → FoldStat [`STAT_XP_COST`] → post-fold floor → [`XpDelta`](−) when > 0.
//! Keys must **not** reuse Award `earn_xp` / `FORBID_EARN_XP`. See [`xp_cost`].

mod xp_cost;

pub use xp_cost::{
    arcane_applies, base_xp_cost, base_xp_cost_with_taboo, begin_purchase_window,
    consume_purchase_fold_hits, deck_experience_total, deck_list_experience_total,
    example_taboo_xp_deltas, expire_purchase_pendings, fold_effective_xp_cost,
    fold_effective_xp_cost_detailed, load_example_taboo_xp, myriad_purchase_ops, op_base_xp_cost,
    op_effective_xp_cost, paid_xp_pips, pending_next_new_applies, register_arcane_research,
    register_down_the_rabbit_hole, register_xp_cost_fold, taboo_adjusted_pips, write_pelt_pending,
    xp_cost_fold_policy, xp_cost_fold_policy_cond, PurchasePending, PurchaseWindowQuotas,
    XpCostFoldHits, XpCostModifiers, CARD_ARCANE_RESEARCH, CARD_DOWN_THE_RABBIT_HOLE,
    CARD_PELT_SHIPMENT, CARD_SCAVENGING_TABOO_EXAMPLE, COND_ARCANE_SPELL_UPGRADE, COND_DTRH_NEW,
    COND_DTRH_UPGRADE, COND_PENDING_NEXT_NEW, DTRH_UPGRADE_QUOTA,
};

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::characteristic::{victory_points, DefinitionTable};
use crate::damage::{deal, Affliction, DamageError};
use crate::intent::{commit, guard_policy, CommitReport, Intent};
use crate::legal::{legal, GuardedAct, LegalVerdict};
use crate::query::query_stat_for_subject;
use crate::scenario::{current_resolution, has_entered_resolution, ResolutionId};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{
    Constraints, GatePayload, GuardPolarity, InfoShell, ModifierPayload, Policy, PolicyBody,
    Snapshot, Subject,
};

/// Board region `place` for the shared victory display (out-of-play).
pub const PLACE_VICTORY_DISPLAY: &str = "victory_display";

/// FoldStat `stat` key — personal ± on Award / Count experience (B/D class).
pub const STAT_EARN_XP: &str = "earn_xp";

/// Restriction gate kind — Ascetic *cannot earn experience* (C class; not Cancel).
pub const FORBID_EARN_XP: &str = "earn_xp";

/// Guide-body named flow after enter-resolution (design/11 · survey §4.4).
pub const RESOLVE_OUTCOME_FLOW: &str = "seq.campaign.resolve_outcome";

/// RR Experience step 2 — purchase / purchase window (design purchase-xp-cost-fold §4.1).
pub const PURCHASE_WINDOW_FLOW: &str = "seq.campaign.purchase_window";

/// FoldStat `stat` key — purchase / upgrade XP **cost** (FoldCost). **Not** Award `earn_xp`.
pub const STAT_XP_COST: &str = "xp_cost";

/// SETUP_02 Take trauma — place damage/horror from campaign records (Grimoire VI.2).
pub const APPLY_TRAUMA_FLOW: &str = "seq.setup.apply_trauma";

/// Default Campaign Notes section id (NotZ log sheet).
pub const SECTION_CAMPAIGN_NOTES: &str = "campaign_notes";

/// Stable phrase key — NotZ · Gathering · house burned (not verbatim guide text).
pub const PHRASE_HOUSE_BURNED: &str = "notz.gathering.house_burned";

/// Stable phrase key — NotZ · Gathering · house still standing.
pub const PHRASE_HOUSE_STILL_STANDING: &str = "notz.gathering.house_still_standing";

/// Night of the Zealot campaign id (data key; no full guide dump).
pub const CAMPAIGN_NOTZ: &str = "night_of_the_zealot";

/// Gathering scenario id.
pub const SCENARIO_GATHERING: &str = "the_gathering";

/// One recorded (or crossed-out) phrase in a log section.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignLogEntry {
    /// Stable phrase key or exact recorded string.
    pub text: String,
    /// Crossed-out entries are ignored by [`check`].
    pub crossed_out: bool,
}

/// Campaign Log sections (Notes, named lists later, …).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignLog {
    /// section id → ordered entries.
    pub sections: BTreeMap<String, Vec<CampaignLogEntry>>,
}

/// One card copy in a campaign deck list (thin; no sleeve / upgrade-sheet yet).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckEntry {
    pub definition_id: String,
}

impl DeckEntry {
    pub fn new(definition_id: impl Into<String>) -> Self {
        Self {
            definition_id: definition_id.into(),
        }
    }
}

/// Persistent per-investigator campaign column (design/11 §6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignInvestigatorRecord {
    pub investigator_id: String,
    /// Physical trauma (创伤 · 体).
    pub physical_trauma: i32,
    /// Mental trauma (创伤 · 精).
    pub mental_trauma: i32,
    /// Printed health (killed threshold). 0 → never auto-killed by trauma.
    pub printed_health: i32,
    /// Printed sanity (insane threshold). 0 → never auto-insane by trauma.
    pub printed_sanity: i32,
    pub killed: bool,
    pub insane: bool,
    /// Unspent experience (经验 · 未用 XP). Authority lives on campaign archive.
    pub unspent_xp: i32,
    /// Thin campaign deck list (购买 / 升级 mutate here, not Board).
    pub deck_list: Vec<DeckEntry>,
}

impl CampaignInvestigatorRecord {
    pub fn new(
        investigator_id: impl Into<String>,
        printed_health: i32,
        printed_sanity: i32,
    ) -> Self {
        Self {
            investigator_id: investigator_id.into(),
            physical_trauma: 0,
            mental_trauma: 0,
            printed_health,
            printed_sanity,
            killed: false,
            insane: false,
            unspent_xp: 0,
            deck_list: Vec::new(),
        }
    }

    /// Recompute killed / insane from trauma vs printed caps (Grimoire Trauma).
    pub fn refresh_elimination_flags(&mut self) {
        if self.printed_health > 0 && self.physical_trauma >= self.printed_health {
            self.killed = true;
        }
        if self.printed_sanity > 0 && self.mental_trauma >= self.printed_sanity {
            self.insane = true;
        }
    }
}

/// Cross-scenario campaign archive (design/11 §6). Separate from scenario Snapshot.
///
/// Note: not `PartialEq` — embeds [`Constraints`] (purchase FoldCost bucket) which
/// does not implement equality; compare fields explicitly in tests when needed.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CampaignState {
    pub campaign_id: String,
    pub log: CampaignLog,
    /// Investigator columns (trauma / XP / …).
    pub investigators: BTreeMap<String, CampaignInvestigatorRecord>,
    /// Stub for bag snapshot cut.
    pub difficulty: String,
    /// Purchase-window FoldCost / related policies (`xp_cost`). Campaign-scoped —
    /// survives scenario teardown (unlike Snapshot `while_in_play`).
    #[serde(default)]
    pub purchase_constraints: Constraints,
    /// One-shot purchase discounts (Pelt / Medallion…) — consumed in purchase window.
    #[serde(default)]
    pub purchase_pending: Vec<xp_cost::PurchasePending>,
    /// Per-window quotas (Arcane first Spell upgrade, …). Reset by [`begin_purchase_window`].
    #[serde(default)]
    pub purchase_window: xp_cost::PurchaseWindowQuotas,
    /// Taboo list XP **deltas** on printed pips (`definition_id` → Δ). Not FoldStat.
    #[serde(default)]
    pub taboo_xp_delta: BTreeMap<String, i32>,
}

impl CampaignState {
    pub fn new(campaign_id: impl Into<String>) -> Self {
        Self {
            campaign_id: campaign_id.into(),
            log: CampaignLog::default(),
            investigators: BTreeMap::new(),
            difficulty: String::new(),
            purchase_constraints: Constraints::default(),
            purchase_pending: Vec::new(),
            purchase_window: xp_cost::PurchaseWindowQuotas::default(),
            taboo_xp_delta: BTreeMap::new(),
        }
    }

    pub fn notz() -> Self {
        Self::new(CAMPAIGN_NOTZ)
    }
}

/// Campaign-scoped Chronicle leaf (CREATED). Not a Snapshot [`crate::intent::Intent`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CampaignIntent {
    /// *Record in your Campaign Log…* → section phrase.
    RecordPhrase { section: String, text: String },
    /// *Cross out…* — marks matching active entry; Check ignores it.
    CrossOut { section: String, text: String },
    /// ± physical / mental trauma on an investigator column (design/11).
    TraumaDelta {
        investigator_id: String,
        physical: i32,
        mental: i32,
    },
    /// ± unspent XP on an investigator column (design/11 · survey §4.2).
    XpDelta {
        investigator_id: String,
        delta: i32,
    },
    /// Add one copy to the campaign deck list (purchase / upgrade target).
    DeckAdd {
        investigator_id: String,
        definition_id: String,
    },
    /// Remove one matching copy from the campaign deck list.
    DeckRemove {
        investigator_id: String,
        definition_id: String,
    },
}

/// Purchase / upgrade kind for the purchase window (XP spend axis).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PurchaseKind {
    /// New card from collection → deck (RR: cost = max(1, printed level)).
    New,
    /// Same-title higher level; remove lower, add higher (RR: cost = max(1, Δlevel)).
    Upgrade,
}

/// One confirmed purchase or upgrade inside [`PURCHASE_WINDOW_FLOW`].
///
/// Host / PI supplies the op after eligibility; this crate settles folded XP
/// cost ([`STAT_XP_COST`]) + thin deck mutate. See [`xp_cost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpgradeWindowOp {
    /// Buy a new card: pay folded cost for `New`; add to deck;
    /// optionally remove one other copy (deck-size maintenance, thin).
    Purchase {
        investigator_id: String,
        definition_id: String,
        /// Printed level / pips for the card being bought (pre-Taboo).
        level: i32,
        /// Optional card removed when adding (non-Permanent RR); None = add only.
        remove_definition_id: Option<String>,
        /// Exceptional / Myriad-free / Taboo / trait hooks.
        modifiers: XpCostModifiers,
    },
    /// Upgrade: remove `from`, add `to`; pay folded upgrade cost.
    Upgrade {
        investigator_id: String,
        from_definition_id: String,
        from_level: i32,
        to_definition_id: String,
        to_level: i32,
        /// Exceptional / Myriad-free / Taboo / trait hooks.
        modifiers: XpCostModifiers,
    },
}

impl UpgradeWindowOp {
    pub fn investigator_id(&self) -> &str {
        match self {
            Self::Purchase {
                investigator_id, ..
            }
            | Self::Upgrade {
                investigator_id, ..
            } => investigator_id,
        }
    }

    pub fn kind(&self) -> PurchaseKind {
        match self {
            Self::Purchase { .. } => PurchaseKind::New,
            Self::Upgrade { .. } => PurchaseKind::Upgrade,
        }
    }

    pub fn modifiers(&self) -> &XpCostModifiers {
        match self {
            Self::Purchase { modifiers, .. } | Self::Upgrade { modifiers, .. } => modifiers,
        }
    }

    /// Base XP cost without campaign Taboo table (modifiers-only / tests).
    pub fn printed_xp_cost(&self) -> i32 {
        match self {
            Self::Purchase {
                level, modifiers, ..
            } => base_xp_cost(PurchaseKind::New, *level, *level, modifiers),
            Self::Upgrade {
                from_level,
                to_level,
                modifiers,
                ..
            } => base_xp_cost(PurchaseKind::Upgrade, *from_level, *to_level, modifiers),
        }
    }

    /// Base including campaign Taboo deltas.
    pub fn base_xp_cost(&self, campaign: &CampaignState) -> i32 {
        op_base_xp_cost(campaign, self)
    }

    /// Effective XP to pay: base → [`STAT_XP_COST`] Fold → post-fold floor.
    pub fn effective_xp_cost(&self, campaign: &CampaignState) -> i32 {
        op_effective_xp_cost(campaign, self).0
    }
}

/// RR Experience printed cost with default modifiers (no Exceptional / Taboo / free).
pub fn printed_xp_cost(kind: PurchaseKind, from_level: i32, to_level: i32) -> i32 {
    base_xp_cost(kind, from_level, to_level, &XpCostModifiers::default())
}

/// Thin Composition stand-in for resolution / interlude guide bodies.
#[derive(Clone, Debug, Default)]
pub enum OutcomeBody {
    #[default]
    Empty,
    Intents(Vec<CampaignIntent>),
    Then(Vec<OutcomeBody>),
    /// Read victory-display printed Victory sum + `guide_bonus` as shared base,
    /// fold per-investigator [`STAT_EARN_XP`], honor [`FORBID_EARN_XP`], then
    /// settle [`XpDelta`] only when earned ≥ 1 (0-amount ban).
    ///
    /// Executes inside [`RESOLVE_OUTCOME_FLOW`] RESOLVE (not vacuum). Uses
    /// [`PrintedProfile::victory`] only — never keyword `"victory"`.
    AwardVictoryXp {
        investigator_ids: Vec<String>,
        guide_bonus: i32,
    },
}

impl OutcomeBody {
    pub fn record_notes(text: impl Into<String>) -> Self {
        Self::Intents(vec![CampaignIntent::RecordPhrase {
            section: SECTION_CAMPAIGN_NOTES.into(),
            text: text.into(),
        }])
    }

    pub fn trauma_delta(
        investigator_id: impl Into<String>,
        physical: i32,
        mental: i32,
    ) -> Self {
        Self::Intents(vec![CampaignIntent::TraumaDelta {
            investigator_id: investigator_id.into(),
            physical,
            mental,
        }])
    }

    pub fn xp_delta(investigator_id: impl Into<String>, delta: i32) -> Self {
        Self::Intents(vec![CampaignIntent::XpDelta {
            investigator_id: investigator_id.into(),
            delta,
        }])
    }

    /// Victory display total + guide constant → XpDelta for each investigator.
    pub fn award_victory_xp(
        investigator_ids: impl IntoIterator<Item = impl Into<String>>,
        guide_bonus: i32,
    ) -> Self {
        Self::AwardVictoryXp {
            investigator_ids: investigator_ids.into_iter().map(Into::into).collect(),
            guide_bonus,
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty) || matches!(self, Self::Then(v) if v.is_empty())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CampaignError {
    /// Must enter scenario resolution before resolving campaign outcome.
    NotInResolution,
    /// TraumaDelta / XpDelta / enroll target missing from campaign roster.
    UnknownInvestigator(String),
    /// Purchase / upgrade needs more unspent XP than available.
    InsufficientXp {
        investigator_id: String,
        need: i32,
        have: i32,
    },
    /// Upgrade / remove target missing from campaign deck list.
    CardNotInDeck {
        investigator_id: String,
        definition_id: String,
    },
    /// SETUP_02 placement failed (missing tokens region, …).
    Damage(String),
    Seq(SeqError),
    Halt(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraumaDeltaReport {
    pub investigator_id: String,
    pub physical_after: i32,
    pub mental_after: i32,
    pub killed: bool,
    pub insane: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XpDeltaReport {
    pub investigator_id: String,
    pub delta: i32,
    pub unspent_xp_after: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckMutateReport {
    pub investigator_id: String,
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

/// One settled purchase or upgrade inside the purchase window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchaseSettleReport {
    pub investigator_id: String,
    pub kind: PurchaseKind,
    pub xp_cost: i32,
    pub xp: Option<XpDeltaReport>,
    pub deck: DeckMutateReport,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpgradeWindowReport {
    pub resolved: bool,
    pub created: bool,
    pub purchases: Vec<PurchaseSettleReport>,
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutcomeReport {
    pub resolved: bool,
    pub created: bool,
    pub phrases_recorded: Vec<String>,
    pub phrases_crossed_out: Vec<String>,
    pub trauma_deltas: Vec<TraumaDeltaReport>,
    pub xp_deltas: Vec<XpDeltaReport>,
    /// Victory-display printed sum used by [`OutcomeBody::AwardVictoryXp`] (if any).
    pub victory_points_counted: Option<i32>,
    /// Per-investigator earned after FoldStat / Restriction / `max(0,·)` (Award path).
    /// Includes zeros that skipped [`XpDelta`] settle.
    pub earned_after_fold: Vec<(String, i32)>,
    pub resolution: Option<ResolutionId>,
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplyTraumaReport {
    pub resolved: bool,
    pub created: bool,
    /// (investigator_id, damage_placed, horror_placed)
    pub placed: Vec<(String, i32, i32)>,
}

/// Enroll (or refresh printed caps for) an investigator in the campaign roster.
pub fn enroll_investigator(
    campaign: &mut CampaignState,
    investigator_id: impl Into<String>,
    printed_health: i32,
    printed_sanity: i32,
) -> &mut CampaignInvestigatorRecord {
    let id = investigator_id.into();
    let entry = campaign
        .investigators
        .entry(id.clone())
        .or_insert_with(|| CampaignInvestigatorRecord::new(id.clone(), printed_health, printed_sanity));
    entry.printed_health = printed_health;
    entry.printed_sanity = printed_sanity;
    entry.refresh_elimination_flags();
    entry
}

/// Append a phrase to a section (CREATED). Idempotent if the same active phrase exists.
pub fn record_phrase(
    campaign: &mut CampaignState,
    section: &str,
    text: &str,
) -> CommitReport {
    let entries = campaign
        .log
        .sections
        .entry(section.into())
        .or_default();
    if entries
        .iter()
        .any(|e| !e.crossed_out && e.text == text)
    {
        // Already recorded and active — still a successful Record settle (CREATED).
        return CommitReport { created: true };
    }
    entries.push(CampaignLogEntry {
        text: text.into(),
        crossed_out: false,
    });
    CommitReport { created: true }
}

/// Cross out the first active matching phrase (CREATED when a mark is written).
pub fn cross_out(
    campaign: &mut CampaignState,
    section: &str,
    text: &str,
) -> CommitReport {
    let Some(entries) = campaign.log.sections.get_mut(section) else {
        return CommitReport { created: false };
    };
    for entry in entries.iter_mut() {
        if !entry.crossed_out && entry.text == text {
            entry.crossed_out = true;
            return CommitReport { created: true };
        }
    }
    CommitReport { created: false }
}

/// *Check Campaign Log* — true iff an **active** (not crossed-out) phrase matches.
pub fn check(campaign: &CampaignState, section: &str, text: &str) -> bool {
    campaign
        .log
        .sections
        .get(section)
        .map(|entries| {
            entries
                .iter()
                .any(|e| !e.crossed_out && e.text == text)
        })
        .unwrap_or(false)
}

/// Convenience: Check Campaign Notes for a phrase key.
pub fn check_notes(campaign: &CampaignState, text: &str) -> bool {
    check(campaign, SECTION_CAMPAIGN_NOTES, text)
}

/// Apply ±trauma to an enrolled investigator; refresh killed/insane (CREATED).
pub fn apply_trauma_delta(
    campaign: &mut CampaignState,
    investigator_id: &str,
    physical: i32,
    mental: i32,
) -> Result<(CommitReport, TraumaDeltaReport), CampaignError> {
    let rec = campaign
        .investigators
        .get_mut(investigator_id)
        .ok_or_else(|| CampaignError::UnknownInvestigator(investigator_id.into()))?;
    if physical != 0 || mental != 0 {
        rec.physical_trauma = (rec.physical_trauma + physical).max(0);
        rec.mental_trauma = (rec.mental_trauma + mental).max(0);
        rec.refresh_elimination_flags();
    }
    let report = TraumaDeltaReport {
        investigator_id: investigator_id.into(),
        physical_after: rec.physical_trauma,
        mental_after: rec.mental_trauma,
        killed: rec.killed,
        insane: rec.insane,
    };
    // Zero delta still settles as CREATED when the leaf ran (guide wrote TraumaDelta).
    Ok((CommitReport { created: true }, report))
}

/// Apply ±unspent XP to an enrolled investigator (CREATED).
pub fn apply_xp_delta(
    campaign: &mut CampaignState,
    investigator_id: &str,
    delta: i32,
) -> Result<(CommitReport, XpDeltaReport), CampaignError> {
    let rec = campaign
        .investigators
        .get_mut(investigator_id)
        .ok_or_else(|| CampaignError::UnknownInvestigator(investigator_id.into()))?;
    if delta != 0 {
        rec.unspent_xp = (rec.unspent_xp + delta).max(0);
    }
    let report = XpDeltaReport {
        investigator_id: investigator_id.into(),
        delta,
        unspent_xp_after: rec.unspent_xp,
    };
    // Zero delta still settles as CREATED when the leaf ran (guide wrote XpDelta).
    Ok((CommitReport { created: true }, report))
}

/// Add one copy to an enrolled investigator's campaign deck list (CREATED).
pub fn deck_add(
    campaign: &mut CampaignState,
    investigator_id: &str,
    definition_id: &str,
) -> Result<CommitReport, CampaignError> {
    let rec = campaign
        .investigators
        .get_mut(investigator_id)
        .ok_or_else(|| CampaignError::UnknownInvestigator(investigator_id.into()))?;
    rec.deck_list.push(DeckEntry::new(definition_id));
    Ok(CommitReport { created: true })
}

/// Remove one matching copy from the campaign deck list (CREATED when removed).
pub fn deck_remove(
    campaign: &mut CampaignState,
    investigator_id: &str,
    definition_id: &str,
) -> Result<CommitReport, CampaignError> {
    let rec = campaign
        .investigators
        .get_mut(investigator_id)
        .ok_or_else(|| CampaignError::UnknownInvestigator(investigator_id.into()))?;
    let Some(idx) = rec
        .deck_list
        .iter()
        .position(|e| e.definition_id == definition_id)
    else {
        return Err(CampaignError::CardNotInDeck {
            investigator_id: investigator_id.into(),
            definition_id: definition_id.into(),
        });
    };
    rec.deck_list.remove(idx);
    Ok(CommitReport { created: true })
}

/// Count copies of `definition_id` in the campaign deck list.
pub fn deck_count(campaign: &CampaignState, investigator_id: &str, definition_id: &str) -> i32 {
    campaign
        .investigators
        .get(investigator_id)
        .map(|rec| {
            rec.deck_list
                .iter()
                .filter(|e| e.definition_id == definition_id)
                .count() as i32
        })
        .unwrap_or(0)
}

/// Sum printed Victory X of cards currently in any `victory_display` region.
///
/// Uses [`victory_points`] / [`PrintedProfile::victory`] only — Vengeance and
/// fake `"victory"` keywords do **not** contribute.
pub fn total_victory_display_points(snap: &Snapshot, defs: &DefinitionTable) -> i32 {
    let mut total = 0;
    for region in snap.data.board.regions.values() {
        if region.place != PLACE_VICTORY_DISPLAY {
            continue;
        }
        for card_id in &region.card_ids {
            let Some(card) = snap.data.board.cards.get(card_id) else {
                continue;
            };
            total += victory_points(defs, &card.definition_id);
        }
    }
    total
}

/// Shared Award base before personal FoldStat: VD printed sum + guide constant.
pub fn victory_xp_base(snap: &Snapshot, defs: &DefinitionTable, guide_bonus: i32) -> i32 {
    total_victory_display_points(snap, defs) + guide_bonus
}

/// Experience earned this resolution **without** personal Fold / Restriction (≥ 0).
/// Prefer [`earned_xp_for_investigator`] on the Award path.
pub fn victory_xp_earned(snap: &Snapshot, defs: &DefinitionTable, guide_bonus: i32) -> i32 {
    victory_xp_base(snap, defs, guide_bonus).max(0)
}

/// Restriction at earn entry: Ascetic *cannot earn experience* (not Cancel).
pub fn forbids_earn_xp(snap: &Snapshot, investigator_id: &str) -> bool {
    legal(
        &snap.data,
        &GuardedAct::EarnXp {
            actor_id: investigator_id.into(),
        },
    ) == LegalVerdict::Forbid
}

/// Per-investigator Award earn after FoldStat `earn_xp`, Restriction, and floor 0.
///
/// Formula: `max(0, query_stat_for_subject(base, earn_xp, inv))`; FORBID → 0.
/// Does **not** drain prior `unspent_xp`.
pub fn earned_xp_for_investigator(
    snap: &Snapshot,
    defs: &DefinitionTable,
    guide_bonus: i32,
    investigator_id: &str,
) -> i32 {
    if forbids_earn_xp(snap, investigator_id) {
        return 0;
    }
    let base = victory_xp_base(snap, defs, guide_bonus);
    query_stat_for_subject(&snap.data, base, STAT_EARN_XP, investigator_id).max(0)
}

/// Build a subject-bound FoldStat policy for personal earn ±N (B/D class).
pub fn earn_xp_fold_policy(
    id: impl Into<String>,
    source_card_id: impl Into<String>,
    investigator_id: impl Into<String>,
    delta: i32,
) -> Policy {
    let id = id.into();
    let source = source_card_id.into();
    let inv = investigator_id.into();
    Policy {
        shell: InfoShell {
            id: id.clone(),
            source_card_id: source,
            subject: Subject::Bound {
                card_id: inv.clone(),
            },
            lifetime: "while_in_play".into(),
            bound_id: String::new(),
        },
        body: PolicyBody::FoldStat {
            fold: ModifierPayload {
                stat: STAT_EARN_XP.into(),
                op: "add".into(),
                value: delta,
                ..ModifierPayload::default()
            },
        },
    }
}

/// Build Restrict GuardIntent for cannot-earn (C class · Ascetic).
pub fn forbid_earn_xp_policy(
    id: impl Into<String>,
    source_card_id: impl Into<String>,
    investigator_id: impl Into<String>,
) -> Policy {
    let inv = investigator_id.into();
    guard_policy(
        id,
        source_card_id,
        GuardPolarity::Restrict,
        GatePayload::EarnXp {
            subject_id: inv,
        },
    )
}

/// Register personal earn FoldStat via ConstraintInsert (not vacuum).
pub fn register_earn_xp_fold(
    snap: Snapshot,
    investigator_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
    delta: i32,
) -> Result<Snapshot, CampaignError> {
    let inv = investigator_id.into();
    let policy = earn_xp_fold_policy(policy_id, source_card_id, inv, delta);
    let (next, _) = commit(snap, &[Intent::ConstraintInsert { policy }])
        .map_err(|e| CampaignError::Halt(format!("register_earn_xp_fold:{e:?}")))?;
    Ok(next)
}

/// Register FORBID_EARN_XP Restriction via ConstraintInsert (not vacuum / not Cancel).
pub fn register_forbid_earn_xp(
    snap: Snapshot,
    investigator_id: impl Into<String>,
    policy_id: impl Into<String>,
    source_card_id: impl Into<String>,
) -> Result<Snapshot, CampaignError> {
    let inv = investigator_id.into();
    if forbids_earn_xp(&snap, &inv) {
        return Ok(snap);
    }
    let policy = forbid_earn_xp_policy(policy_id, source_card_id, inv);
    let (next, _) = commit(snap, &[Intent::ConstraintInsert { policy }])
        .map_err(|e| CampaignError::Halt(format!("register_forbid_earn_xp:{e:?}")))?;
    Ok(next)
}

/// Commit campaign-scoped intents (CREATED when any write lands).
pub fn commit_campaign(
    campaign: &mut CampaignState,
    intents: &[CampaignIntent],
) -> Result<(CommitReport, Vec<TraumaDeltaReport>, Vec<XpDeltaReport>), CampaignError> {
    let mut created = false;
    let mut trauma_deltas = Vec::new();
    let mut xp_deltas = Vec::new();
    for intent in intents {
        match intent {
            CampaignIntent::RecordPhrase { section, text } => {
                let report = record_phrase(campaign, section, text);
                created |= report.created;
            }
            CampaignIntent::CrossOut { section, text } => {
                let report = cross_out(campaign, section, text);
                created |= report.created;
            }
            CampaignIntent::TraumaDelta {
                investigator_id,
                physical,
                mental,
            } => {
                let (report, delta) =
                    apply_trauma_delta(campaign, investigator_id, *physical, *mental)?;
                created |= report.created;
                trauma_deltas.push(delta);
            }
            CampaignIntent::XpDelta {
                investigator_id,
                delta,
            } => {
                let (report, xp) = apply_xp_delta(campaign, investigator_id, *delta)?;
                created |= report.created;
                xp_deltas.push(xp);
            }
            CampaignIntent::DeckAdd {
                investigator_id,
                definition_id,
            } => {
                let report = deck_add(campaign, investigator_id, definition_id)?;
                created |= report.created;
            }
            CampaignIntent::DeckRemove {
                investigator_id,
                definition_id,
            } => {
                let report = deck_remove(campaign, investigator_id, definition_id)?;
                created |= report.created;
            }
        }
    }
    Ok((CommitReport { created }, trauma_deltas, xp_deltas))
}

fn execute_body(
    campaign: &mut CampaignState,
    snap: &Snapshot,
    defs: &DefinitionTable,
    body: &OutcomeBody,
    report: &mut OutcomeReport,
) -> Result<(), CampaignError> {
    match body {
        OutcomeBody::Empty => Ok(()),
        OutcomeBody::Intents(intents) => {
            let (cr, trauma, xp) = commit_campaign(campaign, intents)?;
            report.created |= cr.created;
            report.trauma_deltas.extend(trauma);
            report.xp_deltas.extend(xp);
            for intent in intents {
                match intent {
                    CampaignIntent::RecordPhrase { text, .. } => {
                        report.phrases_recorded.push(text.clone());
                    }
                    CampaignIntent::CrossOut { text, .. } => {
                        report.phrases_crossed_out.push(text.clone());
                    }
                    CampaignIntent::TraumaDelta { .. }
                    | CampaignIntent::XpDelta { .. }
                    | CampaignIntent::DeckAdd { .. }
                    | CampaignIntent::DeckRemove { .. } => {}
                }
            }
            Ok(())
        }
        OutcomeBody::Then(steps) => {
            for step in steps {
                execute_body(campaign, snap, defs, step, report)?;
            }
            Ok(())
        }
        OutcomeBody::AwardVictoryXp {
            investigator_ids,
            guide_bonus,
        } => {
            let counted = total_victory_display_points(snap, defs);
            report.victory_points_counted = Some(counted);
            let mut intents = Vec::new();
            for id in investigator_ids {
                let earned = earned_xp_for_investigator(snap, defs, *guide_bonus, id);
                report.earned_after_fold.push((id.clone(), earned));
                // Fold / FORBID → 0: do not settle XpDelta (AmountPlan zero ban).
                if earned > 0 {
                    intents.push(CampaignIntent::XpDelta {
                        investigator_id: id.clone(),
                        delta: earned,
                    });
                }
            }
            if !intents.is_empty() {
                let (cr, _trauma, xp) = commit_campaign(campaign, &intents)?;
                report.created |= cr.created;
                report.xp_deltas.extend(xp);
            }
            Ok(())
        }
    }
}

/// Pure outcome body (no seq envelope). Prefer [`resolve_outcome`].
pub fn resolve_outcome_body(
    campaign: &mut CampaignState,
    snap: &Snapshot,
    defs: &DefinitionTable,
    body: &OutcomeBody,
    source: &str,
) -> Result<OutcomeReport, CampaignError> {
    if !has_entered_resolution(snap) {
        return Err(CampaignError::NotInResolution);
    }
    let mut report = OutcomeReport {
        resolved: true,
        created: false,
        phrases_recorded: Vec::new(),
        phrases_crossed_out: Vec::new(),
        trauma_deltas: Vec::new(),
        xp_deltas: Vec::new(),
        victory_points_counted: None,
        earned_after_fold: Vec::new(),
        resolution: current_resolution(snap),
        source: source.into(),
    };
    execute_body(campaign, snap, defs, body, &mut report)?;
    Ok(report)
}

/// Nest/run [`RESOLVE_OUTCOME_FLOW`] then apply guide body → Campaign archive.
///
/// Requires scenario already in resolution ([`crate::scenario::enter_resolution`]).
/// Writes are CREATED Chronicle-family settles; **not** vacuum (stack envelope).
pub fn resolve_outcome(
    campaign: &mut CampaignState,
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    body: OutcomeBody,
    source: &str,
) -> Result<OutcomeReport, CampaignError> {
    if !has_entered_resolution(snap) {
        return Err(CampaignError::NotInResolution);
    }
    let source = source.to_string();
    let body_c = body;
    // Temporarily own campaign inside the RESOLVE brick (no raw pointers).
    let mut owned = std::mem::take(campaign);
    let source_c = source.clone();
    let nested = {
        let run_body = |snap: &mut Snapshot, _rt: &mut SeqRuntime| {
            match resolve_outcome_body(&mut owned, snap, defs, &body_c, &source_c) {
                Ok(rep) => Ok(rep),
                Err(e) => Err(SeqError::Halt(format!("campaign.resolve_outcome:{e:?}"))),
            }
        };
        if rt.stack.depth() > 0 {
            rt.nest(
                snap,
                Trigger::new(RESOLVE_OUTCOME_FLOW),
                RunOpts::default(),
                run_body,
            )
        } else {
            rt.run(
                snap,
                Trigger::new(RESOLVE_OUTCOME_FLOW),
                RunOpts::default(),
                run_body,
            )
        }
    };
    *campaign = owned;
    match nested {
        Ok(rep) => Ok(rep),
        Err(SeqError::Cancelled) => Ok(OutcomeReport {
            resolved: false,
            created: false,
            phrases_recorded: Vec::new(),
            phrases_crossed_out: Vec::new(),
            trauma_deltas: Vec::new(),
            xp_deltas: Vec::new(),
            victory_points_counted: None,
            earned_after_fold: Vec::new(),
            resolution: current_resolution(snap),
            source,
        }),
        Err(e) => Err(CampaignError::Seq(e)),
    }
}

/// NotZ · Gathering · one resolution path → one Campaign Notes phrase.
///
/// R1 → house burned; any other numbered / NO_RESOLUTION → house still standing
/// (minimal stand-in — not the full three-resolution matrix).
pub fn gathering_outcome_body(resolution: &ResolutionId) -> OutcomeBody {
    let phrase = match resolution {
        ResolutionId::Numbered(1) => PHRASE_HOUSE_BURNED,
        _ => PHRASE_HOUSE_STILL_STANDING,
    };
    OutcomeBody::record_notes(phrase)
}

/// Enter resolution then run Gathering guide for the reached `(→R#)` / default.
pub fn resolve_gathering_after_resolution(
    campaign: &mut CampaignState,
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    resolution: ResolutionId,
    source: &str,
) -> Result<(crate::scenario::EnterResolutionReport, OutcomeReport), CampaignError> {
    let enter = crate::scenario::enter_resolution(snap, rt, resolution.clone(), source)
        .map_err(|e| CampaignError::Halt(format!("enter_resolution:{e:?}")))?;
    if !enter.entered && !enter.already_ended {
        return Err(CampaignError::Halt("resolution not entered".into()));
    }
    let id = current_resolution(snap).unwrap_or(resolution);
    let body = gathering_outcome_body(&id);
    let outcome = resolve_outcome(
        campaign,
        snap,
        rt,
        defs,
        body,
        &format!("notz.{SCENARIO_GATHERING}.{}", id.chronicle_value()),
    )?;
    Ok((enter, outcome))
}

fn build_purchase_intents(
    campaign: &CampaignState,
    op: &UpgradeWindowOp,
) -> Result<(i32, xp_cost::XpCostFoldHits, Vec<CampaignIntent>, DeckMutateReport), CampaignError>
{
    let (cost, hits) = op_effective_xp_cost(campaign, op);
    match op {
        UpgradeWindowOp::Purchase {
            investigator_id,
            definition_id,
            remove_definition_id,
            ..
        } => {
            let mut intents = Vec::new();
            let mut removed = Vec::new();
            if let Some(remove_id) = remove_definition_id {
                intents.push(CampaignIntent::DeckRemove {
                    investigator_id: investigator_id.clone(),
                    definition_id: remove_id.clone(),
                });
                removed.push(remove_id.clone());
            }
            intents.push(CampaignIntent::DeckAdd {
                investigator_id: investigator_id.clone(),
                definition_id: definition_id.clone(),
            });
            if cost > 0 {
                intents.push(CampaignIntent::XpDelta {
                    investigator_id: investigator_id.clone(),
                    delta: -cost,
                });
            }
            let deck = DeckMutateReport {
                investigator_id: investigator_id.clone(),
                added: vec![definition_id.clone()],
                removed,
            };
            Ok((cost, hits, intents, deck))
        }
        UpgradeWindowOp::Upgrade {
            investigator_id,
            from_definition_id,
            to_definition_id,
            ..
        } => {
            let mut intents = vec![
                CampaignIntent::DeckRemove {
                    investigator_id: investigator_id.clone(),
                    definition_id: from_definition_id.clone(),
                },
                CampaignIntent::DeckAdd {
                    investigator_id: investigator_id.clone(),
                    definition_id: to_definition_id.clone(),
                },
            ];
            if cost > 0 {
                intents.push(CampaignIntent::XpDelta {
                    investigator_id: investigator_id.clone(),
                    delta: -cost,
                });
            }
            let deck = DeckMutateReport {
                investigator_id: investigator_id.clone(),
                added: vec![to_definition_id.clone()],
                removed: vec![from_definition_id.clone()],
            };
            Ok((cost, hits, intents, deck))
        }
    }
}

fn validate_purchase_op(
    campaign: &CampaignState,
    op: &UpgradeWindowOp,
) -> Result<(), CampaignError> {
    let inv = op.investigator_id();
    let rec = campaign
        .investigators
        .get(inv)
        .ok_or_else(|| CampaignError::UnknownInvestigator(inv.into()))?;
    let cost = op.effective_xp_cost(campaign);
    if cost > 0 && rec.unspent_xp < cost {
        return Err(CampaignError::InsufficientXp {
            investigator_id: inv.into(),
            need: cost,
            have: rec.unspent_xp,
        });
    }
    match op {
        UpgradeWindowOp::Purchase {
            remove_definition_id: Some(remove_id),
            ..
        } => {
            if !rec.deck_list.iter().any(|e| e.definition_id == *remove_id) {
                return Err(CampaignError::CardNotInDeck {
                    investigator_id: inv.into(),
                    definition_id: remove_id.clone(),
                });
            }
        }
        UpgradeWindowOp::Upgrade {
            from_definition_id, ..
        } => {
            if !rec
                .deck_list
                .iter()
                .any(|e| e.definition_id == *from_definition_id)
            {
                return Err(CampaignError::CardNotInDeck {
                    investigator_id: inv.into(),
                    definition_id: from_definition_id.clone(),
                });
            }
        }
        UpgradeWindowOp::Purchase {
            remove_definition_id: None,
            ..
        } => {}
    }
    Ok(())
}

/// Pure settle for one purchase / upgrade (no seq envelope). Prefer [`run_purchase_window`].
pub fn settle_purchase_window_op(
    campaign: &mut CampaignState,
    op: &UpgradeWindowOp,
) -> Result<PurchaseSettleReport, CampaignError> {
    validate_purchase_op(campaign, op)?;
    let (cost, hits, intents, deck) = build_purchase_intents(campaign, op)?;
    let (cr, _trauma, xp) = commit_campaign(campaign, &intents)?;
    let _ = cr;
    consume_purchase_fold_hits(campaign, op, &hits);
    Ok(PurchaseSettleReport {
        investigator_id: op.investigator_id().into(),
        kind: op.kind(),
        xp_cost: cost,
        xp: xp.into_iter().next(),
        deck,
    })
}

/// Pure body: settle each op in order (stops on first error; prior ops kept).
///
/// Resets window quotas via [`begin_purchase_window`] once at the start.
pub fn settle_purchase_window_body(
    campaign: &mut CampaignState,
    ops: &[UpgradeWindowOp],
    source: &str,
) -> Result<UpgradeWindowReport, CampaignError> {
    begin_purchase_window(campaign);
    let mut report = UpgradeWindowReport {
        resolved: true,
        created: false,
        purchases: Vec::new(),
        source: source.into(),
    };
    for op in ops {
        let one = settle_purchase_window_op(campaign, op)?;
        if one.xp_cost > 0 || !one.deck.added.is_empty() || !one.deck.removed.is_empty() {
            report.created = true;
        }
        report.purchases.push(one);
    }
    Ok(report)
}

/// Nest/run [`PURCHASE_WINDOW_FLOW`] then settle purchase / upgrade ops → Campaign archive.
///
/// Does **not** require scenario resolution (幕间 / between scenarios). Writes are
/// CREATED Chronicle-family settles under the named-flow envelope (**not** vacuum).
pub fn run_purchase_window(
    campaign: &mut CampaignState,
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    ops: Vec<UpgradeWindowOp>,
    source: &str,
) -> Result<UpgradeWindowReport, CampaignError> {
    let source = source.to_string();
    let ops_c = ops;
    let mut owned = std::mem::take(campaign);
    let source_c = source.clone();
    let nested = {
        let run_body = |snap: &mut Snapshot, _rt: &mut SeqRuntime| {
            let _ = snap;
            match settle_purchase_window_body(&mut owned, &ops_c, &source_c) {
                Ok(rep) => Ok(rep),
                Err(e) => Err(SeqError::Halt(format!("campaign.purchase_window:{e:?}"))),
            }
        };
        if rt.stack.depth() > 0 {
            rt.nest(
                snap,
                Trigger::new(PURCHASE_WINDOW_FLOW),
                RunOpts::default(),
                run_body,
            )
        } else {
            rt.run(
                snap,
                Trigger::new(PURCHASE_WINDOW_FLOW),
                RunOpts::default(),
                run_body,
            )
        }
    };
    *campaign = owned;
    match nested {
        Ok(rep) => Ok(rep),
        Err(SeqError::Cancelled) => Ok(UpgradeWindowReport {
            resolved: false,
            created: false,
            purchases: Vec::new(),
            source,
        }),
        Err(e) => Err(CampaignError::Seq(e)),
    }
}

/// Project campaign trauma → SETUP_02 damage/horror marks (skips killed/insane).
pub fn trauma_marks_for_setup(campaign: &CampaignState) -> BTreeMap<String, (i32, i32)> {
    campaign
        .investigators
        .iter()
        .filter(|(_, rec)| !rec.killed && !rec.insane)
        .filter(|(_, rec)| rec.physical_trauma > 0 || rec.mental_trauma > 0)
        .map(|(id, rec)| (id.clone(), (rec.physical_trauma, rec.mental_trauma)))
        .collect()
}

fn map_damage(err: DamageError) -> CampaignError {
    CampaignError::Damage(format!("{err:?}"))
}

/// Place damage/horror for one investigator (no defeat). Used inside SETUP_02 flow.
fn place_one_trauma(
    snap: Snapshot,
    investigator_id: &str,
    physical: i32,
    mental: i32,
) -> Result<(Snapshot, i32, i32), CampaignError> {
    let mut snap = snap;
    let mut dmg = 0;
    let mut hor = 0;
    if physical > 0 {
        let (next, rep) = deal(snap, investigator_id, Affliction::Damage, physical).map_err(map_damage)?;
        snap = next;
        dmg = rep.dealt;
    }
    if mental > 0 {
        let (next, rep) = deal(snap, investigator_id, Affliction::Horror, mental).map_err(map_damage)?;
        snap = next;
        hor = rep.dealt;
    }
    Ok((snap, dmg, hor))
}

/// Pure SETUP_02 body: place marks from a host-supplied map (no seq envelope).
pub fn apply_setup_trauma_body(
    snap: &mut Snapshot,
    marks: &BTreeMap<String, (i32, i32)>,
) -> Result<ApplyTraumaReport, CampaignError> {
    let mut report = ApplyTraumaReport {
        resolved: true,
        created: false,
        placed: Vec::new(),
    };
    let mut owned = std::mem::take(snap);
    for (inv_id, (physical, mental)) in marks {
        if *physical <= 0 && *mental <= 0 {
            continue;
        }
        let (next, dmg, hor) = place_one_trauma(owned, inv_id, *physical, *mental)?;
        owned = next;
        if dmg > 0 || hor > 0 {
            report.created = true;
            report.placed.push((inv_id.clone(), dmg, hor));
        }
    }
    *snap = owned;
    Ok(report)
}

/// Nest/run [`APPLY_TRAUMA_FLOW`] then place campaign trauma as damage/horror.
///
/// Does **not** nest defeat — Grimoire Setup 2 only places markers.
pub fn apply_setup_trauma(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    marks: &BTreeMap<String, (i32, i32)>,
) -> Result<ApplyTraumaReport, CampaignError> {
    let marks_c = marks.clone();
    let nested = {
        let run_body = |snap: &mut Snapshot, _rt: &mut SeqRuntime| {
            match apply_setup_trauma_body(snap, &marks_c) {
                Ok(rep) => Ok(rep),
                Err(e) => Err(SeqError::Halt(format!("setup.apply_trauma:{e:?}"))),
            }
        };
        if rt.stack.depth() > 0 {
            rt.nest(
                snap,
                Trigger::new(APPLY_TRAUMA_FLOW),
                RunOpts::default(),
                run_body,
            )
        } else {
            rt.run(
                snap,
                Trigger::new(APPLY_TRAUMA_FLOW),
                RunOpts::default(),
                run_body,
            )
        }
    };
    match nested {
        Ok(rep) => Ok(rep),
        Err(SeqError::Cancelled) => Ok(ApplyTraumaReport {
            resolved: false,
            created: false,
            placed: Vec::new(),
        }),
        Err(e) => Err(CampaignError::Seq(e)),
    }
}

/// Convenience: project [`CampaignState`] trauma then run SETUP_02 named flow.
pub fn apply_setup_trauma_from_campaign(
    campaign: &CampaignState,
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
) -> Result<ApplyTraumaReport, CampaignError> {
    let marks = trauma_marks_for_setup(campaign);
    apply_setup_trauma(snap, rt, &marks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::framework::{
        advance_resolving, begin_setup, resolve_current_step, FwStep, StepCtx,
    };
    use crate::scenario::{
        enter_numbered_resolution, EnterResolutionReport, SCENARIO_RESOLUTION_STEP,
    };
    use crate::seq::SeqRuntime;
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::BTreeMap;

    fn card(id: &str, ty: CardType, owner: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: ty,
            owner_id: owner.into(),
            controller_id: owner.into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn mini_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("inv1".into(), card("inv1", CardType::Investigator, "P1"));
        let mut regions = BTreeMap::new();
        regions.insert(
            "hand1".into(),
            Region {
                id: "hand1".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "tok1".into(),
            Region {
                id: "tok1".into(),
                place: "tokens".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "victory".into(),
            Region {
                id: "victory".into(),
                place: PLACE_VICTORY_DISPLAY.into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap.data.framework.lead_investigator_id = "inv1".into();
        snap.run.framework.step = "INV_2_2_1_TAKE_ACTION".into();
        snap
    }

    fn empty_defs() -> DefinitionTable {
        DefinitionTable::default()
    }

    #[test]
    fn record_phrase_created_and_check() {
        let mut camp = CampaignState::notz();
        let rep = record_phrase(&mut camp, SECTION_CAMPAIGN_NOTES, PHRASE_HOUSE_BURNED);
        assert!(rep.created);
        assert!(check_notes(&camp, PHRASE_HOUSE_BURNED));
        assert!(!check_notes(&camp, PHRASE_HOUSE_STILL_STANDING));
    }

    #[test]
    fn cross_out_hides_from_check() {
        let mut camp = CampaignState::notz();
        record_phrase(&mut camp, SECTION_CAMPAIGN_NOTES, PHRASE_HOUSE_BURNED);
        let rep = cross_out(&mut camp, SECTION_CAMPAIGN_NOTES, PHRASE_HOUSE_BURNED);
        assert!(rep.created);
        assert!(!check_notes(&camp, PHRASE_HOUSE_BURNED));
    }

    #[test]
    fn vacuum_body_rejected_without_resolution() {
        let mut camp = CampaignState::notz();
        let snap = mini_snap();
        let err = resolve_outcome_body(
            &mut camp,
            &snap,
            &empty_defs(),
            &OutcomeBody::record_notes(PHRASE_HOUSE_BURNED),
            "test",
        )
        .unwrap_err();
        assert!(matches!(err, CampaignError::NotInResolution));
        assert!(!check_notes(&camp, PHRASE_HOUSE_BURNED));
    }

    #[test]
    fn gathering_r1_records_house_burned_under_named_flow() {
        let mut camp = CampaignState::notz();
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let defs = empty_defs();

        let (enter, outcome) = resolve_gathering_after_resolution(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            ResolutionId::Numbered(1),
            "test:gathering.R1",
        )
        .unwrap();

        assert!(enter.entered);
        assert_eq!(enter.resolution, Some(ResolutionId::Numbered(1)));
        assert_eq!(snap.run.framework.step, SCENARIO_RESOLUTION_STEP);
        assert!(outcome.resolved);
        assert!(outcome.created);
        assert_eq!(
            outcome.phrases_recorded,
            vec![PHRASE_HOUSE_BURNED.to_string()]
        );
        assert!(check_notes(&camp, PHRASE_HOUSE_BURNED));
        assert!(!check_notes(&camp, PHRASE_HOUSE_STILL_STANDING));
        // Scenario Remember is separate — resolution cursor only.
        assert_eq!(
            snap.data.facts.chronicle.remembered.get("scenario_resolution"),
            Some(&"1".to_string())
        );
        // Named flow envelope fired.
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == crate::scenario::ENTER_RESOLUTION_FLOW));
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == RESOLVE_OUTCOME_FLOW));
    }

    #[test]
    fn gathering_r2_records_house_still_standing() {
        let mut camp = CampaignState::notz();
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let defs = empty_defs();
        let enter: EnterResolutionReport =
            enter_numbered_resolution(&mut snap, &mut rt, 2, "test:R2").unwrap();
        assert!(enter.entered);
        let body = gathering_outcome_body(&ResolutionId::Numbered(2));
        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            body,
            "notz.the_gathering.2",
        )
        .unwrap();
        assert!(outcome.created);
        assert!(check_notes(&camp, PHRASE_HOUSE_STILL_STANDING));
        assert!(!check_notes(&camp, PHRASE_HOUSE_BURNED));
    }

    #[test]
    fn scenario_remember_not_auto_persisted_to_campaign() {
        let camp = CampaignState::notz();
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test").unwrap();
        // Scenario Chronicle remember must not appear as Campaign Notes.
        assert!(camp.log.sections.is_empty());
        assert!(!check_notes(&camp, "1"));
        assert!(!check_notes(&camp, "scenario_resolution"));
    }

    #[test]
    fn trauma_delta_in_outcome_writes_campaign_column() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let defs = empty_defs();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:trauma").unwrap();

        let body = OutcomeBody::Then(vec![
            OutcomeBody::record_notes(PHRASE_HOUSE_BURNED),
            OutcomeBody::trauma_delta("inv1", 1, 2),
        ]);
        let outcome =
            resolve_outcome(&mut camp, &mut snap, &mut rt, &defs, body, "test:trauma.body")
                .unwrap();

        assert!(outcome.created);
        assert_eq!(outcome.trauma_deltas.len(), 1);
        assert_eq!(outcome.trauma_deltas[0].physical_after, 1);
        assert_eq!(outcome.trauma_deltas[0].mental_after, 2);
        assert!(!outcome.trauma_deltas[0].killed);
        assert!(!outcome.trauma_deltas[0].insane);
        let rec = camp.investigators.get("inv1").unwrap();
        assert_eq!(rec.physical_trauma, 1);
        assert_eq!(rec.mental_trauma, 2);
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == RESOLVE_OUTCOME_FLOW));
    }

    #[test]
    fn trauma_at_printed_cap_marks_killed() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 3, 5);
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let defs = empty_defs();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:kill").unwrap();

        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::trauma_delta("inv1", 3, 0),
            "test:kill.body",
        )
        .unwrap();

        assert!(outcome.trauma_deltas[0].killed);
        assert!(!outcome.trauma_deltas[0].insane);
        assert!(camp.investigators.get("inv1").unwrap().killed);
        // Killed investigators are skipped by setup projection.
        assert!(trauma_marks_for_setup(&camp).is_empty());
    }

    #[test]
    fn setup_02_applies_campaign_trauma_as_damage_horror() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let defs = empty_defs();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:setup").unwrap();
        resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::trauma_delta("inv1", 2, 1),
            "test:setup.outcome",
        )
        .unwrap();

        // New scenario board (fresh tokens); campaign archive carries trauma.
        let mut next = mini_snap();
        begin_setup(&mut next);
        assert_eq!(next.run.framework.step, "SETUP_01_CHOOSE_INVESTIGATORS");

        let mut ctx = StepCtx::default();
        ctx.setup_trauma = trauma_marks_for_setup(&camp);
        assert_eq!(ctx.setup_trauma.get("inv1"), Some(&(2, 1)));

        let (step, rep) = advance_resolving(&mut next, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Setup02ApplyTrauma);
        assert!(rep.trauma_applied.as_ref().map(|t| t.created).unwrap_or(false));
        assert_eq!(
            rep.trauma_applied.as_ref().map(|t| t.placed.clone()),
            Some(vec![("inv1".into(), 2, 1)])
        );
        assert_eq!(next.token_on_card("inv1", "damage"), 2);
        assert_eq!(next.token_on_card("inv1", "horror"), 1);
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == APPLY_TRAUMA_FLOW));
        // No defeat / elimination from setup placement.
        assert!(!next.data.seats["inv1"].eliminated);
    }

    #[test]
    fn apply_setup_trauma_from_campaign_helper() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().physical_trauma = 1;
        camp.investigators.get_mut("inv1").unwrap().mental_trauma = 1;
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let rep = apply_setup_trauma_from_campaign(&camp, &mut snap, &mut rt).unwrap();
        assert!(rep.created);
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
        assert_eq!(snap.token_on_card("inv1", "horror"), 1);
    }

    #[test]
    fn setup_02_empty_marks_is_noop() {
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        begin_setup(&mut snap);
        let ctx = StepCtx::default();
        let (step, rep) = advance_resolving(&mut snap, &mut rt, &ctx).unwrap();
        assert_eq!(step, FwStep::Setup02ApplyTrauma);
        let trauma = rep.trauma_applied.expect("SETUP_02 reports");
        assert!(trauma.resolved);
        assert!(!trauma.created);
        assert!(trauma.placed.is_empty());
        assert_eq!(snap.token_on_card("inv1", "damage"), 0);
        // Direct resolve still ok.
        let again = resolve_current_step(&mut snap, &mut rt, &ctx).unwrap();
        assert!(again.trauma_applied.is_some());
    }

    #[test]
    fn xp_delta_in_outcome_writes_unspent_xp() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 1;
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let defs = empty_defs();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:xp").unwrap();

        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::xp_delta("inv1", 3),
            "test:xp.body",
        )
        .unwrap();

        assert!(outcome.created);
        assert_eq!(outcome.xp_deltas.len(), 1);
        assert_eq!(outcome.xp_deltas[0].delta, 3);
        assert_eq!(outcome.xp_deltas[0].unspent_xp_after, 4);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 4);
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == RESOLVE_OUTCOME_FLOW));
    }

    #[test]
    fn victory_display_to_xp_under_named_flow() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        let mut snap = mini_snap();
        // Two cards in victory display: Victory 2 + Victory 1 = 3; guide +1 → 4 XP.
        snap.data
            .board
            .cards
            .insert("e1".into(), card("e1", CardType::Enemy, "encounter"));
        snap.data
            .board
            .cards
            .insert("e2".into(), card("e2", CardType::Enemy, "encounter"));
        snap.data
            .board
            .regions
            .get_mut("victory")
            .unwrap()
            .card_ids = vec!["e1".into(), "e2".into()];

        let mut defs = DefinitionTable::default();
        defs.insert(
            "e1",
            PrintedProfile {
                victory: 2,
                vengeance: 5, // must not count toward XP
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "e2",
            PrintedProfile {
                victory: 1,
                ..PrintedProfile::default()
            },
        );
        // Keyword-only "victory" with printed 0 must not inflate the total.
        snap.data
            .board
            .cards
            .insert("fake".into(), card("fake", CardType::Enemy, "encounter"));
        snap.data
            .board
            .regions
            .get_mut("victory")
            .unwrap()
            .card_ids
            .push("fake".into());
        defs.insert(
            "fake",
            PrintedProfile {
                keywords: std::collections::BTreeSet::from(["victory".into()]),
                victory: 0,
                ..PrintedProfile::default()
            },
        );

        assert_eq!(total_victory_display_points(&snap, &defs), 3);

        let mut rt = SeqRuntime::new();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:victory.xp").unwrap();

        let body = OutcomeBody::Then(vec![
            OutcomeBody::record_notes(PHRASE_HOUSE_BURNED),
            OutcomeBody::award_victory_xp(["inv1"], 1),
        ]);
        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            body,
            "notz.the_gathering.1.xp",
        )
        .unwrap();

        assert!(outcome.resolved);
        assert!(outcome.created);
        assert_eq!(outcome.victory_points_counted, Some(3));
        assert_eq!(outcome.earned_after_fold, vec![("inv1".into(), 4)]);
        assert_eq!(outcome.xp_deltas.len(), 1);
        assert_eq!(outcome.xp_deltas[0].delta, 4);
        assert_eq!(outcome.xp_deltas[0].unspent_xp_after, 4);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 4);
        assert!(check_notes(&camp, PHRASE_HOUSE_BURNED));
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == RESOLVE_OUTCOME_FLOW));
    }

    #[test]
    fn vacuum_xp_rejected_without_resolution() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        let snap = mini_snap();
        let err = resolve_outcome_body(
            &mut camp,
            &snap,
            &empty_defs(),
            &OutcomeBody::xp_delta("inv1", 2),
            "test:vacuum.xp",
        )
        .unwrap_err();
        assert!(matches!(err, CampaignError::NotInResolution));
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 0);
    }

    #[test]
    fn printed_xp_cost_new_and_upgrade() {
        assert_eq!(printed_xp_cost(PurchaseKind::New, 0, 0), 1);
        assert_eq!(printed_xp_cost(PurchaseKind::New, 0, 2), 2);
        assert_eq!(printed_xp_cost(PurchaseKind::Upgrade, 0, 1), 1);
        assert_eq!(printed_xp_cost(PurchaseKind::Upgrade, 1, 3), 2);
        assert_eq!(printed_xp_cost(PurchaseKind::Upgrade, 2, 2), 1);
    }

    #[test]
    fn award_then_purchase_deducts_unspent_xp() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        // Seed a level-0 card to remove when buying (deck-size maintenance).
        deck_add(&mut camp, "inv1", "old0").unwrap();

        let mut snap = mini_snap();
        snap.data
            .board
            .cards
            .insert("e1".into(), card("e1", CardType::Enemy, "encounter"));
        snap.data
            .board
            .regions
            .get_mut("victory")
            .unwrap()
            .card_ids = vec!["e1".into()];
        let mut defs = DefinitionTable::default();
        defs.insert(
            "e1",
            PrintedProfile {
                victory: 2,
                ..PrintedProfile::default()
            },
        );

        let mut rt = SeqRuntime::new();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:buy.award").unwrap();
        let award = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::award_victory_xp(["inv1"], 1),
            "test:buy.award.body",
        )
        .unwrap();
        assert_eq!(award.xp_deltas[0].unspent_xp_after, 3);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 3);

        let buy = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: "gun2".into(),
            level: 2,
            remove_definition_id: Some("old0".into()),
            modifiers: XpCostModifiers::default(),
        };
        assert_eq!(buy.printed_xp_cost(), 2);
        assert_eq!(buy.effective_xp_cost(&camp), 2);

        let window = run_purchase_window(
            &mut camp,
            &mut snap,
            &mut rt,
            vec![buy],
            "test:buy.window",
        )
        .unwrap();

        assert!(window.resolved);
        assert!(window.created);
        assert_eq!(window.purchases.len(), 1);
        assert_eq!(window.purchases[0].kind, PurchaseKind::New);
        assert_eq!(window.purchases[0].xp_cost, 2);
        assert_eq!(
            window.purchases[0].xp.as_ref().map(|x| x.delta),
            Some(-2)
        );
        assert_eq!(
            window.purchases[0].xp.as_ref().map(|x| x.unspent_xp_after),
            Some(1)
        );
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 1);
        assert_eq!(deck_count(&camp, "inv1", "gun2"), 1);
        assert_eq!(deck_count(&camp, "inv1", "old0"), 0);
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == PURCHASE_WINDOW_FLOW));
    }

    #[test]
    fn award_then_upgrade_deducts_level_delta() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        deck_add(&mut camp, "inv1", "flash0").unwrap();
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 0;

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let defs = empty_defs();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:up.award").unwrap();
        resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::xp_delta("inv1", 4),
            "test:up.award.body",
        )
        .unwrap();
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 4);

        // Upgrade 0 → 2 costs max(1, 2) = 2.
        let upgrade = UpgradeWindowOp::Upgrade {
            investigator_id: "inv1".into(),
            from_definition_id: "flash0".into(),
            from_level: 0,
            to_definition_id: "flash2".into(),
            to_level: 2,
            modifiers: XpCostModifiers::default(),
        };
        assert_eq!(upgrade.printed_xp_cost(), 2);

        let window = run_purchase_window(
            &mut camp,
            &mut snap,
            &mut rt,
            vec![upgrade],
            "test:up.window",
        )
        .unwrap();

        assert!(window.created);
        assert_eq!(window.purchases[0].kind, PurchaseKind::Upgrade);
        assert_eq!(window.purchases[0].xp_cost, 2);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 2);
        assert_eq!(deck_count(&camp, "inv1", "flash0"), 0);
        assert_eq!(deck_count(&camp, "inv1", "flash2"), 1);
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == PURCHASE_WINDOW_FLOW));
    }

    #[test]
    fn purchase_insufficient_xp_fails_without_mutation() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 1;
        deck_add(&mut camp, "inv1", "keeper").unwrap();

        let buy = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: "expensive3".into(),
            level: 3,
            remove_definition_id: Some("keeper".into()),
            modifiers: XpCostModifiers::default(),
        };
        assert_eq!(buy.printed_xp_cost(), 3);

        let err = settle_purchase_window_op(&mut camp, &buy).unwrap_err();
        assert!(matches!(
            err,
            CampaignError::InsufficientXp {
                need: 3,
                have: 1,
                ..
            }
        ));
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 1);
        assert_eq!(deck_count(&camp, "inv1", "keeper"), 1);
        assert_eq!(deck_count(&camp, "inv1", "expensive3"), 0);
    }

    #[test]
    fn upgrade_insufficient_xp_fails_without_mutation() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 1;
        deck_add(&mut camp, "inv1", "flash0").unwrap();

        let upgrade = UpgradeWindowOp::Upgrade {
            investigator_id: "inv1".into(),
            from_definition_id: "flash0".into(),
            from_level: 0,
            to_definition_id: "flash3".into(),
            to_level: 3,
            modifiers: XpCostModifiers::default(),
        };
        assert_eq!(upgrade.printed_xp_cost(), 3);

        let err = settle_purchase_window_op(&mut camp, &upgrade).unwrap_err();
        assert!(matches!(
            err,
            CampaignError::InsufficientXp {
                need: 3,
                have: 1,
                ..
            }
        ));
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 1);
        assert_eq!(deck_count(&camp, "inv1", "flash0"), 1);
        assert_eq!(deck_count(&camp, "inv1", "flash3"), 0);
    }

    #[test]
    fn upgrade_missing_from_card_fails() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 5;

        let upgrade = UpgradeWindowOp::Upgrade {
            investigator_id: "inv1".into(),
            from_definition_id: "missing0".into(),
            from_level: 0,
            to_definition_id: "missing2".into(),
            to_level: 2,
            modifiers: XpCostModifiers::default(),
        };
        let err = settle_purchase_window_op(&mut camp, &upgrade).unwrap_err();
        assert!(matches!(
            err,
            CampaignError::CardNotInDeck {
                definition_id: ref id,
                ..
            } if id == "missing0"
        ));
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 5);
    }

    /// Exceptional keyword: new purchase pays 2× printed XP (RR · base premultiply).
    #[test]
    fn exceptional_new_purchase_doubles_printed_xp() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 5;
        deck_add(&mut camp, "inv1", "old0").unwrap();

        let buy = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: "exc2".into(),
            level: 2,
            remove_definition_id: Some("old0".into()),
            modifiers: XpCostModifiers {
                exceptional: true,
                ..XpCostModifiers::default()
            },
        };
        assert_eq!(buy.printed_xp_cost(), 4);
        assert_eq!(buy.effective_xp_cost(&camp), 4);

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let window = run_purchase_window(
            &mut camp,
            &mut snap,
            &mut rt,
            vec![buy],
            "test:exceptional.buy",
        )
        .unwrap();

        assert_eq!(window.purchases[0].xp_cost, 4);
        assert_eq!(
            window.purchases[0].xp.as_ref().map(|x| x.delta),
            Some(-4)
        );
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 1);
        assert_eq!(deck_count(&camp, "inv1", "exc2"), 1);
    }

    /// 04109 Arcane: first Spell upgrade −1 (quota); second Spell upgrade full price.
    #[test]
    fn arcane_research_first_spell_upgrade_quota() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 5;
        deck_add(&mut camp, "inv1", "spell0").unwrap();
        deck_add(&mut camp, "inv1", "spell0b").unwrap();
        register_arcane_research(&mut camp, "inv1");

        let first = UpgradeWindowOp::Upgrade {
            investigator_id: "inv1".into(),
            from_definition_id: "spell0".into(),
            from_level: 0,
            to_definition_id: "spell1".into(),
            to_level: 1,
            modifiers: XpCostModifiers::with_spell_trait(),
        };
        let second = UpgradeWindowOp::Upgrade {
            investigator_id: "inv1".into(),
            from_definition_id: "spell0b".into(),
            from_level: 0,
            to_definition_id: "spell1b".into(),
            to_level: 1,
            modifiers: XpCostModifiers::with_spell_trait(),
        };

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let window = run_purchase_window(
            &mut camp,
            &mut snap,
            &mut rt,
            vec![first, second],
            "test:arcane.quota",
        )
        .unwrap();

        // First Spell upgrade: 1 − 1 → 0 (no XpDelta). Second: full 1.
        assert_eq!(window.purchases[0].xp_cost, 0);
        assert!(window.purchases[0].xp.is_none());
        assert_eq!(window.purchases[1].xp_cost, 1);
        assert_eq!(
            window.purchases[1].xp.as_ref().map(|x| x.delta),
            Some(-1)
        );
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 4);
        assert_eq!(
            camp.purchase_window
                .arcane_spell_upgrade
                .get("inv1")
                .copied(),
            Some(0)
        );
    }

    /// Non-Spell upgrade does not consume Arcane quota.
    #[test]
    fn arcane_ignores_non_spell_upgrade() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 3;
        deck_add(&mut camp, "inv1", "gun0").unwrap();
        register_arcane_research(&mut camp, "inv1");
        begin_purchase_window(&mut camp);
        assert_eq!(
            camp.purchase_window
                .arcane_spell_upgrade
                .get("inv1")
                .copied(),
            Some(1)
        );

        let upgrade = UpgradeWindowOp::Upgrade {
            investigator_id: "inv1".into(),
            from_definition_id: "gun0".into(),
            from_level: 0,
            to_definition_id: "gun1".into(),
            to_level: 1,
            modifiers: XpCostModifiers::default(), // no Spell trait
        };
        assert_eq!(upgrade.effective_xp_cost(&camp), 1);
        settle_purchase_window_op(&mut camp, &upgrade).unwrap();
        assert_eq!(
            camp.purchase_window
                .arcane_spell_upgrade
                .get("inv1")
                .copied(),
            Some(1)
        );
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 2);
    }

    /// 10109 Pelt: write pending → next new purchase −1 (FAQ 1.8 still floors new at 1).
    #[test]
    fn pelt_pending_write_consume_on_new_purchase() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 3;
        write_pelt_pending(&mut camp, "inv1");
        assert_eq!(camp.purchase_pending.len(), 1);

        let buy0 = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: "lvl0".into(),
            level: 0,
            remove_definition_id: None,
            modifiers: XpCostModifiers::default(),
        };
        // Base 1, Pelt −1 → 0 → New floor 1; pending still consumed.
        assert_eq!(buy0.effective_xp_cost(&camp), 1);

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        run_purchase_window(
            &mut camp,
            &mut snap,
            &mut rt,
            vec![buy0],
            "test:pelt.consume",
        )
        .unwrap();
        assert!(camp.purchase_pending.is_empty());
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 2);

        // Second new buy: no pending.
        let buy2 = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: "lvl2".into(),
            level: 2,
            remove_definition_id: None,
            modifiers: XpCostModifiers::default(),
        };
        begin_purchase_window(&mut camp);
        assert_eq!(buy2.effective_xp_cost(&camp), 2);
    }

    #[test]
    fn pelt_pending_expires_before_next_scenario() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        write_pelt_pending(&mut camp, "inv1");
        assert!(!camp.purchase_pending.is_empty());
        expire_purchase_pendings(&mut camp);
        assert!(camp.purchase_pending.is_empty());
    }

    /// Myriad: 1 paid + 2 free copies; FAQ 1.20 deck XP counts first copy only.
    #[test]
    fn myriad_free_copies_and_deck_xp_counting() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 3;

        let ops = myriad_purchase_ops(
            "inv1",
            "myriad2",
            2,
            2,
            None,
            XpCostModifiers::default(),
        );
        assert_eq!(ops.len(), 3);
        assert!(!ops[0].modifiers().at_no_experience_cost);
        assert!(ops[1].modifiers().at_no_experience_cost);
        assert!(ops[2].modifiers().at_no_experience_cost);

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let window =
            run_purchase_window(&mut camp, &mut snap, &mut rt, ops, "test:myriad").unwrap();
        assert_eq!(window.purchases[0].xp_cost, 2);
        assert_eq!(window.purchases[1].xp_cost, 0);
        assert_eq!(window.purchases[2].xp_cost, 0);
        assert_eq!(deck_count(&camp, "inv1", "myriad2"), 3);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 1);

        let mut defs = DefinitionTable::default();
        defs.insert(
            "myriad2",
            PrintedProfile {
                title: "Myriad Card".into(),
                experience: 2,
                keywords: std::collections::BTreeSet::from(["myriad".into()]),
                ..PrintedProfile::default()
            },
        );
        // Three copies, Myriad → only first counts → 2 XP in deck total.
        assert_eq!(deck_experience_total(&camp, "inv1", &defs), 2);
    }

    /// Taboo list delta on Scavenging 01073: printed 0 +2 → pay 2.
    #[test]
    fn taboo_scavenging_xp_delta_applied() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 3;
        load_example_taboo_xp(&mut camp);
        assert_eq!(
            camp.taboo_xp_delta.get(CARD_SCAVENGING_TABOO_EXAMPLE),
            Some(&2)
        );

        let buy = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: CARD_SCAVENGING_TABOO_EXAMPLE.into(),
            level: 0,
            remove_definition_id: None,
            modifiers: XpCostModifiers::default(),
        };
        assert_eq!(buy.printed_xp_cost(), 1); // modifiers-only ignores campaign table
        assert_eq!(buy.base_xp_cost(&camp), 2); // Taboo +2 on printed 0
        assert_eq!(buy.effective_xp_cost(&camp), 2);

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        run_purchase_window(&mut camp, &mut snap, &mut rt, vec![buy], "test:taboo")
            .unwrap();
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 1);
    }

    #[test]
    fn exceptional_plus_ungated_fold_stacks_after_premultiply() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        register_xp_cost_fold(&mut camp, "inv1", "fold.generic.new", "x", 1);

        let buy = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: "exc2".into(),
            level: 2,
            remove_definition_id: None,
            modifiers: XpCostModifiers {
                exceptional: true,
                ..XpCostModifiers::default()
            },
        };
        assert_eq!(buy.printed_xp_cost(), 4);
        assert_eq!(buy.effective_xp_cost(&camp), 5);
    }

    /// 08059 DtRH leaf 1: permanent +1 on new purchases.
    #[test]
    fn dtrh_new_purchase_plus_one() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 5;
        register_down_the_rabbit_hole(&mut camp, "inv1");

        let buy = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: "gun2".into(),
            level: 2,
            remove_definition_id: None,
            modifiers: XpCostModifiers::default(),
        };
        // Base 2 + DtRH +1 → 3.
        assert_eq!(buy.printed_xp_cost(), 2);
        begin_purchase_window(&mut camp);
        assert_eq!(buy.effective_xp_cost(&camp), 3);

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let window =
            run_purchase_window(&mut camp, &mut snap, &mut rt, vec![buy], "test:dtrh.new")
                .unwrap();
        assert_eq!(window.purchases[0].xp_cost, 3);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 2);
    }

    /// 08059 DtRH leaf 2: first two upgrades −1 each; third full price.
    #[test]
    fn dtrh_first_two_upgrades_minus_one() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 10;
        deck_add(&mut camp, "inv1", "a0").unwrap();
        deck_add(&mut camp, "inv1", "b0").unwrap();
        deck_add(&mut camp, "inv1", "c0").unwrap();
        register_down_the_rabbit_hole(&mut camp, "inv1");

        let ups: Vec<_> = ["a", "b", "c"]
            .iter()
            .map(|t| UpgradeWindowOp::Upgrade {
                investigator_id: "inv1".into(),
                from_definition_id: format!("{t}0"),
                from_level: 0,
                to_definition_id: format!("{t}1"),
                to_level: 1,
                modifiers: XpCostModifiers::default(),
            })
            .collect();

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let window =
            run_purchase_window(&mut camp, &mut snap, &mut rt, ups, "test:dtrh.up").unwrap();

        // Δ1 upgrades: 1−1=0, 1−1=0, then full 1.
        assert_eq!(window.purchases[0].xp_cost, 0);
        assert_eq!(window.purchases[1].xp_cost, 0);
        assert_eq!(window.purchases[2].xp_cost, 1);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 9);
        assert_eq!(
            camp.purchase_window.dtrh_upgrade.get("inv1").copied(),
            Some(0)
        );
    }

    /// DtRH both leaves in one window: new +1 and upgrade −1 stack correctly.
    #[test]
    fn dtrh_dual_leaf_same_window() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 8;
        deck_add(&mut camp, "inv1", "flash0").unwrap();
        register_down_the_rabbit_hole(&mut camp, "inv1");

        let buy = UpgradeWindowOp::Purchase {
            investigator_id: "inv1".into(),
            definition_id: "tool1".into(),
            level: 1,
            remove_definition_id: None,
            modifiers: XpCostModifiers::default(),
        };
        let upgrade = UpgradeWindowOp::Upgrade {
            investigator_id: "inv1".into(),
            from_definition_id: "flash0".into(),
            from_level: 0,
            to_definition_id: "flash2".into(),
            to_level: 2,
            modifiers: XpCostModifiers::default(),
        };

        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let window = run_purchase_window(
            &mut camp,
            &mut snap,
            &mut rt,
            vec![buy, upgrade],
            "test:dtrh.both",
        )
        .unwrap();

        // New level 1: 1+1=2. Upgrade 0→2: base 2 −1 = 1.
        assert_eq!(window.purchases[0].xp_cost, 2);
        assert_eq!(window.purchases[1].xp_cost, 1);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 5);
        assert_eq!(
            camp.purchase_window.dtrh_upgrade.get("inv1").copied(),
            Some(1)
        );
    }

    /// B +: Charon's Obol (+2) + Delve Too Deep Victory 1 shared base → 3 XP.
    #[test]
    fn earn_xp_fold_obol_plus_delve_victory() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        let mut snap = mini_snap();
        // 02111 Delve Too Deep — Victory 1 in shared VD pool.
        snap.data
            .board
            .cards
            .insert("02111".into(), card("02111", CardType::Event, "encounter"));
        snap.data
            .board
            .regions
            .get_mut("victory")
            .unwrap()
            .card_ids = vec!["02111".into()];
        let mut defs = DefinitionTable::default();
        defs.insert(
            "02111",
            PrintedProfile {
                victory: 1,
                ..PrintedProfile::default()
            },
        );
        // 03308 Charon's Obol — personal FoldStat +2 (no printed Victory on card).
        snap = register_earn_xp_fold(snap, "inv1", "fold.03308.earn_xp", "03308", 2).unwrap();

        let mut rt = SeqRuntime::new();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:obol").unwrap();
        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::award_victory_xp(["inv1"], 0),
            "test:obol.award",
        )
        .unwrap();

        assert_eq!(outcome.victory_points_counted, Some(1));
        assert_eq!(outcome.earned_after_fold, vec![("inv1".into(), 3)]);
        assert_eq!(outcome.xp_deltas.len(), 1);
        assert_eq!(outcome.xp_deltas[0].delta, 3);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 3);
    }

    /// B +: 06160 in VD with no printed Victory → does not inflate A; Fold +1 does.
    #[test]
    fn earn_xp_fold_06160_no_victory_plus_one() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        let mut snap = mini_snap();
        snap.data
            .board
            .cards
            .insert("06160".into(), card("06160", CardType::Treachery, "encounter"));
        snap.data
            .board
            .cards
            .insert("02111".into(), card("02111", CardType::Event, "encounter"));
        snap.data
            .board
            .regions
            .get_mut("victory")
            .unwrap()
            .card_ids = vec!["06160".into(), "02111".into()];
        let mut defs = DefinitionTable::default();
        defs.insert(
            "06160",
            PrintedProfile {
                victory: 0, // no Victory on card — A class contributes 0
                ..PrintedProfile::default()
            },
        );
        defs.insert(
            "02111",
            PrintedProfile {
                victory: 1,
                ..PrintedProfile::default()
            },
        );
        snap = register_earn_xp_fold(snap, "inv1", "fold.06160.earn_xp", "06160", 1).unwrap();

        let mut rt = SeqRuntime::new();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:06160").unwrap();
        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::award_victory_xp(["inv1"], 0),
            "test:06160.award",
        )
        .unwrap();

        // Shared VD = only 02111's Victory 1; 06160 +1 is personal Fold.
        assert_eq!(outcome.victory_points_counted, Some(1));
        assert_eq!(outcome.earned_after_fold, vec![("inv1".into(), 2)]);
        assert_eq!(outcome.xp_deltas[0].delta, 2);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 2);
    }

    /// B −: Hospital Debts −2 with floor; does not drain prior unspent.
    #[test]
    fn earn_xp_fold_hospital_debts_floor_preserves_prior() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        camp.investigators.get_mut("inv1").unwrap().unspent_xp = 5;
        let mut snap = mini_snap();
        // Shared base Victory 1; Fold −2 → raw −1 → earned 0 (no settle).
        snap.data
            .board
            .cards
            .insert("02111".into(), card("02111", CardType::Event, "encounter"));
        snap.data
            .board
            .regions
            .get_mut("victory")
            .unwrap()
            .card_ids = vec!["02111".into()];
        let mut defs = DefinitionTable::default();
        defs.insert(
            "02111",
            PrintedProfile {
                victory: 1,
                ..PrintedProfile::default()
            },
        );
        snap = register_earn_xp_fold(snap, "inv1", "fold.01011.earn_xp", "01011", -2).unwrap();

        let mut rt = SeqRuntime::new();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:debts").unwrap();
        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::award_victory_xp(["inv1"], 0),
            "test:debts.award",
        )
        .unwrap();

        assert_eq!(outcome.victory_points_counted, Some(1));
        assert_eq!(outcome.earned_after_fold, vec![("inv1".into(), 0)]);
        assert!(outcome.xp_deltas.is_empty());
        assert!(!outcome.created);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 5);

        // Fewer with positive remainder: base 3, −2 → earn 1; prior 5 → 6.
        let mut camp2 = CampaignState::notz();
        enroll_investigator(&mut camp2, "inv1", 7, 5);
        camp2.investigators.get_mut("inv1").unwrap().unspent_xp = 5;
        let mut snap2 = mini_snap();
        snap2.data
            .board
            .cards
            .insert("e1".into(), card("e1", CardType::Enemy, "encounter"));
        snap2.data
            .board
            .regions
            .get_mut("victory")
            .unwrap()
            .card_ids = vec!["e1".into()];
        let mut defs2 = DefinitionTable::default();
        defs2.insert(
            "e1",
            PrintedProfile {
                victory: 3,
                ..PrintedProfile::default()
            },
        );
        snap2 = register_earn_xp_fold(snap2, "inv1", "fold.01011.earn_xp", "01011", -2).unwrap();
        let mut rt2 = SeqRuntime::new();
        enter_numbered_resolution(&mut snap2, &mut rt2, 1, "test:debts2").unwrap();
        let outcome2 = resolve_outcome(
            &mut camp2,
            &mut snap2,
            &mut rt2,
            &defs2,
            OutcomeBody::award_victory_xp(["inv1"], 0),
            "test:debts2.award",
        )
        .unwrap();
        assert_eq!(outcome2.earned_after_fold, vec![("inv1".into(), 1)]);
        assert_eq!(outcome2.xp_deltas[0].delta, 1);
        assert_eq!(camp2.investigators.get("inv1").unwrap().unspent_xp, 6);
    }

    /// C: Ascetic FORBID_EARN_XP → Award skips XpDelta; direct purchase grant still ok.
    #[test]
    fn forbid_earn_xp_blocks_award_not_direct_grant() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        let mut snap = mini_snap();
        snap.data
            .board
            .cards
            .insert("02111".into(), card("02111", CardType::Event, "encounter"));
        snap.data
            .board
            .regions
            .get_mut("victory")
            .unwrap()
            .card_ids = vec!["02111".into()];
        let mut defs = DefinitionTable::default();
        defs.insert(
            "02111",
            PrintedProfile {
                victory: 1,
                ..PrintedProfile::default()
            },
        );
        // 11095 Ascetic — Restriction at earn entry (ConstraintInsert, not Cancel).
        snap = register_forbid_earn_xp(snap, "inv1", "restrict.11095.forbid_earn", "11095")
            .unwrap();
        assert!(forbids_earn_xp(&snap, "inv1"));

        let mut rt = SeqRuntime::new();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:ascetic").unwrap();
        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::award_victory_xp(["inv1"], 2),
            "test:ascetic.award",
        )
        .unwrap();

        assert_eq!(outcome.victory_points_counted, Some(1));
        assert_eq!(outcome.earned_after_fold, vec![("inv1".into(), 0)]);
        assert!(outcome.xp_deltas.is_empty());
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 0);

        // Purchase-window grant (E1) still settles XpDelta directly — Restriction
        // only gates Award earn, not spend / prior unspent / instant grant.
        let grant = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::xp_delta("inv1", 10),
            "test:ascetic.purchase_grant",
        )
        .unwrap();
        assert_eq!(grant.xp_deltas[0].delta, 10);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 10);
    }

    #[test]
    fn award_zero_base_skips_xp_delta_settle() {
        let mut camp = CampaignState::notz();
        enroll_investigator(&mut camp, "inv1", 7, 5);
        let mut snap = mini_snap();
        let mut rt = SeqRuntime::new();
        let defs = empty_defs();
        enter_numbered_resolution(&mut snap, &mut rt, 1, "test:zero").unwrap();
        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
            &defs,
            OutcomeBody::award_victory_xp(["inv1"], 0),
            "test:zero.award",
        )
        .unwrap();
        assert_eq!(outcome.victory_points_counted, Some(0));
        assert_eq!(outcome.earned_after_fold, vec![("inv1".into(), 0)]);
        assert!(outcome.xp_deltas.is_empty());
        assert!(!outcome.created);
        assert_eq!(camp.investigators.get("inv1").unwrap().unspent_xp, 0);
    }
}
