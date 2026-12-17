//! Automated GUI self-test, in two forms.
//!
//! `snout --selftest --headless PATH` runs the interface off screen and
//! operates it with real input events — clicks, right-clicks, double-clicks
//! and keystrokes — through egui's input pipeline. Nothing is faked at the
//! level of application state, and no window or screen is needed.
//!
//! `snout --selftest PATH` opens the window, walks through the same steps by
//! setting state directly, and prints `[selftest] SHOT <name>` wherever a
//! screenshot belongs, for `scripts/selftest.py` to capture.
//!
//! Both print one `[selftest] CHECK` line per check and exit with 0 when
//! every check passed, 1 otherwise. A file is really moved to the Trash only
//! when the scanned folder lives under the system temp directory.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::fmtutil::{human_count, human_size};
use crate::platform::KeyPress as Key;
use crate::theme::Style;
use crate::util::shorten;

use super::layout::{self, Dir, Stop};
use super::{App, Keyboard, ListKeys, ListSort, ListState, RootStatus};

/// One piece of input on its way into a frame, and the keys held while it
/// comes.
struct Input {
    event: egui::Event,
    held: Option<egui::Modifiers>,
}

pub struct Selftest {
    start: Instant,
    mark: Instant,
    phase: u32,
    frames: u32,
    /// the run shows a window, and takes screenshots as it goes
    windowed: bool,
    checks: Vec<(&'static str, bool, String)>,
    nav_from: Option<u32>,
    entered: Option<u32>,
    /// the file that was trashed: (name, parent path)
    trashed: Option<(String, PathBuf)>,
    /// how big it was
    trashed_size: u64,
    /// how big each file put back on disk since the tree was read is — a
    /// rescan reads them in again
    restored: Vec<u64>,
    /// the location as it was just before a rescan
    before: Option<Before>,
    /// the view when Esc closed the contents window: it must not have moved
    esc_view: Option<Option<u32>>,
    view_before_delete: Option<Option<u32>>,
    list_row: Option<u32>,
    /// the visible file the menu and the dialogs are shown for
    file: Option<u32>,
    // offscreen pass
    /// input still to inject: (frames to wait first, what, and the keys held
    /// while it comes — a request to copy carries none of its own)
    queue: std::collections::VecDeque<(u32, Input)>,
    /// the folders clicked on the way down to a file
    path: Vec<u32>,
    /// (view before the last click, folder clicked): the click must move the view
    clicked: Option<(Option<u32>, u32)>,
    list_node: Option<u32>,
    /// the folder whose rows the keyboard walks: the view it was opened
    /// from, its rows, the folder row gone into and the file row reached
    list_view0: Option<u32>,
    list_total: usize,
    list_dir: Option<u32>,
    list_file: Option<u32>,
    /// the entry that was the first row when the list was by size
    list_first: Option<u32>,
    under_temp: bool,
    /// the file in the Trash, to put it back: its identity on disk, and the
    /// time the move happened between (epoch ms)
    trash_facts: Option<(FileId, u64, u64)>,
    /// when every scan was first seen finished (lets the UI settle first)
    settled_at: Option<Instant>,
    /// the colours of the map before a theme was picked in the options menu
    worn: Option<[egui::Color32; crate::kind::COUNT]>,
    /// the file and the folder the keys are tried on
    file_for_keys: Option<u32>,
    folder_for_keys: Option<u32>,
    /// in a window: the cell the run put under the pointer for a key to act
    /// on, kept there until the key has come — a resting pointer's stays
    hover_held: Option<usize>,
    /// whether the sidebar was hidden, before a key or the menu was asked
    sidebar_before: Option<bool>,
    /// the location the run starts with: read in again at the end, once the
    /// checks have removed it, for the keys that act on what is under the
    /// pointer
    root: Option<PathBuf>,
    /// the keyboard over the map: where it was before an arrow key, and
    /// when a key acted on its cell; the hit of the search's jump, and the
    /// view before it
    kb_from: Option<Stop>,
    kb_node: Option<u32>,
    kb_hit: Option<u32>,
    /// the file ⌘⌫ is tried on
    kb_file: Option<u32>,
    view_at_jump: Option<Option<u32>>,
    /// in a window: a key pressed on the keyboard did not do what it
    /// should — the run ends there
    keys_lost: bool,
    /// in a window: what the frames since the last key pressed hold, said
    /// when a check on that key fails
    about: AboutKey,
    /// in a window: the interface as the last frame no key came to left it —
    /// what the next key came to
    was: String,
    /// in a window: the map as the last key was pressed, and as the last
    /// frame left it — said when a check on that key fails
    map_then: Option<MapState>,
    map_now: MapState,
    /// in a window: the key the map was last kept for
    kept_at: Option<Instant>,
    /// in a window: how far the steps between the arrows are — the key that
    /// is not the run's handed over, the run's own → after it, its ←
    between_arrows: u8,
    /// the scan that waits: the folder it was started on, and its location
    waiting_dir: Option<PathBuf>,
    waiting_rid: u64,
    /// the tree of the frame before, as macOS is given it for a screen
    /// reader — off screen, where it is asked for
    tree: Option<crate::a11y::Tree>,
    /// how many frames had their tree read
    trees_read: u32,
    /// every control found without a role or a name, each said once
    nameless: std::collections::HashSet<String>,
    /// a screen reader's way through: the view, the root and the node it acts on
    reader_view: Option<Option<u32>>,
    reader_root: Option<u32>,
    reader_node: Option<u32>,
    /// the keyboard's walk through the window: how many presses of Tab a
    /// step has made so far on its way to a control, how wide the sidebar was
    /// before its splitter moved it, the segment and the kind of file the
    /// keyboard was on
    walk_tries: u32,
    walk_width: Option<f32>,
    walk_segment: Option<String>,
    walk_kind: Option<crate::kind::Kind>,
    roots_before: usize,
}

/// The map as a frame has it, for the record of a key: whether it moved
/// under the key.
#[derive(Clone, Copy)]
struct MapState {
    /// how many times the map had been laid out
    laid_out: u32,
    rect: Option<egui::Rect>,
    cells: usize,
    keyboard: Option<Keyboard>,
}

/// In a window, what the frames since the last key pressed hold. It is said
/// when a check on that key fails: a key that is not seen has nowhere else
/// to say what became of it.
#[derive(Default)]
struct AboutKey {
    /// the key, and the moment it was pressed
    pressed: Option<(Key, Instant)>,
    /// frames of the run since, and the longest time between two of them
    frames: u32,
    longest: Duration,
    last_frame: Option<Instant>,
    /// frames the gate let the key through, and how long after the press the
    /// first of them came
    let_through: u32,
    first: Option<Duration>,
    /// the interface as the key first came through it
    as_it_came: Option<String>,
    /// where the keyboard rested on the map once that frame was done
    after: Option<String>,
}

impl AboutKey {
    /// The run is at `now`; `pressed` is the key the run pressed last, and
    /// when — another press than the record holds starts the record over.
    /// Called once a frame, as the frame ends.
    fn frame(&mut self, now: Instant, pressed: Option<(Key, Instant)>) {
        if self.pressed.map(|(_, at)| at) != pressed.map(|(_, at)| at) {
            *self = AboutKey {
                pressed,
                ..AboutKey::default()
            };
        }
        if self.pressed.is_none() {
            return;
        }
        self.frames += 1;
        if let Some(last) = self.last_frame {
            self.longest = self.longest.max(now.saturating_duration_since(last));
        }
        self.last_frame = Some(now);
    }

    /// The gate let the key through into a frame `after` the press, an
    /// interface in the state `as_it_came`.
    fn came_through(&mut self, after: Duration, as_it_came: String) {
        self.let_through += 1;
        self.first.get_or_insert(after);
        self.as_it_came.get_or_insert(as_it_came);
    }
}

/// Where the keyboard rests on the map, in a word.
fn where_keyboard(app: &App) -> String {
    match app.keyboard_node() {
        Some(node) => format!("node {node}"),
        None => "nowhere".to_owned(),
    }
}

/// The interface as a key arrives at it, for a check that fails: where the
/// keyboard focus is, what stands over the map, and where the keyboard is
/// on it.
fn key_state(ctx: &egui::Context, app: &App) -> String {
    let focus = match ctx.memory(|m| m.focused()) {
        None => "nowhere".to_owned(),
        Some(id) if Some(id) == app.map_id => "on the map".to_owned(),
        Some(id) => format!("on another widget ({id:?})"),
    };
    let mut over = Vec::new();
    if app.menu.is_some() || app.view_menu.is_some() {
        over.push("a menu");
    }
    if app.confirm_trash.is_some() || app.confirm_open.is_some() {
        over.push("a question");
    }
    if app.list_view.is_some() {
        over.push("the contents window");
    }
    let over = if over.is_empty() {
        "nothing".to_owned()
    } else {
        over.join(", ")
    };
    format!(
        "the keyboard focus is {focus}; over the map stands {over}; the keyboard on the map: {}",
        where_keyboard(app)
    )
}

/// What an event is, for the record of a key: a kind, never a content — what
/// the person at the Mac types or pastes is not the run's to repeat.
fn kind_of(event: &egui::Event) -> String {
    match event {
        egui::Event::PointerMoved(_) | egui::Event::MouseMoved(_) => "pointer moved".to_owned(),
        egui::Event::PointerButton { pressed, .. } => {
            format!("pointer button {}", if *pressed { "down" } else { "up" })
        }
        egui::Event::PointerGone => "pointer gone".to_owned(),
        egui::Event::MouseWheel { .. } => "the wheel".to_owned(),
        egui::Event::Touch { .. } => "touch".to_owned(),
        egui::Event::Zoom(_) => "zoom".to_owned(),
        egui::Event::Rotate(_) => "rotate".to_owned(),
        egui::Event::Key { key, pressed, .. } => {
            format!("{key:?} {}", if *pressed { "down" } else { "up" })
        }
        egui::Event::Text(_) => "text".to_owned(),
        egui::Event::Copy => "copy".to_owned(),
        egui::Event::Cut => "cut".to_owned(),
        egui::Event::Paste(_)
        | egui::Event::PasteImage(_)
        | egui::Event::MiddleClickPaste { .. } => "paste".to_owned(),
        egui::Event::ModifiersChanged(_) => "modifiers changed".to_owned(),
        egui::Event::Ime(_) => "an input method".to_owned(),
        egui::Event::WindowFocused(focused) => format!("window focused {focused}"),
        egui::Event::AccessKitActionRequest(_) => "an accessibility request".to_owned(),
    }
}

/// Whether a check is running — off screen or in a window. Nothing a key
/// does reaches past it: no panel is opened, nothing is put on the pasteboard
/// of the Mac the check runs on.
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn running() -> bool {
    RUNNING.load(std::sync::atomic::Ordering::Relaxed)
}

thread_local! {
    /// the last text a key asked to copy: kept here, and kept off the
    /// clipboard of the Mac a check runs on
    static COPIED: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
    /// the key a check pressed on the keyboard last, the modifiers it held,
    /// when, and which of its two events are still to come: the one key the
    /// frames of a run in a window let through — its press once, its release
    /// once
    static KEY_SENT: std::cell::RefCell<Option<(Key, egui::Modifiers, Instant, Permits)>> =
        const { std::cell::RefCell::new(None) };
    /// what the gate kept out of the frames since that key was pressed, by
    /// kind and how often
    static KEPT_OUT: std::cell::RefCell<Vec<(String, u32)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// the gate let that key into a pass this long after the press — said
    /// once, until the run takes it
    static CAME: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
}

/// Which of the two events of a key pressed on the keyboard — its press and
/// its release — no pass has been given yet.
#[derive(Debug, Default, PartialEq, Eq)]
struct Permits {
    press: bool,
    release: bool,
}

impl Permits {
    /// Whether this event of the key is the run's own — and if it is, it is
    /// not one any more.
    fn take(&mut self, pressed: bool) -> bool {
        std::mem::take(if pressed {
            &mut self.press
        } else {
            &mut self.release
        })
    }
}

/// Called as a key is handed to the window on the keyboard's behalf, with the
/// modifiers it was pressed with.
pub(crate) fn key_sent(key: Key, modifiers: egui::Modifiers) {
    KEY_SENT.with(|k| {
        *k.borrow_mut() = Some((
            key,
            modifiers,
            Instant::now(),
            Permits {
                press: true,
                release: true,
            },
        ));
    });
    // what was kept out since the key before is not this key's story
    KEPT_OUT.with(|kept| kept.borrow_mut().clear());
    CAME.with(|came| came.set(None));
}

/// The gate let the run's key into a pass, this long after the press — said
/// once.
fn the_key_came() -> Option<Duration> {
    CAME.with(|came| came.replace(None))
}

/// What the gate kept out since the run pressed its last key, by kind.
fn kept_out() -> Vec<(String, u32)> {
    KEPT_OUT.with(|kept| kept.borrow().clone())
}

/// How many events of this kind the gate kept out since the run pressed its
/// last key.
fn kept_out_of(kind: &str) -> u32 {
    kept_out()
        .into_iter()
        .find(|(k, _)| k == kind)
        .map_or(0, |(_, n)| n)
}

/// Count one more event of this kind.
fn hold(kept: &mut Vec<(String, u32)>, kind: String) {
    match kept.iter_mut().find(|(k, _)| *k == kind) {
        Some((_, n)) => *n += 1,
        None => kept.push((kind, 1)),
    }
}

/// Whether a check is running in a window: it has the keyboard then, and the
/// menu bar shows nothing while it runs.
static WINDOWED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn in_a_window() -> bool {
    WINDOWED.load(std::sync::atomic::Ordering::Relaxed)
}

/// How long a key is given to arrive at a frame after it was pressed.
const KEY_ARRIVES: Duration = Duration::from_secs(2);

/// The key of the interface for one pressed on the keyboard.
fn key_of(key: Key) -> egui::Key {
    match key {
        Key::A => egui::Key::A,
        Key::C => egui::Key::C,
        Key::F => egui::Key::F,
        Key::R => egui::Key::R,
        Key::S => egui::Key::S,
        Key::Down => egui::Key::ArrowDown,
        Key::Left => egui::Key::ArrowLeft,
        Key::Right => egui::Key::ArrowRight,
        Key::Up => egui::Key::ArrowUp,
        Key::Space => egui::Key::Space,
        Key::Tab => egui::Key::Tab,
        Key::Backspace => egui::Key::Backspace,
        Key::Enter => egui::Key::Enter,
        Key::Num2 => egui::Key::Num2,
        Key::Escape => egui::Key::Escape,
    }
}

/// Called at the end of a frame while a check runs: what a key asked to
/// copy is taken out of the frame's output — before a window system can
/// hand it to the clipboard — and kept for the check.
pub(crate) fn keep_what_was_copied(ctx: &egui::Context) {
    if !running() {
        return;
    }
    // what a key asked to copy, taken out before a window system can hand it on
    let text = ctx.output_mut(|o| {
        let mut copied = Vec::new();
        o.commands.retain_mut(|command| match command {
            egui::OutputCommand::CopyText(text) => {
                copied.push(std::mem::take(text));
                false
            }
            _ => true,
        });
        copied.join("\n")
    });
    if !text.is_empty() {
        COPIED.with(|c| *c.borrow_mut() = Some(text));
    }
}

/// What the last key asked to copy.
pub(crate) fn copied() -> Option<String> {
    COPIED.with(|c| c.borrow().clone())
}

/// Forget it, so that the next copy is seen to be one.
pub(crate) fn forget_copied() {
    COPIED.with(|c| *c.borrow_mut() = None);
}

/// Where to click `node` to hit its own cell: its name band when it has one
/// (the cells inside start below the band), else its middle.
pub(super) fn cell_point(app: &App, node: u32) -> Option<egui::Pos2> {
    let r = app.cells.iter().rev().find(|c| c.node == Some(node))?.rect;
    Some(if super::layout::header_h(r) > 0.0 {
        egui::pos2(r.left() + 14.0, r.top() + super::layout::HEADER_H / 2.0)
    } else {
        r.center()
    })
}

/// How many steps the scan that waits takes — `waiting_scan_step`.
const WAITING_STEPS: u32 = 10;

const OFFSCREEN_W: f32 = 1320.0;
const OFFSCREEN_H: f32 = 860.0;

/// Run the self-test without opening a window. The interface runs off screen
/// and is driven by real input events — clicks, right-clicks, double-clicks
/// and keystrokes — through egui's own input pipeline, so nothing is faked at
/// the level of application state. Exits with 0 when every check passed.
pub fn offscreen(opts: &super::Options) -> ! {
    let ctx = egui::Context::default();
    // the faces of the system, as a window's engine has them
    crate::fonts::system_fonts(&ctx);
    // what macOS is given of the window for a screen reader is built only
    // when something asks for it — here something does, and reads it
    ctx.enable_accesskit();
    let mut app = App::new(&ctx, opts);
    let mut test = Selftest::new(false, opts.initial.first().cloned());
    let start = Instant::now();
    println!("[selftest] offscreen pass: the interface is driven by input events");
    loop {
        let (mut events, modifiers) = test.drive(&ctx, &mut app);
        // since egui 0.36 the modifier keys travel as an event of their own
        events.push(egui::Event::ModifiersChanged(modifiers));
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(OFFSCREEN_W, OFFSCREEN_H),
            )),
            time: Some(start.elapsed().as_secs_f64()),
            predicted_dt: 1.0 / 120.0,
            events,
            focused: true,
            system_theme: Some(egui::Theme::Dark),
            ..Default::default()
        };
        // the frame's textures are the renderer's to take, and there is none
        // off screen: said so, or a debug build would refuse to drop them
        let mut frame = ctx.run_ui(raw, |ui| {
            app.logic(ui.ctx());
            app.ui(ui);
        });
        frame.textures_delta.clear();
        // the tree of the frame, as macOS would have been given it
        if let Some(update) = frame.platform_output.accesskit_update.as_ref() {
            test.read_the_tree(crate::a11y::Tree::of(update));
        }
        // let the scanner threads and the clock-based animations move on
        std::thread::sleep(Duration::from_millis(6));
    }
}

/// How long a pass may take before it is given up as hung. Each key waits
/// for the frames after it and each check for the interface to settle: a
/// pass is a minute and a half of that, with the keyboard's walk through the
/// window at its end.
const RUN_LIMIT: Duration = Duration::from_secs(180);

/// How many steps a screen reader's way through takes — `screen_reader_step`
/// — and the phases they are: after the scan that waits.
const READER_STEPS: u32 = 20;
const READER_FROM: u32 = 131 + WAITING_STEPS;
const READER_TO: u32 = READER_FROM + READER_STEPS - 1;

/// How many steps the keyboard's walk through the window takes off screen —
/// `keyboard_walk_step` — and the phases they are: after a screen reader's.
const WALK_STEPS: u32 = 30;
const WALK_FROM: u32 = READER_FROM + READER_STEPS;
const WALK_TO: u32 = WALK_FROM + WALK_STEPS - 1;

/// The same walk in a window, where the keys are pressed on the keyboard —
/// `window_walk_step` — and the phases it has, after the list window's.
const WINDOW_WALK_STEPS: u32 = 20;
const WINDOW_WALK_FROM: u32 = 160;
const WINDOW_WALK_TO: u32 = WINDOW_WALK_FROM + WINDOW_WALK_STEPS - 1;

/// How wide the sidebar is, from what its panel keeps of itself.
fn sidebar_width(app: &App, ctx: &egui::Context) -> Option<f32> {
    let state = egui::PanelState::load(ctx, app.sidebar_panel?)?;
    Some(state.size().x)
}

/// The keyboard is nowhere: off the map, and off whatever control of the
/// toolkit had it.
fn leave_everything(app: &mut App, ctx: &egui::Context) {
    if let Some(id) = ctx.memory(|m| m.focused()) {
        ctx.memory_mut(|m| m.surrender_focus(id));
    }
    app.keyboard = None;
}

/// Whether the search field is where the keyboard is.
fn search_focused(app: &App, ctx: &egui::Context) -> bool {
    app.search_box
        .is_some_and(|id| ctx.memory(|m| m.focused() == Some(id)))
}

/// Where to put the pointer for it to be over `node`'s own cell — the
/// cells inside a folder are not the folder — if that is where it lands.
fn pointer_spot(app: &App, node: u32) -> Option<egui::Pos2> {
    let p = cell_point(app, node)?;
    let over = super::layout::hit_test(&app.cells, p)
        .and_then(|h| app.cells.get(h))
        .and_then(|c| c.node);
    (over == Some(node)).then_some(p)
}

/// The cell that shows `node`, for the keys to read as the one under the
/// pointer: a check in a window leaves the real pointer where its owner
/// put it.
fn hover_cell(app: &App, node: u32) -> Option<usize> {
    app.cells.iter().position(|c| c.node == Some(node))
}

/// Where the keyboard rests on the map, as a stop.
fn keyboard_stop(app: &App) -> Option<Stop> {
    let n = app.keyboard_node()?;
    app.cells
        .iter()
        .rev()
        .find(|c| c.node == Some(n))
        .and_then(layout::stop_of)
}

/// How far two ranges are apart: 0 where they overlap.
fn apart(a: egui::Rangef, b: egui::Rangef) -> f32 {
    (a.min.max(b.min) - a.max.min(b.max)).max(0.0)
}

/// Whether an arrow key from `came` ended on `went`: the nearest stop in that
/// direction, or staying put where none lies there — measured here again,
/// apart from the function under test.
fn step_sound(app: &App, came: Stop, went: Option<Stop>, dir: Dir) -> Result<(), String> {
    let sideways = matches!(dir, Dir::Left | Dir::Right);
    // (how much lies between the two along the way, how far apart across it)
    let measure = |s: &Stop| {
        let (along, across) = if sideways {
            (s.rect.x_range(), s.rect.y_range())
        } else {
            (s.rect.y_range(), s.rect.x_range())
        };
        let (came_along, came_across) = if sideways {
            (came.rect.x_range(), came.rect.y_range())
        } else {
            (came.rect.y_range(), came.rect.x_range())
        };
        let between = match dir {
            Dir::Right | Dir::Down => along.min - came_along.max,
            Dir::Left | Dir::Up => came_along.min - along.max,
        };
        (between, apart(across, came_across))
    };
    let there: Vec<(f32, f32, u32)> = layout::stops(&app.cells)
        .filter(|s| s.node != came.node)
        .filter_map(|s| {
            let (between, off) = measure(&s);
            (between >= -0.5).then_some((between.max(0.0), off, s.node))
        })
        .collect();
    let went = went.filter(|w| w.node != came.node);
    let Some(went) = went else {
        return if there.is_empty() {
            Ok(())
        } else {
            Err(format!("{} stops lie in that direction", there.len()))
        };
    };
    let Some(w) = there.iter().find(|o| o.2 == went.node) else {
        return Err(format!(
            "node {} does not lie to the {:?} of node {}",
            went.node, dir, came.node
        ));
    };
    let (gap, off) = (w.0, w.1);
    if let Some(nearer) = there
        .iter()
        .find(|o| (o.0 < gap && o.1 <= off) || (o.0 <= gap && o.1 < off))
    {
        return Err(format!(
            "node {} is nearer: gap {:.1}, off {:.1} against {:.1}, {:.1}",
            nearer.2, nearer.0, nearer.1, gap, off
        ));
    }
    Ok(())
}

/// A file cell big enough to read and click.
pub(super) fn visible_file(app: &App) -> Option<u32> {
    app.cells
        .iter()
        .filter(|c| c.rect.width() > 50.0 && c.rect.height() > 24.0)
        .filter_map(|c| c.node)
        .find(|&n| !app.arena.nodes[n as usize].is_dir)
}

/// The largest folder of the first location that holds something: on the map
/// of that location, a cell big enough for its menu.
fn folder_for_menu(app: &App) -> Option<u32> {
    let root = app.roots.first()?.node;
    app.arena
        .child_list(root)
        .iter()
        .filter(|&&c| {
            let k = &app.arena.nodes[c as usize];
            k.is_dir && k.first_child.is_some()
        })
        .max_by_key(|&&c| app.arena.nodes[c as usize].size)
        .copied()
}

/// A folder with rows to walk: a dozen to a few hundred entries, files among
/// them and folders that hold something. The home folder's *Documents*
/// where it is one, as on the demo disk; else the largest that is — the one
/// whose cell on the map is sure to be a stop for the keyboard.
fn folder_for_list(app: &App) -> Option<u32> {
    let root = app.roots.first()?.node;
    let mut seen = 0;
    // (folder, its size, it is a Documents)
    let mut best: Option<(u32, u64, bool)> = None;
    let mut queue = std::collections::VecDeque::from([(root, 0usize)]);
    while let Some((n, depth)) = queue.pop_front() {
        seen += 1;
        if seen > 20_000 {
            break;
        }
        for c in app.arena.child_list(n) {
            let k = &app.arena.nodes[c as usize];
            if !k.is_dir {
                continue;
            }
            let kids = app.arena.child_list(c);
            let files = kids.iter().any(|&g| !app.arena.nodes[g as usize].is_dir);
            let folders = kids.iter().any(|&g| {
                let g = &app.arena.nodes[g as usize];
                g.is_dir && g.first_child.is_some()
            });
            let documents = k.name == "Documents";
            let better =
                |size: u64, doc: bool| (documents && !doc) || (documents == doc && k.size > size);
            if (12..=400).contains(&kids.len())
                && files
                && folders
                && best.is_none_or(|(_, size, doc)| better(size, doc))
            {
                best = Some((c, k.size, documents));
            }
            if depth < 4 {
                queue.push_back((c, depth + 1));
            }
        }
    }
    best.map(|(c, _, _)| c)
}

/// Whether the lit row is on screen — inside the table's rectangle, as a
/// user sees it. The list scrolls after the keyboard in a short animation,
/// so this is what a phase waits for before it looks for the row.
fn list_lit_on_screen() -> bool {
    matches!((super::hotspot("list-table", 0), super::hotspot("list-row-lit", 0)), (Some(t), Some(r)) if r.top() >= t.top() - 0.5 && r.bottom() <= t.bottom() + 0.5)
}

/// The keyboard's place in the Contents window: the row lit, where else in
/// the window the keyboard is, how many rows there are, and how far *Back*
/// goes.
fn list_keys(app: &App) -> (Option<usize>, ListKeys, usize, usize) {
    match app.list_view.as_ref() {
        Some(l) => (l.on, l.keys, l.shown().len(), l.nav.len()),
        None => (None, ListKeys::Nowhere, 0, 0),
    }
}

/// The order the Contents window lists in: its sort, and the sizes down the
/// list.
fn list_sizes(app: &App) -> (Option<ListSort>, Vec<u64>) {
    app.list_view.as_ref().map_or((None, Vec::new()), |l| {
        (
            Some(l.sort),
            l.shown()
                .iter()
                .map(|&k| app.arena.nodes[k as usize].size)
                .collect(),
        )
    })
}

/// A cell of the view other than the one the pointer is on — a folder
/// where the view has one — big enough to aim at.
fn another_cell(app: &App) -> Option<egui::Rect> {
    let under = app
        .hovered
        .and_then(|i| app.cells.get(i))
        .and_then(|c| c.node);
    let cell = |folder: bool| {
        app.cells
            .iter()
            .filter(|c| c.rect.width() > 40.0 && c.rect.height() > 24.0)
            .filter(|c| {
                c.node
                    .is_some_and(|n| app.arena.nodes[n as usize].is_dir == folder)
            })
            .find(|c| c.node != under)
            .map(|c| c.rect)
    };
    cell(true).or_else(|| cell(false))
}

/// The largest folder on screen that has a file somewhere below it, and
/// where to click it: the next step on the way down to a file. Cells come
/// parents-first, so of two equally large folders the outer one is taken.
fn folder_on_the_way_down(app: &App) -> Option<(u32, egui::Pos2)> {
    let mut best: Option<(u64, u32, egui::Pos2)> = None;
    for c in &app.cells {
        let Some(n) = c.node else {
            continue;
        };
        if c.rect.width() <= 30.0 || c.rect.height() <= 30.0 {
            continue;
        }
        let node = &app.arena.nodes[n as usize];
        if !node.is_dir || node.files == 0 || best.is_some_and(|b| node.size <= b.0) {
            continue;
        }
        if let Some(p) = cell_point(app, n) {
            best = Some((node.size, n, p));
        }
    }
    best.map(|(_, n, p)| (n, p))
}

/// The path below the current view to the folder with the largest file in it,
/// at most three levels down. Hidden folders are skipped so the screenshots
/// look like everyday browsing. (The windowed pass, which navigates by setting
/// the view, can follow such a path; the offscreen pass clicks instead and
/// takes one step at a time.)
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

/// Whether the scanned tree lives in the system temp folder — the only place
/// the self-test may really move a file to the Trash from. Both sides are
/// resolved (`/var/…` is `/private/var/…` on macOS), or nothing would match.
pub(super) fn root_under_temp(app: &App) -> bool {
    let temp = std::env::temp_dir();
    let temp = temp.canonicalize().unwrap_or(temp);
    app.roots
        .first()
        .map(|r| r.path.canonicalize().unwrap_or_else(|_| r.path.clone()))
        .is_some_and(|p| p.starts_with(temp))
}

/// A file's identity on disk; moving it to the Trash keeps it.
#[derive(Clone, Copy)]
pub(super) struct FileId {
    dev: u64,
    ino: u64,
}

pub(super) fn file_id(path: impl AsRef<std::path::Path>) -> Option<FileId> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(path).ok()?;
    Some(FileId {
        dev: m.dev(),
        ino: m.ino(),
    })
}

pub(super) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Hour, minute and second of `epoch` in the local time zone.
fn local_hms(epoch: libc::time_t) -> (u32, u32, u32) {
    // SAFETY: `localtime_r` only writes into the `tm` it is given.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&epoch, &mut tm).is_null() {
            return (99, 0, 0);
        }
        (tm.tm_hour as u32, tm.tm_min as u32, tm.tm_sec as u32)
    }
}

/// Move the file the self-test put in the Trash back to `to`, so that a run
/// leaves nothing behind. The Trash cannot be listed without Full Disk Access,
/// but an exact path in it can be stat'ed and moved: the file is found by name
/// and told from the demo files of earlier runs by its identity. When the name
/// is already taken, macOS keeps the old file and names the new one after the
/// time of the move (`lime.pdf 09-50-09-909.pdf`), so every millisecond
/// between `moved.start` and `moved.end` is tried as well.
pub(super) fn take_back(
    name: &str,
    id: FileId,
    moved: std::ops::Range<u64>,
    to: &std::path::Path,
) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;
    let Some(home) = std::env::var_os("HOME") else {
        return Err("no home folder".into());
    };
    let trash = std::path::Path::new(&home).join(".Trash");
    let ext = name
        .rfind('.')
        .filter(|&i| i > 0)
        .map(|i| &name[i..])
        .unwrap_or("");
    let timed = (moved.start / 1000..=moved.end / 1000).flat_map(|sec| {
        let (h, m, s) = local_hms(sec as libc::time_t);
        (0..1000).map(move |ms| format!("{name} {h:02}-{m:02}-{s:02}-{ms:03}{ext}"))
    });
    std::iter::once(name.to_string())
        .chain(timed)
        .find_map(|c| {
            let p = trash.join(&c);
            let m = std::fs::metadata(&p).ok()?;
            ((m.dev(), m.ino()) == (id.dev, id.ino)).then_some(p)
        })
        .ok_or_else(|| "not found in the Trash".to_string())
        .and_then(|p| std::fs::rename(&p, to).map_err(|e| e.to_string()))
}

impl Selftest {
    pub fn new(windowed: bool, root: Option<PathBuf>) -> Self {
        RUNNING.store(true, std::sync::atomic::Ordering::Relaxed);
        WINDOWED.store(windowed, std::sync::atomic::Ordering::Relaxed);
        let now = Instant::now();
        Self {
            start: now,
            mark: now,
            phase: 0,
            frames: 0,
            windowed,
            checks: Vec::new(),
            nav_from: None,
            entered: None,
            trashed: None,
            trashed_size: 0,
            restored: Vec::new(),
            before: None,
            esc_view: None,
            view_before_delete: None,
            list_row: None,
            file: None,
            queue: std::collections::VecDeque::new(),
            path: Vec::new(),
            clicked: None,
            list_node: None,
            list_view0: None,
            list_total: 0,
            list_dir: None,
            list_file: None,
            list_first: None,
            under_temp: false,
            trash_facts: None,
            settled_at: None,
            worn: None,
            file_for_keys: None,
            folder_for_keys: None,
            hover_held: None,
            sidebar_before: None,
            root,
            kb_from: None,
            kb_node: None,
            kb_hit: None,
            kb_file: None,
            view_at_jump: None,
            keys_lost: false,
            about: AboutKey::default(),
            was: String::new(),
            map_then: None,
            map_now: MapState {
                laid_out: 0,
                rect: None,
                cells: 0,
                keyboard: None,
            },
            kept_at: None,
            between_arrows: 0,
            waiting_dir: None,
            waiting_rid: 0,
            tree: None,
            trees_read: 0,
            nameless: std::collections::HashSet::new(),
            reader_view: None,
            reader_root: None,
            reader_node: None,
            walk_tries: 0,
            walk_width: None,
            walk_segment: None,
            walk_kind: None,
            roots_before: 0,
        }
    }

    /// The cell for a key to read as the one under the pointer: now, and
    /// until the key has come. The map forgets a pointer it sees nothing
    /// of, frame by frame (`canvas::show`), and a check's pointer is not on
    /// screen — a key that takes a frame longer to arrive would find nothing.
    fn point_at(&mut self, app: &mut App, cell: Option<usize>) {
        app.hovered = cell;
        self.hover_held = cell;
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
        // In a window the keys are pressed on the keyboard, each a few frames before
        // what it changed is looked at. When one is not seen, the checks behind it
        // wait for keys pressed from a state it was to make, and would all fail for
        // that alone: so this one is said — with what became of the key — and
        // `tick` ends the run with it
        let not_seen = !ok
            && self.windowed
            && name.contains("pressed on the keyboard")
            && !name.contains(" is pressed");
        if not_seen {
            self.say_about_key();
        }
        self.keys_lost |= not_seen;
    }

    /// A check on a key pressed on the keyboard failed: say what became of
    /// the key, from the frames since it was pressed.
    fn say_about_key(&self) {
        let a = &self.about;
        let Some((key, at)) = a.pressed else {
            println!("[selftest] about the key: none was pressed, by the record");
            return;
        };
        let ms = |d: Duration| (d.as_secs_f64() * 1000.0).round() as u64;
        let first = a.first.map_or_else(String::new, |d| {
            format!(", the first {} ms after the press", ms(d))
        });
        let mut kept: Vec<String> = kept_out()
            .iter()
            .map(|(kind, n)| format!("{kind} x{n}"))
            .collect();
        kept.sort();
        let kept = if kept.is_empty() {
            "nothing else".to_owned()
        } else {
            kept.join(", ")
        };
        println!(
            "[selftest] about {:?}, {} ms after it was pressed: {} frames of the run since, the longest between two of them {} ms; the gate let it through in {} frame(s){}; those frames held: {}; as it first came through: {}; after that frame, the keyboard on the map: {}",
            key_of(key),
            ms(at.elapsed()),
            a.frames,
            ms(a.longest),
            a.let_through,
            first,
            kept,
            a.as_it_came.as_deref().unwrap_or("it came through no frame"),
            a.after.as_deref().unwrap_or("-"),
        );
        if let Some(then) = self.map_then {
            let now = self.map_now;
            let size = |r: Option<egui::Rect>| {
                r.map_or("-".to_owned(), |r| {
                    format!(
                        "{:.0}×{:.0} at {:.0},{:.0}",
                        r.width(),
                        r.height(),
                        r.min.x,
                        r.min.y
                    )
                })
            };
            println!(
                "[selftest] the map was laid out {} time(s) since the key was pressed; its rect {} → {}; its cells {} → {}; the keyboard {:?} → {:?}",
                now.laid_out.saturating_sub(then.laid_out),
                size(then.rect),
                size(now.rect),
                then.cells,
                now.cells,
                then.keyboard,
                now.keyboard
            );
        }
    }

    /// The self-test shows a window: the pass that presses keys on the
    /// keyboard, and takes a screenshot of every step.
    pub(crate) fn windowed(&self) -> bool {
        self.windowed
    }
}

/// Puts the gate of a run in a window where egui hands a pass its input: an
/// egui plugin, whose word on the input comes before any widget's. Called
/// once, before the first frame.
pub(crate) fn gate_frames(ctx: &egui::Context) {
    ctx.add_plugin(Gate);
}

/// The gate, as egui calls it: at the start of every pass, before the input
/// is read.
struct Gate;

impl egui::plugin::Plugin for Gate {
    fn debug_name(&self) -> &'static str {
        "snout self-test gate"
    }

    fn input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        gate(raw);
    }
}

/// A run in a window drives the interface through its state, and presses
/// its keys on the keyboard. Its window is the front one and has the
/// keyboard for as long as the run lasts, so what the person at the Mac
/// does lands in it between — a click takes the keyboard off its cell, a
/// key walks it elsewhere, a held modifier turns the run's own keys into
/// other ones. It is kept out of the pass here, before the pass begins: the
/// pointer always, what is dropped on the window, and every key but the one
/// pressed for the run a moment before — of that one, the press and the
/// release it was sent as, and nothing that repeats it. What was kept out
/// is counted by kind (`kept_out`).
fn gate(raw: &mut egui::RawInput) {
    if in_a_window() {
        gate_a_pass(raw, Instant::now());
    }
}

/// [`gate`] of one pass, at `now`. Says whether the run's key came through
/// in what the pass was given.
fn gate_a_pass(raw: &mut egui::RawInput, now: Instant) -> bool {
    // nothing dropped on the window, or held over it, is the run's
    let mut kept_out: Vec<String> = raw
        .dropped_files
        .iter()
        .map(|_| "a dropped file".to_owned())
        .chain(
            raw.hovered_files
                .iter()
                .map(|_| "a hovered file".to_owned()),
        )
        .collect();
    raw.dropped_files.clear();
    raw.hovered_files.clear();

    let events = std::mem::take(&mut raw.events);
    let mut out: Vec<egui::Event> = Vec::with_capacity(events.len() + 1);
    let mut arrived = false;
    let declared = KEY_SENT.with(|k| {
        let mut last = k.borrow_mut();
        // the key is looked for in the moments after it was pressed
        let mut sent = last
            .as_mut()
            .filter(|(_, _, at, _)| now.saturating_duration_since(*at) < KEY_ARRIVES);
        let (run_key, declared) = sent.as_deref().map_or_else(
            || (None, egui::Modifiers::default()),
            |(key, modifiers, _, _)| (Some(key_of(*key)), *modifiers),
        );
        let mut of_the_run = |take: &dyn Fn(&mut Permits) -> bool| {
            sent.as_deref_mut()
                .is_some_and(|(_, _, _, permits)| take(permits))
        };
        // true while the key is held in this input: the text the toolkit
        // makes of it comes between its press and its release
        let mut typing = false;
        for event in events {
            let mine = match &event {
                egui::Event::Key { key, pressed, .. } => {
                    run_key == Some(*key) && of_the_run(&|p| p.take(*pressed))
                }
                // ⌘C and ⌘X come as one event, with no key in it
                egui::Event::Copy => run_key == Some(egui::Key::C) && of_the_run(&|p| p.take(true)),
                egui::Event::Cut => run_key == Some(egui::Key::X) && of_the_run(&|p| p.take(true)),
                egui::Event::Text(_) | egui::Event::Ime(_) => typing,
                _ => false,
            };
            if mine {
                match &event {
                    egui::Event::Key { pressed: false, .. } => typing = false,
                    egui::Event::Text(_) | egui::Event::Ime(_) => {}
                    _ => {
                        arrived = true;
                        typing = true;
                    }
                }
                out.push(event);
                continue;
            }
            // whether the window has the keyboard is a fact of the window, not
            // anything done to the interface
            if matches!(event, egui::Event::WindowFocused(_)) {
                out.push(event);
            } else {
                kept_out.push(kind_of(&event));
            }
        }
        declared
    });
    // the modifiers are the run's own word for them while its key is in the
    // pass, and nobody's else: the toolkit's are kept out, and one is put first
    out.retain(|e| !matches!(e, egui::Event::ModifiersChanged(_)));
    out.insert(
        0,
        egui::Event::ModifiersChanged(if arrived {
            declared
        } else {
            Default::default()
        }),
    );
    raw.events = out;
    KEPT_OUT.with(|kept| {
        let mut kept = kept.borrow_mut();
        for kind in kept_out {
            hold(&mut kept, kind);
        }
    });
    if arrived {
        KEY_SENT.with(|k| {
            if let Some((_, _, at, _)) = k.borrow().as_ref() {
                CAME.with(|came| {
                    came.set(Some(now.saturating_duration_since(*at)));
                });
            }
        });
    }
    arrived
}

impl Selftest {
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
        let came = if self.windowed {
            // the gate saw to this frame's input before it began; this is the frame
            let pressed = KEY_SENT.with(|k| k.borrow().as_ref().map(|(key, _, at, _)| (*key, *at)));
            self.about.frame(Instant::now(), pressed);
            let came = match the_key_came() {
                // a frame that let the run's key through is done: it came to
                // the interface as the frame before left it, and where the
                // keyboard rests now is what it came to
                Some(after) => {
                    self.about
                        .came_through(after, std::mem::take(&mut self.was));
                    self.about.after = Some(where_keyboard(app));
                    true
                }
                None => false,
            };
            // what the run put under the pointer is held no longer once the
            // key has come; for a key still to come, it is held
            if let Some(cell) = self.hover_held {
                if came {
                    self.hover_held = None;
                } else {
                    app.hovered = Some(cell);
                }
            }
            came
        } else {
            false
        };
        if self.start.elapsed() > RUN_LIMIT {
            self.check("timeout", false, "the run exceeded 180s");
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
            // 0: wait for the scan and the open window, report, and leave the
            // overview up for a screenshot
            0 if settled && app.shown => {
                self.check_digits(ctx);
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
                            app.open_menu(f, pos);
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
                app.close_menu();
                if let Some(f) = self.file {
                    app.ask_trash(f);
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
                    app.ask_open(f);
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
                        app.list_view = Some(ListState::new(c));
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
                    let expected = if kn.is_dir { Some(k) } else { kn.parent.get() };
                    self.check(
                        "list row click enters it in the map",
                        app.current == expected,
                        format!("view is {:?}, expected {expected:?}", app.current),
                    );
                    self.check(
                        "list row click focuses it",
                        app.focus_node == Some(k),
                        format!("focus is {:?}", app.focus_node),
                    );
                    let drilled = app.list_view.as_ref().map(|l| l.node);
                    self.check(
                        "list row click drills the list",
                        kn.first_child.is_none() || !kn.is_dir || drilled == Some(k),
                        format!("list shows {drilled:?}, row is {k}"),
                    );
                }
                app.list_view = None;
                self.mark = Instant::now();
                // in a window, on to the views only a window can show first
                self.phase = if self.windowed { 90 } else { 80 };
            }
            // 90–93 (in a window only): the options menu — as a click on `…`
            // opens it, then with a theme picked in it — and the window
            // without its sidebar, where the toolbar starts past the traffic
            // lights
            90 if self.wait(0.5) => {
                let screen = ctx.content_rect();
                app.view_menu = Some(egui::pos2(screen.right() - 12.0 - 38.0 - 272.0, 58.0));
                println!("[selftest] SHOT options");
                self.bump();
            }
            91 if self.wait(2.5) => {
                app.style = Style::Berry;
                println!("[selftest] SHOT options-berry");
                self.bump();
            }
            92 if self.wait(2.5) => {
                app.view_menu = None;
                app.style = Style::System;
                app.sidebar_hidden = true;
                println!("[selftest] SHOT nosidebar");
                self.bump();
            }
            93 if self.wait(2.5) => {
                app.sidebar_hidden = false;
                self.mark = Instant::now();
                self.phase = 94;
            }
            // 94–102 (in a window only): the keys, pressed on the keyboard.
            // The events go through the system's own dispatch — the menu bar,
            // the window, the toolkit — and so through everything a real key
            // goes through. What the toolkit makes of them is not what a
            // check writes off screen: here it is the real thing.
            94 if self.wait(0.6) => {
                // from the top of the location, where the way down to a file starts
                if let Some(root) = app.roots.first().map(|r| r.node) {
                    app.navigate_to(Some(root));
                }
                match folder_with_files(app) {
                    Some(path) => {
                        for &n in &path {
                            app.enter_node(n);
                        }
                    }
                    None => self.check(
                        "the keys, pressed on the keyboard",
                        false,
                        "no folder with files found",
                    ),
                }
                self.bump();
            }
            // 95: ⌥⌘C over a file
            95 if self.wait(0.8) && app.zoom.is_none() => {
                let file = visible_file(app);
                self.file_for_keys = file;
                forget_copied();
                let cell = file.and_then(|f| hover_cell(app, f));
                self.point_at(app, cell);
                self.check(
                    "⌥⌘C is pressed on the keyboard",
                    crate::platform::press_key(Key::C, true, true, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 96: the path came to the check, and to nothing else; ⌘C next
            96 if self.wait(0.6) => {
                let want = self.file_for_keys.map(|f| app.node_path(f));
                self.check(
                    "⌥⌘C, pressed on the keyboard, copies the path of the file under the pointer",
                    want.is_some() && copied() == want,
                    format!("{:?}", copied().as_deref().map(|s| shorten(s, 60))),
                );
                forget_copied();
                let cell = self.file_for_keys.and_then(|f| hover_cell(app, f));
                self.point_at(app, cell);
                self.check(
                    "⌘C is pressed on the keyboard",
                    crate::platform::press_key(Key::C, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 97: a check pastes nothing: it has the path where a file would
            // go; ⌘↓ over a folder of its own
            97 if self.wait(0.6) => {
                let want = self.file_for_keys.map(|f| app.node_path(f));
                self.check(
                    "⌘C, pressed on the keyboard, gives a check the path",
                    want.is_some() && copied() == want,
                    format!("{:?}", copied().as_deref().map(|s| shorten(s, 60))),
                );
                let folder = (0..app.cells.len()).rev().find_map(|i| {
                    let n = app.cells[i].node?;
                    (
                        // not the folder the view is in
                        Some(n) != app.current
                            && app.arena.nodes[n as usize].is_dir
                            && app.arena.nodes[n as usize].first_child.is_some()
                    )
                    .then_some(i)
                });
                self.folder_for_keys = folder.and_then(|i| app.cells[i].node);
                self.point_at(app, folder);
                self.check(
                    "⌘↓ is pressed on the keyboard",
                    crate::platform::press_key(Key::Down, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 98: in it; back, and a search in the field, for Esc to clear
            98 if self.wait(0.6) && app.zoom.is_none() => {
                self.check(
                    "⌘↓, pressed on the keyboard, goes into the folder under the pointer",
                    self.folder_for_keys.is_some() && app.current == self.folder_for_keys,
                    format!(
                        "view is {:?}, expected {:?}",
                        app.current, self.folder_for_keys
                    ),
                );
                app.go_back();
                self.check(
                    "⌘F is pressed on the keyboard",
                    crate::platform::press_key(Key::F, true, false, false),
                    "no window to send it to",
                );
                app.focus_search = true;
                app.search_query = "e".into();
                self.bump();
            }
            // 99: Esc in the field
            99 if self.wait(0.6) && app.zoom.is_none() => {
                self.check(
                    "⌘F gives the search field the focus",
                    search_focused(app, ctx),
                    "",
                );
                self.check(
                    "Esc is pressed on the keyboard",
                    crate::platform::press_key(Key::Escape, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 100: the search is gone, the focus is kept; Esc once more
            100 if self.wait(0.6) => {
                self.check(
                    "Esc, pressed on the keyboard, clears the search and keeps the focus",
                    app.search_query.is_empty() && search_focused(app, ctx),
                    format!(
                        "query {:?}, focus {}",
                        app.search_query,
                        search_focused(app, ctx)
                    ),
                );
                self.check(
                    "Esc is pressed again",
                    crate::platform::press_key(Key::Escape, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 101: out of the field; the space bar over the file
            101 if self.wait(0.6) => {
                self.check(
                    "Esc again leaves the search field",
                    !search_focused(app, ctx),
                    "",
                );
                let cell = self.file_for_keys.and_then(|f| hover_cell(app, f));
                self.point_at(app, cell);
                self.check(
                    "the space bar is pressed on the keyboard",
                    crate::platform::press_key(Key::Space, false, false, false),
                    "no window to send it to",
                );
                self.mark = Instant::now();
                self.phase = 102;
            }
            // 102: asked for; on to the end of the run
            102 if self.wait(0.6) => {
                self.check(
                    "the space bar, pressed on the keyboard, asks for Quick Look",
                    app.status.as_ref().is_some_and(|(s, _)| s == "Quick Look"),
                    format!("{:?}", app.status.as_ref().map(|(s, _)| s.as_str())),
                );
                self.mark = Instant::now();
                self.phase = 110;
            }
            // 103–109 (in a window only): the menu bar. Its shape; an item
            // chosen as a click on it would choose it; and keys that the menu
            // carries, sent the way the keyboard sends them — which must
            // change things once, not twice
            103 if self.wait(0.5) => {
                let outline = crate::menu::outline();
                let tops: Vec<&str> = outline.iter().map(|(t, _)| t.as_str()).collect();
                self.check(
                    "the menu bar has snout, File, Edit, View, Window and Help",
                    tops == ["snout", "File", "Edit", "View", "Window", "Help"],
                    format!("{tops:?}"),
                );
                let view = outline
                    .iter()
                    .find(|(t, _)| t == "View")
                    .map(|(_, items)| items.clone());
                self.check(
                    "View holds the view options of the … menu",
                    view.as_deref().is_some_and(|items| {
                        [
                            "Show Files",
                            "Show Free Space",
                            "Show Sidebar",
                            "Appearance",
                            "Theme",
                            "Merge Items Smaller Than",
                            "Enter Full Screen",
                        ]
                        .iter()
                        .all(|want| items.iter().any(|t| t == want))
                    }),
                    format!("{view:?}"),
                );
                self.sidebar_before = Some(app.sidebar_hidden);
                self.check(
                    "the menu's Show Sidebar is chosen",
                    crate::menu::click("Show Sidebar"),
                    "no such item",
                );
                self.bump();
            }
            // 104: the sidebar changed by it — and ⌃⌘S, which the menu carries
            104 if self.wait(0.5) => {
                self.check(
                    "choosing Show Sidebar in the menu hides the sidebar, or shows it",
                    self.sidebar_before == Some(!app.sidebar_hidden),
                    format!(
                        "hidden is {}, was {:?}",
                        app.sidebar_hidden, self.sidebar_before
                    ),
                );
                self.sidebar_before = Some(app.sidebar_hidden);
                self.check(
                    "⌃⌘S is pressed on the keyboard",
                    crate::platform::press_key(Key::S, true, false, true),
                    "no window to send it to",
                );
                self.bump();
            }
            // 105: changed once — by the menu, which takes the key before the
            // window does, or by the window: by neither both nor none. ⌘R next
            105 if self.wait(0.6) => {
                self.check(
                    "⌃⌘S, pressed on the keyboard, changes the sidebar once",
                    self.sidebar_before == Some(!app.sidebar_hidden),
                    format!(
                        "hidden is {}, was {:?}",
                        app.sidebar_hidden, self.sidebar_before
                    ),
                );
                self.check(
                    "⌘R is pressed on the keyboard",
                    crate::platform::press_key(Key::R, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 106: read in again; then the search field is given the
            // keyboard, for the menu's Copy
            106 if self.wait(0.6) => {
                self.check(
                    "⌘R, pressed on the keyboard, reads the location in again",
                    app.status
                        .as_ref()
                        .is_some_and(|(s, _)| s.starts_with("Scanned")),
                    format!("{:?}", app.status.as_ref().map(|(s, _)| s.as_str())),
                );
                // the tree has read the files put back in again since
                self.restored.clear();
                self.check(
                    "⌘F is pressed on the keyboard",
                    crate::platform::press_key(Key::F, true, false, false),
                    "no window to send it to",
                );
                app.focus_search = true;
                app.search_query = "abc".into();
                self.bump();
            }
            // 107: the field has the keyboard, the menu's Copy is alive and
            // carries its key; Select All first
            107 if self.wait(0.6) => {
                self.check(
                    "⌘F gives the search field the focus",
                    search_focused(app, ctx),
                    "",
                );
                self.check(
                    "the menu's Copy is alive while a field has the keyboard",
                    crate::menu::enabled(crate::menu::Action::Copy),
                    "",
                );
                self.check(
                    "⌘A is pressed on the keyboard",
                    crate::platform::press_key(Key::A, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 108: then ⌘C
            108 if self.wait(0.5) => {
                forget_copied();
                self.check(
                    "⌘C is pressed on the keyboard",
                    crate::platform::press_key(Key::C, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 109: the field's text — "abc", and no path — went to the
            // check; on to the end of the run
            109 if self.wait(0.6) => {
                self.check(
                    "⌘A and ⌘C with the search field focused copy the field's text, as the menu's Edit items ask",
                    copied().as_deref() == Some("abc"),
                    format!("{:?}", copied()),
                );
                app.search_query.clear();
                if let Some(id) = app.search_box {
                    ctx.memory_mut(|m| m.surrender_focus(id));
                }
                self.mark = Instant::now();
                self.phase = 150;
            }
            // 80–82: the location is read again, then removed — the tree
            // either leaves behind must be gone
            80 if self.wait(1.0) => {
                self.before = Before::of(app, self.put_back_since());
                let rid = self.before.as_ref().map_or(0, |b| b.rid);
                println!("[selftest] RESCAN");
                app.rescan_root(rid);
                self.bump();
            }
            81 if self.wait(1.5) && !app.any_scanning() => {
                self.verify_rescan(app);
                let rid = app.roots.first().map_or(0, |r| r.rid);
                println!("[selftest] REMOVE location");
                app.remove_root(rid);
                self.bump();
            }
            82 if self.wait(1.0) => {
                self.verify_removed(app);
                if self.windowed {
                    // with the verdict out, the window is closed as a person
                    // closes it, and that must end the program
                    self.end_by_closing();
                } else {
                    self.finish(ctx);
                }
            }
            // 110–116 (in a window only): the keyboard over the map — Tab, the
            // arrow keys, the space bar and Tab again, pressed on the keyboard
            110 if self.wait(0.6) => {
                let keyed = crate::menu::keyed();
                self.check(
                    "while a check runs in a window, no item of the menu bar answers a key",
                    keyed.is_empty(),
                    format!("{keyed:?}"),
                );
                self.check(
                    "Tab is pressed on the keyboard",
                    crate::platform::press_key(Key::Tab, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            111 if self.wait(0.6) => {
                self.kb_from = keyboard_stop(app);
                self.check(
                    "Tab, pressed on the keyboard, brings the keyboard to the map",
                    app.keyboard.is_some()
                        && self.kb_from.is_some()
                        && app.focus_node == self.kb_from.map(|s| s.node),
                    format!("{:?}", self.kb_from.map(|s| s.node)),
                );
                self.check(
                    "→ is pressed on the keyboard",
                    crate::platform::press_key(Key::Right, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            112 if self.wait(0.6) => {
                let went = keyboard_stop(app);
                self.check_arrow(
                    app,
                    went,
                    Dir::Right,
                    "→, pressed on the keyboard, moves to the nearest cell on the right, or stays at the edge",
                );
                self.kb_from = went;
                // The keyboard goes where a cell lies to its right, so that a
                // key that moves it can be seen to: onto the cell → reached
                // when that is one, else onto the first that is
                let right = |s: &Stop| layout::neighbour(&app.cells, *s, Dir::Right).is_some();
                let spot = went
                    .filter(|w| right(w))
                    .or_else(|| layout::stops(&app.cells).find(right));
                if let Some(s) = spot {
                    app.keyboard_to(s.node);
                }
                self.kb_from = keyboard_stop(app);
                // a key that is not the run's — → again, as a hand on the
                // keyboard would send it between the two: the same key, the
                // hardest to tell from the run's own
                self.check(
                    "→ again is handed to the window, not in the run's name",
                    crate::platform::stray_key(Key::Right, false),
                    "no window to send it to",
                );
                self.bump();
            }
            // 113: that key reached no frame and moved nothing; then the run's
            // own → from the same cell, and its ←
            113 if self.wait(0.2) && self.between_arrows == 0 => {
                let down = kept_out_of("ArrowRight down");
                let up = kept_out_of("ArrowRight up");
                self.check(
                    "a key that is not the run's, handed to the window between two of its own, reaches no frame",
                    down >= 1 && up >= 1,
                    format!(
                        "of its two events, {} reached a frame",
                        usize::from(down == 0) + usize::from(up == 0)
                    ),
                );
                self.check(
                    "and nothing of it is read: the keyboard rests where it was put",
                    app.keyboard.is_some()
                        && keyboard_stop(app).map(|s| s.node) == self.kb_from.map(|s| s.node),
                    format!(
                        "the keyboard is on {:?}, it was put on {:?}",
                        keyboard_stop(app).map(|s| s.node),
                        self.kb_from.map(|s| s.node)
                    ),
                );
                self.check(
                    "→ is pressed on the keyboard",
                    crate::platform::press_key(Key::Right, false, false, false),
                    "no window to send it to",
                );
                self.between_arrows = 1;
                self.mark = Instant::now();
            }
            113 if self.wait(0.6) && self.between_arrows == 1 => {
                let went = keyboard_stop(app);
                self.check_arrow(
                    app,
                    went,
                    Dir::Right,
                    "→, pressed on the keyboard, moves from a cell with one to its right onto the nearest one",
                );
                self.kb_from = went;
                self.check(
                    "← is pressed on the keyboard",
                    crate::platform::press_key(Key::Left, false, false, false),
                    "no window to send it to",
                );
                self.between_arrows = 2;
                self.mark = Instant::now();
            }
            113 if self.wait(0.6) && self.between_arrows == 2 => {
                let went = keyboard_stop(app);
                self.check_arrow(
                    app,
                    went,
                    Dir::Left,
                    "←, pressed on the keyboard, moves to the nearest cell on the left, or stays at the edge",
                );
                self.kb_from = went;
                self.check(
                    "↑ is pressed on the keyboard",
                    crate::platform::press_key(Key::Up, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            114 if self.wait(0.6) => {
                let went = keyboard_stop(app);
                self.check_arrow(
                    app,
                    went,
                    Dir::Up,
                    "↑, pressed on the keyboard, moves to the nearest cell above, or stays at the edge",
                );
                self.check(
                    "the space bar is pressed on the keyboard",
                    crate::platform::press_key(Key::Space, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            115 if self.wait(0.6) => {
                self.check(
                    "the space bar, with the keyboard on the map, asks for Quick Look",
                    app.status.as_ref().is_some_and(|(s, _)| s == "Quick Look"),
                    format!("{:?}", app.status.as_ref().map(|(s, _)| s.as_str())),
                );
                self.check(
                    "Tab is pressed on the keyboard once more",
                    crate::platform::press_key(Key::Tab, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            116 if self.wait(0.6) => {
                self.check(
                    "Tab again, pressed on the keyboard, takes it away from the map",
                    app.keyboard.is_none(),
                    format!("{:?}", app.keyboard),
                );
                self.mark = Instant::now();
                self.phase = 117;
            }
            // 117–122 (in a window only): ⌘⌫ on the keyboard's cell asks before
            // moving it to the Trash, and the dialog is answered from the
            // keyboard — really, where the file is the test's own. It dwells
            // on each button for a screenshot of the ring
            117 if self.wait(0.6) => {
                // the keyboard goes where a file is, as the pointer was put
                // before; no field is left holding it
                let f = visible_file(app);
                self.kb_file = f;
                // no field is left holding the keyboard
                leave_everything(app, ctx);
                if let Some(f) = f {
                    app.keyboard_to(f);
                }
                self.check(
                    "the keyboard rests on a file, for ⌘⌫",
                    f.is_some() && app.keyboard_node() == f,
                    format!("file {f:?}, keyboard {:?}", app.keyboard_node()),
                );
                self.check(
                    "⌘⌫ is pressed on the keyboard",
                    crate::platform::press_key(Key::Backspace, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            118 if self.wait(0.6) => {
                self.check(
                    "⌘⌫, pressed on the keyboard, asks before moving to the Trash",
                    self.kb_file.is_some_and(|f| app.confirm_trash == Some(f)),
                    format!("{:?}", app.confirm_trash),
                );
                self.check(
                    "the keyboard starts on Cancel, where the way forward cannot be undone",
                    app.answer == Some(false),
                    format!("{:?}", app.answer),
                );
                println!("[selftest] SHOT answer");
                self.bump();
            }
            119 if self.wait(2.0) => {
                self.check(
                    "the question waits",
                    self.kb_file.is_some_and(|f| app.confirm_trash == Some(f))
                        && app.answer == Some(false),
                    format!("{:?} on {:?}", app.confirm_trash, app.answer),
                );
                self.check(
                    "Tab is pressed on the keyboard",
                    crate::platform::press_key(Key::Tab, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            120 if self.wait(0.6) => {
                self.check(
                    "Tab, pressed on the keyboard, moves it onto Move to Trash",
                    self.kb_file.is_some_and(|f| app.confirm_trash == Some(f))
                        && app.answer == Some(true),
                    format!("{:?}", app.answer),
                );
                println!("[selftest] SHOT answer-move");
                self.bump();
            }
            121 if self.wait(2.0) => {
                self.check(
                    "the question still waits",
                    self.kb_file.is_some_and(|f| app.confirm_trash == Some(f))
                        && app.answer == Some(true),
                    format!("{:?} on {:?}", app.confirm_trash, app.answer),
                );
                self.under_temp = root_under_temp(app);
                let (key, name) = if let (true, Some(f)) = (self.under_temp, self.kb_file) {
                    self.remember_trash(app, f);
                    (Key::Enter, "Enter (on Move to Trash)")
                } else {
                    (
                        Key::Escape,
                        "Escape (the file is not under the temp folder, so it must stay)",
                    )
                };
                println!("[selftest] KEY {name}");
                self.check(
                    "the answer is pressed on the keyboard",
                    crate::platform::press_key(key, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            122 if self.wait(0.8) => {
                self.check(
                    "the trash dialog is answered from the keyboard",
                    self.kb_file.is_some() && app.confirm_trash.is_none(),
                    "",
                );
                if self.under_temp {
                    self.verify_delete(app);
                    self.check(
                        "the keyboard stays on the map when its own cell leaves",
                        app.keyboard.is_some() && app.keyboard_node() != self.kb_file,
                        format!("{:?}", app.keyboard),
                    );
                } else {
                    self.check(
                        "Escape, pressed on the keyboard, keeps the file",
                        self.kb_file
                            .is_some_and(|f| !app.arena.nodes[f as usize].dead),
                        "",
                    );
                }
                self.mark = Instant::now();
                self.phase = 123;
            }
            // 123–135 (in a window only): the context menu from the keyboard —
            // ⌃⏎, ↓, ↑, Enter, Esc — and the keys of the two items that had
            // none, pressed as the keyboard presses them
            123 if self.wait(0.6) => {
                self.kb_node = folder_for_menu(app);
                self.view_at_jump = None;
                if let Some(f) = self.kb_node {
                    app.jump_to(f);
                }
                self.check(
                    "a folder with something in it is on the map, for its menu",
                    self.kb_node.is_some(),
                    "none",
                );
                self.bump();
            }
            124 if self.wait(0.6) && app.zoom.is_none() => {
                self.view_at_jump = Some(app.current);
                self.check(
                    "the keyboard rests on that folder",
                    self.kb_node.is_some() && app.keyboard_node() == self.kb_node,
                    format!("keyboard {:?}", app.keyboard_node()),
                );
                self.check(
                    "⌃⏎ is pressed on the keyboard",
                    crate::platform::press_keys(Key::Enter, false, false, true, false),
                    "no window to send it to",
                );
                self.bump();
            }
            125 if self.wait(0.6) => {
                self.check(
                    "⌃⏎, pressed on the keyboard, opens the menu of the keyboard's cell",
                    self.kb_node
                        .is_some_and(|f| app.menu.as_ref().map(|m| m.node) == Some(f)),
                    format!("menu for {:?}", app.menu.as_ref().map(|m| m.node)),
                );
                self.check(
                    "the menu's first item is the one lit",
                    app.menu_on == Some(0),
                    format!("{:?}", app.menu_on),
                );
                println!("[selftest] SHOT menu-keys");
                self.bump();
            }
            126 if self.wait(2.0) => {
                self.check(
                    "the menu waits",
                    app.menu.is_some() && app.menu_on == Some(0),
                    format!("{:?}", app.menu_on),
                );
                self.check(
                    "↓ is pressed on the keyboard",
                    crate::platform::press_key(Key::Down, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            127 if self.wait(0.6) => {
                self.check(
                    "↓, pressed on the keyboard, moves onto the next item",
                    app.menu_on == Some(1),
                    format!("{:?}", app.menu_on),
                );
                self.check(
                    "↑ is pressed on the keyboard",
                    crate::platform::press_key(Key::Up, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            128 if self.wait(0.6) => {
                self.check(
                    "↑, pressed on the keyboard, moves back",
                    app.menu_on == Some(0),
                    format!("{:?}", app.menu_on),
                );
                println!("[selftest] KEY Enter (on Zoom in)");
                self.check(
                    "Enter is pressed on the keyboard",
                    crate::platform::press_key(Key::Enter, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            129 if self.wait(0.6) && app.zoom.is_none() => {
                self.check(
                    "Enter on Zoom in enters the folder, the keyboard on its largest item",
                    app.menu.is_none()
                        && app.current == self.kb_node
                        && app.keyboard.is_some()
                        && app.keyboard_node() != self.kb_node,
                    format!("view {:?}, keyboard {:?}", app.current, app.keyboard_node()),
                );
                self.check(
                    "Esc is pressed on the keyboard",
                    crate::platform::press_key(Key::Escape, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            130 if self.wait(0.6) && app.zoom.is_none() => {
                self.check(
                    "Esc leaves it, the keyboard back on the folder",
                    app.current == self.view_at_jump.flatten()
                        && app.keyboard_node() == self.kb_node,
                    format!("view {:?}, keyboard {:?}", app.current, app.keyboard_node()),
                );
                self.check(
                    "⌘2 is pressed on the keyboard",
                    crate::platform::press_key(Key::Num2, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            131 if self.wait(0.8) => {
                self.check(
                    "⌘2, pressed on the keyboard, lists the keyboard's cell",
                    app.list_view.as_ref().map(|l| l.node) == self.kb_node,
                    format!("list of {:?}", app.list_view.as_ref().map(|l| l.node)),
                );
                self.check(
                    "Esc is pressed on the keyboard",
                    crate::platform::press_key(Key::Escape, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            132 if self.wait(0.6) => {
                self.check("Esc closes it", app.list_view.is_none(), "");
                self.check(
                    "⇧⌘R is pressed on the keyboard",
                    crate::platform::press_keys(Key::R, true, false, false, true),
                    "no window to send it to",
                );
                self.bump();
            }
            133 if self.wait(0.6) => {
                let status = app.status.as_ref().map(|(s, _)| s.as_str());
                self.check(
                    "⇧⌘R, pressed on the keyboard, shows the cell in the Finder — which a check only says — and is no rescan",
                    status == Some("Reveal"),
                    format!("{status:?}"),
                );
                self.check(
                    "⌃⏎ is pressed on the keyboard",
                    crate::platform::press_keys(Key::Enter, false, false, true, false),
                    "no window to send it to",
                );
                self.bump();
            }
            134 if self.wait(0.6) => {
                self.check(
                    "⌃⏎ opens the menu again, its first item lit",
                    self.kb_node
                        .is_some_and(|f| app.menu.as_ref().map(|m| m.node) == Some(f))
                        && app.menu_on == Some(0),
                    format!("{:?}", app.menu_on),
                );
                self.check(
                    "Esc is pressed on the keyboard",
                    crate::platform::press_key(Key::Escape, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            135 if self.wait(0.6) => {
                self.check(
                    "Esc, pressed on the keyboard, closes the menu without choosing",
                    app.menu.is_none()
                        && app.list_view.is_none()
                        && app.confirm_trash.is_none()
                        && app.keyboard_node() == self.kb_node,
                    format!(
                        "menu for {:?}, keyboard {:?}",
                        app.menu.as_ref().map(|m| m.node),
                        app.keyboard_node()
                    ),
                );
                self.bump();
            }
            // 136–148 (in a window only): the Contents window from the keyboard —
            // ⌘2, ↓, ↑, Tab, Enter, ⌘F, a letter typed, Esc — pressed as the
            // keyboard presses them
            136 if self.wait(0.6) => {
                let folder = folder_for_list(app);
                self.list_node = folder;
                if let Some(f) = folder {
                    app.jump_to(f);
                }
                self.check(
                    "a folder with rows to walk is on the map",
                    folder.is_some(),
                    "none",
                );
                self.bump();
            }
            137 if self.wait(0.8) && app.zoom.is_none() => {
                self.list_view0 = app.current;
                self.check(
                    "the keyboard rests on that folder",
                    self.list_node.is_some() && app.keyboard_node() == self.list_node,
                    format!("keyboard {:?}", app.keyboard_node()),
                );
                self.check(
                    "⌘2 is pressed on the keyboard",
                    crate::platform::press_key(Key::Num2, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            138 if self.wait(0.7) => {
                let (on, keys, rows, _) = list_keys(app);
                self.list_total = rows;
                self.check(
                    "⌘2, pressed on the keyboard, lists the folder with nothing lit",
                    app.list_view.as_ref().map(|l| l.node) == self.list_node
                        && on.is_none()
                        && keys == ListKeys::Nowhere
                        && rows >= 12,
                    format!(
                        "list of {:?}, lit {on:?}, keys {keys:?}, {rows} rows",
                        app.list_view.as_ref().map(|l| l.node)
                    ),
                );
                self.check(
                    "↓ is pressed on the keyboard",
                    crate::platform::press_key(Key::Down, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            139 if self.wait(0.5) => {
                let (on, keys, _, _) = list_keys(app);
                self.check(
                    "↓, pressed on the keyboard, lights the first row",
                    on == Some(0) && keys == ListKeys::Rows,
                    format!("lit {on:?}, keys {keys:?}"),
                );
                self.check(
                    "↓ is pressed on the keyboard",
                    crate::platform::press_key(Key::Down, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            140 if self.wait(0.5) => {
                let (on, keys, _, _) = list_keys(app);
                self.check(
                    "and again: the row under it",
                    on == Some(1) && keys == ListKeys::Rows,
                    format!("lit {on:?}, keys {keys:?}"),
                );
                println!("[selftest] SHOT list-keys");
                self.bump();
            }
            141 if self.wait(2.2) => {
                self.check(
                    "↑ is pressed on the keyboard",
                    crate::platform::press_key(Key::Up, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            142 if self.wait(0.5) => {
                let (on, _, _, _) = list_keys(app);
                self.check(
                    "↑, pressed on the keyboard, moves back up",
                    on == Some(0),
                    format!("lit {on:?}"),
                );
                self.check(
                    "Tab is pressed on the keyboard",
                    crate::platform::press_key(Key::Tab, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            143 if self.wait(0.5) => {
                let (_, keys, _, _) = list_keys(app);
                self.check(
                    "Tab, pressed on the keyboard, goes on to the Name header",
                    keys == ListKeys::Name,
                    format!("keys {keys:?}"),
                );
                self.check(
                    "Enter is pressed on the keyboard",
                    crate::platform::press_key(Key::Enter, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            144 if self.wait(0.5) => {
                let (_, _, rows, _) = list_keys(app);
                let sorted = app.list_view.as_ref().is_some_and(|l| {
                    let names: Vec<String> = l
                        .shown()
                        .iter()
                        .map(|&k| app.arena.nodes[k as usize].name.to_lowercase())
                        .collect();
                    names.windows(2).all(|w| w[0] <= w[1]) && l.sort == ListSort::Name
                });
                self.check(
                    "Enter, pressed on the keyboard, sorts by name",
                    sorted && rows == self.list_total,
                    format!(
                        "{rows} rows, sort {:?}",
                        app.list_view.as_ref().map(|l| l.sort)
                    ),
                );
                self.check(
                    "⌘F is pressed on the keyboard",
                    crate::platform::press_key(Key::F, true, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            145 if self.wait(0.6) => {
                let id = app.list_view.as_ref().and_then(|l| l.filter_id);
                self.check(
                    "⌘F, pressed on the keyboard, gives the window's filter the keyboard",
                    id.is_some() && ctx.memory(|m| m.focused()) == id,
                    format!("filter {id:?}, focus {:?}", ctx.memory(|m| m.focused())),
                );
                self.check(
                    "the letter S is typed on the keyboard",
                    crate::platform::press_key(Key::S, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            146 if self.wait(0.6) => {
                let (_, _, rows, _) = list_keys(app);
                let (filter, all) = match app.list_view.as_ref() {
                    Some(l) => (
                        l.filter.clone(),
                        l.shown().iter().all(|&k| {
                            app.arena.nodes[k as usize]
                                .name
                                .to_lowercase()
                                .contains('s')
                        }),
                    ),
                    None => (String::new(), false),
                };
                self.check(
                    "a letter typed on the keyboard filters the rows",
                    filter == "s" && all && rows >= 1 && rows < self.list_total,
                    format!("filter {filter:?}, {rows} rows"),
                );
                self.check(
                    "Esc is pressed on the keyboard",
                    crate::platform::press_key(Key::Escape, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            147 if self.wait(0.6) => {
                let id = app.list_view.as_ref().and_then(|l| l.filter_id);
                let (_, _, rows, _) = list_keys(app);
                self.check(
                    "Esc, pressed on the keyboard, clears the filter first: the window stays, its rows back, the keyboard still in the filter",
                    app.list_view.is_some()
                        && app.list_view.as_ref().is_some_and(|l| l.filter.is_empty())
                        && rows == self.list_total
                        && id.is_some()
                        && ctx.memory(|m| m.focused()) == id,
                    format!("{rows} rows"),
                );
                self.check(
                    "Esc is pressed on the keyboard",
                    crate::platform::press_key(Key::Escape, false, false, false),
                    "no window to send it to",
                );
                self.bump();
            }
            148 if self.wait(0.7) => {
                self.check(
                    "Esc, pressed once more, closes the window — and only the window",
                    app.list_view.is_none() && app.current == self.list_view0,
                    format!(
                        "list {:?}, view {:?}",
                        app.list_view.as_ref().map(|l| l.node),
                        app.current
                    ),
                );
                self.mark = Instant::now();
                // on to the keyboard's walk through the window, and after it
                // back to the menu bar
                self.phase = WINDOW_WALK_FROM;
            }
            // 160–179 (in a window only): the keyboard's walk through the
            // window — `window_walk_step`
            WINDOW_WALK_FROM..=WINDOW_WALK_TO if self.wait(0.4) => {
                if let Some(next) = self.window_walk_step(ctx, app, self.phase - WINDOW_WALK_FROM) {
                    self.mark = Instant::now();
                    self.phase = if next >= WINDOW_WALK_STEPS {
                        103
                    } else {
                        WINDOW_WALK_FROM + next
                    };
                }
            }
            // 150–159: a scan that waits — `waiting_scan_step` — then on to
            // the end of the run
            150..=159 if self.queue.is_empty() => {
                if let Some(next) = self.waiting_scan_step(ctx, app, self.phase - 150) {
                    self.mark = Instant::now();
                    self.phase = if next >= WAITING_STEPS {
                        80
                    } else {
                        150 + next
                    };
                }
            }
            // 83: waiting for the close to arrive — nothing left to do
            _ => {}
        }
        // what the next key comes to: the interface, and the map, as this
        // frame leaves it
        if self.windowed && !came {
            self.was = key_state(ctx, app);
            self.map_now = MapState {
                laid_out: app.layouts,
                rect: app.layout_rect,
                cells: app.cells.len(),
                keyboard: app.keyboard,
            };
            // a key pressed since the map was last kept for one: kept as the
            // frame that pressed it leaves it, for a check on it that fails
            let pressed_at = KEY_SENT.with(|k| k.borrow().as_ref().map(|(_, _, at, _)| *at));
            if pressed_at.is_some() && pressed_at != self.kept_at {
                self.kept_at = pressed_at;
                self.map_then = Some(self.map_now);
            }
        }
        if self.keys_lost {
            println!(
                "[selftest] a key pressed on the keyboard was not seen: the checks after it, which wait on the keys, are not made"
            );
            self.finish(ctx);
        }
    }

    /// One arrow key's verdict: where it went from `kb_from`, or that it
    /// stayed at an edge.
    fn check_arrow(&mut self, app: &App, went: Option<Stop>, dir: Dir, name: &'static str) {
        match self.kb_from {
            Some(came) => {
                let verdict = step_sound(app, came, went, dir);
                self.check(name, verdict.is_ok(), verdict.err().unwrap_or_default());
            }
            None => self.check(name, false, "the keyboard was not on the map"),
        }
    }

    /// The digits of the font the sizes are set in are all one width, as
    /// the interface itself lays them out — whichever face it ended up
    /// with: the system's, made tabular at start-up, or the embedded one.
    fn check_digits(&mut self, ctx: &egui::Context) {
        let width = |text: &str| {
            let id = egui::FontId::new(
                13.0,
                egui::FontFamily::Name(crate::theme::FAMILY_NUM.into()),
            );
            ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), id, egui::Color32::WHITE))
                .size()
                .x
        };
        let reference = width("8888");
        let all = [
            "0000", "1111", "2222", "3333", "4444", "5555", "6666", "7777", "9999",
        ]
        .iter()
        .all(|t| width(t) == reference);
        self.check(
            "the digits of the sizes' font are all one width, as the interface lays them out",
            all && reference > 0.0,
            format!("{reference} pt for 8888"),
        );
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
                human_count(u64::from(n.dirs)),
                shorten(&r.path.display().to_string(), 60)
            );
        }
        self.check(
            "map has cells",
            !app.cells.is_empty(),
            format!("{} cells", app.cells.len()),
        );
        // the tree is a folder, not a whole disk: its map is only what was scanned
        let free_cells = app.cells.iter().filter(|c| c.free).count();
        self.check(
            "a folder's map shows no free space",
            free_cells == 0,
            format!("{free_cells} free-space cells"),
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
        if !root_under_temp(app) {
            println!(
                "[selftest] DELETE skipped (root is not under {})",
                std::env::temp_dir().display()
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
        let id = file_id(std::path::Path::new(&path));
        let moved_from = now_ms();
        match super::move_to_trash(std::path::Path::new(&path)) {
            Ok(()) => {
                println!(
                    "[selftest] DELETE trash '{}' ({})",
                    shorten(&name, 40),
                    human_size(size)
                );
                app.remove_node(i);
                self.trashed = Some((name, parent.unwrap_or_default()));
                self.trashed_size = size;
                self.trash_facts =
                    id.map(|id| (id, moved_from.saturating_sub(500), now_ms() + 500));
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
            .get(&app.arena.nodes, parent)
            .is_some_and(|p| {
                app.arena
                    .child_list(p)
                    .iter()
                    .any(|&c| app.arena.nodes[c as usize].name == *name)
            });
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
        self.put_back();
    }

    /// The files put back on disk since the tree was read: how many, and
    /// how big they are together.
    fn put_back_since(&self) -> Option<(u64, u64)> {
        (!self.restored.is_empty())
            .then(|| (self.restored.len() as u64, self.restored.iter().sum()))
    }

    /// Note down the file `node` that is about to be moved to the Trash by
    /// its own key, so that the move can be verified and undone.
    fn remember_trash(&mut self, app: &App, node: u32) {
        let path = app.node_path(node);
        self.trashed_size = app.arena.nodes[node as usize].size;
        self.trashed = Some((
            app.arena.nodes[node as usize].name.clone(),
            std::path::Path::new(&path)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_default(),
        ));
        // the key is a few frames away; put_back widens the end
        self.trash_facts = file_id(std::path::Path::new(&path))
            .map(|id| (id, now_ms().saturating_sub(500), now_ms() + 1500));
        self.view_before_delete = Some(app.current);
    }

    /// Undo the move once it has been verified, so no demo file is left in
    /// the Trash. Not a check on the app: a failure is only reported.
    fn put_back(&mut self) {
        let (Some((name, parent)), Some((id, from, to))) =
            (self.trashed.take(), self.trash_facts.take())
        else {
            return;
        };
        let moved = from..now_ms().max(to) + 500;
        let to = parent.join(&name);
        match take_back(&name, id, moved, &to) {
            Ok(()) => {
                println!("[selftest] put '{name}' back from the Trash");
                self.restored.push(self.trashed_size);
            }
            Err(e) => println!(
                "[selftest] NOTE '{name}' stays in the Trash ({e}); empty the Trash to get rid of it"
            ),
        }
    }

    // -- offscreen pass ------------------------------------------------------
    //
    // Called once per frame, before the frame runs: it checks what the
    // previous input did and returns the input for the frame about to run.

    pub fn drive(
        &mut self,
        ctx: &egui::Context,
        app: &mut App,
    ) -> (Vec<egui::Event>, egui::Modifiers) {
        self.frames += 1;
        if self.start.elapsed() > RUN_LIMIT {
            self.check("timeout", false, "the run exceeded 180s");
            self.conclude();
        }
        if self.settled_at.is_none() {
            if app.roots.is_empty() {
                // a folder that cannot be scanned shows an error instead of a root
                if self.start.elapsed() > Duration::from_secs(2) {
                    let why = app
                        .error
                        .as_ref()
                        .map(|e| e.0.as_str())
                        .unwrap_or("nothing was scanned");
                    self.check("scan finished", false, why);
                    self.conclude();
                }
            } else if app
                .roots
                .iter()
                .all(|r| !matches!(r.status, RootStatus::Scanning))
            {
                self.settled_at = Some(Instant::now());
            }
        }
        let settled = self
            .settled_at
            .is_some_and(|t| t.elapsed() >= Duration::from_millis(300));
        let primary = egui::PointerButton::Primary;
        let none = egui::Modifiers::NONE;
        let at =
            |app: &App, want: Option<u32>| format!("view is {:?}, expected {want:?}", app.current);

        match self.phase {
            // 0: wait for the scan, report
            0 if settled && (self.wait(5.0) || app.sys_fonts.is_some()) => {
                self.check_digits(ctx);
                self.report(app);
                self.bump();
            }
            // 1: click the name band of the biggest folder
            1 if self.wait(0.2) => {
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
                match best.and_then(|b| cell_point(app, b).map(|p| (b, p))) {
                    Some((b, p)) => {
                        println!(
                            "[selftest] CLICK '{}' ({})",
                            app.arena.nodes[b as usize].name,
                            human_size(app.arena.nodes[b as usize].size)
                        );
                        self.entered = Some(b);
                        self.click_at(p, primary, 1);
                        self.bump();
                    }
                    None => {
                        self.check("click zooms into a folder", false, "no folder on screen");
                        self.conclude();
                    }
                }
            }
            // 2: the click zoomed in; then type into the search field
            2 if self.wait(0.7) => {
                self.check(
                    "click zooms into a folder",
                    app.current == self.entered,
                    at(app, self.entered),
                );
                self.check("zoom animation ends", app.zoom.is_none(), "");
                match super::hotspot("search", 0) {
                    Some(r) => {
                        self.click_at(r.center(), primary, 1);
                        let q = search_query(app, self.entered.unwrap_or_default());
                        println!("[selftest] TYPE {q:?} into the search field");
                        self.after(4, egui::Event::Text(q));
                        self.bump();
                    }
                    None => {
                        self.check(
                            "typing in the search field searches",
                            false,
                            "no search field on screen",
                        );
                        self.conclude();
                    }
                }
            }
            // 3: typing searched; then erase the query with Backspace
            3 if self.wait(0.6) => {
                let q = app.search_query.clone();
                self.check(
                    "typing in the search field searches",
                    app.matcher.is_some()
                        && !app.search_results.is_empty()
                        && q.chars().count() == 1,
                    format!("query {q:?}: {} results", app.search_results.len()),
                );
                println!("[selftest] KEY Backspace (in the search field)");
                self.key(egui::Key::Backspace, none);
                self.bump();
            }
            // 4: the query is gone and the view did not move; then ⌘[ while the field still has the focus
            4 if self.wait(0.5) => {
                self.check(
                    "erasing the query clears the search",
                    app.search_query.is_empty() && app.matcher.is_none(),
                    format!(
                        "query {:?}, matcher {}",
                        app.search_query,
                        app.matcher.is_some()
                    ),
                );
                println!("[selftest] KEY ⌘[ (the search field still has the focus)");
                self.key(egui::Key::OpenBracket, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 5: ⌘[ went back; then Esc leaves the field
            5 if self.wait(0.6) => {
                self.check(
                    "⌘[ goes back while the search field has the focus",
                    app.current == self.nav_from,
                    at(app, self.nav_from),
                );
                println!("[selftest] KEY Escape (leaves the search field)");
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 6: the field is out of focus: Alt+→ goes forward again
            6 if self.wait(0.4) => {
                println!("[selftest] KEY Alt+→");
                self.key(egui::Key::ArrowRight, egui::Modifiers::ALT);
                self.bump();
            }
            // 7: it did; Alt+← comes back
            7 if self.wait(0.6) => {
                self.check(
                    "Alt+→ goes forward",
                    app.current == self.entered,
                    at(app, self.entered),
                );
                println!("[selftest] KEY Alt+←");
                self.key(egui::Key::ArrowLeft, egui::Modifiers::ALT);
                self.bump();
            }
            // 8: back where it started; from here, click down to a folder with files
            8 if self.wait(0.6) => {
                self.check(
                    "Alt+← goes back",
                    app.current == self.nav_from,
                    at(app, self.nav_from),
                );
                self.path.clear();
                self.clicked = None;
                self.bump();
            }
            // 9: click the largest folder on screen that holds a file below it,
            // until a file is big enough to click. One step at a time: a folder
            // too small to be drawn cannot be clicked, so it is never aimed at.
            9 => {
                let walking = "clicks walk down to a folder with files";
                if !self.queue.is_empty() || app.zoom.is_some() {
                    if self.wait(8.0) {
                        self.check(walking, false, "a zoom did not end");
                        self.conclude();
                    }
                } else if !self.wait(0.25) {
                    // let the new view settle
                } else if self.clicked.is_some_and(|(from, _)| from == app.current) {
                    let n = self.clicked.map(|(_, n)| n).unwrap_or_default();
                    self.check(
                        walking,
                        false,
                        format!(
                            "clicking '{}' did not zoom in",
                            shorten(&app.arena.nodes[n as usize].name, 40)
                        ),
                    );
                    self.conclude();
                } else if let Some(f) = visible_file(app) {
                    self.check(
                        walking,
                        true,
                        format!(
                            "'{}' on screen after {} click(s)",
                            shorten(&app.arena.nodes[f as usize].name, 40),
                            self.path.len()
                        ),
                    );
                    self.bump();
                } else if self.path.len() >= 16 {
                    self.check(
                        walking,
                        false,
                        "16 folders deep and still no file on screen",
                    );
                    self.conclude();
                } else {
                    match folder_on_the_way_down(app) {
                        Some((n, p)) => {
                            println!(
                                "[selftest] CLICK '{}' ({}) on the way down",
                                shorten(&app.arena.nodes[n as usize].name, 40),
                                human_size(app.arena.nodes[n as usize].size)
                            );
                            self.clicked = Some((app.current, n));
                            self.path.push(n);
                            self.click_at(p, primary, 1);
                            self.mark = Instant::now();
                        }
                        None => {
                            self.check(
                                walking,
                                false,
                                "no folder with a file below it is on screen",
                            );
                            self.conclude();
                        }
                    }
                }
            }
            // 10: double-click a file
            10 if self.wait(0.5) => {
                match visible_file(app).and_then(|f| cell_point(app, f).map(|p| (f, p))) {
                    Some((f, p)) => {
                        println!(
                            "[selftest] DOUBLE-CLICK '{}'",
                            shorten(&app.arena.nodes[f as usize].name, 44)
                        );
                        self.file = Some(f);
                        self.click_at(p, primary, 2);
                        self.bump();
                    }
                    None => {
                        self.check("double-click asks before opening", false, "no visible file");
                        self.conclude();
                    }
                }
            }
            // 11: it asked; click Cancel
            11 if self.wait(0.8) => {
                self.check(
                    "double-click asks before opening",
                    self.file.is_some_and(|f| app.confirm_open == Some(f)),
                    "",
                );
                self.click_hotspot("open-cancel");
                self.bump();
            }
            // 12: the dialog is gone; right-click the file
            12 if self.wait(0.5) => {
                self.check(
                    "Cancel closes the ask-to-open dialog",
                    app.confirm_open.is_none(),
                    "",
                );
                if let Some(p) = self.file.and_then(|f| cell_point(app, f)) {
                    println!("[selftest] RIGHT-CLICK the file");
                    self.click_at(p, egui::PointerButton::Secondary, 1);
                }
                self.bump();
            }
            // 13: the menu is open; pick "Open"
            13 if self.wait(0.5) => {
                self.check(
                    "right-click opens the menu",
                    self.file
                        .is_some_and(|f| app.menu.as_ref().is_some_and(|m| m.node == f)),
                    "",
                );
                println!("[selftest] CLICK 'Open'");
                self.click_hotspot("Open");
                self.bump();
            }
            // 14: it asked, as a double-click does; Cancel
            14 if self.wait(0.5) => {
                self.check(
                    "the menu's Open asks before opening",
                    self.file.is_some_and(|f| app.confirm_open == Some(f)),
                    "",
                );
                self.click_hotspot("open-cancel");
                self.bump();
            }
            // 15: the dialog is gone; right-click the file again
            15 if self.wait(0.5) => {
                self.check(
                    "Cancel closes the ask-to-open dialog",
                    app.confirm_open.is_none(),
                    "",
                );
                if let Some(p) = self.file.and_then(|f| cell_point(app, f)) {
                    println!("[selftest] RIGHT-CLICK the file");
                    self.click_at(p, egui::PointerButton::Secondary, 1);
                }
                self.bump();
            }
            // 16: the menu is open; pick "Move to Trash…"
            16 if self.wait(0.5) => {
                self.check(
                    "right-click opens the menu",
                    self.file
                        .is_some_and(|f| app.menu.as_ref().is_some_and(|m| m.node == f)),
                    "",
                );
                println!("[selftest] CLICK 'Move to Trash…'");
                self.click_hotspot("Move to Trash…");
                self.bump();
            }
            // 17: it asks first: answer (only a temp folder's file is really trashed)
            17 if self.wait(0.5) => {
                self.check(
                    "the menu item asks before trashing",
                    self.file.is_some_and(|f| app.confirm_trash == Some(f)) && app.menu.is_none(),
                    "",
                );
                self.under_temp = root_under_temp(app);
                let answer = if self.under_temp {
                    if let Some(f) = self.file {
                        let path = app.node_path(f);
                        self.trashed_size = app.arena.nodes[f as usize].size;
                        self.trashed = Some((
                            app.arena.nodes[f as usize].name.clone(),
                            std::path::Path::new(&path)
                                .parent()
                                .map(|p| p.to_path_buf())
                                .unwrap_or_default(),
                        ));
                        // the click is a few frames away; put_back widens the end
                        self.trash_facts = file_id(std::path::Path::new(&path))
                            .map(|id| (id, now_ms().saturating_sub(500), now_ms() + 1500));
                    }
                    self.view_before_delete = Some(app.current);
                    "Move to Trash"
                } else {
                    "Cancel"
                };
                println!(
                    "[selftest] CLICK '{answer}'{}",
                    if self.under_temp {
                        ""
                    } else {
                        " (the file is not under the temp folder, so it must stay)"
                    }
                );
                self.click_hotspot(if self.under_temp {
                    "trash-confirm"
                } else {
                    "trash-cancel"
                });
                self.bump();
            }
            // 18: what the answer did
            18 if self.wait(0.8) => {
                if self.under_temp {
                    self.verify_delete(app);
                } else {
                    self.check(
                        "Cancel keeps the file",
                        self.file.is_some_and(|f| {
                            app.confirm_trash.is_none() && !app.arena.nodes[f as usize].dead
                        }),
                        "",
                    );
                }
                self.bump();
            }
            // 19: find a folder to open the contents browser for (zoom out
            // when the current one holds files only); right-click it
            19 => {
                let folder = app
                    .cells
                    .iter()
                    .filter(|c| c.rect.width() > 60.0 && c.rect.height() > 30.0)
                    .filter_map(|c| c.node)
                    .filter(|&n| {
                        let kn = &app.arena.nodes[n as usize];
                        kn.is_dir && kn.first_child.is_some()
                    })
                    .max_by_key(|n| app.arena.nodes[*n as usize].size);
                match folder.and_then(|n| cell_point(app, n).map(|p| (n, p))) {
                    Some((n, p)) => {
                        println!(
                            "[selftest] RIGHT-CLICK the folder '{}'",
                            shorten(&app.arena.nodes[n as usize].name, 44)
                        );
                        self.list_node = Some(n);
                        self.click_at(p, egui::PointerButton::Secondary, 1);
                        self.bump();
                    }
                    None if self.queue.is_empty()
                        && app.zoom.is_none()
                        && !self.wait(4.0)
                        && !app
                            .current
                            .is_none_or(|c| app.arena.nodes[c as usize].is_root) =>
                    {
                        println!("[selftest] KEY Escape (zoom out to find a folder)");
                        self.key(egui::Key::Escape, none);
                    }
                    None => {
                        self.check(
                            "the menu item opens the contents browser",
                            false,
                            "no folder with contents on screen",
                        );
                        self.conclude();
                    }
                }
            }
            // 20: pick "List contents…"
            20 if self.wait(0.5) => {
                self.check(
                    "right-click opens the menu for a folder",
                    self.list_node
                        .is_some_and(|n| app.menu.as_ref().is_some_and(|m| m.node == n)),
                    "",
                );
                println!("[selftest] CLICK 'List contents…'");
                self.click_hotspot("List contents…");
                self.bump();
            }
            // 21: the list is open; click a row
            21 if self.wait(0.6) => {
                self.check(
                    "the menu item opens the contents browser",
                    self.list_node
                        .is_some_and(|n| app.list_view.as_ref().is_some_and(|l| l.node == n)),
                    format!("{:?}", app.list_view.as_ref().map(|l| l.node)),
                );
                let kids = self
                    .list_node
                    .map(|n| app.rows_by_size(n))
                    .unwrap_or_default();
                let row = kids
                    .iter()
                    .take(12)
                    .enumerate()
                    .find(|(_, k)| {
                        let kn = &app.arena.nodes[**k as usize];
                        kn.is_dir && kn.first_child.is_some()
                    })
                    .or_else(|| kids.first().map(|k| (0, k)));
                match row.and_then(|(i, k)| super::hotspot("list-row", i).map(|r| (*k, r))) {
                    Some((k, r)) => {
                        println!(
                            "[selftest] CLICK the row '{}'{}",
                            app.arena.nodes[k as usize].name,
                            if app.arena.nodes[k as usize].is_dir {
                                "/"
                            } else {
                                ""
                            }
                        );
                        self.list_row = Some(k);
                        self.click_at(r.center(), primary, 1);
                        self.bump();
                    }
                    None => {
                        self.check("list row click enters it in the map", false, "no row");
                        self.conclude();
                    }
                }
            }
            // 22: verify what the click did
            22 if self.wait(0.8) => {
                if let Some(k) = self.list_row {
                    let kn = &app.arena.nodes[k as usize];
                    let expected = if kn.is_dir { Some(k) } else { kn.parent.get() };
                    self.check(
                        "list row click enters it in the map",
                        app.current == expected,
                        format!("view is {:?}, expected {expected:?}", app.current),
                    );
                    self.check(
                        "list row click focuses it",
                        app.focus_node == Some(k),
                        format!("focus is {:?}", app.focus_node),
                    );
                    let drilled = app.list_view.as_ref().map(|l| l.node);
                    self.check(
                        "list row click drills the list",
                        kn.first_child.is_none() || !kn.is_dir || drilled == Some(k),
                        format!("list shows {drilled:?}, row is {k}"),
                    );
                }
                // close the contents window the way a sheet closes; then a
                // rescan from the keyboard, one from the location's own
                // button, and the location's removal
                self.esc_view = Some(app.current);
                println!("[selftest] KEY Escape (close the contents window)");
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 23: it is gone and the map did not move; ⌘R — which must go
            // through with nothing holding the keyboard
            23 if self.wait(0.3) && self.queue.is_empty() => {
                self.check(
                    "Esc closes the contents window",
                    app.list_view.is_none(),
                    "",
                );
                self.check(
                    "Esc closes it without leaving the folder",
                    self.esc_view == Some(app.current),
                    format!("view {:?} before {:?}", app.current, self.esc_view),
                );
                self.before = Before::of(app, self.put_back_since());
                println!("[selftest] KEY ⌘R (rescan)");
                self.key(egui::Key::R, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 24: the tree is in again; the pointer onto the location's row,
            // where its buttons live
            24 if self.wait(1.5) && !app.any_scanning() && self.queue.is_empty() => {
                self.verify_rescan(app);
                self.before = Before::of(app, None);
                match super::hotspot("location-row", 0) {
                    Some(r) => self.after(0, egui::Event::PointerMoved(r.center())),
                    None => self.check("the location's row is on screen", false, ""),
                }
                self.bump();
            }
            // 25: its buttons are up: click the one that reads it again
            25 if self.wait(0.4) => {
                println!("[selftest] CLICK location-rescan");
                self.click_hotspot("location-rescan");
                self.bump();
            }
            // 26: read again it was; the pointer is still on the row: click
            // the button that removes the location
            26 if self.wait(1.5) && !app.any_scanning() && self.queue.is_empty() => {
                self.verify_rescan(app);
                println!("[selftest] CLICK location-remove");
                self.click_hotspot("location-remove");
                self.bump();
            }
            // 27: it is gone, with everything it showed
            27 if self.wait(0.8) => {
                self.verify_removed(app);
                self.bump();
            }
            // 28: the `…` button opens the options menu
            28 if self.wait(0.4) => {
                println!("[selftest] CLICK '…' (the options menu)");
                self.click_hotspot("more");
                self.bump();
            }
            // 29: it is open, with a swatch per theme: pick one that brings
            // colours of its own
            29 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "the … button opens the options menu",
                    app.view_menu.is_some(),
                    "",
                );
                // the palette of the frame that just ran, in the appearance
                // this pass runs in (the dark one)
                self.worn = Some(crate::theme::palette_for(true).kind);
                println!("[selftest] CLICK the theme 'Berry'");
                self.click_hotspot("style-berry");
                self.bump();
            }
            // 30: the map is in Berry's colours — behind the menu, which
            // stayed open to try another
            30 if self.wait(0.5) => {
                let now = crate::theme::palette_for(true);
                let berry = crate::theme::palette_of(Style::Berry, true);
                let before = self.worn.unwrap_or_default();
                let other = now
                    .kind
                    .iter()
                    .zip(before.iter())
                    .filter(|(a, b)| a != b)
                    .count();
                self.check(
                    "a click on a theme's swatch picks it",
                    app.style == Style::Berry
                        && now.kind == berry.kind
                        && now.accent == berry.accent
                        && other == crate::kind::COUNT,
                    format!(
                        "{other} of {} kinds of file in other colours",
                        crate::kind::COUNT
                    ),
                );
                self.check(
                    "the options menu stays open to try another theme",
                    app.view_menu.is_some(),
                    "",
                );
                println!("[selftest] CLICK the theme 'System'");
                self.click_hotspot("style-system");
                self.bump();
            }
            // 31: System again: the colours the map wore before
            31 if self.wait(0.5) => {
                let now = crate::theme::palette_for(true);
                let system = crate::theme::palette_of(Style::System, true);
                self.check(
                    "clicking System puts the Mac's own colours back",
                    app.style == Style::System
                        && now.kind == system.kind
                        && self.worn.is_some_and(|worn| worn == now.kind),
                    "",
                );
                println!("[selftest] KEY Escape (close the options menu)");
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 32: gone. The checks above took the location out: it is read in
            // again, for the keys that act on whatever the pointer is over
            32 if self.wait(0.4) && self.queue.is_empty() => {
                self.check("Esc closes the options menu", app.view_menu.is_none(), "");
                match self.root.clone().filter(|_| app.roots.is_empty()) {
                    Some(root) => {
                        println!("[selftest] SCAN the location in again, for the keys");
                        app.add_root(root);
                    }
                    None => self.check(
                        "the keys over the map",
                        false,
                        "no location to read in again",
                    ),
                }
                self.bump();
            }
            // 33: the tree is in again; down to a folder with files in it
            33 if self.wait(1.5) && !app.any_scanning() && self.queue.is_empty() => {
                match folder_with_files(app) {
                    Some(path) => {
                        for &n in &path {
                            app.enter_node(n);
                        }
                    }
                    None => {
                        self.check("the keys over the map", false, "no folder with files found")
                    }
                }
                self.bump();
            }
            // 34: the pointer on a file, then ⌥⌘C — the frame after, once the
            // pointer is seen to be there
            34 if self.wait(0.8) && app.zoom.is_none() => {
                let file = visible_file(app);
                self.file_for_keys = file;
                match file.and_then(|f| pointer_spot(app, f)) {
                    Some(p) => {
                        self.after(0, egui::Event::PointerMoved(p));
                        self.copy_later(1, egui::Modifiers::COMMAND | egui::Modifiers::ALT);
                    }
                    None => self.check("⌥⌘C copies a path", false, "no file under the pointer"),
                }
                self.bump();
            }
            // 35: its path was copied — to the check, not to the Mac; the
            // pointer on a folder's own cell, then ⌘↓
            35 if self.wait(0.6) && self.queue.is_empty() => {
                let want = self.file_for_keys.map(|f| app.node_path(f));
                self.check(
                    "⌥⌘C copies the path of the file under the pointer",
                    want.is_some() && copied() == want,
                    format!("{:?}", copied().as_deref().map(|s| shorten(s, 60))),
                );
                // the last of the folders the pointer can be over the cell
                // of, and not the one the view is in
                let folder = app.cells.iter().rev().filter_map(|c| c.node).find(|&n| {
                    n != app.current.unwrap_or(u32::MAX)
                        && app.arena.nodes[n as usize].is_dir
                        && pointer_spot(app, n).is_some()
                });
                self.folder_for_keys = folder;
                match folder.and_then(|f| pointer_spot(app, f)) {
                    Some(p) => {
                        self.after(0, egui::Event::PointerMoved(p));
                        self.key_later(1, egui::Key::ArrowDown, egui::Modifiers::COMMAND);
                    }
                    None => self.check(
                        "⌘↓ goes into a folder",
                        false,
                        "no folder under the pointer",
                    ),
                }
                self.bump();
            }
            // 36: in it. Back, and a search in the field, for Esc to clear
            36 if self.wait(0.6) && app.zoom.is_none() => {
                self.check(
                    "⌘↓ goes into the folder under the pointer",
                    app.current == self.folder_for_keys,
                    format!(
                        "view is {:?}, expected {:?}",
                        app.current, self.folder_for_keys
                    ),
                );
                app.go_back();
                self.key_later(1, egui::Key::F, egui::Modifiers::COMMAND);
                app.focus_search = true;
                app.search_query = "e".into();
                self.bump();
            }
            // 37: Esc in the search field
            37 if self.wait(0.6) && app.zoom.is_none() => {
                self.check(
                    "⌘F gives the search field the focus",
                    search_focused(app, ctx),
                    "",
                );
                println!("[selftest] KEY Escape (in the search field)");
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 38: the search is gone, the focus is kept; Esc once more
            38 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Esc in the search field clears the search, and keeps the focus",
                    app.search_query.is_empty() && search_focused(app, ctx),
                    format!(
                        "query {:?}, focus {}",
                        app.search_query,
                        search_focused(app, ctx)
                    ),
                );
                println!("[selftest] KEY Escape (once more)");
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 39: out of the field; the pointer on the file again, where the
            // view was gone back to; the space bar
            39 if self.wait(0.5) && self.queue.is_empty() && app.zoom.is_none() => {
                self.check(
                    "Esc again leaves the search field",
                    !search_focused(app, ctx),
                    "",
                );
                match self.file_for_keys.and_then(|f| pointer_spot(app, f)) {
                    Some(p) => {
                        self.after(0, egui::Event::PointerMoved(p));
                        self.key_later(1, egui::Key::Space, none);
                    }
                    None => self.check(
                        "the space bar asks for Quick Look",
                        false,
                        "no file under the pointer",
                    ),
                }
                self.bump();
            }
            // 40: asked for. A check opens no panel on whose screen it runs,
            // so the asking is all that is seen. Then the menu, which offers
            // the same: the file is right-clicked
            40 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "the space bar asks for Quick Look",
                    app.status.as_ref().is_some_and(|(s, _)| s == "Quick Look"),
                    format!("{:?}", app.status.as_ref().map(|(s, _)| s.as_str())),
                );
                app.set_status("the menu is next");
                match self.file_for_keys.and_then(|f| pointer_spot(app, f)) {
                    Some(p) => {
                        println!("[selftest] RIGHT-CLICK the file");
                        self.click_at(p, egui::PointerButton::Secondary, 1);
                    }
                    None => self.check(
                        "the menu offers Quick Look",
                        false,
                        "no file under the pointer",
                    ),
                }
                self.bump();
            }
            // 41: the menu is up, with Quick Look in it
            41 if self.wait(0.8) && self.queue.is_empty() => {
                self.check(
                    "right-click opens the menu",
                    self.file_for_keys
                        .is_some_and(|f| app.menu.as_ref().is_some_and(|m| m.node == f)),
                    "",
                );
                println!("[selftest] CLICK 'Quick Look'");
                self.click_hotspot("Quick Look");
                self.bump();
            }
            // 42: asked for by the menu; the file is right-clicked once more
            42 if self.wait(0.8) && self.queue.is_empty() => {
                self.check(
                    "the menu's Quick Look asks for it",
                    app.menu.is_none()
                        && app.status.as_ref().is_some_and(|(s, _)| s == "Quick Look"),
                    format!("{:?}", app.status.as_ref().map(|(s, _)| s.as_str())),
                );
                match self.file_for_keys.and_then(|f| pointer_spot(app, f)) {
                    Some(p) => {
                        println!("[selftest] RIGHT-CLICK the file");
                        self.click_at(p, egui::PointerButton::Secondary, 1);
                    }
                    None => self.check("the menu's Copy", false, "no file under the pointer"),
                }
                self.bump();
            }
            // 43: the menu is up; its Copy. The path goes to the check, and
            // nothing to the pasteboard of the Mac it runs on
            43 if self.wait(0.8) && self.queue.is_empty() => {
                forget_copied();
                println!("[selftest] CLICK 'Copy'");
                self.click_hotspot("Copy");
                self.bump();
            }
            // 44: the check has the path
            44 if self.wait(0.8) && self.queue.is_empty() => {
                let want = self.file_for_keys.map(|f| app.node_path(f));
                self.check(
                    "the menu's Copy gives a check the path, and the pasteboard nothing",
                    app.menu.is_none() && copied() == want,
                    format!("{:?}", copied().as_deref().map(|s| shorten(s, 60))),
                );
                println!("[selftest] POINTER off the map");
                self.after(0, egui::Event::PointerMoved(egui::pos2(6.0, 300.0)));
                self.key_later(2, egui::Key::Tab, none);
                self.bump();
            }
            // 45–59: the keyboard over the map, with the pointer off it — Tab,
            // the arrow keys, and every key that acts on a cell acting on the
            // keyboard's. 45: the keyboard is on the largest item; → next
            45 if self.wait(0.5) && self.queue.is_empty() => {
                let on = keyboard_stop(app);
                self.kb_from = on;
                self.check(
                    "Tab brings the keyboard to the map, onto its largest item",
                    app.hovered.is_none()
                        && on.is_some()
                        && app.keyboard.is_some()
                        && app.focus_node == on.map(|s| s.node)
                        && on == layout::stops(&app.cells).next(),
                    format!("hover {:?}, keyboard {:?}", app.hovered, on.map(|s| s.node)),
                );
                let line = app.keyboard_line();
                self.check(
                    "the status line names the keyboard's cell, with its size and its share",
                    on.is_some_and(|s| {
                        let n = &app.arena.nodes[s.node as usize];
                        line.as_deref().is_some_and(|l| {
                            l.starts_with(&n.name) && l.contains(&human_size(n.size))
                        })
                    }),
                    format!("{:?}", line),
                );
                self.check(
                    "the map holding the keyboard is not typing",
                    !app.typing(ctx),
                    "",
                );
                println!("[selftest] KEY →");
                self.key_later(2, egui::Key::ArrowRight, none);
                self.bump();
            }
            // 46: the nearest cell on the right; ← next
            46 if self.wait(0.4) && self.queue.is_empty() => {
                let went = keyboard_stop(app);
                self.check_arrow(
                    app,
                    went,
                    Dir::Right,
                    "→ moves the keyboard to the nearest cell on the right, or stays at the edge",
                );
                self.kb_from = went;
                println!("[selftest] KEY ←");
                self.key_later(2, egui::Key::ArrowLeft, none);
                self.bump();
            }
            // 47: …on the left; ↑ next
            47 if self.wait(0.4) && self.queue.is_empty() => {
                let went = keyboard_stop(app);
                self.check_arrow(
                    app,
                    went,
                    Dir::Left,
                    "← moves the keyboard to the nearest cell on the left, or stays at the edge",
                );
                self.kb_from = went;
                println!("[selftest] KEY ↑");
                self.key_later(2, egui::Key::ArrowUp, none);
                self.bump();
            }
            // 48: …above; ↓ next
            48 if self.wait(0.4) && self.queue.is_empty() => {
                let went = keyboard_stop(app);
                self.check_arrow(
                    app,
                    went,
                    Dir::Up,
                    "↑ moves the keyboard to the nearest cell above, or stays at the edge",
                );
                self.kb_from = went;
                println!("[selftest] KEY ↓");
                self.key_later(2, egui::Key::ArrowDown, none);
                self.bump();
            }
            // 49: …below; the space bar on whatever the keyboard is on
            49 if self.wait(0.4) && self.queue.is_empty() => {
                let went = keyboard_stop(app);
                self.check_arrow(
                    app,
                    went,
                    Dir::Down,
                    "↓ moves the keyboard to the nearest cell below, or stays at the edge",
                );
                self.kb_node = app.keyboard_node();
                println!("[selftest] KEY Space (the keyboard's cell)");
                self.key_later(2, egui::Key::Space, none);
                self.bump();
            }
            // 50: looked at, though a check opens no panel; ⌥⌘C next
            50 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "the space bar looks at the keyboard's cell, with the pointer off the map",
                    app.hovered.is_none()
                        && app.keyboard_node() == self.kb_node
                        && app.status.as_ref().is_some_and(|(s, _)| s == "Quick Look"),
                    format!("{:?}", app.status.as_ref().map(|(s, _)| s.as_str())),
                );
                forget_copied();
                self.copy_later(2, egui::Modifiers::COMMAND | egui::Modifiers::ALT);
                self.bump();
            }
            // 51: its path was copied; Esc leaves the folder by keyboard
            51 if self.wait(0.4) && self.queue.is_empty() => {
                let want = self.kb_node.map(|n| app.node_path(n));
                self.check(
                    "⌥⌘C copies the path of the keyboard's cell, with the pointer off the map",
                    want.is_some() && copied() == want,
                    format!("{:?}", copied().as_deref().map(|s| shorten(s, 60))),
                );
                self.view_at_jump = Some(app.current);
                println!("[selftest] KEY Escape (leaving by keyboard)");
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 52: out, with the keyboard back on the folder it left; Tab next
            52 if self.wait(0.6) && app.zoom.is_none() && self.queue.is_empty() => {
                let left = self.view_at_jump.flatten();
                let above = left.and_then(|v| app.arena.nodes[v as usize].parent.get());
                self.check(
                    "Esc leaves the folder by keyboard, and the keyboard rests on the folder it left",
                    left.is_some()
                        && app.current == above
                        && app.keyboard_node() == left
                        && app.focus_node == left,
                    format!(
                        "view is {:?}, expected {above:?}; keyboard on {:?}, expected {left:?}",
                        app.current,
                        app.keyboard_node()
                    ),
                );
                println!("[selftest] KEY Tab (taking the keyboard away)");
                self.key_later(2, egui::Key::Tab, none);
                self.bump();
            }
            // 53: taken; then a search for a folder on the map, to find one
            // by keyboard: ⌘F, its name, Enter
            53 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "Tab takes the keyboard away again — on to the first control of the sidebar",
                    app.keyboard.is_none() && ctx.memory(|m| m.focused()) == app.path_box,
                    format!(
                        "the keyboard is {:?}, the toolkit's focus on {:?}",
                        app.keyboard,
                        ctx.memory(|m| m.focused())
                    ),
                );
                let folder = layout::stops(&app.cells)
                    .filter(|s| app.arena.nodes[s.node as usize].is_dir)
                    .max_by_key(|s| app.arena.nodes[s.node as usize].size);
                match folder.map(|s| app.arena.nodes[s.node as usize].name.clone()) {
                    Some(name) => {
                        println!("[selftest] KEY ⌘F, a folder's name in the search");
                        self.key_later(1, egui::Key::F, egui::Modifiers::COMMAND);
                        app.focus_search = true;
                        app.search_query = name;
                    }
                    None => self.check(
                        "the search finds a folder for the keyboard",
                        false,
                        "no folder on the map",
                    ),
                }
                self.bump();
            }
            // 54: the field has the keyboard and its results; Enter
            54 if self.wait(0.8) && self.queue.is_empty() => {
                self.check(
                    "⌘F gives the search field the focus, for the jump",
                    search_focused(app, ctx),
                    "",
                );
                self.kb_hit = app.search_results.first().map(|h| h.node);
                println!("[selftest] KEY Enter (in the search field)");
                self.key(egui::Key::Enter, none);
                self.bump();
            }
            // 55: jumped — and the field gave the keyboard up with its Enter;
            // Enter goes at what was found
            55 if self.wait(0.6) && app.zoom.is_none() && self.queue.is_empty() => {
                self.view_at_jump = Some(app.current);
                self.check(
                    "Enter in the search jumps to the largest match, and the keyboard rests on it",
                    self.kb_hit.is_some()
                        && app.keyboard_node() == self.kb_hit
                        && app.focus_node == self.kb_hit,
                    format!(
                        "hit {:?}, keyboard on {:?}",
                        self.kb_hit,
                        app.keyboard_node()
                    ),
                );
                self.check(
                    "Enter in the search leaves the field, as a search that is done",
                    !search_focused(app, ctx) && app.search_query.is_empty(),
                    format!(
                        "query {:?}, focus {}",
                        app.search_query,
                        search_focused(app, ctx)
                    ),
                );
                println!("[selftest] KEY Enter (on what the search found)");
                self.key_later(4, egui::Key::Enter, none);
                self.bump();
            }
            // 56: into the folder, or asked before opening the file
            56 if self.wait(0.6) && app.zoom.is_none() && self.queue.is_empty() => {
                match self.kb_hit.filter(|&h| app.arena.nodes[h as usize].is_dir) {
                    Some(hit) => {
                        let largest = layout::stops(&app.cells).next().map(|s| s.node);
                        self.check(
                            "Enter, with the keyboard on a folder, goes into it, onto its largest item",
                            app.current == Some(hit)
                                && app.keyboard.is_some()
                                && app.keyboard_node() == largest
                                && largest.is_some(),
                            format!(
                                "view is {:?}, keyboard on {:?}",
                                app.current,
                                app.keyboard_node()
                            ),
                        );
                        println!("[selftest] KEY Escape (leaving by keyboard)");
                    }
                    None => {
                        self.check(
                            "Enter, with the keyboard on a file, asks before opening",
                            self.kb_hit.is_some() && app.confirm_open.is_some(),
                            format!("{:?}", app.confirm_open),
                        );
                        println!("[selftest] KEY Escape (answering no)");
                    }
                }
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 57: back where the jump found it, the keyboard still on it; the
            // pointer comes onto that cell
            57 if self.wait(0.6) && app.zoom.is_none() && self.queue.is_empty() => {
                self.check(
                    "Esc brings the keyboard back onto what the search found",
                    app.current == self.view_at_jump.flatten()
                        && app.confirm_open.is_none()
                        && app.keyboard_node() == self.kb_hit,
                    format!(
                        "view is {:?}, expected {:?}; keyboard on {:?}",
                        app.current,
                        self.view_at_jump,
                        app.keyboard_node()
                    ),
                );
                let spot = self.kb_hit.and_then(|n| pointer_spot(app, n));
                match spot {
                    Some(p) => {
                        println!("[selftest] POINTER onto the cell");
                        self.after(0, egui::Event::PointerMoved(p));
                    }
                    None => self.check(
                        "the pointer takes the keyboard from the map",
                        false,
                        "the cell is not on the map",
                    ),
                }
                self.bump();
            }
            // 58: the pointer has it; ⌘F, then an arrow key in the field
            58 if self.wait(0.4) && self.queue.is_empty() => {
                let over = app
                    .hovered
                    .and_then(|h| app.cells.get(h))
                    .and_then(|c| c.node);
                self.check(
                    "the pointer takes the keyboard from the map",
                    over.is_some() && over == self.kb_hit && app.keyboard.is_none(),
                    format!("over {over:?}, keyboard {:?}", app.keyboard),
                );
                println!("[selftest] KEY ⌘F, then → in the field");
                self.key_later(1, egui::Key::F, egui::Modifiers::COMMAND);
                app.focus_search = true;
                self.key_later(8, egui::Key::ArrowRight, none);
                self.bump();
            }
            // 59: the field had the arrow key; the map did not move
            59 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "an arrow key in a text field leaves the map alone",
                    search_focused(app, ctx) && app.keyboard.is_none(),
                    format!(
                        "focus on the field {}, keyboard {:?}",
                        search_focused(app, ctx),
                        app.keyboard
                    ),
                );
                // then a file, to be moved to the Trash from the keyboard. The
                // field still has the keyboard: the file's name goes in as a
                // search. A file inside a folder of the view is preferred: the
                // jump then changes the view under the pointer — which lies on
                // a cell, and must leave the keyboard where the jump put it
                let view = app.current;
                self.kb_file = layout::stops(&app.cells)
                    .filter(|s| !app.arena.nodes[s.node as usize].is_dir)
                    .max_by_key(|s| {
                        let n = &app.arena.nodes[s.node as usize];
                        (n.parent.get() != view, n.size)
                    })
                    .map(|s| s.node);
                match self
                    .kb_file
                    .map(|n| app.arena.nodes[n as usize].name.clone())
                {
                    Some(name) => {
                        println!("[selftest] a file's name goes into the search");
                        app.search_query = name;
                    }
                    None => self.check("a file is on the map, for ⌘⌫", false, "no file on the map"),
                }
                self.bump();
            }
            // 60: the field still has the keyboard, and the results; Enter
            // jumps to the first — which is the file itself, where no
            // bigger file shares its name
            60 if self.wait(0.8) && self.queue.is_empty() => {
                self.check(
                    "the search field keeps the keyboard for the next search",
                    search_focused(app, ctx),
                    "",
                );
                self.kb_hit = app.search_results.first().map(|h| h.node);
                if self.kb_hit != self.kb_file {
                    // a name shared with something bigger: the keyboard goes
                    // onto the file itself, as a pointer would put it
                    self.kb_hit = self.kb_file;
                    if let Some(f) = self.kb_file {
                        app.keyboard_to(f);
                    }
                } else {
                    self.view_at_jump = Some(app.current);
                    println!("[selftest] KEY Enter (in the search field)");
                    self.key(egui::Key::Enter, none);
                }
                self.bump();
            }
            // 61: the keyboard rests on a file — though the view changed under
            // the pointer, where the jump went into a folder; ⌘⌫
            61 if self.wait(0.6) && app.zoom.is_none() && self.queue.is_empty() => {
                self.check(
                    "Enter in the search puts the keyboard on the file it found, with the pointer resting on the map",
                    self.kb_hit.is_some()
                        && app.keyboard_node() == self.kb_hit
                        && !app.arena.nodes[self.kb_hit.unwrap() as usize].is_dir,
                    format!(
                        "hit {:?}, keyboard {:?}, view {:?} (was {:?})",
                        self.kb_hit,
                        app.keyboard_node(),
                        app.current,
                        self.view_at_jump
                    ),
                );
                println!("[selftest] KEY ⌘⌫ (on the keyboard's cell)");
                self.key_later(2, egui::Key::Backspace, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 62: it asks first, the keyboard on Cancel; Enter keeps the file
            62 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "⌘⌫ asks before moving the keyboard's cell to the Trash",
                    self.kb_hit.is_some_and(|h| app.confirm_trash == Some(h)),
                    format!("{:?}", app.confirm_trash),
                );
                self.check(
                    "the keyboard starts on Cancel, where the way forward cannot be undone",
                    app.answer == Some(false),
                    format!("{:?}", app.answer),
                );
                println!("[selftest] KEY Enter (on Cancel)");
                self.key(egui::Key::Enter, none);
                self.bump();
            }
            // 63: kept; ⌘⌫ once more
            63 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Enter on the trash dialog, with the keyboard on Cancel, keeps the file",
                    self.kb_hit.is_some_and(|h| {
                        app.confirm_trash.is_none() && !app.arena.nodes[h as usize].dead
                    }),
                    "",
                );
                println!("[selftest] KEY ⌘⌫ (once more)");
                self.key_later(2, egui::Key::Backspace, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 64: it asks every time; Esc
            64 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "⌘⌫ asks every time",
                    self.kb_hit.is_some_and(|h| app.confirm_trash == Some(h)),
                    "",
                );
                println!("[selftest] KEY Escape (answering Cancel)");
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 65: Esc was Cancel; ⌘⌫, then Tab — onto Move to Trash
            65 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "Esc on the trash dialog is Cancel",
                    self.kb_hit.is_some_and(|h| {
                        app.confirm_trash.is_none() && !app.arena.nodes[h as usize].dead
                    }),
                    "",
                );
                println!("[selftest] KEY ⌘⌫, then Tab");
                self.key_later(2, egui::Key::Backspace, egui::Modifiers::COMMAND);
                self.key_later(10, egui::Key::Tab, none);
                self.bump();
            }
            // 66: the keyboard is on Move to Trash. The space bar chooses
            // it — only where the file is the test's own; every other file
            // stays, by Esc
            66 if self.wait(0.6) && self.queue.is_empty() => {
                self.check(
                    "Tab moves the keyboard onto Move to Trash",
                    self.kb_hit.is_some_and(|h| app.confirm_trash == Some(h))
                        && app.answer == Some(true),
                    format!("{:?}", app.answer),
                );
                self.under_temp = root_under_temp(app);
                match (self.under_temp, self.kb_hit) {
                    (true, Some(h)) => {
                        self.remember_trash(app, h);
                        println!("[selftest] KEY Space (on Move to Trash)");
                        self.key(egui::Key::Space, none);
                    }
                    _ => {
                        println!(
                            "[selftest] KEY Escape (the file is not under the temp folder, so it must stay)"
                        );
                        self.key(egui::Key::Escape, none);
                    }
                }
                self.bump();
            }
            // 67: moved, and put back — the keyboard still on the map
            67 if self.wait(0.8) && self.queue.is_empty() => {
                self.check(
                    "the trash dialog is answered from the keyboard",
                    self.kb_hit.is_some() && app.confirm_trash.is_none(),
                    "",
                );
                if self.under_temp {
                    self.check(
                        "a trash from the keyboard says so in the status line",
                        app.status
                            .as_ref()
                            .is_some_and(|(s, _)| s.starts_with("Moved")),
                        format!("{:?}", app.status.as_ref().map(|(s, _)| s.as_str())),
                    );
                    self.verify_delete(app);
                    self.check(
                        "the keyboard stays on the map when its own cell leaves",
                        app.keyboard.is_some() && app.keyboard_node() != self.kb_hit,
                        format!("{:?}", app.keyboard),
                    );
                } else {
                    self.check(
                        "Esc on Move to Trash keeps the file",
                        self.kb_hit
                            .is_some_and(|h| !app.arena.nodes[h as usize].dead),
                        "",
                    );
                }
                self.bump();
            }
            // 68: the dialog is gone, and no control behind it has the
            // toolkit's focus — Tab in a dialog is the dialog's own. The map
            // is given it, as Tab gives it, for the checks that follow: the
            // pointer goes onto another cell next — where the view has none,
            // one file alone in its folder, out of it first, to where there
            // are — and must take the keyboard, not the focus
            68 if self.wait(0.4) && self.queue.is_empty() => {
                let focus = ctx.memory(|m| m.focused());
                self.check(
                    "a dialog answered from the keyboard leaves the toolkit's focus nowhere else",
                    focus.is_none() || focus == app.map_id,
                    format!("focus {focus:?}, map {:?}", app.map_id),
                );
                if another_cell(app).is_none() {
                    println!("[selftest] VIEW back out, to where other cells are");
                    app.go_back();
                }
                if let Some(id) = app.map_id {
                    ctx.memory_mut(|m| m.request_focus(id));
                }
                self.bump();
            }
            // 69: the pointer onto another cell — a folder where the view has
            // one — which takes the keyboard, not the focus
            69 if self.wait(0.4) && app.zoom.is_none() && self.queue.is_empty() => {
                self.view_at_jump = Some(app.current);
                match another_cell(app) {
                    Some(r) => {
                        println!("[selftest] POINTER onto another cell, the map still focused");
                        self.after(0, egui::Event::PointerMoved(r.center()));
                    }
                    None => self.check(
                        "another cell is on the map, for the space bar",
                        false,
                        "none but the one the pointer is on",
                    ),
                }
                self.bump();
            }
            // 70: the pointer has the keyboard; the map keeps the focus. The
            // space bar, twice, as a double-click would come: egui reports a
            // Space under a focused widget as a click, and the map must not
            // take it for one — which would enter the folder, or ask to open
            // the file
            70 if self.wait(0.4) && app.zoom.is_none() && self.queue.is_empty() => {
                let focus = ctx.memory(|m| m.focused());
                self.check(
                    "a pointer that moves onto a cell takes the keyboard, and leaves the map its focus",
                    app.keyboard.is_none() && focus.is_some() && focus == app.map_id,
                    format!("focus {focus:?}, map {:?}, keyboard {:?}", app.map_id, app.keyboard),
                );
                println!("[selftest] KEY Space, Space (over the cell, the map focused)");
                self.key_later(2, egui::Key::Space, none);
                self.key_later(8, egui::Key::Space, none);
                self.bump();
            }
            // 71: looked at — neither entered nor asked to open
            71 if self.wait(0.6) && self.queue.is_empty() => {
                self.check(
                    "the space bar over a cell, with the map focused, looks at it: it neither enters a folder nor asks to open a file",
                    app.status.as_ref().is_some_and(|(s, _)| s == "Quick Look")
                        && app.current == self.view_at_jump.flatten()
                        && app.confirm_open.is_none()
                        && app.zoom.is_none(),
                    format!(
                        "status {:?}, view {:?} (was {:?}), open {:?}, zoom {}",
                        app.status.as_ref().map(|(s, _)| s.as_str()),
                        app.current,
                        self.view_at_jump,
                        app.confirm_open,
                        app.zoom.is_some()
                    ),
                );
                self.bump();
            }
            // 72: the pointer opens the question, as the menu does: the
            // keyboard is on neither button. Enter
            72 if self.wait(0.4) && self.queue.is_empty() => {
                let node = app
                    .hovered
                    .and_then(|i| app.cells.get(i))
                    .and_then(|c| c.node)
                    .or_else(|| layout::stops(&app.cells).next().map(|s| s.node));
                self.kb_file = node;
                if let Some(n) = node {
                    println!("[selftest] the menu asks before trashing");
                    app.ask_trash(n);
                }
                self.check(
                    "a question the pointer opens has the keyboard on neither button",
                    node.is_some() && app.answer.is_none() && app.confirm_trash == node,
                    format!("{:?} on {:?}", app.answer, app.confirm_trash),
                );
                println!("[selftest] KEY Enter (on neither button)");
                self.key(egui::Key::Enter, none);
                self.bump();
            }
            // 73: Enter was Cancel there; the question about opening, opened
            // the same way
            73 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Enter in the Trash question the pointer opened is Cancel",
                    self.kb_file.is_some_and(|n| {
                        app.confirm_trash.is_none() && !app.arena.nodes[n as usize].dead
                    }),
                    "",
                );
                if let Some(n) = self.kb_file {
                    app.ask_open(n);
                }
                if app.confirm_open.is_some() {
                    println!("[selftest] KEY Enter (in the Open question the pointer opened)");
                    self.key(egui::Key::Enter, none);
                }
                self.bump();
            }
            // 74: its Enter is Open — which a check only says; done
            74 if self.wait(0.5) && self.queue.is_empty() => {
                let opened = self.kb_file.is_some_and(|n| !app.is_demo(n));
                self.check(
                    "Enter in the Open question the pointer opened is Open",
                    app.confirm_open.is_none()
                        && (!opened || app.status.as_ref().is_some_and(|(s, _)| s == "Open")),
                    format!(
                        "open {:?}, status {:?}",
                        app.confirm_open,
                        app.status.as_ref().map(|(s, _)| s.as_str())
                    ),
                );
                self.bump();
            }
            // 75: the largest folder of the location, with its menu to try:
            // ⌃⏎, the key macOS gives the right-click
            75 if self.wait(0.4) && self.queue.is_empty() => {
                self.kb_node = folder_for_menu(app);
                self.view_at_jump = None;
                if let Some(f) = self.kb_node {
                    println!("[selftest] VIEW onto the folder's menu");
                    app.jump_to(f);
                }
                self.check(
                    "a folder with something in it is on the map, for its menu",
                    self.kb_node.is_some(),
                    "none",
                );
                self.bump();
            }
            76 if self.wait(0.6) && app.zoom.is_none() && self.queue.is_empty() => {
                self.view_at_jump = Some(app.current);
                self.check(
                    "the keyboard rests on that folder",
                    self.kb_node.is_some() && app.keyboard_node() == self.kb_node,
                    format!("keyboard {:?}", app.keyboard_node()),
                );
                println!("[selftest] KEY ⌃⏎ (the menu of the keyboard's cell)");
                self.key_later(2, egui::Key::Enter, egui::Modifiers::CTRL);
                self.bump();
            }
            // 77: the menu is up for that folder, its first item lit; ↓
            77 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "⌃⏎ opens the menu of the keyboard's cell",
                    self.kb_node
                        .is_some_and(|f| app.menu.as_ref().map(|m| m.node) == Some(f)),
                    format!("menu for {:?}", app.menu.as_ref().map(|m| m.node)),
                );
                self.check(
                    "the menu's first item is the one lit",
                    app.menu_on == Some(0),
                    format!("{:?}", app.menu_on),
                );
                self.check(
                    "the keyboard stays on the cell, and the map keeps the focus, while its menu is up",
                    app.keyboard_node() == self.kb_node
                        && app.map_id.is_some()
                        && ctx.memory(|m| m.focused()) == app.map_id,
                    format!(
                        "keyboard {:?}, focus {:?}, map {:?}",
                        app.keyboard_node(),
                        ctx.memory(|m| m.focused()),
                        app.map_id
                    ),
                );
                println!("[selftest] KEY ↓ (in the menu)");
                self.key_later(2, egui::Key::ArrowDown, none);
                self.bump();
            }
            // 78: on *List contents…*; ↓ once more
            78 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "↓ moves onto the next item",
                    app.menu_on == Some(1),
                    format!("{:?}", app.menu_on),
                );
                self.key_later(2, egui::Key::ArrowDown, none);
                self.bump();
            }
            // 79: on *Quick Look*; ↑ twice
            79 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "↓ again moves on once more",
                    app.menu_on == Some(2),
                    format!("{:?}", app.menu_on),
                );
                self.key_later(2, egui::Key::ArrowUp, none);
                self.key_later(10, egui::Key::ArrowUp, none);
                self.bump();
            }
            // 80: back on the first; ↑ once more — round the end
            80 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "↑ moves back, item by item",
                    app.menu_on == Some(0),
                    format!("{:?}", app.menu_on),
                );
                self.key_later(2, egui::Key::ArrowUp, none);
                self.bump();
            }
            // 81: on the last, *Move to Trash…*; ↓ — round to the first
            81 if self.wait(0.4) && self.queue.is_empty() => {
                let last = self.kb_node.map(|f| super::menu_of(app, f).len() - 1);
                self.check(
                    "↑ from the first item goes round to the last",
                    last.is_some() && app.menu_on == last,
                    format!("lit {:?}, last {last:?}", app.menu_on),
                );
                self.key_later(2, egui::Key::ArrowDown, none);
                self.bump();
            }
            // 82: the first again; ↓, then Enter: *List contents…*
            82 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "↓ from the last item goes round to the first",
                    app.menu_on == Some(0),
                    format!("{:?}", app.menu_on),
                );
                println!("[selftest] KEY ↓, Enter (on List contents…)");
                self.key_later(2, egui::Key::ArrowDown, none);
                self.key_later(10, egui::Key::Enter, none);
                self.bump();
            }
            // 83: the Contents window of the folder; Esc closes it
            83 if self.wait(0.6) && self.queue.is_empty() => {
                self.check(
                    "Enter on List contents… opens the Contents window of the keyboard's cell",
                    app.menu.is_none() && app.list_view.as_ref().map(|l| l.node) == self.kb_node,
                    format!("list of {:?}", app.list_view.as_ref().map(|l| l.node)),
                );
                println!("[selftest] KEY Escape (closing the Contents window)");
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 84: closed; ⌘2
            84 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Esc closes the Contents window the menu opened",
                    app.list_view.is_none(),
                    "",
                );
                println!("[selftest] KEY ⌘2 (the keyboard's cell as a list)");
                self.key_later(2, egui::Key::Num2, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 85: listed by the key alone; Esc
            85 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "⌘2 lists what the keyboard's cell holds",
                    app.list_view.as_ref().map(|l| l.node) == self.kb_node,
                    format!("list of {:?}", app.list_view.as_ref().map(|l| l.node)),
                );
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 86: closed; ⇧⌘R
            86 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Esc closes the Contents window ⌘2 opened",
                    app.list_view.is_none(),
                    "",
                );
                println!("[selftest] KEY ⇧⌘R (show the keyboard's cell in the Finder)");
                self.key_later(
                    2,
                    egui::Key::R,
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                );
                self.bump();
            }
            // 87: said in the status bar — and not read in again; ⌃⏎, Esc
            87 if self.wait(0.5) && self.queue.is_empty() => {
                let status = app.status.as_ref().map(|(s, _)| s.as_str());
                self.check(
                    "⇧⌘R shows the keyboard's cell in the Finder — which a check only says — and is no rescan",
                    status == Some("Reveal"),
                    format!("{status:?}"),
                );
                println!("[selftest] KEY ⌃⏎, Escape (closing the menu)");
                self.key_later(2, egui::Key::Enter, egui::Modifiers::CTRL);
                self.key_later(10, egui::Key::Escape, none);
                self.bump();
            }
            // 88: closed, nothing chosen from it; then the menu as the pointer
            // opens it, and Enter
            88 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Esc closes the menu without choosing",
                    app.menu.is_none()
                        && app.list_view.is_none()
                        && app.confirm_trash.is_none()
                        && app.current == self.view_at_jump.flatten(),
                    format!(
                        "menu for {:?}, view {:?}",
                        app.menu.as_ref().map(|m| m.node),
                        app.current
                    ),
                );
                let rect = self
                    .kb_node
                    .and_then(|f| app.cells.iter().find(|c| c.node == Some(f)))
                    .map(|c| c.rect);
                if let (Some(f), Some(r)) = (self.kb_node, rect) {
                    println!("[selftest] the pointer opens the menu; KEY Enter (on nothing lit)");
                    app.open_menu(f, r.center());
                    self.key_later(6, egui::Key::Enter, none);
                }
                self.bump();
            }
            // 89: nothing lit, so Enter chose nothing; ↓
            89 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "a menu the pointer opened has nothing lit, and Enter chooses nothing",
                    self.kb_node
                        .is_some_and(|f| app.menu.as_ref().map(|m| m.node) == Some(f))
                        && app.menu_on.is_none()
                        && app.list_view.is_none(),
                    format!("{:?}", app.menu_on),
                );
                println!("[selftest] KEY ↓ (in the menu the pointer opened)");
                self.key_later(2, egui::Key::ArrowDown, none);
                self.bump();
            }
            // 90: the arrow lit the first item; Esc
            90 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "an arrow key lights the first item of a menu the pointer opened",
                    app.menu_on == Some(0),
                    format!("{:?}", app.menu_on),
                );
                self.key(egui::Key::Escape, none);
                self.bump();
            }
            // 91: closed; done
            91 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "Esc closes it",
                    app.menu.is_none()
                        && self.kb_node.is_some()
                        && app.keyboard_node() == self.kb_node,
                    format!(
                        "menu for {:?}, keyboard {:?}",
                        app.menu.as_ref().map(|m| m.node),
                        app.keyboard_node()
                    ),
                );
                // 92–130: the Contents window from the keyboard — ⌘2, ↓, ↑, Tab,
                // ⇧Tab, Enter, ⌘F, Esc, Space and ⌘⌫ on the lit row
                let folder = folder_for_list(app);
                self.list_node = folder;
                if let Some(f) = folder {
                    println!("[selftest] VIEW onto the folder whose rows are to be walked");
                    app.jump_to(f);
                }
                self.check(
                    "a folder with rows to walk is on the map",
                    folder.is_some(),
                    "none",
                );
                self.bump();
            }
            // 92: the keyboard rests on it; ⌘2
            92 if self.wait(0.8) && app.zoom.is_none() && self.queue.is_empty() => {
                self.list_view0 = app.current;
                self.check(
                    "the keyboard rests on that folder",
                    self.list_node.is_some() && app.keyboard_node() == self.list_node,
                    format!("keyboard {:?}", app.keyboard_node()),
                );
                println!("[selftest] KEY ⌘2 (the keyboard's cell as a list, to walk)");
                self.key_later(2, egui::Key::Num2, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 93: open, nothing lit; ↓
            93 if self.wait(0.5) && self.queue.is_empty() => {
                let (on, keys, rows, nav) = list_keys(app);
                self.list_total = rows;
                self.check(
                    "⌘2 opens the Contents window with nothing lit",
                    app.list_view.as_ref().map(|l| l.node) == self.list_node
                        && on.is_none()
                        && keys == ListKeys::Nowhere
                        && rows >= 12
                        && nav == 0,
                    format!(
                        "list of {:?}, lit {on:?}, keys {keys:?}, {rows} rows",
                        app.list_view.as_ref().map(|l| l.node)
                    ),
                );
                println!("[selftest] KEY ↓ (into the rows)");
                self.list_walk(true, 1);
                self.bump();
            }
            // 94: the first row lit — the map's own keyboard left where it
            // was; ↓, ↓
            94 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, _) = list_keys(app);
                self.check(
                    "↓ lights the first row of the Contents window",
                    on == Some(0) && keys == ListKeys::Rows,
                    format!("lit {on:?}, keys {keys:?}"),
                );
                self.check(
                    "the map's own keyboard stays where it was",
                    app.keyboard_node() == self.list_node && app.current == self.list_view0,
                    format!("keyboard {:?}, view {:?}", app.keyboard_node(), app.current),
                );
                println!("[selftest] KEY ↓, ↓ (down the rows)");
                self.list_walk(true, 2);
                self.bump();
            }
            // 95: two rows down; ↑
            95 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, _, _, _) = list_keys(app);
                self.check(
                    "↓ moves down the rows, one at a time",
                    on == Some(2),
                    format!("lit {on:?}"),
                );
                println!("[selftest] KEY ↑");
                self.list_walk(false, 1);
                self.bump();
            }
            // 96: one row up; ↑, ↑ — past the top
            96 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, _, _, _) = list_keys(app);
                self.check(
                    "↑ moves up, a row at a time",
                    on == Some(1),
                    format!("lit {on:?}"),
                );
                println!("[selftest] KEY ↑, ↑ (past the top)");
                self.list_walk(false, 2);
                self.bump();
            }
            // 97: still the first row: the keyboard does not leave the list at
            // its top, and the keys that act on a cell act on the lit row
            97 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, nav) = list_keys(app);
                let first = app
                    .list_view
                    .as_ref()
                    .and_then(|l| l.shown().first().copied());
                self.list_first = first;
                self.check(
                    "↑ stays on the first row at the top of the list",
                    on == Some(0) && keys == ListKeys::Rows && nav == 0,
                    format!("lit {on:?}, keys {keys:?}"),
                );
                self.check(
                    "the keys that act on a cell act on the lit row",
                    first.is_some() && app.key_target() == first,
                    format!("{:?}, the first row {first:?}", app.key_target()),
                );
                println!("[selftest] KEY ←, → (in the window)");
                self.key_later(2, egui::Key::ArrowLeft, none);
                self.key_later(8, egui::Key::ArrowRight, none);
                self.bump();
            }
            // 98: neither did anything; Tab
            98 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, nav) = list_keys(app);
                self.check(
                    "← and → do nothing in the window — and nothing to the map behind it",
                    on == Some(0)
                        && keys == ListKeys::Rows
                        && nav == 0
                        && app.keyboard_node() == self.list_node
                        && app.current == self.list_view0,
                    format!("lit {on:?}, keys {keys:?}, view {:?}", app.current),
                );
                println!("[selftest] KEY Tab (from the rows)");
                self.key_later(2, egui::Key::Tab, none);
                self.bump();
            }
            // 99: on the Name header; Enter
            99 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, _) = list_keys(app);
                self.check(
                    "Tab goes on from the rows to the Name header",
                    keys == ListKeys::Name && on == Some(0),
                    format!("lit {on:?}, keys {keys:?}"),
                );
                println!("[selftest] KEY Enter (on the Name header)");
                self.key_later(2, egui::Key::Enter, none);
                self.bump();
            }
            // 100: by name; Tab
            100 if self.wait(0.3) && self.queue.is_empty() => {
                let names: Vec<String> = app
                    .list_view
                    .as_ref()
                    .map(|l| {
                        l.shown()
                            .iter()
                            .map(|&k| app.arena.nodes[k as usize].name.to_lowercase())
                            .collect()
                    })
                    .unwrap_or_default();
                self.check(
                    "Enter on the Name header sorts by name",
                    names.len() >= 12
                        && names.windows(2).all(|w| w[0] <= w[1])
                        && app
                            .list_view
                            .as_ref()
                            .is_some_and(|l| l.sort == ListSort::Name),
                    format!("{} rows", names.len()),
                );
                println!("[selftest] KEY Tab (on to the Size header)");
                self.key_later(2, egui::Key::Tab, none);
                self.bump();
            }
            // 101: on the Size header — one a click on did nothing while the
            // list was by name; Enter
            101 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, _) = list_keys(app);
                let row = self.list_row_of(app, self.list_first);
                self.check(
                    "Tab goes on to the Size header — the entry the keyboard was on still its own, wherever the new order has moved it",
                    keys == ListKeys::Size && row.is_some() && on == row,
                    format!("lit {on:?}, the entry's row {row:?}, keys {keys:?}"),
                );
                println!("[selftest] KEY Enter (on the Size header)");
                self.key_later(2, egui::Key::Enter, none);
                self.bump();
            }
            // 102: largest first; Enter
            102 if self.wait(0.3) && self.queue.is_empty() => {
                let (sort, sizes) = list_sizes(app);
                self.check(
                    "Enter on the Size header sorts by size — from a list by name too — largest first",
                    sort == Some(ListSort::SizeDesc) && sizes.windows(2).all(|w| w[0] >= w[1]),
                    format!("sort {sort:?}"),
                );
                println!("[selftest] KEY Enter (on the Size header again)");
                self.key_later(2, egui::Key::Enter, none);
                self.bump();
            }
            // 103: smallest first; Enter
            103 if self.wait(0.3) && self.queue.is_empty() => {
                let (sort, sizes) = list_sizes(app);
                self.check(
                    "Enter on it again turns the order round: smallest first",
                    sort == Some(ListSort::SizeAsc) && sizes.windows(2).all(|w| w[0] <= w[1]),
                    format!("sort {sort:?}"),
                );
                println!("[selftest] KEY Enter (once more)");
                self.key_later(2, egui::Key::Enter, none);
                self.bump();
            }
            // 104: largest first again; Tab
            104 if self.wait(0.3) && self.queue.is_empty() => {
                let (sort, sizes) = list_sizes(app);
                self.check(
                    "and once more: largest first",
                    sort == Some(ListSort::SizeDesc) && sizes.windows(2).all(|w| w[0] >= w[1]),
                    format!("sort {sort:?}"),
                );
                println!("[selftest] KEY Tab (past Back: nowhere to go back to)");
                self.key_later(2, egui::Key::Tab, none);
                self.bump();
            }
            // 105: on the rows again; ⇧Tab
            105 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, nav) = list_keys(app);
                self.check(
                    "Tab passes over Back while there is nowhere to go back to, on to the rows",
                    keys == ListKeys::Rows && on == Some(0) && nav == 0,
                    format!("lit {on:?}, keys {keys:?}, {nav} back"),
                );
                println!("[selftest] KEY ⇧Tab (back the way it came)");
                self.key_later(2, egui::Key::Tab, egui::Modifiers::SHIFT);
                self.bump();
            }
            // 106: on the Size header again; ⇧Tab, ⇧Tab
            106 if self.wait(0.3) && self.queue.is_empty() => {
                let (_, keys, _, _) = list_keys(app);
                self.check(
                    "⇧Tab goes back onto the Size header",
                    keys == ListKeys::Size,
                    format!("keys {keys:?}"),
                );
                println!("[selftest] KEY ⇧Tab, ⇧Tab (past Name, onto the rows)");
                self.key_later(2, egui::Key::Tab, egui::Modifiers::SHIFT);
                self.key_later(10, egui::Key::Tab, egui::Modifiers::SHIFT);
                self.bump();
            }
            // 107: on the rows; ↓ onto the first folder row with something in it
            107 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, _) = list_keys(app);
                self.check(
                    "⇧Tab goes back past Name onto the rows",
                    keys == ListKeys::Rows && on == Some(0),
                    format!("lit {on:?}, keys {keys:?}"),
                );
                let folder = app.list_view.as_ref().and_then(|l| {
                    l.shown()
                        .iter()
                        .enumerate()
                        .find(|(_, &k)| {
                            let n = &app.arena.nodes[k as usize];
                            n.is_dir && n.first_child.is_some()
                        })
                        .map(|(i, &k)| (i, k))
                });
                match folder {
                    Some((i, k)) if i <= 60 => {
                        self.list_dir = Some(k);
                        println!(
                            "[selftest] KEY ↓ ×{i} (onto the folder '{}')",
                            app.arena.nodes[k as usize].name
                        );
                        self.list_walk(true, i);
                    }
                    other => self.check(
                        "a folder with something in it is among the rows",
                        false,
                        format!("{other:?}"),
                    ),
                }
                self.bump();
            }
            // 108: on it; Enter
            108 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, _, _, _) = list_keys(app);
                let row = self.list_row_of(app, self.list_dir);
                self.check(
                    "↓ brings the keyboard onto the folder row",
                    on.is_some() && on == row,
                    format!("lit {on:?}, the folder's row {row:?}"),
                );
                println!("[selftest] KEY Enter (on the folder row)");
                self.key_later(2, egui::Key::Enter, none);
                self.bump();
            }
            // 109: into it; ⇧Tab
            109 if self.wait(0.6) && app.zoom.is_none() && self.queue.is_empty() => {
                let (on, keys, _, nav) = list_keys(app);
                self.check(
                    "Enter on a folder row goes into it: the list shows it, on its first row, and the map goes in too",
                    self.list_dir.is_some()
                        && app.list_view.as_ref().map(|l| l.node) == self.list_dir
                        && nav == 1
                        && on == Some(0)
                        && keys == ListKeys::Rows
                        && app.current == self.list_dir,
                    format!(
                        "list of {:?}, lit {on:?}, {nav} back, view {:?}",
                        app.list_view.as_ref().map(|l| l.node),
                        app.current
                    ),
                );
                println!("[selftest] KEY ⇧Tab (from the rows)");
                self.key_later(2, egui::Key::Tab, egui::Modifiers::SHIFT);
                self.bump();
            }
            // 110: on Back; Tab
            110 if self.wait(0.3) && self.queue.is_empty() => {
                let (_, keys, _, nav) = list_keys(app);
                self.check(
                    "⇧Tab from the rows goes back onto Back",
                    keys == ListKeys::Back && nav == 1,
                    format!("keys {keys:?}, {nav} back"),
                );
                println!("[selftest] KEY Tab (from Back)");
                self.key_later(2, egui::Key::Tab, none);
                self.bump();
            }
            // 111: round to the rows; Tab, Tab, Tab
            111 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, _) = list_keys(app);
                self.check(
                    "Tab from Back rounds to the rows",
                    keys == ListKeys::Rows && on == Some(0),
                    format!("lit {on:?}, keys {keys:?}"),
                );
                println!("[selftest] KEY Tab, Tab, Tab (Name, Size, Back)");
                self.key_later(2, egui::Key::Tab, none);
                self.key_later(10, egui::Key::Tab, none);
                self.key_later(18, egui::Key::Tab, none);
                self.bump();
            }
            // 112: on Back; Enter
            112 if self.wait(0.4) && self.queue.is_empty() => {
                let (_, keys, _, _) = list_keys(app);
                self.check(
                    "Tab walks round the window: rows, Name, Size, Back",
                    keys == ListKeys::Back,
                    format!("keys {keys:?}"),
                );
                println!("[selftest] KEY Enter (on Back)");
                self.key_later(2, egui::Key::Enter, none);
                self.bump();
            }
            // 113: out of the folder; ⌘F
            113 if self.wait(0.5) && self.queue.is_empty() => {
                let (on, keys, _, nav) = list_keys(app);
                let row = self.list_row_of(app, self.list_dir);
                self.check(
                    "Enter on Back leaves the folder, the keyboard on the row it came in by",
                    app.list_view.as_ref().map(|l| l.node) == self.list_node
                        && nav == 0
                        && keys == ListKeys::Rows
                        && on.is_some()
                        && on == row,
                    format!(
                        "list of {:?}, lit {on:?}, the folder's row {row:?}",
                        app.list_view.as_ref().map(|l| l.node)
                    ),
                );
                println!("[selftest] KEY ⌘F (the window's filter)");
                self.key_later(2, egui::Key::F, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 114: the filter has the keyboard; type what nothing matches
            114 if self.wait(0.4) && self.queue.is_empty() => {
                let id = app.list_view.as_ref().and_then(|l| l.filter_id);
                let focused = ctx.memory(|m| m.focused());
                self.check(
                    "⌘F gives the keyboard to the window's filter — not to the search field",
                    id.is_some() && focused == id && !app.focus_search,
                    format!("filter {id:?}, focus {focused:?}"),
                );
                println!("[selftest] TYPE \"zzqq\" into the filter");
                self.after(2, egui::Event::Text("zzqq".into()));
                self.bump();
            }
            // 115: nothing listed, nothing lit; Tab
            115 if self.wait(0.4) && self.queue.is_empty() => {
                let (on, keys, rows, _) = list_keys(app);
                let filter = app.list_view.as_ref().map(|l| l.filter.clone());
                self.check(
                    "a filter nothing matches lists nothing, and lights nothing",
                    filter.as_deref() == Some("zzqq")
                        && rows == 0
                        && on.is_none()
                        && keys == ListKeys::Nowhere,
                    format!("filter {filter:?}, {rows} rows, lit {on:?}, keys {keys:?}"),
                );
                println!("[selftest] KEY Tab (out of the filter)");
                self.key_later(2, egui::Key::Tab, none);
                self.bump();
            }
            // 116: on the Name header — there are no rows to stop at — and no
            // hidden focus anywhere; ⇧Tab, ⌘F
            116 if self.wait(0.3) && self.queue.is_empty() => {
                let (_, keys, _, _) = list_keys(app);
                let focused = ctx.memory(|m| m.focused());
                self.check(
                    "Tab leaves the filter for the window — past the rows there are none of, onto the Name header — and to no hidden focus",
                    keys == ListKeys::Name && focused.is_none() && !app.typing(ctx),
                    format!("keys {keys:?}, focus {focused:?}"),
                );
                println!("[selftest] KEY ⇧Tab, ⌘F (round to Back, and back into the filter)");
                self.key_later(2, egui::Key::Tab, egui::Modifiers::SHIFT);
                self.key_later(10, egui::Key::F, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 117: the filter has the keyboard again, its text kept; Esc
            117 if self.wait(0.4) && self.queue.is_empty() => {
                let id = app.list_view.as_ref().and_then(|l| l.filter_id);
                let filter = app.list_view.as_ref().map(|l| l.filter.clone());
                self.check(
                    "⇧Tab from the first header goes back onto Size — past Back, which has nowhere to go; ⌘F brings the keyboard back to the filter, its text kept",
                    list_keys(app).1 == ListKeys::Size
                        && id.is_some()
                        && ctx.memory(|m| m.focused()) == id
                        && filter.as_deref() == Some("zzqq"),
                    format!("keys {:?}, filter {filter:?}", list_keys(app).1),
                );
                println!(
                    "[selftest] KEY Escape (in the filter: it clears the filter, the window stays)"
                );
                self.key_later(2, egui::Key::Escape, none);
                self.bump();
            }
            // 118: cleared, the window open, the keyboard still in the filter;
            // then the same text again, and Esc twice
            118 if self.wait(0.3) && self.queue.is_empty() => {
                let id = app.list_view.as_ref().and_then(|l| l.filter_id);
                let (on, keys, rows, _) = list_keys(app);
                let filter = app.list_view.as_ref().map(|l| l.filter.clone());
                self.check(
                    "Esc in the filter clears it first: the window stays, the rows are back, and the keyboard stays in the filter",
                    filter.as_deref() == Some("")
                        && rows == self.list_total
                        && id.is_some()
                        && ctx.memory(|m| m.focused()) == id,
                    format!("filter {filter:?}, {rows} rows"),
                );
                self.check(
                    "and lights nothing in the list: the row that was lit went with the filter that dropped it — the keyboard stays on Size",
                    on.is_none() && keys == ListKeys::Size,
                    format!("lit {on:?}, keys {keys:?}"),
                );
                println!("[selftest] TYPE \"zzqq\" into the filter; KEY Escape, Escape");
                self.after(2, egui::Event::Text("zzqq".into()));
                self.key_later(10, egui::Key::Escape, none);
                self.key_later(20, egui::Key::Escape, none);
                self.bump();
            }
            // 119: closed — the window, and only the window; onto the folder
            // again, ⌘2
            119 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Esc in an empty filter closes the window — and only the window: the map keeps its place",
                    app.list_view.is_none()
                        && app.current == self.list_dir
                        && ctx.memory(|m| m.focused()).is_none(),
                    format!(
                        "list {:?}, view {:?}",
                        app.list_view.as_ref().map(|l| l.node),
                        app.current
                    ),
                );
                println!("[selftest] VIEW onto the folder again; KEY ⌘2");
                if let Some(f) = self.list_node {
                    app.jump_to(f);
                }
                self.key_later(6, egui::Key::Num2, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 120: listed again; ↓ onto the first file row — down past the
            // rows that fit in the window, for the list to scroll after
            120 if self.wait(0.8) && app.zoom.is_none() && self.queue.is_empty() => {
                self.list_view0 = app.current;
                let (_, _, rows, _) = list_keys(app);
                let file = app.list_view.as_ref().and_then(|l| {
                    l.shown()
                        .iter()
                        .enumerate()
                        .find(|(_, &k)| !app.arena.nodes[k as usize].is_dir)
                        .map(|(i, &k)| (i, k))
                });
                let listed = app.list_view.as_ref().map(|l| l.node) == self.list_node
                    && rows == self.list_total;
                self.check(
                    "⌘2 lists the folder again",
                    listed,
                    format!(
                        "list of {:?}, {rows} rows",
                        app.list_view.as_ref().map(|l| l.node)
                    ),
                );
                match file {
                    Some((i, k)) if listed => {
                        self.list_file = Some(k);
                        println!(
                            "[selftest] KEY ↓ ×{} (onto the file '{}')",
                            i + 1,
                            app.arena.nodes[k as usize].name
                        );
                        self.list_walk(true, i + 1);
                    }
                    _ => self.check("a file is among the rows", false, "none"),
                }
                self.bump();
            }
            // 121: on it, in view; Space
            121 if self.wait(0.3)
                && self.queue.is_empty()
                && (self.wait(3.0) || list_lit_on_screen()) =>
            {
                let (on, keys, _, _) = list_keys(app);
                let row = self.list_row_of(app, self.list_file);
                self.check(
                    "↓ brings the keyboard onto the file row",
                    on.is_some() && on == row && keys == ListKeys::Rows,
                    format!("lit {on:?}, the file's row {row:?}"),
                );
                self.check(
                    "the keys that act on a cell act on the lit file",
                    self.list_file.is_some() && app.key_target() == self.list_file,
                    format!("{:?}", app.key_target()),
                );
                self.list_lit_in_view(
                    "the lit row is kept in view: the list scrolls after the keyboard",
                );
                println!("[selftest] KEY Space (on the lit file)");
                self.key_later(2, egui::Key::Space, none);
                self.bump();
            }
            // 122: looked at — said, by a check; ⌘⌫
            122 if self.wait(0.3) && self.queue.is_empty() => {
                let status = app.status.as_ref().map(|(s, _)| s.as_str());
                self.check(
                    "Space looks at the lit file — which a check only says",
                    status == Some("Quick Look"),
                    format!("{status:?}"),
                );
                println!("[selftest] KEY ⌘⌫ (on the lit file)");
                self.key_later(2, egui::Key::Backspace, egui::Modifiers::COMMAND);
                self.bump();
            }
            // 123: asked, the keyboard on Cancel; Esc
            123 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "⌘⌫ asks about the lit file, the keyboard on Cancel",
                    app.confirm_trash == self.list_file && app.answer == Some(false),
                    format!("about {:?}, on {:?}", app.confirm_trash, app.answer),
                );
                println!("[selftest] KEY Escape (Cancel)");
                self.key_later(2, egui::Key::Escape, none);
                self.bump();
            }
            // 124: the question gone, the window and its lit row still there;
            // Enter
            124 if self.wait(0.3) && self.queue.is_empty() => {
                let (on, keys, _, _) = list_keys(app);
                let row = self.list_row_of(app, self.list_file);
                self.check(
                    "Esc cancels the question — and only the question: the window stays, its row still lit",
                    app.confirm_trash.is_none() && on.is_some() && on == row && keys == ListKeys::Rows,
                    format!("lit {on:?}, keys {keys:?}"),
                );
                println!("[selftest] KEY Enter (on the file row)");
                self.key_later(2, egui::Key::Enter, none);
                self.bump();
            }
            // 125: marked on the map, which goes to its folder; the list where
            // it was; ↓ past the end
            125 if self.wait(0.4) && self.queue.is_empty() => {
                let (on, keys, rows, _) = list_keys(app);
                let row = self.list_row_of(app, self.list_file);
                self.check(
                    "Enter on a file row marks it on the map — which goes to its folder — and the list stays where it is",
                    app.focus_node == self.list_file
                        && app.list_view.as_ref().map(|l| l.node) == self.list_node
                        && on == row
                        && keys == ListKeys::Rows
                        && app.current == self.list_node,
                    format!(
                        "marked {:?}, lit {on:?}, view {:?}",
                        app.focus_node, app.current
                    ),
                );
                let left = rows.saturating_sub(row.unwrap_or(0)) + 3;
                println!("[selftest] KEY ↓ ×{left} (past the end of the list)");
                self.list_walk(true, left);
                self.bump();
            }
            // 126: still the last row: the keyboard does not leave the list at
            // its end either; ↑ back onto the file row — up past the rows that
            // fit in the window, for the list to scroll back after
            126 if self.wait(0.4)
                && self.queue.is_empty()
                && (self.wait(3.0) || list_lit_on_screen()) =>
            {
                let (on, keys, rows, _) = list_keys(app);
                self.check(
                    "↓ stays on the last row at the end of the list",
                    on == Some(rows - 1) && keys == ListKeys::Rows && rows >= 12,
                    format!("lit {on:?} of {rows}"),
                );
                self.list_lit_in_view("the last row is kept in view");
                let up = rows - 1 - self.list_row_of(app, self.list_file).unwrap_or(0);
                println!("[selftest] KEY ↑ ×{up} (back up onto the file row)");
                self.list_walk(false, up);
                self.bump();
            }
            // 127: on the file again, in view; ⌘F, and its name typed
            127 if self.wait(0.4)
                && self.queue.is_empty()
                && (self.wait(3.0) || list_lit_on_screen()) =>
            {
                let (on, keys, _, _) = list_keys(app);
                let row = self.list_row_of(app, self.list_file);
                self.check(
                    "↑ brings the keyboard back up onto the file row",
                    on.is_some() && on == row && keys == ListKeys::Rows,
                    format!("lit {on:?}, the file's row {row:?}"),
                );
                self.list_lit_in_view("the list scrolls back up after it");
                println!("[selftest] KEY ⌘F, and the file's name into the filter");
                self.key_later(2, egui::Key::F, egui::Modifiers::COMMAND);
                let name = self
                    .list_file
                    .map(|f| app.arena.nodes[f as usize].name.clone())
                    .unwrap_or_default();
                self.after(14, egui::Event::Text(name));
                self.bump();
            }
            // 128: the rows are the name's matches, the lit file still among
            // them — wherever it has moved to; ↓
            128 if self.wait(0.5) && self.queue.is_empty() => {
                let id = app.list_view.as_ref().and_then(|l| l.filter_id);
                let (on, keys, rows, _) = list_keys(app);
                let name = self
                    .list_file
                    .map(|f| app.arena.nodes[f as usize].name.clone())
                    .unwrap_or_default();
                let (filter, all) = match app.list_view.as_ref() {
                    Some(l) => (
                        l.filter.clone(),
                        l.shown().iter().all(|&k| {
                            app.arena.nodes[k as usize]
                                .name
                                .to_lowercase()
                                .contains(&l.filter.to_lowercase())
                        }),
                    ),
                    None => (String::new(), false),
                };
                let row = self.list_row_of(app, self.list_file);
                self.check(
                    "⌘F brings the keyboard to the filter, and a name typed there leaves its matches",
                    filter == name
                        && !name.is_empty()
                        && all
                        && rows >= 1
                        && rows <= self.list_total
                        && ctx.memory(|m| m.focused()) == id,
                    format!("filter {filter:?}, {rows} rows"),
                );
                self.check(
                    "the keyboard stays on its entry — the lit file, wherever among the matches it has moved to",
                    self.list_file.is_some() && on.is_some() && on == row && keys == ListKeys::Rows,
                    format!("lit {on:?}, the file's row {row:?}"),
                );
                println!("[selftest] KEY ↓ (out of the filter, into the rows)");
                self.key_later(2, egui::Key::ArrowDown, none);
                self.bump();
            }
            // 129: out of the filter, one row down; Esc
            129 if self.wait(0.3) && self.queue.is_empty() => {
                let id = app.list_view.as_ref().and_then(|l| l.filter_id);
                let (on, keys, rows, _) = list_keys(app);
                let was = self.list_row_of(app, self.list_file);
                self.check(
                    "↓ leaves the filter into the rows: on from the lit one",
                    ctx.memory(|m| m.focused()) != id
                        && keys == ListKeys::Rows
                        && on == was.map(|w| (w + 1).min(rows - 1)),
                    format!(
                        "lit {on:?}, was {was:?} of {rows}, focus {:?}",
                        ctx.memory(|m| m.focused())
                    ),
                );
                println!("[selftest] KEY Escape (the keyboard in the rows, the filter full)");
                self.key_later(2, egui::Key::Escape, none);
                self.bump();
            }
            // 130: closed — from the rows Esc closes the window at once
            130 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "Esc outside the filter closes the window at once — the map keeps its place",
                    app.list_view.is_none() && app.current == self.list_node,
                    format!(
                        "list {:?}, view {:?}",
                        app.list_view.as_ref().map(|l| l.node),
                        app.current
                    ),
                );
                self.bump();
            }
            // 131–140: a scan that waits — `waiting_scan_step`
            131..=140 if self.queue.is_empty() => {
                if let Some(next) = self.waiting_scan_step(ctx, app, self.phase - 131) {
                    self.mark = Instant::now();
                    // off screen a screen reader's way through comes after
                    self.phase = if next >= WAITING_STEPS {
                        READER_FROM
                    } else {
                        131 + next
                    };
                }
            }
            // 141–160: a screen reader's way through — `screen_reader_step`
            READER_FROM..=READER_TO if self.queue.is_empty() => {
                if let Some(next) = self.screen_reader_step(ctx, app, self.phase - READER_FROM) {
                    self.mark = Instant::now();
                    // off screen the keyboard's walk through the window comes after
                    self.phase = if next >= READER_STEPS {
                        WALK_FROM
                    } else {
                        READER_FROM + next
                    };
                }
            }
            // 161–190: the keyboard's walk through the window —
            // `keyboard_walk_step`
            WALK_FROM..=WALK_TO if self.queue.is_empty() => {
                if let Some(next) = self.keyboard_walk_step(ctx, app, self.phase - WALK_FROM) {
                    self.mark = Instant::now();
                    if next >= WALK_STEPS {
                        self.conclude();
                    }
                    self.phase = WALK_FROM + next;
                }
            }
            _ => {}
        }

        let due = self.due();
        // key handling reads the frame's modifier state, not the event's
        let modifiers = due
            .iter()
            .find_map(|input| match &input.event {
                egui::Event::Key {
                    modifiers,
                    pressed: true,
                    ..
                } => Some(*modifiers),
                _ => input.held,
            })
            .unwrap_or(none);
        let events = due.into_iter().map(|input| input.event).collect();
        // what a window on this platform reports for ⌘: `Modifiers::COMMAND`
        // is only a shorthand, which the frame's state does not resolve —
        // `mac_cmd` must be in it for ⌘-shortcuts to see the key at all
        let mut modifiers = modifiers;
        if modifiers.command {
            modifiers |= if cfg!(target_os = "macos") {
                egui::Modifiers::MAC_CMD
            } else {
                egui::Modifiers::CTRL
            };
        }
        (events, modifiers)
    }

    /// Input to inject after `frames` more frames.
    fn after(&mut self, frames: u32, event: egui::Event) {
        self.queue.push_back((frames, Input { event, held: None }));
    }

    /// What the window's toolkit reports for ⌘C — a request to copy, never
    /// a key — after `frames` more frames, with `held` the keys of the frame.
    fn copy_later(&mut self, frames: u32, held: egui::Modifiers) {
        self.queue.push_back((
            frames,
            Input {
                event: egui::Event::Copy,
                held: Some(held),
            },
        ));
    }

    /// Move the pointer to `p` and press and release `button` `times` times,
    /// press and release one frame apart.
    fn click_at(&mut self, p: egui::Pos2, button: egui::PointerButton, times: u32) {
        self.after(0, egui::Event::PointerMoved(p));
        let mut wait = 1;
        for _ in 0..times {
            for pressed in [true, false] {
                self.after(
                    wait,
                    egui::Event::PointerButton {
                        pos: p,
                        button,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                );
                wait += 1;
            }
        }
    }

    /// Click the control called `name`.
    fn click_hotspot(&mut self, name: &'static str) {
        match super::hotspot(name, 0) {
            Some(r) => self.click_at(r.center(), egui::PointerButton::Primary, 1),
            None => self.check(name, false, "the control is not on screen"),
        }
    }

    fn key(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
        self.key_later(0, key, modifiers);
    }

    /// `n` presses of ↓ — or of ↑, the other way — one after the other, a
    /// key down and up again two frames apart. (The queue counts each
    /// entry's wait from when the one before it came due.)
    fn list_walk(&mut self, down: bool, n: usize) {
        let key = if down {
            egui::Key::ArrowDown
        } else {
            egui::Key::ArrowUp
        };
        for _ in 0..n {
            self.key_later(2, key, egui::Modifiers::NONE);
        }
    }

    /// The row `node` is on among the rows the Contents window shows.
    fn list_row_of(&self, app: &App, node: Option<u32>) -> Option<usize> {
        node.and_then(|n| {
            app.list_view
                .as_ref()
                .and_then(|l| l.shown().iter().position(|&k| k == n))
        })
    }

    /// Whether the lit row is on screen, as `list_lit_on_screen` says.
    fn list_lit_in_view(&mut self, name: &'static str) {
        self.check(
            name,
            list_lit_on_screen(),
            "the row is drawn outside the table's rectangle",
        );
    }

    /// The same, after `frames` more frames.
    fn key_later(&mut self, frames: u32, key: egui::Key, modifiers: egui::Modifiers) {
        for pressed in [true, false] {
            self.after(
                frames,
                egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                },
            );
        }
    }

    /// The input whose wait is over.
    fn due(&mut self) -> Vec<Input> {
        let mut out = Vec::new();
        while let Some((wait, _)) = self.queue.front() {
            if *wait > 0 {
                if let Some(front) = self.queue.front_mut() {
                    front.0 -= 1;
                }
                break;
            }
            if let Some((_, input)) = self.queue.pop_front() {
                out.push(input);
            }
        }
        out
    }

    /// What has the keyboard, by the name a screen reader is given — from
    /// the tree of the frame before — and where it is drawn.
    fn keyboard_at(&self, ctx: &egui::Context) -> Option<(String, egui::Rect)> {
        let id = ctx.memory(|m| m.focused())?;
        let node = self.tree.as_ref()?.get(id)?;
        let name = crate::a11y::Tree::name(node)?;
        let b = node.bounds()?;
        Some((
            name.to_owned(),
            egui::Rect::from_min_max(
                egui::pos2(b.x0 as f32, b.y0 as f32),
                egui::pos2(b.x1 as f32, b.y1 as f32),
            ),
        ))
    }

    /// The keyboard's walk through the window, off screen — the last steps of
    /// the pass: from nowhere onto the map, on through the sidebar, the
    /// toolbar and the legend, and round to the map again; and the click on
    /// the legend, which highlights a kind of file. Returns the step to go on
    /// with — the same one, while Tab is still bringing the keyboard
    /// somewhere — and `None` until the step's time has come.
    fn keyboard_walk_step(&mut self, ctx: &egui::Context, app: &mut App, step: u32) -> Option<u32> {
        let none = egui::Modifiers::NONE;
        let tab = egui::Key::Tab;
        let focused = |ctx: &egui::Context| ctx.memory(|m| m.focused());
        let name = |test: &Self, ctx: &egui::Context| test.keyboard_at(ctx).map(|(n, _)| n);
        let on = |test: &Self, ctx: &egui::Context, starts: &str| {
            name(test, ctx).is_some_and(|n| n.starts_with(starts))
        };
        // the keyboard's ring round what has it, and the only one
        let ringed = |test: &Self, ctx: &egui::Context| {
            test.keyboard_at(ctx).is_some_and(|(_, at)| {
                super::hotspot("focus-ring", 0) == Some(at)
                    && super::hotspot("focus-ring", 1).is_none()
            })
        };
        let ready = self.wait(0.3) && self.queue.is_empty();
        // on the map: the toolkit's focus on its widget, and the keyboard on it
        let on_map = |app: &App, ctx: &egui::Context| {
            app.map_id.is_some() && focused(ctx) == app.map_id && app.keyboard.is_some()
        };
        let first = app
            .roots
            .first()
            .map(|r| r.display_name())
            .unwrap_or_default();
        let top: Vec<String> = app
            .top_files
            .iter()
            .take(2)
            .map(|t| format!("{}, ", t.name))
            .collect();
        let largest = crate::kind::ALL
            .iter()
            .max_by_key(|k| app.kind_bytes[k.index()])
            .copied();
        let largest_label = largest
            .map(|k| format!("{}, ", k.label()))
            .unwrap_or_default();
        match step {
            // 0: the window as the walk needs it — the sidebar shown, nothing
            // up over it, the keyboard nowhere — then Tab
            0 if ready => {
                app.sidebar_hidden = false;
                app.menu = None;
                app.view_menu = None;
                app.list_view = None;
                app.highlight_kind = None;
                leave_everything(app, ctx);
                self.walk_tries = 0;
                self.check(
                    "before the walk, nothing has the keyboard",
                    focused(ctx).is_none() && app.keyboard.is_none(),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY Tab (from nowhere, for the walk)");
                self.key(tab, none);
            }
            // 1: on the map, the first stop; Tab
            1 if ready => {
                self.check(
                    "from nowhere, Tab brings the keyboard to the map — the first stop",
                    on_map(app, ctx),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY Tab (off the map)");
                self.key(tab, none);
            }
            // 2: the sidebar's field, which shows the keyboard its own way;
            // Tab, Tab — past the way to a folder, onto Scan
            2 if ready => {
                self.check(
                    "Tab takes the keyboard from the map to the first control of the sidebar, the field a path is typed in — and off the map",
                    app.path_box.is_some()
                        && focused(ctx) == app.path_box
                        && app.keyboard.is_none()
                        && super::hotspot("focus-ring", 0).is_none(),
                    format!(
                        "{:?}, the field {:?}, the focus {:?}, the keyboard {:?}, a ring {:?}",
                        name(self, ctx),
                        app.path_box,
                        focused(ctx),
                        app.keyboard,
                        super::hotspot("focus-ring", 0)
                    ),
                );
                self.key_later(0, tab, none);
                self.key_later(3, tab, none);
            }
            // 3: on Scan, the ring round it; Tab
            3 if ready => {
                self.check(
                    "and on past the way to a folder dialog onto Scan — the keyboard's ring round it, and the only one",
                    on(self, ctx, "Scan") && ringed(self, ctx),
                    format!(
                        "{:?}, the ring at {:?}",
                        name(self, ctx),
                        super::hotspot("focus-ring", 0)
                    ),
                );
                self.key(tab, none);
            }
            // 4: on the first of the favourites, each a button of its own;
            // Tab ×4
            4 if ready => {
                self.check(
                    "a favourite is a stop of its own: Home",
                    on(self, ctx, "Home"),
                    format!("{:?}", name(self, ctx)),
                );
                for wait in [0, 3, 6, 9] {
                    self.key_later(wait, tab, none);
                }
            }
            // 5: on the last of them; Tab — onto the row of a location
            5 if ready => {
                self.check(
                    "and so is the last: Entire Disk",
                    on(self, ctx, "Entire Disk"),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY Tab (onto the locations)");
                self.key(tab, none);
                self.walk_tries = 0;
            }
            // 6: on a location's row; Tab until the largest files, one stop
            6 if ready => {
                if self.walk_tries == 0 {
                    self.check(
                        "Tab comes to the row of a location",
                        on(self, ctx, &format!("{first}, ")),
                        format!("{:?}", name(self, ctx)),
                    );
                }
                if top.first().is_some_and(|t| on(self, ctx, t)) {
                    let presses = self.walk_tries;
                    self.walk_tries = 0;
                    self.check(
                        "and on past each location's row and its two buttons to the largest files — one stop for all of them",
                        true,
                        format!("{} more presses of Tab", presses),
                    );
                } else if self.walk_tries < 16 {
                    self.walk_tries += 1;
                    println!("[selftest] KEY Tab (past a location's rows)");
                    self.key(tab, none);
                    return Some(step);
                } else {
                    self.check(
                        "and on past each location's row and its two buttons to the largest files — one stop for all of them",
                        false,
                        format!("{:?} after {} presses", name(self, ctx), self.walk_tries),
                    );
                    self.walk_tries = 0;
                }
            }
            // 7: on the first of the largest files, the ring round it; ↓
            7 if ready => {
                self.check(
                    "Tab comes to the largest files with the keyboard on the first, the ring round it",
                    top.first().is_some_and(|t| on(self, ctx, t)) && ringed(self, ctx),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY ↓ (along the largest files)");
                self.key(egui::Key::ArrowDown, none);
            }
            // 8: on the second; ↑
            8 if ready => {
                self.check(
                    "↓ goes to the second",
                    top.get(1).is_some_and(|t| on(self, ctx, t)),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY ↑ (back up them)");
                self.key(egui::Key::ArrowUp, none);
            }
            // 9: on the first again; ↑ once more
            9 if ready => {
                self.check(
                    "↑ back to the first",
                    top.first().is_some_and(|t| on(self, ctx, t)) && app.keyboard.is_none(),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY ↑ (at the top of them)");
                self.key(egui::Key::ArrowUp, none);
            }
            // 10: still on the first: the list does not let the keyboard go
            // at its top; Tab
            10 if ready => {
                self.check(
                    "and ↑ once more stays: the top of the list is where the keyboard stops",
                    top.first().is_some_and(|t| on(self, ctx, t)),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY Tab (onto the sidebar's splitter)");
                self.key(tab, none);
            }
            // 11: on the splitter, the ring round it; →
            11 if ready => {
                self.walk_width = sidebar_width(app, ctx);
                self.check(
                    "Tab comes to the splitter of the sidebar, the ring round it",
                    on(self, ctx, "Resize panel") && ringed(self, ctx) && self.walk_width.is_some(),
                    format!(
                        "{:?}, the ring at {:?}, the sidebar {:?} wide",
                        name(self, ctx),
                        super::hotspot("focus-ring", 0),
                        self.walk_width
                    ),
                );
                println!("[selftest] KEY → (on the splitter)");
                self.key(egui::Key::ArrowRight, none);
            }
            // 12: the sidebar is the wider for it; ←
            12 if ready => {
                self.check(
                    "→ on the splitter moves the edge of the sidebar",
                    sidebar_width(app, ctx) == self.walk_width.map(|w| w + 8.0),
                    format!(
                        "{:?} wide, was {:?}",
                        sidebar_width(app, ctx),
                        self.walk_width
                    ),
                );
                println!("[selftest] KEY ← (on the splitter)");
                self.key(egui::Key::ArrowLeft, none);
            }
            // 13: and back; Tab — onto the toolbar
            13 if ready => {
                self.check(
                    "← moves it back, the keyboard still on the splitter",
                    sidebar_width(app, ctx) == self.walk_width && on(self, ctx, "Resize panel"),
                    format!("{:?} wide", sidebar_width(app, ctx)),
                );
                println!("[selftest] KEY Tab (onto the toolbar)");
                self.key(tab, none);
            }
            // 14: on the sidebar's toggle; Space
            14 if ready => {
                self.check(
                    "Tab goes on from the splitter to the first button of the toolbar",
                    matches!(
                        name(self, ctx).as_deref(),
                        Some("Hide Sidebar" | "Show Sidebar")
                    ) && ringed(self, ctx),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY Space (on the sidebar's toggle)");
                self.key(egui::Key::Space, none);
            }
            // 15: hidden, the keyboard still on the toggle, now the other
            // way — though the window changed about it; Enter
            15 if ready => {
                self.check(
                    "the space bar hides the sidebar, and the keyboard stays on its toggle",
                    app.sidebar_hidden && on(self, ctx, "Show Sidebar") && ringed(self, ctx),
                    format!(
                        "hidden: {}, the keyboard on {:?}",
                        app.sidebar_hidden,
                        name(self, ctx)
                    ),
                );
                println!("[selftest] KEY Enter (on the toggle)");
                self.key(egui::Key::Enter, none);
            }
            // 16: shown again; Tab — onto the history, one segmented control
            16 if ready => {
                self.check(
                    "Enter shows the sidebar again, the keyboard on the toggle still",
                    !app.sidebar_hidden && on(self, ctx, "Hide Sidebar"),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY Tab (onto the history)");
                self.key(tab, none);
            }
            // 17: on the first segment that can be used; →
            17 if ready => {
                self.walk_segment = name(self, ctx);
                self.check(
                    "Tab comes to the history — one stop for the whole segmented control, the keyboard on the first segment that can be used",
                    matches!(
                        self.walk_segment.as_deref(),
                        Some("Back" | "Forward" | "Up One Level")
                    ) && ringed(self, ctx),
                    format!("{:?}", self.walk_segment),
                );
                println!("[selftest] KEY → (along the history)");
                self.key(egui::Key::ArrowRight, none);
            }
            // 18: on the next along, or the same where it is the last; Tab
            // until More Options, past the crumbs of the path
            18 if ready => {
                let history: Vec<&str> = [
                    app.can_back().then_some("Back"),
                    app.can_forward().then_some("Forward"),
                    app.current.is_some().then_some("Up One Level"),
                ]
                .into_iter()
                .flatten()
                .collect();
                let was = self.walk_segment.clone().unwrap_or_default();
                let at = history.iter().position(|n| *n == was).unwrap_or(0);
                let want = history.get(at + 1).or(history.get(at)).copied();
                if self.walk_tries == 0 {
                    self.check(
                        "→ goes along the segments of the history — and stays on the last",
                        name(self, ctx).as_deref() == want,
                        format!("on {:?}, was {was:?}", name(self, ctx)),
                    );
                    self.walk_tries = 1;
                    println!("[selftest] KEY Tab (on through the path)");
                    self.key(tab, none);
                    return Some(step);
                }
                if on(self, ctx, "More Options") {
                    self.walk_tries = 0;
                    self.check(
                        "and on past the path to More Options, the ring round it",
                        ringed(self, ctx),
                        format!("{:?}", name(self, ctx)),
                    );
                    println!("[selftest] KEY Enter (on More Options)");
                    self.key(egui::Key::Enter, none);
                } else if self.walk_tries < 12 {
                    self.walk_tries += 1;
                    println!("[selftest] KEY Tab (on through the path)");
                    self.key(tab, none);
                    return Some(step);
                } else {
                    self.check(
                        "and on past the path to More Options, the ring round it",
                        false,
                        format!("{:?} after {} presses", name(self, ctx), self.walk_tries),
                    );
                    self.walk_tries = 0;
                }
            }
            // 19: the menu is open, the keyboard where it was; Esc
            19 if ready => {
                self.check(
                    "Enter opens the options menu, and the keyboard stays on its button",
                    app.view_menu.is_some() && on(self, ctx, "More Options"),
                    format!(
                        "the menu is {:?}, the keyboard on {:?}",
                        app.view_menu,
                        name(self, ctx)
                    ),
                );
                println!("[selftest] KEY Escape (closing the menu)");
                self.key(egui::Key::Escape, none);
            }
            // 20: closed; Tab — onto the legend
            20 if ready => {
                self.check(
                    "Esc closes the menu, the keyboard where it was",
                    app.view_menu.is_none() && on(self, ctx, "More Options"),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY Tab (onto the legend)");
                self.key(tab, none);
            }
            // 21: on the kind there is most of, the ring round its chip; Enter
            21 if ready => {
                self.walk_kind = largest;
                self.check(
                    "Tab comes to the legend — one stop for it, the ring round the kind there is most of",
                    largest.is_some() && on(self, ctx, &largest_label) && ringed(self, ctx),
                    format!(
                        "{:?}, the ring at {:?}",
                        name(self, ctx),
                        super::hotspot("focus-ring", 0)
                    ),
                );
                println!("[selftest] KEY Enter (on a kind of file)");
                self.key(egui::Key::Enter, none);
            }
            // 22: every file of that kind is highlighted; Enter
            22 if ready => {
                self.check(
                    "Enter on a kind of file highlights every file of it on the map",
                    app.highlight_kind == self.walk_kind && self.walk_kind.is_some(),
                    format!("{:?}", app.highlight_kind),
                );
                println!("[selftest] KEY Enter (on the kind again)");
                self.key(egui::Key::Enter, none);
            }
            // 23: not any more; Tab
            23 if ready => {
                self.check(
                    "and Enter again lets it be",
                    app.highlight_kind.is_none(),
                    format!("{:?}", app.highlight_kind),
                );
                println!("[selftest] KEY Tab (round to the map)");
                self.key(tab, none);
            }
            // 24: round to the map
            24 if ready => {
                self.check(
                    "and Tab rounds to the map, the keyboard on it",
                    on_map(app, ctx),
                    format!("{:?}", name(self, ctx)),
                );
                // the pointer next: on the legend, with the keyboard nowhere
                leave_everything(app, ctx);
            }
            // 25: nothing has the keyboard; click a kind in the legend
            25 if ready => {
                self.check(
                    "with the pointer next, the keyboard is nowhere",
                    focused(ctx).is_none() && app.keyboard.is_none(),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] CLICK a kind in the legend");
                if let Some(k) = self.walk_kind {
                    self.click_hotspot(k.label());
                }
            }
            // 26: highlighted by the click; click it again
            26 if ready => {
                self.check(
                    "a click on a kind in the legend highlights every file of it on the map",
                    app.highlight_kind == self.walk_kind && self.walk_kind.is_some(),
                    format!("{:?}", app.highlight_kind),
                );
                println!("[selftest] CLICK the kind again");
                if let Some(k) = self.walk_kind {
                    self.click_hotspot(k.label());
                }
            }
            // 27: off again; the keyboard nowhere, and ⇧Tab from nowhere
            27 if ready => {
                self.check(
                    "and a click on it again lets it be",
                    app.highlight_kind.is_none(),
                    format!("{:?}", app.highlight_kind),
                );
                leave_everything(app, ctx);
                println!("[selftest] KEY ⇧Tab (from nowhere)");
                self.key(tab, egui::Modifiers::SHIFT);
            }
            // 28: on the map, as from Tab
            28 if ready => {
                self.check(
                    "from nowhere, ⇧Tab brings the keyboard to the map too",
                    on_map(app, ctx),
                    format!("{:?}", name(self, ctx)),
                );
                println!("[selftest] KEY ⇧Tab (off the map, the other way)");
                self.key(tab, egui::Modifiers::SHIFT);
            }
            // 29: round the other way: the last stop is the legend
            29 if ready => {
                self.check(
                    "and ⇧Tab from the map goes back round to the last stop, the legend",
                    largest.is_some() && on(self, ctx, &largest_label) && app.keyboard.is_none(),
                    format!("{:?}", name(self, ctx)),
                );
            }
            _ => return None,
        }
        Some(step + 1)
    }

    /// The keyboard's walk through the window, in a window — the keys pressed
    /// on the keyboard. What has it is told without the tree a screen reader
    /// is given, which a window builds only when it is asked for: by the
    /// widget ids `App` keeps, and by where the controls are drawn.
    fn window_walk_step(&mut self, ctx: &egui::Context, app: &mut App, step: u32) -> Option<u32> {
        use crate::platform::{press_key, press_keys};
        let focused = |ctx: &egui::Context| ctx.memory(|m| m.focused());
        // the keyboard is on the control drawn where the hotspot `name` is
        let on = |ctx: &egui::Context, name: &str| {
            focused(ctx).is_some_and(|id| {
                ctx.read_response(id)
                    .is_some_and(|r| Some(r.rect) == super::hotspot(name, 0))
            })
        };
        // and the ring is round it, the only one
        let ringed = |name: &str| {
            super::hotspot(name, 0).is_some()
                && super::hotspot("focus-ring", 0) == super::hotspot(name, 0)
                && super::hotspot("focus-ring", 1).is_none()
        };
        let tab = || press_key(Key::Tab, false, false, false);
        let enter = || press_key(Key::Enter, false, false, false);
        let on_map = |app: &App, ctx: &egui::Context| {
            app.map_id.is_some() && focused(ctx) == app.map_id && app.keyboard.is_some()
        };
        if !self.wait(0.5) {
            return None;
        }
        match step {
            // 0: the window as the walk needs it — the sidebar shown, nothing
            // up over it, the keyboard nowhere — then Tab
            0 => {
                app.sidebar_hidden = false;
                app.menu = None;
                app.view_menu = None;
                app.list_view = None;
                app.highlight_kind = None;
                leave_everything(app, ctx);
                self.walk_tries = 0;
                self.check(
                    "before the walk, nothing has the keyboard",
                    focused(ctx).is_none() && app.keyboard.is_none(),
                    format!("{:?}", app.keyboard),
                );
                println!("[selftest] KEY Tab (from nowhere, for the walk)");
                self.check(
                    "Tab is pressed on the keyboard",
                    tab(),
                    "no window to send it to",
                );
            }
            // 1: on the map, the first stop; Tab
            1 => {
                self.check(
                    "Tab, on the keyboard, brings it from nowhere to the map — the first stop",
                    on_map(app, ctx),
                    format!("{:?}", app.keyboard),
                );
                println!("[selftest] KEY Tab (off the map)");
                self.check(
                    "Tab is pressed on the keyboard once more",
                    tab(),
                    "no window to send it to",
                );
            }
            // 2: the sidebar's field; Tab
            2 => {
                self.check(
                    "and from the map to the first control of the sidebar — and off the map",
                    app.path_box.is_some()
                        && focused(ctx) == app.path_box
                        && app.keyboard.is_none(),
                    format!("{:?}", app.keyboard),
                );
                println!("[selftest] KEY Tab (on to the way to a folder)");
                self.check(
                    "Tab is pressed on the keyboard",
                    tab(),
                    "no window to send it to",
                );
            }
            // 3: on the way to a folder — which a check never presses; Tab
            3 => {
                self.check(
                    "on to the button that opens the way to a folder — which a check never presses",
                    on(ctx, "choose-folder"),
                    format!(
                        "the ring at {:?}, the button at {:?}",
                        super::hotspot("focus-ring", 0),
                        super::hotspot("choose-folder", 0)
                    ),
                );
                println!("[selftest] KEY Tab (on to Scan)");
                self.check(
                    "Tab is pressed on the keyboard",
                    tab(),
                    "no window to send it to",
                );
            }
            // 4: on Scan, the ring round it — a picture of it
            4 => {
                self.check(
                    "and on to Scan, the keyboard's ring round it",
                    ringed("scan"),
                    format!(
                        "the ring at {:?}, Scan at {:?}",
                        super::hotspot("focus-ring", 0),
                        super::hotspot("scan", 0)
                    ),
                );
                println!("[selftest] SHOT walk-scan");
            }
            // 5: the picture taken; Tab, on through the sidebar
            5 if self.wait(1.6) => {
                self.check("the keyboard rests on Scan", on(ctx, "scan"), "");
                println!("[selftest] KEY Tab (on through the sidebar)");
                self.check(
                    "Tab is pressed on the keyboard",
                    tab(),
                    "no window to send it to",
                );
                self.walk_tries = 1;
            }
            // 6: Tab until the sidebar's toggle — past the favourites, the
            // rows of the locations and their buttons, the largest files and
            // the splitter; Enter there
            6 => {
                if on(ctx, "sidebar-toggle") {
                    self.check(
                        "Tab comes on through the rows of the sidebar to the toolbar's first button",
                        true,
                        format!("{} presses", self.walk_tries),
                    );
                    println!("[selftest] KEY Enter (on the sidebar's toggle)");
                    self.check(
                        "Enter is pressed on the keyboard",
                        enter(),
                        "no window to send it to",
                    );
                } else if self.walk_tries < 40 {
                    self.walk_tries += 1;
                    println!("[selftest] KEY Tab (on through the sidebar)");
                    self.check(
                        "Tab is pressed on the keyboard",
                        tab(),
                        "no window to send it to",
                    );
                    return Some(step);
                } else {
                    self.check(
                        "Tab comes on through the rows of the sidebar to the toolbar's first button",
                        false,
                        "forty presses did not bring it there",
                    );
                }
            }
            // 7: hidden, the keyboard still on the toggle; Enter
            7 => {
                self.check(
                    "Enter hides the sidebar, and the keyboard stays on its toggle",
                    app.sidebar_hidden && on(ctx, "sidebar-toggle"),
                    format!(
                        "hidden: {}, the ring at {:?}",
                        app.sidebar_hidden,
                        super::hotspot("focus-ring", 0)
                    ),
                );
                println!("[selftest] KEY Enter (on the toggle again)");
                self.check(
                    "Enter is pressed on the keyboard",
                    enter(),
                    "no window to send it to",
                );
            }
            // 8: shown again; ⇧Tab — back onto the splitter
            8 => {
                self.check(
                    "and Enter shows the sidebar again, the keyboard on the toggle still",
                    !app.sidebar_hidden && on(ctx, "sidebar-toggle"),
                    format!("hidden: {}", app.sidebar_hidden),
                );
                println!("[selftest] KEY ⇧Tab (back onto the splitter)");
                self.check(
                    "⇧Tab is pressed on the keyboard",
                    press_keys(Key::Tab, false, false, false, true),
                    "no window to send it to",
                );
            }
            // 9: on the splitter, the ring round it; →
            9 => {
                self.walk_width = sidebar_width(app, ctx);
                self.check(
                    "⇧Tab goes back onto the splitter of the sidebar, the ring round it",
                    app.splitter.is_some()
                        && focused(ctx) == app.splitter
                        && super::hotspot("focus-ring", 0).is_some()
                        && super::hotspot("focus-ring", 1).is_none(),
                    format!(
                        "the ring at {:?}, the sidebar {:?} wide",
                        super::hotspot("focus-ring", 0),
                        self.walk_width
                    ),
                );
                println!("[selftest] KEY → (on the splitter)");
                self.check(
                    "→ is pressed on the keyboard",
                    press_key(Key::Right, false, false, false),
                    "no window to send it to",
                );
            }
            // 10: the sidebar is the wider for it; ←
            10 => {
                self.check(
                    "→, on the keyboard, moves the edge of the sidebar",
                    sidebar_width(app, ctx) == self.walk_width.map(|w| w + 8.0),
                    format!(
                        "{:?} wide, was {:?}",
                        sidebar_width(app, ctx),
                        self.walk_width
                    ),
                );
                println!("[selftest] KEY ← (on the splitter)");
                self.check(
                    "← is pressed on the keyboard",
                    press_key(Key::Left, false, false, false),
                    "no window to send it to",
                );
            }
            // 11: and back; Tab — onto the toolbar
            11 => {
                self.check(
                    "← moves it back, the keyboard still on the splitter",
                    sidebar_width(app, ctx) == self.walk_width && focused(ctx) == app.splitter,
                    format!("{:?} wide", sidebar_width(app, ctx)),
                );
                println!("[selftest] KEY Tab (on to the toolbar)");
                self.check(
                    "Tab is pressed on the keyboard",
                    tab(),
                    "no window to send it to",
                );
                self.walk_tries = 0;
            }
            // 12: on the toggle; Tab until More Options
            12 => {
                if self.walk_tries == 0 {
                    self.walk_tries = 1;
                    self.check(
                        "Tab goes on from the splitter to the sidebar's toggle",
                        on(ctx, "sidebar-toggle") && ringed("sidebar-toggle"),
                        format!("the ring at {:?}", super::hotspot("focus-ring", 0)),
                    );
                    println!("[selftest] KEY Tab (on through the toolbar)");
                    self.check(
                        "Tab is pressed on the keyboard",
                        tab(),
                        "no window to send it to",
                    );
                    return Some(step);
                }
                if on(ctx, "more") {
                    self.check(
                        "and on through the history and the path to More Options",
                        true,
                        format!("{} presses", self.walk_tries),
                    );
                    println!("[selftest] KEY Enter (on More Options)");
                    self.check(
                        "Enter is pressed on the keyboard",
                        enter(),
                        "no window to send it to",
                    );
                } else if self.walk_tries < 20 {
                    self.walk_tries += 1;
                    println!("[selftest] KEY Tab (on through the toolbar)");
                    self.check(
                        "Tab is pressed on the keyboard",
                        tab(),
                        "no window to send it to",
                    );
                    return Some(step);
                } else {
                    self.check(
                        "and on through the history and the path to More Options",
                        false,
                        "twenty presses did not bring it there",
                    );
                }
            }
            // 13: the menu is open, the keyboard where it was; Esc
            13 => {
                self.check(
                    "Enter opens the options menu, and the keyboard stays on its button",
                    app.view_menu.is_some() && on(ctx, "more"),
                    format!(
                        "the menu is {:?}, the ring at {:?}",
                        app.view_menu,
                        super::hotspot("focus-ring", 0)
                    ),
                );
                println!("[selftest] KEY Escape (closing the menu)");
                self.check(
                    "Escape is pressed on the keyboard",
                    press_key(Key::Escape, false, false, false),
                    "no window to send it to",
                );
            }
            // 14: closed; Tab — onto the legend
            14 => {
                self.check(
                    "Esc closes the menu, the keyboard where it was",
                    app.view_menu.is_none() && on(ctx, "more"),
                    format!("the menu is {:?}", app.view_menu),
                );
                println!("[selftest] KEY Tab (onto the legend)");
                self.check(
                    "Tab is pressed on the keyboard",
                    tab(),
                    "no window to send it to",
                );
            }
            // 15: the ring round a kind of file — a picture of it
            15 => {
                let ring = super::hotspot("focus-ring", 0);
                self.walk_kind = crate::kind::ALL
                    .iter()
                    .find(|k| {
                        super::hotspot(k.label(), 0).is_some()
                            && super::hotspot(k.label(), 0) == ring
                    })
                    .copied();
                self.check(
                    "Tab comes to the legend, the keyboard's ring round a kind of file",
                    self.walk_kind.is_some() && super::hotspot("focus-ring", 1).is_none(),
                    format!("the ring at {ring:?}"),
                );
                println!("[selftest] SHOT walk-legend");
            }
            // 16: the picture taken; Enter
            16 if self.wait(1.6) => {
                println!("[selftest] KEY Enter (on a kind of file)");
                self.check(
                    "Enter is pressed on the keyboard",
                    enter(),
                    "no window to send it to",
                );
            }
            // 17: every file of that kind is highlighted; Enter
            17 => {
                self.check(
                    "Enter, on the keyboard, highlights every file of that kind on the map",
                    app.highlight_kind == self.walk_kind && self.walk_kind.is_some(),
                    format!("{:?}", app.highlight_kind),
                );
                println!("[selftest] KEY Enter (on the kind again)");
                self.check(
                    "Enter is pressed on the keyboard",
                    enter(),
                    "no window to send it to",
                );
            }
            // 18: let be; Tab
            18 => {
                self.check(
                    "and Enter again lets it be",
                    app.highlight_kind.is_none(),
                    format!("{:?}", app.highlight_kind),
                );
                println!("[selftest] KEY Tab (round to the map)");
                self.check(
                    "Tab is pressed on the keyboard",
                    tab(),
                    "no window to send it to",
                );
            }
            // 19: round to the map
            19 => {
                self.check(
                    "Tab rounds to the map, the keyboard on it",
                    on_map(app, ctx),
                    format!("{:?}", app.keyboard),
                );
            }
            _ => return None,
        }
        Some(step + 1)
    }

    /// Print the verdict and exit: 0 when every check passed, 1 otherwise.
    fn conclude(&mut self) -> ! {
        let pass = self.verdict();
        std::process::exit(if pass { 0 } else { 1 });
    }

    /// The two lines a run ends with. True when every check passed.
    fn verdict(&mut self) -> bool {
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
        pass
    }

    /// The end of a run in a window, once every check has passed. The
    /// program is not stopped from here: the window is closed the way its
    /// red button closes it, and that alone must end the program — the
    /// promise that closing the window leaves nothing behind. A watchdog
    /// says so, and fails the run, if the program is still going five
    /// seconds later; nothing else can end it with the code 0 meanwhile.
    fn end_by_closing(&mut self) {
        if !self.verdict() {
            std::process::exit(1);
        }
        println!(
            "[selftest] CLOSE the window, as its red button does: the program must end by itself"
        );
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(5));
            eprintln!(
                "[selftest] CHECK the program ends when its window is closed FAIL — still running 5 s afterwards"
            );
            eprintln!("[selftest] RESULT FAIL");
            std::process::exit(1);
        });
        if !crate::platform::close_window() {
            eprintln!(
                "[selftest] CHECK the program ends when its window is closed FAIL — there is no window to close"
            );
            eprintln!("[selftest] RESULT FAIL");
            std::process::exit(1);
        }
        // from here on the frames only wait for the close to arrive
        self.phase = 83;
    }

    fn finish(&mut self, _ctx: &egui::Context) {
        self.conclude();
    }

    // -- a rescan, and a removed location -----------------------------------
    //
    // Either leaves a whole tree behind. It must be gone afterwards — the
    // memory with it, which is why "alive" is counted over every index the
    // arena ever handed out, not over what the locations reach.

    /// The rescan is over: the same folder is back, the tree it replaced is
    /// gone, and nothing shown points into it.
    fn verify_rescan(&mut self, app: &App) {
        let Some(b) = self.before.take() else {
            return;
        };
        let Some(r) = app.roots.iter().find(|r| r.rid == b.rid) else {
            self.check("rescan keeps the location", false, "it is gone");
            return;
        };
        let (new, old) = (r.node, b.node);
        let nodes = &app.arena.nodes;
        let n = &nodes[new as usize];
        let (files, size) = (
            b.files + b.back.map_or(0, |back| back.0),
            b.size + b.back.map_or(0, |back| back.1),
        );
        self.check(
            "rescan reads the tree again",
            new != old && !n.dead,
            format!("root {old} became {new}"),
        );
        self.check(
            "rescan brings back the same folder",
            n.files == files && n.size == size && app.arena.child_count(new) == b.children,
            format!(
                "{} files, {} (was {}, {}); {} folders in the root (was {})",
                human_count(n.files),
                human_size(n.size),
                human_count(b.files),
                human_size(b.size),
                human_count(app.arena.child_count(new) as u64),
                human_count(b.children as u64)
            ),
        );
        self.check(
            "the view is in the new tree",
            app.current == Some(new),
            format!("view is {:?}", app.current),
        );
        self.check(
            "the tree before the rescan is gone",
            nodes[old as usize].dead,
            "",
        );
        self.check_tidy(app);
    }

    /// How long a step waits before the one after a screenshot: off screen
    /// `secs`, in a window long enough for the screenshot to be taken.
    fn dwell(&self, secs: f64) -> f64 {
        if self.windowed {
            secs.max(2.5)
        } else {
            secs
        }
    }

    /// How the scan that waits is: "scanning", "done" or "stopped".
    fn waiting_status(&self, app: &App) -> Option<&'static str> {
        app.roots
            .iter()
            .find(|r| r.rid == self.waiting_rid)
            .map(|r| match &r.status {
                RootStatus::Scanning => "scanning",
                RootStatus::Done { .. } => "done",
                RootStatus::Cancelled => "stopped",
            })
    }

    /// The scan that waits — the same steps in both passes. One is started
    /// that reads nothing and never ends. With somebody at the window it is
    /// left alone, and the status bar says what it waits for, with a Stop.
    /// Stopped, its line stays in the status bar with a Rescan, the place's
    /// row in the sidebar says how to read it again, and a search says it
    /// looks only in what was read — finding nothing, it says that too.
    /// Where nobody is at the window, it is stopped after `STALL_SECS`.
    /// Returns the step to go on with, and `None` until the step's time has
    /// come.
    fn waiting_scan_step(&mut self, ctx: &egui::Context, app: &mut App, step: u32) -> Option<u32> {
        match step {
            0 => {
                // a folder of its own, under the temporary folder — the only
                // place a check makes anything
                let dir = std::env::temp_dir()
                    .join("snout-selftest")
                    .join("waiting-folder");
                let _ = std::fs::remove_dir_all(&dir);
                std::fs::create_dir_all(&dir).expect("a folder for the scan that waits");
                self.roots_before = app.roots.len();
                // say at once what it waits for: the times are the window's own
                app.wait_show = Duration::ZERO;
                app.wait_hint = Duration::ZERO;
                // somebody is at the window
                app.unattended = false;
                app.add_location(dir.clone(), true);
                self.waiting_dir = Some(dir);
                self.waiting_rid = app.roots.last().map_or(0, |r| r.rid);
                println!("[selftest] SCAN one that reads nothing");
            }
            1 if self.wait(0.4) => {
                let status = self.waiting_status(app);
                self.check(
                    "a scan that reads nothing is left waiting while somebody is at the window",
                    status == Some("scanning") && app.stopped().next().is_none(),
                    format!("the scan is {status:?}"),
                );
                let line = app.status_shown.clone();
                self.check(
                    "the status bar says that the scan is waiting, and for what",
                    line.as_deref()
                        .is_some_and(|l| l.starts_with("Waiting for ") && l.contains(" to answer")),
                    format!("{line:?}"),
                );
                self.check(
                    "and, after a while, that macOS may be asking whether it may read the files",
                    line.as_deref()
                        .is_some_and(|l| l.contains("if macOS is asking")),
                    format!("{line:?}"),
                );
                self.check(
                    "with a Stop in the status bar",
                    super::hotspot("scan-stop", 0).is_some(),
                    "no Stop on screen",
                );
                self.check(
                    "and the map, with nothing in it yet, does not call the folder empty",
                    app.nothing_here() == Some("Reading this folder…"),
                    format!("{:?}", app.nothing_here()),
                );
                if self.windowed {
                    let file = crate::menu::outline()
                        .into_iter()
                        .find(|(t, _)| t == "File")
                        .map(|(_, items)| items);
                    self.check(
                        "and Stop Scan in the File menu",
                        file.as_deref()
                            .is_some_and(|items| items.iter().any(|t| t == "Stop Scan")),
                        format!("{file:?}"),
                    );
                }
                println!("[selftest] SHOT waiting");
                // the clock of the scan, put half a minute back: with somebody
                // at the window that must change nothing
                if let Some(s) = app.stall.as_mut() {
                    s.since = Instant::now() - Duration::from_secs(31);
                }
            }
            // in a window the view stays up a moment longer wherever a
            // screenshot belongs
            2 if self.wait(self.dwell(0.3)) => {
                let status = self.waiting_status(app);
                self.check(
                    "with somebody at the window, a scan is not stopped after 30 s — it goes on waiting",
                    status == Some("scanning") && app.error.is_none(),
                    format!(
                        "the scan is {status:?}, the error {:?}",
                        app.error.as_ref().map(|(e, _)| e.as_str())
                    ),
                );
                // in a window the pointer is not moved: what a click on Stop does
                if self.windowed {
                    app.stop_scans(|_| true);
                } else {
                    self.click_hotspot("scan-stop");
                }
            }
            3 if self.wait(0.5) && self.queue.is_empty() => {
                let status = self.waiting_status(app);
                self.check(
                    "Stop ends the scan — what was read stays, as part of the place",
                    status == Some("stopped") && !app.any_scanning(),
                    format!(
                        "the scan is {status:?}, {} scanning",
                        app.scanning_roots().count()
                    ),
                );
                let line = app.stopped_shown.clone();
                self.check(
                    "the status bar says the scan stopped, and goes on saying it",
                    line.as_deref()
                        .is_some_and(|l| l.starts_with("Scan of waiting-folder stopped")),
                    format!("{line:?}"),
                );
                self.check(
                    "with a Rescan in the status bar, and no Stop any more",
                    super::hotspot("scan-rescan", 0).is_some()
                        && super::hotspot("scan-stop", 0).is_none(),
                    format!(
                        "a Rescan on screen: {}",
                        super::hotspot("scan-rescan", 0).is_some()
                    ),
                );
                self.check(
                    "the map says the scan was stopped before anything was read",
                    app.nothing_here()
                        .is_some_and(|t| t.starts_with("The scan was stopped before anything")),
                    format!("{:?}", app.nothing_here()),
                );
                let row = app
                    .roots
                    .iter()
                    .find(|r| r.rid == self.waiting_rid)
                    .map(|r| {
                        super::sidebar::status_text(r, app.arena.nodes[r.node as usize].files)
                    });
                self.check(
                    "the place's row in the sidebar says the scan stopped, and how to read it again",
                    row.as_deref()
                        .is_some_and(|t| t.starts_with("Stopped early") && t.contains("Rescan")),
                    format!("{row:?}"),
                );
                println!("[selftest] SHOT stopped");
                // a query with matches: the first letter of the largest file
                app.search_query = search_query(app, app.roots.first().map_or(0, |r| r.node));
            }
            4 if self.wait(self.dwell(0.4)) => {
                let said = app.search_shown.clone();
                self.check(
                    "a search with matches says they are in what was read",
                    app.search_total > 0
                        && said.as_deref().is_some_and(|s| {
                            s.contains("matches in what was read") && s.contains("stopped")
                        }),
                    format!("{} matches, the list says {said:?}", app.search_total),
                );
                app.search_query = "zzz-no-file-of-that-name".to_owned();
            }
            5 if self.wait(0.4) => {
                let said = app.search_shown.clone();
                self.check(
                    "a search that finds nothing in what was read says so, and why",
                    app.search_total == 0
                        && said.as_deref().is_some_and(|s| {
                            s.starts_with("No matches in what was read") && s.contains("stopped")
                        }),
                    format!("{} matches, the list says {said:?}", app.search_total),
                );
                self.check(
                    "and offers to read the rest",
                    super::hotspot("search-rescan", 0).is_some(),
                    "no Rescan under the search field",
                );
                println!("[selftest] SHOT search-stopped");
            }
            6 if self.wait(self.dwell(0.1)) && self.queue.is_empty() => {
                // the Rescan under the search field: a click on it off screen,
                // in a window what a click on it does
                if self.windowed {
                    app.rescan_stopped();
                } else {
                    self.click_hotspot("search-rescan");
                }
            }
            7 if self.wait(0.6) && !app.any_scanning() => {
                app.search_query.clear();
                if let Some(id) = app.search_box {
                    ctx.memory_mut(|m| m.surrender_focus(id));
                }
                let status = self.waiting_status(app);
                let rescan_on = super::hotspot("scan-rescan", 0).is_some();
                self.check(
                    "Rescan reads the place again, and the line goes with it",
                    status == Some("done")
                        && app.stopped().next().is_none()
                        && app.stopped_shown.is_none()
                        && !rescan_on,
                    format!(
                        "the scan is {status:?}, the line {:?}, a Rescan on screen: {rescan_on}",
                        app.stopped_shown
                    ),
                );
                // the same scan with nobody at the window
                app.remove_root(self.waiting_rid);
                let dir = self
                    .waiting_dir
                    .clone()
                    .expect("the folder of the scan that waits");
                app.unattended = true;
                app.add_location(dir, true);
                self.waiting_rid = app.roots.last().map_or(0, |r| r.rid);
                println!("[selftest] SCAN one that reads nothing, with nobody at the window");
            }
            8 if self.wait(0.3) => {
                // the clock of that scan, put half a minute back
                if let Some(s) = app.stall.as_mut() {
                    s.since = Instant::now() - Duration::from_secs(31);
                }
            }
            9 if self.wait(0.4) => {
                let status = self.waiting_status(app);
                self.check(
                    "where nobody is at the window, a scan that reads nothing for 30 s is stopped",
                    status == Some("stopped") && !app.any_scanning(),
                    format!(
                        "the scan is {status:?}, {} scanning",
                        app.scanning_roots().count()
                    ),
                );
                let error = app.error.as_ref().map(|(e, _)| e.clone());
                self.check(
                    "and it says so",
                    error
                        .as_deref()
                        .is_some_and(|e| e.contains("read nothing for 30 s")),
                    format!("{error:?}"),
                );
                // nothing left behind: the location, the folder, the window as it was
                app.remove_root(self.waiting_rid);
                let gone = self.waiting_dir.take().is_some_and(|dir| {
                    let _ = std::fs::remove_dir_all(&dir);
                    // the folder made for it, if nothing else got in there
                    let _ = std::fs::remove_dir(dir.parent().unwrap_or(&dir));
                    !dir.exists()
                });
                app.error = None;
                app.wait_show = super::WAIT_SHOW;
                app.wait_hint = super::WAIT_HINT;
                app.unattended = true;
                self.check(
                    "the folder of the waiting scan is gone, and the window has its locations again",
                    gone && app.roots.len() == self.roots_before,
                    format!("{} locations, were {}", app.roots.len(), self.roots_before),
                );
                self.check_tidy(app);
                // and the view back in the first location, where a pass that
                // goes on from here reads it in again
                if let Some(node) = app.roots.first().map(|r| r.node) {
                    app.navigate_to(Some(node));
                }
            }
            _ => return None,
        }
        Some(step + 1)
    }

    /// What the frame gave a screen reader: every control a screen reader
    /// stops at is to have a role and a name. One that has not is said — each
    /// once — with what role it has and where it lies.
    fn read_the_tree(&mut self, tree: crate::a11y::Tree) {
        self.trees_read += 1;
        for (role, at) in tree.nameless() {
            let said = format!(
                "{role} at x {}–{}, y {}–{}",
                at.left(),
                at.right(),
                at.top(),
                at.bottom()
            );
            if self.nameless.insert(said.clone()) {
                self.check(
                    "a screen reader is given no control without a role and a name",
                    false,
                    said,
                );
            }
        }
        self.tree = Some(tree);
    }

    /// What macOS sends on when a screen reader presses the node of `role`
    /// called `name`: after `frames` more frames. Said when there is none.
    fn press_later(&mut self, tree: &crate::a11y::Tree, role: egui::Role, name: &str, frames: u32) {
        match tree.find(role, name) {
            Some((_, id, _)) => self.after(frames, crate::a11y::press(id)),
            None => self.check(
                "what a screen reader is to press is in the tree, by role and name",
                false,
                format!("{role:?} called {name:?}"),
            ),
        }
    }

    /// The first cell a screen reader is given that is a folder with
    /// something in it, with its share of the view.
    fn folder_cell(&self, app: &App) -> Option<(u32, f64)> {
        super::canvas::spoken_cells(app)
            .into_iter()
            .map(|(n, _, frac)| (n, frac))
            .find(|(n, _)| {
                let node = &app.arena.nodes[*n as usize];
                node.is_dir && node.first_child.is_some()
            })
    }

    /// The first cell a screen reader is given that is a file.
    fn file_cell(&self, app: &App) -> Option<(u32, f64)> {
        super::canvas::spoken_cells(app)
            .into_iter()
            .map(|(n, _, frac)| (n, frac))
            .find(|(n, _)| !app.arena.nodes[*n as usize].is_dir)
    }

    /// A screen reader's way through, off screen — the last steps of the
    /// pass. What macOS is given is read from the tree of the frame before
    /// (`read_the_tree`); what macOS sends on when someone presses a node in
    /// VoiceOver is sent for real, as the toolkit's own event. Returns the
    /// step to go on with, and `None` until the step's time has come.
    fn screen_reader_step(&mut self, ctx: &egui::Context, app: &mut App, step: u32) -> Option<u32> {
        use egui::accesskit::Live;
        use egui::accesskit::Toggled;
        use egui::Role;
        let toggled = |on: bool| Some(if on { Toggled::True } else { Toggled::False });
        let name_of = |app: &App, n: u32| app.arena.nodes[n as usize].name.clone();
        match step {
            // 0: the resting window, as a screen reader has it — then the way
            // to the folder as a list
            0 if self.wait(0.3) => {
                let Some(tree) = self.tree.clone() else {
                    self.check(
                        "the window is given to a screen reader as a tree of named controls",
                        false,
                        "no tree was built off screen",
                    );
                    return Some(READER_STEPS);
                };
                self.check(
                    "the window is given to a screen reader as a tree of named controls",
                    !tree.is_empty(),
                    format!("{} nodes", tree.len()),
                );
                let toggle = if app.sidebar_hidden {
                    "Show Sidebar"
                } else {
                    "Hide Sidebar"
                };
                let missing = tree.missing(&[
                    (Role::Group, "History"),
                    (Role::Button, toggle),
                    (Role::Button, "Back"),
                    (Role::Button, "Forward"),
                    (Role::Button, "Up One Level"),
                    (Role::SearchInput, "Search"),
                    (Role::Button, "More Options"),
                ]);
                self.check(
                    "with every control of the toolbar, by role and name",
                    missing.is_empty(),
                    format!("not found: {missing}"),
                );
                if !app.sidebar_hidden {
                    let mut wanted = vec![
                        (Role::TextInput, "Folder to scan"),
                        (Role::Button, "Choose a Folder…"),
                        (Role::DefaultButton, "Scan"),
                        (Role::SectionHeader, "Favorites"),
                        (Role::SectionHeader, "Locations"),
                    ];
                    if !app.top_files.is_empty() {
                        wanted.push((Role::SectionHeader, "Largest Files"));
                    }
                    let missing = tree.missing(&wanted);
                    self.check(
                        "and of the sidebar",
                        missing.is_empty(),
                        format!("not found: {missing}"),
                    );
                }
                let place = app
                    .roots
                    .first()
                    .map(|r| (r.node, r.display_name()))
                    .unwrap_or((0, String::new()));
                self.reader_root = Some(place.0);
                let rescan = format!("Rescan {}", place.1);
                let remove = format!("Remove {} from the window", place.1);
                let row = tree.starting(Role::Button, &format!("{}, ", place.1));
                self.check(
                    "with the row of the place, and the two buttons of it that show under the pointer only",
                    !row.is_empty() && tree.has(Role::Button, &rescan) && tree.has(Role::Button, &remove),
                    format!(
                        "{} rows, a Rescan: {}, a Remove: {}",
                        row.len(),
                        tree.has(Role::Button, &rescan),
                        tree.has(Role::Button, &remove)
                    ),
                );
                let maps = tree.starting(Role::List, "Map of ");
                let items = tree.of_role(Role::ListItem);
                // the cells hang under the map, and the first is the largest
                // cell in view — the largest is the first given
                let under = maps.first().is_some_and(|(_, map, _)| {
                    items.iter().all(|(_, id, _)| tree.is_under(*map, *id))
                });
                let first_is_largest = items.first().is_some_and(|(_, _, node)| {
                    super::canvas::spoken_cells(app)
                        .first()
                        .is_some_and(|(n, _, frac)| {
                            crate::a11y::Tree::name(node)
                                == Some(
                                    super::canvas::spoken_name(
                                        &app.arena.nodes[*n as usize],
                                        *frac,
                                    )
                                    .as_str(),
                                )
                        })
                });
                self.check(
                    "with the map as a list called by the folder, the largest cells under it, largest first, and the way to the folder as a list",
                    maps.len() == 1 && !items.is_empty() && under && first_is_largest
                        && tree.has(Role::Button, "Show this folder as a list"),
                    format!(
                        "{} maps, {} cells, under the map: {under}, the largest first: {first_is_largest} ({:?})",
                        maps.len(),
                        items.len(),
                        items.first().and_then(|(_, _, node)| crate::a11y::Tree::name(node))
                    ),
                );
                let status = tree.of_role(Role::Status);
                self.check(
                    "and a place that says the status line aloud as it changes",
                    status.len() == 1 && status[0].2.live() == Some(Live::Polite),
                    format!("{} status nodes", status.len()),
                );
                self.reader_view = Some(app.current);
                self.press_later(&tree, Role::Button, "Show this folder as a list", 0);
            }
            // 1: the folder as a list — the window as a screen reader has it
            1 if self.wait(0.5) && self.queue.is_empty() => {
                let tree = self.tree.clone().unwrap_or_default();
                let first = app
                    .list_view
                    .as_ref()
                    .and_then(|l| l.shown().first().copied())
                    .map(|k| {
                        let n = &app.arena.nodes[k as usize];
                        if n.is_dir {
                            format!("{}/, {}, folder", n.name, human_size(n.size))
                        } else {
                            format!("{}, {}", n.name, human_size(n.size))
                        }
                    });
                let missing = tree.missing(&[
                    (Role::Button, "Close"),
                    (Role::TextInput, "Filter"),
                    (Role::ColumnHeader, "Name"),
                ]);
                let headers = tree.of_role(Role::ColumnHeader).len();
                let row = first
                    .as_deref()
                    .is_some_and(|name| tree.has(Role::Button, name));
                self.check(
                    "the way in, pressed by a screen reader, opens the folder as a list — with the window's close button, filter, headers and rows, each named",
                    app.list_view.is_some()
                        && missing.is_empty()
                        && headers >= 2
                        && row,
                    format!(
                        "the list is {:?}, not found: {missing}, {headers} headers, the first row {:?} in the tree: {row}",
                        app.list_view.as_ref().map(|l| l.node),
                        first
                    ),
                );
                self.key(egui::Key::Escape, egui::Modifiers::NONE);
            }
            // 2: closed — then the largest folder
            2 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Esc closes the list again",
                    app.list_view.is_none() && self.reader_view == Some(app.current),
                    format!(
                        "the list is {:?}, the view is {:?}",
                        app.list_view.as_ref().map(|l| l.node),
                        app.current
                    ),
                );
                let tree = self.tree.clone().unwrap_or_default();
                if let Some((n, frac)) = self.folder_cell(app) {
                    self.reader_node = Some(n);
                    self.press_later(
                        &tree,
                        Role::ListItem,
                        &super::canvas::spoken_name(&app.arena.nodes[n as usize], frac),
                        0,
                    );
                } else {
                    self.check("a folder with something in it is in view", false, "none is");
                }
            }
            // 3: in the folder — then Up One Level
            3 if self.wait(0.7) && self.queue.is_empty() => {
                self.check(
                    "a cell of the map, pressed by a screen reader, opens the folder",
                    app.current.is_some() && app.current == self.reader_node,
                    format!(
                        "the view is {:?}, the folder {:?}",
                        app.current, self.reader_node
                    ),
                );
                let tree = self.tree.clone().unwrap_or_default();
                self.press_later(&tree, Role::Button, "Up One Level", 0);
            }
            // 4: back up — then the largest file's row in the sidebar
            4 if self.wait(0.7) && self.queue.is_empty() => {
                self.check(
                    "and Up One Level, pressed the same way, goes back up",
                    self.reader_view == Some(app.current),
                    format!("the view is {:?}, was {:?}", app.current, self.reader_view),
                );
                let tree = self.tree.clone().unwrap_or_default();
                match app.top_files.first() {
                    Some(top) => {
                        self.reader_node = Some(top.node);
                        self.press_later(
                            &tree,
                            Role::Button,
                            &format!("{}, {}", top.name, human_size(top.size)),
                            0,
                        );
                    }
                    None => self.check("a largest file is listed", false, "none is"),
                }
            }
            // 5: where the file is — then its cell
            5 if self.wait(0.6) && self.queue.is_empty() => {
                let file = self.reader_node;
                let parent = file.and_then(|n| app.arena.nodes[n as usize].parent.get());
                self.check(
                    "a largest file's row in the sidebar, pressed by a screen reader, opens where the file is",
                    file.is_some() && app.focus_node == file && app.current == parent,
                    format!(
                        "the selection is {:?}, the file {:?}, the view {:?}, its folder {:?}",
                        app.focus_node, file, app.current, parent
                    ),
                );
                let tree = self.tree.clone().unwrap_or_default();
                if let Some((n, frac)) = self.file_cell(app) {
                    self.reader_node = Some(n);
                    self.press_later(
                        &tree,
                        Role::ListItem,
                        &super::canvas::spoken_name(&app.arena.nodes[n as usize], frac),
                        0,
                    );
                } else {
                    self.check(
                        "a file is among the cells a screen reader is given of the folder it is in",
                        false,
                        "none is",
                    );
                }
            }
            // 6: the file selected — then back to the place, and its Rescan
            6 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "and the file's cell, pressed the same way, selects the file",
                    app.focus_node == self.reader_node,
                    format!(
                        "the selection is {:?}, the file {:?}",
                        app.focus_node, self.reader_node
                    ),
                );
                let tree = self.tree.clone().unwrap_or_default();
                let place = app
                    .roots
                    .first()
                    .map(|r| (r.node, r.display_name()))
                    .unwrap_or((0, String::new()));
                self.reader_root = Some(place.0);
                app.navigate_to(Some(place.0));
                self.press_later(&tree, Role::Button, &format!("Rescan {}", place.1), 0);
            }
            // 7: read again — then a line to be said
            7 if self.wait(0.6) && !app.any_scanning() && self.queue.is_empty() => {
                let root = app.roots.first().map(|r| r.node);
                self.check(
                    "a button of the sidebar that shows under the pointer only is pressed by a screen reader all the same: the place is read again",
                    root.is_some() && root != self.reader_root,
                    format!("the place's root is {root:?}, was {:?}", self.reader_root),
                );
                app.set_status("A line for a screen reader");
            }
            // 8: said — then a dialog
            8 if self.wait(0.3) => {
                let tree = self.tree.clone().unwrap_or_default();
                let said = tree
                    .of_role(Role::Status)
                    .first()
                    .map(|(_, _, node)| (node.label().map(str::to_owned), node.live()));
                self.check(
                    "what the status line says is given to a screen reader as it changes",
                    said == Some((
                        Some("A line for a screen reader".to_owned()),
                        Some(Live::Polite),
                    )),
                    format!("{said:?}"),
                );
                // the first cell a screen reader is given — a folder or a file
                if let Some((n, _, _)) = super::canvas::spoken_cells(app).first().copied() {
                    self.reader_node = Some(n);
                    app.ask_trash(n);
                } else {
                    self.check("a cell is in view", false, "none is");
                }
            }
            // 9: the dialog — then Cancel
            9 if self.wait(0.4) && self.queue.is_empty() => {
                let tree = self.tree.clone().unwrap_or_default();
                let what = self
                    .reader_node
                    .map(|n| {
                        if app.arena.nodes[n as usize].is_dir {
                            "folder"
                        } else {
                            "file"
                        }
                    })
                    .unwrap_or("thing");
                let asked = format!("Move this {what} to the Trash?");
                let alert = tree
                    .starting(Role::AlertDialog, "Move this ")
                    .into_iter()
                    // the alert is called by its question, and what it has to say after it
                    .filter(|(_, _, node)| {
                        crate::a11y::Tree::name(node).is_some_and(|n| n.starts_with(&asked))
                    })
                    .collect::<Vec<_>>();
                let missing = tree.missing(&[
                    (Role::Button, "Move to Trash"),
                    (Role::DefaultButton, "Cancel"),
                ]);
                self.check(
                    "a dialog is given as an alert, called by its question, said aloud as it opens, with its buttons named",
                    alert.len() == 1 && alert[0].2.live() == Some(Live::Assertive) && missing.is_empty(),
                    format!(
                        "{} alerts, live {:?}, not found: {missing}",
                        alert.len(),
                        alert.first().map(|(_, _, node)| node.live())
                    ),
                );
                self.press_later(&tree, Role::DefaultButton, "Cancel", 0);
            }
            // 10: kept — then the menu of the largest folder
            10 if self.wait(0.4) && self.queue.is_empty() => {
                let kept = self
                    .reader_node
                    .is_some_and(|n| !app.arena.nodes[n as usize].dead);
                self.check(
                    "Cancel, pressed by a screen reader, closes the dialog and keeps the file",
                    app.confirm_trash.is_none() && kept,
                    format!(
                        "the dialog is {:?}, the file is kept: {kept}",
                        app.confirm_trash
                    ),
                );
                if let Some((n, _)) = self.folder_cell(app) {
                    self.reader_node = Some(n);
                    app.open_menu(n, egui::pos2(520.0, 300.0));
                } else {
                    self.check("a folder with something in it is in view", false, "none is");
                }
            }
            // 11: the menu — then List contents
            11 if self.wait(0.4) && self.queue.is_empty() => {
                let tree = self.tree.clone().unwrap_or_default();
                let folder = self.reader_node.map(|n| name_of(app, n));
                let menu = folder
                    .as_deref()
                    .and_then(|name| tree.find(Role::Menu, name));
                let missing = tree.missing(&[
                    (Role::MenuItem, "Zoom in"),
                    (Role::MenuItem, "List contents…"),
                    (Role::MenuItem, "Quick Look"),
                    (Role::MenuItem, "Copy"),
                    (Role::MenuItem, "Copy path"),
                    (Role::MenuItem, "Move to Trash…"),
                ]);
                // every item says the key that does the same on the map
                let keys = tree
                    .of_role(Role::MenuItem)
                    .into_iter()
                    .all(|(_, _, node)| {
                        node.description().is_some_and(|d| {
                            d.starts_with("The key that does the same on the map: ")
                        })
                    });
                self.check(
                    "the menu of a folder is given as a menu, called by the folder, its items named with the key that does the same",
                    menu.is_some() && missing.is_empty() && keys,
                    format!(
                        "the menu is {:?}, not found: {missing}, the keys are said: {keys}",
                        menu.is_some()
                    ),
                );
                self.press_later(&tree, Role::MenuItem, "List contents…", 0);
            }
            // 12: the list — then closed, and the options menu
            12 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "an item of the menu, pressed by a screen reader, does what it says",
                    app.list_view.as_ref().map(|l| l.node) == self.reader_node
                        && app.menu.is_none(),
                    format!(
                        "the list is {:?}, the menu {:?}",
                        app.list_view.as_ref().map(|l| l.node),
                        app.menu.as_ref().map(|m| m.node)
                    ),
                );
                self.key(egui::Key::Escape, egui::Modifiers::NONE);
            }
            // 13: closed — then the options menu
            13 if self.wait(0.5) && self.queue.is_empty() => {
                self.check(
                    "Esc closes it",
                    app.list_view.is_none(),
                    format!("the list is {:?}", app.list_view.as_ref().map(|l| l.node)),
                );
                app.view_menu = Some(egui::pos2(900.0, 70.0));
            }
            // 14: the options menu — then a theme
            14 if self.wait(0.4) && self.queue.is_empty() => {
                let tree = self.tree.clone().unwrap_or_default();
                let missing = tree.missing(&[
                    (Role::Menu, "More Options"),
                    (Role::RadioGroup, "Appearance"),
                    (Role::RadioGroup, "Theme"),
                    (Role::RadioButton, "System"),
                    (Role::RadioButton, "Light"),
                    (Role::RadioButton, "Dark"),
                    (Role::RadioButton, "Berry"),
                    (Role::RadioButton, "Graphite"),
                ]);
                let files = tree
                    .find(Role::MenuItemCheckBox, "Show Files")
                    .map(|(_, _, node)| node.toggled())
                    == Some(toggled(app.show_files));
                self.check(
                    "the options menu is given as a menu, with what is on or off and the groups of choices — and what is chosen says so",
                    missing.is_empty() && files,
                    format!("not found: {missing}, Show Files says it is {}: {files}", if app.show_files { "on" } else { "off" }),
                );
                self.press_later(&tree, Role::RadioButton, "Berry", 0);
            }
            // 15: the theme is on — then another
            15 if self.wait(0.4) && self.queue.is_empty() => {
                let tree = self.tree.clone().unwrap_or_default();
                let chosen = tree
                    .find(Role::RadioButton, "Berry")
                    .is_some_and(|(_, _, node)| node.toggled() == toggled(true));
                self.check(
                    "a theme, pressed by a screen reader, is put on — and the tree says it is the one chosen",
                    app.style == Style::Berry && chosen,
                    format!("the theme is {:?}, chosen in the tree: {chosen}", app.style),
                );
                self.press_later(&tree, Role::RadioButton, "Ocean", 0);
            }
            // 16: another — then back to System, the menu closed, a search
            16 if self.wait(0.4) && self.queue.is_empty() => {
                self.check(
                    "and another after it",
                    app.style == Style::Ocean,
                    format!("the theme is {:?}", app.style),
                );
                app.style = Style::System;
                app.view_menu = None;
                let root = app.roots.first().map_or(0, |r| r.node);
                app.search_query = search_query(app, root);
            }
            // 17: the results — then the first
            17 if self.wait(0.6) && self.queue.is_empty() => {
                let tree = self.tree.clone().unwrap_or_default();
                let first = app.search_results.first().map(|hit| {
                    (
                        hit.node,
                        if hit.is_dir {
                            format!("{}, folder, {}", hit.name, human_size(hit.size))
                        } else {
                            format!("{}, {}", hit.name, human_size(hit.size))
                        },
                    )
                });
                let row = first
                    .as_ref()
                    .is_some_and(|(_, name)| tree.has(Role::Button, name));
                self.check(
                    "the search results are given as a list, its rows named",
                    tree.has(Role::List, "Search Results") && row,
                    format!(
                        "the list is in the tree: {}, the first row {:?} is: {row}",
                        tree.has(Role::List, "Search Results"),
                        first.as_ref().map(|(_, name)| name)
                    ),
                );
                if let Some((n, name)) = first {
                    self.reader_node = Some(n);
                    self.press_later(&tree, Role::Button, &name, 0);
                }
            }
            // 18: where it is on the map
            18 if self.wait(0.6) && self.queue.is_empty() => {
                self.check(
                    "a search result, pressed by a screen reader, opens where it is on the map",
                    app.focus_node == self.reader_node && app.search_query.is_empty(),
                    format!(
                        "the selection is {:?}, the result {:?}, the query {:?}",
                        app.focus_node, self.reader_node, app.search_query
                    ),
                );
                // as the pick leaves the search field: not where the keyboard is
                if let Some(id) = app.search_box {
                    ctx.memory_mut(|m| m.surrender_focus(id));
                }
            }
            // 19: what the whole pass gave a screen reader
            19 if self.wait(0.2) => {
                self.check(
                    "the tree a screen reader is given was read off screen on every frame of the pass",
                    self.trees_read + 1 == self.frames && self.frames > 1000,
                    format!("{} frames, {} trees read", self.frames, self.trees_read),
                );
                let found: Vec<String> = self.nameless.iter().cloned().collect();
                self.check(
                    "in no frame of the pass is a screen reader given a control without a role and a name",
                    found.is_empty(),
                    found.join("; "),
                );
            }
            _ => return None,
        }
        Some(step + 1)
    }

    /// Nothing is alive but what the locations hold, and the lists, the
    /// history and the focus point at nothing dead.
    fn check_tidy(&mut self, app: &App) {
        let nodes = &app.arena.nodes;
        let alive = (0..nodes.len()).filter(|&i| !nodes[i].dead).count();
        let held = app.reachable_nodes().len();
        self.check(
            "only the locations' trees are alive",
            alive == held,
            format!("{alive} alive, {held} in them"),
        );
        let stale = app
            .top_files
            .iter()
            .map(|t| t.node)
            .chain(app.search_results.iter().map(|h| h.node))
            .filter(|&i| nodes[i as usize].dead)
            .count();
        self.check(
            "the lists hold nothing dead",
            stale == 0,
            format!("{stale} dead"),
        );
        let stale = app
            .nav_back
            .iter()
            .chain(&app.nav_forward)
            .filter_map(|v| *v)
            .chain(app.focus_node)
            .chain(app.keyboard_node())
            .filter(|&i| nodes[i as usize].dead)
            .count();
        self.check(
            "history and focus hold nothing dead",
            stale == 0,
            format!("{stale} dead"),
        );
    }

    /// The location was removed: nothing of it is left, and nothing is shown.
    fn verify_removed(&mut self, app: &App) {
        let nodes = &app.arena.nodes;
        let alive = (0..nodes.len()).filter(|&i| !nodes[i].dead).count();
        self.check(
            "a removed location is gone",
            app.roots.is_empty(),
            format!("{} left", app.roots.len()),
        );
        self.check(
            "the view leaves it",
            app.current.is_none(),
            format!("view is {:?}", app.current),
        );
        self.check(
            "its tree is gone",
            alive == 0,
            format!("{alive} nodes still alive"),
        );
        self.check(
            "nothing of it is listed",
            app.top_files.is_empty() && app.search_results.is_empty(),
            format!(
                "{} largest files, {} search hits",
                app.top_files.len(),
                app.search_results.len()
            ),
        );
    }
}

/// A location as it was just before a rescan, and what the rescan must
/// bring back: the same folder — plus `back`: how many files the test put
/// back on disk since the tree was read, and how big they are together.
struct Before {
    rid: u64,
    node: u32,
    children: usize,
    files: u64,
    size: u64,
    back: Option<(u64, u64)>,
}

impl Before {
    fn of(app: &App, back: Option<(u64, u64)>) -> Option<Before> {
        // the location a rescan goes to: the one in view
        let rid = app
            .current
            .and_then(|c| app.root_of_node(c))
            .map(|r| r.rid)
            .or_else(|| app.roots.first().map(|r| r.rid))?;
        let r = app.roots.iter().find(|r| r.rid == rid)?;
        let n = &app.arena.nodes[r.node as usize];
        Some(Before {
            rid,
            node: r.node,
            children: app.arena.child_count(r.node),
            files: n.files,
            size: n.size,
            back,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{
        gate_a_pass, kept_out, kept_out_of, key_of, key_sent, kind_of, the_key_came, AboutKey,
    };
    use crate::platform::KeyPress as Key;
    use eframe::egui::Key as UiKey;
    use eframe::egui::{self, Event, Modifiers, Pos2, RawInput};

    /// A key pressed on the keyboard a moment ago, of which nothing has come.
    fn sent(key: Key, modifiers: Modifiers) {
        key_sent(key, modifiers);
    }

    /// The input of a pass as egui hands it over, with the gate at its
    /// start: what the pass is given, and whether the run's key came through.
    fn gated(events: Vec<Event>) -> (Vec<Event>, bool) {
        gated_at(events, Instant::now())
    }

    /// [`gated`], at another moment.
    fn gated_at(events: Vec<Event>, now: Instant) -> (Vec<Event>, bool) {
        let mut raw = RawInput {
            events,
            ..Default::default()
        };
        let came = gate_a_pass(&mut raw, now);
        (raw.events, came)
    }

    /// What the interface sees of the events a pass is given: the events but
    /// the one of modifiers the gate puts first, the modifiers, the pointer,
    /// and the keys down.
    fn seen(events: Vec<Event>) -> (Vec<Event>, Modifiers, Option<Pos2>, Vec<UiKey>) {
        let ctx = egui::Context::default();
        let raw = RawInput {
            events,
            ..Default::default()
        };
        let mut out = None;
        let mut frame = ctx.run_ui(raw, |ui| {
            out = Some(ui.input(|i| {
                let mut down: Vec<UiKey> = i.keys_down.iter().copied().collect();
                down.sort();
                let events = i
                    .events
                    .iter()
                    .filter(|e| !matches!(e, Event::ModifiersChanged(_)))
                    .cloned()
                    .collect();
                (events, i.modifiers, i.pointer.latest_pos(), down)
            }));
        });
        // the frame's textures are the renderer's to take; there is none here
        frame.textures_delta.clear();
        out.unwrap()
    }

    fn key(key: UiKey, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    fn up(key: UiKey, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers,
        }
    }

    /// What was kept out since the key was pressed, as the gate counts it.
    fn kept(kinds: &[&str]) -> Vec<(String, u32)> {
        kinds.iter().map(|k| ((*k).to_owned(), 1)).collect()
    }

    #[test]
    fn a_pass_of_a_run_in_a_window_holds_nothing_but_what_the_run_pressed() {
        // the pointer crosses the map, a modifier comes down, another key with
        // it, and a letter: none of it is left for the interface — and the
        // modifiers are nobody's
        let alt = Modifiers {
            alt: true,
            ..Default::default()
        };
        let cmd = Modifiers {
            mac_cmd: true,
            command: true,
            ..Default::default()
        };
        sent(Key::Enter, Modifiers::NONE);
        let (left, came) = gated(vec![
            Event::PointerMoved(Pos2::new(300.0, 200.0)),
            Event::ModifiersChanged(alt),
            key(UiKey::ArrowLeft, alt),
            Event::Text("e".into()),
        ]);
        assert!(!came);
        assert_eq!(left, vec![Event::ModifiersChanged(Modifiers::NONE)]);
        assert_eq!(
            kept_out(),
            kept(&[
                "pointer moved",
                "modifiers changed",
                "ArrowLeft down",
                "text"
            ])
        );
        let (events, modifiers, pointer, down) = seen(left);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(modifiers, Modifiers::NONE);
        assert_eq!(pointer, None);
        assert!(down.is_empty());

        // the run's own key: its press, the text the toolkit makes of it, its
        // release — a letter after it is nobody's
        sent(Key::S, Modifiers::NONE);
        assert!(kept_out().is_empty(), "the count starts with the key");
        let (left, came) = gated(vec![
            Event::ModifiersChanged(Modifiers::NONE),
            key(UiKey::S, Modifiers::NONE),
            Event::Text("s".into()),
            up(UiKey::S, Modifiers::NONE),
            Event::Text("e".into()),
        ]);
        assert!(came);
        assert!(the_key_came().is_some(), "said once");
        assert_eq!(the_key_came(), None);
        assert_eq!(
            left,
            vec![
                Event::ModifiersChanged(Modifiers::NONE),
                key(UiKey::S, Modifiers::NONE),
                Event::Text("s".into()),
                up(UiKey::S, Modifiers::NONE),
            ]
        );
        assert_eq!(kept_out(), kept(&["modifiers changed", "text"]));
        let (events, _, _, down) = seen(left);
        assert_eq!(
            events,
            vec![
                key(UiKey::S, Modifiers::NONE),
                Event::Text("s".into()),
                up(UiKey::S, Modifiers::NONE),
            ]
        );
        assert!(down.is_empty(), "released in the same pass");

        // the run's own ⌘C: a copy to the toolkit, with no key in it, and its
        // release after — with the run's modifiers, and nothing else that came
        // along
        sent(Key::C, cmd);
        let (left, came) = gated(vec![
            Event::ModifiersChanged(alt),
            Event::Copy,
            Event::ModifiersChanged(alt),
            Event::PointerMoved(Pos2::new(10.0, 10.0)),
            up(UiKey::C, cmd),
            key(UiKey::ArrowUp, cmd),
        ]);
        assert!(came);
        assert_eq!(
            left,
            vec![Event::ModifiersChanged(cmd), Event::Copy, up(UiKey::C, cmd),]
        );
        let (events, modifiers, pointer, down) = seen(left);
        assert_eq!(events, vec![Event::Copy, up(UiKey::C, cmd)]);
        assert_eq!(modifiers, cmd);
        assert_eq!(pointer, None);
        assert!(down.is_empty());
    }

    #[test]
    fn a_pass_the_run_s_key_has_not_reached_holds_nothing() {
        // the moments after a key is pressed are looked for it in; a pass it
        // is not in is like any other — the run's modifiers included
        sent(Key::C, Modifiers::COMMAND);
        let (left, came) = gated(Vec::new());
        assert!(!came);
        assert!(the_key_came().is_none());
        assert!(kept_out().is_empty());
        assert_eq!(left, vec![Event::ModifiersChanged(Modifiers::default())]);
        let (events, modifiers, _, down) = seen(left);
        assert!(events.is_empty());
        assert_eq!(modifiers, Modifiers::default());
        assert!(down.is_empty());
    }

    #[test]
    fn between_the_run_s_keys_nothing_of_the_keyboard_comes_through() {
        // ⌘C is a copy to the toolkit, and comes as one while the run's key is
        // looked for
        sent(Key::C, Modifiers::COMMAND);
        let (left, came) = gated(vec![Event::ModifiersChanged(Modifiers::SHIFT), Event::Copy]);
        assert!(came);
        assert_eq!(
            left,
            vec![Event::ModifiersChanged(Modifiers::COMMAND), Event::Copy]
        );
        let (events, modifiers, _, down) = seen(left);
        assert_eq!(events, vec![Event::Copy]);
        assert_eq!(modifiers, Modifiers::COMMAND);
        assert!(down.is_empty());

        // a copy, a cut, another key or a modifier at any other time, or for
        // another key, is not the run's
        sent(Key::Right, Modifiers::NONE);
        let (left, came) = gated(vec![
            Event::Copy,
            Event::Cut,
            key(UiKey::C, Modifiers::COMMAND),
            Event::ModifiersChanged(Modifiers::SHIFT),
        ]);
        assert!(!came);
        assert_eq!(left, vec![Event::ModifiersChanged(Modifiers::NONE)]);
        assert_eq!(
            kept_out(),
            kept(&["copy", "cut", "C down", "modifiers changed"])
        );
        let (events, modifiers, _, down) = seen(left);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(modifiers, Modifiers::NONE);
        assert!(down.is_empty());

        // the key the run pressed after the run's own ⌘C: ⌘C again is nobody's
        sent(Key::Right, Modifiers::NONE);
        let (left, came) = gated(vec![
            Event::Copy,
            key(UiKey::ArrowRight, Modifiers::NONE),
            up(UiKey::ArrowRight, Modifiers::NONE),
        ]);
        assert!(came);
        assert_eq!(
            left,
            vec![
                Event::ModifiersChanged(Modifiers::NONE),
                key(UiKey::ArrowRight, Modifiers::NONE),
                up(UiKey::ArrowRight, Modifiers::NONE),
            ]
        );
        assert_eq!(kept_out(), kept(&["copy"]));
    }

    #[test]
    fn the_run_s_key_comes_once_and_nothing_that_repeats_it() {
        // the hardest to tell from the run's own is the same key again — a
        // hand holding it down: its press comes once, its release once, and
        // the next →, there or in a later pass, is kept out
        sent(Key::Right, Modifiers::NONE);
        let (left, came) = gated(vec![
            key(UiKey::ArrowRight, Modifiers::NONE),
            up(UiKey::ArrowRight, Modifiers::NONE),
            key(UiKey::ArrowRight, Modifiers::NONE),
        ]);
        assert!(came);
        assert_eq!(
            left,
            vec![
                Event::ModifiersChanged(Modifiers::NONE),
                key(UiKey::ArrowRight, Modifiers::NONE),
                up(UiKey::ArrowRight, Modifiers::NONE),
            ]
        );
        assert_eq!(kept_out(), kept(&["ArrowRight down"]));

        let (later, came) = gated(vec![
            key(UiKey::ArrowRight, Modifiers::NONE),
            up(UiKey::ArrowRight, Modifiers::NONE),
        ]);
        assert!(!came);
        assert_eq!(later, vec![Event::ModifiersChanged(Modifiers::NONE)]);
        assert_eq!(kept_out_of("ArrowRight down"), 2);
        assert_eq!(kept_out_of("ArrowRight up"), 1);
    }

    #[test]
    fn the_run_s_key_has_two_seconds_to_arrive_in() {
        // later than that it is nobody's: the person at the Mac may be
        // pressing the same key
        sent(Key::Right, Modifiers::NONE);
        let (left, came) = gated_at(
            vec![
                key(UiKey::ArrowRight, Modifiers::NONE),
                up(UiKey::ArrowRight, Modifiers::NONE),
            ],
            Instant::now() + Duration::from_secs(3),
        );
        assert!(!came);
        assert_eq!(left, vec![Event::ModifiersChanged(Modifiers::default())]);
        assert_eq!(kept_out_of("ArrowRight down"), 1);
        assert_eq!(kept_out_of("ArrowRight up"), 1);
    }

    /// A file as a drop hands it over: a path, and what is in it.
    #[derive(Debug)]
    struct AFile;

    impl egui::DroppedFile for AFile {
        fn path(&self) -> &std::path::Path {
            std::path::Path::new("/a/file")
        }

        fn bytes(&self) -> Result<Vec<u8>, String> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn what_is_dropped_on_the_window_is_not_the_run_s() {
        // a folder dropped on the window would be read in; the run reads none
        let mut raw = RawInput {
            dropped_files: vec![std::sync::Arc::new(AFile)],
            hovered_files: vec![egui::HoveredFile::default()],
            events: vec![
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, 12.0),
                    modifiers: Modifiers::default(),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                },
                egui::Event::WindowFocused(false),
            ],
            ..Default::default()
        };
        let came = gate_a_pass(&mut raw, Instant::now());
        assert!(!came);
        assert!(raw.dropped_files.is_empty() && raw.hovered_files.is_empty());
        assert_eq!(
            raw.events,
            vec![
                Event::ModifiersChanged(Modifiers::default()),
                egui::Event::WindowFocused(false)
            ]
        );
        assert_eq!(
            kept_out(),
            kept(&["a dropped file", "a hovered file", "the wheel"])
        );
    }

    #[test]
    fn the_record_names_kinds_and_never_contents() {
        // what the person at the Mac typed or pasted is theirs: the record of a
        // key says that text or a paste came, and not what it was
        assert_eq!(kind_of(&Event::Text("a private sentence".into())), "text");
        assert_eq!(kind_of(&Event::Paste("a private path".into())), "paste");
        assert_eq!(
            kind_of(&Event::PasteImage(std::sync::Arc::new(
                egui::ColorImage::filled([2, 2], egui::Color32::RED),
            ))),
            "paste"
        );
        assert_eq!(
            kind_of(&Event::PointerMoved(Pos2::new(1.0, 2.0))),
            "pointer moved"
        );
        assert_eq!(
            kind_of(&key(UiKey::ArrowLeft, Modifiers::default())),
            "ArrowLeft down"
        );
        assert_eq!(kind_of(&Event::Copy), "copy");
        assert_eq!(
            kind_of(&Event::WindowFocused(false)),
            "window focused false"
        );
        assert_eq!(
            kind_of(&Event::ModifiersChanged(Modifiers::SHIFT)),
            "modifiers changed"
        );
    }

    #[test]
    fn a_new_key_starts_the_record_over() {
        let t0 = Instant::now();
        let mut a = AboutKey::default();
        a.frame(t0, None);
        assert_eq!(a.frames, 0, "nothing is kept before a key is pressed");
        a.frame(t0, Some((Key::Left, t0)));
        a.frame(t0 + Duration::from_millis(10), Some((Key::Left, t0)));
        assert_eq!(a.frames, 2);
        assert_eq!(a.longest, Duration::from_millis(10));
        a.came_through(Duration::from_millis(7), "as it came".to_owned());
        a.came_through(Duration::from_millis(9), "later".to_owned());
        assert_eq!(a.let_through, 2);
        assert_eq!(a.first, Some(Duration::from_millis(7)));
        assert_eq!(a.as_it_came.as_deref(), Some("as it came"));
        // another press: the count starts again, and what was said is not carried
        a.frame(
            t0 + Duration::from_millis(20),
            Some((Key::Up, t0 + Duration::from_millis(15))),
        );
        assert_eq!(a.frames, 1);
        assert_eq!(a.longest, Duration::ZERO);
        assert_eq!(a.let_through, 0);
        assert!(a.as_it_came.is_none());

        // what was kept out is counted since the key as well: from the one
        // before, nothing is this key's story
        sent(Key::Left, Modifiers::NONE);
        gated(vec![Event::PointerMoved(Pos2::new(1.0, 1.0))]);
        gated(vec![
            Event::PointerMoved(Pos2::new(2.0, 2.0)),
            Event::Paste("a private path".into()),
        ]);
        assert_eq!(kept_out_of("pointer moved"), 2);
        assert_eq!(kept_out_of("paste"), 1);
        sent(Key::Up, Modifiers::NONE);
        assert!(kept_out().is_empty());
    }

    #[test]
    fn the_arrows_keep_their_names() {
        // the key a run presses and the one the interface looks for are one
        assert_eq!(key_of(Key::Down), UiKey::ArrowDown);
        assert_eq!(key_of(Key::Left), UiKey::ArrowLeft);
        assert_eq!(key_of(Key::Right), UiKey::ArrowRight);
        assert_eq!(key_of(Key::Up), UiKey::ArrowUp);
        assert_eq!(key_of(Key::Num2), UiKey::Num2);
        assert_eq!(key_of(Key::Escape), UiKey::Escape);
    }
}
