//! Interaction-layer choice modes (design/16 §3.2).
//!
//! Not World/Data — Gate / headless config only. World receives the chosen
//! outcome as Intent after confirm.

/// Electronic auto-decision for same-tier picks (user: register-order or random;
/// value-favor later).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoChoiceMode {
    /// UI ask; without ask callback → `default_index` (usually 0 after stable sort).
    #[default]
    Ask,
    /// No ask: stable sorted id order, take first.
    RegistrationOrder,
    /// No ask: deterministic pick from `seed` among candidates.
    Random,
}

/// Pick one of `candidates` (must be non-empty).
///
/// - [`AutoChoiceMode::Ask`]: `ask(&[sorted]) -> chosen_id` if provided and valid;
///   else first after sort.
/// - [`RegistrationOrder`]: first after sort.
/// - [`Random`]: index from `seed` (reproducible).
pub fn pick_one(
    candidates: &[String],
    mode: AutoChoiceMode,
    seed: u64,
    ask: Option<&dyn Fn(&[String]) -> String>,
) -> String {
    assert!(
        !candidates.is_empty(),
        "pick_one requires non-empty candidates"
    );
    let mut sorted = candidates.to_vec();
    sorted.sort();
    match mode {
        AutoChoiceMode::Ask => {
            if let Some(f) = ask {
                let picked = f(&sorted);
                if sorted.iter().any(|c| c == &picked) {
                    return picked;
                }
            }
            sorted[0].clone()
        }
        AutoChoiceMode::RegistrationOrder => sorted[0].clone(),
        AutoChoiceMode::Random => {
            let idx = deterministic_index(seed, sorted.len());
            sorted[idx].clone()
        }
    }
}

fn deterministic_index(seed: u64, len: usize) -> usize {
    // SplitMix64 step — thin reproducible mix; not a full RNG API.
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z as usize) % len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_order_takes_sorted_first() {
        let c = vec!["inv2".into(), "inv1".into()];
        assert_eq!(
            pick_one(&c, AutoChoiceMode::RegistrationOrder, 0, None),
            "inv1"
        );
    }

    #[test]
    fn ask_uses_callback_when_valid() {
        let c = vec!["inv1".into(), "inv2".into()];
        let ask = |opts: &[String]| opts[1].clone();
        assert_eq!(pick_one(&c, AutoChoiceMode::Ask, 0, Some(&ask)), "inv2");
    }

    #[test]
    fn random_is_deterministic_for_seed() {
        let c = vec!["a".into(), "b".into(), "c".into()];
        let x = pick_one(&c, AutoChoiceMode::Random, 42, None);
        let y = pick_one(&c, AutoChoiceMode::Random, 42, None);
        assert_eq!(x, y);
    }
}
