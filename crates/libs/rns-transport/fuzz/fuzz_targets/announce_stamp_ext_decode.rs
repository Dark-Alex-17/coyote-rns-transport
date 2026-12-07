#![no_main]

use libfuzzer_sys::fuzz_target;
use rns_transport::stamp::{
    cost_to_bytes, AnnounceStampExt, ANNOUNCE_EXT_LENGTH, ANNOUNCE_EXT_MARKER, STAMP_COST_CAP,
};

fuzz_target!(|data: &[u8]| {
    let split = AnnounceStampExt::split_app_data(data);
    assert_eq!(split.map(|(_, ext)| ext), AnnounceStampExt::from_app_data(data));
    if let Some((prefix, ext)) = split {
        assert_eq!(prefix.len() + ANNOUNCE_EXT_LENGTH, data.len());
        let block = &data[prefix.len()..];
        assert_eq!(block[0], ANNOUNCE_EXT_MARKER);
        assert_eq!(ext.stamp()[..], block[2..16]);
        assert!(ext.link_cost() <= f64::from(STAMP_COST_CAP));
        assert_eq!(cost_to_bytes(ext.link_cost()), [block[17], block[16]]);
    }
});
