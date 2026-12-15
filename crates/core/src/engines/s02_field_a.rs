//! SCHOOL S02 — FIELD (slice A): fifteen design species.
//!
//! Design language: the physics field notebook — quiet specimen plates of
//! continuous media.  Each species renders one classical field phenomenon
//! as ink on paper: superposed wavefront rings that darken where they
//! interfere; the wandering double curves of a light-pool caustic net;
//! schlieren streaks whose length follows the gradient of a noise field;
//! isotherms nested around hot and cold poles; a Rosensweig spike
//! corona; magnetic arcades rising off a photosphere line; torus
//! cross-sections of drifting vortex rings; Taylor-Couette band
//! instabilities; Rayleigh-Benard convection cells; the thick bicontinuous
//! meander of spinodal decomposition; the parallel colour bands of a soap
//! film, one torn; a Fickian dye plume stippled along an fBm wind;
//! settling strata with heavy seams and pebble dashes; rows of
//! flat-bottomed cloud lumps; and evenly spaced gravity-wave arc trains
//! with crest dots.  Shared conventions: logical 600x600 coordinates
//! scaled 2x on draw; primary marks at least 1.2 logical px wide at
//! alpha >= 0.5, washes in the faint band; compositions fill the plate
//! with 2..50% ink; no letters or glyphs anywhere; every species draws
//! at least three parameters from the seed; nothing panics, no unsafe.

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

/// Quadratic "arc3" curve in logical units (rad bows away from chord).
fn qq(
    pm: &mut Pixmap,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    rad: f32,
    w: f32,
    p: &Paint<'static>,
) {
    canvas::stroke_quad_curve(pm, s2(x0), s2(y0), s2(x1), s2(y1), rad, s2(w), p);
}

/// Stroke a batch of independent segments `(x0, y0, x1, y1)` in ONE path
/// (marching-squares contour output, tick fields, dash fields).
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

/// Fill a batch of circles `(x, y, r)` in ONE path (dot clouds).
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

/// Map marching-squares segments from grid coordinates to the logical
/// art square (grid 0..w-1 spans 30..570).
fn map_segs(segs: &[(f32, f32, f32, f32)], w: usize, h: usize) -> Vec<(f32, f32, f32, f32)> {
    let sx = 540.0 / (w.max(2) - 1) as f32;
    let sy = 540.0 / (h.max(2) - 1) as f32;
    segs.iter()
        .map(|&(a, b, c, d)| (30.0 + a * sx, 30.0 + b * sy, 30.0 + c * sx, 30.0 + d * sy))
        .collect()
}

/// Distorted closed ellipse ring: centre, radii, tilt, two harmonic
/// wobbles `(frequency, phase, amplitude)`, n sample points.
fn harm_ring(
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    tilt: f32,
    m2: f32,
    p2: f32,
    a2: f32,
    m3: f32,
    p3: f32,
    a3: f32,
    n: usize,
) -> Vec<Pt> {
    let n = n.max(12);
    let (st, ct) = (tilt.sin(), tilt.cos());
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let th = TAU_F * i as f32 / n as f32;
        let d = 1.0 + a2 * (m2 * th + p2).sin() + a3 * (m3 * th + p3).sin();
        let ex = rx * d * th.cos();
        let ey = ry * d * th.sin();
        pts.push((cx + ex * ct - ey * st, cy + ex * st + ey * ct));
    }
    pts
}

// ---------------------------------------------------------------------------
// species 1 — interference ripples: 3-6 point sources emit concentric thin
// rings; overlapping zones darken by alpha stacking; spacing per source.
// ---------------------------------------------------------------------------

pub fn ripples(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived source count, base spacing, ring weight, accent
    let nsrc = rng.int(3, 7).max(3) as usize; // 3..6 sources
    let gap0 = rng.uniform_f32(19.0, 27.0); // base ring spacing
    let rw = rng.uniform_f32(1.25, 1.7); // ring weight
    let acc_idx = rng.below(nsrc);
    let mut srcs: Vec<(f32, f32, f32, f32)> = Vec::with_capacity(nsrc);
    for i in 0..nsrc {
        let ang = TAU_F * i as f32 / nsrc as f32 + rng.uniform_f32(-0.45, 0.45);
        let rad = rng.uniform_f32(100.0, 205.0);
        let mx = rng.uniform_f32(0.72, 1.32); // per-source spacing multiplier
        let al = rng.uniform_f32(0.52, 0.64); // per-source base alpha
        srcs.push((
            300.0 + rad * ang.cos(),
            300.0 + rad * ang.sin(),
            gap0 * mx,
            al,
        ));
    }
    for (si, &(sx, sy, gap, al)) in srcs.iter().enumerate() {
        let far = [(30.0, 30.0), (570.0, 30.0), (30.0, 570.0), (570.0, 570.0)]
            .iter()
            .map(|&(px, py)| ((px - sx).powi(2) + (py - sy).powi(2)).sqrt())
            .fold(0.0f32, f32::max);
        let rmax = far + 8.0;
        let mut r = gap;
        while r <= rmax {
            let a = (al * (1.0 - 0.30 * r / rmax)).max(0.5);
            let paint = if si == acc_idx {
                canvas::solid_a(pal.accent, a)
            } else {
                canvas::solid_a(pal.ink, a)
            };
            sc(&mut pm, sx, sy, r, rw, &paint);
            r += gap;
        }
        // the point source itself
        let core = canvas::solid_a(pal.accent, 0.75);
        fc(&mut pm, sx, sy, 2.4, &core);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 2 — light-pool caustics: a wandering double-line curve network;
// rows bunch and fan like ray envelopes; occasional accent curve.
// ---------------------------------------------------------------------------

pub fn caustics(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived row count, twin offset, wave scales, bunching
    let nrows = rng.int(26, 35) as usize;
    let twin = rng.uniform_f32(2.0, 3.2); // double-line separation
    let amp0 = rng.uniform_f32(7.5, 15.0);
    let bf = rng.uniform_f32(0.14, 0.30); // row-bunching frequency
    let bph = rng.uniform_f32(0.0, TAU_F);
    let acc_a = rng.below(nrows);
    let acc_b = rng.below(nrows);
    let ink = canvas::solid_a(pal.ink, 0.6);
    let twin_p = canvas::solid_a(pal.muted, 0.5);
    let accent = canvas::solid_a(pal.accent, 0.62);

    let mut rows: Vec<(f32, f32, f32, f32, f32, f32, f32)> = Vec::with_capacity(nrows);
    for j in 0..nrows {
        let t = j as f32 / (nrows as f32 - 1.0).max(1.0);
        // envelope displacement: rows periodically bunch (caustic folds)
        let bunch = 9.0 * (TAU_F * bf * j as f32 + bph).sin()
            + 5.0 * (TAU_F * 0.09 * j as f32 + bph * 1.7).sin();
        let yb = 44.0 + 512.0 * t + bunch;
        let a = amp0 * rng.uniform_f32(0.55, 1.0);
        let c1 = rng.uniform_f32(1.6, 3.4);
        let p1 = rng.uniform_f32(0.0, TAU_F);
        let b = rng.uniform_f32(1.8, 4.5);
        let c2 = rng.uniform_f32(4.6, 8.5);
        let p2 = rng.uniform_f32(0.0, TAU_F);
        rows.push((yb, a, c1, p1, b, c2, p2));
    }
    for (j, &(yb, a, c1, p1, b, c2, p2)) in rows.iter().enumerate() {
        let mut pts: Vec<Pt> = Vec::with_capacity(91);
        let mut twin_pts: Vec<Pt> = Vec::with_capacity(91);
        for s in 0..91 {
            let x = 30.0 + 540.0 * s as f32 / 90.0;
            let u = TAU_F * (x - 30.0) / 540.0;
            // amplitude swells mid-pool: the light pool envelope
            let env = 0.55 + 0.45 * (PI_F * (x - 30.0) / 540.0).sin();
            let y = yb + a * env * (c1 * u + p1).sin() + b * (c2 * u + p2).sin();
            pts.push((x, y));
            twin_pts.push((x, y + twin));
        }
        let is_acc = j == acc_a || j == acc_b;
        let (mp, tp) = if is_acc { (&accent, &accent) } else { (&ink, &twin_p) };
        pl(&mut pm, &pts, 1.3, mp);
        pl(&mut pm, &twin_pts, 1.2, tp);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 3 — schlieren imaging: short horizontal strokes whose length and
// weight follow the gradient of an fBm field; dense where the field tilts.
// ---------------------------------------------------------------------------

pub fn schlieren(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived field, gain, raster step, skip threshold
    let gsz = 168usize;
    let field = canvas::fbm(rng, gsz, 4, 4);
    let gain = rng.uniform_f32(55.0, 110.0);
    let step = rng.uniform_f32(7.4, 8.8);
    let skip_t = rng.uniform_f32(0.10, 0.18);
    let jit = rng.uniform_f32(0.6, 1.6);
    let p_light = canvas::solid_a(pal.ink, 0.5);
    let p_med = canvas::solid_a(pal.ink, 0.62);
    let p_heavy = canvas::solid_a(pal.ink, 0.75);
    let p_accent = canvas::solid_a(pal.accent, 0.72);

    let inv = (gsz - 1) as f32 / 540.0;
    let eps = 3.4 * inv; // sample offset in grid units
    let mut b_light: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut b_med: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut b_heavy: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut b_acc: Vec<(f32, f32, f32, f32)> = Vec::new();

    let mut x = 34.0;
    while x <= 566.0 {
        let mut y = 34.0;
        while y <= 566.0 {
            let gx = (x - 30.0) * inv;
            let gy = (y - 30.0) * inv;
            let hx = canvas::sample_bilinear(&field, gsz, gsz, gx + eps, gy)
                - canvas::sample_bilinear(&field, gsz, gsz, gx - eps, gy);
            let hy = canvas::sample_bilinear(&field, gsz, gsz, gx, gy + eps)
                - canvas::sample_bilinear(&field, gsz, gsz, gx, gy - eps);
            let gmag = (hx * hx + hy * hy).sqrt() / (2.0 * 3.4);
            let t = cn(gmag * gain, 0.0, 1.0);
            if t >= skip_t {
                let len = 2.5 + 15.5 * t;
                let jv = rng.uniform_f32(-jit, jit);
                let seg = (x - len * 0.5, y + jv, x + len * 0.5, y + jv);
                let acc = rng.bernoulli(0.012);
                if acc {
                    b_acc.push(seg);
                } else if t < 0.45 {
                    b_light.push(seg);
                } else if t < 0.75 {
                    b_med.push(seg);
                } else {
                    b_heavy.push(seg);
                }
            }
            y += step;
        }
        x += step;
    }
    seg_batch(&mut pm, &b_light, 1.2, &p_light);
    seg_batch(&mut pm, &b_med, 1.6, &p_med);
    seg_batch(&mut pm, &b_heavy, 2.1, &p_heavy);
    seg_batch(&mut pm, &b_acc, 2.2, &p_accent);
    pm
}

// ---------------------------------------------------------------------------
// species 4 — thermal isotherms: nested closed iso-lines of a warped fBm
// around 3-5 hot/cold poles; the innermost hot ring is the accent.
// ---------------------------------------------------------------------------

pub fn thermal(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived pole count, warp strength, pole placement
    let gsz = 176usize;
    let npoles = rng.int(3, 6).max(3) as usize;
    let warp = rng.uniform_f32(0.35, 0.7);
    let wf = canvas::fbm(rng, gsz, 4, 4);
    let mut poles: Vec<(f32, f32, f32, f32)> = Vec::with_capacity(npoles);
    for i in 0..npoles {
        let ang = TAU_F * i as f32 / npoles as f32 + rng.uniform_f32(-0.4, 0.4);
        let rad = rng.uniform_f32(0.20, 0.38) * gsz as f32;
        let sg = rng.uniform_f32(0.34, 0.60) * gsz as f32;
        let sign = if i % 2 == 0 {
            1.0
        } else {
            -rng.uniform_f32(0.7, 1.0)
        };
        poles.push((
            gsz as f32 * 0.5 + rad * ang.cos(),
            gsz as f32 * 0.5 + rad * ang.sin(),
            sg,
            sign,
        ));
    }
    let mut field = vec![0.0f32; gsz * gsz];
    for j in 0..gsz {
        for i in 0..gsz {
            let (x, y) = (i as f32, j as f32);
            let mut v = 0.0f32;
            for &(px, py, sg, s) in &poles {
                let d2 = (x - px).powi(2) + (y - py).powi(2);
                v += s * (-(d2 / (2.0 * sg * sg))).exp();
            }
            field[j * gsz + i] = v + warp * (wf[j * gsz + i] - 0.5);
        }
    }
    let qs = [0.10, 0.22, 0.36, 0.50, 0.64, 0.78, 0.88];
    let levels = canvas::contour_levels(&field, &qs);
    let ink = canvas::solid_a(pal.ink, 0.75);
    let accent = canvas::solid_a(pal.accent, 0.85);
    let nl = levels.len();
    for (li, &lv) in levels.iter().enumerate() {
        let segs = canvas::contour_segments(&field, gsz, gsz, lv);
        let m = map_segs(&segs, gsz, gsz);
        if li + 1 == nl {
            // innermost ring around the hot poles: the accent
            seg_batch(&mut pm, &m, 2.1, &accent);
        } else {
            seg_batch(&mut pm, &m, 1.6, &ink);
        }
    }
    // small + marks at the pole positions (instrument registration)
    let sc_grid = 540.0 / (gsz - 1) as f32;
    let mut ticks: Vec<(f32, f32, f32, f32)> = Vec::new();
    for &(px, py, _, _) in &poles {
        let lx = 30.0 + px * sc_grid;
        let ly = 30.0 + py * sc_grid;
        ticks.push((lx - 5.0, ly, lx + 5.0, ly));
        ticks.push((lx, ly - 5.0, lx, ly + 5.0));
    }
    seg_batch(&mut pm, &ticks, 1.2, &ink);
    pm
}

// ---------------------------------------------------------------------------
// species 5 — ferrofluid spikes: a radial field of thin isosceles
// triangles pointing outward, heights from fBm, base dots on the pool rim.
// ---------------------------------------------------------------------------

pub fn ferrofluid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived pool radius, spike count, height gain
    let hsz = 64usize;
    let hf = canvas::fbm(rng, hsz, 4, 4);
    let r0 = rng.uniform_f32(50.0, 64.0);
    let nspikes = rng.int(96, 140) as usize;
    let hgain = rng.uniform_f32(105.0, 150.0);
    let ph3 = rng.uniform_f32(0.0, TAU_F);
    let nacc = rng.int(3, 6) as usize;
    let acc_set = rng.sample_indices(nspikes, nacc);

    let ink_p = canvas::solid_a(pal.ink, 0.62);
    let accent_p = canvas::solid_a(pal.accent, 0.7);
    let pool = canvas::solid_a(pal.ink, 0.1);
    let rim = canvas::solid_a(pal.ink, 0.7);

    // the pool: faint wash, thin rim
    fc(&mut pm, 300.0, 300.0, r0 - 3.0, &pool);
    sc(&mut pm, 300.0, 300.0, r0, 1.5, &rim);

    let mut pb = PathBuilder::new();
    let mut pb_acc = PathBuilder::new();
    let mut dots: Vec<(f32, f32, f32)> = Vec::with_capacity(nspikes);
    let mut acc_dots: Vec<(f32, f32, f32)> = Vec::new();
    for k in 0..nspikes {
        let a = TAU_F * k as f32 / nspikes as f32 + rng.uniform_f32(-0.006, 0.006);
        let (ca, sa) = (a.cos(), a.sin());
        let val = canvas::sample_bilinear(
            &hf,
            hsz,
            hsz,
            32.0 + 29.0 * ca,
            32.0 + 29.0 * sa,
        )
        .clamp(0.0, 1.0);
        let h = (44.0 + hgain * val + 14.0 * (3.0 * a + ph3).sin()).min(268.0 - r0).max(22.0);
        let bw = 3.0 + 3.0 * val;
        // isosceles triangle: base on the pool rim, tip outward
        let bx = 300.0 + r0 * ca;
        let by = 300.0 + r0 * sa;
        let tx = 300.0 + (r0 + h) * ca;
        let ty = 300.0 + (r0 + h) * sa;
        let (nx, ny) = (-sa, ca);
        let p0 = (bx + bw * nx, by + bw * ny);
        let p2 = (bx - bw * nx, by - bw * ny);
        let target = if acc_set.contains(&k) { &mut pb_acc } else { &mut pb };
        target.move_to(s2(p0.0), s2(p0.1));
        target.line_to(s2(tx), s2(ty));
        target.line_to(s2(p2.0), s2(p2.1));
        target.close();
        let dr = 1.4 + 1.1 * val;
        if acc_set.contains(&k) {
            acc_dots.push((bx, by, dr));
        } else {
            dots.push((bx, by, dr));
        }
    }
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, &ink_p, FillRule::Winding, Transform::identity(), None);
    }
    if let Some(path) = pb_acc.finish() {
        pm.fill_path(&path, &accent_p, FillRule::Winding, Transform::identity(), None);
    }
    let dot_p = canvas::solid_a(pal.ink, 0.72);
    dot_batch(&mut pm, &dots, &dot_p);
    dot_batch(&mut pm, &acc_dots, &accent_p);
    pm
}

// ---------------------------------------------------------------------------
// species 6 — coronal loops: bezier arcs rising off a bottom surface line
// and back down; nested arcade groups, thin ink pairs, few accent arcs.
// ---------------------------------------------------------------------------

pub fn corona(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived surface height and wobble, arcade placement
    let ys = rng.uniform_f32(424.0, 468.0);
    let sa = rng.uniform_f32(3.0, 6.5);
    let sw = rng.uniform_f32(0.8, 1.7);
    let sp = rng.uniform_f32(0.0, TAU_F);
    let ngroups = rng.int(4, 7).max(4) as usize;
    let acc_group = rng.below(ngroups);
    let twin = rng.uniform_f32(3.5, 5.5);
    let hatch_step = rng.uniform_f32(6.5, 10.0);

    let ink = canvas::solid_a(pal.ink, 0.62);
    let ghost = canvas::solid_a(pal.muted, 0.5);
    let heavy = canvas::solid_a(pal.ink, 0.8);
    let accent = canvas::solid_a(pal.accent, 0.72);
    let hatch_p = canvas::solid_a(pal.muted, 0.5);

    let surf = |x: f32| -> f32 {
        let u = TAU_F * (x - 30.0) / 540.0;
        ys + sa * (sw * u + sp).sin() + 2.2 * (2.6 * sw * u + sp * 1.7).sin()
    };

    // --- the photospheric surface, drawn as a double line
    let mut spts: Vec<Pt> = Vec::with_capacity(71);
    for s in 0..71 {
        let x = 30.0 + 540.0 * s as f32 / 70.0;
        spts.push((x, surf(x)));
    }
    pl(&mut pm, &spts, 1.8, &heavy);
    let spts2: Vec<Pt> = spts.iter().map(|&(x, y)| (x, y + 6.5)).collect();
    pl(&mut pm, &spts2, 1.2, &ghost);

    // --- nested magnetic arcades along the surface
    let mut ticks: Vec<(f32, f32, f32, f32)> = Vec::new();
    for g in 0..ngroups {
        let gspread = 444.0 / (ngroups as f32 - 1.0).max(1.0);
        let gj = rng.uniform_f32(-16.0, 16.0);
        let gc = 78.0 + gspread * g as f32 + gj;
        let m = rng.int(9, 15) as usize;
        let wmax = rng.uniform_f32(160.0, 300.0);
        let wmin = wmax * rng.uniform_f32(0.2, 0.33);
        let hmax = rng.uniform_f32(195.0, 275.0);
        let hmin = hmax * rng.uniform_f32(0.24, 0.4);
        let jx = rng.uniform_f32(1.0, 4.0);
        for i in 0..m {
            let t = i as f32 / (m as f32 - 1.0).max(1.0);
            let w = lerp(wmin, wmax, t);
            let apex = lerp(hmin, hmax, t.powf(1.12));
            let d0 = rng.uniform_f32(-jx, jx);
            let d1 = rng.uniform_f32(-jx, jx);
            let x0 = gc - w * 0.5 + d0;
            let x1 = gc + w * 0.5 + d1;
            let y0 = surf(x0);
            let y1 = surf(x1);
            let chord = (x1 - x0).max(1.0);
            let rad = -2.0 * apex / chord;
            let rad2 = -2.0 * (apex - twin).max(12.0) / chord;
            let is_acc = g == acc_group && i + 2 >= m;
            let paint = if is_acc { &accent } else { &ink };
            qq(&mut pm, x0, y0, x1, y1, rad, 1.3, paint);
            qq(&mut pm, x0, y0, x1, y1, rad2, 1.2, &ghost);
        }
        // footpoint ticks at the arcade ends
        let fx0 = gc - wmax * 0.52;
        let fx1 = gc + wmax * 0.52;
        ticks.push((fx0, surf(fx0), fx0, surf(fx0) - 9.0));
        ticks.push((fx1, surf(fx1), fx1, surf(fx1) - 9.0));
    }
    seg_batch(&mut pm, &ticks, 1.4, &ink);

    // --- photosphere hatching below the surface line
    let mut hatch: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut hx = 34.0;
    while hx < 566.0 {
        let hl = rng.uniform_f32(4.0, 9.0);
        let base = surf(hx) + 9.0;
        hatch.push((hx, base, hx, base + hl));
        hx += hatch_step;
    }
    seg_batch(&mut pm, &hatch, 1.2, &hatch_p);
    pm
}

// ---------------------------------------------------------------------------
// species 7 — vortex rings: nested distorted elliptical rings drifting
// up-right along a wandering path; stroke-only, thickness decreasing with
// age; trailing eddies over the full plate.
// ---------------------------------------------------------------------------

pub fn smoke_ring(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived drift path, instance count, sizes
    let px0 = rng.uniform_f32(160.0, 205.0);
    let py0 = rng.uniform_f32(405.0, 445.0);
    let px1 = rng.uniform_f32(395.0, 445.0);
    let py1 = rng.uniform_f32(155.0, 195.0);
    let wander = rng.uniform_f32(12.0, 24.0);
    let wph = rng.uniform_f32(0.0, TAU_F);
    let ninst = rng.int(5, 8).max(5) as usize;
    let base_size = rng.uniform_f32(100.0, 125.0);
    let neddy = rng.int(18, 30) as usize;

    let ddx = px1 - px0;
    let ddy = py1 - py0;
    let plen = (ddx * ddx + ddy * ddy).sqrt().max(1.0);
    let (ux, uy) = (ddx / plen, ddy / plen);
    let (qx, qy) = (-uy, ux); // path normal

    let center = |t: f32| -> (f32, f32) {
        let w1 = wander * (TAU_F * 1.5 * t + wph).sin();
        let w2 = 0.5 * wander * (TAU_F * 0.7 * t + wph * 2.3).sin();
        let off = w1 + w2;
        (px0 + ddx * t + qx * off, py0 + ddy * t + qy * off)
    };

    for i in 0..ninst {
        let t0 = i as f32 / (ninst as f32 - 1.0).max(1.0);
        let tj = rng.uniform_f32(-0.02, 0.02);
        let t = cn(t0 + tj, 0.0, 1.0);
        // age grows along the drift: older rings are larger, strokes thin
        let size = base_size * (1.30 - 0.55 * t);
        let w_inst = (1.1 + 1.5 * t).max(1.2);
        let alpha = 0.5 + 0.16 * t;
        let nr = rng.int(4, 8).max(4) as usize;
        let tilt = (-ddy).atan2(ddx) + rng.uniform_f32(-0.35, 0.35);
        let m2 = rng.uniform_f32(1.6, 2.8);
        let p2 = rng.uniform_f32(0.0, TAU_F);
        let m3 = rng.uniform_f32(3.0, 5.0);
        let p3 = rng.uniform_f32(0.0, TAU_F);
        let (cx, cy) = center(t);
        let paint = canvas::solid_a(pal.ink, alpha);
        for r in 0..nr {
            let s = 0.42 + 0.78 * r as f32 / (nr as f32 - 1.0).max(1.0);
            let rx = size * s;
            let ry = rx * 0.6;
            let w_ring = (w_inst * (1.35 - 0.62 * r as f32 / (nr as f32 - 1.0).max(1.0))).max(1.2);
            let pts = harm_ring(cx, cy, rx, ry, tilt, m2, p2, 0.07, m3, p3, 0.05, 64);
            pl(&mut pm, &pts, w_ring, &paint);
        }
    }

    // --- trailing eddies along the wake
    let eddy_p = canvas::solid_a(pal.ink, 0.5);
    let eddy_acc = canvas::solid_a(pal.accent, 0.6);
    let nacc = rng.int(2, 5) as usize;
    let acc_edd = rng.sample_indices(neddy, nacc);
    for e in 0..neddy {
        let te = rng.uniform_f32(0.0, 0.85);
        let side = rng.uniform_f32(18.0, 55.0);
        let along = rng.uniform_f32(-24.0, 24.0);
        let (bx, by) = center(te);
        let ex = bx + qx * side + ux * along;
        let ey = by + qy * side + uy * along;
        let er = rng.uniform_f32(4.0, 14.0);
        let paint = if acc_edd.contains(&e) { &eddy_acc } else { &eddy_p };
        sc(&mut pm, ex, ey, er, 1.2, paint);
    }

    // --- faint wind dashes along the drift path
    let dash_p = canvas::solid_a(pal.muted, 0.5);
    let mut dashes: Vec<(f32, f32, f32, f32)> = Vec::new();
    for _ in 0..34 {
        let td = rng.uniform_f32(0.02, 0.98);
        let side = rng.uniform_f32(-34.0, 34.0);
        let dl = rng.uniform_f32(10.0, 20.0);
        let (bx, by) = center(td);
        let x = bx + qx * side;
        let y = by + qy * side;
        dashes.push((x - ux * dl * 0.5, y - uy * dl * 0.5, x + ux * dl * 0.5, y + uy * dl * 0.5));
    }
    seg_batch(&mut pm, &dashes, 1.2, &dash_p);
    pm
}

// ---------------------------------------------------------------------------
// species 8 — Taylor-Couette flow: horizontal wavy streak bands stacked
// vertically; each band a phase-shifted sine trace doubled with a ghost.
// ---------------------------------------------------------------------------

pub fn taylor_couette(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived band count, phase cascade, amplitudes
    let nb = rng.int(16, 23) as usize;
    let ph0 = rng.uniform_f32(0.0, TAU_F);
    let dphi = rng.uniform_f32(-0.85, 0.85);
    let wphi = rng.uniform_f32(0.0, TAU_F);
    let ghost_off = rng.uniform_f32(4.5, 6.5);
    let ink = canvas::solid_a(pal.ink, 0.7);
    let ghost = canvas::solid_a(pal.muted, 0.5);

    let mut bands: Vec<(f32, f32, f32, f32, f32, f32, f32, f32)> = Vec::with_capacity(nb);
    for j in 0..nb {
        let t = j as f32 / (nb as f32 - 1.0).max(1.0);
        let yj = rng.uniform_f32(-6.0, 6.0);
        let yb = 44.0 + 520.0 * t + yj;
        let a = rng.uniform_f32(4.0, 13.0);
        let cyc = rng.uniform_f32(2.2, 4.2);
        let ph = ph0 + j as f32 * dphi;
        let b = rng.uniform_f32(1.5, 4.0);
        let cyc2 = rng.uniform_f32(5.5, 9.0);
        let w = 1.5 + 0.9 * (0.5 + 0.5 * (j as f32 * 0.7 + wphi).sin());
        bands.push((yb, a, cyc, ph, b, cyc2, ph * 1.3, w));
    }
    for &(yb, a, cyc, ph, b, cyc2, ph2, w) in &bands {
        let mut pts: Vec<Pt> = Vec::with_capacity(79);
        for s in 0..79 {
            let x = 30.0 + 540.0 * s as f32 / 78.0;
            let u = TAU_F * (x - 30.0) / 540.0;
            let y = yb + a * (cyc * u + ph).sin() + b * (cyc2 * u + ph2).sin();
            pts.push((x, y));
        }
        pl(&mut pm, &pts, w, &ink);
        let gpts: Vec<Pt> = pts.iter().map(|&(x, y)| (x, y + ghost_off)).collect();
        pl(&mut pm, &gpts, 1.2, &ghost);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 9 — Rayleigh-Benard cells: soft contour cells from a blurred
// noise field (quantile levels, doubled rims); an accent dot at the centre
// of each cell; a faint stipple wash inside the hot cells.
// ---------------------------------------------------------------------------

pub fn rayleigh_benard(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived field softness, level set, stipple rate
    let gsz = 172usize;
    let f0 = canvas::fbm(rng, gsz, 3, 3);
    let f1 = canvas::box_blur3(&f0, gsz, gsz);
    let f = canvas::box_blur3(&f1, gsz, gsz);
    let rim_off = rng.uniform_f32(2.0, 3.2);
    let ink = canvas::solid_a(pal.ink, 0.6);
    let accent = canvas::solid_a(pal.accent, 0.78);
    let wash = canvas::solid_a(pal.ink, 0.12);

    let qs = [0.22, 0.34, 0.46, 0.58, 0.70];
    let levels = canvas::contour_levels(&f, &qs);
    for &lv in &levels {
        let segs = canvas::contour_segments(&f, gsz, gsz, lv);
        let m = map_segs(&segs, gsz, gsz);
        seg_batch(&mut pm, &m, 1.4, &ink);
        // the soft echo of each rim
        let mut echo = m.clone();
        for s in echo.iter_mut() {
            s.1 += rim_off;
            s.3 += rim_off;
        }
        seg_batch(&mut pm, &echo, 1.2, &ink);
    }

    // --- cell centres: local maxima of the blurred field, well separated
    let mut cands: Vec<(f32, f32, f32)> = Vec::new(); // (value, gi, gj)
    for j in (7..gsz.saturating_sub(7)).step_by(5) {
        for i in (7..gsz.saturating_sub(7)).step_by(5) {
            let v = f[j * gsz + i];
            let mut ismax = true;
            'w: for dj in -7i32..=7 {
                for di in -7i32..=7 {
                    if di == 0 && dj == 0 {
                        continue;
                    }
                    let jj = (j as i32 + dj).clamp(0, gsz as i32 - 1) as usize;
                    let ii = (i as i32 + di).clamp(0, gsz as i32 - 1) as usize;
                    if f[jj * gsz + ii] > v {
                        ismax = false;
                        break 'w;
                    }
                }
            }
            if ismax {
                cands.push((v, i as f32, j as f32));
            }
        }
    }
    cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut kept: Vec<(f32, f32)> = Vec::new();
    for &(_v, gi, gj) in &cands {
        if kept.len() >= 22 {
            break;
        }
        let ok = kept
            .iter()
            .all(|&(ki, kj)| ((ki - gi).powi(2) + (kj - gj).powi(2)).sqrt() >= 16.0);
        if ok {
            kept.push((gi, gj));
        }
    }
    let sc_grid = 540.0 / (gsz - 1) as f32;
    let mut cdots: Vec<(f32, f32, f32)> = Vec::with_capacity(kept.len());
    for &(gi, gj) in &kept {
        cdots.push((30.0 + gi * sc_grid, 30.0 + gj * sc_grid, 2.2));
    }
    dot_batch(&mut pm, &cdots, &accent);

    // --- faint stipple wash inside the hot cells
    let lv_hi = canvas::quantile(&f, 0.62);
    let mut washdots: Vec<(f32, f32, f32)> = Vec::new();
    for j in (0..gsz).step_by(4) {
        for i in (0..gsz).step_by(4) {
            if f[j * gsz + i] > lv_hi {
                washdots.push((30.0 + i as f32 * sc_grid, 30.0 + j as f32 * sc_grid, 3.0));
            }
        }
    }
    dot_batch(&mut pm, &washdots, &wash);
    pm
}

// ---------------------------------------------------------------------------
// species 10 — spinodal decomposition: the boundary meander of a
// thresholded fBm (bicontinuous phases) in thick ink, plus a faint
// second-threshold ghost.
// ---------------------------------------------------------------------------

pub fn spinodal(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived field scale, thresholds, ink weight
    let gsz = 200usize;
    let base = rng.int(6, 9) as usize;
    let field = canvas::fbm(rng, gsz, 4, base);
    let q1 = rng.uniform(0.44, 0.58);
    let dq = rng.uniform(0.09, 0.16);
    let sign = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let q2 = (q1 + sign * dq).clamp(0.08, 0.92);
    let main_w = rng.uniform_f32(3.3, 4.4);
    let ink = canvas::solid_a(pal.ink, 0.78);
    let ghost = canvas::solid_a(pal.muted, 0.5);

    let lv1 = canvas::quantile(&field, q1);
    let lv2 = canvas::quantile(&field, q2);
    let segs1 = canvas::contour_segments(&field, gsz, gsz, lv1);
    let segs2 = canvas::contour_segments(&field, gsz, gsz, lv2);
    let m1 = map_segs(&segs1, gsz, gsz);
    let m2 = map_segs(&segs2, gsz, gsz);
    // the ghost first, the heavy meander on top
    seg_batch(&mut pm, &m2, 1.25, &ghost);
    seg_batch(&mut pm, &m1, main_w, &ink);
    pm
}

// ---------------------------------------------------------------------------
// species 11 — thin-film interference: parallel smooth bands with slight
// wobble crossing the plate at a seeded angle; alternating
// ink / accent / translucent strokes; one band split by a tear.
// ---------------------------------------------------------------------------

pub fn soap_film(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived band angle, count, wobble
    let ang = rng.uniform_f32(0.2, 0.8) * PI_F;
    let (dx, dy) = (ang.cos(), ang.sin());
    let (qx, qy) = (-dy, dx);
    let nb = rng.int(30, 41) as usize;
    let step = 640.0 / nb as f32;
    let wob0 = rng.uniform_f32(3.0, 8.0);
    let tear = rng.below(nb);
    let tg = rng.uniform_f32(-220.0, 220.0);
    let tgap = rng.uniform_f32(9.0, 15.0);
    let droop = rng.uniform_f32(3.0, 6.0);

    let ink_a = canvas::solid_a(pal.ink, 0.72);
    let ink_b = canvas::solid_a(pal.ink, 0.5);
    let accent = canvas::solid_a(pal.accent, 0.6);

    for j in 0..nb {
        let dj = rng.uniform_f32(-2.0, 2.0);
        let d = -320.0 + step * j as f32 + dj;
        let w1 = wob0 * rng.uniform_f32(0.6, 1.4);
        let c1 = rng.uniform_f32(1.5, 3.6);
        let p1 = rng.uniform_f32(0.0, TAU_F);
        let w2 = rng.uniform_f32(1.2, 2.6);
        let c2 = rng.uniform_f32(4.0, 7.5);
        let p2 = rng.uniform_f32(0.0, TAU_F);
        let (paint, wd) = match j % 3 {
            0 => (&ink_a, 1.8f32),
            1 => (&accent, 1.5f32),
            _ => (&ink_b, 1.3f32),
        };
        let band = |t0: f32, t1: f32, off: f32| -> Vec<Pt> {
            let mut pts: Vec<Pt> = Vec::with_capacity(72);
            let mut t = t0;
            while t <= t1 {
                let wob = w1 * (c1 * t * 0.016 + p1).sin() + w2 * (c2 * t * 0.016 + p2).sin();
                let dd = d + wob + off;
                pts.push((300.0 + t * dx + dd * qx, 300.0 + t * dy + dd * qy));
                t += 13.0;
            }
            pts
        };
        if j == tear {
            // the torn band: two pieces, the far side drooping
            let a = band(-430.0, tg - tgap, 0.0);
            let b = band(tg + tgap, 430.0, droop);
            pl(&mut pm, &a, wd, paint);
            pl(&mut pm, &b, wd, paint);
            // curl marks at the tear ends
            let (ax, ay) = *a.last().unwrap_or(&(0.0, 0.0));
            let (bx, by) = *b.first().unwrap_or(&(0.0, 0.0));
            qq(&mut pm, ax, ay, ax + 7.0, ay + 5.0, 0.6, 1.2, paint);
            qq(&mut pm, bx, by, bx + 7.0, by + 5.0, 0.6, 1.2, paint);
            // droplets falling from the tear
            let nd = rng.int(2, 4) as usize;
            let drop_p = canvas::solid_a(pal.ink, 0.7);
            for _ in 0..nd {
                let dd = rng.uniform_f32(0.25, 0.75) * (tgap * 2.0 + 8.0);
                let dr = rng.uniform_f32(1.4, 2.4);
                fc(&mut pm, ax + dd * dx, ay + 6.0 + dd * 1.4, dr, &drop_p);
            }
        } else {
            let pts = band(-430.0, 430.0, 0.0);
            pl(&mut pm, &pts, wd, paint);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 12 — dye diffusion: a radial dot cloud stippled along a drifting
// plume axis; dot radii grow along the axis, density falls with radius;
// the plume centre wanders with the fBm wind.
// ---------------------------------------------------------------------------

pub fn dye_drop(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived origin, wind end, spread, dot census
    let ox = rng.uniform_f32(180.0, 260.0);
    let oy = rng.uniform_f32(160.0, 240.0);
    let ex = rng.uniform_f32(380.0, 450.0);
    let ey = rng.uniform_f32(330.0, 430.0);
    let wander = rng.uniform_f32(14.0, 30.0);
    let wph = rng.uniform_f32(0.0, TAU_F);
    let nd = rng.int(1300, 1750) as usize;
    let r0 = rng.uniform_f32(14.0, 20.0);
    let spread = rng.uniform_f32(80.0, 110.0);

    let ddx = ex - ox;
    let ddy = ey - oy;
    let plen = (ddx * ddx + ddy * ddy).sqrt().max(1.0);
    let (ux, uy) = (ddx / plen, ddy / plen);
    let (qx, qy) = (-uy, ux);

    let center = |t: f32| -> (f32, f32) {
        let off = wander * (TAU_F * 1.4 * t + wph).sin()
            + 0.5 * wander * (TAU_F * 0.6 * t + wph * 1.9).sin();
        (ox + ddx * t + qx * off, oy + ddy * t + qy * off)
    };

    // --- the dye stipple: density falls with radius, radii grow along axis
    let dye_p = canvas::solid_a(pal.ink, 0.6);
    let mut dots: Vec<(f32, f32, f32)> = Vec::with_capacity(nd + 16);
    for _ in 0..nd {
        let sv = rng.f64();
        let av = rng.f64();
        let uv = rng.f64();
        let jv = rng.f64();
        let s = sv.powf(1.3) as f32;
        let ang = av as f32 * TAU_F;
        let ur = uv.sqrt() as f32;
        let rbig = r0 + spread * s;
        let (cx, cy) = center(s);
        let px = cx + rbig * ur * ang.cos();
        let py = cy + rbig * ur * ang.sin();
        let dr = 1.15 + 2.2 * s + jv as f32 * 0.8;
        dots.push((cn(px, 24.0, 576.0), cn(py, 24.0, 576.0), dr));
    }
    dot_batch(&mut pm, &dots, &dye_p);

    // --- the drop core: accent dot and halo
    let core = canvas::solid_a(pal.accent, 0.8);
    let halo = canvas::solid_a(pal.accent, 0.6);
    fc(&mut pm, ox, oy, 5.2, &core);
    sc(&mut pm, ox, oy, 9.5, 1.2, &halo);

    // --- a few accent motes near the origin
    let nm = rng.int(8, 15) as usize;
    let mut motes: Vec<(f32, f32, f32)> = Vec::with_capacity(nm);
    for _ in 0..nm {
        let av = rng.f64();
        let rv = rng.f64();
        let ang = av as f32 * TAU_F;
        let rr = (r0 * 0.9) * rv.sqrt() as f32;
        motes.push((ox + rr * ang.cos(), oy + rr * ang.sin(), 2.4));
    }
    dot_batch(&mut pm, &motes, &core);

    // --- faint wind dashes along the drift path
    let dash_p = canvas::solid_a(pal.muted, 0.5);
    let mut dashes: Vec<(f32, f32, f32, f32)> = Vec::new();
    for _ in 0..36 {
        let td = rng.uniform_f32(0.04, 0.96);
        let side = rng.uniform_f32(-26.0, 26.0);
        let dl = rng.uniform_f32(11.0, 22.0);
        let (bx, by) = center(td);
        let x = bx + qx * side;
        let y = by + qy * side;
        dashes.push((
            x - ux * dl * 0.5,
            y - uy * dl * 0.5,
            x + ux * dl * 0.5,
            y + uy * dl * 0.5,
        ));
    }
    seg_batch(&mut pm, &dashes, 1.2, &dash_p);
    pm
}

// ---------------------------------------------------------------------------
// species 13 — sediment strata: horizontal boundary polylines with a
// slight tilt and gentle wobble; occasional heavy seam lines; pebble
// dashes scattered between the seams.
// ---------------------------------------------------------------------------

pub fn sediment(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived tilt, layer count, seam choice
    let tilt = rng.uniform_f32(-0.055, 0.055);
    let nlay = rng.int(22, 29) as usize;
    let nseam = rng.int(4, 7) as usize;
    let npeb = rng.int(180, 260) as usize;
    let tan_t = tilt.tan();

    let mut raw: Vec<f32> = Vec::with_capacity(nlay);
    let mut y = 0.0f32;
    for _ in 0..nlay {
        raw.push(y);
        let g = rng.uniform_f32(13.0, 34.0);
        y += g;
    }
    let span = (raw[nlay - 1] - raw[0]).max(1.0);
    let norm = 518.0 / span;
    let yb: Vec<f32> = raw.iter().map(|&v| 44.0 + v * norm).collect();

    // per-boundary harmonics
    let mut harm: Vec<(f32, f32, f32, f32, f32, f32)> = Vec::with_capacity(nlay);
    for _ in 0..nlay {
        let a1 = rng.uniform_f32(2.0, 6.0);
        let c1 = rng.uniform_f32(0.8, 1.9);
        let p1 = rng.uniform_f32(0.0, TAU_F);
        let a2 = rng.uniform_f32(1.0, 3.0);
        let c2 = rng.uniform_f32(3.0, 6.0);
        let p2 = rng.uniform_f32(0.0, TAU_F);
        harm.push((a1, c1, p1, a2, c2, p2));
    }
    let y_at = |j: usize, x: f32| -> f32 {
        let (a1, c1, p1, a2, c2, p2) = harm[j % harm.len()];
        let u = TAU_F * (x - 30.0) / 540.0;
        yb[j % yb.len()] + tan_t * (x - 300.0) + a1 * (c1 * u + p1).sin() + a2 * (c2 * u + p2).sin()
    };

    let seam_set = rng.sample_indices(nlay, nseam.min(nlay));
    let ink = canvas::solid_a(pal.ink, 0.62);
    let seam_p = canvas::solid_a(pal.ink, 0.85);
    let seam2 = canvas::solid_a(pal.muted, 0.5);
    let peb_p = canvas::solid_a(pal.ink, 0.55);

    for j in 0..nlay {
        let mut pts: Vec<Pt> = Vec::with_capacity(61);
        for s in 0..61 {
            let x = 30.0 + 540.0 * s as f32 / 60.0;
            pts.push((x, y_at(j, x)));
        }
        if seam_set.contains(&j) {
            pl(&mut pm, &pts, 3.6, &seam_p);
            let p2v: Vec<Pt> = pts.iter().map(|&(x, yy)| (x, yy + 2.8)).collect();
            pl(&mut pm, &p2v, 1.2, &seam2);
        } else {
            pl(&mut pm, &pts, 1.4, &ink);
        }
    }

    // --- pebble dashes between the seams
    let mut dashes: Vec<(f32, f32, f32, f32)> = Vec::with_capacity(npeb);
    let mut pebbles: Vec<(f32, f32, f32)> = Vec::new();
    for _ in 0..npeb {
        let b = rng.below((nlay - 1).max(1));
        let x = rng.uniform_f32(44.0, 556.0);
        let gap = (y_at(b + 1, x) - y_at(b, x)).max(10.0);
        let jv = rng.uniform_f32(-0.3, 0.3);
        let ymid = (y_at(b, x) + y_at(b + 1, x)) * 0.5 + jv * gap;
        let asdot = rng.bernoulli(0.25);
        if asdot {
            let dr = rng.uniform_f32(1.0, 1.8);
            pebbles.push((x, ymid, dr));
        } else {
            let ln0 = rng.uniform_f32(4.0, 11.0);
            let aa = rng.uniform_f32(-0.15, 0.15);
            let (ca, sa) = (aa.cos(), aa.sin());
            dashes.push((
                x - ln0 * 0.5 * ca,
                ymid - ln0 * 0.5 * sa,
                x + ln0 * 0.5 * ca,
                ymid + ln0 * 0.5 * sa,
            ));
        }
    }
    seg_batch(&mut pm, &dashes, 1.7, &peb_p);
    dot_batch(&mut pm, &pebbles, &peb_p);
    pm
}

// ---------------------------------------------------------------------------
// species 14 — cloud streets: rows of rounded lumps with flat bottoms;
// lump size varies along the row; stroke outlines, a few lumps filled
// faint, sparse virga dashes beneath.  Kept deliberately DENSE.
// ---------------------------------------------------------------------------

pub fn cloud_streets(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived row count, stagger, lump size scale
    let nrows = rng.int(10, 13).max(10) as usize;
    let stag = rng.uniform_f32(0.0, 70.0);
    let fsize = rng.uniform_f32(0.6, 1.0);
    let fx = rng.uniform_f32(0.6, 1.4);
    let fph = rng.uniform_f32(0.0, TAU_F);
    let ink = canvas::solid_a(pal.ink, 0.68);
    let fillp = canvas::solid_a(pal.ink, 0.12);
    let tickp = canvas::solid_a(pal.muted, 0.5);

    for r in 0..nrows {
        let rj = rng.uniform_f32(-5.0, 5.0);
        let yb = 62.0 + 500.0 * r as f32 / (nrows as f32 - 1.0).max(1.0) + rj;
        let off = stag * (r % 2) as f32 + rng.uniform_f32(-8.0, 8.0);
        let mut x = 30.0 - off;
        while x < 575.0 {
            // lump size varies smoothly along the row
            let srow = 0.72 + 0.34 * (TAU_F * fx * (x / 600.0) + fph).sin();
            let rv = rng.uniform_f32(0.62, 1.15);
            let rx = ((20.0 + 34.0 * fsize) * srow * rv).max(12.0);
            let ryr = rng.uniform_f32(0.5, 0.68);
            let ry = (rx * ryr).max(9.0);
            // outline: upper half-ellipse plus the flat base
            let mut pts: Vec<Pt> = Vec::with_capacity(24);
            for i in 0..22 {
                let a = PI_F + PI_F * i as f32 / 21.0;
                pts.push((x + rx * a.cos(), yb + ry * a.sin()));
            }
            pts.push((x - rx, yb));
            pl(&mut pm, &pts, 1.6, &ink);
            let filled = rng.bernoulli(0.16);
            if filled {
                fill_poly(&mut pm, &pts, &fillp);
            }
            let rain = rng.bernoulli(0.22);
            if rain {
                let nv = rng.int(2, 4) as usize;
                for _ in 0..nv {
                    let dxp = rng.uniform_f32(-rx * 0.7, rx * 0.7);
                    let rl = rng.uniform_f32(5.0, 12.0);
                    ln(&mut pm, x + dxp, yb + 5.0, x + dxp, yb + 5.0 + rl, 1.2, &tickp);
                }
            }
            let gap = rng.uniform_f32(5.0, 12.0);
            x += 2.0 * rx + gap;
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 15 — gravity wave trains: evenly spaced arc trains stacked as
// wave packets; wavelength and amplitude slowly modulated; thin ink arcs
// with crest dots; one accent train.
// ---------------------------------------------------------------------------

pub fn gravity_waves(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // --- seed-derived train count, packet depth, modulation
    let ntr = rng.int(10, 13).max(10) as usize;
    let lam0 = rng.uniform_f32(22.0, 34.0);
    let amp0 = rng.uniform_f32(6.5, 11.0);
    let mf1 = rng.uniform_f32(1.2, 2.6);
    let mf2 = rng.uniform_f32(0.9, 2.0);
    let acc_tr = rng.below(ntr);
    let ink = canvas::solid_a(pal.ink, 0.62);
    let accent = canvas::solid_a(pal.accent, 0.6);
    let mut crest: Vec<(f32, f32, f32)> = Vec::new();

    for tr in 0..ntr {
        let tj = rng.uniform_f32(-3.0, 3.0);
        let y = 68.0 + 496.0 * tr as f32 / (ntr as f32 - 1.0).max(1.0) + tj;
        let nrow = rng.int(2, 4) as usize;
        let rowdy = rng.uniform_f32(4.5, 8.5);
        let pm1 = rng.uniform_f32(0.0, TAU_F);
        let pa1 = rng.uniform_f32(0.0, TAU_F);
        let pj = rng.uniform_f32(0.0, TAU_F);
        let paint = if tr == acc_tr { &accent } else { &ink };
        for ri in 0..nrow {
            let rowf = 1.0 - 0.22 * (ri as f32 - (nrow as f32 - 1.0) * 0.5).abs();
            let yj = y + rowdy * ri as f32 + rng.uniform_f32(-1.5, 1.5);
            let mut x = 28.0;
            while x < 572.0 {
                let u = (x - 28.0) / 544.0;
                let lam =
                    (lam0 * (1.0 + 0.32 * (TAU_F * mf1 * u + pm1).sin())).max(0.55 * lam0);
                let amp = (amp0 * (1.0 + 0.38 * (TAU_F * mf2 * u + pa1).sin()).max(0.35) * rowf)
                    .max(2.5);
                let rad = -2.0 * amp / lam.max(1.0);
                qq(&mut pm, x, yj, x + lam, yj, rad, 1.3, paint);
                crest.push((x + lam * 0.5, yj - amp * 0.92, 1.45));
                x += lam;
            }
        }
        // packet phase marker: a faint dash at the row start
        let dashp = canvas::solid_a(pal.muted, 0.5);
        ln(&mut pm, 30.0, y - 2.0, 30.0 + 6.0 + pj * 4.0, y - 2.0, 1.2, &dashp);
    }
    let dotp = canvas::solid_a(pal.ink, 0.68);
    dot_batch(&mut pm, &crest, &dotp);
    pm
}

// ---------------------------------------------------------------------------
// registry — manifest order, labels verbatim
// ---------------------------------------------------------------------------

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "ripples",
        label: "INTERFERENCE RIPPLES - SUPERPOSED WAVEFRONTS",
        families: &["ivory", "glacier"],
        draw: ripples,
    },
    EngineDef {
        name: "caustics",
        label: "LIGHT POOL CAUSTICS - RAY ENVELOPES",
        families: &["bone", "sepia"],
        draw: caustics,
    },
    EngineDef {
        name: "schlieren",
        label: "SCHLIEREN IMAGING - DENSITY GRADIENT STREAKS",
        families: &["coldblue", "salt"],
        draw: schlieren,
    },
    EngineDef {
        name: "thermal",
        label: "THERMAL ISOTHERMS - CONDUCTION MAP",
        families: &["oxblood", "carnelian", "bone"],
        draw: thermal,
    },
    EngineDef {
        name: "ferrofluid",
        label: "FERROFLUID SPIKES - ROSENSWEIG INSTABILITY",
        families: &["charcoal", "abyss", "salt"],
        draw: ferrofluid,
    },
    EngineDef {
        name: "corona",
        label: "CORONAL LOOPS - MAGNETIC ARCADES",
        families: &["oxblood", "night"],
        draw: corona,
    },
    EngineDef {
        name: "smoke_ring",
        label: "VORTEX RINGS - TORUS CROSS-SECTIONS",
        families: &["warmgray", "ice"],
        draw: smoke_ring,
    },
    EngineDef {
        name: "taylor_couette",
        label: "TAYLOR-COUETTE FLOW - CYLINDER BANDS",
        families: &["ultramarine", "indigo"],
        draw: taylor_couette,
    },
    EngineDef {
        name: "rayleigh_benard",
        label: "RAYLEIGH-BENARD CELLS - CONVECTION ROLL",
        families: &["forest", "moss", "sepia"],
        draw: rayleigh_benard,
    },
    EngineDef {
        name: "spinodal",
        label: "SPINODAL DECOMPOSITION - PHASE SEPARATION",
        families: &["bone", "verdigris"],
        draw: spinodal,
    },
    EngineDef {
        name: "soap_film",
        label: "THIN-FILM INTERFERENCE - SOAP BUBBLE BANDS",
        families: &["glacier", "plum", "ivory"],
        draw: soap_film,
    },
    EngineDef {
        name: "dye_drop",
        label: "DYE DIFFUSION - FICKIAN PLUME",
        families: &["meadow", "moss"],
        draw: dye_drop,
    },
    EngineDef {
        name: "sediment",
        label: "SEDIMENT STRATA - SETTLING LAYERS",
        families: &["rye", "sepia", "bone"],
        draw: sediment,
    },
    EngineDef {
        name: "cloud_streets",
        label: "CLOUD STREETS - ATMOSPHERIC BANDS",
        families: &["salt", "ice", "coldblue"],
        draw: cloud_streets,
    },
    EngineDef {
        name: "gravity_waves",
        label: "GRAVITY WAVE TRAINS - BUOYANCY MODES",
        families: &["glacier", "night"],
        draw: gravity_waves,
    },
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
        assert_eq!(DEFS.len(), 15, "must contribute exactly 15 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
