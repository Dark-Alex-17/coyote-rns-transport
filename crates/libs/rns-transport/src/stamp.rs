//! Proof-of-work stamp math shared by announces, path requests, link requests and
//! interface discovery, ported from Python Reticulum `RNS/Stamps.py` @1.6.2.
//!
//! Costs are carried as 8.8 fixed point (`COST_FP` steps per unit). A stamp is valid at a
//! cost when `sha256(workblock || stamp)`, read as a big-endian integer, is at or below
//! the cost's [`Target`].
//!
//! [`generate_stamp`] and [`generate_stamped_key`] grind stamps on blocking worker threads.

#[path = "stamp_parts/announce_ext.rs"]
mod announce_ext;
#[cfg(test)]
#[path = "stamp_parts/announce_ext_tests.rs"]
mod announce_ext_tests;
#[path = "stamp_parts/cost.rs"]
mod cost;
#[path = "stamp_parts/grind.rs"]
mod grind;
#[path = "stamp_parts/grind_key.rs"]
mod grind_key;
#[cfg(test)]
#[path = "stamp_parts/grind_tests.rs"]
mod grind_tests;
#[path = "stamp_parts/path_request_ext.rs"]
mod path_request_ext;
#[cfg(test)]
#[path = "stamp_parts/path_request_ext_tests.rs"]
mod path_request_ext_tests;
#[path = "stamp_parts/policy.rs"]
mod policy;
#[cfg(test)]
#[path = "stamp_parts/policy_tests.rs"]
mod policy_tests;
#[path = "stamp_parts/tab.rs"]
mod tab;
#[path = "stamp_parts/target.rs"]
mod target;
#[cfg(test)]
#[path = "stamp_parts/tests.rs"]
mod tests;
#[path = "stamp_parts/value.rs"]
mod value;

pub use announce_ext::{
    AnnounceStampExt, ANNOUNCE_EXT_LENGTH, ANNOUNCE_EXT_MARKER, DEFAULT_LINK_COST,
    DESTINATION_COST, DESTINATION_VALUE, PR_VALUE,
};
pub use cost::{
    cost_from_bytes, cost_from_fp, cost_in_range, cost_to_bytes, cost_to_fp, fp_from_bytes,
    fp_to_bytes, quantize_cost,
};
pub use grind::{
    generate_stamp, CancelToken, GrindError, GrindOptions, GrindOutcome, StampLength, MAX_WORKERS,
};
pub use grind_key::{generate_stamped_key, StampedKey};
pub use path_request_ext::{
    PathRequestStampExt, PATH_REQUEST_EXT_LENGTH, PATH_REQUEST_EXT_MARKER,
    PATH_REQUEST_LEGACY_LENGTH, PATH_REQUEST_LENGTH, PATH_REQUEST_STAMPED_LENGTH,
};
pub use policy::{StampCostSetting, StampPolicy, StampPolicyError, MIN_STAMP_TIMEOUT};
pub(crate) use tab::TAB;
pub use target::{target_from_cost, target_from_fp, Target};
pub use value::{stamp_valid, stamp_value, stamp_value_legacy, stamp_workblock};

/// Fractional bits of a fixed-point cost (`RNS/Stamps.py:858`).
pub const COST_FP_BITS: u32 = 8;
/// Fixed-point steps per unit of cost (`RNS/Stamps.py:859`).
pub const COST_FP: u16 = 1 << COST_FP_BITS;
/// Mantissa bits below the leading one of every `TAB` entry (`RNS/Stamps.py:857`).
pub const MANTISSA_BITS: u32 = 33;
/// Highest stamp cost (`Transport.STAMP_COST_CAP`, `RNS/Transport.py:198`).
pub const STAMP_COST_CAP: u16 = 100;
/// Highest link request stamp cost (`Transport.LINK_COST_CAP`, `RNS/Transport.py:199`).
pub const LINK_COST_CAP: u16 = 40;
/// `STAMP_COST_CAP` in fixed point, the largest `fp` a target exists for.
pub const MAX_COST_FP: u16 = STAMP_COST_CAP * COST_FP;
