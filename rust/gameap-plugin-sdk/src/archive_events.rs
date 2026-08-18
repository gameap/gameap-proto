//! [`ArchiveEventsHandler`] — the optional guest service the panel calls back with
//! progress and completion of archive operations started through the `gameap-nodefs`
//! host library.
//!
//! The message types below are a wire-compatible mirror of the `ArchiveEventsHandler`
//! messages of `gameap.plugin.sdk.nodefs` (field numbers and types match the proto
//! exactly). The proto files in this repository predate that service, so the
//! generated `gameap-proto` crate does not carry them yet; once
//! `proto/pkg/plugin/sdk/nodefs` is updated and the crate regenerated, these should
//! be replaced by the generated types.

use crate::PluginError;

/// The interface a plugin implements to observe archive operations it started with
/// `report_progress` — the Rust mirror of the
/// `gameap.plugin.sdk.nodefs.ArchiveEventsHandler` protobuf service.
///
/// Both methods have no-op defaults (matching the Go SDK's
/// `EmptyArchiveEventsHandler`), so a fire-and-forget archiver overrides only
/// [`handle_archive_completed`](Self::handle_archive_completed).
///
/// Register with [`register_archive_events_handler!`](crate::register_archive_events_handler!);
/// the panel detects support by the presence of the exported
/// `archive_events_handler_handle_archive_progress` /
/// `archive_events_handler_handle_archive_completed` functions and never delivers
/// events into a plugin without them.
///
/// The host serializes all calls into the plugin — methods take `&mut self` and
/// never run concurrently.
pub trait ArchiveEventsHandler {
    /// Called as the operation progresses.
    fn handle_archive_progress(
        &mut self,
        req: HandleArchiveProgressRequest,
    ) -> Result<HandleArchiveProgressResponse, PluginError> {
        let _ = req;
        Ok(HandleArchiveProgressResponse {})
    }

    /// Called once when the operation finishes, successfully or not.
    fn handle_archive_completed(
        &mut self,
        req: HandleArchiveCompletedRequest,
    ) -> Result<HandleArchiveCompletedResponse, PluginError> {
        let _ = req;
        Ok(HandleArchiveCompletedResponse {})
    }
}

#[derive(Clone, PartialEq, Eq, Hash, ::prost::Message)]
pub struct HandleArchiveProgressRequest {
    #[prost(string, tag = "1")]
    pub operation_id: ::prost::alloc::string::String,
    #[prost(uint64, tag = "2")]
    pub node_id: u64,
    #[prost(uint32, tag = "3")]
    pub files_processed: u32,
    #[prost(uint32, tag = "4")]
    pub files_total: u32,
    #[prost(uint64, tag = "5")]
    pub bytes_processed: u64,
    #[prost(uint64, tag = "6")]
    pub bytes_total: u64,
    #[prost(string, tag = "7")]
    pub current_entry: ::prost::alloc::string::String,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, ::prost::Message)]
pub struct HandleArchiveProgressResponse {}

#[derive(Clone, PartialEq, Eq, Hash, ::prost::Message)]
pub struct HandleArchiveCompletedRequest {
    #[prost(string, tag = "1")]
    pub operation_id: ::prost::alloc::string::String,
    #[prost(uint64, tag = "2")]
    pub node_id: u64,
    #[prost(bool, tag = "3")]
    pub success: bool,
    #[prost(string, optional, tag = "4")]
    pub error: ::core::option::Option<::prost::alloc::string::String>,
    #[prost(uint32, tag = "5")]
    pub files_processed: u32,
    #[prost(uint64, tag = "6")]
    pub bytes_processed: u64,
    #[prost(uint64, tag = "7")]
    pub archive_size: u64,
    #[prost(uint32, tag = "8")]
    pub skipped_count: u32,
    #[prost(enumeration = "ArchiveFormat", tag = "9")]
    pub format: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, ::prost::Message)]
pub struct HandleArchiveCompletedResponse {}

/// The archive format of a completed operation. Mirrors
/// `gameap.plugin.sdk.nodefs.ArchiveFormat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, ::prost::Enumeration)]
#[repr(i32)]
pub enum ArchiveFormat {
    /// Unspecified: extraction resolves the format by magic bytes or
    /// extension, creation resolves it by the archive path extension.
    Unspecified = 0,
    Zip = 1,
    Tar = 2,
    TarGz = 3,
    TarBz2 = 4,
    TarXz = 5,
    TarZstd = 6,
    Gz = 7,
    Bz2 = 8,
    Xz = 9,
    Zstd = 10,
    /// Extraction only (`ARCHIVE_FORMAT_7Z` in the proto).
    Format7z = 11,
    /// Extraction only.
    Rar = 12,
}

impl ArchiveFormat {
    /// String value of the enum field names used in the ProtoBuf definition.
    ///
    /// The values are not transformed in any way and thus are considered stable
    /// (if the ProtoBuf definition does not change) and safe for programmatic use.
    pub fn as_str_name(&self) -> &'static str {
        match self {
            Self::Unspecified => "ARCHIVE_FORMAT_UNSPECIFIED",
            Self::Zip => "ARCHIVE_FORMAT_ZIP",
            Self::Tar => "ARCHIVE_FORMAT_TAR",
            Self::TarGz => "ARCHIVE_FORMAT_TAR_GZ",
            Self::TarBz2 => "ARCHIVE_FORMAT_TAR_BZ2",
            Self::TarXz => "ARCHIVE_FORMAT_TAR_XZ",
            Self::TarZstd => "ARCHIVE_FORMAT_TAR_ZSTD",
            Self::Gz => "ARCHIVE_FORMAT_GZ",
            Self::Bz2 => "ARCHIVE_FORMAT_BZ2",
            Self::Xz => "ARCHIVE_FORMAT_XZ",
            Self::Zstd => "ARCHIVE_FORMAT_ZSTD",
            Self::Format7z => "ARCHIVE_FORMAT_7Z",
            Self::Rar => "ARCHIVE_FORMAT_RAR",
        }
    }
    /// Creates an enum from field names used in the ProtoBuf definition.
    pub fn from_str_name(value: &str) -> ::core::option::Option<Self> {
        match value {
            "ARCHIVE_FORMAT_UNSPECIFIED" => Some(Self::Unspecified),
            "ARCHIVE_FORMAT_ZIP" => Some(Self::Zip),
            "ARCHIVE_FORMAT_TAR" => Some(Self::Tar),
            "ARCHIVE_FORMAT_TAR_GZ" => Some(Self::TarGz),
            "ARCHIVE_FORMAT_TAR_BZ2" => Some(Self::TarBz2),
            "ARCHIVE_FORMAT_TAR_XZ" => Some(Self::TarXz),
            "ARCHIVE_FORMAT_TAR_ZSTD" => Some(Self::TarZstd),
            "ARCHIVE_FORMAT_GZ" => Some(Self::Gz),
            "ARCHIVE_FORMAT_BZ2" => Some(Self::Bz2),
            "ARCHIVE_FORMAT_XZ" => Some(Self::Xz),
            "ARCHIVE_FORMAT_ZSTD" => Some(Self::Zstd),
            "ARCHIVE_FORMAT_7Z" => Some(Self::Format7z),
            "ARCHIVE_FORMAT_RAR" => Some(Self::Rar),
            _ => None,
        }
    }
}
