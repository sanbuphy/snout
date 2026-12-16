//! Treemap layout: turns the children of the viewed node into a flat list of
//! cells. One squarified treemap (Bruls et al.) per nesting level; the long
//! tail of tiny siblings is merged into a single synthetic cell so readable
//! names stay readable.

use std::collections::HashMap;

use eframe::egui::{Pos2, Rect, Vec2};

use crate::kind::Kind;
use crate::scan::{Arena, Node};
use crate::treemap;

use super::{Matcher, Root};

/// Height of the name band of a folder that shows its children.
pub const HEADER_H: f32 = 16.0;
/// A folder only gets a name band when it is at least this large.
pub const MIN_HEADER_W: f32 = 56.0;
pub const MIN_HEADER_H: f32 = 44.0;
/// Gap between a folder frame and the cells inside it.
pub const GUTTER: f32 = 3.0;
/// Half of the gap between sibling cells.
pub const GAP: f32 = 0.75;
/// Cells thinner than this are not drawn at all.
pub const MIN_PX: f32 = 1.5;
/// A folder smaller than this never shows its children.
pub const MIN_EXPAND: f32 = 14.0;
/// How many of the items merged into the small-items block a cell keeps, to
/// name in its tooltip.
pub const TINY_KEPT: usize = 16;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Opts {
    pub show_files: bool,
    pub show_free: bool,
    /// siblings that would get less than this many pixels on a side are merged
    /// into one block; 0 lays every item out separately
    pub tiny_px: f32,
}

#[derive(Clone, Debug)]
pub struct Cell {
    /// `None` for synthetic cells (merged small items, free space)
    pub node: Option<u32>,
    pub rect: Rect,
    /// share of the view's total size
    pub frac: f64,
    /// a folder whose children are laid out inside it
    pub has_inner: bool,
    /// file kind (files) or package kind (folders)
    pub kind: Kind,
    /// (bytes, count): merged small items, or (bytes, 0) for free space
    pub tiny: Option<(u64, u32)>,
    /// the first `TINY_KEPT` nodes merged into the small-items cell, largest first
    pub tiny_items: Vec<u32>,
    pub free: bool,
    /// name matches the active search
    pub hit: bool,
}

/// Height of the name band to reserve inside `r` (0 when too small).
pub fn header_h(r: Rect) -> f32 {
    if r.height() >= MIN_HEADER_H && r.width() >= MIN_HEADER_W {
        HEADER_H
    } else {
        0.0
    }
}

/// A folder's child with all the layout asks of it: how big, which node,
/// and whether it is a folder itself. Kept together on purpose — sorting
/// these sorts neighbouring keys, it does not walk through the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kid {
    pub size: u64,
    pub node: u32,
    pub is_dir: bool,
}

fn kid(n: &Node, node: u32) -> Kid {
    Kid {
        size: n.size,
        node,
        is_dir: n.is_dir,
    }
}

/// Largest first; ties go to the earlier node, so nothing flickers between
/// two frames or two scans.
fn larger_first(a: &Kid, b: &Kid) -> std::cmp::Ordering {
    b.size.cmp(&a.size).then(a.node.cmp(&b.node))
}

/// The children of one folder as they were last laid out: a memo of their
/// order. Sizes change while a scan runs and children keep arriving, so a
/// memo is checked against the tree every time it is used, and corrected only
/// where it has gone wrong — which, frame to frame, is a small minority of
/// folders (files never change, and a folder rarely overtakes its next
/// bigger sibling within a frame or two).
#[derive(Default)]
struct Kids {
    /// the children in insertion order, with the sizes they were last seen at
    seen: Vec<Kid>,
    /// positions into `seen`, largest first
    order: Vec<u32>,
    /// `seen` in `order`, ready to be handed out
    sorted: Vec<Kid>,
}

/// What one layout leaves for the next: the order memos, and a buffer to
/// read children into so they are not allocated for every folder.
#[derive(Default)]
pub struct Memos {
    folders: HashMap<u32, Kids>,
    buffer: Vec<Kid>,
}

impl Memos {
    /// Forget every memo (the tree changed in a way the checks would not
    /// notice, or the memos are simply no longer wanted).
    pub fn clear(&mut self) {
        self.folders.clear();
    }

    /// Children of `idx`, largest first.
    pub fn children(&mut self, arena: &Arena, idx: u32) -> Vec<Kid> {
        let buffer = &mut self.buffer;
        buffer.clear();
        let mut c = arena.nodes[idx as usize].first_child;
        while let Some(i) = c.get() {
            let n = &arena.nodes[i as usize];
            buffer.push(kid(n, i));
            c = n.next_sibling;
        }
        let memo = self.folders.entry(idx).or_default();
        if *buffer == memo.seen {
            return memo.sorted.clone();
        }
        // Children are appended, so the ones seen before keep their positions
        // unless one was detached.
        let same_nodes = buffer.len() == memo.seen.len()
            && buffer.iter().zip(&memo.seen).all(|(a, b)| a.node == b.node);
        let still_sorted = same_nodes
            && memo.order.windows(2).all(|w| {
                larger_first(&buffer[w[0] as usize], &buffer[w[1] as usize])
                    != std::cmp::Ordering::Greater
            });
        if !still_sorted {
            memo.order.clear();
            memo.order.extend(0..buffer.len() as u32);
            memo.order
                .sort_unstable_by(|&a, &b| larger_first(&buffer[a as usize], &buffer[b as usize]));
        }
        memo.sorted.clear();
        memo.sorted
            .extend(memo.order.iter().map(|&p| buffer[p as usize]));
        std::mem::swap(&mut memo.seen, buffer);
        memo.sorted.clone()
    }
}

fn include(k: &Kid, show_files: bool) -> bool {
    k.size > 0 && (k.is_dir || show_files)
}

/// Lay out the current view inside `bounds`.
pub fn build(
    arena: &Arena,
    roots: &[Root],
    current: Option<u32>,
    bounds: Rect,
    opts: Opts,
    memos: &mut Memos,
    matcher: Option<&Matcher>,
) -> Vec<Cell> {
    let view_children: Vec<Kid> = match current {
        None => {
            let mut v: Vec<Kid> = roots
                .iter()
                .map(|r| kid(&arena.nodes[r.node as usize], r.node))
                .collect();
            v.sort_unstable_by(larger_first);
            v
        }
        Some(i) => memos.children(arena, i),
    };
    let mut total: u64 = view_children
        .iter()
        .filter(|k| include(k, opts.show_files))
        .map(|k| k.size)
        .sum();
    // The view of a whole volume includes its free space as a real-sized
    // block. A folder's map shows only what was scanned: a 13 GiB folder on a
    // disk with 90 GiB free would otherwise be a thin strip beside the
    // hatching. (How full the volume is stays on the folder's card.)
    let free_bytes: Option<u64> = match current {
        Some(c) if opts.show_free && arena.nodes[c as usize].is_root => roots
            .iter()
            .find(|r| r.node == c)
            .filter(|r| r.volume_root)
            .and_then(|r| r.volume)
            .filter(|v| v.free > 0)
            .map(|v| v.free),
        _ => None,
    };
    if let Some(f) = free_bytes {
        total += f;
    }

    let mut cells = Vec::new();
    let mut tail_items: Vec<u32> = Vec::new();
    layout_level(
        arena,
        &view_children,
        bounds,
        total,
        opts,
        free_bytes,
        &mut cells,
        memos,
        &mut tail_items,
    );

    if let Some(m) = matcher {
        for c in &mut cells {
            if let Some(n) = c.node {
                if m.is_match(&arena.nodes[n as usize].name) {
                    c.hit = true;
                }
            }
        }
    }
    cells
}

#[derive(Clone, Copy)]
enum Tag {
    Item(Kid),
    Tiny(u64, u32),
    Free(u64),
}

// One argument per input the layout reads; a struct would just move them.
#[allow(clippy::too_many_arguments)]
fn layout_level(
    arena: &Arena,
    children: &[Kid],
    rect: Rect,
    view_total: u64,
    opts: Opts,
    free_bytes: Option<u64>,
    cells: &mut Vec<Cell>,
    memos: &mut Memos,
    tail_items: &mut Vec<u32>,
) {
    let mut items: Vec<Kid> = children
        .iter()
        .filter(|k| include(k, opts.show_files))
        .copied()
        .collect();
    if items.is_empty() {
        return;
    }

    // Siblings too small to be worth a cell of their own are merged into one
    // dotted block. "Too small" is judged in this rectangle: an item that
    // would get less than `tiny_px` pixels on a side. Items are sorted
    // descending, so the tail is a suffix.
    let mut tiny: Option<(u64, u32)> = None;
    tail_items.clear();
    if opts.tiny_px > 0.0 && rect.area() > 0.0 && items.len() > 12 {
        let level_total: f64 = items.iter().map(|k| k.size as f64).sum();
        let side = opts.tiny_px as f64;
        let threshold = level_total * side * side / rect.area() as f64;
        let k = items.partition_point(|k| k.size as f64 >= threshold);
        let tail_count = (items.len() - k) as u32;
        if tail_count >= 8 {
            let tail_sum: u64 = items[k..].iter().map(|k| k.size).sum();
            // the first few, largest first: a tooltip lists ten of them, and
            // a folder can merge a hundred thousand
            tail_items.extend(items[k..].iter().take(TINY_KEPT).map(|k| k.node));
            items.truncate(k);
            if tail_sum > 0 {
                tiny = Some((tail_sum, tail_count));
            }
        }
    }

    // combined entries keep squarify's sorted-descending precondition while
    // mixing real items with the synthetic tiny/free trailers
    let mut entries: Vec<(f64, Tag)> = items
        .iter()
        .map(|k| (k.size as f64, Tag::Item(*k)))
        .collect();
    if let Some((bytes, count)) = tiny {
        entries.push((bytes as f64, Tag::Tiny(bytes, count)));
    }
    if let Some(f) = free_bytes {
        entries.push((f as f64, Tag::Free(f)));
    }
    if entries.len() > 1 {
        entries.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    }
    let weights: Vec<f64> = entries.iter().map(|x| x.0).collect();
    let rects = treemap::squarify(
        &weights,
        treemap::Rect {
            x: rect.min.x,
            y: rect.min.y,
            w: rect.width(),
            h: rect.height(),
        },
    );
    let min = MIN_PX;
    let to_rect = |r: treemap::Rect| Rect::from_min_size(Pos2::new(r.x, r.y), Vec2::new(r.w, r.h));

    for (k, &(size, tag)) in entries.iter().enumerate() {
        let frac = if view_total > 0 {
            size / view_total as f64
        } else {
            0.0
        };
        match tag {
            Tag::Tiny(bytes, count) => {
                if rects[k].w >= min && rects[k].h >= min {
                    cells.push(Cell {
                        node: None,
                        rect: to_rect(rects[k]),
                        frac,
                        has_inner: false,
                        kind: Kind::Other,
                        tiny: Some((bytes, count)),
                        tiny_items: tail_items.clone(),
                        free: false,
                        hit: false,
                    });
                }
                continue;
            }
            Tag::Free(bytes) => {
                if rects[k].w >= min && rects[k].h >= min {
                    cells.push(Cell {
                        node: None,
                        rect: to_rect(rects[k]),
                        frac,
                        has_inner: false,
                        kind: Kind::Other,
                        tiny: Some((bytes, 0)),
                        tiny_items: Vec::new(),
                        free: true,
                        hit: false,
                    });
                }
                continue;
            }
            Tag::Item(kid) => {
                let r = to_rect(rects[k]);
                if r.width() < min || r.height() < min {
                    continue;
                }
                let idx = kid.node;
                let n = &arena.nodes[idx as usize];
                let cell = Cell {
                    node: Some(idx),
                    rect: r,
                    frac,
                    has_inner: false,
                    kind: n.kind,
                    tiny: None,
                    tiny_items: Vec::new(),
                    free: false,
                    hit: false,
                };
                // folders big enough to show something inside are expanded —
                // but only when their children really are what fills them
                // (a folder that is mostly its own directory entry, holding a
                // stray tiny file, is shown as one tile)
                if kid.is_dir
                    && n.first_child.is_some()
                    && r.width() >= MIN_EXPAND
                    && r.height() >= MIN_EXPAND
                {
                    let kids = memos.children(arena, idx);
                    let kids_sum: u64 = kids
                        .iter()
                        .filter(|k| include(k, opts.show_files))
                        .map(|k| k.size)
                        .sum();
                    if kids_sum > 0 && kids_sum.saturating_mul(2) >= kid.size {
                        cells.push(Cell {
                            has_inner: true,
                            ..cell
                        });
                        let mut inner = r.shrink2(Vec2::new(GUTTER, GUTTER));
                        inner.min.y += header_h(r);
                        let before = cells.len();
                        layout_level(
                            arena, &kids, inner, view_total, opts, None, cells, memos, tail_items,
                        );
                        // every child is too small to draw: show the folder as
                        // one solid tile instead of an empty frame
                        if cells.len() == before {
                            if let Some(last) = cells.last_mut() {
                                last.has_inner = false;
                            }
                        }
                        continue;
                    }
                }
                cells.push(cell);
            }
        }
    }
}

/// Deepest cell containing `p` (cells are stored parents-first).
pub fn hit_test(cells: &[Cell], p: Pos2) -> Option<usize> {
    (0..cells.len()).rev().find(|&i| cells[i].rect.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena_with_sizes(sizes: &[u64]) -> (Arena, u32) {
        let mut a = Arena::new();
        let r = a.add_root(std::path::Path::new("/t"));
        for (i, s) in sizes.iter().enumerate() {
            a.insert(r, format!("f{i:04}"), *s, false);
        }
        (a, r)
    }

    fn opts() -> Opts {
        Opts {
            show_files: true,
            show_free: false,
            tiny_px: 8.0,
        }
    }

    #[test]
    fn cells_cover_the_view_without_leaving_it() {
        let (arena, r) = arena_with_sizes(&(1u64..=400).map(|i| 1000 * i * i).collect::<Vec<_>>());
        let bounds = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(900.0, 600.0));
        let mut cache = Memos::default();
        let cells = build(&arena, &[], Some(r), bounds, opts(), &mut cache, None);
        assert!(cells.len() >= 12);
        for c in &cells {
            assert!(
                c.rect.width() >= 2.0 && c.rect.height() >= 2.0,
                "degenerate {c:?}"
            );
            assert!(
                bounds.contains_rect(c.rect),
                "cell escapes the view: {:?}",
                c.rect
            );
        }
        // merged tail carries the items for the hover roster
        let merged: Vec<&Cell> = cells
            .iter()
            .filter(|c| c.tiny.is_some() && !c.free)
            .collect();
        assert_eq!(merged.len(), 1);
        assert!(!merged[0].tiny_items.is_empty());
    }

    #[test]
    fn folders_reserve_a_header_and_keep_children_inside() {
        let mut a = Arena::new();
        let r = a.add_root(std::path::Path::new("/t"));
        let d = a.insert(r, "Movies".into(), 4096, true);
        for i in 0..6 {
            a.insert(d, format!("clip{i}.mov"), 500_000_000, false);
        }
        a.insert(r, "other".into(), 100_000, false);
        a.insert(r, "Empty-ish".into(), 900_000_000, true);
        a.insert(r + 3, "tiny.txt".into(), 3, false);
        let bounds = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(1000.0, 700.0));
        let mut cache = Memos::default();
        let cells = build(&a, &[], Some(r), bounds, opts(), &mut cache, None);
        let folder = cells
            .iter()
            .find(|c| c.node == Some(d))
            .expect("folder cell");
        assert!(folder.has_inner);
        assert!(header_h(folder.rect) > 0.0);
        let inner_top = folder.rect.min.y + GUTTER + HEADER_H;
        let top_level: Vec<u32> = a.child_list(r);
        for c in cells
            .iter()
            .filter(|c| c.node.is_some_and(|n| !top_level.contains(&n)))
        {
            assert!(
                c.rect.min.y >= inner_top - 0.01,
                "child under the header: {:?}",
                c.rect
            );
            assert!(
                folder.rect.contains_rect(c.rect),
                "child escapes folder: {:?}",
                c.rect
            );
        }
        assert_eq!(folder.kind, Kind::Other);
        assert_eq!(
            cells.iter().find(|c| c.node == Some(d + 1)).unwrap().kind,
            Kind::Video
        );
        // a folder whose only child can never be drawn is a solid tile
        let hollow = cells.iter().find(|c| c.node == Some(r + 3)).unwrap();
        assert!(
            !hollow.has_inner,
            "folder with an undrawable child must not be an empty frame"
        );
    }

    #[test]
    fn a_small_folder_is_not_split() {
        let mut a = Arena::new();
        let r = a.add_root(std::path::Path::new("/t"));
        let d = a.insert(r, "Safari.app".into(), 9_000_000, true);
        a.insert(d, "bin".into(), 10, false);
        a.insert(r, "big".into(), 100_000_000, false);
        let bounds = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(400.0, 200.0));
        let mut cache = Memos::default();
        let cells = build(&a, &[], Some(r), bounds, opts(), &mut cache, None);
        let folder = cells.iter().find(|c| c.node == Some(d)).unwrap();
        assert!(!folder.has_inner);
        assert_eq!(folder.kind, Kind::App);
    }

    #[test]
    fn search_marks_matching_cells() {
        let (mut arena, r) = arena_with_sizes(&[5000, 4000, 3000]);
        arena.nodes[r as usize + 1].name = "Report.PDF".into();
        let m = crate::app::Matcher::new("pdf");
        let bounds = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(300.0, 200.0));
        let mut cache = Memos::default();
        let cells = build(&arena, &[], Some(r), bounds, opts(), &mut cache, Some(&m));
        let hits: Vec<u32> = cells
            .iter()
            .filter(|c| c.hit)
            .filter_map(|c| c.node)
            .collect();
        assert_eq!(hits, vec![r + 1]);
    }
}
