//! Auto-connect of discovered backbone interfaces, driven by the discovery worker the way
//! Python's `InterfaceDiscovery` drives it: one pass over the stored records at start
//! (`RNS/Discovery.py:745-755`), one attempt per newly stored record (`:657`), and a
//! monitor that detaches an interface offline for the detach threshold and fills free
//! slots from the store (`:671-730`).

#[path = "autoconnect_parts/gate.rs"]
mod gate;
#[path = "autoconnect_parts/spawn.rs"]
mod spawn;

use super::WorkerSettings;
use crate::discovery::lifecycle::{
    plan_autoconnect_with_policy, AutoconnectInterfacePolicy, InterfaceDiscoveryLifecycle,
    RuntimeInterfaceState, DETACH_THRESHOLD_SECS, MONITOR_INTERVAL_SECS,
};
use crate::discovery::{DiscoveredInterface, DiscoveryListFilter, InterfaceDiscoveryStore};
use crate::hash::AddressHash;
use crate::iface::InterfaceManager;
use crate::ratchets::now_secs;
use crate::transport::{stop_interface_on, TransportHandler};
use rand_core::{OsRng, RngCore};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// How often the monitor runs and how long an auto-connected interface may stay offline
/// before it is detached (`InterfaceDiscovery.MONITOR_INTERVAL` and `DETACH_THRESHOLD`,
/// `RNS/Discovery.py:486-487`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AutoconnectTiming {
    monitor_interval: Duration,
    detach_after: Duration,
}

impl Default for AutoconnectTiming {
    fn default() -> Self {
        Self {
            monitor_interval: Duration::from_secs_f64(MONITOR_INTERVAL_SECS),
            detach_after: Duration::from_secs_f64(DETACH_THRESHOLD_SECS),
        }
    }
}

impl AutoconnectTiming {
    #[cfg(test)]
    pub(crate) fn new(monitor_interval: Duration, detach_after: Duration) -> Self {
        Self { monitor_interval, detach_after }
    }

    pub(crate) fn monitor_interval(&self) -> Duration {
        self.monitor_interval
    }
}

/// An interface this driver spawned, keyed by its display name.
struct Spawned {
    address: AddressHash,
    endpoint_hash: [u8; 32],
    host: String,
    port: u16,
    network_id: String,
    /// Milliseconds since the driver started, the unit `monitor_at` runs on here.
    down_since: Option<u64>,
}

pub(crate) struct Autoconnect {
    name: String,
    maximum: usize,
    timing: AutoconnectTiming,
    destination_value: f64,
    pr_value: f64,
    store: InterfaceDiscoveryStore,
    allowed_network_ids: Vec<String>,
    handler: Arc<Mutex<TransportHandler>>,
    iface_manager: Arc<Mutex<InterfaceManager>>,
    lifecycle: InterfaceDiscoveryLifecycle,
    spawned: BTreeMap<String, Spawned>,
    started: Instant,
    initial_ran: bool,
}

impl Autoconnect {
    /// `None` when auto-connect is off. The stamp costs a record may announce are this
    /// transport's own values, read once here (`RNS/Discovery.py:815-826`).
    pub(crate) async fn new(
        name: &str,
        settings: &WorkerSettings,
        handler: Arc<Mutex<TransportHandler>>,
        iface_manager: Arc<Mutex<InterfaceManager>>,
    ) -> Option<Self> {
        if settings.autoconnect_maximum == 0 {
            return None;
        }
        let maximum =
            gate::effective_maximum(name, settings.autoconnect_maximum, settings.caps_disabled);
        let (destination_value, pr_value) = {
            let handler = handler.lock().await;
            let policy = handler.stamp_policy();
            (policy.destination_value(), policy.pr_value())
        };
        Some(Self {
            name: name.to_string(),
            maximum,
            timing: settings.autoconnect_timing,
            destination_value,
            pr_value,
            store: settings.store.clone(),
            allowed_network_ids: settings.allowed_network_ids.clone(),
            handler,
            iface_manager,
            lifecycle: InterfaceDiscoveryLifecycle::default(),
            spawned: BTreeMap::new(),
            started: Instant::now(),
            initial_ran: false,
        })
    }

    pub(crate) fn timing(&self) -> AutoconnectTiming {
        self.timing
    }

    /// Connects stored transport records until the maximum is reached
    /// (`connect_discovered`, `RNS/Discovery.py:745-755`).
    pub(crate) async fn initial(&mut self) {
        for info in self.candidates(false).await {
            if self.spawned.len() >= self.maximum {
                break;
            }
            self.connect(&info).await;
        }
        self.initial_ran = true;
    }

    /// The attempt Python makes for every record it stores (`RNS/Discovery.py:657`).
    pub(crate) async fn on_discovered(&mut self, info: &DiscoveredInterface) {
        self.connect(info).await;
    }

    /// One monitor pass (`RNS/Discovery.py:671-730`): forgets interfaces stopped from
    /// outside, times the offline ones, connects one random available record while more
    /// than a quarter of the slots are free, then detaches what was offline too long.
    pub(crate) async fn tick(&mut self) {
        let (mut states, gone) = {
            let manager = self.iface_manager.lock().await;
            let mut gone = Vec::new();
            let mut states = Vec::new();
            for (id, spawned) in &self.spawned {
                match manager.is_online(&spawned.address) {
                    Some(online) => states.push(runtime_state(id, spawned, online)),
                    None => gone.push(id.clone()),
                }
            }
            (states, gone)
        };
        for id in gone {
            log::debug!(
                "tp({}): auto-connected interface {id:?} was stopped elsewhere, unmonitored",
                self.name
            );
            self.spawned.remove(&id);
            self.lifecycle.teardown_interface(&id);
        }
        let plan =
            self.lifecycle.monitor_at(self.now(), &mut states, self.maximum, self.detach_after());
        for state in &states {
            if let Some(spawned) = self.spawned.get_mut(&state.id) {
                spawned.down_since = state.down_since;
            }
        }
        for id in &plan.marked_down {
            log::debug!("tp({}): auto-connected interface {id:?} disconnected", self.name);
        }
        for id in &plan.recovered {
            log::info!("tp({}): auto-connected interface {id:?} reconnected", self.name);
        }
        if self.initial_ran && plan.free_slots > plan.reserved_slots {
            let candidates = self.candidates(true).await;
            if !candidates.is_empty() {
                let pick = OsRng.next_u64() % candidates.len() as u64;
                self.connect(&candidates[pick as usize]).await;
            }
        }
        for id in plan.detach {
            log::debug!(
                "tp({}): auto-connected interface {id:?} offline for {:?}, detaching",
                self.name,
                self.timing.detach_after
            );
            self.teardown(&id).await;
        }
    }

    pub(crate) async fn teardown_all(&mut self) {
        let ids = self.spawned.keys().cloned().collect::<Vec<_>>();
        for id in ids {
            self.teardown(&id).await;
        }
    }

    async fn teardown(&mut self, id: &str) {
        let Some(spawned) = self.spawned.remove(id) else {
            return;
        };
        self.lifecycle.teardown_interface(id);
        if !stop_interface_on(&self.handler, &self.iface_manager, spawned.address).await {
            log::debug!("tp({}): auto-connected interface {id:?} was already stopped", self.name);
        }
    }

    /// `autoconnect` (`RNS/Discovery.py:804-904`) for one record.
    async fn connect(&mut self, info: &DiscoveredInterface) {
        if self.spawned.len() >= self.maximum || info.interface_type != "BackboneInterface" {
            return;
        }
        let policy = AutoconnectInterfacePolicy {
            destination_value: self.destination_value,
            pr_value: self.pr_value,
            ..AutoconnectInterfacePolicy::default()
        };
        let existing = self.runtime_states();
        let Some(plan) = plan_autoconnect_with_policy(info, &existing, policy) else {
            log::debug!(
                "tp({}): not auto-connecting discovered {:?}: criteria not met, costs too high \
                 or already connected",
                self.name,
                info.name
            );
            return;
        };
        if let Some(reason) = gate::endpoint_rejection(info) {
            log::debug!(
                "tp({}): not auto-connecting discovered {:?}: endpoint is {reason}",
                self.name,
                info.name
            );
            return;
        }
        let (display_name, spawned) = {
            let mut manager = self.iface_manager.lock().await;
            let taken = manager
                .interface_hashes()
                .iter()
                .filter_map(|address| manager.display_name(address).map(str::to_owned))
                .collect::<HashSet<_>>();
            let display_name = gate::unique_name(&plan.name, &taken);
            let spawned = spawn::spawn_client(&mut manager, &plan, display_name.clone());
            (display_name, spawned)
        };
        let address = match spawned {
            Ok(address) => address,
            Err(error) => {
                log::debug!(
                    "tp({}): auto-connect of {:?} stopped, its IFAC configuration was refused: \
                     {error:?}",
                    self.name,
                    info.name
                );
                return;
            }
        };
        if display_name != plan.name {
            log::info!(
                "tp({}): auto-connect name collision for {:?}, connecting as {display_name:?}",
                self.name,
                plan.name
            );
        }
        log::info!("tp({}): auto-connecting discovered interface {display_name:?}", self.name);
        self.lifecycle.monitor_interface(display_name.clone());
        self.spawned.insert(
            display_name,
            Spawned {
                address,
                endpoint_hash: plan.endpoint_hash,
                host: plan.target_host,
                port: plan.target_port,
                network_id: plan.network_id,
                down_since: None,
            },
        );
    }

    fn runtime_states(&self) -> Vec<RuntimeInterfaceState> {
        self.spawned.iter().map(|(id, spawned)| runtime_state(id, spawned, false)).collect()
    }

    /// The stored transport records, read off the Tokio workers; a store that cannot be
    /// listed is logged and read as empty.
    async fn candidates(&self, only_available: bool) -> Vec<DiscoveredInterface> {
        let store = self.store.clone();
        let allowed = self.allowed_network_ids.clone();
        let filter = DiscoveryListFilter { only_available, only_transport: true };
        let listed = tokio::task::spawn_blocking(move || store.list(now_secs(), &allowed, filter))
            .await
            .map_err(std::io::Error::other)
            .and_then(|listed| listed);
        listed.unwrap_or_else(|error| {
            log::warn!(
                "tp({}): failed to list discovered interfaces in {}: {error}",
                self.name,
                self.store.directory().display()
            );
            Vec::new()
        })
    }

    fn now(&self) -> u64 {
        millis(self.started.elapsed())
    }

    fn detach_after(&self) -> u64 {
        millis(self.timing.detach_after)
    }
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn runtime_state(id: &str, spawned: &Spawned, online: bool) -> RuntimeInterfaceState {
    RuntimeInterfaceState {
        id: id.to_string(),
        autoconnect_hash: Some(spawned.endpoint_hash),
        autoconnect_source: Some(spawned.network_id.clone()),
        target_host: Some(spawned.host.clone()),
        target_port: Some(spawned.port),
        i2p_b32: None,
        bootstrap_only: false,
        online,
        down_since: spawned.down_since,
    }
}

#[cfg(test)]
#[path = "autoconnect_parts/tests.rs"]
mod tests;
