use super::path_requests::{
    ground_path_request_ext, request_tag, PathRequestRoute, StampedPathRequest,
};
use crate::stamp::PathRequestStampExt;

/// Stamps the queued path requests, as Python's single stamper does
/// (`RNS/Transport.py:1550-1561`, `:4234-4265`). It grinds with no guard held and hands
/// each stamped packet back for the caller to send under the `iface_manager` guard.
struct StampedDrain {
    handler: Arc<Mutex<TransportHandler>>,
    ifaces: Arc<Mutex<InterfaceManager>>,
    packet_cache: Arc<Mutex<PacketCache>>,
    cancel: CancellationToken,
    queue: Arc<PendingStampedPathRequests>,
    policy: StampPolicy,
    name: String,
    batch: VecDeque<StampedPathRequest>,
}

impl StampedDrain {
    async fn new(handler: Arc<Mutex<TransportHandler>>) -> Self {
        let (ifaces, packet_cache, cancel, queue, policy, name) = {
            let handler = handler.lock().await;
            (
                handler.iface_manager.clone(),
                handler.packet_cache.clone(),
                handler.cancel.clone(),
                handler.pending_stamped_path_requests.clone(),
                handler.config.stamp_policy().clone(),
                handler.config.name.clone(),
            )
        };
        Self {
            handler,
            ifaces,
            packet_cache,
            cancel,
            queue,
            policy,
            name,
            batch: VecDeque::new(),
        }
    }

    /// The next stamped path request with its route, or `None` once the transport is
    /// cancelled, even when the stamp was found after the cancel. A request whose stamp is
    /// not found is dropped.
    #[deny(clippy::await_holding_invalid_type)]
    async fn next(&mut self) -> Option<(PathRequestRoute, Packet)> {
        loop {
            if self.cancel.is_cancelled() {
                return None;
            }
            let Some((destination, route, tag)) = self.batch.pop_front() else {
                tokio::select! {
                    biased;
                    _ = self.cancel.cancelled() => return None,
                    () = self.queue.notified() => {}
                }
                self.batch = self.queue.take_all();
                continue;
            };
            let tag = request_tag(tag);
            let Some(ext) =
                ground_path_request_ext(&self.policy, &self.cancel, &destination, &tag, &self.name)
                    .await
            else {
                continue;
            };
            return self.stamped_packet(&destination, route, tag, ext).await.map(|packet| (route, packet));
        }
    }

    /// The packet for a request whose stamp was found, or `None` when the transport was
    /// cancelled while it was ground, so a stop sends nothing.
    async fn stamped_packet(
        &self,
        destination: &AddressHash,
        route: PathRequestRoute,
        tag: TagBytes,
        ext: PathRequestStampExt,
    ) -> Option<Packet> {
        if self.cancel.is_cancelled() {
            return None;
        }
        let packet =
            self.handler.lock().await.path_requests.generate(destination, Some(tag), Some(ext));
        if let PathRequestRoute::AllExcept(_) = route {
            // Unguarded on purpose: receipt guard, see filter_duplicate_packet / PacketCache::update.
            self.packet_cache.lock().await.update(&packet);
        }
        Some(packet)
    }
}

/// Sends a stamped path request the way its sender would have sent it unstamped:
/// `TransportHandler::dispatch_path_request` for the handler's own requests,
/// `Transport::request_path` for the public ones. The cooldown was recorded when the
/// request was queued, so nothing is recorded here.
async fn send_stamped_path_request(
    ifaces: &mut InterfaceManager,
    route: PathRequestRoute,
    packet: Packet,
) {
    match route {
        PathRequestRoute::AllExcept(iface) => {
            let message = TxMessage { tx_type: TxMessageType::Broadcast(iface), packet };
            ifaces.send_recursive_path_request(message).await;
        }
        PathRequestRoute::OnIface(Some(iface)) => {
            ifaces.send_path_request_on_iface(iface, packet).await;
        }
        PathRequestRoute::OnIface(None) => {
            let message = TxMessage { tx_type: TxMessageType::Broadcast(None), packet };
            ifaces.send_path_request(message).await;
        }
    }
}
