//! [`ArchiveEventsHandler`] — the optional guest service the panel calls back with
//! progress and completion of archive operations started through the `gameap-nodefs`
//! host library.
//!
//! The messages come from the generated `gameap-proto` crate; only the trait is
//! written here, because the generator emits message types and no service code.

use crate::PluginError;

pub use gameap_proto::gameap::plugin::sdk::nodefs::{
    ArchiveFormat, HandleArchiveCompletedRequest, HandleArchiveCompletedResponse,
    HandleArchiveProgressRequest, HandleArchiveProgressResponse,
};

/// The interface a plugin implements to observe archive operations it started with
/// `report_progress` — the Rust side of the
/// `gameap.plugin.sdk.nodefs.ArchiveEventsHandler` protobuf service.
///
/// Both methods have no-op defaults (matching the Go SDK's
/// `EmptyArchiveEventsHandler`), so a fire-and-forget archiver overrides only
/// [`handle_archive_completed`](Self::handle_archive_completed).
///
/// Register with [`register_archive_events_handler!`](crate::register_archive_events_handler!);
/// the panel detects support by the presence of the exported
/// `archive_events_handler_handle_archive_progress` /
/// `archive_events_handler_handle_archive_completed` functions and never delivers
/// events into a plugin without them.
///
/// The host serializes all calls into the plugin — methods take `&mut self` and
/// never run concurrently. Progress pushes are coalesced, so a slow handler sees
/// fewer, fresher updates rather than a backlog; completion is delivered once and
/// is never dropped.
pub trait ArchiveEventsHandler {
    /// Called as the operation progresses.
    fn handle_archive_progress(
        &mut self,
        req: HandleArchiveProgressRequest,
    ) -> Result<HandleArchiveProgressResponse, PluginError> {
        let _ = req;
        Ok(HandleArchiveProgressResponse {})
    }

    /// Called once when the operation finishes, successfully or not.
    fn handle_archive_completed(
        &mut self,
        req: HandleArchiveCompletedRequest,
    ) -> Result<HandleArchiveCompletedResponse, PluginError> {
        let _ = req;
        Ok(HandleArchiveCompletedResponse {})
    }
}
