//! SCHOOL S02 — FIELD (slice C): fifteen design species.
//!
//! Design language: the physics field-lab plate — wave trains, boundary
//! flows, resonant cavities and diffusive swarms, each rendered as a
//! quiet full-plate figure in thin ink with exactly one restrained
//! accent.  Rows of decaying Rayleigh sinusoids phase-locked down the
//! depth axis; a channel of stacked S-shaped velocity profiles; the
//! hyperbolic separatrix web of a magnetic reconnection X-point;
//! alternating-weight Helmholtz rings around a resonant dot; a diagonal
//! crisp-cross lattice of Faraday almonds with seeded cell dots; a
//! vibrated granular bed piling into antinode mounds under one
//! convection curl; a shimmering aurora curtain whose column heights
//! ride a fold curve; thin rippled bands of noctilucent cloud; steam
//! wisps rising full-height with fading ends; a capsule of contour-only
//! lava lamp blobs and droplets; a tearing-mode chain of nested
//! magnetic islands along a slanted axis; edge-arced plasma tongues
//! with nested lobes; a dendritic crystallization front growing inward
//! from the plate rim; an osmotic membrane between a dense and a
//! sparse solute field; and a cloud of Lévy-flavored Brownian walks.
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
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

const PI_F: f32 = std::f32::consts::PI;
const TAU_F: f32 = std::f32::consts::TAU;
const TAU_D: f64 = std::f64::consts::TAU;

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
    canvas::line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w.max(0.3)), p);
}

/// Polyline in logical units.
fn pl(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, p: &Paint<'static>) {
    if pts.len() < 2 {
        return;
    }
    let dev: Vec<(f32, f32)> = pts.iter().map(|&q| (s2(q.0), s2(q.1))).collect();
    canvas::polyline(pm, &dev, s2(w.max(0.3)), p);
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
fn arcpts(cx: f32, cy: f32, r: f32, a0: f64, a1: f64, n: usize) -> Vec<(f32, f32)> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            (cx + r * a.cos() as f32, cy + r * a.sin() as f32)
        })
        .collect()
}

/// Sampled rotated ellipse (closed) in logical units.
fn ell_pts(cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, n: usize) -> Vec<(f32, f32)> {
    let n = n.max(8);
    let (s, c) = (rot.sin(), rot.cos());
    let mut v: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let t = TAU_F * i as f32 / n as f32;
            let ex = rx * t.cos();
            let ey = ry * t.sin();
            (cx + ex * c - ey * s, cy + ex * s + ey * c)
        })
        .collect();
    if let Some(&(fx, fy)) = v.first() {
        v.push((fx, fy));
    }
    v
}

/// Sampled quadratic bezier from (x0,y0) to (x1,y1) through ctrl.
fn qbez(x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32, n: usize) -> Vec<(f32, f32)> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            (
                u * u * x0 + 2.0 * u * t * cx + t * t * x1,
                u * u * y0 + 2.0 * u * t * cy + t * t * y1,
            )
        })
        .collect()
}

/// Filled polygon (winding) in logical units.
fn fill_poly(pm: &mut Pixmap, pts: &[(f32, f32)], p: &Paint<'static>) {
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

/// Dashed straight line in logical units.
fn dashed_line(
    pm: &mut Pixmap,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    dash: f32,
    gap: f32,
    w: f32,
    p: &Paint<'static>,
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.5 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let mut t = 0.0f32;
    let mut on = true;
    while t < len {
        let seg = if on { dash.max(1.0) } else { gap.max(1.0) };
        let t2 = (t + seg).min(len);
        if on {
            ln(pm, x0 + ux * t, y0 + uy * t, x0 + ux * t2, y0 + uy * t2, w, p);
        }
        t = t2;
        on = !on;
    }
}

/// Arrowhead at (x, y) pointing along `ang`.
fn head_at(pm: &mut Pixmap, x: f32, y: f32, ang: f32, size: f32, w: f32, p: &Paint<'static>) {
    let a1 = ang + 0.42;
    let a2 = ang - 0.42;
    ln(pm, x, y, x - size * a1.cos(), y - size * a1.sin(), w, p);
    ln(pm, x, y, x - size * a2.cos(), y - size * a2.sin(), w, p);
}

/// Shaft plus head, in logical units.
fn arrow(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, size: f32, w: f32, p: &Paint<'static>) {
    ln(pm, x0, y0, x1, y1, w, p);
    let ang = (y1 - y0).atan2(x1 - x0);
    head_at(pm, x1, y1, ang, size, w, p);
}

// ---------------------------------------------------------------------------
// species 1 — Rayleigh surface waves: rows of decaying sinusoids,
// phase-locked along vertical crest columns, amplitude e-folding with
// depth.  Seed draws: row count, wavelength, top amplitude, decay rate,
// phase, tick cadence.
// ---------------------------------------------------------------------------

pub fn rayleigh_wave(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rows = rng.int(20, 30) as usize;
    let lambda = rng.uniform_f32(150.0, 235.0);
    let amp0 = rng.uniform_f32(15.0, 30.0);
    let decay = rng.uniform_f32(1.7, 3.1);
    let ph0 = rng.uniform_f32(0.0, TAU_F);
    let tick_every = rng.int(3, 5) as usize;

    let x0 = 44.0;
    let x1 = 558.0;
    let ytop = 58.0;
    let ybot = 542.0;
    let row_h = (ybot - ytop) / rows as f32;
    let k = TAU_F / lambda;

    let ink = canvas::solid_a(pal.ink, 0.72);
    let accent = canvas::solid_a(pal.accent, 0.9);
    let faint = canvas::solid_a(pal.ink, 0.32);
    let axis = canvas::solid_a(pal.ink, 0.45);

    // depth axis with ticks (instrument convention)
    ln(&mut pm, 34.0, ytop, 34.0, ybot, 1.1, &axis);
    for r in 0..rows {
        if r % tick_every.max(1) == 0 {
            let yc = ytop + row_h * (r as f32 + 0.5);
            ln(&mut pm, 34.0, yc, 39.0, yc, 1.1, &axis);
        }
    }

    // crest columns — phase alignment made visible
    let mut cph = ph0 + PI_F * 0.5;
    let span = k * (x1 - x0);
    while cph < span {
        let cxp = x0 + cph / k;
        if cxp > x0 + 6.0 && cxp < x1 - 6.0 {
            ln(&mut pm, cxp, ytop + row_h * 0.5, cxp, ybot - row_h * 0.5, 0.9, &faint);
        }
        cph += TAU_F;
    }

    // rows of decaying sinusoids, all sharing one phase
    for r in 0..rows {
        let t = if rows > 1 {
            r as f32 / (rows - 1) as f32
        } else {
            0.0
        };
        let amp = amp0 * (-decay * t).exp();
        let yc = ytop + row_h * (r as f32 + 0.5);
        let n = 72;
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let x = lerp(x0, x1, i as f32 / n as f32);
            let y = yc + amp * (k * (x - x0) + ph0).sin();
            pts.push((x, y));
        }
        if r == 0 {
            pl(&mut pm, &pts, 1.9, &accent);
        } else {
            pl(&mut pm, &pts, 1.35, &ink);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 2 — boundary layer: a channel outline filled with stacked
// S-shaped velocity profiles that develop along the flow, thin ink with
// velocity ticks and one accent profile.  Seed draws: profile count, S
// exponent, amplitude range, accent index.
// ---------------------------------------------------------------------------

pub fn boundary_layer(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = rng.int(20, 28) as usize;
    let sharp = rng.uniform_f32(0.65, 1.5);
    let amax = rng.uniform_f32(52.0, 72.0);
    let amin = rng.uniform_f32(14.0, 24.0);
    let acc = rng.below(n);

    let chx = 56.0;
    let chy = 72.0;
    let chw = 488.0;
    let chh = 456.0;
    let frame = canvas::solid_a(pal.ink, 0.62);
    sr(&mut pm, chx, chy, chw, chh, 1.4, &frame);

    let y0 = chy + 24.0;
    let y1 = chy + chh - 24.0;
    let px0 = chx + 34.0;
    // keep every profile tip inside the right wall
    let px1 = chx + chw - 14.0 - amax;
    let span = (px1 - px0).max(60.0);
    let ink = canvas::solid_a(pal.ink, 0.68);
    let echo = canvas::solid_a(pal.muted, 0.34);
    let accent = canvas::solid_a(pal.accent, 0.88);
    let tickp = canvas::solid_a(pal.ink, 0.4);
    let dotp = canvas::solid_a(pal.ink, 0.55);

    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        let xi = px0 + span * f;
        let ai = amin + (amax - amin) * f.powf(1.15);
        let steps = 40;
        let mut pts = Vec::with_capacity(steps + 1);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let u = t * t * (3.0 - 2.0 * t);
            let uu = u.powf(sharp);
            let y = lerp(y1, y0, t); // t = 0 at the bottom wall
            pts.push((xi + ai * uu, y));
        }
        let off: Vec<(f32, f32)> = pts.iter().map(|&q| (q.0 - 3.5, q.1)).collect();
        pl(&mut pm, &off, 1.1, &echo);
        if i == acc {
            pl(&mut pm, &pts, 1.8, &accent);
        } else {
            pl(&mut pm, &pts, 1.4, &ink);
        }
        if let Some(&(tx, ty)) = pts.last() {
            fc(&mut pm, tx, ty, 1.4, &dotp);
        }
        // velocity ticks riding each profile
        for &tt in &[0.22f32, 0.38, 0.54, 0.70, 0.86] {
            let u = tt * tt * (3.0 - 2.0 * tt);
            let uu = u.powf(sharp);
            let y = lerp(y1, y0, tt);
            let xa = xi + ai * uu;
            ln(&mut pm, xa, y, xa + 5.0 + 4.0 * uu, y, 1.1, &tickp);
        }
    }

    // inlet arrows at the left edge
    let nay = 4;
    for j in 0..nay {
        let yy = lerp(y0 + 12.0, y1 - 12.0, (j as f32 + 0.5) / nay as f32);
        arrow(&mut pm, chx + 5.0, yy, chx + 25.0, yy, 4.5, 1.2, &tickp);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 3 — magnetic reconnection: hyperbolic field lines through a
// central X (two families, x-opening and y-opening), inflow arrows
// above/below, outflow jets left/right, accent X at the null.  Seed
// draws: null position, line count, innermost flux, geometric growth,
// anisotropy.
// ---------------------------------------------------------------------------

pub fn magnetic_reconnection(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = rng.uniform_f32(278.0, 322.0);
    let cy = rng.uniform_f32(278.0, 322.0);
    let nf = rng.int(8, 13) as usize;
    let c0 = rng.uniform_f32(16.0, 30.0);
    let grow = rng.uniform_f32(1.24, 1.42);
    let kx = rng.uniform_f32(0.85, 1.25);
    let ky = rng.uniform_f32(0.85, 1.25);
    let joff = rng.uniform_f32(100.0, 132.0);

    let ink = canvas::solid_a(pal.ink, 0.78);
    let thin = canvas::solid_a(pal.ink, 0.52);
    let jet = canvas::solid_a(pal.ink, 0.85);
    let accent = canvas::solid_a(pal.accent, 0.9);
    let lim = 236.0;
    let n = 30;

    // outflow family: (kx dx)^2 - (ky dy)^2 = c, opening along x
    let mut c = c0;
    for i in 0..nf {
        let p = if i < 2 { &thin } else { &ink };
        let w = if i < 2 { 1.4 } else { 1.7 };
        let x_start = cx + c.sqrt() / kx + 1.0;
        for &sgn in &[-1.0f32, 1.0f32] {
            let mut pts = Vec::new();
            let mut pts2 = Vec::new();
            for s in 0..=n {
                let x = lerp(x_start, cx + lim, s as f32 / n as f32);
                let arg = (kx * (x - cx)).powi(2) - c;
                if arg < 0.0 {
                    continue;
                }
                let y = cy + sgn * arg.sqrt() / ky;
                if y < cy - lim || y > cy + lim {
                    break;
                }
                pts.push((x, y));
                pts2.push((2.0 * cx - x, y));
            }
            pl(&mut pm, &pts, w, p);
            pl(&mut pm, &pts2, w, p);
        }
        c *= grow;
    }

    // inflow family: (ky dy)^2 - (kx dx)^2 = c, opening along y
    let mut c = c0;
    for i in 0..nf {
        let p = if i < 2 { &thin } else { &ink };
        let w = if i < 2 { 1.4 } else { 1.7 };
        let y_start = cy + c.sqrt() / ky + 1.0;
        for &sgn in &[-1.0f32, 1.0f32] {
            let mut pts = Vec::new();
            let mut pts2 = Vec::new();
            for s in 0..=n {
                let y = lerp(y_start, cy + lim, s as f32 / n as f32);
                let arg = (ky * (y - cy)).powi(2) - c;
                if arg < 0.0 {
                    continue;
                }
                let x = cx + sgn * arg.sqrt() / kx;
                if x < cx - lim || x > cx + lim {
                    break;
                }
                pts.push((x, y));
                pts2.push((x, 2.0 * cy - y));
            }
            pl(&mut pm, &pts, w, p);
            pl(&mut pm, &pts2, w, p);
        }
        c *= grow;
    }

    // inflow arrows above and below the null
    for j in 0..3 {
        let xx = cx + (j as f32 - 1.0) * joff;
        arrow(&mut pm, xx, cy - 182.0, xx, cy - 132.0, 7.0, 1.5, &jet);
        arrow(&mut pm, xx, cy + 182.0, xx, cy + 132.0, 7.0, 1.5, &jet);
    }
    // outflow jets left and right
    let jl = rng.uniform_f32(58.0, 92.0);
    arrow(&mut pm, cx - 72.0, cy - 13.0, cx - 72.0 - jl, cy - 13.0, 8.0, 1.8, &jet);
    arrow(&mut pm, cx + 72.0, cy + 13.0, cx + 72.0 + jl, cy + 13.0, 8.0, 1.8, &jet);

    // the X-point itself
    ln(&mut pm, cx - 7.0, cy - 7.0, cx + 7.0, cy + 7.0, 1.4, &accent);
    ln(&mut pm, cx + 7.0, cy - 7.0, cx - 7.0, cy + 7.0, 1.4, &accent);
    fc(&mut pm, cx, cy, 2.2, &accent);
    pm
}

// ---------------------------------------------------------------------------
// species 4 — Helmholtz echoes: concentric rings with alternating stroke
// weights and growing spacing, faint radial spokes, one dashed accent
// ring, resonant center dot.  Seed draws: ring count, base gap, gap
// growth, center jitter, dashed ring index, dash count, spoke count.
// ---------------------------------------------------------------------------

pub fn helmholtz_echo(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = rng.int(10, 15) as usize;
    let g0 = rng.uniform_f32(15.0, 21.0);
    let gg = rng.uniform_f32(1.07, 1.16);
    let cx = rng.uniform_f32(288.0, 312.0);
    let cy = rng.uniform_f32(288.0, 312.0);
    let r0 = rng.uniform_f32(16.0, 24.0);
    let spokes = rng.int(8, 16) as usize;
    let ndash = rng.int(14, 22) as usize;
    let cd = rng.uniform_f32(3.5, 6.5);

    let mut radii: Vec<f32> = Vec::new();
    let mut r = r0;
    for _ in 0..n {
        let g = g0 * gg.powi(radii.len() as i32);
        r += g;
        if r > 244.0 {
            break;
        }
        radii.push(r);
    }
    let dashed_i = rng.below(radii.len().max(1));

    let heavy = canvas::solid_a(pal.ink, 0.78);
    let light = canvas::solid_a(pal.ink, 0.56);
    let accent = canvas::solid_a(pal.accent, 0.85);
    let sp = canvas::solid_a(pal.ink, 0.2);

    let rmax = radii.last().copied().unwrap_or(r0);
    for s in 0..spokes {
        let a = TAU_F * s as f32 / spokes as f32;
        ln(
            &mut pm,
            cx + r0 * a.cos(),
            cy + r0 * a.sin(),
            cx + rmax * a.cos(),
            cy + rmax * a.sin(),
            1.0,
            &sp,
        );
    }
    for (i, &rr) in radii.iter().enumerate() {
        if i == dashed_i {
            let step = TAU_D / ndash as f64;
            let mut a0 = 0.0f64;
            for _ in 0..ndash {
                let a1 = a0 + step * 0.62;
                let pts = arcpts(cx, cy, rr, a0, a1, 6);
                pl(&mut pm, &pts, 1.7, &accent);
                a0 += step;
            }
        } else if i % 2 == 0 {
            sc(&mut pm, cx, cy, rr, 2.2, &heavy);
        } else {
            sc(&mut pm, cx, cy, rr, 1.25, &light);
        }
    }
    fc(&mut pm, cx, cy, cd, &heavy);
    pm
}

// ---------------------------------------------------------------------------
// species 5 — Faraday crisp-cross: a diagonal lattice of almond shapes
// (two quad-arc lobes per almond) in alternating orientation, interior
// dots at cell centers, two faint crossing wave trains.  Seed draws:
// lattice step, rotation, almond width ratio, dot radius, wave phase,
// accent node.
// ---------------------------------------------------------------------------

pub fn faraday(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let d = rng.uniform_f32(52.0, 68.0);
    let rot = PI_F * 0.25 + rng.uniform_f32(-0.14, 0.14);
    let ar = rng.uniform_f32(0.42, 0.6);
    let dotr = rng.uniform_f32(1.5, 2.4);
    let wph = rng.uniform_f32(0.0, TAU_F);
    let nwv = rng.int(3, 5) as usize;

    let (ca, sa) = (rot.cos(), rot.sin());
    let (ex, ey) = (ca, sa); // lattice u-axis
    let (fx, fy) = (-sa, ca); // lattice v-axis
    let m = 9;
    let hl = d * 0.46; // almond half-length
    let lo = 46.0 + hl;
    let hi = 554.0 - hl;

    let ink = canvas::solid_a(pal.ink, 0.62);
    let dotp = canvas::solid_a(pal.ink, 0.72);
    let faint = canvas::solid_a(pal.muted, 0.3);
    let accent = canvas::solid_a(pal.accent, 0.88);

    // collect in-bounds nodes first, then pick the accent node
    let mut nodes: Vec<(i32, i32, f32, f32, bool)> = Vec::new();
    for iu in -m..=m {
        for iv in -m..=m {
            let px = 300.0 + ex * (iu as f32 * d) + fx * (iv as f32 * d);
            let py = 300.0 + ey * (iu as f32 * d) + fy * (iv as f32 * d);
            if px < lo || px > hi || py < lo || py > hi {
                continue;
            }
            let along_v = ((iu + iv) & 1) == 0;
            nodes.push((iu, iv, px, py, along_v));
        }
    }
    let acc = rng.below(nodes.len().max(1));

    let bw = d * ar * 1.5;
    for (idx, &(_, _, px, py, along_v)) in nodes.iter().enumerate() {
        let (dx_, dy_) = if along_v { (fx, fy) } else { (ex, ey) };
        let (pxx, pyy) = (-dy_, dx_);
        let tipa = (px - dx_ * hl, py - dy_ * hl);
        let tipb = (px + dx_ * hl, py + dy_ * hl);
        let c1 = (px + pxx * bw, py + pyy * bw);
        let c2 = (px - pxx * bw, py - pyy * bw);
        let is_acc = idx == acc;
        let w = if is_acc { 1.8 } else { 1.35 };
        let p = if is_acc { &accent } else { &ink };
        let a1 = qbez(tipa.0, tipa.1, c1.0, c1.1, tipb.0, tipb.1, 12);
        let a2 = qbez(tipa.0, tipa.1, c2.0, c2.1, tipb.0, tipb.1, 12);
        pl(&mut pm, &a1, w, p);
        pl(&mut pm, &a2, w, p);
    }

    // interior dots at cell centers
    let mut dots: Vec<(f32, f32, f32)> = Vec::new();
    for iu in -m..=m {
        for iv in -m..=m {
            let uu = iu as f32 * d + 0.5 * d;
            let vv = iv as f32 * d + 0.5 * d;
            let px = 300.0 + ex * uu + fx * vv;
            let py = 300.0 + ey * uu + fy * vv;
            if px < lo || px > hi || py < lo || py > hi {
                continue;
            }
            dots.push((px, py, dotr));
        }
    }
    dot_batch(&mut pm, &dots, &dotp);

    // two crossing wave trains, clipped to the plate
    for wtr in 0..nwv {
        let off = (wtr as f32 - (nwv - 1) as f32 / 2.0) * d * 0.55;
        for &along_u in &[true, false] {
            let (ax, ay) = if along_u { (ex, ey) } else { (fx, fy) };
            let (bx, by) = if along_u { (fx, fy) } else { (ex, ey) };
            let mut pts: Vec<(f32, f32)> = Vec::new();
            for s in 0..=80 {
                let u = lerp(-400.0, 400.0, s as f32 / 80.0);
                let wig = (TAU_F * u / (d * 1.7) + wph).sin() * d * 0.22;
                let px = 300.0 + ax * u + bx * (off + wig);
                let py = 300.0 + ay * u + by * (off + wig);
                if px < 40.0 || px > 560.0 || py < 40.0 || py > 560.0 {
                    continue;
                }
                pts.push((px, py));
            }
            pl(&mut pm, &pts, 1.0, &faint);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 6 — granular convection: a vibrated bed in a light container,
// dense short strokes piling into antinode mounds and thinning in the
// valleys, one accent convection curl.  Seed draws: mound count, phase,
// stroke budget, stroke length, bed top, tick cadence via mound phase.
// ---------------------------------------------------------------------------

pub fn granular(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let mounds = rng.int(3, 5) as usize;
    let ph = rng.uniform_f32(0.0, TAU_F);
    let nst = rng.int(2400, 3400) as usize;
    let slen = rng.uniform_f32(4.5, 7.5);
    let ytop = rng.uniform_f32(120.0, 165.0);
    let cr = rng.uniform_f32(14.0, 21.0);

    let k = TAU_F * mounds as f32 / 512.0;
    let env = move |x: f32| (0.5 + 0.5 * (k * (x - 44.0) + ph).cos()).powi(2);

    let wall = canvas::solid_a(pal.ink, 0.5);
    let accent = canvas::solid_a(pal.accent, 0.88);
    ln(&mut pm, 44.0, ytop - 26.0, 44.0, 508.0, 1.3, &wall);
    ln(&mut pm, 556.0, ytop - 26.0, 556.0, 508.0, 1.3, &wall);
    ln(&mut pm, 44.0, 508.0, 556.0, 508.0, 1.3, &wall);

    let mut drawn = 0usize;
    let mut guard = 0usize;
    while drawn < nst && guard < nst * 5 {
        guard += 1;
        let xr = rng.uniform_f32(48.0, 552.0);
        let p = env(xr);
        let r = rng.f64();
        if r < 0.12 + 0.88 * p as f64 {
            let ys = 500.0 - (500.0 - ytop) * p * 0.92;
            let yr = rng.uniform_f32(ys, 502.0);
            let ang = -PI_F * 0.5 + rng.uniform_f32(-0.7, 0.7);
            let l = slen * rng.uniform_f32(0.6, 1.5);
            let a = 0.5 + 0.32 * p;
            let paint = canvas::solid_a(pal.ink, a);
            ln(
                &mut pm,
                xr,
                yr,
                xr + l * ang.cos(),
                yr + l * ang.sin(),
                1.25,
                &paint,
            );
            drawn += 1;
        }
    }

    // one convection curl over the central antinode
    let mm = ((k * 256.0 + ph) / TAU_F).round();
    let xpk = cn(44.0 + (TAU_F * mm - ph) / k, 70.0, 530.0);
    let ypk = 500.0 - (500.0 - ytop) * env(xpk) * 0.92 + 30.0;
    let arc = arcpts(xpk, ypk, cr, 2.9, -0.55, 26);
    pl(&mut pm, &arc, 1.8, &accent);
    if arc.len() >= 2 {
        let p0 = arc[arc.len() - 2];
        let p1 = arc[arc.len() - 1];
        let ang = (p1.1 - p0.1).atan2(p1.0 - p0.0);
        head_at(&mut pm, p1.0, p1.1, ang, 6.0, 1.8, &accent);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 7 — aurora curtain: banded columns of vertical shimmer
// strokes; column height rides a curtain fold curve, tops drawn faint,
// one accent column, a thin fold contour and a ground line.  Seed
// draws: column count, base height, fold frequency, fold phase, strokes
// per column, accent column.
// ---------------------------------------------------------------------------

pub fn aurora_curtain(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ncol = rng.int(46, 62) as usize;
    let h0 = rng.uniform_f32(280.0, 360.0);
    let folds = rng.uniform_f32(1.15, 2.4);
    let fph = rng.uniform_f32(0.0, TAU_F);
    let mcol = rng.int(14, 22) as usize;
    let acc_col = rng.below(ncol);

    let wf = TAU_F * folds / 520.0;
    let height = |x: f32| {
        h0 * (0.34 + 0.66 * (0.5 + 0.5 * (wf * (x - 40.0) + fph).sin()).powf(0.9))
    };
    let bottom = |x: f32| 512.0 + 22.0 * (wf * (x - 40.0) * 0.8 + fph * 1.7).sin();

    let curve = canvas::solid_a(pal.ink, 0.3);

    // ground line
    ln(&mut pm, 42.0, 552.0, 558.0, 552.0, 1.2, &curve);

    // fold contour along the column tops
    let mut cpt: Vec<(f32, f32)> = Vec::new();
    for s in 0..=90 {
        let x = lerp(40.0, 560.0, s as f32 / 90.0);
        cpt.push((x, bottom(x) - height(x)));
    }
    pl(&mut pm, &cpt, 1.0, &curve);

    let colw = 512.0 / ncol as f32;
    for c in 0..ncol {
        let xc = lerp(44.0, 556.0, (c as f32 + 0.5) / ncol as f32);
        let ht = height(xc);
        let yb = bottom(xc);
        let ytop = yb - ht;
        for _ in 0..mcol {
            let q = rng.f64();
            let qq = q.powf(0.75) as f32; // 1 = column base
            let yy = lerp(ytop, yb, qq);
            let jx = rng.uniform_f32(-0.32, 0.32) * colw;
            let lean = rng.uniform_f32(-0.18, 0.18);
            let ll = lerp(9.0, 24.0, qq) * rng.uniform_f32(0.7, 1.2);
            let x0 = xc + jx;
            let a = 0.2 + 0.62 * qq.powf(1.4);
            let paint = if c == acc_col && qq > 0.55 {
                canvas::solid_a(pal.accent, (a * 0.9).min(0.85))
            } else {
                canvas::solid_a(pal.ink, a)
            };
            let y2 = (yy + ll).min(548.0);
            ln(&mut pm, x0, yy, x0 + lean * ll, y2, 1.3, &paint);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 8 — noctilucent clouds: thin horizontal bands of tiny
// waviness with per-band brightness, a few brighter accent ripples and
// nacre specks clustered on the bright bands.  Seed draws: band count,
// waviness, frequency, tilt, accent set, speck count.
// ---------------------------------------------------------------------------

pub fn noctilucent(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let nb = rng.int(25, 33) as usize;
    let wob = rng.uniform_f32(1.0, 2.4);
    let wf = rng.uniform_f32(0.055, 0.095);
    let tilt = rng.uniform_f32(-14.0, 14.0);
    let nspeck = rng.int(36, 64) as usize;
    let nacc = rng.int(2, 4) as usize;

    let acc_set = rng.sample_indices(nb, nacc);
    let accent = canvas::solid_a(pal.accent, 0.85);

    let y0 = 72.0;
    let y1 = 544.0;
    let mut bright: Vec<(f32, f32)> = Vec::new();
    for b in 0..nb {
        let yb = lerp(y0, y1, b as f32 / (nb - 1).max(1) as f32)
            + rng.uniform_f32(-1.5, 1.5);
        let br = rng.uniform_f32(0.25, 0.85);
        let ph = rng.uniform_f32(0.0, TAU_F);
        let f2 = wf * rng.uniform_f32(0.8, 1.3);
        let is_acc = acc_set.contains(&b);
        let mut pts = Vec::with_capacity(88);
        for s in 0..=86 {
            let x = lerp(42.0, 558.0, s as f32 / 86.0);
            let w = wob * (f2 * x + ph).sin() + wob * 0.6 * (f2 * 2.3 * x + ph * 1.7).sin();
            let y = yb + tilt * (x - 300.0) / 258.0 + w * if is_acc { 1.6 } else { 1.0 };
            pts.push((x, y));
        }
        if is_acc {
            pl(&mut pm, &pts, 1.9, &accent);
            bright.push((yb, 1.0));
        } else {
            let p = canvas::solid_a(pal.ink, 0.28 + 0.5 * br);
            pl(&mut pm, &pts, 1.35, &p);
            bright.push((yb, br));
        }
    }

    // nacre specks clustered on the brighter bands
    for _ in 0..nspeck {
        if bright.is_empty() {
            break;
        }
        let bi = rng.below(bright.len());
        let (yb, br) = bright[bi];
        let x = rng.uniform_f32(50.0, 550.0);
        let y = yb + rng.uniform_f32(-5.0, 5.0);
        let rr = rng.uniform_f32(0.9, 1.9);
        let a = (0.3 + 0.4 * br).min(0.7);
        let p = canvas::solid_a(pal.ink, a);
        fc(&mut pm, x, y, rr, &p);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 9 — steam wisps: long S-curved thin lines rising full height
// with slight shear, drawn per-segment so the ends fade, multiple faint
// strands per wisp, one accent wisp.  Seed draws: wisp count, sway,
// frequency, shear, top/bottom extents, accent wisp.
// ---------------------------------------------------------------------------

pub fn steam(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let nw = rng.int(20, 30) as usize;
    let sway = rng.uniform_f32(13.0, 26.0);
    let fq = rng.uniform_f32(0.011, 0.017);
    let shear = rng.uniform_f32(-0.08, 0.08);
    let ytop = rng.uniform_f32(72.0, 105.0);
    let ybot = rng.uniform_f32(495.0, 540.0);
    let accw = rng.below(nw);
    let seg = 26;

    for w in 0..nw {
        let x0 = lerp(110.0, 490.0, w as f32 / (nw - 1).max(1) as f32)
            + rng.uniform_f32(-7.0, 7.0);
        let nst = rng.int(2, 4) as usize;
        for st in 0..nst {
            let off = rng.uniform_f32(-3.5, 3.5) + (st as f32 - 1.0) * 2.2;
            let amp = sway * rng.uniform_f32(0.55, 1.15);
            let ph = rng.uniform_f32(0.0, TAU_F);
            let wd = rng.uniform_f32(1.25, 1.7);
            let is_acc = w == accw && st == 0;
            let mut pprev: Option<(f32, f32)> = None;
            for s in 0..=seg {
                let t = s as f32 / seg as f32;
                let y = lerp(ybot, ytop, t);
                let rise = ybot - y;
                let x = x0 + off + amp * (fq * rise + ph).sin() + shear * rise;
                if let Some((px, py)) = pprev {
                    let fin = cn(t / 0.12, 0.0, 1.0);
                    let fout = 1.0 - 0.82 * cn((t - 0.68) / 0.32, 0.0, 1.0);
                    let a = 0.62 * fin * fout + 0.08;
                    let paint = if is_acc {
                        canvas::solid_a(pal.accent, (a * 1.1).min(0.75))
                    } else {
                        canvas::solid_a(pal.ink, a)
                    };
                    ln(&mut pm, px, py, x, y, wd, &paint);
                }
                pprev = Some((x, y));
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 10 — lava lamp convection: a capsule column outline filled
// with MANY contour-only blobs (nested echo ellipses) drifting
// vertically, trailing droplets, one accent blob softly filled.  Seed
// draws: blob count, max radius, column half-width, accent blob,
// droplet luck.
// ---------------------------------------------------------------------------

pub fn lava_lamp(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let nb = rng.int(36, 50) as usize;
    let rmax = rng.uniform_f32(24.0, 33.0);
    let colhalf = 150.0 + rng.uniform_f32(-10.0, 10.0);
    let acc = rng.below(nb);

    let cx = 300.0;
    let rc = colhalf;
    let yta = 58.0 + rc;
    let yba = 542.0 - rc;

    let frame = canvas::solid_a(pal.ink, 0.62);
    let ink = canvas::solid_a(pal.ink, 0.66);
    let thin = canvas::solid_a(pal.ink, 0.32);
    let accent = canvas::solid_a(pal.accent, 0.9);
    let fill_acc = canvas::solid_a(pal.accent, 0.12);

    // capsule column outline
    let mut cap: Vec<(f32, f32)> = Vec::new();
    cap.push((cx + colhalf, yta));
    cap.push((cx + colhalf, yba));
    cap.extend(arcpts(cx, yba, rc, 0.0, PI_F as f64, 28));
    cap.push((cx - colhalf, yba));
    cap.push((cx - colhalf, yta));
    cap.extend(arcpts(cx, yta, rc, PI_F as f64, 2.0 * PI_F as f64, 28));
    pl(&mut pm, &cap, 1.6, &frame);

    // interior half-width at height y (capsule geometry)
    let hw = |y: f32| {
        if y < yta {
            (rc * rc - (yta - y) * (yta - y)).max(0.0).sqrt()
        } else if y > yba {
            (rc * rc - (y - yba) * (y - yba)).max(0.0).sqrt()
        } else {
            rc
        }
    };

    for b in 0..nb {
        let yb = rng.uniform_f32(96.0, 504.0);
        let midf = 1.0 - ((yb - 300.0) / 210.0).abs().min(1.0) * 0.45;
        let r = rng.uniform_f32(7.0, rmax) * midf;
        let xoff_max = (hw(yb) - r * 1.35 - 5.0).max(3.0);
        let xo = rng.uniform_f32(-xoff_max, xoff_max);
        let ry = r * rng.uniform_f32(0.8, 1.28);
        let rot = rng.uniform_f32(-0.6, 0.6);
        let pts = ell_pts(cx + xo, yb, r, ry, rot, 30);
        if b == acc {
            fill_poly(&mut pm, &pts, &fill_acc);
            pl(&mut pm, &pts, 1.9, &accent);
        } else {
            pl(&mut pm, &pts, 1.3, &ink);
        }
        let echo = ell_pts(cx + xo, yb, r * 0.55, ry * 0.55, rot, 22);
        pl(&mut pm, &echo, 1.0, &thin);
        if rng.bernoulli(0.4) {
            let nd = rng.int(1, 4) as usize;
            for _ in 0..nd {
                let dy = rng.uniform_f32(8.0, 26.0);
                let dir = if rng.bernoulli(0.5) { -1.0 } else { 1.0 };
                let dxr = rng.uniform_f32(-8.0, 8.0);
                let rr = rng.uniform_f32(2.0, 4.5);
                let dyy = cn(yb + dir * (ry + dy), 70.0, 530.0);
                let limx = (hw(dyy) - rr - 2.0).max(2.0);
                let dxx = cn(cx + xo + dxr, cx - limx, cx + limx);
                fc(&mut pm, dxx, dyy, rr, &ink);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 11 — magnetic island chains: nested closed loops strung along
// a slanted axis, sizes shrinking toward the ends, dashed separators
// between islands, over faint wavy background field lines.  Seed draws:
// axis angle, island count, max size, background line count and
// amplitude, chain center.
// ---------------------------------------------------------------------------

pub fn magnetic_islands(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ang = rng.uniform_f32(0.30, 0.55);
    let n = rng.int(10, 14) as usize;
    let smax = rng.uniform_f32(56.0, 76.0);
    let bg = rng.int(9, 13) as usize;
    let bgamp = rng.uniform_f32(6.0, 13.0);
    let cx = rng.uniform_f32(285.0, 315.0);
    let cy = rng.uniform_f32(285.0, 315.0);

    let (dx, dy) = (ang.cos(), ang.sin());
    let (nx, ny) = (-dy, dx);
    let tmax = 244.0;
    let sig = smax * 1.5;

    let axis = canvas::solid_a(pal.ink, 0.5);
    let faint = canvas::solid_a(pal.ink, 0.32);
    let ink = canvas::solid_a(pal.ink, 0.68);
    let sep = canvas::solid_a(pal.ink, 0.55);
    let accent = canvas::solid_a(pal.accent, 0.88);

    // axis
    ln(
        &mut pm,
        cx - dx * tmax,
        cy - dy * tmax,
        cx + dx * tmax,
        cy + dy * tmax,
        1.1,
        &axis,
    );

    // background field lines: straight far away, wavy near the chain
    for j in 0..bg {
        let yj = lerp(60.0, 540.0, (j as f32 + 0.5) / bg as f32);
        let phj = rng.uniform_f32(0.0, TAU_F);
        let ampj = bgamp * rng.uniform_f32(0.5, 1.0);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for s in 0..=70 {
            let x = lerp(40.0, 560.0, s as f32 / 70.0);
            let rx = x - cx;
            let ry = yj - cy;
            let dper = (rx * nx + ry * ny).abs();
            let bump = (-(dper * dper) / (2.0 * sig * sig)).exp();
            let y = yj
                + ampj * (TAU_F * 2.0 * (x - 40.0) / 520.0 + phj).sin() * bump;
            pts.push((x, y));
        }
        pl(&mut pm, &pts, 1.1, &faint);
    }

    // islands, shrinking toward the ends
    for i in 0..n {
        let u = (i as f32 + 1.0) / (n + 1) as f32;
        let s = (smax * (PI_F * u).sin().powf(0.8)).max(10.0);
        let ix = cx + dx * (u - 0.5) * 2.0 * tmax;
        let iy = cy + dy * (u - 0.5) * 2.0 * tmax;
        let rx = s;
        let ry = s * rng.uniform_f32(0.5, 0.66);
        let nl = rng.int(4, 6) as usize;
        let is_acc = i == n / 2;
        for l in 0..nl {
            let scl = 1.0 - 0.16 * l as f32;
            let pts = ell_pts(ix, iy, rx * scl, ry * scl, ang, 26);
            if l == 0 {
                if is_acc {
                    pl(&mut pm, &pts, 1.8, &accent);
                } else {
                    pl(&mut pm, &pts, 1.4, &ink);
                }
            } else {
                let a = (0.5 - 0.07 * l as f32).max(0.2);
                let p = canvas::solid_a(pal.ink, a);
                pl(&mut pm, &pts, 1.05, &p);
            }
        }
        // dashed separator toward the next island
        if i + 1 < n {
            let u2 = (i as f32 + 2.0) / (n + 1) as f32;
            let um = (u + u2) * 0.5;
            let mx = cx + dx * (um - 0.5) * 2.0 * tmax;
            let my = cy + dy * (um - 0.5) * 2.0 * tmax;
            let hl = ry * 1.15 + 5.0;
            dashed_line(
                &mut pm,
                mx - nx * hl,
                my - ny * hl,
                mx + nx * hl,
                my + ny * hl,
                5.0,
                4.0,
                1.2,
                &sep,
            );
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 12 — plasma arcing: layered tongues arcing up from the bottom
// edge, each lobe nested smaller with a faint outer echo, thin ink with
// one accent core line and rising spark dots.  Seed draws: group count,
// lobe count, max height and width, group centers, sparks.
// ---------------------------------------------------------------------------

pub fn plasma_tongue(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let groups = rng.int(2, 5) as usize;
    let nlobe = rng.int(9, 13) as usize;
    let hmax = rng.uniform_f32(300.0, 390.0);
    let wmax = rng.uniform_f32(88.0, 126.0);
    let accg = rng.below(groups);

    let faint = canvas::solid_a(pal.muted, 0.28);
    let accent = canvas::solid_a(pal.accent, 0.9);

    for g in 0..groups {
        let gc = lerp(155.0, 445.0, g as f32 / (groups - 1).max(1) as f32)
            + rng.uniform_f32(-14.0, 14.0);
        let near = (1.0 - (gc - 300.0).abs() / 200.0).max(0.0);
        let sg = (0.72 + 0.4 * near + rng.uniform_f32(-0.06, 0.06)).max(0.62).min(1.15);
        for j in 0..nlobe {
            let wj = wmax * sg * (1.0 - 0.12 * j as f32);
            let hj = hmax * sg * (1.0 - 0.14 * j as f32);
            if wj < 8.0 || hj < 24.0 {
                break;
            }
            let n = 40;
            let mut pts = Vec::with_capacity(n + 1);
            for s in 0..=n {
                let t = -1.0 + 2.0 * s as f32 / n as f32;
                let x = gc + wj * t;
                let y = 560.0 - hj * (1.0 - t * t).powf(0.8);
                pts.push((x, y));
            }
            let is_core = j + 1 >= nlobe;
            if is_core && g == accg {
                pl(&mut pm, &pts, 2.2, &accent);
            } else {
                let a = 0.52 + 0.28 * (j as f32 / nlobe as f32);
                let p = canvas::solid_a(pal.ink, a);
                pl(&mut pm, &pts, 1.8, &p);
            }
            if j % 3 == 0 {
                let echo: Vec<(f32, f32)> = pts.iter().map(|&q| (q.0, q.1 - 6.0)).collect();
                pl(&mut pm, &echo, 1.2, &faint);
            }
        }
        // sparks rising off the apex
        let apex_y = 560.0 - hmax * sg;
        let nspk = rng.int(4, 8) as usize;
        for sp in 0..nspk {
            let sy = apex_y - 10.0 - 34.0 * sp as f32 - rng.uniform_f32(0.0, 8.0);
            let sx = gc + rng.uniform_f32(-18.0, 18.0);
            let rr = rng.uniform_f32(1.3, 2.4);
            let p = canvas::solid_a(pal.ink, 0.62);
            fc(&mut pm, sx, sy.max(60.0), rr, &p);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// species 13 — crystallization front: an irregular front growing inward
// from the plate rim toward a still-liquid empty interior, growth
// layers behind the front, dendritic inward tips with side branches,
// one deep accent tip.  Seed draws: growth depth, harmonic set, tip
// count, accent tip length, layer count.
// ---------------------------------------------------------------------------

pub fn crystallization_front(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let depth0 = rng.uniform_f32(52.0, 92.0);
    let harm = rng.int(3, 5) as usize;
    let ntips = rng.int(10, 16) as usize;
    let acclen = rng.uniform_f32(46.0, 68.0);
    let nl = rng.int(7, 10) as usize;

    let mut hs: Vec<(f32, f32, f32)> = Vec::new(); // (harmonic k, amp, phase)
    for h in 0..harm {
        let kk = (h + 2) as f32;
        let aa = 1.0 / (h + 2) as f32;
        let pp = rng.uniform_f32(0.0, TAU_F);
        hs.push((kk, aa, pp));
    }
    let nrm: f32 = hs.iter().map(|h| h.1).sum::<f32>().max(0.001);

    let border = 264.0;
    let sq_radius = |th: f32| {
        let c = th.cos().abs().powi(10) + th.sin().abs().powi(10);
        border / c.powf(0.1).max(0.05)
    };
    let depth_at = |th: f32| {
        let mut ns = 0.0;
        for &(kk, aa, pp) in &hs {
            ns += aa * (kk * th + pp).sin();
        }
        depth0 * (0.6 + 0.55 * ns / nrm)
    };

    let inkp = canvas::solid_a(pal.ink, 0.75);
    let accent = canvas::solid_a(pal.accent, 0.9);

    // growth layers between the current front and the rim
    let n = 200;
    for l in 1..=nl {
        let f = l as f32 / (nl + 1) as f32;
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(n + 1);
        for s in 0..=n {
            let th = TAU_F * s as f32 / n as f32;
            let r = sq_radius(th) - depth_at(th) * (1.0 - f);
            pts.push((300.0 + r * th.cos(), 300.0 + r * th.sin()));
        }
        let a = 0.14 + 0.02 * l as f32;
        let p = canvas::solid_a(pal.ink, a);
        pl(&mut pm, &pts, 1.2, &p);
    }

    // the front itself
    let mut front: Vec<(f32, f32)> = Vec::with_capacity(n + 1);
    for s in 0..=n {
        let th = TAU_F * s as f32 / n as f32;
        let r = (sq_radius(th) - depth_at(th)).max(70.0);
        front.push((300.0 + r * th.cos(), 300.0 + r * th.sin()));
    }
    pl(&mut pm, &front, 1.7, &inkp);

    // dendritic inward tips
    let acci = rng.below(ntips);
    for j in 0..ntips {
        let th = TAU_F * (j as f32 + 0.5) / ntips as f32 + rng.uniform_f32(-0.1, 0.1);
        let r = (sq_radius(th) - depth_at(th)).max(70.0);
        let px = 300.0 + r * th.cos();
        let py = 300.0 + r * th.sin();
        let mut vx = 300.0 - px;
        let mut vy = 300.0 - py;
        let vl = (vx * vx + vy * vy).sqrt().max(1.0);
        vx /= vl;
        vy /= vl;
        let is_acc = j == acci;
        let len = if is_acc { acclen } else { rng.uniform_f32(16.0, 40.0) };
        let ex = px + vx * len;
        let ey = py + vy * len;
        let (pw, ppaint) = if is_acc { (1.7, &accent) } else { (1.25, &inkp) };
        ln(&mut pm, px, py, ex, ey, pw, ppaint);
        let nbr = if is_acc { 3 } else { 2 };
        for b in 0..nbr {
            let t = 0.35 + 0.3 * b as f32;
            let bx = lerp(px, ex, t);
            let by = lerp(py, ey, t);
            let sgn = if b % 2 == 0 { 1.0 } else { -1.0 };
            let bl = rng.uniform_f32(6.0, 14.0);
            let ba = vy.atan2(vx) + sgn * 1.0;
            ln(&mut pm, bx, by, bx + bl * ba.cos(), by + bl * ba.sin(), 1.1, ppaint);
        }
        fc(&mut pm, ex, ey, 1.3, ppaint);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 14 — osmotic membrane: a vertical dashed partition with cap
// ticks, a faint concentration wash and dense jittered dot grid on one
// side, sparse dots on the other, a few accent dots crossing mid-transit
// with motion tails.  Seed draws: membrane position, grid step, dot
// radius, sparse count, transit count, dash rhythm.
// ---------------------------------------------------------------------------

pub fn osmosis(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let xm = rng.uniform_f32(276.0, 324.0);
    let gs = rng.uniform_f32(15.0, 21.0);
    let dr = rng.uniform_f32(1.5, 2.5);
    let nsp = rng.int(95, 150) as usize;
    let ntr = rng.int(4, 8) as usize;
    let dash = rng.uniform_f32(10.0, 15.0);
    let gap = rng.uniform_f32(6.0, 10.0);

    let mem = canvas::solid_a(pal.ink, 0.72);
    let d0 = canvas::solid_a(pal.ink, 0.5);
    let d1 = canvas::solid_a(pal.ink, 0.65);
    let d2 = canvas::solid_a(pal.ink, 0.8);
    let accp = canvas::solid_a(pal.accent, 0.88);

    // concentration wash on the dense side
    let wash = canvas::solid_a(pal.ink, 0.06);
    canvas::fill_rect(
        &mut pm,
        s2(42.0),
        s2(52.0),
        s2((xm - 56.0).max(20.0)),
        s2(496.0),
        &wash,
    );

    // membrane with end caps
    dashed_line(&mut pm, xm, 44.0, xm, 556.0, dash, gap, 1.5, &mem);
    ln(&mut pm, xm - 6.0, 44.0, xm + 6.0, 44.0, 1.5, &mem);
    ln(&mut pm, xm - 6.0, 556.0, xm + 6.0, 556.0, 1.5, &mem);

    // dense jittered dot grid (three alpha buckets)
    let mut b0: Vec<(f32, f32, f32)> = Vec::new();
    let mut b1: Vec<(f32, f32, f32)> = Vec::new();
    let mut b2: Vec<(f32, f32, f32)> = Vec::new();
    let mut yy = 58.0;
    while yy < 544.0 {
        let mut xx = 50.0;
        while xx < xm - 13.0 {
            let jx = rng.uniform_f32(-0.36, 0.36) * gs;
            let jy = rng.uniform_f32(-0.36, 0.36) * gs;
            let rr = dr * rng.uniform_f32(0.75, 1.3);
            let a = rng.f64();
            let dot = (xx + jx, yy + jy, rr);
            if a < 0.33 {
                b0.push(dot);
            } else if a < 0.66 {
                b1.push(dot);
            } else {
                b2.push(dot);
            }
            xx += gs;
        }
        yy += gs;
    }
    dot_batch(&mut pm, &b0, &d0);
    dot_batch(&mut pm, &b1, &d1);
    dot_batch(&mut pm, &b2, &d2);

    // sparse side
    for _ in 0..nsp {
        let x = rng.uniform_f32(xm + 16.0, 552.0);
        let y = rng.uniform_f32(54.0, 546.0);
        let rr = dr * rng.uniform_f32(0.8, 1.35);
        let a = rng.uniform_f32(0.3, 0.55);
        let p = canvas::solid_a(pal.ink, a);
        fc(&mut pm, x, y, rr, &p);
    }

    // mid-transit crossing dots, accent, with motion tails
    for _ in 0..ntr {
        let y = rng.uniform_f32(70.0, 530.0);
        let x = xm + rng.uniform_f32(-9.0, 9.0);
        let rr = dr * 1.15;
        fc(&mut pm, x, y, rr, &accp);
        ln(&mut pm, x - rr - 6.0, y, x - rr - 1.5, y, 1.1, &accp);
    }
    pm
}

// ---------------------------------------------------------------------------
// species 15 — Brownian paths: many thin random-walk polylines out of a
// start region marked by a dashed ring, mostly short steps with occasional
// long flights, walls reflecting, one accent path, arrival dots.  Seed
// draws: start position and radius, path count, base step, turn limit,
// path length, accent path.
// ---------------------------------------------------------------------------

pub fn brownian(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let sx = rng.uniform_f32(240.0, 360.0);
    let sy = rng.uniform_f32(240.0, 360.0);
    let sr = rng.uniform_f32(26.0, 48.0);
    let np = rng.int(95, 130) as usize;
    let base = rng.uniform_f32(5.0, 9.0);
    let turn = rng.uniform_f32(0.55, 1.05);
    let plen = rng.int(14, 24) as usize;
    let accp_i = rng.below(np);

    let _ink = canvas::solid_a(pal.ink, 0.75);
    let ringp = canvas::solid_a(pal.ink, 0.3);
    let accent = canvas::solid_a(pal.accent, 0.85);

    // dashed start-region ring
    let ring = arcpts(sx, sy, sr + 8.0, 0.0, TAU_D, 40);
    let mut i = 0;
    while i + 1 < ring.len() {
        ln(&mut pm, ring[i].0, ring[i].1, ring[i + 1].0, ring[i + 1].1, 1.0, &ringp);
        i += 2;
    }

    for p in 0..np {
        let a0 = rng.uniform_f32(0.0, TAU_F);
        let rj = rng.uniform_f32(0.0, 1.0).sqrt();
        let mut x = sx + sr * rj * a0.cos();
        let mut y = sy + sr * rj * a0.sin();
        let mut th = a0;
        let nst = plen + rng.below(10);
        let mut pts: Vec<(f32, f32)> = vec![(x, y)];
        for _ in 0..nst {
            th += rng.uniform_f32(-turn, turn);
            let jump = rng.f64();
            let l = if jump < 0.12 {
                rng.uniform_f32(46.0, 105.0)
            } else {
                base * rng.uniform_f32(0.5, 1.4)
            };
            x += l * th.cos();
            y += l * th.sin();
            // reflect off the plate walls
            if x < 46.0 {
                x = 46.0 + (46.0 - x);
                th = PI_F - th;
            }
            if x > 554.0 {
                x = 554.0 - (x - 554.0);
                th = PI_F - th;
            }
            if y < 46.0 {
                y = 46.0 + (46.0 - y);
                th = -th;
            }
            if y > 554.0 {
                y = 554.0 - (y - 554.0);
                th = -th;
            }
            pts.push((cn(x, 40.0, 560.0), cn(y, 40.0, 560.0)));
        }
        if p == accp_i {
            pl(&mut pm, &pts, 1.6, &accent);
        } else {
            let w = rng.uniform_f32(1.15, 1.5);
            let a = rng.uniform_f32(0.42, 0.62);
            let pt = canvas::solid_a(pal.ink, a);
            pl(&mut pm, &pts, w, &pt);
        }
        if rng.bernoulli(0.25) {
            if let Some(&e) = pts.last() {
                let dp = canvas::solid_a(pal.ink, 0.55);
                fc(&mut pm, e.0, e.1, 1.3, &dp);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// the manifest
// ---------------------------------------------------------------------------

pub const DEFS: &[EngineDef] = &[
    EngineDef { name: "rayleigh_wave",
        label: "RAYLEIGH SURFACE WAVES - DEPTH DECAY",
        families: &["salt", "glacier"],
        draw: rayleigh_wave },
    EngineDef { name: "boundary_layer",
        label: "BOUNDARY LAYER - VELOCITY PROFILES",
        families: &["indigo", "ice"],
        draw: boundary_layer },
    EngineDef { name: "magnetic_reconnection",
        label: "MAGNETIC RECONNECTION - X-POINT TOPOLOGY",
        families: &["abyss", "night"],
        draw: magnetic_reconnection },
    EngineDef { name: "helmholtz_echo",
        label: "HELMHOLTZ ECHOES - RESONANT CAVITY",
        families: &["warmgray", "bone"],
        draw: helmholtz_echo },
    EngineDef { name: "faraday",
        label: "FARADAY CRISP-CROSS - PARAMETRIC SURFACES",
        families: &["moss", "ice"],
        draw: faraday },
    EngineDef { name: "granular",
        label: "GRANULAR CONVECTION - VIBRATED BED",
        families: &["sepia", "rye"],
        draw: granular },
    EngineDef { name: "aurora_curtain",
        label: "AURORA CURTAIN - FIELD-ALIGNED SHIMMER",
        families: &["night", "abyss", "glacier"],
        draw: aurora_curtain },
    EngineDef { name: "noctilucent",
        label: "NOCTILUCENT CLOUDS - MESOSPHERE RIPPLES",
        families: &["night", "salt"],
        draw: noctilucent },
    EngineDef { name: "steam",
        label: "STEAM WISPS - PHASE RISE",
        families: &["warmgray", "ivory"],
        draw: steam },
    EngineDef { name: "lava_lamp",
        label: "LAVA LAMP CONVECTION - BLOB RISE",
        families: &["oxblood", "carnelian", "night"],
        draw: lava_lamp },
    EngineDef { name: "magnetic_islands",
        label: "MAGNETIC ISLAND CHAINS - TEARING MODES",
        families: &["indigo", "ultramarine"],
        draw: magnetic_islands },
    EngineDef { name: "plasma_tongue",
        label: "PLASMA ARCING - EDGE-EMITTED LOBES",
        families: &["oxblood", "charcoal"],
        draw: plasma_tongue },
    EngineDef { name: "crystallization_front",
        label: "CRYSTALLIZATION FRONT - DENDRITIC GROWTH",
        families: &["ice", "bone", "salt"],
        draw: crystallization_front },
    EngineDef { name: "osmosis",
        label: "OSMOTIC MEMBRANE - PERMEABLE PARTITION",
        families: &["verdigris", "moss"],
        draw: osmosis },
    EngineDef { name: "brownian",
        label: "BROWNIAN PATHS - RANDOM WALKS",
        families: &["bone", "sepia", "rye"],
        draw: brownian },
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
        assert_eq!(DEFS.len(), 15, "must contribute exactly 15 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
