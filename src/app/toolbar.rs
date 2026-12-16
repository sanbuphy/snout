//! Top bar: brand, history buttons, breadcrumb, search field, and the view
//! options popover.

use eframe::egui;
use egui::{Pos2, Sense, Stroke, Vec2};

use crate::gfx::{self, Icon};
use crate::theme::{self, palette_for, semibold, ThemeMode};

use super::{App, VERSION};

/// Horizontal room reserved for the right-hand controls.
const RIGHT_W: f32 = 340.0;
const POPOVER_W: f32 = 264.0;

enum Nav {
    Back,
    Forward,
    Up,
    To(u32),
    Overview,
}

pub fn show(ctx: &egui::Context, app: &mut App) {
    let pal = *palette_for(theme::is_dark(ctx, app.theme));
    egui::TopBottomPanel::top("toolbar")
        .frame(
            egui::Frame::side_top_panel(&ctx.style())
                .fill(pal.panel)
                .inner_margin(egui::Margin::symmetric(12.0, 7.0)),
        )
        .show(ctx, |ui| bar(ui, app));
    if let Some(pos) = app.view_menu {
        options_popover(ctx, app, pos, &pal);
    } else if let Some(rect) = app.search_rect {
        search_popup(ctx, app, rect, &pal);
    }
}

/// Matches under the search field, largest first. Enter in the field opens
/// the top one; a click anywhere else closes the list.
fn search_popup(ctx: &egui::Context, app: &mut App, field: egui::Rect, pal: &theme::Palette) {
    if app.search_query.trim().is_empty() || app.search_results.is_empty() {
        return;
    }
    if super::dialogs::dismiss_shield(ctx, "search-shield") {
        if let Some(id) = app.search_box {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        return;
    }
    let total = app.search_total;
    let rows: Vec<super::SearchHit> = app.search_results.clone();
    let mut pick: Vec<u32> = Vec::new();
    let width = (field.width() + 150.0).max(430.0);
    let pos = Pos2::new((field.right() - width).max(8.0), field.bottom() + 6.0);
    let name_font = egui::FontId::new(12.5, egui::FontFamily::Proportional);
    let bold_font = egui::FontId::new(12.5, semibold());
    let dim_font = egui::FontId::new(10.5, egui::FontFamily::Proportional);
    let size_font = egui::FontId::new(11.5, egui::FontFamily::Monospace);
    egui::Area::new(egui::Id::new("search-results"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .constrain(true)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(pal.panel)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .rounding(10.0)
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 8.0),
                    blur: 20.0,
                    spread: 0.0,
                    color: egui::Color32::from_black_alpha(130),
                })
                .inner_margin(egui::Margin::symmetric(6.0, 6.0))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(
                        egui::RichText::new(format!(
                            "{} matches, largest first — Enter opens the top one",
                            crate::fmtutil::human_count(total as u64)
                        ))
                        .size(11.0)
                        .color(pal.text_faint),
                    ));
                    ui.add_space(2.0);
                    egui::ScrollArea::vertical()
                        .max_height(400.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for hit in &rows {
                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 36.0),
                                    egui::Sense::click(),
                                );
                                if ui.rect_contains_pointer(rect) {
                                    ui.painter().rect_filled(rect, 6.0, pal.card_hover);
                                }
                                let p = ui.painter_at(rect);
                                p.circle_filled(
                                    Pos2::new(rect.left() + 10.0, rect.top() + 10.0),
                                    3.5,
                                    pal.kind_color(hit.kind),
                                );
                                let size_g = gfx::text_galley(
                                    ui.ctx(),
                                    &crate::fmtutil::human_size(hit.size),
                                    &size_font,
                                    pal.text,
                                );
                                let label = if hit.is_dir {
                                    format!("{}/", hit.name)
                                } else {
                                    hit.name.clone()
                                };
                                let name_w = rect.width() - 26.0 - size_g.size().x - 16.0;
                                if let Some(g) = gfx::fit_text(
                                    ui.ctx(),
                                    &label,
                                    if hit.is_dir {
                                        bold_font.clone()
                                    } else {
                                        name_font.clone()
                                    },
                                    pal.text,
                                    name_w.max(40.0),
                                ) {
                                    p.galley(
                                        Pos2::new(rect.left() + 22.0, rect.top() + 2.0),
                                        g,
                                        pal.text,
                                    );
                                }
                                p.galley(
                                    Pos2::new(
                                        rect.right() - 6.0 - size_g.size().x,
                                        rect.top() + 2.5,
                                    ),
                                    size_g,
                                    pal.text,
                                );
                                if let Some(g) = gfx::fit_text(
                                    ui.ctx(),
                                    &hit.path,
                                    dim_font.clone(),
                                    pal.text_faint,
                                    rect.width() - 30.0,
                                ) {
                                    p.galley(
                                        Pos2::new(rect.left() + 22.0, rect.top() + 19.0),
                                        g,
                                        pal.text_faint,
                                    );
                                }
                                if resp
                                    .on_hover_text(format!("{}\n{}", hit.name, hit.path))
                                    .clicked()
                                {
                                    pick.push(hit.node);
                                }
                            }
                        });
                });
        });
    if let Some(n) = pick.pop() {
        app.search_query.clear();
        if let Some(id) = app.search_box {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        app.jump_to(n);
    }
}

fn bar(ui: &mut egui::Ui, app: &mut App) {
    let pal = *palette_for(ui.visuals().dark_mode);
    let mut go: Option<Nav> = None;
    let mut top_hit: Option<u32> = None;
    let mut focus_id: Option<egui::Id> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let mac = cfg!(target_os = "macos");
        let can_back = app.can_back();
        let can_fwd = app.can_forward();
        let can_up = app.current.is_some();
        let multi = app.roots.len() > 1;
        let on_overview = app.current.is_none();

        // brand
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::hover());
        gfx::draw_logo(&ui.painter_at(rect), rect, 5.0, &pal);
        resp.on_hover_text(format!(
            "snout {VERSION} — sniff out what's eating your disk"
        ));
        let word = egui::RichText::new(super::NAME)
            .family(semibold())
            .size(15.0)
            .color(pal.text);
        ui.add(egui::Label::new(word));
        ui.add_space(4.0);
        ui.separator();

        // history
        if gfx::icon_button(
            ui,
            Icon::Back,
            can_back,
            if mac {
                "Back  ⌘[  (Alt+←)"
            } else {
                "Back  Ctrl+[  (Alt+←)"
            },
        )
        .clicked()
        {
            go = Some(Nav::Back);
        }
        if gfx::icon_button(
            ui,
            Icon::Forward,
            can_fwd,
            if mac {
                "Forward  ⌘]  (Alt+→)"
            } else {
                "Forward  Ctrl+]  (Alt+→)"
            },
        )
        .clicked()
        {
            go = Some(Nav::Forward);
        }
        if gfx::icon_button(
            ui,
            Icon::Up,
            can_up,
            if mac {
                "Up one level  Esc / ⌘↑"
            } else {
                "Up one level  Esc / Ctrl+↑"
            },
        )
        .clicked()
        {
            go = Some(Nav::Up);
        }
        ui.separator();

        // the location: "Overview" (several locations) and the path segments
        if app.roots.is_empty() {
            ui.label(egui::RichText::new("Welcome").color(pal.text_weak));
        } else {
            if multi {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(80.0, 26.0), Sense::click());
                let v = ui.style().interact(&resp);
                if resp.hovered() || on_overview {
                    ui.painter().rect_filled(rect, 6.0, v.weak_bg_fill);
                }
                let g = ui.painter().layout_no_wrap(
                    "Overview".to_owned(),
                    egui::FontId::new(
                        12.5,
                        if on_overview {
                            semibold()
                        } else {
                            egui::FontFamily::Proportional
                        },
                    ),
                    if on_overview { pal.text } else { pal.text_weak },
                );
                ui.painter()
                    .galley(rect.center() - g.size() / 2.0, g, pal.text);
                if resp
                    .on_hover_text("All scanned locations side by side")
                    .clicked()
                {
                    go = Some(Nav::Overview);
                }
                ui.add_space(2.0);
            }
            if let Some(cur) = app.current {
                let crumbs = app.breadcrumb();
                let max_w = (ui.available_width() - RIGHT_W).max(0.0);
                if let Some(n) = draw_crumbs(ui, &crumbs, max_w, &pal) {
                    if n != cur {
                        go = Some(Nav::To(n));
                    }
                }
            }
        }

        // right-hand controls (laid out from the right edge)
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (icon, tip) = match app.theme {
                ThemeMode::System => (Icon::Sun, "Theme: follows the system — click for dark"),
                ThemeMode::Dark => (Icon::Moon, "Theme: dark — click for light"),
                ThemeMode::Light => (Icon::Sun, "Theme: light — click to follow the system"),
            };
            if gfx::icon_button(ui, icon, true, tip).clicked() {
                app.theme = app.theme.cycle();
            }
            let gear = gfx::icon_button(ui, Icon::Settings, true, "View options");
            if gear.clicked() {
                app.view_menu = Some(Pos2::new(
                    gear.rect.right() - POPOVER_W - 12.0,
                    gear.rect.bottom() + 6.0,
                ));
            }
            ui.add_space(4.0);
            let (irect, _) = ui.allocate_exact_size(Vec2::new(16.0, 26.0), Sense::hover());
            gfx::icon(
                ui.painter(),
                Icon::Search,
                irect.center(),
                14.0,
                pal.text_faint,
            );
            let resp = ui.add(
                egui::TextEdit::singleline(&mut app.search_query)
                    .desired_width(232.0)
                    .hint_text(if mac {
                        "Search  ⌘F"
                    } else {
                        "Search  Ctrl+F"
                    })
                    .margin(Vec2::new(8.0, 5.0))
                    .font(egui::TextStyle::Body),
            );
            app.search_box = Some(resp.id);
            app.search_rect = Some(resp.rect);
            super::hit("search", resp.rect);
            // Enter in the field opens the top match
            if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(top) = app.search_results.first().map(|h| h.node) {
                    top_hit = Some(top);
                }
            }
            if app.focus_search {
                app.focus_search = false;
                ui.memory_mut(|m| m.request_focus(resp.id));
                resp.request_focus();
            }
            if resp.has_focus() {
                ui.painter().rect_stroke(
                    resp.rect.expand(1.0),
                    7.0,
                    Stroke::new(1.5_f32, pal.link),
                );
            }
        });
    });

    match go {
        Some(Nav::Back) => app.go_back(),
        Some(Nav::Forward) => app.go_forward(),
        Some(Nav::Up) => app.zoom_out(),
        Some(Nav::Overview) => app.navigate_to(None),
        Some(Nav::To(n)) => app.navigate_to(Some(n)),
        None => {}
    }
    if let Some(n) = top_hit {
        app.search_query.clear();
        focus_id = app.search_box;
        app.jump_to(n);
    }
    if let Some(id) = focus_id {
        app.surrender_focus(id);
    }
}

/// Path segments, left to right; middle segments collapse to "…" when they
/// do not fit. Returns the node of a clicked segment.
fn draw_crumbs(
    ui: &mut egui::Ui,
    crumbs: &[(u32, String)],
    max_w: f32,
    pal: &theme::Palette,
) -> Option<u32> {
    if max_w < 40.0 || crumbs.is_empty() {
        return None;
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::new(max_w, 26.0), Sense::hover());
    let ctx = ui.ctx().clone();
    let painter = ui.painter_at(rect);
    let last = crumbs.len() - 1;
    const SEP: f32 = 15.0;
    const PAD: f32 = 7.0;
    const ELL: f32 = 14.0;

    // full-width galleys, one per segment
    let galleys: Vec<std::sync::Arc<egui::Galley>> = crumbs
        .iter()
        .enumerate()
        .map(|(k, (_, name))| {
            let family = if k == last {
                semibold()
            } else {
                egui::FontFamily::Proportional
            };
            ctx.fonts(|f| {
                f.layout_job(egui::text::LayoutJob::simple_singleline(
                    name.clone(),
                    egui::FontId::new(12.5, family),
                    pal.text,
                ))
            })
        })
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
        rect: egui::Rect,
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
            let r = egui::Rect::from_min_max(
                Pos2::new(x, rect.top()),
                Pos2::new(x + ELL, rect.bottom()),
            );
            segs.push(Seg {
                rect: r,
                kind: SegKind::Gap(k),
            });
            x = r.right() + SEP;
        }
        let w = width(k).min(rect.right() - x);
        let r = egui::Rect::from_min_size(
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
    let mut hovered: Vec<egui::Rect> = Vec::new();
    let mut clicked: Option<u32> = None;
    for (n, seg) in segs.iter().enumerate() {
        let resp = ui.interact(seg.rect, egui::Id::new(("crumb", n)), Sense::click());
        if resp.hovered() {
            hovered.push(seg.rect);
        }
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
        painter.rect_filled(*r, 6.0, pal.card_hover);
    }

    // paint pass
    for (n, seg) in segs.iter().enumerate() {
        match seg.kind {
            SegKind::Gap(_) => {
                painter.text(
                    seg.rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "…",
                    egui::FontId::proportional(12.5),
                    pal.text_faint,
                );
            }
            SegKind::Crumb(k) => {
                let g = &galleys[k];
                let avail = seg.rect.width() - PAD;
                let color = if k == last { pal.text } else { pal.text_weak };
                let pos = Pos2::new(
                    seg.rect.left() + PAD,
                    seg.rect.center().y - g.size().y / 2.0,
                );
                if g.size().x <= avail {
                    painter.galley(pos, g.clone(), color);
                } else {
                    // the current segment is too long even on its own: ellipsize
                    let chars: Vec<char> = crumbs[k].1.chars().collect();
                    let mut lo = 1usize;
                    let mut hi = chars.len();
                    while hi - lo > 1 {
                        let mid = (lo + hi) / 2;
                        let mut s: String = chars[..mid].iter().collect();
                        s.push('\u{2026}');
                        let gg = ctx.fonts(|f| {
                            f.layout_job(egui::text::LayoutJob::simple_singleline(
                                s,
                                egui::FontId::new(12.5, semibold()),
                                color,
                            ))
                        });
                        if gg.size().x <= avail {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    let mut s: String = chars[..lo].iter().collect();
                    s.push('\u{2026}');
                    let gg = ctx.fonts(|f| {
                        f.layout_job(egui::text::LayoutJob::simple_singleline(
                            s,
                            egui::FontId::new(12.5, semibold()),
                            color,
                        ))
                    });
                    painter.galley(pos, gg, color);
                }
                if n + 1 < segs.len() {
                    let c = Pos2::new(seg.rect.right() + SEP / 2.0, seg.rect.center().y);
                    painter.add(egui::Shape::line(
                        vec![
                            Pos2::new(c.x - 2.0, c.y - 4.0),
                            Pos2::new(c.x + 2.0, c.y),
                            Pos2::new(c.x - 2.0, c.y + 4.0),
                        ],
                        Stroke::new(1.4_f32, pal.text_faint),
                    ));
                }
            }
        }
    }
    clicked
}

// ---------------------------------------------------------------------------
// View options popover

fn options_popover(ctx: &egui::Context, app: &mut App, pos: Pos2, pal: &theme::Palette) {
    // a click anywhere else closes it; that click is swallowed by the shield
    if super::dialogs::dismiss_shield(ctx, "view-options-shield") {
        app.view_menu = None;
        return;
    }
    let screen = ctx.screen_rect();
    let pos = Pos2::new(
        pos.x.clamp(
            screen.left() + 8.0,
            (screen.right() - POPOVER_W - 32.0).max(screen.left() + 8.0),
        ),
        pos.y,
    );
    egui::Area::new(egui::Id::new("view-options"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(pal.panel)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .rounding(10.0)
                .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                .show(ui, |ui| options_ui(ui, app))
        });
}

fn options_ui(ui: &mut egui::Ui, app: &mut App) {
    let pal = *palette_for(ui.visuals().dark_mode);
    ui.set_width(POPOVER_W);
    fn head(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
        ui.add_space(7.0);
        ui.label(
            egui::RichText::new(text)
                .family(semibold())
                .size(10.5)
                .color(color),
        );
    }
    head(ui, "MAP", pal.text_faint);
    ui.checkbox(&mut app.show_files, "Show files")
        .on_hover_text("Uncheck to lay out folders only");
    ui.checkbox(&mut app.show_free, "Show free space")
        .on_hover_text("The volume's unused space as a hatched block next to a whole-disk scan");

    head(ui, "MERGE ITEMS SMALLER THAN", pal.text_faint);
    ui.horizontal(|ui| {
        let px = &mut app.tiny_px;
        ui.selectable_value(px, 0.0, "Never");
        for v in [4.0_f32, 8.0, 16.0, 32.0] {
            ui.selectable_value(px, v, format!("{v} px"));
        }
    })
    .response
    .on_hover_text("Items that would get less than this many pixels on a side are drawn as one dotted block, so the readable names stand out");

    head(ui, "THEME", pal.text_faint);
    ui.horizontal(|ui| {
        let theme = &mut app.theme;
        ui.selectable_value(theme, ThemeMode::System, "System");
        ui.selectable_value(theme, ThemeMode::Dark, "Dark");
        ui.selectable_value(theme, ThemeMode::Light, "Light");
    });

    ui.add_space(8.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new(
                "Options apply at once and are never saved — snout leaves nothing behind.",
            )
            .small()
            .color(pal.text_faint),
        )
        .wrap(),
    );
}
