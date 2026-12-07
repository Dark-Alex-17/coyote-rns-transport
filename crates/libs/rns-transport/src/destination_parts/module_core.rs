pub use primitives::{
    group_decrypt, group_encrypt, Direction, Group, Input, Output, Plain, Single, Type,
};

pub use ratchet::RATCHET_LENGTH;

use ratchet::{try_decrypt_with_ratchets, RatchetState};

pub const NAME_HASH_LENGTH: usize = 10;

pub const RAND_HASH_LENGTH: usize = 10;

pub const PATH_RESPONSE_TAG_WINDOW: u64 = 30;

pub const PATH_RESPONSE_TAG_CAP: usize = 64;

pub const MIN_ANNOUNCE_DATA_LENGTH: usize =
    PUBLIC_KEY_LENGTH * 2 + NAME_HASH_LENGTH + RAND_HASH_LENGTH + SIGNATURE_LENGTH;

/// Mirrors Python Reticulum's `RNS.Destination.PROVE_NONE`/`PROVE_APP`/
/// `PROVE_ALL` (`RNS/Destination.py:69-72`): whether a plain `Data` packet
/// is proved on receipt. `None` never proves; `All` always proves; `App`
/// defers to a `ProofRequestedHandler`, called per packet. As a
/// destination's `proof_strategy` (default `None`, Python's own default) it
/// governs the opportunistic packets `transport::wire::handle_data` sees;
/// the same values govern a link's plain Data packets through
/// `Link::set_proof_strategy`, or `set_link_proof_strategy` on the
/// destination that accepts the link (default `All`), as Python's
/// `PROVE_ALL`/`PROVE_APP` arms do in `RNS/Link.py:961-968`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum ProofStrategy {
    #[default]
    None,
    App,
    All,
}

/// Mirrors Python Reticulum's `Destination.set_proof_requested_callback`
/// (`RNS/Destination.py:350-367`): registered via
/// `Destination::set_proof_requested_callback` or
/// `Link::set_proof_requested_callback`, consulted by
/// `transport::wire::handle_data` when the destination's `proof_strategy`
/// is `App` and by a link's `Link::should_auto_prove` when its strategy
/// (copied from `link_proof_strategy` at accept or set with
/// `Link::set_proof_strategy`) is `App`. Implemented generically for any
/// `Fn(&Packet) -> bool + Send + Sync` closure below, so callers can pass a
/// closure directly; a named trait (rather than a bare `dyn Fn` field)
/// matches this crate's existing `ReceiptHandler` convention (`transport::core`).
///
/// Runs synchronously, inline, under the transport handler's lock plus
/// either the destination lock or the link lock: it must not block and must
/// not lock the destination, the link or the transport; `tokio::sync::Mutex`
/// is not reentrant. It must not panic either: it is consulted without a
/// panic guard, so a panic unwinds into the transport's inbound worker (the
/// destination consult in `transport::wire::handle_data`) or into the link's
/// packet handler (`Link::should_auto_prove`), unlike `RNS/Link.py:966-968`,
/// which catches and logs the application's exception.
pub trait ProofRequestedHandler: Send + Sync {
    fn proof_requested(&self, packet: &Packet) -> bool;
}

impl<F: Fn(&Packet) -> bool + Send + Sync> ProofRequestedHandler for F {
    fn proof_requested(&self, packet: &Packet) -> bool {
        self(packet)
    }
}

#[derive(Copy, Clone)]
pub struct DestinationName {
    pub hash: Hash,
}

impl DestinationName {
    pub fn new(app_name: &str, aspects: &str) -> Self {
        let hash = Hash::new(
            Hash::generator()
                .chain_update(app_name.as_bytes())
                .chain_update(".".as_bytes())
                .chain_update(aspects.as_bytes())
                .finalize()
                .into(),
        );

        Self { hash }
    }

    /// Build a destination name that has no aspects.
    ///
    /// Python Reticulum hashes an application with no aspects as `app_name`,
    /// not `app_name.`.  Keeping this constructor explicit avoids changing
    /// the long-standing two-component `new` API while allowing utilities
    /// such as `rnsh` to address their reference destination exactly.
    pub fn new_app(app_name: &str) -> Self {
        let hash = Hash::new(
            Hash::generator().chain_update(app_name.as_bytes()).finalize().into(),
        );

        Self { hash }
    }

    pub fn new_from_hash_slice(hash_slice: &[u8]) -> Self {
        let mut hash = [0u8; 32];
        hash[..hash_slice.len()].copy_from_slice(hash_slice);

        Self { hash: Hash::new(hash) }
    }

    pub fn as_name_hash_slice(&self) -> &[u8] {
        &self.hash.as_slice()[..NAME_HASH_LENGTH]
    }
}

#[derive(Copy, Clone)]
pub struct DestinationDesc {
    pub identity: Identity,
    pub address_hash: AddressHash,
    pub name: DestinationName,
}

impl fmt::Display for DestinationDesc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.address_hash)?;

        Ok(())
    }
}

pub type DestinationAnnounce = Packet;

#[non_exhaustive]
pub struct AnnounceInfo<'a> {
    pub destination: SingleOutputDestination,
    /// The announced app data, without its stamp block when the stamp is valid at the
    /// required cost (`RNS/Identity.py:875-877`); otherwise exactly as signed. Empty when
    /// the announce carries no app data, where Python has `None`.
    pub app_data: &'a [u8],
    pub ratchet: Option<[u8; RATCHET_LENGTH]>,
    pub random_blob: [u8; RAND_HASH_LENGTH],
    /// The value of the announce's known-format stamp block whether or not it meets the
    /// required cost, Python's `dst_value` (`RNS/Identity.py:873`), which Python returns
    /// as the announce's `stamp_value` (`RNS/Identity.py:931`). `None` when the announce
    /// carries no known-format block.
    pub stamp_value: Option<f64>,
    /// The link request stamp cost the destination announces, only when its stamp is
    /// valid at the required cost (`RNS/Identity.py:879`).
    pub link_cost: Option<f64>,
}

impl DestinationAnnounce {
    /// [`validate_with_cost`](Self::validate_with_cost) at [`DESTINATION_COST`], the
    /// receiver's default required stamp cost.
    pub fn validate(packet: &Packet) -> Result<AnnounceInfo<'_>, RnsError> {
        Self::validate_with_cost(packet, None)
    }

    /// Checks the announce's destination hash and signature, the signature over the
    /// whole app data, then its stamp block at `required_cost` (default
    /// [`DESTINATION_COST`]) as `RNS/Identity.py:840-879` does. An unstamped or
    /// under-stamped announce still validates, with its app data unchanged; enforcing a
    /// stamp is the caller's choice, read from [`AnnounceInfo::stamp_status`].
    ///
    /// A `required_cost` of `0.0` accepts any known-format stamp block, as Python does at
    /// a required value of 0. A NaN, negative or above-`STAMP_COST_CAP` cost is refused
    /// with [`RnsError::InvalidArgument`], the range `StampPolicy` costs are held to.
    pub fn validate_with_cost(
        packet: &Packet,
        required_cost: Option<f64>,
    ) -> Result<AnnounceInfo<'_>, RnsError> {
        if packet.header.packet_type != PacketType::Announce {
            return Err(RnsError::PacketError);
        }
        let required_cost = required_cost.unwrap_or(DESTINATION_COST);
        if !cost_in_range(required_cost) {
            return Err(RnsError::InvalidArgument);
        }

        let announce_data = packet.data.as_slice();

        if announce_data.len() < MIN_ANNOUNCE_DATA_LENGTH {
            return Err(RnsError::OutOfMemory);
        }

        let mut offset = 0usize;

        let public_key = {
            let mut key_data = [0u8; PUBLIC_KEY_LENGTH];
            key_data.copy_from_slice(&announce_data[offset..(offset + PUBLIC_KEY_LENGTH)]);
            offset += PUBLIC_KEY_LENGTH;
            PublicKey::from(key_data)
        };

        let verifying_key = {
            let mut key_data = [0u8; PUBLIC_KEY_LENGTH];
            key_data.copy_from_slice(&announce_data[offset..(offset + PUBLIC_KEY_LENGTH)]);
            offset += PUBLIC_KEY_LENGTH;

            VerifyingKey::from_bytes(&key_data).map_err(|_| RnsError::CryptoError)?
        };

        let identity = Identity::new(public_key, verifying_key);

        let name_hash = &announce_data[offset..(offset + NAME_HASH_LENGTH)];
        offset += NAME_HASH_LENGTH;
        let rand_hash = &announce_data[offset..(offset + RAND_HASH_LENGTH)];
        let mut random_blob = [0u8; RAND_HASH_LENGTH];
        random_blob.copy_from_slice(rand_hash);
        offset += RAND_HASH_LENGTH;
        let destination = &packet.destination;
        let expected_hash =
            create_address_hash(&identity, &DestinationName::new_from_hash_slice(name_hash));
        if expected_hash != *destination {
            return Err(RnsError::IncorrectHash);
        }

        let verify_announce =
            |ratchet: Option<&[u8]>, signature: &[u8], app_data: &[u8]| -> Result<(), RnsError> {
                // Keeping signed data on stack is only option for now.
                // Verification function doesn't support prehashed message.
                let mut signed_data = PacketDataBuffer::new();
                signed_data
                    .chain_write(destination.as_slice())?
                    .chain_write(public_key.as_bytes())?
                    .chain_write(verifying_key.as_bytes())?
                    .chain_write(name_hash)?
                    .chain_write(rand_hash)?;
                if let Some(ratchet) = ratchet {
                    signed_data.chain_write(ratchet)?;
                }
                if !app_data.is_empty() {
                    signed_data.chain_write(app_data)?;
                }
                let signature =
                    Signature::from_slice(signature).map_err(|_| RnsError::CryptoError)?;
                identity
                    .verify(signed_data.as_slice(), &signature)
                    .map_err(|_| RnsError::IncorrectSignature)
            };

        let remaining = announce_data.len().saturating_sub(offset);
        if remaining < SIGNATURE_LENGTH {
            return Err(RnsError::OutOfMemory);
        }

        let has_ratchet_flag = packet.header.context_flag == ContextFlag::Set;
        let (ratchet, sig_start) = if has_ratchet_flag {
            if remaining < SIGNATURE_LENGTH + RATCHET_LENGTH {
                return Err(RnsError::OutOfMemory);
            }
            let mut ratchet_bytes = [0u8; RATCHET_LENGTH];
            ratchet_bytes.copy_from_slice(&announce_data[offset..offset + RATCHET_LENGTH]);
            (Some(ratchet_bytes), offset + RATCHET_LENGTH)
        } else {
            (None, offset)
        };
        let sig_end = sig_start + SIGNATURE_LENGTH;
        let signature = &announce_data[sig_start..sig_end];
        let signed_app_data = &announce_data[sig_end..];
        verify_announce(ratchet.as_ref().map(|bytes| &bytes[..]), signature, signed_app_data)?;

        let stamp = AnnounceStampCheck::new(
            destination,
            &public_key,
            &verifying_key,
            name_hash,
            signed_app_data,
            required_cost,
        );
        Ok(AnnounceInfo {
            destination: SingleOutputDestination::new(
                identity,
                DestinationName::new_from_hash_slice(name_hash),
            ),
            app_data: stamp.app_data,
            ratchet,
            random_blob,
            stamp_value: stamp.stamp_value,
            link_cost: stamp.link_cost,
        })
    }
}

pub struct Destination<I: HashIdentity, D: Direction, T: Type> {
    pub direction: PhantomData<D>,
    pub r#type: PhantomData<T>,
    pub identity: I,
    pub desc: DestinationDesc,
    max_request_size: Option<usize>,
    max_response_size: Option<usize>,
    request_handlers: HashMap<PathHash, Arc<RegisteredHandler>>,
    ratchet_state: RatchetState,
    path_responses: BTreeMap<Vec<u8>, (Instant, Packet)>,
    path_response_queue: VecDeque<(Vec<u8>, Instant)>,
    pub(crate) proof_strategy: ProofStrategy,
    pub(crate) proof_requested_callback: Option<Arc<dyn ProofRequestedHandler>>,
    link_proof_strategy: ProofStrategy,
    announce_emit: AnnounceEmit,
}

impl<I: HashIdentity, D: Direction, T: Type> Destination<I, D, T> {
    pub fn destination_type(&self) -> packet::DestinationType {
        <T as Type>::destination_type()
    }
}

// impl<I: DecryptIdentity + HashIdentity, T: Type> Destination<I, Input, T> {
//     pub fn decrypt<'b, R: CryptoRngCore + Copy>(
//         &self,
//         rng: R,
//         data: &[u8],
//         out_buf: &'b mut [u8],
//     ) -> Result<&'b [u8], RnsError> {
//         self.identity.decrypt(rng, data, out_buf)
//     }
// }

// impl<I: EncryptIdentity + HashIdentity, D: Direction, T: Type> Destination<I, D, T> {
//     pub fn encrypt<'b, R: CryptoRngCore + Copy>(
//         &self,
//         rng: R,
//         text: &[u8],
//         out_buf: &'b mut [u8],
//     ) -> Result<&'b [u8], RnsError> {
//         // self.identity.encrypt(
//         //     rng,
//         //     text,
//         //     Some(self.identity.as_address_hash_slice()),
//         //     out_buf,
//         // )
//     }
// }

pub enum DestinationHandleStatus {
    None,
    LinkProof,
}
