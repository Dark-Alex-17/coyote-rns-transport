use tokio_util::sync::CancellationToken;

use crate::stamp::{
    generate_stamp, CancelToken, GrindOptions, GrindOutcome, StampLength, StampPolicy,
};

use super::announce_emit::CancelGrindOnDrop;

/// The tag a path request for one destination carries: `tag` cut to a hash's length, or a
/// random one (`RNS/Transport.py:3920-3921`). A stamped request picks it before the grind,
/// since the stamp covers it.
pub fn request_tag(tag: Option<TagBytes>) -> TagBytes {
    let mut tag = tag.unwrap_or_else(create_random_tag);
    tag.truncate(ADDRESS_HASH_SIZE);
    tag
}

/// The stamp block for a path request for `destination` with `tag`, ground at the
/// policy's path request value over `destination || tag` (`RNS/Transport.py:4234-4252`).
///
/// The grind runs on the blocking pool and gives up after the policy's path request stamp
/// timeout (`Transport.PR_STAMP_TIMEOUT`, `RNS/Transport.py:4243-4246`); a timeout too
/// long for the clock sets no deadline. A transport cancel stops it. `None` means the
/// request must not be sent (`RNS/Transport.py:4254-4258`).
pub async fn ground_path_request_ext(
    policy: &StampPolicy,
    cancel: &CancellationToken,
    destination: &AddressHash,
    tag: &[u8],
    name: &str,
) -> Option<PathRequestStampExt> {
    let material = [destination.as_slice(), tag].concat();
    let value = policy.pr_value();
    let timeout = policy.pr_stamp_timeout();
    let grind_cancel = CancelToken::new();
    let _cancel_grind = CancelGrindOnDrop(grind_cancel.clone());
    let mut options = GrindOptions::default()
        .with_max_workers(policy.max_workers().get())
        .with_cancel(grind_cancel.clone());
    if let Some(deadline) = std::time::Instant::now().checked_add(timeout) {
        options = options.with_deadline(deadline);
    }
    let mut handle = tokio::task::spawn_blocking(move || {
        generate_stamp(&material, value, 0, StampLength::Network, &options)
    });
    let finished = tokio::select! {
        biased;
        _ = cancel.cancelled() => None,
        joined = &mut handle => Some(joined),
    };
    let joined = match finished {
        Some(joined) => joined,
        None => {
            grind_cancel.cancel();
            handle.await
        }
    };
    let stamp = match joined {
        Ok(Ok(GrindOutcome::Found((stamp, _value)))) => stamp,
        Ok(Ok(GrindOutcome::Cancelled)) => {
            log::debug!(
                "tp({name}): path request stamp dst={} cancelled, path request not sent",
                destination.short()
            );
            return None;
        }
        Ok(Ok(GrindOutcome::DeadlineExpired)) => {
            log::warn!(
                "tp({name}): path request stamp dst={} not generated within {timeout:?}, path request not sent",
                destination.short()
            );
            return None;
        }
        Ok(Err(error)) => {
            log::warn!(
                "tp({name}): path request stamp dst={} failed, path request not sent: {error}",
                destination.short()
            );
            return None;
        }
        Err(error) => {
            log::warn!(
                "tp({name}): path request stamp task dst={} failed, path request not sent: {error}",
                destination.short()
            );
            return None;
        }
    };
    match <[u8; StampLength::Network.bytes()]>::try_from(stamp) {
        Ok(stamp) => Some(PathRequestStampExt::new(stamp)),
        Err(stamp) => {
            log::warn!(
                "tp({name}): path request stamp dst={} has {} bytes, not 14, path request not sent",
                destination.short(),
                stamp.len()
            );
            None
        }
    }
}
