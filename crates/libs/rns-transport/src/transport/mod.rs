use alloc::sync::Arc;
use announce_limits::AnnounceLimits;
use announce_table::AnnounceTable;
use link_table::LinkTable;
use packet_cache::PacketCache;
use path_requests::create_path_request_destination;
use path_requests::PathRequest;
use path_requests::PathRequestRoute;
use path_requests::PathRequests;
use path_requests::PendingStampedPathRequests;
use path_requests::TagBytes;
use path_table::PathTable;
use rand_core::OsRng;
use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;
use tokio::time;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tunnels::create_tunnel_synthesize_destination;
use tunnels::TunnelTable;

use tokio::sync::broadcast;
use tokio::sync::Mutex;
use tokio::sync::MutexGuard;
use x25519_dalek::PublicKey;

use crate::destination::link::Link;
use crate::destination::link::LinkEvent;
use crate::destination::link::LinkEventData;
use crate::destination::link::LinkHandleResult;
use crate::destination::link::LinkId;
use crate::destination::link::LinkStatus;
use crate::destination::request::{DispatchItem, REQUEST_DISPATCH_CAPACITY};
use crate::destination::DestinationAnnounce;
use crate::destination::DestinationDesc;
use crate::destination::DestinationHandleStatus;
use crate::destination::DestinationName;
use crate::destination::ProofStrategy;
use crate::destination::SingleInputDestination;
use crate::destination::SingleOutputDestination;

use crate::error::RnsError;
use crate::hash::{AddressHash, Hash, HASH_SIZE};
use crate::identity::{Identity, PrivateIdentity};

use crate::iface::AnnounceBroadcastPolicy;
use crate::iface::IfaceRole;
use crate::iface::IfaceSource;
use crate::iface::InterfaceManager;
use crate::iface::InterfaceRxReceiver;
use crate::iface::RxMessage;
use crate::iface::TxDispatchTrace;
use crate::iface::TxMessage;
use crate::iface::TxMessageType;

use crate::packet::DestinationType;
use crate::packet::Packet;
use crate::packet::PacketContext;
use crate::packet::PacketDataBuffer;
use crate::packet::PacketType;
use crate::ratchets::{encrypt_for_public_key, now_secs, RatchetStore};
use crate::resource::{build_resource_request_packet, ResourceEvent, ResourceManager};
use crate::stamp::StampPolicy;

mod announce_limits;
mod announce_table;
mod diag;
mod inbound_processing;
mod inbound_queues;
mod lifecycle;
mod link_table;
mod next_hop_metrics;
mod packet_cache;
mod packet_disk_cache;
mod path_requests;
mod path_table;
mod reticulum_announce_cache;
mod reticulum_path_store;
mod runtime_management;
mod tunnels;

pub use announce_limits::AnnounceRateTableEntry;
pub use inbound_queues::{
    InboundQueueLimits, InboundQueueSnapshot, InboundQueues, InboundTrafficClass,
    DEFAULT_ANNOUNCE_QUEUE_LENGTH, DEFAULT_DATA_QUEUE_LENGTH, DEFAULT_INGRESS_LIMITED_QUEUE_LENGTH,
    DEFAULT_PATH_REQUEST_QUEUE_LENGTH,
};
use next_hop_metrics::medium_path_timeout_for_bitrate;
pub use next_hop_metrics::NextHopMetrics;
pub use packet_disk_cache::{CachedPacket, ReticulumPacketDiskCache};

pub use reticulum_path_store::{
    RestoredReticulumPathIdentity, ReticulumPathTableRestoreReport,
    ReticulumPathTableRestoreSkipped,
};

// Transport-wide packet tracing remains off by default to keep runtime noise low.
const PACKET_TRACE: bool = false;
pub const PATHFINDER_M: usize = 128; // Max hops

const INTERVAL_LINKS_CHECK: Duration = Duration::from_secs(1);
const INTERVAL_INPUT_LINK_CLEANUP: Duration = Duration::from_secs(20);
const INTERVAL_IFACE_CLEANUP: Duration = Duration::from_secs(10);
const INTERVAL_ANNOUNCES_RETRANSMIT: Duration = Duration::from_secs(1);
const INTERVAL_KEEP_PACKET_CACHED: Duration = Duration::from_secs(180);
const INTERVAL_PACKET_CACHE_CLEANUP: Duration = Duration::from_secs(90);
const LOCAL_PATH_RESPONSE_COOLDOWN: Duration = Duration::from_millis(750);

/// How long an auto-spawned per-peer unicast UDP iface may sit idle
/// before `handle_cleanup` tears it down. Sized so typical peers'
/// announce cadences (default 300s) refresh it several times over.
const UNICAST_IFACE_IDLE_TIMEOUT: Duration = Duration::from_secs(1800);

// Other constants
const KEEP_ALIVE_REQUEST: u8 = 0xFF;
const KEEP_ALIVE_RESPONSE: u8 = 0xFE;

#[derive(Clone)]
pub struct ReceivedData {
    pub destination: AddressHash,
    pub data: PacketDataBuffer,
    pub payload_mode: ReceivedPayloadMode,
    pub ratchet_used: bool,
    pub context: Option<PacketContext>,
    pub request_id: Option<[u8; 16]>,
    pub hops: Option<u8>,
    pub interface: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivedPayloadMode {
    FullWire,
    DestinationStripped,
}

pub struct TransportConfig {
    name: String,
    identity: PrivateIdentity,
    broadcast: bool,
    transport_enabled: bool,
    connected_to_shared_instance: bool,
    local_hops_delta: u8,
    announce_cache_capacity: usize,
    announce_retry_limit: u8,
    announce_queue_len: usize,
    announce_cap: usize,
    path_request_timeout_secs: u64,
    link_proof_timeout_secs: u64,
    // Retains propagated LinkTable entries; direct-link watchdog timing stays RTT-driven in Link.
    link_idle_timeout_secs: u64,
    inbound_queue_limits: InboundQueueLimits,
    resource_retry_interval_secs: u64,
    resource_retry_limit: u8,
    ratchet_store_path: Option<PathBuf>,
    stamp_policy: StampPolicy,
    storage_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeliveryReceipt {
    /// Hash of the packet authenticated by the received proof.
    ///
    /// The field name is retained for API compatibility. Prefer
    /// [`DeliveryReceipt::packet_hash`] in new code.
    pub message_id: [u8; 32],
    link_id: Option<AddressHash>,
}

impl DeliveryReceipt {
    pub fn new(message_id: [u8; 32]) -> Self {
        Self { message_id, link_id: None }
    }

    /// The receipt for the validated proof packet `packet`; a proof addressed
    /// to a link records that link.
    pub(crate) fn for_proof(message_id: [u8; 32], packet: &Packet) -> Self {
        let link_id =
            (packet.header.destination_type == DestinationType::Link).then_some(packet.destination);
        Self { message_id, link_id }
    }

    pub fn packet_hash(&self) -> Hash {
        Hash::new(self.message_id)
    }

    /// The link the proved packet travelled on, for a proof addressed to a
    /// link; `None` for a destination proof (Python: `PacketReceipt.destination`,
    /// `RNS/Packet.py:422`). Handed out for every validly signed link proof,
    /// whether or not the link still remembers sending the packet;
    /// `LinkEvent::PacketProven` is the gated signal.
    pub fn link_id(&self) -> Option<AddressHash> {
        self.link_id
    }

    pub fn matches_packet_hash(&self, packet_hash: &Hash) -> bool {
        self.message_id == packet_hash.to_bytes()
    }
}

pub trait ReceiptHandler: Send + Sync {
    fn on_receipt(&self, receipt: &DeliveryReceipt);
}

#[derive(Clone)]
#[non_exhaustive]
pub struct AnnounceEvent {
    pub destination: Arc<Mutex<SingleOutputDestination>>,
    pub app_data: PacketDataBuffer,
    pub ratchet: Option<[u8; crate::destination::RATCHET_LENGTH]>,
    pub name_hash: [u8; crate::destination::NAME_HASH_LENGTH],
    pub hops: u8,
    pub interface: Vec<u8>,
    /// True when the announce answered a path request: the responder files
    /// it under `PacketContext::PathResponse` (`RNS/Destination.py:308`),
    /// and Python hands its announce handlers the same flag
    /// (`RNS/Transport.py:2524-2528`, `is_path_response`). False for an
    /// unsolicited announce. Python drops a path response before the
    /// handler unless it sets `receive_path_responses`
    /// (`RNS/Transport.py:2500-2504`); here every announce reaches
    /// [`Transport::recv_announces`] and carries the flag. The flag is
    /// asserted by the peer that sent the announce, not verified locally.
    pub is_path_response: bool,
    /// Emission time in whole seconds of the emitter's clock, decoded from
    /// bytes 5..10 of the random blob (`RNS/Transport.py:2217`,
    /// `RNS/Transport.py:3725-3726`). A transport relay replaying its stored
    /// announce as a path response keeps it; a destination answering a path
    /// request itself builds a fresh announce, so its own response is a
    /// fresh emission.
    pub emitted: u64,
    /// The 10-byte random blob the announce carried: 5 random bytes, then
    /// the 5-byte big-endian emission second (`RNS/Transport.py:2217`). One
    /// of the blobs the path table keeps for the destination;
    /// [`Transport::latest_announce_emitted`] reads the newest.
    pub random_blob: [u8; crate::destination::RAND_HASH_LENGTH],
}

/// Shared transport state behind one `tokio::sync::Mutex`. The guard spans
/// one job: an inbound packet, a timer tick or a `Transport::send_*` call.
///
/// # Lock discipline
///
/// Every transmit funnels through `TransportHandler::send`, which fixes the
/// lock order: handler, then `packet_cache`; handler, then `iface_manager`,
/// then the interface tx channel; handler, then a `Link`; handler, then a
/// destination. `handle_check_links` nests one level deeper, holding a
/// `Link` guard and then taking `iface_manager` for the next-hop MTU, so a
/// link is also taken before `iface_manager`. Two more nests exist. The
/// announce arm of `send` keeps the `iface_manager` guard while it calls
/// `note_link_packet_sent`, which locks the link the packet belongs to;
/// that is `iface_manager` before link, the reverse of
/// `handle_check_links`, and it is inert because an announce is never
/// addressed to a link; both nests also run under the handler guard, so
/// they cannot interleave. The `max_request_size` check in
/// `handle_link_resource_packet` (`resource_wire.rs`) locks the receiving
/// destination while holding the link guard, so a link is also taken before
/// a destination. The one rule that follows is to never take the handler
/// guard while holding a link, destination or `iface_manager` guard: `send`
/// re-locks the link of the packet it just wrote in `note_link_packet_sent`,
/// so a caller still holding that link deadlocks itself (`resource_wire.rs`
/// spells this out for the resource reject). Every fn that owns a handler
/// guard across an await carries the `clippy::await_holding_invalid_type`
/// allowance; the lint does not see helpers that borrow a `&mut MutexGuard`.
pub(crate) struct TransportHandler {
    config: TransportConfig,
    iface_manager: Arc<Mutex<InterfaceManager>>,
    announce_tx: broadcast::Sender<AnnounceEvent>,

    path_table: PathTable,
    announce_table: AnnounceTable,
    link_table: LinkTable,
    single_in_destinations: HashMap<AddressHash, Arc<Mutex<SingleInputDestination>>>,
    single_in_destination_app_data: HashMap<AddressHash, Vec<u8>>,
    single_out_destinations: HashMap<AddressHash, Arc<Mutex<SingleOutputDestination>>>,
    /// Announced link stamp costs, kept while the destination has a path or an output
    /// destination, so an announced one lasts until `deregister_destination` unless a
    /// later announce clears it.
    remote_link_costs: HashMap<AddressHash, f64>,
    blackholed_identities: HashMap<AddressHash, Option<f64>>,

    announce_limits: AnnounceLimits,
    packet_signal_cache: VecDeque<(Hash, PacketSignal)>,
    invalid_announces: announce::InvalidAnnounceCache,
    network_identity: Option<PrivateIdentity>,
    discovery_enabled: bool,

    out_links: HashMap<AddressHash, Arc<Mutex<Link>>>,
    in_links: HashMap<AddressHash, Arc<Mutex<Link>>>,

    packet_cache: Arc<Mutex<PacketCache>>,
    inbound_queues: Arc<InboundQueues<QueuedInbound>>,

    path_requests: PathRequests,
    pending_stamped_path_requests: Arc<PendingStampedPathRequests>,

    link_in_event_tx: broadcast::Sender<LinkEventData>,
    received_data_tx: broadcast::Sender<ReceivedData>,
    request_dispatch_tx: tokio::sync::mpsc::Sender<DispatchItem>,
    ratchet_store: Option<RatchetStore>,

    resource_manager: ResourceManager,
    resource_response_packets: Vec<Packet>,
    resource_events_tx: broadcast::Sender<ResourceEvent>,

    fixed_dest_path_requests: AddressHash,
    fixed_dest_tunnel_synthesize: AddressHash,
    tunnel_table: TunnelTable,

    /// Per-peer *virtual* unicast UDP ifaces pinned to a specific
    /// `SocketAddr` when an announce arrives over a multicast iface.
    /// Keyed by the peer's socket address; value is
    /// `(virtual_iface_hash, last_seen)`. Refreshed on every announce
    /// from that peer and GC'd by `handle_cleanup` after
    /// `UNICAST_IFACE_IDLE_TIMEOUT`.
    ///
    /// The virtual iface shares its tx channel with the host multicast
    /// iface; actual wire routing (unicast vs multicast) is resolved
    /// inside the host `UdpInterface` by looking the hash up in its
    /// `PeerRouting` map (see `multicast_peer_routings`).
    unicast_udp_ifaces: HashMap<std::net::SocketAddr, (AddressHash, Instant)>,

    /// One per registered multicast `UdpInterface`: the shared
    /// `PeerRouting` that iface's tx/rx tasks consult. Populated by
    /// `Transport::add_multicast_udp_interface`; consulted by
    /// `unicast_iface_for_source` to register discovered peers.
    multicast_peer_routings: HashMap<AddressHash, Arc<Mutex<crate::iface::udp::PeerRouting>>>,

    cancel: CancellationToken,
    receipt_handler: Option<Arc<dyn ReceiptHandler>>,
    resource_accept_hook: Option<ResourceAcceptHook>,
}

#[derive(Debug, Clone)]
struct QueuedInbound {
    message: RxMessage,
    ingress_limited: bool,
    packet_cache_inserted: bool,
    path_request: Option<PathRequest>,
}

include!("mod_parts/transport.rs");

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PacketSignal {
    pub rssi: Option<f64>,
    pub snr: Option<f64>,
    pub q: Option<f64>,
}

#[derive(Clone)]
pub struct TransportChannel {
    handler: Arc<Mutex<TransportHandler>>,
    link_id: AddressHash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendPacketOutcome {
    SentDirect,
    SentBroadcast,
    DroppedMissingDestinationIdentity,
    DroppedCiphertextTooLarge,
    DroppedEncryptFailed,
    DroppedNoRoute,
}

impl SendPacketOutcome {
    /// Whether the packet reached an interface, directly or by broadcast.
    /// Fork-only; Python's `Packet.send` returns a receipt or `False` (`RNS/Packet.py:306-311`).
    #[must_use]
    pub fn is_sent(self) -> bool {
        matches!(self, Self::SentDirect | Self::SentBroadcast)
    }
}

/// Aggregate outcome for a best-effort send across active Reticulum links.
///
/// Fan-out can partially succeed, so a single `Result` cannot represent the
/// outcome without discarding useful information about the other links.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LinkSendReport {
    /// Active links that matched the requested destination, if any.
    pub matched_links: usize,
    /// Matching links whose packet reached an interface queue.
    pub sent_links: usize,
    /// Matching links whose packet could not be built or dispatched.
    pub failed_links: usize,
}

impl LinkSendReport {
    pub fn is_complete(self) -> bool {
        self.matched_links > 0 && self.sent_links == self.matched_links && self.failed_links == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendPacketTrace {
    pub outcome: SendPacketOutcome,
    /// Hash of the packet after transport preparation, including encryption.
    ///
    /// This is `None` only when packet preparation failed before a stable
    /// outbound identity could be produced.
    pub packet_hash: Option<Hash>,
    pub direct_iface: Option<AddressHash>,
    pub broadcast: bool,
    pub dispatch: TxDispatchTrace,
}

impl SendPacketTrace {
    fn without_packet_hash(outcome: SendPacketOutcome) -> Self {
        Self {
            outcome,
            packet_hash: None,
            direct_iface: None,
            broadcast: false,
            dispatch: TxDispatchTrace::default(),
        }
    }

    fn with_packet_hash(
        outcome: SendPacketOutcome,
        packet_hash: Hash,
        direct_iface: Option<AddressHash>,
        broadcast: bool,
        dispatch: TxDispatchTrace,
    ) -> Self {
        Self { outcome, packet_hash: Some(packet_hash), direct_iface, broadcast, dispatch }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportPathStatus {
    pub destination: AddressHash,
    pub path_found: bool,
    pub next_hop: Option<AddressHash>,
    pub interface: Option<AddressHash>,
    pub hops: Option<u8>,
}

pub use links::PathIface;
pub use path_table::TransportPathTableEntry;

// Transport internals are decomposed by concern for testability and bounded change sets.
// announce: announce handling and retransmit scheduling primitives.
mod announce;
// announce_emit: stamping, the background stamp grind and the same-second throttle for
// this transport's own announces.
mod announce_emit;
// config: transport configuration builders and defaults.
mod config;
// core: construction and minimal high-level transport API methods.
mod core;
pub(crate) use self::core::stop_interface_on;
// handler: packet send pipeline and routing/encryption outcomes.
mod handler;
mod ifac;
// jobs: background maintenance loops and periodic work.
mod jobs;
// link_stamp: the grinds of stamped link request keys, one per destination at a time.
mod link_stamp;
// links: link lifecycle and link-scoped data/resource operations.
mod links;
// path: path request/response forwarding and intermediate handling.
mod path;
mod profiling;
// request_dispatch: the request handler worker and the response transmit path.
mod request_dispatch;
// resource_accept_hook: the caller-installed callbacks, receipt handler and resource admission.
mod resource_accept_hook;
pub use resource_accept_hook::ResourceAcceptHook;
// resource_wire: link-scoped resource packet handling on inbound wire paths.
mod resource_wire;
// shared_instance: endpoint, options and connection-state events for attaching as a
// shared-instance client.
mod shared_instance;
// shared_instance_rpc: client for the rnsd shared instance's multiprocessing RPC
// (interface_stats).
pub mod shared_instance_rpc;
pub use crate::iface::events::{
    DialFailure, DialFailureKind, DisconnectReason, InterfaceEvent, InterfaceEventKind,
};
pub use shared_instance::{SharedInstanceEndpoint, SharedInstanceEvent, SharedInstanceOptions};
// wire_encryption: packet-context policy for transport-layer encryption.
mod wire_encryption;
// wire_receipt: proof correlation and cryptographic receipt validation.
mod wire_receipt;
// wire: inbound packet handlers and wire-level packet logic.
mod wire;

pub use ifac::{IfacContext, IFAC_MIN_SIZE, IFAC_SALT};
pub use profiling::{Profiler, ProfilerGuard};

#[cfg(test)]
pub(crate) mod tests;
