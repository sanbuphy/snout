//! Hand-drawn vector icons and small painting helpers. Everything is painted
//! with primitives — lines, circles, polygons — so it stays crisp at any
//! scale and needs no icon font.

use eframe::egui;
use egui::{Color32, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Vec2};

use crate::theme::{palette_for, semibold, Palette};
use crate::treemap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Back,
    Forward,
    Up,
    Search,
    Folder,
    Trash,
    Refresh,
    Close,
    Settings,
    List,
    Sun,
    Moon,
    Locate,
    Eye,
    Disk,
    Copy,
}

fn pts(c: Pos2, h: f32, v: &[(f32, f32)]) -> Vec<Pos2> {
    v.iter()
        .map(|&(x, y)| c + Vec2::new(x * h, y * h))
        .collect()
}

fn polyline(p: &Painter, c: Pos2, h: f32, v: &[(f32, f32)], w: f32, color: Color32) {
    p.add(Shape::line(pts(c, h, v), Stroke::new(w, color)));
}

fn polygon(p: &Painter, c: Pos2, h: f32, v: &[(f32, f32)], color: Color32) {
    p.add(Shape::convex_polygon(pts(c, h, v), color, Stroke::NONE));
}

/// Points on a circle arc from angle `a0` to `a1` (radians), inclusive.
fn arc(c: Pos2, r: f32, a0: f32, a1: f32, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            c + Vec2::new(a.cos() * r, a.sin() * r)
        })
        .collect()
}

/// Paint `icon` centered at `center`, `size` points wide.
pub fn icon(p: &Painter, i: Icon, center: Pos2, size: f32, color: Color32) {
    let h = size * 0.5;
    let w = (size * 0.11).clamp(1.2, 2.2);
    let c = center;
    match i {
        Icon::Back => polyline(
            p,
            c,
            h,
            &[(-0.12, -0.6), (-0.66, 0.0), (-0.12, 0.6)],
            w,
            color,
        ),
        Icon::Forward => polyline(p, c, h, &[(0.12, -0.6), (0.66, 0.0), (0.12, 0.6)], w, color),
        Icon::Up => {
            polyline(p, c, h, &[(0.0, 0.7), (0.0, -0.7)], w, color);
            polyline(
                p,
                c,
                h,
                &[(-0.58, -0.08), (0.0, -0.68), (0.58, -0.08)],
                w,
                color,
            );
        }
        Icon::Search => {
            let k = c + Vec2::new(-0.16 * h, -0.16 * h);
            p.add(Shape::line(
                arc(k, 0.6 * h, 0.0, std::f32::consts::TAU, 32),
                Stroke::new(w, color),
            ));
            polyline(p, c, h, &[(0.28, 0.28), (0.72, 0.72)], w, color);
        }
        Icon::Close => {
            polyline(p, c, h, &[(-0.52, -0.52), (0.52, 0.52)], w, color);
            polyline(p, c, h, &[(-0.52, 0.52), (0.52, -0.52)], w, color);
        }
        Icon::Folder => polyline(
            p,
            c,
            h,
            &[
                (-0.82, 0.52),
                (-0.82, -0.46),
                (-0.72, -0.56),
                (-0.22, -0.56),
                (-0.08, -0.4),
                (0.72, -0.4),
                (0.82, -0.3),
                (0.82, 0.52),
            ],
            w,
            color,
        ),
        Icon::Trash => {
            polyline(p, c, h, &[(-0.66, -0.5), (0.66, -0.5)], w, color);
            polyline(p, c, h, &[(-0.2, -0.74), (0.2, -0.74)], w, color);
            polyline(
                p,
                c,
                h,
                &[(-0.5, -0.28), (-0.42, 0.72), (0.42, 0.72), (0.5, -0.28)],
                w,
                color,
            );
            polyline(p, c, h, &[(-0.17, -0.06), (-0.15, 0.48)], w * 0.8, color);
            polyline(p, c, h, &[(0.17, -0.06), (0.15, 0.48)], w * 0.8, color);
        }
        Icon::Refresh => {
            // open ring with an arrow head where it ends
            let ring = arc(c, 0.62 * h, -2.2, 2.6, 30);
            p.add(Shape::line(ring, Stroke::new(w, color)));
            let tip = c + Vec2::new(2.6f32.cos() * 0.62 * h, 2.6f32.sin() * 0.62 * h);
            polygon(
                p,
                tip,
                h * 0.26,
                &[(-0.1, 1.1), (1.5, 0.1), (-1.3, -0.5)],
                color,
            );
        }
        // three sliders, the usual "view options" glyph (a cog reads as a
        // sun next to the theme button)
        Icon::Settings => {
            for (y, knob) in [(-0.62, 0.36), (0.0, -0.3), (0.62, 0.12)] {
                polyline(p, c, h, &[(-0.92, y), (knob - 0.3, y)], w, color);
                polyline(p, c, h, &[(knob + 0.3, y), (0.92, y)], w, color);
                p.circle_filled(c + Vec2::new(knob * h, y * h), 0.24 * h, color);
            }
        }
        Icon::List => {
            for (y, len) in [(-0.56, 0.74), (0.0, 0.74), (0.56, 0.74)] {
                p.circle_filled(c + Vec2::new(-0.78 * h, y * h), w * 0.62, color);
                polyline(p, c, h, &[(-0.48, y), (len, y)], w, color);
            }
        }
        Icon::Sun => {
            let ring = arc(c, 0.36 * h, 0.0, std::f32::consts::TAU, 24);
            p.add(Shape::line(ring, Stroke::new(w, color)));
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::new(a.cos(), a.sin());
                polyline(
                    p,
                    c,
                    h,
                    &[(0.56 * d.x, 0.56 * d.y), (0.82 * d.x, 0.82 * d.y)],
                    w,
                    color,
                );
            }
        }
        Icon::Moon => {
            // crescent: outer arc of one circle, inner arc of a second one
            let mut v = Vec::new();
            for pnt in arc(c, 0.74 * h, 0.94, std::f32::consts::TAU - 0.94, 26) {
                v.push(pnt);
            }
            let k = c + Vec2::new(0.42 * h, 0.0);
            for pnt in arc(k, 0.60 * h, std::f32::consts::TAU - 0.92, 0.92, 22) {
                v.push(pnt);
            }
            p.add(Shape::convex_polygon(v, color, Stroke::NONE));
        }
        Icon::Locate => {
            // crosshair
            let ring = arc(c, 0.5 * h, 0.0, std::f32::consts::TAU, 24);
            p.add(Shape::line(ring, Stroke::new(w, color)));
            polyline(p, c, h, &[(0.0, -0.84), (0.0, -0.3)], w, color);
            polyline(p, c, h, &[(0.0, 0.3), (0.0, 0.84)], w, color);
            polyline(p, c, h, &[(-0.84, 0.0), (-0.3, 0.0)], w, color);
            polyline(p, c, h, &[(0.3, 0.0), (0.84, 0.0)], w, color);
            p.circle_filled(c, w * 0.6, color);
        }
        Icon::Eye => {
            // lens outline with a pupil
            let mut v = Vec::new();
            for i in 0..=20 {
                let t = i as f32 / 20.0;
                let x = -0.82 + 1.64 * t;
                let y = -0.5 * (std::f32::consts::PI * (t - 0.5)).sin() * 0.72;
                v.push(c + Vec2::new(x * h, y * h));
            }
            for i in (0..=20).rev() {
                let t = i as f32 / 20.0;
                let x = -0.82 + 1.64 * t;
                let y = 0.5 * (std::f32::consts::PI * (t - 0.5)).sin() * 0.72;
                v.push(c + Vec2::new(x * h, y * h));
            }
            p.add(Shape::closed_line(v, Stroke::new(w, color)));
            p.circle_stroke(c, 0.26 * h, Stroke::new(w, color));
        }
        Icon::Disk => {
            let r = Rect::from_center_size(c, Vec2::new(1.7 * h, 1.15 * h));
            // a rounded drive: body + status light
            p.rect_stroke(r, 2.5, Stroke::new(w, color));
            p.circle_filled(
                Pos2::new(r.right() - 0.42 * h, r.center().y),
                w * 0.55,
                color,
            );
        }
        Icon::Copy => {
            // two overlapping sheets: the back one is open toward the front
            polyline(p, c, h, &[(0.85, -0.95), (0.85, -0.3)], w, color);
            polyline(p, c, h, &[(0.2, -0.95), (0.85, -0.95)], w, color);
            let f = Rect::from_center_size(
                c + Vec2::new(-0.25 * h, 0.25 * h),
                Vec2::new(1.1 * h, 1.3 * h),
            );
            p.rect_stroke(f, 2.0, Stroke::new(w, color));
        }
    }
}

/// Text cut with an ellipsis so it fits `max_w` points (binary search on the
/// character count). `None` when not even a few characters fit.
pub fn fit_text(
    ctx: &egui::Context,
    text: &str,
    font: FontId,
    color: Color32,
    max_w: f32,
) -> Option<std::sync::Arc<egui::Galley>> {
    if text.is_empty() || max_w < 8.0 {
        return None;
    }
    let g = text_galley(ctx, text, &font, color);
    if g.size().x <= max_w {
        return Some(g);
    }
    let n = text.chars().count();
    let mut lo = 0usize; // leading characters kept by a candidate that fits
    let mut hi = n; // kept by one that does not
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if text_galley(ctx, &middle_cut(text, mid), &font, color)
            .size()
            .x
            <= max_w
        {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if lo == 0 {
        return None;
    }
    Some(text_galley(ctx, &middle_cut(text, lo), &font, color))
}

/// How many characters to keep at the end of a name that gets cut in the
/// middle: enough to keep a file extension, otherwise a third, 1..=14.
fn tail_len(text: &str) -> usize {
    let n = text.chars().count();
    let ext = text
        .rfind('.')
        .filter(|&i| i > 0 && n - i <= 17)
        .map_or(0, |i| n - i);
    (n / 3).clamp(1, 14).max(ext)
}

/// `text` cut in the middle: its first `head` characters, an ellipsis, then
/// the last `tail_len` ones. The end of a name tells names apart better than
/// yet another shared prefix.
pub fn middle_cut(text: &str, head: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let tail = tail_len(text).min(n.saturating_sub(head).saturating_sub(1));
    let mut s: String = chars[..head.min(n)].iter().collect();
    s.push('\u{2026}');
    s.extend(chars[n - tail..].iter());
    s
}

/// Single-line text layout with explicit font and color.
pub fn text_galley(
    ctx: &egui::Context,
    text: &str,
    font: &FontId,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    ctx.fonts(|f| {
        f.layout_job(egui::text::LayoutJob::simple_singleline(
            text.to_owned(),
            font.clone(),
            color,
        ))
    })
}

/// The app mark: a miniature squarified treemap (the output of the very
/// algorithm the app is built on) on a dark rounded tile.
pub fn draw_logo(p: &Painter, rect: Rect, rounding: f32, pal: &Palette) {
    let bg = Color32::from_rgb(0x16, 0x17, 0x1C);
    p.rect_filled(rect, rounding, bg);
    p.rect_stroke(
        rect,
        rounding,
        Stroke::new(1.0_f32, Color32::from_white_alpha(26)),
    );
    let inner = rect.shrink(rect.width() * 0.13);
    let weights = [36.0, 21.0, 15.0, 12.0, 9.0, 7.0];
    let layout = treemap::squarify(
        &weights,
        treemap::Rect {
            x: inner.min.x,
            y: inner.min.y,
            w: inner.width(),
            h: inner.height(),
        },
    );
    let gap = rect.width() * 0.022;
    let colors = [
        pal.kind[crate::kind::Kind::Video.index()],
        pal.kind[crate::kind::Kind::Image.index()],
        pal.kind[crate::kind::Kind::Audio.index()],
        pal.kind[crate::kind::Kind::Archive.index()],
        pal.kind[crate::kind::Kind::Document.index()],
        pal.kind[crate::kind::Kind::Code.index()],
    ];
    for (k, r) in layout.iter().enumerate() {
        let rr = Rect::from_min_size(
            Pos2::new(r.x + gap * 0.5, r.y + gap * 0.5),
            Vec2::new((r.w - gap).max(0.0), (r.h - gap).max(0.0)),
        );
        p.rect_filled(rr, rounding * 0.3, colors[k % colors.len()]);
    }
}

/// A square, borderless button holding one icon.
pub fn icon_button(ui: &mut egui::Ui, i: Icon, enabled: bool, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(30.0, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let pal = palette_for(ui.visuals().dark_mode);
        let mut p = ui.painter_at(rect);
        if !enabled {
            p.set_opacity(0.32);
        }
        let v = ui.style().interact(&resp);
        if enabled && resp.is_pointer_button_down_on() {
            p.rect_filled(rect, 6.0, v.bg_fill);
        } else if enabled && resp.hovered() {
            p.rect_filled(rect, 6.0, v.weak_bg_fill);
        }
        icon(&p, i, rect.center(), 17.0, pal.text);
        p.set_opacity(1.0);
    }
    resp.on_hover_text(tooltip)
}

/// A filled, borderless button with its own hover / pressed colors.
pub fn filled_button(ui: &mut egui::Ui, label: &str, look: ButtonLook) -> Response {
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::new(13.5, semibold()), look.text);
    let size = galley.size() + Vec2::new(26.0, 12.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if resp.is_pointer_button_down_on() {
            look.active
        } else if resp.hovered() {
            look.hover
        } else {
            look.fill
        };
        ui.painter().rect(rect, 7.0, fill, Stroke::NONE);
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, look.text);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Colors of a filled button.
#[derive(Clone, Copy)]
pub struct ButtonLook {
    pub fill: Color32,
    pub hover: Color32,
    pub active: Color32,
    pub text: Color32,
}

/// The one prominent button on screen (Scan): filled with the accent color.
pub fn primary_button(ui: &mut egui::Ui, label: &str) -> Response {
    let pal = palette_for(ui.visuals().dark_mode);
    filled_button(
        ui,
        label,
        ButtonLook {
            fill: pal.accent,
            hover: pal.accent_hover,
            active: pal.accent_active,
            text: pal.on_accent,
        },
    )
}

/// The destructive button (Move to Trash).
pub fn danger_button(ui: &mut egui::Ui, label: &str) -> Response {
    let pal = palette_for(ui.visuals().dark_mode);
    filled_button(
        ui,
        label,
        ButtonLook {
            fill: pal.danger,
            hover: lighten(pal.danger),
            active: pal.danger.linear_multiply(0.8),
            text: Color32::WHITE,
        },
    )
}

/// 10% toward white.
pub fn lighten(c: Color32) -> Color32 {
    let f = |v: u8| (v as u16 + (255 - v as u16) / 10) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// Small-caps section title with a hairline running to the right edge.
pub fn section_header(ui: &mut egui::Ui, title: &str) {
    let pal = palette_for(ui.visuals().dark_mode);
    let galley = ui.painter().layout_no_wrap(
        title.to_uppercase(),
        FontId::new(11.0, semibold()),
        pal.text_faint,
    );
    let h = galley.size().y + 8.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    ui.painter().galley(
        Pos2::new(rect.min.x + 2.0, rect.center().y - galley.size().y / 2.0),
        galley,
        pal.text_faint,
    );
    let text_w = ui.fonts(|f| {
        f.layout_no_wrap(
            title.to_uppercase(),
            FontId::new(11.0, semibold()),
            pal.text_faint,
        )
        .size()
        .x
    });
    let x0 = rect.min.x + 2.0 + text_w + 8.0;
    ui.painter().hline(
        x0..=rect.right(),
        rect.center().y,
        Stroke::new(1.0_f32, pal.border),
    );
}

/// Frame of a sidebar card.
pub fn card(ui: &egui::Ui) -> egui::Frame {
    let pal = palette_for(ui.visuals().dark_mode);
    egui::Frame::none()
        .fill(pal.card)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
}

/// Rounded usage bar (volume used / total), colored by how full it is.
pub fn usage_bar(ui: &mut egui::Ui, frac: f32, width: f32) -> Response {
    let pal = palette_for(ui.visuals().dark_mode);
    let frac = frac.clamp(0.0, 1.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 6.0), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, pal.border);
    if frac > 0.0 {
        let color = if frac >= 0.92 {
            pal.danger
        } else if frac >= 0.8 {
            pal.warning
        } else {
            pal.success
        };
        let fill = Rect::from_min_size(
            rect.min,
            Vec2::new((rect.width() * frac).max(6.0), rect.height()),
        );
        ui.painter().rect_filled(fill, 3.0, color);
    }
    resp
}

// ---------------------------------------------------------------------------
// Canvas tooltip

/// One line of a tooltip.
pub struct Tip {
    lines: Vec<TipLine>,
}

struct TipLine {
    text: String,
    size: f32,
    weight: TipWeight,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TipWeight {
    Regular,
    SemiBold,
    Mono,
}

impl Tip {
    pub fn new() -> Self {
        Self { lines: Vec::new() }
    }

    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.push(text, 13.0, TipWeight::SemiBold);
        self
    }

    pub fn row(mut self, text: impl Into<String>) -> Self {
        self.push(text, 12.0, TipWeight::Regular);
        self
    }

    pub fn dim(mut self, text: impl Into<String>) -> Self {
        self.push(text, 11.5, TipWeight::Regular);
        self
    }

    pub fn mono(mut self, text: impl Into<String>) -> Self {
        self.push(text, 11.5, TipWeight::Mono);
        self
    }

    fn push(&mut self, text: impl Into<String>, size: f32, weight: TipWeight) {
        self.lines.push(TipLine {
            text: text.into(),
            size,
            weight,
        });
    }

    /// Paint the tooltip next to `anchor`, kept inside `bounds`.
    pub fn paint(self, ctx: &egui::Context, painter: &Painter, anchor: Pos2, bounds: Rect) {
        let pal = palette_for(ctx.style().visuals.dark_mode);
        let mut galleys = Vec::new();
        let mut w = 0.0f32;
        let mut h = 0.0f32;
        for line in &self.lines {
            let color = match line.weight {
                TipWeight::SemiBold => pal.text,
                TipWeight::Regular => pal.text_weak,
                TipWeight::Mono => pal.text,
            };
            let family = match line.weight {
                TipWeight::SemiBold => semibold(),
                TipWeight::Regular => egui::FontFamily::Proportional,
                TipWeight::Mono => egui::FontFamily::Monospace,
            };
            let g = ctx.fonts(|f| {
                f.layout_job(egui::text::LayoutJob::simple_singleline(
                    line.text.clone(),
                    FontId::new(line.size, family),
                    color,
                ))
            });
            w = w.max(g.size().x);
            h += g.size().y + 3.0;
            galleys.push(g);
        }
        let pad = 10.0;
        let size = Vec2::new(w + pad * 2.0, h + pad * 2.0 - 3.0);
        let mut origin = anchor + Vec2::new(16.0, 18.0);
        if origin.x + size.x > bounds.right() - 2.0 {
            origin.x = anchor.x - size.x - 14.0;
        }
        if origin.y + size.y > bounds.bottom() - 2.0 {
            origin.y = anchor.y - size.y - 14.0;
        }
        let origin = Pos2::new(
            origin.x.max(bounds.left() + 2.0),
            origin.y.max(bounds.top() + 2.0),
        );
        let rect = Rect::from_min_size(origin, size);
        // soft shadow, then the card
        let sh = rect.translate(Vec2::new(0.0, 6.0));
        painter.rect_filled(
            sh,
            9.0,
            Color32::from_black_alpha(if pal.dark { 90 } else { 34 }),
        );
        painter.rect_filled(rect, 8.0, pal.panel);
        painter.rect_stroke(rect, 8.0, Stroke::new(1.0_f32, pal.border_strong));
        let mut y = rect.min.y + pad;
        for g in &galleys {
            painter.galley(
                Pos2::new(rect.min.x + pad, y),
                g.clone(),
                Color32::PLACEHOLDER,
            );
            y += g.size().y + 3.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_cut_keeps_the_end_and_the_extension() {
        assert_eq!(
            middle_cut("macbook-2025-08-10.sparseimage", 9),
            "macbook-2….sparseimage"
        );
        assert_eq!(
            middle_cut("Photos Library.photoslibrary", 7),
            "Photos ….photoslibrary"
        );
    }

    #[test]
    fn middle_cut_without_an_extension_keeps_a_third() {
        assert_eq!(middle_cut("Screen Recordings", 6), "Screen…dings");
        assert_eq!(middle_cut("Screen Recordings", 17), "Screen Recordings…");
        // a dot late in the name is not an extension
        assert_eq!(tail_len("a.verylongextensionname"), 7);
    }
}
