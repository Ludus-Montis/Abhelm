//! Spec 0004 step 2: content seconds become ticks at one boundary (Decision 0004-3).

use abhelm_quantities::{Seconds, TICK_LENGTH, Tick, TickConversionError, Ticks};
use proptest::prelude::*;

#[test]
fn seconds_convert_to_whole_ticks() {
    assert_eq!(Ticks::try_from_seconds(Seconds(1.5)), Ok(Ticks(1500)));
}

#[test]
fn a_duration_shorter_than_a_tick_is_an_error_naming_the_tick_length() {
    let error = Ticks::try_from_seconds(Seconds(0.0002)).unwrap_err();
    assert_eq!(
        error,
        TickConversionError::ShorterThanTick {
            seconds: Seconds(0.0002),
            tick_length: TICK_LENGTH,
        }
    );
    assert!(error.to_string().contains("0.001 s"), "{error}");
}

#[test]
fn zero_seconds_is_an_instant() {
    assert_eq!(Ticks::try_from_seconds(Seconds(0.0)), Ok(Ticks(0)));
}

#[test]
fn negative_and_non_finite_seconds_are_errors() {
    for seconds in [Seconds(-1.0), Seconds(f64::NAN), Seconds(f64::INFINITY)] {
        assert!(Ticks::try_from_seconds(seconds).is_err(), "{seconds:?}");
    }
    assert_eq!(
        Ticks::try_from_seconds(Seconds(1e30)),
        Err(TickConversionError::LongerThanTickRange {
            seconds: Seconds(1e30)
        })
    );
}

#[test]
fn an_instant_plus_a_span_is_an_instant() {
    assert_eq!(Tick(10) + Ticks(5), Tick(15));
    assert_eq!(Tick(15) - Tick(10), Ticks(5));
}

proptest! {
    #[test]
    fn instant_and_span_round_trip(start in 0..u64::MAX / 2, span in 0..u64::MAX / 2) {
        let end = Tick(start) + Ticks(span);
        prop_assert_eq!(end - Tick(start), Ticks(span));
        prop_assert!(end >= Tick(start));
    }
}

proptest! {
    #[test]
    fn whole_milliseconds_convert_exactly(count in 0..=1_000_000_u64) {
        #[expect(clippy::cast_precision_loss, reason = "exact below 2^53")]
        let seconds = Seconds(count as f64 * TICK_LENGTH.0);
        prop_assert_eq!(Ticks::try_from_seconds(seconds), Ok(Ticks(count)));
    }

    #[test]
    fn a_non_zero_duration_never_becomes_zero_ticks(seconds in 1e-12..1e6_f64) {
        prop_assert_ne!(Ticks::try_from_seconds(Seconds(seconds)), Ok(Ticks(0)));
    }
}

#[test]
fn a_checked_add_past_the_last_tick_is_none_and_within_it_is_the_sum() {
    assert_eq!(Tick(5).checked_add(Ticks(7)), Some(Tick(12)));
    assert_eq!(Tick(u64::MAX).checked_add(Ticks(0)), Some(Tick(u64::MAX)));
    assert_eq!(Tick(u64::MAX).checked_add(Ticks(1)), None);
    assert_eq!(Tick(1).checked_add(Ticks(u64::MAX)), None);
}
