//! FAMILY: textile — interlacement; warp and weft logic; pattern repeats
//! with irregularities; craft precision (needle, loom, quilt); texture at
//! thread scale.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * thread-scale marks: every pattern is built from stitch / thread
//!     glyphs, not flat fills alone — the weave is always legible
//!   * over-under interlacement logic drives tone (warp/weft crossings)
//!   * repeats carry hand irregularities: slubs, tension wobble, dye drift
//!   * one accent thread / knot / band per plate; deliberate margins
//!
//! Every engine must be a DISTINCT algorithm (not a parameter tweak of
//! another engine in this file) and must draw seeded variation from the
//! Pcg64 stream so different books get different pulls.

use crate::canvas::{
    fill_circle, fill_rect, line, polyline, quad_edge_points, solid, solid_a, stroke_circle,
    stroke_rect,
};
use crate::palette::{lerp, Palette, Rgb};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2, ART, SS};
use tiny_skia::Pixmap;

// const FAMILY: &str = "textile";
// const FAMILY_LABEL: &str = "TEXTILE & CRAFT";

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "textile_plainweave",
            label: "PLAIN WEAVE - WARP WEFT OVERLAP",
            families: &["rye", "ivory", "sepia", "bone"],
            draw: plainweave,
        },
        EngineDef {
            name: "textile_twill",
            label: "TWILL DIAGRID - DENIM RAMP",
            families: &["indigo", "night", "glacier"],
            draw: twill,
        },
        EngineDef {
            name: "textile_tartan_pivot",
            label: "TARTAN SETT - PALE MIRROR",
            families: &["carnelian", "forest", "oxblood", "moss"],
            draw: tartan_pivot,
        },
        EngineDef {
            name: "textile_log_cabin",
            label: "QUILT PATCH - LOG CABIN FIELD",
            families: &["sepia", "moss", "rye", "carnelian"],
            draw: log_cabin,
        },
        EngineDef {
            name: "textile_stockinette",
            label: "STOCKINETTE - V STITCH CABLES",
            families: &["rye", "sepia", "sakura", "ivory"],
            draw: stockinette,
        },
        EngineDef {
            name: "textile_filet_crochet",
            label: "FILET CROCHET - GRID MOTIF",
            families: &["ivory", "bone", "sepia", "warmgray"],
            draw: filet_crochet,
        },
        EngineDef {
            name: "textile_satin_stitch",
            label: "SATIN STITCH - FILL SHINE",
            families: &["carnelian", "sakura", "oxblood", "plum"],
            draw: satin_stitch,
        },
        EngineDef {
            name: "textile_counted_cross",
            label: "COUNTED CROSS - AIDA GRID",
            families: &["destijl", "carnelian", "ultramarine", "sepia"],
            draw: counted_cross,
        },
        EngineDef {
            name: "textile_khipu",
            label: "KHIPU STRINGS - KNOT CORDS",
            families: &["sepia", "oxblood", "rye", "warmgray"],
            draw: khipu,
        },
        EngineDef {
            name: "textile_twilled_basket",
            label: "TWILLED BASKET - OVER UNDER",
            families: &["rye", "moss", "sepia", "warmgray"],
            draw: twilled_basket,
        },
        EngineDef {
            name: "textile_macrame_knots",
            label: "MACRAME LARK'S HEAD - SQUARE KNOTS",
            families: &["rye", "ivory", "sepia", "bone"],
            draw: macrame_knots,
        },
        EngineDef {
            name: "textile_batik_crackle",
            label: "BATIK WAX RESIST - CRACK VEIL",
            families: &["indigo", "night", "abyss"],
            draw: batik_crackle,
        },
        EngineDef {
            name: "textile_ikat_bleed",
            label: "IKAT BLUR - WARP BLEED",
            families: &["indigo", "glacier", "carnelian", "ultramarine"],
            draw: ikat_bleed,
        },
        EngineDef {
            name: "textile_crazy_quilt",
            label: "CRAZY QUILT - VICTORIAN SHARDS",
            families: &["plum", "oxblood", "moss", "forest"],
            draw: crazy_quilt,
        },
        EngineDef {
            name: "textile_bobbin_lace",
            label: "BOBBIN LACE - BRAID GROUND",
            families: &["ivory", "bone", "glacier", "salt"],
            draw: bobbin_lace,
        },
        EngineDef {
            name: "textile_kilim",
            label: "KILIM - FLAT WEAVE MOTIF",
            families: &["carnelian", "oxblood", "indigo", "moss"],
            draw: kilim,
        },
        EngineDef {
            name: "textile_honeycomb_smock",
            label: "SMOCKING - HONEYCOMB PLEATS",
            families: &["sepia", "rye", "sakura", "warmgray"],
            draw: honeycomb_smock,
        },
        EngineDef {
            name: "textile_tufted",
            label: "TUFTED RUG - PILE DENSITY",
            families: &["oxblood", "carnelian", "moss", "rye"],
            draw: tufted,
        },
        EngineDef {
            name: "textile_loom_draft",
            label: "WEAVING DRAFT - THREADED HEDDLES",
            families: &["bone", "ivory", "sepia", "noir"],
            draw: loom_draft,
        },
        EngineDef {
            name: "textile_bargello",
            label: "CANVASWORK - BARGELLO FLAME",
            families: &["carnelian", "plum", "oxblood", "destijl"],
            draw: bargello,
        },
        EngineDef {
            name: "textile_spun_yarn",
            label: "SPINNING - TWIST YARNS",
            families: &["rye", "sepia", "warmgray", "ivory"],
            draw: spun_yarn,
        },
        EngineDef {
            name: "textile_darn_mend",
            label: "DARNING MEND - WOVEN PATCH",
            families: &["indigo", "night", "glacier"],
            draw: darn_mend,
        },
        EngineDef {
            name: "textile_hitomezashi",
            label: "SASHIKO RUNNING STITCH - WAVY LINES",
            families: &["indigo", "night", "abyss"],
            draw: hitomezashi,
        },
        EngineDef {
            name: "textile_inkle_band",
            label: "INKLE BAND - PICK-UP PATTERN",
            families: &["carnelian", "oxblood", "moss", "rye"],
            draw: inkle_band,
        },
        EngineDef {
            name: "textile_ghiorde",
            label: "PILE KNOTS - GHIORDES FIELD",
            families: &["oxblood", "carnelian", "sepia", "rye"],
            draw: ghiorde,
        },
];

// ---------------------------------------------------------------------------
// shared helpers
// ---------------------------------------------------------------------------

const TAU: f32 = std::f32::consts::TAU;

/// Darker companion of a tone (relief / shadow under threads).
fn darken(c: Rgb, f: f32) -> Rgb {
    Rgb::new(
        (c.r as f32 * f) as u8,
        (c.g as f32 * f) as u8,
        (c.b as f32 * f) as u8,
    )
}

/// Lighter companion of a tone (paper-washed thread).
fn lighten(c: Rgb, paper: Rgb, f: f64) -> Rgb {
    lerp(c, paper, f)
}

// ---------------------------------------------------------------------------
// 1. textile_plainweave — one-over-one interlacement at thread scale: warp
//    columns and weft runs that break where they pass under; selvedge edge
//    cords; a few slub threads that swell and sway; one weft row and its
//    edge cord dyed in accent.
// ---------------------------------------------------------------------------

fn plainweave(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 44.0f32;
    let cloth = ART - 2.0 * m;
    let pitch = rng.uniform_f32(12.0, 15.0);
    let n = (cloth / pitch) as usize;
    let tw = pitch * rng.uniform_f32(0.60, 0.74);
    let x0 = m + (cloth - n as f32 * pitch) / 2.0;
    // warp threads: vertical lines, tone varied, occasional slub
    let slub_n = 2 + rng.below(2);
    let slub_warp = rng.sample_indices(n, slub_n);
    let acc_warp = rng.below(n);
    for i in 0..n {
        let x = x0 + i as f32 * pitch + pitch / 2.0;
        let tone = lerp(pal.ink, pal.muted, rng.uniform(0.0, 0.55));
        let a = rng.uniform_f32(0.55, 0.85);
        if slub_warp.contains(&i) {
            // slub thread: swells and sways along its length
            let mut yy = m;
            let mut pts: Vec<(f32, f32)> = Vec::new();
            while yy < ART - m {
                pts.push((s2(x + rng.uniform_f32(-1.6, 1.6)), s2(yy)));
                yy += 24.0;
            }
            for k in 0..pts.len().saturating_sub(1) {
                let w = tw * rng.uniform_f32(1.15, 1.9);
                line(&mut pm, pts[k].0, pts[k].1, pts[k + 1].0, pts[k + 1].1, s2(w),
                     &solid_a(lighten(tone, pal.paper, 0.25), 0.85));
            }
        } else {
            line(&mut pm, s2(x), s2(m), s2(x), s2(ART - m), s2(tw),
                 &solid_a(tone, a));
        }
        if i == acc_warp {
            line(&mut pm, s2(x), s2(m), s2(x), s2(ART - m), s2(tw * 0.55),
                 &solid_a(pal.accent, 0.9));
        }
    }
    // weft: rows of runs, broken where the weft dives under a warp
    let rows = ((ART - 2.0 * m) / pitch) as usize;
    let y0 = m + (cloth - rows as f32 * pitch) / 2.0;
    let slub_wn = 2 + rng.below(2);
    let slub_weft = rng.sample_indices(rows, slub_wn);
    let acc_row = rng.below(rows);
    for j in 0..rows {
        let y = y0 + j as f32 * pitch + pitch / 2.0;
        let is_acc = j == acc_row;
        for i in 0..n {
            if (i + j) % 2 != 0 {
                continue; // weft passes under this warp
            }
            let xa = x0 + i as f32 * pitch + pitch * 0.04;
            let xb = x0 + (i + 1) as f32 * pitch - pitch * 0.04;
            let tone = lerp(pal.ink, pal.muted, rng.uniform(0.05, 0.6));
            let a = rng.uniform_f32(0.6, 0.9);
            let paint = if is_acc {
                solid_a(pal.accent, 0.95)
            } else if slub_weft.contains(&j) {
                solid_a(lighten(tone, pal.paper, 0.2), 0.9)
            } else {
                solid_a(tone, a)
            };
            let w = if slub_weft.contains(&j) { tw * 1.4 } else { tw };
            line(&mut pm, s2(xa), s2(y), s2(xb), s2(y), s2(w), &paint);
        }
    }
    // selvedge: doubled edge cords on both sides of the cloth
    let cord = solid_a(darken(pal.ink, 0.8), 0.9);
    let le = x0 - 4.5;
    let re = x0 + n as f32 * pitch + 4.5;
    line(&mut pm, s2(le), s2(m - 6.0), s2(le), s2(ART - m + 6.0), s2(5.5), &cord);
    line(&mut pm, s2(le - 7.0), s2(m - 6.0), s2(le - 7.0), s2(ART - m + 6.0), s2(4.0), &cord);
    line(&mut pm, s2(re), s2(m - 6.0), s2(re), s2(ART - m + 6.0), s2(5.5), &cord);
    line(&mut pm, s2(re + 7.0), s2(m - 6.0), s2(re + 7.0), s2(ART - m + 6.0), s2(4.0), &cord);
    pm
}

// ---------------------------------------------------------------------------
// 2. textile_twill — 2/1 denim diagrid: weft floats over two, under one,
//    stepping each row so the ridges run diagonal; tone ramps along the
//    diagonal; washed bands of lighter tone; a woven selvedge with the
//    classic accent edge thread.
// ---------------------------------------------------------------------------

fn twill(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 40.0f32;
    let cloth = ART - 2.0 * m;
    let pitch = rng.uniform_f32(11.0, 14.0);
    let n = (cloth / pitch) as usize;
    let tw = pitch * rng.uniform_f32(0.62, 0.78);
    let over = 2usize; // weft floats over 2
    let period = 3usize;
    let step = 1usize; // twill step
    let x0 = m + (cloth - n as f32 * pitch) / 2.0;
    let y0 = m + (cloth - n as f32 * pitch) / 2.0;
    let diag = rng.uniform_f32(0.9, 1.1);
    // wash bands: 2-3 broad lighter zones
    let mut washes: Vec<(f32, f32)> = Vec::new();
    let nw = 2 + rng.below(2);
    for _ in 0..nw {
        let wy = rng.uniform_f32(m + 40.0, ART - m - 140.0);
        washes.push((wy, rng.uniform_f32(70.0, 150.0)));
    }
    let wash_at = |y: f32| -> f32 {
        let mut w = 0.0f32;
        for &(wy, ww) in &washes {
            let d = (y - wy).abs();
            w = w.max((-d * d / (2.0 * (ww * 0.4) * (ww * 0.4))).exp());
        }
        w
    };
    for j in 0..n {
        let y = y0 + j as f32 * pitch + pitch / 2.0;
        for i in 0..n {
            let x = x0 + i as f32 * pitch + pitch / 2.0;
            let weft_on = (i + j * step) % period < over;
            // diagonal tone ramp
            let t = (((i as f32 + j as f32) / (2.0 * n as f32)) * diag).clamp(0.0, 1.0);
            let tone = lerp(pal.ink, pal.muted, (t * 0.8) as f64);
            // wash lightening
            let wl = wash_at(y);
            let tone = lighten(tone, pal.paper, (wl * 0.55) as f64);
            let a = 0.82 - wl * 0.30;
            if weft_on {
                let xa = x0 + i as f32 * pitch + pitch * 0.05;
                let xb = x0 + (i + 1) as f32 * pitch - pitch * 0.05;
                line(&mut pm, s2(xa), s2(y), s2(xb), s2(y), s2(tw), &solid_a(tone, a));
            } else {
                // warp showing in the under cell
                let ya = y0 + j as f32 * pitch + pitch * 0.05;
                let yb = y0 + (j + 1) as f32 * pitch - pitch * 0.05;
                line(&mut pm, s2(x), s2(ya), s2(x), s2(yb), s2(tw * 0.92),
                     &solid_a(darken(tone, 0.82), a * 0.95));
            }
        }
    }
    // selvedge: woven edge + accent self-edge thread on the right
    let re = x0 + n as f32 * pitch;
    line(&mut pm, s2(re + 3.0), s2(m), s2(re + 3.0), s2(ART - m), s2(3.2),
         &solid_a(darken(pal.ink, 0.75), 0.9));
    line(&mut pm, s2(re + 9.5), s2(m), s2(re + 9.5), s2(ART - m), s2(4.2),
         &solid_a(pal.accent, 0.95));
    line(&mut pm, s2(x0 - 3.0), s2(m), s2(x0 - 3.0), s2(ART - m), s2(3.2),
         &solid_a(darken(pal.ink, 0.75), 0.9));
    pm
}

// ---------------------------------------------------------------------------
// 3. textile_tartan_pivot — a sett defined once, mirrored about its pivot
//    stripe and about the plate pale (edges), so every crossing reads as a
//    woven check: weft runs break where they pass under a warp band; each
//    stripe carries its own thread count; the pivot pair interlaces in
//    accent. Selvedge fringe closes the cloth.
// ---------------------------------------------------------------------------

/// thread hairline colour for woven stripe counts
fn thread_color(pal: &Palette) -> Rgb {
    darken(pal.ink, 0.8)
}

fn tartan_pivot(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 36.0f32;
    let plate = ART - 2.0 * m;
    // half-sett: (width modules, tone tier)
    let n_half = 3 + rng.below(3);
    let mut half: Vec<(usize, usize)> = Vec::new();
    for _ in 0..n_half {
        half.push((2 + rng.below(3), rng.below(3)));
    }
    // pivot = widest stripe, drawn once, mirrored about it
    let pivot_i = {
        let mut best = 0usize;
        let mut bw = 0usize;
        for (i, &(w, _)) in half.iter().enumerate() {
            if w > bw {
                bw = w;
                best = i;
            }
        }
        best
    };
    // full sett: half, pivot, mirrored half (pivot drawn between)
    let mut seq: Vec<(usize, usize, bool)> = Vec::new();
    for (i, &(w, t)) in half.iter().enumerate() {
        seq.push((w, t, i == pivot_i));
    }
    for (i, &(w, t)) in half.iter().enumerate().rev() {
        seq.push((w, t, i == pivot_i));
    }
    // pale mirror: the sett reflects about the plate edge too — tile it so
    // the pattern closes on itself across the plate
    let mods: usize = seq.iter().map(|&(w, _, _)| w).sum();
    let reps = 2usize;
    let unit = plate / (mods * reps) as f32;
    let tone_of = |tier: usize, piv: bool| -> (Rgb, f32) {
        if piv {
            return (pal.accent, 0.85);
        }
        match tier {
            0 => (pal.ink, 0.60),
            1 => (pal.muted, 0.50),
            _ => (lerp(pal.ink, pal.muted, 0.5), 0.38),
        }
    };
    // warp bands: vertical fills + thread hairlines
    let mut bands_x: Vec<(f32, f32, Rgb, f32, bool)> = Vec::new(); // x, w, color, alpha, piv
    let mut pos = m;
    for _ in 0..reps {
        for &(w, tier, piv) in &seq {
            let bw = w as f32 * unit;
            let (c, a) = tone_of(tier, piv);
            bands_x.push((pos, bw, c, a, piv));
            pos += bw;
        }
    }
    for &(bx, bw, c, a, piv) in &bands_x {
        fill_rect(&mut pm, s2(bx), s2(m), s2(bw), s2(plate), &solid_a(c, a * 0.55));
        // thread count within the band (warp ends)
        let mut tx = bx + unit * 0.5;
        while tx < bx + bw - 0.5 {
            line(&mut pm, s2(tx), s2(m), s2(tx), s2(m + plate), s2(0.8),
                 &solid_a(if piv { darken(c, 0.6) } else { thread_color(pal) }, 0.5));
            tx += unit.max(2.2);
        }
    }
    // weft bands: horizontal, drawn as runs broken where they pass under
    let mut bands_y: Vec<(f32, f32, Rgb, f32, bool)> = Vec::new();
    pos = m;
    for _ in 0..reps {
        for &(w, tier, piv) in &seq {
            let bw = w as f32 * unit;
            let (c, a) = tone_of(tier, piv);
            bands_y.push((pos, bw, c, a, piv));
            pos += bw;
        }
    }
    for (j, &(by, bh, c, a, piv)) in bands_y.iter().enumerate() {
        let y = by + bh / 2.0;
        for (i, &(bx, bw, _, _, wpiv)) in bands_x.iter().enumerate() {
            let over = (i + j) % 2 == 0 || piv || wpiv;
            let xa = bx + bw * 0.03;
            let xb = bx + bw * 0.97;
            let paint = if piv || wpiv {
                solid_a(pal.accent, 0.85)
            } else if over {
                solid_a(c, a)
            } else {
                solid_a(c, a * 0.30) // passing under, mostly hidden
            };
            let wpx = (bh * 0.78).min(14.0);
            line(&mut pm, s2(xa), s2(y), s2(xb), s2(y), s2(wpx), &paint);
        }
        // weft thread hairlines
        let mut ty = by + unit * 0.5;
        while ty < by + bh - 0.5 {
            line(&mut pm, s2(m), s2(ty), s2(m + plate), s2(ty), s2(0.8),
                 &solid_a(thread_color(pal), 0.45));
            ty += unit.max(2.2);
        }
    }
    // woven border + fringe (the selvedge)
    let b = solid(pal.ink);
    stroke_rect(&mut pm, s2(m - 2.0), s2(m - 2.0), s2(plate + 4.0), s2(plate + 4.0), s2(1.6), &b);
    stroke_rect(&mut pm, s2(m - 7.0), s2(m - 7.0), s2(plate + 14.0), s2(plate + 14.0), s2(1.0), &b);
    let step = (unit * 2.0).max(6.0);
    let mut x = m;
    while x <= m + plate + 0.1 {
        line(&mut pm, s2(x), s2(m - 7.0), s2(x), s2(m - 2.0), s2(1.0), &b);
        line(&mut pm, s2(x), s2(m + plate + 2.0), s2(x), s2(m + plate + 7.0), s2(1.0), &b);
        x += step;
    }
    pm
}

// ---------------------------------------------------------------------------
// 4. textile_log_cabin — a quilt-top FIELD of small tone-filled blocks:
//    every log is a fabric print (translucent tone, seam gap), hearth
//    corners rotate so the light path sweeps the top; sashing with
//    cornerstones between blocks; one fussy-cut block carries the accent.
// ---------------------------------------------------------------------------

/// which sides of a log-cabin block take the light logs, given the hearth corner
fn side_light(side: usize, corner: usize) -> bool {
    // sides: 0 top, 1 right, 2 bottom, 3 left (block coords)
    // corner: 0 TL, 1 TR, 2 BR, 3 BL — the two sides touching the corner are light
    let touches = |c: usize, s: usize| -> bool {
        match c {
            0 => s == 0 || s == 3,
            1 => s == 0 || s == 1,
            2 => s == 1 || s == 2,
            _ => s == 2 || s == 3,
        }
    };
    touches(corner, side)
}

/// the rect of one log: ring at half-extent h, thickness t, on a given side
fn log_rect(cx: f32, cy: f32, h: f32, t: f32, side: usize) -> (f32, f32, f32, f32) {
    match side {
        0 => (cx - h, cy - h, 2.0 * h, t),          // top
        1 => (cx + h - t, cy - h, t, 2.0 * h),      // right
        2 => (cx - h, cy + h - t, 2.0 * h, t),      // bottom
        _ => (cx - h, cy - h, t, 2.0 * h),          // left
    }
}

fn log_cabin(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 42.0f32;
    let cols = 4usize;
    let rows = 4usize;
    let sash = 11.0f32;
    let bs = ((ART - 2.0 * m - sash * (cols - 1) as f32) / cols as f32).floor();
    let n_rings = 2 + rng.below(3); // log rings per block
    let hearth = rng.uniform_f32(0.30, 0.42); // hearth fraction
    let fussy = (rng.below(cols), rng.below(rows)); // the accent block
    let light_dir = rng.below(4); // global hearth corner
    let tone_pool: Vec<Rgb> = vec![
        lerp(pal.ink, pal.muted, 0.15),
        lerp(pal.ink, pal.muted, 0.45),
        lerp(pal.ink, pal.paper, 0.72),
        lerp(pal.muted, pal.paper, 0.55),
        lerp(pal.ink, pal.muted, 0.70),
    ];
    for by in 0..rows {
        for bx in 0..cols {
            let x = m + bx as f32 * (bs + sash);
            let y = m + by as f32 * (bs + sash);
            // hearth corner: rotate by parity so paths sweep diagonally
            let corner = (bx + by) % 4;
            let corner = if rng.bernoulli(0.35) { light_dir } else { corner };
            let is_fussy = bx == fussy.0 && by == fussy.1;
            let cs = bs * hearth;
            let hx = x + bs / 2.0 - cs / 2.0;
            let hy = y + bs / 2.0 - cs / 2.0;
            // logs spiral outward from the hearth
            let t = (bs - cs) / (2.0 * n_rings as f32); // log thickness
            for ring in 0..n_rings {
                let h = cs / 2.0 + (n_rings - ring) as f32 * t;
                let cx = x + bs / 2.0;
                let cy = y + bs / 2.0;
                // four logs: light logs face the hearth corner, dark logs oppose
                for side in 0..4usize {
                    let is_light = side_light(side, corner);
                    let tone = if is_light {
                        lighten(tone_pool[rng.below(tone_pool.len())], pal.paper, rng.uniform(0.15, 0.35))
                    } else {
                        tone_pool[rng.below(tone_pool.len())]
                    };
                    let a = if is_light { rng.uniform_f32(0.55, 0.7) } else { rng.uniform_f32(0.6, 0.8) };
                    let (lx, ly, lw, lh) = log_rect(cx, cy, h, t, side);
                    fill_rect(&mut pm, s2(lx + 0.6), s2(ly + 0.6), s2(lw - 1.2), s2(lh - 1.2),
                              &solid_a(tone, a));
                    line(&mut pm, s2(lx + 0.4), s2(ly + 0.4), s2(lx + lw - 0.4), s2(ly + 0.4),
                         s2(0.7), &solid_a(darken(tone, 0.5), 0.6));
                }
            }
            // hearth square
            let hearth_tone = if is_fussy { pal.accent } else { darken(pal.ink, 0.9) };
            fill_rect(&mut pm, s2(hx), s2(hy), s2(cs), s2(cs), &solid_a(hearth_tone, 0.9));
            if is_fussy {
                // fussy cut: a paper diamond stitched in the hearth
                let cxh = hx + cs / 2.0;
                let cyh = hy + cs / 2.0;
                let d = cs * 0.28;
                let pts: Vec<(f32, f32)> = vec![
                    (s2(cxh), s2(cyh - d)),
                    (s2(cxh + d), s2(cyh)),
                    (s2(cxh), s2(cyh + d)),
                    (s2(cxh - d), s2(cyh)),
                    (s2(cxh), s2(cyh - d)),
                ];
                polyline(&mut pm, &pts, s2(1.6), &solid(pal.paper));
            }
        }
    }
    // sashing: hairline grid + cornerstones
    let sash_c = solid_a(pal.ink, 0.55);
    for bx in 0..cols {
        let x = m + bx as f32 * (bs + sash);
        if bx > 0 {
            line(&mut pm, s2(x - sash / 2.0), s2(m), s2(x - sash / 2.0), s2(ART - m), s2(1.0), &sash_c);
        }
    }
    for by in 0..rows {
        let y = m + by as f32 * (bs + sash);
        if by > 0 {
            line(&mut pm, s2(m), s2(y - sash / 2.0), s2(ART - m), s2(y - sash / 2.0), s2(1.0), &sash_c);
        }
    }
    // cornerstones at sashing intersections
    let stone = solid_a(darken(pal.ink, 0.85), 0.85);
    for by in 0..rows - 1 {
        for bx in 0..cols - 1 {
            let x = m + (bx + 1) as f32 * (bs + sash) - sash / 2.0;
            let y = m + (by + 1) as f32 * (bs + sash) - sash / 2.0;
            fill_rect(&mut pm, s2(x - 3.4), s2(y - 3.4), s2(6.8), s2(6.8), &stone);
        }
    }
    // quilt border frame
    stroke_rect(&mut pm, s2(m - 2.0), s2(m - 2.0), s2(ART - 2.0 * m + 4.0), s2(ART - 2.0 * m + 4.0),
                s2(1.4), &solid_a(pal.ink, 0.8));
    pm
}

// ---------------------------------------------------------------------------
// 5. textile_stockinette — a knit field of V stitches (two curved legs per
//    stitch, tone drifting by row), two cable columns that cross every few
//    rows, small paper holes under the crossings, one cable in accent.
// ---------------------------------------------------------------------------

fn stockinette(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 52.0f32;
    let px = rng.uniform_f32(19.0, 24.0); // stitch width
    let py = rng.uniform_f32(14.0, 17.0); // row height
    let cols = ((ART - 2.0 * m) / px) as usize;
    let rows = ((ART - 2.0 * m) / py) as usize;
    let x0 = m + (ART - 2.0 * m - cols as f32 * px) / 2.0;
    let y0 = m;
    // cable column pairs
    let n_cables = 1 + rng.below(3);
    let cable_cols = rng.sample_indices(cols.saturating_sub(3), n_cables * 2);
    let cable_set: Vec<usize> = cable_cols.clone();
    let acc_cable = if n_cables > 0 { rng.below(n_cables) } else { 0 };
    let sway = rng.uniform_f32(0.8, 2.0);
    let leg_w = rng.uniform_f32(3.0, 4.4);
    for j in 0..rows {
        let y = y0 + j as f32 * py;
        // fabric sway: gentle vertical drift across rows
        let drift = (j as f32 * 0.35).sin() * sway;
        let row_tone = lerp(pal.ink, pal.muted, (j as f64 / rows as f64) * 0.7);
        for i in 0..cols {
            let x = x0 + i as f32 * px + px / 2.0;
            let y = y + drift;
            let is_cable = cable_set.contains(&i);
            let cab_i = cable_set.iter().position(|&c| c == i).unwrap_or(0) / 2;
            let is_acc = is_cable && cab_i == acc_cable;
            let tone = if is_acc {
                pal.accent
            } else {
                lighten(row_tone, pal.paper, rng.uniform(0.0, 0.22))
            };
            let paint = solid_a(tone, rng.uniform_f32(0.85, 1.0));
            let w = if is_cable { leg_w * 1.25 } else { leg_w * rng.uniform_f32(0.9, 1.1) };
            // V stitch: two curved legs meeting at the bottom point
            let half = px * 0.42;
            let drop = py * 0.95;
            let left = quad_edge_points(s2(x - half), s2(y), s2(x), s2(y + drop), 0.18, 8);
            let right = quad_edge_points(s2(x + half), s2(y), s2(x), s2(y + drop), -0.18, 8);
            polyline(&mut pm, &left, s2(w), &paint);
            polyline(&mut pm, &right, s2(w), &paint);
        }
        // cable crossings: every few rows the cable pair's stitches cross
        if j % 5 == 2 && n_cables > 0 {
            for ci in 0..n_cables {
                let a = cable_cols[ci * 2];
                let b = cable_cols[ci * 2 + 1];
                if b >= cols || a + 1 >= cols {
                    continue;
                }
                let xa = x0 + a as f32 * px + px / 2.0 + px;
                let xb = x0 + b as f32 * px + px / 2.0;
                let ycc = y + drift;
                let is_acc = ci == acc_cable;
                let paint = solid_a(if is_acc { pal.accent } else { darken(row_tone, 0.7) }, 1.0);
                // crossing legs (the cable twist)
                let p1 = quad_edge_points(s2(xa - px * 0.4), s2(ycc - py * 0.2),
                                          s2(xb + px * 0.4), s2(ycc + py * 1.1), 0.12, 8);
                let p2 = quad_edge_points(s2(xb + px * 0.4), s2(ycc - py * 0.2),
                                          s2(xa - px * 0.4), s2(ycc + py * 1.1), -0.12, 8);
                polyline(&mut pm, &p1, s2(leg_w * 1.4), &paint);
                polyline(&mut pm, &p2, s2(leg_w * 1.4), &paint);
                // hole beneath the crossing
                fill_circle(&mut pm, s2((xa + xb) / 2.0), s2(ycc + py * 0.45), s2(2.2),
                            &solid(pal.paper));
            }
        }
    }
    // ribbing rows at the bottom: knit-purl alternation
    let ry = y0 + rows as f32 * py;
    for k in 0..3 {
        let yy = ry + k as f32 * py * 0.7;
        if yy > ART - m + py {
            break;
        }
        for i in 0..cols {
            if i % 2 != 0 {
                continue;
            }
            let x = x0 + i as f32 * px + px / 2.0;
            let tone = lerp(pal.ink, pal.muted, 0.6);
            // purl bump: a small horizontal wave
            let pts = quad_edge_points(s2(x - px * 0.4), s2(yy), s2(x + px * 0.4), s2(yy), 0.3, 8);
            polyline(&mut pm, &pts, s2(leg_w * 0.8), &solid_a(tone, 0.8));
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. textile_filet_crochet — a double-crochet mesh grid where open cells
//    stay lattice and filled cells take three vertical stitches: the
//    filled cells chart a big botanical motif, framed by a solid border
//    row; the mesh nodes jitter a hair (hand tension).
// ---------------------------------------------------------------------------

fn filet_crochet(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 48.0f32;
    let cell = rng.uniform_f32(13.0, 16.5);
    let n = ((ART - 2.0 * m) / cell) as usize;
    let x0 = m + (ART - 2.0 * m - n as f32 * cell) / 2.0;
    let y0 = m + (ART - 2.0 * m - n as f32 * cell) / 2.0;
    // motif chart on the cell grid: a tulip: bulb, stem, leaves
    let filled = |i: f32, j: f32| -> bool {
        let cx = n as f32 / 2.0;
        // stem: a gentle S curve
        let stem_x = cx + (j / n as f32 * 6.0 - 3.0).sin() * n as f32 * 0.06;
        let near_stem = (i - stem_x).abs() < 0.9 && j > n as f32 * 0.18 && j < n as f32 * 0.72;
        // bulb: a rounded cup at the top of the stem
        let bx = cx;
        let by = n as f32 * 0.16;
        let brx = n as f32 * 0.16;
        let bry = n as f32 * 0.12;
        let dib = (i - bx) / brx;
        let djb = (j - by) / bry;
        let in_bulb = dib * dib + djb * djb < 1.0 && j > n as f32 * 0.05;
        // leaves: two diagonal wings off the stem
        let t = (j - n as f32 * 0.30) / (n as f32 * 0.42);
        let wing = if t > 0.0 && t < 1.0 {
            let w = (t * (1.0 - t)) * n as f32 * 0.30;
            (i - cx).abs() < w && (i - cx).abs() > w * 0.45
        } else {
            false
        };
        near_stem || in_bulb || wing
    };
    let ink = solid(pal.ink);
    let mesh_c = solid_a(pal.ink, 0.75);
    let bar_w = rng.uniform_f32(1.5, 2.1);
    let acc = solid(pal.accent);
    // border: two solid rows frame the field
    for j in 0..n {
        for i in 0..n {
            let (x, y) = (x0 + i as f32 * cell, y0 + j as f32 * cell);
            let cx = x + cell / 2.0;
            let cy = y + cell / 2.0;
            let border = i < 2 || i >= n - 2 || j < 2 || j >= n - 2;
            let on = border || filled(i as f32 + 0.5, j as f32 + 0.5);
            // mesh node jitter (hand tension)
            let jx = rng.uniform_f32(-0.5, 0.5);
            let jy = rng.uniform_f32(-0.5, 0.5);
            if on {
                // three vertical dc stitches filling the cell
                for k in 0..3 {
                    let sx = x + cell * (k as f32 + 0.5) / 3.0 + jx;
                    line(&mut pm, s2(sx), s2(y + cell * 0.06), s2(sx),
                         s2(y + cell * 0.94), s2(cell * 0.16), &ink);
                }
                // top and bottom bars
                line(&mut pm, s2(x + 0.5), s2(y + cell * 0.05), s2(x + cell - 0.5),
                     s2(y + cell * 0.05), s2(bar_w), &ink);
                line(&mut pm, s2(x + 0.5), s2(y + cell * 0.95), s2(x + cell - 0.5),
                     s2(y + cell * 0.95), s2(bar_w), &ink);
            } else {
                // open mesh: posts + one bar (the lattice window)
                line(&mut pm, s2(cx + jx), s2(y), s2(cx + jx), s2(y + cell), s2(bar_w), &mesh_c);
                line(&mut pm, s2(x), s2(cy + jy), s2(x + cell), s2(cy + jy), s2(bar_w), &mesh_c);
            }
        }
    }
    // accent: the bulb crown takes the accent thread (a dyed square)
    for j in 0..n {
        for i in 0..n {
            let in_bulb = filled(i as f32 + 0.5, j as f32 + 0.5)
                && (j as f32) < n as f32 * 0.30
                && !((i < 2) || (i >= n - 2) || (j < 2) || (j >= n - 2));
            if in_bulb {
                let x = x0 + i as f32 * cell;
                let y = y0 + j as f32 * cell;
                for k in 0..3 {
                    let sx = x + cell * (k as f32 + 0.5) / 3.0;
                    line(&mut pm, s2(sx), s2(y + cell * 0.06), s2(sx), s2(y + cell * 0.94),
                         s2(cell * 0.16), &acc);
                }
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. textile_satin_stitch — a botanical spray: pointed leaves filled with
//    closely laid parallel stitches whose tone steps band-by-band (the
//    directional sheen), stem-stitch outlines and stem; one leaf in
//    accent silk.
// ---------------------------------------------------------------------------

/// Half-width of a pointed leaf (superellipse arc) at axis offset y.
fn leaf_half_width(y: f32, len: f32, wid: f32) -> f32 {
    let t = (y / len).abs();
    if t >= 1.0 {
        return 0.0;
    }
    wid * (1.0 - t.powf(3.4)).powf(1.0 / 2.2)
}

fn satin_stitch(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n_leaves = 4 + rng.below(3);
    let base_ang = rng.uniform_f32(-0.55, -0.25) * std::f32::consts::PI; // fan upward
    for li in 0..n_leaves {
        let t = li as f32 / (n_leaves - 1) as f32;
        let ang = base_ang + (t - 0.5) * rng.uniform_f32(1.5, 1.9);
        let len = rng.uniform_f32(150.0, 210.0);
        let wid = len * rng.uniform_f32(0.24, 0.33);
        let r0 = rng.uniform_f32(40.0, 84.0);
        let bx = 300.0 + ang.cos() * r0 * 0.3;
        let by = 486.0 + ang.sin() * r0;
        let (ux, uy) = (ang.cos(), ang.sin());
        let (vx, vy) = (-uy, ux);
        let is_acc = li == 0;
        // stitches laid across the leaf, one per pitch step along the axis
        let pitch = rng.uniform_f32(2.4, 3.2);
        let shear = rng.uniform_f32(-0.16, 0.16); // directional sheen tilt
        let mut d = -len;
        while d < len {
            let w = leaf_half_width(d, len, wid);
            if w > 1.2 {
                // sheen banding along the length
                let band = ((d / len + 1.0) * 0.5 * 4.0).floor() / 4.0;
                let tone = if is_acc {
                    lerp(pal.accent, pal.ink, band as f64 * 0.45)
                } else {
                    lerp(pal.ink, pal.muted, band as f64 * 0.75)
                };
                let a = (bx + ux * d - vx * w, by + uy * d - vy * w);
                let b = (bx + ux * d + vx * w, by + uy * d + vy * w);
                // tilt the stitch slightly (the sheen)
                let a = (a.0 - ux * shear * w, a.1 - uy * shear * w);
                let b = (b.0 + ux * shear * w, b.1 + uy * shear * w);
                line(&mut pm, s2(a.0), s2(a.1), s2(b.0), s2(b.1), s2(2.0),
                     &solid_a(tone, 0.92));
            }
            d += pitch;
        }
        // stem-stitch outline
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for k in 0..=48 {
            let v = k as f32 / 48.0;
            let y = -len + 2.0 * len * v;
            let w = leaf_half_width(y, len, wid);
            let sgn = if v < 0.5 { -1.0 } else { 1.0 };
            let (px, py) = (sgn * w, y);
            pts.push((s2(bx + ux * py + vx * px), s2(by + uy * py + vy * px)));
        }
        polyline(&mut pm, &pts, s2(2.2), &solid(darken(pal.ink, 0.75)));
    }
    // the stem: a bold stem-stitch curve up from the bottom centre
    let stem = solid(pal.ink);
    let pts = quad_edge_points(s2(300.0), s2(544.0), s2(300.0), s2(252.0), 0.12, 24);
    polyline(&mut pm, &pts, s2(6.5), &stem);
    pm
}

// ---------------------------------------------------------------------------
// 8. textile_counted_cross — aida cloth with visible weave holes, a
//    sampler chart: zigzag border band, corner triangles, a central
//    diamond flower in layered rings, two rows of pseudo-alphabet marks.
//    Each cross is two threads with a tiny overshoot (the hand look).
// ---------------------------------------------------------------------------

fn counted_cross(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 46.0f32;
    let cell = rng.uniform_f32(18.0, 22.0);
    let n = ((ART - 2.0 * m) / cell) as usize;
    let x0 = m + (ART - 2.0 * m - n as f32 * cell) / 2.0;
    let y0 = m + (ART - 2.0 * m - n as f32 * cell) / 2.0;
    let hole = solid_a(darken(pal.ink, 0.55), 0.5);
    // aida: weave hole dot at every cell corner
    for j in 0..=n {
        for i in 0..=n {
            fill_circle(&mut pm, s2(x0 + i as f32 * cell), s2(y0 + j as f32 * cell),
                        s2(1.1), &hole);
        }
    }
    // chart: which cells carry which thread (0 none, 1 ink, 2 accent, 3 mid)
    let chart = |i: usize, j: usize| -> u8 {
        let fi = i as f32 + 0.5;
        let fj = j as f32 + 0.5;
        let c = n as f32 / 2.0;
        // border zigzag band at rows 1..3
        if j >= 1 && j <= 3 && (i + j) % 2 == 0 {
            return 3;
        }
        if j >= n - 4 && j <= n - 2 && (i + j) % 2 == 0 {
            return 3;
        }
        // corner triangles
        let in_tri = |di: f32, dj: f32| -> bool {
            di + dj < n as f32 * 0.16 && di > n as f32 * 0.04 && dj > n as f32 * 0.04
        };
        if in_tri(fi, fj) || in_tri(n as f32 - fi, fj) || in_tri(fi, n as f32 - fj)
            || in_tri(n as f32 - fi, n as f32 - fj) {
            return 1;
        }
        // central diamond flower rings
        let d = (fi - c).abs() + (fj - c).abs();
        let ring = d / (n as f32 * 0.075);
        if ring < 1.0 {
            return 2; // accent heart
        }
        if ring < 2.6 && ring >= 1.6 {
            return 1;
        }
        if ring < 4.2 && ring >= 3.2 {
            return 3;
        }
        // small petal dots at ring 5
        if ring >= 4.8 && ring < 5.6 && ((fi - c).round() + (fj - c).round()).abs() < 0.6 {
            return 1;
        }
        0
    };
    let colors = [
        solid(pal.ink),
        solid(pal.ink),
        solid(pal.accent),
        solid(lerp(pal.ink, pal.muted, 0.5)),
    ];
    for j in 0..n {
        for i in 0..n {
            let c = chart(i, j);
            if c == 0 {
                continue;
            }
            let x = x0 + i as f32 * cell;
            let y = y0 + j as f32 * cell;
            let cx = x + cell / 2.0;
            let cy = y + cell / 2.0;
            let a = cell * 0.46;
            let ov = cell * 0.06; // thread overshoot
            let paint = &colors[c as usize % colors.len()];
            line(&mut pm, s2(cx - a), s2(cy - a), s2(cx + a + ov), s2(cy + a), s2(3.0), paint);
            line(&mut pm, s2(cx - a), s2(cy + a), s2(cx + a + ov), s2(cy - a), s2(3.0), paint);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 9. textile_khipu — a curved primary cord slung between two pegs, pendant
//    cords swaying from it (lengths scalloping), knot clusters as
//    wrap-ticked knots, subsidiary cords on two pendants, tassel ends on
//    every cord; one pendant dyed in accent.
// ---------------------------------------------------------------------------

fn khipu(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    // pegs
    let (p0x, p0y) = (66.0, 108.0);
    let (p1x, p1y) = (534.0, 108.0);
    for &(px, py) in &[(p0x, p0y), (p1x, p1y)] {
        line(&mut pm, s2(px), s2(py), s2(px), s2(py + 26.0), s2(7.0), &ink);
        fill_circle(&mut pm, s2(px), s2(py), s2(5.0), &ink);
    }
    // primary cord: a slack curve between pegs
    let sag = rng.uniform_f32(38.0, 66.0);
    let primary = quad_edge_points(s2(p0x), s2(p0y), s2(p1x), s2(p1y),
                                    sag / (p1x - p0x), 32);
    polyline(&mut pm, &primary, s2(6.0), &ink);
    // pendant cords hang from sampled points along the primary
    let np = 9 + rng.below(5);
    let acc_c = rng.below(np);
    for k in 0..np {
        let t = (k as f32 + 0.5) / np as f32;
        let idx = ((primary.len() as f32 - 1.0) * t) as usize % primary.len();
        let (cx, cy) = primary[idx];
        let cx = cx / SS as f32;
        let cy = cy / SS as f32;
        // swaying pendant: a gentle quad curve down
        let clen = rng.uniform_f32(280.0, 420.0);
        let sway = rng.uniform_f32(-26.0, 26.0);
        let paint = if k == acc_c { &acc } else { &ink };
        let cord = quad_edge_points(s2(cx), s2(cy), s2(cx + sway), s2(cy + clen),
                                    sway / clen * 0.6, 14);
        polyline(&mut pm, &cord, s2(4.2), paint);
        // knot clusters down the cord (digit groups)
        let mut y = cy + rng.uniform_f32(26.0, 46.0);
        let ncl = 2 + rng.below(3);
        for _ in 0..ncl {
            if y > 512.0 {
                break;
            }
            let digits = 1 + rng.below(4);
            let t2 = y;
            // knots at the sway offset for that height
            let f = (y - cy) / clen;
            let kx = cx + sway * f;
            for d in 0..digits {
                let ky = t2 + d as f32 * 8.8;
                if ky > 520.0 {
                    break;
                }
                fill_circle(&mut pm, s2(kx), s2(ky), s2(3.6), paint);
                line(&mut pm, s2(kx - 3.6), s2(ky - 1.4), s2(kx + 3.6), s2(ky + 1.0),
                     s2(1.4), paint);
            }
            y += digits as f32 * 8.8 + 26.0 + rng.uniform_f32(0.0, 16.0);
        }
        // subsidiary cord on a couple of pendants
        if rng.bernoulli(0.30) {
            let f = rng.uniform_f32(0.25, 0.6);
            let sxp = cx + sway * f;
            let syp = cy + clen * f;
            let sl = rng.uniform_f32(70.0, 130.0);
            let ssway = rng.uniform_f32(-40.0, 40.0);
            let sub = quad_edge_points(s2(sxp), s2(syp), s2(sxp + ssway), s2(syp + sl),
                                        ssway / sl, 10);
            polyline(&mut pm, &sub, s2(2.8), &solid_a(pal.ink, 0.85));
            // one knot on the subsidiary
            fill_circle(&mut pm, s2(sxp + ssway * 0.5), s2(syp + sl * 0.5), s2(2.6), paint);
        }
        // tassel end: a small tuft of strokes
        let f = 1.0;
        let tx = cx + sway * f;
        let ty = cy + clen;
        for d in 0..5 {
            let a = -std::f32::consts::FRAC_PI_2 + (d as f32 - 2.0) * 0.26;
            line(&mut pm, s2(tx), s2(ty), s2(tx + a.sin() * 16.0), s2(ty + a.cos() * 16.0),
                 s2(2.2), paint);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 10. textile_twilled_basket — a round basket top view: the center start
//     as a tight coil, radial stakes, and concentric weavers woven over
//     and under the stakes (alternating per ring), a bold rim coil with
//     wrapping ticks; the outermost weaver dyed in accent.
// ---------------------------------------------------------------------------

fn twilled_basket(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let (cx, cy) = (300.0, 300.0);
    let rim = rng.uniform_f32(228.0, 252.0);
    let stakes = 12 + rng.below(5);
    let reed_dark = solid_a(darken(pal.ink, 0.8), 0.95);
    let reed_light = solid_a(lighten(pal.ink, pal.paper, 0.35), 0.9);
    let acc = solid_a(pal.accent, 0.95);
    // stakes radiate past the rim
    for i in 0..stakes {
        let a = TAU * i as f32 / stakes as f32 + rng.uniform_f32(-0.01, 0.01);
        let r0 = rim * 0.10;
        let r1 = rim * 1.05;
        line(&mut pm, s2(cx + a.cos() * r0), s2(cy + a.sin() * r0),
             s2(cx + a.cos() * r1), s2(cy + a.sin() * r1), s2(3.4), &reed_dark);
    }
    // center start: a tight 3-turn spiral
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for k in 0..=90 {
        let t = k as f32 / 90.0;
        let r = 4.0 + t * (rim * 0.085);
        let a = t * TAU * 3.0;
        pts.push((s2(cx + a.cos() * r), s2(cy + a.sin() * r)));
    }
    polyline(&mut pm, &pts, s2(5.5), &reed_light);
    // weavers: concentric rings, over-under alternating per ring
    let n_rings = 7 + rng.below(3);
    for ring in 0..n_rings {
        let rr = rim * 0.16 + (rim * 0.82) * ring as f32 / (n_rings - 1) as f32;
        let is_acc = ring == n_rings - 1;
        let paint = if is_acc {
            &acc
        } else if ring % 2 == 0 {
            &reed_light
        } else {
            &reed_dark
        };
        // the weaver runs over stakes where (i + ring) is even
        let segs = 150;
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for k in 0..=segs {
            let a = TAU * k as f32 / segs as f32;
            let stake_i = (a / (TAU / stakes as f32)).floor() as i32;
            let over = ((stake_i + ring as i32) % 2 + 2) % 2 == 0;
            let wob = rng.uniform_f32(-1.2, 1.2);
            let r_eff = if over { rr + wob } else { rr - 1.6 + wob };
            pts.push((s2(cx + a.cos() * r_eff), s2(cy + a.sin() * r_eff)));
            if k % 12 == 11 {
                if pts.len() > 2 {
                    polyline(&mut pm, &pts, s2(7.5), paint);
                }
                pts.clear();
            }
        }
        if pts.len() > 2 {
            polyline(&mut pm, &pts, s2(7.5), paint);
        }
    }
    // rim coil: two bold rings + wrapping ticks
    for k in 0..2 {
        stroke_circle(&mut pm, s2(cx), s2(cy), s2(rim + 6.0 + k as f32 * 9.0), s2(7.0),
                      if k == 0 { &reed_dark } else { &reed_light });
    }
    let mut a = 0.0f32;
    while a < TAU {
        let r = rim + 6.0;
        line(&mut pm, s2(cx + a.cos() * (r - 4.0)), s2(cy + a.sin() * (r - 4.0)),
             s2(cx + a.cos() * (r + 22.0)), s2(cy + a.sin() * (r + 22.0)), s2(2.0),
             &solid_a(darken(pal.ink, 0.7), 0.8));
        a += TAU / (26 + rng.below(10)) as f32;
    }
    pm
}

// ---------------------------------------------------------------------------
// 11. textile_macrame_knots — a plant-hanger curtain: a dowel with
//     lark's-head loops, square-knot chains (locking bars + crossing
//     wrap) in staggered lengths, a gathering ring, fringe with
//     overhand knots, and a few strung beads — two in accent.
// ---------------------------------------------------------------------------

/// one square knot: two locking bars with the crossing wrap between
fn square_knot(pm: &mut Pixmap, cx: f32, cy: f32, w: f32, paint: &tiny_skia::Paint) {
    // upper and lower locking bars
    line(pm, s2(cx - w / 2.0), s2(cy - 5.5), s2(cx + w / 2.0), s2(cy - 5.5), s2(3.0), paint);
    line(pm, s2(cx - w / 2.0), s2(cy + 5.5), s2(cx + w / 2.0), s2(cy + 5.5), s2(3.0), paint);
    // the crossing wrap
    line(pm, s2(cx - w / 2.0), s2(cy - 4.0), s2(cx + w / 2.0), s2(cy + 4.0), s2(2.6), paint);
    line(pm, s2(cx - w / 2.0), s2(cy + 4.0), s2(cx + w / 2.0), s2(cy - 4.0), s2(2.6), paint);
}

fn macrame_knots(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    // dowel
    let dy = rng.uniform_f32(84.0, 104.0);
    line(&mut pm, s2(56.0), s2(dy), s2(544.0), s2(dy), s2(9.0), &ink);
    for &(px, py) in &[(56.0, dy), (544.0, dy)] {
        line(&mut pm, s2(px), s2(py - 16.0), s2(px), s2(py + 2.0), s2(3.4), &ink);
        fill_circle(&mut pm, s2(px), s2(py - 18.0), s2(4.0), &ink);
    }
    let n_chains = 8 + rng.below(4);
    let xs: Vec<f32> = (0..n_chains)
        .map(|k| 96.0 + (ART - 192.0) * k as f32 / (n_chains - 1) as f32)
        .collect();
    // chain lengths: a shallow arc (longest mid) or inverse
    let mid_long = rng.bernoulli(0.5);
    let gather_y = rng.uniform_f32(430.0, 470.0);
    let acc_beads = rng.sample_indices(n_chains, 2);
    for (k, &cx) in xs.iter().enumerate() {
        // lark's head loop over the dowel
        let lp = quad_edge_points(s2(cx - 7.0), s2(dy - 14.0), s2(cx + 7.0), s2(dy - 14.0), -0.5, 10);
        polyline(&mut pm, &lp, s2(3.4), &ink);
        line(&mut pm, s2(cx), s2(dy - 12.0), s2(cx), s2(dy + 6.0), s2(3.0), &ink);
        // chain length
        let tm = (k as f32 / (n_chains - 1) as f32 - 0.5).abs();
        let length = if mid_long { 300.0 - tm * 180.0 } else { 150.0 + tm * 190.0 };
        let end_y = dy + 26.0 + length;
        // square-knot chain
        let kw = rng.uniform_f32(24.0, 30.0);
        let mut y = dy + 30.0;
        while y < end_y - 14.0 {
            square_knot(&mut pm, cx, y, kw, &ink);
            y += 24.0;
        }
        // working cords continue (outer pair)
        for d in [-1.0f32, 1.0] {
            let pts = quad_edge_points(s2(cx + d * kw * 0.34), s2(y - 12.0),
                                       s2(cx + d * kw * 0.34), s2(end_y + 34.0),
                                       d * rng.uniform_f32(0.05, 0.12), 8);
            polyline(&mut pm, &pts, s2(2.6), &solid_a(pal.ink, 0.85));
        }
        // overhand knot at the fringe tip
        fill_circle(&mut pm, s2(cx), s2(end_y + 40.0), s2(4.4), &ink);
        // fringe below the knot
        for d in 0..4 {
            let a = rng.uniform_f32(-0.5, 0.5);
            line(&mut pm, s2(cx + (d as f32 - 1.5) * 3.0), s2(end_y + 44.0),
                 s2(cx + (d as f32 - 1.5) * 3.0 + a * 14.0), s2(end_y + 72.0), s2(2.0),
                 &solid_a(pal.ink, 0.8));
        }
        // beads strung on two cords
        if acc_beads.contains(&k) {
            fill_circle(&mut pm, s2(cx), s2(dy + 60.0 + rng.uniform_f32(0.0, 40.0)), s2(6.0), &acc);
            stroke_circle(&mut pm, s2(cx), s2(dy + 60.0), s2(6.0), s2(1.4), &ink);
        }
    }
    // gathering ring where the longest cords meet + a final tassel
    let ring_y = gather_y + 40.0;
    stroke_circle(&mut pm, s2(300.0), s2(ring_y), s2(26.0), s2(6.0), &ink);
    for k in 0..n_chains {
        let cx = xs[k];
        // cords gather to the ring
        let pts = quad_edge_points(s2(cx), s2(dy + 150.0), s2(300.0 + (cx - 300.0) * 0.1),
                                   s2(ring_y - 12.0), rng.uniform_f32(-0.06, 0.06), 10);
        polyline(&mut pm, &pts, s2(2.2), &solid_a(pal.ink, 0.75));
    }
    // tassel below the ring
    for d in 0..7 {
        let a = (d as f32 - 3.0) * 0.16;
        line(&mut pm, s2(300.0), s2(ring_y + 20.0),
             s2(300.0 + a * 70.0), s2(ring_y + 78.0), s2(2.4), &ink);
    }
    fill_circle(&mut pm, s2(300.0), s2(ring_y + 20.0), s2(5.0), &ink);
    pm
}

// ---------------------------------------------------------------------------
// 12. textile_batik_crackle — stepped dye fields around a reserved paper
//     medallion: each zone one wash deeper, wobbly double resist lines
//     between zones, and fine crack veins everywhere the wax split —
//     the deeper tone seeping through as short wiggly strokes.
// ---------------------------------------------------------------------------

fn batik_crackle(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 40.0f32;
    let (cx, cy) = (300.0, 296.0);
    // nested zones: reserve disc + two wash rings + full field wash
    let z1 = rng.uniform_f32(84.0, 108.0); // reserve edge
    let z2 = rng.uniform_f32(158.0, 182.0);
    let z3 = rng.uniform_f32(232.0, 252.0);
    // washes (light ink on dark paper): deepest field, lighter rings inward
    fill_rect(&mut pm, s2(m), s2(m), s2(ART - 2.0 * m), s2(ART - 2.0 * m),
              &solid_a(pal.ink, 0.34));
    fill_circle(&mut pm, s2(cx), s2(cy), s2(z3), &solid_a(pal.ink, 0.24));
    fill_circle(&mut pm, s2(cx), s2(cy), s2(z2), &solid_a(pal.ink, 0.16));
    // resist lines: wobbly double rings between zones
    let vein = solid_a(pal.ink, 0.9);
    for &(r, w) in &[(z1, 1.6), (z2, 1.3), (z3, 1.3)] {
        for off in [0.0f32, 3.4] {
            let mut pts: Vec<(f32, f32)> = Vec::new();
            for k in 0..=96 {
                let t = TAU * k as f32 / 96.0;
                let wob = 1.0 + 0.035 * (5.0 * t + rng.uniform_f32(0.0, 6.0)).sin()
                    + 0.02 * (11.0 * t).sin();
                pts.push((s2(cx + (r + off) * wob * t.cos()),
                          s2(cy + (r + off) * wob * t.sin())));
            }
            polyline(&mut pm, &pts, s2(w), &vein);
        }
    }
    // crackle veins: short wiggly strokes, deeper tone (ink) seeping
    let nveins = 420 + rng.below(200);
    for _ in 0..nveins {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = rng.f64().sqrt() as f32 * z3 * 1.02;
        let x = cx + a.cos() * rr;
        let y = cy + a.sin() * rr * 0.98;
        if x < m + 6.0 || x > ART - m - 6.0 || y < m + 6.0 || y > ART - m - 6.0 {
            continue;
        }
        let dx0 = x - cx;
        let dy0 = y - cy;
        let dr = (dx0 * dx0 + dy0 * dy0).sqrt();
        if dr < z1 + 4.0 {
            continue; // keep the reserve clean
        }
        // wiggly vein: 2-3 short segments with direction drift
        let va = rng.uniform_f32(0.0, TAU);
        let l0 = rng.uniform_f32(6.0, 14.0);
        let (mut vx, mut vy) = (x, y);
        let (mut dx, mut dy) = (va.cos(), va.sin());
        for _ in 0..2 {
            let nx = vx + dx * l0;
            let ny = vy + dy * l0;
            line(&mut pm, s2(vx), s2(vy), s2(nx), s2(ny), s2(rng.uniform_f32(0.9, 1.6)),
                 &vein);
            vx = nx;
            vy = ny;
            let na = dy.atan2(dx) + rng.uniform_f32(-0.7, 0.7);
            dx = na.cos();
            dy = na.sin();
        }
    }
    // medallion: accent rosette in the reserve
    let acc = solid(pal.accent);
    for k in 0..8 {
        let a = TAU * k as f32 / 8.0;
        line(&mut pm, s2(cx + a.cos() * 8.0), s2(cy + a.sin() * 8.0),
             s2(cx + a.cos() * 30.0), s2(cy + a.sin() * 30.0), s2(2.6), &acc);
    }
    fill_circle(&mut pm, s2(cx), s2(cy), s2(9.0), &acc);
    // plate mark
    stroke_rect(&mut pm, s2(m), s2(m), s2(ART - 2.0 * m), s2(ART - 2.0 * m), s2(1.0),
                &solid_a(pal.ink, 0.5));
    pm
}

// ---------------------------------------------------------------------------
// 13. textile_ikat_bleed — pre-dyed warp threads: each thread reads the
//     motif through its own horizontal offset, so pattern edges feather
//     thread by thread; a faint weft grid binds the cloth; the diamond
//     cores pull in accent.
// ---------------------------------------------------------------------------

fn draw_thread_run(
    pm: &mut Pixmap,
    x: f32,
    _yx: f32,
    y0: f32,
    y1: f32,
    tone_i: usize,
    ladder: &[Rgb],
    wob_f: f32,
    wob_a: f32,
) {
    if y1 - y0 < 1.5 || tone_i >= ladder.len() {
        return;
    }
    let paint = solid_a(ladder[tone_i], 0.9);
    let steps = (((y1 - y0) / 8.0).ceil() as usize).clamp(2, 40);
    let pts: Vec<(f32, f32)> = (0..=steps)
        .map(|k| {
            let y = y0 + (y1 - y0) * k as f32 / steps as f32;
            (s2(x + (y * wob_f + wob_a).sin() * 1.1), s2(y))
        })
        .collect();
    polyline(pm, &pts, s2(2.6), &paint);
}

fn ikat_bleed(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 44.0f32;
    let cloth = ART - 2.0 * m;
    let pitch = rng.uniform_f32(3.3, 3.9);
    let n_thr = (cloth / pitch) as usize;
    let blur = rng.uniform_f32(9.0, 22.0);
    let period = rng.uniform_f32(90.0, 140.0);
    let x0 = m + (cloth - n_thr as f32 * pitch) / 2.0;
    // tone ladder for the motif bands (ikat chart)
    let ladder: Vec<Rgb> = vec![
        lerp(pal.ink, pal.paper, 0.30),
        lerp(pal.ink, pal.muted, 0.45),
        pal.muted,
        lerp(pal.muted, pal.paper, 0.45),
        pal.accent,
    ];
    // motif: nested diamonds centred on the plate
    let motif = |x: f32, y: f32| -> usize {
        let d = ((x - 300.0).abs() + (y - 300.0).abs()) % period;
        let core = ((x - 300.0).abs() + (y - 300.0).abs()) % (period * 2.0);
        if core < period * 0.16 {
            return 4; // accent core
        }
        if d < period * 0.30 {
            0
        } else if d < period * 0.55 {
            1
        } else if d < period * 0.78 {
            2
        } else {
            3
        }
    };
    for i in 0..n_thr {
        // per-thread bleed offset (constant down the thread)
        let g1 = rng.f64() - 0.5;
        let g2 = rng.f64() - 0.5;
        let g3 = rng.f64() - 0.5;
        let off = (g1 + g2 + g3) / 1.5 * blur as f64; // ~gaussian
        let x = x0 + i as f32 * pitch + pitch / 2.0;
        let wob_f = rng.uniform_f32(0.15, 0.5);
        let wob_a = rng.uniform_f32(0.0, TAU);
        // walk down the thread, accumulating same-tone runs
        let mut run: Option<(usize, f32, f32)> = None; // tone, y0, y1
        let mut y = m;
        while y < ART - m {
            let yx = x + (y * wob_f + wob_a).sin() * 1.1;
            let t = motif(x + off as f32, y);
            match run {
                Some((rt, y0, _)) if rt == t => run = Some((rt, y0, y)),
                Some((rt, y0, y1)) => {
                    draw_thread_run(&mut pm, x, yx, y0, y1, rt, &ladder, wob_f, wob_a);
                    run = Some((t, y, y));
                }
                None => run = Some((t, y, y)),
            }
            y += 3.6;
        }
        if let Some((rt, y0, y1)) = run {
            draw_thread_run(&mut pm, x, x, y0, y1, rt, &ladder, 0.0, 0.0);
        }
    }
    // weft grid: faint horizontal binding lines
    let weft = solid_a(pal.ink, 0.14);
    let mut y = m + pitch;
    while y < ART - m {
        line(&mut pm, s2(x0), s2(y), s2(x0 + n_thr as f32 * pitch), s2(y), s2(0.9), &weft);
        y += rng.uniform_f32(4.5, 6.5);
    }
    // selvedge
    let cord = solid_a(darken(pal.ink, 0.8), 0.85);
    line(&mut pm, s2(x0 - 3.0), s2(m), s2(x0 - 3.0), s2(ART - m), s2(3.6), &cord);
    line(&mut pm, s2(x0 + n_thr as f32 * pitch + 3.0), s2(m),
         s2(x0 + n_thr as f32 * pitch + 3.0), s2(ART - m), s2(3.6), &cord);
    pm
}

// ---------------------------------------------------------------------------
// 14. textile_crazy_quilt — irregular velvet shards (scanline-filled tone
//     buckets), every seam closed with a feather stitch, embroidered
//     motifs (spider-web roses, fans, crescents) on the biggest shards,
//     one shard fussy-cut in accent.
// ---------------------------------------------------------------------------

/// clip a polygon against a half-plane (Sutherland-Hodgman)
fn clip_half(
    poly: &[(f32, f32)],
    a: (f32, f32),
    n: (f32, f32),
    keep_pos: bool,
) -> Vec<(f32, f32)> {
    let side = |p: (f32, f32)| -> f32 { (p.0 - a.0) * n.0 + (p.1 - a.1) * n.1 };
    let want = |v: f32| -> bool {
        if keep_pos {
            v >= 0.0
        } else {
            v <= 0.0
        }
    };
    let mut out = Vec::new();
    let m = poly.len();
    if m == 0 {
        return out;
    }
    for i in 0..m {
        let p = poly[i];
        let q = poly[(i + 1) % m];
        let sp = side(p);
        let sq = side(q);
        if want(sp) {
            out.push(p);
        }
        if want(sp) != want(sq) {
            let t = sp / (sp - sq);
            out.push((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
        }
    }
    out
}

fn poly_area(poly: &[(f32, f32)]) -> f32 {
    let mut a = 0.0f32;
    let m = poly.len();
    for i in 0..m {
        let p = poly[i];
        let q = poly[(i + 1) % m];
        a += p.0 * q.1 - q.0 * p.1;
    }
    a.abs() / 2.0
}

fn poly_centroid(poly: &[(f32, f32)]) -> (f32, f32) {
    let mut sx = 0.0;
    let mut sy = 0.0;
    for &(x, y) in poly {
        sx += x;
        sy += y;
    }
    let n = poly.len().max(1) as f32;
    (sx / n, sy / n)
}

/// scanline-rasterize a polygon into a coverage bitmap (res x res px)
fn rasterize_poly_val(
    cov: &mut [u8],
    res: usize,
    ox: f32,
    oy: f32,
    scale: f32,
    poly: &[(f32, f32)],
    fill_v: u8,
) {
    let m = poly.len();
    if m < 3 {
        return;
    }
    // bbox in px
    let mut miny = f32::MAX;
    let mut maxy = f32::MIN;
    for &(_, y) in poly {
        miny = miny.min(y);
        maxy = maxy.max(y);
    }
    let y0px = (((miny - oy) * scale).floor() as usize).clamp(0, res.saturating_sub(1));
    let y1px = (((maxy - oy) * scale).ceil() as usize).clamp(0, res);
    for py in y0px..y1px {
        let ly = oy + (py as f32 + 0.5) / scale;
        let mut xs: Vec<f32> = Vec::new();
        for i in 0..m {
            let p = poly[i];
            let q = poly[(i + 1) % m];
            if (p.1 <= ly && q.1 > ly) || (q.1 <= ly && p.1 > ly) {
                let t = (ly - p.1) / (q.1 - p.1);
                xs.push(p.0 + (q.0 - p.0) * t);
            }
        }
        if xs.len() < 2 {
            continue;
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let row = py * res;
        let mut k = 0;
        while k + 1 < xs.len() {
            let xa = (((xs[k] - ox) * scale) as usize).clamp(0, res.saturating_sub(1));
            let xb = (((xs[k + 1] - ox) * scale) as usize).clamp(0, res.saturating_sub(1));
            for px in xa..=xb {
                cov[row + px] = fill_v;
            }
            k += 2;
        }
    }
}

fn crazy_quilt(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 42.0f32;
    let plate = ART - 2.0 * m;
    // shard partition by random chords
    let target = 13 + rng.below(8);
    let mut shards: Vec<Vec<(f32, f32)>> = vec![vec![
        (m, m),
        (ART - m, m),
        (ART - m, ART - m),
        (m, ART - m),
    ]];
    let mut guard = 0;
    while shards.len() < target && guard < 200 {
        guard += 1;
        // split the largest shard
        let mut bi = 0;
        let mut ba = 0.0;
        for (i, sh) in shards.iter().enumerate() {
            let a = poly_area(sh);
            if a > ba {
                ba = a;
                bi = i;
            }
        }
        if ba < 9000.0 {
            break;
        }
        let shard = shards.remove(bi);
        let (mut cxx, mut cyy) = poly_centroid(&shard);
        cxx += rng.uniform_f32(-40.0, 40.0);
        cyy += rng.uniform_f32(-40.0, 40.0);
        let ang = rng.uniform_f32(0.0, TAU);
        let a = (cxx, cyy);
        let n = (ang.cos(), ang.sin());
        let h1 = clip_half(&shard, a, n, true);
        let h2 = clip_half(&shard, a, n, false);
        if h1.len() >= 3 && h2.len() >= 3 {
            shards.push(h1);
            shards.push(h2);
        } else {
            shards.push(shard);
        }
    }
    // velvet tone buckets
    let tones: Vec<Rgb> = vec![
        darken(pal.ink, 0.92),
        lerp(pal.ink, pal.muted, 0.35),
        lerp(pal.ink, pal.muted, 0.62),
        lerp(pal.muted, pal.paper, 0.42),
        pal.accent,
    ];
    let acc_shard = rng.below(shards.len());
    let bucket_of: Vec<usize> = shards
        .iter()
        .enumerate()
        .map(|(i, _)| {
            if i == acc_shard {
                4
            } else {
                rng.below(4)
            }
        })
        .collect();
    // rasterize each tone bucket into its own coverage buffer
    let res = 1056usize;
    let ox = s2(m);
    let scale = res as f32 / s2(plate);
    let mut covs: Vec<Vec<u8>> = (0..5).map(|_| vec![0u8; res * res]).collect();
    for (i, sh) in shards.iter().enumerate() {
        // velvet fill: coverage slightly translucent (the sheen of pile)
        let fill_v: u8 = if bucket_of[i] == 4 { 225 } else { 232 };
        rasterize_poly_val(&mut covs[bucket_of[i]], res, ox, ox, scale, sh, fill_v);
    }
    for (b, cov) in covs.iter().enumerate() {
        crate::canvas::blit_coverage(&mut pm, cov, res, res, ox as i32, ox as i32, tones[b]);
    }
    // seams: hairline + feather stitch along every shard edge
    let seam = solid_a(darken(pal.ink, 0.7), 0.85);
    let feather = solid(pal.ink);
    let acc_seam = solid(pal.accent);
    for (i, sh) in shards.iter().enumerate() {
        let stitch = if i == acc_shard { &acc_seam } else { &feather };
        let mm = sh.len();
        for e in 0..mm {
            let p = sh[e];
            let q = sh[(e + 1) % mm];
            let el = ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt();
            if el < 6.0 {
                continue;
            }
            line(&mut pm, s2(p.0), s2(p.1), s2(q.0), s2(q.1), s2(1.1), &seam);
            // feather stitch: alternating ticks off the seam
            let ux = (q.0 - p.0) / el;
            let uy = (q.1 - p.1) / el;
            let (nx, ny) = (-uy, ux);
            let n_ticks = (el / 7.0) as usize;
            for t in 0..n_ticks {
                let tt = (t as f32 + 0.5) / n_ticks.max(1) as f32;
                let sx = p.0 + ux * el * tt;
                let sy = p.1 + uy * el * tt;
                let side = if t % 2 == 0 { 1.0 } else { -1.0 };
                let fwd = rng.uniform_f32(2.0, 5.0);
                let out = rng.uniform_f32(4.5, 7.0);
                line(&mut pm, s2(sx - ux * fwd), s2(sy - uy * fwd),
                     s2(sx + nx * out * side), s2(sy + ny * out * side), s2(1.3), stitch);
            }
        }
    }
    // embroidered motifs on the four biggest shards
    let mut order: Vec<usize> = (0..shards.len()).collect();
    order.sort_by(|&a, &b| {
        poly_area(&shards[b]).partial_cmp(&poly_area(&shards[a])).unwrap_or(std::cmp::Ordering::Equal)
    });
    for (mi, &si) in order.iter().take(4).enumerate() {
        let (cxx, cyy) = poly_centroid(&shards[si]);
        let paint = if si == acc_shard { &acc_seam } else { &feather };
        if mi % 2 == 0 {
            // spider-web rose: spokes + wrap rings
            for k in 0..8 {
                let a = TAU * k as f32 / 8.0;
                line(&mut pm, s2(cxx), s2(cyy), s2(cxx + a.cos() * 13.0), s2(cyy + a.sin() * 13.0),
                     s2(1.3), paint);
            }
            for rr in [6.0f32, 10.5] {
                stroke_circle(&mut pm, s2(cxx), s2(cyy), s2(rr), s2(1.2), paint);
            }
            fill_circle(&mut pm, s2(cxx), s2(cyy), s2(2.2), paint);
        } else {
            // fan: radiating stitches inside an arc
            for k in 0..7 {
                let a = -std::f32::consts::PI + std::f32::consts::PI * k as f32 / 6.0;
                line(&mut pm, s2(cxx), s2(cyy), s2(cxx + a.cos() * 15.0), s2(cyy + a.sin() * 15.0),
                     s2(1.3), paint);
            }
            stroke_circle(&mut pm, s2(cxx), s2(cyy), s2(11.0), s2(1.1), paint);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 15. textile_bobbin_lace — a diagonal ground net carrying a braided
//     wreath and an inner S-scroll (double braid lines with plaiting
//     ticks), gilt spiders at the crossings, picot loops on the outer
//     edge.
// ---------------------------------------------------------------------------

/// draw a plaited braid along sampled points: two edge lines + cross ticks
fn lace_braid(pm: &mut Pixmap, pts: &[(f32, f32)], w: f32, paint: &tiny_skia::Paint) {
    if pts.len() < 3 {
        return;
    }
    // edge polylines offset perpendicular
    let mut left: Vec<(f32, f32)> = Vec::new();
    let mut right: Vec<(f32, f32)> = Vec::new();
    for i in 0..pts.len() {
        let (px, py) = pts[i];
        let (qx, qy) = if i + 1 < pts.len() { pts[i + 1] } else { pts[i - 1] };
        let dx = qx - px;
        let dy = qy - py;
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (nx, ny) = (-dy / l, dx / l);
        left.push((s2(px + nx * w), s2(py + ny * w)));
        right.push((s2(px - nx * w), s2(py - ny * w)));
    }
    polyline(pm, &left, s2(1.8), paint);
    polyline(pm, &right, s2(1.8), paint);
    // plaiting ticks between the edges
    for i in 0..pts.len() - 1 {
        if i % 2 != 0 {
            continue;
        }
        line(pm, left[i].0, left[i].1, right[i + 1].0, right[i + 1].1, s2(1.4), paint);
        line(pm, right[i].0, right[i].1, left[i + 1].0, left[i + 1].1, s2(1.4), paint);
    }
}

/// a lace spider: radial spokes + wrapped rings
fn lace_spider(pm: &mut Pixmap, x: f32, y: f32, r: f32, paint: &tiny_skia::Paint) {
    for k in 0..8 {
        let a = TAU * k as f32 / 8.0;
        line(pm, s2(x), s2(y), s2(x + a.cos() * r), s2(y + a.sin() * r), s2(1.2), paint);
    }
    for rr in [r * 0.45, r * 0.75] {
        stroke_circle(pm, s2(x), s2(y), s2(rr), s2(1.1), paint);
    }
    fill_circle(pm, s2(x), s2(y), s2(1.6), paint);
}

fn bobbin_lace(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 38.0f32;
    // ground net: two diagonal line families
    let net = solid_a(pal.ink, 0.30);
    let step = rng.uniform_f32(17.0, 23.0);
    let span = ART - 2.0 * m;
    let diag = (span * 1.45) as usize;
    let mut d = -(diag as f32) * 0.5;
    while d < (diag as f32) * 0.5 {
        let base = m + d;
        line(&mut pm, s2(base), s2(m), s2(base + span), s2(m + span), s2(0.8), &net);
        line(&mut pm, s2(base), s2(m), s2(base - span), s2(m + span), s2(0.8), &net);
        d += step;
    }
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    // wreath braid
    let (cx, cy) = (300.0, 300.0);
    let rw = rng.uniform_f32(172.0, 196.0);
    let wreath: Vec<(f32, f32)> = (0..=80)
        .map(|k| {
            let t = TAU * k as f32 / 80.0;
            (cx + rw * t.cos(), cy + rw * t.sin())
        })
        .collect();
    lace_braid(&mut pm, &wreath, 7.5, &ink);
    // picot loops on the outer edge
    let mut k = 0;
    while k < 80 {
        let t = TAU * k as f32 / 80.0;
        let px = cx + (rw + 11.0) * t.cos();
        let py = cy + (rw + 11.0) * t.sin();
        stroke_circle(&mut pm, s2(px), s2(py), s2(3.2), s2(1.2), &ink);
        k += 4 + rng.below(2) as i32 as usize * 0 + rng.below(2);
    }
    // inner S-scroll braid
    let sa = rng.uniform_f32(0.22, 0.34);
    let scroll: Vec<(f32, f32)> = (0..=40)
        .map(|k| {
            let t = -1.0 + 2.0 * k as f32 / 40.0;
            (cx + t * rw * 0.62, cy + (sa * t * rw).sin() * rw * 0.30)
        })
        .collect();
    lace_braid(&mut pm, &scroll, 6.5, &ink);
    // spiders at wreath-scroll crossings and on the wreath
    lace_spider(&mut pm, cx, cy, 15.0, &acc);
    lace_spider(&mut pm, cx - rw * 0.62, cy + (sa * -1.0 * rw).sin() * rw * 0.30, 9.0, &ink);
    lace_spider(&mut pm, cx + rw * 0.62, cy + (sa * rw).sin() * rw * 0.30, 9.0, &ink);
    lace_spider(&mut pm, cx, cy - rw * 0.55, 8.0, &ink);
    lace_spider(&mut pm, cx, cy + rw * 0.55, 8.0, &ink);
    pm
}

// ---------------------------------------------------------------------------
// 16. textile_kilim — a flat-woven panel: guard bands of fine stripes and
//     tick rows frame a field of stepped diamonds (nested staircase
//     rectangles with slit gaps), ram's-horn curls at the tips, small
//     stepped motifs between the large guls.
// ---------------------------------------------------------------------------

/// stepped diamond as stacked rects (slit-weave paper gaps between steps)
fn stepped_diamond(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    hw: f32,
    hh: f32,
    sh: f32,
    paint: &tiny_skia::Paint,
) {
    let mut y = -hh;
    while y < hh - 0.5 {
        let t = 1.0 - (y + sh / 2.0).abs() / hh;
        let w = hw * t * 2.0;
        if w > 1.5 {
            fill_rect(pm, s2(cx - w / 2.0 + 0.5), s2(cy + y + 0.5), s2(w - 1.0), s2(sh - 1.0),
                      paint);
        }
        y += sh;
    }
}

/// ram's horn: two hooked spiral curls at a tip
fn rams_horn(pm: &mut Pixmap, x: f32, y: f32, s: f32, paint: &tiny_skia::Paint) {
    for k in 0..2 {
        let rr = s * (1.0 - k as f32 * 0.45);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for i in 0..=14 {
            let a = -std::f32::consts::PI * 0.5 + std::f32::consts::PI * 1.25 * i as f32 / 14.0;
            pts.push((s2(x + a.cos() * rr), s2(y + a.sin() * rr * 0.8)));
        }
        polyline(pm, &pts, s2(1.6), paint);
    }
}

fn kilim(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 46.0f32;
    let band_top = m + 34.0;
    let band_bot = ART - m - 34.0;
    // guard bands: fine stripes + tick rows
    let g1 = solid_a(pal.ink, 0.85);
    let g2 = solid_a(pal.muted, 0.7);
    for (yy, paint) in &[(band_top - 26.0, &g1), (band_top - 19.0, &g2),
                          (band_top - 12.0, &g1), (band_bot + 12.0, &g1),
                          (band_bot + 19.0, &g2), (band_bot + 26.0, &g1)] {
        line(&mut pm, s2(m), s2(*yy), s2(ART - m), s2(*yy), s2(3.4), paint);
    }
    for yy in &[band_top - 7.0, band_bot + 7.0] {
        let mut x = m;
        while x < ART - m {
            line(&mut pm, s2(x), s2(*yy - 2.5), s2(x + 5.0), s2(*yy + 2.5), s2(2.4), &g2);
            x += 11.0;
        }
    }
    // stepped guls (nested diamonds) with ram's horns
    let tones = [
        solid_a(pal.ink, 0.88),
        solid_a(pal.muted, 0.8),
        solid_a(lerp(pal.ink, pal.muted, 0.5), 0.85),
    ];
    let acc = solid_a(pal.accent, 0.9);
    let sh = rng.uniform_f32(11.0, 15.0);
    let n_gul = 2 + rng.below(2);
    let field_w = ART - 2.0 * m - 60.0;
    for g in 0..n_gul {
        let cx = m + 30.0 + field_w * (g as f32 + 0.5) / n_gul as f32;
        let cy = (band_top + band_bot) / 2.0;
        let hh = rng.uniform_f32(140.0, 168.0);
        let hw = hh * rng.uniform_f32(0.62, 0.74);
        stepped_diamond(&mut pm, cx, cy, hw, hh, sh, &tones[0]);
        stepped_diamond(&mut pm, cx, cy, hw * 0.66, hh * 0.66, sh, &tones[1]);
        stepped_diamond(&mut pm, cx, cy, hw * 0.34, hh * 0.34, sh, &acc);
        rams_horn(&mut pm, cx - hw - 9.0, cy, 11.0, &tones[0]);
        rams_horn(&mut pm, cx + hw + 9.0, cy, 11.0, &tones[0]);
    }
    // small stepped motifs between and beside the guls
    let n_sm = 4 + rng.below(4);
    for k in 0..n_sm {
        let sx = m + 22.0 + (ART - 2.0 * m - 44.0) * k as f32 / (n_sm - 1) as f32;
        let sy = if k % 2 == 0 { band_top + 44.0 } else { band_bot - 44.0 };
        let tone = &tones[k % tones.len()];
        // small stepped S / zigzag stack
        for r in 0..3 {
            let w = 16.0 - (r as f32 - 1.0).abs() * 8.0;
            fill_rect(&mut pm, s2(sx - w / 2.0 + (r as f32 % 2.0) * 5.0 - 2.5),
                      s2(sy + r as f32 * 9.0), s2(w), s2(8.0), tone);
        }
    }
    // side borders: running tick columns at left/right field edges
    for x in &[m + 9.0, ART - m - 9.0] {
        let mut y = band_top;
        while y < band_bot {
            line(&mut pm, s2(*x - 3.0), s2(y), s2(*x + 3.0), s2(y + 5.0), s2(2.0), &g2);
            y += 12.0;
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 17. textile_honeycomb_smock — a gathering field: offset rows of
//     honeycomb knots joined by diagonal stitch pairs, faint pleat lines
//     swaying between knot columns, and cable rows stitched at top and
//     bottom.
// ---------------------------------------------------------------------------

/// a smocking cable row: alternating interlocking diagonal stitches
fn cable_row(pm: &mut Pixmap, cy: f32, m: f32, paint: &tiny_skia::Paint) {
    let mut x = m;
    let mut up = true;
    while x < ART - m {
        let dy = if up { -4.5 } else { 4.5 };
        line(pm, s2(x), s2(cy), s2(x + 9.0), s2(cy + dy), s2(2.6), paint);
        line(pm, s2(x + 4.5), s2(cy + dy * 0.4), s2(x + 13.5), s2(cy - dy * 0.6),
             s2(2.2), paint);
        up = !up;
        x += 13.5;
    }
}

fn honeycomb_smock(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 46.0f32;
    let pitch = rng.uniform_f32(26.0, 31.0);
    let rows = ((ART - 2.0 * m) / (pitch * 0.87)) as usize;
    let cols = ((ART - 2.0 * m) / pitch) as usize;
    let x0 = m + (ART - 2.0 * m - cols as f32 * pitch) / 2.0;
    let y0 = m + 26.0;
    let ink = solid(pal.ink);
    let stitch = solid_a(pal.ink, 0.7);
    let acc = solid(pal.accent);
    let knots: Vec<Vec<(f32, f32)>> = (0..rows)
        .map(|j| {
            (0..cols)
                .map(|i| {
                    let x = x0 + i as f32 * pitch + pitch / 2.0
                        + (j % 2) as f32 * pitch / 2.0;
                    let y = y0 + j as f32 * pitch * 0.87;
                    (x, y)
                })
                .collect()
        })
        .collect();
    // diagonal stitch pairs join each knot to the two below
    for j in 0..rows.saturating_sub(1) {
        for i in 0..cols {
            let (x, y) = knots[j][i];
            let a = (j + 1) % 2;
            let i0: isize = if a == 1 { i as isize } else { i as isize - 1 };
            let i1: isize = if a == 1 { i as isize + 1 } else { i as isize };
            for &di in &[i0, i1] {
                if di < 0 || di as usize >= cols {
                    continue;
                }
                let (tx, ty) = knots[j + 1][di as usize];
                // stitch slightly bowed
                let pts = quad_edge_points(s2(x), s2(y), s2(tx), s2(ty), 0.12, 6);
                polyline(&mut pm, &pts, s2(1.7), &stitch);
            }
        }
    }
    // the knots themselves
    for j in 0..rows {
        for i in 0..cols {
            let (x, y) = knots[j][i];
            let acc_knot = j == rows / 2 && i == cols / 2;
            let paint = if acc_knot { &acc } else { &ink };
            fill_circle(&mut pm, s2(x), s2(y), s2(rng.uniform_f32(2.4, 3.4)), paint);
        }
    }
    // pleat lines: faint vertical sways between knot columns
    let pleat = solid_a(pal.ink, 0.22);
    for i in 0..cols {
        let xg = x0 + i as f32 * pitch;
        let phase = rng.uniform_f32(0.0, TAU);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for j in 0..rows {
            let y = y0 + j as f32 * pitch * 0.87;
            pts.push((s2(xg + (y * 0.04 + phase).sin() * 2.6), s2(y)));
        }
        polyline(&mut pm, &pts, s2(1.0), &pleat);
    }
    // cable rows at top and bottom
    cable_row(&mut pm, m + 8.0, m, &ink);
    cable_row(&mut pm, ART - m - 8.0, m, &acc);
    pm
}

// ---------------------------------------------------------------------------
// 18. textile_tufted — a pile field on a jittered grid: tuft length and
//     tone follow a ring motif (long deep pile between sculpted channels),
//     the border channel is clipped low, a few yarn flecks in accent.
// ---------------------------------------------------------------------------

fn tufted(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 44.0f32;
    let pitch = rng.uniform_f32(9.0, 10.5);
    let (cx, cy) = (300.0, 300.0);
    let ring_sp = rng.uniform_f32(72.0, 96.0);
    let ladder: Vec<Rgb> = vec![
        darken(pal.ink, 0.85),
        pal.ink,
        lerp(pal.ink, pal.muted, 0.4),
        lerp(pal.ink, pal.muted, 0.7),
        lerp(pal.muted, pal.paper, 0.35),
    ];
    let acc = solid(pal.accent);
    let n = ((ART - 2.0 * m) / pitch) as usize;
    for jj in 0..n {
        for ii in 0..n {
            let x = m + ii as f32 * pitch + pitch / 2.0 + rng.uniform_f32(-1.4, 1.4);
            let y = m + jj as f32 * pitch + pitch / 2.0 + rng.uniform_f32(-1.4, 1.4);
            let dx = x - cx;
            let dy = y - cy;
            let r = (dx * dx + dy * dy).sqrt();
            // phase within the ring: 0 = sculpted channel, 1 = full pile
            let ph = (r / ring_sp).fract();
            let d_near = (ph - 0.0).abs().min((1.0 - ph).abs());
            let pile = (1.0 - (-d_near * d_near / 0.02).exp()).clamp(0.18, 1.0);
            // border channel
            let bx = (x - m).min(ART - m - x);
            let by = (y - m).min(ART - m - y);
            let bmin = bx.min(by);
            let border = (-((bmin - 16.0) * (bmin - 16.0)) / 60.0).exp();
            let pile = pile * (1.0 - border * 0.75);
            let len = 3.2 + 5.4 * pile;
            let tone_i = (pile * ladder.len() as f32 * 0.999) as usize;
            let tone_i = tone_i.min(ladder.len() - 1);
            let paint = if rng.bernoulli(0.022) {
                &acc
            } else {
                &solid_a(ladder[tone_i], 0.75 + 0.2 * pile)
            };
            let ang = std::f32::consts::FRAC_PI_2 + rng.uniform_f32(-0.35, 0.35);
            line(&mut pm, s2(x - ang.cos() * len * 0.5), s2(y - ang.sin() * len * 0.5),
                 s2(x + ang.cos() * len * 0.5), s2(y + ang.sin() * len * 0.5),
                 s2(2.0 + 1.1 * pile), paint);
            // cut pile: an extra fuzz tick on the tallest tufts
            if pile > 0.75 && rng.bernoulli(0.5) {
                let a2 = rng.uniform_f32(0.0, TAU);
                line(&mut pm, s2(x), s2(y - len * 0.4), s2(x + a2.cos() * 3.2),
                     s2(y - len * 0.4 + a2.sin() * 3.2), s2(1.4), paint);
            }
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 19. textile_loom_draft — the weaver's worksheet: tie-up grid (accent
//     crosses), threading plan with heddle dots and the draw line,
//     treadling ladder, and the computed drawdown weave. Divider rules,
//     tick rows, a frame.
// ---------------------------------------------------------------------------

/// hairline frame around a draft region
fn draft_frame(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, soft: &tiny_skia::Paint) {
    stroke_rect(pm, s2(x), s2(y), s2(w), s2(h), s2(1.1), soft);
}

fn loom_draft(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let soft = solid_a(pal.ink, 0.55);
    let acc = solid(pal.accent);
    let m = 44.0f32;
    let shafts = 4 + rng.below(3); // 4..6
    let treadles = 4 + rng.below(3);
    let n_warp = 24 + rng.below(10);
    let n_picks = 18 + rng.below(10);
    let g_cell = 12.0f32;
    let tu_size = shafts as f32 * g_cell; // tie-up block
    let gap = 22.0f32;
    // regions: tie-up TL, threading TR, treadling BL, drawdown BR
    let tu = (m, m);
    let th0 = (m + tu_size + gap, m);
    let tr0 = (m, m + tu_size + gap);
    let dd0 = (m + tu_size + gap, m + tu_size + gap);
    // tie-up: which shafts lift on which treadles
    let mut tieup = vec![false; (shafts * treadles) as usize];
    for s in 0..shafts {
        for t in 0..treadles {
            tieup[s as usize * treadles as usize + t as usize] =
                rng.bernoulli(0.45) || (s + t) % 4 == 0;
        }
    }
    draft_frame(&mut pm, tu.0, tu.1, tu_size, tu_size, &soft);
    for s in 0..shafts {
        for t in 0..treadles {
            if !(tieup[s as usize * treadles as usize + t as usize]) {
                continue;
            }
            let x = tu.0 + t as f32 * g_cell + g_cell / 2.0;
            let y = tu.1 + (shafts - 1 - s) as f32 * g_cell + g_cell / 2.0;
            line(&mut pm, s2(x - 3.4), s2(y - 3.4), s2(x + 3.4), s2(y + 3.4), s2(1.7), &acc);
            line(&mut pm, s2(x - 3.4), s2(y + 3.4), s2(x + 3.4), s2(y - 3.4), s2(1.7), &acc);
        }
    }
    // shaft grid in the tie-up
    for s in 0..=shafts {
        let y = tu.1 + s as f32 * g_cell;
        line(&mut pm, s2(tu.0), s2(y), s2(tu.0 + tu_size), s2(y), s2(0.7), &soft);
    }
    for t in 0..=treadles {
        let x = tu.0 + t as f32 * g_cell;
        line(&mut pm, s2(x), s2(tu.1), s2(x), s2(tu.1 + tu_size), s2(0.7), &soft);
    }
    // threading: point twill draw (zigzag across shafts)
    let shaft_of = |i: usize| -> usize {
        let per = 2 * shafts - 2;
        let p = i % per;
        if p < shafts {
            p
        } else {
            per - p
        }
    };
    let th_w = n_warp as f32 * g_cell;
    let th_h = shafts as f32 * g_cell;
    draft_frame(&mut pm, th0.0, th0.1, th_w, th_h, &soft);
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..n_warp {
        let s = shaft_of(i);
        let x = th0.0 + i as f32 * g_cell + g_cell / 2.0;
        let y = th0.1 + (shafts - 1 - s) as f32 * g_cell + g_cell / 2.0;
        fill_circle(&mut pm, s2(x), s2(y), s2(2.8), &ink); // heddle
        if let Some((px, py)) = prev {
            line(&mut pm, s2(px), s2(py), s2(x), s2(y), s2(0.8), &soft); // the draw line
        }
        prev = Some((x, y));
    }
    for s in 0..=shafts {
        let y = th0.1 + s as f32 * g_cell;
        line(&mut pm, s2(th0.0), s2(y), s2(th0.0 + th_w), s2(y), s2(0.7), &soft);
    }
    // treadling: same zigzag over picks
    let tr_w = treadles as f32 * g_cell;
    let tr_h = n_picks as f32 * g_cell;
    draft_frame(&mut pm, tr0.0, tr0.1, tr_w, tr_h, &soft);
    for t in 0..n_picks {
        let tr = shaft_of(t + 1) % treadles;
        let y = tr0.1 + t as f32 * g_cell + g_cell / 2.0;
        let x = tr0.0 + tr as f32 * g_cell + g_cell / 2.0;
        fill_circle(&mut pm, s2(x), s2(y), s2(2.6), &ink);
    }
    // drawdown: pick t lifts shafts tied to treadle tr(t); warp i shows if
    // its shaft is lifted, else the pick covers
    let dd_w = n_warp as f32 * g_cell;
    let dd_h = n_picks as f32 * g_cell;
    draft_frame(&mut pm, dd0.0, dd0.1, dd_w, dd_h, &soft);
    let fill = solid_a(pal.ink, 0.8);
    for t in 0..n_picks {
        let tr = shaft_of(t + 1) % treadles;
        for i in 0..n_warp {
            let s = shaft_of(i);
            let lifted = tieup[s as usize * treadles as usize + tr as usize];
            let x = dd0.0 + i as f32 * g_cell;
            let y = dd0.1 + t as f32 * g_cell;
            if lifted {
                // warp lifted: the warp thread shows (vertical tick)
                line(&mut pm, s2(x + g_cell / 2.0), s2(y + 1.0), s2(x + g_cell / 2.0),
                     s2(y + g_cell - 1.0), s2(1.6), &soft);
            } else {
                // pick covers: weft shows (horizontal run)
                fill_rect(&mut pm, s2(x + 1.0), s2(y + g_cell * 0.28), s2(g_cell - 2.0),
                          s2(g_cell * 0.44), &fill);
            }
        }
    }
    // dividers + outer frame + tick rows
    let div = solid(pal.ink);
    line(&mut pm, s2(m + tu_size + gap / 2.0), s2(m - 6.0),
         s2(m + tu_size + gap / 2.0), s2(ART - m + 6.0), s2(1.6), &div);
    line(&mut pm, s2(m - 6.0), s2(m + tu_size + gap / 2.0),
         s2(ART - m + 6.0), s2(m + tu_size + gap / 2.0), s2(1.6), &div);
    stroke_rect(&mut pm, s2(m - 10.0), s2(m - 10.0), s2(ART - 2.0 * m + 20.0),
                s2(ART - 2.0 * m + 20.0), s2(1.4), &div);
    let mut x = th0.0;
    while x < th0.0 + th_w {
        line(&mut pm, s2(x), s2(m - 6.0), s2(x), s2(m - 2.0), s2(0.9), &soft);
        x += g_cell * 4.0;
    }
    let mut y = dd0.1;
    while y < dd0.1 + dd_h {
        line(&mut pm, s2(ART - m + 2.0), s2(y), s2(ART - m + 6.0), s2(y), s2(0.9), &soft);
        y += g_cell * 4.0;
    }
    pm
}

// ---------------------------------------------------------------------------
// 20. textile_bargello — flame stitching: every column of canvas carries a
//     stack of upright stitches; the baseline of each column follows a
//     quantized flame curve and the colour run steps with depth, so the
//     flame reads across the cloth. Canvas holes stay paper-thin gaps.
// ---------------------------------------------------------------------------

fn bargello(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 44.0f32;
    let col_w = rng.uniform_f32(11.0, 13.5);
    let st_h = col_w * rng.uniform_f32(1.05, 1.3);
    let cols = ((ART - 2.0 * m) / col_w) as usize;
    let x0 = m + (ART - 2.0 * m - cols as f32 * col_w) / 2.0;
    // colour run ladder
    let ladder: Vec<Rgb> = vec![
        darken(pal.ink, 0.9),
        pal.ink,
        lerp(pal.ink, pal.muted, 0.35),
        lerp(pal.ink, pal.muted, 0.65),
        lerp(pal.muted, pal.paper, 0.35),
        pal.accent,
    ];
    let nl = ladder.len();
    // flame parameters
    let amp = rng.uniform_f32(2.2, 3.6); // in stitches
    let per = rng.uniform_f32(7.0, 11.0); // columns per flame period
    let phase = rng.uniform_f32(0.0, TAU);
    let n_st = ((ART - 2.0 * m) / st_h) as usize + 4;
    for c in 0..cols {
        let x = x0 + c as f32 * col_w;
        // quantized flame baseline (in stitch units)
        let flame = (per * c as f32 / cols as f32 * TAU + phase).sin();
        let base = (flame * amp).round();
        let ci = (c % 3) as f32 * 0.4; // colour run stagger
        for k in 0..n_st {
            let depth = k as f32 - base;
            if depth < -0.2 || depth > (ART - 2.0 * m) / st_h {
                continue;
            }
            let idx = (((depth + ci * 2.0) / 2.4).round() + nl as f32 * 4.0) as usize % nl;
            let paint = solid_a(ladder[idx], 0.88);
            let y = m + k as f32 * st_h - (base.max(0.0).min(3.0)) * st_h;
            // clip to cloth
            if y < m - 0.5 || y + st_h > ART - m + 0.5 {
                continue;
            }
            fill_rect(&mut pm, s2(x + 0.8), s2(y + 0.7), s2(col_w - 1.6), s2(st_h - 1.4), &paint);
        }
    }
    // plain-stitch border rows top and bottom
    let border = solid_a(darken(pal.ink, 0.8), 0.85);
    for (yy, n_rows) in &[(m - 13.0, 2usize), (m - 26.0, 1usize), (ART - m + 3.0, 2usize)] {
        for r in 0..*n_rows {
            let mut x = x0;
            while x < x0 + cols as f32 * col_w {
                line(&mut pm, s2(x + 1.0), s2(yy + r as f32 * 11.0), s2(x + 1.0),
                     s2(yy + r as f32 * 11.0 + 8.0), s2(5.0), &border);
                x += col_w;
            }
        }
    }
    stroke_rect(&mut pm, s2(m - 2.0), s2(m - 2.0), s2(ART - 2.0 * m + 4.0),
                s2(ART - 2.0 * m + 4.0), s2(1.2), &solid_a(pal.ink, 0.7));
    pm
}

// ---------------------------------------------------------------------------
// 21. textile_spun_yarn — plied strands drawn twist-glyph by twist-glyph
//     (leaning slashes alternating phase, light and dark half-twists), with
//     slub thickenings, a fibre halo, and one strand that splits into two
//     plies twisting around each other. One skein dyed in accent.
// ---------------------------------------------------------------------------

/// draw one strand as twist glyphs along sampled path points
fn yarn_strand(
    pm: &mut Pixmap,
    pts: &[(f32, f32)],
    w: f32,
    tone_d: Rgb,
    tone_l: Rgb,
    rng: &mut Pcg64,
    halo: &tiny_skia::Paint,
) {
    if pts.len() < 3 {
        return;
    }
    // fibre halo
    for off in [-(w + 2.4), w + 2.4] {
        let hp: Vec<(f32, f32)> = pts
            .iter()
            .map(|&(x, y)| (s2(x), s2(y + off)))
            .collect();
        polyline(pm, &hp, s2(1.0), halo);
    }
    let mut i = 0usize;
    while i + 1 < pts.len() {
        let (x, y) = pts[i];
        let (nx, ny) = pts[i + 1];
        let dx = nx - x;
        let dy = ny - y;
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (ux, uy) = (dx / l, dy / l);
        let (vx, vy) = (-uy, ux);
        let lean = rng.uniform_f32(2.6, 4.4) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let tone = if i % 2 == 0 { tone_d } else { tone_l };
        // slub?
        let slub = rng.bernoulli(0.07);
        let gw = if slub { w * rng.uniform_f32(1.5, 2.1) } else { w };
        let ax = x - vx * w * 0.45 - ux * lean;
        let ay = y - vy * w * 0.45 - uy * lean;
        let bx = x + vx * w * 0.45 + ux * lean;
        let by = y + vy * w * 0.45 + uy * lean;
        line(pm, s2(ax), s2(ay), s2(bx), s2(by), s2(gw), &solid_a(tone, 0.95));
        i += 1;
    }
}

fn spun_yarn(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let halo = solid_a(pal.ink, 0.15);
    let n_strands = 4 + rng.below(3);
    let acc_strand = rng.below(n_strands);
    for k in 0..n_strands {
        let y_base = 96.0 + (ART - 192.0) * k as f32 / (n_strands - 1) as f32;
        let wave_amp = rng.uniform_f32(16.0, 34.0);
        let wave_len = rng.uniform_f32(300.0, 520.0);
        let phase = rng.uniform_f32(0.0, TAU);
        let is_acc = k == acc_strand;
        let tone_d = if is_acc { pal.accent } else { darken(pal.ink, 0.85) };
        let tone_l = if is_acc {
            lerp(pal.accent, pal.paper, 0.4)
        } else {
            lighten(pal.ink, pal.paper, 0.4)
        };
        let w = rng.uniform_f32(3.0, 4.6);
        let pts: Vec<(f32, f32)> = (0..=110)
            .map(|i| {
                let x = 40.0 + 520.0 * i as f32 / 110.0;
                let y = y_base + (x / wave_len * TAU + phase).sin() * wave_amp;
                (x, y)
            })
            .collect();
        if k % 3 == 1 {
            // this strand splits mid-plate into two plies that twist
            let split_i = 30 + rng.below(20);
            let (p0, p1): (Vec<(f32, f32)>, Vec<(f32, f32)>) = (0..=110)
                .map(|i| {
                    let x = 40.0 + 520.0 * i as f32 / 110.0;
                    let yc = y_base + (x / wave_len * TAU + phase).sin() * wave_amp;
                    if i < split_i {
                        ((x, yc), (x, yc))
                    } else {
                        let t = (i - split_i) as f32;
                        let sep = 5.0 + 2.2 * (t * 0.5).sin().abs() * 2.0;
                        let sway = (t * 0.45).sin() * 7.0;
                        ((x, yc - 7.0 + sway * 0.0 - sep * 0.4), (x, yc + 7.0 + sway * 0.0 + sep * 0.4))
                    }
                })
                .collect::<Vec<_>>()
                .into_iter()
                .unzip();
            yarn_strand(&mut pm, &p0, w * 0.62, tone_d, tone_l, rng, &halo);
            yarn_strand(&mut pm, &p1, w * 0.62, tone_d, tone_l, rng, &halo);
            // the unsplit section as one heavier strand
            yarn_strand(&mut pm, &p0[..split_i.min(p0.len())], w, tone_d, tone_l, rng, &halo);
        } else {
            yarn_strand(&mut pm, &pts, w, tone_d, tone_l, rng, &halo);
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 22. textile_darn_mend — worn cloth (faint weave-dot ground with a frayed
//     hole left as clean paper), a darn patch woven across it: warp rows
//     and weft runs that break where they pass under, ends tapered and
//     woven back into the ground, a running-stitch outline, two weft
//     rows in the mender's accent thread.
// ---------------------------------------------------------------------------

fn darn_mend(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 42.0f32;
    // worn ground: weave dots
    let dot = solid_a(pal.ink, 0.28);
    let gp = 9.0f32;
    // the hole: wobbly blob at centre-ish
    let (hx, hy) = (rng.uniform_f32(270.0, 330.0), rng.uniform_f32(280.0, 330.0));
    let hr = rng.uniform_f32(52.0, 74.0);
    let phi = rng.uniform_f32(0.0, TAU);
    let hole_r = |ang: f32| -> f32 {
        hr * (1.0 + 0.16 * (3.0 * ang + phi).sin() + 0.09 * (5.0 * ang).sin())
    };
    let inside_hole = |x: f32, y: f32| -> bool {
        let dx = x - hx;
        let dy = y - hy;
        let r = (dx * dx + dy * dy).sqrt();
        r < hole_r(dy.atan2(dx))
    };
    let mut y = m;
    while y < ART - m {
        let mut x = m;
        while x < ART - m {
            if !inside_hole(x, y) {
                fill_circle(&mut pm, s2(x), s2(y), s2(0.9), &dot);
            }
            x += gp;
        }
        y += gp;
    }
    // frayed hole edge: radiating short strokes
    let fray = solid_a(pal.ink, 0.8);
    let nfray = 44 + rng.below(20);
    for _ in 0..nfray {
        let a = rng.uniform_f32(0.0, TAU);
        let r0 = hole_r(a);
        let l = rng.uniform_f32(5.0, 13.0);
        let x0 = hx + a.cos() * r0;
        let y0 = hy + a.sin() * r0;
        line(&mut pm, s2(x0), s2(y0), s2(x0 + a.cos() * l), s2(y0 + a.sin() * l),
             s2(rng.uniform_f32(0.9, 1.7)), &fray);
    }
    // the darn patch
    let (px0, py0, pw, ph) = (hx - 108.0, hy - 84.0, 216.0, 168.0);
    let tp = rng.uniform_f32(6.0, 7.5); // thread pitch
    let tw = tp * 0.46;
    let warp = solid_a(pal.ink, 0.88);
    // warp threads: vertical, ends tapered and woven back
    let mut x = px0 + tp / 2.0;
    while x < px0 + pw {
        line(&mut pm, s2(x), s2(py0), s2(x), s2(py0 + ph), s2(tw), &warp);
        // tapered ends woven into the ground
        line(&mut pm, s2(x), s2(py0 - 3.0), s2(x + rng.uniform_f32(-8.0, 8.0)), s2(py0 - 16.0),
             s2(1.7), &warp);
        line(&mut pm, s2(x), s2(py0 + ph + 3.0), s2(x + rng.uniform_f32(-8.0, 8.0)),
             s2(py0 + ph + 16.0), s2(1.7), &warp);
        x += tp;
    }
    // weft runs: plain weave over-under
    let n_warp = (pw / tp) as usize;
    let acc_rows = [rng.below((ph / tp) as usize), 1 + rng.below((ph / tp) as usize)];
    let mut yy = py0 + tp / 2.0;
    let mut j = 0usize;
    while yy < py0 + ph {
        let is_acc = acc_rows.contains(&j);
        let paint = if is_acc {
            solid_a(pal.accent, 0.95)
        } else {
            solid_a(lighten(pal.ink, pal.paper, 0.18), 0.9)
        };
        for i in 0..n_warp {
            if (i + j) % 2 != 0 {
                continue;
            }
            let xa = px0 + i as f32 * tp + tp * 0.04;
            let xb = px0 + (i + 1) as f32 * tp - tp * 0.04;
            line(&mut pm, s2(xa), s2(yy), s2(xb), s2(yy), s2(tw), &paint);
        }
        yy += tp;
        j += 1;
    }
    // running-stitch outline + corner crosses
    let dash = solid(pal.ink);
    let per = 4 + rng.below(3);
    let mut t = 0.0f32;
    while t < pw {
        let seg = (pw / per as f32).min(pw - t);
        line(&mut pm, s2(px0 + t), s2(py0 - 7.0), s2(px0 + t + seg * 0.62), s2(py0 - 7.0),
             s2(2.4), &dash);
        line(&mut pm, s2(px0 + t), s2(py0 + ph + 7.0), s2(px0 + t + seg * 0.62),
             s2(py0 + ph + 7.0), s2(2.4), &dash);
        t += seg;
    }
    let mut t = 0.0f32;
    while t < ph {
        let seg = (ph / per as f32).min(ph - t);
        line(&mut pm, s2(px0 - 7.0), s2(py0 + t), s2(px0 - 7.0), s2(py0 + t + seg * 0.62),
             s2(2.4), &dash);
        line(&mut pm, s2(px0 + pw + 7.0), s2(py0 + t), s2(px0 + pw + 7.0),
             s2(py0 + t + seg * 0.62), s2(2.4), &dash);
        t += seg;
    }
    for &(cx, cy) in &[(px0 - 14.0, py0 - 14.0), (px0 + pw + 14.0, py0 - 14.0),
                        (px0 - 14.0, py0 + ph + 14.0), (px0 + pw + 14.0, py0 + ph + 14.0)] {
        line(&mut pm, s2(cx - 4.0), s2(cy - 4.0), s2(cx + 4.0), s2(cy + 4.0), s2(2.2), &dash);
        line(&mut pm, s2(cx - 4.0), s2(cy + 4.0), s2(cx + 4.0), s2(cy - 4.0), s2(2.2), &dash);
    }
    pm
}

// ---------------------------------------------------------------------------
// 23. textile_hitomezashi — running-stitch wave rows where a column bit
//     XOR a row bit jogs each dash up or down half a step, building the
//     interlocked maze of true hitomezashi sashiko; border columns are
//     stitched vertically; one wave row runs in accent.
// ---------------------------------------------------------------------------

fn hitomezashi(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 46.0f32;
    let cell = rng.uniform_f32(10.5, 12.5); // dash length (one stitch)
    let row_p = rng.uniform_f32(14.0, 17.0);
    let n_cols = ((ART - 2.0 * m) / cell) as usize;
    let n_rows = ((ART - 2.0 * m - 24.0) / row_p) as usize;
    let x0 = m + (ART - 2.0 * m - n_cols as f32 * cell) / 2.0;
    let y0 = m + 12.0;
    // bits: per column and per row
    let bcol: Vec<bool> = (0..n_cols).map(|_| rng.bernoulli(0.5)).collect();
    let brow: Vec<bool> = (0..n_rows).map(|_| rng.bernoulli(0.5)).collect();
    let ink = solid_a(pal.ink, 0.95);
    let acc = solid_a(pal.accent, 0.95);
    let acc_row = rng.below(n_rows);
    let wave_amp = rng.uniform_f32(4.0, 7.5);
    let wave_len = rng.uniform_f32(160.0, 260.0);
    for r in 0..n_rows {
        let yb = y0 + r as f32 * row_p;
        let paint = if r == acc_row { &acc } else { &ink };
        for i in 0..n_cols.saturating_sub(1) {
            let xc = x0 + (i as f32 + 0.5) * cell;
            let wave = (xc / wave_len * TAU).sin() * wave_amp;
            let bit = bcol[i] ^ brow[r];
            let off = if bit { -3.4 } else { 3.4 };
            let x1 = x0 + i as f32 * cell;
            let x2 = x0 + (i + 1) as f32 * cell;
            // the stitch, slightly rounded through the wave
            let pts = quad_edge_points(s2(x1), s2(yb + wave + off), s2(x2),
                                        s2(yb + wave + off * 0.8), 0.04, 6);
            polyline(&mut pm, &pts, s2(2.9), paint);
            // jog connector where the bit flips between columns
            let next_bit = bcol[i + 1] ^ brow[r];
            if next_bit != bit {
                let noff = if next_bit { -3.4 } else { 3.4 };
                line(&mut pm, s2(x2), s2(yb + wave + off), s2(x2), s2(yb + wave + noff),
                     s2(2.9), paint);
            }
        }
    }
    // border columns: vertical running stitches at both margins
    for &bx in &[x0 - 10.0, x0 + n_cols as f32 * cell + 10.0] {
        let mut y = y0;
        let mut up = true;
        while y < y0 + n_rows as f32 * row_p {
            let dy = if up { 0.0 } else { 4.2 };
            line(&mut pm, s2(bx), s2(y + dy), s2(bx), s2(y + dy + cell * 0.85), s2(2.9), &ink);
            up = !up;
            y += cell;
        }
    }
    pm
}

// ---------------------------------------------------------------------------
// 24. textile_inkle_band — warp-faced band weaving: a rigid-heddle bar
//     above, border stripes, fine warp ends, a pick-up motif repeating
//     along the band as weft glimpses, fringed ends, and the chart
//     notation strip below. The motif pulls in accent.
// ---------------------------------------------------------------------------

fn inkle_band(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    // rigid heddle bar with teeth
    let hy = rng.uniform_f32(66.0, 84.0);
    line(&mut pm, s2(70.0), s2(hy), s2(530.0), s2(hy), s2(7.0), &ink);
    let mut x = 76.0;
    while x < 530.0 {
        line(&mut pm, s2(x), s2(hy + 4.0), s2(x), s2(hy + 14.0), s2(2.2),
             &solid_a(pal.ink, 0.7));
        x += 11.0;
    }
    // the band
    let by0 = rng.uniform_f32(150.0, 170.0);
    let bh = rng.uniform_f32(120.0, 140.0);
    let bx0 = 64.0f32;
    let bx1 = ART - 64.0;
    // border stripes (solid tone bands at band edges)
    let nb = 2 + rng.below(2);
    let mut sy = by0;
    for k in 0..nb {
        let hh = rng.uniform_f32(8.0, 13.0);
        let tone = if k % 2 == 0 { pal.ink } else { lerp(pal.ink, pal.muted, 0.5) };
        fill_rect(&mut pm, s2(bx0), s2(sy), s2(bx1 - bx0), s2(hh), &solid_a(tone, 0.85));
        sy += hh + 2.0;
    }
    let mut sy2 = by0 + bh;
    for k in 0..nb {
        let hh = rng.uniform_f32(8.0, 13.0);
        let tone = if k % 2 == 0 { pal.ink } else { lerp(pal.ink, pal.muted, 0.5) };
        fill_rect(&mut pm, s2(bx0), s2(sy2 - hh), s2(bx1 - bx0), s2(hh), &solid_a(tone, 0.85));
        sy2 -= hh + 2.0;
    }
    let fy0 = by0 + (sy - by0);
    let fy1 = sy2;
    // field: fine warp ends
    let wp = 3.0f32;
    let mut wx = bx0 + 2.0;
    while wx < bx1 {
        let tone = lerp(pal.ink, pal.muted, rng.uniform(0.0, 0.7));
        line(&mut pm, s2(wx), s2(fy0), s2(wx), s2(fy1), s2(2.2), &solid_a(tone, 0.8));
        wx += wp;
    }
    // pick-up motif: repeating chart of weft glimpses
    let mc = 12usize; // chart cols
    let mr = 10usize; // chart rows
    let repeats = 4 + rng.below(3);
    let motif = |i: usize, j: usize| -> bool {
        let ci = i as f32 + 0.5;
        let cj = j as f32 + 0.5;
        let d = (ci - mc as f32 / 2.0).abs() + (cj - mr as f32 / 2.0).abs();
        // diamond with hooked corners
        d < mr as f32 * 0.62 || (d < mr as f32 * 0.95 && (i + j) % 2 == 0)
    };
    let cw = (bx1 - bx0 - 24.0) / repeats as f32 / mc as f32;
    let ch = (fy1 - fy0) / mr as f32;
    for rep in 0..repeats {
        for j in 0..mr {
            for i in 0..mc {
                if !motif(i, j) {
                    continue;
                }
                let cx = bx0 + 12.0 + rep as f32 * cw * mc as f32 + i as f32 * cw + cw / 2.0;
                let cy = fy0 + j as f32 * ch + ch / 2.0;
                line(&mut pm, s2(cx - cw * 0.42), s2(cy), s2(cx + cw * 0.42), s2(cy),
                     s2(3.4), &acc);
            }
        }
    }
    // fringed ends
    for (ex, dir) in &[(bx0 - 2.0, -1.0f32), (bx1 + 2.0, 1.0f32)] {
        let mut fy = by0 + 4.0;
        while fy < by0 + bh - 2.0 {
            let spread = rng.uniform_f32(10.0, 26.0);
            line(&mut pm, s2(*ex), s2(fy), s2(*ex + dir * spread), s2(fy + rng.uniform_f32(-4.0, 4.0)),
                 s2(2.0), &solid_a(pal.ink, 0.85));
            fy += 5.0;
        }
        // a knot group in the fringe
        fill_circle(&mut pm, s2(*ex + dir * 8.0), s2(by0 + bh * 0.5), s2(3.4), &ink);
    }
    // chart notation strip below the band
    let cy0 = by0 + bh + rng.uniform_f32(56.0, 76.0);
    let dot = solid_a(pal.muted, 0.9);
    let dstep = 7.0f32;
    for rep in 0..repeats {
        for j in 0..mr {
            for i in 0..mc {
                if !motif(i, j) {
                    continue;
                }
                let cx = 64.0 + 12.0 + rep as f32 * cw * mc as f32 + i as f32 * cw;
                fill_circle(&mut pm, s2(cx), s2(cy0 + j as f32 * dstep * 0.5),
                            s2(1.7), &dot);
            }
        }
    }
    // strip rule lines
    let rule = solid_a(pal.ink, 0.5);
    line(&mut pm, s2(bx0), s2(cy0 - 10.0), s2(bx1), s2(cy0 - 10.0), s2(0.9), &rule);
    line(&mut pm, s2(bx0), s2(cy0 + mr as f32 * dstep * 0.5 + 4.0), s2(bx1),
         s2(cy0 + mr as f32 * dstep * 0.5 + 4.0), s2(0.9), &rule);
    pm
}

// ---------------------------------------------------------------------------
// 25. textile_ghiorde — a knotted-pile field: every warp pair carries a
//     symmetric Ghiordes knot (two cut ends under a collar), pile height
//     and tone following a medallion height-field, foundation warps
//     showing faintly between rows; the medallion core knots in accent.
// ---------------------------------------------------------------------------

fn ghiorde(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 44.0f32;
    let pitch = rng.uniform_f32(14.5, 16.5);
    let n = ((ART - 2.0 * m) / pitch) as usize;
    let (cx, cy) = (300.0, 300.0);
    let r_med = rng.uniform_f32(150.0, 190.0);
    // foundation warps
    let warp = solid_a(pal.ink, 0.22);
    for i in 0..n {
        let x = m + i as f32 * pitch + pitch / 2.0;
        line(&mut pm, s2(x), s2(m - 4.0), s2(x), s2(ART - m + 4.0), s2(0.9), &warp);
    }
    let tones = [
        darken(pal.ink, 0.9),
        pal.ink,
        lerp(pal.ink, pal.muted, 0.4),
        lerp(pal.ink, pal.muted, 0.72),
    ];
    let acc = solid(pal.accent);
    let row_off = rng.uniform_f32(0.0, 1.0);
    for j in 0..n {
        for i in 0..n {
            // brick offset rows (knots stagger like weaving)
            let x = m + i as f32 * pitch + pitch / 2.0
                + ((j % 2) as f32 + row_off) * pitch * 0.5;
            let x = if x > ART - m { x - pitch } else { x };
            let y = m + j as f32 * pitch + pitch / 2.0;
            // height field: medallion tall, outside short, border band mid
            let dx = x - cx;
            let dy = y - cy;
            let r = (dx * dx + dy * dy).sqrt();
            let med = (-r * r / (2.0 * (r_med * 0.62) * (r_med * 0.62))).exp();
            let bx = (x - m).min(ART - m - x);
            let byd = (y - m).min(ART - m - y);
            let bmin = bx.min(byd);
            let border = (-((bmin - 20.0) * (bmin - 20.0)) / 260.0).exp();
            let pile = (med * 1.0 + border * 0.55 + 0.25).clamp(0.0, 1.0);
            let tall = pile > 0.75;
            // knot: two cut ends
            let knot_h = 4.2 + 6.5 * pile;
            let half = pitch * 0.26;
            let tone_i = (((1.0 - pile) * tones.len() as f32 * 0.999) as usize)
                .min(tones.len() - 1);
            let paint = if r < r_med * 0.30 {
                &acc
            } else {
                &solid_a(tones[tone_i], 0.85)
            };
            line(&mut pm, s2(x - half), s2(y - knot_h * 0.4), s2(x - half),
                 s2(y + knot_h * 0.5), s2(2.4), paint);
            line(&mut pm, s2(x + half), s2(y - knot_h * 0.4), s2(x + half),
                 s2(y + knot_h * 0.5), s2(2.4), paint);
            // collar
            line(&mut pm, s2(x - half * 1.5), s2(y + knot_h * 0.5), s2(x + half * 1.5),
                 s2(y + knot_h * 0.5), s2(1.8), paint);
            // cut pile fuzz
            let nf = if tall { 3 } else { 2 };
            for _ in 0..nf {
                let a = rng.uniform_f32(0.0, TAU);
                let fl = 2.0 + 2.4 * pile;
                line(&mut pm, s2(x - half * 0.5), s2(y - knot_h * 0.4),
                     s2(x - half * 0.5 + a.cos() * fl), s2(y - knot_h * 0.4 + a.sin() * fl),
                     s2(1.5), paint);
                let a2 = rng.uniform_f32(0.0, TAU);
                line(&mut pm, s2(x + half * 0.5), s2(y - knot_h * 0.4),
                     s2(x + half * 0.5 + a2.cos() * fl), s2(y - knot_h * 0.4 + a2.sin() * fl),
                     s2(1.5), paint);
            }
        }
    }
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
