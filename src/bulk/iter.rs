//! Iterator implementation for directory entries.
//!
//! This module provides the `DirEntries` iterator that lazily reads
//! directory entries using getattrlistbulk.

use super::error::Error;
use super::ffi;
use super::parser::BufferParser;
use super::types::{DirEntry, RequestedAttributes};
use std::os::unix::io::RawFd;
use std::path::Path;

/// Iterator over directory entries.
///
/// Yields `Result<DirEntry, Error>` for each entry in the directory.
/// Automatically refills the internal buffer as needed.
///
/// # Thread Safety
///
/// `DirEntries` implements `Send` but not `Sync`. This means:
/// - You can move a `DirEntries` to another thread
/// - You cannot share a `DirEntries` between threads simultaneously
///
/// This is because `DirEntries` owns a file descriptor that must be
/// accessed exclusively.
///
/// # Example
///
/// ```no_run
/// use getattrlistbulk::{read_dir, RequestedAttributes};
///
/// let entries = read_dir("/tmp", RequestedAttributes::all())?;
/// for entry in entries {
///     let entry = entry?;
///     println!("{}", entry.name);
/// }
/// # Ok::<(), getattrlistbulk::Error>(())
/// ```
pub struct DirEntries {
    dirfd: RawFd,
    buffer: Vec<u8>,
    bytes_valid: usize,
    parser_offset: usize,
    requested: RequestedAttributes,
    exhausted: bool,
    follow_symlinks: bool,
    /// PATCH (vendored): exact number of entries the last refill placed in the
    /// buffer, as returned by the syscall. Parsing is bounded by this count —
    /// walking entry lengths instead re-parses the stale tail that a shorter
    /// refill leaves behind from the previous one (duplicate entries).
    entries_in_buffer: usize,
    parsed_from_buffer: usize,
}

// DirEntries owns the fd exclusively, safe to send between threads
unsafe impl Send for DirEntries {}

impl DirEntries {
    /// Create a new directory iterator.
    pub(crate) fn new(
        path: &Path,
        requested: RequestedAttributes,
        buffer_size: usize,
        follow_symlinks: bool,
    ) -> Result<Self, Error> {
        let dirfd = open_directory(path)?;

        Ok(Self {
            dirfd,
            buffer: vec![0u8; buffer_size],
            bytes_valid: 0,
            parser_offset: 0,
            requested,
            exhausted: false,
            follow_symlinks,
            entries_in_buffer: 0,
            parsed_from_buffer: 0,
        })
    }

    /// Refill the buffer with more entries.
    ///
    /// Returns Ok(true) if entries were read, Ok(false) if exhausted.
    fn refill_buffer(&mut self) -> Result<bool, Error> {
        let mut attrlist: ffi::attrlist = self.requested.into();

        let mut options = ffi::FsOptions::PACK_INVAL_ATTRS;
        if !self.follow_symlinks {
            options |= ffi::FsOptions::NOFOLLOW;
        }

        // a loop, not a call: a signal that keeps coming would otherwise be
        // a stack that keeps growing
        let result = loop {
            let result = unsafe {
                ffi::getattrlistbulk(
                    self.dirfd,
                    &mut attrlist,
                    self.buffer.as_mut_ptr() as *mut libc::c_void,
                    self.buffer.len(),
                    options.bits(),
                )
            };
            if result >= 0 {
                break Ok(result);
            }
            let err = std::io::Error::last_os_error();
            if err.raw_os_error() != Some(libc::EINTR) {
                break Err(Error::Syscall(err));
            }
        }?;

        if result == 0 {
            self.exhausted = true;
            return Ok(false);
        }

        // `result` is the number of entries the kernel wrote. Record it so
        // parsing stops after exactly that many (see PATCH note on the field).
        self.bytes_valid = self.find_valid_bytes();
        self.parser_offset = 0;
        self.entries_in_buffer = result as usize;
        self.parsed_from_buffer = 0;

        Ok(true)
    }

    /// Find how many bytes in the buffer contain valid entries.
    fn find_valid_bytes(&self) -> usize {
        let mut offset = 0;
        while offset + 4 <= self.buffer.len() {
            let entry_length =
                u32::from_ne_bytes(self.buffer[offset..offset + 4].try_into().unwrap_or([0; 4]))
                    as usize;

            if entry_length == 0 {
                break;
            }

            if offset + entry_length > self.buffer.len() {
                break;
            }

            offset += entry_length;
        }
        offset
    }

    /// Parse the next entry from the current buffer position.
    fn next_from_buffer(&mut self) -> Option<Result<DirEntry, Error>> {
        if self.parser_offset >= self.bytes_valid
            || self.parsed_from_buffer >= self.entries_in_buffer
        {
            return None;
        }
        self.parsed_from_buffer += 1;

        let mut parser = BufferParser::new(
            &self.buffer[self.parser_offset..],
            self.bytes_valid - self.parser_offset,
            self.requested,
        );

        match parser.next_entry() {
            Some(Ok(entry)) => {
                // Advance our offset by the entry length
                let entry_length = u32::from_ne_bytes(
                    self.buffer[self.parser_offset..self.parser_offset + 4]
                        .try_into()
                        .unwrap_or([0; 4]),
                ) as usize;
                self.parser_offset += entry_length;
                Some(Ok(entry))
            }
            Some(Err(e)) => {
                // PATCH (vendored): a malformed entry must still be skipped,
                // otherwise next() re-parses it forever and the caller spins.
                let entry_length = u32::from_ne_bytes(
                    self.buffer[self.parser_offset..self.parser_offset + 4]
                        .try_into()
                        .unwrap_or([0; 4]),
                ) as usize;
                self.parser_offset += entry_length.max(4);
                Some(Err(Error::from(e)))
            }
            None => None,
        }
    }
}

impl Iterator for DirEntries {
    type Item = Result<DirEntry, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            // Try to get next entry from current buffer
            if let Some(result) = self.next_from_buffer() {
                return Some(result);
            }

            // Buffer exhausted, try to refill
            if self.exhausted {
                return None;
            }

            match self.refill_buffer() {
                Ok(true) => continue,
                Ok(false) => return None,
                // PATCH (vendored): surface a refill error exactly once, then
                // stop — returning Err on every next() call spins forever.
                Err(e) => {
                    self.exhausted = true;
                    return Some(Err(e));
                }
            }
        }
    }
}

impl Drop for DirEntries {
    fn drop(&mut self) {
        unsafe {
            libc::close(self.dirfd);
        }
    }
}

/// Open a directory and return its file descriptor.
fn open_directory(path: &Path) -> Result<RawFd, Error> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let c_path = CString::new(path.as_os_str().as_bytes()).map_err(|_| {
        Error::Open(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "path contains null byte",
        ))
    })?;

    let fd = unsafe { libc::open(c_path.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY) };

    if fd < 0 {
        return Err(Error::Open(std::io::Error::last_os_error()));
    }

    Ok(fd)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bulk::read_dir_with_buffer;

    fn attrs() -> RequestedAttributes {
        RequestedAttributes {
            name: true,
            object_type: true,
            alloc_size: true,
            ..Default::default()
        }
    }

    /// A directory with more entries than fit in one buffer refill must yield
    /// every entry exactly once: the stale tail left over from the previous
    /// refill must never be re-parsed.
    #[test]
    fn large_directory_yields_each_entry_exactly_once() {
        let dir = std::env::temp_dir().join(format!("snout-bulk-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let n = 5000;
        for i in 0..n {
            std::fs::File::create(dir.join(format!("f{i:05}.txt"))).unwrap();
        }
        let mut got: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
        let mut total = 0usize;
        for e in read_dir_with_buffer(&dir, attrs(), 16 * 1024).unwrap() {
            let e = e.unwrap();
            total += 1;
            *got.entry(e.name).or_insert(0) += 1;
        }
        let truth: std::collections::BTreeSet<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        std::fs::remove_dir_all(&dir).unwrap();
        println!("yielded {total} entries, {} distinct names", got.len());
        assert_eq!(got.len(), n, "distinct names");
        assert_eq!(total, n, "total yielded (duplicates?)");
        for name in &truth {
            assert_eq!(got.get(name), Some(&1), "{name}");
        }
    }

    /// Symlinks are reported as symlinks (never as the type of their target),
    /// so the scanner cannot follow a link into a big file or a directory loop.
    #[test]
    fn symlinks_are_not_followed() {
        let dir = std::env::temp_dir().join(format!("snout-bulk-link-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("realdir")).unwrap();
        std::fs::write(dir.join("realdir/inner.txt"), b"x").unwrap();
        std::fs::write(dir.join("big.bin"), vec![0u8; 300_000]).unwrap();
        std::os::unix::fs::symlink("big.bin", dir.join("link_to_big")).unwrap();
        std::os::unix::fs::symlink("realdir", dir.join("link_to_dir")).unwrap();

        let mut seen = std::collections::BTreeMap::new();
        for e in crate::bulk::read_dir_with_buffer(&dir, attrs(), 64 * 1024).unwrap() {
            let e = e.unwrap();
            seen.insert(e.name.clone(), (e.is_symlink(), e.is_dir(), e.is_file()));
        }
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(seen["link_to_big"], (true, false, false));
        assert_eq!(seen["link_to_dir"], (true, false, false));
        assert_eq!(seen["realdir"], (false, true, false));
        assert_eq!(seen["big.bin"], (false, false, true));
    }
}
