use super::*;

#[cfg(test)]
pub(in crate::transport) async fn retransmit_announces<'a>(
    handler: MutexGuard<'a, TransportHandler>,
) {
    retransmit_announces_at(handler, Instant::now()).await;
}

#[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
async fn retransmit_announces_at<'a>(mut handler: MutexGuard<'a, TransportHandler>, now: Instant) {
    let transport_id = *handler.config.identity.address_hash();
    let messages = handler.announce_table.drain_retransmissions_at(&transport_id, now);

    for message in messages {
        handler.send(message).await;
    }
}

#[allow(clippy::await_holding_invalid_type)] // TASK-026: iface_manager guard spans release_queued_announces, see TransportHandler lock discipline
pub(in crate::transport) async fn announce_retransmit_tick(
    handler_arc: &Arc<Mutex<TransportHandler>>,
    now: Instant,
) {
    retransmit_announces_at(handler_arc.lock().await, now).await;
    release_held_announces(handler_arc.lock().await).await;

    let iface_manager = handler_arc.lock().await.iface_manager.clone();
    iface_manager.lock().await.release_queued_announces().await;
}

pub(in crate::transport) async fn release_held_announces<'a>(
    handler: MutexGuard<'a, TransportHandler>,
) {
    let mut handler = handler;
    let released = handler.announce_limits.release_ready();
    let inbound_queues = handler.inbound_queues.clone();

    for released_announce in released {
        let queued = QueuedInbound {
            message: RxMessage {
                address: released_announce.iface,
                packet: released_announce.packet,
                source: released_announce.source,
            },
            ingress_limited: true,
            packet_cache_inserted: false,
            path_request: None,
        };
        if let Err(full) = inbound_queues.enqueue(InboundTrafficClass::IngressLimited, queued) {
            log::warn!(
                "dropping released announce because ingress-limited queue is full iface={} hash={}",
                full.item.message.address,
                full.item.message.packet.hash()
            );
        }
    }
}
