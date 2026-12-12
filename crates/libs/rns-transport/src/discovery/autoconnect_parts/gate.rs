use crate::discovery::{
    is_invalid_ip_address, is_ip_address, is_onion_address, DiscoveredInterface,
};
use std::collections::HashSet;
use std::net::IpAddr;

/// Most interfaces auto-connected unless caps are disabled
/// (`Reticulum.__autoconnect_cap`, `RNS/Reticulum.py:295`).
pub(crate) const AUTOCONNECT_CAP: usize = 12;
/// Above this many a warning is logged (`Reticulum.__autoconnect_warn`,
/// `RNS/Reticulum.py:294`).
pub(crate) const AUTOCONNECT_WARN: usize = 6;

/// Why `info`'s endpoint is never dialled: a Yggdrasil address, an onion address, or one
/// of the IP addresses Python treats as invalid (`RNS/Discovery.py:838-848`, helpers
/// `:1000-1011`). `None` when it may be dialled.
pub(crate) fn endpoint_rejection(info: &DiscoveredInterface) -> Option<&'static str> {
    let endpoint = info.reachable_on.as_deref()?;
    if is_ygg_ipv6(endpoint) {
        Some("a Yggdrasil address")
    } else if is_onion_address(endpoint) {
        Some("an onion address")
    } else if is_ip_address(endpoint) && is_invalid_ip_address(endpoint) {
        Some("an invalid IP address")
    } else {
        None
    }
}

/// Whether `endpoint` is an IPv6 address in `200::/7` (`RNS/Discovery.py:1000-1002`).
fn is_ygg_ipv6(endpoint: &str) -> bool {
    matches!(
        endpoint.parse::<IpAddr>(),
        Ok(IpAddr::V6(address)) if address.segments()[0] & 0xfe00 == 0x0200
    )
}

/// `base`, or the first of `base (2)`, `base (3)`, ... not in `taken`
/// (`RNS/Discovery.py:783-791`).
pub(crate) fn unique_name(base: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(base) {
        return base.to_string();
    }
    let mut n = 2;
    loop {
        let name = format!("{base} ({n})");
        if !taken.contains(&name) {
            return name;
        }
        n += 1;
    }
}

/// The auto-connect maximum in force: `requested`, capped at [`AUTOCONNECT_CAP`] with a
/// warning and warned about above [`AUTOCONNECT_WARN`] unless caps are disabled
/// (`RNS/Reticulum.py:747-768`).
pub(crate) fn effective_maximum(name: &str, requested: usize, caps_disabled: bool) -> usize {
    if caps_disabled {
        return requested;
    }
    let maximum = requested.min(AUTOCONNECT_CAP);
    if maximum < requested {
        log::warn!("tp({name}): auto-connect interface target of {requested} capped to {maximum}");
    }
    if maximum > AUTOCONNECT_WARN {
        log::warn!(
            "tp({name}): more than {AUTOCONNECT_WARN} auto-connect interfaces configured; 2 to 3 \
             suffice for a home or office node"
        );
    }
    maximum
}
