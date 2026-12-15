//! FAMILY: organic — botanical & cellular specimen plates.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * single-specimen magnification studies — the Haeckel plate grammar:
//!     one centered subject, hairline annotation leaders, a scale bar
//!   * cellular / anatomical diagram marks: rings, dotted fields,
//!     cross-sections, cutaway windows
//!   * hierarchy of stroke weights (figure 2-8, texture hairlines 0.7-1.5)
//!   * ink-dominant drawing on transparent plate; accent used for ONE
//!     moment per plate (a pore, an iris, the spore print)
//!
//! Every engine is a distinct algorithm; seeded variation flows from the
//! Pcg64 stream so different books get different specimens.

use crate::canvas::{fill_circle, line, polyline, solid, solid_a, stroke_circle,
    quad_edge_points, stroke_quad_curve, fbm, sample_bilinear, quantile};
use crate::palette::{lerp, Palette, Rgb};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2};
use tiny_skia::Pixmap;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

// const FAMILY: &str = "organic";
// const FAMILY_LABEL: &str = "BOTANICAL & CELLULAR FORMS";

pub static DEFS: &[EngineDef] = &[
        EngineDef { name: "organic_radiolaria", label: "RADIOLARIAN SKELETON - MESH SHELL", families: &["glacier", "ice", "bone"], draw: radiolaria },
        EngineDef { name: "organic_pollen", label: "POLLEN GRAIN - EXINE ORNAMENT", families: &["sepia", "rye", "oxblood"], draw: pollen },
        EngineDef { name: "organic_diatom", label: "DIATOM FRUSTULE - PUNCTA ROWS", families: &["coldblue", "glacier", "salt"], draw: diatom },
        EngineDef { name: "organic_seedhead", label: "SEED HEAD - PHYLLOTAXIS PACK", families: &["rye", "sepia", "carnelian"], draw: seedhead },
        EngineDef { name: "organic_mitosis", label: "CELL DIVISION - MITOTIC SEQUENCE", families: &["plum", "sakura", "ivory"], draw: mitosis },
        EngineDef { name: "organic_membrane", label: "MEMBRANE MOSAIC - PHOSPHOLIPID BILAYER", families: &["verdigris", "coldblue", "ice"], draw: membrane },
        EngineDef { name: "organic_leaf_anatomy", label: "LEAF CROSS-SECTION - MESOPHYLL STRATA", families: &["meadow", "forest", "moss"], draw: leaf_anatomy },
        EngineDef { name: "organic_flower_dissection", label: "FLOWER DISSECTION - PART LEDGERS", families: &["sakura", "plum", "carnelian"], draw: flower_dissection },
        EngineDef { name: "organic_mushroom", label: "SPORE PRINT - GILL RAYS", families: &["rye", "sepia", "oxblood"], draw: mushroom },
        EngineDef { name: "organic_honeycomb_nurse", label: "APICALYX - HONEYCOMB NURSE", families: &["sepia", "rye", "ivory"], draw: honeycomb_nurse },
        EngineDef { name: "organic_butterfly", label: "WING VENATION - SCALE ROWS", families: &["indigo", "night", "ultramarine"], draw: butterfly },
        EngineDef { name: "organic_egg_field", label: "EGG CLUTCH - SIZE GRADIENT", families: &["salt", "ivory", "glacier"], draw: egg_field },
        EngineDef { name: "organic_polyp", label: "POLYP TENTACLE - RADIAL FRILL", families: &["carnelian", "oxblood", "sakura"], draw: polyp },
        EngineDef { name: "organic_amoeba", label: "AMOEBA CRAWL - PSEUDOPOD SEQUENCE", families: &["glacier", "salt", "coldblue"], draw: amoeba },
        EngineDef { name: "organic_nodule", label: "ROOT NODULE - BACTEROID LOUPE", families: &["moss", "forest", "meadow"], draw: nodule },
        EngineDef { name: "organic_stomata", label: "STOMATA FIELD - GUARD CELL PAIRS", families: &["forest", "meadow", "moss"], draw: stomata },
        EngineDef { name: "organic_trichome", label: "TRICHOME FIELD - HAIR CROWN", families: &["verdigris", "ice", "moss"], draw: trichome },
        EngineDef { name: "organic_embryo", label: "EMBRYO STAGES - CLEAVAGE FAN", families: &["sakura", "plum", "ivory"], draw: embryo },
        EngineDef { name: "organic_eyespot", label: "MOTH WING - EYESPOT RINGS", families: &["night", "indigo", "charcoal"], draw: eyespot },
        EngineDef { name: "organic_trabeculae", label: "TRABECULAE - STRESS LATTICE", families: &["bone", "ivory", "salt"], draw: trabeculae },
        EngineDef { name: "organic_plankton_ring", label: "PLANKTON BOWL - COLONY RING", families: &["abyss", "indigo", "night"], draw: plankton_ring },
        EngineDef { name: "organic_fructification", label: "FERN SORI - SPORE DOT ROWS", families: &["forest", "moss", "meadow"], draw: fructification },
        EngineDef { name: "organic_bud_whorl", label: "BUD CROSS-SECTION - PRIMORDIA WHORL", families: &["moss", "sakura", "plum"], draw: bud_whorl },
        EngineDef { name: "organic_berry", label: "BERRY SECTION - SEED CHAMBERS", families: &["carnelian", "rye", "sakura"], draw: berry },
        EngineDef { name: "organic_volvox", label: "VOLVOX SPHERE - DAUGHTER NEST", families: &["glacier", "meadow", "ice"], draw: volvox },
];

// ---------------------------------------------------------------------------
// shared drawing helpers
// ---------------------------------------------------------------------------

fn pol(cx: f32, cy: f32, r: f32, a: f32) -> (f32, f32) {
    (cx + r * a.cos(), cy + r * a.sin())
}

/// angular distance on a circle, in [0, PI]
fn angd(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(TAU);
    d.min(TAU - d)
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

/// pointed oval (lens) between a and b, half-width h, stroke w.
fn lens(pm: &mut Pixmap, ax: f32, ay: f32, bx: f32, by: f32, h: f32, w: f32, c: Rgb, a: f32) {
    let len = ((bx - ax) * (bx - ax) + (by - ay) * (by - ay)).sqrt().max(1e-4);
    let rad = 2.0 * h / len;
    dq(pm, ax, ay, bx, by, rad, w, c, a);
    dq(pm, bx, by, ax, ay, rad, w, c, a);
}

/// rounded-rect outline as an 9-point polyline
fn cell_pts(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let r = r.clamp(0.5, (w.min(h) / 2.0).max(0.5));
    vec![
        (x + r, y), (x + w - r, y), (x + w, y + r), (x + w, y + h - r),
        (x + w - r, y + h), (x + r, y + h), (x, y + h - r), (x, y + r), (x + r, y),
    ]
}

/// small annotation chevron at (x,y) pointing along `dir`
fn chevron(pm: &mut Pixmap, x: f32, y: f32, dir: f32, size: f32, w: f32, c: Rgb, a: f32) {
    let b0 = pol(x, y, size, dir + PI);
    dl(pm, b0.0, b0.1, x, y, w, c, a);
    let s1 = pol(x, y, size * 0.9, dir + PI - 0.55);
    let s2 = pol(x, y, size * 0.9, dir + PI + 0.55);
    dl(pm, x, y, s1.0, s1.1, w, c, a);
    dl(pm, x, y, s2.0, s2.1, w, c, a);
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
// 1. radiolaria
// ---------------------------------------------------------------------------

fn radiolaria(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0 + rng.uniform_f32(-6.0, 6.0);
    let cy = 300.0 + rng.uniform_f32(-6.0, 6.0);
    let r1 = rng.uniform_f32(58.0, 74.0);
    let r2 = rng.uniform_f32(142.0, 158.0);
    let rt = rng.uniform_f32(226.0, 242.0);
    let rot = rng.uniform_f32(0.0, TAU);
    let n_strut = rng.int(16, 23) as i32;
    let n_sp = rng.int(9, 14) as i32;
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;

    dsc(&mut pm, cx, cy, r1, 1.3, ink, 0.6);
    dsc(&mut pm, cx, cy, r2, 2.6, ink, 1.0);
    for k in 1..3 {
        let rr = r1 + (r2 - r1) * k as f32 / 3.0;
        dsc(&mut pm, cx, cy, rr, 0.85, ink, 0.5);
    }
    let rm = r1 + (r2 - r1) * 0.52;
    for i in 0..n_strut {
        let a = rot + TAU * i as f32 / n_strut as f32;
        let an = rot + TAU * (i + 1) as f32 / n_strut as f32;
        let am = rot + TAU * (i as f32 + 0.5) / n_strut as f32;
        let (x1, y1) = pol(cx, cy, r1, a);
        let (x2, y2) = pol(cx, cy, r2, a);
        dl(&mut pm, x1, y1, x2, y2, 1.1, muted, 0.85);
        let (mx, my) = pol(cx, cy, rm, am);
        let (x1n, y1n) = pol(cx, cy, r1, an);
        let (x2n, y2n) = pol(cx, cy, r2, an);
        dl(&mut pm, x1, y1, mx, my, 0.75, ink, 0.5);
        dl(&mut pm, mx, my, x1n, y1n, 0.75, ink, 0.5);
        dl(&mut pm, x2, y2, mx, my, 0.75, ink, 0.5);
        dl(&mut pm, mx, my, x2n, y2n, 0.75, ink, 0.5);
    }
    let n_pore = n_strut * 2;
    for i in 0..n_pore {
        let a = rot + TAU * (i as f32 + 0.25) / n_pore as f32;
        let (px, py) = pol(cx, cy, r2, a);
        dfc(&mut pm, px, py, 1.7, ink, 1.0);
    }
    for i in 0..8 {
        let a = rot + TAU * i as f32 / 8.0;
        let p0 = pol(cx, cy, 13.0, a);
        let p1 = pol(cx, cy, r1 - 5.0, a);
        dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 0.9, muted, 0.85);
    }
    let sp0 = rng.uniform_f32(0.2, 0.5);
    for i in 0..n_sp {
        let a = rot + sp0 + TAU * i as f32 / n_sp as f32;
        let s = pol(cx, cy, r2 - 3.0, a);
        let m = pol(cx, cy, r2 + (rt - r2) * 0.45, a);
        let e = pol(cx, cy, rt, a);
        dl(&mut pm, s.0, s.1, m.0, m.1, 2.5, ink, 1.0);
        dl(&mut pm, m.0, m.1, e.0, e.1, 1.2, ink, 1.0);
        dfc(&mut pm, e.0, e.1, 1.9, ink, 1.0);
        for b in 1..3 {
            let t = b as f32 / 3.0;
            let base = pol(cx, cy, r2 + (rt - r2) * t, a);
            let r_b = r2 + (rt - r2) * t + 8.0;
            let b1 = pol(cx, cy, r_b, a + 0.4);
            let b2 = pol(cx, cy, r_b, a - 0.4);
            dl(&mut pm, base.0, base.1, b1.0, b1.1, 0.75, ink, 0.5);
            dl(&mut pm, base.0, base.1, b2.0, b2.1, 0.75, ink, 0.5);
        }
    }
    dfc(&mut pm, cx, cy, 9.0, acc, 0.9);
    dsc(&mut pm, cx, cy, 9.0, 1.2, ink, 1.0);
    for k in 0..3 {
        let a = rot + 1.1 + k as f32 * 2.2;
        let p0 = pol(cx, cy, rt * 0.9, a);
        let p1 = pol(cx, cy, 252.0, a);
        leader(&mut pm, p0.0, p0.1, p1.0, p1.1, muted);
    }
    scale_bar(&mut pm, 58.0, 536.0, 64.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 2. pollen
// ---------------------------------------------------------------------------

fn pollen(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // triporate grain: soft three-lobed silhouette (deliberately NOT a
    // round spiny ball — that silhouette belongs to the growth-family
    // pollen; this one is a tricolpate exine with three apertures and
    // baculum ornament)
    let cx = 300.0 + rng.uniform_f32(-5.0, 5.0);
    let cy = 300.0 + rng.uniform_f32(-5.0, 5.0);
    let r0 = rng.uniform_f32(146.0, 160.0);
    let e = rng.uniform_f32(0.15, 0.21);
    let rot = rng.uniform_f32(0.0, TAU);
    let n_sp = rng.int(56, 72) as i32;
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let pores = [rot, rot + TAU / 3.0, rot + 2.0 * TAU / 3.0];
    let pore_w = 0.19;

    let prof = |a: f32| -> f32 { r0 * (1.0 + e * (3.0 * (a - rot)).cos()) };
    let surf = |a: f32| -> (f32, f32) { pol(cx, cy, prof(a), a) };
    // outward unit normal at wall angle a
    let normal = |a: f32| -> (f32, f32) {
        let r = prof(a);
        let dr = -3.0 * r0 * e * (3.0 * (a - rot)).sin();
        let tx = dr * a.cos() - r * a.sin();
        let ty = dr * a.sin() + r * a.cos();
        let len = (tx * tx + ty * ty).sqrt().max(1e-6);
        (ty / len, -tx / len)
    };

    // interior wash + intine contour
    dfc(&mut pm, cx, cy, r0 * 0.72, ink, 0.05);
    let inner: Vec<(f32, f32)> = (0..=96)
        .map(|i| pol(cx, cy, prof(TAU * i as f32 / 96.0) * 0.86, TAU * i as f32 / 96.0))
        .collect();
    dplc(&mut pm, &inner, 1.3, ink, 0.55);

    // exine wall, broken at the three apertures
    let mut run: Vec<(f32, f32)> = Vec::new();
    for i in 0..=360 {
        let a = rot + TAU * i as f32 / 360.0;
        if pores.iter().any(|&p| angd(a, p) < pore_w) {
            if run.len() > 1 {
                dpl(&mut pm, &run, 4.6, ink, 1.0);
            }
            run.clear();
        } else {
            run.push(surf(a));
        }
    }
    if run.len() > 1 {
        dpl(&mut pm, &run, 4.6, ink, 1.0);
    }

    // apertures: operculum caps + furrow dots
    for &p in &pores {
        let rp = prof(p);
        let c0 = pol(cx, cy, rp * 0.99, p - 0.105);
        let c1 = pol(cx, cy, rp * 0.99, p + 0.105);
        lens(&mut pm, c0.0, c0.1, c1.0, c1.1, 8.5, 2.2, ink, 1.0);
        let qi = pol(cx, cy, rp * 0.78, p);
        dsc(&mut pm, qi.0, qi.1, 6.5, 1.0, ink, 0.6);
        dfc(&mut pm, qi.0, qi.1, 4.0, muted, 0.65);
    }

    // bacula spines along the exine, normal to the wall
    for i in 0..n_sp {
        let a = rot + TAU * (i as f32 + 0.5) / n_sp as f32;
        if pores.iter().any(|&p| angd(a, p) < pore_w + 0.05) {
            continue;
        }
        let b = surf(a);
        let (nx, ny) = normal(a);
        let l = rng.uniform_f32(12.0, 26.0);
        dl(&mut pm, b.0, b.1, b.0 + nx * l, b.1 + ny * l,
           rng.uniform_f32(2.2, 3.0), ink, 1.0);
        dfc(&mut pm, b.0 + nx * l, b.1 + ny * l, 1.8, ink, 1.0);
    }

    // reticulum scallops between spine bases + island dots inside the wall
    for i in 0..n_sp {
        let am = rot + TAU * (i as f32 + 0.75) / n_sp as f32;
        let a0 = rot + TAU * (i as f32 + 0.5) / n_sp as f32;
        let a1 = rot + TAU * (i as f32 + 1.25) / n_sp as f32;
        if pores.iter().any(|&p| angd(am, p) < pore_w + 0.05) {
            continue;
        }
        let b0 = surf(a0);
        let m = surf(am);
        let b1 = surf(a1);
        let (mnx, mny) = normal(am);
        let mm = (m.0 + mnx * 3.0, m.1 + mny * 3.0);
        dl(&mut pm, b0.0, b0.1, mm.0, mm.1, 1.0, ink, 0.5);
        dl(&mut pm, mm.0, mm.1, b1.0, b1.1, 1.0, ink, 0.5);
        let ip = pol(cx, cy, prof(am) * 0.925, am);
        dfc(&mut pm, ip.0, ip.1, rng.uniform_f32(1.0, 1.6), ink, 0.5);
    }

    // cytoplasm stipple + offset nucleus
    for _ in 0..160 {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = r0 * 0.62 * rng.f64().sqrt() as f32;
        let p = pol(cx, cy, rr, a);
        dfc(&mut pm, p.0, p.1, rng.uniform_f32(1.1, 2.0), ink, 0.4);
    }
    let (nx, ny) = pol(cx, cy, r0 * 0.30, rot + rng.uniform_f32(-0.5, 0.5));
    dsc(&mut pm, nx, ny, 24.0, 2.0, ink, 1.0);
    dsc(&mut pm, nx, ny, 17.0, 0.9, muted, 0.7);
    dfc(&mut pm, nx, ny, 7.5, acc, 0.85);
    dfc(&mut pm, nx + 15.0, ny - 11.0, 4.0, ink, 0.65);
    dfc(&mut pm, nx - 14.0, ny + 9.0, 3.0, ink, 0.5);

    // pore leaders + scale bar
    for (k, &p) in pores.iter().enumerate() {
        let side = if k % 2 == 0 { 0.34 } else { -0.34 };
        let p0 = pol(cx, cy, prof(p) + 8.0, p + side);
        let p1 = pol(cx, cy, prof(p) + 56.0, p + side * 1.7);
        leader(&mut pm, p0.0, p0.1, p1.0, p1.1, muted);
    }
    scale_bar(&mut pm, 62.0, 536.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 3. diatom
// ---------------------------------------------------------------------------

fn diatom(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0 + rng.uniform_f32(-8.0, 8.0);
    let cy = 272.0 + rng.uniform_f32(-10.0, 10.0);
    let ex = rng.uniform_f32(228.0, 246.0);
    let hy = rng.uniform_f32(62.0, 76.0);
    let tilt = rng.uniform_f32(-0.10, 0.10);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let (ct, st) = (tilt.cos(), tilt.sin());
    let rtx = |x: f32, y: f32| -> (f32, f32) { (cx + x * ct - y * st, cy + x * st + y * ct) };

    let (lx, ly) = rtx(-ex, 0.0);
    let (rx, ry) = rtx(ex, 0.0);
    let rad = 2.0 * hy / (2.0 * ex);
    dq(&mut pm, lx, ly, rx, ry, rad, 3.4, ink, 1.0);
    dq(&mut pm, rx, ry, lx, ly, rad, 3.4, ink, 1.0);
    // interior wash bands following the lens width
    for k in 1..6 {
        let yy = hy * (k as f32 / 6.0 - 0.5) * 1.7;
        let u = (yy / hy).clamp(-0.95, 0.95);
        let half = ex * 0.94 * (1.0 - u * u).max(0.0).sqrt();
        let p0 = rtx(-half, yy);
        let p1 = rtx(half, yy);
        dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 9.0, ink, 0.045);
    }
    let (l2, r2) = (rtx(-ex * 0.92, 0.0), rtx(ex * 0.92, 0.0));
    let rad2 = 2.0 * (hy * 0.88) / (2.0 * ex * 0.92);
    dq(&mut pm, l2.0, l2.1, r2.0, r2.1, rad2, 0.9, ink, 0.5);
    dq(&mut pm, r2.0, r2.1, l2.0, l2.1, rad2, 0.9, ink, 0.5);
    for i in -7..8 {
        let x = ex * i as f32 / 8.2;
        let hw = hy * 0.96 * (1.0 - (x / ex) * (x / ex)).max(0.0).sqrt();
        let t0 = rtx(x, hw - 3.0);
        let t1 = rtx(x, -(hw - 3.0));
        dl(&mut pm, t0.0, t0.1, t1.0, t1.1, 0.7, ink, 0.38);
    }
    for j in -4..=4 {
        if j == 0 {
            continue;
        }
        let y0 = j as f32 / 4.6 * hy;
        let mut x = -ex * 0.86;
        while x < ex * 0.86 {
            let u = (x / ex).clamp(-1.0, 1.0);
            let hw = hy * 0.97 * (1.0 - u * u).max(0.0).sqrt();
            if y0.abs() < hw - 4.0 {
                let p = rtx(x, y0);
                dfc(&mut pm, p.0, p.1, rng.uniform_f32(1.9, 2.5),
                    if j % 2 == 0 { ink } else { muted }, 0.9);
            }
            x += rng.uniform_f32(7.5, 10.5);
        }
    }
    let sgn = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
    let (ax, ay) = rtx(-ex * 0.94, 0.0);
    let (mx, my) = rtx(0.0, 0.0);
    let (bx, by) = rtx(ex * 0.94, 0.0);
    dq(&mut pm, ax, ay, mx, my, 0.018 * sgn, 1.8, ink, 1.0);
    dq(&mut pm, mx, my, bx, by, -0.018 * sgn, 1.8, ink, 1.0);
    lens(&mut pm, mx - 9.0, my, mx + 9.0, my, 3.8, 1.8, ink, 1.0);
    for sgn2 in [-1.0f32, 1.0] {
        for _ in 0..12 {
            let p = rtx(sgn2 * (ex - rng.uniform_f32(2.0, 16.0)), rng.uniform_f32(-8.0, 8.0));
            dfc(&mut pm, p.0, p.1, 1.5, ink, 0.85);
        }
    }
    // two small ghost frustules in the background for plate depth
    for g in 0..2 {
        let gx0 = if g == 0 { 140.0 } else { 452.0 };
        let gy0 = if g == 0 { 452.0 } else { 118.0 };
        let ga = rng.uniform_f32(-0.4, 0.4);
        let glen = rng.uniform_f32(88.0, 112.0);
        let ghh = glen * 0.24;
        let (gc, gs) = (ga.cos(), ga.sin());
        let gpt = |x: f32, y: f32| -> (f32, f32) { (gx0 + x * gc - y * gs, gy0 + x * gs + y * gc) };
        let q0 = gpt(-glen, 0.0);
        let q1 = gpt(glen, 0.0);
        let grad = 2.0 * ghh / (2.0 * glen);
        dq(&mut pm, q0.0, q0.1, q1.0, q1.1, grad, 1.6, muted, 0.55);
        dq(&mut pm, q1.0, q1.1, q0.0, q0.1, grad, 1.6, muted, 0.55);
        for k in -3..4 {
            let q = gpt(glen * k as f32 / 4.0, rng.uniform_f32(-ghh * 0.5, ghh * 0.5));
            dfc(&mut pm, q.0, q.1, 1.4, muted, 0.6);
        }
    }
    let (qxc, qyc) = (456.0 + rng.uniform_f32(-10.0, 10.0), 428.0 + rng.uniform_f32(-10.0, 10.0));
    let qr = 50.0 + rng.uniform_f32(-4.0, 6.0);
    dsc(&mut pm, qxc, qyc, qr, 2.4, ink, 1.0);
    dsc(&mut pm, qxc, qyc, qr * 0.2, 1.3, ink, 0.9);
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0;
        for m in 1..4 {
            let rr = qr * (0.3 + m as f32 * 0.21);
            let p = pol(qxc, qyc, rr, a + rng.uniform_f32(-0.06, 0.06));
            dfc(&mut pm, p.0, p.1, 1.8, ink, 0.9);
        }
        let p = pol(qxc, qyc, qr - 3.0, a + 0.26);
        dfc(&mut pm, p.0, p.1, 1.7, ink, 0.9);
    }
    dfc(&mut pm, qxc, qyc, 3.4, acc, 0.9);
    leader(&mut pm, rx - 26.0, ry - 26.0, 556.0, 208.0, muted);
    leader(&mut pm, qxc + qr * 0.7, qyc + qr * 0.7, 548.0, 500.0, muted);
    leader(&mut pm, lx + 26.0, ly - 26.0, 52.0, 190.0, muted);
    scale_bar(&mut pm, 64.0, 540.0, 66.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 4. seedhead
// ---------------------------------------------------------------------------

fn seedhead(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0 + rng.uniform_f32(-5.0, 5.0);
    let cy = 300.0 + rng.uniform_f32(-5.0, 5.0);
    let n = rng.int(370, 450) as i32;
    let ga = rng.uniform_f32(137.32, 137.92);
    let rmax = rng.uniform_f32(182.0, 196.0);
    let gar = ga * TAU / 360.0;
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let hair_c = lerp(ink, muted, 0.35);
    // one-sided fan of ray florets (composite head, not a symmetric clock)
    let ray_c = rng.uniform_f32(0.0, TAU);
    let n_ray = rng.int(9, 13) as i32;
    let ray_w = rng.uniform_f32(0.5, 0.72);

    for i in 0..n {
        let t = (i as f32 / n as f32).sqrt();
        let r = rmax * t;
        let a = i as f32 * gar;
        let len = 6.5 + 8.0 * t;
        let w = 2.0 + 1.4 * t;
        let c = lerp(ink, muted, (t * 0.55) as f64);
        let p0 = pol(cx, cy, r, a);
        let p1 = pol(cx, cy, r + len, a);
        dl(&mut pm, p0.0, p0.1, p1.0, p1.1, w, c, 1.0);
        let pd = pol(cx, cy, r + len + 2.4, a);
        dfc(&mut pm, pd.0, pd.1, 1.6, c, 1.0);
        // pappus hairs only away from the ray sector
        let far = angd(a, ray_c) > ray_w + 0.25;
        if t > 0.78 && far {
            let bl = rng.uniform_f32(11.0, 21.0);
            let b0 = pol(cx, cy, r + len + 4.0, a + rng.uniform_f32(-0.05, 0.05));
            let b1 = pol(cx, cy, r + len + 4.0 + bl, a + rng.uniform_f32(-0.12, 0.12));
            dl(&mut pm, b0.0, b0.1, b1.0, b1.1, 0.75, hair_c, 0.7);
        }
    }

    // the ray florets: drooping lens petals beyond the achene disc
    for k in 0..n_ray {
        let a = ray_c + ray_w * ((k as f32 / (n_ray - 1) as f32) - 0.5) * 2.0
            + rng.uniform_f32(-0.02, 0.02);
        let len = rng.uniform_f32(34.0, 60.0);
        let base = pol(cx, cy, rmax + 3.0, a);
        let tip = pol(cx, cy, rmax + 3.0 + len, a + rng.uniform_f32(-0.09, 0.09));
        let hw = rng.uniform_f32(4.5, 7.0);
        let c = lerp(ink, muted, 0.25);
        lens(&mut pm, base.0, base.1, tip.0, tip.1, hw, 1.5, c, 1.0);
        let mv = pol(cx, cy, rmax + 3.0 + len * 0.8, a);
        dl(&mut pm, base.0, base.1, mv.0, mv.1, 0.7, muted, 0.55);
    }
    // outer annotation ring: full circle + a counter arc over the rays
    dsc(&mut pm, cx, cy, rmax + 29.0, 1.1, muted, 0.8);
    let arc_pts: Vec<(f32, f32)> = (0..=40)
        .map(|i| {
            let a = ray_c - ray_w - 0.14 + (2.0 * ray_w + 0.28) * i as f32 / 40.0;
            pol(cx, cy, rmax + 44.0, a)
        })
        .collect();
    dpl(&mut pm, &arc_pts, 0.9, muted, 0.5);

    let ai = rng.below(n as usize) as i32;
    let a = ai as f32 * gar;
    let hp = pol(cx, cy, rmax * 0.55, a);
    dsc(&mut pm, hp.0, hp.1, 12.0, 1.8, acc, 0.95);
    dfc(&mut pm, hp.0, hp.1, 2.6, acc, 1.0);
    for k in 0..3 {
        let a = ray_c + PI + (k as f32 - 1.0) * 0.9;
        let p0 = pol(cx, cy, rmax + 36.0, a);
        let p1 = pol(cx, cy, 254.0, a);
        leader(&mut pm, p0.0, p0.1, p1.0, p1.1, muted);
    }
    let rp = pol(cx, cy, rmax + 52.0, ray_c);
    leader(&mut pm, rp.0, rp.1, 556.0, 88.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 5. mitosis
// ---------------------------------------------------------------------------

fn mitosis(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let y = 258.0 + rng.uniform_f32(-8.0, 8.0);
    let rp = rng.uniform_f32(57.0, 63.0);
    let xs: Vec<f32> = (0..5)
        .map(|_| 76.0 + rng.uniform_f32(-3.0, 3.0))
        .collect();
    let xs: Vec<f32> = (0..5)
        .map(|i| xs[i as usize] + i as f32 * 112.0)
        .collect();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let ty = y + rp + 96.0;

    dl(&mut pm, 58.0, 148.0, 542.0, 148.0, 0.9, muted, 0.55);
    dl(&mut pm, 58.0, ty, 542.0, ty, 1.4, muted, 0.8);
    for &x in &xs {
        dl(&mut pm, x, 148.0, x, 140.0, 0.9, muted, 0.8);
        dl(&mut pm, x, y - rp - 7.0, x, 156.0, 0.75, muted, 0.45);
        dl(&mut pm, x, y + rp + 7.0, x, ty - 5.0, 0.75, muted, 0.45);
        dfc(&mut pm, x, ty, 1.6, ink, 1.0);
    }
    for i in 0..4 {
        let mx = (xs[i as usize] + xs[i as usize + 1]) / 2.0;
        chevron(&mut pm, mx, y, 0.0, 13.0, 2.0, muted, 0.9);
    }
    for (i, &px) in xs.iter().enumerate() {
        dfc(&mut pm, px, y, rp - 3.0, ink, 0.05);
        dsc(&mut pm, px, y, rp, 2.2, ink, 1.0);
        match i {
            0 => {
                dsc(&mut pm, px, y, rp * 0.56, 1.6, ink, 1.0);
                dfc(&mut pm, px + 4.0, y - 3.0, 4.6, ink, 0.9);
                for _ in 0..12 {
                    let a = rng.uniform_f32(0.0, TAU);
                    let rr = rp * 0.5 * rng.f64().sqrt() as f32;
                    let p = pol(px, y, rr, a);
                    dfc(&mut pm, p.0, p.1, 1.3, ink, 0.6);
                }
            }
            1 => {
                dsc(&mut pm, px, y, rp * 0.56, 1.4, ink, 0.85);
                for _ in 0..6 {
                    let a0 = rng.uniform_f32(0.0, TAU);
                    let p0 = pol(px, y, rp * 0.18, a0);
                    let p1 = pol(px, y, rp * 0.5, a0 + rng.uniform_f32(1.2, 2.4));
                    dq(&mut pm, p0.0, p0.1, p1.0, p1.1, rng.uniform_f32(0.15, 0.4), 2.4, ink, 0.95);
                }
            }
            2 => {
                for k in 0..6 {
                    let cxx = px + (k as f32 - 2.5) * rp * 0.27;
                    dl(&mut pm, cxx - 6.5, y - 7.0, cxx + 6.5, y + 7.0, 3.0, ink, 1.0);
                    dl(&mut pm, cxx - 6.5, y + 7.0, cxx + 6.5, y - 7.0, 3.0, ink, 1.0);
                }
                for s in [-1.0f32, 1.0] {
                    dl(&mut pm, px + s * rp * 0.95, y, px + s * rp * 0.3, y - 9.0, 0.8, muted, 0.7);
                    dl(&mut pm, px + s * rp * 0.95, y, px + s * rp * 0.3, y + 9.0, 0.8, muted, 0.7);
                }
            }
            3 => {
                for s in [-1.0f32, 1.0] {
                    for k in 0..3 {
                        let cxx = px + (k as f32 - 1.0) * rp * 0.24;
                        let cyy = y + s * rp * 0.42;
                        dl(&mut pm, cxx - 6.0, cyy - 6.5, cxx + 6.0, cyy + 6.5, 3.0, ink, 1.0);
                        dl(&mut pm, cxx - 6.0, cyy + 6.5, cxx + 6.0, cyy - 6.5, 3.0, ink, 1.0);
                    }
                    dl(&mut pm, px + s * rp * 0.95, y, px, y + s * rp * 0.28, 0.8, muted, 0.7);
                }
                dfc(&mut pm, px, y, 3.0, acc, 0.9);
            }
            _ => {
                for s in [-1.0f32, 1.0] {
                    let dcx = px + s * rp * 0.55;
                    let c = if s > 0.0 { acc } else { ink };
                    dsc(&mut pm, dcx, y, rp * 0.42, 2.2, c, 1.0);
                    dsc(&mut pm, dcx, y, rp * 0.24, 1.2, ink, 0.8);
                    dfc(&mut pm, dcx, y, 2.6, ink, 0.9);
                }
                dl(&mut pm, px - rp * 0.16, y, px + rp * 0.16, y, 2.4, muted, 0.9);
            }
        }
        if i < 3 {
            for _ in 0..16 {
                let a = rng.uniform_f32(0.0, TAU);
                let rr = rp * (0.62 + 0.28 * rng.f64()) as f32;
                let p = pol(px, y, rr, a);
                dfc(&mut pm, p.0, p.1, 1.1, ink, 0.28);
            }
        }
    }
    scale_bar(&mut pm, 76.0, ty + 42.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 6. membrane
// ---------------------------------------------------------------------------

fn membrane(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let y0 = 330.0 + rng.uniform_f32(-12.0, 12.0);
    let lam = rng.uniform_f32(250.0, 380.0);
    let amp = rng.uniform_f32(9.0, 15.0);
    let ph = rng.uniform_f32(0.0, TAU);
    let gap = rng.uniform_f32(19.0, 23.0);
    let x0 = 44.0;
    let x1 = 556.0;
    let n_h = rng.int(36, 44) as i32;
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let wave = |x: f32| -> f32 { amp * (TAU * x / lam + ph).sin() };

    for row in 0..2 {
        let sgn = if row == 0 { -1.0 } else { 1.0 };
        let tail_ang = if row == 0 { FRAC_PI_2 } else { -FRAC_PI_2 };
        for i in 0..n_h {
            let x = x0 + (x1 - x0) * i as f32 / (n_h - 1) as f32;
            let y = y0 + sgn * gap + wave(x);
            dfc(&mut pm, x, y, 4.6, ink, 1.0);
            for k in 0..2 {
                let bend = (k as f32 - 0.5) * 0.55 + rng.uniform_f32(-0.08, 0.08);
                let t = pol(x, y, 18.0 + gap * 0.45, tail_ang + bend);
                dl(&mut pm, x, y, t.0, t.1, 0.9, ink, 0.5);
            }
            if row == 0 && i % 3 == 0 {
                dl(&mut pm, x, y - 5.5, x + rng.uniform_f32(-2.0, 2.0),
                   y - 5.5 - rng.uniform_f32(7.0, 13.0), 0.7, muted, 0.6);
            }
        }
    }
    let n_pr = rng.int(3, 4) as i32;
    for _ in 0..n_pr {
        let px = rng.uniform_f32(120.0, 480.0);
        let py = y0 + wave(px);
        let pts = cell_pts(px - 14.0, py - gap - 15.0, 28.0, 2.0 * (gap + 15.0), 9.0);
        dplc(&mut pm, &pts, 1.8, ink, 1.0);
        for k in -1..=1 {
            dl(&mut pm, px - 9.0, py + k as f32 * 11.0, px + 9.0, py + k as f32 * 11.0, 0.8, muted, 0.6);
        }
        dl(&mut pm, px - 3.0, py - 8.0, px - 3.0, py + 8.0, 2.2, acc, 0.85);
        dl(&mut pm, px + 3.0, py - 8.0, px + 3.0, py + 8.0, 2.2, acc, 0.85);
    }
    for _ in 0..2 {
        let cxp = rng.uniform_f32(120.0, 480.0);
        let cyp = y0 + wave(cxp) + rng.uniform_f32(-6.0, 6.0);
        let a: Vec<(f32, f32)> = vec![
            (cxp, cyp - 7.0), (cxp + 4.0, cyp - 2.0), (cxp - 3.0, cyp + 4.0), (cxp + 2.0, cyp + 8.0),
        ];
        dpl(&mut pm, &a, 1.2, muted, 0.9);
        dsc(&mut pm, cxp + 3.5, cyp - 9.0, 2.6, 1.0, muted, 0.9);
    }
    let vx = 148.0 + rng.uniform_f32(-26.0, 26.0);
    let vy = 128.0 + rng.uniform_f32(-10.0, 10.0);
    let vr = 58.0;
    for i in 0..24 {
        let a = TAU * i as f32 / 24.0;
        let p = pol(vx, vy, vr, a);
        dfc(&mut pm, p.0, p.1, 3.6, ink, 1.0);
        let t = pol(p.0, p.1, 12.0, a + PI);
        dl(&mut pm, p.0, p.1, t.0, t.1, 0.8, ink, 0.5);
    }
    dfc(&mut pm, vx, vy, 4.0, acc, 0.9);
    for _ in 0..5 {
        let a = rng.uniform_f32(0.0, TAU);
        let p = pol(vx, vy, vr + rng.uniform_f32(14.0, 30.0), a);
        dfc(&mut pm, p.0, p.1, 2.2, muted, 0.7);
    }
    leader(&mut pm, vx + vr * 0.8, vy - vr * 0.5, 56.0, 74.0, muted);
    leader(&mut pm, 400.0, y0 + wave(400.0) - gap - 15.0, 470.0, 90.0, muted);
    dl(&mut pm, 70.0, 486.0, 530.0, 486.0, 1.0, muted, 0.6);
    for i in 0..11 {
        let x = 70.0 + 460.0 * i as f32 / 10.0;
        dl(&mut pm, x, 486.0, x, 492.0, 0.9, muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. leaf_anatomy
// ---------------------------------------------------------------------------

fn leaf_anatomy(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let x0 = 46.0;
    let x1 = 554.0;
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let p1 = rng.uniform_f32(0.0, TAU);
    let p2 = rng.uniform_f32(0.0, TAU);

    let cut: Vec<(f32, f32)> = (0..=60)
        .map(|i| {
            let x = x0 + (x1 - x0) * i as f32 / 60.0;
            (x, 80.0 + 3.5 * (x / 37.0 + p1).sin() + 2.5 * (x / 13.0 + p2).sin())
        })
        .collect();
    dpl(&mut pm, &cut, 1.5, muted, 0.9);
    let mut x = x0 + 5.0;
    while x < x1 - 30.0 {
        let w = rng.uniform_f32(30.0, 38.0);
        let pts = cell_pts(x, 92.0, w, 15.0, 5.0);
        dplc(&mut pm, &pts, 0.9, ink, 0.75);
        x += w + rng.uniform_f32(1.0, 3.0);
    }
    for row in 0..2 {
        let mut x = x0 + 9.0;
        let yb = 122.0 + row as f32 * 30.0;
        while x < x1 - 22.0 {
            let w = rng.uniform_f32(15.0, 20.0);
            let pts = cell_pts(x, yb, w, 26.0, 6.0);
            dplc(&mut pm, &pts, 0.9, ink, 0.85);
            for k in 0..2 {
                dfc(&mut pm, x + w * (0.35 + 0.3 * k as f32), yb + 8.0 + 10.0 * k as f32,
                    1.6, ink, 0.65);
            }
            x += w + rng.uniform_f32(1.5, 4.0);
        }
    }
    let mut gy = 196.0;
    while gy < 262.0 {
        let mut gx = x0 + 14.0;
        while gx < x1 - 14.0 {
            let r = rng.uniform_f32(7.5, 14.0);
            let (cxp, cyp) = (gx + rng.uniform_f32(-4.0, 4.0), gy + rng.uniform_f32(-3.0, 3.0));
            dsc(&mut pm, cxp, cyp, r, 0.9, ink, 0.8);
            if rng.bernoulli(0.35) {
                dfc(&mut pm, cxp, cyp, 1.5, ink, 0.6);
            }
            gx += rng.uniform_f32(26.0, 34.0);
        }
        gy += rng.uniform_f32(22.0, 26.0);
    }
    let (va, vb) = ((178.0, 297.0), (422.0, 297.0));
    lens(&mut pm, va.0, va.1, vb.0, vb.1, 21.0, 2.2, ink, 1.0);
    let mut sp: Vec<(f32, f32)> = Vec::new();
    for i in 0..=14 {
        let t = i as f32 / 14.0;
        let xx = va.0 + (vb.0 - va.0) * t;
        let yy = 297.0 + (if i % 2 == 0 { -8.0 } else { 8.0 }) * (1.0 - (t - 0.5) * (t - 0.5) * 2.2);
        sp.push((xx, yy));
    }
    dpl(&mut pm, &sp, 2.2, ink, 1.0);
    for i in 0..7 {
        let t = 0.2 + 0.6 * i as f32 / 6.0;
        dfc(&mut pm, va.0 + (vb.0 - va.0) * t, 305.0, 1.8, muted, 0.8);
    }
    let mut x = x0 + 7.0;
    while x < x1 - 30.0 {
        let w = rng.uniform_f32(28.0, 36.0);
        let pts = cell_pts(x, 336.0, w, 14.0, 5.0);
        dplc(&mut pm, &pts, 0.9, ink, 0.75);
        x += w + rng.uniform_f32(1.0, 3.0);
    }
    let (sx, sy) = (302.0, 382.0);
    lens(&mut pm, sx - 18.0, sy - 7.0, sx + 18.0, sy - 7.0, 6.5, 1.8, ink, 1.0);
    lens(&mut pm, sx - 18.0, sy + 7.0, sx + 18.0, sy + 7.0, 6.5, 1.8, ink, 1.0);
    dl(&mut pm, sx - 13.0, sy, sx + 13.0, sy, 2.6, acc, 0.85);
    for k in 0..3 {
        dsc(&mut pm, sx, 412.0, 20.0 - k as f32 * 4.0, 0.9, muted, 0.5);
    }
    lens(&mut pm, 142.0, 382.0, 178.0, 382.0, 4.0, 1.8, ink, 1.0);
    lens(&mut pm, 452.0, 382.0, 488.0, 382.0, 3.2, 1.8, ink, 1.0);
    dl(&mut pm, 42.0, 80.0, 42.0, 392.0, 1.0, muted, 0.7);
    for &yy in &[80.0f32, 100.0, 137.0, 229.0, 297.0, 343.0, 382.0] {
        dl(&mut pm, 42.0, yy, 36.0, yy, 0.9, muted, 0.8);
        dfc(&mut pm, 39.0, yy, 1.2, muted, 0.8);
    }
    leader(&mut pm, 422.0, 297.0, 548.0, 297.0, muted);
    leader(&mut pm, 488.0, 382.0, 548.0, 382.0, muted);
    leader(&mut pm, 302.0, 389.0, 302.0, 452.0, muted);
    scale_bar(&mut pm, 82.0, 478.0, 62.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 8. flower_dissection
// ---------------------------------------------------------------------------

fn flower_dissection(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let bx = 300.0 + rng.uniform_f32(-8.0, 8.0);
    let by = 330.0 + rng.uniform_f32(-10.0, 10.0);
    let n_pet = rng.int(6, 9) as i32;
    let spread = rng.uniform_f32(1.15, 1.5);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;

    for g in 0..2 {
        let a = -FRAC_PI_2 + spread * (0.5 - g as f32) * 0.55;
        let (tx, ty) = pol(bx, by, rng.uniform_f32(150.0, 175.0), a);
        lens(&mut pm, bx, by, tx, ty, 26.0, 1.0, muted, 0.35);
    }
    let mut tips: Vec<(f32, f32)> = Vec::new();
    for i in 0..n_pet {
        let t = i as f32 / (n_pet - 1) as f32;
        let a = -FRAC_PI_2 + (t - 0.5) * spread + rng.uniform_f32(-0.03, 0.03);
        let len = rng.uniform_f32(172.0, 232.0);
        let hw = rng.uniform_f32(23.0, 35.0);
        let (tx, ty) = pol(bx, by, len, a);
        lens(&mut pm, bx, by, tx, ty, hw, 2.2, ink, 1.0);
        let (mvx, mvy) = pol(bx, by, len * 0.92, a);
        dl(&mut pm, bx, by, mvx, mvy, 0.8, muted, 0.7);
        for k in 1..4 {
            let s = 0.22 + 0.2 * k as f32;
            let p0 = pol(bx, by, len * s, a);
            let p1 = pol(p0.0, p0.1, hw * 0.8, a - 0.85);
            let p2 = pol(p0.0, p0.1, hw * 0.8, a + 0.85);
            dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 0.7, muted, 0.55);
            dl(&mut pm, p0.0, p0.1, p2.0, p2.1, 0.7, muted, 0.55);
        }
        tips.push((tx, ty));
    }
    for k in 0..3 {
        let a = FRAC_PI_2 + (k as f32 - 1.0) * 0.42 + rng.uniform_f32(-0.05, 0.05);
        let len = rng.uniform_f32(58.0, 86.0);
        let (tx, ty) = pol(bx, by, len, a);
        lens(&mut pm, bx, by, tx, ty, 11.0, 1.6, muted, 0.9);
    }
    let n_st = rng.int(4, 6) as i32;
    for i in 0..n_st {
        let a = -FRAC_PI_2 + (i as f32 - (n_st - 1) as f32 / 2.0) * 0.62 + rng.uniform_f32(-0.04, 0.04);
        let len = rng.uniform_f32(92.0, 132.0);
        let (tx, ty) = pol(bx, by, len, a);
        dl(&mut pm, bx, by - 4.0, tx, ty, 1.4, ink, 1.0);
        let pts = cell_pts(tx - 7.0, ty - 3.2, 14.0, 6.4, 2.6);
        let cc = if i % 3 == 0 { acc } else { ink };
        dplc(&mut pm, &pts, 1.2, cc, 0.95);
        dfc(&mut pm, tx, ty, 1.6, cc, 0.9);
    }
    dfc(&mut pm, bx, by, 15.0, ink, 0.10);
    dsc(&mut pm, bx, by, 15.0, 1.8, ink, 1.0);
    for _ in 0..4 {
        let a = rng.uniform_f32(0.0, TAU);
        let p = pol(bx, by, 7.0 * rng.f64().sqrt() as f32, a);
        dfc(&mut pm, p.0, p.1, 1.5, ink, 0.7);
    }
    dl(&mut pm, bx, by - 15.0, bx, by - 148.0, 1.6, ink, 1.0);
    for k in 0..3 {
        let a = -FRAC_PI_2 + (k as f32 - 1.0) * 0.5;
        let p = pol(bx, by - 148.0, 8.0, a);
        dsc(&mut pm, p.0, p.1, 4.2, 1.4, ink, 1.0);
    }
    leader(&mut pm, tips[0].0, tips[0].1, 46.0, 120.0, muted);
    leader(&mut pm, tips[n_pet as usize - 1].0, tips[n_pet as usize - 1].1, 554.0, 128.0, muted);
    leader(&mut pm, bx, by - 156.0, bx, 84.0, muted);
    leader(&mut pm, bx + 12.0, by + 70.0, 554.0, 468.0, muted);
    scale_bar(&mut pm, 70.0, 512.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 9. mushroom
// ---------------------------------------------------------------------------

fn mushroom(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 244.0 + rng.uniform_f32(-10.0, 10.0);
    let cap_y = 260.0 + rng.uniform_f32(-8.0, 8.0);
    let hw = rng.uniform_f32(136.0, 154.0);
    let dome_h = rng.uniform_f32(116.0, 132.0);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;

    dq(&mut pm, cx + hw, cap_y, cx - hw, cap_y, dome_h * 2.0 / (2.0 * hw), 4.2, ink, 1.0);
    dq(&mut pm, cx + hw * 0.94, cap_y - 2.0, cx - hw * 0.94, cap_y - 2.0,
       (dome_h - 9.0) * 2.0 / (2.0 * hw * 0.94), 1.2, ink, 0.55);
    // cap-flesh stipple between the skin and the outline
    for _ in 0..60 {
        let t = rng.uniform_f32(0.08, 0.92);
        let xx = cx - hw * 0.9 + 2.0 * hw * 0.9 * t;
        let yy = cap_y - 8.0 - 92.0 * 4.0 * t * (1.0 - t) * 0.9;
        dfc(&mut pm, xx, yy, 1.6, ink, 0.4);
    }
    let n_g = rng.int(26, 32) as i32;
    for i in 0..n_g {
        let t = (i as f32 + 0.5) / n_g as f32;
        let gx = cx - hw + 2.0 * hw * t;
        let gy = cap_y + 27.0 * 4.0 * t * (1.0 - t);
        let c = lerp(ink, muted, (t * 0.7) as f64);
        dl(&mut pm, gx, cap_y - 1.0, gx, gy, 1.4, c, 1.0);
    }
    dq(&mut pm, cx - hw, cap_y, cx + hw, cap_y, 27.0 * 2.0 / (2.0 * hw), 1.4, ink, 0.75);
    dl(&mut pm, cx - 13.0, cap_y + 24.0, cx - 11.0, cap_y + 172.0, 3.2, ink, 1.0);
    dl(&mut pm, cx + 13.0, cap_y + 24.0, cx + 11.0, cap_y + 172.0, 3.2, ink, 1.0);
    lens(&mut pm, cx - 33.0, cap_y + 62.0, cx + 33.0, cap_y + 62.0, 9.0, 2.0, ink, 1.0);
    for _ in 0..9 {
        let t = rng.uniform_f32(0.1, 0.9);
        let s = if rng.bernoulli(0.5) { -1.0 } else { 1.0 };
        dfc(&mut pm, cx + s * 11.5, cap_y + 30.0 + 136.0 * t, 1.8, muted, 0.8);
    }
    let py = 474.0 + rng.uniform_f32(-6.0, 6.0);
    let prx = rng.uniform_f32(116.0, 138.0);
    let pry = rng.uniform_f32(38.0, 50.0);
    // print wash + radial rays of spore dots
    dfc(&mut pm, cx, py, prx * 0.95, ink, 0.06);
    let n_r = rng.int(24, 28) as i32;
    for i in 0..n_r {
        let a = TAU * i as f32 / n_r as f32;
        let ex = prx * a.cos();
        let ey = pry * a.sin();
        dl(&mut pm, cx + ex * 0.14, py + ey * 0.14, cx + ex * 0.94, py + ey * 0.94, 0.9, ink, 0.35);
        let n_d = rng.int(5, 8) as i32;
        for k in 1..=n_d {
            let t = k as f32 / n_d as f32;
            let dd = 0.18 + 0.76 * t;
            dfc(&mut pm, cx + ex * dd, py + ey * dd, 2.7 - 1.2 * t,
                if k % 3 == 0 { acc } else { ink }, if k % 3 == 0 { 0.75 } else { 0.85 });
        }
    }
    let (lx, ly) = (466.0, 168.0);
    dsc(&mut pm, lx, ly, 60.0, 2.6, ink, 1.0);
    for b in 0..3 {
        let bxp = lx - 26.0 + b as f32 * 26.0 + rng.uniform_f32(-3.0, 3.0);
        let byp = ly + 20.0;
        dl(&mut pm, bxp, byp, bxp, byp - 26.0, 2.0, ink, 1.0);
        dsc(&mut pm, bxp, byp - 30.0, 6.5, 1.6, ink, 1.0);
        for s in 0..4 {
            let a = -FRAC_PI_2 + (s as f32 - 1.5) * 0.45;
            let t0 = pol(bxp, byp - 30.0, 7.0, a);
            let t1 = pol(bxp, byp - 30.0, 12.0, a);
            dl(&mut pm, t0.0, t0.1, t1.0, t1.1, 0.8, ink, 0.7);
            if s == 0 && b == 1 {
                dfc(&mut pm, t1.0, t1.1, 2.2, acc, 0.95);
            } else {
                dfc(&mut pm, t1.0, t1.1, 1.5, ink, 0.8);
            }
        }
    }
    leader(&mut pm, lx - 54.0, ly + 22.0, 348.0, 236.0, muted);
    leader(&mut pm, cx + prx * 0.7, py + 12.0, 556.0, 520.0, muted);
    leader(&mut pm, cx - hw, cap_y - 40.0, 52.0, 110.0, muted);
    scale_bar(&mut pm, 66.0, 542.0, 60.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 10. honeycomb_nurse
// ---------------------------------------------------------------------------

fn honeycomb_nurse(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let a = rng.uniform_f32(22.0, 25.5);
    let field = fbm(rng, 44, 3, 5);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;

    let twig: Vec<(f32, f32)> = (0..=10)
        .map(|i| {
            let x = 110.0 + 380.0 * i as f32 / 10.0;
            (x, 72.0 + 6.0 * (x / 90.0).sin() + rng.uniform_f32(-1.5, 1.5))
        })
        .collect();
    dpl(&mut pm, &twig, 3.0, muted, 0.95);

    let dx = 3.0f32.sqrt() * a;
    let dy = 1.5 * a;
    let mut cells: Vec<(f32, f32, f32)> = Vec::new();
    let mut row = 0;
    let mut y = 96.0;
    while y < 506.0 {
        let off = if row % 2 == 0 { 0.0 } else { dx / 2.0 };
        let mut x = 62.0 + off;
        while x < 538.0 {
            let d = ((x - 300.0) * (x - 300.0) + (y - 300.0) * (y - 300.0)).sqrt() / 232.0;
            let v = sample_bilinear(&field, 44, 44, x / 600.0 * 43.0, y / 600.0 * 43.0) - d * 0.5;
            cells.push((x, y, v));
            x += dx;
        }
        y += dy;
        row += 1;
    }
    let vals: Vec<f32> = cells.iter().map(|c| c.2).collect();
    let q = quantile(&vals, 0.30);
    let mut queen: (f32, f32) = (300.0, 200.0);
    for &(x, y, v) in &cells {
        if v <= q {
            continue;
        }
        let pts: Vec<(f32, f32)> = (0..6)
            .map(|k| pol(x, y, a, TAU * k as f32 / 6.0 + TAU / 12.0))
            .collect();
        dplc(&mut pm, &pts, 1.4, ink, 1.0);
        let r0 = rng.f64();
        if r0 < 0.20 {
            let cpts: Vec<(f32, f32)> = (0..6)
                .map(|k| pol(x, y, a * 0.45, 0.5 + 4.4 * k as f32 / 5.0))
                .collect();
            dpl(&mut pm, &cpts, 2.6, ink, 0.95);
            let hd = pol(x, y, a * 0.45, 4.9);
            dfc(&mut pm, hd.0, hd.1, 2.4, ink, 1.0);
        } else if r0 < 0.30 {
            dfc(&mut pm, x, y, a * 0.7, acc, 0.24);
            dfc(&mut pm, x, y, a * 0.42, acc, 0.24);
        } else if r0 < 0.42 {
            dfc(&mut pm, x, y + a * 0.1, a * 0.56, acc, 0.13);
        }
        if y > queen.1 {
            queen = (x, y);
        }
    }
    let (qx, qy) = queen;
    dq(&mut pm, qx - 8.0, qy + a * 0.7, qx - 2.0, qy + a * 0.7 + 36.0, 0.5, 2.0, ink, 1.0);
    dq(&mut pm, qx + 8.0, qy + a * 0.7, qx + 2.0, qy + a * 0.7 + 36.0, -0.5, 2.0, ink, 1.0);
    dl(&mut pm, qx - 8.0, qy + a * 0.7, qx + 8.0, qy + a * 0.7, 1.8, ink, 1.0);
    for k in 0..3 {
        dfc(&mut pm, qx - 4.0 + k as f32 * 4.0, qy + a * 0.7 + 20.0, 1.4, muted, 0.8);
    }
    leader(&mut pm, qx + 6.0, qy + a * 0.7 + 30.0, 548.0, 536.0, muted);
    leader(&mut pm, 470.0, 72.0, 552.0, 84.0, muted);
    scale_bar(&mut pm, 62.0, 540.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 11. butterfly
// ---------------------------------------------------------------------------

fn butterfly(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0;
    let cy = 268.0 + rng.uniform_f32(-10.0, 10.0);
    let span = rng.uniform_f32(0.92, 1.04);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let scale_c = lerp(ink, muted, 0.25);

    dfc(&mut pm, cx, cy - 118.0, 7.0, ink, 1.0);
    for s in [-1.0f32, 1.0] {
        let a0 = (cx + s * 5.0, cy - 122.0);
        let a1 = (cx + s * 52.0 + rng.uniform_f32(-6.0, 6.0), cy - 158.0);
        dq(&mut pm, a0.0, a0.1, a1.0, a1.1, 0.22 * s, 1.4, ink, 1.0);
        dfc(&mut pm, a1.0, a1.1, 2.4, ink, 1.0);
    }
    let th = cell_pts(cx - 9.0, cy - 112.0, 18.0, 42.0, 8.0);
    dplc(&mut pm, &th, 1.8, ink, 1.0);
    for s in [-1.0f32, 1.0] {
        dq(&mut pm, cx + s * 7.0, cy - 72.0, cx + s * 6.0, cy + 128.0, 0.14 * s, 2.0, ink, 1.0);
    }
    lens(&mut pm, cx - 4.0, cy + 128.0, cx + 4.0, cy + 128.0, 5.0, 1.4, ink, 1.0);

    for side in [-1.0f32, 1.0] {
        let s = span * rng.uniform_f32(0.97, 1.03);
        let b = (cx + side * 10.0, cy - 76.0);
        let apex = (cx + side * 198.0 * s, cy - 150.0 + rng.uniform_f32(-12.0, 12.0));
        let trail = (cx + side * 160.0 * s, cy + 6.0 + rng.uniform_f32(-10.0, 10.0));
        let hb = (cx + side * 9.0, cy - 28.0);
        let outer = (cx + side * 152.0 * s, cy + 94.0 + rng.uniform_f32(-10.0, 10.0));
        let inner = (cx + side * 46.0, cy + 126.0);
        dq(&mut pm, b.0, b.1, apex.0, apex.1, 0.16 * side, 2.6, ink, 1.0);
        dq(&mut pm, apex.0, apex.1, trail.0, trail.1, 0.2 * side, 2.6, ink, 1.0);
        dq(&mut pm, trail.0, trail.1, b.0, b.1, 0.14, 2.6, ink, 1.0);
        dq(&mut pm, hb.0, hb.1, outer.0, outer.1, 0.2 * side, 2.4, ink, 1.0);
        dq(&mut pm, outer.0, outer.1, inner.0, inner.1, 0.16, 2.4, ink, 1.0);
        dq(&mut pm, inner.0, inner.1, hb.0, hb.1, 0.12, 2.4, ink, 1.0);
        for k in 0..4 {
            let t = 0.1 + 0.8 * k as f32 / 3.0;
            let tx = apex.0 + (trail.0 - apex.0) * t;
            let ty = apex.1 + (trail.1 - apex.1) * t;
            dq(&mut pm, b.0, b.1, tx, ty, 0.1 * side, 1.5, ink, 0.9);
            let m = ((b.0 + tx) / 2.0, (b.1 + ty) / 2.0);
            dq(&mut pm, m.0, m.1, m.0 + (tx - m.0) * 0.4, m.1 + (ty - m.1) * 0.4 + 14.0, 0.1 * side, 0.8, ink, 0.5);
            dq(&mut pm, m.0, m.1, m.0 + (tx - m.0) * 0.4, m.1 + (ty - m.1) * 0.4 - 14.0, 0.1 * side, 0.8, ink, 0.5);
        }
        for k in 0..3 {
            let t = 0.15 + 0.7 * k as f32 / 2.0;
            let tx = hb.0 + (outer.0 - hb.0) * t;
            let ty = hb.1 + (outer.1 - hb.1) * t;
            dq(&mut pm, hb.0, hb.1, tx, ty, 0.1 * side, 1.4, ink, 0.9);
        }
        let anchor = (cx + side * 60.0, cy - 20.0);
        let m1 = quad_edge_points(apex.0, apex.1, trail.0, trail.1, 0.2 * side, 22);
        let m2 = quad_edge_points(trail.0, trail.1, b.0, b.1, 0.14, 22);
        let mut margin: Vec<(f32, f32)> = m1.clone();
        margin.extend(m2.iter().cloned());
        for row in 0..3 {
            let k = 1.0 - (7.0 + row as f32 * 8.0) / 170.0;
            let off: Vec<(f32, f32)> = margin
                .iter()
                .map(|&(x, y)| (anchor.0 + (x - anchor.0) * k, anchor.1 + (y - anchor.1) * k))
                .collect();
            for i in 0..off.len() - 1 {
                if i % 3 == 2 {
                    continue;
                }
                dl(&mut pm, off[i].0, off[i].1, off[i + 1].0, off[i + 1].1, 0.75, scale_c, 0.5);
            }
        }
        for k in 0..4 {
            let t = 0.15 + 0.7 * k as f32 / 3.0;
            let px = hb.0 + (outer.0 - hb.0) * t * 1.06;
            let py = hb.1 + (outer.1 - hb.1) * t * 1.06;
            dfc(&mut pm, px, py, 2.4, acc, 0.9);
        }
    }
    leader(&mut pm, cx + 200.0, cy - 120.0, 556.0, 96.0, muted);
    scale_bar(&mut pm, 66.0, 544.0, 60.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 12. egg_field
// ---------------------------------------------------------------------------

fn egg_field(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = rng.int(10, 13) as i32;
    let rot = rng.uniform_f32(0.0, TAU);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let hatching = n - 1;

    for i in 0..n {
        let a = rot + i as f32 * 2.4 + rng.uniform_f32(-0.15, 0.15);
        let r = 22.0 + i as f32 * 11.8;
        let (ex, ey) = pol(300.0, 292.0, r, a);
        let s = 25.0 + i as f32 * 4.0;
        let hw = s * rng.uniform_f32(0.40, 0.49);
        let tilt = a + FRAC_PI_2 + rng.uniform_f32(-0.28, 0.28);
        let tip = pol(ex, ey, s, tilt);
        let base = pol(ex, ey, -s * 0.92, tilt);
        dfc(&mut pm, ex, ey, s * 0.62, ink, 0.10);
        lens(&mut pm, base.0, base.1, tip.0, tip.1, hw, 2.7, ink, 1.0);
        let ns = 3 + (i % 4);
        for _ in 0..ns {
            let p = pol(ex, ey, s * (0.1 + 0.5 * rng.f64() as f32), tilt + PI + rng.uniform_f32(-0.5, 0.5));
            dfc(&mut pm, p.0, p.1, 1.2, ink, 0.6);
        }
        if i == hatching {
            let c = pol(ex, ey, s * 0.34, tilt);
            let perp = tilt + FRAC_PI_2;
            let mut pts: Vec<(f32, f32)> = Vec::new();
            for k in 0..6 {
                let t = k as f32 / 5.0;
                let off = (t - 0.5) * 2.0 * hw * 0.9;
                let alt = if k % 2 == 0 { 3.0 } else { -3.0 };
                let q = pol(c.0, c.1, off, perp);
                pts.push(pol(q.0, q.1, alt, tilt));
            }
            dpl(&mut pm, &pts, 1.9, ink, 1.0);
            dfc(&mut pm, c.0, c.1, 3.4, acc, 0.95);
        }
    }
    for k in 0..4 {
        let y = 466.0 + k as f32 * 14.0;
        dq(&mut pm, 158.0 - k as f32 * 14.0, y, 442.0 + k as f32 * 14.0, y,
           -0.12 - 0.05 * k as f32, 2.6, muted, 0.85);
    }
    for _ in 0..10 {
        let x = rng.uniform_f32(190.0, 410.0);
        let y = rng.uniform_f32(460.0, 498.0);
        dl(&mut pm, x, y, x + rng.uniform_f32(-46.0, 46.0), y + rng.uniform_f32(-8.0, 8.0), 1.2, muted, 0.7);
    }
    leader(&mut pm, 396.0, 352.0, 556.0, 150.0, muted);
    leader(&mut pm, 200.0, 332.0, 48.0, 120.0, muted);
    scale_bar(&mut pm, 68.0, 544.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 13. polyp
// ---------------------------------------------------------------------------

fn polyp(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0 + rng.uniform_f32(-6.0, 6.0);
    let cy = 282.0 + rng.uniform_f32(-8.0, 8.0);
    let rd = rng.uniform_f32(60.0, 70.0);
    let n_t = rng.int(22, 31) as i32;
    let rot = rng.uniform_f32(0.0, TAU);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;

    let acc_i = rng.below(n_t as usize) as i32;
    for i in 0..n_t {
        let a = rot + TAU * i as f32 / n_t as f32 + rng.uniform_f32(-0.04, 0.04);
        let long = if i % 2 == 0 { rng.uniform_f32(94.0, 128.0) } else { rng.uniform_f32(56.0, 86.0) };
        let b = pol(cx, cy, rd + 3.0, a);
        let e = pol(cx, cy, rd + 3.0 + long, a + rng.uniform_f32(-0.12, 0.12));
        let bulge = rng.uniform_f32(6.0, 13.0);
        let len = ((e.0 - b.0) * (e.0 - b.0) + (e.1 - b.1) * (e.1 - b.1)).sqrt().max(1.0);
        let radq = 2.0 * bulge / len * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let m = ((b.0 + e.0) / 2.0, (b.1 + e.1) / 2.0);
        if i == acc_i {
            dq(&mut pm, b.0, b.1, m.0, m.1, radq, 3.2, acc, 1.0);
            dq(&mut pm, m.0, m.1, e.0, e.1, radq, 1.8, acc, 1.0);
            dfc(&mut pm, e.0, e.1, 2.6, acc, 1.0);
        } else {
            dq(&mut pm, b.0, b.1, m.0, m.1, radq, 3.2, ink, 1.0);
            dq(&mut pm, m.0, m.1, e.0, e.1, radq, 1.7, ink, 1.0);
            dfc(&mut pm, e.0, e.1, 2.0, ink, 1.0);
        }
    }
    dsc(&mut pm, cx, cy, rd, 2.6, ink, 1.0);
    lens(&mut pm, cx - 16.0, cy, cx + 16.0, cy, 5.0, 2.0, acc, 1.0);
    for i in 0..10 {
        let a = rot + TAU * (i as f32 + 0.5) / 10.0;
        let p0 = pol(cx, cy, rd - 4.0, a);
        let p1 = pol(cx, cy, 25.0, a);
        dq(&mut pm, p0.0, p0.1, p1.0, p1.1, 0.06, 1.2, ink, 0.8);
    }
    for i in 0..12 {
        let a = rot + TAU * i as f32 / 12.0;
        let p0 = pol(cx, cy, 27.0, a);
        let p1 = pol(cx, cy, 44.0, a + 0.25);
        dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 0.9, muted, 0.8);
    }
    dsc(&mut pm, cx, cy, 9.0, 1.4, ink, 1.0);
    let c0 = pol(cx, cy, rd, PI * 0.63);
    let c1 = pol(cx, cy, rd, PI * 0.37);
    let col_end = cy + rd + 128.0;
    dq(&mut pm, c0.0, c0.1, cx - 26.0, col_end, 0.1, 3.0, ink, 1.0);
    dq(&mut pm, c1.0, c1.1, cx + 26.0, col_end, -0.1, 3.0, ink, 1.0);
    for _ in 0..10 {
        let t = rng.uniform_f32(0.1, 0.9);
        let s = if rng.bernoulli(0.5) { -1.0 } else { 1.0 };
        let xx = cx + s * (18.0 + 6.0 * (1.0 - t));
        dfc(&mut pm, xx, c0.1 + (col_end - c0.1) * t, 1.8, muted, 0.85);
    }
    lens(&mut pm, cx - 56.0, col_end + 16.0, cx + 56.0, col_end + 16.0, 12.0, 2.4, ink, 1.0);
    for s in [-1.0f32, 1.0] {
        for k in 0..2 {
            let a = FRAC_PI_2 - 0.5 - k as f32 * 0.4 + s * 0.1;
            let p0 = pol(cx + s * 30.0, col_end + 18.0, 4.0, a);
            let p1 = pol(cx + s * 30.0, col_end + 18.0, 26.0 + k as f32 * 8.0, a);
            dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 1.4, muted, 0.8);
        }
    }
    leader(&mut pm, pol(cx, cy, rd + 60.0, rot + 1.2).0, pol(cx, cy, rd + 60.0, rot + 1.2).1,
           556.0, 120.0, muted);
    leader(&mut pm, pol(cx, cy, rd + 50.0, rot + 3.6).0, pol(cx, cy, rd + 50.0, rot + 3.6).1,
           52.0, 130.0, muted);
    scale_bar(&mut pm, 64.0, 542.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 14. amoeba
// ---------------------------------------------------------------------------

fn amoeba(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let y0 = 268.0 + rng.uniform_f32(-10.0, 10.0);
    let xs = [100.0, 228.0, 356.0, 484.0];
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let p1 = rng.uniform_f32(0.0, TAU);
    let p2 = rng.uniform_f32(0.0, TAU);

    for (si, &bx0) in xs.iter().enumerate() {
        let bx = bx0 + rng.uniform_f32(-8.0, 8.0);
        let by = y0 + rng.uniform_f32(-6.0, 6.0);
        let r = [60.0, 68.0, 82.0, 64.0][si] + rng.uniform_f32(-3.0, 3.0);
        let ps: Vec<f32> = match si {
            0 => vec![rng.uniform_f32(-0.4, 0.4)],
            1 => vec![-0.45 + rng.uniform_f32(-0.1, 0.1), 0.55 + rng.uniform_f32(-0.1, 0.1)],
            2 => vec![-0.6 + rng.uniform_f32(-0.08, 0.08), 0.15, 0.75 + rng.uniform_f32(-0.08, 0.08)],
            _ => vec![rng.uniform_f32(-0.3, 0.3)],
        };
        let stretch = if si == 2 { 1.26 } else { 1.0 };
        dfc(&mut pm, bx, by, r * 0.92, ink, 0.06);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for k in 0..=56 {
            let a = TAU * k as f32 / 56.0;
            let wob = 1.0 + 0.05 * (3.0 * a + p1).sin() + 0.04 * (5.0 * a + p2).sin();
            let mut boost = 1.0f32;
            for &pa in &ps {
                let d = angd(a, pa);
                boost += 0.5 * (-(d * d) / (2.0 * 0.30 * 0.30)).exp();
            }
            if si == 3 {
                let d = angd(a, PI);
                boost += 0.26 * (-(d * d) / (2.0 * 0.22 * 0.22)).exp();
            }
            let p = pol(bx, by, r * wob * boost.min(1.9), a);
            pts.push((bx + (p.0 - bx) * stretch, p.1));
        }
        dplc(&mut pm, &pts, 2.4, ink, 1.0);
        let (nx, ny) = pol(bx, by, r * 0.3, ps[0] + 2.6);
        dsc(&mut pm, nx, ny, 9.5, 1.5, ink, 1.0);
        dfc(&mut pm, nx, ny, 3.2, ink, 0.9);
        let v1 = pol(bx, by, r * 0.45, ps[0] - 1.9);
        if si == 2 {
            dsc(&mut pm, v1.0, v1.1, 5.5, 1.6, acc, 1.0);
        } else {
            dsc(&mut pm, v1.0, v1.1, 4.6, 1.2, ink, 0.8);
        }
        let v2 = pol(bx, by, r * 0.5, ps[0] + 1.4);
        dsc(&mut pm, v2.0, v2.1, 3.4, 1.0, muted, 0.9);
        for _ in 0..26 {
            let a = rng.uniform_f32(0.0, TAU);
            let rr = r * 0.7 * rng.f64().sqrt() as f32;
            let p = pol(bx, by, rr, a);
            dfc(&mut pm, p.0, p.1, 1.3, ink, 0.28);
        }
    }
    for i in 0..3 {
        let mx = (xs[i] + xs[i + 1]) / 2.0 + rng.uniform_f32(-6.0, 6.0);
        chevron(&mut pm, mx, y0 - 34.0, 0.0, 12.0, 2.2, muted, 0.9);
    }
    let ty = y0 + 150.0;
    let mut x = 66.0;
    while x < 534.0 {
        dl(&mut pm, x, ty, x + 30.0, ty, 1.0, muted, 0.6);
        x += 42.0;
    }
    for &bx in &xs {
        dl(&mut pm, bx, ty - 5.0, bx, ty + 5.0, 1.0, muted, 0.8);
        dfc(&mut pm, bx, ty, 1.6, ink, 1.0);
    }
    leader(&mut pm, xs[2] + 40.0, y0 + 20.0, 548.0, 420.0, muted);
    leader(&mut pm, xs[0] - 30.0, y0 - 20.0, 52.0, 150.0, muted);
    scale_bar(&mut pm, 70.0, 500.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 15. nodule
// ---------------------------------------------------------------------------

fn nodule(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let ph = rng.uniform_f32(0.0, TAU);
    let rp: Vec<(f32, f32)> = (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            (64.0 + 470.0 * t, 322.0 - 74.0 * t + 24.0 * (t * 3.1 + ph).sin())
        })
        .collect();
    for i in 0..8 {
        let w = 7.5 - 5.0 * i as f32 / 7.0;
        dl(&mut pm, rp[i * 3].0, rp[i * 3].1, rp[i * 3 + 3].0, rp[i * 3 + 3].1, w, ink, 1.0);
    }
    let root_at = |t: f32| -> (f32, f32) {
        let f = (t * 24.0).clamp(0.0, 24.0);
        let i = f.floor() as usize;
        let u = f - i as f32;
        let (a, b) = (rp[i.min(23)], rp[(i + 1).min(24)]);
        (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
    };
    for _ in 0..26 {
        let t = rng.uniform_f32(0.15, 0.72);
        let p = root_at(t);
        let hl = rng.uniform_f32(10.0, 18.0);
        dl(&mut pm, p.0, p.1 - 3.0, p.0 - hl * 0.5, p.1 - hl, 0.7, muted, 0.65);
    }
    for _ in 0..3 {
        let t = rng.uniform_f32(0.25, 0.8);
        let p = root_at(t);
        let a = rng.uniform_f32(0.5, 1.1);
        let e = (p.0 + 62.0 * a.cos(), p.1 + 52.0 * a.sin());
        dl(&mut pm, p.0, p.1, e.0, e.1, 1.6, ink, 0.95);
        dfc(&mut pm, e.0, e.1, 1.8, ink, 0.95);
    }
    let n_nod = rng.int(5, 7) as i32;
    for j in 0..n_nod {
        let t = 0.12 + 0.76 * (j as f32 + 0.5) / n_nod as f32 + rng.uniform_f32(-0.05, 0.05);
        let p = root_at(t);
        let r = rng.uniform_f32(18.0, 38.0);
        let below = if j % 2 == 0 { 1.0 } else { -1.0 };
        let c = (p.0 + rng.uniform_f32(-6.0, 6.0), p.1 + below * (r * 0.55 + 6.0));
        dl(&mut pm, p.0, p.1, c.0, c.1, 1.6, ink, 0.9);
        if j < 2 {
            let pts: Vec<(f32, f32)> = (0..=9)
                .map(|k| pol(c.0, c.1, r, -PI * 0.15 + PI * 1.3 * k as f32 / 9.0))
                .collect();
            dpl(&mut pm, &pts, 2.4, ink, 1.0);
            dsc(&mut pm, c.0, c.1, r * 0.78, 0.9, muted, 0.6);
            for _ in 0..30 {
                let a = rng.uniform_f32(0.0, TAU);
                let rr = r * 0.66 * rng.f64().sqrt() as f32;
                let q = pol(c.0, c.1, rr, a);
                if rng.bernoulli(0.6) {
                    let e = pol(q.0, q.1, rng.uniform_f32(3.0, 5.0), rng.uniform_f32(0.0, TAU));
                    dl(&mut pm, q.0, q.1, e.0, e.1, 2.0, ink, 0.9);
                } else {
                    dfc(&mut pm, q.0, q.1, 1.5, ink, 0.9);
                }
            }
        } else {
            dsc(&mut pm, c.0, c.1, r, 2.4, ink, 1.0);
            dfc(&mut pm, c.0, c.1, r * 0.12, ink, 0.9);
            for k in 0..4 {
                let a = TAU * k as f32 / 4.0 + 0.4;
                let q = pol(c.0, c.1, r * 0.62, a);
                dfc(&mut pm, q.0, q.1, 1.4, muted, 0.7);
            }
        }
    }
    let (lx, ly) = (438.0 + rng.uniform_f32(-8.0, 8.0), 424.0 + rng.uniform_f32(-8.0, 8.0));
    dsc(&mut pm, lx, ly, 82.0, 3.0, ink, 1.0);
    for _ in 0..46 {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = 60.0 * rng.f64().sqrt() as f32;
        let q = pol(lx, ly, rr, a);
        let e = pol(q.0, q.1, rng.uniform_f32(4.0, 7.0), rng.uniform_f32(0.0, TAU));
        dl(&mut pm, q.0, q.1, e.0, e.1, 2.4, ink, 0.92);
    }
    for _ in 0..5 {
        let a = rng.uniform_f32(0.0, TAU);
        let q = pol(lx, ly, rng.uniform_f32(20.0, 55.0), a);
        dfc(&mut pm, q.0, q.1, 3.0, acc, 0.85);
    }
    let h0 = pol(lx, ly, 82.0, PI * 0.75);
    let h1 = pol(lx, ly, 118.0, PI * 0.75);
    dl(&mut pm, h0.0, h0.1, h1.0, h1.1, 3.6, ink, 1.0);
    leader(&mut pm, lx - 70.0, ly - 40.0, 552.0, 208.0, muted);
    leader(&mut pm, 130.0, 410.0, 52.0, 470.0, muted);
    scale_bar(&mut pm, 66.0, 544.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 16. stomata
// ---------------------------------------------------------------------------

fn stomata(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cols = 8;
    let rows = 7;
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let (gx0, gx1, gy0, gy1) = (78.0, 522.0, 100.0, 498.0);

    for r in 0..rows {
        for c in 0..cols {
            let x = gx0 + (gx1 - gx0) * c as f32 / (cols - 1) as f32 + rng.uniform_f32(-9.0, 9.0);
            let y = gy0 + (gy1 - gy0) * r as f32 / (rows - 1) as f32 + rng.uniform_f32(-9.0, 9.0);
            if (x - 300.0) * (x - 300.0) + (y - 300.0) * (y - 300.0) < 68.0 * 68.0 {
                continue;
            }
            let nv = rng.int(5, 7) as i32;
            let pts: Vec<(f32, f32)> = (0..nv)
                .map(|k| {
                    let rr = rng.uniform_f32(27.0, 38.0);
                    pol(x, y, rr, TAU * k as f32 / nv as f32 + rng.uniform_f32(-0.2, 0.2))
                })
                .collect();
            dplc(&mut pm, &pts, 0.8, muted, 0.35);
        }
    }
    for r in 0..rows {
        for c in 0..cols {
            let x = gx0 + (gx1 - gx0) * c as f32 / (cols - 1) as f32 + rng.uniform_f32(-8.0, 8.0);
            let y = gy0 + (gy1 - gy0) * r as f32 / (rows - 1) as f32 + rng.uniform_f32(-8.0, 8.0);
            if (x - 300.0) * (x - 300.0) + (y - 300.0) * (y - 300.0) < 72.0 * 72.0 {
                continue;
            }
            let th = rng.uniform_f32(0.0, TAU);
            let l = rng.uniform_f32(13.0, 18.0);
            let open = rng.bernoulli(0.62);
            let t1 = pol(x, y, l, th);
            let t2 = pol(x, y, l, th + PI);
            let h = l * if open { 0.34 } else { 0.10 };
            let gap = if open { 3.4 } else { 1.2 };
            let (ox, oy) = pol(0.0, 0.0, gap, th + FRAC_PI_2);
            lens(&mut pm, t1.0 + ox, t1.1 + oy, t2.0 + ox, t2.1 + oy, h, 1.7, ink, 1.0);
            lens(&mut pm, t1.0 - ox, t1.1 - oy, t2.0 - ox, t2.1 - oy, h, 1.7, ink, 1.0);
            if open && rng.bernoulli(0.12) {
                let p0 = pol(x, y, l * 0.5, th);
                let p1 = pol(x, y, -l * 0.5, th);
                dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 2.0, acc, 0.7);
            }
        }
    }
    let hh = rng.uniform_f32(-0.3, 0.3);
    let (t1x, t1y) = pol(300.0, 300.0, 46.0, hh);
    let (t2x, t2y) = pol(300.0, 300.0, 46.0, hh + PI);
    let (ox, oy) = pol(0.0, 0.0, 5.0, hh + FRAC_PI_2);
    lens(&mut pm, t1x + ox, t1y + oy, t2x + ox, t2y + oy, 15.0, 3.2, ink, 1.0);
    lens(&mut pm, t1x - ox, t1y - oy, t2x - ox, t2y - oy, 15.0, 3.2, ink, 1.0);
    for s in [-1.0f32, 1.0] {
        let n = pol(300.0, 300.0 + s * 6.0, 20.0, hh);
        dfc(&mut pm, n.0, n.1, 3.2, ink, 0.9);
    }
    let (p1x, p1y) = pol(300.0, 300.0, 24.0, hh);
    let (p2x, p2y) = pol(300.0, 300.0, 24.0, hh + PI);
    dl(&mut pm, p1x, p1y, p2x, p2y, 3.4, acc, 0.9);
    let pts: Vec<(f32, f32)> = (0..8)
        .map(|k| pol(300.0, 300.0, rng.uniform_f32(64.0, 76.0), TAU * k as f32 / 8.0 + 0.2))
        .collect();
    dplc(&mut pm, &pts, 1.4, muted, 0.8);
    leader(&mut pm, 348.0, 300.0, 556.0, 300.0, muted);
    leader(&mut pm, 252.0, 300.0, 46.0, 300.0, muted);
    scale_bar(&mut pm, 68.0, 544.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 17. trichome
// ---------------------------------------------------------------------------

fn trichome(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = rng.int(84, 100) as i32;
    let rot = rng.uniform_f32(0.0, TAU);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let heroes = [(300.0, 170.0), (256.0, 424.0), (372.0, 410.0)];
    // soup haze: faint dots scattered through the field
    for _ in 0..40 {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = rng.uniform_f32(50.0, 258.0);
        let p = pol(300.0, 296.0, rr, a);
        dfc(&mut pm, p.0, p.1, rng.uniform_f32(1.0, 1.8), muted, 0.30);
    }

    for i in 0..n {
        let t = (i as f32 / n as f32).sqrt();
        let r = 252.0 * t;
        let a = rot + i as f32 * 2.399_96;
        let (x, y) = pol(300.0, 296.0, r, a);
        let near_hero = heroes.iter().any(|&(hx, hy)| {
            (x - hx) * (x - hx) + (y - hy) * (y - hy) < 62.0 * 62.0
        });
        if near_hero || r < 40.0 {
            continue;
        }
        let c = lerp(ink, muted, (0.15 + 0.5 * (r / 252.0)) as f64);
        let base_l = 11.0 + 15.0 * rng.f64() as f32;
        match i % 3 {
            0 => {
                let k = rng.int(8, 11) as i32;
                for j in 0..k {
                    let ja = TAU * j as f32 / k as f32 + rng.uniform_f32(-0.12, 0.12);
                    let l = base_l * rng.uniform_f32(0.75, 1.15);
                    let e = pol(x, y, l, ja);
                    dl(&mut pm, x, y, e.0, e.1, 1.1, c, 0.9);
                }
                dfc(&mut pm, x, y, 2.0, c, 1.0);
            }
            1 => {
                let e = pol(x, y, base_l * 2.0, rot + rng.uniform_f32(0.0, TAU));
                dq(&mut pm, x, y, e.0, e.1, rng.uniform_f32(0.3, 0.55), 1.3, c, 0.95);
                dfc(&mut pm, x, y, 1.6, c, 1.0);
            }
            _ => {
                let a = rng.uniform_f32(0.0, TAU);
                let e = pol(x, y, base_l, a);
                dl(&mut pm, x, y, e.0, e.1, 1.4, c, 0.95);
                dsc(&mut pm, e.0, e.1, 4.0, 1.3, c, 1.0);
                dfc(&mut pm, e.0, e.1, 1.7, c, 1.0);
            }
        }
    }
    for (hi, &(hx, hy)) in heroes.iter().enumerate() {
        let k = rng.int(10, 13) as i32;
        let base_l = if hi == 2 { 30.0 } else { 46.0 };
        if hi == 2 {
            let e = pol(hx, hy, 34.0, -FRAC_PI_2);
            dl(&mut pm, hx, hy, e.0, e.1, 2.2, ink, 1.0);
            dsc(&mut pm, e.0, e.1, 7.5, 2.0, acc, 1.0);
            dfc(&mut pm, e.0, e.1, 3.0, acc, 0.9);
            for j in 0..4 {
                let a = TAU * j as f32 / 4.0 + 0.4;
                let p = pol(e.0, e.1, 13.0, a);
                dfc(&mut pm, p.0, p.1, 1.8, muted, 0.8);
            }
        } else {
            for j in 0..k {
                let a = TAU * j as f32 / k as f32 + rng.uniform_f32(-0.1, 0.1);
                let l = base_l * rng.uniform_f32(0.8, 1.15);
                let e = pol(hx, hy, l, a);
                dl(&mut pm, hx, hy, e.0, e.1, 1.9, ink, 1.0);
                let e2 = pol(hx, hy, l + 6.0, a);
                dfc(&mut pm, e2.0, e2.1, 1.4, muted, 0.9);
            }
            dfc(&mut pm, hx, hy, 3.4, ink, 1.0);
        }
    }
    leader(&mut pm, 300.0, 130.0, 300.0, 70.0, muted);
    leader(&mut pm, 406.0, 380.0, 556.0, 500.0, muted);
    scale_bar(&mut pm, 68.0, 544.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 18. embryo
// ---------------------------------------------------------------------------

fn embryo(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let pole = (300.0, 546.0);
    let rr = 256.0 + rng.uniform_f32(-8.0, 8.0);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let a0 = 145.0f32.to_radians();
    let a1 = 35.0f32.to_radians();

    for k in 0..3 {
        let r = 168.0 + k as f32 * 52.0;
        dsc(&mut pm, pole.0, pole.1, r, 52.0, muted, 0.055);
    }
    let stages: Vec<(f32, f32)> = (0..6)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / 5.0;
            (pole.0 + rr * a.cos(), pole.1 - rr * a.sin())
        })
        .collect();
    dpl(&mut pm, &stages, 1.8, muted, 0.6);
    for &p in &stages {
        let len = ((p.0 - pole.0) * (p.0 - pole.0) + (p.1 - pole.1) * (p.1 - pole.1)).sqrt().max(1.0);
        let u = ((p.0 - pole.0) / len, (p.1 - pole.1) / len);
        dl(&mut pm, pole.0 + u.0 * 52.0, pole.1 + u.1 * 52.0,
           p.0 - u.0 * 20.0, p.1 - u.1 * 20.0, 0.8, muted, 0.4);
    }
    dfc(&mut pm, pole.0, pole.1, 3.0, ink, 1.0);
    dsc(&mut pm, pole.0, pole.1, 9.0, 1.4, ink, 0.9);

    for (i, &(px, py)) in stages.iter().enumerate() {
        let r = 30.0 + i as f32 * 3.4;
        dsc(&mut pm, px, py, r, 2.2, ink, 1.0);
        dsc(&mut pm, px, py, r * 0.82, 0.8, ink, 0.35);
        match i {
            0 => {
                let p1 = pol(px, py, 7.0, 0.6);
                let p2 = pol(px, py, 7.0, 0.6 + PI);
                dfc(&mut pm, p1.0, p1.1, 3.0, ink, 0.95);
                dfc(&mut pm, p2.0, p2.1, 3.0, ink, 0.95);
            }
            1 => {
                dq(&mut pm, px - r * 0.6, py - r * 0.6, px + r * 0.6, py + r * 0.6, 0.18, 2.0, ink, 1.0);
            }
            2 => {
                dq(&mut pm, px - r * 0.65, py, px + r * 0.65, py, 0.15, 1.8, ink, 1.0);
                dq(&mut pm, px, py - r * 0.65, px, py + r * 0.65, 0.15, 1.8, ink, 1.0);
            }
            3 => {
                for k in 0..3 {
                    let a = FRAC_PI_2 * k as f32 / 2.0;
                    let p0 = pol(px, py, r * 0.85, a);
                    let p1 = pol(px, py, r * 0.85, a + PI);
                    dq(&mut pm, p0.0, p0.1, p1.0, p1.1, 0.12, 1.5, ink, 0.95);
                }
            }
            4 => {
                for _ in 0..9 {
                    let a = rng.uniform_f32(0.0, TAU);
                    let q = pol(px, py, r * 0.75 * rng.f64().sqrt() as f32, a);
                    dfc(&mut pm, q.0, q.1, 2.6, ink, 0.9);
                }
                dsc(&mut pm, px, py, r * 0.58, 0.9, ink, 0.45);
            }
            _ => {
                dsc(&mut pm, px, py, r * 0.64, 1.4, ink, 0.9);
                let icm = pol(px, py, r * 0.36, 2.6);
                for k in 0..5 {
                    let q = pol(icm.0, icm.1, 7.0 * (k as f32 / 4.0).sin(), 2.6 + k as f32 * 0.5);
                    dfc(&mut pm, q.0, q.1, 2.8, acc, 0.95);
                }
                let opp = pol(px, py, r * 0.4, 2.6 + PI);
                for k in 0..3 {
                    let q = pol(opp.0, opp.1, 5.0 * k as f32 / 2.0, 0.8 + k as f32);
                    dfc(&mut pm, q.0, q.1, 1.8, ink, 0.55);
                }
            }
        }
        dfc(&mut pm, px, py + r + 10.0, 1.5, muted, 0.9);
    }
    dl(&mut pm, 120.0, 118.0, 480.0, 118.0, 0.9, muted, 0.5);
    leader(&mut pm, stages[2].0, stages[2].1 - 46.0, 250.0, 122.0, muted);
    leader(&mut pm, stages[3].0, stages[3].1 - 46.0, 350.0, 122.0, muted);
    leader(&mut pm, stages[5].0, stages[5].1, 552.0, 420.0, muted);
    leader(&mut pm, stages[0].0, stages[0].1, 52.0, 430.0, muted);
    scale_bar(&mut pm, 72.0, 556.0, 56.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 19. eyespot
// ---------------------------------------------------------------------------

fn eyespot(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0;
    let cy = 292.0 + rng.uniform_f32(-8.0, 8.0);
    let rx = rng.uniform_f32(220.0, 238.0);
    let ry = rng.uniform_f32(166.0, 182.0);
    let tilt = rng.uniform_f32(0.18, 0.42);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let (ct, st) = (tilt.cos(), tilt.sin());

    for row in 0..11 {
        let k = 1.0 - (8.0 + row as f32 * 7.5) / 210.0;
        let c = lerp(ink, muted, (row as f32 / 11.0) as f64 * 0.55);
        let mut prev = (0.0f32, 0.0f32);
        for j in 0..=44 {
            let t = TAU * j as f32 / 44.0;
            let (ux, uy) = (rx * k * t.cos(), ry * k * t.sin());
            let p = (cx + ux * ct - uy * st, cy + ux * st + uy * ct);
            if j > 0 && j % 3 != 0 {
                dl(&mut pm, prev.0, prev.1, p.0, p.1, 0.75, c, 0.5);
            }
            prev = p;
        }
    }
    let pts: Vec<(f32, f32)> = (0..=72)
        .map(|j| {
            let t = TAU * j as f32 / 72.0;
            let (ux, uy) = (rx * t.cos(), ry * t.sin());
            let p = (cx + ux * ct - uy * st, cy + ux * st + uy * ct);
            (p.0 + rng.uniform_f32(-1.5, 1.5), p.1 + rng.uniform_f32(-1.5, 1.5))
        })
        .collect();
    dplc(&mut pm, &pts, 3.0, ink, 1.0);
    let pts2: Vec<(f32, f32)> = (0..=72)
        .map(|j| {
            let t = TAU * j as f32 / 72.0;
            let (ux, uy) = (rx * 0.955 * t.cos(), ry * 0.955 * t.sin());
            (cx + ux * ct - uy * st, cy + ux * st + uy * ct)
        })
        .collect();
    dplc(&mut pm, &pts2, 1.0, ink, 0.55);
    let (ex, ey) = (cx + 26.0, cy - 16.0);
    dsc(&mut pm, ex, ey, 92.0, 1.1, ink, 0.85);
    dsc(&mut pm, ex, ey, 78.0, 1.4, ink, 0.5);
    dsc(&mut pm, ex, ey, 60.0, 3.0, ink, 1.0);
    dsc(&mut pm, ex, ey, 38.0, 5.5, acc, 1.0);
    dfc(&mut pm, ex, ey, 14.0, ink, 1.0);
    for j in 0..22 {
        let p = pol(ex, ey, 84.0, TAU * j as f32 / 22.0);
        dfc(&mut pm, p.0, p.1, 1.8, ink, 0.8);
    }
    let sats = [(cx - 122.0, cy - 74.0, 30.0), (cx + 118.0, cy + 84.0, 24.0)];
    for &(sx, sy, sr) in &sats {
        dsc(&mut pm, sx, sy, sr, 1.6, ink, 1.0);
        dsc(&mut pm, sx, sy, sr * 0.62, 3.2, ink, 1.0);
        dfc(&mut pm, sx, sy, sr * 0.22, ink, 1.0);
    }
    for j in 0..4 {
        let a = 0.7 + j as f32 * 1.5;
        let p0 = pol(ex, ey, 96.0, a);
        let p1 = pol(ex, ey, 150.0, a);
        dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 0.7, muted, 0.4);
    }
    leader(&mut pm, ex + 88.0, ey - 40.0, 552.0, 110.0, muted);
    leader(&mut pm, cx - 122.0, cy - 104.0, 52.0, 108.0, muted);
    scale_bar(&mut pm, 68.0, 546.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 20. trabeculae
// ---------------------------------------------------------------------------

fn trabeculae(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0;
    let cy = 290.0 + rng.uniform_f32(-8.0, 8.0);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let p1 = rng.uniform_f32(0.0, TAU);
    let p2 = rng.uniform_f32(0.0, TAU);
    let rmax = |a: f32| -> f32 {
        200.0 + 20.0 * (2.0 * a + p1).sin() + 13.0 * (3.0 * a + p2).sin()
    };
    let pts: Vec<(f32, f32)> = (0..=48)
        .map(|k| pol(cx, cy, rmax(TAU * k as f32 / 48.0), TAU * k as f32 / 48.0))
        .collect();
    dplc(&mut pm, &pts, 4.0, ink, 1.0);
    let pts2: Vec<(f32, f32)> = (0..=48)
        .map(|k| pol(cx, cy, rmax(TAU * k as f32 / 48.0) * 0.93, TAU * k as f32 / 48.0))
        .collect();
    dplc(&mut pm, &pts2, 1.0, ink, 0.5);
    for k in 0..5 {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let dx = (k as f32 - 2.0) * 62.0;
        let top = (cx + dx * 0.8, cy - rmax(0.0) * 0.92);
        let bot = (cx + dx * 0.8, cy + rmax(PI) * 0.92);
        dq(&mut pm, top.0, top.1, bot.0, bot.1, 0.16 * s, 3.2, ink, 1.0);
    }
    let step = 40.0;
    let mut nodes: Vec<(f32, f32)> = Vec::new();
    let mut gy = cy - 150.0;
    while gy < cy + 150.0 {
        let mut gx = cx - 150.0;
        while gx < cx + 150.0 {
            let (x, y) = (gx + rng.uniform_f32(-9.0, 9.0), gy + rng.uniform_f32(-9.0, 9.0));
            let a = (y - cy).atan2(x - cx);
            if (x - cx) * (x - cx) + (y - cy) * (y - cy) < rmax(a) * rmax(a) * 0.6 {
                nodes.push((x, y));
            }
            gx += step;
        }
        gy += step;
    }
    for i in 0..nodes.len() {
        let (x0, y0) = nodes[i];
        dfc(&mut pm, x0, y0, 1.6, ink, 0.9);
        for d in 1..=2 {
            let j = (i + d * 3 + d) % nodes.len();
            if j <= i {
                continue;
            }
            let (x1, y1) = nodes[j];
            let dd = (x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0);
            if dd > 64.0 * 64.0 {
                continue;
            }
            dq(&mut pm, x0, y0, x1, y1, rng.uniform_f32(-0.05, 0.05), 1.4, ink, 0.8);
        }
    }
    dsc(&mut pm, cx, cy, 11.0, 2.2, acc, 1.0);
    dfc(&mut pm, cx, cy, 3.0, acc, 0.9);
    // load arrows
    dl(&mut pm, 300.0, 58.0, 300.0, 76.0, 3.2, muted, 0.9);
    chevron(&mut pm, 300.0, 84.0, FRAC_PI_2, 13.0, 2.6, muted, 0.95);
    dl(&mut pm, 132.0, 540.0, 154.0, 520.0, 3.2, muted, 0.9);
    chevron(&mut pm, 168.0, 508.0, (-32.0f32).to_radians(), 13.0, 2.6, muted, 0.95);
    dl(&mut pm, 468.0, 540.0, 446.0, 520.0, 3.2, muted, 0.9);
    chevron(&mut pm, 432.0, 508.0, (212.0f32).to_radians(), 13.0, 2.6, muted, 0.95);
    leader(&mut pm, cx + 11.0, cy, 552.0, 240.0, muted);
    scale_bar(&mut pm, 66.0, 556.0, 60.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 21. plankton_ring
// ---------------------------------------------------------------------------

fn plankton_ring(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0;
    let cy = 300.0;
    let r = 202.0 + rng.uniform_f32(-6.0, 8.0);
    let n = rng.int(10, 13) as i32;
    let rot = rng.uniform_f32(0.0, TAU);
    let acc_i = rng.below(n as usize) as i32;
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;

    // sea-water wash + dish rings
    dfc(&mut pm, cx, cy, r - 34.0, muted, 0.05);
    dsc(&mut pm, cx, cy, r, 2.2, muted, 0.55);
    dsc(&mut pm, cx, cy, r - 26.0, 1.2, muted, 0.32);
    dsc(&mut pm, cx, cy, r + 26.0, 0.9, muted, 0.3);
    dsc(&mut pm, cx, cy, r * 0.46, 0.9, muted, 0.25);

    // marine snow: a dotted suspension across the bowl
    for _ in 0..300 {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = (r - 8.0) * rng.f64().sqrt() as f32;
        let p = pol(cx, cy, rr, a);
        dfc(&mut pm, p.0, p.1, rng.uniform_f32(0.7, 1.6), muted,
            rng.uniform_f32(0.28, 0.5));
    }

    // center hub: the scale disc
    dsc(&mut pm, cx, cy, 20.0, 1.2, ink, 0.8);
    dsc(&mut pm, cx, cy, 33.0, 0.9, muted, 0.6);
    dfc(&mut pm, cx, cy, 3.6, acc, 1.0);
    for k in 0..12 {
        let p = pol(cx, cy, 44.0, TAU * k as f32 / 12.0);
        dfc(&mut pm, p.0, p.1, 1.4, muted, 0.55);
    }

    // inner colony ring of smaller specimens
    let m = rng.int(8, 10) as i32;
    let rot2 = rot + TAU / (m as f32 * 2.0);
    for j in 0..m {
        let a = rot2 + TAU * j as f32 / m as f32 + rng.uniform_f32(-0.08, 0.08);
        let p = pol(cx, cy, r * 0.46, a);
        let s = rng.uniform_f32(9.0, 15.0);
        match j % 4 {
            0 => {
                dsc(&mut pm, p.0, p.1, s * 0.5, 1.1, ink, 0.85);
                for k in 0..5 {
                    let sa = TAU * k as f32 / 5.0;
                    let e = pol(p.0, p.1, s * 0.8, sa);
                    dl(&mut pm, p.0, p.1, e.0, e.1, 0.9, ink, 0.75);
                }
            }
            1 => {
                for k in 0..4 {
                    let q = pol(p.0, p.1, (k as f32 - 1.5) * s * 0.7, a);
                    dfc(&mut pm, q.0, q.1, s * 0.28, ink, 0.8);
                }
            }
            2 => {
                lens(&mut pm, p.0 - s * 0.5, p.1, p.0 + s * 0.5, p.1, s * 0.4, 1.1, ink, 0.85);
                let e = pol(p.0, p.1, s * 1.5, a);
                dl(&mut pm, p.0, p.1, e.0, e.1, 0.8, muted, 0.6);
            }
            _ => {
                dsc(&mut pm, p.0, p.1, s * 0.5, 1.0, ink, 0.8);
                let q = pol(p.0, p.1, s * 0.7, a + 0.8);
                dfc(&mut pm, q.0, q.1, 1.6, ink, 0.8);
            }
        }
    }

    // the ring of magnified stations
    for i in 0..n {
        let a = rot + TAU * i as f32 / n as f32 + rng.uniform_f32(-0.08, 0.08);
        let p = pol(cx, cy, r, a);
        let p0 = pol(cx, cy, 44.0, a);
        let p1 = pol(cx, cy, r - 52.0, a);
        dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 1.0, muted, 0.38);
        let sz = rng.uniform_f32(40.0, 54.0);
        let tang = a + FRAC_PI_2;
        let col = if i == acc_i { acc } else { ink };
        match i % 6 {
            0 => {
                // radiolarian star
                dsc(&mut pm, p.0, p.1, sz * 0.5, 1.6, col, 1.0);
                dfc(&mut pm, p.0, p.1, 2.4, col, 0.9);
                for k in 0..7 {
                    let sa = tang + TAU * k as f32 / 7.0;
                    let e = pol(p.0, p.1, sz * 0.85, sa);
                    dl(&mut pm, p.0, p.1, e.0, e.1, 1.2, col, 0.95);
                    dfc(&mut pm, e.0, e.1, 1.6, col, 0.9);
                }
                for _ in 0..10 {
                    let sa = rng.uniform_f32(0.0, TAU);
                    let q = pol(p.0, p.1, sz * 0.3 * rng.f64().sqrt() as f32, sa);
                    dfc(&mut pm, q.0, q.1, 1.2, col, 0.5);
                }
            }
            1 => {
                // chain of four cells
                for k in 0..4 {
                    let q = pol(p.0, p.1, (k as f32 - 1.5) * sz * 0.62, tang);
                    let pts = cell_pts(q.0 - sz * 0.28, q.1 - sz * 0.17, sz * 0.56, sz * 0.34, sz * 0.16);
                    dplc(&mut pm, &pts, 1.2, col, 0.95);
                    dfc(&mut pm, q.0, q.1, 1.5, col, 0.6);
                }
            }
            2 => {
                // lens body with girdle + flagella
                dsc(&mut pm, p.0, p.1, sz * 0.55, 1.7, col, 1.0);
                let g0 = pol(p.0, p.1, sz * 0.55, tang + PI);
                let g1 = pol(p.0, p.1, sz * 0.55, tang);
                dl(&mut pm, g0.0, g0.1, g1.0, g1.1, 1.1, col, 0.85);
                for k in 0..3 {
                    let f = pol(p.0, p.1, sz * (0.5 + k as f32 * 0.22),
                                tang + 0.6 + k as f32 * 0.25);
                    dl(&mut pm, p.0, p.1, f.0, f.1, 0.9, col, 0.8);
                }
                let f0 = pol(p.0, p.1, sz * 0.5, tang);
                let f1 = pol(p.0, p.1, sz * 1.35, tang + 0.5);
                dq(&mut pm, f0.0, f0.1, f1.0, f1.1, 0.25, 1.0, col, 0.9);
            }
            3 => {
                // spiraling chain
                let mut q = (p.0, p.1);
                for k in 0..9 {
                    let rad = sz * 0.7 * (k as f32 / 9.0).sqrt();
                    let aa = tang + k as f32 * 1.9;
                    let nq = pol(p.0, p.1, rad, aa);
                    dl(&mut pm, q.0, q.1, nq.0, nq.1, 1.6, col, 1.0);
                    dfc(&mut pm, nq.0, nq.1, 1.8 + k as f32 * 0.22, col, 0.9);
                    q = nq;
                }
            }
            4 => {
                // needle lens with spines
                lens(&mut pm, p.0 - sz * 0.45, p.1, p.0 + sz * 0.45, p.1, sz * 0.38, 1.6, col, 1.0);
                dfc(&mut pm, p.0 - sz * 0.12, p.1, 2.6, col, 0.9);
                for k in 0..4 {
                    let aa = tang + (k as f32 - 1.5) * 0.42;
                    let e0 = pol(p.0 + sz * 0.45, p.1, 2.0, aa);
                    let e1 = pol(p.0 + sz * 0.45, p.1, sz * 0.75, aa);
                    dl(&mut pm, e0.0, e0.1, e1.0, e1.1, 1.1, col, 0.95);
                }
                for k in 0..5 {
                    let aa = tang + PI + (k as f32 - 2.0) * 0.3;
                    let e1 = pol(p.0 - sz * 0.45, p.1, sz * 0.3, aa);
                    dl(&mut pm, p.0 - sz * 0.45, p.1, e1.0, e1.1, 0.9, col, 0.8);
                }
            }
            _ => {
                // ciliated shoe
                let pts = cell_pts(p.0 - sz * 0.45, p.1 - sz * 0.26, sz * 0.9, sz * 0.52, sz * 0.2);
                dplc(&mut pm, &pts, 1.5, col, 1.0);
                for k in 0..14 {
                    let t = k as f32 / 13.0;
                    let c0 = (p.0 - sz * 0.45 + sz * 0.9 * t, p.1 - sz * 0.26);
                    let c1 = (c0.0 + 3.0 * (t * PI).sin(), c0.1 - 5.0);
                    dl(&mut pm, c0.0, c0.1, c1.0, c1.1, 0.85, col, 0.6);
                }
                dfc(&mut pm, p.0 - sz * 0.1, p.1 + sz * 0.02, 2.2, col, 0.85);
            }
        }
        // station tick + label dot
        let t0 = pol(cx, cy, r + 30.0, a);
        let t1 = pol(cx, cy, r + 42.0, a);
        dl(&mut pm, t0.0, t0.1, t1.0, t1.1, 1.1, muted, 0.8);
        dfc(&mut pm, t1.0, t1.1, 1.6, muted, 0.9);
        // stray plankton dots near this station
        for _ in 0..3 {
            let q = pol(cx, cy, r + rng.uniform_f32(-52.0, 52.0), a + rng.uniform_f32(-0.2, 0.2));
            dfc(&mut pm, q.0, q.1, rng.uniform_f32(1.3, 2.1), muted, 0.55);
        }
    }
    let lp = pol(cx, cy, r, rot + 0.5);
    leader(&mut pm, lp.0, lp.1, 552.0, 76.0, muted);
    let lp2 = pol(cx, cy, r, rot + PI + 0.5);
    leader(&mut pm, lp2.0, lp2.1, 48.0, 520.0, muted);
    scale_bar(&mut pm, 70.0, 552.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 22. fructification
// ---------------------------------------------------------------------------

fn fructification(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let ph = rng.uniform_f32(0.0, TAU);
    let n_pin = rng.int(15, 18) as i32;
    let max_len = rng.uniform_f32(138.0, 158.0);
    let sorus_c = lerp(acc, ink, 0.25);

    let rp: Vec<(f32, f32)> = (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            (300.0 + 16.0 * (t * 4.0 + ph).sin() * (1.0 - t) + (t - 0.5) * 12.0, 534.0 - 448.0 * t)
        })
        .collect();
    for i in 0..8 {
        let w = 5.0 - 3.0 * i as f32 / 7.0;
        dl(&mut pm, rp[i * 3].0, rp[i * 3].1, rp[i * 3 + 3].0, rp[i * 3 + 3].1, w, ink, 1.0);
    }
    let tip = rp[24];
    dsc(&mut pm, tip.0, tip.1, 8.0, 1.6, ink, 1.0);
    dsc(&mut pm, tip.0, tip.1 - 2.0, 4.0, 1.1, ink, 0.9);

    for i in 0..n_pin {
        let t = i as f32 / (n_pin - 1) as f32;
        let idx = ((t * 24.0).round() as usize).min(24);
        let (rx, ry) = rp[idx];
        let len = max_len * (1.0 - t) + 32.0 + rng.uniform_f32(-6.0, 6.0);
        if len < 26.0 {
            continue;
        }
        let hw = len * rng.uniform_f32(0.13, 0.17);
        for side in [-1.0f32, 1.0] {
            let dir = if side < 0.0 { PI - (0.5 + 0.6 * (1.0 - t)) } else { 0.5 + 0.6 * (1.0 - t) };
            let tipx = rx + len * dir.cos();
            let tipy = ry - len * dir.sin() * 0.55;
            lens(&mut pm, rx, ry, tipx, tipy, hw, 1.6, ink, 1.0);
            let mv = (rx + (tipx - rx) * 0.85, ry + (tipy - ry) * 0.85);
            dl(&mut pm, rx, ry, mv.0, mv.1, 0.7, muted, 0.7);
            let perp = (-(tipy - ry), tipx - rx);
            let plen = (perp.0 * perp.0 + perp.1 * perp.1).sqrt().max(1.0);
            let ux = perp.0 / plen;
            let uy = perp.1 / plen;
            let n_so = (len / 22.0) as i32;
            for k in 1..=n_so.max(1) {
                let s = k as f32 / (n_so + 1) as f32;
                let bx = rx + (tipx - rx) * s;
                let by = ry + (tipy - ry) * s;
                for sgn in [-1.0f32, 1.0] {
                    let off = hw * 0.5 * sgn;
                    let c = if t < 0.4 { sorus_c } else { ink };
                    dfc(&mut pm, bx + ux * off, by + uy * off, 2.4, c, 0.95);
                }
            }
        }
    }
    leader(&mut pm, rp[12].0 + 40.0, rp[12].1 - 30.0, 552.0, 120.0, muted);
    leader(&mut pm, rp[6].0 - 140.0, rp[6].1, 48.0, 300.0, muted);
    scale_bar(&mut pm, 68.0, 556.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 23. bud_whorl
// ---------------------------------------------------------------------------

fn bud_whorl(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0;
    let cy = 300.0;
    let n = rng.int(26, 34) as i32;
    let rot = rng.uniform_f32(0.0, TAU);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;
    let mut bases: Vec<(f32, f32)> = Vec::new();

    for i in 0..n {
        let t = i as f32 / n as f32;
        let a = rot + i as f32 * 2.399_96;
        let r = 24.0 + 182.0 * t;
        let len = 15.0 + 92.0 * t;
        let hw = len * (0.34 - 0.13 * t);
        let (bx, by) = pol(cx, cy, r, a);
        bases.push((bx, by));
        let tip = pol(cx, cy, r + len * 0.72, a);
        let base0 = pol(cx, cy, r - len * 0.28, a);
        let c = lerp(ink, muted, (t * 0.5) as f64);
        lens(&mut pm, base0.0, base0.1, tip.0, tip.1, hw, 1.8, c, 1.0);
        let m0 = pol(cx, cy, r - len * 0.1, a);
        let m1 = pol(cx, cy, r + len * 0.5, a);
        dl(&mut pm, m0.0, m0.1, m1.0, m1.1, 0.7, muted, 0.6);
        dfc(&mut pm, bx, by, len * 0.32, ink, 0.06);
    }
    dpl(&mut pm, &bases, 1.1, muted, 0.35);
    let dome: Vec<(f32, f32)> = (0..=12)
        .map(|k| pol(cx, cy, 21.0, PI + PI * k as f32 / 12.0))
        .collect();
    dpl(&mut pm, &dome, 1.6, ink, 1.0);
    dsc(&mut pm, cx, cy, 8.0, 1.2, muted, 0.9);
    dfc(&mut pm, cx, cy, 3.6, acc, 1.0);
    dsc(&mut pm, cx, cy, 232.0, 1.0, muted, 0.5);
    let l0 = pol(cx, cy, 226.0, rot + 0.8);
    leader(&mut pm, l0.0, l0.1, 552.0, 110.0, muted);
    let l1 = pol(cx, cy, 220.0, rot + 3.6);
    leader(&mut pm, l1.0, l1.1, 52.0, 480.0, muted);
    scale_bar(&mut pm, 68.0, 548.0, 58.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 24. berry
// ---------------------------------------------------------------------------

fn berry(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0 + rng.uniform_f32(-5.0, 5.0);
    let cy = 300.0 + rng.uniform_f32(-5.0, 5.0);
    let r = rng.uniform_f32(206.0, 214.0);
    let n_ch = rng.int(5, 8) as i32;
    let rot = rng.uniform_f32(0.0, TAU);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;

    dsc(&mut pm, cx, cy, r, 4.2, ink, 1.0);
    dsc(&mut pm, cx, cy, r * 0.955, 1.0, ink, 0.5);
    dsc(&mut pm, cx, cy, r * 0.90, 0.8, muted, 0.4);
    for _ in 0..220 {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = r * 0.86 * rng.f64().sqrt() as f32;
        let p = pol(cx, cy, rr, a);
        dfc(&mut pm, p.0, p.1, rng.uniform_f32(1.2, 2.0), ink, 0.16);
    }
    for i in 0..n_ch {
        let a0 = rot + TAU * i as f32 / n_ch as f32;
        let a1 = rot + TAU * (i + 1) as f32 / n_ch as f32;
        let s0 = pol(cx, cy, 28.0, a0);
        let s1 = pol(cx, cy, r * 0.86, a0);
        dq(&mut pm, s0.0, s0.1, s1.0, s1.1, 0.05, 2.4, ink, 1.0);
        let am = (a0 + a1) / 2.0;
        let n_seed = rng.int(3, 6) as i32;
        for k in 0..n_seed {
            let sr = r * (0.38 + 0.42 * k as f32 / n_seed as f32);
            let sa = am + rng.uniform_f32(-0.16, 0.16) * (TAU / n_ch as f32);
            let sp = pol(cx, cy, sr, sa);
            let sl = 15.0 - k as f32 * 1.2;
            let tip = pol(sp.0, sp.1, sl * 0.5, sa + PI);
            let base = pol(sp.0, sp.1, -sl * 0.5, sa + PI);
            lens(&mut pm, base.0, base.1, tip.0, tip.1, sl * 0.3, 1.6, ink, 1.0);
            let f0 = pol(sp.0, sp.1, sl * 0.55, sa + PI);
            dl(&mut pm, f0.0, f0.1, sp.0, sp.1, 0.7, muted, 0.6);
        }
    }
    dsc(&mut pm, cx, cy, 24.0, 2.4, acc, 1.0);
    for k in 0..6 {
        let a = rot + TAU * k as f32 / 6.0;
        let p0 = pol(cx, cy, 26.0, a);
        let p1 = pol(cx, cy, 36.0, a);
        dl(&mut pm, p0.0, p0.1, p1.0, p1.1, 2.0, acc, 0.9);
    }
    let st0 = pol(cx, cy, r, -FRAC_PI_2);
    dl(&mut pm, st0.0, st0.1, st0.0 + rng.uniform_f32(-4.0, 4.0), 76.0, 3.0, ink, 1.0);
    for k in 0..3 {
        let a = -FRAC_PI_2 + (k as f32 - 1.0) * 0.6;
        let b0 = pol(cx, cy, r * 0.94, -FRAC_PI_2);
        let tip = pol(b0.0, b0.1, 42.0, a);
        lens(&mut pm, b0.0, b0.1, tip.0, tip.1, 8.0, 1.4, muted, 0.9);
    }
    let lp = pol(cx, cy, r * 0.7, rot + 1.2);
    leader(&mut pm, lp.0, lp.1, 556.0, 96.0, muted);
    let lp2 = pol(cx, cy, r * 0.75, rot + 3.4);
    leader(&mut pm, lp2.0, lp2.1, 48.0, 500.0, muted);
    scale_bar(&mut pm, 66.0, 548.0, 60.0, muted);
    pm
}

// ---------------------------------------------------------------------------
// 25. volvox
// ---------------------------------------------------------------------------

fn volvox(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = 300.0 + rng.uniform_f32(-5.0, 5.0);
    let cy = 300.0 + rng.uniform_f32(-5.0, 5.0);
    let r = rng.uniform_f32(206.0, 216.0);
    let ink = pal.ink;
    let muted = pal.muted;
    let acc = pal.accent;

    dsc(&mut pm, cx, cy, r * 0.8, 46.0, muted, 0.05);
    dsc(&mut pm, cx, cy, r * 0.45, 26.0, muted, 0.05);
    dsc(&mut pm, cx, cy, r, 2.6, ink, 1.0);
    dsc(&mut pm, cx, cy, r * 0.55, 0.8, muted, 0.3);
    let n_s = rng.int(160, 200) as i32;
    for _ in 0..n_s {
        let a = rng.uniform_f32(0.0, TAU);
        let z = rng.uniform_f32(0.12, 1.0);
        let rr = r * (1.0 - z * z).max(0.0).sqrt();
        let p = pol(cx, cy, rr, a);
        dfc(&mut pm, p.0, p.1, 1.0 + 1.5 * z, ink, 0.28 + 0.6 * z);
    }
    let n_d = rng.int(5, 7) as i32;
    let acc_i = rng.below(n_d as usize) as i32;
    for i in 0..n_d {
        let a = rng.uniform_f32(0.0, TAU);
        let dr = r * 0.5 * rng.f64().sqrt() as f32;
        let (dx, dy) = pol(cx, cy, dr, a);
        let dd = rng.uniform_f32(24.0, 40.0);
        if i == acc_i {
            dfc(&mut pm, dx, dy, dd, acc, 0.45);
            dsc(&mut pm, dx, dy, dd, 2.0, acc, 1.0);
        } else {
            dfc(&mut pm, dx, dy, dd, ink, 0.08);
            dsc(&mut pm, dx, dy, dd, 1.8, ink, 1.0);
        }
        let n_dot = rng.int(10, 15) as i32;
        for k in 0..n_dot {
            let da = TAU * k as f32 / n_dot as f32 + rng.uniform_f32(-0.1, 0.1);
            let p = pol(dx, dy, dd - 1.0, da);
            dfc(&mut pm, p.0, p.1, 1.5, ink, 0.85);
        }
        dfc(&mut pm, dx, dy, 2.0, ink, 0.9);
        let b0 = pol(cx, cy, r - 4.0, a);
        dl(&mut pm, dx, dy, b0.0, b0.1, 0.7, muted, 0.3);
    }
    let lp = pol(cx, cy, r, 0.9);
    leader(&mut pm, lp.0, lp.1, 552.0, 96.0, muted);
    let lp2 = pol(cx, cy, r, 3.6);
    leader(&mut pm, lp2.0, lp2.1, 52.0, 500.0, muted);
    scale_bar(&mut pm, 68.0, 548.0, 58.0, muted);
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
