use super::{WORKBLOCK_EXPAND_ROUNDS, WORKBLOCK_EXPAND_ROUNDS_LEGACY};
use crate::stamp::{stamp_valid, stamp_value, stamp_workblock};
use sha2::{Digest, Sha256};

/// The fractional value of `stamp` over `packed` when it meets `required_value`.
///
/// Tries the unexpanded workblock first and falls back to the 20-round one older
/// announcers ground over, taking value and validity from whichever matched
/// (`RNS/Discovery.py:328-338`).
pub(super) fn verified_stamp_value(
    packed: &[u8],
    stamp: &[u8],
    required_value: f64,
) -> Option<f64> {
    let info_hash = Sha256::digest(packed);
    let unexpanded = stamp_workblock(info_hash.as_slice(), WORKBLOCK_EXPAND_ROUNDS);
    if stamp_valid(stamp, required_value, &unexpanded) {
        return Some(stamp_value(&unexpanded, stamp));
    }
    let legacy = stamp_workblock(info_hash.as_slice(), WORKBLOCK_EXPAND_ROUNDS_LEGACY);
    stamp_valid(stamp, required_value, &legacy).then(|| stamp_value(&legacy, stamp))
}
