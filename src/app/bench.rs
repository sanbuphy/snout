//! `snout --bench --headless PATH` — what a frame costs, measured off screen
//! on the same interface code the window runs. Nothing is faked: the tree is
//! really scanned, the map really laid out and tessellated; only the GPU is
//! absent, so the numbers are CPU time per frame.
//!
//! `snout --bench PATH` runs the scan in a real window instead, on the real
//! frame clock: what the interface thread costs while the scanner takes the
//! other cores is a matter of scheduling, and only shows up there.
//!
//!   startup    building the app, waiting for the system's colours, symbols
//!              and font, and then painting the first frame — the one the
//!              window opens on
//!   scan       how fast the tree is read, and what a frame costs meanwhile
//!   view       the cells on screen once the whole tree is in
//!   idle       frames that ask to be repainted when nothing changes (want 0)
//!   hover      the pointer moving over the map
//!   relayout   the same with the layout rebuilt first, as while a scan runs
//!   zoom       the frames of a zoom animation
//!   search     one keystroke against every name in the tree
//!   list       the contents browser of the folder with the most inside it

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;

use super::{App, ListState, RootStatus};
use crate::fmtutil::{human_count, human_size};

const W: f32 = 1320.0;
const H: f32 = 860.0;

/// Milliseconds, collected to be summarised.
#[derive(Default)]
struct Ms(Vec<f64>);

impl Ms {
    fn push(&mut self, ms: f64) {
        self.0.push(ms);
    }
    fn avg(&self) -> f64 {
        self.0.iter().sum::<f64>() / self.0.len().max(1) as f64
    }
    fn p95(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let mut v = self.0.clone();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[((v.len() as f64 * 0.95) as usize).min(v.len() - 1)]
    }
    fn max(&self) -> f64 {
        self.0.iter().cloned().fold(0.0, f64::max)
    }
    fn line(&self) -> String {
        format!(
            "{:.2} ms avg · {:.2} p95 · {:.2} max  ({} frames)",
            self.avg(),
            self.p95(),
            self.max(),
            self.0.len()
        )
    }
}

struct Frame {
    ui: f64,
    total: f64,
    verts: usize,
    indices: usize,
    draws: usize,
}

/// `snout --bench PATH`: the scan in a window, each interface frame timed,
/// and the time between frames with it.
pub fn windowed(opts: &super::Options) -> Result<(), eframe::Error> {
    let path = opts
        .initial
        .first()
        .cloned()
        .expect("the bench needs a folder to scan");
    let theme = opts.theme;
    let style = opts.style;
    let window = opts.window;
    let native = eframe::NativeOptions {
        viewport: super::window(opts),
        centered: false,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        super::NAME,
        native,
        Box::new(move |cc| {
            Ok(Box::new(InWindow {
                app: {
                    let mut app = App::new(
                        &cc.egui_ctx,
                        &super::Options {
                            initial: Vec::new(),
                            theme,
                            style,
                            window,
                            selftest: false,
                            demo: false,
                        },
                    );
                    // nobody is at the window of a bench: nothing waits on them
                    app.unattended = true;
                    app
                },
                path,
                last: None,
                phase: 0,
                settle: None,
                ui: Ms::default(),
                logic: 0.0,
                gaps: Ms::default(),
                at: Vec::new(),
                label: String::new(),
            }) as Box<dyn eframe::App>)
        }),
    )
}

/// What is measured while a phase lasts: the interface thread's own time per
/// frame, and the time from one frame to the next.
struct InWindow {
    app: App,
    path: PathBuf,
    last: Option<Instant>,
    phase: u8,
    settle: Option<Instant>,
    ui: Ms,
    /// the logic pass of the frame being drawn, in ms: the tree's batches
    /// are applied there, so it is the interface's work as well
    logic: f64,
    gaps: Ms,
    /// when each of those frames was, in milliseconds after launch
    at: Vec<f64>,
    label: String,
}

/// The first frames of a scan lay the map out from nothing. They are
/// reported apart: a cost paid once, as the map appears.
const APPEARING: usize = 6;

impl InWindow {
    fn report(&mut self) {
        if self.label == "scan" {
            let n = APPEARING.min(self.ui.0.len());
            let worst = self.ui.0[..n].iter().copied().fold(0.0, f64::max);
            let slow = self.ui.0[..n].iter().filter(|&&ms| ms > 8.0).count();
            println!(
                "[bench]           the first {n} frames, while the map appears: {worst:.1} ms of interface at worst, {slow} over a refresh"
            );
            self.ui.0.drain(..n);
            self.gaps.0.drain(..n.min(self.gaps.0.len()));
            self.at.drain(..n);
        }
        let slow = |v: &Ms, limit: f64| v.0.iter().filter(|&&ms| ms > limit).count();
        println!(
            "[bench] {:<9} interface {} · over a refresh (8 ms) {} · over two {}  |  frame every {} · over 8 ms {}",
            self.label,
            self.ui.line(),
            slow(&self.ui, 8.0),
            slow(&self.ui, 16.7),
            self.gaps.line(),
            slow(&self.gaps, 8.0)
        );
        let worst_at = |v: &Ms| {
            v.0.iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map(|(i, _)| i)
        };
        if let Some(i) = worst_at(&self.ui).filter(|&i| self.ui.0[i] > 8.0) {
            println!(
                "[bench]           the slowest: {:.1} ms of interface at +{:.0} ms",
                self.ui.0[i], self.at[i]
            );
        }
        if let Some(i) = worst_at(&self.gaps).filter(|&i| self.gaps.0[i] > 16.7) {
            // the wait ended at the frame after the one it was measured from
            let before = self.at.get(i + 1).copied().unwrap_or(self.at[i]);
            println!(
                "[bench]           the longest wait: {:.1} ms before the frame at +{:.0} ms",
                self.gaps.0[i], before
            );
        }
        // the wait between phases is the bench's, not the interface's
        self.forget();
    }

    /// Measure from the next frame on: the ones so far belong to something else.
    fn forget(&mut self) {
        self.ui.0.clear();
        self.gaps.0.clear();
        self.at.clear();
        self.last = None;
    }
}

impl eframe::App for InWindow {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let t = Instant::now();
        self.app.logic(ctx);
        self.logic = t.elapsed().as_secs_f64() * 1000.0;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let since = super::since_launch(now);
        if let Some(last) = self.last {
            self.gaps.push((now - last).as_secs_f64() * 1000.0);
        }
        self.last = Some(now);
        self.app.ui(ui);
        self.app.dress();
        let ctx = ui.ctx();
        let ui = self.logic + now.elapsed().as_secs_f64() * 1000.0;
        self.ui.push(ui);
        self.at.push(since);
        let root = self.app.roots.first().map(|r| r.node);
        match self.phase {
            // the window opens on its first frame, the one this is; then the scan
            0 if self.app.shown => {
                // the theme as the app picks it, not as the system is set
                let theme = if super::theme::is_dark(ctx, self.app.theme) {
                    "dark"
                } else {
                    "light"
                };
                println!(
                    "[bench] snout {} · in a window on screen · {theme} theme",
                    super::VERSION
                );
                // no frame is drawn before the window opens (see `App::reveal`)
                println!("[bench] window opened at {since:.0} ms, on its first frame");
                self.label = "scan".into();
                self.app.add_root(self.path.clone());
                self.phase = 1;
                // the scan is measured from the next frame on
                self.forget();
            }
            1 if root.is_some() && !self.app.any_scanning() => {
                self.report();
                self.settle = Some(now);
                self.phase = 2;
            }
            2 if self.settle.is_some_and(|t| (now - t).as_millis() >= 400) => {
                // idle: nothing changes, but every frame is asked for
                self.label = "idle".into();
                self.phase = 3;
            }
            3 if self.ui.0.len() >= 60 => {
                self.report();
                let biggest = root.and_then(|root| {
                    let mut best = None;
                    for i in self.app.arena.child_list(root) {
                        let n = &self.app.arena.nodes[i as usize];
                        if n.is_dir
                            && n.first_child.is_some()
                            && n.size > 0
                            && best.is_none_or(|b| n.size > self.app.arena.nodes[b as usize].size)
                        {
                            best = Some(i);
                        }
                    }
                    best
                });
                self.label = "zoom".into();
                self.app.navigate_to(biggest);
                self.phase = 4;
            }
            4 if self.app.zoom.is_none() && self.ui.0.len() > 2 => {
                self.app.go_back();
                self.phase = 5;
            }
            5 if self.app.zoom.is_none() && self.ui.0.len() > 4 => {
                self.report();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                self.phase = 6;
            }
            _ => {}
        }
        if self.phase < 6 {
            ctx.request_repaint();
        }
    }
}

pub fn offscreen(opts: &super::Options) -> ! {
    let path = opts
        .initial
        .first()
        .cloned()
        .expect("the bench needs a folder to scan");
    let ctx = egui::Context::default();
    // the faces of the system, as a window's engine has them
    crate::fonts::system_fonts(&ctx);
    let start = Instant::now();
    let mut app = App::new(
        &ctx,
        &super::Options {
            initial: Vec::new(),
            theme: opts.theme,
            style: opts.style,
            window: None,
            selftest: false,
            demo: false,
        },
    );
    app.unattended = true;
    let built = start.elapsed();
    let dark = super::theme::is_dark(&ctx, app.theme);
    let theme = if dark { "dark" } else { "light" };
    println!(
        "[bench] snout {} · {}×{} off screen · {} theme",
        super::VERSION,
        W as u32,
        H as u32,
        theme
    );
    let mut lcg: u64 = 0x9E37_79B9_7F4A_7C15;
    // the next pointer position: a jump inside the map, never the same twice
    let mut next_pos = move |x0: f32, y0: f32, x1: f32, y1: f32| {
        lcg ^= lcg << 13;
        lcg ^= lcg >> 7;
        lcg ^= lcg << 17;
        let a = (lcg >> 33) as f32 / u64::from(u32::MAX) as f32;
        let b = (lcg >> 3 & 0xFFFF_FFFF) as f32 / u64::from(u32::MAX) as f32;
        egui::pos2(x0 + a * (x1 - x0), y0 + b * (y1 - y0))
    };

    // ---- startup: the system is asked for its colours and its symbols while
    // a window would be being created, and the window opens on the first frame
    // drawn with all of it
    while !crate::platform::ready() && start.elapsed() < Duration::from_secs(3) {
        std::thread::sleep(Duration::from_millis(1));
    }
    let system = start.elapsed();
    // The window waits for the font the same way, on other threads; no frame
    // is drawn until it is in (see `App::reveal`).
    while !app.shown && start.elapsed() < Duration::from_secs(5) {
        app.logic(&ctx);
        std::thread::sleep(Duration::from_millis(1));
    }
    // the frame the window opens on
    let first = frame(&ctx, &mut app, Vec::new(), start);
    let ms = |t: Duration| t.as_secs_f64() * 1000.0;
    println!(
        "[bench] startup   app built in {:.1} ms · colours and symbols ready at {:.0} ms · first frame {:.1} ms (ui {:.1}) · window opens at {:.0} ms",
        ms(built),
        ms(system),
        first.total,
        first.ui,
        ms(start.elapsed())
    );

    // ---- scan: every frame until the tree is in
    app.add_root(path);
    let (mut scan_ui, mut scan_total) = (Ms::default(), Ms::default());
    let mut scan_frames = 0usize;
    let mut worst: Option<(f64, f64)> = None;
    loop {
        let f = frame(&ctx, &mut app, Vec::new(), start);
        scan_frames += 1;
        scan_ui.push(f.ui);
        scan_total.push(f.total);
        if worst.as_ref().is_none_or(|w| f.ui > w.1) {
            worst = Some((ms(start.elapsed()), f.ui));
        }
        let done = !app.roots.is_empty()
            && app
                .roots
                .iter()
                .all(|r| !matches!(r.status, RootStatus::Scanning));
        if done && scan_frames > 5 {
            break;
        }
        if start.elapsed() > Duration::from_secs(180) {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let root = app.roots.first().map(|r| r.node).unwrap_or_default();
    let n = &app.arena.nodes[root as usize];
    let scan_ms = match &app.roots.first().map(|r| &r.status) {
        Some(RootStatus::Done { ms, .. }) => *ms as f64,
        _ => 0.0,
    };
    let entries = n.files + u64::from(n.dirs);
    println!(
        "[bench] scan      {} entries ({}) in {:.0} ms — {}/s",
        human_count(entries),
        human_size(n.size),
        scan_ms,
        human_count((entries as f64 / (scan_ms / 1000.0)) as u64)
    );
    println!(
        "[bench] while scanning   frame {} · ui {}",
        scan_total.line(),
        scan_ui.line()
    );
    if let Some((at, ui)) = worst.filter(|w| w.1 > 8.0) {
        println!(
            "[bench]           slowest frame {:.1} ms of interface at +{:.0} ms",
            ui, at
        );
    }
    println!(
        "[bench] view      {} cells at the root view",
        app.cells.len()
    );

    // ---- idle: nothing happens; does anything still ask for a repaint?
    std::thread::sleep(Duration::from_millis(400));
    let (mut idle_asked, mut idle) = (0usize, Ms::default());
    for _ in 0..60 {
        let f = frame(&ctx, &mut app, Vec::new(), start);
        idle.push(f.total);
        idle_asked += ctx.has_requested_repaint() as usize;
        std::thread::sleep(Duration::from_millis(4));
    }
    println!(
        "[bench] idle      {} of 60 frames asked for a repaint · a frame anyway costs {}",
        idle_asked,
        idle.line()
    );

    // ---- hover, then hover with a rebuilt layout
    let (x0, y0, x1, y1) = (344.0, 76.0, W - 6.0, H - 6.0);
    for (name, relayout) in [("hover", false), ("relayout", true)] {
        let (mut ui, mut total, mut verts, mut indices, mut draws) =
            (Ms::default(), Ms::default(), 0, 0, 0);
        for _ in 0..200 {
            let p = next_pos(x0, y0, x1, y1);
            if relayout {
                app.dirty = true;
            }
            let f = frame(&ctx, &mut app, vec![egui::Event::PointerMoved(p)], start);
            ui.push(f.ui);
            total.push(f.total);
            verts += f.verts;
            indices += f.indices;
            draws += f.draws;
            std::thread::sleep(Duration::from_millis(2));
        }
        println!(
            "[bench] {name:<9} frame {} · ui {} · per frame {verts} verts, {indices} indices, {draws} draws",
            total.line(),
            ui.line(),
            verts = verts / 200,
            indices = indices / 200,
            draws = draws / 200
        );
    }
    frame(
        &ctx,
        &mut app,
        vec![egui::Event::PointerMoved(egui::pos2(2.0, 2.0))],
        start,
    );

    // ---- zoom in and out of the biggest folder
    let mut zoom = Ms::default();
    let mut zoom_ui = Ms::default();
    let mut zoom_frames = 0usize;
    let mut zoom_wall = Duration::ZERO;
    let biggest = app
        .arena
        .child_list(root)
        .into_iter()
        .filter(|&i| app.arena.nodes[i as usize].is_dir)
        .max_by_key(|&i| app.arena.nodes[i as usize].size);
    for dir in [true, false] {
        if dir {
            app.navigate_to(biggest);
        } else {
            app.go_back();
        }
        let t = Instant::now();
        while app.zoom.is_some() {
            let f = frame(&ctx, &mut app, Vec::new(), start);
            zoom.push(f.total);
            zoom_ui.push(f.ui);
            zoom_frames += 1;
            std::thread::sleep(Duration::from_millis(2));
            if t.elapsed() > Duration::from_secs(5) {
                break;
            }
        }
        zoom_wall += t.elapsed();
    }
    println!(
        "[bench] zoom      {} frames in {:.0} ms (two animations) · frame {} · ui {}",
        zoom_frames,
        zoom_wall.as_secs_f64() * 1000.0,
        zoom.line(),
        zoom_ui.line()
    );

    // ---- search: every keystroke searches every name
    let names = app.reachable_nodes().len();
    let mut queries = Vec::new();
    for q in ["e", "th", "zip"] {
        let mut times = Ms::default();
        for _ in 0..5 {
            app.search_typed = q.to_string();
            app.search_query = q.to_string();
            app.search_edit_at = Instant::now() - Duration::from_millis(500);
            app.search_applied = String::new();
            let f = frame(&ctx, &mut app, Vec::new(), start);
            times.push(f.ui);
        }
        queries.push(format!(
            "{q:?}: {:.1} ms ({} hits)",
            times.avg(),
            app.search_results.len()
        ));
    }
    println!(
        "[bench] search    {} · {} names",
        queries.join(" · "),
        human_count(names as u64)
    );
    app.search_query.clear();
    app.search_typed.clear();
    frame(&ctx, &mut app, Vec::new(), start);

    // ---- the contents browser of the folder with the most inside it
    let widest = app
        .reachable_nodes()
        .into_iter()
        .filter(|&i| app.arena.nodes[i as usize].is_dir)
        .max_by_key(|&i| app.arena.child_count(i));
    if let Some(folder) = widest {
        let rows = app.arena.child_count(folder);
        app.list_view = Some(ListState::new(folder));
        let (mut ui, mut total, mut verts, mut draws) = (Ms::default(), Ms::default(), 0, 0);
        for _ in 0..120 {
            let p = next_pos(560.0, 60.0, W - 20.0, H - 60.0);
            let f = frame(&ctx, &mut app, vec![egui::Event::PointerMoved(p)], start);
            ui.push(f.ui);
            total.push(f.total);
            verts += f.verts;
            draws += f.draws;
            std::thread::sleep(Duration::from_millis(2));
        }
        println!(
            "[bench] list      {} rows · frame {} · ui {} · per frame {} verts, {} draws",
            human_count(rows as u64),
            total.line(),
            ui.line(),
            verts / 120,
            draws / 120
        );
    }

    std::process::exit(0)
}

/// Run one frame with `events`, and time it: `ui` is the app's own work in
/// the frame — the logic pass, where the tree's batches are applied, and the
/// interface — and `total` adds laying out text and tessellating what was
/// drawn.
fn frame(ctx: &egui::Context, app: &mut App, events: Vec<egui::Event>, start: Instant) -> Frame {
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(W, H),
        )),
        time: Some(start.elapsed().as_secs_f64()),
        predicted_dt: 1.0 / 120.0,
        events,
        focused: true,
        system_theme: Some(egui::Theme::Dark),
        ..Default::default()
    };
    let mut ui = 0.0;
    let t = Instant::now();
    let out = ctx.run_ui(raw, |ui_root| {
        let s = Instant::now();
        app.logic(ui_root.ctx());
        app.ui(ui_root);
        ui = s.elapsed().as_secs_f64() * 1000.0;
    });
    let total = t.elapsed().as_secs_f64() * 1000.0;
    let (mut verts, mut indices, mut draws) = (0, 0, 0);
    for shape in &out.shapes {
        if let egui::epaint::Shape::Mesh(m) = &shape.shape {
            verts += m.vertices.len();
            indices += m.indices.len();
            draws += 1;
        }
    }
    // the frame's textures are the renderer's to take, and a bench has none:
    // said so, or a debug build would refuse to drop them
    let mut out = out;
    out.textures_delta.clear();
    Frame {
        ui,
        total,
        verts,
        indices,
        draws,
    }
}
