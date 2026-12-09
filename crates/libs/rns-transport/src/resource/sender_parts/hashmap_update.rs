impl ResourceSender {
    /// Queues the hashmap update for `segment`, failing the transfer when the
    /// segment holds no hashes or the packet cannot be built
    /// (`RNS/Resource.py:1080-1099`).
    fn push_hashmap_update(&mut self, link: &Link, segment: usize, packets: &mut Vec<Packet>) {
        let in_range = segment
            .checked_mul(self.hashmap_segment_len)
            .is_some_and(|start| start < self.map_hashes.len());
        if !in_range {
            log::error!("resource HMU error hash={} segment={segment}", self.resource_hash);
            self.status = ResourceStatus::Failed;
            return;
        }
        let update = ResourceHashUpdate {
            resource_hash: self.resource_hash,
            segment: segment as u32,
            hashmap: slice_hashmap_segment(&self.map_hashes, segment, self.hashmap_segment_len),
        };
        let packet = update.encode().and_then(|payload| {
            build_link_packet(link, PacketType::Data, PacketContext::ResourceHashUpdate, &payload)
        });
        match packet {
            Ok(packet) => packets.push(packet),
            Err(error) => {
                log::warn!(
                    "resource HMU build failed hash={} segment={segment} error={error}",
                    self.resource_hash
                );
                self.status = ResourceStatus::Failed;
            }
        }
    }
}
