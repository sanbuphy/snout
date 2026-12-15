//! Automated GUI self-test (`snout --selftest PATH…`): drives the real app
//! through navigation, search, the open dialog, an incremental delete and
//! the list browser — without a pointer — checks every result, prints
//! `[selftest] SHOT <name>` wherever a screenshot belongs, and exits with 0
//! when every check passed and 1 otherwise.
//!
//! The destructive step only runs when the scanned folder lives under the
//! system temp directory; elsewhere it is skipped. `scripts/selftest.py`
//! builds a disposable demo tree and feeds it to this.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::fmtutil::{human_count, human_size};
use crate::util::shorten;

use super::{App, ListSort, ListState, MenuState, RootStatus};

pub struct Selftest {
    start: Instant,
    mark: Instant,
    phase: u32,
    frames: u32,
    checks: Vec<(&'static str, bool, String)>,
    nav_from: Option<u32>,
    entered: Option<u32>,
    /// the file that was trashed: (name, parent path)
    trashed: Option<(String, PathBuf)>,
    view_before_delete: Option<Option<u32>>,
    list_row: Option<u32>,
    /// the visible file the menu and the dialogs are shown for
    file: Option<u32>,
    /// when every scan was first seen finished (lets the UI settle first)
    settled_at: Option<Instant>,
}

/// A file cell big enough to read and click.
fn visible_file(app: &App) -> Option<u32> {
    app.cells
        .iter()
        .filter(|c| c.rect.width() > 50.0 && c.rect.height() > 24.0)
        .filter_map(|c| c.node)
        .find(|&n| !app.arena.nodes[n as usize].is_dir)
}

/// The path below the current view to the folder with the largest file in it,
/// at most three levels down. Hidden folders are skipped so the screenshots
/// look like everyday browsing.
fn folder_with_files(app: &App) -> Option<Vec<u32>> {
    let size = |i: u32| app.arena.nodes[i as usize].size;
    let mut best: Option<(u64, Vec<u32>)> = None;
    let mut stack = vec![(app.current?, Vec::new())];
    while let Some((dir, path)) = stack.pop() {
        if path.len() == 3 {
            continue;
        }
        for k in app.arena.child_list(dir) {
            let n = &app.arena.nodes[k as usize];
            if !n.is_dir || n.name.starts_with('.') {
                continue;
            }
            let mut below = path.clone();
            below.push(k);
            let largest_file = app
                .arena
                .child_list(k)
                .into_iter()
                .filter(|&c| !app.arena.nodes[c as usize].is_dir)
                .map(size)
                .max()
                .unwrap_or(0);
            if largest_file > 0 && best.as_ref().is_none_or(|b| largest_file > b.0) {
                best = Some((largest_file, below.clone()));
            }
            stack.push((k, below));
        }
    }
    best.map(|b| b.1)
}

/// A one-character query with a hit below `inside`: the first letter or digit
/// of the largest file there.
fn search_query(app: &App, inside: u32) -> String {
    app.top_files
        .iter()
        .find(|t| app.is_in_subtree(Some(t.node), inside))
        .and_then(|t| t.name.chars().find(char::is_ascii_alphanumeric))
        .map(|c| c.to_string())
        .unwrap_or_else(|| "e".into())
}

impl Selftest {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            start: now,
            mark: now,
            phase: 0,
            frames: 0,
            checks: Vec::new(),
            nav_from: None,
            entered: None,
            trashed: None,
            view_before_delete: None,
            list_row: None,
            file: None,
            settled_at: None,
        }
    }

    fn check(&mut self, name: &'static str, ok: bool, detail: impl Into<String>) {
        let detail = detail.into();
        println!(
            "[selftest] CHECK {name} {}{}",
            if ok { "OK" } else { "FAIL" },
            if detail.is_empty() {
                String::new()
            } else {
                format!(" — {detail}")
            }
        );
        self.checks.push((name, ok, detail));
    }

    fn wait(&self, secs: f64) -> bool {
        self.mark.elapsed().as_secs_f64() >= secs
    }

    fn bump(&mut self) {
        self.mark = Instant::now();
        self.phase += 1;
    }

    pub fn tick(&mut self, ctx: &egui::Context, app: &mut App) {
        // keep the frame loop alive so the phase transitions actually run
        ctx.request_repaint_after(Duration::from_millis(40));
        self.frames += 1;
        if self.start.elapsed() > Duration::from_secs(120) {
            self.check("timeout", false, "the run exceeded 120s");
            self.finish(ctx);
            return;
        }
        if self.settled_at.is_none()
            && app
                .roots
                .iter()
                .all(|r| !matches!(r.status, RootStatus::Scanning))
        {
            self.settled_at = Some(Instant::now());
        }
        let settled = self
            .settled_at
            .is_some_and(|t| t.elapsed() >= Duration::from_millis(600));

        match self.phase {
            // 0: wait for the scan, report, and leave the overview up for a screenshot
            0 if settled => {
                self.report(app);
                println!("[selftest] SHOT root");
                self.bump();
            }
            // 1: zoom into the biggest folder and enter a search
            1 if self.wait(2.0) => {
                let kids = app
                    .current
                    .map(|c| app.arena.child_list(c))
                    .unwrap_or_default();
                let best = kids
                    .into_iter()
                    .filter(|&i| {
                        let n = &app.arena.nodes[i as usize];
                        n.is_dir && n.first_child.is_some()
                    })
                    .max_by_key(|i| app.arena.nodes[*i as usize].size);
                self.nav_from = app.current;
                match best {
                    Some(b) => {
                        println!(
                            "[selftest] NAV zoom into '{}' ({})",
                            app.arena.nodes[b as usize].name,
                            human_size(app.arena.nodes[b as usize].size)
                        );
                        app.enter_node(b);
                        self.entered = Some(b);
                        app.search_query = search_query(app, b);
                        self.bump();
                    }
                    None => {
                        self.check("navigation", false, "no folder with contents to zoom into");
                        self.finish(ctx);
                    }
                }
            }
            // 2: dwell in the zoomed view (screenshot), then go back
            2 if self.wait(2.5) => {
                self.check(
                    "zoom into folder",
                    app.current == self.entered,
                    format!("view is {:?}, expected {:?}", app.current, self.entered),
                );
                self.check("zoom animation ends", app.zoom.is_none(), "");
                let hits = app.cells.iter().filter(|c| c.hit).count();
                self.check(
                    "search finds files",
                    app.matcher.is_some() && !app.search_results.is_empty(),
                    format!(
                        "query {:?}: {} results, {} of them on screen",
                        app.search_query,
                        app.search_results.len(),
                        hits
                    ),
                );
                println!("[selftest] SHOT zoom");
                self.bump();
            }
            // 3: keep the zoomed view and its search up for a screenshot, then go back
            3 if self.wait(2.5) => {
                app.search_query.clear();
                println!("[selftest] NAV back");
                app.go_back();
                self.bump();
            }
            // 4: back where we started; walk down to a folder that shows files
            4 if self.wait(1.5) => {
                self.check(
                    "back returns to the previous view",
                    app.current == self.nav_from,
                    format!("view is {:?}, expected {:?}", app.current, self.nav_from),
                );
                match folder_with_files(app) {
                    Some(path) => {
                        let names: Vec<&str> = path
                            .iter()
                            .map(|&n| app.arena.nodes[n as usize].name.as_str())
                            .collect();
                        println!("[selftest] NAV into '{}'", shorten(&names.join(" > "), 70));
                        for &n in &path {
                            app.enter_node(n);
                        }
                        self.bump();
                    }
                    None => {
                        self.check("ask-to-open dialog", false, "no folder with files found");
                        self.bump();
                    }
                }
            }
            // 5: the context menu on a file that is on screen
            5 if self.wait(2.0) => {
                match visible_file(app) {
                    Some(f) => {
                        println!(
                            "[selftest] MENU on '{}'",
                            shorten(&app.arena.nodes[f as usize].name, 44)
                        );
                        if let Some(pos) = app
                            .cells
                            .iter()
                            .find(|c| c.node == Some(f))
                            .map(|c| c.rect.center())
                        {
                            app.menu = Some(MenuState { node: f, pos });
                        }
                        self.file = Some(f);
                        println!("[selftest] SHOT menu");
                    }
                    None => self.check("ask-to-open dialog", false, "no visible file to click"),
                }
                self.bump();
            }
            // 6: close the menu, ask before trashing that file
            6 if self.wait(2.0) => {
                app.menu = None;
                if let Some(f) = self.file {
                    app.confirm_trash = Some(f);
                    println!("[selftest] SHOT trash");
                }
                self.bump();
            }
            // 7: cancel, then the ask-to-open dialog on the same file
            7 if self.wait(2.0) => {
                let kept = match (self.file, app.confirm_trash.take()) {
                    (Some(f), Some(_)) => !app.arena.nodes[f as usize].dead,
                    _ => false,
                };
                self.check(
                    "trash confirmation opens, and cancel keeps the file",
                    kept,
                    "",
                );
                if let Some(f) = self.file {
                    println!(
                        "[selftest] DIALOG ask-to-open for '{}'",
                        shorten(&app.arena.nodes[f as usize].name, 44)
                    );
                    app.confirm_open = Some(f);
                    println!("[selftest] SHOT dialog");
                }
                self.bump();
            }
            // 8: cancel the dialog, then trash the biggest file of the first root
            8 if self.wait(2.0) => {
                let was_open = app.confirm_open.take().is_some();
                self.check("ask-to-open dialog opens and cancels", was_open, "");
                self.view_before_delete = Some(app.current);
                self.delete_biggest_file(app);
                self.bump();
            }
            // 9: the tree must reflect the delete without a rescan; open the list
            9 if self.wait(1.2) => {
                self.verify_delete(app);
                let cur = app.current;
                let rows = cur.map(|c| app.arena.child_count(c)).unwrap_or(0);
                match cur.filter(|_| rows > 0) {
                    Some(c) => {
                        app.list_view = Some(ListState {
                            node: c,
                            nav: Vec::new(),
                            filter: String::new(),
                            sort: ListSort::SizeDesc,
                        });
                        // click a folder row if there is one, else the first row
                        let kids = app.arena.child_list(c);
                        let pick = kids
                            .iter()
                            .copied()
                            .find(|&k| {
                                app.arena.nodes[k as usize].is_dir
                                    && app.arena.nodes[k as usize].first_child.is_some()
                            })
                            .or_else(|| kids.first().copied());
                        self.list_row = pick;
                        println!(
                            "[selftest] LIST contents of '{}' ({} rows)",
                            app.arena.nodes[c as usize].name, rows
                        );
                        println!("[selftest] SHOT list");
                        self.bump();
                    }
                    None => {
                        self.check("list browser", false, "the current view has no rows");
                        self.finish(ctx);
                    }
                }
            }
            // 10: dwell with the list window open (screenshot), then click a row
            10 if self.wait(2.5) => {
                if let Some(k) = self.list_row {
                    println!(
                        "[selftest] LIST click row '{}'{}",
                        app.arena.nodes[k as usize].name,
                        if app.arena.nodes[k as usize].is_dir {
                            "/"
                        } else {
                            ""
                        }
                    );
                    app.list_row_clicked(k);
                    self.bump();
                } else {
                    self.finish(ctx);
                }
            }
            // 11: verify what the click did
            11 if self.wait(1.0) => {
                if let Some(k) = self.list_row {
                    let kn = &app.arena.nodes[k as usize];
                    let expected = if kn.is_dir { Some(k) } else { kn.parent };
                    self.check(
                        "list row click enters it in the map",
                        app.current == expected,
                        format!("view is {:?}, expected {expected:?}", app.current),
                    );
                    self.check("list row click focuses it", app.focus_node == Some(k), "");
                    let drilled = app.list_view.as_ref().map(|l| l.node);
                    self.check(
                        "list row click drills the list",
                        kn.first_child.is_none() || !kn.is_dir || drilled == Some(k),
                        format!("list shows {drilled:?}, row is {k}"),
                    );
                }
                app.list_view = None;
                self.finish(ctx);
            }
            _ => {}
        }
    }

    fn report(&mut self, app: &mut App) {
        println!(
            "[selftest] frames={} cells={} labels={} arena_nodes={}",
            self.frames,
            app.cells.len(),
            app.label_rects.len(),
            app.arena.nodes.len()
        );
        let cancelled = app
            .roots
            .iter()
            .any(|r| matches!(r.status, RootStatus::Cancelled));
        self.check(
            "scan finished",
            !cancelled && app.arena.nodes.len() > 1,
            format!(
                "{} locations, {} tree nodes",
                app.roots.len(),
                app.arena.nodes.len()
            ),
        );
        for r in &app.roots {
            let n = &app.arena.nodes[r.node as usize];
            println!(
                "[selftest] ROOT {} -> {}, {} files, {} folders, {}",
                match &r.status {
                    RootStatus::Scanning => "still scanning".into(),
                    RootStatus::Done { ms, errors } =>
                        format!("done in {ms} ms, {errors} unreadable"),
                    RootStatus::Cancelled => "cancelled".into(),
                },
                human_size(n.size),
                human_count(n.files),
                human_count(n.dirs),
                shorten(&r.path.display().to_string(), 60)
            );
        }
        self.check(
            "map has cells",
            !app.cells.is_empty(),
            format!("{} cells", app.cells.len()),
        );
        self.check_labels(app);
        // the root's total is exactly the sum of its children
        if let Some(r) = app.roots.first() {
            let sum: u64 = app
                .arena
                .child_list(r.node)
                .iter()
                .map(|&c| app.arena.nodes[c as usize].size)
                .sum();
            let root = app.arena.nodes[r.node as usize].size;
            self.check(
                "folder total equals the sum of its children",
                root == sum,
                format!("{} vs {}", human_size(root), human_size(sum)),
            );
        }
        let sorted = app.top_files.windows(2).all(|w| w[0].size >= w[1].size);
        let all_files = app
            .top_files
            .iter()
            .all(|t| !app.arena.nodes[t.node as usize].is_dir);
        self.check(
            "largest-files list is sorted and files only",
            sorted && all_files,
            format!(
                "{} entries, top {}",
                app.top_files.len(),
                app.top_files
                    .first()
                    .map(|t| human_size(t.size))
                    .unwrap_or_default()
            ),
        );
        let kinds: u64 = app.kind_bytes.iter().sum();
        let files: u64 = app
            .reachable_nodes()
            .into_iter()
            .filter(|&i| {
                !app.arena.nodes[i as usize].is_dir && app.arena.nodes[i as usize].size > 0
            })
            .map(|i| app.arena.nodes[i as usize].size)
            .sum();
        self.check(
            "file-type totals cover every file",
            kinds == files,
            format!(
                "{} classified vs {} of files",
                human_size(kinds),
                human_size(files)
            ),
        );
    }

    fn check_labels(&mut self, app: &App) {
        let Some(canvas) = app.layout_rect else {
            self.check("labels inside the map", false, "no layout yet");
            return;
        };
        let mut outside = 0usize;
        let mut overlaps = 0usize;
        let mut stray = 0usize;
        for (i, a) in app.label_rects.iter().enumerate() {
            if !canvas.contains_rect(*a) {
                outside += 1;
            }
            for b in &app.label_rects[i + 1..] {
                let ix = a.intersect(*b);
                if ix.width() > 0.5 && ix.height() > 0.5 {
                    overlaps += 1;
                }
            }
            let owner = app.cells.iter().rev().find(|c| c.rect.contains(a.center()));
            if !owner.is_some_and(|c| c.rect.contains_rect(*a)) {
                stray += 1;
            }
        }
        let n = app.label_rects.len();
        self.check(
            "labels inside the map",
            outside == 0,
            format!("{n} labels, {outside} outside"),
        );
        self.check(
            "labels do not overlap",
            overlaps == 0,
            format!("{overlaps} overlapping pairs"),
        );
        self.check(
            "labels stay inside their own cell",
            stray == 0,
            format!("{stray} stray"),
        );
    }

    /// Trash the largest file of the first root — only under the temp dir.
    fn delete_biggest_file(&mut self, app: &mut App) {
        let Some(root) = app.roots.first().map(|r| (r.node, r.path.clone())) else {
            self.check("incremental delete", false, "nothing scanned");
            return;
        };
        let temp = std::env::temp_dir();
        let temp = temp.canonicalize().unwrap_or(temp);
        let under_temp = app
            .roots
            .first()
            .map(|r| r.path.canonicalize().unwrap_or_else(|_| r.path.clone()))
            .is_some_and(|p| p.starts_with(&temp));
        if !under_temp {
            println!(
                "[selftest] DELETE skipped (root is not under {})",
                temp.display()
            );
            return;
        }
        let mut files: Vec<(u64, u32)> = app
            .reachable_nodes()
            .into_iter()
            .filter(|&i| !app.arena.nodes[i as usize].is_dir && app.is_in_subtree(Some(i), root.0))
            .map(|i| (app.arena.nodes[i as usize].size, i))
            .collect();
        files.sort_unstable_by_key(|x| std::cmp::Reverse(x.0));
        let Some(&(size, i)) = files.first() else {
            self.check("incremental delete", false, "no file to delete");
            return;
        };
        let path = app.node_path(i);
        let name = app.arena.nodes[i as usize].name.clone();
        let parent = std::path::Path::new(&path)
            .parent()
            .map(|p| p.to_path_buf());
        match trash::delete(&path) {
            Ok(()) => {
                println!(
                    "[selftest] DELETE trash '{}' ({})",
                    shorten(&name, 40),
                    human_size(size)
                );
                app.remove_node(i);
                self.trashed = Some((name, parent.unwrap_or_default()));
            }
            Err(e) => self.check("incremental delete", false, format!("trash failed: {e}")),
        }
    }

    fn verify_delete(&mut self, app: &mut App) {
        let Some((name, parent)) = &self.trashed else {
            return;
        };
        let still_listed = app
            .dir_index
            .get(parent)
            .map(|&p| {
                app.arena
                    .child_list(p)
                    .iter()
                    .any(|&c| app.arena.nodes[c as usize].name == *name)
            })
            .unwrap_or(false);
        let in_top = app.top_files.iter().any(|t| {
            &t.name == name && app.node_path(t.node) == parent.join(name).display().to_string()
        });
        self.check(
            "deleted file leaves its folder",
            !still_listed,
            shorten(name, 40),
        );
        self.check("deleted file leaves the largest-files list", !in_top, "");
        self.check(
            "delete keeps the view in place",
            Some(app.current) == self.view_before_delete,
            format!(
                "view {:?} before {:?}, no rescan",
                app.current, self.view_before_delete
            ),
        );
        self.check(
            "delete needs no rescan",
            app.roots
                .iter()
                .all(|r| !matches!(r.status, RootStatus::Scanning)),
            "",
        );
    }

    fn finish(&mut self, _ctx: &egui::Context) {
        let failed: Vec<&str> = self.checks.iter().filter(|c| !c.1).map(|c| c.0).collect();
        let pass = !self.checks.is_empty() && failed.is_empty();
        println!(
            "[selftest] {} checks, {} failed{}",
            self.checks.len(),
            failed.len(),
            if failed.is_empty() {
                String::new()
            } else {
                format!(": {}", failed.join(", "))
            }
        );
        println!("[selftest] RESULT {}", if pass { "PASS" } else { "FAIL" });
        self.phase = u32::MAX;
        // the exit code tells scripts how it went
        std::process::exit(if pass { 0 } else { 1 });
    }
}
