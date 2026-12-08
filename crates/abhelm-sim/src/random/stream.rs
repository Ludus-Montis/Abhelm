//! The RNG stream: a system's named label in every keyed draw.

/// A system's named label in every keyed draw, so systems never share random numbers
/// (Decision 0004-6). Adding a stream reshuffles no other stream's draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RngStream {
    label: &'static str,
    key: u64,
}

impl RngStream {
    /// A stream named `label`. Its key is the FNV-1a hash of the label, computed at
    /// compile time when used in a `const`.
    pub const fn new(label: &'static str) -> Self {
        Self {
            label,
            key: fnv1a(label.as_bytes()),
        }
    }

    /// The label this stream was named with.
    pub const fn label(self) -> &'static str {
        self.label
    }

    /// The 64-bit key the label hashes to; it enters every draw on this stream.
    pub const fn key(self) -> u64 {
        self.key
    }
}

/// FNV-1a, 64-bit. Pinned with the mixing function (Decision 0004-6); the snapshot digest
/// uses it too (Decision 0004-8).
pub(crate) const fn fnv1a(bytes: &[u8]) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    let mut remaining = bytes;
    while let [byte, rest @ ..] = remaining {
        hash = (hash ^ *byte as u64).wrapping_mul(PRIME);
        remaining = rest;
    }
    hash
}
