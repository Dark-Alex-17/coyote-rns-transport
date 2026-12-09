#![no_main]

use libfuzzer_sys::fuzz_target;
use rns_transport::resource::ResourceRequest;

fuzz_target!(|data: &[u8]| {
    if let Ok(request) = ResourceRequest::decode(data) {
        let again = ResourceRequest::decode(&request.encode()).expect("re-encoded request decodes");
        assert_eq!(again, request);
    }
});
