//! Campaign archive + Campaign Log (剧本日志) — Victory → XP cut (AHLP-84).
//!
//! **Separation:** [`CampaignState`] is **not** inside a scenario [`Snapshot`].
//! Scenario-scoped Remember stays on `facts.chronicle.remembered`; persistent
//! *Record* phrases, trauma, and unspent XP land here (Chronicle family,
//! CREATED, not Register Buff).
//!
//! Named flows:
//! - [`RESOLVE_OUTCOME_FLOW`] = `seq.campaign.resolve_outcome` — guide body after
//!   [`crate::scenario::enter_resolution`] (RecordPhrase / TraumaDelta / XpDelta /
//!   AwardVictoryXp / …).
//! - [`APPLY_TRAUMA_FLOW`] = `seq.setup.apply_trauma` — SETUP_02 body: project
//!   campaign trauma onto board damage/horror (**no** defeat nest).
//!
//! **Victory → XP:** guide step reads printed Victory X in the victory display
//! (+ optional guide constant) → [`CampaignIntent::XpDelta`]. Victory X is a
//! printed score, **not** a keyword mount.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::characteristic::{victory_points, DefinitionTable};
use crate::damage::{deal, Affliction, DamageError};
use crate::intent::CommitReport;
use crate::scenario::{current_resolution, has_entered_resolution, ResolutionId};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::Snapshot;

/// Board region `place` for the shared victory display (out-of-play).
pub const PLACE_VICTORY_DISPLAY: &str = "victory_display";

/// Guide-body named flow after enter-resolution (design/11 · survey §4.4).
pub const RESOLVE_OUTCOME_FLOW: &str = "seq.campaign.resolve_outcome";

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
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignState {
    pub campaign_id: String,
    pub log: CampaignLog,
    /// Investigator columns (trauma / XP / …).
    pub investigators: BTreeMap<String, CampaignInvestigatorRecord>,
    /// Stub for bag snapshot cut.
    pub difficulty: String,
}

impl CampaignState {
    pub fn new(campaign_id: impl Into<String>) -> Self {
        Self {
            campaign_id: campaign_id.into(),
            log: CampaignLog::default(),
            investigators: BTreeMap::new(),
            difficulty: String::new(),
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
}

/// Thin Composition stand-in for resolution / interlude guide bodies.
#[derive(Clone, Debug, Default)]
pub enum OutcomeBody {
    #[default]
    Empty,
    Intents(Vec<CampaignIntent>),
    Then(Vec<OutcomeBody>),
    /// Read victory-display printed Victory sum + `guide_bonus` → [`XpDelta`] each id.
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
pub struct OutcomeReport {
    pub resolved: bool,
    pub created: bool,
    pub phrases_recorded: Vec<String>,
    pub phrases_crossed_out: Vec<String>,
    pub trauma_deltas: Vec<TraumaDeltaReport>,
    pub xp_deltas: Vec<XpDeltaReport>,
    /// Victory-display printed sum used by [`OutcomeBody::AwardVictoryXp`] (if any).
    pub victory_points_counted: Option<i32>,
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

/// Experience earned this resolution: victory-display total + guide constant (≥ 0).
pub fn victory_xp_earned(snap: &Snapshot, defs: &DefinitionTable, guide_bonus: i32) -> i32 {
    (total_victory_display_points(snap, defs) + guide_bonus).max(0)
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
                    CampaignIntent::TraumaDelta { .. } | CampaignIntent::XpDelta { .. } => {}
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
            let earned = (counted + guide_bonus).max(0);
            report.victory_points_counted = Some(counted);
            let intents: Vec<CampaignIntent> = investigator_ids
                .iter()
                .map(|id| CampaignIntent::XpDelta {
                    investigator_id: id.clone(),
                    delta: earned,
                })
                .collect();
            let (cr, _trauma, xp) = commit_campaign(campaign, &intents)?;
            report.created |= cr.created;
            report.xp_deltas.extend(xp);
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
}
