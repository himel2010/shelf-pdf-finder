//! Legacy engines from rounds 1-2 (kept routable — the user liked them too),
//! re-staged inside the 600x600 art square of the round-3 plate chrome.

use super::{art_pixmap, s2, ART};
use crate::canvas::{fill_circle, fill_rect, line, solid, solid_a, stroke_circle};
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::Pixmap;

// ---------------------------------------------------- lattice: elementary CA ---

const CA_RULES: [u8; 14] = [30, 45, 60, 90, 105, 110, 118, 122, 126, 137, 150, 161, 182, 225];

pub fn lattice(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let rule = CA_RULES[rng.below(CA_RULES.len())];
    let cols = 92usize;
    let cell = ART / cols as f32;
    let rows = cols; // square
    let mut row = vec![0u8; cols];
    let single_seed = rng.f64() < 0.62;
    if single_seed {
        for _ in 0..(1 + rng.int(1, 4)) {
            let c = (cols / 2) as i64 + ((rng.f64() - 0.5) * cols as f64 * 0.3) as i64;
            let idx = c.clamp(0, cols as i64 - 1) as usize;
            row[idx] = 1;
        }
    } else {
        let dens = 0.35 + rng.f64() * 0.25;
        for v in row.iter_mut() {
            *v = if rng.f64() < dens { 1 } else { 0 };
        }
    }
    let mut pm = art_pixmap();
    let paint = solid(pal.ink);
    let mut nxt = vec![0u8; cols];
    for j in 0..rows {
        for i in 0..cols {
            if row[i] == 1 {
                fill_rect(
                    &mut pm,
                    s2(i as f32 * cell),
                    s2(j as f32 * cell),
                    s2(cell) + 0.5,
                    s2(cell) + 0.5,
                    &paint,
                );
            }
        }
        for i in 0..cols {
            let l = row[(i + cols - 1) % cols];
            let c = row[i];
            let r = row[(i + 1) % cols];
            nxt[i] = (rule >> (l * 4 + c * 2 + r)) & 1;
        }
        row.copy_from_slice(&nxt);
    }
    pm
}

// ------------------------------------- lineage: stochastic L-system phylogeny ---

pub fn lineage(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let col = pal.ink;

    let mode = *rng.choose(&["classic", "canopy", "phylogeny"]);
    let depth: i32 = match mode {
        "canopy" => 11 + rng.int(0, 2) as i32,
        "phylogeny" => 10 + rng.int(0, 2) as i32,
        _ => 9 + rng.int(0, 2) as i32,
    };
    let root_len = match mode {
        "canopy" => 96.0 + rng.uniform(0.0, 30.0),
        "phylogeny" => 104.0 + rng.uniform(0.0, 30.0),
        _ => 88.0 + rng.uniform(0.0, 26.0),
    };
    let spread = match mode {
        "canopy" => 0.20 + rng.uniform(0.0, 0.12),
        "phylogeny" => 0.24 + rng.uniform(0.0, 0.12),
        _ => 0.22 + rng.uniform(0.0, 0.10),
    };
    let decay = match mode {
        "canopy" => 0.78 + rng.uniform(0.0, 0.05),
        "phylogeny" => 0.74 + rng.uniform(0.0, 0.06),
        _ => 0.75 + rng.uniform(0.0, 0.05),
    };
    let extinct = match mode {
        "canopy" => 0.07 + rng.uniform(0.0, 0.07),
        "phylogeny" => 0.15 + rng.uniform(0.0, 0.09),
        _ => 0.12 + rng.uniform(0.0, 0.07),
    };
    let lean = (rng.f64() - 0.5) * 0.12;
    let tip_dot = mode != "canopy";
    let ext_glyph = mode == "phylogeny";
    let w0 = match mode {
        "canopy" => 2.6,
        "phylogeny" => 3.0,
        _ => 2.8,
    };

    let mut scale = 1.0f64;
    if mode == "canopy" {
        // normalise height so every tree fills the plate
        let est_h = root_len * (1.0 - decay.powi(depth + 1)) / (1.0 - decay);
        let target = 0.94 * (560.0 - 40.0);
        if est_h < target {
            scale = (target / est_h).min(1.6);
        }
    }
    let floor = 580.0f32;
    let cap = if mode == "canopy" { 36.0 } else { 60.0 };
    let paint = solid(col);
    let k = super::SS as f32; // art(600) -> canvas(1200) scale for all draws

    let mut best_path: Vec<(f32, f32)> = Vec::new();
    let mut path_stack: Vec<(f32, f32)> = Vec::new();

    fn branch(
        pm: &mut Pixmap,
        rng: &mut Pcg64,
        paint: &tiny_skia::Paint,
        x: f32,
        y: f32,
        ang: f64,
        ln: f64,
        dep: i32,
        wdt: f64,
        depth: i32,
        spread: f64,
        decay: f64,
        extinct: f64,
        lean: f64,
        tip_dot: bool,
        ext_glyph: bool,
        cap: f32,
        k: f32,
        best: &mut Vec<(f32, f32)>,
        stack: &mut Vec<(f32, f32)>,
    ) {
        if ln < 6.5 {
            if tip_dot {
                fill_circle(pm, x * k, y * k, 4.4 * k, paint);
            }
            if stack.len() > best.len() {
                *best = stack.clone();
                best.push((x, y));
            }
            return;
        }
        let x2 = x + (ln * ang.cos()) as f32;
        let y2 = y - (ln * ang.sin()) as f32;
        if y2 < cap {
            line(pm, x * k, y * k, x2 * k, cap * k, (wdt.max(1.0) * k as f64) as f32, paint);
            if stack.len() > best.len() {
                *best = stack.clone();
                best.push((x2, cap));
            }
            return;
        }
        line(pm, x * k, y * k, x2 * k, y2 * k, (wdt.max(1.0) * k as f64) as f32, paint);
        stack.push((x2, y2));
        if dep == 0 {
            if tip_dot {
                fill_circle(pm, x2 * k, y2 * k, 4.4 * k, paint);
            }
            if stack.len() > best.len() {
                *best = stack.clone();
            }
            stack.pop();
            return;
        }
        let nb = if dep >= depth - 1 && rng.f64() > 0.72 {
            3
        } else if rng.f64() > 0.86 {
            1
        } else {
            2
        };
        for i in 0..nb {
            if (2..=4).contains(&dep) && rng.f64() < extinct {
                let dead_x = x2 + ((rng.f64() - 0.5) * 26.0) as f32;
                let dead_y = y2 - (10.0 + rng.f64() * 16.0) as f32;
                if ext_glyph {
                    stroke_circle(pm, dead_x * k, dead_y * k, 5.2 * k, 4.0 * k, paint);
                }
                continue;
            }
            let child = ang
                + lean
                + (i as f64 - (nb as f64 - 1.0) / 2.0) * spread
                + (rng.f64() - 0.5) * 0.18;
            let child_len = ln * (decay + rng.f64() * 0.08);
            branch(
                pm, rng, paint, x2, y2, child, child_len, dep - 1,
                (wdt * 0.78).max(0.9), depth, spread, decay, extinct, lean, tip_dot,
                ext_glyph, cap, k, best, stack,
            );
        }
        stack.pop();
    }

    let x_root = 300.0 + ((rng.f64() - 0.5) * 60.0) as f32;
    let root_ang = std::f64::consts::FRAC_PI_2 + (rng.f64() - 0.5) * 0.12;
    let root_ln = root_len as f64 * scale as f64;
    let depth_i = depth as i32;
    branch(
        &mut pm, rng, &paint, x_root, floor, root_ang, root_ln, depth_i, w0, depth_i,
        spread, decay, extinct, lean, tip_dot, ext_glyph, cap, k, &mut best_path,
        &mut path_stack,
    );

    // champion lineage re-stroked heavy (phylogeny mode)
    if mode == "phylogeny" && best_path.len() > 1 {
        let heavy = solid_a(col, 1.0);
        for w in best_path.windows(2) {
            line(
                &mut pm,
                w[0].0 * k,
                w[0].1 * k,
                w[1].0 * k,
                w[1].1 * k,
                (w0 * 1.9 * k as f64) as f32,
                &heavy,
            );
        }
    }
    pm
}

// ------------------------------------------------------- swarm: boids (frozen) ---

pub fn swarm(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let n = (168 + rng.int(0, 96) as usize + rng.below(18)) as usize;
    let steps = 200;
    let (r_c, r_s) = (130.0f32, 46.0 + rng.uniform_f32(0.0, 20.0));
    let (w_c, w_a, w_s) = (
        0.002 + rng.f64() as f32 * 0.003,
        0.04 + rng.f64() as f32 * 0.04,
        0.03 + rng.f64() as f32 * 0.02,
    );
    let drift = std::f64::consts::PI * (0.88 + rng.f64() * 0.24);
    let lens: Vec<f32> = (0..n).map(|_| 40.0 + rng.uniform_f32(0.0, 16.0)).collect();

    let ncl = 4 + rng.int(0, 4) as usize;
    let centers: Vec<(f32, f32)> = (0..ncl)
        .map(|i| {
            (
                ART * (0.12 + 0.76 * i as f32 / (ncl - 1).max(1) as f32),
                ART * (0.30 + 0.46 * rng.f64() as f32),
            )
        })
        .collect();
    let mut x = vec![0.0f32; n];
    let mut y = vec![0.0f32; n];
    for i in 0..n {
        let (cx, cy) = centers[i % ncl];
        x[i] = (cx + rng.uniform_f32(-110.0, 110.0)).clamp(0.0, ART);
        y[i] = (cy + rng.uniform_f32(-70.0, 70.0)).clamp(0.0, ART);
    }
    let mut vx = vec![0.0f32; n];
    let mut vy = vec![0.0f32; n];
    for i in 0..n {
        let a = (drift + rng.uniform(-0.5, 0.5)) as f32;
        vx[i] = a.cos() * 1.8;
        vy[i] = a.sin() * 1.8;
    }

    for _ in 0..steps {
        for i in 0..n {
            let (mut ax, mut ay) = (0.0f32, 0.0f32);
            let (mut cx, mut cy) = (0.0f32, 0.0f32);
            let (mut vxm, mut vym) = (0.0f32, 0.0f32);
            let mut cnt = 0.0f32;
            let (mut sx, mut sy) = (0.0f32, 0.0f32);
            let mut scnt = 0.0f32;
            for j in 0..n {
                if i == j {
                    continue;
                }
                let (dx, dy) = (x[i] - x[j], y[i] - y[j]);
                let d2 = dx * dx + dy * dy;
                if d2 < r_c * r_c {
                    cx -= dx;
                    cy -= dy;
                    vxm += vx[j] - vx[i];
                    vym += vy[j] - vy[i];
                    cnt += 1.0;
                }
                if d2 < r_s * r_s {
                    sx += dx;
                    sy += dy;
                    scnt += 1.0;
                }
            }
            if cnt > 0.0 {
                ax += -w_c * (cx / cnt);
                ay += -w_c * (cy / cnt);
                ax += w_a * (vxm / cnt);
                ay += w_a * (vym / cnt);
            }
            if scnt > 0.0 {
                ax -= w_s * (sx / scnt);
                ay -= w_s * (sy / scnt);
            }
            ax += drift.cos() as f32 * 0.012;
            ay += drift.sin() as f32 * 0.012;
            if y[i] < ART * 0.22 {
                ay += 0.05;
            }
            if y[i] > ART * 0.92 {
                ay -= 0.05;
            }
            vx[i] += ax;
            vy[i] += ay;
            let sp = (vx[i] * vx[i] + vy[i] * vy[i]).sqrt() + 1e-6;
            vx[i] = vx[i] / sp * 1.9;
            vy[i] = vy[i] / sp * 1.9;
            x[i] = ((x[i] + vx[i] + ART + 40.0) % (ART + 40.0)) - 20.0;
            y[i] += vy[i];
        }
    }

    let mut pm = art_pixmap();
    let paint = solid(pal.accent);
    for i in 0..n {
        if x[i] < -20.0 || x[i] > ART + 20.0 || y[i] < -20.0 || y[i] > ART + 20.0 {
            continue;
        }
        let th = vy[i].atan2(vx[i]);
        let ln = lens[i] * 2.0;
        let wd = ln * 0.44;
        let (c_, s_) = (th.cos(), th.sin());
        let (px, py) = (x[i] * 2.0, y[i] * 2.0);
        let p1 = (px + c_ * ln * 0.6, py + s_ * ln * 0.6);
        let p2 = (
            px - c_ * ln * 0.4 - s_ * wd * 0.5,
            py - s_ * ln * 0.4 + c_ * wd * 0.5,
        );
        let p3 = (
            px - c_ * ln * 0.4 + s_ * wd * 0.5,
            py - s_ * ln * 0.4 - c_ * wd * 0.5,
        );
        let mut pb = tiny_skia::PathBuilder::new();
        pb.move_to(p1.0, p1.1);
        pb.line_to(p2.0, p2.1);
        pb.line_to(p3.0, p3.1);
        pb.close();
        if let Some(path) = pb.finish() {
            pm.fill_path(
                &path,
                &paint,
                tiny_skia::FillRule::Winding,
                tiny_skia::Transform::identity(),
                None,
            );
        }
    }
    pm
}

// ------------------------------------------- dapple: Gray-Scott halftone field ---

/// Gray-Scott on an `nx*ny` torus from a prepared (u, v) state. Pure — the
/// caller owns every rng draw, so engine output stays byte-identical.
fn gs_simulate(u: &mut [f32], v: &mut [f32], nx: usize, ny: usize, f: f32, k: f32, steps: usize) {
    let wrap = |i: i32, n: usize| -> usize { (i.rem_euclid(n as i32)) as usize };
    let mut lu = vec![0.0f32; nx * ny];
    let mut lv = vec![0.0f32; nx * ny];
    for _ in 0..steps {
        for y in 0..ny {
            let (y0, y1) = (wrap(y as i32 - 1, ny), wrap(y as i32 + 1, ny));
            for x in 0..nx {
                let (x0, x1) = (wrap(x as i32 - 1, nx), wrap(x as i32 + 1, nx));
                let i = y * nx + x;
                lu[i] = u[y0 * nx + x] + u[y1 * nx + x] + u[y * nx + x0] + u[y * nx + x1]
                    - 4.0 * u[i];
                lv[i] = v[y0 * nx + x] + v[y1 * nx + x] + v[y * nx + x0] + v[y * nx + x1]
                    - 4.0 * v[i];
            }
        }
        for i in 0..nx * ny {
            let uvv = u[i] * v[i] * v[i];
            u[i] += 0.16 * lu[i] - uvv + f * (1.0 - u[i]);
            v[i] += 0.08 * lv[i] + uvv - (f + k) * v[i];
        }
    }
}

/// 36x36 halftone sampling of a `v` field. Returns the pixmap and the
/// number of dots drawn (a near-zero count means the field died).
fn halftone(v: &[f32], nx: usize, ny: usize, pal: &Palette) -> (Pixmap, usize) {
    let pitch = ART / 36.0; // 36 halftone cells across the plate
    let mut pm = art_pixmap();
    let paint = solid(pal.accent);
    let mut drawn = 0;
    for j in 0..36 {
        for i in 0..36 {
            let sx = ((i as f32 + 0.5) / 36.0 * nx as f32) as usize % nx;
            let sy = ((j as f32 + 0.5) / 36.0 * ny as f32) as usize % ny;
            let c = v[sy * nx + sx];
            let cc = ((c - 0.16) / 0.42).clamp(0.0, 1.0);
            let r = pitch * 0.62 * cc;
            if r >= 0.6 {
                fill_circle(
                    &mut pm,
                    s2((i as f32 + 0.5) * pitch),
                    s2((j as f32 + 0.5) * pitch),
                    s2(r),
                    &paint,
                );
                drawn += 1;
            }
        }
    }
    (pm, drawn)
}

/// Seed one rectangle of v-ink into the (u, v) state.
fn gs_seed(u: &mut [f32], v: &mut [f32], nx: usize, ny: usize, cx: i32, cy: i32, r: i32) {
    for yy in (cy - r).max(0)..(cy + r).min(ny as i32) {
        for xx in (cx - r).max(0)..(cx + r).min(nx as i32) {
            v[yy as usize * nx + xx as usize] += 0.5;
            u[yy as usize * nx + xx as usize] -= 0.5;
        }
    }
}

pub fn dapple(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let (nx, ny) = (110usize, 110usize);
    let f = 0.024 + rng.f64() * 0.008;
    let mut k = 0.050 + rng.f64() * 0.008;
    if rng.f64() > 0.4 {
        k = (0.050f64).max(k - 0.003);
    }
    let steps = 2800 + rng.int(0, 1000) as usize;
    let mut u = vec![1.0f32; nx * ny];
    let mut v = vec![0.0f32; nx * ny];
    for _ in 0..(26 + rng.int(0, 18) as usize) {
        let cx = rng.below(nx) as i32;
        let cy = (0.08 * ny as f64 + rng.f64() * 0.84 * ny as f64) as i32;
        let r = 2 + rng.int(0, 3) as i32;
        gs_seed(&mut u, &mut v, nx, ny, cx, cy, r);
    }
    gs_simulate(&mut u, &mut v, nx, ny, f as f32, k as f32, steps);
    let (pm, drawn) = halftone(&v, nx, ny, pal);
    if drawn < 40 {
        // field died: fall back to the canonical labyrinth parameters
        return dapple_fallback(pal);
    }
    pm
}

fn dapple_fallback(pal: &Palette) -> Pixmap {
    // deterministic canonical Gray-Scott labyrinth (f=0.029, k=0.052)
    let (nx, ny) = (110, 110);
    let (f, k) = (0.029f32, 0.052f32);
    let steps = 3600;
    let mut rng = Pcg64::new(0xF00D, 0xD00D);
    let mut u = vec![1.0f32; nx * ny];
    let mut v = vec![0.0f32; nx * ny];
    for _ in 0..30 {
        let cx = rng.below(nx) as i32;
        let cy = rng.below(ny) as i32;
        gs_seed(&mut u, &mut v, nx, ny, cx, cy, 2);
    }
    gs_simulate(&mut u, &mut v, nx, ny, f, k, steps);
    halftone(&v, nx, ny, pal).0
}

// --------------------------------------- genome: NEAT-style network, dashed ---

pub fn genome(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let x0 = 40.0;
    let x1 = ART - 40.0;
    let y0 = 40.0;
    let y1 = ART - 40.0;
    let layers = 4 + rng.int(0, 3) as usize;
    let mut per: Vec<usize> = (0..layers)
        .map(|li| {
            if li == 0 || li == layers - 1 {
                3 + rng.int(0, 3) as usize
            } else {
                4 + rng.int(0, 4) as usize
            }
        })
        .collect();
    *per.last_mut().unwrap() = (*per.last().unwrap()).max(2);

    let mut pos: Vec<Vec<(f32, f32)>> = Vec::new();
    for (li, &n) in per.iter().enumerate() {
        let xs = if layers > 1 {
            x0 + (x1 - x0) * (0.06 + 0.88 * li as f32 / (layers - 1) as f32)
        } else {
            (x0 + x1) / 2.0
        };
        let span = (y1 - y0 - 10.0).min(n as f32 * 76.0);
        let yc = (y0 + y1) / 2.0;
        let mut layer = Vec::new();
        for i in 0..n {
            layer.push((
                xs,
                yc - span / 2.0 + span * (i as f32 + 0.5) / n as f32
                    + rng.uniform_f32(-6.0, 6.0),
            ));
        }
        pos.push(layer);
    }

    let mut pm = art_pixmap();
    let paint = solid(pal.accent);
    for li in 0..layers - 1 {
        for &(ax, ay) in &pos[li] {
            let mut targets: Vec<usize> = (0..per[li + 1]).collect();
            let k = 1 + rng.int(0, 2).min(per[li + 1] as i64) as usize;
            let mut chosen = Vec::new();
            while !targets.is_empty() && chosen.len() < k {
                let j = rng.below(targets.len());
                chosen.push(targets.remove(j));
            }
            for t in chosen {
                let (bx, by) = pos[li + 1][t];
                let wgt = 0.25 + rng.f64() as f32 * 0.75;
                let lw = (1.6 + 2.6 * wgt) * 0.5;
                if rng.f64() < 0.12 {
                    // disabled gene, dashed
                    let segs = 22.0;
                    let mut s = 0;
                    while s < 22 {
                        let (t0, t1) = (s as f32 / segs, (s + 1) as f32 / segs);
                        line(
                            &mut pm,
                            s2(ax + (bx - ax) * t0),
                            s2(ay + (by - ay) * t0),
                            s2(ax + (bx - ax) * t1),
                            s2(ay + (by - ay) * t1),
                            2.4,
                            &paint,
                        );
                        s += 2;
                    }
                } else {
                    line(&mut pm, s2(ax), s2(ay), s2(bx), s2(by), s2(lw), &paint);
                }
            }
        }
    }
    for (li, layer) in pos.iter().enumerate() {
        for &(ax, ay) in layer {
            let r = if li == 0 || li == layers - 1 {
                16.0
            } else {
                11.0 + rng.f64() as f32 * 5.0
            };
            fill_circle(&mut pm, s2(ax), s2(ay), s2(r), &paint);
        }
    }
    if let Some(&(ox, oy)) = pos.last().and_then(|l| l.first()) {
        stroke_circle(&mut pm, s2(ox), s2(oy), s2(26.0), 4.0, &paint);
    }
    pm
}

