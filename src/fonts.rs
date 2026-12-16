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
fn tabular_digits(font: &[u8]) -> Option<Vec<u8>> {
    use ttf_parser::Tag;
    let mut buf = font.to_vec();
    let (offset, metrics, digits) = {
        let parsed = ttf_parser::Face::parse(&buf, 0).ok()?;
        let hmtx = parsed.raw_face().table(Tag::from_bytes(b"hmtx"))?;
        let offset = hmtx.as_ptr() as usize - buf.as_ptr() as usize;
        let metrics = parsed.tables().hhea.number_of_metrics as usize;
        let digits: Vec<u16> = ('0'..='9')
            .filter_map(|c| parsed.glyph_index(c))
            .map(|g| g.0)
            .collect();
        (offset, metrics, digits)
    };
    if digits.is_empty() || offset + metrics * 4 > buf.len() {
        return None;
    }
    let advance = |g: u16| -> u16 {
        let at = offset + 4 * (g as usize).min(metrics - 1);
        u16::from_be_bytes([buf[at], buf[at + 1]])
    };
    let widest = digits.iter().map(|&g| advance(g)).max()?.to_be_bytes();
    // a glyph past the shared tail has the last metric's advance: leave it be
    for g in digits.iter().filter(|&&g| (g as usize) < metrics) {
        let at = offset + 4 * *g as usize;
        buf[at..at + 2].copy_from_slice(&widest);
    }
    Some(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_are_as_wide_as_the_widest_digit() {
        let Ok(data) = std::fs::read(SYSTEM) else {
            return; // not a Mac with the system font: nothing to test
        };
        let Some(regular) = face(&data, 400.0, Some(OPTICAL_SIZE)) else {
            return;
        };
        let tab = tabular_digits(&regular).unwrap();
        let advances = |font: &[u8], cs: &str| {
            let parsed = ttf_parser::Face::parse(font, 0).unwrap();
            let hmtx = parsed.tables().hmtx.as_ref().unwrap();
            cs.chars()
                .map(|c| hmtx.advance(parsed.glyph_index(c).unwrap()).unwrap())
                .collect::<Vec<u16>>()
        };
        let before = advances(&regular, "0123456789");
        let after = advances(&tab, "0123456789");
        assert_ne!(before[0], before[1], "SF's digits are proportional");
        let widest = before.iter().copied().max().unwrap();
        assert!(after.iter().all(|&a| a == widest));
        // letters keep their own widths
        assert_eq!(advances(&regular, "Mi."), advances(&tab, "Mi."));
    }
}
