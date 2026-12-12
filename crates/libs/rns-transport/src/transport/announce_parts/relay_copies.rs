use super::*;
use crate::packet::{Header, HeaderType, PropagationType};

/// A transported (HEADER_2) copy of an accepted announce, stamped with this
/// transport's identity as the relaying transport.
fn transported_copy(packet: &Packet, transport_id: AddressHash, context: PacketContext) -> Packet {
    Packet {
        header: Header {
            ifac_flag: packet.header.ifac_flag,
            header_type: HeaderType::Type2,
            context_flag: packet.header.context_flag,
            propagation_type: PropagationType::Transport,
            destination_type: packet.header.destination_type,
            packet_type: packet.header.packet_type,
            hops: packet.header.hops,
        },
        ifac: None,
        destination: packet.destination,
        transport: Some(transport_id),
        context,
        data: packet.data.clone(),
    }
}

/// Python Reticulum fans accepted announces out to every attached local client
/// immediately. Use direct child targets rather than a broadcast so the announce
/// cannot accidentally transit the network, and never echo it back to the child
/// that supplied the announce.
pub(in crate::transport) async fn fan_out_to_local_clients(
    handler: &mut MutexGuard<'_, TransportHandler>,
    packet: &Packet,
    iface: AddressHash,
    local_client_interfaces: Vec<AddressHash>,
) {
    for local_client_iface in local_client_interfaces {
        if local_client_iface == iface {
            continue;
        }
        let local_announce =
            transported_copy(packet, *handler.config.identity.address_hash(), PacketContext::None);
        handler
            .send(TxMessage {
                tx_type: TxMessageType::Direct(local_client_iface),
                packet: local_announce,
            })
            .await;
    }
}

pub(in crate::transport) async fn answer_waiting_discovery_requesters(
    handler: &mut MutexGuard<'_, TransportHandler>,
    packet: &Packet,
    dest_hash: AddressHash,
) {
    let waiting_discovery_requesters = handler.path_requests.take_discovery_requesters(&dest_hash);
    for requesting_iface in waiting_discovery_requesters {
        log::debug!(
            "tp({}): answering waiting discovery path request for {} on {}",
            handler.config.name,
            dest_hash,
            requesting_iface
        );
        let response = transported_copy(
            packet,
            *handler.config.identity.address_hash(),
            PacketContext::PathResponse,
        );
        handler
            .send(TxMessage { tx_type: TxMessageType::Direct(requesting_iface), packet: response })
            .await;
    }
}
