//! `gameap-serversettings` — read and write per-server settings.

use gameap_proto::gameap::plugin::sdk::serversettings as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-serversettings")]
    unsafe extern "C" {
        pub fn find_server_settings(ptr: u32, size: u32) -> u64;
        pub fn save_server_setting(ptr: u32, size: u32) -> u64;
    }
}

pub fn find_server_settings(
    req: &pb::FindServerSettingsRequest,
) -> Result<pb::FindServerSettingsResponse, HostError> {
    unsafe { host_call(sys::find_server_settings, req) }
}

pub fn save_server_setting(
    req: &pb::SaveServerSettingRequest,
) -> Result<pb::SaveServerSettingResponse, HostError> {
    unsafe { host_call(sys::save_server_setting, req) }
}
