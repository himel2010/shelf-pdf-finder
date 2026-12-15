//! FAMILY: attractor — dynamics & attractors.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * chaos made legible: the long-run occupancy of a dynamical system,
//!     drawn as translucent dot fields where density = time
//!   * the instrument-plate grammar: a framed plot region, hairline axes
//!     and tick marks, one annotation leader, a scale bar
//!   * tone ramps (ink -> muted via lerp) for intensity; the accent color
//!     marks ONE moment per plate (a fixed point, a window, a seed)
//!   * iteration budgets are capped; simulations are deterministic from
//!     the Pcg64 stream (params + initial conditions carry the seed)
//!
//! Every engine is a distinct dynamical idea (cobweb, section, basin,
//! island chain, cascade...) — not a re-tune of a single map.

use crate::canvas::{fill_circle, line, polyline, solid, solid_a, stroke_circle, stroke_quad_curve, fill_rect};
use crate::palette::{lerp, Palette, Rgb};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2};
use tiny_skia::Pixmap;

use std::f32::consts::{PI, TAU};

// const FAMILY: &str = "attractor";
// const FAMILY_LABEL: &str = "DYNAMICS & ATTRACTORS";

pub static DEFS: &[EngineDef] = &[
        EngineDef { name: "attractor_clifford_fused", label: "CLIFFORD DEEP FIELD - DENSITY RAMP", families: &["abyss", "night", "indigo"], draw: clifford_fused },
        EngineDef { name: "attractor_lorenz", label: "LORENZ MAP - XZ PROJECTION", families: &["glacier", "salt", "coldblue"], draw: lorenz },
        EngineDef { name: "attractor_henon", label: "HENON RETURN - SCATTERED MAP", families: &["sepia", "rye", "oxblood"], draw: henon },
        EngineDef { name: "attractor_dejong_sweep", label: "PETER DE JONG - PHASE SWEEP", families: &["night", "abyss", "indigo"], draw: dejong_sweep },
        EngineDef { name: "attractor_bifurcation", label: "BIFURCATION DIAGRAM - LOGISTIC CASCADE", families: &["charcoal", "night", "oxblood"], draw: bifurcation },
        EngineDef { name: "attractor_web", label: "COBWEB PLOT - ITERATION STAIRCASE", families: &["ivory", "bone", "sepia"], draw: web },
        EngineDef { name: "attractor_pendulum", label: "DAMPED PENDULUM - PHASE PORTRAIT", families: &["coldblue", "glacier", "ice"], draw: pendulum },
        EngineDef { name: "attractor_double_pend", label: "DOUBLE PENDULUM - TRACE FAN", families: &["plum", "sakura", "ivory"], draw: double_pend },
        EngineDef { name: "attractor_standard", label: "STANDARD MAP - KAM ISLANDS", families: &["indigo", "night", "abyss"], draw: standard },
        EngineDef { name: "attractor_duffing", label: "DUFFING OSCILLATOR - WELL CROSSING", families: &["verdigris", "moss", "forest"], draw: duffing },
        EngineDef { name: "attractor_arnold_cat", label: "ARNOLD CAT MAP - MIXING FRAMES", families: &["bone", "ivory", "warmgray"], draw: arnold_cat },
        EngineDef { name: "attractor_rossler", label: "ROSSLER BAND - SPIRAL FUNNEL", families: &["abyss", "indigo", "night"], draw: rossler },
        EngineDef { name: "attractor_dejong_margins", label: "RANDOM ATTRACTOR - DE JONG MARGINS", families: &["sepia", "rye", "ivory"], draw: dejong_margins },
        EngineDef { name: "attractor_hopf", label: "HOPF FIBERS - CIRCLE SWIRL", families: &["ultramarine", "indigo", "night"], draw: hopf },
        EngineDef { name: "attractor_harmonic_dla", label: "LAPLACIAN GROWTH - HARMONIC DLA", families: &["forest", "moss", "verdigris"], draw: harmonic_dla },
        EngineDef { name: "attractor_coupled", label: "COUPLED OSCILLATORS - NORMAL MODES", families: &["coldblue", "ice", "salt"], draw: coupled },
        EngineDef { name: "attractor_population", label: "LOTKA-VOLTERRA - PREDATOR ORBITS", families: &["carnelian", "oxblood", "rye"], draw: population },
        EngineDef { name: "attractor_relaxation", label: "VAN DER POL - SAW CYCLE", families: &["plum", "sakura", "ivory"], draw: relaxation },
        EngineDef { name: "attractor_return_map", label: "POINCARE SECTION - RETURN MAP", families: &["noir", "ivory", "bone"], draw: return_map },
        EngineDef { name: "attractor_newton_fractal", label: "NEWTON BASINS - ROOT DOMAINS", families: &["glacier", "ice", "coldblue"], draw: newton_fractal },
        EngineDef { name: "attractor_lyapunov", label: "LYAPUNOV MARKUS - STABILITY TONES", families: &["charcoal", "night", "abyss"], draw: lyapunov },
        EngineDef { name: "attractor_u_sequence", label: "FEIGENBAUM TREE - U-SEQUENCE", families: &["oxblood", "carnelian", "sepia"], draw: u_sequence },
        EngineDef { name: "attractor_anosov", label: "GEODESIC FLOW - ANOSOV WEAVE", families: &["sepia", "rye", "bone"], draw: anosov },
        EngineDef { name: "attractor_torus_wind", label: "QUASIPERIODIC TORUS - WINDING LINES", families: &["ultramarine", "indigo", "plum"], draw: torus_wind },
        EngineDef { name: "attractor_ghost_orbits", label: "GHOST ORBITS - TRANSIENT BLOOM", families: &["night", "abyss", "charcoal"], draw: ghost_orbits },
];

// ---------------------------------------------------------------------------
// shared drawing helpers
// ---------------------------------------------------------------------------

fn pol(cx: f32, cy: f32, r: f32, a: f32) -> (f32, f32) {
    (cx + r * a.cos(), cy + r * a.sin())
}

fn dl(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, c: Rgb, a: f32) {
    let p = if a >= 1.0 { solid(c) } else { solid_a(c, a) };
    line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), &p);
}

fn dpl(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, c: Rgb, a: f32) {
    let p = if a >= 1.0 { solid(c) } else { solid_a(c, a) };
    let dev: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
    polyline(pm, &dev, s2(w), &p);
}

fn dplc(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, c: Rgb, a: f32) {
    let mut v = pts.to_vec();
    if let Some(&(x, y)) = pts.first() {
        v.push((x, y));
    }
    dpl(pm, &v, w, c, a);
}

fn dfc(pm: &mut Pixmap, x: f32, y: f32, r: f32, c: Rgb, a: f32) {
    let p = if a >= 1.0 { solid(c) } else { solid_a(c, a) };
    fill_circle(pm, s2(x), s2(y), s2(r), &p);
}

fn dsc(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, c: Rgb, a: f32) {
    let p = if a >= 1.0 { solid(c) } else { solid_a(c, a) };
    stroke_circle(pm, s2(x), s2(y), s2(r), s2(w), &p);
}

fn dq(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, rad: f32, w: f32, c: Rgb, a: f32) {
    let p = if a >= 1.0 { solid(c) } else { solid_a(c, a) };
    stroke_quad_curve(pm, s2(x0), s2(y0), s2(x1), s2(y1), rad, s2(w), &p);
}

/// linear remap v in [a,b] -> [c,d], with input clamped for safety.
fn lmap(v: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    c + t * (d - c)
}

/// arc samples: n points of the circle (cx,cy,r) from angle a0 to a1.
fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            pol(cx, cy, r, a)
        })
        .collect()
}

/// hairline plot frame with n ticks on each edge.
fn frame_ticks(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, n: usize, c: Rgb) {
    dl(pm, x0, y0, x1, y0, 0.9, c, 0.55);
    dl(pm, x0, y1, x1, y1, 1.2, c, 0.7);
    dl(pm, x0, y0, x0, y1, 0.9, c, 0.55);
    dl(pm, x1, y0, x1, y1, 0.9, c, 0.55);
    let step = (x1 - x0) / n as f32;
    for i in 1..n {
        let x = x0 + step * i as f32;
        dl(pm, x, y1, x, y1 + 4.0, 0.9, c, 0.7);
        dl(pm, x, y0, x, y0 - 4.0, 0.8, c, 0.5);
    }
    let vstep = (y1 - y0) / n as f32;
    for i in 1..n {
        let y = y0 + vstep * i as f32;
        dl(pm, x0, y, x0 - 4.0, y, 0.8, c, 0.5);
        dl(pm, x1, y, x1 + 4.0, y, 0.8, c, 0.5);
    }
}

/// annotation leader: hairline with a dot at the far end
fn leader(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb) {
    dl(pm, x0, y0, x1, y1, 0.8, c, 0.55);
    dfc(pm, x1, y1, 1.6, c, 0.9);
}

/// small scale bar with end ticks
fn scale_bar(pm: &mut Pixmap, x: f32, y: f32, len: f32, c: Rgb) {
    dl(pm, x, y, x + len, y, 1.3, c, 0.8);
    dl(pm, x, y - 4.0, x, y + 4.0, 1.3, c, 0.8);
    dl(pm, x + len, y - 4.0, x + len, y + 4.0, 1.3, c, 0.8);
}

// ---------------------------------------------------------------------------
// shared dynamics helpers
// ---------------------------------------------------------------------------

/// Render an occupancy grid as a density ramp of translucent dots inside the
/// given logical rect. Returns the number of occupied cells.
fn density_render(
    pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32,
    grid: &[u32], g: usize, ink: Rgb, muted: Rgb,
) -> usize {
    let mut maxc = 0u32;
    for &c in grid.iter() {
        if c > maxc {
            maxc = c;
        }
    }
    if maxc == 0 {
        return 0;
    }
    let mut occ = 0usize;
    for j in 0..g {
        for i in 0..g {
            let c = grid[j * g + i];
            if c == 0 {
                continue;
            }
            occ += 1;
            let t = (c as f32 / maxc as f32).min(1.0);
            let px = x0 + (i as f32 + 0.5) / g as f32 * (x1 - x0);
            let py = y0 + (j as f32 + 0.5) / g as f32 * (y1 - y0);
            let tone = lerp(muted, ink, t.powf(0.35) as f64);
            let alpha = 0.14 + 0.70 * t.sqrt();
            let r = 1.1 + 0.60 * t;
            dfc(pm, px, py, r, tone, alpha);
        }
    }
    occ
}

/// One RK4 step of the Lorenz system.
fn lorenz_rk4(x: f32, y: f32, z: f32, s: f32, r: f32, b: f32, dt: f32) -> (f32, f32, f32) {
    let f = |x: f32, y: f32, z: f32| -> (f32, f32, f32) {
        (s * (y - x), x * (r - z) - y, x * y - b * z)
    };
    let (k1x, k1y, k1z) = f(x, y, z);
    let (k2x, k2y, k2z) = f(x + 0.5 * dt * k1x, y + 0.5 * dt * k1y, z + 0.5 * dt * k1z);
    let (k3x, k3y, k3z) = f(x + 0.5 * dt * k2x, y + 0.5 * dt * k2y, z + 0.5 * dt * k2z);
    let (k4x, k4y, k4z) = f(x + dt * k3x, y + dt * k3y, z + dt * k3z);
    (
        x + dt / 6.0 * (k1x + 2.0 * k2x + 2.0 * k3x + k4x),
        y + dt / 6.0 * (k1y + 2.0 * k2y + 2.0 * k3y + k4y),
        z + dt / 6.0 * (k1z + 2.0 * k2z + 2.0 * k3z + k4z),
    )
}

/// One RK4 step of the Rossler system.
fn rossler_rk4(x: f32, y: f32, z: f32, a: f32, b: f32, c: f32, dt: f32) -> (f32, f32, f32) {
    let f = |x: f32, y: f32, z: f32| -> (f32, f32, f32) {
        (-y - z, x + a * y, b + z * (x - c))
    };
    let (k1x, k1y, k1z) = f(x, y, z);
    let (k2x, k2y, k2z) = f(x + 0.5 * dt * k1x, y + 0.5 * dt * k1y, z + 0.5 * dt * k1z);
    let (k3x, k3y, k3z) = f(x + 0.5 * dt * k2x, y + 0.5 * dt * k2y, z + 0.5 * dt * k2z);
    let (k4x, k4y, k4z) = f(x + dt * k3x, y + dt * k3y, z + dt * k3z);
    (
        x + dt / 6.0 * (k1x + 2.0 * k2x + 2.0 * k3x + k4x),
        y + dt / 6.0 * (k1y + 2.0 * k2y + 2.0 * k3y + k4y),
        z + dt / 6.0 * (k1z + 2.0 * k2z + 2.0 * k3z + k4z),
    )
}

// ---------------------------------------------------------------------------
// 1. clifford_fused
// ---------------------------------------------------------------------------

fn clifford_fused(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let sets: [(f32, f32, f32, f32); 6] = [
        (-1.4, 1.6, 1.0, 0.7),
        (1.6, -0.6, -1.2, 1.6),
        (1.7, 1.7, 0.6, 1.2),
        (-1.7, 1.5, -0.5, 1.6),
        (1.1, -1.0, -1.8, -1.5),
        (1.5, -1.8, -0.8, 1.7),
    ];
    let pick0 = rng.below(6);
    let pick1 = (pick0 + 1 + rng.below(5)) % 6;
    let j = rng.uniform_f32(-0.05, 0.05);
    let p0 = (
        sets[pick0].0 + j,
        sets[pick0].1 + rng.uniform_f32(-0.05, 0.05),
        sets[pick0].2 + rng.uniform_f32(-0.05, 0.05),
        sets[pick0].3 + rng.uniform_f32(-0.05, 0.05),
    );
    let p1 = (
        sets[pick1].0 + rng.uniform_f32(-0.05, 0.05),
        sets[pick1].1 + rng.uniform_f32(-0.05, 0.05),
        sets[pick1].2 + rng.uniform_f32(-0.05, 0.05),
        sets[pick1].3 + rng.uniform_f32(-0.05, 0.05),
    );

    let panels = [(56.0, 92.0, 288.0, 514.0), (312.0, 92.0, 544.0, 514.0)];
    let g = 150usize;
    let iters = 130_000usize;
    for (pi, &(x0, y0, x1, y1)) in panels.iter().enumerate() {
        let (a, b, c, d) = if pi == 0 { p0 } else { p1 };
        let mut grid = vec![0u32; g * g];
        let (mut x, mut y) = (0.12f32, 0.0f32);
        for i in 0..iters {
            let nx = (a * y).sin() + c * (a * x).cos();
            let ny = (b * x).sin() + d * (b * y).cos();
            x = nx;
            y = ny;
            if i < 400 || !x.is_finite() || !y.is_finite() {
                continue;
            }
            let gi = lmap(x, -2.05, 2.05, 0.0, g as f32 - 1.0) as usize;
            let gj = lmap(y, 2.05, -2.05, 0.0, g as f32 - 1.0) as usize;
            grid[gj * g + gi] += 1;
        }
        let mut occ = density_render(&mut pm, x0, y0, x1, y1, &grid, g, ink, muted);
        if occ < 2200 {
            grid.iter_mut().for_each(|v| *v = 0);
            let (a, b, c, d) = (-1.4f32, 1.6f32, 1.0f32, 0.7f32);
            let (mut x, mut y) = (0.12f32, 0.0f32);
            for i in 0..iters {
                let nx = (a * y).sin() + c * (a * x).cos();
                let ny = (b * x).sin() + d * (b * y).cos();
                x = nx;
                y = ny;
                if i < 400 || !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let gi = lmap(x, -2.05, 2.05, 0.0, g as f32 - 1.0) as usize;
                let gj = lmap(y, 2.05, -2.05, 0.0, g as f32 - 1.0) as usize;
                grid[gj * g + gi] += 1;
            }
            occ = density_render(&mut pm, x0, y0, x1, y1, &grid, g, ink, muted);
        }
        let _ = occ;
        frame_ticks(&mut pm, x0 - 6.0, y0 - 6.0, x1 + 6.0, y1 + 6.0, 4, muted);
        // parameter chip: a tiny framed square at the panel's inner corner
        let chx = if pi == 0 { x1 + 8.0 } else { x0 - 20.0 };
        dl(&mut pm, chx, y0, chx + 12.0, y0, 1.1, muted, 0.8);
        dl(&mut pm, chx, y0, chx, y0 + 12.0, 1.1, muted, 0.8);
    }
    // the fused divider: hairline with accent node
    dl(&mut pm, 300.0, 82.0, 300.0, 526.0, 1.0, muted, 0.5);
    dsc(&mut pm, 300.0, 88.0, 6.0, 1.4, acc, 1.0);
    dfc(&mut pm, 300.0, 88.0, 2.2, acc, 1.0);
    dfc(&mut pm, 300.0, 520.0, 1.8, muted, 0.8);
    scale_bar(&mut pm, 64.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 2. lorenz
// ---------------------------------------------------------------------------

fn lorenz(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let s = 10.0f32;
    let rho = rng.uniform_f32(26.0, 36.0);
    let b = 8.0f32 / 3.0;
    let dt = 0.004f32;
    let steps = 15000usize;
    let mut x = 0.4 + rng.uniform_f32(-0.2, 0.2);
    let mut y = 0.2 + rng.uniform_f32(-0.2, 0.2);
    let mut z = (rho - 1.0 + rng.uniform_f32(-3.0, 3.0)).max(2.0);

    for i in 0..steps {
        let (nx, ny, nz) = lorenz_rk4(x, y, z, s, rho, b, dt);
        x = nx;
        y = ny;
        z = nz;
        if !x.is_finite() || !z.is_finite() {
            break;
        }
        if i < 60 {
            continue;
        }
        let px = lmap(x, -22.0, 22.0, 74.0, 526.0);
        let py = lmap(z, 2.0, 52.0, 520.0, 80.0);
        let transient = i < 900;
        dfc(&mut pm, px, py, 1.35, if transient { muted } else { ink },
            if transient { 0.09 } else { 0.16 });
        // the mirrored wing: a pale ghost twin
        if !transient {
            let mx = lmap(-x, -22.0, 22.0, 74.0, 526.0);
            dfc(&mut pm, mx, py, 1.1, muted, 0.05);
        }
    }
    // the two nonzero fixed points, C+/-
    let fx = (b * (rho - 1.0)).max(0.0).sqrt();
    for sg in [-1.0f32, 1.0] {
        let px = lmap(sg * fx, -22.0, 22.0, 74.0, 526.0);
        let py = lmap(rho - 1.0, 2.0, 52.0, 520.0, 80.0);
        dsc(&mut pm, px, py, 9.0, 1.6, acc, 0.95);
        dfc(&mut pm, px, py, 2.2, acc, 0.95);
        if sg > 0.0 {
            leader(&mut pm, px + 10.0, py, 548.0, py.min(100.0).max(60.0), muted);
        }
    }
    frame_ticks(&mut pm, 68.0, 74.0, 532.0, 526.0, 6, muted);
    scale_bar(&mut pm, 70.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 3. henon
// ---------------------------------------------------------------------------

fn henon(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let a = rng.uniform_f32(1.28, 1.42);
    let b = rng.uniform_f32(0.26, 0.32);
    let iters = 110_000usize;
    // vertical exaggeration: the Hénon band is thin in y, so the plate
    // stretches it to claim the square
    let mapx = |v: f32| lmap(v, -1.6, 1.6, 84.0, 516.0);
    let mapy = |v: f32| lmap(v, -0.42, 0.52, 470.0, 130.0);
    let (mut x, mut y) = (0.1f32, 0.1f32);
    let mut last: Vec<(f32, f32)> = Vec::new();
    for i in 0..iters {
        let nx = 1.0 - a * x * x + y;
        let ny = b * x;
        x = nx;
        y = ny;
        if i < 500 || !x.is_finite() || !y.is_finite() {
            continue;
        }
        // double stamp with jitter widens the folded band
        dfc(&mut pm, mapx(x), mapy(y), 1.4, ink, 0.28);
        let (jx, jy) = (rng.uniform_f32(-0.008, 0.008), rng.uniform_f32(-0.004, 0.004));
        dfc(&mut pm, mapx(x + jx), mapy(y + jy), 1.25, ink, 0.20);
        if i >= iters - 40 {
            last.push((x, y));
        }
    }
    // folding-return connectors between consecutive orbit points
    let lim = last.len().saturating_sub(1).min(6);
    for k in 0..lim {
        dl(&mut pm, mapx(last[k].0), mapy(last[k].1),
           mapx(last[k + 1].0), mapy(last[k + 1].1), 0.8, muted, 0.45);
    }
    if let Some(&(fx, fy)) = last.last() {
        let (px, py) = (mapx(fx), mapy(fy));
        dsc(&mut pm, px, py, 8.0, 1.6, acc, 1.0);
        dfc(&mut pm, px, py, 2.2, acc, 1.0);
        leader(&mut pm, px + 9.0, py - 9.0, 548.0, 128.0, muted);
    }
    frame_ticks(&mut pm, 76.0, 122.0, 524.0, 478.0, 4, muted);
    scale_bar(&mut pm, 70.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 4. dejong_sweep
// ---------------------------------------------------------------------------

fn dejong_sweep(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let bases: [(f32, f32, f32); 3] = [
        (-2.3, 2.4, -2.1),
        (-2.0, -1.2, 2.0),
        (1.7, -1.5, 1.8),
    ];
    let pick = rng.below(3);
    let (b0, c0, d0) = bases[pick];
    let a0 = rng.uniform_f32(-2.1, 0.7);
    let da = rng.uniform_f32(0.10, 0.26);
    let quads = [
        (58.0, 85.0, 283.0, 310.0),
        (317.0, 85.0, 542.0, 310.0),
        (58.0, 325.0, 283.0, 550.0),
        (317.0, 325.0, 542.0, 550.0),
    ];
    let g = 120usize;
    let iters = 80_000usize;
    for k in 0..4usize {
        let (a, b, c, d) = (a0 + da * k as f32, b0, c0, d0);
        let (x0, y0, x1, y1) = quads[k];
        let mut grid = vec![0u32; g * g];
        let (mut x, mut y) = (0.1f32, 0.0f32);
        for i in 0..iters {
            let nx = (a * y).sin() - (b * x).cos();
            let ny = (c * x).sin() - (d * y).cos();
            x = nx;
            y = ny;
            if i < 400 || !x.is_finite() || !y.is_finite() {
                continue;
            }
            let gi = lmap(x, -2.05, 2.05, 0.0, g as f32 - 1.0) as usize;
            let gj = lmap(y, 2.05, -2.05, 0.0, g as f32 - 1.0) as usize;
            grid[gj * g + gi] += 1;
        }
        let tone_k = lerp(ink, muted, (k as f32 / 3.0) as f64);
        let occ = density_render(&mut pm, x0, y0, x1, y1, &grid, g, tone_k, muted);
        if occ < 450 {
            grid.iter_mut().for_each(|v| *v = 0);
            let (a, b, c, d) = (1.4f32 + 0.18 * k as f32, -2.3f32, 2.4f32, -2.1f32);
            let (mut x, mut y) = (0.1f32, 0.0f32);
            for i in 0..iters {
                let nx = (a * y).sin() - (b * x).cos();
                let ny = (c * x).sin() - (d * y).cos();
                x = nx;
                y = ny;
                if i < 400 || !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let gi = lmap(x, -2.05, 2.05, 0.0, g as f32 - 1.0) as usize;
                let gj = lmap(y, 2.05, -2.05, 0.0, g as f32 - 1.0) as usize;
                grid[gj * g + gi] += 1;
            }
            density_render(&mut pm, x0, y0, x1, y1, &grid, g, tone_k, muted);
        }
        frame_ticks(&mut pm, x0 - 6.0, y0 - 6.0, x1 + 6.0, y1 + 6.0, 4, muted);
        // sweep index: k+1 corner ticks
        for t in 0..=k {
            dfc(&mut pm, x0 + 8.0 + t as f32 * 9.0, y1 + 14.0, 1.7, muted, 0.8);
        }
    }
    // the sweep axis: center cross where the four quadrants meet
    dl(&mut pm, 292.0, 300.0, 308.0, 300.0, 1.2, muted, 0.8);
    dl(&mut pm, 300.0, 292.0, 300.0, 308.0, 1.2, muted, 0.8);
    dfc(&mut pm, 300.0, 300.0, 2.6, acc, 1.0);
    dsc(&mut pm, 300.0, 300.0, 7.0, 1.3, acc, 0.9);
    scale_bar(&mut pm, 64.0, 570.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 5. bifurcation
// ---------------------------------------------------------------------------

fn bifurcation(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let cols = 470usize;
    let r_lo = 2.55f32;
    let r_hi = 4.0f32;
    let warm = 300usize;
    let keep = 150usize;
    let x_start = rng.uniform_f32(0.2, 0.8);
    for ci in 0..cols {
        let r = r_lo + (r_hi - r_lo) * ci as f32 / (cols - 1) as f32;
        let mut x = x_start;
        let mut ok = true;
        for _ in 0..warm {
            x = r * x * (1.0 - x);
            if !x.is_finite() {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        let px = lmap(r, r_lo, r_hi, 78.0, 534.0);
        for _ in 0..keep {
            x = r * x * (1.0 - x);
            if !x.is_finite() {
                break;
            }
            let py = lmap(x, 0.0, 1.0, 512.0, 88.0);
            dfc(&mut pm, px, py, 1.05, ink, 0.14);
        }
    }
    // the period-3 window: ghosted band
    let win_c = 3.8417f32;
    let win_w = rng.uniform_f32(0.020, 0.030);
    let wx0 = lmap(win_c - win_w * 0.5, r_lo, r_hi, 78.0, 534.0);
    let wx1 = lmap(win_c + win_w * 0.5, r_lo, r_hi, 78.0, 534.0);
    let wash = solid_a(muted, 0.07);
    fill_rect(&mut pm, s2(wx0), s2(88.0), s2(wx1 - wx0), s2(424.0), &wash);
    dl(&mut pm, wx0, 88.0, wx0, 512.0, 0.8, muted, 0.45);
    dl(&mut pm, wx1, 88.0, wx1, 512.0, 0.8, muted, 0.45);
    // the accumulation point: accent dashed line
    let fx = lmap(3.5699, r_lo, r_hi, 78.0, 534.0);
    for k in 0..36 {
        let yy = 88.0 + 424.0 * k as f32 / 36.0;
        if k % 2 == 0 {
            dl(&mut pm, fx, yy, fx, yy + 8.0, 1.6, acc, 0.9);
        }
    }
    dl(&mut pm, fx, 512.0, fx, 524.0, 1.8, acc, 0.95);
    dfc(&mut pm, fx, 526.0, 2.2, acc, 1.0);
    frame_ticks(&mut pm, 74.0, 84.0, 538.0, 518.0, 5, muted);
    scale_bar(&mut pm, 70.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 6. web
// ---------------------------------------------------------------------------

fn web(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let mx = |v: f32| lmap(v, 0.0, 1.0, 86.0, 514.0);
    let my = |v: f32| lmap(v, 0.0, 1.0, 514.0, 86.0);

    // main cobweb: converging staircase (r below the first doubling)
    let r1 = rng.uniform_f32(2.55, 3.35);
    let x0 = rng.uniform_f32(0.06, 0.32);
    // ghost cobwebs: a period-2 case and a chaotic case
    let ghosts = [(3.2f32, 0.18f32), (3.9f32, 0.62f32)];

    // axes
    dl(&mut pm, 86.0, 514.0, 514.0, 514.0, 1.2, muted, 0.7);
    dl(&mut pm, 86.0, 514.0, 86.0, 86.0, 1.2, muted, 0.7);
    for t in 0..5 {
        let v = t as f32 / 4.0;
        dl(&mut pm, mx(v), 514.0, mx(v), 520.0, 0.9, muted, 0.7);
        dl(&mut pm, 80.0, my(v), 86.0, my(v), 0.9, muted, 0.7);
    }

    // the parabola and the diagonal
    let para = |r: f32| -> Vec<(f32, f32)> {
        (0..=160)
            .map(|i| {
                let x = i as f32 / 160.0;
                (mx(x), my((r * x * (1.0 - x)).clamp(0.0, 1.0)))
            })
            .collect()
    };
    dpl(&mut pm, &para(r1), 2.4, ink, 1.0);
    dl(&mut pm, mx(0.0), my(0.0), mx(1.0), my(1.0), 1.1, muted, 0.8);

    // ghost staircases
    for &(rg, xg) in &ghosts {
        let mut pts = vec![(mx(xg), my(0.0))];
        let mut x = xg;
        for _ in 0..70 {
            let fx = rg * x * (1.0 - x);
            pts.push((mx(x), my(fx.clamp(0.0, 1.0))));
            pts.push((mx(fx.clamp(0.0, 1.0)), my(fx.clamp(0.0, 1.0))));
            x = fx;
        }
        dpl(&mut pm, &pts, 0.9, muted, 0.30);
    }

    // the main staircase
    let xstar = 1.0 - 1.0 / r1;
    let mut pts = vec![(mx(x0), my(0.0))];
    let mut x = x0;
    for _ in 0..90 {
        let fx = r1 * x * (1.0 - x);
        pts.push((mx(x), my(fx)));
        pts.push((mx(fx), my(fx)));
        x = fx;
        if (x - xstar).abs() < 0.0035 {
            break;
        }
    }
    dpl(&mut pm, &pts, 1.6, ink, 0.95);

    // the fixed point: accent moment
    let (fxp, fyp) = (mx(xstar), my(xstar));
    dsc(&mut pm, fxp, fyp, 9.0, 1.8, acc, 1.0);
    dfc(&mut pm, fxp, fyp, 2.6, acc, 1.0);
    leader(&mut pm, fxp + 10.0, fyp - 10.0, 540.0, 116.0, muted);
    frame_ticks(&mut pm, 80.0, 80.0, 520.0, 520.0, 4, muted);
    scale_bar(&mut pm, 70.0, 548.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 7. pendulum
// ---------------------------------------------------------------------------

fn pendulum(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let q = rng.uniform_f32(0.12, 0.28);
    let mx = |v: f32| lmap(v, -PI, PI, 72.0, 528.0);
    let my = |v: f32| lmap(v, -3.4, 3.4, 522.0, 88.0);

    // vector field ticks
    for gy in 0..9 {
        for gx in 0..11 {
            let th = -PI + TAU * (gx as f32 + 0.5) / 11.0;
            let om = -3.4 + 6.8 * (gy as f32 + 0.5) / 9.0;
            let (fx, fy) = (om, -th.sin() - q * om);
            let len = (fx * fx + fy * fy).sqrt();
            if len < 1e-4 {
                continue;
            }
            let n = 4.6;
            let ux = fx / len * n;
            let uy = fy / len * n * 0.82;
            let (px, py) = (mx(th), my(om));
            dl(&mut pm, px - ux, py + uy * 1.4, px + ux, py - uy * 1.4, 0.8, muted, 0.4);
        }
    }

    // spiraling trajectories
    for i in 0..12 {
        let th0 = -2.9 + 5.8 * i as f32 / 11.0 + rng.uniform_f32(-0.12, 0.12);
        let om0 = match i % 5 {
            0 => -2.4,
            1 => 1.2,
            2 => 0.0,
            3 => -1.2,
            _ => 2.4,
        } + rng.uniform_f32(-0.2, 0.2);
        let mut th = th0;
        let mut om = om0;
        let dt = 0.03f32;
        let mut prev: Option<(f32, f32)> = None;
        for _ in 0..900 {
            om += (-th.sin() - q * om) * dt;
            th += om * dt;
            if !th.is_finite() || !om.is_finite() {
                break;
            }
            let (px, py) = (mx(th.clamp(-PI, PI)), my(om.clamp(-3.4, 3.4)));
            if let Some((qx, qy)) = prev {
                dl(&mut pm, qx, qy, px, py, 1.1, ink, 0.8);
            }
            prev = Some((px, py));
        }
    }
    // the stable fixed point at the origin
    dsc(&mut pm, mx(0.0), my(0.0), 10.0, 1.8, acc, 1.0);
    dfc(&mut pm, mx(0.0), my(0.0), 3.0, acc, 1.0);
    leader(&mut pm, mx(0.0) + 12.0, my(0.0), 540.0, 300.0, muted);
    frame_ticks(&mut pm, 66.0, 82.0, 534.0, 528.0, 6, muted);
    scale_bar(&mut pm, 70.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 8. double_pend
// ---------------------------------------------------------------------------

fn double_pend(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let n_tr = 18usize;
    let th0 = rng.uniform_f32(1.9, 2.4);
    let steps = 3400usize;
    let dt = 0.003f32;
    let g = 9.81f32;
    let mx = |v: f32| lmap(v, -2.15, 2.15, 80.0, 520.0);
    let my = |v: f32| lmap(v, -2.35, 2.35, 520.0, 80.0);

    for i in 0..n_tr {
        // sensitivity: initial conditions differ by a hair
        let dth = i as f32 * 0.0007;
        let mut th1 = th0;
        let mut th2 = th0 + dth;
        let (mut w1, mut w2) = (0.0f32, 0.0f32);
        let tone = lerp(ink, muted, (i as f32 / n_tr as f32) as f64);
        for s in 0..steps {
            let d = th2 - th1;
            let den = 3.0 - (2.0 * d).cos();
            let a1 = (-3.0 * g * th1.sin() - g * (th1 - 2.0 * th2).sin()
                - 2.0 * d.sin() * (w2 * w2 + w1 * w1 * d.cos())) / den;
            let a2 = 2.0 * d.sin() * (2.0 * w1 * w1 + 2.0 * g * th1.cos()
                + w2 * w2 * d.cos()) / den;
            w1 += a1 * dt;
            w2 += a2 * dt;
            th1 += w1 * dt;
            th2 += w2 * dt;
            if !th1.is_finite() || !th2.is_finite() {
                break;
            }
            if s % 2 == 0 && s > 40 {
                let tipx = th1.sin() + th2.sin();
                let tipy = -th1.cos() - th2.cos();
                dfc(&mut pm, mx(tipx), my(tipy), 1.3, tone, 0.22);
            }
        }
    }
    // the common launch point: accent moment
    let (sx, sy) = (mx(th0.sin() + (th0).sin()), my(-(th0).cos() - (th0).cos()));
    dsc(&mut pm, sx, sy, 10.0, 1.8, acc, 1.0);
    dfc(&mut pm, sx, sy, 2.8, acc, 1.0);
    leader(&mut pm, sx + 12.0, sy - 12.0, 548.0, 108.0, muted);
    frame_ticks(&mut pm, 74.0, 74.0, 526.0, 526.0, 4, muted);
    scale_bar(&mut pm, 70.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 9. standard
// ---------------------------------------------------------------------------

fn standard(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let k = rng.uniform_f32(0.55, 1.15);
    let mx = |v: f32| lmap(v, 0.0, TAU, 72.0, 528.0);
    let my = |v: f32| lmap(v, -PI, PI, 520.0, 80.0);
    let wrap_pm = |v: f32| -> f32 { (v + PI).rem_euclid(TAU) - PI };

    let n_ic = 26usize;
    let steps = 1400usize;
    for i in 0..n_ic {
        let th0 = rng.uniform_f32(0.0, TAU);
        let p0 = wrap_pm(-PI + TAU * (i as f32 + 0.5) / n_ic as f32
            + rng.uniform_f32(-0.05, 0.05));
        let mut th = th0;
        let mut p = p0;
        for s in 0..steps {
            p = wrap_pm(p + k * th.sin());
            th = (th + p).rem_euclid(TAU);
            if s < 100 {
                continue;
            }
            dfc(&mut pm, mx(th), my(p), 1.05, ink, 0.14);
        }
    }
    // the island orbit: resonance at p = 2 pi / 3, drawn in accent
    let mut th = 0.0f32;
    let mut p = TAU / 3.0;
    for s in 0..steps {
        p = wrap_pm(p + k * th.sin());
        th = (th + p).rem_euclid(TAU);
        if s < 100 {
            continue;
        }
        dfc(&mut pm, mx(th), my(p), 1.05, acc, 0.45);
    }
    // resonance ticks at p = -pi, -2pi/3, 0, 2pi/3, pi
    for &pv in &[-PI, -TAU / 3.0, 0.0, TAU / 3.0, PI] {
        dl(&mut pm, 66.0, my(pv), 74.0, my(pv), 1.0, muted, 0.8);
        dl(&mut pm, 526.0, my(pv), 534.0, my(pv), 1.0, muted, 0.8);
    }
    frame_ticks(&mut pm, 66.0, 74.0, 534.0, 526.0, 4, muted);
    // K bracket: a small gauge at bottom-left
    let kx = 84.0;
    dl(&mut pm, kx, 542.0, kx + 80.0, 542.0, 1.4, muted, 0.8);
    let k_t = ((k - 0.5) / 0.7).clamp(0.0, 1.0);
    let kp = kx + 80.0 * k_t;
    dl(&mut pm, kp, 536.0, kp, 548.0, 1.6, acc, 1.0);
    dfc(&mut pm, kp, 542.0, 2.2, acc, 1.0);
    scale_bar(&mut pm, 320.0, 542.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 10. duffing
// ---------------------------------------------------------------------------

fn duffing(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let delta = rng.uniform_f32(0.26, 0.5);
    let mx = |v: f32| lmap(v, -2.1, 2.1, 76.0, 524.0);
    let my = |v: f32| lmap(v, -2.3, 2.3, 404.0, 106.0);

    // trajectories: some inside a well, two crossing the barrier
    let ics = [
        (0.4f32, 1.4f32), (-0.5f32, -1.3f32), (1.5f32, 0.0f32), (-1.4f32, 0.4f32),
        (0.9f32, -1.8f32), (-0.9f32, 1.9f32), (0.05f32, 2.2f32), (-0.05f32, -2.15f32),
        (1.9f32, 0.8f32), (-1.9f32, -0.9f32), (0.2f32, 0.2f32), (-0.2f32, -0.2f32),
    ];
    for &(x0, v0) in &ics {
        let (mut x, mut v) = (x0, v0);
        let dt = 0.012f32;
        let mut prev: Option<(f32, f32)> = None;
        for _ in 0..1500 {
            v += (x - x * x * x - delta * v) * dt;
            x += v * dt;
            if !x.is_finite() || !v.is_finite() {
                break;
            }
            let (px, py) = (mx(x.clamp(-2.1, 2.1)), my(v.clamp(-2.3, 2.3)));
            if let Some((qx, qy)) = prev {
                dl(&mut pm, qx, qy, px, py, 1.1, ink, 0.8);
            }
            prev = Some((px, py));
        }
    }

    // the potential wells strip: V(x) = x^4/4 - x^2/2
    let vy = |v: f32| 536.0 - (v + 0.55) / 2.05 * 92.0;
    let n_col = 90usize;
    let wash = solid_a(ink, 0.05);
    for i in 0..n_col {
        let x = -1.9 + 3.8 * i as f32 / (n_col - 1) as f32;
        let v = x * x * x * x / 4.0 - x * x / 2.0;
        let y_top = vy(v.clamp(-0.55, 1.5));
        let w = 3.8 / (n_col - 1) as f32 * (524.0 - 76.0) / 4.2 + 0.7;
        fill_rect(&mut pm, s2(mx(x) - w * 0.5), s2(y_top), s2(w), s2(536.0 - y_top), &wash);
    }
    let curve: Vec<(f32, f32)> = (0..=120)
        .map(|i| {
            let x = -1.9 + 3.8 * i as f32 / 120.0;
            (mx(x), vy((x * x * x * x / 4.0 - x * x / 2.0).clamp(-0.55, 1.5)))
        })
        .collect();
    dpl(&mut pm, &curve, 1.6, muted, 0.95);
    dl(&mut pm, 76.0, 536.0, 524.0, 536.0, 1.2, muted, 0.8);
    // the barrier hump: accent moment
    dfc(&mut pm, mx(0.0), vy(0.0), 2.6, acc, 1.0);
    dsc(&mut pm, mx(0.0), vy(0.0), 8.0, 1.5, acc, 1.0);
    leader(&mut pm, mx(0.0) + 10.0, vy(0.0) - 6.0, 430.0, 448.0, muted);

    // saddle at the origin of the phase plane
    dsc(&mut pm, mx(0.0), my(0.0), 8.0, 1.3, ink, 0.9);
    frame_ticks(&mut pm, 70.0, 100.0, 530.0, 410.0, 4, muted);
    dl(&mut pm, 70.0, 424.0, 530.0, 424.0, 0.9, muted, 0.5);
    scale_bar(&mut pm, 76.0, 558.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 11. arnold_cat
// ---------------------------------------------------------------------------

fn arnold_cat(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let ox = rng.uniform_f32(0.22, 0.50);
    let oy = rng.uniform_f32(0.24, 0.52);
    let side = rng.uniform_f32(0.17, 0.25);
    let n_f = rng.int(5, 7) as usize; // frames (t = 0 .. n_f-1)
    let mapc = |u: f32, v: f32| -> (f32, f32) { (80.0 + u * 440.0, 80.0 + v * 440.0) };

    // the blob: a dense square patch of points
    let n_side = 56usize;
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(n_side * n_side);
    for j in 0..n_side {
        for i in 0..n_side {
            let u = ox + side * i as f32 / (n_side - 1) as f32;
            let v = oy + side * j as f32 / (n_side - 1) as f32;
            pts.push((u, v));
        }
    }

    // streak frames: the patch under t applications of the cat map
    let mut corners = [(ox, oy), (ox + side, oy), (ox, oy + side), (ox + side, oy + side)];
    let mut prev_corners = corners;
    for t in 0..n_f {
        let alpha = (0.25 - 0.018 * t as f32).max(0.10);
        let rad = 1.05 + 0.13 * t as f32;
        for &(u, v) in &pts {
            let (px, py) = mapc(u, v);
            dfc(&mut pm, px, py, rad, ink, alpha);
        }
        if t > 0 {
            for k in 0..4 {
                let (a0, b0) = prev_corners[k];
                let (a1, b1) = corners[k];
                let (p0, q0) = mapc(a0, b0);
                let (p1, q1) = mapc(a1, b1);
                dl(&mut pm, p0, q0, p1, q1, 0.9, muted, 0.5);
            }
        }
        prev_corners = corners;
        // apply the cat map to every point and corner
        for p in pts.iter_mut() {
            let (u, v) = *p;
            *p = ((u + v).rem_euclid(1.0), (u + 2.0 * v).rem_euclid(1.0));
        }
        for c in corners.iter_mut() {
            let (u, v) = *c;
            *c = ((u + v).rem_euclid(1.0), (u + 2.0 * v).rem_euclid(1.0));
        }
    }
    // frame 0 patch outline + accent core
    let (c0x, c0y) = mapc(ox, oy);
    dl(&mut pm, c0x, c0y, c0x + side * 440.0, c0y, 1.1, muted, 0.9);
    dl(&mut pm, c0x, c0y, c0x, c0y + side * 440.0, 1.1, muted, 0.9);
    let midx = ox + side * 0.5;
    let midy = oy + side * 0.5;
    let (mpx, mpy) = mapc(midx, midy);
    dfc(&mut pm, mpx, mpy, 2.6, acc, 1.0);
    dsc(&mut pm, mpx, mpy, 9.0, 1.6, acc, 1.0);

    // unit square + ticks
    frame_ticks(&mut pm, 80.0, 80.0, 520.0, 520.0, 4, muted);
    // frame index ticks along the bottom
    for t in 0..n_f {
        let x = 80.0 + 440.0 * (t as f32 + 0.5) / n_f as f32;
        dl(&mut pm, x, 530.0, x, 540.0, 1.1, muted, 0.8);
        dfc(&mut pm, x, 534.0, if t == 0 { 2.6 } else { 1.7 },
            if t == 0 { acc } else { muted }, 1.0);
    }
    scale_bar(&mut pm, 80.0, 556.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 12. rossler
// ---------------------------------------------------------------------------

fn rossler(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let a = rng.uniform_f32(0.32, 0.42);
    let b = rng.uniform_f32(0.35, 0.55);
    let c = rng.uniform_f32(4.6, 6.2);
    let dt = 0.02f32;
    let steps = 12000usize;
    let (mut x, mut y, mut z) = (0.5 + rng.uniform_f32(-0.3, 0.3), 1.0, 2.0);
    let mx = |v: f32| lmap(v, -11.0, 11.0, 82.0, 518.0);
    let my = |v: f32| lmap(v, -11.0, 11.0, 518.0, 82.0);
    let mut eye = (0.0f32, 0.0f32);
    let mut eye_r = 1e9f32;
    for i in 0..steps {
        let (nx, ny, nz) = rossler_rk4(x, y, z, a, b, c, dt);
        x = nx;
        y = ny;
        z = nz;
        if !x.is_finite() || !y.is_finite() {
            break;
        }
        if i < 60 {
            continue;
        }
        let transient = i < 800;
        dfc(&mut pm, mx(x), my(y), 1.3, if transient { muted } else { ink },
            if transient { 0.10 } else { 0.13 });
        if !transient {
            let rr = x * x + y * y;
            if rr < eye_r {
                eye_r = rr;
                eye = (x, y);
            }
        }
    }
    // funnel hint: the inner spiral eye, ringed in accent
    let (ex, ey) = (mx(eye.0), my(eye.1));
    dsc(&mut pm, ex, ey, 10.0, 1.6, acc, 1.0);
    dfc(&mut pm, ex, ey, 2.4, acc, 1.0);
    leader(&mut pm, ex + 12.0, ey - 12.0, 546.0, 120.0, muted);
    frame_ticks(&mut pm, 76.0, 76.0, 524.0, 524.0, 4, muted);
    scale_bar(&mut pm, 70.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 13. dejong_margins
// ---------------------------------------------------------------------------

fn dejong_margins(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let bases: [(f32, f32, f32, f32); 3] = [
        (1.4, -2.3, 2.4, -2.1),
        (-2.0, -2.0, -1.2, 2.0),
        (1.7, 1.7, 0.6, 1.2),
    ];
    // three panels across the plate — one per base, so one degenerate
    // orbit can never blank the composition
    let centers = [130.0, 300.0, 470.0];
    let half = 82.0f32;
    let nb = 40usize;
    let mut richest = 0u32;
    let mut rich_idx = 0usize;
    for (pi, &cx) in centers.iter().enumerate() {
        let (ba, bb, bc, bd) = bases[pi];
        let a = ba + rng.uniform_f32(-0.06, 0.06);
        let b = bb + rng.uniform_f32(-0.06, 0.06);
        let (c, d) = (bc, bd);
        let sq_x0 = cx - half;
        let sq_x1 = cx + half;
        let sq_y0 = 210.0;
        let sq_y1 = 210.0 + 2.0 * half;
        let mx = |v: f32| lmap(v, -2.05, 2.05, sq_x0, sq_x1);
        let my = |v: f32| lmap(v, 2.05, -2.05, sq_y0, sq_y1);
        let iters = 30_000usize;
        let mut hist_x = vec![0u32; nb];
        let (mut x, mut y) = (0.1f32, 0.0f32);
        let mut live = 0u32;
        for i in 0..iters {
            let nx = (a * y).sin() - (b * x).cos();
            let ny = (c * x).sin() - (d * y).cos();
            x = nx;
            y = ny;
            if i < 400 || !x.is_finite() || !y.is_finite() {
                continue;
            }
            dfc(&mut pm, mx(x), my(y), 1.15, ink, 0.20);
            live += 1;
            let bi = lmap(x, -2.05, 2.05, 0.0, nb as f32 - 1.0) as usize;
            hist_x[bi.min(nb - 1)] += 1;
        }
        if live > richest {
            richest = live;
            rich_idx = pi;
        }
        // panel frame + hairline grid — guaranteed structure
        let frame = solid_a(ink, 0.85);
        line(&mut pm, s2(sq_x0), s2(sq_y0), s2(sq_x1), s2(sq_y0), s2(1.6), &frame);
        line(&mut pm, s2(sq_x0), s2(sq_y1), s2(sq_x1), s2(sq_y1), s2(1.6), &frame);
        line(&mut pm, s2(sq_x0), s2(sq_y0), s2(sq_x0), s2(sq_y1), s2(1.6), &frame);
        line(&mut pm, s2(sq_x1), s2(sq_y0), s2(sq_x1), s2(sq_y1), s2(1.6), &frame);
        let grid = solid_a(muted, 0.30);
        for g in 1..4 {
            let gx = lmap(g as f32, 0.0, 4.0, sq_x0, sq_x1);
            line(&mut pm, s2(gx), s2(sq_y0), s2(gx), s2(sq_y1), s2(0.8), &grid);
            let gy = lmap(g as f32, 0.0, 4.0, sq_y0, sq_y1);
            line(&mut pm, s2(sq_x0), s2(gy), s2(sq_x1), s2(gy), s2(0.8), &grid);
        }
        // margin histogram strips (top + bottom)
        let hx_max = *hist_x.iter().max().unwrap_or(&1).max(&1);
        let bar = solid_a(muted, 0.8);
        for i in 0..nb {
            let bx = sq_x0 + (i as f32 + 0.5) / nb as f32 * (sq_x1 - sq_x0);
            let htop = hist_x[i] as f32 / hx_max as f32 * 34.0;
            if htop > 1.0 {
                fill_rect(&mut pm, s2(bx - 1.8), s2(sq_y0 - 6.0 - htop), s2(3.6), s2(htop), &bar);
                fill_rect(&mut pm, s2(bx - 1.8), s2(sq_y1 + 6.0), s2(3.6), s2(htop), &bar);
            }
        }
    }
    // the richest panel gets the accent: a ringed marker at its centre
    let acc_x = centers[rich_idx];
    let ring = solid(acc);
    stroke_circle(&mut pm, s2(acc_x), s2(292.0), s2(26.0), s2(1.8), &ring);
    stroke_circle(&mut pm, s2(acc_x), s2(292.0), s2(9.0), s2(1.2), &ring);
    // title rail with tick marks under the panels
    let rail = solid_a(ink, 0.75);
    line(&mut pm, s2(48.0), s2(418.0), s2(552.0), s2(418.0), s2(1.4), &rail);
    for t in 0..=10 {
        let tx = lmap(t as f32, 0.0, 10.0, 48.0, 552.0);
        line(&mut pm, s2(tx), s2(414.0), s2(tx), s2(422.0), s2(1.0), &rail);
    }
    pm
}

fn hopf(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let n_r = rng.int(11, 14) as usize;
    let m = [2.0f32, 3.0, 4.0, 5.0][rng.below(4)];
    let amp = rng.uniform_f32(4.5, 7.5);
    let dir = if rng.bernoulli(0.5) { 1.0f32 } else { -1.0 };
    let ax_ang = rng.uniform_f32(0.0, TAU);
    let cx = 300.0;
    let cy = 300.0;

    for k in 0..n_r {
        let t = k as f32 / (n_r - 1) as f32;
        let r0 = 30.0 + 186.0 * t;
        // base circle ghost
        dsc(&mut pm, cx, cy, r0, 0.7, muted, 0.28);
        // the fiber: a dot ring with radial wobble at the fiber angle
        let phase = dir * k as f32 * 2.399_96;
        let tone = lerp(ink, muted, (t * 0.8) as f64);
        let n_d = 460usize;
        for i in 0..n_d {
            let th = TAU * i as f32 / n_d as f32;
            let rr = r0 + amp * (m * th + phase).sin();
            let p = pol(cx, cy, rr, th);
            dfc(&mut pm, p.0, p.1, 1.45, tone, 0.6);
        }
    }
    // the fiber axis with node crossings
    let (a0x, a0y) = pol(cx, cy, 248.0, ax_ang);
    let (a1x, a1y) = pol(cx, cy, 248.0, ax_ang + PI);
    dl(&mut pm, a0x, a0y, a1x, a1y, 1.0, muted, 0.5);
    for k in 0..n_r {
        let r0 = 30.0 + 186.0 * k as f32 / (n_r - 1) as f32;
        for s in [-1.0f32, 1.0] {
            let p = pol(cx, cy, r0, if s > 0.0 { ax_ang } else { ax_ang + PI });
            dfc(&mut pm, p.0, p.1, 2.0, ink, 0.85);
        }
    }
    // the core fiber: innermost ring in accent + center
    let r_in = 30.0;
    for i in 0..300usize {
        let th = TAU * i as f32 / 300.0;
        let rr = r_in + amp * 0.4 * (m * th).sin();
        let p = pol(cx, cy, rr, th);
        dfc(&mut pm, p.0, p.1, 1.4, acc, 0.75);
    }
    dfc(&mut pm, cx, cy, 3.2, acc, 1.0);
    dsc(&mut pm, cx, cy, 9.0, 1.4, acc, 1.0);
    scale_bar(&mut pm, 70.0, 556.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 15. harmonic_dla
// ---------------------------------------------------------------------------

fn harmonic_dla(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let g = 240usize;
    let gi = g as i32;
    let c = gi / 2;
    let mut occ = vec![false; g * g];
    let occ_at = |grid: &Vec<bool>, i: i32, j: i32| -> bool {
        i >= 0 && j >= 0 && i < gi && j < gi && grid[j as usize * g + i as usize]
    };
    for dj in -1..=1 {
        for di in -1..=1 {
            occ[(c + dj) as usize * g + (c + di) as usize] = true;
        }
    }
    let mut max_r = 2.5f32;
    let target = 4600usize;
    let mut stuck = 0usize;
    let mut launches = 0usize;
    let mut budget = 4_000_000usize;
    while stuck < target && launches < 24000 && budget > 0 {
        launches += 1;
        let ang = rng.uniform_f32(0.0, TAU);
        let rr = (max_r + 24.0).min(110.0);
        let mut wi = c + (rr * ang.cos()).round() as i32;
        let mut wj = c + (rr * ang.sin()).round() as i32;
        wi = wi.clamp(2, gi - 3);
        wj = wj.clamp(2, gi - 3);
        let mut steps = 0;
        while steps < 2400 && budget > 0 {
            steps += 1;
            budget -= 1;
            if occ_at(&occ, wi, wj) {
                break; // landed inside: relaunch
            }
            let d = (((wi - c) * (wi - c) + (wj - c) * (wj - c)) as f32).sqrt();
            if d > max_r + 4.5 {
                // far field: a ballistic hop INTO the near field
                let base = ((wj - c) as f32).atan2((wi - c) as f32);
                let ta = base + rng.uniform_f32(-0.55, 0.55);
                let tr = max_r + 2.5;
                let ti = c + (tr * ta.cos()).round() as i32;
                let tj = c + (tr * ta.sin()).round() as i32;
                let f = rng.uniform_f32(0.75, 0.95);
                wi += ((ti - wi) as f32 * f).round() as i32;
                wj += ((tj - wj) as f32 * f).round() as i32;
                wi = wi.clamp(2, gi - 3);
                wj = wj.clamp(2, gi - 3);
                continue;
            }
            // near field: one random step
            match rng.below(4) {
                0 => wi += 1,
                1 => wi -= 1,
                2 => wj += 1,
                _ => wj -= 1,
            }
            if wi < 2 || wj < 2 || wi > gi - 3 || wj > gi - 3 {
                break;
            }
            let mut nb = 0i32;
            if occ_at(&occ, wi + 1, wj) {
                nb += 1;
            }
            if occ_at(&occ, wi - 1, wj) {
                nb += 1;
            }
            if occ_at(&occ, wi, wj + 1) {
                nb += 1;
            }
            if occ_at(&occ, wi, wj - 1) {
                nb += 1;
            }
            if nb > 0 {
                let p = if nb == 1 { 0.40 } else if nb == 2 { 0.24 } else { 0.10 };
                if rng.f64() < p as f64 {
                    occ[wj as usize * g + wi as usize] = true;
                    stuck += 1;
                    let dd = (((wi - c) * (wi - c) + (wj - c) * (wj - c)) as f32).sqrt();
                    if dd > max_r {
                        max_r = dd;
                    }
                    break;
                }
            }
        }
    }

    // normalize the cluster to span the plate
    let rb = max_r.max(8.0);
    let sc = 196.0 / rb;
    for j in 0..g {
        for i in 0..g {
            if !occ[j * g + i] {
                continue;
            }
            let dx = i as f32 - c as f32;
            let dy = j as f32 - c as f32;
            dfc(&mut pm, 300.0 + dx * sc, 300.0 + dy * sc, 1.5, ink, 0.8);
        }
    }
    // Laplacian field lines: from sector tips outward
    let n_sec = 18usize;
    for s in 0..n_sec {
        let a_mid = TAU * (s as f32 + 0.5) / n_sec as f32;
        let mut tip = (0.0f32, 0.0f32);
        let mut best = 0.0f32;
        for j in 0..g {
            for i in 0..g {
                if !occ[j * g + i] {
                    continue;
                }
                let dx = i as f32 - c as f32;
                let dy = j as f32 - c as f32;
                let r = (dx * dx + dy * dy).sqrt();
                if r < 1.0 {
                    continue;
                }
                let a = (dy / r).atan2(dx / r);
                let dd = (a - a_mid).abs().min(TAU - (a - a_mid).abs());
                if dd < TAU / n_sec as f32 * 0.5 && r > best {
                    best = r;
                    tip = (dx, dy);
                }
            }
        }
        if best > 0.0 {
            let t0 = (300.0 + tip.0 * sc, 300.0 + tip.1 * sc);
            let t1 = pol(300.0, 300.0, 252.0, a_mid + rng.uniform_f32(-0.08, 0.08));
            dq(&mut pm, t0.0, t0.1, t1.0, t1.1, rng.uniform_f32(-0.10, 0.10), 0.9, muted, 0.5);
        }
    }
    // the launch ring: dashed
    for k in 0..40 {
        let a0 = TAU * k as f32 / 40.0;
        let a1 = a0 + TAU / 40.0 * 0.6;
        let arc = arc_pts(300.0, 300.0, 244.0, a0, a1, 4);
        dpl(&mut pm, &arc, 0.9, muted, 0.4);
    }
    // the seed: accent moment
    dfc(&mut pm, 300.0, 300.0, 3.4, acc, 1.0);
    dsc(&mut pm, 300.0, 300.0, 10.0, 1.6, acc, 1.0);
    leader(&mut pm, 306.0, 294.0, 548.0, 96.0, muted);
    scale_bar(&mut pm, 70.0, 556.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 16. coupled
// ---------------------------------------------------------------------------

fn coupled(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let w1 = 1.0f32;
    let w2 = rng.uniform_f32(2.2, 3.2);
    let amp2 = rng.uniform_f32(0.45, 0.7);
    let t_end = 40.0f32;
    let n = 700usize;
    let mx = |t: f32| lmap(t, 0.0, t_end, 86.0, 514.0);
    let axis_of = |y0: f32, y1: f32| -> (f32, f32) { (y0, y1) };

    // panel frames
    let panels = [(100.0f32, 168.0), (196.0, 264.0), (300.0, 462.0)];
    for &(py0, py1) in &panels {
        let (a, b) = axis_of(py0, py1);
        dl(&mut pm, 86.0, (a + b) * 0.5, 514.0, (a + b) * 0.5, 0.9, muted, 0.5);
        dl(&mut pm, 86.0, a, 514.0, a, 0.8, muted, 0.4);
        dl(&mut pm, 86.0, b, 514.0, b, 0.8, muted, 0.4);
    }

    // mode 1: in-phase (the two traces coincide; b drawn as an offset echo)
    let pts_a: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let t = t_end * i as f32 / n as f32;
            (mx(t), lmap((w1 * t).cos(), -1.0, 1.0, 134.0, 100.0))
        })
        .collect();
    dpl(&mut pm, &pts_a, 1.6, ink, 1.0);
    let pts_b: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let t = t_end * i as f32 / n as f32;
            (mx(t), lmap((w1 * t).cos(), -1.0, 1.0, 168.0, 134.0))
        })
        .collect();
    dpl(&mut pm, &pts_b, 1.1, muted, 0.8);

    // mode 2: anti-phase
    let pts_c: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let t = t_end * i as f32 / n as f32;
            (mx(t), lmap((w2 * t).cos(), -1.0, 1.0, 230.0, 196.0))
        })
        .collect();
    dpl(&mut pm, &pts_c, 1.6, ink, 1.0);
    let pts_d: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let t = t_end * i as f32 / n as f32;
            (mx(t), lmap(-(w2 * t).cos(), -1.0, 1.0, 230.0, 196.0))
        })
        .collect();
    dpl(&mut pm, &pts_d, 1.1, muted, 0.85);

    // superposition: both pendula and the beat envelope (accent)
    let sup_a: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let t = t_end * i as f32 / n as f32;
            let v = (w1 * t).cos() + amp2 * (w2 * t).cos();
            (mx(t), lmap(v, -1.8, 1.8, 462.0, 300.0))
        })
        .collect();
    dpl(&mut pm, &sup_a, 1.5, ink, 1.0);
    let sup_b: Vec<(f32, f32)> = (0..=n)
        .map(|i| {
            let t = t_end * i as f32 / n as f32;
            let v = (w1 * t).cos() - amp2 * (w2 * t).cos();
            (mx(t), lmap(v, -1.8, 1.8, 462.0, 300.0))
        })
        .collect();
    dpl(&mut pm, &sup_b, 1.0, muted, 0.8);
    for sg in [-1.0f32, 1.0] {
        let env: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let t = t_end * i as f32 / n as f32;
                let e = (1.0 + amp2 * amp2
                    + 2.0 * amp2 * ((w2 - w1) * t).cos()).sqrt();
                (mx(t), lmap(sg * e, -1.8, 1.8, 462.0, 300.0))
            })
            .collect();
        dpl(&mut pm, &env, 1.2, acc, 0.95);
    }
    // time ticks
    for k in 0..8 {
        let t = t_end * k as f32 / 7.0;
        dl(&mut pm, mx(t), 462.0, mx(t), 468.0, 0.9, muted, 0.7);
    }
    // panel index dots
    for (pi, &(py, _)) in panels.iter().enumerate() {
        for q in 0..=pi {
            dfc(&mut pm, 72.0, py + 6.0 + q as f32 * 9.0, 1.6, muted, 0.85);
        }
    }
    scale_bar(&mut pm, 86.0, 530.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 17. population
// ---------------------------------------------------------------------------

fn population(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let a = 1.05 + rng.uniform_f32(0.0, 0.3);
    let b = 0.62 + rng.uniform_f32(-0.06, 0.06);
    let c = 0.44 + rng.uniform_f32(-0.05, 0.05);
    let d = 0.72 + rng.uniform_f32(-0.06, 0.06);
    let fx = d / c;
    let fy = a / b;
    let n_orb = 9usize;

    // integration + bounds discovery
    let mut max_x = fx * 1.05;
    let mut max_y = fy * 1.05;
    let mut orbits: Vec<Vec<(f32, f32)>> = Vec::new();
    for k in 0..n_orb {
        let x0 = fx * (0.32 + 0.075 * k as f32);
        let (mut x, mut y) = (x0, fy);
        let dt = 0.004f32;
        let mut path: Vec<(f32, f32)> = Vec::new();
        for _ in 0..2600 {
            let k1x = a * x - b * x * y;
            let k1y = c * x * y - d * y;
            let k2x = a * (x + 0.5 * dt * k1x) - b * (x + 0.5 * dt * k1x) * (y + 0.5 * dt * k1y);
            let k2y = c * (x + 0.5 * dt * k1x) * (y + 0.5 * dt * k1y) - d * (y + 0.5 * dt * k1y);
            x += dt * k2x;
            y += dt * k2y;
            if !x.is_finite() || !y.is_finite() || x < 1e-4 || y < 1e-4 {
                break;
            }
            if x > max_x {
                max_x = x;
            }
            if y > max_y {
                max_y = y;
            }
            path.push((x, y));
            if path.len() > 80 && (x - x0).abs() < 0.01 * fx && (y - fy).abs() < 0.01 * fy {
                break;
            }
        }
        orbits.push(path);
    }
    max_x *= 1.06;
    max_y *= 1.06;
    let mx = |v: f32| lmap(v, 0.0, max_x, 88.0, 528.0);
    let my = |v: f32| lmap(v, 0.0, max_y, 536.0, 96.0);

    // vector field ticks
    for gy in 0..9 {
        for gx in 0..9 {
            let x = max_x * (gx as f32 + 0.5) / 9.0;
            let y = max_y * (gy as f32 + 0.5) / 9.0;
            let (fxv, fyv) = (a * x - b * x * y, c * x * y - d * y);
            let len = (fxv * fxv + fyv * fyv).sqrt();
            if len < 1e-4 {
                continue;
            }
            let ux = fxv / len * 5.0;
            let uy = fyv / len * 5.0 * (536.0 - 96.0) / (528.0 - 88.0);
            let (px, py) = (mx(x), my(y));
            dl(&mut pm, px - ux, py + uy * 0.9, px + ux, py - uy * 0.9, 1.0, muted, 0.5);
        }
    }
    // the closed orbits: heavy strokes + dotted reinforcement
    for path in &orbits {
        if path.len() < 3 {
            continue;
        }
        let dev: Vec<(f32, f32)> = path.iter().map(|&(x, y)| (mx(x), my(y))).collect();
        dpl(&mut pm, &dev, 1.9, ink, 0.9);
        for q in (0..dev.len()).step_by(6) {
            dfc(&mut pm, dev[q].0, dev[q].1, 1.3, ink, 0.7);
        }
    }
    // rotation direction chevrons on the outermost orbit
    if let Some(path) = orbits.last() {
        if path.len() > 30 {
            for q in [path.len() / 5, path.len() / 2, 4 * path.len() / 5] {
                if q + 1 < path.len() {
                    let (x, y) = path[q];
                    let (x2, y2) = path[q + 1];
                    let ang = (y2 - y).atan2(x2 - x);
                    let (px, py) = (mx(x), my(y));
                    let d0 = pol(px, py, 10.0, ang);
                    dl(&mut pm, px, py, d0.0, d0.1, 1.4, muted, 0.9);
                    let s1 = pol(px, py, 7.0, ang + 2.6);
                    let s2 = pol(px, py, 7.0, ang - 2.6);
                    dl(&mut pm, px, py, s1.0, s1.1, 1.4, muted, 0.9);
                    dl(&mut pm, px, py, s2.0, s2.1, 1.4, muted, 0.9);
                }
            }
        }
    }
    // the coexistence fixed point: accent moment
    dsc(&mut pm, mx(fx), my(fy), 10.0, 1.8, acc, 1.0);
    dfc(&mut pm, mx(fx), my(fy), 2.6, acc, 1.0);
    leader(&mut pm, mx(fx) + 12.0, my(fy) - 12.0, 544.0, 200.0, muted);
    frame_ticks(&mut pm, 82.0, 90.0, 534.0, 542.0, 4, muted);
    scale_bar(&mut pm, 88.0, 560.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 18. relaxation
// ---------------------------------------------------------------------------

fn relaxation(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let mu = rng.uniform_f32(2.4, 3.4);
    let mx = |v: f32| lmap(v, -2.7, 2.7, 78.0, 522.0);
    let my = |v: f32| lmap(v, -3.4, 3.4, 518.0, 82.0);
    let dt = 0.008f32;
    let step = |x: f32, v: f32| -> (f32, f32) {
        let nv = v + (mu * (1.0 - x * x) * v - x) * dt;
        (x + nv * dt, nv)
    };

    // transient spirals from inside and outside
    let ics = [(0.4f32, 0.0f32), (0.2f32, 0.5f32), (3.2f32, 0.0f32), (-3.0f32, 0.0f32),
        (0.1f32, -1.0f32), (2.2f32, 1.0f32)];
    for &(x0, v0) in &ics {
        let (mut x, mut v) = (x0, v0);
        let mut prev: Option<(f32, f32)> = None;
        for _ in 0..2000 {
            let (nx, nv) = step(x, v);
            x = nx;
            v = nv;
            if !x.is_finite() || !v.is_finite() {
                break;
            }
            let (px, py) = (mx(x.clamp(-2.7, 2.7)), my(v.clamp(-3.4, 3.4)));
            if let Some((qx, qy)) = prev {
                dl(&mut pm, qx, qy, px, py, 1.3, muted, 0.6);
            }
            prev = Some((px, py));
        }
    }

    // the limit cycle (converged, drawn heavy + dotted over-track)
    let (mut x, mut v) = (2.6f32, 0.0f32);
    let mut cycle: Vec<(f32, f32)> = Vec::new();
    for i in 0..4200 {
        let (nx, nv) = step(x, v);
        x = nx;
        v = nv;
        if !x.is_finite() || !v.is_finite() {
            break;
        }
        if i >= 2400 {
            cycle.push((x, v));
        }
    }
    if cycle.len() > 3 {
        let dev: Vec<(f32, f32)> = cycle
            .iter()
            .step_by(2)
            .map(|&(x, v)| (mx(x), my(v)))
            .collect();
        dplc(&mut pm, &dev, 3.4, ink, 1.0);
        // dotted over-track: densifies the saw cycle
        for (q, &(x, v)) in cycle.iter().enumerate().step_by(3) {
            let _ = q;
            dfc(&mut pm, mx(x), my(v), 1.5, ink, 0.9);
        }
        let inner: Vec<(f32, f32)> = cycle
            .iter()
            .step_by(2)
            .map(|&(x, v)| {
                let l = (x * x + v * v).sqrt().max(1e-4);
                (mx(x * (1.0 - 7.0 / l)), my(v * (1.0 - 7.0 / l)))
            })
            .collect();
        dplc(&mut pm, &inner, 0.9, muted, 0.6);
    }

    // vector ticks along the cycle: direction and speed
    let n_tick = cycle.len() / 32;
    let mut k = 0usize;
    while k + 1 < cycle.len() {
        let (x, v) = cycle[k];
        let (vx, vy) = (v, mu * (1.0 - x * x) * v - x);
        let len = (vx * vx + vy * vy).sqrt();
        if len > 1e-4 {
            let ux = vx / len * 11.0;
            let uy = vy / len * 11.0;
            let (px, py) = (mx(x), my(v));
            dl(&mut pm, px, py, px + ux, py - uy, 1.7, ink, 0.9);
        }
        k += n_tick.max(1);
    }
    // the jump: first crossing onto the fast branch — accent moment
    let mut jump: Option<(f32, f32)> = None;
    for i in 1..cycle.len() {
        if cycle[i - 1].0 >= -1.0 && cycle[i].0 < -1.0 {
            jump = Some(cycle[i]);
            break;
        }
    }
    if let Some((jx, jv)) = jump {
        dsc(&mut pm, mx(jx), my(jv), 9.0, 1.7, acc, 1.0);
        dfc(&mut pm, mx(jx), my(jv), 2.4, acc, 1.0);
        leader(&mut pm, mx(jx) - 12.0, my(jv) + 10.0, 70.0, 494.0, muted);
    }
    frame_ticks(&mut pm, 72.0, 76.0, 528.0, 524.0, 4, muted);
    scale_bar(&mut pm, 76.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 19. return_map
// ---------------------------------------------------------------------------

fn return_map(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let a = rng.uniform_f32(1.3, 1.4);
    let b = rng.uniform_f32(0.28, 0.32);
    let mx = |v: f32| lmap(v, -0.45, 0.55, 85.0, 515.0);
    let my = |v: f32| lmap(v, -0.45, 0.55, 515.0, 85.0);

    let warm = 600usize;
    let iters = 3200usize;
    let (mut x, mut y) = (0.1f32, 0.1f32);
    let mut ys: Vec<f32> = Vec::new();
    for i in 0..warm + iters {
        let nx = 1.0 - a * x * x + y;
        let ny = b * x;
        x = nx;
        y = ny;
        if !x.is_finite() {
            break;
        }
        if i >= warm {
            ys.push(y);
        }
    }
    // scatter with jitter: bands emerge from triple stamps
    for i in 0..ys.len().saturating_sub(1) {
        let (y0, y1) = (ys[i], ys[i + 1]);
        for _ in 0..3 {
            let jx = rng.uniform_f32(-0.006, 0.006);
            let jy = rng.uniform_f32(-0.006, 0.006);
            dfc(&mut pm, mx(y0 + jx), my(y1 + jy), 1.35, ink, 0.22);
        }
    }
    // the diagonal
    dl(&mut pm, mx(-0.45), my(-0.45), mx(0.55), my(0.55), 1.1, muted, 0.75);
    // a short orbit chord sequence in accent: 6 consecutive returns
    if ys.len() > 40 {
        let s0 = ys.len() / 3;
        for k in 0..6.min(ys.len() - s0 - 1) {
            let p0 = (mx(ys[s0 + k]), my(ys[s0 + k + 1]));
            let p1 = (mx(ys[s0 + k + 1]), my(ys[s0 + k + 2]));
            dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 1.2, acc, 0.95);
            dfc(&mut pm, p0.0, p0.1, 2.0, acc, 1.0);
        }
        let p_last = (mx(ys[s0 + 6.min(ys.len() - s0 - 1)]), my(ys[(s0 + 7).min(ys.len() - 1)]));
        dfc(&mut pm, p_last.0, p_last.1, 2.0, acc, 1.0);
        leader(&mut pm, p_last.0 + 8.0, p_last.1 - 8.0, 548.0, 128.0, muted);
    }
    frame_ticks(&mut pm, 79.0, 79.0, 521.0, 521.0, 4, muted);
    scale_bar(&mut pm, 70.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 20. newton_fractal
// ---------------------------------------------------------------------------

fn newton_fractal(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let deg: usize = if rng.bernoulli(0.55) { 3 } else { 4 };
    // seeded crop of the plane: window center and zoom vary per book
    let cx_off = rng.uniform_f32(-0.20, 0.20);
    let cy_off = rng.uniform_f32(-0.20, 0.20);
    let span = rng.uniform_f32(1.12, 1.45);
    let roots: Vec<(f32, f32)> = (0..deg)
        .map(|k| ((TAU * k as f32 / deg as f32).cos(), (TAU * k as f32 / deg as f32).sin()))
        .collect();
    let gsz = 185usize;
    let mx = |v: f32| lmap(v, cx_off - span, cx_off + span, 70.0, 530.0);
    let my = |v: f32| lmap(v, cy_off - span, cy_off + span, 530.0, 70.0);

    for gy in 0..gsz {
        for gx in 0..gsz {
            let zr0 = cx_off - span + 2.0 * span * (gx as f32 + 0.5) / gsz as f32;
            let zi0 = cy_off - span + 2.0 * span * (gy as f32 + 0.5) / gsz as f32;
            let (mut zr, mut zi) = (zr0, zi0);
            let mut conv_root: Option<usize> = None;
            let mut iters = 24usize;
            for k in 0..24 {
                // w = z^deg - 1 ; d = deg * z^(deg-1)
                let (mut wr, mut wi) = (1.0f32, 0.0f32); // z^0
                let (mut pr, mut pi) = (1.0f32, 0.0f32); // z^0 for z^(deg-1)
                for _ in 0..deg {
                    let nr = wr * zr - wi * zi;
                    let ni = wr * zi + wi * zr;
                    wr = nr;
                    wi = ni;
                }
                for _ in 0..deg - 1 {
                    let nr = pr * zr - pi * zi;
                    let ni = pr * zi + pi * zr;
                    pr = nr;
                    pi = ni;
                }
                wr -= 1.0;
                let den = pr * pr + pi * pi;
                if den < 1e-9 {
                    break;
                }
                let dr = deg as f32 * pr;
                let di = deg as f32 * pi;
                let qr = (wr * dr + wi * di) / den;
                let qi = (wi * dr - wr * di) / den;
                zr -= qr;
                zi -= qi;
                if wr * wr + wi * wi < 1e-6 {
                    iters = k;
                    conv_root = Some(0);
                    break;
                }
                if !zr.is_finite() || !zi.is_finite() {
                    break;
                }
            }
            // classify by nearest root
            let mut best = 0usize;
            let mut bd = 1e9f32;
            for (ri, &(rr, ri2)) in roots.iter().enumerate() {
                let dd = (zr - rr) * (zr - rr) + (zi - ri2) * (zi - ri2);
                if dd < bd {
                    bd = dd;
                    best = ri;
                }
            }
            let t = best as f32 / (deg - 1).max(1) as f32;
            let tone = lerp(ink, muted, t as f64);
            let alpha = if conv_root.is_some() {
                if iters <= 6 {
                    0.62
                } else if iters <= 14 {
                    0.38
                } else {
                    0.20
                }
            } else {
                0.10
            };
            dfc(&mut pm, mx(zr0), my(zi0), 1.5, tone, alpha);
        }
    }
    // the roots: accent rings
    for &(rr, ri) in &roots {
        dsc(&mut pm, mx(rr), my(ri), 8.0, 1.7, acc, 1.0);
        dfc(&mut pm, mx(rr), my(ri), 2.2, acc, 1.0);
    }
    leader(&mut pm, mx(roots[0].0) + 10.0, my(roots[0].1) + 10.0, 548.0, 520.0, muted);
    frame_ticks(&mut pm, 66.0, 66.0, 534.0, 534.0, 4, muted);
    scale_bar(&mut pm, 70.0, 552.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 21. lyapunov
// ---------------------------------------------------------------------------

fn lyapunov(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let gsz = 84usize;
    let patterns = ["AB", "ABB", "AAB", "ABAB", "AABB"];
    let pat = patterns[rng.below(patterns.len())];
    let (ra_lo, ra_hi) = (2.4f32, 3.8f32);
    let (rb_lo, rb_hi) = (2.4f32, 3.8f32);
    let bytes = pat.as_bytes();
    let mut lam_min = 1e9f32;
    let mut min_cell = (0usize, 0usize);

    for j in 0..gsz {
        for i in 0..gsz {
            let ra = ra_lo + (ra_hi - ra_lo) * (i as f32 + 0.5) / gsz as f32;
            let rb = rb_lo + (rb_hi - rb_lo) * (j as f32 + 0.5) / gsz as f32;
            let mut x = 0.5f32;
            let mut s = 0.0f32;
            let n_iter = 360usize;
            for t in 0..n_iter {
                let r = if bytes[t % bytes.len()] == b'A' { ra } else { rb };
                let dfp = (r * (1.0 - 2.0 * x)).abs().max(1e-9);
                if t >= 60 {
                    s += dfp.ln();
                }
                x = r * x * (1.0 - x);
                if x < 1e-7 || x > 1.0 - 1e-7 {
                    s -= 4.0;
                    break;
                }
            }
            let lam = s / 300.0;
            let px = 62.0 + (i as f32 + 0.5) / gsz as f32 * 476.0;
            let py = 538.0 - (j as f32 + 0.5) / gsz as f32 * 476.0;
            if lam < 0.0 {
                // stable domains: dark, heavy dots (the figure)
                let t = (-lam / 1.8).min(1.0);
                let tone = lerp(muted, ink, (0.5 + 0.5 * t) as f64);
                dfc(&mut pm, px, py, 1.6 + 0.9 * t, tone, 0.55 + 0.40 * t);
            } else {
                // chaotic domains: sparse pale grains (the ground)
                dfc(&mut pm, px, py, 0.85, muted, 0.13);
            }
            if lam < lam_min {
                lam_min = lam;
                min_cell = (i, j);
            }
        }
    }
    // the most stable cell: accent moment
    let px = 62.0 + (min_cell.0 as f32 + 0.5) / gsz as f32 * 476.0;
    let py = 538.0 - (min_cell.1 as f32 + 0.5) / gsz as f32 * 476.0;
    dsc(&mut pm, px, py, 9.0, 1.8, acc, 1.0);
    dfc(&mut pm, px, py, 2.4, acc, 1.0);
    // pattern chip: len(pat) ticks at the bottom
    for k in 0..bytes.len() {
        let bx = 70.0 + k as f32 * 11.0;
        dl(&mut pm, bx, 556.0, bx + 7.0, 556.0, 1.6, if k == 0 { acc } else { muted }, 0.9);
    }
    frame_ticks(&mut pm, 58.0, 58.0, 542.0, 542.0, 4, muted);
    pm
}

// ---------------------------------------------------------------------------
// 22. u_sequence
// ---------------------------------------------------------------------------

fn u_sequence(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let cols = 460usize;
    let c_lo = -0.35f32;
    let c_hi = 1.95f32;
    let warm = 240usize;
    let keep = 120usize;
    let x_start = rng.uniform_f32(0.2, 0.7);
    let mx = |v: f32| lmap(v, c_lo, c_hi, 74.0, 538.0);
    let my = |v: f32| lmap(v, -1.35, 2.0, 500.0, 88.0);

    for ci in 0..cols {
        let cv = c_lo + (c_hi - c_lo) * ci as f32 / (cols - 1) as f32;
        let mut x = x_start;
        let mut ok = true;
        for _ in 0..warm {
            x = x * x - cv;
            if !x.is_finite() || x.abs() > 4.0 {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        let px = mx(cv);
        for _ in 0..keep {
            x = x * x - cv;
            if !x.is_finite() || x.abs() > 4.0 {
                break;
            }
            if x >= -1.35 && x <= 2.0 {
                dfc(&mut pm, px, my(x), 1.0, ink, 0.13);
            }
        }
    }
    // period-3 window band: ghosted, with an accent border
    let w0 = 1.7548f32;
    let w1 = 1.7685f32;
    let wx0 = mx(w0);
    let wx1 = mx(w1);
    let wash = solid_a(muted, 0.07);
    fill_rect(&mut pm, s2(wx0), s2(88.0), s2(wx1 - wx0), s2(412.0), &wash);
    for k in 0..26 {
        let yy = 88.0 + 412.0 * k as f32 / 26.0;
        if k % 2 == 0 {
            dl(&mut pm, wx0, yy, wx0, yy + 10.0, 1.5, acc, 0.9);
        }
    }
    dl(&mut pm, wx1, 88.0, wx1, 500.0, 0.8, muted, 0.45);
    // the period-doubling cascade ticks: 1 -> 2 -> 4 -> 8 -> chaos
    let casc = [-0.25f32, 0.75, 1.25, 1.3681, 1.4011];
    for (k, &cv) in casc.iter().enumerate() {
        let px = mx(cv);
        let h = 4.0 + k as f32 * 2.4;
        dl(&mut pm, px, 508.0, px, 508.0 + h, 1.3, muted, 0.9);
        dfc(&mut pm, px, 508.0 + h + 5.0, 1.7, muted, 0.9);
    }
    // a second small window ghosted
    let v0 = mx(1.624);
    let v1 = mx(1.634);
    let wash2 = solid_a(muted, 0.05);
    fill_rect(&mut pm, s2(v0), s2(88.0), s2(v1 - v0), s2(412.0), &wash2);
    frame_ticks(&mut pm, 70.0, 84.0, 542.0, 506.0, 5, muted);
    scale_bar(&mut pm, 70.0, 556.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 23. anosov
// ---------------------------------------------------------------------------

fn anosov(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let base_y = 532.0;
    let p1 = (200.0 + rng.uniform_f32(-30.0, 30.0), 392.0 + rng.uniform_f32(-16.0, 16.0));
    let p2 = (400.0 + rng.uniform_f32(-30.0, 30.0), 392.0 + rng.uniform_f32(-16.0, 16.0));
    let spread = rng.uniform_f32(780.0, 960.0);

    // the baseline (the boundary at infinity)
    dl(&mut pm, 44.0, base_y, 556.0, base_y, 3.0, ink, 1.0);
    dl(&mut pm, 44.0, base_y + 4.0, 556.0, base_y + 4.0, 1.0, muted, 0.6);
    for k in 0..13 {
        let x = 44.0 + 512.0 * k as f32 / 12.0;
        dl(&mut pm, x, base_y, x, base_y + 8.0, 1.3, muted, 0.85);
    }

    // geodesic pencils: semicircles centered on the baseline, wide radii
    // so the weave sweeps the whole plate; strokes + dot chains carry ink
    let draw_pencil = |pm: &mut Pixmap, p: (f32, f32), n: usize, spread: f32,
                       c: Rgb, alpha: f32| {
        let mut arcs: Vec<(f32, f32)> = Vec::new(); // (center, radius)
        for i in 0..n {
            let c0 = p.0 + spread * (i as f32 - (n as f32 - 1.0) / 2.0) / (n as f32 - 1.0);
            let r = ((p.0 - c0) * (p.0 - c0) + (p.1 - base_y) * (p.1 - base_y)).sqrt();
            if r < 40.0 || r > 620.0 {
                continue;
            }
            arcs.push((c0, r));
            // upper semicircle: angles in (PI, TAU) give sin < 0, so the
            // arc bulges UP from the baseline into the plate
            let pts = arc_pts(c0, base_y, r, PI + 0.05, TAU - 0.05, 170);
            dpl(pm, &pts, 2.2, c, alpha);
            for (q, &(ax, ay)) in pts.iter().enumerate() {
                if q % 4 == 1 && ay > 60.0 && ay < base_y - 4.0 && ax > 40.0 && ax < 560.0 {
                    dfc(pm, ax, ay, 1.5, c, alpha * 0.9);
                }
            }
        }
        arcs
    };
    let arcs1 = draw_pencil(&mut pm, p1, 16, spread, ink, 0.72);
    let arcs2 = draw_pencil(&mut pm, p2, 11, spread * 0.72, muted, 0.52);

    // divergence brackets between the outermost pencil-1 geodesics
    if arcs1.len() >= 2 {
        let (ca, ra) = arcs1[0];
        let (cb, rb) = *arcs1.last().unwrap();
        for (hi, &yy) in [468.0f32, 388.0, 300.0].iter().enumerate() {
            let h = base_y - yy;
            if ra > h && rb > h {
                let da = (ra * ra - h * h).sqrt();
                let db = (rb * rb - h * h).sqrt();
                let xa = ca + da;
                let xb = cb - db;
                if xb > xa && xa > 40.0 && xb < 560.0 {
                    let c_br = if hi == 2 { acc } else { muted };
                    dl(&mut pm, xa, yy, xb, yy, 1.7, c_br, 0.9);
                    dl(&mut pm, xa, yy - 3.5, xa, yy + 3.5, 1.3, c_br, 0.9);
                    dl(&mut pm, xb, yy - 3.5, xb, yy + 3.5, 1.3, c_br, 0.9);
                    dfc(&mut pm, (xa + xb) * 0.5, yy, 1.6, c_br, 0.9);
                }
            }
        }
    }
    // the two pencil sources
    dfc(&mut pm, p2.0, p2.1, 3.0, ink, 1.0);
    dsc(&mut pm, p2.0, p2.1, 9.0, 1.5, ink, 0.95);
    dfc(&mut pm, p1.0, p1.1, 3.4, acc, 1.0);
    dsc(&mut pm, p1.0, p1.1, 11.0, 1.8, acc, 1.0);
    leader(&mut pm, p1.0 + 12.0, p1.1 - 12.0, 548.0, 108.0, muted);
    let _ = arcs2;
    scale_bar(&mut pm, 70.0, 556.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 24. torus_wind
// ---------------------------------------------------------------------------

fn torus_wind(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let slopes = [0.618_034f32, 0.414_214, 0.732_051, 0.718_282];
    let rats = [(8.0f32, 13.0f32), (7.0, 17.0), (11.0, 15.0), (7.0, 10.0)];
    let pick = rng.below(4);
    let alpha_slope = slopes[pick] + rng.uniform_f32(-0.004, 0.004);
    let (rp, rq) = rats[pick];
    let n_lines = rng.int(11, 15) as usize;
    let width = rng.uniform_f32(3.0, 6.0);
    let (x0, y0, x1, y1) = (78.0, 78.0, 458.0, 458.0);
    let mx = |v: f32| x0 + v * (x1 - x0);
    let my = |v: f32| y1 - v * (y1 - y0);

    // the irrational winding lines
    for li in 0..n_lines {
        let s = (li as f32 + 0.35) / n_lines as f32 + rng.uniform_f32(-0.02, 0.02);
        let mut prev: Option<(f32, f32)> = None;
        let steps = (width / 0.005) as usize;
        for k in 0..steps {
            let u = k as f32 * 0.005;
            let x = (s + u).rem_euclid(1.0);
            let y = (alpha_slope * u).rem_euclid(1.0);
            if let Some((qx, qy)) = prev {
                if (x - qx).abs() < 0.5 && (y - qy).abs() < 0.5 {
                    dl(&mut pm, mx(qx), my(qy), mx(x), my(y), 1.0, ink, 0.6);
                } else {
                    dfc(&mut pm, mx(qx), my(qy), 1.3, muted, 0.7); // winding point
                }
            }
            prev = Some((x, y));
        }
    }
    // the rational ghost: a closed loop of slope p/q, dashed
    {
        let s = 0.12f32;
        let steps = (rq / 0.005) as usize + 4;
        let mut prev: Option<(f32, f32)> = None;
        for k in 0..steps {
            let u = k as f32 * 0.005;
            let x = (s + u).rem_euclid(1.0);
            let y = ((rp / rq) * u).rem_euclid(1.0);
            if let Some((qx, qy)) = prev {
                let seg = ((k / 8) % 2) == 0;
                if seg && (x - qx).abs() < 0.5 && (y - qy).abs() < 0.5 {
                    dl(&mut pm, mx(qx), my(qy), mx(x), my(y), 1.1, muted, 0.8);
                }
            }
            prev = Some((x, y));
        }
    }
    // the torus frame + winding ticks on the edges
    frame_ticks(&mut pm, x0, y0, x1, y1, 4, muted);
    // the slope gauge: bottom-right corner
    let gx = 486.0;
    let gy = 540.0;
    dl(&mut pm, gx, gy, gx + 52.0, gy, 1.4, muted, 0.9);
    dl(&mut pm, gx, gy, gx, gy - 52.0, 1.4, muted, 0.9);
    dl(&mut pm, gx, gy, gx + 52.0, gy - 52.0, 0.8, muted, 0.4);
    let slope_end = (gx + 48.0, gy - 48.0 * alpha_slope);
    dl(&mut pm, gx, gy, slope_end.0, slope_end.1, 1.8, acc, 1.0);
    dfc(&mut pm, slope_end.0, slope_end.1, 2.2, acc, 1.0);
    leader(&mut pm, slope_end.0 + 6.0, slope_end.1 - 6.0, 556.0, 470.0, muted);
    scale_bar(&mut pm, 78.0, 570.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 25. ghost_orbits
// ---------------------------------------------------------------------------

fn ghost_orbits(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let sets: [(f32, f32, f32, f32); 4] = [
        (-1.4, 1.6, 1.0, 0.7),
        (1.6, -0.6, -1.2, 1.6),
        (1.7, 1.7, 0.6, 1.2),
        (1.1, -1.0, -1.8, -1.5),
    ];
    let pick = rng.below(4);
    let (a, b, c, d) = sets[pick];
    let n_orb = rng.int(80, 110) as usize;
    // probe the attractor's true extent, then map IT to the plate
    let (mut bminx, mut bmaxx) = (1e9f32, -1e9f32);
    let (mut bminy, mut bmaxy) = (1e9f32, -1e9f32);
    {
        let (mut x, mut y) = (0.12f32, 0.0f32);
        for i in 0..4000 {
            let nx = (a * y).sin() + c * (a * x).cos();
            let ny = (b * x).sin() + d * (b * y).cos();
            x = nx;
            y = ny;
            if i < 400 || !x.is_finite() || !y.is_finite() {
                continue;
            }
            if x < bminx {
                bminx = x;
            }
            if x > bmaxx {
                bmaxx = x;
            }
            if y < bminy {
                bminy = y;
            }
            if y > bmaxy {
                bmaxy = y;
            }
        }
    }
    // guard degenerate bounds, pad, and keep the aspect square-ish
    if bmaxx - bminx < 0.2 {
        bminx -= 1.0;
        bmaxx += 1.0;
    }
    if bmaxy - bminy < 0.2 {
        bminy -= 1.0;
        bmaxy += 1.0;
    }
    let pad = 0.06;
    let (bx0, bx1) = (bminx - (bmaxx - bminx) * pad, bmaxx + (bmaxx - bminx) * pad);
    let (by0, by1) = (bminy - (bmaxy - bminy) * pad, bmaxy + (bmaxy - bminy) * pad);
    let mx = |v: f32| lmap(v, bx0, bx1, 78.0, 522.0);
    let my = |v: f32| lmap(v, by0, by1, 522.0, 78.0);
    let inv_x = |v: f32| lmap(v, 78.0, 522.0, bx0, bx1);
    let inv_y = |v: f32| lmap(v, 522.0, 78.0, by0, by1);

    // the seed region: a small disc somewhere in the field
    let sx = rng.uniform_f32(180.0, 420.0);
    let sy = rng.uniform_f32(180.0, 420.0);
    let sr = rng.uniform_f32(9.0, 15.0);
    for _oi in 0..n_orb {
        let ang = rng.uniform_f32(0.0, TAU);
        let rr = sr * rng.f64().sqrt() as f32;
        let mut x = inv_x(sx + rr * ang.cos());
        let mut y = inv_y(sy + rr * ang.sin());
        let horizon = rng.int(65, 120) as usize;
        for t in 0..horizon {
            let nx = (a * y).sin() + c * (a * x).cos();
            let ny = (b * x).sin() + d * (b * y).cos();
            x = nx;
            y = ny;
            if !x.is_finite() || !y.is_finite() {
                break;
            }
            let ft = t as f32 / horizon as f32;
            let alpha = (0.70 * (1.0 - ft) * (1.0 - ft) + 0.06).min(1.0);
            let tone = lerp(ink, muted, ft as f64);
            dfc(&mut pm, mx(x), my(y), 1.3, tone, alpha);
        }
    }
    // the seed region: accent moment
    dsc(&mut pm, sx, sy, sr + 3.0, 1.7, acc, 1.0);
    dfc(&mut pm, sx, sy, 2.6, acc, 1.0);
    leader(&mut pm, sx + sr + 8.0, sy - sr - 8.0, 548.0, 120.0, muted);
    frame_ticks(&mut pm, 72.0, 72.0, 528.0, 528.0, 4, muted);
    scale_bar(&mut pm, 70.0, 548.0, 58.0, muted);
    pm
}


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
        assert_eq!(DEFS.len(), 25, "must contribute exactly 25 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
