use std::any::Any;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};

use super::value::stamp_workblock_or_stop;
use super::{stamp_value, target_from_cost, STAMP_COST_CAP};

/// Candidate hashes a stamp worker tries between cancel and deadline checks.
const HASH_BATCH: usize = 1024;
/// Trailing stamp bytes a worker counts through after drawing a random stamp.
const COUNTER_BYTES: usize = 8;
/// Most worker threads a grind starts; larger requests and larger machines are clamped
/// to it.
pub const MAX_WORKERS: usize = 256;

/// Shared flag that stops a running grind; clones observe the same flag.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    /// A token that is not cancelled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stops every grind holding a clone of this token within one batch.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Whether [`cancel`](Self::cancel) has been called on any clone.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Worker count, deadline and cancel token for [`generate_stamp`] and
/// [`generate_stamped_key`](super::generate_stamped_key).
#[derive(Debug, Clone)]
pub struct GrindOptions {
    max_workers: NonZeroUsize,
    deadline: Option<Instant>,
    cancel: CancelToken,
}

impl Default for GrindOptions {
    /// One worker per available CPU clamped to 1 through [`MAX_WORKERS`] (one when the
    /// count cannot be read), no deadline and a fresh cancel token.
    ///
    /// Nothing outside the grind holds that token, so a grind at an unreachable cost
    /// with these options never returns. Set a deadline with
    /// [`with_deadline`](Self::with_deadline), or pass a token with
    /// [`with_cancel`](Self::with_cancel) and keep a clone of it to cancel.
    fn default() -> Self {
        Self {
            max_workers: clamp_workers(
                thread::available_parallelism().map_or(1, NonZeroUsize::get),
            ),
            deadline: None,
            cancel: CancelToken::new(),
        }
    }
}

impl GrindOptions {
    /// Grinds on `workers` threads, clamped to 1 through [`MAX_WORKERS`].
    #[must_use]
    pub fn with_max_workers(mut self, workers: usize) -> Self {
        self.max_workers = clamp_workers(workers);
        self
    }

    /// Gives up with [`GrindOutcome::DeadlineExpired`] once `deadline` passes.
    #[must_use]
    pub fn with_deadline(mut self, deadline: Instant) -> Self {
        self.deadline = Some(deadline);
        self
    }

    /// Gives up with [`GrindOutcome::Cancelled`] once `cancel` is cancelled.
    #[must_use]
    pub fn with_cancel(mut self, cancel: CancelToken) -> Self {
        self.cancel = cancel;
        self
    }

    /// The number of worker threads a grind starts.
    #[must_use]
    pub fn max_workers(&self) -> NonZeroUsize {
        self.max_workers
    }

    /// The deadline set by [`with_deadline`](Self::with_deadline), if any.
    #[must_use]
    pub fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    /// The token a grind with these options watches.
    #[must_use]
    pub fn cancel(&self) -> &CancelToken {
        &self.cancel
    }

    fn should_stop(&self) -> bool {
        self.cancel.is_cancelled()
            || self.deadline.is_some_and(|deadline| Instant::now() >= deadline)
    }

    /// The outcome of a grind that stopped without a result.
    fn stopped<T>(&self) -> GrindOutcome<T> {
        if self.cancel.is_cancelled() {
            GrindOutcome::Cancelled
        } else {
            GrindOutcome::DeadlineExpired
        }
    }
}

pub(super) fn clamp_workers(workers: usize) -> NonZeroUsize {
    NonZeroUsize::new(workers.min(MAX_WORKERS)).unwrap_or(NonZeroUsize::MIN)
}

/// How a grind ended without an error.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum GrindOutcome<T> {
    /// A worker found a result meeting the cost.
    Found(T),
    /// The cancel token was cancelled first.
    Cancelled,
    /// The deadline passed first.
    DeadlineExpired,
}

/// Why a grind could not run to an outcome.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GrindError {
    /// The cost is NaN or outside `0..=STAMP_COST_CAP`. Python raises `ValueError` from
    /// its range guard (`RNS/Stamps.py:332`, `:397`) and, for NaN, from `math.floor` in
    /// `cost_to_fp` (`:338`, `:401`).
    #[error("stamp cost {0} is outside 0..={STAMP_COST_CAP}")]
    InvalidCost(f64),
    /// The operating system refused a worker thread.
    #[error("could not spawn a stamp worker thread")]
    Spawn(#[source] std::io::Error),
    /// A worker thread panicked.
    #[error("a stamp worker thread panicked")]
    WorkerPanicked,
}

/// Length of a generated stamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StampLength {
    /// 14 bytes, the announce, path request and link stamp (`Identity.STAMPLENGTH`,
    /// `RNS/Identity.py:86`).
    Network,
    /// 32 bytes, the interface discovery stamp (`STAMP_SIZE`, `RNS/Stamps.py:49`).
    Discovery,
}

impl StampLength {
    /// The length in bytes.
    #[must_use]
    pub const fn bytes(self) -> usize {
        match self {
            Self::Network => 14,
            Self::Discovery => 32,
        }
    }
}

// A worker writes its counter over the last `COUNTER_BYTES` of a stamp, so no length
// may be shorter.
const _: () = assert!(
    StampLength::Network.bytes() >= COUNTER_BYTES
        && StampLength::Discovery.bytes() >= COUNTER_BYTES
);

/// A random stamp of `length` valid for `material` at `cost`, with its
/// [`stamp_value`] (`RNS/Stamps.py:282-303`, `:331-360`).
///
/// Blocks the calling thread until a worker finds a stamp, the deadline passes or the
/// token is cancelled; run it from `tokio::task::spawn_blocking` or a dedicated thread,
/// never on an async worker. Workers check cancel and deadline every 1024 hashes. The
/// workblock is built once as [`stamp_workblock`](super::stamp_workblock) builds it,
/// growing by 256 bytes per round up to `256 * expand_rounds` bytes; cancel and deadline
/// are also checked before each of its rounds.
///
/// With [`GrindOptions::default`] there is no deadline and no caller-held cancel token,
/// so a grind at an unreachable cost never returns; set a deadline or keep a clone of
/// the token passed to [`GrindOptions::with_cancel`].
///
/// Verify a found stamp with
/// `stamp_valid(&stamp, cost, &stamp_workblock(material, expand_rounds))`.
///
/// # Errors
///
/// [`GrindError::InvalidCost`] for a NaN cost or one outside `0..=STAMP_COST_CAP`,
/// [`GrindError::Spawn`] when no worker thread can start and
/// [`GrindError::WorkerPanicked`] when one panics before any finds a stamp.
pub fn generate_stamp(
    material: &[u8],
    cost: f64,
    expand_rounds: u32,
    length: StampLength,
    options: &GrindOptions,
) -> Result<GrindOutcome<(Vec<u8>, f64)>, GrindError> {
    check_cost(cost)?;
    let target = target_from_cost(cost);
    let Some(workblock) =
        stamp_workblock_or_stop(material, expand_rounds, || options.should_stop())
    else {
        return Ok(options.stopped());
    };
    let prefix = Sha256::new().chain_update(&workblock);
    let outcome = run_workers(options, || {
        let prefix = &prefix;
        // Python draws every candidate from `os.urandom`; a random start counted through
        // keeps stamps unpredictable without a syscall per hash.
        let mut stamp = vec![0_u8; length.bytes()];
        OsRng.fill_bytes(&mut stamp);
        // Cannot underflow: the length assertion above keeps every stamp at least
        // `COUNTER_BYTES` long.
        let counter_at = stamp.len() - COUNTER_BYTES;
        let mut counter = OsRng.next_u64();
        move || {
            for _ in 0..HASH_BATCH {
                counter = counter.wrapping_add(1);
                stamp[counter_at..].copy_from_slice(&counter.to_be_bytes());
                let product: [u8; 32] = prefix.clone().chain_update(&stamp).finalize().into();
                if target.admits(&product) {
                    return Some(stamp.clone());
                }
            }
            None
        }
    })?;
    Ok(match outcome {
        GrindOutcome::Found(stamp) => {
            let value = stamp_value(&workblock, &stamp);
            GrindOutcome::Found((stamp, value))
        }
        GrindOutcome::Cancelled => GrindOutcome::Cancelled,
        GrindOutcome::DeadlineExpired => GrindOutcome::DeadlineExpired,
    })
}

pub(super) fn check_cost(cost: f64) -> Result<(), GrindError> {
    if (0.0..=f64::from(STAMP_COST_CAP)).contains(&cost) {
        Ok(())
    } else {
        Err(GrindError::InvalidCost(cost))
    }
}

/// Runs `options.max_workers()` threads, each looping a batch built by `make_batch` until
/// a batch returns a result, another worker stops, or the token or deadline fires.
///
/// A spawn failure after the first worker started is logged and the grind goes on with
/// the workers already running. Worker panics are logged even when another worker found
/// a result.
pub(super) fn run_workers<T, B>(
    options: &GrindOptions,
    make_batch: impl Fn() -> B + Sync,
) -> Result<GrindOutcome<T>, GrindError>
where
    T: Send,
    B: FnMut() -> Option<T>,
{
    if options.should_stop() {
        return Ok(options.stopped());
    }
    let stop = AtomicBool::new(false);
    thread::scope(|scope| {
        let mut workers = Vec::with_capacity(options.max_workers.get());
        for index in 0..options.max_workers.get() {
            let worker = thread::Builder::new()
                .name(format!("stamp-grind-{index}"))
                .spawn_scoped(scope, || run_worker(options, &stop, &make_batch));
            match worker {
                Ok(worker) => workers.push((index, worker)),
                Err(error) if workers.is_empty() => return Err(GrindError::Spawn(error)),
                Err(error) => {
                    log::warn!(
                        "[stamp] could not spawn worker {index}, grinding on {}: {error}",
                        workers.len()
                    );
                    break;
                }
            }
        }
        let mut found = None;
        let mut panicked = false;
        for (index, worker) in workers {
            match worker.join() {
                Ok(result) => found = found.or(result),
                Err(payload) => {
                    log::error!("[stamp] worker {index} panicked: {}", panic_message(&*payload));
                    panicked = true;
                }
            }
        }
        if let Some(found) = found {
            Ok(GrindOutcome::Found(found))
        } else if panicked {
            Err(GrindError::WorkerPanicked)
        } else {
            Ok(options.stopped())
        }
    })
}

pub(super) fn panic_message(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("non-string panic payload")
}

fn run_worker<T, B: FnMut() -> Option<T>>(
    options: &GrindOptions,
    stop: &AtomicBool,
    make_batch: &impl Fn() -> B,
) -> Option<T> {
    let _stop_others = StopOnExit(stop);
    let mut batch = make_batch();
    while !stop.load(Ordering::Relaxed) && !options.should_stop() {
        if let Some(found) = batch() {
            return Some(found);
        }
    }
    None
}

/// Stops the other workers when one returns or unwinds, so a panic cannot leave them
/// grinding an unreachable cost.
struct StopOnExit<'a>(&'a AtomicBool);

impl Drop for StopOnExit<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}
