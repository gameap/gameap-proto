//! `gameap-net` — socket I/O on host-managed connections.
//!
//! The host opens and guards every connection (address, timeouts, IP policy); the
//! plugin only reads and writes on a handle the host has authorized for the current
//! call — there is deliberately no dial. Handles arrive in `RconOpenRequest` /
//! `QueryServerRequest` (see [`crate::ProtocolService`]).

use gameap_proto::gameap::plugin::sdk::net as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-net")]
    unsafe extern "C" {
        pub fn send(ptr: u32, size: u32) -> u64;
        pub fn recv(ptr: u32, size: u32) -> u64;
        pub fn close(ptr: u32, size: u32) -> u64;
    }
}

/// Writes the request data to the connection; `written` reports how much landed.
pub fn send(req: &pb::NetSendRequest) -> Result<pb::NetSendResponse, HostError> {
    unsafe { host_call(sys::send, req) }
}

/// Reads up to `max_bytes`, bounded by `timeout_ms`; a deadline that elapsed before
/// any data arrived is reported as `timeout`, not an error.
pub fn recv(req: &pb::NetRecvRequest) -> Result<pb::NetRecvResponse, HostError> {
    unsafe { host_call(sys::recv, req) }
}

/// Closes the connection and releases the handle.
pub fn close(req: &pb::NetCloseRequest) -> Result<pb::NetCloseResponse, HostError> {
    unsafe { host_call(sys::close, req) }
}
