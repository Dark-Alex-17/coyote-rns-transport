use super::{cost_from_bytes, cost_to_bytes, quantize_cost, StampLength, STAMP_COST_CAP};

/// Length of the stamp block at the end of a stamped announce's app data
/// (`Identity.EXTPAYLOADLENGTH`, `RNS/Identity.py:89`).
pub const ANNOUNCE_EXT_LENGTH: usize = EXT_HEADER_LENGTH + STAMP_LENGTH + LR_COST_LENGTH;
/// First byte of an announce stamp block, never found at a msgpack object boundary
/// (`Identity.EXTPAYLOADMARKER`, `RNS/Identity.py:90`).
pub const ANNOUNCE_EXT_MARKER: u8 = 0xC1;
/// The announce stamp cost a receiver requires when none is configured
/// (`Transport.DESTINATION_COST`, `RNS/Transport.py:200`).
pub const DESTINATION_COST: f64 = 23.5;
/// The value a destination grinds its announce stamp to when none is configured, and
/// the lowest it may be set to (`Transport.DESTINATION_VALUE`, `RNS/Transport.py:201`).
pub const DESTINATION_VALUE: f64 = 25.0;
/// The value a path request stamp is ground to when none is configured
/// (`Transport.PR_VALUE`, `RNS/Transport.py:203`).
pub const PR_VALUE: f64 = 15.8;
/// The link request stamp cost a destination announces when none is set
/// (`Transport.LR_COST`, `RNS/Transport.py:204`).
pub const DEFAULT_LINK_COST: f64 = 12.5;

const EXT_HEADER_LENGTH: usize = 2;
const STAMP_LENGTH: usize = StampLength::Network.bytes();
const STAMP_END: usize = EXT_HEADER_LENGTH + STAMP_LENGTH;
/// The flags byte a 1.6.2 destination writes (`Destination.get_ext_flags`,
/// `RNS/Destination.py:402-403`).
const EXT_FLAGS: u8 = 0x00;
/// `Identity.LRCOSTLENGTH` (`RNS/Identity.py:88`).
const LR_COST_LENGTH: usize = 2;
/// Bit of the last block byte reserved for future block formats (`RNS/Identity.py:857`).
const EXTENDED_FLAG: u8 = 0x80;
const _: () = assert!(
    STAMP_COST_CAP < EXTENDED_FLAG as u16,
    "an encoded link cost's integer byte must never set the extended flag"
);

/// The known-format stamp block a 1.6 announce carries at the end of its app data:
/// `0xC1 | flags | stamp(14) | link cost fraction | link cost integer`
/// (`RNS/Destination.py:371-372`). The link cost bytes are the reverse of
/// [`cost_to_bytes`](super::cost_to_bytes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnnounceStampExt {
    stamp: [u8; STAMP_LENGTH],
    link_cost: f64,
}

impl AnnounceStampExt {
    /// The block announcing `stamp` and `link_cost`. The link cost is held as the
    /// fixed-point value the block carries, [`quantize_cost`] of `link_cost`, so a
    /// decoded block equals the one it was encoded from.
    ///
    /// `link_cost` is clamped rather than refused: NaN becomes `STAMP_COST_CAP`, a
    /// negative cost 0 and a cost above `STAMP_COST_CAP` the cap. `stamp` is the
    /// 14-byte network stamp ([`StampLength::Network`]).
    #[must_use]
    pub fn new(stamp: [u8; STAMP_LENGTH], link_cost: f64) -> Self {
        Self { stamp, link_cost: quantize_cost(link_cost) }
    }

    /// Reads the block from the last [`ANNOUNCE_EXT_LENGTH`] bytes of `app_data`
    /// (`RNS/Identity.py:848-864`).
    ///
    /// `None` when `app_data` is shorter than the block, the marker is absent, the
    /// extended flag is set or the announced link cost is above `STAMP_COST_CAP`; Python
    /// treats each of these as an unstamped announce. The flags byte is reserved and
    /// ignored, as in Python. Never panics.
    #[must_use]
    pub fn from_app_data(app_data: &[u8]) -> Option<Self> {
        Self::split_app_data(app_data).map(|(_, ext)| ext)
    }

    /// [`from_app_data`](Self::from_app_data) that also returns the app data before the
    /// block, which is the app data Python hands on once the stamp is valid
    /// (`RNS/Identity.py:875-877`).
    #[must_use]
    pub fn split_app_data(app_data: &[u8]) -> Option<(&[u8], Self)> {
        let (prefix, block) = app_data.split_last_chunk::<ANNOUNCE_EXT_LENGTH>()?;
        let anchor = block[STAMP_END + 1];
        let link_cost = cost_from_bytes([anchor & !EXTENDED_FLAG, block[STAMP_END]]);
        let known_format = (anchor & EXTENDED_FLAG) == 0 && link_cost <= f64::from(STAMP_COST_CAP);
        if block[0] != ANNOUNCE_EXT_MARKER || !known_format {
            return None;
        }
        let mut stamp = [0_u8; STAMP_LENGTH];
        stamp.copy_from_slice(&block[EXT_HEADER_LENGTH..STAMP_END]);
        Some((prefix, Self { stamp, link_cost }))
    }

    /// The block as a destination appends it to its announce's app data:
    /// `0xC1 | 0x00 | stamp | link cost fraction | link cost integer`
    /// (`RNS/Destination.py:371-372`).
    #[must_use]
    pub fn to_bytes(&self) -> [u8; ANNOUNCE_EXT_LENGTH] {
        let [integer, fraction] = cost_to_bytes(self.link_cost);
        let mut block = [0_u8; ANNOUNCE_EXT_LENGTH];
        block[0] = ANNOUNCE_EXT_MARKER;
        block[1] = EXT_FLAGS;
        block[EXT_HEADER_LENGTH..STAMP_END].copy_from_slice(&self.stamp);
        block[STAMP_END] = fraction;
        block[STAMP_END + 1] = integer;
        block
    }

    /// The 14-byte stamp.
    #[must_use]
    pub fn stamp(&self) -> &[u8; STAMP_LENGTH] {
        &self.stamp
    }

    /// The link request stamp cost the destination announces, from `0.0` up to
    /// `STAMP_COST_CAP` (100). The decoder does not hold it to `LINK_COST_CAP` (40),
    /// the bound a local destination's own link cost is clamped to.
    #[must_use]
    pub fn link_cost(&self) -> f64 {
        self.link_cost
    }
}
