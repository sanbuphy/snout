//! Left panel: scan controls, location cards and the largest files; also
//! the file-type legend that runs along under the map.

use eframe::egui;
use egui::{Pos2, RichText, Sense, Stroke, Vec2};

use crate::fmtutil::{human_count, human_size};
use crate::gfx::{self, Icon};
use crate::kind::Kind;
use crate::theme::{palette_for, semibold, Palette};

use super::{App, MenuState, Root, RootStatus, VERSION};

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let pal = *palette_for(ui.visuals().dark_mode);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(12.0);
            scan_controls(ui, app, &pal);
            notices(ui, app, &pal);
            ui.add_space(16.0);
            locations(ui, app, &pal);
            if !app.top_files.is_empty() {
                ui.add_space(16.0);
                largest_files(ui, app, &pal);
            }
            footer(ui, &pal);
            ui.add_space(12.0);
        });
}

fn small(text: impl Into<String>, color: egui::Color32) -> RichText {
    RichText::new(text.into()).size(11.5).color(color)
}

// ---------------------------------------------------------------------------
// Scan controls

fn scan_controls(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    gfx::section_header(ui, "Scan a folder");
    ui.add_space(8.0);
    let resp = ui.add(
        egui::TextEdit::singleline(&mut app.path_input)
            .desired_width(f32::INFINITY)
            .hint_text("~/path/to/folder")
            .margin(Vec2::new(10.0, 7.0))
            .font(egui::TextStyle::Body),
    );
    let enter_in_field =
        ui.input(|i| i.key_pressed(egui::Key::Enter)) && (resp.has_focus() || resp.lost_focus());
    let mut scan = enter_in_field;
    let mut browse = false;
    ui.horizontal(|ui| {
        if gfx::primary_button(ui, "Scan").clicked() {
            scan = true;
        }
        if ui.button("Browse…").clicked() {
            browse = true;
        }
    });
    ui.add_space(4.0);
    // shortcuts to the places people actually clean up
    let home = std::env::var("HOME").unwrap_or_default();
    let quick: [(&str, String); 5] = [
        ("Home", home.clone()),
        ("Downloads", format!("{home}/Downloads")),
        ("Documents", format!("{home}/Documents")),
        ("Applications", "/Applications".into()),
        ("Entire disk", "/".into()),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for (label, path) in &quick {
            if !std::path::Path::new(path).is_dir() {
                continue;
            }
            let pill = egui::Button::new(RichText::new(*label).size(11.5).color(
                if *label == "Entire disk" {
                    pal.warning
                } else {
                    pal.text_weak
                },
            ))
            .fill(pal.card)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .rounding(20.0);
            if ui.add(pill).on_hover_text(path.clone()).clicked() {
                app.add_root(std::path::PathBuf::from(path));
            }
        }
    });
    if scan && !app.path_input.trim().is_empty() {
        app.add_root(std::path::PathBuf::from(app.path_input.trim()));
    }
    if browse {
        app.browse_folder();
    }
}

// ---------------------------------------------------------------------------
// Notices

fn notices(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    let Some((msg, _)) = app.error.clone() else {
        return;
    };
    ui.add_space(10.0);
    let mut dismiss = false;
    egui::Frame::none()
        .fill(pal.danger.linear_multiply(0.14))
        .stroke(Stroke::new(1.0_f32, pal.danger.linear_multiply(0.5)))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(msg).size(12.0).color(pal.danger)).wrap());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    if gfx::icon_button(ui, Icon::Close, true, "Dismiss").clicked() {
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
// Locations

enum LocAction {
    View(u32),
    Rescan(u64),
    Remove(u64),
}

fn locations(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    gfx::section_header(ui, "Locations");
    ui.add_space(8.0);
    let rids: Vec<u64> = app.roots.iter().map(|r| r.rid).collect();
    let mut actions: Vec<LocAction> = Vec::new();
    for rid in rids {
        loc_card(ui, app, rid, pal, &mut actions);
        ui.add_space(6.0);
    }
    for a in actions {
        match a {
            LocAction::View(node) => app.navigate_to(Some(node)),
            LocAction::Rescan(rid) => app.rescan_root(rid),
            LocAction::Remove(rid) => app.remove_root(rid),
        }
    }
}

fn status_text(r: &Root, files: u64) -> String {
    match &r.status {
        RootStatus::Scanning => format!("Scanning · {} files so far", human_count(files)),
        RootStatus::Done { ms, errors } => {
            let mut s = format!("Done in {:.1}s", *ms as f64 / 1000.0);
            if *errors > 0 {
                s.push_str(&format!(" · {} unreadable", human_count(*errors)));
            }
            s
        }
        RootStatus::Cancelled => "Cancelled · partial results".into(),
    }
}

fn loc_card(ui: &mut egui::Ui, app: &App, rid: u64, pal: &Palette, actions: &mut Vec<LocAction>) {
    let Some(r) = app.roots.iter().find(|r| r.rid == rid) else {
        return;
    };
    let n = &app.arena.nodes[r.node as usize];
    let name = r.display_name();
    let size = n.size;
    let files = n.files;
    let dirs = n.dirs;
    let status = status_text(r, files);
    let scanning = matches!(r.status, RootStatus::Scanning);
    let volume = r.volume;
    let full_path = r.path.display().to_string();
    let is_disk = r.volume_root;
    let node = r.node;
    let selected = app.current == Some(node) || app.is_in_subtree(app.current, node);

    let fill = if selected { pal.accent_soft } else { pal.card };
    let stroke = Stroke::new(
        1.0_f32,
        if selected {
            pal.border_strong
        } else {
            pal.border
        },
    );
    let resp = gfx::card(ui).fill(fill).stroke(stroke).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (irect, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
            gfx::icon(
                ui.painter(),
                if is_disk { Icon::Disk } else { Icon::Folder },
                irect.center(),
                15.0,
                if selected { pal.link } else { pal.text_weak },
            );
            let w = ui.available_width();
            let size_g = gfx::text_galley(
                ui.ctx(),
                &human_size(size),
                &egui::FontId::new(13.5, semibold()),
                pal.text,
            );
            let name_w = w - size_g.size().x - 12.0;
            let cy = irect.center().y;
            if let Some(g) = gfx::fit_text(
                ui.ctx(),
                &name,
                egui::FontId::new(13.5, semibold()),
                pal.text,
                name_w.max(40.0),
            ) {
                ui.painter().galley(
                    Pos2::new(ui.cursor().left(), cy - g.size().y / 2.0),
                    g,
                    pal.text,
                );
            }
            ui.add_space(w.max(0.0));
            ui.painter().galley(
                Pos2::new(
                    ui.max_rect().right() - size_g.size().x,
                    cy - size_g.size().y / 2.0,
                ),
                size_g,
                pal.text,
            );
        });
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            if scanning {
                ui.add(egui::Spinner::new().size(11.0));
            }
            let color = if scanning { pal.link } else { pal.text_weak };
            ui.label(small(status, color));
            let mut counts = format!("{} files", human_count(files));
            if dirs > 0 {
                counts.push_str(&format!(" · {} folders", human_count(dirs)));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(small(counts, pal.text_faint));
            });
        });
        if let Some(v) = volume {
            let used = v.total.saturating_sub(v.free);
            let frac = if v.total > 0 {
                used as f64 / v.total as f64
            } else {
                0.0
            };
            ui.horizontal(|ui| {
                gfx::usage_bar(ui, frac as f32, 92.0);
                ui.label(small(
                    format!(
                        "{} used of {} · {:.0}%",
                        human_size(used),
                        human_size(v.total),
                        frac * 100.0
                    ),
                    pal.text_weak,
                ));
            })
            .response
            .on_hover_text(format!("{} free on this volume", human_size(v.free)));
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let w = ui.available_width() - 56.0;
            let g = gfx::fit_text(
                ui.ctx(),
                &full_path,
                egui::FontId::new(10.5, egui::FontFamily::Monospace),
                pal.text_faint,
                w.max(20.0),
            );
            if let Some(g) = g {
                ui.painter().galley(
                    Pos2::new(ui.cursor().left(), ui.cursor().top() + 3.0),
                    g,
                    pal.text_faint,
                );
            }
            ui.add_space(w.max(0.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if gfx::icon_button(ui, Icon::Close, true, "Remove this location").clicked() {
                    actions.push(LocAction::Remove(rid));
                }
                if gfx::icon_button(ui, Icon::Refresh, true, "Rescan this location").clicked() {
                    actions.push(LocAction::Rescan(rid));
                }
            });
        });
    });
    let rect = resp.response.rect;
    let p = ui.painter_at(rect);
    // selection marker on the left edge
    if selected {
        let bar = egui::Rect::from_min_size(
            Pos2::new(rect.left() + 1.0, rect.top() + 10.0),
            Vec2::new(3.0, rect.height() - 20.0),
        );
        p.rect_filled(bar, 1.5, pal.link);
    }
    let click = ui.interact(
        rect,
        ui.make_persistent_id(("location", rid)),
        Sense::click(),
    );
    if click.hovered() && !selected {
        p.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, pal.border_strong));
    }
    if click.clicked() {
        actions.push(LocAction::View(node));
    }
}

// ---------------------------------------------------------------------------
// Largest files

fn largest_files(ui: &mut egui::Ui, app: &mut App, pal: &Palette) {
    gfx::section_header(ui, "Largest files");
    ui.add_space(6.0);
    let w = ui.available_width();
    let rows: Vec<(u32, String, String, u64, Kind)> = app
        .top_files
        .iter()
        .map(|t| (t.node, t.name.clone(), t.path.clone(), t.size, t.kind))
        .collect();
    let mut jump: Vec<u32> = Vec::new();
    let mut menu: Option<MenuState> = None;
    let size_font = egui::FontId::new(12.0, semibold());
    let name_font = egui::FontId::new(12.0, egui::FontFamily::Proportional);
    let dim_font = egui::FontId::new(10.5, egui::FontFamily::Proportional);
    for (i, (node, name, path, size, kind)) in rows.iter().enumerate() {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::click());
        let p = ui.painter_at(rect);
        if ui.rect_contains_pointer(rect) {
            p.rect_filled(rect, 6.0, pal.card_hover);
        }
        let rank = ui.painter().layout_no_wrap(
            format!("{:>2}", i + 1),
            egui::FontId::monospace(10.5),
            pal.text_faint,
        );
        p.galley(
            Pos2::new(rect.left() + 2.0, rect.top() + 4.0),
            rank,
            pal.text_faint,
        );
        p.circle_filled(
            Pos2::new(rect.left() + 24.0, rect.top() + 10.0),
            3.5,
            pal.kind_color(*kind),
        );
        let size_g = gfx::text_galley(ui.ctx(), &human_size(*size), &size_font, pal.text);
        let name_w = rect.width() - 38.0 - size_g.size().x - 20.0;
        if let Some(g) = gfx::fit_text(
            ui.ctx(),
            name,
            name_font.clone(),
            pal.text,
            name_w.max(30.0),
        ) {
            p.galley(Pos2::new(rect.left() + 34.0, rect.top() + 2.0), g, pal.text);
        }
        p.galley(
            Pos2::new(rect.right() - 4.0 - size_g.size().x, rect.top() + 2.0),
            size_g,
            pal.text,
        );
        if let Some(g) = gfx::fit_text(
            ui.ctx(),
            path,
            dim_font.clone(),
            pal.text_faint,
            rect.width() - 40.0,
        ) {
            p.galley(
                Pos2::new(rect.left() + 34.0, rect.top() + 19.0),
                g,
                pal.text_faint,
            );
        }
        let resp = resp.on_hover_text(format!("{name}\n{path}"));
        if resp.clicked() {
            jump.push(*node);
        }
        if resp.secondary_clicked() {
            let pos = resp.hover_pos().unwrap_or_else(|| rect.center());
            menu = Some(MenuState { node: *node, pos });
        }
    }
    if let Some(n) = jump.pop() {
        app.jump_to(n);
    }
    if let Some(m) = menu {
        app.menu = Some(m);
    }
}

// ---------------------------------------------------------------------------
// File types

/// The legend under the map: one chip per file kind, click to highlight every
/// file of that kind. It sits under the map rather than in the sidebar so it
/// stays on screen without scrolling.
pub fn kind_legend(ui: &mut egui::Ui, app: &mut App) {
    let pal = *palette_for(ui.visuals().dark_mode);
    let mut kinds: Vec<(Kind, u64)> = crate::kind::ALL
        .iter()
        .map(|k| (*k, app.kind_bytes[k.index()]))
        .filter(|(_, b)| *b > 0)
        .collect();
    kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
    let total: u64 = kinds.iter().map(|k| k.1).sum();
    let font = egui::FontId::new(11.5, egui::FontFamily::Proportional);
    let mut toggle: Option<Option<Kind>> = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
        for (k, bytes) in kinds {
            let active = app.highlight_kind == Some(k);
            let g = gfx::text_galley(
                ui.ctx(),
                &format!("{}  {}", k.label(), human_size(bytes)),
                &font,
                if active { pal.text } else { pal.text_weak },
            );
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(34.0 + g.size().x, 22.0), Sense::click());
            let p = ui.painter_at(rect);
            if active {
                p.rect_filled(rect, 6.0, pal.accent_soft);
                p.rect_stroke(rect, 6.0, Stroke::new(1.0_f32, pal.accent));
            } else if ui.rect_contains_pointer(rect) {
                p.rect_filled(rect, 6.0, pal.card_hover);
            }
            p.rect_filled(
                egui::Rect::from_center_size(
                    Pos2::new(rect.left() + 13.0, rect.center().y),
                    Vec2::splat(8.0),
                ),
                2.0,
                pal.kind_color(k),
            );
            p.galley(
                Pos2::new(rect.left() + 25.0, rect.center().y - g.size().y / 2.0),
                g,
                pal.text,
            );
            let pct = if total > 0 {
                bytes as f64 / total as f64 * 100.0
            } else {
                0.0
            };
            let resp = resp.on_hover_text(format!(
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
            ));
            if resp.clicked() {
                toggle = Some(if active { None } else { Some(k) });
            }
        }
    });
    if let Some(t) = toggle {
        app.highlight_kind = t;
        app.dirty = true;
    }
}

// ---------------------------------------------------------------------------
// Footer

fn footer(ui: &mut egui::Ui, pal: &Palette) {
    ui.add_space(18.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(
        RichText::new("No logs · no history · leaves no files behind")
            .size(11.0)
            .color(pal.text_faint),
    );
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(
                "Click a folder to zoom in · double-click a file to open it · right-click anything for Finder, Copy path and Trash.",
            )
            .size(11.0)
            .color(pal.text_faint),
        )
        .wrap(),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!("snout {VERSION}"))
            .size(10.5)
            .color(pal.text_faint),
    );
}
