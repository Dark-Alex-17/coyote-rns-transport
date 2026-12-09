use std::fmt;
use std::io::{self, Read};
use std::path::Path;

use rmpv::Value;
use serde::Serialize;

use super::*;
use crate::stamp::stamp_value;

/// `STAMP_FILE_VERSION`, `RNS/Stamps.py:962`.
const STAMP_FILE_VERSION: u8 = 1;

/// The largest stamp file read. Python's file is 60 bytes; a larger one is not read
/// into memory.
const MAX_STAMP_FILE_BYTES: u64 = 1024;

/// A stamp file as Python writes it (`RNS/Stamps.py:987-988`), fields in its key order.
#[derive(Serialize)]
struct StampFile<'a> {
    v: u8,
    #[serde(with = "serde_bytes")]
    stamp: &'a [u8],
    value: f64,
    generated: f64,
}

/// Why a stamp file was not adopted. Python drops a wrong version silently and a bad
/// stamp at debug (`RNS/Stamps.py:1005-1016`); here each is a warning, since a newly
/// ground stamp replaces the file.
enum Discard {
    Version(Option<Value>),
    Length(usize),
    /// Not a regular file, too large, not exactly one msgpack map, a stamp missing or
    /// not msgpack bin, or an I/O error other than a missing file.
    Unreadable(String),
    Below {
        value: f64,
        required: f64,
    },
}

impl fmt::Display for Discard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version(Some(v)) => write!(f, "file version {v} is not {STAMP_FILE_VERSION}"),
            Self::Version(None) => write!(f, "file has no version"),
            Self::Length(len) => {
                write!(f, "stamp is {len} bytes, not {}", StampLength::Network.bytes())
            }
            Self::Unreadable(error) => write!(f, "file unreadable: {error}"),
            Self::Below { value, required } => {
                write!(f, "stamp value {value} is below the required {required}")
            }
        }
    }
}

enum Loaded {
    Absent,
    Found(AnnounceStamp),
    Discarded(Discard),
}

/// The bytes of a stamp file for `stamp` at `value`, generated at `generated` seconds
/// since the epoch.
pub(in crate::transport) fn encode_stamp_file(
    stamp: &AnnounceStamp,
    value: f64,
    generated: f64,
) -> Result<Vec<u8>, rmp_serde::encode::Error> {
    rmp_serde::to_vec_named(&StampFile { v: STAMP_FILE_VERSION, stamp, value, generated })
}

/// `<root>/stamps/<hex>.dstamp`, as `RNS/Stamps.py:964-978` names it.
fn stamp_file_path(root: &Path, address: AddressHash) -> PathBuf {
    root.join("stamps").join(format!("{}.dstamp", address.to_hex_string()))
}

/// The file's bytes, refused past `MAX_STAMP_FILE_BYTES`. Anything but a regular file is
/// refused before it is opened, as `RNS/Stamps.py:1001` checks `os.path.isfile`, since
/// opening a FIFO would block the thread. The length is checked again on the open handle
/// and the read is bounded too, so a file that grows meanwhile is still not read past
/// the cap.
fn read_capped(path: &Path) -> Result<Vec<u8>, Loaded> {
    let failed = |error: io::Error| match error.kind() {
        io::ErrorKind::NotFound => Loaded::Absent,
        _ => Loaded::Discarded(Discard::Unreadable(error.to_string())),
    };
    if !std::fs::metadata(path).map_err(failed)?.is_file() {
        return Err(Loaded::Discarded(Discard::Unreadable("not a regular file".to_owned())));
    }
    let file = std::fs::File::open(path).map_err(failed)?;
    let len = file.metadata().map_err(failed)?.len();
    if len > MAX_STAMP_FILE_BYTES {
        return Err(Loaded::Discarded(Discard::Unreadable(format!(
            "file is {len} bytes, over the {MAX_STAMP_FILE_BYTES} byte limit"
        ))));
    }
    let mut bytes = Vec::new();
    file.take(MAX_STAMP_FILE_BYTES).read_to_end(&mut bytes).map_err(failed)?;
    Ok(bytes)
}

fn read_stamp_file(path: &Path) -> Loaded {
    match read_capped(path).map(|bytes| decode_stamp_file(&bytes)) {
        Ok(Ok(stamp)) => Loaded::Found(stamp),
        Ok(Err(discard)) => Loaded::Discarded(discard),
        Err(loaded) => loaded,
    }
}

/// The stamp of a stamp file, checked as `RNS/Stamps.py:1004-1011` does. The stored
/// `value` is not trusted: it is recomputed from the stamp, as `RNS/Stamps.py:1013` does.
fn decode_stamp_file(bytes: &[u8]) -> Result<AnnounceStamp, Discard> {
    let unreadable = |reason: &str| Discard::Unreadable(reason.to_owned());
    let mut rest = bytes;
    let entry = rmpv::decode::read_value(&mut rest)
        .map_err(|error| Discard::Unreadable(error.to_string()))?;
    if !rest.is_empty() {
        return Err(unreadable("trailing bytes after the msgpack value"));
    }
    let Value::Map(entries) = entry else {
        return Err(unreadable("not a msgpack map"));
    };
    // The last of duplicate keys wins, as in the dict `msgpack.unpackb` builds.
    let field = |name: &str| {
        entries.iter().rev().find(|(key, _)| key.as_str() == Some(name)).map(|(_, value)| value)
    };
    let v = field("v");
    // Python compares with `!=` (`RNS/Stamps.py:1005`), so a float 1.0 is version 1 too.
    if v.and_then(Value::as_f64) != Some(f64::from(STAMP_FILE_VERSION)) {
        return Err(Discard::Version(v.cloned()));
    }
    let stamp = match field("stamp") {
        Some(Value::Binary(stamp)) => stamp,
        Some(_) => return Err(unreadable("stamp is not msgpack bin")),
        None => return Err(unreadable("no stamp")),
    };
    AnnounceStamp::try_from(stamp.as_slice()).map_err(|_| Discard::Length(stamp.len()))
}

impl AnnounceEmitter {
    /// The stamp stored for `destination` under the storage root, set on it when it still
    /// reaches the destination's target value. Python loads it at construction
    /// (`RNS/Destination.py:211-216`) and again before a grind (`:270-271`); here it is
    /// loaded only before a grind.
    #[deny(clippy::await_holding_invalid_type)]
    pub(in crate::transport) async fn load_stored_stamp(
        &self,
        destination: &Arc<Mutex<SingleInputDestination>>,
        address: AddressHash,
        material: &[u8],
    ) -> Option<AnnounceStamp> {
        let path = stamp_file_path(self.storage_path.as_deref()?, address);
        let read_path = path.clone();
        let loaded = match tokio::task::spawn_blocking(move || read_stamp_file(&read_path)).await {
            Ok(loaded) => loaded,
            Err(error) => {
                log::warn!(
                    "tp({}): stamp file load dst={} at {} did not finish: {error}",
                    self.name,
                    address.short(),
                    path.display()
                );
                return None;
            }
        };
        let discard = match loaded {
            Loaded::Absent => {
                log::debug!(
                    "tp({}): no stored stamp dst={} at {}",
                    self.name,
                    address.short(),
                    path.display()
                );
                return None;
            }
            Loaded::Found(stamp) => {
                let set = {
                    let mut destination = destination.lock().await;
                    destination.set_stamp(stamp).map_err(|_| destination.target_value())
                };
                match set {
                    Ok(()) => {
                        log::debug!(
                            "tp({}): loaded stored stamp with value {} dst={} from {}",
                            self.name,
                            stamp_value(material, &stamp),
                            address.short(),
                            path.display()
                        );
                        return Some(stamp);
                    }
                    Err(required) => {
                        Discard::Below { value: stamp_value(material, &stamp), required }
                    }
                }
            }
            Loaded::Discarded(discard) => discard,
        };
        log::warn!(
            "tp({}): stored stamp dst={} at {} discarded, {discard}; grinding a new one",
            self.name,
            address.short(),
            path.display()
        );
        None
    }

    /// Writes `stamp` to the storage root, as `RNS/Destination.py:282` does after a grind.
    /// A failed write leaves the stamp in memory only.
    #[deny(clippy::await_holding_invalid_type)]
    pub(in crate::transport) async fn store_stamp(
        &self,
        address: AddressHash,
        stamp: AnnounceStamp,
        value: f64,
    ) {
        let Some(root) = self.storage_path.as_deref() else {
            return;
        };
        let path = stamp_file_path(root, address);
        let write_path = path.clone();
        let written = tokio::task::spawn_blocking(move || {
            let bytes = encode_stamp_file(&stamp, value, now_secs())
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
            rns_core::secure_storage::atomic_write_private(&write_path, &bytes)
        })
        .await;
        let error = match written {
            Ok(Ok(())) => return,
            Ok(Err(error)) => error.to_string(),
            Err(error) => error.to_string(),
        };
        log::warn!(
            "tp({}): stamp dst={} not stored at {}: {error}",
            self.name,
            address.short(),
            path.display()
        );
    }
}
