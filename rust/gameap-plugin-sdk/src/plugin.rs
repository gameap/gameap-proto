use gameap_proto::gameap::plugin as pb;

use crate::PluginError;

/// Builds a successful [`pb::Result`].
pub fn ok_result() -> pb::Result {
    pb::Result {
        success: true,
        error: None,
        error_code: None,
    }
}

/// The interface a GameAP plugin implements — the Rust mirror of the
/// `gameap.plugin.PluginService` protobuf service.
///
/// Only [`get_info`](Self::get_info) is required; every other method has a neutral
/// default (matching the Go SDK's `EmptyPluginService`), so a plugin overrides just what
/// it uses. Returning `Err` delivers the message to the host as a plugin error.
///
/// The host serializes all calls into the plugin — methods take `&mut self` and never
/// run concurrently.
pub trait Plugin {
    /// Returns plugin metadata. `PluginInfo.api_version` must be `"1"`.
    fn get_info(&mut self, req: pb::GetInfoRequest) -> Result<pb::PluginInfo, PluginError>;

    /// Called once when the plugin is loaded, with its configuration.
    fn initialize(
        &mut self,
        req: pb::InitializeRequest,
    ) -> Result<pb::InitializeResponse, PluginError> {
        let _ = req;
        Ok(pb::InitializeResponse {
            result: Some(ok_result()),
        })
    }

    /// Called when the plugin is being unloaded.
    fn shutdown(&mut self, req: pb::ShutdownRequest) -> Result<pb::ShutdownResponse, PluginError> {
        let _ = req;
        Ok(pb::ShutdownResponse {
            result: Some(ok_result()),
        })
    }

    /// Handles one of the events subscribed to via
    /// [`get_subscribed_events`](Self::get_subscribed_events).
    fn handle_event(&mut self, event: pb::Event) -> Result<pb::EventResult, PluginError> {
        let _ = event;
        Ok(pb::EventResult::default())
    }

    /// Returns the event types the plugin wants to receive.
    fn get_subscribed_events(
        &mut self,
        req: pb::GetSubscribedEventsRequest,
    ) -> Result<pb::GetSubscribedEventsResponse, PluginError> {
        let _ = req;
        Ok(pb::GetSubscribedEventsResponse::default())
    }

    /// Returns the HTTP routes the plugin serves.
    fn get_http_routes(
        &mut self,
        req: pb::GetHttpRoutesRequest,
    ) -> Result<pb::GetHttpRoutesResponse, PluginError> {
        let _ = req;
        Ok(pb::GetHttpRoutesResponse::default())
    }

    /// Handles a request to one of the plugin's HTTP routes.
    fn handle_http_request(
        &mut self,
        req: pb::HttpRequest,
    ) -> Result<pb::HttpResponse, PluginError> {
        let _ = req;
        Ok(pb::HttpResponse {
            status_code: 404,
            ..Default::default()
        })
    }

    /// Returns the plugin's pre-built frontend bundle, if any.
    fn get_frontend_bundle(
        &mut self,
        req: pb::GetFrontendBundleRequest,
    ) -> Result<pb::GetFrontendBundleResponse, PluginError> {
        let _ = req;
        Ok(pb::GetFrontendBundleResponse::default())
    }

    /// Returns the per-server permissions (abilities) the plugin registers.
    fn get_server_abilities(
        &mut self,
        req: pb::GetServerAbilitiesRequest,
    ) -> Result<pb::GetServerAbilitiesResponse, PluginError> {
        let _ = req;
        Ok(pb::GetServerAbilitiesResponse::default())
    }
}
