//! Spec 0004 step 3: keyed random draws (Decision 0004-6).

use abhelm_sim::random::{RngStream, draw, draw_range, draw_unit};
use proptest::prelude::*;

const COMBAT: RngStream = RngStream::new("combat");
const WEATHER: RngStream = RngStream::new("weather");

#[test]
fn same_key_gives_same_value_twice_and_across_threads() {
    let here = draw(7, COMBAT, 1_234, 99);
    assert_eq!(draw(7, COMBAT, 1_234, 99), here);
    let there = std::thread::scope(|scope| {
        let first = scope.spawn(|| draw(7, COMBAT, 1_234, 99));
        let second = scope.spawn(|| draw(7, COMBAT, 1_234, 99));
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(there, [here, here]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    /// Two 64-bit values collide by chance once in 2^64 pairs; across 10 000 cases any
    /// collision means the stream does not reach the hash.
    #[test]
    fn keys_differing_only_in_stream_give_different_values(
        seed: u64,
        tick: u64,
        salt: u64,
    ) {
        prop_assert_ne!(draw(seed, COMBAT, tick, salt), draw(seed, WEATHER, tick, salt));
    }
}

/// Pinned by Decision 0004-6: changing the mixing function changes every outcome and every
/// golden run, so this constant changes only with a Decision. Computed independently from
/// the `SplitMix64` and FNV-1a definitions.
#[test]
fn known_key_gives_pinned_value() {
    assert_eq!(RngStream::new("known-answer").key(), 0xd4d7_af8c_e13c_e875);
    assert_eq!(
        draw(42, RngStream::new("known-answer"), 1_000, 7),
        0x72f8_054c_bdab_1151
    );
}

#[test]
fn draw_unit_mean_is_near_one_half() {
    let draws = 100_000_u32;
    let total: f64 = (0..draws)
        .map(|salt| draw_unit(1, COMBAT, 0, u64::from(salt)))
        .sum();
    let mean = total / f64::from(draws);
    assert!((mean - 0.5).abs() < 0.01, "mean {mean}");
}

proptest! {
    #[test]
    fn draw_unit_is_in_unit_interval(seed: u64, tick: u64, salt: u64) {
        let unit = draw_unit(seed, COMBAT, tick, salt);
        prop_assert!((0.0..1.0).contains(&unit));
    }

    #[test]
    fn draw_range_stays_in_range(seed: u64, tick: u64, salt: u64, start: u64, len in 1_u64..1_000) {
        let start = start.min(u64::MAX - len);
        let value = draw_range(seed, COMBAT, tick, salt, start..start + len);
        prop_assert!(value.is_some_and(|value| (start..start + len).contains(&value)));
    }
}

#[test]
fn draw_range_of_empty_range_is_none() {
    assert_eq!(draw_range(1, COMBAT, 0, 0, 5..5), None);
}
