use super::{stamp_valid, stamp_workblock, StampLength};

/// Length of a path request without a transport id: `destination | tag`
/// (`Transport.PR_LEGACY_LENGTH`, `RNS/Transport.py:4196`).
pub const PATH_REQUEST_LEGACY_LENGTH: usize = 32;
/// Length of an unstamped path request: `destination | transport id | tag`
/// (`Transport.PR_LENGTH`, `RNS/Transport.py:4194`).
pub const PATH_REQUEST_LENGTH: usize = 48;
/// Length of a stamped path request, the unstamped request followed by the stamp block
/// (`Transport.PR_STAMPED_LENGTH`, `RNS/Transport.py:4195`).
pub const PATH_REQUEST_STAMPED_LENGTH: usize = PATH_REQUEST_LENGTH + PATH_REQUEST_EXT_LENGTH;
/// Length of the stamp block at the end of a stamped path request
/// (`Transport.PR_EXT_PAYLOADLENGTH`, `RNS/Transport.py:4193`).
pub const PATH_REQUEST_EXT_LENGTH: usize = EXT_HEADER_LENGTH + STAMP_LENGTH;
/// First byte of a path request stamp block (`Identity.EXTPAYLOADMARKER`,
/// `RNS/Identity.py:90`), checked on receipt at `RNS/Transport.py:2203`.
pub const PATH_REQUEST_EXT_MARKER: u8 = 0xC1;

/// `Transport.PR_EXT_HEADERLENGTH` (`RNS/Transport.py:4191`).
const EXT_HEADER_LENGTH: usize = 2;
/// `Transport.PR_EXT_STAMPLENGTH` (`RNS/Transport.py:4192`).
const STAMP_LENGTH: usize = StampLength::Network.bytes();
/// The flags byte a 1.6.2 requester writes (`RNS/Transport.py:3939`).
const EXT_FLAGS: u8 = 0x00;

/// The stamp block a 1.6 path request carries after its tag:
/// `0xC1 | flags | stamp(14)` (`RNS/Transport.py:3939`). The stamp is ground over
/// `destination || tag` with no workblock expansion (`RNS/Transport.py:4223-4232`).
///
/// A decoded block keeps the bytes it was read from, so a block with another marker is
/// carried and reports no [`stamp`](Self::stamp), as Python reports an unrecognized
/// stamp payload (`RNS/Transport.py:2226`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathRequestStampExt([u8; PATH_REQUEST_EXT_LENGTH]);

impl PathRequestStampExt {
    /// The block carrying `stamp`, the 14-byte network stamp ([`StampLength::Network`]).
    #[must_use]
    pub fn new(stamp: [u8; STAMP_LENGTH]) -> Self {
        let mut block = [0_u8; PATH_REQUEST_EXT_LENGTH];
        block[0] = PATH_REQUEST_EXT_MARKER;
        block[1] = EXT_FLAGS;
        block[EXT_HEADER_LENGTH..].copy_from_slice(&stamp);
        Self(block)
    }

    /// Splits a path request's data into the request before the stamp block and the
    /// block (`Transport.parse_path_request`, `RNS/Transport.py:4197-4221`).
    ///
    /// `Some` only for the lengths a 1.6.2 receiver accepts
    /// (`RNS/Transport.py:2186`): [`PATH_REQUEST_LEGACY_LENGTH`] and
    /// [`PATH_REQUEST_LENGTH`] without a block, [`PATH_REQUEST_STAMPED_LENGTH`] with one.
    /// Never panics.
    #[must_use]
    pub fn split_request(data: &[u8]) -> Option<(&[u8], Option<Self>)> {
        match data.len() {
            PATH_REQUEST_LEGACY_LENGTH | PATH_REQUEST_LENGTH => Some((data, None)),
            PATH_REQUEST_STAMPED_LENGTH => {
                let (request, block) = data.split_last_chunk::<PATH_REQUEST_EXT_LENGTH>()?;
                Some((request, Some(Self(*block))))
            }
            _ => None,
        }
    }

    /// The 14-byte stamp, or `None` when the block does not start with
    /// [`PATH_REQUEST_EXT_MARKER`]. The flags byte is not checked, as in Python
    /// (`RNS/Transport.py:2203-2206`).
    #[must_use]
    pub fn stamp(&self) -> Option<&[u8; STAMP_LENGTH]> {
        self.0.last_chunk().filter(|_| self.0[0] == PATH_REQUEST_EXT_MARKER)
    }

    /// The block as it follows the tag on the wire.
    #[must_use]
    pub fn to_bytes(&self) -> [u8; PATH_REQUEST_EXT_LENGTH] {
        self.0
    }

    /// Whether the block's stamp is valid at `cost` for the request for `destination`
    /// with `tag` (`Transport.validate_pr_stamp`, `RNS/Transport.py:4227-4232`). `false`
    /// when the block carries no [`stamp`](Self::stamp).
    #[must_use]
    pub fn validate(&self, destination: &[u8], tag: &[u8], cost: f64) -> bool {
        self.stamp().is_some_and(|stamp| {
            let workblock = stamp_workblock(&[destination, tag].concat(), 0);
            stamp_valid(stamp, cost, &workblock)
        })
    }
}
