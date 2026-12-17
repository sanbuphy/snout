//! The sidebar, laid out as a source list: where to scan, the places people
//! clean up, the locations being shown and the largest files among them. The
//! legend of file kinds that runs along the bottom of the map lives here too.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use eframe::egui;
use egui::{Color32, FontId, Pos2, Rect, Role, Sense, Stroke, Vec2};

use crate::a11y;
use crate::fmtutil::{human_count, human_size};
use crate::gfx::{self, Button, Icon};
use crate::kind::Kind;
use crate::theme::{self, metrics, num, palette_for, Palette};

use super::{App, MenuState, Root, RootStatus, VERSION};

/// A row with one line of text.
const ROW: f32 = 28.0;
/// A row with two lines.
const ROW2: f32 = 46.0;

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let pal = palette_for(ui.visuals().dark_mode);
    // the traffic lights sit in the top of the sidebar, in the strip a window
    // with a toolbar has across it
    ui.add_space(metrics::TITLE_BAR);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
            scan_row(ui, app, &pal);
            notice(ui, app, &pal);
            favorites(ui, app, &pal);
            locations(ui, app, &pal);
            if !app.top_files.is_empty() {
                largest_files(ui, app, &pal);
            }
            footer(ui, &pal);
            ui.add_space(12.0);
        });
}

/// A line of text in the size and colour macOS gives it.
fn text(ui: &egui::Ui, at: Pos2, s: &str, size: f32, digits: bool, color: Color32) {
    let font = FontId::new(
        size,
        if digits {
            num()
        } else {
            egui::FontFamily::Proportional
        },
    );
    let g = gfx::text_galley(ui.ctx(), s, &font, color);
    ui.painter().galley(at, g, color);
}

/// A line cut with an ellipsis to fit `max_w`, right-aligned to `right`.
fn text_right(ui: &egui::Ui, right: f32, y: f32, s: &str, size: f32, color: Color32) {
    let font = FontId::new(size, num());
    let g = gfx::text_galley(ui.ctx(), s, &font, color);
    ui.painter()
        .galley(Pos2::new(right - g.size().x, y), g, color);
}

// ---------------------------------------------------------------------------
// Where to scan

fn scan_row(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    ui.add_space(6.0);
    let mut scan = false;
    let mut browse = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
        let id = ui.scope_id().with("path");
        let width = (ui.available_width() - 58.0).max(60.0);
        let field = gfx::field_frame(
            ui,
            id,
            Vec2::new(width, metrics::CONTROL),
            gfx::Lead::Icon(Icon::Folder),
        );
        // the text keeps clear of the button that opens a folder dialog
        let mut inner = field.inner;
        inner.max.x -= 18.0;
        let resp = gfx::text_edit(
            ui,
            inner,
            id,
            &mut app.path_input,
            "~/path/to/folder",
            "Folder to scan",
        );
        app.path_box = Some(resp.id);
        a11y::described(ui, &resp, "Type a path and press Enter, or click Scan");
        let browse_at = Pos2::new(field.rect.right() - 12.0, field.rect.center().y);
        let pick = ui.interact(
            Rect::from_center_size(browse_at, Vec2::splat(18.0)),
            id.with("browse"),
            Sense::click(),
        );
        a11y::named(&pick, Role::Button, "Choose a Folder…");
        gfx::focus_ring(ui, &pick, metrics::CORNER);
        super::hit("choose-folder", pick.rect);
        if ui.is_rect_visible(field.rect) {
            gfx::icon(
                &ui.painter_at(field.rect),
                Icon::More,
                browse_at,
                14.0,
                if gfx::hovered(&pick) {
                    pal.text_weak
                } else {
                    pal.text_faint
                },
            );
        }
        if pick
            .on_hover_text("Choose a Folder…")
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            browse = true;
        }
        let enter = resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        // an id of its own: a notice above must not change what the keyboard holds
        let button = ui
            .push_id("scan", |ui| gfx::push_button(ui, "Scan", Button::Accent))
            .inner;
        super::hit("scan", button.rect);
        if enter || button.clicked() {
            scan = true;
        }
    });
    ui.add_space(4.0);
    if scan && !app.path_input.trim().is_empty() {
        app.add_root(PathBuf::from(app.path_input.trim()));
    }
    if browse {
        app.browse_folder();
    }
}

// ---------------------------------------------------------------------------
// Notices

fn notice(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    let Some((msg, _)) = app.error.clone() else {
        return;
    };
    ui.add_space(8.0);
    let mut dismiss = false;
    egui::Frame::NONE
        .fill(pal.danger.linear_multiply(0.14))
        .stroke(Stroke::new(1.0_f32, pal.danger.linear_multiply(0.5)))
        .corner_radius(metrics::CORNER)
        .inner_margin(gfx::inset(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let said = ui.add(
                    egui::Label::new(
                        egui::RichText::new(msg)
                            .size(theme::size::CALL_OUT)
                            .color(pal.danger),
                    )
                    .wrap(),
                );
                // a notice is news: said aloud, at once, to a screen reader
                ui.ctx().accesskit_node_builder(said.id, |node| {
                    node.set_live(egui::accesskit::Live::Assertive);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    if gfx::icon_button(ui, "dismiss", Icon::Close, "Dismiss", true, "Dismiss")
                        .clicked()
                    {
                        dismiss = true;
                    }
                });
            });
        });
    if dismiss {
        app.error = None;
    }
}

// ---------------------------------------------------------------------------
// Favorites

struct Place {
    label: &'static str,
    path: PathBuf,
    icon: Icon,
    /// the whole disk takes long: its icon says so
    whole_disk: bool,
}

/// The places people clean up, found once: the ones that exist on this Mac.
fn places() -> &'static [Place] {
    static PLACES: OnceLock<Vec<Place>> = OnceLock::new();
    PLACES.get_or_init(|| {
        let home = std::env::var("HOME").unwrap_or_default();
        let all = [
            ("Home", home.clone(), Icon::Home, false),
            (
                "Downloads",
                format!("{home}/Downloads"),
                Icon::Downloads,
                false,
            ),
            (
                "Documents",
                format!("{home}/Documents"),
                Icon::Documents,
                false,
            ),
            (
                "Applications",
                "/Applications".to_owned(),
                Icon::Applications,
                false,
            ),
            ("Entire Disk", "/".to_owned(), Icon::Disk, true),
        ];
        all.into_iter()
            .filter(|(_, path, _, _)| Path::new(path).is_dir())
            .map(|(label, path, icon, whole_disk)| Place {
                label,
                path: PathBuf::from(path),
                icon,
                whole_disk,
            })
            .collect()
    })
}

/// The same five rows where they lead in a demo window: into the demo disk,
/// so that no folder of this Mac is named on screen or scanned.
fn demo_places() -> &'static [Place] {
    static PLACES: OnceLock<Vec<Place>> = OnceLock::new();
    PLACES.get_or_init(|| {
        let root = PathBuf::from(crate::demo::ROOT);
        let home = root.join("Users/demo");
        [
            ("Home", home.clone(), Icon::Home, false),
            ("Downloads", home.join("Downloads"), Icon::Downloads, false),
            ("Documents", home.join("Documents"), Icon::Documents, false),
            (
                "Applications",
                root.join("Applications"),
                Icon::Applications,
                false,
            ),
            ("Entire Disk", root, Icon::Disk, true),
        ]
        .into_iter()
        .map(|(label, path, icon, whole_disk)| Place {
            label,
            path,
            icon,
            whole_disk,
        })
        .collect()
    })
}

fn favorites(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    section(ui, "Favorites");
    let list: &[Place] = if app.demo_mode {
        demo_places()
    } else {
        places()
    };
    let mut open: Vec<PathBuf> = Vec::new();
    for place in list {
        let tint = if place.whole_disk {
            pal.warning
        } else {
            pal.link
        };
        let path = place.path.display().to_string();
        let resp = place_row(ui, place.label, place.icon, tint, pal);
        let resp = resp
            .on_hover_text(if place.whole_disk {
                format!("{path} — every volume; a scan of it takes a while")
            } else {
                path.clone()
            })
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if a11y::asking() {
            a11y::named(&resp, Role::Button, place.label);
            a11y::described(
                ui,
                &resp,
                if place.whole_disk {
                    format!("Scan {path} — every volume; a scan of it takes a while")
                } else {
                    format!("Scan {path}")
                },
            );
        }
        if resp.clicked() {
            open.push(place.path.clone());
        }
    }
    for path in open {
        app.add_root(path);
    }
}

/// One line with a symbol at the left, as a source list's rows are.
fn place_row(
    ui: &mut egui::Ui,
    label: &str,
    icon: Icon,
    tint: Color32,
    pal: &Palette,
) -> egui::Response {
    // called by its name, so that the keyboard stays on a row when a notice
    // comes up above it
    let id = ui.make_persistent_id(("favourite", label));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click());
    gfx::focus_ring(ui, &resp, metrics::CORNER);
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        if gfx::hovered(&resp) {
            p.rect_filled(rect, metrics::CORNER, gfx::quiet_fill(pal));
        }
        gfx::icon(
            &p,
            icon,
            Pos2::new(rect.left() + 16.0, rect.center().y),
            17.0,
            tint,
        );
        let g = gfx::text_galley(
            ui.ctx(),
            label,
            &FontId::new(theme::size::BODY, egui::FontFamily::Proportional),
            pal.text,
        );
        p.galley(
            Pos2::new(rect.left() + 30.0, rect.center().y - g.size().y / 2.0),
            g,
            pal.text,
        );
    }
    resp
}

// ---------------------------------------------------------------------------
// Locations

enum LocAction {
    View(u32),
    Rescan(u64),
    Remove(u64),
}

fn locations(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    if app.roots.is_empty() {
        return;
    }
    section(ui, "Locations");
    let rids: Vec<u64> = app.roots.iter().map(|r| r.rid).collect();
    let mut actions: Vec<LocAction> = Vec::new();
    for rid in rids {
        location_row(ui, app, rid, pal, &mut actions);
    }
    for a in actions {
        match a {
            LocAction::View(node) => app.navigate_to(Some(node)),
            LocAction::Rescan(rid) => app.rescan_root(rid),
            LocAction::Remove(rid) => app.remove_root(rid),
        }
    }
}

pub(super) fn status_text(r: &Root, files: u64) -> String {
    match &r.status {
        RootStatus::Scanning => format!("Scanning · {} files so far", human_count(files)),
        RootStatus::Done { ms, errors } => {
            let mut s = format!("Done in {:.1}s", *ms as f64 / 1000.0);
            if *errors > 0 {
                s.push_str(&format!(" · {} unreadable", human_count(*errors)));
            }
            s
        }
        // what was read is only part of the place: say how to read the rest,
        // by name — `⌘R` reads the place on screen in again, which may be
        // another one
        RootStatus::Cancelled => "Stopped early — Rescan to read the rest".into(),
    }
}

/// What a row's small button is: its symbol, its name — for a screen reader,
/// which cannot see a symbol — and the tip it shows under the pointer.
struct RowButton {
    icon: Icon,
    name: String,
    tip: &'static str,
}

/// A small square target with a symbol in it, inside a row: drawn only while
/// the row is under the pointer, or the keyboard is on it — and a button all
/// the while, for a screen reader and for Tab, neither of which can hover.
fn row_button(
    ui: &mut egui::Ui,
    id: egui::Id,
    at: Pos2,
    what: RowButton,
    pal: &Palette,
    hovered: bool,
) -> bool {
    let RowButton { icon, name, tip } = what;
    let resp = ui.interact(
        Rect::from_center_size(at, Vec2::splat(20.0)),
        id,
        Sense::click(),
    );
    a11y::named(&resp, Role::Button, name);
    a11y::described(ui, &resp, tip);
    a11y::pressable(ui, &resp);
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    let shown = hovered || focused;
    gfx::focus_ring(ui, &resp, 5.0);
    if shown && ui.is_rect_visible(resp.rect) {
        let p = ui.painter_at(resp.rect);
        if gfx::hovered(&resp) {
            p.rect_filled(resp.rect, 5.0, gfx::hover_fill(pal));
        }
        gfx::icon(
            &p,
            icon,
            at,
            12.0,
            if gfx::hovered(&resp) {
                pal.text
            } else {
                pal.text_weak
            },
        );
    }
    // asked first: the chain above hands the response on
    let pressed = a11y::pressed(ui, &resp);
    (shown
        && resp
            .on_hover_text(tip)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked())
        || pressed
}

fn location_row(
    ui: &mut egui::Ui,
    app: &App,
    rid: u64,
    pal: &Palette,
    actions: &mut Vec<LocAction>,
) {
    let Some(r) = app.roots.iter().find(|r| r.rid == rid) else {
        return;
    };
    let n = &app.arena.nodes[r.node as usize];
    let name = r.display_name();
    let size = n.size;
    let files = n.files;
    let dirs = u64::from(n.dirs);
    let status = status_text(r, files);
    let is_disk = r.volume_root;
    let node = r.node;
    let selected = app.current == Some(node) || app.is_in_subtree(app.current, node);
    let path = r.path.display().to_string();
    // (used, total, free)
    let volume = r
        .volume
        .map(|v| (v.total.saturating_sub(v.free), v.total, v.free));

    let height = if volume.is_some() { 62.0 } else { ROW2 };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let resp = ui.interact(rect, ui.scope_id().with(("location", rid)), Sense::click());
    gfx::focus_ring(ui, &resp, metrics::CORNER);
    // The pointer over the row, over its two buttons included. `hovered()`
    // alone is false there — the button on top is what is hovered — and the
    // buttons are only made while the row is hovered: on `hovered()` alone
    // they would be made every other frame, and let every other click
    // through to the row. The pointer's position rules first — the layer
    // lookup, which says whether anything is on top of the row, is not free.
    let hovered = gfx::hovered(&resp)
        || (ui
            .ctx()
            .input(|i| i.pointer.latest_pos())
            .or_else(gfx::demo_pointer)
            .is_some_and(|p| rect.contains(p))
            && gfx::rect_contains_pointer(ui, rect));
    // on the grey of a selected row the quieter greys would not read
    let (weak, faint) = if selected {
        (pal.text, pal.text_weak)
    } else {
        (pal.text_weak, pal.text_faint)
    };
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        gfx::row_background(ui, rect, selected, hovered);
        // line 1: the place, and how big it is (its two actions while hovered)
        let y1 = rect.top() + 16.0;
        let icon = if is_disk { Icon::Disk } else { Icon::Folder };
        gfx::icon(
            &p,
            icon,
            Pos2::new(rect.left() + 16.0, y1),
            17.0,
            if is_disk { weak } else { pal.link },
        );
        let name_font = FontId::new(theme::size::BODY, egui::FontFamily::Proportional);
        let num_font = FontId::new(theme::size::BODY, num());
        let size_s = human_size(size);
        let size_w = gfx::text_galley(ui.ctx(), &size_s, &num_font, weak)
            .size()
            .x;
        // the two actions need 60 pt where the size is otherwise
        let trailing = if hovered { 60.0 } else { size_w + 8.0 };
        let name_w = rect.width() - 30.0 - trailing - 8.0;
        if let Some(g) = gfx::fit_text(ui.ctx(), &name, name_font, pal.text, name_w.max(24.0)) {
            p.galley(
                Pos2::new(rect.left() + 30.0, y1 - g.size().y / 2.0),
                g,
                pal.text,
            );
        }
        if !hovered {
            text_right(
                ui,
                rect.right() - 8.0,
                y1 - 8.0,
                &size_s,
                theme::size::BODY,
                weak,
            );
        }
        // line 2: what is known about it, and what is inside it as far as there is room
        let y2 = rect.top() + 28.0;
        let small_num = FontId::new(theme::size::SMALL, num());
        text(
            ui,
            Pos2::new(rect.left() + 30.0, y2),
            &status,
            theme::size::SMALL,
            true,
            match &r.status {
                RootStatus::Scanning => pal.link,
                RootStatus::Cancelled => pal.warning,
                RootStatus::Done { .. } => weak,
            },
        );
        let status_w = gfx::text_galley(ui.ctx(), &status, &small_num, weak)
            .size()
            .x;
        let room = rect.right() - 12.0 - (rect.left() + 30.0 + status_w) - 10.0;
        let counts = format!("{} files", human_count(files));
        let counts = if dirs > 0 {
            format!("{counts} · {} folders", human_count(dirs))
        } else {
            counts
        };
        let files_only = format!("{} files", human_count(files));
        // whole, or only the file count, or nothing: never cut in the middle
        for text in [&counts, &files_only] {
            let g = gfx::text_galley(ui.ctx(), text, &small_num, faint);
            if g.size().x <= room {
                let w = g.size().x;
                p.galley(Pos2::new(rect.right() - 8.0 - w, y2), g, faint);
                break;
            }
        }
        // the volume it is on: how full
        if let Some((used, total, _)) = volume {
            let frac = if total > 0 {
                used as f64 / total as f64
            } else {
                0.0
            };
            let bar = Rect::from_min_max(
                Pos2::new(rect.left() + 10.0, rect.top() + 43.0),
                Pos2::new(rect.right() - 10.0, rect.top() + 46.0),
            );
            gfx::paint_usage_bar(&p, bar, frac as f32);
            text(
                ui,
                Pos2::new(rect.left() + 10.0, rect.top() + 48.0),
                &format!(
                    "{} used of {} · {:.0}%",
                    human_size(used),
                    human_size(total),
                    frac * 100.0
                ),
                theme::size::CAPTION,
                true,
                faint,
            );
        }
    }
    // what the row knows, and the two things that can be done to it
    let mut tip = path.clone();
    tip.push_str(&format!(
        "\n{} · {} files · {} folders",
        human_size(size),
        human_count(files),
        human_count(dirs)
    ));
    if let Some((_, total, free)) = volume {
        tip.push_str(&format!(
            "\n{} used of {} · {} free",
            human_size(total.saturating_sub(free)),
            human_size(total),
            human_size(free)
        ));
    }
    let resp = resp
        .on_hover_text(tip)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    // to a screen reader: the row says all it knows, and whether it is the one shown
    if a11y::asking() {
        a11y::named(
            &resp,
            Role::Button,
            format!(
                "{name}, {}, {status}, {} files, {} folders",
                human_size(size),
                human_count(files),
                human_count(dirs)
            ),
        );
        a11y::described(
            ui,
            &resp,
            if selected {
                format!("{path}\nThis is the location shown")
            } else {
                format!("{path}\nShow this location")
            },
        );
    }
    super::hit("location-row", rect);
    if resp.clicked() {
        actions.push(LocAction::View(node));
    }
    // The row's two actions: drawn only while it is under the pointer, but
    // named for a screen reader all the while — which cannot hover.
    let id = ui.scope_id().with(("location", rid));
    let y = rect.top() + 16.0;
    let rescan_at = Pos2::new(rect.right() - 32.0, y);
    if hovered {
        super::hit(
            "location-rescan",
            Rect::from_center_size(rescan_at, Vec2::splat(20.0)),
        );
    }
    if row_button(
        ui,
        id.with("rescan"),
        rescan_at,
        RowButton {
            icon: Icon::Refresh,
            name: format!("Rescan {name}"),
            tip: "Rescan this location  ⌘R",
        },
        pal,
        hovered,
    ) {
        actions.push(LocAction::Rescan(rid));
    }
    let remove_at = Pos2::new(rect.right() - 12.0, y);
    if hovered {
        super::hit(
            "location-remove",
            Rect::from_center_size(remove_at, Vec2::splat(20.0)),
        );
    }
    if row_button(
        ui,
        id.with("remove"),
        remove_at,
        RowButton {
            icon: Icon::Close,
            name: format!("Remove {name} from the window"),
            tip: "Remove this location from the window",
        },
        pal,
        hovered,
    ) {
        actions.push(LocAction::Remove(rid));
    }
}

// ---------------------------------------------------------------------------
// Largest files

fn largest_files(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    section(ui, "Largest Files");
    let w = ui.available_width();
    let rows: Vec<(u32, String, String, u64, Kind)> = app
        .top_files
        .iter()
        .map(|t| (t.node, t.name.clone(), t.path.clone(), t.size, t.kind))
        .collect();
    let mut jump: Vec<u32> = Vec::new();
    let mut menu: Option<MenuState> = None;
    // One stop for the keyboard, as a list is: Tab comes to the first file —
    // or to the one the keyboard is on — and ↑ and ↓ go through them
    let ids: Vec<egui::Id> = (0..rows.len())
        .map(|i| ui.make_persistent_id(("largest", i)))
        .collect();
    for (i, (node, name, path, size, kind)) in rows.iter().enumerate() {
        let stop = gfx::is_stop(ui.ctx(), &ids, i);
        let sense = if stop { Sense::click() } else { Sense::CLICK };
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::hover());
        let resp = ui.interact(rect, ids[i], sense);
        if stop {
            gfx::focus_ring(ui, &resp, metrics::CORNER);
        }
        if ui.is_rect_visible(rect) {
            let p = ui.painter_at(rect);
            let lit = app.focus_node == Some(*node) || gfx::hovered(&resp);
            if lit {
                p.rect_filled(rect, metrics::CORNER, gfx::quiet_fill(pal));
            }
            let y1 = rect.top() + 15.0;
            text(
                ui,
                Pos2::new(rect.left() + 6.0, y1 - 7.0),
                &format!("{}", i + 1),
                theme::size::SMALL,
                true,
                pal.text_faint,
            );
            p.circle_filled(
                Pos2::new(rect.left() + 24.0, y1),
                3.5,
                pal.kind_color(*kind),
            );
            let size_s = human_size(*size);
            let size_w = {
                let font = FontId::new(theme::size::BODY, num());
                gfx::text_galley(ui.ctx(), &size_s, &font, pal.text_weak)
                    .size()
                    .x
            };
            if let Some(g) = gfx::fit_text(
                ui.ctx(),
                name,
                FontId::new(theme::size::BODY, egui::FontFamily::Proportional),
                pal.text,
                rect.width() - 40.0 - size_w - 12.0,
            ) {
                p.galley(
                    Pos2::new(rect.left() + 34.0, y1 - g.size().y / 2.0),
                    g,
                    pal.text,
                );
            }
            text_right(
                ui,
                rect.right() - 6.0,
                y1 - 8.0,
                &size_s,
                theme::size::BODY,
                pal.text_weak,
            );
            if let Some(g) = gfx::fit_text(
                ui.ctx(),
                path,
                FontId::new(theme::size::SMALL, egui::FontFamily::Proportional),
                pal.text_faint,
                rect.width() - 40.0,
            ) {
                p.galley(
                    Pos2::new(rect.left() + 34.0, rect.top() + 23.0),
                    g,
                    pal.text_faint,
                );
            }
        }
        let resp = resp
            .on_hover_text(format!("{name}\n{path}"))
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if a11y::asking() {
            a11y::named(
                &resp,
                Role::Button,
                format!("{}, {}", name, human_size(*size)),
            );
            a11y::described(
                ui,
                &resp,
                format!("Largest file {} of {}\n{path}", i + 1, rows.len()),
            );
        }
        if resp.clicked() {
            jump.push(*node);
        }
        if resp.secondary_clicked() {
            let pos = gfx::hover_pos(&resp).unwrap_or_else(|| rect.center());
            menu = Some(MenuState { node: *node, pos });
        }
    }
    gfx::one_stop(&ids, false);
    if let Some(n) = jump.pop() {
        app.jump_to(n);
    }
    if let Some(m) = menu {
        app.open_menu(m.node, m.pos);
    }
}

// ---------------------------------------------------------------------------
// File kinds

/// The legend under the map: one chip per file kind, click to highlight every
/// file of that kind. It sits under the map rather than in the sidebar so it
/// stays on screen without scrolling.
pub fn kind_legend(ui: &mut egui::Ui, app: &mut App) {
    let pal = palette_for(ui.visuals().dark_mode);
    let mut kinds: Vec<(Kind, u64)> = crate::kind::ALL
        .iter()
        .map(|k| (*k, app.kind_bytes[k.index()]))
        .filter(|(_, b)| *b > 0)
        .collect();
    kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
    let total: u64 = kinds.iter().map(|k| k.1).sum();
    let mut toggle: Option<Option<Kind>> = None;
    ui.add_space(5.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
        // One stop for the keyboard, as a row of chips is: Tab comes to the
        // first — or to the one the keyboard is on — and ← and → go along them
        let ids: Vec<egui::Id> = kinds
            .iter()
            .map(|(k, _)| ui.make_persistent_id(("chip", k.index())))
            .collect();
        for (i, (k, bytes)) in kinds.into_iter().enumerate() {
            let active = app.highlight_kind == Some(k);
            let label_font = FontId::new(theme::size::SMALL, egui::FontFamily::Proportional);
            let num_font = FontId::new(theme::size::SMALL, num());
            let label_color = if active { pal.text } else { pal.text_weak };
            let name_g = gfx::text_galley(ui.ctx(), k.label(), &label_font, label_color);
            let size_g = gfx::text_galley(
                ui.ctx(),
                &human_size(bytes),
                &num_font,
                if active {
                    pal.text_weak
                } else {
                    pal.text_faint
                },
            );
            let size = Vec2::new(22.0 + name_g.size().x + 5.0 + size_g.size().x, 22.0);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let stop = gfx::is_stop(ui.ctx(), &ids, i);
            let resp = ui.interact(
                rect,
                ids[i],
                if stop { Sense::click() } else { Sense::CLICK },
            );
            if stop {
                gfx::focus_ring(ui, &resp, 11.0);
            }
            super::hit(k.label(), rect);
            if ui.is_rect_visible(rect) {
                let p = ui.painter_at(rect);
                if active {
                    p.rect(
                        rect,
                        11.0,
                        pal.accent_soft,
                        Stroke::new(1.0_f32, pal.accent),
                        egui::StrokeKind::Middle,
                    );
                } else if gfx::rect_contains_pointer(ui, rect) {
                    p.rect_filled(rect, 11.0, gfx::quiet_fill(&pal));
                }
                p.circle_filled(
                    Pos2::new(rect.left() + 11.0, rect.center().y),
                    3.5,
                    pal.kind_color(k),
                );
                let size_x = rect.left() + 22.0 + name_g.size().x + 5.0;
                p.galley(
                    Pos2::new(rect.left() + 20.0, rect.center().y - name_g.size().y / 2.0),
                    name_g,
                    label_color,
                );
                p.galley(
                    Pos2::new(size_x, rect.center().y - size_g.size().y / 2.0),
                    size_g,
                    if active {
                        pal.text_weak
                    } else {
                        pal.text_faint
                    },
                );
            }
            let pct = if total > 0 {
                bytes as f64 / total as f64 * 100.0
            } else {
                0.0
            };
            let resp = resp
                .on_hover_text(format!(
                    "{} · {} · {:.0}% of all files\ne.g. {}\n{}",
                    k.label(),
                    human_size(bytes),
                    pct,
                    k.examples(),
                    if active {
                        "Click to stop highlighting"
                    } else {
                        "Click to highlight every such file on the map"
                    }
                ))
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if a11y::asking() {
                a11y::toggled(
                    &resp,
                    Role::Button,
                    active,
                    format!("{}, {}", k.label(), human_size(bytes)),
                );
                a11y::described(
                    ui,
                    &resp,
                    format!(
                        "{:.0}% of all files. {}",
                        pct,
                        if active {
                            "Press to stop highlighting"
                        } else {
                            "Press to highlight every such file on the map"
                        }
                    ),
                );
            }
            if resp.clicked() {
                toggle = Some(if active { None } else { Some(k) });
            }
        }
        gfx::one_stop(&ids, true);
    });
    if let Some(t) = toggle {
        app.highlight_kind = t;
        app.dirty = true;
    }
    ui.add_space(4.0);
}

// ---------------------------------------------------------------------------
// Footer

fn footer(ui: &mut egui::Ui, pal: &Palette) {
    ui.add_space(16.0);
    gfx::separator(ui);
    ui.add_space(8.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new("No logs · no history · nothing is written to disk")
                .size(theme::size::SMALL)
                .color(pal.text_faint),
        )
        .wrap(),
    );
    ui.add(
        egui::Label::new(
            egui::RichText::new(
                "Click a folder to zoom in · double-click to open · Space to look · right-click for more. Tab or the arrow keys walk the map without a mouse.",
            )
            .size(theme::size::SMALL)
            .color(pal.text_faint),
        )
        .wrap(),
    );
    ui.add_space(2.0);
    ui.add(egui::Label::new(
        egui::RichText::new(format!("snout {VERSION}"))
            .size(theme::size::CAPTION)
            .color(pal.text_faint),
    ));
}

// ---------------------------------------------------------------------------

/// The title of a group of rows ("Favorites"), with air above it.
fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(10.0);
    gfx::section_header(ui, title);
}
