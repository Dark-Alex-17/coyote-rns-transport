use super::path_requests::{ground_path_request_ext, request_tag, StampedPathRequest};

/// Stamps the path requests the handler queued, as Python's stamper does
/// (`RNS/Transport.py:1550-1561`, `:4234-4265`). It grinds with no handler guard held and
/// hands each stamped packet back for the caller to send under the guard.
struct StampedDrain {
    handler: Arc<Mutex<TransportHandler>>,
    cancel: CancellationToken,
    queue: Arc<PendingStampedPathRequests>,
    policy: StampPolicy,
    name: String,
    batch: VecDeque<StampedPathRequest>,
}

impl StampedDrain {
    async fn new(handler: Arc<Mutex<TransportHandler>>) -> Self {
        let (cancel, queue, policy, name) = {
            let handler = handler.lock().await;
            (
                handler.cancel.clone(),
                handler.pending_stamped_path_requests.clone(),
                handler.config.stamp_policy().clone(),
                handler.config.name.clone(),
            )
        };
        Self { handler, cancel, queue, policy, name, batch: VecDeque::new() }
    }

    /// The next stamped path request with its destination and interface, or `None` once
    /// the transport is cancelled. A request whose stamp is not found is dropped.
    #[deny(clippy::await_holding_invalid_type)]
    async fn next(&mut self) -> Option<(AddressHash, Option<AddressHash>, Packet)> {
        loop {
            if self.cancel.is_cancelled() {
                return None;
            }
            let Some((destination, on_iface, tag)) = self.batch.pop_front() else {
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
            let packet =
                self.handler.lock().await.path_requests.generate(&destination, Some(tag), Some(ext));
            return Some((destination, on_iface, packet));
        }
    }
}
