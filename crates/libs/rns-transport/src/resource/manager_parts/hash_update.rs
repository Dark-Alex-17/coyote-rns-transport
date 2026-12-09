impl ResourceManager {
    fn handle_hash_update_into(
        &mut self,
        packet: &Packet,
        link: &mut Link,
        responses: &mut Vec<Packet>,
    ) {
        let update = match ResourceHashUpdate::decode(packet.data.as_slice()) {
            Ok(update) => update,
            Err(error) => {
                log::debug!(
                    "[resource-diag] hash_update_decode_failed link={} reason={error} len={}",
                    link.id(),
                    packet.data.len()
                );
                return;
            }
        };
        let receiver = self.incoming.get_mut(&update.resource_hash);
        let Some(receiver) = receiver.filter(|receiver| receiver.link_id == *link.id()) else {
            log::debug!(
                "[resource-diag] hash_update_dropped link={} hash={} reason=no_matching_receiver",
                link.id(),
                update.resource_hash
            );
            return;
        };
        match receiver.handle_hash_update(&update) {
            HashUpdateOutcome::Ignored => return,
            HashUpdateOutcome::Applied => {}
            HashUpdateOutcome::Invalid(reason) => {
                log::debug!(
                    "[resource-diag] hash_update_invalid link={} hash={} segment={} reason={reason}",
                    link.id(),
                    update.resource_hash,
                    update.segment
                );
                let (original_hash, progress) = (receiver.original_hash, receiver.progress());
                self.fail_inbound(update.resource_hash, original_hash, *link.id(), progress, reason);
                // The reference receiver's cancel tells the sender to stop
                // (`RNS/Resource.py:1133-1139`).
                match build_link_packet(
                    link,
                    PacketType::Data,
                    PacketContext::ResourceReceiverCancel,
                    update.resource_hash.as_slice(),
                ) {
                    Ok(packet) => responses.push(packet),
                    Err(error) => log::warn!(
                        "failed to build resource cancel packet hash={} error={error}",
                        update.resource_hash
                    ),
                }
                return;
            }
        }
        let update_now = Instant::now();
        let stats = self.link_stats.get(&receiver.link_id).copied().unwrap_or_else(LinkStats::new);
        let request = receiver.build_request(
            update_now,
            stats.rtt,
            stats.arrival_interval,
            RequestTrigger::Immediate,
        );
        match build_link_packet(
            link,
            PacketType::Data,
            PacketContext::ResourceRequest,
            &request.encode(),
        ) {
            Ok(packet) => {
                receiver.mark_active_request();
                // This request is a send like any other, so it has to
                // refresh the timestamp the exhaustion gate measures
                // against. A hashmap update can arrive and still leave the
                // next fragments unmapped (small hashmap segments, or a
                // window that has grown past one segment), in which case
                // this dispatches *another* hashmap request. Leaving
                // `last_request` pointing at the previous one makes the
                // wait look already expired, so the very next part to
                // arrive emits a duplicate, which walks a reference
                // sender's serving window forward, exactly the stall this
                // gate exists to prevent.
                responses.push(packet)
            }
            Err(_) => {
                log::warn!("failed to build request packet");
            }
        };
    }

    /// Drops the inbound transfer `hash` and reports why: a segment of a
    /// split resource fails the whole assembly, any other transfer gets its
    /// own `InboundFailed`.
    fn fail_inbound(
        &mut self,
        hash: Hash,
        original_hash: Hash,
        link_id: AddressHash,
        progress: ResourceProgress,
        reason: &str,
    ) {
        log::warn!("resource transfer failed link={link_id} hash={hash} reason={reason}");
        self.incoming.remove(&hash);
        if !self.fail_inbound_segments(original_hash, &link_id, reason) {
            self.events.push(ResourceEvent {
                hash: original_hash,
                link_id,
                kind: ResourceEventKind::InboundFailed(ResourceFailure {
                    reason: reason.to_string(),
                    progress,
                }),
            });
        }
    }
}
