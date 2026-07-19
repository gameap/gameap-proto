//! `gameap-servercontrol` — start/stop/install operations on game servers.

use gameap_proto::gameap::plugin::sdk::servercontrol as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-servercontrol")]
    unsafe extern "C" {
        pub fn start_server(ptr: u32, size: u32) -> u64;
        pub fn stop_server(ptr: u32, size: u32) -> u64;
        pub fn restart_server(ptr: u32, size: u32) -> u64;
        pub fn update_server(ptr: u32, size: u32) -> u64;
        pub fn install_server(ptr: u32, size: u32) -> u64;
        pub fn reinstall_server(ptr: u32, size: u32) -> u64;
    }
}

pub fn start_server(
    req: &pb::ServerControlRequest,
) -> Result<pb::ServerControlResponse, HostError> {
    unsafe { host_call(sys::start_server, req) }
}

pub fn stop_server(req: &pb::ServerControlRequest) -> Result<pb::ServerControlResponse, HostError> {
    unsafe { host_call(sys::stop_server, req) }
}

pub fn restart_server(
    req: &pb::ServerControlRequest,
) -> Result<pb::ServerControlResponse, HostError> {
    unsafe { host_call(sys::restart_server, req) }
}

pub fn update_server(
    req: &pb::ServerControlRequest,
) -> Result<pb::ServerControlResponse, HostError> {
    unsafe { host_call(sys::update_server, req) }
}

pub fn install_server(
    req: &pb::ServerControlRequest,
) -> Result<pb::ServerControlResponse, HostError> {
    unsafe { host_call(sys::install_server, req) }
}

pub fn reinstall_server(
    req: &pb::ServerControlRequest,
) -> Result<pb::ServerControlResponse, HostError> {
    unsafe { host_call(sys::reinstall_server, req) }
}
