//! Campaign archive + Campaign Log (剧本日志) — thin cut (AHLP-81).
//!
//! **Separation:** [`CampaignState`] is **not** inside a scenario [`Snapshot`].
//! Scenario-scoped Remember stays on `facts.chronicle.remembered`; persistent
//! *Record* phrases land here (Chronicle family, CREATED, not Register Buff).
//!
//! Named flow [`RESOLVE_OUTCOME_FLOW`] = `seq.campaign.resolve_outcome` runs a
//! short guide Composition stand-in after [`crate::scenario::enter_resolution`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::intent::CommitReport;
use crate::scenario::{current_resolution, has_entered_resolution, ResolutionId};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::Snapshot;

/// Guide-body named flow after enter-resolution (design/11 · survey §4.4).
pub const RESOLVE_OUTCOME_FLOW: &str = "seq.campaign.resolve_outcome";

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

/// Cross-scenario campaign archive (design/11 §6). Separate from scenario Snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignState {
    pub campaign_id: String,
    pub log: CampaignLog,
    /// Stub slots for later cuts (trauma / XP / bag) — unused this slice.
    pub difficulty: String,
}

impl CampaignState {
    pub fn new(campaign_id: impl Into<String>) -> Self {
        Self {
            campaign_id: campaign_id.into(),
            log: CampaignLog::default(),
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
}

/// Thin Composition stand-in for resolution / interlude guide bodies.
#[derive(Clone, Debug, Default)]
pub enum OutcomeBody {
    #[default]
    Empty,
    Intents(Vec<CampaignIntent>),
    Then(Vec<OutcomeBody>),
}

impl OutcomeBody {
    pub fn record_notes(text: impl Into<String>) -> Self {
        Self::Intents(vec![CampaignIntent::RecordPhrase {
            section: SECTION_CAMPAIGN_NOTES.into(),
            text: text.into(),
        }])
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty) || matches!(self, Self::Then(v) if v.is_empty())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CampaignError {
    /// Must enter scenario resolution before resolving campaign outcome.
    NotInResolution,
    Seq(SeqError),
    Halt(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutcomeReport {
    pub resolved: bool,
    pub created: bool,
    pub phrases_recorded: Vec<String>,
    pub phrases_crossed_out: Vec<String>,
    pub resolution: Option<ResolutionId>,
    pub source: String,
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

/// Commit campaign-scoped intents (CREATED when any write lands).
pub fn commit_campaign(
    campaign: &mut CampaignState,
    intents: &[CampaignIntent],
) -> CommitReport {
    let mut created = false;
    for intent in intents {
        let report = match intent {
            CampaignIntent::RecordPhrase { section, text } => {
                record_phrase(campaign, section, text)
            }
            CampaignIntent::CrossOut { section, text } => cross_out(campaign, section, text),
        };
        created |= report.created;
    }
    CommitReport { created }
}

fn execute_body(
    campaign: &mut CampaignState,
    body: &OutcomeBody,
    report: &mut OutcomeReport,
) -> Result<(), CampaignError> {
    match body {
        OutcomeBody::Empty => Ok(()),
        OutcomeBody::Intents(intents) => {
            let cr = commit_campaign(campaign, intents);
            report.created |= cr.created;
            for intent in intents {
                match intent {
                    CampaignIntent::RecordPhrase { text, .. } => {
                        report.phrases_recorded.push(text.clone());
                    }
                    CampaignIntent::CrossOut { text, .. } => {
                        report.phrases_crossed_out.push(text.clone());
                    }
                }
            }
            Ok(())
        }
        OutcomeBody::Then(steps) => {
            for step in steps {
                execute_body(campaign, step, report)?;
            }
            Ok(())
        }
    }
}

/// Pure outcome body (no seq envelope). Prefer [`resolve_outcome`].
pub fn resolve_outcome_body(
    campaign: &mut CampaignState,
    snap: &Snapshot,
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
        resolution: current_resolution(snap),
        source: source.into(),
    };
    execute_body(campaign, body, &mut report)?;
    Ok(report)
}

/// Nest/run [`RESOLVE_OUTCOME_FLOW`] then apply guide body → Campaign Log.
///
/// Requires scenario already in resolution ([`crate::scenario::enter_resolution`]).
/// Writes are CREATED Chronicle-family settles; **not** vacuum (stack envelope).
pub fn resolve_outcome(
    campaign: &mut CampaignState,
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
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
            match resolve_outcome_body(&mut owned, snap, &body_c, &source_c) {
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
        body,
        &format!("notz.{SCENARIO_GATHERING}.{}", id.chronicle_value()),
    )?;
    Ok((enter, outcome))
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap.data.framework.lead_investigator_id = "inv1".into();
        snap.run.framework.step = "INV_2_2_1_TAKE_ACTION".into();
        snap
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

        let (enter, outcome) = resolve_gathering_after_resolution(
            &mut camp,
            &mut snap,
            &mut rt,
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
        let enter: EnterResolutionReport =
            enter_numbered_resolution(&mut snap, &mut rt, 2, "test:R2").unwrap();
        assert!(enter.entered);
        let body = gathering_outcome_body(&ResolutionId::Numbered(2));
        let outcome = resolve_outcome(
            &mut camp,
            &mut snap,
            &mut rt,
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
}
