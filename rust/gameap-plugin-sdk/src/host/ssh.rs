//! `gameap-ssh` — SSH connections and remote commands on hosts the plugin names.
//!
//! Requires the `ssh` permission and the panel's `PLUGIN_SSH_ENABLED` switch;
//! when the operator leaves it off the module is not registered at all and the
//! plugin fails to load.

use gameap_proto::gameap::plugin::sdk::ssh as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-ssh")]
    unsafe extern "C" {
        pub fn generate_key_pair(ptr: u32, size: u32) -> u64;
        pub fn connect(ptr: u32, size: u32) -> u64;
        pub fn disconnect(ptr: u32, size: u32) -> u64;
        pub fn exec(ptr: u32, size: u32) -> u64;
        pub fn start_exec(ptr: u32, size: u32) -> u64;
        pub fn get_exec_operation(ptr: u32, size: u32) -> u64;
        pub fn cancel_exec(ptr: u32, size: u32) -> u64;
        pub fn write_file(ptr: u32, size: u32) -> u64;
        pub fn read_file(ptr: u32, size: u32) -> u64;
    }
}

pub fn generate_key_pair(
    req: &pb::GenerateKeyPairRequest,
) -> Result<pb::GenerateKeyPairResponse, HostError> {
    unsafe { host_call(sys::generate_key_pair, req) }
}

pub fn connect(req: &pb::ConnectRequest) -> Result<pb::ConnectResponse, HostError> {
    unsafe { host_call(sys::connect, req) }
}

pub fn disconnect(req: &pb::DisconnectRequest) -> Result<pb::DisconnectResponse, HostError> {
    unsafe { host_call(sys::disconnect, req) }
}

pub fn exec(req: &pb::ExecRequest) -> Result<pb::ExecSyncResponse, HostError> {
    unsafe { host_call(sys::exec, req) }
}

pub fn start_exec(req: &pb::ExecRequest) -> Result<pb::StartExecResponse, HostError> {
    unsafe { host_call(sys::start_exec, req) }
}

pub fn get_exec_operation(
    req: &pb::GetExecOperationRequest,
) -> Result<pb::GetExecOperationResponse, HostError> {
    unsafe { host_call(sys::get_exec_operation, req) }
}

pub fn cancel_exec(req: &pb::CancelExecRequest) -> Result<pb::CancelExecResponse, HostError> {
    unsafe { host_call(sys::cancel_exec, req) }
}

pub fn write_file(req: &pb::WriteFileRequest) -> Result<pb::WriteFileResponse, HostError> {
    unsafe { host_call(sys::write_file, req) }
}

pub fn read_file(req: &pb::ReadFileRequest) -> Result<pb::ReadFileResponse, HostError> {
    unsafe { host_call(sys::read_file, req) }
}
