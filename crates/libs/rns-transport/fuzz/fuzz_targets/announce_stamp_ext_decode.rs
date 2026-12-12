#![no_main]

use libfuzzer_sys::fuzz_target;
use rns_transport::stamp::{
    cost_from_bytes, cost_to_bytes, AnnounceStampExt, StampLength, ANNOUNCE_EXT_LENGTH,
    ANNOUNCE_EXT_MARKER, STAMP_COST_CAP,
};

const LINK_COST_FRACTION: usize = ANNOUNCE_EXT_LENGTH - 2;
const LINK_COST_INTEGER: usize = ANNOUNCE_EXT_LENGTH - 1;
const STAMP_START: usize = LINK_COST_FRACTION - StampLength::Network.bytes();
const EXTENDED_FLAG: u8 = 0x80;

fuzz_target!(|data: &[u8]| {
    match AnnounceStampExt::split_app_data(data) {
        Some((prefix, ext)) => {
            assert_eq!(prefix.len() + ANNOUNCE_EXT_LENGTH, data.len());
            let block = &data[prefix.len()..];
            assert_eq!(block[0], ANNOUNCE_EXT_MARKER);
            assert_eq!(block[LINK_COST_INTEGER] & EXTENDED_FLAG, 0);
            assert_eq!(ext.stamp()[..], block[STAMP_START..LINK_COST_FRACTION]);
            assert_eq!(
                cost_to_bytes(ext.link_cost()),
                [block[LINK_COST_INTEGER], block[LINK_COST_FRACTION]]
            );
        }
        None if data.len() >= ANNOUNCE_EXT_LENGTH => {
            let block = &data[data.len() - ANNOUNCE_EXT_LENGTH..];
            let anchor = block[LINK_COST_INTEGER];
            let link_cost = cost_from_bytes([anchor & !EXTENDED_FLAG, block[LINK_COST_FRACTION]]);
            assert!(
                block[0] != ANNOUNCE_EXT_MARKER
                    || anchor & EXTENDED_FLAG != 0
                    || link_cost > f64::from(STAMP_COST_CAP),
                "a known-format block was reported unstamped"
            );
        }
        None => {}
    }
});
