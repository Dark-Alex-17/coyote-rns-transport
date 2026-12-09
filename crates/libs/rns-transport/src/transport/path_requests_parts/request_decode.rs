#[derive(Debug, Clone)]
pub struct PathRequest {
    pub destination: AddressHash,
    pub requesting_transport: Option<AddressHash>,
    pub tag_bytes: TagBytes,
    pub stamp_ext: Option<PathRequestStampExt>,
}

impl PathRequest {
    fn decode(data: &[u8], transport_name: &str) -> Option<Self> {
        let Some((request, stamp_ext)) = PathRequestStampExt::split_request(data) else {
            log::warn!(
                "tp({}): ignoring malformed path request: invalid size {}",
                transport_name,
                data.len()
            );
            return None;
        };

        let (destination, rest) = request.split_first_chunk::<ADDRESS_HASH_SIZE>()?;
        let (requesting_transport, tag) = if rest.len() > ADDRESS_HASH_SIZE {
            let (requester, tag) = rest.split_first_chunk::<ADDRESS_HASH_SIZE>()?;
            (Some(AddressHash::new(*requester)), tag)
        } else {
            (None, rest)
        };

        Some(Self {
            destination: AddressHash::new(*destination),
            requesting_transport,
            tag_bytes: tag.into(),
            stamp_ext,
        })
    }

    /// Why the request's stamp does not meet `cost`, or `None` when it does
    /// (`RNS/Transport.py:2200-2230`).
    fn stamp_rejection(&self, cost: f64) -> Option<&'static str> {
        let Some(ext) = self.stamp_ext else {
            return Some("unstamped");
        };
        if ext.stamp().is_none() {
            return Some("unrecognized stamp payload");
        }
        if !ext.validate(self.destination.as_slice(), &self.tag_bytes, cost) {
            return Some("invalid or insufficient stamp");
        }
        None
    }
}
