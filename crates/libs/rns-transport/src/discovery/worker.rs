//! The receive side of interface discovery: [`Transport::start_interface_discovery`]
//! runs a worker that stores the discovery announces the transport accepts, as Python's
//! `InterfaceAnnounceHandler` does (`RNS/Discovery.py:259-479`).
//!
//! [`Transport::start_interface_discovery`]: crate::transport::Transport::start_interface_discovery

#[path = "worker_parts/process.rs"]
mod process;

use super::announce::DEFAULT_STAMP_VALUE;
use super::InterfaceDiscoveryStore;
use crate::destination::{DestinationName, NAME_HASH_LENGTH};
use crate::hash::AddressHash;
use crate::transport::{AnnounceEvent, TransportHandler};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio::time::{self, Instant};
use tokio_util::sync::CancellationToken;

/// What [`Transport::start_interface_discovery`] accepts, which announces it stores and
/// where.
///
/// [`Transport::start_interface_discovery`]: crate::transport::Transport::start_interface_discovery
#[derive(Debug, Clone)]
pub struct DiscoveryClientOptions {
    required_value: f64,
    sources: Vec<AddressHash>,
    storage_path: Option<PathBuf>,
}

impl Default for DiscoveryClientOptions {
    fn default() -> Self {
        Self { required_value: DEFAULT_STAMP_VALUE, sources: Vec::new(), storage_path: None }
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
    /// it is storing, if any, is finished first. A worker that panicked is logged here.
    pub(crate) async fn join(self, deadline: Instant, name: &str) {
        let Self { cancel, mut task } = self;
        cancel.cancel();
        match time::timeout_at(deadline, &mut task).await {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                log::warn!("tp({name}): discovery worker did not finish cleanly: {err}");
            }
            Err(_) => {
                task.abort();
                log::warn!("tp({name}): discovery worker still running after stop budget, aborted");
            }
        }
    }
}

/// Spawns the worker on the current runtime. It ends when `cancel` fires or `announces`
/// closes; a worker that exits early leaves the transport running.
pub(crate) fn spawn(
    name: String,
    announces: broadcast::Receiver<AnnounceEvent>,
    handler: Arc<Mutex<TransportHandler>>,
    settings: WorkerSettings,
    cancel: CancellationToken,
) -> DiscoveryWorker {
    let task = tokio::spawn(run(name, announces, handler, settings, cancel.clone()));
    DiscoveryWorker { cancel, task }
}

async fn run(
    name: String,
    mut announces: broadcast::Receiver<AnnounceEvent>,
    handler: Arc<Mutex<TransportHandler>>,
    settings: WorkerSettings,
    cancel: CancellationToken,
) {
    loop {
        let event = tokio::select! {
            biased;
            () = cancel.cancelled() => break,
            received = announces.recv() => match received {
                Ok(event) => event,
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
        process::process_event(&name, event, &handler, &settings, &cancel).await;
    }
}

#[cfg(test)]
#[path = "worker_parts/tests.rs"]
mod tests;
