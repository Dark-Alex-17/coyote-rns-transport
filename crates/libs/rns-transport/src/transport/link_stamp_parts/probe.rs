use std::sync::{Mutex, PoisonError};

use tokio::sync::watch;

/// What tests see of the link request grinds a transport runs: the cost each grind was
/// given, and a gate that parks every grind once it ends, before its outcome is used.
#[derive(Default)]
pub(in crate::transport) struct GrindProbe {
    costs: Mutex<Vec<f64>>,
    held: watch::Sender<bool>,
    parked: watch::Sender<usize>,
}

impl GrindProbe {
    pub(in crate::transport) fn record(&self, cost: f64) {
        self.costs.lock().unwrap_or_else(PoisonError::into_inner).push(cost);
    }

    /// The costs of the grinds started so far, oldest first.
    pub(in crate::transport) fn costs(&self) -> Vec<f64> {
        self.costs.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Parks every grind that ends from now on until [`Self::release`].
    pub(in crate::transport) fn hold(&self) {
        self.held.send_replace(true);
    }

    pub(in crate::transport) fn release(&self) {
        self.held.send_replace(false);
    }

    /// Returns once a grind is parked at the gate.
    pub(in crate::transport) async fn parked(&self) {
        let _ = self.parked.subscribe().wait_for(|parked| *parked > 0).await;
    }

    pub(in crate::transport) async fn pass(&self) {
        let mut held = self.held.subscribe();
        if !*held.borrow_and_update() {
            return;
        }
        self.parked.send_modify(|parked| *parked += 1);
        let _ = held.wait_for(|held| !held).await;
        self.parked.send_modify(|parked| *parked -= 1);
    }
}
