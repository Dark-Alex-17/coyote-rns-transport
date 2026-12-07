use super::{cost_to_fp, COST_FP, MANTISSA_BITS, MAX_COST_FP, TAB};

/// Upper bound a stamp product must not exceed, compared as a 256-bit big-endian integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    /// `2^256`, the target of cost 0: every product is at or below it.
    Unbounded,
    /// A bound below `2^256`, big-endian.
    Bounded([u8; 32]),
}

impl Target {
    /// Whether `product` satisfies `int_be(product) <= target` (`RNS/Stamps.py:271-273`).
    pub fn admits(&self, product: &[u8; 32]) -> bool {
        match self {
            Self::Unbounded => true,
            Self::Bounded(bound) => product <= bound,
        }
    }

    /// The bound as 32 big-endian bytes, or `None` for `Unbounded`, which needs 257 bits.
    pub fn to_be_bytes(&self) -> Option<[u8; 32]> {
        match self {
            Self::Unbounded => None,
            Self::Bounded(bound) => Some(*bound),
        }
    }
}

/// `(TAB[f] << i) >> 33` with `(i, f) = divmod(256 * 256 - fp, 256)` (`RNS/Stamps.py:937-949`).
///
/// Python asserts `0 <= fp <= STAMP_COST_CAP * COST_FP`; an `fp` above `MAX_COST_FP`
/// returns `None` instead, so a peer-supplied cost cannot panic.
pub fn target_from_fp(fp: u16) -> Option<Target> {
    (fp <= MAX_COST_FP).then(|| capped_target(fp))
}

/// `target_from_fp(cost_to_fp(cost))` (`RNS/Stamps.py:951-952`); total because
/// `cost_to_fp` clamps.
pub fn target_from_cost(cost: f64) -> Target {
    capped_target(cost_to_fp(cost))
}

fn capped_target(fp: u16) -> Target {
    if fp == 0 {
        return Target::Unbounded;
    }
    let remaining = 256 * u32::from(COST_FP) - u32::from(fp);
    let exponent = remaining / u32::from(COST_FP);
    let mantissa = TAB[(remaining % u32::from(COST_FP)) as usize];
    // For 1 <= fp <= MAX_COST_FP the exponent is 156..=255, so the 34-bit mantissa shifted
    // left by `exponent - 33` stays below 2^256.
    let shift = exponent - MANTISSA_BITS;
    let byte_shift = (shift / 8) as usize;
    let shifted = u128::from(mantissa) << (shift % 8);
    let mut bound = [0_u8; 32];
    for (offset, byte) in shifted.to_le_bytes().iter().enumerate() {
        if let Some(index) = 31_usize.checked_sub(byte_shift + offset) {
            bound[index] = *byte;
        }
    }
    Target::Bounded(bound)
}
