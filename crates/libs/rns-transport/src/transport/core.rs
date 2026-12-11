use super::announce_emit::{
    real_announce_grind, AnnounceEmitter, AnnounceGrind, ANNOUNCE_GRIND_PERMIT_WAIT,
};
use super::jobs::manage_transport;
use super::*;

const TRANSPORT_EVENT_CHANNEL_CAPACITY: usize = 1024;

impl Transport {
    pub fn new(config: TransportConfig) -> Self {
        Self::with_announce_grind(config, real_announce_grind())
    }

    /// A transport whose announce stamps come from `grind`; tests inject one here.
    pub(super) fn with_announce_grind(config: TransportConfig, grind: AnnounceGrind) -> Self {
        Self::with_announce_grind_and_permit_wait(config, grind, ANNOUNCE_GRIND_PERMIT_WAIT)
    }

    /// A transport whose announce stamps come from `grind` and whose grinds wait at most
    /// `grind_permit_wait` for the one grind permit.
    pub(super) fn with_announce_grind_and_permit_wait(
        config: TransportConfig,
        grind: AnnounceGrind,
        grind_permit_wait: Duration,
    ) -> Self {
        let (announce_tx, _) = tokio::sync::broadcast::channel(TRANSPORT_EVENT_CHANNEL_CAPACITY);
        let (link_in_event_tx, _) =
            tokio::sync::broadcast::channel(TRANSPORT_EVENT_CHANNEL_CAPACITY);
        let (link_out_event_tx, _) =
            tokio::sync::broadcast::channel(TRANSPORT_EVENT_CHANNEL_CAPACITY);
        let (received_data_tx, _) =
            tokio::sync::broadcast::channel(TRANSPORT_EVENT_CHANNEL_CAPACITY);
        let (iface_messages_tx, _) =
            tokio::sync::broadcast::channel(TRANSPORT_EVENT_CHANNEL_CAPACITY);
        let (resource_events_tx, _) =
            tokio::sync::broadcast::channel(TRANSPORT_EVENT_CHANNEL_CAPACITY);
        let (interface_events_tx, _) =
            tokio::sync::broadcast::channel(TRANSPORT_EVENT_CHANNEL_CAPACITY);
        let (request_dispatch_tx, request_dispatch_rx) =
            tokio::sync::mpsc::channel(REQUEST_DISPATCH_CAPACITY);

        let mut iface_manager = InterfaceManager::new(128);
        iface_manager.set_interface_events(interface_events_tx.clone());

        let rx_receiver = iface_manager.receiver();

        let iface_manager = Arc::new(Mutex::new(iface_manager));

        let announce_cache_capacity = config.announce_cache_capacity;
        let announce_retry_limit = config.announce_retry_limit;
        let announce_queue_len = config.announce_queue_len;
        let announce_cap = config.announce_cap;
        let path_request_timeout_secs = config.path_request_timeout_secs;
        let link_proof_timeout_secs = config.link_proof_timeout_secs;
        let link_idle_timeout_secs = config.link_idle_timeout_secs;
        let resource_retry_interval_secs = config.resource_retry_interval_secs;
        let resource_retry_limit = config.resource_retry_limit;
        let ratchet_store = config.ratchet_store_path.as_ref().map(|path| {
            let mut store = RatchetStore::new(path.clone());
            store.clean_expired(now_secs());
            store
        });

        let mut path_requests = PathRequests::new(
            config.name.as_str(),
            *config.identity.address_hash(),
            config.transport_enabled,
            announce_queue_len,
            announce_cap,
            path_request_timeout_secs,
        );
        let policy = config.stamp_policy();
        path_requests.set_required_stamp_cost(policy.enforces().then(|| policy.pr_cost()));

        let path_request_dest = create_path_request_destination().desc.address_hash;
        let tunnel_synthesize_dest = create_tunnel_synthesize_destination().desc.address_hash;
        let inbound_queues = Arc::new(InboundQueues::new(config.inbound_queue_limits));

        let cancel = CancellationToken::new();
        let name = config.name.clone();
        let stamp_policy = config.stamp_policy().clone();
        let storage_path = config.storage_path.clone();
        let handler = Arc::new(Mutex::new(TransportHandler {
            config,
            iface_manager: iface_manager.clone(),
            announce_table: AnnounceTable::new(announce_cache_capacity, announce_retry_limit),
            link_table: LinkTable::new(
                Duration::from_secs(link_proof_timeout_secs),
                Duration::from_secs(link_idle_timeout_secs),
            ),
            path_table: PathTable::new(),
            single_in_destinations: HashMap::new(),
            single_in_destination_app_data: HashMap::new(),
            single_out_destinations: HashMap::new(),
            remote_link_costs: HashMap::new(),
            blackholed_identities: HashMap::new(),
            announce_limits: AnnounceLimits::new(),
            packet_signal_cache: VecDeque::new(),
            invalid_announces: Default::default(),
            network_identity: None,
            discovery_enabled: false,
            out_links: HashMap::new(),
            in_links: HashMap::new(),
            packet_cache: Arc::new(Mutex::new(PacketCache::new())),
            inbound_queues,
            path_requests,
            pending_stamped_path_requests: Arc::default(),
            announce_tx,
            link_in_event_tx: link_in_event_tx.clone(),
            received_data_tx: received_data_tx.clone(),
            request_dispatch_tx,
            ratchet_store,
            resource_manager: ResourceManager::new_with_config(
                Duration::from_secs(resource_retry_interval_secs),
                resource_retry_limit,
            ),
            resource_response_packets: Vec::new(),
            resource_events_tx: resource_events_tx.clone(),
            fixed_dest_path_requests: path_request_dest,
            fixed_dest_tunnel_synthesize: tunnel_synthesize_dest,
            tunnel_table: TunnelTable::new(),
            unicast_udp_ifaces: HashMap::new(),
            multicast_peer_routings: HashMap::new(),
            cancel: cancel.clone(),
            receipt_handler: None,
            resource_accept_hook: None,
        }));
        let announce_emitter = Arc::new(AnnounceEmitter::new(
            handler.clone(),
            cancel.clone(),
            name.clone(),
            stamp_policy,
            grind,
            grind_permit_wait,
            storage_path,
        ));

        let manage_task = {
            let handler = handler.clone();
            tokio::spawn(manage_transport(
                handler,
                rx_receiver,
                iface_messages_tx.clone(),
                request_dispatch_rx,
            ))
        };
        fn spawn_link_data_forwarder(
            mut link_rx: broadcast::Receiver<LinkEventData>,
            received_data_tx: broadcast::Sender<ReceivedData>,
        ) {
            tokio::spawn(async move {
                loop {
                    match link_rx.recv().await {
                        Ok(event) => {
                            if let LinkEvent::Data(payload) = event.event {
                                log::trace!(
                                    "[tp-diag] received_data_forward link_id=/{}// peer=/{}// ctx={:02x} len={}",
                                    event.id,
                                    event.address_hash,
                                    payload.context() as u8,
                                    payload.len()
                                );
                                if received_data_tx
                                    .send(ReceivedData {
                                        destination: event.id,
                                        data: PacketDataBuffer::new_from_slice(payload.as_slice()),
                                        payload_mode: ReceivedPayloadMode::FullWire,
                                        ratchet_used: false,
                                        context: Some(payload.context()),
                                        request_id: payload.request_id(),
                                        hops: None,
                                        interface: None,
                                    })
                                    .is_err()
                                {
                                    log::trace!(
                                        "[tp-diag] received data has no active subscribers link_id=/{}//",
                                        event.id
                                    );
                                }
                            }
                        }
                        Err(broadcast::error::RecvError::Closed) => break,
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    }
                }
            });
        }
        {
            spawn_link_data_forwarder(link_in_event_tx.subscribe(), received_data_tx.clone());
            spawn_link_data_forwarder(link_out_event_tx.subscribe(), received_data_tx.clone());
        }

        Self {
            name,
            iface_manager,
            link_in_event_tx,
            link_out_event_tx,
            received_data_tx,
            iface_messages_tx,
            resource_events_tx,
            interface_events_tx,
            handler,
            cancel,
            manage_task: std::sync::Mutex::new(Some(manage_task)),
            shared_instance: std::sync::Mutex::new(None),
            shared_instance_tasks: Arc::new(std::sync::Mutex::new(tokio::task::JoinSet::new())),
            announce_emitter,
            link_grinds: Default::default(),
            discovery_worker: std::sync::Mutex::new(None),
        }
    }

    pub async fn outbound(&self, packet: &Packet) {
        let decision = {
            let handler = self.handler.lock().await;
            super::path::route_outbound_packet(
                &handler.path_table,
                packet,
                handler.config.connected_to_shared_instance,
            )
        };
        let packet = decision.packet;
        let maybe_iface = decision.next_iface;
        let destination = packet.destination;

        if let Some(iface) = maybe_iface {
            self.send_direct(iface, packet).await;
            log::trace!("Sent outbound packet to {}", iface);
        } else {
            let broadcast = self.handler.lock().await.config.broadcast;
            if broadcast {
                self.send_broadcast(packet, None).await;
            } else {
                log::trace!("tp({}): no route for outbound packet dst={}", self.name, destination);
            }
        }
    }

    pub fn iface_manager(&self) -> Arc<Mutex<InterfaceManager>> {
        self.iface_manager.clone()
    }

    pub async fn set_connected_to_shared_instance(&self, connected: bool) {
        self.handler.lock().await.config.set_connected_to_shared_instance(connected);
    }

    /// Spawn a multicast UDP interface with per-peer routing.
    ///
    /// Announces and path requests broadcast to the multicast group
    /// exactly as before. Point-to-point `Direct` tx for a peer
    /// discovered via this iface is delivered through the same host
    /// socket, unicast — the tx task resolves the virtual iface hash
    /// to a `SocketAddr` via the `PeerRouting` map this method
    /// registers with the transport handler.
    ///
    /// Callers (backend_lxmf.rs) should use this rather than spawning
    /// a `UdpInterface` with `is_multicast=true` directly; going
    /// through this helper ensures the transport handler knows about
    /// the routing map so `unicast_iface_for_source` can register
    /// peers into it.
    pub async fn add_multicast_udp_interface(
        &self,
        bind_addr: String,
        forward_addr: Option<String>,
    ) -> AddressHash {
        self.add_multicast_udp_interface_with_status(bind_addr, forward_addr).await.0
    }

    pub async fn add_multicast_udp_interface_with_status(
        &self,
        bind_addr: String,
        forward_addr: Option<String>,
    ) -> (AddressHash, crate::iface::udp::UdpRuntimeStatusHandle) {
        let (iface_hash, peer_routing, status) = {
            let mut mgr = self.iface_manager.lock().await;
            let (iface_hash, peer_routing, status) =
                crate::iface::udp::spawn_multicast_udp_with_status(
                    &mut mgr,
                    bind_addr,
                    forward_addr,
                );
            (iface_hash, peer_routing, status)
        };
        self.handler.lock().await.register_multicast_peer_routing(iface_hash, peer_routing);
        (iface_hash, status)
    }

    pub fn channel(&self, link_id: AddressHash) -> TransportChannel {
        TransportChannel { handler: self.handler.clone(), link_id }
    }

    pub fn iface_rx(&self) -> broadcast::Receiver<RxMessage> {
        self.iface_messages_tx.subscribe()
    }

    pub fn resource_events(&self) -> broadcast::Receiver<ResourceEvent> {
        self.resource_events_tx.subscribe()
    }

    pub async fn recv_announces(&self) -> broadcast::Receiver<AnnounceEvent> {
        self.handler.lock().await.announce_tx.subscribe()
    }

    #[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
    pub async fn send_packet(&self, packet: Packet) {
        let mut handler = self.handler.lock().await;
        handler.send_packet(packet).await;
    }

    #[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
    pub async fn send_packet_with_outcome(&self, packet: Packet) -> SendPacketOutcome {
        let mut handler = self.handler.lock().await;
        handler.send_packet_with_outcome(packet).await
    }

    #[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
    pub async fn send_packet_with_trace(&self, packet: Packet) -> SendPacketTrace {
        let mut handler = self.handler.lock().await;
        handler.send_packet_with_trace(packet).await
    }

    /// Sends a packet and exposes its final hash before interface handoff.
    ///
    /// The observer runs after transport preparation, including encryption,
    /// and before dispatch. Applications can register the hash against their
    /// own message identifier here, then match it with
    /// [`DeliveryReceipt::packet_hash`]. If dispatch later fails, callers
    /// should remove the mapping after inspecting the returned trace.
    /// The observer must return promptly and must not synchronously re-enter
    /// this transport instance.
    #[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
    pub async fn send_packet_observed_with_trace(
        &self,
        packet: Packet,
        observe_packet_hash: impl FnOnce(Hash),
    ) -> SendPacketTrace {
        let mut handler = self.handler.lock().await;
        handler.send_packet_observed_with_trace(packet, observe_packet_hash).await
    }

    #[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
    pub async fn send_packet_broadcast_with_trace(&self, packet: Packet) -> SendPacketTrace {
        let mut handler = self.handler.lock().await;
        handler.send_packet_broadcast_with_trace(packet).await
    }

    /// Broadcasts a packet the caller has already prepared (encrypted and hashed) on every
    /// interface, bypassing the transport's send bookkeeping entirely. Nothing sent this way
    /// is recorded, whatever its destination type: no packet-cache entry for the receipt
    /// guard, no link bookkeeping, so the transport's own proof, request and duplicate
    /// tracking never applies to it. It exists for prepared packets whose proofs the caller
    /// matches on its own, by the hash in the returned trace. Use `send_packet*` or the
    /// link send APIs when the transport should track the packet.
    #[allow(clippy::await_holding_invalid_type)] // TASK-026: iface_manager guard spans the broadcast send; no handler guard is taken, see TransportHandler lock discipline
    pub async fn send_prepared_packet_broadcast_with_trace(
        &self,
        packet: Packet,
    ) -> SendPacketTrace {
        let packet_hash = packet.hash();
        let dispatch = self
            .iface_manager
            .lock()
            .await
            .send_with_announce_policy(
                crate::iface::TxMessage {
                    tx_type: crate::iface::TxMessageType::Broadcast(None),
                    packet,
                },
                None,
            )
            .await;
        let outcome = if dispatch.sent_ifaces > 0 || dispatch.queued_ifaces > 0 {
            SendPacketOutcome::SentBroadcast
        } else {
            SendPacketOutcome::DroppedNoRoute
        };
        SendPacketTrace::with_packet_hash(outcome, packet_hash, None, true, dispatch)
    }

    /// Builds and sends an announce for `destination`, returning the failure instead of
    /// logging it. `Ok(())` means the announce was handed to the transport, possibly
    /// deferred, not that an interface accepted it.
    ///
    /// When the transport's [`StampPolicy::emits`], the destination's stamping is turned on
    /// and its target value raised to the policy's, and an announce without a stamp waits
    /// for the transport to grind one, off the async workers and one grind at a time.
    /// One grind runs at a time across all destinations, in no guaranteed order, so a
    /// first announce can wait behind the grinds of other destinations, each about 2^25
    /// hashes at the default value on the policy's worker threads. With a
    /// [`TransportConfig::set_storage_path`] root, a ground stamp is written to
    /// `<root>/stamps/<hex>.dstamp` and loaded from there before the next grind; without
    /// one, stamps stay in memory and every start grinds again.
    /// A grind waits at most 300 s for its turn; when the grinds ahead of it take longer,
    /// it is not started and the waiting announce fails.
    /// Dropping the future does not cancel the announce, which is still sent, nor a
    /// pending grind, whose stamp is still set on the destination.
    /// The destination need not be registered.
    /// Raising the target value drops a stamp the caller set below the policy's value, and
    /// a new one is ground; at the default policy value of 25, the floor, nothing is
    /// dropped. Of several announces waiting on one grind only the latest is sent, and the
    /// others return `Ok(())`. A grind that ends without a stamp is not retried: the
    /// waiting announce fails, and the next announce starts a new grind. Under a policy
    /// that does not emit nothing is ground.
    ///
    /// An announce built in the same second as the destination's last announce or path
    /// response is deferred by 2.5 s and returns `Ok(())`; a deferred announce that later
    /// fails is logged (`RNS/Destination.py:299-311`).
    ///
    /// # Errors
    ///
    /// [`RnsError::AnnounceThrottled`] while an announce of the destination is already
    /// deferred; [`RnsError::StampUnavailable`] when the grind ended without a stamp or
    /// never got its turn, the transport stopped before the announce's result arrived,
    /// or the destination stamps without a stamp under a policy that does not emit;
    /// [`RnsError::AnnounceTooLarge`] when the packet would not fit.
    /// A stop that lands after the announce was handed over may leave it sent. An
    /// announce issued after the stop is refused with nothing spawned or sent.
    #[deny(clippy::await_holding_invalid_type)]
    pub async fn try_send_announce(
        &self,
        destination: &Arc<Mutex<SingleInputDestination>>,
        app_data: Option<&[u8]>,
    ) -> Result<(), RnsError> {
        self.announce_emitter.announce(destination, app_data).await
    }

    /// Sets the app data the destination's path responses and shared-instance
    /// re-announces carry, or clears it with `None`. It is stored as given, as Python's
    /// `Destination.set_default_app_data` does (`RNS/Destination.py:794-802`): the
    /// announce size budget depends on the ratchet and stamp state when the announce is
    /// built, so it is checked then. App data past it fails that build with
    /// [`RnsError::AnnounceTooLarge`]; a local path response that fails is not sent and
    /// is logged at warn.
    pub async fn set_destination_announce_app_data(
        &self,
        destination: &Arc<Mutex<SingleInputDestination>>,
        app_data: Option<Vec<u8>>,
    ) {
        let address_hash = destination.lock().await.desc.address_hash;
        let mut handler = self.handler.lock().await;
        if let Some(app_data) = app_data {
            handler.single_in_destination_app_data.insert(address_hash, app_data);
        } else {
            handler.single_in_destination_app_data.remove(&address_hash);
        }
    }

    /// Test seam: runs only the receipt-validation half of inbound processing
    /// on `packet` and invokes the registered receipt handler for a valid
    /// proof. It bypasses dedup, routing and link handling, so it is not a
    /// substitute for delivering a packet through an interface. Part of the
    /// public API; narrowing it would be a breaking change.
    #[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
    pub async fn handle_inbound_for_test(&self, packet: Packet) {
        let (receipt, receipt_handler) = {
            let handler = self.handler.lock().await;
            let receipt = match super::wire_receipt::validated_receipt_hash(&packet, &handler).await
            {
                Ok(receipt_hash) => {
                    receipt_hash.map(|hash| DeliveryReceipt::for_proof(hash, &packet))
                }
                Err(err) => {
                    log::warn!("[transport] failed to validate inbound test receipt: {err:?}");
                    None
                }
            };
            let receipt_handler = handler.receipt_handler.clone();
            (receipt, receipt_handler)
        };

        if let (Some(receipt), Some(handler)) = (receipt, receipt_handler) {
            handler.on_receipt(&receipt);
        }
    }

    #[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
    pub async fn send_broadcast(&self, packet: Packet, from_iface: Option<AddressHash>) {
        self.handler
            .lock()
            .await
            .send(TxMessage { tx_type: TxMessageType::Broadcast(from_iface), packet })
            .await;
    }

    pub async fn send_direct(&self, addr: AddressHash, packet: Packet) {
        super::request_dispatch::send_on_iface(&self.handler, addr, packet).await;
    }

    pub async fn synthesize_tunnel_on_interface(&self, iface: AddressHash) -> bool {
        super::links::synthesize_tunnel_on_iface(&self.handler, iface).await
    }
}

include!("core_parts/stop_interface.rs");
include!("core_parts/interface_events.rs");
include!("core_parts/announce_send.rs");
