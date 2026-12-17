//! The treemap canvas: layout cache, painting and pointer interaction.
//!
//! Cells are painted parents-first (folder frames), labels second, and the
//! hover/focus rings last. A view change is bridged by a zoom transition: the
//! previous layout is kept and the new one grows out of (or the old one
//! shrinks into) the rectangle of the folder that was entered or left.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use eframe::egui;
use egui::{Color32, FontId, Pos2, Rect, Role, Sense, Shape, Stroke, Vec2};

use crate::a11y;
use crate::fmtutil::{human_count, human_size};
use crate::gfx::{self, Button, Tip};
use crate::kind::Kind;
use crate::scan::{Arena, Node};
use crate::theme::{self, metrics, num, palette_for, semibold, Palette};
use crate::util::shorten;

use super::layout::{self, header_h, GAP};
use super::App;

enum Action {
    Enter(u32),
    FileClick(u32),
    Menu(u32, Pos2),
}

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let canvas = ui.available_rect_before_wrap();
    let ctx = ui.ctx().clone();
    let pal = palette_for(ctx.global_style().visuals.dark_mode);
    // A stop for the keyboard, and the first one: it is registered as the
    // frame begins (`App::offer_map`), before any other control is drawn.
    // Drawn after all of them, it is registered again here as the last one —
    // and the last control takes that place back at once (`gfx::last_stop`),
    // or Shift+Tab from the map would come back to the map.
    let resp = ui.allocate_rect(canvas, Sense::click());
    gfx::last_stop(ui.ctx());
    // the map is the widget Tab brings the keyboard to (`App::offer_map`);
    // while it has it, Tab and the arrow keys are its own
    app.map_id = Some(resp.id);
    // It is egui's focus that counts, not `resp.has_focus()`: that is false
    // while the window is not the key one — as when a check hands keys to a
    // window that is not in front — and egui would then walk the focus off
    // the map on `←`, to the sidebar
    if ui.memory(|m| m.has_focus(resp.id)) {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                resp.id,
                egui::EventFilter {
                    // Tab goes on to the controls of the toolbar and the
                    // sidebar — unless a menu, a dialog or the Contents
                    // window is up, whose keys are their own
                    tab: !app.own_keys(),
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                },
            )
        });
    }
    let painter = ui.painter_at(canvas);
    painter.rect_filled(canvas, 0.0, pal.canvas);
    // the map shows the keyboard its own way — the ringed cell — or was
    // clicked into focus, and shows nothing
    if ui.ctx().memory(|m| m.has_focus(resp.id)) {
        gfx::focus_shown();
    }

    // ---- 1. layout cache ---------------------------------------------------
    let opts = app.opts_key();
    if app.dirty || app.layout_rect != Some(canvas) || app.layout_opts != Some(opts) {
        app.layouts += 1;
        let prev_cells = std::mem::take(&mut app.cells);
        app.cells = layout::build(
            &app.arena,
            &app.roots,
            app.current,
            canvas,
            opts,
            &mut app.cache,
            app.matcher.as_ref(),
        );
        app.dirty = false;
        app.layout_rect = Some(canvas);
        app.layout_opts = Some(opts);
        if let Some(z) = &mut app.zoom {
            if z.old_cells.is_empty() {
                z.old_cells = prev_cells;
            }
            if !z.entering {
                // the old view shrinks into the folder it came from
                z.to = z
                    .prev_view
                    .and_then(|v| app.cells.iter().rev().find(|c| c.node == Some(v)))
                    .map(|c| c.rect);
                if z.to.is_none() {
                    app.zoom = None; // nothing to animate against
                }
            }
        }
    }

    // ---- 2. decide: hover, tooltip contents, actions -----------------------
    let pointer = gfx::hover_pos(&resp);
    let hovered = pointer.and_then(|p| layout::hit_test(&app.cells, p));
    let over = |at: Option<usize>| at.and_then(|i| app.cells.get(i)).and_then(|c| c.node);
    // The pointer takes the keyboard from the map when it moves onto another
    // cell, or clicks. A pointer that lies still does not: the map may change
    // under it, as it does when the keyboard enters a folder, or a search
    // jumps — and the keyboard stays where those put it.
    let moved = ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
    if resp.clicked_by(egui::PointerButton::Primary)
        || resp.secondary_clicked()
        || (moved && hovered.is_some() && over(hovered) != over(app.hovered))
    {
        app.keyboard = None;
    }
    app.hovered = hovered;
    // Given the keyboard by `Tab`, the ring comes with it; a click of the
    // pointer brings none
    if resp.gained_focus() && !resp.clicked_by(egui::PointerButton::Primary) {
        app.keyboard_on();
    }
    let h: Option<HoverInfo> = app.hovered.map(|i| {
        let c = &app.cells[i];
        HoverInfo {
            node: c.node,
            has_inner: c.has_inner,
            free: c.free,
            frac: c.frac,
            tiny: c.tiny,
            items: if c.tiny.is_some() && !c.free {
                c.tiny_items.clone()
            } else {
                Vec::new()
            },
        }
    });

    let mut action: Option<Action> = None;
    if let Some(h) = &h {
        if let Some(node) = h.node {
            // the pointer's click only: egui also reports Space or Enter as
            // a click while the map has the focus, and those keys are the
            // map's own (`App::handle_keys`)
            if resp.clicked_by(egui::PointerButton::Primary) {
                action = Some(if app.arena.nodes[node as usize].is_dir {
                    Action::Enter(node)
                } else {
                    Action::FileClick(node)
                });
            }
            if resp.secondary_clicked() {
                action = Some(Action::Menu(node, pointer.unwrap_or(canvas.center())));
            }
            ctx.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
        }
    }

    // tooltip: for a folder whose children are all too small to draw, list
    // its biggest contents right in the tip
    let mut tip: Option<Tip> = None;
    if let Some(h) = &h {
        match h.node {
            Some(node) => {
                let roster = if app.arena.nodes[node as usize].first_child.is_some() && !h.has_inner
                {
                    app.hover_roster(node)
                } else {
                    Vec::new()
                };
                tip = Some(tooltip(app, node, h.frac, &roster));
            }
            None => {
                let bytes = h.tiny.map(|t| t.0).unwrap_or(0);
                tip = Some(if h.free {
                    Tip::new()
                        .title("Free space")
                        .row(format!("{} unused on this volume", human_size(bytes)))
                        .dim("Not occupied by any file")
                } else {
                    let count = h.tiny.map(|t| t.1).unwrap_or(0);
                    let mut t = Tip::new()
                        .title(format!(
                            "{} small items, {} in total",
                            human_count(count as u64),
                            human_size(bytes)
                        ))
                        .dim("Largest ones in this block:");
                    let shown = h.items.len().min(10);
                    for &i in h.items.iter().take(shown) {
                        let n = &app.arena.nodes[i as usize];
                        t = t.row(format!(
                            "{:>9}  {}",
                            human_size(n.size),
                            shorten(&n.name, 40)
                        ));
                    }
                    if count as usize > shown {
                        t = t.dim(format!(
                            "… and {} more",
                            human_count(count as u64 - shown as u64)
                        ));
                    }
                    t.dim("Zoom in, or lower “Merge Items Smaller Than”, to see them")
                });
            }
        }
    }

    // What a screen reader pressed — a cell, or the way to the folder as a
    // list — is what the pointer's click on it would be.
    let mut as_list = false;
    // named in every frame — in the ones a click of the pointer lands in too
    let pressed = spoken(ui, app, &resp, canvas);
    if action.is_none() {
        match pressed {
            Some(Spoken::Cell(node)) => {
                app.keyboard = None;
                action = Some(if app.arena.nodes[node as usize].is_dir {
                    Action::Enter(node)
                } else {
                    Action::FileClick(node)
                });
            }
            Some(Spoken::AsList) => as_list = true,
            None => {}
        }
    }

    // ---- 3. paint ----------------------------------------------------------
    let mut start: Option<Start> = None;
    let mut labels: Vec<Rect> = Vec::new();
    if app.roots.is_empty() {
        start = welcome(ui, &painter, canvas, &pal, app.drag_hover);
    } else {
        let search_hits = app.matcher.is_some();
        let zoom = app.zoom.as_ref();
        match zoom {
            Some(z) if z.entering => {
                let mut scratch = Vec::new();
                paint_cells(
                    &painter,
                    canvas,
                    canvas,
                    &z.old_cells,
                    &app.arena,
                    &pal,
                    app.highlight_kind,
                    search_hits,
                    &mut scratch,
                );
                let clip = lerp_rect(z.from, canvas, z.t());
                paint_cells(
                    &painter,
                    canvas,
                    clip,
                    &app.cells,
                    &app.arena,
                    &pal,
                    app.highlight_kind,
                    search_hits,
                    &mut labels,
                );
                edge(&painter, clip, canvas, &pal);
            }
            Some(z) => {
                paint_cells(
                    &painter,
                    canvas,
                    canvas,
                    &app.cells,
                    &app.arena,
                    &pal,
                    app.highlight_kind,
                    search_hits,
                    &mut labels,
                );
                let clip = lerp_rect(canvas, z.to.unwrap_or(canvas), z.t());
                let mut scratch = Vec::new();
                paint_cells(
                    &painter,
                    canvas,
                    clip,
                    &z.old_cells,
                    &app.arena,
                    &pal,
                    app.highlight_kind,
                    search_hits,
                    &mut scratch,
                );
                edge(&painter, clip, canvas, &pal);
            }
            None => {
                paint_cells(
                    &painter,
                    canvas,
                    canvas,
                    &app.cells,
                    &app.arena,
                    &pal,
                    app.highlight_kind,
                    search_hits,
                    &mut labels,
                );
                rings(&painter, app, &pal);
                if app.cells.is_empty() {
                    placeholder(&ctx, &painter, canvas, app, &pal);
                }
            }
        }
        if app.drag_hover {
            let r = canvas.shrink(10.0);
            painter.rect_stroke(
                r,
                metrics::CORNER_PANEL,
                Stroke::new(2.0_f32, pal.accent),
                egui::StrokeKind::Middle,
            );
            let g = title_text(&ctx, "Drop to scan", theme::size::TITLE3, pal.accent);
            painter.galley(r.center() - g.size() / 2.0, g, pal.accent);
        }
        if let (Some(t), Some(pos)) = (tip, pointer) {
            if zoom.is_none() {
                t.paint(&ctx, &painter, pos, canvas);
            }
        }
    }

    app.label_rects = labels;

    // ---- 4. apply ----------------------------------------------------------
    if as_list && app.current.is_some() {
        app.list_view = Some(super::ListState::new(app.current.unwrap_or(0)));
    }
    match action {
        Some(Action::Enter(node)) => {
            let n = &app.arena.nodes[node as usize];
            crate::util::dlog(format_args!(
                "[ui] enter folder '{}' ({})",
                shorten(&n.name, 48),
                human_size(n.size)
            ));
            app.last_enter = Instant::now();
            app.enter_node(node);
        }
        Some(Action::FileClick(node)) => {
            app.focus_node = Some(node);
            app.focus_at = Instant::now();
            // tolerant double-click on the same file -> ask to open
            let dbl = app
                .last_file_click
                .is_some_and(|(n2, t)| n2 == node && t.elapsed() < app.double_click);
            if dbl {
                app.ask_open(node);
                app.last_file_click = None;
            } else {
                app.last_file_click = Some((node, Instant::now()));
            }
        }
        Some(Action::Menu(node, pos)) => {
            app.open_menu(node, pos);
        }
        None => {}
    }
    if app.zoom.as_ref().is_some_and(|z| z.done()) {
        app.zoom = None;
    }
    match start {
        Some(Start::Home) => app.add_root("~".into()),
        Some(Start::Disk) => app.add_root("/".into()),
        Some(Start::Browse) => app.browse_folder(),
        None => {}
    }
}

#[derive(Clone, Copy)]
enum Start {
    Home,
    Disk,
    Browse,
}

struct HoverInfo {
    node: Option<u32>,
    has_inner: bool,
    free: bool,
    frac: f64,
    tiny: Option<(u64, u32)>,
    items: Vec<u32>,
}

fn edge(p: &egui::Painter, clip: Rect, canvas: Rect, pal: &Palette) {
    if clip.width() < canvas.width() - 1.0 || clip.height() < canvas.height() - 1.0 {
        p.rect_stroke(
            clip,
            0.0,
            Stroke::new(1.0_f32, pal.border_strong),
            egui::StrokeKind::Middle,
        );
    }
}

fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    let min = a.min + (b.min - a.min) * t;
    let max = a.max + (b.max - a.max) * t;
    Rect::from_min_max(min, max)
}

// ---------------------------------------------------------------------------
// Text helpers

/// Text in the system font, at one of the system's sizes.
fn text_at(
    ctx: &egui::Context,
    text: &str,
    size: f32,
    digits: bool,
    strong: bool,
    color: Color32,
) -> Arc<egui::Galley> {
    let family = if digits {
        num()
    } else if strong {
        semibold()
    } else {
        egui::FontFamily::Proportional
    };
    gfx::text_galley(ctx, text, &FontId::new(size, family), color)
}

/// The font a label on the map is set in.
fn label_font(size: f32, strong: bool) -> FontId {
    FontId::new(
        size,
        if strong {
            semibold()
        } else {
            egui::FontFamily::Proportional
        },
    )
}

fn title_text(ctx: &egui::Context, text: &str, size: f32, color: Color32) -> Arc<egui::Galley> {
    text_at(ctx, text, size, false, true, color)
}

/// Text with a 1px drop shadow (legible over busy tiles).
fn shadowed(p: &egui::Painter, pos: Pos2, g: Arc<egui::Galley>, color: Color32) {
    let lum = 0.299 * color.r() as f32 + 0.587 * color.g() as f32 + 0.114 * color.b() as f32;
    let shadow = if lum > 128.0 {
        theme::black(150)
    } else {
        theme::white(170)
    };
    p.galley(pos + Vec2::new(0.0, 1.0), g.clone(), shadow);
    p.galley(pos, g, color);
}

// ---------------------------------------------------------------------------
// Cells

#[allow(clippy::too_many_arguments)]
fn paint_cells(
    painter: &egui::Painter,
    canvas: Rect,
    clip: Rect,
    cells: &[layout::Cell],
    arena: &Arena,
    pal: &Palette,
    highlight: Option<Kind>,
    search_hits: bool,
    labels: &mut Vec<Rect>,
) {
    let clip = canvas.intersect(clip);
    if !clip.is_positive() {
        return;
    }
    let p = painter.with_clip_rect(clip);

    // fills: parents first, children over them
    for c in cells {
        let r = c.rect;
        if !r.is_positive() || !clip.intersects(r) {
            continue;
        }
        let inner = r.shrink2(Vec2::new(GAP, GAP));
        match c.node {
            Some(n) => {
                let node = &arena.nodes[n as usize];
                if c.has_inner {
                    p.rect_filled(inner, 3.0, pal.folder);
                    let hh = header_h(inner);
                    if hh > 0.0 {
                        p.rect_filled(
                            Rect::from_min_size(inner.min, Vec2::new(inner.width(), hh)),
                            0.0,
                            pal.folder_header,
                        );
                    }
                } else {
                    let fill = if node.is_dir {
                        folder_fill(pal, c.kind)
                    } else {
                        pal.kind_color(c.kind)
                    };
                    p.rect_filled(inner, 2.0, fill);
                    sheen(&p, inner);
                }
                if c.hit && search_hits {
                    p.rect_stroke(
                        inner.shrink2(Vec2::new(0.75, 0.75)),
                        2.0,
                        Stroke::new(2.0_f32, pal.hit),
                        egui::StrokeKind::Middle,
                    );
                }
            }
            None if c.free => {
                // the unused space shows the canvas through a hatch
                hatch(&p, inner, pal.free_hatch);
            }
            None => {
                p.rect_filled(inner, 2.0, pal.small_items);
                dots(&p, inner, pal.small_dots);
            }
        }
    }

    // highlight: files of one kind stay bright, everything else dims
    if let Some(k) = highlight {
        for c in cells {
            if c.has_inner {
                continue; // children carry the color
            }
            let dim = match c.node {
                Some(n) => arena.nodes[n as usize].is_dir || c.kind != k,
                None => true,
            };
            if dim && clip.intersects(c.rect) {
                p.rect_filled(c.rect.shrink2(Vec2::new(GAP, GAP)), 2.0, pal.dim);
            }
        }
    }

    // labels
    let ctx = painter.ctx();
    for c in cells {
        let r = c.rect;
        if !clip.intersects(r) || r.width() < 44.0 || r.height() < 16.0 {
            continue;
        }
        let inner = r.shrink2(Vec2::new(GAP, GAP));
        match c.node {
            Some(n) => {
                let node = &arena.nodes[n as usize];
                if c.has_inner {
                    header_label(ctx, &p, inner, node, pal, labels);
                } else {
                    leaf_label(ctx, &p, inner, node, c.frac, pal, labels);
                }
            }
            None if c.free => {
                let Some((bytes, _)) = c.tiny else { continue };
                let tc = pal.free_text;
                let sub = human_size(bytes);
                if r.height() >= 34.0 && r.width() >= 70.0 {
                    if let Some(g) = gfx::fit_text(
                        ctx,
                        "Free space",
                        label_font(theme::size::SMALL, true),
                        tc,
                        r.width() - 12.0,
                    ) {
                        push_label(labels, r.min + Vec2::new(6.0, 5.0), &g);
                        p.galley(r.min + Vec2::new(6.0, 5.0), g, tc);
                    }
                    if let Some(g) = gfx::fit_text(
                        ctx,
                        &sub,
                        label_font(theme::size::SMALL, false),
                        tc,
                        r.width() - 12.0,
                    ) {
                        push_label(labels, r.min + Vec2::new(6.0, 19.0), &g);
                        p.galley(r.min + Vec2::new(6.0, 19.0), g, tc);
                    }
                } else if let Some(g) = gfx::fit_text(
                    ctx,
                    &sub,
                    label_font(theme::size::SMALL, false),
                    tc,
                    r.width() - 10.0,
                ) {
                    let pos = Pos2::new(r.min.x + 5.0, r.center().y - g.size().y / 2.0);
                    push_label(labels, pos, &g);
                    p.galley(pos, g, tc);
                }
            }
            None => {
                let Some((bytes, count)) = c.tiny else {
                    continue;
                };
                let tc = pal.text_weak;
                let title = format!("{} small items", human_count(count as u64));
                let sub = human_size(bytes);
                if r.height() >= 34.0 && r.width() >= 70.0 {
                    if let Some(g) = gfx::fit_text(
                        ctx,
                        &title,
                        label_font(theme::size::SMALL, true),
                        tc,
                        r.width() - 12.0,
                    ) {
                        push_label(labels, r.min + Vec2::new(6.0, 5.0), &g);
                        p.galley(r.min + Vec2::new(6.0, 5.0), g, tc);
                    }
                    if let Some(g) = gfx::fit_text(
                        ctx,
                        &sub,
                        label_font(theme::size::SMALL, false),
                        tc,
                        r.width() - 12.0,
                    ) {
                        push_label(labels, r.min + Vec2::new(6.0, 19.0), &g);
                        p.galley(r.min + Vec2::new(6.0, 19.0), g, tc);
                    }
                } else if let Some(g) = gfx::fit_text(
                    ctx,
                    &sub,
                    label_font(theme::size::SMALL, false),
                    tc,
                    r.width() - 10.0,
                ) {
                    let pos = Pos2::new(r.min.x + 5.0, r.center().y - g.size().y / 2.0);
                    push_label(labels, pos, &g);
                    p.galley(pos, g, tc);
                }
            }
        }
    }
}

/// A folder drawn as a single tile takes a muted tint of its kind.
fn folder_fill(pal: &Palette, kind: Kind) -> Color32 {
    let k = pal.kind_color(kind);
    let mix = |a: u8, b: u8| (a as u16 * 55 / 100 + b as u16 * 45 / 100) as u8;
    Color32::from_rgb(
        mix(pal.folder.r(), k.r()),
        mix(pal.folder.g(), k.g()),
        mix(pal.folder.b(), k.b()),
    )
}

/// Subtle top-light / bottom-shade gradient that gives tiles some depth.
fn sheen(p: &egui::Painter, r: Rect) {
    let mut mesh = egui::Mesh::default();
    let top = theme::white(26);
    let bottom = theme::black(30);
    // vertices [LT, RT, LB, RB], same winding as Mesh::add_rect_with_uv
    let i = mesh.vertices.len() as u32;
    mesh.add_triangle(i, i + 1, i + 2);
    mesh.add_triangle(i + 2, i + 1, i + 3);
    for (pos, color) in [
        (r.left_top(), top),
        (r.right_top(), top),
        (r.left_bottom(), bottom),
        (r.right_bottom(), bottom),
    ] {
        mesh.vertices.push(egui::epaint::Vertex {
            pos,
            uv: egui::epaint::WHITE_UV,
            color,
        });
    }
    p.add(Shape::mesh(mesh));
}

fn hatch(p: &egui::Painter, r: Rect, color: Color32) {
    let step = 9.0;
    // x where a 45° line crosses the bottom edge; clipped to the cell
    let mut x = r.left() - r.height();
    while x < r.right() {
        let x1 = x.max(r.left());
        let x2 = (x + r.height()).min(r.right());
        if x2 > x1 {
            let y = |xx: f32| r.bottom() - (xx - x);
            p.line_segment(
                [Pos2::new(x1, y(x1)), Pos2::new(x2, y(x2))],
                Stroke::new(1.0_f32, color),
            );
        }
        x += step;
    }
}

fn dots(p: &egui::Painter, r: Rect, color: Color32) {
    let area = r.width() * r.height();
    let step = if area > 90_000.0 { 12.0 } else { 7.0 };
    let mut y = r.top() + 4.0;
    while y < r.bottom() - 2.0 {
        let mut x = r.left() + 4.0;
        while x < r.right() - 2.0 {
            p.circle_filled(Pos2::new(x, y), 1.1, color);
            x += step;
        }
        y += step;
    }
}

fn push_label(labels: &mut Vec<Rect>, pos: Pos2, g: &Arc<egui::Galley>) {
    labels.push(Rect::from_min_size(pos, g.size()));
}

fn header_label(
    ctx: &egui::Context,
    p: &egui::Painter,
    r: Rect,
    node: &Node,
    pal: &Palette,
    labels: &mut Vec<Rect>,
) {
    let hh = header_h(r);
    if hh <= 0.0 {
        return;
    }
    let band = Rect::from_min_size(r.min + Vec2::new(5.0, 0.0), Vec2::new(r.width() - 10.0, hh));
    let cy = band.center().y;
    let size_text = human_size(node.size);
    let size_g = text_at(
        ctx,
        &size_text,
        theme::size::SMALL,
        true,
        false,
        pal.text_weak,
    );
    let show_size = band.width() >= size_g.size().x + 150.0;
    let name_w = band.width()
        - if show_size {
            size_g.size().x + 18.0
        } else {
            0.0
        };
    if let Some(g) = gfx::fit_text(
        ctx,
        &node.name,
        label_font(theme::size::SMALL, true),
        pal.text,
        name_w,
    ) {
        let pos = Pos2::new(band.left(), cy - g.size().y / 2.0);
        push_label(labels, pos, &g);
        p.galley(pos, g, pal.text);
    }
    if show_size {
        let pos = Pos2::new(band.right() - size_g.size().x, cy - size_g.size().y / 2.0);
        push_label(labels, pos, &size_g);
        p.galley(pos, size_g, pal.text_weak);
    }
}

fn leaf_label(
    ctx: &egui::Context,
    p: &egui::Painter,
    r: Rect,
    node: &Node,
    frac: f64,
    pal: &Palette,
    labels: &mut Vec<Rect>,
) {
    let is_dir = node.is_dir;
    // text color follows the kind color; folders use the muted folder tint
    let tc = if is_dir {
        pal.text
    } else {
        Palette::text_on(pal.kind_color(kind_of(node)))
    };
    let pad = 6.0;
    let w = r.width() - pad * 2.0;
    if r.height() >= 36.0 && r.width() >= 96.0 {
        // two lines: the name, then its size (and share)
        let big = r.width() * r.height() >= 24_000.0;
        let name_size = if big {
            theme::size::BODY
        } else {
            theme::size::CALL_OUT
        };
        let sub_y = if big { 21.0 } else { 20.0 };
        if let Some(g) = gfx::fit_text(ctx, &node.name, label_font(name_size, true), tc, w) {
            push_label(labels, r.min + Vec2::new(pad, 5.0), &g);
            shadowed(p, r.min + Vec2::new(pad, 5.0), g, tc);
        }
        let sub = if is_dir {
            format!(
                "{} · {} items",
                human_size(node.size),
                human_count(node.files + u64::from(node.dirs))
            )
        } else {
            format!("{} · {:.1}%", human_size(node.size), frac * 100.0)
        };
        if let Some(g) = gfx::fit_text(ctx, &sub, label_font(theme::size::SMALL, false), tc, w) {
            push_label(labels, r.min + Vec2::new(pad, sub_y), &g);
            shadowed(p, r.min + Vec2::new(pad, sub_y), g, tc);
        }
    } else if r.height() >= 16.0 && r.width() >= 44.0 {
        // one line: the name if it fits, otherwise the size
        let pos = Pos2::new(r.min.x + pad, r.center().y);
        match gfx::fit_text(ctx, &node.name, label_font(theme::size::SMALL, true), tc, w) {
            Some(g) => {
                push_label(labels, pos - Vec2::new(0.0, g.size().y / 2.0), &g);
                shadowed(p, pos - Vec2::new(0.0, g.size().y / 2.0), g, tc);
            }
            None => {
                if let Some(g) = gfx::fit_text(
                    ctx,
                    &human_size(node.size),
                    label_font(theme::size::SMALL, false),
                    tc,
                    w,
                ) {
                    push_label(labels, pos - Vec2::new(0.0, g.size().y / 2.0), &g);
                    shadowed(p, pos - Vec2::new(0.0, g.size().y / 2.0), g, tc);
                }
            }
        }
    }
}

fn kind_of(node: &Node) -> Kind {
    if node.is_dir {
        crate::kind::package_kind(&node.name).unwrap_or(Kind::Other)
    } else {
        crate::kind::kind_of(&node.name)
    }
}

/// Hover ring, focus ring.
fn rings(p: &egui::Painter, app: &App, pal: &Palette) {
    let focus = app.focus_node;
    if let Some(h) = app.hovered {
        if let Some(c) = app.cells.get(h) {
            if c.node.is_some() {
                let r = c.rect;
                p.rect_filled(
                    r.shrink2(Vec2::new(GAP, GAP)),
                    2.0,
                    theme::white(if pal.dark { 20 } else { 60 }),
                );
                p.rect_stroke(
                    r.shrink2(Vec2::new(1.25, 1.25)),
                    3.0,
                    Stroke::new(2.5_f32, pal.hover_ring),
                    egui::StrokeKind::Middle,
                );
            }
        }
    }
    if let Some(f) = focus {
        if let Some(c) = app.cells.iter().rev().find(|c| c.node == Some(f)) {
            // it pulses for a moment after a jump, then settles — unless macOS
            // was asked for less motion
            let age = app.focus_at.elapsed().as_secs_f64();
            let alpha = if age < 2.4 && !app.reduce_motion {
                0.55 + 0.45 * (age * std::f32::consts::TAU as f64 * 1.5).sin()
            } else {
                1.0
            };
            let ring = pal.focus_ring.linear_multiply(alpha as f32);
            p.rect_stroke(
                c.rect,
                2.0,
                Stroke::new(5.5_f32, theme::black(if pal.dark { 110 } else { 50 })),
                egui::StrokeKind::Middle,
            );
            p.rect_stroke(
                c.rect.shrink2(Vec2::new(1.5, 1.5)),
                2.0,
                Stroke::new(3.0_f32, ring),
                egui::StrokeKind::Middle,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The map for a screen reader

/// How many cells a screen reader is given: the largest in view. A map can
/// hold thousands, and a list of them all would be no list.
const SPOKEN_CELLS: usize = 50;

/// The cells a screen reader is given: the largest in view, each node once,
/// at most `SPOKEN_CELLS` of them — largest first.
pub(super) fn spoken_cells(app: &App) -> Vec<(u32, Rect, f64)> {
    let mut cells: Vec<(u64, u32, Rect, f64)> = app
        .cells
        .iter()
        .filter_map(|c| {
            let n = c.node?;
            Some((app.arena.nodes[n as usize].size, n, c.rect, c.frac))
        })
        .collect();
    cells.sort_by_key(|c| std::cmp::Reverse(c.0));
    cells.dedup_by(|a, b| a.1 == b.1);
    cells.truncate(SPOKEN_CELLS);
    cells
        .into_iter()
        .map(|(_, n, rect, frac)| (n, rect, frac))
        .collect()
}

/// What a screen reader is given for a cell of the map: its name, its size,
/// whether it is a folder, and its share of the view. One function, so that
/// the self-test looks for the name that is given.
pub(super) fn spoken_name(node: &crate::scan::Node, frac: f64) -> String {
    let share = format!("{:.0}% of this view", frac * 100.0);
    if node.is_dir {
        format!("{}, {}, folder, {share}", node.name, human_size(node.size))
    } else {
        format!("{}, {}, {share}", node.name, human_size(node.size))
    }
}

/// What a screen reader pressed on the map.
#[derive(Clone, Copy)]
enum Spoken {
    Cell(u32),
    AsList,
}

/// The map for a screen reader, which cannot read a picture. The map itself
/// is named by the folder, and says how to have it as a list. Under it hang
/// the largest cells in view, each by name and size — and first, the way to
/// the folder as a list. The pointer cannot reach these: it clicks the map,
/// which finds the cell itself. So each is made pressable for a screen reader
/// alone, and returns what was pressed.
fn spoken(ui: &mut egui::Ui, app: &App, map: &egui::Response, canvas: Rect) -> Option<Spoken> {
    let ctx = ui.ctx().clone();
    if !a11y::asking() {
        return None;
    }
    let key = if cfg!(target_os = "macos") {
        "⌘2"
    } else {
        "Ctrl+2"
    };
    if app.roots.is_empty() {
        a11y::named(map, Role::Group, "Welcome to snout");
        return None;
    }
    let folder = app.current.map(|c| &app.arena.nodes[c as usize]);
    // a location is called as the sidebar calls it, not by its whole path
    let shown = |n: &crate::scan::Node| {
        app.roots
            .iter()
            .find(|r| Some(r.node) == app.current)
            .map_or(n.name.clone(), |r| r.display_name())
    };
    a11y::named(
        map,
        Role::List,
        match folder {
            Some(n) => format!("Map of {}", shorten(&shown(n), 48)),
            None => "Map of every location".to_owned(),
        },
    );
    a11y::described(
        ui,
        map,
        format!(
            "Every file is a rectangle, sized by the space it takes on disk. What is largest in view is listed here; {key} reads the folder as a list."
        ),
    );
    // under the map in the tree
    let list = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("spoken")
            .max_rect(canvas)
            .accessibility_parent(map.id),
    );
    let mut pressed: HashMap<egui::accesskit::NodeId, Spoken> = HashMap::new();
    if folder.is_some() {
        let way = list.interact(
            canvas,
            list.make_persistent_id("as a list"),
            egui::Sense::hover(),
        );
        a11y::control(&way, Role::Button, true, None, "Show this folder as a list");
        a11y::described(
            ui,
            &way,
            format!("The same as {key}: every item of the folder with its name and size."),
        );
        a11y::pressable(ui, &way);
        pressed.insert(way.id.accesskit_id(), Spoken::AsList);
    }
    for (n, rect, frac) in spoken_cells(app) {
        let node = &app.arena.nodes[n as usize];
        let cell = list.interact(
            rect,
            list.make_persistent_id(("cell", n)),
            egui::Sense::hover(),
        );
        a11y::named(&cell, Role::ListItem, spoken_name(node, frac));
        a11y::described(ui, &cell, app.node_path(n));
        a11y::pressable(ui, &cell);
        pressed.insert(cell.id.accesskit_id(), Spoken::Cell(n));
    }
    // which of them a screen reader pressed this frame
    ctx.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::AccessKitActionRequest(r) => pressed.get(&r.target_node).copied(),
            _ => None,
        })
    })
}

// ---------------------------------------------------------------------------
// Tooltips, placeholders, welcome

fn tooltip(app: &App, node: u32, frac: f64, roster: &[(String, u64)]) -> Tip {
    let n = &app.arena.nodes[node as usize];
    let path = app.node_path(node);
    let mut t = Tip::new().title(shorten(&n.name, 56));
    t = t.row(format!(
        "{} · {:.1}% of this view",
        human_size(n.size),
        if n.is_root { 100.0 } else { frac * 100.0 }
    ));
    if n.is_dir {
        t = t.row(format!(
            "{} files, {} folders",
            human_count(n.files),
            human_count(u64::from(n.dirs))
        ));
    } else {
        t = t.row(kind_of(n).label().to_owned());
    }
    t = t.mono(shorten(&path, 84));
    if !roster.is_empty() {
        t = t.dim("Largest inside:");
        for (name, size) in roster.iter().take(8) {
            t = t.row(format!("{:>9}  {}", human_size(*size), shorten(name, 40)));
        }
        t = t.dim("Zoom in, or lower “Merge Items Smaller Than”, to see them");
    }
    t
}

fn placeholder(ctx: &egui::Context, p: &egui::Painter, canvas: Rect, app: &App, pal: &Palette) {
    let text = match app.current {
        // a place being read, or one that could not be, is not "empty"
        Some(c) if app.arena.nodes[c as usize].first_child.is_none() => {
            app.nothing_here().unwrap_or("This folder is empty.")
        }
        Some(_) if !app.show_files => {
            "Only folders are shown — turn on “Show Files” to see their contents."
        }
        Some(_) => "Nothing to draw here.",
        None => "Add a folder to see it here.",
    };
    let g = text_at(ctx, text, theme::size::BODY, false, false, pal.text_faint);
    p.galley(canvas.center() - g.size() / 2.0, g, pal.text_faint);
}

/// The first screen: what the app is for, and the ways to start.
fn welcome(
    ui: &mut egui::Ui,
    p: &egui::Painter,
    canvas: Rect,
    pal: &Palette,
    drag: bool,
) -> Option<Start> {
    let ctx = p.ctx().clone();
    let mut start = None;
    let cx = canvas.center().x;
    // centred a little above the middle, as a window's first screen is
    let logo_size = 96.0;
    let top = canvas.center().y - 112.0;
    gfx::app_icon(p, Pos2::new(cx, top + logo_size / 2.0), logo_size);
    let title = text_at(
        &ctx,
        "See what's eating your disk.",
        theme::size::TITLE1,
        false,
        true,
        pal.text,
    );
    let at = Pos2::new(cx - title.size().x / 2.0, top + logo_size + 18.0);
    a11y::painted(
        ui,
        "welcome-title",
        Rect::from_min_size(at, title.size()),
        "See what's eating your disk.",
        Role::Heading,
    );
    p.galley(at, title, pal.text);
    let sub = text_at(
        &ctx,
        "Every file becomes a rectangle, sized by the space it really occupies on disk.",
        theme::size::BODY,
        false,
        false,
        pal.text_weak,
    );
    let at = Pos2::new(cx - sub.size().x / 2.0, top + logo_size + 46.0);
    a11y::painted(
        ui,
        "welcome-sub",
        Rect::from_min_size(at, sub.size()),
        "Every file becomes a rectangle, sized by the space it really occupies on disk.",
        Role::Label,
    );
    p.galley(at, sub, pal.text_weak);
    // the three ways to start
    let row_y = top + logo_size + 84.0;
    let row = Rect::from_min_size(
        Pos2::new(cx - 270.0, row_y),
        Vec2::new(540.0, metrics::CONTROL),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(row), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            if gfx::push_button(ui, "Scan Home Folder", Button::Accent).clicked() {
                start = Some(Start::Home);
            }
            if gfx::push_button(ui, "Scan Entire Disk", Button::Regular).clicked() {
                start = Some(Start::Disk);
            }
            if gfx::push_button(ui, "Choose Folder…", Button::Regular).clicked() {
                start = Some(Start::Browse);
            }
        });
    });
    let hint = text_at(
        &ctx,
        "…or drop a folder anywhere in this window",
        theme::size::SMALL,
        false,
        false,
        pal.text_faint,
    );
    let at = Pos2::new(cx - hint.size().x / 2.0, row_y + metrics::CONTROL + 16.0);
    a11y::painted(
        ui,
        "welcome-hint",
        Rect::from_min_size(at, hint.size()),
        "…or drop a folder anywhere in this window",
        Role::Label,
    );
    p.galley(at, hint, pal.text_faint);
    if drag {
        // a sheet of glass over the window, with the target drawn on it
        let r = canvas.shrink(10.0);
        p.rect_filled(canvas, 0.0, theme::black(40));
        p.rect_stroke(
            r,
            metrics::CORNER_PANEL,
            Stroke::new(2.0_f32, pal.accent),
            egui::StrokeKind::Middle,
        );
        let g = title_text(&ctx, "Drop to scan", theme::size::TITLE3, pal.accent);
        p.galley(r.center() - g.size() / 2.0, g, pal.accent);
    }
    start
}
