//! Dual-mode randomness engine for `arkham_rules`.
//!
//! Two player-selectable modes:
//! - [`RngMode::FixedPerSave`]: Each save carries `(root_seed, cursor)` inside `Snapshot.run.rng`.
//!   Only resolutions that genuinely consume randomness (chaos bag draws, deck shuffles,
//!   random discards, random auto-choices) advance `cursor`. Undoing restores `cursor`,
//!   guaranteeing identical random outcomes even if intervening non-random player actions change.
//! - [`RngMode::FullRandom`]: Every random resolution consumes from a non-rolled-back
//!   entropy stream outside `Snapshot`, so undoing and repeating rolls fresh outcomes.
//!
//! Uses SplitMix64 + 128-bit Lemire multiply-high scaling (zero low-bit LCG bias, zero extra crates).

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::world::Snapshot;

/// Default deterministic seed for headless tests / unseeded sessions.
/// Chosen so `Snapshot` starts cleanly reproducible without OS entropy unless requested.
pub const DEFAULT_ROOT_SEED: u64 = 0x000A_8C01_9260_0001;

/// Golden-ratio Weyl increment for SplitMix64 stream indexing.
const SPLITMIX_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// Mask keeping freshly generated seeds within positive 52-bit non-zero range so they
/// round-trip losslessly across Rust `u64`, Godot `i64`, and JSON IEEE-754 numbers.
const PORTABLE_SEED_MASK: u64 = 0x000F_FFFF_FFFF_FFFF;

static FULL_RANDOM_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Randomness mode for a game session / save.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RngMode {
    /// Save-fixed deterministic PRNG stream (anti-SL / undo-invariant).
    #[default]
    FixedPerSave,
    /// Full live randomness: undoing and repeating rolls fresh entropy every time.
    FullRandom,
}

impl RngMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FixedPerSave => "fixed_per_save",
            Self::FullRandom => "full_random",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "fixed_per_save" | "fixed" | "deterministic" => Some(Self::FixedPerSave),
            "full_random" | "random" | "true_random" => Some(Self::FullRandom),
            _ => None,
        }
    }
}

/// Persisted RNG stream state stored inside [`crate::world::Run`] (serialized in every save & undo checkpoint).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RngState {
    #[serde(default)]
    pub mode: RngMode,
    #[serde(default = "default_root_seed")]
    pub root_seed: u64,
    #[serde(default)]
    pub cursor: u64,
}

fn default_root_seed() -> u64 {
    DEFAULT_ROOT_SEED
}

impl Default for RngState {
    fn default() -> Self {
        Self {
            mode: RngMode::FixedPerSave,
            root_seed: DEFAULT_ROOT_SEED,
            cursor: 0,
        }
    }
}

impl RngState {
    pub fn with_seed(mode: RngMode, root_seed: u64) -> Self {
        Self {
            mode,
            root_seed: if root_seed == 0 {
                DEFAULT_ROOT_SEED
            } else {
                root_seed
            },
            cursor: 0,
        }
    }
}

/// SplitMix64 single-step mixer — full 64-bit avalanche with zero low-bit modulus bias.
#[inline]
pub fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(SPLITMIX_GAMMA);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// Pure O(1) lookup of the `cursor`-th pseudorandom `u64` in `root_seed`'s stream.
#[inline]
pub fn draw_at(root_seed: u64, cursor: u64) -> u64 {
    splitmix64(root_seed.wrapping_add(cursor.wrapping_mul(SPLITMIX_GAMMA)))
}

/// Unbiased index in `0..len` via 128-bit multiply-high (no low-bit bias on powers of 2 like 16).
#[inline]
pub fn bounded_usize(val: u64, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    (((val as u128) * (len as u128)) >> 64) as usize
}

/// Generate a fresh non-zero OS-entropy seed (52-bit portable across Rust/GDExtension/JSON).
pub fn fresh_entropy_seed() -> u64 {
    let raw = next_full_random_u64();
    (raw & PORTABLE_SEED_MASK) | 1
}

/// Draw a fresh 64-bit value from process/OS entropy (NEVER rolled back by Undo or Snapshot reload).
pub fn next_full_random_u64() -> u64 {
    let seq = FULL_RANDOM_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    // `RandomState::new()` pulls fresh per-call OS entropy (SipHash keys) from std!
    let mut h = RandomState::new().build_hasher();
    h.write_u64(seq);
    h.write_u64(nanos);
    splitmix64(h.finish() ^ nanos.rotate_left(17) ^ seq.wrapping_mul(SPLITMIX_GAMMA))
}

/// Consume the next `u64` according to `snap.run.rng.mode`:
/// - `FixedPerSave`: reads `draw_at(root_seed, cursor)` and increments `snap.run.rng.cursor`.
/// - `FullRandom`: reads fresh entropy from [`next_full_random_u64`] without touching `cursor`.
pub fn next_u64_for_snap(snap: &mut Snapshot, fallback_seed: u64) -> u64 {
    match snap.run.rng.mode {
        RngMode::FullRandom => next_full_random_u64(),
        RngMode::FixedPerSave => {
            if snap.run.rng.root_seed == 0 {
                snap.run.rng.root_seed = if fallback_seed != 0 {
                    fallback_seed
                } else {
                    DEFAULT_ROOT_SEED
                };
            }
            let c = snap.run.rng.cursor;
            snap.run.rng.cursor = c.wrapping_add(1);
            draw_at(snap.run.rng.root_seed, c)
        }
    }
}

/// Consume an unbiased index in `0..len` according to `snap.run.rng.mode`.
pub fn next_bounded_for_snap(snap: &mut Snapshot, fallback_seed: u64, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let v = next_u64_for_snap(snap, fallback_seed);
    bounded_usize(v, len)
}

/// Fisher-Yates shuffle of `items` using `snap`'s active RNG mode.
pub fn shuffle_slice_for_snap(snap: &mut Snapshot, fallback_seed: u64, items: &mut [String]) {
    if items.len() <= 1 {
        return;
    }
    for i in (1..items.len()).rev() {
        let j = next_bounded_for_snap(snap, fallback_seed, i + 1);
        items.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_per_save_is_strictly_reproducible_across_snapshot_restore() {
        let mut s1 = Snapshot::default();
        s1.run.rng = RngState::with_seed(RngMode::FixedPerSave, 424242);
        let checkpoint = s1.clone();

        let seq_a: Vec<usize> = (0..12).map(|_| next_bounded_for_snap(&mut s1, 0, 16)).collect();
        assert_eq!(s1.run.rng.cursor, 12);

        // Restoring checkpoint reproduces the exact same stream!
        let mut s2 = checkpoint;
        let seq_b: Vec<usize> = (0..12).map(|_| next_bounded_for_snap(&mut s2, 0, 16)).collect();
        assert_eq!(seq_a, seq_b);
    }

    #[test]
    fn splitmix_bounded_covers_all_16_chaos_bag_buckets_evenly() {
        let mut snap = Snapshot::default();
        snap.run.rng = RngState::with_seed(RngMode::FixedPerSave, DEFAULT_ROOT_SEED);
        let mut counts = [0usize; 16];
        for _ in 0..1600 {
            let idx = next_bounded_for_snap(&mut snap, 0, 16);
            counts[idx] += 1;
        }
        // Every bucket out of 16 should be well represented (expected 100 ± ~40)
        for (i, &c) in counts.iter().enumerate() {
            assert!(c > 55 && c < 150, "bucket {i} biased: count={c}");
        }
    }

    #[test]
    fn full_random_produces_fresh_values_even_after_restoring_snapshot() {
        let mut snap = Snapshot::default();
        snap.run.rng = RngState::with_seed(RngMode::FullRandom, 12345);
        let checkpoint = snap.clone();

        let a = next_u64_for_snap(&mut snap, 0);
        assert_eq!(snap.run.rng.cursor, 0, "FullRandom must not rely on cursor");

        let mut restored = checkpoint;
        let b = next_u64_for_snap(&mut restored, 0);
        assert_ne!(a, b, "FullRandom must roll fresh entropy even after snapshot restore");
    }
}
