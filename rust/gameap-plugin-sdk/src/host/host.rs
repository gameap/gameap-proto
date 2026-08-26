//! `gameap-host` — introspection of the plugin itself and the panel it runs on.
//!
//! Open to every plugin (no grant, no rate limit). `get_grants` and `get_config`
//! are read live from the panel database, so a plugin can pick up a permission
//! or configuration change without a reload; `report_status` feeds the health
//! badge in the admin UI and the `gameap_plugin_health` metric of the answering
//! panel instance. During a transient load (the upload dry-run) `get_config`
//! answers `found = false` and `report_status` answers `accepted = false`.
//!
//! Requires a panel that provides the module (4.5+); on older panels the plugin
//! fails to load with an unknown-import error, so keep these calls out of plugins
//! that must run there.

use gameap_proto::gameap::plugin::sdk::host as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-host")]
    unsafe extern "C" {
        pub fn get_grants(ptr: u32, size: u32) -> u64;
        pub fn get_config(ptr: u32, size: u32) -> u64;
        pub fn get_host_info(ptr: u32, size: u32) -> u64;
        pub fn report_status(ptr: u32, size: u32) -> u64;
    }
}

/// The permissions the operator granted this plugin (`listen_events`, `files`, …).
pub fn get_grants(req: &pb::GetGrantsRequest) -> Result<pb::GetGrantsResponse, HostError> {
    unsafe { host_call(sys::get_grants, req) }
}

/// The effective configuration — the same map `initialize` received: schema
/// defaults overlaid by the operator's values, secrets decrypted.
pub fn get_config(req: &pb::GetConfigRequest) -> Result<pb::GetConfigResponse, HostError> {
    unsafe { host_call(sys::get_config, req) }
}

/// Panel version, plugin API version, the host modules instantiated for this
/// plugin and the id of the answering panel instance.
pub fn get_host_info(
    req: &pb::GetHostInfoRequest,
) -> Result<pb::GetHostInfoResponse, HostError> {
    unsafe { host_call(sys::get_host_info, req) }
}

/// Publishes the plugin's self-diagnosis. The message is truncated to 512 bytes
/// and the details to 16 entries (keys 64 bytes, values 256 bytes).
pub fn report_status(
    req: &pb::ReportStatusRequest,
) -> Result<pb::ReportStatusResponse, HostError> {
    unsafe { host_call(sys::report_status, req) }
}
