//! Look & feel: the colours, sizes and weights of macOS — read from the system
//! where it lets us (see `platform.rs`) — two appearances (dark / light) and
//! the themes of the map (`Style`), the widget style built from them, and
//! font setup.
//!
//! Text is set in the system font. macOS ships it as one variable file, so the
//! weights the interface uses are instanced from it at start-up (`fonts.rs`);
//! the embedded Inter faces only step in when that is not possible. Scripts
//! outside Latin, Greek and Cyrillic (Chinese, Japanese, Korean…) fall back to
//! a system font that is loaded from disk *only when a scanned name actually
//! needs it*, so a Latin-only disk never pays for a 25–55 MB CJK font.

use std::sync::Mutex;

use eframe::egui;
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle};

use crate::kind::{Kind, COUNT};
use crate::platform::Accent;

// The fallback, for a Mac whose system font cannot be read: Inter, embedded
// (SIL OFL — see `assets/fonts/OFL-Inter.txt`). https://rsms.me/inter/
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter_400Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter_600SemiBold.ttf");

/// The embedded face with its digits made one width, for the sizes. Inter's
/// are proportional in the file, as San Francisco's are; made once.
pub(crate) fn inter_tabular() -> &'static [u8] {
    static TABULAR: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    TABULAR.get_or_init(|| {
        crate::fonts::tabular_digits(INTER_REGULAR).unwrap_or_else(|| INTER_REGULAR.to_vec())
    })
}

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
    let to = if amount >= 0.0 {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    blend(c, to, amount.abs().clamp(0.0, 1.0))
}

/// `a`, `t` of the way towards `b`.
fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let mix = |i: usize| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8;
    Color32::from_rgb(mix(0), mix(1), mix(2))
}

/// One kind of file in one appearance: a saturation and a brightness.
type Tone = (f32, f32);

/// One kind of file, in both appearances: the hue by kind, with the tone at
/// which a map full of them stays calm.
#[derive(Clone, Copy)]
struct KindTone {
    hue: f32,
    dark: Tone,
    light: Tone,
}

const fn tone(hue: f32, dark: Tone, light: Tone) -> KindTone {
    KindTone { hue, dark, light }
}

// The tones of the themes: a row per kind of file, in the order of `Kind`.
//
// A row is the colour's hue, and its saturation and brightness *in linear
// light* — the way egui's `Hsva` takes them, not as the colour is on screen,
// where it comes out paler than these numbers suggest. To give a kind of file
// a colour seen elsewhere, convert that colour first. And in a theme of its
// own, keep the ten colours well apart: a map is read by telling one tile
// from the tile beside it (the tests say how far apart).

/// As many colours as there are kinds of file. What the map has always worn.
const SYSTEM: [KindTone; COUNT] = [
    tone(250.0, (0.62, 0.86), (0.52, 0.80)), // Video
    tone(175.0, (0.60, 0.80), (0.55, 0.68)), // Image
    tone(335.0, (0.62, 0.90), (0.58, 0.86)), // Audio
    tone(25.0, (0.78, 0.96), (0.80, 0.95)),  // Archive
    tone(140.0, (0.58, 0.82), (0.52, 0.74)), // Document
    tone(215.0, (0.75, 0.96), (0.68, 0.93)), // Code
    tone(45.0, (0.80, 0.95), (0.82, 0.93)),  // Data
    tone(0.0, (0.70, 0.94), (0.66, 0.92)),   // App
    tone(85.0, (0.60, 0.84), (0.55, 0.74)),  // Font
    tone(220.0, (0.10, 0.68), (0.14, 0.60)), // Other
];

/// The System hues, softened: the same families of colour, each one mixed
/// towards white.
const PASTEL: [KindTone; COUNT] = [
    tone(259.0, (0.38, 0.87), (0.48, 0.74)), // Video
    tone(168.7, (0.40, 0.77), (0.56, 0.63)), // Image
    tone(334.7, (0.38, 0.88), (0.53, 0.83)), // Audio
    tone(23.4, (0.63, 0.95), (0.71, 0.91)),  // Archive
    tone(126.4, (0.29, 0.77), (0.44, 0.69)), // Document
    tone(219.9, (0.44, 0.93), (0.57, 0.84)), // Code
    tone(47.0, (0.66, 0.90), (0.75, 0.83)),  // Data
    tone(4.1, (0.47, 0.91), (0.59, 0.86)),   // App
    tone(82.6, (0.48, 0.84), (0.66, 0.79)),  // Font
    tone(223.1, (0.06, 0.69), (0.14, 0.54)), // Other
];

/// The System hues at full strength: saturated, and no longer lifted
/// towards white.
const VIVID: [KindTone; COUNT] = [
    tone(244.5, (0.81, 0.79), (0.84, 0.67)), // Video
    tone(170.4, (0.95, 0.55), (0.97, 0.43)), // Image
    tone(336.1, (0.83, 0.86), (0.90, 0.78)), // Audio
    tone(20.3, (0.99, 0.99), (0.98, 0.90)),  // Archive
    tone(137.1, (0.91, 0.56), (0.93, 0.42)), // Document
    tone(218.9, (0.95, 0.87), (0.96, 0.74)), // Code
    tone(42.5, (0.95, 0.92), (0.95, 0.86)),  // Data
    tone(0.0, (0.90, 0.88), (0.93, 0.80)),   // App
    tone(91.4, (0.93, 0.64), (0.95, 0.54)),  // Font
    tone(217.1, (0.37, 0.32), (0.33, 0.27)), // Other
];

/// Blues and teals, from sea green to violet-blue.
const OCEAN: [KindTone; COUNT] = [
    tone(243.2, (0.71, 0.90), (0.84, 0.79)), // Video
    tone(169.2, (0.85, 0.54), (0.96, 0.37)), // Image
    tone(227.4, (0.87, 0.88), (0.94, 0.70)), // Audio
    tone(197.7, (0.93, 0.88), (0.99, 0.71)), // Archive
    tone(163.9, (0.88, 0.42), (0.95, 0.27)), // Document
    tone(214.4, (0.90, 0.95), (0.96, 0.78)), // Code
    tone(192.1, (0.74, 0.81), (0.86, 0.68)), // Data
    tone(241.4, (0.80, 0.82), (0.85, 0.65)), // App
    tone(168.9, (0.91, 0.29), (0.96, 0.19)), // Font
    tone(223.3, (0.46, 0.38), (0.59, 0.28)), // Other
];

/// Amber, red and olive, with brown and a warm grey.
const AUTUMN: [KindTone; COUNT] = [
    tone(353.6, (0.86, 0.74), (0.90, 0.58)), // Video
    tone(13.7, (0.88, 0.88), (0.94, 0.74)),  // Image
    tone(331.5, (0.74, 0.57), (0.76, 0.39)), // Audio
    tone(28.4, (0.94, 0.90), (0.97, 0.72)),  // Archive
    tone(80.2, (0.70, 0.48), (0.78, 0.30)),  // Document
    tone(39.2, (0.88, 0.92), (0.95, 0.69)),  // Code
    tone(21.8, (0.74, 0.48), (0.85, 0.30)),  // Data
    tone(1.8, (0.90, 0.82), (0.96, 0.65)),   // App
    tone(79.0, (0.73, 0.34), (0.79, 0.17)),  // Font
    tone(33.6, (0.23, 0.36), (0.35, 0.23)),  // Other
];

/// Violets and magentas, with lilac and mauve.
const BERRY: [KindTone; COUNT] = [
    tone(244.6, (0.77, 0.88), (0.86, 0.74)), // Video
    tone(319.9, (0.86, 0.81), (0.91, 0.63)), // Image
    tone(345.1, (0.87, 0.88), (0.92, 0.71)), // Audio
    tone(279.2, (0.82, 0.80), (0.89, 0.64)), // Archive
    tone(262.9, (0.75, 0.60), (0.85, 0.54)), // Document
    tone(231.1, (0.82, 0.87), (0.89, 0.67)), // Code
    tone(262.4, (0.58, 0.86), (0.70, 0.74)), // Data
    tone(273.8, (0.88, 0.67), (0.95, 0.52)), // App
    tone(266.2, (0.73, 0.43), (0.79, 0.30)), // Font
    tone(251.0, (0.39, 0.39), (0.51, 0.28)), // Other
];

/// Greys only, a step apart: the kinds are told apart by brightness alone.
const GRAPHITE: [KindTone; COUNT] = [
    tone(220.8, (0.18, 0.63), (0.17, 0.16)), // Video
    tone(220.8, (0.17, 0.27), (0.17, 0.44)), // Image
    tone(219.8, (0.19, 0.75), (0.16, 0.11)), // Audio
    tone(220.8, (0.17, 0.42), (0.18, 0.28)), // Archive
    tone(223.6, (0.18, 0.34), (0.18, 0.36)), // Document
    tone(215.5, (0.16, 1.00), (0.14, 0.05)), // Code
    tone(222.0, (0.18, 0.52), (0.17, 0.22)), // Data
    tone(220.8, (0.19, 0.89), (0.16, 0.08)), // App
    tone(219.0, (0.17, 0.20), (0.16, 0.54)), // Font
    tone(220.7, (0.16, 0.15), (0.18, 0.66)), // Other
];

/// How far the map's own surfaces lean towards a theme's tint.
const TINT: f32 = 0.8;

/// A theme: the colours of the map and of the accent. `System` is the one the
/// interface has always worn — the accent set in System Settings, the map in
/// as many colours as there are kinds of file. The others are picked in the
/// `…` menu, and none of them is ever saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    System,
    Pastel,
    Vivid,
    Ocean,
    Autumn,
    Berry,
    Graphite,
}

impl Style {
    pub const ALL: [Style; 7] = [
        Style::System,
        Style::Pastel,
        Style::Vivid,
        Style::Ocean,
        Style::Autumn,
        Style::Berry,
        Style::Graphite,
    ];

    /// Its place in `ALL`.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// What it is called in the menu.
    pub fn name(self) -> &'static str {
        DEFINITIONS[self.index()].name
    }

    /// The theme `s` names — its name, in any case.
    pub fn parse(s: &str) -> Option<Style> {
        let s = s.trim().to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|k| k.name().eq_ignore_ascii_case(&s))
    }

    /// Every theme as `--style` spells it, ` · ` between them: for the message
    /// that says what `--style` takes.
    pub fn keys() -> String {
        Self::ALL
            .iter()
            .map(|s| s.name().to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// What sets it apart — for the tooltip of its swatch.
    pub fn about(self) -> &'static str {
        self.definition().about
    }

    fn definition(self) -> &'static StyleDef {
        &DEFINITIONS[self.index()]
    }
}

/// One theme: the accent it brings (`None`: the system's own), the tone of
/// every kind of file on the map, and the colour the map's own surfaces lean
/// towards (`None`: they stay neutral). Each pair is `[dark, light]`.
struct StyleDef {
    name: &'static str,
    /// what sets the theme apart, as its swatch says in a tooltip
    about: &'static str,
    accent: Option<[Accent; 2]>,
    kinds: [KindTone; COUNT],
    tint: Option<[Color32; 2]>,
}

const DEFINITIONS: [StyleDef; Style::ALL.len()] = [
    StyleDef {
        name: "System",
        about: "The accent set in System Settings, and a colour for every kind of file",
        accent: None,
        kinds: SYSTEM,
        tint: None,
    },
    StyleDef {
        name: "Pastel",
        about: "The System colours, softened",
        accent: None,
        kinds: PASTEL,
        tint: None,
    },
    StyleDef {
        name: "Vivid",
        about: "The System colours, saturated",
        accent: None,
        kinds: VIVID,
        tint: None,
    },
    StyleDef {
        name: "Ocean",
        about: "Blues and teals, on a map that leans to navy",
        accent: Some(DEFAULT_ACCENTS),
        kinds: OCEAN,
        tint: Some([
            Color32::from_rgb(0x18, 0x1D, 0x26),
            Color32::from_rgb(0xF3, 0xF6, 0xFA),
        ]),
    },
    StyleDef {
        name: "Autumn",
        about: "Amber, red and olive, on a map that leans to brown",
        accent: Some([
            Accent {
                accent: Color32::from_rgb(0xFF, 0x9F, 0x0A),
                selected: Color32::from_rgb(0xDB, 0x89, 0x09),
            },
            Accent {
                accent: Color32::from_rgb(0xFF, 0x95, 0x00),
                selected: Color32::from_rgb(0xD9, 0x7C, 0x00),
            },
        ]),
        kinds: AUTUMN,
        tint: Some([
            Color32::from_rgb(0x22, 0x1C, 0x18),
            Color32::from_rgb(0xFB, 0xF6, 0xEF),
        ]),
    },
    StyleDef {
        name: "Berry",
        about: "Violets and magentas, on a map that leans to plum",
        accent: Some([
            Accent {
                accent: Color32::from_rgb(0xBF, 0x5A, 0xF2),
                selected: Color32::from_rgb(0xA4, 0x4D, 0xD0),
            },
            Accent {
                accent: Color32::from_rgb(0xAF, 0x52, 0xDE),
                selected: Color32::from_rgb(0x97, 0x47, 0xBF),
            },
        ]),
        kinds: BERRY,
        tint: Some([
            Color32::from_rgb(0x1E, 0x1A, 0x26),
            Color32::from_rgb(0xFA, 0xF4, 0xFB),
        ]),
    },
    StyleDef {
        name: "Graphite",
        about: "Greys only",
        accent: Some([
            Accent {
                accent: Color32::from_rgb(0x8E, 0x8E, 0x93),
                selected: Color32::from_rgb(0x77, 0x77, 0x7C),
            },
            Accent {
                accent: Color32::from_rgb(0x8A, 0x8A, 0x8F),
                selected: Color32::from_rgb(0x73, 0x73, 0x78),
            },
        ]),
        kinds: GRAPHITE,
        tint: None,
    },
];

fn palette(dark: bool, def: &StyleDef, Accent { accent, selected }: Accent) -> Palette {
    let kind = def.kinds.map(|t| {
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
    // the map's own surfaces lean towards the theme's tint
    if let Some(tint) = def.tint {
        let tint = tint[usize::from(!dark)];
        for surface in [
            &mut p.canvas,
            &mut p.folder,
            &mut p.small_items,
            &mut p.free_hatch,
        ] {
            *surface = blend(*surface, tint, TINT);
        }
    }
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

/// The palettes made so far: a slot per theme and appearance, each holding the
/// palette for the accent it was last asked with. The system's accent is read
/// off the main thread and can arrive a frame or two late, and the palettes
/// follow it when it does.
type Kept = Option<(Accent, Palette)>;
static KEPT: Mutex<[Kept; Style::ALL.len() * 2]> = Mutex::new([None; Style::ALL.len() * 2]);

thread_local! {
    /// The theme in use, as the app sets it at the start of every frame. It is
    /// kept apart from the rest of the state because everything that asks for
    /// the palette asks by appearance alone.
    static IN_USE: std::cell::Cell<Style> = const { std::cell::Cell::new(Style::System) };
}

/// Make `style` the theme every `palette_for` hands out, until called again.
pub fn set_style(style: Style) {
    IN_USE.with(|s| s.set(style));
}

/// The theme the interface is being painted with.
fn in_use() -> Style {
    IN_USE.with(|s| s.get())
}

fn cached(style: Style, dark: bool) -> Palette {
    let def = style.definition();
    // a theme with colours of its own brings its accent; the rest wear the system's
    let accent = match def.accent {
        Some(own) => own[usize::from(!dark)],
        None => system_accent(dark),
    };
    let mut kept = KEPT.lock().unwrap_or_else(|p| p.into_inner());
    let slot = &mut kept[style.index() * 2 + usize::from(!dark)];
    if let Some((had, palette)) = *slot {
        if had == accent {
            return palette;
        }
    }
    let made = palette(dark, def, accent);
    *slot = Some((accent, made));
    made
}

/// The palette of the theme in use, in one appearance.
pub fn palette_for(dark: bool) -> Palette {
    cached(in_use(), dark)
}

/// The palette of one theme, whatever is in use: the swatches in the menu, the
/// app's own mark, the tests.
pub fn palette_of(style: Style, dark: bool) -> Palette {
    cached(style, dark)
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
    v.code.bg_color = p.card;
    v.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.window_corner_radius = metrics::CORNER_PANEL.into();
    v.menu_corner_radius = metrics::CORNER.into();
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
        w.corner_radius = metrics::CORNER.into();
        w.weak_bg_fill = fill;
        w.bg_fill = over;
        w.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
        w.fg_stroke = Stroke::new(1.0_f32, p.text);
    }
    ctx.set_visuals(v);

    let mut style = (*ctx.global_style()).clone();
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
    style.spacing.window_margin = egui::epaint::MarginF32::same(16.0).into();
    style.spacing.menu_margin = egui::epaint::MarginF32::same(5.0).into();
    style.spacing.tooltip_width = 360.0;
    // the thin bar that appears while scrolling, as on macOS
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_inner_margin = 3.0;
    style.spacing.scroll.floating_width = 9.0;
    style.spacing.scroll.bar_width = 11.0;
    ctx.set_global_style(style);
}

fn shadow(y: f32, blur: f32, alpha: u8) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, y as i8],
        blur: blur.round() as u8,
        spread: 0,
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
/// not be read) plus every fallback the scanned names turned out to need.
pub fn install_fonts(ctx: &egui::Context, needs: &ScriptNeeds, sys: Option<&crate::fonts::Faces>) {
    use std::sync::Arc;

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
                .insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
        }
    }

    // every family: its own faces first, then the fallbacks, then egui's own
    // last-resort faces. Anything else is the system's to supply: the engine
    // asks macOS for a face for a character none of these has — the emoji
    // among them (see `fonts::system_fonts`)
    let mut order = |family: FontFamily, mut lead: Vec<String>| {
        lead.extend(fallbacks.iter().map(|(name, _)| name.clone()));
        for name in FontDefinitions::builtin_font_names() {
            if !lead.iter().any(|own| own == name) {
                lead.push((*name).to_owned());
            }
        }
        fonts.families.insert(family, lead);
    };
    let named = |name: &str| FontFamily::Name(name.into());

    match sys {
        Some(f) => {
            // the file once, at two weights: a weight is a coordinate of the
            // face, not a copy of it
            let mut face =
                |key: &str, bytes: &Arc<Vec<u8>>, tweak: egui::epaint::text::FontTweak| {
                    let shared: egui::epaint::text::Blob = bytes.clone();
                    fonts.font_data.insert(
                        key.into(),
                        Arc::new(FontData::from_blob(shared, 0).tweak(tweak)),
                    );
                };
            let (regular, semibold) = (
                crate::fonts::at(crate::fonts::REGULAR),
                crate::fonts::at(crate::fonts::SEMIBOLD),
            );
            face("sf", &f.text, regular.clone());
            face("sf-semibold", &f.text, semibold);
            face("sf-tab", &f.text_tab, regular);
            if let Some(mono) = &f.mono {
                face("sf-mono", mono, Default::default());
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
            fonts.font_data.insert(
                "inter".into(),
                Arc::new(FontData::from_static(INTER_REGULAR)),
            );
            fonts.font_data.insert(
                "inter-semibold".into(),
                Arc::new(FontData::from_static(INTER_SEMIBOLD)),
            );
            fonts.font_data.insert(
                "inter-tab".into(),
                Arc::new(FontData::from_owned(inter_tabular().to_vec())),
            );
            order(FontFamily::Proportional, vec!["inter".into()]);
            order(FontFamily::Monospace, vec!["Hack".into(), "inter".into()]);
            order(
                named(FAMILY_SEMIBOLD),
                vec!["inter-semibold".into(), "inter".into()],
            );
            // the digits of one width, as the system font's are made
            order(named(FAMILY_NUM), vec!["inter-tab".into(), "inter".into()]);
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

    fn luma(c: Color32) -> f32 {
        0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32
    }

    #[test]
    fn style_parsing() {
        assert_eq!(Style::parse("Ocean"), Some(Style::Ocean));
        assert_eq!(Style::parse(" graphite "), Some(Style::Graphite));
        assert_eq!(Style::parse("blue"), None);
        for style in Style::ALL {
            assert_eq!(Style::parse(style.name()), Some(style));
            // and the help says `--style` takes it
            assert!(crate::USAGE.contains(&style.name().to_ascii_lowercase()));
        }
    }

    #[test]
    fn the_theme_in_use_is_the_one_the_interface_is_painted_with() {
        for dark in [true, false] {
            set_style(Style::Berry);
            let (pal, berry) = (palette_for(dark), palette_of(Style::Berry, dark));
            assert_eq!((pal.accent, pal.kind), (berry.accent, berry.kind));
            set_style(Style::System);
            assert_eq!(palette_for(dark).kind, palette_of(Style::System, dark).kind);
        }
        set_style(Style::System);
    }

    #[test]
    fn every_theme_is_its_own() {
        for dark in [true, false] {
            let system = palette_of(Style::System, dark);
            for style in Style::ALL.into_iter().skip(1) {
                let p = palette_of(style, dark);
                let apart = crate::kind::ALL
                    .iter()
                    .any(|&k| p.kind_color(k) != system.kind_color(k));
                assert!(apart, "{style:?} (dark={dark}) colours the map like System");
                // and no two kinds of file share a colour in it
                for (i, &a) in p.kind.iter().enumerate() {
                    for &b in &p.kind[i + 1..] {
                        let d = (0..3)
                            .map(|c| (f32::from(a[c]) - f32::from(b[c])).powi(2))
                            .sum::<f32>()
                            .sqrt();
                        assert!(d >= 20.0, "{style:?} (dark={dark}): {a:?} and {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn only_the_system_themes_wear_the_system_accent() {
        for dark in [true, false] {
            let system = palette_of(Style::System, dark);
            for style in [Style::Pastel, Style::Vivid] {
                let p = palette_of(style, dark);
                assert_eq!((p.accent, p.selected), (system.accent, system.selected));
            }
            for style in [Style::Ocean, Style::Autumn, Style::Berry, Style::Graphite] {
                let p = palette_of(style, dark);
                let own = style.definition().accent.unwrap()[usize::from(!dark)];
                assert_eq!((p.accent, p.selected), (own.accent, own.selected));
            }
        }
    }

    #[test]
    fn graphite_is_grey() {
        for dark in [true, false] {
            for c in palette_of(Style::Graphite, dark).kind {
                let (max, min) = (c.r().max(c.g()).max(c.b()), c.r().min(c.g()).min(c.b()));
                let saturation = f32::from(max - min) / f32::from(max);
                assert!(saturation < 0.15, "{c:?} (dark={dark})");
            }
        }
    }

    #[test]
    fn text_contrast_picks_dark_text_on_bright_tiles() {
        for style in Style::ALL {
            for dark in [true, false] {
                let p = palette_of(style, dark);
                for k in crate::kind::ALL {
                    let (text, fill) = (Palette::text_on(p.kind_color(k)), p.kind_color(k));
                    assert!(
                        (luma(text) - luma(fill)).abs() > 90.0,
                        "{k:?} in {style:?} on dark={dark}: text {text:?} vs fill {fill:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn labels_read_on_the_surfaces_they_sit_on() {
        // a (premultiplied) colour composited over a surface
        let over = |fg: Color32, bg: Color32| -> Color32 {
            let rest = 1.0 - fg.a() as f32 / 255.0;
            let mix = |i: usize| (fg[i] as f32 + bg[i] as f32 * rest).min(255.0) as u8;
            Color32::from_rgb(mix(0), mix(1), mix(2))
        };
        for style in Style::ALL {
            for dark in [true, false] {
                let p = palette_of(style, dark);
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
                        "{name} in {style:?} (dark={dark}): {fg:?} on {bg:?}"
                    );
                }
            }
        }
    }
}
