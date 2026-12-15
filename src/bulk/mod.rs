// Vendored from the `getattrlistbulk` crate v0.1.0 (MIT OR Apache-2.0, by
// Josh Kornreich / quivent). License texts: third_party/getattrlistbulk/.
//
// Patched (each spot is marked "PATCH" in iter.rs):
// - parsing stops after exactly the number of entries the kernel reported
//   for the last buffer, so stale entries can never be served twice
// - a malformed entry is skipped instead of looping forever
// - a failed refill surfaces its error once instead of every call
// - the iterator owns its directory handle and cannot be built from a raw fd

#[cfg(not(target_os = "macos"))]
compile_error!("getattrlistbulk is only available on macOS");

pub mod builder;
mod error;
mod ffi;
mod iter;
mod parser;
mod types;

pub use builder::DirReader;
pub use error::Error;
pub use iter::DirEntries;
pub use types::{DirEntry, ObjectType, RequestedAttributes};

use std::path::Path;

/// Read directory entries with specified attributes.
///
/// Uses a default buffer size of 64KB. For large directories,
/// consider using [`read_dir_with_buffer`] with a larger buffer.
///
/// # Example
///
/// ```no_run
/// use getattrlistbulk::{read_dir, RequestedAttributes};
///
/// let attrs = RequestedAttributes {
///     name: true,
///     size: true,
///     object_type: true,
///     ..Default::default()
/// };
///
/// for entry in read_dir("/tmp", attrs)? {
///     println!("{:?}", entry?);
/// }
/// # Ok::<(), getattrlistbulk::Error>(())
/// ```
pub fn read_dir<P: AsRef<Path>>(path: P, attrs: RequestedAttributes) -> Result<DirEntries, Error> {
    read_dir_with_buffer(path, attrs, 64 * 1024)
}

/// Read directory entries with custom buffer size.
///
/// Larger buffers result in fewer syscalls but use more memory.
/// Recommended buffer sizes:
/// - 64KB: Default, good for most directories
/// - 256KB: Large directories (10,000+ files)
/// - 1MB: Very large directories (100,000+ files)
pub fn read_dir_with_buffer<P: AsRef<Path>>(
    path: P,
    attrs: RequestedAttributes,
    buffer_size: usize,
) -> Result<DirEntries, Error> {
    DirEntries::new(path.as_ref(), attrs, buffer_size, true)
}
