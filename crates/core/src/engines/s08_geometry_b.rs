//! SCHOOL S08 — GEOMETRY (slice B): fifteen design species.
//!
//! Design language: the geometer's plate. Each species is a construction
//! made visible — an impossible staircase, a perfect squared dissection,
//! a triangle reassembled as a square, tangram figures sharing their
//! pieces, a triangular-lattice march, an imperfect pentomino packing,
//! recursive pinwheel tiles, Farey-circle tangencies, inversion images,
//! spread points on a hemisphere, Voronoi walls, a mesh of great
//! circles, orange-slice lunes, the conic family of one cone, and a
//! parabola built from its focus and directrix — all drawn as precise
//! ink with faint construction lines, dashed cuts, ticked corners and
//! exactly one restrained accent per plate.
//!
//! Shared conventions: logical 600x600 coordinates scaled 2x on draw;
//! primary marks at width >= 1.2 logical px and alpha >= 0.5 while
//! construction lines stay faint; washes sit in the 0.035..0.22 alpha
//! band; compositions fill the plate with 2..50% ink; no letters or
//! glyphs anywhere; every species draws at least three parameters
//! from the seed; nothing panics and no unsafe code is used.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::{FillRule, Paint, Pixmap, Transform};

const PI_F: f32 = std::f32::consts::PI;
const TAU_F: f32 = std::f32::consts::TAU;

// ---------------------------------------------------------------------------
// shared helpers (all coordinates logical 600x600, scaled on draw)
// ---------------------------------------------------------------------------

fn cn(v: f32, lo: f32, hi: f32) -> f32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// stroke a logical-coordinate polyline
fn pl(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, paint: &Paint<'static>) {
    if pts.len() < 2 {
        return;
    }
    let dev: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
    canvas::polyline(pm, &dev, s2(w), paint);
}

/// straight segment in logical coordinates
fn ln(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, paint: &Paint<'static>) {
    canvas::line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), paint);
}

/// filled circle in logical coordinates
fn fc(pm: &mut Pixmap, x: f32, y: f32, r: f32, paint: &Paint<'static>) {
    canvas::fill_circle(pm, s2(x), s2(y), s2(r.max(0.15)), paint);
}

/// outlined circle in logical coordinates
fn sc(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, paint: &Paint<'static>) {
    canvas::stroke_circle(pm, s2(x), s2(y), s2(r.max(0.3)), s2(w), paint);
}

/// filled axis-aligned rectangle in logical coordinates
fn fr(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, paint: &Paint<'static>) {
    canvas::fill_rect(pm, s2(x), s2(y), s2(w.max(0.0)), s2(h.max(0.0)), paint);
}

/// rectangle outline in logical coordinates
fn sr(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, lw: f32, paint: &Paint<'static>) {
    canvas::stroke_rect(pm, s2(x), s2(y), s2(w.max(0.0)), s2(h.max(0.0)), s2(lw), paint);
}

/// sampled circular arc as logical points (canvas y-down angles)
fn arcpts(cx: f32, cy: f32, r: f32, a0: f64, a1: f64, n: usize) -> Vec<(f32, f32)> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            (cx + r * a.cos() as f32, cy + r * a.sin() as f32)
        })
        .collect()
}

/// filled polygon in logical coordinates (winding rule)
fn fill_poly(pm: &mut Pixmap, pts: &[(f32, f32)], paint: &Paint<'static>) {
    if pts.len() < 3 {
        return;
    }
    let mut pb = tiny_skia::PathBuilder::new();
    pb.move_to(s2(pts[0].0), s2(pts[0].1));
    for p in &pts[1..] {
        pb.line_to(s2(p.0), s2(p.1));
    }
    pb.close();
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
    }
}

/// dashed logical polyline: draw `dash` points, skip `gap`
fn dash_pl(
    pm: &mut Pixmap,
    pts: &[(f32, f32)],
    dash: usize,
    gap: usize,
    w: f32,
    paint: &Paint<'static>,
) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let period = (dash + gap).max(1);
    for i in 0..n - 1 {
        if i % period < dash {
            ln(pm, pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1, w, paint);
        }
    }
}

/// rotate a point about a center
fn rot2(px: f32, py: f32, cx: f32, cy: f32, ang: f32) -> (f32, f32) {
    let (co, si) = (ang.cos(), ang.sin());
    let (dx, dy) = (px - cx, py - cy);
    (cx + dx * co - dy * si, cy + dx * si + dy * co)
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b > 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

// ---------------------------------------------------------------------------
// 1. PENROSE STAIRS — a four-flight staircase winding once around a square
//    courtyard, every riser shaded on one face, elevation ticks on the
//    outer contour, one accented landing, and the impossible closure
//    drawn as a faint dashed return to the start.
// ---------------------------------------------------------------------------

pub fn penrose_stairs(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let edge = canvas::solid_a(pal.ink, 0.78);
    let step_ink = canvas::solid_a(pal.ink, 0.62);
    let faint = canvas::solid_a(pal.muted, 0.34);
    let riser_wash = canvas::solid_a(pal.ink, 0.17);
    let tread_wash = canvas::solid_a(pal.ink, 0.10);
    let ground = canvas::solid_a(pal.ink, 0.12);
    let land_wash = canvas::solid_a(pal.accent, 0.22);
    let land_line = canvas::solid_a(pal.accent, 0.88);

    // seed-derived parameters
    let n = rng.int(6, 9) as usize; // steps per flight
    let rise = rng.uniform_f32(6.0, 8.5); // riser height
    let side = rng.uniform_f32(150.0, 200.0); // flight length
    let out_off = rng.uniform_f32(34.0, 46.0); // step face depth
    let skew = rng.uniform_f32(0.12, 0.20); // elevation lean of the tower
    let land_flight = rng.below(4); // which flight carries the landing

    let (ux, uy) = (skew, -1.0); // screen direction of "up"
    let z_total = 4.0 * n as f32 * rise;
    let mut y0 = 74.0 + z_total;
    if y0 + side > 540.0 {
        y0 = 540.0 - side;
    }
    let mut x0 = 300.0 - side * 0.5 - skew * z_total * 0.5;
    x0 = cn(x0, 44.0, 556.0 - side);

    let corners = [
        (x0, y0),
        (x0 + side, y0),
        (x0 + side, y0 + side),
        (x0, y0 + side),
    ];
    let dirs = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let norms = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)];

    // courtyard ground wash + faint base square (the z = 0 footprint)
    fr(&mut pm, x0, y0, side, side, &ground);
    sr(&mut pm, x0, y0, side, side, 1.0, &faint);

    let tread = side / n as f32;
    let _land_at = if land_flight == 0 { n / 2 } else { usize::MAX };
    let mut z = 0.0f32;
    for k in 0..4usize {
        let (dx, dy) = dirs[k];
        let (nx, ny) = norms[k];
        let (cxk, cyk) = corners[k];
        // this flight's step list: (tread length, is it the landing?)
        let at = if k == land_flight { n / 2 } else { usize::MAX };
        let mut steps: Vec<(f32, bool)> = Vec::with_capacity(n);
        let mut i = 0usize;
        while i < n {
            if i == at {
                steps.push((tread * 2.0, true));
                i += 2;
            } else {
                steps.push((tread, false));
                i += 1;
            }
        }
        let last = steps.len().saturating_sub(1);
        let mut s = 0.0f32;
        for (si, &(tl, is_land)) in steps.iter().enumerate() {
            let s1 = s + tl;
            let ax = cxk + dx * s + ux * z;
            let ay = cyk + dy * s + uy * z;
            let bx = cxk + dx * s1 + ux * z;
            let by = cyk + dy * s1 + uy * z;
            let zt = z + rise;
            let tx = cxk + dx * s1 + ux * zt;
            let ty = cyk + dy * s1 + uy * zt;
            let aox = ax + nx * out_off;
            let aoy = ay + ny * out_off;
            let box_ = bx + nx * out_off;
            let boy = by + ny * out_off;
            let tox = tx + nx * out_off;
            let toy = ty + ny * out_off;
            // tread face + riser face washes (steps shaded on one face)
            fill_poly(
                &mut pm,
                &[(ax, ay), (bx, by), (box_, boy), (aox, aoy)],
                &tread_wash,
            );
            fill_poly(
                &mut pm,
                &[(bx, by), (tx, ty), (tox, toy), (box_, boy)],
                &riser_wash,
            );
            if is_land {
                fill_poly(
                    &mut pm,
                    &[(ax, ay), (bx, by), (box_, boy), (aox, aoy)],
                    &land_wash,
                );
                ln(&mut pm, ax, ay, bx, by, 2.0, &land_line);
                ln(&mut pm, aox, aoy, box_, boy, 1.6, &land_line);
            } else {
                ln(&mut pm, ax, ay, bx, by, 1.4, &step_ink);
                ln(&mut pm, aox, aoy, box_, boy, 1.2, &step_ink);
            }
            // riser edge + outer riser edge
            ln(&mut pm, bx, by, tx, ty, 1.4, &step_ink);
            ln(&mut pm, box_, boy, tox, toy, 1.2, &step_ink);
            // flight end caps join the inner and outer contours
            if si == 0 {
                ln(&mut pm, ax, ay, aox, aoy, 1.2, &edge);
            }
            if si == last {
                ln(&mut pm, tx, ty, tox, toy, 1.2, &edge);
            }
            // elevation tick on the outer contour, every other step
            if si % 2 == 0 {
                ln(&mut pm, tox, toy, tox + nx * 7.0, toy + ny * 7.0, 1.25, &step_ink);
            }
            z = zt;
            s = s1;
        }
    }

    // the impossible closure: dashed return from the summit to the start
    let ex = corners[0].0 + ux * z;
    let ey = corners[0].1 + uy * z;
    let sxp = corners[0].0;
    let syp = corners[0].1;
    dash_pl(&mut pm, &[(ex, ey), (sxp, syp)], 4, 4, 1.2, &faint);
    fc(&mut pm, ex, ey, 2.2, &step_ink);
    fc(&mut pm, sxp, syp, 2.2, &step_ink);
    pm
}

// ---------------------------------------------------------------------------
// 2. SQUARED SQUARE — a square recursively dissected into unequal
//    near-square cells; two cells washed accent; nested inner squares in
//    a few cells; corner ticks everywhere; the frame heavy.
// ---------------------------------------------------------------------------

pub fn squared_square(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let frame = canvas::solid_a(pal.ink, 0.8);
    let cell_ink = canvas::solid_a(pal.ink, 0.6);
    let inner_ink = canvas::solid_a(pal.ink, 0.45);
    let faint = canvas::solid_a(pal.muted, 0.3);
    let wash = canvas::solid_a(pal.ink, 0.08);
    let acc_fill = canvas::solid_a(pal.accent, 0.18);
    let acc_line = canvas::solid_a(pal.accent, 0.8);

    // seed-derived parameters
    let side = rng.uniform_f32(400.0, 470.0);
    let max_cell = rng.uniform_f32(side / 4.4, side / 3.1);
    let jit = rng.uniform_f32(0.06, 0.16); // split-ratio jitter
    let n_nested = rng.int(2, 4); // nested inner squares

    let x0 = 300.0 - side * 0.5;
    let y0 = 300.0 - side * 0.5;

    // soft plate tone behind the dissection
    fr(&mut pm, x0 - 18.0, y0 - 18.0, side + 36.0, side + 36.0, &faint);

    // recursive splitting into near-square cells of unequal size
    let mut cells: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut queue: Vec<(f32, f32, f32, f32)> = vec![(x0, y0, side, side)];
    while let Some((x, y, w, h)) = queue.pop() {
        let ar = w / h.max(1e-3);
        let near_sq = ar > 0.78 && ar < 1.28;
        if (near_sq && w < max_cell) || w.min(h) < 30.0 {
            cells.push((x, y, w, h));
        } else {
            let r = cn(0.5 + rng.uniform_f32(-jit, jit), 0.32, 0.68);
            if w >= h {
                let wc = w * r;
                queue.push((x, y, wc, h));
                queue.push((x + wc, y, w - wc, h));
            } else {
                let hc = h * r;
                queue.push((x, y, w, hc));
                queue.push((x, y + hc, w, h - hc));
            }
        }
    }
    if cells.is_empty() {
        sr(&mut pm, x0, y0, side, side, 1.7, &frame);
        return pm;
    }

    // faint checker wash builds plate tone without hiding the cuts
    for (i, &(x, y, w, h)) in cells.iter().enumerate() {
        if i % 3 == 0 {
            fr(&mut pm, x, y, w, h, &wash);
        }
        sr(&mut pm, x, y, w, h, 1.2, &cell_ink);
    }
    // corner ticks: a small 45-degree mark at every cell corner
    for &(x, y, _w, _h) in cells.iter() {
        let t = 5.0;
        ln(&mut pm, x + 2.0, y + 2.0 + t, x + 2.0 + t, y + 2.0, 1.1, &inner_ink);
    }
    // nested inner squares inside a few cells (the nested grid)
    let nc = cells.len();
    let mut used: Vec<usize> = Vec::new();
    let mut guard = 0;
    while used.len() < n_nested as usize && guard < 24 {
        guard += 1;
        let idx = rng.below(nc);
        if !used.contains(&idx) {
            used.push(idx);
        }
    }
    for &idx in used.iter() {
        let (x, y, w, h) = cells[idx];
        let ins = w.min(h) * 0.22;
        if ins > 6.0 {
            sr(&mut pm, x + ins, y + ins, w - 2.0 * ins, h - 2.0 * ins, 1.1, &inner_ink);
            let ins2 = ins * 1.7;
            if w.min(h) - 2.0 * ins2 > 8.0 {
                sr(&mut pm, x + ins2, y + ins2, w - 2.0 * ins2, h - 2.0 * ins2, 1.0, &faint);
            }
        }
    }
    // two cells washed accent
    let a1 = rng.below(nc);
    let a2 = rng.below(nc);
    let (x, y, w, h) = cells[a1];
    fr(&mut pm, x, y, w, h, &acc_fill);
    sr(&mut pm, x, y, w, h, 1.5, &acc_line);
    if a2 != a1 {
        let (x, y, w, h) = cells[a2];
        fr(&mut pm, x, y, w, h, &acc_fill);
        sr(&mut pm, x, y, w, h, 1.5, &acc_line);
    }
    // heavy outer frame
    sr(&mut pm, x0, y0, side, side, 1.7, &frame);
    pm
}

// ---------------------------------------------------------------------------
// 3. TRIANGLE TO SQUARE — an exact 3-piece dissection: a tall triangle cut
//    at half height, its small top triangle split by the altitude, and
//    both halves rotated down about the midpoints to complete a square
//    of the same area beside it. Cut lines dashed; one piece accent.
// ---------------------------------------------------------------------------

pub fn dissection_swap(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink_main = canvas::solid_a(pal.ink, 0.72);
    let piece_ink = canvas::solid_a(pal.ink, 0.62);
    let faint = canvas::solid_a(pal.muted, 0.36);
    let wash = canvas::solid_a(pal.ink, 0.09);
    let acc_fill = canvas::solid_a(pal.accent, 0.16);
    let acc_line = canvas::solid_a(pal.accent, 0.82);

    // seed-derived parameters
    let s = rng.uniform_f32(150.0, 172.0); // base = square side
    let u_frac = rng.uniform_f32(0.32, 0.68); // apex offset fraction
    let base_y = rng.uniform_f32(492.0, 508.0); // shared baseline
    let arc_r = rng.uniform_f32(26.0, 40.0); // rotation-hint radius

    let u = s * u_frac;
    let lx = 92.0;
    let ax = lx + u;
    let apex_y = base_y - 2.0 * s;
    let m1x = lx + u * 0.5;
    let m2x = lx + (u + s) * 0.5;
    let mid_y = base_y - s;

    // baseline rule (the shared datum — no full-plate wash; the figures
    // alone must claim their region)
    ln(&mut pm, 60.0, base_y, 540.0, base_y, 1.1, &faint);

    // ---- left figure: the triangle with its dashed cuts ----
    let tri = [(lx, base_y), (lx + s, base_y), (ax, apex_y)];
    fill_poly(
        &mut pm,
        &[(lx, base_y), (m1x, mid_y), (m2x, mid_y), (lx + s, base_y)],
        &wash,
    );
    pl(&mut pm, &tri, 1.6, &ink_main);
    dash_pl(&mut pm, &[(m1x, mid_y), (m2x, mid_y)], 4, 4, 1.2, &piece_ink);
    dash_pl(&mut pm, &[(ax, apex_y), (ax, mid_y)], 4, 4, 1.2, &piece_ink);
    fc(&mut pm, m1x, mid_y, 2.0, &piece_ink);
    fc(&mut pm, m2x, mid_y, 2.0, &piece_ink);
    fc(&mut pm, ax, mid_y, 2.0, &piece_ink);

    // ---- right figure: the same pieces closed into a square ----
    let qx = 322.0 + (200.0 - s) * 0.5;
    let q0 = (qx, base_y);
    let q1 = (qx + s, base_y);
    let q2 = (qx + s, base_y - s);
    let q3 = (qx, base_y - s);
    let t1x = qx + u * 0.5;
    let t2x = qx + (u + s) * 0.5;
    let trap = [q0, (t1x, base_y - s), (t2x, base_y - s), q1];
    fill_poly(&mut pm, &trap, &wash);
    pl(&mut pm, &trap, 1.4, &piece_ink);
    let left_piece = [q0, (t1x, base_y - s), q3];
    pl(&mut pm, &left_piece, 1.4, &piece_ink);
    let right_piece = [q1, (t2x, base_y - s), q2];
    fill_poly(&mut pm, &right_piece, &acc_fill);
    pl(&mut pm, &right_piece, 1.5, &acc_line);
    let sq = [q0, q1, q2, q3];
    pl(&mut pm, &sq, 1.7, &ink_main);
    fc(&mut pm, t1x, base_y - s, 2.0, &piece_ink);
    fc(&mut pm, t2x, base_y - s, 2.0, &piece_ink);

    // rotation hint: a faint dashed arc about the right pivot
    let hint = arcpts(m2x, mid_y, arc_r, -0.5, 1.1, 18);
    dash_pl(&mut pm, &hint, 2, 3, 1.0, &faint);
    fc(&mut pm, m2x, mid_y, 2.4, &piece_ink);

    // ---- construction dressing: the proof's working marks ----
    // ruler ticks along the shared baseline
    let mut bx: f32 = 60.0;
    while bx <= 540.0 {
        let th: f32 = if ((bx - 60.0) / 60.0).fract().abs() < 1e-3 { 7.0 } else { 4.0 };
        ln(&mut pm, bx, base_y, bx, base_y + th, 1.0, &faint);
        bx += 20.0;
    }
    // hatching inside the left figure's wash (the lower trapezoid)
    let hatch = canvas::solid_a(pal.muted, 0.5);
    let hx0 = m1x + 3.0;
    let hx1 = m2x - 3.0;
    let hy0 = mid_y + 7.0;
    let hy1 = base_y - 7.0;
    let nh = 9;
    for i in 0..nh {
        let t = i as f32 / (nh - 1) as f32;
        let y = lerp(hy0, hy1, t);
        let w = (hx1 - hx0) * (0.25 + 0.75 * t);
        ln(&mut pm, m1x + 3.0, y, m1x + 3.0 + w, y, 0.9, &hatch);
    }
    // hatching inside the right figure's trapezoid wash
    let (tx0, tx1) = (t1x + 3.0, t2x - 3.0);
    for i in 0..nh {
        let t = i as f32 / (nh - 1) as f32;
        let y = base_y - 7.0 - t * (s - 14.0);
        let w = (tx1 - tx0) * (0.25 + 0.75 * (1.0 - t));
        ln(&mut pm, tx0, y, tx0 + w, y, 0.9, &hatch);
    }
    // a second, heavier rotation arc WITH an arrowhead: the piece's path
    let hint2 = arcpts(m2x, mid_y, arc_r + 14.0, -0.35, 0.95, 16);
    dash_pl(&mut pm, &hint2, 3, 3, 1.2, &piece_ink);
    if let Some(&(ex, ey)) = hint2.last() {
        // tangent at the arc end = radial direction rotated 90 degrees
        let rx = ex - m2x;
        let ry = ey - mid_y;
        let rl = (rx * rx + ry * ry).sqrt().max(1e-6);
        let ta = (ry / rl).atan2(rx / rl) + PI_F * 0.5;
        ln(
            &mut pm,
            ex - 7.0 * (ta - 0.38).cos(),
            ey - 7.0 * (ta - 0.38).sin(),
            ex,
            ey,
            1.3,
            &piece_ink,
        );
        ln(
            &mut pm,
            ex - 7.0 * (ta + 0.38).cos(),
            ey - 7.0 * (ta + 0.38).sin(),
            ex,
            ey,
            1.3,
            &piece_ink,
        );
    }
    // small vertex registration arcs on the triangle's base corners
    let va = arcpts(lx, base_y, 13.0, 0.0, 0.75, 8);
    dash_pl(&mut pm, &va, 2, 2, 0.9, &hatch);
    let vb = arcpts(lx + s, base_y, 13.0, (PI_F - 0.75) as f64, PI_F as f64, 8);
    dash_pl(&mut pm, &vb, 2, 2, 0.9, &hatch);
    // angle dots at every construction vertex
    for &(vx, vy) in &[(m1x, mid_y), (m2x, mid_y), (ax, apex_y), (t1x, base_y - s), (t2x, base_y - s)] {
        fc(&mut pm, vx, vy - 7.0, 1.2, &hatch);
    }
    pm
}

// ---------------------------------------------------------------------------
// 4. TANGRAM — the seven classic pieces posed twice: a runner and a swan,
//    drawn as piece outlines with light washes; the joints where pieces
//    share edges are marked by dotted construction connectors and dots.
// ---------------------------------------------------------------------------

const TG_BIG: [(f32, f32); 3] = [(0.0, 0.0), (120.0, 0.0), (0.0, 120.0)];
const TG_MED: [(f32, f32); 3] = [(0.0, 0.0), (85.0, 0.0), (0.0, 85.0)];
const TG_SML: [(f32, f32); 3] = [(0.0, 0.0), (60.0, 0.0), (0.0, 60.0)];
const TG_SQR: [(f32, f32); 4] = [(0.0, 0.0), (60.0, 0.0), (60.0, 60.0), (0.0, 60.0)];
const TG_PAR: [(f32, f32); 4] =
    [(0.0, 0.0), (85.0, 0.0), (127.4, 42.4), (42.4, 42.4)];

fn tg_centroid(pts: &[(f32, f32)]) -> (f32, f32) {
    let n = pts.len().max(1) as f32;
    let (mut sx, mut sy) = (0.0f32, 0.0f32);
    for &(x, y) in pts {
        sx += x;
        sy += y;
    }
    (sx / n, sy / n)
}

/// place a piece: scale about its centroid, rotate, then translate
fn tg_place(
    pts: &[(f32, f32)],
    cx: f32,
    cy: f32,
    rot: f32,
    k: f32,
    ox: f32,
    oy: f32,
) -> Vec<(f32, f32)> {
    let (gx, gy) = tg_centroid(pts);
    let (px, py) = (ox + k * cx, oy + k * cy);
    let (co, si) = (rot.cos(), rot.sin());
    pts.iter()
        .map(|&(x, y)| {
            let dx = (x - gx) * k;
            let dy = (y - gy) * k;
            (px + dx * co - dy * si, py + dx * si + dy * co)
        })
        .collect()
}

pub fn tangram_figures(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let piece_ink = canvas::solid_a(pal.ink, 0.62);
    let joint = canvas::solid_a(pal.muted, 0.42);
    let baseline = canvas::solid_a(pal.muted, 0.4);
    let acc_fill = canvas::solid_a(pal.accent, 0.16);
    let acc_line = canvas::solid_a(pal.accent, 0.82);

    // seed-derived parameters (small jitters keep the poses intact)
    let leg_tilt = rng.uniform_f32(-0.026, 0.026);
    let head_tilt = rng.uniform_f32(-0.07, 0.07);
    let wash_a = rng.uniform_f32(0.08, 0.12);
    let joint_dot = rng.uniform_f32(1.4, 2.0);
    let wash = canvas::solid_a(pal.ink, wash_a);
    let field = canvas::solid_a(pal.ink, 0.05);

    // piece catalogue: 0 big tri, 1 medium tri, 2 small tri, 3 square, 4 para
    let shapes: [&[(f32, f32)]; 5] = [&TG_BIG, &TG_MED, &TG_SML, &TG_SQR, &TG_PAR];

    // runner pose (hand-tuned, gap-verified), then scaled/translated
    let runner: [(u8, f32, f32, f32); 7] = [
        (2, 248.0, 268.0, 0.7854 + head_tilt), // head
        (1, 196.0, 330.0, 0.3491),             // torso
        (2, 272.0, 362.0, 1.0472),             // front arm
        (4, 98.0, 332.0, -0.5236),             // back arm
        (3, 185.0, 398.0, 0.4363),             // hip
        (0, 150.0, 478.0, 3.9270 + leg_tilt),  // back leg
        (0, 268.0, 478.0, 4.1015 + leg_tilt),  // front leg
    ];
    // swan pose
    let swan: [(u8, f32, f32, f32); 7] = [
        (0, 445.0, 435.0, 0.7854),               // body
        (1, 352.0, 400.0, 3.4907),               // tail
        (3, 445.0, 335.0, 0.7854),               // wing
        (4, 505.0, 330.0, 1.3090),               // neck
        (2, 522.0, 236.0, -0.3491 + head_tilt),  // head
        (2, 340.0, 448.0, 2.7925),               // tail feather
        (0, 470.0, 495.0, 3.9270),               // wave under the body
    ];

    // soft fields + baselines
    fr(&mut pm, 64.0, 132.0, 246.0, 300.0, &field);
    fr(&mut pm, 332.0, 150.0, 232.0, 322.0, &field);
    ln(&mut pm, 60.0, 445.0, 330.0, 445.0, 1.1, &baseline);
    ln(&mut pm, 330.0, 470.0, 556.0, 470.0, 1.1, &baseline);

    // runner
    let mut rcent: Vec<(f32, f32)> = Vec::with_capacity(7);
    for &(sh, cx, cy, rot) in runner.iter() {
        let pts = tg_place(shapes[sh as usize], cx, cy, rot, 0.82, 20.0, -52.0);
        fill_poly(&mut pm, &pts, &wash);
        pl(&mut pm, &pts, 1.3, &piece_ink);
        rcent.push((20.0 + 0.82 * cx, -52.0 + 0.82 * cy));
    }
    // swan (head piece carries the single accent)
    let mut scent: Vec<(f32, f32)> = Vec::with_capacity(7);
    for (i, &(sh, cx, cy, rot)) in swan.iter().enumerate() {
        let pts = tg_place(shapes[sh as usize], cx, cy, rot, 0.85, 78.0, -30.0);
        if i == 4 {
            fill_poly(&mut pm, &pts, &acc_fill);
            pl(&mut pm, &pts, 1.4, &acc_line);
        } else {
            fill_poly(&mut pm, &pts, &wash);
            pl(&mut pm, &pts, 1.3, &piece_ink);
        }
        scent.push((78.0 + 0.85 * cx, -30.0 + 0.85 * cy));
    }

    // dotted connectors where pieces share edges (construction joints)
    for &(a, b) in [(0usize, 1usize), (1, 4), (4, 5), (4, 6), (1, 2)].iter() {
        dash_pl(&mut pm, &[rcent[a], rcent[b]], 2, 3, 1.0, &joint);
        fc(&mut pm, rcent[a].0, rcent[a].1, joint_dot, &joint);
        fc(&mut pm, rcent[b].0, rcent[b].1, joint_dot, &joint);
    }
    for &(a, b) in [(0usize, 2usize), (0, 3), (3, 4), (0, 1)].iter() {
        dash_pl(&mut pm, &[scent[a], scent[b]], 2, 3, 1.0, &joint);
        fc(&mut pm, scent[a].0, scent[a].1, joint_dot, &joint);
        fc(&mut pm, scent[b].0, scent[b].1, joint_dot, &joint);
    }
    pm
}

// ---------------------------------------------------------------------------
// 5. POLYIAMOND SPIRAL — equilateral triangles marching along a spiral of
//    straight lattice segments; the segment lengths spell a seeded word;
//    every turn point is dotted; one word segment carries the accent.
// ---------------------------------------------------------------------------

pub fn polyiamond_spiral(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let edge = canvas::solid_a(pal.ink, 0.62);
    let faint = canvas::solid_a(pal.muted, 0.32);
    let wash = canvas::solid_a(pal.ink, 0.11);
    let acc_fill = canvas::solid_a(pal.accent, 0.18);
    let acc_line = canvas::solid_a(pal.accent, 0.8);

    // seed-derived parameters
    let wl = rng.int(6, 10) as usize; // word length
    let mut word: Vec<usize> = Vec::with_capacity(wl);
    for _ in 0..wl {
        let v = rng.int(3, 7);
        word.push(v as usize);
    }
    let cell = rng.uniform_f32(17.0, 25.0); // triangle edge
    let turn = if rng.bernoulli(0.5) { 1i32 } else { -1i32 };
    let acc_seg = rng.below(wl);

    // soft diamond field wash behind the march
    let field = canvas::solid_a(pal.ink, 0.07);
    fill_poly(
        &mut pm,
        &[(300.0, 80.0), (520.0, 300.0), (300.0, 520.0), (80.0, 300.0)],
        &field,
    );

    // walk the lattice: word lengths, 60-degree turns, bounds steering
    let (mut x, mut y) = (300.0f32, 300.0f32);
    let mut dir = rng.int(0, 6) as i32;
    let mut tris: Vec<((f32, f32), f32)> = Vec::new(); // center, orientation
    let mut turns: Vec<(f32, f32)> = Vec::new();
    let mut j = 0usize;
    for (si, &steps) in word.iter().enumerate() {
        let is_acc = si == acc_seg;
        for _ in 0..steps {
            let ang = dir as f32 * PI_F / 3.0;
            x += cell * ang.cos();
            y += cell * ang.sin();
            let flip = if j % 2 == 0 { 0.0 } else { PI_F / 3.0 };
            tris.push(((x, y), ang + flip + (is_acc as i32 as f32) * 0.0));
            j += 1;
        }
        turns.push((x, y));
        // turn 60 degrees, steering back inside the plate when needed
        let cand_a = (dir + turn + 6) % 6;
        let cand_b = (dir - turn + 6) % 6;
        let ax = x + cell * (cand_a as f32 * PI_F / 3.0).cos();
        let ay = y + cell * (cand_a as f32 * PI_F / 3.0).sin();
        let _bx = x + cell * (cand_b as f32 * PI_F / 3.0).cos();
        let _by = y + cell * (cand_b as f32 * PI_F / 3.0).sin();
        let in_a = ax > 95.0 && ax < 505.0 && ay > 95.0 && ay < 505.0;
        dir = if in_a { cand_a } else { cand_b };
    }

    // draw the marching triangles
    let rr = cell / 3.0f32.sqrt();
    for (t_idx, &(c, orient)) in tris.iter().enumerate() {
        let is_acc = t_idx / 4usize == acc_seg; // approx: regroup below
        let _ = is_acc;
        let mut v: Vec<(f32, f32)> = Vec::with_capacity(3);
        for m in 0..3usize {
            let a = orient + m as f32 * (TAU_F / 6.0) + PI_F / 6.0;
            v.push((c.0 + rr * a.cos(), c.1 + rr * a.sin()));
        }
        if t_idx % 2 == 0 {
            fill_poly(&mut pm, &v, &wash);
        }
        pl(&mut pm, &v, 1.25, &edge);
    }
    // accent segment: refill its triangles — recover segment membership by
    // replaying the word
    let mut idx = 0usize;
    let mut acc_polys: Vec<Vec<(f32, f32)>> = Vec::new();
    for (si, &steps) in word.iter().enumerate() {
        for _ in 0..steps {
            if si == acc_seg && idx < tris.len() {
                let (c, orient) = tris[idx];
                let mut v: Vec<(f32, f32)> = Vec::with_capacity(3);
                for m in 0..3usize {
                    let a = orient + m as f32 * (TAU_F / 6.0) + PI_F / 6.0;
                    v.push((c.0 + rr * a.cos(), c.1 + rr * a.sin()));
                }
                acc_polys.push(v);
            }
            idx += 1;
        }
    }
    for v in acc_polys.iter() {
        fill_poly(&mut pm, v, &acc_fill);
        pl(&mut pm, v, 1.4, &acc_line);
    }
    // turn points dotted
    for &(tx, ty) in turns.iter() {
        fc(&mut pm, tx, ty, 2.4, &edge);
        sc(&mut pm, tx, ty, 5.5, 1.0, &faint);
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. PENTOMINO PACK — the twelve pentominoes packed imperfectly into a
//    6x10 frame by a seeded greedy attempt (one piece held back, gaps
//    left open); piece corners ticked; one gap cell washed accent.
// ---------------------------------------------------------------------------

const PENTO: [[(i32, i32); 5]; 12] = [
    [(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)], // F
    [(0, 0), (0, 1), (0, 2), (0, 3), (0, 4)], // I
    [(0, 0), (0, 1), (0, 2), (0, 3), (1, 0)], // L
    [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)], // P
    [(1, 0), (2, 0), (0, 1), (1, 1), (0, 2)], // N
    [(0, 0), (1, 0), (2, 0), (1, 1), (1, 2)], // T
    [(0, 0), (2, 0), (0, 1), (1, 1), (2, 1)], // U
    [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)], // V
    [(0, 0), (0, 1), (1, 1), (1, 2), (2, 2)], // W
    [(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)], // X
    [(1, 0), (1, 1), (1, 2), (1, 3), (0, 1)], // Y
    [(0, 0), (1, 0), (1, 1), (1, 2), (2, 2)], // Z
];

fn pento_variant(base: &[(i32, i32); 5], rot: i32, flip: bool) -> [(i32, i32); 5] {
    let mut v = [(0i32, 0i32); 5];
    for (i, &(x, y)) in base.iter().enumerate() {
        let (mut x2, mut y2) = (x, y);
        if flip {
            x2 = -x;
        }
        for _ in 0..(rot & 3) {
            let t = x2;
            x2 = -y2;
            y2 = t;
        }
        v[i] = (x2, y2);
    }
    let mnx = v.iter().map(|p| p.0).min().unwrap_or(0);
    let mny = v.iter().map(|p| p.1).min().unwrap_or(0);
    for p in v.iter_mut() {
        p.0 -= mnx;
        p.1 -= mny;
    }
    v.sort();
    v
}

pub fn pentomino_pack(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let frame = canvas::solid_a(pal.ink, 0.78);
    let piece_ink = canvas::solid_a(pal.ink, 0.62);
    let tick_ink = canvas::solid_a(pal.ink, 0.5);
    let grid_faint = canvas::solid_a(pal.muted, 0.24);
    let wash1 = canvas::solid_a(pal.ink, 0.10);
    let wash2 = canvas::solid_a(pal.ink, 0.06);
    let acc_fill = canvas::solid_a(pal.accent, 0.20);
    let acc_line = canvas::solid_a(pal.accent, 0.8);

    // seed-derived parameters
    let skip = rng.below(12); // the piece held back: the attempt stays open
    let tick_len = rng.uniform_f32(5.0, 7.0);

    let (gw, gh) = (10i32, 6i32);
    let cell = 46.0f32;
    let (ox, oy) = (70.0f32, 162.0f32);
    let fw = gw as f32 * cell;
    let fh = gh as f32 * cell;

    // plate tone + frame + faint cell grid
    fr(&mut pm, 56.0, 148.0, 488.0, 304.0, &canvas::solid_a(pal.ink, 0.045));
    for i in 1..gw {
        let x = ox + i as f32 * cell;
        ln(&mut pm, x, oy, x, oy + fh, 0.8, &grid_faint);
    }
    for j in 1..gh {
        let y = oy + j as f32 * cell;
        ln(&mut pm, ox, y, ox + fw, y, 0.8, &grid_faint);
    }

    // greedy packing: seeded piece order, orientation and position
    let mut grid = [[-1i32; 10]; 6];
    let mut order: Vec<usize> = (0..12usize).filter(|&i| i != skip).collect();
    for i in (1..order.len()).rev() {
        let j = rng.below(i + 1);
        order.swap(i, j);
    }
    let mut placed: Vec<(usize, [(i32, i32); 5], i32, i32)> = Vec::new();
    for &si in order.iter() {
        let mut orients: Vec<[(i32, i32); 5]> = Vec::new();
        for rot in 0..4 {
            for &fl in [false, true].iter() {
                let v = pento_variant(&PENTO[si], rot, fl);
                if !orients.contains(&v) {
                    orients.push(v);
                }
            }
        }
        for i in (1..orients.len()).rev() {
            let j = rng.below(i + 1);
            orients.swap(i, j);
        }
        let mut pos: Vec<(i32, i32)> = Vec::with_capacity(60);
        for py in 0..gh {
            for px in 0..gw {
                pos.push((px, py));
            }
        }
        for i in (1..pos.len()).rev() {
            let j = rng.below(i + 1);
            pos.swap(i, j);
        }
        'outer: for &(px, py) in pos.iter() {
            for &orr in orients.iter() {
                let mut ok = true;
                for &(cx, cy) in orr.iter() {
                    let x = px + cx;
                    let y = py + cy;
                    if x < 0 || x >= gw || y < 0 || y >= gh || grid[y as usize][x as usize] >= 0 {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    for &(cx, cy) in orr.iter() {
                        grid[(py + cy) as usize][(px + cx) as usize] = si as i32;
                    }
                    placed.push((si, orr, px, py));
                    break 'outer;
                }
            }
        }
    }

    // draw the packed pieces
    for (pi, &(si, orr, px, py)) in placed.iter().enumerate() {
        let has = |x: i32, y: i32| -> bool {
            if x < 0 || x >= gw || y < 0 || y >= gh {
                return false;
            }
            grid[y as usize][x as usize] == si as i32
        };
        for &(cx, cy) in orr.iter() {
            let x0 = ox + (px + cx) as f32 * cell;
            let y0 = oy + (py + cy) as f32 * cell;
            fr(&mut pm, x0, y0, cell, cell, if pi % 2 == 0 { &wash1 } else { &wash2 });
        }
        for &(cx, cy) in orr.iter() {
            let x = px + cx;
            let y = py + cy;
            let x0 = ox + x as f32 * cell;
            let y0 = oy + y as f32 * cell;
            if !has(x - 1, y) {
                ln(&mut pm, x0, y0, x0, y0 + cell, 1.35, &piece_ink);
            }
            if !has(x + 1, y) {
                ln(&mut pm, x0 + cell, y0, x0 + cell, y0 + cell, 1.35, &piece_ink);
            }
            if !has(x, y - 1) {
                ln(&mut pm, x0, y0, x0 + cell, y0, 1.35, &piece_ink);
            }
            if !has(x, y + 1) {
                ln(&mut pm, x0, y0 + cell, x0 + cell, y0 + cell, 1.35, &piece_ink);
            }
        }
        // corner ticks at the piece's convex corners
        let t = tick_len;
        for &(cx, cy) in orr.iter() {
            let x = px + cx;
            let y = py + cy;
            let x0 = ox + x as f32 * cell;
            let y0 = oy + y as f32 * cell;
            if !has(x - 1, y) && !has(x, y - 1) {
                ln(&mut pm, x0 + 1.5, y0 + 1.5 + t, x0 + 1.5 + t, y0 + 1.5, 1.15, &tick_ink);
            }
            if !has(x + 1, y) && !has(x, y - 1) {
                ln(&mut pm, x0 + cell - 1.5, y0 + 1.5 + t, x0 + cell - 1.5 - t, y0 + 1.5, 1.15, &tick_ink);
            }
            if !has(x - 1, y) && !has(x, y + 1) {
                ln(&mut pm, x0 + 1.5, y0 + cell - 1.5 - t, x0 + 1.5 + t, y0 + cell - 1.5, 1.15, &tick_ink);
            }
            if !has(x + 1, y) && !has(x, y + 1) {
                ln(&mut pm, x0 + cell - 1.5, y0 + cell - 1.5 - t, x0 + cell - 1.5 - t, y0 + cell - 1.5, 1.15, &tick_ink);
            }
        }
    }

    // one open gap cell washed accent
    let mut gaps: Vec<(i32, i32)> = Vec::new();
    for y in 0..gh {
        for x in 0..gw {
            if grid[y as usize][x as usize] < 0 {
                gaps.push((x, y));
            }
        }
    }
    if !gaps.is_empty() {
        let gi = rng.below(gaps.len());
        let (gx, gy) = gaps[gi];
        let x0 = ox + gx as f32 * cell;
        let y0 = oy + gy as f32 * cell;
        fr(&mut pm, x0, y0, cell, cell, &acc_fill);
        sr(&mut pm, x0, y0, cell, cell, 1.5, &acc_line);
    }
    // frame drawn last, heavy
    sr(&mut pm, ox, oy, fw, fh, 1.8, &frame);
    pm
}

// ---------------------------------------------------------------------------
// 7. PINWHEEL TILES — one 2:1 right triangle subdividing recursively by the
//    altitude to its hypotenuse (each split yields two similar triangles
//    at a new angle, the pinwheel's rotation); hypotenuses heavier; the
//    spiral eye carries the accent.
// ---------------------------------------------------------------------------

pub fn pinwheel_subdivision(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let hyp_ink = canvas::solid_a(pal.ink, 0.7);
    let leg_ink = canvas::solid_a(pal.ink, 0.5);
    let leaf_wash = canvas::solid_a(pal.ink, 0.10);
    let leaf_wash2 = canvas::solid_a(pal.ink, 0.06);
    let faint = canvas::solid_a(pal.muted, 0.3);
    let acc_fill = canvas::solid_a(pal.accent, 0.2);
    let acc_line = canvas::solid_a(pal.accent, 0.8);

    // seed-derived parameters
    let leg_long = rng.uniform_f32(400.0, 460.0); // long leg of the 2:1 triangle
    let rot0 = rng.uniform_f32(-0.35, 0.35); // starting orientation
    let cutoff = rng.uniform_f32(13.0, 17.0); // smallest tile hypotenuse
    let parity = rng.int(0, 2); // leaf wash phasing

    // initial triangle, rotated, centered, clamped into the plate
    let (mut pa, mut pb, mut pc) = (
        rot2(0.0, 0.0, 0.0, 0.0, rot0),
        rot2(leg_long, 0.0, 0.0, 0.0, rot0),
        rot2(0.0, -leg_long * 0.5, 0.0, 0.0, rot0),
    );
    let (gx, gy) = (
        (pa.0 + pb.0 + pc.0) / 3.0,
        (pa.1 + pb.1 + pc.1) / 3.0,
    );
    let (mut sx, mut sy) = (300.0 - gx, 300.0 - gy);
    pa = (pa.0 + sx, pa.1 + sy);
    pb = (pb.0 + sx, pb.1 + sy);
    pc = (pc.0 + sx, pc.1 + sy);
    let (mnx, mxx) = (pa.0.min(pb.0).min(pc.0), pa.0.max(pb.0).max(pc.0));
    let (mny, mxy) = (pa.1.min(pb.1).min(pc.1), pa.1.max(pb.1).max(pc.1));
    let fit = (508.0 / (mxx - mnx).max(1.0)).min(508.0 / (mxy - mny).max(1.0)).min(1.0);
    if fit < 1.0 {
        let (cxm, cym) = ((mnx + mxx) * 0.5, (mny + mxy) * 0.5);
        let shr = |p: (f32, f32)| (cxm + (p.0 - cxm) * fit, cym + (p.1 - cym) * fit);
        pa = shr(pa);
        pb = shr(pb);
        pc = shr(pc);
        let (gx2, gy2) = ((pa.0 + pb.0 + pc.0) / 3.0, (pa.1 + pb.1 + pc.1) / 3.0);
        sx = 300.0 - gx2;
        sy = 300.0 - gy2;
        pa = (pa.0 + sx, pa.1 + sy);
        pb = (pb.0 + sx, pb.1 + sy);
        pc = (pc.0 + sx, pc.1 + sy);
    }

    // soft wash of the whole triangle + faint circumscribed circle
    fill_poly(&mut pm, &[pa, pb, pc], &canvas::solid_a(pal.ink, 0.06));
    let (ccx, ccy) = ((pb.0 + pc.0) * 0.5, (pb.1 + pc.1) * 0.5);
    let cr = ((pb.0 - pc.0).powi(2) + (pb.1 - pc.1).powi(2)).sqrt() * 0.5;
    sc(&mut pm, ccx, ccy, cr, 1.0, &faint);
    fc(&mut pm, pa.0, pa.1, 1.8, &faint);
    fc(&mut pm, pb.0, pb.1, 1.8, &faint);
    fc(&mut pm, pc.0, pc.1, 1.8, &faint);

    // recursive subdivision by hypotenuse altitude
    let mut eye: Option<((f32, f32), (f32, f32), (f32, f32), f32)> = None;
    let mut stack: Vec<((f32, f32), (f32, f32), (f32, f32), u32)> = vec![(pa, pb, pc, 0)];
    while let Some((ra, rb, rc, depth)) = stack.pop() {
        let (hx, hy) = (rb.0 - rc.0, rb.1 - rc.1);
        let hl = (hx * hx + hy * hy).sqrt();
        ln(&mut pm, ra.0, ra.1, rb.0, rb.1, 1.25, &leg_ink);
        ln(&mut pm, ra.0, ra.1, rc.0, rc.1, 1.25, &leg_ink);
        ln(&mut pm, rb.0, rb.1, rc.0, rc.1, 1.7, &hyp_ink);
        if hl < cutoff {
            fill_poly(
                &mut pm,
                &[ra, rb, rc],
                if (depth + parity as u32) % 2 == 0 { &leaf_wash } else { &leaf_wash2 },
            );
            match eye {
                Some((_, _, _, el)) if el <= hl => {}
                _ => eye = Some((ra, rb, rc, hl)),
            }
            continue;
        }
        let t = ((ra.0 - rb.0) * hx + (ra.1 - rb.1) * hy) / (hl * hl);
        let f = (rb.0 + t * hx, rb.1 + t * hy);
        stack.push((f, ra, rb, depth + 1));
        stack.push((f, ra, rc, depth + 1));
    }
    if let Some((ta, tb, tc, _)) = eye {
        fill_poly(&mut pm, &[ta, tb, tc], &acc_fill);
        pl(&mut pm, &[ta, tb, tc], 1.5, &acc_line);
    }
    pm
}

// ---------------------------------------------------------------------------
// 8. FORD CIRCLES — circles tangent to a number line and to each other at
//    reduced fractions of a seeded window (Stern-Brocot order up to a
//    seeded denominator); radii shrink with the square of the denominator;
//    one mid-sized circle carries the accent.
// ---------------------------------------------------------------------------

pub fn ford_circles(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let line_ink = canvas::solid_a(pal.ink, 0.75);
    let circ = canvas::solid_a(pal.ink, 0.6);
    let circ_thin = canvas::solid_a(pal.ink, 0.5);
    let wash = canvas::solid_a(pal.ink, 0.08);
    let acc_fill = canvas::solid_a(pal.accent, 0.14);
    let acc_line = canvas::solid_a(pal.accent, 0.8);

    // seed-derived parameters
    let lo = rng.uniform_f32(0.08, 0.30);
    let hi = rng.uniform_f32(0.62, 0.92);
    let qmax = rng.int(9, 13);
    let yline = rng.uniform_f32(318.0, 352.0);

    let span = hi - lo;
    let unit = (460.0 / span).min(940.0); // px per unit fraction
    let x0 = 300.0 - unit * span * 0.5; // window centered
    let x1 = x0 + unit * span;

    // collect the reduced fractions in the window (Stern-Brocot order)
    let mut fracs: Vec<(i64, i64)> = Vec::new();
    for q in 2..=qmax {
        for p in 0..=q {
            if gcd(p, q) == 1 {
                let v = p as f64 / q as f64;
                if v > lo as f64 && v < hi as f64 {
                    fracs.push((p, q));
                }
            }
        }
    }
    // band wash behind the circle field
    let band_h = unit / 4.0 + 40.0; // 2 * r_max + margin
    fr(&mut pm, 56.0, yline - band_h, 488.0, band_h + 44.0, &canvas::solid_a(pal.ink, 0.05));

    // the number line spans the whole plate
    ln(&mut pm, 60.0, yline, 540.0, yline, 1.5, &line_ink);

    if fracs.is_empty() {
        return pm;
    }
    // accent choice: a mid denominator circle
    let mut cands: Vec<usize> = Vec::new();
    for (i, &(_, q)) in fracs.iter().enumerate() {
        if q >= 4 && q <= 7 {
            cands.push(i);
        }
    }
    let acc_idx = if cands.is_empty() { 0 } else { cands[rng.below(cands.len())] };

    for (i, &(p, q)) in fracs.iter().enumerate() {
        let fx = x0 + (p as f32 / q as f32 - lo) * unit;
        let r = unit / (2.0 * (q * q) as f32);
        let cy = yline - r;
        if i == acc_idx && r > 6.0 {
            fc(&mut pm, fx, cy, r, &acc_fill);
            sc(&mut pm, fx, cy, r, 1.6, &acc_line);
        } else if r >= 5.0 {
            fc(&mut pm, fx, cy, r, &wash);
            if r > 14.0 {
                sc(&mut pm, fx, cy, r, 1.35, &circ);
            } else {
                sc(&mut pm, fx, cy, r, 1.2, &circ_thin);
            }
        } else {
            fc(&mut pm, fx, cy, 1.8, &circ);
        }
        // tangent tick + dot on the line
        let th = 12.0 / (q as f32).sqrt();
        ln(&mut pm, fx, yline, fx, yline - th, 1.2, &line_ink);
        fc(&mut pm, fx, yline, 1.9, &circ);
    }
    let _ = x1;
    pm
}

pub const DEFS: &[EngineDef] = &[
    EngineDef { name: "penrose_stairs",
        label: "PENROSE STAIRS - ENDLESS ASCENT",
        families: &["sepia", "rye"],
        draw: penrose_stairs },
    EngineDef { name: "squared_square",
        label: "SQUARED SQUARE - PERFECT DISSECTION",
        families: &["sepia", "destijl", "bone"],
        draw: squared_square },
    EngineDef { name: "dissection_swap",
        label: "TRIANGLE TO SQUARE - DISSECTION",
        families: &["bone", "sepia"],
        draw: dissection_swap },
    EngineDef { name: "tangram_figures",
        label: "TANGRAM - TWO FIGURES SHARING PIECES",
        families: &["rye", "sepia", "bone"],
        draw: tangram_figures },
    EngineDef { name: "polyiamond_spiral",
        label: "POLYIAMOND SPIRAL - 60 DEGREE MARCH",
        families: &["glacier", "forest"],
        draw: polyiamond_spiral },
    EngineDef { name: "pentomino_pack",
        label: "PENTOMINO PACK - 6 BY 10 ATTEMPT",
        families: &["sepia", "bone"],
        draw: pentomino_pack },
    EngineDef { name: "pinwheel_subdivision",
        label: "PINWHEEL TILES - CONWAY SUBDIVISION",
        families: &["sepia", "rye"],
        draw: pinwheel_subdivision },
    EngineDef { name: "ford_circles",
        label: "FORD CIRCLES - FRACTION TANGENCIES",
        families: &["bone", "sepia", "indigo"],
        draw: ford_circles },
];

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
                if v.ok { pass += 1; }
            }
            assert!(pass >= 2,
                "{} failed the taste gate on {} of 3 seeds", def.name, 3 - pass);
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
        assert_eq!(DEFS.len(), 8, "slice must contribute exactly 8 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
