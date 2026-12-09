#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RnsError {
    #[error("allocation failed")]
    OutOfMemory,
    #[error("invalid argument")]
    InvalidArgument,
    #[error("signature verification failed")]
    IncorrectSignature,
    #[error("hash verification failed")]
    IncorrectHash,
    #[error("cryptographic operation failed")]
    CryptoError,
    #[error("invalid packet")]
    PacketError,
    #[error("connection failed")]
    ConnectionError,
    #[error("resource reader failed: {0}")]
    ResourceReader(#[source] std::io::Error),
    /// A link request to a destination the path table does not know, on a
    /// transport whose `broadcast` is off, is not sent. `RNS/Transport.py:1383`
    /// routes an outbound packet through the path table and `:1443` otherwise
    /// broadcasts it on every outgoing interface; this crate only broadcasts
    /// when `broadcast` is on and drops the packet as `DroppedNoRoute` when it
    /// is not.
    #[error("no path to destination")]
    NoPath,
    /// A `SharedInstanceEndpoint::Tcp` whose address is not loopback is
    /// refused by `Transport::attach_shared_instance` unless the caller set
    /// `SharedInstanceOptions::allow_remote_endpoint`. Python's
    /// `LocalClientInterface` connects to `127.0.0.1` only
    /// (`RNS/Interfaces/LocalInterface.py:109`); `[::1]` and
    /// `[::ffff:127.0.0.1]` count as loopback here.
    #[error("shared instance endpoint is not a loopback address")]
    SharedInstanceEndpointNotLoopback,
    /// Fork-only: `Transport::attach_shared_instance` saw no served connect
    /// within `SharedInstanceOptions::with_first_connect_timeout`, or the
    /// attach's consumer ended first (a stop, detach or `stop_interface`
    /// during the wait), and it detached again. Python's `LocalClientInterface`
    /// keeps dialing in the background instead
    /// (`RNS/Interfaces/LocalInterface.py:159-167`).
    #[error("shared instance did not connect before the first-connect wait ended")]
    SharedInstanceConnectTimeout,
    /// An announce, or a path response not answered from the destination's tag cache,
    /// was built with `Destination::set_emit_stamp(true)` before the destination held a
    /// stamp. Python grinds one first and cancels the announce when that fails
    /// (`RNS/Destination.py:366-369`). `Transport::try_send_announce` waits for the
    /// transport's grind instead and returns this only when it ended without a stamp, the
    /// transport stopped first, or the transport's policy does not emit and so grinds
    /// nothing; `Transport::send_announce` logs it at debug. A destination announced
    /// without a transport gets its stamp from `Destination::set_stamp`.
    /// `Transport::link` and `Transport::restart_link` return it when the link request
    /// key could not be ground within the policy's link stamp timeout, or the transport
    /// stopped first; nothing was sent.
    #[error("announce stamp unavailable")]
    StampUnavailable,
    /// `Destination::set_stamp` was given a stamp that is not valid for the
    /// destination's stamp material at its target value (`Destination.stamp_material`
    /// and `target_value`, `RNS/Destination.py:399-407`). Python grinds its own stamp and
    /// has no such refusal.
    #[error("announce stamp is not valid at the destination's target value")]
    InvalidStamp,
    /// An announce whose packet, once a transport inserts its 16-byte id, would be
    /// `size` bytes, over `max`. Python refuses a HEADER_1 announce whose length plus
    /// the 16-byte transport id exceeds the 500-byte MTU (`RNS/Packet.py:240-243`).
    #[error("announce packet of {size} bytes with a transport id exceeds {max} bytes")]
    #[non_exhaustive]
    AnnounceTooLarge {
        /// The packet length with a transport id inserted.
        size: usize,
        /// The largest such length this crate builds.
        max: usize,
    },
    /// An announce requested in the same whole second as the destination's last announce or
    /// path response is deferred by 2.5 s; one requested while such an announce is already
    /// deferred is dropped with this error (`RNS/Destination.py:299-311`). It is benign: the
    /// deferred announce still goes out.
    #[error("timebase-equivalent announce dropped, one is already deferred")]
    AnnounceThrottled,
}
