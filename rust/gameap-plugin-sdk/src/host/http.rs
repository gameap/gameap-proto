//! `gameap-http` — outbound HTTP requests proxied through the panel
//! (subject to the panel's SSRF policy and allowlists).

use gameap_proto::gameap::plugin::sdk::http as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-http")]
    unsafe extern "C" {
        pub fn fetch(ptr: u32, size: u32) -> u64;
    }
}

pub fn fetch(req: &pb::HttpFetchRequest) -> Result<pb::HttpFetchResponse, HostError> {
    unsafe { host_call(sys::fetch, req) }
}
