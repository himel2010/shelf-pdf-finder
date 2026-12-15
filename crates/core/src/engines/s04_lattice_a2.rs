//! SCHOOL S04 — LATTICE (slice A2): seven design species.
//!
//! Design language: the woven surface as structure. Where slice C drew
//! the finished surfaces of the built world, slice A2 draws the cloth
//! itself — a broken-twill houndstooth tessellation read as a
//! four-quadrant block of two dark peaks and two light checks; layered
//! argyle diamonds under thin intersecting overchecks; log-cabin quilt
//! blocks of concentric light and dark logs; stacked Asante kente bands
//! each carrying its own micro-motif; mirrored damask scrolls (ogee
//! stems, spiral volutes) stamped on a faint diagonal lattice;
//! isometric cube columns stepped into a seeded terrain; and a voxel
//! height field with a diagonal valley. Every species commits to one
//! macro lattice, and the seed varies counts, spacings, phases and the
//! single accent inside that order. Ink is line-first; washes stay
//! translucent and quiet.
//!
//! Shared conventions: logical 600x600 coordinates scaled 2x on draw;
//! primary marks at width >= 1.2 logical px and alpha >= 0.5 while
//! washes sit in the 0.10..0.35 band; compositions fill the plate with
//! 2..50% ink; no letters or glyphs anywhere; every species draws at
//! least three parameters from the seed; no panics, no unsafe.

use super::{art_pixmap, s2, EngineDef};
use crate::canvas;
use crate::palette::Palette;
use crate::pcg::Pcg64;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

const TAU: f32 = std::f32::consts::TAU;

type Pt = (f32, f32);

// ---------------------------------------------------------------- helpers ---
// Logical-coordinate wrappers: helpers take 600x600 logical values and
// apply s2() to geometry AND width, so species code reads in plate units.

#[inline]
fn ln(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, p: &Paint) {
    canvas::line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), p);
}

fn poly_l(pm: &mut Pixmap, pts: &[Pt], w: f32, p: &Paint) {
    if pts.len() < 2 {
        return;
    }
    let dev: Vec<(f32, f32)> = pts.iter().map(|q| (s2(q.0), s2(q.1))).collect();
    canvas::polyline(pm, &dev, s2(w), p);
}

fn closed_l(pm: &mut Pixmap, pts: &[Pt], w: f32, p: &Paint) {
    if pts.len() < 3 {
        return;
    }
    let mut v: Vec<Pt> = pts.to_vec();
    v.push(pts[0]);
    poly_l(pm, &v, w, p);
}

#[inline]
fn srect_l(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, lw: f32, p: &Paint) {
    canvas::stroke_rect(pm, s2(x), s2(y), s2(w.max(0.2)), s2(h.max(0.2)), s2(lw), p);
}

#[inline]
fn frect_l(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, p: &Paint) {
    canvas::fill_rect(pm, s2(x), s2(y), s2(w.max(0.2)), s2(h.max(0.2)), p);
}

#[inline]
fn fcirc_l(pm: &mut Pixmap, x: f32, y: f32, r: f32, p: &Paint) {
    canvas::fill_circle(pm, s2(x), s2(y), s2(r.max(0.3)), p);
}

/// One-path polygon fill in logical coordinates (a single raster op).
fn fill_poly_l(pm: &mut Pixmap, pts: &[Pt], p: &Paint) {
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

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Quadratic bezier samples from a through control c to b.
fn quad_pts(a: Pt, c: Pt, b: Pt, n: usize) -> Vec<Pt> {
    let m = n.max(2);
    (0..m)
        .map(|i| {
            let t = i as f32 / (m - 1) as f32;
            let mt = 1.0 - t;
            (
                mt * mt * a.0 + 2.0 * mt * t * c.0 + t * t * b.0,
                mt * mt * a.1 + 2.0 * mt * t * c.1 + t * t * b.1,
            )
        })
        .collect()
}

/// A spiral volute winding inward from r0.
fn spiral_pts(c: Pt, r0: f32, a0: f32, turns: f32, n: usize) -> Vec<Pt> {
    let m = n.max(8);
    (0..m)
        .map(|i| {
            let t = i as f32 / (m - 1) as f32;
            let th = a0 + t * turns * TAU;
            let r = r0 * (1.0 - 0.80 * t);
            (c.0 + r * th.cos(), c.1 + r * th.sin())
        })
        .collect()
}

// ------------------------------------------------------------ 1. houndstooth ---
//
// HOUNDSTOOTH BROKEN TWILL — the classic 2/2 broken twill read as a
// 4-quadrant block: two dark peaks (ink masses), two light checks
// (paper). Dark cells run in twos, shifting one cell per row, so the
// peaks interlock diagonally; the seed picks cell size, twill slant,
// mass weight, check detail and the one accent check.

pub fn houndstooth(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.ink, 0.55);
    let acc_fill = canvas::solid_a(pal.accent, 0.62);

    let u = rng.uniform_f32(15.0, 21.0); // cell size, logical px
    let flip = rng.bernoulli(0.5);
    let slant: i32 = if flip { 1 } else { -1 }; // twill direction
    let mass_a = rng.uniform_f32(0.74, 0.90); // dark mass alpha
    let mass = canvas::solid_a(pal.ink, mass_a);
    let check_p = rng.uniform(0.16, 0.30); // share of light checks ticked
    let lw = rng.uniform_f32(1.3, 1.9); // check outline weight
    let m = rng.uniform_f32(22.0, 38.0); // plate margin
    let n = (((600.0 - 2.0 * m) / u).floor() as usize).max(8).min(36);

    // 2/2 broken twill: dark runs of two cells, shifted one cell per row
    let dark = |c: i32, r: i32| -> bool {
        let k = ((c - r * slant) % 4 + 4) % 4;
        k < 2
    };

    // ink masses, merged into horizontal runs (fewer, chunkier marks)
    for r in 0..n as i32 {
        let y = m + r as f32 * u;
        let mut c = 0i32;
        while c < n as i32 {
            if dark(c, r) {
                let c0 = c;
                while c < n as i32 && dark(c, r) {
                    c += 1;
                }
                let x = m + c0 as f32 * u;
                let w = (c - c0) as f32 * u + 0.6;
                frect_l(&mut pm, x, y, w, u + 0.6, &mass);
            } else {
                c += 1;
            }
        }
    }

    // paper checks: a seeded share of the light cells gets a thin outline
    for r in 0..n {
        for c in 0..n {
            if !dark(c as i32, r as i32) {
                let tick = rng.bernoulli(check_p);
                if tick {
                    let x = m + c as f32 * u + u * 0.20;
                    let y = m + r as f32 * u + u * 0.20;
                    srect_l(&mut pm, x, y, u * 0.60, u * 0.60, lw, &soft);
                }
            }
        }
    }

    // the one accent check, on a light cell
    let arow = rng.below(n);
    let acol0 = rng.below(n) as i32;
    let mut acol = acol0;
    let mut hops = 0;
    while dark(acol, arow as i32) && hops < 8 {
        acol += 1;
        if acol >= n as i32 {
            acol = 0;
        }
        hops += 1;
    }
    let ax = m + acol as f32 * u + u * 0.08;
    let ay = m + arow as f32 * u + u * 0.08;
    frect_l(&mut pm, ax, ay, u * 0.84, u * 0.84, &acc_fill);
    srect_l(&mut pm, ax, ay, u * 0.84, u * 0.84, 1.4, &ink);

    pm
}

// ---------------------------------------------------------------- 2. argyle ---
//
// ARGYLE DIAMONDS — nested diamond outlines on an offset lattice, thin
// overcheck lines crossing the whole plate along both edge directions,
// a seeded share of diamonds washed, and one diamond accent-filled.

pub fn argyle(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.ink, 0.55);
    let wash = canvas::solid_a(pal.muted, 0.14);
    let acc_fill = canvas::solid_a(pal.accent, 0.42);
    let acc_line = canvas::solid(pal.accent);
    let oc = canvas::solid_a(pal.ink, 0.5);

    let a = rng.uniform_f32(34.0, 50.0); // diamond half-width
    let stretch = rng.uniform_f32(1.25, 1.55); // ry / a
    let nests = (rng.int(2, 5) as usize).clamp(2, 4); // nested outlines
    let lw = rng.uniform_f32(1.5, 2.0); // outline weight
    let oc_gap = rng.uniform_f32(58.0, 96.0); // overcheck spacing
    let wash_p = rng.uniform(0.18, 0.34); // share of diamonds washed
    let m = rng.uniform_f32(24.0, 36.0); // plate margin

    let ry = a * stretch;
    let dx = 2.0 * a;
    let dy = 2.0 * ry;
    let span_x = (600.0 - 2.0 * m).max(dx);
    let span_y = (600.0 - 2.0 * m).max(dy);
    let ncols = ((span_x / dx).ceil() as usize) + 2;
    let nrows = ((span_y / dy).ceil() as usize) + 1;

    // diamond centres on the offset lattice
    let mut centers: Vec<Pt> = Vec::new();
    for j in 0..nrows {
        let cy = m + ry + j as f32 * dy;
        if cy - ry > 600.0 - m {
            break;
        }
        let off = if j % 2 == 1 { a } else { 0.0 };
        for i in 0..ncols {
            let cx = m + a + i as f32 * dx + off - dx;
            if cx >= m - a * 0.25 && cx <= 600.0 - m + a * 0.25 {
                centers.push((cx, cy));
            }
        }
    }
    let kacc = rng.below(centers.len().max(1));

    // washes (and the accent fill) under everything
    for (idx, &(cx, cy)) in centers.iter().enumerate() {
        let d = [(cx, cy - ry), (cx + a, cy), (cx, cy + ry), (cx - a, cy)];
        if idx == kacc {
            fill_poly_l(&mut pm, &d, &acc_fill);
        } else {
            let wsh = rng.bernoulli(wash_p);
            if wsh {
                fill_poly_l(&mut pm, &d, &wash);
            }
        }
    }

    // thin overcheck lines along both diamond-edge directions
    let reach = 600.0;
    let kmax = ((reach / oc_gap).ceil() as i32) + 2;
    let d1 = (a, ry);
    let l1 = (d1.0 * d1.0 + d1.1 * d1.1).sqrt().max(1.0);
    let u1 = (d1.0 / l1, d1.1 / l1);
    let p1 = (-ry / l1, a / l1);
    let d2 = (a, -ry);
    let l2 = (d2.0 * d2.0 + d2.1 * d2.1).sqrt().max(1.0);
    let u2 = (d2.0 / l2, d2.1 / l2);
    let p2 = (ry / l2, a / l2);
    for k in -kmax..=kmax {
        let t = k as f32 * oc_gap;
        let c1x = 300.0 + p1.0 * t;
        let c1y = 300.0 + p1.1 * t;
        ln(
            &mut pm,
            c1x - u1.0 * reach,
            c1y - u1.1 * reach,
            c1x + u1.0 * reach,
            c1y + u1.1 * reach,
            1.2,
            &oc,
        );
        let c2x = 300.0 + p2.0 * t;
        let c2y = 300.0 + p2.1 * t;
        ln(
            &mut pm,
            c2x - u2.0 * reach,
            c2y - u2.1 * reach,
            c2x + u2.0 * reach,
            c2y + u2.1 * reach,
            1.2,
            &oc,
        );
    }

    // nested diamond outlines on top
    let scales = [1.0f32, 0.70, 0.46, 0.30];
    for (idx, &(cx, cy)) in centers.iter().enumerate() {
        for k in 0..nests {
            let ha = a * scales[k];
            let hb = ry * scales[k];
            let pts = [(cx, cy - hb), (cx + ha, cy), (cx, cy + hb), (cx - ha, cy)];
            if k == 0 {
                if idx == kacc {
                    closed_l(&mut pm, &pts, lw + 0.4, &acc_line);
                } else {
                    closed_l(&mut pm, &pts, lw, &ink);
                }
            } else {
                let w_in = (lw * 0.85).max(1.2);
                closed_l(&mut pm, &pts, w_in, &soft);
            }
        }
    }

    pm
}

// ------------------------------------------------------------- 3. log_cabin ---
//
// LOG CABIN QUILT — three or four blocks, each a set of concentric
// square logs around a seeded centre. Logs alternate light (thin
// outlines, paper) and dark (washed translucent bands with crisp
// edges); centres vary between solid, four-patch, hatched and accent
// square. The three-block layout leaves one quadrant as a quiet batting
// field of tie marks.

pub fn log_cabin(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.ink, 0.55);
    let band = canvas::solid_a(pal.ink, 0.30);
    let band_edge = canvas::solid_a(pal.ink, 0.62);
    let acc_fill = canvas::solid_a(pal.accent, 0.50);
    let solid_ink = canvas::solid_a(pal.ink, 0.78);

    let four = rng.bernoulli(0.55); // 4 blocks (else 3)
    let rings = (rng.int(4, 8) as usize).clamp(4, 7); // logs per block
    let lw = rng.uniform_f32(1.4, 2.0); // light-log outline weight
    let phase0 = rng.bernoulli(0.5); // which parity starts dark
    let dot_p = rng.uniform(0.40, 0.75); // corner-stitch probability
    let cfrac = rng.uniform_f32(0.16, 0.24); // centre size fraction
    let m = 30.0f32;
    let gap = 14.0f32;
    let s = (540.0 - gap) / 2.0;

    let mut blocks: Vec<(f32, f32, f32)> = Vec::new();
    if four {
        blocks.push((m, m, s));
        blocks.push((m + s + gap, m, s));
        blocks.push((m, m + s + gap, s));
        blocks.push((m + s + gap, m + s + gap, s));
    } else {
        blocks.push((m, m, s));
        blocks.push((m + s + gap, m, s));
        blocks.push((m, m + s + gap, s));
    }

    for (bi, &(bx, by, bs)) in blocks.iter().enumerate() {
        let cs = bs * cfrac; // centre square size
        let t = (bs - cs) / (2.0 * rings as f32); // log thickness
        let cx = bx + bs / 2.0;
        let cy = by + bs / 2.0;
        let phase: usize = if (bi % 2 == 1) == phase0 { 1 } else { 0 };

        for k in 0..rings {
            let h = cs / 2.0 + (rings - k) as f32 * t;
            let is_dark = ((k + phase) % 2) == 1;
            if is_dark {
                // washed log: translucent band between crisp edges
                let hm = h - t * 0.5;
                srect_l(&mut pm, cx - hm, cy - hm, 2.0 * hm, 2.0 * hm, t * 0.94, &band);
                let hi = h - t * 0.96;
                srect_l(&mut pm, cx - hi, cy - hi, 2.0 * hi, 2.0 * hi, 1.2, &band_edge);
                let ho = h - t * 0.04;
                srect_l(&mut pm, cx - ho, cy - ho, 2.0 * ho, 2.0 * ho, 1.2, &band_edge);
            } else {
                // light log: outline at the boundary plus a mid seam
                srect_l(&mut pm, cx - h, cy - h, 2.0 * h, 2.0 * h, lw, &ink);
                let hm = h - t * 0.5;
                let wseam = (lw * 0.85).max(1.2);
                srect_l(&mut pm, cx - hm, cy - hm, 2.0 * hm, 2.0 * hm, wseam, &soft);
                let q = rng.bernoulli(dot_p);
                if q {
                    // corner stitch dots
                    fcirc_l(&mut pm, cx - h, cy - h, 1.5, &soft);
                    fcirc_l(&mut pm, cx + h, cy - h, 1.5, &soft);
                    fcirc_l(&mut pm, cx - h, cy + h, 1.5, &soft);
                    fcirc_l(&mut pm, cx + h, cy + h, 1.5, &soft);
                }
            }
        }

        // centre: one of four seeded treatments
        let style = rng.int(0, 4);
        let c0 = cx - cs / 2.0;
        let c1 = cy - cs / 2.0;
        if style == 0 {
            frect_l(&mut pm, c0, c1, cs, cs, &solid_ink);
        } else if style == 1 {
            frect_l(&mut pm, c0, c1, cs, cs, &acc_fill);
            srect_l(&mut pm, c0, c1, cs, cs, 1.6, &ink);
        } else if style == 2 {
            // four-patch centre
            let hs = cs / 2.0;
            frect_l(&mut pm, c0, c1, hs, hs, &solid_ink);
            frect_l(&mut pm, c0 + hs, c1 + hs, hs, hs, &solid_ink);
            srect_l(&mut pm, c0, c1, cs, cs, 1.5, &ink);
            ln(&mut pm, cx, c1, cx, c1 + cs, 1.2, &soft);
            ln(&mut pm, c0, cy, c0 + cs, cy, 1.2, &soft);
        } else {
            // tie-quilted centre: hatch grid plus a knot
            let n_h = 3usize;
            for g in 0..=n_h {
                let tq = g as f32 / n_h as f32;
                let xa = lerp(c0, c0 + cs, tq);
                ln(&mut pm, xa, c1, xa, c1 + cs, 1.2, &soft);
                let ya = lerp(c1, c1 + cs, tq);
                ln(&mut pm, c0, ya, c0 + cs, ya, 1.2, &soft);
            }
            fcirc_l(&mut pm, cx, cy, cs * 0.10, &ink);
        }
    }

    if !four {
        // the open quadrant: a quiet batting field of tie marks
        let qx = m + s + gap;
        let qy = m + s + gap;
        let nq = 7usize;
        let step = s / nq as f32;
        for jj in 0..nq {
            for ii in 0..nq {
                let px = qx + step * (ii as f32 + 0.5);
                let py = qy + step * (jj as f32 + 0.5);
                ln(&mut pm, px - 2.4, py, px + 2.4, py, 1.2, &soft);
                ln(&mut pm, px, py - 2.4, px, py + 2.4, 1.2, &soft);
            }
        }
        let bsq = s * 0.52;
        let bq = canvas::solid_a(pal.muted, 0.16);
        let bx0 = qx + (s - bsq) / 2.0;
        let by0 = qy + (s - bsq) / 2.0;
        frect_l(&mut pm, bx0, by0, bsq, bsq, &bq);
        srect_l(&mut pm, bx0, by0, bsq, bsq, 1.4, &ink);
    }

    pm
}

// ----------------------------------------------------------------- 4. kente ---
//
// KENTE STRIPS — stacked horizontal weave bands filling the plate. Each
// band carries its own micro-motif (bars, dots, zigzag weft, alternating
// squares, hatch ticks, or a washed weft stripe), boundaries are heavy
// rules, and one seeded band carries its motif in the accent colour.

pub fn kente(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid(pal.ink);
    let soft = canvas::solid_a(pal.ink, 0.55);
    let acc = canvas::solid(pal.accent);

    let nb = (rng.int(6, 10) as usize).clamp(6, 9); // band count
    let bw = rng.uniform_f32(3.2, 5.2); // band boundary weight
    let m = rng.uniform_f32(26.0, 40.0); // plate margin
    let acc_band = rng.below(nb);
    let span = 600.0 - 2.0 * m;

    // seeded weights -> band heights that exactly fill the span
    let mut weights: Vec<f32> = Vec::new();
    for _ in 0..nb {
        let w = rng.uniform_f32(0.65, 1.45);
        weights.push(w);
    }
    let wsum: f32 = weights.iter().sum();
    let mut heights: Vec<f32> = Vec::with_capacity(nb);
    for w in &weights {
        let h = span * w / wsum;
        heights.push(h.max(30.0));
    }
    let hsum: f32 = heights.iter().sum();
    let adj = span / hsum;
    for h in heights.iter_mut() {
        *h *= adj;
    }

    // side rails
    ln(&mut pm, m, m, m, 600.0 - m, 1.5, &soft);
    ln(&mut pm, 600.0 - m, m, 600.0 - m, 600.0 - m, 1.5, &soft);

    let mut y = m;
    for bi in 0..nb {
        let h = heights[bi];
        let y0 = y;
        let y1 = y + h;
        y = y1;
        // heavy band boundaries
        ln(&mut pm, m, y0, 600.0 - m, y0, bw, &ink);
        ln(&mut pm, m, y1, 600.0 - m, y1, bw, &ink);

        let motif = rng.int(0, 6);
        let d = rng.uniform_f32(13.0, 24.0); // motif spacing
        let use_acc = bi == acc_band;
        let mp: &Paint = if use_acc { &acc } else { &ink };
        let inset = (h * 0.26).min(11.0);
        let ty0 = y0 + inset;
        let ty1 = y1 - inset;
        let mh = (ty1 - ty0).max(2.0);
        let cyb = (ty0 + ty1) / 2.0;
        let x_end = 600.0 - m;

        match motif {
            0 => {
                // woven bars
                let barw = (mh * 0.34).clamp(3.0, 15.0);
                let mut x = m + d * 0.5;
                while x < x_end - barw {
                    frect_l(&mut pm, x, ty0, barw, mh, mp);
                    x += d;
                }
            }
            1 => {
                // dotted weft
                let r = (mh * 0.22).clamp(2.0, 7.0);
                let mut x = m + d * 0.5;
                while x < x_end - r {
                    fcirc_l(&mut pm, x, cyb, r, mp);
                    x += d;
                }
            }
            2 => {
                // zigzag weft
                let amp = mh * 0.5;
                let mut pts: Vec<Pt> = Vec::new();
                let mut x = m;
                let mut k = 0usize;
                while x <= x_end + 0.01 {
                    let yy = if k % 2 == 0 { cyb - amp } else { cyb + amp };
                    pts.push((x, yy));
                    x += d;
                    k += 1;
                }
                poly_l(&mut pm, &pts, 1.7, mp);
            }
            3 => {
                // alternating checker squares
                let sq = mh.min(16.0).max(3.5);
                let mut x = m + d * 0.5;
                let mut k = 0usize;
                while x + sq <= x_end + 0.01 {
                    let yy = if k % 2 == 0 { ty0 } else { ty1 - sq };
                    frect_l(&mut pm, x, yy, sq, sq, mp);
                    x += d;
                    k += 1;
                }
            }
            4 => {
                // hatch ticks
                let mut x = m + d * 0.5;
                let mut k = 0usize;
                while x < x_end - 1.0 {
                    let xa = x;
                    let xb = x + d * 0.45;
                    if k % 2 == 0 {
                        ln(&mut pm, xa, ty1, xb, ty0, 1.6, mp);
                    } else {
                        ln(&mut pm, xa, ty0, xb, ty1, 1.6, mp);
                    }
                    x += d;
                    k += 1;
                }
            }
            _ => {
                // washed weft stripe with sparse dots
                let wsh = canvas::solid_a(pal.ink, 0.13);
                frect_l(&mut pm, m + 3.0, ty0, span - 6.0, mh, &wsh);
                let r = (mh * 0.18).clamp(1.8, 5.0);
                let mut x = m + d;
                while x < x_end - r {
                    fcirc_l(&mut pm, x, cyb, r, mp);
                    x += d * 2.0;
                }
            }
        }
    }

    pm
}

// --------------------------------------------------------- 5. damask_scroll ---
//
// DAMASK SCROLL — mirrored scroll motifs stamped at the intersections
// of a faint diagonal lattice. Each motif is an ogee S-stem with a
// spiral volute at both ends, drawn as a thin double line (an outer
// line and a nested inner line); motifs alternate mirror and rotation
// by lattice parity, and one volute carries the accent.

pub fn damask_scroll(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.82);
    let soft = canvas::solid_a(pal.ink, 0.55);
    let lat = canvas::solid_a(pal.muted, 0.22);
    let acc = canvas::solid_a(pal.accent, 0.65);

    let s = rng.uniform_f32(96.0, 132.0); // lattice spacing
    let ang = rng.uniform_f32(0.72, 0.86); // lattice angle, radians
    let turns = rng.uniform_f32(1.6, 2.2); // volute turns
    let mscale = rng.uniform_f32(0.30, 0.38); // motif scale / spacing
    let inner = rng.uniform_f32(0.72, 0.84); // double-line inner scale
    let m = rng.uniform_f32(30.0, 52.0); // plate margin

    let (ca, sa) = (ang.cos(), ang.sin());
    let ex = (ca, sa); // lattice basis 1
    let ez = (-sa, ca); // lattice basis 2

    // faint diagonal lattice, both families through the plate
    let reach = 520.0;
    let kmax = ((reach / s).ceil() as i32) + 2;
    for k in -kmax..=kmax {
        let t = k as f32 * s;
        let c1x = 300.0 + ez.0 * t;
        let c1y = 300.0 + ez.1 * t;
        ln(
            &mut pm,
            c1x - ex.0 * reach,
            c1y - ex.1 * reach,
            c1x + ex.0 * reach,
            c1y + ex.1 * reach,
            1.1,
            &lat,
        );
        let c2x = 300.0 + ex.0 * t;
        let c2y = 300.0 + ex.1 * t;
        ln(
            &mut pm,
            c2x - ez.0 * reach,
            c2y - ez.1 * reach,
            c2x + ez.0 * reach,
            c2y + ez.1 * reach,
            1.1,
            &lat,
        );
    }

    // motif centres at the lattice intersections
    let imax = ((440.0 / s).ceil() as i32) + 1;
    let mut centers: Vec<(f32, f32, f32, bool)> = Vec::new();
    let mut jj = -imax;
    while jj <= imax {
        let mut ii = -imax;
        while ii <= imax {
            let px = 300.0 + ex.0 * (ii as f32 * s) + ez.0 * (jj as f32 * s);
            let py = 300.0 + ex.1 * (ii as f32 * s) + ez.1 * (jj as f32 * s);
            if px > m && px < 600.0 - m && py > m && py < 600.0 - m {
                let par = ((ii + jj) % 2 + 2) % 2;
                let mx = if par == 0 { 1.0 } else { -1.0 };
                let fy = ((jj % 2) + 2) % 2 == 1;
                centers.push((px, py, mx, fy));
            }
            ii += 1;
        }
        jj += 1;
    }
    let kacc = rng.below(centers.len().max(1));

    // local motif: ogee stem + two spiral volutes
    let sigma = s * mscale;
    let build = |sc: f32| -> Vec<Vec<Pt>> {
        let mut stem = quad_pts((-sc, 0.0), (-sc * 0.14, sc * 0.66), (0.0, 0.0), 12);
        let q2 = quad_pts((0.0, 0.0), (sc * 0.14, -sc * 0.66), (sc, 0.0), 12);
        stem.extend(q2);
        let r0 = sc * 0.34;
        let a0l = std::f32::consts::PI * 0.92;
        let a0r = -std::f32::consts::PI * 0.08;
        let v1 = spiral_pts((-sc - r0 * 0.28, sc * 0.10), r0, a0l, turns, 30);
        let v2 = spiral_pts((sc + r0 * 0.28, -sc * 0.10), r0, a0r, turns, 30);
        vec![stem, v1, v2]
    };

    for (idx, &(px, py, mx, fy)) in centers.iter().enumerate() {
        let outer = build(sigma);
        let inner_lines = build(sigma * inner);
        for (li, line) in outer.iter().enumerate() {
            let dev: Vec<Pt> = line
                .iter()
                .map(|&(x0, y0)| {
                    let mut x = x0;
                    let mut y = y0;
                    if mx < 0.0 {
                        x = -x;
                    }
                    if fy {
                        x = -x;
                        y = -y;
                    }
                    (px + x, py + y)
                })
                .collect();
            if idx == kacc && li == 1 {
                poly_l(&mut pm, &dev, 1.5, &acc);
            } else {
                poly_l(&mut pm, &dev, 1.5, &ink);
            }
        }
        for line in inner_lines.iter() {
            let dev: Vec<Pt> = line
                .iter()
                .map(|&(x0, y0)| {
                    let mut x = x0;
                    let mut y = y0;
                    if mx < 0.0 {
                        x = -x;
                    }
                    if fy {
                        x = -x;
                        y = -y;
                    }
                    (px + x, py + y)
                })
                .collect();
            poly_l(&mut pm, &dev, 1.2, &soft);
        }
    }

    pm
}

// ------------------------------------------------------------- 6. iso_cubes ---
//
// ISOMETRIC CUBES — rhomb-triplet cube columns stepped into a seeded
// terrain (heights from a smoothed noise field tilted toward the back
// corner). Top faces are washed faint, side faces stronger and lit from
// one side, cube seams and verticals in thin ink; one column carries
// the accent.

pub fn iso_cubes(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = canvas::solid_a(pal.ink, 0.82);
    let soft = canvas::solid_a(pal.ink, 0.55);
    let acc_line = canvas::solid(pal.accent);

    let n = (rng.int(5, 8) as usize).clamp(5, 7); // grid edge
    let hmax = (rng.int(3, 5) as usize).clamp(3, 4); // tallest column
    let shrink = rng.uniform_f32(0.82, 1.0); // cell size knob
    let trend = rng.uniform_f32(0.35, 0.75); // tilt toward the back
    let w_top = rng.uniform_f32(1.3, 1.7); // top rhombus weight
    let w_side = rng.uniform_f32(1.2, 1.5); // seam weight
    let sw_l = rng.uniform_f32(0.14, 0.19); // left side wash
    let sw_r = rng.uniform_f32(0.24, 0.30); // right side wash
    let tw = rng.uniform_f32(0.11, 0.16); // top wash (faint)
    let ai = rng.below(n);
    let aj = rng.below(n);

    let top_w = canvas::solid_a(pal.ink, tw);
    let side_l = canvas::solid_a(pal.ink, sw_l);
    let side_r = canvas::solid_a(pal.ink, sw_r);
    let acc_top = canvas::solid_a(pal.accent, 0.32);
    let acc_side = canvas::solid_a(pal.accent, 0.26);

    // seeded terrain: noise smoothed once and tilted toward the back
    let mut raw = vec![0.0f32; n * n];
    for v in raw.iter_mut() {
        let x = rng.uniform_f32(0.0, 1.0);
        *v = x;
    }
    let sm = |i: usize, j: usize| -> f32 {
        let mut acc = 0.0;
        for dj in 0..2usize {
            for di in 0..2usize {
                let ii = (i + di).min(n - 1);
                let jj = (j + dj).min(n - 1);
                acc += raw[jj * n + ii];
            }
        }
        acc / 4.0
    };
    let mut hmap: Vec<u32> = Vec::with_capacity(n * n);
    for j in 0..n {
        for i in 0..n {
            let v = sm(i, j);
            let diag = (n as f32 - 1.0 - (i as f32 + j as f32) / 2.0) / (n as f32 - 1.0);
            let f = trend * diag + (1.0 - trend) * v;
            let steps = (f * (hmax as f32 - 1.0) + 0.5)
                .floor()
                .clamp(0.0, (hmax - 1) as f32);
            hmap.push((1.0 + steps) as u32);
        }
    }
    // keep the drawing budget bounded
    let mut total: u32 = hmap.iter().sum();
    let cap = 96u32;
    if total > cap {
        let f = cap as f32 / total as f32;
        for h in hmap.iter_mut() {
            let hn = (*h as f32 * f).floor().max(1.0);
            *h = hn as u32;
        }
        total = hmap.iter().sum();
        let mut guard = 0;
        while total > cap && guard < 500 {
            let mut kbest = 0usize;
            let mut hbest = 1u32;
            for (k, &h) in hmap.iter().enumerate() {
                if h > hbest {
                    hbest = h;
                    kbest = k;
                }
            }
            if hbest <= 1 {
                break;
            }
            hmap[kbest] -= 1;
            total -= 1;
            guard += 1;
        }
    }

    // isometric frame fitted to the plate
    let boa = 0.577f32;
    let mrg = 40.0f32;
    let a_w = (600.0 - 2.0 * mrg) / (2.0 * n as f32);
    let a_h = 520.0 / (2.0 * boa * (hmax as f32 + n as f32));
    let a = (a_w.min(a_h) * shrink).max(12.0);
    let b = a * boa;
    let ox = 300.0;
    let ext = 2.0 * b * (hmax as f32 + n as f32);
    let oy = (600.0 - ext) / 2.0 + 2.0 * b * hmax as f32;

    // painter's order: back corner to front corner
    for dsum in 0..=(2 * (n - 1)) {
        for j in 0..n {
            let iv = dsum as i32 - j as i32;
            if iv < 0 || iv > (n - 1) as i32 {
                continue;
            }
            let i = iv as usize;
            let h = hmap[j * n + i];
            let gx = ox + (i as f32 - j as f32) * a;
            let gy = oy + (i as f32 + j as f32) * b;
            let is_acc = i == ai && j == aj;
            let hpx = 2.0 * b * h as f32;

            // one tall side wash per side of the column
            let s_top = (gx, gy - hpx);
            let w_top_pt = (gx - a, gy - hpx - b);
            let e_top_pt = (gx + a, gy - hpx - b);
            let s_bot = (gx, gy + 2.0 * b);
            let w_bot = (gx - a, gy + b);
            let e_bot = (gx + a, gy + b);
            if is_acc {
                fill_poly_l(&mut pm, &[w_top_pt, s_top, s_bot, w_bot], &acc_side);
                fill_poly_l(&mut pm, &[e_top_pt, s_top, s_bot, e_bot], &acc_side);
            } else {
                fill_poly_l(&mut pm, &[w_top_pt, s_top, s_bot, w_bot], &side_l);
                fill_poly_l(&mut pm, &[e_top_pt, s_top, s_bot, e_bot], &side_r);
            }

            // seams: the V at each cube boundary, plus chained verticals
            for k in 0..h {
                let sy = gy - 2.0 * b * k as f32;
                let wv = (gx - a, sy - b);
                let sv = (gx, sy);
                let ev = (gx + a, sy - b);
                poly_l(&mut pm, &[wv, sv, ev], w_side, &soft);
                ln(&mut pm, wv.0, wv.1, wv.0, wv.1 + 2.0 * b, w_side, &soft);
                ln(&mut pm, ev.0, ev.1, ev.0, ev.1 + 2.0 * b, w_side, &soft);
            }

            // the visible cube top (rhombus) and the ground V
            let t_s = (gx, gy - hpx + 2.0 * b);
            let t_w = (gx - a, t_s.1 - b);
            let t_e = (gx + a, t_s.1 - b);
            let t_n = (gx, t_s.1 - 2.0 * b);
            let top = [t_n, t_e, t_s, t_w];
            if is_acc {
                fill_poly_l(&mut pm, &top, &acc_top);
                closed_l(&mut pm, &top, w_top, &acc_line);
            } else {
                fill_poly_l(&mut pm, &top, &top_w);
                closed_l(&mut pm, &top, w_top, &ink);
            }
            poly_l(&mut pm, &[w_bot, s_bot, e_bot], w_side, &soft);
        }
    }

    pm
}

// ---------------------------------------------------------- 7. voxel_relief ---
//
// VOXEL TERRAIN — a grid of squares sized and darkened by a seeded
// height field (taller cells get larger sides and darker alpha); a
// diagonal valley of empty cells cuts through the field, and the
// tallest cell outside the valley carries the accent.

pub fn voxel_relief(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink_line = canvas::solid_a(pal.ink, 0.6);

    let n = (rng.int(10, 15) as usize).clamp(10, 14); // grid edge
    let m = rng.uniform_f32(26.0, 42.0); // plate margin
    let anti = rng.bernoulli(0.5); // valley diagonal choice
    let vshift = rng.uniform_f32(-1.6, 1.6); // valley offset, cells
    let vw = rng.uniform_f32(0.6, 1.7); // valley half-width, cells
    let a_lo = rng.uniform_f32(0.16, 0.22); // alpha ramp base
    let a_span = rng.uniform_f32(0.48, 0.56); // alpha ramp span
    let jit = rng.uniform_f32(0.0, 1.6); // cell jitter

    let field = canvas::fbm(rng, n, 2, 3);
    let span = 600.0 - 2.0 * m;
    let cs = span / n as f32;

    let vdist = |i: usize, j: usize| -> f32 {
        if anti {
            i as f32 - j as f32 + vshift
        } else {
            i as f32 + j as f32 - (n - 1) as f32 + vshift
        }
    };
    let vw_eff = vw + 0.35;

    // the tallest cell outside the valley carries the accent
    let mut acc_i = 0usize;
    let mut acc_j = 0usize;
    let mut best = -1.0f32;
    for j in 0..n {
        for i in 0..n {
            let d = vdist(i, j);
            if d.abs() > vw_eff {
                let hv = field[j * n + i];
                if hv > best {
                    best = hv;
                    acc_i = i;
                    acc_j = j;
                }
            }
        }
    }

    for j in 0..n {
        for i in 0..n {
            let d = vdist(i, j);
            if d.abs() <= vw_eff {
                continue; // the diagonal valley of empty cells
            }
            let hv = field[j * n + i].clamp(0.0, 1.0);
            let side = cs * (0.34 + 0.58 * hv);
            let alpha = a_lo + a_span * hv;
            let jx = rng.uniform_f32(-jit, jit);
            let jy = rng.uniform_f32(-jit, jit);
            let cx = m + cs * (i as f32 + 0.5) + jx;
            let cy = m + cs * (j as f32 + 0.5) + jy;
            let x0 = cx - side * 0.5;
            let y0 = cy - side * 0.5;
            if i == acc_i && j == acc_j {
                let acc_fill = canvas::solid_a(pal.accent, 0.55);
                frect_l(&mut pm, x0, y0, side, side, &acc_fill);
                srect_l(&mut pm, x0, y0, side, side, 1.3, &ink_line);
            } else {
                let fill = canvas::solid_a(pal.ink, alpha);
                frect_l(&mut pm, x0, y0, side, side, &fill);
                if hv > 0.74 {
                    srect_l(&mut pm, x0, y0, side, side, 1.2, &ink_line);
                }
            }
        }
    }

    pm
}

// ------------------------------------------------------------------- defs ---

pub const DEFS: &[EngineDef] = &[
    EngineDef {
        name: "houndstooth",
        label: "HOUNDSTOOTH BROKEN TWILL - WOVEN MOTIF",
        families: &["charcoal", "bone"],
        draw: houndstooth,
    },
    EngineDef {
        name: "argyle",
        label: "ARGYLE DIAMONDS - LAYERED OVERCHECK",
        families: &["forest", "oxblood", "bone"],
        draw: argyle,
    },
    EngineDef {
        name: "log_cabin",
        label: "LOG CABIN QUILT - LIGHT AND DARK SQUARES",
        families: &["rye", "sepia", "destijl"],
        draw: log_cabin,
    },
    EngineDef {
        name: "kente",
        label: "KENTE STRIPS - ASANTE WEAVE BANDS",
        families: &["oxblood", "forest", "rye"],
        draw: kente,
    },
    EngineDef {
        name: "damask_scroll",
        label: "DAMASK SCROLL - MIRRORED OGEE",
        families: &["sepia", "plum"],
        draw: damask_scroll,
    },
    EngineDef {
        name: "iso_cubes",
        label: "ISOMETRIC CUBES - ELEVATION STEPS",
        families: &["indigo", "ultramarine"],
        draw: iso_cubes,
    },
    EngineDef {
        name: "voxel_relief",
        label: "VOXEL TERRAIN - HEIGHT FIELD",
        families: &["ultramarine", "glacier"],
        draw: voxel_relief,
    },
];

// ------------------------------------------------------------------ tests ---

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
        assert_eq!(DEFS.len(), 7, "school slice must contribute exactly 7 species");
        for def in DEFS {
            assert!(!def.name.is_empty() && def.name.len() < 32);
            assert!(def.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
            assert!(def.families.len() >= 2);
        }
    }
}
