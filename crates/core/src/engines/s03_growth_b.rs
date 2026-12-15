//! SCHOOL S03 — GROWTH slice B: fifteen design species.
//!
//! Design language: the plate as a field guide to living form. Where the
//! geometry school rules, growth records — a neuron's arbor with spine
//! ticks, crustose lichen rims, a meandering trace fossil, blooming salt
//! blades, a banyan held on aerial roots, radiating palm fronds, a
//! bryophyte mound of curved strokes, a spiny pollen grain, a gill-radial
//! spore print, a fairy ring of basidiocarps, tide-pool foam in rock
//! crevices, a phyllotactic agave rosette, catalogued bud husks, a
//! dandelion clock, a horizontal table-coral fan. Every species commits
//! to one botanical gesture — one mark geometry, one way of organising
//! the plate — and the seed varies counts, sizes, angles, spacings and
//! the single accent inside that gesture. Ink is line-first with quiet
//! translucent washes; compositions fill the plate; no letters, no
//! glyphs; no unsafe, no panics.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

const TAU: f32 = std::f32::consts::TAU;

type Pt = (f32, f32);

// ---------------------------------------------------------------- helpers ---
// All helpers work in LOGICAL 600x600 coordinates and apply s2() to both
// geometry and stroke width, so species code reads in plate units.

#[inline]
fn pol(cx: f32, cy: f32, r: f32, a: f32) -> Pt {
    (cx + r * a.cos(), cy + r * a.sin())
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn ln(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, p: &Paint) {
    canvas::line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), p);
}

fn poly_l(pm: &mut Pixmap, pts: &[Pt], w: f32, p: &Paint) {
    if pts.len() < 2 {
        return;
    }
    let dev: Vec<(f32, f32)> = pts.iter().map(|q| (s2(q.0), s2(q.1))).collect();
    canvas::polyline(pm, &dev, s2(w), p);
}

/// Quadratic-arc sample points in logical units (rad is the arc3 bulge).
fn qpts_l(x0: f32, y0: f32, x1: f32, y1: f32, rad: f32, n: usize) -> Vec<Pt> {
    canvas::quad_edge_points(s2(x0), s2(y0), s2(x1), s2(y1), rad, n)
        .into_iter()
        .map(|q| (q.0 * 0.5, q.1 * 0.5))
        .collect()
}

fn quad_l(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, rad: f32, w: f32, p: &Paint) {
    let pts = qpts_l(x0, y0, x1, y1, rad, 20);
    poly_l(pm, &pts, w, p);
}

#[inline]
fn fcirc_l(pm: &mut Pixmap, x: f32, y: f32, r: f32, p: &Paint) {
    canvas::fill_circle(pm, s2(x), s2(y), s2(r.max(0.3)), p);
}

#[inline]
fn scirc_l(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, p: &Paint) {
    canvas::stroke_circle(pm, s2(x), s2(y), s2(r.max(0.5)), s2(w), p);
}

#[inline]
fn frect_l(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, p: &Paint) {
    canvas::fill_rect(pm, s2(x), s2(y), s2(w.max(0.2)), s2(h.max(0.2)), p);
}

/// One-path polygon fill in logical coordinates.
fn fill_poly_l(pm: &mut Pixmap, pts: &[Pt], p: &Paint) {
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

/// Lobed closed blob: a radius-modulated ellipse (first point repeated).
fn blob_pts(
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    lobes: usize,
    amp: f32,
    phase: f32,
    n: usize,
) -> Vec<Pt> {
    let n = n.max(8);
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let a = TAU * i as f32 / n as f32;
        let m = 1.0 + amp * (lobes as f32 * a + phase).sin();
        v.push((cx + rx * m * a.cos(), cy + ry * m * a.sin()));
    }
    v
}

/// Sampled arc from a0 to a1 (no closure).
fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) -> Vec<Pt> {
    let n = n.max(2);
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let a = lerp(a0, a1, i as f32 / n as f32);
        v.push(pol(cx, cy, r, a));
    }
    v
}

/// Draw only every `duty` of each `period` segments — a dashed polyline.
fn dashed_poly(pm: &mut Pixmap, pts: &[Pt], period: usize, duty: usize, w: f32, p: &Paint) {
    let period = period.max(1);
    let duty = duty.min(period);
    for (i, seg) in pts.windows(2).enumerate() {
        if i % period < duty {
            ln(pm, seg[0].0, seg[0].1, seg[1].0, seg[1].1, w, p);
        }
    }
}

/// Rotate a point set about a center by `da` radians.
fn rot_about(pts: &[Pt], cx: f32, cy: f32, da: f32) -> Vec<Pt> {
    let (s, c) = (da.sin(), da.cos());
    pts.iter()
        .map(|q| {
            let dx = q.0 - cx;
            let dy = q.1 - cy;
            (cx + dx * c - dy * s, cy + dx * s + dy * c)
        })
        .collect()
}

// ------------------------------------------------------------ neuron help ---

/// A wandering, tapering branch with optional dendritic spine ticks.
/// Returns its points so callers can sprout sub-branches.
#[allow(clippy::too_many_arguments)]
fn neuron_branch(
    rng: &mut Pcg64,
    pm: &mut Pixmap,
    x0: f32,
    y0: f32,
    a0: f32,
    len: f32,
    steps: usize,
    w0: f32,
    spine_p: f64,
    ink: &Paint,
    soft: &Paint,
) -> Vec<Pt> {
    let steps = steps.max(2);
    let mut pts: Vec<Pt> = Vec::with_capacity(steps + 2);
    let mut x = x0;
    let mut y = y0;
    let mut a = a0;
    pts.push((x, y));
    let step = len / steps as f32;
    for _ in 0..steps {
        a += rng.uniform_f32(-0.38, 0.38);
        x += step * a.cos();
        y += step * a.sin();
        pts.push((x, y));
    }
    let n = pts.len() - 1;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let w = lerp(w0, 1.2, t);
        ln(pm, pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1, w, ink);
    }
    if spine_p > 0.0 && pts.len() > 3 {
        for i in 1..pts.len() - 1 {
            if !rng.bernoulli(spine_p) {
                continue;
            }
            let dx = pts[i + 1].0 - pts[i - 1].0;
            let dy = pts[i + 1].1 - pts[i - 1].1;
            let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
            let na = (dy / dl).atan2(-dx / dl);
            let sl = rng.uniform_f32(4.0, 11.0);
            let q0 = pol(pts[i].0, pts[i].1, 1.6, na);
            let q1 = pol(q0.0, q0.1, sl, na);
            ln(pm, q0.0, q0.1, q1.0, q1.1, 1.2, ink);
            if rng.bernoulli(0.4) {
                fcirc_l(pm, q1.0, q1.1, 0.8, soft);
            }
        }
    }
    pts
}

// --------------------------------------------------------- burrow helpers ---

/// A double-sine meander across the plate (all parameters seed-derived).
fn burrow_path(rng: &mut Pcg64, y0: f32, x_lo: f32, x_hi: f32) -> Vec<Pt> {
    let a1 = rng.uniform_f32(50.0, 100.0);
    let l1 = rng.uniform_f32(230.0, 400.0);
    let p1 = rng.uniform_f32(0.0, TAU);
    let a2 = rng.uniform_f32(15.0, 40.0);
    let l2 = rng.uniform_f32(60.0, 150.0);
    let p2 = rng.uniform_f32(0.0, TAU);
    let n = 96usize;
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let x = lerp(x_lo, x_hi, i as f32 / n as f32);
        let y = y0
            + a1 * (TAU * x / l1 + p1).sin() * 0.82
            + a2 * (TAU * x / l2 + p2).sin();
        v.push((x, y));
    }
    v
}

/// Perpendicular offsets of a path, sampled at each vertex.
fn tunnel_walls(pts: &[Pt], hw: f32) -> (Vec<Pt>, Vec<Pt>) {
    let mut left = Vec::with_capacity(pts.len());
    let mut right = Vec::with_capacity(pts.len());
    for i in 0..pts.len() {
        let j = if i + 1 < pts.len() { i + 1 } else { i - 1 };
        let dx = pts[j].0 - pts[i].0;
        let dy = pts[j].1 - pts[i].1;
        let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
        let nx = -dy / dl;
        let ny = dx / dl;
        left.push((pts[i].0 + nx * hw, pts[i].1 + ny * hw));
        right.push((pts[i].0 - nx * hw, pts[i].1 - ny * hw));
    }
    (left, right)
}

/// One tunnel: wash band, double wall, rugose cross ticks.
fn draw_tunnel(
    pm: &mut Pixmap,
    pts: &[Pt],
    hw: f32,
    wall_w: f32,
    tick_every: usize,
    ink: &Paint,
    soft: &Paint,
    wash: &Paint,
) {
    if pts.len() < 4 {
        return;
    }
    let (left, right) = tunnel_walls(pts, hw);
    let mut band = left.clone();
    let mut rr = right.clone();
    rr.reverse();
    band.extend(rr);
    fill_poly_l(pm, &band, wash);
    poly_l(pm, &left, wall_w, ink);
    poly_l(pm, &right, wall_w, ink);
    let step = tick_every.max(1);
    let mut i = 0usize;
    while i < left.len() {
        ln(pm, left[i].0, left[i].1, right[i].0, right[i].1, 1.2, soft);
        i += step;
    }
}

// ============================================================== SPECIES 1 ===

/// NEURON ARBOR — soma, tapering dendrites with spine ticks, one long
/// accent axon ending in a terminal spray. Full plate.
pub fn neuron(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.muted, 0.55);
    let acc = canvas::solid(pal.accent);
    let wash = canvas::solid_a(pal.ink, 0.10);

    let sx = rng.uniform_f32(258.0, 342.0);
    let sy = rng.uniform_f32(258.0, 342.0);
    let soma_r = rng.uniform_f32(17.0, 26.0);

    // soma: translucent body, double membrane, accent nucleolus, speckle
    fcirc_l(&mut pm, sx, sy, soma_r, &wash);
    scirc_l(&mut pm, sx, sy, soma_r, 1.8, &ink);
    scirc_l(&mut pm, sx, sy, (soma_r - 2.4).max(2.0), 1.2, &soft);
    let nr = soma_r * rng.uniform_f32(0.26, 0.4);
    fcirc_l(&mut pm, sx, sy, nr, &acc);
    let nissl = rng.int(8, 16) as usize;
    for _ in 0..nissl {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = rng.uniform_f32(0.5, 0.78) * soma_r;
        let q = pol(sx, sy, rr, a);
        let dr = rng.uniform_f32(0.5, 1.1);
        fcirc_l(&mut pm, q.0, q.1, dr, &ink);
    }

    // dendritic tree radiating over the plate
    let n_d = rng.int(7, 11) as usize;
    for k in 0..n_d {
        let jitter = rng.uniform_f32(-0.28, 0.28);
        let a = TAU * k as f32 / n_d as f32 + jitter;
        let len = rng.uniform_f32(160.0, 260.0);
        let steps = rng.int(8, 13) as usize;
        let w0 = rng.uniform_f32(2.4, 3.6);
        let start = pol(sx, sy, soma_r * 0.92, a);
        let pts = neuron_branch(
            rng, &mut pm, start.0, start.1, a, len, steps, w0, 0.62, &ink, &soft,
        );
        // secondary twigs off this dendrite
        let n_sub = rng.int(2, 5) as usize;
        for _ in 0..n_sub {
            if pts.len() < 6 {
                break;
            }
            let hi = (pts.len() - 3) as i64;
            let idx = rng.int(2, hi.max(3)) as usize;
            let dx = pts[idx + 1].0 - pts[idx - 1].0;
            let dy = pts[idx + 1].1 - pts[idx - 1].1;
            let ta = dy.atan2(dx);
            let side = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
            let ba = ta + side * rng.uniform_f32(0.5, 1.1);
            let blen = rng.uniform_f32(70.0, 150.0);
            let bsteps = rng.int(5, 9) as usize;
            neuron_branch(
                rng, &mut pm, pts[idx].0, pts[idx].1, ba, blen, bsteps, 1.8, 0.5, &ink, &soft,
            );
        }
    }

    // one long accent axon with terminal spray
    let aa = rng.uniform_f32(0.0, TAU);
    let alen = rng.uniform_f32(270.0, 320.0);
    let a_start = pol(sx, sy, soma_r * 0.95, aa);
    let ax = neuron_branch(
        rng, &mut pm, a_start.0, a_start.1, aa, alen, 14, 2.4, 0.0, &acc, &soft,
    );
    if ax.len() > 5 {
        for i in (2..ax.len() - 1).step_by(3) {
            let dx = ax[i + 1].0 - ax[i - 1].0;
            let dy = ax[i + 1].1 - ax[i - 1].1;
            let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
            let na = (dy / dl).atan2(-dx / dl);
            let cl = rng.uniform_f32(4.0, 9.0);
            let q0 = pol(ax[i].0, ax[i].1, 2.0, na);
            let q1 = pol(q0.0, q0.1, cl, na);
            ln(&mut pm, q0.0, q0.1, q1.0, q1.1, 1.2, &acc);
        }
    }
    let tip = ax[ax.len() - 1];
    let spray = rng.int(7, 12) as usize;
    for _ in 0..spray {
        let da = rng.uniform_f32(-0.85, 0.85);
        let sa = aa + da;
        let sl = rng.uniform_f32(14.0, 34.0);
        let e = pol(tip.0, tip.1, sl, sa);
        ln(&mut pm, tip.0, tip.1, e.0, e.1, 1.3, &acc);
        let er = rng.uniform_f32(1.0, 2.0);
        fcirc_l(&mut pm, e.0, e.1, er, &acc);
    }
    pm
}

// ============================================================== SPECIES 2 ===

/// LICHEN COLONIES — overlapping lobed crustose rims dotted with
/// apothecia; one colony carries the accent rim. Several colonies.
pub fn lichen_map(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mutd = canvas::solid_a(pal.muted, 0.55);
    let acc = canvas::solid(pal.accent);
    let wash = canvas::solid_a(pal.ink, 0.07);

    let n_col = rng.int(5, 8) as usize;
    let idxs = rng.sample_indices(9, n_col);
    let accent_i = rng.below(n_col);

    for (ci, &cell) in idxs.iter().enumerate() {
        let gx = (cell % 3) as f32;
        let gy = (cell / 3) as f32;
        let jx = rng.uniform_f32(-26.0, 26.0);
        let jy = rng.uniform_f32(-26.0, 26.0);
        let cx = 120.0 + gx * 180.0 + jx;
        let cy = 120.0 + gy * 180.0 + jy;
        let r = rng.uniform_f32(40.0, 74.0);
        let ryf = rng.uniform_f32(0.75, 0.95);
        let lobes = rng.int(9, 15) as usize;
        let amp = rng.uniform_f32(0.10, 0.22);
        let phase = rng.uniform_f32(0.0, TAU);
        let pts = blob_pts(cx, cy, r, r * ryf, lobes, amp, phase, 64);

        fill_poly_l(&mut pm, &pts, &wash);
        let rimw = rng.uniform_f32(1.6, 2.4);
        if ci == accent_i {
            poly_l(&mut pm, &pts, rimw + 0.4, &acc);
        } else {
            poly_l(&mut pm, &pts, rimw, &ink);
        }
        // inner echo rim
        let pts2: Vec<Pt> = pts
            .iter()
            .map(|q| (lerp(cx, q.0, 0.82), lerp(cy, q.1, 0.82)))
            .collect();
        poly_l(&mut pm, &pts2, 1.2, &mutd);

        // apothecia dots scattered over the thallus (follow the ellipse)
        let n_ap = (r / 6.0) as usize + 7;
        for _ in 0..n_ap {
            let a = rng.uniform_f32(0.0, TAU);
            let rr = r * rng.uniform_f32(0.58, 0.86);
            let q = pol(cx, cy, rr, a);
            let qy = cy + (q.1 - cy) * ryf;
            let dr = rng.uniform_f32(1.0, 2.2);
            if ci == accent_i && rng.bernoulli(0.35) {
                fcirc_l(&mut pm, q.0, qy, dr, &acc);
            } else {
                fcirc_l(&mut pm, q.0, qy, dr, &ink);
            }
        }
        // rhizine ticks poking outward from the rim (follow the ellipse)
        let n_t = (r / 9.0) as usize + 5;
        for _ in 0..n_t {
            let a = rng.uniform_f32(0.0, TAU);
            let m = 1.0 + amp * (lobes as f32 * a + phase).sin();
            let p0 = (cx + r * m * a.cos(), cy + r * ryf * m * a.sin());
            let tl = rng.uniform_f32(4.0, 10.0);
            let p1 = (
                p0.0 + tl * a.cos(),
                p0.1 + tl * ryf * a.sin(),
            );
            ln(&mut pm, p0.0, p0.1, p1.0, p1.1, 1.2, &mutd);
        }
    }
    pm
}

// ============================================================== SPECIES 3 ===

/// TRACE FOSSIL — a long meandering double-line burrow with rugose wall
/// ticks and occasional branch loops, across the whole plate.
pub fn worm_burrow(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.muted, 0.6);
    let wash = canvas::solid_a(pal.ink, 0.08);
    let dust = canvas::solid_a(pal.muted, 0.4);

    // main meander through the middle of the plate
    let main_y = rng.uniform_f32(272.0, 328.0);
    let main_hw = rng.uniform_f32(5.5, 7.5);
    let main = burrow_path(rng, main_y, 42.0, 558.0);
    let main_tick = rng.int(2, 4) as usize;

    // secondary strands above and below (seed decides how many)
    let mut strands: Vec<(Vec<Pt>, f32)> = Vec::new();
    let top = rng.bernoulli(0.9);
    let bot = rng.bernoulli(0.9);
    let midtop = rng.bernoulli(0.45);
    let midbot = rng.bernoulli(0.45);
    if top {
        let y = rng.uniform_f32(120.0, 168.0);
        let hw = rng.uniform_f32(3.0, 4.5);
        let p = burrow_path(rng, y, 48.0, 552.0);
        strands.push((p, hw));
    }
    if midtop {
        let y = rng.uniform_f32(196.0, 240.0);
        let hw = rng.uniform_f32(2.6, 4.0);
        let p = burrow_path(rng, y, 60.0, 540.0);
        strands.push((p, hw));
    }
    if midbot {
        let y = rng.uniform_f32(366.0, 408.0);
        let hw = rng.uniform_f32(2.6, 4.0);
        let p = burrow_path(rng, y, 60.0, 540.0);
        strands.push((p, hw));
    }
    if bot {
        let y = rng.uniform_f32(436.0, 482.0);
        let hw = rng.uniform_f32(3.0, 4.5);
        let p = burrow_path(rng, y, 48.0, 552.0);
        strands.push((p, hw));
    }

    for (p, hw) in &strands {
        draw_tunnel(&mut pm, p, *hw, 1.6, 3, &ink, &soft, &wash);
    }
    draw_tunnel(&mut pm, &main, main_hw, 1.9, main_tick, &ink, &soft, &wash);

    // branch loops breaching off the main tunnel
    let n_loops = rng.int(2, 5) as usize;
    for _ in 0..n_loops {
        if main.len() < 14 {
            break;
        }
        let i = rng.int(8, (main.len() - 8) as i64) as usize;
        let dj = rng.int(3, 8) as usize;
        let j = (i + dj).min(main.len() - 2);
        let midx = (main[i].0 + main[j].0) * 0.5;
        let midy = (main[i].1 + main[j].1) * 0.5;
        let dx = main[j].0 - main[i].0;
        let dy = main[j].1 - main[i].1;
        let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
        let nx = -dy / dl;
        let ny = dx / dl;
        let side = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let rr = rng.uniform_f32(13.0, 24.0);
        let ecx = midx + nx * rr * side;
        let ecy = midy + ny * rr * side;
        let erx = dl * 0.5 + rng.uniform_f32(2.0, 8.0);
        let ta = dy.atan2(dx);
        let mut epts: Vec<Pt> = Vec::new();
        for k in 0..=26 {
            let th = TAU * k as f32 / 26.0;
            let ex = erx * th.cos();
            let ey = rr * th.sin();
            epts.push((
                ecx + ex * ta.cos() - ey * ta.sin(),
                ecy + ex * ta.sin() + ey * ta.cos(),
            ));
        }
        poly_l(&mut pm, &epts, 1.5, &ink);
        ln(&mut pm, main[i].0, main[i].1, epts[13].0, epts[13].1, 1.2, &soft);
        ln(&mut pm, main[j].0, main[j].1, epts[0].0, epts[0].1, 1.2, &soft);
    }

    // sediment dust around the tunnels
    let n_dust = rng.int(70, 110) as usize;
    for _ in 0..n_dust {
        let pick = rng.below(strands.len() + 1);
        let (p, hw) = if pick < strands.len() {
            let s = &strands[pick];
            (&s.0, s.1)
        } else {
            (&main, main_hw)
        };
        let i = rng.below(p.len());
        let j = if i + 1 < p.len() { i + 1 } else { i.max(1) - 1 };
        let dx = p[j].0 - p[i].0;
        let dy = p[j].1 - p[i].1;
        let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
        let side = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let off = side * (hw + 3.0 + rng.uniform_f32(0.0, 24.0));
        let q = (p[i].0 - dy / dl * off, p[i].1 + dx / dl * off);
        let dr = rng.uniform_f32(0.5, 1.3);
        fcirc_l(&mut pm, q.0, q.1, dr, &dust);
    }
    pm
}

// ============================================================== SPECIES 4 ===

/// CRYSTAL GARDEN — many upright salt-blade clusters of varying heights
/// rising from a ground line; accent tips; nucleation dust above.
pub fn crystal_garden(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mutd = canvas::solid_a(pal.muted, 0.6);
    let acc = canvas::solid(pal.accent);
    let wash = canvas::solid_a(pal.ink, 0.06);

    let y_g = rng.uniform_f32(385.0, 465.0);
    let n_cl = rng.int(9, 14) as usize;

    // faint ground band
    fill_poly_l(
        &mut pm,
        &[(42.0, y_g + 3.0), (558.0, y_g + 3.0), (558.0, 566.0), (42.0, 566.0)],
        &wash,
    );

    let mut acc_budget = 4 + rng.below(4);
    for c in 0..n_cl {
        let base_x = lerp(62.0, 538.0, c as f32 / (n_cl - 1).max(1) as f32);
        let jx = rng.uniform_f32(-16.0, 16.0);
        let cx = base_x + jx;
        let peak = rng.uniform_f32(75.0, 155.0);
        let n_bl = rng.int(5, 10) as usize;
        for b in 0..n_bl {
            let off = (b as f32 / n_bl as f32) * 2.0 - 1.0;
            let h = peak * (1.0 - off * off * 0.72) * rng.uniform_f32(0.55, 1.0);
            let spread = rng.uniform_f32(6.0, 15.0);
            let bx = cx + off * spread;
            let bw = rng.uniform_f32(1.4, 2.7);
            let lean = rng.uniform_f32(-0.35, 0.35);
            let tipx = bx + lean * h * 0.5;
            let tipy = y_g - h;
            fill_poly_l(
                &mut pm,
                &[(bx - bw, y_g + 2.0), (bx + bw, y_g + 2.0), (tipx, tipy)],
                &ink,
            );
            // accent tip: a needle and bead on the chosen blades
            if acc_budget > 0 && rng.bernoulli(0.16) {
                acc_budget -= 1;
                let tl = rng.uniform_f32(6.0, 13.0);
                let ta = (-h).atan2(lean * h * 0.5);
                let e = pol(tipx, tipy, tl, ta);
                ln(&mut pm, tipx, tipy, e.0, e.1, 1.3, &acc);
                fcirc_l(&mut pm, e.0, e.1, 1.5, &acc);
            }
        }
        // pebbles at the cluster foot
        let n_p = rng.int(2, 5) as usize;
        for _ in 0..n_p {
            let px = cx + rng.uniform_f32(-18.0, 18.0);
            let py = y_g + rng.uniform_f32(5.0, 26.0);
            let pr = rng.uniform_f32(0.8, 2.0);
            fcirc_l(&mut pm, px, py, pr, &mutd);
        }
    }

    // broken ground line
    let seg = 10.0 + rng.uniform_f32(0.0, 8.0);
    let mut x = 50.0;
    while x < 550.0 {
        let wob = rng.uniform_f32(-1.5, 1.5);
        ln(&mut pm, x, y_g + 2.0 + wob, x + seg, y_g + 2.0 - wob, 2.2, &ink);
        x += seg * 1.25;
    }

    // nucleation dust drifting above the garden
    let n_d = rng.int(50, 90) as usize;
    for _ in 0..n_d {
        let dx = rng.uniform_f32(50.0, 550.0);
        let dy = rng.uniform_f32(60.0, y_g - 60.0);
        let dr = rng.uniform_f32(0.5, 1.4);
        if rng.bernoulli(0.7) {
            fcirc_l(&mut pm, dx, dy, dr, &mutd);
        } else {
            let a = rng.uniform_f32(0.0, TAU);
            let q1 = pol(dx, dy, 3.0, a);
            let q2 = pol(dx, dy, 3.0, a + std::f32::consts::FRAC_PI_2);
            ln(&mut pm, q1.0, q1.1, q2.0, q2.1, 1.0, &mutd);
        }
    }
    pm
}

// ============================================================== SPECIES 5 ===

/// BANYAN CANOPY — one broad lobed canopy blob above thin straight prop
/// roots that drop to the ground, each ending in a tip dot.
pub fn banyan(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mutd = canvas::solid_a(pal.muted, 0.55);
    let wash = canvas::solid_a(pal.ink, 0.08);

    let cx = rng.uniform_f32(272.0, 328.0);
    let cy = rng.uniform_f32(148.0, 198.0);
    let rx = rng.uniform_f32(168.0, 212.0);
    let ry = rng.uniform_f32(95.0, 128.0);
    let lobes = rng.int(8, 13) as usize;
    let amp = rng.uniform_f32(0.06, 0.13);
    let phase = rng.uniform_f32(0.0, TAU);

    let pts = blob_pts(cx, cy, rx, ry, lobes, amp, phase, 72);
    fill_poly_l(&mut pm, &pts, &wash);
    poly_l(&mut pm, &pts, 2.6, &ink);
    let pts2: Vec<Pt> = pts
        .iter()
        .map(|q| (lerp(cx, q.0, 0.93), lerp(cy, q.1, 0.93)))
        .collect();
    poly_l(&mut pm, &pts2, 1.3, &mutd);

    // leaf-litter dashes inside the canopy
    let n_dash = rng.int(90, 140) as usize;
    for _ in 0..n_dash {
        let a = rng.uniform_f32(0.0, TAU);
        let t = rng.uniform_f32(0.0, 1.0).sqrt();
        let px = cx + rx * 0.86 * t * a.cos();
        let py = cy + ry * 0.86 * t * a.sin();
        let da = rng.uniform_f32(0.0, TAU);
        let dl = rng.uniform_f32(8.0, 18.0);
        let q1 = (px + dl * 0.5 * da.cos(), py + dl * 0.5 * da.sin());
        let q2 = (px - dl * 0.5 * da.cos(), py - dl * 0.5 * da.sin());
        ln(&mut pm, q1.0, q1.1, q2.0, q2.1, 1.2, &mutd);
    }

    // trunk hint under the canopy crown
    let tw = rng.uniform_f32(6.0, 11.0);
    let ty = cy + ry * 0.86;
    ln(&mut pm, cx - tw, ty - 6.0, cx - tw * 0.7, ty + 26.0, 2.2, &ink);
    ln(&mut pm, cx + tw, ty - 6.0, cx + tw * 0.7, ty + 26.0, 2.2, &ink);

    // prop roots dropping from the underside
    let n_roots = rng.int(10, 16) as usize;
    let g_lo = rng.uniform_f32(478.0, 500.0);
    let g_hi = g_lo + rng.uniform_f32(20.0, 42.0);
    for i in 0..n_roots {
        let t = (i as f32 + 0.5) / n_roots as f32;
        let fx = lerp(-0.86, 0.86, t) + rng.uniform_f32(-0.05, 0.05);
        let top_y = cy + ry * (1.0 - (fx * fx)).sqrt().max(0.15) * 0.96;
        let g = rng.uniform_f32(g_lo, g_hi);
        let lean = rng.uniform_f32(-0.16, 0.16);
        let span = g - top_y;
        let bx = cx + fx * rx;
        let bot_x = bx + lean * span;
        ln(&mut pm, bx, top_y, bot_x, g, rng.uniform_f32(1.4, 1.9), &ink);
        let tr = rng.uniform_f32(1.6, 2.6);
        fcirc_l(&mut pm, bot_x, g, tr, &ink);
        // mid-root hair tick
        if rng.bernoulli(0.45) {
            let mx = lerp(bx, bot_x, 0.55);
            let my = lerp(top_y, g, 0.55);
            let ha = rng.uniform_f32(0.0, TAU);
            let hl = rng.uniform_f32(6.0, 14.0);
            let q1 = pol(mx, my, hl, ha);
            ln(&mut pm, mx, my, q1.0, q1.1, 1.2, &mutd);
        }
    }

    // dashed ground line under the root tips
    let mut gx = 60.0;
    let gy = (g_lo + g_hi) * 0.5 + 6.0;
    while gx < 540.0 {
        ln(&mut pm, gx, gy, gx + 14.0, gy, 1.2, &mutd);
        gx += 26.0;
    }
    pm
}

// ============================================================== SPECIES 6 ===

/// PALM CROWN — many radiating fronds from a center knot; each frond a
/// curved spine carrying leaflet strokes on both sides; lengths vary.
pub fn palm_crown(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mutd = canvas::solid_a(pal.muted, 0.65);
    let acc = canvas::solid(pal.accent);

    let cx = rng.uniform_f32(262.0, 338.0);
    let cy = rng.uniform_f32(262.0, 338.0);
    let n_fr = rng.int(16, 23) as usize;
    let a0 = rng.uniform_f32(0.0, TAU);

    for i in 0..n_fr {
        let aj = rng.uniform_f32(-0.11, 0.11);
        let a = a0 + TAU * i as f32 / n_fr as f32 + aj;
        let fl = rng.uniform_f32(150.0, 250.0);
        let bmag = rng.uniform_f32(0.08, 0.28);
        let bsign = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let tip = pol(cx, cy, fl, a);
        let spine = qpts_l(cx, cy, tip.0, tip.1, bmag * bsign, 16);

        // leaflet strokes flanking the spine
        for j in 2..spine.len() - 1 {
            let dx = spine[j + 1].0 - spine[j - 1].0;
            let dy = spine[j + 1].1 - spine[j - 1].1;
            let ta = dy.atan2(dx);
            for side in [-1.0f32, 1.0f32] {
                let la = ta + side * rng.uniform_f32(0.55, 0.95);
                let ll = rng.uniform_f32(6.0, 15.0);
                let q1 = (
                    spine[j].0 + ll * la.cos(),
                    spine[j].1 + ll * la.sin(),
                );
                ln(&mut pm, spine[j].0, spine[j].1, q1.0, q1.1, 1.2, &mutd);
            }
        }
        poly_l(&mut pm, &spine, 1.9, &ink);
        fcirc_l(&mut pm, tip.0, tip.1, 1.2, &mutd);
    }

    // crown knot with a few accent beads
    fcirc_l(&mut pm, cx, cy, 4.5, &ink);
    scirc_l(&mut pm, cx, cy, 9.0, 1.4, &mutd);
    let n_knot = rng.int(4, 8) as usize;
    for _ in 0..n_knot {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = rng.uniform_f32(10.0, 16.0);
        let q = pol(cx, cy, rr, a);
        fcirc_l(&mut pm, q.0, q.1, 0.9, &acc);
    }
    pm
}

// ============================================================== SPECIES 7 ===

/// MOSS CUSHION — a rounded bryophyte mound built from many tiny curved
/// strokes, denser and taller at the center, sparse at the rim, with a
/// few sporophyte stalks rising from the crown.
pub fn moss_cushion(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let ink_soft = canvas::solid_a(pal.ink, 0.6);
    let mutd = canvas::solid_a(pal.muted, 0.5);
    let acc = canvas::solid(pal.accent);

    let cx = rng.uniform_f32(268.0, 332.0);
    let cy = rng.uniform_f32(262.0, 330.0);
    let r_big = rng.uniform_f32(185.0, 235.0);
    let ryf = rng.uniform_f32(0.55, 0.72);

    // satellite cushions keep the plate full
    let corners = [(118.0, 172.0), (478.0, 158.0), (108.0, 438.0), (486.0, 428.0)];
    let n_sat = rng.below(2) + rng.below(2); // 0..2
    let sat_idx = rng.sample_indices(4, n_sat);
    let mut sites: Vec<(f32, f32, f32, f32)> = Vec::new(); // (x, y, r, ry factor)
    for &si in &sat_idx {
        let jx = rng.uniform_f32(-22.0, 22.0);
        let jy = rng.uniform_f32(-22.0, 22.0);
        let r = rng.uniform_f32(74.0, 112.0);
        let rf = rng.uniform_f32(0.55, 0.75);
        sites.push((corners[si].0 + jx, corners[si].1 + jy, r, rf));
    }
    sites.push((cx, cy, r_big, ryf));

    let n_strokes = rng.int(780, 1020) as usize;
    let total_area: f32 = sites.iter().map(|s| s.2 * s.3).sum();
    for &(scx, scy, sr, srf) in &sites {
        let share = ((sr * srf) / total_area * n_strokes as f32) as usize;
        for _ in 0..share {
            let t = rng.f64().powf(1.7) as f32; // denser toward the center
            let a = rng.uniform_f32(0.0, TAU);
            let d = t * sr;
            let px = scx + d * a.cos();
            let py = scy + d * a.sin() * srf;
            let p = (1.0 - (d / sr) * (d / sr)).max(0.0);
            let s = rng.uniform_f32(3.5, 8.0);
            let bulge = rng.uniform_f32(2.5, 8.5) * (0.25 + 0.75 * p);
            let w = rng.uniform_f32(1.2, 1.7);
            let use_soft = p < 0.45 && rng.bernoulli(0.6);
            let paint = if use_soft { &ink_soft } else { &ink };
            quad_l(&mut pm, px - s, py, px + s, py, -(bulge / s), w, paint);
        }
        // rim whisper strokes — the sparse edge
        let n_rim = (sr / 14.0) as usize;
        for _ in 0..n_rim {
            let a = rng.uniform_f32(0.0, TAU);
            let q = pol(scx, scy, sr * rng.uniform_f32(0.88, 1.02), a);
            let qy = lerp(scy, q.1, srf); // follow the cushion ellipse
            let s = rng.uniform_f32(2.5, 5.0);
            quad_l(&mut pm, q.0 - s, qy, q.0 + s, qy, -0.5, 1.2, &mutd);
        }
        // sporophyte stalks rise from the denser crown
        let n_cap = (sr / 20.0) as usize + 3;
        for _ in 0..n_cap {
            let ca = rng.uniform_f32(0.0, TAU);
            let cd = rng.uniform_f32(0.0, 0.5) * sr;
            let bx = scx + cd * ca.cos();
            let by = scy + cd * ca.sin() * srf;
            let sh = rng.uniform_f32(8.0, 20.0);
            let lean = rng.uniform_f32(-0.25, 0.25);
            let tx = bx + lean * sh;
            ln(&mut pm, bx, by, tx, by - sh, 1.2, &mutd);
            let use_acc = rng.bernoulli(0.3);
            let dr = rng.uniform_f32(1.0, 2.0);
            let paint = if use_acc { &acc } else { &ink };
            fcirc_l(&mut pm, tx, by - sh, dr, paint);
        }
    }
    pm
}

// ============================================================== SPECIES 8 ===

/// POLLEN GRAIN — one large spiny exine circle: radiating spikes of
/// varying length tipped with beads, a dashed inner accent ring, faint
/// exine texture and a halo of dispersal dots.
pub fn pollen(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mutd = canvas::solid_a(pal.muted, 0.55);
    let acc = canvas::solid(pal.accent);
    let wash = canvas::solid_a(pal.ink, 0.05);

    let cx = rng.uniform_f32(274.0, 326.0);
    let cy = rng.uniform_f32(274.0, 326.0);
    let r = rng.uniform_f32(168.0, 205.0);
    let n_sp = rng.int(52, 76) as usize;

    // grain body: translucent exine wash + double wall
    let body = arc_pts(cx, cy, r, 0.0, TAU, 72);
    fill_poly_l(&mut pm, &body, &wash);
    scirc_l(&mut pm, cx, cy, r, 3.0, &ink);
    scirc_l(&mut pm, cx, cy, (r * 0.985).max(2.0), 1.2, &mutd);

    // dashed inner accent ring
    let r_in = r * rng.uniform_f32(0.42, 0.58);
    let n_dashes = rng.int(10, 16) as usize;
    for i in 0..n_dashes {
        let a0 = TAU * i as f32 / n_dashes as f32;
        let a1 = a0 + TAU / n_dashes as f32 * 0.62;
        let arc = arc_pts(cx, cy, r_in, a0, a1, 6);
        poly_l(&mut pm, &arc, 2.0, &acc);
    }

    // faint exine texture arcs inside
    let n_tx = rng.int(26, 42) as usize;
    for _ in 0..n_tx {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = rng.uniform_f32(0.15, 0.8) * r;
        let q = pol(cx, cy, rr, a);
        let s = rng.uniform_f32(3.0, 9.0);
        let bend = rng.uniform_f32(0.2, 0.5);
        quad_l(&mut pm, q.0 - s, q.1, q.0 + s, q.1, -bend, 1.2, &mutd);
    }

    // the spiny exine
    for i in 0..n_sp {
        let aj = rng.uniform_f32(-0.045, 0.045);
        let a = TAU * i as f32 / n_sp as f32 + aj;
        let l = rng.uniform_f32(18.0, 62.0);
        let p0 = pol(cx, cy, r, a);
        let p1 = pol(cx, cy, r + l, a);
        let w = rng.uniform_f32(1.3, 2.0);
        ln(&mut pm, p0.0, p0.1, p1.0, p1.1, w, &ink);
        let dr = rng.uniform_f32(1.4, 2.6);
        fcirc_l(&mut pm, p1.0, p1.1, dr, &ink);
        if rng.bernoulli(0.28) {
            let ba = a + if rng.bernoulli(0.5) { 0.35 } else { -0.35 };
            let mid = pol(cx, cy, r + l * 0.55, ba);
            ln(&mut pm, p0.0, p0.1, mid.0, mid.1, 1.0, &mutd);
        }
    }

    // halo of dispersal dots
    let n_h = rng.int(36, 60) as usize;
    let r_h = r + rng.uniform_f32(78.0, 95.0);
    for _ in 0..n_h {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = r_h * rng.uniform_f32(0.96, 1.06);
        let q = pol(cx, cy, rr, a);
        let dr = rng.uniform_f32(0.7, 1.4);
        fcirc_l(&mut pm, q.0, q.1, dr, &mutd);
    }
    pm
}

// ============================================================== SPECIES 9 ===

/// SPORE PRINT — many radial gill lines fading outward into dispersed
/// dots at the rim; one gill carries the accent.
pub fn spore_print(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let ink75 = canvas::solid_a(pal.ink, 0.75);
    let ink45 = canvas::solid_a(pal.ink, 0.5);
    let acc = canvas::solid(pal.accent);
    let acc_soft = canvas::solid_a(pal.accent, 0.7);
    let dotp = canvas::solid_a(pal.muted, 0.6);

    let cx = rng.uniform_f32(282.0, 318.0);
    let cy = rng.uniform_f32(282.0, 318.0);
    let r0 = rng.uniform_f32(14.0, 22.0);
    let r1 = rng.uniform_f32(225.0, 262.0);
    let n_g = rng.int(50, 68) as usize;
    let acc_i = rng.below(n_g);

    fcirc_l(&mut pm, cx, cy, r0, &ink);
    scirc_l(&mut pm, cx, cy, r0 * 1.8, 1.6, &ink);

    for i in 0..n_g {
        let aj = rng.uniform_f32(-0.045, 0.045);
        let a = TAU * i as f32 / n_g as f32 + aj;
        let curve = rng.uniform_f32(-0.06, 0.06);
        let p_a = pol(cx, cy, r0 * 1.7, a);
        let p_b = pol(cx, cy, lerp(r0 * 1.7, r1, 0.4), a + curve * 2.0);
        let p_c = pol(cx, cy, lerp(r0 * 1.7, r1, 0.72), a + curve * 3.6);
        let p_d = pol(cx, cy, r1, a + curve * 5.2);
        if i == acc_i {
            ln(&mut pm, p_a.0, p_a.1, p_b.0, p_b.1, 1.8, &acc);
            ln(&mut pm, p_b.0, p_b.1, p_c.0, p_c.1, 1.6, &acc_soft);
            ln(&mut pm, p_c.0, p_c.1, p_d.0, p_d.1, 1.4, &acc_soft);
        } else {
            ln(&mut pm, p_a.0, p_a.1, p_b.0, p_b.1, 1.6, &ink);
            ln(&mut pm, p_b.0, p_b.1, p_c.0, p_c.1, 1.4, &ink75);
            ln(&mut pm, p_c.0, p_c.1, p_d.0, p_d.1, 1.2, &ink45);
        }
        // dispersed spore dots beyond the gill rim
        let n_dot = rng.int(2, 5) as usize;
        for _ in 0..n_dot {
            let da = rng.uniform_f32(-0.055, 0.055);
            let rr = r1 + rng.uniform_f32(6.0, 56.0);
            let q = pol(cx, cy, rr, a + da);
            let dr = rng.uniform_f32(0.7, 1.7);
            let use_acc = i == acc_i && rng.bernoulli(0.5);
            let paint = if use_acc { &acc_soft } else { &dotp };
            fcirc_l(&mut pm, q.0, q.1, dr, paint);
        }
    }
    pm
}

// ============================================================== SPECIES 10 ===

/// FAIRY RING — small mushroom silhouettes (filled arc caps, stems,
/// gill ticks) standing on an irregular dashed ring; spore dust between.
pub fn toadstool(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mutd = canvas::solid_a(pal.muted, 0.55);
    let acc = canvas::solid(pal.accent);
    let acc_soft = canvas::solid_a(pal.accent, 0.75);
    let wash = canvas::solid_a(pal.ink, 0.05);

    let cx = rng.uniform_f32(278.0, 322.0);
    let cy = rng.uniform_f32(278.0, 322.0);
    let ring_r = rng.uniform_f32(148.0, 190.0);
    let ph1 = rng.uniform_f32(0.0, TAU);
    let ph2 = rng.uniform_f32(0.0, TAU);

    // irregular ring path
    let mut ring_pts: Vec<Pt> = Vec::new();
    for i in 0..=180 {
        let a = TAU * i as f32 / 180.0;
        let r = ring_r * (1.0 + 0.10 * (3.0 * a + ph1).sin() + 0.06 * (5.0 * a + ph2).sin());
        ring_pts.push(pol(cx, cy, r, a));
    }
    let inner: Vec<Pt> = ring_pts
        .iter()
        .map(|q| (lerp(cx, q.0, 0.86), lerp(cy, q.1, 0.86)))
        .collect();

    // faint annulus wash + two dashed rings
    let mut band = ring_pts.clone();
    let mut ir = inner.clone();
    ir.reverse();
    band.extend(ir);
    fill_poly_l(&mut pm, &band, &wash);
    let period = 4 + rng.below(3);
    dashed_poly(&mut pm, &ring_pts, period, 2, 1.3, &mutd);
    dashed_poly(&mut pm, &inner, period + 1, 2, 1.2, &mutd);

    // mushrooms standing on the ring
    let n_m = rng.int(15, 21) as usize;
    let shift = rng.below(6);
    for i in 0..n_m {
        let aj = rng.uniform_f32(-0.09, 0.09);
        let a = TAU * i as f32 / n_m as f32 + aj;
        let rr = ring_r * (1.0 + 0.10 * (3.0 * a + ph1).sin() + 0.06 * (5.0 * a + ph2).sin());
        let (mx, my) = pol(cx, cy, rr, a);
        let s = rng.uniform_f32(16.0, 40.0);
        let use_acc = i % 6 == shift;

        // stem
        let stem_w = (s * 0.16).max(2.0);
        let cap_y = my - s * 0.5;
        let body_paint: &Paint = if use_acc { &acc_soft } else { &ink };
        frect_l(&mut pm, mx - stem_w * 0.5, cap_y, stem_w, s * 0.95, &ink);

        // cap: filled half disc
        let cw = s * 0.52;
        let mut cap: Vec<Pt> = Vec::new();
        for k in 0..=16 {
            let aa = std::f32::consts::PI + std::f32::consts::PI * k as f32 / 16.0;
            cap.push(pol(mx, cap_y, cw, aa));
        }
        fill_poly_l(&mut pm, &cap, body_paint);

        // gill ticks under the cap
        let n_t = 3 + rng.below(4);
        for t in 0..n_t {
            let denom = (n_t - 1).max(1) as f32;
            let tx = lerp(mx - cw * 0.8, mx + cw * 0.8, t as f32 / denom);
            ln(&mut pm, tx, cap_y + 1.0, tx, cap_y + s * 0.14, 1.2, &mutd);
        }
        // annulus tick across the stem
        ln(
            &mut pm,
            mx - stem_w * 0.7,
            my - s * 0.12,
            mx + stem_w * 0.7,
            my - s * 0.12,
            1.2,
            &mutd,
        );
        // cap speckles
        if rng.bernoulli(0.5) {
            let n_sp = rng.int(2, 5) as usize;
            for _ in 0..n_sp {
                let sa = std::f32::consts::PI + rng.uniform_f32(0.0, std::f32::consts::PI);
                let sr = rng.uniform_f32(0.3, 0.75) * cw;
                let q = pol(mx, cap_y, sr, sa);
                let dr = rng.uniform_f32(0.6, 1.3);
                let paint = if use_acc { &acc } else { &mutd };
                fcirc_l(&mut pm, q.0, q.1, dr, paint);
            }
        }
        // base tuft ticks
        for b in 0..3i32 {
            let bx = mx + (b as f32 - 1.0) * stem_w;
            ln(
                &mut pm,
                bx,
                my + s * 0.45,
                bx + (b as f32 - 1.0) * 3.0,
                my + s * 0.45 + 5.0,
                1.2,
                &mutd,
            );
        }
    }

    // spore dust between and beyond the rings
    let n_d = rng.int(90, 150) as usize;
    for _ in 0..n_d {
        let a = rng.uniform_f32(0.0, TAU);
        let base = ring_r * (1.0 + 0.10 * (3.0 * a + ph1).sin() + 0.06 * (5.0 * a + ph2).sin());
        let rr = base * rng.uniform_f32(0.80, 1.20);
        let q = pol(cx, cy, rr, a);
        let dr = rng.uniform_f32(0.6, 1.5);
        fcirc_l(&mut pm, q.0, q.1, dr, &mutd);
    }
    pm
}

// ============================================================== SPECIES 11 ===

/// TIDE POOL FOAM — heavy lobed rock outlines; between them, clustered
/// circles of decreasing size sit in the crevice paths; foam dust around.
pub fn tide_pool(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mutd = canvas::solid_a(pal.muted, 0.6);
    let acc = canvas::solid(pal.accent);
    let wash = canvas::solid_a(pal.ink, 0.06);

    // heavy rock outlines on a jittered 2x2 grid
    let n_rocks = rng.int(3, 5) as usize;
    let cells = [(150.0, 160.0), (450.0, 145.0), (145.0, 450.0), (455.0, 445.0)];
    let picks = rng.sample_indices(4, n_rocks);
    let mut rocks: Vec<(f32, f32, f32)> = Vec::new();
    for &pi in &picks {
        let jx = rng.uniform_f32(-28.0, 28.0);
        let jy = rng.uniform_f32(-28.0, 28.0);
        let r = rng.uniform_f32(92.0, 136.0);
        rocks.push((cells[pi].0 + jx, cells[pi].1 + jy, r));
    }
    for &(rx, ry, rr) in &rocks {
        let lobes = rng.int(7, 12) as usize;
        let amp = rng.uniform_f32(0.08, 0.18);
        let phase = rng.uniform_f32(0.0, TAU);
        let ryf = rng.uniform_f32(0.78, 0.95);
        let pts = blob_pts(rx, ry, rr, rr * ryf, lobes, amp, phase, 56);
        fill_poly_l(&mut pm, &pts, &wash);
        let wall = rng.uniform_f32(3.0, 4.4);
        poly_l(&mut pm, &pts, wall, &ink);
        let pts2: Vec<Pt> = pts
            .iter()
            .map(|q| (lerp(rx, q.0, 0.94), lerp(ry, q.1, 0.94)))
            .collect();
        poly_l(&mut pm, &pts2, 1.3, &mutd);
        // lithic texture ticks inside the rock
        let n_t = (rr / 9.0) as usize;
        for _ in 0..n_t {
            let a = rng.uniform_f32(0.0, TAU);
            let d = rng.uniform_f32(0.2, 0.72) * rr;
            let q = pol(rx, ry, d, a);
            let ta = rng.uniform_f32(0.0, TAU);
            let tl = rng.uniform_f32(4.0, 12.0);
            let e = pol(q.0, q.1, tl, ta);
            ln(&mut pm, q.0, q.1, e.0, e.1, 1.2, &mutd);
        }
    }

    // crevice paths: the straight runs between neighbouring rock centres
    let mut clusters: Vec<(f32, f32, f32, f32)> = Vec::new(); // (x, y, dirx, diry)
    for i in 0..rocks.len() {
        for j in (i + 1)..rocks.len() {
            let dx = rocks[j].0 - rocks[i].0;
            let dy = rocks[j].1 - rocks[i].1;
            let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
            if dl < 340.0 {
                clusters.push((
                    (rocks[i].0 + rocks[j].0) * 0.5,
                    (rocks[i].1 + rocks[j].1) * 0.5,
                    dx / dl,
                    dy / dl,
                ));
            }
        }
    }
    // the central pool keeps the middle of the plate alive
    let ncx: f32 = rocks.iter().map(|r| r.0).sum::<f32>() / rocks.len() as f32;
    let ncy: f32 = rocks.iter().map(|r| r.1).sum::<f32>() / rocks.len() as f32;
    let cdir = rng.uniform_f32(0.0, TAU);
    clusters.push((
        lerp(ncx, 300.0, 0.5),
        lerp(ncy, 300.0, 0.5),
        cdir.cos(),
        cdir.sin(),
    ));

    let acc_c = rng.below(clusters.len());
    let last = clusters.len() - 1;
    for (ci, &(kx, ky, kdx, kdy)) in clusters.iter().enumerate() {
        let big = ci == last;
        let r0 = if big {
            rng.uniform_f32(15.0, 23.0)
        } else {
            rng.uniform_f32(9.0, 16.0)
        };
        let n_b = rng.int(5, 9) as usize;
        let use_acc = ci == acc_c;
        let mut r = r0;
        let reach = r0 * n_b as f32 * 0.8;
        let mut px = kx - kdx * reach * 0.5;
        let mut py = ky - kdy * reach * 0.5;
        for _ in 0..n_b {
            let jit = rng.uniform_f32(-4.0, 4.0);
            let bx = px - kdy * jit;
            let by = py + kdx * jit;
            if r > 2.8 {
                let paint: &Paint = if use_acc { &acc } else { &ink };
                scirc_l(&mut pm, bx, by, r, 1.4, paint);
                scirc_l(&mut pm, bx, by, r * 0.55, 1.2, &mutd);
            } else {
                fcirc_l(&mut pm, bx, by, r.max(0.6), &mutd);
            }
            let gap = r * rng.uniform_f32(1.5, 1.9);
            px += kdx * gap;
            py += kdy * gap;
            r *= 0.78;
        }
    }

    // foam dust along the crevices
    let n_f = rng.int(60, 100) as usize;
    for _ in 0..n_f {
        let ci = rng.below(clusters.len());
        let (kx, ky, kdx, kdy) = clusters[ci];
        let t = rng.uniform_f32(-2.2, 2.2);
        let off = rng.uniform_f32(-20.0, 20.0);
        let q = (
            kx + kdx * t * 24.0 - kdy * off,
            ky + kdy * t * 24.0 + kdx * off,
        );
        let dr = rng.uniform_f32(0.6, 1.4);
        fcirc_l(&mut pm, q.0, q.1, dr, &mutd);
    }
    pm
}

// ============================================================== SPECIES 12 ===

/// AGAVE ROSETTE — golden-angle phyllotaxis of leaf arcs radiating from
/// the center; younger inner leaves carry double edges; every leaf ends
/// in a spine; older outer leaves go thinner and quieter.
pub fn succulent(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let ink_soft = canvas::solid_a(pal.ink, 0.55);
    let mutd = canvas::solid_a(pal.muted, 0.6);
    let acc = canvas::solid(pal.accent);

    let cx = rng.uniform_f32(282.0, 318.0);
    let cy = rng.uniform_f32(282.0, 318.0);
    let n_l = rng.int(46, 64) as usize;
    let a0 = rng.uniform_f32(0.0, TAU);
    let ga = 137.508_f32.to_radians();
    let r_max = rng.uniform_f32(228.0, 252.0);
    let acc_i = rng.below(n_l);

    for i in 0..n_l {
        let t = i as f32 / n_l as f32;
        let a = a0 + ga * i as f32;
        let rl = lerp(58.0, r_max, t.sqrt());
        let base_r = 9.0 + 16.0 * t;
        let base = pol(cx, cy, base_r, a);
        let tip = pol(cx, cy, rl, a);
        let bmag = rng.uniform_f32(0.05, 0.20);
        let bsign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let rib = qpts_l(base.0, base.1, tip.0, tip.1, bmag * bsign, 14);
        let lw = lerp(2.1, 1.3, t);
        let paint: &Paint = if i == acc_i {
            &acc
        } else if t > 0.62 {
            &ink_soft
        } else {
            &ink
        };
        poly_l(&mut pm, &rib, lw, paint);

        // double edges on the younger leaves
        if t < 0.6 {
            let mut e1 = Vec::with_capacity(rib.len());
            let mut e2 = Vec::with_capacity(rib.len());
            for j in 0..rib.len() {
                let jp = (j + 1).min(rib.len() - 1);
                let jm = j.saturating_sub(1);
                let dx = rib[jp].0 - rib[jm].0;
                let dy = rib[jp].1 - rib[jm].1;
                let dl = (dx * dx + dy * dy).sqrt().max(1e-6);
                let nx = -dy / dl;
                let ny = dx / dl;
                let wdt = lerp(6.5, 2.0, t) * (1.0 - j as f32 / rib.len() as f32 * 0.6);
                e1.push((rib[j].0 + nx * wdt, rib[j].1 + ny * wdt));
                e2.push((rib[j].0 - nx * wdt, rib[j].1 - ny * wdt));
            }
            poly_l(&mut pm, &e1, 1.2, &mutd);
            poly_l(&mut pm, &e2, 1.2, &mutd);
        }

        // tip spine (+ bead on the accent leaf)
        let sp_l = rng.uniform_f32(5.0, 13.0);
        let sp = pol(tip.0, tip.1, sp_l, a);
        ln(&mut pm, tip.0, tip.1, sp.0, sp.1, 1.2, paint);
        if i == acc_i {
            fcirc_l(&mut pm, sp.0, sp.1, 1.8, &acc);
        }
    }

    // heart of the rosette
    fcirc_l(&mut pm, cx, cy, 3.5, &ink);
    let n_h = rng.int(3, 6) as usize;
    for _ in 0..n_h {
        let a = rng.uniform_f32(0.0, TAU);
        let q = pol(cx, cy, rng.uniform_f32(6.0, 12.0), a);
        fcirc_l(&mut pm, q.0, q.1, 0.9, &mutd);
    }
    pm
}

// ============================================================== SPECIES 13 ===

/// BUD BURST — nested curved husks opening from a center; each edge a
/// thin double stroke with texture ticks; the innermost form is the
/// accent; small husk specimens are catalogued at the plate corners.
pub fn bud(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let mutd = canvas::solid_a(pal.muted, 0.55);
    let acc = canvas::solid(pal.accent);
    let acc_soft = canvas::solid_a(pal.accent, 0.75);
    let wash = canvas::solid_a(pal.ink, 0.05);

    let cx = rng.uniform_f32(278.0, 322.0);
    let cy = rng.uniform_f32(272.0, 318.0);
    let n_husk = rng.int(8, 11) as usize;
    let th0 = rng.uniform_f32(0.0, TAU);
    let spread = rng.uniform_f32(0.30, 0.55);
    let s_min = rng.uniform_f32(45.0, 60.0);
    let s_max = rng.uniform_f32(235.0, 258.0);

    for j in 0..n_husk {
        let t = j as f32 / (n_husk - 1) as f32;
        let s = lerp(s_min, s_max, t.powf(1.12));
        let wobble = rng.uniform_f32(-0.07, 0.07);
        let th = th0 + j as f32 * spread + wobble;
        let open = lerp(0.95, 0.30, t);
        let edge_w = lerp(1.7, 1.3, t);
        let p_a = pol(cx, cy, s, th - open);
        let p_b = pol(cx, cy, s, th + open);
        let base = pol(cx, cy, 4.0, th);
        let bend_a = rng.uniform_f32(0.14, 0.30);
        let bend_b = rng.uniform_f32(0.14, 0.30);
        let is_inner = j == 0;
        let paint: &Paint = if is_inner { &acc } else { &ink };

        let pts_a = qpts_l(base.0, base.1, p_a.0, p_a.1, bend_a, 22);
        let pts_b = qpts_l(base.0, base.1, p_b.0, p_b.1, -bend_b, 22);
        let rim = arc_pts(cx, cy, s, th - open, th + open, 10);

        // translucent husk wash (teardrop = edge A + rim + edge B)
        let mut hull = pts_a.clone();
        hull.extend(rim.clone());
        let mut rev_b = pts_b.clone();
        rev_b.reverse();
        hull.extend(rev_b);
        fill_poly_l(&mut pm, &hull, &wash);

        // edges: thin double strokes (main + rotated echo)
        poly_l(&mut pm, &pts_a, edge_w, paint);
        poly_l(&mut pm, &pts_b, edge_w, paint);
        let echo_a = rot_about(&pts_a, cx, cy, 0.035);
        let echo_b = rot_about(&pts_b, cx, cy, -0.035);
        poly_l(&mut pm, &echo_a, 1.2, &mutd);
        poly_l(&mut pm, &echo_b, 1.2, &mutd);

        // faint dashed rim closing the husk
        dashed_poly(&mut pm, &rim, 2, 1, 1.2, &mutd);

        // husk texture ticks pointing outward along the edges
        let n_tk = 4 + (s / 45.0) as usize;
        for k in 1..n_tk {
            let idx = k * pts_a.len() / n_tk;
            let p = pts_a[idx];
            let pa = (p.1 - cy).atan2(p.0 - cx);
            let q1 = pol(p.0, p.1, 2.0, pa);
            let tl = rng.uniform_f32(3.0, 7.0);
            let q2 = pol(p.0, p.1, tl, pa);
            ln(&mut pm, q1.0, q1.1, q2.0, q2.1, 1.2, &mutd);
        }

        // innermost form: the accent core
        if is_inner {
            fill_poly_l(&mut pm, &hull, &acc_soft);
            fcirc_l(&mut pm, cx, cy, 4.0, &acc);
        }
    }

    // catalogued husk specimens at the plate corners
    let spots = [(92.0, 128.0), (508.0, 142.0), (104.0, 476.0), (506.0, 466.0)];
    let n_spec = 2 + rng.below(3);
    let spec = rng.sample_indices(4, n_spec);
    for &si in &spec {
        let (sx, sy) = spots[si];
        let n_pair = rng.int(2, 4) as usize;
        let s0 = rng.uniform_f32(14.0, 26.0);
        let sa0 = rng.uniform_f32(0.0, TAU);
        for k in 0..n_pair {
            let ss = s0 * (1.0 + k as f32 * 0.5);
            let aa = sa0 + k as f32 * 0.35;
            let open_s = 0.5;
            let q1 = pol(sx, sy, ss, aa - open_s);
            let q2 = pol(sx, sy, ss, aa + open_s);
            let bse = pol(sx, sy, 2.0, aa);
            let bend = rng.uniform_f32(0.15, 0.3);
            quad_l(&mut pm, bse.0, bse.1, q1.0, q1.1, bend, 1.3, &ink);
            quad_l(&mut pm, bse.0, bse.1, q2.0, q2.1, -bend, 1.3, &ink);
        }
        // catalogue underline tick
        let uy = sy + s0 * 1.6 + 8.0;
        ln(&mut pm, sx - 9.0, uy, sx + 9.0, uy, 1.2, &mutd);
    }
    pm
}

// ============================================================== SPECIES 14 ===

/// DANDELION CLOCK — a center disc radiating many fine pappus lines,
/// each tipped with backward barbs; seeds detach and drift away at
/// random angles, carrying their own small pappus fans.
pub fn seed_head(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let ink_soft = canvas::solid_a(pal.ink, 0.65);
    let mutd = canvas::solid_a(pal.muted, 0.55);
    let acc = canvas::solid(pal.accent);

    let cx = rng.uniform_f32(276.0, 324.0);
    let cy = rng.uniform_f32(276.0, 324.0);
    let disc_r = rng.uniform_f32(9.0, 14.0);
    let r1 = rng.uniform_f32(205.0, 248.0);
    let n_l = rng.int(95, 130) as usize;
    let a0 = rng.uniform_f32(0.0, TAU);
    let acc_i = rng.below(n_l);

    // receptacle disc + dashed accent collar
    fcirc_l(&mut pm, cx, cy, disc_r, &ink);
    scirc_l(&mut pm, cx, cy, disc_r * 2.6, 1.6, &ink);
    let n_da = rng.int(8, 13) as usize;
    for i in 0..n_da {
        let aa = TAU * i as f32 / n_da as f32;
        let arc = arc_pts(cx, cy, disc_r * 2.6, aa, aa + TAU / n_da as f32 * 0.5, 4);
        poly_l(&mut pm, &arc, 1.6, &acc);
    }

    for i in 0..n_l {
        let aj = rng.uniform_f32(-0.05, 0.05);
        let a = a0 + TAU * i as f32 / n_l as f32 + aj;
        let rr = r1 * rng.uniform_f32(0.82, 1.0);
        let p0 = pol(cx, cy, disc_r * 2.7, a);
        let p1 = pol(cx, cy, rr, a);
        let faint = rng.bernoulli(0.25);
        let paint: &Paint = if i == acc_i {
            &acc
        } else if faint {
            &ink_soft
        } else {
            &ink
        };
        ln(&mut pm, p0.0, p0.1, p1.0, p1.1, 1.2, paint);
        // tiny barbed tip
        for side in [-1.0f32, 1.0f32] {
            let ba = a + std::f32::consts::PI + side * rng.uniform_f32(0.5, 0.9);
            let bl = rng.uniform_f32(3.5, 8.0);
            let q = pol(p1.0, p1.1, bl, ba);
            ln(&mut pm, p1.0, p1.1, q.0, q.1, 1.2, paint);
        }
        // occasional pappus bristle beyond the barb
        if rng.bernoulli(0.3) {
            let pa = a + rng.uniform_f32(-0.25, 0.25);
            let pl = rng.uniform_f32(6.0, 14.0);
            let q = pol(p1.0, p1.1, pl, pa);
            ln(&mut pm, p1.0, p1.1, q.0, q.1, 1.2, &mutd);
        }
    }

    // detached seeds drifting at their own angles
    let n_s = rng.int(8, 14) as usize;
    for _ in 0..n_s {
        let a = rng.uniform_f32(0.0, TAU);
        let d = rng.uniform_f32(120.0, 285.0);
        let (sx, sy) = pol(cx, cy, d, a);
        let sa = rng.uniform_f32(0.0, TAU);
        let sl = rng.uniform_f32(8.0, 16.0);
        let e = pol(sx, sy, sl, sa);
        ln(&mut pm, sx, sy, e.0, e.1, 1.3, &ink);
        fcirc_l(&mut pm, sx, sy, 1.4, &ink);
        let n_fan = 3 + rng.below(3);
        for f in 0..n_fan {
            let fa = sa + std::f32::consts::PI + (f as f32 / n_fan as f32 - 0.5) * 1.2;
            let fl = rng.uniform_f32(5.0, 10.0);
            let q = pol(e.0, e.1, fl, fa);
            ln(&mut pm, e.0, e.1, q.0, q.1, 1.2, &mutd);
        }
    }
    pm
}

// ============================================================== SPECIES 15 ===

/// TABLE CORAL — a horizontal fan surface seen face-on: radial ribs,
/// dense branch-tip dots thickening toward the rim, heavy outer rim arcs
/// with accent dots, a holdfast at the base, marine snow above.
pub fn acropora(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let ink_soft = canvas::solid_a(pal.ink, 0.7);
    let mutd = canvas::solid_a(pal.muted, 0.5);
    let acc = canvas::solid(pal.accent);
    let wash = canvas::solid_a(pal.ink, 0.06);

    let cx = rng.uniform_f32(284.0, 316.0);
    let cy = rng.uniform_f32(466.0, 512.0);
    let r_f = rng.uniform_f32(232.0, 264.0);
    let half = rng.uniform_f32(1.22, 1.48);
    let up = -std::f32::consts::FRAC_PI_2;
    let a_lo = up - half;
    let a_hi = up + half;

    // fan wash
    let mut sector: Vec<Pt> = Vec::new();
    sector.push((cx, cy));
    sector.extend(arc_pts(cx, cy, r_f, a_lo, a_hi, 40));
    fill_poly_l(&mut pm, &sector, &wash);

    // radial ribs with a slight outward bow
    let n_rib = rng.int(11, 17) as usize;
    for i in 0..n_rib {
        let t = i as f32 / (n_rib - 1) as f32;
        let aj = rng.uniform_f32(-0.03, 0.03);
        let a = lerp(a_lo, a_hi, t) + aj;
        let rr = r_f * rng.uniform_f32(0.90, 0.995);
        let tip = pol(cx, cy, rr, a);
        let bend = rng.uniform_f32(0.03, 0.09);
        let dirsign = if a < up { -1.0 } else { 1.0 };
        let pts = qpts_l(cx, cy, tip.0, tip.1, bend * dirsign, 14);
        poly_l(&mut pm, &pts, 1.8, &ink);
    }

    // rim arcs: heavy outer + two quieter inner
    let rim = arc_pts(cx, cy, r_f, a_lo, a_hi, 48);
    poly_l(&mut pm, &rim, 2.4, &ink);
    let rim2 = arc_pts(cx, cy, r_f * 0.86, a_lo + 0.06, a_hi - 0.06, 36);
    poly_l(&mut pm, &rim2, 1.4, &mutd);
    let rim3 = arc_pts(cx, cy, r_f * 0.62, a_lo + 0.14, a_hi - 0.14, 28);
    poly_l(&mut pm, &rim3, 1.3, &mutd);

    // dense branch-tip dots, thickening toward the rim
    let n_dots = rng.int(340, 520) as usize;
    for _ in 0..n_dots {
        let a = rng.uniform_f32(a_lo, a_hi);
        let t = rng.f64().powf(0.55) as f32;
        let r = r_f * (0.30 + 0.70 * t);
        let q = pol(cx, cy, r, a);
        let dr = rng.uniform_f32(0.6, 1.6);
        let use_acc = rng.bernoulli(0.04);
        let paint: &Paint = if use_acc { &acc } else { &ink_soft };
        fcirc_l(&mut pm, q.0, q.1, dr, paint);
    }

    // rim accent dots along the outer arc
    let n_acc = rng.int(40, 64) as usize;
    for _ in 0..n_acc {
        let a = rng.uniform_f32(a_lo, a_hi);
        let q = pol(cx, cy, r_f + rng.uniform_f32(2.0, 10.0), a);
        let dr = rng.uniform_f32(1.0, 2.0);
        fcirc_l(&mut pm, q.0, q.1, dr, &acc);
    }

    // interstitial branch ticks
    let n_tk = rng.int(90, 150) as usize;
    for _ in 0..n_tk {
        let a = rng.uniform_f32(a_lo, a_hi);
        let r = r_f * rng.uniform_f32(0.30, 0.94);
        let q = pol(cx, cy, r, a);
        let pa = a + std::f32::consts::FRAC_PI_2;
        let tl = rng.uniform_f32(4.0, 10.0);
        let e = pol(q.0, q.1, tl, pa);
        ln(&mut pm, q.0, q.1, e.0, e.1, 1.2, &mutd);
    }

    // holdfast at the fan base
    let hf = rng.uniform_f32(5.0, 9.0);
    fcirc_l(&mut pm, cx, cy, hf, &ink);
    let n_h = 3 + rng.below(3);
    for k in 0..n_h {
        let a = up + std::f32::consts::PI + (k as f32 - 1.0) * 0.4;
        let hl = rng.uniform_f32(8.0, 16.0);
        let q = pol(cx, cy, hl, a);
        ln(&mut pm, cx, cy, q.0, q.1, 1.6, &ink);
    }

    // marine snow above the fan keeps the upper plate alive
    let n_snow = rng.int(40, 70) as usize;
    let snow_hi = (cy - r_f).max(90.0) + 30.0;
    for _ in 0..n_snow {
        let sx = rng.uniform_f32(60.0, 540.0);
        let sy = rng.uniform_f32(40.0, snow_hi);
        let dr = rng.uniform_f32(0.6, 1.4);
        fcirc_l(&mut pm, sx, sy, dr, &mutd);
    }
    pm
}

// ================================================================== DEFS ===

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "neuron",
        label: "NEURON ARBOR - DENDRITIC SPINES",
        families: &["plum", "indigo", "abyss"],
        draw: neuron,
    },
    EngineDef {
        name: "lichen_map",
        label: "LICHEN COLONIES - CRUSTOSE RIMS",
        families: &["moss", "rye", "bone"],
        draw: lichen_map,
    },
    EngineDef {
        name: "worm_burrow",
        label: "TRACE FOSSIL - MEANDERING BURROW",
        families: &["rye", "sepia"],
        draw: worm_burrow,
    },
    EngineDef {
        name: "crystal_garden",
        label: "CRYSTAL GARDEN - BLOOMING SALTS",
        families: &["carnelian", "salt", "oxblood"],
        draw: crystal_garden,
    },
    EngineDef {
        name: "banyan",
        label: "BANYAN CANOPY - AERIAL ROOTS",
        families: &["forest", "sepia"],
        draw: banyan,
    },
    EngineDef {
        name: "palm_crown",
        label: "PALM CROWN - RADIATING FRONDS",
        families: &["forest", "meadow"],
        draw: palm_crown,
    },
    EngineDef {
        name: "moss_cushion",
        label: "MOSS CUSHION - BRYOPHYTE MOUND",
        families: &["moss", "forest"],
        draw: moss_cushion,
    },
    EngineDef {
        name: "pollen",
        label: "POLLEN GRAIN - SPINY EXINE",
        families: &["rye", "sakura"],
        draw: pollen,
    },
    EngineDef {
        name: "spore_print",
        label: "SPORE PRINT - GILL RADIAL",
        families: &["sepia", "night"],
        draw: spore_print,
    },
    EngineDef {
        name: "toadstool",
        label: "FAIRY RING - BASIDIOCARP CIRCLE",
        families: &["meadow", "oxblood"],
        draw: toadstool,
    },
    EngineDef {
        name: "tide_pool",
        label: "TIDE POOL FOAM - TRAPPED BUBBLES",
        families: &["glacier", "salt"],
        draw: tide_pool,
    },
    EngineDef {
        name: "succulent",
        label: "AGAVE ROSETTE - SPIRAL PHYLLOTAXIS",
        families: &["forest", "moss"],
        draw: succulent,
    },
    EngineDef {
        name: "bud",
        label: "BUD BURST - CATALOGUED HUSKS",
        families: &["sakura", "plum"],
        draw: bud,
    },
    EngineDef {
        name: "seed_head",
        label: "DANDELION CLOCK - PAPPUS RADIATION",
        families: &["bone", "ivory"],
        draw: seed_head,
    },
    EngineDef {
        name: "acropora",
        label: "TABLE CORAL - HORIZONTAL FAN",
        families: &["oxblood", "night", "salt"],
        draw: acropora,
    },
];

// ================================================================= TESTS ===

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
        assert_eq!(DEFS.len(), 15, "must contribute exactly 15 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
