//! `gameap-nodecmd` — execute whitelisted commands on a node (via the daemon).

use gameap_proto::gameap::plugin::sdk::nodecmd as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-nodecmd")]
    unsafe extern "C" {
        pub fn execute_command(ptr: u32, size: u32) -> u64;
    }
}

pub fn execute_command(
    req: &pb::ExecuteCommandRequest,
) -> Result<pb::ExecuteCommandResponse, HostError> {
    unsafe { host_call(sys::execute_command, req) }
}
