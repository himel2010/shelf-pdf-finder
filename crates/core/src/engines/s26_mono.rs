//! FAMILY: mono — printmaking & engraving.
//!
//! DESIGN LANGUAGE (what every engine in this family shares):
//!   * ink on paper craft; line = tone (hatching systems, stipple, grain)
//!   * plate marks, registration, tool signatures — the printshop story
//!   * hierarchy of stroke weights governed by burin logic (hairline to bold)
//!   * deliberate margins; one accent moment per plate; figure-ground clarity
//!
//! Every engine must be a DISTINCT algorithm (not a parameter tweak of
//! another engine in this file) and must draw seeded variation from the
//! Pcg64 stream so different books get different pulls.

use crate::canvas::{
    blit_coverage, contour_segments, fbm, fill_circle, fill_rect, line, polyline, quad_edge_points,
    solid, solid_a, stroke_circle, stroke_rect,
};
use crate::palette::{lerp, Palette};
use crate::pcg::Pcg64;
use super::{EngineDef, art_pixmap, s2, ART, SS};
use tiny_skia::Pixmap;

// const FAMILY: &str = "mono";
// const FAMILY_LABEL: &str = "PRINTMAKING & ENGRAVING";

pub static DEFS: &[EngineDef] = &[
        EngineDef {
            name: "mono_engrave_line",
            label: "BURIN FIELD - LINE TONE SWEEP",
            families: &["sepia", "rye", "warmgray", "ivory"],
            draw: engrave_line,
        },
        EngineDef {
            name: "mono_crosshatch",
            label: "CROSSHATCH SPHERE - 3 TONE PATCHES",
            families: &["bone", "ivory", "sepia", "noir"],
            draw: crosshatch,
        },
        EngineDef {
            name: "mono_stipple",
            label: "STIPPLE GRADE - DOT DENSITY SPHERE",
            families: &["sepia", "rye", "ivory", "warmgray"],
            draw: stipple,
        },
        EngineDef {
            name: "mono_woodgrain_cut",
            label: "WOODCUT GROUGES - KNIFE STREAKS",
            families: &["sepia", "oxblood", "rye", "warmgray"],
            draw: woodgrain_cut,
        },
        EngineDef {
            name: "mono_linocut",
            label: "LINOCUT BOLD - NOTCH FLOWERS",
            families: &["bone", "noir", "destijl", "ivory"],
            draw: linocut,
        },
        EngineDef {
            name: "mono_drypoint",
            label: "DRYPOINT BURR - RAGGED LINE",
            families: &["sepia", "warmgray", "rye", "oxblood"],
            draw: drypoint,
        },
        EngineDef {
            name: "mono_aquatint",
            label: "AQUATINT GRAIN - ROSIN MELT",
            families: &["sepia", "rye", "ivory", "warmgray"],
            draw: aquatint,
        },
        EngineDef {
            name: "mono_litho_crackle",
            label: "LITHO STONE - CRACKLED WASH",
            families: &["sepia", "warmgray", "oxblood", "bone"],
            draw: litho_crackle,
        },
        EngineDef {
            name: "mono_mezzotint",
            label: "MEZZOTINT ROCKED - VELVET GRADIENT",
            families: &["noir", "charcoal", "night", "sepia"],
            draw: mezzotint,
        },
        EngineDef {
            name: "mono_screenprint",
            label: "SERIGRAPH MISREG - HALO OFFSET",
            families: &["destijl", "carnelian", "ultramarine"],
            draw: screenprint,
        },
        EngineDef {
            name: "mono_xerox",
            label: "PHOTOCOPY GENERATIONS - GENERATION 8",
            families: &["noir", "charcoal", "bone", "sepia"],
            draw: xerox,
        },
        EngineDef {
            name: "mono_risograph",
            label: "RISO OVERLAP - FLUORO DUO",
            families: &["carnelian", "ultramarine", "oxblood", "destijl"],
            draw: risograph,
        },
        EngineDef {
            name: "mono_letterpress_ink",
            label: "LETTERPRESS BITE - CRISP IMPRESSION",
            families: &["bone", "sepia", "warmgray", "ivory"],
            draw: letterpress_ink,
        },
        EngineDef {
            name: "mono_copper_wheel",
            label: "COPPER WHEEL - BRIGHT CUT",
            families: &["sepia", "rye", "oxblood", "warmgray"],
            draw: copper_wheel,
        },
        EngineDef {
            name: "mono_chiaroscuro",
            label: "CHIAROSCURO WOODS - 3 BLOCK TONES",
            families: &["sepia", "warmgray", "rye", "oxblood"],
            draw: chiaroscuro,
        },
        EngineDef {
            name: "mono_etching_ground",
            label: "HARD GROUND SCRIBBLE - FIRST PULL",
            families: &["sepia", "rye", "ivory", "warmgray"],
            draw: etching_ground,
        },
        EngineDef {
            name: "mono_dust_grain",
            label: "GRAIN TRAINING - DUST MOTE FIELD",
            families: &["warmgray", "sepia", "rye", "bone"],
            draw: dust_grain,
        },
        EngineDef {
            name: "mono_plate_wipe",
            label: "PLATE WIPE - TOWEL ARCS",
            families: &["sepia", "rye", "oxblood", "warmgray"],
            draw: plate_wipe,
        },
        EngineDef {
            name: "mono_marbled_plate",
            label: "MARBLED CHARGE - COMB STAB",
            families: &["oxblood", "sepia", "destijl", "carnelian"],
            draw: marbled_plate,
        },
        EngineDef {
            name: "mono_crayon_litho",
            label: "TOUCHE WASH - SPLATTER RESIST",
            families: &["sepia", "rye", "warmgray", "ivory"],
            draw: crayon_litho,
        },
        EngineDef {
            name: "mono_wax_resist",
            label: "WAX RESIST - CRACK FILL",
            families: &["sepia", "rye", "oxblood", "warmgray"],
            draw: wax_resist,
        },
        EngineDef {
            name: "mono_intaglio_steps",
            label: "INTAGLIO STEPS - BITE TIME LADDER",
            families: &["sepia", "rye", "warmgray", "ivory"],
            draw: intaglio_steps,
        },
        EngineDef {
            name: "mono_graphite",
            label: "GRAPHITE FIELD - SOFT GRADIENT",
            families: &["warmgray", "sepia", "bone", "ivory"],
            draw: graphite,
        },
        EngineDef {
            name: "mono_chine_colle",
            label: "CHINE COLLE - TONE PATCH LAYERS",
            families: &["sepia", "oxblood", "rye", "warmgray"],
            draw: chine_colle,
        },
        EngineDef {
            name: "mono_proof_state",
            label: "PROOF STATES - STATE PROGRESSION",
            families: &["sepia", "ivory", "rye", "warmgray"],
            draw: proof_state,
        },
];

// ---------------------------------------------------------------------------
// shared helpers
// ---------------------------------------------------------------------------

const TAU: f32 = std::f32::consts::TAU;

/// Lambert shading of a sphere centred (cx,cy) radius r, light dir (lx,ly,lz)
/// (unit). Returns 0 outside the disc, else the clamped lambert term.
fn sphere_shade(x: f32, y: f32, cx: f32, cy: f32, r: f32, lx: f32, ly: f32, lz: f32) -> f32 {
    let dx = (x - cx) / r;
    let dy = (y - cy) / r;
    let d2 = dx * dx + dy * dy;
    if d2 >= 1.0 {
        return 0.0;
    }
    let dz = (1.0 - d2).sqrt();
    (dx * lx + dy * ly + dz * lz).clamp(0.0, 1.0)
}

/// Which tone band a shade value falls in (b1 = lit/mid cut, b2 = mid/dark
/// cut, hl = highlight reserve). None = leave paper (highlight void).
fn band_of(s: f32, b1: f32, b2: f32, hl: f32) -> Option<u8> {
    if s >= hl {
        None
    } else if s >= b1 {
        Some(0) // lit
    } else if s >= b2 {
        Some(1) // mid
    } else {
        Some(2) // dark
    }
}

/// Hatch pass across a disc: lines at angle `ang`, spacing `sp`; only runs
/// of samples whose band == `want` are drawn (run-clip to the band region).
fn sphere_hatch_pass(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    lx: f32,
    ly: f32,
    lz: f32,
    ang: f32,
    sp: f32,
    w: f32,
    paint: &tiny_skia::Paint,
    want: u8,
    b1: f32,
    b2: f32,
    hl: f32,
) {
    let (ca, sa) = (ang.cos(), ang.sin());
    let mut v = -r + sp * 0.5;
    while v < r {
        let u = (r * r - v * v).sqrt();
        let du = 3.5f32;
        let mut run: Option<(f32, f32)> = None; // (u_start, u_last)
        let mut uu = -u;
        while uu <= u {
            let x = cx + ca * uu - sa * v;
            let y = cy + sa * uu + ca * v;
            let s = sphere_shade(x, y, cx, cy, r, lx, ly, lz);
            let band = band_of(s, b1, b2, hl);
            if band == Some(want) {
                match run {
                    Some((_, last)) => run = Some((last, uu)),
                    None => run = Some((uu, uu)),
                }
            } else if let Some((u0, u1)) = run {
                let (x0, y0) = (cx + ca * u0 - sa * v, cy + sa * u0 + ca * v);
                let (x1, y1) = (cx + ca * u1 - sa * v, cy + sa * u1 + ca * v);
                line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), paint);
                run = None;
            }
            uu += du;
        }
        if let Some((u0, u1)) = run {
            let (x0, y0) = (cx + ca * u0 - sa * v, cy + sa * u0 + ca * v);
            let (x1, y1) = (cx + ca * u1 - sa * v, cy + sa * u1 + ca * v);
            line(pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), paint);
        }
        v += sp;
    }
}

// ---------------------------------------------------------------------------
// 1. mono_engrave_line — parallel burin lines whose local width follows a
//    smooth tone sweep (a bright bump opening into hairlines), the classic
//    "line = tone" statement plate. One master cut in accent.
// ---------------------------------------------------------------------------

fn engrave_line(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    let ang = rng.uniform_f32(-0.30, 0.30);
    let (ca, sa) = (ang.cos(), ang.sin());
    let n = rng.int(58, 82) as usize;
    // tone field: bright elliptical bump + faint diagonal sweep
    let bx = rng.uniform_f32(170.0, 430.0);
    let by = rng.uniform_f32(170.0, 430.0);
    let bs = rng.uniform_f32(95.0, 165.0);
    let diag = rng.uniform_f32(0.10, 0.34);
    let base_t = rng.uniform_f32(0.08, 0.20);
    let tone = |x: f32, y: f32| -> f32 {
        let d2 = ((x - bx) * (x - bx) + (y - by) * (y - by)) / (2.0 * bs * bs);
        let sw = ((x + y) / 1200.0 - 0.5) * diag;
        (base_t + (1.0 - base_t) * (-d2).exp() + sw).clamp(0.0, 1.0)
    };
    let span = 660.0;
    let len = 760.0;
    let acc_line = rng.below(n);
    let (nx, ny) = (-sa, ca);
    for k in 0..n {
        let d = -span / 2.0 + span * k as f32 / (n - 1) as f32;
        let ox = 300.0 + nx * d;
        let oy = 300.0 + ny * d;
        let steps = 110;
        let mut prev: Option<(f32, f32, f32)> = None;
        for i in 0..=steps {
            let t = -len / 2.0 + len * i as f32 / steps as f32;
            let x = ox + ca * t;
            let y = oy + sa * t;
            if x < 34.0 || x > 566.0 || y < 34.0 || y > 566.0 {
                prev = None;
                continue;
            }
            let tv = tone(x, y);
            let taper = (((len / 2.0 - t.abs()) / 80.0).min(1.0)).max(0.0);
            let w = (0.75 + 3.9 * tv) * (0.30 + 0.70 * taper);
            if let Some((px, py, pw)) = prev {
                let paint = if k == acc_line { &acc } else { &ink };
                line(&mut pm, s2(px), s2(py), s2(x), s2(y), s2(pw.max(0.55)), paint);
            }
            prev = Some((x, y, w));
        }
    }
    // plate mark
    let frame = solid_a(pal.muted, 0.45);
    stroke_rect(&mut pm, s2(34.0), s2(34.0), s2(532.0), s2(532.0), s2(0.9), &frame);
    pm
}

// ---------------------------------------------------------------------------
// 2. mono_crosshatch — a lambert-shaded sphere rendered as three tone
//    patches: lit zone single hatch, mid zone crosshatch, dark zone triple
//    hatch; highlight left as paper; terminator traced in accent.
// ---------------------------------------------------------------------------

fn crosshatch(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = rng.uniform_f32(280.0, 320.0);
    let cy = rng.uniform_f32(265.0, 305.0);
    let r = rng.uniform_f32(185.0, 212.0);
    let (lx, ly): (f32, f32) = (-0.62, -0.55);
    let lz = (1.0 - lx * lx - ly * ly).max(0.05).sqrt();
    let b1 = rng.uniform_f32(0.62, 0.70); // lit / mid cut
    let b2 = rng.uniform_f32(0.36, 0.46); // mid / dark cut
    let hl = rng.uniform_f32(0.90, 0.95);
    let th1 = rng.uniform_f32(-1.0, -0.55);
    let th2 = th1 + rng.uniform_f32(1.35, 1.85);
    let th3 = th1 + rng.uniform_f32(2.6, 3.5);
    let ink = solid(pal.ink);
    // lit band: single direction
    sphere_hatch_pass(&mut pm, cx, cy, r, lx, ly, lz, th1, 5.8, 1.1, &ink, 0, b1, b2, hl);
    // mid band: two directions
    sphere_hatch_pass(&mut pm, cx, cy, r, lx, ly, lz, th1, 5.6, 1.2, &ink, 1, b1, b2, hl);
    sphere_hatch_pass(&mut pm, cx, cy, r, lx, ly, lz, th2, 5.6, 1.2, &ink, 1, b1, b2, hl);
    // dark band: three directions
    let dk = solid_a(pal.ink, 0.92);
    sphere_hatch_pass(&mut pm, cx, cy, r, lx, ly, lz, th1, 6.2, 1.25, &dk, 2, b1, b2, hl);
    sphere_hatch_pass(&mut pm, cx, cy, r, lx, ly, lz, th2, 6.2, 1.25, &dk, 2, b1, b2, hl);
    sphere_hatch_pass(&mut pm, cx, cy, r, lx, ly, lz, th3, 6.2, 1.25, &dk, 2, b1, b2, hl);
    // sphere contour
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(1.5), &ink);
    // terminator in accent: contour of the shade field at b2 (dark cap edge)
    let g = 128usize;
    let side = 2.2 * r;
    let mut field = vec![0f32; g * g];
    for j in 0..g {
        for i in 0..g {
            let x = cx - side / 2.0 + side * i as f32 / (g - 1) as f32;
            let y = cy - side / 2.0 + side * j as f32 / (g - 1) as f32;
            field[j * g + i] = if sphere_shade(x, y, cx, cy, r, lx, ly, lz) >= b2 {
                b2 + 0.05
            } else {
                b2 - 0.05
            };
        }
    }
    let segs = contour_segments(&field, g, g, b2);
    let acc = solid(pal.accent);
    for (x0, y0, x1, y1) in segs {
        let px = cx - side / 2.0 + x0 * side / (g - 1) as f32;
        let py = cy - side / 2.0 + y0 * side / (g - 1) as f32;
        let qx = cx - side / 2.0 + x1 * side / (g - 1) as f32;
        let qy = cy - side / 2.0 + y1 * side / (g - 1) as f32;
        line(&mut pm, s2(px), s2(py), s2(qx), s2(qy), s2(1.3), &acc);
    }
    // ground line + cast shadow hatch (offset away from the light)
    let gy = cy + r + rng.uniform_f32(14.0, 24.0);
    let pts: Vec<(f32, f32)> = (0..=16)
        .map(|i| (s2(46.0 + 508.0 * i as f32 / 16.0), s2(gy)))
        .collect();
    polyline(&mut pm, &pts, s2(1.1), &solid_a(pal.muted, 0.7));
    let scx = cx + r * 0.30;
    let (srx, sry) = (r * 0.78, 20.0);
    let sh = solid_a(pal.ink, 0.75);
    let mut v = -sry;
    while v < sry {
        let yy = gy + v;
        let dyr = v / sry;
        let xr = srx * (1.0 - dyr * dyr).max(0.0).sqrt();
        if xr > 2.0 {
            line(&mut pm, s2(scx - xr), s2(yy), s2(scx + xr), s2(yy), s2(1.0), &sh);
        }
        v += 4.2;
    }
    pm
}

// ---------------------------------------------------------------------------
// 3. mono_stipple — a grade sphere built from thousands of uniform stipple
//    dots, density following the lambert shade; the specular highlight is
//    left as a paper void; cast shadow stippled beneath; academic chrome
//    (contour + equator) like an engraver's study sheet.
// ---------------------------------------------------------------------------

fn stipple(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cx = rng.uniform_f32(288.0, 312.0);
    let cy = rng.uniform_f32(272.0, 300.0);
    let r = rng.uniform_f32(178.0, 205.0);
    let (lx, ly): (f32, f32) = (-0.60, -0.56);
    let lz = (1.0 - lx * lx - ly * ly).max(0.05).sqrt();
    // highlight void centre (toward the light) and radius
    let hx = cx + lx * r * 0.45;
    let hy = cy + ly * r * 0.45;
    let hr = r * rng.uniform_f32(0.22, 0.30);
    let ink = solid(pal.ink);
    let mut accepted = 0usize;
    let target = 3400 + rng.below(700) as usize;
    let mut tries = 0usize;
    while accepted < target && tries < 60000 {
        tries += 1;
        let x = rng.uniform_f32(cx - r, cx + r);
        let y = rng.uniform_f32(cy - r, cy + r);
        let dx = x - cx;
        let dy = y - cy;
        if dx * dx + dy * dy > r * r {
            continue;
        }
        let ddx = x - hx;
        let ddy = y - hy;
        if ddx * ddx + ddy * ddy < hr * hr {
            continue; // highlight void
        }
        let s = sphere_shade(x, y, cx, cy, r, lx, ly, lz);
        let p = 0.05 + 0.95 * (1.0 - s).powf(1.7);
        if !rng.bernoulli(p as f64) {
            continue;
        }
        accepted += 1;
        let sz = if s < 0.10 {
            rng.uniform_f32(2.3, 3.0)
        } else {
            rng.uniform_f32(1.15, 1.75)
        };
        fill_circle(&mut pm, s2(x), s2(y), s2(sz), &ink);
    }
    // cast shadow: stippled ellipse, core in accent
    let gy = cy + r + rng.uniform_f32(20.0, 30.0);
    let scx = cx + r * 0.28;
    let (srx, sry) = (r * 0.82, 23.0);
    let acc = solid(pal.accent);
    let mut placed = 0usize;
    let mut stries = 0usize;
    while placed < 1050 && stries < 30000 {
        stries += 1;
        let t = rng.uniform_f32(0.0, TAU);
        let rr = rng.f64().sqrt() as f32;
        let x = scx + srx * rr * t.cos();
        let y = gy + sry * rr * t.sin();
        let dn = (rr - 0.45f32).max(0.0);
        if !rng.bernoulli((0.85 - 0.55 * dn) as f64) {
            continue;
        }
        placed += 1;
        let sz = rng.uniform_f32(1.0, 1.6);
        let paint = if rr < 0.42 { &acc } else { &ink };
        fill_circle(&mut pm, s2(x), s2(y), s2(sz), paint);
    }
    // chrome: sphere contour + faint equator ellipse
    stroke_circle(&mut pm, s2(cx), s2(cy), s2(r), s2(1.3), &ink);
    let eq = solid_a(pal.muted, 0.55);
    let epts: Vec<(f32, f32)> = (0..=48)
        .map(|i| {
            let t = TAU * i as f32 / 48.0;
            (
                s2(cx + r * 0.97 * t.cos()),
                s2(cy + r * 0.10 + r * 0.20 * t.sin()),
            )
        })
        .collect();
    polyline(&mut pm, &epts, s2(0.9), &eq);
    pm
}

// ---------------------------------------------------------------------------
// 4. mono_woodgrain_cut — white-line woodcut: a dark inked block wiped as
//    varying translucent strips, then cut through with paper-white grain
//    lines that deflect around knots, bold gouge nicks, and a printer's chop.
// ---------------------------------------------------------------------------

fn woodgrain_cut(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 42.0f32;
    let bw = ART - 2.0 * m;
    // inked block: strips of varying tone/alpha (a wiped relief roll)
    let rows = 24;
    let rh = bw / rows as f32;
    for i in 0..rows {
        let tone = lerp(pal.ink, pal.muted, rng.uniform(0.0, 0.30));
        let alpha = rng.uniform_f32(0.60, 0.74);
        fill_rect(
            &mut pm,
            s2(m),
            s2(m + i as f32 * rh),
            s2(bw),
            s2(rh + 0.8),
            &solid_a(tone, alpha),
        );
    }
    // crisp block edge (plate edge)
    let edge = solid_a(pal.ink, 0.65);
    stroke_rect(&mut pm, s2(m), s2(m), s2(bw), s2(bw), s2(1.4), &edge);
    // knots
    let kn = 1 + rng.below(3);
    let mut knots: Vec<(f32, f32, f32)> = Vec::new();
    for _ in 0..kn {
        knots.push((
            rng.uniform_f32(m + 90.0, ART - m - 90.0),
            rng.uniform_f32(m + 90.0, ART - m - 90.0),
            rng.uniform_f32(24.0, 40.0), // deflection strength
        ));
    }
    // grain lines in paper (white-line cut)
    let paper = solid(pal.paper);
    let gl = 16 + rng.below(9);
    for g in 0..gl {
        let y0 = m + 10.0 + (bw - 20.0) * (g as f32 + rng.uniform_f32(0.0, 0.8)) / gl as f32;
        let a1 = rng.uniform_f32(1.5, 5.0);
        let f1 = rng.uniform_f32(0.010, 0.022);
        let p1 = rng.uniform_f32(0.0, TAU);
        let a2 = rng.uniform_f32(0.8, 2.2);
        let f2 = rng.uniform_f32(0.040, 0.090);
        let p2 = rng.uniform_f32(0.0, TAU);
        let base_w = rng.uniform_f32(1.8, 4.6);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let mut x = m + 6.0;
        while x < ART - m - 6.0 {
            let mut y = y0 + a1 * (x * f1 + p1).sin() + a2 * (x * f2 + p2).sin();
            for &(kx, ky, ks) in &knots {
                let ddx = x - kx;
                let ddy = y0 - ky;
                let d2 = ddx * ddx + ddy * ddy;
                let defl = ks * (-(d2 / (2.0 * 42.0 * 42.0))).exp();
                y += if y0 >= ky { defl } else { -defl };
            }
            pts.push((s2(x), s2(y.clamp(m + 4.0, ART - m - 4.0))));
            x += 7.0;
        }
        // taper toward the block edges (burin entry/exit)
        let npts = pts.len();
        if npts > 3 {
            for i in 0..npts - 1 {
                let t = i as f32 / (npts - 1) as f32;
                let taper = ((t - 0.5).abs() * 2.0).powf(1.6);
                let w = (base_w * (1.0 - 0.75 * taper)).max(0.9);
                line(&mut pm, pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1, s2(w), &paper);
            }
        }
    }
    // knot eyes: tight paper ellipses + a clean core
    for &(kx, ky, _) in &knots {
        for ring in 0..3 {
            let rr = 8.0 + ring as f32 * 7.0;
            let eye: Vec<(f32, f32)> = (0..=20)
                .map(|i| {
                    let t = TAU * i as f32 / 20.0;
                    (s2(kx + rr * t.cos() * 1.5), s2(ky + rr * t.sin() * 0.8))
                })
                .collect();
            polyline(&mut pm, &eye, s2(1.6), &paper);
        }
        fill_circle(&mut pm, s2(kx), s2(ky), s2(3.4), &paper);
    }
    // gouge nicks: short bold paper streaks (the knife)
    let nicks = 9 + rng.below(8);
    for _ in 0..nicks {
        let x = rng.uniform_f32(m + 30.0, ART - m - 30.0);
        let y = rng.uniform_f32(m + 30.0, ART - m - 30.0);
        let ang = rng.uniform_f32(0.0, TAU);
        let l = rng.uniform_f32(26.0, 70.0);
        let w = rng.uniform_f32(5.0, 11.0);
        let (x1, y1) = (x + ang.cos() * l, y + ang.sin() * l);
        line(&mut pm, s2(x), s2(y), s2(x1), s2(y1), s2(w), &paper);
    }
    // printer's chop (accent seal) near a corner of the block
    let ch = 26.0f32;
    let (chx, chy) = if rng.bernoulli(0.5) {
        (ART - m - ch - 14.0, m + 14.0)
    } else {
        (m + 14.0, ART - m - ch - 14.0)
    };
    fill_rect(&mut pm, s2(chx), s2(chy), s2(ch), s2(ch), &solid(pal.accent));
    line(
        &mut pm,
        s2(chx + 4.0),
        s2(chy + ch - 7.0),
        s2(chx + ch - 4.0),
        s2(chy + 7.0),
        s2(2.6),
        &paper,
    );
    pm
}

// ---------------------------------------------------------------------------
// 5. mono_linocut — bold relief: a big spoke bloom with paper notch cuts
//    across every petal, accent centre disc, stem and leaf bars, ground
//    rule, satellite buds claiming the upper corners. High contrast.
// ---------------------------------------------------------------------------

fn linocut(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let paper = solid(pal.paper);
    let cx = rng.uniform_f32(292.0, 308.0);
    let cy = rng.uniform_f32(308.0, 336.0);
    let petals = 8 + rng.below(5);
    let r_in = rng.uniform_f32(46.0, 58.0);
    let r_out = rng.uniform_f32(192.0, 224.0);
    let base_rot = rng.uniform_f32(0.0, TAU);
    let petal_w = rng.uniform_f32(24.0, 36.0);
    for i in 0..petals {
        let ang = base_rot + TAU * i as f32 / petals as f32 + rng.uniform_f32(-0.05, 0.05);
        let (c, s) = (ang.cos(), ang.sin());
        let x0 = cx + c * r_in;
        let y0 = cy + s * r_in;
        let x1 = cx + c * r_out * rng.uniform_f32(0.86, 1.0);
        let y1 = cy + s * r_out * rng.uniform_f32(0.86, 1.0);
        let w = petal_w * rng.uniform_f32(0.8, 1.2);
        line(&mut pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), &ink);
        // notch cuts across the petal
        let nn = 1 + rng.below(3);
        for _ in 0..nn {
            let t = rng.uniform_f32(0.30, 0.92);
            let px = x0 + (x1 - x0) * t;
            let py = y0 + (y1 - y0) * t;
            let na = ang + std::f32::consts::FRAC_PI_2;
            let nl = w * rng.uniform_f32(0.55, 0.85);
            let nw = rng.uniform_f32(3.0, 6.5);
            line(
                &mut pm,
                s2(px - na.cos() * nl),
                s2(py - na.sin() * nl),
                s2(px + na.cos() * nl),
                s2(py + na.sin() * nl),
                s2(nw),
                &paper,
            );
        }
    }
    // centre disc in accent with cross cuts
    let cr = rng.uniform_f32(46.0, 58.0);
    fill_circle(&mut pm, s2(cx), s2(cy), s2(cr), &solid(pal.accent));
    for i in 0..3 {
        let a = base_rot + std::f32::consts::FRAC_PI_2 * i as f32 + 0.4;
        line(
            &mut pm,
            s2(cx - a.cos() * cr * 0.8),
            s2(cy - a.sin() * cr * 0.8),
            s2(cx + a.cos() * cr * 0.8),
            s2(cy + a.sin() * cr * 0.8),
            s2(3.4),
            &paper,
        );
    }
    // stem + two leaf bars
    line(&mut pm, s2(cx), s2(cy + 40.0), s2(cx), s2(540.0), s2(15.0), &ink);
    let leaf_y = rng.uniform_f32(452.0, 478.0);
    for dir in [-1.0f32, 1.0] {
        let ex = cx + dir * rng.uniform_f32(80.0, 108.0);
        let ey = leaf_y - rng.uniform_f32(28.0, 48.0);
        line(&mut pm, s2(cx), s2(leaf_y), s2(ex), s2(ey), s2(20.0), &ink);
        line(&mut pm, s2(cx), s2(leaf_y), s2(ex), s2(ey + 26.0), s2(2.8), &paper);
    }
    // ground rule
    let gy = rng.uniform_f32(548.0, 556.0);
    line(&mut pm, s2(64.0), s2(gy), s2(536.0), s2(gy), s2(7.0), &ink);
    // satellite buds claiming the top corners
    let buds = [
        (rng.uniform_f32(96.0, 126.0), rng.uniform_f32(110.0, 140.0)),
        (rng.uniform_f32(474.0, 504.0), rng.uniform_f32(92.0, 122.0)),
    ];
    for &(bx, by) in &buds {
        let bs = 5 + rng.below(3);
        for i in 0..bs {
            let a = rng.uniform_f32(0.0, TAU) + TAU * i as f32 / bs as f32;
            line(
                &mut pm,
                s2(bx + a.cos() * 12.0),
                s2(by + a.sin() * 12.0),
                s2(bx + a.cos() * 46.0),
                s2(by + a.sin() * 46.0),
                s2(9.0),
                &ink,
            );
        }
        fill_circle(&mut pm, s2(bx), s2(by), s2(13.0), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 6. mono_drypoint — a shell vault of sweeping drypoint arcs, each drawn
//    with a ragged burr (fuzzy companion lines), over a faint plate tone
//    with towel-wipe streaks. The innermost arc is the accent pull.
// ---------------------------------------------------------------------------

/// Draw one "burred" polyline: main stroke + fuzzy burr companions.
fn burred_curve(
    pm: &mut Pixmap,
    pts: &[(f32, f32)],
    main_w: f32,
    main: &tiny_skia::Paint,
    burr: &tiny_skia::Paint,
    rng: &mut Pcg64,
) {
    if pts.len() < 2 {
        return;
    }
    polyline(pm, pts, s2(main_w), main);
    let nb = 3 + rng.below(4);
    for _ in 0..nb {
        let off = rng.uniform_f32(0.7, 2.6) * if rng.bernoulli(0.5) { -1.0 } else { 1.0 };
        let j = rng.uniform_f32(0.4, 1.1);
        let mut q: Vec<(f32, f32)> = Vec::with_capacity(pts.len());
        for (i, &(x, y)) in pts.iter().enumerate() {
            // local direction -> perpendicular offset
            let (dx, dy) = if i == 0 {
                (pts[1].0 - pts[0].0, pts[1].1 - pts[0].1)
            } else {
                (pts[i].0 - pts[i - 1].0, pts[i].1 - pts[i - 1].1)
            };
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            let (nx, ny) = (-dy / l, dx / l);
            q.push((
                s2(x + nx * off + rng.uniform_f32(-j, j)),
                s2(y + ny * off + rng.uniform_f32(-j, j)),
            ));
        }
        polyline(pm, &q, s2(rng.uniform_f32(0.7, 1.4)), burr);
    }
}

fn drypoint(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // faint plate tone across the middle band
    let (wy0, wy1) = (230.0, 500.0);
    let strips = 14;
    for i in 0..strips {
        let y = wy0 + (wy1 - wy0) * i as f32 / strips as f32;
        let tone = lerp(pal.ink, pal.muted, rng.uniform(0.2, 0.5));
        fill_rect(
            &mut pm,
            s2(52.0),
            s2(y),
            s2(496.0),
            s2((wy1 - wy0) / strips as f32 + 0.8),
            &solid_a(tone, rng.uniform_f32(0.07, 0.13)),
        );
    }
    // towel wipe: broad paper arcs through the tone
    let paper = solid_a(pal.paper, 0.5);
    let nw = 4 + rng.below(3);
    for _ in 0..nw {
        let y = rng.uniform_f32(260.0, 470.0);
        let x0 = rng.uniform_f32(40.0, 140.0);
        let x1 = rng.uniform_f32(440.0, 560.0);
        let pts = quad_edge_points(s2(x0), s2(y), s2(x1), s2(y + rng.uniform_f32(-30.0, 30.0)),
                                   rng.uniform_f32(-0.12, 0.12), 20);
        polyline(&mut pm, &pts, s2(rng.uniform_f32(26.0, 60.0)), &paper);
    }
    // the vault nest: concentric burred arcs over a common chord
    let main = solid(pal.ink);
    let burr = solid_a(pal.ink, 0.4);
    let base_y = rng.uniform_f32(470.0, 495.0);
    let narcs = 5 + rng.below(4);
    let acc = solid(pal.accent);
    for k in 0..narcs {
        let x0 = 128.0 - k as f32 * 9.0;
        let x1 = 472.0 + k as f32 * 9.0;
        let rad = 0.26 + k as f32 * 0.075 + rng.uniform_f32(-0.01, 0.01);
        let w = 4.6 - k as f32 * 0.42;
        let pts = quad_edge_points(s2(x0), s2(base_y), s2(x1), s2(base_y), rad, 30);
        if k == narcs - 1 {
            polyline(&mut pm, &pts, s2(w.max(1.6)), &acc);
        } else {
            burred_curve(&mut pm, &pts, w.max(1.4), &main, &burr, rng);
        }
    }
    // a few rib strokes fanning from the base chord to the crown
    let ribs = 2 + rng.below(3);
    for _ in 0..ribs {
        let t = rng.uniform_f32(0.2, 0.8);
        let x0 = 128.0 + t * 344.0;
        let top = quad_edge_points(s2(128.0), s2(base_y), s2(472.0), s2(base_y), 0.26, 8);
        let idx = ((top.len() as f32) * rng.uniform_f32(0.5, 0.95)) as usize % top.len();
        let (tx, ty) = top[idx.min(top.len() - 1)];
        let pts = quad_edge_points(s2(x0), s2(base_y), tx, ty, rng.uniform_f32(-0.1, 0.1), 16);
        burred_curve(&mut pm, &pts, rng.uniform_f32(1.8, 3.0), &main, &burr, rng);
    }
    // base chord + small dark hatch pool at the footing
    line(&mut pm, s2(110.0), s2(base_y), s2(490.0), s2(base_y), s2(2.2), &main);
    let pool = solid_a(pal.ink, 0.55);
    for i in 0..26 {
        let x = 150.0 + i as f32 * 9.6;
        line(&mut pm, s2(x), s2(base_y + 6.0), s2(x + 14.0), s2(base_y + 6.0), s2(1.6), &pool);
    }
    pm
}

// ---------------------------------------------------------------------------
// 7. mono_aquatint — a staircase mass of granular tone (rosin grain at
//    rising bite times), crisp acid-bite step edges, and the classic step
//    wedge test strip along the bottom.
// ---------------------------------------------------------------------------

fn aquatint(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 40.0f32;
    let steps = 6 + rng.below(2);
    // staircase profile heights (rising to the right) and densities
    let mut cuts: Vec<f32> = Vec::new();
    let mut dens: Vec<f32> = Vec::new();
    for k in 0..steps {
        let h = 150.0 + k as f32 * (330.0 / (steps - 1) as f32) * rng.uniform_f32(0.94, 1.06);
        cuts.push(h);
        dens.push((0.78 - k as f32 * (0.52 / (steps - 1) as f32)) * rng.uniform_f32(0.92, 1.05));
    }
    let x0 = m;
    let x1 = ART - m;
    let sw = (x1 - x0) / steps as f32;
    // grain coverage bitmap: 2x2px grain cells, density per step
    let px0 = (s2(m) as i32).max(0);
    let pw = (s2(x1 - x0) as i32) as usize;
    let ph = (s2(ART - m - 60.0) as i32) as usize; // grain up to the test strip
    let gw = pw / 2;
    let gh = ph / 2;
    let mut cov = vec![0u8; pw * ph];
    let y_top = s2(m);
    for gy in 0..gh {
        for gx in 0..gw {
            let lx = m + (gx as f32 + 0.5) / SS as f32;
            let ly = m + (gy as f32 + 0.5) / SS as f32;
            // which step column?
            let k = (((lx - m) / sw).floor() as usize).min(steps - 1);
            let d = if ly > cuts[k] { dens[k].clamp(0.02, 0.85) } else { 0.0 };
            if d <= 0.0 {
                continue;
            }
            let melt = rng.uniform_f32(-0.06, 0.06);
            let on = rng.f64() < (d + melt) as f64;
            if on {
                let cx = gx * 2;
                let cy = gy * 2;
                for dy in 0..2 {
                    for dx in 0..2 {
                        let xx = cx + dx;
                        let yy = cy + dy;
                        if xx < pw && yy < ph {
                            cov[yy * pw + xx] = 255;
                        }
                    }
                }
            }
        }
    }
    blit_coverage(&mut pm, &cov, pw, ph, px0, y_top as i32, pal.ink);
    // acid-bite step edges: crisp profile hairlines
    let ink = solid(pal.ink);
    for k in 0..steps {
        let sx = m + k as f32 * sw;
        let ex = if k + 1 < steps { m + (k + 1) as f32 * sw } else { x1 };
        let ey = if k + 1 < steps { cuts[k + 1] } else { cuts[steps - 1] };
        line(&mut pm, s2(sx), s2(cuts[k]), s2(ex), s2(ey), s2(1.3), &ink);
        // vertical riser
        if k + 1 < steps {
            line(&mut pm, s2(ex), s2(cuts[k]), s2(ex), s2(cuts[k + 1]), s2(1.0), &solid_a(pal.ink, 0.6));
        }
    }
    // step wedge test strip along the bottom (the bite-time reference)
    let n_sq = 7usize;
    let sq = 26.0f32;
    let strip_y = 512.0f32;
    let strip_x0 = ART / 2.0 - n_sq as f32 * (sq + 6.0) / 2.0;
    for i in 0..n_sq {
        let d = 0.12 + 0.72 * i as f32 / (n_sq - 1) as f32;
        let (bx, by) = (strip_x0 + i as f32 * (sq + 6.0), strip_y);
        let mut scov = vec![0u8; (sq * sq * 4.0) as usize];
        let cells = (sq * 2.0) as usize;
        let cellpx = 2usize;
        for gy in 0..cells / cellpx {
            for gx in 0..cells / cellpx {
                if rng.f64() < d as f64 {
                    for dy in 0..cellpx {
                        for dx in 0..cellpx {
                            let yy = (gy * cellpx + dy) * cells + gx * cellpx + dx;
                            if yy < scov.len() {
                                scov[yy] = 255;
                            }
                        }
                    }
                }
            }
        }
        let paint_color = if i == n_sq / 2 { pal.accent } else { pal.ink };
        blit_coverage(&mut pm, &scov, cells, cells, s2(bx) as i32, s2(by) as i32, paint_color);
        stroke_rect(&mut pm, s2(bx), s2(by), s2(sq), s2(sq), s2(0.9), &solid_a(pal.ink, 0.6));
    }
    pm
}

// ---------------------------------------------------------------------------
// 8. mono_litho_crackle — a soft organic wash (blitted tone with fbm
//    variation) reticulated by fine paper crackle contours, with stone
//    tooth speckle across the plate. The wash is the figure; the crackle
//    is the stone's signature.
// ---------------------------------------------------------------------------

fn litho_crackle(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 44.0f32;
    // wash field: 4 overlapping organic blobs
    let nb = 3 + rng.below(3);
    let mut blobs: Vec<(f32, f32, f32, f32)> = Vec::new(); // x, y, sigma, amp
    for i in 0..nb {
        let ang = TAU * i as f32 / nb as f32 + rng.uniform_f32(0.0, 0.6);
        let cx = 300.0 + ang.cos() * rng.uniform_f32(60.0, 120.0);
        let cy = 300.0 + ang.sin() * rng.uniform_f32(50.0, 110.0);
        blobs.push((cx, cy, rng.uniform_f32(105.0, 165.0), rng.uniform_f32(0.75, 1.0)));
    }
    let wash = |x: f32, y: f32| -> f32 {
        let mut v = 0.0f32;
        for &(bx, by, bs, ba) in &blobs {
            let d2 = ((x - bx) * (x - bx) + (y - by) * (y - by)) / (2.0 * bs * bs);
            v = (v + ba * (-d2).exp()).min(1.0);
        }
        v
    };
    // tone blit with fbm variance
    let g = 260usize;
    let noise = fbm(rng, g, 3, 6);
    let side = ART - 2.0 * m; // 512 logical
    let pw = s2(side) as usize;
    let mut cov = vec![0u8; pw * pw];
    for j in 0..pw {
        for i in 0..pw {
            let lx = m + i as f32 / SS as f32;
            let ly = m + j as f32 / SS as f32;
            let nx = (g as f32 - 1.0) * i as f32 / pw as f32;
            let ny = (g as f32 - 1.0) * j as f32 / pw as f32;
            let nv = crate::canvas::sample_bilinear(&noise, g, g, nx, ny);
            let v = (wash(lx, ly) * 0.52 + nv * 0.10).clamp(0.0, 0.6);
            cov[j * pw + i] = (v * 255.0) as u8;
        }
    }
    blit_coverage(&mut pm, &cov, pw, pw, s2(m) as i32, s2(m) as i32, pal.ink);
    // crackle: fine fbm contours revealed as paper hairlines inside the wash
    let cg = 240usize;
    let cf = fbm(rng, cg, 3, 34);
    let ink_paper = solid(pal.paper);
    let acc = solid_a(pal.accent, 0.8);
    let cside = ART - 2.0 * 40.0;
    for (qi, q) in [0.47f64, 0.58].iter().enumerate() {
        let level = crate::canvas::quantile(&cf, *q);
        let segs = contour_segments(&cf, cg, cg, level);
        let w = if qi == 0 { 1.15 } else { 0.8 };
        for (x0, y0, x1, y1) in segs {
            let ax = 40.0 + x0 * cside / (cg - 1) as f32;
            let ay = 40.0 + y0 * cside / (cg - 1) as f32;
            let bx = 40.0 + x1 * cside / (cg - 1) as f32;
            let by = 40.0 + y1 * cside / (cg - 1) as f32;
            let midx = (ax + bx) / 2.0;
            let midy = (ay + by) / 2.0;
            if wash(midx, midy) < 0.22 {
                continue; // crackle only in the wash
            }
            line(&mut pm, s2(ax), s2(ay), s2(bx), s2(by), s2(w), &ink_paper);
        }
    }
    // accent pooling: a few accent micro-dots at crack junctions (gold pooling)
    for _ in 0..7 {
        let t = rng.uniform_f32(0.0, TAU);
        let rr = rng.uniform_f32(0.0, 1.0);
        let x = 300.0 + t.cos() * rr * 150.0;
        let y = 300.0 + t.sin() * rr * 120.0;
        if wash(x, y) > 0.3 {
            fill_circle(&mut pm, s2(x), s2(y), s2(1.8), &acc);
        }
    }
    // stone tooth speckle across the whole plate
    let spk = 260 + rng.below(200);
    let sp = solid_a(pal.ink, 0.5);
    for _ in 0..spk {
        let x = rng.uniform_f32(36.0, ART - 36.0);
        let y = rng.uniform_f32(36.0, ART - 36.0);
        fill_circle(&mut pm, s2(x), s2(y), s2(rng.uniform_f32(0.5, 1.1)), &sp);
    }
    pm
}

// ---------------------------------------------------------------------------
// 9. mono_mezzotint — a rocked velvet field (per-pixel grain with rocker
//    stripes) scraped open to a luminous glow; burnisher streaks sweep
//    through the light; a tiny accent signature at the core.
// ---------------------------------------------------------------------------

fn mezzotint(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 36.0f32;
    // glow centre + strength
    let hx = rng.uniform_f32(260.0, 340.0);
    let hy = rng.uniform_f32(330.0, 400.0);
    let sig = rng.uniform_f32(105.0, 150.0);
    let base_alpha = rng.uniform_f32(0.52, 0.68);
    let rock_ang = rng.uniform_f32(0.0, TAU);
    let (ra, rb) = (rock_ang.cos(), rock_ang.sin());
    let pw = s2(ART - 2.0 * m) as usize;
    let mut cov = vec![0u8; pw * pw];
    for j in 0..pw {
        for i in 0..pw {
            let lx = m + i as f32 / SS as f32;
            let ly = m + j as f32 / SS as f32;
            // velvet grain
            let grain = 0.72 + 0.56 * rng.f64() as f32;
            // rocker stripes (the rocked ground passes)
            let stripe = 1.0 + 0.10 * ((lx * ra + ly * rb) * 1.05).sin();
            // scraped glow
            let d2 = ((lx - hx) * (lx - hx) + (ly - hy) * (ly - hy)) / (2.0 * sig * sig);
            let scrape = (-d2).exp();
            let a = (base_alpha * grain * stripe * (1.0 - 0.95 * scrape)).clamp(0.0, 0.88);
            cov[j * pw + i] = (a * 255.0) as u8;
        }
    }
    blit_coverage(&mut pm, &cov, pw, pw, s2(m) as i32, s2(m) as i32, pal.ink);
    // burnisher streaks: paper arcs sweeping through the glow
    let paper = solid_a(pal.paper, 0.55);
    let nb = 4 + rng.below(3);
    for i in 0..nb {
        let t = -0.5 + i as f32 / nb as f32;
        let x0 = hx - 210.0;
        let x1 = hx + 210.0;
        let y0 = hy + t * 150.0 + rng.uniform_f32(-14.0, 14.0);
        let y1 = hy + t * 150.0 + rng.uniform_f32(-20.0, 20.0);
        let pts = quad_edge_points(s2(x0), s2(y0), s2(x1), s2(y1), rng.uniform_f32(-0.16, 0.16), 22);
        polyline(&mut pm, &pts, s2(rng.uniform_f32(3.0, 8.0)), &paper);
    }
    // plate edge
    let frame = solid_a(pal.muted, 0.5);
    stroke_rect(&mut pm, s2(m), s2(m), s2(ART - 2.0 * m), s2(ART - 2.0 * m), s2(0.9), &frame);
    // accent signature: a small tick pair at the glow core
    let acc = solid(pal.accent);
    line(&mut pm, s2(hx - 9.0), s2(hy), s2(hx + 9.0), s2(hy), s2(1.6), &acc);
    line(&mut pm, s2(hx), s2(hy - 9.0), s2(hx), s2(hy + 9.0), s2(1.6), &acc);
    pm
}

// ---------------------------------------------------------------------------
// 10. mono_screenprint — 2-3 flat tones printed bold, each layer carrying
//     its misregistration halo (a ghost pass offset before the crisp pass),
//     with crop marks and a registration target. Pure flat shop geometry.
// ---------------------------------------------------------------------------

fn screenprint(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // layer geometries
    let (dx, dy, dr) = (
        rng.uniform_f32(280.0, 320.0),
        rng.uniform_f32(300.0, 340.0),
        rng.uniform_f32(168.0, 196.0),
    );
    let band_ang = rng.uniform_f32(-0.5, -0.2);
    let (bc, bs) = (band_ang.cos(), band_ang.sin());
    let band_w = rng.uniform_f32(110.0, 140.0);
    let (bx0, by0) = (rng.uniform_f32(30.0, 70.0), rng.uniform_f32(260.0, 300.0));
    let (bx1, by1) = (bx0 + bc * 520.0, by0 + bs * 520.0);
    let (sx, sy, sr) = (
        rng.uniform_f32(150.0, 200.0),
        rng.uniform_f32(140.0, 190.0),
        rng.uniform_f32(58.0, 82.0),
    );
    // halo offsets (the misregistration), one per layer
    let h_off: Vec<(f32, f32)> = (0..3)
        .map(|_| {
            let a = rng.uniform_f32(0.0, TAU);
            let r = rng.uniform_f32(5.0, 10.0);
            (a.cos() * r, a.sin() * r)
        })
        .collect();
    // --- layer 1: the band (muted tone) ---
    let band_tone = lerp(pal.ink, pal.muted, 0.45);
    line(&mut pm, s2(bx0 + h_off[0].0), s2(by0 + h_off[0].1), s2(bx1 + h_off[0].0), s2(by1 + h_off[0].1),
         s2(band_w), &solid_a(band_tone, 0.35));
    line(&mut pm, s2(bx0), s2(by0), s2(bx1), s2(by1), s2(band_w), &solid(band_tone));
    // --- layer 2: the big disc (ink) ---
    fill_circle(&mut pm, s2(dx + h_off[1].0), s2(dy + h_off[1].1), s2(dr), &solid_a(pal.ink, 0.35));
    fill_circle(&mut pm, s2(dx), s2(dy), s2(dr), &solid(pal.ink));
    // --- layer 3: the small disc (accent) ---
    fill_circle(&mut pm, s2(sx + h_off[2].0), s2(sy + h_off[2].1), s2(sr), &solid_a(pal.accent, 0.40));
    fill_circle(&mut pm, s2(sx), s2(sy), s2(sr), &solid(pal.accent));
    // pinhole paper flecks inside the flats (screen mesh)
    let holes = 120 + rng.below(90);
    let paper = solid_a(pal.paper, 0.9);
    for _ in 0..holes {
        let t = rng.uniform_f32(0.0, TAU);
        let rr = rng.f64().sqrt() as f32;
        let x = dx + dr * rr * t.cos();
        let y = dy + dr * rr * t.sin();
        if rng.bernoulli(0.55) {
            fill_circle(&mut pm, s2(x), s2(y), s2(rng.uniform_f32(0.6, 1.3)), &paper);
        } else if rng.bernoulli(0.02) {
            // a few flecks on the band
            let tb = rng.uniform_f32(0.0, 1.0);
            let px = bx0 + bc * 520.0 * tb;
            let py = by0 + bs * 520.0 * tb;
            let no = rng.uniform_f32(-band_w / 2.0, band_w / 2.0);
            fill_circle(&mut pm, s2(px - bs * no), s2(py + bc * no), s2(1.0), &paper);
        }
    }
    // crop marks + registration target
    let crop = solid_a(pal.ink, 0.7);
    for &(cx, cy, ex, ey) in &[
        (30.0, 30.0, 52.0, 30.0),
        (30.0, 30.0, 30.0, 52.0),
        (570.0, 30.0, 548.0, 30.0),
        (570.0, 30.0, 570.0, 52.0),
        (30.0, 570.0, 52.0, 570.0),
        (30.0, 570.0, 30.0, 548.0),
        (570.0, 570.0, 548.0, 570.0),
        (570.0, 570.0, 570.0, 548.0),
    ] {
        line(&mut pm, s2(cx), s2(cy), s2(ex), s2(ey), s2(1.4), &crop);
    }
    stroke_circle(&mut pm, s2(300.0), s2(564.0), s2(10.0), s2(1.3), &crop);
    line(&mut pm, s2(284.0), s2(564.0), s2(316.0), s2(564.0), s2(1.3), &crop);
    line(&mut pm, s2(300.0), s2(548.0), s2(300.0), s2(580.0), s2(1.3), &crop);
    pm
}

// ---------------------------------------------------------------------------
// 11. mono_xerox — the same bold master (disc + bar) reproduced eight
//     times down a photocopy chain: jittered edges, dropout specks, rim
//     dirt, then blotches and smear by generation 8. Tally ticks count the
//     generations; the last pull runs red.
// ---------------------------------------------------------------------------

fn xerox_master_tile(
    pm: &mut Pixmap,
    rng: &mut Pcg64,
    pal: &Palette,
    cx: f32,
    cy: f32,
    gen: usize,
    scale: f32,
) {
    let ink = if gen == 7 { solid(pal.accent) } else { solid(pal.ink) };
    let paper = solid(pal.paper);
    let j = gen as f32;
    let r = 34.0 * scale;
    // jittered disc boundary
    let npt = 30;
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for i in 0..npt {
        let t = TAU * i as f32 / npt as f32;
        let jr = r * (1.0 + rng.uniform_f32(-0.012, 0.012) * j);
        pts.push((s2(cx + jr * t.cos()), s2(cy + jr * t.sin())));
    }
    pts.push(pts[0]);
    polyline(pm, pts.as_slice(), s2(2.6 * scale), &ink);
    // interior dropout specks (paper) grow with generation
    let drops = (j as usize) * 5;
    for _ in 0..drops {
        let t = rng.uniform_f32(0.0, TAU);
        let rr = rng.f64().sqrt() as f32;
        let x = cx + r * rr * t.cos() * 0.92;
        let y = cy + r * rr * t.sin() * 0.92;
        fill_circle(pm, s2(x), s2(y), s2(rng.uniform_f32(0.8, 2.4) * scale), &paper);
    }
    // rim dirt specks (ink) just outside the boundary
    let dirt = (j as usize) * 6;
    for _ in 0..dirt {
        let t = rng.uniform_f32(0.0, TAU);
        let rr = r * rng.uniform_f32(1.0, 1.0 + 0.05 * j);
        let x = cx + rr * t.cos();
        let y = cy + rr * t.sin();
        fill_circle(pm, s2(x), s2(y), s2(rng.uniform_f32(0.7, 1.8) * scale), &ink);
    }
    // the bar under the disc
    let bw = 64.0 * scale;
    let bh = 12.0 * scale;
    let by = cy + r + 12.0 * scale;
    let bx = cx - bw / 2.0;
    fill_rect(pm, s2(bx), s2(by), s2(bw), s2(bh), &ink);
    if gen >= 3 {
        // copy skew: hairline ghost of the bar offset
        fill_rect(pm, s2(bx + j * 0.5), s2(by - j * 0.4), s2(bw), s2(bh), &solid_a(pal.ink, 0.25));
    }
    if gen >= 5 {
        // toner blotch
        let x = cx + rng.uniform_f32(-40.0, 40.0) * scale;
        let y = cy + rng.uniform_f32(-40.0, 40.0) * scale;
        fill_circle(pm, s2(x), s2(y), s2(rng.uniform_f32(4.0, 9.0) * scale), &solid_a(pal.ink, 0.5));
    }
    if gen >= 6 {
        // horizontal smear streak
        let y = cy + rng.uniform_f32(-30.0, 30.0) * scale;
        line(pm, s2(cx - 46.0 * scale), s2(y), s2(cx + 46.0 * scale), s2(y),
             s2(rng.uniform_f32(3.0, 7.0) * scale), &solid_a(pal.ink, 0.3));
    }
}

fn xerox(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let cols = 4usize;
    let rows = 2usize;
    let gx0 = 44.0f32;
    let gy0 = 104.0f32;
    let gw = (ART - 2.0 * gx0) / cols as f32;
    let gh = 190.0f32;
    for gy in 0..rows {
        for gx in 0..cols {
            let gen = gy * cols + gx;
            let cx = gx0 + gw * (gx as f32 + 0.5);
            let cy = gy0 + gh * (gy as f32 + 0.5);
            xerox_master_tile(&mut pm, rng, pal, cx, cy, gen, 1.0);
            // generation tally ticks
            let tick = if gen == 7 { solid(pal.accent) } else { solid(pal.ink) };
            for i in 0..=gen {
                let tx = cx - (gen as f32) * 3.0 + i as f32 * 6.0;
                line(&mut pm, s2(tx), s2(cy + 62.0), s2(tx), s2(cy + 70.0), s2(1.5), &tick);
            }
            // tile hairline
            stroke_rect(&mut pm, s2(cx - gw / 2.0 + 4.0), s2(cy - gh / 2.0 + 4.0),
                        s2(gw - 8.0), s2(gh - 8.0), s2(0.7), &solid_a(pal.muted, 0.35));
        }
    }
    // plate frame + a master "zeroth" pull chip at top-left margin
    let frame = solid_a(pal.muted, 0.5);
    stroke_rect(&mut pm, s2(36.0), s2(36.0), s2(ART - 72.0), s2(ART - 72.0), s2(1.0), &frame);
    let ink = solid(pal.ink);
    stroke_circle(&mut pm, s2(66.0), s2(62.0), s2(11.0), s2(1.6), &ink);
    line(&mut pm, s2(52.0), s2(84.0), s2(80.0), s2(84.0), s2(3.0), &ink);
    pm
}

// ---------------------------------------------------------------------------
// 12. mono_risograph — two drum colours at translucent flat pass so the
//     overlap prints a deeper third tone; paper pinholes and drum grain
//     throughout; each layer doubled with a slack ghost; one misfeed streak.
// ---------------------------------------------------------------------------

fn risograph(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // layer A (accent): a bold crescent sweep
    let ax0 = rng.uniform_f32(80.0, 120.0);
    let ax1 = ART - ax0;
    let ay = rng.uniform_f32(170.0, 210.0);
    let a_rad = rng.uniform_f32(0.16, 0.24);
    let a_w = rng.uniform_f32(112.0, 136.0);
    let ghost_a = rng.uniform_f32(2.5, 5.0);
    // slack ghost pass, then the true pass
    let gpts = quad_edge_points(s2(ax0 + ghost_a), s2(ay + ghost_a * 0.5), s2(ax1 + ghost_a),
                                s2(ay + ghost_a * 0.5), a_rad, 30);
    polyline(&mut pm, &gpts, s2(a_w), &solid_a(pal.accent, 0.22));
    let apts = quad_edge_points(s2(ax0), s2(ay), s2(ax1), s2(ay), a_rad, 30);
    polyline(&mut pm, &apts, s2(a_w), &solid_a(pal.accent, 0.62));
    // layer B (ink): a big drum disc
    let (bx, by, br) = (
        rng.uniform_f32(280.0, 320.0),
        rng.uniform_f32(370.0, 410.0),
        rng.uniform_f32(138.0, 162.0),
    );
    let ghost_b = rng.uniform_f32(2.5, 5.0);
    fill_circle(&mut pm, s2(bx + ghost_b), s2(by - ghost_b * 0.6), s2(br), &solid_a(pal.ink, 0.22));
    fill_circle(&mut pm, s2(bx), s2(by), s2(br), &solid_a(pal.ink, 0.62));
    // drum grain: paper pinholes over both layers
    let paper = solid_a(pal.paper, 0.85);
    let holes = 620 + rng.below(240);
    for _ in 0..holes {
        let x = rng.uniform_f32(60.0, ART - 60.0);
        let y = rng.uniform_f32(90.0, ART - 60.0);
        let in_disc = (x - bx) * (x - bx) + (y - by) * (y - by) < (br * 0.98) * (br * 0.98);
        // crescent test: sample the quad curve at nearest t
        let mut in_cres = false;
        let t = ((x - ax0) / (ax1 - ax0)).clamp(0.0, 1.0);
        let cpts = &apts;
        let idx = ((cpts.len() as f32 - 1.0) * t) as usize % cpts.len();
        let (cxp, cyp) = cpts[idx];
        let d = ((s2(x) - cxp) * (s2(x) - cxp) + (s2(y) - cyp) * (s2(y) - cyp)).sqrt();
        if d < s2(a_w * 0.45) {
            in_cres = true;
        }
        if in_disc || in_cres {
            fill_circle(&mut pm, s2(x), s2(y), s2(rng.uniform_f32(0.6, 1.4)), &paper);
        }
    }
    // accent grain specks on the crescent edge
    let agrain = solid_a(pal.accent, 0.8);
    for _ in 0..90 {
        let i = rng.below(apts.len());
        let (px, py) = apts[i];
        let a = rng.uniform_f32(0.0, TAU);
        let d = rng.uniform_f32(0.0, s2(a_w * 0.4));
        fill_circle(&mut pm, px + a.cos() * d, py + a.sin() * d, s2(1.0), &agrain);
    }
    // misfeed streak across the bottom
    let my = rng.uniform_f32(500.0, 540.0);
    let mx0 = rng.uniform_f32(60.0, 120.0);
    let mx1 = ART - mx0;
    line(&mut pm, s2(mx0), s2(my), s2(mx1), s2(my + rng.uniform_f32(-4.0, 4.0)),
         s2(rng.uniform_f32(16.0, 26.0)), &solid_a(pal.ink, 0.10));
    // registration cross
    let crop = solid_a(pal.ink, 0.7);
    stroke_circle(&mut pm, s2(560.0), s2(66.0), s2(9.0), s2(1.2), &crop);
    line(&mut pm, s2(546.0), s2(66.0), s2(574.0), s2(66.0), s2(1.2), &crop);
    line(&mut pm, s2(560.0), s2(52.0), s2(560.0), s2(80.0), s2(1.2), &crop);
    pm
}

// ---------------------------------------------------------------------------
// 13. mono_letterpress_ink — locked furniture: a crisp initial block with
//     a paper counter, bars printed type-high with the squeeze rim (ink
//     pushed out past the crisp edge), a deboss shadow, and a brayered
//     (uneven) rule. One accent slat.
// ---------------------------------------------------------------------------

/// A letterpress sort: fill + squeeze rim + deboss offset shadow.
fn lp_block(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    fill: &tiny_skia::Paint,
    rim: &tiny_skia::Paint,
    deboss: &tiny_skia::Paint,
) {
    // squeeze halo just outside the crisp edge
    stroke_rect(pm, s2(x - 1.9), s2(y - 1.9), s2(w + 3.8), s2(h + 3.8), s2(2.4), rim);
    // deboss shadow offset toward the light's opposite
    fill_rect(pm, s2(x + 2.2), s2(y + 2.6), s2(w), s2(h), deboss);
    // crisp impression
    fill_rect(pm, s2(x), s2(y), s2(w), s2(h), fill);
}

fn letterpress_ink(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let fill = solid_a(pal.ink, 0.94);
    let rim = solid_a(pal.ink, 0.30);
    let deboss = solid_a(pal.muted, 0.30);
    // the chase
    let frame = solid_a(pal.ink, 0.7);
    stroke_rect(&mut pm, s2(64.0), s2(84.0), s2(472.0), s2(456.0), s2(2.4), &frame);
    stroke_rect(&mut pm, s2(72.0), s2(92.0), s2(456.0), s2(440.0), s2(0.8),
                 &solid_a(pal.muted, 0.5));
    // initial block with paper counter
    let (ix, iy, iw, ih) = (96.0, 116.0, 186.0, 186.0);
    lp_block(&mut pm, ix, iy, iw, ih, &fill, &rim, &deboss);
    let (pcx, pcy, pr) = (ix + iw * 0.5, iy + ih * 0.5, 52.0);
    fill_circle(&mut pm, s2(pcx), s2(pcy), s2(pr), &solid(pal.paper));
    // counter notch: a crisp paper slit through the counter
    line(&mut pm, s2(pcx - 34.0), s2(pcy + 18.0), s2(pcx + 34.0), s2(pcy + 18.0), s2(9.0),
         &solid(pal.paper));
    // accent slat beside the initial
    let acc_fill = solid_a(pal.accent, 0.94);
    lp_block(&mut pm, 306.0, 116.0, 26.0, 186.0, &acc_fill, &rim, &deboss);
    // brayered rule: alpha uneven along its length (strips)
    let (rx, ry, rw, rh) = (96.0, 330.0, 236.0, 30.0);
    let strips = 14;
    for i in 0..strips {
        let a = rng.uniform_f32(0.62, 0.96);
        fill_rect(&mut pm, s2(rx + rw * i as f32 / strips as f32), s2(ry),
                  s2(rw / strips as f32 + 0.8), s2(rh), &solid_a(pal.ink, a));
    }
    stroke_rect(&mut pm, s2(rx - 1.9), s2(ry - 1.9), s2(rw + 3.8), s2(rh + 3.8), s2(2.4), &rim);
    // furniture sorts row
    let sorts = [
        (356.0, 330.0, 126.0, 30.0),
        (96.0, 380.0, 62.0, 26.0),
        (170.0, 380.0, 62.0, 26.0),
        (244.0, 380.0, 88.0, 26.0),
    ];
    for &(sx, sy, sw, sh) in &sorts {
        lp_block(&mut pm, sx, sy, sw, sh, &fill, &rim, &deboss);
    }
    // a wide low slab grounding the form
    lp_block(&mut pm, 96.0, 448.0, 386.0, 40.0, &fill, &rim, &deboss);
    // quoins locking the corners of the chase
    let q = 18.0f32;
    let quoin = solid_a(pal.ink, 0.85);
    for &(qx, qy, dx, dy) in &[
        (80.0, 100.0, 1.0, 1.0),
        (520.0 - q, 100.0, -1.0, 1.0),
        (80.0, 524.0 - q, 1.0, -1.0),
        (520.0 - q, 524.0 - q, -1.0, -1.0),
    ] {
        line(&mut pm, s2(qx), s2(qy), s2(qx + dx * q), s2(qy), s2(3.2), &quoin);
        line(&mut pm, s2(qx), s2(qy), s2(qx), s2(qy + dy * q), s2(3.2), &quoin);
    }
    pm
}

// ---------------------------------------------------------------------------
// 14. mono_copper_wheel — a bright-cut fan: tapering polished strokes
//     radiating from a medallion, roulette-dotted arc rows between them,
//     echo arcs above. Engraver's ornament, one accent ray.
// ---------------------------------------------------------------------------

fn copper_wheel(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ox = rng.uniform_f32(292.0, 308.0);
    let oy = rng.uniform_f32(470.0, 492.0);
    let ink = solid(pal.ink);
    let rays = 9 + rng.below(5);
    let a0 = -std::f32::consts::PI + rng.uniform_f32(-0.15, 0.15);
    let a1 = rng.uniform_f32(-0.15, 0.15);
    let acc_ray = rng.below(rays);
    let r_in = rng.uniform_f32(56.0, 70.0);
    let r_out = rng.uniform_f32(225.0, 245.0);
    for i in 0..rays {
        let ang = a0 + (a1 - a0) * i as f32 / (rays - 1) as f32 + rng.uniform_f32(-0.02, 0.02);
        // tapering bright cut: segmented, width 5.2 -> 0.9
        let steps = 9;
        for k in 0..steps {
            let t0 = r_in + (r_out - r_in) * k as f32 / steps as f32;
            let t1 = r_in + (r_out - r_in) * (k + 1) as f32 / steps as f32;
            let w = 5.2 - 4.4 * (k as f32 / steps as f32);
            let tone = if i == acc_ray {
                solid(pal.accent)
            } else {
                solid(lerp(pal.ink, pal.muted, (k as f64 / steps as f64) * 0.55))
            };
            line(&mut pm, s2(ox + ang.cos() * t0), s2(oy + ang.sin() * t0),
                 s2(ox + ang.cos() * t1), s2(oy + ang.sin() * t1), s2(w), &tone);
        }
    }
    // roulette dotted arc rows between the rays
    let rings = 4 + rng.below(3);
    for ring in 0..rings {
        let rr = r_in + (r_out - r_in) * (ring as f32 + 0.5) / rings as f32;
        let dsz = 2.3 - 1.0 * ring as f32 / rings as f32;
        let mut a = a0;
        let step = 9.5f32 / rr;
        while a < a1 {
            let x = ox + a.cos() * rr;
            let y = oy + a.sin() * rr;
            fill_circle(&mut pm, s2(x), s2(y), s2(dsz * rng.uniform_f32(0.8, 1.2)), &ink);
            a += step;
        }
    }
    // echo arcs above the fan (roulette half-rows)
    for (ei, &(rdelta, span)) in [(0.0f32, 2.4f32), (0.55f32, 1.85f32)].iter().enumerate() {
        let rr = 268.0 + rdelta * 40.0 + ei as f32 * 12.0;
        let n = (span * rr / 11.0) as usize;
        for k in 0..=n {
            let ang = -std::f32::consts::FRAC_PI_2 - span / 2.0 + span * k as f32 / n.max(1) as f32;
            let x = ox + ang.cos() * rr;
            let y = oy + ang.sin() * rr;
            if y > 40.0 {
                fill_circle(&mut pm, s2(x), s2(y), s2(1.3), &solid_a(pal.muted, 0.8));
            }
        }
    }
    // medallion at the origin
    stroke_circle(&mut pm, s2(ox), s2(oy), s2(34.0), s2(1.4), &ink);
    stroke_circle(&mut pm, s2(ox), s2(oy), s2(27.0), s2(0.8), &solid_a(pal.muted, 0.6));
    fill_circle(&mut pm, s2(ox), s2(oy), s2(7.0), &ink);
    // base line under the fan
    let gy = oy + rng.uniform_f32(20.0, 30.0);
    line(&mut pm, s2(70.0), s2(gy), s2(530.0), s2(gy), s2(1.6), &solid_a(pal.ink, 0.8));
    // dotted counterweight ticks on the base line
    let mut x = 96.0f32;
    while x < 504.0 {
        line(&mut pm, s2(x), s2(gy + 5.0), s2(x), s2(gy + 9.0), s2(1.0), &solid_a(pal.ink, 0.6));
        x += 14.0;
    }
    pm
}

// ---------------------------------------------------------------------------
// 15. mono_chiaroscuro — one drapery figure pulled from three tone blocks:
//     a light block washes broad arcs, a mid block offsets narrower bands,
//     the line block draws the contours and dark hatching. Registration
//     offsets let each plate read at the edges.
// ---------------------------------------------------------------------------

fn chiaroscuro(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let light = lerp(pal.ink, pal.paper, 0.74);
    let mid = lerp(pal.ink, pal.paper, 0.45);
    // registration offsets per block
    let off_l = (rng.uniform_f32(-4.0, 4.0), rng.uniform_f32(-4.0, 4.0));
    let off_m = (rng.uniform_f32(-4.0, 4.0), rng.uniform_f32(-4.0, 4.0));
    let off_d = (rng.uniform_f32(-2.5, 2.5), rng.uniform_f32(-2.5, 2.5));
    let nb = 3 + rng.below(2);
    // broad drapery sweep geometry (shared)
    let sweep_ang = rng.uniform_f32(0.25, 0.55);
    let mut bands: Vec<(f32, f32, f32, f32)> = Vec::new(); // x0,y0,x1,y1
    let bx0 = rng.uniform_f32(60.0, 110.0);
    let by0 = rng.uniform_f32(150.0, 200.0);
    for i in 0..nb {
        let t = i as f32 / (nb - 1) as f32;
        let x1 = 520.0 - t * rng.uniform_f32(30.0, 90.0);
        let y1 = by0 + 180.0 + sweep_ang * 330.0 * t;
        bands.push((bx0 + t * 40.0, by0 + t * 150.0, x1, y1));
    }
    let rad = 0.16 + rng.uniform_f32(-0.04, 0.04);
    // light block: wide translucent arcs
    for &(x0, y0, x1, y1) in &bands {
        let pts = quad_edge_points(s2(x0 + off_l.0), s2(y0 + off_l.1), s2(x1 + off_l.0),
                                   s2(y1 + off_l.1), rad, 26);
        polyline(&mut pm, &pts, s2(92.0), &solid_a(light, 0.55));
    }
    // mid block: narrower, offset differently
    for &(x0, y0, x1, y1) in &bands {
        let pts = quad_edge_points(s2(x0 + off_m.0), s2(y0 + off_m.1), s2(x1 + off_m.0),
                                   s2(y1 + off_m.1), rad * 1.15, 26);
        polyline(&mut pm, &pts, s2(60.0), &solid_a(mid, 0.6));
    }
    // line block: contours tracing band edges + dark hatching at the folds
    let ink = solid(pal.ink);
    for &(x0, y0, x1, y1) in &bands {
        for side in [-1.0f32, 1.0] {
            let pts = quad_edge_points(s2(x0 + off_d.0), s2(y0 + off_d.1), s2(x1 + off_d.0),
                                       s2(y1 + off_d.1), rad, 26);
            // offset the contour polyline perpendicular-ish by shifting in y
            let shifted: Vec<(f32, f32)> = pts
                .iter()
                .map(|&(x, y)| (x, y + s2(side * 30.0)))
                .collect();
            polyline(&mut pm, &shifted, s2(3.0), &ink);
        }
        // fold hatching: short strokes along the band
        let n = 26;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let px = x0 + (x1 - x0) * t;
            let py = y0 + (y1 - y0) * t - 14.0;
            let hh = 26.0 * (1.0 - (2.0 * t - 1.0).powi(2)).max(0.15);
            line(&mut pm, s2(px), s2(py), s2(px + 10.0), s2(py + hh), s2(1.4), &ink);
        }
    }
    // paper highlights cut into the lightest zone
    let paper = solid_a(pal.paper, 0.8);
    for &(x0, y0, x1, y1) in &bands {
        let pts = quad_edge_points(s2(x0), s2(y0), s2(x1), s2(y1), rad, 26);
        for i in (2..pts.len() - 2).step_by(3) {
            let (px, py) = pts[i];
            line(&mut pm, px, py, px + s2(7.0), py - s2(22.0), s2(1.8), &paper);
        }
    }
    // block registration crosses (accent used as the printer's marks)
    let reg = solid(pal.accent);
    for &(rx, ry) in &[(70.0, 540.0), (530.0, 540.0)] {
        line(&mut pm, s2(rx - 8.0), s2(ry), s2(rx + 8.0), s2(ry), s2(1.2), &reg);
        line(&mut pm, s2(rx), s2(ry - 8.0), s2(rx), s2(ry + 8.0), s2(1.2), &reg);
    }
    pm
}

// ---------------------------------------------------------------------------
// 16. mono_etching_ground — a doodled knot of wobbly loops pulled from a
//     hard ground plate: the ground resisted in skips (gaps), foul-bite
//     speckle hovers nearby, trial scratches sit at the margin. One loop
//     pulled in accent.
// ---------------------------------------------------------------------------

/// Draw one wobbly closed loop as sketchy runs with ground-skips.
fn scribble_loop(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    rot: f32,
    wobble_seed: f32,
    w: f32,
    paint: &tiny_skia::Paint,
    skip_p: f64,
    rng: &mut Pcg64,
) {
    let n = 44;
    let (rc, rs) = (rot.cos(), rot.sin());
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let t = TAU * i as f32 / n as f32;
        let wob = 1.0
            + 0.14 * (3.0 * t + wobble_seed).sin()
            + 0.08 * (5.0 * t + wobble_seed * 2.7).sin();
        let ex = rx * wob * t.cos();
        let ey = ry * wob * t.sin();
        pts.push((s2(cx + ex * rc - ey * rs), s2(cy + ex * rs + ey * rc)));
    }
    // draw as runs, skipping some (the ground resisted the acid)
    let mut i = 0;
    while i < pts.len() - 1 {
        if rng.bernoulli(skip_p) {
            i += 1 + rng.below(3) as usize;
            continue;
        }
        let run = 3 + rng.below(7) as usize;
        let end = (i + run).min(pts.len() - 1);
        polyline(pm, &pts[i..=end], s2(w), paint);
        i = end + 1;
    }
}

fn etching_ground(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    // the main knot: overlapping loops around a wandering centre
    let kx = rng.uniform_f32(280.0, 320.0);
    let ky = rng.uniform_f32(285.0, 320.0);
    let nl = 22 + rng.below(12);
    let acc_loop = rng.below(nl);
    for i in 0..nl {
        let drift = TAU * i as f32 * 0.618;
        let cx = kx + drift.cos() * rng.uniform_f32(10.0, 46.0);
        let cy = ky + drift.sin() * rng.uniform_f32(8.0, 38.0);
        let rx = rng.uniform_f32(70.0, 128.0);
        let ry = rx * rng.uniform_f32(0.55, 0.85);
        let paint = if i == acc_loop { &acc } else { &ink };
        let w = if i == acc_loop { 2.4 } else { rng.uniform_f32(1.3, 2.3) };
        scribble_loop(&mut pm, cx, cy, rx, ry, rng.uniform_f32(0.0, TAU),
                      rng.uniform_f32(0.0, TAU), w, paint, 0.16, rng);
    }
    // a smaller satellite scribble claiming the top-right
    let nl2 = 6 + rng.below(5);
    for _ in 0..nl2 {
        let cx = rng.uniform_f32(430.0, 490.0);
        let cy = rng.uniform_f32(110.0, 170.0);
        let rx = rng.uniform_f32(24.0, 46.0);
        scribble_loop(&mut pm, cx, cy, rx, rx * rng.uniform_f32(0.6, 0.9),
                      rng.uniform_f32(0.0, TAU), rng.uniform_f32(0.0, TAU),
                      rng.uniform_f32(1.1, 1.8), &ink, 0.20, rng);
    }
    // foul-bite speckle near the knot
    let foul = solid_a(pal.ink, 0.5);
    for _ in 0..130 {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = rng.uniform_f32(120.0, 240.0);
        let x = (kx + a.cos() * rr).clamp(50.0, 550.0);
        let y = (ky + a.sin() * rr * 0.8).clamp(50.0, 550.0);
        fill_circle(&mut pm, s2(x), s2(y), s2(rng.uniform_f32(0.5, 1.2)), &foul);
    }
    // trial scratches at the margin (the printer testing the ground)
    for _ in 0..5 {
        let x = rng.uniform_f32(52.0, 150.0);
        let y = rng.uniform_f32(530.0, 552.0);
        let l = rng.uniform_f32(10.0, 34.0);
        let a = rng.uniform_f32(-0.2, 0.2);
        line(&mut pm, s2(x), s2(y), s2(x + a.cos() * l), s2(y + a.sin() * l),
             s2(rng.uniform_f32(1.0, 2.2)), &ink);
    }
    pm
}

// ---------------------------------------------------------------------------
// 17. mono_dust_grain — a tonal training band across the plate carrying a
//     dust mote field (specks with tiny comet tails), hairline scratches,
//     and a glowing accent mote cluster.
// ---------------------------------------------------------------------------

fn dust_grain(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let (y0, y1) = (rng.uniform_f32(190.0, 215.0), rng.uniform_f32(415.0, 445.0));
    // the band: translucent strips with a left-dark gradient
    let strips = 22;
    let h = (y1 - y0) / strips as f32;
    for i in 0..strips {
        // x-position gradient: darker toward the left
        let xseg = 10;
        for k in 0..xseg {
            let xk = 44.0 + (ART - 88.0) * k as f32 / xseg as f32;
            let wseg = (ART - 88.0) / xseg as f32;
            let t = 1.0 - k as f32 / xseg as f32; // 1 at left
            let tone = lerp(pal.ink, pal.muted, rng.uniform(0.1, 0.4));
            let a = (0.08 + 0.16 * t) * rng.uniform_f32(0.85, 1.1);
            fill_rect(&mut pm, s2(xk), s2(y0 + i as f32 * h), s2(wseg + 0.8), s2(h + 0.8),
                      &solid_a(tone, a));
        }
    }
    // band edge rules + ticks
    let rule = solid_a(pal.ink, 0.55);
    line(&mut pm, s2(44.0), s2(y0), s2(ART - 44.0), s2(y0), s2(0.9), &rule);
    line(&mut pm, s2(44.0), s2(y1), s2(ART - 44.0), s2(y1), s2(0.9), &rule);
    let mut x = 70.0f32;
    while x < ART - 60.0 {
        line(&mut pm, s2(x), s2(y0 - 6.0), s2(x), s2(y0 - 2.0), s2(0.8), &rule);
        line(&mut pm, s2(x), s2(y1 + 2.0), s2(x), s2(y1 + 6.0), s2(0.8), &rule);
        x += 42.0;
    }
    // dust motes: dark specks with comet tails, denser at the left-dark end
    let motes = 320 + rng.below(160);
    let mote_ink = solid_a(pal.ink, 0.85);
    for _ in 0..motes {
        let x = rng.uniform_f32(48.0, ART - 48.0);
        let bias = (1.0 - x / ART).max(0.1);
        let y = if rng.bernoulli(0.72) {
            rng.uniform_f32(y0, y1)
        } else {
            rng.uniform_f32(60.0, ART - 60.0)
        };
        let p = (0.35 + 0.65 * bias).min(1.0);
        if !rng.bernoulli(p as f64) {
            continue;
        }
        let sz = rng.uniform_f32(0.7, 1.9);
        fill_circle(&mut pm, s2(x), s2(y), s2(sz), &mote_ink);
        if rng.bernoulli(0.4) {
            let a = rng.uniform_f32(0.0, TAU);
            let tl = rng.uniform_f32(4.0, 12.0);
            line(&mut pm, s2(x), s2(y), s2(x + a.cos() * tl), s2(y + a.sin() * tl),
                 s2(0.7), &solid_a(pal.ink, 0.5));
        }
    }
    // scratches: long white (paper) hairlines and one dark scratch
    let paper = solid_a(pal.paper, 0.85);
    let nscr = 3 + rng.below(3);
    for i in 0..nscr {
        let x = rng.uniform_f32(60.0, ART - 60.0);
        let ang = rng.uniform_f32(1.1, 1.5) * if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
        let l = rng.uniform_f32(160.0, 280.0);
        let yy = if i == 0 { y0 - 20.0 } else { rng.uniform_f32(y0 - 40.0, y1 + 40.0) };
        line(&mut pm, s2(x), s2(yy), s2(x + ang.cos() * l), s2(yy + ang.sin() * l),
             s2(rng.uniform_f32(0.8, 1.6)), &paper);
    }
    line(&mut pm, s2(120.0), s2((y0 + y1) / 2.0 + 30.0), s2(300.0), s2((y0 + y1) / 2.0 - 20.0),
         s2(1.1), &solid_a(pal.ink, 0.5));
    // accent: a glowing mote cluster
    let acc = solid(pal.accent);
    let (ax, ay) = (rng.uniform_f32(330.0, 470.0), rng.uniform_f32(y0 + 20.0, y1 - 20.0));
    for _ in 0..14 {
        let a = rng.uniform_f32(0.0, TAU);
        let rr = rng.f64().sqrt() as f32 * 26.0;
        fill_circle(&mut pm, s2(ax + a.cos() * rr), s2(ay + a.sin() * rr * 0.7),
                    s2(rng.uniform_f32(1.0, 2.2)), &acc);
    }
    pm
}

// ---------------------------------------------------------------------------
// 18. mono_plate_wipe — full plate tone wiped with sweeping towel arcs that
//     reveal the paper: big-radius arc trails with ragged inner edges, a
//     few leftover ink pools, one rag streak in accent.
// ---------------------------------------------------------------------------

fn plate_wipe(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 40.0f32;
    // plate tone: translucent strips, tone varying
    let strips = 20;
    let sh = (ART - 2.0 * m) / strips as f32;
    for i in 0..strips {
        let tone = lerp(pal.ink, pal.muted, rng.uniform(0.0, 0.35));
        fill_rect(&mut pm, s2(m), s2(m + i as f32 * sh), s2(ART - 2.0 * m), s2(sh + 0.8),
                  &solid_a(tone, rng.uniform_f32(0.14, 0.22)));
    }
    stroke_rect(&mut pm, s2(m), s2(m), s2(ART - 2.0 * m), s2(ART - 2.0 * m), s2(1.2),
                &solid_a(pal.ink, 0.6));
    // wipe arcs from a far centre (the towel's sweep): angular range that
    // crosses the plate = min..max corner angle
    let dir = rng.below(4);
    let (wcx, wcy) = match dir {
        0 => (-170.0, -140.0),
        1 => (ART + 170.0, -140.0),
        2 => (-170.0, ART + 140.0),
        _ => (ART + 170.0, ART + 140.0),
    };
    let mut angs: Vec<f32> = [
        (m, m),
        (ART - m, m),
        (m, ART - m),
        (ART - m, ART - m),
    ]
    .iter()
    .map(|&(px, py)| (py - wcy).atan2(px - wcx))
    .collect();
    angs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let (a0, a1) = (angs[0], angs[3]);
    let narcs = 14 + rng.below(6);
    let r0 = rng.uniform_f32(270.0, 330.0);
    let rstep = rng.uniform_f32(38.0, 56.0);
    let acc_arc = rng.below(narcs);
    for k in 0..narcs {
        let rr = r0 + k as f32 * rstep;
        let base_alpha = rng.uniform_f32(0.6, 0.85);
        let acc = k == acc_arc;
        let soft = if acc {
            solid_a(pal.accent, 0.28)
        } else {
            solid_a(pal.paper, base_alpha * 0.45)
        };
        let crisp = if acc {
            solid_a(pal.accent, 0.55)
        } else {
            solid_a(pal.paper, base_alpha)
        };
        let steps = 110;
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let wcore = rng.uniform_f32(9.0, 20.0);
        let jx = rng.uniform_f32(-2.5, 2.5);
        for i in 0..=steps {
            let t = a0 + (a1 - a0) * i as f32 / steps as f32;
            let x = wcx + (rr + jx) * t.cos();
            let y = wcy + (rr + jx) * t.sin();
            if x < m + 4.0 || x > ART - m - 4.0 || y < m + 4.0 || y > ART - m - 4.0 {
                if pts.len() > 2 {
                    // soft shoulder then crisp core of the wipe trail
                    polyline(&mut pm, &pts, s2(wcore + 9.0), &soft);
                    polyline(&mut pm, &pts, s2(wcore), &crisp);
                }
                pts.clear();
                continue;
            }
            pts.push((s2(x), s2(y)));
        }
        if pts.len() > 2 {
            polyline(&mut pm, &pts, s2(wcore + 9.0), &soft);
            polyline(&mut pm, &pts, s2(wcore), &crisp);
        }
        // ink ridge left between towel passes: a thin dark arc
        if k % 2 == 1 {
            let ridge = solid_a(pal.ink, rng.uniform_f32(0.30, 0.42));
            let rk = rr + rstep * 0.5;
            let mut rpts: Vec<(f32, f32)> = Vec::new();
            for i in 0..=90 {
                let t = a0 + (a1 - a0) * i as f32 / 90.0;
                let x = wcx + rk * t.cos();
                let y = wcy + rk * t.sin();
                if x < m + 4.0 || x > ART - m - 4.0 || y < m + 4.0 || y > ART - m - 4.0 {
                    if rpts.len() > 2 {
                        polyline(&mut pm, &rpts, s2(rng.uniform_f32(1.6, 3.2)), &ridge);
                    }
                    rpts.clear();
                    continue;
                }
                rpts.push((s2(x), s2(y)));
            }
            if rpts.len() > 2 {
                polyline(&mut pm, &rpts, s2(rng.uniform_f32(1.6, 3.2)), &ridge);
            }
        }
    }
    // leftover ink pools where the towel missed, with a wiped rim
    for _ in 0..5 {
        let x = rng.uniform_f32(90.0, ART - 90.0);
        let y = rng.uniform_f32(90.0, ART - 90.0);
        let r = rng.uniform_f32(16.0, 42.0);
        fill_circle(&mut pm, s2(x), s2(y), s2(r), &solid_a(pal.ink, 0.36));
        stroke_circle(&mut pm, s2(x), s2(y), s2(r + 3.0), s2(1.2), &solid_a(pal.ink, 0.3));
    }
    pm
}

// ---------------------------------------------------------------------------
// 19. mono_marbled_plate — combed marbling: wavy bands whose phases
//     mirror row-to-row (braiding chevrons), cut by vertical comb stabs in
//     paper, two bands charged in accent.
// ---------------------------------------------------------------------------

fn marbled_plate(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 44.0f32;
    let rows = 9 + rng.below(4);
    let band_h = (ART - 2.0 * m) / rows as f32;
    let lam = rng.uniform_f32(150.0, 240.0);
    let amp = rng.uniform_f32(9.0, 16.0);
    let acc_rows = (rng.below(rows), 1 + rng.below((rows - 2) as usize));
    for r in 0..rows {
        let yc = m + band_h * (r as f32 + 0.5);
        let phase = if r % 2 == 0 { 0.0 } else { std::f32::consts::PI };
        let drift = rng.uniform_f32(-6.0, 6.0) * (r as f32 / rows as f32);
        // tone cycle
        let tone = if r == acc_rows.0 || r == acc_rows.1 {
            pal.accent
        } else if r % 3 == 0 {
            lerp(pal.ink, pal.muted, 0.35)
        } else if r % 3 == 1 {
            pal.ink
        } else {
            lerp(pal.ink, pal.muted, 0.15)
        };
        let alpha = if r == acc_rows.0 || r == acc_rows.1 {
            rng.uniform_f32(0.5, 0.62)
        } else {
            rng.uniform_f32(0.58, 0.72)
        };
        let paint = solid_a(tone, alpha);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let mut x = m - 8.0;
        while x < ART - m + 8.0 {
            let y = yc + amp * (TAU * x / lam + phase).sin() + drift
                + rng.uniform_f32(-1.2, 1.2);
            pts.push((s2(x), s2(y.clamp(m + 6.0, ART - m - 6.0))));
            x += 6.0;
        }
        polyline(&mut pm, &pts, s2(band_h * 0.86), &paint);
        // paper separation between bands
        let sep = solid_a(pal.paper, 0.9);
        let mut sy: Vec<(f32, f32)> = Vec::new();
        let mut x = m - 8.0;
        while x < ART - m + 8.0 {
            let y = yc + amp * (TAU * x / lam + phase).sin() + drift - band_h * 0.45;
            sy.push((s2(x), s2(y.clamp(m + 4.0, ART - m - 4.0))));
            x += 6.0;
        }
        polyline(&mut pm, &sy, s2(2.2), &sep);
    }
    // comb stabs: vertical paper zigzags cutting the braid
    let stabs = 4 + rng.below(4);
    for i in 0..stabs {
        let x0 = m + 30.0 + (ART - 2.0 * m - 60.0) * i as f32 / (stabs - 1).max(1) as f32;
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let mut y = m + 10.0;
        let mut up = rng.bernoulli(0.5);
        while y < ART - m - 10.0 {
            pts.push((s2(x0 + if up { 0.0 } else { 14.0 }), s2(y)));
            up = !up;
            y += rng.uniform_f32(20.0, 30.0);
        }
        polyline(&mut pm, &pts, s2(rng.uniform_f32(3.5, 6.0)), &solid_a(pal.paper, 0.95));
    }
    pm
}

// ---------------------------------------------------------------------------
// 20. mono_crayon_litho — a splatter wash graded across the plate (dense
//     low-left to sparse high-right) with a resist reserve disc holding
//     clean paper; soft under-wash patches; a few accent droplets.
// ---------------------------------------------------------------------------

fn crayon_litho(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // soft under-wash patches (the greasy wash field)
    let nwash = 3 + rng.below(3);
    for _ in 0..nwash {
        let x = rng.uniform_f32(150.0, 380.0);
        let y = rng.uniform_f32(220.0, 420.0);
        let r = rng.uniform_f32(120.0, 200.0);
        fill_circle(&mut pm, s2(x), s2(y), s2(r), &solid_a(lerp(pal.ink, pal.muted, 0.3), 0.14));
    }
    // resist reserve: clean disc upper-right
    let (rx, ry, rr) = (
        rng.uniform_f32(410.0, 450.0),
        rng.uniform_f32(150.0, 190.0),
        rng.uniform_f32(86.0, 118.0),
    );
    let in_reserve = |x: f32, y: f32| -> bool {
        let dx = x - rx;
        let dy = y - ry;
        dx * dx + dy * dy < rr * rr
    };
    // splatter: graded dense bottom-left -> sparse top-right
    let splats = 950 + rng.below(350);
    let ink = solid_a(pal.ink, 0.85);
    let acc = solid_a(pal.accent, 0.85);
    let mut placed = 0usize;
    let mut tries = 0usize;
    while placed < splats && tries < splats * 6 {
        tries += 1;
        // biased sampling toward bottom-left
        let x = 40.0 + (ART - 80.0) * rng.f64().powf(0.62) as f32;
        let y = ART - 40.0 - (ART - 80.0) * rng.f64().powf(0.62) as f32;
        if in_reserve(x, y) {
            continue;
        }
        placed += 1;
        let sz = rng.uniform_f32(0.7, 3.2);
        let paint = if rng.bernoulli(0.045) { &acc } else { &ink };
        fill_circle(&mut pm, s2(x), s2(y), s2(sz), paint);
        // satellite droplet
        if rng.bernoulli(0.22) {
            let a = rng.uniform_f32(0.0, TAU);
            let d = sz + rng.uniform_f32(2.0, 7.0);
            fill_circle(&mut pm, s2(x + a.cos() * d), s2(y + a.sin() * d),
                        s2(sz * rng.uniform_f32(0.3, 0.6)), paint);
        }
        // directional streak splat
        if rng.bernoulli(0.10) {
            let a = rng.uniform_f32(0.0, TAU);
            let l = rng.uniform_f32(6.0, 18.0);
            line(&mut pm, s2(x), s2(y), s2(x + a.cos() * l), s2(y + a.sin() * l),
                 s2(sz * 0.8), paint);
        }
    }
    // reserve edge: faint irregular hairline (the resist boundary)
    let edge = solid_a(pal.muted, 0.55);
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for i in 0..=54 {
        let t = TAU * i as f32 / 54.0;
        let wob = 1.0 + 0.06 * (3.0 * t + 1.3).sin() + 0.04 * (7.0 * t).sin();
        pts.push((s2(rx + rr * wob * t.cos()), s2(ry + rr * wob * t.sin())));
    }
    polyline(&mut pm, &pts, s2(0.9), &edge);
    pm
}

// ---------------------------------------------------------------------------
// 21. mono_wax_resist — batik plate logic: translucent wax islands take
//     the tone while organic branching cracks fill with ink, pooling in
//     beads at every junction. Late-generation beads pool in accent.
// ---------------------------------------------------------------------------

fn wax_resist(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 44.0f32;
    // wax islands: translucent tonal blobs (the resist took a light tone)
    let nis = 4 + rng.below(3);
    let mut islands: Vec<(f32, f32, f32)> = Vec::new();
    for i in 0..nis {
        let ang = TAU * i as f32 / nis as f32 + rng.uniform_f32(0.0, 0.5);
        let d = rng.uniform_f32(60.0, 110.0);
        islands.push((300.0 + ang.cos() * d, 300.0 + ang.sin() * d * 0.8, rng.uniform_f32(105.0, 150.0)));
    }
    for &(ix, iy, ir) in &islands {
        // each island is a cluster of soft circles
        let tone = lerp(pal.ink, pal.muted, rng.uniform(0.3, 0.55));
        for _ in 0..4 {
            let a = rng.uniform_f32(0.0, TAU);
            let d = rng.uniform_f32(0.0, ir * 0.35);
            fill_circle(&mut pm, s2(ix + a.cos() * d), s2(iy + a.sin() * d),
                        s2(ir * rng.uniform_f32(0.7, 1.0)), &solid_a(tone, rng.uniform_f32(0.18, 0.30)));
        }
    }
    // the crack network: branching organic walks with pooling beads
    let ink = solid(pal.ink);
    let ink_soft = solid_a(pal.ink, 0.85);
    let acc = solid(pal.accent);
    let seeds = 4 + rng.below(4);
    struct Walk {
        x: f32,
        y: f32,
        ang: f32,
        gen: u8,
    }
    let mut walkers: Vec<Walk> = Vec::new();
    for _ in 0..seeds {
        walkers.push(Walk {
            x: rng.uniform_f32(120.0, 480.0),
            y: rng.uniform_f32(120.0, 480.0),
            ang: rng.uniform_f32(0.0, TAU),
            gen: 0,
        });
    }
    let mut budget = 620i32;
    while !walkers.is_empty() && budget > 0 {
        budget -= 1;
        let mut w = walkers.pop().unwrap();
        let step = rng.uniform_f32(9.0, 15.0);
        let na = w.ang + rng.uniform_f32(-0.35, 0.35);
        let nx = w.x + na.cos() * step;
        let ny = w.y + na.sin() * step;
        let taper = if w.gen == 0 { 1.0 } else { 0.72f32.powi(w.gen as i32) };
        let cw = (4.6 * taper).max(1.6);
        line(&mut pm, s2(w.x), s2(w.y), s2(nx), s2(ny), s2(cw), if w.gen == 0 { &ink } else { &ink_soft });
        // pooling bead at the joint
        let bead = (2.2 + 2.6 * taper).max(1.4);
        let bead_paint = if w.gen >= 2 { &acc } else { &ink };
        fill_circle(&mut pm, s2(w.x), s2(w.y), s2(bead), bead_paint);
        w.x = nx;
        w.y = ny;
        w.ang = na;
        if w.x < m + 8.0 || w.x > ART - m - 8.0 || w.y < m + 8.0 || w.y > ART - m - 8.0 {
            continue; // walker leaves the plate
        }
        if w.gen < 3 && rng.bernoulli(0.055) {
            walkers.push(Walk {
                x: w.x,
                y: w.y,
                ang: w.ang + rng.uniform_f32(0.5, 1.2) * if rng.bernoulli(0.5) { 1.0 } else { -1.0 },
                gen: w.gen + 1,
            });
        }
        walkers.push(w);
    }
    // wax flakes: paper chips inside the islands
    let paper = solid(pal.paper);
    for _ in 0..10 {
        let &(ix, iy, ir) = &islands[rng.below(islands.len())];
        let a = rng.uniform_f32(0.0, TAU);
        let d = rng.uniform_f32(0.0, ir * 0.6);
        let x = ix + a.cos() * d;
        let y = iy + a.sin() * d;
        fill_rect(&mut pm, s2(x - 3.0), s2(y - 2.0), s2(6.0), s2(4.0), &paper);
    }
    // plate mark
    stroke_rect(&mut pm, s2(m), s2(m), s2(ART - 2.0 * m), s2(ART - 2.0 * m), s2(1.0),
                &solid_a(pal.ink, 0.5));
    pm
}

// ---------------------------------------------------------------------------
// 22. mono_intaglio_steps — the bite-time ladder: horizontal steps hatched
//     with lines whose weight and pitch deepen with each rung of bite
//     time, a tick index down the left, and the depth reference ladder
//     rule up the right.
// ---------------------------------------------------------------------------

/// Liang-Barsky clip of an infinite line to a rect; returns param range.
fn clip_line_rect(
    px: f32,
    py: f32,
    dx: f32,
    dy: f32,
    rx0: f32,
    ry0: f32,
    rx1: f32,
    ry1: f32,
) -> Option<(f32, f32)> {
    let mut t0 = 0.0f32;
    let mut t1 = 1.0e9f32;
    let mut ok = true;
    for &(p, q) in &[
        (-dx, px - rx0),
        (dx, rx1 - px),
        (-dy, py - ry0),
        (dy, ry1 - py),
    ] {
        if p.abs() < 1e-9 {
            if q < 0.0 {
                ok = false;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    ok = false;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    ok = false;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    if ok && t1 > t0 {
        Some((t0, t1))
    } else {
        None
    }
}

fn intaglio_steps(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    // the specimen block of steps
    let (bx, by, bw, bh) = (96.0f32, 84.0f32, 372.0f32, 408.0f32);
    let steps = 8usize;
    let sh = bh / steps as f32;
    for k in 0..steps {
        let t = k as f32 / (steps - 1) as f32; // bite time 0..1
        let w = 0.85 + 4.3 * t;
        let sp = 15.0 - 8.6 * t;
        let ang = (1.30 + rng.uniform_f32(-0.04, 0.04)).min(1.36); // steep diagonal
        let (ca, sa) = (ang.cos(), ang.sin());
        let (rx0, ry0, rx1, ry1) = (bx, by + k as f32 * sh, bx + bw, by + (k + 1) as f32 * sh);
        let (cx, cy) = (rx0 + bw / 2.0, ry0 + sh / 2.0);
        let diag = (bw * bw + sh * sh).sqrt();
        let mut d = -diag / 2.0;
        while d < diag / 2.0 {
            let px = cx - sa * d;
            let py = cy + ca * d;
            if let Some((t0, t1)) = clip_line_rect(px, py, ca, sa, rx0, ry0, rx1, ry1) {
                let (x0, y0) = (px + ca * t0, py + sa * t0);
                let (x1, y1) = (px + ca * t1, py + sa * t1);
                line(&mut pm, s2(x0), s2(y0), s2(x1), s2(y1), s2(w), &ink);
            }
            d += sp;
        }
        // step edge: hairline between rungs
        if k > 0 {
            line(&mut pm, s2(bx), s2(ry0), s2(bx + bw), s2(ry0), s2(1.0),
                 &solid_a(pal.ink, 0.55));
        }
        // left index: bite-time tick ladder (k+1 stacked ticks)
        for i in 0..=k {
            let ty = ry0 + sh * 0.5 - k as f32 * 2.6 + i as f32 * 2.6;
            line(&mut pm, s2(66.0), s2(ty - 1.4), s2(84.0), s2(ty - 1.4),
                 s2(1.4), &solid_a(pal.ink, 0.8));
        }
    }
    // block frame
    stroke_rect(&mut pm, s2(bx), s2(by), s2(bw), s2(bh), s2(1.6), &ink);
    // the depth reference ladder: vertical strokes of increasing width
    for k in 0..steps {
        let t = k as f32 / (steps - 1) as f32;
        let w = 0.9 + 5.0 * t;
        let y = by + sh * (k as f32 + 0.5);
        line(&mut pm, s2(508.0), s2(y), s2(548.0), s2(y), s2(w), &ink);
    }
    // accent: the rake reference line + the deepest rung tick
    let acc = solid(pal.accent);
    line(&mut pm, s2(508.0), s2(by + bh - sh * 0.5), s2(548.0), s2(by + bh - sh * 0.5), s2(6.2), &acc);
    line(&mut pm, s2(66.0), s2(by + bh - sh * 0.5 + 4.0), s2(84.0), s2(by + bh - sh * 0.5 + 4.0),
         s2(1.4), &acc);
    // time axis caption rule under the block
    line(&mut pm, s2(bx), s2(by + bh + 22.0), s2(bx + bw), s2(by + bh + 22.0), s2(1.0),
         &solid_a(pal.ink, 0.6));
    let mut x = bx;
    while x < bx + bw {
        line(&mut pm, s2(x), s2(by + bh + 22.0), s2(x), s2(by + bh + 28.0), s2(1.0),
             &solid_a(pal.ink, 0.6));
        x += bw / 8.0;
    }
    pm
}

// ---------------------------------------------------------------------------
// 23. mono_graphite — a soft pencil gradient field (diagonal dark to light)
//     with paper tooth pinholes, an eraser-lifted reserve, broad hand
//     strokes and a tiny accent signature.
// ---------------------------------------------------------------------------

fn graphite(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let m = 36.0f32;
    // gradient direction + strength
    let (gx, gy) = {
        let a = rng.uniform_f32(std::f32::consts::FRAC_PI_4, std::f32::consts::FRAC_PI_2 * 0.75);
        (a.cos(), a.sin())
    };
    let dark = rng.uniform_f32(0.52, 0.66);
    let sheen_off = rng.uniform_f32(-0.3, 0.3);
    // eraser reserve
    let (ex, ey, er) = (
        rng.uniform_f32(360.0, 440.0),
        rng.uniform_f32(330.0, 420.0),
        rng.uniform_f32(52.0, 78.0),
    );
    let pw = s2(ART - 2.0 * m) as usize;
    let mut cov = vec![0u8; pw * pw];
    for j in 0..pw {
        for i in 0..pw {
            let lx = m + i as f32 / SS as f32;
            let ly = m + j as f32 / SS as f32;
            // diagonal gradient 1 -> 0 across the field
            let u = ((lx - 300.0) * gx + (ly - 300.0) * gy) / 340.0;
            let g = (dark * (1.0 - u * 0.85)).clamp(0.0, 0.75);
            // sheen band (a lighter diagonal stripe)
            let sd = (u + sheen_off).abs();
            let sheen = (-sd * sd / 0.018).exp() * 0.22;
            // eraser lift
            let ddx = lx - ex;
            let ddy = ly - ey;
            let lift = (-((ddx * ddx + ddy * ddy) / (2.0 * er * er))).exp() * 0.8;
            // paper tooth: pinholes and grain
            let tooth = rng.f64() as f32;
            let a = ((g - sheen) * (1.0 - lift) * (0.72 + 0.5 * tooth)).clamp(0.0, 0.8);
            cov[j * pw + i] = (a * 255.0) as u8;
        }
    }
    blit_coverage(&mut pm, &cov, pw, pw, s2(m) as i32, s2(m) as i32, pal.ink);
    // broad hand strokes across the field (the shading gesture)
    let stroke = solid_a(pal.ink, 0.10);
    let nst = 6 + rng.below(5);
    for _ in 0..nst {
        let y = rng.uniform_f32(80.0, 520.0);
        let x0 = rng.uniform_f32(50.0, 120.0);
        let x1 = ART - x0;
        let pts = quad_edge_points(s2(x0), s2(y), s2(x1), s2(y + rng.uniform_f32(-40.0, 40.0)),
                                   rng.uniform_f32(-0.05, 0.05), 16);
        polyline(&mut pm, &pts, s2(rng.uniform_f32(18.0, 44.0)), &stroke);
    }
    // a few crisp pencil contour hairlines
    let crisp = solid_a(pal.ink, 0.55);
    for _ in 0..3 {
        let y = rng.uniform_f32(90.0, 510.0);
        let x0 = rng.uniform_f32(60.0, 140.0);
        let pts = quad_edge_points(s2(x0), s2(y), s2(ART - x0), s2(y + rng.uniform_f32(-30.0, 30.0)),
                                   rng.uniform_f32(-0.08, 0.08), 16);
        polyline(&mut pm, &pts, s2(1.1), &crisp);
    }
    // plate frame
    stroke_rect(&mut pm, s2(m), s2(m), s2(ART - 2.0 * m), s2(ART - 2.0 * m), s2(0.9),
                &solid_a(pal.muted, 0.5));
    // accent signature ticks
    let acc = solid(pal.accent);
    line(&mut pm, s2(500.0), s2(544.0), s2(520.0), s2(544.0), s2(1.8), &acc);
    line(&mut pm, s2(505.0), s2(552.0), s2(515.0), s2(552.0), s2(1.8), &acc);
    pm
}

// ---------------------------------------------------------------------------
// 24. mono_chine_colle — torn-edge paper patches in graded tones pasted
//     onto the plate: each patch a wobbly deckle-edged tone blit with laid
//     paper lines, a hairline relief shadow, layered so overlaps deepen,
//     inside a crisp embossed plate mark. One patch in accent, one tiny
//     pasted chop.
// ---------------------------------------------------------------------------

/// darker companion for a tone colour (relief shadow under a pasted edge)
fn pal_shadow(c: crate::palette::Rgb) -> crate::palette::Rgb {
    crate::palette::Rgb::new(
        (c.r as f32 * 0.45) as u8,
        (c.g as f32 * 0.45) as u8,
        (c.b as f32 * 0.45) as u8,
    )
}

fn chine_patch(
    rng: &mut Pcg64,
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    rad: f32,
    tone_alpha: f32,
    color: crate::palette::Rgb,
    laid_color: crate::palette::Rgb,
) {
    let res = 3.0f32; // cov px per logical px
    let side = (rad * 2.6) as usize;
    let w = (side as f32 * res) as usize;
    let phi = rng.uniform_f32(0.0, TAU);
    let psi = rng.uniform_f32(0.0, TAU);
    let r_curve = |t: f32| -> f32 {
        rad * (1.0 + 0.09 * (3.0 * t + phi).sin() + 0.05 * (7.0 * t + psi).sin())
    };
    let mut cov = vec![0u8; w * w];
    for j in 0..w {
        for i in 0..w {
            let x = (i as f32 + 0.5) / res - rad * 1.3;
            let y = (j as f32 + 0.5) / res - rad * 1.3;
            let r = (x * x + y * y).sqrt();
            let t = y.atan2(x);
            let rr = r_curve(t);
            if r < rr {
                cov[j * w + i] = (tone_alpha * 255.0) as u8;
            }
        }
    }
    let px0 = (s2(cx - rad * 1.3)) as i32;
    let py0 = (s2(cy - rad * 1.3)) as i32;
    blit_coverage(pm, &cov, w, w, px0, py0, color);
    // laid lines of the handmade paper: parallel hairlines inside the patch
    let la = rng.uniform_f32(0.0, TAU);
    let (ua, va) = (la.cos(), la.sin());
    let laid = solid_a(laid_color, 0.55);
    let lsp = 5.5f32;
    let mut d = -rad * 1.25;
    while d < rad * 1.25 {
        let mut run: Option<(f32, f32)> = None;
        let mut t = -rad * 1.45;
        while t < rad * 1.45 {
            let x = cx + ua * t - va * d;
            let y = cy + ua * d + va * t;
            let r = ((x - cx) * (x - cx) + (y - cy) * (y - cy)).sqrt();
            let ang = (y - cy).atan2(x - cx);
            let inside = r < r_curve(ang);
            if inside {
                run = match run {
                    Some((_, last)) => Some((last, t)),
                    None => Some((t, t)),
                };
            } else if let Some((t0, t1)) = run {
                let ax = cx + ua * t0 - va * d;
                let ay = cy + ua * d + va * t0;
                let bx = cx + ua * t1 - va * d;
                let by = cy + ua * d + va * t1;
                line(pm, s2(ax), s2(ay), s2(bx), s2(by), s2(0.8), &laid);
                run = None;
            }
            t += 3.2;
        }
        if let Some((t0, t1)) = run {
            let ax = cx + ua * t0 - va * d;
            let ay = cy + ua * d + va * t0;
            let bx = cx + ua * t1 - va * d;
            let by = cy + ua * d + va * t1;
            line(pm, s2(ax), s2(ay), s2(bx), s2(by), s2(0.8), &laid);
        }
        d += lsp;
    }
    // deckle edge: hairline boundary + offset relief shadow
    let inkline = solid_a(color, 0.95);
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for k in 0..=72 {
        let t = TAU * k as f32 / 72.0;
        let rr = r_curve(t);
        pts.push((s2(cx + rr * t.cos()), s2(cy + rr * t.sin())));
    }
    polyline(pm, &pts, s2(1.0), &inkline);
    let shadow = solid_a(pal_shadow(color), 0.4);
    let spts: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (x + s2(1.8), y + s2(2.2))).collect();
    polyline(pm, &spts, s2(1.4), &shadow);
}

fn chine_colle(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    // patch plan: overlapping torn squares of graded tones
    let tones = [
        lerp(pal.ink, pal.paper, 0.62),
        lerp(pal.ink, pal.paper, 0.45),
        lerp(pal.ink, pal.muted, 0.35),
        lerp(pal.ink, pal.paper, 0.72),
    ];
    let np = 4 + rng.below(2);
    let acc_idx = rng.below(np);
    for i in 0..np {
        let ang = TAU * i as f32 / np as f32 + rng.uniform_f32(0.0, 0.4);
        let d = rng.uniform_f32(40.0, 90.0);
        let cx = 300.0 + ang.cos() * d;
        let cy = 300.0 + ang.sin() * d * 0.85;
        let rad = rng.uniform_f32(92.0, 140.0);
        let (color, alpha) = if i == acc_idx {
            (pal.accent, rng.uniform_f32(0.40, 0.52))
        } else {
            (tones[i % tones.len()], rng.uniform_f32(0.45, 0.62))
        };
        let laid_color = if i == acc_idx {
            lerp(pal.accent, pal.ink, 0.45)
        } else {
            lerp(tones[i % tones.len()], pal.ink, 0.45)
        };
        chine_patch(rng, &mut pm, cx, cy, rad, alpha, color, laid_color);
    }
    // pasted chop: a tiny accent-ruled square in the lower right of the stack
    let (chx, chy) = (rng.uniform_f32(430.0, 470.0), rng.uniform_f32(430.0, 470.0));
    fill_rect(&mut pm, s2(chx), s2(chy), s2(28.0), s2(28.0), &solid(pal.ink));
    stroke_rect(&mut pm, s2(chx - 1.2), s2(chy - 1.2), s2(30.4), s2(30.4), s2(1.6),
                &solid_a(pal.accent, 0.9));
    // the embossed plate mark: double hairline frame + corner ticks
    let frame = solid_a(pal.ink, 0.6);
    stroke_rect(&mut pm, s2(52.0), s2(52.0), s2(ART - 104.0), s2(ART - 104.0), s2(1.1), &frame);
    stroke_rect(&mut pm, s2(58.0), s2(58.0), s2(ART - 116.0), s2(ART - 116.0), s2(0.7),
                 &solid_a(pal.muted, 0.4));
    pm
}

// ---------------------------------------------------------------------------
// 25. mono_proof_state — one small composition (arch + orb) pulled at four
//     states: bare outline, first hatch, crosshatch + ground, full darks
//     with the accent note. Ticks count the states; IV carries the accent.
// ---------------------------------------------------------------------------

fn proof_state(rng: &mut Pcg64, pal: &Palette) -> Pixmap {
    let mut pm = art_pixmap();
    let ink = solid(pal.ink);
    let acc = solid(pal.accent);
    // seeded composition parameters (every pull differs)
    let arch_frac = rng.uniform_f32(0.44, 0.60);
    let orb_frac = rng.uniform_f32(0.14, 0.20);
    let orb_dx = rng.uniform_f32(-0.06, 0.14);
    let crown_rad = rng.uniform_f32(0.20, 0.36);
    let base_frac = rng.uniform_f32(0.74, 0.82);
    let h1 = rng.uniform_f32(-1.05, -0.45);
    let h2 = h1 + rng.uniform_f32(1.35, 1.95);
    let h3 = h1 + rng.uniform_f32(2.6, 3.5);
    let b1c = rng.uniform_f32(0.60, 0.66);
    let b2c = rng.uniform_f32(0.36, 0.44);
    // tile layout
    let (tx0, ty0) = (64.0f32, 64.0f32);
    let (tw, th) = (236.0f32, 236.0f32);
    let gap = 20.0f32;
    for state in 0..4usize {
        let gx = state % 2;
        let gy = state / 2;
        let (x0, y0) = (tx0 + gx as f32 * (tw + gap), ty0 + gy as f32 * (th + gap));
        // mini-composition geometry (tile-local)
        let ccx = x0 + tw / 2.0 + rng.uniform_f32(-6.0, 6.0);
        let base = y0 + th * base_frac;
        let arch_w = tw * arch_frac;
        let spring = base - th * rng.uniform_f32(0.48, 0.56);
        let orb_r = tw * orb_frac;
        let (ocx, ocy) = (ccx + tw * orb_dx, base - orb_r - 2.0);
        let lw = if state == 3 { 1.6 } else { 1.0 };
        // arch: posts + quad curve crown
        line(&mut pm, s2(ccx - arch_w / 2.0), s2(base), s2(ccx - arch_w / 2.0), s2(spring),
             s2(lw), &ink);
        line(&mut pm, s2(ccx + arch_w / 2.0), s2(base), s2(ccx + arch_w / 2.0), s2(spring),
             s2(lw), &ink);
        let crown = quad_edge_points(s2(ccx - arch_w / 2.0), s2(spring), s2(ccx + arch_w / 2.0),
                                     s2(spring), crown_rad, 20);
        polyline(&mut pm, &crown, s2(lw), &ink);
        // baseline
        line(&mut pm, s2(x0 + 22.0), s2(base), s2(x0 + tw - 22.0), s2(base), s2(lw), &ink);
        // orb
        stroke_circle(&mut pm, s2(ocx), s2(ocy), s2(orb_r), s2(lw), &ink);
        if state >= 1 {
            // first hatch inside the arch (vertical strokes hanging from the crown)
            let nst = 9 + rng.below(5);
            for k in 0..nst {
                let t = k as f32 / (nst - 1) as f32;
                let px = ccx - arch_w / 2.0 + arch_w * t;
                let idx = ((crown.len() as f32 - 1.0) * t) as usize % crown.len();
                let top = crown[idx].1 / SS as f32;
                line(&mut pm, s2(px), s2(top + 3.0), s2(px), s2(base - 3.0), s2(0.8),
                     &solid_a(pal.ink, 0.8));
            }
            // orb first hatch
            sphere_hatch_pass(&mut pm, ocx, ocy, orb_r, -0.62, -0.55,
                              (1.0f32 - 0.62f32 * 0.62f32 - 0.55f32 * 0.55f32).max(0.05).sqrt(),
                              h1, 5.2, 0.9, &ink, 0, b1c, b2c, 0.95);
        }
        if state >= 2 {
            // orb crosshatch
            sphere_hatch_pass(&mut pm, ocx, ocy, orb_r, -0.62, -0.55,
                              (1.0f32 - 0.62f32 * 0.62f32 - 0.55f32 * 0.55f32).max(0.05).sqrt(),
                              h2, 5.2, 0.9, &ink, 1, b1c, b2c, 0.95);
            // ground tone under the baseline
            fill_rect(&mut pm, s2(x0 + 22.0), s2(base + 3.0), s2(tw - 44.0), s2(10.0),
                      &solid_a(pal.ink, 0.18));
            // inner arch contour
            let inner: Vec<(f32, f32)> = crown
                .iter()
                .map(|&(x, y)| (x, y + s2(7.0)))
                .collect();
            polyline(&mut pm, &inner, s2(0.9), &solid_a(pal.ink, 0.7));
        }
        if state >= 3 {
            // full darks: dense orb hatch + under-arch shadow + plate tone
            sphere_hatch_pass(&mut pm, ocx, ocy, orb_r, -0.62, -0.55,
                              (1.0f32 - 0.62f32 * 0.62f32 - 0.55f32 * 0.55f32).max(0.05).sqrt(),
                              h3, 5.4, 1.0, &solid_a(pal.ink, 0.95), 2, b1c, b2c, 0.95);
            fill_rect(&mut pm, s2(x0 + 8.0), s2(y0 + 8.0), s2(tw - 16.0), s2(th - 16.0),
                      &solid_a(pal.ink, 0.06));
            // accent note on the orb
            fill_circle(&mut pm, s2(ocx + orb_r * rng.uniform_f32(0.1, 0.4)),
                        s2(ocy - orb_r * rng.uniform_f32(0.2, 0.45)), s2(5.0), &acc);
            line(&mut pm, s2(ccx - 4.0), s2(y0 + 30.0), s2(ccx + 4.0), s2(y0 + 30.0), s2(1.6), &acc);
        }
        // state ticks (I..IV) + tile frame
        for i in 0..=state {
            line(&mut pm, s2(x0 + 16.0 + i as f32 * 8.0), s2(y0 + th - 14.0),
                 s2(x0 + 16.0 + i as f32 * 8.0), s2(y0 + th - 6.0), s2(1.4), &ink);
        }
        if state == 3 {
            fill_circle(&mut pm, s2(x0 + 16.0 + 4.0 * 8.0 + 8.0), s2(y0 + th - 10.0), s2(2.2), &acc);
        }
        stroke_rect(&mut pm, s2(x0), s2(y0), s2(tw), s2(th), s2(0.8), &solid_a(pal.muted, 0.5));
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
