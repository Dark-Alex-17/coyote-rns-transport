use std::fmt;
use std::num::NonZeroUsize;
use std::time::Duration;

use super::grind::clamp_workers;
use super::{
    cost_in_range, GrindOptions, DEFAULT_LINK_COST, DESTINATION_COST, DESTINATION_VALUE,
    LINK_COST_CAP, PR_VALUE, STAMP_COST_CAP,
};

/// Shortest stamp generation timeout; shorter ones are raised to it, as Python does for
/// `lr_stamp_timeout` and `pr_stamp_timeout` (`RNS/Reticulum.py:575`, `:579`).
pub const MIN_STAMP_TIMEOUT: Duration = Duration::from_millis(20);

/// Python `Transport.LINK_STAMP_TIMEOUT` and `PR_STAMP_TIMEOUT` (`RNS/Transport.py:205-206`).
const STAMP_TIMEOUT: Duration = Duration::from_secs(15);

/// The [`StampPolicy`] setting a rejected cost was given to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StampCostSetting {
    /// Set by [`StampPolicy::with_destination_cost`].
    DestinationCost,
    /// Set by [`StampPolicy::with_pr_cost`].
    PathRequestCost,
    /// Set by [`StampPolicy::with_destination_value`].
    DestinationValue,
    /// Set by [`StampPolicy::with_pr_value`].
    PathRequestValue,
}

impl fmt::Display for StampCostSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::DestinationCost => "destination cost",
            Self::PathRequestCost => "path request cost",
            Self::DestinationValue => "destination value",
            Self::PathRequestValue => "path request value",
        })
    }
}

/// A cost rejected by a [`StampPolicy`] builder.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum StampPolicyError {
    /// An announce or path request cost or value is NaN or outside `0..=STAMP_COST_CAP`.
    /// The derived `PartialEq` never matches a NaN `value`; test with `matches!`.
    #[error("{setting} {value} is NaN or outside 0..={STAMP_COST_CAP}")]
    #[non_exhaustive]
    InvalidCost { setting: StampCostSetting, value: f64 },
    /// The default link request cost is NaN or infinite.
    #[error("link stamp cost {0} is not finite")]
    InvalidLinkCost(f64),
}

/// Which stamps a transport emits and requires, and the costs it uses, mirroring the
/// stamp settings of Python `Transport` at RNS 1.6.2.
///
/// [`StampPolicy::default`] is [`python_1_6_2`](Self::python_1_6_2), except in this
/// crate's unit tests and in builds with the `test-harness-legacy-stamps` feature, where
/// it is [`disabled`](Self::disabled).
#[derive(Debug, Clone, PartialEq)]
pub struct StampPolicy {
    enforce: bool,
    enforce_link_requests: bool,
    emit: bool,
    destination_cost: f64,
    pr_cost: f64,
    destination_value: f64,
    pr_value: f64,
    default_link_cost: f64,
    max_workers: NonZeroUsize,
    link_stamp_timeout: Duration,
    pr_stamp_timeout: Duration,
}

#[cfg(not(any(test, feature = "test-harness-legacy-stamps")))]
impl Default for StampPolicy {
    fn default() -> Self {
        Self::python_1_6_2()
    }
}

#[cfg(any(test, feature = "test-harness-legacy-stamps"))]
impl Default for StampPolicy {
    fn default() -> Self {
        Self::disabled()
    }
}

impl StampPolicy {
    /// The RNS 1.6.2 defaults (`RNS/Transport.py:192-206`): every stamp emitted and
    /// enforced, Python's default costs, 15 second link and path request stamp timeouts
    /// and one grind worker per available CPU clamped to 1 through
    /// [`MAX_WORKERS`](super::MAX_WORKERS).
    #[must_use]
    pub fn python_1_6_2() -> Self {
        Self {
            enforce: true,
            enforce_link_requests: true,
            emit: true,
            destination_cost: DESTINATION_COST,
            pr_cost: 15.8,
            destination_value: DESTINATION_VALUE,
            pr_value: PR_VALUE,
            default_link_cost: DEFAULT_LINK_COST,
            max_workers: GrindOptions::default().max_workers(),
            link_stamp_timeout: STAMP_TIMEOUT,
            pr_stamp_timeout: STAMP_TIMEOUT,
        }
    }

    /// No stamps emitted and none required. Costs keep their
    /// [`python_1_6_2`](Self::python_1_6_2) values.
    #[must_use]
    pub fn disabled() -> Self {
        Self { enforce: false, enforce_link_requests: false, emit: false, ..Self::python_1_6_2() }
    }

    /// Requires stamps on received announces, path requests and link requests, or
    /// accepts them without one (`Transport.STAMPS_ENFORCED` and `LR_STAMPS_ENFORCED`,
    /// `RNS/Transport.py:192-193`). Emission is unchanged, so `enforce(false)` keeps a
    /// transport reachable by peers that do not stamp while still stamping its own
    /// traffic.
    #[must_use]
    pub fn enforce(mut self, enforce: bool) -> Self {
        self.enforce = enforce;
        self.enforce_link_requests = enforce;
        self
    }

    /// Requires stamps on received link requests only (`Transport.LR_STAMPS_ENFORCED`,
    /// `RNS/Transport.py:193`).
    #[must_use]
    pub fn with_enforce_link_requests(mut self, enforce: bool) -> Self {
        self.enforce_link_requests = enforce;
        self
    }

    /// Stamps outgoing announces, path requests and link requests
    /// (`Transport.STAMP_DESTINATIONS`, `STAMP_PRS` and `STAMP_LRS`,
    /// `RNS/Transport.py:194-196`).
    #[must_use]
    pub fn with_emit(mut self, emit: bool) -> Self {
        self.emit = emit;
        self
    }

    /// Sets the cost a received announce stamp must meet (`Transport.DESTINATION_COST`,
    /// `RNS/Transport.py:200`).
    ///
    /// # Errors
    ///
    /// Rejects NaN and costs outside `0..=STAMP_COST_CAP` with
    /// [`StampPolicyError::InvalidCost`], naming the [`StampCostSetting`]. Python's
    /// `[stamps]` config clamps instead (`RNS/Reticulum.py:555`); rejecting keeps a
    /// mistyped cost from being advertised as the cap.
    pub fn with_destination_cost(mut self, cost: f64) -> Result<Self, StampPolicyError> {
        self.destination_cost = checked_cost(StampCostSetting::DestinationCost, cost)?;
        Ok(self)
    }

    /// Sets the cost a received path request stamp must meet (`Transport.PR_COST`,
    /// `RNS/Transport.py:202`).
    ///
    /// # Errors
    ///
    /// Rejects like [`with_destination_cost`](Self::with_destination_cost).
    pub fn with_pr_cost(mut self, cost: f64) -> Result<Self, StampPolicyError> {
        self.pr_cost = checked_cost(StampCostSetting::PathRequestCost, cost)?;
        Ok(self)
    }

    /// Sets the value outgoing announce stamps are ground to
    /// (`Transport.DESTINATION_VALUE`, `RNS/Transport.py:201`).
    ///
    /// # Errors
    ///
    /// Rejects like [`with_destination_cost`](Self::with_destination_cost).
    pub fn with_destination_value(mut self, value: f64) -> Result<Self, StampPolicyError> {
        self.destination_value = checked_cost(StampCostSetting::DestinationValue, value)?;
        Ok(self)
    }

    /// Sets the value outgoing path request stamps are ground to (`Transport.PR_VALUE`,
    /// `RNS/Transport.py:203`).
    ///
    /// # Errors
    ///
    /// Rejects like [`with_destination_cost`](Self::with_destination_cost).
    pub fn with_pr_value(mut self, value: f64) -> Result<Self, StampPolicyError> {
        self.pr_value = checked_cost(StampCostSetting::PathRequestValue, value)?;
        Ok(self)
    }

    /// Sets the link request cost used when a destination announces none
    /// (`Transport.LR_COST`, `RNS/Transport.py:204`).
    ///
    /// Clamps to `0..=LINK_COST_CAP`, as `Destination.set_link_cost` does
    /// (`RNS/Destination.py:423`).
    ///
    /// # Errors
    ///
    /// Rejects NaN and infinite costs with [`StampPolicyError::InvalidLinkCost`].
    pub fn with_default_link_cost(mut self, cost: f64) -> Result<Self, StampPolicyError> {
        if !cost.is_finite() {
            return Err(StampPolicyError::InvalidLinkCost(cost));
        }
        self.default_link_cost = cost.clamp(0.0, f64::from(LINK_COST_CAP));
        Ok(self)
    }

    /// Grinds stamps on `workers` threads, clamped to 1 through
    /// [`MAX_WORKERS`](super::MAX_WORKERS).
    #[must_use]
    pub fn with_max_workers(mut self, workers: usize) -> Self {
        self.max_workers = clamp_workers(workers);
        self
    }

    /// Gives up grinding a link request stamp after `timeout`
    /// (`Transport.LINK_STAMP_TIMEOUT`, `RNS/Transport.py:205`), raised to at least
    /// [`MIN_STAMP_TIMEOUT`].
    #[must_use]
    pub fn with_link_stamp_timeout(mut self, timeout: Duration) -> Self {
        self.link_stamp_timeout = timeout.max(MIN_STAMP_TIMEOUT);
        self
    }

    /// Gives up grinding a path request stamp after `timeout`
    /// (`Transport.PR_STAMP_TIMEOUT`, `RNS/Transport.py:206`), raised to at least
    /// [`MIN_STAMP_TIMEOUT`].
    #[must_use]
    pub fn with_pr_stamp_timeout(mut self, timeout: Duration) -> Self {
        self.pr_stamp_timeout = timeout.max(MIN_STAMP_TIMEOUT);
        self
    }

    /// Whether received announces and path requests need a stamp
    /// (`Transport.STAMPS_ENFORCED`, `RNS/Transport.py:192`).
    #[must_use]
    pub fn enforces(&self) -> bool {
        self.enforce
    }

    /// Whether received link requests need a stamp (`Transport.LR_STAMPS_ENFORCED`,
    /// `RNS/Transport.py:193`).
    #[must_use]
    pub fn enforces_link_requests(&self) -> bool {
        self.enforce_link_requests
    }

    /// Whether outgoing announces, path requests and link requests are stamped.
    #[must_use]
    pub fn emits(&self) -> bool {
        self.emit
    }

    /// The cost a received announce stamp must meet.
    #[must_use]
    pub fn destination_cost(&self) -> f64 {
        self.destination_cost
    }

    /// The cost a received path request stamp must meet.
    #[must_use]
    pub fn pr_cost(&self) -> f64 {
        self.pr_cost
    }

    /// The value outgoing announce stamps are ground to.
    #[must_use]
    pub fn destination_value(&self) -> f64 {
        self.destination_value
    }

    /// The value outgoing path request stamps are ground to.
    #[must_use]
    pub fn pr_value(&self) -> f64 {
        self.pr_value
    }

    /// The link request cost used when a destination announces none.
    #[must_use]
    pub fn default_link_cost(&self) -> f64 {
        self.default_link_cost
    }

    /// The number of worker threads a stamp grind starts.
    #[must_use]
    pub fn max_workers(&self) -> NonZeroUsize {
        self.max_workers
    }

    /// How long a link request stamp grind may run.
    #[must_use]
    pub fn link_stamp_timeout(&self) -> Duration {
        self.link_stamp_timeout
    }

    /// How long a path request stamp grind may run.
    #[must_use]
    pub fn pr_stamp_timeout(&self) -> Duration {
        self.pr_stamp_timeout
    }
}

fn checked_cost(setting: StampCostSetting, value: f64) -> Result<f64, StampPolicyError> {
    if cost_in_range(value) {
        Ok(value)
    } else {
        Err(StampPolicyError::InvalidCost { setting, value })
    }
}
