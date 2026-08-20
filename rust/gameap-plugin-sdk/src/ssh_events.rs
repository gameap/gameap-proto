//! [`SSHExecEventsHandler`] — the optional guest service the panel calls back when a
//! command started through [`crate::host::ssh`] finishes.

use gameap_proto::gameap::plugin::sdk::ssh as pb;

use crate::PluginError;

/// The interface a plugin implements to be told when a remote command finished —
/// the Rust mirror of the `gameap.plugin.sdk.ssh.SSHExecEventsHandler` protobuf
/// service.
///
/// Register it with [`register_ssh_exec_events_handler!`](crate::register_ssh_exec_events_handler);
/// the panel detects support by the presence of the exported
/// `ssh_exec_events_handler_handle_exec_completed` function and never delivers
/// events into a plugin without it.
///
/// The request carries the outcome, not the output: fetch that with
/// [`crate::host::ssh::get_exec_operation`]. The callback runs on the panel
/// instance that owns the operation, and plugin memory does not survive a
/// reload — persist anything you need to keep.
///
/// The host serializes all calls into the plugin — the method takes `&mut self`
/// and never runs concurrently with other plugin calls.
pub trait SSHExecEventsHandler {
    /// Called once when a command started with `start_exec` finishes, or when a
    /// blocking `exec` outlived its wait budget and later completed.
    fn handle_exec_completed(
        &mut self,
        req: pb::HandleExecCompletedRequest,
    ) -> Result<pb::HandleExecCompletedResponse, PluginError>;
}
