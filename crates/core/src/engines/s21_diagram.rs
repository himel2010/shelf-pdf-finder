//! FAMILY: diagram — scientific & data displays.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * the grammar of scientific figures: axes with ticks, gridlines,
//!     legends, annotation callouts — every plate reads as a figure from
//!     a journal you trust
//!   * data-like marks (dots, bars, ribbons, intervals) generated from the
//!     Pcg64 stream, aligned to a strong grid
//!   * restrained ink: muted gridlines, ink data, ONE accent moment per
//!     plate (the critical path, the outlier, the triple point)
//!   * printmaker's margins: the figure claims the plate, frame ticks and
//!     registration marks hold the corners
//!
//! Every engine is a DISTINCT algorithm (not a parameter tweak of another
//! engine in this file) and draws seeded variation from the Pcg64 stream
//! so different books get different figures.

use crate::canvas::{
    contour_segments, fbm, fill_circle, fill_rect, fill_rounded_rect, line, polyline,
    solid, solid_a, stroke_circle, stroke_rect,
};
use crate::palette::{Palette, Rgb};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2};
use tiny_skia::Pixmap;

// const FAMILY: &str = "diagram";
// const FAMILY_LABEL: &str = "SCIENTIFIC & DATA DISPLAYS";

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "diagram_confound",
            label: "CAUSAL DIAGRAM - CONFOUND FAN",
            families: &["ice", "coldblue", "salt"],
            draw: confound,
        },
        EngineDef {
            name: "diagram_gantt",
            label: "GANTT CASCADE - CRITICAL PATH",
            families: &["rye", "sepia", "warmgray"],
            draw: gantt,
        },
        EngineDef {
            name: "diagram_timeline",
            label: "TIMELINE SWEEP - MILESTONE BRACKETS",
            families: &["indigo", "ultramarine", "night"],
            draw: timeline,
        },
        EngineDef {
            name: "diagram_radar",
            label: "RADAR PROFILE - PENTAGON AXES",
            families: &["glacier", "coldblue", "salt"],
            draw: radar,
        },
        EngineDef {
            name: "diagram_scatter",
            label: "SCATTER CLOUD - REGRESSION BAND",
            families: &["coldblue", "salt", "ice"],
            draw: scatter,
        },
        EngineDef {
            name: "diagram_bubble",
            label: "BUBBLE PACK - QUADRANT MAP",
            families: &["destijl", "carnelian", "bone"],
            draw: bubble,
        },
        EngineDef {
            name: "diagram_violin",
            label: "VIOLIN SWARM - DISTRIBUTION ROW",
            families: &["plum", "sakura", "oxblood"],
            draw: violin,
        },
        EngineDef {
            name: "diagram_sankey",
            label: "SANKEY FLOW - ENERGY LOSS",
            families: &["forest", "moss", "meadow"],
            draw: sankey,
        },
        EngineDef {
            name: "diagram_bars",
            label: "BAR FIELD - SORTED DESCENT",
            families: &["charcoal", "night", "oxblood"],
            draw: bars,
        },
        EngineDef {
            name: "diagram_boxplot",
            label: "BOX GRID - OUTLIER FENCES",
            families: &["ivory", "bone", "salt"],
            draw: boxplot,
        },
        EngineDef {
            name: "diagram_network",
            label: "FORCE GRAPH - COMMUNITY CLUSTERS",
            families: &["night", "abyss", "indigo"],
            draw: network,
        },
        EngineDef {
            name: "diagram_great_circle",
            label: "LATITUDE LINES - GREAT CIRCLE PLOT",
            families: &["abyss", "night", "indigo"],
            draw: great_circle,
        },
        EngineDef {
            name: "diagram_contour_figure",
            label: "CONTOUR FIGURE - PEAK RINGS",
            families: &["sepia", "rye", "warmgray"],
            draw: contour_figure,
        },
        EngineDef {
            name: "diagram_flowchart",
            label: "FLOWCHART NEST - DECISION TREE",
            families: &["verdigris", "glacier", "ice"],
            draw: flowchart,
        },
        EngineDef {
            name: "diagram_venn",
            label: "VENN GRADIENT - 3 SET INTERLAP",
            families: &["destijl", "carnelian", "sakura"],
            draw: venn,
        },
        EngineDef {
            name: "diagram_annotated",
            label: "ANNOTATED FIGURE - LEADER LINES",
            families: &["rye", "sepia", "bone"],
            draw: annotated,
        },
        EngineDef {
            name: "diagram_phases",
            label: "PHASE DIAGRAM - TRIPLE POINT",
            families: &["glacier", "ice", "salt"],
            draw: phases,
        },
        EngineDef {
            name: "diagram_spark",
            label: "SPARKLINE FIELD - SMALL MULTIPLES",
            families: &["charcoal", "oxblood", "bone"],
            draw: spark,
        },
        EngineDef {
            name: "diagram_step",
            label: "STEP FUNCTIONS - STAIRCODES",
            families: &["coldblue", "glacier", "ice"],
            draw: step,
        },
        EngineDef {
            name: "diagram_calibration",
            label: "CALIBRATION STAR - WHEEL TARGET",
            families: &["bone", "ivory", "salt"],
            draw: calibration,
        },
        EngineDef {
            name: "diagram_pert",
            label: "PERT NETWORK - CRITICAL ARROWS",
            families: &["sepia", "rye", "warmgray"],
            draw: pert,
        },
        EngineDef {
            name: "diagram_matrix_plot",
            label: "MATRIX PLOT - CORR HEATMAP",
            families: &["abyss", "night", "charcoal"],
            draw: matrix_plot,
        },
        EngineDef {
            name: "diagram_errorbar",
            label: "ERROR BAR MEADOW - CI FOREST",
            families: &["coldblue", "ice", "salt"],
            draw: errorbar,
        },
        EngineDef {
            name: "diagram_genealogy_chart",
            label: "PEDIGREE CHART - KINSHIP SQUARES",
            families: &["sakura", "plum", "oxblood"],
            draw: genealogy_chart,
        },
        EngineDef {
            name: "diagram_spectra_plot",
            label: "LINE SPECTRA - EMISSION SPIKES",
            families: &["abyss", "indigo", "night"],
            draw: spectra_plot,
        },
];

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;

// ---------------------------------------------------------------------------
// small drawing helpers (logical coords in, device pixels out)
// ---------------------------------------------------------------------------

/// scale a logical polyline to device pixels
fn sp(pts: &[(f32, f32)]) -> Vec<(f32, f32)> {
    pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect()
}

/// dashed polyline — `on`/`off` counted in points (uniform sampling assumed)
fn dashed(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, c: Rgb, alpha: f32, on: usize, off: usize) {
    if pts.len() < 2 {
        return;
    }
    let p = solid_a(c, alpha);
    let mut i = 0usize;
    while i + 1 < pts.len() {
        let end = (i + on).min(pts.len());
        polyline(pm, &pts[i..end], w, &p);
        i += on + off;
    }
}

/// points along a circular arc (logical coords)
fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) -> Vec<(f32, f32)> {
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let a = a0 + (a1 - a0) * (i as f32) / (n as f32);
        v.push((cx + r * a.cos(), cy + r * a.sin()));
    }
    v
}

/// small arrowhead at (x, y) pointing along `ang`
fn arrow_head(pm: &mut Pixmap, x: f32, y: f32, ang: f32, sz: f32, w: f32, c: Rgb) {
    let p = solid(c);
    for da in [-0.5f32, 0.5] {
        line(
            pm,
            s2(x),
            s2(y),
            s2(x - sz * (ang + da).cos()),
            s2(y - sz * (ang + da).sin()),
            s2(w),
            &p,
        );
    }
}

/// L-shaped registration tick at a corner, `dx`/`dy` sign toward interior
fn corner_tick(pm: &mut Pixmap, x: f32, y: f32, dx: f32, dy: f32, len: f32, c: Rgb, alpha: f32) {
    let p = solid_a(c, alpha);
    line(pm, s2(x), s2(y), s2(x + dx * len), s2(y), s2(1.0), &p);
    line(pm, s2(x), s2(y), s2(x), s2(y + dy * len), s2(1.0), &p);
}

/// scanline-fill a convex polygon ring (logical coords, device strips)
fn convex_fill(pm: &mut Pixmap, hull: &[(f32, f32)], c: Rgb, alpha: f32) {
    if hull.len() < 3 {
        return;
    }
    let ymin = hull.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let ymax = hull.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    if ymax <= ymin {
        return;
    }
    let p = solid_a(c, alpha);
    let n = hull.len();
    let mut y = ymin;
    while y <= ymax {
        let mut xs: Vec<f32> = Vec::new();
        for i in 0..n {
            let (x0, y0) = hull[i];
            let (x1, y1) = hull[(i + 1) % n];
            if (y0 <= y && y1 > y) || (y1 <= y && y0 > y) {
                let d = y1 - y0;
                if d.abs() > 1e-9 {
                    xs.push(x0 + (y - y0) / d * (x1 - x0));
                }
            }
        }
        if xs.len() >= 2 {
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let (lx, hx) = (xs[0], xs[xs.len() - 1]);
            if hx > lx {
                fill_rect(pm, s2(lx), s2(y), s2((hx - lx).max(1.0)), s2(2.2), &p);
            }
        }
        y += 2.2;
    }
}

/// an axis ruler segment: line + ticks, taller every `major` ticks
fn ruler(pm: &mut Pixmap, x0: f32, y: f32, x1: f32, nt: usize, major: usize, c: Rgb, alpha: f32, tick_up: f32) {
    let p = solid_a(c, alpha);
    line(pm, s2(x0), s2(y), s2(x1), s2(y), s2(1.8), &p);
    for i in 0..=nt {
        let xx = x0 + (x1 - x0) * i as f32 / nt as f32;
        let tl = if major > 0 && i % major == 0 { 9.0 } else { 4.5 };
        line(pm, s2(xx), s2(y), s2(xx), s2(y - tick_up * tl), s2(1.2), &p);
    }
}

// ---------------------------------------------------------------------------
// 1. CAUSAL DIAGRAM — the confounding triangle: exposure and outcome sit on
//    a plate (plate notation, tinted, dashed border) while the confounder
//    fans curved paths down onto both; the direct causal arrow runs beneath,
//    ghost counterfactual twins hover under the plate.
// ---------------------------------------------------------------------------

fn confound(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    // measurement-paper grid
    let grid = solid_a(pal.muted, 0.09);
    for i in 1..8 {
        let xx = 60.0 + 68.0 * i as f32;
        line(&mut pm, s2(xx), s2(96.0), s2(xx), s2(508.0), s2(0.9), &grid);
    }
    for j in 1..7 {
        let yy = 96.0 + 68.0 * j as f32;
        line(&mut pm, s2(60.0), s2(yy), s2(544.0), s2(yy), s2(0.9), &grid);
    }
    let cxj = rng.uniform_f32(-16.0, 16.0);
    let cpos = (300.0 + cxj, 166.0 + rng.uniform_f32(-8.0, 8.0)); // confounder
    let epos = (172.0 + rng.uniform_f32(-12.0, 12.0), 396.0); // exposure
    let opos = (428.0 + rng.uniform_f32(-12.0, 12.0), 396.0); // outcome
    let rn = rng.uniform_f32(30.0, 38.0);
    // plate: tinted region + dashed border around exposure & outcome
    let plate = solid_a(pal.ink, 0.04);
    fill_rounded_rect(&mut pm, s2(112.0), s2(330.0), s2(376.0), s2(152.0), s2(14.0), &plate);
    let pth: Vec<(f32, f32)> = vec![
        (118.0, 330.0),
        (482.0, 330.0),
        (482.0, 482.0),
        (118.0, 482.0),
        (118.0, 330.0),
    ];
    dashed(&mut pm, &pth, 1.2, pal.muted, 0.55, 6, 5);
    // plate label: small square with dots at the top-left corner
    stroke_rect(&mut pm, s2(118.0), s2(306.0), s2(20.0), s2(20.0), s2(1.4), &solid_a(pal.muted, 0.8));
    for k in 0..3 {
        fill_circle(&mut pm, s2(123.0 + 5.0 * k as f32), s2(316.0), s2(1.5), &solid_a(pal.ink, 0.8));
    }
    // the confound fan: curved paths from C to E and C to O
    let nfan = 7;
    for k in 0..nfan {
        let t = k as f32 / (nfan - 1) as f32;
        for &(tx, ty) in &[epos, opos] {
            let a = 0.12 + 0.5 * (1.0 - (t - 0.5).abs() * 2.0);
            let p = solid_a(pal.muted, a);
            // curved path: sag toward the outside
            let sag = if tx < 300.0 { -1.0 } else { 1.0 } * (14.0 + 26.0 * t) * rng.uniform_f32(0.8, 1.25);
            let mut pts = Vec::new();
            for q in 0..=24 {
                let u = q as f32 / 24.0;
                let xa = cpos.0 + (tx - cpos.0) * u;
                let ya = cpos.1 + (ty - cpos.1) * u;
                let bow = (4.0 * u * (1.0 - u)) * sag;
                pts.push((xa + bow * 0.4, ya + bow));
            }
            polyline(&mut pm, &sp(&pts), s2(1.7), &p);
        }
    }
    // the confounding path, accented: C->E and C->O straight with heads
    for &(tx, ty) in &[epos, opos] {
        let p = solid(pal.accent);
        line(&mut pm, s2(cpos.0), s2(cpos.1 + rn), s2(tx), s2(ty - rn - 4.0), s2(2.6), &p);
        let ang = (ty - rn - 4.0 - cpos.1).atan2(tx - cpos.0);
        arrow_head(&mut pm, tx, ty - rn - 2.0, ang, 10.0, 2.2, pal.accent);
    }
    // direct causal arrow E->O, below the nodes
    let y_arc = 462.0;
    let mut pts = Vec::new();
    for q in 0..=20 {
        let u = q as f32 / 20.0;
        pts.push((epos.0 + (opos.0 - epos.0) * u, y_arc - 26.0 * (PI * u).sin() * 0.5));
    }
    polyline(&mut pm, &sp(&pts), s2(2.6), &ink);
    arrow_head(&mut pm, opos.0 - rn - 6.0, y_arc, PI, 10.0, 2.2, pal.ink);
    // nodes: wash + ring + center dot
    let node = |pm: &mut Pixmap, (nx, ny): (f32, f32), w: f32, fill_a: f32, c: Rgb| {
        let f = solid_a(c, fill_a);
        fill_circle(pm, s2(nx), s2(ny), s2(rn), &f);
        let ring = solid(c);
        stroke_circle(pm, s2(nx), s2(ny), s2(rn), s2(w), &ring);
        fill_circle(pm, s2(nx), s2(ny), s2(2.6), &ring);
    };
    node(&mut pm, cpos, 2.8, 0.10, pal.accent);
    node(&mut pm, epos, 2.8, 0.10, pal.ink);
    node(&mut pm, opos, 2.8, 0.10, pal.ink);
    // ghost counterfactual twins, dashed, under the plate
    for &(gx, gy) in &[(172.0, 528.0), (428.0, 528.0)] {
        let ghost = arc_pts(gx, gy, rn, 0.0, TAU, 48);
        dashed(&mut pm, &ghost, 1.3, pal.muted, 0.45, 4, 4);
    }
    // registration corners
    for &(cxx, cyy) in &[(56.0, 84.0), (544.0, 84.0), (56.0, 530.0), (544.0, 530.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 2. GANTT CASCADE — task bars on a week grid, dependency elbows between
//    them, dashed slack runs after the non-critical bars, and one critical
//    chain accented bar-to-bar, ending in a milestone diamond.
// ---------------------------------------------------------------------------

fn gantt(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let acc = solid(pal.accent);
    let rows = 8 + rng.below(3);
    let x0 = 118.0;
    let x1 = 528.0;
    let w = x1 - x0;
    let top = 132.0;
    let lane = (472.0 - top) / rows as f32;
    // week gridlines
    let grid = solid_a(pal.muted, 0.13);
    for i in 0..=12 {
        let xx = x0 + w * i as f32 / 12.0;
        line(&mut pm, s2(xx), s2(top - 12.0), s2(xx), s2(484.0), s2(0.9), &grid);
    }
    // schedule: starts and durations
    let mut st: Vec<f32> = Vec::new();
    let mut du: Vec<f32> = Vec::new();
    for i in 0..rows {
        let s = if i == 0 {
            0.02
        } else {
            (st[i - 1] + du[i - 1] * rng.uniform_f32(0.1, 0.7)).min(0.72f32)
        };
        st.push(s);
        du.push(rng.uniform_f32(0.10, 0.26));
    }
    // critical chain: pick 3-4 indices with increasing start
    let mut crit: Vec<usize> = vec![0];
    let mut last = 0usize;
    while crit.len() < 3 + rng.below(2) {
        let cand = (last + 1..rows).filter(|i| st[*i] > st[last]).collect::<Vec<_>>();
        if cand.is_empty() {
            break;
        }
        let pick = cand[rng.below(cand.len())];
        crit.push(pick);
        last = pick;
    }
    for i in 0..rows {
        let y = top + lane * i as f32;
        let bx = x0 + st[i] * w;
        let bw = du[i] * w;
        let on_crit = crit.contains(&i);
        // bar
        let p = if on_crit { solid_a(pal.accent, 0.88) } else { solid_a(pal.ink, 0.80) };
        fill_rect(&mut pm, s2(bx), s2(y), s2(bw), s2((lane * 0.52).max(12.0)), &p);
        // slack run: dashed extension to the latest allowed finish
        if !on_crit {
            let slack_end = (bx + bw + rng.uniform_f32(12.0, 52.0)).min(x1);
            let sl: Vec<(f32, f32)> = (0..=6)
                .map(|q| (bx + bw + (slack_end - bx - bw) * q as f32 / 6.0, y + lane * 0.26))
                .collect();
            dashed(&mut pm, &sl, 1.2, pal.muted, 0.55, 4, 4);
        }
        // dependency elbow from the previous task's end to this bar's start
        if i > 0 {
            let j = i - 1;
            let ex = x0 + (st[j] + du[j]) * w;
            let ey = top + lane * j as f32 + lane * 0.26;
            let dep = if crit.contains(&j) && on_crit { solid_a(pal.accent, 0.85) } else { solid_a(pal.muted, 0.55) };
            let dw = if crit.contains(&j) && on_crit { 2.0 } else { 1.5 };
            line(&mut pm, s2(ex), s2(ey), s2(ex), s2(y + lane * 0.26), s2(dw), &dep);
            line(&mut pm, s2(ex), s2(y + lane * 0.26), s2(bx - 4.0), s2(y + lane * 0.26), s2(dw), &dep);
            arrow_head(&mut pm, bx - 2.0, y + lane * 0.26, 0.0, 7.0, 1.4, if crit.contains(&j) && on_crit { pal.accent } else { pal.muted });
        }
        // task id tally at the left margin
        for k in 0..=i {
            if k < 12 {
                fill_circle(&mut pm, s2(88.0), s2(y + lane * 0.26 - 3.0 + 4.0 * k as f32), s2(1.3), &solid_a(pal.ink, 0.7));
            }
        }
    }
    // milestone diamond at the end of the critical chain
    if let Some(&ci) = crit.last() {
        let mx = x0 + (st[ci] + du[ci]) * w;
        let my = top + lane * ci as f32 + lane * 0.26;
        let d = 9.0;
        let dia = [(mx, my - d), (mx + d, my), (mx, my + d), (mx - d, my), (mx, my - d)];
        polyline(&mut pm, &sp(&dia), s2(2.4), &acc);
        fill_circle(&mut pm, s2(mx), s2(my), s2(2.4), &acc);
    }
    // week rulers top and bottom
    ruler(&mut pm, x0, 118.0, x1, 12, 4, pal.ink, 0.85, 1.0);
    ruler(&mut pm, x0, 496.0, x1, 12, 4, pal.ink, 0.85, -1.0);
    pm
}

// ---------------------------------------------------------------------------
// 3. TIMELINE SWEEP — a spine with events on stems above and below, era
//    wash bands, nested milestone brackets rising in tiers on both sides,
//    one starred event in accent, and a tick ruler along the bottom.
// ---------------------------------------------------------------------------

fn timeline(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let n = 12 + rng.below(5);
    let x0 = 76.0;
    let x1 = 524.0;
    let w = x1 - x0;
    let spine_y = 300.0;
    // era wash bands (alternating tones)
    let nband = 4 + rng.below(2);
    for b in 0..nband {
        let bx = x0 + w * b as f32 / nband as f32;
        let bw = w / nband as f32;
        if b % 2 == 0 {
            let p = solid_a(pal.muted, 0.045);
            fill_rect(&mut pm, s2(bx), s2(150.0), s2(bw), s2(300.0), &p);
        }
    }
    // event positions
    let mut xs: Vec<f32> = Vec::new();
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32 + rng.uniform_f32(-0.30, 0.30) / n as f32;
        xs.push(x0 + u.clamp(0.02, 0.98) * w);
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let star_i = rng.below(n);
    for (i, &ex) in xs.iter().enumerate() {
        let above = i % 2 == 0;
        let h = 52.0 + rng.uniform_f32(0.0, 66.0);
        let dir = if above { -1.0 } else { 1.0 };
        let sy = spine_y + dir * h;
        let stem = if i == star_i { &acc } else { &ink };
        line(&mut pm, s2(ex), s2(spine_y), s2(ex), s2(sy), s2(if i == star_i { 3.0 } else { 2.0 }), stem);
        fill_circle(&mut pm, s2(ex), s2(sy), s2(if i == star_i { 4.4 } else { 3.2 }), stem);
        if i == star_i {
            // starburst ticks + drop to the ruler
            for k in 0..8 {
                let a = TAU * k as f32 / 8.0;
                line(
                    &mut pm,
                    s2(ex + 8.0 * a.cos()),
                    s2(sy + 8.0 * a.sin()),
                    s2(ex + 14.0 * a.cos()),
                    s2(sy + 14.0 * a.sin()),
                    s2(1.6),
                    &acc,
                );
            }
            let drop: Vec<(f32, f32)> = (0..=8)
                .map(|q| (ex, spine_y + (472.0 - spine_y) * q as f32 / 8.0))
                .collect();
            dashed(&mut pm, &drop, 1.1, pal.accent, 0.5, 3, 4);
        }
        // spine tick
        line(&mut pm, s2(ex), s2(spine_y - 4.0), s2(ex), s2(spine_y + 4.0), s2(1.4), &ink);
    }
    // nested brackets above and below: tier brackets over groups of 2-3 events
    let mut tiers_up = 0usize;
    let mut tiers_dn = 0usize;
    // groups of 2-3 consecutive events
    let groups: Vec<(usize, usize)> = {
        let mut g = Vec::new();
        let mut i = 0;
        while i < n {
            let len = 2 + rng.below(2);
            let end = (i + len).min(n);
            g.push((i, end));
            i = end;
        }
        g
    };
    // tier 1 above
    let b1 = 224.0;
    for &(a, b) in &groups {
        let ga = xs[a];
        let gb = xs[(b - 1).min(n - 1)];
        let mid = (ga + gb) / 2.0;
        let p = solid_a(pal.ink, 0.75);
        line(&mut pm, s2(ga), s2(b1), s2(gb), s2(b1), s2(1.8), &p);
        line(&mut pm, s2(ga), s2(b1), s2(ga), s2(b1 + 9.0), s2(1.8), &p);
        line(&mut pm, s2(gb), s2(b1), s2(gb), s2(b1 + 9.0), s2(1.8), &p);
        line(&mut pm, s2(mid), s2(b1), s2(mid), s2(b1 - 9.0), s2(1.8), &p);
        fill_circle(&mut pm, s2(mid), s2(b1 - 12.0), s2(1.8), &p);
        tiers_up += 1;
    }
    // tier 2 above: bracket all group midpoints region (the whole sweep)
    let b2 = 178.0;
    if n >= 4 {
        let p = solid_a(pal.ink, 0.85);
        line(&mut pm, s2(x0 + 8.0), s2(b2), s2(x1 - 8.0), s2(b2), s2(2.2), &p);
        line(&mut pm, s2(x0 + 8.0), s2(b2), s2(x0 + 8.0), s2(b2 + 10.0), s2(2.2), &p);
        line(&mut pm, s2(x1 - 8.0), s2(b2), s2(x1 - 8.0), s2(b2 + 10.0), s2(2.2), &p);
        let mid = (xs[0] + xs[n - 1]) / 2.0;
        line(&mut pm, s2(mid), s2(b2), s2(mid), s2(b2 - 10.0), s2(2.2), &p);
        fill_circle(&mut pm, s2(mid), s2(b2 - 14.0), s2(2.2), &p);
    }
    // tier 1 below: alternating singles get a downward bracket (era brackets)
    let b3 = 392.0;
    for i in (0..n).step_by(2) {
        let ga = xs[i];
        let gb = xs[(i + 1).min(n - 1)];
        let p = solid_a(pal.muted, 0.7);
        line(&mut pm, s2(ga), s2(b3), s2(gb), s2(b3), s2(1.6), &p);
        line(&mut pm, s2(ga), s2(b3), s2(ga), s2(b3 - 9.0), s2(1.6), &p);
        line(&mut pm, s2(gb), s2(b3), s2(gb), s2(b3 - 9.0), s2(1.6), &p);
        line(&mut pm, s2((ga + gb) / 2.0), s2(b3), s2((ga + gb) / 2.0), s2(b3 + 9.0), s2(1.6), &p);
        tiers_dn += 1;
    }
    // spine + end arrows
    let spine = solid(pal.ink);
    line(&mut pm, s2(x0 - 26.0), s2(spine_y), s2(x1 + 26.0), s2(spine_y), s2(2.8), &spine);
    arrow_head(&mut pm, x1 + 26.0, spine_y, 0.0, 11.0, 2.2, pal.ink);
    arrow_head(&mut pm, x0 - 26.0, spine_y, PI, 11.0, 2.2, pal.ink);
    fill_circle(&mut pm, s2(x0 - 26.0), s2(spine_y), s2(3.4), &ink);
    // event ruler at the bottom
    ruler(&mut pm, x0 - 8.0, 472.0, x1 + 8.0, n - 1, 4, pal.ink, 0.8, -1.0);
    // registration corners
    for &(cxx, cyy) in &[(60.0, 96.0), (540.0, 96.0), (60.0, 508.0), (540.0, 508.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    let _ = (tiers_up, tiers_dn);
    pm
}

// ---------------------------------------------------------------------------
// 4. RADAR PROFILE — polygonal grid rings and spokes, a dashed reference
//    profile, the data polygon as a soft wash under a solid outline with
//    vertex dots, the maximum vertex accented, and a scale on the
//    twelve-o'clock axis.
// ---------------------------------------------------------------------------

fn radar(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let nax = 5 + rng.below(3); // 5..7
    let cx = 300.0;
    let cy = 302.0;
    let r = 206.0;
    let ang = |k: usize| -> f32 { -PI / 2.0 + TAU * k as f32 / nax as f32 };
    let vtx = |k: usize, rr: f32| -> (f32, f32) { (cx + rr * ang(k).cos(), cy + rr * ang(k).sin()) };
    // inner disc wash
    let p0 = solid_a(pal.ink, 0.03);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(r * 0.55), &p0);
    // grid rings (closed polygons)
    for g in 1..=4 {
        let rr = r * g as f32 / 4.0;
        let mut pts: Vec<(f32, f32)> = (0..nax).map(|k| vtx(k, rr)).collect();
        pts.push(vtx(0, rr));
        let p = solid_a(pal.muted, 0.30);
        polyline(&mut pm, &sp(&pts), s2(1.1), &p);
    }
    // spokes + tick marks
    for k in 0..nax {
        let (vx, vy) = vtx(k, r);
        let p = solid_a(pal.muted, 0.35);
        line(&mut pm, s2(cx), s2(cy), s2(vx), s2(vy), s2(1.0), &p);
        for t in 1..=4 {
            let rt = r * t as f32 / 4.0;
            let a = ang(k);
            let px = -a.sin();
            let py = a.cos();
            line(
                &mut pm,
                s2(cx + rt * a.cos() - 4.0 * px),
                s2(cy + rt * a.sin() - 4.0 * py),
                s2(cx + rt * a.cos() + 4.0 * px),
                s2(cy + rt * a.sin() + 4.0 * py),
                s2(1.0),
                &solid_a(pal.muted, 0.5),
            );
        }
    }
    // axis end labels: ring + dot
    for k in 0..nax {
        let (vx, vy) = vtx(k, r + 18.0);
        stroke_circle(&mut pm, s2(vx), s2(vy), s2(5.0), s2(1.4), &solid_a(pal.ink, 0.75));
        fill_circle(&mut pm, s2(vx), s2(vy), s2(1.6), &solid_a(pal.ink, 0.75));
    }
    // reference polygon, dashed
    let mut refp: Vec<(f32, f32)> = (0..nax)
        .map(|k| vtx(k, r * rng.uniform_f32(0.52, 0.72)))
        .collect();
    refp.push(refp[0]);
    dashed(&mut pm, &refp, 1.2, pal.muted, 0.6, 5, 4);
    // data polygon: values
    let vals: Vec<f32> = (0..nax).map(|_| rng.uniform_f32(0.24, 0.98)).collect();
    let mut data: Vec<(f32, f32)> = (0..nax).map(|k| vtx(k, r * vals[k])).collect();
    data.push(data[0]);
    // soft wash under the data polygon
    for &(ww, aa) in &[(46.0f32, 0.05f32), (22.0, 0.05)] {
        let p = solid_a(pal.ink, aa);
        polyline(&mut pm, &sp(&data), s2(ww), &p);
    }
    polyline(&mut pm, &sp(&data), s2(2.8), &ink);
    // vertex dots; the maximum accented
    let kmax = vals
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(k, _)| k)
        .unwrap_or(0);
    for k in 0..nax {
        let (vx, vy) = vtx(k, r * vals[k]);
        if k == kmax {
            fill_circle(&mut pm, s2(vx), s2(vy), s2(4.4), &acc);
            stroke_circle(&mut pm, s2(vx), s2(vy), s2(8.5), s2(1.6), &acc);
        } else {
            fill_circle(&mut pm, s2(vx), s2(vy), s2(3.0), &ink);
        }
    }
    // scale ticks along the 12 o'clock axis
    for t in 1..=4 {
        let yy = cy - r * t as f32 / 4.0;
        line(&mut pm, s2(cx - 8.0), s2(yy), s2(cx + 8.0), s2(yy), s2(1.2), &solid_a(pal.ink, 0.7));
    }
    // center + registration corners
    fill_circle(&mut pm, s2(cx), s2(cy), s2(3.0), &ink);
    for &(cxx, cyy) in &[(58.0, 86.0), (542.0, 86.0), (58.0, 516.0), (542.0, 516.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 5. SCATTER CLOUD — a framed, gridded scatter with a regression line inside
//    a strip-filled confidence band, dot-mapped clusters, and three marked
//    outliers ringed in accent with leader elbows to the margin.
// ---------------------------------------------------------------------------

fn scatter(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 92.0;
    let x1 = 508.0;
    let y0 = 110.0;
    let y1 = 486.0;
    let w = x1 - x0;
    let h = y1 - y0;
    // gridlines
    let grid = solid_a(pal.muted, 0.13);
    for i in 0..=6 {
        let xx = x0 + w * i as f32 / 6.0;
        line(&mut pm, s2(xx), s2(y0), s2(xx), s2(y1), s2(0.9), &grid);
    }
    for j in 0..=5 {
        let yy = y0 + h * j as f32 / 5.0;
        line(&mut pm, s2(x0), s2(yy), s2(x1), s2(yy), s2(0.9), &grid);
    }
    // data: y = a + b x with noise, plus a second fainter cluster
    let a = rng.uniform_f32(0.58, 0.74);
    let b = rng.uniform_f32(0.16, 0.34);
    let n = 68 + rng.below(26);
    let mut pts: Vec<(f32, f32, bool)> = Vec::new(); // (u, v, outlier)
    for _ in 0..n {
        let u = rng.uniform_f32(0.02, 0.98);
        let noise = rng.uniform_f32(-0.16, 0.16) + rng.uniform_f32(-0.06, 0.06);
        let v = (a + b * u + noise).clamp(0.02, 0.98);
        pts.push((u, v, false));
    }
    // mark the 3 largest residuals as outliers
    {
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_by(|&i1, &i2| {
            let r1 = (pts[i1].1 - (a + b * pts[i1].0)).abs();
            let r2 = (pts[i2].1 - (a + b * pts[i2].0)).abs();
            r2.partial_cmp(&r1).unwrap_or(std::cmp::Ordering::Equal)
        });
        for &k in idx.iter().take(3) {
            pts[k].2 = true;
        }
    }
    // second ghost cluster, muted
    let ca = rng.uniform_f32(0.24, 0.38);
    let cb = rng.uniform_f32(-0.28, -0.12);
    for _ in 0..18 {
        let u = rng.uniform_f32(0.05, 0.95);
        let v = (ca + cb * u + rng.uniform_f32(-0.05, 0.05)).clamp(0.03, 0.97);
        let p = solid_a(pal.muted, 0.4);
        fill_circle(&mut pm, s2(x0 + u * w), s2(y1 - v * h), s2(2.2), &p);
    }
    // confidence band: strips between lo/hi around the fit
    let band_k = rng.uniform_f32(0.05, 0.10);
    let mut x = x0;
    while x <= x1 {
        let u = (x - x0) / w;
        let cen = a + b * u;
        let spread = band_k * (1.4 - (u - 0.5).abs());
        let lo = y1 - (cen - spread).clamp(0.0, 1.0) * h;
        let hi = y1 - (cen + spread).clamp(0.0, 1.0) * h;
        if hi < lo {
            let p = solid_a(pal.ink, 0.055);
            fill_rect(&mut pm, s2(x), s2(hi), s2(3.0), s2((lo - hi).max(1.0)), &p);
        }
        x += 3.0;
    }
    // regression line
    let fit: Vec<(f32, f32)> = (0..=20)
        .map(|q| {
            let u = q as f32 / 20.0;
            (x0 + u * w, y1 - (a + b * u).clamp(0.0, 1.0) * h)
        })
        .collect();
    polyline(&mut pm, &sp(&fit), s2(2.8), &ink);
    // data dots
    for &(u, v, out) in &pts {
        let (dx, dy) = (x0 + u * w, y1 - v * h);
        if !out {
            let r = rng.uniform_f32(2.6, 4.0);
            let alpha = rng.uniform_f32(0.55, 0.95);
            let p = solid_a(pal.ink, alpha);
            fill_circle(&mut pm, s2(dx), s2(dy), s2(r), &p);
        }
    }
    // outliers: accent ring + leader elbow to the top or bottom margin
    for (k, &(u, v, out)) in pts.iter().enumerate() {
        if !out {
            continue;
        }
        let (dx, dy) = (x0 + u * w, y1 - v * h);
        stroke_circle(&mut pm, s2(dx), s2(dy), s2(8.0), s2(2.0), &acc);
        fill_circle(&mut pm, s2(dx), s2(dy), s2(2.6), &acc);
        // leader elbow
        let up = dy > 300.0;
        let ly = if up { y0 - 14.0 } else { y1 + 14.0 };
        let lx = (dx + 30.0 * (k as f32 - 1.5)).clamp(x0, x1);
        let lead = solid_a(pal.accent, 0.75);
        line(&mut pm, s2(dx), s2(dy + if up { -8.0 } else { 8.0 }), s2(dx), s2(ly + if up { 10.0 } else { -10.0 }), s2(1.4), &lead);
        line(&mut pm, s2(dx), s2(ly + if up { 10.0 } else { -10.0 }), s2(lx), s2(ly + if up { 10.0 } else { -10.0 }), s2(1.4), &lead);
        line(&mut pm, s2(lx), s2(ly + if up { 10.0 } else { -10.0 }), s2(lx), s2(ly), s2(1.4), &lead);
        fill_circle(&mut pm, s2(lx), s2(ly - 3.0), s2(2.4), &lead);
    }
    // frame + axis ticks
    stroke_rect(&mut pm, s2(x0), s2(y0), s2(w), s2(h), s2(2.0), &ink);
    for i in 0..=6 {
        let xx = x0 + w * i as f32 / 6.0;
        line(&mut pm, s2(xx), s2(y1), s2(xx), s2(y1 + 6.0), s2(1.2), &ink);
    }
    for j in 0..=5 {
        let yy = y0 + h * j as f32 / 5.0;
        line(&mut pm, s2(x0 - 6.0), s2(yy), s2(x0), s2(yy), s2(1.2), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. BUBBLE PACK — a quadrant chart: dashed median cross, filled bubbles of
//    varied size with stem ticks to the axes, corner count clusters, and
//    the single largest bubble accented with a halo ring.
// ---------------------------------------------------------------------------

fn bubble(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 84.0;
    let x1 = 516.0;
    let y0 = 108.0;
    let y1 = 492.0;
    let w = x1 - x0;
    let h = y1 - y0;
    let mx = x0 + w * rng.uniform_f32(0.42, 0.58);
    let my = y0 + h * rng.uniform_f32(0.42, 0.58);
    // gridlines + median cross (dashed)
    let grid = solid_a(pal.muted, 0.13);
    for i in 1..4 {
        let xx = x0 + w * i as f32 / 4.0;
        line(&mut pm, s2(xx), s2(y0), s2(xx), s2(y1), s2(0.9), &grid);
    }
    for j in 1..4 {
        let yy = y0 + h * j as f32 / 4.0;
        line(&mut pm, s2(x0), s2(yy), s2(x1), s2(yy), s2(0.9), &grid);
    }
    let med: Vec<(f32, f32)> = (0..=24)
        .map(|q| (mx, y0 + h * q as f32 / 24.0))
        .collect();
    dashed(&mut pm, &med, 1.2, pal.muted, 0.5, 4, 4);
    let med2: Vec<(f32, f32)> = (0..=24)
        .map(|q| (x0 + w * q as f32 / 24.0, my))
        .collect();
    dashed(&mut pm, &med2, 1.2, pal.muted, 0.5, 4, 4);
    // bubbles
    let nb = 13 + rng.below(6);
    let mut bubbles: Vec<(f32, f32, f32)> = Vec::new();
    for _ in 0..nb {
        let bx = x0 + rng.uniform_f32(0.05, 0.95) * w;
        let by = y0 + rng.uniform_f32(0.05, 0.95) * h;
        let br = (7.0 + 19.0 * rng.f64().powf(2.2) as f32).max(6.0);
        bubbles.push((bx, by, br));
    }
    let big = bubbles
        .iter()
        .enumerate()
        .max_by(|a, b| {
            a.1 .2.partial_cmp(&b.1 .2).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(k, _)| k)
        .unwrap_or(0);
    for (k, &(bx, by, br)) in bubbles.iter().enumerate() {
        if k == big {
            let f = solid_a(pal.accent, 0.38);
            fill_circle(&mut pm, s2(bx), s2(by), s2(br), &f);
            stroke_circle(&mut pm, s2(bx), s2(by), s2(br), s2(2.4), &acc);
            stroke_circle(&mut pm, s2(bx), s2(by), s2(br + 7.0), s2(1.3), &solid_a(pal.accent, 0.55));
        } else {
            let f = solid_a(pal.ink, 0.30);
            fill_circle(&mut pm, s2(bx), s2(by), s2(br), &f);
            stroke_circle(&mut pm, s2(bx), s2(by), s2(br), s2(1.6), &ink);
        }
        // stem tick toward the nearest axis (label proxy)
        let stem = solid_a(pal.muted, 0.45);
        if by < my {
            line(&mut pm, s2(bx), s2(by + br + 2.0), s2(bx), s2(by + br + 9.0), s2(1.2), &stem);
        } else {
            line(&mut pm, s2(bx), s2(by - br - 2.0), s2(bx), s2(by - br - 9.0), s2(1.2), &stem);
        }
        fill_circle(&mut pm, s2(bx), s2(by), s2(2.0), &ink);
    }
    // corner count clusters (quadrant tallies)
    for &(qx, qy) in &[(x0 + 26.0, y0 + 26.0), (x1 - 26.0, y0 + 26.0), (x0 + 26.0, y1 - 26.0), (x1 - 26.0, y1 - 26.0)] {
        let cnt = bubbles
            .iter()
            .filter(|&&(bx, by, _)| {
                (if qx < 300.0 { bx < mx } else { bx > mx }) && (if qy < 300.0 { by < my } else { by > my })
            })
            .count();
        stroke_rect(&mut pm, s2(qx - 13.0), s2(qy - 13.0), s2(26.0), s2(26.0), s2(1.1), &solid_a(pal.muted, 0.6));
        let n_dots = (cnt + 2).min(9);
        for k in 0..n_dots {
            let dx = -6.0 + 6.0 * (k % 3) as f32;
            let dy = -6.0 + 6.0 * (k / 3) as f32;
            fill_circle(&mut pm, s2(qx + dx), s2(qy + dy), s2(1.5), &solid_a(pal.ink, 0.8));
        }
    }
    // frame + axis ticks
    stroke_rect(&mut pm, s2(x0), s2(y0), s2(w), s2(h), s2(2.0), &ink);
    for i in 0..=8 {
        let xx = x0 + w * i as f32 / 8.0;
        line(&mut pm, s2(xx), s2(y1), s2(xx), s2(y1 + 6.0), s2(1.2), &ink);
    }
    for j in 0..=8 {
        let yy = y0 + h * j as f32 / 8.0;
        line(&mut pm, s2(x0 - 6.0), s2(yy), s2(x0), s2(yy), s2(1.2), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. VIOLIN SWARM — a row of violin shapes: mirrored density outlines over
//    strip-filled bodies, a small IQR box with median, swarm dots drawn
//    from the same distribution, one violin accented, and a category ruler.
// ---------------------------------------------------------------------------

fn violin(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let nv = 4 + rng.below(2); // 4..5
    let x0 = 84.0;
    let x1 = 516.0;
    let band = (x1 - x0) / nv as f32;
    let y0 = 116.0;
    let y1 = 452.0;
    let yh = y1 - y0;
    let acc_v = rng.below(nv);
    for v in 0..nv {
        let cx = x0 + band * (v as f32 + 0.5);
        let maxw = band * rng.uniform_f32(0.30, 0.42);
        // density: two gaussian bumps
        let m1 = rng.uniform_f32(0.18, 0.44);
        let m2 = rng.uniform_f32(0.52, 0.86);
        let s1 = rng.uniform_f32(0.08, 0.16);
        let sig2 = rng.uniform_f32(0.10, 0.22);
        let a1 = rng.uniform_f32(0.6, 1.0);
        let a2 = rng.uniform_f32(0.4, 0.9);
        let dens = |u: f32| -> f32 {
            let g1 = a1 * (-((u - m1) / s1) * ((u - m1) / s1)).exp();
            let g2 = a2 * (-((u - m2) / sig2) * ((u - m2) / sig2)).exp();
            (g1 + g2).min(1.6)
        };
        // body fill: horizontal strips
        let fill_a = if v == acc_v { 0.10 } else { 0.07 };
        let fill_c = if v == acc_v { pal.accent } else { pal.ink };
        let mut u = 0.0;
        while u <= 1.0 {
            let hw = dens(u) / 1.6 * maxw;
            let y = y0 + u * yh;
            let p = solid_a(fill_c, fill_a);
            fill_rect(&mut pm, s2(cx - hw), s2(y), s2((2.0 * hw).max(1.0)), s2(yh / 130.0 + 1.0), &p);
            u += 1.0 / 130.0;
        }
        // mirrored outlines
        for sgn in [-1.0f32, 1.0] {
            let pts: Vec<(f32, f32)> = (0..=130)
                .map(|k| {
                    let u = k as f32 / 130.0;
                    (cx + sgn * dens(u) / 1.6 * maxw, y0 + u * yh)
                })
                .collect();
            let ow = if v == acc_v { 2.4 } else { 2.0 };
            polyline(&mut pm, &sp(&pts), s2(ow), if v == acc_v { &acc } else { &ink });
        }
        // IQR box + median
        let q1 = m1.min(m2) + 0.05;
        let q3 = (m1.max(m2) - 0.05).max(q1 + 0.1);
        let bw = dens((q1 + q3) / 2.0) / 1.6 * maxw;
        let boxp = solid_a(pal.ink, 0.10);
        fill_rect(&mut pm, s2(cx - bw * 0.5), s2(y0 + q1 * yh), s2(bw), s2((q3 - q1) * yh), &boxp);
        stroke_rect(&mut pm, s2(cx - bw * 0.5), s2(y0 + q1 * yh), s2(bw), s2((q3 - q1) * yh), s2(1.8), &ink);
        let med = q1 + (q3 - q1) * rng.uniform_f32(0.35, 0.65);
        let mp = if v == acc_v { &acc } else { &ink };
        line(&mut pm, s2(cx - bw * 0.5), s2(y0 + med * yh), s2(cx + bw * 0.5), s2(y0 + med * yh), s2(3.0), mp);
        // swarm dots sampled from the density (rejection, bounded)
        let mut tries = 0;
        let mut placed = 0;
        while placed < 22 && tries < 300 {
            tries += 1;
            let uu = rng.uniform_f32(0.0, 1.0);
            if rng.f64() < (dens(uu) / 1.6) as f64 {
                let jx = cx + rng.uniform_f32(-1.0, 1.0) * maxw * 0.18;
                let p = solid_a(pal.ink, 0.6);
                fill_circle(&mut pm, s2(jx), s2(y0 + uu * yh), s2(2.0), &p);
                placed += 1;
            }
        }
    }
    // category ruler + frame line
    line(&mut pm, s2(x0 - 10.0), s2(y1 + 22.0), s2(x1 + 10.0), s2(y1 + 22.0), s2(2.0), &ink);
    for v in 0..nv {
        let cx = x0 + band * (v as f32 + 0.5);
        line(&mut pm, s2(cx), s2(y1 + 22.0), s2(cx), s2(y1 + 30.0), s2(1.4), &ink);
        for k in 0..=v {
            if k < 5 {
                fill_circle(&mut pm, s2(cx), s2(y1 + 40.0 + 5.0 * k as f32), s2(1.4), &solid_a(pal.ink, 0.75));
            }
        }
    }
    // top frame line + gridlines
    line(&mut pm, s2(x0 - 10.0), s2(y0 - 8.0), s2(x1 + 10.0), s2(y0 - 8.0), s2(1.6), &solid_a(pal.muted, 0.6));
    let grid = solid_a(pal.muted, 0.12);
    for j in 1..=3 {
        let yy = y0 + yh * j as f32 / 4.0;
        line(&mut pm, s2(x0 - 10.0), s2(yy), s2(x1 + 10.0), s2(yy), s2(0.9), &grid);
    }
    pm
}

// ---------------------------------------------------------------------------
// 8. SANKEY FLOW — energy losing width along four stages: ribbon bodies
//    strip-filled between smoothstep edges, ink nodes as vertical bars,
//    the heat-loss branch sagging to the bottom in accent, and a remaining
//    energy ruler under the last stage.
// ---------------------------------------------------------------------------

fn sankey(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let total = 260.0; // full flow height
    let yc = 264.0; // main flow centerline
    let stages_x = [104.0f32, 240.0, 376.0, 506.0];
    // stage node structure: fractions per stage (sum to 1), stage 0 = single
    let counts = [1usize, 3, 3, 2];
    let mut nodes: Vec<Vec<(f32, f32, f32)>> = Vec::new(); // (y_top, y_bot, is_loss)
    let mut fracs: Vec<Vec<f32>> = Vec::new();
    for (s, &c) in counts.iter().enumerate() {
        let mut f = Vec::new();
        if s == 0 {
            f.push(1.0);
        } else {
            let mut raw: Vec<f32> = (0..c).map(|_| rng.uniform_f32(0.3, 1.0)).collect();
            let sum: f32 = raw.iter().sum();
            for v in raw.iter_mut() {
                *v /= sum;
            }
            raw[c - 1] = (raw[c - 1] * 0.55).max(0.08); // last node = the loss sink
            let sum2: f32 = raw.iter().sum();
            for v in raw.iter_mut() {
                *v /= sum2;
            }
            f = raw;
        }
        fracs.push(f.clone());
        // place nodes: non-loss stacked around yc, loss node parked at bottom
        let mut placed_nodes = Vec::new();
        let nmain = if s == 0 { 1 } else { c - 1 };
        if s == 0 {
            placed_nodes.push((yc - total / 2.0, yc + total / 2.0, 0.0f32));
        } else {
            let mut y = yc - total / 2.0;
            for k in 0..nmain {
                let hgt = f[k] * total;
                placed_nodes.push((y, y + hgt, 0.0));
                y += hgt + 10.0;
            }
            // loss node at the bottom right of the stage
            let lh = f[c - 1] * total;
            placed_nodes.push((462.0, 462.0 + lh, 1.0));
        }
        nodes.push(placed_nodes);
    }
    // flows between consecutive stages: each source node splits to targets
    let node_w = 10.0;
    let draw_ribbon = |pm: &mut Pixmap,
                       xa: f32,
                       ya0: f32,
                       ya1: f32,
                       xb: f32,
                       yb0: f32,
                       yb1: f32,
                       c: Rgb,
                       alpha: f32| {
        let mut x = xa;
        while x <= xb {
            let t = ((x - xa) / (xb - xa).max(1e-6)).clamp(0.0, 1.0);
            let sm = t * t * (3.0 - 2.0 * t);
            let top = ya0 + (yb0 - ya0) * sm;
            let bot = ya1 + (yb1 - ya1) * sm;
            let p = solid_a(c, alpha);
            fill_rect(pm, s2(x), s2(top), s2(2.4), s2((bot - top).max(1.0)), &p);
            x += 2.4;
        }
    };
    for s in 0..3 {
        for i in 0..nodes[s].len() {
            let mut off_a = nodes[s][i].0;
            let src_h = nodes[s][i].1 - nodes[s][i].0;
            let ntar = nodes[s + 1].len();
            let mut w: Vec<f32> = Vec::new();
            for _ in 0..ntar {
                w.push(rng.uniform_f32(0.25, 1.0));
            }
            let wsum: f32 = w.iter().sum();
            for v in w.iter_mut() {
                *v /= wsum;
            }
            let mut off_b: Vec<f32> = nodes[s + 1].iter().map(|&n| n.0).collect();
            for (j, &wj) in w.iter().enumerate() {
                if wj < 0.02 {
                    continue;
                }
                let a_h = src_h * wj;
                let (ta, tb) = (off_a, off_a + a_h);
                let (nt0, nt1, nloss) = nodes[s + 1][j];
                let b_h = (nt1 - nt0) * wj;
                let (bb0, bb1) = (off_b[j], off_b[j] + b_h);
                let c = if nloss > 0.5 { pal.accent } else { pal.ink };
                let alpha = if nloss > 0.5 { 0.32 } else { 0.20 };
                draw_ribbon(&mut pm, stages_x[s] + node_w, ta, tb, stages_x[s + 1], bb0, bb1, c, alpha);
                off_a += a_h;
                off_b[j] += b_h;
            }
        }
    }
    // node bars
    for s in 0..4 {
        for &(nt0, nt1, nloss) in &nodes[s] {
            let p = if nloss > 0.5 { solid_a(pal.accent, 0.9) } else { solid(pal.ink) };
            fill_rect(&mut pm, s2(stages_x[s]), s2(nt0), s2(node_w), s2((nt1 - nt0).max(2.0)), &p);
        }
    }
    // remaining-energy ruler under the last stage
    let out_h: f32 = fracs[3].iter().take(counts[3] - 1).sum::<f32>() * total;
    let ry = 528.0;
    line(&mut pm, s2(stages_x[3] - 40.0), s2(ry), s2(stages_x[3] + 40.0), s2(ry), s2(1.8), &ink);
    line(
        &mut pm,
        s2(stages_x[3] - 40.0),
        s2(ry - 4.0),
        s2(stages_x[3] - 40.0),
        s2(ry + 4.0),
        s2(1.4),
        &ink,
    );
    let rp = solid_a(pal.ink, 0.8);
    let out_frac = (out_h / total).min(1.0);
    let ex = stages_x[3] - 40.0 + 80.0 * out_frac;
    line(&mut pm, s2(ex), s2(ry - 6.0), s2(ex), s2(ry + 6.0), s2(2.2), &rp);
    fill_circle(&mut pm, s2(ex), s2(ry), s2(2.6), &acc);
    // loss callout: dashed drop from the last loss node to the ruler zone
    let (lt0, _, _) = nodes[3][counts[3] - 1];
    let drop: Vec<(f32, f32)> = (0..=6)
        .map(|q| (stages_x[3] + node_w + 6.0, lt0 + 8.0 + (508.0 - lt0) * q as f32 / 6.0))
        .collect();
    dashed(&mut pm, &drop, 1.2, pal.accent, 0.5, 3, 4);
    // top stage ruler
    ruler(&mut pm, stages_x[0] - 20.0, 100.0, stages_x[3] + 40.0, 4, 2, pal.muted, 0.6, -1.0);
    pm
}

// ---------------------------------------------------------------------------
// 9. BAR FIELD — sorted descending bars over gridlines with error T-ticks
//    above each head, value dots, one bar accented, and a count ruler.
// ---------------------------------------------------------------------------

fn bars(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let nb = 14 + rng.below(5);
    let x0 = 84.0;
    let x1 = 516.0;
    let w = x1 - x0;
    let base = 470.0;
    let top_lim = 128.0;
    // heights sorted descending
    let mut hs: Vec<f32> = (0..nb)
        .map(|i| {
            let u = 1.0 - i as f32 / nb as f32;
            (u.powf(0.85) * (0.75 + 0.25 * rng.f64() as f32)).max(0.06)
        })
        .collect();
    hs.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let acc_i = rng.below(nb.min(4));
    // horizontal gridlines
    let grid = solid_a(pal.muted, 0.14);
    for j in 0..=5 {
        let yy = base + (top_lim - base) * j as f32 / 5.0;
        line(&mut pm, s2(x0 - 10.0), s2(yy), s2(x1 + 10.0), s2(yy), s2(0.9), &grid);
    }
    let bw = w / nb as f32;
    for (i, &hh) in hs.iter().enumerate() {
        let bx = x0 + bw * i as f32 + bw * 0.16;
        let bh = (base - top_lim) * hh;
        let by = base - bh;
        let p = if i == acc_i { solid_a(pal.accent, 0.9) } else { solid_a(pal.ink, 0.82) };
        fill_rect(&mut pm, s2(bx), s2(by), s2(bw * 0.68), s2(bh), &p);
        // error tick: vertical + caps
        let eh = rng.uniform_f32(8.0, 26.0);
        let ecol = if i == acc_i { &acc } else { &ink };
        line(&mut pm, s2(bx + bw * 0.34), s2(by - eh), s2(bx + bw * 0.34), s2(by - 3.0), s2(2.4), ecol);
        for &yy in &[by - eh, by - 3.0] {
            line(&mut pm, s2(bx + bw * 0.34 - 5.5), s2(yy), s2(bx + bw * 0.34 + 5.5), s2(yy), s2(2.4), ecol);
        }
        // value dot
        fill_circle(&mut pm, s2(bx + bw * 0.34), s2(by - eh - 7.0), s2(2.4), ecol);
    }
    // baseline + axis ticks
    line(&mut pm, s2(x0 - 10.0), s2(base), s2(x1 + 10.0), s2(base), s2(2.6), &ink);
    for i in 0..=nb {
        let xx = x0 + bw * i as f32;
        line(&mut pm, s2(xx), s2(base), s2(xx), s2(base + 6.0), s2(1.2), &ink);
    }
    // count ruler at the bottom
    ruler(&mut pm, x0 - 10.0, 508.0, x1 + 10.0, nb, 5, pal.ink, 0.7, -1.0);
    pm
}

// ---------------------------------------------------------------------------
// 10. BOX GRID — a row of boxplots: filled boxes with sample dots inside,
//     heavy medians, whisker caps, dashed fence ticks beyond the whiskers,
//     open outlier dots, one box accented, axis ruler and gridlines.
// ---------------------------------------------------------------------------

fn boxplot(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let nb = 5 + rng.below(3); // 5..7
    let x0 = 84.0;
    let x1 = 516.0;
    let band = (x1 - x0) / nb as f32;
    let y0 = 124.0;
    let y1 = 452.0;
    let acc_i = rng.below(nb);
    // horizontal gridlines
    let grid = solid_a(pal.muted, 0.13);
    for j in 0..=5 {
        let yy = y0 + (y1 - y0) * j as f32 / 5.0;
        line(&mut pm, s2(x0 - 10.0), s2(yy), s2(x1 + 10.0), s2(yy), s2(0.9), &grid);
    }
    for i in 0..nb {
        let cx = x0 + band * (i as f32 + 0.5);
        let q1 = rng.uniform_f32(0.30, 0.52);
        let q3 = rng.uniform_f32(0.56, 0.80);
        let iqr = (q3 - q1).max(0.1);
        let med = q1 + iqr * rng.uniform_f32(0.3, 0.7);
        let wlo = (q1 - 1.5 * iqr).max(0.04);
        let whi = (q3 + 1.5 * iqr).min(0.96);
        let flo = (q1 - 3.0 * iqr).max(0.02);
        let fhi = (q3 + 3.0 * iqr).min(0.98);
        let y = |v: f32| y0 + (y1 - y0) * (1.0 - v);
        let boxw = band * 0.46;
        // box fill + outline
        let fill_c = if i == acc_i { pal.accent } else { pal.ink };
        let fa = if i == acc_i { 0.20 } else { 0.14 };
        let fp = solid_a(fill_c, fa);
        fill_rect(&mut pm, s2(cx - boxw / 2.0), s2(y(q3)), s2(boxw), s2(y(q1) - y(q3)), &fp);
        let op = if i == acc_i { &acc } else { &ink };
        stroke_rect(&mut pm, s2(cx - boxw / 2.0), s2(y(q3)), s2(boxw), s2(y(q1) - y(q3)), s2(2.2), op);
        // median
        line(&mut pm, s2(cx - boxw / 2.0), s2(y(med)), s2(cx + boxw / 2.0), s2(y(med)), s2(3.2), op);
        // sample dots inside the box
        for _ in 0..7 {
            let uu = rng.uniform_f32(q1, q3);
            let jx = cx + rng.uniform_f32(-1.0, 1.0) * boxw * 0.34;
            let dp = solid_a(pal.ink, 0.5);
            fill_circle(&mut pm, s2(jx), s2(y(uu)), s2(2.0), &dp);
        }
        // whiskers + caps
        let wp = if i == acc_i { &acc } else { &ink };
        line(&mut pm, s2(cx), s2(y(whi)), s2(cx), s2(y(q3)), s2(2.4), wp);
        line(&mut pm, s2(cx), s2(y(q1)), s2(cx), s2(y(wlo)), s2(2.4), wp);
        for &wy in &[whi, wlo] {
            line(&mut pm, s2(cx - 8.0), s2(y(wy)), s2(cx + 8.0), s2(y(wy)), s2(2.4), wp);
        }
        // fences: dashed vertical tick marks
        for &(fy, up) in &[(fhi, true), (flo, false)] {
            let seg: Vec<(f32, f32)> = (0..=5)
                .map(|q| (cx, y(fy) + if up { -1.0 } else { 1.0 } * 10.0 * q as f32 / 5.0))
                .collect();
            dashed(&mut pm, &seg, 1.6, pal.muted, 0.7, 2, 2);
            line(&mut pm, s2(cx - 6.0), s2(y(fy)), s2(cx + 6.0), s2(y(fy)), s2(1.8), &solid_a(pal.muted, 0.8));
        }
        // outliers beyond fences: open rings
        for _ in 0..2 + rng.below(3) {
            let side = rng.bernoulli(0.5);
            let ov = if side {
                rng.uniform_f32(fhi + 0.01, 0.99)
            } else {
                rng.uniform_f32(0.01, flo - 0.01)
            };
            if ov > 0.0 && ov < 1.0 {
                let ox = cx + rng.uniform_f32(-8.0, 8.0);
                stroke_circle(&mut pm, s2(ox), s2(y(ov)), s2(3.2), s2(1.8), &ink);
            }
        }
        // category tick
        line(&mut pm, s2(cx), s2(y1 + 20.0), s2(cx), s2(y1 + 28.0), s2(1.4), &ink);
    }
    // axis
    line(&mut pm, s2(x0 - 10.0), s2(y1 + 20.0), s2(x1 + 10.0), s2(y1 + 20.0), s2(2.0), &ink);
    for j in 0..=5 {
        let yy = y0 + (y1 - y0) * j as f32 / 5.0;
        line(&mut pm, s2(x0 - 16.0), s2(yy), s2(x0 - 10.0), s2(yy), s2(1.2), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 11. FORCE GRAPH — a laid-out network of three communities: spring and
//     repulsion iterations from the Pcg64 stream, convex hulls washed around
//     each community, in-community edges in ink, the rare bridge edges in
//     accent, hub nodes ringed.
// ---------------------------------------------------------------------------

fn network(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let acc = solid(pal.accent);
    let ncom = 3usize;
    let centers = [(180.0f32, 200.0f32), (420.0, 210.0), (300.0, 420.0)];
    let mut px: Vec<f32> = Vec::new();
    let mut py: Vec<f32> = Vec::new();
    let mut com: Vec<usize> = Vec::new();
    for c in 0..ncom {
        let n = 8 + rng.below(4);
        for _ in 0..n {
            let a = rng.uniform_f32(0.0, TAU);
            let rr = rng.uniform_f32(0.0, 62.0);
            px.push(centers[c].0 + rr * a.cos());
            py.push(centers[c].1 + rr * a.sin() * 0.86);
            com.push(c);
        }
    }
    let n = px.len();
    // edges: ring within community + random chords + bridges
    let mut ex: Vec<usize> = Vec::new();
    let mut ey: Vec<usize> = Vec::new();
    let mut bridge: Vec<bool> = Vec::new();
    for c in 0..ncom {
        let idx: Vec<usize> = (0..n).filter(|&i| com[i] == c).collect();
        let m = idx.len();
        for k in 0..m {
            ex.push(idx[k]);
            ey.push(idx[(k + 1) % m]);
            bridge.push(false);
        }
        for _ in 0..(m / 2) {
            let a = idx[rng.below(m)];
            let b = idx[rng.below(m)];
            if a != b {
                ex.push(a);
                ey.push(b);
                bridge.push(false);
            }
        }
    }
    // bridges between communities
    for _ in 0..3 {
        let c1 = rng.below(ncom);
        let mut c2 = rng.below(ncom);
        if c2 == c1 {
            c2 = (c1 + 1) % ncom;
        }
        let i1 = (0..n).filter(|&i| com[i] == c1).nth(rng.below(n / ncom)).unwrap_or(0);
        let i2 = (0..n).filter(|&i| com[i] == c2).nth(rng.below(n / ncom)).unwrap_or(0);
        ex.push(i1);
        ey.push(i2);
        bridge.push(true);
    }
    // force relaxation
    for _ in 0..70 {
        let mut fx = vec![0.0f32; n];
        let mut fy = vec![0.0f32; n];
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let dx = px[i] - px[j];
                let dy = py[i] - py[j];
                let d2 = dx * dx + dy * dy + 40.0;
                let d = d2.sqrt();
                let rep = 1400.0 / d2;
                fx[i] += rep * dx / d;
                fy[i] += rep * dy / d;
            }
        }
        for k in 0..ex.len() {
            let (i, j) = (ex[k], ey[k]);
            let dx = px[j] - px[i];
            let dy = py[j] - py[i];
            let d = (dx * dx + dy * dy).sqrt().max(1.0);
            let rest = if bridge[k] { 210.0 } else { 58.0 };
            let f = (d - rest) * 0.06;
            let ux = f * dx / d;
            let uy = f * dy / d;
            fx[i] += ux;
            fy[i] += uy;
            fx[j] -= ux;
            fy[j] -= uy;
        }
        for i in 0..n {
            // gravity to community anchor + plate center
            fx[i] += (centers[com[i]].0 - px[i]) * 0.012 + (300.0 - px[i]) * 0.004;
            fy[i] += (centers[com[i]].1 - py[i]) * 0.012 + (300.0 - py[i]) * 0.004;
            px[i] = (px[i] + fx[i].clamp(-6.0, 6.0)).clamp(70.0, 530.0);
            py[i] = (py[i] + fy[i].clamp(-6.0, 6.0)).clamp(80.0, 520.0);
        }
    }
    // convex hull per community (gift wrapping)
    let hull_of = |pts: &Vec<(f32, f32)>| -> Vec<(f32, f32)> {
        if pts.len() < 3 {
            return pts.clone();
        }
        let mut hull = Vec::new();
        let mut l = 0usize;
        for (k, p) in pts.iter().enumerate() {
            if p.0 < pts[l].0 {
                l = k;
            }
        }
        let mut p = l;
        loop {
            hull.push(pts[p]);
            let mut q = (p + 1) % pts.len();
            for r in 0..pts.len() {
                let a = pts[p];
                let b = pts[q];
                let c = pts[r];
                let cross = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
                if cross < -1e-9 {
                    q = r;
                }
            }
            p = q;
            if p == l {
                break;
            }
            if hull.len() > pts.len() + 2 {
                break;
            }
        }
        hull
    };
    for c in 0..ncom {
        let pts: Vec<(f32, f32)> = (0..n)
            .filter(|&i| com[i] == c)
            .map(|i| (px[i], py[i]))
            .collect();
        let mut hull = hull_of(&pts);
        if hull.len() >= 3 {
            convex_fill(&mut pm, &hull, pal.muted, 0.085);
            convex_fill(&mut pm, &hull, pal.muted, 0.055);
            hull.push(hull[0]);
            let p2 = solid_a(pal.muted, 0.45);
            polyline(&mut pm, &sp(&hull), s2(1.5), &p2);
        }
    }
    // edges
    for k in 0..ex.len() {
        let (i, j) = (ex[k], ey[k]);
        if bridge[k] {
            line(&mut pm, s2(px[i]), s2(py[i]), s2(px[j]), s2(py[j]), s2(2.4), &acc);
        } else {
            let p = solid_a(pal.ink, 0.58);
            line(&mut pm, s2(px[i]), s2(py[i]), s2(px[j]), s2(py[j]), s2(2.0), &p);
        }
    }
    // nodes: hub degree ringed; bridge endpoints accented
    for i in 0..n {
        let deg = ex.iter().chain(ey.iter()).filter(|&&e| e == i).count();
        let r = 4.2 + (deg as f32 * 0.75).min(3.8);
        let is_bridge = (0..ex.len()).any(|k| bridge[k] && (ex[k] == i || ey[k] == i));
        let p = solid_a(pal.ink, 0.92);
        fill_circle(&mut pm, s2(px[i]), s2(py[i]), s2(r), &p);
        let p2 = solid_a(pal.ink, 0.55);
        fill_circle(&mut pm, s2(px[i]), s2(py[i]), s2(r * 0.55), &p2);
        if is_bridge {
            stroke_circle(&mut pm, s2(px[i]), s2(py[i]), s2(r + 4.0), s2(1.8), &acc);
        } else if deg >= 4 {
            stroke_circle(&mut pm, s2(px[i]), s2(py[i]), s2(r + 3.5), s2(1.2), &solid_a(pal.ink, 0.6));
        }
    }
    // frame ticks
    for &(cxx, cyy) in &[(58.0, 82.0), (542.0, 82.0), (58.0, 516.0), (542.0, 516.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 12. LATITUDE LINES — an orthographic globe wireframe: tilted latitudes
//     and meridians (front solid, back ghosted), two great-circle flight
//     arcs in ink and one in accent with airport dots, poles marked, and a
//     degree calibration ring outside the sphere.
// ---------------------------------------------------------------------------

fn great_circle(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let cx = 300.0;
    let cy = 300.0;
    let r = 196.0;
    let tilt = rng.uniform_f32(0.30, 0.52);
    // project a 3D point (x right, y up, z toward viewer) with x-axis tilt
    let proj = |x: f32, y: f32, z: f32| -> (f32, f32, f32) {
        let yy = y * tilt.cos() - z * tilt.sin();
        let zz = y * tilt.sin() + z * tilt.cos();
        (cx + x, cy - yy, zz)
    };
    let stroke_front_back = |pm: &mut Pixmap, pts3: &[(f32, f32, f32)], w: f32, c: Rgb, a_front: f32, a_back: f32| {
        let mut front: Vec<(f32, f32)> = Vec::new();
        let mut back: Vec<(f32, f32)> = Vec::new();
        let mut last_front = false;
        for (k, &(x, y, z)) in pts3.iter().enumerate() {
            let (px, py, zz) = proj(x, y, z);
            let is_front = zz > 0.0;
            if k > 0 && is_front != last_front {
                // boundary point: push to both
                front.push((px, py));
                back.push((px, py));
            }
            if is_front {
                front.push((px, py));
            } else {
                back.push((px, py));
            }
            last_front = is_front;
        }
        if back.len() > 1 {
            dashed(pm, &back, w * 0.8, c, a_back, 2, 4);
        }
        if front.len() > 1 {
            polyline(pm, &sp(&front), w, &solid_a(c, a_front));
        }
    };
    // sphere outline
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(2.4), &ink);
    // latitudes
    for k in -2..=2 {
        let phi = (k as f32) * PI / 6.0;
        let pts3: Vec<(f32, f32, f32)> = (0..=72)
            .map(|q| {
                let t = TAU * q as f32 / 72.0;
                (r * phi.cos() * t.cos(), r * phi.sin(), r * phi.cos() * t.sin())
            })
            .collect();
        let heavy = k == 0;
        stroke_front_back(
            &mut pm,
            &pts3,
            if heavy { 2.0 } else { 1.3 },
            pal.ink,
            if heavy { 0.75 } else { 0.5 },
            0.14,
        );
    }
    // meridians
    let nm = 6usize;
    for k in 0..nm {
        let lam = PI * k as f32 / nm as f32;
        let pts3: Vec<(f32, f32, f32)> = (0..=72)
            .map(|q| {
                let t = TAU * q as f32 / 72.0;
                (r * t.cos() * lam.sin(), r * t.sin(), r * t.cos() * lam.cos())
            })
            .collect();
        stroke_front_back(&mut pm, &pts3, 1.3, pal.ink, 0.45, 0.12);
    }
    // great circles: equator tilted by alpha about x, rotated by beta about z
    let draw_great = |pm: &mut Pixmap, alpha: f32, beta: f32, c: Rgb, w: f32, af: f32| {
        let pts3: Vec<(f32, f32, f32)> = (0..=120)
            .map(|q| {
                let t = TAU * q as f32 / 120.0;
                // equator point rotated about x by alpha
                let x0 = r * t.cos();
                let y0 = -r * t.sin() * alpha.sin();
                let z0 = r * t.sin() * alpha.cos();
                // rotate about z by beta
                (x0 * beta.cos() - y0 * beta.sin(), x0 * beta.sin() + y0 * beta.cos(), z0)
            })
            .collect();
        stroke_front_back(pm, &pts3, w, c, af, 0.16);
    };
    let a1 = rng.uniform_f32(0.5, 0.9);
    let b1 = rng.uniform_f32(-0.5, 0.5);
    let a2 = rng.uniform_f32(-0.9, -0.5);
    let b2 = rng.uniform_f32(-0.5, 0.5);
    draw_great(&mut pm, a1, b1, pal.ink, 2.2, 0.85);
    draw_great(&mut pm, a2, b2, pal.ink, 2.0, 0.7);
    // the accent flight arc + airports
    let a3 = rng.uniform_f32(-0.4, 0.4);
    let b3 = rng.uniform_f32(-0.8, 0.8);
    draw_great(&mut pm, a3, b3, pal.accent, 2.8, 0.95);
    for &t in &[0.0f32, PI * 0.45, PI * 1.35] {
        let x0 = r * t.cos();
        let y0 = -r * t.sin() * a3.sin();
        let z0 = r * t.sin() * a3.cos();
        let x = x0 * b3.cos() - y0 * b3.sin();
        let y = x0 * b3.sin() + y0 * b3.cos();
        let (px, py, zz) = proj(x, y, z0);
        if zz > -20.0 {
            fill_circle(&mut pm, s2(px), s2(py), s2(4.0), &acc);
            stroke_circle(&mut pm, s2(px), s2(py), s2(7.5), s2(1.4), &acc);
        }
    }
    // poles + polar axis
    let (_, pyn, _) = proj(0.0, r, 0.0);
    let (_, pys, _) = proj(0.0, -r, 0.0);
    let axis: Vec<(f32, f32)> = (0..=8)
        .map(|q| (cx, pyn - 16.0 + (pys + 16.0 - (pyn - 16.0)) * q as f32 / 8.0))
        .collect();
    dashed(&mut pm, &axis, 1.0, pal.muted, 0.4, 3, 4);
    fill_circle(&mut pm, s2(cx), s2(pyn), s2(3.0), &ink);
    fill_circle(&mut pm, s2(cx), s2(pys), s2(3.0), &ink);
    // calibration ring: dashed with 12 ticks
    let ring = arc_pts(cx, cy, r + 22.0, 0.0, TAU, 72);
    dashed(&mut pm, &ring, 0.9, pal.muted, 0.4, 2, 3);
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0;
        line(
            &mut pm,
            s2(cx + (r + 16.0) * a.cos()),
            s2(cy + (r + 16.0) * a.sin()),
            s2(cx + (r + 28.0) * a.cos()),
            s2(cy + (r + 28.0) * a.sin()),
            s2(1.1),
            &solid_a(pal.muted, 0.55),
        );
    }
    pm
}

// ---------------------------------------------------------------------------
// 13. CONTOUR FIGURE — quantile contours over a noise-and-peaks field, the
//     innermost rings hachured downhill, index contours heavier, three
//     annotation callouts with numbered squares, and a segmented scale bar.
// ---------------------------------------------------------------------------

fn contour_figure(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let g = 118usize;
    let mut peaks: Vec<(f32, f32, f32)> = Vec::new(); // (u, v, amp)
    for _ in 0..3 {
        peaks.push((rng.uniform_f32(0.3, 0.7), rng.uniform_f32(0.3, 0.7), rng.uniform_f32(0.35, 0.6)));
    }
    let field = fbm(rng, g, 4, 3);
    let mut z: Vec<f32> = vec![0.0; g * g];
    let mut zmax = 1e-9f32;
    for j in 0..g {
        for i in 0..g {
            let u = i as f32 / (g - 1) as f32;
            let v = j as f32 / (g - 1) as f32;
            let mut val = field[j * g + i] * 0.55;
            for &(pu, pv, pa) in &peaks {
                let d2 = (u - pu) * (u - pu) + (v - pv) * (v - pv);
                val += pa * (-d2 / 0.045).exp();
            }
            let vv = val.min(1.0);
            z[j * g + i] = vv;
            zmax = zmax.max(vv);
        }
    }
    let x0 = 78.0;
    let y0 = 78.0;
    let x1 = 522.0;
    let y1 = 522.0;
    let scx = |i: f32| x0 + i / (g - 1) as f32 * (x1 - x0);
    let scy = |j: f32| y0 + j / (g - 1) as f32 * (y1 - y0);
    // frame
    stroke_rect(&mut pm, s2(x0), s2(y0), s2(x1 - x0), s2(y1 - y0), s2(2.0), &solid(pal.ink));
    // contour levels at quantiles
    let levels = crate::canvas::contour_levels(&z, &[0.42, 0.55, 0.66, 0.75, 0.83, 0.90, 0.95]);
    for (li, &lv) in levels.iter().enumerate() {
        let segs = contour_segments(&z, g, g, lv);
        let is_index = li % 3 == 2;
        let p = if is_index { solid_a(pal.ink, 0.9) } else { solid_a(pal.ink, 0.6) };
        let w = if is_index { 2.2 } else { 1.2 };
        for (a, b, c, d) in &segs {
            line(&mut pm, s2(scx(*a)), s2(scy(*b)), s2(scx(*c)), s2(scy(*d)), s2(w), &p);
        }
        // hachures on the innermost levels: downhill ticks
        if li >= levels.len() - 3 {
            let hp = solid_a(pal.ink, 0.42);
            for (k, (a, b, c, d)) in segs.iter().enumerate() {
                if k % 5 != 2 {
                    continue;
                }
                let mx = (a + c) / 2.0;
                let my = (b + d) / 2.0;
                let dx = c - a;
                let dy = d - b;
                let len = (dx * dx + dy * dy).sqrt().max(1e-6);
                let nx = -dy / len;
                let ny = dx / len;
                // pick the downhill side by sampling the field
                let s_step = 2.2f32;
                let ia = ((mx + nx * s_step) as usize).min(g - 1);
                let ja = ((my + ny * s_step) as usize).min(g - 1);
                let _ib = ((mx - nx * s_step) as usize).min(g - 1);
                let jb = ((my - ny * s_step) as usize).min(g - 1);
                let sgn = if z[ja * g + ia] < z[jb * g + jb] { 1.0 } else { -1.0 };
                let px0 = scx(mx);
                let py0 = scy(my);
                let px1 = scx(mx + nx * sgn * 3.4);
                let py1 = scy(my + ny * sgn * 3.4);
                line(&mut pm, s2(px0), s2(py0), s2(px1), s2(py1), s2(1.1), &hp);
            }
        }
    }
    // the highest peak ringed in accent
    if let Some(&(pu, pv, _)) = peaks.first() {
        let hx = x0 + pu * (x1 - x0);
        let hy = y0 + pv * (y1 - y0);
        stroke_circle(&mut pm, s2(hx), s2(hy), s2(11.0), s2(2.4), &solid(pal.accent));
        fill_circle(&mut pm, s2(hx), s2(hy), s2(2.6), &solid(pal.accent));
        // callout leader to the top margin
        let lead = solid_a(pal.ink, 0.8);
        line(&mut pm, s2(hx + 8.0), s2(hy - 8.0), s2(hx + 26.0), s2(52.0), s2(1.5), &lead);
        line(&mut pm, s2(hx + 26.0), s2(52.0), s2(hx + 60.0), s2(52.0), s2(1.5), &lead);
        stroke_rect(&mut pm, s2(hx + 62.0), s2(42.0), s2(20.0), s2(20.0), s2(1.6), &lead);
        fill_circle(&mut pm, s2(hx + 72.0), s2(52.0), s2(2.4), &solid(pal.accent));
    }
    // two more callouts from the other peaks
    for (k, &(pu, pv, _)) in peaks.iter().enumerate().skip(1) {
        let hx = x0 + pu * (x1 - x0);
        let hy = y0 + pv * (y1 - y0);
        let lead = solid_a(pal.ink, 0.7);
        let ty = if k == 1 { 556.0 } else { 52.0 };
        let sgn = if k == 1 { 1.0 } else { -1.0 };
        line(&mut pm, s2(hx + 6.0), s2(hy + sgn * 6.0), s2(hx + 30.0), s2(ty), s2(1.4), &lead);
        stroke_rect(&mut pm, s2(hx + 32.0), s2(ty - 10.0), s2(20.0), s2(20.0), s2(1.5), &lead);
        for d in 0..=(k + 1) {
            fill_circle(&mut pm, s2(hx + 37.0 + 5.0 * d as f32), s2(ty), s2(1.7), &lead);
        }
    }
    // segmented scale bar at the bottom
    let sb_x = 78.0;
    let sb_y = 542.0;
    for k in 0..5 {
        let p = if k % 2 == 0 { solid(pal.ink) } else { solid_a(pal.muted, 0.25) };
        fill_rect(&mut pm, s2(sb_x + 26.0 * k as f32), s2(sb_y), s2(26.0), s2(7.0), &p);
    }
    stroke_rect(&mut pm, s2(sb_x), s2(sb_y), s2(130.0), s2(7.0), s2(1.4), &solid_a(pal.ink, 0.8));
    line(&mut pm, s2(sb_x - 4.0), s2(sb_y - 4.0), s2(sb_x - 4.0), s2(sb_y + 11.0), s2(1.6), &solid_a(pal.ink, 0.8));
    line(&mut pm, s2(sb_x + 134.0), s2(sb_y - 4.0), s2(sb_x + 134.0), s2(sb_y + 11.0), s2(1.6), &solid_a(pal.ink, 0.8));
    pm
}

// ---------------------------------------------------------------------------
// 14. FLOWCHART NEST — a decision tree over a dotted layout grid: rounded
//     start/terminal, two decision diamonds, process rectangles, elbow
//     arrows with branch ticks, and one loop-back edge dashed in accent.
// ---------------------------------------------------------------------------

fn flowchart(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // dotted layout grid
    let dot = solid_a(pal.muted, 0.16);
    let gx0 = 66.0;
    let gy0 = 84.0;
    let gs = 26.0;
    let mut gy = gy0;
    while gy < 520.0 {
        let mut gx = gx0;
        while gx < 540.0 {
            fill_circle(&mut pm, s2(gx), s2(gy), s2(0.8), &dot);
            gx += gs;
        }
        gy += gs;
    }
    let seed_shift = rng.uniform_f32(-14.0, 14.0);
    // node painters
    let rrect = |pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, sw: f32, c: Rgb| {
        let f = solid_a(c, 0.06);
        fill_rounded_rect(pm, s2(x), s2(y), s2(w), s2(h), s2(7.0), &f);
        stroke_rect(pm, s2(x), s2(y), s2(w), s2(h), s2(sw), &solid(c));
    };
    let diamond = |pm: &mut Pixmap, x: f32, y: f32, hw: f32, hh: f32, sw: f32, c: Rgb| {
        let pts = [
            (x - hw, y),
            (x, y - hh),
            (x + hw, y),
            (x, y + hh),
            (x - hw, y),
        ];
        let f = solid_a(c, 0.06);
        polyline(pm, &sp(&pts[..4]), s2(24.0), &f);
        polyline(pm, &sp(&pts), s2(sw), &solid(c));
    };
    let arrow = |pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, w: f32| {
        line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), &solid(c));
        let ang = (y1 - y0).atan2(x1 - x0);
        arrow_head(pm, x1, y1, ang, 9.0, w * 0.8, c);
    };
    // geometry (with seeded sway)
    let sx = 300.0 + seed_shift;
    let start = (sx - 56.0, 100.0, 112.0, 34.0);
    let d1 = (196.0 + seed_shift * 0.5, 216.0);
    let d2 = (404.0 + seed_shift * 0.5, 216.0);
    let p1 = (120.0, 330.0, 104.0, 38.0);
    let p2 = (248.0, 330.0, 104.0, 38.0);
    let p3 = (376.0, 330.0, 104.0, 38.0);
    let term = (sx - 56.0, 442.0, 112.0, 36.0);
    // start node
    rrect(&mut pm, start.0, start.1, start.2, start.3, 2.4, pal.ink);
    // arrows down to the two diamonds
    arrow(&mut pm, sx - 30.0, start.1 + start.3, d1.0, d1.1 - 36.0, pal.ink, 2.0);
    arrow(&mut pm, sx + 30.0, start.1 + start.3, d2.0, d2.1 - 36.0, pal.ink, 2.0);
    // diamonds
    diamond(&mut pm, d1.0, d1.1, 54.0, 38.0, 2.4, pal.ink);
    diamond(&mut pm, d2.0, d2.1, 54.0, 38.0, 2.4, pal.ink);
    // branch arrows: diamond1 -> p1 (yes), -> p2 (no)
    arrow(&mut pm, d1.0 - 54.0, d1.1, d1.0 - 88.0, d1.1 + 40.0, pal.ink, 2.0);
    arrow(&mut pm, d1.0 - 88.0, d1.1 + 40.0, p1.0 + p1.2 / 2.0, d1.1 + 40.0, pal.ink, 2.0);
    arrow(&mut pm, d1.0 + 54.0, d1.1, d1.0 + 40.0, d1.1 + 60.0, pal.ink, 2.0);
    arrow(&mut pm, d1.0 + 40.0, d1.1 + 60.0, p2.0 + p2.2 / 2.0, d1.1 + 60.0, pal.ink, 2.0);
    // diamond2 -> p3 (yes) and -> terminal (no)
    arrow(&mut pm, d2.0, d2.1 + 38.0, p3.0 + p3.2 / 2.0, p3.1, pal.ink, 2.0);
    // process boxes
    rrect(&mut pm, p1.0, p1.1, p1.2, p1.3, 2.2, pal.ink);
    rrect(&mut pm, p2.0, p2.1, p2.2, p2.3, 2.2, pal.ink);
    let p3_is_accent = rng.bernoulli(0.5);
    rrect(&mut pm, p3.0, p3.1, p3.2, p3.3, 2.2, if p3_is_accent { pal.accent } else { pal.ink });
    // process boxes converge to terminal
    arrow(&mut pm, p1.0 + p1.2 / 2.0, p1.1 + p1.3, sx - 40.0, term.1 - 24.0, pal.ink, 2.0);
    arrow(&mut pm, sx - 40.0, term.1 - 24.0, sx - 40.0, term.1, pal.ink, 2.0);
    arrow(&mut pm, p2.0 + p2.2 / 2.0, p2.1 + p2.3, sx, term.1, pal.ink, 2.0);
    arrow(&mut pm, p3.0 + p3.2 / 2.0, p3.1 + p3.3, sx + 40.0, term.1 - 24.0, pal.ink, 2.0);
    arrow(&mut pm, sx + 40.0, term.1 - 24.0, sx + 40.0, term.1, pal.ink, 2.0);
    // terminal node
    rrect(&mut pm, term.0, term.1, term.2, term.3, 2.8, pal.ink);
    // the loop-back: from p3's right side back up into diamond2, dashed accent
    let lx0 = p3.0 + p3.2;
    let ly = p3.1 + p3.3 / 2.0;
    let bx = 512.0;
    let loop_pts: Vec<(f32, f32)> = vec![
        (lx0, ly),
        (bx, ly),
        (bx, d2.1),
        (d2.0 + 58.0, d2.1),
    ];
    for q in 0..loop_pts.len() - 1 {
        let seg: Vec<(f32, f32)> = (0..=10)
            .map(|t| {
                (
                    loop_pts[q].0 + (loop_pts[q + 1].0 - loop_pts[q].0) * t as f32 / 10.0,
                    loop_pts[q].1 + (loop_pts[q + 1].1 - loop_pts[q].1) * t as f32 / 10.0,
                )
            })
            .collect();
        dashed(&mut pm, &seg, 2.2, pal.accent, 0.9, 5, 4);
    }
    arrow_head(&mut pm, d2.0 + 56.0, d2.1, PI, 10.0, 2.0, pal.accent);
    // branch ticks (yes/no tick pairs at the branch points)
    for &(bx2, by2) in &[(d1.0 - 60.0, d1.1 - 8.0), (d2.0, d2.1 + 46.0)] {
        line(&mut pm, s2(bx2), s2(by2), s2(bx2 + 7.0), s2(by2), s2(1.6), &solid_a(pal.muted, 0.8));
        line(&mut pm, s2(bx2), s2(by2 + 6.0), s2(bx2 + 7.0), s2(by2 + 6.0), s2(1.6), &solid_a(pal.muted, 0.8));
    }
    // registration corners
    for &(cxx, cyy) in &[(54.0, 70.0), (546.0, 70.0), (54.0, 530.0), (546.0, 530.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 15. VENN GRADIENT — three overlapping set discs with layered tonal
//     washes, stacked overlaps darkening naturally, dot-count clusters in
//     each of the seven regions, the triple interlap ringed in accent.
// ---------------------------------------------------------------------------

fn venn(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let cx = 300.0;
    let cy = 306.0;
    let r = 132.0;
    let d = r * rng.uniform_f32(0.72, 0.86);
    let centers = [
        (cx, cy - d * 0.58, pal.ink),
        (cx - d * 0.5, cy + d * 0.30, pal.muted),
        (cx + d * 0.5, cy + d * 0.30, pal.accent),
    ];
    // layered tonal washes: outer + inner discs
    for &(ax, ay, _) in &centers {
        let p = solid_a(pal.ink, 0.055);
        fill_circle(&mut pm, s2(ax), s2(ay), s2(r), &p);
        let p2 = solid_a(pal.ink, 0.055);
        fill_circle(&mut pm, s2(ax), s2(ay), s2(r * 0.66), &p2);
    }
    // outlines
    for k in 0..3 {
        let (ax, ay) = (centers[k].0, centers[k].1);
        let c = if k == 2 { pal.accent } else { pal.ink };
        stroke_circle(&mut pm, s2(ax), s2(ay), s2(r), s2(if k == 2 { 2.4 } else { 2.2 }), &solid(c));
    }
    // region test helpers
    let inside = |x: f32, y: f32, k: usize| -> bool {
        let (ax, ay, _) = centers[k];
        (x - ax) * (x - ax) + (y - ay) * (y - ay) < r * r
    };
    // dot-count clusters per region (membership pattern: 1 = required in set)
    let regions: [(usize, usize, usize); 7] = [
        (1, 0, 0),
        (0, 1, 0),
        (0, 0, 1),
        (1, 1, 0),
        (1, 0, 1),
        (0, 1, 1),
        (0, 0, 0),
    ];
    for k in 0..6 {
        let (a_req, b_req, c_req) = regions[k];
        let want = 2 + rng.below(11) as i32; // 2..12 dots
        let mut placed = 0;
        let mut tries = 0;
        while placed < want && tries < 600 {
            tries += 1;
            let x = rng.uniform_f32(cx - r - d, cx + r + d);
            let y = rng.uniform_f32(cy - r - d * 0.6, cy + r + d * 0.6);
            let (ia, ib, ic) = (inside(x, y, 0), inside(x, y, 1), inside(x, y, 2));
            let ok = (ia == (a_req == 1)) && (ib == (b_req == 1)) && (ic == (c_req == 1));
            if !ok {
                continue;
            }
            // the triple center region is handled separately
            if ia && ib && ic {
                continue;
            }
            let p = solid_a(pal.ink, 0.75);
            fill_circle(&mut pm, s2(x), s2(y), s2(2.1), &p);
            placed += 1;
        }
    }
    // triple interlap: accent cluster + ring
    let mut placed = 0;
    let mut tries = 0;
    while placed < 7 && tries < 400 {
        tries += 1;
        let x = rng.uniform_f32(cx - 40.0, cx + 40.0);
        let y = rng.uniform_f32(cy - 40.0, cy + 40.0);
        if inside(x, y, 0) && inside(x, y, 1) && inside(x, y, 2) {
            let p = solid_a(pal.accent, 0.85);
            fill_circle(&mut pm, s2(x), s2(y), s2(2.4), &p);
            placed += 1;
        }
    }
    // accent ring around the triple center + crosshair
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(16.0), s2(2.2), &acc);
    for da in [0.0f32, PI / 2.0, PI, -PI / 2.0] {
        line(
            &mut pm,
            s2(cx + 16.0 * da.cos()),
            s2(cy + 16.0 * da.sin()),
            s2(cx + 24.0 * da.cos()),
            s2(cy + 24.0 * da.sin()),
            s2(1.4),
            &acc,
        );
    }
    // legend: three small overlapping circles at the bottom left
    let lgx = 96.0;
    let lgy = 530.0;
    for (k, &(ox, oy)) in [(-10.0f32, -6.0f32), (10.0, -6.0), (0.0, 8.0)].iter().enumerate() {
        let c = if k == 2 { pal.accent } else { pal.ink };
        stroke_circle(&mut pm, s2(lgx + ox), s2(lgy + oy), s2(11.0), s2(1.6), &solid(c));
    }
    fill_circle(&mut pm, s2(lgx), s2(lgy), s2(2.0), &ink);
    // legend count ticks to the right
    for k in 0..3 {
        for q in 0..(k + 2) {
            fill_circle(
                &mut pm,
                s2(140.0 + 6.0 * q as f32),
                s2(522.0 + 8.0 * k as f32),
                s2(1.4),
                &solid_a(pal.ink, 0.7),
            );
        }
    }
    // registration corners
    for &(cxx, cyy) in &[(58.0, 84.0), (542.0, 84.0), (58.0, 516.0), (542.0, 516.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 16. ANNOTATED FIGURE — an exploded assembly on a dashed centerline: hex
//     nut, washer, bolt-circle flange with a sectioned quarter, shaft
//     collar; numbered leader callouts with elbow bends to margin squares,
//     one accented.
// ---------------------------------------------------------------------------

fn annotated(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let ax = 320.0;
    // dashed centerline
    let cl: Vec<(f32, f32)> = (0..=10)
        .map(|q| (ax, 104.0 + 392.0 * q as f32 / 10.0))
        .collect();
    dashed(&mut pm, &cl, 1.1, pal.muted, 0.5, 4, 5);
    // faint radial construction grid behind the flange
    let rad = solid_a(pal.muted, 0.14);
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0 + rng.uniform_f32(-0.05, 0.05);
        line(
            &mut pm,
            s2(ax + 30.0 * a.cos()),
            s2(292.0 + 30.0 * a.sin()),
            s2(ax + 140.0 * a.cos()),
            s2(292.0 + 140.0 * a.sin()),
            s2(0.9),
            &rad,
        );
    }
    // part A: hex nut at (ax, 150)
    let hexpts: Vec<(f32, f32)> = (0..=6)
        .map(|k| {
            let a = TAU * k as f32 / 6.0 + PI / 6.0;
            (ax + 30.0 * a.cos(), 150.0 + 30.0 * a.sin())
        })
        .collect();
    polyline(&mut pm, &sp(&hexpts), s2(2.4), &ink);
    stroke_circle(&mut pm, s2(ax), s2(150.0), s2(16.0), s2(2.0), &ink);
    fill_circle(&mut pm, s2(ax), s2(150.0), s2(3.0), &ink);
    // washer below the nut
    stroke_circle(&mut pm, s2(ax), s2(216.0), s2(30.0), s2(2.0), &ink);
    stroke_circle(&mut pm, s2(ax), s2(216.0), s2(17.0), s2(1.6), &solid_a(pal.muted, 0.7));
    // part B: flange at (ax, 292)
    let fr = 112.0;
    stroke_circle(&mut pm, s2(ax), s2(292.0), s2(fr), s2(2.8), &ink);
    stroke_circle(&mut pm, s2(ax), s2(292.0), s2(74.0), s2(2.0), &ink);
    stroke_circle(&mut pm, s2(ax), s2(292.0), s2(40.0), s2(1.8), &ink);
    fill_circle(&mut pm, s2(ax), s2(292.0), s2(3.4), &ink);
    // bolt circle: 8 bolts
    for k in 0..8 {
        let a = TAU * k as f32 / 8.0 + rng.uniform_f32(-0.04, 0.04);
        let bx = ax + 93.0 * a.cos();
        let by = 292.0 + 93.0 * a.sin();
        stroke_circle(&mut pm, s2(bx), s2(by), s2(7.0), s2(1.8), &ink);
        fill_circle(&mut pm, s2(bx), s2(by), s2(2.0), &ink);
    }
    // sectioned quarter: hatch lines within the sector from 40 to 74 radius
    let hatch = solid_a(pal.ink, 0.55);
    let n_h = 13;
    for k in 0..n_h {
        let t = (k as f32 + 0.5) / n_h as f32;
        // radial position along the arc chord: interpolate radius across the sector
        let r = 42.0 + t * 30.0;
        let a = PI / 2.0 + (PI / 2.0) * (1.0 - t);
        let a2 = a + 0.10;
        line(
            &mut pm,
            s2(ax + r * a.cos()),
            s2(292.0 + r * a.sin()),
            s2(ax + (r + 9.0) * a2.cos()),
            s2(292.0 + (r + 9.0) * a2.sin()),
            s2(1.5),
            &hatch,
        );
    }
    // sector boundary lines
    for &a in &[PI / 2.0, PI] {
        line(
            &mut pm,
            s2(ax + 40.0 * a.cos()),
            s2(292.0 + 40.0 * a.sin()),
            s2(ax + 74.0 * a.cos()),
            s2(292.0 + 74.0 * a.sin()),
            s2(1.8),
            &solid_a(pal.ink, 0.8),
        );
    }
    // part C: shaft collar at (ax, 420)
    fill_rect(&mut pm, s2(ax - 26.0), s2(396.0), s2(52.0), s2(48.0), &solid_a(pal.ink, 0.10));
    stroke_rect(&mut pm, s2(ax - 26.0), s2(396.0), s2(52.0), s2(48.0), s2(2.4), &ink);
    stroke_circle(&mut pm, s2(ax), s2(420.0), s2(34.0), s2(2.0), &ink);
    // keyway notch on the collar
    line(&mut pm, s2(ax - 6.0), s2(386.0), s2(ax + 6.0), s2(386.0), s2(1.8), &ink);
    line(&mut pm, s2(ax - 6.0), s2(386.0), s2(ax - 6.0), s2(396.0), s2(1.8), &ink);
    line(&mut pm, s2(ax + 6.0), s2(386.0), s2(ax + 6.0), s2(396.0), s2(1.8), &ink);
    // leader callouts: elbow to numbered squares
    let acc_call = rng.below(6);
    let callouts: [(f32, f32, bool, bool); 6] = [
        (ax + 26.0, 150.0, true, false),   // nut
        (ax + 30.0, 216.0, true, false),   // washer
        (ax + 78.0, 292.0, true, true),    // flange rim
        (ax - 40.0, 292.0, false, false),  // hub
        (ax - 93.0 * 0.7071, 292.0 - 93.0 * 0.7071, false, false), // bolt
        (ax - 26.0, 420.0, false, false),  // collar
    ];
    for (k, &(sx, sy, right, is_acc)) in callouts.iter().enumerate() {
        let is_accent = k == acc_call || is_acc;
        let c = if is_accent { pal.accent } else { pal.ink };
        let bend_x = if right { 452.0 } else { 148.0 };
        let box_x = if right { 470.0 } else { 96.0 };
        let box_y = sy - 11.0 + rng.uniform_f32(-60.0, 60.0) * 0.4;
        let lead = solid_a(c, 0.85);
        line(&mut pm, s2(sx), s2(sy), s2(bend_x), s2(box_y + 11.0), s2(1.6), &lead);
        line(&mut pm, s2(bend_x), s2(box_y + 11.0), s2(box_x), s2(box_y + 11.0), s2(1.6), &lead);
        // numbered square (dot count = k+1, capped at 4)
        let sw = if is_accent { 2.6 } else { 1.8 };
        stroke_rect(&mut pm, s2(box_x - (if right { 0.0 } else { 22.0 })), s2(box_y), s2(22.0), s2(22.0), s2(sw), &solid(c));
        let nd = (k + 1).min(4);
        for d in 0..nd {
            let (dx, dy) = match d {
                0 => (0.0, 0.0),
                1 => (7.0, 0.0),
                2 => (-7.0, 0.0),
                _ => (0.0, 7.0),
            };
            let cx = box_x + (if right { 11.0 } else { 11.0 }) + dx;
            fill_circle(&mut pm, s2(cx), s2(box_y + 11.0 + dy), s2(2.0), &solid(c));
        }
        if is_accent {
            stroke_circle(&mut pm, s2(sx), s2(sy), s2(6.5), s2(1.8), &solid(pal.accent));
        }
    }
    // registration corners
    for &(cxx, cyy) in &[(58.0, 84.0), (542.0, 84.0), (58.0, 516.0), (542.0, 516.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 17. PHASE DIAGRAM — P-T axes, sublimation / melting / vaporization
//     curves meeting at the triple point (starred, accented, dropped to
//     both axes), a critical point ending the vaporization curve, and
//     halftone dot textures distinguishing solid / liquid / gas regions.
// ---------------------------------------------------------------------------

fn phases(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 96.0;
    let x1 = 520.0;
    let y0 = 96.0;
    let y1 = 480.0;
    let w = x1 - x0;
    let h = y1 - y0;
    // control geometry
    let tp = (x0 + w * rng.uniform_f32(0.28, 0.42), y0 + h * rng.uniform_f32(0.52, 0.66));
    let cp = (x0 + w * rng.uniform_f32(0.78, 0.92), y0 + h * rng.uniform_f32(0.10, 0.24));
    let melt_top = (tp.0 + w * rng.uniform_f32(0.04, 0.10), y0 + h * 0.06);
    let sub_start = (x0 + w * 0.04, y1 - h * 0.10);
    // sublimation curve: from sub_start to tp, concave
    let sub_curve: Vec<(f32, f32)> = (0..=40)
        .map(|q| {
            let u = q as f32 / 40.0;
            let xx = sub_start.0 + (tp.0 - sub_start.0) * u;
            let yy = sub_start.1 + (tp.1 - sub_start.1) * u.powf(1.6);
            (xx, yy)
        })
        .collect();
    // vaporization curve: tp -> cp, steep then flattening
    let vap_curve: Vec<(f32, f32)> = (0..=40)
        .map(|q| {
            let u = q as f32 / 40.0;
            let xx = tp.0 + (cp.0 - tp.0) * u;
            let yy = tp.1 + (cp.1 - tp.1) * u.powf(0.62);
            (xx, yy)
        })
        .collect();
    // melting curve: tp -> melt_top
    let melt_curve: Vec<(f32, f32)> = (0..=20)
        .map(|q| {
            let u = q as f32 / 20.0;
            (tp.0 + (melt_top.0 - tp.0) * u, tp.1 + (melt_top.1 - tp.1) * u)
        })
        .collect();
    // curve interpolation helpers
    let curve_y_at = |curve: &Vec<(f32, f32)>, xx: f32| -> Option<f32> {
        for q in 0..curve.len() - 1 {
            let (ax, ay) = curve[q];
            let (bx, by) = curve[q + 1];
            if xx >= ax && xx <= bx && bx > ax {
                return Some(ay + (by - ay) * (xx - ax) / (bx - ax));
            }
        }
        None
    };
    let classify = |xx: f32, yy: f32| -> u8 {
        // 0 solid, 1 liquid, 2 gas, 3 supercritical
        if xx >= cp.0 {
            return 3;
        }
        // melting boundary: interpolate melt curve x at yy
        let mut melt_x = tp.0;
        for q in 0..melt_curve.len() - 1 {
            let (ax, ay) = melt_curve[q];
            let (bx, by) = melt_curve[q + 1];
            if (yy >= ay.min(by)) && (yy <= ay.max(by)) && (ay - by).abs() > 1e-6 {
                melt_x = ax + (bx - ax) * (yy - ay) / (by - ay);
                break;
            }
        }
        if xx < melt_x {
            // left of melting: solid if above sublimation, gas if below
            if let Some(sy) = curve_y_at(&sub_curve, xx) {
                if yy < sy {
                    return 2;
                }
            }
            return 0;
        }
        // right of melting, left of critical
        if let Some(vy) = curve_y_at(&vap_curve, xx) {
            if yy > vy {
                return 1;
            }
        }
        2
    };
    // halftone region dots
    let mut yy = y0 + 10.0;
    while yy < y1 - 6.0 {
        let mut xx = x0 + 10.0;
        while xx < x1 - 6.0 {
            let jitter_x = xx + rng.uniform_f32(-2.5, 2.5);
            let jitter_y = yy + rng.uniform_f32(-2.5, 2.5);
            match classify(jitter_x, jitter_y) {
                0 => {
                    let p = solid_a(pal.ink, 0.42);
                    fill_circle(&mut pm, s2(jitter_x), s2(jitter_y), s2(2.1), &p);
                }
                1 => {
                    let p = solid_a(pal.muted, 0.42);
                    fill_circle(&mut pm, s2(jitter_x), s2(jitter_y), s2(2.1), &p);
                }
                2 => {
                    let p = solid_a(pal.ink, 0.20);
                    fill_circle(&mut pm, s2(jitter_x), s2(jitter_y), s2(1.5), &p);
                }
                _ => {
                    let p = solid_a(pal.muted, 0.30);
                    fill_circle(&mut pm, s2(jitter_x), s2(jitter_y), s2(1.8), &p);
                }
            }
            xx += 13.0;
        }
        yy += 13.0;
    }
    // boundary curve washes, then solid curves
    for curve in [&sub_curve, &vap_curve, &melt_curve] {
        let p = solid_a(pal.ink, 0.05);
        polyline(&mut pm, &sp(curve), s2(18.0), &p);
    }
    polyline(&mut pm, &sp(&sub_curve), s2(2.6), &ink);
    polyline(&mut pm, &sp(&vap_curve), s2(2.6), &ink);
    polyline(&mut pm, &sp(&melt_curve), s2(2.6), &ink);
    // arrows along curves
    let mut along = |curve: &Vec<(f32, f32)>, t: f32, c: Rgb| {
        let n = curve.len();
        let i = ((n as f32 - 1.0) * t) as usize;
        if i + 1 < n {
            let (ax, ay) = curve[i];
            let (bx, by) = curve[i + 1];
            let ang = (by - ay).atan2(bx - ax);
            arrow_head(&mut pm, bx, by, ang, 9.0, 1.8, c);
        }
    };
    along(&sub_curve, 0.45, pal.ink);
    along(&vap_curve, 0.4, pal.ink);
    along(&melt_curve, 0.5, pal.ink);
    // triple point: accent star + drops to both axes
    let d1: Vec<(f32, f32)> = (0..=6)
        .map(|q| (tp.0, tp.1 + 8.0 + (y1 - tp.1 - 8.0) * q as f32 / 6.0))
        .collect();
    dashed(&mut pm, &d1, 1.1, pal.accent, 0.5, 3, 4);
    let d2: Vec<(f32, f32)> = (0..=6).map(|_| (x0, tp.1)).collect();
    dashed(&mut pm, &d2, 1.1, pal.accent, 0.5, 3, 4);
    let dia = [
        (tp.0, tp.1 - 10.0),
        (tp.0 + 10.0, tp.1),
        (tp.0, tp.1 + 10.0),
        (tp.0 - 10.0, tp.1),
        (tp.0, tp.1 - 10.0),
    ];
    polyline(&mut pm, &sp(&dia), s2(2.6), &acc);
    fill_circle(&mut pm, s2(tp.0), s2(tp.1), s2(2.4), &acc);
    // critical point: dot + tick bars
    fill_circle(&mut pm, s2(cp.0), s2(cp.1), s2(4.0), &acc);
    line(&mut pm, s2(cp.0 - 9.0), s2(cp.1 - 10.0), s2(cp.0 + 9.0), s2(cp.1 - 10.0), s2(1.6), &acc);
    line(&mut pm, s2(cp.0 - 9.0), s2(cp.1 - 16.0), s2(cp.0 + 9.0), s2(cp.1 - 16.0), s2(1.6), &acc);
    // axes with arrows
    let ax_p = solid(pal.ink);
    line(&mut pm, s2(x0 - 10.0), s2(y1), s2(x1 + 14.0), s2(y1), s2(2.4), &ax_p);
    line(&mut pm, s2(x0), s2(y1 + 10.0), s2(x0), s2(y0 - 14.0), s2(2.4), &ax_p);
    arrow_head(&mut pm, x1 + 14.0, y1, 0.0, 10.0, 2.0, pal.ink);
    arrow_head(&mut pm, x0, y0 - 14.0, -PI / 2.0, 10.0, 2.0, pal.ink);
    for i in 0..=6 {
        let xx = x0 + w * i as f32 / 6.0;
        line(&mut pm, s2(xx), s2(y1), s2(xx), s2(y1 + 7.0), s2(1.2), &ink);
    }
    for j in 0..=5 {
        let yy = y0 + h * j as f32 / 5.0;
        line(&mut pm, s2(x0 - 7.0), s2(yy), s2(x0), s2(yy), s2(1.2), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 18. SPARKLINE FIELD — small multiples: a 4x5 grid of framed cells, each
//     holding a seeded random-walk sparkline with baseline, range bar and
//     end dot; one cell highlighted in accent with an underline.
// ---------------------------------------------------------------------------

fn spark(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let rows = 4usize;
    let cols = 5usize;
    let gx0 = 70.0;
    let gy0 = 92.0;
    let cw = 452.0 / cols as f32;
    let chh = 408.0 / rows as f32;
    let hi = rng.below(rows * cols);
    for r in 0..rows {
        for c in 0..cols {
            let idx = r * cols + c;
            let x0 = gx0 + cw * c as f32;
            let y0 = gy0 + chh * r as f32;
            let is_hi = idx == hi;
            // cell frame
            let fp = if is_hi { solid(pal.accent) } else { solid_a(pal.muted, 0.35) };
            stroke_rect(&mut pm, s2(x0), s2(y0), s2(cw), s2(chh), s2(if is_hi { 2.2 } else { 1.0 }), &fp);
            // random walk
            let nsteps = 42;
            let mut walk: Vec<f32> = Vec::new();
            let mut v = 0.0f32;
            for _ in 0..nsteps {
                v += rng.uniform_f32(-1.0, 1.15);
                walk.push(v);
            }
            let vmin = walk.iter().cloned().fold(f32::MAX, f32::min);
            let vmax = walk.iter().cloned().fold(f32::MIN, f32::max);
            let span = (vmax - vmin).max(1e-6);
            let pts: Vec<(f32, f32)> = walk
                .iter()
                .enumerate()
                .map(|(q, &val)| {
                    let u = q as f32 / (nsteps - 1) as f32;
                    let vv = (val - vmin) / span;
                    (x0 + 10.0 + (cw - 22.0) * u, y0 + chh - 12.0 - (chh - 26.0) * vv)
                })
                .collect();
            // baseline dotted at the first value
            let bl = pts[0].1;
            let blpts: Vec<(f32, f32)> = (0..=8)
                .map(|q| (x0 + 10.0 + (cw - 22.0) * q as f32 / 8.0, bl))
                .collect();
            dashed(&mut pm, &blpts, 0.9, pal.muted, 0.4, 2, 3);
            // sparkline
            if is_hi {
                polyline(&mut pm, &sp(&pts), s2(2.8), &acc);
            } else {
                let a = rng.uniform_f32(0.7, 0.95);
                polyline(&mut pm, &sp(&pts), s2(2.0), &solid_a(pal.ink, a));
            }
            // range bar at the right edge
            let rx = x0 + cw - 8.0;
            let (rymin, rymax) = {
                let ys: Vec<f32> = pts.iter().map(|p| p.1).collect();
                let mn = ys.iter().cloned().fold(f32::MAX, f32::min);
                let mx = ys.iter().cloned().fold(f32::MIN, f32::max);
                (mn, mx)
            };
            let rbp = if is_hi { solid_a(pal.accent, 0.8) } else { solid_a(pal.muted, 0.55) };
            line(&mut pm, s2(rx), s2(rymin), s2(rx), s2(rymax), s2(1.4), &rbp);
            line(&mut pm, s2(rx - 3.0), s2(rymin), s2(rx + 3.0), s2(rymin), s2(1.4), &rbp);
            line(&mut pm, s2(rx - 3.0), s2(rymax), s2(rx + 3.0), s2(rymax), s2(1.4), &rbp);
            // end dot
            let (ex, ey) = pts[nsteps - 1];
            fill_circle(&mut pm, s2(ex), s2(ey), s2(if is_hi { 3.4 } else { 2.4 }), if is_hi { &acc } else { &ink });
            // title dots at the top-left
            for k in 0..1 + (idx % 3) {
                fill_circle(&mut pm, s2(x0 + 12.0 + 5.0 * k as f32), s2(y0 + 9.0), s2(1.4), &solid_a(pal.ink, 0.7));
            }
            // highlighted underline
            if is_hi {
                line(&mut pm, s2(x0 + 8.0), s2(y0 + chh - 7.0), s2(x0 + cw - 8.0), s2(y0 + chh - 7.0), s2(2.6), &acc);
            }
        }
    }
    // outer frame ticks
    for &(cxx, cyy) in &[(58.0, 82.0), (542.0, 82.0), (58.0, 518.0), (542.0, 518.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 19. STEP FUNCTIONS — two or three overlaid staircases with dashed target
//     levels, transition dots with axis projection ticks at every corner,
//     rise and run dimension brackets on one flight, gridlines and a
//     framed axis.
// ---------------------------------------------------------------------------

fn step(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 84.0;
    let x1 = 516.0;
    let y0 = 104.0;
    let y1 = 476.0;
    let w = x1 - x0;
    let h = y1 - y0;
    // gridlines
    let grid = solid_a(pal.muted, 0.13);
    for i in 0..=8 {
        let xx = x0 + w * i as f32 / 8.0;
        line(&mut pm, s2(xx), s2(y0), s2(xx), s2(y1), s2(0.9), &grid);
    }
    for j in 0..=6 {
        let yy = y0 + h * j as f32 / 6.0;
        line(&mut pm, s2(x0), s2(yy), s2(x1), s2(yy), s2(0.9), &grid);
    }
    let nfn = 2 + rng.below(2); // 2..3
    let acc_fn = rng.below(nfn);
    let mut fns: Vec<Vec<(f32, f32)>> = Vec::new();
    for _ in 0..nfn {
        let nst = 9 + rng.below(4);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let mut yv = y0 + h * rng.uniform_f32(0.30, 0.55);
        let mut xv = x0;
        pts.push((xv, yv));
        for _ in 0..nst {
            let run = w / nst as f32 * rng.uniform_f32(0.75, 1.25);
            let rise = h * rng.uniform_f32(-0.22, 0.26);
            xv = (xv + run).min(x1);
            pts.push((xv, yv));
            yv = (yv - rise).clamp(y0 + 14.0, y1 - 14.0);
            pts.push((xv, yv));
            if xv >= x1 {
                break;
            }
        }
        fns.push(pts);
    }
    for (f, pts) in fns.iter().enumerate() {
        // dashed target level: mean height
        let mean_y = pts.iter().map(|p| p.1).sum::<f32>() / pts.len() as f32;
        let tgt: Vec<(f32, f32)> = (0..=20)
            .map(|q| (x0 + w * q as f32 / 20.0, mean_y))
            .collect();
        dashed(&mut pm, &tgt, 1.0, pal.muted, 0.45, 4, 4);
        // staircase
        if f == acc_fn {
            polyline(&mut pm, &sp(pts), s2(3.0), &acc);
        } else if f == 0 {
            polyline(&mut pm, &sp(pts), s2(2.8), &ink);
        } else {
            polyline(&mut pm, &sp(pts), s2(2.2), &solid_a(pal.ink, 0.55));
        }
        // transition dots at corners + projection ticks down to the axis
        for (k, &(tx, ty)) in pts.iter().enumerate() {
            if k % 2 == 0 && k > 0 {
                let p = if f == acc_fn { &acc } else { &ink };
                fill_circle(&mut pm, s2(tx), s2(ty), s2(2.6), p);
                let proj = solid_a(pal.muted, 0.30);
                line(&mut pm, s2(tx), s2(ty + 4.0), s2(tx), s2(y1 - 2.0), s2(0.9), &proj);
            }
        }
    }
    // rise & run dimension brackets on the first flight of fn 0
    if fns[0].len() >= 4 {
        let (ax, _ay) = fns[0][0];
        let (bx, by) = fns[0][1];
        let (_cx2, cy2) = fns[0][2];
        let dim = solid_a(pal.muted, 0.85);
        // run bracket below
        let ry = by.max(cy2) + 34.0;
        line(&mut pm, s2(ax), s2(ry), s2(bx), s2(ry), s2(1.4), &dim);
        for xx in [ax, bx] {
            line(&mut pm, s2(xx), s2(ry - 5.0), s2(xx), s2(ry + 5.0), s2(1.4), &dim);
        }
        line(&mut pm, s2(ax), s2(by + 6.0), s2(ax), s2(ry - 6.0), s2(0.9), &solid_a(pal.muted, 0.5));
        line(&mut pm, s2(bx), s2(by + 6.0), s2(bx), s2(ry - 6.0), s2(0.9), &solid_a(pal.muted, 0.5));
        arrow_head(&mut pm, ax, ry, PI, 7.0, 1.2, pal.muted);
        arrow_head(&mut pm, bx, ry, 0.0, 7.0, 1.2, pal.muted);
        // rise bracket at the right
        let rx2 = bx + 36.0;
        line(&mut pm, s2(rx2), s2(by), s2(rx2), s2(cy2), s2(1.4), &dim);
        for yy in [by, cy2] {
            line(&mut pm, s2(rx2 - 5.0), s2(yy), s2(rx2 + 5.0), s2(yy), s2(1.4), &dim);
        }
        line(&mut pm, s2(bx + 5.0), s2(by), s2(rx2 - 6.0), s2(by), s2(0.9), &solid_a(pal.muted, 0.5));
        line(&mut pm, s2(bx + 5.0), s2(cy2), s2(rx2 - 6.0), s2(cy2), s2(0.9), &solid_a(pal.muted, 0.5));
        arrow_head(&mut pm, rx2, by, -PI / 2.0, 7.0, 1.2, pal.muted);
        arrow_head(&mut pm, rx2, cy2, PI / 2.0, 7.0, 1.2, pal.muted);
    }
    // frame + axis ticks
    stroke_rect(&mut pm, s2(x0), s2(y0), s2(w), s2(h), s2(2.0), &ink);
    for i in 0..=8 {
        let xx = x0 + w * i as f32 / 8.0;
        line(&mut pm, s2(xx), s2(y1), s2(xx), s2(y1 + 7.0), s2(1.2), &ink);
    }
    for j in 0..=6 {
        let yy = y0 + h * j as f32 / 6.0;
        line(&mut pm, s2(x0 - 7.0), s2(yy), s2(x0), s2(yy), s2(1.2), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 20. CALIBRATION STAR — a wedge wheel: alternating filled (dense radial
//     strokes) and clear spokes, a clear center disc with crosshair,
//     alternating ring-pair bands, side resolution bars, and the center
//     dot in accent.
// ---------------------------------------------------------------------------

fn calibration(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let cx = 300.0;
    let cy = 300.0;
    let nwedge = 24 + rng.below(2) * 8; // 24 or 32
    let r_in = 30.0;
    let r_out = 148.0;
    let rot = rng.uniform_f32(0.0, TAU);
    // filled wedges: dense radial strokes
    for k in 0..nwedge {
        if k % 2 == 1 {
            continue;
        }
        let a0 = rot + TAU * k as f32 / nwedge as f32;
        let a1 = rot + TAU * (k + 1) as f32 / nwedge as f32;
        let n_lines = 16;
        for q in 0..n_lines {
            let a = a0 + (a1 - a0) * (q as f32 + 0.5) / n_lines as f32;
            let p = solid_a(pal.ink, 0.92);
            line(
                &mut pm,
                s2(cx + r_in * a.cos()),
                s2(cy + r_in * a.sin()),
                s2(cx + r_out * a.cos()),
                s2(cy + r_out * a.sin()),
                s2(2.6),
                &p,
            );
        }
    }
    // star boundary rings
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(r_out), s2(2.4), &ink);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(r_in), s2(2.0), &ink);
    // ring pairs: alternating filled arc bands at r 158..174 and 180..192
    for (rb, rw, nseg) in [(158.0f32, 9.0, 16usize), (180.0, 7.0, 20)] {
        for k in 0..nseg {
            if k % 2 == 0 {
                let a0 = rot + TAU * k as f32 / nseg as f32;
                let a1 = rot + TAU * (k + 1) as f32 / nseg as f32;
                let pts = arc_pts(cx, cy, rb + rw / 2.0, a0, a1, 20);
                polyline(&mut pm, &sp(&pts), s2(rw), &solid_a(pal.ink, 0.85));
            }
        }
        let ring = arc_pts(cx, cy, rb + rw + 3.0, 0.0, TAU, 72);
        dashed(&mut pm, &ring, 0.9, pal.muted, 0.4, 2, 3);
    }
    // crosshair through the center
    for da in [0.0f32, PI / 2.0] {
        line(
            &mut pm,
            s2(cx - (r_out + 34.0) * da.cos()),
            s2(cy - (r_out + 34.0) * da.sin()),
            s2(cx + (r_out + 34.0) * da.cos()),
            s2(cy + (r_out + 34.0) * da.sin()),
            s2(1.2),
            &solid_a(pal.muted, 0.55),
        );
    }
    // center: clear disc + accent dot
    let p = solid_a(pal.accent, 0.10);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(r_in - 4.0), &p);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(5.0), &acc);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(11.0), s2(2.0), &acc);
    // resolution bars: three-line targets in two corners
    let bar_targets: [(f32, f32); 2] = [(80.0, 110.0), (80.0, 486.0)];
    for &(tx, ty) in &bar_targets {
        for g in 0..3 {
            let gw = 34.0 - 7.0 * g as f32;
            let gap = 7.0 + 2.0 * g as f32;
            for b in 0..3 {
                let bx = tx + (gw + gap) * b as f32;
                let p = solid_a(pal.ink, 0.85);
                fill_rect(&mut pm, s2(bx), s2(ty - 6.0 - 5.0 * g as f32), s2(gw), s2(4.5 + 1.2 * g as f32), &p);
            }
            // tick
            line(&mut pm, s2(tx - 10.0), s2(ty - 6.0 - 5.0 * g as f32), s2(tx - 4.0), s2(ty - 6.0 - 5.0 * g as f32), s2(1.2), &solid_a(pal.muted, 0.7));
        }
    }
    // registration corners
    for &(cxx, cyy) in &[(54.0, 76.0), (546.0, 76.0), (54.0, 524.0), (546.0, 524.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 21. PERT NETWORK — an activity network: event nodes on a column grid,
//     activities as arrows with duration tick marks, the longest-duration
//     chain accented (critical path), non-critical links with dashed float
//     arcs, and a week ruler above.
// ---------------------------------------------------------------------------

fn pert(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let cols = 4usize;
    let colx = |c: usize| 116.0 + 124.0 * c as f32;
    // node layout: 2-4 per column, jittered
    let mut nodes: Vec<(f32, f32)> = Vec::new();
    let mut ncols = [0usize; 4];
    for c in 0..cols {
        let nrows = if c == 0 || c == cols - 1 { 2 + rng.below(2) } else { 3 };
        ncols[c] = nrows;
        for r in 0..nrows {
            let span = if nrows == 1 { 1.0 } else { r as f32 / (nrows - 1) as f32 };
            nodes.push((
                colx(c) + rng.uniform_f32(-10.0, 10.0),
                170.0 + span * 270.0 + rng.uniform_f32(-12.0, 12.0),
            ));
        }
    }
    let node_col: Vec<usize> = (0..cols)
        .flat_map(|c| std::iter::repeat(c).take(ncols[c]))
        .collect();
    // activities: forward edges between adjacent columns
    let mut edges: Vec<(usize, usize, u32)> = Vec::new();
    let col_start = |c: usize| -> usize { (0..c).map(|q| ncols[q]).sum() };
    for c in 0..cols - 1 {
        for i in col_start(c)..col_start(c) + ncols[c] {
            for j in col_start(c + 1)..col_start(c + 1) + ncols[c + 1] {
                if rng.bernoulli(0.45) {
                    edges.push((i, j, 2 + rng.below(8) as u32));
                }
            }
        }
        // guarantee each column-pair has at least one edge
        if !edges.iter().any(|e| node_col[e.0] == c) {
            edges.push((col_start(c), col_start(c + 1), 3));
        }
    }
    // critical path: DP longest duration from column 0 to last
    let n = nodes.len();
    let mut best: Vec<f32> = vec![-1.0; n];
    let mut prev: Vec<i64> = vec![-1; n];
    for i in 0..n {
        if node_col[i] == 0 {
            best[i] = 0.0;
        }
    }
    for c in 0..cols - 1 {
        for (ei, &(a, b, d)) in edges.iter().enumerate() {
            if node_col[a] == c && best[a] >= 0.0 && best[b] < best[a] + d as f32 {
                best[b] = best[a] + d as f32;
                prev[b] = ei as i64;
            }
        }
    }
    let max_best = best.iter().cloned().fold(f32::MIN, f32::max);
    let mut crit_edges: Vec<usize> = Vec::new();
    if let Some(&(_, last_b, _)) = edges
        .iter()
        .find(|e| node_col[e.1] == cols - 1 && best[e.1] >= 0.0 && best[e.1] == max_best)
    {
        let mut cur = last_b;
        while prev[cur] >= 0 {
            let ei = prev[cur] as usize;
            crit_edges.push(ei);
            cur = edges[ei].0;
        }
        crit_edges.reverse();
    }
    // week ruler
    ruler(&mut pm, 92.0, 108.0, 528.0, 9, 3, pal.ink, 0.8, -1.0);
    // draw edges
    for (ei, &(a, b, d)) in edges.iter().enumerate() {
        let (ax, ay) = nodes[a];
        let (bx, by) = nodes[b];
        let is_crit = crit_edges.contains(&ei);
        if is_crit {
            line(&mut pm, s2(ax), s2(ay), s2(bx), s2(by), s2(3.2), &acc);
            let ang = (by - ay).atan2(bx - ax);
            arrow_head(&mut pm, bx, by, ang, 12.0, 2.4, pal.accent);
        } else {
            // float arc: dashed curve bulged to the side
            let rad = rng.uniform_f32(0.12, 0.22) * if (a + b) % 2 == 0 { 1.0 } else { -1.0 };
            let mx = (ax + bx) / 2.0;
            let my = (ay + by) / 2.0;
            let dlen = ((bx - ax) * (bx - ax) + (by - ay) * (by - ay)).sqrt().max(1e-6);
            let nx = -(by - ay) / dlen;
            let ny = (bx - ax) / dlen;
            let bow = 16.0;
            let cxp = mx + nx * bow * rad.signum();
            let cyp = my + ny * bow * rad.signum();
            let arc: Vec<(f32, f32)> = (0..=24)
                .map(|q| {
                    let t = q as f32 / 24.0;
                    let mt = 1.0 - t;
                    (
                        mt * mt * ax + 2.0 * mt * t * cxp + t * t * bx,
                        mt * mt * ay + 2.0 * mt * t * cyp + t * t * by,
                    )
                })
                .collect();
            dashed(&mut pm, &arc, 1.6, pal.muted, 0.6, 5, 4);
            let p = solid_a(pal.ink, 0.8);
            line(&mut pm, s2(ax), s2(ay), s2(bx), s2(by), s2(1.9), &p);
            let ang = (by - ay).atan2(bx - ax);
            arrow_head(&mut pm, bx, by, ang, 9.0, 1.6, pal.ink);
        }
        // duration ticks along the edge (week marks)
        let nt = d as usize;
        for q in 1..nt {
            let t = q as f32 / nt as f32;
            let px = ax + (bx - ax) * t;
            let py = ay + (by - ay) * t;
            let dlen = ((bx - ax) * (bx - ax) + (by - ay) * (by - ay)).sqrt().max(1e-6);
            let nx = -(by - ay) / dlen;
            let ny = (bx - ax) / dlen;
            let tp = if is_crit { &solid_a(pal.accent, 0.8) } else { &solid_a(pal.muted, 0.7) };
            line(&mut pm, s2(px - 3.0 * nx), s2(py - 3.0 * ny), s2(px + 3.0 * nx), s2(py + 3.0 * ny), s2(1.5), tp);
        }
    }
    // draw nodes: double circle + wash
    for (i, &(nx, ny)) in nodes.iter().enumerate() {
        let is_crit = crit_edges.iter().any(|&ei| edges[ei].0 == i || edges[ei].1 == i)
            && (node_col[i] == 0 || node_col[i] == cols - 1 || crit_edges.iter().any(|&ei| edges[ei].1 == i || edges[ei].0 == i));
        let fill_c = if is_crit { pal.accent } else { pal.ink };
        let p = solid_a(fill_c, 0.10);
        fill_circle(&mut pm, s2(nx), s2(ny), s2(20.0), &p);
        stroke_circle(&mut pm, s2(nx), s2(ny), s2(19.0), s2(2.4), &solid(fill_c));
        stroke_circle(&mut pm, s2(nx), s2(ny), s2(12.0), s2(1.4), &solid_a(fill_c, 0.7));
        fill_circle(&mut pm, s2(nx), s2(ny), s2(2.6), &ink);
    }
    // column ticks at the bottom
    for c in 0..cols {
        let xx = colx(c);
        line(&mut pm, s2(xx), s2(496.0), s2(xx), s2(506.0), s2(1.4), &ink);
        for k in 0..(ncols[c].min(3)) {
            fill_circle(&mut pm, s2(xx), s2(514.0 + 6.0 * k as f32), s2(1.6), &solid_a(pal.ink, 0.7));
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 22. MATRIX PLOT — a block-structured correlation heatmap: positive cells
//     in ink, negative in muted, alpha mapped to |r|; cluster-reordered
//     with boundary double ticks, a gradient colorbar, and the strongest
//     cell ringed in accent.
// ---------------------------------------------------------------------------

fn matrix_plot(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let n = 12usize;
    let cell = 30.0;
    let mx = 118.0;
    let my = 104.0;
    // block structure
    let blk_of: Vec<usize> = (0..n)
        .map(|i| if i < 4 { 0 } else if i < 7 { 1 } else { 2 })
        .collect();
    // correlation values
    let mut corr: Vec<Vec<f32>> = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let v = if i == j {
                1.0
            } else if blk_of[i] == blk_of[j] {
                rng.uniform_f32(0.45, 0.95)
            } else {
                rng.uniform_f32(-0.45, 0.3)
            };
            corr[i][j] = v;
        }
    }
    // draw cells
    let mut max_cell = (0usize, 0usize);
    let mut max_v = -1.0f32;
    for i in 0..n {
        for j in 0..n {
            let v = corr[i][j];
            let (c, a) = if v >= 0.0 {
                (pal.ink, (v * 0.85).min(0.85))
            } else {
                (pal.muted, (-v * 0.8).min(0.8))
            };
            let p = solid_a(c, a);
            let x = mx + cell * j as f32;
            let y = my + cell * i as f32;
            fill_rect(&mut pm, s2(x), s2(y), s2(cell - 1.0), s2(cell - 1.0), &p);
            if v > max_v && i != j {
                max_v = v;
                max_cell = (i, j);
            }
        }
    }
    // gridlines
    let grid = solid_a(pal.muted, 0.30);
    for i in 0..=n {
        let xx = mx + cell * i as f32;
        line(&mut pm, s2(xx), s2(my), s2(xx), s2(my + cell * n as f32), s2(0.9), &grid);
        let yy = my + cell * i as f32;
        line(&mut pm, s2(mx), s2(yy), s2(mx + cell * n as f32), s2(yy), s2(0.9), &grid);
    }
    // block boundary double ticks (cluster reorder marks)
    let bp = solid(pal.ink);
    for &b in &[4usize, 7] {
        let xx = mx + cell * b as f32;
        let yy = my + cell * b as f32;
        line(&mut pm, s2(xx - 3.0), s2(my - 14.0), s2(xx - 3.0), s2(my - 6.0), s2(2.0), &bp);
        line(&mut pm, s2(xx + 1.0), s2(my - 14.0), s2(xx + 1.0), s2(my - 6.0), s2(2.0), &bp);
        line(&mut pm, s2(mx - 14.0), s2(yy - 3.0), s2(mx - 6.0), s2(yy - 3.0), s2(2.0), &bp);
        line(&mut pm, s2(mx - 14.0), s2(yy + 1.0), s2(mx - 6.0), s2(yy + 1.0), s2(2.0), &bp);
    }
    // strongest cell ringed
    let (mi, mj) = max_cell;
    let rx = mx + cell * mj as f32;
    let ry = my + cell * mi as f32;
    stroke_rect(&mut pm, s2(rx - 1.0), s2(ry - 1.0), s2(cell + 1.0), s2(cell + 1.0), s2(2.4), &acc);
    // leader from the max cell to the margin
    let lead = solid_a(pal.accent, 0.8);
    line(&mut pm, s2(rx + cell / 2.0), s2(ry - 2.0), s2(rx + cell / 2.0 + 24.0), s2(ry - 26.0), s2(1.5), &lead);
    fill_circle(&mut pm, s2(rx + cell / 2.0 + 24.0), s2(ry - 28.0), s2(3.0), &acc);
    // colorbar at the right
    let cb_x = 512.0;
    let cb_y = my + 8.0;
    let cb_h = cell * n as f32 - 16.0;
    let nb = 12;
    for k in 0..nb {
        let a = 0.85 * (k as f32 + 0.5) / nb as f32;
        let p = solid_a(pal.ink, a);
        fill_rect(&mut pm, s2(cb_x), s2(cb_y + cb_h * k as f32 / nb as f32), s2(16.0), s2(cb_h / nb as f32 - 1.0), &p);
    }
    stroke_rect(&mut pm, s2(cb_x), s2(cb_y), s2(16.0), s2(cb_h), s2(1.4), &ink);
    for k in 0..=3 {
        let yy = cb_y + cb_h * k as f32 / 3.0;
        line(&mut pm, s2(cb_x - 5.0), s2(yy), s2(cb_x), s2(yy), s2(1.2), &ink);
        line(&mut pm, s2(cb_x + 16.0), s2(yy), s2(cb_x + 21.0), s2(yy), s2(1.2), &ink);
    }
    // outer frame
    stroke_rect(&mut pm, s2(mx), s2(my), s2(cell * n as f32), s2(cell * n as f32), s2(2.0), &ink);
    pm
}

// ---------------------------------------------------------------------------
// 23. ERROR BAR MEADOW — a forest plot: per-study confidence intervals with
//     tall caps and estimate squares over row gridlines, the null-effect
//     line dashed through the field, weight bars at the right margin, and
//     the significant estimate accented.
// ---------------------------------------------------------------------------

fn errorbar(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let nr = 10 + rng.below(4); // 10..13 studies
    let x0 = 130.0;
    let x1 = 500.0;
    let w = x1 - x0;
    let top = 118.0;
    let bot = 448.0;
    let lane = (bot - top) / nr as f32;
    // log-odds mapping: value -1.0..1.1 -> x
    let vx = |v: f32| x0 + w * ((v + 1.0) / 2.1).clamp(0.0, 1.0);
    // row gridlines
    let grid = solid_a(pal.muted, 0.16);
    for i in 0..=nr {
        let yy = top + lane * i as f32;
        line(&mut pm, s2(76.0), s2(yy), s2(x1 + 8.0), s2(yy), s2(0.9), &grid);
    }
    // null line at 1.0
    let nx = vx(0.0);
    let nullpts: Vec<(f32, f32)> = (0..=14)
        .map(|q| (nx, top - 14.0 + (bot + 30.0 - top) * q as f32 / 14.0))
        .collect();
    dashed(&mut pm, &nullpts, 1.8, pal.muted, 0.75, 5, 4);
    // top null cap tick
    line(&mut pm, s2(nx - 8.0), s2(top - 18.0), s2(nx + 8.0), s2(top - 18.0), s2(2.2), &solid_a(pal.muted, 0.8));
    let mut acc_used = false;
    for i in 0..nr {
        let cy = top + lane * (i as f32 + 0.5);
        let est = rng.uniform_f32(-0.55, 0.95);
        let lo = est - rng.uniform_f32(0.10, 0.34);
        let hi = est + rng.uniform_f32(0.12, 0.42);
        let sig = (lo > 0.05) || (hi < -0.05);
        let use_acc = sig && !acc_used;
        if sig {
            acc_used = true;
        }
        let c = if use_acc { pal.accent } else { pal.ink };
        let sw = if use_acc { 3.0 } else { 2.8 };
        // CI horizontal + caps (>= 14 logical caps)
        line(&mut pm, s2(vx(lo)), s2(cy), s2(vx(hi)), s2(cy), s2(sw), &solid(c));
        for &vv in &[lo, hi] {
            line(&mut pm, s2(vx(vv)), s2(cy - 9.0), s2(vx(vv)), s2(cy + 9.0), s2(sw), &solid(c));
        }
        // estimate square (>= 10 logical)
        let esz = if use_acc { 14.5 } else { 13.0 };
        fill_rect(&mut pm, s2(vx(est) - esz / 2.0), s2(cy - esz / 2.0), s2(esz), s2(esz), &solid_a(c, 0.92));
        // weight bar at the right margin
        let wt = rng.uniform_f32(0.25, 1.0);
        let wb = solid_a(pal.ink, 0.65);
        fill_rect(&mut pm, s2(508.0), s2(cy - 9.0), s2(46.0 * wt), s2(12.0), &wb);
        line(&mut pm, s2(508.0), s2(cy - 12.0), s2(508.0), s2(cy + 12.0), s2(1.6), &solid_a(pal.ink, 0.75));
        // study tally dots at the left margin
        for k in 0..=i {
            if k < 13 {
                fill_circle(&mut pm, s2(92.0), s2(cy - 5.5 + 4.6 * k as f32), s2(1.5), &solid_a(pal.ink, 0.75));
            }
        }
    }
    // axis with log ticks
    let ay = 486.0;
    line(&mut pm, s2(x0 - 10.0), s2(ay), s2(x1 + 8.0), s2(ay), s2(2.2), &ink);
    for k in 0..=6 {
        let v = -1.0 + 2.1 * k as f32 / 6.0;
        let xx = vx(v);
        line(&mut pm, s2(xx), s2(ay), s2(xx), s2(ay + (if k % 2 == 0 { 8.0 } else { 4.0 })), s2(1.3), &ink);
    }
    // diamond for the pooled estimate at the bottom
    let px = vx(rng.uniform_f32(0.05, 0.4));
    let py = 470.0;
    let d = 12.0;
    let dia = [
        (px, py - d),
        (px + d, py),
        (px, py + d),
        (px - d, py),
        (px, py - d),
    ];
    polyline(&mut pm, &sp(&dia), s2(2.6), &acc);
    fill_circle(&mut pm, s2(px), s2(py), s2(2.2), &acc);
    // frame ticks
    for &(cxx, cyy) in &[(58.0, 96.0), (542.0, 96.0), (58.0, 516.0), (542.0, 516.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 24. PEDIGREE CHART — four generations of kinship squares and circles:
//     double mating lines, sibship drops, filled affected symbols,
//     half-filled carriers, the proband flagged with an accent pointer,
//     generation dashes at the left, and a symbol legend below.
// ---------------------------------------------------------------------------

fn genealogy_chart(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    // symbol painters
    let square = |pm: &mut Pixmap, x: f32, y: f32, kind: u8, c: Rgb| {
        let s = 24.0;
        let p_full = solid_a(c, 0.85);
        match kind {
            2 => fill_rect(pm, s2(x - s / 2.0), s2(y - s / 2.0), s2(s), s2(s), &p_full),
            1 => fill_rect(pm, s2(x - s / 2.0), s2(y - s / 2.0), s2(s / 2.0), s2(s), &p_full),
            _ => {}
        }
        stroke_rect(pm, s2(x - s / 2.0), s2(y - s / 2.0), s2(s), s2(s), s2(2.0), &solid(c));
    };
    let circle = |pm: &mut Pixmap, x: f32, y: f32, kind: u8, c: Rgb| {
        let r = 12.0;
        if kind == 2 {
            let p = solid_a(c, 0.85);
            fill_circle(pm, s2(x), s2(y), s2(r), &p);
        } else if kind == 1 {
            // half-filled: strip-fill the left half
            let p = solid_a(c, 0.85);
            let mut yy = y - r;
            while yy < y + r {
                let dy = yy - y;
                let half = (r * r - dy * dy).max(0.0).sqrt();
                fill_rect(pm, s2(x - half), s2(yy), s2(half), s2(1.8), &p);
                yy += 1.8;
            }
        }
        stroke_circle(pm, s2(x), s2(y), s2(r), s2(2.0), &solid(c));
    };
    let mating = |pm: &mut Pixmap, x0: f32, x1: f32, y: f32, c: Rgb| {
        let p = solid(c);
        line(pm, s2(x0), s2(y - 2.5), s2(x1), s2(y - 2.5), s2(1.8), &p);
        line(pm, s2(x0), s2(y + 2.5), s2(x1), s2(y + 2.5), s2(1.8), &p);
    };
    // generation bands
    let gens = [140.0f32, 240.0, 340.0, 440.0];
    for (gi, &gy) in gens.iter().enumerate() {
        let band: Vec<(f32, f32)> = (0..=20)
            .map(|q| (70.0 + 470.0 * q as f32 / 20.0, gy))
            .collect();
        dashed(&mut pm, &band, 0.9, pal.muted, 0.18, 3, 5);
        // generation dashes at the left (I..IV as tick counts)
        for k in 0..=gi {
            line(&mut pm, s2(52.0), s2(gy - 6.0 + 12.0 * k as f32), s2(62.0), s2(gy - 6.0 + 12.0 * k as f32), s2(2.0), &solid_a(pal.ink, 0.8));
        }
    }
    // Gen I couple
    let (g1m, g1f) = ((232.0, 140.0), (368.0, 140.0));
    square(&mut pm, g1m.0, g1m.1, 2, pal.ink);
    circle(&mut pm, g1f.0, g1f.1, 0, pal.ink);
    mating(&mut pm, g1m.0 + 14.0, g1f.0 - 14.0, 140.0, pal.ink);
    // sibship drop to gen II
    line(&mut pm, s2(300.0), s2(140.0), s2(300.0), s2(196.0), s2(1.8), &ink);
    let n2 = 4usize;
    let xs2: Vec<f32> = (0..n2).map(|k| 180.0 + 80.0 * k as f32).collect();
    line(&mut pm, s2(xs2[0]), s2(196.0), s2(xs2[n2 - 1]), s2(196.0), s2(1.8), &ink);
    let mut gen2: Vec<(f32, u8, bool)> = Vec::new();
    for k in 0..n2 {
        let x = xs2[k] + rng.uniform_f32(-6.0, 6.0);
        line(&mut pm, s2(x), s2(196.0), s2(x), s2(240.0), s2(1.8), &ink);
        let female = rng.bernoulli(0.5);
        let kind = rng.below(3) as u8;
        if female {
            circle(&mut pm, x, 240.0, kind, pal.ink);
        } else {
            square(&mut pm, x, 240.0, kind, pal.ink);
        }
        gen2.push((x, kind, female));
    }
    // gen II couples for two of them: spouses outside
    let couple_ids = [0usize, 2];
    let mut gen3: Vec<(f32, bool)> = Vec::new();
    for &cid in &couple_ids {
        let (x, _kind, female) = gen2[cid];
        let spx = x + 74.0;
        // spouse symbol (unaffected)
        if female {
            square(&mut pm, spx, 240.0, 0, pal.ink);
        } else {
            circle(&mut pm, spx, 240.0, 0, pal.ink);
        }
        mating(&mut pm, x + 15.0, spx - 15.0, 240.0, pal.ink);
        // children (gen III)
        let mid = (x + spx) / 2.0;
        line(&mut pm, s2(mid), s2(240.0), s2(mid), s2(296.0), s2(1.8), &ink);
        let nc = 2 + rng.below(2);
        let cw = 54.0;
        let start = mid - cw * (nc as f32 - 1.0) / 2.0;
        line(&mut pm, s2(start), s2(296.0), s2(start + cw * (nc - 1) as f32), s2(296.0), s2(1.8), &ink);
        for q in 0..nc {
            let cx = start + cw * q as f32;
            line(&mut pm, s2(cx), s2(296.0), s2(cx), s2(340.0), s2(1.8), &ink);
            let kind = rng.below(3) as u8;
            let fem = rng.bernoulli(0.5);
            if fem {
                circle(&mut pm, cx, 340.0, kind, pal.ink);
            } else {
                square(&mut pm, cx, 340.0, kind, pal.ink);
            }
            gen3.push((cx, fem));
        }
    }
    // gen IV: children of the first gen III individual that has a spouse
    if let Some(&(gx, gfem)) = gen3.first() {
        let spx = gx + 66.0;
        if gfem {
            square(&mut pm, spx, 340.0, 0, pal.ink);
        } else {
            circle(&mut pm, spx, 340.0, 0, pal.ink);
        }
        mating(&mut pm, gx + 15.0, spx - 15.0, 340.0, pal.ink);
        let mid = (gx + spx) / 2.0;
        line(&mut pm, s2(mid), s2(340.0), s2(mid), s2(396.0), s2(1.8), &ink);
        let nc = 2 + rng.below(2);
        let cw = 46.0;
        let start = mid - cw * (nc as f32 - 1.0) / 2.0;
        line(&mut pm, s2(start), s2(396.0), s2(start + cw * (nc - 1) as f32), s2(396.0), s2(1.8), &ink);
        for q in 0..nc {
            let cx = start + cw * q as f32;
            line(&mut pm, s2(cx), s2(396.0), s2(cx), s2(440.0), s2(1.8), &ink);
            let kind = rng.below(3) as u8;
            if rng.bernoulli(0.5) {
                circle(&mut pm, cx, 440.0, kind, pal.ink);
            } else {
                square(&mut pm, cx, 440.0, kind, pal.ink);
            }
        }
    }
    // proband: accent pointer at a gen III individual
    if let Some(&(px, _)) = gen3.get(1 + rng.below(gen3.len().saturating_sub(1)).max(1)) {
        line(&mut pm, s2(px - 26.0), s2(366.0), s2(px - 12.0), s2(352.0), s2(2.4), &acc);
        line(&mut pm, s2(px - 26.0), s2(366.0), s2(px - 12.0), s2(358.0), s2(2.4), &acc);
        stroke_circle(&mut pm, s2(px), s2(340.0), s2(17.0), s2(2.0), &acc);
    }
    // legend at the bottom
    let ly = 496.0;
    square(&mut pm, 110.0, ly, 2, pal.ink);
    square(&mut pm, 170.0, ly, 1, pal.ink);
    circle(&mut pm, 230.0, ly, 2, pal.ink);
    circle(&mut pm, 290.0, ly, 0, pal.ink);
    let leg = solid_a(pal.muted, 0.7);
    for k in 0..4 {
        line(&mut pm, s2(244.0 + 46.0 * k as f32), s2(ly), s2(252.0 + 46.0 * k as f32), s2(ly), s2(1.1), &leg);
        fill_circle(&mut pm, s2(256.0 + 46.0 * k as f32), s2(ly), s2(1.4), &leg);
    }
    // registration corners
    for &(cxx, cyy) in &[(56.0, 92.0), (544.0, 92.0), (56.0, 524.0), (544.0, 524.0)] {
        let dx = if cxx < 300.0 { 1.0 } else { -1.0 };
        let dy = if cyy < 300.0 { 1.0 } else { -1.0 };
        corner_tick(&mut pm, cxx, cyy, dx, dy, 12.0, pal.muted, 0.6);
    }
    pm
}

// ---------------------------------------------------------------------------
// 25. LINE SPECTRA — an emission spectrum: a forest of spikes over a
//     baseline with wavelength ticks, region wash bands between dashed
//     separators, two accented emission lines with halo dots, leader
//     callouts for the strongest peaks, and a series bracket above.
// ---------------------------------------------------------------------------

fn spectra_plot(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let x0 = 78.0;
    let x1 = 522.0;
    let w = x1 - x0;
    let base = 430.0;
    // region wash bands + separators
    let nreg = 4usize;
    for r in 0..nreg {
        let bx = x0 + w * r as f32 / nreg as f32;
        if r % 2 == 0 {
            let p = solid_a(pal.muted, 0.05);
            fill_rect(&mut pm, s2(bx), s2(120.0), s2(w / nreg as f32), s2(base - 120.0), &p);
        }
        let sep: Vec<(f32, f32)> = (0..=10)
            .map(|q| (bx, 122.0 + (base - 122.0) * q as f32 / 10.0))
            .collect();
        dashed(&mut pm, &sep, 0.9, pal.muted, 0.3, 2, 5);
    }
    // spikes: clustered emission lines
    let nsp = 38 + rng.below(16);
    let mut spikes: Vec<(f32, f32, bool)> = Vec::new(); // (x, height, strong)
    let clusters = 5 + rng.below(3);
    for c in 0..clusters {
        let ccenter = x0 + w * (c as f32 + 0.5) / clusters as f32 + rng.uniform_f32(-10.0, 10.0);
        let nhere = 3 + rng.below(4);
        for _ in 0..nhere {
            let x = ccenter + rng.uniform_f32(-16.0, 16.0);
            let strong = rng.bernoulli(0.18);
            let h = if strong {
                rng.uniform_f32(160.0, 260.0)
            } else {
                rng.uniform_f32(18.0, 110.0)
            };
            spikes.push((x.clamp(x0 + 4.0, x1 - 4.0), h, strong));
        }
    }
    // also a few isolated lines
    for _ in 0..nsp.saturating_sub(spikes.len()).max(0) {
        let x = x0 + rng.uniform_f32(0.02, 0.98) * w;
        let h = rng.uniform_f32(14.0, 90.0);
        spikes.push((x, h, false));
    }
    // find the two strongest
    let mut order: Vec<usize> = (0..spikes.len()).collect();
    order.sort_by(|&a, &b| {
        spikes[b]
            .1
            .partial_cmp(&spikes[a].1)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let top2: Vec<usize> = order.iter().take(2).cloned().collect();
    for (k, &(sx, sh, strong)) in spikes.iter().enumerate() {
        let is_top = top2.contains(&k);
        let c = if is_top { pal.accent } else { pal.ink };
        let lw = if is_top {
            3.4
        } else if strong {
            2.6
        } else {
            1.9
        };
        line(&mut pm, s2(sx), s2(base), s2(sx), s2(base - sh), s2(lw), &solid_a(c, if strong || is_top { 0.95 } else { 0.8 }));
        // peak cap dot for strong lines
        if strong || is_top {
            fill_circle(&mut pm, s2(sx), s2(base - sh - 3.5), s2(2.4), &solid(c));
        }
        if is_top {
            stroke_circle(&mut pm, s2(sx), s2(base - sh - 3.5), s2(6.5), s2(1.6), &acc);
        }
    }
    // leader callouts for the two strongest
    for (k, &si) in top2.iter().enumerate() {
        let (sx, sh, _) = spikes[si];
        let lx = (sx + 34.0 * (k as f32 - 0.5)).clamp(x0 + 20.0, x1 - 20.0);
        let ly = 128.0 + 26.0 * k as f32;
        let lead = solid_a(pal.accent, 0.8);
        line(&mut pm, s2(sx), s2(base - sh - 12.0), s2(sx), s2(ly + 8.0), s2(1.4), &lead);
        line(&mut pm, s2(sx), s2(ly + 8.0), s2(lx), s2(ly + 8.0), s2(1.4), &lead);
        line(&mut pm, s2(lx), s2(ly + 8.0), s2(lx), s2(ly), s2(1.4), &lead);
        stroke_rect(&mut pm, s2(lx - 9.0), s2(ly - 9.0), s2(18.0), s2(18.0), s2(1.6), &lead);
        fill_circle(&mut pm, s2(lx), s2(ly), s2(2.4), &acc);
    }
    // series bracket above a cluster region
    let bc = 1 + rng.below(clusters - 1);
    let bx0 = x0 + w * bc as f32 / clusters as f32 + 4.0;
    let bx1 = x0 + w * (bc + 1) as f32 / clusters as f32 - 4.0;
    let by = 104.0;
    let bp = solid_a(pal.ink, 0.8);
    line(&mut pm, s2(bx0), s2(by), s2(bx1), s2(by), s2(2.0), &bp);
    line(&mut pm, s2(bx0), s2(by), s2(bx0), s2(by + 9.0), s2(2.0), &bp);
    line(&mut pm, s2(bx1), s2(by), s2(bx1), s2(by + 9.0), s2(2.0), &bp);
    let mid = (bx0 + bx1) / 2.0;
    line(&mut pm, s2(mid), s2(by), s2(mid), s2(by - 9.0), s2(2.0), &bp);
    fill_circle(&mut pm, s2(mid), s2(by - 12.0), s2(2.2), &bp);
    // baseline + wavelength axis
    line(&mut pm, s2(x0 - 12.0), s2(base), s2(x1 + 12.0), s2(base), s2(2.6), &ink);
    for i in 0..=10 {
        let xx = x0 + w * i as f32 / 10.0;
        let tl = if i % 2 == 0 { 9.0 } else { 4.5 };
        line(&mut pm, s2(xx), s2(base), s2(xx), s2(base + tl), s2(1.3), &ink);
    }
    // secondary ruler
    ruler(&mut pm, x0 - 12.0, 478.0, x1 + 12.0, 10, 2, pal.ink, 0.7, -1.0);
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
