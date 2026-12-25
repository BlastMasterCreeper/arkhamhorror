//! Generalized zone move + leave-play simultaneous cleanup (design/23).
//!
//! Timing = 场上→场外区划移动 (`seq.zone.move`). Condition = LEAVE_PLAY
//! (was in-play ∧ now out). Consequences (token→pool, discard attachments,
//! lasting expiry) share a **simultaneous** Intent package with the move —
//! not inline then, not a separate "leave is a timing" listener.
//!
//! Defeat leave **destination** (23 #13): printed Victory X / Vengeance X
//! points → victory display; otherwise owner discard / encounter discard /
//! REMOVED for unowned story assets. (Scores are not keywords.)

use crate::characteristic::{
    routes_to_victory_display, BlankTable, DefinitionTable,
};
use crate::intent::{commit, Intent};
use crate::restriction::{
    forbids_leave_hand, forbids_leave_play, unique_title_collision_discard_intents,
};
use crate::world::{CardType, Snapshot, TOKEN_SUPPLY};

/// Category literals. Not zone names and not `move_card` destinations.
pub const ZONE_CLASS_IN_PLAY: &str = "in_play";
pub const ZONE_CLASS_OUT_OF_PLAY: &str = "out_of_play";

/// True when `name` is a play-class literal rather than a specific zone.
pub fn is_zone_class_name(name: &str) -> bool {
    matches!(name, ZONE_CLASS_IN_PLAY | ZONE_CLASS_OUT_OF_PLAY)
}

/// Class of a specific zone. `in_play` / `out_of_play` are not zones.
///
/// Schema §4.0 lists `play` · `play_area` · threat. Kernel also keeps locations
/// (`on`), attachments, and current act/agenda as in-play so existing boards stay valid.
pub fn zone_class(place: &str) -> Option<&'static str> {
    if is_zone_class_name(place) {
        return None;
    }
    if place_is_in_play(place) {
        Some(ZONE_CLASS_IN_PLAY)
    } else {
        Some(ZONE_CLASS_OUT_OF_PLAY)
    }
}

/// Places that count as in-play (Grimoire; ATTACHED included for cascade).
pub fn place_is_in_play(place: &str) -> bool {
    matches!(
        place,
        "play" | "play_area" | "threat_area" | "attached" | "on" | "current_agenda" | "current_act"
    )
}

/// Caller-owned leave destinations (23 #13 · design/22).
#[derive(Clone, Debug)]
pub struct LeaveRoutes {
    pub owner_discard: String,
    pub encounter_discard: String,
    pub victory_display: String,
    pub removed: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaveDestKind {
    OwnerDiscard,
    EncounterDiscard,
    VictoryDisplay,
    Removed,
}

/// Resolve leave-play destination for a **non-investigator** card.
///
/// Investigators are **not** routed here — defeat aftermath nests
/// [`crate::eliminate::eliminate_body`] instead (`DefeatAftermath::Eliminated`).
///
/// - Printed Victory X / Vengeance X **points** > 0 → victory display
/// - Unowned story asset (`owner_id` empty, type Asset) → REMOVED
/// - Enemy with player owner (weakness) → owner discard
/// - Enemy → encounter discard
/// - Asset / else → owner discard
pub fn leave_destination(
    snap: &Snapshot,
    defs: &DefinitionTable,
    _blanks: Option<&BlankTable>,
    card_id: &str,
    routes: &LeaveRoutes,
) -> (String, LeaveDestKind) {
    let Some(card) = snap.data.board.cards.get(card_id) else {
        return (
            routes.encounter_discard.clone(),
            LeaveDestKind::EncounterDiscard,
        );
    };
    if routes_to_victory_display(defs, &card.definition_id) {
        return (
            routes.victory_display.clone(),
            LeaveDestKind::VictoryDisplay,
        );
    }
    match card.card_type {
        CardType::Enemy => {
            if !card.owner_id.is_empty() && card.owner_id != "encounter" {
                (
                    routes.owner_discard.clone(),
                    LeaveDestKind::OwnerDiscard,
                )
            } else {
                (
                    routes.encounter_discard.clone(),
                    LeaveDestKind::EncounterDiscard,
                )
            }
        }
        CardType::Asset if card.owner_id.is_empty() => {
            (routes.removed.clone(), LeaveDestKind::Removed)
        }
        _ => (routes.owner_discard.clone(), LeaveDestKind::OwnerDiscard),
    }
}

/// Leave-play via [`zone_move`] using [`leave_destination`] for `to_region`.
pub fn leave_play_routed(
    snap: Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    card_id: impl Into<String>,
    from_region: impl Into<String>,
    routes: &LeaveRoutes,
    attachment_discard: Option<&str>,
) -> Result<(Snapshot, ZoneMoveReport, LeaveDestKind), ZoneError> {
    let card_id = card_id.into();
    let from_region = from_region.into();
    let (to, kind) = leave_destination(&snap, defs, blanks, &card_id, routes);
    if !snap.data.board.regions.contains_key(&to) {
        return Err(ZoneError::MissingRegion(to));
    }
    let att_owned = attachment_discard
        .map(|s| s.to_string())
        .unwrap_or_else(|| to.clone());
    let (snap, rep) = zone_move(snap, card_id, from_region, to, Some(att_owned.as_str()))?;
    Ok((snap, rep, kind))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ZoneMoveReport {
    pub moved: bool,
    pub enter_play: bool,
    pub leave_play: bool,
    /// `move_card` origin zone (`Region.place`).
    pub origin: String,
    /// `move_card` destination zone (`Region.place`).
    pub destination: String,
    pub tokens_returned: i32,
    pub attachments_discarded: Vec<String>,
    pub lasting_removed: Vec<String>,
    /// Unique enter-collision LISTENER: other unique same title discarded simultaneously.
    pub unique_collision_discarded: Option<String>,
    pub unique_collision_discard_region: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZoneError {
    MissingCard(String),
    MissingRegion(String),
    CardNotInFrom(String),
    /// Permanent (etc.) RESTRICTION — cannot leave play.
    ForbiddenLeavePlay(String),
    /// Hidden（隐秘）RESTRICTION — cannot leave hand (except card-text unregister).
    ForbiddenLeaveHand(String),
    /// `in_play` / `out_of_play` are classes, not zone names.
    ClassNameNotZone(String),
    Commit(crate::intent::CommitError),
}

fn region_place<'a>(snap: &'a Snapshot, region_id: &str) -> Result<&'a str, ZoneError> {
    snap.data
        .board
        .regions
        .get(region_id)
        .map(|r| r.place.as_str())
        .ok_or_else(|| ZoneError::MissingRegion(region_id.into()))
}

/// Desktop markers returned to `$supply` on leave (GD ZoneMoveFlow).
fn is_pool_token(token_type: &str) -> bool {
    matches!(token_type, "damage" | "horror" | "clue" | "doom")
}

/// Uses-like stacks: clear via transfer to supply (thin; GD clears domain).
fn clear_token_stack(token_type: &str) -> bool {
    is_pool_token(token_type)
        || matches!(
            token_type,
            "ammo" | "charges" | "secrets" | "supplies" | "evidence" | "resource"
        )
}

fn attachment_ids(snap: &Snapshot, host_id: &str) -> Vec<(String, String)> {
    // (card_id, attached_region_id)
    let mut out = Vec::new();
    for (rid, region) in &snap.data.board.regions {
        if region.host_card_id == host_id && region.place == "attached" {
            for cid in &region.card_ids {
                out.push((cid.clone(), rid.clone()));
            }
        }
    }
    out.sort();
    out
}

fn lasting_ids_for_card(snap: &Snapshot, card_id: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for (id, rel) in &snap.data.facts.relations {
        if rel.shell.lifetime == "while_in_play"
            && (rel.shell.source_card_id == card_id
                || matches!(&rel.shell.subject, crate::world::Subject::Bound { card_id: c } if c == card_id))
        {
            ids.push(id.clone());
        }
    }
    for (id, pol) in &snap.data.constraints.policies {
        if pol.shell.lifetime == "while_in_play"
            && (pol.shell.source_card_id == card_id
                || matches!(&pol.shell.subject, crate::world::Subject::Bound { card_id: c } if c == card_id))
        {
            ids.push(id.clone());
        }
    }
    for (id, gain) in &snap.data.facts.gains {
        if gain.lifetime == "while_in_play" && gain.card_id == card_id {
            ids.push(id.clone());
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

/// Expire `while_in_play` lasting rows sourced/bound to `card_id`.
///
/// Used by leave-play cleanup and Act/Agenda flip (OQ-02-02): a-face
/// Restrict / Constant / Forced mounts drop when the face leaves play.
/// Does **not** remove `duration` / `until_fired` (Delayed / duration lasting).
pub fn while_in_play_expire_intents(
    snap: &Snapshot,
    card_id: &str,
) -> (Vec<Intent>, Vec<String>) {
    let mut intents = Vec::new();
    let mut removed = Vec::new();
    for id in lasting_ids_for_card(snap, card_id) {
        if snap.data.facts.gains.contains_key(&id) {
            intents.push(Intent::GainRemove { id: id.clone() });
        } else {
            intents.push(Intent::CompanionRemove { id: id.clone() });
        }
        removed.push(id);
    }
    (intents, removed)
}

fn token_return_intents(snap: &Snapshot, card_id: &str) -> (Vec<Intent>, i32) {
    let mut intents = Vec::new();
    let mut total = 0;
    let Some(tok_region) = snap.region_id_for_place(card_id, "tokens").cloned() else {
        return (intents, 0);
    };
    let Some(region) = snap.data.board.regions.get(&tok_region) else {
        return (intents, 0);
    };
    let mut stacks: Vec<(String, i32)> = region
        .token_stacks
        .iter()
        .filter(|(k, n)| **n > 0 && clear_token_stack(k))
        .map(|(k, n)| (k.clone(), *n))
        .collect();
    stacks.sort_by(|a, b| a.0.cmp(&b.0));
    for (token_type, amount) in stacks {
        total += amount;
        intents.push(Intent::TransferToken {
            token_type,
            amount,
            from_region: tok_region.clone(),
            to_region: TOKEN_SUPPLY.into(),
        });
    }
    (intents, total)
}

/// Build leave-play simultaneous cleanup intents for one card (no MoveCard).
/// `attachment_discard`: region for discarded attachments (owner discard etc.).
pub fn leave_play_cleanup_intents(
    snap: &Snapshot,
    card_id: &str,
    attachment_discard: Option<&str>,
) -> (Vec<Intent>, ZoneMoveReport) {
    let mut report = ZoneMoveReport {
        leave_play: true,
        ..ZoneMoveReport::default()
    };
    let mut intents = Vec::new();

    // Attachments leave with host (cascade nested attached) — same simultaneous package.
    if let Some(disc) = attachment_discard {
        let mut queue = attachment_ids(snap, card_id);
        let mut i = 0;
        while i < queue.len() {
            let (att_id, from_att) = queue[i].clone();
            i += 1;
            if report.attachments_discarded.iter().any(|id| id == &att_id) {
                continue;
            }
            intents.push(Intent::MoveCard {
                card_id: att_id.clone(),
                from_region: from_att,
                to_region: disc.into(),
            });
            report.attachments_discarded.push(att_id.clone());
            let (tok, n) = token_return_intents(snap, &att_id);
            intents.extend(tok);
            report.tokens_returned += n;
            let (expire, lasting) = while_in_play_expire_intents(snap, &att_id);
            intents.extend(expire);
            report.lasting_removed.extend(lasting);
            for child in attachment_ids(snap, &att_id) {
                queue.push(child);
            }
        }
    }

    let (tok, n) = token_return_intents(snap, card_id);
    intents.extend(tok);
    report.tokens_returned += n;

    let (expire, lasting) = while_in_play_expire_intents(snap, card_id);
    intents.extend(expire);
    report.lasting_removed.extend(lasting);

    (intents, report)
}

/// `seq.zone.move`: MoveCard ± enter/leave-play simultaneous cleanup.
///
/// Leave package = move ∥ token→pool ∥ discard attachments ∥ lasting expire.
/// Unique enter-collision LISTENER is **not** applied here — use
/// [`zone_move_with_unique_listeners`] when defs are available.
pub fn zone_move(
    snap: Snapshot,
    card_id: impl Into<String>,
    from_region: impl Into<String>,
    to_region: impl Into<String>,
    attachment_discard: Option<&str>,
) -> Result<(Snapshot, ZoneMoveReport), ZoneError> {
    zone_move_inner(
        snap,
        card_id,
        from_region,
        to_region,
        attachment_discard,
        None,
    )
}

/// Generalized move with Unique enter-collision **LISTENER** folded into the
/// same Simultaneous package as the enter MoveCard (prefs / 90052 / RR).
///
/// Does **not** apply player play hard-block Divert — that path limbo-diverts
/// before enter. Permanent same-title is **exempt** from LISTENER discard
/// (setup overflow resolves those conflicts).
pub fn zone_move_with_unique_listeners(
    snap: Snapshot,
    card_id: impl Into<String>,
    from_region: impl Into<String>,
    to_region: impl Into<String>,
    attachment_discard: Option<&str>,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<(Snapshot, ZoneMoveReport), ZoneError> {
    zone_move_inner(
        snap,
        card_id,
        from_region,
        to_region,
        attachment_discard,
        Some((defs, blanks)),
    )
}

fn zone_move_inner(
    snap: Snapshot,
    card_id: impl Into<String>,
    from_region: impl Into<String>,
    to_region: impl Into<String>,
    attachment_discard: Option<&str>,
    unique_defs: Option<(&DefinitionTable, Option<&BlankTable>)>,
) -> Result<(Snapshot, ZoneMoveReport), ZoneError> {
    let card_id = card_id.into();
    let from_region = from_region.into();
    let to_region = to_region.into();

    if !snap.data.board.cards.contains_key(&card_id) {
        return Err(ZoneError::MissingCard(card_id));
    }
    let from_place = region_place(&snap, &from_region)?.to_string();
    let to_place = region_place(&snap, &to_region)?.to_string();
    let from_reg = snap
        .data
        .board
        .regions
        .get(&from_region)
        .ok_or_else(|| ZoneError::MissingRegion(from_region.clone()))?;
    if !from_reg.card_ids.iter().any(|id| id == &card_id) {
        return Err(ZoneError::CardNotInFrom(card_id));
    }

    if is_zone_class_name(&from_place) {
        return Err(ZoneError::ClassNameNotZone(from_place));
    }
    if is_zone_class_name(&to_place) {
        return Err(ZoneError::ClassNameNotZone(to_place));
    }

    let was_in_play = zone_class(&from_place) == Some(ZONE_CLASS_IN_PLAY);
    let now_in_play = zone_class(&to_place) == Some(ZONE_CLASS_IN_PLAY);
    let leave = was_in_play && !now_in_play;
    let enter = !was_in_play && now_in_play;

    if leave && forbids_leave_play(&snap, &card_id) {
        return Err(ZoneError::ForbiddenLeavePlay(card_id));
    }
    let leave_hand = from_place == "hand" && to_place != "hand";
    if leave_hand && forbids_leave_hand(&snap, &card_id) {
        return Err(ZoneError::ForbiddenLeaveHand(card_id));
    }

    let mut intents = vec![Intent::MoveCard {
        card_id: card_id.clone(),
        from_region: from_region.clone(),
        to_region: to_region.clone(),
    }];
    let mut report = ZoneMoveReport {
        moved: true,
        enter_play: enter,
        leave_play: leave,
        origin: from_place.clone(),
        destination: to_place.clone(),
        ..ZoneMoveReport::default()
    };

    if leave {
        let (cleanup, clean_rep) =
            leave_play_cleanup_intents(&snap, &card_id, attachment_discard);
        intents.extend(cleanup);
        report.tokens_returned = clean_rep.tokens_returned;
        report.attachments_discarded = clean_rep.attachments_discarded;
        report.lasting_removed = clean_rep.lasting_removed;
    }

    // Unique LISTENER: enter ∥ discard other unique same title (not Divert hard-block).
    if enter {
        if let Some((defs, blanks)) = unique_defs {
            let (extra, discarded, disc_reg) =
                unique_title_collision_discard_intents(&snap, defs, blanks, &card_id).map_err(
                    |e| match e {
                        crate::restriction::RestrictionError::MissingCard(id) => {
                            ZoneError::MissingCard(id)
                        }
                        crate::restriction::RestrictionError::MissingRegion(id) => {
                            ZoneError::MissingRegion(id)
                        }
                        crate::restriction::RestrictionError::Commit(c) => ZoneError::Commit(c),
                        other => ZoneError::MissingRegion(format!("unique_collision:{other:?}")),
                    },
                )?;
            intents.extend(extra);
            report.unique_collision_discarded = discarded;
            report.unique_collision_discard_region = disc_reg;
        }
    }

    let (snap, _) = commit(snap, &intents).map_err(ZoneError::Commit)?;
    Ok((snap, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::{engagement_relation, Intent};
    use crate::world::{
        Board, Card, CardType, Face, GainedCharacteristic, InfoShell, Policy, PolicyBody,
        Region, Subject,
    };
    use crate::world::{DirectivePayload, ModifierPayload};
    use std::collections::BTreeMap;

    fn asset(id: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Asset,
            owner_id: "P1".into(),
            controller_id: "inv1".into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn leave_snap() -> Snapshot {
        let mut cards = BTreeMap::new();
        cards.insert("gun".into(), asset("gun"));
        cards.insert("scope".into(), asset("scope"));
        let mut regions = BTreeMap::new();
        regions.insert(
            "play".into(),
            Region {
                id: "play".into(),
                place: "play_area".into(),
                host_player_id: "P1".into(),
                card_ids: vec!["gun".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "att".into(),
            Region {
                id: "att".into(),
                place: "attached".into(),
                host_card_id: "gun".into(),
                card_ids: vec!["scope".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "disc".into(),
            Region {
                id: "disc".into(),
                place: "discard".into(),
                host_player_id: "P1".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "tok_gun".into(),
            Region {
                id: "tok_gun".into(),
                place: "tokens".into(),
                host_card_id: "gun".into(),
                token_stacks: BTreeMap::from([
                    ("damage".into(), 2),
                    ("ammo".into(), 3),
                ]),
                ..Region::default()
            },
        );
        regions.insert(
            "tok_scope".into(),
            Region {
                id: "tok_scope".into(),
                place: "tokens".into(),
                host_card_id: "scope".into(),
                token_stacks: BTreeMap::from([("clue".into(), 1)]),
                ..Region::default()
            },
        );
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };

        // while_in_play lasting on gun
        let pol = Policy {
            shell: InfoShell {
                id: "buff_gun".into(),
                source_card_id: "gun".into(),
                subject: Subject::Bound {
                    card_id: "gun".into(),
                },
                lifetime: "while_in_play".into(),
                bound_id: String::new(),
            },
            body: PolicyBody::FoldStat {
                fold: ModifierPayload {
                    stat: "combat".into(),
                    op: "add".into(),
                    value: 1,
                    ..ModifierPayload::default()
                },
            },
        };
        snap.data.constraints.policies.insert("buff_gun".into(), pol);
        snap.data.facts.gains.insert(
            "gain_gun".into(),
            GainedCharacteristic {
                id: "gain_gun".into(),
                card_id: "gun".into(),
                kind: "trait".into(),
                characteristic_id: "Firearm".into(),
                source_kind: "effect".into(),
                lifetime: "while_in_play".into(),
            },
        );
        snap
    }

    #[test]
    fn leave_play_simultaneous_tokens_attachments_lasting() {
        let snap = leave_snap();
        let (out, rep) = zone_move(snap, "gun", "play", "disc", Some("disc")).unwrap();
        assert!(rep.leave_play);
        assert!(rep.moved);
        assert_eq!(rep.tokens_returned, 2 + 3 + 1); // gun dmg+ammo + scope clue
        assert!(rep.attachments_discarded.iter().any(|id| id == "scope"));
        assert!(rep.lasting_removed.iter().any(|id| id == "buff_gun"));
        assert!(rep.lasting_removed.iter().any(|id| id == "gain_gun"));
        assert!(out
            .data
            .board
            .regions
            .get("disc")
            .unwrap()
            .card_ids
            .contains(&"gun".into()));
        assert!(out
            .data
            .board
            .regions
            .get("disc")
            .unwrap()
            .card_ids
            .contains(&"scope".into()));
        assert_eq!(out.token_on_card("gun", "damage"), 0);
        assert_eq!(out.token_on_card("gun", "ammo"), 0);
        assert!(!out.data.constraints.policies.contains_key("buff_gun"));
        assert!(!out.data.facts.gains.contains_key("gain_gun"));
    }

    #[test]
    fn hand_to_play_is_enter_not_leave() {
        let mut snap = leave_snap();
        // put gun in hand instead
        snap.data.board.regions.get_mut("play").unwrap().card_ids.clear();
        snap.data.board.regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_player_id: "P1".into(),
                card_ids: vec!["gun".into()],
                ..Region::default()
            },
        );
        let (out, rep) = zone_move(snap, "gun", "hand", "play", None).unwrap();
        assert!(rep.enter_play);
        assert!(!rep.leave_play);
        assert!(out.data.constraints.policies.contains_key("buff_gun")); // not cleared
    }

    #[test]
    fn enemy_leave_clears_engagement() {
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
        let rel = engagement_relation("eng1", "E1", "E1", "inv1");
        let (snap, _) = commit(snap, &[Intent::FactInsert { relation: rel }]).unwrap();
        assert!(snap.is_engaged_with("E1", "inv1"));
        let (out, rep) = zone_move(snap, "E1", "threat", "edisc", None).unwrap();
        assert!(rep.leave_play);
        assert!(!out.is_engaged_with("E1", "inv1"));
        let _ = DirectivePayload::SkipAoo {
            drawer_id: String::new(),
            drawn_card_id: String::new(),
            subject_id: String::new(),
        };
    }

    fn leave_routes() -> LeaveRoutes {
        LeaveRoutes {
            owner_discard: "odisc".into(),
            encounter_discard: "edisc".into(),
            victory_display: "victory".into(),
            removed: "removed".into(),
        }
    }

    fn routed_enemy_snap() -> Snapshot {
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
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap
    }

    #[test]
    fn leave_destination_victory_points_beats_default_discard() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};

        let snap = routed_enemy_snap();
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                victory: 2,
                ..PrintedProfile::default()
            },
        );
        let routes = leave_routes();
        let (to, kind) = leave_destination(&snap, &defs, None, "E1", &routes);
        assert_eq!(kind, LeaveDestKind::VictoryDisplay);
        assert_eq!(to, "victory");

        let (out, rep, kind) =
            leave_play_routed(snap, &defs, None, "E1", "threat", &routes, None).unwrap();
        assert!(rep.leave_play);
        assert_eq!(kind, LeaveDestKind::VictoryDisplay);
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
    fn leave_destination_vengeance_points_to_victory_display() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};

        let snap = routed_enemy_snap();
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                vengeance: 1,
                ..PrintedProfile::default()
            },
        );
        let routes = leave_routes();
        let (_, kind) = leave_destination(&snap, &defs, None, "E1", &routes);
        assert_eq!(kind, LeaveDestKind::VictoryDisplay);
    }

    #[test]
    fn leave_destination_zero_points_ignores_fake_victory_keyword() {
        use crate::characteristic::{DefinitionTable, PrintedProfile};
        use std::collections::BTreeSet;

        let snap = routed_enemy_snap();
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                // Fake keyword must not route — only printed points do.
                keywords: BTreeSet::from(["victory".into()]),
                victory: 0,
                vengeance: 0,
                ..PrintedProfile::default()
            },
        );
        let routes = leave_routes();
        let (_, kind) = leave_destination(&snap, &defs, None, "E1", &routes);
        assert_eq!(kind, LeaveDestKind::EncounterDiscard);
    }

    #[test]
    fn leave_destination_unowned_story_asset_removed() {
        use crate::characteristic::DefinitionTable;

        let mut cards = BTreeMap::new();
        cards.insert(
            "lita".into(),
            Card {
                id: "lita".into(),
                definition_id: "lita".into(),
                card_type: CardType::Asset,
                owner_id: String::new(),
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
                host_player_id: "P1".into(),
                card_ids: vec!["lita".into()],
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
                ..Region::default()
            },
        );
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
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        let defs = DefinitionTable::default();
        let routes = leave_routes();
        let (_, kind) = leave_destination(&snap, &defs, None, "lita", &routes);
        assert_eq!(kind, LeaveDestKind::Removed);
    }

    #[test]
    fn zone_of_reads_specific_place_and_zone_class_reads_category() {
        let snap = leave_snap();
        assert_eq!(snap.zone_of("gun"), Some("play_area"));
        assert_eq!(zone_class("play_area"), Some(ZONE_CLASS_IN_PLAY));
        assert_eq!(zone_class("hand"), Some(ZONE_CLASS_OUT_OF_PLAY));
        assert_eq!(zone_class("play"), Some(ZONE_CLASS_IN_PLAY));
        assert_eq!(zone_class(ZONE_CLASS_IN_PLAY), None);
        assert_eq!(zone_class(ZONE_CLASS_OUT_OF_PLAY), None);
        assert!(!place_is_in_play(ZONE_CLASS_IN_PLAY));
    }

    #[test]
    fn enter_play_filters_by_zone_class_not_class_name() {
        let mut snap = leave_snap();
        snap.data.board.regions.get_mut("play").unwrap().card_ids.clear();
        snap.data.board.regions.insert(
            "hand".into(),
            Region {
                id: "hand".into(),
                place: "hand".into(),
                host_player_id: "P1".into(),
                card_ids: vec!["gun".into()],
                ..Region::default()
            },
        );
        let (_out, rep) = zone_move(snap, "gun", "hand", "play", None).unwrap();
        assert_eq!(rep.origin, "hand");
        assert_eq!(rep.destination, "play_area");
        assert!(rep.enter_play);
        assert!(!rep.leave_play);
        assert_eq!(zone_class(&rep.origin), Some(ZONE_CLASS_OUT_OF_PLAY));
        assert_eq!(zone_class(&rep.destination), Some(ZONE_CLASS_IN_PLAY));
    }

    #[test]
    fn leave_play_filters_by_zone_class() {
        let (out, rep) = zone_move(leave_snap(), "gun", "play", "disc", None).unwrap();
        assert_eq!(rep.origin, "play_area");
        assert_eq!(rep.destination, "discard");
        assert!(rep.leave_play);
        assert!(!rep.enter_play);
        assert_eq!(zone_class(&rep.origin), Some(ZONE_CLASS_IN_PLAY));
        assert_eq!(zone_class(&rep.destination), Some(ZONE_CLASS_OUT_OF_PLAY));
        assert_eq!(out.zone_of("gun"), Some("discard"));
    }

    #[test]
    fn move_card_rejects_class_name_destination() {
        let mut snap = leave_snap();
        snap.data.board.regions.insert(
            "class_dest".into(),
            Region {
                id: "class_dest".into(),
                place: "out_of_play".into(),
                ..Region::default()
            },
        );
        let err = zone_move(snap, "gun", "play", "class_dest", None).unwrap_err();
        assert!(matches!(err, ZoneError::ClassNameNotZone(name) if name == "out_of_play"));
    }
}
