//! Slot reconcile rules core (43 §3.3) — capacity / pool / exact_cover.
//!
//! PI toggle UX may mirror these predicates; confirmation **must** re-validate here.
//! No COLLECT UI / Gate wiring in this cut.

use std::collections::{BTreeMap, BTreeSet};

/// Printed slot kinds (Grimoire base capacities).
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
    pub fn base_capacity(self) -> i32 {
        match self {
            Self::Hand | Self::Arcane => 2,
            Self::Tarot => 1,
            Self::Ally | Self::Body | Self::Accessory => 1,
        }
    }
}

/// One in-play / threat asset occupying slots under a controller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotOccupier {
    pub card_id: String,
    /// Slots this card currently occupies (kind → count).
    pub occupies: BTreeMap<SlotKind, i32>,
    /// Permanent / cannot-leave / Restriction → false.
    pub can_leave: bool,
}

/// Snapshot of one controller's slot board for reconcile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotBoard {
    /// Effective capacity (base ± grants); missing kinds → [`SlotKind::base_capacity`].
    pub capacity: BTreeMap<SlotKind, i32>,
    pub occupiers: Vec<SlotOccupier>,
    /// Entering card(s) deferred until pool has no exact cover (03530 gap-fill).
    pub deferred: BTreeSet<String>,
}

impl SlotBoard {
    pub fn capacity_of(&self, kind: SlotKind) -> i32 {
        self.capacity
            .get(&kind)
            .copied()
            .unwrap_or_else(|| kind.base_capacity())
    }
}

/// Sum occupied seats per kind.
pub fn occupied(board: &SlotBoard) -> BTreeMap<SlotKind, i32> {
    let mut out = BTreeMap::new();
    for o in &board.occupiers {
        for (k, n) in &o.occupies {
            if *n > 0 {
                *out.entry(*k).or_insert(0) += *n;
            }
        }
    }
    out
}

/// `max(0, occupied − capacity)` per kind that appears in occupied or capacity.
pub fn deficit(board: &SlotBoard) -> BTreeMap<SlotKind, i32> {
    let occ = occupied(board);
    let mut kinds: BTreeSet<SlotKind> = occ.keys().copied().collect();
    kinds.extend(board.capacity.keys().copied());
    // Also consider base kinds that might only appear via capacity_of default.
    for o in &board.occupiers {
        kinds.extend(o.occupies.keys().copied());
    }
    let mut out = BTreeMap::new();
    for k in kinds {
        let d = occ.get(&k).copied().unwrap_or(0) - board.capacity_of(k);
        if d > 0 {
            out.insert(k, d);
        }
    }
    out
}

pub fn is_overflow(board: &SlotBoard) -> bool {
    !deficit(board).is_empty()
}

fn occupier<'a>(board: &'a SlotBoard, card_id: &str) -> Option<&'a SlotOccupier> {
    board.occupiers.iter().find(|o| o.card_id == card_id)
}

/// Slots freed if `ids` leave play (sum of their occupies).
pub fn freed_by(board: &SlotBoard, ids: &BTreeSet<String>) -> BTreeMap<SlotKind, i32> {
    let mut out = BTreeMap::new();
    for id in ids {
        if let Some(o) = occupier(board, id) {
            for (k, n) in &o.occupies {
                if *n > 0 {
                    *out.entry(*k).or_insert(0) += *n;
                }
            }
        }
    }
    out
}

/// After removing `ids`, no kind remains over capacity.
pub fn clears_overflow(board: &SlotBoard, ids: &BTreeSet<String>) -> bool {
    let def = deficit(board);
    if def.is_empty() {
        return ids.is_empty();
    }
    let freed = freed_by(board, ids);
    for (k, need) in &def {
        if freed.get(k).copied().unwrap_or(0) < *need {
            return false;
        }
    }
    true
}

/// Exact cover: clears overflow, and no proper subset also clears (minimal by inclusion).
pub fn exact_cover(board: &SlotBoard, ids: &BTreeSet<String>) -> bool {
    if !clears_overflow(board, ids) {
        return false;
    }
    if ids.is_empty() {
        return !is_overflow(board);
    }
    // Minimal: no proper subset clears.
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
    // Enumerate subsets of pool (thin cut: small n). Empty only if no overflow.
    if !is_overflow(board) {
        return true;
    }
    let cards: Vec<String> = pool.iter().cloned().collect();
    let n = cards.len();
    if n > 16 {
        // Safety: do not explode; treat as "unknown — expand deferred" by returning false.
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
        match occupier(board, id) {
            Some(o) if o.can_leave => {}
            _ => return Err(SlotSelectionError::CannotLeave(id.clone())),
        }
    }
    if exact_cover(board, selection) {
        Ok(())
    } else {
        Err(SlotSelectionError::NotExactCover)
    }
}

/// PI helper: may toggle `card` ON given current selection?
/// — false if selection already exact_cover; false if adding would overshoot any
///   overflowing kind's deficit; false if card ∉ pool.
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
    let def = deficit(board);
    let mut next = selected.clone();
    next.insert(card.to_string());
    let freed = freed_by(board, &next);
    for (k, need) in &def {
        if freed.get(k).copied().unwrap_or(0) > *need {
            return false; // 不可超额
        }
    }
    true
}

/// PI helper: confirm gate — only when exact_cover.
pub fn can_confirm(board: &SlotBoard, selected: &BTreeSet<String>) -> bool {
    validate_discard_selection(board, selected).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn occ(id: &str, slots: &[(SlotKind, i32)], can_leave: bool) -> SlotOccupier {
        SlotOccupier {
            card_id: id.into(),
            occupies: slots.iter().copied().collect(),
            can_leave,
        }
    }

    fn board_hand_overflow() -> SlotBoard {
        // capacity hand=2; three hand assets → deficit hand=1
        SlotBoard {
            capacity: BTreeMap::from([(SlotKind::Hand, 2)]),
            occupiers: vec![
                occ("a", &[(SlotKind::Hand, 1)], true),
                occ("b", &[(SlotKind::Hand, 1)], true),
                occ("c_new", &[(SlotKind::Hand, 1)], true),
            ],
            deferred: BTreeSet::from(["c_new".into()]),
        }
    }

    #[test]
    fn deficit_and_pool_defers_new_card() {
        let b = board_hand_overflow();
        assert_eq!(deficit(&b).get(&SlotKind::Hand), Some(&1));
        let pool = build_pool(&b);
        assert!(pool.contains("a"));
        assert!(pool.contains("b"));
        assert!(!pool.contains("c_new")); // exact cover exists without deferred
    }

    #[test]
    fn exact_cover_single_hand() {
        let b = board_hand_overflow();
        let s = BTreeSet::from(["a".into()]);
        assert!(exact_cover(&b, &s));
        assert!(validate_discard_selection(&b, &s).is_ok());
        let both = BTreeSet::from(["a".into(), "b".into()]);
        assert!(!exact_cover(&b, &both)); // not minimal
        assert_eq!(
            validate_discard_selection(&b, &both),
            Err(SlotSelectionError::NotExactCover)
        );
    }

    #[test]
    fn once_exact_cannot_select_more() {
        let b = board_hand_overflow();
        let selected = BTreeSet::from(["a".into()]);
        assert!(can_confirm(&b, &selected));
        assert!(!can_select_more(&b, &selected, "b"));
    }

    #[test]
    fn deferred_opens_when_only_new_card_can_cover() {
        // Hand cap 1; only deferred new card can leave; old is locked.
        let b = SlotBoard {
            capacity: BTreeMap::from([(SlotKind::Hand, 1)]),
            occupiers: vec![
                occ("locked", &[(SlotKind::Hand, 1)], false),
                occ("new", &[(SlotKind::Hand, 1)], true),
            ],
            deferred: BTreeSet::from(["new".into()]),
        };
        assert_eq!(deficit(&b).get(&SlotKind::Hand), Some(&1));
        let pool = build_pool(&b);
        assert!(pool.contains("new"));
        assert!(!pool.contains("locked"));
        let s = BTreeSet::from(["new".into()]);
        assert!(validate_discard_selection(&b, &s).is_ok());
    }

    #[test]
    fn body_hand_restraint_style_two_kind_deficit() {
        // Cap hand=2 body=1; occupy hand×2 + body×1 from restraint, plus new hand+body asset.
        // deficit hand=1 body=1; must discard something freeing both, or two cards.
        let b = SlotBoard {
            capacity: BTreeMap::from([(SlotKind::Hand, 2), (SlotKind::Body, 1)]),
            occupiers: vec![
                occ(
                    "restraint",
                    &[(SlotKind::Hand, 1), (SlotKind::Body, 1)],
                    false,
                ),
                occ("glove", &[(SlotKind::Hand, 1)], true),
                occ(
                    "new_weapon",
                    &[(SlotKind::Hand, 1), (SlotKind::Body, 1)],
                    true,
                ),
            ],
            deferred: BTreeSet::from(["new_weapon".into()]),
        };
        // occ: hand=3 body=2 → deficit hand=1 body=1
        assert_eq!(deficit(&b)[&SlotKind::Hand], 1);
        assert_eq!(deficit(&b)[&SlotKind::Body], 1);
        // glove alone frees 1 hand — not enough body
        assert!(!clears_overflow(
            &b,
            &BTreeSet::from(["glove".into()])
        ));
        // without deferred, no exact cover → pool expands to include new_weapon
        let pool = build_pool(&b);
        assert!(pool.contains("new_weapon"));
        assert!(pool.contains("glove"));
        let s = BTreeSet::from(["new_weapon".into()]);
        assert!(exact_cover(&b, &s));
        assert!(validate_discard_selection(&b, &s).is_ok());
    }

    #[test]
    fn reject_selection_not_in_pool() {
        let b = board_hand_overflow();
        let s = BTreeSet::from(["c_new".into()]);
        assert_eq!(
            validate_discard_selection(&b, &s),
            Err(SlotSelectionError::NotInPool("c_new".into()))
        );
    }

    #[test]
    fn overshoot_toggle_rejected() {
        // deficit hand=1; two-hand card would free 2 > 1
        let b = SlotBoard {
            capacity: BTreeMap::from([(SlotKind::Hand, 2)]),
            occupiers: vec![
                occ("twohand", &[(SlotKind::Hand, 2)], true),
                occ("one", &[(SlotKind::Hand, 1)], true),
            ],
            deferred: BTreeSet::new(),
        };
        // occ=3 cap=2 deficit=1; selecting twohand frees 2 > 1
        let empty = BTreeSet::new();
        assert!(!can_select_more(&b, &empty, "twohand"));
        assert!(can_select_more(&b, &empty, "one"));
    }
}
