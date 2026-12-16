//! The app mark, rendered in software. The same function produces the window
//! icon at runtime and the PNG that `scripts/make-app.sh` turns into the
//! macOS `.icns` (`snout --write-icon out.png --icon-size 1024`).

use std::path::Path;

use crate::kind::Kind;
use crate::theme::{palette_of, Style};
use crate::treemap;

pub struct Rgba {
    pub width: u32,
    pub height: u32,
    /// straight (non-premultiplied) RGBA, row major
    pub pixels: Vec<u8>,
}

/// The miniature treemap that is the mark: six tiles.
const WEIGHTS: [f64; 6] = [36.0, 21.0, 15.0, 12.0, 9.0, 7.0];

struct Tile {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: [f32; 3],
}

/// Render the icon at `size × size` pixels with analytic anti-aliasing, so it
/// is crisp at every size (16 px menu bar up to 1024 px).
pub fn render(size: u32) -> Rgba {
    let s = size as f32;
    // the rounded body follows the macOS icon grid: about 80% of the canvas
    let pad = s * 0.098;
    let (x0, y0, x1, y1) = (pad, pad, s - pad, s - pad);
    let body = x1 - x0;
    let radius = body * 0.2237;
    let inner = body * 0.135;
    let gap = (body * 0.022).max(0.75);
    let pal = palette_of(Style::System, true);
    let kinds = [
        Kind::Video,
        Kind::Image,
        Kind::Audio,
        Kind::Archive,
        Kind::Document,
        Kind::Code,
    ];
    let rects = treemap::squarify(
        &WEIGHTS,
        treemap::Rect {
            x: x0 + inner,
            y: y0 + inner,
            w: body - 2.0 * inner,
            h: body - 2.0 * inner,
        },
    );
    let tiles: Vec<Tile> = rects
        .iter()
        .zip(kinds)
        .map(|(r, k)| {
            let c = pal.kind_color(k);
            Tile {
                x0: r.x + gap * 0.5,
                y0: r.y + gap * 0.5,
                x1: r.x + r.w - gap * 0.5,
                y1: r.y + r.h - gap * 0.5,
                color: [
                    f32::from(c.r()) / 255.0,
                    f32::from(c.g()) / 255.0,
                    f32::from(c.b()) / 255.0,
                ],
            }
        })
        .collect();

    let (cx, cy, hw, hh) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5, body * 0.5, body * 0.5);
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        let py = y as f32 + 0.5;
        let t = ((py - y0) / body).clamp(0.0, 1.0);
        for x in 0..size {
            let pxf = x as f32 + 0.5;
            let d = sd_round_rect(pxf, py, cx, cy, hw, hh, radius);
            let cover = (0.5 - d).clamp(0.0, 1.0);
            // body: a soft top-to-bottom gradient
            let mut rgb = [
                lerp(0x1Fu8, 0x12, t),
                lerp(0x21, 0x13, t),
                lerp(0x28, 0x17, t),
            ];
            // a hairline of light along the edge
            let edge = ((d + 1.5) / 1.5).clamp(0.0, 1.0) * 0.16;
            if edge > 0.0 {
                rgb = mix(rgb, [1.0, 1.0, 1.0], edge);
            }
            for tile in &tiles {
                let cov = axis_cover(pxf, tile.x0, tile.x1) * axis_cover(py, tile.y0, tile.y1);
                if cov > 0.0 {
                    rgb = mix(rgb, tile.color, cov);
                }
            }
            pixels.extend_from_slice(&[
                (rgb[0] * 255.0 + 0.5) as u8,
                (rgb[1] * 255.0 + 0.5) as u8,
                (rgb[2] * 255.0 + 0.5) as u8,
                (cover * 255.0 + 0.5) as u8,
            ]);
        }
    }
    Rgba {
        width: size,
        height: size,
        pixels,
    }
}

fn lerp(a: u8, b: u8, t: f32) -> f32 {
    f32::from(a) * (1.0 - t) + f32::from(b) * t
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Signed distance to a rounded rectangle (negative inside).
fn sd_round_rect(px: f32, py: f32, cx: f32, cy: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hw - r);
    let qy = (py - cy).abs() - (hh - r);
    qx.max(qy).min(0.0) + (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() - r
}

/// Exact area coverage of [a, b] by the unit pixel interval around p.
fn axis_cover(p: f32, a: f32, b: f32) -> f32 {
    ((p + 0.5).min(b) - (p - 0.5).max(a)).clamp(0.0, 1.0)
}

/// Window icon. macOS ignores it (the icon comes from the app bundle).
pub fn window_icon() -> Option<eframe::egui::IconData> {
    #[cfg(not(target_os = "macos"))]
    {
        let img = render(64);
        Some(egui::IconData {
            width: img.width,
            height: img.height,
            rgba: img.pixels,
        })
    }
    #[cfg(target_os = "macos")]
    {
        None
    }
}

/// Encode as PNG (used by the packaging script only).
pub fn write_png(img: &Rgba, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), img.width, img.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&img.pixels)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(img: &Rgba, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * img.width + x) * 4) as usize;
        img.pixels[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn rounded_body_with_transparent_corners() {
        for size in [16, 32, 128] {
            let img = render(size);
            assert_eq!(img.pixels.len(), (size * size * 4) as usize);
            // canvas padding is fully transparent, the center fully opaque
            assert_eq!(px(&img, 0, 0)[3], 0);
            assert_eq!(px(&img, size / 2, size / 2)[3], 255);
            // the square corner of the body area is cut by the rounding
            let pad = size as f32 * 0.098;
            assert_eq!(
                px(&img, pad as u32, pad as u32)[3],
                0,
                "body corner at {size}px"
            );
            // just inside the straight part of an edge the body is solid
            let inset = (pad + 1.5) as u32;
            assert_eq!(px(&img, inset, size / 2)[3], 255, "body edge at {size}px");
            assert_eq!(
                px(&img, size / 2, inset)[3],
                255,
                "body top edge at {size}px"
            );
        }
    }

    #[test]
    fn tiles_show_the_kind_palette() {
        let img = render(64);
        let pal = palette_of(Style::System, true);
        // the largest tile (36/100) sits in the top-left of the map area
        let c = px(&img, 22, 22);
        let v = pal.kind_color(Kind::Video);
        assert!(
            (i32::from(c[0]) - i32::from(v.r())).abs() < 4,
            "{c:?} vs {v:?}"
        );
    }
}
