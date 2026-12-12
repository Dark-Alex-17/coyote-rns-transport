use std::collections::VecDeque;

use crate::hash::Hash;
use crate::packet::{ContextFlag, Packet};
use crate::stamp::quantize_cost;

/// `RNS/Identity.py:710` `__invalid_cache_max`.
pub(in crate::transport) const INVALID_ANNOUNCE_CACHE_MAX: usize = 384;

/// Identifies a received announce across replays. The packet hash leaves out the hops,
/// the header type and the context flag; the flag is kept here because it decides
/// whether the announce is parsed with a ratchet, so a flipped copy of a genuine
/// announce fails validation without poisoning the genuine one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::transport) struct InvalidAnnounceKey {
    hash: Hash,
    ratchet_flag: bool,
}

impl InvalidAnnounceKey {
    pub(in crate::transport) fn of(packet: &Packet) -> Self {
        Self { hash: packet.hash(), ratchet_flag: packet.header.context_flag == ContextFlag::Set }
    }
}

/// Why an announce was dropped, as Python's cached invalidation signal
/// (`RNS/Identity.py:712-722`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::transport) enum InvalidAnnounce {
    NoStamp,
    /// A stamp below the required cost, with its value.
    InsufficientStamp(f64),
    /// A malformed announce, a bad signature or a destination hash mismatch.
    Invalid,
}

/// Announces dropped before the queue, oldest first, so a replay is refused without
/// being validated again.
#[derive(Debug, Default)]
pub(in crate::transport) struct InvalidAnnounceCache {
    entries: VecDeque<(InvalidAnnounceKey, InvalidAnnounce)>,
}

impl InvalidAnnounceCache {
    /// Records `kind` for `key`, evicting the oldest entries past the cap
    /// (`RNS/Identity.py:715-719`). A key already present keeps its place.
    pub(in crate::transport) fn record(&mut self, key: InvalidAnnounceKey, kind: InvalidAnnounce) {
        if let Some(entry) = self.entries.iter_mut().find(|(cached, _)| *cached == key) {
            entry.1 = kind;
            return;
        }
        self.entries.push_back((key, kind));
        while self.entries.len() > INVALID_ANNOUNCE_CACHE_MAX {
            self.entries.pop_front();
        }
    }

    /// The cached reason to refuse `key` at `required_cost`. An insufficient stamp whose
    /// value now meets the cost is left to be validated again (`RNS/Identity.py:766-772`);
    /// its entry stays, keeping its place, until [`Self::forget`] drops it once the
    /// announce validates. That happens only if the required cost drops below the cost the
    /// stamp was refused at, and a transport's stamp policy is fixed for its lifetime, so
    /// today it never does.
    pub(in crate::transport) fn rejection(
        &self,
        key: &InvalidAnnounceKey,
        required_cost: f64,
    ) -> Option<InvalidAnnounce> {
        let kind = self.entries.iter().find(|(cached, _)| cached == key)?.1;
        if let InvalidAnnounce::InsufficientStamp(value) = kind {
            if quantize_cost(required_cost) <= quantize_cost(value) {
                return None;
            }
        }
        Some(kind)
    }

    /// Drops any entry for `key` once its announce validated (`RNS/Identity.py:700`).
    pub(in crate::transport) fn forget(&mut self, key: &InvalidAnnounceKey) {
        self.entries.retain(|(cached, _)| cached != key);
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(n: usize) -> InvalidAnnounceKey {
        let mut bytes = [0u8; 32];
        bytes[..8].copy_from_slice(&(n as u64).to_be_bytes());
        InvalidAnnounceKey { hash: Hash::new(bytes), ratchet_flag: false }
    }

    #[test]
    fn evicts_the_oldest_entry_past_384() {
        let mut cache = InvalidAnnounceCache::default();
        for n in 0..=INVALID_ANNOUNCE_CACHE_MAX {
            cache.record(key(n), InvalidAnnounce::Invalid);
        }
        assert_eq!(cache.len(), INVALID_ANNOUNCE_CACHE_MAX);
        assert_eq!(cache.rejection(&key(0), 0.0), None, "the oldest is evicted");
        assert_eq!(cache.rejection(&key(1), 0.0), Some(InvalidAnnounce::Invalid));
        assert_eq!(
            cache.rejection(&key(INVALID_ANNOUNCE_CACHE_MAX), 0.0),
            Some(InvalidAnnounce::Invalid)
        );
    }

    #[test]
    fn re_recording_a_key_keeps_its_position_and_updates_its_kind() {
        let mut cache = InvalidAnnounceCache::default();
        cache.record(key(0), InvalidAnnounce::Invalid);
        for n in 1..INVALID_ANNOUNCE_CACHE_MAX {
            cache.record(key(n), InvalidAnnounce::Invalid);
        }
        cache.record(key(0), InvalidAnnounce::NoStamp);
        assert_eq!(cache.len(), INVALID_ANNOUNCE_CACHE_MAX);
        assert_eq!(cache.rejection(&key(0), 0.0), Some(InvalidAnnounce::NoStamp));

        cache.record(key(INVALID_ANNOUNCE_CACHE_MAX), InvalidAnnounce::Invalid);
        assert_eq!(cache.rejection(&key(0), 0.0), None, "still the oldest");
        assert_eq!(cache.rejection(&key(1), 0.0), Some(InvalidAnnounce::Invalid));
    }

    #[test]
    fn an_insufficient_stamp_is_revalidated_only_once_it_meets_the_cost() {
        let mut cache = InvalidAnnounceCache::default();
        cache.record(key(1), InvalidAnnounce::InsufficientStamp(7.5));
        assert_eq!(cache.rejection(&key(1), 8.0), Some(InvalidAnnounce::InsufficientStamp(7.5)));
        assert_eq!(cache.rejection(&key(1), 7.5), None, "the value meets the cost");
        assert_eq!(cache.len(), 1, "the entry stays until the announce validates");
        cache.forget(&key(1));
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn the_ratchet_flag_separates_keys_with_one_hash() {
        let mut cache = InvalidAnnounceCache::default();
        let flipped = InvalidAnnounceKey { ratchet_flag: true, ..key(2) };
        cache.record(flipped, InvalidAnnounce::Invalid);
        assert_eq!(cache.rejection(&key(2), 0.0), None);
        cache.forget(&flipped);
        assert_eq!(cache.len(), 0);
    }
}
