//! Look & feel: the colours, sizes and weights of macOS — read from the system
//! where it lets us (see `platform.rs`), two palettes (dark / light), the
//! widget style built from them, and font setup.
//!
//! Text is set in the system font. macOS ships it as one variable file, so the
//! weights the interface uses are instanced from it at start-up (`fonts.rs`);
//! the embedded Inter faces only step in when that is not possible. Scripts
//! outside Latin, Greek and Cyrillic (Chinese, Japanese, Korean…) fall back to
//! a system font that is loaded from disk *only when a scanned name actually
//! needs it*, so a Latin-only disk never pays for a 25–55 MB CJK font.

use eframe::egui;
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle};

use crate::kind::{Kind, COUNT};
use crate::platform::Accent;

// The fallback, for a Mac whose system font cannot be read: Inter, embedded
// (SIL OFL — see `assets/fonts/OFL-Inter.txt`). https://rsms.me/inter/
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter_400Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter_600SemiBold.ttf");

pub const FAMILY_SEMIBOLD: &str = "snout-semibold";
/// digits of one width, for columns of sizes
pub const FAMILY_NUM: &str = "snout-num";

pub fn semibold() -> FontFamily {
    FontFamily::Name(FAMILY_SEMIBOLD.into())
}

pub fn num() -> FontFamily {
    FontFamily::Name(FAMILY_NUM.into())
}

/// Font sizes of macOS, in points.
pub mod size {
    pub const CAPTION: f32 = 10.0;
    pub const SMALL: f32 = 11.0;
    pub const CALL_OUT: f32 = 12.0;
    pub const BODY: f32 = 13.0;
    pub const TITLE3: f32 = 15.0;
    pub const TITLE1: f32 = 20.0;
}

/// Geometry of a macOS window, in points. The title bar numbers are what AppKit
/// lays out for a window with a toolbar.
pub mod metrics {
    /// the strip at the top: the traffic lights and the toolbar
    pub const TITLE_BAR: f32 = 52.0;
    /// traffic lights: 14 pt circles, the first centred 26 pt from the top and
    /// the left edge, 23 pt apart — nothing else goes left of `TRAFFIC_RIGHT`
    pub const TRAFFIC_RIGHT: f32 = 26.0 + 2.0 * 23.0 + 7.0;
    /// the air left round the content area, which floats on the window
    pub const CONTENT_INSET: f32 = 6.0;
    /// the rounding of the content area's corners
    pub const CONTENT_CORNER: f32 = 12.0;
    /// the strip at the bottom
    pub const STATUS_BAR: f32 = 24.0;
    /// controls, as AppKit sizes them
    pub const CONTROL: f32 = 24.0;
    pub const CONTROL_SMALL: f32 = 20.0;
    /// a row in a source list or a table
    pub const ROW: f32 = 24.0;
    pub const CORNER: f32 = 6.0;
    pub const CORNER_PANEL: f32 = 10.0;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Dark,
    Light,
}

impl ThemeMode {
    pub fn parse(s: &str) -> Option<ThemeMode> {
        match s.trim().to_ascii_lowercase().as_str() {
            "system" | "auto" => Some(ThemeMode::System),
            "dark" => Some(ThemeMode::Dark),
            "light" => Some(ThemeMode::Light),
            _ => None,
        }
    }
}

/// Every colour the interface uses. The names are what macOS calls them.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    /// the content area, and the fill of windows and popovers
    pub panel: Color32,
    /// the sidebar
    pub sidebar: Color32,
    /// a quiet fill: a toolbar item under the pointer, an idle token
    pub card: Color32,
    pub card_hover: Color32,
    /// text fields
    pub field: Color32,
    /// hairlines between parts
    pub border: Color32,
    /// the outline of controls
    pub border_strong: Color32,
    /// label, secondary label, tertiary label
    pub text: Color32,
    pub text_weak: Color32,
    pub text_faint: Color32,
    /// the accent colour: default buttons, switches, the focus ring
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_active: Color32,
    pub on_accent: Color32,
    /// the accent at low alpha: a tint behind something selected
    pub accent_soft: Color32,
    /// a selected row in a table; a selected row in a sidebar (which is neutral)
    pub selected: Color32,
    pub selected_sidebar: Color32,
    pub link: Color32,
    pub danger: Color32,
    pub warning: Color32,
    /// the ring drawn round a search hit
    pub hit: Color32,

    // the map
    pub canvas: Color32,
    /// fill of a folder frame (visible as the gutters between its children)
    pub folder: Color32,
    pub folder_header: Color32,
    pub small_items: Color32,
    pub small_dots: Color32,
    pub free_hatch: Color32,
    pub free_text: Color32,
    pub hover_ring: Color32,
    pub focus_ring: Color32,
    pub dim: Color32,

    pub kind: [Color32; COUNT],
}

/// The standard blue: what the interface wears until the system's accent has
/// been read — and for good on a system that has none.
const DEFAULT_ACCENTS: [Accent; 2] = [
    Accent {
        accent: Color32::from_rgb(0x0A, 0x84, 0xFF),
        selected: Color32::from_rgb(0x00, 0x59, 0xD1),
    },
    Accent {
        accent: Color32::from_rgb(0x00, 0x7A, 0xFF),
        selected: Color32::from_rgb(0x00, 0x64, 0xE1),
    },
];

/// The accent as the system shows it in the `dark` appearance. The accent is
/// read on another thread while the window is being created, so for the first
/// frames this is the standard blue.
fn system_accent(dark: bool) -> Accent {
    crate::platform::accents().map_or(DEFAULT_ACCENTS[usize::from(!dark)], |a| {
        a[usize::from(!dark)]
    })
}

/// White at `alpha`/255, mixed the way the system mixes it: in the scale the
/// display shows. (`Color32::from_white_alpha` goes by linear light, which
/// comes out far brighter than the system's percentage.)
pub fn white(alpha: u8) -> Color32 {
    Color32::from_rgba_premultiplied(alpha, alpha, alpha, alpha)
}

/// Black at `alpha`/255, mixed in the scale the display shows.
pub fn black(alpha: u8) -> Color32 {
    Color32::from_black_alpha(alpha)
}

fn hsv(hue_degrees: f32, s: f32, v: f32) -> Color32 {
    Color32::from(egui::ecolor::Hsva::new(hue_degrees / 360.0, s, v, 1.0))
}

/// Mix `c` towards white (`amount` > 0) or black (`amount` < 0).
fn shade(c: Color32, amount: f32) -> Color32 {
    let (r, g, b) = (c.r() as f32, c.g() as f32, c.b() as f32);
    let to = if amount >= 0.0 { 255.0 } else { 0.0 };
    let t = amount.abs().clamp(0.0, 1.0);
    Color32::from_rgb(
        (r + (to - r) * t).round() as u8,
        (g + (to - g) * t).round() as u8,
        (b + (to - b) * t).round() as u8,
    )
}

/// One kind of file in one appearance: a saturation and a brightness.
type Tone = (f32, f32);

/// One kind of file, in both appearances: the hue by kind, with the tone at
/// which a map full of them stays calm.
struct KindTone {
    hue: f32,
    dark: Tone,
    light: Tone,
}

const KINDS: [KindTone; COUNT] = [
    KindTone {
        hue: 250.0,
        dark: (0.62, 0.86),
        light: (0.52, 0.80),
    }, // Video
    KindTone {
        hue: 175.0,
        dark: (0.60, 0.80),
        light: (0.55, 0.68),
    }, // Image
    KindTone {
        hue: 335.0,
        dark: (0.62, 0.90),
        light: (0.58, 0.86),
    }, // Audio
    KindTone {
        hue: 25.0,
        dark: (0.78, 0.96),
        light: (0.80, 0.95),
    }, // Archive
    KindTone {
        hue: 140.0,
        dark: (0.58, 0.82),
        light: (0.52, 0.74),
    }, // Document
    KindTone {
        hue: 215.0,
        dark: (0.75, 0.96),
        light: (0.68, 0.93),
    }, // Code
    KindTone {
        hue: 45.0,
        dark: (0.80, 0.95),
        light: (0.82, 0.93),
    }, // Data
    KindTone {
        hue: 0.0,
        dark: (0.70, 0.94),
        light: (0.66, 0.92),
    }, // App
    KindTone {
        hue: 85.0,
        dark: (0.60, 0.84),
        light: (0.55, 0.74),
    }, // Font
    KindTone {
        hue: 220.0,
        dark: (0.10, 0.68),
        light: (0.14, 0.60),
    }, // Other
];

fn palette(dark: bool, Accent { accent, selected }: Accent) -> Palette {
    let kind = KINDS.map(|t| {
        let (s, v) = if dark { t.dark } else { t.light };
        hsv(t.hue, s, v)
    });
    let mut p = if dark {
        Palette {
            dark,
            panel: Color32::from_rgb(0x1E, 0x1E, 0x1E),
            sidebar: Color32::from_rgb(0x28, 0x28, 0x28),
            card: white(20),
            card_hover: white(36),
            field: white(18),
            border: white(30),
            border_strong: white(64),
            text: white(217),
            text_weak: white(140),
            text_faint: white(64),
            selected_sidebar: white(40),
            link: Color32::from_rgb(0x40, 0x9C, 0xFF),
            danger: Color32::from_rgb(0xFF, 0x54, 0x4A),
            warning: Color32::from_rgb(0xFF, 0x9F, 0x0A),
            hit: Color32::from_rgb(0xFF, 0xD6, 0x0A),
            canvas: Color32::from_rgb(0x1E, 0x1E, 0x1E),
            folder: Color32::from_rgb(0x2C, 0x2C, 0x2E),
            folder_header: black(84),
            small_items: Color32::from_rgb(0x32, 0x32, 0x34),
            small_dots: Color32::from_rgb(0x5A, 0x5A, 0x60),
            free_hatch: Color32::from_rgb(0x3A, 0x3A, 0x3C),
            free_text: Color32::from_rgb(0x98, 0x98, 0x9D),
            hover_ring: white(235),
            dim: black(130),
            ..blank()
        }
    } else {
        Palette {
            dark,
            panel: Color32::WHITE,
            sidebar: Color32::from_rgb(0xF2, 0xF2, 0xF4),
            card: black(14),
            card_hover: black(26),
            field: Color32::WHITE,
            border: black(26),
            border_strong: black(58),
            text: black(217),
            text_weak: black(128),
            text_faint: black(66),
            selected_sidebar: black(28),
            link: Color32::from_rgb(0x00, 0x66, 0xD6),
            danger: Color32::from_rgb(0xFF, 0x3B, 0x30),
            warning: Color32::from_rgb(0xE8, 0x8B, 0x00),
            hit: Color32::from_rgb(0xD9, 0x86, 0x00),
            canvas: Color32::WHITE,
            folder: Color32::from_rgb(0xE8, 0xE8, 0xEA),
            folder_header: white(150),
            small_items: Color32::from_rgb(0xE2, 0xE2, 0xE6),
            small_dots: Color32::from_rgb(0xB4, 0xB4, 0xBA),
            free_hatch: Color32::from_rgb(0xC8, 0xC8, 0xCC),
            free_text: Color32::from_rgb(0x8E, 0x8E, 0x93),
            hover_ring: black(220),
            dim: black(70),
            ..blank()
        }
    };
    p.accent = accent;
    p.accent_hover = shade(accent, 0.10);
    p.accent_active = shade(accent, -0.14);
    p.on_accent = Color32::WHITE;
    p.accent_soft = accent.gamma_multiply(0.22);
    p.selected = selected;
    p.focus_ring = accent;
    p.kind = kind;
    p
}

const fn blank() -> Palette {
    Palette {
        dark: false,
        panel: Color32::TRANSPARENT,
        sidebar: Color32::TRANSPARENT,
        card: Color32::TRANSPARENT,
        card_hover: Color32::TRANSPARENT,
        field: Color32::TRANSPARENT,
        border: Color32::TRANSPARENT,
        border_strong: Color32::TRANSPARENT,
        text: Color32::TRANSPARENT,
        text_weak: Color32::TRANSPARENT,
        text_faint: Color32::TRANSPARENT,
        accent: Color32::TRANSPARENT,
        accent_hover: Color32::TRANSPARENT,
        accent_active: Color32::TRANSPARENT,
        on_accent: Color32::TRANSPARENT,
        accent_soft: Color32::TRANSPARENT,
        selected: Color32::TRANSPARENT,
        selected_sidebar: Color32::TRANSPARENT,
        link: Color32::TRANSPARENT,
        danger: Color32::TRANSPARENT,
        warning: Color32::TRANSPARENT,
        hit: Color32::TRANSPARENT,
        canvas: Color32::TRANSPARENT,
        folder: Color32::TRANSPARENT,
        folder_header: Color32::TRANSPARENT,
        small_items: Color32::TRANSPARENT,
        small_dots: Color32::TRANSPARENT,
        free_hatch: Color32::TRANSPARENT,
        free_text: Color32::TRANSPARENT,
        hover_ring: Color32::TRANSPARENT,
        focus_ring: Color32::TRANSPARENT,
        dim: Color32::TRANSPARENT,
        kind: [Color32::TRANSPARENT; COUNT],
    }
}

type Kept = std::sync::Mutex<Option<(Accent, &'static Palette)>>;
static KEPT_DARK: Kept = std::sync::Mutex::new(None);
static KEPT_LIGHT: Kept = std::sync::Mutex::new(None);

/// The palette of one appearance, built once per accent colour: the system's
/// accent is read off the main thread and can arrive a frame or two late, and
/// the palette follows it when it does.
pub fn palette_for(dark: bool) -> &'static Palette {
    let accent = system_accent(dark);
    let kept = if dark { &KEPT_DARK } else { &KEPT_LIGHT };
    let mut kept = kept.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((had, palette)) = *kept {
        if had == accent {
            return palette;
        }
    }
    let made: &'static Palette = Box::leak(Box::new(palette(dark, accent)));
    *kept = Some((accent, made));
    made
}

impl Palette {
    pub fn kind_color(&self, k: Kind) -> Color32 {
        self.kind[k.index()]
    }

    /// Text that reads on a tile of `fill`: dark on light tiles, light on dark.
    pub fn text_on(fill: Color32) -> Color32 {
        let l = 0.299 * fill.r() as f32 + 0.587 * fill.g() as f32 + 0.114 * fill.b() as f32;
        if l > 128.0 {
            Color32::from_rgb(20, 20, 22)
        } else {
            Color32::from_rgb(250, 250, 252)
        }
    }
}

/// Dark or light for this frame, following the system when asked to.
pub fn is_dark(ctx: &egui::Context, mode: ThemeMode) -> bool {
    match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => ctx
            .system_theme()
            .map(|t| t == egui::Theme::Dark)
            .unwrap_or(true),
    }
}

/// The style for one frame: everything a stock egui widget draws, set to the
/// system's measures.
pub fn apply_style(ctx: &egui::Context, dark: bool) {
    let p = palette_for(dark);
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.override_text_color = Some(p.text);
    v.window_fill = p.panel;
    v.panel_fill = p.panel;
    v.extreme_bg_color = p.field;
    v.faint_bg_color = p.card;
    v.code_bg_color = p.card;
    v.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.window_rounding = egui::Rounding::same(metrics::CORNER_PANEL);
    v.menu_rounding = egui::Rounding::same(metrics::CORNER);
    // a window's shadow falls below it and spreads far; a menu's does not
    v.window_shadow = shadow(22.0, 48.0, if dark { 170 } else { 55 });
    v.popup_shadow = shadow(8.0, 22.0, if dark { 190 } else { 60 });
    v.selection.bg_fill = p.selected;
    v.selection.stroke = Stroke::new(1.0_f32, p.on_accent);
    v.hyperlink_color = p.link;
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.danger;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);

    for (w, fill, over) in [
        (&mut v.widgets.noninteractive, p.card, p.card_hover),
        (&mut v.widgets.inactive, p.card, p.card_hover),
        (&mut v.widgets.hovered, p.card_hover, p.card_hover),
        (&mut v.widgets.active, p.card_hover, p.card_hover),
    ] {
        w.rounding = egui::Rounding::same(metrics::CORNER);
        w.weak_bg_fill = fill;
        w.bg_fill = over;
        w.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
        w.fg_stroke = Stroke::new(1.0_f32, p.text);
    }
    ctx.set_visuals(v);

    let mut style = (*ctx.style()).clone();
    let regular = FontFamily::Proportional;
    style.text_styles = [
        (TextStyle::Small, FontId::new(size::SMALL, regular.clone())),
        (TextStyle::Body, FontId::new(size::BODY, regular.clone())),
        (TextStyle::Button, FontId::new(size::BODY, regular.clone())),
        (TextStyle::Heading, FontId::new(size::TITLE3, semibold())),
        (
            TextStyle::Monospace,
            FontId::new(size::CALL_OUT, FontFamily::Monospace),
        ),
    ]
    .into_iter()
    .collect();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    // a 24 pt control: a 13 pt line and 4 pt above and below it
    style.spacing.button_padding = egui::vec2(10.0, 4.0);
    style.spacing.interact_size = egui::vec2(32.0, metrics::CONTROL);
    style.spacing.slider_width = 130.0;
    style.spacing.window_margin = egui::Margin::same(16.0);
    style.spacing.menu_margin = egui::Margin::same(5.0);
    style.spacing.tooltip_width = 360.0;
    // the thin bar that appears while scrolling, as on macOS
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_inner_margin = 3.0;
    style.spacing.scroll.floating_width = 9.0;
    style.spacing.scroll.bar_width = 11.0;
    ctx.set_style(style);
}

fn shadow(y: f32, blur: f32, alpha: u8) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: egui::vec2(0.0, y),
        blur,
        spread: 0.0,
        color: black(alpha),
    }
}

// ---------------------------------------------------------------------------
// Fonts

/// Scripts that need a system fallback font, discovered while scanning.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ScriptNeeds {
    pub cjk: bool,
    pub hangul: bool,
}

/// Record which fallback scripts `text` needs. Returns true when something
/// new was needed (and fonts must be reinstalled).
pub fn note_scripts(text: &str, needs: &mut ScriptNeeds) -> bool {
    if text.is_ascii() {
        return false;
    }
    let before = *needs;
    for ch in text.chars() {
        let c = ch as u32;
        let cjk = matches!(c,
            0x3000..=0x303F       // CJK punctuation
            | 0x3040..=0x30FF      // kana
            | 0x3100..=0x312F      // bopomofo
            | 0x3400..=0x4DBF      // ideographs, ext A
            | 0x4E00..=0x9FFF      // ideographs
            | 0xF900..=0xFAFF      // compat ideographs
            | 0xFF00..=0xFFEF      // fullwidth forms
            | 0x20000..=0x323AF    // ideographs, ext B+
        );
        let hangul = matches!(c, 0xAC00..=0xD7AF | 0x1100..=0x11FF | 0x3130..=0x318F);
        if cjk {
            needs.cjk = true;
        }
        if hangul {
            needs.hangul = true;
        }
        if needs.cjk && needs.hangul {
            break;
        }
    }
    *needs != before
}

const CJK_FONTS: &[&str] = &[
    "/System/Library/Fonts/PingFang.ttc",
    "/System/Library/Fonts/Hiragino Sans GB.ttc",
    "/System/Library/Fonts/STHeiti Light.ttc",
    "/System/Library/Fonts/Supplemental/Songti.ttc",
    "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/opentype/source-han-sans/SourceHanSans-Regular.ttc",
    "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    "/usr/share/fonts/truetype/arphic/uming.ttc",
    "C:\\Windows\\Fonts\\msyh.ttc",
    "C:\\Windows\\Fonts\\simhei.ttf",
    "C:\\Windows\\Fonts\\simsun.ttc",
];

const HANGUL_FONTS: &[&str] = &[
    "/System/Library/Fonts/AppleSDGothicNeo.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
    "C:\\Windows\\Fonts\\malgun.ttf",
    "C:\\Windows\\Fonts\\mingliu.ttc",
];

fn first_existing(paths: &[&str]) -> Option<std::path::PathBuf> {
    paths
        .iter()
        .map(std::path::Path::new)
        .find(|p| p.is_file())
        .map(|p| p.to_path_buf())
}

/// (Re)install fonts: the system faces (or the embedded ones when they could
/// not be made) plus every fallback the scanned names turned out to need.
pub fn install_fonts(ctx: &egui::Context, needs: &ScriptNeeds, sys: Option<&crate::fonts::Faces>) {
    let mut fonts = FontDefinitions::default();
    let mut fallbacks: Vec<(String, std::path::PathBuf)> = Vec::new();
    if needs.cjk {
        if let Some(p) = first_existing(CJK_FONTS) {
            fallbacks.push(("cjk".into(), p));
        }
    }
    if needs.hangul {
        if let Some(p) = first_existing(HANGUL_FONTS) {
            if !fallbacks.iter().any(|(_, q)| *q == p) {
                fallbacks.push(("hangul".into(), p));
            }
        }
    }
    for (name, path) in &fallbacks {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.clone(), FontData::from_owned(bytes));
        }
    }

    // every family: its own faces first, then the fallbacks, then egui's own
    // emoji and anything-goes faces
    let mut order = |family: FontFamily, mut lead: Vec<String>| {
        lead.extend(fallbacks.iter().map(|(name, _)| name.clone()));
        lead.push("NotoEmoji-Regular".into());
        lead.push("emoji-icon-font".into());
        lead.push("Ubuntu-Light".into());
        fonts.families.insert(family, lead);
    };
    let named = |name: &str| FontFamily::Name(name.into());

    match sys {
        Some(f) => {
            let mut add = |key: &str, bytes: &[u8]| {
                fonts
                    .font_data
                    .insert(key.into(), FontData::from_owned(bytes.to_vec()));
            };
            add("sf", &f.regular);
            add("sf-semibold", &f.semibold);
            add("sf-tab", &f.regular_tab);
            if let Some(mono) = &f.mono {
                add("sf-mono", mono);
            }
            order(FontFamily::Proportional, vec!["sf".into()]);
            order(
                FontFamily::Monospace,
                if f.mono.is_some() {
                    vec!["sf-mono".into(), "sf".into()]
                } else {
                    vec!["sf".into()]
                },
            );
            order(
                named(FAMILY_SEMIBOLD),
                vec!["sf-semibold".into(), "sf".into()],
            );
            order(named(FAMILY_NUM), vec!["sf-tab".into(), "sf".into()]);
        }
        None => {
            fonts
                .font_data
                .insert("inter".into(), FontData::from_static(INTER_REGULAR));
            fonts.font_data.insert(
                "inter-semibold".into(),
                FontData::from_static(INTER_SEMIBOLD),
            );
            order(FontFamily::Proportional, vec!["inter".into()]);
            order(FontFamily::Monospace, vec!["Hack".into(), "inter".into()]);
            order(
                named(FAMILY_SEMIBOLD),
                vec!["inter-semibold".into(), "inter".into()],
            );
            // Inter's digits are tabular already
            order(named(FAMILY_NUM), vec!["inter".into()]);
            order(named(FAMILY_NUM), vec!["inter".into()]);
        }
    }

    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_detection() {
        let mut n = ScriptNeeds::default();
        assert!(!note_scripts("plain latin é ü ñ", &mut n));
        assert!(note_scripts("日本語 の フォルダ", &mut n));
        assert!(n.cjk && !n.hangul);
        assert!(note_scripts("한국어 폴더", &mut n));
        assert!(n.cjk && n.hangul);
        // nothing new → false
        assert!(!note_scripts("中文", &mut n));
    }

    #[test]
    fn theme_mode_parsing() {
        assert_eq!(ThemeMode::parse("Dark"), Some(ThemeMode::Dark));
        assert_eq!(ThemeMode::parse(" auto "), Some(ThemeMode::System));
        assert_eq!(ThemeMode::parse("nope"), None);
    }

    #[test]
    fn text_contrast_picks_dark_text_on_bright_tiles() {
        for dark in [true, false] {
            let p = palette_for(dark);
            for k in crate::kind::ALL {
                let text = Palette::text_on(p.kind_color(k));
                let fill = p.kind_color(k);
                let luma =
                    |c: Color32| 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
                assert!(
                    (luma(text) - luma(fill)).abs() > 90.0,
                    "{k:?} on dark={dark}: text {text:?} vs fill {fill:?}"
                );
            }
        }
    }

    #[test]
    fn labels_read_on_the_surfaces_they_sit_on() {
        let luma = |c: Color32| 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
        // a (premultiplied) colour composited over a surface
        let over = |fg: Color32, bg: Color32| -> Color32 {
            let rest = 1.0 - fg.a() as f32 / 255.0;
            let mix = |i: usize| (fg[i] as f32 + bg[i] as f32 * rest).min(255.0) as u8;
            Color32::from_rgb(mix(0), mix(1), mix(2))
        };
        for dark in [true, false] {
            let p = palette_for(dark);
            for (name, fg, bg) in [
                ("label on panel", p.text, p.panel),
                ("label on sidebar", p.text, p.sidebar),
                ("secondary on panel", p.text_weak, p.panel),
                ("secondary on sidebar", p.text_weak, p.sidebar),
                ("on accent", p.on_accent, p.accent),
                ("danger on panel", p.danger, p.panel),
            ] {
                let l = luma(over(fg, bg));
                assert!(
                    (l - luma(bg)).abs() > 80.0,
                    "{name} (dark={dark}): {fg:?} on {bg:?}"
                );
            }
        }
    }
}
