#![no_main]

use libfuzzer_sys::fuzz_target;
use rns_transport::stamp::{
    PathRequestStampExt, PATH_REQUEST_EXT_MARKER, PATH_REQUEST_LEGACY_LENGTH, PATH_REQUEST_LENGTH,
    PATH_REQUEST_STAMPED_LENGTH,
};

const STAMP_START: usize = PATH_REQUEST_LENGTH + 2;

fuzz_target!(|data: &[u8]| {
    let accepted = matches!(
        data.len(),
        PATH_REQUEST_LEGACY_LENGTH | PATH_REQUEST_LENGTH | PATH_REQUEST_STAMPED_LENGTH
    );
    match PathRequestStampExt::split_request(data) {
        Some((request, ext)) => {
            assert!(accepted, "a {}-byte request was split", data.len());
            match ext {
                Some(ext) => {
                    assert_eq!(data.len(), PATH_REQUEST_STAMPED_LENGTH);
                    assert_eq!(request, &data[..PATH_REQUEST_LENGTH]);
                    assert_eq!(ext.to_bytes()[..], data[PATH_REQUEST_LENGTH..]);
                    let marked = data[PATH_REQUEST_LENGTH] == PATH_REQUEST_EXT_MARKER;
                    assert_eq!(
                        ext.stamp().map(|stamp| &stamp[..]),
                        marked.then(|| &data[STAMP_START..])
                    );
                }
                None => {
                    assert_ne!(data.len(), PATH_REQUEST_STAMPED_LENGTH);
                    assert_eq!(request, data);
                }
            }
        }
        None => assert!(!accepted, "a {}-byte request was refused", data.len()),
    }
});
