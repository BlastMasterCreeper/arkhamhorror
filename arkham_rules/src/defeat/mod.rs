//! Defeat kernel — multi-entry, typed aftermath (23 #3 / #13).
//!
//! Like auto-engage: **many entry sources**, **one shared aftermath dispatcher**.
//! Do **not** hang Victory/Vengeance routing on a single damage-only call path.
//!
//! ## Entries (all call [`aftermath_after_defeat`])
//! 1. [`check_threshold`] — damage/horror **writes** push over effective health/sanity
//! 2. [`recheck_after_stat_change`] — after health/sanity **FoldStat / stat change**, re-run (1)
//! 3. [`defeat_by_effect`] — card-text defeat (no threshold)
//!
//! `damage_cap` therefore has **two** threshold-crossing paths: (1) damage rises,
//! (2) effective health falls. "You defeat" attribution (`cause_source`) follows the
//! card that caused **this** crossing — the damage-writer vs the health-changer —
//! not merely the last damage ever dealt.
//!
//! Callers often only have a **seed** (Registration/Policy id, nested ability ref,
//! FoldStat `source_card_id`). Final frame `cause_source` must be
//! [`resolve_cause_source`] over the **provenance chain**, not a one-layer lookup.
//!
//! ## Typed aftermath (by `CardType`)
//! | Subject | Path |
//! |---|---|
//! | Enemy / Asset (etc.) | [`crate::zone::leave_play_routed`] — Victory/Vengeance → display; else owner/encounter discard / REMOVED |
//! | Investigator | [`crate::eliminate::eliminate_body`] — nest淘汰清理 |

use crate::characteristic::{BlankTable, DefinitionTable};
use crate::eliminate::{eliminate_body, EliminateError, EliminateReport, EliminateSpec};
use crate::query::{fold_stat_policies, fold_stat_source_cards, query_stat_for_subject};
use crate::world::{CardType, Snapshot};
use crate::zone::{leave_play_routed, LeaveDestKind, LeaveRoutes, ZoneError};

/// FoldStat keys for remaining health / sanity (printed ± modifiers).
pub const STAT_HEALTH: &str = "health";
pub const STAT_SANITY: &str = "sanity";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefeatCause {
    /// Standing check: damage ≥ health.
    DamageCap,
    /// Standing check: horror ≥ sanity.
    HorrorCap,
    /// Card-text / ability defeat (ignores tokens).
    Effect,
}

/// What happened after defeat succeeded (typed by subject).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefeatAftermath {
    /// Enemy / asset / other card leave-play via [`leave_play_routed`].
    LeftPlay(LeaveDestKind),
    /// Investigator → elimination cleanup.
    Eliminated { discarded: Vec<String> },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefeatReport {
    pub defeated: bool,
    pub cause: Option<DefeatCause>,
    pub aftermath: Option<DefeatAftermath>,
}

impl DefeatReport {
    pub fn leave_kind(&self) -> Option<LeaveDestKind> {
        match &self.aftermath {
            Some(DefeatAftermath::LeftPlay(k)) => Some(*k),
            _ => None,
        }
    }

    pub fn eliminated(&self) -> bool {
        matches!(self.aftermath, Some(DefeatAftermath::Eliminated { .. }))
    }
}

/// Extra params when subject may be an investigator (淘汰).
#[derive(Clone, Debug, Default)]
pub struct InvestigatorDefeatSpec {
    /// Move investigator card out of play (optional; Seat.eliminated always set).
    pub from_region: Option<String>,
    pub out_region: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefeatError {
    MissingRegion(String),
    MissingCard(String),
    MissingDefinition(String),
    Zone(ZoneError),
    Eliminate(EliminateError),
    Commit(crate::intent::CommitError),
}

fn map_zone(e: ZoneError) -> DefeatError {
    match e {
        ZoneError::Commit(c) => DefeatError::Commit(c),
        other => DefeatError::Zone(other),
    }
}

/// Effective health = printed ± subject-scoped FoldStat `health`.
pub fn effective_health(snap: &Snapshot, card_id: &str, printed: i32) -> i32 {
    query_stat_for_subject(&snap.data, printed, STAT_HEALTH, card_id)
}

/// Effective sanity = printed ± subject-scoped FoldStat `sanity`.
pub fn effective_sanity(snap: &Snapshot, card_id: &str, printed: i32) -> i32 {
    query_stat_for_subject(&snap.data, printed, STAT_SANITY, card_id)
}

/// Which cap (if any) is currently met for `subject_id`.
pub fn threshold_cause(
    snap: &Snapshot,
    subject_id: &str,
    health: i32,
    sanity: i32,
) -> Option<DefeatCause> {
    let dmg = snap.token_on_card(subject_id, "damage");
    let hor = snap.token_on_card(subject_id, "horror");
    if health > 0 && dmg >= health {
        Some(DefeatCause::DamageCap)
    } else if sanity > 0 && hor >= sanity {
        Some(DefeatCause::HorrorCap)
    } else {
        None
    }
}

fn is_investigator(snap: &Snapshot, subject_id: &str) -> bool {
    snap.data
        .board
        .cards
        .get(subject_id)
        .map(|c| c.card_type == CardType::Investigator)
        .unwrap_or(false)
}

/// Shared aftermath after defeat succeeds — typed by subject.
///
/// - Investigator → [`eliminate_body`]（淘汰）
/// - Else → [`leave_play_routed`]（Victory/Vengeance / discard / REMOVED）
pub fn aftermath_after_defeat(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    subject_id: &str,
    from_region: &str,
    routes: &LeaveRoutes,
    inv: Option<&InvestigatorDefeatSpec>,
) -> Result<(Snapshot, DefeatAftermath), DefeatError> {
    if !snap.data.board.cards.contains_key(subject_id) {
        return Err(DefeatError::MissingCard(subject_id.into()));
    }
    if is_investigator(&snap, subject_id) {
        let inv_spec = inv.cloned().unwrap_or_default();
        let spec = EliminateSpec {
            investigator_id: subject_id.into(),
            encounter_discard_region: routes.encounter_discard.clone(),
            investigator_from_region: inv_spec
                .from_region
                .or_else(|| Some(from_region.into())),
            investigator_out_region: inv_spec.out_region,
        };
        let (mut snap, elim): (Snapshot, EliminateReport) =
            eliminate_body(snap, &spec, defs, blanks).map_err(DefeatError::Eliminate)?;
        // 23 #14 Lead reselect (if survivors) then #15 default NO_RESOLUTION when empty.
        let _ = crate::eliminate::after_eliminate_hooks(&mut snap, None, subject_id)
            .map_err(DefeatError::Eliminate)?;
        return Ok((
            snap,
            DefeatAftermath::Eliminated {
                discarded: elim.discarded,
            },
        ));
    }
    if snap.data.board.regions.get(from_region).is_none() {
        return Err(DefeatError::MissingRegion(from_region.into()));
    }
    let (snap, _, kind) =
        leave_play_routed(snap, defs, blanks, subject_id, from_region, routes, None)
            .map_err(map_zone)?;
    Ok((snap, DefeatAftermath::LeftPlay(kind)))
}

/// Entry 1 — standing threshold check (caller supplies **effective** health/sanity).
pub fn check_threshold(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    subject_id: &str,
    from_region: &str,
    routes: &LeaveRoutes,
    health: i32,
    sanity: i32,
    inv: Option<&InvestigatorDefeatSpec>,
) -> Result<(Snapshot, DefeatReport), DefeatError> {
    let Some(cause) = threshold_cause(&snap, subject_id, health, sanity) else {
        return Ok((
            snap,
            DefeatReport {
                defeated: false,
                cause: None,
                aftermath: None,
            },
        ));
    };
    let (snap, aftermath) =
        aftermath_after_defeat(snap, defs, blanks, subject_id, from_region, routes, inv)?;
    Ok((
        snap,
        DefeatReport {
            defeated: true,
            cause: Some(cause),
            aftermath: Some(aftermath),
        },
    ))
}

/// Entry 2 — after health/sanity modifiers change: fold printed caps, then same aftermath.
///
/// Callers that stamp a defeat frame / TC for "you defeat" must set
/// `cause_source` to the **health-modifier payload source card**
/// ([`InfoShell::source_card_id`](crate::world::InfoShell::source_card_id) of the
/// FoldStat / the card that applied the instantaneous health change) and
/// `cap_trigger=health_change` (or `sanity_change`) — **not** the earlier
/// damage-writing card. See [`cause_source_for_health_recheck`].
pub fn recheck_after_stat_change(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    subject_id: &str,
    from_region: &str,
    routes: &LeaveRoutes,
    inv: Option<&InvestigatorDefeatSpec>,
) -> Result<(Snapshot, DefeatReport), DefeatError> {
    let def_id = snap
        .data
        .board
        .cards
        .get(subject_id)
        .map(|c| c.definition_id.clone())
        .ok_or_else(|| DefeatError::MissingCard(subject_id.into()))?;
    let profile = defs
        .get(&def_id)
        .ok_or_else(|| DefeatError::MissingDefinition(def_id.clone()))?;
    let health = effective_health(&snap, subject_id, profile.health);
    let sanity = effective_sanity(&snap, subject_id, profile.sanity);
    check_threshold(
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
}

/// Prefer last (policy-id order) FoldStat `health` **seed** (`source_card_id`)
/// bound to `subject_id`.
///
/// This is a **seed**, not the final defeat-frame attribution guarantee: run
/// [`resolve_cause_source`] before stamping `cause_source` (`cap_trigger=health_change`).
pub fn cause_source_for_health_recheck(snap: &Snapshot, subject_id: &str) -> Option<String> {
    fold_stat_source_cards(&snap.data, subject_id, STAT_HEALTH)
        .into_iter()
        .next_back()
}

/// Prefer last FoldStat `sanity` seed (horror_cap via sanity_change); then resolve.
pub fn cause_source_for_sanity_recheck(snap: &Snapshot, subject_id: &str) -> Option<String> {
    fold_stat_source_cards(&snap.data, subject_id, STAT_SANITY)
        .into_iter()
        .next_back()
}

/// Health-recheck: last FoldStat policy id → provenance walk → terminal cause_source.
pub fn resolved_cause_source_for_health_recheck(
    snap: &Snapshot,
    subject_id: &str,
) -> Option<CauseSourceHit> {
    let (policy_id, _) = fold_stat_policies(&snap.data, subject_id, STAT_HEALTH)
        .into_iter()
        .next_back()?;
    resolve_cause_source(snap, CauseSeed::Registration(policy_id))
}

/// Sanity-recheck: last FoldStat policy → terminal cause_source.
pub fn resolved_cause_source_for_sanity_recheck(
    snap: &Snapshot,
    subject_id: &str,
) -> Option<CauseSourceHit> {
    let (policy_id, _) = fold_stat_policies(&snap.data, subject_id, STAT_SANITY)
        .into_iter()
        .next_back()?;
    resolve_cause_source(snap, CauseSeed::Registration(policy_id))
}

/// Hop cap for provenance-chain walks (cycle / proxy depth).
pub const MAX_CAUSE_SOURCE_HOPS: usize = 8;

/// Seed for "you defeat" attribution before multi-hop resolve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CauseSeed {
    /// Already a card or investigator id string (still classified).
    Id(String),
    /// Registration / Policy id → hop via [`InfoShell::source_card_id`].
    Registration(String),
    /// Ability unit provenance (prefer `instance_id`).
    AbilityUnit {
        flow_id: String,
        definition_id: String,
        ability_id: String,
        instance_id: String,
    },
    /// Loose frame / deal params.
    FrameHint {
        cause_source: String,
        card_id: String,
        source_ability_id: String,
        controller_id: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CauseSourceKind {
    Card,
    Investigator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CauseSourceHop {
    pub seed: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CauseSourceHit {
    pub id: String,
    pub kind: CauseSourceKind,
    pub hops: Vec<CauseSourceHop>,
    pub truncated: bool,
}

/// Walk provenance until a terminal **card** or **investigator**.
///
/// One-layer `source_card_id` / deal `card_id` is insufficient when the seed is a
/// Registration, nested ability, or proxy — query the chain (design §5).
pub fn resolve_cause_source(snap: &Snapshot, seed: CauseSeed) -> Option<CauseSourceHit> {
    let mut hops = Vec::new();
    let mut seen = std::collections::BTreeSet::<String>::new();
    let mut cur = seed;
    let mut truncated = false;

    for _ in 0..MAX_CAUSE_SOURCE_HOPS {
        let key = cause_seed_key(&cur);
        if key.is_empty() {
            return None;
        }
        if !seen.insert(key.clone()) {
            truncated = true;
            break;
        }
        hops.push(CauseSourceHop { seed: key });

        match classify_cause_seed(snap, &cur) {
            CauseClass::Terminal { id, kind } => {
                return Some(CauseSourceHit {
                    id,
                    kind,
                    hops,
                    truncated,
                });
            }
            CauseClass::Continue(next) => {
                cur = next;
            }
            CauseClass::Fail => return None,
        }
    }
    let _ = (truncated, hops);
    None
}

fn cause_seed_key(seed: &CauseSeed) -> String {
    match seed {
        CauseSeed::Id(id) => id.clone(),
        CauseSeed::Registration(id) => format!("reg:{id}"),
        CauseSeed::AbilityUnit {
            instance_id,
            ability_id,
            definition_id,
            ..
        } => {
            if !instance_id.is_empty() {
                format!("ability:{instance_id}")
            } else if !ability_id.is_empty() {
                format!("ability_id:{ability_id}")
            } else {
                format!("def:{definition_id}")
            }
        }
        CauseSeed::FrameHint {
            cause_source,
            card_id,
            source_ability_id,
            controller_id,
        } => {
            if !cause_source.is_empty() {
                format!("hint:{cause_source}")
            } else if !card_id.is_empty() {
                format!("hint:{card_id}")
            } else if !source_ability_id.is_empty() {
                format!("hint_ab:{source_ability_id}")
            } else {
                format!("hint_ctrl:{controller_id}")
            }
        }
    }
}

enum CauseClass {
    Terminal {
        id: String,
        kind: CauseSourceKind,
    },
    Continue(CauseSeed),
    Fail,
}

fn classify_cause_seed(snap: &Snapshot, seed: &CauseSeed) -> CauseClass {
    match seed {
        CauseSeed::Id(id) if id.is_empty() => CauseClass::Fail,
        CauseSeed::Id(id) => classify_id(snap, id),
        CauseSeed::Registration(reg_id) => {
            if let Some(pol) = snap.data.constraints.policies.get(reg_id) {
                let src = pol.shell.source_card_id.clone();
                if src.is_empty() {
                    CauseClass::Fail
                } else {
                    CauseClass::Continue(CauseSeed::Id(src))
                }
            } else {
                CauseClass::Fail
            }
        }
        CauseSeed::AbilityUnit { instance_id, .. } => {
            if instance_id.is_empty() {
                // P1: definition_id → in-play instance under controller.
                CauseClass::Fail
            } else {
                CauseClass::Continue(CauseSeed::Id(instance_id.clone()))
            }
        }
        CauseSeed::FrameHint {
            cause_source,
            card_id,
            source_ability_id,
            controller_id,
        } => {
            if !cause_source.is_empty() {
                CauseClass::Continue(CauseSeed::Id(cause_source.clone()))
            } else if !card_id.is_empty() {
                CauseClass::Continue(CauseSeed::Id(card_id.clone()))
            } else if !source_ability_id.is_empty() {
                CauseClass::Continue(CauseSeed::AbilityUnit {
                    flow_id: String::new(),
                    definition_id: String::new(),
                    ability_id: source_ability_id.clone(),
                    instance_id: String::new(),
                })
            } else if !controller_id.is_empty() && is_investigator(snap, controller_id) {
                CauseClass::Terminal {
                    id: controller_id.clone(),
                    kind: CauseSourceKind::Investigator,
                }
            } else {
                CauseClass::Fail
            }
        }
    }
}

fn classify_id(snap: &Snapshot, id: &str) -> CauseClass {
    if is_investigator(snap, id) {
        return CauseClass::Terminal {
            id: id.into(),
            kind: CauseSourceKind::Investigator,
        };
    }
    if snap.data.board.cards.contains_key(id) {
        return CauseClass::Terminal {
            id: id.into(),
            kind: CauseSourceKind::Card,
        };
    }
    if snap.data.constraints.policies.contains_key(id) {
        return CauseClass::Continue(CauseSeed::Registration(id.into()));
    }
    // Unknown id: treat as card terminal (caller stamped a card not yet on board).
    CauseClass::Terminal {
        id: id.into(),
        kind: CauseSourceKind::Card,
    }
}

/// Entry 3 — card-text defeat: no token threshold; always shared typed aftermath.
pub fn defeat_by_effect(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    subject_id: &str,
    from_region: &str,
    routes: &LeaveRoutes,
    inv: Option<&InvestigatorDefeatSpec>,
) -> Result<(Snapshot, DefeatReport), DefeatError> {
    let (snap, aftermath) =
        aftermath_after_defeat(snap, defs, blanks, subject_id, from_region, routes, inv)?;
    Ok((
        snap,
        DefeatReport {
            defeated: true,
            cause: Some(DefeatCause::Effect),
            aftermath: Some(aftermath),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::query::fold_stat_policy;
    use crate::world::{Board, Card, Face, ModifierPayload, Region, Seat, Subject};
    use std::collections::BTreeMap;

    fn routes() -> LeaveRoutes {
        LeaveRoutes {
            owner_discard: "odisc".into(),
            encounter_discard: "edisc".into(),
            victory_display: "victory".into(),
            removed: "removed".into(),
        }
    }

    fn base_regions() -> BTreeMap<String, Region> {
        let mut regions = BTreeMap::new();
        regions.insert(
            "edisc".into(),
            Region {
                id: "edisc".into(),
                place: "discard".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "victory".into(),
            Region {
                id: "victory".into(),
                place: "victory_display".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "removed".into(),
            Region {
                id: "removed".into(),
                place: "removed".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "odisc".into(),
            Region {
                id: "odisc".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        regions
    }

    fn enemy_board(victory: i32, health: i32) -> (Snapshot, DefinitionTable) {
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
        let mut regions = base_regions();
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
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                victory,
                health,
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    fn asset_board(owned: bool, victory: i32, health: i32) -> (Snapshot, DefinitionTable) {
        let mut cards = BTreeMap::new();
        cards.insert(
            "A1".into(),
            Card {
                id: "A1".into(),
                definition_id: "A1".into(),
                card_type: CardType::Asset,
                owner_id: if owned { "P1".into() } else { String::new() },
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        let mut regions = base_regions();
        regions.insert(
            "play".into(),
            Region {
                id: "play".into(),
                place: "play_area".into(),
                host_player_id: "P1".into(),
                card_ids: vec!["A1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "tok".into(),
            Region {
                id: "tok".into(),
                place: "tokens".into(),
                host_card_id: "A1".into(),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        let mut defs = DefinitionTable::default();
        defs.insert(
            "A1",
            PrintedProfile {
                victory,
                health,
                card_type: Some(CardType::Asset),
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    fn investigator_board(health: i32, sanity: i32) -> (Snapshot, DefinitionTable) {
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
        let mut regions = base_regions();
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
            "threat".into(),
            Region {
                id: "threat".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "tok".into(),
            Region {
                id: "tok".into(),
                place: "tokens".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "out".into(),
            Region {
                id: "out".into(),
                place: "out_of_play".into(),
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        let mut defs = DefinitionTable::default();
        defs.insert(
            "inv1",
            PrintedProfile {
                health,
                sanity,
                card_type: Some(CardType::Investigator),
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    #[test]
    fn entry1_enemy_threshold_to_victory() {
        let (mut snap, defs) = enemy_board(2, 3);
        snap.data
            .board
            .regions
            .get_mut("tok")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 3);
        let (out, rep) =
            check_threshold(snap, &defs, None, "E1", "loc", &routes(), 3, 0, None).unwrap();
        assert!(rep.defeated);
        assert_eq!(rep.cause, Some(DefeatCause::DamageCap));
        assert_eq!(rep.leave_kind(), Some(LeaveDestKind::VictoryDisplay));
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
    fn entry2_recheck_after_health_fold_routes_victory() {
        let (mut snap, defs) = enemy_board(1, 3);
        snap.data
            .board
            .regions
            .get_mut("tok")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 2);
        assert!(threshold_cause(&snap, "E1", 3, 0).is_none());
        let mut pol = fold_stat_policy(
            "hp_minus1",
            "debuff",
            ModifierPayload {
                stat: STAT_HEALTH.into(),
                op: "add".into(),
                value: -1,
                ..ModifierPayload::default()
            },
        );
        pol.shell.subject = Subject::Bound {
            card_id: "E1".into(),
        };
        snap.data
            .constraints
            .policies
            .insert(pol.shell.id.clone(), pol);

        assert_eq!(
            cause_source_for_health_recheck(&snap, "E1").as_deref(),
            Some("debuff"),
            "health-modifier payload source_card_id is seed"
        );

        let hit = resolve_cause_source(&snap, CauseSeed::Registration("hp_minus1".into()))
            .expect("policy → source_card_id");
        assert_eq!(hit.id, "debuff");
        assert_eq!(hit.kind, CauseSourceKind::Card);
        assert!(hit.hops.len() >= 2, "registration hop then card terminal");

        let resolved = resolved_cause_source_for_health_recheck(&snap, "E1")
            .expect("policy walk from health recheck");
        assert_eq!(resolved.id, "debuff");
        assert_eq!(resolved.kind, CauseSourceKind::Card);

        let (out, rep) =
            recheck_after_stat_change(snap, &defs, None, "E1", "loc", &routes(), None).unwrap();
        assert!(rep.defeated);
        assert_eq!(rep.cause, Some(DefeatCause::DamageCap));
        assert_eq!(rep.leave_kind(), Some(LeaveDestKind::VictoryDisplay));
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
    fn resolve_cause_source_ability_unit_to_instance() {
        let (snap, _defs) = enemy_board(2, 3);
        let hit = resolve_cause_source(
            &snap,
            CauseSeed::AbilityUnit {
                flow_id: "seq.effect.deal".into(),
                definition_id: "01020".into(),
                ability_id: "fight".into(),
                instance_id: "E1".into(),
            },
        )
        .expect("instance_id terminal");
        assert_eq!(hit.id, "E1");
        assert_eq!(hit.kind, CauseSourceKind::Card);
    }

    #[test]
    fn resolve_cause_source_investigator_terminal() {
        let (snap, _defs) = investigator_board(7, 7);
        let hit = resolve_cause_source(&snap, CauseSeed::Id("inv1".into())).expect("inv");
        assert_eq!(hit.id, "inv1");
        assert_eq!(hit.kind, CauseSourceKind::Investigator);
    }

    #[test]
    fn resolve_cause_source_frame_hint_to_card() {
        let (snap, _defs) = enemy_board(2, 3);
        let hit = resolve_cause_source(
            &snap,
            CauseSeed::FrameHint {
                cause_source: String::new(),
                card_id: "E1".into(),
                source_ability_id: String::new(),
                controller_id: String::new(),
            },
        )
        .expect("hint card_id");
        assert_eq!(hit.id, "E1");
        assert_eq!(hit.kind, CauseSourceKind::Card);
    }

    #[test]
    fn resolve_cause_source_cycle_truncates() {
        let (mut snap, _defs) = enemy_board(2, 3);
        // Two policies that point at each other as source_card_id masquerading as reg ids.
        let mut a = fold_stat_policy(
            "pol_a",
            "pol_b",
            ModifierPayload {
                stat: STAT_HEALTH.into(),
                op: "add".into(),
                value: -1,
                ..ModifierPayload::default()
            },
        );
        a.shell.subject = Subject::Bound {
            card_id: "E1".into(),
        };
        let mut b = fold_stat_policy(
            "pol_b",
            "pol_a",
            ModifierPayload {
                stat: STAT_HEALTH.into(),
                op: "add".into(),
                value: -1,
                ..ModifierPayload::default()
            },
        );
        b.shell.subject = Subject::Bound {
            card_id: "E1".into(),
        };
        snap.data
            .constraints
            .policies
            .insert(a.shell.id.clone(), a);
        snap.data
            .constraints
            .policies
            .insert(b.shell.id.clone(), b);
        assert!(
            resolve_cause_source(&snap, CauseSeed::Registration("pol_a".into())).is_none(),
            "cycle must not invent a terminal"
        );
    }

    #[test]
    fn entry3_effect_enemy_ignores_tokens_to_victory() {
        let (snap, defs) = enemy_board(2, 5);
        let (out, rep) =
            defeat_by_effect(snap, &defs, None, "E1", "loc", &routes(), None).unwrap();
        assert!(rep.defeated);
        assert_eq!(rep.cause, Some(DefeatCause::Effect));
        assert_eq!(rep.leave_kind(), Some(LeaveDestKind::VictoryDisplay));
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
    fn typed_owned_asset_effect_to_owner_discard() {
        let (snap, defs) = asset_board(true, 0, 2);
        let (out, rep) =
            defeat_by_effect(snap, &defs, None, "A1", "play", &routes(), None).unwrap();
        assert!(rep.defeated);
        assert_eq!(rep.leave_kind(), Some(LeaveDestKind::OwnerDiscard));
        assert!(out
            .data
            .board
            .regions
            .get("odisc")
            .unwrap()
            .card_ids
            .contains(&"A1".into()));
    }

    #[test]
    fn typed_unowned_story_asset_effect_to_removed() {
        let (snap, defs) = asset_board(false, 0, 2);
        let (out, rep) =
            defeat_by_effect(snap, &defs, None, "A1", "play", &routes(), None).unwrap();
        assert_eq!(rep.leave_kind(), Some(LeaveDestKind::Removed));
        assert!(out
            .data
            .board
            .regions
            .get("removed")
            .unwrap()
            .card_ids
            .contains(&"A1".into()));
    }

    #[test]
    fn typed_asset_threshold_with_victory_to_display() {
        let (mut snap, defs) = asset_board(true, 1, 2);
        snap.data
            .board
            .regions
            .get_mut("tok")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 2);
        let (out, rep) =
            check_threshold(snap, &defs, None, "A1", "play", &routes(), 2, 0, None).unwrap();
        assert!(rep.defeated);
        assert_eq!(rep.leave_kind(), Some(LeaveDestKind::VictoryDisplay));
        assert!(out
            .data
            .board
            .regions
            .get("victory")
            .unwrap()
            .card_ids
            .contains(&"A1".into()));
    }

    #[test]
    fn typed_last_investigator_defeat_enters_default_resolution() {
        let (snap, defs) = investigator_board(5, 5);
        // Sole seat — defeating them empties the table → default NO_RESOLUTION.
        let inv = InvestigatorDefeatSpec {
            from_region: Some("play".into()),
            out_region: Some("out".into()),
        };
        let (out, rep) =
            defeat_by_effect(snap, &defs, None, "inv1", "play", &routes(), Some(&inv)).unwrap();
        assert!(rep.eliminated());
        assert!(crate::scenario::has_entered_resolution(&out));
        assert_eq!(
            crate::scenario::current_resolution(&out),
            Some(crate::scenario::ResolutionId::NoResolution)
        );
        assert_eq!(
            out.run.framework.step,
            crate::scenario::SCENARIO_RESOLUTION_STEP
        );
    }

    #[test]
    fn typed_investigator_threshold_eliminates() {
        let (mut snap, defs) = investigator_board(2, 0);
        snap.data
            .board
            .regions
            .get_mut("tok")
            .unwrap()
            .token_stacks
            .insert("damage".into(), 2);
        let inv = InvestigatorDefeatSpec {
            from_region: Some("play".into()),
            out_region: Some("out".into()),
        };
        let (out, rep) = check_threshold(
            snap,
            &defs,
            None,
            "inv1",
            "play",
            &routes(),
            2,
            0,
            Some(&inv),
        )
        .unwrap();
        assert!(rep.defeated);
        assert!(rep.eliminated());
        assert!(out.data.seats.get("inv1").unwrap().eliminated);
        assert!(out
            .data
            .board
            .regions
            .get("out")
            .unwrap()
            .card_ids
            .contains(&"inv1".into()));
    }

    #[test]
    fn typed_investigator_effect_eliminates_without_tokens() {
        let (snap, defs) = investigator_board(5, 5);
        let inv = InvestigatorDefeatSpec {
            from_region: Some("play".into()),
            out_region: Some("out".into()),
        };
        let (out, rep) =
            defeat_by_effect(snap, &defs, None, "inv1", "play", &routes(), Some(&inv)).unwrap();
        assert_eq!(rep.cause, Some(DefeatCause::Effect));
        assert!(rep.eliminated());
        assert!(out.data.seats.get("inv1").unwrap().eliminated);
    }
}
