//! `gameap-log` — structured logging into the panel's log.

use gameap_proto::gameap::plugin::sdk::log as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-log")]
    unsafe extern "C" {
        pub fn log(ptr: u32, size: u32) -> u64;
    }
}

pub fn log(req: &pb::LogRequest) -> Result<pb::LogResponse, HostError> {
    unsafe { host_call(sys::log, req) }
}

fn log_with_level(level: &str, message: impl Into<String>) {
    let _ = log(&pb::LogRequest {
        level: level.to_owned(),
        message: message.into(),
        fields: Default::default(),
    });
}

/// Logs at debug level, ignoring delivery errors.
pub fn debug(message: impl Into<String>) {
    log_with_level("debug", message);
}

/// Logs at info level, ignoring delivery errors.
pub fn info(message: impl Into<String>) {
    log_with_level("info", message);
}

/// Logs at warn level, ignoring delivery errors.
pub fn warn(message: impl Into<String>) {
    log_with_level("warn", message);
}

/// Logs at error level, ignoring delivery errors.
pub fn error(message: impl Into<String>) {
    log_with_level("error", message);
}
