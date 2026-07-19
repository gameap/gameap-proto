//! `gameap-nodes` — query dedicated server nodes.

use gameap_proto::gameap::plugin::sdk::nodes as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-nodes")]
    unsafe extern "C" {
        pub fn find_nodes(ptr: u32, size: u32) -> u64;
        pub fn get_node(ptr: u32, size: u32) -> u64;
    }
}

pub fn find_nodes(req: &pb::FindNodesRequest) -> Result<pb::FindNodesResponse, HostError> {
    unsafe { host_call(sys::find_nodes, req) }
}

pub fn get_node(req: &pb::GetNodeRequest) -> Result<pb::GetNodeResponse, HostError> {
    unsafe { host_call(sys::get_node, req) }
}
