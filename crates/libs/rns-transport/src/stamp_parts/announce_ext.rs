use super::{cost_from_bytes, StampLength, STAMP_COST_CAP};

/// Length of the stamp block at the end of a stamped announce's app data
/// (`Identity.EXTPAYLOADLENGTH`, `RNS/Identity.py:89`).
pub const ANNOUNCE_EXT_LENGTH: usize = EXT_HEADER_LENGTH + STAMP_LENGTH + LR_COST_LENGTH;
/// First byte of an announce stamp block, never found at a msgpack object boundary
/// (`Identity.EXTPAYLOADMARKER`, `RNS/Identity.py:90`).
pub const ANNOUNCE_EXT_MARKER: u8 = 0xC1;
/// The announce stamp cost a receiver requires when none is configured
/// (`Transport.DESTINATION_COST`, `RNS/Transport.py:200`).
pub const DESTINATION_COST: f64 = 23.5;

const EXT_HEADER_LENGTH: usize = 2;
const STAMP_LENGTH: usize = StampLength::Network.bytes();
const STAMP_END: usize = EXT_HEADER_LENGTH + STAMP_LENGTH;
/// `Identity.LRCOSTLENGTH` (`RNS/Identity.py:88`).
const LR_COST_LENGTH: usize = 2;
/// Bit of the last block byte reserved for future block formats (`RNS/Identity.py:857`).
const EXTENDED_FLAG: u8 = 0x80;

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
