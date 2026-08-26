//! `gameap-secrets` — per-plugin credentials encrypted at rest by the panel.
//!
//! Requires the `secrets` grant: without it every call reports the missing
//! permission in `error` — `set`/`delete` answer `success = false`, `get`
//! answers `found = false` and `list_keys` an empty list.

use gameap_proto::gameap::plugin::sdk::secrets as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-secrets")]
    unsafe extern "C" {
        pub fn get(ptr: u32, size: u32) -> u64;
        pub fn set(ptr: u32, size: u32) -> u64;
        pub fn delete(ptr: u32, size: u32) -> u64;
        pub fn list_keys(ptr: u32, size: u32) -> u64;
    }
}

pub fn get(req: &pb::SecretGetRequest) -> Result<pb::SecretGetResponse, HostError> {
    unsafe { host_call(sys::get, req) }
}

pub fn set(req: &pb::SecretSetRequest) -> Result<pb::SecretSetResponse, HostError> {
    unsafe { host_call(sys::set, req) }
}

pub fn delete(req: &pb::SecretDeleteRequest) -> Result<pb::SecretDeleteResponse, HostError> {
    unsafe { host_call(sys::delete, req) }
}

pub fn list_keys(
    req: &pb::SecretListKeysRequest,
) -> Result<pb::SecretListKeysResponse, HostError> {
    unsafe { host_call(sys::list_keys, req) }
}
