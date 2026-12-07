/// What a received announce's stamp block amounted to, as
/// [`AnnounceInfo::stamp_status`] reads it from the announce's `stamp_value` and
/// `link_cost`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum AnnounceStampStatus {
    /// No known-format stamp block; Python's `no_stamp` (`RNS/Identity.py:892-894`).
    Unstamped,
    /// A known-format stamp block below the required cost, with the stamp's value;
    /// Python's `invalid_stamp` (`RNS/Identity.py:895-897`).
    Insufficient(f64),
    /// A stamp valid at the required cost.
    Valid,
}

impl AnnounceInfo<'_> {
    /// Whether the announce was unstamped, under-stamped or validly stamped at the cost
    /// it was validated with.
    #[must_use]
    pub fn stamp_status(&self) -> AnnounceStampStatus {
        match (self.stamp_value, self.link_cost) {
            (Some(_), Some(_)) => AnnounceStampStatus::Valid,
            (Some(value), None) => AnnounceStampStatus::Insufficient(value),
            (None, _) => AnnounceStampStatus::Unstamped,
        }
    }
}

/// The stamp material of an announce, `destination_hash || public_key || name_hash`,
/// with the full 64-byte announced key, the X25519 key then the Ed25519 key
/// (`RNS/Destination.py:399-400`, `RNS/Identity.py:870`), used as an unexpanded
/// workblock.
fn announce_stamp_material(
    destination: &AddressHash,
    public_key: &[u8; PUBLIC_KEY_LENGTH],
    verifying_key: &[u8; PUBLIC_KEY_LENGTH],
    name_hash: &[u8],
) -> Vec<u8> {
    [destination.as_slice(), public_key, verifying_key, name_hash].concat()
}

/// The stamp block of a signature-checked announce's app data, checked as
/// `RNS/Identity.py:848-879` checks it.
struct AnnounceStampCheck<'a> {
    app_data: &'a [u8],
    stamp_value: Option<f64>,
    link_cost: Option<f64>,
}

impl<'a> AnnounceStampCheck<'a> {
    fn new(
        destination: &AddressHash,
        public_key: &PublicKey,
        verifying_key: &VerifyingKey,
        name_hash: &[u8],
        app_data: &'a [u8],
        required_cost: f64,
    ) -> Self {
        let unstamped = Self { app_data, stamp_value: None, link_cost: None };
        let Some((prefix, ext)) = AnnounceStampExt::split_app_data(app_data) else {
            return unstamped;
        };
        let material = announce_stamp_material(
            destination,
            public_key.as_bytes(),
            verifying_key.as_bytes(),
            name_hash,
        );
        let stamp_value = Some(stamp_value(&material, ext.stamp()));
        if !stamp_valid(ext.stamp(), required_cost, &material) {
            return Self { stamp_value, ..unstamped };
        }
        Self { app_data: prefix, stamp_value, link_cost: Some(ext.link_cost()) }
    }
}
