//! SCHOOL S01D — ROUND-4 PORTS, SLICE B: eight design species ported from
//! the approved Python reference (`scripts/atlas_r4/engines4.py` and
//! `chimera.py`).
//!
//! Design language: material culture, cartography and code — each plate is
//! a quiet specimen drawing in ink with one restrained accent.  Knotted
//! Andean record cords hung from a headrail, knot clusters encoding digits
//! down each pendant cord; a planispheric astrolabe dial with a 72-tick
//! reticulation, three graduated rings carrying data arcs, an eccentric
//! register ring, crosshair and pointer; a celestial chart with zodiac
//! band ticks, a tilted ecliptic ellipse, linked constellations and one
//! parabolic comet; the zen multi-seed growth ring field drawn as wobbly
//! distance level sets, every third ring accented, widths tapering
//! outward; braille code blocks as a tactile dot matrix of pseudo-text
//! cells; telegraph message bands of dashes and dots with hairline
//! separators; the American bar quilt — solid hand-dyed bars, sashing,
//! quilting stitches and one applique diamond; and CHIMERA, the
//! crossbreeding engine, ported as a layered orchestration — a seed-drawn
//! genome (field, motion, stripe ground, circle motif, branch figure,
//! frame) woven into one composition of stripes + circles + branches.
//!
//! Shared conventions: logical 600x600 coordinates scaled 2x on draw;
//! primary marks at least 1.2 logical px wide at alpha >= 0.5; washes sit
//! in the faint band; compositions fill the plate with 2..50% ink; no
//! letters or glyphs anywhere; every species draws at least three
//! parameters from the seed; nothing panics and no unsafe code is used.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::{lerp, Palette};
use crate::pcg::Pcg64;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

type Pt = (f32, f32);

const PI: f64 = std::f64::consts::PI;
const TAU: f64 = std::f64::consts::TAU;

// ---------------------------------------------------------------------------
// shared helpers — coordinates are LOGICAL 600x600 units; every wrapper
// scales by s2() before touching the canvas.  Nothing here can panic.
// ---------------------------------------------------------------------------

/// Straight segment in logical units.
fn ln(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, p: &Paint<'static>) {
    canvas::line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), p);
}

/// Open polyline in logical units.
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

/// Outlined axis-aligned rectangle in logical units.
fn sr(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, lw: f32, p: &Paint<'static>) {
    canvas::stroke_rect(pm, s2(x), s2(y), s2(w.max(0.2)), s2(h.max(0.2)), s2(lw), p);
}

/// Sampled elliptical arc (y-down canvas angles), f64 angles for precision.
fn ellipse_pts(cx: f32, cy: f32, rx: f32, ry: f32, a0: f64, a1: f64, n: usize) -> Vec<Pt> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            (cx + rx * a.cos() as f32, cy + ry * a.sin() as f32)
        })
        .collect()
}

/// Circular arc as a point list — tiny-skia has no arc primitive, so every
/// arc in this school is a sampled polyline (see `pl`).
fn arc_pts(cx: f32, cy: f32, r: f32, a0: f64, a1: f64, n: usize) -> Vec<Pt> {
    ellipse_pts(cx, cy, r, r, a0, a1, n)
}

/// Closed ellipse outline in logical units.
fn ell(pm: &mut Pixmap, cx: f32, cy: f32, rx: f32, ry: f32, w: f32, p: &Paint<'static>) {
    let mut pts = ellipse_pts(cx, cy, rx, ry, 0.0, TAU, 56);
    if let Some(&first) = pts.first() {
        pts.push(first);
        pl(pm, &pts, w, p);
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

/// Closed polygon outline in logical units.
fn stroke_poly(pm: &mut Pixmap, pts: &[Pt], w: f32, p: &Paint<'static>) {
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

// ---------------------------------------------------------------------------
// 1. quipu — knotted Andean record cords
// ---------------------------------------------------------------------------

/// A primary-source bookkeeping plate: one headrail, seven to ten pendant
/// cords, each carrying knot clusters that encode digits — single loops
/// for 1, stacked clusters for 2..4, and the occasional long figure-eight
/// knot.  One cord is dyed in the accent.
pub fn quipu(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    let ncords = rng.int(7, 11) as usize; // 7..10 pendant cords
    let bar_y = 65.0f32;
    // the headrail
    canvas::fill_rounded_rect(
        &mut pm,
        s2(35.0),
        s2(bar_y - 11.0),
        s2(530.0),
        s2(22.0),
        s2(11.0),
        &ink,
    );
    let acc_c = rng.below(ncords); // the one accented cord
    for k in 0..ncords {
        let x = 60.0 + k as f32 * 480.0 / (ncords - 1).max(1) as f32;
        // grommet loop hanging over the rail
        ell(&mut pm, x, bar_y - 13.0, 13.0, 27.0, 4.0, &ink);
        let clen = rng.uniform(270.0, 470.0) as f32; // cord length
        let paint = if k == acc_c { &acc } else { &ink };
        ln(&mut pm, x, bar_y, x, bar_y + clen, 4.0, paint);
        // knot clusters: digit groups down the cord
        let mut y = bar_y + rng.uniform(25.0, 55.0) as f32;
        let nknots = rng.int(3, 8); // 3..7 clusters
        for _ in 0..nknots {
            if y > 540.0 {
                break; // keep the plate breathing inside the margin
            }
            let t = rng.int(1, 5); // digit value 1..4
            if t == 1 {
                ell(&mut pm, x, y, 7.5, 5.5, 4.0, paint);
            } else {
                for j in 0..t {
                    let yy = y + j as f32 * 12.0;
                    if yy < 548.0 {
                        ell(&mut pm, x, yy, 7.0, 5.0, 3.5, paint);
                    }
                }
            }
            y += 17.0 + t as f32 * 13.0;
            // occasional long knot (figure-eight register)
            let long_knot = rng.bernoulli(0.3);
            if long_knot && y < 520.0 {
                ell(&mut pm, x, y + 5.5, 6.0, 19.0, 3.5, paint);
                y += 35.0;
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 2. dial — astronomical instrument dial (the r4 astrolabe)
// ---------------------------------------------------------------------------

/// The praised astrolabe instrument: a limb circle with a 72-tick
/// reticulation (every sixth tick major), three graduated rings each
/// carrying one seed-drawn data arc, an eccentric register ring in the
/// accent, a crosshair, a centre boss and one pointer with an index
/// collar.
pub fn dial(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let (cx, cy) = (300.0f32, 300.0f32);
    let r = 264.0f32; // limb radius
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    sc(&mut pm, cx, cy, r, 4.0, &ink);
    // 72-tick reticulation, majors every 30 degrees
    for i in 0..72 {
        let a = i as f64 * PI / 36.0;
        let (l, w) = if i % 6 == 0 { (13.0f32, 4.0f32) } else { (6.5f32, 2.0f32) };
        let r1 = r - 6.0;
        ln(
            &mut pm,
            cx + r1 * a.cos() as f32,
            cy + r1 * a.sin() as f32,
            cx + (r1 - l) * a.cos() as f32,
            cy + (r1 - l) * a.sin() as f32,
            w,
            &ink,
        );
    }
    // graduated rings
    for &f in &[0.80f32, 0.62, 0.44] {
        sc(&mut pm, cx, cy, r * f, 2.0, &ink);
    }
    // data arcs riding the rings
    for &f in &[0.80f32, 0.62, 0.44] {
        let rr = r * f;
        let a0 = rng.uniform(0.0, TAU);
        let span = rng.uniform(0.6, 2.4);
        let is_acc = rng.bernoulli(0.3);
        let w = if is_acc { 9.0 } else { 6.0 };
        let paint = if is_acc { &acc } else { &ink };
        let pts = arc_pts(cx, cy, rr, a0, a0 + span, 48);
        pl(&mut pm, &pts, w, paint);
    }
    // eccentric register ring
    let er = r * 0.26;
    let ex = cx + rng.uniform(-20.0, 20.0) as f32;
    let ey = cy + rng.uniform(-20.0, 20.0) as f32;
    sc(&mut pm, ex, ey, er, 4.5, &acc);
    // crosshair
    ln(&mut pm, cx - r * 0.9, cy, cx + r * 0.9, cy, 2.0, &ink);
    ln(&mut pm, cx, cy - r * 0.9, cx, cy + r * 0.9, 2.0, &ink);
    fc(&mut pm, cx, cy, 6.0, &ink);
    // pointer with index collar
    let pa = rng.uniform(0.0, TAU);
    let px = cx + r * 0.72 * pa.cos() as f32;
    let py = cy + r * 0.72 * pa.sin() as f32;
    ln(&mut pm, cx, cy, px, py, 5.0, &ink);
    sc(&mut pm, px, py, 8.0, 3.0, &ink);
    pm
}

// ---------------------------------------------------------------------------
// 3. star_chart — celestial graticule with an ecliptic and a comet
// ---------------------------------------------------------------------------

/// A star atlas plate: the graticule circle with alternating zodiac ticks,
/// the ecliptic as a 23.4-degree tilted ellipse in the accent, the
/// celestial equator as a hairline, five to eight linked constellations
/// of filled stars, and one parabolic comet sweeping the chart with a
/// bright head.
pub fn star_chart(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let (cx, cy) = (300.0f32, 300.0f32);
    let r = 258.0f32;
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    sc(&mut pm, cx, cy, r, 3.5, &ink);
    // zodiac band ticks: majors on the even stations
    for i in 0..24 {
        let a = i as f64 * PI / 12.0;
        let l = if i % 2 == 0 { 17.0f32 } else { 9.0f32 };
        ln(
            &mut pm,
            cx + r * a.cos() as f32,
            cy + r * a.sin() as f32,
            cx + (r - l) * a.cos() as f32,
            cy + (r - l) * a.sin() as f32,
            3.5,
            &ink,
        );
    }
    // ecliptic: tilted ellipse
    let ecc = r * 0.16;
    let tilt = (23.4f64).to_radians();
    let (ct, st) = (tilt.cos(), tilt.sin());
    let mut epts: Vec<Pt> = Vec::with_capacity(202);
    for i in 0..=200 {
        let t = i as f64 / 200.0 * TAU;
        let ex = r as f64 * 0.96 * t.cos();
        let ey = ecc as f64 * t.sin();
        epts.push((
            cx + (ex * ct - ey * st) as f32,
            cy + (ex * st + ey * ct) as f32,
        ));
    }
    let first = epts[0];
    epts.push(first);
    pl(&mut pm, &epts, 4.0, &acc);
    // celestial equator
    ln(&mut pm, cx - r, cy, cx + r, cy, 1.5, &ink);
    // constellations: chains of linked, filled stars
    let ncon = rng.int(5, 9); // 5..8 figures
    for _ in 0..ncon {
        let ox = cx + rng.uniform(-(r * 0.52) as f64, (r * 0.52) as f64) as f32;
        let oy = cy + rng.uniform(-(r * 0.52) as f64, (r * 0.52) as f64) as f32;
        let nst = rng.int(4, 8); // 4..7 stars
        let mut st_vec: Vec<Pt> = Vec::with_capacity(nst as usize);
        for _ in 0..nst {
            let dx = rng.uniform(-70.0, 70.0) as f32;
            let dy = rng.uniform(-70.0, 70.0) as f32;
            st_vec.push((ox + dx, oy + dy));
        }
        for pair in st_vec.windows(2) {
            ln(&mut pm, pair[0].0, pair[0].1, pair[1].0, pair[1].1, 3.0, &ink);
        }
        for &(sx, sy) in &st_vec {
            let rad = rng.uniform(3.0, 7.5) as f32;
            fc(&mut pm, sx, sy, rad, &ink);
        }
    }
    // comet: parabolic sweep with a bright head
    let pth: Vec<Pt> = (0..40)
        .map(|i| {
            let t = -1.05 + 2.1 * i as f64 / 39.0;
            (cx + r * 0.95 * t as f32, cy + r * 0.5 * (t * t - 0.7) as f32)
        })
        .collect();
    pl(&mut pm, &pth, 4.5, &acc);
    let (hx, hy) = pth[39];
    fc(&mut pm, hx, hy, 7.5, &acc);
    pm
}

// ---------------------------------------------------------------------------
// 4. aura — multi-seed growth rings, distance-transform level sets
// ---------------------------------------------------------------------------

/// Fronts every `spacing` grid units up to `cap`.
fn aura_levels(spacing: f32, cap: f32) -> Vec<f32> {
    let mut levels: Vec<f32> = Vec::new();
    let mut lv = spacing.max(1.0);
    while lv < cap {
        levels.push(lv);
        lv += spacing;
    }
    levels
}

/// The praised zen composition: three to six growth centres scattered
/// across the plate; around them, a wobbled multi-seed distance field
/// (three harmonic ripples bend each front) is drawn as evenly spaced
/// level-set rings — every third ring accented, stroke widths tapering
/// from the inner to the outer front.
pub fn aura(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let g: usize = 300; // field grid (300 units span the 600-unit plate)
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    let ns = rng.int(3, 7) as usize; // 3..6 seed centres
    let mut seeds: Vec<(f32, f32)> = Vec::with_capacity(ns);
    for _ in 0..ns {
        let sx = rng.uniform(60.0, 240.0) as f32;
        let sy = rng.uniform(60.0, 240.0) as f32;
        seeds.push((sx, sy));
    }
    // three harmonic ripples shared by every seed front
    let mut wob: Vec<(f64, f64, f64)> = Vec::with_capacity(3);
    for _ in 0..3 {
        let m = rng.uniform(1.0, 4.0);
        let ph = rng.uniform(0.0, TAU);
        let amp = rng.uniform(10.0, 26.0);
        wob.push((m, ph, amp));
    }
    // wobbled multi-seed distance field
    let mut d = vec![0f32; g * g];
    let mut dmax = 0f32;
    for j in 0..g {
        let y = j as f32 + 0.5;
        for i in 0..g {
            let x = i as f32 + 0.5;
            let mut best = f32::INFINITY;
            for &(sx, sy) in &seeds {
                let a = (y - sy).atan2(x - sx);
                let mut w = 1.0f32;
                for &(m, ph, amp) in &wob {
                    w += amp as f32 * ((m as f32) * a + ph as f32).sin() / 60.0;
                }
                w = w.max(0.35); // keep the front oriented outward
                let dist = (x - sx).hypot(y - sy) / w;
                if dist < best {
                    best = dist;
                }
            }
            d[j * g + i] = best;
            if best > dmax {
                dmax = best;
            }
        }
    }
    // evenly spaced level sets; a sparse layout halves the spacing so the
    // plate always carries a full family of fronts
    let mut spacing = rng.uniform(16.0, 24.0) as f32;
    let cap = dmax * 0.95;
    let mut levels = aura_levels(spacing, cap);
    if levels.len() < 5 {
        spacing *= 0.5;
        levels = aura_levels(spacing, cap);
    }
    if levels.is_empty() {
        levels.push(cap.max(4.0) * 0.5);
    }
    let nlev = levels.len().max(1);
    let k = 600.0 / g as f32; // grid -> logical
    for (idx, &lv) in levels.iter().enumerate() {
        let segs = canvas::contour_segments(&d, g, g, lv);
        if segs.is_empty() {
            continue;
        }
        let t = idx as f32 / (nlev - 1).max(1) as f32;
        let w = 3.0 - 1.4 * t; // widths taper outward 3.0 -> 1.6
        let paint = if idx % 3 == 0 { &acc } else { &ink };
        let mut pb = PathBuilder::new();
        for &(x0, y0, x1, y1) in &segs {
            pb.move_to(s2(x0 * k), s2(y0 * k));
            pb.line_to(s2(x1 * k), s2(y1 * k));
        }
        if let Some(path) = pb.finish() {
            pm.stroke_path(
                &path,
                paint,
                &Stroke {
                    width: s2(w).max(0.6),
                    ..Stroke::default()
                },
                Transform::identity(),
                None,
            );
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 5. braille — raised-dot code blocks (pseudo-text)
// ---------------------------------------------------------------------------

/// A tactile page of code: a 9x7 grid of cells, each cell raising one to
/// four dots of a two-column three-row matrix.  Cells are sometimes left
/// blank; rare dots carry the accent.  The dot pattern is generated, not
/// read — pseudo-text, an alphabet seen but not spelled.
pub fn braille(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    let (cols, rows) = (9usize, 7usize);
    // cell box inset to the breathing margin: (30,30)-(570,570)
    let cw = 540.0 / cols as f32;
    let chh = 540.0 / rows as f32;
    let rad = cw * 0.135;
    for row in 0..rows {
        for col in 0..cols {
            if rng.bernoulli(0.13) {
                continue; // blank cell
            }
            let x0 = 30.0 + col as f32 * cw + cw * 0.22;
            let y0 = 30.0 + row as f32 * chh + chh * 0.20;
            let ndot = 1 + rng.int(0, 4) as usize; // 1..4 raised dots
            let picked = rng.sample_indices(6, ndot);
            for &idx in &picked {
                let dy = idx / 2; // three rows
                let dx = idx % 2; // two columns
                let px = x0 + dx as f32 * cw * 0.40;
                let py = y0 + dy as f32 * chh * 0.28;
                let is_acc = rng.bernoulli(0.07);
                let paint = if is_acc { &acc } else { &ink };
                fc(&mut pm, px, py, rad, paint);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. morse — telegraph dash-dot bands (pseudo-text)
// ---------------------------------------------------------------------------

/// A transmission sheet: twelve to seventeen message bands of generated
/// dashes, dots and word gaps, each band with its own unit width and
/// entry indent; every fifth band closes with a muted hairline separator.
/// One band in six transmits in the accent.
pub fn morse(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    let muted = canvas::solid(pal.muted);
    let nrows = rng.int(12, 18) as usize; // 12..17 bands
    let (y0, y1) = (42.0f32, 568.0f32);
    for r in 0..nrows {
        let y = y0 + r as f32 * (y1 - y0) / (nrows - 1).max(1) as f32;
        let unit = rng.uniform(10.0, 18.0) as f32; // this band's unit width
        let mut x = rng.uniform(35.0, 130.0) as f32; // entry indent
        let is_acc = rng.bernoulli(0.16);
        let paint = if is_acc { &acc } else { &ink };
        while x < 520.0 {
            if rng.bernoulli(0.20) {
                x += unit * 2.75; // word gap
                continue;
            }
            let h = unit * 0.72;
            if rng.bernoulli(0.5) {
                // dash
                let w = unit * 2.6;
                canvas::fill_rounded_rect(
                    &mut pm,
                    s2(x),
                    s2(y - h / 2.0),
                    s2(w),
                    s2(h),
                    s2(h / 2.0),
                    paint,
                );
                x += w + unit * 0.45;
            } else {
                // dot
                fc(&mut pm, x + h / 2.0, y, h / 2.0, paint);
                x += h + unit * 0.45;
            }
        }
        if r % 5 == 4 {
            // message separator hairline
            ln(&mut pm, 35.0, y + 17.0, 565.0, y + 17.0, 1.5, &muted);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. quilt — Amish-style solid bar quilt
// ---------------------------------------------------------------------------

/// The praised American Quilt: four to six hand-dyed solid bars — ink,
/// accent and a mid-tone — set with paper sashing inside a double
/// border, quilted with vertical running stitches in thread-colour, one
/// bar carrying a paper-thread applique diamond at the centre.
pub fn quilt(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink_p = canvas::solid(pal.ink);
    let acc_p = canvas::solid(pal.accent);
    let mid_p = canvas::solid(lerp(pal.paper, pal.ink, 0.52));
    let paper_p = canvas::solid(pal.paper);
    let m = 40.0f32; // field edge
    let sash = 12.0f32; // sashing between bars
    let n = rng.int(4, 7) as usize; // 4..6 bars
    let mut ws: Vec<f32> = (0..n).map(|_| rng.uniform(0.6, 1.6) as f32).collect();
    let sum: f32 = ws.iter().sum();
    let total = 520.0 - sash * (n - 1) as f32;
    for w in ws.iter_mut() {
        *w = *w / sum.max(1e-6) * total;
    }
    // double border
    sr(&mut pm, 27.0, 27.0, 546.0, 546.0, 6.5, &ink_p);
    sr(&mut pm, 36.0, 36.0, 528.0, 528.0, 3.0, &ink_p);
    let acc_bar = rng.below(n); // the bar that carries the accent
    let mut x = m;
    let mut acc_x0 = m;
    let mut acc_w = 0.0f32;
    for k in 0..n {
        let w = ws[k];
        let pick = rng.f64();
        let mut paint = if pick < 0.38 {
            &ink_p
        } else if pick < 0.68 {
            &acc_p
        } else {
            &mid_p
        };
        if k == acc_bar {
            paint = &acc_p;
            acc_x0 = x;
            acc_w = w;
        }
        canvas::fill_rect(&mut pm, s2(x), s2(m), s2(w), s2(520.0), paint);
        // quilting stitches in thread-colour
        for off in [6.0f32, w - 6.0] {
            if off > 0.0 && off < w {
                let xx = x + off;
                let mut yy = m + 13.0;
                while yy + 8.0 < 552.0 {
                    ln(&mut pm, xx, yy, xx, yy + 8.0, 2.5, &paper_p);
                    yy += 21.0;
                }
            }
        }
        x += w + sash;
    }
    // applique diamond on the accent bar
    let cxx = acc_x0 + acc_w / 2.0;
    let cyy = 300.0;
    let d = (acc_w * 0.36).min(75.0);
    stroke_poly(
        &mut pm,
        &[(cxx, cyy - d), (cxx + d, cyy), (cxx, cyy + d), (cxx - d, cyy)],
        4.5,
        &paper_p,
    );
    pm
}

// ---------------------------------------------------------------------------
// 8. chimera — the crossbreeding engine, as layered orchestration
// ---------------------------------------------------------------------------

/// The simplified genome: the crossbreeding slots of the reference
/// (`chimera.py`) condensed to what one composition needs — where anchors
/// live (field), how space is deformed (motion), the stripe ground, the
/// circle motif family, the branch figure, and how the layers are
/// framed.  Every slot is drawn from the seed, so every cover is its own
/// hybrid.
struct Genome {
    field: usize,       // 0 grid_jitter, 1 radial_shells, 2 spiral_arms
    motion: usize,     // 0 identity, 1 wave, 2 swirl
    stripe_dir: usize, // 0 vertical, 1 horizontal, 2 diagonal
    stripe_w: f32,
    stripe_pitch: f32,
    stripe_alpha: f32,
    ring_style: usize, // 0 rings, 1 rings+dots, 2 dots
    nbranch: usize,
    branch_len: f32,
    branch_spread: f32,
    frame: usize, // 0 single, 1 echo, 2 vignette
    n: usize,
}

fn chimera_genome(rng: &mut Pcg64) -> Genome {
    Genome {
        field: rng.below(3),
        motion: rng.below(3),
        stripe_dir: rng.below(3),
        stripe_w: rng.uniform(8.0, 20.0) as f32,
        stripe_pitch: rng.uniform(26.0, 46.0) as f32,
        stripe_alpha: rng.uniform(0.10, 0.18) as f32,
        ring_style: rng.below(3),
        nbranch: rng.int(3, 6) as usize, // 3..5 branch figures
        branch_len: rng.uniform(60.0, 110.0) as f32,
        branch_spread: rng.uniform(0.5, 1.1) as f32,
        frame: rng.below(3),
        n: rng.int(40, 90) as usize, // anchor count
    }
}

/// The field slots: jittered grid, radial shells or spiral arms, each
/// anchor carrying a weight (its motif size and rank).
fn chimera_field(rng: &mut Pcg64, field: usize, n: usize) -> Vec<(f32, f32, f32)> {
    let mut pts: Vec<(f32, f32, f32)> = Vec::new();
    match field {
        0 => {
            // jittered grid
            let k = ((n as f64).sqrt().round() as usize).max(2);
            let cell = 540.0 / k as f32;
            for j in 0..k {
                for i in 0..k {
                    let jx = rng.uniform(-0.24, 0.24) as f32;
                    let jy = rng.uniform(-0.24, 0.24) as f32;
                    let wt = rng.uniform(0.25, 1.0) as f32;
                    pts.push((
                        30.0 + (i as f32 + 0.5) * cell + jx * cell,
                        30.0 + (j as f32 + 0.5) * cell + jy * cell,
                        wt,
                    ));
                }
            }
        }
        1 => {
            // radial shells with a three-lobed wobble
            let nsh = rng.int(5, 11) as usize; // 5..10 shells
            for s in 0..nsh {
                let rr = 40.0 + s as f32 / (nsh - 1).max(1) as f32 * 210.0;
                let base = (n / nsh) as f32;
                let cnt = (base * (0.4 + 0.6 * s as f32 / nsh as f32)).max(6.0) as usize;
                let ph = rng.uniform(0.0, TAU) as f32;
                for i in 0..cnt {
                    let a = (i as f64 + 0.5) / cnt as f64 * TAU;
                    let wt = rng.uniform(0.3, 1.0) as f32;
                    let wob = 1.0 + 0.10 * (3.0 * a as f32 + ph).sin();
                    pts.push((
                        300.0 + rr * wob * a.cos() as f32,
                        300.0 + rr * wob * a.sin() as f32,
                        wt,
                    ));
                }
            }
        }
        _ => {
            // logarithmic spiral arms
            let narm = rng.int(2, 6) as usize; // 2..5 arms
            let per = (n / narm).max(6);
            for k in 0..narm {
                let off = k as f64 * TAU / narm as f64;
                for i in 0..per {
                    let t = 0.06 + 0.89 * i as f64 / (per - 1).max(1) as f64;
                    let aj = rng.uniform(-0.10, 0.10);
                    let wt = rng.uniform(0.25, 1.0) as f32;
                    let rr = t as f32 * 250.0;
                    let a = off + 4.6 * t + aj;
                    pts.push((
                        300.0 + rr * a.cos() as f32,
                        300.0 + rr * a.sin() as f32,
                        wt,
                    ));
                }
            }
        }
    }
    pts
}

/// The motion slots: identity, a travelling wave, or a coherent swirl
/// (the reference swirl's per-point angle was numerically wild; here it
/// is a real rotation field, strongest at the centre).
fn chimera_motion(motion: usize, pts: &mut [(f32, f32, f32)], rng: &mut Pcg64) {
    match motion {
        1 => {
            let ph = rng.uniform(0.0, TAU) as f32;
            for p in pts.iter_mut() {
                p.0 += 17.0 * (p.1 / 600.0 * 6.0 * std::f32::consts::PI + ph).sin();
                p.1 += 17.0 * (p.0 / 600.0 * 6.0 * std::f32::consts::PI + ph * 1.3).sin();
            }
        }
        2 => {
            for p in pts.iter_mut() {
                let dx = p.0 - 300.0;
                let dy = p.1 - 300.0;
                let r = dx.hypot(dy) + 1e-6;
                let k = 2.8 * (1.0 - (r / 320.0).min(1.0));
                let (c, s) = (k.cos(), k.sin());
                p.0 = 300.0 + dx * c - dy * s;
                p.1 = 300.0 + dx * s + dy * c;
            }
        }
        _ => {}
    }
}

/// A branch figure: a bent trunk that forks twice, tapering, with a node
/// dot at each tip.
fn branch_rec(
    rng: &mut Pcg64,
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    a: f64,
    len: f32,
    depth: u8,
    spread: f32,
    paint: &Paint<'static>,
) {
    if depth == 0 || len < 5.0 {
        return;
    }
    let bend = rng.uniform(-0.35, 0.35);
    let a2 = a + bend;
    let x2 = x + len * a2.cos() as f32;
    let y2 = y + len * a2.sin() as f32;
    ln(pm, x, y, x2, y2, 1.3 + depth as f32, paint);
    if depth == 1 {
        fc(pm, x2, y2, 2.4, paint); // tip node
    }
    for k in 0..2u8 {
        let grow = 0.6 + rng.uniform(0.0, 0.4) as f32;
        let da = (if k == 0 { spread } else { -spread }) * grow;
        branch_rec(rng, pm, x2, y2, a2 + da as f64, len * 0.62, depth - 1, spread, paint);
    }
}

/// CHIMERA — the user's favourite: not one motif but an ORCHESTRATION.
/// A seed-drawn genome decides the field of anchors, the deformation,
/// and the frame; onto that ground the composition weaves three motif
/// families into one plate — a translucent stripe ground, the circle
/// motifs at every anchor (rank-duotone: the heaviest anchors carry the
/// accent), and branch figures growing from the heaviest anchors.  The
/// echo frame lays a muted ghost of the circles beneath; the vignette
/// frame lets the outer marks sink toward the paper.
pub fn chimera(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let g = chimera_genome(rng);
    let mut pts = chimera_field(rng, g.field, g.n);
    chimera_motion(g.motion, &mut pts, rng);
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let acc = canvas::solid(pal.accent);
    let muted = canvas::solid(pal.muted);

    // rank duotone: the heaviest ~12% of anchors carry the accent
    let mut ws: Vec<f32> = pts.iter().map(|p| p.2).collect();
    ws.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let hi = if ws.is_empty() {
        1.0
    } else {
        let idx = ((ws.len() as f64) * 0.88) as usize;
        ws[idx.min(ws.len() - 1)]
    };

    // LAYER 0 — the stripe ground (a quiet wash under everything)
    let stripe_paint = canvas::solid_a(pal.ink, g.stripe_alpha);
    match g.stripe_dir {
        0 => {
            let mut x = 26.0;
            while x < 574.0 {
                canvas::fill_rect(
                    &mut pm,
                    s2(x),
                    s2(24.0),
                    s2(g.stripe_w),
                    s2(552.0),
                    &stripe_paint,
                );
                x += g.stripe_pitch;
            }
        }
        1 => {
            let mut y = 24.0;
            while y < 574.0 {
                canvas::fill_rect(
                    &mut pm,
                    s2(26.0),
                    s2(y),
                    s2(548.0),
                    s2(g.stripe_w),
                    &stripe_paint,
                );
                y += g.stripe_pitch;
            }
        }
        _ => {
            // diagonal bands: long parallelograms along (1,-1)
            let (tx, ty) = (0.70710678f32, -0.70710678f32);
            let (nx, ny) = (0.70710678f32, 0.70710678f32);
            let mut o = -120.0f32;
            while o < 1000.0 {
                let ax = o * nx - 850.0 * tx;
                let ay = o * ny - 850.0 * ty;
                let bx = o * nx + 850.0 * tx;
                let by = o * ny + 850.0 * ty;
                fill_poly(
                    &mut pm,
                    &[
                        (ax, ay),
                        (bx, by),
                        (bx + g.stripe_w * nx, by + g.stripe_w * ny),
                        (ax + g.stripe_w * nx, ay + g.stripe_w * ny),
                    ],
                    &stripe_paint,
                );
                o += g.stripe_pitch;
            }
        }
    }

    // LAYER 1 — echo frame: a muted ghost of the circles, offset
    if g.frame == 1 {
        for &(x, y, w) in &pts {
            let r = 3.0 + 22.0 * w;
            sc(&mut pm, x + 9.0, y + 9.0, r, 2.0, &muted);
        }
    }

    // LAYER 2 — circle motifs at the anchors (rank duotone)
    for &(x, y, w) in &pts {
        let paint = if w >= hi { &acc } else { &ink };
        match g.ring_style {
            0 => {
                sc(&mut pm, x, y, 3.0 + 22.0 * w, 2.0, paint);
            }
            1 => {
                sc(&mut pm, x, y, 3.0 + 22.0 * w, 2.0, paint);
                fc(&mut pm, x, y, 1.7 + 3.0 * w, paint);
            }
            _ => {
                fc(&mut pm, x, y, 2.0 + 7.0 * w, paint);
            }
        }
    }

    // LAYER 3 — branch figures from the heaviest anchors
    let mut order: Vec<usize> = (0..pts.len()).collect();
    order.sort_by(|&a, &b| {
        pts[b]
            .2
            .partial_cmp(&pts[a].2)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let take = g.nbranch.min(order.len());
    for (rank, &bi) in order.iter().take(take).enumerate() {
        let (x, y, w) = pts[bi];
        let a0 = rng.uniform(0.0, TAU);
        let paint = if rank == 0 { &acc } else { &ink };
        let len = g.branch_len * (0.6 + 0.4 * w);
        branch_rec(rng, &mut pm, x, y, a0, len, 3, g.branch_spread, paint);
    }

    // LAYER 4 — vignette frame: the outer marks sink toward the paper
    if g.frame == 2 {
        let veil = canvas::solid_a(pal.paper, 0.055);
        for k in 0..16 {
            let rr = 296.0 - k as f32 * 8.0;
            if rr <= 60.0 {
                break;
            }
            sc(&mut pm, 300.0, 300.0, rr, 16.0, &veil);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// the manifest — eight species, in manifest order
// ---------------------------------------------------------------------------

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "quipu",
        label: "KHIPU KNOT-RECORD CORDS - ANDEAN 1500",
        families: &["oxblood", "sepia", "rye"],
        draw: quipu,
    },
    EngineDef {
        name: "dial",
        label: "ASTROLABE DIAL - PLANISPHERIC 1480",
        families: &["indigo", "abyss", "glacier"],
        draw: dial,
    },
    EngineDef {
        name: "star_chart",
        label: "CELESTIAL CHART - ECLIPTIC AND COMET 1660",
        families: &["night", "charcoal", "abyss"],
        draw: star_chart,
    },
    EngineDef {
        name: "aura",
        label: "AURA - MULTI-SEED GROWTH RINGS - LEVEL SETS",
        families: &["sakura", "moss", "ivory"],
        draw: aura,
    },
    EngineDef {
        name: "braille",
        label: "BRAILLE CODE BLOCKS - LOUIS BRAILLE 1824",
        families: &["bone", "noir", "salt"],
        draw: braille,
    },
    EngineDef {
        name: "morse",
        label: "TELEGRAPH BANDS - MORSE-VAIL 1844",
        families: &["sepia", "warmgray", "rye"],
        draw: morse,
    },
    EngineDef {
        name: "quilt",
        label: "AMISH BAR QUILT - LANCASTER 1880",
        families: &["carnelian", "oxblood", "destijl"],
        draw: quilt,
    },
    EngineDef {
        name: "chimera",
        label: "CHIMERA - CROSSBRED DESIGN GENOME - SIMS 1991",
        families: &["verdigris", "plum", "ultramarine"],
        draw: chimera,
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
        // count and names must match the school manifest EXACTLY
        assert_eq!(DEFS.len(), 8, "must contribute exactly 8 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
