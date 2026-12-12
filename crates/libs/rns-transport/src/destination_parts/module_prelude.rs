use crate::{
    destination::request::{PathHash, RegisteredHandler, RequestAllow, RequestHandler},
    error::RnsError,
    hash::{AddressHash, Hash, ADDRESS_HASH_SIZE},
    identity::{EmptyIdentity, HashIdentity, Identity, PrivateIdentity, PUBLIC_KEY_LENGTH},
    packet::{
        self, ContextFlag, DestinationType, Header, HeaderType, IfacFlag, Packet, PacketContext,
        PacketDataBuffer, PacketType, PropagationType,
    },
    ratchets::{decrypt_with_identity, now_secs},
    stamp::{
        cost_in_range, quantize_cost, stamp_valid, stamp_value, AnnounceStampExt, StampLength,
        ANNOUNCE_EXT_LENGTH, DEFAULT_LINK_COST, DESTINATION_COST, DESTINATION_VALUE,
        LINK_COST_CAP, STAMP_COST_CAP,
    },
};

use core::{fmt, marker::PhantomData};

use ed25519_dalek::{Signature, SigningKey, VerifyingKey, SIGNATURE_LENGTH};

use rand_core::CryptoRngCore;

use sha2::Digest;

use std::collections::{BTreeMap, HashMap, VecDeque};

use std::path::Path;

use std::sync::Arc;

use std::time::Instant;

use x25519_dalek::PublicKey;
