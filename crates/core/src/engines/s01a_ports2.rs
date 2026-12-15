//! SCHOOL S01A — ROUND-4 PORTS, PART A: tiling, pattern and curve plates.
//!
//! Design language: the pattern-work drawer of the fourth round, ported
//! from the reference PIL/matplotlib engines — interlocking fields and
//! woven threads (seigaiha fish-scale fans, khatam-star girih with
//! octagon webs, Wang edge-matching strand tiles, translucent tartan
//! bands with paper hairlines) and ruled-curve instrument studies
//! (layered hypotrochoid rosettes, nested Gielis supershapes, modular
//! times-table chords inside a survey tick ring, a two-rail thread
//! envelope, a Vasarely checker bulge and three moire interference
//! kinds).  Each species keeps the composition logic, parameters and
//! randomness structure of its reference: PIL arc geometry is reproduced
//! by sampled polylines in the canvas y-down convention (degrees
//! clockwise from 3 o'clock), matplotlib y-up figures are flipped to
//! match, and 1200-space reference coordinates are halved into the
//! logical 600-space of this canvas.
//!
//! Shared conventions: logical 600x600 coordinates scaled 2x on draw;
//! primary marks at least 1.2 logical px wide at alpha >= 0.5 (plaid is
//! a wash field of translucent bands instead); paper fills only ever
//! occlude; content keeps the 5% margin breathing; every species draws
//! at least three parameters from the seed; no letters, no glyphs, no
//! unsafe code, no panics.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

const PI_F: f32 = std::f32::consts::PI;
const TAU_F: f32 = std::f32::consts::TAU;
const TAU_D: f64 = std::f64::consts::TAU;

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

/// Circular arc as a sampled polyline.  Angles are RADIANS in the PIL
/// convention of the reference engines: measured from 3 o'clock, sweeping
/// clockwise on the y-down canvas (plain atan2 in y-down space), so a
/// PIL `arc(180, 360)` becomes `arc_pts(.., PI, TAU, ..)`.
fn arc_pts(cx: f32, cy: f32, r: f32, a0: f64, a1: f64, n: usize) -> Vec<Pt> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            (
                cx + r * (a.cos() as f32),
                cy + r * (a.sin() as f32),
            )
        })
        .collect()
}

/// Append a closed polygon subpath (logical units) to a builder.
fn push_poly(pb: &mut PathBuilder, pts: &[Pt]) {
    if pts.is_empty() {
        return;
    }
    pb.move_to(s2(pts[0].0), s2(pts[0].1));
    for q in &pts[1..] {
        pb.line_to(s2(q.0), s2(q.1));
    }
    pb.close();
}

/// Finish a builder and fill it (winding) in one go.
fn fill_built(pm: &mut Pixmap, pb: PathBuilder, p: &Paint<'static>) {
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, p, FillRule::Winding, Transform::identity(), None);
    }
}

/// Closed polygon fill (winding) in logical units.
fn fill_poly(pm: &mut Pixmap, pts: &[Pt], p: &Paint<'static>) {
    if pts.len() < 3 {
        return;
    }
    let mut pb = PathBuilder::new();
    push_poly(&mut pb, pts);
    fill_built(pm, pb, p);
}

/// Cubic Bezier point at parameter t.
fn cubic(p0: Pt, p1: Pt, p2: Pt, p3: Pt, t: f32) -> Pt {
    let mt = 1.0 - t;
    let a = mt * mt * mt;
    let b = 3.0 * mt * mt * t;
    let c = 3.0 * mt * t * t;
    let d = t * t * t;
    (
        a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
        a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
    )
}

/// Cubic Bezier samples between p0..p3.
fn cubic_pts(p0: Pt, p1: Pt, p2: Pt, p3: Pt, n: usize) -> Vec<Pt> {
    let n = n.max(2);
    (0..=n)
        .map(|i| cubic(p0, p1, p2, p3, i as f32 / n as f32))
        .collect()
}

/// Linear-interpolated quantile of a sample (sorts in place).
fn qtile(v: &mut Vec<f64>, q: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    let pos = q.clamp(0.0, 1.0) * (n as f64 - 1.0);
    let lo = pos.floor() as usize;
    let hi = (lo + 1).min(n - 1);
    let t = pos - lo as f64;
    v[lo] * (1.0 - t) + v[hi] * t
}

/// Tartan band layout: (start, width) pairs tiling the plate with small
/// paper gaps — port of the reference band generator (its 1200-space
/// widths are halved into logical units).
fn weave_bands(rng: &mut Pcg64) -> Vec<(f32, f32)> {
    let mut pos = 0.0f32;
    let mut out = Vec::new();
    while pos < 600.0 {
        let w = ((rng.uniform(70.0, 300.0) as f32) * 0.5)
            .min(600.0 - pos)
            .max(2.0);
        out.push((pos, w));
        pos += w + (rng.uniform(0.0, 26.0) as f32) * 0.5;
    }
    out
}

// ---------------------------------------------------------------------------
// 1. seigaiha — overlapping fish-scale fans (Japanese wave pattern)
// ---------------------------------------------------------------------------

pub fn seigaiha(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let paper = canvas::solid(pal.paper);
    let ink = canvas::solid(pal.ink);
    let accent = canvas::solid(pal.accent);

    let rows = rng.int(8, 12).max(3); // 8..=11 fan rows
    let r = 600.0f32 / (rows as f32 * 0.62); // fan radius, logical
    let dy = r * 0.62; // row pitch (heavy vertical overlap)
    let accent_row = rng.int(0, rows) as usize;

    let mut y = r * 0.55;
    let mut ri = 0usize;
    while y < 600.0 + r * 0.4 {
        let mut x = -((ri % 2) as f32) * r; // odd rows offset half a fan
        while x < 600.0 + r {
            fc(&mut pm, x, y, r, &paper); // occluding paper disc
            for k in 0..4usize {
                let rr = r * (1.0 - 0.62 * k as f32 / 4.0);
                let w = if k == 0 {
                    (r * 0.11).max(3.0)
                } else {
                    (r * 0.075).max(3.0)
                };
                // short-circuit: the draw only happens on the accent row's
                // innermost ring, exactly as in the reference
                let acc = ri == accent_row && k == 3 && rng.f64() < 0.55;
                let p = if acc { &accent } else { &ink };
                let pts = arc_pts(x, y, rr, PI_F as f64, TAU_F as f64, 40);
                pl(&mut pm, &pts, w, p);
            }
            x += 2.0 * r;
        }
        y += dy;
        ri += 1;
    }
    pm
}

// ---------------------------------------------------------------------------
// 2. girih — khatam star-and-diamond tiling (Hankin polygons-in-contact)
// ---------------------------------------------------------------------------

pub fn girih(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let accent = canvas::solid(pal.accent);

    // seeded proportion jitters (the reference pinned these ratios; small
    // ranges hold the language while guaranteeing seed sensitivity
    // beyond the octagon-web coin flips)
    let rin_ratio = rng.uniform_f32(0.38, 0.46);
    let ro_ratio = rng.uniform_f32(0.215, 0.255);
    let dia_ratio = rng.uniform_f32(0.55, 0.70);

    let step = 150.0f32; // 5x5 cells over the 600 plate
    let r_big = step * 0.545; // khatam star outer radius
    let rin = r_big * rin_ratio; // khatam star inner radius

    for i in 0..5usize {
        for j in 0..5usize {
            let cx = step * (i as f32 + 0.5);
            let cy = step * (j as f32 + 0.5);
            // 16-point khatam star outline, outer/inner alternating
            let mut star: Vec<Pt> = Vec::with_capacity(17);
            for k in 0..16usize {
                let a = k as f32 * PI_F / 8.0 + PI_F / 16.0;
                let rr = if k % 2 == 0 { r_big } else { rin };
                star.push((cx + rr * a.cos(), cy + rr * a.sin()));
            }
            star.push(star[0]);
            pl(&mut pm, &star, 3.5, &ink);

            // octagonal web + accent diamond at some interior gap centres
            if (i + j) % 2 == 0 && rng.f64() < 0.85 {
                let gx = cx + step * 0.5;
                let gy = cy + step * 0.5;
                if gx < 600.0 && gy < 600.0 {
                    let ro = step * ro_ratio;
                    let mut oct: Vec<Pt> = Vec::with_capacity(9);
                    for k in 0..8usize {
                        let a = k as f32 * PI_F / 4.0 + PI_F / 8.0;
                        oct.push((gx + ro * a.cos(), gy + ro * a.sin()));
                    }
                    oct.push(oct[0]);
                    pl(&mut pm, &oct, 2.0, &ink);
                    let dr = ro * dia_ratio;
                    let dia = [
                        (gx, gy - dr),
                        (gx + dr, gy),
                        (gx, gy + dr),
                        (gx - dr, gy),
                        (gx, gy - dr),
                    ];
                    pl(&mut pm, &dia, 2.5, &accent);
                }
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 3. wang — edge-matching tile weave (Wang-style constraint tiling)
// ---------------------------------------------------------------------------

pub fn wang(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let accent = canvas::solid(pal.accent);

    let n = 10usize;
    let t = 600.0 / n as f32; // tile size
    let hw = 4.5; // thread weight

    // (n, e, s, w) open flags per tile — row-major
    let mut grid: Vec<Vec<(bool, bool, bool, bool)>> = Vec::with_capacity(n);
    for _ in 0..n {
        let mut row = Vec::with_capacity(n);
        for _ in 0..n {
            row.push((false, false, false, false));
        }
        grid.push(row);
    }
    let mut empties: Vec<(f32, f32)> = Vec::new();

    for i in 0..n {
        for j in 0..n {
            // west/north edges are inherited from the neighbours already
            // placed, so strands continue across tile borders
            let w_ = if j == 0 {
                rng.bernoulli(0.5)
            } else {
                grid[i][j - 1].1
            };
            let n_ = if i == 0 {
                rng.bernoulli(0.5)
            } else {
                grid[i - 1][j].2
            };
            let mut e_ = rng.bernoulli(0.5);
            let s_ = rng.bernoulli(0.5);
            if (w_ as i32 + n_ as i32 + e_ as i32 + s_ as i32) % 2 == 1 {
                e_ = !e_; // parity: every tile carries an even number of strands
            }
            grid[i][j] = (n_, e_, s_, w_);

            let (x0, y0) = (j as f32 * t, i as f32 * t);
            let (cx, cy) = (x0 + t * 0.5, y0 + t * 0.5);
            let edge = [(cx, y0), (x0 + t, cy), (cx, y0 + t), (x0, cy)]; // n e s w
            let mut on: Vec<usize> = Vec::with_capacity(4);
            if n_ {
                on.push(0);
            }
            if e_ {
                on.push(1);
            }
            if s_ {
                on.push(2);
            }
            if w_ {
                on.push(3);
            }
            if on.is_empty() {
                empties.push((cx, cy));
                continue;
            }
            let pairs: Vec<(usize, usize)> = if on.len() == 4 {
                match rng.int(0, 3) {
                    0 => vec![(0, 1), (2, 3)], // n-e and s-w quarter arcs
                    1 => vec![(0, 3), (1, 2)], // n-w and s-e quarter arcs
                    _ => vec![(0, 2), (1, 3)], // n-s and e-w straights
                }
            } else {
                vec![(on[0], on[1])]
            };
            for (a, b) in pairs {
                if (a == 0 && b == 2) || (a == 1 && b == 3) {
                    // opposite edges: one straight strand through the tile
                    ln(&mut pm, edge[a].0, edge[a].1, edge[b].0, edge[b].1, hw, &ink);
                } else {
                    // adjacent edges: quarter arc about the shared corner,
                    // PIL corner/angle table preserved
                    let key = if a <= b { (a, b) } else { (b, a) };
                    let (ccx, ccy, a0, a1) = match key {
                        (0, 1) => (x0 + t, y0, PI_F * 0.5, PI_F), // n-e: top-right
                        (0, 3) => (x0, y0, 0.0, PI_F * 0.5), // n-w: top-left
                        (1, 2) => (x0 + t, y0 + t, PI_F, PI_F * 1.5), // s-e: bottom-right
                        _ => (x0, y0 + t, PI_F * 1.5, TAU_F), // s-w: bottom-left
                    };
                    let pts = arc_pts(ccx, ccy, t * 0.5, a0 as f64, a1 as f64, 26);
                    pl(&mut pm, &pts, hw, &ink);
                }
            }
        }
    }
    // stranded-out tiles occasionally take a small accent seal
    for &(cx, cy) in &empties {
        if rng.f64() < 0.45 {
            fc(&mut pm, cx, cy, 3.5, &accent);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 4. plaid — woven tartan bands, over-under threads
// ---------------------------------------------------------------------------

pub fn plaid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let paper = canvas::solid(pal.paper);
    // thread tints as translucent ink-family washes — the reference
    // filled opaque tints (including paper); here the bands are washes
    // so the palette paper reads through the whole weave
    let tints = [
        canvas::solid_a(pal.ink, 0.24),
        canvas::solid_a(pal.accent, 0.20),
        canvas::solid_a(pal.muted, 0.16),
        canvas::solid_a(pal.ink, 0.10),
        canvas::solid_a(pal.ink, 0.05),
    ];
    let cum = [0.26f64, 0.48, 0.64, 0.85, 1.0];

    let vb = weave_bands(rng); // vertical threads
    let hb = weave_bands(rng); // horizontal threads

    for &(x, w) in &vb {
        let k = rng.weighted(&cum);
        canvas::fill_rect(&mut pm, s2(x), 0.0, s2(w), s2(600.0), &tints[k]);
    }
    for &(y, h) in &hb {
        let k = rng.weighted(&cum);
        canvas::fill_rect(&mut pm, 0.0, s2(y), s2(600.0), s2(h), &tints[k]);
    }
    // weave: the vertical thread lies on top at alternating crossings
    for (k, &(y, h)) in hb.iter().enumerate() {
        for (m, &(x, w)) in vb.iter().enumerate() {
            if (k + m) % 2 == 1 {
                let ki = rng.weighted(&cum);
                canvas::fill_rect(&mut pm, s2(x), s2(y), s2(w), s2(h), &tints[ki]);
            }
        }
    }
    // paper hairlines separating the plies inside each band
    for &(x, w) in &vb {
        for off in [0.34f32, 0.68] {
            let xh = x + (w * off) as i64 as f32;
            if xh < x + w {
                ln(&mut pm, xh, 0.0, xh, 600.0, 1.0, &paper);
            }
        }
    }
    for &(y, h) in &hb {
        for off in [0.34f32, 0.68] {
            let yh = y + (h * off) as i64 as f32;
            if yh < y + h {
                ln(&mut pm, 0.0, yh, 600.0, yh, 1.0, &paper);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 5. spirograph — layered hypotrochoid rosettes
// ---------------------------------------------------------------------------

pub fn spirograph(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let layers = rng.int(3, 6).max(1) as usize; // 3..=5 rosettes
    let steps = 7000usize;
    let t_max = TAU_D * 10.0; // 20 pi of pen travel per layer

    let mut params = Vec::with_capacity(layers);
    for _ in 0..layers {
        let big = rng.uniform(150.0, 290.0);
        let ratio = rng.uniform(0.14, 0.86);
        let small = big * ratio;
        let d = small * rng.uniform(0.35, 1.55);
        params.push((big, small, d));
    }

    // sample every curve first, tracking the shared extent
    let mut curves: Vec<Vec<(f64, f64)>> = Vec::with_capacity(layers);
    let mut ext = 1e-9f64;
    for &(big, small, d) in &params {
        let w = (big - small) / small;
        let mut pts = Vec::with_capacity(steps);
        for i in 0..steps {
            let t = t_max * i as f64 / (steps - 1) as f64;
            let x = (big - small) * t.cos() + d * (w * t).cos();
            let y = (big - small) * t.sin() - d * (w * t).sin();
            ext = ext.max(x.abs()).max(y.abs());
            pts.push((x, y));
        }
        curves.push(pts);
    }
    let s = 250.0 / ext; // fit the largest excursion into 50..550

    for (li, pts) in curves.iter().enumerate() {
        let jx = rng.uniform(-18.0, 18.0) as f32;
        let jy = rng.uniform(-18.0, 18.0) as f32;
        let acc = li as i64 == rng.int(0, layers as i64);
        let (paint, lw) = if acc {
            (canvas::solid_a(pal.accent, 0.95), 2.2)
        } else {
            (canvas::solid_a(pal.ink, 0.9), 1.5)
        };
        // canvas is y-down: the y-up reference curve is flipped
        let dev: Vec<(f32, f32)> = pts
            .iter()
            .map(|&(x, y)| {
                (
                    s2(300.0 + (x * s) as f32 + jx),
                    s2(300.0 - (y * s) as f32 - jy),
                )
            })
            .collect();
        canvas::polyline(&mut pm, &dev, s2(lw), &paint);
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. superformula — Gielis supershapes, nested
// ---------------------------------------------------------------------------

pub fn superformula(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let paper = canvas::solid(pal.paper);
    let layers = rng.int(3, 5).max(1) as usize; // 3..=4 nested supershapes
    let n = 900usize;

    // (max r, r samples, theta samples) per shape
    let mut shapes: Vec<(f64, Vec<f64>, Vec<f64>)> = Vec::with_capacity(layers);
    for _ in 0..layers {
        let m = *rng.choose(&[3.0f64, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 12.0]);
        let n1 = rng.uniform(0.18, 2.2);
        let n2 = rng.uniform(0.35, 3.4);
        let n3 = rng.uniform(0.35, 3.4);
        let mut rs = Vec::with_capacity(n);
        let mut ths = Vec::with_capacity(n);
        for i in 0..n {
            let th = TAU_D * i as f64 / (n - 1) as f64;
            let inner = (m * th / 4.0).cos().abs().powf(n2)
                + (m * th / 4.0).sin().abs().powf(n3);
            let mut r = inner.powf(-1.0 / n1.max(0.08));
            if !r.is_finite() {
                r = 0.0;
            }
            rs.push(r);
            ths.push(th);
        }
        // trim runaway spikes at the 99.5th percentile
        let mut probe = rs.clone();
        let cap = qtile(&mut probe, 0.995);
        for r in rs.iter_mut() {
            *r = r.min(cap).max(0.0);
        }
        let mx = rs.iter().copied().fold(0.0f64, f64::max);
        shapes.push((mx, rs, ths));
    }
    // big first, so the smaller shapes nest cleanly on top
    shapes.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    for (li, shape) in shapes.iter().enumerate() {
        let mx = if shape.0 > 0.0 { shape.0 } else { 1.0 };
        let s = 272.0 / mx;
        let rot = rng.uniform(0.0, TAU_D) as f32;
        let acc = li as i64 == rng.int(0, shapes.len() as i64);
        let (edge, lw) = if acc {
            (canvas::solid(pal.accent), 3.2)
        } else {
            (canvas::solid(pal.ink), 2.6)
        };
        // canvas is y-down: the y-up reference shape is flipped
        let pts: Vec<Pt> = shape
            .2
            .iter()
            .zip(shape.1.iter())
            .map(|(&th, &r)| {
                let a = th as f32 + rot;
                let rr = (r * s) as f32;
                (300.0 + rr * a.cos(), 300.0 - rr * a.sin())
            })
            .collect();
        fill_poly(&mut pm, &pts, &paper); // paper face occludes shapes below
        let mut outline = pts.clone();
        if let Some(first) = pts.first().copied() {
            outline.push(first);
        }
        pl(&mut pm, &outline, lw, &edge);
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. cardioid — modular times-table chords on a circle
// ---------------------------------------------------------------------------

pub fn cardioid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let kk = (*rng.choose(&[2i64, 3, 4, 5, 34, 55])).max(2) as usize;
    let n = 210usize;
    let big = kk > 10; // high tables need a lighter veil
    let alpha = if big { 0.16f32 } else { 0.30 };
    let r_c = 238.0f32;
    let ink_light = canvas::solid_a(pal.ink, alpha);
    let accent = canvas::solid_a(pal.accent, 0.9);
    let ink = canvas::solid(pal.ink);

    // pin ring (canvas y-down mirrors the y-up reference)
    let mut px = [0f32; 210];
    let mut py = [0f32; 210];
    for i in 0..n {
        let th = TAU_F * i as f32 / n as f32;
        px[i] = 300.0 + r_c * th.cos();
        py[i] = 300.0 + r_c * th.sin();
    }
    let acc_idx = rng.sample_indices(n, 10);

    for i in 0..n {
        if !acc_idx.contains(&i) {
            let j = (i * kk) % n;
            ln(&mut pm, px[i], py[i], px[j], py[j], 1.5, &ink_light);
        }
    }
    for i in 0..n {
        if acc_idx.contains(&i) {
            let j = (i * kk) % n;
            ln(&mut pm, px[i], py[i], px[j], py[j], 1.7, &accent);
        }
    }
    // rim circle + survey tick ring
    sc(&mut pm, 300.0, 300.0, r_c, 1.6, &ink);
    for i in (0..n).step_by(5) {
        let th = TAU_F * i as f32 / n as f32;
        let l = if i % 10 == 0 { 14.0 } else { 7.0 };
        let (c, s) = (th.cos(), th.sin());
        ln(
            &mut pm,
            300.0 + (r_c + 2.0) * c,
            300.0 + (r_c + 2.0) * s,
            300.0 + (r_c + 2.0 + l) * c,
            300.0 + (r_c + 2.0 + l) * s,
            1.0,
            &ink,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 8. string_art — thread envelopes between two pin rails
// ---------------------------------------------------------------------------

pub fn string_art(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 64usize;
    // two mirrored cubic pin rails in canvas y-down space (the y-up
    // reference geometry is flipped; its right rail sat off the 600
    // plate, so the rails are mirrored to x = 600 - x to land both pin
    // rows on the canvas)
    let lc = [(130.0f32, 560.0), (70.0, 300.0), (190.0, 100.0), (130.0, 40.0)];
    let rc = [(470.0f32, 40.0), (410.0, 100.0), (530.0, 300.0), (470.0, 560.0)];
    let lpins: Vec<Pt> = (0..n)
        .map(|i| cubic(lc[0], lc[1], lc[2], lc[3], i as f32 / (n - 1) as f32))
        .collect();
    let rpins: Vec<Pt> = (0..n)
        .map(|i| cubic(rc[0], rc[1], rc[2], rc[3], i as f32 / (n - 1) as f32))
        .collect();

    // (shift, accent?, alpha, width) — a seeded rotation picks which
    // pass threads on top
    let passes: [(usize, bool, f32, f32); 3] = [
        (1, false, 0.42, 1.4),
        (n / 3, false, 0.30, 1.1),
        (n / 2, true, 0.50, 1.6),
    ];
    let start = rng.int(0, 3) as usize;
    for k in 0..3usize {
        let (shift, is_acc, al, lw) = passes[(start + k) % 3];
        let paint = if is_acc {
            canvas::solid_a(pal.accent, al)
        } else {
            canvas::solid_a(pal.ink, al)
        };
        for i in 0..n {
            let jit = rng.int(0, 3) as usize;
            let j = (i * shift + jit) % n;
            ln(&mut pm, lpins[i].0, lpins[i].1, rpins[j].0, rpins[j].1, lw, &paint);
        }
    }
    // rails on top of the threads, then the pins
    let muted = canvas::solid(pal.muted);
    let lrail = cubic_pts(lc[0], lc[1], lc[2], lc[3], 200);
    let rrail = cubic_pts(rc[0], rc[1], rc[2], rc[3], 200);
    pl(&mut pm, &lrail, 2.0, &muted);
    pl(&mut pm, &rrail, 2.0, &muted);
    let pin = canvas::solid(pal.ink);
    for q in lpins.iter().chain(rpins.iter()) {
        fc(&mut pm, q.0, q.1, 1.9, &pin);
    }
    pm
}

// ---------------------------------------------------------------------------
// 9. op_warp — Vasarely-style warped checker bulge
// ---------------------------------------------------------------------------

pub fn op_warp(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 30usize;
    let lo = 64.0f32;
    let hi = 536.0f32;
    let c = 300.0f32;

    // seeded lens parameters (the reference pinned R0/depth; mild ranges
    // hold the language and guarantee seed sensitivity alongside the
    // accent cells)
    let r0 = 600.0 * rng.uniform_f32(0.31, 0.41);
    let bulge = rng.uniform_f32(0.50, 0.72);
    let mut acc_idx: Vec<(usize, usize)> = Vec::with_capacity(5);
    for _ in 0..5 {
        let a = rng.int(0, n as i64) as usize;
        let b = rng.int(0, n as i64) as usize;
        if !acc_idx.contains(&(a, b)) {
            acc_idx.push((a, b));
        }
    }

    let base: Vec<f32> = (0..n)
        .map(|i| lo + (hi - lo) * i as f32 / (n - 1) as f32)
        .collect();
    // radial bulge: the grid swells inside r0, flat outside
    let warp = |x: f32, y: f32| -> Pt {
        let dx = x - c;
        let dy = y - c;
        let d = (dx * dx + dy * dy).sqrt();
        if d < r0 {
            let f = 1.0 + bulge * (1.0 - (d / r0) * (d / r0)).powf(1.6);
            (c + dx * f, c + dy * f)
        } else {
            (x, y)
        }
    };
    let mut v: Vec<Vec<Pt>> = Vec::with_capacity(n);
    for &yy in &base {
        let mut row = Vec::with_capacity(n);
        for &xx in &base {
            row.push(warp(xx, yy));
        }
        v.push(row);
    }

    let mut ink_pb = PathBuilder::new();
    let mut tint_pb = PathBuilder::new();
    let mut acc_pb = PathBuilder::new();
    for i in 0..n - 1 {
        for j in 0..n - 1 {
            let quad = [v[i][j], v[i][j + 1], v[i + 1][j + 1], v[i + 1][j]];
            if acc_idx.contains(&(i, j)) {
                push_poly(&mut acc_pb, &quad);
            } else if (i + j) % 2 == 0 {
                push_poly(&mut ink_pb, &quad);
            } else {
                push_poly(&mut tint_pb, &quad);
            }
        }
    }
    fill_built(&mut pm, ink_pb, &canvas::solid(pal.ink));
    fill_built(&mut pm, tint_pb, &canvas::solid_a(pal.ink, 0.14));
    fill_built(&mut pm, acc_pb, &canvas::solid(pal.accent));
    pm
}

// ---------------------------------------------------------------------------
// 10. moire — interference of two gratings
// ---------------------------------------------------------------------------

pub fn moire(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let kind = rng.int(0, 3);
    if kind == 0 {
        // two ray starbursts — hyperbolic interference between the fans
        let n = 250usize;
        let c1x = rng.uniform_f32(245.0, 285.0);
        let c1y = rng.uniform_f32(285.0, 315.0);
        let c2x = rng.uniform_f32(315.0, 355.0);
        let c2y = rng.uniform_f32(270.0, 330.0);
        let len = rng.uniform_f32(275.0, 300.0);
        let paint = canvas::solid_a(pal.ink, 0.45);
        for (cx, cy) in [(c1x, c1y), (c2x, c2y)] {
            for i in 0..n {
                let t = TAU_F * i as f32 / n as f32;
                ln(
                    &mut pm,
                    cx,
                    cy,
                    cx + len * t.cos(),
                    cy + len * t.sin(),
                    1.2,
                    &paint,
                );
            }
        }
    } else if kind == 1 {
        // two ring families with a spacing mismatch — the beat moire
        let sep = rng.uniform_f32(45.0, 75.0);
        let sp1 = rng.uniform_f32(12.2, 13.6);
        let sp2 = rng.uniform_f32(13.2, 14.6);
        let paint = canvas::solid_a(pal.ink, 0.75);
        let mut r = 6.0f32;
        while r < 300.0 {
            sc(&mut pm, 300.0 - sep * 0.5, 300.0, r, 1.5, &paint);
            r += sp1;
        }
        let mut r = 6.0f32;
        while r < 300.0 {
            sc(&mut pm, 300.0 + sep * 0.5, 300.0, r, 1.5, &paint);
            r += sp2;
        }
    } else {
        // two rotated gratings — the classic line moire
        let rot_deg = rng.uniform_f32(1.8, 3.2);
        let spacing = rng.uniform_f32(8.0, 10.2);
        let paint = canvas::solid_a(pal.ink, 0.62);
        for rot in [rot_deg, -rot_deg] {
            let t = rot.to_radians();
            let (sn, cs) = (t.sin(), t.cos());
            for k in -46i32..=46 {
                let off = k as f32 * spacing;
                // rotate (off, -300)..(off, 300) about the plate centre
                let px0 = cs * off + sn * 300.0 + 300.0;
                let py0 = sn * off - cs * 300.0 + 300.0;
                let px1 = cs * off - sn * 300.0 + 300.0;
                let py1 = sn * off + cs * 300.0 + 300.0;
                ln(&mut pm, px0, py0, px1, py1, 1.6, &paint);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// registry
// ---------------------------------------------------------------------------

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "seigaiha",
        label: "SEIGAIHA - OVERLAPPING FAN SCALES",
        families: &["indigo", "coldblue", "night"],
        draw: seigaiha,
    },
    EngineDef {
        name: "girih",
        label: "GIRIH TESSELLATION - KHATAM STAR AND WEB",
        families: &["sepia", "verdigris", "oxblood"],
        draw: girih,
    },
    EngineDef {
        name: "wang",
        label: "WANG EDGE-MATCHING TILES - STRAND WEAVE",
        families: &["charcoal", "moss", "warmgray"],
        draw: wang,
    },
    EngineDef {
        name: "plaid",
        label: "WOVEN TARTAN - OVER-UNDER THREADS",
        families: &["oxblood", "forest", "rye", "noir"],
        draw: plaid,
    },
    EngineDef {
        name: "spirograph",
        label: "HYPOTROCHOID ROSETTES - LAYERED SPIROGRAPH",
        families: &["plum", "ultramarine", "sakura"],
        draw: spirograph,
    },
    EngineDef {
        name: "superformula",
        label: "GIELIS SUPERFORMULA - NESTED SUPERSHAPES",
        families: &["bone", "ivory", "carnelian"],
        draw: superformula,
    },
    EngineDef {
        name: "cardioid",
        label: "MODULAR TIMES-TABLE CHORDS - CARDIOID",
        families: &["abyss", "glacier", "salt"],
        draw: cardioid,
    },
    EngineDef {
        name: "string_art",
        label: "STRING ART - TWO-RAIL THREAD ENVELOPE",
        families: &["meadow", "sakura", "warmgray"],
        draw: string_art,
    },
    EngineDef {
        name: "op_warp",
        label: "WARPED CHECKER BULGE - AFTER VASARELY",
        families: &["destijl", "noir", "charcoal"],
        draw: op_warp,
    },
    EngineDef {
        name: "moire",
        label: "MOIRE - INTERFERENCE OF TWO GRATINGS",
        families: &["ice", "night", "ultramarine"],
        draw: moire,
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
        assert_eq!(DEFS.len(), 10, "must contribute exactly 10 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
