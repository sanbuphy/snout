//! Parallel filesystem scanning and the in-memory size tree.
//!
//! Two engines:
//! - **fast** (default on macOS): `getattrlistbulk` reads a directory a page
//!   at a time, each entry's name, type and on-disk size in the one call. A
//!   race-free worker pool walks directories concurrently, and firmlinks /
//!   bind mounts are deduplicated by `(st_dev, st_ino)` identity. A folder's
//!   entries are sent as they are read, so the tree keeps growing while a
//!   huge one is being read; every scan also keeps a [`Pulse`] — how much it
//!   has read, and what it is reading — for the window, which cannot tell a
//!   scan that is waiting from the tree alone.
//! - **jwalk** (other platforms, or `SNOUT_WALKER=jwalk`): the classic
//!   parallel per-entry walker, kept as a correctness cross-check.
//!
//! Sizes are on-disk sizes (allocated blocks × 512 — the number `du`
//! reports). Hard links count once per path, like `du -l`, so every folder's
//! size stays meaningful in the tree.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::OsStr;
use std::fs::Metadata;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use jwalk::WalkDir;
use rustc_hash::FxHashMap;

use crate::fmtutil::{human_count, human_size};
use crate::kind::Kind;
use crate::util::{dlog, env_u64};

pub const BATCH: usize = 4096;
pub const SEND_EVERY_MS: u64 = 80;

// ---------------------------------------------------------------------------
// Arena tree

/// A link from one node to another: its parent, its first or last child,
/// its next sibling — or `Link::NONE`, where there is none. Four bytes where
/// an `Option<u32>` would take eight, which is part of what lets a node fit
/// in one cache line. Read one with `get`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Link(Option<std::num::NonZeroU32>);

impl Link {
    pub const NONE: Link = Link(None);

    pub fn new(node: u32) -> Link {
        // stored one past: zero is a node like any other (the first root)
        Link(Some(
            std::num::NonZeroU32::new(node.checked_add(1).expect("node index too large"))
                .expect("non-zero by construction"),
        ))
    }

    /// The node this points to, if any.
    pub fn get(self) -> Option<u32> {
        self.0.map(|n| n.get() - 1)
    }

    pub fn is_some(self) -> bool {
        self.0.is_some()
    }

    pub fn is_none(self) -> bool {
        self.0.is_none()
    }
}

/// A file or folder in the tree. A node is one cache line: 64 bytes, aligned
/// to 64, with what a step from one sibling to the next reads — its size,
/// whether it is a folder, the next sibling — right at the top. Walking a
/// tree of millions of them is a memory-latency matter more than anything,
/// and this halves what the walk has to fetch.
#[derive(Clone, Debug, Default)]
#[repr(align(64))]
pub struct Node {
    pub name: String,
    /// Aggregate on-disk size in bytes (own + descendants). Grows while scanning.
    pub size: u64,
    pub next_sibling: Link,
    pub is_dir: bool,
    pub is_root: bool,
    /// Set when the node left the live tree (its file was deleted). Arena
    /// slots are never reused, so this is how stale indices are recognised.
    pub dead: bool,
    pub first_child: Link,
    pub last_child: Link,
    pub parent: Link,
    /// Number of directories under this node (recursive, excluding self).
    /// Four billion is enough for any folder, and four bytes is what the node
    /// has left.
    pub dirs: u32,
    /// what the name says it is: the file's extension, or the kind of package
    /// a folder is. Decided once, here, as the node is made.
    pub kind: Kind,
    /// Number of files under this node (recursive).
    pub files: u64,
}

pub struct Arena {
    pub nodes: Nodes,
}

impl Default for Arena {
    fn default() -> Self {
        Self::new()
    }
}

/// Nodes per chunk of `Nodes`: 65,536 of one cache line each, 4 MB.
const CHUNK: usize = 65_536;

/// The tree's nodes in the order they were added, kept in chunks of a fixed
/// size. A plain `Vec` has to be moved whole each time it outgrows its
/// space; for a disk with millions of entries that is hundreds of megabytes
/// copied in one go, on the interface thread, in the middle of a scan. A
/// chunk is never moved: growing is adding one — and a chunk whose last
/// node has died is given back, which is what keeps a rescan from leaving
/// the tree it replaced behind.
#[derive(Clone, Debug, Default)]
pub struct Nodes {
    chunks: Vec<Box<[Node]>>,
    /// how many nodes in each chunk have not died; an empty chunk is one
    /// that was given back
    alive: Vec<u32>,
    len: usize,
}

impl Nodes {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn push(&mut self, node: Node) {
        self.reserve(1);
        let i = self.len;
        self.chunks[i / CHUNK][i % CHUNK] = node;
        self.alive[i / CHUNK] += 1;
        self.len = i + 1;
    }

    /// Make room for `n` more nodes, so that adding them does not grow.
    pub fn reserve(&mut self, n: usize) {
        while self.len + n > self.chunks.len() * CHUNK {
            self.chunks
                .push(vec![Node::default(); CHUNK].into_boxed_slice());
            self.alive.push(0);
        }
    }

    /// Bookkeeping for a node that died, so that its chunk can be given
    /// back once nothing in it is alive.
    fn died(&mut self, i: usize) {
        let alive = &mut self.alive[i / CHUNK];
        assert!(*alive > 0, "node {i} died twice");
        *alive -= 1;
    }

    /// Give back every chunk that no node is alive in. The chunk new nodes
    /// go into is kept whatever it holds. Must not run while anything still
    /// reads the dead nodes in those chunks — their names, their links.
    fn reap(&mut self) {
        // chunks before this one are complete; this one is being filled
        let filling = self.len / CHUNK;
        for c in 0..filling.min(self.chunks.len()) {
            if self.alive[c] == 0 && !self.chunks[c].is_empty() {
                self.chunks[c] = Box::default();
            }
        }
    }

    /// Chunks that are still held — what the nodes take in memory.
    #[cfg(test)]
    fn held(&self) -> usize {
        self.chunks.iter().filter(|c| !c.is_empty()).count()
    }
}

/// What an index into a chunk that was given back reads as: a dead node
/// with no name and no links, like any other node nobody needs any more.
static GONE: Node = Node {
    name: String::new(),
    size: 0,
    files: 0,
    dirs: 0,
    is_dir: false,
    is_root: false,
    dead: true,
    kind: Kind::Other,
    parent: Link::NONE,
    first_child: Link::NONE,
    last_child: Link::NONE,
    next_sibling: Link::NONE,
};

impl std::ops::Index<usize> for Nodes {
    type Output = Node;

    fn index(&self, i: usize) -> &Node {
        assert!(
            i < self.len,
            "node {i} does not exist: there are {}",
            self.len
        );
        let chunk = &self.chunks[i / CHUNK];
        if chunk.is_empty() {
            &GONE
        } else {
            &chunk[i % CHUNK]
        }
    }
}

impl std::ops::IndexMut<usize> for Nodes {
    fn index_mut(&mut self, i: usize) -> &mut Node {
        assert!(
            i < self.len,
            "node {i} does not exist: there are {}",
            self.len
        );
        let chunk = &mut self.chunks[i / CHUNK];
        assert!(
            !chunk.is_empty(),
            "node {i} is gone: its chunk was given back"
        );
        &mut chunk[i % CHUNK]
    }
}

fn new_node(name: String, size: u64, is_dir: bool, is_root: bool, parent: Option<u32>) -> Node {
    let kind = if is_dir {
        crate::kind::package_kind(&name).unwrap_or(Kind::Other)
    } else {
        crate::kind::kind_of(&name)
    };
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
        kind,
        parent: parent.map_or(Link::NONE, Link::new),
        first_child: Link::NONE,
        last_child: Link::NONE,
        next_sibling: Link::NONE,
    }
}

impl Arena {
    pub fn new() -> Self {
        Arena {
            nodes: Nodes::default(),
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
    #[cfg(test)]
    pub fn insert(&mut self, parent: u32, name: String, size: u64, is_dir: bool) -> u32 {
        let idx = self.push_child(parent, name, size, is_dir);
        self.bump(
            parent,
            size,
            u64::from(!is_dir),
            u32::from(is_dir),
            &mut Vec::new(),
        );
        idx
    }

    /// The node itself, linked in as `parent`'s last child; the ancestors'
    /// totals are left to `bump`.
    fn push_child(&mut self, parent: u32, name: String, size: u64, is_dir: bool) -> u32 {
        let idx = self.nodes.len() as u32;
        self.nodes
            .push(new_node(name, size, is_dir, false, Some(parent)));
        {
            let p = &mut self.nodes[parent as usize];
            let tail = p.last_child.get();
            if tail.is_none() {
                p.first_child = Link::new(idx);
            }
            p.last_child = Link::new(idx);
            if let Some(t) = tail {
                self.nodes[t as usize].next_sibling = Link::new(idx);
            }
        }
        idx
    }

    /// Add a batch of children to `parent` in one go — the entries a folder
    /// was read in, most of the time. The nodes go in side by side, and the
    /// ancestors' totals move once for the whole batch: walking up the tree
    /// is a cache miss per level, which is most of what inserting an entry
    /// costs, so a folder of a thousand entries costs one walk, not a
    /// thousand. The folders the walk goes through are appended to `grown`:
    /// each is one whose size just changed. Returns the index of the first
    /// new node.
    pub fn insert_batch(
        &mut self,
        parent: u32,
        entries: impl ExactSizeIterator<Item = DirRec>,
        grown: &mut Vec<u32>,
    ) -> u32 {
        let first = self.nodes.len() as u32;
        self.nodes.reserve(entries.len());
        let (mut size, mut files, mut dirs) = (0u64, 0u64, 0u32);
        for r in entries {
            self.push_child(parent, r.name, r.size, r.is_dir);
            size += r.size;
            if r.is_dir {
                dirs += 1;
            } else {
                files += 1;
            }
        }
        self.bump(parent, size, files, dirs, grown);
        first
    }

    /// Move the totals of everything under `parent` (itself included) by
    /// what was added below it.
    fn bump(&mut self, parent: u32, size: u64, files: u64, dirs: u32, grown: &mut Vec<u32>) {
        let mut cur = Some(parent);
        while let Some(c) = cur {
            let n = &mut self.nodes[c as usize];
            n.size += size;
            n.files += files;
            n.dirs += dirs;
            grown.push(c);
            cur = n.parent.get();
        }
    }

    /// Children of a node as a Vec (insertion order).
    pub fn child_list(&self, idx: u32) -> Vec<u32> {
        let mut v = Vec::new();
        let mut c = self.nodes[idx as usize].first_child;
        while let Some(i) = c.get() {
            v.push(i);
            c = self.nodes[i as usize].next_sibling;
        }
        v
    }

    /// Number of direct children.
    pub fn child_count(&self, idx: u32) -> usize {
        let mut n = 0;
        let mut c = self.nodes[idx as usize].first_child;
        while let Some(i) = c.get() {
            n += 1;
            c = self.nodes[i as usize].next_sibling;
        }
        n
    }

    /// Detach `child` from `parent` and take its whole subtree out of the
    /// live tree: ancestors lose its size/counts and every node in it is
    /// marked dead. `child` must be a direct child of `parent`.
    pub fn remove_subtree(&mut self, parent: u32, child: u32) {
        if self.nodes[child as usize].parent.get() != Some(parent) {
            return;
        }
        let taken = {
            let n = &self.nodes[child as usize];
            (n.size, n.files, n.dirs)
        };
        // unlink from the sibling list (`child` is the tail iff no next)
        let next = self.nodes[child as usize].next_sibling;
        let parent_node = parent as usize;
        if self.nodes[parent_node].first_child.get() == Some(child) {
            self.nodes[parent_node].first_child = next;
            if next.is_none() {
                self.nodes[parent_node].last_child = Link::NONE;
            }
        } else {
            let mut cur = self.nodes[parent_node].first_child;
            while let Some(c) = cur.get() {
                let c_next = self.nodes[c as usize].next_sibling;
                if c_next.get() == Some(child) {
                    self.nodes[c as usize].next_sibling = next;
                    if next.is_none() {
                        self.nodes[parent_node].last_child = Link::new(c);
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
            cur = n.parent.get();
        }
        // mark the subtree dead (parent links are kept: they still answer
        // "is this index inside the removed folder", which prunes history)
        let mut stack = vec![child];
        while let Some(i) = stack.pop() {
            let n = &mut self.nodes[i as usize];
            n.dead = true;
            let mut c = n.first_child;
            while let Some(x) = c.get() {
                stack.push(x);
                c = self.nodes[x as usize].next_sibling;
            }
            self.nodes.died(i as usize);
        }
    }

    /// Take a whole tree out of the live tree, the way a rescan or a
    /// removed location does, and give back what it held: every name at
    /// once, then every chunk no live node is in. Nothing may point into
    /// the tree afterwards — history, focus, lists are pruned first — since
    /// an index into a chunk that goes back reads as gone.
    pub fn kill_tree(&mut self, root: u32) {
        let mut stack = vec![root];
        while let Some(i) = stack.pop() {
            // read before writing: a tree that is already gone is in no chunk
            if self.nodes[i as usize].dead {
                continue;
            }
            let n = &mut self.nodes[i as usize];
            n.dead = true;
            n.name = String::new();
            let mut c = n.first_child;
            while let Some(x) = c.get() {
                stack.push(x);
                c = self.nodes[x as usize].next_sibling;
            }
            self.nodes.died(i as usize);
        }
        self.nodes.reap();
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
    /// fast engine: what was read of one directory — all of it in one
    /// message, or a large one in several, as it was read — in any order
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

/// Entries a batch is cut into while it is applied: few enough to keep a
/// frame short when the time runs out, many enough that looking at the clock
/// costs nothing.
const SLICE: usize = 256;

// ---------------------------------------------------------------------------
// The directory index

/// Finds a folder's node again from its path. What it keeps for a folder is
/// a hash of the path's parts, not the path: a `PathBuf` for a key costs
/// several times the node it points to, and there is one for every folder
/// on the disk. A hash is checked against the tree whenever it is used —
/// the folder's name, its parent's, and so on up to its root — so two paths
/// that hash alike cost a comparison, never a wrong folder.
#[derive(Default)]
pub struct DirIndex {
    by_hash: FxHashMap<u64, u32>,
    /// folders whose hash another folder has too: with 64 bits, a box that
    /// stays empty on any disk there is
    shared: Vec<(u64, u32)>,
}

const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// `into` with one more part of a path mixed in.
fn mixed(mut into: u64, part: &[u8]) -> u64 {
    const K: u64 = 0x517c_c1b7_2722_0a95;
    let (words, rest) = part.as_chunks::<8>();
    for w in words {
        into = (into.rotate_left(5) ^ u64::from_le_bytes(*w)).wrapping_mul(K);
    }
    let mut tail = [0u8; 8];
    tail[..rest.len()].copy_from_slice(rest);
    into = (into.rotate_left(5) ^ u64::from_le_bytes(tail)).wrapping_mul(K);
    // once more, so that a part's last bytes count as much as its first
    (into ^ (into >> 29)).wrapping_mul(K)
}

/// The hash of a path: each of its parts mixed in under the hash of all
/// that comes before it. That is what makes a folder's hash the same
/// whether it is worked out from its whole path or from its parent's.
pub fn hash_path(path: &Path) -> u64 {
    path.components()
        .fold(SEED, |into, c| mixed(into, c.as_os_str().as_bytes()))
}

/// Whether `node` is the folder at `path`: its name is the last part of
/// the path, its parent's the part before, and so on up to a root — whose
/// name is the whole path it was scanned by, and must be what is left.
fn is_at(nodes: &Nodes, node: u32, path: &Path) -> bool {
    let parts: Vec<&OsStr> = path.components().map(|c| c.as_os_str()).collect();
    let mut left = parts.len();
    let mut cur = node;
    while !nodes[cur as usize].is_root {
        let Some(part) = left.checked_sub(1) else {
            return false;
        };
        if OsStr::new(&nodes[cur as usize].name) != parts[part] {
            return false;
        }
        left = part;
        match nodes[cur as usize].parent.get() {
            Some(p) => cur = p,
            None => return false,
        }
    }
    Path::new(&nodes[cur as usize].name)
        .components()
        .rev()
        .map(|c| c.as_os_str())
        .eq(parts[..left].iter().rev().copied())
}

impl DirIndex {
    /// The node of the folder at `path`, if it has been made.
    pub fn get(&self, nodes: &Nodes, path: &Path) -> Option<u32> {
        self.get_hashed(nodes, hash_path(path), path)
    }

    /// The same, for a caller that has the hash already.
    fn get_hashed(&self, nodes: &Nodes, hash: u64, path: &Path) -> Option<u32> {
        if let Some(&n) = self.by_hash.get(&hash) {
            if is_at(nodes, n, path) {
                return Some(n);
            }
        }
        self.shared
            .iter()
            .filter(|(h, _)| *h == hash)
            .map(|(_, n)| *n)
            .find(|&n| is_at(nodes, n, path))
    }

    /// A location's root, by the path it is scanned by.
    pub fn insert_root(&mut self, path: &Path, node: u32) {
        self.put(hash_path(path), node);
    }

    /// A folder that was just made under the folder hashed `under`.
    pub fn insert_child(&mut self, under: u64, name: &str, node: u32) {
        self.put(mixed(under, name.as_bytes()), node);
    }

    /// Take a location's root out again.
    pub fn remove_root(&mut self, path: &Path, node: u32) {
        let hash = hash_path(path);
        if self.by_hash.get(&hash) == Some(&node) {
            self.by_hash.remove(&hash);
        }
        self.shared.retain(|(h, n)| !(*h == hash && *n == node));
    }

    /// Keep only the folders `keep` holds on to.
    pub fn retain(&mut self, mut keep: impl FnMut(u32) -> bool) {
        self.by_hash.retain(|_, n| keep(*n));
        self.shared.retain(|(_, n)| keep(*n));
    }

    fn put(&mut self, hash: u64, node: u32) {
        use std::collections::hash_map::Entry;
        let taken = match self.by_hash.entry(hash) {
            Entry::Occupied(e) => Some(*e.get()),
            Entry::Vacant(e) => {
                e.insert(node);
                None
            }
        };
        // another folder hashes to this too: kept apart, and told apart by
        // the tree when either is looked up
        if let Some(other) = taken {
            if other != node {
                self.shared.push((hash, node));
            }
        }
    }

    /// Folders in the index — what the tests count.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.by_hash.len() + self.shared.len()
    }
}

/// Works the scanners' messages into the tree. The fast engine sends a
/// folder as one batch — or, a large one, as several while it is being read
/// — and they arrive in any order: a batch whose folder has not been
/// inserted yet is held back until a batch of that folder's own shows up,
/// then everything follows in a cascade.
#[derive(Default)]
pub struct Feed {
    /// folder batches to apply, the next one last
    queue: Vec<(PathBuf, VecDeque<DirRec>)>,
    /// batches waiting for their folder to turn up
    waiting: HashMap<PathBuf, VecDeque<DirRec>>,
    /// entries of the per-entry engine that share a folder, to go in together:
    /// (the folder's path, its hash, its node, the entries)
    run: Option<(PathBuf, u64, u32, VecDeque<DirRec>)>,
    /// every folder whose size changed while applying, for whoever keeps
    /// track of sizes (the same one can be in more than once)
    grown: Vec<u32>,
    dropped: u64,
}

impl Feed {
    /// A folder's entries as the fast engine read them.
    pub fn push(&mut self, dir: PathBuf, entries: Vec<DirRec>) {
        self.queue.push((dir, entries.into()));
    }

    /// One entry of the per-entry engine. Entries come in runs that share a
    /// folder, and a run goes in as one batch — the way the fast engine's
    /// folders do — so the walk up the tree happens once per run, not once
    /// per entry.
    pub fn entry(&mut self, arena: &mut Arena, dir_index: &mut DirIndex, e: NewEntry) {
        let hash = hash_path(&e.parent);
        // its folder may be sitting in the run that is still open
        let mut par = dir_index.get(&arena.nodes, &e.parent);
        if par.is_none() {
            self.end_batch(arena, dir_index);
            par = dir_index.get(&arena.nodes, &e.parent);
        }
        let Some(par) = par else {
            self.dropped += 1;
            return;
        };
        let rec = DirRec {
            name: e.name,
            size: e.size,
            is_dir: e.is_dir,
        };
        let open = self
            .run
            .as_ref()
            .is_some_and(|(path, h, node, _)| *node == par && *h == hash && *path == e.parent);
        if !open {
            self.end_batch(arena, dir_index);
            self.run = Some((e.parent, hash, par, VecDeque::new()));
        }
        let (_, _, _, recs) = self.run.as_mut().expect("just opened");
        recs.push_back(rec);
        if recs.len() >= BATCH {
            self.end_batch(arena, dir_index);
        }
    }

    /// The per-entry engine's batch is over: nothing more joins the open run.
    pub fn end_batch(&mut self, arena: &mut Arena, dir_index: &mut DirIndex) {
        if let Some((path, hash, par, mut recs)) = self.run.take() {
            let n = recs.len();
            if n > 0 && !arena.nodes[par as usize].dead {
                self.place(arena, dir_index, &path, hash, par, &mut recs, n);
            }
        }
    }

    /// Apply what is waiting. With a deadline, the work stops there and the
    /// rest is left for the next call — which is what keeps a frame short
    /// while the scanner runs ahead. Returns false when something is left.
    pub fn apply(
        &mut self,
        arena: &mut Arena,
        dir_index: &mut DirIndex,
        deadline: Option<Instant>,
    ) -> bool {
        while let Some((dir, mut recs)) = self.queue.pop() {
            let hash = hash_path(&dir);
            let Some(par) = dir_index.get(&arena.nodes, &dir) else {
                // its folder has not been read yet: keep it until it is —
                // behind whatever else of that folder is waiting
                self.waiting.entry(dir).or_default().extend(recs);
                continue;
            };
            if arena.nodes[par as usize].dead {
                // the folder was taken out of the tree while its batch was
                // on the way: nothing under it has a place any more
                self.dropped += recs.len() as u64;
                continue;
            }
            while !recs.is_empty() {
                let take = SLICE.min(recs.len());
                self.place(arena, dir_index, &dir, hash, par, &mut recs, take);
                if deadline.is_some_and(|d| Instant::now() >= d) {
                    break;
                }
            }
            if !recs.is_empty() {
                self.queue.push((dir, recs));
                return false;
            }
            // a batch of one entry takes no time, but thousands of them do
            if deadline.is_some_and(|d| Instant::now() >= d) && !self.queue.is_empty() {
                return false;
            }
        }
        true
    }

    /// Nothing left to apply. Batches held back for a folder that has not
    /// been read yet do not count: they only apply once it is.
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Forget what was buffered under `prefix`: its scan was cancelled or
    /// restarted, and the batches belong to the tree that is being replaced.
    pub fn forget_under(&mut self, prefix: &Path) {
        self.queue.retain(|(p, _)| !p.strip_prefix(prefix).is_ok());
        self.waiting.retain(|p, _| !p.strip_prefix(prefix).is_ok());
        if self
            .run
            .as_ref()
            .is_some_and(|(p, ..)| p.strip_prefix(prefix).is_ok())
        {
            self.run = None;
        }
    }

    /// No scan is running, so no batch can arrive any more: one still held
    /// back is for a folder that never came. It is let go, and counted.
    pub fn finish_waiting(&mut self) {
        for (_, recs) in self.waiting.extract_if(|_, _| true) {
            self.dropped += recs.len() as u64;
        }
    }

    /// Entries whose folder vanished before they were read.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    /// The folders whose sizes changed while applying, and forget them: the
    /// caller's buffer is handed back empty in their place.
    pub fn grown_into(&mut self, out: &mut Vec<u32>) {
        out.clear();
        std::mem::swap(out, &mut self.grown);
    }

    /// Put the first `n` entries of a folder under `par`, and remember its
    /// folders by their hashes so their own batches can find them.
    #[allow(clippy::too_many_arguments)]
    fn place(
        &mut self,
        arena: &mut Arena,
        dir_index: &mut DirIndex,
        dir: &Path,
        dir_hash: u64,
        par: u32,
        recs: &mut VecDeque<DirRec>,
        n: usize,
    ) {
        let first = arena.nodes.len() as u32;
        for (j, r) in recs.iter().take(n).enumerate() {
            if r.is_dir {
                dir_index.insert_child(dir_hash, &r.name, first + j as u32);
                // this folder's own batch came in before it did: apply it now
                let child = dir.join(&r.name);
                if let Some(own) = self.waiting.remove(&child) {
                    self.queue.push((child, own));
                }
            }
        }
        arena.insert_batch(par, recs.drain(..n), &mut self.grown);
    }
}

// ---------------------------------------------------------------------------
// Handles, identity, sizes

pub struct ScannerHandle {
    pub scan_id: u64,
    cancel: Arc<AtomicBool>,
    /// what the scan says about itself while it runs
    pulse: Arc<Pulse>,
}

impl ScannerHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// How much the scan has read so far. What the number is does not
    /// matter, only whether it moves.
    pub fn progress(&self) -> u64 {
        self.pulse.progress()
    }

    /// The folders the scan is reading right now, one a walker at most.
    pub fn busy(&self) -> Vec<PathBuf> {
        self.pulse.busy()
    }
}

/// What a scan says about itself while it runs. The window reads it between
/// two of its frames to tell a scan that is waiting from one that is over,
/// and one that reads slowly from one that reads nothing — which the tree
/// alone cannot say: the scan may be reading one folder of a million
/// entries, or be held by macOS until its user answers a question.
#[derive(Default)]
pub struct Pulse {
    /// moves whenever the scan reads something — a few hundred entries of a
    /// folder, a folder done
    progress: AtomicU64,
    /// the folders being read, one a walker at most
    busy: Mutex<Vec<PathBuf>>,
}

impl Pulse {
    fn tick(&self) {
        self.progress.fetch_add(1, Ordering::Relaxed);
    }

    fn enter(&self, dir: &Path) {
        tolerated(&self.busy).push(dir.to_path_buf());
    }

    fn leave(&self, dir: &Path) {
        let mut busy = tolerated(&self.busy);
        if let Some(i) = busy.iter().rposition(|d| d == dir) {
            busy.swap_remove(i);
        }
    }

    pub fn progress(&self) -> u64 {
        self.progress.load(Ordering::Relaxed)
    }

    pub fn busy(&self) -> Vec<PathBuf> {
        tolerated(&self.busy).clone()
    }
}

/// Lock, tolerating poison: the data is still usable, and one failing
/// walker must not cascade into every other one.
fn tolerated<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

static SCAN_COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn spawn(root: PathBuf, tx: Sender<Msg>) -> ScannerHandle {
    let fast = !std::env::var_os("SNOUT_WALKER")
        .map(|v| v == "jwalk")
        .unwrap_or(false);
    let scan_id = SCAN_COUNTER.fetch_add(1, Ordering::SeqCst);
    let cancel = Arc::new(AtomicBool::new(false));
    let pulse = Arc::new(Pulse::default());
    let (cancel2, pulse2) = (cancel.clone(), pulse.clone());
    let engine = if fast { "fast" } else { "jwalk" };
    // The thread name deliberately omits the scanned path: thread names show
    // up in process listings and crash reports.
    std::thread::Builder::new()
        .name(format!("snout-scan-{engine}"))
        .spawn(move || {
            #[cfg(target_os = "macos")]
            if fast {
                run_fast_scan(root, scan_id, cancel2, pulse2, tx);
                return;
            }
            let _ = fast;
            run_scan(root, scan_id, cancel2, pulse2, tx);
        })
        .expect("failed to spawn scanner thread");
    ScannerHandle {
        scan_id,
        cancel,
        pulse,
    }
}

/// The same for the demo disk, which is made up in memory (`crate::demo`):
/// the tree arrives on `tx` as one from disk would, and no file is opened.
pub fn spawn_demo(tx: Sender<Msg>) -> ScannerHandle {
    let scan_id = SCAN_COUNTER.fetch_add(1, Ordering::SeqCst);
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel2 = cancel.clone();
    std::thread::Builder::new()
        .name("snout-scan-demo".into())
        .spawn(move || {
            let disk = crate::demo::Disk::build(1.0);
            disk.walk(scan_id, &cancel2, &tx, Some(1.0));
        })
        .expect("failed to spawn scanner thread");
    ScannerHandle {
        scan_id,
        cancel,
        pulse: Arc::new(Pulse::default()),
    }
}

/// A scan that reads nothing and never ends until it is cancelled — what
/// the self-test starts to see what the window does while a scan waits. No
/// file is opened, and nothing but `Started`, then `Cancelled`, is sent.
pub fn spawn_silent(tx: Sender<Msg>) -> ScannerHandle {
    let scan_id = SCAN_COUNTER.fetch_add(1, Ordering::SeqCst);
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel2 = cancel.clone();
    std::thread::Builder::new()
        .name("snout-scan-silent".into())
        .spawn(move || {
            let _ = tx.send(Msg::Started);
            while !cancel2.load(Ordering::Relaxed) {
                std::thread::park_timeout(Duration::from_millis(20));
            }
            let _ = tx.send(Msg::Cancelled { scan_id });
        })
        .expect("failed to spawn scanner thread");
    ScannerHandle {
        scan_id,
        cancel,
        pulse: Arc::new(Pulse::default()),
    }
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

fn run_scan(
    root: PathBuf,
    scan_id: u64,
    cancel: Arc<AtomicBool>,
    pulse: Arc<Pulse>,
    tx: Sender<Msg>,
) {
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
    // this engine reads one entry at a time, and says where it is only once
    pulse.enter(&root);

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
            pulse.tick();
        }
        true
    });
    pulse.leave(&root);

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
        /// what the scan says about itself while it runs
        pub pulse: Arc<Pulse>,
    }

    pub fn run(
        root: PathBuf,
        scan_id: u64,
        cancel: Arc<AtomicBool>,
        pulse: Arc<Pulse>,
        tx: Sender<Msg>,
    ) {
        let t0 = Instant::now();
        let _ = tx.send(Msg::Started);
        let workers = env_u64("SNOUT_WORKERS")
            .map(|n| (n as usize).clamp(1, 256))
            .unwrap_or_else(|| {
                // one walker per core. Walking blocks on syscalls more than
                // on CPU, so more walkers than cores look tempting — but
                // measured on a 10-core Mac they did not read any faster, and
                // each one beyond the cores cost the interface thread: at 15
                // walkers its average frame took two and a half times what it
                // takes at 4, and the slow ones six.
                std::thread::available_parallelism()
                    .map(|n| n.get().clamp(4, 16))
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
            pulse,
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
                let mut q = tolerated(&shared.queue);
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
                let _ql = tolerated(&shared.queue);
                drop(guard);
                shared.cv.notify_all();
            }
        }
    }

    /// How many entries of one folder go into a message. A folder up to this
    /// size arrives as one message, once it has been read whole — as every
    /// folder always did. A larger one is sent as it is read, a message at a
    /// time, and the map fills while it is being read: a folder of a million
    /// entries takes a while to read, and until all of it was in, the window
    /// saw nothing of any of it — and took the scan for one that had stopped.
    const CHUNK: usize = 8192;
    /// The pulse moves once so many entries have been read: often enough
    /// that a folder read slowly is seen to be alive, rarely enough that
    /// the walkers do not contend for the counter.
    const TICK_EVERY: usize = 512;

    /// What the read of one folder added up to.
    #[derive(Default)]
    pub(super) struct DirOut {
        pub recs: Vec<super::DirRec>,
        pub child_dirs: Vec<PathBuf>,
        pub files: u64,
        pub dirs: u64,
        pub bytes: u64,
        pub errors: u64,
    }

    /// Takes the folder off the pulse's list when its read is over — done,
    /// or unwound by a panic in the walker.
    struct Reading<'a>(&'a Pulse, &'a Path);
    impl Drop for Reading<'_> {
        fn drop(&mut self) {
            self.0.leave(self.1);
        }
    }

    pub(super) fn process(shared: &Shared, dir: &Path) {
        // firmlink / bind-mount guard: walk every directory identity once
        if let Some(id) = super::dir_identity(dir) {
            let mut seen = tolerated(&shared.visited);
            if !seen.insert(id) {
                shared.skipped.fetch_add(1, Ordering::Relaxed);
                return;
            }
        }
        shared.pulse.enter(dir);
        let reading = Reading(&shared.pulse, dir);
        shared.pulse.tick();
        let mut out = read_dir(shared, dir, CHUNK);
        drop(reading);
        shared.files.fetch_add(out.files, Ordering::Relaxed);
        shared.dirs.fetch_add(out.dirs, Ordering::Relaxed);
        shared.bytes.fetch_add(out.bytes, Ordering::Relaxed);
        shared.errors.fetch_add(out.errors, Ordering::Relaxed);
        // what a folder read in parts left unsent: its last message
        send(shared, dir, &mut out);
    }

    /// Read one folder with the bulk call, a message at a time as what was
    /// read fills up. Returns what the read added up to, and what of it is
    /// still to be sent — the last part, if the folder went in parts.
    ///
    /// A folder that could not be read whole and cleanly before anything of
    /// it had been sent is read again, all of it, entry by entry with a stat
    /// each — as every folder used to be when the bulk read tripped: nothing
    /// misread reaches the tree, and nothing is missing. One whose reading
    /// broke off after part of it had been sent is not read again, which
    /// would double the part that went out: what came is kept, and the
    /// break is counted with the unreadable.
    pub(super) fn read_dir(shared: &Shared, dir: &Path, chunk: usize) -> DirOut {
        let mut out = DirOut::default();
        let mut sent = false;
        let mut n = 0usize;
        let bulk = read_dir_with_buffer(dir, attrs(), bulk_buf());
        let broke = match bulk {
            Ok(entries) => {
                let mut left: u64 = 2_000_000; // defensive: no folder can spin us
                for e in entries {
                    n += 1;
                    if n.is_multiple_of(TICK_EVERY) {
                        shared.pulse.tick();
                    }
                    if left == 0 {
                        out.errors += 1;
                        break;
                    }
                    left -= 1;
                    let e = match e {
                        Ok(e) => e,
                        Err(_) => {
                            out.errors += 1;
                            continue;
                        }
                    };
                    if e.name == "." || e.name == ".." {
                        continue;
                    }
                    // A mis-parsed entry shows up as an empty name or an
                    // impossible size; the reading stops at it.
                    if e.name.is_empty() || e.alloc_size.is_some_and(|v| v > (1u64 << 48)) {
                        dlog(format_args!(
                            "[scan] suspicious bulk entry (name={:?}, size={:?}) in {}",
                            e.name,
                            e.alloc_size,
                            dir.display()
                        ));
                        out.errors += 1;
                        break;
                    }
                    let is_dir = e.is_dir();
                    let size = if e.is_symlink() {
                        0
                    } else {
                        e.alloc_size.unwrap_or(0)
                    };
                    if is_dir {
                        out.dirs += 1;
                        out.child_dirs.push(dir.join(&e.name));
                    } else {
                        out.files += 1;
                    }
                    out.bytes += size;
                    out.recs.push(super::DirRec {
                        name: e.name,
                        size,
                        is_dir,
                    });
                    if out.recs.len() >= chunk {
                        send(shared, dir, &mut out);
                        sent = true;
                    }
                }
                false
            }
            Err(_) => true,
        };
        if !sent && (broke || out.errors > 0) {
            dlog(format_args!(
                "[scan] bulk read fell back to stat walk for {}",
                dir.display()
            ));
            return read_dir_fallback(dir);
        }
        out
    }

    /// One message with what has been read of `dir` and not sent yet, and
    /// its folders onto the queue for whoever is free to read them.
    fn send(shared: &Shared, dir: &Path, out: &mut DirOut) {
        if !out.recs.is_empty() {
            let _ = shared.tx.send(Msg::Dir {
                scan_id: shared.scan_id,
                dir: dir.to_path_buf(),
                entries: std::mem::take(&mut out.recs),
            });
        }
        if !out.child_dirs.is_empty() {
            let mut q = tolerated(&shared.queue);
            shared
                .pending
                .fetch_add(out.child_dirs.len(), Ordering::SeqCst);
            q.extend(std::mem::take(&mut out.child_dirs));
            shared.cv.notify_all();
        }
        shared.pulse.tick();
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

    /// A folder the bulk call could not read, entry by entry: plain
    /// `read_dir` and a stat each. Slower, and nothing is lost.
    pub(super) fn read_dir_fallback(dir: &Path) -> DirOut {
        let mut out = DirOut::default();
        let rd = match std::fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(_) => {
                out.errors = 1;
                return out;
            }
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
                    out.errors += 1;
                    continue;
                }
            };
            let ft = md.file_type();
            let is_dir = ft.is_dir();
            let size = super::disk_size(&md, &ft);
            if is_dir {
                out.dirs += 1;
                out.child_dirs.push(child);
            } else {
                out.files += 1;
            }
            out.bytes += size;
            out.recs.push(super::DirRec { name, size, is_dir });
        }
        out
    }
}

#[cfg(target_os = "macos")]
fn run_fast_scan(
    root: PathBuf,
    scan_id: u64,
    cancel: Arc<AtomicBool>,
    pulse: Arc<Pulse>,
    tx: Sender<Msg>,
) {
    fast::run(root, scan_id, cancel, pulse, tx);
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
        let mut dir_index = DirIndex::default();
        dir_index.insert_root(&p, root);
        let mut feed = Feed::default();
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
                        feed.entry(&mut arena, &mut dir_index, e);
                    }
                    feed.end_batch(&mut arena, &mut dir_index);
                }
                Ok(Msg::Dir { dir, entries, .. }) => {
                    entries_seen += entries.len() as u64;
                    feed.push(dir, entries);
                    feed.apply(&mut arena, &mut dir_index, None);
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
            human_count(feed.dropped())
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

    fn rec(name: &str, size: u64, is_dir: bool) -> DirRec {
        DirRec {
            name: name.into(),
            size,
            is_dir,
        }
    }

    #[test]
    fn out_of_order_dir_batches_build_correct_tree() {
        let mut arena = Arena::new();
        let mut idx = DirIndex::default();
        let mut feed = Feed::default();
        let root_path = PathBuf::from("/t");
        let r = arena.add_root(&root_path);
        idx.insert_root(&root_path, r);

        // child batch arrives BEFORE its parent directory batch
        let late_parent = root_path.join("sub");
        feed.push(
            late_parent.clone(),
            vec![rec("f", 10, false), rec("g", 5, false)],
        );
        assert!(feed.apply(&mut arena, &mut idx, None));
        assert_eq!(arena.nodes[r as usize].size, 0);

        // now the parent batch arrives and the cascade flushes
        feed.push(
            root_path.clone(),
            vec![rec("sub", 64, true), rec("top", 100, false)],
        );
        assert!(feed.apply(&mut arena, &mut idx, None));
        let sub = &arena.nodes[r as usize + 1];
        assert_eq!((sub.size, sub.files, sub.dirs), (79, 2, 0));
        assert_eq!(arena.child_list(r + 1).len(), 2);
        let root = &arena.nodes[r as usize];
        assert_eq!(root.size, 64 + 10 + 5 + 100);
        assert_eq!(root.files, 3);
        assert_eq!(root.dirs, 1);
        assert!(feed.is_empty());
    }

    #[test]
    fn a_batch_for_a_folder_taken_out_of_the_tree_is_let_go() {
        let mut arena = Arena::new();
        let mut idx = DirIndex::default();
        let mut feed = Feed::default();
        let root = arena.add_root(Path::new("/t"));
        idx.insert_root(Path::new("/t"), root);
        feed.push(
            PathBuf::from("/t"),
            vec![rec("a", 10, false), rec("b", 5, false)],
        );
        // the folder goes while its batch is on the way: the batch would
        // otherwise go back on the queue for good, with nothing ever applied
        arena.nodes[root as usize].dead = true;
        assert!(feed.apply(&mut arena, &mut idx, None));
        assert!(feed.is_empty());
        assert_eq!(arena.nodes.len(), 1);
        assert_eq!(feed.dropped(), 2);
    }

    #[test]
    fn batches_held_back_are_let_go_once_no_scan_is_running() {
        let mut arena = Arena::new();
        let mut idx = DirIndex::default();
        let mut feed = Feed::default();
        let root = arena.add_root(Path::new("/t"));
        idx.insert_root(Path::new("/t"), root);
        // a folder read before the one that holds it — and that one never comes
        feed.push(
            PathBuf::from("/t/gone"),
            vec![rec("a", 10, false), rec("b", 5, false)],
        );
        assert!(feed.apply(&mut arena, &mut idx, None));
        assert_eq!(feed.dropped(), 0);
        feed.finish_waiting();
        assert_eq!(feed.dropped(), 2);
        assert_eq!(arena.nodes.len(), 1);
    }

    #[test]
    fn parts_of_one_folder_wait_together() {
        let mut arena = Arena::new();
        let mut idx = DirIndex::default();
        let mut feed = Feed::default();
        let root = arena.add_root(Path::new("/t"));
        idx.insert_root(Path::new("/t"), root);
        // two parts of a folder, arrived before the folder that holds it
        let sub = PathBuf::from("/t/sub");
        feed.push(sub.clone(), vec![rec("a", 10, false)]);
        feed.push(sub.clone(), vec![rec("b", 5, false)]);
        assert!(feed.apply(&mut arena, &mut idx, None));
        assert_eq!(feed.dropped(), 0);
        feed.push(PathBuf::from("/t"), vec![rec("sub", 0, true)]);
        assert!(feed.apply(&mut arena, &mut idx, None));
        let mut names: Vec<&str> = arena
            .child_list(arena.child_list(root)[0])
            .iter()
            .map(|&i| arena.nodes[i as usize].name.as_str())
            .collect();
        names.sort();
        // both parts, whichever of them was taken off the pile first
        assert_eq!(names, ["a", "b"]);
        assert_eq!(arena.nodes[root as usize].size, 15);
        assert_eq!(arena.nodes.len(), 4);
    }

    // The fast scanner is macOS only, and so are the four tests of it below
    // that read a folder through it.

    /// The state a scanner pool shares, around a channel of its own.
    #[cfg(target_os = "macos")]
    fn pool(tx: Sender<Msg>) -> Arc<fast::Shared> {
        Arc::new(fast::Shared {
            queue: Mutex::new(VecDeque::new()),
            cv: Condvar::new(),
            pending: AtomicUsize::new(0),
            cancel: Arc::new(AtomicBool::new(false)),
            tx,
            scan_id: 7,
            files: AtomicU64::new(0),
            dirs: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            visited: Mutex::new(HashSet::new()),
            skipped: AtomicU64::new(0),
            pulse: Arc::new(Pulse::default()),
        })
    }

    /// A folder of a thousand files and three folders in a new folder of
    /// the temporary directory, with what is in it.
    #[cfg(target_os = "macos")]
    fn thousand(tag: &str) -> (PathBuf, Vec<String>) {
        let dir = std::env::temp_dir().join(format!("snout-scan-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut names = Vec::new();
        for i in 0..1000 {
            let name = format!("f{i:04}");
            std::fs::File::create(dir.join(&name)).unwrap();
            names.push(name);
        }
        for name in ["a", "b", "c"] {
            std::fs::create_dir(dir.join(name)).unwrap();
        }
        (dir, names)
    }

    /// What a channel holds so far: the messages, and whether it is empty.
    #[cfg(target_os = "macos")]
    fn drained(rx: &std::sync::mpsc::Receiver<Msg>) -> (Vec<Vec<DirRec>>, bool) {
        let mut parts = Vec::new();
        let mut done = false;
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Dir { entries, .. } => parts.push(entries),
                _ => done = true,
            }
        }
        (parts, done)
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_big_folder_is_sent_as_it_is_read() {
        let (dir, names) = thousand("chunk");
        let (tx, rx) = std::sync::mpsc::channel();
        let shared = pool(tx);
        let before = shared.pulse.progress();
        let out = fast::read_dir(&shared, &dir, 100);
        let (parts, done) = drained(&rx);
        std::fs::remove_dir_all(&dir).unwrap();

        assert!(!done, "a message that is not a folder's entries");
        // a thousand entries in parts of a hundred: the full ones sent by
        // the read itself, the last part left for the caller to send
        assert!((9..=10).contains(&parts.len()), "{} messages", parts.len());
        let mut got: Vec<String> = parts
            .iter()
            .flatten()
            .chain(out.recs.iter())
            .filter(|r| !r.is_dir)
            .map(|r| r.name.clone())
            .collect();
        got.sort();
        let mut want = names;
        want.sort();
        assert_eq!(got, want, "every file once, none twice");
        let folders: Vec<String> = parts
            .iter()
            .flatten()
            .chain(out.recs.iter())
            .filter(|r| r.is_dir)
            .map(|r| r.name.clone())
            .collect();
        assert_eq!(folders.len(), 3);
        // the read counts the whole folder, sent or not
        assert_eq!((out.files, out.dirs, out.errors), (1000, 3, 0));
        // its folders are on the queue for the other walkers, whichever
        // part of the read they turned up in
        assert_eq!(tolerated(&shared.queue).len(), 3, "folders on the queue");
        assert_eq!(shared.pending.load(Ordering::SeqCst), 3);
        // and the pulse moved: the window can tell the scan is alive
        assert!(shared.pulse.progress() > before);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_small_folder_is_one_message() {
        let dir = std::env::temp_dir().join(format!("snout-scan-small-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for i in 0..50 {
            std::fs::File::create(dir.join(format!("f{i:02}"))).unwrap();
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let shared = pool(tx);
        let out = fast::read_dir(&shared, &dir, 100);
        let (parts, _) = drained(&rx);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(parts.is_empty(), "nothing sent by the read itself");
        assert_eq!(out.recs.len(), 50, "all of it for the caller's one message");
        assert_eq!((out.files, out.dirs, out.errors), (50, 0, 0));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_stat_walk_reads_what_the_bulk_call_does() {
        let (dir, _) = thousand("stat");
        std::fs::write(dir.join("big.bin"), vec![0u8; 300_000]).unwrap();
        std::os::unix::fs::symlink("big.bin", dir.join("link")).unwrap();
        let (tx, _rx) = std::sync::mpsc::channel();
        let shared = pool(tx);
        let bulk = fast::read_dir(&shared, &dir, 8192);
        let stat = fast::read_dir_fallback(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        let key = |out: &fast::DirOut| {
            let mut v: Vec<(String, u64, bool)> = out
                .recs
                .iter()
                .map(|r| (r.name.clone(), r.size, r.is_dir))
                .collect();
            v.sort();
            v
        };
        assert_eq!(key(&bulk), key(&stat));
        assert_eq!(
            (bulk.files, bulk.dirs, bulk.bytes),
            (stat.files, stat.dirs, stat.bytes)
        );
        let (mut b, mut s) = (bulk.child_dirs.clone(), stat.child_dirs.clone());
        b.sort();
        s.sort();
        assert_eq!(b, s, "the same folders found");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_folder_being_read_is_on_the_pulse_while_it_is() {
        let p = Pulse::default();
        p.enter(Path::new("/a"));
        p.enter(Path::new("/b"));
        assert_eq!(p.busy(), vec![PathBuf::from("/a"), PathBuf::from("/b")]);
        p.leave(Path::new("/a"));
        assert_eq!(p.busy(), vec![PathBuf::from("/b")]);
        p.leave(Path::new("/b"));
        assert!(p.busy().is_empty());
        p.tick();
        p.tick();
        assert_eq!(p.progress(), 2);

        // and a folder is off the list again once the walker is done with it
        let (dir, _) = thousand("pulse");
        let (tx, rx) = std::sync::mpsc::channel();
        let shared = pool(tx);
        fast::process(&shared, &dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(shared.pulse.busy().is_empty());
        assert_eq!(
            (
                shared.files.load(Ordering::Relaxed),
                shared.dirs.load(Ordering::Relaxed)
            ),
            (1000, 3)
        );
        assert_eq!(tolerated(&shared.queue).len(), 3);
        let (parts, _) = drained(&rx);
        assert_eq!(parts.iter().map(Vec::len).sum::<usize>(), 1003);
        assert_eq!(tolerated(&shared.visited).len(), 1);
    }

    #[test]
    fn a_silent_scan_reads_nothing_until_it_is_cancelled() {
        let (tx, rx) = std::sync::mpsc::channel();
        let h = spawn_silent(tx);
        assert!(matches!(
            rx.recv_timeout(Duration::from_secs(2)),
            Ok(Msg::Started)
        ));
        assert_eq!(h.progress(), 0);
        assert!(h.busy().is_empty());
        assert!(rx.recv_timeout(Duration::from_millis(100)).is_err());
        h.cancel();
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(Msg::Cancelled { scan_id }) => assert_eq!(scan_id, h.scan_id),
            _ => panic!("a cancelled silent scan says so"),
        }
    }

    #[test]
    fn a_batch_cut_short_picks_up_where_it_stopped() {
        let mut arena = Arena::new();
        let mut idx = DirIndex::default();
        let mut feed = Feed::default();
        let root = arena.add_root(Path::new("/t"));
        idx.insert_root(Path::new("/t"), root);
        let entries: Vec<DirRec> = (0..1000)
            .map(|i| rec(&format!("f{i:04}"), 1, i % 10 == 0))
            .collect();
        feed.push(PathBuf::from("/t"), entries);
        // a deadline that has already passed: one slice per call, in order
        let past = Some(Instant::now());
        assert!(!feed.apply(&mut arena, &mut idx, past));
        assert_eq!(arena.nodes.len(), 1 + SLICE);
        assert!(!feed.apply(&mut arena, &mut idx, past));
        assert_eq!(arena.nodes.len(), 1 + 2 * SLICE);
        // and then the rest in one go
        assert!(feed.apply(&mut arena, &mut idx, None));
        assert_eq!(arena.nodes.len(), 1001);
        let names: Vec<&str> = arena.child_list(root)[..5]
            .iter()
            .map(|&i| arena.nodes[i as usize].name.as_str())
            .collect();
        assert_eq!(names, ["f0000", "f0001", "f0002", "f0003", "f0004"]);
        let n = &arena.nodes[root as usize];
        assert_eq!((n.size, n.files, n.dirs), (1000, 900, 100));
        assert_eq!(idx.len(), 101); // the root and its 100 folders
    }

    #[test]
    fn per_entry_runs_go_in_as_batches_in_order() {
        let mut arena = Arena::new();
        let mut idx = DirIndex::default();
        let mut feed = Feed::default();
        let root = arena.add_root(Path::new("/t"));
        idx.insert_root(Path::new("/t"), root);
        let entry = |parent: &str, name: &str, is_dir: bool| NewEntry {
            parent: PathBuf::from(parent),
            name: name.into(),
            size: 2,
            is_dir,
        };
        feed.entry(&mut arena, &mut idx, entry("/t", "a", true));
        feed.entry(&mut arena, &mut idx, entry("/t/a", "inside", false));
        feed.entry(&mut arena, &mut idx, entry("/gone", "orphan", false));
        feed.entry(&mut arena, &mut idx, entry("/t", "b", false));
        feed.end_batch(&mut arena, &mut idx);
        assert_eq!(feed.dropped(), 1);
        let names: Vec<&str> = arena
            .child_list(root)
            .iter()
            .map(|&i| arena.nodes[i as usize].name.as_str())
            .collect();
        assert_eq!(names, ["a", "b"]);
        let n = &arena.nodes[root as usize];
        assert_eq!((n.size, n.files, n.dirs), (6, 2, 1));
        assert_eq!(idx.get(&arena.nodes, Path::new("/t/a")), Some(root + 1));
    }

    #[test]
    fn the_index_finds_a_folder_by_its_path_and_no_other() {
        let mut a = Arena::new();
        let mut idx = DirIndex::default();
        // a root given with a slash too many, and deeper than one part
        let root = a.add_root(Path::new("/t/disk/"));
        idx.insert_root(Path::new("/t/disk/"), root);
        let x = a.insert(root, "x".into(), 0, true);
        idx.insert_child(hash_path(Path::new("/t/disk")), "x", x);
        let y = a.insert(x, "y".into(), 0, true);
        idx.insert_child(hash_path(Path::new("/t/disk/x")), "y", y);
        a.insert(y, "f".into(), 1, false);
        // the same folder, written either way
        assert_eq!(idx.get(&a.nodes, Path::new("/t/disk")), Some(root));
        assert_eq!(idx.get(&a.nodes, Path::new("/t/disk/")), Some(root));
        assert_eq!(idx.get(&a.nodes, Path::new("/t/disk/x")), Some(x));
        assert_eq!(idx.get(&a.nodes, Path::new("/t/disk/x/y")), Some(y));
        // what is not a folder that was made: below a file, or to the side
        assert_eq!(idx.get(&a.nodes, Path::new("/t/disk/x/y/f")), None);
        assert_eq!(idx.get(&a.nodes, Path::new("/t/disk/x/z")), None);
        assert_eq!(idx.get(&a.nodes, Path::new("/t/disk/z")), None);
        assert_eq!(idx.get(&a.nodes, Path::new("/t")), None);
        assert_eq!(idx.get(&a.nodes, Path::new("/other/disk/x")), None);
    }

    #[test]
    fn a_folder_hashes_the_same_from_its_path_and_from_its_parent() {
        let mut path = PathBuf::from("/Volumes/Disk/用户");
        let mut h = hash_path(&path);
        for part in [
            "me",
            "Library",
            "Application Support",
            "xcode",
            "DerivedData",
            "缓存",
            "Фотографии",
            "a-name-that-runs-on-for-quite-a-while-and-then-some-more",
        ] {
            path.push(part);
            h = mixed(h, part.as_bytes());
            assert_eq!(h, hash_path(&path), "{}", path.display());
        }
        // and a hash takes nothing from the slash that a path may end with
        // (a push of "/" would replace the path: it is absolute)
        let slashed = PathBuf::from(format!("{}/", path.display()));
        assert_eq!(hash_path(&slashed), h);
    }

    #[test]
    fn a_hundred_thousand_folders_do_not_share_a_hash() {
        let mut idx = DirIndex::default();
        for i in 0..100_000u32 {
            let p = format!("/t/folder-{}/sub-{}/x", i % 997, i);
            idx.put(hash_path(Path::new(&p)), i);
        }
        assert_eq!(idx.len(), 100_000);
        assert!(idx.shared.is_empty());
    }

    #[test]
    fn two_folders_with_one_hash_are_told_apart_by_the_tree() {
        let mut a = Arena::new();
        let mut idx = DirIndex::default();
        let root = a.add_root(Path::new("/t"));
        let p = a.insert(root, "a".into(), 0, true);
        let q = a.insert(root, "b".into(), 0, true);
        idx.put(7, p);
        idx.put(7, q);
        assert_eq!(idx.len(), 2);
        assert_eq!(idx.get_hashed(&a.nodes, 7, Path::new("/t/a")), Some(p));
        assert_eq!(idx.get_hashed(&a.nodes, 7, Path::new("/t/b")), Some(q));
        assert_eq!(idx.get_hashed(&a.nodes, 7, Path::new("/t/c")), None);
        assert_eq!(idx.get_hashed(&a.nodes, 7, Path::new("/t/a/b")), None);
        idx.retain(|n| n != p);
        assert_eq!(idx.get_hashed(&a.nodes, 7, Path::new("/t/b")), Some(q));
        assert_eq!(idx.get_hashed(&a.nodes, 7, Path::new("/t/a")), None);
        assert_eq!(idx.len(), 1);
    }

    #[test]
    fn a_location_s_root_comes_and_goes_by_its_path() {
        let mut a = Arena::new();
        let mut idx = DirIndex::default();
        let old = a.add_root(Path::new("/t"));
        idx.insert_root(Path::new("/t"), old);
        assert_eq!(idx.get(&a.nodes, Path::new("/t")), Some(old));
        idx.remove_root(Path::new("/t"), old);
        assert_eq!(idx.get(&a.nodes, Path::new("/t")), None);
        let new = a.add_root(Path::new("/t"));
        idx.insert_root(Path::new("/t"), new);
        assert_eq!(idx.get(&a.nodes, Path::new("/t")), Some(new));
    }

    #[test]
    fn a_node_is_one_cache_line() {
        assert_eq!(std::mem::size_of::<Node>(), 64);
        assert_eq!(std::mem::align_of::<Node>(), 64);
        // and what a step along the siblings reads is in it
        for field in [
            std::mem::offset_of!(Node, size),
            std::mem::offset_of!(Node, next_sibling),
            std::mem::offset_of!(Node, is_dir),
        ] {
            assert!(field < 64, "{field}");
        }
        assert_eq!(Link::new(0).get(), Some(0));
        assert_eq!(Link::new(7).get(), Some(7));
        assert_eq!(Link::NONE.get(), None);
        assert!(Link::new(1).is_some() && Link::NONE.is_none());
    }

    /// A tree of `n` one-byte files in folders of a thousand.
    fn big_tree(a: &mut Arena, name: &str, n: usize) -> u32 {
        let root = a.add_root(Path::new(name));
        let mut folder = root;
        for i in 0..n {
            if i % 1000 == 0 {
                folder = a.insert(root, format!("d{i}"), 0, true);
            }
            a.insert(folder, format!("f{i}"), 1, false);
        }
        root
    }

    #[test]
    fn a_killed_tree_gives_its_chunks_back() {
        let mut a = Arena::new();
        let root = big_tree(&mut a, "/gone", 70_000);
        let len = a.nodes.len();
        assert_eq!(a.nodes.held(), 2, "more nodes than one chunk holds");
        a.kill_tree(root);
        // the full chunk went back; the one new nodes go into stays
        assert_eq!(a.nodes.held(), 1);
        assert_eq!(a.nodes.len(), len, "an index is never used twice");
        for i in 0..len {
            let n = &a.nodes[i];
            assert!(n.dead, "{i}");
            assert!(n.name.is_empty(), "{i}");
        }
        // a new tree goes on from where the old one ended
        let new = big_tree(&mut a, "/new", 3);
        assert_eq!(new as usize, len);
        assert_eq!(a.nodes[new as usize].size, 3);
        // killing what is already gone does nothing
        a.kill_tree(root);
        assert_eq!(a.nodes.held(), 1);
    }

    #[test]
    fn a_chunk_stays_while_any_tree_in_it_lives() {
        let mut a = Arena::new();
        let first = a.add_root(Path::new("/first"));
        let second = a.add_root(Path::new("/second"));
        // the two trees take turns, so they share every chunk
        for i in 0..70_000usize {
            let under = if i % 2 == 0 { first } else { second };
            a.insert(under, format!("f{i}"), 1, false);
        }
        assert_eq!(a.nodes.held(), 2);
        a.kill_tree(first);
        assert_eq!(a.nodes.held(), 2, "the other tree is still in them");
        assert!(!a.nodes[second as usize].dead);
        assert_eq!(a.nodes[second as usize].size, 35_000);
        assert_eq!(a.child_list(second).len(), 35_000);
        assert_eq!(
            a.child_list(second)
                .iter()
                .filter(|&&i| a.nodes[i as usize].dead)
                .count(),
            0
        );
        a.kill_tree(second);
        assert_eq!(a.nodes.held(), 1);
    }

    #[test]
    #[should_panic(expected = "its chunk was given back")]
    fn writing_into_a_given_back_chunk_is_a_bug() {
        let mut a = Arena::new();
        let root = big_tree(&mut a, "/gone", 70_000);
        a.kill_tree(root);
        a.nodes[5].size = 1;
    }

    #[test]
    fn what_the_bin_took_is_not_counted_again() {
        let mut a = Arena::new();
        let root = a.add_root(Path::new("/x"));
        let gone = a.insert(root, "gone".into(), 10, true);
        let kept = a.insert(root, "kept".into(), 5, false);
        a.insert(gone, "inner".into(), 10, false);
        a.remove_subtree(root, gone);
        assert!(a.nodes[gone as usize].dead);
        assert!(!a.nodes[kept as usize].dead);
        a.kill_tree(root);
        assert!(a.nodes[kept as usize].dead);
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
        assert_eq!(a.nodes[r as usize].last_child.get(), Some(keep));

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
