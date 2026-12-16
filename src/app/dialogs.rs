//! Overlays: the trash / open confirmation dialogs, the right-click menu, and
//! the "Contents" list browser.

use eframe::egui;
use egui::{Color32, Pos2, RichText, Sense, Stroke, Vec2};

use crate::fmtutil::{human_count, human_size};
use crate::gfx::{self, Icon};
use crate::kind::Kind;
use crate::theme::{palette_for, semibold, Palette};
use crate::util::shorten;

use super::layout;
use super::{App, ListSort, ListState, Matcher, MenuState};

pub fn show(ctx: &egui::Context, app: &mut App) {
    let pal = *palette_for(ctx.style().visuals.dark_mode);
    trash_dialog(ctx, app, &pal);
    open_dialog(ctx, app, &pal);
    context_menu(ctx, app, &pal);
    list_window(ctx, app, &pal);
}

/// Invisible full-screen layer above the normal UI. Returns true for the
/// click that dismisses a popup; that click goes no further.
pub fn dismiss_shield(ctx: &egui::Context, id: &'static str) -> bool {
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let r = ui.allocate_rect(screen, Sense::click());
            r.clicked() || r.secondary_clicked()
        })
        .inner
}

/// Centered dialog card over a dimmed, click-proof screen.
fn modal(ctx: &egui::Context, id: &'static str, pal: &Palette, body: impl FnOnce(&mut egui::Ui)) {
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal-shield"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.allocate_rect(screen, Sense::click());
            ui.painter().rect_filled(
                screen,
                0.0,
                Color32::from_black_alpha(if pal.dark { 110 } else { 60 }),
            );
        });
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Middle)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(pal.panel)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .rounding(12.0)
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 18.0),
                    blur: 40.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(120),
                })
                .inner_margin(egui::Margin::same(20.0))
                .show(ui, body);
        });
}

fn kind_of(n: &crate::scan::Node) -> Kind {
    if n.is_dir {
        crate::kind::package_kind(&n.name).unwrap_or(Kind::Other)
    } else {
        crate::kind::kind_of(&n.name)
    }
}

fn headline(
    ui: &mut egui::Ui,
    pal: &Palette,
    icon: Icon,
    tint: Color32,
    title: String,
    blurb: String,
) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        ui.painter()
            .circle_filled(r.center(), 18.0, tint.linear_multiply(0.16));
        gfx::icon(ui.painter(), icon, r.center(), 18.0, tint);
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.add(egui::Label::new(
                RichText::new(title)
                    .family(semibold())
                    .size(15.0)
                    .color(pal.text),
            ));
            ui.add(egui::Label::new(RichText::new(blurb).size(11.5).color(pal.text_weak)).wrap());
        });
    });
}

fn subject(ui: &mut egui::Ui, pal: &Palette, n: &crate::scan::Node, path: &str) {
    egui::Frame::none()
        .fill(pal.field)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(
                RichText::new(&n.name)
                    .family(semibold())
                    .size(13.0)
                    .color(pal.text),
            ));
            ui.add(
                egui::Label::new(
                    RichText::new(shorten(path, 96))
                        .monospace()
                        .size(10.5)
                        .color(pal.text_faint),
                )
                .truncate(),
            )
            .on_hover_text(path);
            let detail = if n.is_dir {
                format!(
                    "{} · {} files, {} folders inside",
                    human_size(n.size),
                    human_count(n.files),
                    human_count(n.dirs)
                )
            } else {
                format!("{} · {}", human_size(n.size), kind_of(n).label())
            };
            ui.add(egui::Label::new(
                RichText::new(detail).size(11.5).color(pal.text_weak),
            ));
        });
}

// ---------------------------------------------------------------------------
// Confirmation dialogs

fn trash_dialog(ctx: &egui::Context, app: &mut App, pal: &Palette) {
    let Some(node) = app.confirm_trash else {
        return;
    };
    if node as usize >= app.arena.nodes.len() || app.arena.nodes[node as usize].dead {
        app.confirm_trash = None;
        return;
    }
    let n = app.arena.nodes[node as usize].clone();
    let path = app.node_path(node);
    let mut answer: Option<bool> = None;
    modal(ctx, "modal-trash", pal, |ui| {
        ui.set_width(410.0);
        headline(
            ui,
            pal,
            Icon::Trash,
            pal.danger,
            if n.is_dir {
                "Move this folder to the Trash?".into()
            } else {
                "Move this file to the Trash?".into()
            },
            "You can put it back from the Trash. The space is freed once the Trash is emptied."
                .into(),
        );
        ui.add_space(14.0);
        subject(ui, pal, &n, &path);
        ui.add_space(18.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let yes = gfx::danger_button(ui, "Move to Trash");
            super::hit("trash-confirm", yes.rect);
            if yes.clicked() {
                answer = Some(true);
            }
            ui.add_space(4.0);
            let no = ui.button("Cancel");
            super::hit("trash-cancel", no.rect);
            if no.clicked() {
                answer = Some(false);
            }
        });
    });
    if let Some(yes) = answer {
        app.confirm_trash = None;
        if yes {
            app.trash_confirmed(node);
        }
    }
}

fn open_dialog(ctx: &egui::Context, app: &mut App, pal: &Palette) {
    let Some(node) = app.confirm_open else {
        return;
    };
    if node as usize >= app.arena.nodes.len() || app.arena.nodes[node as usize].dead {
        app.confirm_open = None;
        return;
    }
    let n = app.arena.nodes[node as usize].clone();
    let path = app.node_path(node);
    let mut answer: Option<bool> = None;
    let blurb = match crate::kind::extension(&n.name) {
        Some(ext) => format!("It opens in the app that handles .{ext} files."),
        None => "It opens in the app that handles this kind of file.".into(),
    };
    modal(ctx, "modal-open", pal, |ui| {
        ui.set_width(410.0);
        headline(
            ui,
            pal,
            Icon::Eye,
            pal.link,
            "Open this file?".into(),
            blurb,
        );
        ui.add_space(14.0);
        subject(ui, pal, &n, &path);
        ui.add_space(18.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let yes = gfx::primary_button(ui, "Open");
            super::hit("open-confirm", yes.rect);
            if yes.clicked() {
                answer = Some(true);
            }
            ui.add_space(4.0);
            let no = ui.button("Cancel");
            super::hit("open-cancel", no.rect);
            if no.clicked() {
                answer = Some(false);
            }
        });
    });
    if let Some(yes) = answer {
        app.confirm_open = None;
        if yes {
            crate::util::dlog(format_args!("[ui] opening file '{}'", shorten(&n.name, 48)));
            app.open_path(&path);
        }
    }
}

// ---------------------------------------------------------------------------
// Context menu

#[derive(Clone, Copy)]
enum Pick {
    Zoom,
    List,
    Open,
    Reveal,
    Copy,
    Trash,
}

fn menu_item(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &'static str,
    danger: bool,
    pal: &Palette,
) -> bool {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
    super::hit(label, rect);
    let hovered = ui.rect_contains_pointer(rect);
    if hovered {
        let bg = if danger {
            pal.danger.linear_multiply(0.18)
        } else {
            pal.card_hover
        };
        ui.painter().rect_filled(rect, 6.0, bg);
    }
    let color = if danger { pal.danger } else { pal.text };
    let cy = rect.center().y;
    gfx::icon(
        ui.painter(),
        icon,
        Pos2::new(rect.left() + 14.0, cy),
        15.0,
        color,
    );
    let g = gfx::text_galley(
        ui.ctx(),
        label,
        &egui::FontId::new(12.5, egui::FontFamily::Proportional),
        color,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 32.0, cy - g.size().y / 2.0),
        g,
        color,
    );
    resp.clicked()
}

fn context_menu(ctx: &egui::Context, app: &mut App, pal: &Palette) {
    let Some(menu) = app.menu.clone() else {
        return;
    };
    if dismiss_shield(ctx, "menu-shield") {
        app.menu = None;
        return;
    }
    let node = menu.node;
    if node as usize >= app.arena.nodes.len() || app.arena.nodes[node as usize].dead {
        app.menu = None;
        return;
    }
    let n = app.arena.nodes[node as usize].clone();
    let path = app.node_path(node);
    let mut pick: Option<Pick> = None;
    egui::Area::new(egui::Id::new("context-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(menu.pos)
        .constrain(true)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(pal.panel)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .rounding(9.0)
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 8.0),
                    blur: 20.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(130),
                })
                .inner_margin(egui::Margin::symmetric(6.0, 6.0))
                .show(ui, |ui| {
                    ui.set_min_width(238.0);
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(
                        RichText::new(shorten(&n.name, 44))
                            .family(semibold())
                            .size(12.5)
                            .color(pal.text),
                    ));
                    ui.add(
                        egui::Label::new(
                            RichText::new(shorten(&path, 72))
                                .monospace()
                                .size(10.5)
                                .color(pal.text_faint),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&path);
                    let sub = if n.is_dir {
                        format!(
                            "{} · {} files, {} folders",
                            human_size(n.size),
                            human_count(n.files),
                            human_count(n.dirs)
                        )
                    } else {
                        format!("{} · {}", human_size(n.size), kind_of(&n).label())
                    };
                    ui.add(egui::Label::new(
                        RichText::new(sub).size(11.0).color(pal.text_weak),
                    ));
                    ui.add_space(4.0);
                    ui.separator();
                    if n.is_dir && n.first_child.is_some() {
                        if menu_item(ui, Icon::Folder, "Zoom in", false, pal) {
                            pick = Some(Pick::Zoom);
                        }
                        if menu_item(ui, Icon::List, "List contents…", false, pal) {
                            pick = Some(Pick::List);
                        }
                    }
                    if !n.is_dir && menu_item(ui, Icon::Eye, "Open", false, pal) {
                        pick = Some(Pick::Open);
                    }
                    let reveal = if cfg!(target_os = "macos") {
                        "Reveal in Finder"
                    } else {
                        "Show in file manager"
                    };
                    if menu_item(ui, Icon::Locate, reveal, false, pal) {
                        pick = Some(Pick::Reveal);
                    }
                    if menu_item(ui, Icon::Copy, "Copy path", false, pal) {
                        pick = Some(Pick::Copy);
                    }
                    ui.separator();
                    if menu_item(ui, Icon::Trash, "Move to Trash…", true, pal) {
                        pick = Some(Pick::Trash);
                    }
                    ui.add_space(2.0);
                });
        });
    let Some(p) = pick else {
        return;
    };
    app.menu = None;
    match p {
        Pick::Zoom => app.navigate_to(Some(node)),
        Pick::List => {
            app.list_view = Some(ListState {
                node,
                nav: Vec::new(),
                filter: String::new(),
                sort: ListSort::SizeDesc,
            });
        }
        Pick::Open => {
            crate::util::dlog(format_args!("[ui] opening file '{}'", shorten(&n.name, 48)));
            app.open_path(&path);
        }
        Pick::Reveal => app.reveal_path(&path, n.is_dir),
        Pick::Copy => {
            ctx.output_mut(|o| o.copied_text = path.clone());
            app.set_status("Path copied to the clipboard");
        }
        Pick::Trash => app.confirm_trash = Some(node),
    }
}

// ---------------------------------------------------------------------------
// "Contents" list browser

/// A clickable column header. Returns true when it was clicked.
fn list_header(
    ui: &mut egui::Ui,
    row: egui::Rect,
    x: f32,
    label: &str,
    active: bool,
    pal: &Palette,
) -> bool {
    let color = if active { pal.text } else { pal.text_faint };
    let g = gfx::text_galley(
        ui.ctx(),
        label,
        &egui::FontId::new(11.0, egui::FontFamily::Proportional),
        color,
    );
    let r = egui::Rect::from_min_size(
        Pos2::new(x - 8.0, row.min.y),
        Vec2::new(g.size().x + 16.0, row.height()),
    );
    if ui.rect_contains_pointer(r) {
        ui.painter().rect_filled(r, 4.0, pal.card_hover);
    }
    ui.painter()
        .galley(Pos2::new(x, row.center().y - g.size().y / 2.0), g, color);
    ui.interact(r, egui::Id::new(("list-sort", label)), Sense::click())
        .clicked()
}

const ROW_H: f32 = 24.0;
const COL_SIZE: f32 = 92.0;
const COL_PCT: f32 = 54.0;

fn list_window(ctx: &egui::Context, app: &mut App, pal: &Palette) {
    let Some(node) = app.list_view.as_ref().map(|l| l.node) else {
        return;
    };
    if node as usize >= app.arena.nodes.len() || app.arena.nodes[node as usize].dead {
        app.list_view = None;
        return;
    }
    let n = app.arena.nodes[node as usize].clone();
    let path = app.node_path(node);
    let (mut filter, mut sort, nav_len) = {
        let l = app.list_view.as_ref().expect("checked above");
        (l.filter.clone(), l.sort, l.nav.len())
    };
    let kids = layout::sorted_children(&app.arena, node, &mut app.cache);
    let matcher = if filter.trim().is_empty() {
        None
    } else {
        Some(Matcher::new(&filter))
    };
    let mut rows: Vec<u32> = kids
        .into_iter()
        .filter(|&k| {
            matcher
                .as_ref()
                .is_none_or(|m| m.is_match(&app.arena.nodes[k as usize].name))
        })
        .collect();
    match sort {
        ListSort::SizeDesc => {} // already largest first
        ListSort::SizeAsc => rows.reverse(),
        ListSort::Name => rows.sort_unstable_by(|&a, &b| {
            let (x, y) = (
                &app.arena.nodes[a as usize].name,
                &app.arena.nodes[b as usize].name,
            );
            x.to_lowercase()
                .cmp(&y.to_lowercase())
                .then_with(|| x.cmp(y))
        }),
    }

    let mut open = true;
    let mut go: Option<u32> = None;
    let mut back = false;
    let mut locate = false;
    let mut clicked: Option<u32> = None;
    let mut menu: Option<MenuState> = None;
    let total = n.size.max(1);
    let name_font = egui::FontId::new(12.0, egui::FontFamily::Proportional);
    let bold_font = egui::FontId::new(12.0, semibold());
    let mono_font = egui::FontId::new(11.5, egui::FontFamily::Monospace);

    egui::Window::new(
        RichText::new(format!("Contents of {}", shorten(&n.name, 36)))
            .family(semibold())
            .size(13.5),
    )
    .id(egui::Id::new("contents-window"))
    .open(&mut open)
    .default_size([760.0, 560.0])
    .anchor(egui::Align2::RIGHT_CENTER, [-14.0, 0.0])
    .frame(
        egui::Frame::window(&ctx.style())
            .fill(pal.panel)
            .stroke(Stroke::new(1.0_f32, pal.border_strong))
            .rounding(10.0)
            .inner_margin(egui::Margin::same(12.0)),
    )
    .show(ctx, |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(shorten(&path, 110))
                    .size(11.0)
                    .color(pal.text_faint),
            )
            .truncate(),
        )
        .on_hover_text(&path);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(human_size(n.size))
                    .family(semibold())
                    .size(13.0)
                    .color(pal.text),
            );
            ui.label(
                RichText::new(format!("· {} items", human_count(n.files + n.dirs)))
                    .size(12.0)
                    .color(pal.text_weak),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut filter)
                        .hint_text("Filter by name")
                        .desired_width(170.0)
                        .margin(Vec2::new(8.0, 4.0)),
                );
                ui.add_space(6.0);
                if ui.button("Locate in map").clicked() {
                    locate = true;
                }
                if ui
                    .add_enabled(nav_len > 0, egui::Button::new("Back"))
                    .clicked()
                {
                    back = true;
                }
            });
        });
        ui.add_space(4.0);
        ui.separator();

        // column headers (click to sort)
        let w = ui.available_width();
        let (hrect, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
        let arrow = match sort {
            ListSort::SizeDesc => " ▾",
            ListSort::SizeAsc => " ▴",
            ListSort::Name => "",
        };
        let name_lbl = if sort == ListSort::Name {
            "Name ▾".to_owned()
        } else {
            "Name".to_owned()
        };
        let size_lbl = format!("Size{arrow}");
        let by_name = list_header(
            ui,
            hrect,
            hrect.left() + 34.0,
            &name_lbl,
            sort == ListSort::Name,
            pal,
        );
        let by_size = list_header(
            ui,
            hrect,
            hrect.right() - COL_PCT - COL_SIZE + 4.0,
            &size_lbl,
            sort != ListSort::Name,
            pal,
        );
        list_header(ui, hrect, hrect.right() - COL_PCT + 8.0, "%", false, pal);
        if by_name {
            sort = ListSort::Name;
        } else if by_size {
            sort = if sort == ListSort::SizeDesc {
                ListSort::SizeAsc
            } else {
                ListSort::SizeDesc
            };
        }
        ui.separator();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, ROW_H, rows.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for &k in &rows[range] {
                    let kn = &app.arena.nodes[k as usize];
                    let (k_size, k_is_dir) = (kn.size, kn.is_dir);
                    let kind = kind_of(kn);
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), ROW_H),
                        Sense::click(),
                    );
                    super::hit("list-row", rect);
                    if ui.rect_contains_pointer(rect) {
                        ui.painter().rect_filled(rect, 5.0, pal.card_hover);
                    }
                    let cy = rect.center().y;
                    ui.painter().circle_filled(
                        Pos2::new(rect.left() + 12.0, cy),
                        3.5,
                        pal.kind_color(kind),
                    );
                    let size_g =
                        gfx::text_galley(ui.ctx(), &human_size(k_size), &mono_font, pal.text);
                    let name_w = rect.width() - 40.0 - COL_SIZE - COL_PCT;
                    let label = if k_is_dir {
                        format!("{}/", kn.name)
                    } else {
                        kn.name.clone()
                    };
                    if let Some(g) = gfx::fit_text(
                        ui.ctx(),
                        &label,
                        if k_is_dir {
                            bold_font.clone()
                        } else {
                            name_font.clone()
                        },
                        pal.text,
                        name_w,
                    ) {
                        ui.painter().galley(
                            Pos2::new(rect.left() + 24.0, cy - g.size().y / 2.0),
                            g,
                            pal.text,
                        );
                    }
                    ui.painter().galley(
                        Pos2::new(
                            rect.right() - COL_PCT - 10.0 - size_g.size().x,
                            cy - size_g.size().y / 2.0,
                        ),
                        size_g,
                        pal.text,
                    );
                    let pct_g = gfx::text_galley(
                        ui.ctx(),
                        &format!("{:.1}%", k_size as f64 / total as f64 * 100.0),
                        &mono_font,
                        pal.text_faint,
                    );
                    ui.painter().galley(
                        Pos2::new(
                            rect.right() - 8.0 - pct_g.size().x,
                            cy - pct_g.size().y / 2.0,
                        ),
                        pct_g,
                        pal.text_faint,
                    );
                    // share of the folder, as a thin bar under the row
                    let bar_w = (rect.width() - 16.0) * (k_size as f64 / total as f64) as f32;
                    if bar_w > 1.0 {
                        let bar = egui::Rect::from_min_size(
                            Pos2::new(rect.left() + 8.0, rect.bottom() - 2.0),
                            Vec2::new(bar_w.min(rect.width() - 16.0), 1.5),
                        );
                        ui.painter().rect_filled(
                            bar,
                            0.0,
                            pal.kind_color(kind).linear_multiply(0.5),
                        );
                    }
                    let full = app.node_path(k);
                    let resp = resp.on_hover_text(full);
                    if resp.clicked() {
                        clicked = Some(k);
                    }
                    if resp.secondary_clicked() {
                        menu = Some(MenuState {
                            node: k,
                            pos: resp.hover_pos().unwrap_or(rect.center()),
                        });
                    }
                }
            });
    });

    if !open {
        app.list_view = None;
        return;
    }
    if let Some(k) = clicked {
        app.list_row_clicked(k);
    }
    if let Some(l) = app.list_view.as_mut() {
        l.filter = filter;
        l.sort = sort;
        if back {
            go = l.nav.pop();
        }
        if let Some(g) = go {
            l.node = g;
            l.filter.clear();
        }
    }
    if locate {
        app.list_view = None;
        app.jump_to(node);
    }
    if let Some(m) = menu {
        app.menu = Some(m);
    }
}

impl App {
    /// A row of the Contents window was clicked: the map enters that folder
    /// (or the file's folder) and the list drills into it.
    pub fn list_row_clicked(&mut self, k: u32) {
        let kn = &self.arena.nodes[k as usize];
        let (is_dir, parent, has_children) = (kn.is_dir, kn.parent, kn.first_child.is_some());
        self.navigate_to(if is_dir { Some(k) } else { parent });
        self.focus_node = Some(k);
        self.focus_at = std::time::Instant::now();
        self.dirty = true;
        if is_dir && has_children {
            if let Some(l) = self.list_view.as_mut() {
                let from = l.node;
                l.nav.push(from);
                l.node = k;
                l.filter.clear();
            }
        }
    }
}
