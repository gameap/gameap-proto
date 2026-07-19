//! `gameap-daemontasks` — query and create daemon tasks.

use gameap_proto::gameap::plugin::sdk::daemontasks as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-daemontasks")]
    unsafe extern "C" {
        pub fn find_daemon_tasks(ptr: u32, size: u32) -> u64;
        pub fn create_daemon_task(ptr: u32, size: u32) -> u64;
    }
}

pub fn find_daemon_tasks(
    req: &pb::FindDaemonTasksRequest,
) -> Result<pb::FindDaemonTasksResponse, HostError> {
    unsafe { host_call(sys::find_daemon_tasks, req) }
}

pub fn create_daemon_task(
    req: &pb::CreateDaemonTaskRequest,
) -> Result<pb::CreateDaemonTaskResponse, HostError> {
    unsafe { host_call(sys::create_daemon_task, req) }
}
