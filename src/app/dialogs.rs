//! Overlays: the trash / open confirmation dialogs, the right-click menu, and
//! the "Contents" list browser — each in the shape the system gives it.

use std::sync::Arc;

use eframe::egui;
use egui::{Color32, FontId, Pos2, Rect, Role, Sense, Stroke, Vec2};

use crate::a11y;
use crate::fmtutil::{human_count, human_size};
use crate::gfx::{self, Button, Icon};
use crate::kind::Kind;
use crate::theme::{self, metrics, num, palette_for, semibold, Palette};
use crate::util::shorten;

use super::{App, ListKeys, ListSort, ListState, MenuState};

pub fn show(ctx: &egui::Context, app: &mut App) {
    let pal = palette_for(ctx.global_style().visuals.dark_mode);
    trash_dialog(ctx, app, &pal);
    open_dialog(ctx, app, &pal);
    context_menu(ctx, app, &pal);
    list_window(ctx, app, &pal);
}

/// Invisible full-screen layer above the normal UI. Returns true for the
/// click that dismisses a popup; that click goes no further.
pub fn dismiss_shield(ctx: &egui::Context, id: &'static str) -> bool {
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique(id))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let r = ui.allocate_rect(screen, Sense::CLICK);
            // nothing for a screen reader or for Tab here: it only catches the click that dismisses
            a11y::silent(ui, &r);
            r.clicked() || r.secondary_clicked()
        })
        .inner
}

/// A dialog over a dimmed, click-proof window, laid out as an alert is: what
/// it is about at the top, the buttons at the bottom right.
fn modal(
    ctx: &egui::Context,
    id: &'static str,
    name: &str,
    pal: &Palette,
    body: impl FnOnce(&mut egui::Ui),
) {
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique("modal-shield"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let sheet = ui.allocate_rect(screen, Sense::CLICK);
            a11y::silent(ui, &sheet);
            ui.painter()
                .rect_filled(screen, 0.0, theme::black(if pal.dark { 96 } else { 44 }));
        });
    let area = egui::Id::unique(id);
    egui::Area::new(area)
        .order(egui::Order::Middle)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        // to a screen reader: an alert, called by what it asks
        .role(Role::AlertDialog)
        .accessible_name(name)
        .show(ctx, |ui| {
            ui.set_width(420.0);
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
            egui::Frame::popup(ui.style())
                .fill(pal.panel)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .corner_radius(16.0)
                .shadow(egui::epaint::Shadow {
                    offset: [0, 16],
                    blur: 44,
                    spread: 0,
                    color: theme::black(if pal.dark { 150 } else { 70 }),
                })
                .inner_margin(gfx::inset(20.0, 20.0))
                .show(ui, body);
        });
    // and said aloud as it opens: a question a screen reader cannot read is no question
    ctx.accesskit_node_builder(area, |node| {
        node.set_live(egui::accesskit::Live::Assertive);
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
    egui::Frame::NONE
        .fill(pal.field)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .corner_radius(metrics::CORNER)
        .inner_margin(gfx::inset(10.0, 8.0))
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
    // no stop for Tab: a dialog's keys are its own (`App::handle_keys`)
    gfx::no_stop(ui.ctx(), &yes);
    gfx::no_stop(ui.ctx(), &no);
    // the system's focus ring: outside the button, a little off its border
    match on {
        // the system's focus ring: outside the button, a little off its border
        Some(true) => gfx::ring(yes.rect, metrics::CORNER),
        Some(false) => gfx::ring(no.rect, metrics::CORNER),
        None => {}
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
    let title = if n.is_dir {
        "Move this folder to the Trash?"
    } else {
        "Move this file to the Trash?"
    };
    modal(ctx, "modal-trash", &format!("{title} {blurb}"), pal, |ui| {
        headline(ui, pal, Icon::Trash, pal.danger, title, blurb);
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
    modal(
        ctx,
        "modal-open",
        &format!("Open this file? {blurb}"),
        pal,
        |ui| {
            headline(ui, pal, Icon::Eye, pal.link, "Open this file?", &blurb);
            ui.add_space(16.0);
            subject(ui, pal, &n, &path);
            ui.add_space(20.0);
            let (yes, no) = buttons(ui, "Open", "Cancel", Button::Regular, true, app.answer);
            super::hit("open-confirm", yes.rect);
            super::hit("open-cancel", no.rect);
            if yes.clicked() {
                answer = Some(true);
            }
            if no.clicked() {
                answer = Some(false);
            }
        },
    );
    if let Some(yes) = answer {
        app.answer_dialog(yes);
    }
}

// ---------------------------------------------------------------------------
// Context menu

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    Zoom,
    List,
    Look,
    Open,
    Reveal,
    CopyFile,
    Copy,
    Trash,
}

/// How the item that shows a thing where it is is written, where that is not
/// the Finder.
const REVEAL: &str = if cfg!(target_os = "macos") {
    "Reveal in Finder"
} else {
    "Show in file manager"
};

/// One item of the context menu: what it asks for, and how it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    pub(super) icon: Icon,
    pub(super) label: &'static str,
    /// the key that does the same on the map, as the system writes it
    pub(super) key: &'static str,
    danger: bool,
    /// whether it can be done now
    pub(super) enabled: bool,
    pub(super) pick: Pick,
}

/// The items of the context menu of a node, in the order they are shown;
/// `App::menu_on` is an index into this list.
///
/// Every item names the key that does the same on the map — the Finder's,
/// where it has one. `⌘2` is the Finder's list view, and the Contents window
/// is the folder as a list. The Finder shows an original with `⌘R`, which
/// reads the location in again here; the item takes `⇧⌘R`.
pub(super) fn menu_entries(is_dir: bool, has_children: bool, real: bool) -> Vec<Entry> {
    let (down, copy, copy_path, list, reveal, trash) = if cfg!(target_os = "macos") {
        ("⌘↓", "⌘C", "⌥⌘C", "⌘2", "⇧⌘R", "⌘⌫")
    } else {
        (
            "Ctrl+↓",
            "Ctrl+C",
            "Ctrl+Alt+C",
            "Ctrl+2",
            "Ctrl+Shift+R",
            "Ctrl+Backspace",
        )
    };
    let item = |icon, label, key, enabled, pick| Entry {
        icon,
        label,
        key,
        danger: false,
        enabled,
        pick,
    };
    let mut entries = Vec::with_capacity(8);
    if is_dir && has_children {
        entries.push(item(Icon::Folder, "Zoom in", down, true, Pick::Zoom));
        entries.push(item(Icon::List, "List contents…", list, true, Pick::List));
    }
    entries.push(item(Icon::Eye, "Quick Look", "Space", real, Pick::Look));
    if !is_dir {
        entries.push(item(Icon::Open, "Open", "Enter", real, Pick::Open));
    }
    entries.push(item(Icon::Locate, REVEAL, reveal, real, Pick::Reveal));
    entries.push(item(Icon::Copy, "Copy", copy, real, Pick::CopyFile));
    entries.push(item(Icon::Copy, "Copy path", copy_path, true, Pick::Copy));
    entries.push(Entry {
        icon: Icon::Trash,
        label: "Move to Trash…",
        key: trash,
        danger: true,
        enabled: true,
        pick: Pick::Trash,
    });
    entries
}

/// One item of a menu: a symbol, its title, and — as the system's menus write
/// it — the key that does the same at the right edge. In the accent colour,
/// on the accent colour, while it is the one lit: under the pointer, or under
/// the keyboard (`lit`). One that cannot be done (`enabled`) is faint, and
/// does nothing.
///
/// Returns whether the pointer clicked it, and whether the pointer lies on
/// it.
fn menu_item(ui: &mut egui::Ui, entry: Entry, lit: bool, pal: &Palette) -> (bool, bool) {
    let Entry {
        icon,
        label,
        key,
        danger,
        enabled,
        ..
    } = entry;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), metrics::ROW),
        // no stop for Tab: a menu's keys are its own (`App::handle_keys`)
        if enabled {
            Sense::CLICK
        } else {
            Sense::hover()
        },
    );
    super::hit(label, rect);
    // to a screen reader: an item of a menu, with the key that does the same
    a11y::control(&resp, Role::MenuItem, enabled, None, label);
    a11y::described(
        ui,
        &resp,
        format!("The key that does the same on the map: {key}"),
    );
    let over = enabled && gfx::hovered(&resp);
    let hovered = over || (enabled && lit);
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
    // the pointer's own click, or a screen reader's: the keyboard chooses
    // through `App::menu_choose`
    let at = a11y::pressed(ui, &resp);
    let clicked = enabled
        && (resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked_by(egui::PointerButton::Primary)
            || at);
    (clicked, over)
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
        app.close_menu();
        return;
    }
    let node = menu.node;
    if node as usize >= app.arena.nodes.len() || app.arena.nodes[node as usize].dead {
        app.close_menu();
        return;
    }
    let n = app.arena.nodes[node as usize].clone();
    let path = app.node_path(node);
    // a file of the demo disk is in no folder of this Mac: there is nothing
    // to open, nothing to show in the file manager
    let entries = menu_entries(n.is_dir, n.first_child.is_some(), !app.is_demo(node));
    let last = entries.len() - 1;
    let mut pick: Option<Pick> = None;
    // the item the pointer lies on, if any
    let mut under: Option<usize> = None;
    egui::Area::new(egui::Id::unique("context-menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(menu.pos)
        .constrain(true)
        .role(Role::Menu)
        .accessible_name(shorten(&n.name, 44))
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
                for (i, entry) in entries.iter().enumerate() {
                    let (clicked, over) = menu_item(ui, *entry, app.menu_on == Some(i), pal);
                    if over {
                        under = Some(i);
                    }
                    if clicked {
                        pick = Some(entry.pick);
                    }
                    if i + 1 == last {
                        menu_separator(ui);
                    }
                }
                ui.add_space(3.0);
            });
        });
    // The pointer takes the lit item from the keyboard as soon as it moves:
    // onto the item it lies on — or off them all, onto the titles.
    if ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
        app.menu_on = under;
    }
    let Some(p) = pick else {
        return;
    };
    app.close_menu();
    app.pick(ctx, p, node, false);
}

// ---------------------------------------------------------------------------
// "Contents" list browser

/// Clickable, and not a stop of the toolkit's own `Tab` order: the
/// keyboard of this window is `ListKeys` — one thing lit at a time — never
/// a focus nothing shows.
const CLICK_NO_FOCUS: Sense = Sense::CLICK;

/// The strip at the top of the Contents window: a close control where a
/// window's traffic lights are, and the title in the middle of it.
fn title_strip(ui: &mut egui::Ui, title: &str, pal: &Palette) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    let button = Rect::from_center_size(
        Pos2::new(rect.left() + 8.0, rect.center().y),
        Vec2::splat(13.0),
    );
    let resp = ui.interact(button, ui.scope_id().with("close"), CLICK_NO_FOCUS);
    a11y::named(&resp, Role::Button, "Close");
    a11y::described(ui, &resp, "Close  (Esc)");
    let at = a11y::pressed(ui, &resp);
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
        .clicked_by(egui::PointerButton::Primary)
        || at
}

/// A column header as it stands this frame.
struct Header {
    label: &'static str,
    /// where the title starts — or, from the right edge in (`right`), ends
    x: f32,
    right: bool,
    /// Some(ascending) while the table is sorted by this column
    order: Option<bool>,
    /// one the table can be sorted by: it takes the pointer's click and the
    /// keyboard
    sortable: bool,
    /// the keyboard is on it
    lit: bool,
}

/// A column header: its title, and the arrow of the column the table is
/// sorted by. Returns true when a sortable one was clicked.
fn list_header(ui: &mut egui::Ui, row: Rect, h: Header, pal: &Palette) -> bool {
    let Header {
        label,
        x,
        right,
        order,
        sortable,
        lit,
    } = h;
    let color = if lit {
        pal.on_accent
    } else if order.is_some() {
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
    let resp = ui.interact(
        r,
        ui.scope_id().with(("list-sort", label)),
        if sortable {
            CLICK_NO_FOCUS
        } else {
            Sense::hover()
        },
    );
    // to a screen reader: the column's title, and whether it sorts
    a11y::control(&resp, Role::ColumnHeader, true, None, label);
    a11y::described(
        ui,
        &resp,
        if !sortable {
            "Each item's share of the folder".to_owned()
        } else if order == Some(true) {
            format!("Sorted by {label}, ascending. Press to turn it around")
        } else if order == Some(false) {
            format!("Sorted by {label}, descending. Press to turn it around")
        } else {
            format!("Press to sort by {label}")
        },
    );
    let at = a11y::pressed(ui, &resp);
    let hovered = sortable && gfx::hovered(&resp);
    if ui.is_rect_visible(r) {
        let p = ui.painter_at(r);
        if lit {
            p.rect_filled(r, 5.0, pal.accent);
        } else if hovered {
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
                color,
            );
        }
        if lit {
            gfx::ring(r, metrics::CORNER);
        }
    }
    sortable
        && (resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked_by(egui::PointerButton::Primary)
            || at)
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
    let (mut filter, sort, nav_len) = {
        let l = app.list_view.as_ref().expect("checked above");
        (l.filter.clone(), l.sort, l.nav.len())
    };
    // sorted and filtered once per change of the tree, the folder, the
    // filter or the sort — not again on every frame the window is open
    let rows: Arc<[u32]> = {
        let l = app.list_view.as_mut().expect("checked above");
        l.rows(&app.arena, app.tree_version)
    };
    // The keyboard's row, kept to the rows there are: a filter that leaves
    // fewer drops it. A row the keyboard just moved to is scrolled after.
    let (on, keys, follow, focus_filter) = {
        let l = app.list_view.as_mut().expect("checked above");
        if l.on.is_some_and(|i| i >= rows.len()) {
            l.on = None;
            l.keys = ListKeys::Nowhere;
        }
        let follow = std::mem::take(&mut l.follow);
        (l.on, l.keys, follow, l.focus_filter)
    };

    let mut open = true;
    let mut close = false;
    let mut back = false;
    let mut locate = false;
    let mut clicked: Option<u32> = None;
    let mut menu: Option<MenuState> = None;
    let mut sort_by: Option<ListKeys> = None;
    let mut filter_id = None;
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

    egui::Window::new(title.clone())
        .id(egui::Id::unique("contents-window"))
        .title_bar(false)
        .open(&mut open)
        .default_size([780.0, 580.0])
        .anchor(egui::Align2::RIGHT_CENTER, [-14.0, 0.0])
        .frame(
            egui::Frame::window(&ctx.global_style())
                .fill(pal.panel)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .corner_radius(metrics::CORNER_PANEL + 2.0)
                .shadow(egui::epaint::Shadow {
                    offset: [0, 12],
                    blur: 36,
                    spread: 0,
                    color: theme::black(if pal.dark { 150 } else { 60 }),
                })
                .inner_margin(gfx::inset(12.0, 12.0)),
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
                let (r, said) =
                    ui.allocate_exact_size(Vec2::new(g.size().x, metrics::CONTROL), Sense::hover());
                a11y::named(&said, Role::Label, &summary);
                ui.painter().galley(
                    Pos2::new(r.left(), r.center().y - g.size().y / 2.0),
                    g,
                    pal.text_weak,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                    let id = ui.scope_id().with("filter");
                    let field = gfx::field_frame(
                        ui,
                        id,
                        Vec2::new(160.0, metrics::CONTROL),
                        gfx::Lead::Search,
                    );
                    let resp = gfx::text_edit_tab_kept(
                        ui,
                        field.inner,
                        id,
                        &mut filter,
                        "Filter",
                        "Filter",
                    );
                    if focus_filter {
                        // ⌘F: the keyboard goes to the window's own filter
                        resp.request_focus();
                    }
                    filter_id = Some(resp.id);
                    // no stops for Tab: the window's keyboard is its own (`ListKeys`)
                    let locate_button =
                        gfx::push_button_if(ui, "Locate in Map", Button::Regular, true, 0.0);
                    gfx::no_stop(ui.ctx(), &locate_button);
                    if locate_button.clicked() {
                        locate = true;
                    }
                    let back_button =
                        gfx::push_button_if(ui, "Back", Button::Regular, nav_len > 0, 0.0);
                    gfx::no_stop(ui.ctx(), &back_button);
                    if keys == ListKeys::Back && nav_len > 0 {
                        gfx::ring(back_button.rect, metrics::CORNER);
                    }
                    if back_button.clicked() {
                        back = true;
                    }
                });
            });
            ui.add_space(10.0);
            gfx::separator(ui);

            // column headers (click to sort): Name, then Size and % from the right edge in
            let w = ui.available_width();
            let (hrect, _) = ui.allocate_exact_size(Vec2::new(w, metrics::ROW), Sense::hover());
            let by_name = list_header(
                ui,
                hrect,
                Header {
                    label: "Name",
                    x: hrect.left() + 24.0,
                    right: false,
                    order: (sort == ListSort::Name).then_some(true),
                    sortable: true,
                    lit: keys == ListKeys::Name,
                },
                pal,
            );
            let by_size = list_header(
                ui,
                hrect,
                Header {
                    label: "Size",
                    x: hrect.right() - COL_PCT - 12.0,
                    right: true,
                    order: Some(sort != ListSort::Name && sort == ListSort::SizeAsc),
                    sortable: true,
                    lit: keys == ListKeys::Size,
                },
                pal,
            );
            list_header(
                ui,
                hrect,
                Header {
                    label: "%",
                    x: hrect.right() - 12.0,
                    right: true,
                    order: None,
                    sortable: false,
                    lit: false,
                },
                pal,
            );
            if by_name {
                sort_by = Some(ListKeys::Name);
            } else if by_size {
                sort_by = Some(ListKeys::Size);
            }
            gfx::separator(ui);

            let alt = if pal.dark {
                theme::white(6)
            } else {
                theme::black(11)
            };
            // The table runs to the window's frame. A window closes up to what
            // it holds, so space left under the rows would only make it shorter
            let table_h = ui.available_height().max(60.0);
            let row_h = metrics::ROW;
            super::hit(
                "list-table",
                Rect::from_min_size(ui.available_rect_before_wrap().min, Vec2::new(w, table_h)),
            );
            // Only the rows in view are laid out — as `ScrollArea::show_rows`
            // does it, and with the view told apart, so that a row the keyboard
            // moved to can be scrolled to before the rows are placed
            egui::ScrollArea::vertical()
                .max_height(table_h)
                .auto_shrink([false, false])
                .show_viewport(ui, |ui, viewport| {
                    ui.set_height(row_h * rows.len() as f32);
                    if follow {
                        if let Some(i) = on {
                            let (top, bottom) = (i as f32 * row_h, (i + 1) as f32 * row_h);
                            if top < viewport.min.y {
                                ui.scroll_with_delta(Vec2::new(0.0, viewport.min.y - top));
                            } else if bottom > viewport.max.y {
                                ui.scroll_with_delta(Vec2::new(0.0, viewport.max.y - bottom));
                            }
                        }
                    }
                    let first = (viewport.min.y / row_h).floor() as usize;
                    let last = (((viewport.max.y / row_h).ceil() as usize) + 1).min(rows.len());
                    let first = first.min(last);
                    let y_min = ui.max_rect().top() + first as f32 * row_h;
                    let y_max = ui.max_rect().top() + last as f32 * row_h;
                    let table = Rect::from_x_y_ranges(ui.max_rect().x_range(), y_min..=y_max);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(table), |ui| {
                        ui.skip_ahead_auto_ids(first);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for (i, &k) in rows[first..last].iter().enumerate() {
                            let at = first + i;
                            let kn = &app.arena.nodes[k as usize];
                            let (k_size, k_is_dir) = (kn.size, kn.is_dir);
                            let kind = kind_of(kn);
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), metrics::ROW),
                                CLICK_NO_FOCUS,
                            );
                            // the file located on the map, and the row the keyboard is on
                            let lit = keys == ListKeys::Rows && on == Some(at);
                            super::hit("list-row", rect);
                            if lit {
                                super::hit("list-row-lit", rect);
                            }
                            let selected = app.focus_node == Some(k);
                            if ui.is_rect_visible(rect) {
                                let p = ui.painter_at(rect);
                                let hovered = gfx::hovered(&resp);
                                if lit {
                                    p.rect_filled(rect, 5.0, pal.accent);
                                } else if selected {
                                    p.rect_filled(rect, 5.0, pal.selected);
                                } else if hovered {
                                    p.rect_filled(rect, 5.0, gfx::hover_fill(pal));
                                } else if at % 2 == 1 {
                                    p.rect_filled(rect, 0.0, alt);
                                }
                                let hot = lit || selected;
                                let fg = if hot { pal.on_accent } else { pal.text };
                                let dim = if hot { pal.on_accent } else { pal.text_weak };
                                let cy = rect.center().y;
                                p.circle_filled(
                                    Pos2::new(rect.left() + 12.0, cy),
                                    3.5,
                                    if hot {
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
                                        if hot {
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
                            // to a screen reader: the row says what it is and how big
                            if a11y::asking() {
                                let name = if k_is_dir {
                                    format!("{}/", kn.name)
                                } else {
                                    kn.name.clone()
                                };
                                a11y::named(
                                    &resp,
                                    Role::Button,
                                    if k_is_dir {
                                        format!("{name}, {}, folder", human_size(k_size))
                                    } else {
                                        format!("{name}, {}", human_size(k_size))
                                    },
                                );
                                a11y::described(
                                    ui,
                                    &resp,
                                    format!(
                                        "{}\n{:.1}% of this folder",
                                        app.node_path(k),
                                        k_size as f64 / total as f64 * 100.0
                                    ),
                                );
                            }
                            if a11y::chosen(ui, &resp) {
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
        });

    if close || !open {
        app.list_view = None;
        return;
    }
    if let Some(k) = clicked {
        app.list_row_clicked(k);
        app.list_unlit();
    }
    if let Some(l) = app.list_view.as_mut() {
        l.filter_id = filter_id;
        l.focus_filter = false;
        if filter != l.filter {
            l.filter = filter;
            // other rows are listed now: the keyboard stays on its entry
            // while it is still among them
            app.list_keep_lit();
        }
    }
    if let Some(by) = sort_by {
        app.list_sort(by);
    }
    if back {
        app.list_back();
        app.list_unlit();
    }
    if locate {
        app.list_view = None;
        app.jump_to(node);
    }
    if let Some(m) = menu {
        app.open_menu(m.node, m.pos);
    }
}

impl App {
    /// The context menu is closed — by a choice, by `Esc`, by a click
    /// elsewhere: nothing in it is lit any more.
    pub(super) fn close_menu(&mut self) {
        self.menu = None;
        self.menu_on = None;
    }

    /// Do what an item of the context menu asks for `node`. Chosen from the
    /// keyboard — the arrows walked to it, `Enter` took it — what follows
    /// keeps the keyboard where it makes sense: on the map the cell has
    /// left, or on **Cancel** of the question that cannot be undone.
    pub(super) fn pick(&mut self, ctx: &egui::Context, p: Pick, node: u32, by_keyboard: bool) {
        match p {
            Pick::Zoom => {
                self.navigate_to(Some(node));
                self.keyboard_into(by_keyboard);
            }
            Pick::List => self.list_view = Some(ListState::new(node)),
            Pick::Look => self.look_at(node),
            // the way a double-click does: it asks first
            Pick::Open => {
                self.ask_open(node);
                if by_keyboard && self.confirm_open == Some(node) {
                    self.answer = Some(true);
                }
            }
            Pick::Reveal => {
                let path = self.node_path(node);
                self.reveal_path(&path, self.arena.nodes[node as usize].is_dir);
            }
            Pick::CopyFile => self.copy_node(ctx, node, false),
            Pick::Copy => self.copy_node(ctx, node, true),
            Pick::Trash if by_keyboard => self.trash_from_keyboard(node),
            Pick::Trash => self.ask_trash(node),
        }
    }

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
    use super::{button_look, menu_entries, Button, Pick};

    /// The menu writes beside each item the key that does the same, and no
    /// key twice; the way into the Trash comes last.
    #[test]
    fn every_item_of_the_menu_names_a_key_of_its_own() {
        for (is_dir, with_children, real) in [
            (true, true, true),
            (true, false, true),
            (false, false, true),
            (true, true, false),
            (false, false, false),
        ] {
            let entries = menu_entries(is_dir, with_children, real);
            let keys: Vec<&str> = entries.iter().map(|e| e.key).collect();
            assert!(keys.iter().all(|k| !k.is_empty()), "{keys:?}");
            let mut sorted = keys.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), keys.len(), "{keys:?}");
            assert_eq!(entries.last().map(|e| e.pick), Some(Pick::Trash));
        }
    }

    #[test]
    fn a_folder_that_holds_something_is_listed_and_a_file_is_not() {
        let folder = menu_entries(true, true, true);
        assert_eq!(folder[1].pick, Pick::List);
        assert!(folder.iter().all(|e| e.pick != Pick::Open));
        let file = menu_entries(false, false, true);
        assert!(file.iter().all(|e| e.pick != Pick::List));
        assert_eq!(file[1].pick, Pick::Open);
        assert!(menu_entries(true, false, true)
            .iter()
            .all(|e| e.pick != Pick::List));
    }

    #[test]
    fn the_made_up_files_of_the_demo_disk_do_nothing_outside() {
        let demo = menu_entries(false, false, false);
        for pick in [Pick::Look, Pick::Open, Pick::Reveal, Pick::CopyFile] {
            let entry = demo
                .iter()
                .find(|e| e.pick == pick)
                .expect("the item is there");
            assert!(!entry.enabled, "{pick:?}");
        }
        assert!(demo.iter().filter(|e| e.enabled).all(|e| !matches!(
            e.pick,
            Pick::Look | Pick::Open | Pick::Reveal | Pick::CopyFile
        )));
    }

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
