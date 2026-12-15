//! SCHOOL S08 — GEOMETRY (slice A): fifteen design species.
//!
//! Design language: the draftsman's geometry cabinet — classical
//! constructions, ruled strings, rollers and projections, each drawn as
//! a quiet full-plate figure with thin construction lines and exactly
//! one accent.  Chained vesica lenses in offset rows; nested golden
//! rectangles whose quarter arcs chain into one spiral; sunflower
//! packing on the Fermat spiral; a Reuleaux rotor ghosting through a
//! square hole; a Zindler roller and its rotated copies inside a band;
//! a Bezier mesh warped by its control lattice; one triangular motif
//! stamped by affine maps along a logarithmic spiral; a rotating
//! tesseract projection with one washed cell face; the 5-cell simplex
//! with one tetrahedral cell shaded; a gyroid cross-section as a
//! labyrinth of contour lines; a hyperboloid of one sheet built from
//! straight generators; a nest of Lame superellipses; hanging catenary
//! chains between posts of varying height; Borromean rings broken only
//! at the crossings; and the Penrose tribar as three beams with joint
//! ticks, shaded faces and a small scale figure mark.
//!
//! Shared conventions: logical 600x600 coordinates scaled 2x on draw;
//! primary marks are at least 1.2 logical px wide at alpha >= 0.5,
//! washes sit in the faint band while construction lines stay lighter
//! still; compositions fill the plate with 2..50% ink; no letters or
//! glyphs anywhere; every species draws at least three parameters from
//! the seed; nothing panics and no unsafe code is used.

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

#[inline]
fn cn(v: f32, lo: f32, hi: f32) -> f32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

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

/// Outlined axis-aligned rectangle in logical units.
fn sr(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, lw: f32, p: &Paint<'static>) {
    canvas::stroke_rect(pm, s2(x), s2(y), s2(w.max(0.2)), s2(h.max(0.2)), s2(lw), p);
}

/// Sampled circular arc (canvas y-down angles), f64 angles for precision.
fn arcpts(cx: f32, cy: f32, r: f32, a0: f64, a1: f64, n: usize) -> Vec<Pt> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            (cx + r * a.cos() as f32, cy + r * a.sin() as f32)
        })
        .collect()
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
/// (marching-squares contour output).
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

/// Cubic Bezier samples between p0..p3.
fn cubic_pts(p0: Pt, p1: Pt, p2: Pt, p3: Pt, n: usize) -> Vec<Pt> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let mt = 1.0 - t;
            (
                mt * mt * mt * p0.0 + 3.0 * mt * mt * t * p1.0 + 3.0 * mt * t * t * p2.0 + t * t * t * p3.0,
                mt * mt * mt * p0.1 + 3.0 * mt * mt * t * p1.1 + 3.0 * mt * t * t * p2.1 + t * t * t * p3.1,
            )
        })
        .collect()
}

/// Catmull-Rom to cubic-Bezier control points for the segment p1->p2.
fn cr_segment(p0: Pt, p1: Pt, p2: Pt, p3: Pt) -> (Pt, Pt, Pt, Pt) {
    let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
    let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
    (p1, c1, c2, p2)
}

/// Rotate a point about (cx, cy) by angle a (radians).
fn rot_about(px: f32, py: f32, cx: f32, cy: f32, a: f32) -> Pt {
    let (s, c) = (a.sin(), a.cos());
    let dx = px - cx;
    let dy = py - cy;
    (cx + dx * c - dy * s, cy + dx * s + dy * c)
}

/// Rotate the 2-vector (x, y) by angle a (radians).
fn rot2(x: f32, y: f32, a: f32) -> (f32, f32) {
    let (s, c) = (a.sin(), a.cos());
    (x * c - y * s, x * s + y * c)
}

/// Short tick centred on (x, y) along angle a.
fn tick(pm: &mut Pixmap, x: f32, y: f32, ang: f32, len: f32, w: f32, p: &Paint<'static>) {
    let (s, c) = (ang.sin(), ang.cos());
    let h = len * 0.5;
    ln(pm, x - c * h, y - s * h, x + c * h, y + s * h, w, p);
}

/// Two-arc vesica lens with horizontal tips (x0, y)-(x1, y) and arc
/// radius r (r >= half the tip-to-tip length).
fn lens_outline(x0: f32, x1: f32, y: f32, r: f32, n: usize) -> Vec<Pt> {
    let a = ((x1 - x0) * 0.5).abs().max(0.01);
    let r = r.max(a * 1.001 + 0.001);
    let xm = (x0 + x1) * 0.5;
    let c = (r * r - a * a).max(0.0).sqrt();
    // upper arc: centre below the tip line, bulging up
    let au0 = (-c).atan2(x0 - xm);
    let au1 = (-c).atan2(x1 - xm);
    let mut pts = arcpts(xm, y + c, r, au0 as f64, au1 as f64, n);
    // lower arc: centre above the tip line, bulging down
    let al0 = c.atan2(x1 - xm);
    let al1 = c.atan2(x0 - xm);
    let low = arcpts(xm, y - c, r, al0 as f64, al1 as f64, n);
    pts.extend(low);
    pts
}

/// Reuleaux triangle of constant width s, centroid (cx, cy), rotated rot.
fn reuleaux_pts(cx: f32, cy: f32, s: f32, rot: f32) -> Vec<Pt> {
    let d = s / 3.0f32.sqrt();
    let mut vs = [(0.0f32, 0.0f32); 3];
    for k in 0..3 {
        let a = rot + k as f32 * TAU_F / 3.0;
        vs[k] = (cx + d * a.cos(), cy + d * a.sin());
    }
    let mut pts = Vec::with_capacity(61);
    for k in 0..3 {
        let va = vs[k];
        let vb = vs[(k + 1) % 3];
        let vc = vs[(k + 2) % 3];
        let a1 = (vb.1 - va.1).atan2(vb.0 - va.0);
        let a2 = (vc.1 - va.1).atan2(vc.0 - va.0);
        // 60-degree arc between the neighbouring vertices, sweeping
        // through the centroid direction (the outward Reuleaux bulge)
        let d12 = (a2 - a1).rem_euclid(TAU_F);
        let sgn = if d12 < PI_F { 1.0 } else { -1.0 };
        for i in 0..=18 {
            let t = i as f32 / 18.0;
            let ang = a1 + sgn * (PI_F / 3.0) * t;
            pts.push((va.0 + s * ang.cos(), va.1 + s * ang.sin()));
        }
    }
    pts
}

/// Zindler-family curve of constant width d: support function
/// h(th) = d/2 + e1*d*cos(3th+p1) + e2*d*cos(5th+p2) (odd harmonics only,
/// so h(th) + h(th+pi) = d), rotated about its centroid.
fn zindler_pts(
    cx: f32,
    cy: f32,
    d: f32,
    e1: f32,
    e2: f32,
    p1: f32,
    p2: f32,
    rot: f32,
) -> Vec<Pt> {
    let n = 132;
    let half = d * 0.5;
    let a1 = e1 * d;
    let a2 = e2 * d;
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let th = i as f32 / n as f32 * TAU_F;
        let h = half + a1 * (3.0 * th + p1).cos() + a2 * (5.0 * th + p2).cos();
        let hp = -3.0 * a1 * (3.0 * th + p1).sin() - 5.0 * a2 * (5.0 * th + p2).sin();
        let x = h * th.cos() + hp * th.sin();
        let y = h * th.sin() - hp * th.cos();
        let (rx, ry) = rot2(x, y, rot);
        pts.push((cx + rx, cy + ry));
    }
    pts
}

/// Superellipse |x/a|^n + |y/a|^n = 1 samples, rotated by rot.
fn superellipse_pts(cx: f32, cy: f32, a: f32, n: f32, rot: f32, m: usize) -> Vec<Pt> {
    let e = 2.0 / n.max(0.2);
    let m = m.max(8);
    let mut pts = Vec::with_capacity(m + 1);
    for i in 0..=m {
        let t = i as f32 / m as f32 * TAU_F;
        let (c, s) = (t.cos(), t.sin());
        let x = a * c.abs().powf(e) * c.signum();
        let y = a * s.abs().powf(e) * s.signum();
        let (rx, ry) = rot2(x, y, rot);
        pts.push((cx + rx, cy + ry));
    }
    pts
}

/// Hanging catenary through two points with parameter c (f64 internals:
/// extreme catenaries cancel catastrophically in f32).
fn catenary_pts(a: Pt, b: Pt, c: f32, n: usize) -> Vec<Pt> {
    let (x1, y1) = a;
    let (x2, y2) = b;
    let w = ((x2 - x1).abs()).max(1.0);
    let c = c.max(6.0);
    let cf = c as f64;
    // y = A - c*cosh((x-B)/c); solve B so both anchors lie on the curve:
    // g(B) = c*C2 - c*C1 - (y1 - y2) is strictly decreasing in B.
    let g = |bb: f64| -> f64 {
        let c1 = ((x1 as f64 - bb) / cf).cosh();
        let c2 = ((x2 as f64 - bb) / cf).cosh();
        cf * c2 - cf * c1 - (y1 - y2) as f64
    };
    let mut blo = x1 as f64 - 6.0 * w as f64;
    let mut bhi = x2 as f64 + 6.0 * w as f64;
    let glo = g(blo);
    let ghi = g(bhi);
    if glo > 0.0 && ghi < 0.0 {
        for _ in 0..48 {
            let mid = (blo + bhi) * 0.5;
            let gm = g(mid);
            if gm > 0.0 {
                blo = mid;
            } else {
                bhi = mid;
            }
        }
    } else if glo < 0.0 && ghi > 0.0 {
        for _ in 0..48 {
            let mid = (blo + bhi) * 0.5;
            let gm = g(mid);
            if gm < 0.0 {
                blo = mid;
            } else {
                bhi = mid;
            }
        }
    }
    let bval = (blo + bhi) * 0.5;
    let aa = y1 as f64 + cf * ((x1 as f64 - bval) / cf).cosh();
    let n = n.max(4);
    (0..=n)
        .map(|i| {
            let x = x1 as f64 + (x2 - x1) as f64 * i as f64 / n as f64;
            let y = aa - cf * ((x - bval) / cf).cosh();
            (x as f32, cn(y as f32, 38.0, 562.0))
        })
        .collect()
}

/// Intersection points of two circles (None when they do not cross).
fn circ_circ(c1: Pt, r1: f32, c2: Pt, r2: f32) -> Option<(Pt, Pt)> {
    let dx = c2.0 - c1.0;
    let dy = c2.1 - c1.1;
    let d = (dx * dx + dy * dy).sqrt();
    if d < 1e-4 || d > r1 + r2 || d < (r1 - r2).abs() {
        return None;
    }
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let h2 = r1 * r1 - a * a;
    if h2 < 0.0 {
        return None;
    }
    let h = h2.sqrt();
    let xm = c1.0 + a * dx / d;
    let ym = c1.1 + a * dy / d;
    let p1 = (xm + h * dy / d, ym - h * dx / d);
    let p2 = (xm - h * dy / d, ym + h * dx / d);
    Some((p1, p2))
}

// ---------------------------------------------------------------------------
// 1. VESICA CHAIN — rows of two-arc lenses interlocked tip-to-tip, row
//    offsets half a lens; one lens accent-outlined.
// ---------------------------------------------------------------------------

pub fn vesica_chain(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink_line = canvas::solid_a(pal.ink, 0.8);
    let tip_p = canvas::solid_a(pal.ink, 0.45);
    let lens_wash = canvas::solid_a(pal.muted, 0.09);
    let lens_wash2 = canvas::solid_a(pal.muted, 0.14);
    let acc_p = canvas::solid_a(pal.accent, 0.95);

    // seed-derived parameters
    let n_rows = rng.int(4, 6) as usize; // 4..5 rows of lenses
    let n_lens = rng.int(5, 7) as usize; // 5..6 lenses per row
    let rk = rng.uniform_f32(1.16, 1.8); // arc radius factor (lens fullness)
    let lw = rng.uniform_f32(1.3, 1.7); // lens outline width
    let acc_row = rng.below(n_rows); // accent lens row
    let acc_col = 1 + rng.below(n_lens - 1); // accent lens column

    let x_lo = 60.0;
    let x_hi = 540.0;
    let l_len = (x_hi - x_lo) / n_lens as f32;
    let half = l_len * 0.5;
    let r = half * rk;
    let c = (r * r - half * half).max(0.0).sqrt();
    let hgt = 2.0 * (r - c);
    let rows = n_rows.max(2);
    let span = 554.0 - 46.0;
    let spacing = (span - hgt) / (rows as f32 - 1.0);
    let y0 = 46.0 + hgt * 0.5;

    for row in 0..rows {
        let y = y0 + spacing * row as f32;
        let off = if row % 2 == 1 { -l_len * 0.5 } else { 0.0 };
        let count = if row % 2 == 1 { n_lens + 1 } else { n_lens };
        for i in 0..count {
            let xa = x_lo + off + l_len * i as f32;
            let xb = xa + l_len;
            if xb < 24.0 || xa > 576.0 {
                continue;
            }
            let pts = lens_outline(xa, xb, y, r, 18);
            let wash = if (row + i) % 2 == 0 { &lens_wash } else { &lens_wash2 };
            fill_poly(&mut pm, &pts, wash);
            if row == acc_row && i == acc_col {
                pl(&mut pm, &pts, 2.2, &acc_p);
            } else {
                pl(&mut pm, &pts, lw, &ink_line);
            }
        }
        // tip ticks at every junction on this row
        for j in 0..=count {
            let tx = x_lo + off + l_len * j as f32;
            if tx > 26.0 && tx < 574.0 {
                tick(&mut pm, tx, y, PI_F * 0.5, 6.0, 1.1, &tip_p);
            }
        }
    }

    pm
}

// ---------------------------------------------------------------------------
// 2. GOLDEN SUBDIVISION — nested golden rectangles, each subdivision
//    square carrying a quarter arc; the arcs chain into one spiral and
//    the construction lines stay faint.
// ---------------------------------------------------------------------------

pub fn golden_subdivision(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rect_p = canvas::solid_a(pal.ink, 0.8);
    let sq_p = canvas::solid_a(pal.ink, 0.3);
    let spiral_p = canvas::solid_a(pal.ink, 0.88);
    let rect_wash = canvas::solid_a(pal.muted, 0.055);
    let sq_wash = canvas::solid_a(pal.muted, 0.07);
    let sq_wash2 = canvas::solid_a(pal.muted, 0.1);
    let acc_p = canvas::solid_a(pal.accent, 0.95);

    // seed-derived parameters
    let levels = rng.int(7, 9) as usize; // 7..8 subdivision levels
    let handed = if rng.bernoulli(0.5) { 1.0f32 } else { -1.0f32 }; // spiral handedness
    let turnq = rng.below(4); // quarter-turn of the whole figure
    let turnj = rng.uniform_f32(-0.12, 0.12); // small rotation jitter
    let spw = rng.uniform_f32(1.7, 2.2); // spiral stroke width

    let phi = 1.618_034_f32;
    let mut squares: Vec<[Pt; 4]> = Vec::with_capacity(levels);
    let mut arcs: Vec<Vec<Pt>> = Vec::with_capacity(levels);
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut r = 1.0f32;
    for k in 0..levels {
        let ang0 = handed * k as f32 * PI_F * 0.5;
        let ang1 = handed * (k as f32 + 1.0) * PI_F * 0.5;
        let u0 = (ang0.cos(), ang0.sin());
        let u1 = (ang1.cos(), ang1.sin());
        squares.push([
            (cx, cy),
            (cx + r * u0.0, cy + r * u0.1),
            (cx + r * (u0.0 + u1.0), cy + r * (u0.1 + u1.1)),
            (cx + r * u1.0, cy + r * u1.1),
        ]);
        arcs.push(arcpts(cx, cy, r, ang0 as f64, ang1 as f64, 14));
        // next arc centre: C' = C + (r - r') * u1 (exact spiral chaining)
        let r2 = r / phi;
        cx += (r - r2) * u1.0;
        cy += (r - r2) * u1.1;
        r = r2;
    }

    // fit the whole construction into the plate, then rotate in-plane
    let mut minx = 1e9f32;
    let mut miny = 1e9f32;
    let mut maxx = -1e9f32;
    let mut maxy = -1e9f32;
    for s in &squares {
        for p in s {
            minx = minx.min(p.0);
            miny = miny.min(p.1);
            maxx = maxx.max(p.0);
            maxy = maxy.max(p.1);
        }
    }
    let bw = (maxx - minx).max(1e-4);
    let bh = (maxy - miny).max(1e-4);
    let fk = 500.0 / bw.max(bh);
    let ox = 300.0 - fk * (minx + maxx) * 0.5;
    let oy = 300.0 - fk * (miny + maxy) * 0.5;
    let turn = turnq as f32 * PI_F * 0.5 + turnj;
    let tf = |p: Pt| -> Pt {
        let (qx, qy) = (ox + fk * p.0, oy + fk * p.1);
        rot_about(qx, qy, 300.0, 300.0, turn)
    };
    let sq_scr: Vec<[Pt; 4]> = squares
        .iter()
        .map(|s| [tf(s[0]), tf(s[1]), tf(s[2]), tf(s[3])])
        .collect();
    let arc_scr: Vec<Vec<Pt>> = arcs
        .iter()
        .map(|a| a.iter().map(|&p| tf(p)).collect())
        .collect();

    // outer golden rectangle: wash + stroke (rotated with the figure)
    let outer = [
        tf((minx, miny)),
        tf((maxx, miny)),
        tf((maxx, maxy)),
        tf((minx, maxy)),
        tf((minx, miny)),
    ];
    fill_poly(&mut pm, &outer[..4], &rect_wash);
    pl(&mut pm, &outer, 1.6, &rect_p);

    // subdivision squares: alternating faint washes + faint outlines
    for (k, s) in sq_scr.iter().enumerate() {
        let wash = if k % 2 == 0 { &sq_wash } else { &sq_wash2 };
        fill_poly(&mut pm, s, wash);
        let mut ring = s.to_vec();
        ring.push(s[0]);
        pl(&mut pm, &ring, 1.0, &sq_p);
    }

    // the spiral: all quarter arcs chained into one polyline
    let mut spiral: Vec<Pt> = Vec::new();
    for (k, a) in arc_scr.iter().enumerate() {
        if k == 0 {
            spiral.extend(a.iter().copied());
        } else {
            spiral.extend(a.iter().skip(1).copied());
        }
    }
    pl(&mut pm, &spiral, spw, &spiral_p);

    // one accent element: the innermost square with its arc
    let last = sq_scr.len() - 1;
    let mut ring = sq_scr[last].to_vec();
    ring.push(sq_scr[last][0]);
    pl(&mut pm, &ring, 1.6, &acc_p);
    pl(&mut pm, &arc_scr[last], 2.4, &acc_p);

    pm
}

// ---------------------------------------------------------------------------
// 3. PHYLLOTAXIS DOTS — seeds on the Fermat spiral at 137.5-degree
//    increments; dot size gently varies with radius; centre dot accent.
// ---------------------------------------------------------------------------

pub fn phyllotaxis_dots(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink_p = canvas::solid_a(pal.ink, 0.85);
    let soft_p = canvas::solid_a(pal.muted, 0.8);
    let acc_p = canvas::solid(pal.accent);

    // seed-derived parameters
    let n = rng.int(330, 470) as usize; // seed count
    let ga = rng.uniform_f32(137.25, 137.76); // divergence angle, degrees
    let rmax = rng.uniform_f32(238.0, 258.0); // packing radius
    let s0 = rng.uniform_f32(1.9, 2.7); // base dot radius
    let s1 = rng.uniform_f32(2.6, 4.1); // radial size growth
    let alt = rng.int(6, 11) as usize; // muted-dot cadence
    let a0 = rng.uniform_f32(0.0, TAU_F); // global rotation

    let csp = rmax / (n as f32).sqrt();
    let mut dots_ink: Vec<(f32, f32, f32)> = Vec::with_capacity(n);
    let mut dots_soft: Vec<(f32, f32, f32)> = Vec::with_capacity(n);
    for i in 0..n {
        if i == 0 {
            continue; // the centre dot is drawn as the accent
        }
        let t = i as f32;
        let rr = csp * t.sqrt();
        let ang = a0 + t * ga * PI_F / 180.0;
        let dr = s0 + s1 * (rr / rmax).powf(0.75);
        let x = 300.0 + rr * ang.cos();
        let y = 300.0 + rr * ang.sin();
        if i % alt == 0 {
            dots_soft.push((x, y, dr));
        } else {
            dots_ink.push((x, y, dr));
        }
    }
    dot_batch(&mut pm, &dots_ink, &ink_p);
    dot_batch(&mut pm, &dots_soft, &soft_p);
    // centre dot accent
    fc(&mut pm, 300.0, 300.0, s0 + 1.6, &acc_p);

    pm
}

// ---------------------------------------------------------------------------
// 4. REULEAUX ROLL — a constant-width rotor turning inside a square
//    hole, three ghosted positions, contact points ticked, one position
//    accent.
// ---------------------------------------------------------------------------

pub fn reuleaux_roll(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let hole_p = canvas::solid_a(pal.ink, 0.92);
    let frame_p = canvas::solid_a(pal.ink, 0.3);
    let band_p = canvas::solid_a(pal.muted, 0.11);
    let ghost_p = canvas::solid_a(pal.ink, 0.38);
    let rotor_wash = canvas::solid_a(pal.muted, 0.1);
    let acc_p = canvas::solid_a(pal.accent, 0.95);
    let tick_p = canvas::solid_a(pal.ink, 0.85);
    let faint_p = canvas::solid_a(pal.ink, 0.18);
    let dot_p = canvas::solid_a(pal.ink, 0.8);

    // seed-derived parameters
    let s = rng.uniform_f32(352.0, 408.0); // rotor width = hole side
    let a0 = rng.uniform_f32(0.0, TAU_F / 3.0); // base rotation
    let step = rng.uniform_f32(16.0, 26.0) * PI_F / 180.0; // roll step
    let acc_pos = rng.below(3); // the accent position
    let tl = rng.uniform_f32(11.0, 19.0); // contact tick length
    let band = rng.uniform_f32(52.0, 80.0); // hole surround band

    let cx = 300.0;
    let cy = 300.0;
    let h = s * 0.5;
    let f = (s + 2.0 * band) * 0.5;
    // surround band: four overlapping quads, darker at the corners
    let bands = [
        [(-f, -f), (-h, -f), (-h, f), (-f, f)],
        [(h, -f), (f, -f), (f, f), (h, f)],
        [(-f, -f), (f, -f), (f, -h), (-f, -h)],
        [(-f, h), (f, h), (f, f), (-f, f)],
    ];
    for q in &bands {
        let quad: Vec<Pt> = q.iter().map(|&p| (cx + p.0, cy + p.1)).collect();
        fill_poly(&mut pm, &quad, &band_p);
    }
    // frame + hole square
    sr(&mut pm, cx - f, cy - f, 2.0 * f, 2.0 * f, 1.2, &frame_p);
    sr(&mut pm, cx - h, cy - h, s, s, 2.6, &hole_p);
    // faint hole diagonals (construction)
    ln(&mut pm, cx - h, cy - h, cx + h, cy + h, 0.9, &faint_p);
    ln(&mut pm, cx - h, cy + h, cx + h, cy - h, 0.9, &faint_p);

    // ghosted rotor positions first, accent position last
    for p in 0..3 {
        if p == acc_pos {
            continue;
        }
        let ang = a0 + step * p as f32;
        let pts = reuleaux_pts(cx, cy, s, ang);
        pl(&mut pm, &pts, 1.35, &ghost_p);
    }
    let ang_acc = a0 + step * acc_pos as f32;
    let pts_acc = reuleaux_pts(cx, cy, s, ang_acc);
    fill_poly(&mut pm, &pts_acc, &rotor_wash);
    pl(&mut pm, &pts_acc, 2.3, &acc_p);

    // contact ticks where the rotor touches the hole sides
    let mut xmin = 1e9f32;
    let mut xmax = -1e9f32;
    let mut ymin = 1e9f32;
    let mut ymax = -1e9f32;
    let mut pxmin = (0.0f32, 0.0f32);
    let mut pxmax = (0.0f32, 0.0f32);
    let mut pymin = (0.0f32, 0.0f32);
    let mut pymax = (0.0f32, 0.0f32);
    for &p in &pts_acc {
        if p.0 < xmin {
            xmin = p.0;
            pxmin = p;
        }
        if p.0 > xmax {
            xmax = p.0;
            pxmax = p;
        }
        if p.1 < ymin {
            ymin = p.1;
            pymin = p;
        }
        if p.1 > ymax {
            ymax = p.1;
            pymax = p;
        }
    }
    tick(&mut pm, pxmin.0, pxmin.1, 0.0, tl, 1.6, &tick_p);
    tick(&mut pm, pxmax.0, pxmax.1, 0.0, tl, 1.6, &tick_p);
    tick(&mut pm, pymin.0, pymin.1, PI_F * 0.5, tl, 1.6, &tick_p);
    tick(&mut pm, pymax.0, pymax.1, PI_F * 0.5, tl, 1.6, &tick_p);
    // rotor centroid dot
    fc(&mut pm, cx, cy, 2.3, &dot_p);

    pm
}

// ---------------------------------------------------------------------------
// 5. ZINDLER ROLL — one Zindler-family roller drawn heavy with its
//    rotated copies light, all running inside a band between two rails;
//    contact points ticked.
// ---------------------------------------------------------------------------

pub fn zindler_roll(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rail_p = canvas::solid_a(pal.ink, 0.88);
    let heavy_p = canvas::solid_a(pal.ink, 0.92);
    let ghost_p = canvas::solid_a(pal.ink, 0.34);
    let roll_wash = canvas::solid_a(pal.muted, 0.1);
    let faint_p = canvas::solid_a(pal.ink, 0.22);
    let tick_p = canvas::solid_a(pal.ink, 0.55);
    let acc_p = canvas::solid_a(pal.accent, 0.95);

    // seed-derived parameters
    let bh = rng.uniform_f32(212.0, 268.0); // band height
    let e1 = rng.uniform_f32(0.02, 0.05); // primary wobble amplitude
    let e2 = rng.uniform_f32(0.0, 0.018); // secondary wobble amplitude
    let p1 = rng.uniform_f32(0.0, TAU_F); // wobble phases
    let p2 = rng.uniform_f32(0.0, TAU_F);
    let n_copy = rng.int(4, 6) as usize; // 4..5 rolling copies
    let rstep = rng.uniform_f32(0.28, 0.5); // rotation per copy
    let dx = rng.uniform_f32(72.0, 96.0); // roll advance per copy

    let d = bh * 0.97; // roller constant width (fits the band)
    let yc = 300.0;
    let y1 = yc - bh * 0.5;
    let y2 = yc + bh * 0.5;
    // rails and the centroid path (a Zindler roller keeps its centroid
    // level — the faint centreline is exactly that construction line)
    ln(&mut pm, 44.0, y1, 556.0, y1, 2.4, &rail_p);
    ln(&mut pm, 44.0, y2, 556.0, y2, 2.4, &rail_p);
    ln(&mut pm, 44.0, yc, 556.0, yc, 1.0, &faint_p);

    let x_start = 300.0 - dx * (n_copy as f32 - 1.0) * 0.5;
    let mut copies: Vec<Vec<Pt>> = Vec::with_capacity(n_copy);
    for i in 0..n_copy {
        let cxi = x_start + dx * i as f32;
        let rot = rstep * i as f32;
        copies.push(zindler_pts(cxi, yc, d, e1, e2, p1, p2, rot));
    }
    // light rotated copies first
    for pts in copies.iter().skip(1) {
        pl(&mut pm, pts, 1.3, &ghost_p);
    }
    // the heavy family member
    fill_poly(&mut pm, &copies[0], &roll_wash);
    pl(&mut pm, &copies[0], 2.4, &heavy_p);

    // centroid ticks on the centreline + contact ticks under each copy
    for (i, pts) in copies.iter().enumerate() {
        let cxi = x_start + dx * i as f32;
        fc(&mut pm, cxi, yc, 1.8, &tick_p);
        tick(&mut pm, cxi, yc, PI_F * 0.5, 7.0, 1.1, &tick_p);
        let mut bot = pts[0];
        for &p in pts.iter() {
            if p.1 > bot.1 {
                bot = p;
            }
        }
        let mut top = pts[0];
        for &p in pts.iter() {
            if p.1 < top.1 {
                top = p;
            }
        }
        if i == 0 {
            // one accent element: the contact marks of the heavy roller
            tick(&mut pm, bot.0, bot.1, 0.0, 15.0, 2.0, &acc_p);
            tick(&mut pm, top.0, top.1, 0.0, 15.0, 2.0, &acc_p);
            fc(&mut pm, bot.0, bot.1, 2.6, &acc_p);
            fc(&mut pm, top.0, top.1, 2.6, &acc_p);
        } else {
            tick(&mut pm, bot.0, bot.1, 0.0, 9.0, 1.1, &tick_p);
            tick(&mut pm, top.0, top.1, 0.0, 9.0, 1.1, &tick_p);
        }
    }

    pm
}

// ---------------------------------------------------------------------------
// 6. BEZIER LATTICE — rows and columns of smooth Bezier curves warped
//    by a jittered control lattice; control dots; one cell highlighted.
// ---------------------------------------------------------------------------

pub fn bezier_lattice(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let row_p = canvas::solid_a(pal.ink, 0.82);
    let col_p = canvas::solid_a(pal.ink, 0.68);
    let dot_p = canvas::solid_a(pal.ink, 0.85);
    let wash_p = canvas::solid_a(pal.accent, 0.13);
    let acc_p = canvas::solid_a(pal.accent, 0.95);

    // seed-derived parameters
    let g = rng.int(5, 8) as usize; // 5..7 cells per axis
    let warp = rng.uniform_f32(9.0, 20.0); // lattice warp amplitude
    let f1 = rng.uniform_f32(0.55, 1.5); // warp frequencies
    let f2 = rng.uniform_f32(0.55, 1.5);
    let ph1 = rng.uniform_f32(0.0, TAU_F); // warp phases
    let ph2 = rng.uniform_f32(0.0, TAU_F);
    let jit = rng.uniform_f32(2.0, 5.0); // per-point jitter
    let acc_i = rng.below(g); // highlighted cell row
    let acc_j = rng.below(g); // highlighted cell column

    let x0 = 72.0;
    let y0 = 72.0;
    let x1 = 528.0;
    let y1 = 528.0;
    let np_ = g + 1;
    // the control lattice P[i][j]: i row (y), j column (x)
    let mut p = vec![vec![(0.0f32, 0.0f32); np_]; np_];
    for i in 0..np_ {
        for j in 0..np_ {
            let u = j as f32 / g as f32;
            let v = i as f32 / g as f32;
            let bx = lerp(x0, x1, u);
            let by = lerp(y0, y1, v);
            let wx = warp * (TAU_F * (f1 * u + 0.35 * f2 * v) + ph1).sin();
            let wy = warp * (TAU_F * (f2 * v + 0.4 * f1 * u) + ph2).sin();
            let jx = rng.uniform_f32(-jit, jit);
            let jy = rng.uniform_f32(-jit, jit);
            p[i][j] = (
                cn(bx + wx + jx, 40.0, 560.0),
                cn(by + wy + jy, 40.0, 560.0),
            );
        }
    }

    // Catmull-Rom -> cubic Bezier segments, kept per cell edge so the
    // highlighted cell can re-stroke its own border
    let mut row_segs: Vec<Vec<Vec<Pt>>> = Vec::with_capacity(np_);
    for i in 0..np_ {
        let mut segs = Vec::with_capacity(g);
        for j in 0..g {
            let p1 = p[i][j];
            let p2 = p[i][j + 1];
            let p0 = p[i][j.saturating_sub(1)];
            let p3 = p[i][(j + 2).min(g)];
            let (a, b, c, d) = cr_segment(p0, p1, p2, p3);
            segs.push(cubic_pts(a, b, c, d, 14));
        }
        row_segs.push(segs);
    }
    let mut col_segs: Vec<Vec<Vec<Pt>>> = Vec::with_capacity(np_);
    for j in 0..np_ {
        let mut segs = Vec::with_capacity(g);
        for i in 0..g {
            let p1 = p[i][j];
            let p2 = p[i + 1][j];
            let p0 = p[i.saturating_sub(1)][j];
            let p3 = p[(i + 2).min(g)][j];
            let (a, b, c, d) = cr_segment(p0, p1, p2, p3);
            segs.push(cubic_pts(a, b, c, d, 14));
        }
        col_segs.push(segs);
    }

    // highlighted cell wash first, under the mesh
    let quad = [
        p[acc_i][acc_j],
        p[acc_i][acc_j + 1],
        p[acc_i + 1][acc_j + 1],
        p[acc_i + 1][acc_j],
    ];
    fill_poly(&mut pm, &quad, &wash_p);

    // the mesh: rows heavier, columns lighter
    for i in 0..np_ {
        let mut curve: Vec<Pt> = Vec::new();
        for seg in &row_segs[i] {
            curve.extend(seg.iter().copied());
        }
        pl(&mut pm, &curve, 1.6, &row_p);
    }
    for j in 0..np_ {
        let mut curve: Vec<Pt> = Vec::new();
        for seg in &col_segs[j] {
            curve.extend(seg.iter().copied());
        }
        pl(&mut pm, &curve, 1.45, &col_p);
    }

    // accent border of the highlighted cell
    pl(&mut pm, &row_segs[acc_i][acc_j], 1.9, &acc_p);
    pl(&mut pm, &row_segs[acc_i + 1][acc_j], 1.9, &acc_p);
    pl(&mut pm, &col_segs[acc_j][acc_i], 1.9, &acc_p);
    pl(&mut pm, &col_segs[acc_j + 1][acc_i], 1.9, &acc_p);

    // control dots on top
    for i in 0..np_ {
        for j in 0..np_ {
            fc(&mut pm, p[i][j].0, p[i][j].1, 2.0, &dot_p);
        }
    }

    pm
}

// ---------------------------------------------------------------------------
// 7. AFFINE STAMP — one small triangular motif stamped by affine maps
//    (rotation, anisotropic scale, shear) along a logarithmic spiral;
//    stamps shrink outward; one stamp accent.
// ---------------------------------------------------------------------------

pub fn affine_stamp(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let stamp_p = canvas::solid_a(pal.ink, 0.78);
    let path_p = canvas::solid_a(pal.ink, 0.22);
    let acc_p = canvas::solid_a(pal.accent, 0.95);

    // seed-derived parameters
    let n = rng.int(96, 128) as usize; // stamp count
    let turns = rng.uniform_f32(2.1, 3.3); // spiral turns
    let r0 = rng.uniform_f32(40.0, 58.0); // spiral inner radius
    let rmax = rng.uniform_f32(248.0, 262.0); // spiral outer radius
    let base = rng.uniform_f32(34.0, 42.0); // stamp base size
    let ani = rng.uniform_f32(0.06, 0.22); // anisotropic stretch
    let sh = rng.uniform_f32(0.1, 0.34); // shear
    let phi0 = rng.uniform_f32(0.0, TAU_F); // spiral phase
    let acc_i = rng.below(n); // the one accent stamp

    let th1 = turns * TAU_F;
    let b = (rmax / r0).ln() / th1;
    // faint guide spiral
    let mut guide: Vec<Pt> = Vec::with_capacity(261);
    for i in 0..=260 {
        let th = th1 * i as f32 / 260.0;
        let rr = r0 * (b * th).exp();
        guide.push((
            300.0 + rr * (th + phi0).cos(),
            300.0 + rr * (th + phi0).sin(),
        ));
    }
    pl(&mut pm, &guide, 1.1, &path_p);

    let motif = [(0.0f32, -0.54f32), (0.5, 0.36), (-0.46, 0.3)];
    for i in 0..n {
        let t = if n > 1 {
            i as f32 / (n as f32 - 1.0)
        } else {
            0.0
        };
        let th = th1 * t;
        let rr = r0 * (b * th).exp();
        let size = base * lerp(1.0, 0.5, t); // stamps shrink outward
        let ang = th + 0.9;
        let (c, s) = (ang.cos(), ang.sin());
        let ccx = 300.0 + rr * (th + phi0).cos();
        let ccy = 300.0 + rr * (th + phi0).sin();
        let mut tri = [(0.0f32, 0.0f32); 3];
        for k in 0..3 {
            // affine map: rotate * [[1+ani, sh], [0, 1-0.6ani]]
            let mx = motif[k].0 * (1.0 + ani) + motif[k].1 * sh;
            let my = motif[k].1 * (1.0 - ani * 0.6);
            let xx = (c * mx - s * my) * size;
            let yy = (s * mx + c * my) * size;
            tri[k] = (ccx + xx, ccy + yy);
        }
        if i == acc_i {
            fill_poly(&mut pm, &tri, &acc_p);
        } else {
            fill_poly(&mut pm, &tri, &stamp_p);
        }
    }

    pm
}

// ---------------------------------------------------------------------------
// 8. TESSERACT — hypercube projection: inner cube, outer cube and the
//    sixteen connecting edges, one cell face washed faint; the 4D
//    rotation angles come from the seed.
// ---------------------------------------------------------------------------

pub fn tesseract(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let out_p = canvas::solid_a(pal.ink, 0.9);
    let in_p = canvas::solid_a(pal.ink, 0.55);
    let con_p = canvas::solid_a(pal.ink, 0.5);
    let dot_out = canvas::solid_a(pal.ink, 0.9);
    let dot_in = canvas::solid_a(pal.ink, 0.7);
    let face_wash = canvas::solid_a(pal.muted, 0.14);
    let face_acc = canvas::solid_a(pal.accent, 0.92);
    let faint_p = canvas::solid_a(pal.ink, 0.2);

    // seed-derived parameters: 4D rotation angles + 3D view + face
    let a_xw = rng.uniform_f32(0.14, 0.5);
    let a_yw = rng.uniform_f32(0.14, 0.5);
    let a_zw = rng.uniform_f32(0.0, 0.34);
    let az = rng.uniform_f32(0.0, TAU_F);
    let el = rng.uniform_f32(0.45, 1.15);
    let face_ax = rng.below(3);
    let sgn = if rng.bernoulli(0.5) { 1.0f32 } else { -1.0f32 };
    let zoom = rng.uniform_f32(0.94, 1.08);

    let d4 = 2.6f32;
    let mut raw = [(0.0f32, 0.0f32); 16];
    for idx in 0..16usize {
        let x0 = if idx & 1 != 0 { 1.0 } else { -1.0 };
        let y0 = if idx & 2 != 0 { 1.0 } else { -1.0 };
        let z0 = if idx & 4 != 0 { 1.0 } else { -1.0 };
        let w0 = if idx & 8 != 0 { 1.0 } else { -1.0 };
        // 4D rotations in the XW, YW and ZW planes
        let (x1, w1) = rot2(x0, w0, a_xw);
        let (y1, w2) = rot2(y0, w1, a_yw);
        let (z1, w3) = rot2(z0, w2, a_zw);
        // 4D -> 3D perspective, then a 3D view rotation
        let f = 1.0 / (d4 - w3);
        let px = x1 * f * 1.55;
        let py = y1 * f * 1.55;
        let pz = z1 * f * 1.55;
        let ya = py * el.cos() - pz * el.sin();
        let (x2, y2) = rot2(px, ya, az);
        raw[idx] = (x2, y2);
    }
    // fit by radius, centred on the plate
    let mrad = raw
        .iter()
        .map(|q| (q.0 * q.0 + q.1 * q.1).sqrt())
        .fold(1e-9f32, f32::max);
    let fitk = 236.0 * zoom / mrad;
    let q: Vec<Pt> = raw
        .iter()
        .map(|p| (300.0 + p.0 * fitk, 300.0 + p.1 * fitk))
        .collect();

    // faint circumscribed circle + centre cross (construction)
    sc(&mut pm, 300.0, 300.0, 248.0, 1.1, &faint_p);
    tick(&mut pm, 300.0, 300.0, 0.0, 12.0, 1.0, &faint_p);
    tick(&mut pm, 300.0, 300.0, PI_F * 0.5, 12.0, 1.0, &faint_p);

    // edges: pairs of vertices differing in one bit; group by w-bit
    for a in 0..16usize {
        for b in (a + 1)..16usize {
            if (a ^ b).count_ones() == 1 {
                let outa = a & 8 != 0;
                let outb = b & 8 != 0;
                if outa && outb {
                    ln(&mut pm, q[a].0, q[a].1, q[b].0, q[b].1, 2.0, &out_p);
                } else if !outa && !outb {
                    ln(&mut pm, q[a].0, q[a].1, q[b].0, q[b].1, 1.3, &in_p);
                } else {
                    ln(&mut pm, q[a].0, q[a].1, q[b].0, q[b].1, 1.2, &con_p);
                }
            }
        }
    }

    // one cell face of the outer cube washed faint + accent outline
    let bit = 1usize << face_ax;
    let mut face: Vec<Pt> = Vec::with_capacity(4);
    for idx in 0..16usize {
        if idx & 8 == 0 {
            continue;
        }
        let has = idx & bit != 0;
        if (sgn > 0.0 && has) || (sgn < 0.0 && !has) {
            face.push(q[idx]);
        }
    }
    if face.len() == 4 {
        let (mut cxx, mut cyy) = (0.0f32, 0.0f32);
        for p in &face {
            cxx += p.0;
            cyy += p.1;
        }
        cxx *= 0.25;
        cyy *= 0.25;
        let mut f2 = face.clone();
        f2.sort_by(|u, v| {
            (u.1 - cyy)
                .atan2(u.0 - cxx)
                .partial_cmp(&(v.1 - cyy).atan2(v.0 - cxx))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        fill_poly(&mut pm, &f2, &face_wash);
        let mut ring = f2.clone();
        ring.push(f2[0]);
        pl(&mut pm, &ring, 1.7, &face_acc);
    }

    // vertex dots
    for idx in 0..16usize {
        if idx & 8 != 0 {
            fc(&mut pm, q[idx].0, q[idx].1, 2.3, &dot_out);
        } else {
            fc(&mut pm, q[idx].0, q[idx].1, 1.7, &dot_in);
        }
    }

    pm
}

// ---------------------------------------------------------------------------
// 9. FIVE CELL — the 4-simplex projected: 5 vertices, all 10 edges
//    thin, vertices dotted, one tetrahedral cell shaded and accented.
// ---------------------------------------------------------------------------

pub fn five_cell(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let edge_p = canvas::solid_a(pal.ink, 0.78);
    let dot_p = canvas::solid_a(pal.ink, 0.92);
    let cell_wash = canvas::solid_a(pal.muted, 0.075);
    let cell_acc = canvas::solid_a(pal.accent, 0.92);
    let faint_p = canvas::solid_a(pal.ink, 0.28);

    // seed-derived parameters
    let a1 = rng.uniform_f32(0.15, 0.6); // XW rotation
    let a2 = rng.uniform_f32(0.15, 0.6); // YW rotation
    let az = rng.uniform_f32(0.0, TAU_F); // 3D view azimuth
    let el = rng.uniform_f32(0.4, 1.1); // 3D view elevation
    let cell = rng.below(5); // the shaded tetrahedral cell omits this vertex
    let zoom = rng.uniform_f32(0.95, 1.1);

    // regular 5-cell vertices in 4D, centred
    let sq5 = 5.0f32.sqrt();
    let raw: [(f32, f32, f32, f32); 5] = [
        (1.0, 1.0, 1.0, 0.0),
        (1.0, -1.0, -1.0, 0.0),
        (-1.0, 1.0, -1.0, 0.0),
        (-1.0, -1.0, 1.0, 0.0),
        (0.0, 0.0, 0.0, sq5),
    ];
    let wc = sq5 / 5.0; // centroid w
    let d4 = 2.4f32;
    let mut proj = [(0.0f32, 0.0f32); 5];
    for i in 0..5 {
        let (x0, y0, z0, w0) = raw[i];
        let w0 = w0 - wc;
        let (x1, w1) = rot2(x0, w0, a1);
        let (y1, w2) = rot2(y0, w1, a2);
        let f = 1.0 / (d4 - w2);
        let px = x1 * f * 1.5;
        let py = y1 * f * 1.5;
        let pz = z0 * f * 1.5;
        let ya = py * el.cos() - pz * el.sin();
        let (x2, y2) = rot2(px, ya, az);
        proj[i] = (x2, y2);
    }
    let mrad = proj
        .iter()
        .map(|q| (q.0 * q.0 + q.1 * q.1).sqrt())
        .fold(1e-9f32, f32::max);
    let fitk = 238.0 * zoom / mrad;
    let v: Vec<Pt> = proj
        .iter()
        .map(|p| (300.0 + p.0 * fitk, 300.0 + p.1 * fitk))
        .collect();

    // degree tick ring around the circumscribed circle (projection frame)
    let ring_p = canvas::solid_a(pal.ink, 0.55);
    let nt = 60usize;
    for t in 0..nt {
        let ang = TAU_F * t as f32 / nt as f32;
        let big = t % 5 == 0;
        let r_in = if big { 238.0 } else { 243.0 };
        ln(
            &mut pm,
            300.0 + r_in * ang.cos(),
            300.0 + r_in * ang.sin(),
            300.0 + 251.0 * ang.cos(),
            300.0 + 251.0 * ang.sin(),
            if big { 1.2 } else { 1.0 },
            &ring_p,
        );
    }

    // radial projection spokes: centre to each vertex (projection rays)
    let spoke_p = canvas::solid_a(pal.ink, 0.44);
    for i in 0..5 {
        ln(&mut pm, 300.0, 300.0, v[i].0, v[i].1, 1.1, &spoke_p);
    }

    // ghost second rotation frame superposed (another cell of the rotation)
    let b1 = a1 + 0.45;
    let mut proj2 = [(0.0f32, 0.0f32); 5];
    for i in 0..5 {
        let (x0, y0, z0, w0) = raw[i];
        let w0 = w0 - wc;
        let (x1, w1) = rot2(x0, w0, b1);
        let (y1, w2) = rot2(y0, w1, a2 + 0.3);
        let f = 1.0 / (d4 - w2);
        let px = x1 * f * 1.5;
        let py = y1 * f * 1.5;
        let pz = z0 * f * 1.5;
        let ya = py * el.cos() - pz * el.sin();
        let (x2, y2) = rot2(px, ya, az);
        proj2[i] = (x2, y2);
    }
    let ghost_p = canvas::solid_a(pal.ink, 0.48);
    let v2: Vec<Pt> = proj2
        .iter()
        .map(|p| (300.0 + p.0 * fitk, 300.0 + p.1 * fitk))
        .collect();
    for i in 0..5 {
        for j in (i + 1)..5 {
            ln(&mut pm, v2[i].0, v2[i].1, v2[j].0, v2[j].1, 1.1, &ghost_p);
        }
    }

    // faint circumscribed circle + centre cross + inner projection sphere
    sc(&mut pm, 300.0, 300.0, 246.0, 1.1, &faint_p);
    sc(&mut pm, 300.0, 300.0, 246.0 * 0.62, 0.9, &faint_p);
    tick(&mut pm, 300.0, 300.0, 0.0, 11.0, 1.0, &faint_p);
    tick(&mut pm, 300.0, 300.0, PI_F * 0.5, 11.0, 1.0, &faint_p);

    // the shaded cell: tetrahedron of the four vertices != `cell`
    let mut cv: Vec<usize> = Vec::with_capacity(4);
    for i in 0..5 {
        if i != cell {
            cv.push(i);
        }
    }
    if cv.len() == 4 {
        let faces = [(0usize, 1, 2), (0, 1, 3), (0, 2, 3), (1, 2, 3)];
        for (ia, ib, ic) in faces {
            let tri = [v[cv[ia]], v[cv[ib]], v[cv[ic]]];
            fill_poly(&mut pm, &tri, &cell_wash);
        }
    }

    // all 10 edges; cell edges accented, the rest thin
    for i in 0..5 {
        for j in (i + 1)..5 {
            let in_cell = i != cell && j != cell;
            if in_cell {
                ln(&mut pm, v[i].0, v[i].1, v[j].0, v[j].1, 2.5, &cell_acc);
            } else {
                ln(&mut pm, v[i].0, v[i].1, v[j].0, v[j].1, 1.9, &edge_p);
            }
            // edge-midpoint registration tick (projection notation)
            let mx = (v[i].0 + v[j].0) * 0.5;
            let my = (v[i].1 + v[j].1) * 0.5;
            fc(&mut pm, mx, my, 1.1, &faint_p);
        }
    }

    // vertex dots + crosshair registration
    for i in 0..5 {
        fc(&mut pm, v[i].0, v[i].1, 3.6, &dot_p);
        let tr = 11.0;
        ln(&mut pm, v[i].0 - tr, v[i].1, v[i].0 + tr, v[i].1, 1.0, &faint_p);
        ln(&mut pm, v[i].0, v[i].1 - tr, v[i].0, v[i].1 + tr, 1.0, &faint_p);
    }

    pm
}

// ---------------------------------------------------------------------------
// 10. GYROID SECTION — contour lines of a gyroid cross-section: the
//     implicit sin-cos-sin level set on a 200-point grid, a labyrinth
//     with no self-intersection; one passage accented.
// ---------------------------------------------------------------------------

pub fn gyroid_section(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let main_p = canvas::solid_a(pal.ink, 0.85);
    let faint_p = canvas::solid_a(pal.ink, 0.26);
    let acc_p = canvas::solid_a(pal.accent, 0.95);

    // seed-derived parameters
    let lam = rng.uniform_f32(150.0, 235.0); // pattern wavelength
    let zph = rng.uniform_f32(0.0, 1.0); // slice height (fraction of lambda)
    let fl = rng.uniform_f32(0.35, 0.6); // flanking level offset
    let ax = rng.uniform_f32(150.0, 450.0); // accent window centre
    let ay = rng.uniform_f32(150.0, 450.0);
    let ar = rng.uniform_f32(46.0, 74.0); // accent window radius
    let wid = rng.uniform_f32(1.5, 1.9); // primary contour width

    let n = 200usize; // grid resolution (<= 220 per the plate budget)
    let lo = 36.0f32;
    let hi = 564.0f32;
    let k = TAU_F / lam;
    let zc = zph * lam;
    let sz = (k * zc).sin();
    let cz = (k * zc).cos();
    let mut field = vec![0.0f32; n * n];
    for j in 0..n {
        let py = lo + (hi - lo) * j as f32 / (n as f32 - 1.0);
        let sy = (k * py).sin();
        let cy = (k * py).cos();
        for i in 0..n {
            let px = lo + (hi - lo) * i as f32 / (n as f32 - 1.0);
            // gyroid slice: sin x cos y + sin y cos z + sin z cos x at z = zc
            field[j * n + i] =
                (k * px).sin() * cy + sy * cz + sz * (k * px).cos();
        }
    }
    let to_px = |gv: f32| -> f32 { lo + (hi - lo) * gv / (n as f32 - 1.0) };
    let map_seg = |s: (f32, f32, f32, f32)| -> (f32, f32, f32, f32) {
        (to_px(s.0), to_px(s.1), to_px(s.2), to_px(s.3))
    };

    // flanking levels first (faint construction curves)
    let lva = canvas::contour_segments(&field, n, n, fl);
    let lvb = canvas::contour_segments(&field, n, n, -fl);
    let fa: Vec<(f32, f32, f32, f32)> = lva.iter().map(|s| map_seg(*s)).collect();
    let fb: Vec<(f32, f32, f32, f32)> = lvb.iter().map(|s| map_seg(*s)).collect();
    seg_batch(&mut pm, &fa, 1.1, &faint_p);
    seg_batch(&mut pm, &fb, 1.1, &faint_p);

    // zero level: ink everywhere except a disc around the accent point
    let segs = canvas::contour_segments(&field, n, n, 0.0);
    let mut far: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut near: Vec<(f32, f32, f32, f32)> = Vec::new();
    for s in &segs {
        let mx = to_px((s.0 + s.2) * 0.5);
        let my = to_px((s.1 + s.3) * 0.5);
        let dd = (mx - ax) * (mx - ax) + (my - ay) * (my - ay);
        if dd < ar * ar {
            near.push(map_seg(*s));
        } else {
            far.push(map_seg(*s));
        }
    }
    seg_batch(&mut pm, &far, wid, &main_p);
    seg_batch(&mut pm, &near, 2.3, &acc_p);

    pm
}

// ---------------------------------------------------------------------------
// 11. RULED HYPERBOLOID — straight generators only, two ring rails and
//     a waist circle, the mirrored family ghosted, silhouette curves
//     faint; one generator accent.
// ---------------------------------------------------------------------------

pub fn ruled_hyperboloid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ring_p = canvas::solid_a(pal.ink, 0.85);
    let str_p = canvas::solid_a(pal.ink, 0.72);
    let ghost_p = canvas::solid_a(pal.ink, 0.2);
    let waist_p = canvas::solid_a(pal.ink, 0.35);
    let sil_p = canvas::solid_a(pal.ink, 0.3);
    let tick_p = canvas::solid_a(pal.ink, 0.5);
    let acc_p = canvas::solid_a(pal.accent, 0.95);

    // seed-derived parameters
    let rr = rng.uniform_f32(196.0, 224.0); // ring radius
    let hh = rng.uniform_f32(196.0, 224.0); // half height
    let tw = rng.uniform_f32(0.38, 0.72); // generator twist
    let sq = rng.uniform_f32(0.26, 0.4); // ring ellipse ratio
    let ns = rng.int(24, 34) as usize; // generators per family
    let ghost2 = rng.bernoulli(0.6); // mirrored family shown
    let acc = rng.below(ns); // the one accent generator

    let cx = 300.0;
    let cy = 300.0;
    let rt = cy - hh;
    let rb = cy + hh;
    // faint central axis
    ln(&mut pm, cx, rt - 26.0, cx, rb + 26.0, 1.0, &ghost_p);

    // mirrored family B, ghosted (the doubly-ruled nature)
    if ghost2 {
        for i in 0..ns {
            if i % 2 == 0 {
                let t = i as f32 / ns as f32 * TAU_F;
                let ta = (cx + rr * (t - tw).cos(), rt + sq * rr * (t - tw).sin());
                let ba = (cx + rr * (t + tw).cos(), rb + sq * rr * (t + tw).sin());
                ln(&mut pm, ta.0, ta.1, ba.0, ba.1, 1.1, &ghost_p);
            }
        }
    }

    // family A: straight generators between twisted ring points
    let mut tops: Vec<Pt> = Vec::with_capacity(ns);
    let mut bots: Vec<Pt> = Vec::with_capacity(ns);
    for i in 0..ns {
        let t = i as f32 / ns as f32 * TAU_F;
        tops.push((cx + rr * (t + tw).cos(), rt + sq * rr * (t + tw).sin()));
        bots.push((cx + rr * (t - tw).cos(), rb + sq * rr * (t - tw).sin()));
    }
    for i in 0..ns {
        if i == acc {
            ln(&mut pm, tops[i].0, tops[i].1, bots[i].0, bots[i].1, 2.2, &acc_p);
            fc(&mut pm, tops[i].0, tops[i].1, 2.4, &acc_p);
            fc(&mut pm, bots[i].0, bots[i].1, 2.4, &acc_p);
        } else {
            ln(&mut pm, tops[i].0, tops[i].1, bots[i].0, bots[i].1, 1.4, &str_p);
        }
    }

    // rails: top and bottom ring ellipses, then the waist circle whose
    // radius is exactly r*cos(tw) — the midpoints of the generators
    for ry in [rt, rb] {
        let mut ring: Vec<Pt> = Vec::with_capacity(73);
        for i in 0..=72 {
            let a = i as f32 / 72.0 * TAU_F;
            ring.push((cx + rr * a.cos(), ry + sq * rr * a.sin()));
        }
        pl(&mut pm, &ring, 2.0, &ring_p);
    }
    let rw2 = rr * tw.cos();
    let mut waist: Vec<Pt> = Vec::with_capacity(61);
    for i in 0..=60 {
        let a = i as f32 / 60.0 * TAU_F;
        waist.push((cx + rw2 * a.cos(), cy + sq * rw2 * a.sin()));
    }
    pl(&mut pm, &waist, 1.4, &waist_p);

    // silhouette: envelope of the generators (max / min x at each height)
    let mut envl: Vec<Pt> = Vec::new();
    let mut envr: Vec<Pt> = Vec::new();
    for s in 0..=44 {
        let yy = lerp(rt - sq * rr * 0.7, rb + sq * rr * 0.7, s as f32 / 44.0);
        let mut maxx = -1.0e9f32;
        let mut minx = 1.0e9f32;
        for i in 0..ns {
            let ta = tops[i];
            let ba = bots[i];
            if (ta.1 - yy) * (ba.1 - yy) < 0.0 {
                let denom = ba.1 - ta.1;
                if denom.abs() > 1e-6 {
                    let tt = (yy - ta.1) / denom;
                    let xx = ta.0 + (ba.0 - ta.0) * tt;
                    if xx > maxx {
                        maxx = xx;
                    }
                    if xx < minx {
                        minx = xx;
                    }
                }
            }
        }
        if maxx > -1.0e8 && minx < 1.0e8 {
            envr.push((maxx, yy));
            envl.push((minx, yy));
        }
    }
    pl(&mut pm, &envl, 1.3, &sil_p);
    pl(&mut pm, &envr, 1.3, &sil_p);

    // joint ticks where the generators meet the rails
    for i in 0..ns {
        let t = i as f32 / ns as f32 * TAU_F;
        tick(&mut pm, tops[i].0, tops[i].1, t + tw + PI_F * 0.5, 5.0, 1.1, &tick_p);
        tick(&mut pm, bots[i].0, bots[i].1, t - tw + PI_F * 0.5, 5.0, 1.1, &tick_p);
    }

    pm
}

// ---------------------------------------------------------------------------
// 12. SUPERELLIPSE NEST — Lame curves morphing from astroid to circle
//     to squircle; one member accent; centre cross faint.
// ---------------------------------------------------------------------------

pub fn superellipse_nest(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink_p = canvas::solid_a(pal.ink, 0.82);
    let wash_p = canvas::solid_a(pal.muted, 0.09);
    let acc_p = canvas::solid_a(pal.accent, 0.95);
    let faint_p = canvas::solid_a(pal.ink, 0.3);

    // seed-derived parameters
    let k = rng.int(5, 8) as usize; // 5..7 nested members
    let n0 = rng.uniform_f32(0.62, 0.78); // astroid exponent
    let n1 = rng.uniform_f32(3.6, 4.8); // squircle exponent
    let swapdir = rng.bernoulli(0.5); // morph direction (inside out)
    let rmax = rng.uniform_f32(248.0, 266.0); // outer member radius
    let rmin = rng.uniform_f32(58.0, 96.0); // inner member radius
    let acc = rng.below(k); // the one accent member
    let rot = rng.uniform_f32(-0.22, 0.22); // nest rotation

    let kk = k.max(2);
    for i in 0..kk {
        let t = i as f32 / (kk as f32 - 1.0);
        let (ea, eb) = if swapdir { (n1, n0) } else { (n0, n1) };
        let ne = lerp(ea, eb, t.powf(0.85));
        let ra = lerp(rmax, rmin, t);
        let pts = superellipse_pts(300.0, 300.0, ra, ne, rot, 108);
        if i == acc {
            fill_poly(&mut pm, &pts, &wash_p);
            pl(&mut pm, &pts, 2.4, &acc_p);
        } else {
            pl(&mut pm, &pts, lerp(1.35, 1.9, t), &ink_p);
        }
    }
    // faint centre cross
    ln(&mut pm, 287.0, 300.0, 313.0, 300.0, 1.1, &faint_p);
    ln(&mut pm, 300.0, 287.0, 300.0, 313.0, 1.1, &faint_p);

    pm
}

// ---------------------------------------------------------------------------
// 13. CATENARY CHAIN — hanging chains between support posts of varying
//     heights; sag depth varies per chain; posts ticked; one chain
//     accent.
// ---------------------------------------------------------------------------

pub fn catenary_chain(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let post_p = canvas::solid_a(pal.ink, 0.88);
    let chain_p = canvas::solid_a(pal.ink, 0.82);
    let acc_p = canvas::solid_a(pal.accent, 0.95);
    let tick_p = canvas::solid_a(pal.ink, 0.4);
    let ground_p = canvas::solid_a(pal.ink, 0.75);
    let hatch_p = canvas::solid_a(pal.ink, 0.35);

    // seed-derived parameters
    let np = rng.int(6, 8) as usize; // 6..7 posts
    let sag_lo = rng.uniform_f32(26.0, 46.0); // taut-chain catenary
    let sag_hi = rng.uniform_f32(60.0, 88.0); // slack-chain catenary
    let cw = rng.uniform_f32(1.8, 2.3); // chain stroke width
    let acc = rng.below(np - 1); // the one accent chain
    let tick_sp = rng.uniform_f32(30.0, 44.0); // post tick spacing
    let strand_gap = rng.uniform_f32(6.0, 10.0); // second strand offset

    let ground = 546.0;
    // post x positions: even spread plus jitter
    let mut xs: Vec<f32> = Vec::with_capacity(np);
    for i in 0..np {
        let j = rng.uniform_f32(-9.0, 9.0);
        xs.push(lerp(78.0, 522.0, i as f32 / (np as f32 - 1.0)) + j);
    }
    // post tops: varying heights
    let mut tops: Vec<f32> = Vec::with_capacity(np);
    for _i in 0..np {
        let ty = rng.uniform_f32(128.0, 320.0);
        tops.push(ty);
    }

    // ground line + hatch ticks
    ln(&mut pm, 40.0, ground, 560.0, ground, 2.4, &ground_p);
    let mut gx = 48.0f32;
    while gx < 554.0 {
        ln(&mut pm, gx, ground + 2.0, gx - 6.0, ground + 9.0, 1.2, &hatch_p);
        gx += 20.0;
    }

    // posts
    for i in 0..np {
        ln(&mut pm, xs[i], tops[i], xs[i], ground, 3.4, &post_p);
        // cap tick + anchor dot
        ln(&mut pm, xs[i] - 5.0, tops[i], xs[i] + 5.0, tops[i], 2.2, &post_p);
        fc(&mut pm, xs[i], tops[i], 2.5, &post_p);
        // measuring ticks down the post
        let mut y = tops[i] + tick_sp;
        let mut side = 1.0f32;
        while y < ground - 10.0 {
            ln(&mut pm, xs[i], y, xs[i] + side * 5.0, y, 1.2, &tick_p);
            side = -side;
            y += tick_sp;
        }
    }

    // chains between consecutive post tops: double strand (fence weave)
    for i in 0..np - 1 {
        let sagc = rng.uniform_f32(sag_lo, sag_hi);
        let pts = catenary_pts((xs[i], tops[i]), (xs[i + 1], tops[i + 1]), sagc, 40);
        if i == acc {
            pl(&mut pm, &pts, cw + 0.8, &acc_p);
            let low: Vec<Pt> = pts.iter().map(|q| (q.0, q.1 + strand_gap)).collect();
            pl(&mut pm, &low, cw * 0.8, &acc_p);
        } else {
            pl(&mut pm, &pts, cw, &chain_p);
            let low: Vec<Pt> = pts.iter().map(|q| (q.0, q.1 + strand_gap)).collect();
            pl(&mut pm, &low, cw * 0.8, &chain_p);
            // weave ties between the strands every ~22px
            for k in (4..pts.len()).step_by(9) {
                ln(
                    &mut pm,
                    pts[k].0,
                    pts[k].1,
                    pts[k].0,
                    pts[k].1 + strand_gap,
                    0.9,
                    &hatch_p,
                );
            }
        }
    }

    pm
}

// ---------------------------------------------------------------------------
// 14. BORROMEAN RINGS — three circles in the triangular arrangement;
//     the under strand breaks at every crossing (the only connector
//     breaks), so no two rings are linked; one ring accent.
// ---------------------------------------------------------------------------

pub fn borromean(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ring_p = canvas::solid_a(pal.ink, 0.88);
    let partner_p = canvas::solid_a(pal.ink, 0.28);
    let acc_p = canvas::solid_a(pal.accent, 0.95);
    let tri_p = canvas::solid_a(pal.ink, 0.22);
    let dot_p = canvas::solid_a(pal.ink, 0.7);

    // seed-derived parameters
    let cc = rng.uniform_f32(92.0, 112.0); // centre circumradius
    let rf = rng.uniform_f32(1.12, 1.3); // ring radius factor
    let rw = rng.uniform_f32(2.4, 3.2); // ring stroke width
    let rot = rng.uniform_f32(0.0, TAU_F); // triangle rotation
    let acc = rng.below(3); // the one accent ring
    let gf = rng.uniform_f32(2.0, 2.8); // gap factor (x ring width)

    let r = cc * rf;
    let mut centers = [(0.0f32, 0.0f32); 3];
    for k in 0..3 {
        let a = rot + k as f32 * TAU_F / 3.0;
        centers[k] = (300.0 + cc * a.cos(), 300.0 + cc * a.sin());
    }

    // dominance: ring (k+1)%3 passes over ring k at BOTH of their
    // crossings — the cyclic weave that makes the triple interlocked
    // while every pair stays unlinked
    let mut events: [Vec<(f32, bool)>; 3] = [vec![], vec![], vec![]];
    for i in 0..3 {
        for j in (i + 1)..3 {
            let winner = if j == (i + 1) % 3 { j } else { i };
            if let Some((p, q)) = circ_circ(centers[i], r, centers[j], r) {
                for pt in [p, q] {
                    let ai = (pt.1 - centers[i].1).atan2(pt.0 - centers[i].0);
                    let aj = (pt.1 - centers[j].1).atan2(pt.0 - centers[j].0);
                    events[i].push((ai, i != winner));
                    events[j].push((aj, j != winner));
                }
            }
        }
    }

    // construction: the triangle of centres + its centre dot
    pl(
        &mut pm,
        &[centers[0], centers[1], centers[2], centers[0]],
        1.1,
        &tri_p,
    );
    fc(&mut pm, 300.0, 300.0, 1.8, &dot_p);

    // faint partner circles just inside each ring (band feel)
    for k in 0..3 {
        sc(&mut pm, centers[k].0, centers[k].1, r - 6.5, 1.4, &partner_p);
    }

    // the rings, broken where they pass under
    let gap = (rw * gf + 1.2) / r;
    for k in 0..3 {
        let paint = if k == acc { &acc_p } else { &ring_p };
        let wuse = if k == acc { rw + 0.5 } else { rw };
        let mut ev = events[k].clone();
        if ev.is_empty() {
            let full = arcpts(centers[k].0, centers[k].1, r, 0.0, TAU_F as f64, 96);
            pl(&mut pm, &full, wuse, paint);
            continue;
        }
        ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let ne = ev.len();
        for e in 0..ne {
            let (a1, u1) = ev[e];
            let (mut a2, u2) = ev[(e + 1) % ne];
            if e + 1 == ne {
                a2 += TAU_F;
            }
            let g1 = if u1 { gap * 0.5 } else { 0.0 };
            let g2 = if u2 { gap * 0.5 } else { 0.0 };
            let s0 = a1 + g1;
            let s1 = a2 - g2;
            if s1 > s0 + 1e-3 {
                let steps = (((s1 - s0) * r) / 4.0).ceil().max(4.0) as usize;
                let pts = arcpts(centers[k].0, centers[k].1, r, s0 as f64, s1 as f64, steps);
                pl(&mut pm, &pts, wuse, paint);
            }
        }
    }

    // small dots at the six crossing points
    for k in 0..3 {
        for &(ang, _u) in &events[k] {
            let px = centers[k].0 + r * ang.cos();
            let py = centers[k].1 + r * ang.sin();
            fc(&mut pm, px, py, 1.5, &dot_p);
        }
    }

    pm
}

// ---------------------------------------------------------------------------
// 15. TRIBAR — the Penrose impossible triangle: three beams with cyclic
//     over/under breaks at the corners, joint ticks, shaded faces and a
//     small scale figure mark.
// ---------------------------------------------------------------------------

pub fn tribar(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink_p = canvas::solid_a(pal.ink, 0.85);
    let wash_p = canvas::solid_a(pal.muted, 0.1);
    let band_p = canvas::solid_a(pal.ink, 0.17);
    let tick_p = canvas::solid_a(pal.ink, 0.7);
    let acc_p = canvas::solid_a(pal.accent, 0.95);
    let faint_p = canvas::solid_a(pal.ink, 0.18);
    let scale_p = canvas::solid_a(pal.ink, 0.55);

    // seed-derived parameters
    let s = rng.uniform_f32(300.0, 340.0); // triangle side
    let b = rng.uniform_f32(34.0, 44.0); // beam width
    let flip = if rng.bernoulli(0.5) { 0.0f32 } else { PI_F / 3.0 };
    let turnj = rng.uniform_f32(-0.3, 0.3);
    let ef = rng.uniform_f32(1.05, 1.3); // beam extension past corners
    let acc_c = rng.below(3); // the corner with the accent joint mark
    let tickf = rng.uniform_f32(0.5, 0.8); // joint tick length factor

    let rot = flip + turnj;
    let rc = s / 3.0f32.sqrt();
    let mut t = [(0.0f32, 0.0f32); 3];
    for k in 0..3 {
        let a = -PI_F * 0.5 + k as f32 * TAU_F / 3.0 + rot;
        t[k] = (300.0 + rc * a.cos(), 300.0 + rc * a.sin());
    }

    // faint circumscribed circle (construction)
    sc(&mut pm, 300.0, 300.0, rc + b * 0.8, 1.1, &faint_p);

    let ext = b * ef;
    let hb = b * 0.5;
    for k in 0..3 {
        let va = t[k];
        let vb = t[(k + 1) % 3];
        let dx = vb.0 - va.0;
        let dy = vb.1 - va.1;
        let len = (dx * dx + dy * dy).sqrt().max(1e-4);
        let ux = dx / len;
        let uy = dy / len;
        let nx = -uy;
        let ny = ux;
        let ax0 = va.0 - ux * ext;
        let ay0 = va.1 - uy * ext;
        let ltot = len + 2.0 * ext;
        // this beam is UNDER at its start corner (gap) and OVER at its
        // end corner (ticks) — the cyclic dominance of the tribar
        let gpos = ext;
        let gw = 0.8 * b;
        let gp0 = (gpos - gw).max(0.5);
        let gp1 = (gpos + gw).min(ltot - 0.5);
        let offp = |pp: f32, o: f32| -> Pt { (ax0 + ux * pp + nx * o, ay0 + uy * pp + ny * o) };
        // shaded inner band faces toward the triangle centre
        let mid = ((va.0 + vb.0) * 0.5, (va.1 + vb.1) * 0.5);
        let sgn = if (300.0 - mid.0) * nx + (300.0 - mid.1) * ny > 0.0 {
            1.0
        } else {
            -1.0
        };
        let bw = b * 0.3;
        for (p0, p1) in [(0.0f32, gp0), (gp1, ltot)] {
            if p1 <= p0 {
                continue;
            }
            // beam wash
            let wash = [
                offp(p0, hb),
                offp(p1, hb),
                offp(p1, -hb),
                offp(p0, -hb),
            ];
            fill_poly(&mut pm, &wash, &wash_p);
            // shaded inner face band
            let band = [
                offp(p0, sgn * hb),
                offp(p1, sgn * hb),
                offp(p1, sgn * (hb - bw)),
                offp(p0, sgn * (hb - bw)),
            ];
            fill_poly(&mut pm, &band, &band_p);
            // the two long edges
            ln(&mut pm, offp(p0, hb).0, offp(p0, hb).1, offp(p1, hb).0, offp(p1, hb).1, 2.2, &ink_p);
            ln(&mut pm, offp(p0, -hb).0, offp(p0, -hb).1, offp(p1, -hb).0, offp(p1, -hb).1, 2.2, &ink_p);
        }
        // end caps
        ln(&mut pm, offp(0.0, hb).0, offp(0.0, hb).1, offp(0.0, -hb).0, offp(0.0, -hb).1, 2.2, &ink_p);
        ln(&mut pm, offp(ltot, hb).0, offp(ltot, hb).1, offp(ltot, -hb).0, offp(ltot, -hb).1, 2.2, &ink_p);
        // joint ticks near the over corner
        let tpaint = if (k + 1) % 3 == acc_c { &acc_p } else { &tick_p };
        for tp in [ltot - ext * 0.55, ltot - ext * 1.45] {
            let toff = b * tickf * 0.5; // tick spans half to four-fifths of the beam
            let ta = offp(tp, toff);
            let tb = offp(tp, -toff);
            ln(&mut pm, ta.0, ta.1, tb.0, tb.1, 1.4, tpaint);
        }
    }

    // one accent element: the marked impossible joint at corner acc_c
    let k2 = (acc_c + 2) % 3;
    let dxx = t[(k2 + 1) % 3].0 - t[k2].0;
    let dyy = t[(k2 + 1) % 3].1 - t[k2].1;
    let dl = (dxx * dxx + dyy * dyy).sqrt().max(1e-4);
    let ux2 = dxx / dl;
    let uy2 = dyy / dl;
    let nx2 = -uy2;
    let ny2 = ux2;
    let hs = b * 0.34;
    let cpt = t[acc_c];
    let sq = [
        (cpt.0 + ux2 * hs + nx2 * hs, cpt.1 + uy2 * hs + ny2 * hs),
        (cpt.0 - ux2 * hs + nx2 * hs, cpt.1 - uy2 * hs + ny2 * hs),
        (cpt.0 - ux2 * hs - nx2 * hs, cpt.1 - uy2 * hs - ny2 * hs),
        (cpt.0 + ux2 * hs - nx2 * hs, cpt.1 + uy2 * hs - ny2 * hs),
        (cpt.0 + ux2 * hs + nx2 * hs, cpt.1 + uy2 * hs + ny2 * hs),
    ];
    pl(&mut pm, &sq, 1.9, &acc_p);

    // small scale figure mark: a divided beam with a baseline tick
    let sx0 = 64.0;
    let sy0 = 512.0;
    let sl = 54.0;
    ln(&mut pm, sx0, sy0 - 4.0, sx0 + sl, sy0 - 4.0, 1.2, &scale_p);
    ln(&mut pm, sx0, sy0 + 4.0, sx0 + sl, sy0 + 4.0, 1.2, &scale_p);
    ln(&mut pm, sx0, sy0 - 4.0, sx0, sy0 + 4.0, 1.2, &scale_p);
    ln(&mut pm, sx0 + sl, sy0 - 4.0, sx0 + sl, sy0 + 4.0, 1.2, &scale_p);
    for d in 1..4 {
        let xx = sx0 + sl * d as f32 / 4.0;
        ln(&mut pm, xx, sy0 - 4.0, xx, sy0 + 4.0, 1.1, &scale_p);
    }
    ln(&mut pm, sx0, sy0 + 12.0, sx0 + sl, sy0 + 12.0, 1.1, &scale_p);

    pm
}

// ---------------------------------------------------------------------------
// registry
// ---------------------------------------------------------------------------

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "vesica_chain",
        label: "VESICA PISCIS - CHAINED LENSES",
        families: &["bone", "sepia", "verdigris"],
        draw: vesica_chain,
    },
    EngineDef {
        name: "golden_subdivision",
        label: "GOLDEN RECTANGLES - SPIRAL QUARTERS",
        families: &["sepia", "rye", "bone"],
        draw: golden_subdivision,
    },
    EngineDef {
        name: "phyllotaxis_dots",
        label: "FERMAT SPIRAL - SUNFLOWER PACKING",
        families: &["forest", "moss", "rye"],
        draw: phyllotaxis_dots,
    },
    EngineDef {
        name: "reuleaux_roll",
        label: "REULEAUX TRIANGLE - ROTOR IN HOLE",
        families: &["charcoal", "bone"],
        draw: reuleaux_roll,
    },
    EngineDef {
        name: "zindler_roll",
        label: "ZINDLER CURVES - BEASTS OF BURDEN",
        families: &["sepia", "bone"],
        draw: zindler_roll,
    },
    EngineDef {
        name: "bezier_lattice",
        label: "BEZIER MESH - CONTROL NET",
        families: &["ultramarine", "glacier"],
        draw: bezier_lattice,
    },
    EngineDef {
        name: "affine_stamp",
        label: "AFFINE MOTIF - ONE STAMP REPEATED",
        families: &["indigo", "sepia", "bone"],
        draw: affine_stamp,
    },
    EngineDef {
        name: "tesseract",
        label: "TESSERACT - HYPERCUBE PROJECTION",
        families: &["indigo", "abyss", "bone"],
        draw: tesseract,
    },
    EngineDef {
        name: "five_cell",
        label: "5-CELL - SIMPLEX PROJECTION",
        families: &["plum", "bone"],
        draw: five_cell,
    },
    EngineDef {
        name: "gyroid_section",
        label: "GYROID - MINIMAL SURFACE SLICE",
        families: &["glacier", "salt"],
        draw: gyroid_section,
    },
    EngineDef {
        name: "ruled_hyperboloid",
        label: "RULED SURFACE - STRAIGHT GENERATORS",
        families: &["ultramarine", "glacier", "bone"],
        draw: ruled_hyperboloid,
    },
    EngineDef {
        name: "superellipse_nest",
        label: "SUPERELLIPSE FAMILY - LAME CURVES",
        families: &["bone", "rye", "sepia"],
        draw: superellipse_nest,
    },
    EngineDef {
        name: "catenary_chain",
        label: "HANGING CHAINS - CATENARY SAG",
        families: &["sepia", "bone"],
        draw: catenary_chain,
    },
    EngineDef {
        name: "borromean",
        label: "BORROMEAN RINGS - NO TWO LINKED",
        families: &["oxblood", "sepia", "bone"],
        draw: borromean,
    },
    EngineDef {
        name: "tribar",
        label: "PENROSE TRIBAR - IMPOSSIBLE BEAM",
        families: &["sepia", "oxblood", "bone"],
        draw: tribar,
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
        // count and names must match the school manifest EXACTLY
        assert_eq!(DEFS.len(), 15, "school must contribute exactly 15 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
