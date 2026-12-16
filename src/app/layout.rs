//! Treemap layout: turns the children of the viewed node into a flat list of
//! cells. One squarified treemap (Bruls et al.) per nesting level; the long
//! tail of tiny siblings is merged into a single synthetic cell so readable
//! names stay readable.

use std::collections::HashMap;

use eframe::egui::{Pos2, Rangef, Rect, Vec2};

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

/// Where the arrow keys can rest: every cell with something to act on. A
/// folder that shows its children is rested on by its name band, where the
/// pointer rests on it; the merged small items and the free space are no
/// stops — there is nothing to act on there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    pub node: u32,
    pub rect: Rect,
}

/// The rectangle the keyboard rests on when it is on `c`.
pub fn stop_of(c: &Cell) -> Option<Stop> {
    let r = c.rect;
    if c.has_inner {
        if header_h(r) <= 0.0 {
            return None;
        }
        // the band, with the frame's gutter above it
        return c.node.map(|node| Stop {
            node,
            rect: Rect::from_min_max(r.min, Pos2::new(r.right(), r.top() + GUTTER + HEADER_H)),
        });
    }
    c.node.map(|node| Stop { node, rect: r })
}

/// Every place the arrow keys can rest, in the order of the cells.
pub fn stops(cells: &[Cell]) -> impl Iterator<Item = Stop> + '_ {
    cells.iter().filter_map(stop_of)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Left,
    Right,
    Up,
    Down,
}

/// How far the ranges are apart: 0 where they overlap.
fn apart(a: Rangef, b: Rangef) -> f32 {
    (a.min.max(b.min) - a.max.min(b.max)).max(0.0)
}

/// The stop an arrow key goes to from `from`: the nearest one that lies in
/// that direction — nearest by the gap between the two and by how far they
/// are from sharing a line — and of two at the same distance, the one whose
/// middle is nearer. `None` at an edge, where there is none.
pub fn neighbour(cells: &[Cell], from: Stop, dir: Dir) -> Option<Stop> {
    let sideways = matches!(dir, Dir::Left | Dir::Right);
    let (along, across) = if sideways {
        (from.rect.x_range(), from.rect.y_range())
    } else {
        (from.rect.y_range(), from.rect.x_range())
    };
    let mut best: Option<(f32, f32, Stop)> = None;
    for s in stops(cells) {
        if s.node == from.node {
            continue;
        }
        let (their_along, their_across) = if sideways {
            (s.rect.x_range(), s.rect.y_range())
        } else {
            (s.rect.y_range(), s.rect.x_range())
        };
        // how much of `along` lies between the two: negative when they overlap
        let between = match dir {
            Dir::Right | Dir::Down => their_along.min - along.max,
            Dir::Left | Dir::Up => along.min - their_along.max,
        };
        if between < -0.5 {
            continue; // it does not lie in that direction
        }
        let near = between.max(0.0) + apart(their_across, across);
        let middle = (their_across.center() - across.center()).abs();
        if best.is_none_or(|b| (near, middle) < (b.0, b.1)) {
            best = Some((near, middle, s));
        }
    }
    best.map(|b| b.2)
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

#[cfg(test)]
mod keyboard_tests {
    use super::*;

    fn cell(node: u32, min: (f32, f32), max: (f32, f32)) -> Cell {
        Cell {
            node: Some(node),
            rect: Rect::from_min_max(Pos2::new(min.0, min.1), Pos2::new(max.0, max.1)),
            frac: 0.0,
            has_inner: false,
            kind: Kind::Other,
            tiny: None,
            tiny_items: Vec::new(),
            free: false,
            hit: false,
        }
    }

    fn here(min: (f32, f32), max: (f32, f32)) -> Stop {
        Stop {
            node: 1,
            rect: Rect::from_min_max(Pos2::new(min.0, min.1), Pos2::new(max.0, max.1)),
        }
    }

    fn options() -> Opts {
        Opts {
            show_files: true,
            show_free: false,
            tiny_px: 8.0,
        }
    }

    #[test]
    fn an_arrow_key_takes_the_nearest_stop_in_its_direction() {
        let (min, max) = ((0.0, 0.0), (100.0, 100.0));
        // beside it, beside it and lower, and in line but far
        let cells = [
            cell(1, min, max),
            cell(2, (101.5, 0.0), (200.0, 100.0)),
            cell(3, (101.5, 130.0), (200.0, 230.0)),
            cell(4, (300.0, 40.0), (400.0, 60.0)),
        ];
        let to = |cells: &[Cell], dir: Dir| neighbour(cells, here(min, max), dir).map(|s| s.node);
        assert_eq!(to(&cells, Dir::Right), Some(2));
        assert_eq!(to(&cells, Dir::Down), Some(3));
        assert_eq!(to(&cells, Dir::Left), None, "at the left edge");
        assert_eq!(to(&cells, Dir::Up), None, "at the top edge");

        // without the one beside it: the next one along is taken before the
        // one in line, far away
        let without = [&cells[0], &cells[2], &cells[3]].map(|c| c.clone());
        assert_eq!(to(&without, Dir::Right), Some(3));

        // of two at the same distance, the one whose middle is nearer
        let tall = ((0.0, 30.0), (100.0, 130.0));
        let stacked = [
            cell(1, tall.0, tall.1),
            cell(6, (101.5, 0.0), (200.0, 70.0)),
            cell(7, (101.5, 70.0), (200.0, 140.0)),
        ];
        let nearest = neighbour(&stacked, here(tall.0, tall.1), Dir::Right)
            .unwrap()
            .node;
        assert_eq!(nearest, 7);

        // what reaches past the edge it starts from does not lie beside it
        let across = [cell(1, min, max), cell(9, (50.0, 150.0), (200.0, 250.0))];
        assert_eq!(to(&across, Dir::Right), None);
        assert_eq!(to(&across, Dir::Down), Some(9));
    }

    #[test]
    fn a_folder_that_shows_its_children_is_rested_on_by_its_name_band() {
        let mut a = Arena::new();
        let r = a.add_root(std::path::Path::new("/t"));
        let d = a.insert(r, "Movies".into(), 3_000_000_000, true);
        for i in 0..6 {
            a.insert(d, format!("clip{i}.mov"), 500_000_000, false);
        }
        a.insert(r, "other".into(), 100_000, false);
        let bounds = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(1000.0, 700.0));
        let cells = build(
            &a,
            &[],
            Some(r),
            bounds,
            options(),
            &mut Memos::default(),
            None,
        );
        let frame = cells.iter().find(|c| c.node == Some(d)).unwrap().rect;
        let band = stops(&cells)
            .find(|s| s.node == d)
            .expect("the folder is a stop");
        assert_eq!(band.rect.height(), GUTTER + HEADER_H);
        assert_eq!(band.rect.left(), frame.left());
        assert_eq!(band.rect.right(), frame.right());
        // the band is where the pointer rests on the folder itself, not on a child
        let over = hit_test(&cells, band.rect.center()).unwrap();
        assert_eq!(cells[over].node, Some(d));
        // the largest item is where the keyboard is brought to
        assert_eq!(stops(&cells).next().map(|s| s.node), Some(d));
        // every cell with something to act on is a stop, and nothing else is
        assert_eq!(
            stops(&cells).count(),
            cells.iter().filter(|c| c.node.is_some()).count()
        );
    }

    #[test]
    fn merged_small_items_are_no_stops() {
        let mut a = Arena::new();
        let r = a.add_root(std::path::Path::new("/t"));
        for (i, s) in (1u64..=400).map(|i| 1000 * i * i).enumerate() {
            a.insert(r, format!("f{i:04}"), s, false);
        }
        let bounds = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(900.0, 600.0));
        let cells = build(
            &a,
            &[],
            Some(r),
            bounds,
            options(),
            &mut Memos::default(),
            None,
        );
        assert!(
            cells.iter().any(|c| c.node.is_none() && c.tiny.is_some()),
            "the long tail is merged"
        );
        assert_eq!(
            stops(&cells).count(),
            cells.iter().filter(|c| c.node.is_some()).count()
        );
    }
}
