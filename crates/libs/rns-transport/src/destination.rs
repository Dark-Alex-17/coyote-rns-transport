pub mod link;

pub mod link_map;

include!("destination_parts/module_prelude.rs");

#[path = "destination/primitives.rs"]
mod primitives;

#[path = "destination/ratchet.rs"]
mod ratchet;

#[path = "destination/request/mod.rs"]
pub mod request;

#[cfg(test)]
#[path = "destination/tests.rs"]
mod tests;

include!("destination_parts/module_core.rs");

include!("destination_parts/announce_stamp.rs");

include!("destination_parts/announce_emit.rs");

#[cfg(test)]
#[path = "destination_parts/announce_emit_tests.rs"]
mod announce_emit_tests;

include!("destination_parts/destination.rs");
