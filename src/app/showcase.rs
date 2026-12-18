//! The interface doing what it does, for the animated pictures of the README:
//! `snout --showcase zoom --demo` opens a window, reads the demo disk, plays
//! one scene and closes. Everything on screen is the real interface — a
//! click runs what a click runs, a key what the key does — but there is no
//! mouse in a recording: the pointer the scene moves is
//! `gfx::set_demo_pointer`, which the interface takes for the pointer, and
//! it is drawn on top, with a ring for every click.
//! `scripts/make-pictures.py` captures the window while the scene plays.
//!
//! A scene plays on the demo disk (`--demo`), where nothing of this Mac can
//! be on screen. It can play on a tree instead (`snout --showcase zoom
//! TREE`): the scene of the Trash then moves one file of it to the Trash, as
//! a user would, and puts it back the moment the scene is over — the way the
//! self-test does, by the file's identity on disk.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;
use egui::{PointerButton, Pos2, Rect, Shape, Stroke, Vec2};

use super::selftest::{cell_point, now_ms, root_under_temp, take_back, FileId};
use super::{App, ListKeys, ListSort, ListState, Options};
use crate::gfx;
use crate::kind::Kind;
use crate::theme;

/// The scenes there are, by the name `--showcase` takes. The first needs no
/// pointer: it is the scan itself.
pub const SCENES: &[&str] = &["scan", "zoom", "search", "trash", "list", "types", "stills"];

/// The name of a scene, as `--showcase` spells it.
pub fn scene_named(name: &str) -> Option<&'static str> {
    SCENES.iter().copied().find(|s| *s == name)
}

/// How long a click's ring takes to fade, and the pointer to come back up.
const RING: f32 = 0.3;
/// How long a key stays shown.
const KEY: f32 = 1.0;
/// The pointer a little larger than the system's, so that it reads in a
/// picture scaled down to a page.
const POINTER: f32 = 1.2;

/// What the scene has the interface do at a moment of its clock.
enum Act {
    Nothing,
    /// glide the pointer to a place, taking that many seconds
    Glide(Place, f32),
    /// click where the pointer is, and do what that click does
    Click(PointerButton, Box<dyn FnOnce(&mut App)>),
    /// move `node` to the Trash, the way confirming the dialog does
    Trash(u32),
    /// a key, shown as pressed, and what it does
    Key(&'static str, Box<dyn FnOnce(&mut App)>),
    /// type into the search field, a character at a time
    Type(String, f32),
    /// the pointer leaves the window
    Leave,
}

/// Somewhere the pointer can go. A control is looked up when the pointer is
/// sent there, in the frame as it is then: a menu has to be open for its
/// items to have a place.
enum Place {
    Hotspot(&'static str, usize),
    /// where a cell's name is: clicking there enters it
    Cell(u32),
    At(Pos2),
}

struct Step {
    at: f32,
    act: Act,
}

/// The file a scene moved to the Trash: what puts it back.
struct Trashed {
    name: String,
    parent: PathBuf,
    id: Option<FileId>,
    from: u64,
    to: u64,
}

enum Stage {
    /// the window opens on its first finished frame
    Opening,
    /// the scan is on
    Scanning,
    /// a moment after the scan, for the map to stand still
    Settling(Instant),
    Playing,
    /// the stills, one after the other: which is showing, and since when
    /// the stills, one after the other: which one, when it was prepared
    /// and when its state was set
    Stills {
        next: usize,
        prepared: Option<Instant>,
        shown: Option<Instant>,
    },
    /// over: the window closes a moment later
    Done(Instant),
}

/// A state the README's still pictures show: what the picture is called, the
/// appearance and the theme it is shown in, where the view goes first, and
/// what opens the state.
struct Still {
    name: &'static str,
    theme: theme::ThemeMode,
    style: theme::Style,
    prepare: fn(&mut App),
    set: fn(&mut App),
}

/// The stills, in the order they are taken — each one from a quiet map.
fn stills() -> &'static [Still] {
    const DARK: theme::ThemeMode = theme::ThemeMode::Dark;
    const LIGHT: theme::ThemeMode = theme::ThemeMode::Light;
    const SYSTEM: theme::Style = theme::Style::System;
    const OCEAN: theme::Style = theme::Style::Ocean;
    const AUTUMN: theme::Style = theme::Style::Autumn;
    const BERRY: theme::Style = theme::Style::Berry;
    const GRAPHITE: theme::Style = theme::Style::Graphite;
    const PASTEL: theme::Style = theme::Style::Pastel;
    const VIVID: theme::Style = theme::Style::Vivid;
    &[
        Still {
            name: "dark-overview",
            theme: DARK,
            style: SYSTEM,
            prepare: |_| {},
            set: |_| {},
        },
        Still {
            name: "dark-menu",
            theme: DARK,
            style: SYSTEM,
            prepare: where_the_largest_file_is,
            set: menu_on_largest_file,
        },
        Still {
            name: "dark-options",
            theme: DARK,
            style: SYSTEM,
            prepare: |_| {},
            set: view_options,
        },
        Still {
            name: "dark-search",
            theme: DARK,
            style: SYSTEM,
            prepare: |_| {},
            set: search,
        },
        Still {
            name: "dark-trash",
            theme: DARK,
            style: SYSTEM,
            prepare: where_the_largest_file_is,
            set: trash_dialog,
        },
        Still {
            name: "dark-list",
            theme: DARK,
            style: SYSTEM,
            prepare: |_| {},
            set: list,
        },
        Still {
            name: "dark-list-keys",
            theme: DARK,
            style: SYSTEM,
            prepare: |_| {},
            set: list_keys,
        },
        Still {
            name: "light-overview",
            theme: LIGHT,
            style: SYSTEM,
            prepare: |_| {},
            set: |_| {},
        },
        Still {
            name: "light-menu",
            theme: LIGHT,
            style: SYSTEM,
            prepare: where_the_largest_file_is,
            set: menu_on_largest_file,
        },
        Still {
            name: "light-list",
            theme: LIGHT,
            style: SYSTEM,
            prepare: |_| {},
            set: list,
        },
        Still {
            name: "light-list-keys",
            theme: LIGHT,
            style: SYSTEM,
            prepare: |_| {},
            set: list_keys,
        },
        Still {
            name: "dark-ocean",
            theme: DARK,
            style: OCEAN,
            prepare: |_| {},
            set: |_| {},
        },
        Still {
            name: "dark-autumn",
            theme: DARK,
            style: AUTUMN,
            prepare: |_| {},
            set: |_| {},
        },
        Still {
            name: "dark-berry",
            theme: DARK,
            style: BERRY,
            prepare: |_| {},
            set: |_| {},
        },
        Still {
            name: "dark-graphite",
            theme: DARK,
            style: GRAPHITE,
            prepare: |_| {},
            set: |_| {},
        },
        Still {
            name: "light-pastel",
            theme: LIGHT,
            style: PASTEL,
            prepare: |_| {},
            set: |_| {},
        },
        Still {
            name: "light-vivid",
            theme: LIGHT,
            style: VIVID,
            prepare: |_| {},
            set: |_| {},
        },
    ]
}

/// Into the folder that holds the largest file of the tree, where its cell
/// is large enough to point at.
fn where_the_largest_file_is(app: &mut App) {
    let Some(f) = largest_file(app) else {
        return;
    };
    let Some(parent) = app.arena.nodes[f as usize].parent.get() else {
        return;
    };
    app.navigate_to(Some(parent));
    app.zoom = None;
}

/// Everything closed, back at the top of the tree, for the next still.
fn quiet(app: &mut App) {
    app.close_menu();
    app.confirm_trash = None;
    app.answer = None;
    app.confirm_open = None;
    app.list_view = None;
    app.view_menu = None;
    app.search_query.clear();
    app.highlight_kind = None;
    app.focus_node = None;
    app.zoom = None;
    if let Some(root) = app.roots.first().map(|r| r.node) {
        app.navigate_to(Some(root));
    }
}

fn menu_on_largest_file(app: &mut App) {
    let Some(f) = biggest_file_cell(app) else {
        return;
    };
    if let Some(pos) = cell_point(app, f).or_else(|| app.layout_rect.map(|r| r.center())) {
        app.open_menu(f, pos);
    }
}

fn view_options(app: &mut App) {
    // under the toolbar's `…`, where a click on it puts the menu
    if let Some(r) = app.layout_rect {
        app.view_menu = Some(egui::pos2(r.right() - 12.0 - 38.0 - 272.0, 58.0));
    }
}

fn search(app: &mut App) {
    app.search_query = "vmdk".into();
}

fn trash_dialog(app: &mut App) {
    if let Some(f) = biggest_file_cell(app) {
        app.ask_trash(f);
    }
}

fn list(app: &mut App) {
    app.list_view = folder_with_most_files(app).map(ListState::new);
}

/// The Contents window from the keyboard: the keyboard on its third row,
/// lit.
fn list_keys(app: &mut App) {
    list(app);
    if let Some(l) = app.list_view.as_mut() {
        l.keys = ListKeys::Rows;
        l.on = Some(2);
    }
}

/// What a scene plays on: the demo disk, or a tree given on the command line.
enum Source {
    Demo,
    Tree(PathBuf),
}

struct Showcase {
    app: App,
    source: Source,
    scene: &'static str,
    stage: Stage,
    steps: Vec<Step>,
    next: usize,
    /// when the scene's clock started
    clock: Option<Instant>,
    end: f32,
    /// when the window was first seen on screen
    shown: Option<Instant>,
    /// where the pointer is, and the glide it is on
    pointer: Option<Pos2>,
    glide: Option<(Pos2, Pos2, Instant, f32)>,
    down: Option<Instant>,
    rings: Vec<(Pos2, PointerButton, Instant)>,
    key: Option<(&'static str, Instant)>,
    /// the characters still to type, the next one's number, when, and how
    /// far apart
    typing: Option<(Vec<char>, usize, f32, f32)>,
    trashed: Option<Trashed>,
}

/// `snout --showcase SCENE TREE`: one scene, in a window.
pub fn run(opts: &Options, scene: &'static str) -> Result<(), eframe::Error> {
    let (theme, style, window) = (opts.theme, opts.style, opts.window);
    let source = match opts.initial.first() {
        Some(path) if !opts.demo => Source::Tree(path.clone()),
        _ => Source::Demo,
    };
    let native = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: super::window(opts),
        centered: false,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        super::NAME,
        native,
        Box::new(move |cc| {
            let mut app = App::new(
                &cc.egui_ctx,
                &Options {
                    initial: Vec::new(),
                    theme,
                    style,
                    window,
                    selftest: false,
                    demo: false,
                },
            );
            // nobody is at the window of a scene: nothing waits on them
            app.unattended = true;
            // the disk is read when the scene's clock starts, not before; from
            // then on the window is a demo window, which shows it and nothing else
            app.demo_mode = matches!(source, Source::Demo);
            crate::platform::dress_window();
            Ok(Box::new(Showcase {
                app,
                source,
                scene,
                stage: Stage::Opening,
                steps: Vec::new(),
                next: 0,
                shown: None,
                clock: None,
                end: 0.0,
                pointer: None,
                glide: None,
                down: None,
                rings: Vec::new(),
                key: None,
                typing: None,
                trashed: None,
            }) as Box<dyn eframe::App>)
        }),
    )
}

impl Showcase {
    /// The two moments a recording is cut between, on the clock the frames
    /// are stamped with.
    fn mark(&self, what: &str) {
        println!("[showcase] {what} {}", now_ms());
    }

    /// Move the scene on. True once the window should close.
    fn advance(&mut self) -> bool {
        match self.stage {
            Stage::Opening if self.app.shown => {
                let shown = *self.shown.get_or_insert_with(Instant::now);
                // the scene of the scan is the scan: the recording has a
                // moment of the empty map before the tree arrives in it
                if self.scene == "scan" {
                    if (Instant::now() - shown) < Duration::from_millis(450) {
                        return false;
                    }
                    self.mark("START");
                    self.clock = Some(Instant::now());
                    // the scan of a demo disk is over in about two; a moment on
                    // the result, and the scene is done
                    self.end = 2.6;
                    self.stage = Stage::Playing;
                } else {
                    // the others play once the scan is over
                    self.stage = Stage::Scanning;
                }
                match &self.source {
                    Source::Demo => self.app.add_demo(),
                    Source::Tree(path) => self.app.add_root(path.clone()),
                }
            }
            Stage::Scanning
                if !self.app.roots.is_empty()
                    && !self.app.any_scanning()
                    && self.app.zoom.is_none() =>
            {
                // in the overview even the largest file is too small to point
                // at: the scene of the Trash plays in the folder that holds it
                if self.scene == "trash" {
                    let parent = largest_file(&self.app)
                        .and_then(|f| self.app.arena.nodes[f as usize].parent.get());
                    if parent.is_some() && self.app.current != parent {
                        self.app.navigate_to(parent);
                    }
                }
                self.stage = Stage::Settling(Instant::now());
            }
            Stage::Settling(t) if t.elapsed() >= Duration::from_millis(700) => {
                if self.scene == "stills" {
                    self.stage = Stage::Stills {
                        next: 0,
                        prepared: None,
                        shown: None,
                    };
                    return false;
                }
                match self.scene_steps() {
                    Some((steps, end)) => {
                        self.steps = steps;
                        self.end = end;
                    }
                    None => {
                        eprintln!(
                            "[showcase] nothing on this tree to play the scene '{}' against",
                            self.scene
                        );
                        self.end = 0.5;
                    }
                }
                self.clock = Some(Instant::now());
                self.mark("START");
                self.stage = Stage::Playing;
            }
            Stage::Playing => self.play(),
            Stage::Stills {
                ref mut next,
                ref mut prepared,
                ref mut shown,
            } => {
                let Some(still) = stills().get(*next) else {
                    return true;
                };
                if let Some(t) = *shown {
                    // held long enough for the picture to be taken
                    if t.elapsed() >= Duration::from_millis(1100) {
                        *next += 1;
                        *prepared = None;
                        *shown = None;
                    }
                } else if let Some(t) = *prepared {
                    // the view has moved where the state is opened: its cells
                    // are laid out by now
                    if t.elapsed() >= Duration::from_millis(350) {
                        (still.set)(&mut self.app);
                        println!("[showcase] STILL {}", still.name);
                        *shown = Some(Instant::now());
                    }
                } else {
                    quiet(&mut self.app);
                    self.app.theme = still.theme;
                    self.app.style = still.style;
                    (still.prepare)(&mut self.app);
                    *prepared = Some(Instant::now());
                }
            }
            Stage::Done(t) if t.elapsed() >= Duration::from_millis(400) => return true,
            _ => {}
        }
        false
    }

    /// The steps of the scene, on the tree as it stands.
    fn scene_steps(&self) -> Option<(Vec<Step>, f32)> {
        let app = &self.app;
        let map = app.layout_rect?;
        // where the pointer comes in from: beside the first place it goes to,
        // so that it does not sweep the whole map on the way
        let come_in = |first: Option<Pos2>| {
            let first = first.unwrap_or(Pos2::new(map.left() + 60.0, map.top() + 60.0));
            Place::At(Pos2::new(
                (first.x + 430.0)
                    .min(map.right() - 40.0)
                    .max(map.left() + 40.0),
                (first.y + 330.0)
                    .min(map.bottom() - 40.0)
                    .max(map.top() + 40.0),
            ))
        };
        let at = |at: f32, act: Act| Step { at, act };
        let menu = |node: u32| {
            Box::new(move |app: &mut App| {
                app.open_menu(node, gfx::demo_pointer().unwrap_or_default());
            }) as Box<dyn FnOnce(&mut App)>
        };
        let steps: Vec<Step>;
        let end;
        match self.scene {
            "scan" | "stills" => return None,
            "zoom" => {
                let a = biggest(app, app.current)?;
                let b = biggest(app, Some(a))?;
                let enter = come_in(cell_point(app, a));
                steps = vec![
                    at(0.25, Act::Glide(enter, 0.0)),
                    at(0.3, Act::Glide(Place::Cell(a), 0.8)),
                    at(
                        1.45,
                        Act::Click(
                            PointerButton::Primary,
                            Box::new(move |app| {
                                app.enter_node(a);
                            }),
                        ),
                    ),
                    at(2.55, Act::Glide(Place::Cell(b), 0.7)),
                    at(
                        3.65,
                        Act::Click(
                            PointerButton::Primary,
                            Box::new(move |app| {
                                app.enter_node(b);
                            }),
                        ),
                    ),
                    at(4.8, Act::Key("⌘ ↑", Box::new(|app| app.zoom_out()))),
                    at(5.7, Act::Key("⌘ ↑", Box::new(|app| app.zoom_out()))),
                    at(6.5, Act::Leave),
                ];
                end = 7.0;
            }
            "search" => {
                steps = vec![
                    at(
                        0.3,
                        Act::Key(
                            "⌘ F",
                            Box::new(|app| {
                                app.focus_search = true;
                            }),
                        ),
                    ),
                    at(1.2, Act::Type("vmdk".into(), 0.14)),
                    at(
                        3.4,
                        Act::Key(
                            "↩",
                            Box::new(|app| {
                                // Enter in the field opens the top match
                                if let Some(top) = app.search_results.first().map(|h| h.node) {
                                    app.search_query.clear();
                                    if let Some(id) = app.search_box {
                                        app.surrender_focus(id);
                                    }
                                    app.jump_to(top);
                                }
                            }),
                        ),
                    ),
                ];
                end = 6.4;
            }
            "trash" => {
                if !app.demo_mode && !root_is_disposable(app) {
                    eprintln!(
                        "[showcase] the scene 'trash' moves a file to the Trash, so it needs a tree under {} or /tmp",
                        std::env::temp_dir().display()
                    );
                    // said why; the scene plays nothing from here on
                    return Some((Vec::new(), 0.5));
                }
                let f = biggest_file_cell(app)?;
                let enter = come_in(cell_point(app, f));
                steps = vec![
                    at(0.25, Act::Glide(enter, 0.0)),
                    at(0.3, Act::Glide(Place::Cell(f), 0.8)),
                    at(1.45, Act::Click(PointerButton::Secondary, menu(f))),
                    at(2.5, Act::Glide(Place::Hotspot("Move to Trash…", 0), 0.7)),
                    at(
                        3.55,
                        Act::Click(
                            PointerButton::Primary,
                            Box::new(move |app| {
                                app.close_menu();
                                app.ask_trash(f);
                            }),
                        ),
                    ),
                    at(4.6, Act::Glide(Place::Hotspot("trash-confirm", 0), 0.7)),
                    at(5.65, Act::Trash(f)),
                    at(6.6, Act::Leave),
                ];
                end = 7.4;
            }
            "list" => {
                let d = folder_with_most_files(app)?;
                let enter = come_in(cell_point(app, d));
                steps = vec![
                    at(0.25, Act::Glide(enter, 0.0)),
                    at(0.3, Act::Glide(Place::Cell(d), 0.8)),
                    at(1.45, Act::Click(PointerButton::Secondary, menu(d))),
                    at(2.5, Act::Glide(Place::Hotspot("List contents…", 0), 0.7)),
                    at(
                        3.55,
                        Act::Click(
                            PointerButton::Primary,
                            Box::new(move |app| {
                                app.close_menu();
                                app.list_view = Some(ListState::new(d));
                            }),
                        ),
                    ),
                    // the headers are named in their order: Name, Size, %
                    at(4.8, Act::Glide(Place::Hotspot("list-sort", 1), 0.7)),
                    at(
                        5.9,
                        Act::Click(
                            PointerButton::Primary,
                            Box::new(|app| {
                                if let Some(list) = app.list_view.as_mut() {
                                    list.sort = if list.sort == ListSort::SizeAsc {
                                        ListSort::SizeDesc
                                    } else {
                                        ListSort::SizeAsc
                                    };
                                }
                            }),
                        ),
                    ),
                    at(7.3, Act::Key("esc", Box::new(|app| app.list_view = None))),
                ];
                end = 8.2;
            }
            "types" => {
                let enter = come_in(super::hotspot(Kind::Video.label(), 0).map(|r| r.center()));
                steps = vec![
                    at(0.25, Act::Glide(enter, 0.0)),
                    at(0.3, Act::Glide(Place::Hotspot(Kind::Video.label(), 0), 0.9)),
                    at(
                        1.55,
                        Act::Click(
                            PointerButton::Primary,
                            Box::new(|app| app.highlight_kind = Some(Kind::Video)),
                        ),
                    ),
                    at(
                        3.5,
                        Act::Click(
                            PointerButton::Primary,
                            Box::new(|app| app.highlight_kind = None),
                        ),
                    ),
                    at(4.3, Act::Leave),
                ];
                end = 5.0;
            }
            _ => return None,
        }
        Some((steps, end))
    }

    fn play(&mut self) {
        let Some(clock) = self.clock else {
            return;
        };
        let t = clock.elapsed().as_secs_f32();
        if let Some((chars, i, next, every)) = &mut self.typing {
            while t >= *next {
                match chars.get(*i) {
                    Some(c) => {
                        self.app.search_query.push(*c);
                        *i += 1;
                        *next += *every;
                    }
                    None => {
                        self.typing = None;
                        break;
                    }
                }
            }
        }
        while self.next < self.steps.len() {
            let Step { at, act } = &mut self.steps[self.next];
            if *at > t {
                break;
            }
            let act = std::mem::replace(act, Act::Nothing);
            match self.run(act) {
                None => self.next += 1,
                // not there yet: a menu still to open. Tried again next frame.
                Some(waiting) => {
                    self.steps[self.next].act = waiting;
                    break;
                }
            }
        }
        if let Some((from, to, start, secs)) = self.glide {
            let k = (start.elapsed().as_secs_f32() / secs).min(1.0);
            self.pointer = Some(from + (to - from) * ease_out(k));
            if k >= 1.0 {
                self.glide = None;
            }
        }
        if t >= self.end {
            self.mark("END");
            self.put_back();
            self.stage = Stage::Done(Instant::now());
        }
    }

    /// Do `act`. It comes back while it has to wait: its place is not on
    /// screen yet.
    fn run(&mut self, act: Act) -> Option<Act> {
        match act {
            Act::Nothing => None,
            Act::Glide(place, secs) => {
                let Some(to) = self.place(&place) else {
                    return Some(Act::Glide(place, secs));
                };
                self.glide = Some((self.pointer.unwrap_or(to), to, Instant::now(), secs));
                None
            }
            Act::Click(button, what) => {
                self.pressed(button);
                what(&mut self.app);
                None
            }
            Act::Trash(node) => {
                self.pressed(PointerButton::Primary);
                self.app.confirm_trash = None;
                self.app.answer = None;
                // on the demo disk it leaves the tree, and nothing else: there
                // is nothing to put back
                if self.app.is_demo(node) {
                    self.app.trash_confirmed(node);
                    return None;
                }
                let path = self.app.node_path(node);
                let id = super::selftest::file_id(std::path::Path::new(&path));
                let from = now_ms();
                let name = self.app.arena.nodes[node as usize].name.clone();
                let parent = std::path::Path::new(&path)
                    .parent()
                    .map(std::path::Path::to_path_buf)
                    .unwrap_or_default();
                self.app.trash_confirmed(node);
                self.trashed = Some(Trashed {
                    name,
                    parent,
                    id,
                    from: from.saturating_sub(500),
                    to: now_ms() + 500,
                });
                None
            }
            Act::Key(label, what) => {
                self.key = Some((label, Instant::now()));
                what(&mut self.app);
                None
            }
            Act::Type(text, every) => {
                let next = self.clock.map_or(0.0, |c| c.elapsed().as_secs_f32());
                self.typing = Some((text.chars().collect(), 0, next, every));
                None
            }
            Act::Leave => {
                self.pointer = None;
                self.glide = None;
                None
            }
        }
    }

    /// A click where the pointer is: the ring, and the pointer going down.
    fn pressed(&mut self, button: PointerButton) {
        if let Some(p) = self
            .pointer
            .or_else(|| self.app.layout_rect.map(|r| r.center()))
        {
            self.rings.push((p, button, Instant::now()));
            self.down = Some(Instant::now());
        }
    }

    fn place(&self, place: &Place) -> Option<Pos2> {
        match place {
            Place::Hotspot(name, n) => super::hotspot(name, *n).map(|r| r.center()),
            Place::Cell(node) => cell_point(&self.app, *node),
            Place::At(p) => Some(*p),
        }
    }

    /// Put back what the scene moved to the Trash, as the self-test does.
    fn put_back(&mut self) {
        let Some(t) = self.trashed.take() else {
            return;
        };
        let Some(id) = t.id else {
            println!(
                "[showcase] NOTE '{}' stays in the Trash: its identity was not read",
                t.name
            );
            return;
        };
        let moved = t.from..now_ms().max(t.to) + 500;
        match take_back(&t.name, id, moved, &t.parent.join(&t.name)) {
            Ok(()) => println!("[showcase] put '{}' back from the Trash", t.name),
            Err(e) => println!(
                "[showcase] NOTE '{}' stays in the Trash ({e}); empty the Trash to get rid of it",
                t.name
            ),
        }
    }

    /// The pointer, its rings and the key pressed, on top of everything.
    fn draw(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.rings
            .retain(|(_, _, at)| (now - *at).as_secs_f32() < RING);
        let pal = theme::palette_for(ctx.global_style().visuals.dark_mode);
        let p = ctx.debug_painter();
        for (pos, button, at) in &self.rings {
            let k = (now - *at).as_secs_f32() / RING;
            let fade = 1.0 - k;
            // a click of the left button rings white; of the right, in the accent colour
            let color = match button {
                PointerButton::Primary => theme::white((230.0 * fade) as u8),
                _ => pal.accent.gamma_multiply(fade),
            };
            p.circle_stroke(*pos, 5.0 + 11.0 * ease_out(k), Stroke::new(1.6_f32, color));
        }
        if let Some(tip) = self.pointer {
            let pressed = self.down.is_some_and(|t| (now - t).as_secs_f32() < 0.11);
            let s = POINTER * if pressed { 0.86 } else { 1.0 };
            let points: Vec<Pos2> = ARROW.iter().map(|q| tip + *q * s).collect();
            // the white of its outline first, wide; the black of the pointer over it
            p.add(Shape::closed_line(
                points.clone(),
                Stroke::new(3.0_f32, theme::white(235)),
            ));
            p.add(Shape::convex_polygon(
                points,
                theme::black(242),
                Stroke::NONE,
            ));
        }
        if let Some((label, at)) = self.key {
            let k = (now - at).as_secs_f32() / KEY;
            if k >= 1.0 {
                self.key = None;
            } else if let Some(map) = self.app.layout_rect {
                let fade = (k / 0.12).min(1.0).min((1.0 - k) / 0.2);
                let font = egui::FontId::new(theme::size::TITLE3, theme::semibold());
                let g = gfx::text_galley(ctx, label, &font, pal.text.gamma_multiply(fade));
                let size = g.size() + Vec2::new(28.0, 16.0);
                let rect = Rect::from_center_size(
                    Pos2::new(map.center().x, map.bottom() - 26.0 - size.y / 2.0),
                    size,
                );
                p.rect(
                    rect,
                    7.0,
                    pal.card.gamma_multiply(fade),
                    Stroke::new(1.0_f32, pal.border.gamma_multiply(fade)),
                    egui::StrokeKind::Middle,
                );
                p.galley(
                    Pos2::new(rect.left() + 14.0, rect.center().y - g.size().y / 2.0),
                    g,
                    pal.text.gamma_multiply(fade),
                );
            }
        }
    }
}

impl eframe::App for Showcase {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app.logic(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.advance() {
            gfx::set_demo_pointer(None);
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        gfx::set_demo_pointer(self.pointer);
        self.app.ui(ui);
        self.app.dress();
        let ctx = ui.ctx();
        self.draw(ctx);
        ctx.request_repaint();
    }

    /// A scene moves a pointer of its own, and a still is a state put in by
    /// code: where the pointer of the Mac happens to rest is in none of the
    /// pictures — no hover, no tooltip, no click of its own.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        without_the_mac_s_pointer(raw);
    }
}

/// Take what the Mac's own pointer does out of what a frame is given, and
/// say that it has gone: nothing in the window is under it. What the keys
/// and the text fields are given stays.
fn without_the_mac_s_pointer(raw: &mut egui::RawInput) {
    raw.events.retain(|e| {
        !matches!(
            e,
            egui::Event::PointerMoved(_)
                | egui::Event::MouseMoved(_)
                | egui::Event::PointerButton { .. }
                | egui::Event::PointerGone
                | egui::Event::Touch { .. }
                | egui::Event::MouseWheel { .. }
                | egui::Event::Zoom(_)
                | egui::Event::Rotate(_)
        )
    });
    raw.events.push(egui::Event::PointerGone);
}

/// The macOS pointer, tip at the origin, in points.
const ARROW: [Vec2; 7] = [
    Vec2::new(0.0, 0.0),
    Vec2::new(0.0, 16.9),
    Vec2::new(4.1, 13.1),
    Vec2::new(6.5, 18.6),
    Vec2::new(9.2, 17.4),
    Vec2::new(6.8, 12.0),
    Vec2::new(12.4, 12.0),
];

/// Fast at first, then easing to a stop, as a hand does.
fn ease_out(k: f32) -> f32 {
    1.0 - (1.0 - k) * (1.0 - k) * (1.0 - k)
}

/// Whether the scanned tree stands where everything is thrown away sooner or
/// later — the temp folder, or `/tmp`, where a demo disk is built by default —
/// the only places a scene may really move a file to the Trash from.
fn root_is_disposable(app: &App) -> bool {
    if root_under_temp(app) {
        return true;
    }
    let tmp = PathBuf::from("/tmp");
    let tmp = tmp.canonicalize().unwrap_or(tmp);
    app.roots
        .first()
        .map(|r| r.path.canonicalize().unwrap_or_else(|_| r.path.clone()))
        .is_some_and(|p| p.starts_with(tmp))
}

/// The biggest folder of a view that has something in it, hidden ones left
/// out.
fn biggest(app: &App, view: Option<u32>) -> Option<u32> {
    let view = view.or_else(|| app.roots.first().map(|r| r.node))?;
    app.arena
        .child_list(view)
        .into_iter()
        .filter(|&i| {
            let n = &app.arena.nodes[i as usize];
            n.is_dir && n.first_child.is_some() && n.size > 0 && !n.name.starts_with('.')
        })
        .max_by_key(|&i| app.arena.nodes[i as usize].size)
}

/// The largest file of the tree.
fn largest_file(app: &App) -> Option<u32> {
    app.reachable_nodes()
        .into_iter()
        .filter(|&i| !app.arena.nodes[i as usize].is_dir)
        .max_by_key(|&i| app.arena.nodes[i as usize].size)
}

/// The file cell on screen with the most room to point at: big enough to
/// read, the largest of those.
fn biggest_file_cell(app: &App) -> Option<u32> {
    app.cells
        .iter()
        .filter(|c| c.rect.width() > 50.0 && c.rect.height() > 24.0)
        .filter_map(|c| c.node)
        .filter(|&n| !app.arena.nodes[n as usize].is_dir)
        .max_by_key(|&n| app.arena.nodes[n as usize].size)
}

/// The folder on screen with the most files directly in it: the one whose
/// contents are worth a list.
fn folder_with_most_files(app: &App) -> Option<u32> {
    app.cells
        .iter()
        .filter_map(|c| c.node)
        .filter(|&n| app.arena.nodes[n as usize].is_dir)
        .max_by_key(|&n| {
            app.arena
                .child_list(n)
                .into_iter()
                .filter(|&k| !app.arena.nodes[k as usize].is_dir)
                .count()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_of_the_mac_is_in_none_of_the_pictures() {
        let at = egui::Pos2::new(10.0, 10.0);
        let mut raw = egui::RawInput {
            events: vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::Vec2::new(0.0, 3.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::Text("w".into()),
                egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..Default::default()
        };
        without_the_mac_s_pointer(&mut raw);
        // the text and the key, then the pointer gone — nothing else
        assert_eq!(raw.events.len(), 3, "{:?}", raw.events);
        assert!(matches!(&raw.events[0], egui::Event::Text(t) if t == "w"));
        assert!(matches!(
            &raw.events[1],
            egui::Event::Key {
                key: egui::Key::A,
                ..
            }
        ));
        assert!(matches!(&raw.events[2], egui::Event::PointerGone));
    }

    #[test]
    fn a_frame_of_the_showcase_has_nothing_under_the_mac_s_pointer() {
        let ctx = egui::Context::default();
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(400.0, 300.0),
            )),
            ..Default::default()
        };
        raw.events
            .push(egui::Event::PointerMoved(egui::Pos2::new(200.0, 150.0)));
        // given to the toolkit as it came, the pointer is there
        ctx.begin_pass(raw.clone());
        assert_eq!(
            ctx.input(|i| i.pointer.hover_pos()),
            Some(egui::Pos2::new(200.0, 150.0))
        );
        let _ = ctx.end_pass();
        // as the showcase gives it, it is nowhere
        without_the_mac_s_pointer(&mut raw);
        ctx.begin_pass(raw);
        assert_eq!(ctx.input(|i| i.pointer.hover_pos()), None);
        let _ = ctx.end_pass();
    }
}
