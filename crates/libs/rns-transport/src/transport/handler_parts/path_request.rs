impl TransportHandler {
    #[allow(clippy::await_holding_invalid_type)] // TASK-026: iface_manager guard spans the send under the caller's handler guard, see TransportHandler lock discipline
    pub(super) async fn send_recursive_path_request_with_modes(
        &self,
        message: TxMessage,
        allowed_modes: Option<&[InterfaceMode]>,
    ) -> TxDispatchTrace {
        let packet = message.packet.clone();
        // Unguarded on purpose: receipt guard, see filter_duplicate_packet / PacketCache::update.
        self.packet_cache.lock().await.update(&packet);
        let dispatch = self
            .iface_manager
            .lock()
            .await
            .send_recursive_path_request_with_modes(message, allowed_modes)
            .await;
        if dispatch.sent_ifaces > 0 {
            self.note_link_packet_sent(&packet).await;
        }
        dispatch
    }

    /// Broadcasts a generated path request for `destination`, on `on_iface` alone when
    /// given, and records it once an interface took it.
    pub(super) async fn dispatch_path_request(
        &mut self,
        destination: &AddressHash,
        on_iface: Option<AddressHash>,
        packet: Packet,
    ) {
        let trace = self
            .send_recursive_path_request_with_modes(
                TxMessage { tx_type: TxMessageType::Broadcast(on_iface), packet },
                None,
            )
            .await;
        if trace.sent_ifaces > 0 || trace.queued_ifaces > 0 {
            self.path_requests.record_outgoing_request(destination);
        }
    }
}
