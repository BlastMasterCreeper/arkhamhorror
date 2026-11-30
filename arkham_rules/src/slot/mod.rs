//! Slot reconcile rules core (43 §3.3) — seats, filters, assignability.
//!
//! Capacity is a multiset of **seats** (kind + optional trait filter), not a bare
//! integer per kind. Overflow ⇔ no legal assignment of card slot-needs onto seats.
//! `clear(S)` is a **static counterfactual** of the post-settle board: remove cards in
//! `S` **and** seats those cards grant (`grants`). Not mid-PI dynamic simulation.
//! PI toggle UX may mirror these predicates; confirmation **must** re-validate here.
//! No COLLECT UI / Gate wiring in this cut.

use std::collections::BTreeSet;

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
    pub fn base_seat_count(self) -> usize {
        match self {
            Self::Hand | Self::Arcane => 2,
            Self::Tarot | Self::Ally | Self::Body | Self::Accessory => 1,
        }
    }
}

/// Who may sit in a seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeatFilter {
    /// Unrestricted.
    Any,
    /// Card must bear this trait (ArkhamDB trait string, e.g. `"Firearm"`).
    Trait(String),
}

impl SeatFilter {
    pub fn allows(&self, card_traits: &BTreeSet<String>) -> bool {
        match self {
            Self::Any => true,
            Self::Trait(t) => card_traits.contains(t),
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

/// One in-play / threat asset that needs seats (and may grant seats).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotOccupier {
    pub card_id: String,
    /// Slot icons on the card (one entry per seat needed), e.g. `[Hand, Hand]`.
    pub need: Vec<SlotKind>,
    pub traits: BTreeSet<String>,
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
            filter: SeatFilter::Trait(trait_name),
        });
    }
}

/// Demand token: one needed seat icon from one card.
#[derive(Clone, Debug)]
struct Demand {
    card_id: String,
    kind: SlotKind,
    traits: BTreeSet<String>,
}

fn demands_for(occupiers: &[SlotOccupier]) -> Vec<Demand> {
    let mut out = Vec::new();
    for o in occupiers {
        for kind in &o.need {
            out.push(Demand {
                card_id: o.card_id.clone(),
                kind: *kind,
                traits: o.traits.clone(),
            });
        }
    }
    out
}

fn seat_allows(seat: &SlotSeat, d: &Demand) -> bool {
    seat.kind == d.kind && seat.filter.allows(&d.traits)
}

/// DFS bipartite matching: demand index → seat index.
fn find_assignable(seats: &[SlotSeat], demands: &[Demand]) -> bool {
    if demands.is_empty() {
        return true;
    }
    let n_d = demands.len();
    let n_s = seats.len();
    if n_d > n_s {
        return false;
    }
    // adj[d] = seat indices
    let mut adj = vec![Vec::new(); n_d];
    for (di, d) in demands.iter().enumerate() {
        for (si, seat) in seats.iter().enumerate() {
            if seat_allows(seat, d) {
                adj[di].push(si);
            }
        }
        if adj[di].is_empty() {
            return false;
        }
    }
    let mut mate_seat = vec![None; n_s]; // seat → demand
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

/// True iff every slot-need can be placed on a distinct matching seat (filters honored).
pub fn is_assignable(board: &SlotBoard) -> bool {
    find_assignable(&board.seats, &demands_for(&board.occupiers))
}

pub fn is_overflow(board: &SlotBoard) -> bool {
    !is_assignable(board)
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
pub fn clears_overflow(board: &SlotBoard, ids: &BTreeSet<String>) -> bool {
    if !is_overflow(board) {
        return ids.is_empty();
    }
    let after = board_after_discard(board, ids);
    find_assignable(&after.seats, &demands_for(&after.occupiers))
}

/// Exact cover: clears overflow, and no proper subset also clears (minimal by inclusion).
pub fn exact_cover(board: &SlotBoard, ids: &BTreeSet<String>) -> bool {
    if !clears_overflow(board, ids) {
        return false;
    }
    if ids.is_empty() {
        return !is_overflow(board);
    }
    for id in ids {
        let mut smaller = ids.clone();
        smaller.remove(id);
        if clears_overflow(board, &smaller) {
            return false;
        }
    }
    true
}

/// Default pool: can_leave occupiers not deferred. If no exact cover exists in that
/// pool, expand with `deferred ∩ can_leave` (43 §3.3.3).
pub fn build_pool(board: &SlotBoard) -> BTreeSet<String> {
    let base: BTreeSet<String> = board
        .occupiers
        .iter()
        .filter(|o| o.can_leave && !board.deferred.contains(&o.card_id))
        .map(|o| o.card_id.clone())
        .collect();
    if has_any_exact_cover(board, &base) {
        return base;
    }
    let mut expanded = base;
    for o in &board.occupiers {
        if o.can_leave && board.deferred.contains(&o.card_id) {
            expanded.insert(o.card_id.clone());
        }
    }
    expanded
}

fn has_any_exact_cover(board: &SlotBoard, pool: &BTreeSet<String>) -> bool {
    if !is_overflow(board) {
        return true;
    }
    let cards: Vec<String> = pool.iter().cloned().collect();
    let n = cards.len();
    if n > 16 {
        return false;
    }
    for mask in 1u32..(1u32 << n) {
        let mut s = BTreeSet::new();
        for (i, id) in cards.iter().enumerate() {
            if mask & (1 << i) != 0 {
                s.insert(id.clone());
            }
        }
        if exact_cover(board, &s) {
            return true;
        }
    }
    false
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlotSelectionError {
    NotInPool(String),
    CannotLeave(String),
    NotExactCover,
    NoOverflow,
}

/// Core re-validation after PI confirm (43 §3.3.5).
pub fn validate_discard_selection(
    board: &SlotBoard,
    selection: &BTreeSet<String>,
) -> Result<(), SlotSelectionError> {
    if !is_overflow(board) {
        return if selection.is_empty() {
            Ok(())
        } else {
            Err(SlotSelectionError::NoOverflow)
        };
    }
    let pool = build_pool(board);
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
    if exact_cover(board, selection) {
        Ok(())
    } else {
        Err(SlotSelectionError::NotExactCover)
    }
}

/// PI helper: may toggle `card` ON given current selection?
/// — false if selection already exact_cover; false if `S∪{c}` clears but is not
///   minimal (non-exact); false if card ∉ pool.
pub fn can_select_more(
    board: &SlotBoard,
    selected: &BTreeSet<String>,
    card: &str,
) -> bool {
    if selected.contains(card) {
        return false;
    }
    if exact_cover(board, selected) {
        return false; // 一旦满足 → 禁再点选
    }
    let pool = build_pool(board);
    if !pool.contains(card) {
        return false;
    }
    let mut next = selected.clone();
    next.insert(card.to_string());
    if clears_overflow(board, &next) {
        // 不可「超额」成非极小清超集
        return exact_cover(board, &next);
    }
    true
}

/// PI helper: confirm gate — only when exact_cover.
pub fn can_confirm(board: &SlotBoard, selected: &BTreeSet<String>) -> bool {
    validate_discard_selection(board, selected).is_ok()
}

/// Diagnostic: how many unrestricted seats of `kind` vs how many needs of that kind
/// that cannot use any restricted seat of that kind. Not authoritative for overflow.
pub fn unrestricted_kind_pressure(board: &SlotBoard, kind: SlotKind) -> (usize, usize) {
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
        for n in &o.need {
            if *n != kind {
                continue;
            }
            let can_use_restricted = restricted.iter().any(|s| s.filter.allows(&o.traits));
            if !can_use_restricted {
                hard_needs += 1;
            }
        }
    }
    (unrestricted, hard_needs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn occ(
        id: &str,
        need: &[SlotKind],
        traits: &[&str],
        can_leave: bool,
    ) -> SlotOccupier {
        SlotOccupier {
            card_id: id.into(),
            need: need.to_vec(),
            traits: traits.iter().map(|t| (*t).into()).collect(),
            can_leave,
            grants: Vec::new(),
        }
    }

    fn occ_granting(
        id: &str,
        need: &[SlotKind],
        traits: &[&str],
        can_leave: bool,
        grants: &[&str],
    ) -> SlotOccupier {
        let mut o = occ(id, need, traits, can_leave);
        o.grants = grants.iter().map(|g| (*g).into()).collect();
        o
    }

    fn hand_board_three() -> SlotBoard {
        // 2 unrestricted hand seats; three 1-hand assets; new deferred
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
                occ("a", &[SlotKind::Hand], &[], true),
                occ("b", &[SlotKind::Hand], &[], true),
                occ("c_new", &[SlotKind::Hand], &[], true),
            ],
            deferred: BTreeSet::from(["c_new".into()]),
        }
    }

    #[test]
    fn overflow_when_needs_exceed_matching_seats() {
        let b = hand_board_three();
        assert!(is_overflow(&b));
        assert!(!is_assignable(&b));
    }

    #[test]
    fn deficit_pool_defers_new_card() {
        let b = hand_board_three();
        let pool = build_pool(&b);
        assert!(pool.contains("a"));
        assert!(pool.contains("b"));
        assert!(!pool.contains("c_new"));
    }

    #[test]
    fn exact_cover_single_hand() {
        let b = hand_board_three();
        let s = BTreeSet::from(["a".into()]);
        assert!(exact_cover(&b, &s));
        assert!(validate_discard_selection(&b, &s).is_ok());
        let both = BTreeSet::from(["a".into(), "b".into()]);
        assert!(!exact_cover(&b, &both));
        assert_eq!(
            validate_discard_selection(&b, &both),
            Err(SlotSelectionError::NotExactCover)
        );
    }

    #[test]
    fn once_exact_cannot_select_more() {
        let b = hand_board_three();
        let selected = BTreeSet::from(["a".into()]);
        assert!(can_confirm(&b, &selected));
        assert!(!can_select_more(&b, &selected, "b"));
    }

    #[test]
    fn restricted_firearm_seat_not_usable_by_non_firearm() {
        // 2 Any hand + 1 Firearm-only; three non-firearm 1-hand → overflow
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
                occ("knife", &[SlotKind::Hand], &["Melee"], true),
                occ("torch", &[SlotKind::Hand], &[], true),
                occ("book", &[SlotKind::Hand], &["Tome"], true),
            ],
            deferred: BTreeSet::new(),
        };
        b.push_restricted_seat(SlotKind::Hand, "Firearm");
        assert_eq!(b.seats.len(), 3);
        assert!(is_overflow(&b), "Firearm seat cannot absorb non-Firearm needs");
    }

    #[test]
    fn firearm_can_sit_in_restricted_seat_avoiding_overflow() {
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
                occ("knife", &[SlotKind::Hand], &["Melee"], true),
                occ("torch", &[SlotKind::Hand], &[], true),
                occ("gun", &[SlotKind::Hand], &["Firearm", "Weapon"], true),
            ],
            deferred: BTreeSet::new(),
        };
        b.push_restricted_seat(SlotKind::Hand, "Firearm");
        assert!(
            is_assignable(&b),
            "gun uses Firearm seat; others use Any seats"
        );
    }

    #[test]
    fn deferred_opens_when_only_new_card_can_cover() {
        let b = SlotBoard {
            seats: vec![SlotSeat {
                id: "hand:0".into(),
                kind: SlotKind::Hand,
                filter: SeatFilter::Any,
            }],
            occupiers: vec![
                occ("locked", &[SlotKind::Hand], &[], false),
                occ("new", &[SlotKind::Hand], &[], true),
            ],
            deferred: BTreeSet::from(["new".into()]),
        };
        assert!(is_overflow(&b));
        let pool = build_pool(&b);
        assert!(pool.contains("new"));
        assert!(!pool.contains("locked"));
        assert!(validate_discard_selection(&b, &BTreeSet::from(["new".into()])).is_ok());
    }

    #[test]
    fn body_hand_restraint_style() {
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
                occ(
                    "restraint",
                    &[SlotKind::Hand, SlotKind::Body],
                    &[],
                    false,
                ),
                occ("glove", &[SlotKind::Hand], &[], true),
                occ(
                    "new_weapon",
                    &[SlotKind::Hand, SlotKind::Body],
                    &["Weapon"],
                    true,
                ),
            ],
            deferred: BTreeSet::from(["new_weapon".into()]),
        };
        assert!(is_overflow(&b));
        assert!(!clears_overflow(&b, &BTreeSet::from(["glove".into()])));
        let pool = build_pool(&b);
        assert!(pool.contains("new_weapon"));
        assert!(exact_cover(&b, &BTreeSet::from(["new_weapon".into()])));
    }

    #[test]
    fn reject_selection_not_in_pool() {
        let b = hand_board_three();
        assert_eq!(
            validate_discard_selection(&b, &BTreeSet::from(["c_new".into()])),
            Err(SlotSelectionError::NotInPool("c_new".into()))
        );
    }

    #[test]
    fn non_minimal_clear_rejected_by_can_select_more() {
        // 2 seats, cards a,b,c all 1-hand → need discard 1.
        // Selecting {a,b} clears but is not minimal → can_select_more from {a} to b is false
        // (already exact after a).
        let b = hand_board_three();
        let selected = BTreeSet::from(["a".into()]);
        assert!(!can_select_more(&b, &selected, "b"));
    }

    #[test]
    fn clear_revokes_granted_seats_in_same_counterfactual() {
        // Base: 2 Any hand. Reliquary grants +1 Firearm hand (no need of its own).
        // Occupiers: knife, torch, gun — assignable with the grant.
        // Add book (deferred) → overflow (4 needs / 3 seats).
        // Discarding reliquary alone would free nothing useful and revoke Firearm seat
        // → still 3 needs on 2 seats → does NOT clear.
        // Discarding book alone → 3 needs on 3 seats → clears / exact.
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
                    filter: SeatFilter::Trait("Firearm".into()),
                },
            ],
            occupiers: vec![
                occ_granting("reliquary", &[], &[], true, &[grant_id]),
                occ("knife", &[SlotKind::Hand], &["Melee"], true),
                occ("torch", &[SlotKind::Hand], &[], true),
                occ("gun", &[SlotKind::Hand], &["Firearm"], true),
                occ("book", &[SlotKind::Hand], &["Tome"], true),
            ],
            deferred: BTreeSet::from(["book".into()]),
        };
        assert!(is_overflow(&b));
        assert!(
            !clears_overflow(&b, &BTreeSet::from(["reliquary".into()])),
            "discarding grant card must revoke its seat in clear()"
        );
        assert!(exact_cover(&b, &BTreeSet::from(["book".into()])));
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
}
