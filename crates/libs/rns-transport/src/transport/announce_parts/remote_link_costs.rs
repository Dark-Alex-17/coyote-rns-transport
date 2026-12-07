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

    /// Forgets the cost of `destination` once it has neither a path nor an output
    /// destination. Runs after a path to it is removed.
    pub(in crate::transport) fn forget_remote_link_cost_if_unknown(
        &mut self,
        destination: &AddressHash,
    ) {
        if !self.is_known_destination(destination) {
            self.remote_link_costs.remove(destination);
        }
    }

    /// Keeps only costs whose destination has a path or an output destination, which
    /// drops costs recorded from announces whose path was refused and costs of
    /// destinations whose paths a bulk removal took.
    pub(in crate::transport) fn prune_remote_link_costs(&mut self) {
        let (path_table, outputs) = (&self.path_table, &self.single_out_destinations);
        self.remote_link_costs.retain(|destination, _| {
            path_table.get(destination).is_some() || outputs.contains_key(destination)
        });
    }

    fn is_known_destination(&self, destination: &AddressHash) -> bool {
        self.path_table.get(destination).is_some()
            || self.single_out_destinations.contains_key(destination)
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
    /// The cost is kept while the destination has a path or a registered output
    /// destination: removing its path, singly or in bulk, forgets the cost only when
    /// no output destination remains, and the periodic cleanup forgets any cost whose
    /// destination has neither, such as one recorded from an announce whose path was
    /// refused. It is not kept across restarts.
    pub async fn remote_link_cost(&self, destination: &AddressHash) -> Option<f64> {
        self.handler.lock().await.remote_link_cost(destination)
    }
}
