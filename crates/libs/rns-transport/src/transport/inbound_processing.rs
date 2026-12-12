use super::announce::{
    admit_announce_before_queue, handle_announce, handle_ingress_limited_announce,
};
use super::jobs::apply_receive_hop_increment;
use super::path::{handle_fixed_destinations, handle_link_request};
use super::wire::{handle_data, handle_proof};
use super::*;

mod ifac_admission;
use ifac_admission::violates_ifac_policy;
mod traffic_class;
use traffic_class::inbound_traffic_class;

pub(super) async fn filter_duplicate_packet(
    packet_cache: Arc<Mutex<PacketCache>>,
    in_link: Option<Arc<Mutex<Link>>>,
    node_name: &str,
    packet: &Packet,
    skip_duplicate_filter: bool,
    transport_identity: AddressHash,
) -> (bool, bool) {
    // An attached client leaves duplicate filtering of what the shared
    // instance delivers to the owner: Python's packet_filter accepts every
    // packet in this mode and add_packet_hash skips the hashlist
    // (RNS/Transport.py:1618-1627), so the filter neither reads nor writes
    // the cache for such a packet and there is nothing to roll back later.
    // Python decides this before the receiving interface is attached to the
    // packet (RNS/Transport.py:1795-1799), but a Python client brings up no
    // other interface while attached (RNS/Reticulum.py:745), so its
    // process-wide skip and a skip for the shared-instance interface alone
    // are the same rule. This transport keeps its own interfaces running
    // while attached, so the caller decides per arriving interface. The
    // cache's other halves are still written: the source notes handle_data
    // leaves for received Data packets, Python's reverse_table, share the
    // cache with this filter and so count as seen once the transport
    // detaches, a deliberate simplification over Python's separate
    // packet_hashlist. The outbound hashes send records stay unguarded by
    // design. They are the receipt guard, the role Python's separate
    // receipts list plays (RNS/Transport.py:174), so a proof for a packet of
    // our own still finds it.
    if skip_duplicate_filter {
        return (true, false);
    }
    // The pinned Python packet_filter bypasses hash deduplication for these
    // contexts before applying packet-type or destination-specific filtering.
    let mut allow_duplicate = matches!(
        packet.context,
        PacketContext::KeepAlive
            | PacketContext::ResourceRequest
            | PacketContext::ResourceProof
            | PacketContext::Resource
            | PacketContext::CacheRequest
            | PacketContext::Channel
    );
    if packet.header.packet_type != PacketType::Announce
        && matches!(packet.header.destination_type, DestinationType::Plain | DestinationType::Group)
        && packet.transport.is_some_and(|transport| transport != transport_identity)
    {
        // Python rejects packets addressed to another transport before its
        // Plain/Group duplicate-cache bypass.
        return (false, false);
    }
    if packet.header.packet_type != PacketType::Announce
        && matches!(packet.header.destination_type, DestinationType::Plain | DestinationType::Group)
    {
        // Python's packet_filter accepts local-hop Plain/Group packets before
        // consulting its packet-hash generations. The ingress path has already
        // rejected transported (>1 hop) packets and invalid announces.
        allow_duplicate = true;
    }
    match packet.header.packet_type {
        PacketType::Announce => return (true, false),
        PacketType::LinkRequest => {}
        PacketType::Data => {
            allow_duplicate |=
                matches!(packet.context, PacketContext::LinkClose | PacketContext::Channel);
        }
        PacketType::Proof => {
            if packet.context == PacketContext::LinkRequestProof {
                if let Some(link) = in_link {
                    if link.lock().await.status().not_yet_active() {
                        allow_duplicate = true;
                    }
                }
            }
        }
    }

    let is_new = packet_cache.lock().await.update(packet);
    if !is_new
        && packet.header.destination_type == DestinationType::Link
        && matches!(
            packet.context,
            PacketContext::Resource
                | PacketContext::ResourceAdvrtisement
                | PacketContext::ResourceRequest
                | PacketContext::ResourceHashUpdate
                | PacketContext::ResourceProof
        )
    {
        log::debug!(
            "[resource-diag] duplicate_drop_candidate node={} link={} ctx={:02x}",
            node_name,
            packet.destination,
            packet.context as u8
        );
    }
    (is_new || allow_duplicate, is_new)
}

pub(super) async fn preprocess_inbound_message(
    handler_arc: &Arc<Mutex<TransportHandler>>,
    iface_messages_tx: &broadcast::Sender<RxMessage>,
    mut message: RxMessage,
) -> Option<(InboundTrafficClass, QueuedInbound)> {
    if iface_messages_tx.send(message.clone()).is_err() {
        log::trace!(
            "[tp-diag] interface message has no active subscribers iface={}",
            message.address
        );
    }

    let received_hops = message.packet.header.hops;
    let (
        configured_hops_delta,
        connected_to_shared_instance,
        iface_manager,
        path_request,
        packet_cache,
        in_link,
        node_name,
        transport_identity,
    ) = {
        let handler = handler_arc.lock().await;
        (
            handler.local_hops_delta_for_packet(&message.packet),
            handler.config.connected_to_shared_instance,
            handler.iface_manager.clone(),
            handler.fixed_dest_path_requests,
            handler.packet_cache.clone(),
            handler.in_links.get(&message.packet.destination).cloned(),
            handler.config.name.clone(),
            *handler.config.identity.address_hash(),
        )
    };
    if violates_ifac_policy(
        &iface_manager,
        message.address,
        message.packet.header.ifac_flag,
        message.packet.ifac.is_some(),
    )
    .await
    {
        return None;
    }
    if let Some(delta) = configured_hops_delta {
        if !iface_manager.lock().await.is_shared_instance(&message.address) {
            message.packet.header.hops = message.packet.header.hops.saturating_add(delta);
        }
    }
    // Match Reticulum's local/shared-instance hop accounting. A packet received
    // through a local client is already at the shared-instance boundary, so the
    // receive-side increment must be removed before path classification. When
    // this process is itself attached to a shared instance and has no local
    // child interfaces, the attached interface carries the same meaning.
    // The duplicate filter is skipped for packets the shared instance
    // delivers; with no interface flagged, which happens when the posture
    // was set by hand and when `Transport::stop_interface` took the attached
    // interface (the posture and slot stay set, the flag goes with the
    // interface), every interface is treated as the shared-instance one, as
    // Python does.
    let (remove_shared_instance_hop, skip_duplicate_filter) = {
        let manager = iface_manager.lock().await;
        let from_shared_instance = manager.is_shared_instance(&message.address);
        let remove_hop = if manager.local_client_interfaces().is_empty() {
            connected_to_shared_instance && from_shared_instance
        } else {
            manager.is_local_client_interface(&message.address)
        };
        let skip_filter = connected_to_shared_instance
            && (from_shared_instance || !manager.has_shared_instance_interface());
        (remove_hop, skip_filter)
    };
    apply_receive_hop_increment(&mut message.packet);
    if remove_shared_instance_hop {
        message.packet.header.hops = message.packet.header.hops.saturating_sub(1);
    }
    let wire_len = message.packet.serialized_len().unwrap_or_else(|_| message.packet.data.len());
    let is_path_request = message.packet.destination == path_request;
    iface_manager.lock().await.record_inbound_traffic(
        message.address,
        message.packet.header.packet_type,
        is_path_request,
        wire_len,
    );

    if usize::from(message.packet.header.hops) > PATHFINDER_M {
        iface_manager
            .lock()
            .await
            .record_protocol_violation(message.address, "hop count exceeds PATHFINDER_M");
        log::warn!(
            "dropping packet over hop limit iface={} hops={} hash={}",
            message.address,
            message.packet.header.hops,
            message.packet.hash()
        );
        return None;
    }

    let destination_type = message.packet.header.destination_type;
    if message.packet.header.packet_type == PacketType::Announce
        && destination_type != DestinationType::Single
    {
        iface_manager
            .lock()
            .await
            .record_protocol_violation(message.address, "announce destination is not Single");
        log::warn!(
            "dropping announce with invalid destination type iface={} type={destination_type:?} hash={}",
            message.address,
            message.packet.hash()
        );
        return None;
    }

    // Reject transported Plain/Group packets before path-request decoding and admission. Path
    // requests use a Plain destination, and admitting an invalid transported request would leave
    // duplicate-cache and in-flight discovery state behind until its timeout.
    if matches!(destination_type, DestinationType::Plain | DestinationType::Group)
        && received_hops > 1
    {
        iface_manager.lock().await.record_protocol_violation(
            message.address,
            "Plain or Group packet was transported beyond one hop",
        );
        log::warn!(
            "dropping transported {destination_type:?} packet iface={} hops={} hash={}",
            message.address,
            received_hops,
            message.packet.hash()
        );
        return None;
    }

    let mut decoded_path_request = None;
    let mut traffic_class = inbound_traffic_class(&message, path_request);
    if is_path_request {
        let data_len = message.packet.data.len();
        if data_len <= crate::hash::ADDRESS_HASH_SIZE {
            iface_manager
                .lock()
                .await
                .record_protocol_violation(message.address, "tagless path request");
            return None;
        }
        // Dropped before the duplicate cache sees the tag, as Python drops them
        // (`RNS/Transport.py:2175`, `:2186-2187`).
        let size_violation = if data_len > crate::stamp::PATH_REQUEST_STAMPED_LENGTH {
            Some("excessive path request size")
        } else if crate::stamp::PathRequestStampExt::split_request(message.packet.data.as_slice())
            .is_none()
        {
            Some("invalid path request size")
        } else {
            None
        };
        if let Some(violation) = size_violation {
            iface_manager.lock().await.record_protocol_violation(message.address, violation);
            return None;
        }
        let request = {
            let mut handler = handler_arc.lock().await;
            handler.path_requests.decode(message.packet.data.as_slice(), message.address)
        }?;
        let discovery_candidate = {
            let mode = iface_manager.lock().await.mode(&message.address);
            let handler = handler_arc.lock().await;
            handler.config.transport_enabled
                && !handler.single_in_destinations.contains_key(&request.destination)
                && handler.path_table.get(&request.destination).is_none()
                && mode.is_some_and(|mode| {
                    mode.discovers_unknown_paths() || mode == crate::iface::InterfaceMode::Boundary
                })
        };
        if discovery_candidate
            && !handler_arc
                .lock()
                .await
                .path_requests
                .register_discovery_before_queue(&request.destination, message.address)
        {
            return None;
        }
        if iface_manager.lock().await.should_ingress_limit_path_request(message.address) {
            traffic_class = InboundTrafficClass::IngressLimited;
        }
        decoded_path_request = Some(request);
    }
    if message.packet.header.packet_type == PacketType::Announce
        && !admit_announce_before_queue(
            &message.packet,
            handler_arc,
            message.address,
            message.source,
        )
        .await
    {
        return None;
    }

    // Path requests use their own exact (destination, tag) replay key, independent of requester
    // and ingress interface. Bypass the global packet hash cache so the path-request handler can
    // apply that RNS 1.5 replay rule before deciding whether to batch or forward the request.
    let (accepted, packet_cache_inserted) = if is_path_request {
        (true, false)
    } else {
        filter_duplicate_packet(
            packet_cache,
            in_link,
            &node_name,
            &message.packet,
            skip_duplicate_filter,
            transport_identity,
        )
        .await
    };
    if !accepted {
        iface_manager.lock().await.record_packet_filter_hit(message.address);
        log::debug!(
            "dropping duplicate packet: dst={}, ctx={:?}, type={:?}",
            message.packet.destination,
            message.packet.context,
            message.packet.header.packet_type
        );
        return None;
    }

    Some((
        traffic_class,
        QueuedInbound {
            message,
            ingress_limited: false,
            packet_cache_inserted,
            path_request: decoded_path_request,
        },
    ))
}

pub(super) async fn rollback_rejected_inbound(
    handler_arc: &Arc<Mutex<TransportHandler>>,
    queued: &QueuedInbound,
) {
    if let Some(request) = queued.path_request.as_ref() {
        handler_arc.lock().await.path_requests.rollback_admission(request, queued.message.address);
    }
    if queued.packet_cache_inserted {
        let packet_cache = handler_arc.lock().await.packet_cache.clone();
        packet_cache.lock().await.remove(&queued.message.packet.hash());
    }
}

#[allow(clippy::await_holding_invalid_type)] // TASK-026: handler guard spans the job by design, see TransportHandler lock discipline
pub(super) async fn process_inbound_message(
    handler_arc: Arc<Mutex<TransportHandler>>,
    queued: QueuedInbound,
) {
    let message = queued.message;
    let path_request = queued.path_request;
    let packet = message.packet;
    let mut handler = handler_arc.lock().await;

    if PACKET_TRACE {
        log::debug!("<< rx({}) = {} {}", message.address, packet, packet.hash());
    }
    log::info!(
        "[tp-diag] inbound_packet node={} iface={} src={:?} dst={} type={:?} dest_type={:?} propagation={:?} ctx={:?} len={} hash={}",
        handler.config.name,
        message.address,
        message.source,
        packet.destination,
        packet.header.packet_type,
        packet.header.destination_type,
        packet.header.propagation_type,
        packet.context,
        packet.data.len(),
        packet.hash()
    );

    if handle_fixed_destinations(&packet, &mut handler, message.address, path_request).await {
        return;
    }
    match packet.header.packet_type {
        PacketType::Announce => {
            if queued.ingress_limited {
                handle_ingress_limited_announce(&packet, handler, message.address, message.source)
                    .await
            } else {
                handle_announce(&packet, handler, message.address, message.source).await
            }
        }
        PacketType::LinkRequest => {
            let route_iface =
                handler.ingress_route_iface(&packet, message.address, message.source).await;
            handle_link_request(&packet, route_iface, handler).await
        }
        PacketType::Proof => {
            let route_iface =
                handler.ingress_route_iface(&packet, message.address, message.source).await;
            drop(handler);
            handle_proof(packet, handler_arc, route_iface).await;
        }
        PacketType::Data => {
            let route_iface =
                handler.ingress_route_iface(&packet, message.address, message.source).await;
            handle_data(&packet, route_iface, handler).await
        }
    }
}

#[cfg(test)]
#[path = "inbound_processing_tests.rs"]
mod tests;
