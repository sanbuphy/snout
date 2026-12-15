//! Parallel filesystem scanning and the in-memory size tree.
//!
//! Two engines:
//! - **fast** (default on macOS): one `getattrlistbulk` syscall per directory
//!   returns every entry's name, type and on-disk size at once. A race-free
//!   worker pool walks directories concurrently, and firmlinks / bind mounts
//!   are deduplicated by `(st_dev, st_ino)` identity.
//! - **jwalk** (other platforms, or `SNOUT_WALKER=jwalk`): the classic
//!   parallel per-entry walker, kept as a correctness cross-check.
//!
//! Sizes are on-disk sizes (allocated blocks × 512 — the number `du`
//! reports). Hard links count once per path, like `du -l`, so every folder's
//! size stays meaningful in the tree.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use jwalk::WalkDir;
use rustc_hash::FxHashMap;

use crate::fmtutil::{human_count, human_size};
use crate::util::{dlog, env_u64};

pub const BATCH: usize = 4096;
pub const SEND_EVERY_MS: u64 = 80;

// ---------------------------------------------------------------------------
// Arena tree

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    /// Aggregate on-disk size in bytes (own + descendants). Grows while scanning.
    pub size: u64,
    /// Number of files under this node (recursive).
    pub files: u64,
    /// Number of directories under this node (recursive, excluding self).
    pub dirs: u64,
    pub is_dir: bool,
    pub is_root: bool,
    /// Set when the node left the live tree (its file was deleted). Arena
    /// slots are never reused, so this is how stale indices are recognised.
    pub dead: bool,
    pub parent: Option<u32>,
    pub first_child: Option<u32>,
    pub last_child: Option<u32>,
    pub next_sibling: Option<u32>,
}

pub struct Arena {
    pub nodes: Vec<Node>,
}

impl Default for Arena {
    fn default() -> Self {
        Self::new()
    }
}

fn new_node(name: String, size: u64, is_dir: bool, is_root: bool, parent: Option<u32>) -> Node {
    Node {
        name,
        size,
        // files counts self for file nodes; dirs never counts self, only
        // descendants (inserted below add to their ancestors' counters).
        files: u64::from(!is_dir),
        dirs: 0,
        is_dir,
        is_root,
        dead: false,
        parent,
        first_child: None,
        last_child: None,
        next_sibling: None,
    }
}

impl Arena {
    pub fn new() -> Self {
        Arena {
            nodes: Vec::with_capacity(1024),
        }
    }

    pub fn add_root(&mut self, path: &Path) -> u32 {
        let idx = self.nodes.len() as u32;
        self.nodes
            .push(new_node(path.display().to_string(), 0, true, true, None));
        idx
    }

    /// Insert a child under `parent` with its own on-disk size, and propagate
    /// aggregates up the ancestor chain. Returns the new node index.
    pub fn insert(&mut self, parent: u32, name: String, size: u64, is_dir: bool) -> u32 {
        let idx = self.nodes.len() as u32;
        self.nodes
            .push(new_node(name, size, is_dir, false, Some(parent)));
        {
            let p = &mut self.nodes[parent as usize];
            let tail = p.last_child;
            if tail.is_none() {
                p.first_child = Some(idx);
            }
            p.last_child = Some(idx);
            if let Some(t) = tail {
                self.nodes[t as usize].next_sibling = Some(idx);
            }
        }
        let mut cur = Some(parent);
        while let Some(c) = cur {
            let n = &mut self.nodes[c as usize];
            n.size += size;
            if is_dir {
                n.dirs += 1;
            } else {
                n.files += 1;
            }
            cur = n.parent;
        }
        idx
    }

    /// Children of a node as a Vec (insertion order).
    pub fn child_list(&self, idx: u32) -> Vec<u32> {
        let mut v = Vec::new();
        let mut c = self.nodes[idx as usize].first_child;
        while let Some(i) = c {
            v.push(i);
            c = self.nodes[i as usize].next_sibling;
        }
        v
    }

    /// Number of direct children.
    pub fn child_count(&self, idx: u32) -> usize {
        let mut n = 0;
        let mut c = self.nodes[idx as usize].first_child;
        while let Some(i) = c {
            n += 1;
            c = self.nodes[i as usize].next_sibling;
        }
        n
    }

    /// Detach `child` from `parent` and take its whole subtree out of the
    /// live tree: ancestors lose its size/counts and every node in it is
    /// marked dead. `child` must be a direct child of `parent`.
    pub fn remove_subtree(&mut self, parent: u32, child: u32) {
        if self.nodes[child as usize].parent != Some(parent) {
            return;
        }
        let taken = {
            let n = &self.nodes[child as usize];
            (n.size, n.files, n.dirs)
        };
        // unlink from the sibling list (`child` is the tail iff no next)
        let next = self.nodes[child as usize].next_sibling;
        let parent_node = parent as usize;
        if self.nodes[parent_node].first_child == Some(child) {
            self.nodes[parent_node].first_child = next;
            if next.is_none() {
                self.nodes[parent_node].last_child = None;
            }
        } else {
            let mut cur = self.nodes[parent_node].first_child;
            while let Some(c) = cur {
                let c_next = self.nodes[c as usize].next_sibling;
                if c_next == Some(child) {
                    self.nodes[c as usize].next_sibling = next;
                    if next.is_none() {
                        self.nodes[parent_node].last_child = Some(c);
                    }
                    break;
                }
                cur = c_next;
            }
        }
        // aggregates: the subtree's files/dirs plus the directory itself
        let mut cur = Some(parent);
        while let Some(c) = cur {
            let n = &mut self.nodes[c as usize];
            n.size = n.size.saturating_sub(taken.0);
            n.files = n.files.saturating_sub(taken.1);
            n.dirs = n.dirs.saturating_sub(taken.2 + 1);
            cur = n.parent;
        }
        // mark the subtree dead (parent links are kept: they still answer
        // "is this index inside the removed folder", which prunes history)
        let mut stack = vec![child];
        while let Some(i) = stack.pop() {
            let n = &mut self.nodes[i as usize];
            n.dead = true;
            let mut c = n.first_child;
            while let Some(x) = c {
                stack.push(x);
                c = self.nodes[x as usize].next_sibling;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Scanner messages

#[derive(Debug)]
pub struct NewEntry {
    pub parent: PathBuf,
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

/// One child record inside a bulk-read directory batch.
pub struct DirRec {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

pub enum Msg {
    Started,
    /// jwalk engine: ordered per-entry batches
    Entries {
        scan_id: u64,
        batch: Vec<NewEntry>,
    },
    /// fast engine: one batch per directory, may arrive out of order
    Dir {
        scan_id: u64,
        dir: PathBuf,
        entries: Vec<DirRec>,
    },
    Done {
        scan_id: u64,
        files: u64,
        dirs: u64,
        errors: u64,
        skipped: u64,
        ms: u128,
    },
    Cancelled {
        scan_id: u64,
    },
}

/// Apply a (possibly out-of-order) directory batch to the tree. Batches whose
/// parent directory has not been inserted yet are buffered in `pending` and
/// flushed in a cascade once the parent shows up.
pub fn apply_dir_batch(
    arena: &mut Arena,
    dir_index: &mut FxHashMap<PathBuf, u32>,
    pending: &mut HashMap<PathBuf, Vec<DirRec>>,
    dir: PathBuf,
    entries: Vec<DirRec>,
) {
    let mut stack: Vec<(PathBuf, Vec<DirRec>)> = vec![(dir, entries)];
    while let Some((d, recs)) = stack.pop() {
        let Some(&parent_idx) = dir_index.get(&d) else {
            pending.insert(d, recs);
            continue;
        };
        if arena.nodes[parent_idx as usize].dead {
            continue;
        }
        for r in recs {
            let child = d.join(&r.name);
            let i = arena.insert(parent_idx, r.name, r.size, r.is_dir);
            if r.is_dir {
                dir_index.insert(child.clone(), i);
                if let Some(grand) = pending.remove(&child) {
                    stack.push((child, grand));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Handles, identity, sizes

pub struct ScannerHandle {
    pub scan_id: u64,
    cancel: Arc<AtomicBool>,
}

impl ScannerHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

static SCAN_COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn spawn(root: PathBuf, tx: Sender<Msg>) -> ScannerHandle {
    let fast = !std::env::var_os("SNOUT_WALKER")
        .map(|v| v == "jwalk")
        .unwrap_or(false);
    let scan_id = SCAN_COUNTER.fetch_add(1, Ordering::SeqCst);
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel2 = cancel.clone();
    let engine = if fast { "fast" } else { "jwalk" };
    // The thread name deliberately omits the scanned path: thread names show
    // up in process listings and crash reports.
    std::thread::Builder::new()
        .name(format!("snout-scan-{engine}"))
        .spawn(move || {
            #[cfg(target_os = "macos")]
            if fast {
                run_fast_scan(root, scan_id, cancel2, tx);
                return;
            }
            let _ = fast;
            run_scan(root, scan_id, cancel2, tx);
        })
        .expect("failed to spawn scanner thread");
    ScannerHandle { scan_id, cancel }
}

/// (st_dev, st_ino) identity of a path, used to detect firmlinks and bind
/// mounts that expose the same directory under two paths (e.g. /Users and
/// /System/Volumes/Data/Users on macOS).
pub fn dir_identity(p: &Path) -> Option<(u64, u64)> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let md = std::fs::symlink_metadata(p).ok()?;
        Some((md.dev(), md.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        None
    }
}

/// On-disk size: allocated blocks × 512 — the number `du` reports. Symlinks
/// and files without allocated blocks (sparse, evicted) cost nothing.
pub fn disk_size(md: &Metadata, ft: &std::fs::FileType) -> u64 {
    if ft.is_symlink() {
        return 0;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        md.blocks() * 512
    }
    #[cfg(not(unix))]
    {
        let _ = ft;
        md.len()
    }
}

/// A scan root that covers a whole volume (`/` or `/Volumes/X`): its progress
/// can be estimated against the volume's used space.
pub fn is_volume_root(p: &Path) -> bool {
    p.parent().is_none() || p.parent() == Some(Path::new("/Volumes"))
}

// ---------------------------------------------------------------------------
// jwalk fallback engine

/// Walk `root`; `visit` returns false for entries that belong to a duplicate
/// mount (they are neither counted nor sent).
fn walk<F>(root: &Path, cancel: &AtomicBool, mut visit: F) -> (u64, u64, u64, u64)
where
    F: FnMut(PathBuf, String, u64, bool) -> bool,
{
    let (mut files, mut dirs, mut bytes, mut errors) = (0u64, 0u64, 0u64, 0u64);
    for entry in WalkDir::new(root).sort(false).skip_hidden(false) {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let e = match entry {
            Ok(e) => e,
            Err(_) => {
                errors += 1;
                continue;
            }
        };
        if e.depth() == 0 {
            continue; // the root itself; the UI created that node already
        }
        let md = match e.metadata() {
            Ok(m) => m,
            Err(_) => {
                errors += 1;
                continue;
            }
        };
        let ft = e.file_type();
        let is_dir = ft.is_dir();
        let size = disk_size(&md, &ft);
        let parent = e
            .path()
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| root.to_path_buf());
        let name = e.file_name().to_string_lossy().into_owned();
        if !visit(parent, name, size, is_dir) {
            continue;
        }
        if is_dir {
            dirs += 1;
        } else {
            files += 1;
        }
        bytes += size;
    }
    (files, dirs, bytes, errors)
}

fn run_scan(root: PathBuf, scan_id: u64, cancel: Arc<AtomicBool>, tx: Sender<Msg>) {
    let t0 = Instant::now();
    let _ = tx.send(Msg::Started);
    let mut batch: Vec<NewEntry> = Vec::with_capacity(BATCH);
    let mut last = Instant::now();
    let visited: Mutex<HashSet<(u64, u64)>> = Mutex::new(HashSet::new());
    // Directories skipped as duplicates. Everything below them belongs to a
    // place that is (or will be) counted under its other path, so it must be
    // skipped too — before it touches `visited`, or the *real* path would be
    // mistaken for the duplicate later.
    let skipped_dirs: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
    let skipped = AtomicU64::new(0);

    let (files, dirs, _bytes, errors) = walk(&root, &cancel, |parent, name, size, is_dir| {
        if skipped_dirs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .any(|d| parent.starts_with(d))
        {
            return false;
        }
        if is_dir {
            let child = parent.join(&name);
            if let Some(id) = dir_identity(&child) {
                let mut seen = visited.lock().unwrap_or_else(|e| e.into_inner());
                if !seen.insert(id) {
                    drop(seen);
                    skipped_dirs
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(child);
                    skipped.fetch_add(1, Ordering::Relaxed);
                    return false;
                }
            }
        }
        batch.push(NewEntry {
            parent,
            name,
            size,
            is_dir,
        });
        if batch.len() >= BATCH || last.elapsed().as_millis() as u64 >= SEND_EVERY_MS {
            let _ = tx.send(Msg::Entries {
                scan_id,
                batch: std::mem::take(&mut batch),
            });
            last = Instant::now();
        }
        true
    });

    if !batch.is_empty() {
        let _ = tx.send(Msg::Entries { scan_id, batch });
    }
    if cancel.load(Ordering::Relaxed) {
        let _ = tx.send(Msg::Cancelled { scan_id });
    } else {
        let _ = tx.send(Msg::Done {
            scan_id,
            files,
            dirs,
            errors,
            skipped: skipped.load(Ordering::Relaxed),
            ms: t0.elapsed().as_millis(),
        });
    }
}

// ---------------------------------------------------------------------------
// Fast engine (macOS): getattrlistbulk + worker pool

#[cfg(target_os = "macos")]
mod fast {
    use super::*;
    use crate::bulk::{read_dir_with_buffer, RequestedAttributes};

    pub struct Shared {
        pub queue: Mutex<VecDeque<PathBuf>>,
        pub cv: Condvar,
        /// tasks outstanding: queued + in-flight dirs. Incremented on push,
        /// decremented when a dir finishes processing. Scan ends at zero —
        /// no pop/increment race window by construction.
        pub pending: AtomicUsize,
        pub cancel: Arc<AtomicBool>,
        pub tx: Sender<Msg>,
        pub scan_id: u64,
        pub files: AtomicU64,
        pub dirs: AtomicU64,
        pub bytes: AtomicU64,
        pub errors: AtomicU64,
        /// (dev, ino) of directories already walked in this scan
        pub visited: Mutex<HashSet<(u64, u64)>>,
        pub skipped: AtomicU64,
    }

    /// Lock, tolerating poison: the data is still usable and one failing
    /// walker must not cascade into every other one.
    fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
        m.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn run(root: PathBuf, scan_id: u64, cancel: Arc<AtomicBool>, tx: Sender<Msg>) {
        let t0 = Instant::now();
        let _ = tx.send(Msg::Started);
        let workers = env_u64("SNOUT_WORKERS")
            .map(|n| (n as usize).clamp(1, 256))
            .unwrap_or_else(|| {
                // directory walking blocks on syscalls more than CPU:
                // oversubscribe ~1.5x to hide that latency (measured best)
                std::thread::available_parallelism()
                    .map(|n| (n.get() * 3 / 2).clamp(4, 24))
                    .unwrap_or(8)
            });
        let shared = Arc::new(Shared {
            queue: Mutex::new(VecDeque::from([root])),
            cv: Condvar::new(),
            pending: AtomicUsize::new(1),
            cancel,
            tx,
            scan_id,
            files: AtomicU64::new(0),
            dirs: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            visited: Mutex::new(HashSet::new()),
            skipped: AtomicU64::new(0),
        });
        // `workers - 1` helper threads; this thread is the first walker, so
        // the scan always completes even when no thread can be spawned.
        let mut handles = Vec::new();
        for w in 1..workers {
            let sh = shared.clone();
            match std::thread::Builder::new()
                .name(format!("snout-walker-{w}"))
                .spawn(move || worker(sh))
            {
                Ok(h) => handles.push(h),
                Err(_) => break,
            }
        }
        worker(shared.clone());
        for h in handles {
            let _ = h.join();
        }
        let cancelled = shared.cancel.load(Ordering::Relaxed);
        if cancelled {
            let _ = shared.tx.send(Msg::Cancelled { scan_id });
        } else {
            let _ = shared.tx.send(Msg::Done {
                scan_id,
                files: shared.files.load(Ordering::Relaxed),
                dirs: shared.dirs.load(Ordering::Relaxed),
                errors: shared.errors.load(Ordering::Relaxed),
                skipped: shared.skipped.load(Ordering::Relaxed),
                ms: t0.elapsed().as_millis(),
            });
        }
    }

    /// Decrements `pending` on drop, so even a panic inside process() cannot
    /// leak a task and wedge the pool.
    struct PendingGuard<'a>(&'a AtomicUsize);
    impl Drop for PendingGuard<'_> {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    fn worker(shared: Arc<Shared>) {
        loop {
            if shared.cancel.load(Ordering::Relaxed) {
                break;
            }
            let dir = {
                let mut q = lock(&shared.queue);
                loop {
                    if let Some(d) = q.pop_front() {
                        break Some(d);
                    }
                    if shared.pending.load(Ordering::SeqCst) == 0 {
                        break None;
                    }
                    q = shared.cv.wait(q).unwrap_or_else(|e| e.into_inner());
                }
            };
            let Some(dir) = dir else { break };
            let guard = PendingGuard(&shared.pending);
            // A panicking walker must not take the pool down silently: count
            // the directory as unreadable and keep going.
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| process(&shared, &dir)))
                .is_err()
            {
                shared.errors.fetch_add(1, Ordering::Relaxed);
            }
            // BOTH the decrement AND the notify must happen under the queue
            // mutex: a waiter checks `pending` while holding that mutex, so
            // a lock-free decrement can slip between its check and its
            // cv.wait — the notify then fires before the waiter sleeps and
            // is lost forever (the recurring wedge). Holding the mutex here
            // makes the check/decrement/notify sequence fully serialized.
            {
                let _ql = lock(&shared.queue);
                drop(guard);
                shared.cv.notify_all();
            }
        }
    }

    fn process(shared: &Shared, dir: &Path) {
        // firmlink / bind-mount guard: walk every directory identity once
        if let Some(id) = super::dir_identity(dir) {
            let mut seen = lock(&shared.visited);
            if !seen.insert(id) {
                shared.skipped.fetch_add(1, Ordering::Relaxed);
                return;
            }
        }
        // Primary path: one bulk getattrlistbulk per directory. If the API
        // errors on this directory (or any entry fails to parse), fall back
        // to read_dir + stat so no directory is ever lost.
        let bulk = read_dir_bulk(dir);
        let (recs, child_dirs, files, dirs, bytes, errors) = match bulk {
            Some(v) if v.5 == 0 => v,
            _ => {
                dlog(format_args!(
                    "[scan] bulk read fell back to stat walk for {}",
                    dir.display()
                ));
                read_dir_fallback(dir)
            }
        };
        shared.files.fetch_add(files, Ordering::Relaxed);
        shared.dirs.fetch_add(dirs, Ordering::Relaxed);
        shared.bytes.fetch_add(bytes, Ordering::Relaxed);
        shared.errors.fetch_add(errors, Ordering::Relaxed);
        let _ = shared.tx.send(Msg::Dir {
            scan_id: shared.scan_id,
            dir: dir.to_path_buf(),
            entries: recs,
        });
        if !child_dirs.is_empty() {
            let mut q = lock(&shared.queue);
            shared.pending.fetch_add(child_dirs.len(), Ordering::SeqCst);
            q.extend(child_dirs.into_iter().map(|(_n, p)| p));
            shared.cv.notify_all();
            drop(q);
        }
    }

    /// bulk-read buffer size, tunable for benchmarking (default 64 KiB,
    /// matching the upstream crate; larger buffers cut syscalls on huge dirs)
    fn bulk_buf() -> usize {
        env_u64("SNOUT_BULKBUF")
            .map(|n| (n as usize).clamp(4096, 4 * 1024 * 1024))
            .unwrap_or(64 * 1024)
    }

    fn attrs() -> RequestedAttributes {
        RequestedAttributes {
            name: true,
            size: false,
            alloc_size: true,
            object_type: true,
            ..Default::default()
        }
    }

    type DirOut = (
        Vec<super::DirRec>,
        Vec<(std::ffi::OsString, PathBuf)>,
        u64,
        u64,
        u64,
        u64,
    );

    /// Bulk-read a directory: (recs, child_dirs, files, dirs, bytes, errors).
    /// Returns None when the bulk API itself fails on this directory.
    fn read_dir_bulk(dir: &Path) -> Option<DirOut> {
        let entries = read_dir_with_buffer(dir, attrs(), bulk_buf()).ok()?;
        collect_entries(dir, entries)
    }

    fn collect_entries(dir: &Path, entries: crate::bulk::DirEntries) -> Option<DirOut> {
        let mut recs = Vec::new();
        let mut child_dirs = Vec::new();
        let (mut files, mut dirs, mut bytes, mut errors) = (0u64, 0u64, 0u64, 0u64);
        let mut entry_budget: u64 = 2_000_000; // defensive: no dir can spin us
        for e in entries {
            if entry_budget == 0 {
                errors += 1;
                break;
            }
            entry_budget -= 1;
            let e = match e {
                Ok(e) => e,
                Err(_) => {
                    errors += 1;
                    continue;
                }
            };
            if e.name == "." || e.name == ".." {
                continue;
            }
            // A mis-parsed entry shows up as an empty name or an impossible
            // size; signal the caller to redo this directory via the stat
            // fallback so no garbage ever reaches the tree.
            if e.name.is_empty() || e.alloc_size.is_some_and(|v| v > (1u64 << 48)) {
                dlog(format_args!(
                    "[scan] suspicious bulk entry (name={:?}, size={:?}) in {}; using stat fallback",
                    e.name,
                    e.alloc_size,
                    dir.display()
                ));
                return None;
            }
            let is_dir = e.is_dir();
            let size = if e.is_symlink() {
                0
            } else {
                e.alloc_size.unwrap_or(0)
            };
            if is_dir {
                dirs += 1;
                child_dirs.push((std::ffi::OsString::from(e.name.clone()), dir.join(&e.name)));
            } else {
                files += 1;
            }
            bytes += size;
            recs.push(super::DirRec {
                name: e.name,
                size,
                is_dir,
            });
        }
        Some((recs, child_dirs, files, dirs, bytes, errors))
    }

    /// Fallback for directories the bulk API cannot read: plain read_dir +
    /// per-entry stat. Slower, but preserves accuracy for every entry.
    fn read_dir_fallback(dir: &Path) -> DirOut {
        let mut recs = Vec::new();
        let mut child_dirs = Vec::new();
        let (mut files, mut dirs, mut bytes, mut errors) = (0u64, 0u64, 0u64, 0u64);
        let rd = match std::fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(_) => return (recs, child_dirs, files, dirs, bytes, 1),
        };
        for ent in rd.flatten() {
            let name = ent.file_name().to_string_lossy().into_owned();
            if name == "." || name == ".." {
                continue;
            }
            let child = dir.join(ent.file_name());
            let md = match std::fs::symlink_metadata(&child) {
                Ok(md) => md,
                Err(_) => {
                    errors += 1;
                    continue;
                }
            };
            let ft = md.file_type();
            let is_dir = ft.is_dir();
            let size = super::disk_size(&md, &ft);
            if is_dir {
                dirs += 1;
                child_dirs.push((ent.file_name(), child));
            } else {
                files += 1;
            }
            bytes += size;
            recs.push(super::DirRec {
                name: name.clone(),
                size,
                is_dir,
            });
        }
        (recs, child_dirs, files, dirs, bytes, errors)
    }
}

#[cfg(target_os = "macos")]
fn run_fast_scan(root: PathBuf, scan_id: u64, cancel: Arc<AtomicBool>, tx: Sender<Msg>) {
    fast::run(root, scan_id, cancel, tx);
}

pub fn expand_tilde(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if s == "~" || s.starts_with("~/") {
        if let Ok(home) = std::env::var("HOME") {
            let rest = s.trim_start_matches('~').trim_start_matches('/');
            return if rest.is_empty() {
                PathBuf::from(home)
            } else {
                Path::new(&home).join(rest)
            };
        }
    }
    p.to_path_buf()
}

// ---------------------------------------------------------------------------
// Headless CLI mode

/// Scan each path and print a report. Returns false when nothing was scanned.
pub fn run_headless(paths: &[PathBuf], max_depth: usize, progress: bool) -> bool {
    let mut scanned_any = false;
    for p in paths {
        let p = expand_tilde(p);
        let p = p.canonicalize().unwrap_or(p);
        if !p.is_dir() {
            eprintln!("skipping (not a folder): {}", p.display());
            continue;
        }
        scanned_any = true;
        println!("Scanning {} ...", p.display());
        let t0 = Instant::now();
        let mut arena = Arena::new();
        let root = arena.add_root(&p);
        let mut dir_index: FxHashMap<PathBuf, u32> = FxHashMap::default();
        dir_index.insert(p.clone(), root);
        let mut pending: HashMap<PathBuf, Vec<DirRec>> = HashMap::new();
        let mut dropped = 0u64;
        let mut entries_seen = 0u64;
        let live_progress = progress && std::io::IsTerminal::is_terminal(&std::io::stderr());

        let (tx, rx) = std::sync::mpsc::channel();
        let handle = spawn(p.clone(), tx);
        let tick = Duration::from_millis(120);
        let outcome: Result<(u64, u64, u64, u64, u128), RecvTimeoutError> = loop {
            match rx.recv_timeout(tick) {
                Ok(Msg::Started) => {}
                Ok(Msg::Entries { batch, .. }) => {
                    entries_seen += batch.len() as u64;
                    for e in batch {
                        if let Some(&par) = dir_index.get(&e.parent) {
                            let child = e.parent.join(&e.name);
                            let i = arena.insert(par, e.name, e.size, e.is_dir);
                            if e.is_dir {
                                dir_index.insert(child, i);
                            }
                        } else {
                            dropped += 1;
                        }
                    }
                }
                Ok(Msg::Dir { dir, entries, .. }) => {
                    entries_seen += entries.len() as u64;
                    apply_dir_batch(&mut arena, &mut dir_index, &mut pending, dir, entries);
                }
                Ok(Msg::Done {
                    files,
                    dirs,
                    errors,
                    skipped,
                    ms,
                    ..
                }) => {
                    break Ok((files, dirs, errors, skipped, ms));
                }
                Ok(Msg::Cancelled { .. }) => break Ok((0, 0, 0, 0, t0.elapsed().as_millis())),
                Err(RecvTimeoutError::Timeout) => {
                    if live_progress {
                        let n = &arena.nodes[root as usize];
                        let el = t0.elapsed().as_secs_f64().max(0.001);
                        eprint!(
                            "\r  {} files · {} · {}/s   ",
                            human_count(n.files),
                            human_size(n.size),
                            human_count((entries_seen as f64 / el) as u64)
                        );
                    }
                }
                Err(e @ RecvTimeoutError::Disconnected) => break Err(e),
            }
        };
        drop(handle);
        if live_progress {
            eprintln!();
        }
        let (files, dirs, errors, skipped, ms) = match outcome {
            Ok(v) => v,
            Err(_) => {
                eprintln!("  error: the scanner stopped unexpectedly; try again");
                continue;
            }
        };

        let n = &arena.nodes[root as usize];
        let elapsed = t0.elapsed();
        let rate = ((files + dirs) as f64 / (ms as f64 / 1000.0).max(1e-9)) as u64;
        println!(
            "  {} files, {} folders, {} ({} bytes) on disk",
            human_count(files),
            human_count(dirs),
            human_size(n.size),
            human_count(n.size)
        );
        println!(
            "  {} unreadable, {} duplicate mounts skipped, {} dropped",
            human_count(errors),
            human_count(skipped),
            human_count(dropped)
        );
        println!(
            "  finished in {:.2}s  ({} entries/s)",
            elapsed.as_secs_f64(),
            human_count(rate)
        );
        println!("  breakdown:");
        print_level(&arena, root, 0, max_depth, n.size);
        println!();
    }
    scanned_any
}

fn print_level(arena: &Arena, idx: u32, depth: usize, max_depth: usize, total: u64) {
    if depth >= max_depth {
        return;
    }
    let mut kids = arena.child_list(idx);
    kids.sort_by(|&a, &b| {
        let (x, y) = (&arena.nodes[a as usize], &arena.nodes[b as usize]);
        y.size.cmp(&x.size).then_with(|| x.name.cmp(&y.name))
    });
    let max = kids
        .first()
        .map(|&k| arena.nodes[k as usize].size)
        .unwrap_or(1)
        .max(1);
    for &k in kids.iter().take(20) {
        let n = &arena.nodes[k as usize];
        if n.size == 0 {
            continue;
        }
        let bar_len = ((n.size as f64 / max as f64) * 24.0).ceil() as usize;
        let bar = "\u{2588}".repeat(bar_len.clamp(1, 24));
        let perc = 100.0 * n.size as f64 / total.max(1) as f64;
        println!(
            "  {}{} {:>10}  {:5.1}%  {}{}",
            "  ".repeat(depth),
            bar,
            human_size(n.size),
            perc,
            n.name,
            if n.is_dir { "/" } else { "" }
        );
        if n.is_dir {
            print_level(arena, k, depth + 1, max_depth, total);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_of_order_dir_batches_build_correct_tree() {
        let mut arena = Arena::new();
        let mut idx: FxHashMap<PathBuf, u32> = FxHashMap::default();
        let mut pending = HashMap::new();
        let root_path = PathBuf::from("/t");
        let r = arena.add_root(&root_path);
        idx.insert(root_path.clone(), r);

        // child batch arrives BEFORE its parent directory batch
        let late_parent = root_path.join("sub");
        apply_dir_batch(
            &mut arena,
            &mut idx,
            &mut pending,
            late_parent.clone(),
            vec![
                DirRec {
                    name: "f".into(),
                    size: 10,
                    is_dir: false,
                },
                DirRec {
                    name: "g".into(),
                    size: 5,
                    is_dir: false,
                },
            ],
        );
        assert!(pending.contains_key(&late_parent));
        assert_eq!(arena.nodes[r as usize].size, 0);

        // now the parent batch arrives and the cascade flushes
        apply_dir_batch(
            &mut arena,
            &mut idx,
            &mut pending,
            root_path.clone(),
            vec![
                DirRec {
                    name: "sub".into(),
                    size: 64,
                    is_dir: true,
                },
                DirRec {
                    name: "top".into(),
                    size: 100,
                    is_dir: false,
                },
            ],
        );
        assert!(pending.is_empty());
        let root = &arena.nodes[r as usize];
        assert_eq!(root.size, 64 + 10 + 5 + 100);
        assert_eq!(root.files, 3);
        assert_eq!(root.dirs, 1);
    }

    #[test]
    fn arena_aggregates() {
        let mut a = Arena::new();
        let r = a.add_root(Path::new("/x"));
        let d = a.insert(r, "d".into(), 100, true);
        a.insert(r, "f".into(), 40, false);
        a.insert(d, "inner".into(), 10, false);

        let root = &a.nodes[r as usize];
        assert_eq!(root.size, 150);
        assert_eq!(root.files, 2);
        assert_eq!(root.dirs, 1);

        let dir = &a.nodes[d as usize];
        assert_eq!(dir.size, 110);
        assert_eq!(dir.files, 1);
        assert_eq!(dir.dirs, 0);
        assert_eq!(a.child_list(r), vec![d, d + 1]);
        assert_eq!(a.child_list(d).len(), 1);
    }

    #[test]
    fn removing_a_subtree_updates_every_ancestor() {
        let mut a = Arena::new();
        let r = a.add_root(Path::new("/x"));
        let big = a.insert(r, "big".into(), 8, true); // 1
        let keep = a.insert(r, "keep".into(), 50, false); // 2
        let inner = a.insert(big, "inner".into(), 4, true); // 3
        a.insert(inner, "file".into(), 1000, false); // 4
        let tail = a.insert(r, "tail".into(), 7, false); // 5
        assert_eq!((big, keep, inner, tail), (1, 2, 3, 5));

        a.remove_subtree(r, big);

        let root = &a.nodes[r as usize];
        // 8 + 4 + 1000 + 50 + 7 = 1069 before, minus the 1012-byte subtree
        assert_eq!(root.size, 57);
        assert_eq!(root.files, 2); // keep + tail
        assert_eq!(root.dirs, 0); // big and inner are gone
        assert_eq!(a.child_list(r), vec![keep, tail]);

        assert!(a.nodes[big as usize].dead);
        assert!(a.nodes[inner as usize].dead);
        assert!(a.nodes[4].dead); // the file inside inner
        assert!(!a.nodes[keep as usize].dead);

        // removing the last sibling unlinks the tail correctly
        a.remove_subtree(r, tail);
        assert_eq!(a.nodes[r as usize].size, 50);
        assert_eq!(a.child_list(r), vec![keep]);
        assert_eq!(a.nodes[r as usize].last_child, Some(keep));

        // only direct children may be removed this way
        a.remove_subtree(keep, r);
        assert_eq!(a.nodes[r as usize].size, 50);
    }

    #[test]
    fn tilde_expansion() {
        std::env::set_var("HOME", "/home/tester");
        assert_eq!(expand_tilde(Path::new("~")), PathBuf::from("/home/tester"));
        assert_eq!(
            expand_tilde(Path::new("~/a/b")),
            PathBuf::from("/home/tester/a/b")
        );
        assert_eq!(expand_tilde(Path::new("/abs")), PathBuf::from("/abs"));
        assert_eq!(expand_tilde(Path::new("~user")), PathBuf::from("~user"));
    }

    #[test]
    fn volume_root_detection() {
        assert!(is_volume_root(Path::new("/")));
        assert!(is_volume_root(Path::new("/Volumes/USB")));
        assert!(!is_volume_root(Path::new("/Volumes")));
        assert!(!is_volume_root(Path::new("/Users")));
        assert!(!is_volume_root(Path::new("/Volumes/USB/sub")));
    }
}
