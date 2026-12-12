const HASHMAP_IS_NOT_EXHAUSTED: u8 = 0x00;
const HASHMAP_IS_EXHAUSTED: u8 = 0xFF;
const HASHMAP_IS_EMPTY: u8 = 0xFE;

/// What a resource request says about the receiver's hashmap, carried in its
/// first byte (`RNS/Resource.py:140-142`).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashmapStatus {
    /// The receiver holds the hashes it needs next.
    NotExhausted,
    /// The receiver ran out of mapped parts and asks for the segment after
    /// `last_map_hash`, the last hash it holds.
    Exhausted { last_map_hash: [u8; MAPHASH_LEN] },
    /// The advertisement carried no hashmap, so the sender answers with
    /// segment zero (`RNS/Resource.py:960-962`).
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceRequest {
    pub hashmap: HashmapStatus,
    pub resource_hash: Hash,
    pub requested_hashes: Vec<[u8; MAPHASH_LEN]>,
}

impl ResourceRequest {
    /// Whether the sender should answer with a hashmap update.
    pub fn wants_hashmap(&self) -> bool {
        matches!(self.hashmap, HashmapStatus::Exhausted { .. } | HashmapStatus::Empty)
    }

    /// `hmu_part + resource_hash + requested_hashes` (`RNS/Resource.py:982-991`).
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            1 + MAPHASH_LEN + HASH_SIZE + self.requested_hashes.len() * MAPHASH_LEN,
        );
        match self.hashmap {
            HashmapStatus::NotExhausted => out.push(HASHMAP_IS_NOT_EXHAUSTED),
            HashmapStatus::Exhausted { last_map_hash } => {
                out.push(HASHMAP_IS_EXHAUSTED);
                out.extend_from_slice(&last_map_hash);
            }
            HashmapStatus::Empty => out.push(HASHMAP_IS_EMPTY),
        }
        out.extend_from_slice(self.resource_hash.as_slice());
        for hash in &self.requested_hashes {
            out.extend_from_slice(hash);
        }
        out
    }

    /// Reads a request as the reference sender does (`RNS/Resource.py:1020-1033`):
    /// a first byte other than `0xFF` or `0xFE` means not exhausted, and a
    /// trailing partial map hash is ignored. Only a request too short to hold
    /// its resource hash is refused.
    pub fn decode(data: &[u8]) -> Result<Self, RnsError> {
        let (&first, rest) = data.split_first().ok_or(RnsError::PacketError)?;
        let (hashmap, rest) = match first {
            HASHMAP_IS_EXHAUSTED => {
                let last_map_hash = copy_fixed::<MAPHASH_LEN>(rest)?;
                (HashmapStatus::Exhausted { last_map_hash }, &rest[MAPHASH_LEN..])
            }
            HASHMAP_IS_EMPTY => (HashmapStatus::Empty, rest),
            _ => (HashmapStatus::NotExhausted, rest),
        };
        let resource_hash = Hash::new(copy_hash(rest)?);
        let (requested_hashes, _) = rest[HASH_SIZE..].as_chunks::<MAPHASH_LEN>();
        Ok(Self { hashmap, resource_hash, requested_hashes: requested_hashes.to_vec() })
    }
}
