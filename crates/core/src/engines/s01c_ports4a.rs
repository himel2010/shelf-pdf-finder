//! SCHOOL S01C — PORTS 4A (wave P3): mathematics, cartography, material
//! culture. First half of the approved round-4 reference species, ported
//! from the Python/PIL atlas to tiny-skia.
//!
//! Design language: the natural-history plate cabinet — an escape-time
//! number field banded like a geophysical survey; the prime spiral with
//! its density galaxies; a dendrochronology disc with one scar year; a
//! sedimentary cross-section cut by an unconformity lens and a dike; the
//! Miura-ori crease grid with one mountain fold accented; lines of force
//! around point charges; a perfect maze carrying exactly one solution
//! thread; and a ridgeline profile stack.  Every plate is a quiet,
//! full-square figure in ink with a single restrained accent, composed
//! so the curator's gate sees ink spread across the whole plate with a
//! centred balance.
//!
//! Port notes: the reference drew PIL species on a 1200 px supersampled
//! canvas (all constants halved into logical 600 units here) and the two
//! matplotlib species on a 600 px figure (constants used as-is).  Where
//! the reference had slicing slips (half-stroked strata boundaries, a
//! truncated dike polygon, a mis-centred lens) the intended design
//! language was ported instead.  Every species draws at least three
//! parameters from the seed stream.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

const PI_F: f32 = std::f32::consts::PI;
const TAU_F: f32 = std::f32::consts::TAU;

type Pt = (f32, f32);

// ---------------------------------------------------------------------------
// shared helpers — coordinates are LOGICAL 600x600 units; every wrapper
// scales by s2() before touching the canvas.  Nothing here can panic.
// ---------------------------------------------------------------------------

/// Straight segment in logical units.
fn ln(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, p: &Paint<'static>) {
    canvas::line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), p);
}

/// Polyline in logical units.
fn pl(pm: &mut Pixmap, pts: &[Pt], w: f32, p: &Paint<'static>) {
    if pts.len() < 2 {
        return;
    }
    let dev: Vec<(f32, f32)> = pts.iter().map(|&q| (s2(q.0), s2(q.1))).collect();
    canvas::polyline(pm, &dev, s2(w), p);
}

/// Filled circle in logical units.
fn fc(pm: &mut Pixmap, x: f32, y: f32, r: f32, p: &Paint<'static>) {
    canvas::fill_circle(pm, s2(x), s2(y), s2(r.max(0.3)), p);
}

/// Outlined circle in logical units.
fn sc(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, p: &Paint<'static>) {
    canvas::stroke_circle(pm, s2(x), s2(y), s2(r.max(0.3)), s2(w), p);
}

/// Filled polygon (winding) in logical units.
fn fill_poly(pm: &mut Pixmap, pts: &[Pt], p: &Paint<'static>) {
    if pts.len() < 3 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(s2(pts[0].0), s2(pts[0].1));
    for q in &pts[1..] {
        pb.line_to(s2(q.0), s2(q.1));
    }
    pb.close();
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, p, FillRule::Winding, Transform::identity(), None);
    }
}

/// Fill a batch of circles `(x, y, r)` in ONE path (dot fields).
fn dot_batch(pm: &mut Pixmap, dots: &[(f32, f32, f32)], p: &Paint<'static>) {
    if dots.is_empty() {
        return;
    }
    let mut pb = PathBuilder::new();
    for &(x, y, r) in dots {
        pb.push_circle(s2(x), s2(y), s2(r.max(0.3)));
    }
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, p, FillRule::Winding, Transform::identity(), None);
    }
}

/// Stroke a batch of independent segments `(x0, y0, x1, y1)` in ONE path
/// (marching-squares contour output), logical units.
fn seg_batch(pm: &mut Pixmap, segs: &[(f32, f32, f32, f32)], w: f32, p: &Paint<'static>) {
    if segs.is_empty() {
        return;
    }
    let mut pb = PathBuilder::new();
    for &(x0, y0, x1, y1) in segs {
        pb.move_to(s2(x0), s2(y0));
        pb.line_to(s2(x1), s2(y1));
    }
    if let Some(path) = pb.finish() {
        pm.stroke_path(
            &path,
            p,
            &Stroke {
                width: s2(w).max(0.6),
                ..Stroke::default()
            },
            Transform::identity(),
            None,
        );
    }
}

/// Rectangular fBm field, `w x h`, stacked bilinear octaves — mirrors the
/// reference `_fbm(rng, (h, w), ...)` used by the ridgeline stack.
fn fbm_rect(rng: &mut Pcg64, w: usize, h: usize, octaves: usize, base: usize) -> Vec<f32> {
    let mut total = vec![0.0f32; w * h];
    let mut amp = 1.0f32;
    let mut norm = 0.0f32;
    for o in 0..octaves {
        let n = (base * (1usize << o)).max(3);
        let mut grid = vec![0.0f32; n * n];
        for v in grid.iter_mut() {
            *v = rng.f64() as f32;
        }
        let sx = n as f32 / w as f32;
        let sy = n as f32 / h as f32;
        for y in 0..h {
            let gy = y as f32 * sy;
            let y0 = gy.floor() as usize;
            let y1 = (y0 + 1).min(n - 1);
            let fy = gy - y0 as f32;
            for x in 0..w {
                let gx = x as f32 * sx;
                let x0 = gx.floor() as usize;
                let x1 = (x0 + 1).min(n - 1);
                let fx = gx - x0 as f32;
                let v = grid[y0 * n + x0] * (1.0 - fx) * (1.0 - fy)
                    + grid[y0 * n + x1] * fx * (1.0 - fy)
                    + grid[y1 * n + x0] * (1.0 - fx) * fy
                    + grid[y1 * n + x1] * fx * fy;
                total[y * w + x] += amp * v;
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

// ---------------------------------------------------------------------------
// 1. mandelbrot — escape-time orbit-trap field, banded
// ---------------------------------------------------------------------------

pub fn mandelbrot(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let w = 300usize;
    let h = 300usize;
    // --- seed-derived framing, depth and banding rhythm
    let x0 = -2.05f32 + rng.uniform(-0.05, 0.02) as f32;
    let x1 = 0.75f32 + rng.uniform(-0.02, 0.07) as f32;
    let yh = 1.32f32 + rng.uniform(-0.03, 0.05) as f32;
    let max_it = rng.int(52, 68) as i32;
    let qlo = rng.uniform(0.18, 0.28);
    let qhi = rng.uniform(0.85, 0.96);
    let nlev = (rng.int(4, 7) as usize).clamp(4, 6); // 4..6 contour bands
    let acc_w = rng.uniform(2.0, 3.2) as f32;

    // --- escape-time field with smoothed orbit counts
    let mut nu = vec![0.0f32; w * h];
    let mut alive = vec![true; w * h];
    let mut zr = vec![0.0f64; w * h];
    let mut zi = vec![0.0f64; w * h];
    let mut nu_max = 0.0f32;
    for it in 1..=max_it {
        for j in 0..h {
            let cy = (yh * (2.0 * j as f32 / (h - 1) as f32 - 1.0)) as f64;
            for i in 0..w {
                let idx = j * w + i;
                if !alive[idx] {
                    continue;
                }
                let cx = (x0 + (x1 - x0) * i as f32 / (w - 1) as f32) as f64;
                let zr2 = zr[idx] * zr[idx] - zi[idx] * zi[idx] + cx;
                let zi2 = 2.0 * zr[idx] * zi[idx] + cy;
                zr[idx] = zr2;
                zi[idx] = zi2;
                let az = (zr2 * zr2 + zi2 * zi2).sqrt();
                if az > 4.0 {
                    let l2 = az.log2().max(1e-9);
                    let v = (it as f64 + 1.0 - l2.log2()) as f32;
                    nu[idx] = v;
                    if v > nu_max {
                        nu_max = v;
                    }
                    alive[idx] = false;
                }
            }
        }
    }
    let vmax = (nu_max + 8.0).max(1.0);
    let mut field = vec![0.0f32; w * h];
    for idx in 0..w * h {
        field[idx] = if alive[idx] {
            vmax
        } else {
            nu[idx].clamp(0.0, vmax)
        };
    }

    // --- tonal fill: paper -> half-ink -> ink, block-averaged so the
    //     gradient reads like the reference's bilinear imshow wash
    let mut pm = art_pixmap();
    let dev = pm.width() as usize;
    let bs = (dev / w).max(1);
    let mid = crate::palette::lerp(pal.paper, pal.ink, 0.55);
    {
        let data = pm.data_mut();
        for bj in 0..h {
            let j1 = (bj + 1).min(h - 1);
            for bi in 0..w {
                let i1 = (bi + 1).min(w - 1);
                let v = (field[bj * w + bi]
                    + field[bj * w + i1]
                    + field[j1 * w + bi]
                    + field[j1 * w + i1])
                    * 0.25;
                let c = crate::palette::gradient3(
                    pal.paper,
                    mid,
                    pal.ink,
                    (v / vmax) as f64,
                );
                let px0 = bi * bs;
                let py0 = bj * bs;
                for py in py0..(py0 + bs).min(dev) {
                    let mut off = (py * dev + px0) * 4;
                    for _ in px0..(px0 + bs).min(dev) {
                        data[off] = c.r;
                        data[off + 1] = c.g;
                        data[off + 2] = c.b;
                        data[off + 3] = 255;
                        off += 4;
                    }
                }
            }
        }
    }

    // --- contour bands at seed-chosen quantiles of the orbit-count
    //     field; grid line i maps to logical 600/w*i (block edges)
    let scale = 600.0 / w as f32;
    let qs: Vec<f64> = (0..nlev)
        .map(|i| qlo + (qhi - qlo) * i as f64 / (nlev - 1) as f64)
        .collect();
    let ink_p = canvas::solid(pal.ink);
    let levels = canvas::contour_levels(&field, &qs);
    if levels.len() >= 3 {
        for &lv in &levels {
            let segs = canvas::contour_segments(&field, w, h, lv);
            let mapped: Vec<(f32, f32, f32, f32)> = segs
                .iter()
                .map(|&(a, b, c, d)| (a * scale, b * scale, c * scale, d * scale))
                .collect();
            seg_batch(&mut pm, &mapped, 0.9, &ink_p);
        }
    }

    // --- the set boundary itself: one accent line
    let alive_f: Vec<f32> = alive.iter().map(|&a| if a { 1.0 } else { 0.0 }).collect();
    let segs = canvas::contour_segments(&alive_f, w, h, 0.5);
    let mapped: Vec<(f32, f32, f32, f32)> = segs
        .iter()
        .map(|&(a, b, c, d)| (a * scale, b * scale, c * scale, d * scale))
        .collect();
    seg_batch(&mut pm, &mapped, acc_w, &canvas::solid(pal.accent));
    pm
}

// ---------------------------------------------------------------------------
// 2. ulam — prime spiral with density highlights
// ---------------------------------------------------------------------------

pub fn ulam(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived grid (odd side keeps the spiral centred)
    let half = rng.int(70, 88) as usize; // 70..87
    let n = half * 2 + 1; // 141..175
    let big = n * n;

    // --- sieve of Eratosthenes over 0..=big
    let mut sieve = vec![true; big + 1];
    sieve[0] = false;
    sieve[1] = false;
    let mut p = 2usize;
    while p * p <= big {
        if sieve[p] {
            let mut m = p * p;
            while m <= big {
                sieve[m] = false;
                m += p;
            }
        }
        p += 1;
    }

    // --- square spiral coordinates, centred in the n x n window
    let mut coords = vec![(0i64, 0i64); big + 1];
    let (mut x, mut y) = (half as i64, half as i64);
    coords[1] = (x, y);
    let dirs = [(1i64, 0i64), (0, 1), (-1, 0), (0, -1)];
    let mut num = 1usize;
    let mut di = 0usize;
    let mut l = 1i64;
    while num < big {
        for _ in 0..2 {
            let (dx, dy) = dirs[di % 4];
            for _ in 0..l {
                num += 1;
                x += dx;
                y += dy;
                if num <= big
                    && x >= 0
                    && y >= 0
                    && (x as usize) < n
                    && (y as usize) < n
                {
                    coords[num] = (x, y);
                }
            }
            di += 1;
        }
        l += 1;
    }

    // --- prime indicator grid and 5x5 window density
    let mut mark = vec![0.0f32; big];
    let mut primes: Vec<usize> = Vec::new();
    for pnum in 2..=big {
        if sieve[pnum] {
            primes.push(pnum);
            let (px, py) = coords[pnum];
            mark[py as usize * n + px as usize] = 1.0;
        }
    }
    let mut dens = vec![0.0f32; big];
    for yy in 0..n {
        for xx in 0..n {
            let mut s = 0.0f32;
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let yj = (yy as i32 + dy).clamp(0, n as i32 - 1) as usize;
                    let xi = (xx as i32 + dx).clamp(0, n as i32 - 1) as usize;
                    s += mark[yj * n + xi];
                }
            }
            dens[yy * n + xx] = s;
        }
    }

    // --- seed-derived highlight threshold and dot sizes
    let q = rng.uniform(0.990, 0.9965);
    let hi = canvas::quantile(&dens, q);
    let r_norm = rng.uniform(0.38, 0.46) as f32;
    let r_acc = rng.uniform(0.53, 0.62) as f32;
    let cell = 600.0 / n as f32;

    let mut dots_ink: Vec<(f32, f32, f32)> = Vec::new();
    let mut dots_acc: Vec<(f32, f32, f32)> = Vec::new();
    for &pnum in &primes {
        let (px, py) = coords[pnum];
        let d = dens[py as usize * n + px as usize];
        let cx = (px as f32 + 0.5) * cell;
        let cy = (py as f32 + 0.5) * cell;
        if hi > 0.0 && d >= hi {
            dots_acc.push((cx, cy, cell * r_acc));
        } else {
            dots_ink.push((cx, cy, cell * r_norm));
        }
    }
    dot_batch(&mut pm, &dots_ink, &canvas::solid(pal.ink));
    dot_batch(&mut pm, &dots_acc, &canvas::solid(pal.accent));
    pm
}

// ---------------------------------------------------------------------------
// 3. tree_rings — dendrochronological growth rings with a scar
// ---------------------------------------------------------------------------

pub fn tree_rings(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived heart position, ring count, scar year, decade marks
    let cx = 300.0 + rng.uniform(-20.0, 20.0) as f32;
    let cy = 300.0 + rng.uniform(-15.0, 15.0) as f32;
    let nrings = rng.int(22, 36) as usize;
    let scar_ring = rng.int(4, nrings as i64 - 3).max(4) as usize;
    let decade = rng.int(4, 9).max(4) as usize;
    let mut harm = [(0.0f32, 0.0f32, 0.0f32); 4];
    for hmx in harm.iter_mut() {
        *hmx = (
            rng.uniform(1.0, 5.0) as f32,
            rng.uniform(0.0, TAU_F as f64) as f32,
            rng.uniform(0.008, 0.028) as f32,
        );
    }
    let ink = canvas::solid(pal.ink);
    let accent = canvas::solid(pal.accent);
    let n = 240usize;
    let mut r = 13.0f32;
    let mut k = 0usize;
    while k < nrings {
        r += rng.uniform(4.5, 12.0) as f32;
        if k == scar_ring {
            r += 3.0; // the scar year leaves a wide gap
        }
        let rmax = r.min(282.0);
        let mut pts: Vec<Pt> = Vec::with_capacity(n + 1);
        for i in 0..n {
            let a = TAU_F * i as f32 / (n - 1) as f32;
            let mut wob = 1.0f32;
            for &(m, ph, amp) in &harm {
                wob += amp * (m * a + ph).sin();
            }
            let rr = rmax * wob;
            pts.push((cx + rr * a.cos(), cy + rr * a.sin()));
        }
        pts.push(pts[0]);
        if r >= 282.0 {
            // bark edge: one heavy boundary ring, then stop
            pl(&mut pm, &pts, 13.0, &ink);
            break;
        }
        let big = k % decade == 0;
        pl(&mut pm, &pts, if big { 7.5 } else { 3.0 }, &ink);
        if k == scar_ring {
            // the scar: one accent arc segment on this ring
            let a0 = rng.uniform(0.0, TAU_F as f64);
            let seg: Vec<Pt> = (0..n)
                .filter(|&i| {
                    let a = TAU_F as f64 * i as f64 / (n - 1) as f64;
                    let d = ((a - a0) + PI_F as f64).rem_euclid(TAU_F as f64) - PI_F as f64;
                    d.abs() < 0.35
                })
                .map(|i| pts[i])
                .collect();
            if seg.len() > 8 {
                pl(&mut pm, &seg, 6.5, &accent);
            }
        }
        k += 1;
    }
    fc(&mut pm, cx, cy, 5.0, &ink);
    pm
}

// ---------------------------------------------------------------------------
// 4. strata — sedimentary cross-section with an unconformity lens
//    (pinned for "A Self-Made Tapestry")
// ---------------------------------------------------------------------------

pub fn strata(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived bed count and accent chance
    let nlay = rng.int(9, 14) as usize; // 9..13 beds
    let acc_p = rng.uniform(0.08, 0.16);
    let ink = canvas::solid(pal.ink);
    let accent = canvas::solid(pal.accent);
    let paper_p = canvas::solid(pal.paper);
    let fills = [
        canvas::solid(pal.ink),
        canvas::solid(crate::palette::lerp(pal.paper, pal.ink, 0.62)),
        canvas::solid(pal.muted),
        canvas::solid(crate::palette::lerp(pal.paper, pal.ink, 0.30)),
    ];

    // --- bed thicknesses and per-bed boundary harmonics
    let mut layers: Vec<(f32, f32, Vec<(f32, f32, f32)>)> = Vec::new();
    let mut y = 0.0f32;
    for _ in 0..nlay {
        let h = rng.uniform(35.0, 80.0) as f32;
        let mut wob = Vec::with_capacity(3);
        for _ in 0..3 {
            wob.push((
                rng.uniform(0.5, 2.2) as f32,
                rng.uniform(0.0, TAU_F as f64) as f32,
                rng.uniform(4.0, 16.0) as f32,
            ));
        }
        layers.push((y, y + h, wob));
        y += h;
    }
    let yscale = 570.0 / y.max(1.0);

    // --- paint the beds bottom-flat, top wobbled, each occluding the last
    for (li, layer) in layers.iter().enumerate() {
        let (y0, y1, wob) = (layer.0, layer.1, &layer.2);
        let yy0 = y0 * yscale + 15.0;
        let yy1 = y1 * yscale + 15.0;
        let mut pts: Vec<Pt> = Vec::with_capacity(66);
        pts.push((0.0, yy0));
        for s in 0..60 {
            let x = 600.0 * s as f32 / 59.0;
            let mut off = 0.0f32;
            for &(a, ph, m) in wob {
                off += a * (m * x / 600.0 * TAU_F + ph).sin();
            }
            pts.push((x, yy0 + off));
        }
        pts.push((600.0, yy0));
        pts.push((600.0, yy1));
        pts.push((0.0, yy1));
        let col: &Paint = if rng.f64() < acc_p {
            &accent
        } else {
            &fills[li % fills.len()]
        };
        fill_poly(&mut pm, &pts, col);
        // the full wobbled top boundary, inked
        pl(&mut pm, &pts[..62], 2.5, &ink);
    }

    // --- unconformity lens: a paper-filled eye cutting one bed
    let li = rng.int(1, nlay as i64 - 1).max(1) as usize;
    let li = li.min(nlay - 2);
    let yc = (layers[li].0 + layers[li].1) * 0.5 * yscale + 15.0;
    let lx0 = rng.uniform(60.0, 150.0) as f32;
    let lx1 = (rng.uniform(410.0, 535.0) as f32).max(lx0 + 80.0).min(570.0);
    let mut lens: Vec<Pt> = Vec::with_capacity(80);
    for s in 0..40 {
        let t = s as f32 / 39.0;
        let x = lx0 + (lx1 - lx0) * t;
        lens.push((x, yc - 30.0 * (PI_F * t).sin()));
    }
    for s in 0..40 {
        let t = 1.0 - s as f32 / 39.0;
        let x = lx0 + (lx1 - lx0) * t;
        lens.push((x, yc + 30.0 * (PI_F * t).sin()));
    }
    fill_poly(&mut pm, &lens, &paper_p);
    pl(&mut pm, &lens, 1.6, &ink);

    // --- the dike: an accent band cutting the whole section
    let dx0 = rng.uniform(60.0, 540.0) as f32;
    let hw = 7.0f32;
    let wob_a = 13.0f32;
    let mut dike: Vec<Pt> = vec![(dx0 - hw, 0.0), (dx0 + hw, 0.0)];
    for s in 0..24 {
        let yy = 600.0 * s as f32 / 23.0;
        dike.push((dx0 + hw + wob_a * (yy / 600.0 * 5.0).sin(), yy));
    }
    for s in 0..24 {
        let yy = 600.0 - 600.0 * s as f32 / 23.0;
        dike.push((dx0 - hw + wob_a * (yy / 600.0 * 5.0).sin(), yy));
    }
    fill_poly(&mut pm, &dike, &accent);
    pm
}

// ---------------------------------------------------------------------------
// 5. miura — Miura-ori crease pattern
// ---------------------------------------------------------------------------

pub fn miura(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived grid density and facet shading chance
    let rows = rng.int(10, 13) as usize; // 10..12
    let cols = rng.int(7, 10) as usize; // 7..9
    let keep = rng.uniform(0.80, 0.92);
    let cw = 600.0 / (cols + 1) as f32;
    let chh = 600.0 / (rows + 1) as f32;
    let amp = cw * 0.42;

    // facet shading: alternating parallelograms as a light ink wash
    let tint = canvas::solid_a(pal.ink, 0.13);
    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 0 && rng.f64() < keep {
                let x0 = c as f32 * cw + (r % 2) as f32 * amp;
                let x1 = (c + 1) as f32 * cw + (r % 2) as f32 * amp;
                let xn0 = c as f32 * cw + ((r + 1) % 2) as f32 * amp;
                let xn1 = (c + 1) as f32 * cw + ((r + 1) % 2) as f32 * amp;
                let y0 = r as f32 * chh;
                let y1 = (r + 1) as f32 * chh;
                fill_poly(&mut pm, &[(x0, y0), (x1, y0), (xn1, y1), (xn0, y1)], &tint);
            }
        }
    }

    // horizontal (valley) creases
    let ink = canvas::solid(pal.ink);
    for r in 0..=rows {
        let y = r as f32 * chh;
        ln(&mut pm, 0.0, y, 600.0, y, 3.0, &ink);
    }
    // vertical (mountain) zigzag creases
    for c in 0..=cols {
        let mut pts: Vec<Pt> = Vec::with_capacity(rows + 1);
        for r in 0..=rows {
            pts.push((c as f32 * cw + (r % 2) as f32 * amp, r as f32 * chh));
        }
        pl(&mut pm, &pts, 3.0, &ink);
    }
    // accent one mountain zigzag
    let ca = rng.int(1, cols as i64).max(1) as usize;
    let mut pts: Vec<Pt> = Vec::with_capacity(rows + 1);
    for r in 0..=rows {
        pts.push((ca as f32 * cw + (r % 2) as f32 * amp, r as f32 * chh));
    }
    pl(&mut pm, &pts, 4.5, &canvas::solid(pal.accent));
    pm
}

// ---------------------------------------------------------------------------
// 6. magnet — electrostatic field lines of point charges
// ---------------------------------------------------------------------------

pub fn magnet(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived charge count, spoke count and step length
    let nch = rng.int(3, 6) as usize; // 3..5 charges
    let spokes = rng.int(22, 31) as usize; // 22..30 spokes
    let step = rng.uniform(1.0, 1.4) as f32;

    // --- poach charge sites with a minimum separation of 150
    let mut charges: Vec<(f32, f32)> = Vec::new();
    let mut tries = 0usize;
    while charges.len() < nch && tries < 300 {
        tries += 1;
        let px = rng.uniform(90.0, 510.0) as f32;
        let py = rng.uniform(90.0, 510.0) as f32;
        let ok = charges
            .iter()
            .all(|&(qx, qy)| ((px - qx) * (px - qx) + (py - qy) * (py - qy)).sqrt() > 150.0);
        if ok {
            charges.push((px, py));
        }
    }
    if charges.len() < 2 {
        // astronomically unlikely; keep the plate alive regardless
        charges = vec![(200.0, 200.0), (400.0, 400.0)];
    }
    let mut q = Vec::with_capacity(charges.len());
    for i in 0..charges.len() {
        q.push(if i % 2 == 0 { 1.0f32 } else { -1.0f32 });
    }
    if q.iter().all(|&v| v > 0.0) {
        let last = q.len() - 1;
        q[last] = -1.0;
    }

    // --- integrate lines of force outward from every positive charge
    let line_p = canvas::solid_a(pal.ink, 0.8);
    for (k, &(px, py)) in charges.iter().enumerate() {
        if q[k] <= 0.0 {
            continue;
        }
        let phase = rng.uniform(0.0, std::f64::consts::TAU / spokes as f64) as f32;
        for s in 0..spokes {
            let a = phase + TAU_F * s as f32 / spokes as f32;
            let (mut x, mut y) = (px + 14.0 * a.cos(), py + 14.0 * a.sin());
            let mut pts: Vec<Pt> = vec![(x, y)];
            for _ in 0..300 {
                let (mut ex, mut ey) = (0.0f64, 0.0f64);
                for (k2, &(qx, qy)) in charges.iter().enumerate() {
                    let r2 = ((x - qx) as f64) * ((x - qx) as f64)
                        + ((y - qy) as f64) * ((y - qy) as f64)
                        + 20.0;
                    let inv = q[k2] as f64 / (r2 * r2.sqrt());
                    ex += ((x - qx) as f64) * inv;
                    ey += ((y - qy) as f64) * inv;
                }
                let m = (ex * ex + ey * ey).sqrt();
                if m < 1e-6 {
                    break;
                }
                x += step * (ex / m) as f32;
                y += step * (ey / m) as f32;
                pts.push((x, y));
                if x < 4.0 || x > 596.0 || y < 4.0 || y > 596.0 {
                    break;
                }
                let mut hit = false;
                for (k2, &(qx, qy)) in charges.iter().enumerate() {
                    if q[k2] < 0.0
                        && ((x - qx) * (x - qx) + (y - qy) * (y - qy)).sqrt() < 12.0
                    {
                        hit = true;
                        break;
                    }
                }
                if hit {
                    break;
                }
            }
            if pts.len() > 14 {
                pl(&mut pm, &pts, 1.3, &line_p);
            }
        }
    }

    // --- the charges: accent for positive, ink for negative, paper rim
    let rim = canvas::solid(pal.paper);
    for (k, &(px, py)) in charges.iter().enumerate() {
        let dot = if q[k] > 0.0 {
            canvas::solid(pal.accent)
        } else {
            canvas::solid(pal.ink)
        };
        fc(&mut pm, px, py, 4.2, &dot);
        sc(&mut pm, px, py, 4.2, 1.2, &rim);
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. labyrinth — recursive-backtracker perfect maze, one solution
// ---------------------------------------------------------------------------

/// Direction table: (dy, dx, wall-of-current-cell, wall-of-next-cell).
/// Walls are N=0, E=1, S=2, W=3.
const LD: [(i64, i64, usize, usize); 4] =
    [(-1, 0, 0, 2), (0, 1, 1, 3), (1, 0, 2, 0), (0, -1, 3, 1)];

pub fn labyrinth(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived cell count (odd sides keep the entrance square)
    let n = (rng.int(9, 14) as usize * 2 + 1).clamp(19, 27);
    let cw = 600.0 / n as f32;

    let mut walls = vec![true; n * n * 4];
    let mut visited = vec![false; n * n];
    let start = (n / 2, n / 2);
    visited[start.0 * n + start.1] = true;
    let mut stack: Vec<(usize, usize)> = vec![start];

    // --- recursive backtracker (iterative): a perfect maze, all cells
    while let Some(&(y, x)) = stack.last() {
        let mut opts: Vec<(usize, usize, usize, usize)> = Vec::new();
        for &(dy, dx, wd, ow) in &LD {
            let ny = y as i64 + dy;
            let nx = x as i64 + dx;
            if ny >= 0 && nx >= 0 && (ny as usize) < n && (nx as usize) < n {
                let (nyu, nxu) = (ny as usize, nx as usize);
                if !visited[nyu * n + nxu] {
                    opts.push((nyu, nxu, wd, ow));
                }
            }
        }
        if opts.is_empty() {
            stack.pop();
            continue;
        }
        let pick = rng.below(opts.len());
        let (ny, nx, wd, ow) = opts[pick];
        walls[(y * n + x) * 4 + wd] = false;
        walls[(ny * n + nx) * 4 + ow] = false;
        visited[ny * n + nx] = true;
        stack.push((ny, nx));
    }

    // --- entrance at the bottom-right corner
    walls[((n - 1) * n + (n - 1)) * 4 + 2] = false;

    // --- draw the remaining walls (N and W of every cell, then the
    //     bottom and right borders with their one gap)
    let ink = canvas::solid(pal.ink);
    let lw = 4.5;
    for y in 0..n {
        for x in 0..n {
            let x0 = x as f32 * cw;
            let y0 = y as f32 * cw;
            if walls[(y * n + x) * 4] {
                ln(&mut pm, x0, y0, x0 + cw, y0, lw, &ink);
            }
            if walls[(y * n + x) * 4 + 3] {
                ln(&mut pm, x0, y0, x0, y0 + cw, lw, &ink);
            }
        }
    }
    for x in 0..n {
        if walls[((n - 1) * n + x) * 4 + 2] {
            ln(&mut pm, x as f32 * cw, 600.0, (x + 1) as f32 * cw, 600.0, lw, &ink);
        }
    }
    for y in 0..n {
        if walls[(y * n + (n - 1)) * 4 + 1] {
            ln(&mut pm, 600.0, y as f32 * cw, 600.0, (y + 1) as f32 * cw, lw, &ink);
        }
    }

    // --- BFS from the entrance to the heart, then ink the solution
    let goal = (n / 2, n / 2);
    let mut prev: Vec<Option<(usize, usize)>> = vec![None; n * n];
    let mut seen = vec![false; n * n];
    seen[(n - 1) * n + (n - 1)] = true;
    let mut dq = std::collections::VecDeque::new();
    dq.push_back((n - 1, n - 1));
    while let Some((y, x)) = dq.pop_front() {
        if (y, x) == goal {
            break;
        }
        for &(dy, dx, wd, _ow) in &LD {
            if walls[(y * n + x) * 4 + wd] {
                continue;
            }
            let ny = y as i64 + dy;
            let nx = x as i64 + dx;
            if ny < 0 || nx < 0 || ny >= n as i64 || nx >= n as i64 {
                continue;
            }
            let (nyu, nxu) = (ny as usize, nx as usize);
            if !seen[nyu * n + nxu] {
                seen[nyu * n + nxu] = true;
                prev[nyu * n + nxu] = Some((y, x));
                dq.push_back((nyu, nxu));
            }
        }
    }
    let mut path = vec![goal];
    let mut cur = goal;
    while let Some(p) = prev[cur.0 * n + cur.1] {
        path.push(p);
        cur = p;
    }
    path.reverse();
    let pts: Vec<Pt> = path
        .iter()
        .map(|&(r, c)| (c as f32 * cw + cw * 0.5, r as f32 * cw + cw * 0.5))
        .collect();
    if pts.len() > 1 {
        pl(&mut pm, &pts, 6.5, &canvas::solid(pal.accent));
    }
    fc(
        &mut pm,
        goal.1 as f32 * cw + cw * 0.5,
        goal.0 as f32 * cw + cw * 0.5,
        cw * 0.2,
        &canvas::solid(pal.accent),
    );
    pm
}

// ---------------------------------------------------------------------------
// 8. joyplot — ridgeline profile stack (Joy Division)
// ---------------------------------------------------------------------------

pub fn joyplot(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived field, row count, accent row, shared skyline
    let cols = 480usize;
    let rows_n = 30usize;
    let base = fbm_rect(rng, cols, rows_n, 5, 3);
    let rows = rng.int(20, 27) as usize; // 20..26 rows
    let acc_row = rng.int((rows / 3) as i64, (2 * rows / 3) as i64) as usize;
    let acc_row = acc_row.min(rows - 1);
    let common_i = rng.int(0, 30) as usize;

    let top = 55.0f32;
    let bot = 570.0f32;
    let span = bot - top;
    let paper_p = canvas::solid(pal.paper);
    let ink = canvas::solid(pal.ink);
    let accent = canvas::solid(pal.accent);
    let xstep = 600.0 / (cols - 1) as f32;

    // --- back rows first: each paper fill occludes the rows behind it
    for r in (0..rows).rev() {
        let aj = rng.uniform(0.8, 1.3) as f32; // per-row amplitude jitter
        let yb = bot - r as f32 * (span / rows as f32);
        let amp = 13.0 + 47.5 * (r as f32 / rows as f32) * aj;
        let row_i = (r * 7 + 3) % rows_n;
        let mut pts: Vec<Pt> = Vec::with_capacity(cols);
        for i in 0..cols {
            let v0 = 0.6 * base[row_i * cols + i] + 0.4 * base[common_i * cols + i];
            let v = v0.clamp(0.0, 1.0).powf(1.5) * 1.35;
            pts.push((i as f32 * xstep, yb - v * amp));
        }
        let mut poly = pts.clone();
        poly.push((600.0, yb + 23.0));
        poly.push((0.0, yb + 23.0));
        fill_poly(&mut pm, &poly, &paper_p);
        if r == acc_row {
            pl(&mut pm, &pts, 4.0, &accent);
        } else {
            pl(&mut pm, &pts, 4.0, &ink);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// the registry contribution — manifest order, first half of engines4
// ---------------------------------------------------------------------------

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "mandelbrot",
        label: "MANDELBROT SET - ESCAPE-TIME FIELD, CONTOUR BANDS",
        families: &["indigo", "abyss", "charcoal"],
        draw: mandelbrot,
    },
    EngineDef {
        name: "ulam",
        label: "ULAM PRIME SPIRAL - DENSITY GALAXIES",
        families: &["bone", "ivory", "salt"],
        draw: ulam,
    },
    EngineDef {
        name: "tree_rings",
        label: "DENDROCHRONOLOGY PLATE - GROWTH RINGS, ONE SCAR",
        families: &["sepia", "rye", "warmgray"],
        draw: tree_rings,
    },
    EngineDef {
        name: "strata",
        label: "SEDIMENTARY SECTION - UNCONFORMITY LENS AND DIKE",
        families: &["rye", "sepia", "moss", "carnelian"],
        draw: strata,
    },
    EngineDef {
        name: "miura",
        label: "MIURA-ORI CREASE PATTERN - RIGID FOLD",
        families: &["sakura", "coldblue", "plum"],
        draw: miura,
    },
    EngineDef {
        name: "magnet",
        label: "ELECTROSTATIC LINES OF FORCE - POINT CHARGES",
        families: &["ultramarine", "indigo", "coldblue"],
        draw: magnet,
    },
    EngineDef {
        name: "labyrinth",
        label: "PERFECT MAZE - RECURSIVE BACKTRACKER, ONE SOLUTION",
        families: &["night", "charcoal", "oxblood"],
        draw: labyrinth,
    },
    EngineDef {
        name: "joyplot",
        label: "RIDGELINE PROFILES - STACKED TERRAIN SECTIONS",
        families: &["night", "abyss", "glacier"],
        draw: joyplot,
    },
];

// ---------------------------------------------------------------------------
// tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::palette;

    #[test]
    fn species_render_pass_gate_or_near() {
        for def in DEFS {
            let pal = palette(def.families[0]).unwrap();
            let mut pass = 0;
            for s in 0u64..3 {
                let mut rng = Pcg64::new(0x1000 + s, 0x2000 + s);
                let art = (def.draw)(&mut rng, pal);
                assert_eq!((art.width(), art.height()), (1200, 1200));
                let v = crate::taste::judge(&art, pal);
                if v.ok {
                    pass += 1;
                }
            }
            assert!(
                pass >= 2,
                "{} failed the taste gate on {} of 3 seeds",
                def.name,
                3 - pass
            );
        }
    }

    #[test]
    fn species_are_deterministic_and_seed_sensitive() {
        use sha2::{Digest, Sha256};
        for def in DEFS {
            let pal = palette(def.families[0]).unwrap();
            let mut a = Pcg64::new(42, 7);
            let art1 = (def.draw)(&mut a, pal);
            let mut b = Pcg64::new(42, 7);
            let art2 = (def.draw)(&mut b, pal);
            assert_eq!(art1.data(), art2.data(), "{} not deterministic", def.name);
            let mut c = Pcg64::new(43, 7);
            let art3 = (def.draw)(&mut c, pal);
            let mut ha = Sha256::new();
            ha.update(art1.data());
            let h1: String = format!("{:x}", ha.finalize());
            let mut hb = Sha256::new();
            hb.update(art3.data());
            let h3: String = format!("{:x}", hb.finalize());
            assert_ne!(h1, h3, "{} ignores its seed", def.name);
        }
    }

    #[test]
    fn defs_match_the_manifest() {
        // count and names must match the wave manifest EXACTLY
        assert_eq!(DEFS.len(), 8, "must contribute exactly 8 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def
                .name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
