//! `gameap-gamemods` — query game modifications.

use gameap_proto::gameap::plugin::sdk::gamemods as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-gamemods")]
    unsafe extern "C" {
        pub fn find_game_mods(ptr: u32, size: u32) -> u64;
        pub fn get_game_mod(ptr: u32, size: u32) -> u64;
    }
}

pub fn find_game_mods(
    req: &pb::FindGameModsRequest,
) -> Result<pb::FindGameModsResponse, HostError> {
    unsafe { host_call(sys::find_game_mods, req) }
}

pub fn get_game_mod(req: &pb::GetGameModRequest) -> Result<pb::GetGameModResponse, HostError> {
    unsafe { host_call(sys::get_game_mod, req) }
}
