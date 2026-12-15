//! SCHOOL S02 — FIELD (slice B): fifteen design species.
//!
//! Design language: the field naturalist's plate. Each species renders a
//! physical field the way an instrument drawing would — shock diamonds
//! locked inside a nozzle bell, a reaction front fingering across the
//! paper with ghost frontiers behind it, dipole field lines threaded
//! from charge to charge, a magnetosphere's nested shells, a dusty
//! plasma lattice with defect voids, a solute plume advected by a
//! crosswind, an eddy cascade from loose to tight, a Karman vortex
//! street, bow-wave fronts fanning from one edge, a diffraction halo,
//! thin-film gradient bands, an anisotropy orientation texture,
//! faulted strata sheared across two faults, a detached bow shock, and
//! thermal convection columns. Ink on transparent paper, exactly one
//! restrained accent per plate, full-plate compositions with marks in
//! every quadrant.
//!
//! Shared conventions: logical 600x600 coordinates, every draw scaled by
//! s2(); primary marks at width >= 1.2 logical px and alpha >= 0.5,
//! washes in the 0.04..0.25 alpha band; content kept inside ~30..570;
//! every species draws at least three parameters from the seed; every
//! rng draw is hoisted into a local before it is used in a call; no
//! glyphs, no unsafe, no panics; f32 for coordinates, deliberate casts.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::{Paint, Pixmap};

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

// ---------------------------------------------------------------------------
// shared helpers (coordinates logical 600x600; every draw scales by s2)
// ---------------------------------------------------------------------------

#[inline]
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
    canvas::fill_circle(pm, s2(x), s2(y), s2(r.max(0.2)), paint);
}

/// outlined circle in logical coordinates
fn sc(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, paint: &Paint<'static>) {
    canvas::stroke_circle(pm, s2(x), s2(y), s2(r.max(0.3)), s2(w), paint);
}

/// circular arc, angles in radians, logical coordinates
fn arc(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32, paint: &Paint<'static>) {
    let sweep = (a1 - a0).abs().max(0.02);
    let n = ((2.0 + r * sweep * 0.25).ceil() as usize).clamp(10, 140);
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let a = a0 + (a1 - a0) * (i as f32) / ((n - 1) as f32).max(1.0);
        pts.push((cx + r * a.cos(), cy + r * a.sin()));
    }
    pl(pm, &pts, w, paint);
}

/// dashed circle (equipotential / construction flavour)
fn dash_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, w: f32, paint: &Paint<'static>) {
    for i in 0..16 {
        let a0 = i as f32 * TAU / 16.0;
        arc(pm, cx, cy, r, a0, a0 + TAU / 16.0 * 0.55, w, paint);
    }
}

/// ellipse arc, parametric, logical coordinates
fn ell_arc(pm: &mut Pixmap, cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, w: f32, paint: &Paint<'static>) {
    let n = 20;
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let a = a0 + (a1 - a0) * i as f32 / (n - 1) as f32;
        pts.push((cx + rx * a.cos(), cy + ry * a.sin()));
    }
    pl(pm, &pts, w, paint);
}

/// dashed ellipse
fn dash_ellipse(pm: &mut Pixmap, cx: f32, cy: f32, rx: f32, ry: f32, w: f32, paint: &Paint<'static>) {
    for i in 0..14 {
        let a0 = i as f32 * TAU / 14.0;
        ell_arc(pm, cx, cy, rx, ry, a0, a0 + TAU / 14.0 * 0.58, w, paint);
    }
}

/// spiral arc: radius interpolated r0 -> r1 while sweeping `sweep` radians
fn spiral(pm: &mut Pixmap, cx: f32, cy: f32, r0: f32, r1: f32, a0: f32, sweep: f32, w: f32, paint: &Paint<'static>) {
    let n = ((6.0 + (r0 + r1) * 0.5 * sweep.abs() * 0.22).ceil() as usize).clamp(20, 110);
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / ((n - 1) as f32).max(1.0);
        let r = lerp(r0, r1, t);
        let a = a0 + sweep * t;
        pts.push((cx + r * a.cos(), cy + r * a.sin()));
    }
    pl(pm, &pts, w, paint);
}

/// horizontal wavy line (amp/wavelength/phase), logical coordinates
fn wavy_h(pm: &mut Pixmap, y: f32, x0: f32, x1: f32, amp: f32, wl: f32, ph: f32, w: f32, paint: &Paint<'static>) {
    let span = (x1 - x0).abs().max(1.0);
    let n = ((span / wl.max(6.0) * 6.0).ceil() as usize).clamp(16, 220);
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / ((n - 1) as f32).max(1.0);
        let x = lerp(x0, x1, t);
        pts.push((x, y + amp * (t * span / wl * TAU + ph).sin()));
    }
    pl(pm, &pts, w, paint);
}

/// vertical wavy line (amp/wavelength/phase), logical coordinates
fn wavy_v(pm: &mut Pixmap, x: f32, y0: f32, y1: f32, amp: f32, wl: f32, ph: f32, w: f32, paint: &Paint<'static>) {
    let span = (y1 - y0).abs().max(1.0);
    let n = ((span / wl.max(6.0) * 6.0).ceil() as usize).clamp(16, 220);
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / ((n - 1) as f32).max(1.0);
        let y = lerp(y0, y1, t);
        pts.push((x + amp * (t * span / wl * TAU + ph).sin(), y));
    }
    pl(pm, &pts, w, paint);
}

/// draw marching-squares segments (grid coordinates) mapped onto the
/// logical rectangle [lo, hi] on both axes
fn draw_segs(
    pm: &mut Pixmap,
    segs: &[(f32, f32, f32, f32)],
    gw: f32,
    lo: f32,
    hi: f32,
    w: f32,
    paint: &Paint<'static>,
) {
    let gw = gw.max(1.0);
    let m = |v: f32| lo + v / gw * (hi - lo);
    for &(x0, y0, x1, y1) in segs {
        ln(pm, m(x0), m(y0), m(x1), m(y1), w, paint);
    }
}

// ---------------------------------------------------------------------------
// species 1 — shock diamonds inside a nozzle bell
// ---------------------------------------------------------------------------

pub fn shock_diamond(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let wall = canvas::solid_a(pal.ink, 0.80);
    let hatch = canvas::solid_a(pal.ink, 0.34);
    let ghost = canvas::solid_a(pal.ink, 0.42);
    let acc = canvas::solid(pal.accent);

    let cy = 300.0;
    let throat_x = rng.uniform_f32(120.0, 195.0);
    let h_th = rng.uniform_f32(46.0, 62.0);
    let exit_top = rng.uniform_f32(185.0, 240.0);
    let exit_bot = rng.uniform_f32(175.0, 230.0);
    let n_dia = rng.int(8, 11) as usize;
    let hatch_per = rng.int(6, 9) as usize;
    let bulge = rng.uniform_f32(0.10, 0.20);
    let decay = rng.uniform_f32(0.84, 0.94);
    let width_k = rng.uniform_f32(0.92, 1.22);

    // nozzle bell walls: converging to the throat, then flaring out
    let up_in = canvas::quad_edge_points(38.0, cy - exit_top, throat_x, cy - h_th, -bulge, 26);
    pl(&mut pm, &up_in, 1.7, &wall);
    let up_out = canvas::quad_edge_points(throat_x, cy - h_th, 562.0, cy - exit_top * 0.94, bulge, 26);
    pl(&mut pm, &up_out, 1.7, &wall);
    let lo_in = canvas::quad_edge_points(38.0, cy + exit_bot, throat_x, cy + h_th, bulge, 26);
    pl(&mut pm, &lo_in, 1.7, &wall);
    let lo_out = canvas::quad_edge_points(throat_x, cy + h_th, 562.0, cy + exit_bot * 0.94, -bulge, 26);
    pl(&mut pm, &lo_out, 1.7, &wall);

    // dashed jet centerline
    let mut x = 46.0;
    while x < 554.0 {
        let x1 = (x + 9.0f32).min(554.0);
        ln(&mut pm, x, cy, x1, cy, 1.0, &ghost);
        x += 16.0;
    }

    // shock-cell lattice: rhombi on the axis, sawtooth envelope, crossing shocks
    let mut x0 = throat_x + 10.0;
    let mut env_top: Vec<(f32, f32)> = Vec::new();
    let mut env_bot: Vec<(f32, f32)> = Vec::new();
    for k in 0..n_dia {
        let tf = k as f32 / (n_dia as f32).max(1.0);
        let half = (h_th * decay.powi(k as i32)).max(14.0);
        let w = lerp(64.0, 34.0, tf) * width_k;
        let x1 = (x0 + w).min(548.0);
        let xm = (x0 + x1) * 0.5;
        let env = half * 1.3 + 12.0;
        env_top.push((x0, cy - env));
        env_top.push((xm, cy - env * 0.62));
        env_bot.push((x0, cy + env));
        env_bot.push((xm, cy + env * 0.62));

        let a = (x0, cy);
        let b = (xm, cy - half);
        let c = (x1, cy);
        let d = (xm, cy + half);
        let cell = [a, b, c, d, a];
        let cell_paint: &Paint<'static> = if k == 0 { &acc } else { &ink };
        pl(&mut pm, &cell, 1.5, cell_paint);

        // light hatch inside the diamond
        for j in 0..hatch_per {
            let t = (j as f32 + 0.5) / hatch_per as f32;
            let p = (lerp(a.0, b.0, t), lerp(a.1, b.1, t));
            let q = (lerp(c.0, d.0, t), lerp(c.1, d.1, t));
            ln(&mut pm, p.0, p.1, q.0, q.1, 0.9, &hatch);
            let p2 = (lerp(b.0, c.0, t), lerp(b.1, c.1, t));
            let q2 = (lerp(d.0, a.0, t), lerp(d.1, a.1, t));
            ln(&mut pm, p2.0, p2.1, q2.0, q2.1, 0.9, &hatch);
        }
        // oblique shocks bouncing between the envelope and the axis
        ln(&mut pm, x0, cy - env, x1, cy + env * 0.9, 1.0, &ghost);
        ln(&mut pm, x0, cy + env, x1, cy - env * 0.9, 1.0, &ghost);

        x0 = x1;
        if x1 >= 548.0 {
            break;
        }
    }
    if env_top.len() > 1 {
        pl(&mut pm, &env_top, 1.2, &ghost);
    }
    if env_bot.len() > 1 {
        pl(&mut pm, &env_bot, 1.2, &ghost);
    }

    // throat mark
    fc(&mut pm, throat_x, cy, 2.6, &acc);
    sc(&mut pm, throat_x, cy, 5.5, 1.1, &acc);
    pm
}

// ---------------------------------------------------------------------------
// species 2 — reaction front with ghost frontiers and interior stipple
// ---------------------------------------------------------------------------

pub fn diffusion_front(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let ghost_far = canvas::solid_a(pal.ink, 0.20);
    let ghost_near = canvas::solid_a(pal.ink, 0.34);
    let stip = canvas::solid_a(pal.ink, 0.60);
    let stip_faint = canvas::solid_a(pal.muted, 0.42);
    let acc = canvas::solid(pal.accent);

    let g = 128usize;
    let oct = rng.int(4, 7) as usize;
    let base = rng.int(4, 8) as usize;
    let field = canvas::fbm(rng, g, oct, base);
    let field = canvas::box_blur3(&field, g, g);

    let q_old = rng.uniform(0.52, 0.60);
    let q_mid = rng.uniform(0.62, 0.70);
    let q_now = rng.uniform(0.74, 0.82);
    let l_old = canvas::quantile(&field, q_old);
    let l_mid = canvas::quantile(&field, q_mid);
    let l_now = canvas::quantile(&field, q_now);
    let gm = (g - 1) as f32;

    let segs_old = canvas::contour_segments(&field, g, g, l_old);
    draw_segs(&mut pm, &segs_old, gm, 30.0, 570.0, 1.1, &ghost_far);
    let segs_mid = canvas::contour_segments(&field, g, g, l_mid);
    draw_segs(&mut pm, &segs_mid, gm, 30.0, 570.0, 1.3, &ghost_near);
    let segs_now = canvas::contour_segments(&field, g, g, l_now);
    draw_segs(&mut pm, &segs_now, gm, 30.0, 570.0, 2.6, &ink);

    // sparse stipple: denser inside the live front, faint halo behind it
    let n_stip = rng.int(2200, 3000) as usize;
    for _ in 0..n_stip {
        let u = rng.f64() as f32;
        let v = rng.f64() as f32;
        let val = canvas::sample_bilinear(&field, g, g, u * gm, v * gm);
        let x = 30.0 + u * 540.0;
        let y = 30.0 + v * 540.0;
        if val > l_now {
            let r = rng.uniform_f32(0.6, 1.9);
            fc(&mut pm, x, y, r, &stip);
        } else if val > l_mid && rng.bernoulli(0.5) {
            let r = rng.uniform_f32(0.5, 1.1);
            fc(&mut pm, x, y, r, &stip_faint);
        }
    }

    // a few accent beads riding the live front
    let n_bead = rng.int(6, 11) as usize;
    if !segs_now.is_empty() {
        for _ in 0..n_bead {
            let si = rng.below(segs_now.len());
            let s = segs_now[si];
            fc(&mut pm, 30.0 + s.0 / gm * 540.0, 30.0 + s.1 / gm * 540.0, 1.8, &acc);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 3 — electrostatic dipole field lines with dashed equipotentials
// ---------------------------------------------------------------------------

pub fn electrostatic(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let flow = canvas::solid_a(pal.ink, 0.80);
    let equip = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);

    let sep = rng.uniform_f32(60.0, 92.0);
    let cx = rng.uniform_f32(255.0, 345.0);
    let cy = rng.uniform_f32(250.0, 350.0);
    let pos = (cx - sep, cy);
    let neg = (cx + sep, cy);
    let n_lines = rng.int(27, 37) as usize;
    let start_r = rng.uniform_f32(10.0, 15.0);
    let step = rng.uniform_f32(5.0, 7.5);

    // field lines integrated from the + pole toward the - pole (or out of frame)
    for i in 0..n_lines {
        let jitter = rng.uniform_f32(-0.04, 0.04);
        let a = (i as f32 / n_lines as f32) * TAU + jitter;
        let mut px = pos.0 + start_r * a.cos();
        let mut py = pos.1 + start_r * a.sin();
        let mut pts = vec![(px, py)];
        for _ in 0..240 {
            let dpx = px - pos.0;
            let dpy = py - pos.1;
            let dmx = px - neg.0;
            let dmy = py - neg.1;
            let dpl = (dpx * dpx + dpy * dpy).sqrt().max(1.5);
            let dml = (dmx * dmx + dmy * dmy).sqrt().max(1.5);
            let ex = dpx / (dpl * dpl * dpl) - dmx / (dml * dml * dml);
            let ey = dpy / (dpl * dpl * dpl) - dmy / (dml * dml * dml);
            let m = (ex * ex + ey * ey).sqrt();
            if m < 1e-9 {
                break;
            }
            px += ex / m * step;
            py += ey / m * step;
            pts.push((px, py));
            let dn = (px - neg.0) * (px - neg.0) + (py - neg.1) * (py - neg.1);
            if dn < start_r * start_r {
                break;
            }
            if px < 14.0 || px > 586.0 || py < 14.0 || py > 586.0 {
                break;
            }
        }
        pl(&mut pm, &pts, 1.5, &flow);
    }

    // dashed equipotentials: rings at the poles, the V=0 bisector, shared ovals
    let r1 = rng.uniform_f32(17.0, 26.0);
    dash_circle(&mut pm, pos.0, pos.1, r1, 1.0, &equip);
    dash_circle(&mut pm, neg.0, neg.1, r1, 1.0, &equip);
    let r2k = rng.uniform_f32(1.5, 1.9);
    let r2 = r1 * r2k;
    dash_circle(&mut pm, pos.0, pos.1, r2, 0.9, &equip);
    dash_circle(&mut pm, neg.0, neg.1, r2, 0.9, &equip);
    let mut yy = 44.0;
    while yy < 556.0 {
        ln(&mut pm, cx, yy, cx, (yy + 15.0).min(556.0), 0.9, &equip);
        yy += 24.0;
    }
    dash_ellipse(&mut pm, cx, cy, sep * 1.45, sep * 0.95, 0.9, &equip);
    dash_ellipse(&mut pm, cx, cy, sep * 2.1, sep * 1.5, 0.9, &equip);

    // the poles: + filled accent, - hollow
    fc(&mut pm, pos.0, pos.1, 5.0, &acc);
    sc(&mut pm, pos.0, pos.1, 8.0, 1.1, &ink);
    sc(&mut pm, neg.0, neg.1, 6.5, 1.6, &ink);
    fc(&mut pm, neg.0, neg.1, 2.0, &ink);
    pm
}

// ---------------------------------------------------------------------------
// species 4 — magnetosphere: nested shells of a two-pole potential
// ---------------------------------------------------------------------------

pub fn magnetosphere(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let faint = canvas::solid_a(pal.ink, 0.38);
    let mid = canvas::solid_a(pal.ink, 0.62);
    let wash = canvas::solid_a(pal.ink, 0.045);
    let pole_wash = canvas::solid_a(pal.ink, 0.10);
    let acc = canvas::solid(pal.accent);

    let g = 150usize;
    let sep = rng.uniform_f32(48.0, 72.0);
    let cy = rng.uniform_f32(270.0, 330.0);
    let p1 = (300.0 - sep, cy);
    let p2 = (300.0 + sep, cy);
    let clamp_r = rng.uniform_f32(4.0, 7.0);
    let n_shell = rng.int(12, 16) as usize;
    let q_hi = rng.uniform(0.955, 0.985);
    let q_lo = rng.uniform(0.60, 0.68);

    let gm = (g - 1) as f32;
    let sc_log = 600.0 / gm;
    let mut field = vec![0f32; g * g];
    for j in 0..g {
        for i in 0..g {
            let x = i as f32 * sc_log;
            let y = j as f32 * sc_log;
            let d1 = ((x - p1.0) * (x - p1.0) + (y - p1.1) * (y - p1.1)).sqrt().max(clamp_r);
            let d2 = ((x - p2.0) * (x - p2.0) + (y - p2.1) * (y - p2.1)).sqrt().max(clamp_r);
            field[j * g + i] = 1.0 / d1 + 1.0 / d2;
        }
    }

    // soft interior washes first (night-paper glow), then the shell lines
    for r in [90.0f32, 150.0, 215.0] {
        canvas::stroke_circle(&mut pm, s2(300.0), s2(cy), s2(r), s2(r * 0.55), &wash);
    }
    canvas::fill_circle(&mut pm, s2(p1.0), s2(p1.1), s2(48.0), &pole_wash);
    canvas::fill_circle(&mut pm, s2(p2.0), s2(p2.1), s2(48.0), &pole_wash);

    let mut outer: Vec<(f32, f32, f32, f32)> = Vec::new();
    for k in 0..n_shell {
        let fr = k as f64 / (n_shell as f64 - 1.0).max(1.0);
        let qk = q_hi + (q_lo - q_hi) * fr;
        let lev = canvas::quantile(&field, qk);
        let segs = canvas::contour_segments(&field, g, g, lev);
        if k + 1 == n_shell {
            outer = segs.clone();
            draw_segs(&mut pm, &segs, gm, 0.0, 600.0, 2.6, &acc);
        } else if k % 3 == 2 {
            draw_segs(&mut pm, &segs, gm, 0.0, 600.0, 1.3, &mid);
        } else {
            draw_segs(&mut pm, &segs, gm, 0.0, 600.0, 1.05, &faint);
        }
    }

    // lobe accents: short strokes at the top and bottom extremes of the
    // outermost shell (the magnetospheric lobes)
    if !outer.is_empty() {
        let (mut tx, mut ty, mut bx, mut byy) = (300.0f32, 600.0f32, 300.0f32, 0.0f32);
        for s in &outer {
            let mx = (s.0 + s.2) * 0.5 / gm * 600.0;
            let my = (s.1 + s.3) * 0.5 / gm * 600.0;
            if my < ty {
                ty = my;
                tx = mx;
            }
            if my > byy {
                byy = my;
                bx = mx;
            }
        }
        ln(&mut pm, tx, (ty - 2.0).max(6.0), tx, (ty - 13.0).max(4.0), 1.9, &acc);
        ln(&mut pm, bx, (byy + 2.0).min(594.0), bx, (byy + 13.0).min(596.0), 1.9, &acc);
    }

    // the two poles
    for p in [p1, p2] {
        fc(&mut pm, p.0, p.1, 4.0, &ink);
        sc(&mut pm, p.0, p.1, 8.0, 1.2, &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 5 — dusty plasma lattice with defect voids
// ---------------------------------------------------------------------------

pub fn plasma_lattice(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let dot = canvas::solid_a(pal.ink, 0.92);
    let halo = canvas::solid_a(pal.ink, 0.22);
    let bond = canvas::solid_a(pal.muted, 0.70);
    let ghost_ring = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);

    let cols = rng.int(12, 15) as usize;
    let rows = rng.int(12, 15) as usize;
    let jit = rng.uniform_f32(2.5, 6.0);
    let n_def = rng.int(2, 5) as usize;
    let fsize = 48usize;
    let rfield = canvas::fbm(rng, fsize, 3, 4);

    let spx = 520.0 / (cols as f32 - 1.0) * rng.uniform_f32(0.90, 1.0);
    let spy = 520.0 / (rows as f32 - 1.0) * rng.uniform_f32(0.90, 1.0);
    let x0 = (600.0 - spx * (cols as f32 - 1.0)) * 0.5;
    let y0 = (600.0 - spy * (rows as f32 - 1.0)) * 0.5;

    let cells = cols * rows;
    let ndef = n_def.min(cells.saturating_sub(4));
    let defects = rng.sample_indices(cells, ndef);
    let mut is_def = vec![false; cells];
    for &d in &defects {
        if d < cells {
            is_def[d] = true;
        }
    }

    // pass 1: jittered positions
    let mut pos: Vec<(f32, f32)> = Vec::with_capacity(cells);
    for r in 0..rows {
        for c in 0..cols {
            let jx = rng.uniform_f32(-1.0, 1.0) * jit;
            let jy = rng.uniform_f32(-1.0, 1.0) * jit;
            pos.push((x0 + c as f32 * spx + jx, y0 + r as f32 * spy + jy));
        }
    }

    // pass 2: nearest-neighbour bonds (short inset ticks)
    for r in 0..rows {
        for c in 0..cols {
            let idx = r * cols + c;
            if is_def[idx] {
                continue;
            }
            if c + 1 < cols && !is_def[idx + 1] {
                let a = pos[idx];
                let b = pos[idx + 1];
                ln(
                    &mut pm,
                    lerp(a.0, b.0, 0.16),
                    lerp(a.1, b.1, 0.16),
                    lerp(a.0, b.0, 0.84),
                    lerp(a.1, b.1, 0.84),
                    1.4,
                    &bond,
                );
            }
            if r + 1 < rows && !is_def[idx + cols] {
                let a = pos[idx];
                let b = pos[idx + cols];
                ln(
                    &mut pm,
                    lerp(a.0, b.0, 0.16),
                    lerp(a.1, b.1, 0.16),
                    lerp(a.0, b.0, 0.84),
                    lerp(a.1, b.1, 0.84),
                    1.4,
                    &bond,
                );
            }
        }
    }

    // pass 3: particles, size modulated by the fBm density field
    let acc_i = rng.below(cells - 1);
    for r in 0..rows {
        for c in 0..cols {
            let idx = r * cols + c;
            if is_def[idx] {
                continue;
            }
            let (x, y) = pos[idx];
            let fx = c as f32 / (cols as f32 - 1.0) * (fsize - 1) as f32;
            let fy = r as f32 / (rows as f32 - 1.0) * (fsize - 1) as f32;
            let d = canvas::sample_bilinear(&rfield, fsize, fsize, fx, fy);
            let rad = lerp(1.5, 4.2, d) * rng.uniform_f32(0.85, 1.2);
            if d > 0.66 {
                fc(&mut pm, x, y, rad * 2.6, &halo);
            }
            if idx == acc_i {
                fc(&mut pm, x, y, rad, &acc);
                sc(&mut pm, x, y, rad + 2.5, 1.2, &acc);
            } else {
                fc(&mut pm, x, y, rad, &dot);
            }
        }
    }

    // dashed rings marking the defect voids
    for &d in &defects {
        if d < cells {
            let (x, y) = pos[d];
            dash_circle(&mut pm, x, y, spx * 0.55, 0.9, &ghost_ring);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 6 — solute plume: circles growing along a drifting axis
// ---------------------------------------------------------------------------

pub fn ink_dispersion(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ring = canvas::solid_a(pal.ink, 0.62);
    let ring_hi = canvas::solid(pal.ink);
    let axis_p = canvas::solid_a(pal.muted, 0.40);
    let acc = canvas::solid(pal.accent);

    let ox = rng.uniform_f32(42.0, 78.0);
    let oy = rng.uniform_f32(230.0, 370.0);
    let tilt = rng.uniform_f32(-0.34, 0.34);
    let grow = rng.uniform_f32(0.016, 0.028);
    let branch_p = rng.uniform_f32(0.09, 0.16);
    let step = rng.uniform_f32(11.0, 16.0);
    let max_c = rng.int(420, 560) as usize;
    let wander = rng.uniform_f32(0.05, 0.14);
    let spread = rng.uniform_f32(0.28, 0.5);

    // faint drift axis under the plume
    let axis = [
        (ox, oy),
        (ox + 250.0, oy + tilt * 250.0),
        (ox + 500.0, oy + tilt * 500.0),
    ];
    pl(&mut pm, &axis, 1.3, &axis_p);

    struct Twig {
        x: f32,
        y: f32,
        ang: f32,
        left: u32,
        rad: f32,
        depth: u32,
    }
    // an opening fan of seed jets (one plume claims only a band — a
    // fountain of three claims the plate)
    let mut live: Vec<Twig> = vec![
        Twig { x: ox, y: oy, ang: tilt, left: 40, rad: 2.6, depth: 0 },
        Twig { x: ox, y: oy - 46.0, ang: tilt - 0.22, left: 34, rad: 2.0, depth: 0 },
        Twig { x: ox, y: oy + 46.0, ang: tilt + 0.22, left: 34, rad: 2.0, depth: 0 },
    ];
    let mut drawn = 0usize;
    let mut tip = (ox, oy);
    while drawn < max_c && !live.is_empty() {
        let mut nxt: Vec<Twig> = Vec::new();
        for mut tw in std::mem::take(&mut live) {
            tw.x += tw.ang.cos() * step;
            tw.y += tw.ang.sin() * step;
            tw.ang += rng.uniform_f32(-1.0, 1.0) * wander;
            tw.rad = 2.6 + (tw.x - ox).max(0.0) * grow;
            let paint: &Paint<'static> = if tw.depth == 0 { &ring_hi } else { &ring };
            sc(&mut pm, tw.x, tw.y, tw.rad, 1.5, paint);
            drawn += 1;
            if tw.depth == 0 {
                tip = (tw.x, tw.y);
            }
            // occasional interior bead on the larger drops
            if tw.rad > 5.0 && rng.bernoulli(0.62) {
                fc(&mut pm, tw.x, tw.y, tw.rad * 0.24, &ring);
            }
            // branch like a plume in crosswind
            if tw.depth < 3 && tw.left > 5 && rng.bernoulli(branch_p as f64) {
                let sgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
                let bspread = spread * rng.uniform_f32(0.7, 1.4);
                nxt.push(Twig {
                    x: tw.x,
                    y: tw.y,
                    ang: tw.ang + sgn * bspread,
                    left: tw.left / 2,
                    rad: tw.rad * 0.8,
                    depth: tw.depth + 1,
                });
            }
            if tw.left > 0 {
                tw.left -= 1;
            }
            if tw.left > 0 && tw.x > 30.0 && tw.x < 575.0 && tw.y > 30.0 && tw.y < 575.0 {
                nxt.push(tw);
            }
        }
        live = nxt;
    }

    // one accent droplet at the plume head
    sc(&mut pm, tip.0, tip.1, 9.0, 1.5, &acc);
    fc(&mut pm, tip.0, tip.1, 2.2, &acc);
    pm
}

// ---------------------------------------------------------------------------
// species 7 — turbulence cascade: loose eddies dissolving into tight curls
// ---------------------------------------------------------------------------

pub fn turbulence_cascade(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let thin = canvas::solid_a(pal.ink, 0.55);
    let stream = canvas::solid_a(pal.muted, 0.28);
    let acc = canvas::solid(pal.accent);

    let n_big = rng.int(3, 5) as usize;
    let n_mid = rng.int(10, 14) as usize;
    let n_small = rng.int(44, 60) as usize;
    let big_sweep = rng.uniform_f32(4.6, 7.0);
    let mid_sweep = rng.uniform_f32(6.5, 9.0);
    let tight_sweep = rng.uniform_f32(9.0, 13.0);

    // faint carrier streamlines across the plate
    let n_stream = rng.int(4, 7) as usize;
    for i in 0..n_stream {
        let y = lerp(80.0, 520.0, i as f32 / n_stream as f32) + rng.uniform_f32(-14.0, 14.0);
        let amp = rng.uniform_f32(4.0, 10.0);
        let wl = rng.uniform_f32(140.0, 260.0);
        let ph = rng.uniform_f32(0.0, TAU);
        wavy_h(&mut pm, y, 34.0, 566.0, amp, wl, ph, 1.0, &stream);
    }

    // large loose eddies, two nested arcs each, spread over the quadrants
    let slots = [
        (170.0f32, 175.0f32),
        (430.0, 160.0),
        (165.0, 440.0),
        (430.0, 445.0),
        (300.0, 300.0),
    ];
    for i in 0..n_big {
        let (sx, sy) = slots[i % slots.len()];
        let cx = sx + rng.uniform_f32(-36.0, 36.0);
        let cy = sy + rng.uniform_f32(-36.0, 36.0);
        let r0 = rng.uniform_f32(78.0, 108.0);
        let a0 = rng.uniform_f32(0.0, TAU);
        let dir = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        spiral(&mut pm, cx, cy, r0, r0 * 0.42, a0, big_sweep * dir, 1.25, &ink);
        spiral(&mut pm, cx, cy, r0 * 0.78, r0 * 0.34, a0 + 0.5, big_sweep * 1.15 * dir, 1.15, &thin);
    }

    // mid-scale eddies
    let mut mid_pts: Vec<(f32, f32)> = Vec::new();
    for _ in 0..n_mid {
        let cx = rng.uniform_f32(80.0, 520.0);
        let cy = rng.uniform_f32(80.0, 520.0);
        let r0 = rng.uniform_f32(26.0, 44.0);
        let a0 = rng.uniform_f32(0.0, TAU);
        let dir = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        spiral(&mut pm, cx, cy, r0, r0 * 0.30, a0, mid_sweep * dir, 1.2, &ink);
        mid_pts.push((cx, cy));
    }

    // tight curls: mostly clustered around the mid eddies, a few anywhere
    let acc_i = rng.below(n_small);
    for i in 0..n_small {
        let clustered = i % 3 != 0 && !mid_pts.is_empty();
        let (cx, cy) = if clustered {
            let pick = rng.below(mid_pts.len());
            let m = mid_pts[pick];
            (
                (m.0 + rng.uniform_f32(-55.0, 55.0)).clamp(48.0, 552.0),
                (m.1 + rng.uniform_f32(-55.0, 55.0)).clamp(48.0, 552.0),
            )
        } else {
            (rng.uniform_f32(60.0, 540.0), rng.uniform_f32(60.0, 540.0))
        };
        let r0 = rng.uniform_f32(7.0, 15.0);
        let a0 = rng.uniform_f32(0.0, TAU);
        let dir = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let paint: &Paint<'static> = if i == acc_i { &acc } else { &thin };
        spiral(&mut pm, cx, cy, r0, r0 * 0.18, a0, tight_sweep * dir, 1.05, paint);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 8 — Karman vortex street behind a blunt body
// ---------------------------------------------------------------------------

pub fn vortex_street(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let flow = canvas::solid_a(pal.ink, 0.55);
    let whirl = canvas::solid_a(pal.ink, 0.82);
    let wash = canvas::solid_a(pal.ink, 0.05);
    let acc = canvas::solid(pal.accent);

    let bx = rng.uniform_f32(115.0, 165.0);
    let by = rng.uniform_f32(265.0, 335.0);
    let br = rng.uniform_f32(30.0, 42.0);
    let spacing = rng.uniform_f32(32.0, 42.0);
    let lane = rng.uniform_f32(24.0, 34.0);
    let n_v = rng.int(16, 24) as usize;
    let r_whirl = rng.uniform_f32(14.0, 19.0);
    let n_shear = rng.int(7, 11) as usize;
    let acc_i = rng.below(n_v);

    // upstream approach flow lines across the full plate height
    for i in 0..13 {
        let y = lerp(64.0, 536.0, i as f32 / 12.0) + rng.uniform_f32(-8.0, 8.0);
        let xe = (bx - br - 14.0).max(44.0);
        let amp = rng.uniform_f32(1.5, 4.0);
        let wl = rng.uniform_f32(120.0, 220.0);
        let ph = rng.uniform_f32(0.0, TAU);
        wavy_h(&mut pm, y, 30.0, xe, amp, wl, ph, 1.2, &flow);
    }

    // the blunt body
    canvas::fill_circle(&mut pm, s2(bx), s2(by), s2(br), &wash);
    sc(&mut pm, bx, by, br, 2.3, &ink);
    sc(&mut pm, bx, by, br * 0.55, 1.0, &flow);

    // wake shear lines above and below the street
    for side in [-1.0f32, 1.0f32] {
        for j in 0..n_shear {
            let y = by + side * (lane + 20.0 + j as f32 * 13.0 + rng.uniform_f32(-3.0, 3.0));
            if y < 34.0 || y > 566.0 {
                continue;
            }
            let amp = 3.0 + (j as f32 % 2.0);
            let wl = rng.uniform_f32(90.0, 150.0);
            let ph = rng.uniform_f32(0.0, TAU);
            wavy_h(&mut pm, y, bx - 10.0, 572.0, amp, wl, ph, 1.25, &flow);
        }
    }

    // faint dashed wake centreline between the rows
    let mut wx = bx + br + 8.0;
    while wx < 566.0 {
        ln(&mut pm, wx, by, (wx + 11.0).min(566.0), by, 1.0, &flow);
        wx += 19.0;
    }

    // staggered spiral whirls, alternating spin like the shedding
    for i in 0..n_v {
        let side = if i % 2 == 0 { -1.0f32 } else { 1.0f32 };
        let x = bx + br + 26.0 + i as f32 * spacing;
        if x > 568.0 {
            break;
        }
        let y = by + side * lane + rng.uniform_f32(-3.0, 3.0);
        let spin = side * if rng.bernoulli(0.85) { 1.0 } else { -1.0 };
        let a0 = rng.uniform_f32(0.0, TAU);
        let sweep = spin * rng.uniform_f32(8.0, 11.5);
        if i == acc_i {
            spiral(&mut pm, x, y, r_whirl, 2.4, a0, sweep, 1.9, &acc);
        } else {
            spiral(&mut pm, x, y, r_whirl, 2.4, a0, sweep, 1.6, &whirl);
        }
        if i % 3 == 0 {
            sc(&mut pm, x, y, r_whirl * 1.6, 1.0, &flow);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 9 — bow wake: nested V fronts from a point on one edge
// ---------------------------------------------------------------------------

pub fn wake(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let front = canvas::solid_a(pal.ink, 0.62);
    let tick = canvas::solid_a(pal.muted, 0.5);
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);

    let ax = rng.uniform_f32(42.0, 85.0);
    let ay = rng.uniform_f32(235.0, 365.0);
    let n_front = rng.int(20, 27) as usize;
    let curv = rng.uniform_f32(1.05, 1.75);
    let spread_k = rng.uniform_f32(0.85, 1.25);
    let sy_max = rng.uniform_f32(330.0, 420.0);
    let n_tick = rng.int(90, 150) as usize;
    let n_acc = rng.int(2, 4) as usize;

    // front geometry: end x, lateral spread, curvature exponent
    let mut fronts: Vec<(f32, f32, f32)> = Vec::with_capacity(n_front);
    for i in 0..n_front {
        let t = (i as f32 + 1.0) / n_front as f32;
        let ex = lerp(ax + 70.0, 566.0, t.powf(0.92));
        let sy = sy_max * t.powf(spread_k);
        let k = curv + i as f32 * 0.03;
        fronts.push((ex, sy, k));
    }
    let accs = rng.sample_indices(n_front, n_acc.min(n_front));

    // nested V-lines, curvature varying between lines
    for (i, &(ex, sy, k)) in fronts.iter().enumerate() {
        for side in [-1.0f32, 1.0f32] {
            let mut pts = Vec::with_capacity(26);
            for j in 0..26 {
                let p = j as f32 / 25.0;
                pts.push((lerp(ax, ex, p), ay + side * sy * p.powf(k)));
            }
            if accs.contains(&i) {
                pl(&mut pm, &pts, 1.5, &acc);
            } else {
                pl(&mut pm, &pts, 1.15, &front);
            }
        }
    }

    // tiny wave-crest glints riding between the fronts
    for _ in 0..n_tick {
        let fi = rng.below(fronts.len());
        let (ex, sy, k) = fronts[fi];
        let side = if rng.bernoulli(0.5) { -1.0f32 } else { 1.0f32 };
        let p = rng.uniform_f32(0.3, 0.95);
        let x = lerp(ax, ex, p);
        let y = ay + side * sy * p.powf(k);
        let r = rng.uniform_f32(3.0, 7.0);
        let a0 = rng.uniform_f32(0.0, TAU);
        arc(&mut pm, x, y, r, a0, a0 + 2.2, 0.9, &tick);
    }

    // the disturber at the apex
    sc(&mut pm, ax, ay, 8.0, 1.8, &ink);
    fc(&mut pm, ax, ay, 2.8, &acc);
    sc(&mut pm, ax, ay, 12.5, 1.0, &acc);
    pm
}

// ---------------------------------------------------------------------------
// species 10 — diffraction halo: off-centre rings with one accent order
// ---------------------------------------------------------------------------

pub fn halo(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ring = canvas::solid_a(pal.ink, 0.40);
    let ring2 = canvas::solid_a(pal.ink, 0.55);
    let glint = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);

    let cx = rng.uniform_f32(190.0, 410.0);
    let cy = rng.uniform_f32(190.0, 410.0);
    let n_rings = rng.int(11, 15) as usize;
    let r0 = rng.uniform_f32(34.0, 58.0);
    let r_max = rng.uniform_f32(380.0, 500.0);
    let n_glint = rng.int(110, 170) as usize;
    let acc_i = rng.below(n_rings);

    for i in 0..n_rings {
        let t = i as f32 / (n_rings - 1) as f32;
        let r = lerp(r0, r_max, t);
        if i == acc_i {
            sc(&mut pm, cx, cy, r, 2.6, &acc);
        } else if (n_rings - i) % 3 == 0 {
            sc(&mut pm, cx, cy, r, 1.3, &ring2);
        } else {
            sc(&mut pm, cx, cy, r, 1.15, &ring);
        }
    }

    // tiny radial glints between the rings
    for _ in 0..n_glint {
        let r = rng.uniform_f32(r0 + 6.0, r_max - 4.0);
        let a = rng.uniform_f32(0.0, TAU);
        let (ca, sa) = (a.cos(), a.sin());
        let len = rng.uniform_f32(3.5, 8.5);
        let x0 = cx + r * ca;
        let y0 = cy + r * sa;
        let is_acc = rng.bernoulli(0.12);
        let paint: &Paint<'static> = if is_acc { &acc } else { &glint };
        ln(&mut pm, x0 - ca * len * 0.5, y0 - sa * len * 0.5, x0 + ca * len * 0.5, y0 + sa * len * 0.5, 1.2, paint);
    }

    // scattered scattering dots
    for _ in 0..44 {
        let r = rng.uniform_f32(r0, r_max);
        let a = rng.uniform_f32(0.0, TAU);
        let dr = rng.uniform_f32(0.6, 1.3);
        fc(&mut pm, cx + r * a.cos(), cy + r * a.sin(), dr, &glint);
    }

    // the scattering centre
    fc(&mut pm, cx, cy, 3.0, &glint);
    sc(&mut pm, cx, cy, 8.0, 1.4, &glint);
    pm
}

// ---------------------------------------------------------------------------
// species 11 — thin-film iridescence: curved gradient bands
// ---------------------------------------------------------------------------

pub fn iridescence(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let sep = canvas::solid(pal.ink);

    let n_bands = rng.int(8, 12) as usize;
    let bulge = rng.uniform_f32(20.0, 60.0);
    let sep_w = rng.uniform_f32(5.0, 11.0);
    let ncyc = rng.uniform_f32(0.8, 2.2);
    let phase = rng.uniform_f32(0.0, TAU);
    let y_top = rng.uniform_f32(30.0, 46.0);
    let y_bot = rng.uniform_f32(554.0, 570.0);
    let band_h = (y_bot - y_top) / n_bands as f32;

    // band boundary shape factors: alternating curvature direction
    let mut shape: Vec<f32> = Vec::with_capacity(n_bands + 1);
    let mut alt = if rng.bernoulli(0.5) { 1.0f32 } else { -1.0f32 };
    for _ in 0..(n_bands + 1) {
        shape.push(alt * rng.uniform_f32(0.35, 1.0));
        alt = -alt;
    }

    let n_steps = 88usize;
    let dx = 540.0 / n_steps as f32;
    for b in 0..n_bands {
        for j in 0..n_steps {
            let u = j as f32 / n_steps as f32;
            let x = 30.0 + u * 540.0;
            let yj = y_top + b as f32 * band_h + bulge * shape[b] * (PI * u).sin();
            let yj1 = y_top + (b + 1) as f32 * band_h + bulge * shape[b + 1] * (PI * u).sin();
            let (ya, yb) = if yj < yj1 { (yj, yj1) } else { (yj1, yj) };
            let h = (yb - ya) - sep_w;
            if h < 2.0 {
                continue;
            }
            // colour interpolated along the band axis between ink/accent/muted
            let cyc = 0.5 - 0.5 * (u * ncyc * TAU + phase).cos();
            let cyc2 = 0.5 - 0.5 * ((u * ncyc + 0.5) * TAU + phase).cos();
            let c = crate::palette::lerp(
                crate::palette::lerp(pal.ink, pal.accent, cyc as f64),
                pal.muted,
                (cyc2 * 0.45) as f64,
            );
            let alpha = lerp(0.5, 0.8, cyc);
            let paint = canvas::solid_a(c, alpha);
            ln(&mut pm, x, ya + sep_w * 0.5, x, ya + sep_w * 0.5 + h, dx * 1.15, &paint);
        }
        // thin ink separator along both boundaries of the band
        let mut pts = Vec::with_capacity(n_steps + 1);
        for j in 0..=n_steps {
            let u = j as f32 / n_steps as f32;
            pts.push((
                30.0 + u * 540.0,
                y_top + b as f32 * band_h + bulge * shape[b] * (PI * u).sin(),
            ));
        }
        pl(&mut pm, &pts, 1.1, &sep);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 12 — anisotropy field: orientation texture with fBm density
// ---------------------------------------------------------------------------

pub fn anisotropy(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let p_hi = canvas::solid_a(pal.ink, 0.8);
    let p_mid = canvas::solid_a(pal.ink, 0.6);
    let p_lo = canvas::solid_a(pal.ink, 0.45);
    let acc = canvas::solid(pal.accent);

    let base_ang = rng.uniform_f32(0.0, PI);
    let warp_amp = rng.uniform_f32(0.45, 1.05);
    let warp_len = rng.uniform_f32(240.0, 460.0);
    let ph1 = rng.uniform_f32(0.0, TAU);
    let ph2 = rng.uniform_f32(0.0, TAU);
    let dens_cut = rng.uniform_f32(0.28, 0.42);
    let n_strokes = rng.int(1200, 1700) as usize;
    let fsize = 96usize;
    let dens = canvas::fbm(rng, fsize, 4, 5);

    let n_acc = rng.int(14, 26) as usize;
    let mut acc_pts: Vec<(f32, f32, f32)> = Vec::new();
    for _ in 0..n_strokes {
        let x = rng.uniform_f32(34.0, 566.0);
        let y = rng.uniform_f32(34.0, 566.0);
        let fx = (x - 30.0) / 540.0 * (fsize - 1) as f32;
        let fy = (y - 30.0) / 540.0 * (fsize - 1) as f32;
        let d = canvas::sample_bilinear(&dens, fsize, fsize, fx, fy);
        if d < dens_cut {
            continue;
        }
        let jit = rng.uniform_f32(-0.13, 0.13);
        let ang = base_ang
            + warp_amp * ((x / warp_len * TAU + ph1).sin() * 0.7
                + (y / warp_len * 1.31 * TAU + ph2).cos() * 0.5)
            + jit;
        let len_k = rng.uniform_f32(0.7, 1.3);
        let l = lerp(7.0, 17.0, d) * len_k;
        let (ca, sa) = (ang.cos(), ang.sin());
        let paint: &Paint<'static> = if d > 0.62 {
            &p_hi
        } else if d > 0.45 {
            &p_mid
        } else {
            &p_lo
        };
        ln(&mut pm, x - ca * l * 0.5, y - sa * l * 0.5, x + ca * l * 0.5, y + sa * l * 0.5, 1.25, paint);
        if d > 0.7 && acc_pts.len() < n_acc && rng.bernoulli(0.06) {
            acc_pts.push((x, y, ang));
        }
    }
    for (x, y, ang) in acc_pts {
        let (ca, sa) = (ang.cos(), ang.sin());
        ln(&mut pm, x - ca * 5.0, y - sa * 5.0, x + ca * 5.0, y + sa * 5.0, 1.7, &acc);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 13 — shear zones: strata cut and offset across two faults
// ---------------------------------------------------------------------------

pub fn shear(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let stratum = canvas::solid_a(pal.ink, 0.72);
    let feather = canvas::solid_a(pal.muted, 0.5);
    let acc = canvas::solid(pal.accent);

    let n_lines = rng.int(26, 34) as usize;
    let f_main = rng.uniform_f32(230.0, 380.0);
    let max_jump = rng.uniform_f32(60.0, 120.0);
    let powj = rng.uniform_f32(0.6, 1.4);
    let mut f_sec = rng.uniform_f32(80.0, 520.0);
    if (f_sec - f_main).abs() < 110.0 {
        f_sec = if f_main > 300.0 { f_main - 150.0 } else { f_main + 150.0 };
    }
    let sec_jump = max_jump * rng.uniform_f32(0.2, 0.4);
    let sec_sign = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let n_feather = rng.int(26, 44) as usize;
    let fault_amp = rng.uniform_f32(5.0, 12.0);
    let fault_wl = rng.uniform_f32(150.0, 260.0);
    let fph = rng.uniform_f32(0.0, TAU);

    // order the two faults along x
    let (f1, j1, f2, j2) = if f_main <= f_sec {
        (f_main, max_jump, f_sec, sec_jump * sec_sign)
    } else {
        (f_sec, sec_jump * sec_sign, f_main, max_jump)
    };

    // strata: three pieces per line, offset progressively after each fault
    for i in 0..n_lines {
        let t = i as f32 / (n_lines - 1) as f32;
        let y = lerp(42.0, 558.0, t);
        let o1 = j1 * t.powf(powj);
        let o2 = j2 * t.powf(powj);
        let xa = (f1 - 70.0).max(36.0);
        let seg1 = [(30.0, y), (xa, y), (f1 - 7.0, y + o1 * 0.15)];
        pl(&mut pm, &seg1, 1.2, &stratum);
        let mid1 = (f1 + 70.0).min(f2 - 40.0);
        let seg2 = [
            (f1 + 7.0, y + o1 * 0.85),
            (mid1, y + o1),
            (f2 - 7.0, y + o1 + o2 * 0.15),
        ];
        pl(&mut pm, &seg2, 1.2, &stratum);
        let xc = (f2 + 70.0).min(564.0);
        let seg3 = [(f2 + 7.0, y + o1 + o2 * 0.85), (xc, y + o1 + o2), (570.0, y + o1 + o2)];
        pl(&mut pm, &seg3, 1.2, &stratum);
    }

    // the main fault: wavy accent line; the secondary fault fainter
    let mut fpts = Vec::new();
    for j in 0..40 {
        let yy = lerp(36.0, 564.0, j as f32 / 39.0);
        fpts.push((f1 + fault_amp * (yy / fault_wl * TAU + fph).sin(), yy));
    }
    pl(&mut pm, &fpts, 2.3, &acc);
    let mut fpts2 = Vec::new();
    for j in 0..30 {
        let yy = lerp(36.0, 564.0, j as f32 / 29.0);
        fpts2.push((f2 + fault_amp * 0.7 * (yy / fault_wl * TAU + fph * 1.3).sin(), yy));
    }
    pl(&mut pm, &fpts2, 1.4, &stratum);

    // feather cracks hanging off the main fault
    for _ in 0..n_feather {
        let yy = rng.uniform_f32(50.0, 550.0);
        let side = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let x = f1 + side * rng.uniform_f32(10.0, 34.0);
        let dx = side * rng.uniform_f32(6.0, 18.0);
        let dy = rng.uniform_f32(5.0, 16.0);
        ln(&mut pm, x, yy, x + dx, yy + dy, 0.9, &feather);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 14 — bow shock: nested hyperbolas, empty cone, trailing wake
// ---------------------------------------------------------------------------

pub fn bow(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let front = canvas::solid_a(pal.ink, 0.68);
    let micro = canvas::solid_a(pal.ink, 0.32);
    let wakep = canvas::solid_a(pal.ink, 0.55);
    let acc = canvas::solid(pal.accent);

    let cx = rng.uniform_f32(285.0, 345.0);
    let cy = rng.uniform_f32(255.0, 345.0);
    let lead = rng.uniform_f32(42.0, 70.0);
    let nose_min = rng.uniform_f32(42.0, 70.0);
    let n_front = rng.int(12, 17) as usize;
    let spread_r = rng.uniform_f32(190.0, 250.0);
    let n_wake = rng.int(16, 24) as usize;
    let gap = (cx - lead - nose_min) / (n_front as f32 - 1.0).max(1.0);

    // nested hyperbolic fronts; the innermost (the shock itself) is accent
    for k in 0..n_front {
        let tk = k as f32 / (n_front as f32 - 1.0).max(1.0);
        let nose = cx - lead - k as f32 * gap;
        let a_k = gap * 2.4;
        let b_k = spread_r * (0.35 + 0.65 * tk);
        let rmax = 252.0f32.min(spread_r * 1.05);
        let n = 56;
        let mut pts = Vec::with_capacity(n);
        for j in 0..n {
            let u = j as f32 / (n - 1) as f32;
            let dy = -rmax + u * 2.0 * rmax;
            let s = (1.0 + (dy * dy) / (b_k * b_k)).sqrt();
            pts.push((nose - a_k * (s - 1.0), cy + dy));
        }
        if k == 0 {
            pl(&mut pm, &pts, 2.0, &acc);
        } else {
            pl(&mut pm, &pts, 1.4, &front);
        }
        // weak reflected micro-fronts between the main ones
        if k + 1 < n_front {
            let nose2 = nose - gap * 0.5;
            let a2 = gap * 1.6;
            let mut pts2 = Vec::new();
            for j in 0..36 {
                let u = j as f32 / 35.0;
                let dy = -rmax * 0.55 + u * 1.1 * rmax;
                let s = (1.0 + (dy * dy) / (b_k * b_k)).sqrt();
                pts2.push((nose2 - a2 * (s - 1.0), cy + dy));
            }
            pl(&mut pm, &pts2, 1.1, &micro);
        }
    }

    // wake lines trailing the body to the right edge
    let dy_max = rng.uniform_f32(190.0, 240.0);
    for j in 0..n_wake {
        let _side = if j % 2 == 0 { 1.0f32 } else { -1.0f32 };
        let mag = lerp(18.0, dy_max, ((j / 2) as f32 + 0.5) / ((n_wake as f32 + 1.0) * 0.5));
        ln(&mut pm, cx + 10.0, cy + mag * 0.42, 574.0, cy + mag, 1.35, &wakep);
    }

    // speed ticks trailing the body (motion notation)
    let n_tick = rng.int(10, 16) as usize;
    for t in 0..n_tick {
        let tx = cx + 18.0 + t as f32 * 5.5;
        if tx > 574.0 {
            break;
        }
        ln(&mut pm, tx, cy - 3.0, tx + 3.0, cy, 1.0, &micro);
    }

    // the moving body — the cone interior stays nearly empty
    fc(&mut pm, cx, cy, 4.5, &acc);
    sc(&mut pm, cx, cy, 7.5, 1.4, &front);
    pm
}

// ---------------------------------------------------------------------------
// species 15 — convection plumes: wavy thermal columns with bulbous heads
// ---------------------------------------------------------------------------

pub fn convection(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let stem = canvas::solid_a(pal.ink, 0.7);
    let echo = canvas::solid_a(pal.ink, 0.34);
    let strata = canvas::solid_a(pal.muted, 0.22);
    let acc = canvas::solid(pal.accent);

    let n_col = rng.int(8, 12) as usize;
    let amp = rng.uniform_f32(8.0, 17.0);
    let wl = rng.uniform_f32(95.0, 175.0);
    let head_r = rng.uniform_f32(6.5, 11.0);
    let n_strat = rng.int(8, 12) as usize;
    let n_bub = rng.int(90, 150) as usize;
    let acc_col = rng.below(n_col);

    // faint background thermal strata
    for i in 0..n_strat {
        let y = lerp(52.0, 548.0, i as f32 / (n_strat - 1) as f32);
        let ph = rng.uniform_f32(0.0, TAU);
        let swl = rng.uniform_f32(170.0, 330.0);
        wavy_h(&mut pm, y, 32.0, 568.0, 2.8, swl, ph, 1.0, &strata);
    }

    // plume columns, alternating rise and sink
    for c in 0..n_col {
        let x = lerp(58.0, 542.0, c as f32 / (n_col - 1) as f32) + rng.uniform_f32(-7.0, 7.0);
        let up = c % 2 == 0;
        let ph = rng.uniform_f32(0.0, TAU);
        let s_amp = if up { amp } else { -amp };
        wavy_v(&mut pm, x, 66.0, 534.0, s_amp, wl, ph, 1.3, &stem);
        let e_off = if up { -9.0 } else { 9.0 };
        wavy_v(&mut pm, x + e_off, 80.0, 520.0, amp * 0.7, wl, ph + 1.2, 1.0, &echo);

        // bulbous head at the travel end: two stacked circles
        let hy = if up { 66.0 } else { 534.0 };
        let hr = head_r * rng.uniform_f32(0.85, 1.25);
        let paint: &Paint<'static> = if c == acc_col { &acc } else { &ink };
        sc(&mut pm, x, hy, hr, 1.7, paint);
        let hy2 = if up { hy + hr * 1.5 } else { hy - hr * 1.5 };
        sc(&mut pm, x, hy2, hr * 0.55, 1.2, paint);

        // entrainment ticks along the stem
        let n_t = rng.int(2, 5) as usize;
        for _ in 0..n_t {
            let ty = rng.uniform_f32(130.0, 470.0);
            let side = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
            let l = rng.uniform_f32(7.0, 16.0);
            let dy = rng.uniform_f32(-4.0, 4.0);
            ln(&mut pm, x, ty, x + side * l, ty + dy, 1.0, &echo);
        }
    }

    // rising bubbles between the columns
    for _ in 0..n_bub {
        let x = rng.uniform_f32(50.0, 550.0);
        let y = rng.uniform_f32(60.0, 540.0);
        let r = rng.uniform_f32(0.8, 2.4);
        if rng.bernoulli(0.5) {
            fc(&mut pm, x, y, r, &stem);
        } else {
            sc(&mut pm, x, y, r, 0.8, &echo);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// registry
// ---------------------------------------------------------------------------

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "shock_diamond",
        label: "SHOCK DIAMONDS - MACH DISCS",
        families: &["oxblood", "charcoal"],
        draw: shock_diamond,
    },
    EngineDef {
        name: "diffusion_front",
        label: "REACTION FRONT - MOVING BOUNDARY",
        families: &["carnelian", "bone"],
        draw: diffusion_front,
    },
    EngineDef {
        name: "electrostatic",
        label: "ELECTROSTATIC FIELD LINES - CHARGE DIPOLE",
        families: &["indigo", "ultramarine", "ivory"],
        draw: electrostatic,
    },
    EngineDef {
        name: "magnetosphere",
        label: "DIPOLE FIELD LINES - MAGNETOSPHERE",
        families: &["night", "abyss"],
        draw: magnetosphere,
    },
    EngineDef {
        name: "plasma_lattice",
        label: "PLASMA CRYSTAL - DUSTY COULOMB GRID",
        families: &["charcoal", "salt"],
        draw: plasma_lattice,
    },
    EngineDef {
        name: "ink_dispersion",
        label: "SOLUTE PLUME - ADVECTION-DIFFUSION",
        families: &["sakura", "bone"],
        draw: ink_dispersion,
    },
    EngineDef {
        name: "turbulence_cascade",
        label: "TURBULENCE CASCADE - EDDY SPECTRUM",
        families: &["charcoal", "ice", "ultramarine"],
        draw: turbulence_cascade,
    },
    EngineDef {
        name: "vortex_street",
        label: "KARMAN VORTEX STREET - ALTERNATING SHEDDING",
        families: &["coldblue", "glacier"],
        draw: vortex_street,
    },
    EngineDef {
        name: "wake",
        label: "BOW WAKE - SURFACE WAVE FRONTS",
        families: &["glacier", "ivory"],
        draw: wake,
    },
    EngineDef {
        name: "halo",
        label: "DIFFRACTION HALO - ANGULAR SCATTER",
        families: &["rye", "bone"],
        draw: halo,
    },
    EngineDef {
        name: "iridescence",
        label: "THIN-FILM IRIDESCENCE - GRADIENT BANDS",
        families: &["sakura", "plum", "glacier"],
        draw: iridescence,
    },
    EngineDef {
        name: "anisotropy",
        label: "ANISOTROPY FIELD - ORIENTATION TEXTURE",
        families: &["bone", "moss"],
        draw: anisotropy,
    },
    EngineDef {
        name: "shear",
        label: "SHEAR ZONES - FAULTED STRATA",
        families: &["sepia", "oxblood"],
        draw: shear,
    },
    EngineDef {
        name: "bow",
        label: "BOW SHOCK - SUPERSONIC FRONT",
        families: &["coldblue", "night"],
        draw: bow,
    },
    EngineDef {
        name: "convection",
        label: "CONVECTION PLUMES - THERMAL COLUMNS",
        families: &["oxblood", "forest"],
        draw: convection,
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
        assert_eq!(DEFS.len(), 15, "must contribute exactly 15 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
