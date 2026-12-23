//! Framework step bodies (Setup + Grimoire I–IV shells → real side effects).
//!
//! Cursor [`super::advance`] stays side-effect free; call [`resolve_current_step`]
//! (or [`advance_resolving`]) to run Setup 02 (trauma marks), Setup 03 (Lead),
//! Mythos 1.2–1.4, Investigation 2.2 refill, Enemy 3.2–3.3, Upkeep 4.3–4.5.
//!
//! Mythos 1.3: plain doom ≥ printed threshold (skipped if agenda has Objective)
//! → clear all doom → nest shared [`crate::act_agenda::advance`].
//! Other advance paths (Objective ability, spend-clues, explicit card text) are
//! separate triggers that nest the same flip core — not folded condition queries.
//!
//! Mythos 1.4: player-order each investigator → nest/run `draw_encounter` amount=1
//! (design/02 §5.2 · 15 §17.7). Framework resolve processes **one** drawer per
//! call; when more remain, opens `PW_MYTHOS_AFTER_ENCOUNTER_DRAW` (thin: host
//! may silent-close). Batch helper [`draw_encounter_each`] still draws all.
//!
//! Enemy 3.2: fire Hunter/Patrol mounts via [`crate::mount::fire_enemy_3_2`]
//! (keyword → mount table; no base-rule keyword-string gate).
//! Enemy 3.3: one investigator's engaged attacks per resolve; when more remain,
//! opens `PW_ENEMY_BETWEEN_ATTACKS` (same thin close).
//!
//! Investigation 2.2: refill Seat actions (standard 3); turn rotation is
//! confirm / auto-detect on the 2.2.1 Initiation window — not a thick loop body.

use crate::act_agenda::{
    advance as act_agenda_advance, clear_all_doom, mythos_doom_threshold_met, ActAgendaError,
    ActAgendaKind, ActAgendaPlaces, AdvanceReport,
};
use crate::attack::{
    perform_attack, ready_engaged_enemies, AttackError, AttackKind, AttackReport, AttackSpec,
};
use crate::campaign::{apply_setup_trauma, ApplyTraumaReport, CampaignError};
use crate::characteristic::{BlankTable, DefinitionTable};
use crate::draw::{draw_investigator, DrawError, DrawInvestigatorSpec};
use crate::eligibility::{hand_discard_candidates, HandDiscardMode};
use crate::encounter::{
    draw_encounter, EncounterCardFlags, EncounterDrawReport, EncounterDrawSpec, EncounterError,
};
use crate::intent::{commit, Intent};
use crate::lead::{setup_choose_lead_random, LeadError, LeadReport};
use crate::mount::{fire_enemy_3_2, FireReport, MountError, MountTable};
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{Snapshot, TOKEN_SUPPLY};
use crate::zone::{place_is_in_play, zone_move, ZoneError};
use std::collections::BTreeMap;

use super::{cursor, sync_player_order, FrameworkError, FwStep};

/// Standard investigator action budget at turn begin (design/37 · INV 2.2).
pub const BASE_ACTIONS: i32 = 3;

/// Per-investigator places for upkeep draw / resource / hand-size.
#[derive(Clone, Debug)]
pub struct InvestigatorStepPlaces {
    pub investigator_id: String,
    pub player_id: String,
    pub deck_region: String,
    pub discard_region: String,
    pub hand_region: String,
    /// Investigator tokens (horror from empty-deck shuffle). Empty → skip horror.
    pub tokens_region: String,
    /// Player `resource_pool` region id.
    pub resource_pool_region: String,
    /// Hand-size limit (Grimoire default 8).
    pub hand_limit: i32,
}

impl InvestigatorStepPlaces {
    pub fn with_defaults(
        investigator_id: impl Into<String>,
        player_id: impl Into<String>,
        deck: impl Into<String>,
        discard: impl Into<String>,
        hand: impl Into<String>,
        tokens: impl Into<String>,
        resource_pool: impl Into<String>,
    ) -> Self {
        Self {
            investigator_id: investigator_id.into(),
            player_id: player_id.into(),
            deck_region: deck.into(),
            discard_region: discard.into(),
            hand_region: hand.into(),
            tokens_region: tokens.into(),
            resource_pool_region: resource_pool.into(),
            hand_limit: 8,
        }
    }
}

/// Encounter deck places + card flags for Mythos 1.4.
#[derive(Clone, Debug, Default)]
pub struct EncounterStepPlaces {
    pub deck_region: String,
    pub discard_region: String,
    /// Draw / enter-hand collection zone.
    pub transit_region: String,
    /// Non-draw procedure hold zone (reverse settlement, play).
    pub limbo_region: String,
    /// Card id → flags (missing → default empty flags).
    pub flags: std::collections::BTreeMap<String, EncounterCardFlags>,
    pub defs: DefinitionTable,
    pub blanks: BlankTable,
    pub mounts: MountTable,
}

/// Bindings for framework step side effects (caller-owned places / thresholds).
#[derive(Clone, Debug, Default)]
pub struct StepCtx {
    /// Agenda card `tokens` region (Mythos 1.2 doom lands here).
    pub agenda_tokens_region: String,
    /// Printed doom threshold (catalog). ≤0 → Mythos 1.3 never auto-advances.
    pub agenda_threshold: i32,
    /// Current agenda has `Objective –` requirements → 1.3 skips; Objective ability fires instead.
    pub agenda_has_objective: bool,
    /// Shared Act/Agenda flip places (1.3 nest `seq.act_agenda.advance`).
    pub act_agenda: ActAgendaPlaces,
    /// Player order for 1.4 / 3.3 / 4.4 / 4.5.
    pub investigators: Vec<InvestigatorStepPlaces>,
    /// Thin enemy damage lookup key → printed damage (3.3).
    pub enemy_damage: std::collections::BTreeMap<String, i32>,
    /// Thin enemy horror lookup key → printed horror (3.3).
    pub enemy_horror: std::collections::BTreeMap<String, i32>,
    /// Mythos 1.4 encounter deck bindings (empty regions → 1.4 no-op / error).
    pub encounter: EncounterStepPlaces,
    /// Enemy 3.2: Hunter/Patrol (+ post-move colocation) mounts. Host expands
    /// keywords into this table; base rules only fire mounts.
    pub mounts: MountTable,
    /// Printed profiles: Enemy 3.2 pathing + hand-size Eligibility / keyword mounts.
    pub defs: DefinitionTable,
    /// Blank overlay for 3.2 characteristic queries (optional; empty = none).
    pub blanks: BlankTable,
    /// SETUP_03 Lead random seed (thin; no PI ask this wave).
    pub lead_seed: u64,
    /// SETUP_02: investigator_id → (physical trauma → damage, mental → horror).
    /// Host projects from [`crate::campaign::trauma_marks_for_setup`].
    pub setup_trauma: BTreeMap<String, (i32, i32)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepBodyReport {
    pub step: String,
    pub doom_placed: bool,
    pub agenda_advanced: bool,
    pub doom_cleared: i32,
    pub agenda_flipped: bool,
    pub agenda_promoted: String,
    pub agenda_back_settled: bool,
    pub cards_readied: Vec<String>,
    pub draws: Vec<(String, i32)>,
    pub resources_gained: Vec<(String, i32)>,
    pub hand_discards: Vec<(String, Vec<String>)>,
    pub attacks: Vec<AttackReport>,
    /// Mythos 1.4: (drawer_id, drawn card ids).
    pub encounter_draws: Vec<(String, Vec<String>)>,
    /// Investigation 2.2: investigator whose turn just began (actions refilled).
    pub turn_started: Option<String>,
    /// Investigation 2.2.2: (investigator, forfeited actions).
    pub actions_forfeited: Option<(String, i32)>,
    /// SETUP_03: Lead assignment report.
    pub lead: Option<LeadReport>,
    /// SETUP_02: trauma → damage/horror placement report.
    pub trauma_applied: Option<ApplyTraumaReport>,
    /// Enemy 3.2: Hunter/Patrol fire report (empty mounts → default fire report).
    pub enemy_3_2: Option<FireReport>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepBodyError {
    Framework(FrameworkError),
    MissingAgendaTokens(String),
    MissingRegion(String),
    MissingEncounterPlaces,
    Campaign(CampaignError),
    Commit(crate::intent::CommitError),
    Zone(ZoneError),
    Seq(SeqError),
    Draw(DrawError),
    Attack(AttackError),
    Encounter(EncounterError),
    ActAgenda(ActAgendaError),
    Lead(LeadError),
    Mount(MountError),
}

impl From<FrameworkError> for StepBodyError {
    fn from(e: FrameworkError) -> Self {
        Self::Framework(e)
    }
}

/// Mythos 1.2 — nest `seq.mythos.place_doom`: +1 doom on current agenda.
pub fn place_mythos_doom(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    agenda_tokens_region: &str,
) -> Result<bool, StepBodyError> {
    if agenda_tokens_region.is_empty()
        || !snap.data.board.regions.contains_key(agenda_tokens_region)
    {
        return Err(StepBodyError::MissingAgendaTokens(
            agenda_tokens_region.into(),
        ));
    }
    let region = agenda_tokens_region.to_string();
    let nested = rt.nest(
        snap,
        Trigger::new("seq.mythos.place_doom"),
        RunOpts::default(),
        |snap, _rt| {
            let intents = [Intent::TransferToken {
                token_type: "doom".into(),
                amount: 1,
                from_region: TOKEN_SUPPLY.into(),
                to_region: region.clone(),
            }];
            match commit(snap.clone(), &intents) {
                Ok((next, _)) => {
                    *snap = next;
                    Ok(true)
                }
                Err(e) => Err(SeqError::Halt(format!("place_doom:{e:?}"))),
            }
        },
    );
    match nested {
        Ok(v) => Ok(v),
        Err(SeqError::Cancelled) => Ok(false),
        Err(e) => Err(StepBodyError::Seq(e)),
    }
}

/// Mythos 1.3 — built-in doom-threshold entry → agenda prelude + shared advance.
///
/// 1. [`mythos_doom_threshold_met`] (plain compare; Objective → skip)  
/// 2. Clear **all** doom in play (agenda-entry prelude)  
/// 3. Nest [`act_agenda_advance`] / `seq.act_agenda.advance`
pub fn check_doom_threshold(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    printed_threshold: i32,
    agenda_has_objective: bool,
    places: &ActAgendaPlaces,
) -> Result<(bool, i32, AdvanceReport), StepBodyError> {
    if !mythos_doom_threshold_met(snap, printed_threshold, agenda_has_objective) {
        return Ok((false, 0, AdvanceReport::default()));
    }
    let (next, cleared) = clear_all_doom(snap.clone()).map_err(StepBodyError::Commit)?;
    *snap = next;
    let rep = act_agenda_advance(snap, rt, ActAgendaKind::Agenda, places)
        .map_err(StepBodyError::ActAgenda)?;
    Ok((rep.advanced, cleared, rep))
}

/// Mythos 1.4 — each investigator draws 1 encounter card (player order).
///
/// Delegates to [`draw_encounter`] (`seq.draw.encounter` kernel) with `amount = 1`.
/// Surge recursion stays inside that kernel; this step does not push a second outer draw.
pub fn draw_encounter_each(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    investigator_order: &[String],
    places: &EncounterStepPlaces,
) -> Result<Vec<(String, EncounterDrawReport)>, StepBodyError> {
    if places.deck_region.is_empty()
        || places.discard_region.is_empty()
        || places.transit_region.is_empty()
    {
        return Err(StepBodyError::MissingEncounterPlaces);
    }
    for rid in [
        &places.deck_region,
        &places.discard_region,
        &places.transit_region,
    ] {
        if !snap.data.board.regions.contains_key(rid) {
            return Err(StepBodyError::MissingRegion(rid.clone()));
        }
    }

    let mut out = Vec::new();
    for drawer_id in investigator_order {
        let flags_map = places.flags.clone();
        let spec = EncounterDrawSpec {
            drawer_id: drawer_id.clone(),
            deck_region: places.deck_region.clone(),
            discard_region: places.discard_region.clone(),
            transit_region: places.transit_region.clone(),
            amount: 1,
        };
        let blanks = Some(&places.blanks);
        let mounts = Some(&places.mounts);
        // Prefer nest when a parent frame is open; otherwise top-level run.
        let nested = if rt.stack.depth() > 0 {
            rt.nest(
                snap,
                Trigger::new("seq.draw.encounter"),
                RunOpts::default(),
                |snap, rt| {
                    draw_encounter(
                        snap.clone(),
                        rt,
                        &spec,
                        &|cid| flags_map.get(cid).cloned().unwrap_or_default(),
                        &places.defs,
                        blanks,
                        mounts,
                    )
                    .map_err(|e| SeqError::Halt(format!("mythos_1_4:{e:?}")))
                },
            )
        } else {
            rt.run(
                snap,
                Trigger::new("seq.draw.encounter"),
                RunOpts::default(),
                |snap, rt| {
                    draw_encounter(
                        snap.clone(),
                        rt,
                        &spec,
                        &|cid| flags_map.get(cid).cloned().unwrap_or_default(),
                        &places.defs,
                        blanks,
                        mounts,
                    )
                    .map_err(|e| SeqError::Halt(format!("mythos_1_4:{e:?}")))
                },
            )
        };
        match nested {
            Ok((next, rep)) => {
                *snap = next;
                out.push((drawer_id.clone(), rep));
            }
            Err(SeqError::Cancelled) => {
                out.push((drawer_id.clone(), EncounterDrawReport::default()));
            }
            Err(e) => return Err(StepBodyError::Seq(e)),
        }
    }
    Ok(out)
}

/// Upkeep 4.3 — ready every exhausted card that is currently in play.
pub fn ready_all_in_play(snap: &mut Snapshot) -> Result<Vec<String>, StepBodyError> {
    let mut readied = Vec::new();
    for region in snap.data.board.regions.values() {
        if !place_is_in_play(&region.place) {
            continue;
        }
        for cid in &region.card_ids {
            if snap
                .data
                .board
                .cards
                .get(cid)
                .map(|c| c.exhausted)
                .unwrap_or(false)
            {
                readied.push(cid.clone());
            }
        }
    }
    readied.sort();
    readied.dedup();
    if readied.is_empty() {
        return Ok(readied);
    }
    let intents: Vec<Intent> = readied
        .iter()
        .map(|id| Intent::SetExhausted {
            card_id: id.clone(),
            exhausted: false,
        })
        .collect();
    let (next, _) = commit(snap.clone(), &intents).map_err(StepBodyError::Commit)?;
    *snap = next;
    Ok(readied)
}

/// Upkeep 4.4 — each investigator draws 1 and gains 1 resource.
pub fn upkeep_draw_and_resource(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    investigators: &[InvestigatorStepPlaces],
) -> Result<(Vec<(String, i32)>, Vec<(String, i32)>), StepBodyError> {
    let transit = snap
        .data
        .board
        .regions
        .iter()
        .find(|(_, r)| r.place == crate::zone::PLACE_TRANSIT)
        .map(|(id, _)| id.clone())
        .ok_or_else(|| StepBodyError::MissingRegion("transit".into()))?;
    let mut draws = Vec::new();
    let mut resources = Vec::new();
    for inv in investigators {
        let spec = DrawInvestigatorSpec {
            investigator_id: inv.investigator_id.clone(),
            deck_region: inv.deck_region.clone(),
            discard_region: inv.discard_region.clone(),
            hand_region: inv.hand_region.clone(),
            transit_region: transit.clone(),
            tokens_region: inv.tokens_region.clone(),
            amount: 1,
            reveal_to_controller: true,
        };
        let (next, rep) =
            draw_investigator(snap.clone(), rt, &spec).map_err(StepBodyError::Draw)?;
        *snap = next;
        draws.push((inv.investigator_id.clone(), rep.drawn.len() as i32));

        if !snap
            .data
            .board
            .regions
            .contains_key(&inv.resource_pool_region)
        {
            return Err(StepBodyError::MissingRegion(
                inv.resource_pool_region.clone(),
            ));
        }
        let intents = [Intent::TransferToken {
            token_type: "resource".into(),
            amount: 1,
            from_region: TOKEN_SUPPLY.into(),
            to_region: inv.resource_pool_region.clone(),
        }];
        let (next, _) = commit(snap.clone(), &intents).map_err(StepBodyError::Commit)?;
        *snap = next;
        resources.push((inv.investigator_id.clone(), 1));
        let _ = &rep;
    }
    Ok((draws, resources))
}

/// Upkeep 4.5 — choose-and-discard until ≤ hand_limit (headless: tail of legal candidates).
///
/// Uses [`HandDiscardMode::Choose`]: discard settle dry-run + printed weakness
/// filter out candidates (Eligibility does **not** read `forbids_*`).
/// Settles via [`zone_move`] so leave-hand Guard remains the hard gate.
pub fn check_hand_size(
    snap: &mut Snapshot,
    investigators: &[InvestigatorStepPlaces],
    defs: &DefinitionTable,
) -> Result<Vec<(String, Vec<String>)>, StepBodyError> {
    let mut all = Vec::new();
    for inv in investigators {
        let limit = if inv.hand_limit > 0 {
            inv.hand_limit
        } else {
            8
        };
        let hand_len = snap
            .data
            .board
            .regions
            .get(&inv.hand_region)
            .ok_or_else(|| StepBodyError::MissingRegion(inv.hand_region.clone()))?
            .card_ids
            .len();
        if !snap
            .data
            .board
            .regions
            .contains_key(&inv.discard_region)
        {
            return Err(StepBodyError::MissingRegion(inv.discard_region.clone()));
        }
        let excess = hand_len as i32 - limit;
        if excess <= 0 {
            all.push((inv.investigator_id.clone(), Vec::new()));
            continue;
        }
        // Choose: validity dry-run (zone_move) + weakness printed fact.
        let legal = hand_discard_candidates(
            snap,
            defs,
            &inv.hand_region,
            &inv.discard_region,
            HandDiscardMode::Choose,
        );
        let discard_ids: Vec<String> = legal
            .iter()
            .rev()
            .take(excess as usize)
            .cloned()
            .collect();
        for cid in &discard_ids {
            let (next, _) = zone_move(
                snap.clone(),
                cid,
                &inv.hand_region,
                &inv.discard_region,
                None,
            )
            .map_err(StepBodyError::Zone)?;
            *snap = next;
        }
        all.push((inv.investigator_id.clone(), discard_ids));
    }
    Ok(all)
}

/// Investigation 2.2 — set Seat `actions_remaining` to the standard budget.
///
/// Thin: deferred Constraints OnTiming (± next-turn) and this-turn Grant
/// overlays are not folded here yet — Seat gets [`BASE_ACTIONS`] only.
pub fn refill_turn_actions(
    snap: &mut Snapshot,
    investigator_id: &str,
) -> Result<i32, StepBodyError> {
    if !snap.data.seats.contains_key(investigator_id) {
        return Err(StepBodyError::Commit(crate::intent::CommitError::MissingSeat(
            investigator_id.into(),
        )));
    }
    let intents = [Intent::SetSeatActions {
        investigator_id: investigator_id.into(),
        actions_remaining: BASE_ACTIONS,
    }];
    let (next, _) = commit(snap.clone(), &intents).map_err(StepBodyError::Commit)?;
    *snap = next;
    Ok(BASE_ACTIONS)
}

/// Investigation 2.2 body — next investigator from remaining, set active, refill.
pub fn start_investigator_turn(snap: &mut Snapshot) -> Result<String, StepBodyError> {
    let next_id = {
        let rem = &mut snap.run.framework.investigators_remaining;
        if rem.is_empty() {
            return Err(StepBodyError::Framework(
                FrameworkError::NoInvestigatorsRemaining,
            ));
        }
        rem.remove(0)
    };
    snap.data.framework.active_investigator_id = next_id.clone();
    refill_turn_actions(snap, &next_id)?;
    Ok(next_id)
}

/// Investigation 2.2.2 — forfeit unused actions on the active seat.
pub fn forfeit_remaining_actions(snap: &mut Snapshot) -> Result<(String, i32), StepBodyError> {
    let id = snap.data.framework.active_investigator_id.clone();
    if id.is_empty() {
        return Ok((id, 0));
    }
    let have = snap
        .data
        .seats
        .get(&id)
        .map(|s| s.actions_remaining)
        .unwrap_or(0);
    if have != 0 {
        let intents = [Intent::SetSeatActions {
            investigator_id: id.clone(),
            actions_remaining: 0,
        }];
        let (next, _) = commit(snap.clone(), &intents).map_err(StepBodyError::Commit)?;
        *snap = next;
    }
    Ok((id, have))
}

/// Enemy 3.3 — each investigator takes attacks from ready engaged enemies.
pub fn resolve_enemy_phase_attacks(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    defs: &DefinitionTable,
    investigator_order: &[String],
    damage_of: &dyn Fn(&str) -> i32,
    horror_of: &dyn Fn(&str) -> i32,
) -> Result<Vec<AttackReport>, StepBodyError> {
    let mut attacks = Vec::new();
    for inv_id in investigator_order {
        let enemies = ready_engaged_enemies(snap, inv_id);
        for enemy_id in enemies {
            let dmg = damage_of(&enemy_id);
            let hor = horror_of(&enemy_id);
            let inv = inv_id.clone();
            let eid = enemy_id.clone();
            let nested = rt.nest(
                snap,
                Trigger::new("seq.attack.enemy_phase"),
                RunOpts::default(),
                |snap, rt| {
                    perform_attack(
                        snap,
                        rt,
                        defs,
                        &AttackSpec::thin_dh(
                            eid.clone(),
                            inv.clone(),
                            AttackKind::EnemyPhase,
                            dmg,
                            hor,
                        ),
                    )
                    .map_err(|e| SeqError::Halt(format!("enemy_3_3:{e:?}")))
                },
            );
            match nested {
                Ok(rep) => attacks.push(rep),
                Err(SeqError::Cancelled) => {}
                Err(e) => return Err(StepBodyError::Seq(e)),
            }
        }
    }
    Ok(attacks)
}

/// Resolve the body for the cursor's current step (no-op for shell-only steps).
pub fn resolve_current_step(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    ctx: &StepCtx,
) -> Result<StepBodyReport, StepBodyError> {
    let step = FwStep::parse(&cursor(snap).step)
        .ok_or_else(|| FrameworkError::UnknownStep(cursor(snap).step.clone()))?;

    // Round bodies: player order from Lead. Setup 03 writes Lead itself — do not
    // wipe cursor order with an empty StepCtx roster beforehand.
    // Sync round order from Lead (1.4 / 3.3 queues were seeded on enter).
    if !step.is_setup() {
        let roster: Vec<String> = ctx
            .investigators
            .iter()
            .map(|i| i.investigator_id.clone())
            .collect();
        let order = crate::lead::player_order_from_lead(snap, &roster, true);
        sync_player_order(snap, &order);
    }

    let mut report = StepBodyReport {
        step: step.as_str().into(),
        ..StepBodyReport::default()
    };
    match step {
        FwStep::Setup02ApplyTrauma => {
            report.trauma_applied = Some(
                apply_setup_trauma(snap, rt, &ctx.setup_trauma)
                    .map_err(StepBodyError::Campaign)?,
            );
        }
        FwStep::Setup03ChooseLeadInvestigator => {
            report.lead = Some(
                setup_choose_lead_random(snap, ctx.lead_seed).map_err(StepBodyError::Lead)?,
            );
        }
        FwStep::Mythos12PlaceDoom => {
            report.doom_placed = place_mythos_doom(snap, rt, &ctx.agenda_tokens_region)?;
        }
        FwStep::Mythos13CheckDoomThreshold => {
            let (adv, cleared, adv_rep) = check_doom_threshold(
                snap,
                rt,
                ctx.agenda_threshold,
                ctx.agenda_has_objective,
                &ctx.act_agenda,
            )?;
            report.agenda_advanced = adv;
            report.doom_cleared = cleared;
            report.agenda_flipped = adv_rep.flipped;
            report.agenda_promoted = adv_rep.promoted_card_id;
            report.agenda_back_settled = adv_rep.back_settled;
        }
        FwStep::Mythos14DrawEncounterEach => {
            // Queue seeded on enter_step; drain one drawer per resolve.
            if let Some(drawer_id) = {
                let rem = &mut snap.run.framework.investigators_remaining;
                if rem.is_empty() {
                    None
                } else {
                    Some(rem.remove(0))
                }
            } {
                let draws =
                    draw_encounter_each(snap, rt, &[drawer_id], &ctx.encounter)?;
                report.encounter_draws = draws
                    .into_iter()
                    .map(|(id, rep)| (id, rep.drawn))
                    .collect();
                // Between investigators: open PW (host may silent-close).
                if !cursor(snap).investigators_remaining.is_empty() {
                    super::open_player_window(snap, "PW_MYTHOS_AFTER_ENCOUNTER_DRAW");
                }
            }
        }
        FwStep::Inv22TurnBegins => {
            let id = start_investigator_turn(snap)?;
            report.turn_started = Some(id);
        }
        FwStep::Inv222TurnEnds => {
            report.actions_forfeited = Some(forfeit_remaining_actions(snap)?);
        }
        FwStep::Enemy32HunterPatrolMove => {
            // Keyword → mount (host); base rules only fire the table.
            let fire = fire_enemy_3_2(
                snap,
                rt,
                &ctx.mounts,
                &ctx.defs,
                Some(&ctx.blanks),
            )
            .map_err(StepBodyError::Mount)?;
            report.enemy_3_2 = Some(fire);
        }
        FwStep::Enemy33EngagedAttacks => {
            if let Some(inv_id) = {
                let rem = &mut snap.run.framework.investigators_remaining;
                if rem.is_empty() {
                    None
                } else {
                    Some(rem.remove(0))
                }
            } {
                let dmg_map = ctx.enemy_damage.clone();
                let hor_map = ctx.enemy_horror.clone();
                report.attacks = resolve_enemy_phase_attacks(
                    snap,
                    rt,
                    &ctx.defs,
                    &[inv_id],
                    &|eid| dmg_map.get(eid).copied().unwrap_or(1),
                    &|eid| hor_map.get(eid).copied().unwrap_or(0),
                )?;
                if !cursor(snap).investigators_remaining.is_empty() {
                    super::open_player_window(snap, "PW_ENEMY_BETWEEN_ATTACKS");
                }
            }
        }
        FwStep::Upkeep43ReadyExhausted => {
            report.cards_readied = ready_all_in_play(snap)?;
        }
        FwStep::Upkeep44DrawAndResource => {
            let (draws, resources) = upkeep_draw_and_resource(snap, rt, &ctx.investigators)?;
            report.draws = draws;
            report.resources_gained = resources;
        }
        FwStep::Upkeep45CheckHandSize => {
            report.hand_discards = check_hand_size(snap, &ctx.investigators, &ctx.defs)?;
        }
        _ => {}
    }
    Ok(report)
}

/// Close window (if any), advance cursor, then resolve the entered step body.
///
/// Syncs player order from `ctx` before advancing so Investigation 2.1 seeding
/// sees the round order (skipped while still in Setup). Action phase must use
/// confirm / auto-detect instead.
pub fn advance_resolving(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    ctx: &StepCtx,
) -> Result<(FwStep, StepBodyReport), StepBodyError> {
    let cur = FwStep::parse(&cursor(snap).step);
    if !cur.map(|s| s.is_setup()).unwrap_or(false) {
        let roster: Vec<String> = ctx
            .investigators
            .iter()
            .map(|i| i.investigator_id.clone())
            .collect();
        let order = crate::lead::player_order_from_lead(snap, &roster, true);
        sync_player_order(snap, &order);
        // If still on 2.1 with empty remaining but order now known, seed before leave.
        if cur == Some(FwStep::Inv21PhaseBegins)
            && cursor(snap).investigators_remaining.is_empty()
            && !order.is_empty()
        {
            snap.run.framework.investigators_remaining = order;
        }
    }
    // Framework / ST PlayerWindow: drive InitiationPool nest fire before leaving
    // the boundary (AHLP-75 · reuse #167). Empty registry → immediate close.
    if crate::skill_test::waiting_player_window(snap)
        || cursor(snap).waiting_player_window
    {
        crate::initiation_pool::drive_player_window(snap, rt)
            .map_err(StepBodyError::Seq)?;
        // Force-clear if pulse did not signal close (should not linger).
        if crate::skill_test::waiting_player_window(snap) {
            crate::skill_test::close_player_window(snap);
        }
        if cursor(snap).waiting_player_window {
            super::close_player_window(snap);
        }
    }
    let next = super::advance(snap)?;
    let report = resolve_current_step(snap, rt, ctx)?;
    Ok((next, report))
}
