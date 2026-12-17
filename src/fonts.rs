//! The system font with what the interface needs from it. macOS ships San
//! Francisco as one variable file, and a text rasteriser that does not know
//! about variable fonts draws the wrong instance of it: the display cut, at
//! regular weight only. So the weights the interface uses are instanced
//! from it at start-up, on a second thread, in the optical size macOS uses for
//! text up to 19 pt — and again with every digit as wide as the widest, the
//! way the system's monospaced-digit fonts line up a column of sizes.
//!
//! Nothing is written to disk. If the font is not where it is expected, the
//! embedded faces in `theme.rs` take over.

use std::collections::BTreeSet;

pub struct Faces {
    pub regular: Vec<u8>,
    pub semibold: Vec<u8>,
    /// the same, with digits of one width
    pub regular_tab: Vec<u8>,
    pub mono: Option<Vec<u8>>,
}

const SYSTEM: &str = "/System/Library/Fonts/SFNS.ttf";
const SYSTEM_MONO: &str = "/System/Library/Fonts/SFNSMono.ttf";
/// SF Pro Text: what macOS sets interface text in
const OPTICAL_SIZE: f32 = 17.0;

/// Latin, Greek and Cyrillic with the punctuation and signs a file name, a
/// size or a message can be made of. Everything else falls back to a system
/// font, as before.
fn codepoints() -> BTreeSet<char> {
    const RANGES: &[(u32, u32)] = &[
        (0x20, 0x7E),
        (0xA0, 0xFF),
        (0x100, 0x24F),
        (0x370, 0x52F),
        (0x2010, 0x2027),
        (0x2030, 0x2033),
        (0x2039, 0x203E),
        (0x2044, 0x2044),
        (0x20AC, 0x20AC),
        (0x2113, 0x2113),
        (0x2122, 0x2122),
        (0x2190, 0x2199),
        // ⇧, ⌃, ⌘ and ⌥: the keys, written as the system writes them
        (0x21E7, 0x21E7),
        (0x2303, 0x2303),
        (0x2318, 0x2318),
        (0x2325, 0x2325),
        (0x2212, 0x2212),
        (0x2248, 0x2248),
        (0x2260, 0x2261),
        (0x2264, 0x2265),
        (0x25A0, 0x25CF),
        (0x2605, 0x2606),
        (0x2610, 0x2611),
        (0x2713, 0x2715),
        (0x2718, 0x2718),
    ];
    let mut cps = BTreeSet::new();
    for &(a, b) in RANGES {
        cps.extend((a..=b).filter_map(char::from_u32));
    }
    cps
}

/// Pin the variable `data` at `weight` and keep only the glyphs in use.
fn face(data: &[u8], weight: f32, optical_size: Option<f32>) -> Option<Vec<u8>> {
    let mut coords = vec![(*b"wght", weight)];
    coords.extend(optical_size.map(|s| (*b"opsz", s)));
    let full = oxifont_subset::instance(data, 0, &coords).ok()?;
    oxifont_subset::subset_font(&full, &codepoints()).ok()
}

pub fn load() -> Option<Faces> {
    let data = std::fs::read(SYSTEM).ok()?;
    let regular = face(&data, 400.0, Some(OPTICAL_SIZE))?;
    let semibold = face(&data, 600.0, Some(OPTICAL_SIZE))?;
    let mono = std::fs::read(SYSTEM_MONO)
        .ok()
        .and_then(|m| face(&m, 400.0, None));
    Some(Faces {
        regular_tab: tabular_digits(&regular)?,
        regular,
        semibold,
        mono,
    })
}

/// Give every digit the widest digit's advance, as the system's
/// monospaced-digit fonts do; nothing else in the font moves.
pub(crate) fn tabular_digits(font: &[u8]) -> Option<Vec<u8>> {
    use read_fonts::{types::GlyphId, types::Tag, TableProvider};
    let mut buf = font.to_vec();
    // where the widths are in the file, how many of them are written out in
    // full, which glyphs are the digits, and the widest of their advances
    let (offset, metrics, digits, widest) = {
        let parsed = read_fonts::FontRef::new(&buf).ok()?;
        let table = parsed.table_data(Tag::new(b"hmtx"))?;
        let offset = table.as_bytes().as_ptr() as usize - buf.as_ptr() as usize;
        let metrics = parsed.hhea().ok()?.number_of_h_metrics() as usize;
        let (hmtx, cmap) = (parsed.hmtx().ok()?, parsed.cmap().ok()?);
        let digits: Vec<u16> = ('0'..='9')
            .filter_map(|c| cmap.map_codepoint(c as u32))
            // a digit is no glyph beyond the count a TrueType file can name
            .filter_map(|g| u16::try_from(g.to_u32()).ok())
            .collect();
        let widest = digits
            .iter()
            .map(|&g| hmtx.advance(GlyphId::new(u32::from(g))))
            .collect::<Option<Vec<u16>>>()?
            .into_iter()
            .max()?;
        (offset, metrics, digits, widest)
    };
    if metrics == 0 || offset + 4 * metrics > buf.len() {
        return None;
    }
    // a glyph past the shared tail has the last metric's advance: leave it be
    let widest = widest.to_be_bytes();
    for &g in digits.iter().filter(|&&g| (g as usize) < metrics) {
        let at = offset + 4 * g as usize;
        buf[at..at + 2].copy_from_slice(&widest);
    }
    Some(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use read_fonts::{types::Tag, TableProvider};

    const INTER: &[u8] = include_bytes!("../assets/fonts/Inter_400Regular.ttf");

    /// The advance of each character of `cs` in `font`, as read back.
    fn advances(font: &[u8], cs: &str) -> Vec<u16> {
        let parsed = read_fonts::FontRef::new(font).unwrap();
        let (hmtx, cmap) = (parsed.hmtx().unwrap(), parsed.cmap().unwrap());
        cs.chars()
            .map(|c| hmtx.advance(cmap.map_codepoint(c as u32).unwrap()).unwrap())
            .collect()
    }

    /// The digits of `font` come out as wide as the widest of them, and every
    /// character of `other` keeps the width it had.
    fn digits_line_up(font: &[u8], other: &str, proportional_to_begin_with: bool) {
        let tab = tabular_digits(font).unwrap();
        let (before, after) = (advances(font, "0123456789"), advances(&tab, "0123456789"));
        if proportional_to_begin_with {
            assert_ne!(before[0], before[1], "the digits are one width already");
        }
        let widest = before.iter().copied().max().unwrap();
        assert!(
            after.iter().all(|&a| a == widest),
            "{before:?} became {after:?}"
        );
        assert_eq!(advances(font, other), advances(&tab, other));
        // and nothing was written past the widths: the file is as long as it was
        assert_eq!(tab.len(), font.len());
    }

    #[test]
    fn the_system_font_s_digits_become_one_width() {
        let Ok(data) = std::fs::read(SYSTEM) else {
            return; // not a Mac with the system font: nothing to test
        };
        let Some(regular) = face(&data, 400.0, Some(OPTICAL_SIZE)) else {
            return;
        };
        digits_line_up(&regular, "Mi., kmGB()%", true);
    }

    #[test]
    fn an_embedded_face_is_made_tabular_the_same_way() {
        // Inter's digits are proportional in the file, as San Francisco's are
        digits_line_up(INTER, "Mi., kmGB()%", true);
    }

    #[test]
    fn the_fallback_s_sizes_are_set_in_that_tabular_copy() {
        digits_line_up(crate::theme::inter_tabular(), "Mi., kmGB()%", false);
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
            let hhea = parsed.table_data(Tag::new(b"hhea")).unwrap();
            let at = hhea.as_bytes().as_ptr() as usize - odd.as_ptr() as usize + 34;
            // the count is the last field of the header: the library's reading
            // and the byte in the file agree on where
            assert_eq!(u16::from_be_bytes([odd[at], odd[at + 1]]), count);
            odd[at..at + 2].copy_from_slice(&[0, 0]);
        }
        assert!(tabular_digits(&odd).is_none());
    }
}
