//! Keyed random draws (Decision 0004-6).
//!
//! A random value is a pure hash of `(seed, stream, tick, salt)`: no state is stored or
//! advanced, so a draw never depends on how many draws came before it or which thread made
//! it. `salt` names the purpose and the things involved; an entity id may salt a draw,
//! never order one.
//!
//! The hash is pinned by a known-answer test: changing it changes every outcome and every
//! golden run, so it changes only with a Decision.

mod stream;

use std::ops::Range;

pub use stream::RngStream;
pub(crate) use stream::fnv1a;

/// The `SplitMix64` increment (the golden ratio in 64-bit fixed point).
const GAMMA: u64 = 0x9e37_79b9_7f4a_7c15;

/// The keyed draw: a uniformly distributed `u64` for this key.
pub fn draw(seed: u64, stream: RngStream, tick: u64, salt: u64) -> u64 {
    [seed, stream.key(), tick, salt]
        .into_iter()
        .fold(0, |hash, part| mix(hash.wrapping_add(GAMMA) ^ part))
}

/// The keyed draw as a value in `[0, 1)`, from its top 53 bits (every value is exact).
pub fn draw_unit(seed: u64, stream: RngStream, tick: u64, salt: u64) -> f64 {
    // 2^-53: `EPSILON` is 2^-52.
    const SCALE: f64 = f64::EPSILON / 2.0;
    #[expect(
        clippy::cast_precision_loss,
        reason = "the value is below 2^53, so the conversion is exact"
    )]
    let top = (draw(seed, stream, tick, salt) >> 11) as f64;
    top * SCALE
}

/// The keyed draw as a value in `range`, or `None` if the range is empty. Maps by
/// multiply-high (Lemire), so the bias is below `len / 2^64`.
pub fn draw_range(
    seed: u64,
    stream: RngStream,
    tick: u64,
    salt: u64,
    range: Range<u64>,
) -> Option<u64> {
    let len = range.end.checked_sub(range.start).filter(|len| *len > 0)?;
    // `scaled >> 64` is below `len`, so the conversion and the addition never fail; the
    // checked forms only keep the panic lints quiet.
    let scaled = u128::from(draw(seed, stream, tick, salt)) * u128::from(len);
    let offset = u64::try_from(scaled >> 64).ok()?;
    range.start.checked_add(offset)
}

/// The `SplitMix64` finaliser (Stafford's `Mix13`).
const fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
