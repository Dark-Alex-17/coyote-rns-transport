use std::fmt;

use rand_core::OsRng;
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};

use super::grind::{check_cost, run_workers};
use super::{stamp_value, target_from_cost, GrindError, GrindOptions, GrindOutcome};

/// Key attempts a worker makes between cancel and deadline checks.
const KEY_BATCH: usize = 8;

/// An X25519 keypair whose public key is itself a stamp over some material.
///
/// Verify it with `stamp_valid(public_key.as_bytes(), cost, material)` and
/// `stamp_value(material, public_key.as_bytes())` (`RNS/Stamps.py:384-389`). Use it only
/// as an X25519 key, never for Ed25519 signing (`RNS/Stamps.py:391-393`).
pub struct StampedKey {
    secret: StaticSecret,
    public_key: PublicKey,
    value: f64,
}

impl StampedKey {
    /// The private half.
    #[must_use]
    pub fn secret(&self) -> &StaticSecret {
        &self.secret
    }

    /// The public half, which is the stamp.
    #[must_use]
    pub fn public_key(&self) -> &PublicKey {
        &self.public_key
    }

    /// `stamp_value(material, public_key)`.
    #[must_use]
    pub fn value(&self) -> f64 {
        self.value
    }
}

impl fmt::Debug for StampedKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StampedKey")
            .field("public_key", &hex::encode(self.public_key.as_bytes()))
            .field("value", &self.value)
            .finish_non_exhaustive()
    }
}

/// A random X25519 keypair with `sha256(material || public_key)` at or below the target
/// of `cost` (`RNS/Stamps.py:307-326`, `:394-423`).
///
/// Blocks the calling thread like [`generate_stamp`](super::generate_stamp); run it from
/// `tokio::task::spawn_blocking` or a dedicated thread, never on an async worker.
/// Workers check cancel and deadline every 8 keys.
/// `material` is used directly as the workblock with no expansion, so pass
/// `stamp_workblock(material, rounds)` for expanded material. That expansion runs on
/// the caller's thread before the grind starts, outside its cancel token and deadline.
///
/// # Errors
///
/// As [`generate_stamp`](super::generate_stamp).
pub fn generate_stamped_key(
    material: &[u8],
    cost: f64,
    options: &GrindOptions,
) -> Result<GrindOutcome<StampedKey>, GrindError> {
    check_cost(cost)?;
    let target = target_from_cost(cost);
    let prefix = Sha256::new().chain_update(material);
    run_workers(options, || {
        || {
            for _ in 0..KEY_BATCH {
                let secret = StaticSecret::random_from_rng(OsRng);
                let public_key = PublicKey::from(&secret);
                let product: [u8; 32] =
                    prefix.clone().chain_update(public_key.as_bytes()).finalize().into();
                if target.admits(&product) {
                    let value = stamp_value(material, public_key.as_bytes());
                    return Some(StampedKey { secret, public_key, value });
                }
            }
            None
        }
    })
}
