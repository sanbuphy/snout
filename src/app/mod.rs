//! Application state and the frame loop. The drawing code lives in the
//! sibling modules: `toolbar`, `sidebar`, `canvas` (the treemap) and
//! `dialogs` (modals, context menu, the list browser).

pub(crate) mod bench;
mod canvas;
mod dialogs;
mod layout;
pub(crate) mod selftest;
pub(crate) mod showcase;
mod sidebar;
mod toolbar;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aho_corasick::AhoCorasick;
use eframe::egui;
use rayon::prelude::*;

use crate::fmtutil::{human_count, human_size};
use crate::gfx;
use crate::kind::{Kind, COUNT};
use crate::scan::{self, Arena, Msg};
use crate::theme::{self, metrics, num, ScriptNeeds, Style, ThemeMode};
use crate::util::{dlog, shorten};

use layout::{Cell, Opts};

/// When the process started, for saying how long start-up took.
static LAUNCH: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Start the clock at launch; called before anything else in `main`.
pub fn launch() {
    let _ = LAUNCH.set(Instant::now());
}

/// Milliseconds between launch and `t`.
pub fn since_launch(t: Instant) -> f64 {
    LAUNCH
        .get()
        .map_or(0.0, |s| (t - *s).as_secs_f64() * 1000.0)
}

pub const NAME: &str = "snout";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How long a status / error notice stays on screen.
const NOTICE_SECS: u64 = 9;
/// A scan that has read nothing for this long is stopped — where nobody is
/// at the window to answer macOS or to press Stop: a check, a bench, a scene.
/// With somebody there a scan is never stopped on its own: it may be held
/// by macOS until they answer its question about access, which is how the
/// first scan of Documents, of the Desktop or of a disk on the network
/// begins, and it goes on by itself once they have.
const STALL_SECS: u64 = 30;
/// How long a scan must have read nothing before the status bar says what
/// it is waiting for, and how long before it names the reason that is most
/// often the case.
const WAIT_SHOW: Duration = Duration::from_secs(2);
const WAIT_HINT: Duration = Duration::from_secs(8);
/// How long the window waits for everything it is drawn with before it opens
/// without it.
const SHOW_TIMEOUT: Duration = Duration::from_millis(800);
/// How long one frame spends working scanner batches into the tree. The rest
/// of what has piled up waits for the next frame, so the interface keeps its
/// frame rate however fast the scanner runs.
const DRAIN_BUDGET: Duration = Duration::from_millis(3);
/// How long a search waits for the typing to pause before it goes over the
/// whole tree: typing never waits on a scan.
const SEARCH_PAUSE: Duration = Duration::from_millis(100);
/// How long the ring of the keyboard's cell pulses after the keyboard has
/// been brought to it. Not at all with Reduce Motion on.
const FOCUS_PULSE: Duration = Duration::from_millis(2400);
/// How many files the sidebar's list of the largest ones has.
const TOP_FILES: usize = 50;

/// How wide the sidebar is until its edge is moved, and how far that edge
/// goes: dragged, or walked with ← and → on it.
const SIDEBAR_WIDTH: f32 = 268.0;
const SIDEBAR_MIN: f32 = 220.0;
const SIDEBAR_MAX: f32 = 420.0;
/// How many hits a search keeps, largest first.
const SEARCH_HITS: usize = 200;

/// Every panic, counted, and the first few kept: shown in the status bar, in
/// memory only. A thread that dies again and again in a loop must not grow
/// this without end.
static LAST_PANIC: Mutex<Panics> = Mutex::new(Panics {
    count: 0,
    first: Vec::new(),
});

/// How many panics are kept word for word.
const PANICS_KEPT: usize = 8;

struct Panics {
    count: usize,
    first: Vec<String>,
}

/// The children of a folder, largest first, equals alphabetically.
fn rows_by_size(arena: &Arena, node: u32) -> Vec<u32> {
    let mut rows = arena.child_list(node);
    rows.sort_by(|&a, &b| {
        let (x, y) = (&arena.nodes[a as usize], &arena.nodes[b as usize]);
        y.size.cmp(&x.size).then_with(|| x.name.cmp(&y.name))
    });
    rows
}

/// `size_desc` — a folder's children, largest first — as a filter and a sort
/// have them.
fn list_order(size_desc: &[u32], filter: &str, sort: ListSort, arena: &Arena) -> Vec<u32> {
    let matcher = if filter.trim().is_empty() {
        None
    } else {
        Some(Matcher::new(filter))
    };
    let mut rows: Vec<u32> = size_desc
        .iter()
        .copied()
        .filter(|&k| {
            matcher
                .as_ref()
                .is_none_or(|m| m.is_match(&arena.nodes[k as usize].name))
        })
        .collect();
    match sort {
        ListSort::SizeDesc => {}
        ListSort::SizeAsc => rows.reverse(),
        ListSort::Name => {
            // the lower-cased name is made once per row, not once per comparison
            let name = |k: u32| &arena.nodes[k as usize].name;
            let mut keyed: Vec<(String, u32)> =
                rows.iter().map(|&k| (name(k).to_lowercase(), k)).collect();
            keyed.sort_by(|(x, a), (y, b)| x.cmp(y).then_with(|| name(*a).cmp(name(*b))));
            return keyed.into_iter().map(|(_, k)| k).collect();
        }
    }
    rows
}

pub struct Options {
    pub initial: Vec<PathBuf>,
    pub theme: ThemeMode,
    /// the colours of the map and of the accent (`Style::System`: this Mac's own)
    pub style: Style,
    /// `x, y, w, h` of the window in screen points (screenshots, self-tests)
    pub window: Option<[f32; 4]>,
    pub selftest: bool,
    /// open on the demo disk and show nothing else (`--demo`)
    pub demo: bool,
}

pub fn run(opts: Options) -> Result<(), eframe::Error> {
    // wgpu is eframe's one renderer now; on macOS it drives the interface
    // through Metal, which every Mac that runs snout has
    eframe::run_native(
        NAME,
        eframe::NativeOptions {
            viewport: window(&opts),
            centered: false,
            persist_window: false,
            ..Default::default()
        },
        Box::new(move |cc: &eframe::CreationContext<'_>| {
            let app = App::new(&cc.egui_ctx, &opts);
            // before the first frame, so the window never shows the bare title bar
            crate::platform::dress_window();
            crate::menu::install(&cc.egui_ctx);
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    )
}

/// Move `path` to the Trash through the system's own API (`NSFileManager`).
/// The trash crate would otherwise script the Finder, which needs an
/// automation permission the first time, plays the Finder's sound and starts
/// another process for every file.
pub fn move_to_trash(path: &std::path::Path) -> Result<(), trash::Error> {
    use trash::macos::{DeleteMethod, TrashContextExtMacos};
    let mut trash = trash::TrashContext::new();
    trash.set_delete_method(DeleteMethod::NsFileManager);
    trash.delete(path)
}

// ---------------------------------------------------------------------------
// Small state types

#[derive(Clone, Copy)]
pub struct Volume {
    pub total: u64,
    pub free: u64,
}

pub enum RootStatus {
    Scanning,
    Done {
        ms: u128,
        errors: u64,
    },
    /// stopped before it was done — by Stop, or by the rule for a window
    /// nobody is at. What was read is kept, as part of the place.
    Cancelled,
}

/// What a search has to go on, where that is not the whole of every place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchScope {
    /// a scan is still reading: what is not in the tree yet may still match
    Reading,
    /// a scan was stopped: what it did not get to is not searched
    Stopped,
}

/// A scan that has read nothing for a while: since when, and what the scans
/// had read and the tree held when they stopped moving — either moving
/// counts as reading.
#[derive(Clone, Copy)]
struct Stall {
    since: Instant,
    progress: u64,
    version: u64,
}

pub struct Root {
    pub rid: u64,
    pub path: PathBuf,
    pub node: u32,
    pub scan_id: u64,
    pub status: RootStatus,
    pub start: Instant,
    /// (total, free) bytes of the volume this root lives on
    pub volume: Option<Volume>,
    /// (st_dev, st_ino) — the same place added under a second path
    pub identity: Option<(u64, u64)>,
    /// `/` or `/Volumes/X`: progress can be estimated from used space
    pub volume_root: bool,
    /// the demo disk, made up in memory: nothing of it is on disk, and
    /// nothing done to it leaves the tree
    pub demo: bool,
}

impl Root {
    /// Short name for cards and the breadcrumb root.
    pub fn display_name(&self) -> String {
        if let Some(home) = std::env::var_os("HOME") {
            if self.path == Path::new(&home) {
                return "~".into();
            }
        }
        match self.path.file_name() {
            Some(n) => n.to_string_lossy().into_owned(),
            None if self.path.parent().is_none() => "/".into(),
            None => self.path.display().to_string(),
        }
    }
}

#[derive(Clone)]
pub struct SearchHit {
    pub node: u32,
    pub size: u64,
    pub is_dir: bool,
    pub name: String,
    pub path: String,
    pub kind: Kind,
}

#[derive(Clone)]
pub struct TopFile {
    pub node: u32,
    pub size: u64,
    pub name: String,
    pub path: String,
    pub kind: Kind,
}

/// Case-insensitive substring matcher over file names. The common cases go
/// through SIMD (ASCII needles case-fold ASCII-only; caseless scripts such as
/// Chinese match exactly). Needles with non-ASCII letters (É, Д…) fall back to
/// Unicode case folding, which allocates.
pub enum Matcher {
    Aho(AhoCorasick),
    Folded(String),
}

impl Matcher {
    pub fn new(query: &str) -> Self {
        let q = query.trim();
        let cased_non_ascii = q
            .chars()
            .any(|c| !c.is_ascii() && (c.is_lowercase() || c.is_uppercase()));
        if cased_non_ascii {
            return Matcher::Folded(q.to_lowercase());
        }
        let built = if q.is_ascii() {
            AhoCorasick::builder()
                .ascii_case_insensitive(true)
                .build([q])
        } else {
            AhoCorasick::new([q])
        };
        match built {
            Ok(ac) => Matcher::Aho(ac),
            Err(_) => Matcher::Folded(q.to_lowercase()),
        }
    }

    pub fn is_match(&self, text: &str) -> bool {
        match self {
            Matcher::Aho(ac) => ac.is_match(text.as_bytes()),
            Matcher::Folded(q) => text.to_lowercase().contains(q),
        }
    }
}

/// Where the keyboard rests on the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyboard {
    /// on the largest item of the view, once the view has one
    Home,
    At(u32),
}

/// Open context menu: the node it belongs to and where it was opened.
#[derive(Clone)]
pub struct MenuState {
    pub node: u32,
    pub pos: egui::Pos2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListSort {
    SizeDesc,
    SizeAsc,
    Name,
}

/// The "Contents" browser window.
pub struct ListState {
    pub node: u32,
    /// folders visited before the current one (Back)
    pub nav: Vec<u32>,
    pub filter: String,
    pub sort: ListSort,
    /// the row the keyboard is on — its index among the rows as shown —
    /// and where else in the window the keyboard may be (`ListKeys`)
    pub on: Option<usize>,
    pub keys: ListKeys,
    /// the keyboard moved the row: the list is to scroll after it
    pub follow: bool,
    /// the filter field is to take the keyboard (`⌘F`)
    pub focus_filter: bool,
    /// the filter field, once it has been drawn
    pub filter_id: Option<egui::Id>,
    /// the rows as last sorted, and what they were made from: a folder of a
    /// hundred thousand entries is not to be sorted again on every frame the
    /// window stays open
    rows: ListRows,
}

/// Where the keyboard is in the Contents window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKeys {
    /// on nothing: the pointer opened the window, a filter changed the
    /// rows, or the filter field has the keyboard
    Nowhere,
    /// a row — the one `ListState::on` names
    Rows,
    /// the headers to sort by
    Name,
    Size,
    /// the *Back* button
    Back,
}

#[derive(Default)]
struct ListRows {
    /// the tree as it was, by `tree_version`, and the folder
    sorted_of: Option<(u64, u32)>,
    /// the folder's children, largest first
    size_desc: Vec<u32>,
    /// the filter and the sort the shown rows follow
    shown_of: Option<(String, ListSort)>,
    shown: Arc<[u32]>,
}

impl ListState {
    pub fn new(node: u32) -> Self {
        Self {
            node,
            nav: Vec::new(),
            filter: String::new(),
            sort: ListSort::SizeDesc,
            on: None,
            keys: ListKeys::Nowhere,
            follow: false,
            focus_filter: false,
            filter_id: None,
            rows: ListRows::default(),
        }
    }

    /// The folder's entries in the order the window lists them. They are
    /// sorted and filtered again only when the tree, the folder, the filter
    /// or the sort has changed since the last time.
    pub fn rows(&mut self, arena: &Arena, tree_version: u64) -> Arc<[u32]> {
        if self.rows.sorted_of != Some((tree_version, self.node)) {
            self.rows.size_desc = rows_by_size(arena, self.node);
            self.rows.sorted_of = Some((tree_version, self.node));
            self.rows.shown_of = None;
        }
        if self
            .rows
            .shown_of
            .as_ref()
            .is_none_or(|(f, s)| *f != self.filter || *s != self.sort)
        {
            self.rows.shown =
                list_order(&self.rows.size_desc, &self.filter, self.sort, arena).into();
            self.rows.shown_of = Some((self.filter.clone(), self.sort));
        }
        Arc::clone(&self.rows.shown)
    }

    /// The rows as last sorted — what the keyboard's row is an index into.
    pub fn shown(&self) -> &[u32] {
        &self.rows.shown
    }
}

/// In-flight zoom transition: the previous layout is kept and revealed
/// (zooming out) or covered (zooming in) through a moving clip rectangle.
pub struct Zoom {
    pub old_cells: Vec<Cell>,
    pub from: egui::Rect,
    pub to: Option<egui::Rect>,
    pub prev_view: Option<u32>,
    /// true: the new layout grows out of a cell; false: the old one shrinks
    pub entering: bool,
    pub start: Instant,
}

impl Zoom {
    pub const DURATION: Duration = Duration::from_millis(170);

    /// Eased progress 0..1.
    pub fn t(&self) -> f32 {
        let t = (self.start.elapsed().as_secs_f64() / Self::DURATION.as_secs_f64()).clamp(0.0, 1.0);
        (1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)) as f32
    }

    pub fn done(&self) -> bool {
        self.start.elapsed() >= Self::DURATION
    }
}

// ---------------------------------------------------------------------------
// State

/// Contents of a folder too small to draw separately: (name, size), largest first.
pub type Roster = Vec<(String, u64)>;

pub struct App {
    // scan data
    pub arena: Arena,
    /// full path -> node index, for directories only
    pub dir_index: scan::DirIndex,
    /// applies the scanners' batches to the tree, a bounded amount per frame
    pub feed: scan::Feed,
    pub roots: Vec<Root>,
    rid_counter: u64,
    /// live/cancelled scanner handles by scan_id
    scanners: HashMap<u64, scan::ScannerHandle>,
    scan_to_root: HashMap<u64, u64>,
    pub tx: Sender<Msg>,
    pub rx: Receiver<Msg>,

    // navigation
    /// currently viewed node; None = overview of all roots
    pub current: Option<u32>,
    nav_back: Vec<Option<u32>>,
    nav_forward: Vec<Option<u32>>,
    pub zoom: Option<Zoom>,

    // search
    pub search_query: String,
    search_applied: String,
    /// the query as last seen by `refresh_search` (starts the debounce clock)
    search_typed: String,
    pub matcher: Option<Matcher>,
    pub search_results: Vec<SearchHit>,
    pub search_total: usize,
    search_index: Vec<u32>,
    search_index_version: u64,
    search_edit_at: Instant,
    /// a node left the tree, which the incremental hits do not see
    search_stale: bool,
    /// id and rect of the search field (set by the toolbar every frame)
    pub search_box: Option<egui::Id>,
    /// id of the field a path is typed in (set by the sidebar every frame)
    pub path_box: Option<egui::Id>,
    /// the sidebar's panel, and the splitter on its edge — on which ← and →
    /// move it — or `None` while the sidebar is hidden
    sidebar_panel: Option<egui::Id>,
    splitter: Option<egui::Id>,
    /// the groups the keyboard walks as one — the largest files, the hits of
    /// a search, the legend — as the frame before laid them out: whether the
    /// arrow along them is the horizontal one, and their ids in order
    pub groups: Vec<(bool, Vec<egui::Id>)>,
    /// the hit of a search Tab comes to from the search field, and the layer
    /// the hits are drawn on
    pub search_hit: Option<egui::Id>,
    pub search_hits_layer: Option<egui::LayerId>,
    pub search_rect: Option<egui::Rect>,
    pub focus_search: bool,
    /// widgets to remove keyboard focus from, applied at the end of the frame
    focus_requests: Vec<egui::Id>,

    // derived lists
    pub top_files: Vec<TopFile>,
    pub kind_bytes: [u64; COUNT],
    /// files of this kind are highlighted on the map (click a legend row)
    pub highlight_kind: Option<Kind>,
    /// the lists must be recomputed from the whole tree (a node left it)
    lists_stale: bool,
    lists_at: Instant,
    /// scratch: the folders that grew in the frame
    grown: Vec<u32>,
    /// bumped whenever scan data changes; drives every derived list
    pub tree_version: u64,

    // selection & dialogs
    pub focus_node: Option<u32>,
    pub focus_at: Instant,
    /// where the keyboard rests on the map — only from the arrow keys, Tab
    /// and a jump from the search. The keys that act on a cell act there,
    /// and the ring marks it; the pointer takes it away as soon as it moves
    /// onto a cell.
    pub keyboard: Option<Keyboard>,
    /// the map's own widget: the one Tab brings the keyboard to
    pub map_id: Option<egui::Id>,
    pub confirm_trash: Option<u32>,
    pub confirm_open: Option<u32>,
    /// the keyboard on the buttons of the dialog that is up: `Some(true)`
    /// the way forward, `Some(false)` Cancel, `None` on neither — the
    /// pointer opened it. Where the way forward cannot be undone the
    /// keyboard starts on Cancel.
    pub answer: Option<bool>,
    /// this window shows the demo disk and nothing else (`--demo`)
    demo_mode: bool,
    pub menu: Option<MenuState>,
    /// the item of the context menu the keyboard is on — its index among the
    /// menu's items — and `None` while only the pointer is in the menu
    pub menu_on: Option<usize>,
    pub list_view: Option<ListState>,
    /// top-left corner where the view-options popover is anchored
    pub view_menu: Option<egui::Pos2>,
    /// the sidebar is toggled with ⌃⌘S and the toolbar's first item
    pub sidebar_hidden: bool,
    /// macOS only: whether the window got its title bar strip (it may not
    /// exist yet when the app is built; it is tried again until it does)
    window_dressed: bool,
    /// when the app started, for the wait before the window opens
    started: Instant,
    /// whether the window has been opened; off screen it is opened at once
    pub shown: bool,
    /// whether the wait for the slowest thread has been given its deadline
    wait_timed: bool,
    /// last single click on a file, for tolerant double-click detection
    /// (egui's own window is only 0.3s — stricter than the system setting)
    last_file_click: Option<(u32, Instant)>,
    /// debounce so the 2nd click of a double-click doesn't enter twice
    last_enter: Instant,
    /// a text field had focus on the previous frame
    was_typing: bool,
    /// the frame before, the keyboard was on a button or a row of the toolbar
    /// or the sidebar
    was_on_control: bool,
    /// the time macOS gives two clicks to count as a double-click
    pub double_click: Duration,
    /// the system's *Reduce Motion*, read every frame
    pub reduce_motion: bool,

    // layout cache
    pub cells: Vec<Cell>,
    pub cache: layout::Memos,
    pub dirty: bool,
    pub layout_rect: Option<egui::Rect>,
    layout_opts: Option<Opts>,
    /// how many times the map has been laid out — for a check to tell
    /// whether the map moved under a key
    pub layouts: u32,

    // view options
    pub show_files: bool,
    pub show_free: bool,
    /// siblings that would get less than this many pixels on a side are
    /// merged into one block; 0 draws every item separately
    pub tiny_px: f32,

    // pointer
    pub hovered: Option<usize>,
    pub drag_hover: bool,
    /// on-screen label rectangles of the latest frame (self-test bookkeeping)
    pub label_rects: Vec<egui::Rect>,
    /// cached (node, tree_version) -> roster for the hovered tiny folder
    pub hover_detail: Option<(u32, u64, Roster)>,

    // look
    pub theme: ThemeMode,
    pub style: Style,
    pub scripts: ScriptNeeds,
    pub fonts_dirty: bool,
    /// the system font, once it has been instanced (see `fonts.rs`)
    pub(crate) sys_fonts: Option<std::sync::Arc<crate::fonts::Faces>>,
    pub(crate) sys_font_rx: std::sync::mpsc::Receiver<Option<std::sync::Arc<crate::fonts::Faces>>>,

    // notices
    pub status: Option<(String, Instant)>,
    pub error: Option<(String, Instant)>,
    /// what was last said aloud to a screen reader — the status line as it
    /// changes, each thing once
    pub said: Option<String>,
    /// what has been said already: the waiting line, for itself and then with
    /// its reason; the stopped line; the keyboard's cell, until it moves
    wait_said: u8,
    stopped_said: Option<String>,
    keyboard_said: Option<String>,
    /// what the last frame said in the status bar — its line, and the line
    /// of a scan that was stopped — and under the search field: for a check
    /// to read
    pub status_shown: Option<String>,
    pub stopped_shown: Option<String>,
    pub search_shown: Option<String>,
    pub path_input: String,
    title: String,
    last_panic_count: usize,
    /// the scans have read nothing since — see `watchdog`
    stall: Option<Stall>,
    /// how long a scan reads nothing before the status bar says so, and
    /// before it suggests the permission dialog: what a check shortens
    wait_show: Duration,
    wait_hint: Duration,
    /// nobody is at the window — a check, a bench, a scene — so a scan that
    /// reads nothing for `STALL_SECS` is stopped, and not waited on
    pub unattended: bool,

    pub selftest: Option<selftest::Selftest>,
}

impl App {
    pub fn new(ctx: &egui::Context, opts: &Options) -> Self {
        // GUI apps swallow stderr; keep panics visible in the sidebar so a
        // dying thread is never invisible (kept in memory only). Under test
        // the runner's stderr is where a panic is looked for: said there too.
        std::panic::set_hook(Box::new(|info| {
            let msg = format!("panic: {info}");
            #[cfg(test)]
            eprintln!("{msg}");
            dlog(format_args!("{msg}"));
            if let Ok(mut slot) = LAST_PANIC.lock() {
                slot.count += 1;
                if slot.first.len() < PANICS_KEPT {
                    slot.first.push(msg);
                }
            }
        }));
        let started = Instant::now();
        // The system's set-up — the accent colour, its symbols — and the
        // system font run on other threads while the window is created.
        crate::platform::warm_up(ctx.clone());
        let (tx, rx) = channel();
        let (font_tx, sys_font_rx) = std::sync::mpsc::channel();
        std::thread::spawn({
            // No pass runs while the window is hidden (see `reveal`): the
            // threads it waits for say so themselves when they are done.
            let wake = ctx.clone();
            move || {
                let _ = font_tx.send(crate::fonts::load().map(std::sync::Arc::new));
                wake.request_repaint();
            }
        });
        let mut app = Self {
            arena: Arena::new(),
            dir_index: scan::DirIndex::default(),
            feed: scan::Feed::default(),
            roots: Vec::new(),
            rid_counter: 1,
            scanners: HashMap::new(),
            scan_to_root: HashMap::new(),
            tx,
            rx,
            current: None,
            nav_back: Vec::new(),
            nav_forward: Vec::new(),
            zoom: None,
            search_query: String::new(),
            search_applied: String::new(),
            search_typed: String::new(),
            matcher: None,
            search_results: Vec::new(),
            search_total: 0,
            search_index: Vec::new(),
            search_index_version: u64::MAX,
            search_edit_at: Instant::now(),
            search_stale: false,
            search_box: None,
            path_box: None,
            sidebar_panel: None,
            splitter: None,
            groups: Vec::new(),
            search_hit: None,
            search_hits_layer: None,
            search_rect: None,
            focus_search: false,
            focus_requests: Vec::new(),
            top_files: Vec::new(),
            kind_bytes: [0; COUNT],
            highlight_kind: None,
            lists_stale: true,
            lists_at: a_second_ago(),
            grown: Vec::new(),
            tree_version: 0,
            focus_node: None,
            focus_at: Instant::now(),
            keyboard: None,
            map_id: None,
            confirm_trash: None,
            confirm_open: None,
            answer: None,
            demo_mode: opts.demo,
            menu: None,
            menu_on: None,
            list_view: None,
            view_menu: None,
            sidebar_hidden: false,
            window_dressed: false,
            started,
            shown: false,
            wait_timed: false,
            last_file_click: None,
            last_enter: Instant::now(),
            was_typing: false,
            was_on_control: false,
            double_click: crate::platform::double_click_interval(),
            reduce_motion: false,
            cells: Vec::new(),
            cache: layout::Memos::default(),
            dirty: true,
            layout_rect: None,
            layout_opts: None,
            layouts: 0,
            show_files: true,
            show_free: true,
            tiny_px: 8.0,
            hovered: None,
            drag_hover: false,
            label_rects: Vec::new(),
            hover_detail: None,
            theme: opts.theme,
            style: opts.style,
            scripts: ScriptNeeds::default(),
            fonts_dirty: true,
            status: None,
            error: None,
            said: None,
            wait_said: 0,
            stopped_said: None,
            keyboard_said: None,
            status_shown: None,
            stopped_shown: None,
            search_shown: None,
            path_input: String::new(),
            title: String::new(),
            last_panic_count: 0,
            stall: None,
            wait_show: WAIT_SHOW,
            wait_hint: WAIT_HINT,
            unattended: opts.selftest,
            sys_fonts: None,
            sys_font_rx,
            selftest: if opts.selftest {
                if opts.window.is_some() {
                    // the gate of a run in a window stands where egui hands a
                    // pass its input
                    selftest::gate_frames(ctx);
                }
                Some(selftest::Selftest::new(
                    opts.window.is_some(),
                    opts.initial.first().cloned(),
                ))
            } else {
                None
            },
        };
        theme::install_fonts(ctx, &app.scripts, app.sys_fonts.as_deref());
        app.fonts_dirty = false;
        if opts.demo {
            app.add_demo();
        }
        for p in &opts.initial {
            app.add_root(p.clone());
        }
        app
    }

    pub fn opts_key(&self) -> Opts {
        Opts {
            show_files: self.show_files,
            show_free: self.show_free,
            tiny_px: self.tiny_px,
        }
    }

    // -- notices ---------------------------------------------------------------

    /// Drop keyboard focus from a widget (after a search jump).
    fn surrender_focus(&mut self, id: egui::Id) {
        self.focus_requests.push(id);
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        // said aloud too: what was scanned, what was copied
        self.said = Some(msg.clone());
        self.status = Some((msg, Instant::now()));
    }

    pub fn show_error(&mut self, msg: impl Into<String>) {
        self.error = Some((msg.into(), Instant::now()));
    }

    // -- navigation ----------------------------------------------------------

    /// Switch the view with browser-style history tracking and a zoom
    /// transition from/to the rectangle of the folder being entered/left.
    /// Show `view` as a new destination: the way here is remembered, and
    /// the way forward is dropped.
    pub fn navigate_to(&mut self, view: Option<u32>) {
        if view == self.current {
            return;
        }
        self.nav_back.push(self.current);
        if self.nav_back.len() > 256 {
            self.nav_back.remove(0);
        }
        // a new destination: there is no way forward from here any more
        self.nav_forward.clear();
        self.switch(view);
    }

    pub fn go_back(&mut self) {
        if let Some(prev) = self.nav_back.pop() {
            self.nav_forward.push(self.current);
            self.switch(prev);
        }
    }

    pub fn go_forward(&mut self) {
        if let Some(next) = self.nav_forward.pop() {
            self.nav_back.push(self.current);
            self.switch(next);
        }
    }

    /// Change the view, with its zoom animation. The history is left alone:
    /// `navigate_to` records a new destination, `go_back` and `go_forward`
    /// move along the recorded one.
    fn switch(&mut self, view: Option<u32>) {
        if let Some(canvas) = self.layout_rect {
            let entering = view.is_some();
            let old_cells = std::mem::take(&mut self.cells);
            // zooming in: the new view grows out of the folder's own cell
            let from = if entering {
                old_cells
                    .iter()
                    .rev()
                    .find(|c| c.node == view)
                    .map(|c| c.rect)
                    .unwrap_or(canvas)
            } else {
                canvas
            };
            self.zoom = Some(Zoom {
                old_cells,
                from,
                to: if entering { Some(canvas) } else { None },
                prev_view: self.current,
                entering,
                start: Instant::now(),
            });
        } else {
            self.zoom = None;
        }
        if self.reduce_motion {
            // as macOS asks: the view changes, without the zoom
            self.zoom = None;
        }
        self.current = view;
        self.focus_node = None;
        self.keyboard = None;
        // the cells it pointed into are gone with the view
        self.hovered = None;
        self.close_menu();
        self.dirty = true;
        // the memos belong to the view being left
        self.cache.clear();
    }

    /// Drill into a node: any directory is enterable (even empty or still
    /// scanning). Returns false for non-directories.
    pub fn enter_node(&mut self, node: u32) -> bool {
        if !self.arena.nodes[node as usize].is_dir {
            return false;
        }
        self.navigate_to(Some(node));
        true
    }

    pub fn zoom_out(&mut self) {
        let up = self
            .current
            .and_then(|c| self.arena.nodes[c as usize].parent.get());
        self.navigate_to(up);
    }

    pub fn can_back(&self) -> bool {
        !self.nav_back.is_empty()
    }

    pub fn can_forward(&self) -> bool {
        !self.nav_forward.is_empty()
    }

    // -- tree queries ----------------------------------------------------------

    /// All node indices reachable from the live roots. Rescans orphan the
    /// previous subtree in the arena (memory is kept), so lists built from a
    /// plain arena walk would still show deleted files — walk from the roots
    /// instead.
    pub fn reachable_nodes(&self) -> Vec<u32> {
        let mut stack: Vec<u32> = self.roots.iter().map(|r| r.node).collect();
        let mut out = Vec::new();
        while let Some(i) = stack.pop() {
            out.push(i);
            let mut c = self.arena.nodes[i as usize].first_child;
            while let Some(x) = c.get() {
                stack.push(x);
                c = self.arena.nodes[x as usize].next_sibling;
            }
        }
        out
    }

    pub fn is_in_subtree(&self, node: Option<u32>, ancestor: u32) -> bool {
        is_under(&self.arena.nodes, node, ancestor)
    }

    pub fn root_of_node(&self, node: u32) -> Option<&Root> {
        let mut c = Some(node);
        while let Some(i) = c {
            let n = &self.arena.nodes[i as usize];
            if n.is_root {
                return self.roots.iter().find(|r| r.node == i);
            }
            c = n.parent.get();
        }
        None
    }

    /// Absolute path of a node (root names are already absolute).
    pub fn node_path(&self, node: u32) -> String {
        node_path(&self.arena.nodes, node)
    }

    pub fn node_name(&self, node: u32) -> String {
        match self.root_of_node(node) {
            Some(r) if r.node == node => r.display_name(),
            _ => self.arena.nodes[node as usize].name.clone(),
        }
    }

    /// The children of a folder as the contents browser lists them: largest
    /// first, equals alphabetically, so the list reads the same after every
    /// scan.
    pub fn rows_by_size(&self, node: u32) -> Vec<u32> {
        rows_by_size(&self.arena, node)
    }

    /// Names from the viewed node up to its root, root first.
    pub fn breadcrumb(&self) -> Vec<(u32, String)> {
        let mut chain = Vec::new();
        let mut c = self.current;
        while let Some(i) = c {
            chain.push((i, self.node_name(i)));
            c = self.arena.nodes[i as usize].parent.get();
        }
        chain.reverse();
        chain
    }

    pub fn scanning_roots(&self) -> impl Iterator<Item = &Root> {
        self.roots
            .iter()
            .filter(|r| matches!(r.status, RootStatus::Scanning))
    }

    // -- search ---------------------------------------------------------------

    fn refresh_search(&mut self, ctx: &egui::Context) {
        // The debounce clock starts when the text last changed, not on every
        // frame that still sees a query waiting to be applied.
        if self.search_query != self.search_typed {
            self.search_typed = self.search_query.clone();
            self.search_edit_at = Instant::now();
        }
        let q_changed = self.search_query != self.search_applied;
        // A new query goes over the whole tree. From then on the hits follow
        // the tree as it grows (`note_new_nodes`, `note_grown`); only taking
        // something out of it is what they do not see.
        if !q_changed && !self.search_stale {
            return;
        }
        // debounce keystrokes so typing never blocks on the scan
        if q_changed && self.search_edit_at.elapsed() < SEARCH_PAUSE {
            ctx.request_repaint_after(Duration::from_millis(40));
            return;
        }
        self.refresh_index();
        self.search_stale = false;
        self.search_applied = self.search_query.clone();
        self.search_results.clear();
        self.search_total = 0;
        let q = self.search_query.trim();
        if q.is_empty() {
            self.matcher = None;
            self.dirty = true; // re-mark hit cells
            return;
        }
        let m = Matcher::new(q);
        let nodes = &self.arena.nodes;
        let mut hits: Vec<(u64, u32)> = self
            .search_index
            .par_iter()
            .copied()
            .filter(|&i| {
                let n = &nodes[i as usize];
                !n.is_root && m.is_match(&n.name)
            })
            .map(|i| (nodes[i as usize].size, i))
            .collect();
        self.search_total = hits.len();
        hits.par_sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        hits.truncate(SEARCH_HITS);
        self.search_results = hits.iter().map(|&(_, i)| self.search_hit(i)).collect();
        self.matcher = Some(m);
        self.dirty = true; // re-mark hit cells
    }

    /// The row a matching `node` has in the list of a search's hits.
    fn search_hit(&self, node: u32) -> SearchHit {
        let n = &self.arena.nodes[node as usize];
        SearchHit {
            node,
            size: n.size,
            is_dir: n.is_dir,
            name: n.name.clone(),
            path: shorten(&node_path(&self.arena.nodes, node), 72),
            kind: n.kind,
        }
    }

    fn refresh_index(&mut self) {
        if self.search_index_version != self.tree_version {
            self.search_index = self.reachable_nodes();
            self.search_index_version = self.tree_version;
        }
    }

    /// ⌘C puts a file on the pasteboard the way the Finder's *Copy* does, to
    /// be pasted into another folder; with `path_only`, ⌥⌘C, it copies the
    /// path as text, as *Copy as Pathname* does. A file of the demo disk is
    /// no file to paste: ⌘C says so, where the menu's *Copy* is greyed out.
    pub fn copy_node(&mut self, ctx: &egui::Context, node: u32, path_only: bool) {
        let path = self.node_path(node);
        if !path_only && self.is_demo(node) {
            self.set_status("The demo disk has no files to copy");
            return;
        }
        let copied = !path_only
            // a check leaves the pasteboard of the Mac it runs on alone
            && !selftest::running()
            && crate::platform::copy_file(Path::new(&path));
        if copied {
            self.set_status("Copied — paste it in the Finder");
        } else {
            ctx.output_mut(|o| o.commands.push(egui::OutputCommand::CopyText(path)));
            self.set_status("Path copied to the clipboard");
        }
    }

    /// The space bar, as in the Finder: Quick Look shows the file — or the
    /// folder — under the pointer, without opening it. There is nothing to
    /// look at on the demo disk.
    pub fn look_at(&mut self, node: u32) {
        if self.is_demo(node) {
            self.set_status("The demo disk has no files to look at");
            return;
        }
        if selftest::running() {
            // a check opens no panel on whose screen it runs
            self.set_status("Quick Look");
            return;
        }
        crate::platform::quick_look(
            Path::new(&self.node_path(node)),
            self.arena.nodes[node as usize].is_dir,
        );
    }

    /// Jump so that `node` is on screen, and ring it.
    pub fn jump_to(&mut self, node: u32) {
        let parent = self.arena.nodes[node as usize].parent.get();
        self.navigate_to(parent);
        // after navigating: navigate_to clears the focus ring
        self.focus_node = Some(node);
        self.focus_at = Instant::now();
        // and the keys act on what was jumped to, until the pointer takes over
        self.keyboard = Some(Keyboard::At(node));
        self.dirty = true;
    }

    // -- derived lists --------------------------------------------------------

    /// Recompute the largest-files list and the per-kind totals from the
    /// whole tree. That is for after something was taken out of it; while the
    /// tree only grows the lists follow each entry in as it arrives
    /// (`note_new_nodes`), which costs nothing a frame would notice. At most
    /// once a second while a scan runs.
    fn refresh_lists(&mut self, force: bool) {
        if !self.lists_stale {
            return;
        }
        if !force && self.any_scanning() && self.lists_at.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.refresh_index();
        let nodes = &self.arena.nodes;
        let mut files: Vec<(u64, u32)> = self
            .search_index
            .par_iter()
            .copied()
            .filter(|&i| !nodes[i as usize].is_dir && nodes[i as usize].size > 0)
            .map(|i| (nodes[i as usize].size, i))
            .collect();
        let kind_bytes: [u64; COUNT] = files
            .par_chunks(65_536)
            .fold(
                || [0u64; COUNT],
                |mut acc, chunk| {
                    for &(size, i) in chunk {
                        acc[nodes[i as usize].kind.index()] += size;
                    }
                    acc
                },
            )
            .reduce(
                || [0u64; COUNT],
                |a, b| {
                    let mut sum = [0u64; COUNT];
                    for k in 0..COUNT {
                        sum[k] = a[k] + b[k];
                    }
                    sum
                },
            );
        // largest first; ties broken by index so the list never flickers
        files.par_sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        files.truncate(TOP_FILES);
        self.top_files = files
            .iter()
            .map(|&(_, i)| {
                let n = &nodes[i as usize];
                TopFile {
                    node: i,
                    size: n.size,
                    name: shorten(&n.name, 48),
                    path: shorten(&node_path(nodes, i), 64),
                    kind: n.kind,
                }
            })
            .collect();
        self.kind_bytes = kind_bytes;
        self.lists_at = Instant::now();
        self.lists_stale = false;
        self.dirty = true;
    }

    /// Take the nodes that arrived since `first` into what is derived from
    /// the tree: the totals by kind and the largest files, and — while a
    /// search is being run — its hits. One by one, as they arrive; the same
    /// by a pass over the whole tree now and then would be a longer and
    /// longer hitch the bigger the tree grew.
    fn note_new_nodes(&mut self, first: usize) {
        let Self {
            arena,
            top_files,
            kind_bytes,
            search_results,
            search_total,
            matcher,
            ..
        } = self;
        for i in first..arena.nodes.len() {
            let n = &arena.nodes[i];
            if n.size == 0 {
                continue;
            }
            if !n.is_dir {
                kind_bytes[n.kind.index()] += n.size;
                let node = i as u32;
                enter_largest(
                    top_files,
                    TOP_FILES,
                    n.size,
                    |t: &TopFile| t.size,
                    || TopFile {
                        node,
                        size: n.size,
                        name: shorten(&n.name, 48),
                        path: shorten(&node_path(&arena.nodes, node), 64),
                        kind: n.kind,
                    },
                );
            }
            if let Some(m) = matcher {
                if !n.is_root && m.is_match(&n.name) {
                    *search_total += 1;
                    let node = i as u32;
                    enter_largest(
                        search_results,
                        SEARCH_HITS,
                        n.size,
                        |h: &SearchHit| h.size,
                        || SearchHit {
                            node,
                            size: n.size,
                            is_dir: n.is_dir,
                            name: n.name.clone(),
                            path: shorten(&node_path(&arena.nodes, node), 72),
                            kind: n.kind,
                        },
                    );
                }
            }
        }
    }

    /// Folders that grew since the last frame take their new size into the
    /// hits of the search being run. A folder is only as big as what has
    /// arrived under it so far, so while a scan runs a hit would otherwise
    /// keep the size it had when it first matched.
    fn note_grown(&mut self) {
        let mut grown = std::mem::take(&mut self.grown);
        self.feed.grown_into(&mut grown);
        let Self {
            arena,
            search_results,
            matcher,
            ..
        } = self;
        let Some(m) = matcher else {
            return;
        };
        for d in grown.drain(..) {
            let n = &arena.nodes[d as usize];
            if !n.is_dir || n.is_root || !m.is_match(&n.name) {
                continue;
            }
            match search_results.iter().position(|h| h.node == d) {
                Some(old) => {
                    // it only grows, so it only ever moves up
                    let hit = search_results.remove(old);
                    let at = search_results.partition_point(|h| h.size > hit.size);
                    search_results.insert(
                        at,
                        SearchHit {
                            size: n.size,
                            ..hit
                        },
                    );
                }
                None => {
                    enter_largest(
                        search_results,
                        SEARCH_HITS,
                        n.size,
                        |h: &SearchHit| h.size,
                        || SearchHit {
                            node: d,
                            size: n.size,
                            is_dir: true,
                            name: n.name.clone(),
                            path: shorten(&node_path(&arena.nodes, d), 72),
                            kind: n.kind,
                        },
                    );
                }
            }
        }
    }

    /// Top children of a folder, for the tooltip of cells too small to show
    /// their contents. Cached per (node, tree_version).
    pub fn hover_roster(&mut self, node: u32) -> Roster {
        if let Some((n, v, lines)) = &self.hover_detail {
            if *n == node && *v == self.tree_version {
                return lines.clone();
            }
        }
        let mut kids: Vec<(u64, u32)> = self
            .arena
            .child_list(node)
            .into_iter()
            .map(|i| (self.arena.nodes[i as usize].size, i))
            .collect();
        keep_top_by_size(&mut kids, 8);
        let lines: Roster = kids
            .iter()
            .map(|&(sz, i)| {
                let n = &self.arena.nodes[i as usize];
                (
                    format!(
                        "{}{}",
                        shorten(&n.name, 34),
                        if n.is_dir { "/" } else { "" }
                    ),
                    sz,
                )
            })
            .collect();
        self.hover_detail = Some((node, self.tree_version, lines.clone()));
        lines
    }

    // -- root management ----------------------------------------------------

    pub fn add_root(&mut self, path: PathBuf) {
        self.add_location(path, false);
    }

    /// A location to the window, and its scan. With `silent` the scan is one
    /// that reads nothing and never ends until it is stopped: what the
    /// self-test starts, to see what the window does while a scan waits.
    fn add_location(&mut self, path: PathBuf, silent: bool) {
        if self.demo_mode {
            self.go_in_demo(&path);
            return;
        }
        let p = scan::expand_tilde(&path);
        let p = p.canonicalize().unwrap_or(p);
        if !p.is_dir() {
            self.show_error(format!("Not a folder: {}", p.display()));
            return;
        }
        if let Some(rid) = self.roots.iter().find(|r| r.path == p).map(|r| r.rid) {
            // already known: refresh it instead of scanning twice
            self.rescan_root(rid);
            return;
        }
        let identity = scan::dir_identity(&p);
        // macOS firmlink guard: /Users/x and /System/Volumes/Data/Users/x are
        // the same place — refuse the second path instead of double-scanning
        if let Some(id) = identity {
            if let Some(other) = self.roots.iter().find(|r| r.identity == Some(id)) {
                self.show_error(format!(
                    "Already scanned as {} — same folder, second path (firmlink or mount)",
                    shorten(&other.path.display().to_string(), 48)
                ));
                return;
            }
        }
        // a folder inside a scanned location needs no scan of its own: its
        // data is already in that tree (a second scan would double-count it)
        if let Some(outer) = self
            .roots
            .iter()
            .find(|r| p.strip_prefix(&r.path).is_ok())
            .map(|r| (r.rid, r.node, r.display_name()))
        {
            let known = self
                .dir_index
                .get(&self.arena.nodes, &p)
                .filter(|&n| !self.arena.nodes[n as usize].dead);
            match known {
                Some(node) => {
                    self.navigate_to(Some(node));
                    self.set_status(format!(
                        "Already part of the scan of {} — jumped to it",
                        outer.2
                    ));
                }
                None => {
                    self.navigate_to(Some(outer.1));
                    self.set_status(format!(
                        "Inside {}, which is still being scanned — it appears as the scan reaches it",
                        outer.2
                    ));
                }
            }
            return;
        }
        // locations inside the new one are superseded by it
        let nested: Vec<u64> = self
            .roots
            .iter()
            .filter(|r| r.path.strip_prefix(&p).is_ok())
            .map(|r| r.rid)
            .collect();
        for rid in nested {
            self.remove_root(rid);
        }

        let node = self.arena.add_root(&p);
        self.dir_index.insert_root(&p, node);
        let volume = volume_info(&p);
        let handle = if silent {
            scan::spawn_silent(self.tx.clone())
        } else {
            scan::spawn(p.clone(), self.tx.clone())
        };
        let scan_id = handle.scan_id;
        let rid = self.rid_counter;
        self.rid_counter += 1;
        self.scanners.insert(scan_id, handle);
        self.scan_to_root.insert(scan_id, rid);
        let volume_root = scan::is_volume_root(&p);
        self.roots.push(Root {
            rid,
            path: p,
            node,
            scan_id,
            status: RootStatus::Scanning,
            start: Instant::now(),
            volume,
            identity,
            volume_root,
            demo: false,
        });
        dlog(format_args!("[ui] scan started (rid {rid})"));
        self.navigate_to(Some(node));
    }

    /// The demo disk: a whole Mac's worth of files and folders made up in
    /// memory (`crate::demo`), read the way a tree on disk is read. Nothing
    /// on this Mac is opened for it.
    pub fn add_demo(&mut self) {
        let p = PathBuf::from(crate::demo::ROOT);
        if let Some(rid) = self.roots.iter().find(|r| r.demo).map(|r| r.rid) {
            self.rescan_root(rid);
            return;
        }
        let node = self.arena.add_root(&p);
        self.dir_index.insert_root(&p, node);
        let handle = scan::spawn_demo(self.tx.clone());
        let scan_id = handle.scan_id;
        let rid = self.rid_counter;
        self.rid_counter += 1;
        self.scanners.insert(scan_id, handle);
        self.scan_to_root.insert(scan_id, rid);
        self.roots.push(Root {
            rid,
            path: p,
            node,
            scan_id,
            status: RootStatus::Scanning,
            start: Instant::now(),
            volume: Some(crate::demo::volume()),
            identity: None,
            volume_root: false,
            demo: true,
        });
        self.navigate_to(Some(node));
    }

    /// A demo window shows the demo disk and nothing else. A path into it is
    /// gone to; any other is refused — a folder of this Mac would bring its
    /// files into a demo.
    fn go_in_demo(&mut self, path: &Path) {
        let p = scan::expand_tilde(path);
        let Ok(rel) = p.strip_prefix(crate::demo::ROOT) else {
            self.show_error(
                "This window shows the demo disk, which is made up. To scan your own folders, start snout without --demo.",
            );
            return;
        };
        let node = if rel.as_os_str().is_empty() {
            self.add_demo();
            return;
        } else {
            self.dir_index
                .get(&self.arena.nodes, &p)
                .filter(|&n| !self.arena.nodes[n as usize].dead)
        };
        match node {
            Some(node) => self.navigate_to(Some(node)),
            None => self.show_error(format!(
                "The demo disk has no folder at {}",
                shorten(&p.display().to_string(), 56)
            )),
        }
    }

    /// Whether `node` is part of the demo disk.
    pub fn is_demo(&self, node: u32) -> bool {
        self.root_of_node(node).is_some_and(|r| r.demo)
    }

    pub fn rescan_root(&mut self, rid: u64) {
        let Some(pos) = self.roots.iter().position(|r| r.rid == rid) else {
            return;
        };
        let (old_node, path, old_scan_id) = {
            let r = &self.roots[pos];
            (r.node, r.path.clone(), r.scan_id)
        };
        if let Some(h) = self.scanners.remove(&old_scan_id) {
            h.cancel();
        }
        self.scan_to_root.remove(&old_scan_id);

        let was_inside = self.is_in_subtree(self.current, old_node);
        self.purge_index_under(old_node);
        self.dir_index.remove_root(&path, old_node);

        let new_node = self.arena.add_root(&path);
        self.dir_index.insert_root(&path, new_node);
        let demo = self.roots[pos].demo;
        let identity = if demo {
            None
        } else {
            scan::dir_identity(&path)
        };
        let handle = if demo {
            scan::spawn_demo(self.tx.clone())
        } else {
            scan::spawn(path.clone(), self.tx.clone())
        };
        let scan_id = handle.scan_id;
        self.scanners.insert(scan_id, handle);
        self.scan_to_root.insert(scan_id, rid);
        let volume = if demo {
            Some(crate::demo::volume())
        } else {
            volume_info(&path)
        };
        let r = &mut self.roots[pos];
        r.node = new_node;
        r.scan_id = scan_id;
        r.status = RootStatus::Scanning;
        r.start = Instant::now();
        r.volume = volume;
        r.identity = identity;
        if was_inside || self.current == Some(old_node) {
            self.current = Some(new_node);
            // read in again: the node the ring and the keyboard rested on is gone
            self.focus_node = None;
            self.keyboard = None;
        }
        {
            let nodes = &self.arena.nodes;
            self.nav_back.retain(|v| !is_under(nodes, *v, old_node));
            self.nav_forward.retain(|v| !is_under(nodes, *v, old_node));
        }
        // batches buffered for the old scan's folders are stale now
        self.feed.forget_under(&path);
        self.hover_detail = None;
        self.zoom = None;
        self.tree_version += 1;
        self.dirty = true;
        // the old tree is on its way out: the lists and the search hits are rebuilt from what replaces it
        self.lists_stale = true;
        self.search_stale = true;
        self.lists_at = a_second_ago();
        self.retire(old_node);
    }

    /// Take a location out of the list: its scan stops, the view leaves its
    /// tree if it was in it, and the tree is given back.
    pub fn remove_root(&mut self, rid: u64) {
        let Some(pos) = self.roots.iter().position(|r| r.rid == rid) else {
            return;
        };
        let (r_node, r_scan_id, r_path) = {
            let r = &self.roots[pos];
            (r.node, r.scan_id, r.path.clone())
        };
        if let Some(h) = self.scanners.remove(&r_scan_id) {
            h.cancel();
        }
        self.scan_to_root.remove(&r_scan_id);
        let was_inside = self.is_in_subtree(self.current, r_node);
        self.purge_index_under(r_node);
        self.dir_index.remove_root(&r_path, r_node);
        self.roots.remove(pos);
        if was_inside || self.current == Some(r_node) {
            self.current = None;
            self.focus_node = None;
            self.keyboard = None;
        }
        {
            let nodes = &self.arena.nodes;
            self.nav_back.retain(|v| !is_under(nodes, *v, r_node));
            self.nav_forward.retain(|v| !is_under(nodes, *v, r_node));
        }
        if self
            .list_view
            .as_ref()
            .is_some_and(|l| is_under(&self.arena.nodes, Some(l.node), r_node))
        {
            self.list_view = None;
        }
        self.feed.forget_under(&r_path);
        self.hover_detail = None;
        self.zoom = None;
        self.tree_version += 1;
        self.dirty = true;
        self.lists_stale = true;
        self.search_stale = true;
        self.lists_at = a_second_ago();
        self.retire(r_node);
    }

    /// Give back the tree a rescan or a removed location leaves behind. The
    /// history and the view have been taken out of it already; the rest —
    /// a menu, a dialog, the contents window — closes itself when it meets
    /// a dead node, and the lists are rebuilt before the next frame is drawn.
    fn retire(&mut self, root: u32) {
        self.arena.kill_tree(root);
        // the contents window keeps a history of its own
        if let Some(l) = &mut self.list_view {
            l.nav.retain(|n| !self.arena.nodes[*n as usize].dead);
        }
        // what was laid out for those folders is not worth keeping
        self.cache.clear();
    }

    /// Drop every directory index entry inside `root_node`'s subtree.
    fn purge_index_under(&mut self, root_node: u32) {
        let nodes = &self.arena.nodes;
        self.dir_index
            .retain(|idx| !is_under(nodes, Some(idx), root_node));
    }

    pub fn any_scanning(&self) -> bool {
        self.roots
            .iter()
            .any(|r| matches!(r.status, RootStatus::Scanning))
    }

    // -- scanner messages ---------------------------------------------------

    /// Take what the scanners have sent so far and work it into the tree.
    /// Batches pile up while a frame is drawn; applying the whole pile would
    /// make the next frame as long as the pile, so the work stops at
    /// `DRAIN_BUDGET` and the rest waits for the next frame — which is asked
    /// for at once. Messages keep their order: a scan is never reported
    /// finished while its batches are still waiting.
    fn drain_messages(&mut self, ctx: &egui::Context) {
        let deadline = Instant::now() + DRAIN_BUDGET;
        let first_new = self.arena.nodes.len();
        let mut changed = false;
        let mut left = false;
        loop {
            if !self.feed.is_empty() {
                changed = true;
                let all = self
                    .feed
                    .apply(&mut self.arena, &mut self.dir_index, Some(deadline));
                if !all {
                    left = true;
                    break;
                }
                continue;
            }
            let msg = match self.rx.try_recv() {
                Ok(m) => m,
                Err(_) => break,
            };
            match msg {
                Msg::Started => {}
                Msg::Dir {
                    scan_id,
                    dir,
                    entries,
                } => {
                    if !self.scan_is_live(scan_id) {
                        continue;
                    }
                    for r in &entries {
                        if !r.name.is_ascii() && theme::note_scripts(&r.name, &mut self.scripts) {
                            self.fonts_dirty = true;
                        }
                    }
                    self.feed.push(dir, entries);
                }
                Msg::Entries { scan_id, batch } => {
                    if !self.scan_is_live(scan_id) {
                        continue;
                    }
                    for e in batch {
                        if !e.name.is_ascii() && theme::note_scripts(&e.name, &mut self.scripts) {
                            self.fonts_dirty = true;
                        }
                        self.feed.entry(&mut self.arena, &mut self.dir_index, e);
                    }
                    self.feed.end_batch(&mut self.arena, &mut self.dir_index);
                    changed = true;
                }
                Msg::Done {
                    scan_id,
                    files,
                    dirs,
                    errors,
                    skipped,
                    ms,
                } => {
                    let rid = self.scan_to_root.remove(&scan_id);
                    self.scanners.remove(&scan_id);
                    let mut name = String::new();
                    let mut demo = false;
                    if let Some(rid) = rid {
                        for r in self.roots.iter_mut() {
                            if r.rid == rid && r.scan_id == scan_id {
                                r.status = RootStatus::Done { ms, errors };
                                // the demo disk's capacity is made up, and does not change
                                if !r.demo {
                                    r.volume = volume_info(&r.path);
                                }
                                name = r.display_name();
                                demo = r.demo;
                            }
                        }
                    }
                    // with no scan running, no batch can arrive any more: one
                    // still held back is for a folder that never came
                    if self.scan_to_root.is_empty() {
                        self.feed.finish_waiting();
                    }
                    if !name.is_empty() {
                        let mut msg = format!(
                            "Scanned {} in {:.1}s · {} files, {} folders",
                            name,
                            ms as f64 / 1000.0,
                            human_count(files),
                            human_count(dirs)
                        );
                        if demo {
                            msg.push_str(" · the demo disk, made up in memory");
                        }
                        if errors > 0 {
                            msg.push_str(&format!(" · {} unreadable", human_count(errors)));
                        }
                        if skipped > 0 {
                            msg.push_str(&format!(
                                " · {} duplicate mounts skipped",
                                human_count(skipped)
                            ));
                        }
                        self.set_status(msg);
                    }
                    changed = true;
                }
                Msg::Cancelled { scan_id } => {
                    self.scanners.remove(&scan_id);
                    self.scan_to_root.remove(&scan_id);
                    if let Some(r) = self
                        .roots
                        .iter_mut()
                        .find(|r| r.scan_id == scan_id && matches!(r.status, RootStatus::Scanning))
                    {
                        r.status = RootStatus::Cancelled;
                    }
                    // stopped with nothing else running: what was held back
                    // is for a folder that never came
                    if self.scan_to_root.is_empty() {
                        self.feed.finish_waiting();
                    }
                    changed = true;
                }
            }
        }
        if left {
            ctx.request_repaint();
        }
        if changed {
            if self.arena.nodes.len() > first_new {
                self.note_new_nodes(first_new);
            }
            self.note_grown();
            self.dirty = true;
            self.tree_version += 1;
        }
    }

    fn scan_is_live(&self, scan_id: u64) -> bool {
        self.scan_to_root.get(&scan_id).is_some_and(|rid| {
            self.roots
                .iter()
                .any(|r| r.rid == *rid && r.scan_id == scan_id)
        })
    }

    // -- deleting -------------------------------------------------------------

    /// The trash dialog was confirmed for `node`.
    pub fn trash_confirmed(&mut self, node: u32) {
        let path = self.node_path(node);
        let name = self.arena.nodes[node as usize].name.clone();
        let size = self.arena.nodes[node as usize].size;
        // the keyboard stays on the map when its own cell is the one that goes
        let keyboard = self.keyboard.is_some();
        // on the demo disk it only leaves the tree: there is no such file, and
        // no system's Trash for it to go to
        if self.is_demo(node) {
            self.remove_node(node);
            self.keyboard_home(keyboard);
            self.set_status(format!(
                "Took {} ({}) out of the demo disk — a made-up file; nothing on this Mac moved",
                shorten(&name, 36),
                human_size(size)
            ));
            return;
        }
        match move_to_trash(std::path::Path::new(&path)) {
            Ok(()) => {
                self.remove_node(node);
                self.keyboard_home(keyboard);
                self.set_status(format!(
                    "Moved {} to the Trash ({}). Empty the Trash to free the space.",
                    shorten(&name, 36),
                    human_size(size)
                ));
                dlog(format_args!(
                    "[ui] trashed '{}' ({})",
                    shorten(&name, 48),
                    human_size(size)
                ));
            }
            Err(e) => self.show_error(format!(
                "Could not move {} to the Trash: {e}",
                shorten(&name, 36)
            )),
        }
    }

    /// Take a deleted node out of the tree in place — no rescan, the view
    /// stays where it is.
    pub fn remove_node(&mut self, node: u32) {
        let Some(parent) = self.arena.nodes[node as usize].parent.get() else {
            return;
        };
        let was_inside = self.is_in_subtree(self.current, node);
        self.arena.remove_subtree(parent, node);
        let nodes = &self.arena.nodes;
        self.dir_index.retain(|idx| !nodes[idx as usize].dead);
        let nodes = &self.arena.nodes;
        self.nav_back.retain(|v| !is_under(nodes, *v, node));
        self.nav_forward.retain(|v| !is_under(nodes, *v, node));
        if is_under(nodes, self.focus_node, node) {
            self.focus_node = None;
            self.keyboard = None;
        }
        if self
            .list_view
            .as_ref()
            .is_some_and(|l| is_under(nodes, Some(l.node), node))
        {
            self.list_view = None;
        }
        if let Some(l) = &mut self.list_view {
            l.nav.retain(|n| !is_under(nodes, Some(*n), node));
        }
        if self
            .menu
            .as_ref()
            .is_some_and(|m| is_under(nodes, Some(m.node), node))
        {
            self.close_menu();
        }
        if was_inside || self.current == Some(node) {
            self.current = Some(parent);
            self.zoom = None;
        }
        self.hover_detail = None;
        self.tree_version += 1;
        self.dirty = true;
        // what was taken out: the lists and the search hits are rebuilt from the tree
        self.lists_stale = true;
        self.search_stale = true;
        self.lists_at = a_second_ago();
        // the volume's free space is what actually changed on disk — except
        // on the demo disk, whose capacity is made up
        if let Some((rid, path, demo)) = self
            .root_of_node(parent)
            .map(|r| (r.rid, r.path.clone(), r.demo))
        {
            if !demo {
                let v = volume_info(&path);
                if let Some(r) = self.roots.iter_mut().find(|r| r.rid == rid) {
                    r.volume = v;
                }
            }
        }
    }

    // -- external actions -----------------------------------------------------

    /// Ask before opening `node` — which a file of the demo disk cannot be:
    /// there is no such file on any disk.
    pub fn ask_open(&mut self, node: u32) {
        if self.is_demo(node) {
            self.set_status("A file of the demo disk — made up, so there is nothing to open");
            return;
        }
        self.confirm_open = Some(node);
        self.answer = None;
    }

    /// Ask before moving `node` to the Trash, as the menu and `⌘⌫` do.
    pub fn ask_trash(&mut self, node: u32) {
        self.confirm_trash = Some(node);
        self.answer = None;
    }

    /// `⌘⌫` on the keyboard's cell: the same dialog, the keyboard starting on
    /// Cancel. The way forward cannot be undone, and so is never where Enter
    /// lands first.
    fn trash_from_keyboard(&mut self, node: u32) {
        self.ask_trash(node);
        self.answer = Some(false);
    }

    /// The button the keyboard lands on first in the dialog that is up:
    /// Cancel where the way forward cannot be undone, the way forward in the
    /// other.
    fn first_answer(&self) -> bool {
        self.confirm_trash.is_none()
    }

    /// Answer the dialog that is up, as its buttons do: `yes` is the way
    /// forward, `no` Cancel. Nothing comes of it when no dialog is up.
    pub fn answer_dialog(&mut self, yes: bool) {
        self.answer = None;
        if let Some(node) = self.confirm_trash.take() {
            if yes {
                self.trash_confirmed(node);
            }
        } else if let Some(node) = self.confirm_open.take() {
            if yes {
                let path = self.node_path(node);
                let name = self.arena.nodes[node as usize].name.clone();
                dlog(format_args!("[ui] opening file '{}'", shorten(&name, 48)));
                self.open_path(&path);
            }
        }
    }

    /// Open `path` with its default application (or in Finder for a folder).
    pub fn open_path(&mut self, path: &str) {
        if selftest::running() {
            // a check opens nothing on whose screen it runs
            self.set_status("Open");
            return;
        }
        if let Err(e) = open_command(path) {
            self.show_error(format!("Could not open: {e}"));
        }
    }

    /// System folder picker; scans the chosen folder. A demo window has no
    /// folder of this Mac to scan.
    pub fn browse_folder(&mut self) {
        if self.demo_mode {
            self.show_error(
                "This window shows the demo disk, which is made up. To scan your own folders, start snout without --demo.",
            );
            return;
        }
        if let Some(p) = rfd::FileDialog::new()
            .set_title("Choose a folder to scan")
            .pick_folder()
        {
            self.path_input = p.display().to_string();
            self.add_root(p);
        }
    }

    /// Select `path` in the platform's file manager.
    pub fn reveal_path(&mut self, path: &str, is_dir: bool) {
        if selftest::running() {
            // a check opens no window on whose screen it runs
            self.set_status("Reveal");
            return;
        }
        #[cfg(target_os = "macos")]
        let mut cmd = {
            let mut cmd = std::process::Command::new("open");
            if is_dir {
                cmd.arg(path);
            } else {
                cmd.arg("-R").arg(path);
            }
            cmd
        };
        #[cfg(all(unix, not(target_os = "macos")))]
        let mut cmd = {
            // xdg-open has no "select" mode: open the containing folder
            let mut cmd = std::process::Command::new("xdg-open");
            let parent = Path::new(path)
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            cmd.arg(parent);
            cmd
        };
        #[cfg(windows)]
        let mut cmd = {
            let mut cmd = std::process::Command::new("explorer");
            if is_dir {
                cmd.arg(path);
            } else {
                cmd.arg(format!("/select,{path}"));
            }
            cmd
        };
        #[cfg(not(any(unix, windows)))]
        let mut cmd = {
            let _ = (path, is_dir);
            std::process::Command::new("true")
        };
        if let Err(e) = cmd.spawn() {
            self.show_error(format!("Could not show the item in the file manager: {e}"));
        }
    }
}

/// The items of the context menu of `node`, in the order they are shown.
fn menu_of(app: &App, node: u32) -> Vec<dialogs::Entry> {
    let n = &app.arena.nodes[node as usize];
    dialogs::menu_entries(n.is_dir, n.first_child.is_some(), !app.is_demo(node))
}

fn open_command(path: &str) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(path).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(path).spawn()?;
    }
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn()?;
    }
    Ok(())
}

/// (total, free) bytes of the volume containing `path`; None if unavailable.
pub fn volume_info(path: &Path) -> Option<Volume> {
    let total = fs2::total_space(path).ok()?;
    let free = fs2::free_space(path).ok()?;
    Some(Volume { total, free })
}

/// True when `node` is `ancestor` itself or lies inside it.
/// Absolute path of a node (root names are already absolute).
fn node_path(nodes: &scan::Nodes, node: u32) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let mut c = Some(node);
    while let Some(i) = c {
        let n = &nodes[i as usize];
        parts.push(&n.name);
        c = n.parent.get();
    }
    let mut s = String::new();
    for p in parts.iter().rev() {
        if !s.is_empty() && !s.ends_with('/') {
            s.push('/');
        }
        s.push_str(p);
    }
    s
}

/// Make room for `node` among the `cap` largest in `v`, which is kept
/// largest first — and among equals the earlier node, so a newcomer only
/// belongs ahead of an equal. Returns whether it went in.
fn enter_largest<T>(
    v: &mut Vec<T>,
    cap: usize,
    size: u64,
    size_of: impl Fn(&T) -> u64,
    make: impl FnOnce() -> T,
) -> bool {
    if v.len() >= cap && size <= size_of(&v[cap - 1]) {
        return false;
    }
    let at = v.partition_point(|t| size_of(t) >= size);
    v.insert(at, make());
    v.truncate(cap);
    true
}

/// A path as the window says it: under `home` as `~`, and cut with an
/// ellipsis past `max` characters. `home` is a folder and not the start of
/// a name: beside a home folder `sam` there can be a `samantha`, not under it.
fn shown_path_from(home: Option<&Path>, p: &Path, max: usize) -> String {
    let under = home
        .filter(|h| !h.as_os_str().is_empty())
        .and_then(|h| p.strip_prefix(h).ok());
    let s = match under {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.display()),
        None => p.display().to_string(),
    };
    shorten(&s, max)
}

/// What a scan that reads nothing is waiting for: the folders its walkers
/// are in, as the window shows paths — one by name, more as the first of
/// them and how many more. A scan of the home folder is held by macOS on
/// Documents, on the Desktop and on Downloads at once; the one folder they
/// have in common would say no more than the home folder itself.
fn waiting_on_from(home: Option<&Path>, busy: &[PathBuf]) -> Option<String> {
    let mut busy: Vec<&Path> = busy.iter().map(PathBuf::as_path).collect();
    busy.sort_unstable();
    busy.dedup();
    // the one nearest the top is named first
    busy.sort_by_key(|p| p.components().count());
    // and a folder with another of them above it says nothing that one did not
    let mut kept: Vec<&Path> = Vec::new();
    for p in &busy {
        if kept.iter().all(|k| !p.starts_with(k)) {
            kept.push(p);
        }
    }
    let mut text = shown_path_from(home, kept.first()?, 64);
    match kept.len() - 1 {
        0 => {}
        1 => text.push_str(" and 1 other folder"),
        n => text.push_str(&format!(" and {n} other folders")),
    }
    Some(text)
}

fn waiting_on(busy: &[PathBuf]) -> Option<String> {
    let home = std::env::var_os("HOME");
    waiting_on_from(home.as_deref().map(Path::new), busy)
}

fn is_under(nodes: &scan::Nodes, node: Option<u32>, ancestor: u32) -> bool {
    let mut c = node;
    while let Some(i) = c {
        if i == ancestor {
            return true;
        }
        c = nodes[i as usize].parent.get();
    }
    false
}

/// Keep only the k largest entries, sorted descending, without a full sort.
fn keep_top_by_size(v: &mut Vec<(u64, u32)>, k: usize) {
    if v.len() > k * 2 {
        v.select_nth_unstable_by(k, |a, b| b.0.cmp(&a.0));
        v.truncate(k);
    }
    v.sort_unstable_by_key(|x| std::cmp::Reverse(x.0));
}

// ---------------------------------------------------------------------------
// Frame loop

/// How the window is made. It draws its own title bar, as the system's apps
/// do with a toolbar in it: the frame stays — the traffic lights, the shadow,
/// the resize edges — and the content runs under it to the top of the window.
fn window(opts: &Options) -> egui::ViewportBuilder {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(NAME)
        .with_app_id(NAME)
        .with_inner_size([1320.0, 860.0])
        .with_min_inner_size([900.0, 600.0])
        .with_titlebar_shown(false)
        .with_titlebar_buttons_shown(true)
        .with_fullsize_content_view(true)
        .with_title_shown(false)
        // hidden until its first finished frame: see `App::reveal`
        .with_visible(false);
    if let Some([x, y, w, h]) = opts.window {
        viewport = viewport.with_position([x, y]).with_inner_size([w, h]);
    }
    if let Some(icon) = crate::icon::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    viewport
}

impl eframe::App for App {
    /// Runs before every `ui`, and on its own while the window is hidden or
    /// covered (eframe runs no frame then): what the next frame is built
    /// from, and nothing that reads egui's input — which, without a frame, is
    /// still the input of the last one shown.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.logic(ctx);
        self.dress();
        crate::menu::sync(self, ctx);
        // The self-test in a window steps in `ui`, which a window that is covered, or
        // not in front, does not get to: it asks for its frames, shown or not
        if self.selftest.as_ref().is_some_and(|s| s.windowed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
    }

    /// One frame of the window, in the `Ui` eframe gives: the whole of it.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.ui(ui);
    }
}

impl App {
    /// Give the window its title-bar strip, as soon as there is a window.
    fn dress(&mut self) {
        if !self.window_dressed && self.started.elapsed() < 2 * SHOW_TIMEOUT {
            self.window_dressed = crate::platform::dress_window();
        }
    }
}

thread_local! {
    /// Where the named controls ended up in the frame being built — buttons,
    /// menu items, rows — so the self-test can click them like a user would.
    static HITS: std::cell::RefCell<Vec<(&'static str, egui::Rect)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Give the frame a key, pressed and released, for the text field that has
/// the keyboard — as a menu item does for the key it stands in for.
fn key(ctx: &egui::Context, key: egui::Key, modifiers: egui::Modifiers) {
    ctx.input_mut(|i| {
        for pressed in [true, false] {
            i.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            });
        }
    });
}

/// Remember that the control called `name` covers `rect` this frame.
pub fn hit(name: &'static str, rect: egui::Rect) {
    HITS.with(|h| h.borrow_mut().push((name, rect)));
}

/// Where the control called `name` was in the frame that just ran; the `n`-th
/// one, counted from the top, when several share a name (the rows of the
/// contents browser).
pub fn hotspot(name: &str, n: usize) -> Option<egui::Rect> {
    HITS.with(|h| {
        h.borrow()
            .iter()
            .filter(|(k, _)| *k == name)
            .nth(n)
            .map(|(_, r)| *r)
    })
}

impl App {
    /// What runs before a frame, off screen too, where no window and no
    /// eframe stand between the two: the same thing eframe calls on its own
    /// while the window is hidden.
    pub fn logic(&mut self, ctx: &egui::Context) {
        // what the menu bar was asked for, before the frame reads anything
        for action in crate::menu::take() {
            self.menu_action(ctx, action);
        }
        self.drain_messages(ctx);
        if let Ok(Some(faces)) = self.sys_font_rx.try_recv() {
            self.sys_fonts = Some(faces);
            self.fonts_dirty = true;
        }
        if self.fonts_dirty {
            theme::install_fonts(ctx, &self.scripts, self.sys_fonts.as_deref());
            self.fonts_dirty = false;
            self.dirty = true;
        }
        if !self.shown {
            self.reveal(ctx);
        }
    }

    /// One frame of the whole interface. It runs the same on screen and off
    /// screen, which is what lets the self-test drive it with real input.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // a handle of its own, so that `ui` stays free for the panels
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        // whether a screen reader is asking for the tree this frame
        crate::a11y::ask(ctx);
        HITS.with(|h| h.borrow_mut().clear());
        // the groups as the frame before laid them out; this frame's are
        // gathered as it is drawn
        let groups = std::mem::take(&mut self.groups);
        self.handle_drops(ctx);
        // the theme can follow the system, so it is re-applied every frame (cheap)
        theme::set_style(self.style);
        self.reduce_motion = crate::platform::reduce_motion();
        theme::apply_style(ctx, theme::is_dark(ctx, self.theme));
        self.refresh_search(ctx);
        self.refresh_lists(false);
        self.handle_keys(ctx, &groups);
        // after the keys: from nowhere, Shift+Tab is answered here, and the
        // toolkit must not answer it too
        self.offer_map(ctx);
        self.update_title(ctx);

        self.frame(ui);
        // the lists this frame drew: their arrows are the keys of the next
        self.groups = gfx::take_groups();
        // An arrow is no way on from a button or a row: Tab is. (In a list the
        // arrow along it goes from one row to the next, `handle_keys`.) The
        // toolkit's own way with an arrow — to whatever control lies that
        // way — is kept off the control that has the keyboard. The map walks
        // its cells with them, a field moves its caret, and what a menu or a
        // dialog has is its own.
        if self.own_keys() && !self.typing(ctx) {
            match ctx.memory(|m| m.focused()) {
                Some(id) if Some(id) != self.map_id => ctx.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    );
                }),
                _ => {}
            }
        }
        // a cell the keyboard was on may have gone with the new layout
        self.settle_keyboard();
        dialogs::show(ctx, self);
        // the ring of the keyboard, over everything drawn in the frame
        gfx::paint_focus(ctx);
        for id in self.focus_requests.drain(..) {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        self.tick_notices();
        self.watchdog();
        // the harness needs `&mut self`, so it steps outside the borrow for a moment
        if self.selftest.is_some() {
            let mut st = self.selftest.take();
            if let Some(st) = &mut st {
                st.tick(ctx, self);
            }
            self.selftest = st;
        }
        // a check keeps what a key copies for itself
        selftest::keep_what_was_copied(ctx);
        if self.zoom.is_some() || self.focus_ring_animating() {
            ctx.request_repaint();
        }
    }
}

impl App {
    /// Open the window on its first finished frame. It starts hidden, and
    /// eframe runs no frame at all while it is: the colours, the font and the
    /// symbols come from the system on other threads meanwhile. When they
    /// are in, one whole frame is painted with the window still hidden, and
    /// eframe shows the window right after it — nothing unfinished is ever
    /// on screen, and no frame is spent waiting. After `SHOW_TIMEOUT` the
    /// frame is painted with whatever has arrived, so a slow system delays
    /// the window, it never loses it.
    fn reveal(&mut self, ctx: &egui::Context) {
        let waited = self.started.elapsed();
        if self.system_ready() || waited >= SHOW_TIMEOUT {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
            self.shown = true;
        } else if !self.wait_timed {
            self.wait_timed = true;
            ctx.request_repaint_after(SHOW_TIMEOUT);
        }
    }

    /// Whether everything the interface is drawn with has arrived: the system
    /// font (installed, not just read), the accent colour and the symbols.
    fn system_ready(&self) -> bool {
        self.sys_fonts.is_some() && !self.fonts_dirty && crate::platform::ready()
    }
}

impl App {
    /// The parts of the window that stay where they are: the sidebar, the
    /// strip at the top, the content area with the map and the legend in it,
    /// and the status bar — laid out the way a window with a full-height
    /// sidebar is laid out, with the content floating on the window's backdrop.
    fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        let pal = theme::palette_for(ctx.global_style().visuals.dark_mode);
        let style = ctx.global_style();
        let frame = |fill| {
            egui::Frame::side_top_panel(&style)
                .fill(fill)
                .inner_margin(egui::Margin::ZERO)
        };

        // The window's backdrop shows wherever nothing else draws: round the
        // content area, and under the sidebar and the strip at the top.
        let window = ctx.content_rect();
        egui::Painter::new(ctx.clone(), egui::LayerId::background(), window).rect_filled(
            window,
            0.0,
            pal.sidebar,
        );

        // The sidebar runs the full height of the window, under the traffic
        // lights; everything else is laid out in the column next to it.
        let mut sidebar_edge: Option<f32> = None;
        // The panel's own id, and its splitter's — the toolkit's name for it,
        // the panel's with `__resize`: on it, ← and → move the edge
        self.sidebar_panel = None;
        self.splitter = None;
        if !self.sidebar_hidden {
            let panel = ui.scope_id().with_salt(egui::IdSalt::new("sidebar"));
            self.sidebar_panel = Some(panel);
            self.splitter = Some(panel.with("__resize"));
            let side = egui::Panel::left("sidebar")
                .resizable(true)
                .default_size(SIDEBAR_WIDTH)
                .size_range(SIDEBAR_MIN..=SIDEBAR_MAX)
                // the hairline between the panels is snout's own, drawn below
                .show_separator_line(false)
                .frame(
                    frame(pal.sidebar).inner_margin(egui::epaint::MarginF32::symmetric(10.0, 0.0)),
                )
                .show(ui, |ui| {
                    gfx::own(ui, "sidebar", |ui| sidebar::show(ui, self))
                });
            sidebar_edge = Some(side.response.rect.right());
            if let Some(id) = self.splitter {
                // said to a screen reader too, which cannot drag an edge
                ctx.accesskit_node_builder(id, |node| {
                    node.set_description(
                        "The edge of the sidebar: left and right arrows move it".to_owned(),
                    );
                });
            }
        }
        toolbar::show(ui, self);

        // The status bar belongs to the window's frame: below the content,
        // on the backdrop, with a little information about what is shown.
        egui::Panel::bottom("status-bar")
            .show_separator_line(false)
            .frame(frame(pal.sidebar).inner_margin(egui::epaint::MarginF32::symmetric(12.0, 0.0)))
            .exact_size(metrics::STATUS_BAR)
            .show(ui, |ui| self.status_bar(ui));

        // The content area: one rounded panel that floats on the backdrop,
        // with the map in it and the legend of file kinds at its bottom edge.
        let inset = egui::epaint::MarginF32::symmetric(metrics::CONTENT_INSET, 0.0);
        let corner = metrics::CONTENT_CORNER;
        let has_legend = self.kind_bytes.iter().any(|&b| b > 0);
        let mut legend_rect: Option<egui::Rect> = None;
        if has_legend {
            let panel = egui::Panel::bottom("kind-legend")
                .show_separator_line(false)
                .frame(
                    frame(pal.panel)
                        .outer_margin(inset)
                        .inner_margin(egui::epaint::MarginF32::symmetric(12.0, 0.0))
                        .corner_radius(egui::CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: corner as u8,
                            se: corner as u8,
                        }),
                )
                .show(ui, |ui| {
                    gfx::own(ui, "legend", |ui| sidebar::kind_legend(ui, self))
                });
            legend_rect = Some(panel.response.rect);
        }
        let map = egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&style)
                    .fill(pal.canvas)
                    .inner_margin(egui::Margin::ZERO)
                    .outer_margin(inset)
                    .corner_radius(egui::CornerRadius {
                        nw: corner as u8,
                        ne: corner as u8,
                        sw: if has_legend { 0 } else { corner as u8 },
                        se: if has_legend { 0 } else { corner as u8 },
                    }),
            )
            .show(ui, |ui| gfx::own(ui, "map", |ui| canvas::show(ui, self)));

        // What the content was drawn over: the corners of its rounded panel,
        // and the hairline between the sidebar and everything else. Painted
        // after the panels, in their own layer, so popups still cover them.
        let over = egui::Painter::new(ctx.clone(), egui::LayerId::background(), window);
        if let Some(x) = sidebar_edge {
            over.vline(
                x - 0.5,
                0.0..=window.bottom(),
                egui::Stroke::new(1.0_f32, pal.border),
            );
        }
        let map_rect = map
            .response
            .rect
            .shrink2(egui::Vec2::new(metrics::CONTENT_INSET, 0.0));
        gfx::cover_corner(
            &over,
            map_rect.left_top(),
            egui::vec2(1.0, 1.0),
            corner,
            pal.sidebar,
        );
        gfx::cover_corner(
            &over,
            map_rect.right_top(),
            egui::vec2(-1.0, 1.0),
            corner,
            pal.sidebar,
        );
        let bottom = legend_rect.map_or(map_rect, |r| {
            r.shrink2(egui::Vec2::new(metrics::CONTENT_INSET, 0.0))
        });
        if bottom.height() > 0.0 {
            gfx::cover_corner(
                &over,
                bottom.left_bottom(),
                egui::vec2(1.0, -1.0),
                corner,
                pal.sidebar,
            );
            gfx::cover_corner(
                &over,
                bottom.right_bottom(),
                egui::vec2(-1.0, -1.0),
                corner,
                pal.sidebar,
            );
        }
    }
}

/// An instant one second in the past (throttles that should fire right away).
fn a_second_ago() -> Instant {
    Instant::now()
        .checked_sub(Duration::from_secs(1))
        .unwrap_or_else(Instant::now)
}

impl App {
    fn handle_drops(&mut self, ctx: &egui::Context) {
        let (dropped, hovering) = ctx.input(|i| {
            let paths: Vec<PathBuf> = i
                .raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect();
            (paths, !i.raw.hovered_files.is_empty())
        });
        self.drag_hover = hovering;
        for p in dropped {
            if p.is_dir() {
                self.add_root(p);
            } else {
                self.show_error(format!(
                    "Only folders can be scanned — {} is a file",
                    shorten(&p.display().to_string(), 48)
                ));
            }
        }
    }

    /// True for a moment after a jump, while the focus ring is pulsing.
    pub fn focus_ring_animating(&self) -> bool {
        self.focus_node.is_some() && !self.reduce_motion && self.focus_at.elapsed() < FOCUS_PULSE
    }

    fn handle_keys(&mut self, ctx: &egui::Context, groups: &[(bool, Vec<egui::Id>)]) {
        use egui::{Key, Modifiers};
        let was_typing = std::mem::take(&mut self.was_typing);
        let modal = self.confirm_trash.is_some() || self.confirm_open.is_some();
        let menu_open = self.menu.is_some() || self.view_menu.is_some();
        let typing = self.typing(ctx);
        self.was_typing = typing;
        // The toolkit's keyboard focus: on the map, on a button or a row of the
        // toolbar or the sidebar, or nowhere
        let focused = ctx.memory(|m| m.focused());
        let on_map = focused.is_some() && focused == self.map_id;
        // The keyboard is on a button or a row of the toolbar or the sidebar
        // — unless a menu, a dialog or the Contents window is up, whose keys
        // are their own from here on
        let on_control = self.own_keys() && focused.is_some() && !on_map && !typing;
        let was_on_control = std::mem::take(&mut self.was_on_control);
        self.was_on_control = on_control;
        // While a menu, a dialog or the Contents window is up, its keys are
        // its own: the toolkit's focus stays where it is, and goes back to
        // what had it when they are gone
        if menu_open || modal || self.list_view.is_some() {
            if let Some(id) = focused {
                ctx.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        id,
                        egui::EventFilter {
                            tab: true,
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            escape: true,
                        },
                    )
                });
            }
            // And with nothing focused, Tab would give the toolkit's focus
            // to the first control of the window there is: it does not
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }

        let (
            cmd_f,
            escape,
            backspace,
            enter,
            back,
            forward,
            up,
            down,
            copy,
            look,
            rescan,
            quit,
            sidebar,
            tab,
            left,
            right,
            plain_up,
            plain_down,
            trash,
            list_contents,
            reveal,
            context_menu,
        ) = ctx.input(|i| {
            let cmd = if cfg!(target_os = "macos") {
                i.modifiers.mac_cmd
            } else {
                i.modifiers.ctrl
            };
            let alt = i.modifiers.alt;
            (
                cmd && i.key_pressed(Key::F),
                i.key_pressed(Key::Escape),
                // ⌘⌫ is the Finder's *Move to Trash*; the key alone goes up
                !cmd && i.key_pressed(Key::Backspace),
                // ⌃⏎ is the menu's own, further down
                i.key_pressed(Key::Enter) && !i.modifiers.ctrl,
                (alt && i.key_pressed(Key::ArrowLeft)) || (cmd && i.key_pressed(Key::OpenBracket)),
                (alt && i.key_pressed(Key::ArrowRight))
                    || (cmd && i.key_pressed(Key::CloseBracket)),
                cmd && i.key_pressed(Key::ArrowUp),
                // ⌘↓ goes into the folder under the pointer, as ⌘↑ comes out of it
                cmd && i.key_pressed(Key::ArrowDown),
                // ⌘C never arrives as a key: the window's toolkit reports it as
                // a request to copy. ⌥⌘C — the Finder's *Copy as Pathname* — is
                // no copy command of the toolkit's, and comes as the key it is
                i.events.iter().any(|e| matches!(e, egui::Event::Copy))
                    || (alt && cmd && i.key_pressed(Key::C)),
                // the space bar looks, as it does in the Finder
                i.key_pressed(Key::Space) && !cmd && !alt,
                // ⇧⌘R shows the cell in the Finder
                cmd && !i.modifiers.shift && i.key_pressed(Key::R),
                cmd && (i.key_pressed(Key::Q) || i.key_pressed(Key::W)),
                // the Finder's shortcut for the sidebar
                i.modifiers.ctrl && cmd && i.key_pressed(Key::S),
                // the keyboard over the map: Tab brings it, the arrow keys walk it
                i.key_pressed(Key::Tab),
                !cmd && !alt && i.key_pressed(Key::ArrowLeft),
                !cmd && !alt && i.key_pressed(Key::ArrowRight),
                !cmd && !alt && i.key_pressed(Key::ArrowUp),
                !cmd && !alt && i.key_pressed(Key::ArrowDown),
                cmd && i.key_pressed(Key::Backspace),
                // ⌘2 is the Finder's list view
                cmd && i.key_pressed(Key::Num2),
                cmd && i.modifiers.shift && i.key_pressed(Key::R),
                // ⌃⏎ is the key macOS gives the right-click
                i.modifiers.ctrl && i.key_pressed(Key::Enter),
            )
        });
        let alt = ctx.input(|i| i.modifiers.alt);
        let shift = ctx.input(|i| i.modifiers.shift);

        if cmd_f {
            if let Some(l) = self.list_view.as_mut() {
                // the window's own filter, while the Contents window is open
                l.focus_filter = true;
            } else {
                self.focus_search = true;
            }
        }
        if sidebar {
            self.toggle_sidebar();
            ctx.input_mut(|i| i.consume_key(Modifiers::CTRL | Modifiers::COMMAND, Key::S));
        }
        // In the filter of the Contents window, Esc clears the filter first,
        // as it does in the search field — the window closes on the next Esc
        let in_list_filter =
            self.list_view.is_some() && self.list_in_filter(ctx) && !menu_open && !modal;
        if escape
            && in_list_filter
            && self
                .list_view
                .as_ref()
                .is_some_and(|l| !l.filter.is_empty())
        {
            if let Some(l) = self.list_view.as_mut() {
                l.filter.clear();
                if let Some(id) = l.filter_id {
                    // egui has just taken the field's focus away: given back
                    ctx.memory_mut(|m| m.request_focus(id));
                }
            }
            ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            return;
        }
        // Esc closes the Contents window, as it closes a sheet — and does
        // only that: the map stays where it is. Not while a question is up
        // over it: that Esc answers the question, and nothing else
        let closed_list = escape && self.list_view.is_some() && !menu_open && !modal;
        if closed_list {
            self.list_view = None;
            ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        }
        if modal {
            // The keyboard is on the buttons of the dialog that is up: Enter or
            // the space bar chooses the one it is on, Tab and the arrows move
            // it to the other, Esc is Cancel. Where the keyboard is on neither,
            // they land on the dialog's own default — Cancel where the way
            // forward cannot be undone.
            if escape {
                self.answer_dialog(false);
            } else if enter || look {
                self.answer_dialog(self.answer.unwrap_or_else(|| self.first_answer()));
            } else if tab || left || right {
                self.answer = Some(match self.answer {
                    Some(on) => !on,
                    None => self.first_answer(),
                });
            }
            ctx.input_mut(|i| {
                for key in [
                    Key::Escape,
                    Key::Enter,
                    Key::Backspace,
                    Key::Tab,
                    Key::Space,
                    Key::ArrowLeft,
                    Key::ArrowRight,
                ] {
                    i.consume_key(Modifiers::NONE, key);
                }
                i.consume_key(Modifiers::SHIFT, Key::Tab);
            });
            return;
        }
        if quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if menu_open {
            let context = self.menu.is_some();
            if escape {
                self.close_menu();
                self.view_menu = None;
                ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            } else if context {
                // The keyboard is in the context menu: ↑ and ↓ walk its items,
                // Enter chooses the one lit. It got there by ⌃⏎ — its first
                // item lit — or by an arrow key, from the top.
                if plain_down || plain_up {
                    self.menu_step(plain_down);
                }
                if enter {
                    self.menu_choose(ctx);
                }
            }
            // nothing else reaches the map while a menu is up
            ctx.input_mut(|i| {
                for key in [
                    Key::Enter,
                    Key::Space,
                    Key::Tab,
                    Key::ArrowUp,
                    Key::ArrowDown,
                    Key::ArrowLeft,
                    Key::ArrowRight,
                ] {
                    i.consume_key(Modifiers::NONE, key);
                }
                i.consume_key(Modifiers::SHIFT, Key::Tab);
            });
            return;
        }
        // Esc in a text field only leaves the field; the view is left alone.
        // In the search field it clears the search first, as it does in the
        // Finder, and leaves the field the next time.
        let in_search = self
            .search_box
            .is_some_and(|id| ctx.memory(|m| m.had_focus_last_frame(id)));
        // Esc on a button or a row only leaves it: the toolkit has taken the
        // focus off it before this runs, and the view stays where it is
        if escape && (typing || was_typing || in_search || on_control || was_on_control) {
            if in_search && !self.search_query.is_empty() {
                self.search_query.clear();
                // egui takes the focus from a field as soon as Esc is pressed,
                // before this runs: the field is given it back
                if let Some(id) = self.search_box {
                    ctx.memory_mut(|m| m.request_focus(id));
                }
                ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                return;
            }
            let focused = ctx.memory(|m| m.focused());
            if let Some(id) = focused {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
            return;
        }
        if typing {
            // a text field has the keyboard now: the map gives up its cell
            self.keyboard = None;
            // ⌘[ and ⌘] edit no text, so they still go back and forward while
            // the search field has the focus. Alt+← and Alt+→ move the caret
            // by word in a text field, so those stay with the field.
            if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::OpenBracket))
                && self.can_back()
            {
                self.go_back();
            }
            if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::CloseBracket))
                && self.can_forward()
            {
                self.go_forward();
            }
            if in_list_filter && tab {
                // Tab leaves the filter for the window's own order: on from
                // its first row, back from its last stop
                self.list_leave_filter(ctx);
                self.list_tab(!shift);
                ctx.input_mut(|i| {
                    i.consume_key(Modifiers::NONE, Key::Tab);
                    i.consume_key(Modifiers::SHIFT, Key::Tab);
                });
                return;
            }
            if in_list_filter && (plain_down || plain_up || enter) {
                // Out of the filter, into the rows: ↓ and Enter from the top,
                // ↑ from the bottom
                self.list_leave_filter(ctx);
                self.list_step(!plain_up);
                ctx.input_mut(|i| {
                    i.consume_key(Modifiers::NONE, Key::Enter);
                    i.consume_key(Modifiers::NONE, Key::ArrowDown);
                    i.consume_key(Modifiers::NONE, Key::ArrowUp);
                });
                return;
            }
            return;
        }
        // The Contents window is the front one while it is open: the arrows
        // walk its rows, lit one at a time; Tab brings the keyboard to them
        // and goes on to the headers and *Back*; Enter takes what is lit.
        if self.list_view.is_some() {
            if plain_down || plain_up {
                self.list_step(plain_down);
                ctx.input_mut(|i| {
                    i.consume_key(Modifiers::NONE, Key::ArrowDown);
                    i.consume_key(Modifiers::NONE, Key::ArrowUp);
                });
                return;
            }
            if left || right {
                // ← and → walk nothing in the window, and not the map behind it
                ctx.input_mut(|i| {
                    i.consume_key(Modifiers::NONE, Key::ArrowLeft);
                    i.consume_key(Modifiers::NONE, Key::ArrowRight);
                });
                return;
            }
            if tab {
                self.list_tab(!shift);
                ctx.input_mut(|i| {
                    i.consume_key(Modifiers::NONE, Key::Tab);
                    i.consume_key(Modifiers::SHIFT, Key::Tab);
                });
                return;
            }
            if enter && self.list_choose() {
                ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
                return;
            }
        }
        if on_control {
            // The keyboard is on a button or a row of the toolbar or the
            // sidebar. Tab and Shift+Tab go from it to the next one and to
            // the one before, the toolkit's own way; Enter or the space bar
            // presses it; Esc leaves it. Nothing here acts on a cell of the
            // map meanwhile.
            self.keyboard = None;
            // The sidebar's splitter: ← and → move the edge, further with ⇧
            if focused == self.splitter {
                let by = i32::from(right) - i32::from(left);
                if by != 0 {
                    let step = if shift { 32.0 } else { 8.0 };
                    self.resize_sidebar(ctx, by as f32 * step);
                    ctx.input_mut(|i| {
                        i.consume_key(Modifiers::NONE, Key::ArrowLeft);
                        i.consume_key(Modifiers::NONE, Key::ArrowRight);
                    });
                }
                return;
            }
            // In a list that is one stop — the largest files, the hits of a
            // search, the legend, a segmented control — the arrow along it
            // goes from one row to the next
            for (horizontal, ids) in groups {
                let Some(at) = ids.iter().position(|&id| Some(id) == focused) else {
                    continue;
                };
                let step = if *horizontal {
                    i32::from(right) - i32::from(left)
                } else {
                    i32::from(plain_down) - i32::from(plain_up)
                };
                let to = at as i32 + step;
                if (0..ids.len() as i32).contains(&to) {
                    let id = ids[to as usize];
                    ctx.memory_mut(|m| m.request_focus(id));
                }
                ctx.input_mut(|i| {
                    if *horizontal {
                        i.consume_key(Modifiers::NONE, Key::ArrowLeft);
                        i.consume_key(Modifiers::NONE, Key::ArrowRight);
                    } else {
                        i.consume_key(Modifiers::NONE, Key::ArrowUp);
                        i.consume_key(Modifiers::NONE, Key::ArrowDown);
                    }
                });
            }
            ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Tab);
                i.consume_key(Modifiers::SHIFT, Key::Tab);
            });
            return;
        }
        // The keyboard over the map. From nowhere, Tab brings it — onto the
        // cell the pointer is over, or onto the largest item. On the map, Tab
        // takes it away: the toolkit gives the keyboard to the first control
        // of the sidebar, and from there Tab goes on through the window. An
        // arrow key walks the map from cell to cell, the first one bringing it.
        if tab {
            if on_map {
                self.keyboard = None;
            } else {
                self.keyboard_on();
                if shift && focused.is_none() {
                    // From nowhere, Shift+Tab brings the keyboard to the map
                    // as Tab does. The toolkit would give it to the last
                    // control instead: the map asks for it first here.
                    if let Some(id) = self.map_id {
                        ctx.memory_mut(|m| {
                            m.request_focus(id);
                            m.move_focus(egui::FocusDirection::None);
                        });
                    }
                }
            }
            ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Tab);
                i.consume_key(Modifiers::SHIFT, Key::Tab);
            });
        }
        let dir = if left {
            Some(layout::Dir::Left)
        } else if right {
            Some(layout::Dir::Right)
        } else if plain_up {
            Some(layout::Dir::Up)
        } else if plain_down {
            Some(layout::Dir::Down)
        } else {
            None
        };
        if let Some(dir) = dir {
            if self.keyboard.is_some() {
                self.keyboard_move(dir);
            } else {
                self.keyboard_on();
            }
        }
        let by_keyboard = self.keyboard.is_some();
        let leaving = self.current;
        if (escape && !closed_list) || backspace || up {
            ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Escape);
                i.consume_key(Modifiers::NONE, Key::Backspace);
            });
            self.zoom_out();
            if by_keyboard {
                self.keyboard_back(leaving);
            }
        }
        if back && self.can_back() {
            self.go_back();
            if by_keyboard {
                self.keyboard_back(leaving);
            }
        }
        if forward && self.can_forward() {
            self.go_forward();
            if by_keyboard {
                self.keyboard_back(leaving);
            }
        }
        // what the keys that act on a cell act on
        let target = self.key_target();
        if enter {
            if let Some(n) = target {
                if self.arena.nodes[n as usize].is_dir {
                    self.enter_node(n);
                    self.keyboard_into(by_keyboard);
                } else {
                    self.ask_open_from_keyboard(n);
                }
            }
        }
        if down {
            if let Some(n) = target {
                // a folder is gone into; a file is left alone
                self.enter_node(n);
                self.keyboard_into(by_keyboard);
            }
        }
        if copy {
            // ⌘C copies what the keys act on — ⌥⌘C its path. In a text field
            // the request was left to the field above
            if let Some(n) = target {
                self.copy_node(ctx, n, alt);
            }
        }
        if look {
            if let Some(n) = target {
                self.look_at(n);
            }
        }
        if trash {
            // as the Finder's ⌘⌫ does: onto the Trash, after asking
            if let Some(n) = target {
                self.trash_from_keyboard(n);
            }
        }
        if list_contents {
            if let Some(n) = target {
                self.list_contents(n);
            }
        }
        if reveal {
            if let Some(n) = target {
                self.reveal_node(n);
            }
        }
        if context_menu {
            // as the right-click does, for the keyboard
            if let Some(n) = target {
                self.open_menu_by_keyboard(ctx, n);
            }
        }
        if rescan {
            self.rescan_shown();
        }
    }

    /// Whether the window's own keys are the map's and its controls': no
    /// menu, no dialog and no Contents window is up over them.
    fn own_keys(&self) -> bool {
        self.menu.is_none()
            && self.view_menu.is_none()
            && self.confirm_trash.is_none()
            && self.confirm_open.is_none()
            && self.list_view.is_none()
    }

    /// Whether a text field has the keyboard: the search field, the one a
    /// path is typed in, or the filter of the Contents window. The map can
    /// hold it too, for its arrow keys, and so can a button or a row of the
    /// toolbar or the sidebar — and neither is typing.
    pub fn typing(&self, ctx: &egui::Context) -> bool {
        ctx.memory(|m| m.focused()).is_some_and(|id| {
            self.search_box == Some(id)
                || self.path_box == Some(id)
                || self
                    .list_view
                    .as_ref()
                    .is_some_and(|l| l.filter_id == Some(id))
        })
    }

    /// The node the keyboard rests on, while it still rests on one.
    pub fn keyboard_node(&self) -> Option<u32> {
        match self.keyboard? {
            Keyboard::Home => layout::stops(&self.cells).next().map(|s| s.node),
            Keyboard::At(n) => layout::stops(&self.cells).any(|s| s.node == n).then_some(n),
        }
    }

    /// The place the keyboard rests on when it is on `node`, if it is one.
    fn stop_of_node(&self, node: u32) -> Option<layout::Stop> {
        self.cells
            .iter()
            .rev()
            .find(|c| c.node == Some(node))
            .and_then(layout::stop_of)
    }

    /// Bring the keyboard to the map: onto the cell the pointer is over,
    /// or onto the largest item of the view. The arrow keys move on from
    /// there.
    fn keyboard_on(&mut self) {
        let hovered = self
            .hovered
            .and_then(|h| self.cells.get(h))
            .and_then(|c| c.node);
        self.keyboard = Some(hovered.map_or(Keyboard::Home, Keyboard::At));
        self.settle_keyboard();
    }

    /// The keyboard was on the map, and the cell it was on has gone: back
    /// onto the largest item of the view.
    fn keyboard_home(&mut self, was: bool) {
        if was {
            self.keyboard = Some(Keyboard::Home);
        }
    }

    /// Walk the keyboard one cell in a direction; at an edge it stays.
    fn keyboard_move(&mut self, dir: layout::Dir) {
        let from = self.keyboard_node().and_then(|n| self.stop_of_node(n));
        if let Some(next) = from.and_then(|f| layout::neighbour(&self.cells, f, dir)) {
            // a notice would hide where the keyboard has gone
            self.status = None;
            self.keyboard_to(next.node);
        }
    }

    /// `Home` is the largest item, once the view has one. A cell that is not
    /// one any more — the view changed under it, a rescan, a window that made
    /// it too small — sends the keyboard there, rather than off the map.
    fn settle_keyboard(&mut self) {
        match self.keyboard {
            Some(Keyboard::Home) => {
                let first = layout::stops(&self.cells).next().map(|s| s.node);
                if let Some(node) = first {
                    self.keyboard_to(node);
                }
            }
            Some(Keyboard::At(n)) if self.stop_of_node(n).is_none() => {
                self.keyboard = Some(Keyboard::Home);
            }
            Some(Keyboard::At(_)) | None => {}
        }
    }

    /// Rest the keyboard on `node`: the ring marks it, steady.
    fn keyboard_to(&mut self, node: u32) {
        self.keyboard = Some(Keyboard::At(node));
        self.focus_node = Some(node);
        // no pulse: the ring is steady where the keyboard walks
        self.focus_at = Instant::now()
            .checked_sub(Duration::from_secs(10))
            .unwrap_or_else(Instant::now);
    }

    /// A folder was entered by the keyboard's own key: the keyboard goes on
    /// to its largest item.
    fn keyboard_into(&mut self, by_keyboard: bool) {
        if by_keyboard {
            self.keyboard = Some(Keyboard::Home);
        }
    }

    /// The view changed under the keyboard's own key: the keyboard rests on
    /// the folder it just left, where that is a cell of the view it landed
    /// in — and otherwise goes to the largest item there.
    fn keyboard_back(&mut self, left: Option<u32>) {
        match left {
            Some(folder) => self.keyboard_to(folder),
            None => self.keyboard = Some(Keyboard::Home),
        }
    }

    /// `↑` and `↓` in the Contents window: on to the next row — from the top
    /// for `↓` and from the bottom for `↑` where the keyboard was on none. At
    /// either end it stays, as it does in the Finder.
    fn list_step(&mut self, down: bool) {
        let Some(l) = self.list_view.as_mut() else {
            return;
        };
        let n = l.rows(&self.arena, self.tree_version).len();
        if n == 0 {
            return;
        }
        l.on = Some(match l.on {
            None if down => 0,
            None => n - 1,
            Some(i) if down => (i + 1).min(n - 1),
            Some(i) => i.saturating_sub(1),
        });
        l.keys = ListKeys::Rows;
        l.follow = true;
    }

    /// `Tab` in the Contents window: from the rows on to the headers and
    /// *Back*, and round to the rows again — past *Back* while there is
    /// nowhere to go back to, and past the rows while a filter leaves none.
    /// `⇧Tab` goes the other way.
    fn list_tab(&mut self, forward: bool) {
        let Some(l) = self.list_view.as_mut() else {
            return;
        };
        let has_rows = !l.rows(&self.arena, self.tree_version).is_empty();
        let mut stops = Vec::with_capacity(4);
        if has_rows {
            stops.push(ListKeys::Rows);
        }
        stops.push(ListKeys::Name);
        stops.push(ListKeys::Size);
        if !l.nav.is_empty() {
            stops.push(ListKeys::Back);
        }
        let at = stops.iter().position(|s| *s == l.keys);
        let next = match at {
            None if forward => 0,
            None => stops.len() - 1,
            Some(i) => (i as isize + if forward { 1 } else { -1 }).rem_euclid(stops.len() as isize)
                as usize,
        };
        l.keys = stops[next];
        if l.keys == ListKeys::Rows && l.on.is_none() {
            l.on = Some(0);
            l.follow = true;
        }
    }

    /// `Enter` in the Contents window: the row the keyboard is on — into a
    /// folder, or a file marked on the map — or the header to sort by, or
    /// *Back*. False where the keyboard is on none of them.
    fn list_choose(&mut self) -> bool {
        let Some(l) = self.list_view.as_mut() else {
            return false;
        };
        match l.keys {
            ListKeys::Rows => {
                let Some(k) =
                    l.on.and_then(|i| l.rows(&self.arena, self.tree_version).get(i).copied())
                else {
                    return false;
                };
                self.list_row_clicked(k);
                if let Some(l) = self.list_view.as_mut() {
                    if l.node == k {
                        // a folder come into starts on its first row, as in the Finder
                        l.on = Some(0);
                        l.follow = true;
                    }
                }
                true
            }
            ListKeys::Name => {
                self.list_sort(ListKeys::Name);
                true
            }
            ListKeys::Size => {
                self.list_sort(ListKeys::Size);
                true
            }
            ListKeys::Back => {
                self.list_back();
                true
            }
            ListKeys::Nowhere => false,
        }
    }

    /// Sort the Contents window by a header, as clicking it does: by name,
    /// or by size — largest first where the list was by name, and the other
    /// way round where it was by size already.
    fn list_sort(&mut self, by: ListKeys) {
        let Some(l) = self.list_view.as_mut() else {
            return;
        };
        l.sort = match by {
            ListKeys::Name => ListSort::Name,
            _ => match l.sort {
                ListSort::SizeDesc => ListSort::SizeAsc,
                _ => ListSort::SizeDesc,
            },
        };
        // the keyboard stays on the entry it is on, wherever it has moved to
        self.list_keep_lit();
    }

    /// The keyboard stays on the entry it is on — or was on, before it went
    /// on to a header or to Back — wherever among the rows a new sort or
    /// filter has moved it. On none where it is gone, and the keyboard was on
    /// the rows.
    fn list_keep_lit(&mut self) {
        let Some(l) = self.list_view.as_mut() else {
            return;
        };
        let lit = l.on.and_then(|i| l.shown().get(i).copied());
        l.on = lit.and_then(|k| {
            l.rows(&self.arena, self.tree_version)
                .iter()
                .position(|&x| x == k)
        });
        if l.on.is_none() && l.keys == ListKeys::Rows {
            l.keys = ListKeys::Nowhere;
        }
    }

    /// The pointer has acted in the Contents window: the keyboard is on
    /// none of it until a key brings it back.
    fn list_unlit(&mut self) {
        if let Some(l) = self.list_view.as_mut() {
            l.on = None;
            l.keys = ListKeys::Nowhere;
        }
    }

    /// The window's filter gives up the keyboard.
    fn list_leave_filter(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.list_view.as_ref().and_then(|l| l.filter_id) {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
    }

    /// *Back* in the Contents window: out of the folder, the keyboard on the
    /// row it was come into by.
    fn list_back(&mut self) {
        let Some(l) = self.list_view.as_mut() else {
            return;
        };
        let Some(from) = l.nav.pop() else {
            return;
        };
        let left = l.node;
        l.node = from;
        l.filter.clear();
        l.on = l
            .rows(&self.arena, self.tree_version)
            .iter()
            .position(|&k| k == left);
        l.keys = if l.on.is_some() {
            ListKeys::Rows
        } else {
            ListKeys::Nowhere
        };
        l.follow = true;
    }

    /// The filter field of the Contents window has the keyboard — this
    /// frame, or the one before: egui takes a field's focus away as soon as
    /// Esc is pressed, before that key is read here.
    fn list_in_filter(&self, ctx: &egui::Context) -> bool {
        let Some(id) = self.list_view.as_ref().and_then(|l| l.filter_id) else {
            return false;
        };
        ctx.memory(|m| m.has_focus(id) || m.had_focus_last_frame(id))
    }

    /// Enter, or the context menu walked to *Open*, on a file: it asks, and
    /// the keyboard starts on Open.
    fn ask_open_from_keyboard(&mut self, node: u32) {
        self.ask_open(node);
        if self.confirm_open == Some(node) {
            self.answer = Some(true);
        }
    }

    /// The pointer asks for the menu of `node`, opened at `pos`. The keyboard
    /// is on none of its items until a key or the pointer puts it on one.
    pub fn open_menu(&mut self, node: u32, pos: egui::Pos2) {
        self.menu = Some(MenuState { node, pos });
        self.menu_on = None;
    }

    /// `⌃⏎` — the key macOS gives the right-click — asks for the menu of
    /// `node` from the keyboard: the keyboard rests on that cell, the menu's
    /// first item is the one lit, and the map keeps the focus, so that the
    /// arrows stay the menu's own.
    fn open_menu_by_keyboard(&mut self, ctx: &egui::Context, node: u32) {
        let where_ = self
            .cells
            .iter()
            .find(|c| c.node == Some(node))
            .map(|c| c.rect.center())
            .or_else(|| self.layout_rect.map(|r| r.center()));
        let Some(pos) = where_ else {
            return;
        };
        self.menu_on = menu_of(self, node).iter().position(|e| e.enabled);
        self.keyboard_to(node);
        self.menu = Some(MenuState { node, pos });
        if let Some(id) = self.map_id {
            ctx.memory_mut(|m| m.request_focus(id));
        }
    }

    /// `↑` and `↓` in the context menu: on to the next item that can be
    /// done, round the ends — from the one lit or, where none is, from the
    /// top for `↓` and from the bottom for `↑`.
    fn menu_step(&mut self, down: bool) {
        let Some(node) = self.menu.as_ref().map(|m| m.node) else {
            return;
        };
        let can: Vec<usize> = menu_of(self, node)
            .iter()
            .enumerate()
            .filter(|(_, e)| e.enabled)
            .map(|(i, _)| i)
            .collect();
        let Some(&last) = can.last() else {
            return;
        };
        let at = self
            .menu_on
            .and_then(|on| can.iter().position(|&i| i == on));
        let next = match at {
            None if down => can[0],
            None => last,
            Some(at) => can[(at + if down { 1 } else { can.len() - 1 }) % can.len()],
        };
        self.menu_on = Some(next);
    }

    /// `Enter` in the context menu: the item the keyboard is on, where there
    /// is one and it can be done.
    fn menu_choose(&mut self, ctx: &egui::Context) {
        let Some(menu) = self.menu.clone() else {
            return;
        };
        let Some(on) = self.menu_on else {
            return;
        };
        let Some(entry) = menu_of(self, menu.node).get(on).copied() else {
            return;
        };
        if !entry.enabled {
            return;
        }
        self.close_menu();
        self.pick(ctx, entry.pick, menu.node, true);
    }

    /// `⌘2` — the Finder's list view — shows what `node` holds in the Contents
    /// window, as the menu's item does.
    fn list_contents(&mut self, node: u32) {
        let n = &self.arena.nodes[node as usize];
        if n.is_dir && n.first_child.is_some() {
            self.list_view = Some(ListState::new(node));
        }
    }

    /// `⇧⌘R` shows `node` where it is in the Finder — as the menu's item does.
    /// A file of the demo disk is in no folder of this Mac.
    fn reveal_node(&mut self, node: u32) {
        if self.is_demo(node) {
            self.set_status(
                "A file of the demo disk — made up, so there is nothing to show in the Finder",
            );
            return;
        }
        let path = self.node_path(node);
        let is_dir = self.arena.nodes[node as usize].is_dir;
        self.reveal_path(&path, is_dir);
    }

    /// What the keys that act on a cell act on: the keyboard's cell and —
    /// only while the keyboard is not on the map — the cell under the
    /// pointer.
    fn key_target(&self) -> Option<u32> {
        // the lit row of the Contents window first, while the keyboard is on it
        self.list_view
            .as_ref()
            .filter(|l| l.keys == ListKeys::Rows)
            .and_then(|l| l.on.and_then(|i| l.shown().get(i).copied()))
            .filter(|&k| !self.arena.nodes[k as usize].dead)
            .or_else(|| self.keyboard_node())
            .or_else(|| {
                self.hovered
                    .and_then(|h| self.cells.get(h))
                    .and_then(|c| c.node)
            })
    }

    /// The keyboard's cell for the status bar: its name, its size and its
    /// share of the view.
    pub(super) fn keyboard_line(&self) -> Option<String> {
        let n = self.keyboard_node()?;
        let cell = self.cells.iter().rev().find(|c| c.node == Some(n))?;
        let node = &self.arena.nodes[n as usize];
        Some(format!(
            "{} · {} · {:.1}%",
            node.name,
            human_size(node.size),
            cell.frac * 100.0
        ))
    }

    /// The map comes first in the order Tab walks the window in, and last in
    /// the order Shift+Tab walks it: from nowhere, Tab brings the keyboard to
    /// the map, and the controls of the sidebar and the toolbar — in the
    /// order a screen reader reads them — come after it, each taking the
    /// keyboard with Tab and pressing with Enter or the space bar.
    fn offer_map(&self, ctx: &egui::Context) {
        gfx::stops_begin();
        if let Some(id) = self.map_id {
            ctx.memory_mut(|m| m.interested_in_focus(id, egui::LayerId::background()));
        }
    }

    /// Move the sidebar's edge `by` points — as far as it can be dragged.
    fn resize_sidebar(&self, ctx: &egui::Context, by: f32) {
        let Some(id) = self.sidebar_panel else {
            return;
        };
        let Some(state) = egui::PanelState::load(ctx, id) else {
            return;
        };
        let width = (state.size().x + by).clamp(SIDEBAR_MIN, SIDEBAR_MAX);
        let mut rect = state.outer_rect;
        rect.max.x = rect.min.x + width;
        ctx.data_mut(|d| {
            d.insert_persisted(id, egui::PanelState { outer_rect: rect });
        });
        ctx.request_repaint();
    }

    /// Hide the sidebar, or show it again: `⌃⌘S`, and the View menu.
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_hidden = !self.sidebar_hidden;
    }

    /// Read the location on screen in again — or, from the overview, the
    /// first one: `⌘R`, and the File menu.
    pub fn rescan_shown(&mut self) {
        let rid = self
            .current
            .and_then(|cur| self.root_of_node(cur).map(|r| r.rid))
            .or_else(|| self.roots.first().map(|r| r.rid));
        if let Some(rid) = rid {
            self.rescan_root(rid);
        }
    }

    /// Do what an item of the menu bar asks for: what the key it carries
    /// would have done, had the menu not taken it from the window.
    fn menu_action(&mut self, ctx: &egui::Context, action: crate::menu::Action) {
        use crate::menu::Action;
        use egui::{Key, Modifiers, ViewportCommand};
        match action {
            Action::About => crate::menu::show_about(),
            Action::Rescan => self.rescan_shown(),
            Action::StopScan => {
                self.stop_scans(|_| true);
            }
            Action::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
            Action::Fullscreen => {
                let on = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!on));
            }
            // the field that has the keyboard does the editing: the
            // toolkit's own requests for the clipboard, keys for the rest
            Action::Cut => ctx.send_viewport_cmd(ViewportCommand::RequestCut),
            Action::Copy => ctx.send_viewport_cmd(ViewportCommand::RequestCopy),
            Action::Paste => ctx.send_viewport_cmd(ViewportCommand::RequestPaste),
            Action::Undo => key(ctx, Key::Z, Modifiers::COMMAND),
            Action::Redo => key(ctx, Key::Z, Modifiers::COMMAND | Modifiers::SHIFT),
            Action::SelectAll => key(ctx, Key::A, Modifiers::COMMAND),
            Action::ShowFiles => self.show_files = !self.show_files,
            Action::ShowFree => self.show_free = !self.show_free,
            Action::Sidebar => self.toggle_sidebar(),
            Action::Appearance(mode) => self.theme = mode,
            Action::Theme(style) => self.style = style,
            Action::Merge(k) => self.tiny_px = crate::menu::MERGE[k],
            Action::Documentation => crate::menu::documentation(),
            Action::Ask => crate::menu::ask(),
            Action::Report => crate::menu::report(),
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let view = match self.current {
            Some(c) => self.node_name(c),
            None if self.roots.is_empty() => NAME.to_owned(),
            None => "Overview".to_owned(),
        };
        let title = format!("{view} — {NAME}");
        if title != self.title {
            self.title = title.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        }
    }

    fn tick_notices(&mut self) {
        let now = Instant::now();
        let old = |t: &Instant| now.duration_since(*t).as_secs() > NOTICE_SECS;
        if self.status.as_ref().is_some_and(|(_, t)| old(t)) {
            self.status = None;
        }
        if self.error.as_ref().is_some_and(|(_, t)| old(t)) {
            self.error = None;
        }
    }

    /// How much the scans have read between them. What the number is does
    /// not matter, only whether it moves.
    fn scan_progress(&self) -> u64 {
        self.scanners
            .values()
            .map(scan::ScannerHandle::progress)
            .sum()
    }

    /// Keep an eye on the scans. One that goes on reading nothing is left
    /// alone where somebody is at the window: it may be held by macOS until
    /// that somebody answers its question about access — which is how the
    /// first scan of Documents, of the Desktop or of a disk on the network
    /// begins — and it goes on by itself the moment they do. The status bar
    /// says what it is waiting for, with a Stop. Where nobody is
    /// (`unattended`), it is stopped after `STALL_SECS`, so that a check, a
    /// bench or a scene cannot hang on a disk.
    ///
    /// What counts as reading is the scans' own word (`scan::Pulse`), not
    /// the tree's growth: a folder is sent as it is read, but a scan can be
    /// alive with nothing new reaching the tree.
    fn watchdog(&mut self) {
        if !self.any_scanning() {
            self.stall = None;
            return;
        }
        let progress = self.scan_progress();
        let version = self.tree_version;
        let stalled_for = self
            .stall
            .filter(|s| s.progress == progress && s.version == version)
            .map(|s| s.since.elapsed());
        match stalled_for {
            Some(waited) if self.unattended && waited > Duration::from_secs(STALL_SECS) => {
                let stopped = self.stop_scans(|_| true);
                self.show_error(format!(
                    "The scan of {} read nothing for {STALL_SECS} s and was stopped.",
                    self.place_names(&stopped)
                ));
            }
            Some(_) => {}
            None => {
                self.stall = Some(Stall {
                    since: Instant::now(),
                    progress,
                    version,
                })
            }
        }
    }

    /// How long the scans have read nothing — once it is long enough to
    /// say so in the status bar.
    fn scan_wait(&self) -> Option<Duration> {
        let stall = self.stall?;
        // only a stall that is still the case — the frame's own look at it,
        // for the watchdog runs after the frame is drawn
        if stall.progress != self.scan_progress() || stall.version != self.tree_version {
            return None;
        }
        let waited = stall.since.elapsed();
        (waited >= self.wait_show).then_some(waited)
    }

    /// What the scans are reading now, for the status bar — `waiting_on`
    /// says it.
    fn scan_waiting_on(&self) -> Option<String> {
        let busy: Vec<PathBuf> = self.scanners.values().flat_map(|h| h.busy()).collect();
        waiting_on(&busy)
    }

    /// Stop the scans that `pick` chooses, before they are done. What was
    /// read stays, as part of the place, and the status bar offers to read
    /// it again. Returns the locations that were stopped.
    pub fn stop_scans(&mut self, pick: impl Fn(&Root) -> bool) -> Vec<u64> {
        let ids: Vec<u64> = self
            .roots
            .iter()
            .filter(|r| matches!(r.status, RootStatus::Scanning) && pick(r))
            .map(|r| r.scan_id)
            .collect();
        for id in &ids {
            if let Some(h) = self.scanners.remove(id) {
                h.cancel();
            }
            self.scan_to_root.remove(id);
        }
        let mut stopped = Vec::new();
        for r in &mut self.roots {
            if ids.contains(&r.scan_id) && matches!(r.status, RootStatus::Scanning) {
                r.status = RootStatus::Cancelled;
                stopped.push(r.rid);
            }
        }
        // with no scan running, no batch held back can be applied any more
        if self.scan_to_root.is_empty() {
            self.feed.finish_waiting();
        }
        self.stall = None;
        stopped
    }

    /// What to say of the view when it holds nothing and "empty" would be
    /// wrong: a place still being read — or waiting to be — one whose scan
    /// was stopped before anything of it came, or one that could not be
    /// read at all. `None` when the folder on screen is simply empty.
    pub fn nothing_here(&self) -> Option<&'static str> {
        let c = self.current?;
        if self.arena.nodes[c as usize].first_child.is_some() {
            return None;
        }
        let r = self.roots.iter().find(|r| r.node == c)?;
        match &r.status {
            RootStatus::Scanning => Some("Reading this folder…"),
            RootStatus::Cancelled => Some(
                "The scan was stopped before anything of this folder was read — Rescan is in the status bar.",
            ),
            RootStatus::Done { errors, .. } if *errors > 0 => Some(
                "This folder could not be read — see Privacy & Security in System Settings, then rescan (⌘R).",
            ),
            RootStatus::Done { .. } => None,
        }
    }

    /// What a search has to go on where that is not the whole of every
    /// place: a scan still reading, or one that was stopped.
    pub fn search_scope(&self) -> Option<SearchScope> {
        if self.any_scanning() {
            Some(SearchScope::Reading)
        } else {
            self.stopped().next().map(|_| SearchScope::Stopped)
        }
    }

    /// The locations whose scan was stopped before it was done.
    pub fn stopped(&self) -> impl Iterator<Item = &Root> {
        self.roots
            .iter()
            .filter(|r| matches!(r.status, RootStatus::Cancelled))
    }

    /// Read every stopped location again — what the status bar's Rescan does.
    pub fn rescan_stopped(&mut self) {
        let rids: Vec<u64> = self.stopped().map(|r| r.rid).collect();
        for rid in rids {
            self.rescan_root(rid);
        }
    }

    /// The names of the locations `rids`, as one says them in a sentence.
    fn place_names(&self, rids: &[u64]) -> String {
        let names: Vec<String> = rids
            .iter()
            .filter_map(|rid| self.roots.iter().find(|r| r.rid == *rid))
            .map(|r| shorten(&r.display_name(), 40))
            .collect();
        match names.len() {
            0 => "the location".to_owned(),
            1 => names[0].clone(),
            n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
        }
    }
    /// The strip under the content area: what is being scanned or what is
    /// shown, and on the right how much of it there is — with, while a scan
    /// runs, the way to stop it, and after one was stopped, the way to read
    /// the place again. Small text, as the Finder's status bar is.
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette_for(ui.visuals().dark_mode);
        let small = theme::size::SMALL;
        let mut stop = false;
        let mut again = false;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let scanning: Vec<(u64, u64, f64, Option<Volume>, bool)> = self
                .scanning_roots()
                .map(|r| {
                    let n = &self.arena.nodes[r.node as usize];
                    (
                        n.size,
                        n.files,
                        r.start.elapsed().as_secs_f64(),
                        r.volume,
                        r.volume_root,
                    )
                })
                .collect();
            // the locations whose scan was stopped, and how much of each was read
            let stopped: Vec<(String, u64)> = self
                .stopped()
                .map(|r| (r.display_name(), self.arena.nodes[r.node as usize].files))
                .collect();
            self.stopped_shown = None;
            // what is said in whole where the line is cut off
            let mut whole: Option<String> = None;
            let text = if !scanning.is_empty() {
                let bytes: u64 = scanning.iter().map(|s| s.0).sum();
                let files: u64 = scanning.iter().map(|s| s.1).sum();
                let secs = scanning
                    .iter()
                    .map(|s| s.2)
                    .fold(f64::MAX, f64::min)
                    .max(0.001);
                let mut text = format!(
                    "Scanning {} · {} so far · {} files · {}/s",
                    if scanning.len() == 1 {
                        "1 location".to_owned()
                    } else {
                        format!("{} locations", scanning.len())
                    },
                    human_size(bytes),
                    human_count(files),
                    human_count((files as f64 / secs) as u64)
                );
                // a whole-volume scan can be estimated against the used space
                if let Some((bytes, _, _, Some(vol), _)) =
                    scanning.iter().find(|s| s.4 && s.3.is_some())
                {
                    let used = vol.total.saturating_sub(vol.free);
                    if used > 0 {
                        text.push_str(&format!(
                            " · ≈{:.0}% of used space",
                            (*bytes as f64 / used as f64 * 100.0).min(999.0)
                        ));
                    }
                }
                // reading nothing for a while: say what it is waiting for.
                // It is not stopped — it may be waiting for macOS, and for
                // whoever is at the window to answer it
                if let Some(waited) = self.scan_wait() {
                    let place = self
                        .scan_waiting_on()
                        .unwrap_or_else(|| "the disk".to_owned());
                    text = format!("Waiting for {place} to answer · {} s", waited.as_secs());
                    let reason = waited >= self.wait_hint;
                    if reason {
                        text.push_str(
                            " — if macOS is asking whether snout may read your files, answer it and the scan goes on",
                        );
                    }
                    whole = Some(text.clone());
                    // said aloud to a screen reader: the line once, and once
                    // more when the reason comes with it
                    let stage = u8::from(reason) + 1;
                    if self.wait_said < stage {
                        self.wait_said = stage;
                        self.said = Some(text.clone());
                    }
                } else {
                    self.wait_said = 0;
                }
                ui.add(egui::Spinner::new().size(11.0).color(p.text_weak));
                Some(text)
            } else if let Some((s, _)) = &self.status {
                Some(s.clone())
            } else if let Some(line) = self.keyboard_line() {
                // where the keyboard rests on the map — said as it moves to
                // another cell
                if self.keyboard_said.as_deref() != Some(line.as_str()) {
                    self.keyboard_said = Some(line.clone());
                    self.said = Some(line.clone());
                }
                Some(line)
            } else if !self.roots.is_empty() {
                None
            } else {
                Some("Drop a folder anywhere to scan it".to_owned())
            };
            self.status_shown = text.clone();
            let mut line_at = ui.max_rect();
            if let Some(text) = text {
                let tip = whole.unwrap_or_else(|| {
                    "Nothing is ever written to disk: no logs, no history, no settings"
                        .to_owned()
                });
                let line = ui.add(
                    egui::Label::new(
                        egui::RichText::new(text)
                            .size(small)
                            .family(num())
                            .color(p.text_weak),
                    )
                    .truncate(),
                )
                .on_hover_text(tip);
                line_at = line.rect;
            }
            // a place that says aloud what the status line comes to, each new
            // thing once: a progress figure changes every frame and is not news
            crate::a11y::said(
                ui.ctx(),
                line_at,
                egui::Role::Status,
                egui::accesskit::Live::Polite,
                self.said.as_deref(),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !scanning.is_empty() {
                    let b = gfx::small_button(ui, "Stop", gfx::Button::Regular);
                    hit("scan-stop", b.rect);
                    stop = b
                        .on_hover_text("Stop the scan — what was read so far stays")
                        .clicked();
                } else if !stopped.is_empty() {
                    let b = gfx::small_button(ui, "Rescan", gfx::Button::Regular);
                    hit("scan-rescan", b.rect);
                    again = b
                        .on_hover_text("Read the place again — ⌘R does the same")
                        .clicked();
                    let line = match stopped.as_slice() {
                        [(name, files)] => format!(
                            "Scan of {name} stopped · {} files read",
                            human_count(*files)
                        ),
                        _ => format!("Scan of {} locations stopped", stopped.len()),
                    };
                    self.stopped_shown = Some(line.clone());
                    // said once, the first frame it is there
                    if self.stopped_said.as_deref() != Some(line.as_str()) {
                        self.stopped_said = Some(line.clone());
                        self.said = Some(line.clone());
                    }
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(line)
                                .size(small)
                                .family(num())
                                .color(p.warning),
                        )
                        .truncate(),
                    )
                    .on_hover_text(
                        "Stopped before it was done: the map shows only part of it. Rescan reads the rest.",
                    );
                }
                let panics = LAST_PANIC.lock().map(|p| p.count).unwrap_or(0);
                if panics > self.last_panic_count {
                    self.last_panic_count = panics;
                    self.show_error("An internal error occurred — details are in the status bar");
                }
                if panics > 0 {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!("{panics} internal error(s)"))
                                .size(small)
                                .color(p.danger),
                        )
                        .truncate(),
                    )
                    .on_hover_text(
                        LAST_PANIC
                            .lock()
                            .map(|p| {
                                let mut text = p.first.join("\n");
                                if p.count > p.first.len() {
                                    text.push_str(&format!("\n… {} more", p.count - p.first.len()));
                                }
                                text
                            })
                            .unwrap_or_default(),
                    );
                }
                let dropped = self.feed.dropped();
                if dropped > 0 {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!("{} orphaned", human_count(dropped)))
                                .size(small)
                                .color(p.warning),
                        )
                        .truncate(),
                    )
                    .on_hover_text("Entries whose parent folder vanished before they were read");
                }
                let nodes = self.arena.nodes.len() as u64;
                if nodes > 0 {
                    let mb = nodes as usize * std::mem::size_of::<scan::Node>() / 1024 / 1024;
                    let files: u64 = self
                        .roots
                        .iter()
                        .map(|r| self.arena.nodes[r.node as usize].files)
                        .sum();
                    let dirs: u64 = self
                        .roots
                        .iter()
                        .map(|r| u64::from(self.arena.nodes[r.node as usize].dirs))
                        .sum();
                    let total: u64 = self
                        .roots
                        .iter()
                        .map(|r| self.arena.nodes[r.node as usize].size)
                        .sum();
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "{} · {} files · {} folders",
                                human_size(total),
                                human_count(files),
                                human_count(dirs)
                            ))
                            .size(small)
                            .family(num())
                            .color(p.text_weak),
                        )
                        .truncate(),
                    )
                    .on_hover_text(format!(
                        "{} tree entries in memory (~{} MB)",
                        human_count(nodes),
                        mb.max(1)
                    ));
                }
            });
        });
        if stop {
            self.stop_scans(|_| true);
        }
        if again {
            self.rescan_stopped();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matcher_is_case_insensitive_for_ascii_and_unicode() {
        assert!(Matcher::new("PDF").is_match("Annual Report.pdf"));
        assert!(Matcher::new("report").is_match("REPORT.Q4"));
        assert!(!Matcher::new("reportx").is_match("REPORT.Q4"));
        assert!(Matcher::new("ÉTÉ").is_match("L'été 2024.txt"));
        assert!(Matcher::new(" été").is_match("L'ÉTÉ 2024.txt"));
        // names are matched as substrings, never as whole words
        assert!(Matcher::new("ort").is_match("short.txt"));
        // caseless scripts take the exact-bytes fast path
        assert!(matches!(Matcher::new("报告"), Matcher::Aho(_)));
        assert!(Matcher::new("报告").is_match("年度报告.final.pdf"));
        assert!(!Matcher::new("报告").is_match("report.pdf"));
    }

    #[test]
    fn a_path_is_shown_from_the_home_folder_only_when_it_is_under_it() {
        let home = Some(Path::new("/home/sam"));
        assert_eq!(shown_path_from(home, Path::new("/home/sam"), 64), "~");
        assert_eq!(
            shown_path_from(home, Path::new("/home/sam/Documents"), 64),
            "~/Documents"
        );
        // a folder whose name merely begins like the home's is not under it
        assert_eq!(
            shown_path_from(home, Path::new("/home/samantha"), 64),
            "/home/samantha"
        );
        assert_eq!(
            shown_path_from(None, Path::new("/home/sam"), 64),
            "/home/sam"
        );
        assert_eq!(
            shown_path_from(Some(Path::new("")), Path::new("/home/sam"), 64),
            "/home/sam"
        );
        // and a long one is cut, with an ellipsis
        assert_eq!(
            shown_path_from(home, Path::new("/home/sam/Documents/Long Folder Name"), 20),
            "~/Documents/Long Fo…"
        );
    }

    #[test]
    fn a_waiting_scan_is_said_to_wait_for_the_folders_it_is_in() {
        // a home folder, as the window shows one
        let x = Path::new("/Users").join("x");
        let home = Some(x.as_path());
        let said = |paths: &[&str]| {
            let busy: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
            waiting_on_from(home, &busy)
        };
        assert_eq!(said(&[]), None);
        assert_eq!(said(&["/Users/x/Documents"]), Some("~/Documents".into()));
        // a scan of the home folder: all three at once, in whatever order
        assert_eq!(
            said(&[
                "/Users/x/Downloads",
                "/Users/x/Desktop",
                "/Users/x/Documents"
            ]),
            Some("~/Desktop and 2 other folders".into())
        );
        // the first of them by name, whichever came first
        assert_eq!(
            said(&["/Volumes/This", "/Volumes/That"]),
            Some("/Volumes/That and 1 other folder".into())
        );
        // read by two scans, a folder is one; under another of them, it says
        // nothing that one did not
        assert_eq!(
            said(&["/Volumes/Disk/a", "/Volumes/Disk/a"]),
            Some("/Volumes/Disk/a".into())
        );
        assert_eq!(
            said(&["/Volumes/Disk/a/b", "/Volumes/Disk"]),
            Some("/Volumes/Disk".into())
        );
    }

    #[test]
    fn zoom_eases_out_and_finishes() {
        let z = Zoom {
            old_cells: vec![],
            from: egui::Rect::NOTHING,
            to: None,
            prev_view: None,
            entering: true,
            start: Instant::now(),
        };
        let t0 = z.t();
        assert!((0.0..=0.2).contains(&t0), "{t0}");
        std::thread::sleep(Zoom::DURATION + Duration::from_millis(20));
        assert!(z.done());
        assert_eq!(z.t(), 1.0);
    }

    /// An app on the demo disk, off screen, with the tree a screen reader is
    /// given — so that a test can say which control has the keyboard by its
    /// name.
    pub(crate) struct Desk {
        ctx: egui::Context,
        app: App,
        tree: Option<crate::a11y::Tree>,
        start: Instant,
    }

    impl Desk {
        pub(crate) fn new() -> Self {
            // nothing a key does reaches past a check: no panel, no app
            let _ = selftest::Selftest::new(false, None);
            let ctx = egui::Context::default();
            crate::fonts::system_fonts(&ctx);
            ctx.enable_accesskit();
            let app = App::new(
                &ctx,
                &Options {
                    initial: Vec::new(),
                    theme: ThemeMode::Dark,
                    style: Style::System,
                    window: None,
                    selftest: false,
                    demo: true,
                },
            );
            let mut desk = Self {
                ctx,
                app,
                tree: None,
                start: Instant::now(),
            };
            // until the demo disk is read
            for _ in 0..1200 {
                desk.frame(vec![]);
                if !desk.app.any_scanning() && !desk.app.roots.is_empty() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            desk.settle();
            desk
        }

        /// One frame, with `events` coming into it.
        pub(crate) fn frame(&mut self, events: Vec<egui::Event>) {
            // a panic in another test, running at the same time, is not this
            // app's: no notice of it comes up here, between the controls
            self.app.last_panic_count = usize::MAX;
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1320.0, 860.0),
                )),
                time: Some(self.start.elapsed().as_secs_f64()),
                predicted_dt: 1.0 / 120.0,
                events,
                focused: true,
                system_theme: Some(egui::Theme::Dark),
                ..Default::default()
            };
            let mut out = self.ctx.run_ui(raw, |ui| {
                self.app.logic(ui.ctx());
                self.app.ui(ui);
            });
            // the frame's textures are the renderer's to take, and there is none here
            out.textures_delta.clear();
            self.tree = out
                .platform_output
                .accesskit_update
                .as_ref()
                .map(crate::a11y::Tree::of);
        }

        /// A key pressed and released, a frame apart — with the modifiers as
        /// the window's toolkit gives them: said on their own first, and
        /// taken back with the key.
        pub(crate) fn key(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
            let event = |pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            };
            self.frame(vec![egui::Event::ModifiersChanged(modifiers), event(true)]);
            self.frame(vec![
                event(false),
                egui::Event::ModifiersChanged(egui::Modifiers::NONE),
            ]);
            self.settle();
        }

        /// How wide the sidebar is.
        fn sidebar_width(&self) -> Option<f32> {
            let id = self.app.sidebar_panel?;
            let state = egui::PanelState::load(&self.ctx, id)?;
            Some(state.size().x)
        }

        /// A few frames more, for what a key did to settle.
        pub(crate) fn settle(&mut self) {
            for _ in 0..4 {
                self.frame(vec![]);
            }
        }

        /// What has the keyboard, by the name a screen reader is given —
        /// `None` when nothing has it.
        pub(crate) fn focused(&self) -> Option<String> {
            let id = self.ctx.memory(|m| m.focused())?;
            let node = self.tree.as_ref()?.get(id)?;
            crate::a11y::Tree::name(node).map(str::to_owned)
        }

        /// Tab until the keyboard is on the control whose name begins with
        /// `name` — what has the keyboard in the end, or `None` if it never
        /// comes.
        fn tab_to(&mut self, name: &str) -> Option<String> {
            for _ in 0..40 {
                if let Some(at) = self.focused().filter(|n| n.starts_with(name)) {
                    return Some(at);
                }
                self.key(egui::Key::Tab, egui::Modifiers::NONE);
            }
            self.focused().filter(|n| n.starts_with(name))
        }

        fn tab(&mut self, shift: bool) {
            self.key(
                egui::Key::Tab,
                if shift {
                    egui::Modifiers::SHIFT
                } else {
                    egui::Modifiers::NONE
                },
            );
        }

        /// Whether the keyboard is on the control whose name begins with `name`.
        fn on(&self, name: &str) -> bool {
            self.focused().is_some_and(|n| n.starts_with(name))
        }
    }

    /// The stops Tab comes to after the map, in order — by the first words of
    /// what each is called: the sidebar from the top, then the toolbar from
    /// the left, then the legend. The order a screen reader reads in.
    fn stops(desk: &Desk) -> Vec<String> {
        let app = &desk.app;
        let place = app.roots[0].display_name();
        let mut want: Vec<String> = [
            "Folder to scan",
            "Choose a Folder…",
            "Scan",
            "Home",
            "Downloads",
            "Documents",
            "Applications",
            "Entire Disk",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        want.push(format!("{place}, "));
        want.push(format!("Rescan {place}"));
        want.push(format!("Remove {place} from the window"));
        want.push(format!("{}, ", app.top_files[0].name));
        want.push("Resize panel".to_owned());
        want.push(if app.sidebar_hidden {
            "Show Sidebar".to_owned()
        } else {
            "Hide Sidebar".to_owned()
        });
        // the history is one segmented control: one stop, on the first of it
        // that can be used
        if app.can_back() {
            want.push("Back".to_owned());
        } else if app.can_forward() {
            want.push("Forward".to_owned());
        } else if app.current.is_some() {
            want.push("Up One Level".to_owned());
        }
        if app.current.is_some() {
            if app.roots.len() > 1 {
                want.push("Overview".to_owned());
            }
            want.extend(app.breadcrumb().into_iter().map(|(_, name)| name));
        }
        want.push("Search".to_owned());
        want.push("More Options".to_owned());
        // the legend: the kind there is most of comes first
        let first = crate::kind::ALL
            .iter()
            .max_by_key(|k| app.kind_bytes[k.index()])
            .map_or(String::new(), |k| k.label().to_owned());
        want.push(format!("{first}, "));
        want
    }

    #[test]
    fn tab_walks_from_the_map_through_the_sidebar_the_toolbar_and_the_legend_and_back() {
        let mut desk = Desk::new();
        let want = stops(&desk);
        assert_eq!(desk.focused(), None, "nothing has the keyboard at first");
        desk.tab(false);
        assert!(
            desk.on("Map of ") && desk.app.keyboard.is_some(),
            "from nowhere, Tab brings the keyboard to the map: {:?}",
            desk.focused()
        );
        for name in &want {
            desk.tab(false);
            let at = desk.focused().unwrap_or_default();
            assert!(
                at.starts_with(name.as_str()),
                "Tab came to {at:?}, not to {name:?}"
            );
            assert!(desk.app.keyboard.is_none(), "and off the map");
        }
        desk.tab(false);
        assert!(
            desk.on("Map of ") && desk.app.keyboard.is_some(),
            "round again to the map: {:?}",
            desk.focused()
        );
    }

    #[test]
    fn shift_tab_walks_back_the_same_way() {
        let mut desk = Desk::new();
        let mut want = stops(&desk);
        want.reverse();
        desk.tab(true);
        assert!(
            desk.on("Map of "),
            "from nowhere, Shift+Tab brings the keyboard to the map too"
        );
        for name in &want {
            desk.tab(true);
            let at = desk.focused().unwrap_or_default();
            assert!(
                at.starts_with(name.as_str()),
                "Shift+Tab came to {at:?}, not back to {name:?}"
            );
        }
        desk.tab(true);
        assert!(
            desk.on("Map of "),
            "and back round to the map: {:?}",
            desk.focused()
        );
    }

    #[test]
    fn a_control_with_the_keyboard_is_pressed_with_enter_or_the_space_bar() {
        let mut desk = Desk::new();
        // the sidebar's toggle, with the space bar
        assert!(
            desk.tab_to("Hide Sidebar").is_some(),
            "{:?}",
            desk.focused()
        );
        desk.key(egui::Key::Space, egui::Modifiers::NONE);
        assert!(desk.app.sidebar_hidden, "the space bar hides the sidebar");
        assert!(
            desk.on("Show Sidebar"),
            "and the keyboard is still on the toggle, now the other way: {:?}",
            desk.focused()
        );
        // and Enter, the other way
        desk.key(egui::Key::Enter, egui::Modifiers::NONE);
        assert!(
            !desk.app.sidebar_hidden,
            "Enter shows it again — the keyboard is on {:?}",
            desk.focused()
        );
        // the history is a segmented control: one stop, and → goes along it
        assert!(desk.tab_to("Back").is_some(), "{:?}", desk.focused());
        desk.key(egui::Key::ArrowRight, egui::Modifiers::NONE);
        assert!(desk.on("Up One Level"), "→ came to {:?}", desk.focused());
        desk.key(egui::Key::ArrowLeft, egui::Modifiers::NONE);
        assert!(desk.on("Back"), "and ← back to {:?}", desk.focused());
        // a kind in the legend: every file of that kind is highlighted
        let first = crate::kind::ALL
            .iter()
            .max_by_key(|k| desk.app.kind_bytes[k.index()])
            .copied()
            .expect("a kind of file");
        assert!(
            desk.tab_to(&format!("{}, ", first.label()))
                .is_some_and(|_| desk.app.highlight_kind.is_none()),
            "nothing is highlighted before: {:?}",
            desk.focused()
        );
        desk.key(egui::Key::Enter, egui::Modifiers::NONE);
        assert_eq!(
            desk.app.highlight_kind,
            Some(first),
            "Enter highlights the kind"
        );
        desk.key(egui::Key::Enter, egui::Modifiers::NONE);
        assert_eq!(desk.app.highlight_kind, None, "and Enter again lets it be");
        // the row of the largest file: Enter shows where it is on the map
        let (top, name) = (
            desk.app.top_files[0].node,
            desk.app.top_files[0].name.clone(),
        );
        let parent = desk.app.arena.nodes[top as usize].parent.get();
        assert!(
            desk.tab_to(&format!("{name}, ")).is_some(),
            "{:?}",
            desk.focused()
        );
        desk.key(egui::Key::Enter, egui::Modifiers::NONE);
        assert_eq!(
            (desk.app.focus_node, desk.app.current),
            (Some(top), parent),
            "Enter on the row is a click on it"
        );
    }

    #[test]
    fn the_arrows_walk_a_list_the_keyboard_is_in_and_go_to_the_control_beside() {
        let mut desk = Desk::new();
        // the largest files are one stop: ↓ and ↑ go through them
        let (first, second) = (
            desk.app.top_files[0].name.clone(),
            desk.app.top_files[1].name.clone(),
        );
        assert!(
            desk.tab_to(&format!("{first}, ")).is_some(),
            "{:?}",
            desk.focused()
        );
        desk.key(egui::Key::ArrowDown, egui::Modifiers::NONE);
        assert!(
            desk.on(&format!("{second}, ")),
            "↓ came to {:?}",
            desk.focused()
        );
        desk.key(egui::Key::ArrowUp, egui::Modifiers::NONE);
        assert!(
            desk.on(&format!("{first}, ")),
            "and ↑ back to {:?}",
            desk.focused()
        );
        // the legend is one stop too: → goes along it
        let kinds = crate::kind::ALL;
        let mut by_size: Vec<crate::kind::Kind> = kinds.to_vec();
        by_size.sort_by_key(|k| std::cmp::Reverse(desk.app.kind_bytes[k.index()]));
        assert!(desk.tab_to(&format!("{}, ", by_size[0].label())).is_some());
        desk.key(egui::Key::ArrowRight, egui::Modifiers::NONE);
        assert!(
            desk.on(&format!("{}, ", by_size[1].label())),
            "→ came to {:?}",
            desk.focused()
        );
        // a favourite is a button of its own, not a list: the arrow stays off
        assert!(desk.tab_to("Home").is_some(), "{:?}", desk.focused());
        desk.key(egui::Key::ArrowDown, egui::Modifiers::NONE);
        assert!(
            desk.on("Home"),
            "↓ came to {:?}: an arrow is no way on from a button",
            desk.focused()
        );
        desk.key(egui::Key::ArrowRight, egui::Modifiers::NONE);
        assert!(desk.on("Home"), "→ came to {:?}", desk.focused());
    }

    #[test]
    fn the_arrows_move_the_sidebar_s_edge_while_the_keyboard_is_on_its_splitter() {
        let mut desk = Desk::new();
        let first = desk.sidebar_width().expect("the sidebar is shown");
        assert_eq!(
            first,
            crate::app::SIDEBAR_WIDTH,
            "as wide as it is until it is moved"
        );
        assert!(
            desk.tab_to("Resize panel").is_some(),
            "{:?}",
            desk.focused()
        );
        desk.key(egui::Key::ArrowRight, egui::Modifiers::NONE);
        assert_eq!(
            desk.sidebar_width(),
            Some(first + 8.0),
            "→ moves the edge a little"
        );
        assert!(
            desk.on("Resize panel"),
            "and the keyboard stays on it: {:?}",
            desk.focused()
        );
        desk.key(egui::Key::ArrowRight, egui::Modifiers::SHIFT);
        assert_eq!(desk.sidebar_width(), Some(first + 40.0), "⇧→ a lot");
        // and no further than the edge can be dragged
        for _ in 0..20 {
            desk.key(egui::Key::ArrowRight, egui::Modifiers::SHIFT);
        }
        assert_eq!(desk.sidebar_width(), Some(crate::app::SIDEBAR_MAX));
        desk.key(egui::Key::ArrowLeft, egui::Modifiers::NONE);
        assert_eq!(
            desk.sidebar_width(),
            Some(crate::app::SIDEBAR_MAX - 8.0),
            "← moves it back"
        );
    }

    #[test]
    fn the_keyboard_stays_on_its_control_while_a_notice_comes_up_above_it() {
        let mut desk = Desk::new();
        assert!(desk.tab_to("Downloads").is_some(), "{:?}", desk.focused());
        desk.app.show_error("A notice, come up in the sidebar");
        desk.settle();
        assert!(
            desk.tree
                .as_ref()
                .is_some_and(|tree| tree.has(egui::Role::Button, "Dismiss")),
            "the notice is up, with its button"
        );
        assert!(
            desk.on("Downloads"),
            "the keyboard is where it was: {:?}",
            desk.focused()
        );
        // and Tab goes on from there, past the map's having moved over
        desk.tab(false);
        assert!(desk.on("Documents"), "Tab came to {:?}", desk.focused());
    }

    #[test]
    fn the_ring_is_on_the_control_that_has_the_keyboard_and_leaves_with_it() {
        let mut desk = Desk::new();
        assert_eq!(hotspot("focus-ring", 0), None, "nothing has the keyboard");
        assert!(desk.tab_to("Home").is_some(), "{:?}", desk.focused());
        // round the control, exactly
        let id = desk
            .ctx
            .memory(|m| m.focused())
            .expect("a control has the keyboard");
        let at = desk
            .tree
            .as_ref()
            .and_then(|tree| {
                tree.walk()
                    .into_iter()
                    .find(|(_, at, _)| *at == id.accesskit_id())
            })
            .and_then(|(_, _, node)| node.bounds())
            .map(|b| {
                egui::Rect::from_min_max(
                    egui::pos2(b.x0 as f32, b.y0 as f32),
                    egui::pos2(b.x1 as f32, b.y1 as f32),
                )
            });
        assert_eq!(
            hotspot("focus-ring", 0),
            at,
            "the ring is where the control is"
        );
        assert_eq!(hotspot("focus-ring", 1), None, "and there is one ring");
        // a field shows the keyboard its own way: no ring round it
        assert!(desk.tab_to("Folder to scan").is_some());
        assert_eq!(hotspot("focus-ring", 0), None, "no ring round a field");
        // Esc leaves a control, the ring goes with the keyboard, and the view stays
        assert!(desk.tab_to("Back").is_some(), "{:?}", desk.focused());
        let view = desk.app.current;
        desk.key(egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(desk.focused(), None, "Esc leaves the control");
        assert_eq!(hotspot("focus-ring", 0), None, "and the ring is gone");
        assert_eq!(desk.app.current, view, "and the view did not move");
        // Tab from nowhere brings the keyboard to the map, as before
        desk.tab(false);
        assert!(
            desk.on("Map of ") && desk.app.keyboard.is_some(),
            "{:?}",
            desk.focused()
        );
    }

    #[test]
    fn a_menu_keeps_the_keyboard_where_it_was() {
        let mut desk = Desk::new();
        assert!(
            desk.tab_to("More Options").is_some(),
            "{:?}",
            desk.focused()
        );
        desk.key(egui::Key::Enter, egui::Modifiers::NONE);
        assert!(desk.app.view_menu.is_some(), "Enter opens the menu");
        desk.tab(false);
        desk.tab(true);
        desk.key(egui::Key::ArrowDown, egui::Modifiers::NONE);
        assert!(
            desk.on("More Options") && desk.app.view_menu.is_some(),
            "the keys are the menu's own: {:?}",
            desk.focused()
        );
        desk.key(egui::Key::Escape, egui::Modifiers::NONE);
        assert!(desk.app.view_menu.is_none(), "Esc closes the menu");
        assert!(
            desk.on("More Options"),
            "the keyboard is where it was: {:?}",
            desk.focused()
        );
    }

    #[test]
    fn tab_goes_from_the_search_field_into_what_it_found() {
        let mut desk = Desk::new();
        let q = desk.app.top_files[0]
            .name
            .chars()
            .find(char::is_ascii_alphanumeric)
            .map(|c| c.to_string())
            .expect("a letter of a file's name");
        desk.app.search_query = q;
        // as typing leaves it: searched for, after the pause the field keeps
        for _ in 0..200 {
            desk.frame(vec![]);
            if desk.app.search_query == desk.app.search_applied {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(desk.app.search_total > 0, "the query has hits");
        desk.app.focus_search = true;
        desk.settle();
        assert!(
            desk.on("Search"),
            "⌘F brings the keyboard to the field: {:?}",
            desk.focused()
        );
        let (one, two) = (
            desk.app.search_results[0].name.clone(),
            desk.app.search_results[1].name.clone(),
        );
        desk.tab(false);
        assert!(
            desk.on("Clear Search"),
            "Tab goes to the field's clear button: {:?}",
            desk.focused()
        );
        desk.tab(false);
        assert!(
            desk.on(&format!("{one}, ")),
            "and then into the hits: {:?}",
            desk.focused()
        );
        desk.key(egui::Key::ArrowDown, egui::Modifiers::NONE);
        assert!(
            desk.on(&format!("{two}, ")),
            "↓ came to {:?}",
            desk.focused()
        );
        desk.tab(false);
        assert!(
            desk.on("More Options"),
            "Tab leaves them for the next control: {:?}",
            desk.focused()
        );
    }

    /// A folder shown on the map, with files in it.
    fn folder_with_files(desk: &Desk) -> u32 {
        super::canvas::spoken_cells(&desk.app)
            .into_iter()
            .map(|(n, _, _)| n)
            .find(|&n| {
                desk.app.arena.nodes[n as usize].is_dir
                    && desk.app.arena.nodes[n as usize].first_child.is_some()
            })
            .expect("a folder with files")
    }

    #[test]
    fn while_the_contents_window_is_up_tab_is_its_own_and_the_toolkit_s_focus_stays() {
        let mut desk = Desk::new();
        let f = folder_with_files(&desk);
        // the folder as a list, as ⌘2 shows it (the self-test presses that)
        desk.app.list_view = Some(ListState::new(f));
        desk.settle();
        let window = |desk: &Desk| {
            desk.app
                .list_view
                .as_ref()
                .map(|l| (l.on, l.keys, l.sort))
                .expect("the window")
        };
        let focus = desk.ctx.memory(|m| m.focused());
        desk.key(egui::Key::ArrowDown, egui::Modifiers::NONE);
        assert_eq!(window(&desk).0, Some(0), "↓ lights the first row");
        desk.key(egui::Key::Tab, egui::Modifiers::NONE);
        let after_tab = window(&desk);
        assert_ne!(
            after_tab.1,
            ListKeys::Rows,
            "Tab moves the window's keyboard on"
        );
        assert_eq!(
            desk.ctx.memory(|m| m.focused()),
            focus,
            "and the toolkit's focus is where it was — not on a field behind the window"
        );
        assert!(!desk.app.typing(&desk.ctx), "no field has the keyboard");
        desk.key(egui::Key::Enter, egui::Modifiers::NONE);
        assert_ne!(
            window(&desk).2,
            after_tab.2,
            "Enter acts where the window's keyboard is"
        );
    }

    #[test]
    fn a_field_shows_the_keyboard_its_own_way() {
        let mut desk = Desk::new();
        desk.app.focus_search = true;
        desk.settle();
        assert!(desk.on("Search"), "{:?}", desk.focused());
        assert_eq!(
            hotspot("focus-ring", 0),
            None,
            "no ring round a field: it glows instead"
        );
        assert!(
            desk.tab_to("Folder to scan").is_some(),
            "{:?}",
            desk.focused()
        );
        assert_eq!(
            hotspot("focus-ring", 0),
            None,
            "and none round the sidebar's"
        );
    }
}
