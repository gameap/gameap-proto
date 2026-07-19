//! `gameap-games` — query the games catalog.

use gameap_proto::gameap::plugin::sdk::games as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-games")]
    unsafe extern "C" {
        pub fn find_games(ptr: u32, size: u32) -> u64;
        pub fn get_game(ptr: u32, size: u32) -> u64;
    }
}

pub fn find_games(req: &pb::FindGamesRequest) -> Result<pb::FindGamesResponse, HostError> {
    unsafe { host_call(sys::find_games, req) }
}

pub fn get_game(req: &pb::GetGameRequest) -> Result<pb::GetGameResponse, HostError> {
    unsafe { host_call(sys::get_game, req) }
}
