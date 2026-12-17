//! The title bar and the toolbar, which on macOS are one strip across the top
//! of the window: the sidebar's switch, the way back, forward and up, the
//! path, the search field — and one menu for everything else. Dragging the
//! empty strip moves the window; a double click there zooms it.

use eframe::egui;
use egui::{FontId, Pos2, Rect, Role, Sense, Stroke, Vec2};

use crate::a11y;
use crate::fmtutil::human_size;
use crate::gfx::{self, Icon, SegText, Segment};
use crate::kind::Kind;
use crate::theme::{
    self, metrics, num, palette_for, palette_of, semibold, Palette, Style, ThemeMode,
};

use super::{App, VERSION};

/// The search field's width.
const SEARCH_W: f32 = 220.0;
/// Kept free on the right: the field, the menu button, and air between them.
const RIGHT_W: f32 = SEARCH_W + 6.0 + 32.0 + 12.0;
const MENU_W: f32 = 272.0;

/// Where a click in the path leads: a folder, or the overview of all locations.
type Target = Option<u32>;

enum Nav {
    Back,
    Forward,
    Up,
    To(Target),
}

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    // a handle of its own, so that `ui` stays free for the panel
    let ctx = ui.ctx().clone();
    let ctx = &ctx;
    let pal = palette_for(ctx.global_style().visuals.dark_mode);
    // With the sidebar gone the strip is the window's whole top edge, and
    // starts past the traffic lights.
    let leading = if app.sidebar_hidden {
        metrics::TRAFFIC_RIGHT + 6.0
    } else {
        12.0
    };
    egui::Panel::top("toolbar")
        // the hairline under the strip is snout's own
        .show_separator_line(false)
        .frame(
            egui::Frame::side_top_panel(&ctx.global_style())
                .fill(pal.sidebar)
                .inner_margin(egui::epaint::MarginF32 {
                    left: leading,
                    right: 12.0,
                    top: 0.0,
                    bottom: 0.0,
                }),
        )
        .exact_size(metrics::TITLE_BAR)
        .show(ui, |ui| gfx::own(ui, "toolbar", |ui| bar(ui, app)));
    if let Some(pos) = app.view_menu {
        options_menu(ctx, app, pos, &pal);
    } else if let Some(rect) = app.search_rect {
        search_popup(ctx, app, rect, &pal);
    }
}

fn bar(ui: &mut egui::Ui, app: &mut App) {
    let pal = palette_for(ui.visuals().dark_mode);
    let mut go: Option<Nav> = None;
    let mut top_hit: Option<u32> = None;
    let mut menu_at: Option<Pos2> = None;

    // the empty strip drags the window; a double click on it zooms the window
    let band = ui.available_rect_before_wrap();
    // a drag, and no stop for Tab: there is nothing to press there
    let drag = ui.interact(band, ui.scope_id().with("band"), Sense::DRAG);
    // nothing for a screen reader here: it drags the window, that is all
    a11y::silent(ui, &drag);
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if drag.double_clicked() {
        let zoom = !ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Maximized(zoom));
    }

    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let mac = cfg!(target_os = "macos");
        let can_back = app.can_back();
        let can_fwd = app.can_forward();
        let can_up = app.current.is_some();
        let on_overview = app.current.is_none();

        let (show_tip, hide_tip) = if mac {
            ("Show Sidebar  ⌃⌘S", "Hide Sidebar  ⌃⌘S")
        } else {
            ("Show Sidebar", "Hide Sidebar")
        };
        let toggle = gfx::toolbar_item(
            ui,
            "sidebar",
            Icon::Sidebar,
            if app.sidebar_hidden {
                "Show Sidebar"
            } else {
                "Hide Sidebar"
            },
            17.0,
            true,
            if app.sidebar_hidden {
                show_tip
            } else {
                hide_tip
            },
        );
        super::hit("sidebar-toggle", toggle.rect);
        if toggle.clicked() {
            app.sidebar_hidden = !app.sidebar_hidden;
        }
        ui.add_space(6.0);

        match gfx::segmented(
            ui,
            "nav",
            "History",
            false,
            &[
                Segment {
                    content: SegText::Symbol(Icon::Back),
                    name: "Back",
                    selected: false,
                    enabled: can_back,
                    tooltip: if mac {
                        "Back  ⌘[  (⌥←)"
                    } else {
                        "Back  Ctrl+[  (Alt+←)"
                    },
                },
                Segment {
                    content: SegText::Symbol(Icon::Forward),
                    name: "Forward",
                    selected: false,
                    enabled: can_fwd,
                    tooltip: if mac {
                        "Forward  ⌘]  (⌥→)"
                    } else {
                        "Forward  Ctrl+]  (Alt+→)"
                    },
                },
                Segment {
                    content: SegText::Symbol(Icon::Up),
                    name: "Up One Level",
                    selected: false,
                    enabled: can_up,
                    tooltip: if mac {
                        "Up One Level  Esc / ⌘↑"
                    } else {
                        "Up One Level  Esc / Ctrl+↑"
                    },
                },
            ],
        ) {
            Some(0) => go = Some(Nav::Back),
            Some(1) => go = Some(Nav::Forward),
            Some(2) => go = Some(Nav::Up),
            _ => {}
        }
        ui.add_space(10.0);

        // the location: "Overview" when there are several, then the path
        if !app.roots.is_empty() {
            let mut crumbs: Vec<(Target, String)> = Vec::new();
            if app.roots.len() > 1 || on_overview {
                crumbs.push((None, "Overview".to_owned()));
            }
            if app.current.is_some() {
                crumbs.extend(
                    app.breadcrumb()
                        .into_iter()
                        .map(|(n, name)| (Some(n), name)),
                );
            }
            let max_w = (ui.available_width() - RIGHT_W).max(0.0);
            if let Some(t) = draw_crumbs(ui, &crumbs, max_w, &pal) {
                match t {
                    None => go = Some(Nav::To(None)),
                    Some(n) => {
                        if app.current != Some(n) {
                            go = Some(Nav::To(Some(n)));
                        }
                    }
                }
            }
        }

        // right-hand controls, laid out from the right edge: the search field
        // at the very end, the menu before it
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
            let id = ui.scope_id().with("search");
            let field = gfx::field_frame(
                ui,
                id,
                Vec2::new(SEARCH_W, metrics::CONTROL),
                gfx::Lead::Search,
            );
            // the text keeps clear of the clear button while there is one
            let mut inner = field.inner;
            if !app.search_query.is_empty() {
                inner.max.x -= 16.0;
            }
            let resp = gfx::text_edit(ui, inner, id, &mut app.search_query, "Search", "Search");
            // a search field, as the system's own are — not a place for any text
            ui.ctx()
                .accesskit_node_builder(resp.id, |node| node.set_role(Role::SearchInput));
            a11y::described(ui, &resp, "Enter opens the largest match on the map");
            if !app.search_query.is_empty() {
                let clear_at = Pos2::new(field.rect.right() - 12.0, field.rect.center().y);
                let clear = ui.interact(
                    Rect::from_center_size(clear_at, Vec2::splat(16.0)),
                    id.with("clear"),
                    Sense::click(),
                );
                a11y::named(&clear, Role::Button, "Clear Search");
                gfx::focus_ring(ui, &clear, metrics::CORNER);
                if ui.is_rect_visible(field.rect) {
                    let p = ui.painter_at(field.rect);
                    gfx::icon(
                        &p,
                        Icon::Clear,
                        clear_at,
                        14.0,
                        if gfx::hovered(&clear) {
                            pal.text_weak
                        } else {
                            pal.text_faint
                        },
                    );
                }
                if clear
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    app.search_query.clear();
                    resp.request_focus();
                }
            }
            app.search_box = Some(resp.id);
            app.search_rect = Some(field.rect);
            // Tab goes from the field into what it found: the hit comes next
            // in the order, though it is drawn at the end of the frame
            if let (Some(id), Some(layer)) = (app.search_hit, app.search_hits_layer) {
                ui.ctx().memory_mut(|m| m.interested_in_focus(id, layer));
            }
            super::hit("search", field.rect);
            // Enter in the field opens the top match. A single-line field gives
            // the keyboard up as soon as Enter is pressed, in this same frame:
            // it has lost the focus here, not kept it
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(top) = app.search_results.first().map(|h| h.node) {
                    top_hit = Some(top);
                }
            }
            if app.focus_search {
                app.focus_search = false;
                resp.request_focus();
            }

            let more = gfx::toolbar_item(
                ui,
                "more",
                Icon::More,
                "More Options",
                16.0,
                true,
                &format!("More Options — snout {VERSION}"),
            );
            super::hit("more", more.rect);
            if more.clicked() {
                menu_at = Some(Pos2::new(
                    more.rect.right() - MENU_W - 6.0,
                    more.rect.bottom() + 6.0,
                ));
            }
        });
    });

    match go {
        Some(Nav::Back) => app.go_back(),
        Some(Nav::Forward) => app.go_forward(),
        Some(Nav::Up) => app.zoom_out(),
        Some(Nav::To(t)) => app.navigate_to(t),
        None => {}
    }
    if let Some(n) = top_hit {
        app.search_query.clear();
        if let Some(id) = app.search_box {
            app.surrender_focus(id);
        }
        app.jump_to(n);
    }
    if menu_at.is_some() {
        app.view_menu = menu_at;
        if let Some(id) = app.search_box {
            app.surrender_focus(id);
        }
    }
}

/// Path segments, left to right; middle segments collapse to "…" when they
/// do not fit. Returns where a clicked segment leads.
fn draw_crumbs(
    ui: &mut egui::Ui,
    crumbs: &[(Target, String)],
    max_w: f32,
    pal: &Palette,
) -> Option<Target> {
    if max_w < 48.0 || crumbs.is_empty() {
        return None;
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::new(max_w, 26.0), Sense::hover());
    let ctx = ui.ctx().clone();
    let painter = ui.painter_at(rect);
    let last = crumbs.len() - 1;
    const SEP: f32 = 16.0;
    const PAD: f32 = 6.0;
    const ELL: f32 = 12.0;

    // the font and colour of a segment: the current one is the title
    let font = |k: usize| {
        FontId::new(
            theme::size::BODY,
            if k == last {
                semibold()
            } else {
                egui::FontFamily::Proportional
            },
        )
    };
    let color = |k: usize| if k == last { pal.text } else { pal.text_weak };
    let galleys: Vec<std::sync::Arc<egui::Galley>> = crumbs
        .iter()
        .enumerate()
        .map(|(k, (_, name))| gfx::text_galley(&ctx, name, &font(k), color(k)))
        .collect();
    let width = |k: usize| galleys[k].size().x + PAD * 2.0;
    let total = |shown: &[usize]| -> f32 {
        shown.iter().map(|&k| width(k)).sum::<f32>()
            + SEP * shown.len().saturating_sub(1) as f32
            + if shown.len() < crumbs.len() {
                ELL + SEP
            } else {
                0.0
            }
    };

    // drop middle segments until everything fits (the last one may ellipsize)
    let mut shown: Vec<usize> = (0..crumbs.len()).collect();
    while shown.len() > 2 && total(&shown) > rect.width() {
        shown.remove(shown.len() / 2);
    }
    let collapsed = shown.len() < crumbs.len();

    // geometry pass
    struct Seg {
        rect: Rect,
        kind: SegKind,
    }
    enum SegKind {
        Gap(usize),
        Crumb(usize),
    }
    let mut segs: Vec<Seg> = Vec::new();
    let mut x = rect.left();
    for (pos, &k) in shown.iter().enumerate() {
        if collapsed && pos == 1 {
            let r = Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new(x + ELL, rect.bottom()));
            segs.push(Seg {
                rect: r,
                kind: SegKind::Gap(k),
            });
            x = r.right() + SEP;
        }
        let w = width(k).min(rect.right() - x);
        let r = Rect::from_min_size(
            Pos2::new(x, rect.top()),
            Vec2::new(w.max(0.0), rect.height()),
        );
        segs.push(Seg {
            rect: r,
            kind: SegKind::Crumb(k),
        });
        x = r.right() + SEP;
    }

    // interaction pass (hover backgrounds go under the text)
    let mut hovered: Vec<Rect> = Vec::new();
    let mut clicked: Option<Target> = None;
    for (n, seg) in segs.iter().enumerate() {
        let resp = ui.interact(seg.rect, egui::Id::unique(("crumb", n)), Sense::click());
        // to a screen reader: where the segment leads, by name
        let (name, leads) = match seg.kind {
            SegKind::Gap(_) => {
                let hidden: Vec<&str> = (0..crumbs.len())
                    .filter(|j| !shown.contains(j))
                    .map(|j| crumbs[j].1.as_str())
                    .collect();
                (
                    "More folders".to_owned(),
                    format!("Go to {}", hidden.first().copied().unwrap_or("")),
                )
            }
            SegKind::Crumb(k) => (crumbs[k].1.clone(), format!("Go to {}", crumbs[k].1)),
        };
        a11y::named(&resp, Role::Button, name);
        a11y::described(ui, &resp, leads);
        gfx::focus_ring(ui, &resp, metrics::CORNER);
        let resp = if gfx::hovered(&resp) {
            hovered.push(seg.rect);
            resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            resp
        };
        match seg.kind {
            SegKind::Gap(k) => {
                let hidden: Vec<&str> = (0..crumbs.len())
                    .filter(|j| !shown.contains(j))
                    .map(|j| crumbs[j].1.as_str())
                    .collect();
                if resp
                    .on_hover_text(format!("Go to {}", hidden.first().copied().unwrap_or("")))
                    .clicked()
                {
                    clicked = Some(crumbs[k.min(last)].0);
                }
            }
            SegKind::Crumb(k) => {
                if resp
                    .on_hover_text(format!("Go to {}", crumbs[k].1))
                    .clicked()
                {
                    clicked = Some(crumbs[k].0);
                }
            }
        }
    }
    for r in &hovered {
        painter.rect_filled(*r, metrics::CORNER, gfx::hover_fill(pal));
    }

    // paint pass
    for (n, seg) in segs.iter().enumerate() {
        match seg.kind {
            SegKind::Gap(_) => {
                painter.text(
                    seg.rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "…",
                    egui::FontId::proportional(theme::size::BODY),
                    pal.text_faint,
                );
            }
            SegKind::Crumb(k) => {
                let avail = seg.rect.width() - PAD;
                let color = color(k);
                let y = seg.rect.center().y - galleys[k].size().y / 2.0;
                // a segment too long even on its own is cut with an ellipsis
                if let Some(g) = gfx::fit_text(&ctx, &crumbs[k].1, font(k), color, avail) {
                    painter.galley(Pos2::new(seg.rect.left() + PAD, y), g, color);
                }
                if n + 1 < segs.len() {
                    let c = Pos2::new(seg.rect.right() + SEP / 2.0, seg.rect.center().y);
                    gfx::icon(&painter, Icon::Chevron, c, 8.0, pal.text_faint);
                }
            }
        }
    }
    clicked
}

// ---------------------------------------------------------------------------
// Matches under the search field

/// Matches under the search field, largest first. Enter in the field opens
/// the top one; a click anywhere else closes the list.
///
/// The list says what it was searched in. While a scan reads, and after one
/// was stopped, that is only part of the place — and a search that found
/// nothing says so, and why, instead of showing nothing at all: which read
/// as a search that had stopped working.
fn search_popup(ctx: &egui::Context, app: &mut App, field: Rect, pal: &Palette) {
    app.search_shown = None;
    app.search_hit = None;
    // still being typed: not searched for yet
    if app.search_query.trim().is_empty() || app.search_query != app.search_applied {
        return;
    }
    let total = app.search_total;
    let scope = app.search_scope();
    // nothing found in a place read whole: there is nothing to say
    if total == 0 && scope.is_none() {
        return;
    }
    if super::dialogs::dismiss_shield(ctx, "search-shield") {
        if let Some(id) = app.search_box {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        return;
    }
    let stopped: Vec<String> = app.stopped().map(|r| r.display_name()).collect();
    let files: u64 = app
        .roots
        .iter()
        .map(|r| app.arena.nodes[r.node as usize].files)
        .sum();
    let places = match stopped.as_slice() {
        [one] => one.clone(),
        many => format!("{} locations", many.len()),
    };
    let header = match (total, scope) {
        (0, Some(super::SearchScope::Reading)) => format!(
            "No matches yet — the scan is still reading · {} files so far",
            crate::fmtutil::human_count(files)
        ),
        (0, Some(super::SearchScope::Stopped)) => {
            format!("No matches in what was read — the scan of {places} was stopped")
        }
        (0, None) => "No matches".to_owned(),
        (_, Some(super::SearchScope::Reading)) => format!(
            "{} matches so far, largest first — the scan is still reading · Enter opens the top one",
            crate::fmtutil::human_count(total as u64)
        ),
        (_, Some(super::SearchScope::Stopped)) => format!(
            "{} matches in what was read, largest first — the scan of {places} was stopped · Enter opens the top one",
            crate::fmtutil::human_count(total as u64)
        ),
        (_, None) => format!(
            "{} matches, largest first — Enter opens the top one",
            crate::fmtutil::human_count(total as u64)
        ),
    };
    let mut again = false;
    app.search_shown = Some(header.clone());
    // taken out for as long as the list is drawn, and put back after: a
    // copy would be made of every name and path on every frame it is open
    let rows: Vec<super::SearchHit> = std::mem::take(&mut app.search_results);
    let mut pick: Option<u32> = None;
    let width = (field.width() + 150.0).max(430.0);
    let pos = Pos2::new((field.right() - width).max(8.0), field.bottom() + 8.0);
    let name_font = FontId::new(theme::size::BODY, egui::FontFamily::Proportional);
    let dir_font = FontId::new(theme::size::BODY, semibold());
    let path_font = FontId::new(theme::size::SMALL, egui::FontFamily::Proportional);
    let size_font = FontId::new(theme::size::BODY, num());
    let max_h = (ctx.content_rect().bottom() - pos.y - 16.0).clamp(60.0, 440.0);
    egui::Area::new(egui::Id::unique("search-results"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .constrain(true)
        // to a screen reader: the list of what was found
        .role(Role::List)
        .accessible_name("Search Results")
        .show(ctx, |ui| {
            gfx::popup_frame(ui, 6.0).show(ui, |ui| {
                ui.set_width(width);
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(header)
                            .size(theme::size::SMALL)
                            .color(pal.text_weak),
                    )
                    .wrap(),
                );
                if total == 0 {
                    // found nothing, and there is more to read: the way to
                    // read it is here too
                    if scope == Some(super::SearchScope::Stopped) {
                        ui.add_space(6.0);
                        let b = gfx::push_button(ui, "Rescan", gfx::Button::Accent);
                        super::hit("search-rescan", b.rect);
                        again = b.clicked();
                        ui.add_space(2.0);
                    }
                    return;
                }
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .max_height(max_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        // One stop for the keyboard, as a list is: Tab comes
                        // to the first hit — or to the one the keyboard is on
                        // — and ↑ and ↓ go through them
                        let ids: Vec<egui::Id> = (0..rows.len())
                            .map(|i| ui.make_persistent_id(("hit", i)))
                            .collect();
                        let on = |id: egui::Id| ui.ctx().memory(|m| m.has_focus(id));
                        let stop = ids.iter().position(|&id| on(id)).unwrap_or(0);
                        app.search_hit = Some(ids[stop]);
                        app.search_hits_layer = Some(ui.layer_id());
                        gfx::one_stop(&ids, false);
                        for (i, hit) in rows.iter().enumerate() {
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 44.0),
                                egui::Sense::hover(),
                            );
                            let resp = ui.interact(
                                rect,
                                ids[i],
                                if i == stop {
                                    egui::Sense::click()
                                } else {
                                    egui::Sense::CLICK
                                },
                            );
                            if i == stop {
                                gfx::focus_ring(ui, &resp, metrics::CORNER);
                            }
                            if a11y::asking() {
                                a11y::named(
                                    &resp,
                                    Role::Button,
                                    if hit.is_dir {
                                        format!("{}, folder, {}", hit.name, human_size(hit.size))
                                    } else {
                                        format!("{}, {}", hit.name, human_size(hit.size))
                                    },
                                );
                                a11y::described(
                                    ui,
                                    &resp,
                                    format!("{}\nOpens where it is on the map", hit.path),
                                );
                            }
                            if !ui.is_rect_visible(rect) {
                                continue;
                            }
                            // the row under the pointer is the one a click opens: lit like a menu item
                            let lit = gfx::rect_contains_pointer(ui, rect);
                            let (name_color, path_color, size_color) = if lit {
                                (pal.on_accent, pal.on_accent, pal.on_accent)
                            } else {
                                (pal.text, pal.text_faint, pal.text_weak)
                            };
                            let p = ui.painter_at(rect);
                            if lit {
                                p.rect_filled(rect, metrics::CORNER, pal.accent);
                            }
                            p.circle_filled(
                                Pos2::new(rect.left() + 12.0, rect.top() + 15.0),
                                3.5,
                                pal.kind_color(hit.kind),
                            );
                            let size_g = gfx::text_galley(
                                ui.ctx(),
                                &crate::fmtutil::human_size(hit.size),
                                &size_font,
                                size_color,
                            );
                            let label = if hit.is_dir {
                                format!("{}/", hit.name)
                            } else {
                                hit.name.clone()
                            };
                            let name_w = rect.width() - 28.0 - size_g.size().x - 12.0;
                            if let Some(g) = gfx::fit_text(
                                ui.ctx(),
                                &label,
                                if hit.is_dir {
                                    dir_font.clone()
                                } else {
                                    name_font.clone()
                                },
                                name_color,
                                name_w.max(40.0),
                            ) {
                                p.galley(
                                    Pos2::new(rect.left() + 24.0, rect.top() + 7.0),
                                    g,
                                    name_color,
                                );
                            }
                            p.galley(
                                Pos2::new(rect.right() - 12.0 - size_g.size().x, rect.top() + 7.0),
                                size_g,
                                size_color,
                            );
                            if let Some(g) = gfx::fit_text(
                                ui.ctx(),
                                &hit.path,
                                path_font.clone(),
                                path_color,
                                rect.width() - 36.0,
                            ) {
                                p.galley(
                                    Pos2::new(rect.left() + 24.0, rect.top() + 25.0),
                                    g,
                                    path_color,
                                );
                            }
                            if resp
                                .on_hover_text(format!("{}\n{}", hit.name, hit.path))
                                .clicked()
                            {
                                pick = Some(hit.node);
                            }
                        }
                    });
            });
        });
    app.search_results = rows;
    if again {
        app.rescan_stopped();
    }
    if let Some(n) = pick {
        app.search_query.clear();
        if let Some(id) = app.search_box {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        app.jump_to(n);
    }
}

// ---------------------------------------------------------------------------
// The options menu

fn options_menu(ctx: &egui::Context, app: &mut App, pos: Pos2, pal: &Palette) {
    // a click anywhere else closes it; that click is swallowed by the shield
    if super::dialogs::dismiss_shield(ctx, "view-options-shield") {
        app.view_menu = None;
        return;
    }
    let screen = ctx.content_rect();
    let pos = Pos2::new(
        pos.x.clamp(
            screen.left() + 8.0,
            (screen.right() - MENU_W - 8.0).max(screen.left() + 8.0),
        ),
        pos.y,
    );
    egui::Area::new(egui::Id::unique("view-options"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .role(Role::Menu)
        .accessible_name("More Options")
        .show(ctx, |ui| {
            gfx::popup_frame(ui, 14.0).show(ui, |ui| options_ui(ui, app, pal));
        });
}

fn options_ui(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    ui.set_width(MENU_W - 28.0);
    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);

    if toggle_row(
        ui,
        "Show Files",
        app.show_files,
        "Lay out files as tiles; off: folders only",
    )
    .clicked()
    {
        app.show_files = !app.show_files;
    }
    if toggle_row(
        ui,
        "Show Free Space",
        app.show_free,
        "The volume's unused space as a hatched block next to a whole-disk scan",
    )
    .clicked()
    {
        app.show_free = !app.show_free;
    }

    gfx::separator(ui);
    ui.add_space(12.0);
    setting_title(ui, "Appearance", None);
    ui.add_space(6.0);
    let theme = app.theme;
    let tip = "The look of the window; System follows what is set in System Settings";
    if let Some(k) = gfx::small_segmented(
        ui,
        "appearance",
        "Appearance",
        true,
        &[
            Segment {
                content: SegText::Text("System"),
                name: "System",
                selected: theme == ThemeMode::System,
                enabled: true,
                tooltip: tip,
            },
            Segment {
                content: SegText::Text("Light"),
                name: "Light",
                selected: theme == ThemeMode::Light,
                enabled: true,
                tooltip: tip,
            },
            Segment {
                content: SegText::Text("Dark"),
                name: "Dark",
                selected: theme == ThemeMode::Dark,
                enabled: true,
                tooltip: tip,
            },
        ],
    ) {
        app.theme = match k {
            0 => ThemeMode::System,
            1 => ThemeMode::Light,
            _ => ThemeMode::Dark,
        };
    }
    ui.add_space(14.0);
    setting_title(ui, "Theme", Some(app.style.name()));
    ui.add_space(6.0);
    theme_row(ui, app);
    ui.add_space(14.0);
    setting_title(ui, "Merge Items Smaller Than", None);
    ui.add_space(6.0);
    // the widths the View menu offers too
    let tiny = &crate::menu::MERGE;
    let at = tiny
        .iter()
        .position(|&v| (v - app.tiny_px).abs() < 0.5)
        .unwrap_or(2);
    let tip = "Items that would get less than this many pixels on a side are drawn as one dotted block, so the readable names stand out";
    let segment = |k: usize, label: &'static str| Segment {
        content: SegText::Text(label),
        name: label,
        selected: at == k,
        enabled: true,
        tooltip: tip,
    };
    if let Some(k) = gfx::small_segmented(
        ui,
        "tiny",
        "Merge Items Smaller Than",
        true,
        &[
            segment(0, "Off"),
            segment(1, "4 px"),
            segment(2, "8 px"),
            segment(3, "16 px"),
            segment(4, "32 px"),
        ],
    ) {
        app.tiny_px = tiny[k];
    }

    ui.add_space(12.0);
    gfx::separator(ui);
    ui.add_space(8.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new(
                "Options apply at once and are never saved — snout leaves nothing behind.",
            )
            .size(theme::size::SMALL)
            .color(pal.text_faint),
        )
        .wrap(),
    );
}

/// The title of a group of settings ("Appearance"): small, bold, quiet —
/// and at its trailing edge, faint, what the group is set to.
fn setting_title(ui: &mut egui::Ui, text: &str, trailing: Option<&str>) {
    let pal = palette_for(ui.visuals().dark_mode);
    let font = FontId::new(theme::size::SMALL, semibold());
    // laid out through a borrow that ends before the row is allocated
    let (g, note) = {
        let p = ui.painter();
        (
            p.layout_no_wrap(text.to_owned(), font.clone(), pal.text_weak),
            trailing.map(|t| p.layout_no_wrap(t.to_owned(), font, pal.text_faint)),
        )
    };
    let h = g.size().y.max(note.as_ref().map_or(0.0, |n| n.size().y));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    a11y::named(
        &resp,
        Role::Label,
        match trailing {
            Some(t) => format!("{text}, {t}"),
            None => text.to_owned(),
        },
    );
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.galley(rect.min, g, pal.text_weak);
        if let Some(note) = note {
            p.galley(
                Pos2::new(rect.right() - note.size().x, rect.min.y),
                note,
                pal.text_faint,
            );
        }
    }
}

/// What the self-test clicks to pick a theme, in the order of `Style::ALL`.
const SWATCHES: [&str; Style::ALL.len()] = [
    "style-system",
    "style-pastel",
    "style-vivid",
    "style-ocean",
    "style-autumn",
    "style-berry",
    "style-graphite",
];

/// The kinds of file a swatch shows, its largest tile first: four that lie
/// far apart in every theme.
const SWATCH_KINDS: [Kind; 4] = [Kind::Video, Kind::Image, Kind::Archive, Kind::Code];
/// Their tiles' shares of the swatch, largest first as the layout wants them.
const SWATCH_WEIGHTS: [f64; 4] = [36.0, 27.0, 21.0, 16.0];

/// One swatch per theme, the menu's width: the map in miniature, in the
/// colours the theme gives it in this appearance — with the accent for a ring
/// round the one in use. Picking one changes the map there and then, behind
/// the menu, which stays open to try another.
fn theme_row(ui: &mut egui::Ui, app: &mut App) {
    let dark = ui.visuals().dark_mode;
    let pal = palette_for(dark);
    const SIDE: f32 = 26.0;
    const GAP: f32 = 9.0;
    /// where the labels of the menu start
    const INSET: f32 = 8.0;
    /// the air between a swatch and its ring
    const RING: f32 = 3.0;

    let (row, group) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), SIDE), Sense::hover());
    // to a screen reader: a group of choices, the swatches under it
    a11y::named(&group, Role::RadioGroup, "Theme");
    let swatches = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(ui.scope_id().with("swatches"))
            .max_rect(row)
            .accessibility_parent(group.id),
    );
    // the rings lie outside the row
    let p = ui.painter_at(row.expand(RING));
    let mut picked = None;
    for (k, style) in Style::ALL.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(row.left() + INSET + k as f32 * (SIDE + GAP), row.top()),
            Vec2::splat(SIDE),
        );
        let resp = swatches
            .interact(rect, ui.scope_id().with(("theme", k)), Sense::click())
            .on_hover_text(format!("{} — {}", style.name(), style.about()))
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        super::hit(SWATCHES[k], rect);
        a11y::toggled(&resp, Role::RadioButton, style == app.style, style.name());
        a11y::described(ui, &resp, style.about());
        if resp.clicked() {
            picked = Some(style);
        }
        if !ui.is_rect_visible(rect) {
            continue;
        }
        let of = palette_of(style, dark);
        p.rect_filled(rect, metrics::CORNER, of.canvas);
        let ground = rect.shrink(3.0);
        let tiles = crate::treemap::squarify(
            &SWATCH_WEIGHTS,
            crate::treemap::Rect {
                x: ground.left(),
                y: ground.top(),
                w: ground.width(),
                h: ground.height(),
            },
        );
        // a hair of the ground between the tiles
        for (tile, kind) in tiles.iter().zip(SWATCH_KINDS) {
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(tile.x + 0.5, tile.y + 0.5),
                    Pos2::new(tile.x + tile.w - 0.5, tile.y + tile.h - 0.5),
                ),
                2.5,
                of.kind_color(kind),
            );
        }
        let ring = rect.expand(RING - 1.0);
        let round = metrics::CORNER + RING - 1.0;
        if style == app.style {
            p.rect_stroke(
                ring,
                round,
                Stroke::new(2.0_f32, pal.accent),
                egui::StrokeKind::Middle,
            );
        } else if gfx::hovered(&resp) {
            p.rect_stroke(
                ring,
                round,
                Stroke::new(1.0_f32, pal.border_strong),
                egui::StrokeKind::Middle,
            );
        }
        // drawn after the tiles: an opaque fill covers half of it otherwise
        p.rect_stroke(
            rect.shrink(0.5),
            metrics::CORNER,
            Stroke::new(1.0_f32, pal.border_strong),
            egui::StrokeKind::Middle,
        );
    }
    if let Some(style) = picked {
        app.style = style;
    }
}

/// A row of a menu that can be on or off: the label, and a tick at the
/// trailing edge while it is on.
fn toggle_row(ui: &mut egui::Ui, text: &str, on: bool, tip: &str) -> egui::Response {
    let pal = palette_for(ui.visuals().dark_mode);
    let font = FontId::new(theme::size::BODY, egui::FontFamily::Proportional);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
    a11y::toggled(&resp, Role::MenuItemCheckBox, on, text);
    a11y::described(ui, &resp, tip);
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        if gfx::hovered(&resp) {
            p.rect_filled(rect, metrics::CORNER, gfx::hover_fill(&pal));
        }
        let g = gfx::text_galley(ui.ctx(), text, &font, pal.text);
        p.galley(
            Pos2::new(rect.left() + 8.0, rect.center().y - g.size().y / 2.0),
            g,
            pal.text,
        );
        if on {
            gfx::icon(
                &p,
                Icon::Check,
                Pos2::new(rect.right() - 16.0, rect.center().y),
                12.0,
                pal.text,
            );
        }
    }
    resp.on_hover_text(tip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}
