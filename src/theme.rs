//! Look & feel: two palettes (dark / light), the widget style built from
//! them, and font setup.
//!
//! Typography is [Inter] (embedded, SIL OFL — see `assets/fonts/OFL-Inter.txt`)
//! for Latin/Greek/Cyrillic. Scripts outside that range (Chinese, Japanese,
//! Korean…) fall back to a system font that is loaded from disk *only when a
//! scanned name actually needs it*, so a Latin-only disk never pays for a
//! 25–55 MB CJK font.
//!
//! [Inter]: https://rsms.me/inter/

use eframe::egui;
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle};

use crate::kind::{Kind, COUNT};

const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter_400Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter_600SemiBold.ttf");

pub const FAMILY_SEMIBOLD: &str = "snout-semibold";

pub fn semibold() -> FontFamily {
    FontFamily::Name(FAMILY_SEMIBOLD.into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Dark,
    Light,
}

impl ThemeMode {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "system" | "auto" => Some(ThemeMode::System),
            "dark" => Some(ThemeMode::Dark),
            "light" => Some(ThemeMode::Light),
            _ => None,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            ThemeMode::System => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::System,
        }
    }
}

// ---------------------------------------------------------------------------
// Palette

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub panel: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub field: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_weak: Color32,
    pub text_faint: Color32,
    /// primary button fill, and the text drawn on it
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_active: Color32,
    pub on_accent: Color32,
    /// soft tint for selection / hover of selected rows
    pub accent_soft: Color32,
    pub link: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub warning: Color32,

    // canvas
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

const fn palette(dark: bool) -> Palette {
    let (panel, card, card_hover, field, border, border_strong, text, text_weak, text_faint) =
        if dark {
            (
                Color32::from_rgb(0x1B, 0x1C, 0x21),
                Color32::from_rgb(0x20, 0x22, 0x29),
                Color32::from_rgb(0x26, 0x28, 0x31),
                Color32::from_rgb(0x11, 0x12, 0x17),
                Color32::from_rgb(0x2B, 0x2D, 0x35),
                Color32::from_rgb(0x3A, 0x3D, 0x47),
                Color32::from_rgb(0xE7, 0xE8, 0xEC),
                Color32::from_rgb(0xA0, 0xA3, 0xAE),
                Color32::from_rgb(0x7A, 0x7E, 0x8A),
            )
        } else {
            (
                Color32::from_rgb(0xFF, 0xFF, 0xFF),
                Color32::from_rgb(0xF0, 0xF1, 0xF5),
                Color32::from_rgb(0xE7, 0xE9, 0xEF),
                Color32::from_rgb(0xFF, 0xFF, 0xFF),
                Color32::from_rgb(0xDD, 0xDF, 0xE5),
                Color32::from_rgb(0xC5, 0xC9, 0xD2),
                Color32::from_rgb(0x1B, 0x1D, 0x23),
                Color32::from_rgb(0x5B, 0x60, 0x70),
                Color32::from_rgb(0x76, 0x7B, 0x89),
            )
        };
    let (accent, on_accent, link, danger, success, warning) = if dark {
        (
            Color32::from_rgb(0xF2, 0xF3, 0xF5),
            Color32::from_rgb(0x14, 0x15, 0x19),
            Color32::from_rgb(0x8A, 0xB4, 0xF8),
            Color32::from_rgb(0xFF, 0x6B, 0x6B),
            Color32::from_rgb(0x3D, 0xD6, 0x8C),
            Color32::from_rgb(0xFF, 0xB4, 0x54),
        )
    } else {
        (
            Color32::from_rgb(0x1B, 0x1D, 0x23),
            Color32::from_rgb(0xFF, 0xFF, 0xFF),
            Color32::from_rgb(0x1F, 0x6F, 0xEB),
            Color32::from_rgb(0xD9, 0x36, 0x3E),
            Color32::from_rgb(0x1A, 0x9E, 0x5C),
            Color32::from_rgb(0xB4, 0x6A, 0x00),
        )
    };
    let (accent_hover, accent_active) = if dark {
        (
            Color32::from_rgb(0xE0, 0xE2, 0xE7),
            Color32::from_rgb(0xCF, 0xD2, 0xD9),
        )
    } else {
        (
            Color32::from_rgb(0x2E, 0x31, 0x3A),
            Color32::from_rgb(0x3C, 0x40, 0x4C),
        )
    };
    let accent_soft = if dark {
        Color32::from_rgba_premultiplied(22, 22, 22, 22)
    } else {
        Color32::from_black_alpha(16)
    };
    let kind = if dark {
        [
            Color32::from_rgb(0xA7, 0x8B, 0xFA), // Video
            Color32::from_rgb(0x2D, 0xD4, 0xBF), // Image
            Color32::from_rgb(0xF4, 0x72, 0xB6), // Audio
            Color32::from_rgb(0xFB, 0x92, 0x3C), // Archive
            Color32::from_rgb(0x4A, 0xDE, 0x80), // Document
            Color32::from_rgb(0x60, 0xA5, 0xFA), // Code
            Color32::from_rgb(0xFA, 0xCC, 0x15), // Data
            Color32::from_rgb(0xF8, 0x71, 0x71), // App
            Color32::from_rgb(0xA3, 0xE6, 0x35), // Font
            Color32::from_rgb(0x94, 0xA3, 0xB8), // Other
        ]
    } else {
        [
            Color32::from_rgb(0x7C, 0x3A, 0xED),
            Color32::from_rgb(0x0D, 0x94, 0x88),
            Color32::from_rgb(0xDB, 0x27, 0x77),
            Color32::from_rgb(0xEA, 0x58, 0x0C),
            Color32::from_rgb(0x16, 0xA3, 0x4A),
            Color32::from_rgb(0x25, 0x63, 0xEB),
            Color32::from_rgb(0xCA, 0x8A, 0x04),
            Color32::from_rgb(0xDC, 0x26, 0x26),
            Color32::from_rgb(0x65, 0xA3, 0x0D),
            Color32::from_rgb(0x64, 0x74, 0x8B),
        ]
    };
    let (canvas, folder, folder_header, small_items, small_dots, free_hatch, free_text) = if dark {
        (
            Color32::from_rgb(0x0E, 0x0F, 0x12),
            Color32::from_rgb(0x22, 0x24, 0x2B),
            Color32::from_black_alpha(120),
            Color32::from_rgb(0x1A, 0x1B, 0x20),
            Color32::from_rgb(0x36, 0x38, 0x40),
            Color32::from_rgb(0x27, 0x29, 0x30),
            Color32::from_rgb(0x5E, 0x62, 0x6D),
        )
    } else {
        (
            Color32::from_rgb(0xE6, 0xE7, 0xEC),
            Color32::from_rgb(0xD3, 0xD5, 0xDC),
            Color32::from_rgba_premultiplied(190, 190, 190, 190),
            Color32::from_rgb(0xCF, 0xD1, 0xD9),
            Color32::from_rgb(0xB0, 0xB4, 0xBF),
            Color32::from_rgb(0xC8, 0xCB, 0xD4),
            Color32::from_rgb(0x7A, 0x7F, 0x8C),
        )
    };
    Palette {
        dark,
        panel,
        card,
        card_hover,
        field,
        border,
        border_strong,
        text,
        text_weak,
        text_faint,
        accent,
        accent_hover,
        accent_active,
        on_accent,
        accent_soft,
        link,
        danger,
        success,
        warning,
        canvas,
        folder,
        folder_header,
        small_items,
        small_dots,
        free_hatch,
        free_text,
        hover_ring: if dark {
            Color32::from_rgba_premultiplied(235, 235, 235, 235)
        } else {
            Color32::from_black_alpha(200)
        },
        focus_ring: if dark {
            Color32::WHITE
        } else {
            Color32::from_rgb(0x10, 0x11, 0x14)
        },
        dim: if dark {
            Color32::from_black_alpha(130)
        } else {
            Color32::from_rgba_premultiplied(170, 170, 170, 170)
        },
        kind,
    }
}

pub fn palette_for(dark: bool) -> &'static Palette {
    static DARK: Palette = palette(true);
    static LIGHT: Palette = palette(false);
    if dark {
        &DARK
    } else {
        &LIGHT
    }
}

impl Palette {
    pub fn kind_color(&self, k: Kind) -> Color32 {
        self.kind[k.index()]
    }

    /// Readable text color for a filled tile of the given color.
    pub fn text_on(fill: Color32) -> Color32 {
        let l = 0.299 * fill.r() as f32 + 0.587 * fill.g() as f32 + 0.114 * fill.b() as f32;
        if l > 128.0 {
            Color32::from_rgb(20, 20, 24)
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

// ---------------------------------------------------------------------------
// Widget style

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
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_rounding = egui::Rounding::same(10.0);
    v.menu_rounding = egui::Rounding::same(8.0);
    v.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 14.0),
        blur: 32.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if dark { 150 } else { 55 }),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 18.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if dark { 160 } else { 60 }),
    };
    v.selection.bg_fill = if dark {
        Color32::from_rgba_premultiplied(40, 40, 40, 40)
    } else {
        Color32::from_black_alpha(28)
    };
    v.selection.stroke = Stroke::new(1.0_f32, p.text_weak);
    v.hyperlink_color = p.link;
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.danger;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);

    for (w, bg, bg_hover, bg_active) in [
        (
            &mut v.widgets.noninteractive,
            p.card,
            p.card_hover,
            p.card_hover,
        ),
        (
            &mut v.widgets.inactive,
            p.card,
            p.card_hover,
            p.border_strong,
        ),
        (
            &mut v.widgets.hovered,
            p.card_hover,
            p.card_hover,
            p.border_strong,
        ),
        (
            &mut v.widgets.active,
            p.border_strong,
            p.border_strong,
            p.border_strong,
        ),
    ] {
        w.rounding = egui::Rounding::same(6.0);
        w.weak_bg_fill = bg;
        w.bg_fill = bg_hover;
        w.bg_stroke = Stroke::new(1.0_f32, p.border);
        w.fg_stroke = Stroke::new(1.0_f32, p.text);
        let _ = bg_active;
    }
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.active.weak_bg_fill = if dark {
        Color32::from_rgba_premultiplied(30, 30, 30, 30)
    } else {
        Color32::from_black_alpha(24)
    };
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    ctx.set_visuals(v);

    let mut style = (*ctx.style()).clone();
    let regular = FontFamily::Proportional;
    style.text_styles = [
        (TextStyle::Small, FontId::new(11.5, regular.clone())),
        (TextStyle::Body, FontId::new(13.5, regular.clone())),
        (TextStyle::Button, FontId::new(13.5, regular.clone())),
        (TextStyle::Heading, FontId::new(17.0, semibold())),
        (
            TextStyle::Monospace,
            FontId::new(12.0, FontFamily::Monospace),
        ),
    ]
    .into_iter()
    .collect();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 5.0);
    style.spacing.interact_size = egui::vec2(32.0, 28.0);
    style.spacing.slider_width = 130.0;
    style.spacing.window_margin = egui::Margin::same(14.0);
    style.spacing.menu_margin = egui::Margin::same(6.0);
    style.spacing.tooltip_width = 360.0;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_inner_margin = 4.0;
    style.spacing.scroll.floating_width = 8.0;
    style.spacing.scroll.bar_width = 10.0;
    ctx.set_style(style);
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

/// (Re)install fonts: the embedded Latin faces plus every fallback the
/// scanned names turned out to need.
pub fn install_fonts(ctx: &egui::Context, needs: &ScriptNeeds) {
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert("inter".into(), FontData::from_static(INTER_REGULAR));
    fonts.font_data.insert(
        "inter-semibold".into(),
        FontData::from_static(INTER_SEMIBOLD),
    );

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
        match std::fs::read(path) {
            Ok(bytes) => {
                fonts
                    .font_data
                    .insert(name.clone(), FontData::from_owned(bytes));
            }
            Err(_) => continue,
        }
    }

    // every family: Latin first, then the system fallbacks, then egui's own
    let mut order = |family: FontFamily, lead: Vec<String>| {
        let mut names = lead;
        for (name, _) in &fallbacks {
            names.push(name.clone());
        }
        fonts.families.insert(family, names);
    };
    let emoji = |names: &mut Vec<String>| {
        names.push("NotoEmoji-Regular".into());
        names.push("emoji-icon-font".into());
        names.push("Ubuntu-Light".into());
    };
    let mut prop = vec!["inter".into()];
    emoji(&mut prop);
    order(FontFamily::Proportional, prop);
    let mut mono = vec!["Hack".into(), "inter".into()];
    emoji(&mut mono);
    order(FontFamily::Monospace, mono);
    let mut semi = vec!["inter-semibold".into(), "inter".into()];
    emoji(&mut semi);
    order(FontFamily::Name(FAMILY_SEMIBOLD.into()), semi);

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
    fn theme_mode_parsing_and_cycling() {
        assert_eq!(ThemeMode::parse("Dark"), Some(ThemeMode::Dark));
        assert_eq!(ThemeMode::parse(" auto "), Some(ThemeMode::System));
        assert_eq!(ThemeMode::parse("nope"), None);
        assert_eq!(ThemeMode::System.cycle(), ThemeMode::Dark);
        assert_eq!(ThemeMode::Light.cycle(), ThemeMode::System);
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
}
