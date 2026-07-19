//! `gameap-nodefs` — file operations on a node's filesystem (via the daemon).

use gameap_proto::gameap::plugin::sdk::nodefs as pb;

use crate::HostError;
use crate::abi::host_call;

mod sys {
    #[link(wasm_import_module = "gameap-nodefs")]
    unsafe extern "C" {
        pub fn read_dir(ptr: u32, size: u32) -> u64;
        pub fn mk_dir(ptr: u32, size: u32) -> u64;
        pub fn copy(ptr: u32, size: u32) -> u64;
        // `move` is a Rust keyword; the wasm import keeps its ABI name.
        #[link_name = "move"]
        pub fn move_(ptr: u32, size: u32) -> u64;
        pub fn download(ptr: u32, size: u32) -> u64;
        pub fn upload(ptr: u32, size: u32) -> u64;
        pub fn remove(ptr: u32, size: u32) -> u64;
        pub fn get_file_info(ptr: u32, size: u32) -> u64;
        pub fn chmod(ptr: u32, size: u32) -> u64;
    }
}

pub fn read_dir(req: &pb::ReadDirRequest) -> Result<pb::ReadDirResponse, HostError> {
    unsafe { host_call(sys::read_dir, req) }
}

pub fn mk_dir(req: &pb::MkDirRequest) -> Result<pb::MkDirResponse, HostError> {
    unsafe { host_call(sys::mk_dir, req) }
}

pub fn copy(req: &pb::CopyRequest) -> Result<pb::CopyResponse, HostError> {
    unsafe { host_call(sys::copy, req) }
}

/// Moves/renames a path (the `move` host function).
pub fn move_path(req: &pb::MoveRequest) -> Result<pb::MoveResponse, HostError> {
    unsafe { host_call(sys::move_, req) }
}

pub fn download(req: &pb::DownloadRequest) -> Result<pb::DownloadResponse, HostError> {
    unsafe { host_call(sys::download, req) }
}

pub fn upload(req: &pb::UploadRequest) -> Result<pb::UploadResponse, HostError> {
    unsafe { host_call(sys::upload, req) }
}

pub fn remove(req: &pb::RemoveRequest) -> Result<pb::RemoveResponse, HostError> {
    unsafe { host_call(sys::remove, req) }
}

pub fn get_file_info(req: &pb::GetFileInfoRequest) -> Result<pb::GetFileInfoResponse, HostError> {
    unsafe { host_call(sys::get_file_info, req) }
}

pub fn chmod(req: &pb::ChmodRequest) -> Result<pb::ChmodResponse, HostError> {
    unsafe { host_call(sys::chmod, req) }
}
