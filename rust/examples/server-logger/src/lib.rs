//! Example GameAP plugin: logs server lifecycle events.
//!
//! The Rust twin of the Go (`gameap-api/pkg/plugin/examples/server-logger`) and
//! AssemblyScript (`plugin-examples/server-logger-as`) examples. Build with:
//!
//! ```sh
//! cargo build -p server-logger --target wasm32-wasip1 --release
//! ```

// The plugin only makes sense as a wasm guest; native builds produce an empty crate.
#![cfg(target_arch = "wasm32")]

use gameap_plugin_sdk::proto::gameap::plugin as pb;
use gameap_plugin_sdk::{Plugin, PluginError, host, register_plugin};

#[derive(Default)]
struct ServerLogger;

fn event_name(event_type: pb::EventType) -> &'static str {
    match event_type {
        pb::EventType::ServerPreStart => "SERVER_PRE_START",
        pb::EventType::ServerPostStart => "SERVER_POST_START",
        pb::EventType::ServerPreStop => "SERVER_PRE_STOP",
        pb::EventType::ServerPostStop => "SERVER_POST_STOP",
        pb::EventType::ServerPreRestart => "SERVER_PRE_RESTART",
        pb::EventType::ServerPostRestart => "SERVER_POST_RESTART",
        pb::EventType::ServerPreInstall => "SERVER_PRE_INSTALL",
        pb::EventType::ServerPostInstall => "SERVER_POST_INSTALL",
        pb::EventType::ServerPreUpdate => "SERVER_PRE_UPDATE",
        pb::EventType::ServerPostUpdate => "SERVER_POST_UPDATE",
        pb::EventType::ServerPreReinstall => "SERVER_PRE_REINSTALL",
        pb::EventType::ServerPostReinstall => "SERVER_POST_REINSTALL",
        pb::EventType::ServerPreDelete => "SERVER_PRE_DELETE",
        pb::EventType::ServerPostDelete => "SERVER_POST_DELETE",
        _ => "UNKNOWN",
    }
}

impl Plugin for ServerLogger {
    fn get_info(&mut self, _req: pb::GetInfoRequest) -> Result<pb::PluginInfo, PluginError> {
        Ok(pb::PluginInfo {
            id: "i7bcpgfu5w2e4".into(),
            name: "Server Logger (Rust)".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            description: "Logs server lifecycle events - Rust implementation".into(),
            author: "GameAP".into(),
            api_version: "1".into(),
            ..Default::default()
        })
    }

    fn initialize(
        &mut self,
        _req: pb::InitializeRequest,
    ) -> Result<pb::InitializeResponse, PluginError> {
        host::log::info("[Rust Plugin] Initializing server-logger-rust...");
        Ok(pb::InitializeResponse {
            result: Some(gameap_plugin_sdk::ok_result()),
        })
    }

    fn shutdown(&mut self, _req: pb::ShutdownRequest) -> Result<pb::ShutdownResponse, PluginError> {
        host::log::info("[Rust Plugin] Shutting down server-logger-rust...");
        Ok(pb::ShutdownResponse {
            result: Some(gameap_plugin_sdk::ok_result()),
        })
    }

    fn get_subscribed_events(
        &mut self,
        _req: pb::GetSubscribedEventsRequest,
    ) -> Result<pb::GetSubscribedEventsResponse, PluginError> {
        Ok(pb::GetSubscribedEventsResponse {
            events: vec![
                pb::EventType::ServerPostStart as i32,
                pb::EventType::ServerPostStop as i32,
                pb::EventType::ServerPostRestart as i32,
                pb::EventType::ServerPostInstall as i32,
                pb::EventType::ServerPostUpdate as i32,
            ],
        })
    }

    fn handle_event(&mut self, event: pb::Event) -> Result<pb::EventResult, PluginError> {
        let name = event_name(event.r#type());
        match &event.payload {
            Some(pb::event::Payload::ServerEvent(server_event)) => {
                if let Some(server) = &server_event.server {
                    host::log::info(format!(
                        "[Rust Plugin] {name}: Server \"{}\" (ID: {}, IP: {}:{})",
                        server.name, server.id, server.server_ip, server.server_port
                    ));
                } else {
                    host::log::info(format!("[Rust Plugin] {name}: (no server data)"));
                }
            }
            _ => host::log::info(format!("[Rust Plugin] {name}: (no server data)")),
        }
        Ok(pb::EventResult {
            handled: true,
            ..Default::default()
        })
    }
}

register_plugin!(ServerLogger);
