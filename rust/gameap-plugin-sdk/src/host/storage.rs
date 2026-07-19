//! `gameap-storage` — persistent per-plugin key/value storage.

use gameap_proto::gameap::plugin::sdk::storage as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-storage")]
    unsafe extern "C" {
        pub fn get(ptr: u32, size: u32) -> u64;
        pub fn set(ptr: u32, size: u32) -> u64;
        pub fn delete(ptr: u32, size: u32) -> u64;
        pub fn list(ptr: u32, size: u32) -> u64;
    }
}

pub fn get(req: &pb::StorageGetRequest) -> Result<pb::StorageGetResponse, HostError> {
    unsafe { host_call(sys::get, req) }
}

pub fn set(req: &pb::StorageSetRequest) -> Result<pb::StorageSetResponse, HostError> {
    unsafe { host_call(sys::set, req) }
}

pub fn delete(req: &pb::StorageDeleteRequest) -> Result<pb::StorageDeleteResponse, HostError> {
    unsafe { host_call(sys::delete, req) }
}

pub fn list(req: &pb::StorageListRequest) -> Result<pb::StorageListResponse, HostError> {
    unsafe { host_call(sys::list, req) }
}
