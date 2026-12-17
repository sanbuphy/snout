//! The app mark, rendered in software: a squircle that turns from indigo to
//! violet, holding six glazed tiles — a treemap in miniature. The same
//! function produces the window icon at runtime and the PNG that
//! `scripts/make-app.sh` turns into the macOS `.icns`
//! (`snout --write-icon out.png --icon-size 1024`).
//!
//! Everything is drawn per pixel from signed distances, with analytic
//! anti-aliasing, so every size is drawn for itself — crisp at 16 px, where
//! the tiles lie on whole pixels and none of the finer touches is drawn, as at
//! 1024 px, where each has its specular line, its side and its shadow.

use std::path::Path;

use crate::treemap;

pub struct Rgba {
    pub width: u32,
    pub height: u32,
    /// straight (non-premultiplied) RGBA, row major
    pub pixels: Vec<u8>,
}

/// The miniature treemap that is the mark: six tiles, largest first.
const WEIGHTS: [f64; 6] = [36.0, 21.0, 15.0, 12.0, 9.0, 7.0];

/// The glaze of each tile, light at its top and deep at its bottom, in the
/// order of the weights.
const GLAZE: [[u32; 2]; 6] = [
    [0xC4_B0_FF, 0x8B_60_FF], // lilac
    [0xFF_8F_A3, 0xE2_3A_6B], // pink
    [0x64_E9_D2, 0x0E_9E_8E], // teal
    [0xFF_C2_7A, 0xEF_7A_1A], // amber
    [0x8F_F0_AE, 0x22_A5_5B], // green
    [0x9C_C8_FF, 0x2F_6F_E8], // blue
];

/// The body: indigo at the top left, violet at the bottom right.
const BODY_TOP: u32 = 0x42_57_FB;
const BODY_BOTTOM: u32 = 0x9B_45_F5;

#[derive(Debug)]
struct Tile {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    top: [f32; 3],
    bottom: [f32; 3],
}

/// What the size changes about the mark.
struct Scale {
    /// half the width of the body
    a: f32,
    /// what the tiles leave free of the body at each side
    margin: f32,
    /// how much of the finer touches is drawn: none at 20 px, all from 80 px
    detail: f32,
    /// whether the tiles lie on whole pixels, a pixel of body between them
    snap: bool,
}

fn scale_of(size: u32) -> Scale {
    let s = size as f32;
    // the body takes 824 of the 1024 of the macOS icon grid
    let a = s * 0.4023;
    // the tiles have more of the body at the small sizes, where every pixel
    // of them counts
    let room = smooth((s - 24.0) / 104.0);
    Scale {
        a,
        margin: a * 2.0 * (0.085 + 0.085 * room),
        detail: smooth((s - 20.0) / 60.0),
        snap: s < 40.0,
    }
}

/// The tiles at a size, in the order of the weights, filling the middle of
/// the body.
fn tiles(size: u32) -> Vec<Tile> {
    let s = size as f32;
    let (cx, cy) = (s * 0.5, s * 0.5);
    let sc = scale_of(size);
    let side = sc.a * 2.0 - 2.0 * sc.margin;
    let gap = (side * 0.028).max(0.9);
    let map = treemap::Rect {
        x: cx - side * 0.5,
        y: cy - side * 0.5,
        w: side,
        h: side,
    };
    treemap::squarify(&WEIGHTS, map)
        .iter()
        .zip(GLAZE)
        .map(|(r, g)| {
            let (x0, y0, x1, y1) = if sc.snap {
                // an edge two tiles share is the end of one and the start of
                // the other a pixel on
                (
                    if r.x == map.x {
                        map.x.round()
                    } else {
                        r.x.round() + 1.0
                    },
                    if r.y == map.y {
                        map.y.round()
                    } else {
                        r.y.round() + 1.0
                    },
                    (r.x + r.w).round(),
                    (r.y + r.h).round(),
                )
            } else {
                (
                    r.x + gap * 0.5,
                    r.y + gap * 0.5,
                    r.x + r.w - gap * 0.5,
                    r.y + r.h - gap * 0.5,
                )
            };
            Tile {
                x0,
                y0,
                x1,
                y1,
                top: rgb(g[0]),
                bottom: rgb(g[1]),
            }
        })
        .collect()
}

/// Render the mark at `size × size` pixels.
pub fn render(size: u32) -> Rgba {
    let s = size as f32;
    let (cx, cy) = (s * 0.5, s * 0.5);
    let sc = scale_of(size);
    let tiles = tiles(size);
    let body = |px: f32, py: f32| squircle(px, py, cx, cy, sc.a).0;
    // the thickness of a tile's side, how far below it its shadow lies, and
    // how soft that is
    let slab = s * 0.016 * sc.detail;
    let drop = slab * 0.6 + s * 0.006;
    let blur = s * 0.014;
    // drawn from the bottom up, so that the shadow of a tile falls on the
    // tile under it
    let mut order: Vec<usize> = (0..tiles.len()).collect();
    order.sort_by(|&p, &q| tiles[q].y0.partial_cmp(&tiles[p].y0).unwrap());

    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        let py = y as f32 + 0.5;
        for x in 0..size {
            let px = x as f32 + 0.5;
            // premultiplied, straightened at the end
            let mut c = [0.0f32; 3];
            let mut alpha = 0.0f32;

            // the shadow the body casts on what is under it
            let t = (-(body(px, py - s * 0.012)) / (s * 0.02)).clamp(0.0, 1.0);
            over(&mut c, &mut alpha, [0.0; 3], 0.30 * smooth(t));

            let d = body(px, py);
            let cover = (0.5 - d).clamp(0.0, 1.0);
            if cover > 0.0 {
                let (_, _, ny) = squircle(px, py, cx, cy, sc.a);
                let depth = -d;
                let across = (0.55 * (py - (cy - sc.a)) / (2.0 * sc.a)
                    + 0.45 * (px - (cx - sc.a)) / (2.0 * sc.a))
                    .clamp(0.0, 1.0);
                let mut col = mix(rgb(BODY_TOP), rgb(BODY_BOTTOM), smooth(across));
                // a soft light from above
                let lx = (px - cx) / sc.a;
                let ly = (py - (cy - 0.55 * sc.a)) / sc.a;
                let glow = (-(lx * lx + ly * ly) * 1.6).exp();
                col = mix(col, [1.0; 3], 0.16 * sc.detail * glow * glow);
                // the rim: a line of light along the top edge, a shade along the bottom
                let up = (-ny).clamp(0.0, 1.0);
                let down = ny.clamp(0.0, 1.0);
                col = mix(
                    col,
                    [1.0; 3],
                    0.62 * sc.detail * up * (-depth / (s * 0.0045)).exp(),
                );
                col = mix(
                    col,
                    [1.0; 3],
                    0.10 * sc.detail * up * (-depth / (s * 0.05)).exp(),
                );
                col = mix(
                    col,
                    [0.0; 3],
                    0.26 * sc.detail * down * (-depth / (s * 0.035)).exp(),
                );
                over(&mut c, &mut alpha, col, cover);
            }

            for &i in &order {
                let tile = &tiles[i];
                // nothing of a tile reaches further than this
                if px < tile.x0 - blur
                    || px > tile.x1 + blur
                    || py < tile.y0 - drop - blur
                    || py > tile.y1 + slab
                {
                    continue;
                }
                let (tcx, tcy) = ((tile.x0 + tile.x1) * 0.5, (tile.y0 + tile.y1) * 0.5);
                let (thw, thh) = ((tile.x1 - tile.x0) * 0.5, (tile.y1 - tile.y0) * 0.5);
                let rad = (thw.min(thh) * 0.2).max(0.7);
                let face = |qx: f32, qy: f32| sd_round_rect(qx, qy, tcx, tcy, thw, thh, rad);

                // its shadow, on the body and on the tiles under it
                let t = (-face(px, py - drop) / blur).clamp(0.0, 1.0);
                let shade = 0.40 * sc.detail * smooth(t);
                for v in &mut c {
                    *v *= 1.0 - shade;
                }

                // the side of the slab
                if slab > 0.0 {
                    let cover = (0.5 - face(px, py - slab)).clamp(0.0, 1.0);
                    if cover > 0.0 {
                        let t = ((py - (tile.y1 - rad * 0.3)) / (slab + rad)).clamp(0.0, 1.0);
                        let mut col = mix(tile.bottom, [0.0; 3], 0.30 + 0.22 * t);
                        col = mix(col, [0.0; 3], 0.10);
                        over(&mut c, &mut alpha, col, cover);
                    }
                }

                // the top
                let d = face(px, py);
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover > 0.0 {
                    let (nx, ny) = normal(face, px, py);
                    let depth = -d;
                    let (w, h) = (tile.x1 - tile.x0, tile.y1 - tile.y0);
                    let mut col = mix(tile.top, tile.bottom, smooth((py - tile.y0) / h * 1.1));
                    // lit from above: lighter at the top of the tile, fading
                    // by three quarters of the way down
                    let from_top = ((py - tile.y0) / (h * 0.78)).clamp(0.0, 1.0);
                    let to_side =
                        smooth((px - tile.x0) / (w * 0.10)) * smooth((tile.x1 - px) / (w * 0.10));
                    col = mix(col, [1.0; 3], 0.24 * (1.0 - from_top * from_top) * to_side);
                    // the specular line along the top edge
                    col = mix(
                        col,
                        [1.0; 3],
                        0.80 * sc.detail * (-ny).clamp(0.0, 1.0) * (-depth / (s * 0.0050)).exp(),
                    );
                    // the left edge catches a little light, the right is
                    // turned from it
                    let along = (-depth / (s * 0.0024)).exp();
                    col = mix(
                        col,
                        [1.0; 3],
                        0.14 * sc.detail * (-nx).clamp(0.0, 1.0) * along,
                    );
                    col = mix(col, [0.0; 3], 0.10 * sc.detail * nx.clamp(0.0, 1.0) * along);
                    // and the bottom edge is in its own shadow
                    col = mix(
                        col,
                        [0.0; 3],
                        0.22 * sc.detail * ny.clamp(0.0, 1.0) * (-depth / (s * 0.014)).exp(),
                    );
                    over(&mut c, &mut alpha, col, cover);
                }
            }

            // a hairline round the body, so that it stands out on any ground
            let half = (s * 0.0009).max(0.35);
            let stroke = (1.0 - d.abs() / half).clamp(0.0, 1.0);
            over(&mut c, &mut alpha, [0.0; 3], 0.30 * stroke);

            pixels.extend_from_slice(&if alpha > 1e-5 {
                [
                    (c[0] / alpha * 255.0 + 0.5) as u8,
                    (c[1] / alpha * 255.0 + 0.5) as u8,
                    (c[2] / alpha * 255.0 + 0.5) as u8,
                    (alpha * 255.0 + 0.5) as u8,
                ]
            } else {
                [0, 0, 0, 0]
            });
        }
    }
    Rgba {
        width: size,
        height: size,
        pixels,
    }
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn smooth(t: f32) -> f32 {
    let t = clamp01(t);
    t * t * (3.0 - 2.0 * t)
}

const fn rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
    ]
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// `over` composites a premultiplied colour onto another.
fn over(under: &mut [f32; 3], alpha: &mut f32, top: [f32; 3], cover: f32) {
    if cover <= 0.0 {
        return;
    }
    for (u, t) in under.iter_mut().zip(top) {
        *u = t * cover + *u * (1.0 - cover);
    }
    *alpha = cover + *alpha * (1.0 - cover);
}

/// The squircle of the macOS icon grid, |x/a|⁵ + |y/a|⁵ = 1: its approximate
/// signed distance — negative inside — and its outward normal.
fn squircle(px: f32, py: f32, cx: f32, cy: f32, a: f32) -> (f32, f32, f32) {
    let ux = ((px - cx) / a).abs();
    let uy = ((py - cy) / a).abs();
    let m = ux.powi(5) + uy.powi(5);
    if m <= 0.0 {
        return (-a, 0.0, -1.0);
    }
    let k = m.powf(0.2);
    // the slope of k: k over m times the slope of m
    let gx = k / m * ux.powi(4) * (px - cx).signum() / a;
    let gy = k / m * uy.powi(4) * (py - cy).signum() / a;
    let g = (gx * gx + gy * gy).sqrt();
    ((k - 1.0) / g, gx / g, gy / g)
}

/// Signed distance to a rounded rectangle (negative inside).
fn sd_round_rect(px: f32, py: f32, cx: f32, cy: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hw - r);
    let qy = (py - cy).abs() - (hh - r);
    qx.max(qy).min(0.0) + (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() - r
}

/// The outward normal of a distance field, by the slope of it.
fn normal(f: impl Fn(f32, f32) -> f32, px: f32, py: f32) -> (f32, f32) {
    let dx = f(px + 0.5, py) - f(px - 0.5, py);
    let dy = f(px, py + 0.5) - f(px, py - 0.5);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 1e-9 {
        (0.0, 0.0)
    } else {
        (dx / l, dy / l)
    }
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

    /// The pixel a point of the canvas falls in.
    fn at(img: &Rgba, x: f32, y: f32) -> [u8; 4] {
        px(img, x.floor() as u32, y.floor() as u32)
    }

    /// How white the whitest solid pixel is: the least of its channels.
    fn whitest(img: &Rgba) -> u8 {
        img.pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|c| c[3] == 255)
            .map(|c| c[0].min(c[1]).min(c[2]))
            .max()
            .unwrap()
    }

    #[test]
    fn the_body_is_a_squircle_on_the_macos_grid() {
        for size in [16u32, 32, 128, 512] {
            let img = render(size);
            assert_eq!(img.pixels.len(), (size * size * 4) as usize);
            let (s, a) = (size as f32, scale_of(size).a);
            // the corners of the canvas are clear, the centre is the mark
            assert_eq!(px(&img, 0, 0)[3], 0);
            assert_eq!(px(&img, size / 2, size / 2)[3], 255, "at {size}px");
            // and so is the corner of the body's own square, which the
            // squircle cuts away
            assert_eq!(at(&img, s * 0.5 - a, s * 0.5 - a)[3], 0, "at {size}px");
            // while a little in from the middle of each side it is solid
            let e = s * 0.5 - a + 2.0;
            for (x, y) in [
                (e, s * 0.5),
                (s - e, s * 0.5),
                (s * 0.5, e),
                (s * 0.5, s - e),
            ] {
                assert_eq!(at(&img, x, y)[3], 255, "at {size}px, {x:.1} {y:.1}");
            }
        }
    }

    #[test]
    fn every_size_covers_the_same_share_of_its_canvas() {
        for size in [16u32, 32, 64, 128, 256] {
            let img = render(size);
            let cover: u64 = img
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| u64::from(c[3]))
                .sum();
            let share = cover as f64 / (f64::from(size * size) * 255.0);
            assert!(0.56 < share && share < 0.72, "{size}px: {share:.3}");
        }
    }

    #[test]
    fn the_body_turns_from_indigo_to_violet() {
        let img = render(256);
        let sc = scale_of(256);
        // in the margin at either side of the tiles, the same height
        let left = at(&img, 128.0 - sc.a + sc.margin * 0.4, 96.0);
        let right = at(&img, 128.0 + sc.a - sc.margin * 0.4, 96.0);
        // blue either way, and the right side visibly the redder
        assert!(left[2] > 200 && right[2] > 200, "{left:?} {right:?}");
        assert!(right[0] > left[0] + 30, "{left:?} {right:?}");
    }

    #[test]
    fn six_glazed_tiles_lie_on_the_body_largest_first() {
        for size in [32u32, 128, 256] {
            let img = render(size);
            let tiles = tiles(size);
            assert_eq!(tiles.len(), WEIGHTS.len());
            let sc = scale_of(size);
            for (i, t) in tiles.iter().enumerate() {
                // inside the body
                let (mid, a) = (size as f32 * 0.5, sc.a);
                assert!(t.x0 > mid - a && t.x1 < mid + a, "{size}px tile {i}");
                assert!(t.y0 > mid - a && t.y1 < mid + a, "{size}px tile {i}");
                // four fifths down the tile it has its deep colour
                let c = at(&img, (t.x0 + t.x1) * 0.5, t.y0 + (t.y1 - t.y0) * 0.8);
                let want = rgb(GLAZE[i][1]);
                for k in 0..3 {
                    let diff = (i32::from(c[k]) - (want[k] * 255.0) as i32).abs();
                    assert!(diff <= 12, "{size}px tile {i}: {c:?} vs {want:?}");
                }
            }
        }
    }

    #[test]
    fn the_tiles_have_a_specular_line_from_a_certain_size() {
        // at 256 px the line along the top of a tile is whiter than anything
        // the glaze has at 16 px, where none is drawn
        assert!(whitest(&render(256)) > whitest(&render(16)) + 20);
    }

    #[test]
    fn the_tiles_of_the_small_sizes_lie_on_whole_pixels() {
        for size in [16u32, 32] {
            let tiles = tiles(size);
            for t in &tiles {
                for e in [t.x0, t.y0, t.x1, t.y1] {
                    assert_eq!(e.fract(), 0.0, "{size}px: {e}");
                }
                assert!(t.x1 - t.x0 >= 1.0 && t.y1 - t.y0 >= 1.0, "{size}px: {t:?}");
            }
            for (i, p) in tiles.iter().enumerate() {
                for (j, q) in tiles.iter().enumerate().skip(i + 1) {
                    // a pixel of body between any two, one way or the other
                    let apart = p.x1 + 1.0 <= q.x0
                        || q.x1 + 1.0 <= p.x0
                        || p.y1 + 1.0 <= q.y0
                        || q.y1 + 1.0 <= p.y0;
                    assert!(apart, "{size}px: tiles {i} and {j}");
                }
            }
        }
    }

    #[test]
    fn a_pixel_of_the_body_shows_between_the_tiles_at_the_small_sizes() {
        for size in [16u32, 32] {
            let img = render(size);
            let tiles = tiles(size);
            let (big, under) = (&tiles[0], &tiles[1]);
            // the pink tile lies right under the lilac one
            assert_eq!(under.y0, big.y1 + 1.0, "{size}px");
            // the pixel between them, under the middle of the upper one
            let x = ((big.x0 + big.x1) * 0.5).floor();
            let between = at(&img, x, big.y1);
            // is the body's own colour — no shadow of the tile above it
            let (s, a) = (size as f32, scale_of(size).a);
            let across = (0.55 * (big.y1 + 0.5 - (s * 0.5 - a)) / (2.0 * a)
                + 0.45 * (x + 0.5 - (s * 0.5 - a)) / (2.0 * a))
                .clamp(0.0, 1.0);
            let want = mix(rgb(BODY_TOP), rgb(BODY_BOTTOM), smooth(across));
            assert_eq!(between[3], 255, "{size}px: {between:?}");
            for k in 0..3 {
                let diff = (i32::from(between[k]) - (want[k] * 255.0) as i32).abs();
                assert!(diff <= 8, "{size}px: {between:?} vs {want:?}");
            }
        }
    }
}
