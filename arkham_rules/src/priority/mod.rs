//! Framework priority queue (15 §4.0.5.2 · trigger dequeue order).
//!
//! **Timing itself has no priority.** Same timing emit → enqueue many
//! *responders / settlement bodies* → drain **higher priority first**.
//! Tie-break: `stable_key` ascending, then insertion order.
//!
//! Encounter constants mirror GD `EncounterDrawPriority`.
//! Revelation priority and when priority are **separate dimensions**.
//! Do **not** enqueue `PLAYER_WHEN_DRAW` (95) and `REVELATION` (90) on one
//! queue and drain them as if they were the same ranking.
//! `PLAYER_WHEN_DRAW` is the band for reactions / Fast that answer the draw
//! WHEN window — not a priority of the “when you draw” timing itself.
//! `REVELATION` is the independent revelation-class settlement band.

/// Encounter-draw FrameworkPriority bands (design/15 · GD EncounterDrawPriority).
pub mod encounter {
    pub const PERIL_REGISTER: i32 = 100;
    /// Responders in the draw WHEN window (reaction / Fast) — not “timing=95”.
    /// Not comparable with [`REVELATION`].
    pub const PLAYER_WHEN_DRAW: i32 = 95;
    /// Revelation-class settlement. Not a when-window rank.
    pub const REVELATION: i32 = 90;
    pub const G4_TYPE_RESOLVE: i32 = 80;
    pub const AFTER_CARD: i32 = 75;
}

/// Bands for the shared **after-card-settle** emit (play finalize / encounter after body).
///
/// Only compare within that emit — do **not** rank these against [`encounter`] bands
/// on `ENCOUNTER_CARD_DRAWN` (different timing).
pub mod after_settle {
    /// Framework limbo cleanup nest: still in limbo → discard (not effect CREATED).
    pub const LIMBO_CLEANUP: i32 = 80;
    /// After-card / Surge-class responders on the same settle emit.
    pub const AFTER_CARD: i32 = 75;
}

/// Default bands for rules-builtin / keyword mounts outside encounter draw.
pub mod mount_band {
    /// Rules-builtin nest (auto-engage, …).
    pub const RULES_BUILTIN: i32 = 50;
    /// Keyword LISTENER (Hunter, Patrol, …).
    pub const KEYWORD: i32 = 40;
}

#[derive(Clone, Debug)]
struct Queued<T> {
    priority: i32,
    stable_key: String,
    insert_ord: u64,
    item: T,
}

/// Priority queue for one timing emit (thin FrameworkPriority shell).
#[derive(Clone, Debug)]
pub struct PriorityQueue<T> {
    next_ord: u64,
    items: Vec<Queued<T>>,
}

impl<T> Default for PriorityQueue<T> {
    fn default() -> Self {
        Self {
            next_ord: 0,
            items: Vec::new(),
        }
    }
}

impl<T> PriorityQueue<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn enqueue(&mut self, priority: i32, stable_key: impl Into<String>, item: T) {
        let ord = self.next_ord;
        self.next_ord = self.next_ord.saturating_add(1);
        self.items.push(Queued {
            priority,
            stable_key: stable_key.into(),
            insert_ord: ord,
            item,
        });
    }

    /// Drain all entries: higher `priority` first; same priority → `stable_key`
    /// ascending; still tied → earlier enqueue first.
    pub fn drain_sorted(&mut self) -> Vec<T> {
        self.items.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.stable_key.cmp(&b.stable_key))
                .then_with(|| a.insert_ord.cmp(&b.insert_ord))
        });
        self.items.drain(..).map(|q| q.item).collect()
    }

    /// Peek sorted keys without consuming (tests / diagnostics).
    pub fn sorted_keys(&self) -> Vec<(i32, String)> {
        let mut view: Vec<_> = self
            .items
            .iter()
            .map(|q| (q.priority, q.stable_key.clone(), q.insert_ord))
            .collect();
        view.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        view.into_iter().map(|(p, k, _)| (p, k)).collect()
    }
}

/// Seed the encounter-draw **settlement** bands for one card (skeleton for P-ENC).
///
/// When-draw is a simultaneous listen beat, not a queue item ranked against
/// revelation. Callers open that beat separately.
pub fn enqueue_encounter_draw_framework(
    q: &mut PriorityQueue<&'static str>,
    card_id: &str,
) {
    q.enqueue(
        encounter::PERIL_REGISTER,
        format!("peril:{card_id}"),
        "peril",
    );
    q.enqueue(
        encounter::REVELATION,
        format!("revelation:{card_id}"),
        "revelation",
    );
    q.enqueue(
        encounter::G4_TYPE_RESOLVE,
        format!("g4:{card_id}"),
        "g4",
    );
    q.enqueue(
        encounter::AFTER_CARD,
        format!("after:{card_id}"),
        "after_card",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn higher_priority_drains_first() {
        let mut q = PriorityQueue::new();
        q.enqueue(80, "g4", "g4");
        q.enqueue(100, "peril", "peril");
        q.enqueue(90, "rev", "rev");
        q.enqueue(70, "low", "low");
        q.enqueue(75, "after", "after");
        assert_eq!(
            q.drain_sorted(),
            vec!["peril", "rev", "g4", "after", "low"]
        );
    }

    #[test]
    fn same_priority_stable_key_then_insert() {
        let mut q = PriorityQueue::new();
        q.enqueue(80, "b", 1);
        q.enqueue(80, "a", 2);
        q.enqueue(80, "a", 3); // same key — insertion order
        assert_eq!(q.drain_sorted(), vec![2, 3, 1]);
    }

    #[test]
    fn encounter_skeleton_order() {
        let mut q = PriorityQueue::new();
        enqueue_encounter_draw_framework(&mut q, "C1");
        assert_eq!(
            q.drain_sorted(),
            vec!["peril", "revelation", "g4", "after_card"]
        );
        assert_eq!(encounter::REVELATION, 90);
        assert_eq!(encounter::PLAYER_WHEN_DRAW, 95);
        assert!(encounter::REVELATION > encounter::G4_TYPE_RESOLVE);
        // 95 and 90 are different dimensions; do not rank them against each other.
    }

    #[test]
    fn after_settle_limbo_cleanup_above_after_responders() {
        assert!(after_settle::LIMBO_CLEANUP > after_settle::AFTER_CARD);
        assert_eq!(after_settle::LIMBO_CLEANUP, 80);
        assert_eq!(after_settle::AFTER_CARD, 75);
        let mut q = PriorityQueue::new();
        q.enqueue(after_settle::AFTER_CARD, "surge", "after");
        q.enqueue(after_settle::LIMBO_CLEANUP, "limbo", "cleanup");
        assert_eq!(q.drain_sorted(), vec!["cleanup", "after"]);
    }
}
