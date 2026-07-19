//! `gameap-crypto` — randomness and Argon2 hashing provided by the panel.

use gameap_proto::gameap::plugin::sdk::crypto as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-crypto")]
    unsafe extern "C" {
        pub fn random_uint64(ptr: u32, size: u32) -> u64;
        pub fn random_string(ptr: u32, size: u32) -> u64;
        pub fn argon2_hash(ptr: u32, size: u32) -> u64;
        pub fn argon2_verify(ptr: u32, size: u32) -> u64;
    }
}

pub fn random_uint64(req: &pb::RandomUint64Request) -> Result<pb::RandomUint64Response, HostError> {
    unsafe { host_call(sys::random_uint64, req) }
}

pub fn random_string(req: &pb::RandomStringRequest) -> Result<pb::RandomStringResponse, HostError> {
    unsafe { host_call(sys::random_string, req) }
}

pub fn argon2_hash(req: &pb::Argon2HashRequest) -> Result<pb::Argon2HashResponse, HostError> {
    unsafe { host_call(sys::argon2_hash, req) }
}

pub fn argon2_verify(req: &pb::Argon2VerifyRequest) -> Result<pb::Argon2VerifyResponse, HostError> {
    unsafe { host_call(sys::argon2_verify, req) }
}
