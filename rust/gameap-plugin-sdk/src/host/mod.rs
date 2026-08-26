//! Typed clients for the panel's host services (the `gameap-*` wasm import modules).
//!
//! `Err` from these functions means an ABI-level failure only. Domain-level failures
//! (entity not found, operation rejected, …) are carried inside the response messages —
//! check their `success` / `error` / `found` fields.

pub mod authz;
pub mod cache;
pub mod crypto;
pub mod daemontasks;
pub mod gamemods;
pub mod games;
pub mod host;
pub mod http;
pub mod log;
pub mod net;
pub mod nodecmd;
pub mod nodefs;
pub mod nodes;
pub mod rbac;
pub mod scheduler;
pub mod secrets;
pub mod servercontrol;
pub mod servers;
pub mod serversettings;
pub mod ssh;
pub mod storage;
pub mod users;
