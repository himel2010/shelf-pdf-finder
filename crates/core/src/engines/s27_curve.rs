//! FAMILY: curve — CURVES & SPACE-FILLING ORDERS.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * the path is the subject: an ordered traversal of the plate,
//!     drawn with drafting precision — the curve, its construction
//!     ghosts and its order of travel are the whole image
//!   * rhythm of turns and intervals: stroke tone and weight often
//!     encode position along the path (traversal ramps, alternating
//!     sweeps, fold generations, angle classes)
//!   * mathematical curves at full-plate scale; construction furniture
//!     (rings, callipers, frames, corner ticks) in hairline muted
//!   * quiet paper, ink-dominant paths, ONE accent moment per plate
//!
//! Every engine is a DISTINCT algorithm (not a parameter tweak of
//! another engine in this file) and draws all seeded variation from
//! the Pcg64 stream (same seed in, same pixels out).

use crate::canvas::{fill_circle, line, polyline, solid, solid_a, stroke_circle, stroke_rect};
use crate::palette::{lerp, Palette, Rgb};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2, ART};
use tiny_skia::Pixmap;

// const FAMILY: &str = "curve";
// const FAMILY_LABEL: &str = "CURVES & SPACE-FILLING ORDERS";

const M: f32 = 36.0; // plate margin (logical)
const PLATE: f32 = 528.0; // plate extent: 36..564
const GOLDEN: f32 = 137.50776; // golden angle, degrees

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "curve_moore",
            label: "MOORE CURVE - CLOSED HILBERT VARIANT",
            families: &["bone", "ivory", "sepia"],
            draw: moore,
        },
        EngineDef {
            name: "curve_peano",
            label: "PEANO SWEEP - 3X3 RECOURSE",
            families: &["sepia", "rye", "bone"],
            draw: peano,
        },
        EngineDef {
            name: "curve_gosper",
            label: "GOSPER FLOWSNAKE - HEX L-SYSTEM",
            families: &["moss", "verdigris", "forest"],
            draw: gosper,
        },
        EngineDef {
            name: "curve_dragon",
            label: "DRAGON CURVE - FOLD ITERATES",
            families: &["abyss", "night", "indigo"],
            draw: dragon,
        },
        EngineDef {
            name: "curve_arrowhead",
            label: "SIERPINSKI ARROWHEAD - TRIANGULAR PATH",
            families: &["carnelian", "oxblood", "rye"],
            draw: arrowhead,
        },
        EngineDef {
            name: "curve_levy",
            label: "LEVY C CURVE - 45-DEGREE FRACTAL",
            families: &["ultramarine", "glacier", "salt"],
            draw: levy,
        },
        EngineDef {
            name: "curve_koch",
            label: "KOCH SNOWFLAKE - EDGE ITERATES",
            families: &["ice", "glacier", "coldblue"],
            draw: koch,
        },
        EngineDef {
            name: "curve_phyllotaxis",
            label: "PHYLLOTAXIS - GOLDEN ANGLE SEEDS",
            families: &["meadow", "moss", "forest"],
            draw: phyllotaxis,
        },
        EngineDef {
            name: "curve_archimedean",
            label: "ARCHIMEDEAN SPIRAL - CONSTANT PITCH",
            families: &["warmgray", "sepia", "salt"],
            draw: archimedean,
        },
        EngineDef {
            name: "curve_logspiral",
            label: "LOGARITHMIC SPIRAL - CHAMBERED",
            families: &["oxblood", "carnelian", "sepia"],
            draw: logspiral,
        },
        EngineDef {
            name: "curve_lissajous_lib",
            label: "LISSAJOUS FIELD - 3X3 LIBRARY",
            families: &["indigo", "ultramarine", "night"],
            draw: lissajous_lib,
        },
        EngineDef {
            name: "curve_superformula",
            label: "SUPERFORMULA ZOO - PARAMETER SWEEP",
            families: &["sakura", "plum", "destijl"],
            draw: superformula,
        },
        EngineDef {
            name: "curve_epitrochoid",
            label: "EPITROCHOID FAMILY - SPIRO SET",
            families: &["verdigris", "glacier", "ice"],
            draw: epitrochoid,
        },
        EngineDef {
            name: "curve_clover",
            label: "CLOVER KNOTS - TORUS PROJECTIONS",
            families: &["noir", "bone", "ivory"],
            draw: clover,
        },
        EngineDef {
            name: "curve_bezier_mesh",
            label: "BEZIER MESH - CONTROL WEAVE",
            families: &["coldblue", "salt", "ultramarine"],
            draw: bezier_mesh,
        },
        EngineDef {
            name: "curve_harmonic",
            label: "HARMONIC CURVE STACK - FOURIER PENCIL",
            families: &["night", "abyss", "indigo"],
            draw: harmonic,
        },
        EngineDef {
            name: "curve_cycloid",
            label: "CYCLOID FIELD - GENERATING POINTS",
            families: &["sepia", "rye", "warmgray"],
            draw: cycloid,
        },
        EngineDef {
            name: "curve_cassini",
            label: "CASSINI OVALS - LEVEL SETS",
            families: &["plum", "ultramarine", "indigo"],
            draw: cassini,
        },
        EngineDef {
            name: "curve_tractrix",
            label: "TRACTRIX PSEUDO-SPHERE - PURSUIT",
            families: &["salt", "coldblue", "ice"],
            draw: tractrix,
        },
        EngineDef {
            name: "curve_cursive",
            label: "CURSIVE STROKE - PARAMETRIC WRITING",
            families: &["oxblood", "sepia", "rye"],
            draw: cursive,
        },
        EngineDef {
            name: "curve_serpentine_walls",
            label: "SERPENTINE WALLS - SERPENT PATH",
            families: &["forest", "moss", "meadow"],
            draw: serpentine_walls,
        },
        EngineDef {
            name: "curve_lace_zigzag",
            label: "LACE TRIANGLE - ZIGZAG APERTURE",
            families: &["destijl", "oxblood", "carnelian"],
            draw: lace_zigzag,
        },
        EngineDef {
            name: "curve_meander",
            label: "GREEK MEANDER - KEY FRET",
            families: &["carnelian", "oxblood", "sepia"],
            draw: meander,
        },
        EngineDef {
            name: "curve_guilloche",
            label: "GUILLOCHE ROSETTE - ENGRAVER LATHE",
            families: &["bone", "ivory", "noir"],
            draw: guilloche,
        },
        EngineDef {
            name: "curve_ellipse_weave",
            label: "WOVEN ELLIPSES - ROTATION FAMILY",
            families: &["night", "abyss", "charcoal"],
            draw: ellipse_weave,
        },
];

// ---------------------------------------------------------------- helpers

/// Expand an L-system: `depth` rounds of parallel rewriting.
fn lsys(axiom: &str, rules: &[(char, &str)], depth: usize) -> Vec<char> {
    let mut s: Vec<char> = axiom.chars().collect();
    for _ in 0..depth {
        let mut t: Vec<char> = Vec::with_capacity(s.len() * 3);
        for &c in &s {
            match rules.iter().find(|(k, _)| *k == c) {
                Some((_, v)) => t.extend(v.chars()),
                None => t.push(c),
            }
        }
        s = t;
    }
    s
}

/// Turtle-interpret a string: `fwd` chars step one unit, `+`/`-` turn by
/// `angle_deg`. Returns the vertex list in unit coordinates.
fn turtle(s: &[char], angle_deg: f32, fwd: &[char]) -> Vec<(f32, f32)> {
    let a = angle_deg.to_radians();
    let (mut x, mut y, mut h) = (0.0f32, 0.0f32, 0.0f32);
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(s.len() / 2 + 2);
    pts.push((x, y));
    for &c in s {
        if fwd.contains(&c) {
            x += h.cos();
            y += h.sin();
            pts.push((x, y));
        } else if c == '+' {
            h += a;
        } else if c == '-' {
            h -= a;
        }
    }
    pts
}

/// Rotate points by k quarter-turns about the origin.
fn rot_quarter(pts: &[(f32, f32)], k: usize) -> Vec<(f32, f32)> {
    match k % 4 {
        0 => pts.to_vec(),
        1 => pts.iter().map(|&(x, y)| (-y, x)).collect(),
        2 => pts.iter().map(|&(x, y)| (-x, -y)).collect(),
        _ => pts.iter().map(|&(x, y)| (y, -x)).collect(),
    }
}

/// Axis-aligned bounding box (minx, miny, maxx, maxy).
fn bbox(pts: &[(f32, f32)]) -> (f32, f32, f32, f32) {
    if pts.is_empty() {
        return (0.0, 0.0, 1.0, 1.0);
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in pts {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    (x0, y0, x1, y1)
}

/// Map points by scale `s` about source centre (cx, cy) onto the plate
/// centre (300, 300).
fn remap(pts: &[(f32, f32)], s: f32, cx: f32, cy: f32) -> Vec<(f32, f32)> {
    pts.iter()
        .map(|&(x, y)| ((x - cx) * s + ART / 2.0, (y - cy) * s + ART / 2.0))
        .collect()
}

/// Fit a point cloud into the box [m, 600-m] preserving aspect ratio;
/// returns mapped points and the applied scale.
fn fit(pts: &[(f32, f32)], m: f32) -> (Vec<(f32, f32)>, f32) {
    let (x0, y0, x1, y1) = bbox(pts);
    let span = (x1 - x0).max(y1 - y0).max(1e-6);
    let s = (ART - 2.0 * m) / span;
    let pts = remap(pts, s, (x0 + x1) / 2.0, (y0 + y1) / 2.0);
    (pts, s)
}

/// Draw a long path as toned chunks (one polyline per chunk; chunks
/// share their boundary vertex so joints stay seamless). `tone`
/// receives the chunk index.
fn toned_path(
    pm: &mut Pixmap,
    pts: &[(f32, f32)],
    chunk: usize,
    w: f32,
    tone: impl Fn(usize) -> Rgb,
    alpha: f32,
) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let chunk = chunk.max(2);
    let mut i = 0usize;
    let mut j = 0usize;
    while i + 1 < n {
        let end = (i + chunk).min(n);
        let seg: Vec<(f32, f32)> = pts[i..end].iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(pm, &seg, s2(w), &solid_a(tone(j), alpha));
        i = end - 1;
        j += 1;
    }
}

/// Cubic Bezier sample list (de Casteljau evaluation).
fn cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    let n = n.max(2);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let mt = 1.0 - t;
        let a = mt * mt * mt;
        let b = 3.0 * mt * mt * t;
        let c = 3.0 * mt * t * t;
        let d = t * t * t;
        out.push((
            a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
            a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
        ));
    }
    out
}

/// Surveyor's corner ticks at the plate margin.
fn corner_ticks(pm: &mut Pixmap, pal: &Palette, alpha: f32) {
    let p = solid_a(pal.muted, alpha);
    let (l, r, t, b) = (M, M + PLATE, M, M + PLATE);
    let len = 10.0;
    line(pm, s2(l - len), s2(t), s2(l), s2(t), 1.2, &p);
    line(pm, s2(l), s2(t - len), s2(l), s2(t), 1.2, &p);
    line(pm, s2(r), s2(t), s2(r + len), s2(t), 1.2, &p);
    line(pm, s2(r), s2(t - len), s2(r), s2(t), 1.2, &p);
    line(pm, s2(l - len), s2(b), s2(l), s2(b), 1.2, &p);
    line(pm, s2(l), s2(b), s2(l), s2(b + len), 1.2, &p);
    line(pm, s2(r), s2(b), s2(r + len), s2(b), 1.2, &p);
    line(pm, s2(r), s2(b), s2(r), s2(b + len), 1.2, &p);
}

// ------------------------------------------------------------------
// 1. curve_moore — MOORE CURVE - CLOSED HILBERT VARIANT
//
// The closed cousin of the Hilbert curve: the Moore curve starts and
// ends in ADJACENT cells, so the traversal is a loop. Two orders are
// interleaved on the plate: the fine order-n sweep in a traversal tone
// ramp, and a coarse order-(n-2) Moore ghost underneath in muted —
// the macro route vs the micro route through the same square. The
// closing segment (start cell to end cell) is drawn in accent, making
// the loop explicit, with a dot at the junction.

fn moore(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rules: &[(char, &str)] = &[('L', "-RF+LFL+FR-"), ('R', "+LF-RFR-FL+")];
    let order = 4 + rng.below(2); // 4 or 5
    let rot = rng.below(4);
    let wfac = rng.uniform_f32(0.85, 1.30);
    let chunks = 10 + rng.below(16); // tone-band count
    let rev = rng.below(2) == 1; // ramp direction
    let galpha = rng.uniform_f32(0.30, 0.48); // ghost strength
    let mirror = rng.below(2) == 1;
    let mir = |p: Vec<(f32, f32)>| -> Vec<(f32, f32)> {
        if mirror {
            p.iter().map(|&(x, y)| (-x, y)).collect()
        } else {
            p
        }
    };

    // coarse macro ghost first (underneath)
    let coarse = if order >= 3 { order - 2 } else { 1 };
    let sc = lsys("LFL+F+LFL", rules, coarse);
    let pc = mir(rot_quarter(&turtle(&sc, 90.0, &['F']), rot));
    let (pc, _) = fit(&pc, M + 6.0);
    let ghost_w = if order >= 5 { 1.0 } else { 1.6 };
    let dev: Vec<(f32, f32)> = pc.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
    polyline(&mut pm, &dev, s2(ghost_w), &solid_a(pal.muted, galpha));

    // fine traversal
    let s = lsys("LFL+F+LFL", rules, order);
    let pf = mir(rot_quarter(&turtle(&s, 90.0, &['F']), rot));
    let (pf, cell) = fit(&pf, M + 6.0);
    let n = pf.len();
    let chunk = ((n - 1) / chunks).max(4);
    let w = ((cell * 0.16).clamp(1.2, 2.8) * wfac).clamp(1.0, 3.2);
    toned_path(&mut pm, &pf, chunk, w, |j| {
        let t = if rev { (chunks - 1 - j) as f64 } else { j as f64 };
        lerp(pal.ink, pal.muted, t / (chunks as f64 - 1.0) * 0.85)
    }, 0.95);

    // closing segment + junction accent (Moore's endpoints are adjacent)
    if n >= 2 {
        let (x0, y0) = pf[0];
        let (x1, y1) = pf[n - 1];
        line(&mut pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), &solid(pal.accent));
        fill_circle(&mut pm, s2(x0), s2(y0), s2(2.4), &solid(pal.accent));
        stroke_circle(&mut pm, s2(x0), s2(y0), s2(6.0), s2(1.1), &solid_a(pal.accent, 0.7));
    }
    pm
}

// ------------------------------------------------------------------
// 2. curve_peano — PEANO SWEEP - 3X3 RECOURSE
//
// Peano's original 1890 space-filling sweep (3x3 recourse, nine
// sub-squares per recursion). The traversal is banded: the path is cut
// into 27 sweep-bands along its length and the bands alternate
// between ink and a half-muted tone, so the ORDER of the sweep reads
// as stripes. Accent dot at the entry corner.

fn peano(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rules: &[(char, &str)] = &[
        ('X', "XFYFX+F+YFXFY-F-XFYFX"),
        ('Y', "YFXFY+F+XFYFX-F-YFXFY"),
    ];
    let depth = 3 + rng.below(2); // 3 or 4
    let rot = rng.below(4);
    let s = lsys("X", rules, depth);
    let pts0 = turtle(&s, 90.0, &['F']);
    let (pts, cell) = fit(&rot_quarter(&pts0, rot), M + 6.0);
    let n = pts.len();
    let bands = 27usize;
    let band = ((n - 1) / bands).max(6);
    let wmax = if depth >= 4 { 1.8f32 } else { 2.6f32 };
    let w = (cell * 0.55).clamp(1.0, wmax);
    toned_path(&mut pm, &pts, band, w, |j| {
        if j % 2 == 0 {
            pal.ink
        } else {
            lerp(pal.ink, pal.muted, 0.55)
        }
    }, 0.95);
    // entry and exit marks
    if n >= 2 {
        fill_circle(&mut pm, s2(pts[0].0), s2(pts[0].1), s2(2.6), &solid(pal.accent));
        fill_circle(
            &mut pm,
            s2(pts[n - 1].0),
            s2(pts[n - 1].1),
            s2(2.0),
            &solid(pal.ink),
        );
    }
    pm
}

// ------------------------------------------------------------------
// 3. curve_gosper — GOSPER FLOWSNAKE - HEX L-SYSTEM
//
// The flowsnake: a hex-grid L-system that fills a fractal island.
// The path is toned in six steps by segment index, a hairline ring
// circumscribes the island, and a sparse dot lattice marks every 98th
// vertex — the sub-curves' shared stations. Accent at the trailhead.

fn gosper(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rules: &[(char, &str)] = &[
        ('A', "A-B--B+A++AA+B-"),
        ('B', "+A-BB--B-A++A+B"),
    ];
    let s = lsys("A", rules, 4);
    let pts0 = turtle(&s, 60.0, &['A', 'B']);
    // arbitrary rotation of the island
    let ang = rng.uniform_f32(0.0, std::f32::consts::PI);
    let (ca, sa) = (ang.cos(), ang.sin());
    let pts0: Vec<(f32, f32)> = pts0
        .iter()
        .map(|&(x, y)| (x * ca - y * sa, x * sa + y * ca))
        .collect();
    let (pts, scale) = fit(&pts0, M + 22.0);
    toned_path(&mut pm, &pts, (pts.len() / 7).max(24), (scale * 0.42).clamp(1.4, 2.3), |j| {
        lerp(pal.ink, pal.muted, (j % 6) as f64 / 6.0 * 0.8)
    }, 0.95);
    // circumscribing ring + island centroid dot
    let (x0, y0, x1, y1) = bbox(&pts);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let rad = ((x1 - x0).max(y1 - y0) / 2.0) * 1.02;
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(rad), s2(1.0), &solid_a(pal.muted, 0.35));
    fill_circle(&mut pm, s2(cx), s2(cy), s2(1.4), &solid_a(pal.muted, 0.7));
    // vertex-station lattice (every 98th vertex)
    let mut i = 0usize;
    while i < pts.len() {
        fill_circle(&mut pm, s2(pts[i].0), s2(pts[i].1), s2(1.1), &solid_a(pal.muted, 0.8));
        i += 98;
    }
    if !pts.is_empty() {
        fill_circle(&mut pm, s2(pts[0].0), s2(pts[0].1), s2(2.6), &solid(pal.accent));
    }
    pm
}

// ------------------------------------------------------------------
// 4. curve_dragon — DRAGON CURVE - FOLD ITERATES
//
// Heighway dragon: the paper-fold curve. Fold generations are layered
// on one plate — iteration d-2 as a faint ghost, d-1 darker, and the
// full iteration d in ink with a gentle traversal ramp. The layering
// shows the folding accumulate; accent dot at the fold origin (the
// strip's first crease).

fn dragon(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rules: &[(char, &str)] = &[('X', "X+YF+"), ('Y', "-FX-Y")];
    let d = 11 + rng.below(3); // 11..13
    let rot = rng.below(4);
    let sd = lsys("FX", rules, d);
    let pd = rot_quarter(&turtle(&sd, 90.0, &['F']), rot);
    // shared transform fitted on the deepest iterate
    let (x0, y0, x1, y1) = bbox(&pd);
    let s = (ART - 2.0 * (M + 40.0)) / (x1 - x0).max(y1 - y0).max(1e-6);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let layers = [
        (d - 2, 0.26f32, 1.1f32),
        (d - 1, 0.45f32, 1.5f32),
    ];
    for (dep, alpha, lw) in layers {
        let sk = lsys("FX", rules, dep);
        let pk = rot_quarter(&turtle(&sk, 90.0, &['F']), rot);
        let pk = remap(&pk, s, cx, cy);
        toned_path(&mut pm, &pk, 128, lw, |_| pal.muted, alpha);
    }
    let pf = remap(&pd, s, cx, cy);
    let chunks = 12usize;
    toned_path(&mut pm, &pf, (pf.len() / chunks).max(16), 2.1, |j| {
        lerp(pal.ink, pal.muted, j as f64 / (chunks as f64 - 1.0) * 0.6)
    }, 0.95);
    if !pf.is_empty() {
        fill_circle(&mut pm, s2(pf[0].0), s2(pf[0].1), s2(2.4), &solid(pal.accent));
        stroke_circle(&mut pm, s2(pf[0].0), s2(pf[0].1), s2(5.5), s2(1.0), &solid_a(pal.accent, 0.7));
    }
    pm
}

// ------------------------------------------------------------------
// 5. curve_arrowhead — SIERPINSKI ARROWHEAD - TRIANGULAR PATH
//
// The arrowhead curve traces the Sierpinski gasket with one stroke.
// The traversal's three macro-thirds alternate tone (ink / muted /
// ink), an echo of the curve three orders down sits ghosted at the
// centre, and the gasket's centre is ringed in accent with dots at
// the path ends.

fn arrowhead(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rules: &[(char, &str)] = &[('A', "B-A-B"), ('B', "A+B+A")];
    let depth = 7 + rng.below(2);
    let flip = rng.bernoulli(0.5);
    let mirror = rng.below(2) == 1;
    let wmain = rng.uniform_f32(1.7, 2.4);
    let pattern = rng.below(2); // 0: three macro bands, 1: two
    let echo_alpha = rng.uniform_f32(0.35, 0.55);
    let echo_sub = 2 + rng.below(2);
    let ring_r = rng.uniform_f32(4.0, 7.0);
    let s = lsys("A", rules, depth);
    let pts0 = turtle(&s, 60.0, &['A', 'B']);
    let pts0: Vec<(f32, f32)> = if flip {
        pts0.iter().map(|&(x, y)| (x, -y)).collect()
    } else {
        pts0
    };
    let pts0: Vec<(f32, f32)> = if mirror {
        pts0.iter().map(|&(x, y)| (-x, y)).collect()
    } else {
        pts0
    };
    let (pts, _) = fit(&pts0, M + 10.0);
    let n = pts.len();
    // macro bands alternate ink and muted down the traversal
    toned_path(&mut pm, &pts, ((n - 1) / 3).max(8), wmain, |j| {
        let soft = if pattern == 0 { j % 3 == 1 } else { j % 2 == 1 };
        if soft {
            lerp(pal.ink, pal.muted, 0.55)
        } else {
            pal.ink
        }
    }, 0.95);
    // inner echo, ghosted at the centre
    let depth_e = depth.saturating_sub(echo_sub).max(1);
    let se = lsys("A", rules, depth_e);
    let mut pe = turtle(&se, 60.0, &['A', 'B']);
    if flip {
        pe = pe.iter().map(|&(x, y)| (x, -y)).collect();
    }
    if mirror {
        pe = pe.iter().map(|&(x, y)| (-x, y)).collect();
    }
    let (pe, _) = fit(&pe, (ART - 150.0) / 2.0);
    toned_path(&mut pm, &pe, (pe.len() / 6).max(6), 1.3, |_| lerp(pal.ink, pal.muted, 0.5), echo_alpha);
    // gasket centre ring + end dots
    let (x0, y0, x1, y1) = bbox(&pts);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(ring_r), s2(1.4), &solid(pal.accent));
    fill_circle(&mut pm, s2(cx), s2(cy), s2(1.6), &solid(pal.accent));
    if n >= 2 {
        fill_circle(&mut pm, s2(pts[0].0), s2(pts[0].1), s2(1.8), &solid(pal.ink));
        fill_circle(&mut pm, s2(pts[n - 1].0), s2(pts[n - 1].1), s2(1.8), &solid(pal.ink));
    }
    pm
}

// ------------------------------------------------------------------
// 6. curve_levy — LEVY C CURVE - 45-DEGREE FRACTAL
//
// The Levy C construction: every segment folds into a right
// isosceles tent. The stroke is classified by heading — the four
// 45-degree direction classes each get their own tone (the
// angle-density shading), so the curve reads as woven diagonal lace.
// Accent dots at the two endpoints (the C's tips).

fn levy(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rules: &[(char, &str)] = &[('F', "+F--F+")];
    let depth = 9 + rng.below(2);
    let rot = rng.below(4);
    let s = lsys("F", rules, depth);
    let pts = rot_quarter(&turtle(&s, 45.0, &['F']), rot);
    let (pts, _) = fit(&pts, M + 24.0);
    let n = pts.len();
    // tone table for the four heading classes, rotated by seed
    let t1 = rng.uniform_f32(0.25, 0.45);
    let t2 = rng.uniform_f32(0.55, 0.80);
    let tones = [
        pal.ink,
        lerp(pal.ink, pal.muted, t1 as f64),
        lerp(pal.ink, pal.muted, t2 as f64),
        pal.muted,
    ];
    let shift = rng.below(4);
    let lw = rng.uniform_f32(1.8, 2.5);
    let dot_r = rng.uniform_f32(1.8, 2.6);
    let chunk = 6usize;
    let mut i = 0usize;
    while i + 1 < n {
        let end = (i + chunk + 1).min(n);
        let (dx, dy) = (pts[end - 1].0 - pts[i].0, pts[end - 1].1 - pts[i].1);
        let ang = dy.atan2(dx).abs();
        let cls = ((ang / (std::f32::consts::PI / 8.0)) as usize) % 4;
        let seg: Vec<(f32, f32)> = pts[i..end].iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(&mut pm, &seg, s2(lw), &solid(tones[(cls + shift) % 4]));
        i = end - 1;
    }
    if n >= 2 {
        fill_circle(&mut pm, s2(pts[0].0), s2(pts[0].1), s2(dot_r), &solid(pal.accent));
        fill_circle(&mut pm, s2(pts[n - 1].0), s2(pts[n - 1].1), s2(dot_r), &solid(pal.accent));
    }
    pm
}

// ------------------------------------------------------------------
// 7. curve_koch — KOCH SNOWFLAKE - EDGE ITERATES
//
// The snowflake's edge iteration study: iterate 1 (the plain
// triangle) sits small at the centre as a hairline ghost, each later
// iterate grows outward and darker, and the final edge iterate spans
// the plate in ink. Progressive refinement, inset like a drafting
// exercise; accent dot on one vertex of the finished flake.

fn koch(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rules: &[(char, &str)] = &[('F', "F+F--F+F")];
    let kmax = 4 + rng.below(2); // 4 or 5
    let rot = rng.below(4);
    for k in 1..=kmax {
        let s = lsys("F--F--F", rules, k);
        let pts = rot_quarter(&turtle(&s, 60.0, &['F']), rot);
        // inset cascade: later iterates span outward
        let g = 0.74f32.powi((kmax - k) as i32);
        let extent = PLATE * g;
        let margin = (ART - extent) / 2.0;
        let (pts, _) = fit(&pts, margin);
        if k == kmax {
            toned_path(&mut pm, &pts, 96, 2.2, |_| pal.ink, 0.95);
            if !pts.is_empty() {
                fill_circle(&mut pm, s2(pts[0].0), s2(pts[0].1), s2(2.6), &solid(pal.accent));
                stroke_circle(
                    &mut pm,
                    s2(pts[0].0),
                    s2(pts[0].1),
                    s2(6.0),
                    s2(1.0),
                    &solid_a(pal.accent, 0.7),
                );
            }
        } else {
            let alpha = 0.30 + 0.10 * (k - 1) as f32;
            let w = 0.9 + 0.16 * k as f32;
            toned_path(&mut pm, &pts, 64, w, |_| pal.muted, alpha);
        }
    }
    pm
}

// ------------------------------------------------------------------
// 8. curve_phyllotaxis — PHYLLOTAXIS - GOLDEN ANGLE SEEDS
//
// The sunflower head: seeds placed at the golden angle, radius
// growing as the square root of the index, dot size stepping
// outward, tone ramping seed by seed. Two parastichy spirals of the
// 13-family and one of the 21-family are threaded through the seed
// field as hairlines — the curves hidden in the packing. Accent ring
// on the golden-section seed.

fn phyllotaxis(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 380 + rng.below(300);
    let rot = rng.uniform_f32(0.0, std::f32::consts::PI);
    let (ca, sa) = (rot.cos(), rot.sin());
    let rmax = 250.0f32;
    let grow = rng.uniform_f32(0.85, 1.15);
    let mut seeds: Vec<(f32, f32, f32)> = Vec::with_capacity(n); // x, y, size
    for i in 0..n {
        let t = i as f32 / n as f32;
        let r = rmax * t.sqrt();
        let a = i as f32 * GOLDEN.to_radians();
        let (x, y) = (r * a.cos(), r * a.sin());
        let size = (1.2 + 3.1 * t) * grow;
        seeds.push((
            ART / 2.0 + x * ca - y * sa,
            ART / 2.0 + x * sa + y * ca,
            size,
        ));
    }
    // parastichy spirals first (under the seeds)
    for &(f, j0) in [(13usize, 0usize), (13, 5), (21, 0)].iter() {
        let mut idx = j0;
        let mut path: Vec<(f32, f32)> = Vec::new();
        while idx < seeds.len() {
            path.push((s2(seeds[idx].0), s2(seeds[idx].1)));
            idx += f;
        }
        polyline(&mut pm, &path, s2(1.0), &solid_a(pal.muted, 0.55));
    }
    // seed field
    for (i, &(x, y, sz)) in seeds.iter().enumerate() {
        let t = i as f64 / n as f64;
        let c = lerp(pal.ink, pal.muted, t * 0.75);
        fill_circle(&mut pm, s2(x), s2(y), s2(sz), &solid(c));
    }
    // accent: golden-section seed ringed
    let gi = ((n as f32 * 0.618) as usize).min(n - 1);
    let (gx, gy, gs) = seeds[gi];
    stroke_circle(&mut pm, s2(gx), s2(gy), s2(gs + 4.0), s2(1.5), &solid(pal.accent));
    stroke_circle(&mut pm, s2(ART / 2.0), s2(ART / 2.0), s2(rmax + 8.0), s2(1.0), &solid_a(pal.muted, 0.25));
    pm
}

// ------------------------------------------------------------------
// 9. curve_archimedean — ARCHIMEDEAN SPIRAL - CONSTANT PITCH
//
// The constant-pitch spiral wound tight across the plate, with
// radial callipers: each calliper spans exactly one pitch (2*pi*a)
// along a radial, ticked at both ends, dot at the outer bite. One
// calliper is inked in accent — the measurement that matters. Ghost
// ring at the rim, dot at the pole.

fn archimedean(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let turns = rng.uniform_f32(6.5, 10.5);
    let a = 250.0 / (turns * std::f32::consts::TAU); // pitch = 2*pi*a
    let pitch = std::f32::consts::TAU * a;
    let mut pts: Vec<(f32, f32)> = Vec::new();
    let steps = (turns * 420.0) as usize;
    for i in 0..=steps {
        let th = turns * std::f32::consts::TAU * i as f32 / steps as f32;
        let r = a * th;
        pts.push((ART / 2.0 + r * th.cos(), ART / 2.0 + r * th.sin()));
    }
    polyline(
        &mut pm,
        &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
        s2(2.3),
        &solid(pal.ink),
    );
    // radial callipers spanning one pitch
    let nc = 8 + rng.below(6);
    let jc = rng.below(nc);
    for j in 0..nc {
        let th = turns * std::f32::consts::TAU * (j as f32 + 1.0) / (nc as f32 + 1.0);
        let r_out = a * th;
        let r_in = (r_out - pitch).max(2.0);
        let (c, s) = (th.cos(), th.sin());
        let (x1, y1) = (ART / 2.0 + r_in * c, ART / 2.0 + r_in * s);
        let (x2, y2) = (ART / 2.0 + r_out * c, ART / 2.0 + r_out * s);
        let (paint, w) = if j == jc {
            (solid(pal.accent), 1.5)
        } else {
            (solid_a(pal.muted, 0.6), 1.0)
        };
        line(&mut pm, s2(x1), s2(y1), s2(x2), s2(y2), s2(w), &paint);
        // perpendicular end ticks
        let tick = 5.0;
        let (px, py) = (-s * tick, c * tick);
        line(&mut pm, s2(x1 - px), s2(y1 - py), s2(x1 + px), s2(y1 + py), s2(0.9), &paint);
        line(&mut pm, s2(x2 - px), s2(y2 - py), s2(x2 + px), s2(y2 + py), s2(0.9), &paint);
        let dotc = if j == jc { pal.accent } else { pal.muted };
        fill_circle(&mut pm, s2(x2), s2(y2), s2(1.6), &solid(dotc));
    }
    // pole + rim ring
    fill_circle(&mut pm, s2(ART / 2.0), s2(ART / 2.0), s2(2.0), &solid(pal.ink));
    stroke_circle(
        &mut pm,
        s2(ART / 2.0),
        s2(ART / 2.0),
        s2(256.0),
        s2(1.0),
        &solid_a(pal.muted, 0.3),
    );
    pm
}

// ------------------------------------------------------------------
// 10. curve_logspiral — LOGARITHMIC SPIRAL - CHAMBERED
//
// The nautilus: a logarithmic spiral walled in ink, partitioned by
// septa that stitch each whorl to the next (drawn every quarter
// turn, dotted at the joins). Chamber dots line the innermost whorl,
// the protoconch is ringed in accent, and a tangent stroke at the rim
// marks the direction of growth.

fn logspiral(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let b = rng.uniform_f32(0.085, 0.16);
    let turns = rng.uniform_f32(4.2, 6.4);
    let a = 250.0 / (b * turns * std::f32::consts::TAU).exp();
    let mut pts: Vec<(f32, f32)> = Vec::new();
    let steps = (turns * 260.0) as usize;
    for i in 0..=steps {
        let th = turns * std::f32::consts::TAU * i as f32 / steps as f32;
        let r = a * (b * th).exp();
        pts.push((ART / 2.0 + r * th.cos(), ART / 2.0 + r * th.sin()));
    }
    // septa: chords between consecutive whorls, quarter turn apart
    let sep_paint = solid_a(pal.muted, 0.8);
    let mut th = 0.55f32;
    while th + std::f32::consts::TAU < turns * std::f32::consts::TAU {
        let p = |ang: f32| {
            let r = a * (b * ang).exp();
            (ART / 2.0 + r * ang.cos(), ART / 2.0 + r * ang.sin())
        };
        let (x1, y1) = p(th);
        let (x2, y2) = p(th + std::f32::consts::TAU);
        line(&mut pm, s2(x1), s2(y1), s2(x2), s2(y2), s2(1.6), &sep_paint);
        fill_circle(&mut pm, s2(x1), s2(y1), s2(1.2), &sep_paint);
        fill_circle(&mut pm, s2(x2), s2(y2), s2(1.2), &sep_paint);
        th += std::f32::consts::FRAC_PI_2;
    }
    // the shell wall — calligraphic: hairline at the protoconch,
    // full weight at the opening
    let nseg = 12usize;
    let per = (pts.len() / nseg).max(8);
    let mut i = 0usize;
    let mut k = 0usize;
    while i + 1 < pts.len() {
        let end = (i + per).min(pts.len());
        let t = k as f32 / (nseg as f32 - 1.0);
        let w = 2.0 + 2.8 * t;
        let seg: Vec<(f32, f32)> = pts[i..end].iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(&mut pm, &seg, s2(w), &solid(pal.ink));
        i = end - 1;
        k += 1;
    }
    // chamber dots along the inner whorls
    let mut i = 0usize;
    while i * 12 < pts.len() * 3 / 5 {
        let (x, y) = pts[i * 12];
        fill_circle(&mut pm, s2(x), s2(y), s2(1.2), &solid_a(pal.muted, 0.8));
        i += 1;
    }
    // protoconch in accent
    if let Some(&(x, y)) = pts.first() {
        fill_circle(&mut pm, s2(x), s2(y), s2(2.2), &solid(pal.accent));
        stroke_circle(&mut pm, s2(x), s2(y), s2(5.0), s2(1.2), &solid_a(pal.accent, 0.8));
    }
    // growth tangent at the open end
    let n = pts.len();
    if n > 10 {
        let (xa, ya) = pts[n - 10];
        let (xb, yb) = pts[n - 1];
        let (dx, dy) = (xb - xa, yb - ya);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        line(
            &mut pm,
            s2(xb),
            s2(yb),
            s2(xb + dx / len * 26.0),
            s2(yb + dy / len * 26.0),
            s2(2.0),
            &solid(pal.accent),
        );
    }
    pm
}

// ------------------------------------------------------------------
// 11. curve_lissajous_lib — LISSAJOUS FIELD - 3X3 LIBRARY
//
// A library of nine Lissajous figures in a framed 3x3 grid:
// frequency ratios shuffled by seed, phase and side per figure drawn
// from the stream. One figure (the librarian's favourite) is inked
// in accent with a heavier stroke.

fn lissajous_lib(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ratios: [(f32, f32); 9] = [
        (1.0, 2.0),
        (2.0, 3.0),
        (3.0, 4.0),
        (3.0, 5.0),
        (4.0, 5.0),
        (5.0, 6.0),
        (1.0, 3.0),
        (2.0, 5.0),
        (5.0, 4.0),
    ];
    let order = rng.sample_indices(9, 9);
    let gap = 18.0f32;
    let cell = (PLATE - 2.0 * gap) / 3.0;
    let fav = rng.below(9);
    for idx in 0..9usize {
        let row = idx / 3;
        let col = idx % 3;
        let (fx, fy) = ratios[order[idx]];
        let delta = rng.uniform_f32(-1.2, 1.2);
        let ph = rng.uniform_f32(0.0, std::f32::consts::TAU);
        let swap = rng.bernoulli(0.5);
        let (ox, oy) = (
            M + col as f32 * (cell + gap) + cell / 2.0,
            M + row as f32 * (cell + gap) + cell / 2.0,
        );
        let s = cell * 0.42;
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for i in 0..=240 {
            let t = std::f32::consts::TAU * i as f32 / 240.0;
            let (u, v) = if swap {
                (fx * t + delta, fy * t + ph)
            } else {
                (fy * t + ph, fx * t + delta)
            };
            pts.push((ox + u.cos() * s, oy + v.sin() * s));
        }
        let (x0, y0) = (M + col as f32 * (cell + gap), M + row as f32 * (cell + gap));
        if idx == fav {
            stroke_rect(&mut pm, s2(x0), s2(y0), s2(cell), s2(cell), s2(1.1), &solid_a(pal.accent, 0.6));
            polyline(
                &mut pm,
                &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
                s2(2.4),
                &solid(pal.accent),
            );
        } else {
            stroke_rect(&mut pm, s2(x0), s2(y0), s2(cell), s2(cell), s2(1.0), &solid_a(pal.muted, 0.45));
            polyline(
                &mut pm,
                &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
                s2(1.7),
                &solid(pal.ink),
            );
        }
    }
    pm
}

// ------------------------------------------------------------------
// 12. curve_superformula — SUPERFORMULA ZOO - PARAMETER SWEEP
//
// Gielis' superformula in a parameter study: three rows sweep the
// petal count m (m0, m0+2, m0+4), and across each row the exponent
// n1 steps outward, so every figure differs by exactly one dial. Row
// tone steps down the stack; tick dots under each row count its
// petals; one figure is the accent specimen.

fn superformula(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m0: usize = 4 + 2 * rng.below(2); // 4 or 6 — even m closes cleanly
    let n2 = rng.uniform_f32(1.4, 2.8);
    let gapx = 16.0f32;
    let gapy = 30.0f32;
    let cw = (PLATE - 3.0 * gapx) / 4.0;
    let ch = (PLATE - 2.0 * gapy) / 3.0;
    let (ar, ac) = (rng.below(3), rng.below(4));
    for row in 0..3usize {
        let m = (m0 + 2 * row) as f32;
        for col in 0..4usize {
            let n1 = (0.32 + 0.34 * col as f32 + rng.uniform_f32(-0.05, 0.05)).max(0.18);
            let n3 = n2 * rng.uniform_f32(0.80, 1.25); // slight petal asymmetry
            let (ox, oy) = (
                M + col as f32 * (cw + gapx) + cw / 2.0,
                M + row as f32 * (ch + gapy) + ch / 2.0,
            );
            let mut maxr = 1e-6f32;
            let mut raw: Vec<(f32, f32)> = Vec::new();
            for i in 0..=280 {
                let phi = std::f32::consts::TAU * i as f32 / 280.0;
                let t = m * phi / 4.0;
                let base = t.cos().abs().powf(n2) + t.sin().abs().powf(n3);
                let r = if base < 1e-9 { 0.0 } else { base.powf(-1.0 / n1) };
                maxr = maxr.max(r);
                raw.push((r * phi.cos(), r * phi.sin()));
            }
            let s = cw.min(ch) * 0.46 / maxr;
            let pts: Vec<(f32, f32)> = raw.iter().map(|&(x, y)| (ox + x * s, oy + y * s)).collect();
            let tone = lerp(pal.ink, pal.muted, row as f64 / 2.0);
            let (paint, w) = if row == ar && col == ac {
                (solid(pal.accent), 2.6)
            } else {
                (solid(tone), 2.3)
            };
            polyline(&mut pm, &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(), s2(w), &paint);
            fill_circle(&mut pm, s2(ox), s2(oy), s2(1.3), &solid_a(pal.muted, 0.85));
        }
        // petal-count tick dots under the row
        let mcount = m0 + 2 * row;
        let y = M + row as f32 * (ch + gapy) + ch + 9.0;
        let total = mcount as f32 * 8.0;
        let x0 = ART / 2.0 - total / 2.0 + 4.0;
        for k in 0..mcount {
            fill_circle(&mut pm, s2(x0 + k as f32 * 8.0), s2(y), s2(1.2), &solid_a(pal.muted, 0.7));
        }
        // row separator hairline
        if row < 2 {
            let yl = M + (row + 1) as f32 * (ch + gapy) - gapy / 2.0;
            line(&mut pm, s2(M), s2(yl), s2(M + PLATE), s2(yl), s2(0.9), &solid_a(pal.muted, 0.3));
        }
    }
    pm
}

// ------------------------------------------------------------------
// 13. curve_epitrochoid — EPITROCHOID FAMILY - SPIRO SET
//
// Three hypotrochoids nested inside one another (the spirograph
// set), each scaled to its own shell. The outermost figure keeps
// its construction: the pitch ring of the rolling circle is
// ghosted, the rolling circle itself is drawn at one moment with its
// pen arm — accent at the pen point.

fn epitrochoid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let sets = [
        (5.0f32, 3.0f32, 7.0f32),
        (7.0, 4.0, 9.0),
        (9.0, 5.0, 11.0),
        (11.0, 6.0, 13.0),
        (5.0, 2.0, 8.0),
    ];
    let pick = rng.sample_indices(5, 3);
    let shells = [250.0f32, 178.0, 112.0];
    let rot = rng.uniform_f32(0.0, std::f32::consts::TAU);
    let mut first: Option<(f32, f32, f32, f32)> = None; // (R, r, d, scale)
    for i in 0..3usize {
        let (r_big, r_small, d) = sets[pick[i]];
        let per = std::f32::consts::TAU * r_small;
        let mut raw: Vec<(f32, f32)> = Vec::new();
        let steps = (per / 0.012) as usize;
        let mut maxr = 1e-6f32;
        for k in 0..=steps {
            let t = per * k as f32 / steps as f32;
            let x = (r_big - r_small) * t.cos() + d * ((r_big - r_small) / r_small * t).cos();
            let y = (r_big - r_small) * t.sin() - d * ((r_big - r_small) / r_small * t).sin();
            maxr = maxr.max((x * x + y * y).sqrt());
            raw.push((x, y));
        }
        let s = shells[i] / maxr;
        let (ca, sa) = (rot.cos(), rot.sin());
        let pts: Vec<(f32, f32)> = raw
            .iter()
            .map(|&(x, y)| {
                let (u, v) = (x * ca - y * sa, x * sa + y * ca);
                (ART / 2.0 + u * s, ART / 2.0 + v * s)
            })
            .collect();
        let tone = lerp(pal.ink, pal.muted, 0.18 * i as f64);
        polyline(
            &mut pm,
            &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
            s2(2.3 - 0.25 * i as f32),
            &solid(tone),
        );
        if i == 0 {
            first = Some((r_big, r_small, d, s));
        }
    }
    // construction ghosts for the outermost figure
    if let Some((r_big, r_small, d, s)) = first {
        let (ca, sa) = (rot.cos(), rot.sin());
        let pitch_r = (r_big - r_small) * s;
        stroke_circle(&mut pm, s2(ART / 2.0), s2(ART / 2.0), s2(pitch_r), s2(1.0), &solid_a(pal.muted, 0.35));
        // rolling circle at one moment + pen arm
        let t = 0.31 * std::f32::consts::TAU * r_small;
        let cx = (r_big - r_small) * t.cos();
        let cy = (r_big - r_small) * t.sin();
        let px = (r_big - r_small) * t.cos() + d * ((r_big - r_small) / r_small * t).cos();
        let py = (r_big - r_small) * t.sin() - d * ((r_big - r_small) / r_small * t).sin();
        let (ucx, vcy) = (cx * ca - cy * sa, cx * sa + cy * ca);
        let (upx, vpy) = (px * ca - py * sa, px * sa + py * ca);
        let (ccx, ccy) = (ART / 2.0 + ucx * s, ART / 2.0 + vcy * s);
        let (ppx, ppy) = (ART / 2.0 + upx * s, ART / 2.0 + vpy * s);
        stroke_circle(&mut pm, s2(ccx), s2(ccy), s2(r_small * s), s2(1.0), &solid_a(pal.muted, 0.5));
        fill_circle(&mut pm, s2(ccx), s2(ccy), s2(1.4), &solid(pal.muted));
        line(&mut pm, s2(ccx), s2(ccy), s2(ppx), s2(ppy), s2(1.0), &solid_a(pal.muted, 0.8));
        fill_circle(&mut pm, s2(ppx), s2(ppy), s2(2.4), &solid(pal.accent));
        stroke_circle(&mut pm, s2(ppx), s2(ppy), s2(5.5), s2(1.0), &solid_a(pal.accent, 0.7));
    }
    fill_circle(&mut pm, s2(ART / 2.0), s2(ART / 2.0), s2(1.8), &solid(pal.ink));
    pm
}

// ------------------------------------------------------------------
// 14. curve_clover — CLOVER KNOTS - TORUS PROJECTIONS
//
// A (p,q) torus knot projected onto the plate. The weave is honest:
// strands with smaller radius pass UNDER — drawn first — and the
// outer strands pass OVER, each over-strand preceded by a
// paper-coloured halo that cuts clean breaks in the under-strand.
// Ghost rings mark the torus extremes; accent at the knot's head.

fn clover(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let knots = [
        (2.0f32, 3.0f32),
        (3.0, 2.0),
        (2.0, 5.0),
        (5.0, 2.0),
        (3.0, 5.0),
        (5.0, 3.0),
    ];
    let (p, q) = knots[rng.below(knots.len())];
    let samples = 900usize;
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(samples + 1);
    for i in 0..=samples {
        let t = std::f32::consts::TAU * i as f32 / samples as f32;
        let rho = 2.0 + (q * t).cos();
        let x = rho * (p * t).cos();
        let y = rho * (p * t).sin();
        pts.push((x, y));
    }
    let s = 246.0 / 3.0; // rho peaks at 3.0
    let pts: Vec<(f32, f32)> = pts
        .iter()
        .map(|&(x, y)| (ART / 2.0 + x * s, ART / 2.0 + y * s))
        .collect();
    // torus ghost rings (rho in [1, 3])
    stroke_circle(&mut pm, s2(ART / 2.0), s2(ART / 2.0), s2(1.0 * s), s2(1.0), &solid_a(pal.muted, 0.35));
    stroke_circle(&mut pm, s2(ART / 2.0), s2(ART / 2.0), s2(3.0 * s), s2(1.0), &solid_a(pal.muted, 0.35));
    // chunk the strand and classify by mean radius
    let chunk = 7usize;
    let mut chunks: Vec<(usize, usize, f32)> = Vec::new(); // start, end, mean radius
    let mut i = 0usize;
    while i + 1 < pts.len() {
        let end = (i + chunk).min(pts.len());
        let mut sum = 0.0f32;
        for k in i..end {
            let dx = pts[k].0 - ART / 2.0;
            let dy = pts[k].1 - ART / 2.0;
            sum += (dx * dx + dy * dy).sqrt();
        }
        chunks.push((i, end, sum / (end - i) as f32));
        i = end - 1;
    }
    let mut radii: Vec<f32> = chunks.iter().map(|c| c.2).collect();
    radii.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = radii[radii.len() / 2];
    let ink = solid(pal.ink);
    let halo = solid(pal.paper);
    // under pass
    for &(a, b, rho) in chunks.iter() {
        if rho < median {
            let seg: Vec<(f32, f32)> = pts[a..b].iter().map(|&(x, y)| (s2(x), s2(y))).collect();
            polyline(&mut pm, &seg, s2(2.2), &ink);
        }
    }
    // over pass: all halos first, then ink, so chunk joints stay clean
    for &(a, b, rho) in chunks.iter() {
        if rho >= median {
            let seg: Vec<(f32, f32)> = pts[a..b].iter().map(|&(x, y)| (s2(x), s2(y))).collect();
            polyline(&mut pm, &seg, s2(6.2), &halo);
        }
    }
    for &(a, b, rho) in chunks.iter() {
        if rho >= median {
            let seg: Vec<(f32, f32)> = pts[a..b].iter().map(|&(x, y)| (s2(x), s2(y))).collect();
            polyline(&mut pm, &seg, s2(2.2), &ink);
        }
    }
    // knot head
    if let Some(&(x, y)) = pts.first() {
        fill_circle(&mut pm, s2(x), s2(y), s2(2.6), &solid(pal.accent));
        stroke_circle(&mut pm, s2(x), s2(y), s2(6.0), s2(1.0), &solid_a(pal.accent, 0.7));
    }
    pm
}

// ------------------------------------------------------------------
// 15. curve_bezier_mesh — BEZIER MESH - CONTROL WEAVE
//
// A 4x4 control net: every row becomes a cubic Bezier curve in ink,
// every column a muted crossing curve, and the control polygons are
// ghosted as hairlines with their points crossed — the drafting
// scaffold left visible. One row is the accent curve, its control
// crosses inked to match.

fn bezier_mesh(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rows = 4usize;
    let cols = 4usize;
    let jit = 14.0f32;
    let mut grid: Vec<Vec<(f32, f32)>> = Vec::new();
    for r in 0..rows {
        let mut row: Vec<(f32, f32)> = Vec::new();
        for c in 0..cols {
            row.push((
                M + PLATE * c as f32 / (cols - 1) as f32 + rng.uniform_f32(-jit, jit),
                M + PLATE * r as f32 / (rows - 1) as f32 + rng.uniform_f32(-jit, jit),
            ));
        }
        grid.push(row);
    }
    let ar = rng.below(rows);
    // control polygons ghosted first
    let ghost = solid_a(pal.muted, 0.32);
    for r in 0..rows {
        let poly: Vec<(f32, f32)> = grid[r].iter().map(|&(x, y)| (s2(x), s2(y))).collect();
        polyline(&mut pm, &poly, s2(0.9), &ghost);
    }
    // control point crosses
    for r in 0..rows {
        for c in 0..cols {
            let (x, y) = grid[r][c];
            let paint = if r == ar { solid_a(pal.accent, 0.85) } else { solid_a(pal.muted, 0.7) };
            line(&mut pm, s2(x - 4.0), s2(y), s2(x + 4.0), s2(y), s2(1.0), &paint);
            line(&mut pm, s2(x), s2(y - 4.0), s2(x), s2(y + 4.0), s2(1.0), &paint);
        }
    }
    // column curves (muted crossing weave)
    let col_paint = solid_a(lerp(pal.ink, pal.muted, 0.35), 0.8);
    for c in 0..cols {
        let ctrl: Vec<(f32, f32)> = (0..rows).map(|r| grid[r][c]).collect();
        let pts = cubic(ctrl[0], ctrl[1], ctrl[2], ctrl[3], 48);
        polyline(&mut pm, &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(), s2(1.5), &col_paint);
    }
    // row curves (ink, one accent)
    for r in 0..rows {
        let ctrl = grid[r].clone();
        let pts = cubic(ctrl[0], ctrl[1], ctrl[2], ctrl[3], 48);
        let (paint, w) = if r == ar {
            (solid(pal.accent), 2.9)
        } else {
            (solid(pal.ink), 2.3)
        };
        polyline(&mut pm, &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(), s2(w), &paint);
    }
    corner_ticks(&mut pm, pal, 0.55);
    pm
}

// ------------------------------------------------------------------
// 16. curve_harmonic — HARMONIC CURVE STACK - FOURIER PENCIL
//
// A Fourier pencil of orders: row k of the stack is the composite of
// the first k harmonics (amplitudes 1/j^p, phases drawn once from the
// stream so every row NESTS — row k+1 is row k plus one more term).
// Tone steps down the stack; the highest order is the accent line.

fn harmonic(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let k = 14 + rng.below(4);
    let gap = PLATE / k as f32;
    let p = rng.uniform_f32(1.25, 1.75);
    let lambda = PLATE / rng.uniform_f32(2.0, 3.4);
    let amp = gap * 0.16;
    let phases: Vec<f32> = (0..k).map(|_| rng.uniform_f32(0.0, std::f32::consts::TAU)).collect();
    let samples = 190usize;
    for row in 0..k {
        let row_y = M + gap * (row as f32 + 0.5);
        let order = row + 1;
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(samples + 1);
        for i in 0..=samples {
            let x = M + PLATE * i as f32 / samples as f32;
            let mut y = 0.0f32;
            for j in 0..order {
                let f = (j + 1) as f32;
                y += (1.0 / f.powf(p)) * (std::f32::consts::TAU * f * x / lambda + phases[j]).sin();
            }
            pts.push((x, row_y + amp * y));
        }
        let last = row == k - 1;
        let tone = if last {
            pal.accent
        } else {
            lerp(pal.ink, pal.muted, row as f64 / (k - 1) as f64)
        };
        polyline(
            &mut pm,
            &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
            s2(if last { 2.1 } else { 1.5 }),
            &solid(tone),
        );
    }
    // left rail with a tick at every order
    let rail = solid_a(pal.muted, 0.5);
    line(&mut pm, s2(M - 10.0), s2(M + gap / 2.0), s2(M - 10.0), s2(M + PLATE - gap / 2.0), s2(1.0), &rail);
    for row in 0..k {
        let y = M + gap * (row as f32 + 0.5);
        fill_circle(&mut pm, s2(M - 10.0), s2(y), s2(1.0), &rail);
    }
    pm
}

// ------------------------------------------------------------------
// 17. curve_cycloid — CYCLOID FIELD - GENERATING POINTS
//
// The rolling circle throws a fan of pens: on each band of the plate
// a family of trochoids (curtate, common, prolate) traced by pens at
// different arm lengths on the same wheel — one band inked as the
// specimen, the others kept as lighter studies. Every band carries
// its road, its ground-contact dots, its rolling circle drawn at two
// moments with the pen arm to the trace, and the generating points
// dotted along the specimen. One pen point is the accent.

fn cycloid(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let center_f = [0.62f32, 1.0, 1.42]; // curtate / cycloid / prolate
    let main = rng.below(3); // which band is the inked specimen
    let r = rng.uniform_f32(60.0, 88.0);
    let arches = 2 + rng.below(2); // 2 or 3
    let t_end = std::f32::consts::TAU * arches as f32;
    let steps = ((t_end / 0.02) as usize).max(64);
    let curve = |f: f32| -> Vec<(f32, f32)> {
        let mut v: Vec<(f32, f32)> = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let t = t_end * i as f32 / steps as f32;
            v.push((r * (t - f * t.sin()), r * (1.0 - f * t.cos())));
        }
        v
    };
    let bands = 3usize;
    let band_h = PLATE / bands as f32;
    let nw = 2 + rng.below(2); // wheels per band
    let acc_w = rng.below(nw);
    // band separators
    let sep = solid_a(pal.muted, 0.30);
    for bi in 1..bands {
        let y = M + band_h * bi as f32;
        line(&mut pm, s2(M), s2(y), s2(M + PLATE), s2(y), s2(0.9), &sep);
    }
    for bi in 0..bands {
        let f = center_f[bi];
        let band_top = M + band_h * bi as f32;
        let base_y = band_top + band_h * 0.82; // the road the wheel rolls on
        // the fan: pen arm lengths around the band's case
        let fs = [f - 0.17, f, f + 0.17];
        let mut raws: Vec<Vec<(f32, f32)>> = Vec::new();
        let mut all: Vec<(f32, f32)> = Vec::new();
        for &ff in fs.iter() {
            let c = curve(ff);
            all.extend(c.iter().copied());
            raws.push(c);
        }
        let (x0, _y0, x1, y1) = bbox(&all);
        let span_x = (x1 - x0).max(1e-6);
        let s = ((PLATE * 0.94) / span_x).min((band_h * 0.60) / y1.max(1e-6));
        let xoff = M + (PLATE - span_x * s) / 2.0 - x0 * s;
        let map = |q: &(f32, f32)| -> (f32, f32) { (xoff + q.0 * s, base_y - q.1 * s) };
        // road + ground-contact dots
        let (rx0, _) = map(&raws[1][0]);
        let (rx1, _) = map(&raws[1][raws[1].len() - 1]);
        line(
            &mut pm,
            s2(rx0 - 8.0),
            s2(base_y),
            s2(rx1 + 8.0),
            s2(base_y),
            s2(1.2),
            &solid(lerp(pal.ink, pal.muted, 0.45)),
        );
        for k in 0..=arches {
            let (mx, my) = map(&(r * k as f32 * std::f32::consts::TAU, 0.0));
            fill_circle(&mut pm, s2(mx), s2(my), s2(1.5), &solid(pal.ink));
        }
        // the fan of traces
        let is_main = bi == main;
        for (ci, raw) in raws.iter().enumerate() {
            let pts: Vec<(f32, f32)> = raw.iter().map(|q| map(q)).collect();
            let dev: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect();
            let (paint, w) = if is_main {
                if ci == 1 {
                    (solid(pal.ink), 3.0f32)
                } else {
                    (solid(lerp(pal.ink, pal.muted, 0.40)), 2.1f32)
                }
            } else {
                (solid(lerp(pal.ink, pal.muted, 0.55)), 1.7f32)
            };
            polyline(&mut pm, &dev, s2(w), &paint);
            // generating points: beads punched along each trace
            if w >= 2.0 {
                let stride = (steps / 16).max(3);
                let mut gi = 0usize;
                while gi < pts.len() {
                    fill_circle(
                        &mut pm,
                        s2(pts[gi].0),
                        s2(pts[gi].1),
                        s2(0.8),
                        &solid_a(lerp(pal.ink, pal.muted, 0.72), 0.9),
                    );
                    gi += stride;
                }
            }
        }
        // generating wheels with their pen arms
        let furniture = solid(lerp(pal.ink, pal.muted, 0.30));
        for wi in 0..nw {
            let t = t_end * (0.18 + 0.64 * wi as f32 / (nw - 1) as f32);
            let (cx, cy) = map(&(r * t, r));
            let rw = r * s;
            stroke_circle(&mut pm, s2(cx), s2(cy), s2(rw), s2(1.2), &furniture);
            fill_circle(&mut pm, s2(cx), s2(cy), s2(1.3), &furniture);
            let (px, py) = map(&(r * (t - f * t.sin()), r * (1.0 - f * t.cos())));
            line(&mut pm, s2(cx), s2(cy), s2(px), s2(py), s2(1.1), &furniture);
            if is_main && wi == acc_w {
                fill_circle(&mut pm, s2(px), s2(py), s2(2.8), &solid(pal.accent));
                stroke_circle(&mut pm, s2(px), s2(py), s2(6.5), s2(1.1), &solid_a(pal.accent, 0.7));
            } else {
                fill_circle(&mut pm, s2(px), s2(py), s2(1.8), &solid(pal.ink));
            }
        }
    }
    pm
}

// ------------------------------------------------------------------
// 18. curve_cassini — CASSINI OVALS - LEVEL SETS
//
// Cassini's ovals as a level-set family about two foci: the level
// sweeps from two separate lobes, through the lemniscate (drawn in
// accent — the critical level), out to round ovals that swallow the
// foci. Foci are dotted and ringed.

fn cassini(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let c = rng.uniform_f32(80.0, 120.0);
    let k = 9 + rng.below(5); // levels
    let mut level_pts: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut max_r = 1e-6f32;
    let mut lemniscate = 0usize;
    let mut best_diff = f32::MAX;
    for j in 0..k {
        let b = c * (-0.45 + 1.62 * j as f32 / (k as f32 - 1.0)).exp();
        if (b - c).abs() < best_diff {
            best_diff = (b - c).abs();
            lemniscate = j;
        }
        let mut path: Vec<(f32, f32)> = Vec::new();
        for i in 0..=720 {
            let th = std::f32::consts::TAU * i as f32 / 720.0;
            let s2a = (2.0 * th).sin();
            let disc = b * b * b * b - c * c * c * c * s2a * s2a;
            if disc < 0.0 {
                path.push((f32::NAN, f32::NAN)); // gap sentinel
                continue;
            }
            let r2 = c * c * (2.0 * th).cos() + disc.sqrt();
            if r2 <= 0.0 {
                path.push((f32::NAN, f32::NAN));
                continue;
            }
            let r = r2.sqrt();
            max_r = max_r.max(r);
            path.push((r * th.cos(), r * th.sin()));
        }
        level_pts.push(path);
    }
    // draw levels, splitting at NaN sentinels
    let s = 250.0 / max_r;
    for (j, path) in level_pts.iter().enumerate() {
        let is_lem = j == lemniscate;
        let tone = if is_lem {
            pal.accent
        } else {
            lerp(pal.ink, pal.muted, j as f64 / (k - 1) as f64)
        };
        let w = if is_lem { 2.4 } else { 1.7 };
        let mut run: Vec<(f32, f32)> = Vec::new();
        let mut flushed = path.clone();
        flushed.push((f32::NAN, f32::NAN)); // terminal flush
        for &(x, y) in flushed.iter() {
            if x.is_nan() || y.is_nan() {
                if run.len() >= 2 {
                    let dev: Vec<(f32, f32)> = run
                        .iter()
                        .map(|&(px, py)| (s2(ART / 2.0 + px * s), s2(ART / 2.0 + py * s)))
                        .collect();
                    polyline(&mut pm, &dev, s2(w), &solid(tone));
                }
                run.clear();
            } else {
                run.push((x, y));
            }
        }
    }
    // foci
    for &sx in [-1.0f32, 1.0f32].iter() {
        let x = ART / 2.0 + sx * c * s;
        fill_circle(&mut pm, s2(x), s2(ART / 2.0), s2(2.2), &solid(pal.ink));
        stroke_circle(&mut pm, s2(x), s2(ART / 2.0), s2(5.5), s2(1.0), &solid_a(pal.muted, 0.5));
    }
    pm
}

// ------------------------------------------------------------------
// 19. curve_tractrix — TRACTRIX PSEUDO-SPHERE - PURSUIT
//
// The pursuit curve of a dragged object: a fan of leashes starts on
// the left edge and each is pulled along the same horizontal axis
// until it lands tangent to it. One middle curve has its leash
// illustrated dotted at four moments; the landing point of the last
// curve is the accent.

fn tractrix(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 12 + rng.below(5); // 12..16
    let axis_y = M + PLATE * 0.86;
    let x0 = M + 30.0;
    let x_end = M + PLATE - 26.0;
    let step = 1.6f32;
    let mut paths: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut pullers: Vec<Vec<(f32, f32)>> = Vec::new();
    for i in 0..n {
        let sy = M + 44.0 + (axis_y - M - 78.0) * i as f32 / (n - 1) as f32;
        let leash = axis_y - sy;
        let (mut px, mut py) = (x0, sy);
        let mut puller_x = x0;
        let mut path = vec![(px, py)];
        let mut pr = vec![(puller_x, axis_y)];
        let mut guard = 0;
        while puller_x < x_end && py < axis_y - 1.0 && guard < 600 {
            guard += 1;
            puller_x += step;
            let dx = px - puller_x;
            let dy = py - axis_y;
            let d = (dx * dx + dy * dy).sqrt().max(1e-6);
            px = puller_x + leash * dx / d;
            py = axis_y + leash * dy / d;
            path.push((px, py));
            pr.push((puller_x, axis_y));
        }
        paths.push(path);
        pullers.push(pr);
    }
    // the axis
    line(&mut pm, s2(M + 6.0), s2(axis_y), s2(x_end + 16.0), s2(axis_y), s2(1.1), &solid_a(pal.muted, 0.6));
    // curves
    for (i, path) in paths.iter().enumerate() {
        let tone = lerp(pal.ink, pal.muted, i as f64 / (n - 1) as f64 * 0.85);
        polyline(
            &mut pm,
            &path.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
            s2(2.3),
            &solid(tone),
        );
        let (sx, sy) = path[0];
        fill_circle(&mut pm, s2(sx), s2(sy), s2(1.6), &solid_a(pal.muted, 0.8));
        // post tick on the start rail
        line(&mut pm, s2(x0 - 14.0), s2(sy), s2(sx), s2(sy), s2(1.0), &solid_a(pal.muted, 0.55));
    }
    // the start rail: the posts every drag begins from
    let rail_x = x0 - 8.0;
    let y_top = paths.first().map(|p| p[0].1).unwrap_or(M + 44.0);
    let y_bot = paths.last().map(|p| p[0].1).unwrap_or(axis_y - 34.0);
    line(&mut pm, s2(rail_x), s2(y_top), s2(rail_x), s2(y_bot), s2(1.1), &solid_a(pal.muted, 0.6));
    // dotted leash illustration on a middle curve
    let mid = n / 2;
    let (path, pr) = (&paths[mid], &pullers[mid]);
    let lp = solid_a(pal.muted, 0.85);
    for w in 0..5usize {
        let idx = ((path.len() - 1) as f32 * (0.15 + 0.18 * w as f32)) as usize;
        let (ox, oy) = path[idx];
        let (qx, qy) = pr[idx];
        for t in 1..7 {
            let u = t as f32 / 7.0;
            fill_circle(&mut pm, s2(ox + (qx - ox) * u), s2(oy + (qy - oy) * u), s2(1.0), &lp);
        }
        line(&mut pm, s2(qx - 3.0), s2(qy - 5.0), s2(qx + 3.0), s2(qy + 5.0), s2(1.1), &lp);
    }
    // landing accent: the last curve's tangent landing
    if let Some(last) = paths.last() {
        if let Some(&(lx, ly)) = last.last() {
            fill_circle(&mut pm, s2(lx), s2(ly), s2(2.4), &solid(pal.accent));
            stroke_circle(&mut pm, s2(lx), s2(ly), s2(6.0), s2(1.1), &solid_a(pal.accent, 0.7));
        }
    }
    pm
}

// ------------------------------------------------------------------
// 20. curve_cursive — CURSIVE STROKE - PARAMETRIC WRITING
//
// One continuous calligraphic stroke writes across the whole plate:
// a boustrophedon of bezier loops whose width swells and thins with
// pen pressure (a pulse along the arc length). No pen lifts, one
// accent period at the stroke's end.

fn cursive(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let rows = 5 + rng.below(3);
    let gap = PLATE / rows as f32;
    let xstep = rng.uniform_f32(34.0, 46.0);
    let amp = rng.uniform_f32(5.0, 13.0);
    let lambda = rng.uniform_f32(120.0, 220.0);
    let phase = rng.uniform_f32(0.0, std::f32::consts::TAU);
    let mut anchors: Vec<(f32, f32)> = Vec::new();
    for r in 0..rows {
        let y0 = M + gap * (r as f32 + 0.5);
        let dir = if r % 2 == 0 { 1.0 } else { -1.0 };
        let x_start = if dir > 0.0 { M + 14.0 } else { M + PLATE - 14.0 };
        let span = PLATE - 28.0;
        let count = (span / xstep).max(4.0) as usize;
        for k in 0..=count {
            let x = x_start + dir * span * k as f32 / count as f32;
            let y = y0
                + amp * (std::f32::consts::TAU * x / lambda + phase + r as f32 * 1.3).sin()
                + rng.uniform_f32(-3.0, 3.0);
            anchors.push((x, y));
        }
        // loop-out transition to the next line
        if r + 1 < rows {
            let (xe, ye) = *anchors.last().unwrap();
            let y1 = M + gap * (r as f32 + 1.5);
            anchors.push((xe + dir * 14.0, ye + (y1 - ye) * 0.55));
        }
    }
    // bezier ribbon with pen-pressure widths
    let pulses = (anchors.len() as f32 * rng.uniform_f32(0.35, 0.55)).max(6.0);
    let bulge = rng.uniform_f32(7.0, 20.0);
    let mut points: Vec<(f32, f32)> = Vec::new();
    points.push(anchors[0]);
    let nseg = anchors.len() - 1;
    for i in 0..nseg {
        let a = anchors[i];
        let b = anchors[i + 1];
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (ux, uy) = (dx / len, dy / len);
        let py_ = -uy;
        let px_ = ux;
        let s1 = rng.uniform_f32(0.35, 1.0) * bulge * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let s2 = rng.uniform_f32(0.35, 1.0) * bulge * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let c1 = (a.0 + ux * len * 0.35 + py_ * s1, a.1 + uy * len * 0.35 + px_ * s1);
        let c2 = (b.0 - ux * len * 0.35 + py_ * s2, b.1 - uy * len * 0.35 + px_ * s2);
        let seg = cubic(a, c1, c2, b, 12);
        for &(x, y) in seg.iter().skip(1) {
            points.push((x, y));
        }
    }
    let total = points.len().max(2);
    for i in 0..total - 1 {
        let u = i as f32 / total as f32;
        let press = (std::f32::consts::PI * u * pulses).sin().abs().powf(0.85);
        let w = 1.2 + 3.4 * press;
        let tone = lerp(pal.ink, pal.muted, (0.10 + 0.18 * (std::f32::consts::PI * u * 2.2).sin().abs()) as f64);
        let (x0, y0) = points[i];
        let (x1, y1) = points[i + 1];
        line(&mut pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), &solid(tone));
    }
    // terminal period
    let (ex, ey) = points[total - 1];
    fill_circle(&mut pm, s2(ex), s2(ey), s2(3.0), &solid(pal.accent));
    let (sx, sy) = points[0];
    fill_circle(&mut pm, s2(sx), s2(sy), s2(1.8), &solid(pal.ink));
    pm
}

// ------------------------------------------------------------------
// 21. curve_serpentine_walls — SERPENTINE WALLS - SERPENT PATH
//
// Nested serpentine garden walls: thick sine strokes stacked band by
// band, each phase-shifted so the walls weave against their
// neighbours. A single accent ball sits in one channel — the puzzle's
// traveller. Corner ticks keep the surveyor's frame.

fn serpentine_walls(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let k = 7 + rng.below(4); // 7..10
    let gap = PLATE / k as f32;
    let w = (gap * 0.42).clamp(7.0, 16.0);
    let mut bands: Vec<Vec<(f32, f32)>> = Vec::new();
    for i in 0..k {
        let y_i = M + gap * (i as f32 + 0.5);
        let a_i = gap * rng.uniform_f32(0.30, 0.42);
        let lambda = rng.uniform_f32(150.0, 260.0);
        let phi = i as f32 * std::f32::consts::TAU / k as f32 + rng.uniform_f32(-0.35, 0.35);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let steps = 120usize;
        for s in 0..=steps {
            let x = M + 4.0 + (PLATE - 8.0) * s as f32 / steps as f32;
            pts.push((x, y_i + a_i * (std::f32::consts::TAU * x / lambda + phi).sin()));
        }
        bands.push(pts.clone());
        let tone = if i % 2 == 0 {
            pal.ink
        } else {
            lerp(pal.ink, pal.muted, 0.62)
        };
        polyline(
            &mut pm,
            &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
            s2(w),
            &solid(tone),
        );
    }
    // the traveller: an accent ball resting in one channel
    let j = 1 + rng.below(k - 2);
    let bx = rng.uniform_f32(M + 60.0, M + PLATE - 60.0);
    let sample_band = |pts: &Vec<(f32, f32)>, xq: f32| -> f32 {
        let n = pts.len();
        if n == 0 {
            return 0.0;
        }
        let idx = ((xq - pts[0].0) / (pts[n - 1].0 - pts[0].0).max(1e-6) * (n - 1) as f32).round() as isize;
        let idx = idx.clamp(0, (n - 1) as isize) as usize;
        pts[idx].1
    };
    let y_lo = sample_band(&bands[j], bx);
    let y_hi = sample_band(&bands[j + 1], bx);
    let by = (y_lo + y_hi) / 2.0;
    fill_circle(&mut pm, s2(bx), s2(by), s2((gap * 0.20).clamp(3.5, 7.0)), &solid(pal.accent));
    corner_ticks(&mut pm, pal, 0.5);
    pm
}

// ------------------------------------------------------------------
// 22. curve_lace_zigzag — LACE TRIANGLE - ZIGZAG APERTURE
//
// Zigzag bands woven tight across the plate, each band punched with
// circular apertures at its vertices — the holes cut in paper colour
// and rimmed with a hairline ring, like punched tin lace. One
// aperture wears the accent rim.

fn lace_zigzag(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let b = 6 + rng.below(4); // 6..9
    let gap = PLATE / b as f32;
    let w = (gap * 0.46).clamp(6.0, 15.0);
    let mut apertures: Vec<(f32, f32)> = Vec::new();
    for i in 0..b {
        let y_i = M + gap * (i as f32 + 0.5);
        let a = gap * rng.uniform_f32(0.26, 0.38);
        let period = rng.uniform_f32(46.0, 66.0);
        let x_off = rng.uniform_f32(0.0, period / 2.0);
        let up_first = rng.bernoulli(0.5);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let mut x = M + 6.0 + x_off;
        let mut v = 0usize;
        while x < M + PLATE - 6.0 {
            let y = if (v % 2 == 0) == up_first { y_i - a } else { y_i + a };
            pts.push((x, y));
            x += period / 2.0;
            v += 1;
        }
        let tone = if i % 2 == 0 {
            pal.ink
        } else {
            lerp(pal.ink, pal.muted, 0.55)
        };
        polyline(
            &mut pm,
            &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
            s2(w),
            &solid(tone),
        );
        // choose apertures at interior vertices
        let na = 2 + rng.below(3);
        if pts.len() > 6 {
            for _ in 0..na {
                let idx = 2 + rng.below(pts.len() - 4);
                apertures.push(pts[idx]);
            }
        }
    }
    // cut the holes (paper fill), then rim them
    let r_hole = w * 0.74;
    let rim = solid(pal.ink);
    let acc_idx = rng.below(apertures.len().max(1));
    for (ai, &(x, y)) in apertures.iter().enumerate() {
        fill_circle(&mut pm, s2(x), s2(y), s2(r_hole), &solid(pal.paper));
        if ai == acc_idx {
            stroke_circle(&mut pm, s2(x), s2(y), s2(r_hole), s2(1.7), &solid(pal.accent));
        } else {
            stroke_circle(&mut pm, s2(x), s2(y), s2(r_hole), s2(1.1), &rim);
        }
        fill_circle(&mut pm, s2(x), s2(y), s2(1.0), &solid_a(pal.muted, 0.8));
    }
    pm
}

// ------------------------------------------------------------------
// 23. curve_meander — GREEK MEANDER - KEY FRET
//
// Key-fret bands: squared spiral units whose long entry strokes
// descend from one frame, interleaved with their 180-degree twins
// (entry strokes rising from the other) — the two strands interlock
// at the corners. One unit is inked in accent.

fn meander(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let bands = 3 + rng.below(2); // 3 or 4
    let band_h = PLATE / bands as f32;
    let u = band_h * 0.52;
    let n_u = (PLATE / u) as usize;
    let total_w = n_u as f32 * u;
    let x0 = M + (PLATE - total_w) / 2.0;
    let w = (u * 0.13).clamp(2.6, 4.6);
    // unit spiral in [0,1]^2 (y down), entry tail hanging past the unit
    let sp: [(f32, f32); 8] = [
        (0.10, 1.46),
        (0.10, 0.06),
        (0.88, 0.06),
        (0.88, 0.66),
        (0.28, 0.66),
        (0.28, 0.28),
        (0.56, 0.28),
        (0.56, 0.46),
    ];
    let acc_band = rng.below(bands);
    let acc_unit = rng.below(n_u);
    for b in 0..bands {
        let y_band = M + band_h * b as f32;
        let y_off = y_band + (band_h - u) / 2.0;
        // band frames
        let frame = solid_a(pal.muted, 0.55);
        line(&mut pm, s2(x0), s2(y_band + 2.0), s2(x0 + total_w), s2(y_band + 2.0), s2(1.0), &frame);
        line(
            &mut pm,
            s2(x0),
            s2(y_band + band_h - 2.0),
            s2(x0 + total_w),
            s2(y_band + band_h - 2.0),
            s2(1.0),
            &frame,
        );
        let parity = b % 2;
        for j in 0..n_u {
            let cx = x0 + j as f32 * u;
            let twin = (j + parity) % 2 == 1;
            let pts: Vec<(f32, f32)> = sp
                .iter()
                .map(|&(sx, sy)| {
                    let (ux, uy) = if twin { (1.0 - sx, 1.0 - sy) } else { (sx, sy) };
                    (cx + ux * u, y_off + uy * u)
                })
                .collect();
            let is_acc = b == acc_band && j == acc_unit;
            let (paint, lw) = if is_acc {
                (solid(pal.accent), w * 1.15)
            } else if twin {
                (solid(lerp(pal.ink, pal.muted, 0.55)), w * 0.92)
            } else {
                (solid(pal.ink), w)
            };
            polyline(&mut pm, &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(), s2(lw), &paint);
        }
    }
    corner_ticks(&mut pm, pal, 0.5);
    pm
}

// ------------------------------------------------------------------
// 24. curve_guilloche — GUILLOCHE ROSETTE - ENGRAVER LATHE
//
// Engine-turning: sine-modulated rings (each its own frequency and
// phase, drawn hairline-fine) interlaced with a chord envelope —
// lines stitched from an outer to an inner ring at a fixed offset,
// the classic banknote rosette. The centre holds a small accent
// rosette and dot.

fn guilloche(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n_r = 5 + rng.below(2); // 5 or 6
    let ks: Vec<usize> = {
        let pool = [8usize, 10, 12, 14, 16, 18, 22, 26];
        let idx = rng.sample_indices(pool.len(), n_r);
        idx.iter().map(|&i| pool[i]).collect()
    };
    // chord envelope first (underneath)
    let r_out = 254.0f32;
    let r_in = rng.uniform_f32(150.0, 190.0);
    let nc = 56 + rng.below(24);
    let off = 12 + rng.below(7);
    let chord = solid_a(pal.muted, 0.30);
    for j in 0..nc {
        let a1 = std::f32::consts::TAU * j as f32 / nc as f32;
        let a2 = std::f32::consts::TAU * (j + off) as f32 / nc as f32;
        line(
            &mut pm,
            s2(ART / 2.0 + r_out * a1.cos()),
            s2(ART / 2.0 + r_out * a1.sin()),
            s2(ART / 2.0 + r_in * a2.cos()),
            s2(ART / 2.0 + r_in * a2.sin()),
            s2(0.8),
            &chord,
        );
    }
    // sine rings
    for i in 0..n_r {
        let rr = 104.0 + (250.0 - 104.0) * i as f32 / (n_r - 1) as f32;
        let a = rng.uniform_f32(5.0, 12.0);
        let phi = rng.uniform_f32(0.0, std::f32::consts::TAU);
        let kfreq = ks[i] as f32;
        let tone = lerp(pal.ink, pal.muted, 0.08 * i as f64);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for s in 0..=540 {
            let th = std::f32::consts::TAU * s as f32 / 540.0;
            let r = rr + a * (kfreq * th + phi).sin();
            pts.push((ART / 2.0 + r * th.cos(), ART / 2.0 + r * th.sin()));
        }
        polyline(
            &mut pm,
            &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
            s2(1.3),
            &solid(tone),
        );
    }
    // centre accent rosette
    let phi = rng.uniform_f32(0.0, std::f32::consts::TAU);
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for s in 0..=240 {
        let th = std::f32::consts::TAU * s as f32 / 240.0;
        let r = 30.0 + 7.0 * (8.0 * th + phi).sin();
        pts.push((ART / 2.0 + r * th.cos(), ART / 2.0 + r * th.sin()));
    }
    polyline(
        &mut pm,
        &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
        s2(1.4),
        &solid(pal.accent),
    );
    fill_circle(&mut pm, s2(ART / 2.0), s2(ART / 2.0), s2(1.8), &solid(pal.accent));
    pm
}

// ------------------------------------------------------------------
// 25. curve_ellipse_weave — WOVEN ELLIPSES - ROTATION FAMILY
//
// A family of equal ellipses rotated about the common centre: the
// under-strands (even indices) go down first, the over-strands are
// drawn after with a paper halo so they visibly cross OVER — a woven
// mesh of curves, with accent dots at two ellipses' major-axis ends.

fn ellipse_weave(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let n = 9 + rng.below(5); // 9..13
    let a = rng.uniform_f32(240.0, 252.0);
    let b = a * rng.uniform_f32(0.36, 0.52);
    let (cx, cy) = (
        ART / 2.0 + rng.uniform_f32(-5.0, 5.0),
        ART / 2.0 + rng.uniform_f32(-5.0, 5.0),
    );
    let mut rings: Vec<Vec<(f32, f32)>> = Vec::new();
    for i in 0..n {
        let th_i = std::f32::consts::PI * i as f32 / n as f32 + rng.uniform_f32(-0.03, 0.03);
        let (c, s) = (th_i.cos(), th_i.sin());
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for k in 0..=160 {
            let t = std::f32::consts::TAU * k as f32 / 160.0;
            let (ex, ey) = (a * t.cos(), b * t.sin());
            pts.push((cx + ex * c - ey * s, cy + ex * s + ey * c));
        }
        rings.push(pts);
    }
    let halo = solid(pal.paper);
    // under pass
    for (i, pts) in rings.iter().enumerate() {
        if i % 2 == 0 {
            let tone = lerp(pal.ink, pal.muted, 0.35);
            polyline(
                &mut pm,
                &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
                s2(1.7),
                &solid_a(tone, 0.95),
            );
        }
    }
    // over pass (paper halo cuts the weave)
    for (i, pts) in rings.iter().enumerate() {
        if i % 2 == 1 {
            polyline(
                &mut pm,
                &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
                s2(5.6),
                &halo,
            );
        }
    }
    for (i, pts) in rings.iter().enumerate() {
        if i % 2 == 1 {
            polyline(
                &mut pm,
                &pts.iter().map(|&(x, y)| (s2(x), s2(y))).collect::<Vec<_>>(),
                s2(2.3),
                &solid(pal.ink),
            );
        }
    }
    // accent extremes on two strands
    for &i in [rng.below(n), rng.below(n)].iter() {
        let pts = &rings[i];
        if !pts.is_empty() {
            let (x, y) = pts[0];
            fill_circle(&mut pm, s2(x), s2(y), s2(2.5), &solid(pal.accent));
            let (xe, ye) = pts[80];
            fill_circle(&mut pm, s2(xe), s2(ye), s2(2.5), &solid(pal.accent));
        }
    }
    fill_circle(&mut pm, s2(cx), s2(cy), s2(1.6), &solid(pal.ink));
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
