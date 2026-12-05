//! Enter scenario resolution (冒险结局) — shared gate (design/02 §8 · 10 · 23 #15).
//!
//! Named flow [`ENTER_RESOLUTION_FLOW`] = `seq.scenario.trigger_resolution`.
//!
//! **Entries (same body):**
//! 1. Card / ability `(→R#)` — nest/run this flow with [`ResolutionId::Numbered`]
//! 2. Default — all investigators eliminated (resigned and/or defeated) →
//!    [`ResolutionId::NoResolution`] ("if no resolution was reached")
//!
//! Lead reselection on eliminate is thin-random in [`crate::lead`] (full PI
//! deferred). Campaign Log Record after enter-resolution lives in
//! [`crate::campaign`] (`seq.campaign.resolve_outcome`); this module only
//! stamps scenario-scoped Remember for the resolution cursor.

use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::intent::{commit, Intent};
use crate::world::Snapshot;

/// Shared enter-resolution named flow (Grimoire Scenario Resolution).
pub const ENTER_RESOLUTION_FLOW: &str = "seq.scenario.trigger_resolution";

/// Framework cursor step id once a resolution is entered (design/00 Terminal).
pub const SCENARIO_RESOLUTION_STEP: &str = "SCENARIO_RESOLUTION";

/// Chronicle / memory key for the reached resolution.
pub const RESOLUTION_KEY: &str = "scenario_resolution";

/// Sentinel remembered when no `(→R#)` was reached (all eliminated).
pub const NO_RESOLUTION_VALUE: &str = "NO_RESOLUTION";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolutionId {
    /// Campaign-guide `(→R#)` with `# >= 1`.
    Numbered(i32),
    /// All investigators eliminated / resigned — guide "no resolution was reached".
    NoResolution,
}

impl ResolutionId {
    pub fn chronicle_value(&self) -> String {
        match self {
            Self::Numbered(n) => n.to_string(),
            Self::NoResolution => NO_RESOLUTION_VALUE.into(),
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        if s == NO_RESOLUTION_VALUE {
            return Some(Self::NoResolution);
        }
        let n: i32 = s.parse().ok()?;
        if n >= 1 {
            Some(Self::Numbered(n))
        } else {
            None
        }
    }

    pub fn from_numbered(n: i32) -> Option<Self> {
        if n >= 1 {
            Some(Self::Numbered(n))
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnterResolutionReport {
    pub entered: bool,
    pub already_ended: bool,
    pub resolution: Option<ResolutionId>,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScenarioError {
    InvalidResolution(i32),
    Commit(crate::intent::CommitError),
    Seq(SeqError),
}

/// True when the scenario has already entered resolution (cursor or Chronicle).
pub fn has_entered_resolution(snap: &Snapshot) -> bool {
    if snap.run.framework.step == SCENARIO_RESOLUTION_STEP {
        return true;
    }
    snap.data
        .facts
        .chronicle
        .remembered
        .contains_key(RESOLUTION_KEY)
}

/// Read remembered resolution, if any.
pub fn current_resolution(snap: &Snapshot) -> Option<ResolutionId> {
    snap.data
        .facts
        .chronicle
        .remembered
        .get(RESOLUTION_KEY)
        .and_then(|v| ResolutionId::parse(v))
}

/// Every seat is eliminated (covers all-resigned, all-defeated, or mix).
///
/// Empty seat table → false (setup / no investigators yet).
pub fn all_investigators_eliminated(snap: &Snapshot) -> bool {
    if snap.data.seats.is_empty() {
        return false;
    }
    snap.data.seats.values().all(|s| s.eliminated)
}

/// Active (non-eliminated) investigator seat ids.
pub fn remaining_investigators(snap: &Snapshot) -> Vec<String> {
    snap.data
        .seats
        .iter()
        .filter(|(_, s)| !s.eliminated)
        .map(|(id, _)| id.clone())
        .collect()
}

fn write_memory(snap: &mut Snapshot, id: &ResolutionId, source: &str) {
    let slot = snap.run.memory.entry("scenario".into()).or_default();
    slot.insert("resolution".into(), id.chronicle_value());
    slot.insert("source".into(), source.into());
    slot.insert("entered".into(), "1".into());
}

/// Pure enter-resolution body: Chronicle + FrameworkCursor terminal step.
///
/// Prefer [`enter_resolution`] so the write sits under the named-flow envelope.
pub fn enter_resolution_body(
    snap: &mut Snapshot,
    id: ResolutionId,
    source: &str,
) -> Result<EnterResolutionReport, ScenarioError> {
    if has_entered_resolution(snap) {
        return Ok(EnterResolutionReport {
            entered: false,
            already_ended: true,
            resolution: current_resolution(snap),
            source: source.into(),
        });
    }
    let value = id.chronicle_value();
    let (next, _) = commit(
        snap.clone(),
        &[Intent::ChronicleRemember {
            key: RESOLUTION_KEY.into(),
            value,
        }],
    )
    .map_err(ScenarioError::Commit)?;
    *snap = next;
    snap.run.framework.step = SCENARIO_RESOLUTION_STEP.into();
    snap.run.timing_phase = SCENARIO_RESOLUTION_STEP.into();
    snap.run.framework.waiting_player_window = false;
    snap.run.framework.pending_player_window.clear();
    write_memory(snap, &id, source);
    Ok(EnterResolutionReport {
        entered: true,
        already_ended: false,
        resolution: Some(id),
        source: source.into(),
    })
}

/// Nest/run [`ENTER_RESOLUTION_FLOW`] then apply [`enter_resolution_body`].
///
/// Ability / act-agenda `(→R#)` and default-no-resolution share this entry.
pub fn enter_resolution(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    id: ResolutionId,
    source: &str,
) -> Result<EnterResolutionReport, ScenarioError> {
    let source = source.to_string();
    let id_c = id.clone();
    let run_body = |snap: &mut Snapshot, _rt: &mut SeqRuntime| {
        match enter_resolution_body(snap, id_c.clone(), &source) {
            Ok(rep) => Ok(rep),
            Err(e) => Err(SeqError::Halt(format!("scenario.enter_resolution:{e:?}"))),
        }
    };
    let nested = if rt.stack.depth() > 0 {
        rt.nest(
            snap,
            Trigger::new(ENTER_RESOLUTION_FLOW),
            RunOpts::default(),
            run_body,
        )
    } else {
        rt.run(
            snap,
            Trigger::new(ENTER_RESOLUTION_FLOW),
            RunOpts::default(),
            run_body,
        )
    };
    match nested {
        Ok(rep) => Ok(rep),
        Err(SeqError::Cancelled) => Ok(EnterResolutionReport {
            entered: false,
            already_ended: false,
            resolution: None,
            source,
        }),
        Err(e) => Err(ScenarioError::Seq(e)),
    }
}

/// Ability / card-text `(→R#)` — rejects `n < 1`.
pub fn enter_numbered_resolution(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    n: i32,
    source: &str,
) -> Result<EnterResolutionReport, ScenarioError> {
    let id = ResolutionId::from_numbered(n).ok_or(ScenarioError::InvalidResolution(n))?;
    enter_resolution(snap, rt, id, source)
}

/// After an investigator is eliminated: if none remain → default NO_RESOLUTION.
///
/// Nest envelope when `rt` is provided; otherwise body-only (defeat aftermath).
pub fn maybe_enter_default_resolution(
    snap: &mut Snapshot,
    rt: Option<&mut SeqRuntime>,
) -> Result<Option<EnterResolutionReport>, ScenarioError> {
    if has_entered_resolution(snap) || !all_investigators_eliminated(snap) {
        return Ok(None);
    }
    let source = "default:all_eliminated";
    match rt {
        Some(rt) => Ok(Some(enter_resolution(
            snap,
            rt,
            ResolutionId::NoResolution,
            source,
        )?)),
        None => Ok(Some(enter_resolution_body(
            snap,
            ResolutionId::NoResolution,
            source,
        )?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eliminate::{eliminate, EliminateSpec};
    use crate::characteristic::DefinitionTable;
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

    fn two_inv_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("inv1".into(), card("inv1", CardType::Investigator, "P1"));
        cards.insert("inv2".into(), card("inv2", CardType::Investigator, "P2"));
        let mut regions = BTreeMap::new();
        for (rid, host) in [("threat1", "inv1"), ("hand1", "inv1"), ("threat2", "inv2"), ("hand2", "inv2")]
        {
            let place = if rid.starts_with("threat") {
                "threat_area"
            } else {
                "hand"
            };
            regions.insert(
                rid.into(),
                Region {
                    id: rid.into(),
                    place: place.into(),
                    host_card_id: host.into(),
                    ..Region::default()
                },
            );
        }
        regions.insert(
            "edisc".into(),
            Region {
                id: "edisc".into(),
                place: "discard".into(),
                host_card_id: "encounter".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        seats.insert("inv2".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        snap.data.framework.lead_investigator_id = "inv1".into();
        snap.run.framework.step = "INV_2_2_1_TAKE_ACTION".into();
        snap
    }

    #[test]
    fn ability_r_sharp_enters_shared_flow() {
        let mut snap = two_inv_snap();
        let mut rt = SeqRuntime::new();
        let rep = enter_numbered_resolution(&mut snap, &mut rt, 2, "ability:act3b").unwrap();
        assert!(rep.entered);
        assert_eq!(rep.resolution, Some(ResolutionId::Numbered(2)));
        assert_eq!(snap.run.framework.step, SCENARIO_RESOLUTION_STEP);
        assert_eq!(
            current_resolution(&snap),
            Some(ResolutionId::Numbered(2))
        );
        assert!(rt.bus.events.iter().any(|e| e.sequence_id == ENTER_RESOLUTION_FLOW));
        // Idempotent.
        let again = enter_numbered_resolution(&mut snap, &mut rt, 1, "ability:other").unwrap();
        assert!(!again.entered);
        assert!(again.already_ended);
        assert_eq!(current_resolution(&snap), Some(ResolutionId::Numbered(2)));
    }

    #[test]
    fn default_when_all_eliminated() {
        let mut snap = two_inv_snap();
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        for inv in ["inv1", "inv2"] {
            eliminate(
                &mut snap,
                &mut rt,
                &EliminateSpec {
                    investigator_id: inv.into(),
                    encounter_discard_region: "edisc".into(),
                    investigator_from_region: None,
                    investigator_out_region: None,
                },
                &defs,
                None,
            )
            .unwrap();
        }
        assert!(all_investigators_eliminated(&snap));
        assert_eq!(
            current_resolution(&snap),
            Some(ResolutionId::NoResolution)
        );
        assert_eq!(snap.run.framework.step, SCENARIO_RESOLUTION_STEP);
        assert_eq!(
            snap.run.memory["scenario"]["source"],
            "default:all_eliminated"
        );
    }

    #[test]
    fn one_remaining_does_not_end() {
        let mut snap = two_inv_snap();
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let rep = eliminate(
            &mut snap,
            &mut rt,
            &EliminateSpec {
                investigator_id: "inv1".into(),
                encounter_discard_region: "edisc".into(),
                investigator_from_region: None,
                investigator_out_region: None,
            },
            &defs,
            None,
        )
        .unwrap();
        assert!(!has_entered_resolution(&snap));
        assert_eq!(remaining_investigators(&snap), vec!["inv2".to_string()]);
        // Lead was inv1 → must reselect to sole survivor.
        let lead = rep.lead_reselect.expect("lead reselect");
        assert_eq!(lead.lead_id, "inv2");
        assert_eq!(snap.data.framework.lead_investigator_id, "inv2");
    }

    #[test]
    fn all_resigned_also_default() {
        let mut snap = two_inv_snap();
        for seat in snap.data.seats.values_mut() {
            seat.resigned = true;
            seat.eliminated = true;
        }
        let mut rt = SeqRuntime::new();
        let rep = maybe_enter_default_resolution(&mut snap, Some(&mut rt))
            .unwrap()
            .expect("should enter");
        assert!(rep.entered);
        assert_eq!(rep.resolution, Some(ResolutionId::NoResolution));
    }

    #[test]
    fn invalid_numbered_rejected() {
        let mut snap = two_inv_snap();
        let mut rt = SeqRuntime::new();
        let err = enter_numbered_resolution(&mut snap, &mut rt, 0, "bad").unwrap_err();
        assert!(matches!(err, ScenarioError::InvalidResolution(0)));
        assert!(!has_entered_resolution(&snap));
    }
}
