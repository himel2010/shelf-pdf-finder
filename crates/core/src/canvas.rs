//! Small drawing library on top of tiny-skia: lines, circles, rects, glyph
//! blitting, marching-squares contours, fBm noise and bilinear sampling.
//! All engines share these primitives. Canvas is y-down (top-left origin),
//! identical to the reference PIL rendering.

use crate::palette::Rgb;
use tiny_skia::{
    FillRule, Paint, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform,
};

pub type C = tiny_skia::Color;

pub fn color(c: Rgb) -> C {
    C::from_rgba8(c.r, c.g, c.b, 255)
}

pub fn color_a(c: Rgb, alpha: f32) -> C {
    C::from_rgba8(c.r, c.g, c.b, (alpha * 255.0).round().clamp(0.0, 255.0) as u8)
}

pub fn solid(c: Rgb) -> Paint<'static> {
    let mut p = Paint::default();
    p.anti_alias = true;
    p.set_color(color(c));
    p
}

pub fn solid_a(c: Rgb, alpha: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.anti_alias = true;
    p.set_color(color_a(c, alpha));
    p
}

/// Stroke a single line segment.
pub fn line(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, paint: &Paint) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    if let Some(path) = pb.finish() {
        let stroke = Stroke {
            width: w.max(0.6),
            ..Stroke::default()
        };
        pm.stroke_path(&path, paint, &stroke, Transform::identity(), None);
    }
}

/// Stroke an open polyline through the given points.
pub fn polyline(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, paint: &Paint) {
    if pts.len() < 2 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(pts[0].0, pts[0].1);
    for p in &pts[1..] {
        pb.line_to(p.0, p.1);
    }
    if let Some(path) = pb.finish() {
        let stroke = Stroke {
            width: w.max(0.6),
            ..Stroke::default()
        };
        pm.stroke_path(&path, paint, &stroke, Transform::identity(), None);
    }
}

/// Filled circle.
pub fn fill_circle(pm: &mut Pixmap, x: f32, y: f32, r: f32, paint: &Paint) {
    let mut pb = PathBuilder::new();
    pb.push_circle(x, y, r.max(0.3));
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
    }
}

/// Outlined circle.
pub fn stroke_circle(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, paint: &Paint) {
    let mut pb = PathBuilder::new();
    pb.push_circle(x, y, r.max(0.3));
    if let Some(path) = pb.finish() {
        pm.stroke_path(
            &path,
            paint,
            &Stroke { width: w.max(0.6), ..Stroke::default() },
            Transform::identity(),
            None,
        );
    }
}

/// Filled axis-aligned rectangle.
pub fn fill_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, paint: &Paint) {
    let mut pb = PathBuilder::new();
    pb.push_rect(tiny_skia::Rect::from_xywh(x, y, w.max(0.3), h.max(0.3)).unwrap());
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
    }
}

/// Rectangle outline.
pub fn stroke_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, lw: f32, paint: &Paint) {
    let mut pb = PathBuilder::new();
    pb.push_rect(tiny_skia::Rect::from_xywh(x, y, w.max(0.3), h.max(0.3)).unwrap());
    if let Some(path) = pb.finish() {
        pm.stroke_path(
            &path,
            paint,
            &Stroke { width: lw.max(0.6), ..Stroke::default() },
            Transform::identity(),
            None,
        );
    }
}

/// Filled rounded rectangle.
pub fn fill_rounded_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, paint: &Paint) {
    let mut pb = PathBuilder::new();
    push_rounded_rect(&mut pb, x, y, w, h, r);
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn push_rounded_rect(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.clamp(0.0, (w.min(h) / 2.0).max(0.0));
    let (x0, y0, x1, y1) = (x, y, x + w, y + h);
    pb.move_to(x0 + r, y0);
    pb.line_to(x1 - r, y0);
    pb.quad_to(x1, y0, x1, y0 + r);
    pb.line_to(x1, y1 - r);
    pb.quad_to(x1, y1, x1 - r, y1);
    pb.line_to(x0 + r, y1);
    pb.quad_to(x0, y1, x0, y1 - r);
    pb.line_to(x0, y0 + r);
    pb.quad_to(x0, y0, x0 + r, y0);
}

/// Quadratic Bezier curve approximating an "arc3" connection: control point
/// offset from the midpoint perpendicular by `rad` times the chord length.
pub fn quad_edge_points(x0: f32, y0: f32, x1: f32, y1: f32, rad: f32, n: usize) -> Vec<(f32, f32)> {
    let mx = (x0 + x1) / 2.0;
    let my = (y0 + y1) / 2.0;
    let dx = x1 - x0;
    let dy = y1 - y0;
    // perpendicular of (dx, dy) scaled by rad * |chord| (matplotlib arc3)
    let len = (dx * dx + dy * dy).sqrt();
    let cx = mx + rad * (-dy) / len.max(1e-9) * len;
    let cy = my + rad * dx / len.max(1e-9) * len;
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let mt = 1.0 - t;
        pts.push((
            mt * mt * x0 + 2.0 * mt * t * cx + t * t * x1,
            mt * mt * y0 + 2.0 * mt * t * cy + t * t * y1,
        ));
    }
    pts
}

pub fn stroke_quad_curve(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, rad: f32, w: f32, paint: &Paint) {
    polyline(pm, &quad_edge_points(x0, y0, x1, y1, rad, 24), w, paint);
}

/// Blit a straight-alpha coverage bitmap (fontdue glyph) as coloured ink.
pub fn blit_coverage(pm: &mut Pixmap, cov: &[u8], cw: usize, ch: usize, x: i32, y: i32, c: Rgb) {
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    for row in 0..ch as i32 {
        let py = y + row;
        if py < 0 || py >= h {
            continue;
        }
        for col in 0..cw as i32 {
            let px = x + col;
            if px < 0 || px >= w {
                continue;
            }
            let a = cov[(row * cw as i32 + col) as usize] as u32;
            if a == 0 {
                continue;
            }
            let idx = (py * w + px) as usize * 4;
            let data = pm.data_mut();
            // premultiplied over
            let da = data[idx + 3] as u32;
            let out_a = a + ((255 - a) * da + 127) / 255;
            if out_a == 0 {
                continue;
            }
            for k in 0..3 {
                let dst = data[idx + k] as u32;
                let src = c.idx(k) as u32 * a / 255;
                let dst_p = dst * da / 255;
                let out_p = src + ((255 - a) * dst_p + 127) / 255;
                data[idx + k] = ((out_p * 255 + out_a / 2) / out_a) as u8;
            }
            data[idx + 3] = out_a as u8;
        }
    }
}

impl Rgb {
    #[inline]
    pub fn idx(&self, k: usize) -> u8 {
        match k {
            0 => self.r,
            1 => self.g,
            _ => self.b,
        }
    }
}

// ---------------------------------------------------------------------------
// field helpers — shared by the simulation engines

/// Bilinear sample of a row-major `w x h` field at float coordinates,
/// clamped at the edges (mirrors the reference `_sample`).
pub fn sample_bilinear(f: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32 {
    let x = x.clamp(0.0, (w as f32 - 1.001).max(0.0));
    let y = y.clamp(0.0, (h as f32 - 1.001).max(0.0));
    let xi = x.floor() as usize;
    let yi = y.floor() as usize;
    let xi1 = (xi + 1).min(w - 1);
    let yi1 = (yi + 1).min(h - 1);
    let fx = x - xi as f32;
    let fy = y - yi as f32;
    let v00 = f[yi * w + xi];
    let v10 = f[yi * w + xi1];
    let v01 = f[yi1 * w + xi];
    let v11 = f[yi1 * w + xi1];
    v00 * (1.0 - fx) * (1.0 - fy) + v10 * fx * (1.0 - fy) + v01 * (1.0 - fx) * fy + v11 * fx * fy
}

/// Fractional Brownian motion on a `size x size` grid: stacked octaves of
/// bilinearly interpolated low-resolution random grids (mirrors `_fbm`).
pub fn fbm(rng: &mut crate::pcg::Pcg64, size: usize, octaves: usize, base: usize) -> Vec<f32> {
    let mut total = vec![0.0f32; size * size];
    let mut amp = 1.0f32;
    let mut norm = 0.0f32;
    for o in 0..octaves {
        let n = (base * (1usize << o)).max(3);
        let mut grid = vec![0.0f32; n * n];
        for v in grid.iter_mut() {
            *v = rng.f64() as f32;
        }
        let s = n as f32 / size as f32;
        for y in 0..size {
            let gy = y as f32 * s;
            let y0 = gy.floor() as usize;
            let y1 = (y0 + 1).min(n - 1);
            let fy = gy - y0 as f32;
            for x in 0..size {
                let gx = x as f32 * s;
                let x0 = gx.floor() as usize;
                let x1 = (x0 + 1).min(n - 1);
                let fx = gx - x0 as f32;
                let v = grid[y0 * n + x0] * (1.0 - fx) * (1.0 - fy)
                    + grid[y0 * n + x1] * fx * (1.0 - fy)
                    + grid[y1 * n + x0] * (1.0 - fx) * fy
                    + grid[y1 * n + x1] * fx * fy;
                total[y * size + x] += amp * v;
            }
        }
        norm += amp;
        amp *= 0.5;
    }
    for v in total.iter_mut() {
        *v /= norm;
    }
    total
}

/// Marching squares: emit contour segments `(x0, y0, x1, y1)` in grid
/// coordinates for the given level. Row-major field, `w` cells wide.
/// (Segments are drawn individually; at these grid densities the joins are
/// visually seamless — same output character as the reference contouring.)
pub fn contour_segments(field: &[f32], w: usize, h: usize, level: f32) -> Vec<(f32, f32, f32, f32)> {
    let mut segs = Vec::new();
    let interp = |a: f32, b: f32| -> f32 {
        let d = b - a;
        if d.abs() < 1e-12 {
            0.5
        } else {
            ((level - a) / d).clamp(0.0, 1.0)
        }
    };
    for j in 0..h.saturating_sub(1) {
        for i in 0..w.saturating_sub(1) {
            let v00 = field[j * w + i];         // (i, j)
            let v10 = field[j * w + i + 1];     // (i+1, j)
            let v11 = field[(j + 1) * w + i + 1]; // (i+1, j+1)
            let v01 = field[(j + 1) * w + i];   // (i, j+1)
            let mut idx = 0;
            if v00 > level { idx |= 1; }
            if v10 > level { idx |= 2; }
            if v11 > level { idx |= 4; }
            if v01 > level { idx |= 8; }
            if idx == 0 || idx == 15 {
                continue;
            }
            let fi = i as f32;
            let fj = j as f32;
            // edge points
            let e_top = (fi + interp(v00, v10), fj);
            let e_right = (fi + 1.0, fj + interp(v10, v11));
            let e_bottom = (fi + interp(v01, v11), fj + 1.0);
            let e_left = (fi, fj + interp(v00, v01));

            match idx {
                1 | 14 => segs.push((e_left.0, e_left.1, e_top.0, e_top.1)),
                2 | 13 => segs.push((e_top.0, e_top.1, e_right.0, e_right.1)),
                4 | 11 => segs.push((e_right.0, e_right.1, e_bottom.0, e_bottom.1)),
                8 | 7 => segs.push((e_bottom.0, e_bottom.1, e_left.0, e_left.1)),
                3 => segs.push((e_left.0, e_left.1, e_right.0, e_right.1)),
                12 => segs.push((e_left.0, e_left.1, e_right.0, e_right.1)),
                6 => segs.push((e_top.0, e_top.1, e_bottom.0, e_bottom.1)),
                9 => segs.push((e_top.0, e_top.1, e_bottom.0, e_bottom.1)),
                5 => { segs.push((e_left.0, e_left.1, e_top.0, e_top.1)); segs.push((e_right.0, e_right.1, e_bottom.0, e_bottom.1)); }
                10 => { segs.push((e_top.0, e_top.1, e_right.0, e_right.1)); segs.push((e_bottom.0, e_bottom.1, e_left.0, e_left.1)); }
                _ => {}
            }
        }
    }
    segs
}

/// Quantile of a copied slice (0..1). Linear interpolation, NumPy default.
pub fn quantile(field: &[f32], q: f64) -> f32 {
    let mut v: Vec<f32> = field.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if v.is_empty() {
        return 0.0;
    }
    let pos = q * (v.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let t = pos - lo as f64;
    (v[lo] as f64 * (1.0 - t) + v[hi] as f64 * t) as f32
}

/// Quantiles for a set of levels, rounded to 4 decimals and de-duplicated,
/// exactly like the reference (`np.round(np.quantile(...), 4)` + `sorted(set)`).
pub fn contour_levels(field: &[f32], qs: &[f64]) -> Vec<f32> {
    let mut levels: Vec<f32> = qs
        .iter()
        .map(|q| (quantile(field, *q) * 10000.0).round() / 10000.0)
        .collect();
    levels.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    levels.dedup_by(|a, b| a == b);
    levels
}

/// Paste `src` onto `dst` at integer offset with alpha blending.
pub fn paste(dst: &mut Pixmap, src: &Pixmap, x: i32, y: i32) {
    let paint = PixmapPaint::default();
    dst.draw_pixmap(x, y, src.as_ref(), &paint, Transform::identity(), None);
}

/// 3x3 box blur of a row-major f32 field (in place of matplotlib's bilinear
/// imshow smoothing for histogram images).
pub fn box_blur3(src: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0;
            let mut n = 0.0;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let yy = (y as i32 + dy).clamp(0, h as i32 - 1) as usize;
                    let xx = (x as i32 + dx).clamp(0, w as i32 - 1) as usize;
                    acc += src[yy * w + xx];
                    n += 1.0;
                }
            }
            out[y * w + x] = acc / n;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// image conversions

/// Convert a tiny-skia (premultiplied) pixmap to a straight-alpha RGBA image.
pub fn pixmap_to_image(pm: &Pixmap) -> image::RgbaImage {
    let w = pm.width() as u32;
    let h = pm.height() as u32;
    let mut img = image::RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let p = match pm.pixel(x, y) {
                Some(p) => p,
                None => continue,
            };
            let (r, g, b, a) = (p.red(), p.green(), p.blue(), p.alpha());
            let px = if a == 0 {
                image::Rgba([0u8, 0, 0, 0])
            } else if a == 255 {
                image::Rgba([r, g, b, a])
            } else {
                image::Rgba([
                    ((r as u32 * 255 + a as u32 / 2) / a as u32) as u8,
                    ((g as u32 * 255 + a as u32 / 2) / a as u32) as u8,
                    ((b as u32 * 255 + a as u32 / 2) / a as u32) as u8,
                    a,
                ])
            };
            img.put_pixel(x, y, px);
        }
    }
    img
}

/// Fine paper grain: add uniform noise of +-4 to every RGB pixel. Deterministic,
/// derived from the document seed (mirrors the reference `grain()`).
pub fn grain(mut img: image::RgbaImage, seed: u64) -> image::RgbaImage {
    let mut rng = crate::pcg::Pcg64::new(seed, seed.rotate_left(17));
    let mut next = || (rng.f64() * 9.0) as i32 - 4;
    for px in img.pixels_mut() {
        let (dr, dg, db) = (next(), next(), next());
        px.0[0] = (px.0[0] as i32 + dr).clamp(0, 255) as u8;
        px.0[1] = (px.0[1] as i32 + dg).clamp(0, 255) as u8;
        px.0[2] = (px.0[2] as i32 + db).clamp(0, 255) as u8;
    }
    img
}
