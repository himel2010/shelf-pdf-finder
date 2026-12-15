//! FAMILY: op — optical & perceptual.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * vibratory contrast: systematic repetition with systematic perturbation
//!   * geometry that misbehaves in the eye — moire, illusion, impossible figure
//!   * duotone discipline: ink on paper, exactly one accent moment per plate
//!   * the plate is claimed by a full-field system, never by a doodle
//!
//! Every engine is a DISTINCT algorithm, and all variation flows from the
//! Pcg64 stream so different books get different plates.

use crate::canvas::{
    box_blur3, contour_levels, contour_segments, fbm, fill_circle, fill_rect, fill_rounded_rect,
    line, polyline, sample_bilinear, solid, solid_a, stroke_circle, stroke_rect,
};
use crate::palette::{gradient3, lerp, Palette};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2, ART};
use tiny_skia::Pixmap;

// const FAMILY: &str = "op";
// const FAMILY_LABEL: &str = "OPTICAL & PERCEPTUAL";

pub static DEFS: &[EngineDef] = &[
        EngineDef { name: "op_moire_rings", label: "MOIRÉ RINGS - OFFSET CENTERS", families: &["bone", "noir", "ivory"], draw: moire_rings },
        EngineDef { name: "op_bridge_grid", label: "BRIDGE LINE - LINE INTENSITY", families: &["glacier", "ice", "noir"], draw: bridge_grid },
        EngineDef { name: "op_vibration_grid", label: "CHESS VIBRATION - CORNER DOTS", families: &["ivory", "noir", "bone"], draw: vibration_grid },
        EngineDef { name: "op_warped_grid", label: "WARP GRID - PLASTIC DEFORM", families: &["abyss", "indigo", "noir"], draw: warped_grid },
        EngineDef { name: "op_twist", label: "TORSION COLUMNS - TWIST STACK", families: &["bone", "noir", "ivory"], draw: twist },
        EngineDef { name: "op_enigma", label: "ENIGMA RAYS - STARE CENTER", families: &["charcoal", "night", "noir"], draw: enigma },
        EngineDef { name: "op_levitation", label: "LEVITATION CUBES - GROUNDED SHADOWS", families: &["ivory", "bone", "noir"], draw: levitation },
        EngineDef { name: "op_necker", label: "NECKER GRID - AMBIGUOUS CUBES", families: &["bone", "noir", "ivory"], draw: necker },
        EngineDef { name: "op_fraser", label: "FRASER SPIRAL - CONCENTRIC TWIST", families: &["bone", "noir", "ivory"], draw: fraser },
        EngineDef { name: "op_cafe_wall", label: "CAFÉ WALL - MORTAR OFFSET", families: &["bone", "noir", "warmgray"], draw: cafe_wall },
        EngineDef { name: "op_munker", label: "MUNKER BARS - STRIPE CONTEXT", families: &["ivory", "salt", "noir"], draw: munker },
        EngineDef { name: "op_scintillating", label: "SCINTILLATING GRID - GHOST DOTS", families: &["charcoal", "abyss", "night"], draw: scintillating },
        EngineDef { name: "op_riley_curves", label: "RHYTHM CURVES - PARALLEL WOBBLE", families: &["glacier", "indigo", "coldblue"], draw: riley_curves },
        EngineDef { name: "op_zollner", label: "ZÖLLNER LINES - SKEW CROSS", families: &["bone", "noir", "ivory"], draw: zollner },
        EngineDef { name: "op_ponzo", label: "PONZO GRADIENT - CONVERGING FRAME", families: &["sepia", "rye", "noir"], draw: ponzo },
        EngineDef { name: "op_kanizsa", label: "KANIZSA TRIANGLE - ILLUSORY EDGES", families: &["bone", "noir", "ivory"], draw: kanizsa },
        EngineDef { name: "op_lilac_chaser", label: "LILAC GRID - FADE RING", families: &["plum", "sakura", "noir"], draw: lilac_chaser },
        EngineDef { name: "op_orbison", label: "ORBISON BOX - PERSPECTIVE WARP", families: &["bone", "noir", "ice"], draw: orbison },
        EngineDef { name: "op_troxic", label: "TROXLER FRINGE - PERIPHERAL BLOOM", families: &["warmgray", "ivory", "bone"], draw: troxic },
        EngineDef { name: "op_bullseye", label: "BULLSEYE BANDS - CONTRAST RAMP", families: &["destijl", "noir", "oxblood"], draw: bullseye },
        EngineDef { name: "op_waterfall", label: "WATERFALL FIGURE - IMPOSSIBLE GEAR", families: &["rye", "sepia", "noir"], draw: waterfall },
        EngineDef { name: "op_reverspectives", label: "REVERSERIE - CORNER BOXES", families: &["destijl", "bone", "noir"], draw: reverspectives },
        EngineDef { name: "op_dalmatian", label: "DALMATIAN FIELD - CAMOUFLAGE POP", families: &["ivory", "sepia", "bone"], draw: dalmatian },
        EngineDef { name: "op_mach_bands", label: "MACH BANDS - TONE STEPS", families: &["salt", "coldblue", "ice"], draw: mach_bands },
        EngineDef { name: "op_hermann", label: "HERMANN GRID - GHOSTING CROSS", families: &["bone", "noir", "ivory"], draw: hermann },
];

// ---------------------------------------------------------------------------
// small helpers (logical coordinates in, s2() scaling inside)
// ---------------------------------------------------------------------------

#[inline]
fn sq(a: f32) -> f32 {
    a * a
}

/// Hatch a convex quad with parallel lines running from edge p0->p1 to edge
/// p3->p2 (all logical coordinates).
fn hatch_quad(
    pm: &mut Pixmap,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    spacing: f32,
    w: f32,
    paint: &tiny_skia::Paint,
) {
    let h = (((p3.1 - p0.1) + (p2.1 - p1.1)) * 0.5).abs();
    let n = ((h / spacing.max(0.5)).round() as usize).clamp(1, 400);
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let ax = p0.0 + (p1.0 - p0.0) * t;
        let ay = p0.1 + (p1.1 - p0.1) * t;
        let bx = p3.0 + (p2.0 - p3.0) * t;
        let by = p3.1 + (p2.1 - p3.1) * t;
        line(pm, s2(ax), s2(ay), s2(bx), s2(by), s2(w), paint);
    }
}

/// Filled "pac-man" disc: sector fan from the centre; the mouth (missing
/// wedge) of half-angle `mouth` faces direction `mouth_ang`. Logical coords.
fn pac_disc(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    mouth_ang: f32,
    mouth: f32,
    paint: &tiny_skia::Paint,
) {
    let a0 = mouth_ang + mouth;
    let a1 = mouth_ang - mouth + std::f32::consts::TAU;
    let span = (a1 - a0).max(0.05);
    let steps = ((span / 0.040) as usize).clamp(8, 420);
    let da = span / steps as f32;
    let w = (r * da * 1.06).max(1.1);
    for i in 0..=steps {
        let a = a0 + da * i as f32;
        line(
            pm,
            s2(cx),
            s2(cy),
            s2(cx + a.cos() * r),
            s2(cy + a.sin() * r),
            s2(w),
            paint,
        );
    }
    fill_circle(pm, s2(cx), s2(cy), s2(w * 0.75), paint);
}

/// Staircase polyline from a to b with n steps (horizontal run, vertical
/// fall). Returns the logical-space points.
fn staircase(a: (f32, f32), b: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    let n = n.max(1);
    let dx = (b.0 - a.0) / n as f32;
    let dy = (b.1 - a.1) / n as f32;
    let mut pts = vec![a];
    let mut p = a;
    for _ in 0..n {
        p.0 += dx;
        pts.push(p);
        p.1 += dy;
        pts.push(p);
    }
    pts
}

// ---------------------------------------------------------------------------
// 1. MOIRÉ RINGS — two ring families at slightly different spacing beat
// ---------------------------------------------------------------------------

fn moire_rings(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let cy = rng.uniform_f32(268.0, 332.0);
    let off = rng.uniform_f32(52.0, 108.0);
    let (ax, bx) = (ART * 0.5 - off * 0.5, ART * 0.5 + off * 0.5);
    let sa = rng.uniform_f32(7.4, 9.4);
    let ratio = rng.uniform_f32(1.045, 1.10);
    let w = rng.uniform_f32(0.78, 1.02);
    let n = 36;
    let acc_at = n * 3 / 5;
    let acc = solid(pal.accent);
    let mut acc_done = false;
    for i in 1..=n {
        let ra = sa * i as f32;
        if ra < 298.0 {
            stroke_circle(&mut pm, s2(ax), s2(cy), s2(ra), s2(w), &ink);
        }
        let rb = sa * ratio * i as f32;
        if rb < 298.0 {
            if !acc_done && i >= acc_at {
                stroke_circle(&mut pm, s2(bx), s2(cy), s2(rb), s2(3.1), &acc);
                acc_done = true;
            } else {
                stroke_circle(&mut pm, s2(bx), s2(cy), s2(rb), s2(w), &ink);
            }
        }
    }
    // registration dots at the two generating centres
    let reg = solid_a(pal.ink, 0.85);
    fill_circle(&mut pm, s2(ax), s2(cy), s2(2.6), &reg);
    fill_circle(&mut pm, s2(bx), s2(cy), s2(2.6), &reg);
    pm
}

// ---------------------------------------------------------------------------
// 2. BRIDGE LINE — a uniform horizontal hairline field parting around a bulb
// ---------------------------------------------------------------------------

fn bridge_grid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let cx = rng.uniform_f32(250.0, 350.0);
    let cy = rng.uniform_f32(235.0, 325.0);
    let rx = rng.uniform_f32(92.0, 138.0);
    let ry = rng.uniform_f32(72.0, 104.0);
    let rows = rng.int(44, 54) as usize;
    let (top, bot) = (44.0, 556.0);
    let amp = rng.uniform_f32(1.7, 2.4); // parting strength
    let env = rng.uniform_f32(0.85, 1.30); // horizontal falloff of the bulge
    let acc = solid(pal.accent);
    // the row nearest the bulb axis carries the accent
    let acc_row = (((cy - top) / (bot - top) * (rows as f32 - 1.0)).round() as usize)
        .clamp(0, rows - 1);
    let mut y0s: Vec<f32> = Vec::with_capacity(rows);
    for r in 0..rows {
        y0s.push(top + (bot - top) * (r as f32) / (rows as f32 - 1.0));
    }
    for (r, &y0) in y0s.iter().enumerate() {
        if r == acc_row {
            continue;
        }
        let t = r as f32 / (rows as f32 - 1.0);
        let wl = 1.2 + 0.55 * t; // grounding: heavier toward the bottom
        let u = (y0 - cy) / ry;
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(48);
        for k in 0..=46 {
            let x = 40.0 + 520.0 * (k as f32) / 46.0;
            let dx = (x - cx) / rx;
            let bump = (1.0 - u * u).max(0.0);
            let part = amp * u * bump * bump * bump;
            let disp = ry * part * (-env * dx * dx).exp();
            pts.push((s2(x), s2(y0 + disp)));
        }
        polyline(&mut pm, &pts, s2(wl), &ink);
    }
    // accent axis line through the bulb
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(48);
    for k in 0..=46 {
        let x = 40.0 + 520.0 * (k as f32) / 46.0;
        pts.push((s2(x), s2(cy)));
    }
    polyline(&mut pm, &pts, s2(2.1), &acc);
    // margin ticks every 4th row (plotter feel)
    for (r, &y0) in y0s.iter().enumerate() {
        if r % 4 == 0 {
            line(&mut pm, s2(34.0), s2(y0), s2(42.0), s2(y0), s2(1.1), &ink);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 3. CHESS VIBRATION — checker with a phase seam and vibrating corner dots
// ---------------------------------------------------------------------------

fn vibration_grid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let n = rng.int(11, 14) as i64;
    let (x0, y0) = (48.0, 48.0);
    let span = 504.0;
    let cell = span / n as f32;
    let seam = (2 + rng.below((n - 3) as usize)) as i64; // dislocation column
    let phase = rng.below(2) as i64;
    for j in 0..n {
        for i in 0..n {
            let mut on = (i + j + phase) % 2 == 0;
            if i >= seam {
                on = !on;
            }
            if on {
                fill_rect(
                    &mut pm,
                    s2(x0 + i as f32 * cell),
                    s2(y0 + j as f32 * cell),
                    s2(cell),
                    s2(cell),
                    &ink,
                );
            }
        }
    }
    // corner dots at every intersection — the vibration
    let dot_r = cell * rng.uniform_f32(0.075, 0.105);
    let dot = solid(pal.muted);
    for j in 0..=n {
        for i in 0..=n {
            fill_circle(
                &mut pm,
                s2(x0 + i as f32 * cell),
                s2(y0 + j as f32 * cell),
                s2(dot_r),
                &dot,
            );
        }
    }
    // one hot corner
    let ai = (1 + rng.below((n as usize).saturating_sub(1))) as f32;
    let aj = (1 + rng.below((n as usize).saturating_sub(1))) as f32;
    let acc = solid(pal.accent);
    fill_circle(
        &mut pm,
        s2(x0 + ai * cell),
        s2(y0 + aj * cell),
        s2(dot_r * 1.9),
        &acc,
    );
    pm
}

// ---------------------------------------------------------------------------
// 4. WARP GRID — a square grid plastically deformed by a radial swirl
// ---------------------------------------------------------------------------

fn warped_grid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    const G: usize = 19;
    let g = G;
    let cx = rng.uniform_f32(255.0, 345.0);
    let cy = rng.uniform_f32(255.0, 345.0);
    let k1 = rng.uniform_f32(0.55, 1.05);
    let r1 = rng.uniform_f32(210.0, 270.0);
    let two = rng.bernoulli(0.55);
    let (cx2, cy2, k2, rr2) = if two {
        (
            ART - cx,
            ART - cy,
            -rng.uniform_f32(0.35, 0.7),
            rng.uniform_f32(150.0, 220.0),
        )
    } else {
        (cx, cy, 0.0, 1.0)
    };
    let field = fbm(rng, 64, 3, 4);
    let jitter_amp = rng.uniform_f32(3.0, 7.0);
    let mut grid = vec![[(0f32, 0f32); G]; G];
    for j in 0..g {
        for i in 0..g {
            let x = 40.0 + 520.0 * (i as f32) / (g as f32 - 1.0);
            let y = 40.0 + 520.0 * (j as f32) / (g as f32 - 1.0);
            let (dx, dy) = (x - cx, y - cy);
            let r = (dx * dx + dy * dy).sqrt().max(1.0);
            let th = k1 * sq((1.0 - r / r1).max(0.0));
            let (c, s) = (th.cos(), th.sin());
            let (nx, ny) = (dx * c - dy * s, dx * s + dy * c);
            let (fx, fy) = (cx + nx, cy + ny);
            let (dx2, dy2) = (fx - cx2, fy - cy2);
            let r2v = (dx2 * dx2 + dy2 * dy2).sqrt().max(1.0);
            let th2 = k2 * sq((1.0 - r2v / rr2).max(0.0));
            let (c2, s2v) = (th2.cos(), th2.sin());
            let jx = (sample_bilinear(
                &field,
                64,
                64,
                i as f32 * 63.0 / (g as f32 - 1.0),
                j as f32 * 63.0 / (g as f32 - 1.0),
            ) - 0.5)
                * jitter_amp;
            let jy = (sample_bilinear(
                &field,
                64,
                64,
                j as f32 * 63.0 / (g as f32 - 1.0),
                i as f32 * 63.0 / (g as f32 - 1.0),
            ) - 0.5)
                * jitter_amp;
            grid[j][i] = (
                cx2 + dx2 * c2 - dy2 * s2v + jx,
                cy2 + dx2 * s2v + dy2 * c2 + jy,
            );
        }
    }
    let ink = solid(pal.ink);
    let soft = solid_a(pal.ink, 0.72);
    // columns, softer
    for i in 0..g {
        let path: Vec<(f32, f32)> = (0..g)
            .map(|j| (s2(grid[j][i].0), s2(grid[j][i].1)))
            .collect();
        polyline(&mut pm, &path, s2(1.05), &soft);
    }
    let acc_col = rng.below(g);
    // rows, ink; one accent seam
    for j in 0..g {
        let path: Vec<(f32, f32)> = (0..g)
            .map(|i| (s2(grid[j][i].0), s2(grid[j][i].1)))
            .collect();
        if j == acc_col {
            polyline(&mut pm, &path, s2(2.6), &solid(pal.accent));
        } else {
            polyline(&mut pm, &path, s2(1.2), &ink);
        }
    }
    fill_circle(&mut pm, s2(cx), s2(cy), s2(2.6), &ink);
    pm
}

// ---------------------------------------------------------------------------
// 5. TORSION COLUMNS — stacked squares rotating gradually (twisted towers)
// ---------------------------------------------------------------------------

fn twist(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cols = rng.int(2, 4) as i64;
    let a = rng.uniform_f32(105.0, 135.0);
    let m = 30usize;
    let twist_max = rng.uniform_f32(0.55, 1.15);
    let dir = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let (y_top, y_bot) = (58.0, 542.0);
    let step = ((y_bot - y_top) - a) / (m as f32 - 1.0);
    let breath = rng.uniform_f32(1.5, 3.2);
    let axis = solid_a(pal.muted, 0.35);
    let acc = solid(pal.accent);
    let acc_col = rng.below(cols as usize) as i64;
    let acc_k = m / 2;
    for c in 0..cols {
        let cx = if cols == 2 {
            210.0 + c as f32 * 180.0
        } else {
            150.0 + c as f32 * 150.0
        };
        let col_dir = dir * if c % 2 == 0 { 1.0 } else { -1.0 };
        let base = rng.uniform_f32(-0.25, 0.25);
        // dashed vertical axis
        let mut yy = y_top;
        let mut on = true;
        while yy < y_bot {
            if on {
                line(
                    &mut pm,
                    s2(cx),
                    s2(yy),
                    s2(cx),
                    s2((yy + 8.0).min(y_bot)),
                    s2(0.9),
                    &axis,
                );
            }
            yy += 13.0;
            on = !on;
        }
        for k in 0..m {
            let t = k as f32 / (m as f32 - 1.0);
            let cy = y_top + a * 0.5 + step * k as f32;
            let th = col_dir * twist_max * (std::f32::consts::PI * t).sin() + base;
            let half = a * 0.5 * (1.0 + 0.055 * (std::f32::consts::TAU * t * breath).sin());
            let rot = |px: f32, py: f32| -> (f32, f32) {
                (
                    cx + px * th.cos() - py * th.sin(),
                    cy + px * th.sin() + py * th.cos(),
                )
            };
            let p0 = rot(-half, -half);
            let p1 = rot(half, -half);
            let p2 = rot(half, half);
            let p3 = rot(-half, half);
            let path = vec![
                (s2(p0.0), s2(p0.1)),
                (s2(p1.0), s2(p1.1)),
                (s2(p2.0), s2(p2.1)),
                (s2(p3.0), s2(p3.1)),
                (s2(p0.0), s2(p0.1)),
            ];
            if c == acc_col && k == acc_k {
                polyline(&mut pm, &path, s2(2.8), &acc);
                hatch_quad(&mut pm, p0, p1, p2, p3, 6.5, 1.15, &solid_a(pal.accent, 0.75));
            } else {
                let tone = lerp(pal.ink, pal.muted, (t * 0.5) as f64);
                polyline(&mut pm, &path, s2(1.7), &solid(tone));
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. ENIGMA RAYS — dense radial ray field, vinyl rings, fixation core
// ---------------------------------------------------------------------------

fn enigma(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = rng.uniform_f32(280.0, 320.0);
    let cy = rng.uniform_f32(270.0, 330.0);
    let r_in = rng.uniform_f32(40.0, 52.0);
    let r_out = rng.uniform_f32(240.0, 272.0);
    let nr = rng.int(150, 200) as usize;
    let ink = solid(pal.ink);
    for i in 0..nr {
        let a = i as f32 * std::f32::consts::TAU / nr as f32;
        let len = r_out + rng.uniform_f32(-10.0, 6.0);
        let w = if i % 7 == 0 { 1.5 } else { 0.85 };
        line(
            &mut pm,
            s2(cx + a.cos() * r_in),
            s2(cy + a.sin() * r_in),
            s2(cx + a.cos() * len),
            s2(cy + a.sin() * len),
            s2(w),
            &ink,
        );
    }
    // rings, denser outward (band density falloff)
    let nk = rng.int(9, 13) as usize;
    let acc_idx = nk.saturating_sub(3);
    let acc = solid(pal.accent);
    for i in 0..nk {
        let t = (i as f32 / nk as f32).powf(0.75);
        let r = r_in + 8.0 + t * (r_out - r_in - 12.0);
        if i == acc_idx {
            stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(3.0), &acc);
        } else {
            stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(1.4), &ink);
        }
    }
    // fixation core
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(12.0), s2(1.0), &ink);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(3.4), &acc);
    pm
}

// ---------------------------------------------------------------------------
// 7. LEVITATION CUBES — floating wireframe cubes, impossible ground shadows
// ---------------------------------------------------------------------------

fn levitation(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let n = rng.int(6, 9) as usize; // 6..8
    let ground = rng.uniform_f32(505.0, 540.0);
    let p0 = (rng.uniform_f32(120.0, 175.0), rng.uniform_f32(430.0, 470.0));
    let p1 = (rng.uniform_f32(420.0, 465.0), rng.uniform_f32(140.0, 185.0));
    let shadow = solid_a(pal.muted, 0.5);
    let soft = solid_a(pal.muted, 0.8);
    let acc = solid(pal.accent);
    let hi = n.saturating_sub(1); // highest cube gets the accent roof
    let mut cubes: Vec<(f32, f32, f32)> = Vec::new();
    for k in 0..n {
        let t = k as f32 / (n as f32 - 1.0);
        let x = p0.0 + (p1.0 - p0.0) * t + rng.uniform_f32(-26.0, 26.0);
        let y = p0.1 + (p1.1 - p0.1) * t + rng.uniform_f32(-14.0, 14.0);
        let s = rng.uniform_f32(46.0, 66.0);
        cubes.push((x, y, s));
    }
    // ground first
    let gpts: Vec<(f32, f32)> = (0..=16)
        .map(|i| {
            (
                s2(56.0 + 488.0 * i as f32 / 16.0),
                s2(ground + (rng.f64().sin() * 2.5) as f32),
            )
        })
        .collect();
    polyline(&mut pm, &gpts, s2(2.2), &ink);
    for i in 0..16 {
        let x = 64.0 + 480.0 * i as f32 / 15.0;
        line(
            &mut pm,
            s2(x),
            s2(ground + 3.0),
            s2(x - 7.0),
            s2(ground + 11.0),
            s2(1.0),
            &soft,
        );
    }
    for (k, &(x, y, s)) in cubes.iter().enumerate() {
        // impossible shadow: offset unrelated to the cube's height
        let sw = s * rng.uniform_f32(0.9, 1.25);
        let dx = rng.uniform_f32(-72.0, 72.0);
        fill_rounded_rect(
            &mut pm,
            s2(x + dx - sw * 0.5),
            s2(ground - s * 0.065),
            s2(sw),
            s2(s * 0.13),
            s2(s * 0.065),
            &shadow,
        );
        // oblique wireframe cube
        let (fx, fy) = (x - s * 0.5, y - s * 0.5);
        let (bx, by) = (fx + s * 0.44, fy - s * 0.38);
        stroke_rect(&mut pm, s2(fx), s2(fy), s2(s), s2(s), s2(1.7), &ink);
        stroke_rect(&mut pm, s2(bx), s2(by), s2(s), s2(s), s2(1.7), &ink);
        for (ox, oy) in [(0.0, 0.0), (s, 0.0), (s, s), (0.0, s)] {
            line(
                &mut pm,
                s2(fx + ox),
                s2(fy + oy),
                s2(bx + ox),
                s2(by + oy),
                s2(1.7),
                &ink,
            );
        }
        // hatch the roof (the accent moment on the highest cube)
        let q0 = (fx, fy);
        let q1 = (fx + s, fy);
        let q2 = (bx + s, by);
        let q3 = (bx, by);
        if k == hi {
            hatch_quad(&mut pm, q0, q1, q2, q3, 4.5, 1.5, &acc);
        } else {
            hatch_quad(&mut pm, q0, q1, q2, q3, 6.0, 0.9, &soft);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 8. NECKER GRID — a lattice of ambiguous wireframe cubes
// ---------------------------------------------------------------------------

fn necker(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let g = rng.int(3, 5) as i64; // 3..4
    let span = 460.0;
    let x0 = (ART - span) * 0.5;
    let cell = span / g as f32;
    let s = cell * 0.42;
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.85);
    let acc = solid(pal.accent);
    let phase = rng.below(3);
    let (ai, aj) = (rng.below(g as usize), rng.below(g as usize));
    for j in 0..g {
        for i in 0..g {
            let (cx, cy) = (
                x0 + (i as f32 + 0.5) * cell,
                x0 + (j as f32 + 0.5) * cell,
            );
            let mut v = [(0f32, 0f32); 6];
            for k in 0..6 {
                let a = std::f32::consts::FRAC_PI_2 - k as f32 * std::f32::consts::FRAC_PI_3;
                v[k] = (cx + a.cos() * s, cy - a.sin() * s);
            }
            // hexagon outline
            let path: Vec<(f32, f32)> = v
                .iter()
                .chain(std::iter::once(&v[0]))
                .map(|&(x, y)| (s2(x), s2(y)))
                .collect();
            polyline(&mut pm, &path, s2(1.7), &ink);
            // inner Y
            for k in [0usize, 2, 4] {
                line(&mut pm, s2(cx), s2(cy), s2(v[k].0), s2(v[k].1), s2(1.7), &ink);
            }
            // hatch one of the three faces per cube — the flip rhythm
            let f = ((i * 7 + j * 3 + phase as i64) % 3) as usize;
            let c = (cx, cy);
            let quads: [((f32, f32), (f32, f32), (f32, f32), (f32, f32)); 3] = [
                (c, v[0], v[1], v[2]), // right roof
                (c, v[0], v[5], v[4]), // left roof
                (c, v[2], v[3], v[4]), // floor
            ];
            let (h0, h1, h2, h3) = quads[f];
            if i as usize == ai && j as usize == aj {
                hatch_quad(&mut pm, h0, h1, h2, h3, 5.0, 1.3, &acc);
                fill_circle(&mut pm, s2(cx), s2(cy), s2(2.2), &acc);
            } else {
                hatch_quad(&mut pm, h0, h1, h2, h3, 5.5, 0.9, &soft);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 9. FRASER SPIRAL — tilted concentric tick rings that read as one spiral
// ---------------------------------------------------------------------------

fn fraser(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let (cx, cy) = (ART * 0.5, ART * 0.5);
    let r_in = rng.uniform_f32(64.0, 84.0);
    let r_out = rng.uniform_f32(248.0, 268.0);
    let nk = rng.int(11, 14) as usize; // 11..13
    let tilt = rng.uniform_f32(0.30, 0.44) * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let gap = (r_out - r_in) / nk as f32;
    // faint alternating band washes behind the rings
    let wash = solid_a(pal.ink, 0.07);
    for i in 0..nk {
        if i % 2 == 0 {
            let r = r_in + gap * (i as f32 + 0.5);
            stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(gap * 0.9), &wash);
        }
    }
    let ink = solid(pal.ink);
    let tick_len = gap * 0.98;
    let w = rng.uniform_f32(2.6, 3.2);
    for i in 0..nk {
        let r = r_in + gap * (i as f32 + 0.5);
        let half = (tick_len * 0.5 / r).max(0.004);
        let step = half * 2.0 * 1.30;
        let mut a = 0.0f32;
        let mut guard = 0usize;
        while a < std::f32::consts::TAU && guard < 400 {
            let x0 = cx + (a + tilt).cos() * r;
            let y0 = cy + (a + tilt).sin() * r;
            let x1 = cx + (a + half * 2.0 + tilt).cos() * r;
            let y1 = cy + (a + half * 2.0 + tilt).sin() * r;
            line(&mut pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), &ink);
            a += step;
            guard += 1;
        }
    }
    // core
    fill_circle(&mut pm, s2(cx), s2(cy), s2(14.0), &solid(pal.accent));
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(30.0), s2(1.0), &ink);
    pm
}

// ---------------------------------------------------------------------------
// 10. CAFÉ WALL — offset tile rows with mortar, one drunk tile
// ---------------------------------------------------------------------------

fn cafe_wall(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let tw = rng.uniform_f32(40.0, 54.0);
    let th = tw * rng.uniform_f32(0.58, 0.70);
    let mortar = rng.uniform_f32(5.0, 8.0);
    let rows = (((556.0 - 44.0) / (th + mortar)).floor() as i64).clamp(9, 14);
    let shift = *rng.choose(&[0.5f32, 0.5, 0.5, 0.34, 0.67]);
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let acc_row = rng.below(rows as usize) as i64;
    let acc_col = 2 + rng.below(6) as i64;
    let mut acc_done = false;
    for j in 0..rows {
        let y = 44.0 + j as f32 * (th + mortar);
        let off = (j as f32 * shift * tw) % tw;
        let mut idx = 0i64;
        let mut x = 44.0 - off;
        while x < 556.0 {
            if x + tw > 44.0 {
                let paint = if !acc_done && j == acc_row && idx == acc_col {
                    acc_done = true;
                    &acc
                } else {
                    &ink
                };
                fill_rect(&mut pm, s2(x), s2(y), s2(tw), s2(th), paint);
            }
            x += tw + mortar;
            idx += 1;
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 11. MUNKER BARS — identical gray bars across context stripes
// ---------------------------------------------------------------------------

fn munker(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let sw = rng.uniform_f32(24.0, 34.0);
    let period = sw * 2.0;
    let ink = solid(pal.ink);
    let mut x = 42.0 - rng.below(period as usize) as f32;
    while x < 558.0 {
        if x + sw > 42.0 {
            fill_rect(&mut pm, s2(x), s2(42.0), s2(sw), s2(516.0), &ink);
        }
        x += period;
    }
    let nb = rng.int(5, 8) as usize; // 5..7
    let bh = rng.uniform_f32(15.0, 21.0);
    let acc_idx = rng.below(nb);
    let sp = (516.0 - nb as f32 * bh) / (nb as f32 + 1.0);
    let bar = solid(pal.muted);
    let acc = solid(pal.accent);
    for k in 0..nb {
        let y = 42.0 + sp * (k as f32 + 1.0) + bh * k as f32;
        fill_rect(&mut pm, s2(42.0), s2(y), s2(516.0), s2(bh), &bar);
        stroke_rect(&mut pm, s2(42.0), s2(y), s2(516.0), s2(bh), s2(0.8), &ink);
        // margin tick per bar (plotter feel)
        line(
            &mut pm,
            s2(34.0),
            s2(y + bh * 0.5),
            s2(41.0),
            s2(y + bh * 0.5),
            s2(1.0),
            &ink,
        );
        if k == acc_idx {
            // the single accent moment: a live stripe inside one identical bar
            fill_rect(&mut pm, s2(42.0), s2(y + bh * 0.5 - 1.7), s2(516.0), s2(3.4), &acc);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 12. SCINTILLATING GRID — ink line grid with paper discs at crossings
// ---------------------------------------------------------------------------

fn scintillating(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let pitch = rng.uniform_f32(62.0, 80.0);
    let lw = rng.uniform_f32(9.0, 13.0);
    let n = ((516.0 / pitch).floor() as i64).clamp(6, 8);
    let start = 42.0 + (516.0 - (n as f32 - 1.0) * pitch) * 0.5;
    let ink = solid(pal.ink);
    for i in 0..n {
        let p = start + i as f32 * pitch;
        fill_rect(&mut pm, s2(p - lw * 0.5), s2(42.0), s2(lw), s2(516.0), &ink);
        fill_rect(&mut pm, s2(42.0), s2(p - lw * 0.5), s2(516.0), s2(lw), &ink);
    }
    let paper = solid(pal.paper);
    let dr = lw * rng.uniform_f32(0.62, 0.8);
    for i in 0..n {
        for j in 0..n {
            fill_circle(
                &mut pm,
                s2(start + i as f32 * pitch),
                s2(start + j as f32 * pitch),
                s2(dr),
                &paper,
            );
        }
    }
    // one fixed disc in accent, ringed
    let (ai, aj) = (rng.below(n as usize), rng.below(n as usize));
    let (x, y) = (
        s2(start + ai as f32 * pitch),
        s2(start + aj as f32 * pitch),
    );
    let acc = solid(pal.accent);
    fill_circle(&mut pm, x, y, s2(dr), &acc);
    stroke_circle(&mut pm, x, y, s2(dr + 6.0), s2(1.3), &acc);
    pm
}

// ---------------------------------------------------------------------------
// 13. RHYTHM CURVES — parallel wavy lines modulating (Riley style)
// ---------------------------------------------------------------------------

fn riley_curves(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rows = rng.int(34, 46) as usize;
    let lam = rng.uniform_f32(150.0, 260.0);
    let amp = rng.uniform_f32(9.0, 16.0);
    let drift = rng.uniform_f32(0.10, 0.30);
    let waist = rng.uniform_f32(0.25, 0.75);
    let ph = rng.uniform_f32(0.0, std::f32::consts::TAU);
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let acc_row = rng.below(rows);
    for j in 0..rows {
        let t = j as f32 / (rows as f32 - 1.0);
        let y0 = 42.0 + 516.0 * t.powf(1.12);
        let env_row = (-sq((t - waist) / 0.42)).exp();
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(92);
        for k in 0..=88 {
            let x = 36.0 + 528.0 * (k as f32) / 88.0;
            let xe = (x - 36.0) / 528.0;
            let env_x = (std::f32::consts::PI * xe).sin().max(0.0).powf(0.6);
            let yy = y0
                + amp * env_row * env_x
                    * (std::f32::consts::TAU * x / lam + drift * j as f32 + ph).sin();
            pts.push((s2(x), s2(yy)));
        }
        if j == acc_row {
            polyline(&mut pm, &pts, s2(2.4), &acc);
        } else {
            let wl = 1.05 + 0.30 * t;
            polyline(&mut pm, &pts, s2(wl), &ink);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 14. ZÖLLNER LINES — long parallels crossed by alternating skewed ticks
// ---------------------------------------------------------------------------

fn zollner(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let alpha = rng.uniform_f32(-0.9, 0.9);
    let (dx, dy) = (alpha.cos(), alpha.sin());
    let (px, py) = (-dy, dx);
    let n = rng.int(13, 18) as usize; // 13..17
    let beta = rng.uniform_f32(0.5, 0.8);
    let tick_len = rng.uniform_f32(11.0, 16.0);
    let tick_step = rng.uniform_f32(22.0, 30.0);
    let l = 440.0f32;
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let acc_line = rng.below(n);
    for i in 0..n {
        let off = (i as f32 - (n as f32 - 1.0) / 2.0) * (470.0 / n as f32);
        let (c0, c1) = (ART * 0.5 + px * off, ART * 0.5 + py * off);
        let paint = if i == acc_line { &acc } else { &ink };
        line(
            &mut pm,
            s2(c0 - dx * l),
            s2(c1 - dy * l),
            s2(c0 + dx * l),
            s2(c1 + dy * l),
            s2(1.6),
            paint,
        );
        let mut t = -l + rng.uniform_f32(0.0, tick_step);
        let mut k = 0usize;
        while t < l {
            let (mx, my) = (c0 + dx * t, c1 + dy * t);
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let ta = alpha + std::f32::consts::FRAC_PI_2 + side * beta;
            let (tx, ty) = (ta.cos(), ta.sin());
            line(
                &mut pm,
                s2(mx - tx * tick_len * 0.5),
                s2(my - ty * tick_len * 0.5),
                s2(mx + tx * tick_len * 0.5),
                s2(my + ty * tick_len * 0.5),
                s2(1.0),
                paint,
            );
            t += tick_step;
            k += 1;
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 15. PONZO GRADIENT — converging rails framing equal bars
// ---------------------------------------------------------------------------

fn ponzo(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let vpx = rng.uniform_f32(255.0, 345.0);
    let up = rng.bernoulli(0.75);
    let vpy = if up {
        -rng.uniform_f32(60.0, 150.0)
    } else {
        ART + rng.uniform_f32(60.0, 150.0)
    };
    let (r0x, r1x) = (rng.uniform_f32(80.0, 130.0), rng.uniform_f32(470.0, 520.0));
    let base_y = if up { 545.0 } else { 55.0 };
    // keep the bar corridor inside the plate margins
    let t_hi = if up {
        ((base_y - 50.0) / (base_y - vpy)).clamp(0.55, 0.88)
    } else {
        ((545.0 - base_y) / (vpy - base_y)).clamp(0.55, 0.88)
    };
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.55);
    // sleepers
    for k in 0..24 {
        let t = 0.04 + 0.90 * (k as f32 / 23.0).powf(1.3);
        let xl = r0x + (vpx - r0x) * t;
        let xr = r1x + (vpx - r1x) * t;
        let y = base_y + (vpy - base_y) * t;
        line(&mut pm, s2(xl), s2(y), s2(xr), s2(y), s2(1.1), &soft);
    }
    // rails, drawn past the vanishing point
    for rx in [r0x, r1x] {
        line(
            &mut pm,
            s2(rx),
            s2(base_y),
            s2(rx + (vpx - rx) * 1.32),
            s2(base_y + (vpy - base_y) * 1.32),
            s2(2.4),
            &ink,
        );
    }
    // equal bars up the corridor (equal size, shrinking spacing)
    let nb = rng.int(7, 10) as usize; // 7..9
    let acc = solid(pal.accent);
    for k in 0..nb {
        let t = 0.10 + (t_hi - 0.10) * (k as f32 / (nb as f32 - 1.0)).powf(1.35);
        let xl = r0x + (vpx - r0x) * t;
        let xr = r1x + (vpx - r1x) * t;
        let y = base_y + (vpy - base_y) * t;
        let w = (xr - xl).max(8.0);
        let bh = 21.0 - 11.0 * t;
        let inset = w * 0.09;
        if k == nb - 1 {
            fill_rect(
                &mut pm,
                s2(xl + inset),
                s2(y - bh * 0.5),
                s2(w - inset * 2.0),
                s2(bh),
                &acc,
            );
        } else {
            fill_rect(
                &mut pm,
                s2(xl + inset),
                s2(y - bh * 0.5),
                s2(w - inset * 2.0),
                s2(bh),
                &ink,
            );
        }
    }
    // horizon + vanishing mark at the plate edge
    let hy = if up { 118.0 } else { ART - 118.0 };
    line(&mut pm, s2(70.0), s2(hy), s2(530.0), s2(hy), s2(1.0), &soft);
    let my = if up { 40.0 } else { ART - 40.0 };
    fill_circle(&mut pm, s2(vpx), s2(my), s2(2.6), &acc);
    stroke_circle(&mut pm, s2(vpx), s2(my), s2(7.5), s2(1.0), &ink);
    pm
}

// ---------------------------------------------------------------------------
// 16. KANIZSA TRIANGLE — pac-man discs implying a figure that isn't drawn
// ---------------------------------------------------------------------------

fn kanizsa(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let rot = rng.uniform_f32(0.0, std::f32::consts::TAU);
    let rt = rng.uniform_f32(180.0, 196.0); // disc centres sit on the illusory vertices
    let disc_r = rng.uniform_f32(70.0, 86.0);
    let mouth = rng.uniform_f32(0.50, 0.60);
    let echo = solid_a(pal.muted, 0.35);
    let (ccx, ccy) = (ART * 0.5, ART * 0.5);
    let mut verts = [(0f32, 0f32); 3];
    for k in 0..3 {
        let a = rot + k as f32 * std::f32::consts::TAU / 3.0;
        verts[k] = (ccx + a.cos() * rt, ccy + a.sin() * rt);
    }
    for k in 0..3 {
        let (dx, dy) = verts[k];
        let ma = (ccy - dy).atan2(ccx - dx);
        pac_disc(&mut pm, dx, dy, disc_r, ma, mouth, &ink);
        stroke_circle(&mut pm, s2(dx), s2(dy), s2(disc_r + 14.0), s2(0.9), &echo);
    }
    // fixation: the triangle interior is empty paper; mark its centre
    stroke_circle(&mut pm, s2(ccx), s2(ccy), s2(9.0), s2(1.0), &ink);
    fill_circle(&mut pm, s2(ccx), s2(ccy), s2(2.4), &acc);
    pm
}

// ---------------------------------------------------------------------------
// 17. LILAC GRID — dot field with a fade ring sweep and fixation cross
// ---------------------------------------------------------------------------

fn lilac_chaser(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let g = rng.int(8, 10) as i64; // 8..9
    let x0 = 72.0;
    let span = 456.0;
    let pitch = span / (g as f32 - 1.0);
    let dot_r = pitch * rng.uniform_f32(0.20, 0.26);
    let ring_r = rng.uniform_f32(0.42, 0.60) * span;
    let cx = x0 + span * rng.uniform_f32(0.44, 0.56);
    let cy = x0 + span * rng.uniform_f32(0.44, 0.56);
    for j in 0..g {
        for i in 0..g {
            let x = x0 + pitch * i as f32;
            let y = x0 + pitch * j as f32;
            let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            let fade = (-sq((d - ring_r) / (pitch * 0.85))).exp();
            if fade > 0.72 {
                continue; // dots go missing on the fade ring
            }
            let alpha = 0.34 + 0.66 * (1.0 - fade);
            fill_circle(&mut pm, s2(x), s2(y), s2(dot_r), &solid_a(pal.muted, alpha));
        }
    }
    // the phantom chaser: one accent dot inside the ring
    let ca = rng.uniform_f32(0.0, std::f32::consts::TAU);
    let chaser_r = ring_r * rng.uniform_f32(0.45, 0.62);
    let acc = solid(pal.accent);
    fill_circle(
        &mut pm,
        s2(cx + ca.cos() * chaser_r),
        s2(cy + ca.sin() * chaser_r),
        s2(dot_r * 0.85),
        &acc,
    );
    // the sweep arc just outside the ring
    let arc_a0 = rng.uniform_f32(0.0, std::f32::consts::TAU);
    let pts: Vec<(f32, f32)> = (0..=26)
        .map(|k| {
            let a = arc_a0 + (k as f32 / 26.0) * 1.25;
            (
                s2(cx + a.cos() * (ring_r + 16.0)),
                s2(cy + a.sin() * (ring_r + 16.0)),
            )
        })
        .collect();
    polyline(&mut pm, &pts, s2(2.6), &acc);
    // fixation cross
    let ink = solid(pal.ink);
    line(&mut pm, s2(cx - 16.0), s2(cy), s2(cx + 16.0), s2(cy), s2(2.6), &ink);
    line(&mut pm, s2(cx), s2(cy - 16.0), s2(cx), s2(cy + 16.0), s2(2.6), &ink);
    pm
}

// ---------------------------------------------------------------------------
// 18. ORBISON BOX — a square that looks warped inside a radiating frame
// ---------------------------------------------------------------------------

fn orbison(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // ray origin: well off the plate, seeded side
    let origin = match rng.below(4) {
        0 => (rng.uniform_f32(260.0, 340.0), -rng.uniform_f32(80.0, 200.0)),
        1 => (
            rng.uniform_f32(260.0, 340.0),
            ART + rng.uniform_f32(80.0, 200.0),
        ),
        2 => (-rng.uniform_f32(80.0, 200.0), rng.uniform_f32(260.0, 340.0)),
        _ => (
            ART + rng.uniform_f32(80.0, 200.0),
            rng.uniform_f32(260.0, 340.0),
        ),
    };
    let n = rng.int(38, 56) as i64; // 38..55
    let ink = solid(pal.ink);
    let soft = solid_a(pal.ink, 0.55);
    // find the arc of directions that actually cross the plate box, sampled
    // around the full circle (wrap-safe), then fan the rays over that arc
    let hits = |a: f32| -> bool {
        let (dx, dy) = (a.cos(), a.sin());
        let (mut t0, mut t1) = (0.0f32, 1e9f32);
        if dx.abs() > 1e-9 {
            let ta = (24.0 - origin.0) / dx;
            let tb = (576.0 - origin.0) / dx;
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
        if dy.abs() > 1e-9 {
            let ta = (24.0 - origin.1) / dy;
            let tb = (576.0 - origin.1) / dy;
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
        t1 > t0 + 8.0
    };
    let mut valid: Vec<f32> = Vec::new();
    for k in 0..1440usize {
        let a = -std::f32::consts::PI + std::f32::consts::TAU * (k as f32) / 1440.0;
        if hits(a) {
            valid.push(a);
        }
    }
    let (mut na0, mut na1) = (0.0f32, std::f32::consts::FRAC_PI_2);
    if valid.len() >= 8 {
        // largest circular gap -> the fan is the complementary arc
        let mut best_gap = -1.0f32;
        let mut best_start = valid[0];
        for i in 0..valid.len() {
            let next = if i + 1 < valid.len() {
                valid[i + 1]
            } else {
                valid[0] + std::f32::consts::TAU
            };
            let gap = next - valid[i];
            if gap > best_gap {
                best_gap = gap;
                best_start = next;
            }
        }
        na0 = best_start;
        na1 = best_start + (std::f32::consts::TAU - best_gap);
    }
    for i in 0..n {
        let a = na0 + (na1 - na0) * (i as f32) / (n as f32 - 1.0) + rng.uniform_f32(-0.004, 0.004);
        let (dx, dy) = (a.cos(), a.sin());
        // clip the ray to the plate box [24, 576]
        let (mut t0, mut t1) = (0.0f32, 1e9f32);
        if dx.abs() > 1e-9 {
            let ta = (24.0 - origin.0) / dx;
            let tb = (576.0 - origin.0) / dx;
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
        if dy.abs() > 1e-9 {
            let ta = (24.0 - origin.1) / dy;
            let tb = (576.0 - origin.1) / dy;
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
        if t1 <= t0 {
            continue;
        }
        let paint = if i % 2 == 0 { &ink } else { &soft };
        line(
            &mut pm,
            s2(origin.0 + dx * (t0 + 4.0)),
            s2(origin.1 + dy * (t0 + 4.0)),
            s2(origin.0 + dx * (t1 - 4.0)),
            s2(origin.1 + dy * (t1 - 4.0)),
            s2(1.45),
            paint,
        );
    }
    // the figure: a plain square (it warps in the eye) + inset diamond
    let sc = (rng.uniform_f32(210.0, 390.0), rng.uniform_f32(210.0, 390.0));
    let ss = rng.uniform_f32(120.0, 168.0);
    stroke_rect(
        &mut pm,
        s2(sc.0 - ss * 0.5),
        s2(sc.1 - ss * 0.5),
        s2(ss),
        s2(ss),
        s2(2.6),
        &ink,
    );
    let inset = ss * 0.36;
    let diamond = [
        (sc.0, sc.1 - inset),
        (sc.0 + inset, sc.1),
        (sc.0, sc.1 + inset),
        (sc.0 - inset, sc.1),
    ];
    let dpath: Vec<(f32, f32)> = diamond
        .iter()
        .chain(std::iter::once(&diamond[0]))
        .map(|&(x, y)| (s2(x), s2(y)))
        .collect();
    polyline(&mut pm, &dpath, s2(1.6), &solid(pal.accent));
    // corner ticks tying figure to frame
    let ticks = solid_a(pal.muted, 0.8);
    for &(tx, ty) in &diamond {
        line(
            &mut pm,
            s2(tx),
            s2(ty),
            s2(tx + (tx - sc.0).signum() * 26.0),
            s2(ty + (ty - sc.1).signum() * 26.0),
            s2(1.0),
            &ticks,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 19. TROXLER FRINGE — low-contrast murk blooming at the periphery
// ---------------------------------------------------------------------------

fn troxic(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let (cx, cy) = (ART * 0.5, ART * 0.5);
    // soft murk: fbm contours
    let size = 140usize;
    let field = fbm(rng, size, 4, 5);
    let blurred = box_blur3(&field, size, size);
    let levels = contour_levels(&blurred, &[0.42, 0.55, 0.68]);
    let murk = solid_a(pal.muted, 0.5);
    let faint = solid_a(pal.muted, 0.32);
    let k = 528.0 / size as f32;
    for (li, &lvl) in levels.iter().enumerate() {
        let segs = contour_segments(&blurred, size, size, lvl);
        let paint = if li == 1 { &murk } else { &faint };
        for (x0, y0, x1, y1) in segs {
            line(
                &mut pm,
                s2(36.0 + x0 * k),
                s2(36.0 + y0 * k),
                s2(36.0 + x1 * k),
                s2(36.0 + y1 * k),
                s2(1.05),
                paint,
            );
        }
    }
    // peripheral bloom: tone dots heavier toward the rim
    let nd = rng.int(650, 950) as usize;
    for _ in 0..nd {
        let x = rng.uniform_f32(44.0, 556.0);
        let y = rng.uniform_f32(44.0, 556.0);
        let r = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt().max(1.0);
        if r < 120.0 && rng.bernoulli(0.75) {
            continue; // the murk parts around the fixation point
        }
        let t = ((r - 120.0) / 230.0).clamp(0.0, 1.0);
        let rad = 2.6 + 4.6 * t * (rng.f64() as f32);
        let tone = lerp(pal.muted, pal.paper, (0.48 - 0.30 * t) as f64);
        fill_circle(&mut pm, s2(x), s2(y), s2(rad), &solid(tone));
    }
    // crisp fixation cross
    let ink = solid(pal.ink);
    line(&mut pm, s2(cx - 34.0), s2(cy), s2(cx + 34.0), s2(cy), s2(3.4), &ink);
    line(&mut pm, s2(cx), s2(cy - 34.0), s2(cx), s2(cy + 34.0), s2(3.4), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(24.0), s2(1.1), &ink);
    // calibration ticks ringing the periphery
    for i in 0..24 {
        let a = i as f32 * std::f32::consts::TAU / 24.0;
        line(
            &mut pm,
            s2(cx + a.cos() * 252.0),
            s2(cy + a.sin() * 252.0),
            s2(cx + a.cos() * 266.0),
            s2(cy + a.sin() * 266.0),
            s2(1.0),
            &ink,
        );
    }
    fill_circle(&mut pm, s2(cx), s2(cy), s2(3.2), &solid(pal.accent));
    pm
}

// ---------------------------------------------------------------------------
// 20. BULLSEYE BANDS — nested translucent bands ramping contrast inward
// ---------------------------------------------------------------------------

fn bullseye(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let k = rng.int(9, 13) as usize; // 9..12
    let r_out = rng.uniform_f32(222.0, 240.0);
    let gamma = rng.uniform_f32(1.0, 1.7);
    let (cx, cy) = (ART * 0.5, ART * 0.5);
    let rim = solid(pal.ink);
    for i in 0..k {
        let t = 1.0 - i as f32 / k as f32;
        let r = r_out * t.powf(1.0 / gamma);
        let a = 0.13 + 0.87 * (i as f32 / (k as f32 - 1.0)).max(0.0).powf(1.25);
        fill_circle(&mut pm, s2(cx), s2(cy), s2(r.max(3.0)), &solid_a(pal.ink, a));
        // a crisp rim rule between bands keeps the ramp reading as rings
        stroke_circle(&mut pm, s2(cx), s2(cy), s2(r.max(3.0)), s2(1.1), &rim);
    }
    // hot core
    let core_r = r_out * (1.0 / k as f32).powf(1.0 / gamma) * rng.uniform_f32(0.55, 0.75);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(core_r.max(4.0)), &solid(pal.accent));
    // echo hairlines + cardinal ticks
    let echo = solid_a(pal.ink, 0.35);
    for e in 1..=3 {
        stroke_circle(
            &mut pm,
            s2(cx),
            s2(cy),
            s2(r_out + 16.0 * e as f32),
            s2(0.9),
            &echo,
        );
    }
    let ink = solid(pal.ink);
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_2;
        line(
            &mut pm,
            s2(cx + a.cos() * (r_out + 44.0)),
            s2(cy + a.sin() * (r_out + 44.0)),
            s2(cx + a.cos() * (r_out + 58.0)),
            s2(cy + a.sin() * (r_out + 58.0)),
            s2(1.3),
            &ink,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 21. WATERFALL FIGURE — square-toothed gear with zigzag aqueduct chutes
// ---------------------------------------------------------------------------

fn waterfall(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.65);
    let acc = solid(pal.accent);
    let gx = rng.uniform_f32(285.0, 315.0);
    let gy = rng.uniform_f32(285.0, 315.0);
    let r = rng.uniform_f32(158.0, 185.0);
    let tooth = rng.uniform_f32(24.0, 34.0);
    let nt = 2 * rng.int(9, 13) as i64; // even tooth count 18..24
    let sector = std::f32::consts::TAU / nt as f32;
    // square-wave gear profile
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for i in 0..nt {
        let a0 = i as f32 * sector;
        for s in 0..=5 {
            let a = a0 + sector * 0.5 * (s as f32 / 5.0);
            pts.push((gx + a.cos() * (r + tooth), gy + a.sin() * (r + tooth)));
        }
        for s in 1..=5 {
            let a = a0 + sector * 0.5 + sector * 0.5 * (s as f32 / 5.0);
            pts.push((gx + a.cos() * r, gy + a.sin() * r));
        }
    }
    let path: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
    polyline(&mut pm, &path, s2(2.0), &ink);
    // inner channel wall + hub + spokes
    stroke_circle(&mut pm, s2(gx), s2(gy), s2(r - 16.0), s2(2.0), &ink);
    stroke_circle(&mut pm, s2(gx), s2(gy), s2(24.0), s2(1.8), &ink);
    let nsp = rng.int(6, 9);
    for i in 0..nsp {
        let a = i as f32 * std::f32::consts::TAU / nsp as f32 + 0.3;
        line(
            &mut pm,
            s2(gx + a.cos() * 24.0),
            s2(gy + a.sin() * 24.0),
            s2(gx + a.cos() * (r - 16.0)),
            s2(gy + a.sin() * (r - 16.0)),
            s2(1.1),
            &soft,
        );
    }
    // hatch alternate teeth
    let mut i = 0i64;
    while i < nt {
        let a = (i as f32 + 0.25) * sector;
        for h in 0..3i32 {
            let aa = a + (h as f32 - 1.0) * sector * 0.16;
            line(
                &mut pm,
                s2(gx + aa.cos() * (r - 14.0)),
                s2(gy + aa.sin() * (r - 14.0)),
                s2(gx + aa.cos() * (r + tooth - 2.0)),
                s2(gy + aa.sin() * (r + tooth - 2.0)),
                s2(0.9),
                &soft,
            );
        }
        i += 2;
    }
    // aqueduct chutes: staircase from the plate corners to the gear rim
    let enter_a = 2.35f32; // upper-left rim direction
    let enter = (
        gx + enter_a.cos() * (r + tooth),
        gy + enter_a.sin() * (r + tooth),
    );
    let exit_a = -0.79f32; // lower-right rim direction
    let exit = (
        gx + exit_a.cos() * (r + tooth),
        gy + exit_a.sin() * (r + tooth),
    );
    let chutes = [
        ((96.0, 72.0), enter, 7usize),
        (exit, (504.0, 540.0), 7usize),
    ];
    for (a, b, steps) in chutes {
        let s1 = staircase(a, b, steps);
        let wall: Vec<(f32, f32)> = s1.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(&mut pm, &wall, s2(2.0), &ink);
        let off: Vec<(f32, f32)> = s1
            .iter()
            .map(|&(x, y)| (s2(x + 7.0), s2(y + 7.0)))
            .collect();
        polyline(&mut pm, &off, s2(0.9), &soft);
        // falling water: accent dashes down each vertical run
        for w in s1.windows(2) {
            let (p, q) = (w[0], w[1]);
            if (q.1 - p.1).abs() > (q.0 - p.0).abs() {
                line(
                    &mut pm,
                    s2(p.0 + (q.0 - p.0) * 0.28),
                    s2(p.1 + (q.1 - p.1) * 0.28),
                    s2(p.0 + (q.0 - p.0) * 0.86),
                    s2(p.1 + (q.1 - p.1) * 0.86),
                    s2(2.0),
                    &acc,
                );
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 22. REVERSERIE — reverse-perspective boxes drawn flat
// ---------------------------------------------------------------------------

fn reverspectives(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.muted, 0.8);
    let acc = solid(pal.accent);
    let (gi, gj) = (rng.below(3), rng.below(2)); // the accent glyph
    let shelf = solid_a(pal.muted, 0.4);
    for j in 0..2usize {
        // shelf line under each row
        let y = 110.0 + 200.0 * (j as f32 + 0.5) + 78.0;
        line(&mut pm, s2(60.0), s2(y), s2(540.0), s2(y), s2(0.9), &shelf);
        for i in 0..3usize {
            let cxc = 66.0 + 168.0 * (i as f32 + 0.5);
            let cyc = 110.0 + 200.0 * (j as f32 + 0.5);
            let outer = rng.uniform_f32(118.0, 142.0);
            let inner = outer * rng.uniform_f32(0.50, 0.62);
            let (ox, oy) = (cxc - outer * 0.5, cyc - outer * 0.5);
            let (ix, iy) = (cxc - inner * 0.5, cyc - inner * 0.5);
            stroke_rect(&mut pm, s2(ox), s2(oy), s2(outer), s2(outer), s2(2.2), &ink);
            stroke_rect(&mut pm, s2(ix), s2(iy), s2(inner), s2(inner), s2(1.3), &ink);
            // corner struts: the back square is BIGGER — reverse perspective
            for (a, b) in [
                ((ox, oy), (ix, iy)),
                ((ox + outer, oy), (ix + inner, iy)),
                ((ox + outer, oy + outer), (ix + inner, iy + inner)),
                ((ox, oy + outer), (ix, iy + inner)),
            ] {
                line(&mut pm, s2(a.0), s2(a.1), s2(b.0), s2(b.1), s2(1.1), &soft);
            }
            // wings: outer edge -> inner edge quads
            let o_tl = (ox, oy);
            let o_tr = (ox + outer, oy);
            let o_br = (ox + outer, oy + outer);
            let o_bl = (ox, oy + outer);
            let i_tl = (ix, iy);
            let i_tr = (ix + inner, iy);
            let i_br = (ix + inner, iy + inner);
            let i_bl = (ix, iy + inner);
            let wings = [
                (o_tl, o_tr, i_tr, i_tl), // top
                (o_tr, o_br, i_br, i_tr), // right
                (o_br, o_bl, i_bl, i_br), // bottom
                (o_bl, o_tl, i_tl, i_bl), // left
            ];
            let h = rng.below(4);
            let heavy = (h + 2) % 4; // opposite wing, lighter
            let is_acc = i == gi && j == gj;
            for (w_idx, &(w0, w1, w2, w3)) in wings.iter().enumerate() {
                if w_idx == h {
                    if is_acc {
                        hatch_quad(&mut pm, w0, w1, w2, w3, 6.0, 1.3, &acc);
                    } else {
                        hatch_quad(&mut pm, w0, w1, w2, w3, 6.5, 1.0, &soft);
                    }
                } else if w_idx == heavy {
                    hatch_quad(&mut pm, w0, w1, w2, w3, 11.0, 0.9, &shelf);
                }
            }
            if is_acc {
                stroke_rect(&mut pm, s2(ix), s2(iy), s2(inner), s2(inner), s2(1.6), &acc);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 23. DALMATIAN FIELD — a figure of ink dots popping out of camouflage noise
// ---------------------------------------------------------------------------

fn dalmatian(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // skeleton: a diagonal spine from lower-left to upper-right
    let p0 = (rng.uniform_f32(100.0, 160.0), rng.uniform_f32(420.0, 480.0));
    let p1 = (rng.uniform_f32(400.0, 460.0), rng.uniform_f32(140.0, 200.0));
    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let dir = (dx / len, dy / len);
    let norm = (-dir.1, dir.0);
    let ns = 30usize;
    let wob = rng.uniform_f32(0.0, std::f32::consts::TAU);
    let wf = rng.uniform_f32(16.0, 30.0);
    let mut spine: Vec<(f32, f32)> = Vec::with_capacity(ns);
    for i in 0..ns {
        let t = i as f32 / (ns - 1) as f32;
        let wobble = (std::f32::consts::TAU * t * 2.2 + wob).sin() * wf;
        let base = (p0.0 + dx * t + norm.0 * wobble, p0.1 + dy * t + norm.1 * wobble);
        spine.push((
            base.0 + rng.uniform_f32(-6.0, 6.0),
            base.1 + rng.uniform_f32(-6.0, 6.0),
        ));
    }
    // camouflage noise first; a third of it clusters near the figure
    let nn = 460 + rng.int(0, 120) as usize;
    for _ in 0..nn {
        let (mut x, mut y) = (rng.uniform_f32(40.0, 560.0), rng.uniform_f32(40.0, 560.0));
        if rng.bernoulli(0.34) {
            let s = spine[rng.below(spine.len())];
            x = (s.0 + rng.uniform_f32(-52.0, 52.0) + rng.uniform_f32(-52.0, 52.0) * 0.5)
                .clamp(40.0, 560.0);
            y = (s.1 + rng.uniform_f32(-52.0, 52.0) + rng.uniform_f32(-52.0, 52.0) * 0.5)
                .clamp(40.0, 560.0);
        }
        let r = rng.uniform_f32(2.2, 5.2);
        let tone = lerp(pal.muted, pal.paper, rng.uniform(0.10, 0.45));
        fill_circle(&mut pm, s2(x), s2(y), s2(r), &solid(tone));
    }
    // the dog: ink spots along the spine
    let ink = solid(pal.ink);
    for &(sx, sy) in &spine {
        let r = rng.uniform_f32(6.0, 9.5);
        fill_circle(
            &mut pm,
            s2(sx + rng.uniform_f32(-4.0, 4.0)),
            s2(sy + rng.uniform_f32(-4.0, 4.0)),
            s2(r),
            &ink,
        );
    }
    // head + ears + nose (accent)
    let head = (spine[ns - 1].0 + dir.0 * 34.0, spine[ns - 1].1 + dir.1 * 34.0);
    fill_circle(&mut pm, s2(head.0), s2(head.1), s2(13.0), &ink);
    let nose = (
        head.0 + dir.0 * 17.0 + norm.0 * 5.0,
        head.1 + dir.1 * 17.0 + norm.1 * 5.0,
    );
    fill_circle(&mut pm, s2(nose.0), s2(nose.1), s2(6.2), &solid(pal.accent));
    for sg in [-1.0f32, 1.0] {
        let e = (
            head.0 - dir.0 * 8.0 + norm.0 * sg * 46.0,
            head.1 - dir.1 * 8.0 + norm.1 * sg * 46.0,
        );
        for _k in 0..3 {
            fill_circle(
                &mut pm,
                s2(e.0 + rng.uniform_f32(-9.0, 9.0)),
                s2(e.1 + rng.uniform_f32(-9.0, 9.0)),
                s2(rng.uniform_f32(6.5, 9.0)),
                &ink,
            );
        }
    }
    // legs reaching down from the spine
    for k in 0..4usize {
        let t = 0.20 + 0.60 * k as f32 / 3.0;
        let idx = ((t * (ns - 1) as f32).round() as usize).min(ns - 1);
        let base = spine[idx];
        let spread = if k % 2 == 0 { 1.0 } else { -1.0 };
        let ld = (
            dir.0 * 0.25 + norm.0 * spread * 0.55,
            dir.1 * 0.25 + norm.1 * spread * 0.55,
        );
        let ll = (ld.0 * ld.0 + ld.1 * ld.1).sqrt().max(0.05);
        for m in 0..4usize {
            let d = 14.0 + 16.0 * m as f32;
            fill_circle(
                &mut pm,
                s2(base.0 + ld.0 / ll * d),
                s2(base.1 + ld.1 / ll * d),
                s2(rng.uniform_f32(5.0, 7.0)),
                &ink,
            );
        }
    }
    // tail
    let tail = (p0.0 - dir.0 * 22.0, p0.1 - dir.1 * 22.0);
    for k in 0..3usize {
        fill_circle(
            &mut pm,
            s2(tail.0 - dir.0 * 12.0 * k as f32 + rng.uniform_f32(-4.0, 4.0)),
            s2(tail.1 - dir.1 * 12.0 * k as f32 + rng.uniform_f32(-4.0, 4.0)),
            s2(rng.uniform_f32(5.0, 8.0)),
            &ink,
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 24. MACH BANDS — tonal steps with the overshoot drawn in
// ---------------------------------------------------------------------------

fn mach_bands(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let vertical = rng.bernoulli(0.5);
    let nb = rng.int(10, 14) as usize; // 10..13
    let gamma = rng.uniform_f32(0.8, 1.6);
    let (x0, span) = (40.0, 520.0);
    let acc_b = rng.below(nb);
    for i in 0..nb {
        let t = i as f32 / (nb as f32 - 1.0);
        let tone = gradient3(pal.paper, pal.muted, pal.ink, (t as f64).powf(gamma as f64));
        let u0 = x0 + span * (i as f32) / nb as f32;
        let len = span / nb as f32 + 0.9; // slight overlap kills seams
        if vertical {
            fill_rect(&mut pm, s2(u0), s2(40.0), s2(len), s2(520.0), &solid(tone));
        } else {
            fill_rect(&mut pm, s2(40.0), s2(u0), s2(520.0), s2(len), &solid(tone));
        }
    }
    // edge enhancement: dark hairline on the light side, paper line on the
    // dark side — the Mach overshoot made literal
    let ink = solid(pal.ink);
    let paper = solid(pal.paper);
    let acc = solid(pal.accent);
    for i in 1..nb {
        let u = x0 + span * (i as f32) / nb as f32;
        let is_acc = i == acc_b;
        let dark_w = if is_acc { 2.2 } else { 0.9 };
        if vertical {
            line(&mut pm, s2(u - 1.5), s2(40.0), s2(u - 1.5), s2(560.0), s2(dark_w), if is_acc { &acc } else { &ink });
            line(&mut pm, s2(u + 1.5), s2(40.0), s2(u + 1.5), s2(560.0), s2(0.9), &paper);
        } else {
            line(&mut pm, s2(40.0), s2(u - 1.5), s2(560.0), s2(u - 1.5), s2(dark_w), if is_acc { &acc } else { &ink });
            line(&mut pm, s2(40.0), s2(u + 1.5), s2(560.0), s2(u + 1.5), s2(0.9), &paper);
        }
    }
    // tick ruler along the outer edge
    for i in 0..=nb {
        let u = x0 + span * (i as f32) / nb as f32;
        if vertical {
            line(&mut pm, s2(u), s2(564.0), s2(u), s2(576.0), s2(1.1), &ink);
        } else {
            line(&mut pm, s2(564.0), s2(u), s2(576.0), s2(u), s2(1.1), &ink);
        }
    }
    if vertical {
        line(&mut pm, s2(x0), s2(564.0), s2(x0 + span), s2(564.0), s2(1.2), &ink);
    } else {
        line(&mut pm, s2(564.0), s2(x0), s2(564.0), s2(x0 + span), s2(1.2), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 25. HERMANN GRID — block grid, faint ghosts at every crossing, one inked
// ---------------------------------------------------------------------------

fn hermann(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = rng.int(7, 10) as i64; // 7..9
    let pitch = 480.0 / n as f32;
    let street = rng.uniform_f32(10.0, 15.0);
    let bs = (pitch - street).max(8.0);
    let ink = solid(pal.ink);
    for j in 0..n {
        for i in 0..n {
            fill_rect(
                &mut pm,
                s2(60.0 + i as f32 * pitch),
                s2(60.0 + j as f32 * pitch),
                s2(bs),
                s2(bs),
                &ink,
            );
        }
    }
    // ghost blobs at the street crossings
    let ghost = solid_a(pal.muted, 0.30);
    for j in 1..n {
        for i in 1..n {
            fill_circle(
                &mut pm,
                s2(60.0 + i as f32 * pitch),
                s2(60.0 + j as f32 * pitch),
                s2(street * 0.42),
                &ghost,
            );
        }
    }
    // the one crossing made real
    let ai = (1 + rng.below((n as usize).saturating_sub(1))) as f32;
    let aj = (1 + rng.below((n as usize).saturating_sub(1))) as f32;
    let (x, y) = (60.0 + ai * pitch, 60.0 + aj * pitch);
    let acc = solid(pal.accent);
    line(&mut pm, s2(x - 11.0), s2(y), s2(x + 11.0), s2(y), s2(2.4), &acc);
    line(&mut pm, s2(x), s2(y - 11.0), s2(x), s2(y + 11.0), s2(2.4), &acc);
    fill_circle(&mut pm, s2(x), s2(y), s2(2.6), &acc);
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
