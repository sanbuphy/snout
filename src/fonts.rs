//! The system font with what the interface needs from it. macOS ships San
//! Francisco as one variable file, and the interface uses it as it is: the text
//! engine draws any instance of it, so the weight and the optical size are set
//! as coordinates when the faces are installed (`theme.rs`). What is made of
//! the file, on a second thread, is one copy in which every digit is as wide
//! as the widest — the way the system's monospaced-digit fonts line up a
//! column of sizes.
//!
//! Nothing is written to disk. If the font is not where it is expected, the
//! embedded faces in `theme.rs` take over.

use std::sync::Arc;

use eframe::egui::epaint::text::{FontTweak, VariationCoords};

pub struct Faces {
    /// the file as macOS has it: the regular and the semibold face are these
    /// same bytes at two weights
    pub text: Arc<Vec<u8>>,
    /// the same, with digits of one width
    pub text_tab: Arc<Vec<u8>>,
    pub mono: Option<Arc<Vec<u8>>>,
}

const SYSTEM: &str = "/System/Library/Fonts/SFNS.ttf";
const SYSTEM_MONO: &str = "/System/Library/Fonts/SFNSMono.ttf";
/// SF Pro Text: what macOS sets interface text in
const OPTICAL_SIZE: f32 = 17.0;

/// The weights the interface sets: text, and what titles are in.
pub const REGULAR: f32 = 400.0;
pub const SEMIBOLD: f32 = 600.0;

/// How a face of the system font is drawn: at `weight`, in the optical size
/// macOS uses for text up to 19 pt.
pub fn at(weight: f32) -> FontTweak {
    FontTweak {
        coords: VariationCoords::new([(b"wght", weight), (b"opsz", OPTICAL_SIZE)]),
        ..Default::default()
    }
}

/// Let the engine find, among the fonts macOS has, a face for anything the
/// installed ones lack — Thai, Arabic, the emoji of the system — the way it
/// asks the system's own fallback for it. A window of eframe does this by
/// default; this is for the interfaces that run without one.
pub fn system_fonts(ctx: &eframe::egui::Context) {
    ctx.add_font_provider(Arc::new(
        egui_system_font_provider::SystemFontProvider::new(),
    ));
}

pub fn load() -> Option<Faces> {
    let text: Arc<Vec<u8>> = Arc::new(std::fs::read(SYSTEM).ok()?);
    Some(Faces {
        text_tab: Arc::new(tabular_digits(&text)?),
        text,
        mono: std::fs::read(SYSTEM_MONO).ok().map(Arc::new),
    })
}

/// A copy of `font` whose ten digits all have the advance of the widest of
/// them, as the system's monospaced-digit fonts do. Nothing else moves:
/// every other glyph keeps its width, and so does every other pair of glyphs.
///
/// Three things in the file decide how far a digit's pen travels, and all
/// three are set:
///
/// * `hmtx`, the advances — the ten take the widest digit's.
/// * `HVAR`, the advances' variation over the axes of a variable font. The
///   deltas differ from digit to digit (by up to forty thousandths of an em
///   in San Francisco), so each digit's entry in its index map is made the
///   widest digit's: same advance, same delta, at every weight.
/// * `GPOS`, the kerning. It closes up a dozen of the hundred pairs of
///   digits — 7 before 4 by a quarter of a digit — which no column of numbers
///   wants. With no scripts to shape for, it positions nothing at all.
pub(crate) fn tabular_digits(font: &[u8]) -> Option<Vec<u8>> {
    use read_fonts::{types::GlyphId, types::Tag, TableProvider};
    let mut buf = font.to_vec();
    // `hmtx`: where the widths are, and how many of them are written out in
    // full; which glyphs are the digits; the widest of their advances
    let (hmtx, hmtx_len, metrics, digits, widest) = {
        let parsed = read_fonts::FontRef::new(&buf).ok()?;
        let table = parsed.table_data(Tag::new(b"hmtx"))?;
        let hmtx = table.as_bytes().as_ptr() as usize - buf.as_ptr() as usize;
        let metrics = parsed.hhea().ok()?.number_of_h_metrics() as usize;
        let (hmtx_table, cmap) = (parsed.hmtx().ok()?, parsed.cmap().ok()?);
        let digits: Vec<u16> = ('0'..='9')
            .filter_map(|c| cmap.map_codepoint(c as u32))
            // a digit is no glyph beyond the count a TrueType file can name
            .filter_map(|g| u16::try_from(g.to_u32()).ok())
            .collect();
        let widest = digits
            .iter()
            .copied()
            .max_by_key(|&g| hmtx_table.advance(GlyphId::new(u32::from(g))))?;
        (hmtx, table.as_bytes().len(), metrics, digits, widest)
    };
    // a digit past the shared tail has the last metric's advance: leave it be
    if metrics == 0 || 4 * metrics > hmtx_len || digits.iter().any(|&g| g as usize >= metrics) {
        return None;
    }
    // `HVAR` (version 1) keeps the offset of its advance index map at +8; the
    // map is `format, entryFormat, mapCount`, then the entries. Taken when it
    // is the one layout a font tool writes — a flat array of 16-bit entries
    // that covers the digits — and left alone otherwise.
    let map = table(&buf, b"HVAR").and_then(|(hvar, len)| {
        let map = hvar.checked_add(be32(&buf, hvar + 8) as usize)?;
        if len < 12 || map + 4 > hvar + len {
            return None;
        }
        let bytes = 1usize << ((buf[map + 1] >> 4) & 3);
        let count = be16(&buf, map + 2) as usize;
        let last = *digits.iter().max()? as usize;
        (buf[map] == 0 && bytes == 2 && count > last && 2 * count <= hvar + len - map - 4)
            .then_some((map + 4, bytes))
    });
    let advance = be16(&buf, hmtx + 4 * widest as usize).to_be_bytes();
    let entry = map.map(|(base, bytes)| be16(&buf, base + bytes * widest as usize).to_be_bytes());
    for &g in &digits {
        let at = hmtx + 4 * g as usize;
        buf[at..at + 2].copy_from_slice(&advance);
        if let Some(((base, bytes), entry)) = map.zip(entry) {
            let at = base + bytes * g as usize;
            buf[at..at + 2].copy_from_slice(&entry);
        }
    }
    // `GPOS` starts with its version, then the offset of its script list: a
    // null list, and nothing in the table is positioned
    if let Some((gpos, _)) = table(&buf, b"GPOS").filter(|&(_, len)| len >= 6) {
        buf[gpos + 4..gpos + 6].copy_from_slice(&[0, 0]);
    }
    Some(buf)
}

/// Where a table sits in the font, and how long it is.
fn table(buf: &[u8], tag: &[u8; 4]) -> Option<(usize, usize)> {
    let data = read_fonts::FontRef::new(buf)
        .ok()?
        .table_data(read_fonts::types::Tag::new(tag))?;
    let bytes = data.as_bytes();
    Some((bytes.as_ptr() as usize - buf.as_ptr() as usize, bytes.len()))
}

fn be16(b: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([b[at], b[at + 1]])
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};
    use read_fonts::TableProvider;

    const INTER: &[u8] = include_bytes!("../assets/fonts/Inter_400Regular.ttf");
    const SIZE: f32 = 13.0;

    /// The advance of each character of `cs` in `font`, as read back.
    fn advances(font: &[u8], cs: &str) -> Vec<u16> {
        let parsed = read_fonts::FontRef::new(font).unwrap();
        let (hmtx, cmap) = (parsed.hmtx().unwrap(), parsed.cmap().unwrap());
        cs.chars()
            .map(|c| hmtx.advance(cmap.map_codepoint(c as u32).unwrap()).unwrap())
            .collect()
    }

    /// An engine with a family of its own for each face: the face's bytes
    /// under `name`, drawn with `tweak`.
    fn engine(faces: &[(&str, &[u8], &FontTweak)]) -> eframe::egui::Context {
        let ctx = eframe::egui::Context::default();
        let mut fonts = FontDefinitions::empty();
        for (name, data, tweak) in faces {
            fonts.font_data.insert(
                (*name).into(),
                FontData::from_owned(data.to_vec())
                    .tweak((*tweak).clone())
                    .into(),
            );
            fonts
                .families
                .insert(FontFamily::Name((*name).into()), vec![(*name).into()]);
        }
        ctx.set_fonts(fonts);
        ctx
    }

    /// How wide the engine lays `text` out in the family called `name`.
    fn width(ctx: &eframe::egui::Context, name: &str, text: &str) -> f32 {
        ctx.fonts_mut(|f| {
            f.layout_no_wrap(
                text.to_owned(),
                FontId::new(SIZE, FontFamily::Name(name.into())),
                Color32::WHITE,
            )
            .size()
            .x
        })
    }

    /// How much the widest digit is wider than the narrowest, as the engine lays them out.
    fn spread(ctx: &eframe::egui::Context, name: &str) -> f32 {
        let widths: Vec<f32> = ('0'..='9')
            .map(|c| width(ctx, name, &c.to_string()))
            .collect();
        widths.iter().cloned().fold(0.0, f32::max) - widths.iter().cloned().fold(f32::MAX, f32::min)
    }

    /// Every digit alone, and every pair of digits, laid out by the engine in
    /// the family `name`: one width for the digits, and twice that for each
    /// pair. Says how wide a digit is.
    fn one_width(ctx: &eframe::egui::Context, name: &str) -> f32 {
        let digit = width(ctx, name, "0");
        for c in '1'..='9' {
            assert_eq!(
                width(ctx, name, &c.to_string()),
                digit,
                "'{c}' is not as wide as '0'"
            );
        }
        for a in '0'..='9' {
            for b in '0'..='9' {
                assert_eq!(
                    width(ctx, name, &format!("{a}{b}")),
                    2.0 * digit,
                    "'{a}{b}'"
                );
            }
        }
        digit
    }

    #[test]
    fn the_system_font_s_digits_line_up_at_every_weight() {
        // not a Mac with the system font: nothing to test
        let Some(text) = system() else {
            return;
        };
        let tab = tabular_digits(&text).unwrap();
        let (regular, semibold) = (at(REGULAR), at(SEMIBOLD));
        for (weight, name) in [(&regular, "regular"), (&semibold, "semibold")] {
            let ctx = engine(&[(name, &tab, weight), ("as-is", &text, weight)]);
            assert!(
                spread(&ctx, "as-is") > 0.5,
                "the digits are one width to begin with"
            );
            assert_eq!(spread(&ctx, name), 0.0);
            assert!(one_width(&ctx, name) >= width(&ctx, "as-is", "0"));
        }
        // every other glyph keeps the advance it had
        assert_eq!(
            advances(&text, "Mi., kmGB()%"),
            advances(&tab, "Mi., kmGB()%")
        );
    }

    #[test]
    fn an_embedded_face_is_made_tabular_the_same_way() {
        // Inter's digits are proportional in the file, as San Francisco's are
        let tab = tabular_digits(INTER).unwrap();
        let plain = FontTweak::default();
        let ctx = engine(&[("inter", &tab, &plain), ("as-is", INTER, &plain)]);
        assert!(
            spread(&ctx, "as-is") > 0.5,
            "the digits are one width already"
        );
        let (before, after) = (advances(INTER, "0123456789"), advances(&tab, "0123456789"));
        let widest = before.iter().copied().max().unwrap();
        assert!(
            after.iter().all(|&a| a == widest),
            "{before:?} became {after:?}"
        );
        assert_eq!(
            advances(INTER, "Mi., kmGB()%"),
            advances(&tab, "Mi., kmGB()%")
        );
        // and nothing was written past the widths: the file is as long as it was
        assert_eq!(tab.len(), INTER.len());
        one_width(&ctx, "inter");
    }

    #[test]
    fn the_fallback_s_sizes_are_set_in_that_tabular_copy() {
        let tab = crate::theme::inter_tabular();
        assert_eq!(
            advances(tab, "0123456789"),
            advances(&tabular_digits(INTER).unwrap(), "0123456789")
        );
        let plain = FontTweak::default();
        let ctx = engine(&[("inter-tab", tab, &plain)]);
        one_width(&ctx, "inter-tab");
    }

    #[test]
    fn what_is_not_a_whole_font_is_left_alone() {
        assert!(tabular_digits(&[]).is_none());
        // half of a face: its tables end in mid-air, and nothing panics
        assert!(tabular_digits(&INTER[..INTER.len() / 2]).is_none());
        // a face that says it writes out no width at all
        let mut odd = INTER.to_vec();
        {
            let parsed = read_fonts::FontRef::new(&odd).unwrap();
            let count = parsed.hhea().unwrap().number_of_h_metrics();
            assert!(count > 0);
            let (hhea, _) = table(&odd, b"hhea").unwrap();
            let at = hhea + 34;
            // the count is the last field of the header: the library's reading
            // and the byte in the file agree on where
            assert_eq!(u16::from_be_bytes([odd[at], odd[at + 1]]), count);
            odd[at..at + 2].copy_from_slice(&[0, 0]);
        }
        assert!(tabular_digits(&odd).is_none());
    }

    /// The three edits are each in the copy, where the file says they are.
    #[test]
    fn the_copy_has_the_three_edits() {
        let Some(text) = system() else {
            return;
        };
        let tab = tabular_digits(&text).unwrap();
        let (hmtx, _) = table(&tab, b"hmtx").unwrap();
        let digits: Vec<u16> = advances(&tab, "0123456789");
        assert!(digits.windows(2).all(|w| w[0] == w[1]));
        assert_eq!(
            digits[0],
            advances(&text, "0123456789").into_iter().max().unwrap()
        );
        let _ = hmtx;
        if let Some((hvar, _)) = table(&tab, b"HVAR") {
            let map = hvar + be32(&tab, hvar + 8) as usize;
            assert_eq!(tab[map], 0, "the map's format");
            let entries: Vec<u16> = ('0'..='9')
                .map(|c| be16(&tab, map + 4 + 2 * glyph(&tab, c) as usize))
                .collect();
            assert!(entries.windows(2).all(|w| w[0] == w[1]), "{entries:?}");
        }
        let (gpos, _) = table(&tab, b"GPOS").unwrap();
        assert_eq!(&tab[gpos + 4..gpos + 6], &[0, 0]);
    }

    fn glyph(font: &[u8], c: char) -> u16 {
        let parsed = read_fonts::FontRef::new(font).unwrap();
        u16::try_from(
            parsed
                .cmap()
                .unwrap()
                .map_codepoint(c as u32)
                .unwrap()
                .to_u32(),
        )
        .unwrap()
    }

    fn system() -> Option<Vec<u8>> {
        std::fs::read(SYSTEM).ok()
    }
}
