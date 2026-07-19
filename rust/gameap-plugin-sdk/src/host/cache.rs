//! `gameap-cache` — the panel's shared TTL cache.

use gameap_proto::gameap::plugin::sdk::cache as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-cache")]
    unsafe extern "C" {
        pub fn get(ptr: u32, size: u32) -> u64;
        pub fn set(ptr: u32, size: u32) -> u64;
        pub fn delete(ptr: u32, size: u32) -> u64;
    }
}

pub fn get(req: &pb::CacheGetRequest) -> Result<pb::CacheGetResponse, HostError> {
    unsafe { host_call(sys::get, req) }
}

pub fn set(req: &pb::CacheSetRequest) -> Result<pb::CacheSetResponse, HostError> {
    unsafe { host_call(sys::set, req) }
}

pub fn delete(req: &pb::CacheDeleteRequest) -> Result<pb::CacheDeleteResponse, HostError> {
    unsafe { host_call(sys::delete, req) }
}
