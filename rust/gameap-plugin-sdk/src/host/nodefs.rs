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
        pub fn hash(ptr: u32, size: u32) -> u64;
        pub fn create_archive(ptr: u32, size: u32) -> u64;
        pub fn extract_archive(ptr: u32, size: u32) -> u64;
        pub fn start_create_archive(ptr: u32, size: u32) -> u64;
        pub fn start_extract_archive(ptr: u32, size: u32) -> u64;
        pub fn cancel_archive(ptr: u32, size: u32) -> u64;
        pub fn get_archive_operation(ptr: u32, size: u32) -> u64;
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

/// Reads a file into guest memory.
///
/// With `offset` and `length` left at zero this is the whole file, and a file
/// past the panel's inline limit (`PLUGIN_NODEFS_MAX_INLINE`, 32 MiB by
/// default) is refused rather than truncated. Naming a window reads a piece
/// instead, so a larger file is reachable one window at a time; only the
/// window has to fit the limit. The answer echoes the offset and carries the
/// file's `total_size`, so paging needs no separate `get_file_info`.
///
/// For handing a whole large file to a *client* rather than reading it here,
/// answer the route with `HTTPResponse.file` instead — the panel streams it and
/// the bytes never enter guest memory.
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

/// File digests. Blocking; a directory yields per-file errors inside the
/// result while the call itself succeeds.
pub fn hash(req: &pb::HashRequest) -> Result<pb::HashResponse, HostError> {
    unsafe { host_call(sys::hash, req) }
}

/// Packs node files into an archive and waits for the result.
///
/// The wait is bounded by `timeout_seconds` and by the guest call deadline: a
/// wait that runs out answers `completed = false` with the operation id, and
/// the operation keeps running — poll [`get_archive_operation`]. No progress
/// callbacks are delivered while the guest is parked in this call, because the
/// guest cannot be re-entered until it returns.
pub fn create_archive(req: &pb::CreateArchiveRequest) -> Result<pb::ArchiveSyncResponse, HostError> {
    unsafe { host_call(sys::create_archive, req) }
}

/// Unpacks an archive on a node and waits for the result, with the same
/// wait semantics as [`create_archive`].
pub fn extract_archive(
    req: &pb::ExtractArchiveRequest,
) -> Result<pb::ArchiveSyncResponse, HostError> {
    unsafe { host_call(sys::extract_archive, req) }
}

/// Starts packing and returns immediately with an operation id. Progress and
/// completion arrive through [`crate::ArchiveEventsHandler`] when the request
/// sets `report_progress` and the plugin registered one; either way the
/// operation stays observable through [`get_archive_operation`].
pub fn start_create_archive(
    req: &pb::CreateArchiveRequest,
) -> Result<pb::StartArchiveResponse, HostError> {
    unsafe { host_call(sys::start_create_archive, req) }
}

/// Starts unpacking and returns immediately with an operation id.
pub fn start_extract_archive(
    req: &pb::ExtractArchiveRequest,
) -> Result<pb::StartArchiveResponse, HostError> {
    unsafe { host_call(sys::start_extract_archive, req) }
}

/// Requests cancellation. Fire-and-forget: the operation still finishes, with
/// an error that starts with `canceled`.
pub fn cancel_archive(
    req: &pb::CancelArchiveRequest,
) -> Result<pb::CancelArchiveResponse, HostError> {
    unsafe { host_call(sys::cancel_archive, req) }
}

/// The state of an operation this plugin started on this panel instance.
/// `found = false` means it was started elsewhere, by someone else, or has
/// already expired.
pub fn get_archive_operation(
    req: &pb::GetArchiveOperationRequest,
) -> Result<pb::GetArchiveOperationResponse, HostError> {
    unsafe { host_call(sys::get_archive_operation, req) }
}
