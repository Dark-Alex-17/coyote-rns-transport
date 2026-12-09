impl PathRequests {
    /// A path request for `destination`: `destination | own identity hash | tag`, then
    /// `ext` when given (`RNS/Transport.py:3919-3939`). The body carries the identity
    /// hash on every instance. The packet's `transport` field holds it only when transport
    /// is enabled, and never reaches the wire: the request is HEADER_1, and only a HEADER_2
    /// packet serializes a transport id. A tag longer than a hash is cut to its first 16
    /// bytes, as in Python.
    pub fn generate(
        &mut self,
        destination: &AddressHash,
        tag: Option<TagBytes>,
        ext: Option<PathRequestStampExt>,
    ) -> Packet {
        let tag = request_tag(tag);

        let mut data = PacketDataBuffer::new_from_slice(destination.as_slice());
        data.safe_write(self.identity.as_slice());
        data.safe_write(tag.as_slice());
        if let Some(ext) = ext {
            data.safe_write(&ext.to_bytes());
        }

        let destination = self.controlled_destination.desc.address_hash;

        Packet {
            header: Header {
                ifac_flag: IfacFlag::Open,
                header_type: HeaderType::Type1,
                context_flag: ContextFlag::Unset,
                propagation_type: PropagationType::Broadcast,
                destination_type: DestinationType::Plain,
                packet_type: PacketType::Data,
                hops: 0,
            },
            ifac: None,
            destination,
            transport: self.transport_enabled.then_some(self.identity),
            context: PacketContext::None,
            data,
        }
    }

    pub fn generate_recursive(
        &mut self,
        destination: &AddressHash,
        on_iface: Option<AddressHash>,
        tag: Option<TagBytes>,
    ) -> Option<Packet> {
        if self.allow_recursive(destination, on_iface) {
            log::trace!("tp({}): sending discovery path request for {}", self.name, destination);

            Some(self.generate(destination, tag, None))
        } else {
            None
        }
    }
}
