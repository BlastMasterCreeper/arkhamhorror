//! Slot reconcile rules core (43 §3.3) — seats, filters, assignability.
//!
//! Capacity is a multiset of **seats** (kind + [`SeatFilter`] φ), not a bare integer
//! per kind. φ is [`CharPred`] evaluated via effective characteristic query
//! (printed∖blank ∪ gained). Card **occupancy** (`need`) is printed icons folded by
//! subject-scoped FoldStat (`slot_need.<kind>`) — this cut only folds **generic**
//! (unrestricted / Any-seat) occupancy counts; restricted-φ grants stay out.
//! Overflow ⇔ no legal assignment of effective slot-needs.
//! `clear(S)` is a **static counterfactual**: remove cards in `S` **and** seats they
//! grant. Not mid-PI dynamic simulation.
//! PI toggle UX may mirror these predicates; confirmation **must** re-validate here.
//! No COLLECT UI / Gate wiring in this cut.

use crate::characteristic::{
    eval_pred, BlankTable, CharPred, DefinitionTable,
};
use crate::query::query_stat_for_subject;
use crate::world::Data;
use std::collections::BTreeSet;

/// Context for seat φ evaluation (characteristic query).
#[derive(Clone, Copy)]
pub struct AssignCtx<'a> {
    pub data: &'a Data,
    pub defs: &'a DefinitionTable,
    pub blanks: Option<&'a BlankTable>,
}

/// Printed slot kinds (Grimoire base seat counts).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SlotKind {
    Hand,
    Arcane,
    Ally,
    Body,
    Accessory,
    Tarot,
}

impl SlotKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hand => "hand",
            Self::Arcane => "arcane",
            Self::Ally => "ally",
            Self::Body => "body",
            Self::Accessory => "accessory",
            Self::Tarot => "tarot",
        }
    }

    pub fn base_seat_count(self) -> usize {
        match self {
            Self::Hand | Self::Arcane => 2,
            Self::Tarot | Self::Ally | Self::Body | Self::Accessory => 1,
        }
    }
}

/// FoldStat `stat` key for generic (Any-seat) occupancy count of `kind`.
pub fn slot_need_stat(kind: SlotKind) -> String {
    format!("slot_need.{}", kind.as_str())
}

/// Printed occupancy count → lasting FoldStat (`slot_need.<kind>`, subject-bound) → ≥0.
pub fn query_slot_need(data: &Data, card_id: &str, kind: SlotKind, printed: i32) -> i32 {
    query_stat_for_subject(data, printed, &slot_need_stat(kind), card_id).max(0)
}

/// Who may sit in a seat — φ over Grimoire characteristics (not a bare string set).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeatFilter {
    /// Unrestricted.
    Any,
    /// Card must satisfy this characteristic predicate (effective unless pred says printed).
    Pred(CharPred),
}

impl SeatFilter {
    /// Sugar: effective trait \(T\) (includes gained).
    pub fn trait_named(trait_name: impl Into<String>) -> Self {
        Self::Pred(CharPred::Trait(trait_name.into()))
    }

    pub fn allows(&self, ctx: &AssignCtx<'_>, card_id: &str) -> bool {
        match self {
            Self::Any => true,
            Self::Pred(p) => eval_pred(ctx.data, ctx.defs, ctx.blanks, card_id, p),
        }
    }
}

/// One concrete slot seat under a controller (base or granted).
/// Named [`SlotSeat`] to avoid clashing with investigator [`crate::world::Seat`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotSeat {
    pub id: String,
    pub kind: SlotKind,
    pub filter: SeatFilter,
}

/// Printed static extra-seat grant contributed by an asset while in play
/// (e.g., Daisy's Tote Bag `+2 Tome Hand`, Book of Shadows `+1 Arcane`,
/// Charisma `+1 Ally`, Relic Hunter `+1 Accessory`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotGrantSpec {
    pub kind: SlotKind,
    pub count: usize,
    pub filter: SeatFilter,
}

/// One in-play / threat asset that needs seats (and may grant seats).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotOccupier {
    pub card_id: String,
    /// Printed slot icons (one entry per seat needed), e.g. `[Hand, Hand]`.
    /// Effective occupancy folds via [`query_slot_need`] / `slot_need.<kind>`.
    pub need: Vec<SlotKind>,
    /// Permanent / cannot-leave / Restriction → false.
    pub can_leave: bool,
    /// Seat ids this card currently contributes into [`SlotBoard::seats`].
    /// Leaving play removes these seats in the same counterfactual as the card.
    pub grants: Vec<String>,
}

/// Snapshot of one controller's slot board for reconcile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotBoard {
    pub seats: Vec<SlotSeat>,
    pub occupiers: Vec<SlotOccupier>,
    /// Entering card(s) deferred until pool has no exact cover (03530 gap-fill).
    pub deferred: BTreeSet<String>,
}

impl SlotBoard {
    /// Investigator default seats (RR): 2 hand, 2 arcane, 1 each ally/body/accessory/tarot.
    pub fn with_base_seats() -> Self {
        let mut seats = Vec::new();
        for kind in [
            SlotKind::Hand,
            SlotKind::Arcane,
            SlotKind::Ally,
            SlotKind::Body,
            SlotKind::Accessory,
            SlotKind::Tarot,
        ] {
            for i in 0..kind.base_seat_count() {
                seats.push(SlotSeat {
                    id: format!("{:?}:{i}", kind).to_lowercase(),
                    kind,
                    filter: SeatFilter::Any,
                });
            }
        }
        Self {
            seats,
            occupiers: Vec::new(),
            deferred: BTreeSet::new(),
        }
    }

    pub fn push_restricted_seat(&mut self, kind: SlotKind, trait_name: impl Into<String>) {
        let trait_name = trait_name.into();
        let id = format!(
            "extra:{:?}:{}:{}",
            kind,
            trait_name,
            self.seats.len()
        )
        .to_lowercase();
        self.seats.push(SlotSeat {
            id,
            kind,
            filter: SeatFilter::trait_named(trait_name),
        });
    }

    pub fn push_filtered_seat(&mut self, kind: SlotKind, filter: SeatFilter) {
        let id = format!("extra:{:?}:{}", kind, self.seats.len()).to_lowercase();
        self.seats.push(SlotSeat { id, kind, filter });
    }
}

/// Demand token: one needed seat icon from one card.
#[derive(Clone, Debug)]
struct Demand {
    card_id: String,
    kind: SlotKind,
}

const ALL_KINDS: [SlotKind; 6] = [
    SlotKind::Hand,
    SlotKind::Arcane,
    SlotKind::Ally,
    SlotKind::Body,
    SlotKind::Accessory,
    SlotKind::Tarot,
];

fn demands_for(occupiers: &[SlotOccupier], ctx: &AssignCtx<'_>) -> Vec<Demand> {
    let mut out = Vec::new();
    for o in occupiers {
        // Walk every kind: FoldStat may **add** occupancy beyond printed icons
        // (07261 +1 arcane on a hand-only weapon).
        for kind in ALL_KINDS {
            let printed = o.need.iter().filter(|k| **k == kind).count() as i32;
            let n = query_slot_need(ctx.data, &o.card_id, kind, printed);
            for _ in 0..n {
                out.push(Demand {
                    card_id: o.card_id.clone(),
                    kind,
                });
            }
        }
    }
    out
}

fn seat_allows(seat: &SlotSeat, d: &Demand, ctx: &AssignCtx<'_>) -> bool {
    seat.kind == d.kind && seat.filter.allows(ctx, &d.card_id)
}

/// DFS bipartite matching: demand index → seat index.
fn find_assignable(seats: &[SlotSeat], demands: &[Demand], ctx: &AssignCtx<'_>) -> bool {
    if demands.is_empty() {
        return true;
    }
    let n_d = demands.len();
    let n_s = seats.len();
    if n_d > n_s {
        return false;
    }
    let mut adj = vec![Vec::new(); n_d];
    for (di, d) in demands.iter().enumerate() {
        for (si, seat) in seats.iter().enumerate() {
            if seat_allows(seat, d, ctx) {
                adj[di].push(si);
            }
        }
        if adj[di].is_empty() {
            return false;
        }
    }
    let mut mate_seat = vec![None; n_s];
    fn dfs(
        d: usize,
        adj: &[Vec<usize>],
        mate_seat: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        for &s in &adj[d] {
            if seen[s] {
                continue;
            }
            seen[s] = true;
            if mate_seat[s].is_none() || dfs(mate_seat[s].unwrap(), adj, mate_seat, seen) {
                mate_seat[s] = Some(d);
                return true;
            }
        }
        false
    }
    for d in 0..n_d {
        let mut seen = vec![false; n_s];
        if !dfs(d, &adj, &mut mate_seat, &mut seen) {
            return false;
        }
    }
    true
}

/// True iff every effective slot-need of `kind` can be placed on a matching seat of `kind`.
pub fn is_kind_assignable(board: &SlotBoard, ctx: &AssignCtx<'_>, kind: SlotKind) -> bool {
    let seats: Vec<SlotSeat> = board
        .seats
        .iter()
        .filter(|s| s.kind == kind)
        .cloned()
        .collect();
    let demands: Vec<Demand> = demands_for(&board.occupiers, ctx)
        .into_iter()
        .filter(|d| d.kind == kind)
        .collect();
    find_assignable(&seats, &demands, ctx)
}

/// Exact set of slot kinds currently overflowing on `board`.
pub fn overflowing_kinds(board: &SlotBoard, ctx: &AssignCtx<'_>) -> BTreeSet<SlotKind> {
    ALL_KINDS
        .into_iter()
        .filter(|&k| !is_kind_assignable(board, ctx, k))
        .collect()
}

fn occupier_effective_kinds(o: &SlotOccupier, ctx: &AssignCtx<'_>) -> BTreeSet<SlotKind> {
    let mut out = BTreeSet::new();
    for kind in ALL_KINDS {
        let printed = o.need.iter().filter(|k| **k == kind).count() as i32;
        if query_slot_need(ctx.data, &o.card_id, kind, printed) > 0 {
            out.insert(kind);
        }
    }
    out
}

/// Overflowing slot kinds plus any slot kind reachable via revoking seats granted by
/// leaveable occupiers whose demand touches the relevant set.
///
/// Every minimal exact cover is mathematically guaranteed to consist strictly of
/// occupiers whose effective slot demand intersects this set.
pub fn relevant_kinds(board: &SlotBoard, ctx: &AssignCtx<'_>) -> BTreeSet<SlotKind> {
    let mut rel = overflowing_kinds(board, ctx);
    if rel.is_empty() {
        return rel;
    }
    loop {
        let before = rel.len();
        for o in &board.occupiers {
            if !o.can_leave || o.grants.is_empty() {
                continue;
            }
            let eff = occupier_effective_kinds(o, ctx);
            if eff.iter().any(|k| rel.contains(k)) {
                for gid in &o.grants {
                    if let Some(seat) = board.seats.iter().find(|s| s.id == *gid) {
                        rel.insert(seat.kind);
                    }
                }
            }
        }
        if rel.len() == before {
            break;
        }
    }
    rel
}

/// True iff every slot-need can be placed on a distinct matching seat (filters honored).
pub fn is_assignable(board: &SlotBoard, ctx: &AssignCtx<'_>) -> bool {
    find_assignable(&board.seats, &demands_for(&board.occupiers, ctx), ctx)
}

pub fn is_overflow(board: &SlotBoard, ctx: &AssignCtx<'_>) -> bool {
    !is_assignable(board, ctx)
}

fn occupiers_without(board: &SlotBoard, ids: &BTreeSet<String>) -> Vec<SlotOccupier> {
    board
        .occupiers
        .iter()
        .filter(|o| !ids.contains(&o.card_id))
        .cloned()
        .collect()
}

/// Seat ids that would leave with `ids` (union of those cards' [`SlotOccupier::grants`]).
pub fn grants_revoked_by(board: &SlotBoard, ids: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for o in &board.occupiers {
        if ids.contains(&o.card_id) {
            out.extend(o.grants.iter().cloned());
        }
    }
    out
}

fn seats_without_grants(board: &SlotBoard, revoked: &BTreeSet<String>) -> Vec<SlotSeat> {
    board
        .seats
        .iter()
        .filter(|s| !revoked.contains(&s.id))
        .cloned()
        .collect()
}

/// Counterfactual post-settle board after discarding `ids` (cards + their granted seats).
pub fn board_after_discard(board: &SlotBoard, ids: &BTreeSet<String>) -> SlotBoard {
    let revoked = grants_revoked_by(board, ids);
    SlotBoard {
        seats: seats_without_grants(board, &revoked),
        occupiers: occupiers_without(board, ids),
        deferred: board
            .deferred
            .difference(ids)
            .cloned()
            .collect(),
    }
}

/// After removing `ids` **and** seats they grant, remaining cards still assignable.
pub fn clears_overflow(board: &SlotBoard, ctx: &AssignCtx<'_>, ids: &BTreeSet<String>) -> bool {
    if !is_overflow(board, ctx) {
        return ids.is_empty();
    }
    let after = board_after_discard(board, ids);
    find_assignable(&after.seats, &demands_for(&after.occupiers, ctx), ctx)
}

/// Exact cover: clears overflow, and no proper subset also clears (minimal by inclusion).
pub fn exact_cover(board: &SlotBoard, ctx: &AssignCtx<'_>, ids: &BTreeSet<String>) -> bool {
    if !clears_overflow(board, ctx, ids) {
        return false;
    }
    if ids.is_empty() {
        return !is_overflow(board, ctx);
    }
    for id in ids {
        let mut smaller = ids.clone();
        smaller.remove(id);
        if clears_overflow(board, ctx, &smaller) {
            return false;
        }
    }
    true
}

fn search_exact_covers(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
    candidates: &BTreeSet<String>,
    stop_after_first: bool,
) -> Vec<BTreeSet<String>> {
    if !is_overflow(board, ctx) {
        return vec![BTreeSet::new()];
    }
    let rel = relevant_kinds(board, ctx);
    let cards: Vec<String> = board
        .occupiers
        .iter()
        .filter(|o| {
            o.can_leave
                && candidates.contains(&o.card_id)
                && occupier_effective_kinds(o, ctx)
                    .iter()
                    .any(|k| rel.contains(k))
        })
        .map(|o| o.card_id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let n = cards.len();
    if n == 0 || n > 63 {
        return Vec::new();
    }

    const NODE_BUDGET: usize = 65_536;
    let mut cover_masks: Vec<u64> = Vec::new();
    let mut covers: Vec<BTreeSet<String>> = Vec::new();
    let mut visited = 0usize;

    #[allow(clippy::too_many_arguments)]
    fn dfs_k(
        board: &SlotBoard,
        ctx: &AssignCtx<'_>,
        cards: &[String],
        start: usize,
        rem: usize,
        cur_mask: u64,
        stop_after_first: bool,
        cover_masks: &mut Vec<u64>,
        covers: &mut Vec<BTreeSet<String>>,
        visited: &mut usize,
    ) {
        if *visited >= NODE_BUDGET || (stop_after_first && !covers.is_empty()) {
            return;
        }
        // Prune any subset that already contains a strictly smaller minimal exact cover.
        if cover_masks.iter().any(|&m| (cur_mask & m) == m) {
            return;
        }
        if rem == 0 {
            *visited += 1;
            let mut s = BTreeSet::new();
            for (i, id) in cards.iter().enumerate() {
                if (cur_mask & (1u64 << i)) != 0 {
                    s.insert(id.clone());
                }
            }
            // All strictly smaller cardinalities were exhaustively checked and supersets
            // of discovered covers were pruned above, so `clears_overflow` ⇒ `exact_cover`.
            if clears_overflow(board, ctx, &s) {
                cover_masks.push(cur_mask);
                covers.push(s);
            }
            return;
        }
        let n = cards.len();
        if n - start < rem {
            return;
        }
        for i in start..=(n - rem) {
            if *visited >= NODE_BUDGET || (stop_after_first && !covers.is_empty()) {
                break;
            }
            dfs_k(
                board,
                ctx,
                cards,
                i + 1,
                rem - 1,
                cur_mask | (1u64 << i),
                stop_after_first,
                cover_masks,
                covers,
                visited,
            );
        }
    }

    for k in 1..=n {
        if visited >= NODE_BUDGET || (stop_after_first && !covers.is_empty()) {
            break;
        }
        dfs_k(
            board,
            ctx,
            &cards,
            0,
            k,
            0,
            stop_after_first,
            &mut cover_masks,
            &mut covers,
            &mut visited,
        );
    }
    covers
}

/// Enumerate all minimal exact covers `S ⊆ candidates` in increasing cardinality order.
pub fn all_exact_covers(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
    candidates: &BTreeSet<String>,
) -> Vec<BTreeSet<String>> {
    search_exact_covers(board, ctx, candidates, false)
}

fn effective_covers(board: &SlotBoard, ctx: &AssignCtx<'_>) -> Vec<BTreeSet<String>> {
    if !is_overflow(board, ctx) {
        return Vec::new();
    }
    let base: BTreeSet<String> = board
        .occupiers
        .iter()
        .filter(|o| o.can_leave && !board.deferred.contains(&o.card_id))
        .map(|o| o.card_id.clone())
        .collect();
    let base_covers = all_exact_covers(board, ctx, &base);
    if !base_covers.is_empty() {
        return base_covers;
    }
    let mut expanded = base;
    for o in &board.occupiers {
        if o.can_leave && board.deferred.contains(&o.card_id) {
            expanded.insert(o.card_id.clone());
        }
    }
    all_exact_covers(board, ctx, &expanded)
}

/// Exact relevant discard pool: union of all minimal exact covers within non-deferred
/// `can_leave` occupiers; if none exist there, expand with `deferred ∩ can_leave`
/// (43 §3.3.3) and take the union of all minimal exact covers in the expanded set.
///
/// Guarantees that **only** cards belonging to at least one legal minimal exact cover
/// appear in the pool (unrelated slot assets and non-helpful grant cards are excluded).
pub fn build_pool(board: &SlotBoard, ctx: &AssignCtx<'_>) -> BTreeSet<String> {
    let mut pool = BTreeSet::new();
    for cover in effective_covers(board, ctx) {
        pool.extend(cover);
    }
    pool
}

/// Minimum-cardinality exact cover in `pool` (headless / overdue default). `None` if none.
pub fn first_exact_cover(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
    pool: &BTreeSet<String>,
) -> Option<BTreeSet<String>> {
    search_exact_covers(board, ctx, pool, true)
        .into_iter()
        .next()
}

/// Schedule entering card as deferred occupier (43 §3.3.3) for counterfactual overflow.
pub fn with_entering(board: &SlotBoard, entering: SlotOccupier) -> SlotBoard {
    let mut out = board.clone();
    out.deferred.insert(entering.card_id.clone());
    out.occupiers.push(entering);
    out
}

/// Build an investigator's live [`SlotBoard`] directly from [`crate::world::Snapshot`] +
/// [`DefinitionTable`] (`PrintedProfile::slots`, `PrintedProfile::slot_grants`,
/// effective keywords, and `forbid_leave_play` restrictions).
///
/// Scans `play_area`, `play`, and `threat_area` (e.g. Weakness Assets like `01509`
/// The Necronomicon occupy slots while in an investigator's threat area).
///
/// If `entering_card_id` is supplied and present in `inv_id`'s play/threat area, it is marked
/// in `board.deferred` per RR §3.3.3 (prioritize discarding existing assets unless no exact
/// cover exists without discarding the entering card).
pub fn build_board_from_snapshot(
    snap: &crate::world::Snapshot,
    defs: &DefinitionTable,
    inv_id: &str,
    entering_card_id: Option<&str>,
) -> SlotBoard {
    build_board_from_snapshot_with_blanks(snap, defs, None, inv_id, entering_card_id)
}

/// Same as [`build_board_from_snapshot`], honoring an active [`BlankTable`] for printed
/// keywords and printed extra-slot grants.
pub fn build_board_from_snapshot_with_blanks(
    snap: &crate::world::Snapshot,
    defs: &DefinitionTable,
    blanks: Option<&BlankTable>,
    inv_id: &str,
    entering_card_id: Option<&str>,
) -> SlotBoard {
    let mut board = SlotBoard::with_base_seats();
    let mut seen = BTreeSet::new();
    for reg in snap.data.board.regions.values() {
        let is_inv_slot_zone = matches!(reg.place.as_str(), "play_area" | "play" | "threat_area")
            && reg.host_card_id == inv_id;
        if !is_inv_slot_zone {
            continue;
        }
        for cid in &reg.card_ids {
            if !seen.insert(cid.clone()) {
                continue;
            }
            let Some(card) = snap.data.board.cards.get(cid) else {
                continue;
            };
            if card.card_type != crate::world::CardType::Asset {
                continue;
            }
            let profile = defs.get(&card.definition_id);
            let need = profile.map(|p| p.slots.clone()).unwrap_or_default();
            let has_folded_need = ALL_KINDS.iter().any(|&k| {
                let printed = need.iter().filter(|n| **n == k).count() as i32;
                query_slot_need(&snap.data, cid, k, printed) > 0
            });
            let abilities_blanked = blanks
                .and_then(|b| b.by_card.get(cid))
                .is_some_and(|m| m.abilities);
            let mut grants = Vec::new();
            if !abilities_blanked {
                if let Some(p) = profile {
                    for (g_idx, grant) in p.slot_grants.iter().enumerate() {
                        for copy_idx in 0..grant.count {
                            let seat_id = format!(
                                "grant:{}:{}:{}:{}",
                                cid,
                                grant.kind.as_str(),
                                g_idx,
                                copy_idx
                            );
                            board.seats.push(SlotSeat {
                                id: seat_id.clone(),
                                kind: grant.kind,
                                filter: grant.filter.clone(),
                            });
                            grants.push(seat_id);
                        }
                    }
                }
            }
            if need.is_empty() && !has_folded_need && grants.is_empty() {
                continue;
            }
            let kws = crate::characteristic::effective_keywords(&snap.data, defs, blanks, cid);
            let can_leave =
                !kws.contains("permanent") && !crate::restriction::forbids_leave_play(snap, cid);
            board.occupiers.push(SlotOccupier {
                card_id: cid.clone(),
                need,
                can_leave,
                grants,
            });
            if entering_card_id == Some(cid.as_str()) {
                board.deferred.insert(cid.clone());
            }
        }
    }
    board
}

/// PI request for slot discard (interaction layer — no Data write).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotDiscardChoiceRequest {
    pub pool: BTreeSet<String>,
    pub default_selection: BTreeSet<String>,
    /// Exact set of slot kinds currently overflowing on the board.
    pub overflowing_kinds: BTreeSet<SlotKind>,
    /// Minimum cardinality among all legal minimal exact covers.
    pub min_cover_size: usize,
    /// Maximum cardinality among all legal minimal exact covers.
    pub max_cover_size: usize,
    /// Always true while overflow — sole legal cover still prompts.
    pub requires_prompt: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotSelectionError {
    NotInPool(String),
    CannotLeave(String),
    NotExactCover,
    NoOverflow,
    NoLegalCover,
}

/// If board overflows → Gate request; else `Ok(None)` (place only).
pub fn offer_slot_discard_choice(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
) -> Result<Option<SlotDiscardChoiceRequest>, SlotSelectionError> {
    if !is_overflow(board, ctx) {
        return Ok(None);
    }
    let covers = effective_covers(board, ctx);
    let default_selection = covers
        .first()
        .cloned()
        .ok_or(SlotSelectionError::NoLegalCover)?;
    let mut pool = BTreeSet::new();
    let mut min_cover_size = usize::MAX;
    let mut max_cover_size = 0usize;
    for cover in &covers {
        min_cover_size = min_cover_size.min(cover.len());
        max_cover_size = max_cover_size.max(cover.len());
        pool.extend(cover.iter().cloned());
    }
    Ok(Some(SlotDiscardChoiceRequest {
        pool,
        default_selection,
        overflowing_kinds: overflowing_kinds(board, ctx),
        min_cover_size,
        max_cover_size,
        requires_prompt: true,
    }))
}

/// Confirm pick (`Some`) or overdue/headless default (`None`). Re-validates on the core.
pub fn resolve_slot_discard_choice(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
    request: &SlotDiscardChoiceRequest,
    chosen: Option<BTreeSet<String>>,
) -> Result<BTreeSet<String>, SlotSelectionError> {
    let selection = chosen.unwrap_or_else(|| request.default_selection.clone());
    validate_discard_selection(board, ctx, &selection)?;
    Ok(selection)
}

/// Core re-validation after PI confirm (43 §3.3.5).
pub fn validate_discard_selection(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
    selection: &BTreeSet<String>,
) -> Result<(), SlotSelectionError> {
    if !is_overflow(board, ctx) {
        return if selection.is_empty() {
            Ok(())
        } else {
            Err(SlotSelectionError::NoOverflow)
        };
    }
    let pool = build_pool(board, ctx);
    for id in selection {
        if !pool.contains(id) {
            return Err(SlotSelectionError::NotInPool(id.clone()));
        }
        let ok_leave = board
            .occupiers
            .iter()
            .find(|o| o.card_id == *id)
            .is_some_and(|o| o.can_leave);
        if !ok_leave {
            return Err(SlotSelectionError::CannotLeave(id.clone()));
        }
    }
    if exact_cover(board, ctx, selection) {
        Ok(())
    } else {
        Err(SlotSelectionError::NotExactCover)
    }
}

/// PI helper: may toggle `card` ON given current selection?
///
/// True iff `selected ∪ {card}` is a subset of at least one legal minimal exact cover
/// (prevents both non-minimal over-selection and dead-end multi-card combinations).
pub fn can_select_more(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
    selected: &BTreeSet<String>,
    card: &str,
) -> bool {
    if selected.contains(card) {
        return false;
    }
    if exact_cover(board, ctx, selected) {
        return false;
    }
    let mut next = selected.clone();
    next.insert(card.to_string());
    effective_covers(board, ctx)
        .iter()
        .any(|cover| next.is_subset(cover))
}

/// PI helper: confirm gate — only when exact_cover.
pub fn can_confirm(board: &SlotBoard, ctx: &AssignCtx<'_>, selected: &BTreeSet<String>) -> bool {
    validate_discard_selection(board, ctx, selected).is_ok()
}

/// Diagnostic pressure helper — uses AssignCtx for restricted φ.
pub fn unrestricted_kind_pressure(
    board: &SlotBoard,
    ctx: &AssignCtx<'_>,
    kind: SlotKind,
) -> (usize, usize) {
    let unrestricted = board
        .seats
        .iter()
        .filter(|s| s.kind == kind && s.filter == SeatFilter::Any)
        .count();
    let restricted: Vec<_> = board
        .seats
        .iter()
        .filter(|s| s.kind == kind && s.filter != SeatFilter::Any)
        .collect();
    let mut hard_needs = 0usize;
    for o in &board.occupiers {
        let printed = o.need.iter().filter(|n| **n == kind).count() as i32;
        let n = query_slot_need(ctx.data, &o.card_id, kind, printed);
        if n <= 0 {
            continue;
        }
        let can_use_restricted = restricted
            .iter()
            .any(|s| s.filter.allows(ctx, &o.card_id));
        if !can_use_restricted {
            hard_needs += n as usize;
        }
    }
    (unrestricted, hard_needs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::{PrintedProfile, KIND_TRAIT};
    use crate::intent::{commit, gained, Intent};
    use crate::world::{Card, CardType, Face, Snapshot};

    fn occ(id: &str, need: &[SlotKind], can_leave: bool) -> SlotOccupier {
        SlotOccupier {
            card_id: id.into(),
            need: need.to_vec(),
            can_leave,
            grants: Vec::new(),
        }
    }

    fn occ_granting(
        id: &str,
        need: &[SlotKind],
        can_leave: bool,
        grants: &[&str],
    ) -> SlotOccupier {
        let mut o = occ(id, need, can_leave);
        o.grants = grants.iter().map(|g| (*g).into()).collect();
        o
    }

    fn profile(traits: &[&str]) -> PrintedProfile {
        PrintedProfile {
            traits: traits.iter().map(|t| (*t).into()).collect(),
            ..Default::default()
        }
    }

    fn put_asset(data: &mut Data, id: &str, def: &str) {
        data.board.cards.insert(
            id.into(),
            Card {
                id: id.into(),
                definition_id: def.into(),
                card_type: CardType::Asset,
                owner_id: "P1".into(),
                controller_id: "inv1".into(),
                face: Face::A,
                exhausted: false,
                connections: Vec::new(),
            },
        );
    }

    /// Empty characteristic world — enough when every seat is [`SeatFilter::Any`].
    fn any_ctx() -> (Data, DefinitionTable) {
        (Data::default(), DefinitionTable::default())
    }

    fn hand_board_three() -> SlotBoard {
        SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
            ],
            occupiers: vec![
                occ("a", &[SlotKind::Hand], true),
                occ("b", &[SlotKind::Hand], true),
                occ("c_new", &[SlotKind::Hand], true),
            ],
            deferred: BTreeSet::from(["c_new".into()]),
        }
    }

    #[test]
    fn overflow_when_needs_exceed_matching_seats() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let b = hand_board_three();
        assert!(is_overflow(&b, &ctx));
        assert!(!is_assignable(&b, &ctx));
    }

    #[test]
    fn deficit_pool_defers_new_card() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let b = hand_board_three();
        let pool = build_pool(&b, &ctx);
        assert!(pool.contains("a"));
        assert!(pool.contains("b"));
        assert!(!pool.contains("c_new"));
    }

    #[test]
    fn exact_cover_single_hand() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let b = hand_board_three();
        let s = BTreeSet::from(["a".into()]);
        assert!(exact_cover(&b, &ctx, &s));
        assert!(validate_discard_selection(&b, &ctx, &s).is_ok());
        let both = BTreeSet::from(["a".into(), "b".into()]);
        assert!(!exact_cover(&b, &ctx, &both));
        assert_eq!(
            validate_discard_selection(&b, &ctx, &both),
            Err(SlotSelectionError::NotExactCover)
        );
    }

    #[test]
    fn once_exact_cannot_select_more() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let b = hand_board_three();
        let selected = BTreeSet::from(["a".into()]);
        assert!(can_confirm(&b, &ctx, &selected));
        assert!(!can_select_more(&b, &ctx, &selected, "b"));
    }

    #[test]
    fn restricted_firearm_seat_not_usable_by_non_firearm() {
        let mut defs = DefinitionTable::default();
        defs.insert("knife_def", profile(&["Melee"]));
        defs.insert("torch_def", profile(&[]));
        defs.insert("book_def", profile(&["Tome"]));
        let mut data = Data::default();
        put_asset(&mut data, "knife", "knife_def");
        put_asset(&mut data, "torch", "torch_def");
        put_asset(&mut data, "book", "book_def");
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let mut b = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
            ],
            occupiers: vec![
                occ("knife", &[SlotKind::Hand], true),
                occ("torch", &[SlotKind::Hand], true),
                occ("book", &[SlotKind::Hand], true),
            ],
            deferred: BTreeSet::new(),
        };
        b.push_restricted_seat(SlotKind::Hand, "Firearm");
        assert_eq!(b.seats.len(), 3);
        assert!(
            is_overflow(&b, &ctx),
            "Firearm seat cannot absorb non-Firearm needs"
        );
    }

    #[test]
    fn firearm_can_sit_in_restricted_seat_avoiding_overflow() {
        let mut defs = DefinitionTable::default();
        defs.insert("knife_def", profile(&["Melee"]));
        defs.insert("torch_def", profile(&[]));
        defs.insert("gun_def", profile(&["Firearm", "Weapon"]));
        let mut data = Data::default();
        put_asset(&mut data, "knife", "knife_def");
        put_asset(&mut data, "torch", "torch_def");
        put_asset(&mut data, "gun", "gun_def");
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let mut b = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
            ],
            occupiers: vec![
                occ("knife", &[SlotKind::Hand], true),
                occ("torch", &[SlotKind::Hand], true),
                occ("gun", &[SlotKind::Hand], true),
            ],
            deferred: BTreeSet::new(),
        };
        b.push_restricted_seat(SlotKind::Hand, "Firearm");
        assert!(
            is_assignable(&b, &ctx),
            "gun uses Firearm seat; others use Any seats"
        );
    }

    #[test]
    fn gained_firearm_satisfies_restricted_seat_phi() {
        // Printed Weapon only; gain Firearm → effective φ passes Pred(Trait("Firearm")).
        let mut defs = DefinitionTable::default();
        defs.insert("knife_def", profile(&["Melee"]));
        defs.insert("torch_def", profile(&[]));
        defs.insert("gun_def", profile(&["Weapon"]));
        let mut snap = Snapshot::default();
        put_asset(&mut snap.data, "knife", "knife_def");
        put_asset(&mut snap.data, "torch", "torch_def");
        put_asset(&mut snap.data, "gun", "gun_def");
        let (snap, _) = commit(
            snap,
            &[Intent::GainInsert {
                gain: gained("g1", "gun", KIND_TRAIT, "Firearm"),
            }],
        )
        .unwrap();
        let ctx = AssignCtx {
            data: &snap.data,
            defs: &defs,
            blanks: None,
        };
        let mut b = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
            ],
            occupiers: vec![
                occ("knife", &[SlotKind::Hand], true),
                occ("torch", &[SlotKind::Hand], true),
                occ("gun", &[SlotKind::Hand], true),
            ],
            deferred: BTreeSet::new(),
        };
        b.push_restricted_seat(SlotKind::Hand, "Firearm");
        assert!(
            is_assignable(&b, &ctx),
            "gained Firearm must satisfy seat φ via effective query"
        );
    }

    #[test]
    fn deferred_opens_when_only_new_card_can_cover() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let b = SlotBoard {
            seats: vec![SlotSeat {
                id: "hand:0".into(),
                kind: SlotKind::Hand,
                filter: SeatFilter::Any,
            }],
            occupiers: vec![
                occ("locked", &[SlotKind::Hand], false),
                occ("new", &[SlotKind::Hand], true),
            ],
            deferred: BTreeSet::from(["new".into()]),
        };
        assert!(is_overflow(&b, &ctx));
        let pool = build_pool(&b, &ctx);
        assert!(pool.contains("new"));
        assert!(!pool.contains("locked"));
        assert!(validate_discard_selection(
            &b,
            &ctx,
            &BTreeSet::from(["new".into()])
        )
        .is_ok());
    }

    #[test]
    fn body_hand_restraint_style() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let b = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "body:0".into(),
                    kind: SlotKind::Body,
                    filter: SeatFilter::Any,
                },
            ],
            occupiers: vec![
                occ("restraint", &[SlotKind::Hand, SlotKind::Body], false),
                occ("glove", &[SlotKind::Hand], true),
                occ("new_weapon", &[SlotKind::Hand, SlotKind::Body], true),
            ],
            deferred: BTreeSet::from(["new_weapon".into()]),
        };
        assert!(is_overflow(&b, &ctx));
        assert!(!clears_overflow(
            &b,
            &ctx,
            &BTreeSet::from(["glove".into()])
        ));
        let pool = build_pool(&b, &ctx);
        assert!(pool.contains("new_weapon"));
        assert!(exact_cover(
            &b,
            &ctx,
            &BTreeSet::from(["new_weapon".into()])
        ));
    }

    #[test]
    fn reject_selection_not_in_pool() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let b = hand_board_three();
        assert_eq!(
            validate_discard_selection(&b, &ctx, &BTreeSet::from(["c_new".into()])),
            Err(SlotSelectionError::NotInPool("c_new".into()))
        );
    }

    #[test]
    fn non_minimal_clear_rejected_by_can_select_more() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let b = hand_board_three();
        let selected = BTreeSet::from(["a".into()]);
        assert!(!can_select_more(&b, &ctx, &selected, "b"));
    }

    #[test]
    fn clear_revokes_granted_seats_in_same_counterfactual() {
        let mut defs = DefinitionTable::default();
        defs.insert("knife_def", profile(&["Melee"]));
        defs.insert("torch_def", profile(&[]));
        defs.insert("gun_def", profile(&["Firearm"]));
        defs.insert("book_def", profile(&["Tome"]));
        defs.insert("reliquary_def", profile(&[]));
        let mut data = Data::default();
        put_asset(&mut data, "knife", "knife_def");
        put_asset(&mut data, "torch", "torch_def");
        put_asset(&mut data, "gun", "gun_def");
        put_asset(&mut data, "book", "book_def");
        put_asset(&mut data, "reliquary", "reliquary_def");
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let grant_id = "grant:firearm_hand";
        let b = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: grant_id.into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::trait_named("Firearm"),
                },
            ],
            occupiers: vec![
                occ_granting("reliquary", &[], true, &[grant_id]),
                occ("knife", &[SlotKind::Hand], true),
                occ("torch", &[SlotKind::Hand], true),
                occ("gun", &[SlotKind::Hand], true),
                occ("book", &[SlotKind::Hand], true),
            ],
            deferred: BTreeSet::from(["book".into()]),
        };
        assert!(is_overflow(&b, &ctx));
        assert!(
            !clears_overflow(&b, &ctx, &BTreeSet::from(["reliquary".into()])),
            "discarding grant card must revoke its seat in clear()"
        );
        assert!(exact_cover(&b, &ctx, &BTreeSet::from(["book".into()])));
        let after = board_after_discard(&b, &BTreeSet::from(["reliquary".into()]));
        assert!(!after.seats.iter().any(|s| s.id == grant_id));
        assert!(after.occupiers.iter().all(|o| o.card_id != "reliquary"));
    }

    #[test]
    fn base_seats_builder_counts() {
        let b = SlotBoard::with_base_seats();
        assert_eq!(
            b.seats.iter().filter(|s| s.kind == SlotKind::Hand).count(),
            2
        );
        assert_eq!(
            b.seats
                .iter()
                .filter(|s| s.kind == SlotKind::Arcane)
                .count(),
            2
        );
        assert_eq!(
            b.seats.iter().filter(|s| s.kind == SlotKind::Ally).count(),
            1
        );
    }

    /// 07261 Enchant Weapon — attached Weapon gains Relic and takes up an **arcane**
    /// slot in addition to its other slots → subject FoldStat `add +1` on
    /// `slot_need.arcane` (printed arcane 0). Attach relation itself is out of cut.
    #[test]
    fn anchor_07261_enchant_weapon_adds_arcane_occupancy() {
        use crate::characteristic::{has_effective_trait, KIND_TRAIT};
        use crate::intent::{commit, gained, Intent};
        use crate::query::fold_stat_policy;
        use crate::world::{ModifierPayload, Subject};

        let mut defs = DefinitionTable::default();
        defs.insert("gun_def", profile(&["Weapon", "Firearm", "Item"]));
        defs.insert("tome_def", profile(&["Tome"]));
        let mut snap = Snapshot::default();
        put_asset(&mut snap.data, "gun", "gun_def");
        put_asset(&mut snap.data, "tome", "tome_def");

        let mut arcane_fold = fold_stat_policy(
            "07261.slot_need.arcane",
            "07261",
            ModifierPayload {
                stat: slot_need_stat(SlotKind::Arcane),
                op: "add".into(),
                value: 1,
                ..ModifierPayload::default()
            },
        );
        // Source = event; subject = attached weapon.
        arcane_fold.shell.subject = Subject::Bound {
            card_id: "gun".into(),
        };

        let (snap, report) = commit(
            snap,
            &[
                Intent::GainInsert {
                    gain: gained("07261.relic", "gun", KIND_TRAIT, "Relic"),
                },
                Intent::ConstraintInsert {
                    policy: arcane_fold,
                },
            ],
        )
        .unwrap();
        assert!(report.created);

        assert!(has_effective_trait(
            &snap.data, &defs, None, "gun", "Relic"
        ));
        assert_eq!(query_slot_need(&snap.data, "gun", SlotKind::Hand, 1), 1);
        assert_eq!(query_slot_need(&snap.data, "gun", SlotKind::Arcane, 0), 1);

        let ctx = AssignCtx {
            data: &snap.data,
            defs: &defs,
            blanks: None,
        };
        // Base: 2 hand + 2 arcane. gun Hand×1 (+Arcane×1 folded), tome Arcane×1 → ok.
        let b = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "arcane:0".into(),
                    kind: SlotKind::Arcane,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "arcane:1".into(),
                    kind: SlotKind::Arcane,
                    filter: SeatFilter::Any,
                },
            ],
            occupiers: vec![
                occ("gun", &[SlotKind::Hand], true),
                occ("tome", &[SlotKind::Arcane], true),
            ],
            deferred: BTreeSet::new(),
        };
        assert!(
            is_assignable(&b, &ctx),
            "07261: gun keeps hand + gains 1 arcane; tome uses other arcane"
        );

        // Fill both arcane with printed needs → gun's extra arcane overflows.
        let crowded = SlotBoard {
            seats: b.seats.clone(),
            occupiers: vec![
                occ("gun", &[SlotKind::Hand], true),
                occ("tome", &[SlotKind::Arcane], true),
                occ("scroll", &[SlotKind::Arcane], true),
            ],
            deferred: BTreeSet::new(),
        };
        assert!(
            is_overflow(&crowded, &ctx),
            "07261 extra arcane need overflows when both arcane seats printed-full"
        );
    }

    /// 08089 Quickdraw Holster — attached Firearm **takes up no hand slots**
    /// → subject FoldStat `set 0` on `slot_need.hand`.
    #[test]
    fn anchor_08089_holster_zeros_attached_hand_occupancy() {
        use crate::intent::{commit, Intent};
        use crate::query::fold_stat_policy;
        use crate::world::{ModifierPayload, Subject};

        let mut snap = Snapshot::default();
        put_asset(&mut snap.data, "holster", "holster_def");
        put_asset(&mut snap.data, "pistol", "pistol_def");
        put_asset(&mut snap.data, "knife", "knife_def");
        put_asset(&mut snap.data, "book", "book_def");

        let mut policy = fold_stat_policy(
            "08089.slot_need.hand",
            "08089",
            ModifierPayload {
                stat: slot_need_stat(SlotKind::Hand),
                op: "set".into(),
                value: 0,
                ..ModifierPayload::default()
            },
        );
        policy.shell.subject = Subject::Bound {
            card_id: "pistol".into(),
        };
        let (snap, _) = commit(
            snap,
            &[Intent::ConstraintInsert { policy }],
        )
        .unwrap();

        assert_eq!(query_slot_need(&snap.data, "pistol", SlotKind::Hand, 1), 0);
        assert_eq!(query_slot_need(&snap.data, "knife", SlotKind::Hand, 1), 1);

        let defs = DefinitionTable::default();
        let ctx = AssignCtx {
            data: &snap.data,
            defs: &defs,
            blanks: None,
        };
        // Holster Body + pistol (hand printed, effective 0) + knife + book → 2 hand needs / 2 seats.
        let b = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "body:0".into(),
                    kind: SlotKind::Body,
                    filter: SeatFilter::Any,
                },
            ],
            occupiers: vec![
                occ("holster", &[SlotKind::Body], true),
                occ("pistol", &[SlotKind::Hand], true),
                occ("knife", &[SlotKind::Hand], true),
                occ("book", &[SlotKind::Hand], true),
            ],
            deferred: BTreeSet::new(),
        };
        assert!(
            is_assignable(&b, &ctx),
            "08089: attached pistol occupies 0 hand → knife+book fit 2 hand seats"
        );
        assert!(!is_assignable(
            &SlotBoard {
                seats: b.seats.clone(),
                occupiers: vec![
                    occ("holster", &[SlotKind::Body], true),
                    occ("pistol", &[SlotKind::Hand], true),
                    occ("knife", &[SlotKind::Hand], true),
                    occ("book", &[SlotKind::Hand], true),
                ],
                deferred: BTreeSet::new(),
            },
            &AssignCtx {
                data: &Data::default(),
                defs: &defs,
                blanks: None,
            }
        ));
    }

    /// 08089 choose filter: Firearm **taking up only 1 hand slot** → effective need == 1.
    #[test]
    fn anchor_08089_attach_filter_one_hand_occupancy() {
        assert_eq!(query_slot_need(&Data::default(), "pistol", SlotKind::Hand, 1), 1);
        assert_eq!(query_slot_need(&Data::default(), "shotgun", SlotKind::Hand, 2), 2);
        // After a lasting -1 fold, a printed Hand×2 could become eligible (not on 08089 text;
        // shows query site is effective occupancy, not raw icons alone).
        use crate::query::fold_stat_policy;
        use crate::world::{ModifierPayload, Subject};
        use std::collections::BTreeMap;
        let mut data = Data::default();
        let mut policy = fold_stat_policy(
            "x.minus_hand",
            "buff",
            ModifierPayload {
                stat: slot_need_stat(SlotKind::Hand),
                op: "add".into(),
                value: -1,
                ..ModifierPayload::default()
            },
        );
        policy.shell.subject = Subject::Bound {
            card_id: "shotgun".into(),
        };
        data.constraints.policies = BTreeMap::from([(policy.shell.id.clone(), policy)]);
        assert_eq!(query_slot_need(&data, "shotgun", SlotKind::Hand, 2), 1);
    }

    #[test]
    fn build_pool_excludes_unrelated_slot_assets() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let mut board = SlotBoard::with_base_seats();
        board.occupiers.push(occ("dog", &[SlotKind::Ally], true));
        board.occupiers.push(occ("vest", &[SlotKind::Body], true));
        board
            .occupiers
            .push(occ("rosary", &[SlotKind::Accessory], true));
        board
            .occupiers
            .push(occ("shrivelling", &[SlotKind::Arcane], true));
        board
            .occupiers
            .push(occ("flashlight", &[SlotKind::Hand], true));
        board.occupiers.push(occ("pistol", &[SlotKind::Hand], true));
        let overflow = with_entering(&board, occ("machete", &[SlotKind::Hand], true));

        let req = offer_slot_discard_choice(&overflow, &ctx)
            .unwrap()
            .unwrap();
        assert_eq!(req.overflowing_kinds, BTreeSet::from([SlotKind::Hand]));
        assert_eq!(
            req.pool,
            BTreeSet::from(["flashlight".into(), "pistol".into()]),
            "Ally/Body/Accessory/Arcane assets must never appear in a Hand overflow pool"
        );
        assert_eq!(req.min_cover_size, 1);
        assert_eq!(req.max_cover_size, 1);
    }

    #[test]
    fn two_hand_entering_requires_both_one_hand_assets_and_excludes_ally() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let mut board = SlotBoard::with_base_seats();
        board.occupiers.push(occ("dog", &[SlotKind::Ally], true));
        board.occupiers.push(occ("h1", &[SlotKind::Hand], true));
        board.occupiers.push(occ("h2", &[SlotKind::Hand], true));
        let overflow = with_entering(
            &board,
            occ("shotgun", &[SlotKind::Hand, SlotKind::Hand], true),
        );

        let req = offer_slot_discard_choice(&overflow, &ctx)
            .unwrap()
            .unwrap();
        assert_eq!(req.pool, BTreeSet::from(["h1".into(), "h2".into()]));
        assert_eq!(req.min_cover_size, 2);
        assert_eq!(req.max_cover_size, 2);
        assert_eq!(
            req.default_selection,
            BTreeSet::from(["h1".into(), "h2".into()])
        );
        assert!(can_select_more(&overflow, &ctx, &BTreeSet::new(), "h1"));
        assert!(can_select_more(
            &overflow,
            &ctx,
            &BTreeSet::from(["h1".into()]),
            "h2"
        ));
        assert!(!can_select_more(&overflow, &ctx, &BTreeSet::new(), "dog"));
    }

    #[test]
    fn mixed_cover_sizes_bounds_and_dead_end_prevention() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        // 4 Hand seats: rifle(2h) + knife(1h) + pistol(1h) + dog(Ally), entering shotgun(2h) -> 6/4 needs.
        // Minimal exact covers: {rifle} (size 1) OR {knife, pistol} (size 2).
        let mut board = SlotBoard::with_base_seats();
        board.push_filtered_seat(SlotKind::Hand, SeatFilter::Any);
        board.push_filtered_seat(SlotKind::Hand, SeatFilter::Any);
        board.occupiers.push(occ("dog", &[SlotKind::Ally], true));
        board
            .occupiers
            .push(occ("rifle", &[SlotKind::Hand, SlotKind::Hand], true));
        board.occupiers.push(occ("knife", &[SlotKind::Hand], true));
        board.occupiers.push(occ("pistol", &[SlotKind::Hand], true));
        let overflow = with_entering(
            &board,
            occ("shotgun", &[SlotKind::Hand, SlotKind::Hand], true),
        );

        let req = offer_slot_discard_choice(&overflow, &ctx)
            .unwrap()
            .unwrap();
        assert_eq!(
            req.pool,
            BTreeSet::from(["knife".into(), "pistol".into(), "rifle".into()])
        );
        assert_eq!(req.min_cover_size, 1);
        assert_eq!(req.max_cover_size, 2);
        // Selecting knife allows pistol, but blocks dead-end {knife, rifle}!
        assert!(can_select_more(
            &overflow,
            &ctx,
            &BTreeSet::from(["knife".into()]),
            "pistol"
        ));
        assert!(!can_select_more(
            &overflow,
            &ctx,
            &BTreeSet::from(["knife".into()]),
            "rifle"
        ));
        assert!(!can_select_more(
            &overflow,
            &ctx,
            &BTreeSet::from(["rifle".into()]),
            "knife"
        ));
    }

    #[test]
    fn restricted_seat_excludes_unhelpful_grant_and_restricted_occupier() {
        let mut defs = DefinitionTable::default();
        defs.insert("knife_def", profile(&["Melee"]));
        defs.insert("torch_def", profile(&[]));
        defs.insert("gun_def", profile(&["Firearm"]));
        defs.insert("book_def", profile(&["Tome"]));
        defs.insert("reliquary_def", profile(&[]));
        let mut data = Data::default();
        put_asset(&mut data, "knife", "knife_def");
        put_asset(&mut data, "torch", "torch_def");
        put_asset(&mut data, "gun", "gun_def");
        put_asset(&mut data, "book", "book_def");
        put_asset(&mut data, "reliquary", "reliquary_def");
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let grant_id = "grant:firearm_hand";
        let b = SlotBoard {
            seats: vec![
                SlotSeat {
                    id: "hand:0".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: "hand:1".into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::Any,
                },
                SlotSeat {
                    id: grant_id.into(),
                    kind: SlotKind::Hand,
                    filter: SeatFilter::trait_named("Firearm"),
                },
            ],
            occupiers: vec![
                occ_granting("reliquary", &[], true, &[grant_id]),
                occ("knife", &[SlotKind::Hand], true),
                occ("torch", &[SlotKind::Hand], true),
                occ("gun", &[SlotKind::Hand], true),
                occ("book", &[SlotKind::Hand], true),
            ],
            deferred: BTreeSet::from(["book".into()]),
        };
        // Only {knife} and {torch} are minimal exact covers; discarding gun or reliquary never helps!
        let req = offer_slot_discard_choice(&b, &ctx).unwrap().unwrap();
        assert_eq!(req.pool, BTreeSet::from(["knife".into(), "torch".into()]));
        assert_eq!(req.min_cover_size, 1);
        assert_eq!(req.max_cover_size, 1);
    }

    #[test]
    fn cascading_grant_revocation_includes_cascade_kind_but_excludes_unrelated_ally() {
        let (data, defs) = any_ctx();
        let ctx = AssignCtx {
            data: &data,
            defs: &defs,
            blanks: None,
        };
        let mut board = SlotBoard::with_base_seats();
        let grant_arcane = "grant:book_of_shadows:arcane:0";
        board.seats.push(SlotSeat {
            id: grant_arcane.into(),
            kind: SlotKind::Arcane,
            filter: SeatFilter::Any,
        });
        board.occupiers.push(occ("dog", &[SlotKind::Ally], true));
        board.occupiers.push(occ_granting(
            "book_of_shadows",
            &[SlotKind::Hand],
            true,
            &[grant_arcane],
        ));
        board
            .occupiers
            .push(occ("flashlight", &[SlotKind::Hand], true));
        board
            .occupiers
            .push(occ("spell1", &[SlotKind::Arcane], true));
        board
            .occupiers
            .push(occ("spell2", &[SlotKind::Arcane], true));
        board
            .occupiers
            .push(occ("spell3", &[SlotKind::Arcane], true));
        let overflow = with_entering(&board, occ("machete", &[SlotKind::Hand], true));

        let req = offer_slot_discard_choice(&overflow, &ctx)
            .unwrap()
            .unwrap();
        assert_eq!(req.overflowing_kinds, BTreeSet::from([SlotKind::Hand]));
        assert_eq!(
            relevant_kinds(&overflow, &ctx),
            BTreeSet::from([SlotKind::Hand, SlotKind::Arcane])
        );
        // Exact covers: {flashlight} (size 1) OR {book_of_shadows, spell_i} (size 2).
        // Guard Dog (Ally) MUST still be excluded!
        assert!(!req.pool.contains("dog"));
        assert!(req.pool.contains("flashlight"));
        assert!(req.pool.contains("book_of_shadows"));
        assert!(req.pool.contains("spell1"));
        assert!(req.pool.contains("spell2"));
        assert!(req.pool.contains("spell3"));
        assert_eq!(req.min_cover_size, 1);
        assert_eq!(req.max_cover_size, 2);
        assert_eq!(req.default_selection, BTreeSet::from(["flashlight".into()]));
    }

    #[test]
    fn snapshot_builder_honors_slot_grants_threat_assets_and_blanks() {
        use crate::characteristic::{BlankMask, BlankTable};
        use crate::world::Region;

        let mut defs = DefinitionTable::default();
        defs.insert(
            "01508",
            PrintedProfile {
                slot_grants: vec![SlotGrantSpec {
                    kind: SlotKind::Hand,
                    count: 2,
                    filter: SeatFilter::trait_named("Tome"),
                }],
                ..Default::default()
            },
        );
        defs.insert(
            "tome_def",
            PrintedProfile {
                traits: BTreeSet::from(["Tome".into()]),
                slots: vec![SlotKind::Hand],
                ..Default::default()
            },
        );
        defs.insert(
            "necro_def",
            PrintedProfile {
                traits: BTreeSet::from(["Item".into(), "Tome".into()]),
                slots: vec![SlotKind::Hand],
                ..Default::default()
            },
        );
        defs.insert(
            "gun_def",
            PrintedProfile {
                slots: vec![SlotKind::Hand],
                ..Default::default()
            },
        );

        let mut snap = Snapshot::default();
        put_asset(&mut snap.data, "tote", "01508");
        put_asset(&mut snap.data, "tome1", "tome_def");
        put_asset(&mut snap.data, "gun1", "gun_def");
        put_asset(&mut snap.data, "gun2", "gun_def");
        put_asset(&mut snap.data, "necro", "necro_def");
        snap.data.board.regions.insert(
            "play_area_inv1".into(),
            Region {
                id: "play_area_inv1".into(),
                place: "play_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["tote".into(), "tome1".into(), "gun1".into(), "gun2".into()],
                ..Default::default()
            },
        );
        snap.data.board.regions.insert(
            "threat_area_inv1".into(),
            Region {
                id: "threat_area_inv1".into(),
                place: "threat_area".into(),
                host_card_id: "inv1".into(),
                card_ids: vec!["necro".into()],
                ..Default::default()
            },
        );

        // With Tote Bag active: 2 Any Hand (gun1, gun2) + 2 Tome Hand (tome1, threat_area necro) -> assignable!
        let board = build_board_from_snapshot(&snap, &defs, "inv1", None);
        let ctx = AssignCtx {
            data: &snap.data,
            defs: &defs,
            blanks: None,
        };
        assert!(
            is_assignable(&board, &ctx),
            "Daisy's Tote Bag +2 Tome Hand must hold tome1 + threat_area necro alongside 2 guns"
        );

        // Blanking Tote Bag removes its 2 Tome Hand seats -> Hand overflows!
        let mut blanks = BlankTable::default();
        blanks.by_card.insert(
            "tote".into(),
            BlankMask {
                abilities: true,
                ..Default::default()
            },
        );
        let blanked_board =
            build_board_from_snapshot_with_blanks(&snap, &defs, Some(&blanks), "inv1", None);
        let blanked_ctx = AssignCtx {
            data: &snap.data,
            defs: &defs,
            blanks: Some(&blanks),
        };
        assert!(is_overflow(&blanked_board, &blanked_ctx));
    }
}
