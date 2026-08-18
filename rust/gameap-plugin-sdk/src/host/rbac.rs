//! `gameap-rbac` — role and permission management (the write side of the panel's
//! RBAC; read-only checks for the acting user live in [`super::authz`]).

use gameap_proto::gameap::plugin::sdk::rbac as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-rbac")]
    unsafe extern "C" {
        pub fn set_user_roles(ptr: u32, size: u32) -> u64;
        pub fn allow_user_abilities_for_entity(ptr: u32, size: u32) -> u64;
        pub fn revoke_or_forbid_user_abilities_for_entity(ptr: u32, size: u32) -> u64;
        pub fn get_roles(ptr: u32, size: u32) -> u64;
        pub fn save_role(ptr: u32, size: u32) -> u64;
        pub fn delete_role(ptr: u32, size: u32) -> u64;
        pub fn get_permissions(ptr: u32, size: u32) -> u64;
        pub fn get_roles_for_entity(ptr: u32, size: u32) -> u64;
        pub fn assign_roles_for_entity(ptr: u32, size: u32) -> u64;
        pub fn clear_roles_for_entity(ptr: u32, size: u32) -> u64;
        pub fn allow(ptr: u32, size: u32) -> u64;
        pub fn forbid(ptr: u32, size: u32) -> u64;
        pub fn revoke(ptr: u32, size: u32) -> u64;
    }
}

/// Replaces the user's role set. Every name must already exist.
pub fn set_user_roles(req: &pb::SetUserRolesRequest) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::set_user_roles, req) }
}

/// Grants the user the listed abilities scoped to one entity.
pub fn allow_user_abilities_for_entity(
    req: &pb::UserAbilitiesRequest,
) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::allow_user_abilities_for_entity, req) }
}

/// Removes the user's direct grants and, when the abilities are still reachable
/// through a role, records an explicit denial.
pub fn revoke_or_forbid_user_abilities_for_entity(
    req: &pb::UserAbilitiesRequest,
) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::revoke_or_forbid_user_abilities_for_entity, req) }
}

/// Returns all roles.
pub fn get_roles(req: &pb::GetRolesRequest) -> Result<pb::GetRolesResponse, HostError> {
    unsafe { host_call(sys::get_roles, req) }
}

/// Creates a role when `role.id` is 0, updates it otherwise. The stored role,
/// including its assigned id, comes back in the response.
pub fn save_role(req: &pb::SaveRoleRequest) -> Result<pb::SaveRoleResponse, HostError> {
    unsafe { host_call(sys::save_role, req) }
}

/// Removes the role along with its assignments and its own permissions. Deleting a
/// role that does not exist is not an error.
pub fn delete_role(req: &pb::DeleteRoleRequest) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::delete_role, req) }
}

/// Returns the permission rows attached directly to the entity — for a role, the
/// abilities that role grants.
pub fn get_permissions(req: &pb::EntityRequest) -> Result<pb::GetPermissionsResponse, HostError> {
    unsafe { host_call(sys::get_permissions, req) }
}

/// Returns the role assignments of the entity.
pub fn get_roles_for_entity(
    req: &pb::EntityRequest,
) -> Result<pb::GetRolesForEntityResponse, HostError> {
    unsafe { host_call(sys::get_roles_for_entity, req) }
}

/// Adds role assignments; it does not replace existing ones. Pair it with
/// [`clear_roles_for_entity`] to replace.
pub fn assign_roles_for_entity(req: &pb::AssignRolesRequest) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::assign_roles_for_entity, req) }
}

/// Removes all role assignments of the entity.
pub fn clear_roles_for_entity(req: &pb::EntityRequest) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::clear_roles_for_entity, req) }
}

/// Grants the listed abilities to the entity.
pub fn allow(req: &pb::AbilitiesRequest) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::allow, req) }
}

/// Records explicit denials of the listed abilities for the entity.
pub fn forbid(req: &pb::AbilitiesRequest) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::forbid, req) }
}

/// Removes the entity's direct grants (or denials) of the listed abilities.
pub fn revoke(req: &pb::AbilitiesRequest) -> Result<pb::Result, HostError> {
    unsafe { host_call(sys::revoke, req) }
}
