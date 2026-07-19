//! Low-level plugin ABI: allocation, packed pointer/size values, call wrappers.
//!
//! The contract (see `docs/abi.md` in the gameap-proto repository):
//!
//! - Every boundary value is `u64 = (ptr << 32) | size` referring to guest linear memory;
//!   `0` is a valid empty payload.
//! - A guest signals an error to the host by returning a UTF-8 message buffer with
//!   [`ERR_BIT`] set in the size word. Host functions never set it.
//! - The host frees both the request buffer it passed in and the response buffer the
//!   guest returns, by calling the guest's `free(ptr)` export — with no size argument,
//!   which is why the allocator stores the size in a header before the payload.
//! - Responses of guest→host calls are written into guest memory via the guest's `malloc`
//!   and are owned (and freed) by the guest.

#[cfg(target_arch = "wasm32")]
use prost::Message;

#[cfg(target_arch = "wasm32")]
use crate::{HostError, PluginError};

/// Bit 31 of the size word marks an error payload (guest → host direction only).
pub const ERR_BIT: u32 = 1 << 31;

/// Size of the allocation header holding the payload size; also the allocation alignment
/// (16 — the maximum C alignment, since these allocations also back the libc heap).
const HEADER_SIZE: usize = 16;

/// Packs a guest pointer and size into the ABI return value.
pub fn pack(ptr: u32, size: u32) -> u64 {
    (u64::from(ptr) << 32) | u64::from(size)
}

/// Splits a packed ABI value back into pointer and size.
pub fn unpack(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}

fn layout_for(size: usize) -> std::alloc::Layout {
    std::alloc::Layout::from_size_align(size + HEADER_SIZE, HEADER_SIZE)
        .expect("allocation too large")
}

/// Allocates `size` bytes prefixed by a hidden size header, so that [`free_raw`] can
/// recover the layout from the pointer alone. Returns null for `size == 0`; aborts on OOM.
pub fn alloc_raw(size: usize) -> *mut u8 {
    if size == 0 {
        return std::ptr::null_mut();
    }
    let layout = layout_for(size);
    unsafe {
        let base = std::alloc::alloc(layout);
        if base.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        base.cast::<u64>().write(size as u64);
        base.add(HEADER_SIZE)
    }
}

/// Frees a pointer previously returned by [`alloc_raw`]. Null is a no-op.
///
/// # Safety
/// `ptr` must be null or a live allocation obtained from [`alloc_raw`].
pub unsafe fn free_raw(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let base = ptr.sub(HEADER_SIZE);
        let size = base.cast::<u64>().read() as usize;
        std::alloc::dealloc(base, layout_for(size));
    }
}

// On wasm32-wasip1 Rust's default global allocator is libc `malloc` — which the module
// below replaces, so routing `std::alloc` through it again would recurse forever.
// Pin the global allocator to dlmalloc-rs instead: one heap, no libc involvement.
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static GLOBAL_ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

// The `malloc`/`free` wasm exports the ABI requires, plus the rest of the libc allocator
// family. Overriding all of them keeps wasi-libc's dlmalloc out of the link entirely
// (it would otherwise clash with our `free` and split the module into two heaps);
// everything — libc internals, ABI buffers, Rust objects — shares the one global
// allocator above.
//
// wasm-only: on native targets these would hijack the process allocator.
#[cfg(target_arch = "wasm32")]
mod c_allocator {
    use super::{alloc_raw, free_raw};

    #[unsafe(no_mangle)]
    pub extern "C" fn malloc(size: usize) -> *mut u8 {
        alloc_raw(size)
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn free(ptr: *mut u8) {
        unsafe { free_raw(ptr) }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn calloc(count: usize, size: usize) -> *mut u8 {
        let total = count.checked_mul(size).expect("calloc overflow");
        let ptr = alloc_raw(total);
        if !ptr.is_null() {
            unsafe { ptr.write_bytes(0, total) };
        }
        ptr
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
        if ptr.is_null() {
            return alloc_raw(new_size);
        }
        if new_size == 0 {
            unsafe { free_raw(ptr) };
            return core::ptr::null_mut();
        }
        unsafe {
            let old_size = ptr.sub(super::HEADER_SIZE).cast::<u64>().read() as usize;
            let new_ptr = alloc_raw(new_size);
            core::ptr::copy_nonoverlapping(ptr, new_ptr, old_size.min(new_size));
            free_raw(ptr);
            new_ptr
        }
    }

    // The remaining allocator symbols dlmalloc.o defines. They must all be covered,
    // otherwise any reference to one of them pulls dlmalloc.o in and the malloc/free
    // definitions clash again.

    #[unsafe(no_mangle)]
    pub extern "C" fn __libc_malloc(size: usize) -> *mut u8 {
        alloc_raw(size)
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn __libc_free(ptr: *mut u8) {
        unsafe { free_raw(ptr) }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn __libc_calloc(count: usize, size: usize) -> *mut u8 {
        calloc(count, size)
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn malloc_usable_size(ptr: *mut u8) -> usize {
        if ptr.is_null() {
            return 0;
        }
        unsafe { ptr.sub(super::HEADER_SIZE).cast::<u64>().read() as usize }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn aligned_alloc(align: usize, size: usize) -> *mut u8 {
        assert!(
            align <= super::HEADER_SIZE,
            "aligned_alloc: alignment above 16 is not supported"
        );
        alloc_raw(size)
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn posix_memalign(memptr: *mut *mut u8, align: usize, size: usize) -> i32 {
        assert!(
            align <= super::HEADER_SIZE,
            "posix_memalign: alignment above 16 is not supported"
        );
        unsafe { memptr.write(alloc_raw(size)) };
        0
    }
}

/// Copies `bytes` into a fresh `malloc` allocation and returns the packed value.
/// Ownership of the allocation passes to the host, which frees it via the `free` export.
#[cfg(target_arch = "wasm32")]
fn copy_out(bytes: &[u8]) -> u64 {
    if bytes.is_empty() {
        return 0;
    }
    let size = u32::try_from(bytes.len()).expect("payload exceeds 4 GiB");
    let ptr = alloc_raw(bytes.len());
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
    }
    pack(ptr as usize as u32, size)
}

/// Runs one `plugin_service_*` export: decodes the request from `(ptr, size)` (the host
/// owns and frees that buffer), invokes the handler, and returns the packed response —
/// or the packed error string with [`ERR_BIT`] set.
#[cfg(target_arch = "wasm32")]
pub fn guest_call<Req, Resp, F>(ptr: u32, size: u32, handler: F) -> u64
where
    Req: Message + Default,
    Resp: Message,
    F: FnOnce(Req) -> Result<Resp, PluginError>,
{
    let request: &[u8] = if ptr == 0 || size == 0 {
        &[]
    } else {
        unsafe { core::slice::from_raw_parts(ptr as usize as *const u8, size as usize) }
    };
    let result = match Req::decode(request) {
        Ok(req) => handler(req),
        Err(e) => Err(PluginError::new(format!("failed to decode request: {e}"))),
    };
    match result {
        Ok(response) => copy_out(&response.encode_to_vec()),
        Err(e) => copy_out(e.to_string().as_bytes()) | u64::from(ERR_BIT),
    }
}

/// Calls a host function: encodes the request (the host only reads it, the guest keeps
/// ownership), invokes the import, then decodes and frees the host-written response
/// buffer (which the host allocated via the guest's `malloc`).
///
/// # Safety
/// `import` must be a `gameap-*` host function following the ABI calling convention.
#[cfg(target_arch = "wasm32")]
pub unsafe fn host_call<Req, Resp>(
    import: unsafe extern "C" fn(u32, u32) -> u64,
    req: &Req,
) -> Result<Resp, HostError>
where
    Req: Message,
    Resp: Message + Default,
{
    let buf = req.encode_to_vec();
    let (ptr, size) = if buf.is_empty() {
        (0, 0)
    } else {
        (buf.as_ptr() as usize as u32, buf.len() as u32)
    };
    let packed = unsafe { import(ptr, size) };
    drop(buf);

    let (resp_ptr, resp_size) = unpack(packed);
    if resp_size & ERR_BIT != 0 {
        let message = read_owned(resp_ptr, resp_size & !ERR_BIT);
        return Err(HostError::Host(
            String::from_utf8_lossy(&message).into_owned(),
        ));
    }
    let response = read_owned(resp_ptr, resp_size);
    Resp::decode(response.as_slice()).map_err(|e| HostError::Decode(e.to_string()))
}

/// Copies `(ptr, size)` out of linear memory into an owned buffer and frees the source
/// allocation (the guest owns host-written responses).
#[cfg(target_arch = "wasm32")]
fn read_owned(ptr: u32, size: u32) -> Vec<u8> {
    if ptr == 0 || size == 0 {
        return Vec::new();
    }
    let bytes =
        unsafe { core::slice::from_raw_parts(ptr as usize as *const u8, size as usize) }.to_vec();
    unsafe { free_raw(ptr as usize as *mut u8) };
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_roundtrip() {
        assert_eq!(pack(0, 0), 0);
        assert_eq!(unpack(0), (0, 0));
        assert_eq!(pack(0x1234_5678, 0x0abc_def0), 0x1234_5678_0abc_def0);
        assert_eq!(unpack(0x1234_5678_0abc_def0), (0x1234_5678, 0x0abc_def0));
        assert_eq!(unpack(pack(u32::MAX, u32::MAX)), (u32::MAX, u32::MAX));
    }

    #[test]
    fn err_bit_masks_size_word_only() {
        let packed = pack(42, 7) | u64::from(ERR_BIT);
        let (ptr, size) = unpack(packed);
        assert_eq!(ptr, 42);
        assert_ne!(size & ERR_BIT, 0);
        assert_eq!(size & !ERR_BIT, 7);
    }

    #[test]
    fn alloc_roundtrip_preserves_payload() {
        let ptr = alloc_raw(100);
        assert!(!ptr.is_null());
        assert_eq!(ptr as usize % HEADER_SIZE, 0);
        unsafe {
            ptr.write_bytes(0xAB, 100);
            assert_eq!(*ptr.add(99), 0xAB);
            free_raw(ptr);
        }
    }

    #[test]
    fn alloc_zero_and_free_null() {
        assert!(alloc_raw(0).is_null());
        unsafe { free_raw(std::ptr::null_mut()) };
    }
}
