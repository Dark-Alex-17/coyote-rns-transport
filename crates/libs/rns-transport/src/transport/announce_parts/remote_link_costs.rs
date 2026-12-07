use super::*;

impl TransportHandler {
    /// Records the link request stamp cost from a destination's latest accepted
    /// announce, or forgets it when that announce carried no valid stamp, as Python's
    /// `Identity.remember` overwrites it (`RNS/Identity.py:109-124`). Kept in memory
    /// only, where Python persists it with the known destinations.
    pub(in crate::transport) fn record_remote_link_cost(
        &mut self,
        destination: AddressHash,
        link_cost: Option<f64>,
    ) {
        match link_cost {
            Some(cost) => {
                self.remote_link_costs.insert(destination, cost);
            }
            None => {
                self.remote_link_costs.remove(&destination);
            }
        }
    }

    pub(in crate::transport) fn forget_remote_link_cost(&mut self, destination: &AddressHash) {
        self.remote_link_costs.remove(destination);
    }

    /// Forgets the cost of every destination whose path was received from `transport`.
    /// Runs before `PathTable::expire_paths_via` removes those paths, while the path
    /// table still says which destinations they are.
    pub(in crate::transport) fn forget_remote_link_costs_via(&mut self, transport: &AddressHash) {
        let path_table = &self.path_table;
        self.remote_link_costs.retain(|destination, _| {
            path_table.get(destination).is_none_or(|entry| entry.received_from != *transport)
        });
    }

    /// Forgets the cost of every destination that has a path. Runs before the path
    /// table is cleared, so a cost kept for an output destination without a path stays.
    pub(in crate::transport) fn forget_routed_remote_link_costs(&mut self) {
        let path_table = &self.path_table;
        self.remote_link_costs.retain(|destination, _| path_table.get(destination).is_none());
    }

    /// Keeps only costs whose destination has a path or an output destination, which
    /// drops costs recorded from announces whose path was refused.
    pub(in crate::transport) fn prune_remote_link_costs(&mut self) {
        let (path_table, outputs) = (&self.path_table, &self.single_out_destinations);
        self.remote_link_costs.retain(|destination, _| {
            path_table.get(destination).is_some() || outputs.contains_key(destination)
        });
    }

    pub(in crate::transport) fn remote_link_cost(&self, destination: &AddressHash) -> Option<f64> {
        self.remote_link_costs.get(destination).copied()
    }
}

impl Transport {
    /// The link request stamp cost `destination` announced with a valid stamp, like
    /// Python's `Identity.recall_link_cost` (`RNS/Identity.py:202-211`). `None` until a
    /// validly stamped announce arrives, after one without a valid stamp, and after
    /// [`deregister_destination`](Self::deregister_destination).
    ///
    /// Expiring or clearing the destination's path also forgets its cost, and the
    /// periodic cleanup forgets any cost whose destination has neither a path table
    /// entry nor a registered output destination, such as one recorded from an
    /// announce whose path was refused. It is not kept across restarts.
    pub async fn remote_link_cost(&self, destination: &AddressHash) -> Option<f64> {
        self.handler.lock().await.remote_link_cost(destination)
    }
}
