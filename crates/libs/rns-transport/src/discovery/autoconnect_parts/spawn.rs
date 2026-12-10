use crate::discovery::lifecycle::AutoconnectPlan;
use crate::discovery::normalized_ifac;
use crate::error::RnsError;
use crate::hash::AddressHash;
use crate::iface::tcp_client::{TcpClient, TcpSocketTuning};
use crate::iface::{IfaceRole, InterfaceManager, InterfaceMode, InterfaceSharedConfig};
use std::net::Ipv6Addr;

/// Spawns the backbone client `plan` describes under `display_name`, with the IFAC the
/// record published, if any (`RNS/Discovery.py:850-900`). Python drives a
/// `BackboneClientInterface` where it can (`:852`, `:873-884`); this is the `TcpClient`
/// with the backbone tuning reticulumd gives a configured `backbone_client`. Synchronous, so the
/// caller holds one manager guard for the whole registration. IFAC material the
/// interface refuses stops it again and is returned as the error.
pub(super) fn spawn_client(
    manager: &mut InterfaceManager,
    plan: &AutoconnectPlan,
    display_name: String,
) -> Result<AddressHash, RnsError> {
    let host = &plan.target_host;
    let endpoint = if host.parse::<Ipv6Addr>().is_ok() {
        format!("[{host}]:{}", plan.target_port)
    } else {
        format!("{host}:{}", plan.target_port)
    };
    let client = TcpClient::new(endpoint)
        .with_socket_tuning(TcpSocketTuning::backbone())
        .with_backbone_liveness();
    let address = manager.spawn_as_with_mode(
        client,
        TcpClient::spawn,
        IfaceRole::Unicast,
        InterfaceMode::default(),
    );
    manager.set_display_name(address, Some(display_name));
    let network_name = normalized_ifac(plan.ifac_netname.as_deref());
    let passphrase = normalized_ifac(plan.ifac_netkey.as_deref());
    if network_name.is_some() || passphrase.is_some() {
        let config = InterfaceSharedConfig { network_name, passphrase, ..Default::default() };
        if let Err(error) = manager.try_set_shared_config(address, config) {
            manager.stop_interface(address);
            return Err(error);
        }
    }
    Ok(address)
}
