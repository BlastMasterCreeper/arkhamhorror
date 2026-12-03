//! Framework step bodies (Grimoire I–IV shells → real side effects).
//!
//! Cursor [`super::advance`] stays side-effect free; call [`resolve_current_step`]
//! (or [`advance_resolving`]) to run Mythos 1.2–1.4, Enemy 3.3, Upkeep 4.3–4.5.
//!
//! Mythos 1.4: player-order each investigator → nest/run `draw_encounter` amount=1
//! (design/02 §5.2 · 15 §17.7). Per-investigator Player Window deferred (thin).

use crate::attack::{
    perform_attack, ready_engaged_enemies, AttackError, AttackKind, AttackReport, AttackSpec,
};
use crate::characteristic::{BlankTable, DefinitionTable};
use crate::draw::{draw_investigator, DrawError, DrawInvestigatorSpec};
use crate::encounter::{
    draw_encounter, EncounterCardFlags, EncounterDrawReport, EncounterDrawSpec, EncounterError,
};
use crate::intent::{commit, Intent};
use crate::mount::MountTable;
use crate::seq::{RunOpts, SeqError, SeqRuntime, Trigger};
use crate::world::{Snapshot, TOKEN_SUPPLY};
use crate::zone::place_is_in_play;

use super::{cursor, FrameworkError, FwStep};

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
    /// Doom threshold; ≤0 → never auto-advance (1.3).
    pub agenda_threshold: i32,
    /// Player order for 1.4 / 3.3 / 4.4 / 4.5.
    pub investigators: Vec<InvestigatorStepPlaces>,
    /// Thin enemy damage lookup key → printed damage (3.3).
    pub enemy_damage: std::collections::BTreeMap<String, i32>,
    /// Mythos 1.4 encounter deck bindings (empty regions → 1.4 no-op / error).
    pub encounter: EncounterStepPlaces,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepBodyReport {
    pub step: String,
    pub doom_placed: bool,
    pub agenda_advanced: bool,
    pub doom_cleared: i32,
    pub cards_readied: Vec<String>,
    pub draws: Vec<(String, i32)>,
    pub resources_gained: Vec<(String, i32)>,
    pub hand_discards: Vec<(String, Vec<String>)>,
    pub attacks: Vec<AttackReport>,
    /// Mythos 1.4: (drawer_id, drawn card ids).
    pub encounter_draws: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepBodyError {
    Framework(FrameworkError),
    MissingAgendaTokens(String),
    MissingRegion(String),
    MissingEncounterPlaces,
    Commit(crate::intent::CommitError),
    Seq(SeqError),
    Draw(DrawError),
    Attack(AttackError),
    Encounter(EncounterError),
}

impl From<FrameworkError> for StepBodyError {
    fn from(e: FrameworkError) -> Self {
        Self::Framework(e)
    }
}

/// Sum of all `doom` token stacks on the board (doom in play).
pub fn doom_in_play(snap: &Snapshot) -> i32 {
    snap.data
        .board
        .regions
        .values()
        .map(|r| r.token_stacks.get("doom").copied().unwrap_or(0))
        .sum()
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

fn clear_all_doom_intents(snap: &Snapshot) -> (Vec<Intent>, i32) {
    let mut intents = Vec::new();
    let mut cleared = 0;
    let mut regions: Vec<(String, i32)> = snap
        .data
        .board
        .regions
        .iter()
        .filter_map(|(id, r)| {
            let n = r.token_stacks.get("doom").copied().unwrap_or(0);
            if n > 0 {
                Some((id.clone(), n))
            } else {
                None
            }
        })
        .collect();
    regions.sort_by(|a, b| a.0.cmp(&b.0));
    for (rid, amount) in regions {
        cleared += amount;
        intents.push(Intent::TransferToken {
            token_type: "doom".into(),
            amount,
            from_region: rid,
            to_region: TOKEN_SUPPLY.into(),
        });
    }
    (intents, cleared)
}

/// Mythos 1.3 — if doom in play ≥ threshold, nest `seq.agenda.advance` (thin: clear doom).
pub fn check_doom_threshold(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    threshold: i32,
) -> Result<(bool, i32), StepBodyError> {
    if threshold <= 0 {
        return Ok((false, 0));
    }
    if doom_in_play(snap) < threshold {
        return Ok((false, 0));
    }
    let nested = rt.nest(
        snap,
        Trigger::new("seq.agenda.advance"),
        RunOpts::default(),
        |snap, _rt| {
            let (intents, cleared) = clear_all_doom_intents(snap);
            if intents.is_empty() {
                return Ok(cleared);
            }
            match commit(snap.clone(), &intents) {
                Ok((next, _)) => {
                    *snap = next;
                    // Thin advance marker (full flip / back effects later).
                    snap.run
                        .memory
                        .entry("agenda".into())
                        .or_default()
                        .insert("advanced".into(), "1".into());
                    Ok(cleared)
                }
                Err(e) => Err(SeqError::Halt(format!("agenda_advance:{e:?}"))),
            }
        },
    );
    match nested {
        Ok(cleared) => Ok((true, cleared)),
        Err(SeqError::Cancelled) => Ok((false, 0)),
        Err(e) => Err(StepBodyError::Seq(e)),
    }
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
        || places.limbo_region.is_empty()
    {
        return Err(StepBodyError::MissingEncounterPlaces);
    }
    for rid in [
        &places.deck_region,
        &places.discard_region,
        &places.limbo_region,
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
            limbo_region: places.limbo_region.clone(),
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
    investigators: &[InvestigatorStepPlaces],
) -> Result<(Vec<(String, i32)>, Vec<(String, i32)>), StepBodyError> {
    let mut draws = Vec::new();
    let mut resources = Vec::new();
    for inv in investigators {
        let spec = DrawInvestigatorSpec {
            investigator_id: inv.investigator_id.clone(),
            deck_region: inv.deck_region.clone(),
            discard_region: inv.discard_region.clone(),
            hand_region: inv.hand_region.clone(),
            tokens_region: inv.tokens_region.clone(),
            amount: 1,
            reveal_to_controller: true,
        };
        let (next, rep) = draw_investigator(snap.clone(), &spec).map_err(StepBodyError::Draw)?;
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

/// Upkeep 4.5 — discard from end of hand until ≤ hand_limit (headless default).
pub fn check_hand_size(
    snap: &mut Snapshot,
    investigators: &[InvestigatorStepPlaces],
) -> Result<Vec<(String, Vec<String>)>, StepBodyError> {
    let mut all = Vec::new();
    for inv in investigators {
        let limit = if inv.hand_limit > 0 {
            inv.hand_limit
        } else {
            8
        };
        let hand = snap
            .data
            .board
            .regions
            .get(&inv.hand_region)
            .ok_or_else(|| StepBodyError::MissingRegion(inv.hand_region.clone()))?;
        if !snap
            .data
            .board
            .regions
            .contains_key(&inv.discard_region)
        {
            return Err(StepBodyError::MissingRegion(inv.discard_region.clone()));
        }
        let excess = hand.card_ids.len() as i32 - limit;
        if excess <= 0 {
            all.push((inv.investigator_id.clone(), Vec::new()));
            continue;
        }
        let discard_ids: Vec<String> = hand
            .card_ids
            .iter()
            .rev()
            .take(excess as usize)
            .cloned()
            .collect();
        let mut intents = Vec::new();
        for cid in &discard_ids {
            intents.push(Intent::MoveCard {
                card_id: cid.clone(),
                from_region: inv.hand_region.clone(),
                to_region: inv.discard_region.clone(),
            });
        }
        let (next, _) = commit(snap.clone(), &intents).map_err(StepBodyError::Commit)?;
        *snap = next;
        all.push((inv.investigator_id.clone(), discard_ids));
    }
    Ok(all)
}

/// Enemy 3.3 — each investigator takes attacks from ready engaged enemies.
pub fn resolve_enemy_phase_attacks(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    investigator_order: &[String],
    damage_of: &dyn Fn(&str) -> i32,
) -> Result<Vec<AttackReport>, StepBodyError> {
    let mut attacks = Vec::new();
    for inv_id in investigator_order {
        let enemies = ready_engaged_enemies(snap, inv_id);
        for enemy_id in enemies {
            let dmg = damage_of(&enemy_id);
            let inv = inv_id.clone();
            let eid = enemy_id.clone();
            let nested = rt.nest(
                snap,
                Trigger::new("seq.attack.enemy_phase"),
                RunOpts::default(),
                |snap, _rt| {
                    match perform_attack(
                        snap.clone(),
                        &AttackSpec {
                            enemy_id: eid.clone(),
                            investigator_id: inv.clone(),
                            kind: AttackKind::EnemyPhase,
                            damage: dmg,
                        },
                    ) {
                        Ok((next, rep)) => {
                            *snap = next;
                            Ok(rep)
                        }
                        Err(e) => Err(SeqError::Halt(format!("enemy_3_3:{e:?}"))),
                    }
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
    let mut report = StepBodyReport {
        step: step.as_str().into(),
        ..StepBodyReport::default()
    };
    match step {
        FwStep::Mythos12PlaceDoom => {
            report.doom_placed = place_mythos_doom(snap, rt, &ctx.agenda_tokens_region)?;
        }
        FwStep::Mythos13CheckDoomThreshold => {
            let (adv, cleared) = check_doom_threshold(snap, rt, ctx.agenda_threshold)?;
            report.agenda_advanced = adv;
            report.doom_cleared = cleared;
        }
        FwStep::Mythos14DrawEncounterEach => {
            let order: Vec<String> = ctx
                .investigators
                .iter()
                .map(|i| i.investigator_id.clone())
                .collect();
            let draws = draw_encounter_each(snap, rt, &order, &ctx.encounter)?;
            report.encounter_draws = draws
                .into_iter()
                .map(|(id, rep)| (id, rep.drawn))
                .collect();
        }
        FwStep::Enemy33EngagedAttacks => {
            let order: Vec<String> = ctx
                .investigators
                .iter()
                .map(|i| i.investigator_id.clone())
                .collect();
            let dmg_map = ctx.enemy_damage.clone();
            report.attacks = resolve_enemy_phase_attacks(snap, rt, &order, &|eid| {
                dmg_map.get(eid).copied().unwrap_or(1)
            })?;
        }
        FwStep::Upkeep43ReadyExhausted => {
            report.cards_readied = ready_all_in_play(snap)?;
        }
        FwStep::Upkeep44DrawAndResource => {
            let (draws, resources) = upkeep_draw_and_resource(snap, &ctx.investigators)?;
            report.draws = draws;
            report.resources_gained = resources;
        }
        FwStep::Upkeep45CheckHandSize => {
            report.hand_discards = check_hand_size(snap, &ctx.investigators)?;
        }
        _ => {}
    }
    Ok(report)
}

/// Close window (if any), advance cursor, then resolve the entered step body.
pub fn advance_resolving(
    snap: &mut Snapshot,
    rt: &mut SeqRuntime,
    ctx: &StepCtx,
) -> Result<(FwStep, StepBodyReport), StepBodyError> {
    if cursor(snap).waiting_player_window {
        super::close_player_window(snap);
    }
    let next = super::advance(snap)?;
    let report = resolve_current_step(snap, rt, ctx)?;
    Ok((next, report))
}
