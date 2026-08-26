//! [`ScheduledTaskHandler`] — the optional guest service a plugin implements to run
//! tasks registered through the panel's scheduler ([`crate::host::scheduler`]).

use gameap_proto::gameap::plugin::sdk::scheduler as pb;

use crate::PluginError;

/// The interface a plugin implements to run its scheduled tasks — the Rust mirror
/// of the `gameap.plugin.sdk.scheduler.ScheduledTaskHandler` protobuf service.
///
/// Register it with [`register_scheduled_task_handler!`](crate::register_scheduled_task_handler);
/// the panel detects scheduled-task support by the presence of the exported
/// `scheduled_task_handler_handle_scheduled_task` function, so a plugin without
/// tasks must not register the handler. Returning `Err` marks the run as failed
/// and feeds the task's retry policy.
///
/// The host serializes all calls into the plugin — the method takes `&mut self`
/// and never runs concurrently with other plugin calls.
pub trait ScheduledTaskHandler {
    /// Runs one invocation of the named task. `req.attempt` is 1-based and grows
    /// on retries per the task's error policy.
    fn handle_scheduled_task(
        &mut self,
        req: pb::HandleScheduledTaskRequest,
    ) -> Result<pb::HandleScheduledTaskResponse, PluginError>;
}
