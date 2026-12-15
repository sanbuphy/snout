//! Squarified treemap layout (Bruls, Huizing & van Wijk, 2000).
//!
//! Produces near-square cells: given `weights` (sizes, **sorted descending**)
//! and a bounding rect, returns one rect per weight whose areas are
//! proportional to the weights.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    #[inline]
    pub fn area(&self) -> f64 {
        self.w as f64 * self.h as f64
    }
    #[inline]
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    #[inline]
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

/// Worst (largest) width/height aspect ratio of a candidate row placed along
/// the side of length `shortest`.
fn worst_ratio(shortest: f64, row: std::ops::Range<usize>, areas: &[f64]) -> f64 {
    let sum: f64 = areas[row.clone()].iter().sum();
    let thickness = sum / shortest; // row thickness measured along `shortest`
    let mut worst: f64 = 1.0;
    for &a in &areas[row] {
        let len = a / thickness; // extent along the long side
        let (hi, lo) = if thickness >= len {
            (thickness, len)
        } else {
            (len, thickness)
        };
        worst = worst.max(hi / lo);
    }
    worst
}

/// Lay `weights` out inside `bounds`. Weights must be sorted descending.
/// Zero-total or degenerate input yields zero-area rects (one per weight).
pub fn squarify(weights: &[f64], bounds: Rect) -> Vec<Rect> {
    let n = weights.len();
    if n == 0 {
        return Vec::new();
    }
    let total: f64 = weights.iter().sum();
    if total <= 0.0 || bounds.w <= 0.0 || bounds.h <= 0.0 {
        return vec![
            Rect {
                x: bounds.x,
                y: bounds.y,
                w: 0.0,
                h: 0.0
            };
            n
        ];
    }
    let scale = bounds.area() / total;
    let areas: Vec<f64> = weights.iter().map(|w| w * scale).collect();

    let mut out = Vec::with_capacity(n);
    let mut rect = bounds;
    // The far edges never move; using them directly for the last cell of a
    // strip keeps every cell inside the bounds (accumulated float error in
    // the near edges could otherwise push it out by a fraction of a pixel).
    let far_x = bounds.right();
    let far_y = bounds.bottom();
    let mut i = 0usize;
    while i < n {
        let shortest = rect.w.min(rect.h) as f64;
        // A "row" is a strip along the shorter side of the remaining rect.
        let vertical_strip = rect.w >= rect.h;

        // Grow the row greedily while the worst aspect ratio improves.
        let mut row_end = i + 1;
        let mut best = worst_ratio(shortest, i..row_end, &areas);
        while row_end < n {
            let candidate = worst_ratio(shortest, i..row_end + 1, &areas);
            if candidate <= best {
                best = candidate;
                row_end += 1;
            } else {
                break;
            }
        }

        if vertical_strip {
            let sum: f64 = areas[i..row_end].iter().sum();
            let w = ((sum / rect.h as f64) as f32).clamp(0.0, rect.w);
            let mut y = rect.y;
            let last = row_end - 1;
            for (k, &area) in areas.iter().enumerate().take(row_end).skip(i) {
                let remaining = (far_y - y).max(0.0);
                // the last cell ends exactly on the edge
                let bottom = if k == last {
                    far_y
                } else {
                    y + ((area / w as f64) as f32).min(remaining)
                };
                out.push(Rect {
                    x: rect.x,
                    y,
                    w,
                    h: (bottom - y).max(0.0),
                });
                y = bottom;
            }
            rect.x += w;
            rect.w = (far_x - rect.x).max(0.0);
        } else {
            let sum: f64 = areas[i..row_end].iter().sum();
            let h = ((sum / rect.w as f64) as f32).clamp(0.0, rect.h);
            let mut x = rect.x;
            let last = row_end - 1;
            for (k, &area) in areas.iter().enumerate().take(row_end).skip(i) {
                let remaining = (far_x - x).max(0.0);
                // the last cell ends exactly on the edge
                let right = if k == last {
                    far_x
                } else {
                    x + ((area / h as f64) as f32).min(remaining)
                };
                out.push(Rect {
                    x,
                    y: rect.y,
                    w: (right - x).max(0.0),
                    h,
                });
                x = right;
            }
            rect.y += h;
            rect.h = (far_y - rect.y).max(0.0);
        }
        i = row_end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn fills_bounds_and_is_proportional() {
        let w = vec![40.0, 30.0, 15.0, 10.0, 5.0];
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 80.0,
        };
        let out = squarify(&w, bounds);
        assert_eq!(out.len(), 5);

        let total: f64 = out.iter().map(|r| r.area()).sum();
        assert!(approx(total, 8000.0, 2.0), "covered area {total}");

        for r in &out {
            assert!(r.w > 0.0 && r.h > 0.0, "degenerate cell {r:?}");
            assert!(r.x >= 0.0 && r.y >= 0.0, "out of bounds {r:?}");
            assert!(
                r.right() <= 100.0 && r.bottom() <= 80.0,
                "out of bounds {r:?}"
            );
        }
        for (k, r) in out.iter().enumerate() {
            let expected = w[k] / 100.0 * 8000.0;
            assert!(
                approx(r.area(), expected, 8.0),
                "cell {k} area {} vs {expected}",
                r.area()
            );
        }
    }

    #[test]
    fn no_overlap() {
        let w = vec![40.0, 30.0, 15.0, 10.0, 5.0, 3.0, 2.0, 1.0];
        let bounds = Rect {
            x: 10.0,
            y: 20.0,
            w: 300.0,
            h: 150.0,
        };
        let out = squarify(&w, bounds);
        for i in 0..out.len() {
            for j in (i + 1)..out.len() {
                let a = &out[i];
                let b = &out[j];
                let overlap = a.x < b.right() - 0.001
                    && b.x < a.right() - 0.001
                    && a.y < b.bottom() - 0.001
                    && b.y < a.bottom() - 0.001;
                assert!(!overlap, "cells {i} and {j} overlap: {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn single_item_fills_exactly() {
        let out = squarify(
            &[1.0],
            Rect {
                x: 0.0,
                y: 0.0,
                w: 64.0,
                h: 32.0,
            },
        );
        assert_eq!(out.len(), 1);
        assert!(approx(out[0].area(), 64.0 * 32.0, 0.001));
    }

    /// Cells must never leave the bounds, not even by a float-rounding hair.
    #[test]
    fn cells_stay_exactly_inside_for_many_sizes() {
        let mut worst = 0.0f32;
        for seed in 1..60u32 {
            let mut w: Vec<f64> = (0..97)
                .map(|k| {
                    let x = (seed * 7919 + k * 104_729) as f64;
                    1.0 + (x * 0.618_033_988_7) % 1000.0
                })
                .collect();
            w.sort_by(|a, b| b.partial_cmp(a).unwrap());
            for (bw, bh) in [
                (1000.0_f32, 700.0),
                (333.5, 811.25),
                (97.75, 61.5),
                (4000.0, 13.0),
            ] {
                let bounds = Rect {
                    x: 10.25,
                    y: -3.5,
                    w: bw,
                    h: bh,
                };
                let out = squarify(&w, bounds);
                assert_eq!(out.len(), w.len());
                for r in &out {
                    assert!(r.w > 0.0 && r.h > 0.0, "degenerate {r:?}");
                    worst = worst
                        .max(bounds.x - r.x)
                        .max(bounds.y - r.y)
                        .max(r.right() - (bounds.x + bw))
                        .max(r.bottom() - (bounds.y + bh));
                }
            }
        }
        assert!(worst <= 0.0, "a cell leaves its bounds by {worst}");
    }

    #[test]
    fn zero_total_gives_zero_rects() {
        let out = squarify(
            &[0.0, 0.0],
            Rect {
                x: 0.0,
                y: 0.0,
                w: 10.0,
                h: 10.0,
            },
        );
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|r| r.area() == 0.0));
    }

    #[test]
    fn aspect_ratios_stay_reasonable() {
        let w: Vec<f64> = (1..=200).rev().map(|i| i as f64).collect();
        let out = squarify(
            &w,
            Rect {
                x: 0.0,
                y: 0.0,
                w: 1000.0,
                h: 700.0,
            },
        );
        let mut worst = 0.0f64;
        for r in &out {
            if r.area() <= 0.0 {
                continue;
            }
            let ar = (r.w / r.h).max(r.h / r.w) as f64;
            worst = worst.max(ar);
        }
        assert!(worst < 30.0, "worst aspect ratio {worst}");
    }
}
