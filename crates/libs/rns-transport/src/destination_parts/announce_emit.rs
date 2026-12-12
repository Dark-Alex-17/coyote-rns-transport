const ANNOUNCE_STAMP_LENGTH: usize = StampLength::Network.bytes();

/// A HEADER_1 announce's bytes ahead of its data: flags, hops, destination hash and
/// context.
const ANNOUNCE_HEADER_LENGTH: usize = 2 + ADDRESS_HASH_SIZE + 1;

/// The largest announce packet, counted with the transport id a relay inserts: the
/// 500-byte Reticulum MTU (`RNS/Packet.py:240-243`).
const MAX_ANNOUNCE_SIZE: usize = crate::destination::link::LEGACY_RETICULUM_MTU;
const _: () = assert!(MAX_ANNOUNCE_SIZE == 500, "Python's announce MTU");

/// How a destination stamps its own announces: whether the stamp block is emitted, the
/// stamp it carries, the value that stamp must reach and the link request cost the block
/// announces (`RNS/Destination.py:172-176`), and the whole unix second of the last announce
/// built (`RNS/Destination.py:186`).
#[derive(Clone, Copy)]
struct AnnounceEmit {
    emit_stamp: bool,
    stamp: Option<[u8; ANNOUNCE_STAMP_LENGTH]>,
    target_value: f64,
    link_cost: f64,
    announce_timebase: u64,
}

impl Default for AnnounceEmit {
    fn default() -> Self {
        Self {
            emit_stamp: false,
            stamp: None,
            target_value: DESTINATION_VALUE,
            link_cost: DEFAULT_LINK_COST,
            announce_timebase: 0,
        }
    }
}

impl Destination<PrivateIdentity, Input, Single> {
    /// Whether announces built from now on end their app data with the stamp block.
    /// Off by default, so announces keep the unstamped layout older peers expect.
    #[must_use]
    pub fn emit_stamp(&self) -> bool {
        self.announce_emit.emit_stamp
    }

    /// Stamps the announces built from now on, as Python does under
    /// `Transport.STAMP_DESTINATIONS` (`RNS/Destination.py:366-375`). While it is on,
    /// [`Self::announce`], [`Self::announce_with_context`] and a path response not
    /// answered from the tag cache fail with [`RnsError::StampUnavailable`] until
    /// [`Self::set_stamp`] gives the destination a stamp.
    ///
    /// A transport whose [`crate::stamp::StampPolicy::emits`] turns this on when the
    /// destination is registered with it or announced through `send_announce` or
    /// `try_send_announce`, and grinds the stamp in the background. It never turns it
    /// off. A destination announced without a transport keeps it off unless the caller
    /// turns it on, grinds a stamp over [`Self::stamp_material`] at
    /// [`Self::target_value`] and passes it to [`Self::set_stamp`].
    pub fn set_emit_stamp(&mut self, emit: bool) {
        self.announce_emit.emit_stamp = emit;
    }

    /// The stamp announced, if one has been set.
    #[must_use]
    pub fn stamp(&self) -> Option<&[u8; ANNOUNCE_STAMP_LENGTH]> {
        self.announce_emit.stamp.as_ref()
    }

    /// Sets the stamp announced. One stamp serves every announce, as its material has no
    /// per-announce part (`RNS/Destination.py:399-400`).
    ///
    /// # Errors
    ///
    /// [`RnsError::InvalidStamp`] when `stamp` is not valid for
    /// [`Self::stamp_material`] at [`Self::target_value`]; the stamp held before is kept.
    pub fn set_stamp(&mut self, stamp: [u8; ANNOUNCE_STAMP_LENGTH]) -> Result<(), RnsError> {
        if !stamp_valid(&stamp, self.announce_emit.target_value, &self.stamp_material()) {
            return Err(RnsError::InvalidStamp);
        }
        self.announce_emit.stamp = Some(stamp);
        Ok(())
    }

    /// The material an announce stamp is ground over, `destination_hash || public_key ||
    /// name_hash` (`Destination.stamp_material`, `RNS/Destination.py:399-400`), used as
    /// an unexpanded workblock.
    #[must_use]
    pub fn stamp_material(&self) -> Vec<u8> {
        let identity = self.identity.as_identity();
        announce_stamp_material(
            &self.desc.address_hash,
            identity.public_key_bytes(),
            identity.verifying_key_bytes(),
            self.desc.name.as_name_hash_slice(),
        )
    }

    /// The value a stamp must reach to be set, [`DESTINATION_VALUE`] unless changed
    /// (`Destination.target_value`, `RNS/Destination.py:405-407`).
    #[must_use]
    pub fn target_value(&self) -> f64 {
        self.announce_emit.target_value
    }

    /// Sets the stamp value, clamped to [`DESTINATION_VALUE`] through `STAMP_COST_CAP`
    /// as `Destination.set_value` does (`RNS/Destination.py:409-415`). A transport whose
    /// [`crate::stamp::StampPolicy::emits`] raises it to the policy's
    /// [`crate::stamp::StampPolicy::destination_value`] when that is higher, and never
    /// lowers it.
    ///
    /// A held stamp below the new value is dropped. While [`Self::emit_stamp`] is on,
    /// announces then fail with [`RnsError::StampUnavailable`] until [`Self::set_stamp`]
    /// gives a stamp at the new value. Python grinds a new stamp before the next announce
    /// (`RNS/Destination.py:268-270`); here the transport grinds one on the next
    /// `send_announce` or `try_send_announce`, and a destination announced without a
    /// transport leaves the grind to the caller.
    ///
    /// # Errors
    ///
    /// [`RnsError::InvalidArgument`] for NaN, which Python's `min` and `max` turn into
    /// a bound picked by argument order.
    pub fn set_target_value(&mut self, value: f64) -> Result<(), RnsError> {
        if value.is_nan() {
            return Err(RnsError::InvalidArgument);
        }
        let value = value.clamp(DESTINATION_VALUE, f64::from(STAMP_COST_CAP));
        self.announce_emit.target_value = value;
        if let Some(stamp) = self.announce_emit.stamp {
            if !stamp_valid(&stamp, value, &self.stamp_material()) {
                self.announce_emit.stamp = None;
                log::debug!(
                    "destination({}): stamp dropped, below the new target value {}",
                    self.desc.address_hash,
                    value
                );
            }
        }
        Ok(())
    }

    /// The link request stamp cost announced, [`DEFAULT_LINK_COST`] unless set
    /// (`Destination.get_link_cost`, `RNS/Destination.py:425-435`).
    #[must_use]
    pub fn link_cost(&self) -> f64 {
        self.announce_emit.link_cost
    }

    /// Sets the link request stamp cost announced, clamped to `0..=LINK_COST_CAP` as
    /// `Destination.set_link_cost` does (`RNS/Destination.py:417-423`); `0.0` announces
    /// that links need no stamp. The cost is stored as [`quantize_cost`] of the clamped
    /// value, the value the stamp block puts on the wire. The cost belongs to this
    /// destination and is not seeded from the transport's [`crate::stamp::StampPolicy`].
    ///
    /// # Errors
    ///
    /// [`RnsError::InvalidArgument`] for NaN, as for [`Self::set_target_value`].
    pub fn set_link_cost(&mut self, cost: f64) -> Result<(), RnsError> {
        if cost.is_nan() {
            return Err(RnsError::InvalidArgument);
        }
        self.announce_emit.link_cost = quantize_cost(cost.clamp(0.0, f64::from(LINK_COST_CAP)));
        Ok(())
    }

    /// The whole unix second the last announce or path response was built in, `0` before
    /// the first (`Destination.announce_timebase`, `RNS/Destination.py:349-351`). A path
    /// response answered from the tag cache leaves it unchanged.
    pub(crate) fn announce_timebase(&self) -> u64 {
        self.announce_emit.announce_timebase
    }

    fn announce_ext(&self) -> Result<Option<[u8; ANNOUNCE_EXT_LENGTH]>, RnsError> {
        if !self.announce_emit.emit_stamp {
            return Ok(None);
        }
        let stamp = self.announce_emit.stamp.ok_or(RnsError::StampUnavailable)?;
        Ok(Some(AnnounceStampExt::new(stamp, self.link_cost()).to_bytes()))
    }

    fn build_announce<R: CryptoRngCore + Copy>(
        &mut self,
        rng: R,
        app_data: Option<&[u8]>,
        context: PacketContext,
    ) -> Result<Packet, RnsError> {
        self.build_announce_at(rng, app_data, context, now_secs())
    }

    /// The announce at unix time `now`. With `emit_stamp` on, the stamp block is appended
    /// to the app data before signing, so the signature covers it
    /// (`RNS/Destination.py:366-381`).
    ///
    /// Fails with [`RnsError::StampUnavailable`] or [`RnsError::AnnounceTooLarge`]
    /// before drawing randomness or rotating a ratchet.
    fn build_announce_at<R: CryptoRngCore + Copy>(
        &mut self,
        rng: R,
        app_data: Option<&[u8]>,
        context: PacketContext,
        now: f64,
    ) -> Result<Packet, RnsError> {
        let ext = self.announce_ext()?;

        let data_length = MIN_ANNOUNCE_DATA_LENGTH
            + if self.ratchet_state.enabled { RATCHET_LENGTH } else { 0 }
            + app_data.map_or(0, <[u8]>::len)
            + ext.map_or(0, |ext| ext.len());
        let size = ANNOUNCE_HEADER_LENGTH + data_length + ADDRESS_HASH_SIZE;
        if size > MAX_ANNOUNCE_SIZE {
            return Err(RnsError::AnnounceTooLarge { size, max: MAX_ANNOUNCE_SIZE });
        }

        let mut packet_data = PacketDataBuffer::new();

        // Python Reticulum encodes announce randomness as 5 random bytes
        // followed by a 5-byte big-endian unix timestamp. Matching this
        // layout keeps announce freshness/path ordering interoperable.
        let mut rand_hash = [0u8; RAND_HASH_LENGTH];
        let mut random_part = [0u8; RAND_HASH_LENGTH / 2];
        let mut rng_mut = rng;
        rng_mut.fill_bytes(&mut random_part);
        rand_hash[..RAND_HASH_LENGTH / 2].copy_from_slice(&random_part);
        let emitted_secs = now.floor() as u64;
        let emitted_be = emitted_secs.to_be_bytes();
        rand_hash[RAND_HASH_LENGTH / 2..].copy_from_slice(&emitted_be[3..8]);

        let pub_key = self.identity.as_identity().public_key_bytes();
        let verifying_key = self.identity.as_identity().verifying_key_bytes();

        let ratchet = if self.ratchet_state.enabled {
            self.ratchet_state.rotate_if_needed(&self.identity, now)?;
            self.ratchet_state.current_ratchet_public()
        } else {
            None
        };

        packet_data
            .chain_safe_write(self.desc.address_hash.as_slice())
            .chain_safe_write(pub_key)
            .chain_safe_write(verifying_key)
            .chain_safe_write(self.desc.name.as_name_hash_slice())
            .chain_safe_write(&rand_hash);

        if let Some(ratchet) = ratchet {
            packet_data.chain_safe_write(&ratchet);
        }

        if let Some(data) = app_data {
            packet_data.chain_safe_write(data);
        }

        if let Some(ext) = ext {
            packet_data.chain_safe_write(&ext);
        }

        let signature = self.identity.sign(packet_data.as_slice());

        packet_data.reset();

        packet_data
            .chain_safe_write(pub_key)
            .chain_safe_write(verifying_key)
            .chain_safe_write(self.desc.name.as_name_hash_slice())
            .chain_safe_write(&rand_hash);

        if let Some(ratchet) = ratchet {
            packet_data.chain_safe_write(&ratchet);
        }

        packet_data.chain_safe_write(&signature.to_bytes());

        if let Some(data) = app_data {
            packet_data.write(data)?;
        }

        if let Some(ext) = ext {
            packet_data.write(&ext)?;
        }

        // Set only once the build can no longer fail, so a failed build does not throttle
        // the next announce.
        self.announce_emit.announce_timebase = emitted_secs;
        Ok(Packet {
            header: Header {
                ifac_flag: IfacFlag::Open,
                header_type: HeaderType::Type1,
                context_flag: if ratchet.is_some() { ContextFlag::Set } else { ContextFlag::Unset },
                propagation_type: PropagationType::Broadcast,
                destination_type: DestinationType::Single,
                packet_type: PacketType::Announce,
                hops: 0,
            },
            ifac: None,
            destination: self.desc.address_hash,
            transport: None,
            context,
            data: packet_data,
        })
    }
}
