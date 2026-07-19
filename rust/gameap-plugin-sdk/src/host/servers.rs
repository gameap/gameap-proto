//! `gameap-servers` — query and manage game servers.

use gameap_proto::gameap::plugin::sdk::servers as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-servers")]
    unsafe extern "C" {
        pub fn find_servers(ptr: u32, size: u32) -> u64;
        pub fn get_server(ptr: u32, size: u32) -> u64;
        pub fn save_server(ptr: u32, size: u32) -> u64;
        pub fn delete_server(ptr: u32, size: u32) -> u64;
    }
}

pub fn find_servers(req: &pb::FindServersRequest) -> Result<pb::FindServersResponse, HostError> {
    unsafe { host_call(sys::find_servers, req) }
}

pub fn get_server(req: &pb::GetServerRequest) -> Result<pb::GetServerResponse, HostError> {
    unsafe { host_call(sys::get_server, req) }
}

pub fn save_server(req: &pb::SaveServerRequest) -> Result<pb::SaveServerResponse, HostError> {
    unsafe { host_call(sys::save_server, req) }
}

pub fn delete_server(req: &pb::DeleteServerRequest) -> Result<pb::DeleteServerResponse, HostError> {
    unsafe { host_call(sys::delete_server, req) }
}
