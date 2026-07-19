//! `gameap-users` — query panel users.

use gameap_proto::gameap::plugin::sdk::users as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-users")]
    unsafe extern "C" {
        pub fn find_users(ptr: u32, size: u32) -> u64;
        pub fn get_user(ptr: u32, size: u32) -> u64;
    }
}

pub fn find_users(req: &pb::FindUsersRequest) -> Result<pb::FindUsersResponse, HostError> {
    unsafe { host_call(sys::find_users, req) }
}

pub fn get_user(req: &pb::GetUserRequest) -> Result<pb::GetUserResponse, HostError> {
    unsafe { host_call(sys::get_user, req) }
}
