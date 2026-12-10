use super::lifecycle::STOP_BUDGET;
use super::*;
use crate::discovery::worker::{DiscoveryClientOptions, DiscoveryStartError, WorkerSettings};
use crate::discovery::InterfaceDiscoveryStore;
use crate::iface::{Interface, InterfaceContext};
use std::io;
use std::path::Path;
use std::sync::PoisonError;

impl TransportHandler {
    pub(crate) fn network_identity(&self) -> Option<&PrivateIdentity> {
        self.network_identity.as_ref()
    }

    pub(crate) fn stamp_policy(&self) -> &crate::stamp::StampPolicy {
        self.config.stamp_policy()
    }
}

impl Transport {
    pub async fn add_interface<T, F, R>(&self, interface: T, worker: F) -> AddressHash
    where
        T: Interface,
        F: FnOnce(InterfaceContext<T>) -> R,
        R: std::future::Future<Output = ()> + Send + 'static,
        R::Output: Send + 'static,
    {
        self.iface_manager.lock().await.spawn(interface, worker)
    }

    pub async fn remove_interface(&self, address: AddressHash) -> bool {
        self.stop_interface(address).await
    }

    pub async fn interface_hashes(&self) -> std::collections::HashSet<AddressHash> {
        self.iface_manager.lock().await.interface_hashes()
    }

    pub async fn internal_identity(&self) -> AddressHash {
        *self.handler.lock().await.config.identity.address_hash()
    }

    pub async fn transport_enabled(&self) -> bool {
        self.handler.lock().await.config.transport_enabled
    }

    pub async fn is_shared_instance(&self, interface: &AddressHash) -> bool {
        self.iface_manager.lock().await.is_shared_instance(interface)
    }

    pub async fn should_apply_delta(&self, packet: &Packet, interface: &AddressHash) -> bool {
        let should_apply = {
            let handler = self.handler.lock().await;
            handler.local_hops_delta_for_packet(packet).is_some()
        };
        if !should_apply {
            return false;
        }
        !self.iface_manager.lock().await.is_shared_instance(interface)
    }

    pub async fn void_queues(&self) -> usize {
        let dropped = self.iface_manager.lock().await.drop_announce_queues();
        let mut handler = self.handler.lock().await;
        let dropped_held = handler.announce_limits.clear_held_announces();
        handler.packet_signal_cache.clear();
        handler.resource_response_packets.clear();
        dropped + dropped_held
    }

    pub async fn set_network_identity(&self, identity: PrivateIdentity) -> bool {
        let mut handler = self.handler.lock().await;
        if handler.network_identity.is_some() {
            return false;
        }
        handler.network_identity = Some(identity);
        true
    }

    pub async fn has_network_identity(&self) -> bool {
        self.handler.lock().await.network_identity.is_some()
    }

    pub async fn enable_discovery(&self) -> bool {
        let mut handler = self.handler.lock().await;
        let changed = !handler.discovery_enabled;
        handler.discovery_enabled = true;
        changed
    }

    pub async fn discovery_enabled(&self) -> bool {
        self.handler.lock().await.discovery_enabled
    }

    /// Starts storing the interface discovery announces the transport accepts, as
    /// Python's `Transport.discover_interfaces` does (`RNS/Transport.py:755-757`): an
    /// announce of `rnstransport.discovery.interface` from an allowed source, within
    /// `PATHFINDER_M - 1` hops and stamped at the required value is written to
    /// `<root>/discovery/interfaces`, the directory created here. An encrypted announce is
    /// decrypted with the network identity set when it arrives and dropped without one.
    /// Path responses are not stored. Nothing is connected to unless
    /// [`DiscoveryClientOptions::with_autoconnect_discovered_interfaces`] is set; the
    /// interfaces the worker auto-connects are stopped when it stops.
    ///
    /// Only one worker runs at a time. While one runs, this returns
    /// [`DiscoveryStartError::AlreadyRunning`] and the running worker keeps its options;
    /// call [`Self::stop_interface_discovery`] first to change them. [`Self::stop`] and
    /// dropping the transport end the worker too. A worker that panicked is logged and
    /// replaced by the next start; it does not stop the transport.
    ///
    /// # Errors
    ///
    /// [`DiscoveryStartError::AlreadyRunning`], [`DiscoveryStartError::TransportStopped`]
    /// after [`Self::stop`], [`DiscoveryStartError::NoStoragePath`] when neither the
    /// options nor the [`TransportConfig`] name a storage root, and
    /// [`DiscoveryStartError::Storage`] when the directory cannot be created.
    #[deny(clippy::await_holding_invalid_type)]
    pub async fn start_interface_discovery(
        &self,
        options: DiscoveryClientOptions,
    ) -> Result<(), DiscoveryStartError> {
        if self.cancel.is_cancelled() {
            return Err(DiscoveryStartError::TransportStopped);
        }
        let finished = {
            let mut slot = self.discovery_worker.lock().unwrap_or_else(PoisonError::into_inner);
            match slot.as_ref() {
                Some(worker) if !worker.is_finished() => {
                    return Err(DiscoveryStartError::AlreadyRunning)
                }
                Some(_) => slot.take(),
                None => None,
            }
        };
        if let Some(worker) = finished {
            worker.join(Instant::now() + STOP_BUDGET, &self.name).await;
        }
        let (config_root, announces) = {
            let handler = self.handler.lock().await;
            (handler.config.storage_path().map(Path::to_path_buf), handler.announce_tx.subscribe())
        };
        let root = options
            .storage_path()
            .map(Path::to_path_buf)
            .or(config_root)
            .ok_or(DiscoveryStartError::NoStoragePath)?;
        let store = InterfaceDiscoveryStore::new(root);
        let directory = store.clone();
        tokio::task::spawn_blocking(move || directory.ensure_directory())
            .await
            .map_err(|error| DiscoveryStartError::Storage(io::Error::other(error)))?
            .map_err(DiscoveryStartError::Storage)?;
        let directory = store.directory().display().to_string();
        let replaced = {
            // Re-checked under the guard that inserts, so of two racing starts one wins.
            let mut slot = self.discovery_worker.lock().unwrap_or_else(PoisonError::into_inner);
            if self.cancel.is_cancelled() {
                return Err(DiscoveryStartError::TransportStopped);
            }
            if slot.as_ref().is_some_and(|worker| !worker.is_finished()) {
                return Err(DiscoveryStartError::AlreadyRunning);
            }
            slot.replace(crate::discovery::worker::spawn(
                self.name.clone(),
                announces,
                self.handler.clone(),
                self.iface_manager.clone(),
                WorkerSettings::new(&options, store),
                self.cancel.child_token(),
            ))
        };
        if let Some(worker) = replaced {
            worker.join(Instant::now() + STOP_BUDGET, &self.name).await;
        }
        log::debug!("tp({}): interface discovery started, storing in {directory}", self.name);
        Ok(())
    }

    /// Stops the worker [`Self::start_interface_discovery`] started and waits for it,
    /// at most 5 s, letting an announce it is storing finish. Returns false when no
    /// worker was started.
    #[deny(clippy::await_holding_invalid_type)]
    pub async fn stop_interface_discovery(&self) -> bool {
        self.join_interface_discovery(Instant::now() + STOP_BUDGET).await
    }

    #[deny(clippy::await_holding_invalid_type)]
    pub(super) async fn join_interface_discovery(&self, deadline: Instant) -> bool {
        let worker = self.discovery_worker.lock().unwrap_or_else(PoisonError::into_inner).take();
        match worker {
            Some(worker) => {
                worker.join(deadline, &self.name).await;
                true
            }
            None => false,
        }
    }

    pub async fn prioritize_interfaces(&self) {
        self.iface_manager.lock().await.prioritize_interfaces();
    }

    pub const fn should_cache(_packet: &Packet) -> bool {
        false
    }

    pub async fn cache_packet<P: AsRef<Path>>(
        &self,
        storage_path: P,
        packet: &Packet,
        interface_reference: Option<&str>,
        force: bool,
        announce: bool,
    ) -> io::Result<Option<Hash>> {
        if !force && !Self::should_cache(packet) {
            return Ok(None);
        }
        ReticulumPacketDiskCache::new(storage_path)
            .write(packet, interface_reference, announce)
            .await
            .map(Some)
    }

    pub async fn get_cached_packet<P: AsRef<Path>>(
        &self,
        storage_path: P,
        packet_hash: Hash,
        announce: bool,
    ) -> io::Result<Option<CachedPacket>> {
        ReticulumPacketDiskCache::new(storage_path).read(packet_hash, announce).await
    }

    #[deny(clippy::await_holding_invalid_type)]
    pub async fn save_packet_hashlist<P: AsRef<Path>>(&self, storage_path: P) -> io::Result<usize> {
        let packet_cache = {
            let handler = self.handler.lock().await;
            if handler.config.transport_enabled && !handler.config.connected_to_shared_instance {
                Some(handler.packet_cache.clone())
            } else {
                None
            }
        };
        let hashes = match packet_cache {
            Some(cache) => cache.lock().await.hashes(),
            None => Vec::new(),
        };
        ReticulumPacketDiskCache::new(storage_path.as_ref())
            .save_packet_hashlist(storage_path, &hashes)
            .await?;
        Ok(hashes.len())
    }

    #[deny(clippy::await_holding_invalid_type)]
    pub async fn restore_packet_hashlist<P: AsRef<Path>>(
        &self,
        storage_path: P,
    ) -> io::Result<usize> {
        let packet_cache = {
            let handler = self.handler.lock().await;
            if !handler.config.transport_enabled || handler.config.connected_to_shared_instance {
                return Ok(0);
            }
            handler.packet_cache.clone()
        };

        let hashes = ReticulumPacketDiskCache::new(storage_path.as_ref())
            .load_packet_hashlist(storage_path)
            .await?;
        let restored = packet_cache.lock().await.restore_hashes(hashes);
        Ok(restored)
    }

    pub async fn persist_data<P: AsRef<Path>>(
        &self,
        storage_path: P,
    ) -> io::Result<(usize, usize)> {
        let hash_count = self.save_packet_hashlist(storage_path.as_ref()).await?;
        let path_count = self.save_reticulum_path_table(storage_path).await?;
        Ok((hash_count, path_count))
    }
}
