//! Units as types (Decisions 0009-2 and 0004-4): sim time is whole ticks, physical
//! quantities are `f64` newtypes. The set grows on first use; each type is a glossary entry.
//!
//! Content authors durations in [`Seconds`]; [`Ticks::try_from_seconds`] is the one place
//! they become sim time, so changing [`TICK_LENGTH`] re-tunes nothing (Decision 0004-3).

use std::fmt;
use std::ops::{Add, Div, Sub};

/// An instant of sim time: the number of ticks since the world began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Tick(pub u64);

/// A span of sim time, in ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Ticks(pub u64);

/// Game-time duration as content authors it; converted to [`Ticks`] at load.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Seconds(pub f64);

/// A distance, in metres: a creature's size, a sight range, a tile's side.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Length(pub f64);

/// How fast something moves, in metres per second: a walking pace.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Speed(pub f64);

/// The length of one tick: 1 ms (Decision 0004-3). The only place the tick length is set.
pub const TICK_LENGTH: Seconds = Seconds(0.001);

/// The first whole tick count `Ticks` cannot hold, as `f64` (2^64, exact).
const TICK_RANGE_END: f64 = 18_446_744_073_709_551_616.0;

/// Why a duration in seconds could not become ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TickConversionError {
    /// Non-zero, but it rounds to zero ticks: a load error, never a silent `Ticks(0)`.
    ShorterThanTick {
        /// The duration given.
        seconds: Seconds,
        /// The tick length it fell short of.
        tick_length: Seconds,
    },
    /// More ticks than `Ticks` holds.
    LongerThanTickRange {
        /// The duration given.
        seconds: Seconds,
    },
    /// Negative, or not a finite number.
    NotADuration {
        /// The value given.
        seconds: Seconds,
    },
}

impl fmt::Display for TickConversionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShorterThanTick {
                seconds,
                tick_length,
            } => write!(
                formatter,
                "{} s is shorter than one tick ({} s) and would round to zero ticks",
                seconds.0, tick_length.0
            ),
            Self::LongerThanTickRange { seconds } => {
                write!(
                    formatter,
                    "{} s is more ticks than the clock holds",
                    seconds.0
                )
            }
            Self::NotADuration { seconds } => write!(
                formatter,
                "{} s is not a duration: it must be zero or more, and finite",
                seconds.0
            ),
        }
    }
}

impl std::error::Error for TickConversionError {}

impl Ticks {
    /// The whole number of ticks nearest to `seconds`.
    ///
    /// # Errors
    /// A non-zero duration that rounds to zero ticks, one too long for `Ticks`, and a
    /// negative or non-finite value are errors (Decision 0004-3).
    pub fn try_from_seconds(seconds: Seconds) -> Result<Ticks, TickConversionError> {
        if !seconds.0.is_finite() || seconds.0 < 0.0 {
            return Err(TickConversionError::NotADuration { seconds });
        }
        let ticks = (seconds.0 / TICK_LENGTH.0).round();
        if ticks < 1.0 && seconds.0 > 0.0 {
            return Err(TickConversionError::ShorterThanTick {
                seconds,
                tick_length: TICK_LENGTH,
            });
        }
        if ticks >= TICK_RANGE_END {
            return Err(TickConversionError::LongerThanTickRange { seconds });
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "checked above: a whole number in 0..2^64"
        )]
        Ok(Ticks(ticks as u64))
    }
}

impl Tick {
    /// The instant `span` after this one; `None` if it would pass the last tick. The sim
    /// uses this, never `+`, so bad input is an error and not a panic (Decision 0009-3).
    pub fn checked_add(self, span: Ticks) -> Option<Tick> {
        self.0.checked_add(span.0).map(Tick)
    }
}

/// An instant plus a span is a later instant. Overflow panics (Decision 0009-4).
impl Add<Ticks> for Tick {
    type Output = Tick;

    fn add(self, span: Ticks) -> Tick {
        Tick(self.0 + span.0)
    }
}

/// The span from an earlier instant to this one. An earlier minus a later instant
/// overflows, which panics (Decision 0009-4).
impl Sub for Tick {
    type Output = Ticks;

    fn sub(self, earlier: Tick) -> Ticks {
        Ticks(self.0 - earlier.0)
    }
}

/// The time a length takes at a speed: `Seconds`, not yet whole ticks. Not finite for a
/// zero speed; [`Ticks::try_from_seconds`] refuses that.
impl Div<Speed> for Length {
    type Output = Seconds;

    fn div(self, pace: Speed) -> Seconds {
        Seconds(self.0 / pace.0)
    }
}
