//! Investigator elimination cleanup (23 #4 · GD InvestigatorElimination).
//!
//! Nest `seq.investigator.eliminate`: discard encounter cards from threat area
//! and Hidden encounter cards from hand → encounter discard; set Seat.eliminated.
//! After cleanup:
//! - if Lead out and survivors remain → thin random Lead reselect (#14)
//! - if no investigators remain → default scenario end (#15)
//! Resign clue-drop is a separate precede step (Composition Then).

use crate::characteristic::{BlankTable, DefinitionTable};
use crate::lead::{self, LeadReport};
use crate::restriction::{forbids_leave_hand, unregister_hidden, RestrictionError};
use crate::scenario::{self, EnterResolutionReport};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{CardType, Seat, Snapshot};
use crate::zone::{self, ZoneError, ZoneMoveReport};

#[derive(Clone, Debug)]
pub struct EliminateSpec {
    pub investigator_id: String,
    pub encounter_discard_region: String,
    /// Optional investigator leave-play (defeated out of play).
    pub investigator_from_region: Option<String>,
    pub investigator_out_region: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EliminateReport {
    pub eliminated: bool,
    pub discarded: Vec<String>,
    pub investigator_left: bool,
    pub leave: Option<ZoneMoveReport>,
    /// Lead reselected when prior Lead was eliminated and ≥1 remain.
    pub lead_reselect: Option<LeadReport>,
    /// Set when this elimination emptied the table → default NO_RESOLUTION.
    pub default_resolution: Option<EnterResolutionReport>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EliminateError {
    MissingSeat(String),
    AlreadyEliminated,
    MissingThreatRegion(String),
    MissingHandRegion(String),
    Zone(ZoneError),
    Restriction(RestrictionError),
    Lead(lead::LeadError),
    Scenario(scenario::ScenarioError),
    Seq(SeqError),
}

fn threat_region_id(snap: &Snapshot, inv_id: &str) -> Option<String> {
    snap.region_id_for_place(inv_id, "threat_area").cloned()
}

fn hand_region_id(snap: &Snapshot, inv_id: &str) -> Option<String> {
    snap.region_id_for_place(inv_id, "hand").cloned()
}

fn is_encounterish(snap: &Snapshot, card_id: &str) -> bool {
    let Some(card) = snap.data.board.cards.get(card_id) else {
        return false;
    };
    card.card_type == CardType::Enemy || card.owner_id == "encounter"
}

/// Encounter card in hand under LeaveHand Guard (Hidden pack) — elimination special case.
fn is_hidden_encounter_in_hand(snap: &Snapshot, card_id: &str) -> bool {
    let Some(card) = snap.data.board.cards.get(card_id) else {
        return false;
    };
    if card.owner_id != "encounter" {
        return false;
    }
    forbids_leave_hand(snap, card_id)
}

/// Elimination leave-hand special case: clear Hidden pack (Divert+Guard+Prop), then discard.
fn discard_to_encounter(
    snap: Snapshot,
    card_id: &str,
    from_region: &str,
    discard_region: &str,
) -> Result<(Snapshot, ZoneMoveReport), EliminateError> {
    let snap = if forbids_leave_hand(&snap, card_id) {
        unregister_hidden(snap, card_id).map_err(EliminateError::Restriction)?
    } else {
        snap
    };
    zone::zone_move(snap, card_id, from_region, discard_region, Some(discard_region))
        .map_err(EliminateError::Zone)
}

/// Core cleanup body (no nest) — used inside `seq.investigator.eliminate`.
pub fn eliminate_body(
    mut snap: Snapshot,
    spec: &EliminateSpec,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<(Snapshot, EliminateReport), EliminateError> {
    let inv = &spec.investigator_id;
    let seat = snap
        .data
        .seats
        .get(inv)
        .ok_or_else(|| EliminateError::MissingSeat(inv.clone()))?;
    if seat.eliminated {
        return Err(EliminateError::AlreadyEliminated);
    }

    let mut report = EliminateReport::default();
    let discard = &spec.encounter_discard_region;

    // Threat area encounter cards → encounter discard.
    let threat_id = threat_region_id(&snap, inv)
        .ok_or_else(|| EliminateError::MissingThreatRegion(inv.clone()))?;
    let threat_cards: Vec<String> = snap
        .data
        .board
        .regions
        .get(&threat_id)
        .map(|r| r.card_ids.clone())
        .unwrap_or_default();
    for cid in threat_cards {
        if !is_encounterish(&snap, &cid) {
            continue;
        }
        let (next, _) = discard_to_encounter(snap, &cid, &threat_id, discard)?;
        snap = next;
        report.discarded.push(cid);
    }

    // Hand Hidden encounter → encounter discard.
    let hand_id =
        hand_region_id(&snap, inv).ok_or_else(|| EliminateError::MissingHandRegion(inv.clone()))?;
    let hand_cards: Vec<String> = snap
        .data
        .board
        .regions
        .get(&hand_id)
        .map(|r| r.card_ids.clone())
        .unwrap_or_default();
    let _ = (defs, blanks); // API kept; Hidden leave reads LeaveHand Guard, not keyword.
    for cid in hand_cards {
        if !is_hidden_encounter_in_hand(&snap, &cid) {
            continue;
        }
        let (next, _) = discard_to_encounter(snap, &cid, &hand_id, discard)?;
        snap = next;
        report.discarded.push(cid);
    }

    // Mark eliminated (Seat write — thin; no separate Intent yet).
    if let Some(seat) = snap.data.seats.get_mut(inv) {
        *seat = Seat {
            actions_remaining: 0,
            eliminated: true,
            resigned: seat.resigned,
        };
    }
    report.eliminated = true;

    // Optional investigator leave-play.
    if let (Some(from), Some(out)) = (
        spec.investigator_from_region.as_deref(),
        spec.investigator_out_region.as_deref(),
    ) {
        let (next, leave) = zone::zone_move(snap, inv, from, out, Some(out)).map_err(EliminateError::Zone)?;
        snap = next;
        report.investigator_left = true;
        report.leave = Some(leave);
    }

    Ok((snap, report))
}

/// Apply post-eliminate Lead reselect + default resolution (shared with defeat).
pub fn after_eliminate_hooks(
    snap: &mut Snapshot,
    rt: Option<&mut SeqRuntime>,
    eliminated_id: &str,
) -> Result<(Option<LeadReport>, Option<EnterResolutionReport>), EliminateError> {
    let seed = lead::seed_for_elimination(snap, eliminated_id);
    let lead_rep = lead::maybe_reselect_lead_after_elimination(snap, seed)
        .map_err(EliminateError::Lead)?;
    let end = scenario::maybe_enter_default_resolution(snap, rt).map_err(EliminateError::Scenario)?;
    Ok((lead_rep, end))
}

/// Nest `seq.investigator.eliminate` then run cleanup body.
///
/// When Lead is out and survivors remain → random Lead reselect.
/// When the last investigator is eliminated → nests default
/// [`scenario::ENTER_RESOLUTION_FLOW`] (NO_RESOLUTION).
pub fn eliminate(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    spec: &EliminateSpec,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<EliminateReport, EliminateError> {
    let spec = spec.clone();
    let defs = defs.clone();
    let blanks_owned = blanks.cloned();
    let nested = rt.nest(
        snap,
        Trigger::new("seq.investigator.eliminate"),
        RunOpts::default(),
        |snap, _rt| {
            match eliminate_body(
                snap.clone(),
                &spec,
                &defs,
                blanks_owned.as_ref(),
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep)
                }
                Err(e) => Err(SeqError::Halt(format!("eliminate:{e:?}"))),
            }
        },
    );
    let mut rep = match nested {
        Ok(rep) => rep,
        Err(SeqError::Cancelled) => return Ok(EliminateReport::default()),
        Err(e) => return Err(EliminateError::Seq(e)),
    };
    if rep.eliminated {
        let (lead_rep, end) = after_eliminate_hooks(snap, Some(rt), &spec.investigator_id)?;
        rep.lead_reselect = lead_rep;
        rep.default_resolution = end;
    }
    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::{DefinitionTable, PrintedProfile};
    use crate::intent::{commit, engagement_relation, Intent};
    use crate::restriction::mount_hidden_keyword;
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::{BTreeMap, BTreeSet};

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

    fn elim_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("inv1".into(), card("inv1", CardType::Investigator, "P1"));
        cards.insert("E1".into(), card("E1", CardType::Enemy, "encounter"));
        cards.insert("H1".into(), card("H1", CardType::Treachery, "encounter"));
        cards.insert(
            "P1_asset".into(),
            card("P1_asset", CardType::Asset, "P1"),
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "threat".into(),
            Region {
                id: "threat".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["E1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["H1".into(), "P1_asset".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "play".into(),
            Region {
                id: "play".into(),
                place: "play_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["inv1".into()],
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
        regions.insert(
            "out".into(),
            Region {
                id: "out".into(),
                place: "out_of_play".into(),
                host_card_id: "scenario".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        let rel = engagement_relation("eng1", "E1", "E1", "inv1");
        commit(snap, &[Intent::FactInsert { relation: rel }])
            .unwrap()
            .0
    }

    fn hidden_defs() -> DefinitionTable {
        let mut defs = DefinitionTable::default();
        let mut keywords = BTreeSet::new();
        keywords.insert("hidden".into());
        defs.insert(
            "H1",
            PrintedProfile {
                keywords,
                ..PrintedProfile::default()
            },
        );
        defs
    }

    #[test]
    fn eliminate_discards_threat_and_hidden_hand() {
        let mut snap = elim_snap();
        assert!(snap.is_engaged_with("E1", "inv1"));
        let mut rt = SeqRuntime::new();
        let defs = hidden_defs();
        // Keyword mount → Divert; elimination reads Divert (not keyword string).
        snap = mount_hidden_keyword(snap, &defs, None, "H1").unwrap();
        let rep = eliminate(
            &mut snap,
            &mut rt,
            &EliminateSpec {
                investigator_id: "inv1".into(),
                encounter_discard_region: "edisc".into(),
                investigator_from_region: Some("play".into()),
                investigator_out_region: Some("out".into()),
            },
            &defs,
            None,
        )
        .unwrap();
        assert!(rep.eliminated);
        assert!(rep.discarded.contains(&"E1".into()));
        assert!(rep.discarded.contains(&"H1".into()));
        assert!(!rep.discarded.contains(&"P1_asset".into())); // player asset stays in hand
        assert!(snap.data.seats["inv1"].eliminated);
        assert!(!snap.is_engaged_with("E1", "inv1"));
        assert!(snap
            .data
            .board
            .regions
            .get("edisc")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(snap
            .data
            .board
            .regions
            .get("edisc")
            .unwrap()
            .card_ids
            .contains(&"H1".into()));
        assert!(rep.investigator_left);
        assert!(snap
            .data
            .board
            .regions
            .get("out")
            .unwrap()
            .card_ids
            .contains(&"inv1".into()));
        // Sole investigator → default NO_RESOLUTION (#15).
        assert!(rep.default_resolution.as_ref().is_some_and(|r| r.entered));
        assert_eq!(
            crate::scenario::current_resolution(&snap),
            Some(crate::scenario::ResolutionId::NoResolution)
        );
        assert!(rt.stack.is_empty());
    }

    #[test]
    fn already_eliminated_errors() {
        let mut snap = elim_snap();
        snap.data.seats.get_mut("inv1").unwrap().eliminated = true;
        let mut rt = SeqRuntime::new();
        let err = eliminate(
            &mut snap,
            &mut rt,
            &EliminateSpec {
                investigator_id: "inv1".into(),
                encounter_discard_region: "edisc".into(),
                investigator_from_region: None,
                investigator_out_region: None,
            },
            &DefinitionTable::default(),
            None,
        );
        assert!(matches!(err, Err(EliminateError::Seq(_))));
    }
}
