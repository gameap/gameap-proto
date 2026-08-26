//! [`ProtocolService`] — the optional guest service a plugin implements to register
//! RCON and Query protocols with the panel.

use gameap_proto::gameap::plugin::sdk::protocol as pb;

use crate::PluginError;

/// The interface a GameAP plugin implements to teach the panel new RCON/Query
/// protocols — the Rust mirror of the `gameap.plugin.sdk.protocol.ProtocolService`
/// protobuf service.
///
/// Every method has a default matching the Go SDK's `EmptyProtocolService`, so a
/// plugin overrides just what it serves: a purely declarative registration (the
/// panel's built-in engines execute it) only needs
/// [`get_rcon_protocols`](Self::get_rcon_protocols) and optionally
/// [`parse_players`](Self::parse_players). The `not implemented` defaults turn into
/// plugin errors on the host when the panel calls a method the plugin does not
/// actually support.
///
/// Register with [`register_protocol_service!`](crate::register_protocol_service!);
/// the panel detects protocol support by the presence of the exported
/// `protocol_service_*` functions. Connection handles arriving in the requests are
/// used through the [`net`](crate::host::net) host library.
///
/// The host serializes all calls into the plugin — methods take `&mut self` and
/// never run concurrently.
pub trait ProtocolService {
    /// Returns the plugin's complete RCON registration list, read once at load time.
    fn get_rcon_protocols(
        &mut self,
        req: pb::GetRconProtocolsRequest,
    ) -> Result<pb::GetRconProtocolsResponse, PluginError> {
        let _ = req;
        Ok(pb::GetRconProtocolsResponse::default())
    }

    /// Returns the plugin's complete Query registration list, read once at load time.
    fn get_query_protocols(
        &mut self,
        req: pb::GetQueryProtocolsRequest,
    ) -> Result<pb::GetQueryProtocolsResponse, PluginError> {
        let _ = req;
        Ok(pb::GetQueryProtocolsResponse::default())
    }

    /// Authenticates a connection the host has already dialled and guarded.
    fn rcon_open(&mut self, req: pb::RconOpenRequest) -> Result<pb::RconOpenResponse, PluginError> {
        let _ = req;
        Err(PluginError::new("not implemented"))
    }

    /// Sends one fully rendered console command over an open RCON connection.
    fn rcon_execute(
        &mut self,
        req: pb::RconExecuteRequest,
    ) -> Result<pb::RconExecuteResponse, PluginError> {
        let _ = req;
        Err(PluginError::new("not implemented"))
    }

    /// Ends the session politely before the host drops the connection.
    fn rcon_close(
        &mut self,
        req: pb::RconCloseRequest,
    ) -> Result<pb::RconCloseResponse, PluginError> {
        let _ = req;
        Ok(pb::RconCloseResponse::default())
    }

    /// Probes a game server for its status over the handle the host opened for
    /// this call.
    fn query_server(
        &mut self,
        req: pb::QueryServerRequest,
    ) -> Result<pb::QueryServerResponse, PluginError> {
        let _ = req;
        Err(PluginError::new("not implemented"))
    }

    /// Structures the raw output of a `players_command` into a players list.
    fn parse_players(
        &mut self,
        req: pb::ParsePlayersRequest,
    ) -> Result<pb::ParsePlayersResponse, PluginError> {
        let _ = req;
        Err(PluginError::new("not implemented"))
    }
}
