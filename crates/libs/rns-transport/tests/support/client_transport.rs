//! A non-broadcasting transport under a fresh identity; shared by the integration tests
//! that attach a stream client to one.

use rns_transport::identity::PrivateIdentity;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::{Transport, TransportConfig};

pub fn client_transport(name: &str) -> Transport {
    let mut config = TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(StampPolicy::disabled());
    Transport::new(config)
}
