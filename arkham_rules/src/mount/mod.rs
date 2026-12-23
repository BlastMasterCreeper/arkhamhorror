//! Unified trigger mounts (prefs 2026-12-01 · design/23 + keyword LISTENER).
//!
//! Keyword mounts: **mount → timing emit → condition → nest**.
//! Auto-engage is **base rules** ([`crate::engage::after_created`]), not a
//! colocation mount — effects do not embed it.

use std::collections::BTreeMap;

use crate::action::{self, ActionError, MoveKind, MoveSpec};
use crate::attack::{self, AttackError, AttackKind, AttackReport, AttackSpec};
use crate::characteristic::{BlankTable, DefinitionTable};
use crate::engage::{
    after_created_at, AutoEngageError, EngageError, EngageReport,
};
use crate::intent::{commit, Intent};
use crate::priority::{after_settle as settle_pri, mount_band, PriorityQueue};
use crate::restriction::player_discard_region_id;
use crate::seq::{RunOpts, SeqError, SeqRuntime, TimingSlot, Trigger};
use crate::world::{CardType, RelationBody, Snapshot, TOKEN_SUPPLY};

/// Timing keys shared by keyword mounts (auto-engage is not mount-timed).
pub const TIMING_COLOCATION: &str = "colocation_established";
pub const TIMING_ENEMY_3_2: &str = "ENEMY_3_2";
/// Shared after-card-settle emit: limbo cleanup (80) then After/Surge-class responders.
pub const TIMING_AFTER_CARD_SETTLE: &str = "after_card_settle";
/// Encounter after-card alias — **same** emit as [`TIMING_AFTER_CARD_SETTLE`].
pub const TIMING_AFTER_ENCOUNTER_CARD: &str = TIMING_AFTER_CARD_SETTLE;
/// After enemy `perform_attack` resolves (phase / AOO / retaliate / alert).
pub const TIMING_AFTER_ENEMY_ATTACK: &str = "after_enemy_attack";
/// After investigator Fight against enemy (post-ST.7 was-attacked).
pub const TIMING_AFTER_WAS_ATTACKED: &str = "after_was_attacked";
/// Post ST.7 / pre ST.8 skill-test brick — Retaliate / Alert keyword mounts.
pub const TIMING_POST_ST7_FAIL: &str = "post_st7_fail";
/// Enemy defeat kernel slot — Doomed keyword mounts (`seq.enemy.defeat` ON_DEFEAT).
pub const TIMING_ON_DEFEAT: &str = "on_defeat";

/// Once-registered framework limbo cleanup nest (`seq.framework.limbo_cleanup`).
pub const MOUNT_LIMBO_CLEANUP: &str = "rules.limbo_cleanup";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MountSource {
    /// Game-start / scenario rules table (23).
    RulesBuiltin,
    /// Keyword while-in-play (Hunter / Patrol …).
    Keyword {
        card_id: String,
        keyword: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MountBody {
    /// Keyword Hunter — one step toward nearest investigator, then rules auto-engage.
    HunterStep,
    /// Keyword Patrol — one step toward designated location (① target in mount).
    PatrolStep {
        target_location_id: String,
    },
    /// Keyword Surge — after card resolved, nest one more encounter draw.
    SurgeRedraw {
        deck_region: String,
        discard_region: String,
        transit_region: String,
        drawer_id: String,
    },
    /// Keyword Elusive — disengage, move adjacent (prefer empty), exhaust.
    ElusiveFlee,
    /// Keyword Retaliate — post combat-fail attack (ready + colocated; no engage req).
    RetaliateAttack,
    /// Keyword Alert — post agility-fail attack (ready + colocated; no engage req).
    AlertAttack,
    /// Keyword Doomed — on defeat, nest `seq.mythos.place_doom` (+1 on current agenda).
    /// Discard is not defeat and must not emit [`TIMING_ON_DEFEAT`].
    DoomedPlaceAgendaDoom,
    /// Rules-builtin: after settle, still in limbo → framework discard (not effect CREATED).
    LimboCleanup,
    /// No-op body — used to assert FrameworkPriority drain order.
    Trace,
}

#[derive(Clone, Debug)]
pub struct Mount {
    pub id: String,
    pub timing: String,
    /// FrameworkPriority — same timing emit drains higher first.
    pub priority: i32,
    pub source: MountSource,
    pub body: MountBody,
    /// Optional subject filter (keyword mounts usually bind a card).
    pub subject_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct MountTable {
    mounts: BTreeMap<String, Mount>,
}

impl MountTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, mount: Mount) {
        self.mounts.insert(mount.id.clone(), mount);
    }

    pub fn remove(&mut self, id: &str) -> Option<Mount> {
        self.mounts.remove(id)
    }

    pub fn get(&self, id: &str) -> Option<&Mount> {
        self.mounts.get(id)
    }

    pub fn for_timing<'a>(&'a self, timing: &str) -> Vec<&'a Mount> {
        self.mounts
            .values()
            .filter(|m| m.timing == timing)
            .collect()
    }

    /// Insert all mounts from `other` (same id overwrites).
    pub fn extend_from(&mut self, other: &MountTable) {
        for mount in other.mounts.values() {
            self.mounts.insert(mount.id.clone(), mount.clone());
        }
    }
}

/// Register once-per-game rules builtins (limbo cleanup on after-settle).
///
/// Auto-engage remains rules-layer ([`crate::engage::after_created`]), not a mount.
pub fn mount_rules_builtins(table: &mut MountTable) {
    table.insert(Mount {
        id: MOUNT_LIMBO_CLEANUP.into(),
        timing: TIMING_AFTER_CARD_SETTLE.into(),
        priority: settle_pri::LIMBO_CLEANUP,
        source: MountSource::RulesBuiltin,
        body: MountBody::LimboCleanup,
        subject_id: None,
    });
}

/// Mount Hunter keyword for one enemy (enter-play / setup).
pub fn mount_keyword_hunter(table: &mut MountTable, enemy_id: impl Into<String>) {
    let enemy_id = enemy_id.into();
    let id = format!("keyword.hunter.{enemy_id}");
    table.insert(Mount {
        id,
        timing: TIMING_ENEMY_3_2.into(),
        priority: mount_band::KEYWORD,
        source: MountSource::Keyword {
            card_id: enemy_id.clone(),
            keyword: "hunter".into(),
        },
        body: MountBody::HunterStep,
        subject_id: Some(enemy_id),
    });
}

#[derive(Clone, Debug, Default)]
pub struct FireContext {
    pub timing: String,
    pub location_id: Option<String>,
    /// Card that just moved / entered (optional).
    pub mover_id: Option<String>,
    /// Subject that triggered this emit (Elusive / Retaliate / Alert: the enemy).
    pub trigger_subject_id: Option<String>,
    /// Skill under test (Retaliate=`combat`, Alert=`agility`).
    pub skill: Option<String>,
    /// ST.6 failed — Retaliate/Alert only fire on fail.
    pub test_failed: bool,
    /// Investigator who failed the test (attack target).
    pub against_investigator_id: Option<String>,
    /// Thin printed enemy damage for the trigger subject.
    pub enemy_damage: i32,
    /// Thin printed enemy horror for the trigger subject.
    pub enemy_horror: i32,
    /// Override discard destination for limbo cleanup (else infer from card).
    pub discard_region: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FireReport {
    pub timing: String,
    pub considered: Vec<String>,
    pub fired: Vec<String>,
    pub skipped: Vec<String>,
    pub engage_reports: Vec<EngageReport>,
    pub hunter_moved: Vec<String>,
    pub patrol_moved: Vec<String>,
    pub surge_drawn: Vec<String>,
    pub elusive_fled: Vec<String>,
    pub retaliate_alert: Vec<(AttackKind, AttackReport)>,
    /// Enemy ids whose Doomed mount placed agenda doom.
    pub doomed_placed: Vec<String>,
    /// Cards framework-discarded by [`MOUNT_LIMBO_CLEANUP`] (still-limbo path).
    pub limbo_discarded: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MountError {
    Seq(SeqError),
    Engage(EngageError),
    AutoEngage(AutoEngageError),
    Action(ActionError),
    Attack(AttackError),
    MissingLocation,
}

/// Emit timing on the bus and fire matching mounts by [`PriorityQueue`] order.
pub fn fire(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    ctx: &FireContext,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    let depth = rt.stack.depth();
    // Record emit; priority on the event is the window's max when mounts exist.
    let mounts = table.for_timing(&ctx.timing);
    let max_pri = mounts.iter().map(|m| m.priority).max();
    rt.bus.emit_priority(
        &ctx.timing,
        TimingSlot::After,
        depth.max(1),
        max_pri,
    );

    let mut report = FireReport {
        timing: ctx.timing.clone(),
        ..FireReport::default()
    };

    let mut queue = PriorityQueue::new();
    for mount in mounts {
        queue.enqueue(mount.priority, mount.id.clone(), mount);
    }
    for mount in queue.drain_sorted() {
        report.considered.push(mount.id.clone());
        match fire_one(snap, rt, mount, ctx, defs, blanks)? {
            FireOne::Fired {
                engage,
                hunter,
                patrol,
                surge,
                elusive,
                retaliate_alert,
                doomed,
            } => {
                report.fired.push(mount.id.clone());
                if let Some(e) = engage {
                    report.engage_reports.push(e);
                }
                if let Some(id) = hunter {
                    report.hunter_moved.push(id);
                }
                if let Some(id) = patrol {
                    report.patrol_moved.push(id);
                }
                if let Some(ids) = surge {
                    report.surge_drawn.extend(ids);
                }
                if let Some(id) = elusive {
                    report.elusive_fled.push(id);
                }
                if let Some(ra) = retaliate_alert {
                    report.retaliate_alert.push(ra);
                }
                if let Some(id) = doomed {
                    report.doomed_placed.push(id);
                }
                if mount.id == MOUNT_LIMBO_CLEANUP {
                    if let Some(id) = &ctx.mover_id {
                        report.limbo_discarded.push(id.clone());
                    }
                }
            }
            FireOne::Skipped => report.skipped.push(mount.id.clone()),
        }
    }
    Ok(report)
}

enum FireOne {
    Fired {
        engage: Option<EngageReport>,
        hunter: Option<String>,
        patrol: Option<String>,
        surge: Option<Vec<String>>,
        elusive: Option<String>,
        retaliate_alert: Option<(AttackKind, AttackReport)>,
        doomed: Option<String>,
    },
    Skipped,
}

fn fire_one_fired() -> FireOne {
    FireOne::Fired {
        engage: None,
        hunter: None,
        patrol: None,
        surge: None,
        elusive: None,
        retaliate_alert: None,
        doomed: None,
    }
}

fn fire_one(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    mount: &Mount,
    ctx: &FireContext,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    match &mount.body {
        MountBody::HunterStep => {
            let subject = mount
                .subject_id
                .clone()
                .or_else(|| match &mount.source {
                    MountSource::Keyword { card_id, .. } => Some(card_id.clone()),
                    MountSource::RulesBuiltin => None,
                })
                .unwrap_or_default();
            fire_hunter(snap, rt, subject, defs, blanks)
        }
        MountBody::PatrolStep {
            target_location_id,
        } => {
            let subject = mount
                .subject_id
                .clone()
                .or_else(|| match &mount.source {
                    MountSource::Keyword { card_id, .. } => Some(card_id.clone()),
                    MountSource::RulesBuiltin => None,
                })
                .unwrap_or_default();
            fire_patrol(snap, rt, subject, target_location_id.clone(), defs, blanks)
        }
        MountBody::SurgeRedraw {
            deck_region,
            discard_region,
            transit_region,
            drawer_id,
        } => {
            let subject = mount.subject_id.clone().unwrap_or_default();
            fire_surge(
                snap,
                rt,
                &subject,
                drawer_id,
                deck_region,
                discard_region,
                transit_region,
                defs,
                blanks,
            )
        }
        MountBody::ElusiveFlee => {
            let subject = mount
                .subject_id
                .clone()
                .or_else(|| match &mount.source {
                    MountSource::Keyword { card_id, .. } => Some(card_id.clone()),
                    MountSource::RulesBuiltin => None,
                })
                .unwrap_or_default();
            if let Some(trigger) = &ctx.trigger_subject_id {
                if &subject != trigger {
                    return Ok(FireOne::Skipped);
                }
            }
            fire_elusive(snap, rt, subject)
        }
        MountBody::RetaliateAttack => {
            fire_retaliate_alert(
                snap,
                rt,
                mount,
                ctx,
                defs,
                AttackKind::Retaliate,
                "combat",
                "seq.attack.retaliate",
            )
        }
        MountBody::AlertAttack => {
            fire_retaliate_alert(
                snap,
                rt,
                mount,
                ctx,
                defs,
                AttackKind::Alert,
                "agility",
                "seq.attack.alert",
            )
        }
        MountBody::DoomedPlaceAgendaDoom => fire_doomed(snap, rt, mount, ctx),
        MountBody::LimboCleanup => fire_limbo_cleanup(snap, rt, ctx),
        MountBody::Trace => Ok(fire_one_fired()),
    }
}

/// Region id where `card_id` sits if that region is limbo; else `None` (already left).
pub fn card_limbo_region(snap: &Snapshot, card_id: &str) -> Option<String> {
    card_region_with_place(snap, card_id, crate::zone::PLACE_LIMBO)
}

/// Region id where `card_id` sits if that region is transit; else `None`.
pub fn card_transit_region(snap: &Snapshot, card_id: &str) -> Option<String> {
    card_region_with_place(snap, card_id, crate::zone::PLACE_TRANSIT)
}

fn card_region_with_place(snap: &Snapshot, card_id: &str, place: &str) -> Option<String> {
    snap.data.board.regions.iter().find_map(|(id, region)| {
        if region.place == place && region.card_ids.iter().any(|c| c == card_id) {
            Some(id.clone())
        } else {
            None
        }
    })
}

/// Prefer `override_discard`; else encounter_discard / owner discard from card identity.
pub fn infer_limbo_discard_region(
    snap: &Snapshot,
    card_id: &str,
    override_discard: Option<&str>,
) -> Option<String> {
    if let Some(d) = override_discard {
        if !d.is_empty() {
            return Some(d.into());
        }
    }
    let card = snap.data.board.cards.get(card_id)?;
    let encounter_side = matches!(
        card.card_type,
        CardType::Enemy | CardType::Treachery | CardType::Location
    ) || matches!(card.owner_id.as_str(), "encounter" | "scenario");
    if encounter_side {
        snap.data
            .board
            .regions
            .values()
            .find(|r| r.place == "encounter_discard")
            .map(|r| r.id.clone())
    } else {
        player_discard_region_id(snap, card)
    }
}

/// Framework intents: still-limbo or still-transit card → discard.
/// Empty when the card already left both hold places (hand / play / …).
pub fn finalize_limbo_discard_intents(
    snap: &Snapshot,
    card_id: &str,
    discard_region: Option<&str>,
) -> Option<Vec<Intent>> {
    let hold = card_limbo_region(snap, card_id).or_else(|| card_transit_region(snap, card_id))?;
    let discard = infer_limbo_discard_region(snap, card_id, discard_region)?;
    Some(vec![Intent::MoveCard {
        card_id: card_id.into(),
        from_region: hold,
        to_region: discard,
    }])
}

fn fire_limbo_cleanup(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    ctx: &FireContext,
) -> Result<FireOne, MountError> {
    let Some(card_id) = ctx.mover_id.clone() else {
        return Ok(FireOne::Skipped);
    };
    let discard_override = ctx.discard_region.clone();
    let Some(intents) =
        finalize_limbo_discard_intents(snap, &card_id, discard_override.as_deref())
    else {
        // Already left limbo / transit (hand / play / attached / …) — Hidden-in-hand skips here.
        return Ok(FireOne::Skipped);
    };
    match rt.nest(
        snap,
        Trigger::new("seq.framework.limbo_cleanup"),
        RunOpts::default(),
        |snap, _rt| {
            let (next, _) = commit(snap.clone(), &intents)
                .map_err(|e| SeqError::Halt(format!("limbo_cleanup:{e:?}")))?;
            *snap = next;
            Ok(true)
        },
    ) {
        Ok(true) => Ok(fire_one_fired()),
        Ok(false) | Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

/// Emit [`TIMING_AFTER_CARD_SETTLE`] with builtins (limbo cleanup @ 80) plus optional extras.
pub fn fire_after_card_settle(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    extra_mounts: Option<&MountTable>,
    card_id: &str,
    discard_region: Option<&str>,
    location_id: Option<String>,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    let mut table = MountTable::new();
    mount_rules_builtins(&mut table);
    if let Some(extra) = extra_mounts {
        table.extend_from(extra);
    }
    fire(
        snap,
        rt,
        &table,
        &FireContext {
            timing: TIMING_AFTER_CARD_SETTLE.into(),
            location_id,
            mover_id: Some(card_id.into()),
            discard_region: discard_region.map(str::to_string),
            ..FireContext::default()
        },
        defs,
        blanks,
    )
}

fn keyword_subject(mount: &Mount) -> String {
    mount
        .subject_id
        .clone()
        .or_else(|| match &mount.source {
            MountSource::Keyword { card_id, .. } => Some(card_id.clone()),
            MountSource::RulesBuiltin => None,
        })
        .unwrap_or_default()
}

fn same_location(snap: &Snapshot, a: &str, b: &str) -> bool {
    match (snap.location_of(a), snap.location_of(b)) {
        (Some(la), Some(lb)) => la == lb,
        _ => false,
    }
}

fn fire_retaliate_alert(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    mount: &Mount,
    ctx: &FireContext,
    defs: &DefinitionTable,
    kind: AttackKind,
    required_skill: &str,
    flow: &str,
) -> Result<FireOne, MountError> {
    if !ctx.test_failed || ctx.skill.as_deref() != Some(required_skill) {
        return Ok(FireOne::Skipped);
    }
    let subject = keyword_subject(mount);
    if subject.is_empty() {
        return Ok(FireOne::Skipped);
    }
    if let Some(trigger) = &ctx.trigger_subject_id {
        if &subject != trigger {
            return Ok(FireOne::Skipped);
        }
    }
    let Some(inv) = ctx.against_investigator_id.as_deref() else {
        return Ok(FireOne::Skipped);
    };
    let Some(enemy) = snap.data.board.cards.get(&subject) else {
        return Ok(FireOne::Skipped);
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return Ok(FireOne::Skipped);
    }
    if !same_location(snap, &subject, inv) {
        return Ok(FireOne::Skipped);
    }
    let dmg = ctx.enemy_damage;
    let hor = ctx.enemy_horror;
    let eid = subject.clone();
    let inv_owned = inv.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new(flow),
        RunOpts::default(),
        |snap, rt| {
            attack::perform_attack(
                snap,
                rt,
                defs,
                &AttackSpec::thin_dh(eid.clone(), inv_owned.clone(), kind, dmg, hor),
            )
            .map_err(|e| SeqError::Halt(format!("post_st7:{e:?}")))
        },
    );
    match nested {
        Ok(rep) => Ok(FireOne::Fired {
            engage: None,
            hunter: None,
            patrol: None,
            surge: None,
            elusive: None,
            retaliate_alert: Some((kind, rep)),
            doomed: None,
        }),
        Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

fn fire_doomed(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    mount: &Mount,
    ctx: &FireContext,
) -> Result<FireOne, MountError> {
    let subject = keyword_subject(mount);
    if subject.is_empty() {
        return Ok(FireOne::Skipped);
    }
    if let Some(trigger) = &ctx.trigger_subject_id {
        if &subject != trigger {
            return Ok(FireOne::Skipped);
        }
    }
    let agenda_id = snap.data.framework.current_agenda_id.clone();
    if agenda_id.is_empty() {
        return Ok(FireOne::Skipped);
    }
    let Some(tokens_region) = snap.region_id_for_place(&agenda_id, "tokens").cloned() else {
        return Ok(FireOne::Skipped);
    };
    let nested = rt.nest(
        snap,
        Trigger::new("seq.mythos.place_doom"),
        RunOpts::default(),
        |snap, _rt| {
            let (next, _) = commit(
                snap.clone(),
                &[Intent::TransferToken {
                    token_type: "doom".into(),
                    amount: 1,
                    from_region: TOKEN_SUPPLY.into(),
                    to_region: tokens_region.clone(),
                }],
            )
            .map_err(|e| SeqError::Halt(format!("doomed_doom:{e:?}")))?;
            *snap = next;
            Ok(true)
        },
    );
    match nested {
        Ok(true) => Ok(FireOne::Fired {
            engage: None,
            hunter: None,
            patrol: None,
            surge: None,
            elusive: None,
            retaliate_alert: None,
            doomed: Some(subject),
        }),
        Ok(false) | Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

fn fire_hunter(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    enemy_id: String,
    _defs: &DefinitionTable,
    _blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    if enemy_id.is_empty() {
        return Ok(FireOne::Skipped);
    }
    let Some(enemy) = snap.data.board.cards.get(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return Ok(FireOne::Skipped);
    }
    // Mount presence = hunter element already expanded; do not re-read keyword.
    // Engaged → hunter skips (GD HunterKeywordFlow).
    let engaged = snap.data.facts.relations.values().any(|r| {
        matches!(
            &r.body,
            crate::world::RelationBody::Engagement { enemy_id: e, .. } if e == &enemy_id
        )
    });
    if engaged {
        return Ok(FireOne::Skipped);
    }

    let Some(from_loc) = snap.location_of(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    let Some(target_inv) = nearest_investigator(snap, &from_loc) else {
        return Ok(FireOne::Skipped);
    };
    let Some(to_loc) = snap.location_of(&target_inv).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if to_loc == from_loc {
        return Ok(FireOne::Skipped);
    }
    // Thin: one step along a direct connection if any; else skip (full pathfinding later).
    let step = first_step_toward(snap, &from_loc, &to_loc).unwrap_or(to_loc.clone());
    if step == from_loc {
        return Ok(FireOne::Skipped);
    }
    let Some(from_region) = snap.region_id_for_place(&from_loc, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };
    let Some(to_region) = snap.region_id_for_place(&step, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };

    let moved = rt.nest(
        snap,
        Trigger::new("seq.keyword.hunter"),
        RunOpts::default(),
        |snap, _rt| {
            match action::effect_move(
                snap.clone(),
                &MoveSpec {
                    subject_id: enemy_id.clone(),
                    from_region: from_region.clone(),
                    to_region: to_region.clone(),
                    destination_location_id: step.clone(),
                    kind: MoveKind::Move,
                },
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep.moved)
                }
                Err(e) => Err(SeqError::Halt(format!("hunter_move:{e:?}"))),
            }
        },
    );
    match moved {
        Ok(true) => Ok(FireOne::Fired {
            engage: None,
            hunter: Some(enemy_id),
            patrol: None,
            surge: None,
            elusive: None,
            retaliate_alert: None,
            doomed: None,
        }),
        Ok(false) => Ok(FireOne::Skipped),
        Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

fn fire_patrol(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    enemy_id: String,
    target_location_id: String,
    _defs: &DefinitionTable,
    _blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    if enemy_id.is_empty() || target_location_id.is_empty() {
        return Ok(FireOne::Skipped);
    }
    let Some(enemy) = snap.data.board.cards.get(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return Ok(FireOne::Skipped);
    }
    // Mount presence = patrol element; do not re-read keyword.
    let engaged = snap.data.facts.relations.values().any(|r| {
        matches!(
            &r.body,
            crate::world::RelationBody::Engagement { enemy_id: e, .. } if e == &enemy_id
        )
    });
    if engaged {
        return Ok(FireOne::Skipped);
    }
    let Some(from_loc) = snap.location_of(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if from_loc == target_location_id {
        return Ok(FireOne::Skipped);
    }
    let step =
        first_step_toward(snap, &from_loc, &target_location_id).unwrap_or(target_location_id.clone());
    if step == from_loc {
        return Ok(FireOne::Skipped);
    }
    let Some(from_region) = snap.region_id_for_place(&from_loc, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };
    let Some(to_region) = snap.region_id_for_place(&step, "on").cloned() else {
        return Ok(FireOne::Skipped);
    };
    let moved = rt.nest(
        snap,
        Trigger::new("seq.keyword.patrol"),
        RunOpts::default(),
        |snap, _rt| {
            match action::effect_move(
                snap.clone(),
                &MoveSpec {
                    subject_id: enemy_id.clone(),
                    from_region: from_region.clone(),
                    to_region: to_region.clone(),
                    destination_location_id: step.clone(),
                    kind: MoveKind::Move,
                },
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep.moved)
                }
                Err(e) => Err(SeqError::Halt(format!("patrol_move:{e:?}"))),
            }
        },
    );
    match moved {
        Ok(true) => Ok(FireOne::Fired {
            engage: None,
            hunter: None,
            patrol: Some(enemy_id),
            surge: None,
            elusive: None,
            retaliate_alert: None,
            doomed: None,
        }),
        Ok(false) | Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

fn fire_surge(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    card_id: &str,
    drawer_id: &str,
    deck_region: &str,
    discard_region: &str,
    transit_region: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireOne, MountError> {
    if card_id.is_empty() {
        return Ok(FireOne::Skipped);
    }
    // Mount presence = surge element; do not re-read keyword.
    let drawer = drawer_id.to_string();
    let deck = deck_region.to_string();
    let discard = discard_region.to_string();
    let transit = transit_region.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new("seq.keyword.surge"),
        RunOpts::default(),
        |snap, rt| {
            // Nested new draw instruction (amount=1); no recursive surge mounts this cut.
            match crate::encounter::draw_encounter(
                snap.clone(),
                rt,
                &crate::encounter::EncounterDrawSpec {
                    drawer_id: drawer.clone(),
                    deck_region: deck.clone(),
                    discard_region: discard.clone(),
                    transit_region: transit.clone(),
                    amount: 1,
                },
                &|_| crate::encounter::EncounterCardFlags::default(),
                defs,
                blanks,
                None,
            ) {
                Ok((next, rep)) => {
                    *snap = next;
                    Ok(rep.drawn)
                }
                Err(e) => Err(SeqError::Halt(format!("surge:{e:?}"))),
            }
        },
    );
    match nested {
        Ok(drawn) if !drawn.is_empty() => Ok(FireOne::Fired {
            engage: None,
            hunter: None,
            patrol: None,
            surge: Some(drawn),
            elusive: None,
            retaliate_alert: None,
            doomed: None,
        }),
        Ok(_) | Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

fn fire_elusive(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    enemy_id: String,
) -> Result<FireOne, MountError> {
    if enemy_id.is_empty() {
        return Ok(FireOne::Skipped);
    }
    let Some(enemy) = snap.data.board.cards.get(&enemy_id).cloned() else {
        return Ok(FireOne::Skipped);
    };
    if enemy.card_type != CardType::Enemy || enemy.exhausted {
        return Ok(FireOne::Skipped);
    }
    // Mount presence = elusive element; do not re-read keyword.

    let Some((from_loc, from_region)) = enemy_play_region(snap, &enemy_id) else {
        return Ok(FireOne::Skipped);
    };

    let fled = rt.nest(
        snap,
        Trigger::new("seq.keyword.elusive"),
        RunOpts::default(),
        |snap, _rt| {
            // 1) Clear engagement relations.
            let mut intents: Vec<Intent> = snap
                .data
                .facts
                .relations
                .iter()
                .filter_map(|(id, r)| match &r.body {
                    RelationBody::Engagement {
                        enemy_id: e,
                        ..
                    } if e == &enemy_id => Some(Intent::CompanionRemove { id: id.clone() }),
                    _ => None,
                })
                .collect();

            // 2) If in threat_area, return to location `on` first.
            let on_region = snap
                .region_id_for_place(&from_loc, "on")
                .cloned()
                .ok_or_else(|| SeqError::Halt("elusive:missing on".into()))?;
            if from_region != on_region {
                intents.push(Intent::MoveCard {
                    card_id: enemy_id.clone(),
                    from_region: from_region.clone(),
                    to_region: on_region.clone(),
                });
            }
            if !intents.is_empty() {
                let (next, _) = commit(snap.clone(), &intents)
                    .map_err(|e| SeqError::Halt(format!("elusive_disengage:{e:?}")))?;
                *snap = next;
            }

            // 3) Pick adjacent (prefer no investigator) and move if any.
            if let Some(dest) = pick_flee_destination(snap, &from_loc) {
                if dest != from_loc {
                    let to_region = snap
                        .region_id_for_place(&dest, "on")
                        .cloned()
                        .ok_or_else(|| SeqError::Halt("elusive:missing dest".into()))?;
                    match action::effect_move(
                        snap.clone(),
                        &MoveSpec {
                            subject_id: enemy_id.clone(),
                            from_region: on_region.clone(),
                            to_region,
                            destination_location_id: dest,
                            kind: MoveKind::Move,
                        },
                    ) {
                        Ok((next, _)) => *snap = next,
                        Err(e) => {
                            return Err(SeqError::Halt(format!("elusive_move:{e:?}")));
                        }
                    }
                }
            }

            // 4) Exhaust (ability resolves even if nowhere to flee).
            let (next, _) = commit(
                snap.clone(),
                &[Intent::SetExhausted {
                    card_id: enemy_id.clone(),
                    exhausted: true,
                }],
            )
            .map_err(|e| SeqError::Halt(format!("elusive_exhaust:{e:?}")))?;
            *snap = next;
            Ok(true)
        },
    );
    match fled {
        Ok(true) => Ok(FireOne::Fired {
            engage: None,
            hunter: None,
            patrol: None,
            surge: None,
            elusive: Some(enemy_id),
            retaliate_alert: None,
            doomed: None,
        }),
        Ok(false) | Err(SeqError::Cancelled) => Ok(FireOne::Skipped),
        Err(e) => Err(MountError::Seq(e)),
    }
}

/// Enemy's play location + current region (location `on` or investigator threat).
fn enemy_play_region(snap: &Snapshot, enemy_id: &str) -> Option<(String, String)> {
    if let Some(loc) = snap.location_of(enemy_id) {
        let rid = snap.region_id_for_place(loc, "on")?.clone();
        return Some((loc.clone(), rid));
    }
    for region in snap.data.board.regions.values() {
        if region.place != "threat_area" {
            continue;
        }
        if !region.card_ids.iter().any(|id| id == enemy_id) {
            continue;
        }
        let inv = &region.host_card_id;
        let loc = snap.location_of(inv)?.clone();
        return Some((loc, region.id.clone()));
    }
    None
}

fn pick_flee_destination(snap: &Snapshot, from_loc: &str) -> Option<String> {
    let card = snap.data.board.cards.get(from_loc)?;
    let mut empty = Vec::new();
    let mut occupied = Vec::new();
    let mut cons = card.connections.clone();
    cons.sort();
    for dest in cons {
        if snap.data.board.cards.get(&dest).map(|c| c.card_type) != Some(CardType::Location) {
            continue;
        }
        if location_has_investigator(snap, &dest) {
            occupied.push(dest);
        } else {
            empty.push(dest);
        }
    }
    empty.into_iter().next().or_else(|| occupied.into_iter().next())
}

fn location_has_investigator(snap: &Snapshot, loc: &str) -> bool {
    let Some(rid) = snap.region_id_for_place(loc, "on") else {
        return false;
    };
    let Some(region) = snap.data.board.regions.get(rid) else {
        return false;
    };
    region.card_ids.iter().any(|id| {
        snap.data
            .board
            .cards
            .get(id)
            .map(|c| c.card_type == CardType::Investigator)
            .unwrap_or(false)
            && snap
                .data
                .seats
                .get(id)
                .map(|s| !s.eliminated)
                .unwrap_or(true)
    })
}

/// Mount Retaliate keyword (post ST.7 combat fail).
pub fn mount_keyword_retaliate(table: &mut MountTable, enemy_id: impl Into<String>) {
    let enemy_id = enemy_id.into();
    let id = format!("keyword.retaliate.{enemy_id}");
    table.insert(Mount {
        id,
        timing: TIMING_POST_ST7_FAIL.into(),
        priority: mount_band::KEYWORD,
        source: MountSource::Keyword {
            card_id: enemy_id.clone(),
            keyword: "retaliate".into(),
        },
        body: MountBody::RetaliateAttack,
        subject_id: Some(enemy_id),
    });
}

/// Mount Alert keyword (post ST.7 agility fail).
pub fn mount_keyword_alert(table: &mut MountTable, enemy_id: impl Into<String>) {
    let enemy_id = enemy_id.into();
    let id = format!("keyword.alert.{enemy_id}");
    table.insert(Mount {
        id,
        timing: TIMING_POST_ST7_FAIL.into(),
        priority: mount_band::KEYWORD,
        source: MountSource::Keyword {
            card_id: enemy_id.clone(),
            keyword: "alert".into(),
        },
        body: MountBody::AlertAttack,
        subject_id: Some(enemy_id),
    });
}

/// Post ST.7 / pre ST.8 — fire Retaliate / Alert mounts for the enemy under test.
/// Does **not** re-read keyword strings; presence of the mount is the gate.
pub fn fire_post_st7_fail(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    enemy_id: &str,
    investigator_id: &str,
    skill: &str,
    success: bool,
    damage: i32,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    if enemy_id.is_empty() || success {
        return Ok(FireReport {
            timing: TIMING_POST_ST7_FAIL.into(),
            ..FireReport::default()
        });
    }
    fire(
        snap,
        rt,
        table,
        &FireContext {
            timing: TIMING_POST_ST7_FAIL.into(),
            trigger_subject_id: Some(enemy_id.into()),
            skill: Some(skill.into()),
            test_failed: true,
            against_investigator_id: Some(investigator_id.into()),
            enemy_damage: damage,
            ..FireContext::default()
        },
        defs,
        blanks,
    )
}

/// Mount Doomed keyword (enemy defeat → +1 doom on current agenda).
pub fn mount_keyword_doomed(table: &mut MountTable, enemy_id: impl Into<String>) {
    let enemy_id = enemy_id.into();
    let id = format!("keyword.doomed.{enemy_id}");
    table.insert(Mount {
        id,
        timing: TIMING_ON_DEFEAT.into(),
        priority: mount_band::KEYWORD,
        source: MountSource::Keyword {
            card_id: enemy_id.clone(),
            keyword: "doomed".into(),
        },
        body: MountBody::DoomedPlaceAgendaDoom,
        subject_id: Some(enemy_id),
    });
}

/// `seq.enemy.defeat` ON_DEFEAT — fire Doomed mounts for the defeated enemy.
/// Call only from the defeat kernel (not plain discard / leave-play).
/// Mount presence is the gate; do not re-read keyword strings.
pub fn fire_on_defeat(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    enemy_id: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    if enemy_id.is_empty() {
        return Ok(FireReport {
            timing: TIMING_ON_DEFEAT.into(),
            ..FireReport::default()
        });
    }
    fire(
        snap,
        rt,
        table,
        &FireContext {
            timing: TIMING_ON_DEFEAT.into(),
            trigger_subject_id: Some(enemy_id.into()),
            ..FireContext::default()
        },
        defs,
        blanks,
    )
}

/// Mount Elusive on both attack / was-attacked timings (enter-play / setup).
pub fn mount_keyword_elusive(table: &mut MountTable, enemy_id: impl Into<String>) {
    let enemy_id = enemy_id.into();
    for (suffix, timing) in [
        ("attack", TIMING_AFTER_ENEMY_ATTACK),
        ("was_attacked", TIMING_AFTER_WAS_ATTACKED),
    ] {
        let id = format!("keyword.elusive.{suffix}.{enemy_id}");
        table.insert(Mount {
            id,
            timing: timing.into(),
            priority: mount_band::KEYWORD,
            source: MountSource::Keyword {
                card_id: enemy_id.clone(),
                keyword: "elusive".into(),
            },
            body: MountBody::ElusiveFlee,
            subject_id: Some(enemy_id.clone()),
        });
    }
}

/// After enemy attack resolves — fire Elusive mounts for that enemy.
pub fn fire_after_enemy_attack(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    enemy_id: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    fire(
        snap,
        rt,
        table,
        &FireContext {
            timing: TIMING_AFTER_ENEMY_ATTACK.into(),
            trigger_subject_id: Some(enemy_id.into()),
            ..FireContext::default()
        },
        defs,
        blanks,
    )
}

/// After Fight vs enemy (post-ST.7) — fire Elusive was-attacked mounts.
pub fn fire_after_was_attacked(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    enemy_id: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    fire(
        snap,
        rt,
        table,
        &FireContext {
            timing: TIMING_AFTER_WAS_ATTACKED.into(),
            trigger_subject_id: Some(enemy_id.into()),
            ..FireContext::default()
        },
        defs,
        blanks,
    )
}

/// Mount Patrol keyword (target location from Spawn-like ① instruction).
pub fn mount_keyword_patrol(
    table: &mut MountTable,
    enemy_id: impl Into<String>,
    target_location_id: impl Into<String>,
) {
    let enemy_id = enemy_id.into();
    let id = format!("keyword.patrol.{enemy_id}");
    table.insert(Mount {
        id,
        timing: TIMING_ENEMY_3_2.into(),
        priority: mount_band::KEYWORD,
        source: MountSource::Keyword {
            card_id: enemy_id.clone(),
            keyword: "patrol".into(),
        },
        body: MountBody::PatrolStep {
            target_location_id: target_location_id.into(),
        },
        subject_id: Some(enemy_id),
    });
}

/// Mount Surge on after-card-settle timing (delayed redraw; After-class band 75).
pub fn mount_keyword_surge(
    table: &mut MountTable,
    card_id: impl Into<String>,
    drawer_id: impl Into<String>,
    deck_region: impl Into<String>,
    discard_region: impl Into<String>,
    transit_region: impl Into<String>,
) {
    let card_id = card_id.into();
    let id = format!("keyword.surge.{card_id}");
    table.insert(Mount {
        id,
        timing: TIMING_AFTER_CARD_SETTLE.into(),
        priority: settle_pri::AFTER_CARD,
        source: MountSource::Keyword {
            card_id: card_id.clone(),
            keyword: "surge".into(),
        },
        body: MountBody::SurgeRedraw {
            deck_region: deck_region.into(),
            discard_region: discard_region.into(),
            transit_region: transit_region.into(),
            drawer_id: drawer_id.into(),
        },
        subject_id: Some(card_id),
    });
}

fn nearest_investigator(snap: &Snapshot, from_loc: &str) -> Option<String> {
    let mut best: Option<(i32, String)> = None;
    for (id, card) in &snap.data.board.cards {
        if card.card_type != CardType::Investigator {
            continue;
        }
        let Some(loc) = snap.location_of(id) else {
            continue;
        };
        let dist = if loc == from_loc {
            0
        } else if locations_adjacent(snap, from_loc, loc) {
            1
        } else {
            2 // thin: farther unknown
        };
        match &best {
            None => best = Some((dist, id.clone())),
            Some((d, other)) if dist < *d || (dist == *d && id < other) => {
                best = Some((dist, id.clone()));
            }
            _ => {}
        }
    }
    best.map(|(_, id)| id)
}

fn locations_adjacent(snap: &Snapshot, a: &str, b: &str) -> bool {
    let Some(ca) = snap.data.board.cards.get(a) else {
        return false;
    };
    let Some(cb) = snap.data.board.cards.get(b) else {
        return false;
    };
    ca.connections.iter().any(|c| c == b) || cb.connections.iter().any(|c| c == a)
}

fn first_step_toward(snap: &Snapshot, from: &str, to: &str) -> Option<String> {
    if locations_adjacent(snap, from, to) {
        return Some(to.to_string());
    }
    let card = snap.data.board.cards.get(from)?;
    // Thin: pick any connection (deterministic: sorted) that exists.
    let mut cons = card.connections.clone();
    cons.sort();
    cons.into_iter().next()
}

/// After a successful location move: rules auto-engage hole fill + optional mounts
/// still registered on [`TIMING_COLOCATION`] (none by default) + unrevealed reveal.
pub fn after_location_move(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    destination_location_id: &str,
    mover_id: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    after_location_move_with_clues(
        snap,
        rt,
        table,
        destination_location_id,
        mover_id,
        defs,
        blanks,
        0,
    )
}

/// Like [`after_location_move`], then nest reveal_location if investigator enters unrevealed (23 #5).
pub fn after_location_move_with_clues(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    destination_location_id: &str,
    mover_id: &str,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    unrevealed_clue_count: i32,
) -> Result<FireReport, MountError> {
    // Base rules: fill auto-engage holes at destination (not a colocation nest anchor).
    let auto = after_created_at(
        snap,
        rt,
        defs,
        blanks,
        &[destination_location_id.to_string()],
        &crate::prey::WhoPick::default(),
        None,
    )
    .map_err(MountError::AutoEngage)?;

    let mut report = fire(
        snap,
        rt,
        table,
        &FireContext {
            timing: TIMING_COLOCATION.into(),
            location_id: Some(destination_location_id.into()),
            mover_id: Some(mover_id.into()),
            ..FireContext::default()
        },
        defs,
        blanks,
    )?;
    if !auto.engaged.is_empty() {
        report.fired.push("rules.auto_engage".into());
        report.engage_reports.extend(auto.engaged);
    }
    let reveal = crate::location::maybe_reveal_on_enter(
        snap,
        rt,
        destination_location_id,
        mover_id,
        unrevealed_clue_count,
    )
    .map_err(|e| MountError::Seq(crate::seq::SeqError::Halt(format!("reveal:{e:?}"))))?;
    if reveal.revealed {
        report.fired.push("rules.reveal_location".into());
    }
    Ok(report)
}

/// Enemy phase 3.2: emit ENEMY_3_2 and fire Hunter (etc.) mounts; then colocation if moved.
pub fn fire_enemy_3_2(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<FireReport, MountError> {
    let mut report = fire(
        snap,
        rt,
        table,
        &FireContext {
            timing: TIMING_ENEMY_3_2.into(),
            ..FireContext::default()
        },
        defs,
        blanks,
    )?;
    // Hunter moves establish colocation — fire auto-engage via same mount table.
    let moved = report.hunter_moved.clone();
    for enemy_id in moved {
        if let Some(loc) = snap.location_of(&enemy_id).cloned() {
            let sub = after_location_move(snap, rt, table, &loc, &enemy_id, defs, blanks)?;
            report.engage_reports.extend(sub.engage_reports);
            report.fired.extend(sub.fired);
            report.considered.extend(sub.considered);
        }
    }
    Ok(report)
}

/// Move then unified colocation fire (action / effect entry).
pub fn effect_move_then_mounts(
    snap: Snapshot,
    rt: &mut SeqRuntime,
    table: &MountTable,
    spec: &MoveSpec,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
) -> Result<(Snapshot, action::ActionReport, FireReport), MountError> {
    let (snap, move_rep) = action::effect_move(snap, spec).map_err(MountError::Action)?;
    if !move_rep.moved {
        return Ok((snap, move_rep, FireReport::default()));
    }
    let mut snap = snap;
    let fire_rep = after_location_move(
        &mut snap,
        rt,
        table,
        &spec.destination_location_id,
        &spec.subject_id,
        defs,
        blanks,
    )?;
    Ok((snap, move_rep, fire_rep))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::world::{Board, Card, CardType, Face, Region, Seat};
    use std::collections::{BTreeMap, BTreeSet};

    fn loc(id: &str, links: &[&str]) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Location,
            owner_id: "scenario".into(),
            controller_id: "scenario".into(),
            face: Face::A,
            exhausted: false,
            connections: links.iter().map(|s| (*s).into()).collect(),
        }
    }

    fn inv(id: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Investigator,
            owner_id: "P1".into(),
            controller_id: id.into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn enemy(id: &str) -> Card {
        Card {
            id: id.into(),
            definition_id: id.into(),
            card_type: CardType::Enemy,
            owner_id: "encounter".into(),
            controller_id: "encounter".into(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }

    fn colocation_snap() -> (Snapshot, DefinitionTable) {
        let mut cards = BTreeMap::new();
        cards.insert("L1".into(), loc("L1", &["L2"]));
        cards.insert("L2".into(), loc("L2", &["L1"]));
        cards.insert("inv1".into(), inv("inv1"));
        cards.insert("E1".into(), enemy("E1"));
        let mut regions = BTreeMap::new();
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "on2".into(),
            Region {
                id: "on2".into(),
                place: "on".into(),
                host_card_id: "L2".into(),
                card_ids: vec!["E1".into()],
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
        let mut seats = BTreeMap::new();
        seats.insert("inv1".into(), Seat::fresh(3));
        let mut snap = Snapshot::default();
        snap.data.board = Board { cards, regions };
        snap.data.seats = seats;
        let mut defs = DefinitionTable::default();
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["hunter".into()]),
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    #[test]
    fn keyword_hunter_mounts_on_enemy_3_2_only() {
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        mount_keyword_hunter(&mut table, "E1");
        assert_eq!(table.for_timing(TIMING_COLOCATION).len(), 0);
        assert_eq!(table.for_timing(TIMING_ENEMY_3_2).len(), 1);
    }

    #[test]
    fn move_into_enemy_rules_auto_engage_fills_hole() {
        let (snap, defs) = colocation_snap();
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        let mut rt = SeqRuntime::new();
        let (out, move_rep, fire_rep) = effect_move_then_mounts(
            snap,
            &mut rt,
            &table,
            &MoveSpec {
                subject_id: "inv1".into(),
                from_region: "on1".into(),
                to_region: "on2".into(),
                destination_location_id: "L2".into(),
                kind: MoveKind::Move,
            },
            &defs,
            None,
        )
        .unwrap();
        assert!(move_rep.moved);
        assert!(fire_rep.fired.iter().any(|id| id == "rules.auto_engage"));
        assert!(out.is_engaged_with("E1", "inv1"));
        assert!(rt.stack.is_empty());
    }

    #[test]
    fn hunter_mount_fires_on_enemy_3_2_then_auto_engage() {
        let (mut snap, defs) = colocation_snap();
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        mount_keyword_hunter(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let report = fire_enemy_3_2(&mut snap, &mut rt, &table, &defs, None).unwrap();
        assert!(report.hunter_moved.iter().any(|id| id == "E1"));
        assert!(snap.is_engaged_with("E1", "inv1"));
        assert!(report.fired.iter().any(|id| id == "rules.auto_engage"));
        assert!(snap
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn aloof_block_skips_auto_engage_hole_fill() {
        use crate::engage::register_block_auto_engage;
        let (snap, defs) = colocation_snap();
        let snap = register_block_auto_engage(snap, "E1", "aloof_E1", "E1").unwrap();
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        let mut rt = SeqRuntime::new();
        let (out, _, fire_rep) = effect_move_then_mounts(
            snap,
            &mut rt,
            &table,
            &MoveSpec {
                subject_id: "inv1".into(),
                from_region: "on1".into(),
                to_region: "on2".into(),
                destination_location_id: "L2".into(),
                kind: MoveKind::Move,
            },
            &defs,
            None,
        )
        .unwrap();
        assert!(!out.is_engaged_with("E1", "inv1"));
        assert!(!fire_rep.engage_reports.iter().any(|r| r.engaged));
    }

    #[test]
    fn patrol_mount_steps_toward_target_on_enemy_3_2() {
        let (mut snap, mut defs) = colocation_snap();
        // E1 on L2; patrol toward L1.
        defs.insert(
            "E1",
            PrintedProfile {
                keywords: BTreeSet::from(["patrol".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut table = MountTable::new();
        mount_rules_builtins(&mut table);
        mount_keyword_patrol(&mut table, "E1", "L1");
        let mut rt = SeqRuntime::new();
        let report = fire_enemy_3_2(&mut snap, &mut rt, &table, &defs, None).unwrap();
        assert!(report.patrol_moved.iter().any(|id| id == "E1"));
        assert!(snap
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn surge_mount_redraws_after_encounter_card() {
        use crate::encounter::{draw_encounter, EncounterCardFlags, EncounterDrawSpec};
        let mut cards = BTreeMap::new();
        cards.insert("L1".into(), loc("L1", &[]));
        cards.insert("inv1".into(), inv("inv1"));
        for id in ["T1", "T2"] {
            cards.insert(
                id.into(),
                Card {
                    id: id.into(),
                    definition_id: id.into(),
                    card_type: CardType::Treachery,
                    owner_id: "encounter".into(),
                    controller_id: "encounter".into(),
                    face: Face::A,
                    exhausted: false,
                    connections: Vec::new(),
                },
            );
        }
        let mut regions = BTreeMap::new();
        regions.insert(
            "enc_deck".into(),
            Region {
                id: "enc_deck".into(),
                place: "encounter_deck".into(),
                card_ids: vec!["T1".into(), "T2".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "enc_discard".into(),
            Region {
                id: "enc_discard".into(),
                place: "encounter_discard".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "limbo".into(),
            Region {
                id: "limbo".into(),
                place: "limbo".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "transit".into(),
            Region {
                id: "transit".into(),
                place: "transit".into(),
                ..Region::default()
            },
        );
        regions.insert(
            "on1".into(),
            Region {
                id: "on1".into(),
                place: "on".into(),
                host_card_id: "L1".into(),
                card_ids: vec!["inv1".into()],
                ..Region::default()
            },
        );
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
        let mut defs = DefinitionTable::default();
        defs.insert(
            "T1",
            PrintedProfile {
                keywords: BTreeSet::from(["surge".into()]),
                ..PrintedProfile::default()
            },
        );
        let mut table = MountTable::new();
        mount_keyword_surge(
            &mut table,
            "T1",
            "inv1",
            "enc_deck",
            "enc_discard",
            "transit",
        );
        let mut rt = SeqRuntime::new();
        let (out, rep) = draw_encounter(
            snap,
            &mut rt,
            &EncounterDrawSpec {
                drawer_id: "inv1".into(),
                deck_region: "enc_deck".into(),
                discard_region: "enc_discard".into(),
                transit_region: "transit".into(),
                amount: 1,
            },
            &|_| EncounterCardFlags::default(),
            &defs,
            None,
            Some(&table),
        )
        .unwrap();
        let after = &rep.cards[0].after_mounts;
        assert!(after.iter().any(|id| id == "keyword.surge.T1"));
        // Unredirected treacheries stay in hand; limbo cleanup skips.
        assert!(!after.iter().any(|id| id == MOUNT_LIMBO_CLEANUP));
        assert!(out
            .data
            .board
            .regions
            .get("hand1")
            .unwrap()
            .card_ids
            .contains(&"T1".into()));
        // Surge nested a second draw → T2 also stays in hand.
        assert!(out
            .data
            .board
            .regions
            .get("hand1")
            .unwrap()
            .card_ids
            .contains(&"T2".into()));
    }

    #[test]
    fn limbo_cleanup_mount_discards_still_limbo_skips_when_left() {
        let mut snap = Snapshot::default();
        snap.data.board.cards.insert(
            "T1".into(),
            Card {
                id: "T1".into(),
                definition_id: "T1".into(),
                card_type: CardType::Treachery,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "limbo".into(),
            Region {
                id: "limbo".into(),
                place: "limbo".into(),
                card_ids: vec!["T1".into()],
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "enc_discard".into(),
            Region {
                id: "enc_discard".into(),
                place: "encounter_discard".into(),
                ..Region::default()
            },
        );
        snap.data.board.regions.insert(
            "hand1".into(),
            Region {
                id: "hand1".into(),
                place: "hand".into(),
                host_card_id: "inv1".into(),
                ..Region::default()
            },
        );
        let defs = DefinitionTable::default();
        let mut rt = SeqRuntime::new();
        let rep = fire_after_card_settle(
            &mut snap,
            &mut rt,
            None,
            "T1",
            Some("enc_discard"),
            None,
            &defs,
            None,
        )
        .unwrap();
        assert_eq!(rep.limbo_discarded, vec!["T1".to_string()]);
        assert!(rep.fired.iter().any(|id| id == MOUNT_LIMBO_CLEANUP));
        assert!(snap
            .data
            .board
            .regions
            .get("enc_discard")
            .unwrap()
            .card_ids
            .contains(&"T1".into()));
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == TIMING_AFTER_CARD_SETTLE));
        assert_eq!(
            rt.bus.events.iter().find(|e| e.sequence_id == TIMING_AFTER_CARD_SETTLE)
                .and_then(|e| e.priority),
            Some(settle_pri::LIMBO_CLEANUP)
        );

        // Already left limbo / transit (e.g. Hidden in hand) → skip.
        snap.data.board.cards.insert(
            "T2".into(),
            Card {
                id: "T2".into(),
                definition_id: "T2".into(),
                card_type: CardType::Treachery,
                owner_id: "encounter".into(),
                controller_id: "encounter".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data
            .board
            .regions
            .get_mut("hand1")
            .unwrap()
            .card_ids
            .push("T2".into());
        let mut rt2 = SeqRuntime::new();
        let skip = fire_after_card_settle(
            &mut snap,
            &mut rt2,
            None,
            "T2",
            Some("enc_discard"),
            None,
            &defs,
            None,
        )
        .unwrap();
        assert!(skip.limbo_discarded.is_empty());
        assert!(skip.skipped.iter().any(|id| id == MOUNT_LIMBO_CLEANUP));
        assert!(snap
            .data
            .board
            .regions
            .get("hand1")
            .unwrap()
            .card_ids
            .contains(&"T2".into()));
    }

    #[test]
    fn fire_drains_mounts_by_framework_priority() {
        let mut table = MountTable::new();
        table.insert(Mount {
            id: "low".into(),
            timing: "t".into(),
            priority: 40,
            source: MountSource::RulesBuiltin,
            body: MountBody::Trace,
            subject_id: None,
        });
        table.insert(Mount {
            id: "high".into(),
            timing: "t".into(),
            priority: 90,
            source: MountSource::RulesBuiltin,
            body: MountBody::Trace,
            subject_id: None,
        });
        table.insert(Mount {
            id: "mid".into(),
            timing: "t".into(),
            priority: 80,
            source: MountSource::RulesBuiltin,
            body: MountBody::Trace,
            subject_id: None,
        });
        let mut snap = Snapshot::default();
        let mut rt = SeqRuntime::new();
        let defs = DefinitionTable::default();
        let rep = fire(
            &mut snap,
            &mut rt,
            &table,
            &FireContext {
                timing: "t".into(),
                ..FireContext::default()
            },
            &defs,
            None,
        )
        .unwrap();
        assert_eq!(rep.fired, vec!["high", "mid", "low"]);
        assert_eq!(rep.considered, vec!["high", "mid", "low"]);
        assert_eq!(rt.bus.events[0].priority, Some(90));
    }

    #[test]
    fn elusive_flees_after_enemy_attack_from_threat() {
        use crate::intent::{engagement_relation, Intent};
        let (mut snap, defs) = colocation_snap();
        // Put E1 in inv1 threat at L1; L2 empty adjacent.
        let (snap2, _) = commit(
            snap,
            &[
                Intent::MoveCard {
                    card_id: "E1".into(),
                    from_region: "on2".into(),
                    to_region: "threat".into(),
                },
                Intent::FactInsert {
                    relation: engagement_relation("eng1", "E1", "E1", "inv1"),
                },
            ],
        )
        .unwrap();
        snap = snap2;
        let mut table = MountTable::new();
        mount_keyword_elusive(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep =
            fire_after_enemy_attack(&mut snap, &mut rt, &table, "E1", &defs, None).unwrap();
        assert!(rep.elusive_fled.iter().any(|id| id == "E1"));
        assert!(!snap.is_engaged_with("E1", "inv1"));
        assert!(snap.data.board.cards.get("E1").unwrap().exhausted);
        // Prefer empty adjacent L2.
        assert!(snap
            .data
            .board
            .regions
            .get("on2")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
        assert!(!snap
            .data
            .board
            .regions
            .get("threat")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn elusive_was_attacked_path_exhausts_even_without_exit() {
        let (mut snap, defs) = colocation_snap();
        // Only L1 with inv+E1 on same location; give L1 no connections → nowhere to flee.
        snap.data.board.cards.get_mut("L1").unwrap().connections.clear();
        snap.data.board.regions.get_mut("on1").unwrap().card_ids = vec!["inv1".into(), "E1".into()];
        snap.data.board.regions.get_mut("on2").unwrap().card_ids.clear();
        let mut table = MountTable::new();
        mount_keyword_elusive(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep =
            fire_after_was_attacked(&mut snap, &mut rt, &table, "E1", &defs, None).unwrap();
        assert!(rep.elusive_fled.iter().any(|id| id == "E1"));
        assert!(snap.data.board.cards.get("E1").unwrap().exhausted);
        assert!(snap
            .data
            .board
            .regions
            .get("on1")
            .unwrap()
            .card_ids
            .contains(&"E1".into()));
    }

    #[test]
    fn elusive_exhausted_skips() {
        let (mut snap, defs) = colocation_snap();
        snap.data.board.cards.get_mut("E1").unwrap().exhausted = true;
        let mut table = MountTable::new();
        mount_keyword_elusive(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep =
            fire_after_enemy_attack(&mut snap, &mut rt, &table, "E1", &defs, None).unwrap();
        assert!(rep.elusive_fled.is_empty());
        assert!(rep.skipped.iter().any(|id| id.contains("elusive")));
    }

    fn snap_colocation_for_post_st7(exhausted: bool) -> Snapshot {
        let (mut snap, _) = colocation_snap();
        snap.data.board.regions.get_mut("on1").unwrap().card_ids =
            vec!["inv1".into(), "E1".into()];
        snap.data.board.regions.get_mut("on2").unwrap().card_ids.clear();
        snap.data.board.cards.get_mut("E1").unwrap().exhausted = exhausted;
        // Tokens host for damage.
        snap.data.board.regions.insert(
            "tok".into(),
            crate::world::Region {
                id: "tok".into(),
                place: "tokens".into(),
                host_card_id: "inv1".into(),
                ..crate::world::Region::default()
            },
        );
        snap
    }

    #[test]
    fn retaliate_fires_from_mount_not_keyword_reread() {
        let mut snap = snap_colocation_for_post_st7(false);
        let defs = DefinitionTable::default(); // no printed retaliate keyword
        let mut table = MountTable::new();
        mount_keyword_retaliate(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep = fire_post_st7_fail(
            &mut snap, &mut rt, &table, "E1", "inv1", "combat", false, 2, &defs, None,
        )
        .unwrap();
        assert_eq!(rep.retaliate_alert.len(), 1);
        assert_eq!(rep.retaliate_alert[0].0, AttackKind::Retaliate);
        assert_eq!(rep.retaliate_alert[0].1.damage_dealt, 2);
        assert_eq!(snap.token_on_card("inv1", "damage"), 2);
    }

    #[test]
    fn alert_fires_without_engagement() {
        let mut snap = snap_colocation_for_post_st7(false);
        let defs = DefinitionTable::default();
        let mut table = MountTable::new();
        mount_keyword_alert(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep = fire_post_st7_fail(
            &mut snap, &mut rt, &table, "E1", "inv1", "agility", false, 1, &defs, None,
        )
        .unwrap();
        assert_eq!(rep.retaliate_alert.len(), 1);
        assert_eq!(rep.retaliate_alert[0].0, AttackKind::Alert);
        assert_eq!(snap.token_on_card("inv1", "damage"), 1);
    }

    #[test]
    fn no_mount_means_no_retaliate_even_if_defs_had_keyword() {
        use crate::characteristic::PrintedProfile;
        let mut snap = snap_colocation_for_post_st7(false);
        let mut defs = DefinitionTable::default();
        let mut keywords = std::collections::BTreeSet::new();
        keywords.insert("retaliate".into());
        defs.insert(
            "E1",
            PrintedProfile {
                keywords,
                ..PrintedProfile::default()
            },
        );
        let table = MountTable::new(); // not mounted
        let mut rt = SeqRuntime::new();
        let rep = fire_post_st7_fail(
            &mut snap, &mut rt, &table, "E1", "inv1", "combat", false, 2, &defs, None,
        )
        .unwrap();
        assert!(rep.retaliate_alert.is_empty());
        assert_eq!(snap.token_on_card("inv1", "damage"), 0);
    }

    #[test]
    fn exhausted_skips_retaliate_mount() {
        let mut snap = snap_colocation_for_post_st7(true);
        let defs = DefinitionTable::default();
        let mut table = MountTable::new();
        mount_keyword_retaliate(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep = fire_post_st7_fail(
            &mut snap, &mut rt, &table, "E1", "inv1", "combat", false, 2, &defs, None,
        )
        .unwrap();
        assert!(rep.retaliate_alert.is_empty());
        assert!(rep.skipped.iter().any(|id| id.contains("retaliate")));
    }

    #[test]
    fn success_skips_post_st7_without_firing() {
        let mut snap = snap_colocation_for_post_st7(false);
        let defs = DefinitionTable::default();
        let mut table = MountTable::new();
        mount_keyword_retaliate(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep = fire_post_st7_fail(
            &mut snap, &mut rt, &table, "E1", "inv1", "combat", true, 2, &defs, None,
        )
        .unwrap();
        assert!(rep.retaliate_alert.is_empty());
        assert!(rep.fired.is_empty());
        assert_eq!(snap.token_on_card("inv1", "damage"), 0);
    }

    #[test]
    fn wrong_skill_skips_retaliate() {
        let mut snap = snap_colocation_for_post_st7(false);
        let defs = DefinitionTable::default();
        let mut table = MountTable::new();
        mount_keyword_retaliate(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep = fire_post_st7_fail(
            &mut snap, &mut rt, &table, "E1", "inv1", "agility", false, 2, &defs, None,
        )
        .unwrap();
        assert!(rep.retaliate_alert.is_empty());
    }

    fn snap_with_agenda() -> Snapshot {
        let mut snap = snap_colocation_for_post_st7(false);
        snap.data.board.cards.insert(
            "agenda1".into(),
            Card {
                id: "agenda1".into(),
                definition_id: "agenda1".into(),
                card_type: CardType::Agenda,
                owner_id: "scenario".into(),
                controller_id: "scenario".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
        snap.data.board.regions.insert(
            "agenda_tok".into(),
            Region {
                id: "agenda_tok".into(),
                place: "tokens".into(),
                host_card_id: "agenda1".into(),
                ..Region::default()
            },
        );
        snap.data.framework.current_agenda_id = "agenda1".into();
        snap
    }

    #[test]
    fn doomed_places_agenda_doom_from_mount() {
        let mut snap = snap_with_agenda();
        let defs = DefinitionTable::default(); // no printed doomed
        let mut table = MountTable::new();
        mount_keyword_doomed(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep = fire_on_defeat(&mut snap, &mut rt, &table, "E1", &defs, None).unwrap();
        assert_eq!(rep.doomed_placed, vec!["E1".to_string()]);
        assert_eq!(snap.token_on_card("agenda1", "doom"), 1);
        assert!(rt
            .bus
            .events
            .iter()
            .any(|e| e.sequence_id == TIMING_ON_DEFEAT));
    }

    #[test]
    fn no_doomed_mount_skips_even_with_printed_keyword() {
        use crate::characteristic::PrintedProfile;
        let mut snap = snap_with_agenda();
        let mut defs = DefinitionTable::default();
        let mut keywords = std::collections::BTreeSet::new();
        keywords.insert("doomed".into());
        defs.insert(
            "E1",
            PrintedProfile {
                keywords,
                ..PrintedProfile::default()
            },
        );
        let table = MountTable::new();
        let mut rt = SeqRuntime::new();
        let rep = fire_on_defeat(&mut snap, &mut rt, &table, "E1", &defs, None).unwrap();
        assert!(rep.doomed_placed.is_empty());
        assert_eq!(snap.token_on_card("agenda1", "doom"), 0);
    }

    #[test]
    fn other_enemy_trigger_skips_doomed_mount() {
        let mut snap = snap_with_agenda();
        let defs = DefinitionTable::default();
        let mut table = MountTable::new();
        mount_keyword_doomed(&mut table, "E1");
        let mut rt = SeqRuntime::new();
        let rep = fire_on_defeat(&mut snap, &mut rt, &table, "E2", &defs, None).unwrap();
        assert!(rep.doomed_placed.is_empty());
        assert!(rep.skipped.iter().any(|id| id.contains("doomed")));
        assert_eq!(snap.token_on_card("agenda1", "doom"), 0);
    }
}
