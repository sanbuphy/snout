//! Overlays: the trash / open confirmation dialogs, the right-click menu, and
//! the "Contents" list browser — each in the shape the system gives it.

use std::sync::Arc;

use eframe::egui;
use egui::{Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

use crate::fmtutil::{human_count, human_size};
use crate::gfx::{self, Button, Icon};
use crate::kind::Kind;
use crate::theme::{self, metrics, num, palette_for, semibold, Palette};
use crate::util::shorten;

use super::{App, ListSort, ListState, MenuState};

pub fn show(ctx: &egui::Context, app: &mut App) {
    let pal = palette_for(ctx.style().visuals.dark_mode);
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

/// A dialog over a dimmed, click-proof window, laid out as an alert is: what
/// it is about at the top, the buttons at the bottom right.
fn modal(ctx: &egui::Context, id: &'static str, pal: &Palette, body: impl FnOnce(&mut egui::Ui)) {
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal-shield"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.allocate_rect(screen, Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, theme::black(if pal.dark { 96 } else { 44 }));
        });
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Middle)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_width(420.0);
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
            egui::Frame::popup(ui.style())
                .fill(pal.panel)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .rounding(16.0)
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 16.0),
                    blur: 44.0,
                    spread: 0.0,
                    color: theme::black(if pal.dark { 150 } else { 70 }),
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

/// The symbol of the dialog on a tinted disc, its title and what it has to say.
fn headline(ui: &mut egui::Ui, pal: &Palette, icon: Icon, tint: Color32, title: &str, blurb: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);
        let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
        let p = ui.painter_at(r);
        p.circle_filled(r.center(), 22.0, tint.linear_multiply(0.18));
        gfx::icon(&p, icon, r.center(), 22.0, tint);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(title)
                        .family(semibold())
                        .size(theme::size::TITLE3)
                        .color(pal.text),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(blurb)
                        .size(theme::size::BODY)
                        .color(pal.text_weak),
                )
                .wrap(),
            );
        });
    });
}

/// What a dialog is about: the name, where it is, what is in it.
fn subject(ui: &mut egui::Ui, pal: &Palette, n: &crate::scan::Node, path: &str) {
    egui::Frame::none()
        .fill(pal.field)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(metrics::CORNER)
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&n.name)
                        .family(semibold())
                        .size(theme::size::BODY)
                        .color(pal.text),
                )
                .truncate(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(shorten(path, 96))
                        .size(theme::size::SMALL)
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
                    human_count(u64::from(n.dirs))
                )
            } else {
                format!("{} · {}", human_size(n.size), kind_of(n).label())
            };
            ui.add(egui::Label::new(
                egui::RichText::new(detail)
                    .size(theme::size::SMALL)
                    .family(num())
                    .color(pal.text_weak),
            ));
        });
}

/// The two buttons of a dialog, at the bottom right, as wide as the wider one.
/// Returns (the way forward, Cancel).
///
/// `default_yes` says which of them is the dialog's default, and so wears the
/// accent — as an alert's default button does, for as long as the keyboard
/// is not on the other one. `on` is where the keyboard is; that button gets
/// the system's focus ring.
fn buttons(
    ui: &mut egui::Ui,
    yes: &str,
    no: &str,
    kind: Button,
    default_yes: bool,
    on: Option<bool>,
    pal: &Palette,
) -> (egui::Response, egui::Response) {
    let font = FontId::new(theme::size::BODY, egui::FontFamily::Proportional);
    let width = [yes, no]
        .iter()
        .map(|t| {
            ui.painter()
                .layout_no_wrap((*t).to_owned(), font.clone(), Color32::PLACEHOLDER)
                .size()
                .x
                + 20.0
        })
        .fold(0.0_f32, f32::max)
        .max(80.0);
    // the default gives the accent up while the keyboard is on the other one
    let elsewhere = on == Some(!default_yes);
    let (yes, no) = ui
        .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            (
                gfx::push_button_min(ui, yes, button_look(default_yes, kind, elsewhere), width),
                gfx::push_button_min(
                    ui,
                    no,
                    button_look(!default_yes, Button::Regular, elsewhere),
                    width,
                ),
            )
        })
        .inner;
    // the system's focus ring: outside the button, a little off its border
    if let Some(r) = match on {
        Some(true) => Some(yes.rect),
        Some(false) => Some(no.rect),
        None => None,
    } {
        ui.painter().rect_stroke(
            r.expand(3.0),
            metrics::CORNER + 3.0,
            Stroke::new(3.0_f32, pal.focus_ring),
        );
    }
    (yes, no)
}

/// How one of a dialog's buttons is drawn. The dialog's default wears the
/// accent, as an alert's default button does — unless the keyboard is on the
/// other button, when each wears its own look.
fn button_look(is_default: bool, own: Button, keyboard_elsewhere: bool) -> Button {
    if is_default && !keyboard_elsewhere {
        Button::Accent
    } else {
        own
    }
}

// ---------------------------------------------------------------------------
// Confirmation dialogs

fn trash_dialog(ctx: &egui::Context, app: &mut App, pal: &Palette) {
    let Some(node) = app.confirm_trash else {
        return;
    };
    if node as usize >= app.arena.nodes.len() || app.arena.nodes[node as usize].dead {
        app.confirm_trash = None;
        app.answer = None;
        return;
    }
    let n = app.arena.nodes[node as usize].clone();
    let path = app.node_path(node);
    let mut answer: Option<bool> = None;
    let blurb = if app.is_demo(node) {
        "It is a file of the demo disk, made up in memory: it only leaves the map. Nothing on this Mac is moved."
    } else {
        "You can put it back from the Trash. The space is freed once the Trash is emptied."
    };
    modal(ctx, "modal-trash", pal, |ui| {
        headline(
            ui,
            pal,
            Icon::Trash,
            pal.danger,
            if n.is_dir {
                "Move this folder to the Trash?"
            } else {
                "Move this file to the Trash?"
            },
            blurb,
        );
        ui.add_space(16.0);
        subject(ui, pal, &n, &path);
        ui.add_space(20.0);
        // Cancel is the default here, as in an alert whose other button cannot
        // be undone
        let (yes, no) = buttons(
            ui,
            "Move to Trash",
            "Cancel",
            Button::Destructive,
            false,
            app.answer,
            pal,
        );
        super::hit("trash-confirm", yes.rect);
        super::hit("trash-cancel", no.rect);
        if yes.clicked() {
            answer = Some(true);
        }
        if no.clicked() {
            answer = Some(false);
        }
    });
    if let Some(yes) = answer {
        app.answer_dialog(yes);
    }
}

fn open_dialog(ctx: &egui::Context, app: &mut App, pal: &Palette) {
    let Some(node) = app.confirm_open else {
        return;
    };
    if node as usize >= app.arena.nodes.len() || app.arena.nodes[node as usize].dead {
        app.confirm_open = None;
        app.answer = None;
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
        headline(ui, pal, Icon::Eye, pal.link, "Open this file?", &blurb);
        ui.add_space(16.0);
        subject(ui, pal, &n, &path);
        ui.add_space(20.0);
        let (yes, no) = buttons(ui, "Open", "Cancel", Button::Regular, true, app.answer, pal);
        super::hit("open-confirm", yes.rect);
        super::hit("open-cancel", no.rect);
        if yes.clicked() {
            answer = Some(true);
        }
        if no.clicked() {
            answer = Some(false);
        }
    });
    if let Some(yes) = answer {
        app.answer_dialog(yes);
    }
}

// ---------------------------------------------------------------------------
// Context menu

#[derive(Clone, Copy)]
enum Pick {
    Zoom,
    List,
    Look,
    Open,
    Reveal,
    CopyFile,
    Copy,
    Trash,
}

/// One item of a menu: a symbol, its title, and — where a key does the same —
/// that key at the right edge, as the system's menus write it. In the accent
/// colour, on the accent colour, while it is the one under the pointer. One
/// that cannot be done (`enabled`) is faint, and does nothing.
fn menu_item(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &'static str,
    key: &str,
    danger: bool,
    enabled: bool,
    pal: &Palette,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), metrics::ROW),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    super::hit(label, rect);
    let hovered = enabled && gfx::hovered(&resp);
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        let fg = if hovered {
            p.rect_filled(rect, 6.0, pal.accent);
            pal.on_accent
        } else if !enabled {
            pal.text_faint
        } else if danger {
            pal.danger
        } else {
            pal.text
        };
        gfx::icon(
            &p,
            icon,
            Pos2::new(rect.left() + 16.0, rect.center().y),
            15.0,
            fg,
        );
        let g = gfx::text_galley(
            ui.ctx(),
            label,
            &FontId::new(theme::size::BODY, egui::FontFamily::Proportional),
            fg,
        );
        p.galley(
            Pos2::new(rect.left() + 38.0, rect.center().y - g.size().y / 2.0),
            g,
            fg,
        );
        if !key.is_empty() {
            let key_fg = if hovered {
                pal.on_accent
            } else if !enabled {
                pal.text_faint
            } else {
                pal.text_weak
            };
            let k = gfx::text_galley(
                ui.ctx(),
                key,
                &FontId::new(theme::size::SMALL, egui::FontFamily::Proportional),
                key_fg,
            );
            p.galley(
                Pos2::new(
                    rect.right() - 12.0 - k.size().x,
                    rect.center().y - k.size().y / 2.0,
                ),
                k,
                key_fg,
            );
        }
    }
    enabled
        && resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
}

/// The hairline between two groups of menu items.
fn menu_separator(ui: &mut egui::Ui) {
    let pal = palette_for(ui.visuals().dark_mode);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 11.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let y = (rect.top() + 5.5).round();
        ui.painter()
            .hline(rect.x_range(), y, Stroke::new(1.0_f32, pal.border));
    }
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
            gfx::popup_frame(ui, 5.0).show(ui, |ui| {
                ui.set_min_width(248.0);
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                ui.add_space(5.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(shorten(&n.name, 44))
                            .family(semibold())
                            .size(theme::size::BODY)
                            .color(pal.text),
                    )
                    .truncate(),
                );
                ui.add_space(1.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(shorten(&path, 72))
                            .size(theme::size::SMALL)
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
                        human_count(u64::from(n.dirs))
                    )
                } else {
                    format!("{} · {}", human_size(n.size), kind_of(&n).label())
                };
                ui.add(egui::Label::new(
                    egui::RichText::new(sub)
                        .size(theme::size::SMALL)
                        .family(num())
                        .color(pal.text_weak),
                ));
                ui.add_space(1.0);
                menu_separator(ui);
                // a file of the demo disk is in no folder of this Mac: there
                // is nothing to open, nothing to show in the file manager
                let real = !app.is_demo(node);
                // the keys that do the same, as the system writes them
                let (k_down, k_copy, k_copy_path) = if cfg!(target_os = "macos") {
                    ("⌘↓", "⌘C", "⌥⌘C")
                } else {
                    ("Ctrl+↓", "Ctrl+C", "Ctrl+Alt+C")
                };
                if n.is_dir && n.first_child.is_some() {
                    if menu_item(ui, Icon::Folder, "Zoom in", k_down, false, true, pal) {
                        pick = Some(Pick::Zoom);
                    }
                    if menu_item(ui, Icon::List, "List contents…", "", false, true, pal) {
                        pick = Some(Pick::List);
                    }
                }
                if menu_item(ui, Icon::Eye, "Quick Look", "Space", false, real, pal) {
                    pick = Some(Pick::Look);
                }
                if !n.is_dir && menu_item(ui, Icon::Open, "Open", "", false, real, pal) {
                    pick = Some(Pick::Open);
                }
                let reveal = if cfg!(target_os = "macos") {
                    "Reveal in Finder"
                } else {
                    "Show in file manager"
                };
                if menu_item(ui, Icon::Locate, reveal, "", false, real, pal) {
                    pick = Some(Pick::Reveal);
                }
                if menu_item(ui, Icon::Copy, "Copy", k_copy, false, real, pal) {
                    pick = Some(Pick::CopyFile);
                }
                if menu_item(ui, Icon::Copy, "Copy path", k_copy_path, false, true, pal) {
                    pick = Some(Pick::Copy);
                }
                menu_separator(ui);
                if menu_item(ui, Icon::Trash, "Move to Trash…", "", true, true, pal) {
                    pick = Some(Pick::Trash);
                }
                ui.add_space(3.0);
            });
        });
    let Some(p) = pick else {
        return;
    };
    app.menu = None;
    match p {
        Pick::Zoom => app.navigate_to(Some(node)),
        Pick::List => app.list_view = Some(ListState::new(node)),
        Pick::Look => app.look_at(node),
        // the way a double-click does: it asks first
        Pick::Open => app.ask_open(node),
        Pick::Reveal => app.reveal_path(&path, n.is_dir),
        Pick::CopyFile => app.copy_node(ctx, node, false),
        Pick::Copy => app.copy_node(ctx, node, true),
        Pick::Trash => app.ask_trash(node),
    }
}

// ---------------------------------------------------------------------------
// "Contents" list browser

/// The strip at the top of the Contents window: a close control where a
/// window's traffic lights are, and the title in the middle of it.
fn title_strip(ui: &mut egui::Ui, title: &str, pal: &Palette) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    let button = Rect::from_center_size(
        Pos2::new(rect.left() + 8.0, rect.center().y),
        Vec2::splat(13.0),
    );
    let resp = ui.interact(button, ui.id().with("close"), Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        p.circle_filled(button.center(), 6.5, Color32::from_rgb(0xFF, 0x5F, 0x57));
        if gfx::hovered(&resp) {
            gfx::icon(&p, Icon::Close, button.center(), 8.0, theme::black(150));
        }
        let g = gfx::text_galley(
            ui.ctx(),
            title,
            &FontId::new(theme::size::BODY, semibold()),
            pal.text,
        );
        p.galley(
            Pos2::new(
                rect.center().x - g.size().x / 2.0,
                rect.center().y - g.size().y / 2.0,
            ),
            g,
            pal.text,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Close  (Esc)")
        .clicked()
}

/// A column header: its title, and the arrow of the column the table is
/// sorted by (`order`: Some(true) ascending). `x` is where the title starts,
/// or where it ends when `right` is set. Returns true when it was clicked.
fn list_header(
    ui: &mut egui::Ui,
    row: Rect,
    x: f32,
    right: bool,
    label: &'static str,
    order: Option<bool>,
    pal: &Palette,
) -> bool {
    let color = if order.is_some() {
        pal.text
    } else {
        pal.text_weak
    };
    let g = gfx::text_galley(
        ui.ctx(),
        label,
        &FontId::new(theme::size::SMALL, semibold()),
        color,
    );
    let arrow = order.map(|ascending| {
        if ascending {
            Icon::SortUp
        } else {
            Icon::SortDown
        }
    });
    let arrow_w = if arrow.is_some() { 13.0 } else { 0.0 };
    let w = g.size().x + arrow_w;
    let left = if right { x - w - 7.0 } else { x - 7.0 };
    let r = Rect::from_min_size(
        Pos2::new(left, row.top()),
        Vec2::new(w + 14.0, row.height()),
    );
    super::hit("list-sort", r);
    let resp = ui.interact(r, ui.id().with(("list-sort", label)), Sense::click());
    if ui.is_rect_visible(r) {
        let p = ui.painter_at(r);
        if gfx::hovered(&resp) {
            p.rect_filled(r, 5.0, gfx::quiet_fill(pal));
        }
        p.galley(
            Pos2::new(r.left() + 7.0, r.center().y - g.size().y / 2.0),
            g,
            color,
        );
        if let Some(arrow) = arrow {
            gfx::icon(
                &p,
                arrow,
                Pos2::new(r.right() - 7.5, r.center().y),
                8.5,
                pal.text,
            );
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// The width kept for the Size and the % columns, from the right edge in.
const COL_SIZE: f32 = 96.0;
const COL_PCT: f32 = 56.0;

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
    // sorted and filtered once per change of the tree, the folder, the
    // filter or the sort — not again on every frame the window is open
    let rows: Arc<[u32]> = {
        let l = app.list_view.as_mut().expect("checked above");
        l.rows(&app.arena, app.tree_version)
    };

    let mut open = true;
    let mut close = false;
    let mut back = false;
    let mut go: Option<u32> = None;
    let mut locate = false;
    let mut clicked: Option<u32> = None;
    let mut menu: Option<MenuState> = None;
    let total = n.size.max(1);
    let title = format!("Contents of {}", shorten(&n.name, 36));
    let summary = format!(
        "{} · {} items",
        human_size(n.size),
        human_count(n.files + u64::from(n.dirs))
    );
    let name_font = FontId::new(theme::size::BODY, egui::FontFamily::Proportional);
    let dir_font = FontId::new(theme::size::BODY, semibold());
    let num_font = FontId::new(theme::size::CALL_OUT, num());

    egui::Window::new("Contents")
        .id(egui::Id::new("contents-window"))
        .title_bar(false)
        .open(&mut open)
        .default_size([780.0, 580.0])
        .anchor(egui::Align2::RIGHT_CENTER, [-14.0, 0.0])
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(pal.panel)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .rounding(metrics::CORNER_PANEL + 2.0)
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 12.0),
                    blur: 36.0,
                    spread: 0.0,
                    color: theme::black(if pal.dark { 150 } else { 60 }),
                })
                .inner_margin(egui::Margin::same(12.0)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
            if title_strip(ui, &title, pal) {
                close = true;
            }
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(shorten(&path, 110))
                        .size(theme::size::SMALL)
                        .color(pal.text_faint),
                )
                .truncate(),
            )
            .on_hover_text(&path);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                let g = gfx::text_galley(ui.ctx(), &summary, &num_font, pal.text_weak);
                let (r, _) =
                    ui.allocate_exact_size(Vec2::new(g.size().x, metrics::CONTROL), Sense::hover());
                ui.painter().galley(
                    Pos2::new(r.left(), r.center().y - g.size().y / 2.0),
                    g,
                    pal.text_weak,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                    let id = ui.id().with("filter");
                    let field = gfx::field_frame(
                        ui,
                        id,
                        Vec2::new(160.0, metrics::CONTROL),
                        gfx::Lead::Search,
                    );
                    gfx::text_edit(ui, field.inner, id, &mut filter, "Filter");
                    if gfx::push_button_if(ui, "Locate in Map", Button::Regular, true, 0.0)
                        .clicked()
                    {
                        locate = true;
                    }
                    if gfx::push_button_if(ui, "Back", Button::Regular, nav_len > 0, 0.0).clicked()
                    {
                        back = true;
                    }
                });
            });
            ui.add_space(10.0);
            gfx::separator(ui);

            // column headers (click to sort): Name, then Size and % from the right edge in
            let w = ui.available_width();
            let (hrect, _) = ui.allocate_exact_size(Vec2::new(w, metrics::ROW), Sense::hover());
            let by_size = sort != ListSort::Name;
            let by_name = list_header(
                ui,
                hrect,
                hrect.left() + 24.0,
                false,
                "Name",
                (sort == ListSort::Name).then_some(true),
                pal,
            );
            let size_clicked = list_header(
                ui,
                hrect,
                hrect.right() - COL_PCT - 12.0,
                true,
                "Size",
                Some(by_size && sort == ListSort::SizeAsc),
                pal,
            );
            list_header(ui, hrect, hrect.right() - 12.0, true, "%", None, pal);
            if by_name && sort != ListSort::Name {
                sort = ListSort::Name;
            } else if size_clicked && by_size {
                sort = if sort == ListSort::SizeDesc {
                    ListSort::SizeAsc
                } else {
                    ListSort::SizeDesc
                };
            }
            gfx::separator(ui);

            let alt = if pal.dark {
                theme::white(6)
            } else {
                theme::black(11)
            };
            // the table stops short of the window's bottom edge
            let table_h = (ui.available_height() - 12.0).max(60.0);
            egui::ScrollArea::vertical()
                .max_height(table_h)
                .auto_shrink([false, false])
                .show_rows(ui, metrics::ROW, rows.len(), |ui, range| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, &k) in rows[range].iter().enumerate() {
                        let kn = &app.arena.nodes[k as usize];
                        let (k_size, k_is_dir) = (kn.size, kn.is_dir);
                        let kind = kind_of(kn);
                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), metrics::ROW),
                            Sense::click(),
                        );
                        super::hit("list-row", rect);
                        let selected = app.focus_node == Some(k);
                        if ui.is_rect_visible(rect) {
                            let p = ui.painter_at(rect);
                            let hovered = gfx::hovered(&resp);
                            if selected {
                                p.rect_filled(rect, 5.0, pal.selected);
                            } else if hovered {
                                p.rect_filled(rect, 5.0, gfx::hover_fill(pal));
                            } else if i % 2 == 1 {
                                p.rect_filled(rect, 0.0, alt);
                            }
                            let fg = if selected { pal.on_accent } else { pal.text };
                            let dim = if selected {
                                pal.on_accent
                            } else {
                                pal.text_weak
                            };
                            let cy = rect.center().y;
                            p.circle_filled(
                                Pos2::new(rect.left() + 12.0, cy),
                                3.5,
                                if selected {
                                    pal.on_accent
                                } else {
                                    pal.kind_color(kind)
                                },
                            );
                            let size_g =
                                gfx::text_galley(ui.ctx(), &human_size(k_size), &num_font, dim);
                            let name_w = rect.width() - 38.0 - COL_SIZE - COL_PCT;
                            let label = if k_is_dir {
                                format!("{}/", kn.name)
                            } else {
                                kn.name.clone()
                            };
                            if let Some(g) = gfx::fit_text(
                                ui.ctx(),
                                &label,
                                if k_is_dir {
                                    dir_font.clone()
                                } else {
                                    name_font.clone()
                                },
                                fg,
                                name_w,
                            ) {
                                p.galley(
                                    Pos2::new(rect.left() + 24.0, cy - g.size().y / 2.0),
                                    g,
                                    fg,
                                );
                            }
                            p.galley(
                                Pos2::new(
                                    rect.right() - COL_PCT - 12.0 - size_g.size().x,
                                    cy - size_g.size().y / 2.0,
                                ),
                                size_g,
                                dim,
                            );
                            let pct_g = gfx::text_galley(
                                ui.ctx(),
                                &format!("{:.1}%", k_size as f64 / total as f64 * 100.0),
                                &num_font,
                                dim,
                            );
                            p.galley(
                                Pos2::new(
                                    rect.right() - 12.0 - pct_g.size().x,
                                    cy - pct_g.size().y / 2.0,
                                ),
                                pct_g,
                                dim,
                            );
                            // share of the folder, as a thin bar under the row
                            let bar_w =
                                (rect.width() - 16.0) * (k_size as f64 / total as f64) as f32;
                            if bar_w > 1.0 {
                                let bar = Rect::from_min_size(
                                    Pos2::new(rect.left() + 8.0, rect.bottom() - 2.0),
                                    Vec2::new(bar_w.min(rect.width() - 16.0), 1.5),
                                );
                                p.rect_filled(
                                    bar,
                                    0.0,
                                    if selected {
                                        theme::white(140)
                                    } else {
                                        pal.kind_color(kind).linear_multiply(0.5)
                                    },
                                );
                            }
                        }
                        let resp = if gfx::hovered(&resp) {
                            resp.on_hover_text(app.node_path(k))
                        } else {
                            resp
                        };
                        if resp.clicked() {
                            clicked = Some(k);
                        }
                        if resp.secondary_clicked() {
                            menu = Some(MenuState {
                                node: k,
                                pos: gfx::hover_pos(&resp).unwrap_or(rect.center()),
                            });
                        }
                    }
                });
        });

    if close || !open {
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
        let (is_dir, parent, has_children) = (kn.is_dir, kn.parent.get(), kn.first_child.is_some());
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

#[cfg(test)]
mod tests {
    use super::{button_look, Button};

    #[test]
    fn the_trash_dialog_never_sets_off_the_way_forward() {
        // the pointer opened it, or the keyboard is on Cancel: Cancel is the
        // default, and the way forward is only ever itself
        assert_eq!(button_look(true, Button::Regular, false), Button::Accent);
        assert_eq!(
            button_look(false, Button::Destructive, false),
            Button::Destructive
        );
        // the keyboard on Move to Trash: Cancel is plain again, and that one
        // stays red — never the accent
        assert_eq!(button_look(true, Button::Regular, true), Button::Regular);
        assert_eq!(
            button_look(false, Button::Destructive, true),
            Button::Destructive
        );
    }

    #[test]
    fn the_open_dialog_sets_off_open() {
        assert_eq!(button_look(true, Button::Regular, false), Button::Accent);
        assert_eq!(button_look(false, Button::Regular, false), Button::Regular);
        // the keyboard on Cancel
        assert_eq!(button_look(true, Button::Regular, true), Button::Regular);
    }
}
