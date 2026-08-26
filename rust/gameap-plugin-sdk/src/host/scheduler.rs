//! `gameap-scheduler` — the panel's task scheduler.
//!
//! Tasks registered here fire back into the plugin through the
//! [`ScheduledTaskHandler`](crate::ScheduledTaskHandler) guest service.

use gameap_proto::gameap::plugin::sdk::scheduler as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-scheduler")]
    unsafe extern "C" {
        pub fn add_task(ptr: u32, size: u32) -> u64;
        pub fn remove_task(ptr: u32, size: u32) -> u64;
        pub fn list_tasks(ptr: u32, size: u32) -> u64;
    }
}

/// Registers a task or, when the name is already registered by this plugin,
/// replaces its definition (upsert).
pub fn add_task(req: &pb::AddTaskRequest) -> Result<pb::AddTaskResponse, HostError> {
    unsafe { host_call(sys::add_task, req) }
}

/// Removes a task previously registered by this plugin.
pub fn remove_task(req: &pb::RemoveTaskRequest) -> Result<pb::RemoveTaskResponse, HostError> {
    unsafe { host_call(sys::remove_task, req) }
}

/// Lists the tasks registered by this plugin.
pub fn list_tasks(req: &pb::ListTasksRequest) -> Result<pb::ListTasksResponse, HostError> {
    unsafe { host_call(sys::list_tasks, req) }
}
