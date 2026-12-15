//! FAMILY: flow — CURRENTS & STREAMS (25 design species).
//!
//! Design language: motion made visible. The flow itself is the
//! protagonist — streamlines, meanders, eddies, braided channels; velocity
//! is legible through stroke weight and density (fast water thick/dense,
//! slow water hairline/sparse); laminar order against turbulent burst.
//! Each species is a genuinely different algorithm speaking one language;
//! every parameter is drawn from the Pcg64 stream (deterministic).

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::{Paint, Pixmap};

const TAU: f32 = std::f32::consts::TAU;
const PI_F: f32 = std::f32::consts::PI;
type Pt = (f32, f32);

// ---------------------------------------------------------------- helpers ---

#[inline]
fn ln(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, p: &Paint) {
    canvas::line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), p);
}

fn pl(pm: &mut Pixmap, pts: &[Pt], w: f32, p: &Paint) {
    if pts.len() < 2 {
        return;
    }
    let dev: Vec<(f32, f32)> = pts.iter().map(|q| (s2(q.0), s2(q.1))).collect();
    canvas::polyline(pm, &dev, s2(w), p);
}

fn fc(pm: &mut Pixmap, x: f32, y: f32, r: f32, p: &Paint) {
    canvas::fill_circle(pm, s2(x), s2(y), s2(r), p);
}

fn sc(pm: &mut Pixmap, x: f32, y: f32, r: f32, w: f32, p: &Paint) {
    canvas::stroke_circle(pm, s2(x), s2(y), s2(r), s2(w), p);
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn arrow_head(pm: &mut Pixmap, x: f32, y: f32, ang: f32, sz: f32, w: f32, p: &Paint) {
    ln(pm, x - sz * (ang - 0.42).cos(), y - sz * (ang - 0.42).sin(), x, y, w, p);
    ln(pm, x - sz * (ang + 0.42).cos(), y - sz * (ang + 0.42).sin(), x, y, w, p);
}

// ============================================================== 01 curl ----

/// CURL-NOISE STREAMLINES — divergence-free field from an fBm potential,
/// integrated across the plate at three depth layers.
fn flow_curl(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let gsz = 72usize;
    let psi = canvas::fbm(rng, gsz, 4, 4);
    let ink_hi = canvas::solid_a(pal.ink, 0.92);
    let ink_mid = canvas::solid_a(pal.ink, 0.75);
    let ink_lo = canvas::solid_a(pal.muted, 0.58);
    let acc = canvas::solid(pal.accent);
    let acc_i = rng.int(0, 60) as usize;
    let mut i = 0usize;
    for layer in 0..3 {
        let n = [22usize, 24, 18][layer];
        let step = [3.4f32, 5.2, 7.5][layer];
        let (p, w) = [
            (&ink_lo, 1.6f32),
            (&ink_mid, 2.0),
            (&ink_hi, 2.4),
        ][layer];
        for k in 0..n {
            // seed lines from left edge AND top edge for full-plate span
            let from_left = (k + layer) % 2 == 0;
            let y0 = lerp(44.0, 556.0, (k as f32 + rng.uniform_f32(0.0, 0.6)) / n as f32);
            let x0 = lerp(44.0, 556.0, (k as f32 + rng.uniform_f32(0.0, 0.6)) / n as f32);
            let mut x = if from_left { 40.0 } else { x0 };
            let mut y = if from_left { y0 } else { 40.0 };
            let mut pts = vec![(x, y)];
            for _ in 0..170 {
                let u = (x / 600.0 * (gsz - 2) as f32).clamp(1.0, (gsz - 3) as f32);
                let v = (y / 600.0 * (gsz - 2) as f32).clamp(1.0, (gsz - 3) as f32);
                let dpsi_dy = canvas::sample_bilinear(&psi, gsz, gsz, u + 1.0, v)
                    - canvas::sample_bilinear(&psi, gsz, gsz, u - 1.0, v);
                let dpsi_dx = canvas::sample_bilinear(&psi, gsz, gsz, u, v + 1.0)
                    - canvas::sample_bilinear(&psi, gsz, gsz, u, v - 1.0);
                // velocity = curl of psi: (d/dy, -d/dx); guard flat zones
                let vx = if dpsi_dy.abs() < 1e-4 { 1.0 } else { dpsi_dy };
                let vy = if dpsi_dx.abs() < 1e-4 { 0.0 } else { -dpsi_dx };
                let m = (vx * vx + vy * vy).sqrt().max(1e-6);
                let dx = vx / m * step;
                let dy = vy / m * step;
                // wall reflection: keep every streamline inside the plate
                if x + dx < 38.0 || x + dx > 562.0 {
                    x -= dx;
                } else {
                    x += dx;
                }
                if y + dy < 38.0 || y + dy > 562.0 {
                    y -= dy;
                } else {
                    y += dy;
                }
                pts.push((x, y));
            }
            if i == acc_i {
                pl(&mut pm, &pts, 2.6, &acc);
            } else {
                pl(&mut pm, &pts, w, p);
            }
            i += 1;
        }
    }
    pm
}

// ============================================================== 02 eddies ---

/// EDDY FIELD — a Kármán street behind two obstacles: staggered
/// spinning swirls alternating sign down a wake corridor.
fn flow_eddies(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let flow = canvas::solid_a(pal.ink, 0.5);
    let swirl = canvas::solid_a(pal.ink, 0.8);
    let acc = canvas::solid(pal.accent);
    let n_ob = rng.int(2, 3) as usize;
    let r_s = rng.uniform_f32(15.0, 22.0);
    let mut acc_placed = false;
    for ob in 0..n_ob {
        let bx = lerp(110.0, 200.0, ob as f32 / n_ob.max(1) as f32);
        let by = lerp(180.0, 420.0, rng.f64() as f32);
        let br = rng.uniform_f32(16.0, 26.0);
        // upstream lines stop at the body
        for k in 0..15 {
            let y = lerp(52.0, 548.0, k as f32 / 14.0) + rng.uniform_f32(-6.0, 6.0);
            let xe = (bx - br - 12.0).max(44.0);
            ln(&mut pm, 36.0, y, xe, y + rng.uniform_f32(-3.0, 3.0), 1.4, &flow);
        }
        // free-stream lines above and below the wake (the outer flow)
        for k in 0..4 {
            let yu = by - lane_outer(br, k);
            if yu > 40.0 {
                ln(&mut pm, bx + br, yu, 564.0, yu + rng.uniform_f32(-6.0, 6.0), 1.3, &flow);
            }
            let yd = by + lane_outer(br, k);
            if yd < 560.0 {
                ln(&mut pm, bx + br, yd, 564.0, yd + rng.uniform_f32(-6.0, 6.0), 1.3, &flow);
            }
        }
        sc(&mut pm, bx, by, br, 2.6, &ink);
        fc(&mut pm, bx, by, br * 0.18, &ink);
        // staggered swirls
        let lane = rng.uniform_f32(22.0, 34.0);
        let spacing = rng.uniform_f32(28.0, 36.0);
        let n_sw = rng.int(13, 18) as usize;
        for i in 0..n_sw {
            let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
            let x = bx + br + 24.0 + i as f32 * spacing;
            if x > 570.0 {
                break;
            }
            let y = by + side * lane + rng.uniform_f32(-3.0, 3.0);
            let spin = side * if rng.bernoulli(0.85) { 1.0 } else { -1.0 };
            let a0 = rng.uniform_f32(0.0, TAU);
            let sweep = spin * rng.uniform_f32(8.0, 11.5);
            let mut pts = Vec::new();
            for s in 0..=26 {
                let t = s as f32 / 26.0;
                let ang = a0 + sweep * t;
                let r = r_s * (1.0 - 0.78 * t);
                pts.push((x + r * ang.cos(), y + r * ang.sin()));
            }
            if !acc_placed && i == n_sw / 2 {
                pl(&mut pm, &pts, 2.4, &acc);
                acc_placed = true;
            } else {
                pl(&mut pm, &pts, 2.3, &swirl);
            }
            // wake corridor dashes between the lanes
            if i % 2 == 0 {
                ln(&mut pm, x, by, x + 10.0, by, 1.3, &flow);
            }
        }
    }
    pm
}

/// Y offsets of the free-stream lines above/below a wake of body radius.
fn lane_outer(br: f32, k: usize) -> f32 {
    br + 26.0 + k as f32 * 18.0
}

// ============================================================== 03 ribs -----

/// WIND RIBS — streamline bundles compressing around headlands: dark
/// coastal masses on two edges, bundles accelerating through the gap.
fn flow_ribs(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.8);
    let hi = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    let land = canvas::solid_a(pal.ink, 0.88);
    let n_b = rng.int(9, 13) as usize;
    let gap_y = rng.uniform_f32(240.0, 360.0);
    let gap_h = rng.uniform_f32(120.0, 190.0);
    // two headlands: top and bottom masses
    let coast = canvas::solid_a(pal.muted, 0.25);
    let mut coast_pts: Vec<Pt> = Vec::new();
    for i in 0..=40 {
        let t = i as f32 / 40.0;
        coast_pts.push((t * 600.0, gap_y - gap_h * (1.0 - t * 0.4) + 22.0 * (t * 6.0).sin()));
    }
    pl(&mut pm, &coast_pts, 2.0, &coast);
    let mut coast2: Vec<Pt> = Vec::new();
    for i in 0..=40 {
        let t = i as f32 / 40.0;
        coast2.push((t * 600.0, gap_y + gap_h * (1.0 - t * 0.3) - 18.0 * (t * 5.0).sin()));
    }
    pl(&mut pm, &coast2, 2.0, &coast);
    // land hatch above/below
    for i in 0..26 {
        let x = lerp(40.0, 560.0, i as f32 / 25.0);
        ln(&mut pm, x, 40.0, x + rng.uniform_f32(-8.0, 8.0), gap_y - gap_h - 30.0, 1.0, &ink);
        ln(&mut pm, x, 560.0, x + rng.uniform_f32(-8.0, 8.0), gap_y + gap_h + 30.0, 1.0, &ink);
    }
    // bundles through the gap
    let acc_b = rng.below(n_b);
    for b in 0..n_b {
        let y_c = lerp(gap_y - gap_h + 24.0, gap_y + gap_h - 24.0, b as f32 / (n_b - 1) as f32);
        let lines = rng.int(4, 7) as usize;
        let pinch = 1.0 - ((y_c - gap_y) / gap_h).abs() * 0.6;
        for j in 0..lines {
            let dy = (j as f32 - lines as f32 * 0.5) * rng.uniform_f32(5.0, 8.0) * pinch;
            let mut pts = Vec::new();
            for i in 0..=60 {
                let x = lerp(36.0, 564.0, i as f32 / 60.0);
                let bulge = ((x - 300.0) / 260.0).powi(2) * rng.uniform_f32(0.5, 1.0);
                let y = y_c + dy * (1.0 + bulge) + rng.uniform_f32(-1.0, 1.0);
                pts.push((x, y));
            }
            if b == acc_b && j == lines / 2 {
                pl(&mut pm, &pts, 2.0, &acc);
            } else if j % 3 == 0 {
                pl(&mut pm, &pts, 1.5, &hi);
            } else {
                pl(&mut pm, &pts, 1.8, &ink);
            }
        }
    }
    let _ = &land;
    pm
}

// ============================================================== 04 sand -----

/// SAND RIDGES — dune migration: overlapping crescent arcs marching
/// diagonally across the plate, slip-face ticks on the steep side.
fn flow_sand(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let crest = canvas::solid_a(pal.ink, 0.78);
    let slip = canvas::solid_a(pal.muted, 0.5);
    let acc = canvas::solid(pal.accent);
    let rows = rng.int(9, 13) as usize;
    let diag = rng.uniform_f32(0.3, 0.7);
    let w0 = rng.uniform_f32(150.0, 210.0);
    let acc_r = rng.below(rows);
    for r in 0..rows {
        let y = lerp(70.0, 530.0, r as f32 / (rows - 1) as f32);
        let x0 = 40.0 + r as f32 * diag * 34.0;
        let cres = rng.int(3, 5) as usize;
        for c in 0..cres {
            let cx = x0 + c as f32 * w0 * rng.uniform_f32(0.55, 0.8);
            let wid = w0 * rng.uniform_f32(0.7, 1.1);
            let hgt = rng.uniform_f32(22.0, 44.0);
            let mut pts = Vec::new();
            for i in 0..=36 {
                let t = -1.0 + 2.0 * i as f32 / 36.0;
                pts.push((cx + t * wid * 0.5, y + hgt * (1.0 - t * t)));
            }
            if r == acc_r && c == 1 {
                pl(&mut pm, &pts, 2.4, &acc);
            } else {
                pl(&mut pm, &pts, 1.9, &crest);
            }
            // slip-face ticks under the crest
            let n_t = rng.int(5, 8) as usize;
            for k in 1..n_t {
                let t = k as f32 / n_t as f32 - 0.5;
                let px = cx + t * wid * 0.5;
                let py = y + hgt * (1.0 - t * t);
                ln(&mut pm, px, py, px + 4.0, py + rng.uniform_f32(8.0, 15.0), 1.3, &slip);
            }
        }
    }
    pm
}

// ============================================================== 05 jet -----

/// INK JET — a jet entering still water: parallel laminar core lines
/// that burst into turbulent wiggle and spray particles downstream.
fn flow_jet(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let lam = canvas::solid_a(pal.ink, 0.85);
    let turb = canvas::solid_a(pal.ink, 0.55);
    let still = canvas::solid_a(pal.muted, 0.3);
    let acc = canvas::solid(pal.accent);
    let jy = rng.uniform_f32(240.0, 360.0);
    let jh = rng.uniform_f32(48.0, 76.0);
    let laminar_len = rng.uniform_f32(140.0, 210.0);
    let n_lam = rng.int(14, 18) as usize;
    // still water ghost lines
    for k in 0..13 {
        let y = lerp(64.0, 536.0, k as f32 / 12.0);
        ln(&mut pm, laminar_len + 60.0, y, 564.0, y + rng.uniform_f32(-4.0, 4.0), 1.2, &still);
    }
    // laminar core
    for k in 0..n_lam {
        let y = jy + (k as f32 / (n_lam - 1) as f32 - 0.5) * jh;
        ln(&mut pm, 36.0, y, laminar_len, y, 1.7, &lam);
        if k % 2 == 0 {
            ln(&mut pm, 36.0, y + 1.5, laminar_len, y + 1.5, 1.0, &still);
        }
    }
    ln(&mut pm, 36.0, jy - jh * 0.5, 36.0, jy + jh * 0.5, 2.4, &acc);
    // turbulent burst: widening wiggle cone + spray
    let mut y = jy;
    let mut x = laminar_len;
    let mut cone = jh * 0.5;
    while x < 560.0 {
        let step = rng.uniform_f32(14.0, 24.0);
        let nx = x + step;
        let ny = jy + rng.uniform_f32(-1.0, 1.0) * cone * 0.5;
        ln(&mut pm, x, y, nx, ny, 2.0, &turb);
        // spray droplets
        let nd = rng.int(3, 5) as usize;
        for _ in 0..nd {
            let dx = rng.uniform_f32(-cone, cone) * 0.8;
            ln(&mut pm, nx, ny, nx + dx * 0.4, ny + dx.abs() * 0.3, 1.2, &turb);
        }
        y = ny;
        cone *= 1.06;
        x = nx;
        // eddy arcs inside the cone (the mixing region)
        if rng.bernoulli(0.5) {
            let er = rng.uniform_f32(4.0, 9.0);
            sc(&mut pm, nx + rng.uniform_f32(-8.0, 8.0), ny, er, 1.2, &turb);
        }
        if rng.bernoulli(0.4) {
            fc(&mut pm, nx + rng.uniform_f32(-cone, cone) * 0.6,
                ny + rng.uniform_f32(-10.0, 10.0), rng.uniform_f32(1.0, 2.2), &turb);
        }
    }
    // shear lines bounding the cone
    for side in [-1.0f32, 1.0] {
        let mut pts = Vec::new();
        let mut x = laminar_len;
        let mut c = jh * 0.5;
        while x < 566.0 {
            pts.push((x, jy + side * c));
            c *= 1.055;
            x += 16.0;
        }
        pl(&mut pm, &pts, 1.4, &still);
    }
    pm
}

// ========================================================= 06 convection ---

/// CONVECTION CELLS — Rayleigh rolls: closed circulation loops stacked
/// in ranks, rotation arrows and temperature ticks.
fn flow_convection(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let loop_p = canvas::solid_a(pal.ink, 0.8);
    let inner_p = canvas::solid_a(pal.muted, 0.5);
    let acc = canvas::solid(pal.accent);
    let tick_p = canvas::solid_a(pal.ink, 0.4);
    let rows = rng.int(3, 4) as usize;
    let cols = rng.int(3, 5) as usize;
    let acc_r = rng.below(rows * cols);
    let mut i = 0usize;
    for r in 0..rows {
        for c in 0..cols {
            let cx = lerp(110.0, 490.0, c as f32 / (cols - 1).max(1) as f32)
                + rng.uniform_f32(-14.0, 14.0);
            let cy = lerp(120.0, 480.0, r as f32 / (rows - 1).max(1) as f32)
                + rng.uniform_f32(-14.0, 14.0);
            let rx = rng.uniform_f32(58.0, 84.0);
            let ry = rng.uniform_f32(38.0, 58.0);
            let dir = if (r + c) % 2 == 0 { 1.0f32 } else { -1.0 };
            let rot = rng.uniform_f32(0.0, TAU);
            // outer loop
            let mut pts = Vec::new();
            for s in 0..=56 {
                let a = rot + dir * TAU * s as f32 / 56.0;
                pts.push((cx + rx * a.cos(), cy + ry * a.sin()));
            }
            if i == acc_r {
                pl(&mut pm, &pts, 2.2, &acc);
            } else {
                pl(&mut pm, &pts, 2.0, &loop_p);
            }
            // inner loop
            let mut pts2 = Vec::new();
            for s in 0..=40 {
                let a = rot - dir * TAU * s as f32 / 40.0;
                pts2.push((cx + rx * 0.55 * a.cos(), cy + ry * 0.55 * a.sin()));
            }
            pl(&mut pm, &pts2, 1.3, &inner_p);
            // rotation arrow at top of roll
            let aa = rot - PI_F * 0.5 * dir;
            arrow_head(&mut pm, cx + rx * 0.82 * (rot + dir * PI_F * 0.5).cos(),
                cy + ry * 0.82 * (rot + dir * PI_F * 0.5).sin(), aa, 7.0, 1.3, &loop_p);
            // temperature ticks (hot base, cool top)
            for _k in 0..4 {
                let tx = cx + rng.uniform_f32(-rx, rx) * 0.7;
                ln(&mut pm, tx, cy + ry + 8.0, tx + 3.0, cy + ry + 14.0, 1.1, &tick_p);
                let tx2 = cx + rng.uniform_f32(-rx, rx) * 0.7;
                ln(&mut pm, tx2, cy - ry - 8.0, tx2 + 3.0, cy - ry - 12.0, 1.1, &tick_p);
            }
            i += 1;
        }
    }
    pm
}

// ============================================================== 07 melt -----

/// MELTWATER — braided channels: a network of streams splitting and
/// rejoining across the plate, bank hatching, one accent thread.
fn flow_melt(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.82);
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    let n_ch = rng.int(5, 7) as usize;
    let acc_c = rng.below(n_ch);
    let wob = rng.uniform_f32(6.0, 12.0);
    for ch in 0..n_ch {
        let y0 = lerp(90.0, 510.0, ch as f32 / (n_ch - 1).max(1) as f32)
            + rng.uniform_f32(-18.0, 18.0);
        let n_seg = rng.int(4, 6) as usize;
        let mut anabr: Vec<(f32, f32)> = vec![(36.0, y0)];
        let mut x = 36.0f32;
        let mut y = y0;
        for s_ in 0..n_seg {
            let seg_len = 528.0 / n_seg as f32;
            let tgt_y = y + rng.uniform_f32(-wob * 2.0, wob * 2.0);
            let mut pts = vec![(x, y)];
            for i in 1..=18 {
                let t = i as f32 / 18.0;
                let px = x + seg_len * t;
                let py = lerp(y, tgt_y, t) + (t * PI_F * rng.uniform_f32(0.8, 1.4)).sin() * wob;
                pts.push((px, py));
                if s_ == n_seg - 1 {
                    anabr.push((px, py));
                }
            }
            let w = rng.uniform_f32(1.9, 2.9);
            if ch == acc_c {
                pl(&mut pm, &pts, w + 0.6, &acc);
            } else {
                pl(&mut pm, &pts, w, &ink);
            }
            // bank hatching
            for k in 1..14 {
                let t = k as f32 / 14.0;
                let idx = ((pts.len() as f32) * t) as usize % pts.len();
                let (bx, by) = pts[idx];
                ln(&mut pm, bx, by - 6.0, bx - 2.0, by - 13.0, 1.2, &faint);
                ln(&mut pm, bx, by + 6.0, bx - 2.0, by + 13.0, 1.2, &faint);
            }
            // a fork: side branch leaving at the joint
            if rng.bernoulli(0.7) && s_ < n_seg - 1 {
                let mut bx = pts[pts.len() - 1].0;
                let mut by = pts[pts.len() - 1].1;
                let mut bang = rng.uniform_f32(0.4, 0.9) * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
                let mut bpts = vec![(bx, by)];
                for _ in 0..14 {
                    bang += rng.uniform_f32(-0.16, 0.16);
                    bx += 12.0 * bang.cos().max(0.3);
                    by += 12.0 * bang.sin();
                    if bx > 564.0 || by < 40.0 || by > 560.0 {
                        break;
                    }
                    bpts.push((bx, by));
                }
                pl(&mut pm, &bpts, 1.6, &faint);
            }
            x = pts[pts.len() - 1].0;
            y = tgt_y;
        }
    }
    pm
}

// ============================================================ 08 tracer -----

/// DYE TRACER — advected filaments: dye blobs sheared into long
/// filaments by a horizontal shear field.
fn flow_tracer(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.8);
    let faint = canvas::solid_a(pal.muted, 0.5);
    let acc = canvas::solid(pal.accent);
    let shear = rng.uniform_f32(0.008, 0.018);
    let n_b = rng.int(7, 11) as usize;
    let acc_b = rng.below(n_b);
    for b in 0..n_b {
        let cx = rng.uniform_f32(80.0, 240.0);
        let cy = rng.uniform_f32(90.0, 510.0);
        let n_seed = rng.int(5, 9) as usize;
        for s_ in 0..n_seed {
            let ox = cx + rng.uniform_f32(-14.0, 14.0);
            let oy = cy + rng.uniform_f32(-14.0, 14.0);
            let mut pts = vec![(ox, oy)];
            let mut x = ox;
            let mut y = oy;
            for i in 0..90 {
                // velocity: rightward, magnitude varying with y (shear bands)
                let band = (y / 90.0).sin();
                let vx = 4.0 + 3.4 * band * band;
                let vy = shear * (y - 300.0) * 0.6 + rng.uniform_f32(-0.4, 0.4);
                x += vx;
                y += vy;
                if x > 566.0 || y < 34.0 || y > 566.0 {
                    break;
                }
                pts.push((x, y));
                if i % 30 == 29 {
                    // fade dot marking the filament age
                    fc(&mut pm, x, y, 0.8, &faint);
                }
            }
            if b == acc_b && s_ == 0 {
                pl(&mut pm, &pts, 1.9, &acc);
            } else if s_ % 2 == 0 {
                pl(&mut pm, &pts, 1.3, &ink);
            } else {
                pl(&mut pm, &pts, 1.1, &faint);
            }
        }
    }
    pm
}

// ============================================================ 09 bubble ----

/// BUBBLE TRAIN — a rising plume: wobbly columns of circles, size
/// shrinking with height, some accent bubbles at the leading edge.
fn flow_bubble(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.75);
    let acc = canvas::solid(pal.accent);
    let col_p = canvas::solid_a(pal.muted, 0.35);
    let n_col = rng.int(3, 5) as usize;
    let acc_c = rng.below(n_col);
    for c in 0..n_col {
        let mut x = lerp(100.0, 500.0, c as f32 / (n_col - 1).max(1) as f32);
        let mut y = rng.uniform_f32(540.0, 560.0);
        let mut r = rng.uniform_f32(15.0, 21.0);
        let drift = rng.uniform_f32(-0.5, 0.5);
        while y > 60.0 {
            sc(&mut pm, x, y, r, 2.1, &ink);
            if rng.bernoulli(0.3) {
                // interior glint
                ln(&mut pm, x - r * 0.4, y + r * 0.2, x + r * 0.3, y - r * 0.4, 1.0, &ink);
            }
            if c == acc_c && y < 200.0 && rng.bernoulli(0.3) {
                fc(&mut pm, x, y, r * 0.3, &acc);
            }
            // wake tail
            ln(&mut pm, x, y + r + 3.0, x - drift * 4.0, y + r + 12.0, 1.3, &col_p);
            y -= r * 1.9 + rng.uniform_f32(4.0, 10.0);
            x += drift * rng.uniform_f32(3.0, 7.0) + rng.uniform_f32(-2.0, 2.0);
            r *= 0.965;
            if r < 3.0 {
                r = 2.2;
            }
        }
        // column guide
        let mut pts: Vec<Pt> = Vec::new();
        let gx = lerp(120.0, 480.0, c as f32 / (n_col - 1).max(1) as f32);
        for i in 0..=30 {
            pts.push((gx + drift * i as f32 * 4.0, lerp(560.0, 60.0, i as f32 / 30.0)));
        }
        pl(&mut pm, &pts, 1.0, &col_p);
    }
    pm
}

// ============================================================= 10 grass ----

/// GRASS FIELD — wind-swept strokes: hundreds of short strokes each bent
/// by the same gust field, density varying smoothly.
fn flow_grass(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let gsz = 48usize;
    let gust = canvas::fbm(rng, gsz, 3, 3);
    let ink = canvas::solid_a(pal.ink, 0.8);
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    let n = rng.int(420, 640) as usize;
    let acc_i = rng.below(n);
    let base_a = rng.uniform_f32(-0.6, 0.6);
    for k in 0..n {
        let x = rng.uniform_f32(40.0, 560.0);
        let y = rng.uniform_f32(40.0, 560.0);
        let g = canvas::sample_bilinear(&gust, gsz, gsz, x / 600.0 * (gsz - 2) as f32,
            y / 600.0 * (gsz - 2) as f32);
        let len = lerp(17.0, 34.0, g) * rng.uniform_f32(0.7, 1.2);
        let bend = (g * 2.0 - 1.0) * 0.7;
        let a0 = base_a + bend * 0.4;
        let mut pts = vec![(x, y)];
        let mut px = x;
        let mut py = y;
        let mut a = a0;
        for _ in 0..4 {
            a += bend * 0.3 + rng.uniform_f32(-0.08, 0.08);
            px += (len / 4.0) * a.cos();
            py -= (len / 4.0) * (1.0 - a * a * 0.3).max(0.4) * a.sin().abs().max(0.3);
            pts.push((px, py));
        }
        if k == acc_i {
            pl(&mut pm, &pts, 2.0, &acc);
        } else if k % 3 == 0 {
            pl(&mut pm, &pts, 1.2, &ink);
        } else {
            pl(&mut pm, &pts, 1.5, &faint);
        }
    }
    pm
}

// ============================================================= 11 smoke ----

/// SMOKE PLUME — one buoyant lazy curling ribbon with fBm wobble and
/// side puffs detaching from the column.
fn flow_smoke(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.75);
    let puff = canvas::solid_a(pal.muted, 0.4);
    let acc = canvas::solid(pal.accent);
    let gsz = 40usize;
    let wf = canvas::fbm(rng, gsz, 3, 3);
    // THREE ribbons rising (a smoke column has siblings)
    let n_rib = rng.int(3, 4) as usize;
    let acc_r = rng.below(n_rib);
    for rib in 0..n_rib {
        let bx = lerp(200.0, 400.0, rib as f32 / n_rib as f32)
            + rng.uniform_f32(-30.0, 30.0);
        let scale = if rib == acc_r { 1.0 } else { 0.72 };
        let mut pts: Vec<Pt> = vec![(bx, 560.0)];
        let mut x = bx;
        let mut y = 560.0f32;
        let amp0 = rng.uniform_f32(10.0, 16.0) * scale;
        let mut i = 0;
        while y > 70.0 {
            let t = 1.0 - y / 560.0;
            let amp = amp0 + t * t * 60.0 * scale;
            let w = canvas::sample_bilinear(&wf, gsz, gsz, x / 600.0 * (gsz - 2) as f32,
                y / 600.0 * (gsz - 2) as f32);
            x += (w * 2.0 - 1.0) * amp * 0.5 + (t * PI_F * 2.2).sin() * amp * 0.6;
            y -= 7.0;
            pts.push((x, y));
            i += 1;
            if i % 5 == 0 {
                // ghost echo of the ribbon (smoke volume)
                let echo: Vec<Pt> = pts.iter().rev().take(6).map(|q| (q.0 + 8.0, q.1)).collect();
                pl(&mut pm, &echo, 2.0, &puff);
            }
        }
        if rib == acc_r {
            pl(&mut pm, &pts, 4.0, &ink);
            fc(&mut pm, bx, 556.0, 3.4, &acc);
        } else {
            pl(&mut pm, &pts, 3.0, &ink);
            fc(&mut pm, bx, 556.0, 2.6, &ink);
        }
    }
    // side puffs at all heights, scattered along the rising band
    let n_puff = rng.int(16, 24) as usize;
    for k in 0..n_puff {
        let t = k as f32 / n_puff as f32;
        let py = lerp(540.0, 90.0, t);
        let px = 300.0 + (py / 90.0).sin() * lerp(30.0, 110.0, t)
            + rng.uniform_f32(-40.0, 40.0);
        let pr = rng.uniform_f32(3.0, 8.0) * (1.0 - t * 0.5);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        sc(&mut pm, px + side * pr * 1.8, py, pr, 1.9, &puff);
    }
    // ground haze at the base
    for k in 0..14 {
        let hx = lerp(120.0, 480.0, k as f32 / 13.0);
        sc(&mut pm, hx, 548.0 + rng.uniform_f32(-6.0, 6.0), rng.uniform_f32(8.0, 16.0), 1.6, &puff);
    }
    pm
}

// ========================================================= 12 turbulence ----

/// TURBULENCE SLICE — velocity magnitude bars: the vector field slice
/// as stacked horizon bars, thick in the jet core, jittered at edges.
fn flow_turbulence(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.8);
    let faint = canvas::solid_a(pal.muted, 0.4);
    let acc = canvas::solid(pal.accent);
    let rows = rng.int(25, 33) as usize;
    let acc_r = rng.below(rows);
    let core_y = rng.uniform_f32(0.35, 0.65);
    for r in 0..rows {
        let t = r as f32 / (rows - 1) as f32;
        let y = lerp(56.0, 544.0, t);
        // velocity magnitude profile: Gaussian around core
        let mag = (-((t - core_y) / 0.22).powi(2)).exp();
        let x0 = 300.0 - mag * rng.uniform_f32(200.0, 250.0);
        let x1 = 300.0 + mag * rng.uniform_f32(200.0, 250.0);
        // the bar as a segmented horizon line with jitter
        let n_seg = 26;
        let mut pts = Vec::new();
        for s_ in 0..=n_seg {
            let u = s_ as f32 / n_seg as f32;
            let x = lerp(x0, x1, u);
            let edge = 1.0 - ((u - 0.5) * 2.0).abs();
            let j = (1.0 - mag * 0.6) * (1.0 - edge) * rng.uniform_f32(-6.0, 6.0);
            pts.push((x, y + j));
        }
        // ghost partner row offset half a row (slice thickness)
        if r % 2 == 0 {
            let off = 6.5;
            let ghost: Vec<Pt> = pts.iter().map(|q| (q.0, q.1 + off)).collect();
            pl(&mut pm, &ghost, 1.6, &faint);
        }
        if r == acc_r {
            pl(&mut pm, &pts, 2.2, &acc);
        } else if r % 4 == 0 {
            pl(&mut pm, &pts, 1.5, &faint);
        } else {
            pl(&mut pm, &pts, 2.2, &ink);
        }
        // magnitude ticks at both bar ends
        ln(&mut pm, x1, y, x1 + 7.0, y, 1.4, &faint);
        ln(&mut pm, x0, y, x0 - 7.0, y, 1.4, &faint);
    }
    // core marker
    ln(&mut pm, 44.0, lerp(56.0, 544.0, core_y), 556.0, lerp(56.0, 544.0, core_y), 1.0, &faint);
    pm
}

// ============================================================= 13 drift ----

/// DRIFT LINES — ocean surface currents: great-arc curved bands
/// clustered by gyres, arrowheads at the drift tips.
fn flow_drift(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.75);
    let faint = canvas::solid_a(pal.muted, 0.4);
    let acc = canvas::solid(pal.accent);
    let n_g = rng.int(2, 3) as usize;
    let acc_g = rng.below(n_g);
    // connective great arcs spanning the plate (the current bands)
    for band in 0..5 {
        let mut pts = Vec::new();
        let ph = rng.uniform_f32(0.0, TAU);
        for i in 0..=44 {
            let u = i as f32 / 44.0;
            pts.push((lerp(40.0, 560.0, u),
                lerp(90.0, 510.0, 0.2 + 0.3 * band as f32)
                + (u * PI_F * 1.3 + ph).sin() * (60.0 + 26.0 * band as f32)));
        }
        pl(&mut pm, &pts, 2.0, &faint);
        // band tick dots along the arc
        for (bi, q) in pts.iter().enumerate() {
            if bi % 6 == 0 {
                fc(&mut pm, q.0, q.1, 1.2, &faint);
            }
        }
    }
    for g in 0..n_g {
        let gcx = lerp(170.0, 430.0, g as f32 / (n_g - 1).max(1) as f32);
        let gcy = lerp(170.0, 430.0, rng.f64() as f32);
        let span = rng.uniform_f32(150.0, 230.0);
        let n_l = rng.int(12, 16) as usize;
        for l in 0..n_l {
            let r = span * (0.3 + 0.7 * l as f32 / n_l as f32);
            let a0 = rng.uniform_f32(-0.6, 0.2);
            let a1 = a0 + rng.uniform_f32(1.6, 3.2);
            let mut pts = Vec::new();
            for s_ in 0..=30 {
                let a = lerp(a0, a1, s_ as f32 / 30.0);
                pts.push((gcx + r * a.cos(), gcy + r * 0.62 * a.sin()));
            }
            let w = rng.uniform_f32(1.8, 2.5);
            if g == acc_g && l == n_l / 2 {
                pl(&mut pm, &pts, 2.0, &acc);
            } else if l % 3 == 0 {
                pl(&mut pm, &pts, w, &ink);
            } else {
                pl(&mut pm, &pts, w, &faint);
            }
            // arrowhead at the tip
            let (tx, ty) = pts[pts.len() - 1];
            let (_ux, _uy) = pts[pts.len() - 1];
            let (px, py) = pts[pts.len() - 4];
            let ang = (ty - py).atan2(tx - px);
            arrow_head(&mut pm, tx, ty, ang, 8.0, 1.5, &ink);
        }
    }
    pm
}

// ============================================================= 14 layer ----

/// DENSITY LAYERS — stratified shear: horizontal bands slipping at
/// their interfaces, each band drawn as long lines with interface waves.
fn flow_layer(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.75);
    let inter = canvas::solid_a(pal.ink, 0.9);
    let faint = canvas::solid_a(pal.muted, 0.4);
    let acc = canvas::solid(pal.accent);
    let bands = rng.int(5, 8) as usize;
    let mut ys: Vec<f32> = Vec::new();
    for b in 0..=bands {
        ys.push(lerp(56.0, 544.0, b as f32 / bands as f32));
    }
    let acc_b = rng.below(bands);
    for b in 0..bands {
        let y0 = ys[b];
        let y1 = ys[b + 1];
        let n_l = rng.int(3, 5) as usize;
        for l in 0..n_l {
            let y = lerp(y0 + 6.0, y1 - 6.0, l as f32 / (n_l - 1).max(1) as f32);
            let mut pts = Vec::new();
            let ph = rng.uniform_f32(0.0, TAU);
            for i in 0..=48 {
                let x = lerp(36.0, 564.0, i as f32 / 48.0);
                // internal lamination: gentle long wave
                let w = (x / 140.0 + ph).sin() * 4.0;
                pts.push((x, y + w));
            }
            pl(&mut pm, &pts, 1.2, if l % 2 == 0 { &ink } else { &faint });
        }
        // the sheared interface: a breaking wave line + ticks
        let ph = rng.uniform_f32(0.0, TAU);
        let amp = rng.uniform_f32(5.0, 11.0);
        let mut pts = Vec::new();
        for i in 0..=60 {
            let x = lerp(36.0, 564.0, i as f32 / 60.0);
            let k = (x / 90.0 * rng.uniform_f32(0.9, 1.1) + ph).sin();
            pts.push((x, y1 + k * amp));
        }
        if b == acc_b {
            pl(&mut pm, &pts, 2.0, &acc);
        } else {
            pl(&mut pm, &pts, 1.6, &inter);
        }
        // interface ticks (mixing)
        for k in 0..10 {
            let x = lerp(50.0, 550.0, k as f32 / 9.0);
            ln(&mut pm, x, y1 - 5.0, x + 2.0, y1 + 5.0, 0.9, &faint);
        }
    }
    pm
}

// ============================================================== 15 pour ----

/// POURING STREAM — a stream entering a pool: the falling ribbon,
/// splash ellipse rings, droplets, and the pool's surface lines.
fn flow_pour(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.85);
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    let sx = rng.uniform_f32(150.0, 280.0);
    let pool_cy = rng.uniform_f32(440.0, 480.0);
    let pool_rx = rng.uniform_f32(210.0, 250.0);
    let pool_ry = pool_rx * rng.uniform_f32(0.32, 0.44);
    // the falling stream: wavy ribbon from top
    let mut pts = Vec::new();
    let mut x;
    for i in 0..=40 {
        let y = lerp(36.0, pool_cy - 14.0, i as f32 / 40.0);
        x = sx + (y / 60.0).sin() * 6.0;
        pts.push((x, y));
    }
    pl(&mut pm, &pts, 4.2, &ink);
    let x2 = pts[pts.len() - 1].0 + 6.0;
    let echo: Vec<Pt> = pts.iter().map(|q| (q.0 + 5.0, q.1)).collect();
    pl(&mut pm, &echo, 1.6, &faint);
    // pool surface lines
    for k in 0..13 {
        let y = lerp(pool_cy + 12.0, 562.0, k as f32 / 12.0);
        let spread = (1.0 - (y - pool_cy) / 130.0).max(0.2);
        ln(&mut pm, 300.0 - pool_rx * spread, y, 300.0 + pool_rx * spread, y,
            2.6, &faint);
    }
    // cross-wave ticks along the pool surface
    for k in 0..16 {
        let tx = lerp(120.0, 480.0, k as f32 / 15.0);
        let ty = pool_cy + 18.0 + (k % 3) as f32 * 22.0;
        ln(&mut pm, tx, ty - 3.0, tx + 4.0, ty + 3.0, 1.2, &faint);
    }
    // splash rings (ellipses as polylines)
    let rings = rng.int(5, 7) as usize;
    for k in 1..=rings {
        let r = 14.0 + k as f32 * rng.uniform_f32(14.0, 20.0);
        let mut pts = Vec::new();
        for i in 0..=40 {
            let a = TAU * i as f32 / 40.0;
            pts.push((x2 + r * a.cos(), pool_cy - 6.0 + r * pool_ry / pool_rx * 0.4 * a.sin()));
        }
        if k == rings {
            pl(&mut pm, &pts, 1.8, &acc);
        } else {
            pl(&mut pm, &pts, 2.0, &faint);
        }
    }
    // droplets
    let n_d = rng.int(22, 32) as usize;
    for _ in 0..n_d {
        let dx = rng.uniform_f32(-90.0, 90.0);
        let dy = rng.uniform_f32(-70.0, -20.0);
        let dr = rng.uniform_f32(1.7, 3.4);
        fc(&mut pm, x2 + dx, pool_cy + dy, dr, &ink);
    }
    // impact cross
    ln(&mut pm, x2 - 8.0, pool_cy - 6.0, x2 + 8.0, pool_cy - 6.0, 1.6, &ink);
    // side feeder streams (the pour spreads)
    for side in [-1.0f32, 1.0] {
        let mut pts = Vec::new();
        let fx = x2 + side * 30.0;
        for i in 0..=12 {
            let u = i as f32 / 12.0;
            pts.push((fx + side * u * 24.0, lerp(70.0, pool_cy - 8.0, u * u)));
        }
        pl(&mut pm, &pts, 2.5, &ink);
    }
    pm
}

// ============================================================== 16 gyre ----

/// GYRE MAP — nested circulation ovals per basin with arrowheads on the
/// transport arms; the plate is two or three basins.
fn flow_gyre(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.78);
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    let n_b = rng.int(2, 3) as usize;
    let acc_b = rng.below(n_b);
    for b in 0..n_b {
        let gx = lerp(180.0, 420.0, if n_b == 2 { b as f32 } else { b as f32 / 2.0 });
        let gy = lerp(180.0, 420.0, rng.f64() as f32);
        let rx = rng.uniform_f32(120.0, 160.0);
        let ry = rng.uniform_f32(80.0, 120.0);
        let n_ov = rng.int(6, 9) as usize;
        for o in 0..n_ov {
            let k = o as f32 / n_ov as f32;
            let ox = rx * (0.4 + 0.6 * k);
            let oy = ry * (0.4 + 0.6 * k);
            let mut pts = Vec::new();
            for i in 0..=48 {
                let a = TAU * i as f32 / 48.0;
                pts.push((gx + ox * a.cos(), gy + oy * a.sin()));
            }
            if b == acc_b && o == n_ov - 1 {
                pl(&mut pm, &pts, 2.0, &acc);
            } else {
                pl(&mut pm, &pts, 1.7, &ink);
            }
            if o == 0 {
                pl(&mut pm, &pts, 1.0, &faint);
            }
        }
        // transport arrows at E and W of the outermost oval
        for side in [0.0f32, PI_F] {
            let ax = gx + rx * side.cos();
            let ay = gy;
            let ang = if side == 0.0 { PI_F * 0.5 } else { -PI_F * 0.5 };
            arrow_head(&mut pm, ax, ay, ang, 8.0, 1.4, &ink);
        }
        // center drift tick
        fc(&mut pm, gx, gy, 2.0, &ink);
    }
    pm
}

// ============================================================== 17 wake ----

/// WAKE BEHIND HULL — feathered V crests with Mach lines: nested V
/// fronts opening from a moving hull, feather ticks inside.
fn flow_wake(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.8);
    const MACH: f32 = 19.5; // half-angle of the envelope
    let faint = canvas::solid_a(pal.muted, 0.4);
    let acc = canvas::solid(pal.accent);
    let hx = rng.uniform_f32(150.0, 230.0);
    let hy = rng.uniform_f32(260.0, 340.0);
    let n_v = rng.int(14, 20) as usize;
    let acc_v = rng.below(n_v);
    // free-stream lines above and below the wake
    for k in 0..5 {
        let yu = hy - 110.0 - k as f32 * 42.0;
        if yu > 40.0 {
            ln(&mut pm, 36.0, yu, 564.0, yu + rng.uniform_f32(-5.0, 5.0), 1.3, &faint);
        }
        let yd = hy + 110.0 + k as f32 * 42.0;
        if yd < 560.0 {
            ln(&mut pm, 36.0, yd, 564.0, yd + rng.uniform_f32(-5.0, 5.0), 1.3, &faint);
        }
    }
    for k in 0..n_v {
        let v = k as f32 / (n_v - 1) as f32;
        let x0 = hx + v * rng.uniform_f32(28.0, 40.0);
        let len = v * rng.uniform_f32(330.0, 400.0);
        for side in [-1.0f32, 1.0] {
            let ang = PI_F + side * MACH * PI_F / 180.0 * 2.2;
            let ex = x0 + len * ang.cos().abs();
            let ey = hy + side * len * (MACH * PI_F / 180.0).tan() * 0.9;
            if ey < 36.0 || ey > 564.0 || ex > 564.0 {
                continue;
            }
            // feather ticks along the crest
            let n_f = 8;
            for f_ in 1..=n_f {
                let t = f_ as f32 / (n_f + 1) as f32;
                let fx = lerp(x0, ex, t);
                let fy = lerp(hy, ey, t);
                ln(&mut pm, fx, fy, fx + 5.0, fy + side * 9.0, 1.2, &faint);
            }
            if k == acc_v && side > 0.0 {
                ln(&mut pm, x0, hy, ex, ey, 2.0, &acc);
            } else {
                ln(&mut pm, x0, hy, ex, ey, 1.8, &ink);
            }
        }
    }
    // the hull: small hull silhouette with waterline
    ln(&mut pm, hx - 22.0, hy, hx + 16.0, hy, 2.4, &ink);
    let hull: Vec<Pt> = vec![(hx - 22.0, hy), (hx - 16.0, hy - 9.0), (hx + 8.0, hy - 9.0),
        (hx + 16.0, hy)];
    pl(&mut pm, &hull, 1.6, &ink);
    // bow Mach line
    ln(&mut pm, hx + 16.0, hy - 6.0, hx + 90.0, hy - 32.0, 1.0, &faint);
    ln(&mut pm, hx + 16.0, hy + 2.0, hx + 90.0, hy + 30.0, 1.0, &faint);
    pm
}

// ========================================================== 18 cascade -----

/// CASCADE — stepped falls: water stepping down rock ledges, each
/// step's water line, foam dots at the plunge points.
fn flow_cascade(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rock = canvas::solid_a(pal.ink, 0.85);
    let water = canvas::solid_a(pal.ink, 0.65);
    const FOAM: f32 = 1.0;
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    let steps = rng.int(5, 8) as usize;
    let mut x = rng.uniform_f32(70.0, 130.0);
    let mut y = 60.0f32;
    let acc_s = rng.below(steps);
    for s_ in 0..steps {
        let w = rng.uniform_f32(120.0, 200.0);
        let h = rng.uniform_f32(48.0, 78.0);
        // ledge rock
        ln(&mut pm, x, y, x + w, y, 3.1, &rock);
        for k in 0..((w / 14.0) as usize).max(3) {
            let tx = x + k as f32 * 14.0;
            ln(&mut pm, tx, y, tx - 4.0, y + 8.0, 1.0, &faint);
        }
        // falling water: vertical wavy lines
        let n_w = rng.int(5, 8) as usize;
        for _k in 0..n_w {
            let wx = x + rng.uniform_f32(8.0, w - 8.0);
            let mut pts = vec![(wx, y)];
            for i in 1..=6 {
                pts.push((wx + (i % 2) as f32 * rng.uniform_f32(-3.0, 3.0),
                    lerp(y, y + h, i as f32 / 6.0)));
            }
            pl(&mut pm, &pts, 1.7, &water);
        }
        // foam at the plunge
        for _k in 0..17 {
            let fx = x + rng.uniform_f32(4.0, w - 4.0);
            fc(&mut pm, fx, y + h + rng.uniform_f32(0.0, 6.0),
                rng.uniform_f32(0.8, 1.8), &faint);
        }
        if s_ == acc_s {
            // accent one waterfall thread
            let wx = x + w * 0.5;
            let mut pts = vec![(wx, y)];
            for i in 1..=6 {
                pts.push((wx, lerp(y, y + h, i as f32 / 6.0)));
            }
            pl(&mut pm, &pts, 2.7, &acc);
        }
        x += w * rng.uniform_f32(0.45, 0.7);
        y += h;
        if x > 470.0 {
            x = rng.uniform_f32(80.0, 200.0);
        }
        if y > 500.0 {
            break;
        }
    }
    let _ = FOAM;
    // pool at the base
    let n_pool = 5;
    for k in 0..n_pool {
        let py = lerp(y, 560.0, k as f32 / n_pool as f32);
        ln(&mut pm, x - 60.0, py, x + 130.0, py + rng.uniform_f32(-3.0, 3.0), 1.0, &faint);
    }
    pm
}

// =========================================================== 19 meadow -----

/// WIND RIPPLES — interference: two crossing wave trains of grass
/// strokes forming a moire ripple field across the plate.
fn flow_meadow(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.75);
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    let a1 = rng.uniform_f32(-0.5, 0.5);
    let a2 = a1 + rng.uniform_f32(0.5, 1.1);
    let n1 = rng.int(20, 26) as usize;
    let n2 = rng.int(20, 26) as usize;
    let len = rng.uniform_f32(26.0, 40.0);
    // train 1
    for k in 0..n1 {
        let d = lerp(50.0, 550.0, k as f32 / n1 as f32);
        for i in 0..16 {
            let ox = lerp(40.0, 560.0, i as f32 / 15.0);
            let oy = d + (ox / 70.0 + k as f32).sin() * 8.0;
            let mut pts = vec![(ox, oy)];
            pts.push((ox + len * 0.4 * a1.cos(), oy + len * 0.4 * (1.0 - 0.3)));
            pts.push((ox + len * a1.cos(), oy + len * 0.55 * a1.sin().abs() - len * 0.3));
            pl(&mut pm, &pts, 1.1, if k % 2 == 0 { &ink } else { &faint });
        }
    }
    // train 2 (crossing)
    for k in 0..n2 {
        let d = lerp(50.0, 550.0, k as f32 / n2 as f32);
        for i in 0..16 {
            let oy = lerp(40.0, 560.0, i as f32 / 15.0);
            let ox = d + (oy / 70.0 + k as f32 * 0.7).sin() * 8.0;
            let mut pts = vec![(ox, oy)];
            pts.push((ox + len * 0.4 * a2.cos(), oy + len * 0.2));
            pts.push((ox + len * a2.cos(), oy + len * 0.5 * a2.sin() - len * 0.2));
            pl(&mut pm, &pts, 1.1, if k % 2 == 0 { &faint } else { &ink });
        }
    }
    // accent: one ripple crest highlighted
    let ax = rng.uniform_f32(200.0, 400.0);
    let ay = rng.uniform_f32(200.0, 400.0);
    let mut pts = Vec::new();
    for i in 0..=14 {
        let t = i as f32 / 14.0;
        pts.push((ax - 70.0 + t * 140.0, ay + (t * PI_F).sin() * 10.0));
    }
    pl(&mut pm, &pts, 2.0, &acc);
    pm
}

// ========================================================== 20 current -----

/// ISOBAR FLOW — pressure-driven: closed isobar contours from a field,
/// flow lines running between them, geostrophic and perpendicular.
fn flow_current(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let gsz = 96usize;
    let field = canvas::fbm(rng, gsz, 4, 4);
    let iso = canvas::solid_a(pal.ink, 0.55);
    let flow = canvas::solid_a(pal.ink, 0.85);
    const GEO: f32 = 0.0;
    let faint = canvas::solid_a(pal.muted, 0.4);
    let acc = canvas::solid(pal.accent);
    let qs = [0.2f64, 0.32, 0.44, 0.56, 0.68, 0.8];
    let levels = canvas::contour_levels(&field, &qs);
    for lv in &levels {
        let segs = canvas::contour_segments(&field, gsz, gsz, *lv);
        let dev: Vec<(f32, f32)> = segs
            .iter()
            .map(|&(a, b, c, d)| {
                (
                    (a + c) * 0.5 / gsz as f32 * 600.0,
                    (b + d) * 0.5 / gsz as f32 * 600.0,
                )
            })
            .collect();
        // draw the isobar as scattered short dashes (station plots)
        for (i, p) in dev.iter().enumerate() {
            if i % 2 == 0 {
                let _ = p;
            }
        }
        for w_ in dev.chunks(1) {
            for seg in w_ {
                fc(&mut pm, seg.0, seg.1, 0.8, &iso);
            }
        }
    }
    // flow lines: follow contours (parallel to isobars — geostrophic)
    let n_f = rng.int(16, 22) as usize;
    let acc_f = rng.below(n_f);
    for f_ in 0..n_f {
        let mut x = rng.uniform_f32(40.0, 560.0);
        let mut y = rng.uniform_f32(40.0, 560.0);
        let mut pts = vec![(x, y)];
        for _ in 0..120 {
            let u = x / 600.0 * (gsz - 2) as f32;
            let v = y / 600.0 * (gsz - 2) as f32;
            let dx = canvas::sample_bilinear(&field, gsz, gsz, u + 1.5, v)
                - canvas::sample_bilinear(&field, gsz, gsz, u - 1.5, v);
            let dy = canvas::sample_bilinear(&field, gsz, gsz, u, v + 1.5)
                - canvas::sample_bilinear(&field, gsz, gsz, u, v - 1.5);
            // along-isobar direction = (-dy, dx)
            let vx = -dy;
            let vy = dx;
            let m = (vx * vx + vy * vy).sqrt().max(1e-6);
            x += vx / m * 5.0;
            y += vy / m * 5.0;
            if x < 36.0 || x > 564.0 || y < 36.0 || y > 564.0 {
                break;
            }
            pts.push((x, y));
        }
        if f_ == acc_f {
            pl(&mut pm, &pts, 2.0, &acc);
        } else if f_ % 3 == 0 {
            pl(&mut pm, &pts, 1.2, &flow);
        } else {
            pl(&mut pm, &pts, 1.4, &faint);
        }
    }
    let _ = GEO;
    pm
}

// ============================================================== 21 lava -----

/// LAVA CHANNEL — crusted flow: braided glowing channels from a vent,
/// cooled crust edges, molten-core windows, columnar joint ticks.
fn flow_lava(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let crust = canvas::solid_a(pal.ink, 0.8);
    let core = canvas::solid_a(pal.ink, 0.9);
    const JOINT: f32 = 0.9;
    let faint = canvas::solid_a(pal.muted, 0.4);
    let acc = canvas::solid(pal.accent);
    let vx = rng.uniform_f32(260.0, 340.0);
    let vy = rng.uniform_f32(60.0, 100.0);
    let n_ch = rng.int(4, 6) as usize;
    let acc_c = rng.below(n_ch);
    fc(&mut pm, vx, vy, 6.0, &acc);
    sc(&mut pm, vx, vy, 11.0, 1.6, &crust);
    for c in 0..n_ch {
        let drift = (c as f32 - n_ch as f32 * 0.5) * rng.uniform_f32(26.0, 40.0);
        let mut x = vx;
        let mut y = vy;
        let mut a = PI_F * 0.5 + drift * 0.008;
        let mut pts = vec![(x, y)];
        let mut windows: Vec<Pt> = Vec::new();
        for i in 0..90 {
            a += rng.uniform_f32(-0.3, 0.3) * 0.4;
            // spread outward with distance
            a = lerp(a, PI_F * 0.5 + drift * 0.01, 0.06);
            x += 9.0 * a.cos();
            y += 9.0 * a.sin();
            if x < 40.0 || x > 560.0 || y > 560.0 {
                break;
            }
            pts.push((x, y));
            if i > 6 && i % 11 == 0 {
                windows.push((x, y));
            }
        }
        // crust edges: two offset ghost polylines
        let e1: Vec<Pt> = pts.iter().map(|q| (q.0 + 7.0, q.1)).collect();
        let e2: Vec<Pt> = pts.iter().map(|q| (q.0 - 7.0, q.1)).collect();
        pl(&mut pm, &e1, 1.6, &faint);
        pl(&mut pm, &e2, 1.6, &faint);
        // the core channel
        if c == acc_c {
            pl(&mut pm, &pts, 2.6, &acc);
        } else {
            pl(&mut pm, &pts, 2.4, &core);
        }
        // molten windows between crust edges
        for &(wx, wy) in &windows {
            ln(&mut pm, wx - 7.0, wy, wx + 7.0, wy, 2.0, &core);
        }
        // columnar joint ticks on the flanks
        for k in (4..pts.len()).step_by(5) {
            ln(&mut pm, pts[k].0 - 9.0, pts[k].1, pts[k].0 - 14.0, pts[k].1 + 3.0, JOINT, &faint);
            ln(&mut pm, pts[k].0 + 9.0, pts[k].1, pts[k].0 + 14.0, pts[k].1 + 3.0, JOINT, &faint);
        }
    }
    // lobate toes at the bottom edge
    for _k in 0..11 {
        let tx = rng.uniform_f32(100.0, 500.0);
        let mut pts = Vec::new();
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            pts.push((tx + (t - 0.5) * 46.0, 560.0 - (1.0 - (t - 0.5).abs() * 2.0) * 12.0));
        }
        pl(&mut pm, &pts, 1.7, &crust);
    }
    pm
}

// =========================================================== 22 glacier ----

/// GLACIER FLOW — crevasse field: flowlines from a cirque funnel torn
/// by transverse crevasse rows, broken rung ticks, medial moraine.
fn flow_glacier(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    const CIRQUE: f32 = 1.0;
    let ink = canvas::solid_a(pal.ink, 0.78);
    let crev = canvas::solid_a(pal.ink, 0.9);
    let faint = canvas::solid_a(pal.muted, 0.4);
    let acc = canvas::solid(pal.accent);
    let top_y = 70.0;
    let n_f = rng.int(13, 19) as usize;
    let acc_f = rng.below(n_f);
    let crev_rows = rng.int(6, 9) as usize;
    // flowlines: funnel from cirque, splay at the terminus
    for f_ in 0..n_f {
        let t = f_ as f32 / (n_f - 1) as f32;
        let x0 = lerp(230.0, 370.0, t);
        let _spread = lerp(0.15, 1.0, t);
        let mut pts = vec![(x0, top_y)];
        let mut x = x0;
        let mut y;
        for i in 0..60 {
            let prog = i as f32 / 60.0;
            // funnel down then splay
            let lane = lerp(0.18, 1.0, prog.min(0.35) / 0.35) * lerp(1.0, 1.5, prog.max(0.35) - 0.35).max(1.0);
            let cx = 300.0 + (t - 0.5) * 2.0 * 250.0 * lane;
            y = lerp(top_y, 560.0, prog);
            x = lerp(x, cx, 0.08);
            pts.push((x, y));
        }
        if f_ == acc_f {
            pl(&mut pm, &pts, 2.0, &acc);
        } else if f_ % 3 == 0 {
            pl(&mut pm, &pts, 1.2, &ink);
        } else {
            pl(&mut pm, &pts, 1.8, &faint);
        }
    }
    // transverse crevasse rows: torn gaps + jagged marks
    for r in 0..crev_rows {
        let cy = lerp(150.0, 520.0, r as f32 / (crev_rows - 1) as f32)
            + rng.uniform_f32(-14.0, 14.0);
        let half_w = lerp(60.0, 230.0, (cy - 70.0) / 490.0);
        let n_c = rng.int(10, 15) as usize;
        for k in 0..n_c {
            let cx = 300.0 + (k as f32 / (n_c - 1) as f32 - 0.5) * 2.0 * half_w;
            let jitter = rng.uniform_f32(-6.0, 6.0);
            ln(&mut pm, cx - 10.0, cy + jitter, cx + 10.0, cy + jitter + rng.uniform_f32(-5.0, 5.0),
                1.7, &crev);
        }
    }
    // medial moraine: dotted center line
    let mut my = 150.0f32;
    while my < 540.0 {
        fc(&mut pm, 300.0 + (my / 120.0).sin() * 10.0, my, 1.2, &crev);
        my += 16.0;
    }
    let _ = CIRQUE;
    pm
}

// ======================================================== 23 spiral_in ----

/// DRAIN VORTEX — log-spiral arms feeding a dark drain: arms swelling
/// inward, dimple rings, gliders riding the arms.
fn flow_spiral_in(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.8);
    const DIMPLE: f32 = 1.0;
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    let cx = rng.uniform_f32(270.0, 330.0);
    let cy = rng.uniform_f32(270.0, 330.0);
    let arms = rng.int(5, 8) as usize;
    let acc_a = rng.below(arms);
    let b = rng.uniform_f32(0.18, 0.3); // log spiral growth
    for a_ in 0..arms {
        let th0 = TAU * a_ as f32 / arms as f32 + rng.uniform_f32(0.0, 0.3);
        let mut pts = Vec::new();
        let mut th = 0.0f32;
        let r_max = rng.uniform_f32(240.0, 260.0);
        while th < rng.uniform_f32(3.0, 4.2) {
            let r = r_max * (-b * th).exp();
            if r < 14.0 {
                break;
            }
            pts.push((cx + r * (th0 + th).cos(), cy + r * (th0 + th).sin()));
            th += 0.06;
        }
        pts.reverse(); // draw outside-in
        // weight swells inward
        let w = lerp(1.8, 3.4, th / 4.0);
        // companion ghost arm (the vortex has two flanks per arm)
        let ghost_arm: Vec<Pt> = pts.iter().map(|q| (q.0 + 6.0, q.1 + 6.0)).collect();
        pl(&mut pm, &ghost_arm, w * 0.6, &faint);
        if a_ == acc_a {
            pl(&mut pm, &pts, w + 0.5, &acc);
        } else {
            pl(&mut pm, &pts, w, &ink);
        }
        // gliders: dots riding the arm
        for k in 0..6 {
            let idx = (pts.len() as f32 * k as f32 / 6.0) as usize % pts.len().max(1);
            if let Some(p) = pts.get(idx) {
                fc(&mut pm, p.0, p.1, 1.6, &faint);
            }
        }
    }
    // dimple rings at the drain
    sc(&mut pm, cx, cy, 16.0, DIMPLE + 0.2, &ink);
    sc(&mut pm, cx, cy, 10.0, DIMPLE, &faint);
    fc(&mut pm, cx, cy, 4.0, &acc);
    pm
}

// ========================================================== 24 updraft ----

/// UPDRAFT THERMALS — stacked rising columns: ruffled bubble caps leaning
/// in shear, sink gaps between, circling glider marks.
fn flow_updraft(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    const SHEAR: f32 = 0.0;
    let ink = canvas::solid_a(pal.ink, 0.8);
    const RUFFLE: f32 = 1.1;
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    let n_col = rng.int(3, 4) as usize;
    let acc_c = rng.below(n_col);
    for c in 0..n_col {
        let mut x = lerp(110.0, 490.0, c as f32 / (n_col - 1).max(1) as f32);
        let lean = rng.uniform_f32(-0.3, 0.3);
        let mut y = rng.uniform_f32(540.0, 560.0);
        let mut cap_r = rng.uniform_f32(26.0, 38.0);
        while y > 70.0 {
            // ruffled cap: wavy arc
            let mut pts = Vec::new();
            for i in 0..=24 {
                let t = i as f32 / 24.0;
                let a = PI_F + t * PI_F;
                pts.push((x + cap_r * a.cos() * rng.uniform_f32(0.85, 1.15),
                    y + cap_r * 0.6 * a.sin() * rng.uniform_f32(0.7, 1.2)));
            }
            pl(&mut pm, &pts, RUFFLE + 0.7, &ink);
            // thermal trail lines down the column
            for k in 0..3 {
                let dx = (k as f32 - 1.0) * cap_r * 0.5;
                ln(&mut pm, x + dx, y + cap_r * 0.6, x + dx + lean * 14.0, y + cap_r * 0.6 + 20.0,
                    1.4, &faint);
            }
            if c == acc_c && y < 220.0 {
                // gliders circling in this column
                for g in 0..3 {
                    let ga = TAU * g as f32 / 3.0;
                    let gx = x + 30.0 * ga.cos();
                    let gy = y - 30.0 + 18.0 * ga.sin();
                    arrow_head(&mut pm, gx, gy, ga + PI_F * 0.5, 6.0, 1.1, &acc);
                }
            }
            y -= cap_r * rng.uniform_f32(1.1, 1.6);
            x += lean * cap_r * 0.5;
            cap_r *= 0.97;
            if cap_r < 10.0 {
                cap_r = 10.0;
            }
        }
    }
    let _ = SHEAR;
    pm
}

// ============================================================ 25 shoal -----

/// SHOAL WATER — refraction bends: an eikonal wave train bending over a
/// Gaussian shoal, dashed depth contours, breaker ticks at the crest.
fn flow_shoal(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.85);
    const DEPTH: f32 = 1.0;
    let faint = canvas::solid_a(pal.muted, 0.45);
    let acc = canvas::solid(pal.accent);
    // the shoal: a Gaussian mound centered off-plate-middle
    let sx = rng.uniform_f32(240.0, 360.0);
    let sy = rng.uniform_f32(260.0, 340.0);
    let s_r = rng.uniform_f32(140.0, 190.0);
    // depth contours (dashed ellipses)
    for k in 1..4 {
        let r = s_r * k as f32 / 4.0;
        let mut pts = Vec::new();
        for i in 0..=44 {
            let a = TAU * i as f32 / 44.0;
            pts.push((sx + r * a.cos() * 1.15, sy + r * a.sin() * 0.8));
        }
        // dashed: take every run of 4
        for seg in pts.chunks(4) {
            if seg.len() > 1 {
                pl(&mut pm, &seg[..2], DEPTH + 0.4, &faint);
            }
        }
    }
    // wave crests marching left-to-right in shared time, bending over the shoal
    let n_crest = rng.int(9, 13) as usize;
    let acc_c = rng.below(n_crest);
    for c in 0..n_crest {
        let phase = c as f32 * rng.uniform_f32(30.0, 40.0);
        let mut pts = Vec::new();
        for i in 0..=60 {
            let y = lerp(40.0, 560.0, i as f32 / 60.0);
            // local depth slows the wave over the shoal: crest bulges back
            let d = ((y - sy) / (s_r * 0.8)).powi(2);
            let delay = (-d).exp() * rng.uniform_f32(26.0, 40.0);
            let x = 40.0 + ((i as f32 / 60.0) * 520.0 + phase - delay).min(520.0).max(0.0);
            pts.push((x, y));
        }
        if c == acc_c {
            pl(&mut pm, &pts, 2.0, &acc);
        } else {
            pl(&mut pm, &pts, 1.9, &ink);
        }
        // breaker ticks where the crest crosses the shoal band
        for k in 0..5 {
            let by = sy - s_r * 0.6 + k as f32 * s_r * 0.3;
            let d = ((by - sy) / (s_r * 0.8)).powi(2);
            let delay = (-d).exp() * 34.0;
            let bx = 40.0 + ((by - 40.0) / 520.0 * 520.0 + phase - delay).min(520.0).max(0.0);
            ln(&mut pm, bx - 5.0, by - 6.0, bx + 5.0, by - 6.0, 1.5, &faint);
        }
    }
    pm
}

// ------------------------------------------------------------------ defs ---

pub static DEFS: &[EngineDef] = &[
    EngineDef {
        name: "flow_curl",
        label: "CURL-NOISE STREAMLINES - DIVERGENCE-FREE FIELD",
        families: &["ice", "coldblue", "abyss"],
        draw: flow_curl,
    },
    EngineDef {
        name: "flow_eddies",
        label: "EDDY FIELD - KARMAN STREET BEHIND BODIES",
        families: &["coldblue", "ultramarine", "night"],
        draw: flow_eddies,
    },
    EngineDef {
        name: "flow_ribs",
        label: "WIND RIBS - BUNDLES THROUGH A GAP",
        families: &["bone", "ivory", "sepia"],
        draw: flow_ribs,
    },
    EngineDef {
        name: "flow_sand",
        label: "SAND RIDGES - DUNE MIGRATION",
        families: &["sepia", "rye", "ivory"],
        draw: flow_sand,
    },
    EngineDef {
        name: "flow_jet",
        label: "INK JET - LAMINAR TO TURBULENT",
        families: &["noir", "ivory", "bone"],
        draw: flow_jet,
    },
    EngineDef {
        name: "flow_convection",
        label: "CONVECTION CELLS - RAYLEIGH ROLLS",
        families: &["carnelian", "oxblood", "sepia"],
        draw: flow_convection,
    },
    EngineDef {
        name: "flow_melt",
        label: "MELTWATER - BRAIDED CHANNELS",
        families: &["glacier", "ice", "coldblue"],
        draw: flow_melt,
    },
    EngineDef {
        name: "flow_tracer",
        label: "DYE TRACER - ADVCTED FILAMENTS",
        families: &["moss", "forest", "meadow"],
        draw: flow_tracer,
    },
    EngineDef {
        name: "flow_bubble",
        label: "BUBBLE TRAIN - RISING PLUME",
        families: &["salt", "ice", "glacier"],
        draw: flow_bubble,
    },
    EngineDef {
        name: "flow_grass",
        label: "GRASS FIELD - WIND-SWEPT STROKES",
        families: &["meadow", "moss", "sakura"],
        draw: flow_grass,
    },
    EngineDef {
        name: "flow_smoke",
        label: "SMOKE PLUME - BUOYANT LAZY CURL",
        families: &["charcoal", "warmgray", "noir"],
        draw: flow_smoke,
    },
    EngineDef {
        name: "flow_turbulence",
        label: "TURBULENCE SLICE - VELOCITY BARS",
        families: &["indigo", "ultramarine", "night"],
        draw: flow_turbulence,
    },
    EngineDef {
        name: "flow_drift",
        label: "DRIFT LINES - SURFACE CURRENTS",
        families: &["abyss", "coldblue", "indigo"],
        draw: flow_drift,
    },
    EngineDef {
        name: "flow_layer",
        label: "DENSITY LAYERS - STRATIFIED SHEAR",
        families: &["glacier", "salt", "bone"],
        draw: flow_layer,
    },
    EngineDef {
        name: "flow_pour",
        label: "POURING STREAM - SPLASHING POOL",
        families: &["sepia", "bone", "ivory"],
        draw: flow_pour,
    },
    EngineDef {
        name: "flow_gyre",
        label: "GYRE MAP - BASIN CIRCLES",
        families: &["coldblue", "night", "abyss"],
        draw: flow_gyre,
    },
    EngineDef {
        name: "flow_wake",
        label: "WAKE BEHIND HULL - FEATHERED CRESTS",
        families: &["ultramarine", "ice", "glacier"],
        draw: flow_wake,
    },
    EngineDef {
        name: "flow_cascade",
        label: "CASCADE - STEPPED FALL",
        families: &["moss", "forest", "verdigris"],
        draw: flow_cascade,
    },
    EngineDef {
        name: "flow_meadow",
        label: "WIND RIPPLES - FIELD INTERFERENCE",
        families: &["meadow", "sakura", "rye"],
        draw: flow_meadow,
    },
    EngineDef {
        name: "flow_current",
        label: "ISOBAR FLOW - PRESSURE-DRIVEN",
        families: &["sepia", "warmgray", "bone"],
        draw: flow_current,
    },
    EngineDef {
        name: "flow_lava",
        label: "LAVA CHANNEL - CRUSTED FLOW",
        families: &["oxblood", "carnelian", "charcoal"],
        draw: flow_lava,
    },
    EngineDef {
        name: "flow_glacier",
        label: "GLACIER FLOW - CREVASSE FIELD",
        families: &["glacier", "ice", "salt"],
        draw: flow_glacier,
    },
    EngineDef {
        name: "flow_spiral_in",
        label: "DRAIN VORTEX - LOG SPIRAL ARMS",
        families: &["abyss", "night", "plum"],
        draw: flow_spiral_in,
    },
    EngineDef {
        name: "flow_updraft",
        label: "UPDRAFT THERMALS - RISING COLUMNS",
        families: &["warmgray", "sepia", "ivory"],
        draw: flow_updraft,
    },
    EngineDef {
        name: "flow_shoal",
        label: "SHOAL WATER - REFRACTION BENDS",
        families: &["ice", "coldblue", "glacier"],
        draw: flow_shoal,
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
        assert_eq!(DEFS.len(), 25, "must contribute exactly 25 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
