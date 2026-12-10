//! The receive side of interface discovery: [`Transport::start_interface_discovery`]
//! runs a worker that stores the discovery announces the transport accepts, as Python's
//! `InterfaceAnnounceHandler` does (`RNS/Discovery.py:259-479`), and, when asked to,
//! auto-connects the backbone interfaces they describe.
//!
//! [`Transport::start_interface_discovery`]: crate::transport::Transport::start_interface_discovery

#[path = "autoconnect.rs"]
mod autoconnect;
#[path = "worker_parts/process.rs"]
mod process;

use self::autoconnect::Autoconnect;
pub(crate) use self::autoconnect::AutoconnectTiming;
use super::announce::DEFAULT_STAMP_VALUE;
use super::InterfaceDiscoveryStore;
use crate::destination::{DestinationName, NAME_HASH_LENGTH};
use crate::hash::AddressHash;
use crate::iface::InterfaceManager;
use crate::transport::shared_instance_rpc::{wants_destination_type, RpcEndpoint, RpcKey};
use crate::transport::{AnnounceEvent, TransportHandler};
use rand_core::{OsRng, RngCore};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio::time::{self, Instant, MissedTickBehavior};
use tokio_util::sync::CancellationToken;

/// The destination type a discovering client registers with its shared instance
/// (`RNS/Discovery.py:524`).
const DISCOVERY_DESTINATION_TYPE: &str = "rnstransport.discovery.interface";
const SHARED_INSTANCE_RPC_TIMEOUT: Duration = Duration::from_secs(5);

/// What [`Transport::start_interface_discovery`] accepts, which announces it stores and
/// where, and whether it auto-connects what it stores.
///
/// [`Transport::start_interface_discovery`]: crate::transport::Transport::start_interface_discovery
#[derive(Debug, Clone)]
pub struct DiscoveryClientOptions {
    required_value: f64,
    sources: Vec<AddressHash>,
    storage_path: Option<PathBuf>,
    autoconnect_maximum: usize,
    caps_disabled: bool,
    shared_instance_rpc: Option<(RpcEndpoint, RpcKey)>,
    autoconnect_timing: AutoconnectTiming,
}

impl Default for DiscoveryClientOptions {
    fn default() -> Self {
        Self {
            required_value: DEFAULT_STAMP_VALUE,
            sources: Vec::new(),
            storage_path: None,
            autoconnect_maximum: 0,
            caps_disabled: false,
            shared_instance_rpc: None,
            autoconnect_timing: AutoconnectTiming::default(),
        }
    }
}

impl DiscoveryClientOptions {
    /// The stamp value an announce must reach. `0.0`, as in Python
    /// (`RNS/Discovery.py:506`), and NaN or an infinity map to
    /// [`DEFAULT_STAMP_VALUE`]; any other value is kept as given.
    #[must_use]
    pub fn with_required_value(mut self, value: f64) -> Self {
        self.required_value =
            if value == 0.0 || !value.is_finite() { DEFAULT_STAMP_VALUE } else { value };
        self
    }

    /// The network identity hashes whose announces are stored; empty, the default,
    /// stores announces from any source (`interface_discovery_sources`,
    /// `RNS/Discovery.py:284-285`).
    #[must_use]
    pub fn with_sources(mut self, sources: impl IntoIterator<Item = AddressHash>) -> Self {
        self.sources = sources.into_iter().collect();
        self
    }

    /// The Reticulum storage root, with the meaning of
    /// [`TransportConfig::set_storage_path`]; records go to `<root>/discovery/interfaces`
    /// (`RNS/Discovery.py:520`). Without it the transport's own root is used.
    ///
    /// [`TransportConfig::set_storage_path`]: crate::transport::TransportConfig::set_storage_path
    #[must_use]
    pub fn with_storage_path(mut self, root: impl Into<PathBuf>) -> Self {
        self.storage_path = Some(root.into());
        self
    }

    /// Auto-connects up to `maximum` discovered `BackboneInterface`s of RNS 1.6.1 or later
    /// transport nodes as backbone `TcpClient`s, and stops each one that stays offline for
    /// 12 s (`autoconnect_discovered_interfaces`, `RNS/Reticulum.py:747-749`,
    /// `RNS/Discovery.py:487`, `:804-904`). `0`, the default, leaves auto-connect off, as
    /// Python's default does (`RNS/Reticulum.py:292`). Above 12 the maximum is capped to
    /// 12 with a warning, and above 6 a warning is logged, unless
    /// [`Self::with_caps_disabled`] is set (`RNS/Reticulum.py:750-768`).
    #[must_use]
    pub fn with_autoconnect_discovered_interfaces(mut self, maximum: usize) -> Self {
        self.autoconnect_maximum = maximum;
        self
    }

    /// Lifts the cap and the warning on the auto-connect maximum
    /// (`autoconnect_discovered_interfaces_disable_caps`, `RNS/Reticulum.py:743-745`).
    #[must_use]
    pub fn with_caps_disabled(mut self, disabled: bool) -> Self {
        self.caps_disabled = disabled;
        self
    }

    /// The RPC listener of the shared instance this transport is attached to. The worker
    /// asks it, once at start, to pass discovery announces through even when it only
    /// admits required destination types (`RNS/Discovery.py:524`,
    /// `RNS/Reticulum.py:2409-2422`); a failed call is logged at debug and discovery runs
    /// on, as in Python.
    #[must_use]
    pub fn with_shared_instance_rpc(mut self, endpoint: RpcEndpoint, key: RpcKey) -> Self {
        self.shared_instance_rpc = Some((endpoint, key));
        self
    }

    #[cfg(test)]
    pub(crate) fn with_autoconnect_timing(mut self, timing: AutoconnectTiming) -> Self {
        self.autoconnect_timing = timing;
        self
    }

    /// The required stamp value after [`Self::with_required_value`] mapped `0.0`, NaN and
    /// the infinities to [`DEFAULT_STAMP_VALUE`].
    pub fn required_value(&self) -> f64 {
        self.required_value
    }

    pub fn sources(&self) -> &[AddressHash] {
        &self.sources
    }

    pub fn storage_path(&self) -> Option<&Path> {
        self.storage_path.as_deref()
    }

    /// The maximum as given; the cap applies when the worker starts.
    pub fn autoconnect_discovered_interfaces(&self) -> usize {
        self.autoconnect_maximum
    }

    pub fn caps_disabled(&self) -> bool {
        self.caps_disabled
    }

    pub fn shared_instance_rpc(&self) -> Option<(&RpcEndpoint, &RpcKey)> {
        self.shared_instance_rpc.as_ref().map(|(endpoint, key)| (endpoint, key))
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DiscoveryStartError {
    #[error("interface discovery is already running")]
    AlreadyRunning,
    #[error("transport is stopped")]
    TransportStopped,
    #[error("no storage path: set it on the options or TransportConfig")]
    NoStoragePath,
    #[error("discovery storage directory could not be created: {0}")]
    Storage(#[source] std::io::Error),
}

/// The options a worker runs with, converted once at start.
pub(crate) struct WorkerSettings {
    required_value: f64,
    /// Lowercase hex, the form `decode_announce` compares the source's network id in.
    allowed_network_ids: Vec<String>,
    store: InterfaceDiscoveryStore,
    name_hash: [u8; NAME_HASH_LENGTH],
    autoconnect_maximum: usize,
    caps_disabled: bool,
    autoconnect_timing: AutoconnectTiming,
    shared_instance_rpc: Option<(RpcEndpoint, RpcKey)>,
}

impl WorkerSettings {
    pub(crate) fn new(options: &DiscoveryClientOptions, store: InterfaceDiscoveryStore) -> Self {
        let mut name_hash = [0; NAME_HASH_LENGTH];
        name_hash.copy_from_slice(
            DestinationName::new("rnstransport", "discovery.interface").as_name_hash_slice(),
        );
        Self {
            required_value: options.required_value,
            allowed_network_ids: options
                .sources
                .iter()
                .map(|source| hex::encode(source.as_slice()))
                .collect(),
            store,
            name_hash,
            autoconnect_maximum: options.autoconnect_maximum,
            caps_disabled: options.caps_disabled,
            autoconnect_timing: options.autoconnect_timing,
            shared_instance_rpc: options.shared_instance_rpc.clone(),
        }
    }
}

pub(crate) struct DiscoveryWorker {
    cancel: CancellationToken,
    task: JoinHandle<()>,
}

impl DiscoveryWorker {
    #[cfg(test)]
    pub(crate) fn from_task(cancel: CancellationToken, task: JoinHandle<()>) -> Self {
        Self { cancel, task }
    }

    pub(crate) fn is_finished(&self) -> bool {
        self.task.is_finished()
    }

    /// Cancels the worker and waits for it until `deadline`, then aborts it. The announce
    /// it is storing, if any, is finished first, and the interfaces it auto-connected are
    /// stopped. A worker that panicked or was aborted is logged here; its interfaces stay
    /// until the transport stops.
    pub(crate) async fn join(self, deadline: Instant, name: &str) {
        let Self { cancel, mut task } = self;
        cancel.cancel();
        match time::timeout_at(deadline, &mut task).await {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                log::warn!(
                    "tp({name}): discovery worker did not finish cleanly: {err}; interfaces it \
                     auto-connected stay until the transport stops"
                );
            }
            Err(_) => {
                task.abort();
                log::warn!(
                    "tp({name}): discovery worker still running after stop budget, aborted; \
                     interfaces it auto-connected stay until the transport stops"
                );
            }
        }
    }
}

/// Spawns the worker on the current runtime. It ends when `cancel` fires or `announces`
/// closes, and stops the interfaces it auto-connected on the way out; a worker that
/// exits early leaves the transport running.
pub(crate) fn spawn(
    name: String,
    announces: broadcast::Receiver<AnnounceEvent>,
    handler: Arc<Mutex<TransportHandler>>,
    iface_manager: Arc<Mutex<InterfaceManager>>,
    settings: WorkerSettings,
    cancel: CancellationToken,
) -> DiscoveryWorker {
    let task = tokio::spawn(run(name, announces, handler, iface_manager, settings, cancel.clone()));
    DiscoveryWorker { cancel, task }
}

enum Wake {
    Announce(AnnounceEvent),
    Monitor,
}

async fn run(
    name: String,
    mut announces: broadcast::Receiver<AnnounceEvent>,
    handler: Arc<Mutex<TransportHandler>>,
    iface_manager: Arc<Mutex<InterfaceManager>>,
    settings: WorkerSettings,
    cancel: CancellationToken,
) {
    if let Some((endpoint, key)) = &settings.shared_instance_rpc {
        tokio::select! {
            biased;
            () = cancel.cancelled() => return,
            () = register_discovery_type(&name, endpoint, key) => {}
        }
    }
    let mut autoconnect = Autoconnect::new(&name, &settings, handler.clone(), iface_manager).await;
    if let Some(autoconnect) = autoconnect.as_mut() {
        // A stop during start-up falls through to the teardown below, which stops what the
        // pass had already spawned.
        tokio::select! {
            biased;
            () = cancel.cancelled() => {}
            () = autoconnect.initial() => {}
        }
    }
    let period = autoconnect.as_ref().map(Autoconnect::timing).unwrap_or_default();
    let period = period.monitor_interval();
    let mut monitor = time::interval_at(Instant::now() + period, period);
    monitor.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        let wake = tokio::select! {
            biased;
            () = cancel.cancelled() => break,
            _ = monitor.tick(), if autoconnect.is_some() => Wake::Monitor,
            received = announces.recv() => match received {
                Ok(event) => Wake::Announce(event),
                Err(RecvError::Lagged(skipped)) => {
                    log::warn!("tp({name}): discovery skipped {skipped} announce(s), stream lagged");
                    continue;
                }
                Err(RecvError::Closed) => {
                    log::debug!("tp({name}): announce stream closed, discovery worker ending");
                    break;
                }
            },
        };
        match (wake, autoconnect.as_mut()) {
            (Wake::Monitor, Some(autoconnect)) => autoconnect.tick().await,
            (Wake::Monitor, None) => {}
            (Wake::Announce(event), autoconnect) => {
                let stored = process::process_event(&name, event, &handler, &settings, &cancel);
                if let (Some(record), Some(autoconnect)) = (stored.await, autoconnect) {
                    autoconnect.on_discovered(&record).await;
                }
            }
        }
    }
    if let Some(autoconnect) = autoconnect.as_mut() {
        autoconnect.teardown_all().await;
    }
}

/// Python registers from a random per-process application identity
/// (`RNS/Reticulum.py:2410`); a random requester per worker stands in for it.
async fn register_discovery_type(name: &str, endpoint: &RpcEndpoint, key: &RpcKey) {
    let mut requester = [0u8; 16];
    OsRng.fill_bytes(&mut requester);
    let requester = AddressHash::new(requester);
    let registered = wants_destination_type(
        endpoint,
        key,
        DISCOVERY_DESTINATION_TYPE,
        &requester,
        SHARED_INSTANCE_RPC_TIMEOUT,
    )
    .await;
    match registered {
        Ok(true) => {
            log::debug!("tp({name}): shared instance registered the discovery destination type");
        }
        Ok(false) => {
            log::debug!("tp({name}): shared instance refused the discovery destination type");
        }
        Err(error) => log::debug!(
            "tp({name}): shared instance rpc failed while registering the discovery destination \
             type: {error}"
        ),
    }
}

#[cfg(test)]
#[path = "worker_parts/tests.rs"]
mod tests;
