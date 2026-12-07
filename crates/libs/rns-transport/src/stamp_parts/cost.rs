use super::{COST_FP, MAX_COST_FP, STAMP_COST_CAP};

/// Whether `cost` is a stamp cost Python accepts: `0..=STAMP_COST_CAP`, never NaN.
#[must_use]
pub fn cost_in_range(cost: f64) -> bool {
    (0.0..=f64::from(STAMP_COST_CAP)).contains(&cost)
}

/// Fixed-point form of `cost`: `floor(cost * 256 + 0.5)` clamped to `0..=MAX_COST_FP`
/// (`RNS/Stamps.py:915-917`).
///
/// Python raises on NaN and infinities; here negative infinity gives 0 and NaN and
/// positive infinity give `MAX_COST_FP`, so a peer-supplied cost never panics and a NaN
/// required cost fails closed to the hardest target instead of admitting every stamp.
/// The encoders follow: `cost_to_bytes(NaN)` is the cap's `[0x64, 0x00]` and
/// `quantize_cost(NaN)` is `100.0`.
#[must_use]
pub fn cost_to_fp(cost: f64) -> u16 {
    let scaled = (cost * f64::from(COST_FP) + 0.5).floor();
    if scaled.is_nan() {
        MAX_COST_FP
    } else if scaled <= 0.0 {
        0
    } else if scaled >= f64::from(MAX_COST_FP) {
        MAX_COST_FP
    } else {
        scaled as u16
    }
}

/// `fp / 256` (`RNS/Stamps.py:928-929`).
#[must_use]
pub fn cost_from_fp(fp: u16) -> f64 {
    f64::from(fp) / f64::from(COST_FP)
}

/// `cost` snapped onto the fixed-point grid (`RNS/Stamps.py:934-935`).
#[must_use]
pub fn quantize_cost(cost: f64) -> f64 {
    cost_from_fp(cost_to_fp(cost))
}

/// `[fp >> 8, fp & 0xFF]` (`RNS/Stamps.py:919-920`).
#[must_use]
pub fn fp_to_bytes(fp: u16) -> [u8; 2] {
    fp.to_be_bytes()
}

/// `(b[0] << 8) | b[1]` (`RNS/Stamps.py:925-926`). Not clamped: callers that turn the
/// result into a target must reject values above `MAX_COST_FP`.
#[must_use]
pub fn fp_from_bytes(bytes: [u8; 2]) -> u16 {
    u16::from_be_bytes(bytes)
}

/// `RNS/Stamps.py:922-923`.
#[must_use]
pub fn cost_to_bytes(cost: f64) -> [u8; 2] {
    fp_to_bytes(cost_to_fp(cost))
}

/// `RNS/Stamps.py:931-932`.
#[must_use]
pub fn cost_from_bytes(bytes: [u8; 2]) -> f64 {
    cost_from_fp(fp_from_bytes(bytes))
}
