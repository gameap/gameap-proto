//! SDK for writing GameAP panel plugins in Rust.
//!
//! A plugin is a `wasm32-wasip1` reactor module (`crate-type = ["cdylib"]`) that implements
//! the [`Plugin`] trait and registers itself with [`register_plugin!`]:
//!
//! ```ignore
//! use gameap_plugin_sdk::proto::gameap::plugin as pb;
//! use gameap_plugin_sdk::{host, register_plugin, Plugin, PluginError};
//!
//! #[derive(Default)]
//! struct MyPlugin;
//!
//! impl Plugin for MyPlugin {
//!     fn get_info(&mut self, _req: pb::GetInfoRequest) -> Result<pb::PluginInfo, PluginError> {
//!         Ok(pb::PluginInfo {
//!             id: "my-plugin".into(),
//!             name: "My Plugin".into(),
//!             version: "1.0.0".into(),
//!             api_version: "1".into(),
//!             ..Default::default()
//!         })
//!     }
//!
//!     fn handle_event(&mut self, event: pb::Event) -> Result<pb::EventResult, PluginError> {
//!         host::log::info(format!("got event {}", event.r#type));
//!         Ok(pb::EventResult { handled: true, ..Default::default() })
//!     }
//! }
//!
//! register_plugin!(MyPlugin);
//! ```
//!
//! Build with `cargo build --target wasm32-wasip1 --release` and drop the resulting
//! `.wasm` into the panel's plugins directory.
//!
//! The binary contract with the panel is documented in `docs/abi.md` of the
//! [gameap-proto](https://github.com/gameap/gameap-proto) repository; [`abi`] implements it
//! and [`host`] exposes typed clients for the panel's host services.

pub use gameap_proto as proto;
pub use gameap_proto::{prost, prost_types};

pub mod abi;
pub mod archive_events;
mod error;
#[cfg(target_arch = "wasm32")]
pub mod host;
mod macros;
mod plugin;
mod protocol;
mod scheduler;
mod ssh_events;

pub use archive_events::ArchiveEventsHandler;
pub use error::{HostError, PluginError};
pub use plugin::{Plugin, ok_result};
pub use protocol::ProtocolService;
pub use scheduler::ScheduledTaskHandler;
pub use ssh_events::SSHExecEventsHandler;
