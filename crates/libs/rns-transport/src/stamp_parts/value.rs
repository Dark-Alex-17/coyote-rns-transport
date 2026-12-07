use hkdf::Hkdf;
use sha2::{Digest, Sha256};

use super::{target_from_cost, COST_FP, COST_FP_BITS, MANTISSA_BITS, TAB};

/// Expansion size of one legacy workblock round (`RNS/Stamps.py:45`).
const WORKBLOCK_EXPAND_CHUNK: usize = 256;
/// Most workblock bytes reserved before expansion starts; a larger workblock grows as
/// its rounds run, so a huge `expand_rounds` cannot claim its whole size at once.
const WORKBLOCK_RESERVE_CAP: usize = 1 << 20;

/// The workblock a stamp is hashed against (`RNS/Stamps.py:91-104`).
///
/// With `expand_rounds == 0` the workblock is the material itself, as network stamps use
/// it. Otherwise each round `n` appends
/// `HKDF-SHA256(len=256, ikm=material, salt=sha256(material || msgpack(n)), info=b"")`.
///
/// The expanded workblock holds `256 * expand_rounds` bytes and costs one HKDF expansion
/// per round, so callers bound `expand_rounds` themselves; Python's legacy discovery
/// stamps use 20 (`RNS/Discovery.py:79`).
///
/// Migrating from the removed `discovery::announce::stamp_workblock`: the result is the
/// same for `expand_rounds > 0`, but 0 rounds now returns the material where the old
/// function returned an empty workblock.
#[must_use]
pub fn stamp_workblock(material: &[u8], expand_rounds: u32) -> Vec<u8> {
    stamp_workblock_or_stop(material, expand_rounds, || false)
        .expect("a workblock that is never stopped is always built")
}

/// [`stamp_workblock`], or `None` once `stop` returns true before a round.
pub(super) fn stamp_workblock_or_stop(
    material: &[u8],
    expand_rounds: u32,
    mut stop: impl FnMut() -> bool,
) -> Option<Vec<u8>> {
    if expand_rounds == 0 {
        return Some(material.to_vec());
    }
    let reserve = usize::try_from(expand_rounds)
        .ok()
        .and_then(|rounds| rounds.checked_mul(WORKBLOCK_EXPAND_CHUNK))
        .map_or(WORKBLOCK_RESERVE_CAP, |bytes| bytes.min(WORKBLOCK_RESERVE_CAP));
    let mut workblock = Vec::with_capacity(reserve);
    for round in 0..expand_rounds {
        if stop() {
            return None;
        }
        let packed_round = rmp_serde::to_vec(&round).expect("u32 msgpack encoding is infallible");
        let salt = Sha256::digest([material, packed_round.as_slice()].concat());
        let hkdf = Hkdf::<Sha256>::new(Some(salt.as_slice()), material);
        let mut expanded = [0_u8; WORKBLOCK_EXPAND_CHUNK];
        hkdf.expand(&[], &mut expanded).expect("256-byte SHA-256 HKDF expansion is valid");
        workblock.extend_from_slice(&expanded);
    }
    Some(workblock)
}

/// Integer stamp value: the leading zero bits of `sha256(workblock || stamp)`
/// (`RNS/Stamps.py:176-179`).
#[must_use]
pub fn stamp_value_legacy(workblock: &[u8], stamp: &[u8]) -> u32 {
    leading_zero_bits(&stamp_product(workblock, stamp))
}

/// Fractional stamp value on the 1/256 grid, floored so a stamp is never over-valued
/// (`RNS/Stamps.py:181-266`).
///
/// The arguments are `(workblock, stamp)` as in Python. The removed
/// `discovery::announce::stamp_value` returned the integer leading-zero count, which is
/// now [`stamp_value_legacy`]; this value can exceed it by up to 255/256.
#[must_use]
pub fn stamp_value(workblock: &[u8], stamp: &[u8]) -> f64 {
    f64::from(value_fp(&stamp_product(workblock, stamp))) / f64::from(COST_FP)
}

/// Whether `sha256(workblock || stamp)` is at or below the target of `target_cost`
/// (`RNS/Stamps.py:268-273`).
///
/// The arguments are `(stamp, target_cost, workblock)` as in Python. Unlike the removed
/// `discovery::announce::stamp_valid`, which compared the integer leading-zero count, the
/// check is the fractional fixed-point target: an integer cost `c` admits the products
/// with at least `c` leading zero bits plus the one product equal to `2^(256-c)`.
#[must_use]
pub fn stamp_valid(stamp: &[u8], target_cost: f64, workblock: &[u8]) -> bool {
    target_from_cost(target_cost).admits(&stamp_product(workblock, stamp))
}

fn stamp_product(workblock: &[u8], stamp: &[u8]) -> [u8; 32] {
    Sha256::new().chain_update(workblock).chain_update(stamp).finalize().into()
}

pub(super) fn leading_zero_bits(product: &[u8; 32]) -> u32 {
    let mut zeros = 0;
    for byte in product {
        zeros += byte.leading_zeros();
        if *byte != 0 {
            break;
        }
    }
    zeros
}

/// `((lz + 1) << 8) - bisect_right(TAB, mn)` where `mn` is the product normalized to
/// `MANTISSA_BITS + 1` bits with its leading one on top (`RNS/Stamps.py:190-263`).
pub(super) fn value_fp(product: &[u8; 32]) -> u32 {
    let leading_zeros = leading_zero_bits(product);
    if leading_zeros == 256 {
        // Python returns 256 for an all-zero product (`RNS/Stamps.py:190`).
        return 256 << COST_FP_BITS;
    }
    // A 128-bit window starting at the byte holding the leading one. Bytes past the end
    // read as zero, which is Python's `hn << (nb - bl)` for products under 34 bits.
    let start = (leading_zeros / 8) as usize;
    let window = (0..16).fold(0_u128, |window, offset| {
        (window << 8) | u128::from(product.get(start + offset).copied().unwrap_or(0))
    });
    let normalized_bits = MANTISSA_BITS + 1;
    let mantissa = (window >> (128 - leading_zeros % 8 - normalized_bits)) as u64;
    let climb = TAB.partition_point(|entry| *entry <= mantissa) as u32;
    ((leading_zeros + 1) << COST_FP_BITS) - climb
}
