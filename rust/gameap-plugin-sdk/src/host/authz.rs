//! `gameap-authz` — read-only permission checks (RBAC) for the acting user.
//!
//! `CanResponse.error` being set means the check could not be performed;
//! `allowed` is `false` in that case and must not be read as a denial decision.

use gameap_proto::gameap::plugin::sdk::authz as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-authz")]
    unsafe extern "C" {
        pub fn can(ptr: u32, size: u32) -> u64;
        pub fn can_one_of(ptr: u32, size: u32) -> u64;
        pub fn can_for_entity(ptr: u32, size: u32) -> u64;
        pub fn can_any_for_entity(ptr: u32, size: u32) -> u64;
        pub fn get_user_roles(ptr: u32, size: u32) -> u64;
    }
}

/// Reports whether the user holds ALL of the listed abilities globally.
pub fn can(req: &pb::CanRequest) -> Result<pb::CanResponse, HostError> {
    unsafe { host_call(sys::can, req) }
}

/// Reports whether the user holds AT LEAST ONE of the listed abilities globally.
pub fn can_one_of(req: &pb::CanRequest) -> Result<pb::CanResponse, HostError> {
    unsafe { host_call(sys::can_one_of, req) }
}

/// Reports whether the user holds ALL of the listed abilities for the given entity.
pub fn can_for_entity(req: &pb::CanForEntityRequest) -> Result<pb::CanResponse, HostError> {
    unsafe { host_call(sys::can_for_entity, req) }
}

/// Reports whether the user holds AT LEAST ONE of the listed abilities for the given entity.
pub fn can_any_for_entity(req: &pb::CanForEntityRequest) -> Result<pb::CanResponse, HostError> {
    unsafe { host_call(sys::can_any_for_entity, req) }
}

/// Returns the names of the roles assigned to the user.
pub fn get_user_roles(
    req: &pb::GetUserRolesRequest,
) -> Result<pb::GetUserRolesResponse, HostError> {
    unsafe { host_call(sys::get_user_roles, req) }
}
